//! Modo globo de sorteio (`cargo run --release -- --sorteio`), épico TASK-RF-023.
//!
//! A roda de quatro pás e o cubo com três hastes giram em sentidos opostos na cena física.
//! O modelo 3D vem de `assets/sorteio/globo_stresa_th.glb`, preparado a partir do modelo
//! `assets/sorteio/globo3-catraca-completo-editato-th-2.7.blend` via
//! `ferramentas/blender/preparar_globo_th.py`.
//!
//! Passo fixo de 240 Hz com 4 subpassos, como os outros modos. As teclas estão catalogadas num lugar
//! só, `atalhos.rs`, que também gera o painel `[K]`.
//!
//! As bolas começam nos tubos e o ciclo de sorteio é iniciado pelo operador.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::time::{Duration, Instant};

mod atalhos;
mod audio_sorteio;
mod entropia;
mod graficos_ui;
mod localidade;
mod multi_globo;
mod painel_local;
mod placar_tv;

use bevy::{
    asset::RenderAssetUsages,
    camera::Hdr,
    gltf::{GltfAssetLabel, GltfExtras},
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    input_focus::InputFocus,
    light::NotShadowCaster,
    picking::hover::Hovered,
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
    render::{
        render_resource::{
            Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
        },
        view::Tonemapping,
    },
    ui_widgets::TextInput,
};

use crate::physics::ambiente::{
    calcular_parametros_ambientais, AmbienteLocal, ModoFisicaAmbiental,
};
use crate::physics::globe::{carregar_config, Globe};

const FIXED_HZ: f64 = 240.0;
/// Quanto o Espaço espera o clima da cidade antes de soltar as bolas com o clima salvo.
const ESPERA_MAXIMA_DO_CLIMA_S: f64 = 5.0;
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
/// Cenário compacto de estúdio/palco de TV portátil em glTF 2.0 (`ferramentas/blender/gerar_estudio_tv.py`).
const MODELO_ESTUDIO: &str = "sorteio/estudio_tv.glb";
/// Caminho em disco do cenário glTF para testes de integridade.
#[cfg(test)]
const ARQUIVO_MODELO_ESTUDIO: &str = "assets/sorteio/estudio_tv.glb";
/// Mapa de ambiente HDRI equiretangular portátil do estúdio de TV claro.
const ARQUIVO_ESTUDIO_IBL: &str = "assets/sorteio/estudio_tv_ibl.hdr";
/// Resolução por face do cubemap gerado a partir do `.hdr` para `GeneratedEnvironmentMapLight`.
const TAMANHO_FACE_CUBEMAP: u32 = 128;

/// Converte `f32` finito em IEEE-754 `f16` (formato `Rgba16Float`, sempre filtrável em GPU).
fn f32_para_f16(v: f32) -> u16 {
    let bits = v.to_bits();
    let sinal = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32 - 127;
    let mant = bits & 0x007f_ffff;
    if exp == 128 {
        return sinal | 0x7c00 | if mant != 0 { 0x0200 } else { 0 };
    }
    if exp > 15 {
        return sinal | 0x7bff; // satura no máximo finito (65504.0) para evitar Inf/NaN em IBL
    }
    if exp < -14 {
        if exp < -24 {
            return sinal;
        }
        let m = (mant | 0x0080_0000) >> (-14 - exp + 13);
        return sinal | (m as u16);
    }
    let e = ((exp + 15) as u16) << 10;
    let m = (mant >> 13) as u16;
    sinal | e | m
}

/// Decodifica um arquivo Radiance `.hdr` (RGBE 32 bits não comprimido) em imagem equiretangular linear.
fn ler_hdr_equiretangular(bytes: &[u8]) -> Option<(usize, usize, Vec<[f32; 3]>)> {
    let mut pos = 0;
    while pos + 1 < bytes.len() {
        if bytes[pos] == b'\n' && bytes[pos + 1] == b'\n' {
            pos += 2;
            break;
        }
        pos += 1;
    }
    let fim_dim = bytes[pos..].iter().position(|&b| b == b'\n')? + pos;
    let linha_dim = std::str::from_utf8(&bytes[pos..fim_dim]).ok()?;
    let tokens: Vec<&str> = linha_dim.split_whitespace().collect();
    if tokens.len() < 4 || tokens[0] != "-Y" || tokens[2] != "+X" {
        return None;
    }
    let altura: usize = tokens[1].parse().ok()?;
    let largura: usize = tokens[3].parse().ok()?;
    let dados = &bytes[fim_dim + 1..];
    if dados.len() < largura * altura * 4 {
        return None;
    }
    let mut pixels = Vec::with_capacity(largura * altura);
    for &chunk in dados[..largura * altura * 4].as_chunks::<4>().0 {
        let e = chunk[3];
        if e == 0 {
            pixels.push([0.0, 0.0, 0.0]);
        } else {
            let escala = 2.0_f32.powi(e as i32 - 136);
            pixels.push([
                (chunk[0] as f32 + 0.5) * escala,
                (chunk[1] as f32 + 0.5) * escala,
                (chunk[2] as f32 + 0.5) * escala,
            ]);
        }
    }
    Some((largura, altura, pixels))
}

/// Direção 3D correspondente ao texel `(u, v) ∈ [-1, 1]²` na face `face ∈ 0..6` (+X,-X,+Y,-Y,+Z,-Z).
fn direcao_face_cubemap(face: u32, u: f32, v: f32) -> Vec3 {
    let d = match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    };
    d.normalize()
}

/// Carrega o `.hdr` equiretangular de estúdio e projeta num cubemap `Rgba16Float` (6 faces)
/// para o `GeneratedEnvironmentMapLight` nativo do Bevy 0.20.
fn carregar_cubemap_estudio_hdr(caminho: &str) -> Image {
    let carregado = std::fs::read(caminho).ok().and_then(|b| ler_hdr_equiretangular(&b));
    let n = TAMANHO_FACE_CUBEMAP;
    let mut raw = Vec::with_capacity((n * n * 6 * 8) as usize);

    for face in 0..6 {
        for y in 0..n {
            let v = 2.0 * ((y as f32 + 0.5) / n as f32) - 1.0;
            for x in 0..n {
                let u = 2.0 * ((x as f32 + 0.5) / n as f32) - 1.0;
                let dir = direcao_face_cubemap(face, u, v);
                let rgb = if let Some((w, h, ref pixels)) = carregado {
                    let az = dir.x.atan2(dir.z);
                    let el = dir.y.clamp(-1.0, 1.0).asin();
                    let fx = (az / std::f32::consts::TAU + 0.5).rem_euclid(1.0) * w as f32 - 0.5;
                    let fy = (0.5 - el / std::f32::consts::PI) * h as f32 - 0.5;
                    let x0 = fx.floor().rem_euclid(w as f32) as usize;
                    let x1 = (x0 + 1) % w;
                    let y0 = fy.floor().clamp(0.0, (h - 1) as f32) as usize;
                    let y1 = (y0 + 1).min(h - 1);
                    let tx = fx - fx.floor();
                    let ty = (fy - fy.floor()).clamp(0.0, 1.0);
                    let c00 = pixels[y0 * w + x0];
                    let c10 = pixels[y0 * w + x1];
                    let c01 = pixels[y1 * w + x0];
                    let c11 = pixels[y1 * w + x1];
                    let mut out = [0.0_f32; 3];
                    for k in 0..3 {
                        let a = c00[k] + (c10[k] - c00[k]) * tx;
                        let b = c01[k] + (c11[k] - c01[k]) * tx;
                        out[k] = a + (b - a) * ty;
                    }
                    out
                } else {
                    let t = (dir.y * 0.5 + 0.5).clamp(0.0, 1.0);
                    [0.55 + 0.40 * t, 0.58 + 0.38 * t, 0.62 + 0.35 * t]
                };
                for c in [rgb[0], rgb[1], rgb[2], 1.0_f32] {
                    raw.extend_from_slice(&f32_para_f16(c).to_le_bytes());
                }
            }
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: n,
            height: n,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::all(),
    );
    img.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    img
}

/// Uma máquina física independente de globo de sorteio (60 bolas + rotores + ciclo próprio).
pub(super) struct InstanciaGlobo {
    pub semente: u64,
    pub globo: Globe,
    pub anterior: Vec<(Vec3, Quat)>,
    pub angulos_anteriores: (f64, f64),
    pub deslocamento_x: f32,
    pub concluido_registrado: bool,
}

impl InstanciaGlobo {
    fn nova(
        semente: u64,
        rpm_calota: f64,
        rpm_agitador: f64,
        deslocamento_x: f32,
        ambiente: AmbienteLocal,
        modo_fisica: ModoFisicaAmbiental,
    ) -> Self {
        let mut config = carregar_config();
        config.bolas.semente = semente;
        let mut globo = Globe::novo_sorteio_com_ambiente(config, false, Some(ambiente), modo_fisica);
        globo.definir_rpm(rpm_calota, rpm_agitador);
        let anterior = globo
            .scene
            .balls
            .iter()
            .map(|b| (vec3(b.kin.pos), quat(b.kin.rot)))
            .collect();
        let angulos_anteriores = (globo.angulo_roda(), globo.angulo_agitador());
        Self {
            semente,
            globo,
            anterior,
            angulos_anteriores,
            deslocamento_x,
            concluido_registrado: false,
        }
    }
}

/// Assets 3D compartilhados entre todos os globos (1 malha de esfera + 60 materiais + 1 cena glTF),
/// permitindo multiplicar até 6 globos em < 1 ms sem duplicar texturas na VRAM.
#[derive(Resource)]
struct RecursosVisuaisGlobo {
    cena_globo: Handle<WorldAsset>,
    malha_bola: Handle<Mesh>,
    materiais_bolas: Vec<Handle<StandardMaterial>>,
}

/// Estado do modo: 1 a 6 globos independentes em linha reta, controles e auditoria de aleatoriedade.
#[derive(Resource)]
struct EstadoSorteio {
    pub(super) globos: Vec<InstanciaGlobo>,
    /// Quando fornecida via `--semente <u64>`, preserva replay determinístico explícito.
    semente_fixa_cli: Option<u64>,
    proxima_semente: u64,
    contador_sementes: u64,
    localidade_atual: localidade::Localidade,
    ambiente_atual: AmbienteLocal,
    modo_fisica: ModoFisicaAmbiental,
    ultimo_hash_curto: String,
    pausado: bool,
    escala_tempo: f64,
    rpm_calota: f64,
    rpm_agitador: f64,
    /// Oculta TODA a interface (`[H]` ou `[F10]`): barra superior, painel `[G]`, FPS, Info, placar e `CAM 2`.
    pub(super) ocultar_toda_ui: bool,
    /// Exibe o cartão de informações técnicas e guia completo de atalhos (`[I]`, oculto por padrão no modo público).
    mostrar_info: bool,
    /// Exibe o cartão compacto de FPS e desempenho (`[F]` ou `[F9]`).
    mostrar_perf: bool,
    /// Exibe os colisores analíticos reais em wireframe 3D (`[F8]`).
    mostrar_colisores: bool,
    /// Sinaliza que o número de globos mudou e a câmera deve reenquadrar automaticamente.
    reframe_pendente: bool,
    /// Auditoria cumulativa de aleatoriedade entre globos e sorteios concluídos.
    pub(super) auditoria: multi_globo::AuditoriaAleatoriedade,
    /// Telemetria estável em janela de 0,5 s + histórico dos últimos 5 s.
    perf: MetricasPerf,
    /// O clima da cidade já chegou ou a consulta terminou; falso enquanto o Open-Meteo responde.
    clima_pronto: bool,
    /// Globos cujo início foi pedido enquanto o clima ainda era consultado.
    inicio_pendente: BTreeSet<usize>,
    espera_do_clima_s: f64,
}

impl EstadoSorteio {
    fn novo(
        semente_fixa_cli: Option<u64>,
        qtd_inicial: usize,
        localidade_atual: localidade::Localidade,
        ambiente_atual: AmbienteLocal,
        modo_fisica: ModoFisicaAmbiental,
    ) -> Self {
        let config_padrao = carregar_config();
        let (rpm_calota, rpm_agitador) = (config_padrao.roda_de_pas.rpm, config_padrao.agitador.rpm);
        let n = qtd_inicial.clamp(1, multi_globo::MAX_GLOBOS);
        let xs = multi_globo::posicoes_x_globos(n);
        let mut estado = Self {
            globos: Vec::with_capacity(n),
            semente_fixa_cli,
            proxima_semente: semente_fixa_cli.unwrap_or(2026),
            contador_sementes: 0,
            localidade_atual,
            ambiente_atual,
            modo_fisica,
            ultimo_hash_curto: String::new(),
            pausado: false,
            escala_tempo: 1.0,
            rpm_calota,
            rpm_agitador,
            ocultar_toda_ui: false,
            mostrar_info: false,
            mostrar_perf: true,
            mostrar_colisores: false,
            reframe_pendente: n > 1,
            auditoria: multi_globo::AuditoriaAleatoriedade::default(),
            perf: MetricasPerf { texto_sujo: true, ..Default::default() },
            clima_pronto: true,
            inicio_pendente: BTreeSet::new(),
            espera_do_clima_s: 0.0,
        };
        for (idx, x) in xs.into_iter().enumerate() {
            let semente = estado.alocar_semente(idx as u32);
            estado.globos.push(InstanciaGlobo::nova(
                semente,
                rpm_calota,
                rpm_agitador,
                x,
                estado.ambiente_atual,
                estado.modo_fisica,
            ));
        }
        estado
    }

    pub(super) fn globo_principal(&self) -> &Globe {
        &self.globos[0].globo
    }

    fn alocar_semente(&mut self, globo_idx: u32) -> u64 {
        self.contador_sementes = self.contador_sementes.wrapping_add(1);
        if self.semente_fixa_cli.is_some() {
            let s = self.proxima_semente;
            self.proxima_semente = self.proxima_semente.wrapping_add(1009);
            self.ultimo_hash_curto = format!("cli:{s}");
            return s;
        }
        let res = entropia::gerar_semente_criptografica(
            &self.localidade_atual,
            &self.ambiente_atual,
            globo_idx,
            self.contador_sementes,
        );
        self.ultimo_hash_curto = res.hash_hex_curto;
        res.semente_u64
    }

    /// Atualiza localidade/ambiente e renova globos que ainda estão parados em `Loading`.
    fn sincronizar_ambiente_local(
        &mut self,
        localidade: localidade::Localidade,
        ambiente: AmbienteLocal,
        modo_fisica: ModoFisicaAmbiental,
    ) {
        use crate::physics::sorteio::EstadoSorteio as Fase;
        self.localidade_atual = localidade;
        self.ambiente_atual = ambiente;
        self.modo_fisica = modo_fisica;
        let (rpm_c, rpm_a) = (self.rpm_calota, self.rpm_agitador);
        for idx in 0..self.globos.len() {
            if self.globos[idx].globo.estado() == Some(Fase::Loading) {
                // Quem já apertou Espaço continua com o sorteio pedido, agora com o clima novo.
                let iniciado = self.globos[idx].globo.ciclo.as_ref().is_some_and(|c| c.iniciado());
                let semente = self.alocar_semente(idx as u32);
                let x = self.globos[idx].deslocamento_x;
                self.globos[idx] = InstanciaGlobo::nova(
                    semente,
                    rpm_c,
                    rpm_a,
                    x,
                    self.ambiente_atual,
                    self.modo_fisica,
                );
                if iniciado && let Some(ciclo) = self.globos[idx].globo.ciclo.as_mut() {
                    ciclo.iniciar();
                }
            }
        }
        self.perf.texto_sujo = true;
    }

    pub(super) fn alterar_quantidade_globos(&mut self, delta: isize) {
        let atual = self.globos.len() as isize;
        let alvo = (atual + delta).clamp(1, multi_globo::MAX_GLOBOS as isize) as usize;
        if alvo == self.globos.len() {
            return;
        }
        while self.globos.len() < alvo {
            let idx = self.globos.len() as u32;
            let semente = self.alocar_semente(idx);
            self.globos.push(InstanciaGlobo::nova(
                semente,
                self.rpm_calota,
                self.rpm_agitador,
                0.0,
                self.ambiente_atual,
                self.modo_fisica,
            ));
        }
        self.globos.truncate(alvo);
        let xs = multi_globo::posicoes_x_globos(alvo);
        for (inst, x) in self.globos.iter_mut().zip(xs) {
            inst.deslocamento_x = x;
        }
        self.reframe_pendente = true;
        self.perf.texto_sujo = true;
    }

    pub(super) fn iniciar_todos_globos(&mut self) {
        use crate::physics::sorteio::EstadoSorteio as Fase;
        let todos_terminados = self
            .globos
            .iter()
            .all(|g| g.globo.estado() == Some(Fase::Finished));
        if todos_terminados {
            self.reiniciar_todos_globos();
        }
        for idx in 0..self.globos.len() {
            self.pedir_inicio(idx);
        }
    }

    /// Solta o globo agora, ou o deixa esperando o clima da cidade se a consulta ainda corre.
    fn pedir_inicio(&mut self, idx: usize) {
        if !self.clima_pronto {
            self.inicio_pendente.insert(idx);
        } else if let Some(ciclo) = self.globos.get_mut(idx).and_then(|g| g.globo.ciclo.as_mut()) {
            ciclo.iniciar();
        }
    }

    /// Algum globo pediu para começar e espera o clima (o placar avisa).
    pub(super) fn aguardando_clima(&self) -> bool {
        !self.inicio_pendente.is_empty()
    }

    /// Solta os globos que esperavam quando o clima chega ou quando o limite passa. Devolve
    /// `true` quando desistiu de esperar: o sorteio sai com o clima salvo.
    fn avancar_espera_do_clima(&mut self, dt: f64) -> bool {
        if self.inicio_pendente.is_empty() {
            self.espera_do_clima_s = 0.0;
            return false;
        }
        self.espera_do_clima_s += dt;
        let desistiu = !self.clima_pronto && self.espera_do_clima_s >= ESPERA_MAXIMA_DO_CLIMA_S;
        if self.clima_pronto || desistiu {
            for idx in std::mem::take(&mut self.inicio_pendente) {
                if let Some(ciclo) = self.globos.get_mut(idx).and_then(|g| g.globo.ciclo.as_mut()) {
                    ciclo.iniciar();
                }
            }
            self.espera_do_clima_s = 0.0;
        }
        desistiu
    }

    /// Algum globo já começou e ainda não terminou: cidade e clima não podem mudar agora.
    pub(super) fn sorteio_em_andamento(&self) -> bool {
        self.globos
            .iter()
            .any(|g| g.globo.ciclo.as_ref().is_some_and(|c| c.iniciado() && !c.concluido()))
    }

    pub(super) fn reiniciar_todos_globos(&mut self) {
        self.inicio_pendente.clear();
        let n = self.globos.len();
        let xs = multi_globo::posicoes_x_globos(n);
        let (rpm_c, rpm_a) = (self.rpm_calota, self.rpm_agitador);
        for (idx, x) in xs.into_iter().enumerate() {
            let semente = self.alocar_semente(idx as u32);
            self.globos[idx] = InstanciaGlobo::nova(
                semente,
                rpm_c,
                rpm_a,
                x,
                self.ambiente_atual,
                self.modo_fisica,
            );
        }
        self.perf.texto_sujo = true;
    }

    pub(super) fn disparar_globo_individual(&mut self, idx: usize) {
        use crate::physics::sorteio::EstadoSorteio as Fase;
        if idx >= self.globos.len() {
            return;
        }
        let terminado = self.globos[idx].globo.estado() == Some(Fase::Finished);
        if terminado {
            let semente = self.alocar_semente(idx as u32);
            let x = self.globos[idx].deslocamento_x;
            self.globos[idx] = InstanciaGlobo::nova(
                semente,
                self.rpm_calota,
                self.rpm_agitador,
                x,
                self.ambiente_atual,
                self.modo_fisica,
            );
        }
        self.pedir_inicio(idx);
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
            // Dois arcos tangentes em v = -0,06 (sem sobreposição/engrossamento na cintura)
            let d_t = dist_arco(u, v, -0.06, -0.54, 0.48, 215.0, 450.0);
            let d_b = dist_arco(u, v, -0.04, 0.47, 0.53, 270.0, 515.0);
            let d_m = dist_seg(u, v, -0.22, -0.06, -0.04, -0.06);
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
            // Dois círculos tangentes em (0, -0,08): 0,46 + 0,54 = 1,00 (cintura única nítida, sem borrão)
            let d_t = (u.hypot(v + 0.54) - 0.46).abs();
            let d_b = (u.hypot(v - 0.46) - 0.54).abs();
            d_t.min(d_b)
        }
        9 => dist_digito(6, -u, -v),
        _ => 10.0,
    }
}

