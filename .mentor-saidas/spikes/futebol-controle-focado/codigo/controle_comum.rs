//! Código comum dos harnesses Avian e Rapier da TASK-SPIKE-001.
//!
//! Reconstruído em 25/10/2026: o original nunca foi versionado e se perdeu. A interface é a que
//! `avian/src/main.rs` e `rapier/src/main.rs` chamam; geometria, ganhos e limiares seguem o
//! relatório do spike e o padrão do protótipo normal, sem ser cópia do código perdido.
//!
//! Cada `main.rs` adapta corpos, juntas e forças à sua engine. Aqui ficam a montagem do app, a
//! geometria do rig, os atuadores da perna direita, a bola no solver próprio, o contato pé–bola,
//! os visuais, o HUD, o diagnóstico sem janela e a telemetria de desempenho.

#[allow(dead_code)]
#[path = "../../../../src/physics/interactor.rs"]
mod interactor;
#[allow(dead_code)]
#[path = "../../../../src/physics/math.rs"]
mod math;
#[allow(dead_code)]
#[path = "../../../../src/physics/profile.rs"]
mod profile;
#[allow(dead_code)]
#[path = "../../../../src/physics/solver.rs"]
mod solver;

use std::{
    env,
    fs::{File, OpenOptions, create_dir_all},
    io::{self, BufWriter, Write},
    path::PathBuf,
    process,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use bevy::{
    ecs::entity::Entities,
    input::InputSystems,
    prelude::*,
    render::{RenderApp, RenderStartup, renderer::RenderAdapterInfo},
    time::TimeUpdateStrategy,
    transform::TransformPlugin,
    window::PrimaryWindow,
};

use interactor::InteractorTool;
use math::DVec3;
use profile::{BallProfile, CANONICAL_FOOTBALL};
use solver::{
    ArticulatedStriker, BallCondition, BallGpuDeformation, BallKinematics, CollisionPlane,
    FluidEnvironment, SURFACE_NATURAL_TURF, apply_articulated_strike,
    interpolate_render_transform, step_single_ball,
};

// ============================================================================
// 1. GEOMETRIA E CADÊNCIA (padrão do protótipo normal: 240 Hz e 4 subpassos da bola)
// ============================================================================

pub const HZ: f64 = 240.0;
const SUBPASSOS_BOLA: u32 = 4;

pub const COXA: f32 = 0.44;
pub const CANELA: f32 = 0.43;
pub const TAMANHO_PE: Vec3 = Vec3::new(0.26, 0.07, 0.10);
pub const MASSA_PE: f32 = 0.6;
pub const DIREITA_Z: f32 = 0.18;

const MASSA_COXA: f32 = 7.0;
const MASSA_CANELA: f32 = 3.2;
const RAIO_COXA: f32 = 0.065;
const RAIO_CANELA: f32 = 0.05;
/// Âncora do tornozelo no pé, igual à usada pelas juntas dos dois `main.rs`.
const ANCORA_PE_X: f32 = -0.10;
/// Dois milímetros de folga entre a sola e o piso na pose inicial.
const ALTURA_TORNOZELO: f32 = TAMANHO_PE.y + 0.002;
const ALTURA_QUADRIL: f32 = ALTURA_TORNOZELO + CANELA + COXA;
const POSICAO_BOLA_XZ: (f64, f64) = (0.45, 0.18);

const COR_COXA: Color = Color::srgb(0.95, 0.55, 0.15);
const COR_CANELA: Color = Color::srgb(0.22, 0.47, 0.92);
const COR_PE: Color = Color::srgb(0.95, 0.90, 0.74);
const COR_CORPO: Color = Color::srgb(0.55, 0.57, 0.60);
const COR_APOIO: Color = Color::srgb(0.32, 0.70, 0.38);

#[derive(Clone, Copy)]
pub enum Forma {
    /// Dimensões totais da caixa.
    Caixa(Vec3),
    /// `trecho` é o comprimento do cilindro, sem as semiesferas.
    Capsula { raio: f32, trecho: f32 },
    Esfera(f32),
}

#[derive(Component, Clone, Copy)]
pub struct Peca {
    pub forma: Forma,
    pub cor: Color,
}

#[derive(Component, Clone, Copy)]
pub struct PoseInicial(pub Transform);

#[derive(Component)]
pub struct PeDireito;

#[derive(Resource)]
pub struct Rig {
    pub pelve: Entity,
    pub coxa: Entity,
    pub canela: Entity,
    pub pe: Entity,
}

#[derive(Resource, Default)]
pub struct ControleTeste {
    pub reiniciar: bool,
    lento: bool,
}

#[derive(Resource)]
pub struct NomeCandidato(String);

#[derive(Component)]
pub struct VisualBola;

#[derive(Component)]
pub struct TextoHud;

fn capsula_vertical(comprimento: f32, raio: f32) -> Forma {
    Forma::Capsula {
        raio,
        trecho: comprimento - 2.0 * raio,
    }
}

/// Coxa, canela e pé direitos na pose inicial: forma, centro no mundo e massa.
pub fn segmentos_direitos() -> [(Peca, Vec3, f32); 3] {
    let joelho_y = ALTURA_TORNOZELO + CANELA;
    [
        (
            Peca {
                forma: capsula_vertical(COXA, RAIO_COXA),
                cor: COR_COXA,
            },
            Vec3::new(0.0, joelho_y + COXA * 0.5, DIREITA_Z),
            MASSA_COXA,
        ),
        (
            Peca {
                forma: capsula_vertical(CANELA, RAIO_CANELA),
                cor: COR_CANELA,
            },
            Vec3::new(0.0, ALTURA_TORNOZELO + CANELA * 0.5, DIREITA_Z),
            MASSA_CANELA,
        ),
        (
            Peca {
                forma: Forma::Caixa(TAMANHO_PE),
                cor: COR_PE,
            },
            Vec3::new(
                -ANCORA_PE_X,
                ALTURA_TORNOZELO - TAMANHO_PE.y * 0.5,
                DIREITA_Z,
            ),
            MASSA_PE,
        ),
    ]
}

/// Cria a referência fixa (pelve, tronco, cabeça e perna esquerda) e devolve a pelve, que a
/// engine transforma em corpo estático para ancorar o quadril direito.
pub fn montar_referencia(commands: &mut Commands) -> Entity {
    let pelve = commands
        .spawn((
            Peca {
                forma: Forma::Caixa(Vec3::new(0.22, 0.16, 0.50)),
                cor: COR_CORPO,
            },
            Transform::from_xyz(0.0, ALTURA_QUADRIL, 0.0),
        ))
        .id();

    let tronco_y = ALTURA_QUADRIL + 0.08 + 0.35;
    let fixas = [
        (capsula_vertical(0.70, 0.15), COR_CORPO, Vec3::new(0.0, tronco_y, 0.0)),
        (
            Forma::Esfera(0.11),
            COR_CORPO,
            Vec3::new(0.0, tronco_y + 0.48, 0.0),
        ),
        (
            capsula_vertical(COXA, RAIO_COXA),
            COR_APOIO,
            Vec3::new(0.0, ALTURA_TORNOZELO + CANELA + COXA * 0.5, -DIREITA_Z),
        ),
        (
            capsula_vertical(CANELA, RAIO_CANELA),
            COR_APOIO,
            Vec3::new(0.0, ALTURA_TORNOZELO + CANELA * 0.5, -DIREITA_Z),
        ),
        (
            Forma::Caixa(TAMANHO_PE),
            COR_APOIO,
            Vec3::new(-ANCORA_PE_X, ALTURA_TORNOZELO - TAMANHO_PE.y * 0.5, -DIREITA_Z),
        ),
    ];
    for (forma, cor, posicao) in fixas {
        commands.spawn((Peca { forma, cor }, Transform::from_translation(posicao)));
    }
    pelve
}

// ============================================================================
// 2. APP, ENTRADA E TEMPO
// ============================================================================

/// Monta o app comum. Devolve `true` no segundo item quando o argumento pede o diagnóstico sem
/// janela; `contact`, `--contact` e `--interactive` abrem a mesma cena interativa.
pub fn preparar_app(nome: &str) -> (App, bool) {
    let mut diagnostico = false;
    for argumento in env::args().skip(1) {
        match argumento.as_str() {
            "--diagnostico" | "diagnostico" => diagnostico = true,
            "contact" | "--contact" | "--interactive" => {}
            outro => eprintln!("[SPIKE] argumento ignorado: {outro}"),
        }
    }

    let mut app = App::new();
    if diagnostico {
        app.add_plugins((MinimalPlugins, TransformPlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / HZ,
            )));
    } else {
        app.add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("Spike {nome} · perna direita graybox"),
                resolution: (1480, 920).into(),
                ..default()
            }),
            ..default()
        }));
    }

    app.insert_resource(Time::<Fixed>::from_hz(HZ))
        .insert_resource(NomeCandidato(nome.to_owned()))
        .insert_resource(SimulacaoBola::nova())
        .init_resource::<ControleTeste>()
        .add_systems(PreUpdate, controles_de_teste.after(InputSystems));
    (app, diagnostico)
}

