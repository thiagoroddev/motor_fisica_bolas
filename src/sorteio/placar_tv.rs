//! Placar televisivo + Câmera Close-Up PiP da catraca/calha (`--sorteio`, Etapa 3 · `TASK-RF-034`).
//!
//! Layout original de transmissão moderna de TV, harmonizado com o palco claro (`estudio_tv.glb`):
//! - **Barra inferior centralizada (lower-third, dimensões estritamente fixas):** selo ao vivo +
//!   fase atual curta + 6 esferas 2D HD nas cores oficiais (e faixa de ordem crescente ao concluir 6/6).
//! - **Monitor `CAM 2 · CLOSE-UP` (lateral direita média, no lugar do card grande 2D):** renderiza
//!   em tempo real uma segunda `Camera3d` (`RenderTarget::Image`, `480×300`) posicionada na mini
//!   câmera sobre o tampo da mesa, acompanhando a bolinha cair da catraca, parar por 3 s na calha
//!   e descer para a bandeja. Desativa a câmera (`is_active = false`) fora da captura (custo 0 ms).
//! - **Toggles independentes:** `[B]` placar de TV, `[V]` preview manual da `CAM 2`, `[X]`/`[F10]` HUD técnica.

use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    camera::RenderTarget,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
};

use crate::physics::globe::{Globe, Lugar};
use crate::physics::sorteio::EstadoSorteio as FaseSorteio;

use super::multi_globo::{GloboId, MAX_GLOBOS, RaizGlobo3d};

/// Quantidade oficial de dezenas exibidas na barra inferior.
const TOTAL_SLOTS: usize = 6;
/// Resolução dos sprites 2D procedurais das bolas (alta nitidez).
const TAMANHO_SPRITE: u32 = 160;
/// Resolução do RenderTarget principal `CAM 2` / TV do G1 (PiP 16:10).
const PIP_LARGURA: u32 = 480;
const PIP_ALTURA: u32 = 300;
/// Resolução leve das TVs 3D dos globos adicionais `G2..G6` (16:10, 0,4 ms por câmera).
const TV_EXTRA_LARGURA: u32 = 320;
const TV_EXTRA_ALTURA: u32 = 200;

/// Pivô PTZ da cabeça articulada da mini câmera 3D sobre o tampo da mesa (`cam_mesa_cabeca`).
pub(super) const PIVO_CAMERA_MESA: Vec3 = Vec3::new(0.235, 0.765, 0.300);
/// Avanço da lente virtual da `CAM 2` à frente do pivô (1,5 cm além do vidro frontal de 5,6 cm).
const AVANCO_LENTE_PIP_M: f32 = 0.072;
/// Alvo de espera/retorno da `CAM 2` (catraca sob o globo, pronta para a próxima bola cair).
pub(super) const ALVO_CATRACA_PIP: Vec3 = Vec3::new(0.001, 0.865, 0.055);
/// Alvo padrão da `CAM 2` (centro da bolinha parada no pino-trava da calha em V).
pub(super) const ALVO_PADRAO_PIP: Vec3 = Vec3::new(0.001, 0.736, 0.300);

/// Cauda de saída da `CAM 2` depois que a bolinha deixa a calha (permite vê-la cair na bandeja).
const CAUDA_SAIDA_PIP_S: f32 = 0.65;
const TEMPO_ENTRADA_PIP_S: f32 = 0.24;
const TEMPO_FADE_PIP_S: f32 = 0.30;

// Paleta harmônica com o estúdio de TV (safira fosco + dourado champanhe + ciano broadcast).
const FUNDO_BARRA: Color = Color::srgba(0.035, 0.070, 0.145, 0.88);
const FUNDO_CARD: Color = Color::srgba(0.035, 0.072, 0.155, 0.92);
const FUNDO_ORDEM: Color = Color::srgba(0.055, 0.105, 0.205, 0.90);
const COR_CHAMPANHE: Color = Color::srgb(0.92, 0.78, 0.48);
const COR_CIANO: Color = Color::srgb(0.42, 0.84, 1.0);
const COR_TEXTO: Color = Color::srgb(0.96, 0.97, 1.0);
const COR_TEXTO_SUAVE: Color = Color::srgb(0.76, 0.84, 0.94);
const COR_PONTO_VIVO: Color = Color::srgb(0.22, 0.92, 0.56);
const COR_PONTO_REC: Color = Color::srgb(0.96, 0.22, 0.22);
const COR_PONTO_ESPERA: Color = Color::srgb(0.98, 0.76, 0.28);
const COR_PONTO_FIM: Color = Color::srgb(0.42, 0.84, 1.0);
const COR_REALCE_ULTIMA: Color = Color::srgba(0.95, 0.80, 0.46, 0.34);

/// Máquina de estado pura da `CAM 2` (abre quando há bolinha na catraca/calha, segura a cauda
/// breve na saída para mostrar a queda e fecha automaticamente desativando o render secundário).
#[derive(Debug, Clone)]
pub(super) struct EstadoMonitorPip {
    pub ativo: bool,
    pub bola_exibida: Option<(usize, usize)>, // (ordem_1_a_6, numero_da_bola)
    pub tempo_aberto_s: f32,
    pub tempo_sem_bola_s: f32,
    pub alvo_camera: Vec3,
    ultimo_total: usize,
}

impl Default for EstadoMonitorPip {
    fn default() -> Self {
        Self {
            ativo: false,
            bola_exibida: None,
            tempo_aberto_s: 0.0,
            tempo_sem_bola_s: 0.0,
            alvo_camera: ALVO_CATRACA_PIP,
            ultimo_total: 0,
        }
    }
}