/// Seis marcações circulares perfeitas nas 6 faces de um dado (`±X, ±Y, ±Z`), projetadas
/// diretamente em coordenadas esféricas 3D (zero distorção nos polos da UV sphere do Bevy).
fn textura_bola(numero: usize, cor: [f32; 3]) -> Image {
    const LARGURA: u32 = 512;
    const ALTURA: u32 = 256;
    /// Raio angular do disco circular em radianos (~31°, fiel às fotos reais da Mega-Sena).
    const ALPHA_DISCO: f32 = 0.54;
    /// Suavização angular de anti-aliasing na borda do disco.
    const AA_ANG: f32 = 0.014;
    let d_dez = numero / 10;
    let d_uni = numero % 10;
    let cor_rgb = cor.map(|c| c.clamp(0.0, 1.0));
    // Bolas claras (final 0) usam disco escuro e dígitos claros como na foto real da Caixa;
    // bolas coloridas usam disco creme-marfim aquecido com tinta escura.
    let bola_clara = cor_rgb[0] > 0.85 && cor_rgb[1] > 0.85 && cor_rgb[2] > 0.80;
    let cor_disco = if bola_clara {
        [32.0 / 255.0, 32.0 / 255.0, 35.0 / 255.0]
    } else {
        [244.0 / 255.0, 239.0 / 255.0, 224.0 / 255.0]
    };
    let cor_tinta = if bola_clara {
        [244.0 / 255.0, 239.0 / 255.0, 224.0 / 255.0]
    } else {
        [20.0 / 255.0, 20.0 / 255.0, 22.0 / 255.0]
    };

    // 6 faces de dado com base tangente dextrógira (`t_u = n × t_v`, `t_v` aponta para baixo do dígito),
    // garantindo leitura normal da esquerda para a direita sem espelhamento em nenhuma face.
    const FACES: [(Vec3, Vec3, Vec3); 6] = [
        (Vec3::X, Vec3::Y, Vec3::NEG_Z),
        (Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z),
        (Vec3::Y, Vec3::NEG_X, Vec3::NEG_Z),
        (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
        (Vec3::Z, Vec3::X, Vec3::NEG_Y),
        (Vec3::NEG_Z, Vec3::X, Vec3::Y),
    ];

    let mut dados = Vec::with_capacity((LARGURA * ALTURA * 4) as usize);
    for y in 0..ALTURA {
        // Convenção exata de `Sphere::uv` no Bevy 0.20: polos em ±Z (`stack_angle = π/2 - v·π`).
        let v = (y as f32 + 0.5) / ALTURA as f32;
        let stack_angle = std::f32::consts::FRAC_PI_2 - v * std::f32::consts::PI;
        let xy = stack_angle.cos();
        let pz = stack_angle.sin();
        for x in 0..LARGURA {
            let u = (x as f32 + 0.5) / LARGURA as f32;
            let sector_angle = u * std::f32::consts::TAU;
            let p = Vec3::new(xy * sector_angle.cos(), xy * sector_angle.sin(), pz);

            // Escolhe a face de dado mais próxima (maior produto escalar `p · n`).
            let (mut melhor_dot, mut melhor_i) = (-2.0_f32, 0usize);
            for (i, (n, _, _)) in FACES.iter().enumerate() {
                let d = p.dot(*n);
                if d > melhor_dot {
                    melhor_dot = d;
                    melhor_i = i;
                }
            }

            let alpha = melhor_dot.clamp(-1.0, 1.0).acos();
            let alfa_disco = ((ALPHA_DISCO - alpha) / AA_ANG + 0.5).clamp(0.0, 1.0);
            let mut rgb = [
                cor_rgb[0] + (cor_disco[0] - cor_rgb[0]) * alfa_disco,
                cor_rgb[1] + (cor_disco[1] - cor_rgb[1]) * alfa_disco,
                cor_rgb[2] + (cor_disco[2] - cor_rgb[2]) * alfa_disco,
            ];
            if alfa_disco > 0.01 {
                let (_, t_u, t_v) = FACES[melhor_i];
                // Projeção isotrópica no plano tangente, normalizada para o raio do disco (`[-1, 1]²`).
                let raio_sin = ALPHA_DISCO.sin();
                let dx = (p.dot(t_u) / raio_sin) * 44.0;
                let dy = (p.dot(t_v) / raio_sin) * 44.0;
                let escala_x = 12.2;
                let escala_y = 16.0;
                let vy = (dy + 5.5) / escala_y;
                let d1 = dist_digito(d_dez, (dx + 14.0) / escala_x, vy) * escala_x;
                let d2 = dist_digito(d_uni, (dx - 14.0) / escala_x, vy) * escala_x;
                let d_traco = dist_seg(dx, dy, -22.5, 20.0, 22.5, 20.0);
                let dist_tinta = d1.min(d2).min(d_traco + 0.6);
                let alfa_tinta = ((2.9 - dist_tinta) / 1.3 + 0.5).clamp(0.0, 1.0) * alfa_disco;
                for c in 0..3 {
                    rgb[c] += (cor_tinta[c] - rgb[c]) * alfa_tinta;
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

/// Bola desenhada: índice do globo (`0..6`) e índice da bola na cena física (`0..60`).
#[derive(Component)]
struct BolaVisual {
    globo: usize,
    indice: usize,
}

/// Peça do modelo que gira com um rotor da física.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum PecaGiratoria {
    Calota,
    Agitador,
}

/// Posições iniciais dos nós móveis, necessárias para aplicar deslocamentos relativos.
/// Faixa vertical da malha `pino_trava` no próprio nó do `.glb`, medida no arquivo: a origem do nó
/// fica 13,82 mm abaixo da base do pino, não no centro dele.
const PINO_MALHA_Y_MIN_M: f32 = 0.01382;
const PINO_MALHA_ALTURA_M: f32 = 0.01724;

/// Escala vertical e deslocamento que fazem o pino desenhado ocupar a mesma faixa do colisor
/// (do topo `y_pino_topo_m` para baixo, na altura total do colisor), com o pino levantado.
fn transformacao_do_pino(origem_y: f32, y_pino_topo_m: f64) -> (f32, f32) {
    use crate::physics::globe::{PINO_TRAVA_MEIA_ALTURA_M, PINO_TRAVA_RAIO_M};
    let altura_colisor = (2.0 * (PINO_TRAVA_MEIA_ALTURA_M + PINO_TRAVA_RAIO_M)) as f32;
    let escala = altura_colisor / PINO_MALHA_ALTURA_M;
    let base_colisor = y_pino_topo_m as f32 - altura_colisor;
    // A escala estica a partir da origem do nó, que fica abaixo da malha: a base sobe junto.
    let deslocamento = base_colisor - (origem_y + escala * PINO_MALHA_Y_MIN_M);
    (escala, deslocamento)
}

/// Pistão com mola que move a catraca (TASK-RF-051), lido das origens dos nós no glTF com a catraca
/// fechada: a haste termina no pino da orelha (que gira com a catraca), o corpo gira no pino da mesa e
/// a mola fica entre o topo do corpo e o colar da haste.
#[derive(Clone, Copy, Debug)]
struct GeometriaPistao {
    pivo_catraca: Vec3,
    pino_fechado: Vec3,
    ancora: Vec3,
    origem_mola: Vec3,
    repouso_mola_m: f32,
}

/// Pose do pistão num ângulo da catraca: `giro` leva o eixo de repouso ao eixo atual e vale para
/// corpo, haste e mola.
#[derive(Clone, Copy, Debug)]
struct PosePistao {
    pino: Vec3,
    giro: Quat,
    origem_mola: Vec3,
    escala_mola: f32,
}

fn pose_do_pistao(g: &GeometriaPistao, angulo_catraca: f32) -> PosePistao {
    let pino = g.pivo_catraca + Quat::from_rotation_x(angulo_catraca) * (g.pino_fechado - g.pivo_catraca);
    let repouso = g.pino_fechado - g.ancora;
    let atual = pino - g.ancora;
    let eixo = atual.normalize();
    PosePistao {
        pino,
        giro: Quat::from_rotation_arc(repouso.normalize(), eixo),
        origem_mola: g.ancora + eixo * (g.origem_mola - g.ancora).length(),
        // Os dois assentos da mola andam com o corpo e com a haste: ela muda o mesmo que o pistão.
        escala_mola: 1.0 + (atual.length() - repouso.length()) / g.repouso_mola_m,
    }
}

/// Origens dos nós do pistão de um globo, juntadas a cada quadro para montar a geometria.
#[derive(Default, Clone, Copy)]
struct PartesPistao {
    pivo_catraca: Option<Vec3>,
    ancora: Option<Vec3>,
    pino_fechado: Option<Vec3>,
    mola: Option<(Vec3, f32)>,
}

impl PartesPistao {
    fn geometria(&self) -> Option<GeometriaPistao> {
        let (origem_mola, repouso_mola_m) = self.mola?;
        Some(GeometriaPistao {
            pivo_catraca: self.pivo_catraca?,
            pino_fechado: self.pino_fechado?,
            ancora: self.ancora?,
            origem_mola,
            repouso_mola_m,
        })
    }
}

/// Comprimento de repouso da mola do pistão, vindo dos extras do nó no glTF.
#[derive(Component, Clone, Copy)]
struct RepousoMolaPistao(f32);

/// Curso dos pinos das travas dos tubos de carga (`CURSO_PINOS_TRAVA_M` em `preparar_globo_th.py`).
const CURSO_PINOS_TRAVA_M: f32 = 0.038;

#[derive(Component)]
struct PecaMovel {
    origem: Vec3,
    rotacao: Quat,
    tipo: TipoPecaMovel,
}

#[derive(Clone, Copy)]
enum TipoPecaMovel {
    Travas,
    CatracaRotativa,
    PinoTrava,
    PistaoCorpo,
    PistaoHaste,
    PistaoMola,
}

#[derive(Component)]
struct BarraSuperiorPublica;

#[derive(Component)]
struct BotaoMusicaTopo;

#[derive(Component)]
struct TextoBotaoMusicaTopo;

/// Botões da barra superior que abrem e fecham painéis, cada um mostrando a própria tecla.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum BotaoPainelTopo {
    Atalhos,
    Graficos,
    Info,
}

#[derive(Component)]
struct BotaoLocalTopo;

#[derive(Component)]
struct TextoBotaoLocalTopo;

/// Selo colorido ao lado da cidade na pílula: `Online (hora)` verde, `offline (2024)` cinza.
#[derive(Component)]
struct SeloOrigemTopo;

#[derive(Component)]
struct TextoSeloOrigemTopo;

fn cor_do_selo(cor: localidade::CorSelo) -> Color {
    match cor {
        localidade::CorSelo::Online => Color::srgb(0.13, 0.55, 0.30),
        localidade::CorSelo::Offline => Color::srgb(0.36, 0.39, 0.45),
        localidade::CorSelo::Consultando => Color::srgb(0.70, 0.50, 0.12),
    }
}

#[derive(Component)]
struct HudInfoTecnica;

#[derive(Component)]
struct HudInfoTecnicaTexto;

#[derive(Component)]
struct HudDesempenho;

#[derive(Component)]
struct HudDesempenhoTexto;

/// Câmera que orbita o centro do globo.
#[derive(Component)]
pub(super) struct OrbitaGlobo {
    yaw: f32,
    pitch: f32,
    pub(super) distancia: f32,
    alvo: Vec3,
}

/// Flag CLI `--sem-audio` para iniciar o sorteio em mudo.
#[derive(Resource, Clone, Copy)]
struct AudioInicialMudo(bool);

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
    estado: Res<EstadoSorteio>,
    captura: Option<ResMut<Captura>>,
    mut saida: MessageWriter<AppExit>,
) {
    let Some(mut captura) = captura else {
        return;
    };
    if !captura.pedida && time.elapsed_secs() >= captura.segundos {
        eprintln!(
            "[CAPTURA] {} | FPS={:.1} | 1%low={:.1} | frame={:.2}ms | fisica={:.2}ms",
            captura.caminho,
            estado.perf.fps,
            estado.perf.fps_1pct_low,
            estado.perf.frame_ms,
            estado.perf.cpu_media_ms,
        );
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
    let mostrar_colisores = args.iter().any(|a| a == "--colisores");
    let sem_hud = args.iter().any(|a| a == "--sem-hud" || a == "--sem-ui");
    let sem_audio = args.iter().any(|a| a == "--sem-audio");
    let sem_painel = args.iter().any(|a| a == "--sem-painel");
    let sem_vsync = args.iter().any(|a| a == "--sem-vsync");
    let mostrar_info = args.iter().any(|a| a == "--info");
    let mut painel_local_inicial = painel_local::PainelLocal::default();
    if args.iter().any(|a| a == "--painel-local") {
        painel_local_inicial.abrir();
    }
    let painel_atalhos_inicial = atalhos::PainelAtalhos {
        visivel: args.iter().any(|a| a == "--atalhos"),
    };
    let stress_graficos = args.iter().any(|a| a == "--stress-graficos");
    let mut config_grafica = graficos_ui::ConfigGrafica::default();
    if sem_painel {
        config_grafica.painel_visivel = false;
    }
    if let Some(i) = args.iter().position(|a| a == "--tema")
        && let Some(valor) = args.get(i + 1)
        && valor.eq_ignore_ascii_case("claro")
    {
        config_grafica.alternar_tema();
    }
    if let Some(i) = args.iter().position(|a| a == "--preset")
        && let Some(valor) = args.get(i + 1)
    {
        if valor.eq_ignore_ascii_case("base") {
            config_grafica.aplicar_preset(graficos_ui::PresetGrafico::Base);
        } else if valor.eq_ignore_ascii_case("equilibrado") {
            config_grafica.aplicar_preset(graficos_ui::PresetGrafico::Equilibrado);
        }
    }
    if let Some(i) = args.iter().position(|a| a == "--led")
        && let Some(valor) = args.get(i + 1)
    {
        config_grafica.cor_led_primaria = match valor.to_ascii_lowercase().as_str() {
            "ouro" => graficos_ui::CorLed::Ouro,
            "magenta" => graficos_ui::CorLed::Magenta,
            "esmeralda" => graficos_ui::CorLed::Esmeralda,
            "azul" => graficos_ui::CorLed::AzulRoyal,
            "vermelho" => graficos_ui::CorLed::Vermelho,
            "branco" => graficos_ui::CorLed::Branco,
            _ => graficos_ui::CorLed::Ciano,
        };
        config_grafica.marcar_sujo();
    }
    if args.iter().any(|a| a == "--sem-volumetric") {
        config_grafica.volumetric_fog = false;
        config_grafica.marcar_sujo();
    }
    if args.iter().any(|a| a == "--so-chao") {
        config_grafica.definir_cenario(graficos_ui::ModoCenario::SoChaoAntes);
    }
    if sem_vsync {
        config_grafica.vsync = false;
        config_grafica.marcar_sujo();
    }
    let qtd_globos = args
        .iter()
        .position(|a| a == "--globos")
        .and_then(|i| args.get(i + 1)?.parse::<usize>().ok())
        .unwrap_or(1)
        .clamp(1, multi_globo::MAX_GLOBOS);
    let semente_fixa_cli = args
        .iter()
        .position(|a| a == "--semente")
        .and_then(|i| args.get(i + 1)?.parse::<u64>().ok());
    let localidade_inicial = localidade::EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
    let mut estado_inicial = EstadoSorteio::novo(
        semente_fixa_cli,
        qtd_globos,
        localidade_inicial.localidade.clone(),
        localidade_inicial.ambiente,
        localidade_inicial.modo_fisica,
    );
    estado_inicial.mostrar_colisores = mostrar_colisores;
    estado_inicial.ocultar_toda_ui = sem_hud;
    estado_inicial.mostrar_info = mostrar_info;
    if iniciar_auto {
        estado_inicial.iniciar_todos_globos();
    }
    let mut app = App::new();
    app.insert_resource(localidade_inicial);
    app.insert_resource(AudioInicialMudo(sem_audio));
    app.insert_resource(config_grafica);
    if let Some(captura) = captura {
        app.insert_resource(captura);
    }
    if let Some(foco) = foco {
        app.insert_resource(foco);
    }
    if stress_graficos {
        app.insert_resource(graficos_ui::StressTransicoesGraficas {
            etapa: 0,
            quadros_na_etapa: 0,
        });
    }
    app
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Globo de sorteio · Stresa".into(),
                resolution: (1480, 920).into(),
                present_mode: if sem_vsync {
                    bevy::window::PresentMode::AutoNoVsync
                } else {
                    bevy::window::PresentMode::AutoVsync
                },
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.46, 0.51, 0.58)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.95, 0.96, 1.0),
            brightness: 40.0,
            ..default()
        })
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .insert_resource(estado_inicial)
        .add_systems(Startup, (configurar_relogio, montar_cena))
        .add_systems(FixedUpdate, passo_fixo)
        .add_systems(
            Update,
            (
                teclas.run_if(sem_texto_em_foco),
                marcar_pecas_do_modelo,
                acrilico_sem_sombra,
                desenhar_bolas,
                girar_pecas.after(marcar_pecas_do_modelo),
                mover_pecas.after(marcar_pecas_moveis),
                marcar_pecas_moveis,
                orbitar_camera.run_if(sem_texto_em_foco),
                desenhar_colisores,
                atualizar_metricas_frame,
                atualizar_hud.after(teclas),
                interagir_botao_musica_topo.after(teclas),
                atualizar_localidade_e_pilula_topo.after(teclas),
                atualizar_hud_desempenho.after(teclas).after(atualizar_metricas_frame),
                placar_tv::marcar_cabeca_camera_mesa,
                placar_tv::marcar_telas_tv_mesa,
                placar_tv::atualizar_barra_placar_tv.after(teclas),
                placar_tv::atualizar_monitor_pip_tv
                    .after(placar_tv::atualizar_barra_placar_tv)
                    .after(placar_tv::marcar_cabeca_camera_mesa)
                    .after(placar_tv::marcar_telas_tv_mesa),
                audio_sorteio::atualizar_audio_sorteio.after(teclas),
                capturar_e_sair,
            ),
        )
        .add_systems(
            Update,
            (
                graficos_ui::classificar_malhas_tema,
                graficos_ui::executar_stress_graficos,
                graficos_ui::interagir_painel_graficos.after(teclas),
                graficos_ui::atualizar_textos_painel_graficos
                    .after(graficos_ui::interagir_painel_graficos)
                    .after(graficos_ui::executar_stress_graficos),
                graficos_ui::aplicar_config_grafica
                    .after(graficos_ui::interagir_painel_graficos)
                    .after(graficos_ui::executar_stress_graficos)
                    .after(graficos_ui::classificar_malhas_tema),
                graficos_ui::aplicar_modo_cenario
                    .after(graficos_ui::aplicar_config_grafica),
                graficos_ui::sincronizar_ibl_cameras.after(graficos_ui::aplicar_config_grafica),
            ),
        )
        .insert_resource(painel_local_inicial)
        .insert_resource(painel_atalhos_inicial)
        .add_systems(
            Update,
            (
                painel_local::interagir_painel_local.after(teclas),
                painel_local::buscar_ao_digitar.after(painel_local::interagir_painel_local),
                painel_local::atualizar_painel_local.after(painel_local::buscar_ao_digitar),
                atalhos::interagir_painel_atalhos.after(teclas),
                interagir_botoes_painel_topo.after(teclas),
            ),
        )
        .add_systems(
            Update,
            (
                multi_globo::marcar_podio_escalavel,
                multi_globo::interagir_ui_multi_globo.after(teclas),
                sincronizar_cena_multi_globo
                    .after(teclas)
                    .after(multi_globo::interagir_ui_multi_globo)
                    .after(multi_globo::marcar_podio_escalavel),
                multi_globo::atualizar_barra_e_cards_multi_globo
                    .after(teclas)
                    .after(multi_globo::interagir_ui_multi_globo)
                    .after(placar_tv::atualizar_barra_placar_tv),
                multi_globo::atualizar_bolas_e_destaques_multi_globo
                    .after(placar_tv::atualizar_barra_placar_tv)
                    .after(multi_globo::atualizar_barra_e_cards_multi_globo),
            ),
        )
        .run();
}