/// `C` alterna 1x/¼, `P` pausa e `R` restaura perna e bola. A câmera lenta e a pausa agem no
/// relógio virtual, que alimenta o `FixedUpdate`: engine e bola mudam de ritmo juntas.
pub fn controles_de_teste(
    teclas: Res<ButtonInput<KeyCode>>,
    mut controle: ResMut<ControleTeste>,
    mut tempo: ResMut<Time<Virtual>>,
    mut bola: ResMut<SimulacaoBola>,
) {
    if teclas.just_pressed(KeyCode::KeyC) {
        controle.lento = !controle.lento;
        tempo.set_relative_speed(if controle.lento { 0.25 } else { 1.0 });
    }
    if teclas.just_pressed(KeyCode::KeyP) {
        if tempo.is_paused() {
            tempo.unpause();
        } else {
            tempo.pause();
        }
    }
    if teclas.just_pressed(KeyCode::KeyR) {
        controle.reiniciar = true;
        bola.reiniciar();
        tempo.unpause();
    }
}

// ============================================================================
// 3. ATUADORES DA PERNA DIREITA
// ============================================================================

struct GanhoPd {
    kp: f32,
    kd: f32,
    limite: f32,
}

const QUADRIL_FLEXAO: GanhoPd = GanhoPd {
    kp: 300.0,
    kd: 12.0,
    limite: 150.0,
};
const QUADRIL_ABDUCAO: GanhoPd = GanhoPd {
    kp: 200.0,
    kd: 14.0,
    limite: 90.0,
};
const JOELHO: GanhoPd = GanhoPd {
    kp: 120.0,
    kd: 4.0,
    limite: 80.0,
};
const ALVO_RECUO: f32 = -0.9;
const ALVO_AVANCO: f32 = 1.1;
const ALVO_FLEXAO_JOELHO: f32 = -1.7;
const ALVO_ABERTURA: f32 = 0.60;

/// Rigidez passiva: segura torção e abertura do quadril e o tornozelo sem preparar o chute.
const RIGIDEZ_ABDUCAO_PASSIVA: f32 = 25.0;
const AMORTECIMENTO_ABDUCAO_PASSIVA: f32 = 2.0;
const RIGIDEZ_TORCAO: f32 = 40.0;
const AMORTECIMENTO_TORCAO: f32 = 3.0;
const RIGIDEZ_TORNOZELO: f32 = 3.0;
const AMORTECIMENTO_TORNOZELO: f32 = 0.15;

fn pd(ganho: &GanhoPd, alvo: f32, angulo: f32, taxa: f32) -> f32 {
    (ganho.kp * (alvo - angulo) - ganho.kd * taxa).clamp(-ganho.limite, ganho.limite)
}

/// Ângulos do quadril (relativos à pelve fixa, alinhada ao mundo) e do joelho, em radianos.
/// Flexão positiva leva o pé para +X; abertura positiva leva o pé para +Z; joelho negativo dobra.
struct AngulosPerna {
    direcao_coxa: Vec3,
    flexao: f32,
    abertura: f32,
    torcao: f32,
    eixo_joelho: Vec3,
    joelho: f32,
}

