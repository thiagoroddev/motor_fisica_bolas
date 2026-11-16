//! Modo globo de sorteio (`cargo run --release -- --sorteio`), F6a do épico TASK-RF-023
//! (TASK-RF-029).
//!
//! O globo inspirado na Stresa da Ryo-Catteau: a calota de trás gira com 4 pás e o cubo com 3
//! hastes gira no sentido oposto, misturando 60 bolas no passo de cena (DIR-ADR-005-01) com as
//! fronteiras cinemáticas (DIR-ADR-006-01). O modelo 3D vem de `assets/sorteio/globo_stresa.glb`,
//! gerado pelo script do Blender a partir do mesmo JSON de geometria da física; a calota e o
//! agitador do modelo giram com os ângulos da física.
//!
//! Passo fixo de 240 Hz com 4 subpassos, como os outros modos. Teclas:
//! - `P` pausa, `C` câmera lenta (0,25×), `R` reinicia com outra semente;
//! - `1`/`2` diminuem e aumentam o rpm da calota, `3`/`4` o do agitador;
//! - botão direito arrastado ou `A`/`D` giram a câmera; a roda do mouse aproxima.
//!
//! Fica para a F6b: saída, comporta, canaleta, bandeja, carga pelos tubos, ciclo do sorteio e as
//! bolas numeradas. Por isso as bolas aqui são neutras, com um ponto escuro para mostrar o giro.

use std::time::Instant;

use bevy::{
    gltf::GltfAssetLabel,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    light::NotShadowCaster,
    prelude::*,
};

use crate::physics::globe::{carregar_config, Globe};

const FIXED_HZ: f64 = 240.0;
const PASSO_RPM: f64 = 5.0;

/// Estado do modo: o globo, o controle e o que a interpolação precisa.
#[derive(Resource)]
struct EstadoSorteio {
    globo: Globe,
    semente: u64,
    pausado: bool,
    escala_tempo: f64,
    rpm_calota: f64,
    rpm_agitador: f64,
    /// Pose de cada bola no começo do último passo fixo, para interpolar o desenho
    anterior: Vec<(Vec3, Quat)>,
    angulos_anteriores: (f64, f64),
    /// Tempo de CPU do último passo fixo (ms)
    cpu_ms: f32,
}

impl EstadoSorteio {
    fn novo(semente: u64) -> Self {
        let mut config = carregar_config();
        config.bolas.semente = semente;
        let (rpm_calota, rpm_agitador) = (config.calota.rpm, config.agitador.rpm);
        let globo = Globe::new(config);
        let anterior = globo.scene.balls.iter().map(|b| (vec3(b.kin.pos), quat(b.kin.rot))).collect();
        let angulos_anteriores = (globo.angulo_calota(), globo.angulo_agitador());
        Self {
            globo,
            semente,
            pausado: false,
            escala_tempo: 1.0,
            rpm_calota,
            rpm_agitador,
            anterior,
            angulos_anteriores,
            cpu_ms: 0.0,
        }
    }
}

fn vec3(v: crate::physics::math::DVec3) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

fn quat(q: crate::physics::math::DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

/// Bola desenhada: índice na cena.
#[derive(Component)]
struct BolaVisual(usize);

/// Peça do modelo que gira com um rotor da física.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum PecaGiratoria {
    Calota,
    Agitador,
}

#[derive(Component)]
struct HudSorteio;

/// Câmera que orbita o centro do globo.
#[derive(Component)]
struct OrbitaGlobo {
    yaw: f32,
    pitch: f32,
    distancia: f32,
    alvo: Vec3,
}

/// Captura de tela para conferência sem operador: salva a janela em `caminho` depois de
/// `segundos` de simulação e fecha o modo (`--captura <arquivo.png>`).
#[derive(Resource)]
struct Captura {
    caminho: String,
    segundos: f32,
    pedida: bool,
    espera_depois: f32,
}

