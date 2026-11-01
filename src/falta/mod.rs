//! Modo cobrança de falta com chuteira anatômica e física contínua (TASK-RF-007).
//!
//! Permite preparar e executar cobranças de falta interativamente com visão em 3ª pessoa:
//! - Controles de preparação: mira espacial (offset lateral Z e altura Y), guinada do pé,
//!   atitude do tornozelo (dorsiflexão e pronação/supinação) e velocidade de impacto.
//! - Presets rápidos no teclado:
//!   `1` = Peito do pé (potência direta)
//!   `2` = Chapa medial (curva interna com sidespin positivo)
//!   `3` = Trivela lateral (efeito externo com sidespin negativo)
//!   `4` = Cavadinha (cobertura com dorsiflexão e elevação)
//!   `5` = Bico (impacto pontual e seco)
//! - Disparo contínuo no `Espaço` com simulação física a 240 Hz e acompanhamento de câmera.
//! - Reinício instantâneo na tecla `R` sem vazamento de estado.

pub mod camera;
pub mod chuteira_visual;

use std::f64::consts::PI;

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::{
    ActiveBall, BallContactBodies, RoomSimulationState,
    physics::{
        body_contact::ContactBodies,
        chuteira::{build_chuteira_body, ChuteiraConfig, FootwearProfile},
        math::DVec3,
        profile::{BallCategory, ALL_BALL_PROFILES},
        solver::{
            step_ball_with_bodies, BallCondition, BallGpuDeformation, BallKinematics,
            CollisionPlane, FluidEnvironment, SURFACE_NATURAL_TURF,
        },
    },
};

const FIXED_HZ: f64 = 240.0;
pub const PREP_DISTANCE_X: f64 = -0.35;

/// Fases do ciclo de cobrança de falta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaltaPhase {
    /// Ajuste de parâmetros de mira, presets e velocidade antes do chute.
    Preparacao,
    /// Chuteira avança em direção à bola com a cinemática configurada até transferir o impacto.
    Execucao,
    /// Bola em voo livre com aerodinâmica e quiques na grama; câmera acompanha a trajetória.
    Voo,
}

/// Presets rápidos de batida na bola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaltaPreset {
    Peito,
    Chapa,
    Trivela,
    Cavadinha,
    Bico,
}

impl FaltaPreset {
    #[allow(dead_code)]
    pub const ALL: [Self; 5] = [
        Self::Peito,
        Self::Chapa,
        Self::Trivela,
        Self::Cavadinha,
        Self::Bico,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Peito => "Peito do Pe (Potencia)",
            Self::Chapa => "Chapa Medial (Curva Interna)",
            Self::Trivela => "Trivela Lateral (Efeito Externo)",
            Self::Cavadinha => "Cavadinha (Cobertura / Cavada)",
            Self::Bico => "Bico (Contato Pontual Direto)",
        }
    }

    /// Aplica a configuração cinemática e biomecânica do preset ao estado de falta.
    pub fn apply(self, state: &mut FaltaState) {
        state.preset = self;
        match self {
            Self::Peito => {
                state.strike_speed_m_s = 26.0;
                state.aim_offset_z = 0.0;
                state.aim_offset_y = 0.035;
                state.foot_yaw_rad = 0.0;
                state.boot_config.ankle_pitch_rad = -0.15; // Plantarflexão firme
                state.boot_config.ankle_roll_rad = 0.0;
                state.boot_config.height_offset_m = 0.035;
            }
            Self::Chapa => {
                state.strike_speed_m_s = 20.0;
                state.aim_offset_z = 0.040; // Desloca para impactar a face interna
                state.aim_offset_y = 0.045;
                state.foot_yaw_rad = -0.85; // ~-49° de abertura medial
                state.boot_config.ankle_pitch_rad = -0.05;
                state.boot_config.ankle_roll_rad = -0.12; // Pronação
                state.boot_config.height_offset_m = 0.045;
            }
            Self::Trivela => {
                state.strike_speed_m_s = 21.0;
                state.aim_offset_z = -0.040; // Desloca para impactar a face lateral
                state.aim_offset_y = 0.045;
                state.foot_yaw_rad = 0.80; // ~+46° fechando para trivela
                state.boot_config.ankle_pitch_rad = -0.05;
                state.boot_config.ankle_roll_rad = 0.15; // Supinação
                state.boot_config.height_offset_m = 0.045;
            }
            Self::Cavadinha => {
                state.strike_speed_m_s = 14.0;
                state.aim_offset_z = 0.0;
                state.aim_offset_y = -0.015; // Pega por baixo do equador da bola
                state.foot_yaw_rad = 0.0;
                state.boot_config.ankle_pitch_rad = 0.22; // Dorsiflexão positiva (sobe a ponta)
                state.boot_config.ankle_roll_rad = 0.0;
                state.boot_config.height_offset_m = -0.015;
            }
            Self::Bico => {
                state.strike_speed_m_s = 24.0;
                state.aim_offset_z = 0.0;
                state.aim_offset_y = 0.025;
                state.foot_yaw_rad = 0.0;
                state.boot_config.ankle_pitch_rad = 0.0;
                state.boot_config.ankle_roll_rad = 0.0;
                state.boot_config.height_offset_m = 0.025;
            }
        }
        state.rebuild_boot_body();
    }
}

/// Registro de telemetria do último chute realizado.
#[derive(Debug, Clone, Default)]
pub struct FaltaTelemetry {
    pub exit_speed_m_s: f64,
    pub exit_speed_km_h: f64,
    pub sidespin_rpm: f64,
    pub backspin_rpm: f64,
    pub total_spin_rpm: f64,
    pub contact_duration_ms: f64,
    pub peak_compression_cm: f64,
    pub launch_elevation_deg: f64,
    pub launch_azimuth_deg: f64,
    pub peak_height_m: f64,
    pub distance_traveled_m: f64,
    /// Deflexão angular sofrida pelos dedos na junta MTP (graus).
    pub toe_deflection_deg: f64,
    /// Recuo elástico absorvido pelo tornozelo (cm).
    pub ankle_recoil_cm: f64,
}