fn angulos_perna(rot_coxa: Quat, rot_canela: Quat) -> AngulosPerna {
    let direcao_coxa = rot_coxa * Vec3::NEG_Y;
    let balanco = Quat::from_rotation_arc(Vec3::NEG_Y, direcao_coxa);
    let mut torcao = balanco.inverse() * rot_coxa;
    if torcao.w < 0.0 {
        torcao = -torcao;
    }
    let eixo_joelho = rot_coxa * Vec3::Z;
    let direcao_canela = rot_canela * Vec3::NEG_Y;
    AngulosPerna {
        direcao_coxa,
        flexao: direcao_coxa.x.atan2(-direcao_coxa.y),
        abertura: direcao_coxa.z.atan2(direcao_coxa.x.hypot(direcao_coxa.y)),
        torcao: 2.0 * torcao.y.atan2(torcao.w),
        eixo_joelho,
        joelho: eixo_joelho
            .dot(direcao_coxa.cross(direcao_canela))
            .atan2(direcao_coxa.dot(direcao_canela)),
    }
}

/// Torques no mundo para coxa, canela e pé. Cada tecla só age enquanto pressionada; sem
/// entrada restam gravidade, inércia, juntas, piso e as rigidezes passivas.
pub fn torques_da_perna(
    teclas: &ButtonInput<KeyCode>,
    rotacoes: [Quat; 3],
    velocidades_angulares: [Vec3; 3],
) -> [Vec3; 3] {
    let [rot_coxa, rot_canela, rot_pe] = rotacoes;
    let [w_coxa, w_canela, w_pe] = velocidades_angulares;
    let angulos = angulos_perna(rot_coxa, rot_canela);
    let segura = |a: KeyCode, b: KeyCode| teclas.pressed(a) && !teclas.pressed(b);

    let flexao = if segura(KeyCode::KeyQ, KeyCode::KeyE) {
        pd(&QUADRIL_FLEXAO, ALVO_RECUO, angulos.flexao, w_coxa.z)
    } else if segura(KeyCode::KeyE, KeyCode::KeyQ) {
        pd(&QUADRIL_FLEXAO, ALVO_AVANCO, angulos.flexao, w_coxa.z)
    } else {
        0.0
    };

    let taxa_abertura = -w_coxa.x;
    let abertura = if segura(KeyCode::KeyA, KeyCode::KeyD) {
        pd(&QUADRIL_ABDUCAO, ALVO_ABERTURA, angulos.abertura, taxa_abertura)
    } else if segura(KeyCode::KeyD, KeyCode::KeyA) {
        pd(&QUADRIL_ABDUCAO, 0.0, angulos.abertura, taxa_abertura)
    } else {
        -RIGIDEZ_ABDUCAO_PASSIVA * angulos.abertura - AMORTECIMENTO_ABDUCAO_PASSIVA * taxa_abertura
    };

    // A torção é medida em torno do +Y local da coxa, que é o oposto de `direcao_coxa`:
    // a mola restauradora entra com sinal positivo neste eixo.
    let torcao = RIGIDEZ_TORCAO * angulos.torcao
        - AMORTECIMENTO_TORCAO * w_coxa.dot(angulos.direcao_coxa);

    let taxa_joelho = (w_canela - w_coxa).dot(angulos.eixo_joelho);
    let joelho = if segura(KeyCode::KeyW, KeyCode::KeyS) {
        pd(&JOELHO, ALVO_FLEXAO_JOELHO, angulos.joelho, taxa_joelho)
    } else if segura(KeyCode::KeyS, KeyCode::KeyW) {
        pd(&JOELHO, 0.0, angulos.joelho, taxa_joelho)
    } else {
        0.0
    };

    let mut relativa = rot_canela.inverse() * rot_pe;
    if relativa.w < 0.0 {
        relativa = -relativa;
    }
    let desvio_tornozelo = rot_canela * (Vec3::new(relativa.x, relativa.y, relativa.z) * 2.0);
    let tornozelo =
        -RIGIDEZ_TORNOZELO * desvio_tornozelo - AMORTECIMENTO_TORNOZELO * (w_pe - w_canela);

    let joelho = angulos.eixo_joelho * joelho;
    [
        Vec3::Z * flexao + Vec3::NEG_X * abertura + angulos.direcao_coxa * torcao - joelho,
        joelho - tornozelo,
        tornozelo,
    ]
}

// ============================================================================
// 4. BOLA NO SOLVER PRÓPRIO E CONTATO PÉ–BOLA
// ============================================================================

#[derive(Clone, Copy)]
struct RegistroContato {
    velocidade_pe_no_ponto: DVec3,
    velocidade_bola_saida: DVec3,
}

/// Estado da bola, sob autoridade única do solver do produto.
#[derive(Resource)]
pub struct SimulacaoBola {
    perfil: &'static BallProfile,
    kin: BallKinematics,
    condicao: BallCondition,
    deformacao: BallGpuDeformation,
    piso: [CollisionPlane; 1],
    ambiente: FluidEnvironment,
    contatos: u32,
    em_contato: bool,
    ultimo_contato: Option<RegistroContato>,
}

impl SimulacaoBola {
    fn nova() -> Self {
        let perfil = &CANONICAL_FOOTBALL;
        let posicao = DVec3::new(POSICAO_BOLA_XZ.0, perfil.radius, POSICAO_BOLA_XZ.1);
        Self {
            perfil,
            kin: BallKinematics::new(posicao, DVec3::ZERO, DVec3::ZERO),
            condicao: BallCondition::from_profile(perfil, 42),
            deformacao: BallGpuDeformation::default(),
            piso: CollisionPlane::flat_ground(SURFACE_NATURAL_TURF),
            ambiente: FluidEnvironment::default(),
            contatos: 0,
            em_contato: false,
            ultimo_contato: None,
        }
    }

    fn reiniciar(&mut self) {
        *self = Self::nova();
    }
}

fn para_f64(v: Vec3) -> DVec3 {
    DVec3::new(f64::from(v.x), f64::from(v.y), f64::from(v.z))
}

fn para_f32(v: DVec3) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