/// Limita o salto máximo de tempo virtual por frame a 1/30 s (máx. 8 passos fixos a 240 Hz),
/// impedindo espiral da morte do `FixedUpdate` quando há um pico pontual de GPU ou SO.
fn configurar_relogio(mut tempo_virtual: ResMut<Time<Virtual>>) {
    tempo_virtual.set_max_delta(Duration::from_secs_f32(1.0 / 30.0));
}

fn spawn_entidades_globo(
    commands: &mut Commands,
    recursos: &RecursosVisuaisGlobo,
    idx: usize,
    inst: &InstanciaGlobo,
) {
    commands.spawn((
        WorldAssetRoot(recursos.cena_globo.clone()),
        Transform::from_xyz(inst.deslocamento_x, 0.0, 0.0),
        multi_globo::RaizGlobo3d { indice: idx },
    ));
    let desloc = Vec3::X * inst.deslocamento_x;
    for (k, (pos, rot)) in inst.anterior.iter().enumerate() {
        let Some(mat) = recursos.materiais_bolas.get(k) else {
            continue;
        };
        commands.spawn((
            Mesh3d(recursos.malha_bola.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(*pos + desloc).with_rotation(*rot),
            BolaVisual { globo: idx, indice: k },
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn montar_cena(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut imagens: ResMut<Assets<Image>>,
    estado: Res<EstadoSorteio>,
    localidade_estado: Res<localidade::EstadoLocalidadeSorteio>,
    config_grafica: Res<graficos_ui::ConfigGrafica>,
    foco: Option<Res<FocoInicial>>,
    audio_mudo: Option<Res<AudioInicialMudo>>,
) {
    let globo0 = estado.globo_principal();
    let centro = vec3(globo0.config.centro());
    let cena_globo: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(MODELO_GLOBO));

    // Sala compacta de estúdio/palco de TV em glTF 2.0 portátil (pódio encostado em Y = 0,000 m).
    commands.spawn((
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(MODELO_ESTUDIO))),
        Transform::IDENTITY,
        Visibility::Inherited,
        graficos_ui::RaizEstudioTv,
    ));

    // Piso simples fosco do modelo anterior (5420f2a), visível apenas quando `Cenário = Só Chão (Antes)`.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 8.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.32, 0.36),
            perceptual_roughness: 0.90,
            ..default()
        })),
        Transform::from_xyz(0.0, -0.02, 0.0),
        Visibility::Hidden,
        graficos_ui::PisoSimplesAntes,
    ));

    // Par de DirectionalLight simples do modelo anterior (5420f2a), ativas apenas em `Só Chão (Antes)`.
    commands.spawn((
        DirectionalLight {
            illuminance: 0.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-3.0, 5.0, 4.0).looking_at(Vec3::new(0.0, centro.y, centro.z), Vec3::Y),
        Visibility::Hidden,
        graficos_ui::LuzDirecionalAntes { chave: true },
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 0.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.0, 4.0, -2.0).looking_at(Vec3::new(0.0, centro.y, centro.z), Vec3::Y),
        Visibility::Hidden,
        graficos_ui::LuzDirecionalAntes { chave: false },
    ));

    // Cores por final e seis marcações de dado em borracha natural maciça fosca-aveludada (compartilhadas entre 1..6 globos).
    let raio = globo0.scene.balls.first().map_or(0.025, |b| b.profile.radius) as f32;
    let malha_bola = meshes.add(Sphere::new(raio).mesh().uv(40, 24));
    let mut materiais_bolas = Vec::with_capacity(globo0.scene.balls.len());
    for k in 0..globo0.scene.balls.len() {
        let final_numero = ((k + 1) % 10).to_string();
        let cor = globo0
            .config
            .bolas
            .cores_por_final
            .get(&final_numero)
            .copied()
            .unwrap_or([0.93, 0.90, 0.82]);
        let cor_bola = materials.add(StandardMaterial {
            base_color_texture: Some(imagens.add(textura_bola(k + 1, cor))),
            perceptual_roughness: 0.74,
            reflectance: 0.22,
            ..default()
        });
        materiais_bolas.push(cor_bola);
    }
    let recursos = RecursosVisuaisGlobo {
        cena_globo,
        malha_bola,
        materiais_bolas,
    };
    for (idx, inst) in estado.globos.iter().enumerate() {
        spawn_entidades_globo(&mut commands, &recursos, idx, inst);
    }
    commands.insert_resource(recursos);

    // Iluminação completa de palco de TV controlada pelo painel `[G]` (SpotLights + VolumetricLight + RectLights + PointLights + FogVolume).
    graficos_ui::montar_luzes_estudio(&mut commands, centro);
    let cubemap_ibl = imagens.add(carregar_cubemap_estudio_hdr(ARQUIVO_ESTUDIO_IBL));
    commands.insert_resource(graficos_ui::MapaAmbienteEstudio(cubemap_ibl.clone()));
    let (alvo, yaw, pitch, distancia) = if estado.globos.len() > 1 {
        multi_globo::enquadramento_camera_para_globos(estado.globos.len())
    } else {
        match foco.as_deref() {
            Some(FocoInicial { preset: 2, distancia }) => (Vec3::new(0.0, 0.80, 0.14), 1.48, 0.06, distancia.unwrap_or(0.72)),
            Some(FocoInicial { preset: 3, distancia }) => (Vec3::new(0.0, 1.05, 0.05), 0.0, 0.04, distancia.unwrap_or(2.10)),
            Some(FocoInicial { preset: 4, distancia }) => (Vec3::new(0.0, 1.12, -0.30), -0.26, 0.10, distancia.unwrap_or(3.85)),
            Some(FocoInicial { distancia, .. }) => (Vec3::new(0.0, 0.98, 0.05), -0.38, 0.10, distancia.unwrap_or(2.15)),
            None => (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15),
        }
    };
    let fov_inicial = multi_globo::fov_vertical_para_globos(estado.globos.len()).to_radians();
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: fov_inicial,
            ..default()
        }),
        IsDefaultUiCamera,
        graficos_ui::CameraPrincipalSorteio,
        Hdr,
        Tonemapping::AcesFitted,
        Bloom {
            intensity: 0.14,
            low_frequency_boost: 0.50,
            prefilter: BloomPrefilter {
                threshold: 1.10,
                threshold_softness: 0.40,
            },
            ..default()
        },
        Msaa::Off,
        GeneratedEnvironmentMapLight {
            environment_map: cubemap_ibl.clone(),
            intensity: config_grafica.ibl_intensidade,
            ..default()
        },
        OrbitaGlobo {
            yaw,
            pitch,
            distancia,
            alvo,
        },
        Transform::default(),
    ));
    let fonte_hud = asset_server.load("fonts/NotoSans-Regular.ttf");

    // 1. Barra superior pública compacta e centralizada (nunca encosta nos painéis laterais)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BarraSuperiorPublica,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node {
                    height: Val::Px(36.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(0.0)),
                    column_gap: Val::Px(10.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.06, 0.11, 0.86)),
                BorderColor::all(Color::srgba(0.86, 0.72, 0.44, 0.42)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    Text::new("SORTEIO · STRESA"),
                    TextFont {
                        font: fonte_hud.clone().into(),
                        font_size: 12.2.into(),
                        ..default()
                    },
                    TextColor(Color::srgb(0.94, 0.96, 1.0)),
                ));
                for (botao, rotulo) in [
                    (BotaoPainelTopo::Atalhos, "Atalhos [K]"),
                    (BotaoPainelTopo::Graficos, "Gráficos [G]"),
                    (BotaoPainelTopo::Info, "Info [I]"),
                ] {
                    pill.spawn((
                        Node {
                            height: Val::Px(24.0),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.18, 0.22, 0.30)),
                        BorderColor::all(Color::srgba(0.95, 0.82, 0.56, 0.30)),
                        Hovered::default(),
                        botao,
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(rotulo),
                            TextFont {
                                font: fonte_hud.clone().into(),
                                font_size: 11.8.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(0.98, 0.99, 1.0)),
                        ));
                    });
                }

                // Separador sutil + botão clicável dedicado para ativar/desativar somente a música (`[M]`).
                pill.spawn((
                    Node {
                        width: Val::Px(1.0),
                        height: Val::Px(18.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.86, 0.72, 0.44, 0.40)),
                ));

                let musica_inicial = !audio_mudo.as_deref().is_some_and(|m| m.0);
                let cor_btn_musica = if musica_inicial {
                    Color::srgb(0.88, 0.44, 0.12)
                } else {
                    Color::srgb(0.18, 0.22, 0.30)
                };
                pill.spawn((
                    Node {
                        height: Val::Px(24.0),
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(cor_btn_musica),
                    BorderColor::all(Color::srgba(0.95, 0.82, 0.56, 0.45)),
                    Hovered::default(),
                    BotaoMusicaTopo,
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(if musica_inicial { "Música [M]: ON" } else { "Música [M]: OFF" }),
                        TextFont {
                            font: fonte_hud.clone().into(),
                            font_size: 11.8.into(),
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.99, 1.0)),
                        TextoBotaoMusicaTopo,
                    ));
                });

                pill.spawn((
                    Node {
                        width: Val::Px(1.0),
                        height: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.86, 0.72, 0.44, 0.40)),
                ));

                pill.spawn((
                    Node {
                        height: Val::Px(24.0),
                        padding: UiRect::new(Val::Px(10.0), Val::Px(3.0), Val::Px(0.0), Val::Px(0.0)),
                        column_gap: Val::Px(6.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.14, 0.28, 0.44)),
                    BorderColor::all(Color::srgba(0.55, 0.80, 0.98, 0.45)),
                    Hovered::default(),
                    BotaoLocalTopo,
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new(localidade_estado.rotulo_pilula_topo()),
                        TextFont {
                            font: fonte_hud.clone().into(),
                            font_size: 11.8.into(),
                            ..default()
                        },
                        TextColor(Color::srgb(0.96, 0.98, 1.0)),
                        TextoBotaoLocalTopo,
                    ));
                    let (texto_selo, cor_selo) = localidade_estado.selo_origem();
                    btn.spawn((
                        Node {
                            height: Val::Px(18.0),
                            padding: UiRect::axes(Val::Px(6.0), Val::Px(0.0)),
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(cor_do_selo(cor_selo)),
                        SeloOrigemTopo,
                    ))
                    .with_children(|selo| {
                        selo.spawn((
                            Text::new(texto_selo),
                            TextFont {
                                font: fonte_hud.clone().into(),
                                font_size: 10.8.into(),
                                ..default()
                            },
                            TextColor(Color::srgb(0.98, 0.99, 1.0)),
                            TextoSeloOrigemTopo,
                        ));
                    });
                });
            });
        });

    painel_local::spawn_painel_local(&mut commands, &fonte_hud, &localidade_estado.catalogo().paises());
    atalhos::spawn_painel_atalhos(&mut commands, &fonte_hud);

    // 2. Cartão de informações técnicas (`[I]`, oculto por padrão)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                left: Val::Px(318.0),
                width: Val::Px(404.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.11, 0.90)),
            BorderColor::all(Color::srgba(0.32, 0.44, 0.62, 0.48)),
            Visibility::Hidden,
            HudInfoTecnica,
        ))
        .with_children(|pai| {
            pai.spawn((
                Text::new(""),
                TextFont {
                    font: fonte_hud.clone().into(),
                    font_size: 12.5.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.95, 1.0)),
                HudInfoTecnicaTexto,
            ));
        });

    // 3. Cartão compacto de desempenho (`[F]` / `[F9]`, acima do monitor `CAM 2` sem colisão)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                right: Val::Px(16.0),
                width: Val::Px(320.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                border_radius: BorderRadius::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.06, 0.11, 0.86)),
            BorderColor::all(Color::srgba(0.30, 0.42, 0.60, 0.45)),
            HudDesempenho,
        ))
        .with_children(|pai| {
            pai.spawn((
                Text::new(""),
                TextFont {
                    font: fonte_hud.clone().into(),
                    font_size: 12.5.into(),
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.96, 1.0)),
                HudDesempenhoTexto,
            ));
        });
    let slots_vazios = placar_tv::montar_placar_tv(
        &mut commands,
        &mut imagens,
        &mut materials,
        fonte_hud.clone(),
        cubemap_ibl,
        true,
    );
    multi_globo::montar_ui_multi_globo(&mut commands, fonte_hud.clone(), slots_vazios);
    graficos_ui::montar_painel_graficos(&mut commands, fonte_hud, &config_grafica);
    audio_sorteio::montar_audio_sorteio(&mut commands, &asset_server, audio_mudo.is_some_and(|m| m.0));
}

