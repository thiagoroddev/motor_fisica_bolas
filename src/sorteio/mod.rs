//! Modo globo de sorteio (`cargo run --release -- --sorteio`), épico TASK-RF-023.
//!
//! A roda de quatro pás e o cubo com três hastes giram em sentidos opostos na cena física.
//! O modelo 3D vem de `assets/sorteio/globo_stresa_th.glb`, preparado a partir do modelo
//! `assets/sorteio/globo3-catraca-completo-editato-th-2.7.blend` via
//! `ferramentas/blender/preparar_globo_th.py`.
//!
//! Passo fixo de 240 Hz com 4 subpassos, como os outros modos. Teclas:
//! - `Espaço` inicia o sorteio; `P` pausa, `C` câmera lenta (0,25×), `R` reinicia;
//! - `1`/`2` diminuem e aumentam o rpm nominal da roda, `3`/`4` o do agitador;
//! - `F9` liga/desliga o painel de FPS e desempenho; `X` ou `F10` oculta/exibe toda a HUD;
//! - botão direito arrastado ou `A`/`D` giram a câmera; a roda do mouse aproxima.
//!
//! As bolas começam nos tubos e o ciclo de sorteio é iniciado pelo operador.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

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
/// Intervalo entre atualizações do painel de desempenho (s): evita tremulação a 60 Hz.
const JANELA_PERF_S: f64 = 0.5;
/// Quantidade de janelas de `JANELA_PERF_S` mantidas para os mínimos/picos dos últimos 5 s.
const JANELAS_HISTORICO_5S: usize = 10;
/// Quantidade de frames recentes usados no cálculo de `1% low`.
const FRAMES_PARA_1PCT_LOW: usize = 180;

/// Telemetria estável baseada em `Time<Real>` (sem distorção de `max_delta`), atualizada a cada
/// `0,5 s` com médias da janela, `1% low` e piores valores dos últimos 5 segundos.
#[derive(Default)]
struct MetricasPerf {
    /// Descarta os 2 primeiros frames (criação da janela/shaders) para não contaminar o mín 5s.
    frames_vistos: u64,
    // Acumuladores da janela corrente de 0,5 s:
    janela_s: f64,
    janela_frames: u32,
    janela_pior_frame_ms: f32,
    janela_cpu_soma_ms: f32,
    janela_cpu_n: u32,
    janela_cpu_pico_ms: f32,
    passos_fixos_acumulados: u32,
    janela_passos_soma: u32,
    janela_passos_pico: u32,
    // Históricos deslizantes:
    frames_recentes_ms: VecDeque<f32>,
    historico_5s: VecDeque<(f32, f32, f32, u32)>,
    // Snapshot estável exibido na HUD (só muda a cada 0,5 s):
    pub fps: f32,
    pub fps_1pct_low: f32,
    pub fps_min_5s: f32,
    pub frame_ms: f32,
    pub frame_pior_5s_ms: f32,
    pub cpu_media_ms: f32,
    pub cpu_pico_5s_ms: f32,
    pub passos_media: f32,
    pub passos_pico_5s: u32,
    pub texto_sujo: bool,
}

impl MetricasPerf {
    fn registrar_passo_fixo(&mut self, cpu_ms: f32) {
        self.janela_cpu_soma_ms += cpu_ms;
        self.janela_cpu_n = self.janela_cpu_n.saturating_add(1);
        self.janela_cpu_pico_ms = self.janela_cpu_pico_ms.max(cpu_ms);
        self.passos_fixos_acumulados = self.passos_fixos_acumulados.saturating_add(1);
    }