/// Avança a bola um passo fixo (4 subpassos, como o protótipo) e resolve o contato com a caixa
/// do pé. Devolve o impulso linear e o angular (mundo) que a engine aplica de volta ao pé.
pub fn passo_bola(
    bola: &mut SimulacaoBola,
    pe: Transform,
    velocidade_pe: Vec3,
    velocidade_angular_pe: Vec3,
    dt: f64,
) -> (Vec3, Vec3) {
    bola.kin.save_previous_step();
    let sub_dt = dt / f64::from(SUBPASSOS_BOLA);
    for _ in 0..SUBPASSOS_BOLA {
        step_single_ball(
            bola.perfil,
            &mut bola.kin,
            &mut bola.condicao,
            &mut bola.deformacao,
            &bola.piso,
            &bola.ambiente,
            sub_dt,
            true,
        );
    }
    contato_pe_bola(bola, pe, velocidade_pe, velocidade_angular_pe)
}

fn contato_pe_bola(
    bola: &mut SimulacaoBola,
    pe: Transform,
    velocidade_pe: Vec3,
    velocidade_angular_pe: Vec3,
) -> (Vec3, Vec3) {
    let raio = bola.perfil.radius as f32;
    let centro = para_f32(bola.kin.pos);
    let meia = TAMANHO_PE * 0.5;
    let local = pe.rotation.inverse() * (centro - pe.translation);
    let mais_proximo = local.clamp(-meia, meia);
    let fora = local - mais_proximo;
    let distancia = fora.length();

    if distancia >= raio {
        if distancia > raio + 0.002 {
            bola.em_contato = false;
        }
        return (Vec3::ZERO, Vec3::ZERO);
    }

    let (ponto_local, normal_local) = if distancia > 1e-6 {
        (mais_proximo, fora / distancia)
    } else {
        // Centro dentro da caixa: sai pela face mais próxima.
        let folga = meia - local.abs();
        let eixo = if folga.x <= folga.y && folga.x <= folga.z {
            Vec3::X * local.x.signum()
        } else if folga.y <= folga.z {
            Vec3::Y * local.y.signum()
        } else {
            Vec3::Z * local.z.signum()
        };
        (local + eixo * folga.dot(eixo.abs()), eixo)
    };
    let ponto_pe = pe.translation + pe.rotation * ponto_local;
    let normal = pe.rotation * normal_local;
    let braco_pe = ponto_pe - pe.translation;
    let velocidade_no_ponto = velocidade_pe + velocidade_angular_pe.cross(braco_pe);

    let (_, coeficiente, atrito, restituicao_tangencial, rigidez) =
        InteractorTool::FootInstep.base_properties();
    let golpe = ArticulatedStriker {
        contact_point_world: para_f64(centro - normal * raio),
        striker_normal_world: para_f64(normal),
        striker_velocity: para_f64(velocidade_no_ponto),
        effective_mass_kg: f64::from(MASSA_PE),
        joint_stiffness: rigidez,
        anatomical_cor_factor: coeficiente,
        surface_friction: atrito,
        tangential_restitution: restituicao_tangencial,
    };
    let (impulso_normal, impulso_tangencial, _) = apply_articulated_strike(
        bola.perfil,
        &mut bola.kin,
        &mut bola.condicao,
        &mut bola.deformacao,
        &golpe,
    );
    let impulso_bola = para_f32(impulso_normal + impulso_tangencial);
    if impulso_bola == Vec3::ZERO {
        return (Vec3::ZERO, Vec3::ZERO);
    }

    if !bola.em_contato {
        bola.contatos += 1;
        bola.ultimo_contato = Some(RegistroContato {
            velocidade_pe_no_ponto: para_f64(velocidade_no_ponto),
            velocidade_bola_saida: bola.kin.vel,
        });
    }
    bola.em_contato = true;
    let reacao = -impulso_bola;
    (reacao, braco_pe.cross(reacao))
}

/// Variação de velocidade angular do pé para um impulso angular no mundo (inércia da caixa).
pub fn variacao_angular_pe(rotacao: Quat, impulso_angular: Vec3) -> Vec3 {
    let t = TAMANHO_PE;
    let inercia = Vec3::new(
        t.y * t.y + t.z * t.z,
        t.x * t.x + t.z * t.z,
        t.x * t.x + t.y * t.y,
    ) * (MASSA_PE / 12.0);
    rotacao * ((rotacao.inverse() * impulso_angular) / inercia)
}

// ============================================================================
// 5. VISUAIS E HUD
// ============================================================================

pub fn montar_visuais(
    mut commands: Commands,
    mut malhas: ResMut<Assets<Mesh>>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    pecas: Query<(Entity, &Peca)>,
    bola: Res<SimulacaoBola>,
) {
    for (entidade, peca) in &pecas {
        let malha = match peca.forma {
            Forma::Caixa(t) => malhas.add(Cuboid::new(t.x, t.y, t.z)),
            Forma::Capsula { raio, trecho } => malhas.add(Capsule3d::new(raio, trecho)),
            Forma::Esfera(r) => malhas.add(Sphere::new(r)),
        };
        commands.entity(entidade).insert((
            Mesh3d(malha),
            MeshMaterial3d(materiais.add(StandardMaterial {
                base_color: peca.cor,
                perceptual_roughness: 0.8,
                ..default()
            })),
        ));
    }

    commands.spawn((
        Mesh3d(malhas.add(Plane3d::default().mesh().size(8.0, 5.0))),
        MeshMaterial3d(materiais.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.24, 0.20),
            perceptual_roughness: 0.92,
            ..default()
        })),
        Transform::default(),
    ));
    commands.spawn((
        Mesh3d(malhas.add(Sphere::new(bola.perfil.radius as f32).mesh().ico(4).unwrap())),
        MeshMaterial3d(materiais.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.96, 0.94),
            perceptual_roughness: 0.4,
            ..default()
        })),
        Transform::from_translation(para_f32(bola.kin.pos)),
        VisualBola,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 6.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            intensity: 600_000.0,
            range: 20.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-1.5, 2.5, 2.0),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.9, 1.1, 2.9).looking_at(Vec3::new(0.25, 0.55, 0.0), Vec3::Y),
    ));
    commands.spawn((
        Text::new("Carregando HUD..."),
        TextFont {
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.96, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(12.0),
            ..default()
        },
        TextoHud,
    ));
}

/// Interpola a bola entre passos fixos com `overstep_fraction_f64`, como o protótipo normal.
pub fn atualizar_visuais(
    tempo_fixo: Res<Time<Fixed>>,
    bola: Res<SimulacaoBola>,
    mut visuais: Query<&mut Transform, With<VisualBola>>,
) {
    let (posicao, rotacao) =
        interpolate_render_transform(&bola.kin, tempo_fixo.overstep_fraction_f64());
    for mut transform in &mut visuais {
        transform.translation = Vec3::from_array(posicao);
        transform.rotation = Quat::from_array(rotacao);
    }
}