fn capturar_e_sair(
    mut commands: Commands,
    time: Res<Time>,
    captura: Option<ResMut<Captura>>,
    mut saida: MessageWriter<AppExit>,
) {
    let Some(mut captura) = captura else {
        return;
    };
    if !captura.pedida && time.elapsed_secs() >= captura.segundos {
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(captura.caminho.clone()));
        captura.pedida = true;
    } else if captura.pedida {
        captura.espera_depois += time.delta_secs();
        if captura.espera_depois > 1.5 {
            saida.write(AppExit::Success);
        }
    }
}

/// Abre a janela do modo. Não retorna enquanto a janela estiver aberta.
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    let captura = args.iter().position(|a| a == "--captura").and_then(|i| args.get(i + 1)).map(|caminho| Captura {
        caminho: caminho.clone(),
        segundos: 6.0,
        pedida: false,
        espera_depois: 0.0,
    });
    let mut app = App::new();
    if let Some(captura) = captura {
        app.insert_resource(captura);
    }
    app
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Globo de sorteio · Stresa (F6a)".into(),
                resolution: (1480, 920).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .insert_resource(EstadoSorteio::novo(2026))
        .add_systems(Startup, montar_cena)
        .add_systems(FixedUpdate, passo_fixo)
        .add_systems(
            Update,
            (
                teclas,
                marcar_pecas_do_modelo,
                acrilico_sem_sombra,
                desenhar_bolas,
                girar_pecas.after(marcar_pecas_do_modelo),
                orbitar_camera,
                atualizar_hud,
                capturar_e_sair,
            ),
        )
        .run();
}

fn montar_cena(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    estado: Res<EstadoSorteio>,
) {
    let centro = vec3(estado.globo.config.centro());
    commands.spawn((
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("sorteio/globo_stresa.glb"))),
        Transform::default(),
    ));

    // Piso sob a base.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(6.0, 6.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.32, 0.36),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.02, 0.0),
    ));

    // Bolas neutras, com um ponto escuro para o giro aparecer.
    let raio = estado.globo.scene.balls.first().map_or(0.025, |b| b.profile.radius) as f32;
    let malha_bola = meshes.add(Sphere::new(raio).mesh().uv(32, 18));
    let malha_ponto = meshes.add(Sphere::new(raio * 0.28).mesh().uv(12, 8));
    let cor_bola = materials.add(StandardMaterial {
        base_color: Color::srgb(0.93, 0.90, 0.82),
        perceptual_roughness: 0.55,
        ..default()
    });
    let cor_ponto = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.22, 0.28),
        perceptual_roughness: 0.6,
        ..default()
    });
    for (k, (pos, rot)) in estado.anterior.iter().enumerate() {
        commands
            .spawn((
                Mesh3d(malha_bola.clone()),
                MeshMaterial3d(cor_bola.clone()),
                Transform::from_translation(*pos).with_rotation(*rot),
                BolaVisual(k),
            ))
            .with_children(|bola| {
                bola.spawn((
                    Mesh3d(malha_ponto.clone()),
                    MeshMaterial3d(cor_ponto.clone()),
                    Transform::from_xyz(0.0, 0.0, raio * 0.82),
                ));
            });
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-2.0, 4.0, 3.0).looking_at(centro, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 2_500.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.0, 2.0, -2.0).looking_at(centro, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        OrbitaGlobo {
            yaw: -0.55,
            pitch: 0.18,
            distancia: 2.1,
            alvo: centro - Vec3::Y * 0.08,
        },
        Transform::default(),
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            // A fonte padrão não tem acentos; a Noto Sans do projeto tem.
            font: asset_server.load("fonts/NotoSans-Regular.ttf").into(),
            font_size: 15.0.into(),
            ..default()
        },
        TextColor(Color::srgb(0.95, 0.96, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(12.0),
            ..default()
        },
        HudSorteio,
    ));
}