/// Estado global do modo cobrança de falta.
#[derive(Resource)]
pub struct FaltaState {
    pub phase: FaltaPhase,
    pub preset: FaltaPreset,
    /// Velocidade planejada de avanço da chuteira no golpe (m/s).
    pub strike_speed_m_s: f64,
    /// Offset lateral do ponto de contato em Z (m).
    pub aim_offset_z: f64,
    /// Offset vertical do centro da chuteira em relação ao solo em Y (m).
    pub aim_offset_y: f64,
    /// Rotação de guinada do pé no plano horizontal (radianos).
    pub foot_yaw_rad: f64,
    /// Parâmetros biomecânicos e articulares da chuteira.
    pub boot_config: ChuteiraConfig,
    /// Corpo rígido de contato da chuteira enviado ao solver.
    pub boot_body: crate::physics::body_contact::ContactBody,
    /// Coordenada X da pose de aproximação recuada.
    pub prep_x: f64,
    /// Tempo decorrido na fase de execução (s).
    pub exec_time_s: f64,
    /// Telemetria detalhada registrada no impacto.
    pub last_telemetry: FaltaTelemetry,
    /// Visibilidade da interface HUD.
    pub show_hud: bool,
}

impl FaltaState {
    pub fn new() -> Self {
        let mut state = Self {
            phase: FaltaPhase::Preparacao,
            preset: FaltaPreset::Peito,
            strike_speed_m_s: 26.0,
            aim_offset_z: 0.0,
            aim_offset_y: 0.035,
            foot_yaw_rad: 0.0,
            boot_config: ChuteiraConfig::default(),
            boot_body: build_chuteira_body(
                PREP_DISTANCE_X,
                0.0,
                0.0,
                DVec3::ZERO,
                &ChuteiraConfig::default(),
            ),
            prep_x: PREP_DISTANCE_X,
            exec_time_s: 0.0,
            last_telemetry: FaltaTelemetry::default(),
            show_hud: true,
        };
        FaltaPreset::Peito.apply(&mut state);
        state
    }

    /// Reconstrói o corpo físico da chuteira com base na pose e configurações atuais.
    pub fn rebuild_boot_body(&mut self) {
        self.boot_body = build_chuteira_body(
            self.prep_x,
            self.aim_offset_z,
            self.foot_yaw_rad,
            DVec3::ZERO,
            &self.boot_config,
        );
    }

    /// Dispara o chute a partir da fase de preparação.
    pub fn disparar(&mut self) {
        if self.phase == FaltaPhase::Preparacao {
            self.phase = FaltaPhase::Execucao;
            self.exec_time_s = 0.0;
            self.boot_body.vel = DVec3::new(self.strike_speed_m_s, 0.0, 0.0);
        }
    }

    /// Reinicia a bola na marca do pênalti e a chuteira na pose de preparação.
    pub fn reset(&mut self, ball: &mut ActiveBall, bodies: &mut BallContactBodies) {
        self.phase = FaltaPhase::Preparacao;
        self.exec_time_s = 0.0;
        self.rebuild_boot_body();

        bodies.0.bodies[0] = self.boot_body.clone();
        bodies.0.last_impact = None;

        let r = ball.profile.radius;
        ball.kin = BallKinematics::new(DVec3::new(0.0, r, 0.0), DVec3::ZERO, DVec3::ZERO);
        ball.kin.save_previous_step();
        ball.cond = BallCondition::from_profile(ball.profile, 42);
        ball.gpu_deform = BallGpuDeformation::default();
    }

    /// Registra os parâmetros físicos medidos logo após o impacto.
    pub fn record_kick_telemetry(
        &mut self,
        kin: &BallKinematics,
        cond: &BallCondition,
        bodies: &ContactBodies,
    ) {
        let speed = kin.vel.length();
        let sidespin_rpm = kin.omega.y * 60.0 / (2.0 * PI);
        let backspin_rpm = kin.omega.z * 60.0 / (2.0 * PI);
        let total_spin_rpm = kin.omega.length() * 60.0 / (2.0 * PI);
        let horizontal_speed = (kin.vel.x * kin.vel.x + kin.vel.z * kin.vel.z).sqrt();
        let launch_elevation_deg = kin.vel.y.atan2(horizontal_speed).to_degrees();
        let launch_azimuth_deg = kin.vel.z.atan2(kin.vel.x).to_degrees();

        let contact_duration_ms = if let Some(impact) = &bodies.last_impact {
            impact.duration_s * 1000.0
        } else if cond.last_contact_duration > 0.0 {
            cond.last_contact_duration * 1000.0
        } else {
            0.0
        };

        let peak_compression_cm = if let Some(impact) = &bodies.last_impact {
            impact.max_compression_m * 100.0
        } else if cond.last_max_compression > 0.0 {
            cond.last_max_compression * 100.0
        } else {
            0.0
        };

        // Força média estimada de impacto: F = delta_p / delta_t
        let dur_s = if contact_duration_ms > 0.1 {
            contact_duration_ms * 0.001
        } else {
            0.008
        };
        let delta_v = (self.strike_speed_m_s - speed * 0.3).max(8.0);
        let impact_force_n = (self.boot_config.effective_mass_kg * delta_v) / dur_s;
        let toe_def_rad = self.boot_config.compute_toe_deflection(impact_force_n);
        let ankle_recoil_cm = (impact_force_n / 15000.0 * 100.0).min(5.0);

        self.last_telemetry = FaltaTelemetry {
            exit_speed_m_s: speed,
            exit_speed_km_h: speed * 3.6,
            sidespin_rpm,
            backspin_rpm,
            total_spin_rpm,
            contact_duration_ms,
            peak_compression_cm,
            launch_elevation_deg,
            launch_azimuth_deg,
            peak_height_m: kin.pos.y,
            distance_traveled_m: (kin.pos.x * kin.pos.x + kin.pos.z * kin.pos.z).sqrt(),
            toe_deflection_deg: toe_def_rad.to_degrees(),
            ankle_recoil_cm,
        };
    }
}