const COMANDOS: [(KeyCode, &str); 6] = [
    (KeyCode::KeyQ, "Q recuar coxa"),
    (KeyCode::KeyE, "E avançar coxa"),
    (KeyCode::KeyW, "W dobrar joelho"),
    (KeyCode::KeyS, "S estender joelho"),
    (KeyCode::KeyA, "A abrir perna"),
    (KeyCode::KeyD, "D retornar perna"),
];

#[derive(Clone, Copy, PartialEq)]
pub struct ChaveHud {
    teclas: u8,
    lento: bool,
    pausado: bool,
    contatos: u32,
    velocidade_cm_s: i32,
}

/// Reescreve o HUD só quando algo exibido muda.
pub fn atualizar_hud(
    teclas: Res<ButtonInput<KeyCode>>,
    tempo: Res<Time<Virtual>>,
    bola: Res<SimulacaoBola>,
    nome: Res<NomeCandidato>,
    mut textos: Query<&mut Text, With<TextoHud>>,
    mut anterior: Local<Option<ChaveHud>>,
) {
    let mascara = COMANDOS
        .iter()
        .enumerate()
        .filter(|(_, (tecla, _))| teclas.pressed(*tecla))
        .fold(0u8, |m, (i, _)| m | (1 << i));
    let velocidade = bola.kin.vel.length();
    let chave = ChaveHud {
        teclas: mascara,
        lento: tempo.relative_speed() < 0.99,
        pausado: tempo.is_paused(),
        contatos: bola.contatos,
        velocidade_cm_s: (velocidade * 100.0).round() as i32,
    };
    if *anterior == Some(chave) {
        return;
    }
    *anterior = Some(chave);

    let Ok(mut texto) = textos.single_mut() else {
        return;
    };
    let ativos = COMANDOS
        .iter()
        .enumerate()
        .filter(|(i, _)| mascara & (1 << i) != 0)
        .map(|(_, (_, rotulo))| *rotulo)
        .collect::<Vec<_>>();
    let ativos = if ativos.is_empty() {
        "nenhum".to_owned()
    } else {
        ativos.join(" + ")
    };
    **texto = format!(
        "Spike {} · perna direita física · bola no solver próprio\n\
         Velocidade: {} | {} | Contatos válidos: {} | Bola: {:.2} m/s\n\
         Comando ativo: {}\n\
         Coxa laranja · Canela azul · Pé creme · Corpo cinza e perna verde fixos\n\
         Q/E coxa · W/S joelho · A/D abrir/retornar · C 1x/¼ · P pausa · R reinicia",
        nome.0,
        if chave.lento { "¼ (lenta)" } else { "1x" },
        if chave.pausado { "PAUSADO" } else { "rodando" },
        chave.contatos,
        velocidade,
        ativos,
    );
}

// ============================================================================
// 6. DIAGNÓSTICO SEM JANELA
// ============================================================================

struct Diagnostico {
    app: App,
    falhas: u32,
    custo_passo_ms: Vec<f64>,
}

impl Diagnostico {
    fn passo_fixo_s(&self) -> f64 {
        self.app.world().resource::<Time<Fixed>>().timestep().as_secs_f64()
    }

    fn tempo_fixo_s(&self) -> f64 {
        self.app.world().resource::<Time<Fixed>>().elapsed_secs_f64()
    }

    /// Roda `n` atualizações com as teclas mantidas; mede o custo das que executam um passo fixo.
    fn rodar(&mut self, n: usize, mantidas: &[KeyCode]) {
        let passo = self.passo_fixo_s();
        for _ in 0..n {
            {
                let mut teclas = self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                for tecla in mantidas {
                    teclas.press(*tecla);
                }
            }
            let antes = self.tempo_fixo_s();
            let inicio = Instant::now();
            self.app.update();
            let custo = inicio.elapsed().as_secs_f64() * 1000.0;
            if ((self.tempo_fixo_s() - antes) / passo).round() as i64 == 1 {
                self.custo_passo_ms.push(custo);
            }
            self.app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();
        }
        self.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release_all();
    }

    fn tocar(&mut self, tecla: KeyCode) {
        self.app
            .world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(tecla);
        self.app.update();
        let mut teclas = self.app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        teclas.release_all();
        teclas.clear();
    }

    fn reiniciar(&mut self) {
        self.tocar(KeyCode::KeyR);
        self.rodar(24, &[]);
    }

    fn pose(&self, entidade: Entity) -> Transform {
        *self
            .app
            .world()
            .get::<Transform>(entidade)
            .expect("entidade do rig sem Transform")
    }

    fn angulos(&self) -> AngulosPerna {
        let rig = self.app.world().resource::<Rig>();
        let (coxa, canela) = (rig.coxa, rig.canela);
        angulos_perna(self.pose(coxa).rotation, self.pose(canela).rotation)
    }

    fn pe(&self) -> Vec3 {
        let pe = self.app.world().resource::<Rig>().pe;
        self.pose(pe).translation
    }

    fn bola(&self) -> &SimulacaoBola {
        self.app.world().resource::<SimulacaoBola>()
    }

    fn checar(&mut self, nome: &str, aprovado: bool, detalhe: String) {
        println!("[{}] {nome}: {detalhe}", if aprovado { "OK" } else { "FALHA" });
        if !aprovado {
            self.falhas += 1;
        }
    }

    /// Mantém as teclas por `n` atualizações e devolve o extremo de `medida` no período.
    fn extremo(
        &mut self,
        n: usize,
        teclas: &[KeyCode],
        medida: fn(&Self) -> f32,
        minimo: bool,
    ) -> f32 {
        let mut extremo = medida(self);
        for _ in 0..n {
            self.rodar(1, teclas);
            let valor = medida(self);
            extremo = if minimo {
                extremo.min(valor)
            } else {
                extremo.max(valor)
            };
        }
        extremo
    }
}