    fn registrar_frame(&mut self, dt_real_s: f64) {
        let passos = self.passos_fixos_acumulados;
        self.passos_fixos_acumulados = 0;
        self.frames_vistos = self.frames_vistos.saturating_add(1);
        if self.frames_vistos <= 2 || dt_real_s <= 0.0 {
            self.janela_cpu_soma_ms = 0.0;
            self.janela_cpu_n = 0;
            self.janela_cpu_pico_ms = 0.0;
            return;
        }
        let frame_ms = (dt_real_s * 1e3) as f32;
        self.janela_s += dt_real_s;
        self.janela_frames = self.janela_frames.saturating_add(1);
        self.janela_pior_frame_ms = self.janela_pior_frame_ms.max(frame_ms);
        self.janela_passos_soma = self.janela_passos_soma.saturating_add(passos);
        self.janela_passos_pico = self.janela_passos_pico.max(passos);

        if self.frames_recentes_ms.len() >= FRAMES_PARA_1PCT_LOW {
            self.frames_recentes_ms.pop_front();
        }
        self.frames_recentes_ms.push_back(frame_ms);

        if self.janela_s >= JANELA_PERF_S {
            let fps_janela = (self.janela_frames as f64 / self.janela_s) as f32;
            let frame_ms_janela = (1e3 * self.janela_s / self.janela_frames as f64) as f32;
            let cpu_media = if self.janela_cpu_n > 0 {
                self.janela_cpu_soma_ms / self.janela_cpu_n as f32
            } else {
                0.0
            };
            let passos_media = self.janela_passos_soma as f32 / self.janela_frames as f32;

            if self.historico_5s.len() >= JANELAS_HISTORICO_5S {
                self.historico_5s.pop_front();
            }
            self.historico_5s.push_back((
                fps_janela,
                self.janela_pior_frame_ms,
                self.janela_cpu_pico_ms,
                self.janela_passos_pico,
            ));

            self.fps = fps_janela;
            self.frame_ms = frame_ms_janela;
            self.cpu_media_ms = cpu_media;
            self.passos_media = passos_media;
            self.fps_min_5s = self.historico_5s.iter().map(|h| h.0).fold(f32::INFINITY, f32::min);
            self.frame_pior_5s_ms = self.historico_5s.iter().map(|h| h.1).fold(0.0_f32, f32::max);
            self.cpu_pico_5s_ms = self.historico_5s.iter().map(|h| h.2).fold(0.0_f32, f32::max);
            self.passos_pico_5s = self.historico_5s.iter().map(|h| h.3).max().unwrap_or(0);

            let mut ordenados: Vec<f32> = self.frames_recentes_ms.iter().copied().collect();
            ordenados.sort_by(f32::total_cmp);
            let idx_p99 = (ordenados.len() * 99 / 100).min(ordenados.len().saturating_sub(1));
            let ms_p99 = ordenados.get(idx_p99).copied().unwrap_or(frame_ms_janela).max(0.01);
            self.fps_1pct_low = 1000.0 / ms_p99;

            self.janela_s = 0.0;
            self.janela_frames = 0;
            self.janela_pior_frame_ms = 0.0;
            self.janela_cpu_soma_ms = 0.0;
            self.janela_cpu_n = 0;
            self.janela_cpu_pico_ms = 0.0;
            self.janela_passos_soma = 0;
            self.janela_passos_pico = 0;
            self.texto_sujo = true;
        }
    }
}

/// Modelo 3D único do globo, preparado por `ferramentas/blender/preparar_globo_th.py`.
const MODELO_GLOBO: &str = "sorteio/globo_stresa_th.glb";

/// Estado do modo: o globo, o controle e o que a interpolação precisa.
#[derive(Resource)]
struct EstadoSorteio {
    globo: Globe,
    semente: u64,
    pausado: bool,
    escala_tempo: f64,
    rpm_calota: f64,
    rpm_agitador: f64,
    /// Exibe toda a HUD (`[X]` ou `[F10]`).
    mostrar_hud: bool,
    /// Exibe o painel de FPS e desempenho (`[F9]`).
    mostrar_perf: bool,
    /// Pose de cada bola no começo do último passo fixo, para interpolar o desenho
    anterior: Vec<(Vec3, Quat)>,
    angulos_anteriores: (f64, f64),
    /// Telemetria estável em janela de 0,5 s + histórico dos últimos 5 s.
    perf: MetricasPerf,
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
            mostrar_hud: true,
            mostrar_perf: true,
            anterior,
            angulos_anteriores,
            perf: MetricasPerf { texto_sujo: true, ..Default::default() },
        }
    }
}