impl EstadoMonitorPip {
    /// Atualiza o monitor PiP a partir das bolas sorteadas, da presença de bola na cadeira/calha
    /// (`Some((numero_bola, pos_3d))`), do preview manual (`[V]`) e do `dt` real.
    /// Retorna `true` se houve nova captura ou reinício.
    pub fn atualizar(
        &mut self,
        sorteadas: &[usize],
        bola_na_cadeira: Option<(usize, Vec3)>,
        preview_manual: bool,
        dt_real_s: f32,
    ) -> bool {
        let dt = dt_real_s.max(0.0);
        let mut mudou = false;

        if sorteadas.len() < self.ultimo_total {
            // Reinício ([R]): retorna suavemente para a catraca (sem teleporte brusco)
            self.ultimo_total = sorteadas.len();
            self.ativo = preview_manual;
            self.bola_exibida = None;
            self.tempo_aberto_s = 0.0;
            self.tempo_sem_bola_s = 0.0;
            return true;
        }
        if sorteadas.len() > self.ultimo_total {
            self.ultimo_total = sorteadas.len();
            if let Some(&numero) = sorteadas.last() {
                self.bola_exibida = Some((sorteadas.len(), numero));
            }
            mudou = true;
        }

        if let Some((num_bola, pos_bola)) = bola_na_cadeira {
            if !self.ativo {
                self.ativo = true;
                self.tempo_aberto_s = 0.0;
            }
            self.tempo_sem_bola_s = 0.0;
            self.tempo_aberto_s += dt;
            let ordem = sorteadas
                .iter()
                .position(|&n| n == num_bola)
                .map_or(sorteadas.len().max(1), |i| i + 1);
            self.bola_exibida = Some((ordem, num_bola));
            // Rastreio PTZ suave acompanhando a bola desde a catraca até o pino-trava (sem salto brusco)
            let fator = (10.0 * dt).clamp(0.0, 1.0);
            self.alvo_camera = self.alvo_camera.lerp(pos_bola, fator);
        } else if preview_manual {
            if !self.ativo {
                self.ativo = true;
                self.tempo_aberto_s = 0.0;
            }
            self.tempo_sem_bola_s = 0.0;
            self.tempo_aberto_s += dt;
            let fator = (6.0 * dt).clamp(0.0, 1.0);
            self.alvo_camera = self.alvo_camera.lerp(ALVO_PADRAO_PIP, fator);
        } else if self.ativo {
            self.tempo_aberto_s += dt;
            self.tempo_sem_bola_s += dt;
            // Mantém o foco calmo na ponta da calha enquanto o monitor faz a cauda/fade da queda
            let fator = (5.0 * dt).clamp(0.0, 1.0);
            self.alvo_camera = self.alvo_camera.lerp(ALVO_PADRAO_PIP, fator);
            if self.tempo_sem_bola_s >= CAUDA_SAIDA_PIP_S + TEMPO_FADE_PIP_S {
                self.ativo = false;
                self.tempo_aberto_s = 0.0;
                self.tempo_sem_bola_s = 0.0;
            }
        } else {
            // Fora da captura (bolinha já caiu para a caixa final): a cabeça PTZ volta suavemente
            // a mirar a catraca antes da próxima bola cair, eliminando qualquer volta brusca.
            let fator_retorno = (2.4 * dt).clamp(0.0, 1.0);
            self.alvo_camera = self.alvo_camera.lerp(ALVO_CATRACA_PIP, fator_retorno);
        }

        mudou
    }

    /// Retorna `(visivel, fator_entrada_01, opacidade_01)` mantendo o tamanho externo do card fixo.
    pub fn animacao(&self) -> (bool, f32, f32) {
        if !self.ativo {
            return (false, 0.0, 0.0);
        }
        let ent = (self.tempo_aberto_s / TEMPO_ENTRADA_PIP_S).clamp(0.0, 1.0);
        let ease_ent = 1.0 - (1.0 - ent).powi(3);
        let fade_out = if self.tempo_sem_bola_s > CAUDA_SAIDA_PIP_S {
            let p = ((self.tempo_sem_bola_s - CAUDA_SAIDA_PIP_S) / TEMPO_FADE_PIP_S).clamp(0.0, 1.0);
            1.0 - p * p
        } else {
            1.0
        };
        (true, ease_ent, ease_ent * fade_out)
    }
}

/// Recursos e cache de sprites 2D + texturas/materiais RenderTarget das 1..6 TVs frontais e `CAM 2`.
#[derive(Resource)]
pub(super) struct EstadoPlacarTv {
    pub visivel: bool,
    pub preview_camera: bool,
    pub monitores: [EstadoMonitorPip; MAX_GLOBOS],
    materiais_tv: [Handle<StandardMaterial>; MAX_GLOBOS],
    rodizio_frame: usize,
    slots_vazios: [Handle<Image>; TOTAL_SLOTS],
    sprites_bolas: HashMap<usize, Handle<Image>>,
    ultimo_snapshot_sorteadas: Vec<usize>,
    ultima_fase: Option<FaseSorteio>,
    ultimo_pausado: bool,
}

/// Marca a câmera secundária 3D posicionada na mini câmera da mesa do globo `globo` (Render-to-Texture).
#[derive(Component)]
pub(super) struct CameraCatracaPip {
    pub globo: usize,
}

/// Marca o nó articulado `cam_mesa_cabeca` em `globo_stresa_th.glb` para girar fisicamente com a câmera.
#[derive(Component)]
pub(super) struct CabecaCameraMesa;

/// Marca a malha `tv_mesa_tela` já vinculada ao `StandardMaterial` RenderTarget do seu globo.
#[derive(Component)]
pub(super) struct TelaTvMesa;

#[derive(Component)]
pub(super) struct RaizPlacarTv;

#[derive(Component)]
pub(super) struct FaixaOrdemCrescente;

#[derive(Component)]
pub(super) struct TextoOrdemCrescente;

#[derive(Component)]
pub(super) struct PontoStatusAoVivo;

#[derive(Component)]
pub(super) struct TextoTituloPlacar;

#[derive(Component)]
pub(super) struct TextoSubstatusPlacar;

#[derive(Component)]
pub(super) struct SlotBolaPlacar {
    indice: usize,
}

#[derive(Component)]
pub(super) struct MolduraSlotPlacar {
    indice: usize,
}

#[derive(Component)]
pub(super) struct CardMonitorPip;

#[derive(Component)]
pub(super) struct TextoOrdemPip;

#[derive(Component)]
pub(super) struct IconeBolaPip;

