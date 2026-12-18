pub mod physics;
pub mod biomecanica;
mod carrinho;
mod desafio;
mod falta;
mod sorteio;
mod performance_telemetry;

use std::collections::VecDeque;
use std::f64::consts::PI;

use bevy::{color::palettes::css::*, input::keyboard::Key, prelude::*};

use physics::{
    ai_calibration::run_ai_calibration_suite,
    body_contact::ContactBodies,
    interactor::{AgentAgeGroup, BallLaunchConfig, InteractorTool},
    math::DVec3,
    profile::{
        BallCategory, BallProfile, ALL_BALL_PROFILES, CANONICAL_BASKETBALL, CANONICAL_FOOTBALL,
        CANONICAL_FUTSAL, CANONICAL_GOLF, CANONICAL_TABLE_TENNIS, CANONICAL_TENNIS,
        CANONICAL_VOLLEYBALL, CANONICAL_BASEBALL, CANONICAL_SUPERBALL, CANONICAL_LOTTERY_DRAW,
    },
    solver::{
        compute_effective_cor, evaluate_aerodynamics, interpolate_render_transform, step_ball_with_bodies,
        step_single_ball,
        BallCondition, BallGpuDeformation, BallKinematics, CollisionPlane, FluidEnvironment,
        SURFACE_NATURAL_TURF, SURFACE_RIGID_CONCRETE,
    },
    telemetry::{ApexTelemetry, ImpactTelemetry, RunTelemetrySession},
};

// ============================================================================
// 1. ESTADO GLOBAL DO SIMULADOR (SALA FECHADA vs. CÉU ABERTO SEM LIMITE DE ALTURA)
// ============================================================================

#[derive(Resource, Clone)]
pub struct RoomSimulationState {
    pub room_size: DVec3,
    /// Se `true`, desativa o teto e as paredes (apenas o piso infinito y=0 permanece ativo),
    /// permitindo soltar a bola de 10m, 30m, 100m+ de altura ou iniciar fora da sala!
    pub open_sky_mode: bool,
    pub use_turf_floor: bool,
    /// Se `true`, a câmera acompanha verticalmente e horizontalmente a bola durante quedas altas
    pub camera_follow_ball: bool,
    /// Se `true`, ativa a simulação de contato contínuo viscoelástico com duração real (~9.5 ms)
    /// com mola progressiva e ganho de retorno por amassamento. Se `false`, usa impulso instantâneo.
    pub use_continuous_contact: bool,
    /// Se `true`, exibe todo o texto de telemetria e controles (HUD). Se `false`, limpa a tela.
    pub show_hud: bool,
    /// Duração do último contato no solo em milissegundos
    pub last_contact_duration_ms: f64,
    pub env: FluidEnvironment,
    pub paused: bool,
    pub time_scale: f64,
    pub launch: BallLaunchConfig,
    /// Telemetria detalhada do impacto e dos quiques para comparar com vídeos reais
    pub peak_height_m: f64,
    pub last_impact_speed_m_s: f64,
    pub last_rebound_speed_m_s: f64,
    pub last_effective_cor: f64,
    pub last_normal_impulse_ns: f64,
    pub last_peak_accel_g: f64,
    pub first_rebound_height_m: f64,
    pub current_bounce_peak_m: f64,
    pub bounce_count: u32,
    pub ascending_after_bounce: bool,
    pub max_speed_m_s: f64,
    pub max_compression_cm: f64,
    pub flight_time_s: f64,
    pub trail: VecDeque<Vec3>,
    /// Sessão estruturada de telemetria e exportação para Agentes de IA
    pub session_telemetry: RunTelemetrySession,
    /// Índice da bola ativa no catálogo `ALL_BALL_PROFILES`
    pub active_ball_index: usize,
    /// Último score da bateria de calibração automática
    pub last_calibration_score: Option<f64>,
    /// Se `true`, salva a telemetria em `telemetry/` quando a bola repousa. O modo carrinho desliga
    /// para não sobrescrever os arquivos versionados do simulador principal.
    pub autosave_enabled: bool,
}

impl Default for RoomSimulationState {
    fn default() -> Self {
        let default_launch = BallLaunchConfig::default();
        let default_cond = BallCondition::from_profile(&CANONICAL_FOOTBALL, 1);
        let session = RunTelemetrySession::new(
            CANONICAL_FOOTBALL.name,
            &default_launch,
            &default_cond,
            true,
        );
        Self {
            room_size: DVec3::new(6.0, 4.0, 8.0),
            open_sky_mode: false,
            use_turf_floor: false,
            camera_follow_ball: false,
            use_continuous_contact: true, // ATIVADO POR PADRÃO!
            show_hud: true,
            last_contact_duration_ms: 9.5,
            env: FluidEnvironment::default(),
            paused: true,
            time_scale: 1.0,
            launch: default_launch,
            peak_height_m: 0.0,
            last_impact_speed_m_s: 0.0,
            last_rebound_speed_m_s: 0.0,
            last_effective_cor: 0.0,
            last_normal_impulse_ns: 0.0,
            last_peak_accel_g: 0.0,
            first_rebound_height_m: 0.0,
            current_bounce_peak_m: 0.0,
            bounce_count: 0,
            ascending_after_bounce: false,
            max_speed_m_s: 0.0,
            max_compression_cm: 0.0,
            flight_time_s: 0.0,
            trail: VecDeque::with_capacity(600),
            session_telemetry: session,
            active_ball_index: 0,
            last_calibration_score: None,
            autosave_enabled: true,
        }
    }
}

impl RoomSimulationState {
    /// Retorna os planos de colisão ativos:
    /// - Em `open_sky_mode == true`: apenas 1 plano (piso infinito em y=0), sem teto e sem paredes!
    /// - Em `open_sky_mode == false`: as 6 paredes da sala fechada.
    pub fn build_planes(&self) -> Vec<CollisionPlane> {
        let floor_mat = if self.use_turf_floor {
            SURFACE_NATURAL_TURF
        } else {
            SURFACE_RIGID_CONCRETE
        };
        if self.open_sky_mode {
            vec![CollisionPlane {
                normal: DVec3::Y,
                offset: 0.0,
                material: floor_mat,
            }]
        } else {
            let mut planes = CollisionPlane::room_box(
                self.room_size.x,
                self.room_size.y,
                self.room_size.z,
                SURFACE_RIGID_CONCRETE,
            )
            .to_vec();
            planes[0].material = floor_mat;
            planes
        }
    }

    pub fn reset_telemetry(
        &mut self,
        start_y: f64,
        radius: f64,
        ball_name: &str,
        cond: &BallCondition,
    ) {
        self.peak_height_m = (start_y - radius).max(0.0);
        self.last_impact_speed_m_s = 0.0;
        self.last_rebound_speed_m_s = 0.0;
        self.last_effective_cor = 0.0;
        self.last_normal_impulse_ns = 0.0;
        self.last_peak_accel_g = 0.0;
        self.first_rebound_height_m = 0.0;
        self.current_bounce_peak_m = 0.0;
        self.bounce_count = 0;
        self.ascending_after_bounce = false;
        self.max_speed_m_s = 0.0;
        self.max_compression_cm = 0.0;
        self.flight_time_s = 0.0;
        self.trail.clear();
        self.session_telemetry = RunTelemetrySession::new(
            ball_name,
            &self.launch,
            cond,
            self.use_continuous_contact,
        );
        self.session_telemetry.print_launch_log();
    }
}

#[derive(Component)]
pub struct ActiveBall {
    pub profile: &'static BallProfile,
    pub kin: BallKinematics,
    pub cond: BallCondition,
    pub gpu_deform: BallGpuDeformation,
}

#[derive(Component)]
pub struct HudTelemetryText;

/// Corpos rígidos que a bola toca, quando o modo os tem (o carrinho e as traves, TASK-RF-003). O
/// simulador principal não cria este recurso e segue o passo de sempre.
#[derive(Resource, Default)]
pub struct BallContactBodies(pub ContactBodies);

#[derive(Component)]
pub struct OrbitCamera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: -0.55,
            pitch: 0.22,
            distance: 7.2,
            target: Vec3::new(0.0, 1.4, 0.0),
        }
    }
}