fn vec3(v: crate::physics::math::DVec3) -> Vec3 {
    Vec3::new(v.x as f32, v.y as f32, v.z as f32)
}

fn quat(q: crate::physics::math::DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

/// Distância de `(x, y)` ao segmento `[(ax, ay), (bx, by)]`.
fn dist_seg(x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let (vx, vy) = (bx - ax, by - ay);
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 1e-9 { ((x - ax) * vx + (y - ay) * vy) / len2 } else { 0.0 };
    let t = t.clamp(0.0, 1.0);
    (x - (ax + t * vx)).hypot(y - (ay + t * vy))
}

/// Distância de `(x, y)` a um arco circular centrado em `(cx, cy)` de raio `r`, entre `ang_ini` e
/// `ang_fim` (em graus, 0° = +X, 90° = +Y para baixo).
fn dist_arco(x: f32, y: f32, cx: f32, cy: f32, r: f32, ang_ini: f32, ang_fim: f32) -> f32 {
    let mut ang = (y - cy).atan2(x - cx).to_degrees();
    let span = ang_fim - ang_ini;
    let mut rel = (ang - ang_ini).rem_euclid(360.0);
    if rel > 180.0 && span < 180.0 {
        rel -= 360.0;
    }
    if rel >= 0.0 && rel <= span {
        return ((x - cx).hypot(y - cy) - r).abs();
    }
    ang = ang_ini.to_radians();
    let d1 = (x - (cx + r * ang.cos())).hypot(y - (cy + r * ang.sin()));
    ang = ang_fim.to_radians();
    let d2 = (x - (cx + r * ang.cos())).hypot(y - (cy + r * ang.sin()));
    d1.min(d2)
}

/// SDF de um dígito `0..=9` em coordenadas normalizadas `u ∈ [-1, 1]`, `v ∈ [-1, 1]` (`v = -1` topo).
fn dist_digito(d: usize, u: f32, v: f32) -> f32 {
    match d {
        0 => {
            // Estádio vertical (retas laterais + arcos superior e inferior)
            let d_l = dist_seg(u, v, -0.78, -0.35, -0.78, 0.35);
            let d_r = dist_seg(u, v, 0.78, -0.35, 0.78, 0.35);
            let d_t = dist_arco(u, v, 0.0, -0.35, 0.78, 180.0, 360.0);
            let d_b = dist_arco(u, v, 0.0, 0.35, 0.78, 0.0, 180.0);
            d_l.min(d_r).min(d_t).min(d_b)
        }
        1 => {
            let d_h = dist_seg(u, v, 0.12, -1.0, 0.12, 1.0);
            let d_b = dist_seg(u, v, -0.58, -0.52, 0.12, -1.0);
            let d_base = dist_seg(u, v, -0.52, 1.0, 0.72, 1.0);
            d_h.min(d_b).min(d_base)
        }
        2 => {
            let d_t = dist_arco(u, v, 0.0, -0.38, 0.75, 195.0, 385.0);
            let d_diag = dist_seg(u, v, 0.68, -0.06, -0.78, 1.0);
            let d_base = dist_seg(u, v, -0.78, 1.0, 0.82, 1.0);
            d_t.min(d_diag).min(d_base)
        }
        3 => {
            let d_t = dist_arco(u, v, -0.04, -0.50, 0.60, 210.0, 450.0);
            let d_b = dist_arco(u, v, -0.02, 0.48, 0.65, 270.0, 520.0);
            let d_m = dist_seg(u, v, -0.25, -0.05, 0.15, -0.05);
            d_t.min(d_b).min(d_m)
        }
        4 => {
            let d_v = dist_seg(u, v, 0.42, -1.0, 0.42, 1.0);
            let d_d = dist_seg(u, v, 0.42, -1.0, -0.82, 0.34);
            let d_h = dist_seg(u, v, -0.82, 0.34, 0.85, 0.34);
            d_v.min(d_d).min(d_h)
        }
        5 => {
            let d_top = dist_seg(u, v, -0.68, -1.0, 0.72, -1.0);
            let d_esq = dist_seg(u, v, -0.68, -1.0, -0.76, -0.10);
            let d_b = dist_arco(u, v, -0.02, 0.42, 0.72, 235.0, 515.0);
            let d_m = dist_seg(u, v, -0.76, -0.10, -0.36, -0.24);
            d_top.min(d_esq).min(d_b).min(d_m)
        }
        6 => {
            let d_circ = ((u - 0.0).hypot(v - 0.38) - 0.72).abs();
            let d_topo = dist_arco(u, v, 0.18, -0.18, 0.90, 175.0, 305.0);
            let d_h = dist_seg(u, v, -0.72, -0.18, -0.72, 0.38);
            d_circ.min(d_topo).min(d_h)
        }
        7 => {
            let d_top = dist_seg(u, v, -0.80, -1.0, 0.80, -1.0);
            let d_diag = dist_seg(u, v, 0.80, -1.0, -0.22, 1.0);
            d_top.min(d_diag)
        }
        8 => {
            let d_t = (u.hypot(v + 0.50) - 0.56).abs();
            let d_b = (u.hypot(v - 0.45) - 0.66).abs();
            d_t.min(d_b)
        }
        9 => dist_digito(6, -u, -v),
        _ => 10.0,
    }
}

/// Doze marcações grandes com o número da bola sublinhado (estilo Mega-Sena da Caixa) em textura UV.
fn textura_bola(numero: usize, cor: [f32; 3]) -> Image {
    const LARGURA: u32 = 512;
    const ALTURA: u32 = 384;
    const CELULA: i32 = 128;
    const MEIA: f32 = 64.0;
    const RAIO_DISCO: f32 = 44.0;
    let d_dez = numero / 10;
    let d_uni = numero % 10;
    let cor_rgb = cor.map(|c| c.clamp(0.0, 1.0));
    let branco = [246.0 / 255.0, 246.0 / 255.0, 240.0 / 255.0];
    let tinta = [18.0 / 255.0, 18.0 / 255.0, 18.0 / 255.0];

    let mut dados = Vec::with_capacity((LARGURA * ALTURA * 4) as usize);
    for y in 0..ALTURA {
        let dy = (y as i32 % CELULA) as f32 - MEIA;
        for x in 0..LARGURA {
            // Compensa a razão 1,5:1 da projeção UV equiretangular no equador para disco e fonte redondos.
            let dx = ((x as i32 % CELULA) as f32 - MEIA) * 1.32;
            let r = dx.hypot(dy);
            let alfa_disco = ((RAIO_DISCO - r) / 1.5 + 0.5).clamp(0.0, 1.0);
            let mut rgb = [
                cor_rgb[0] + (branco[0] - cor_rgb[0]) * alfa_disco,
                cor_rgb[1] + (branco[1] - cor_rgb[1]) * alfa_disco,
                cor_rgb[2] + (branco[2] - cor_rgb[2]) * alfa_disco,
            ];
            if alfa_disco > 0.01 {
                // Dois dígitos grandes deslocados levemente para cima para acomodar o traço sublinhado.
                let escala_x = 12.5;
                let escala_y = 16.5;
                let vy = (dy + 5.5) / escala_y;
                let d1 = dist_digito(d_dez, (dx + 14.5) / escala_x, vy) * escala_x;
                let d2 = dist_digito(d_uni, (dx - 14.5) / escala_x, vy) * escala_x;
                let d_traco = dist_seg(dx, dy, -23.0, 20.5, 23.0, 20.5);
                let dist_tinta = d1.min(d2).min(d_traco + 0.6);
                let alfa_tinta = ((2.9 - dist_tinta) / 1.3 + 0.5).clamp(0.0, 1.0) * alfa_disco;
                for c in 0..3 {
                    rgb[c] += (tinta[c] - rgb[c]) * alfa_tinta;
                }
            }
            dados.extend_from_slice(&[
                (rgb[0] * 255.0) as u8,
                (rgb[1] * 255.0) as u8,
                (rgb[2] * 255.0) as u8,
                255,
            ]);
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

/// Bola desenhada: índice na cena física.
#[derive(Component)]
struct BolaVisual {
    indice: usize,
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
    Travas,
    CatracaRotativa,
    PinoTrava,
}

#[derive(Component)]
struct HudSorteio;

#[derive(Component)]
struct HudDesempenho;

#[derive(Component)]
struct HudDesempenhoTexto;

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

/// Preset de câmera inicial (`--foco <n> [distância]`):
/// 1 = globo em três quartos (padrão), 2 = macro lateral na catraca e calha, 3 = vista frontal.
#[derive(Resource)]
struct FocoInicial {
    preset: usize,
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
        let preset = args.get(i + 1)?.parse::<usize>().ok()?;
        let distancia = args.get(i + 2).and_then(|s| s.parse::<f32>().ok());
        Some(FocoInicial { preset, distancia })
    });
    let iniciar_auto = args.iter().any(|a| a == "--iniciar");
    let mut estado_inicial = EstadoSorteio::novo(2026);
    if iniciar_auto && let Some(ciclo) = estado_inicial.globo.ciclo.as_mut() {
        ciclo.iniciar();
    }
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
        .insert_resource(estado_inicial)
        .add_systems(Startup, (configurar_relogio, montar_cena))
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
                atualizar_metricas_frame,
                atualizar_hud.after(teclas),
                atualizar_hud_desempenho.after(teclas).after(atualizar_metricas_frame),
                capturar_e_sair,
            ),
        )
        .run();
}