#[derive(Component)]
pub(super) struct TextoNumeroPip;

#[derive(Component)]
pub(super) struct TextoProgressoPip;

/// Rótulo curto e de largura previsível para a barra fixa de TV (sem quebrar linha nem alterar largura).
pub(super) fn rotulo_fase_tv(fase: FaseSorteio) -> &'static str {
    match fase {
        FaseSorteio::Loading => "Bolas nos tubos",
        FaseSorteio::ReleasingBalls => "Soltando bolas",
        FaseSorteio::Mixing => "Misturando",
        FaseSorteio::WaitingForAlignment => "Alinhando haste",
        FaseSorteio::SlowingForCapture => "Preparando captura",
        FaseSorteio::Capturing => "Capturando",
        FaseSorteio::ReturningToNormalSpeed => "Retomando rotação",
        FaseSorteio::Finishing => "Encerrando",
        FaseSorteio::Finished => "Sorteio concluído",
    }
}

/// Formata as 6 dezenas em ordem crescente com dois dígitos para a faixa de resultado oficial.
pub(super) fn formatar_ordem_crescente(sorteadas: &[usize]) -> String {
    let mut ordenadas = sorteadas.to_vec();
    ordenadas.sort_unstable();
    let partes: Vec<String> = ordenadas.iter().map(|n| format!("{n:02}")).collect();
    format!("ORDEM CRESCENTE   ·   {}", partes.join("  ·  "))
}