/// Sincroniza entidades 3D (`RaizGlobo3d` + 60 `BolaVisual`), largura do pódio e enquadramento da câmera
/// sempre que o usuário adiciona ou remove globos (`1..=6`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sincronizar_cena_multi_globo(
    mut commands: Commands,
    mut estado: ResMut<EstadoSorteio>,
    mut config_grafica: ResMut<graficos_ui::ConfigGrafica>,
    recursos: Option<Res<RecursosVisuaisGlobo>>,
    mut q_raizes: Query<(Entity, &multi_globo::RaizGlobo3d, &mut Transform), (Without<multi_globo::PodioEstudioEscalavel>, Without<OrbitaGlobo>)>,
    q_bolas: Query<(Entity, &BolaVisual)>,
    mut q_podio: Query<&mut Transform, (With<multi_globo::PodioEstudioEscalavel>, Without<multi_globo::RaizGlobo3d>, Without<OrbitaGlobo>)>,
    mut q_cam: Query<(&mut OrbitaGlobo, &mut Projection), With<graficos_ui::CameraPrincipalSorteio>>,
) {
    let Some(recursos) = recursos else {
        return;
    };
    let n = estado.globos.len();

    // 1. Verifica quais índices 0..n já possuem cena 3D e remove excedentes (>= n)
    let mut presentes = [false; multi_globo::MAX_GLOBOS];
    for (ent, raiz, mut tf) in &mut q_raizes {
        if raiz.indice < n {
            presentes[raiz.indice] = true;
            tf.translation.x = estado.globos[raiz.indice].deslocamento_x;
        } else {
            commands.entity(ent).despawn();
        }
    }
    for (ent, bola) in &q_bolas {
        if bola.globo >= n {
            commands.entity(ent).despawn();
        }
    }

    let mut spawnou = false;
    for (idx, inst) in estado.globos.iter().enumerate() {
        if !presentes[idx] {
            spawn_entidades_globo(&mut commands, &recursos, idx, inst);
            spawnou = true;
        }
    }
    if spawnou {
        config_grafica.sujo = true;
    }

    // 2. Alonga suavemente o pódio do estúdio em X para apoiar todos os 1..6 globos sem flutuar
    let sx = multi_globo::escala_x_podio(n);
    for mut tf in &mut q_podio {
        tf.scale.x = sx;
    }

    // 3. Reenquadra câmera e FOV automaticamente quando a quantidade de globos muda
    if estado.reframe_pendente {
        estado.reframe_pendente = false;
        let (alvo, yaw, pitch, distancia) = multi_globo::enquadramento_camera_para_globos(n);
        let fov = multi_globo::fov_vertical_para_globos(n).to_radians();
        if let Ok((mut orbita, mut proj)) = q_cam.single_mut() {
            orbita.alvo = alvo;
            orbita.yaw = yaw;
            orbita.pitch = pitch;
            orbita.distancia = distancia;
            if let Projection::Perspective(ref mut p) = *proj {
                p.fov = fov;
            }
        }
    }
}