/// Limita o salto máximo de tempo virtual por frame a 1/30 s (máx. 8 passos fixos a 240 Hz),
/// impedindo espiral da morte do `FixedUpdate` quando há um pico pontual de GPU ou SO.
fn configurar_relogio(mut tempo_virtual: ResMut<Time<Virtual>>) {
    tempo_virtual.set_max_delta(Duration::from_secs_f32(1.0 / 30.0));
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

    commands.spawn((
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(MODELO_GLOBO))),
        Transform::IDENTITY,
    ));

    // Piso sob a máquina.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 8.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.32, 0.36),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.02, 0.0),
    ));

    // Cores por final e doze marcações para acompanhar número e rotação.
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
        commands.spawn((
            Mesh3d(malha_bola.clone()),
            MeshMaterial3d(cor_bola),
            Transform::from_translation(*pos).with_rotation(*rot),
            BolaVisual { indice: k },
        ));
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
    let (alvo, yaw, pitch, distancia) = match foco.as_deref() {
        Some(FocoInicial { preset: 2, distancia }) => (Vec3::new(0.0, 0.80, 0.14), 1.48, 0.06, distancia.unwrap_or(0.72)),
        Some(FocoInicial { preset: 3, distancia }) => (Vec3::new(0.0, 1.05, 0.05), 0.0, 0.04, distancia.unwrap_or(2.10)),
        Some(FocoInicial { distancia, .. }) => (Vec3::new(0.0, 0.98, 0.05), -0.38, 0.10, distancia.unwrap_or(2.15)),
        None => (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15),
    };
    commands.spawn((
        Camera3d::default(),
        OrbitaGlobo {
            yaw,
            pitch,
            distancia,
            alvo,
        },
        Transform::default(),
    ));
    let fonte_hud = asset_server.load("fonts/NotoSans-Regular.ttf");
    commands.spawn((
        Text::new(""),
        TextFont {
            // A fonte padrão não tem acentos; a Noto Sans do projeto tem.
            font: fonte_hud.clone().into(),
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
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                right: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.08, 0.12, 0.78)),
            HudDesempenho,
        ))
        .with_children(|pai| {
            pai.spawn((
                Text::new(""),
                TextFont {
                    font: fonte_hud.into(),
                    font_size: 13.5.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.96, 1.0)),
                HudDesempenhoTexto,
            ));
        });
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
    let cpu_ms = inicio.elapsed().as_secs_f32() * 1e3;
    estado.perf.registrar_passo_fixo(cpu_ms);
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
    if keys.just_pressed(KeyCode::F9) {
        estado.mostrar_perf = !estado.mostrar_perf;
        estado.perf.texto_sujo = true;
    }
    if keys.just_pressed(KeyCode::KeyX) || keys.just_pressed(KeyCode::F10) {
        estado.mostrar_hud = !estado.mostrar_hud;
        estado.perf.texto_sujo = true;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let (pausado, escala) = (estado.pausado, estado.escala_tempo);
        let (rpm_calota, rpm_agitador) = (estado.rpm_calota, estado.rpm_agitador);
        let (mostrar_hud, mostrar_perf) = (estado.mostrar_hud, estado.mostrar_perf);
        let semente = estado.semente + 1;
        *estado = EstadoSorteio::novo(semente);
        estado.pausado = pausado;
        estado.escala_tempo = escala;
        estado.rpm_calota = rpm_calota;
        estado.rpm_agitador = rpm_agitador;
        estado.mostrar_hud = mostrar_hud;
        estado.mostrar_perf = mostrar_perf;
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
            "travas" => TipoPecaMovel::Travas,
            "catraca_rotativa" => TipoPecaMovel::CatracaRotativa,
            "pino_trava" => TipoPecaMovel::PinoTrava,
            _ => continue,
        };
        commands.entity(entidade).insert(PecaMovel { origem: transform.translation, tipo });
    }
}