/// Cria uma textura GPU `RenderTarget::Image` usada pela `CAM 2` e pelas TVs frontais das mesas.
fn criar_textura_pip(largura: u32, altura: u32) -> Image {
    let tamanho = Extent3d {
        width: largura,
        height: altura,
        depth_or_array_layers: 1,
    };
    let mut img = Image::new_fill(
        tamanho,
        TextureDimension::D2,
        &[10, 18, 34, 255],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    img
}

/// Gera a textura 2D circular de um slot vazio numerado (`1`..`6`) em vidro safira translúcido.
fn textura_slot_vazio(indice_1_a_6: usize) -> Image {
    let n = TAMANHO_SPRITE;
    let mut dados = Vec::with_capacity((n * n * 4) as usize);
    let centro = (n as f32 - 1.0) * 0.5;
    let raio = n as f32 * 0.45;

    for y in 0..n {
        let ny = (y as f32 - centro) / raio;
        for x in 0..n {
            let nx = (x as f32 - centro) / raio;
            let r = nx.hypot(ny);
            let aa = 2.0 / raio;
            let alfa_circulo = ((1.0 - r) / aa + 0.5).clamp(0.0, 1.0);
            if alfa_circulo <= 0.001 {
                dados.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let dist_borda = (r - 0.94).abs();
            let anel = ((0.045 - dist_borda) / aa + 0.5).clamp(0.0, 1.0);
            let dig = super::dist_digito(indice_1_a_6 % 10, nx / 0.24, ny / 0.34) * 0.24;
            let tinta_num = ((0.036 - dig) / (aa * 1.1) + 0.5).clamp(0.0, 1.0);

            let base_r = 0.08 + 0.06 * (1.0 - r * r).max(0.0);
            let base_g = 0.14 + 0.08 * (1.0 - r * r).max(0.0);
            let base_b = 0.26 + 0.10 * (1.0 - r * r).max(0.0);

            let mut rgb = [base_r, base_g, base_b];
            let cor_anel = [0.58, 0.74, 0.92];
            for c in 0..3 {
                rgb[c] += (cor_anel[c] - rgb[c]) * anel * 0.65;
                rgb[c] += (0.78 - rgb[c]) * tinta_num * 0.42;
            }
            let alfa_interna = (0.46 + 0.36 * anel + 0.25 * tinta_num).min(0.92);
            let a = (alfa_circulo * alfa_interna).clamp(0.0, 1.0);
            dados.extend_from_slice(&[
                (rgb[0] * 255.0) as u8,
                (rgb[1] * 255.0) as u8,
                (rgb[2] * 255.0) as u8,
                (a * 255.0) as u8,
            ]);
        }
    }

    Image::new(
        Extent3d { width: n, height: n, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dados,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Gera sprite 2D HD (`160×160`) de uma bola sorteada com sombreamento esférico 3D de estúdio,
/// cor oficial, disco central de alto contraste e número sublinhado em SDF vetorial.
pub(super) fn textura_esfera_placar(numero: usize, cor: [f32; 3]) -> Image {
    let n = TAMANHO_SPRITE;
    let mut dados = Vec::with_capacity((n * n * 4) as usize);
    let centro = (n as f32 - 1.0) * 0.5;
    let raio = n as f32 * 0.46;
    let aa = 2.0 / raio;

    let d_dez = (numero / 10) % 10;
    let d_uni = numero % 10;
    let cor_rgb = cor.map(|c| c.clamp(0.0, 1.0));
    let bola_clara = cor_rgb[0] > 0.85 && cor_rgb[1] > 0.85 && cor_rgb[2] > 0.80;
    let cor_disco = if bola_clara {
        [0.12, 0.13, 0.15]
    } else {
        [0.97, 0.95, 0.90]
    };
    let cor_tinta = if bola_clara {
        [0.97, 0.95, 0.90]
    } else {
        [0.08, 0.09, 0.11]
    };

    let luz_key = Vec3::new(-0.38, -0.46, 0.80).normalize();
    let luz_rim = Vec3::new(0.55, 0.62, 0.56).normalize();
    let meio_vec = (luz_key + Vec3::Z).normalize();

    for y in 0..n {
        let ny = (y as f32 - centro) / raio;
        for x in 0..n {
            let nx = (x as f32 - centro) / raio;
            let r2 = nx * nx + ny * ny;
            let r = r2.sqrt();
            let alfa_circ = ((1.0 - r) / aa + 0.5).clamp(0.0, 1.0);
            if alfa_circ <= 0.001 {
                dados.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }

            let nz = (1.0 - r2.min(1.0)).sqrt();
            let normal = Vec3::new(nx, ny, nz);

            let alfa_disco = ((0.61 - r) / (aa * 1.1) + 0.5).clamp(0.0, 1.0);
            let mut albedo = [
                cor_rgb[0] + (cor_disco[0] - cor_rgb[0]) * alfa_disco,
                cor_rgb[1] + (cor_disco[1] - cor_rgb[1]) * alfa_disco,
                cor_rgb[2] + (cor_disco[2] - cor_rgb[2]) * alfa_disco,
            ];

            if alfa_disco > 0.01 {
                let dx = nx * 68.0;
                let dy = ny * 68.0;
                let esc_x = 12.6;
                let esc_y = 16.5;
                let vy = (dy + 4.8) / esc_y;
                let d1 = super::dist_digito(d_dez, (dx + 14.5) / esc_x, vy) * esc_x;
                let d2 = super::dist_digito(d_uni, (dx - 14.5) / esc_x, vy) * esc_x;
                let d_traco = super::dist_seg(dx, dy, -23.0, 21.5, 23.0, 21.5);
                let dist_tinta = d1.min(d2).min(d_traco + 0.4);
                let alfa_tinta = ((3.1 - dist_tinta) / 1.15 + 0.5).clamp(0.0, 1.0) * alfa_disco;
                for c in 0..3 {
                    albedo[c] += (cor_tinta[c] - albedo[c]) * alfa_tinta;
                }
            }

            let difuso = normal.dot(luz_key).max(0.0);
            let rim = normal.dot(luz_rim).max(0.0).powf(2.4) * (1.0 - nz).powf(1.4);
            let iluminacao = 0.48 + 0.52 * difuso + 0.14 * rim;
            let brilho_spec = normal.dot(meio_vec).max(0.0).powf(28.0) * (0.24 - 0.14 * alfa_disco);
            let borda_escura = 1.0 - 0.24 * ((r - 0.80) / 0.20).clamp(0.0, 1.0).powi(2);
            let filete = ((0.028 - (r - 0.965).abs()) / aa + 0.5).clamp(0.0, 1.0) * 0.28;

            let mut rgb = [0.0_f32; 3];
            for c in 0..3 {
                rgb[c] = (albedo[c] * iluminacao * borda_escura + brilho_spec + filete).clamp(0.0, 1.0);
            }
            dados.extend_from_slice(&[
                (rgb[0] * 255.0) as u8,
                (rgb[1] * 255.0) as u8,
                (rgb[2] * 255.0) as u8,
                (alfa_circ * 255.0) as u8,
            ]);
        }
    }

    Image::new(
        Extent3d { width: n, height: n, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dados,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Monta o placar televisivo (barra inferior fixa + monitor `CAM 2` PiP + 1..6 câmeras/TVs das mesas).
pub(super) fn montar_placar_tv(
    commands: &mut Commands,
    imagens: &mut Assets<Image>,
    materiais: &mut Assets<StandardMaterial>,
    fonte: Handle<Font>,
    cubemap_ibl: Handle<Image>,
    visivel_inicial: bool,
) {
    let slots_vazios = std::array::from_fn(|i| imagens.add(textura_slot_vazio(i + 1)));
    let texturas_tv: [Handle<Image>; MAX_GLOBOS] = std::array::from_fn(|i| {
        if i == 0 {
            imagens.add(criar_textura_pip(PIP_LARGURA, PIP_ALTURA))
        } else {
            imagens.add(criar_textura_pip(TV_EXTRA_LARGURA, TV_EXTRA_ALTURA))
        }
    });
    let materiais_tv: [Handle<StandardMaterial>; MAX_GLOBOS] = std::array::from_fn(|i| {
        materiais.add(StandardMaterial {
            // Compensa levemente a compressão do ACES Fitted da câmera principal sem disparar Bloom (> 1,10).
            base_color: Color::linear_rgb(1.16, 1.16, 1.16),
            base_color_texture: Some(texturas_tv[i].clone()),
            unlit: true,
            ..default()
        })
    });
    let textura_pip = texturas_tv[0].clone();

    // 0. ATÉ 6 CÂMERAS SECUNDÁRIAS 3D NAS MINI CÂMERAS DAS MESAS (Render-to-Texture individual por globo).
    // Cada câmera fica ativa a 60 FPS durante captura/preview ou em rodízio leve (1 ociosa/frame)
    // para que todas as TVs frontais exibam imagem ao vivo sem derrubar o frame rate.
    let dir_inicial = (ALVO_CATRACA_PIP - PIVO_CAMERA_MESA).normalize_or(Vec3::NEG_X);
    let pos_lente_inicial = PIVO_CAMERA_MESA + dir_inicial * AVANCO_LENTE_PIP_M;
    for (idx, tex_tv) in texturas_tv.iter().enumerate() {
        commands.spawn((
            Camera3d::default(),
            Camera {
                order: -(idx as isize) - 1,
                is_active: false,
                ..default()
            },
            RenderTarget::Image(tex_tv.clone().into()),
            Projection::Perspective(PerspectiveProjection {
                fov: 32.0_f32.to_radians(),
                near: 0.015,
                far: 14.0,
                ..default()
            }),
            bevy::camera::Hdr,
            bevy::render::view::Tonemapping::AcesFitted,
            Msaa::Off,
            GeneratedEnvironmentMapLight {
                environment_map: cubemap_ibl.clone(),
                intensity: 400.0,
                ..default()
            },
            Transform::from_translation(pos_lente_inicial).looking_at(ALVO_CATRACA_PIP, Vec3::Y),
            CameraCatracaPip { globo: idx },
        ));
    }

    // 1. BARRA INFERIOR CENTRALIZADA (dimensões estritamente fixas: nunca oscila de tamanho)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(18.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                ..default()
            },
            Visibility::Inherited,
            RaizPlacarTv,
        ))
        .with_children(|raiz| {
            // Faixa de resultado em ordem crescente (visível ao concluir 6/6)
            raiz.spawn((
                Node {
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(6.0)),
                    border_radius: BorderRadius::all(Val::Px(999.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(FUNDO_ORDEM),
                BorderColor::all(COR_CHAMPANHE),
                Visibility::Hidden,
                FaixaOrdemCrescente,
            ))
            .with_children(|faixa| {
                faixa.spawn((
                    Text::new(""),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 14.0.into(),
                        ..default()
                    },
                    TextColor(COR_CHAMPANHE),
                    TextoOrdemCrescente,
                ));
            });

            // Corpo principal da barra inferior (702×87 px fixos)
            raiz.spawn((
                Node {
                    width: Val::Px(702.0),
                    height: Val::Px(87.0),
                    flex_direction: FlexDirection::Column,
                    border_radius: BorderRadius::all(Val::Px(14.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(FUNDO_BARRA),
            ))
            .with_children(|dock| {
                dock.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(3.0),
                        ..default()
                    },
                    BackgroundColor(COR_CHAMPANHE),
                ));

                dock.spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(84.0),
                    padding: UiRect {
                        left: Val::Px(18.0),
                        right: Val::Px(18.0),
                        top: Val::Px(10.0),
                        bottom: Val::Px(10.0),
                    },
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(16.0),
                    ..default()
                })
                .with_children(|linha| {
                    linha
                        .spawn(Node {
                            width: Val::Px(198.0),
                            height: Val::Px(46.0),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            row_gap: Val::Px(3.0),
                            overflow: Overflow::clip(),
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|cab| {
                                cab.spawn((
                                    Node {
                                        width: Val::Px(9.0),
                                        height: Val::Px(9.0),
                                        flex_shrink: 0.0,
                                        border_radius: BorderRadius::all(Val::Px(999.0)),
                                        ..default()
                                    },
                                    BackgroundColor(COR_PONTO_ESPERA),
                                    PontoStatusAoVivo,
                                ));
                                cab.spawn((
                                    Text::new("AGUARDANDO INÍCIO"),
                                    TextFont {
                                        font: fonte.clone().into(),
                                        font_size: 13.5.into(),
                                        ..default()
                                    },
                                    TextColor(COR_TEXTO),
                                    TextoTituloPlacar,
                                ));
                            });
                            info.spawn((
                                Text::new("Pressione ESPAÇO  ·  0 / 6"),
                                TextFont {
                                    font: fonte.clone().into(),
                                    font_size: 12.0.into(),
                                    ..default()
                                },
                                TextColor(COR_TEXTO_SUAVE),
                                TextoSubstatusPlacar,
                            ));
                        });

                    linha.spawn((
                        Node {
                            width: Val::Px(2.0),
                            height: Val::Px(46.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.92, 0.78, 0.48, 0.36)),
                    ));

                    // 6 slots horizontais das dezenas sorteadas (6×64 + 5×10 = 434 px fixos)
                    linha
                        .spawn(Node {
                            width: Val::Px(434.0),
                            height: Val::Px(64.0),
                            flex_shrink: 0.0,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|slots| {
                            for (i, sprite_vazio) in slots_vazios.iter().enumerate() {
                                slots
                                    .spawn((
                                        Node {
                                            width: Val::Px(64.0),
                                            height: Val::Px(64.0),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            border_radius: BorderRadius::all(Val::Px(999.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::NONE),
                                        MolduraSlotPlacar { indice: i },
                                    ))
                                    .with_children(|moldura| {
                                        moldura.spawn((
                                            ImageNode::new(sprite_vazio.clone()),
                                            Node {
                                                width: Val::Px(58.0),
                                                height: Val::Px(58.0),
                                                ..default()
                                            },
                                            SlotBolaPlacar { indice: i },
                                        ));
                                    });
                            }
                        });
                });
            });
        });

    // 2. MONITOR `CAM 2 · CLOSE-UP` NO LADO DIREITO ABAIXO DO CARD DE FPS (320×278 px fixos, sem sobreposição)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                top: Val::Px(224.0),
                width: Val::Px(320.0),
                height: Val::Px(278.0),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(Val::Px(14.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(FUNDO_CARD),
            Visibility::Hidden,
            CardMonitorPip,
        ))
        .with_children(|card| {
            // Filete champanhe superior
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(3.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(COR_CHAMPANHE),
            ));

            // Cabeçalho: ● CAM 2 · CLOSE-UP   |   1ª DEZENA
            card.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(32.0),
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(0.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|cab| {
                cab.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.0),
                    ..default()
                })
                .with_children(|esq| {
                    esq.spawn((
                        Node {
                            width: Val::Px(8.0),
                            height: Val::Px(8.0),
                            border_radius: BorderRadius::all(Val::Px(999.0)),
                            ..default()
                        },
                        BackgroundColor(COR_PONTO_REC),
                    ));
                    esq.spawn((
                        Text::new("CAM 2 · CLOSE-UP"),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: 12.0.into(),
                            ..default()
                        },
                        TextColor(COR_TEXTO),
                    ));
                });

                cab.spawn((
                    Text::new("AO VIVO"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 12.0.into(),
                        ..default()
                    },
                    TextColor(COR_CHAMPANHE),
                    TextoOrdemPip,
                ));
            });

            // Quadro da imagem 3D ao vivo da mini câmera da mesa (296×185 px, 16:10 exato)
            card.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(191.0),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|mold| {
                mold.spawn((
                    Node {
                        width: Val::Px(296.0),
                        height: Val::Px(185.0),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        overflow: Overflow::clip(),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(Color::srgba(0.42, 0.84, 1.0, 0.35)),
                ))
                .with_children(|tela| {
                    tela.spawn((
                        ImageNode::new(textura_pip),
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                    ));
                });
            });

            // Rodapé: ícone da esfera oficial + BOLA XX + progresso (49 px fixos)
            card.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(49.5),
                flex_shrink: 0.0,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(0.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|rodape| {
                rodape
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|esq| {
                        esq.spawn((
                            ImageNode::new(slots_vazios[0].clone()),
                            Node {
                                width: Val::Px(34.0),
                                height: Val::Px(34.0),
                                ..default()
                            },
                            IconeBolaPip,
                        ));
                        esq.spawn((
                            Text::new("CATRACA"),
                            TextFont {
                                font: fonte.clone().into(),
                                font_size: 17.5.into(),
                                ..default()
                            },
                            TextColor(COR_TEXTO),
                            TextoNumeroPip,
                        ));
                    });

                rodape.spawn((
                    Text::new("0 de 6"),
                    TextFont {
                        font: fonte.into(),
                        font_size: 13.0.into(),
                        ..default()
                    },
                    TextColor(COR_CIANO),
                    TextoProgressoPip,
                ));
            });

            // Filete ciano na base do monitor
            card.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(2.5),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(COR_CIANO),
            ));
        });

    commands.insert_resource(EstadoPlacarTv {
        visivel: visivel_inicial,
        preview_camera: false,
        monitores: std::array::from_fn(|_| EstadoMonitorPip::default()),
        materiais_tv,
        rodizio_frame: 0,
        slots_vazios,
        sprites_bolas: HashMap::new(),
        ultimo_snapshot_sorteadas: Vec::new(),
        ultima_fase: None,
        ultimo_pausado: false,
    });
}