/// Passo fixo de 240 Hz em 4 subpassos (paralelizado via `ComputeTaskPool` para 2..6 globos).
fn passo_fixo(time: Res<Time<Fixed>>, mut estado: ResMut<EstadoSorteio>) {
    use crate::physics::sorteio::EstadoSorteio as Fase;
    let estado = &mut *estado;
    for inst in &mut estado.globos {
        inst.anterior.clear();
        for b in &inst.globo.scene.balls {
            inst.anterior.push((vec3(b.kin.pos), quat(b.kin.rot)));
        }
        inst.angulos_anteriores = (inst.globo.angulo_roda(), inst.globo.angulo_agitador());
    }
    if estado.pausado {
        return;
    }
    // Passo sempre do mesmo tamanho: a câmera lenta só muda quantos passos rodam por segundo.
    let dt_base = time.delta_secs_f64();
    let inicio = Instant::now();
    if estado.globos.len() == 1 {
        let inst = &mut estado.globos[0];
        let subpassos = inst.globo.config.simulacao.subpassos.max(1);
        let dt = dt_base / subpassos as f64;
        for _ in 0..subpassos {
            inst.globo.passo(dt);
        }
    } else {
        bevy::tasks::ComputeTaskPool::get().scope(|s| {
            for inst in &mut estado.globos {
                s.spawn(async move {
                    let subpassos = inst.globo.config.simulacao.subpassos.max(1);
                    let dt = dt_base / subpassos as f64;
                    for _ in 0..subpassos {
                        inst.globo.passo(dt);
                    }
                });
            }
        });
    }
    let cpu_ms = inicio.elapsed().as_secs_f32() * 1e3;
    estado.perf.registrar_passo_fixo(cpu_ms);

    // Registra sorteios concluídos na auditoria de aleatoriedade (1× por conclusão)
    let mut concluidos = Vec::new();
    for inst in &mut estado.globos {
        if !inst.concluido_registrado && inst.globo.estado() == Some(Fase::Finished) {
            inst.concluido_registrado = true;
            concluidos.push(inst.globo.numeros_sorteados());
        }
    }
    for nums in concluidos {
        estado.auditoria.registrar_jogo_concluido(nums);
    }
}

/// Enquanto um campo de texto tem o foco, as teclas digitadas não acionam atalhos do jogo.
fn sem_texto_em_foco(foco: Res<InputFocus>, campos: Query<(), With<TextInput>>) -> bool {
    foco.get().is_none_or(|e| !campos.contains(e))
}

/// A câmera lenta desacelera o relógio virtual: o `FixedUpdate` roda menos passos por segundo,
/// todos de 1/240 s, e a mesma semente segue dando o mesmo sorteio em qualquer velocidade.
fn alternar_camera_lenta(estado: &mut EstadoSorteio, tempo_virtual: &mut Time<Virtual>) {
    estado.escala_tempo = crate::toggle_slow_motion(estado.escala_tempo);
    tempo_virtual.set_relative_speed_f64(estado.escala_tempo);
}

#[allow(clippy::too_many_arguments)]
fn teclas(
    keys: Res<ButtonInput<KeyCode>>,
    mut estado: ResMut<EstadoSorteio>,
    mut localidade_estado: ResMut<localidade::EstadoLocalidadeSorteio>,
    mut placar: ResMut<placar_tv::EstadoPlacarTv>,
    mut audio: ResMut<audio_sorteio::EstadoAudioSorteio>,
    mut graficos: ResMut<graficos_ui::ConfigGrafica>,
    mut tempo_virtual: ResMut<Time<Virtual>>,
    mut painel_local: ResMut<painel_local::PainelLocal>,
    mut painel_atalhos: ResMut<atalhos::PainelAtalhos>,
) {
    if keys.just_pressed(KeyCode::Space) {
        estado.iniciar_todos_globos();
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        estado.alterar_quantidade_globos(1);
    }
    if keys.just_pressed(KeyCode::KeyE) {
        estado.alterar_quantidade_globos(-1);
    }
    // Teclas `1..6`: disparam/reiniciam cada globo de forma independente
    for (idx, tecla) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
    ]
    .into_iter()
    .enumerate()
    {
        if keys.just_pressed(tecla) {
            estado.disparar_globo_individual(idx);
        }
    }
    if keys.just_pressed(KeyCode::KeyP) {
        estado.pausado = !estado.pausado;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        alternar_camera_lenta(&mut estado, &mut tempo_virtual);
    }
    if keys.just_pressed(KeyCode::KeyB) {
        placar.visivel = !placar.visivel;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        placar.preview_camera = !placar.preview_camera;
    }
    if keys.just_pressed(KeyCode::KeyG) {
        graficos.painel_visivel = !graficos.painel_visivel;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        graficos.alternar_tema();
    }
    if keys.just_pressed(KeyCode::KeyM) {
        audio.ctrl.alternar_musica();
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        audio.ctrl.ajustar_volume(-audio_sorteio::PASSO_VOLUME);
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        audio.ctrl.ajustar_volume(audio_sorteio::PASSO_VOLUME);
    }
    if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F10) {
        estado.ocultar_toda_ui = !estado.ocultar_toda_ui;
        estado.perf.texto_sujo = true;
    }
    if keys.just_pressed(KeyCode::KeyI) {
        estado.mostrar_info = !estado.mostrar_info;
    }
    if keys.just_pressed(KeyCode::KeyF) || keys.just_pressed(KeyCode::F9) {
        estado.mostrar_perf = !estado.mostrar_perf;
        estado.perf.texto_sujo = true;
    }
    if keys.just_pressed(KeyCode::F8) {
        estado.mostrar_colisores = !estado.mostrar_colisores;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        estado.reiniciar_todos_globos();
    }
    if keys.just_pressed(KeyCode::KeyL) {
        if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
            if estado.sorteio_em_andamento() {
                let atual = localidade_estado.localidade.cidade.clone();
                let sorteada = localidade_estado.catalogo().sortear_cidade_brasileira(Some(&atual));
                painel_local.abrir_com_escolha_bloqueada(sorteada);
                painel_atalhos.visivel = false;
            } else {
                localidade_estado.sortear_nova_cidade_brasileira();
            }
        } else {
            painel_local.alternar();
            painel_atalhos.visivel = false;
        }
    }
    if keys.just_pressed(KeyCode::KeyK) {
        painel_atalhos.visivel = !painel_atalhos.visivel;
        painel_local.visivel = false;
    }
    // Ajuste fino de RPM em teclas dedicadas (aplicado a todos os globos ativos)
    let mut mudou = false;
    for (tecla, calota, agitador) in [
        (KeyCode::BracketLeft, -PASSO_RPM, 0.0),
        (KeyCode::BracketRight, PASSO_RPM, 0.0),
        (KeyCode::Semicolon, 0.0, -PASSO_RPM),
        (KeyCode::Quote, 0.0, PASSO_RPM),
    ] {
        if keys.just_pressed(tecla) {
            estado.rpm_calota = (estado.rpm_calota + calota).clamp(0.0, 120.0);
            estado.rpm_agitador = (estado.rpm_agitador + agitador).clamp(0.0, 120.0);
            mudou = true;
        }
    }
    if mudou {
        let (c, a) = (estado.rpm_calota, estado.rpm_agitador);
        for inst in &mut estado.globos {
            inst.globo.definir_rpm(c, a);
        }
    }
}

/// Sobe a cadeia `ChildOf` até encontrar o ancestral `RaizGlobo3d`, identificando a qual globo
/// (`0..6`) pertence qualquer sub-malha carregada de `globo_stresa_th.glb`.
fn encontrar_globo_id(
    mut ent: Entity,
    pais: &Query<&ChildOf>,
    raizes: &Query<&multi_globo::RaizGlobo3d>,
) -> Option<usize> {
    for _ in 0..16 {
        if let Ok(r) = raizes.get(ent) {
            return Some(r.indice);
        }
        let Ok(p) = pais.get(ent) else {
            return None;
        };
        ent = p.parent();
    }
    None
}

/// Marca, uma vez, os nós de cada globo que giram com os rotores (pelos nomes do glTF + `GloboId`).
fn marcar_pecas_do_modelo(
    mut commands: Commands,
    nos: Query<(Entity, &Name), Without<PecaGiratoria>>,
    pais: Query<&ChildOf>,
    raizes: Query<&multi_globo::RaizGlobo3d>,
) {
    for (entidade, nome) in &nos {
        let peca = match nome.as_str() {
            "roda_de_pas" => PecaGiratoria::Calota,
            "agitador" => PecaGiratoria::Agitador,
            _ => continue,
        };
        if let Some(id) = encontrar_globo_id(entidade, &pais, &raizes) {
            commands.entity(entidade).insert((peca, multi_globo::GloboId(id)));
        }
    }
}

fn marcar_pecas_moveis(
    mut commands: Commands,
    nos: Query<(Entity, &Name, &Transform, Option<&GltfExtras>), Without<PecaMovel>>,
    pais: Query<&ChildOf>,
    raizes: Query<&multi_globo::RaizGlobo3d>,
) {
    for (entidade, nome, transform, extras) in &nos {
        let tipo = match nome.as_str() {
            "travas" => TipoPecaMovel::Travas,
            "catraca_rotativa" => TipoPecaMovel::CatracaRotativa,
            "pino_trava" => TipoPecaMovel::PinoTrava,
            "pistao_catraca_corpo" => TipoPecaMovel::PistaoCorpo,
            "pistao_catraca_haste" => TipoPecaMovel::PistaoHaste,
            "pistao_catraca_mola" => TipoPecaMovel::PistaoMola,
            _ => continue,
        };
        let Some(id) = encontrar_globo_id(entidade, &pais, &raizes) else {
            continue;
        };
        let mut no = commands.entity(entidade);
        no.insert((
            PecaMovel { origem: transform.translation, rotacao: transform.rotation, tipo },
            multi_globo::GloboId(id),
        ));
        if matches!(tipo, TipoPecaMovel::PistaoMola) {
            let repouso = extras
                .and_then(|e| serde_json::from_str::<serde_json::Value>(&e.value).ok())
                .and_then(|v| v["comprimento_repouso_m"].as_f64());
            match repouso {
                Some(m) if m > 0.0 => {
                    no.insert(RepousoMolaPistao(m as f32));
                }
                _ => warn!("pistao_catraca_mola sem comprimento_repouso_m nos extras do glTF: a mola fica parada"),
            }
        }
    }
}