fn mover_pecas(estado: Res<EstadoSorteio>, mut pecas: Query<(&PecaMovel, &mut Transform)>) {
    for (peca, mut transform) in &mut pecas {
        match peca.tipo {
            TipoPecaMovel::Travas => {
                let deslocamento = if estado.globo.travas_abertas() { -0.08 } else { 0.0 };
                transform.translation = peca.origem + Vec3::Z * deslocamento;
            }
            TipoPecaMovel::CatracaRotativa => {
                transform.rotation = Quat::from_rotation_x(estado.globo.angulo_catraca() as f32);
            }
            TipoPecaMovel::PinoTrava => {
                let frac = (estado.globo.deslocamento_pino_trava() / estado.globo.config.captura.calha.curso_pino_m).clamp(-1.0, 0.0);
                transform.translation = peca.origem + Vec3::Y * (frac as f32 * 0.020);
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

    // Presets de foco de câmera:
    // [F1]: Visão três quartos do globo (padrão)
    // [F2] / [F]: Foco macro lateral na catraca, calha e pino-trava
    // [F3]: Vista frontal
    if keys.just_pressed(KeyCode::F1) {
        orbita.alvo = Vec3::new(0.0, 0.98, 0.05);
        orbita.yaw = -0.35;
        orbita.pitch = 0.10;
        orbita.distancia = 2.15;
    }
    if keys.just_pressed(KeyCode::F2) || keys.just_pressed(KeyCode::KeyF) {
        orbita.alvo = Vec3::new(0.0, 0.80, 0.14);
        orbita.yaw = 1.40;
        orbita.pitch = 0.06;
        orbita.distancia = 0.72;
    }
    if keys.just_pressed(KeyCode::F3) {
        orbita.alvo = Vec3::new(0.0, 1.05, 0.05);
        orbita.yaw = 0.0;
        orbita.pitch = 0.04;
        orbita.distancia = 2.10;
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

fn atualizar_metricas_frame(time_real: Res<Time<Real>>, mut estado: ResMut<EstadoSorteio>) {
    estado.perf.registrar_frame(time_real.delta_secs_f64());
}

fn atualizar_hud(
    estado: Res<EstadoSorteio>,
    mut hud: Query<(&mut Text, &mut Visibility), With<HudSorteio>>,
) {
    let Ok((mut texto, mut vis)) = hud.single_mut() else {
        return;
    };
    *vis = if estado.mostrar_hud { Visibility::Inherited } else { Visibility::Hidden };
    if !estado.mostrar_hud {
        return;
    }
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
         Energia cinética: {:.3} J   ·   física (0,5 s): {:.2} ms por passo de {:.2} ms   ·   semente {}\n\
         [ESPAÇO] iniciar   [P] pausa   [C] câmera lenta   [R] reinicia   [F9] desempenho   [X/F10] HUD\n\
         [F1] Globo 3/4   [F2/F] Macro Catraca   [F3] Frontal   [Setas/Botão Meio] Pan   [A/D/Dir] Órbita   Roda: Zoom",
        estado.globo.estado().map_or("sem ciclo", |e| e.rotulo()),
        estado.globo.numeros_sorteados(),
        estado.rpm_calota,
        estado.rpm_agitador,
        estado.globo.scene.balls.len(),
        100.0 * t.fracao_acima_do_centro,
        t.bolas_fora_da_camara,
        t.pares_em_contato,
        t.energia_cinetica_j,
        estado.perf.cpu_media_ms,
        passo_ms,
        estado.semente,
    );
}

fn atualizar_hud_desempenho(
    mut estado: ResMut<EstadoSorteio>,
    mut painel: Query<&mut Visibility, With<HudDesempenho>>,
    mut texto_q: Query<&mut Text, With<HudDesempenhoTexto>>,
) {
    let visivel = estado.mostrar_hud && estado.mostrar_perf;
    if let Ok(mut vis) = painel.single_mut() {
        *vis = if visivel { Visibility::Inherited } else { Visibility::Hidden };
    }
    if !visivel || !estado.perf.texto_sujo {
        return;
    }
    estado.perf.texto_sujo = false;
    let Ok(mut texto) = texto_q.single_mut() else {
        return;
    };

    let passo_ms = 1e3 / FIXED_HZ as f32;
    let subpassos = estado.globo.config.simulacao.subpassos.max(1);
    let stats = estado.globo.scene.last_stats;
    let ilhas_ativas = stats.ilhas.saturating_sub(stats.ilhas_dormindo);
    let bolas_dormindo = estado.globo.scene.balls.iter().filter(|b| b.kin.is_sleeping).count();
    let sono = if estado.globo.scene.allow_sleep { "ON" } else { "OFF" };
    let p = &estado.perf;

    **texto = format!(
        "Desempenho [F9]  (atualiza a cada 0,5 s)\n\
         FPS: {:3.0}   |   1% low: {:3.0}   |   mín 5s: {:3.0}\n\
         Frame: {:5.1} ms   (pior 5s: {:5.1} ms)\n\
         Física: {:4.2} ms/passo   (pico 5s: {:4.2} / alvo {:.2} ms)\n\
         Passos fixos/frame: {:.1}   (pico 5s: {}) · {:.0} Hz × {} sub\n\
         Ilhas: {} ativas · {} dormindo ({} bolas dormindo)\n\
         Contatos: {} pares · {} fronteiras · {} micro-passos\n\
         Rotores (real): roda {:4.1} rpm · hastes {:4.1} rpm · sono {}",
        p.fps,
        p.fps_1pct_low,
        if p.fps_min_5s.is_finite() { p.fps_min_5s } else { 0.0 },
        p.frame_ms,
        p.frame_pior_5s_ms,
        p.cpu_media_ms,
        p.cpu_pico_5s_ms,
        passo_ms,
        p.passos_media,
        p.passos_pico_5s,
        FIXED_HZ,
        subpassos,
        ilhas_ativas,
        stats.ilhas_dormindo,
        bolas_dormindo,
        stats.pares_em_contato,
        stats.contatos_com_fronteiras,
        stats.micro_passos,
        estado.globo.rpm_atual_roda(),
        estado.globo.rpm_atual_agitador(),
        sono,
    );
}