/// Localiza se há alguma bolinha na "cadeira" (catraca ou calha em V sob exibição de 3 s) em um globo.
fn detectar_bola_na_cadeira_globo(globo: &Globe) -> Option<(usize, Vec3)> {
    // Prioriza a bola já pousada na calha (Suporte), depois a bola entrando na catraca (Captura).
    let mut na_catraca = None;
    for (k, b) in globo.scene.balls.iter().enumerate() {
        match globo.config.lugar(b.kin.pos) {
            Lugar::Suporte => return Some((globo.numero(k), super::vec3(b.kin.pos))),
            Lugar::Captura if na_catraca.is_none() => {
                na_catraca = Some((globo.numero(k), super::vec3(b.kin.pos)));
            }
            _ => {}
        }
    }
    na_catraca
}

/// Atualiza a barra inferior de transmissão e o estado das 1..6 câmeras de close-up (`CAM 2` + TVs).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_barra_placar_tv(
    time_real: Res<Time<Real>>,
    estado: Res<super::EstadoSorteio>,
    mut placar: ResMut<EstadoPlacarTv>,
    mut imagens: ResMut<Assets<Image>>,
    mut q_raiz: Query<&mut Visibility, (With<RaizPlacarTv>, Without<FaixaOrdemCrescente>)>,
    mut q_ordem_box: Query<&mut Visibility, (With<FaixaOrdemCrescente>, Without<RaizPlacarTv>)>,
    mut q_ordem_txt: Query<&mut Text, (With<TextoOrdemCrescente>, Without<TextoTituloPlacar>, Without<TextoSubstatusPlacar>)>,
    mut q_ponto: Query<&mut BackgroundColor, (With<PontoStatusAoVivo>, Without<MolduraSlotPlacar>)>,
    mut q_titulo: Query<&mut Text, (With<TextoTituloPlacar>, Without<TextoOrdemCrescente>, Without<TextoSubstatusPlacar>)>,
    mut q_sub: Query<&mut Text, (With<TextoSubstatusPlacar>, Without<TextoOrdemCrescente>, Without<TextoTituloPlacar>)>,
    mut q_slots: Query<(&SlotBolaPlacar, &mut ImageNode)>,
    mut q_molduras: Query<(&MolduraSlotPlacar, &mut BackgroundColor), Without<PontoStatusAoVivo>>,
) {
    let vis_raiz = if placar.visivel && !estado.ocultar_toda_ui && estado.globos.len() == 1 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if let Ok(mut vis) = q_raiz.single_mut() {
        *vis = vis_raiz;
    }

    let dt_real = time_real.delta_secs();
    let preview = placar.preview_camera;
    let mut mudou_captura = false;
    let mut bola_na_cadeira_g0 = None;
    for (idx, inst) in estado.globos.iter().enumerate().take(MAX_GLOBOS) {
        let sort_i = inst.globo.numeros_sorteados();
        let bola_i = detectar_bola_na_cadeira_globo(&inst.globo);
        if idx == 0 {
            bola_na_cadeira_g0 = bola_i;
        }
        let mudou_i = placar.monitores[idx].atualizar(&sort_i, bola_i, preview, dt_real);
        if idx == 0 {
            mudou_captura = mudou_i;
        }
    }

    let sorteadas = estado.globo_principal().numeros_sorteados();
    let fase = estado.globo_principal().estado();

    // Garante sprite em cache para cada bola sorteada ou na cadeira (gera no máximo 1× por número).
    for &num in &sorteadas {
        placar.sprites_bolas.entry(num).or_insert_with(|| {
            let cor = estado.globo_principal().config.cor_da_bola(num);
            imagens.add(textura_esfera_placar(num, cor))
        });
    }
    if let Some((num, _)) = bola_na_cadeira_g0 {
        placar.sprites_bolas.entry(num).or_insert_with(|| {
            let cor = estado.globo_principal().config.cor_da_bola(num);
            imagens.add(textura_esfera_placar(num, cor))
        });
    }

    if mudou_captura
        || sorteadas != placar.ultimo_snapshot_sorteadas
        || fase != placar.ultima_fase
        || estado.pausado != placar.ultimo_pausado
    {
        placar.ultimo_snapshot_sorteadas = sorteadas.clone();
        placar.ultima_fase = fase;
        placar.ultimo_pausado = estado.pausado;

        let qtd = sorteadas.len();
        let (cor_ponto, titulo, subtitulo) = if estado.pausado {
            (COR_PONTO_ESPERA, "SORTEIO PAUSADO", format!("Pausado  ·  {qtd} / {TOTAL_SLOTS}"))
        } else {
            match fase {
                None | Some(FaseSorteio::Loading) => (
                    COR_PONTO_ESPERA,
                    "AGUARDANDO INÍCIO",
                    format!("Pressione ESPAÇO  ·  {qtd} / {TOTAL_SLOTS}"),
                ),
                Some(FaseSorteio::Finished) => (
                    COR_PONTO_FIM,
                    "RESULTADO OFICIAL",
                    format!("Sorteio concluído  ·  {qtd} / {TOTAL_SLOTS}"),
                ),
                Some(f) => (
                    COR_PONTO_VIVO,
                    "SORTEIO · AO VIVO",
                    format!("{}  ·  {qtd} / {TOTAL_SLOTS}", rotulo_fase_tv(f)),
                ),
            }
        };

        if let Ok(mut bg) = q_ponto.single_mut() {
            bg.0 = cor_ponto;
        }
        if let Ok(mut t) = q_titulo.single_mut() {
            **t = titulo.to_string();
        }
        if let Ok(mut s) = q_sub.single_mut() {
            **s = subtitulo;
        }

        let idx_ultima = qtd.checked_sub(1);
        for (slot, mut img) in &mut q_slots {
            if let Some(&num) = sorteadas.get(slot.indice) {
                if let Some(handle) = placar.sprites_bolas.get(&num) {
                    img.image = handle.clone();
                }
            } else {
                img.image = placar.slots_vazios[slot.indice].clone();
            }
        }
        for (moldura, mut bg) in &mut q_molduras {
            bg.0 = if idx_ultima == Some(moldura.indice) {
                COR_REALCE_ULTIMA
            } else {
                Color::NONE
            };
        }

        let mostrar_ordem = qtd >= TOTAL_SLOTS;
        if let Ok(mut vis) = q_ordem_box.single_mut() {
            *vis = if mostrar_ordem { Visibility::Inherited } else { Visibility::Hidden };
        }
        if mostrar_ordem && let Ok(mut txt) = q_ordem_txt.single_mut() {
            **txt = formatar_ordem_crescente(&sorteadas);
        }
    }
}