// ============================================================================
// 2. ENTRYPOINT BEVY COM SUPORTE CLI HEADLESS PARA AGENTES DE IA
// ============================================================================

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // Sorteio completo (TASK-RF-031), headless: carga pelos tubos, mistura e as capturas.
    if args.iter().any(|a| a == "--benchmark-sorteio") {
        let t0 = std::time::Instant::now();
        let report = physics::globe::run_sorteio_benchmark(&|| t0.elapsed().as_secs_f64());
        println!("Benchmark do sorteio completo ({}):", report.compilacao);
        println!("  numeros sorteados: {:?}", report.numeros);
        println!(
            "  {:.1} s simulados em {:.2} s decorridos (razao {:.3}, orcamento {:.2})",
            report.tempo_simulado_s, report.tempo_cpu_s, report.razao_cpu_por_tempo_simulado, report.orcamento_razao
        );
        println!(
            "  capturas em {:?} s (intervalo medio {:.2} s); vazias {}; com mais de uma bola {}",
            report.instantes_das_capturas_s.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>(),
            report.intervalo_medio_entre_capturas_s,
            report.capturas_vazias,
            report.capturas_com_mais_de_uma_bola
        );
        println!(
            "  na bandeja {}, na camara {}, fora {}; acima do centro na mistura {:.0}%",
            report.bolas_na_bandeja,
            report.bolas_na_camara,
            report.bolas_fora,
            100.0 * report.fracao_media_acima_do_centro_na_mistura
        );
        let path = "telemetry/benchmark_sorteio.json";
        match serde_json::to_string_pretty(&report) {
            Ok(json) => match std::fs::write(path, json) {
                Ok(()) => println!("  salvo em {path}"),
                Err(e) => eprintln!("  erro ao salvar {path}: {e}"),
            },
            Err(e) => eprintln!("  erro ao serializar: {e}"),
        }
        return;
    }

    // Benchmark de CPU do globo de sorteio (TASK-RF-029), headless.
    if args.iter().any(|a| a == "--benchmark-globo") {
        let t0 = std::time::Instant::now();
        let report = physics::globe::run_globe_benchmark(&|| t0.elapsed().as_secs_f64());
        println!(
            "[GLOBO] {} bolas, {:.1} s simulados em {:.3} s de CPU ({}, {} Hz x {} subpassos): razao {:.3} (orcamento {:.2}), {} fora da camara, {:.0}% acima do centro",
            report.bolas,
            report.tempo_simulado_s,
            report.tempo_cpu_s,
            report.compilacao,
            report.hz,
            report.subpassos,
            report.razao_cpu_por_tempo_simulado,
            report.orcamento_razao,
            report.bolas_fora_da_camara,
            100.0 * report.fracao_media_acima_do_centro
        );
        let path = "telemetry/benchmark_globo.json";
        match serde_json::to_string_pretty(&report).map(|json| std::fs::write(path, json + "\n")) {
            Ok(Ok(())) => println!("[GLOBO] relatorio salvo em {path}"),
            Ok(Err(e)) => eprintln!("[GLOBO] falha ao gravar {path}: {e}"),
            Err(e) => eprintln!("[GLOBO] falha ao serializar o relatorio: {e}"),
        }
        return;
    }

    // Benchmark de CPU do contato entre bolas (TASK-RF-027), headless.
    if args.iter().any(|a| a == "--benchmark-contato") {
        let t0 = std::time::Instant::now();
        let report = physics::scene::run_contact_benchmark(&|| t0.elapsed().as_secs_f64());
        println!(
            "[CONTATO] {} bolas, {:.1} s simulados em {:.3} s de CPU ({}): razao {:.3} (orcamento {:.2}), {:.1} pares em contato por passo",
            report.bolas,
            report.tempo_simulado_s,
            report.tempo_cpu_s,
            report.compilacao,
            report.razao_cpu_por_tempo_simulado,
            report.orcamento_razao,
            report.media_de_pares_em_contato
        );
        let path = "telemetry/benchmark_contato.json";
        match serde_json::to_string_pretty(&report).map(|json| std::fs::write(path, json + "\n")) {
            Ok(Ok(())) => println!("[CONTATO] relatorio salvo em {path}"),
            Ok(Err(e)) => eprintln!("[CONTATO] falha ao gravar {path}: {e}"),
            Err(e) => eprintln!("[CONTATO] falha ao serializar o relatorio: {e}"),
        }
        return;
    }

    // Modo Headless / Bateria de Testes para Agentes de IA (sem abrir janela gráfica)
    if args.iter().any(|a| a == "--benchmark" || a == "--calibrate" || a == "--headless" || a == "--ai-eval") {
        let is_futsal = args.iter().any(|a| a == "--futsal");
        let is_field = args.iter().any(|a| a == "--football" || a == "--campo");
        let is_basketball = args.iter().any(|a| a == "--basketball" || a == "--basquete");
        let is_table_tennis = args.iter().any(|a| a == "--table-tennis" || a == "--ping-pong" || a == "--tenis-de-mesa");
        let is_golf = args.iter().any(|a| a == "--golf" || a == "--golfe");
        let is_tennis = args.iter().any(|a| a == "--tennis" || a == "--tenis");
        let is_volleyball = args.iter().any(|a| a == "--volleyball" || a == "--volei" || a == "--voley");
        let is_baseball = args.iter().any(|a| a == "--baseball" || a == "--beisebol");
        let is_superball = args.iter().any(|a| a == "--superball" || a == "--super-ball");
        let is_lottery_draw = args.iter().any(|a| a == "--bola-sorteio" || a == "--lottery-ball");
        let profiles_to_run: Vec<&BallProfile> = if is_futsal {
            vec![&CANONICAL_FUTSAL]
        } else if is_field {
            vec![&CANONICAL_FOOTBALL]
        } else if is_basketball {
            vec![&CANONICAL_BASKETBALL]
        } else if is_table_tennis {
            vec![&CANONICAL_TABLE_TENNIS]
        } else if is_golf {
            vec![&CANONICAL_GOLF]
        } else if is_tennis {
            vec![&CANONICAL_TENNIS]
        } else if is_volleyball {
            vec![&CANONICAL_VOLLEYBALL]
        } else if is_baseball {
            vec![&CANONICAL_BASEBALL]
        } else if is_superball {
            vec![&CANONICAL_SUPERBALL]
        } else if is_lottery_draw {
            vec![&CANONICAL_LOTTERY_DRAW]
        } else {
            ALL_BALL_PROFILES.to_vec()
        };

        for p in profiles_to_run {
            let report = run_ai_calibration_suite(p);
            report.print_ai_summary();
            let safe_slug = match p.category {
                BallCategory::FootballField => "football",
                BallCategory::Futsal => "futsal",
                BallCategory::Basketball => "basketball",
                BallCategory::TableTennis => "table_tennis",
                BallCategory::Golf => "golf",
                BallCategory::Tennis => "tennis",
                BallCategory::Volleyball => "volleyball",
                BallCategory::Baseball => "baseball",
                BallCategory::SuperBall => "superball",
                BallCategory::LotteryDraw => "lottery_draw",
            };
            let path = format!("telemetry/ai_calibration_report_{}.json", safe_slug);
            let _ = report.save_report(&path);
            let _ = report.save_report("telemetry/ai_calibration_report.json");
            println!(
                "[AI_TELEMETRY:REPORT_SAVED] ball=\"{}\" path=\"{}\" score={:.1}% passed={}/{}",
                p.name, path, report.overall_score_pct, report.passed_tests, report.total_tests
            );
        }
        return;
    }

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("=== SALA DE BOLAS 3D — AJUDA / CLI PARA AGENTES DE IA ===");
        println!("Opcoes de linha de comando:");
        println!("  --benchmark, --calibrate, --headless, --ai-eval");
        println!("      Executa a bateria de calibracao automatizada em alta velocidade (100% headless, sem janela 3D)");
        println!("      Gera o relatorio completo em stdout e salva em telemetry/ai_calibration_report.json.");
        println!("  --benchmark-contato");
        println!("      Mede a CPU do contato entre bolas: 60 bolas de sorteio numa caixa agitada, 10 s simulados.");
        println!("      Salva telemetry/benchmark_contato.json (rode com --release).");
        println!("  --benchmark-globo");
        println!("      Mede a CPU do globo de sorteio: 60 bolas, rotores girando, 30 s no passo real do modo.");
        println!("      Salva telemetry/benchmark_globo.json (rode com --release).");
        println!("  --benchmark-sorteio");
        println!("      Roda o sorteio completo sem janela: carga pelos tubos, mistura e capturas.");
        println!("      Salva telemetry/benchmark_sorteio.json (rode com --release).");
        println!("  --sorteio");
        println!("      Abre o globo de sorteio (Stresa): espaco inicia a carga e o ciclo do sorteio.");
        println!("  --benchmark-engines [--globos N] [--preset minima|media|alta]");
        println!("      Benchmark de engines (E11): o globo k roda o sorteio de referencia k; Espaco mede 70 s");
        println!("      com o roteiro de cameras e grava em benchmark/resultados/bevy/desktop/ (rode com --release).");
        println!("  --sem-vsync");
        println!("      Com --sorteio ou --benchmark-engines: desliga o VSync (FPS sem trava). Para comparar engines,");
        println!("      meca com ele; o VSync entra no registro da rodada (configuracao.vsync).");
        println!("  --campo, --futsal, --basquete, --ping-pong, --golfe, --tenis, --volei, --beisebol, --superball, --bola-sorteio");
        println!("      Inicia o simulador 3D diretamente com a bola especificada.");
        println!("  --carrinho");
        println!("      Abre a bancada de impacto: quadra de futsal com gols e carrinho RC dirigivel.");
        println!("  --desafio");
        println!("      Abre o desafio da falta: por fora da barreira, no angulo, com a bola de futebol de campo.");
        println!("  --falta");
        println!("      Abre o modo cobranca de falta com chuteira anatomica, mira 3D e fisica continua.");
        println!("  --biomecanica");
        println!("      Abre o laboratorio de chutes com esqueleto MyoSim, perna multi-articulada e calcado 3D.");
        println!("  Sem argumentos: Inicia a interface grafica interativa 3D Bevy.");
        println!("Atalhos interativos no teclado para IA e Usuarios:");
        println!("  [F11] Dispara a bateria de calibracao de IA e salva o relatorio.");
        println!("  [F12] Exporta os dados completos do ultimo voo em JSON e CSV.");
        println!("  [X] ou [F10] Oculta ou exibe o HUD.");
        return;
    }

    if args.iter().any(|a| a == "--sorteio" || a == "--benchmark-engines") {
        sorteio::run();
        return;
    }

    if args.iter().any(|a| a == "--carrinho") {
        carrinho::run();
        return;
    }

    if args.iter().any(|a| a == "--desafio") {
        desafio::run();
        return;
    }

    if args.iter().any(|a| a == "--falta") {
        falta::run();
        return;
    }

    if args.iter().any(|a| a.starts_with("--biomecanica")) {
        biomecanica::run();
        return;
    }

    let mut initial_sim = RoomSimulationState::default();
    if args.iter().any(|a| a == "--futsal") {
        initial_sim.active_ball_index = 1;
    } else if args.iter().any(|a| a == "--basketball" || a == "--basquete") {
        initial_sim.active_ball_index = 2;
    } else if args.iter().any(|a| a == "--table-tennis" || a == "--ping-pong" || a == "--tenis-de-mesa") {
        initial_sim.active_ball_index = 3;
    } else if args.iter().any(|a| a == "--golf" || a == "--golfe") {
        initial_sim.active_ball_index = 4;
    } else if args.iter().any(|a| a == "--tennis" || a == "--tenis") {
        initial_sim.active_ball_index = 5;
    } else if args.iter().any(|a| a == "--volleyball" || a == "--volei" || a == "--voley") {
        initial_sim.active_ball_index = 6;
    } else if args.iter().any(|a| a == "--baseball" || a == "--beisebol") {
        initial_sim.active_ball_index = 7;
    } else if args.iter().any(|a| a == "--superball" || a == "--super-ball") {
        initial_sim.active_ball_index = 8;
    } else if args.iter().any(|a| a == "--bola-sorteio" || a == "--lottery-ball") {
        initial_sim.active_ball_index = 9;
    }

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Sala de Bolas 3D — Calibrador Físico & Queda de Grande Altura (Futebol FIFA)"
                .into(),
            resolution: (1480, 920).into(),
            ..default()
        }),
        ..default()
    }))
        .insert_resource(Time::<Fixed>::from_hz(240.0))
        .insert_resource(initial_sim)
        .add_systems(Startup, setup_scene)
        .add_systems(
            FixedUpdate,
            (
                performance_telemetry::begin_physics_measurement,
                step_physics_fixed,
                performance_telemetry::finish_physics_measurement,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                handle_calibration_inputs,
                handle_character_shortcuts,
                update_orbit_camera,
                interpolate_ball_visuals,
                draw_room_and_trajectory_gizmos,
                update_hud_text,
            ),
        )
        .add_systems(
            Update,
            performance_telemetry::record_sample.after(handle_calibration_inputs),
        );

    if let Err(error) = performance_telemetry::start(&mut app) {
        eprintln!("[PERFORMANCE_TELEMETRY] Não foi possível iniciar o log: {error}");
    }

    app.run();
}