/// Passo fixo de 240 Hz em 4 subpassos, com a escala de tempo da câmera lenta.
fn passo_fixo(time: Res<Time<Fixed>>, mut estado: ResMut<EstadoSorteio>) {
    let estado = &mut *estado;
    estado.anterior.clear();
    for b in &estado.globo.scene.balls {
        estado.anterior.push((vec3(b.kin.pos), quat(b.kin.rot)));
    }
    estado.angulos_anteriores = (estado.globo.angulo_calota(), estado.globo.angulo_agitador());
    if estado.pausado {
        return;
    }
    let subpassos = estado.globo.config.simulacao.subpassos.max(1);
    let dt = time.delta_secs_f64() * estado.escala_tempo / subpassos as f64;
    let inicio = Instant::now();
    for _ in 0..subpassos {
        estado.globo.passo(dt);
    }
    estado.cpu_ms = inicio.elapsed().as_secs_f32() * 1e3;
}

fn teclas(keys: Res<ButtonInput<KeyCode>>, mut estado: ResMut<EstadoSorteio>) {
    if keys.just_pressed(KeyCode::KeyP) {
        estado.pausado = !estado.pausado;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        estado.escala_tempo = crate::toggle_slow_motion(estado.escala_tempo);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let (pausado, escala) = (estado.pausado, estado.escala_tempo);
        let (rpm_calota, rpm_agitador) = (estado.rpm_calota, estado.rpm_agitador);
        let semente = estado.semente + 1;
        *estado = EstadoSorteio::novo(semente);
        estado.pausado = pausado;
        estado.escala_tempo = escala;
        estado.rpm_calota = rpm_calota;
        estado.rpm_agitador = rpm_agitador;
        estado.globo.definir_rpm(rpm_calota, rpm_agitador);
    }
    let mut mudou = false;
    for (tecla, calota, agitador) in [
        (KeyCode::Digit1, -PASSO_RPM, 0.0),
        (KeyCode::Digit2, PASSO_RPM, 0.0),
        (KeyCode::Digit3, 0.0, -PASSO_RPM),
        (KeyCode::Digit4, 0.0, PASSO_RPM),
    ] {
        if keys.just_pressed(tecla) {
            estado.rpm_calota = (estado.rpm_calota + calota).clamp(0.0, 120.0);
            estado.rpm_agitador = (estado.rpm_agitador + agitador).clamp(0.0, 120.0);
            mudou = true;
        }
    }
    if mudou {
        let (c, a) = (estado.rpm_calota, estado.rpm_agitador);
        estado.globo.definir_rpm(c, a);
    }
}

/// Marca, uma vez, os nós do modelo que giram com os rotores (pelos nomes do glTF).
fn marcar_pecas_do_modelo(mut commands: Commands, nos: Query<(Entity, &Name), Without<PecaGiratoria>>) {
    for (entidade, nome) in &nos {
        let peca = match nome.as_str() {
            "calota" => PecaGiratoria::Calota,
            "agitador" => PecaGiratoria::Agitador,
            _ => continue,
        };
        commands.entity(entidade).insert(peca);
    }
}

/// O acrílico transparente não projeta sombra: sem isso, a casca escurece as bolas dentro dela.
fn acrilico_sem_sombra(
    mut commands: Commands,
    materiais: Res<Assets<StandardMaterial>>,
    malhas: Query<(Entity, &MeshMaterial3d<StandardMaterial>), Without<NotShadowCaster>>,
) {
    for (entidade, material) in &malhas {
        if materiais.get(&material.0).is_some_and(|m| matches!(m.alpha_mode, AlphaMode::Blend)) {
            commands.entity(entidade).insert(NotShadowCaster);
        }
    }
}

/// Ângulo interpolado pelo caminho mais curto entre o começo e o fim do passo fixo.
fn interpolar_angulo(anterior: f64, atual: f64, alfa: f64) -> f32 {
    let tau = std::f64::consts::TAU;
    let delta = (atual - anterior + std::f64::consts::PI).rem_euclid(tau) - std::f64::consts::PI;
    (anterior + delta * alfa) as f32
}