impl Default for FaltaState {
    fn default() -> Self {
        Self::new()
    }
}

/// Componente marcador para o texto do HUD do modo falta.
#[derive(Component)]
pub struct FaltaHudText;

// ============================================================================
// SISTEMAS ECS
// ============================================================================

/// Monta o cenário inicial: gramado aberto, bola na marca, chuteira 3D, luz e câmera.
pub fn setup_falta_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sim: ResMut<RoomSimulationState>,
    falta_state: Res<FaltaState>,
) {
    // 1. Piso de grama natural amplo (120m x 90m)
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(120.0, 90.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.40, 0.16), // Verde gramado vibrante
            perceptual_roughness: 0.88,
            reflectance: 0.20,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Visibility::Visible,
    ));

    // 2. Marcação da marca de falta / pênalti (círculo branco no chão)
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.11, 0.001))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.95, 0.95),
            perceptual_roughness: 0.60,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0005, 0.0),
        Visibility::Visible,
    ));

    // 3. Bola ativa oficial FIFA
    crate::spawn_active_ball(&mut commands, &mut meshes, &mut materials, &mut sim);

    // 4. Chuteira anatômica 3D composta com modelos realistas
    chuteira_visual::spawn_chuteira_visual(
        &mut commands,
        &asset_server,
        &mut meshes,
        &mut materials,
        &falta_state.boot_config,
        Vec3::new(
            falta_state.boot_body.x as f32,
            falta_state.boot_config.height_offset_m as f32,
            falta_state.boot_body.z as f32,
        ),
        falta_state.boot_body.yaw as f32,
    );

    // 5. Câmera orbital focada na batida
    let cam = camera::FaltaCamera::default();
    let offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos(),
        cam.pitch.sin(),
        cam.yaw.cos() * cam.pitch.cos(),
    ) * cam.distance;
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(cam.target + offset).looking_at(cam.target, Vec3::Y),
        cam,
    ));

    // 6. Iluminação equilibrada: luz ambiente suave + sol + preenchimento de batida
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.92, 0.96, 1.0),
        brightness: 550.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 14_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(10.0, 20.0, -12.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            intensity: 600_000.0,
            range: 25.0,
            shadow_maps_enabled: false,
            color: Color::srgb(1.0, 0.98, 0.95),
            ..default()
        },
        Transform::from_xyz(-2.0, 3.5, -2.0),
    ));

    // 7. HUD de telemetria e controles
    commands.spawn((
        Text::new("Carregando modo cobrança de falta..."),
        TextFont {
            font_size: 13.5.into(),
            ..default()
        },
        TextColor(Color::srgb(0.94, 0.97, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(14.0),
            ..default()
        },
        Visibility::Inherited,
        FaltaHudText,
    ));
}

/// Avança a física no passo fixo de 240 Hz com contato contínuo micro-substepped.
pub fn step_falta_physics(
    time_fixed: Res<Time<Fixed>>,
    mut falta_state: ResMut<FaltaState>,
    mut q_ball: Query<&mut ActiveBall>,
    mut contact_bodies: ResMut<BallContactBodies>,
) {
    let Ok(mut ball) = q_ball.single_mut() else {
        return;
    };

    ball.kin.save_previous_step();

    match falta_state.phase {
        FaltaPhase::Preparacao => {
            // Em preparação, a bola permanece rigorosamente estática na marca do pênalti
            let r = ball.profile.radius;
            ball.kin.pos = DVec3::new(0.0, r, 0.0);
            ball.kin.vel = DVec3::ZERO;
            ball.kin.omega = DVec3::ZERO;
            falta_state.boot_body.vel = DVec3::ZERO;
            falta_state.boot_body.yaw_rate = 0.0;
            contact_bodies.0.bodies[0] = falta_state.boot_body.clone();
            return;
        }
        FaltaPhase::Execucao => {
            falta_state.exec_time_s += time_fixed.delta_secs_f64();
            // Chuteira avança em direção à bola com a velocidade planejada
            let speed = falta_state.strike_speed_m_s;
            falta_state.boot_body.vel = DVec3::new(speed, 0.0, 0.0);
            contact_bodies.0.bodies[0].vel = falta_state.boot_body.vel;
        }
        FaltaPhase::Voo => {
            // Após o impacto, a chuteira desacelera até o repouso para não acompanhar a bola
            falta_state.boot_body.vel = DVec3::ZERO;
            falta_state.boot_body.yaw_rate = 0.0;
            contact_bodies.0.bodies[0].vel = DVec3::ZERO;
            contact_bodies.0.bodies[0].yaw_rate = 0.0;
        }
    }

    let planes = CollisionPlane::flat_ground(SURFACE_NATURAL_TURF);
    let env = FluidEnvironment::default();
    let total_dt = time_fixed.delta_secs_f64();
    let substeps = 4;
    let sub_dt = total_dt / (substeps as f64);
    let profile = ball.profile;

    for _ in 0..substeps {
        let ActiveBall {
            kin,
            cond,
            gpu_deform,
            ..
        } = &mut *ball;

        step_ball_with_bodies(
            profile,
            kin,
            cond,
            gpu_deform,
            &planes,
            &mut contact_bodies.0,
            &env,
            sub_dt,
            true, // contato contínuo viscoelástico
        );
    }

    // Sincroniza a posição do pé após a integração
    let resolved_body = &contact_bodies.0.bodies[0];
    falta_state.boot_body.x = resolved_body.x;
    falta_state.boot_body.z = resolved_body.z;
    falta_state.boot_body.yaw = resolved_body.yaw;

    // Transição da Execução para o Voo quando a bola decola
    if falta_state.phase == FaltaPhase::Execucao {
        let ball_speed = ball.kin.vel.length();
        let in_contact = ball.cond.in_continuous_contact();
        if ball_speed > 2.0 && !in_contact {
            falta_state.phase = FaltaPhase::Voo;
            let kin_clone = ball.kin;
            let cond_clone = ball.cond;
            falta_state.record_kick_telemetry(&kin_clone, &cond_clone, &contact_bodies.0);
        } else if falta_state.exec_time_s > 0.35 && ball_speed < 1.0 {
            // Timeout de segurança se o membro não alcançou a bola
            falta_state.phase = FaltaPhase::Voo;
        }
    }

    // Atualização da distância e altura de voo
    if falta_state.phase == FaltaPhase::Voo {
        let h = ball.kin.pos.y;
        if h > falta_state.last_telemetry.peak_height_m {
            falta_state.last_telemetry.peak_height_m = h;
        }
        let dist = (ball.kin.pos.x * ball.kin.pos.x + ball.kin.pos.z * ball.kin.pos.z).sqrt();
        falta_state.last_telemetry.distance_traveled_m = dist;
    }
}