// ============================================================================
// 3. SETUP DA CENA 3D (PISO AMPLO + SALA + BOLA COM GOMOS)
// ============================================================================

#[derive(Component)]
pub struct BallVisualBody;

#[derive(Component)]
pub struct BallVisualSeams;

#[derive(Resource)]
pub struct BallVisualMaterials {
    pub football_body: Handle<StandardMaterial>,
    pub football_seams: Handle<StandardMaterial>,
    pub futsal_body: Handle<StandardMaterial>,
    pub futsal_seams: Handle<StandardMaterial>,
    pub basketball_body: Handle<StandardMaterial>,
    pub basketball_seams: Handle<StandardMaterial>,
    pub table_tennis_body: Handle<StandardMaterial>,
    pub table_tennis_seams: Handle<StandardMaterial>,
    pub golf_body: Handle<StandardMaterial>,
    pub golf_dimples: Handle<StandardMaterial>,
    pub tennis_body: Handle<StandardMaterial>,
    pub tennis_seams: Handle<StandardMaterial>,
    pub volleyball_body: Handle<StandardMaterial>,
    pub volleyball_panels: Handle<StandardMaterial>,
    pub baseball_body: Handle<StandardMaterial>,
    pub baseball_seams: Handle<StandardMaterial>,
    pub superball_body: Handle<StandardMaterial>,
    pub superball_accent: Handle<StandardMaterial>,
    pub lottery_body: Handle<StandardMaterial>,
    pub lottery_accent: Handle<StandardMaterial>,
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sim: ResMut<RoomSimulationState>,
) {
    // Piso externo amplo (60m x 60m) para quando a bola iniciar fora da sala ou em modo Céu Aberto
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(60.0, 60.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.13, 0.16, 0.19),
            perceptual_roughness: 0.92,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.002, 0.0),
    ));

    // Piso central da sala (6m x 8m)
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(6.0, 8.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.25, 0.29),
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

    spawn_active_ball(&mut commands, &mut meshes, &mut materials, &mut sim);

    // Luz direcional solar + luzes de preenchimento para enxergar bem tanto dentro da sala quanto a 50m de altura
    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(8.0, 25.0, -10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            intensity: 1_500_000.0,
            range: 35.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-3.0, 4.0, -3.0),
    ));

    let cam = OrbitCamera::default();
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-3.5, 2.4, -5.5).looking_at(cam.target, Vec3::Y),
        cam,
    ));

    commands.spawn((
        Text::new("Carregando HUD de Calibração..."),
        TextFont {
            font_size: 13.8.into(),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.96, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(12.0),
            ..default()
        },
        HudTelemetryText,
    ));
}

/// Bola ativa com os materiais de todas as categorias, anéis de costura e gomos. Usada pelo
/// `setup_scene` e pelo modo carrinho, para os dois mostrarem a mesma bola.
pub fn spawn_active_ball(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    sim: &mut RoomSimulationState,
) {
    let profile = ALL_BALL_PROFILES[sim.active_ball_index];
    let r = profile.radius as f32;

    let mut kin = BallKinematics::new(sim.launch.spawn_pos, DVec3::ZERO, DVec3::ZERO);
    let mut cond = BallCondition::from_profile(profile, 42);
    let mut gpu_deform = BallGpuDeformation::default();
    sim.launch
        .execute_on_ball(profile, &mut kin, &mut cond, &mut gpu_deform);
    sim.reset_telemetry(kin.pos.y, profile.radius, profile.name, &cond);

    let football_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.96, 0.94),
        perceptual_roughness: 0.35,
        reflectance: 0.5,
        ..default()
    });
    let football_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.09, 0.11),
        perceptual_roughness: 0.45,
        ..default()
    });
    let futsal_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.88, 0.15), // Amarelo vibrante oficial de futsal
        perceptual_roughness: 0.38,
        reflectance: 0.45,
        ..default()
    });
    let futsal_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.28, 0.68), // Azul marinho oficial
        perceptual_roughness: 0.40,
        ..default()
    });
    let basketball_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.38, 0.12), // Laranja/terracota granulado oficial
        perceptual_roughness: 0.65,
        reflectance: 0.30,
        ..default()
    });
    let basketball_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.08, 0.08), // Canais pretos profundos
        perceptual_roughness: 0.50,
        ..default()
    });
    let table_tennis_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.95, 0.92), // Branco opaco ITTF oficial
        perceptual_roughness: 0.85,
        reflectance: 0.20,
        ..default()
    });
    let table_tennis_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.84, 0.82), // Costura sutil / sem emenda visível
        perceptual_roughness: 0.85,
        ..default()
    });
    let golf_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.98, 0.98), // Branco puro brilhante com acabamento de uretano
        perceptual_roughness: 0.22,
        reflectance: 0.55,
        ..default()
    });
    let golf_dimples = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.88, 0.88), // Sombreamento sutil das covinhas
        perceptual_roughness: 0.35,
        reflectance: 0.40,
        ..default()
    });
    let tennis_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.90, 0.12), // Amarelo-óptico fluorescente oficial ITF
        perceptual_roughness: 0.86,                // Feltro Melton fibroso rugoso
        reflectance: 0.22,
        ..default()
    });
    let tennis_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.92), // Costura vulcanizada de borracha branca
        perceptual_roughness: 0.40,
        reflectance: 0.35,
        ..default()
    });
    let volleyball_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.22, 0.65), // Azul royal característico Mikasa V200W
        perceptual_roughness: 0.45,                // Couro sintético microfibra semi-mate
        reflectance: 0.35,
        ..default()
    });
    let volleyball_panels = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.12), // Amarelo canário / ouro Mikasa
        perceptual_roughness: 0.45,
        reflectance: 0.35,
        ..default()
    });
    let baseball_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.94, 0.91), // Couro bovino natural branco MLB
        perceptual_roughness: 0.55,                // Acabamento de couro curtido
        reflectance: 0.35,
        ..default()
    });
    let baseball_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.12, 0.12), // Costura de algodão encerado vermelho tradicional
        perceptual_roughness: 0.50,
        ..default()
    });
    let superball_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.05, 0.42), // Magenta / rubi neon vibrante Wham-O
        perceptual_roughness: 0.18,                // Alto brilho de elastômero polido (glossy)
        metallic: 0.05,
        reflectance: 0.60,
        ..default()
    });
    let superball_accent = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.08, 0.85), // Violeta profundo / espiral de contraste
        perceptual_roughness: 0.22,
        reflectance: 0.50,
        ..default()
    });
    let lottery_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.70, 0.12), // Borracha natural colorida (amarelo-laranja das bolas de sorteio)
        perceptual_roughness: 0.45,                // Borracha vulcanizada semifosca com selante
        reflectance: 0.40,
        ..default()
    });
    let lottery_accent = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.10, 0.28), // Tinta escura dos números impressos
        perceptual_roughness: 0.55,
        reflectance: 0.30,
        ..default()
    });
    let visual_mats_res = BallVisualMaterials {
        football_body,
        football_seams,
        futsal_body,
        futsal_seams,
        basketball_body,
        basketball_seams,
        table_tennis_body,
        table_tennis_seams,
        golf_body,
        golf_dimples,
        tennis_body,
        tennis_seams,
        volleyball_body,
        volleyball_panels,
        baseball_body,
        baseball_seams,
        superball_body,
        superball_accent,
        lottery_body,
        lottery_accent,
    };

    let (initial_body, initial_seams) = match profile.category {
        BallCategory::FootballField => (&visual_mats_res.football_body, &visual_mats_res.football_seams),
        BallCategory::Futsal => (&visual_mats_res.futsal_body, &visual_mats_res.futsal_seams),
        BallCategory::Basketball => (&visual_mats_res.basketball_body, &visual_mats_res.basketball_seams),
        BallCategory::TableTennis => (&visual_mats_res.table_tennis_body, &visual_mats_res.table_tennis_seams),
        BallCategory::Golf => (&visual_mats_res.golf_body, &visual_mats_res.golf_dimples),
        BallCategory::Tennis => (&visual_mats_res.tennis_body, &visual_mats_res.tennis_seams),
        BallCategory::Volleyball => (&visual_mats_res.volleyball_body, &visual_mats_res.volleyball_panels),
        BallCategory::Baseball => (&visual_mats_res.baseball_body, &visual_mats_res.baseball_seams),
        BallCategory::SuperBall => (&visual_mats_res.superball_body, &visual_mats_res.superball_accent),
        BallCategory::LotteryDraw => (&visual_mats_res.lottery_body, &visual_mats_res.lottery_accent),
    };
    let initial_body = initial_body.clone();
    let initial_seams = initial_seams.clone();

    commands.insert_resource(visual_mats_res);

    let seam_ring_mesh = meshes.add(Torus::new(r * 0.985, r * 0.018));
    let pentagon_patch_mesh = meshes.add(Sphere::new(r * 0.34));

    let ball_entity = commands
        .spawn((
            Mesh3d(meshes.add(Sphere::new(r).mesh().ico(5).unwrap())),
            MeshMaterial3d(initial_body),
            Transform::from_xyz(kin.pos.x as f32, kin.pos.y as f32, kin.pos.z as f32),
            ActiveBall {
                profile,
                kin,
                cond,
                gpu_deform,
            },
            BallVisualBody,
            Visibility::Inherited,
        ))
        .id();

    let band_rotations = [
        Quat::IDENTITY,
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
    ];
    for q in band_rotations {
        let child = commands
            .spawn((
                Mesh3d(seam_ring_mesh.clone()),
                MeshMaterial3d(initial_seams.clone()),
                Transform::from_rotation(q),
                BallVisualSeams,
                Visibility::Inherited,
            ))
            .id();
        commands.entity(ball_entity).add_child(child);
    }

    let patch_offsets = [
        Vec3::new(0.0, r * 0.72, 0.0),
        Vec3::new(0.0, -r * 0.72, 0.0),
        Vec3::new(r * 0.72, 0.0, 0.0),
        Vec3::new(-r * 0.72, 0.0, 0.0),
        Vec3::new(0.0, 0.0, r * 0.72),
        Vec3::new(0.0, 0.0, -r * 0.72),
    ];
    for offset in patch_offsets {
        let child = commands
            .spawn((
                Mesh3d(pentagon_patch_mesh.clone()),
                MeshMaterial3d(initial_seams.clone()),
                Transform::from_translation(offset),
                BallVisualSeams,
                Visibility::Inherited,
            ))
            .id();
        commands.entity(ball_entity).add_child(child);
    }
}