/// Marca uma vez o nó glTF `cam_mesa_cabeca` de cada globo (`GloboId`) para girar fisicamente com a bola.
pub(super) fn marcar_cabeca_camera_mesa(
    mut commands: Commands,
    nos: Query<(Entity, &Name), Without<CabecaCameraMesa>>,
    pais: Query<&ChildOf>,
    raizes: Query<&RaizGlobo3d>,
) {
    for (entidade, nome) in &nos {
        if nome.as_str() == "cam_mesa_cabeca"
            && let Some(id) = super::encontrar_globo_id(entidade, &pais, &raizes)
        {
            commands.entity(entidade).insert((CabecaCameraMesa, GloboId(id)));
        }
    }
}

/// Vincula a malha `tv_mesa_tela` de cada globo ao seu material `RenderTarget` dedicado (`G1..G6`).
#[allow(clippy::type_complexity)]
pub(super) fn marcar_telas_tv_mesa(
    mut commands: Commands,
    placar: Res<EstadoPlacarTv>,
    mut malhas: Query<
        (Entity, Option<&Name>, Option<&ChildOf>, &mut MeshMaterial3d<StandardMaterial>),
        Without<TelaTvMesa>,
    >,
    nomes_pais: Query<&Name>,
    pais: Query<&ChildOf>,
    raizes: Query<&RaizGlobo3d>,
) {
    for (entidade, nome_prop, pai_direto, mut mat) in &mut malhas {
        let eh_tela = nome_prop.is_some_and(|n| n.as_str() == "tv_mesa_tela")
            || pai_direto
                .and_then(|p| nomes_pais.get(p.parent()).ok())
                .is_some_and(|n| n.as_str() == "tv_mesa_tela");
        if !eh_tela {
            continue;
        }
        if let Some(id) = super::encontrar_globo_id(entidade, &pais, &raizes)
            && let Some(mat_tv) = placar.materiais_tv.get(id)
        {
            mat.0 = mat_tv.clone();
            commands.entity(entidade).insert((TelaTvMesa, GloboId(id)));
        }
    }
}