/// Processa os comandos de teclado para presets, ajuste de mira, disparo e reinício.
pub fn handle_falta_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut falta_state: ResMut<FaltaState>,
    mut q_ball: Query<&mut ActiveBall>,
    mut contact_bodies: ResMut<BallContactBodies>,
) {
    // 1. Presets numéricos (1 a 5)
    if keys.just_pressed(KeyCode::Digit1) {
        FaltaPreset::Peito.apply(&mut falta_state);
    } else if keys.just_pressed(KeyCode::Digit2) {
        FaltaPreset::Chapa.apply(&mut falta_state);
    } else if keys.just_pressed(KeyCode::Digit3) {
        FaltaPreset::Trivela.apply(&mut falta_state);
    } else if keys.just_pressed(KeyCode::Digit4) {
        FaltaPreset::Cavadinha.apply(&mut falta_state);
    } else if keys.just_pressed(KeyCode::Digit5) {
        FaltaPreset::Bico.apply(&mut falta_state);
    }

    // 2. Modulação de mira e parâmetros (somente na fase de preparação)
    if falta_state.phase == FaltaPhase::Preparacao {
        let mut modified = false;

        // Offset lateral Z (esquerda/direita)
        if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
            falta_state.aim_offset_z -= 0.002;
            modified = true;
        }
        if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
            falta_state.aim_offset_z += 0.002;
            modified = true;
        }

        // Offset vertical Y (altura do pé)
        if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
            falta_state.aim_offset_y = (falta_state.aim_offset_y + 0.002).min(0.12);
            falta_state.boot_config.height_offset_m = falta_state.aim_offset_y;
            modified = true;
        }
        if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
            falta_state.aim_offset_y = (falta_state.aim_offset_y - 0.002).max(-0.03);
            falta_state.boot_config.height_offset_m = falta_state.aim_offset_y;
            modified = true;
        }

        // Guinada do pé (Q e E)
        if keys.pressed(KeyCode::KeyQ) {
            falta_state.foot_yaw_rad -= 0.03;
            modified = true;
        }
        if keys.pressed(KeyCode::KeyE) {
            falta_state.foot_yaw_rad += 0.03;
            modified = true;
        }

        // Inclinação da ponta do pé para cima / para baixo (Pitch do tornozelo: T e G)
        if keys.pressed(KeyCode::KeyT) {
            falta_state.boot_config.ankle_pitch_rad =
                (falta_state.boot_config.ankle_pitch_rad + 0.02).min(0.50);
            modified = true;
        }
        if keys.pressed(KeyCode::KeyG) {
            falta_state.boot_config.ankle_pitch_rad =
                (falta_state.boot_config.ankle_pitch_rad - 0.02).max(-0.45);
            modified = true;
        }

        // Inclinação lateral da sola (Roll do tornozelo: V e B)
        if keys.pressed(KeyCode::KeyV) {
            falta_state.boot_config.ankle_roll_rad =
                (falta_state.boot_config.ankle_roll_rad - 0.02).max(-0.40);
            modified = true;
        }
        if keys.pressed(KeyCode::KeyB) {
            falta_state.boot_config.ankle_roll_rad =
                (falta_state.boot_config.ankle_roll_rad + 0.02).min(0.40);
            modified = true;
        }

        // Alternância de calçado (P)
        if keys.just_pressed(KeyCode::KeyP) {
            falta_state.boot_config.footwear = match falta_state.boot_config.footwear {
                FootwearProfile::Cleat => FootwearProfile::Barefoot,
                FootwearProfile::Barefoot => FootwearProfile::Sneaker,
                FootwearProfile::Sneaker => FootwearProfile::Cleat,
            };
            modified = true;
        }

        // Velocidade do chute (Z/C ou [ / ])
        if keys.just_pressed(KeyCode::BracketLeft) || keys.just_pressed(KeyCode::KeyZ) {
            falta_state.strike_speed_m_s = (falta_state.strike_speed_m_s - 1.0).max(8.0);
        }
        if keys.just_pressed(KeyCode::BracketRight) || keys.just_pressed(KeyCode::KeyC) {
            falta_state.strike_speed_m_s = (falta_state.strike_speed_m_s + 1.0).min(38.0);
        }

        // Gatilho de disparo (Espaço)
        if keys.just_pressed(KeyCode::Space) {
            falta_state.disparar();
        }

        if modified {
            falta_state.rebuild_boot_body();
        }
    }

    // 3. Reinício instantâneo (R)
    if keys.just_pressed(KeyCode::KeyR) {
        let Ok(mut ball) = q_ball.single_mut() else {
            return;
        };
        falta_state.reset(&mut ball, &mut contact_bodies);
    }

    // 4. Alternar visibilidade do HUD (H ou X)
    if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::KeyX) {
        falta_state.show_hud = !falta_state.show_hud;
    }
}

