//! Modo globo de sorteio (`cargo run --release -- --sorteio`), épico TASK-RF-023.
//!
//! A roda de quatro pás e o cubo com três hastes giram em sentidos opostos na cena física.
//! O modelo 3D vem de `assets/sorteio/globo_stresa.glb`, gerado a partir do mesmo JSON da física.
//!
//! Passo fixo de 240 Hz com 4 subpassos, como os outros modos. Teclas:
//! - `Espaço` inicia o sorteio; `P` pausa, `C` câmera lenta (0,25×), `R` reinicia;
//! - `1`/`2` diminuem e aumentam o rpm nominal da roda, `3`/`4` o do agitador;
//! - botão direito arrastado ou `A`/`D` giram a câmera; a roda do mouse aproxima.
//!
//! As bolas começam nos tubos e o ciclo de sorteio é iniciado pelo operador.

use std::time::Instant;

use bevy::{
    asset::RenderAssetUsages,
    gltf::GltfAssetLabel,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::physics::globe::{carregar_config, Globe};

const FIXED_HZ: f64 = 240.0;
const PASSO_RPM: f64 = 5.0;

/// Globos lado a lado, como na fileira das loterias da Caixa: modelo e deslocamento em x.
/// As mesas têm 0,80 m e encostam umas nas outras. Todos desenham a mesma simulação.
/// 1. Ativo: onde as modificações são aplicadas.
/// 2. Backup: referência congelada.
/// 3. Catraca rotativa: o ativo com a catraca de 3D/catraca-globo
///    (gerado por ferramentas/blender/globo_stresa_catraca.py).
const GLOBOS: [(&str, f32); 3] = [
    ("sorteio/globo_stresa.glb", -0.40),
    ("sorteio/globo_stresa_backup.glb", 0.40),
    ("sorteio/globo_stresa_catraca.glb", 1.20),
];

/// Giro da catraca rotativa do repouso até a captura, em torno de x
/// (giro_captura_rad de 3D/catraca-globo/saida/catraca_medidas.json).
const GIRO_CATRACA_ROTATIVA: f32 = -1.0821;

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
        let (rpm_calota, rpm_agitador) = (config.roda_de_pas.rpm, config.agitador.rpm);
        let globo = Globe::novo_sorteio(config, false);
        let anterior = globo.scene.balls.iter().map(|b| (vec3(b.kin.pos), quat(b.kin.rot))).collect();
        let angulos_anteriores = (globo.angulo_roda(), globo.angulo_agitador());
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

/// Doze marcações com o número da bola em uma textura UV, sem arquivos externos.
fn textura_bola(numero: usize, cor: [f32; 3]) -> Image {
    const LARGURA: u32 = 256;
    const ALTURA: u32 = 192;
    const DIGITOS: [[u8; 5]; 10] = [
        [7, 5, 5, 5, 7], [2, 6, 2, 2, 7], [7, 1, 7, 4, 7], [7, 1, 7, 1, 7],
        [5, 5, 7, 1, 1], [7, 4, 7, 1, 7], [7, 4, 7, 5, 7], [7, 1, 1, 1, 1],
        [7, 5, 7, 5, 7], [7, 5, 7, 1, 7],
    ];
    let cor = cor.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8);
    let mut dados = Vec::with_capacity((LARGURA * ALTURA * 4) as usize);
    for y in 0..ALTURA {
        for x in 0..LARGURA {
            let dx = (x % 64) as i32 - 32;
            let dy = (y % 64) as i32 - 32;
            let mut pixel = [cor[0], cor[1], cor[2], 255];
            if dx * dx + dy * dy <= 15 * 15 {
                pixel = [245, 245, 239, 255];
                let px = dx + 7;
                let py = dy + 5;
                if (0..14).contains(&px) && (0..10).contains(&py) {
                    let indice = if px < 6 { numero / 10 } else { numero % 10 };
                    let coluna = if px < 6 { px / 2 } else { (px - 8) / 2 };
                    if px != 6 && px != 7 && (0..3).contains(&coluna)
                        && DIGITOS[indice][(py / 2) as usize] & (1 << (2 - coluna)) != 0
                    {
                        pixel = [18, 18, 18, 255];
                    }
                }
            }
            dados.extend_from_slice(&pixel);
        }
    }
    Image::new(
        Extent3d { width: LARGURA, height: ALTURA, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dados,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Bola desenhada: índice na cena e deslocamento horizontal para suportar múltiplos globos.
#[derive(Component)]
struct BolaVisual {
    indice: usize,
    offset_x: f32,
}

/// Peça do modelo que gira com um rotor da física.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum PecaGiratoria {
    Calota,
    Agitador,
}

/// Posições iniciais dos nós móveis, necessárias para aplicar deslocamentos relativos.
#[derive(Component)]
struct PecaMovel {
    origem: Vec3,
    tipo: TipoPecaMovel,
}

#[derive(Clone, Copy)]
enum TipoPecaMovel {
    Gaveta,
    Travas,
    Comporta,
    Catraca,
    CatracaRotativa,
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

/// Globo em que a câmera começa (`--foco <n> [distância]`): 0 é a visão geral, 1 em diante segue
/// `GLOBOS`. Junto com `--captura`, fotografa qualquer globo sem operador.
#[derive(Resource)]
struct FocoInicial {
    globo: usize,
    distancia: Option<f32>,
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
    let captura = args.iter().position(|a| a == "--captura").and_then(|i| {
        let caminho = args.get(i + 1)?.clone();
        let segundos = args.get(i + 2).and_then(|s| s.parse::<f32>().ok()).unwrap_or(2.5);
        Some(Captura {
            caminho,
            segundos,
            pedida: false,
            espera_depois: 0.0,
        })
    });
    let foco = args.iter().position(|a| a == "--foco").and_then(|i| {
        let globo = args.get(i + 1)?.parse::<usize>().ok()?;
        let distancia = args.get(i + 2).and_then(|s| s.parse::<f32>().ok());
        Some(FocoInicial { globo, distancia })
    });
    let mut app = App::new();
    if let Some(captura) = captura {
        app.insert_resource(captura);
    }
    if let Some(foco) = foco {
        app.insert_resource(foco);
    }
    app
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Globo de sorteio · Stresa".into(),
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
                mover_pecas.after(marcar_pecas_moveis),
                marcar_pecas_moveis,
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
    mut imagens: ResMut<Assets<Image>>,
    estado: Res<EstadoSorteio>,
    foco: Option<Res<FocoInicial>>,
) {
    let centro = vec3(estado.globo.config.centro());

    for (modelo, x) in GLOBOS {
        commands.spawn((
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(modelo))),
            Transform::from_xyz(x, 0.0, 0.0),
        ));
    }

    // Piso ampliado sob as máquinas.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 8.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.32, 0.36),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.02, 0.0),
    ));

    // Cores por final e doze marcações para acompanhar número e rotação em todas as máquinas.
    let raio = estado.globo.scene.balls.first().map_or(0.025, |b| b.profile.radius) as f32;
    let malha_bola = meshes.add(Sphere::new(raio).mesh().uv(32, 18));
    for (k, (pos, rot)) in estado.anterior.iter().enumerate() {
        let final_numero = ((k + 1) % 10).to_string();
        let cor = estado.globo.config.bolas.cores_por_final.get(&final_numero).copied().unwrap_or([0.93, 0.90, 0.82]);
        let cor_bola = materials.add(StandardMaterial {
            base_color_texture: Some(imagens.add(textura_bola(k + 1, cor))),
            perceptual_roughness: 0.55,
            ..default()
        });
        for (_, x) in GLOBOS {
            commands.spawn((
                Mesh3d(malha_bola.clone()),
                MeshMaterial3d(cor_bola.clone()),
                Transform::from_translation(*pos + Vec3::new(x, 0.0, 0.0)).with_rotation(*rot),
                BolaVisual { indice: k, offset_x: x },
            ));
        }
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-3.0, 5.0, 4.0).looking_at(Vec3::new(0.0, centro.y, centro.z), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 4_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.0, 4.0, -2.0).looking_at(Vec3::new(0.0, centro.y, centro.z), Vec3::Y),
    ));
    let (alvo, distancia) = match foco.as_deref() {
        Some(FocoInicial { globo: 0, distancia }) => (Vec3::new(0.40, 0.90, 0.0), distancia.unwrap_or(3.6)),
        Some(FocoInicial { globo, distancia }) if *globo <= GLOBOS.len() => {
            (Vec3::new(GLOBOS[globo - 1].1, 0.90, 0.05), distancia.unwrap_or(2.1))
        }
        _ => (Vec3::new(-0.40, 0.90, 0.05), 2.1),
    };
    commands.spawn((
        Camera3d::default(),
        OrbitaGlobo {
            yaw: -0.15,
            pitch: 0.08,
            distancia,
            alvo,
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
    estado.angulos_anteriores = (estado.globo.angulo_roda(), estado.globo.angulo_agitador());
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
    if keys.just_pressed(KeyCode::Space) && let Some(ciclo) = estado.globo.ciclo.as_mut() {
        ciclo.iniciar();
    }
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
            "roda_de_pas" => PecaGiratoria::Calota,
            "agitador" => PecaGiratoria::Agitador,
            _ => continue,
        };
        commands.entity(entidade).insert(peca);
    }
}