fn mover_pecas(
    estado: Res<EstadoSorteio>,
    mut pecas: Query<(&PecaMovel, &multi_globo::GloboId, &mut Transform, Option<&RepousoMolaPistao>)>,
) {
    let mut pistoes: HashMap<usize, PartesPistao> = HashMap::new();
    for (peca, gid, _, repouso) in pecas.iter() {
        let partes = pistoes.entry(gid.0).or_default();
        match peca.tipo {
            TipoPecaMovel::CatracaRotativa => partes.pivo_catraca = Some(peca.origem),
            TipoPecaMovel::PistaoCorpo => partes.ancora = Some(peca.origem),
            TipoPecaMovel::PistaoHaste => partes.pino_fechado = Some(peca.origem),
            TipoPecaMovel::PistaoMola => partes.mola = repouso.map(|r| (peca.origem, r.0)),
            _ => {}
        }
    }
    for (peca, gid, mut transform, _) in &mut pecas {
        let Some(inst) = estado.globos.get(gid.0) else {
            continue;
        };
        let pose = || {
            pistoes.get(&gid.0).and_then(PartesPistao::geometria).map(|g| pose_do_pistao(&g, inst.globo.angulo_catraca() as f32))
        };
        match peca.tipo {
            TipoPecaMovel::Travas => {
                // Os pinos recolhem para dentro das cabeças fixas atrás dos tubos (-Z no glTF).
                let deslocamento = if inst.globo.travas_abertas() { -CURSO_PINOS_TRAVA_M } else { 0.0 };
                transform.translation = peca.origem + Vec3::Z * deslocamento;
            }
            TipoPecaMovel::CatracaRotativa => {
                transform.rotation = Quat::from_rotation_x(inst.globo.angulo_catraca() as f32);
            }
            TipoPecaMovel::PinoTrava => {
                let curso = inst.globo.config.captura.calha.curso_pino_m as f32;
                let frac = (inst.globo.deslocamento_pino_trava()
                    / inst.globo.config.captura.calha.curso_pino_m)
                    .clamp(-1.0, 0.0);
                let (escala, deslocamento) = transformacao_do_pino(peca.origem.y, inst.globo.config.captura.calha.y_pino_topo_m);
                transform.scale.y = escala;
                transform.translation = peca.origem + Vec3::Y * (deslocamento + frac as f32 * curso);
            }
            TipoPecaMovel::PistaoCorpo => {
                if let Some(p) = pose() {
                    transform.rotation = p.giro * peca.rotacao;
                }
            }
            TipoPecaMovel::PistaoHaste => {
                if let Some(p) = pose() {
                    transform.translation = p.pino;
                    transform.rotation = p.giro * peca.rotacao;
                }
            }
            TipoPecaMovel::PistaoMola => {
                if let Some(p) = pose() {
                    transform.translation = p.origem_mola;
                    transform.rotation = p.giro * peca.rotacao;
                    // A malha da mola corre ao longo de +Y local (o +Z do Blender).
                    transform.scale = Vec3::new(1.0, p.escala_mola, 1.0);
                }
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

fn girar_pecas(
    time: Res<Time<Fixed>>,
    estado: Res<EstadoSorteio>,
    mut pecas: Query<(&PecaGiratoria, &multi_globo::GloboId, &mut Transform)>,
) {
    let alfa = time.overstep_fraction_f64();
    for (peca, gid, mut transform) in &mut pecas {
        let Some(inst) = estado.globos.get(gid.0) else {
            continue;
        };
        let angulo = match peca {
            PecaGiratoria::Calota => {
                interpolar_angulo(inst.angulos_anteriores.0, inst.globo.angulo_roda(), alfa)
            }
            PecaGiratoria::Agitador => {
                interpolar_angulo(inst.angulos_anteriores.1, inst.globo.angulo_agitador(), alfa)
            }
        };
        transform.rotation = Quat::from_rotation_z(angulo);
    }
}

fn desenhar_bolas(
    time: Res<Time<Fixed>>,
    estado: Res<EstadoSorteio>,
    mut bolas: Query<(&BolaVisual, &mut Transform)>,
) {
    let alfa = time.overstep_fraction_f64() as f32;
    for (bola, mut transform) in &mut bolas {
        let Some(inst) = estado.globos.get(bola.globo) else {
            continue;
        };
        let (Some(b), Some((pos0, rot0))) = (inst.globo.scene.balls.get(bola.indice), inst.anterior.get(bola.indice)) else {
            continue;
        };
        transform.translation = pos0.lerp(vec3(b.kin.pos), alfa) + Vec3::X * inst.deslocamento_x;
        transform.rotation = rot0.slerp(quat(b.kin.rot), alfa);
    }
}

#[allow(clippy::too_many_arguments)]
fn orbitar_camera(
    // Relógio real: a câmera não desacelera junto com a câmera lenta da física.
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    movimento: Res<AccumulatedMouseMotion>,
    roda: Res<AccumulatedMouseScroll>,
    estado: Res<EstadoSorteio>,
    graficos: Res<graficos_ui::ConfigGrafica>,
    mut cameras: Query<(&mut OrbitaGlobo, &mut Transform)>,
    painel_local: Res<painel_local::PainelLocal>,
) {
    let Ok((mut orbita, mut transform)) = cameras.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    // Presets de foco de câmera (`F1..F4` exclusivos — `[F]` alterna o cartão de FPS)
    if keys.just_pressed(KeyCode::F1) {
        orbita.alvo = Vec3::new(0.0, 0.98, 0.05);
        orbita.yaw = -0.35;
        orbita.pitch = 0.10;
        orbita.distancia = 2.15;
    }
    if keys.just_pressed(KeyCode::F2) {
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
    if keys.just_pressed(KeyCode::F4) {
        let (alvo, yaw, pitch, dist) = if estado.globos.len() > 1 {
            multi_globo::enquadramento_camera_para_globos(estado.globos.len())
        } else {
            (Vec3::new(0.0, 1.12, -0.30), -0.26, 0.10, 3.85)
        };
        orbita.alvo = alvo;
        orbita.yaw = yaw;
        orbita.pitch = pitch;
        orbita.distancia = dist;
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

    if roda.delta.y != 0.0 && !graficos.mouse_sobre_painel && !painel_local.mouse_sobre {
        orbita.distancia = (orbita.distancia * (1.0 - 0.1 * roda.delta.y)).clamp(0.40, 5.65);
    }
    let direcao = Vec3::new(
        orbita.yaw.sin() * orbita.pitch.cos(),
        orbita.pitch.sin(),
        orbita.yaw.cos() * orbita.pitch.cos(),
    );
    // Mantém a câmera dentro do estúdio compacto (raio útil 5,65 m dentro da parede de 6,10 m).
    let mut pos = orbita.alvo + direcao * orbita.distancia;
    let raio_xz = pos.x.hypot(pos.z);
    if raio_xz > 5.65 {
        let escala = 5.65 / raio_xz;
        pos.x *= escala;
        pos.z *= escala;
    }
    pos.y = pos.y.clamp(0.08, 3.65);
    *transform = Transform::from_translation(pos).looking_at(orbita.alvo, Vec3::Y);
}

fn atualizar_metricas_frame(time_real: Res<Time<Real>>, mut estado: ResMut<EstadoSorteio>) {
    estado.perf.registrar_frame(time_real.delta_secs_f64());
}

#[allow(clippy::type_complexity)]
fn atualizar_hud(
    estado: Res<EstadoSorteio>,
    localidade_estado: Res<localidade::EstadoLocalidadeSorteio>,
    audio: Res<audio_sorteio::EstadoAudioSorteio>,
    graficos: Res<graficos_ui::ConfigGrafica>,
    mut barra_topo: Query<&mut Visibility, (With<BarraSuperiorPublica>, Without<HudInfoTecnica>)>,
    mut card_info: Query<(&mut Visibility, &mut Node), (With<HudInfoTecnica>, Without<BarraSuperiorPublica>)>,
    mut txt_info: Query<&mut Text, With<HudInfoTecnicaTexto>>,
) {
    let vis_topo = if !estado.ocultar_toda_ui {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if let Ok(mut vis) = barra_topo.single_mut()
        && *vis != vis_topo
    {
        *vis = vis_topo;
    }
    let mostrar_info = !estado.ocultar_toda_ui && estado.mostrar_info;
    let vis_info = if mostrar_info {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if let Ok((mut vis, mut node)) = card_info.single_mut() {
        if *vis != vis_info {
            *vis = vis_info;
        }
        if mostrar_info {
            // Reposiciona automaticamente à direita do painel `[G]` se aberto, ou à esquerda se fechado.
            let left = Val::Px(if graficos.painel_visivel { 318.0 } else { 16.0 });
            if node.left != left {
                node.left = left;
            }
        }
    }
    if !mostrar_info {
        return;
    }
    let Ok(mut texto) = txt_info.single_mut() else {
        return;
    };
    let globo0 = estado.globo_principal();
    let t = globo0.telemetria();
    let passo_ms = 1e3 / FIXED_HZ;
    let velocidade = if estado.pausado {
        "pausado".to_string()
    } else if estado.escala_tempo < 1.0 - 1e-9 {
        format!("câmera lenta {:.2}×", estado.escala_tempo)
    } else {
        "tempo real".to_string()
    };
    let total_bolas: usize = estado.globos.iter().map(|g| g.globo.scene.balls.len()).sum();
    let params_amb = calcular_parametros_ambientais(&estado.ambiente_atual, estado.modo_fisica);
    **texto = format!(
        "INFO TÉCNICA [I]\n\
         Globos: {} / {} ({total_bolas} bolas) · Estado G1: {} ({velocidade})\n\
         Local: {} ({:.0} m) · {} · {}\n\
         Clima: {:.1}°C · {:.1} hPa · {:.0}% RH · poeira {:.0}/{:.0} µg/m³\n\
         Física local: g={:.4} m/s² · ρ={:.3} kg/m³ · e×{:.3} · μ×{:.3}\n\
         Rotores: roda {:.0} rpm · hastes {:.0} rpm\n\
         G1 acima centro: {:.0}% · energia: {:.3} J · semente {} ({})\n\
         Física: {:.2} / {:.2} ms · Áudio: {}",
        estado.globos.len(),
        multi_globo::MAX_GLOBOS,
        globo0.estado().map_or("aguardando", |e| e.rotulo()),
        estado.localidade_atual.rotulo_curto(),
        estado.ambiente_atual.altitude_m,
        estado.modo_fisica.rotulo(),
        localidade_estado.origem.rotulo(),
        estado.ambiente_atual.temperatura_c,
        estado.ambiente_atual.pressao_sup_hpa,
        estado.ambiente_atual.umidade_pct,
        estado.ambiente_atual.pm10_ug_m3,
        estado.ambiente_atual.poeira_ug_m3,
        -params_amb.env.gravity.y,
        params_amb.env.air_density,
        params_amb.cor_scale,
        params_amb.mu_scale,
        estado.rpm_calota,
        estado.rpm_agitador,
        100.0 * t.fracao_acima_do_centro,
        t.energia_cinetica_j,
        estado.globos[0].semente,
        estado.ultimo_hash_curto,
        estado.perf.cpu_media_ms,
        passo_ms,
        audio.ctrl.rotulo_hud(),
    );
}

/// Clique nos botões `Atalhos [K]`, `Gráficos [G]` e `Info [I]`; aceso enquanto o painel está aberto.
fn interagir_botoes_painel_topo(
    mouse: Res<ButtonInput<MouseButton>>,
    mut estado: ResMut<EstadoSorteio>,
    mut graficos: ResMut<graficos_ui::ConfigGrafica>,
    mut painel_atalhos: ResMut<atalhos::PainelAtalhos>,
    mut painel_local: ResMut<painel_local::PainelLocal>,
    mut q_btn: Query<(&Hovered, &BotaoPainelTopo, &mut BackgroundColor)>,
) {
    let clicou = !estado.ocultar_toda_ui && mouse.just_pressed(MouseButton::Left);
    for (hov, botao, mut bg) in &mut q_btn {
        if clicou && hov.get() {
            match botao {
                BotaoPainelTopo::Atalhos => {
                    painel_atalhos.visivel = !painel_atalhos.visivel;
                    painel_local.visivel = false;
                }
                BotaoPainelTopo::Graficos => graficos.painel_visivel = !graficos.painel_visivel,
                BotaoPainelTopo::Info => estado.mostrar_info = !estado.mostrar_info,
            }
        }
        let aberto = match botao {
            BotaoPainelTopo::Atalhos => painel_atalhos.visivel,
            BotaoPainelTopo::Graficos => graficos.painel_visivel,
            BotaoPainelTopo::Info => estado.mostrar_info,
        };
        let cor = match (aberto, hov.get()) {
            (true, true) => Color::srgb(0.98, 0.54, 0.18),
            (true, false) => Color::srgb(0.88, 0.44, 0.12),
            (false, true) => Color::srgb(0.28, 0.34, 0.44),
            (false, false) => Color::srgb(0.18, 0.22, 0.30),
        };
        if bg.0 != cor {
            bg.0 = cor;
        }
    }
}

fn interagir_botao_musica_topo(
    mouse: Res<ButtonInput<MouseButton>>,
    estado: Res<EstadoSorteio>,
    mut audio: ResMut<audio_sorteio::EstadoAudioSorteio>,
    mut q_btn: Query<(&Hovered, &mut BackgroundColor), With<BotaoMusicaTopo>>,
    mut q_txt: Query<&mut Text, With<TextoBotaoMusicaTopo>>,
) {
    let mut clicou = false;
    let mut hover = false;
    if !estado.ocultar_toda_ui
        && let Ok((hov, _)) = q_btn.single()
    {
        hover = hov.get();
        if hover && mouse.just_pressed(MouseButton::Left) {
            clicou = true;
        }
    }
    if clicou {
        audio.ctrl.alternar_musica();
    }

    let ativa = audio.ctrl.musica_tocando();
    let cor = if ativa {
        if hover {
            Color::srgb(0.98, 0.54, 0.18)
        } else {
            Color::srgb(0.88, 0.44, 0.12)
        }
    } else if hover {
        Color::srgb(0.28, 0.34, 0.44)
    } else {
        Color::srgb(0.18, 0.22, 0.30)
    };
    if let Ok((_, mut bg)) = q_btn.single_mut()
        && bg.0 != cor
    {
        bg.0 = cor;
    }
    let rotulo = if ativa { "Música [M]: ON" } else { "Música [M]: OFF" };
    if let Ok(mut txt) = q_txt.single_mut()
        && txt.as_str() != rotulo
    {
        **txt = rotulo.to_string();
    }
}

/// Aplica ao sorteio o que mudou na localidade, nunca no meio de um sorteio, e solta os globos que
/// esperavam o clima.
fn sincronizar_localidade(estado: &mut EstadoSorteio, localidade: &mut localidade::EstadoLocalidadeSorteio, dt: f64) {
    localidade.drenar_busca();
    if !estado.sorteio_em_andamento() {
        localidade.drenar_clima();
        if localidade.mudou_leitura {
            localidade.mudou_leitura = false;
            estado.sincronizar_ambiente_local(localidade.localidade.clone(), localidade.ambiente, localidade.modo_fisica);
        }
    }
    estado.clima_pronto = localidade.origem != localidade::OrigemLeitura::Carregando;
    if estado.avancar_espera_do_clima(dt) {
        localidade.desistir_da_consulta();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn atualizar_localidade_e_pilula_topo(
    tempo_real: Res<Time<Real>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut estado: ResMut<EstadoSorteio>,
    mut localidade_estado: ResMut<localidade::EstadoLocalidadeSorteio>,
    mut q_btn: Query<(&Hovered, &mut BackgroundColor), With<BotaoLocalTopo>>,
    mut q_txt: Query<&mut Text, (With<TextoBotaoLocalTopo>, Without<TextoSeloOrigemTopo>)>,
    mut q_selo: Query<&mut BackgroundColor, (With<SeloOrigemTopo>, Without<BotaoLocalTopo>)>,
    mut q_txt_selo: Query<&mut Text, (With<TextoSeloOrigemTopo>, Without<TextoBotaoLocalTopo>)>,
    mut painel_local: ResMut<painel_local::PainelLocal>,
    mut painel_atalhos: ResMut<atalhos::PainelAtalhos>,
) {
    let mut hover = false;
    let mut clicou = false;
    if !estado.ocultar_toda_ui
        && let Ok((hov, _)) = q_btn.single()
    {
        hover = hov.get();
        if hover && mouse.just_pressed(MouseButton::Left) {
            clicou = true;
        }
    }
    if clicou {
        painel_local.abrir();
        painel_atalhos.visivel = false;
    }

    sincronizar_localidade(&mut estado, &mut localidade_estado, tempo_real.delta_secs_f64());

    let cor = if hover {
        Color::srgb(0.20, 0.38, 0.58)
    } else {
        Color::srgb(0.14, 0.28, 0.44)
    };
    if let Ok((_, mut bg)) = q_btn.single_mut()
        && bg.0 != cor
    {
        bg.0 = cor;
    }
    let rotulo = localidade_estado.rotulo_pilula_topo();
    if let Ok(mut txt) = q_txt.single_mut()
        && txt.as_str() != rotulo
    {
        **txt = rotulo;
    }
    let (texto_selo, cor_selo) = localidade_estado.selo_origem();
    if let Ok(mut txt) = q_txt_selo.single_mut()
        && txt.as_str() != texto_selo
    {
        **txt = texto_selo;
    }
    if let Ok(mut bg) = q_selo.single_mut()
        && bg.0 != cor_do_selo(cor_selo)
    {
        bg.0 = cor_do_selo(cor_selo);
    }
}

fn atualizar_hud_desempenho(
    mut estado: ResMut<EstadoSorteio>,
    mut painel: Query<&mut Visibility, With<HudDesempenho>>,
    mut texto_q: Query<&mut Text, With<HudDesempenhoTexto>>,
) {
    let visivel = !estado.ocultar_toda_ui && estado.mostrar_perf;
    let vis_perf = if visivel { Visibility::Inherited } else { Visibility::Hidden };
    if let Ok(mut vis) = painel.single_mut()
        && *vis != vis_perf
    {
        *vis = vis_perf;
    }
    if !visivel || !estado.perf.texto_sujo {
        return;
    }
    estado.perf.texto_sujo = false;
    let Ok(mut texto) = texto_q.single_mut() else {
        return;
    };

    let passo_ms = 1e3 / FIXED_HZ as f32;
    let subpassos = estado.globo_principal().config.simulacao.subpassos.max(1);
    let total_bolas: usize = estado.globos.iter().map(|g| g.globo.scene.balls.len()).sum();
    let pares_contato: usize = estado
        .globos
        .iter()
        .map(|g| g.globo.scene.last_stats.pares_em_contato)
        .sum();
    let ilhas_ativas: usize = estado
        .globos
        .iter()
        .map(|g| {
            let s = g.globo.scene.last_stats;
            s.ilhas.saturating_sub(s.ilhas_dormindo)
        })
        .sum();
    let p = &estado.perf;

    **texto = format!(
        "DESEMPENHO [F]  ({}× globo · {total_bolas} bolas)\n\
         FPS: {:3.0}   |   1% low: {:3.0}   |   mín 5s: {:3.0}\n\
         Frame: {:4.1} ms  (pior 5s: {:4.1} ms)\n\
         Física: {:4.2} / {:.2} ms  ({:.0} Hz × {} sub)\n\
         Contatos: {pares_contato} pares · {ilhas_ativas} ilhas  |  {:.0} rpm",
        estado.globos.len(),
        p.fps,
        p.fps_1pct_low,
        if p.fps_min_5s.is_finite() { p.fps_min_5s } else { 0.0 },
        p.frame_ms,
        p.frame_pior_5s_ms,
        p.cpu_media_ms,
        passo_ms,
        FIXED_HZ,
        subpassos,
        estado.globo_principal().rpm_atual_roda(),
    );
}

/// Desenha em tempo real (toggle `[F8]` / `--colisores`) todos os colisores analíticos reais
/// dos rotores da física sobrepostos ao modelo 3D, eliminando qualquer "colisor invisível".
fn desenhar_colisores(estado: Res<EstadoSorteio>, mut gizmos: Gizmos) {
    if !estado.mostrar_colisores {
        return;
    }
    const ARESTAS: [(usize, usize); 12] = [
        (0, 1), (1, 3), (3, 2), (2, 0),
        (4, 5), (5, 7), (7, 6), (6, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    for inst in &estado.globos {
        let desloc = Vec3::X * inst.deslocamento_x;
        for (idx_rotor, rotor) in inst.globo.scene.fronteiras.rotores.iter().enumerate() {
            let cor = match idx_rotor {
                0 => Color::srgb(0.0, 0.85, 1.0),   // roda_de_pas traseiras (ciano)
                1 => Color::srgb(0.15, 1.0, 0.25),  // agitador: hastes + pedestal + pás (verde)
                2 => Color::srgb(1.0, 0.55, 0.05),  // estrutura zig-zag/bandeja (laranja)
                3 => Color::srgb(1.0, 0.15, 0.85),  // catraca rotativa (magenta)
                4 => Color::srgb(1.0, 0.92, 0.10),  // calha em V (amarelo)
                _ => Color::srgb(1.0, 0.20, 0.20),  // pino trava (vermelho)
            };
            let rot_r = rotor.rotacao(0.0);
            for forma in &rotor.formas {
                let centro = vec3(rotor.origem + rot_r.mul_vec3(forma.center)) + desloc;
                let rot = quat(rot_r.mul_quat(forma.rotation));
                let meias = vec3(forma.half_extents) + Vec3::splat(forma.rounding as f32);
                let mut cantos = [Vec3::ZERO; 8];
                for (i, canto) in cantos.iter_mut().enumerate() {
                    let sx = if (i & 1) == 0 { -1.0 } else { 1.0 };
                    let sy = if (i & 2) == 0 { -1.0 } else { 1.0 };
                    let sz = if (i & 4) == 0 { -1.0 } else { 1.0 };
                    *canto = centro + rot * Vec3::new(sx * meias.x, sy * meias.y, sz * meias.z);
                }
                for (a, b) in ARESTAS {
                    gizmos.line(cantos[a], cantos[b], cor);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::time::TimeUpdateStrategy;

    use super::*;

    const PASSOS_ATE_A_FOTO: u32 = 480;

    /// Conta os passos fixos e fotografa as 60 bolas (bits de `pos`) no passo `PASSOS_ATE_A_FOTO`.
    #[derive(Resource, Default)]
    struct Registro {
        passos: u32,
        foto: Option<Vec<[u64; 3]>>,
    }

    fn registrar(mut registro: ResMut<Registro>, estado: Res<EstadoSorteio>) {
        registro.passos += 1;
        if registro.passos == PASSOS_ATE_A_FOTO {
            let bolas = &estado.globo_principal().scene.balls;
            registro.foto = Some(bolas.iter().map(|b| [b.kin.pos.x.to_bits(), b.kin.pos.y.to_bits(), b.kin.pos.z.to_bits()]).collect());
        }
    }

    fn localidade_de_teste() -> localidade::Localidade {
        localidade::Localidade {
            pais: "Brasil".into(),
            codigo_pais: "BR".into(),
            estado: "Paraná".into(),
            uf: "PR".into(),
            cidade: "Curitiba".into(),
            lat: -25.43,
            lon: -49.27,
            altitude_m: 934.0,
            municipio: String::new(),
            clima_salvo: None,
        }
    }

    /// Só o passo fixo do sorteio, relógio manual de 1/60 s e 1 globo com semente fixa já disparado.
    fn app_passo_fixo() -> App {
        let mut estado =
            EstadoSorteio::novo(Some(7), 1, localidade_de_teste(), AmbienteLocal::default(), ModoFisicaAmbiental::default());
        estado.iniciar_todos_globos();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / 60.0)))
            .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
            .insert_resource(estado)
            .init_resource::<Registro>()
            .add_systems(FixedUpdate, (passo_fixo, registrar.after(passo_fixo)));
        app
    }

    fn alternar(app: &mut App) {
        app.world_mut().resource_scope(|world, mut estado: Mut<EstadoSorteio>| {
            alternar_camera_lenta(&mut estado, &mut world.resource_mut::<Time<Virtual>>());
        });
    }

    fn passos(app: &App) -> u32 {
        app.world().resource::<Registro>().passos
    }

    fn rodar_ate_a_foto(app: &mut App) -> Vec<[u64; 3]> {
        for _ in 0..4 * PASSOS_ATE_A_FOTO {
            if let Some(foto) = app.world().resource::<Registro>().foto.clone() {
                return foto;
            }
            app.update();
        }
        panic!("a foto do passo {PASSOS_ATE_A_FOTO} não saiu");
    }

    #[test]
    fn pino_desenhado_coincide_com_o_colisor() {
        use crate::physics::globe::{PINO_TRAVA_MEIA_ALTURA_M, PINO_TRAVA_RAIO_M};
        // Nó e malha `pino_trava` lidos do próprio `.glb`.
        let glb = std::fs::read(format!("assets/{MODELO_GLOBO}")).expect("globo_stresa_th.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        let no = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == "pino_trava").expect("nó pino_trava");
        let origem_y = no["translation"][1].as_f64().unwrap() as f32;
        let malha = &gltf["meshes"][no["mesh"].as_u64().unwrap() as usize];
        let posicoes = &gltf["accessors"][malha["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize];
        let (y_min, y_max) = (posicoes["min"][1].as_f64().unwrap() as f32, posicoes["max"][1].as_f64().unwrap() as f32);
        assert!((y_min - PINO_MALHA_Y_MIN_M).abs() < 1e-5, "malha mudou: y_min {y_min}");
        assert!((y_max - y_min - PINO_MALHA_ALTURA_M).abs() < 1e-5, "malha mudou: altura {}", y_max - y_min);

        let topo_colisor = carregar_config().captura.calha.y_pino_topo_m as f32;
        let base_colisor = topo_colisor - (2.0 * (PINO_TRAVA_MEIA_ALTURA_M + PINO_TRAVA_RAIO_M)) as f32;
        let (escala, deslocamento) = transformacao_do_pino(origem_y, carregar_config().captura.calha.y_pino_topo_m);
        let base_desenho = origem_y + deslocamento + escala * y_min;
        let topo_desenho = origem_y + deslocamento + escala * y_max;
        assert!((base_desenho - base_colisor).abs() < 1e-4, "base desenhada {base_desenho} x colisor {base_colisor}");
        assert!((topo_desenho - topo_colisor).abs() < 1e-4, "topo desenhado {topo_desenho} x colisor {topo_colisor}");
    }

    /// Geometria do pistão lida dos nós do próprio `.glb`, com a catraca fechada.
    fn geometria_pistao_do_glb() -> GeometriaPistao {
        let glb = std::fs::read(format!("assets/{MODELO_GLOBO}")).expect("globo_stresa_th.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        let no = |nome: &str| {
            gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == nome).unwrap_or_else(|| panic!("nó {nome}")).clone()
        };
        let origem = |nome: &str| {
            let t = &no(nome)["translation"];
            Vec3::new(t[0].as_f64().unwrap() as f32, t[1].as_f64().unwrap() as f32, t[2].as_f64().unwrap() as f32)
        };
        GeometriaPistao {
            pivo_catraca: origem("catraca_rotativa"),
            pino_fechado: origem("pistao_catraca_haste"),
            ancora: origem("pistao_catraca_corpo"),
            origem_mola: origem("pistao_catraca_mola"),
            repouso_mola_m: no("pistao_catraca_mola")["extras"]["comprimento_repouso_m"].as_f64().expect("extras da mola") as f32,
        }
    }

    #[test]
    fn pistao_acompanha_o_pino_da_catraca() {
        let g = geometria_pistao_do_glb();
        let eixo_repouso = (g.pino_fechado - g.ancora).normalize();
        let assento_corpo = (g.origem_mola - g.ancora).length();
        for graus in [0.0_f32, -24.3, -48.6] {
            let angulo = graus.to_radians();
            let pino = g.pivo_catraca + Quat::from_rotation_x(angulo) * (g.pino_fechado - g.pivo_catraca);
            let pose = pose_do_pistao(&g, angulo);
            assert!(pose.pino.distance(pino) < 1e-6, "{graus}°: haste em {:?}, pino em {pino:?}", pose.pino);
            let eixo = pose.giro * eixo_repouso;
            let esperado = (pino - g.ancora).normalize();
            assert!(eixo.distance(esperado) < 1e-5, "{graus}°: corpo aponta para {eixo:?}, pino em {esperado:?}");
            assert!(pose.origem_mola.distance(g.ancora + esperado * assento_corpo) < 1e-6, "{graus}°: mola fora do corpo");
        }
        let aberto = pose_do_pistao(&g, (-48.6_f32).to_radians()).pino;
        assert!(aberto.distance(g.pino_fechado) > 0.04, "o pino da orelha precisa andar ao abrir");
    }

    #[test]
    fn mola_do_pistao_comprime_ao_abrir() {
        let g = geometria_pistao_do_glb();
        assert!((pose_do_pistao(&g, 0.0).escala_mola - 1.0).abs() < 1e-5, "fechada, a mola fica no repouso");
        let mut anterior = 1.0;
        for passo in 1..=10 {
            let escala = pose_do_pistao(&g, (-48.6_f32 * passo as f32 / 10.0).to_radians()).escala_mola;
            assert!(escala < anterior, "a mola precisa comprimir sem voltar ({passo}: {escala} >= {anterior})");
            anterior = escala;
        }
        assert!(anterior > 0.5 && anterior < 0.9, "aberta, a mola comprime sem fechar: {anterior}");
    }

    #[test]
    fn espaco_espera_o_clima_ou_o_limite() {
        let modo = ModoFisicaAmbiental::default();
        let iniciado = |e: &EstadoSorteio| e.globo_principal().ciclo.as_ref().is_some_and(|c| c.iniciado());

        let mut chega = EstadoSorteio::novo(Some(7), 1, localidade_de_teste(), AmbienteLocal::default(), modo);
        chega.clima_pronto = false;
        chega.iniciar_todos_globos();
        assert!(!iniciado(&chega) && chega.aguardando_clima(), "não solta antes do clima");
        assert!(!chega.avancar_espera_do_clima(1.0));
        assert!(!iniciado(&chega));
        chega.clima_pronto = true;
        assert!(!chega.avancar_espera_do_clima(1.0 / 60.0));
        assert!(iniciado(&chega) && !chega.aguardando_clima(), "o clima chegou: solta");

        let mut nao_chega = EstadoSorteio::novo(Some(7), 1, localidade_de_teste(), AmbienteLocal::default(), modo);
        nao_chega.clima_pronto = false;
        nao_chega.iniciar_todos_globos();
        assert!(!nao_chega.avancar_espera_do_clima(4.9));
        assert!(nao_chega.avancar_espera_do_clima(0.2), "passou do limite: desiste e solta com o clima salvo");
        assert!(iniciado(&nao_chega));
    }

    #[test]
    fn clima_atrasado_nao_muda_sorteio_em_andamento() {
        let mut localidade = localidade::EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        // Outra cidade, para a resposta real da cidade inicial não se misturar com a simulada.
        let inicial = localidade.localidade.cidade.clone();
        localidade.localidade = localidade.catalogo().sortear_cidade_brasileira(Some(&inicial));
        let mut estado = EstadoSorteio::novo(
            Some(7),
            1,
            localidade.localidade.clone(),
            localidade.ambiente,
            ModoFisicaAmbiental::default(),
        );
        estado.iniciar_todos_globos();
        assert!(estado.sorteio_em_andamento());

        let mut clima_novo = localidade.ambiente;
        clima_novo.temperatura_c += 9.0;
        localidade.simular_resposta_do_clima(clima_novo, true);
        let semente = estado.globos[0].semente;
        sincronizar_localidade(&mut estado, &mut localidade, 1.0 / 60.0);
        assert_eq!(estado.globos[0].semente, semente, "o globo em andamento não foi trocado");
        assert_ne!(estado.ambiente_atual.temperatura_c, clima_novo.temperatura_c);
        assert_ne!(localidade.ambiente.temperatura_c, clima_novo.temperatura_c, "o clima novo espera o fim do sorteio");

        estado.reiniciar_todos_globos();
        sincronizar_localidade(&mut estado, &mut localidade, 1.0 / 60.0);
        assert_eq!(estado.ambiente_atual.temperatura_c, clima_novo.temperatura_c, "entra no sorteio seguinte");
        assert_ne!(estado.globos[0].semente, semente);
    }

    /// Espaço e, dentro da espera inicial de 1 s, chega o clima da cidade (RG-001-A01).
    #[test]
    fn clima_que_chega_depois_do_espaco_nao_cancela_o_sorteio() {
        use crate::physics::sorteio::EstadoSorteio as Fase;
        let clima = AmbienteLocal::padrao_na_altitude(-25.43, -49.27, 934.0);
        let modo = ModoFisicaAmbiental::default();
        let mut iniciado = EstadoSorteio::novo(Some(7), 1, localidade_de_teste(), AmbienteLocal::default(), modo);
        let mut parado = EstadoSorteio::novo(Some(7), 1, localidade_de_teste(), AmbienteLocal::default(), modo);
        iniciado.iniciar_todos_globos();
        iniciado.sincronizar_ambiente_local(localidade_de_teste(), clima, modo);
        parado.sincronizar_ambiente_local(localidade_de_teste(), clima, modo);

        let dt = iniciado.globo_principal().config.passo_s();
        for _ in 0..(1.5 / dt) as usize {
            iniciado.globos[0].globo.passo(dt);
            parado.globos[0].globo.passo(dt);
        }
        assert_ne!(iniciado.globo_principal().estado(), Some(Fase::Loading), "o clima cancelou o sorteio pedido");
        assert_eq!(parado.globo_principal().estado(), Some(Fase::Loading), "globo não iniciado tem que continuar parado");
    }

    #[test]
    fn atalhos_desligados_com_texto_em_foco() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<InputFocus>();
        let campo = world.spawn(TextInput).id();
        let outro = world.spawn_empty().id();

        assert!(world.run_system_once(sem_texto_em_foco).unwrap(), "sem foco nenhum");
        world.resource_mut::<InputFocus>().set(outro, bevy::input_focus::FocusCause::Navigated);
        assert!(world.run_system_once(sem_texto_em_foco).unwrap(), "foco em algo que não é campo de texto");
        world.resource_mut::<InputFocus>().set(campo, bevy::input_focus::FocusCause::Navigated);
        assert!(!world.run_system_once(sem_texto_em_foco).unwrap(), "digitando no campo");
    }

    #[test]
    fn camera_lenta_nao_altera_a_trajetoria() {
        let mut normal = app_passo_fixo();
        let foto_normal = rodar_ate_a_foto(&mut normal);

        let mut lenta = app_passo_fixo();
        while passos(&lenta) < PASSOS_ATE_A_FOTO / 4 {
            lenta.update();
        }
        alternar(&mut lenta);
        let antes = passos(&lenta);
        for _ in 0..40 {
            lenta.update();
        }
        let em_40_quadros = passos(&lenta) - antes;

        let foto_lenta = rodar_ate_a_foto(&mut lenta);
        assert!(foto_normal == foto_lenta, "a câmera lenta mudou a posição das bolas no passo {PASSOS_ATE_A_FOTO}");
        assert!((38..=42).contains(&em_40_quadros), "a 0,25× deveriam rodar ~40 passos em 40 quadros, rodaram {em_40_quadros}");
    }

    #[test]
    fn textura_bola_desenha_seis_circulos_de_dado_sem_distorcao() {
        let img = textura_bola(45, [0.12, 0.25, 0.75]);
        assert_eq!((img.width(), img.height()), (512, 256));
        let dados = img.data.as_ref().expect("dados da textura");
        let amostrar = |dir: Vec3| -> [u8; 3] {
            let d = dir.normalize();
            let stack_angle = d.z.clamp(-1.0, 1.0).asin();
            let v = (std::f32::consts::FRAC_PI_2 - stack_angle) / std::f32::consts::PI;
            let u = d.y.atan2(d.x).rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU;
            let x = ((u * 512.0).floor() as usize).min(511);
            let y = ((v * 256.0).floor() as usize).min(255);
            let idx = (y * 512 + x) * 4;
            [dados[idx], dados[idx + 1], dados[idx + 2]]
        };
        // Nos 6 centros de face (±X, ±Y, ±Z) deve haver disco creme (ou tinta sobre o disco), não azul.
        for eixo in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y, Vec3::Z, Vec3::NEG_Z] {
            // Amostra na borda limpa do disco (a 20° do eixo, fora dos dígitos centrais).
            let tang = if eixo.z.abs() < 0.9 { Vec3::Z } else { Vec3::X };
            let ponto_disco = (eixo * 0.94 + tang * 0.34).normalize();
            let rgb = amostrar(ponto_disco);
            assert!(rgb[0] > 200 && rgb[1] > 200 && rgb[2] > 180, "disco ausente na face {eixo:?}: {rgb:?}");
        }
        // Nos 8 cantos de cubo (±1, ±1, ±1) deve aparecer a cor azul pura da bola (fora dos 6 discos).
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let rgb = amostrar(Vec3::new(sx, sy, sz));
                    assert!(rgb[2] > rgb[0] + 100, "canto ({sx},{sy},{sz}) deveria ser azul, deu {rgb:?}");
                }
            }
        }
    }

    #[test]
    fn estudio_ibl_hdr_carrega_cubemap_valido() {
        assert_eq!(f32_para_f16(0.0), 0x0000);
        assert_eq!(f32_para_f16(1.0), 0x3c00);
        assert_eq!(f32_para_f16(0.5), 0x3800);

        let bytes = std::fs::read(ARQUIVO_ESTUDIO_IBL).expect("estudio_tv_ibl.hdr ausente");
        let (w, h, pixels) = ler_hdr_equiretangular(&bytes).expect("cabeçalho Radiance .hdr inválido");
        assert_eq!((w, h), (512, 256));
        let pico = pixels.iter().flat_map(|p| p.iter().copied()).fold(0.0_f32, f32::max);
        assert!(pico > 5.0, "HDRI sem faixa dinâmica de softboxes: pico={pico}");

        let cubemap = carregar_cubemap_estudio_hdr(ARQUIVO_ESTUDIO_IBL);
        assert_eq!(cubemap.texture_descriptor.size.width, TAMANHO_FACE_CUBEMAP);
        assert_eq!(cubemap.texture_descriptor.size.height, TAMANHO_FACE_CUBEMAP);
        assert_eq!(cubemap.texture_descriptor.size.depth_or_array_layers, 6);
        assert_eq!(cubemap.texture_descriptor.format, TextureFormat::Rgba16Float);
        assert_eq!(
            cubemap.texture_view_descriptor.as_ref().and_then(|v| v.dimension),
            Some(TextureViewDimension::Cube)
        );
    }

    #[test]
    fn digitos_3_e_8_tem_cintura_unica_sem_sobreposicao() {
        // No dígito 8: centros internos das duas argolas devem ficar bem vazados (longe do traço)
        assert!(dist_digito(8, 0.0, -0.54) > 0.40);
        assert!(dist_digito(8, 0.0, 0.46) > 0.48);
        // Cintura única exata em (0, -0.08): distância 0 no encontro tangente
        assert!(dist_digito(8, 0.0, -0.08) < 1e-4);
        // No dígito 3: interior das duas curvas aberto e encontro tangente em v = -0.06
        assert!(dist_digito(3, -0.06, -0.54) > 0.42);
        assert!(dist_digito(3, -0.04, 0.47) > 0.48);
        assert!(dist_digito(3, -0.06, -0.06) < 1e-4);
    }

    #[test]
    fn estudio_tv_glb_existe_e_e_valido() {
        let bytes = std::fs::read(ARQUIVO_MODELO_ESTUDIO).expect("estudio_tv.glb ausente");
        assert!(bytes.len() > 100_000, "estudio_tv.glb pequeno demais: {} bytes", bytes.len());
        assert_eq!(&bytes[..4], b"glTF", "cabeçalho binário glTF 2.0 inválido");
    }
}