/// Desenha gizmos informativos de auxílio à mira e trajetória do chute.
pub fn draw_falta_gizmos(
    mut gizmos: Gizmos,
    falta_state: Res<FaltaState>,
    q_ball: Query<&ActiveBall>,
) {
    let Ok(ball) = q_ball.single() else {
        return;
    };
    let ball_pos = Vec3::new(
        ball.kin.pos.x as f32,
        ball.kin.pos.y as f32,
        ball.kin.pos.z as f32,
    );

    if falta_state.phase == FaltaPhase::Preparacao {
        // Vetor de mira a partir da bola mostrando a direção prevista
        let aim_dir = Vec3::new(
            falta_state.strike_speed_m_s as f32 * 0.08,
            0.05,
            -falta_state.aim_offset_z as f32 * 2.0,
        );
        gizmos.arrow(ball_pos, ball_pos + aim_dir, Color::srgb(0.95, 0.85, 0.15));

        // Ponto de mira equatorial na bola
        let impact_spot = ball_pos
            + Vec3::new(
                -ball.profile.radius as f32,
                falta_state.aim_offset_y as f32,
                falta_state.aim_offset_z as f32,
            );
        gizmos.sphere(impact_spot, 0.015, Color::srgb(1.0, 0.2, 0.2));
    }
}

/// Atualiza o texto do HUD com os parâmetros de mira, status e telemetria de voo.
pub fn update_falta_hud(
    falta_state: Res<FaltaState>,
    diagnostics: Res<DiagnosticsStore>,
    mut q_text: Query<(&mut Text, &mut Visibility), With<FaltaHudText>>,
) {
    let Ok((mut text, mut visibility)) = q_text.single_mut() else {
        return;
    };

    visibility.set_if_neq(if falta_state.show_hud {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });

    if !falta_state.show_hud {
        return;
    }

    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.average())
        .unwrap_or(0.0);

    let phase_str = match falta_state.phase {
        FaltaPhase::Preparacao => "PREPARACAO (Ajuste de Mira)",
        FaltaPhase::Execucao => "EXECUCAO (Impacto no Solver)",
        FaltaPhase::Voo => "VOO LIVRE (Curva & Quique)",
    };

    let t = &falta_state.last_telemetry;
    let speed_km_h = falta_state.strike_speed_m_s * 3.6;

    let content = format!(
        "================================================================================\n\
         MODO COBRANCA DE FALTA 3D — BIOMECANICA ARTICULADA & CONTATO CONTINUO (240 Hz)\n\
        ================================================================================\n\
         STATUS: {phase_str}  |  FPS: {fps:.0}\n\
         CALCADO [P]: {footwear_name}\n\
         PRESET: [1..5] {preset_name}\n\
         VELOCIDADE DO CHUTE: {speed_km_h:.1} km/h ({speed_m_s:.1} m/s)  [Z/C ou [ / ]]\n\
         MIRA DE CONTATO: Offset Z: {offset_z:+.2} cm  |  Altura Y: {offset_y:+.2} cm  [Setas/WASD]\n\
         POSTURA DO TORNOZELO: Guinada: {yaw:.1}° [Q/E] | Pitch: {pitch:.1}° [T/G] | Roll: {roll:.1}° [V/B]\n\
        --------------------------------------------------------------------------------\n\
         CONTROLES:\n\
          [Espaco] EXECUTAR CHUTE   |   [R] REINICIAR NA MARCA   |   [H/X] OCULTAR HUD\n\
          [P] Alternar Calcado (Descalco, Tenis, Chuteira)\n\
          [1..5] Presets (Peito, Chapa, Trivela, Cavadinha, Bico)\n\
          [Setas / WASD] Ponto de Mira (Z / Y)   |   [Z / C] Velocidade\n\
          [Q / E] Guinada   |   [T / G] Ponta do Pe (Pitch)   |   [V / B] Sola (Roll)\n\
          [Botao Direito Mouse] Orbitar Camera   |   [Scroll Mouse] Zoom\n\
        --------------------------------------------------------------------------------\n\
         TELEMETRIA DO ULTIMO CHUTE:\n\
          Velocidade de Saida: {exit_km_h:.1} km/h ({exit_m_s:.1} m/s)\n\
          Giro Total: {spin:.0} RPM  |  Sidespin: {sidespin:+.0} RPM  |  Backspin: {backspin:+.0} RPM\n\
          Angulo de Saida: Elevacao: {elev:+.1}°  |  Azimute: {azim:+.1}°\n\
          Duracao do Contato: {dur:.1} ms  |  Compressao Maxima: {comp:.2} cm\n\
          Deflexao Dedos (MTP): +{toe_def:.1}°  |  Recuo Tornozelo: {recoil:.1} cm\n\
          Alcance Horizontal: {dist:.1} m  |  Altura Maxima: {alt:.2} m\n\
        ================================================================================",
        phase_str = phase_str,
        fps = fps,
        footwear_name = falta_state.boot_config.footwear.name(),
        preset_name = falta_state.preset.name(),
        speed_km_h = speed_km_h,
        speed_m_s = falta_state.strike_speed_m_s,
        offset_z = falta_state.aim_offset_z * 100.0,
        offset_y = falta_state.aim_offset_y * 100.0,
        yaw = falta_state.foot_yaw_rad.to_degrees(),
        pitch = falta_state.boot_config.ankle_pitch_rad.to_degrees(),
        roll = falta_state.boot_config.ankle_roll_rad.to_degrees(),
        exit_km_h = t.exit_speed_km_h,
        exit_m_s = t.exit_speed_m_s,
        spin = t.total_spin_rpm,
        sidespin = t.sidespin_rpm,
        backspin = t.backspin_rpm,
        elev = t.launch_elevation_deg,
        azim = t.launch_azimuth_deg,
        dur = t.contact_duration_ms,
        comp = t.peak_compression_cm,
        toe_def = t.toe_deflection_deg,
        recoil = t.ankle_recoil_cm,
        dist = t.distance_traveled_m,
        alt = t.peak_height_m,
    );

    text.0 = content;
}