fn marcar_pecas_moveis(mut commands: Commands, nos: Query<(Entity, &Name, &Transform), Without<PecaMovel>>) {
    for (entidade, nome, transform) in &nos {
        let tipo = match nome.as_str() {
            "gaveta" => TipoPecaMovel::Gaveta,
            "travas" => TipoPecaMovel::Travas,
            "comporta" => TipoPecaMovel::Comporta,
            "catraca" => TipoPecaMovel::Catraca,
            "catraca_rotativa" => TipoPecaMovel::CatracaRotativa,
            _ => continue,
        };
        commands.entity(entidade).insert(PecaMovel { origem: transform.translation, tipo });
    }
}

fn mover_pecas(estado: Res<EstadoSorteio>, mut pecas: Query<(&PecaMovel, &mut Transform)>) {
    for (peca, mut transform) in &mut pecas {
        match peca.tipo {
            TipoPecaMovel::Gaveta => {
                let deslocamento = -(estado.globo.abertura_da_gaveta() * estado.globo.config.captura.gaveta.curso_m) as f32;
                transform.translation = peca.origem + Vec3::Z * deslocamento;
            }
            TipoPecaMovel::Travas => {
                let deslocamento = if estado.globo.travas_abertas() { -0.08 } else { 0.0 };
                transform.translation = peca.origem + Vec3::Z * deslocamento;
            }
            TipoPecaMovel::Comporta => {
                let deslocamento = if estado.globo.comporta_aberta() { -0.08 } else { 0.0 };
                transform.translation = peca.origem + Vec3::Z * deslocamento;
            }
            TipoPecaMovel::Catraca => {
                let t = estado.globo.abertura_da_gaveta() as f32;
                transform.rotation = Quat::from_rotation_x(t * -0.65);
            }
            TipoPecaMovel::CatracaRotativa => {
                let t = estado.globo.abertura_da_gaveta() as f32;
                transform.rotation = Quat::from_rotation_x(t * GIRO_CATRACA_ROTATIVA);
            }
        }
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
    let calota = interpolar_angulo(estado.angulos_anteriores.0, estado.globo.angulo_roda(), alfa);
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
        let (Some(b), Some((pos0, rot0))) = (estado.globo.scene.balls.get(bola.indice), estado.anterior.get(bola.indice)) else {
            continue;
        };
        transform.translation = pos0.lerp(vec3(b.kin.pos), alfa) + Vec3::new(bola.offset_x, 0.0, 0.0);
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

    // Presets de foco de câmera:
    // [F1]: Foco no Globo Ativo (novo com poltrona, x = -0.40)
    // [F2]: Foco no Globo Backup (original congelado, x = 0.40)
    // [F4]: Foco no Globo da catraca rotativa (x = 1.20)
    // [F3]: Visão geral ampla (centro da fileira de mesas, x = 0.40)
    // [F]:  Foco macro direto na catraca/poltrona do globo ativo
    if keys.just_pressed(KeyCode::F1) {
        orbita.alvo = Vec3::new(-0.40, 0.90, 0.05);
        orbita.distancia = 2.1;
    }
    if keys.just_pressed(KeyCode::F2) {
        orbita.alvo = Vec3::new(0.40, 0.90, 0.05);
        orbita.distancia = 2.1;
    }
    if keys.just_pressed(KeyCode::F4) {
        orbita.alvo = Vec3::new(1.20, 0.90, 0.05);
        orbita.distancia = 2.1;
    }
    if keys.just_pressed(KeyCode::F3) {
        orbita.alvo = Vec3::new(0.40, 0.90, 0.0);
        orbita.distancia = 3.6;
    }
    if keys.just_pressed(KeyCode::KeyF) {
        orbita.alvo = Vec3::new(-0.40, 0.85, 0.05);
        orbita.distancia = 0.85;
    }

    // Órbita com botão direito do mouse ou teclas A/D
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

    // Pan / deslocamento suave do centro de visão:
    // Botão do meio do mouse (arrastar para deslocar)
    if mouse.pressed(MouseButton::Middle) {
        let fator_pan = 0.0015 * orbita.distancia;
        orbita.alvo.x -= movimento.delta.x * fator_pan;
        orbita.alvo.y += movimento.delta.y * fator_pan;
    }
    // Setas do teclado
    let vel_pan = 0.8 * dt * (orbita.distancia / 2.0).max(0.4);
    if keys.pressed(KeyCode::ArrowLeft) {
        orbita.alvo.x -= vel_pan;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        orbita.alvo.x += vel_pan;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        orbita.alvo.y += vel_pan;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        orbita.alvo.y -= vel_pan;
    }

    if roda.delta.y != 0.0 {
        orbita.distancia = (orbita.distancia * (1.0 - 0.1 * roda.delta.y)).clamp(0.4, 6.0);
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
        "Globo de sorteio · Stresa — {velocidade}\n\
         {} · sorteadas: {:?}\n\
         Roda de pás: {:.1} rpm nominal   ·   Hastes: {:.1} rpm nominal   [1/2] [3/4]\n\
         Bolas: {}   ·   acima do centro: {:.0}%   ·   fora da câmara: {}   ·   pares em contato: {}\n\
         Energia cinética: {:.3} J   ·   física: {:.2} ms por passo de {:.2} ms   ·   semente {}\n\
         [ESPAÇO] iniciar   [P] pausa   [C] câmera lenta   [R] reinicia\n\
         [F1] Ativo   [F2] Backup   [F4] Catraca Rotativa   [F3] Visão Geral   [F] Foco Catraca   [Setas/Botão Meio] Pan   [A/D/Dir] Órbita   Roda: Zoom",
        estado.globo.estado().map_or("sem ciclo", |e| e.rotulo()),
        estado.globo.numeros_sorteados(),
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