fn girar_pecas(time: Res<Time<Fixed>>, estado: Res<EstadoSorteio>, mut pecas: Query<(&PecaGiratoria, &mut Transform)>) {
    let alfa = time.overstep_fraction_f64();
    let calota = interpolar_angulo(estado.angulos_anteriores.0, estado.globo.angulo_calota(), alfa);
    let agitador = interpolar_angulo(estado.angulos_anteriores.1, estado.globo.angulo_agitador(), alfa);
    for (peca, mut transform) in &mut pecas {
        let angulo = match peca {
            PecaGiratoria::Calota => calota,
            PecaGiratoria::Agitador => agitador,
        };
        transform.rotation = Quat::from_rotation_z(angulo);
    }
}

fn desenhar_bolas(time: Res<Time<Fixed>>, estado: Res<EstadoSorteio>, mut bolas: Query<(&BolaVisual, &mut Transform)>) {
    let alfa = time.overstep_fraction_f64() as f32;
    for (bola, mut transform) in &mut bolas {
        let (Some(b), Some((pos0, rot0))) = (estado.globo.scene.balls.get(bola.0), estado.anterior.get(bola.0)) else {
            continue;
        };
        transform.translation = pos0.lerp(vec3(b.kin.pos), alfa);
        transform.rotation = rot0.slerp(quat(b.kin.rot), alfa);
    }
}

fn orbitar_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    movimento: Res<AccumulatedMouseMotion>,
    roda: Res<AccumulatedMouseScroll>,
    mut cameras: Query<(&mut OrbitaGlobo, &mut Transform)>,
) {
    let Ok((mut orbita, mut transform)) = cameras.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    if mouse.pressed(MouseButton::Right) {
        orbita.yaw -= movimento.delta.x * 0.005;
        orbita.pitch = (orbita.pitch + movimento.delta.y * 0.004).clamp(-0.6, 1.3);
    }
    if keys.pressed(KeyCode::KeyA) {
        orbita.yaw -= 1.2 * dt;
    }
    if keys.pressed(KeyCode::KeyD) {
        orbita.yaw += 1.2 * dt;
    }
    if roda.delta.y != 0.0 {
        orbita.distancia = (orbita.distancia * (1.0 - 0.1 * roda.delta.y)).clamp(0.6, 6.0);
    }
    let direcao = Vec3::new(
        orbita.yaw.sin() * orbita.pitch.cos(),
        orbita.pitch.sin(),
        orbita.yaw.cos() * orbita.pitch.cos(),
    );
    *transform = Transform::from_translation(orbita.alvo + direcao * orbita.distancia).looking_at(orbita.alvo, Vec3::Y);
}

fn atualizar_hud(estado: Res<EstadoSorteio>, mut hud: Query<&mut Text, With<HudSorteio>>) {
    let Ok(mut texto) = hud.single_mut() else {
        return;
    };
    let t = estado.globo.telemetria();
    let passo_ms = 1e3 / FIXED_HZ;
    let velocidade = if estado.pausado {
        "pausado".to_string()
    } else if estado.escala_tempo < 1.0 - 1e-9 {
        format!("câmera lenta {:.2}×", estado.escala_tempo)
    } else {
        "tempo real".to_string()
    };
    **texto = format!(
        "Globo de sorteio · Stresa (F6a) — {velocidade}\n\
         Calota com 4 pás: {:.1} rpm   ·   Hastes: {:.1} rpm (sentido oposto)   [1/2] [3/4]\n\
         Bolas: {}   ·   acima do centro: {:.0}%   ·   fora da câmara: {}   ·   pares em contato: {}\n\
         Energia cinética: {:.3} J   ·   física: {:.2} ms por passo de {:.2} ms   ·   semente {}\n\
         [P] pausa   [C] câmera lenta   [R] reinicia   [A/D] ou botão direito: câmera   roda: zoom",
        estado.rpm_calota,
        estado.rpm_agitador,
        estado.globo.scene.balls.len(),
        100.0 * t.fracao_acima_do_centro,
        t.bolas_fora_da_camara,
        t.pares_em_contato,
        t.energia_cinetica_j,
        estado.cpu_ms,
        passo_ms,
        estado.semente,
    );
}