// ============================================================================
// 4. CONTROLES INTERATIVOS: POSIÇÃO LATERAL LIVRE, ALTURA ILIMITADA E TUNING DE COR/IMPULSO
// ============================================================================

fn handle_calibration_inputs(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut sim: ResMut<RoomSimulationState>,
    mut q_ball: Query<&mut ActiveBall>,
    visual_mats: Option<Res<BallVisualMaterials>>,
    mut q_body_mat: Query<&mut MeshMaterial3d<StandardMaterial>, With<BallVisualBody>>,
    mut q_seam_mat: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (With<BallVisualSeams>, Without<BallVisualBody>),
    >,
) {
    let Ok(mut ball) = q_ball.single_mut() else {
        return;
    };
    let dt = time.delta_secs_f64();
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let rate = if shift { 4.5 } else { 1.0 };
    let mut config_changed = false;

    // 0. ALTERNÂNCIA DINÂMICA DE BOLA (B ou 0)
    if keys.just_pressed(KeyCode::KeyB) || keys.just_pressed(KeyCode::Digit0) {
        sim.active_ball_index = (sim.active_ball_index + 1) % ALL_BALL_PROFILES.len();
        let new_profile = ALL_BALL_PROFILES[sim.active_ball_index];
        ball.profile = new_profile;
        ball.cond = BallCondition::from_profile(new_profile, 42);

        if let Some(mats) = &visual_mats {
            let (body_mat, seam_mat) = match new_profile.category {
                BallCategory::FootballField => (&mats.football_body, &mats.football_seams),
                BallCategory::Futsal => (&mats.futsal_body, &mats.futsal_seams),
                BallCategory::Basketball => (&mats.basketball_body, &mats.basketball_seams),
                BallCategory::TableTennis => (&mats.table_tennis_body, &mats.table_tennis_seams),
                BallCategory::Golf => (&mats.golf_body, &mats.golf_dimples),
                BallCategory::Tennis => (&mats.tennis_body, &mats.tennis_seams),
                BallCategory::Volleyball => (&mats.volleyball_body, &mats.volleyball_panels),
                BallCategory::Baseball => (&mats.baseball_body, &mats.baseball_seams),
                BallCategory::SuperBall => (&mats.superball_body, &mats.superball_accent),
                BallCategory::LotteryDraw => (&mats.lottery_body, &mats.lottery_accent),
            };
            for mut m in &mut q_body_mat {
                m.0 = body_mat.clone();
            }
            for mut m in &mut q_seam_mat {
                m.0 = seam_mat.clone();
            }
        }

        let launch = sim.launch.clone();
        let profile = ball.profile;
        let ActiveBall {
            kin,
            cond,
            gpu_deform,
            ..
        } = &mut *ball;
        launch.execute_on_ball(profile, kin, cond, gpu_deform);
        sim.reset_telemetry(ball.kin.pos.y, ball.profile.radius, profile.name, &ball.cond);
        config_changed = true;
    }

    // 1. Disparo / Soltura (ESPAÇO), Reset na Mira (R) e Pausa (P)
    if keys.just_pressed(KeyCode::Space) {
        if sim.paused {
            sim.paused = false;
        } else {
            let launch = sim.launch.clone();
            let profile = ball.profile;
            let ActiveBall {
                kin,
                cond,
                gpu_deform,
                ..
            } = &mut *ball;
            launch.execute_on_ball(profile, kin, cond, gpu_deform);
            sim.reset_telemetry(ball.kin.pos.y, ball.profile.radius, profile.name, &ball.cond);
            sim.paused = false;
        }
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let launch = sim.launch.clone();
        let profile = ball.profile;
        let ActiveBall {
            kin,
            cond,
            gpu_deform,
            ..
        } = &mut *ball;
        launch.execute_on_ball(profile, kin, cond, gpu_deform);
        sim.reset_telemetry(ball.kin.pos.y, ball.profile.radius, profile.name, &ball.cond);
        sim.paused = true;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        sim.paused = !sim.paused;
    }

    // 2. Alternar Teto/Paredes (T = Céu Aberto Sem Limite de Altura vs Sala Fechada), Câmera Lenta (C), Câmera Seguir Bola (8), Contato Contínuo (Y) e Ocultar/Exibir HUD (X, F10, F9)
    if keys.just_pressed(KeyCode::KeyT) {
        sim.open_sky_mode = !sim.open_sky_mode;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        sim.time_scale = toggle_slow_motion(sim.time_scale);
    }
    if keys.just_pressed(KeyCode::Digit8) {
        sim.camera_follow_ball = !sim.camera_follow_ball;
    }
    if keys.just_pressed(KeyCode::KeyY) {
        sim.use_continuous_contact = !sim.use_continuous_contact;
    }
    if keys.just_pressed(KeyCode::KeyX)
        || keys.just_pressed(KeyCode::F10)
        || keys.just_pressed(KeyCode::F9)
    {
        sim.show_hud = !sim.show_hud;
    }

    // 3. Alternar Ferramenta (TAB), Adulto/Criança (M), Piso Concreto/Grama (G), Tamanho Sala (9)
    if keys.just_pressed(KeyCode::Tab) {
        let idx = InteractorTool::ALL
            .iter()
            .position(|&t| t == sim.launch.tool)
            .unwrap_or(0);
        sim.launch.tool = InteractorTool::ALL[(idx + 1) % InteractorTool::ALL.len()];
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        sim.launch.agent_age = match sim.launch.agent_age {
            AgentAgeGroup::Adult => AgentAgeGroup::Child,
            AgentAgeGroup::Child => AgentAgeGroup::Adult,
        };
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        sim.use_turf_floor = !sim.use_turf_floor;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit9) {
        if (sim.room_size.x - 3.0).abs() < 0.1 {
            sim.room_size = DVec3::new(6.0, 4.0, 8.0);
        } else {
            sim.room_size = DVec3::new(3.0, 3.0, 3.0);
        }
        config_changed = true;
    }

    // 4. Presets Rápidos de Calibração (Teclas 1 a 7)
    if keys.just_pressed(KeyCode::Digit1) {
        // [1] Queda Livre FIFA 2.00m (Sala Fechada)
        sim.open_sky_mode = false;
        sim.camera_follow_ball = false;
        sim.launch.tool = InteractorTool::FreeDrop;
        sim.launch.spawn_pos = DVec3::new(0.0, 2.00 + ball.profile.radius, 0.0);
        sim.launch.speed_m_s = 0.0;
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 0.0;
        sim.launch.gyrospin_rpm = 0.0;
        sim.use_turf_floor = false;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit2) {
        // [2] Falta Curva Magnus
        sim.open_sky_mode = false;
        sim.camera_follow_ball = false;
        sim.launch.tool = InteractorTool::DirectLaunch;
        sim.launch.spawn_pos = DVec3::new(-0.8, 0.65, -3.2);
        sim.launch.yaw_deg = 12.0;
        sim.launch.pitch_deg = 14.0;
        sim.launch.speed_m_s = 22.0;
        sim.launch.topspin_rpm = 250.0;
        sim.launch.sidespin_rpm = -650.0;
        sim.launch.gyrospin_rpm = 0.0;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit3) {
        // [3] Knuckleball ("Folha Seca")
        sim.open_sky_mode = false;
        sim.camera_follow_ball = false;
        sim.launch.tool = InteractorTool::DirectLaunch;
        sim.launch.spawn_pos = DVec3::new(0.0, 0.85, -3.2);
        sim.launch.yaw_deg = 0.0;
        sim.launch.pitch_deg = 11.0;
        sim.launch.speed_m_s = 20.5;
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 2.0;
        sim.launch.gyrospin_rpm = 0.0;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit4) {
        // [4] Chute de Trivela Excêntrico
        sim.open_sky_mode = false;
        sim.camera_follow_ball = false;
        sim.launch.tool = InteractorTool::FootOutside;
        sim.launch.spawn_pos = DVec3::new(0.6, 0.25, -3.2);
        sim.launch.yaw_deg = -10.0;
        sim.launch.pitch_deg = 16.0;
        sim.launch.speed_m_s = 24.0;
        sim.launch.eccentric_horizontal_ratio = 0.42;
        sim.launch.eccentric_vertical_ratio = -0.15;
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 0.0;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit5) {
        // [5] Embaixadinha Vertical
        sim.open_sky_mode = false;
        sim.camera_follow_ball = false;
        sim.launch.tool = InteractorTool::FootInside;
        sim.launch.spawn_pos = DVec3::new(0.0, 0.45, 0.0);
        sim.launch.yaw_deg = 0.0;
        sim.launch.pitch_deg = 86.0;
        sim.launch.speed_m_s = 5.2;
        sim.launch.eccentric_horizontal_ratio = 0.05;
        sim.launch.eccentric_vertical_ratio = 0.0;
        sim.launch.topspin_rpm = -60.0;
        sim.launch.sidespin_rpm = 0.0;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit6) {
        // [6] Queda Livre Alta de 15.0m (Fora da sala em X = +4.5m, Sem Limite de Altura!)
        sim.open_sky_mode = true;
        sim.camera_follow_ball = true;
        sim.launch.tool = InteractorTool::FreeDrop;
        sim.launch.spawn_pos = DVec3::new(4.5, 15.00 + ball.profile.radius, 0.0);
        sim.launch.speed_m_s = 0.0;
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 0.0;
        sim.launch.gyrospin_rpm = 0.0;
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::Digit7) {
        // [7] Queda Extrema de 35.0m (Prédio de ~11 andares, Fora da sala em X = +4.5m, Sem Limite de Altura!)
        sim.open_sky_mode = true;
        sim.camera_follow_ball = true;
        sim.launch.tool = InteractorTool::FreeDrop;
        sim.launch.spawn_pos = DVec3::new(4.5, 35.00 + ball.profile.radius, 0.0);
        sim.launch.speed_m_s = 0.0;
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 0.0;
        sim.launch.gyrospin_rpm = 0.0;
        config_changed = true;
    }

    // 5. Posição Inicial Lateral X/Z (F/H = Esquerda/Direita X, T_alt -> V/B_alt -> usamos N/M ou Home/End/Delete/PageDown? Vamos usar H/F e T/G? Não: F/H para X e V/N para Z!)
    // F = move X para a esquerda (-X), H = move X para a direita (+X) (permite tirar a bola de dentro da sala!)
    if keys.pressed(KeyCode::KeyF) {
        sim.launch.spawn_pos.x = (sim.launch.spawn_pos.x - 2.5 * rate * dt).clamp(-25.0, 25.0);
        // Se tirou a bola para fora das paredes da sala, ativa automaticamente o modo sem teto/paredes!
        if sim.launch.spawn_pos.x.abs() > sim.room_size.x * 0.5 - ball.profile.radius {
            sim.open_sky_mode = true;
        }
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyH) {
        sim.launch.spawn_pos.x = (sim.launch.spawn_pos.x + 2.5 * rate * dt).clamp(-25.0, 25.0);
        if sim.launch.spawn_pos.x.abs() > sim.room_size.x * 0.5 - ball.profile.radius {
            sim.open_sky_mode = true;
        }
        config_changed = true;
    }
    // V = move Z para trás (-Z), N = move Z para frente (+Z)
    if keys.pressed(KeyCode::KeyV) {
        sim.launch.spawn_pos.z = (sim.launch.spawn_pos.z - 2.5 * rate * dt).clamp(-25.0, 25.0);
        if sim.launch.spawn_pos.z.abs() > sim.room_size.z * 0.5 - ball.profile.radius {
            sim.open_sky_mode = true;
        }
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyN) {
        sim.launch.spawn_pos.z = (sim.launch.spawn_pos.z + 2.5 * rate * dt).clamp(-25.0, 25.0);
        if sim.launch.spawn_pos.z.abs() > sim.room_size.z * 0.5 - ball.profile.radius {
            sim.open_sky_mode = true;
        }
        config_changed = true;
    }

    // 6. Altura Inicial Y (E = sobe, Q = desce — SEM LIMITE DE ALTURA quando em Céu Aberto ou se passar do teto!)
    if keys.pressed(KeyCode::KeyE) {
        let step_y = if sim.launch.spawn_pos.y > 5.0 {
            6.0 * rate * dt
        } else {
            1.8 * rate * dt
        };
        sim.launch.spawn_pos.y = (sim.launch.spawn_pos.y + step_y).clamp(ball.profile.radius, 200.0);
        if sim.launch.spawn_pos.y > sim.room_size.y - ball.profile.radius {
            sim.open_sky_mode = true;
        }
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyQ) {
        let step_y = if sim.launch.spawn_pos.y > 5.0 {
            6.0 * rate * dt
        } else {
            1.8 * rate * dt
        };
        sim.launch.spawn_pos.y = (sim.launch.spawn_pos.y - step_y).clamp(ball.profile.radius, 200.0);
        config_changed = true;
    }

    // 7. Direção Mira (Setas), Velocidade/Força (W/S) e Rotação 3D (I/K, J/L, U/O, Z)
    if keys.pressed(KeyCode::ArrowLeft) {
        sim.launch.yaw_deg -= 45.0 * rate * dt;
        config_changed = true;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        sim.launch.yaw_deg += 45.0 * rate * dt;
        config_changed = true;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        sim.launch.pitch_deg = (sim.launch.pitch_deg + 40.0 * rate * dt).clamp(-89.0, 89.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        sim.launch.pitch_deg = (sim.launch.pitch_deg - 40.0 * rate * dt).clamp(-89.0, 89.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyW) {
        sim.launch.speed_m_s = (sim.launch.speed_m_s + 10.0 * rate * dt).clamp(0.0, 50.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyS) {
        sim.launch.speed_m_s = (sim.launch.speed_m_s - 10.0 * rate * dt).clamp(0.0, 50.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyI) {
        sim.launch.topspin_rpm =
            (sim.launch.topspin_rpm + 240.0 * rate * dt).clamp(-1800.0, 1800.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyK) {
        sim.launch.topspin_rpm =
            (sim.launch.topspin_rpm - 240.0 * rate * dt).clamp(-1800.0, 1800.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyJ) {
        sim.launch.sidespin_rpm =
            (sim.launch.sidespin_rpm - 240.0 * rate * dt).clamp(-1800.0, 1800.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyL) {
        sim.launch.sidespin_rpm =
            (sim.launch.sidespin_rpm + 240.0 * rate * dt).clamp(-1800.0, 1800.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyU) {
        sim.launch.gyrospin_rpm =
            (sim.launch.gyrospin_rpm - 240.0 * rate * dt).clamp(-1800.0, 1800.0);
        config_changed = true;
    }
    if keys.pressed(KeyCode::KeyO) {
        sim.launch.gyrospin_rpm =
            (sim.launch.gyrospin_rpm + 240.0 * rate * dt).clamp(-1800.0, 1800.0);
        config_changed = true;
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 0.0;
        sim.launch.gyrospin_rpm = 0.0;
        sim.launch.eccentric_horizontal_ratio = 0.0;
        sim.launch.eccentric_vertical_ratio = 0.0;
        config_changed = true;
    }

    // 8. TUNING AO VIVO DAS VARIÁVEIS DE IMPULSO / REBOTE / ARRASTO:
    // - F1 / F2: Escala do COR Base (`cor_scale`: controla a elasticidade/impulso geral do quique)
    // - F3 / F4: Perda de COR em Alta Velocidade (`high_speed_cor_loss_scale`: controla o quanto a bola "amortece" ou "explode" ao cair de muito alto!)
    // - F5 / F6: Escala de Arrasto do Ar (`drag_scale`: controla a velocidade terminal da queda)
    // - F7 / F8: Ganho de Impulso/Aceleração por Amassamento (`squash_impulse_boost`: quanto mais amassa, mais impulso ganha na volta!)
    // - [ / ]: Pressão Interna da bola (bar)
    if keys.pressed(KeyCode::F1) {
        ball.cond.cor_scale = (ball.cond.cor_scale - 0.15 * dt).clamp(0.50, 1.35);
    }
    if keys.pressed(KeyCode::F2) {
        ball.cond.cor_scale = (ball.cond.cor_scale + 0.15 * dt).clamp(0.50, 1.35);
    }
    if keys.pressed(KeyCode::F3) {
        ball.cond.high_speed_cor_loss_scale =
            (ball.cond.high_speed_cor_loss_scale - 0.50 * dt).clamp(0.0, 3.0);
    }
    if keys.pressed(KeyCode::F4) {
        ball.cond.high_speed_cor_loss_scale =
            (ball.cond.high_speed_cor_loss_scale + 0.50 * dt).clamp(0.0, 3.0);
    }
    if keys.pressed(KeyCode::F5) {
        ball.cond.drag_scale = (ball.cond.drag_scale - 0.40 * dt).clamp(0.0, 3.0);
    }
    if keys.pressed(KeyCode::F6) {
        ball.cond.drag_scale = (ball.cond.drag_scale + 0.40 * dt).clamp(0.0, 3.0);
    }
    if keys.pressed(KeyCode::F7) {
        ball.cond.squash_impulse_boost =
            (ball.cond.squash_impulse_boost - 0.40 * dt).clamp(0.0, 2.50);
    }
    if keys.pressed(KeyCode::F8) {
        ball.cond.squash_impulse_boost =
            (ball.cond.squash_impulse_boost + 0.40 * dt).clamp(0.0, 2.50);
    }
    // [ / ] (pressão) e - / + (escala de tempo) ficam em `handle_character_shortcuts`.

    // 9. FERRAMENTAS PARA AGENTES DE IA & EXPORTACAO DE TELEMETRIA
    // - F11: Dispara a Bateria de Calibracao Completa para IA (Gera score e salva telemetry/ai_calibration_report.json)
    // - F12: Exporta todos os dados do voo/quiques atuais em JSON, CSV e JSONL (telemetry/)
    if keys.just_pressed(KeyCode::F11) {
        let report = run_ai_calibration_suite(ball.profile);
        report.print_ai_summary();
        let path = "telemetry/ai_calibration_report.json";
        if let Err(e) = report.save_report(path) {
            eprintln!("[ERROR] Falha ao salvar relatorio: {}", e);
        } else {
            println!(
                "[AI_TELEMETRY:REPORT_SAVED] Salvo em \"{}\" | Score: {:.1}%",
                path, report.overall_score_pct
            );
        }
        sim.last_calibration_score = Some(report.overall_score_pct);
    }
    if keys.just_pressed(KeyCode::F12) {
        sim.session_telemetry.total_flight_time_s = sim.flight_time_s;
        sim.session_telemetry.max_height_m = sim.peak_height_m;
        sim.session_telemetry.max_speed_m_s = sim.max_speed_m_s;
        let _ = sim.session_telemetry.save_all_formats("telemetry");
    }

    if config_changed && sim.paused {
        let launch = sim.launch.clone();
        let profile = ball.profile;
        let ActiveBall {
            kin,
            cond,
            gpu_deform,
            ..
        } = &mut *ball;
        launch.execute_on_ball(profile, kin, cond, gpu_deform);
        sim.reset_telemetry(ball.kin.pos.y, ball.profile.radius, profile.name, &ball.cond);
    }
}

const SLOW_MOTION_SCALE: f64 = 0.25;
const MIN_TIME_SCALE: f64 = 0.0625;
const MAX_TIME_SCALE: f64 = 2.0;

/// `C`: alterna entre a velocidade normal e a câmera lenta (¼), como nos spikes.
/// Qualquer escala diferente de 1x volta para 1x.
fn toggle_slow_motion(time_scale: f64) -> f64 {
    if (time_scale - 1.0).abs() < 1e-9 {
        SLOW_MOTION_SCALE
    } else {
        1.0
    }
}

/// Atalhos de símbolo lidos pelo caractere digitado, e não pela posição física da tecla:
/// funcionam em qualquer layout (ABNT2 incluso) e no teclado numérico.
/// `-` divide e `+`/`=` dobram a escala de tempo; `[`/`]` ajustam a pressão interna.
fn apply_character_shortcuts(
    keys: &ButtonInput<Key>,
    time_scale: &mut f64,
    gauge_pressure_bar: Option<&mut f64>,
    dt: f64,
) {
    let character = |c: &str| Key::Character(c.into());
    if keys.just_pressed(character("-")) {
        *time_scale = (*time_scale * 0.5).max(MIN_TIME_SCALE);
    }
    if keys.just_pressed(character("+")) || keys.just_pressed(character("=")) {
        *time_scale = (*time_scale * 2.0).min(MAX_TIME_SCALE);
    }
    if let Some(pressure) = gauge_pressure_bar {
        if keys.pressed(character("[")) {
            *pressure = (*pressure - 0.3 * dt).clamp(0.20, 1.50);
        }
        if keys.pressed(character("]")) {
            *pressure = (*pressure + 0.3 * dt).clamp(0.20, 1.50);
        }
    }
}

fn handle_character_shortcuts(
    keys: Res<ButtonInput<Key>>,
    time: Res<Time>,
    mut sim: ResMut<RoomSimulationState>,
    mut q_ball: Query<&mut ActiveBall>,
) {
    let mut ball = q_ball.single_mut().ok();
    apply_character_shortcuts(
        &keys,
        &mut sim.time_scale,
        ball.as_mut().map(|ball| &mut ball.cond.gauge_pressure_bar),
        time.delta_secs_f64(),
    );
}

// ============================================================================
// 5. STEP FÍSICO (FIXEDUPDATE) E TELEMETRIA DE IMPACTO NO QUICAR
// ============================================================================

fn step_physics_fixed(
    time_fixed: Res<Time<Fixed>>,
    mut sim: ResMut<RoomSimulationState>,
    mut q_ball: Query<&mut ActiveBall>,
    mut performance: Option<ResMut<performance_telemetry::PerformanceTelemetry>>,
    mut contact_bodies: Option<ResMut<BallContactBodies>>,
) {
    let Ok(mut ball) = q_ball.single_mut() else {
        return;
    };

    ball.kin.save_previous_step();
    if sim.paused {
        return;
    }

    let planes = sim.build_planes();
    let env = sim.env;
    let total_dt = time_fixed.delta_secs_f64() * sim.time_scale;
    let substeps = 4;
    let sub_dt = total_dt / (substeps as f64);
    if let Some(performance) = performance.as_deref_mut() {
        performance.record_substeps(substeps);
    }

    let profile = ball.profile;
    let use_continuous = sim.use_continuous_contact;

    for _ in 0..substeps {
        let prev_bounces = ball.cond.completed_bounce_count;
        {
            let ActiveBall {
                kin,
                cond,
                gpu_deform,
                ..
            } = &mut *ball;
            if let Some(bodies) = contact_bodies.as_deref_mut() {
                step_ball_with_bodies(
                    profile,
                    kin,
                    cond,
                    gpu_deform,
                    &planes,
                    &mut bodies.0,
                    &env,
                    sub_dt,
                    use_continuous,
                );
            } else {
                step_single_ball(
                    profile,
                    kin,
                    cond,
                    gpu_deform,
                    &planes,
                    &env,
                    sub_dt,
                    use_continuous,
                );
            }
        }

        // Quando um quique no piso termina (seja contínuo após os ~9.5ms de descompressão, seja instantâneo)
        if ball.cond.completed_bounce_count > prev_bounces {
            let v_imp = ball.cond.last_impact_speed;
            let v_out = ball.cond.last_rebound_speed;
            let j_n = profile.mass * (v_imp + v_out);
            let floor_mat = planes[0].material;
            let theo_cor = compute_effective_cor(profile, &ball.cond, &floor_mat, v_imp);
            let err_pct = ((ball.cond.last_effective_cor - theo_cor).abs() / theo_cor.max(0.1)) * 100.0;

            sim.bounce_count = ball.cond.completed_bounce_count;
            sim.last_impact_speed_m_s = v_imp;
            sim.last_rebound_speed_m_s = v_out;
            sim.last_effective_cor = ball.cond.last_effective_cor;
            sim.last_normal_impulse_ns = j_n;
            sim.last_peak_accel_g = ball.cond.last_peak_accel_g;
            sim.max_compression_cm = sim
                .max_compression_cm
                .max(ball.cond.last_max_compression * 100.0);
            sim.current_bounce_peak_m = 0.0;
            sim.ascending_after_bounce = true;

            let impact_rec = ImpactTelemetry {
                bounce_index: sim.bounce_count,
                time_s: sim.flight_time_s,
                v_impact_normal: v_imp,
                v_rebound_normal: v_out,
                v_impact_tangent: 0.0,
                v_rebound_tangent: 0.0,
                cor_measured: ball.cond.last_effective_cor,
                cor_theoretical: theo_cor,
                cor_error_pct: err_pct,
                max_compression_cm: ball.cond.last_max_compression * 100.0,
                peak_accel_g: ball.cond.last_peak_accel_g,
                normal_impulse_ns: j_n,
                contact_duration_ms: ball.cond.last_contact_duration * 1000.0,
                surface_name: if sim.use_turf_floor {
                    "NaturalTurf".into()
                } else {
                    "Concrete".into()
                },
                continuous_mode: sim.use_continuous_contact,
                squash_boost: ball.cond.squash_impulse_boost,
                pressure_bar: ball.cond.gauge_pressure_bar,
            };
            impact_rec.print_ai_log();
            sim.session_telemetry.impacts.push(impact_rec);
        }
    }

    sim.last_contact_duration_ms = ball.cond.last_contact_duration * 1000.0;
    sim.flight_time_s += total_dt;
    let base_h = (ball.kin.pos.y - profile.radius).max(0.0);
    sim.peak_height_m = sim.peak_height_m.max(base_h);
    sim.max_speed_m_s = sim.max_speed_m_s.max(ball.kin.vel.length());

    if ball.gpu_deform.active_count > 0 {
        let h = ball.gpu_deform.contact_planes[0][3] as f64;
        let delta_cm = ((profile.radius - h) * 100.0).max(0.0);
        sim.max_compression_cm = sim.max_compression_cm.max(delta_cm);
    }

    if sim.ascending_after_bounce {
        if ball.kin.vel.y >= 0.0 || ball.cond.in_continuous_contact() {
            sim.current_bounce_peak_m = sim.current_bounce_peak_m.max(base_h);
            if sim.bounce_count == 1 {
                sim.first_rebound_height_m = sim.first_rebound_height_m.max(base_h);
            }
        } else {
            // Atingiu o ápice do rebote! Registra dados para a IA
            sim.ascending_after_bounce = false;
            let apex_h = sim.current_bounce_peak_m;
            let drop_h = sim.peak_height_m;
            let theo_h = drop_h * sim.last_effective_cor * sim.last_effective_cor;
            let (target_min, target_max) = match ball.profile.category {
                BallCategory::FootballField => (1.35, 1.55),
                BallCategory::Futsal => (0.55, 0.65),
                BallCategory::Basketball => (1.05, 1.25),
                BallCategory::TableTennis => (0.95, 1.20),
                BallCategory::Golf => (1.30, 1.45),
                BallCategory::Tennis => (1.00, 1.20),
                BallCategory::Volleyball => (1.00, 1.25),
                BallCategory::Baseball => (0.62, 0.80),
                BallCategory::SuperBall => (1.40, 1.65),
                BallCategory::LotteryDraw => (1.19, 1.42),
            };
            let fifa_pass = if sim.bounce_count == 1 && (1.95..=2.05).contains(&drop_h) {
                apex_h >= target_min && apex_h <= target_max
            } else {
                true
            };
            let apex_rec = ApexTelemetry {
                bounce_index: sim.bounce_count,
                time_s: sim.flight_time_s,
                apex_height_m: apex_h,
                theoretical_apex_m: theo_h,
                rebound_ratio: if drop_h > 0.01 { apex_h / drop_h } else { 0.0 },
                fifa_target_min_m: target_min,
                fifa_target_max_m: target_max,
                fifa_pass,
            };
            apex_rec.print_ai_log();
            sim.session_telemetry.apexes.push(apex_rec);
        }
    }

    // Auto-salva os dados quando a bola para e entra em repouso
    if sim.autosave_enabled
        && ball.kin.is_sleeping
        && !sim.session_telemetry.impacts.is_empty()
        && sim.session_telemetry.total_flight_time_s == 0.0
    {
        sim.session_telemetry.total_flight_time_s = sim.flight_time_s;
        sim.session_telemetry.max_height_m = sim.peak_height_m;
        sim.session_telemetry.max_speed_m_s = sim.max_speed_m_s;
        let _ = sim.session_telemetry.save_all_formats("telemetry");
    }

    let curr_pos = Vec3::new(
        ball.kin.pos.x as f32,
        ball.kin.pos.y as f32,
        ball.kin.pos.z as f32,
    );
    if sim
        .trail
        .back()
        .is_none_or(|last| last.distance(curr_pos) > 0.05)
    {
        if sim.trail.len() >= 600 {
            sim.trail.pop_front();
        }
        sim.trail.push_back(curr_pos);
    }
}

fn interpolate_ball_visuals(
    time_fixed: Res<Time<Fixed>>,
    mut q_ball: Query<(&ActiveBall, &mut Transform)>,
) {
    let alpha = time_fixed.overstep_fraction_f64();
    for (ball, mut transform) in &mut q_ball {
        let (p, q) = interpolate_render_transform(&ball.kin, alpha);
        transform.translation = Vec3::from_array(p);
        transform.rotation = Quat::from_xyzw(q[0], q[1], q[2], q[3]);

        let radius_scale = (ball.profile.radius as f32) / (CANONICAL_FOOTBALL.radius as f32);

        if ball.gpu_deform.active_count > 0 {
            let h = ball.gpu_deform.contact_planes[0][3];
            let r = ball.profile.radius as f32;
            let ratio = (h / r).clamp(0.65, 1.0);
            let bulge = 1.0 + (1.0 - ratio) * 0.48;
            transform.scale = Vec3::new(
                bulge * radius_scale,
                ratio * radius_scale,
                bulge * radius_scale,
            );
        } else {
            transform.scale = Vec3::splat(radius_scale);
        }
    }
}

// ============================================================================
// 6. GIZMOS 3D: SALA FECHADA, TORRE GRADUADA ATÉ 50m E PREVIEW
// ============================================================================

fn draw_room_and_trajectory_gizmos(
    mut gizmos: Gizmos,
    sim: Res<RoomSimulationState>,
    q_ball: Query<&ActiveBall>,
) {
    let Ok(ball) = q_ball.single() else {
        return;
    };

    let hw = (sim.room_size.x * 0.5) as f32;
    let h = sim.room_size.y as f32;
    let hd = (sim.room_size.z * 0.5) as f32;

    // 1. Wireframe da Sala (Cinza tracejado/translúcido se estiver em modo Céu Aberto, Azul se Sala Fechada)
    let room_color = if sim.open_sky_mode {
        Color::srgba(0.4, 0.4, 0.4, 0.22)
    } else {
        Color::srgba(0.45, 0.65, 0.85, 0.60)
    };
    let corners = [
        Vec3::new(-hw, 0.0, -hd),
        Vec3::new(hw, 0.0, -hd),
        Vec3::new(hw, 0.0, hd),
        Vec3::new(-hw, 0.0, hd),
        Vec3::new(-hw, h, -hd),
        Vec3::new(hw, h, -hd),
        Vec3::new(hw, h, hd),
        Vec3::new(-hw, h, hd),
    ];
    for i in 0..4 {
        gizmos.line(corners[i], corners[(i + 1) % 4], room_color);
        gizmos.line(corners[i + 4], corners[((i + 1) % 4) + 4], room_color);
        gizmos.line(corners[i], corners[i + 4], room_color);
    }

    // 2. Régua Vertical Ao Lado da Posição Inicial X/Z da Bola (vai até a altura da bola!)
    let spawn_x = sim.launch.spawn_pos.x as f32;
    let spawn_z = sim.launch.spawn_pos.z as f32;
    let ruler_x = spawn_x - 0.45;
    let max_ruler_h = (sim.launch.spawn_pos.y as f32 + 1.0).max(4.0);

    gizmos.line(
        Vec3::new(ruler_x, 0.0, spawn_z),
        Vec3::new(ruler_x, max_ruler_h, spawn_z),
        Color::srgb(0.65, 0.65, 0.65),
    );
    // Marcações de 1 em 1 metro até 10m, e de 5 em 5 metros acima de 10m
    let mut m = 1.0_f32;
    while m <= max_ruler_h {
        let tick_w = if (m % 5.0).abs() < 0.01 { 0.28 } else { 0.12 };
        let col = if (m - 2.0).abs() < 0.01 {
            Color::from(GOLD)
        } else if (m % 5.0).abs() < 0.01 {
            Color::from(AQUA)
        } else {
            Color::srgb(0.55, 0.55, 0.55)
        };
        gizmos.line(
            Vec3::new(ruler_x - tick_w, m, spawn_z),
            Vec3::new(ruler_x + tick_w, m, spawn_z),
            col,
        );
        m += if m >= 10.0 { 5.0 } else { 1.0 };
    }
    // Faixa verde regulamentar adaptativa (Campo: 1.35m..1.55m; Futsal: 0.55m..0.65m; Basquete: 1.05m..1.25m; Ping-Pong: 1.35m..1.58m)
    let (target_min, target_max) = match ball.profile.category {
        BallCategory::FootballField => (1.35, 1.55),
        BallCategory::Futsal => (0.55, 0.65),
        BallCategory::Basketball => (1.05, 1.25),
        BallCategory::TableTennis => (0.95, 1.20),
        BallCategory::Golf => (1.30, 1.45),
        BallCategory::Tennis => (1.00, 1.20),
        BallCategory::Volleyball => (1.00, 1.25),
        BallCategory::Baseball => (0.62, 0.80),
        BallCategory::SuperBall => (1.40, 1.65),
        BallCategory::LotteryDraw => (1.19, 1.42),
    };
    gizmos.line(
        Vec3::new(ruler_x - 0.18, target_min, spawn_z),
        Vec3::new(ruler_x + 0.18, target_min, spawn_z),
        LIME,
    );
    gizmos.line(
        Vec3::new(ruler_x - 0.18, target_max, spawn_z),
        Vec3::new(ruler_x + 0.18, target_max, spawn_z),
        LIME,
    );

    // Marcador horizontal laranja no pico do 1º rebote e amarelo no pico do rebote atual
    if sim.first_rebound_height_m > 0.05 {
        let ry = sim.first_rebound_height_m as f32;
        gizmos.line(
            Vec3::new(spawn_x - 0.5, ry, spawn_z),
            Vec3::new(spawn_x + 0.5, ry, spawn_z),
            ORANGE_RED,
        );
    }
    if sim.current_bounce_peak_m > 0.05 {
        let cy = sim.current_bounce_peak_m as f32;
        gizmos.line(
            Vec3::new(spawn_x - 0.35, cy, spawn_z),
            Vec3::new(spawn_x + 0.35, cy, spawn_z),
            YELLOW,
        );
    }

    // 3. Sombra/Alvo no piso exatamente abaixo da bola (para enxergar onde ela vai cair de grandes alturas!)
    let ball_pos = Vec3::new(
        ball.kin.pos.x as f32,
        ball.kin.pos.y as f32,
        ball.kin.pos.z as f32,
    );
    gizmos.circle(
        Isometry3d::new(
            Vec3::new(ball_pos.x, 0.005, ball_pos.z),
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        ),
        ball.profile.radius as f32,
        Color::srgba(0.1, 0.9, 1.0, 0.55),
    );

    // 4. Trilha percorrida
    for pair in sim.trail.iter().zip(sim.trail.iter().skip(1)) {
        gizmos.line(*pair.0, *pair.1, Color::srgb(1.0, 0.65, 0.15));
    }

    // 5. Vetor de Velocidade e Spin
    let v_vec = Vec3::new(
        ball.kin.vel.x as f32,
        ball.kin.vel.y as f32,
        ball.kin.vel.z as f32,
    );
    if v_vec.length() > 0.15 {
        gizmos.arrow(ball_pos, ball_pos + v_vec * 0.08, SPRING_GREEN);
    }
    let w_vec = Vec3::new(
        ball.kin.omega.x as f32,
        ball.kin.omega.y as f32,
        ball.kin.omega.z as f32,
    );
    if w_vec.length() > 0.5 {
        gizmos.arrow(
            ball_pos,
            ball_pos + w_vec.normalize_or_zero() * 0.42,
            MAGENTA,
        );
    }

    // 6. Preview Preditivo quando pausado
    if sim.paused {
        let mut pred_kin = BallKinematics::new(sim.launch.spawn_pos, DVec3::ZERO, DVec3::ZERO);
        let mut pred_cond = ball.cond;
        let mut pred_gpu = BallGpuDeformation::default();
        sim.launch
            .execute_on_ball(ball.profile, &mut pred_kin, &mut pred_cond, &mut pred_gpu);

        let planes = sim.build_planes();
        let dt = 0.006;
        let mut prev_p = Vec3::new(
            pred_kin.pos.x as f32,
            pred_kin.pos.y as f32,
            pred_kin.pos.z as f32,
        );
        for step in 0..320 {
            step_single_ball(
                ball.profile,
                &mut pred_kin,
                &mut pred_cond,
                &mut pred_gpu,
                &planes,
                &sim.env,
                dt,
                sim.use_continuous_contact,
            );
            let next_p = Vec3::new(
                pred_kin.pos.x as f32,
                pred_kin.pos.y as f32,
                pred_kin.pos.z as f32,
            );
            if step % 2 == 0 {
                gizmos.line(prev_p, next_p, Color::srgba(0.2, 0.9, 1.0, 0.75));
            }
            prev_p = next_p;
        }
    }
}

// ============================================================================
// 7. CÂMERA ORBITAL 3D (COM OPÇÃO DE SEGUIR A BOLA EM QUEDAS ALTAS) E HUD
// ============================================================================

fn update_orbit_camera(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    sim: Res<RoomSimulationState>,
    q_ball: Query<&ActiveBall>,
    mut q_cam: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    let Ok((mut orbit, mut transform)) = q_cam.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    if keys.pressed(KeyCode::KeyA) {
        orbit.yaw -= 1.4 * dt;
    }
    if keys.pressed(KeyCode::KeyD) {
        orbit.yaw += 1.4 * dt;
    }
    if keys.pressed(KeyCode::PageUp) {
        orbit.distance = (orbit.distance - 5.0 * dt).clamp(1.5, 45.0);
    }
    if keys.pressed(KeyCode::PageDown) {
        orbit.distance = (orbit.distance + 5.0 * dt).clamp(1.5, 45.0);
    }

    if let Ok(ball) = q_ball.single() {
        let ball_pos = Vec3::new(
            ball.kin.pos.x as f32,
            ball.kin.pos.y as f32,
            ball.kin.pos.z as f32,
        );
        if sim.camera_follow_ball || sim.paused {
            let desired_target = Vec3::new(ball_pos.x, ball_pos.y.max(1.0), ball_pos.z);
            orbit.target = orbit.target.lerp(desired_target, (dt * 6.0).min(1.0));
        } else {
            let ground_focus = Vec3::new(ball_pos.x, 1.3, ball_pos.z);
            orbit.target = orbit.target.lerp(ground_focus, (dt * 3.0).min(1.0));
        }
    }

    let offset = Vec3::new(
        orbit.yaw.sin() * orbit.pitch.cos(),
        orbit.pitch.sin(),
        orbit.yaw.cos() * orbit.pitch.cos(),
    ) * orbit.distance;

    transform.translation = orbit.target + offset;
    transform.look_at(orbit.target, Vec3::Y);
}

fn update_hud_text(
    sim: Res<RoomSimulationState>,
    q_ball: Query<&ActiveBall>,
    mut q_text: Query<&mut Text, With<HudTelemetryText>>,
) {
    let Ok(ball) = q_ball.single() else {
        return;
    };
    let Ok(mut text) = q_text.single_mut() else {
        return;
    };

    if !sim.show_hud {
        **text = "[X ou F10] Exibir HUD | Espaco: Lancar/Pausar | R: Reset | F11: Benchmark IA | F12: Exportar JSON".to_string();
        return;
    }

    let mut cond_copy = ball.cond;
    let aero = evaluate_aerodynamics(ball.profile, &ball.kin, &mut cond_copy, &sim.env, 0.001);
    let speed = ball.kin.vel.length();
    let rpm_curr = ball.kin.omega.length() * 60.0 / (2.0 * PI);
    let base_height = (ball.kin.pos.y - ball.profile.radius).max(0.0);

    let mode_ceiling = if sim.open_sky_mode {
        "CEU ABERTO (SEM TETO / SEM PAREDES - Altura Ilimitada!)"
    } else {
        "SALA FECHADA (Com Teto e 4 Paredes)"
    };
    let floor_name = if sim.use_turf_floor {
        "Grama Natural FIFA (ret=0.80, C_rr=0.050)"
    } else {
        "Concreto/Aco Rigido (ret=1.00)"
    };
    let status = if sim.paused {
        "PAUSADO NA MIRA (Pressione ESPACO para Lancar/Soltar)"
    } else if ball.kin.is_sleeping {
        "EM REPOUSO (SLEEPING)"
    } else if ball.kin.is_grounded {
        "ROLANDO NO SOLO"
    } else {
        "EM VOO / QUICANDO"
    };

    let contact_mode_str = if sim.use_continuous_contact {
        "CONTINUO VISCOELASTICO (~9.5ms, Mola Progressiva + Catapulta) [ATIVO]"
    } else {
        "IMPULSO INSTANTANEO (1 frame / 0 ms)"
    };

    let speed_label = if sim.time_scale < 1.0 - 1e-9 {
        "  << CAMERA LENTA >>"
    } else if sim.time_scale > 1.0 + 1e-9 {
        "  (ACELERADO)"
    } else {
        ""
    };

    let ai_score_str = match sim.last_calibration_score {
        Some(s) => format!(" | Score Calibracao IA: {:.1}%", s),
        None => "".to_string(),
    };

    **text = format!(
        "=== CALIBRADOR FISICO 3D - {} [B/0: Alternar Bola | X/F10: Ocultar HUD]{} ===\n\
         Velocidade [C: 1x/0.25x | - / +]: {:.2}x{}\n\
         Bola: {} | Massa: {:.1} g | Raio: {:.1} cm (Circunf: {:.1} cm)\n\
         Ambiente [T]: {} | Camera Seguir Bola [8]: {}\n\
         Status: {} | Piso [G]: {}\n\
         Modo de Contato [Y]: {}\n\
         \n\
         --- POSICAO INICIAL (PODE INICIAR FORA DA SALA E SEM LIMITE DE ALTURA!) ---\n\
         Posicao Lateral [F/H = X, V/N = Z]: X = {:+.2} m | Z = {:+.2} m\n\
         Altura de Soltura [E/Q]: Base Y = {:.2} m (Centro Y = {:.2} m) [Segure SHIFT p/ ir rapido]\n\
         Modo [TAB]: {} | Agente [M]: {}\n\
         Direcao Mira [Setas]: Yaw = {:+.1} deg | Pitch = {:+.1} deg | Velocidade [W/S]: {:.1} m/s ({:.1} km/h)\n\
         Rotacao [I/K, J/L, U/O, Z=Zero]: Topspin = {:+.0} RPM | Sidespin = {:+.0} RPM | Gyro = {:+.0} RPM\n\
         \n\
         --- VARIAVEIS DE CALIBRACAO DO IMPULSO / REBOTE / ARRASTO (TUNING AO VIVO) ---\n\
         [F1/F2] Escala COR Base (cor_scale): {:.3}x   |   [[/]] Pressao Interna: {:.2} bar\n\
         [F3/F4] Perda de COR em Alta Velocidade (high_speed_cor_loss): {:.2}x (0.0 = sem perda em quedas altas; 1.0 = padrao)\n\
         [F5/F6] Escala de Arrasto do Ar (drag_scale): {:.2}x (controla freio do ar/velocidade terminal em quedas altas)\n\
         [F7/F8] Ganho Impulso por Amassamento (squash_boost): {:.2}x (quanto mais amassa, mais aceleracao ganha na volta!)\n\
         \n\
         --- TELEMETRIA DO ULTIMO IMPACTO NO PISO & VOO (LOG IA SALVO EM telemetry/) ---\n\
         Posicao Atual: ({:+.2}, {:.2}, {:+.2}) m | Vel Atual: {:.2} m/s ({:.1} km/h) | Spin: {:.0} RPM\n\
         Aerodinamica: Re = {:.0} | C_D = {:.3} | C_L = {:.3} | |F_Drag| = {:.2} N | |F_Magnus| = {:.2} N\n\
         Ultimo Quique (#{}): v_imp = {:.2} m/s -> v_sai = {:.2} m/s | COR Real = {:.3} | Duracao Contato = {:.2} ms\n\
         Impulso Normal |J_n| = {:.2} N.s | Pico Acel. Volta = {:.0} G | Altura 1o Rebote: {:.2} m ({:.1} cm) | Compressao Max: {:.2} cm\n\
         \n\
         --- PRESETS RAPIDOS & FERRAMENTAS PARA IA ---\n\
         [B ou 0] ALTERNAR BOLA  [9] Tam Sala  [1] Queda 2m  [2] Curva  [3] Folha Seca  [4] Trivela  [5] Embaixadinha\n\
         [6] Queda 15m  [7] Queda 35m  [F11] Benchmark IA  [F12] Exportar Log (JSON/CSV)  [Y] Contato  [X/F10] Ocultar HUD",
        ball.profile.name,
        ai_score_str,
        sim.time_scale,
        speed_label,
        ball.profile.name,
        ball.profile.mass * 1000.0,
        ball.profile.radius * 100.0,
        ball.profile.circumference_cm(),
        mode_ceiling,
        if sim.camera_follow_ball { "SIM" } else { "NAO" },
        status,
        floor_name,
        contact_mode_str,
        sim.launch.spawn_pos.x,
        sim.launch.spawn_pos.z,
        (sim.launch.spawn_pos.y - ball.profile.radius).max(0.0),
        sim.launch.spawn_pos.y,
        sim.launch.tool.name(),
        sim.launch.agent_age.name(),
        sim.launch.yaw_deg,
        sim.launch.pitch_deg,
        sim.launch.speed_m_s,
        sim.launch.speed_m_s * 3.6,
        sim.launch.topspin_rpm,
        sim.launch.sidespin_rpm,
        sim.launch.gyrospin_rpm,
        ball.cond.cor_scale,
        ball.cond.gauge_pressure_bar,
        ball.cond.high_speed_cor_loss_scale,
        ball.cond.drag_scale,
        ball.cond.squash_impulse_boost,
        ball.kin.pos.x,
        base_height,
        ball.kin.pos.z,
        speed,
        speed * 3.6,
        rpm_curr,
        aero.reynolds,
        aero.cd,
        aero.cl,
        aero.drag_force.length(),
        aero.magnus_force.length(),
        sim.bounce_count,
        sim.last_impact_speed_m_s,
        sim.last_rebound_speed_m_s,
        sim.last_effective_cor,
        sim.last_contact_duration_ms,
        sim.last_normal_impulse_ns,
        sim.last_peak_accel_g,
        sim.first_rebound_height_m,
        sim.first_rebound_height_m * 100.0,
        sim.max_compression_cm,
    );
}

#[cfg(test)]
mod tests {
    use super::{MAX_TIME_SCALE, MIN_TIME_SCALE, apply_character_shortcuts, toggle_slow_motion};
    use bevy::input::{ButtonInput, keyboard::Key};

    /// Pressiona o caractere `c` num quadro e aplica os atalhos.
    fn pressionar(c: &str, escala: &mut f64, pressao: &mut f64, dt: f64) {
        let mut teclas = ButtonInput::<Key>::default();
        teclas.press(Key::Character(c.into()));
        apply_character_shortcuts(&teclas, escala, Some(pressao), dt);
    }

    #[test]
    fn menos_divide_a_escala_ate_o_minimo() {
        let (mut escala, mut pressao) = (1.0, 0.8);
        pressionar("-", &mut escala, &mut pressao, 0.0);
        assert_eq!(escala, 0.5);
        for _ in 0..10 {
            pressionar("-", &mut escala, &mut pressao, 0.0);
        }
        assert_eq!(escala, MIN_TIME_SCALE);
    }

    #[test]
    fn mais_e_igual_dobram_ate_o_maximo() {
        let (mut escala, mut pressao) = (0.25, 0.8);
        pressionar("+", &mut escala, &mut pressao, 0.0);
        assert_eq!(escala, 0.5);
        pressionar("=", &mut escala, &mut pressao, 0.0);
        assert_eq!(escala, 1.0);
        for _ in 0..5 {
            pressionar("+", &mut escala, &mut pressao, 0.0);
        }
        assert_eq!(escala, MAX_TIME_SCALE);
    }

    #[test]
    fn colchetes_ajustam_a_pressao_dentro_dos_limites() {
        let (mut escala, mut pressao) = (1.0, 1.0);
        pressionar("[", &mut escala, &mut pressao, 1.0);
        assert!((pressao - 0.7).abs() < 1e-12);
        for _ in 0..10 {
            pressionar("[", &mut escala, &mut pressao, 1.0);
        }
        assert_eq!(pressao, 0.20);
        for _ in 0..10 {
            pressionar("]", &mut escala, &mut pressao, 1.0);
        }
        assert_eq!(pressao, 1.50);
        assert_eq!(escala, 1.0);
    }

    #[test]
    fn c_alterna_entre_normal_e_um_quarto() {
        assert_eq!(toggle_slow_motion(1.0), 0.25);
        assert_eq!(toggle_slow_motion(0.25), 1.0);
        assert_eq!(toggle_slow_motion(0.5), 1.0);
        assert_eq!(toggle_slow_motion(2.0), 1.0);
    }

    #[test]
    fn caractere_sem_atalho_nao_muda_escala_nem_pressao() {
        let (mut escala, mut pressao) = (1.0, 0.8);
        pressionar("a", &mut escala, &mut pressao, 1.0);
        assert_eq!((escala, pressao), (1.0, 0.8));
    }

    #[test]
    fn sem_bola_a_escala_ainda_responde() {
        let mut teclas = ButtonInput::<Key>::default();
        teclas.press(Key::Character("-".into()));
        let mut escala = 1.0;
        apply_character_shortcuts(&teclas, &mut escala, None, 0.0);
        assert_eq!(escala, 0.5);
    }
}