/// Atualiza o monitor HUD `CAM 2` (1 globo), as 1..6 câmeras de TV das mesas e as cabeças PTZ 3D.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_monitor_pip_tv(
    estado: Res<super::EstadoSorteio>,
    mut placar: ResMut<EstadoPlacarTv>,
    mut q_cam: Query<(&CameraCatracaPip, &mut Camera, &mut Transform), Without<CabecaCameraMesa>>,
    mut q_cabeca: Query<(&GloboId, &mut Transform), (With<CabecaCameraMesa>, Without<CameraCatracaPip>)>,
    mut q_card: Query<(&mut Visibility, &mut Node, &mut BackgroundColor), With<CardMonitorPip>>,
    mut q_icone: Query<&mut ImageNode, With<IconeBolaPip>>,
    mut q_ordem: Query<&mut Text, (With<TextoOrdemPip>, Without<TextoNumeroPip>, Without<TextoProgressoPip>)>,
    mut q_num: Query<&mut Text, (With<TextoNumeroPip>, Without<TextoOrdemPip>, Without<TextoProgressoPip>)>,
    mut q_prog: Query<&mut Text, (With<TextoProgressoPip>, Without<TextoOrdemPip>, Without<TextoNumeroPip>)>,
) {
    let n = estado.globos.len().clamp(1, MAX_GLOBOS);
    let rodizio = placar.rodizio_frame % n;
    placar.rodizio_frame = placar.rodizio_frame.wrapping_add(1);

    let (pip_vis, entrada, opacidade) = placar.monitores[0].animacao();
    let mostrar_pip = !estado.ocultar_toda_ui && n == 1 && placar.visivel && pip_vis;

    // Cada cabeça física 3D gira em coordenadas locais do seu globo em sincronia com a sua bola!
    for (gid, mut tf_cabeca) in &mut q_cabeca {
        if let Some(mon) = placar.monitores.get(gid.0) {
            *tf_cabeca = Transform::from_translation(PIVO_CAMERA_MESA).looking_at(mon.alvo_camera, Vec3::Y);
        }
    }

    // Cada globo `0..n` atualiza sua TV frontal a 60 FPS quando <= 2 capturam simultaneamente,
    // intercalando em 30 FPS (pares/ímpares) se 3..6 capturarem juntos para manter 58–60 FPS na tela principal,
    // e rodando em rodízio leve (1 ociosa por frame) fora da captura para nenhuma TV ficar apagada.
    let capturas_ativas = (0..n).filter(|&i| placar.monitores[i].ativo).count();
    let paridade = placar.rodizio_frame & 1;
    for (cam_pip, mut cam, mut tf) in &mut q_cam {
        let idx = cam_pip.globo;
        let Some(inst) = estado.globos.get(idx) else {
            cam.is_active = false;
            continue;
        };
        let mon = &placar.monitores[idx];
        let ativa_agora = if idx == 0 && mostrar_pip {
            true
        } else if mon.ativo {
            capturas_ativas <= 2 || (idx & 1) == paridade
        } else {
            capturas_ativas == 0 && rodizio == idx
        };
        cam.is_active = ativa_agora;
        if ativa_agora {
            let desloc = Vec3::X * inst.deslocamento_x;
            let pivo_mundo = PIVO_CAMERA_MESA + desloc;
            let alvo_mundo = mon.alvo_camera + desloc;
            let dir = (alvo_mundo - pivo_mundo).normalize_or(Vec3::NEG_X);
            let pos_lente = pivo_mundo + dir * AVANCO_LENTE_PIP_M;
            *tf = Transform::from_translation(pos_lente).looking_at(alvo_mundo, Vec3::Y);
        }
    }

    if let Ok((mut vis, mut node, mut bg)) = q_card.single_mut() {
        *vis = if mostrar_pip { Visibility::Inherited } else { Visibility::Hidden };
        if mostrar_pip {
            node.right = Val::Px(16.0 - (1.0 - entrada) * 70.0);
            bg.0 = Color::srgba(0.035, 0.072, 0.155, 0.92 * opacidade);
        }
    }

    if !mostrar_pip {
        return;
    }

    if let Some((ordem, numero)) = placar.monitores[0].bola_exibida {
        if let Ok(mut img) = q_icone.single_mut()
            && let Some(handle) = placar.sprites_bolas.get(&numero)
        {
            img.image = handle.clone();
        }
        if let Ok(mut t) = q_ordem.single_mut() {
            **t = format!("{ordem}ª DEZENA");
        }
        if let Ok(mut t) = q_num.single_mut() {
            **t = format!("BOLA {numero:02}");
        }
        if let Ok(mut t) = q_prog.single_mut() {
            **t = format!("{ordem} de {TOTAL_SLOTS}");
        }
    } else {
        if let Ok(mut img) = q_icone.single_mut() {
            img.image = placar.slots_vazios[0].clone();
        }
        if let Ok(mut t) = q_ordem.single_mut() {
            **t = "PREVIEW".to_string();
        }
        if let Ok(mut t) = q_num.single_mut() {
            **t = "CATRACA / CALHA".to_string();
        }
        if let Ok(mut t) = q_prog.single_mut() {
            **t = format!("{} de {TOTAL_SLOTS}", placar.ultimo_snapshot_sorteadas.len());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monitor_pip_abre_so_com_bola_na_cadeira_e_fecha_apos_saida() {
        let mut m = EstadoMonitorPip::default();
        assert!(!m.atualizar(&[], None, false, 0.016));
        assert!(!m.animacao().0);

        // Bola cai na cadeira/calha: monitor abre e rastreia a bola
        let pos_bola = Vec3::new(0.001, 0.736, 0.308);
        assert!(m.atualizar(&[49], Some((49, pos_bola)), false, 0.016));
        assert_eq!(m.bola_exibida, Some((1, 49)));
        assert!(m.animacao().0);

        // Permanece aberto durante os 3 segundos na cadeira
        assert!(!m.atualizar(&[49], Some((49, pos_bola)), false, 3.0));
        let (vis, ent, op) = m.animacao();
        assert!(vis && (ent - 1.0).abs() < 1e-4 && (op - 1.0).abs() < 1e-4);

        // Bola cai da cadeira para a bandeja: mantém breve cauda e depois desativa a câmera
        assert!(!m.atualizar(&[49], None, false, 0.25));
        assert!(m.animacao().0);
        assert!(!m.atualizar(&[49], None, false, CAUDA_SAIDA_PIP_S + TEMPO_FADE_PIP_S));
        assert!(!m.animacao().0);

        // Após fechar, a cabeça PTZ volta suavemente a mirar a catraca antes da próxima bola cair
        let dist_antes = m.alvo_camera.distance(ALVO_CATRACA_PIP);
        for _ in 0..90 {
            m.atualizar(&[49], None, false, 1.0 / 60.0);
        }
        let dist_depois = m.alvo_camera.distance(ALVO_CATRACA_PIP);
        assert!(
            dist_depois < 0.02 && dist_depois < dist_antes,
            "câmera deveria voltar suavemente à catraca: antes={dist_antes:.4}, depois={dist_depois:.4}"
        );

        // Reinício ([R]) limpa tudo
        assert!(m.atualizar(&[], None, false, 0.016));
        assert_eq!(m.bola_exibida, None);
        assert!(!m.animacao().0);
    }

    #[test]
    fn formatar_ordem_crescente_ordena_com_dois_digitos() {
        assert_eq!(
            formatar_ordem_crescente(&[45, 4, 59, 12, 38, 23]),
            "ORDEM CRESCENTE   ·   04  ·  12  ·  23  ·  38  ·  45  ·  59"
        );
    }

    #[test]
    fn textura_esfera_placar_gera_circulo_nitido_com_fundo_transparente() {
        let img = textura_esfera_placar(45, [0.12, 0.25, 0.78]);
        assert_eq!((img.width(), img.height()), (TAMANHO_SPRITE, TAMANHO_SPRITE));
        let dados = img.data.as_ref().expect("bytes da textura");
        assert_eq!(dados[3], 0);
        let cx = TAMANHO_SPRITE / 2;
        let cy = TAMANHO_SPRITE / 2;
        let x_anel = cx + (TAMANHO_SPRITE as f32 * 0.35) as u32;
        let idx_anel = ((cy * TAMANHO_SPRITE + x_anel) * 4) as usize;
        assert_eq!(dados[idx_anel + 3], 255);
        assert!(
            dados[idx_anel + 2] > dados[idx_anel] + 40,
            "anel deveria preservar o azul da bola 45: {:?}",
            &dados[idx_anel..idx_anel + 4]
        );
    }
}