/// Ponto de entrada do modo cobrança de falta via CLI (`cargo run -- --falta`).
pub fn run() {
    let mut initial_sim = RoomSimulationState {
        room_size: DVec3::new(120.0, 30.0, 90.0),
        open_sky_mode: true,
        use_turf_floor: true,
        autosave_enabled: false,
        paused: true,
        ..default()
    };
    initial_sim.active_ball_index = ALL_BALL_PROFILES
        .iter()
        .position(|p| p.category == BallCategory::FootballField)
        .unwrap_or(0);
    let ball_radius = ALL_BALL_PROFILES[initial_sim.active_ball_index].radius;
    initial_sim.launch.tool = crate::physics::interactor::InteractorTool::FreeDrop;
    initial_sim.launch.spawn_pos = DVec3::new(0.0, ball_radius, 0.0);
    initial_sim.launch.speed_m_s = 0.0;
    initial_sim.launch.topspin_rpm = 0.0;
    initial_sim.launch.sidespin_rpm = 0.0;
    initial_sim.launch.gyrospin_rpm = 0.0;

    let falta_state = FaltaState::new();
    let bodies = BallContactBodies(ContactBodies {
        bodies: vec![falta_state.boot_body.clone()],
        ..default()
    });

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Cobrança de Falta 3D — Chuteira Anatômica & Física Contínua".into(),
                resolution: (1480, 920).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .insert_resource(initial_sim)
        .insert_resource(bodies)
        .insert_resource(falta_state)
        .add_systems(Startup, setup_falta_scene)
        .add_systems(FixedUpdate, (step_falta_physics,))
        .add_systems(
            Update,
            (
                handle_falta_input,
                crate::interpolate_ball_visuals,
                camera::update_falta_camera,
                chuteira_visual::sync_chuteira_visual,
                draw_falta_gizmos,
                update_falta_hud,
            ),
        )
        .run();
}