fn percentil_95(valores: &[f64]) -> f64 {
    if valores.is_empty() {
        return 0.0;
    }
    let mut ordenados = valores.to_vec();
    ordenados.sort_by(f64::total_cmp);
    let indice = ((ordenados.len() as f64 * 0.95).ceil() as usize).saturating_sub(1);
    ordenados[indice]
}

fn perfil_cargo() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

/// Executa a mesma montagem sem janela, com teclas simuladas, e confere os comportamentos do
/// roteiro. Sai com código 1 se algum falhar. O custo medido é o de `App::update` com um passo
/// fixo: inclui atuadores, engine, contato e a sobrecarga do agendador, sem renderização.
pub fn executar_diagnostico(mut app: App) {
    app.finish();
    app.cleanup();
    let nome = app.world().resource::<NomeCandidato>().0.clone();
    println!(
        "candidate={nome} mode=diagnostico cargo_profile={} fixed_hz={HZ} ball_substeps={SUBPASSOS_BOLA}",
        perfil_cargo()
    );
    let mut d = Diagnostico {
        app,
        falhas: 0,
        custo_passo_ms: Vec::with_capacity(8_192),
    };

    d.rodar(2, &[]);
    let pelve = d.app.world().resource::<Rig>().pelve;
    let pelve_inicial = d.pose(pelve).translation;
    let pe_inicial = d.pe();

    let pe_mais_alto = d.extremo(480, &[], |d| d.pe().y, false);
    let deslocamento_pelve = (d.pose(pelve).translation - pelve_inicial).length();
    d.checar(
        "base fixa",
        deslocamento_pelve < 1e-4,
        format!("pelve deslocou {deslocamento_pelve:.6} m em 2 s"),
    );
    d.checar(
        "sem entrada o pé não se prepara",
        pe_mais_alto < pe_inicial.y + 0.03,
        format!(
            "pé y inicial {:.3} m, máximo {pe_mais_alto:.3} m",
            pe_inicial.y
        ),
    );
    let (contatos, velocidade) = (d.bola().contatos, d.bola().kin.vel.length());
    d.checar(
        "sem entrada a bola não recebe impulso",
        contatos == 0 && velocidade < 0.05,
        format!("contatos {contatos}, bola {velocidade:.3} m/s"),
    );

    d.reiniciar();
    let flexao = d.extremo(144, &[KeyCode::KeyQ], |d| d.angulos().flexao, true);
    d.checar(
        "Q recua a coxa",
        flexao < -0.25,
        format!("flexão mínima do quadril {flexao:.3} rad"),
    );

    d.reiniciar();
    let joelho = d.extremo(144, &[KeyCode::KeyW], |d| d.angulos().joelho, true);
    d.checar(
        "W dobra o joelho",
        joelho < -1.2,
        format!("ângulo mínimo do joelho {joelho:.3} rad (relatório: ~-1,68)"),
    );

    // Validação humana de 25/10 reprovou ~19° como "apenas alguns graus": exige ~26° ou mais.
    d.reiniciar();
    let (mut abertura, mut torcao_maxima) = (0.0_f32, 0.0_f32);
    for _ in 0..144 {
        d.rodar(1, &[KeyCode::KeyA]);
        let angulos = d.angulos();
        abertura = abertura.max(angulos.abertura);
        torcao_maxima = torcao_maxima.max(angulos.torcao.abs());
    }
    let z_aberto = d.pe().z;
    for _ in 0..192 {
        d.rodar(1, &[KeyCode::KeyD]);
        torcao_maxima = torcao_maxima.max(d.angulos().torcao.abs());
    }
    let z_retorno = d.pe().z;
    // Sem limite de torção na junta do Avian, só a mola passiva segura a coxa.
    d.checar(
        "torção do quadril contida ao abrir e retornar",
        torcao_maxima < 0.15,
        format!("torção máxima {torcao_maxima:.3} rad"),
    );
    d.checar(
        "A abre e D retorna a perna",
        abertura > 0.45 && (z_retorno - DIREITA_Z).abs() < 0.06,
        format!(
            "abertura máxima {abertura:.3} rad ({:.0}°); pé z {:.3} → {z_aberto:.3} → {z_retorno:.3} m",
            abertura.to_degrees(),
            pe_inicial.z
        ),
    );

    d.reiniciar();
    let mut atualizacoes = 0;
    while d.bola().contatos == 0 && atualizacoes < 360 {
        d.rodar(1, &[KeyCode::KeyE, KeyCode::KeyS]);
        atualizacoes += 1;
    }
    d.rodar(120, &[]);
    let bola = d.bola();
    let (contatos, v) = (bola.contatos, bola.kin.vel);
    let registro = bola.ultimo_contato;
    let detalhe = registro.map_or_else(
        || "nenhum contato".to_owned(),
        |r| {
            let (pe, saida) = (r.velocidade_pe_no_ponto, r.velocidade_bola_saida);
            format!(
                "contatos {contatos} após {atualizacoes} passos; pé no ponto ({:.3}, {:.3}, {:.3}) m/s; \
                 saída ({:.3}, {:.3}, {:.3}) m/s; 0,5 s depois ({:.3}, {:.3}, {:.3}) m/s",
                pe.x, pe.y, pe.z, saida.x, saida.y, saida.z, v.x, v.y, v.z
            )
        },
    );
    let saida_x = registro.map_or(0.0, |r| r.velocidade_bola_saida.x);
    let saida_z = registro.map_or(0.0, |r| r.velocidade_bola_saida.z);
    d.checar(
        "E/S levam o pé à bola, que sai em +X",
        contatos >= 1 && saida_x > 0.2 && saida_x > saida_z.abs(),
        detalhe,
    );

    d.reiniciar();
    d.tocar(KeyCode::KeyC);
    let antes = d.tempo_fixo_s();
    d.rodar(240, &[]);
    let razao = (d.tempo_fixo_s() - antes) / (240.0 / HZ);
    d.checar(
        "C reduz o avanço do tempo físico para ¼",
        (razao - 0.25).abs() < 0.03,
        format!("razão tempo físico / tempo do relógio {razao:.3}"),
    );

    d.tocar(KeyCode::KeyP);
    let (antes, coxa_antes) = (d.tempo_fixo_s(), d.angulos().flexao);
    d.rodar(120, &[KeyCode::KeyE]);
    let parado = d.tempo_fixo_s() - antes;
    let variacao = (d.angulos().flexao - coxa_antes).abs();
    d.checar(
        "P pausa a física",
        parado == 0.0 && variacao < 1e-6,
        format!("avanço {parado:.4} s; coxa variou {variacao:.2e} rad com E pressionada"),
    );
    d.tocar(KeyCode::KeyP);

    d.rodar(96, &[KeyCode::KeyE]);
    d.reiniciar();
    let velocidade_relativa = d.app.world().resource::<Time<Virtual>>().relative_speed();
    let flexao_restaurada = d.angulos().flexao;
    d.checar(
        "R restaura a perna e mantém a câmera lenta",
        (velocidade_relativa - 0.25).abs() < 1e-6 && flexao_restaurada.abs() < 0.05,
        format!("velocidade {velocidade_relativa}; flexão {flexao_restaurada:.3} rad"),
    );
    d.tocar(KeyCode::KeyC);

    let tempo_total = d.tempo_fixo_s();
    d.checar(
        "continua depois de cinco segundos",
        tempo_total > 5.0,
        format!("tempo físico total {tempo_total:.2} s"),
    );

    let custos = &d.custo_passo_ms;
    let media = custos.iter().sum::<f64>() / custos.len().max(1) as f64;
    let maximo = custos.iter().copied().fold(0.0, f64::max);
    println!(
        "custo_update_com_1_passo_fixo_ms media={media:.4} p95={:.4} max={maximo:.4} amostras={} orcamento_passo_240hz_ms={:.3}",
        percentil_95(custos),
        custos.len(),
        1000.0 / HZ
    );
    println!(
        "resultado={} falhas={}",
        if d.falhas == 0 { "APROVADO" } else { "REPROVADO" },
        d.falhas
    );
    if d.falhas > 0 {
        process::exit(1);
    }
}

// ============================================================================
// 7. TELEMETRIA DE DESEMPENHO (mesmo contrato JSONL do protótipo normal)
// ============================================================================

const INTERVALO_AMOSTRA_S: f64 = 1.0;
const METRICA_CONTATO: &str = "foot_ball_contacts";

#[derive(Resource, Clone)]
struct AdaptadorCompartilhado(Arc<Mutex<Option<String>>>);

#[derive(Resource)]
pub struct TelemetriaDesempenho {
    arquivo: BufWriter<File>,
    adaptador: AdaptadorCompartilhado,
    adaptador_gravado: Option<String>,
    subpassos_engine: u32,
    inicio_fisica: Option<Instant>,
    quadros_ms: Vec<f64>,
    fisica_ms: Vec<f64>,
    janela_real_s: f64,
    sessao_real_s: f64,
    passos_fixos: u64,
    indice: u64,
    contatos_anteriores: u32,
    erro_relatado: bool,
}

impl TelemetriaDesempenho {
    fn gravar(&mut self, linha: &str) {
        if self.erro_relatado {
            return;
        }
        if writeln!(self.arquivo, "{linha}")
            .and_then(|()| self.arquivo.flush())
            .is_err()
        {
            eprintln!("[PERF_TELEMETRY] falha ao gravar amostra; a simulação continua.");
            self.erro_relatado = true;
        }
    }
}

fn json_texto(valor: &str) -> String {
    let mut escapado = String::with_capacity(valor.len() + 2);
    escapado.push('"');
    for caractere in valor.chars() {
        match caractere {
            '"' => escapado.push_str("\\\""),
            '\\' => escapado.push_str("\\\\"),
            '\n' => escapado.push_str("\\n"),
            '\r' => escapado.push_str("\\r"),
            '\t' => escapado.push_str("\\t"),
            c if c.is_control() => escapado.push(' '),
            c => escapado.push(c),
        }
    }
    escapado.push('"');
    escapado
}

fn json_numero(valor: f64, casas: usize) -> String {
    if valor.is_finite() {
        format!("{valor:.casas$}")
    } else {
        "null".to_owned()
    }
}

/// Abre um JSONL exclusivo por execução em `saida/telemetria-performance/`.
pub fn iniciar_telemetria_desempenho(
    app: &mut App,
    engine: &str,
    versao_engine: &str,
    subpassos_engine: u32,
) -> io::Result<PathBuf> {
    let pasta = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../saida/telemetria-performance"
    ));
    create_dir_all(&pasta)?;
    let sessao_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let caminho = pasta.join(format!("{engine}-{sessao_ms}-{}.jsonl", process::id()));
    let arquivo = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&caminho)?;
    let mut arquivo = BufWriter::new(arquivo);
    let threads = thread::available_parallelism()
        .map(|n| n.get().to_string())
        .unwrap_or_else(|_| "null".to_owned());

    writeln!(
        arquivo,
        "{{\"type\":\"start\",\"schema_version\":1,\"session_unix_ms\":{sessao_ms},\"app_package\":{},\"app_version\":{},\"bevy_version\":\"0.20.0\",\"engine\":{},\"engine_version\":{},\"mode\":\"interactive\",\"ball_profile\":{},\"cargo_profile\":{},\"debug_assertions\":{},\"os\":{},\"architecture\":{},\"logical_threads\":{threads},\"fixed_hz\":{HZ},\"engine_substeps_per_fixed_update\":{subpassos_engine},\"ball_substeps_per_fixed_update\":{SUBPASSOS_BOLA},\"contact_metric\":{},\"initial_paused\":false,\"initial_time_scale\":1.0000}}",
        json_texto(env!("CARGO_PKG_NAME")),
        json_texto(env!("CARGO_PKG_VERSION")),
        json_texto(engine),
        json_texto(versao_engine),
        json_texto(CANONICAL_FOOTBALL.name),
        json_texto(perfil_cargo()),
        cfg!(debug_assertions),
        json_texto(env::consts::OS),
        json_texto(env::consts::ARCH),
        json_texto(METRICA_CONTATO),
    )?;
    arquivo.flush()?;

    let adaptador = AdaptadorCompartilhado(Arc::new(Mutex::new(None)));
    app.world_mut().insert_resource(TelemetriaDesempenho {
        arquivo,
        adaptador: adaptador.clone(),
        adaptador_gravado: None,
        subpassos_engine,
        inicio_fisica: None,
        quadros_ms: Vec::with_capacity(240),
        fisica_ms: Vec::with_capacity(480),
        janela_real_s: 0.0,
        sessao_real_s: 0.0,
        passos_fixos: 0,
        indice: 0,
        contatos_anteriores: 0,
        erro_relatado: false,
    });
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(adaptador)
            .add_systems(RenderStartup, capturar_adaptador);
    } else {
        eprintln!("[PERF_TELEMETRY] Bevy não disponibilizou o sub-app de renderização.");
    }
    Ok(caminho)
}