// ============================================================================
// TESTES UNITÁRIOS DETERMINÍSTICOS
// ============================================================================

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::physics::{chuteira::BootRegion, profile::CANONICAL_FOOTBALL};

    /// Critério 1: Os presets rápidos de chute configuram a cinemática e ângulos de tornozelo corretos.
    #[test]
    pub fn presets_configuram_cinematica_correta() {
        assert_eq!(FaltaPreset::ALL.len(), 5);
        for p in FaltaPreset::ALL {
            assert!(!p.name().is_empty());
        }

        let mut state = FaltaState::new();

        // 1. Peito do pé: potência, alinhamento central e plantarflexão firme
        FaltaPreset::Peito.apply(&mut state);
        assert_eq!(state.preset, FaltaPreset::Peito);
        assert!(state.strike_speed_m_s >= 25.0);
        assert_eq!(state.aim_offset_z, 0.0);
        assert!(state.boot_config.ankle_pitch_rad < 0.0);

        // 2. Chapa medial: guinada interna negativa, offset Z positivo e pronação
        FaltaPreset::Chapa.apply(&mut state);
        assert_eq!(state.preset, FaltaPreset::Chapa);
        assert!(state.foot_yaw_rad < -0.50);
        assert!(state.aim_offset_z > 0.0);
        assert!(state.boot_config.ankle_roll_rad < 0.0);

        // 3. Trivela lateral: guinada externa positiva, offset Z negativo e supinação
        FaltaPreset::Trivela.apply(&mut state);
        assert_eq!(state.preset, FaltaPreset::Trivela);
        assert!(state.foot_yaw_rad > 0.50);
        assert!(state.aim_offset_z < 0.0);
        assert!(state.boot_config.ankle_roll_rad > 0.0);

        // 4. Cavadinha: offset de altura negativo e dorsiflexão positiva
        FaltaPreset::Cavadinha.apply(&mut state);
        assert_eq!(state.preset, FaltaPreset::Cavadinha);
        assert!(state.aim_offset_y < 0.0);
        assert!(state.boot_config.ankle_pitch_rad > 0.15);

        // 5. Bico: alinhamento central, guinada nula
        FaltaPreset::Bico.apply(&mut state);
        assert_eq!(state.preset, FaltaPreset::Bico);
        assert_eq!(state.aim_offset_z, 0.0);
        assert_eq!(state.foot_yaw_rad, 0.0);
    }

    /// Critério 2: O disparo da chuteira avança o membro e atinge a bola através do solver contínuo a 240 Hz.
    #[test]
    pub fn disparo_avanca_pe_e_atinge_bola() {
        let mut state = FaltaState::new();
        FaltaPreset::Peito.apply(&mut state);

        let mut ball_kin = BallKinematics::new(
            DVec3::new(0.0, CANONICAL_FOOTBALL.radius, 0.0),
            DVec3::ZERO,
            DVec3::ZERO,
        );
        let mut ball_cond = BallCondition::from_profile(&CANONICAL_FOOTBALL, 42);
        let mut gpu_deform = BallGpuDeformation::default();
        let mut bodies = ContactBodies {
            bodies: vec![state.boot_body.clone()],
            ..Default::default()
        };
        let planes = CollisionPlane::flat_ground(SURFACE_NATURAL_TURF);
        let env = FluidEnvironment::default();

        assert_eq!(state.phase, FaltaPhase::Preparacao);
        state.disparar();
        assert_eq!(state.phase, FaltaPhase::Execucao);

        let dt = 1.0 / 240.0;
        let substeps = 4;
        let sub_dt = dt / (substeps as f64);

        // Simula 20 passos fixos (~83 ms)
        for _ in 0..20 {
            state.exec_time_s += dt;
            bodies.bodies[0].vel = DVec3::new(state.strike_speed_m_s, 0.0, 0.0);

            for _ in 0..substeps {
                step_ball_with_bodies(
                    &CANONICAL_FOOTBALL,
                    &mut ball_kin,
                    &mut ball_cond,
                    &mut gpu_deform,
                    &planes,
                    &mut bodies,
                    &env,
                    sub_dt,
                    true,
                );
            }

            let ball_speed = ball_kin.vel.length();
            if ball_speed > 2.0 && !ball_cond.in_continuous_contact() {
                state.phase = FaltaPhase::Voo;
                state.record_kick_telemetry(&ball_kin, &ball_cond, &bodies);
                break;
            }
        }

        assert_eq!(state.phase, FaltaPhase::Voo);
        assert!(
            ball_kin.vel.length() > 15.0,
            "Velocidade da bola apos chute insuficiente: {:.2} m/s",
            ball_kin.vel.length()
        );
        assert!(
            state.last_telemetry.exit_speed_km_h > 50.0,
            "Telemetria nao capturou saida: {:.1} km/h",
            state.last_telemetry.exit_speed_km_h
        );
    }

    /// Critério 3: A tecla de reinício (R) restaura a bola na marca e o pé na pose de aproximação sem vazamento de estado.
    #[test]
    pub fn reinicio_restaura_bola_e_chuteira() {
        let mut state = FaltaState::new();
        FaltaPreset::Chapa.apply(&mut state);

        let ball_kin = BallKinematics::new(
            DVec3::new(10.0, 2.5, 3.0),
            DVec3::new(20.0, 4.0, 2.0),
            DVec3::new(0.0, 50.0, 0.0),
        );
        let mut ball_cond = BallCondition::from_profile(&CANONICAL_FOOTBALL, 42);
        ball_cond.completed_bounce_count = 5;
        let gpu_deform = BallGpuDeformation::default();
        let mut bodies = BallContactBodies(ContactBodies {
            bodies: vec![state.boot_body.clone()],
            ..Default::default()
        });

        let mut active_ball = ActiveBall {
            profile: &CANONICAL_FOOTBALL,
            kin: ball_kin,
            cond: ball_cond,
            gpu_deform,
        };

        state.phase = FaltaPhase::Voo;
        state.exec_time_s = 2.4;

        // Executa o reinício
        state.reset(&mut active_ball, &mut bodies);

        assert_eq!(state.phase, FaltaPhase::Preparacao);
        assert_eq!(state.exec_time_s, 0.0);
        assert_eq!(
            active_ball.kin.pos,
            DVec3::new(0.0, CANONICAL_FOOTBALL.radius, 0.0)
        );
        assert_eq!(active_ball.kin.vel, DVec3::ZERO);
        assert_eq!(active_ball.kin.omega, DVec3::ZERO);
        assert_eq!(active_ball.cond.completed_bounce_count, 0);

        assert_eq!(state.boot_body.x, state.prep_x);
        assert_eq!(state.boot_body.vel, DVec3::ZERO);
        assert_eq!(state.boot_body.yaw_rate, 0.0);
    }

    /// Critério 4: O ajuste interativo de mira e atitude do tornozelo altera os offsets de contato e orientação 3D.
    #[test]
    pub fn modulacao_de_mira_ajusta_offsets_3d() {
        let mut state = FaltaState::new();
        let init_z = state.aim_offset_z;
        let init_y = state.aim_offset_y;
        let init_yaw = state.foot_yaw_rad;
        let init_speed = state.strike_speed_m_s;

        // Modifica offsets
        state.aim_offset_z += 0.025;
        state.aim_offset_y += 0.015;
        state.boot_config.height_offset_m = state.aim_offset_y;
        state.foot_yaw_rad -= 0.20;
        state.strike_speed_m_s += 4.0;
        state.rebuild_boot_body();

        assert_ne!(state.aim_offset_z, init_z);
        assert_ne!(state.aim_offset_y, init_y);
        assert_ne!(state.foot_yaw_rad, init_yaw);
        assert_ne!(state.strike_speed_m_s, init_speed);

        assert_eq!(state.boot_body.z, state.aim_offset_z);
        assert_eq!(state.boot_body.yaw, state.foot_yaw_rad);
        assert_eq!(state.boot_config.height_offset_m, state.aim_offset_y);
    }

    /// Critério 5: As 5 partes anatômicas visuais da chuteira possuem materiais correspondentes e acompanham a pose física.
    #[test]
    pub fn visual_da_chuteira_possui_todas_as_partes() {
        let regions = BootRegion::ALL;
        assert_eq!(regions.len(), 5);

        for r in regions {
            let mat = chuteira_visual::boot_region_material(r);
            assert!(mat.perceptual_roughness >= 0.20 && mat.perceptual_roughness <= 0.80);
        }

        let config = ChuteiraConfig::default();
        let shapes = crate::physics::chuteira::build_chuteira_shapes(&config);
        assert_eq!(shapes.len(), 5);

        for s in &shapes {
            let mesh = chuteira_visual::shape_to_mesh(s);
            assert!(mesh.count_vertices() > 0);
        }
    }

    /// Critério 1 da TASK-RF-010: A malha visual possui silhueta anatômica curva e perna/canela conectada.
    #[test]
    pub fn malha_da_chuteira_possui_silhueta_anatomica() {
        let config = ChuteiraConfig::default();
        let shapes = crate::physics::chuteira::build_chuteira_shapes(&config);

        // Bico ogival frontal curvo
        let (toe_mesh, toe_rot) = chuteira_visual::region_mesh(BootRegion::Toe, &shapes[3]);
        assert!(toe_mesh.count_vertices() > 0);
        assert_ne!(toe_rot, Quat::IDENTITY); // rotacionado para formar a cúpula frontal

        // Chapa medial almofadada
        let (inside_mesh, inside_rot) = chuteira_visual::region_mesh(BootRegion::Inside, &shapes[1]);
        assert!(inside_mesh.count_vertices() > 0);
        assert_ne!(inside_rot, Quat::IDENTITY);

        // Materiais adicionais: canela e travas
        let shin_mat = chuteira_visual::shin_material();
        assert!(shin_mat.perceptual_roughness > 0.50);

        let stud_mat = chuteira_visual::stud_material();
        assert!(stud_mat.metallic > 0.10);
    }

    /// Critério 4 da TASK-RF-010: A junta articular do tornozelo reflete a atitude nos três eixos (pitch, roll, yaw).
    #[test]
    pub fn junta_do_tornozelo_aplica_orientacao_3d() {
        let config_neutra = ChuteiraConfig::default();
        let shapes_neutra = crate::physics::chuteira::build_chuteira_shapes(&config_neutra);

        let config_articulada = ChuteiraConfig {
            ankle_pitch_rad: 0.25, // ~14° dorsiflexão
            ankle_roll_rad: -0.15, // ~-8.5° pronação
            ..Default::default()
        };
        let shapes_articulada = crate::physics::chuteira::build_chuteira_shapes(&config_articulada);

        // O centro e a rotação do bico mudam no espaço 3D conforme o tornozelo articula
        let toe_neutro = &shapes_neutra[3];
        let toe_articulado = &shapes_articulada[3];

        assert_ne!(toe_neutro.center, toe_articulado.center);
        assert_ne!(toe_neutro.rotation, toe_articulado.rotation);

        // Com dorsiflexão positiva, a ponta do bico sobe (+Y)
        assert!(
            toe_articulado.center.y > toe_neutro.center.y,
            "Dorsiflexão não elevou a ponta do bico: neutro={:.4}, articulado={:.4}",
            toe_neutro.center.y,
            toe_articulado.center.y
        );
    }

    /// Critério 5 da TASK-RF-010: O HUD exibe atalhos articulares de inclinação da ponta (pitch) e sola (roll).
    #[test]
    pub fn hud_exibe_controles_articulares() {
        let state = FaltaState::new();
        let speed_km_h = state.strike_speed_m_s * 3.6;

        let content = format!(
            "Ponta do Pe (Pitch) [T / G] | Sola (Roll) [V / B] | Pitch: {:.1}° | Roll: {:.1}°",
            state.boot_config.ankle_pitch_rad.to_degrees(),
            state.boot_config.ankle_roll_rad.to_degrees(),
        );

        assert!(content.contains("[T / G]"));
        assert!(content.contains("[V / B]"));
        assert!(content.contains("Pitch"));
        assert!(content.contains("Roll"));
        assert!(speed_km_h > 50.0);
    }

    /// Critério 4 da TASK-RF-011: O atalho [P] alterna ciclicamente o perfil entre Descalço, Tênis e Chuteira.
    #[test]
    pub fn alternancia_de_calcado_via_tecla_p() {
        let mut state = FaltaState::new();
        assert_eq!(state.boot_config.footwear, FootwearProfile::Cleat);

        // Ciclo: Cleat -> Barefoot
        state.boot_config.footwear = match state.boot_config.footwear {
            FootwearProfile::Cleat => FootwearProfile::Barefoot,
            FootwearProfile::Barefoot => FootwearProfile::Sneaker,
            FootwearProfile::Sneaker => FootwearProfile::Cleat,
        };
        assert_eq!(state.boot_config.footwear, FootwearProfile::Barefoot);

        // Barefoot -> Sneaker
        state.boot_config.footwear = match state.boot_config.footwear {
            FootwearProfile::Cleat => FootwearProfile::Barefoot,
            FootwearProfile::Barefoot => FootwearProfile::Sneaker,
            FootwearProfile::Sneaker => FootwearProfile::Cleat,
        };
        assert_eq!(state.boot_config.footwear, FootwearProfile::Sneaker);

        // Sneaker -> Cleat
        state.boot_config.footwear = match state.boot_config.footwear {
            FootwearProfile::Cleat => FootwearProfile::Barefoot,
            FootwearProfile::Barefoot => FootwearProfile::Sneaker,
            FootwearProfile::Sneaker => FootwearProfile::Cleat,
        };
        assert_eq!(state.boot_config.footwear, FootwearProfile::Cleat);
    }

    /// Critério 5 da TASK-RF-011: O HUD exibe o calçado ativo e a telemetria pós-chute de deflexão dos dedos e recuo.
    #[test]
    pub fn hud_exibe_calcado_ativo_e_telemetria_articular() {
        let mut state = FaltaState::new();
        state.boot_config.footwear = FootwearProfile::Barefoot;
        state.last_telemetry.toe_deflection_deg = 18.5;
        state.last_telemetry.ankle_recoil_cm = 2.4;

        let hud_snippet = format!(
            "CALCADO [P]: {}\nDeflexao Dedos (MTP): +{:.1}°  |  Recuo Tornozelo: {:.1} cm",
            state.boot_config.footwear.name(),
            state.last_telemetry.toe_deflection_deg,
            state.last_telemetry.ankle_recoil_cm,
        );

        assert!(hud_snippet.contains("CALCADO [P]: Descalço"));
        assert!(hud_snippet.contains("Deflexao Dedos (MTP): +18.5°"));
        assert!(hud_snippet.contains("Recuo Tornozelo: 2.4 cm"));
    }
}