fn capturar_adaptador(info: Res<RenderAdapterInfo>, compartilhado: Res<AdaptadorCompartilhado>) {
    let descricao = format!(
        "name={} vendor={} device={} type={:?} backend={:?} driver={} driver_info={}",
        info.name,
        info.vendor,
        info.device,
        info.device_type,
        info.backend,
        info.driver,
        info.driver_info
    );
    if let Ok(mut vaga) = compartilhado.0.lock() {
        *vaga = Some(descricao);
    }
}

/// Marca o início do bloco atuadores + engine + contato no `FixedUpdate`.
pub fn iniciar_medicao_fisica(mut telemetria: Option<ResMut<TelemetriaDesempenho>>) {
    if let Some(telemetria) = telemetria.as_deref_mut() {
        telemetria.inicio_fisica = Some(Instant::now());
    }
}

/// Registra o tempo de parede do bloco medido.
pub fn finalizar_medicao_fisica(mut telemetria: Option<ResMut<TelemetriaDesempenho>>) {
    let Some(telemetria) = telemetria.as_deref_mut() else {
        return;
    };
    if let Some(inicio) = telemetria.inicio_fisica.take() {
        telemetria
            .fisica_ms
            .push(inicio.elapsed().as_secs_f64() * 1000.0);
        telemetria.passos_fixos += 1;
    }
}

/// Grava uma amostra por segundo de relógio real, inclusive em pausa ou câmera lenta.
pub fn registrar_amostra_desempenho(
    mut telemetria: Option<ResMut<TelemetriaDesempenho>>,
    tempo_real: Res<Time<Real>>,
    tempo_virtual: Res<Time<Virtual>>,
    bola: Res<SimulacaoBola>,
    entidades: &Entities,
    janelas: Query<&Window, With<PrimaryWindow>>,
) {
    let Some(t) = telemetria.as_deref_mut() else {
        return;
    };
    let quadro_s = tempo_real.delta_secs_f64();
    if !quadro_s.is_finite() || quadro_s <= 0.0 {
        return;
    }
    t.janela_real_s += quadro_s;
    t.sessao_real_s += quadro_s;
    t.quadros_ms.push(quadro_s * 1000.0);
    if t.janela_real_s < INTERVALO_AMOSTRA_S || t.quadros_ms.is_empty() {
        return;
    }

    let janela_s = t.janela_real_s;
    let quadros = t.quadros_ms.len();
    let quadro_medio = t.quadros_ms.iter().sum::<f64>() / quadros as f64;
    let quadro_max = t.quadros_ms.iter().copied().fold(0.0, f64::max);
    let fisica_total = t.fisica_ms.iter().sum::<f64>();
    let fisica_media = if t.passos_fixos == 0 {
        0.0
    } else {
        fisica_total / t.passos_fixos as f64
    };
    let fisica_max = t.fisica_ms.iter().copied().fold(0.0, f64::max);

    let (largura, altura, modo) = janelas
        .single()
        .map(|j| {
            (
                j.physical_width(),
                j.physical_height(),
                format!("{:?}", j.present_mode),
            )
        })
        .unwrap_or((0, 0, "unavailable".to_owned()));

    let adaptador = t.adaptador.0.lock().ok().and_then(|vaga| vaga.clone());
    if let Some(descricao) = adaptador
        && t.adaptador_gravado.as_ref() != Some(&descricao)
    {
        t.gravar(&format!(
            "{{\"type\":\"graphics_adapter\",\"description\":{}}}",
            json_texto(&descricao)
        ));
        t.adaptador_gravado = Some(descricao);
    }

    t.indice += 1;
    let contatos_janela = bola.contatos.saturating_sub(t.contatos_anteriores);
    t.contatos_anteriores = bola.contatos;
    let amostra = format!(
        "{{\"type\":\"sample\",\"index\":{},\"session_elapsed_real_s\":{},\"window_real_s\":{},\"fps\":{},\"frame_time_avg_ms\":{},\"frame_time_p95_ms\":{},\"frame_time_max_ms\":{},\"frame_count\":{quadros},\"fixed_updates\":{},\"physics_substeps\":{},\"physics_step_total_ms\":{},\"physics_step_avg_ms\":{},\"physics_step_max_ms\":{},\"physics_time_share_percent\":{},\"estimated_other_frame_ms\":{},\"entities_spawned\":{},\"window_width_px\":{largura},\"window_height_px\":{altura},\"present_mode\":{},\"paused\":{},\"time_scale\":{},\"contact_metric\":{},\"foot_ball_contacts_window\":{contatos_janela},\"foot_ball_contacts_total\":{},\"ball_speed_m_s\":{}}}",
        t.indice,
        json_numero(t.sessao_real_s, 4),
        json_numero(janela_s, 4),
        json_numero(quadros as f64 / janela_s, 3),
        json_numero(quadro_medio, 3),
        json_numero(percentil_95(&t.quadros_ms), 3),
        json_numero(quadro_max, 3),
        t.passos_fixos,
        t.passos_fixos * u64::from(t.subpassos_engine),
        json_numero(fisica_total, 3),
        json_numero(fisica_media, 6),
        json_numero(fisica_max, 6),
        json_numero(fisica_total / (janela_s * 1000.0) * 100.0, 3),
        json_numero((quadro_medio - fisica_total / quadros as f64).max(0.0), 3),
        entidades.count_spawned(),
        json_texto(&modo),
        tempo_virtual.is_paused(),
        json_numero(f64::from(tempo_virtual.relative_speed()), 4),
        json_texto(METRICA_CONTATO),
        bola.contatos,
        json_numero(bola.kin.vel.length(), 6),
    );
    t.gravar(&amostra);
    t.quadros_ms.clear();
    t.fisica_ms.clear();
    t.janela_real_s = 0.0;
    t.passos_fixos = 0;
}
