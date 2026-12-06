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
/// Pendurada embaixo do ponto mais baixo do aro da boca do globo, apontada fixa para a catraca (TASK-RF-054; antes
/// ficava sobre a mesa seguindo a bola). É a origem do nó `cam_mesa_cabeca` no `.glb`.
pub(super) const PIVO_CAMERA_MESA: Vec3 = Vec3::new(0.0, 0.9367, 0.2782);
/// Avanço da lente virtual da `CAM 2` à frente do pivô (a câmera pendurada no aro tem 70% do tamanho da antiga).
const AVANCO_LENTE_PIP_M: f32 = 0.050;
/// Alvo de espera/retorno da `CAM 2` (catraca sob o globo, pronta para a próxima bola cair).
/// Mira um pouco acima do eixo da catraca (antes 0,865 m), para a bola no bolso caber inteira (TASK-RF-054).
pub(super) const ALVO_CATRACA_PIP: Vec3 = Vec3::new(0.001, 0.905, 0.055);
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

/// Estado de animação suave por globo: quadrado de destaque da bola em exibição (calha/catraca)
/// e entrada animada (pop-in) de cada bola 2D ao cair na caixa coletora zig-zag.
#[derive(Debug, Clone)]
pub(super) struct AnimacaoPlacarGlobo {
    /// Progresso `[0..1]` do quadrado de destaque (expande quando há bola na calha/catraca, retrai ao cair na caixa).
    pub progresso_destaque: f32,
    /// Último número exibido no destaque (mantido durante o fade-out suave após a bola cair na caixa).
    pub numero_destaque: Option<usize>,
    /// Progresso `[0..1]` da entrada suave de cada um dos 6 slots da lista final.
    pub progresso_slots: [f32; TOTAL_SLOTS],
    /// Último número confirmado em cada slot (para disparar a animação somente na entrada de uma bola nova).
    pub numeros_slots: [Option<usize>; TOTAL_SLOTS],
}

impl Default for AnimacaoPlacarGlobo {
    fn default() -> Self {
        Self {
            progresso_destaque: 0.0,
            numero_destaque: None,
            progresso_slots: [1.0; TOTAL_SLOTS],
            numeros_slots: [None; TOTAL_SLOTS],
        }
    }
}

impl AnimacaoPlacarGlobo {
    /// Avança as animações do quadrado de destaque e dos 6 slots finais com `dt` real.
    pub fn atualizar(&mut self, bola_em_exibicao: Option<usize>, confirmadas_na_caixa: &[usize], dt_s: f32) {
        let dt = dt_s.max(0.0);
        if let Some(num) = bola_em_exibicao {
            self.numero_destaque = Some(num);
            self.progresso_destaque = (self.progresso_destaque + dt / 0.28).min(1.0);
        } else {
            self.progresso_destaque = (self.progresso_destaque - dt / 0.26).max(0.0);
            if self.progresso_destaque <= 0.001 {
                self.numero_destaque = None;
            }
        }

        for s in 0..TOTAL_SLOTS {
            let atual = confirmadas_na_caixa.get(s).copied();
            if atual != self.numeros_slots[s] {
                self.numeros_slots[s] = atual;
                self.progresso_slots[s] = if atual.is_some() { 0.0 } else { 1.0 };
            } else if atual.is_some() && self.progresso_slots[s] < 1.0 {
                self.progresso_slots[s] = (self.progresso_slots[s] + dt / 0.34).min(1.0);
            }
        }
    }

    /// Fator suavizado `[0..1]` para expansão/retração do quadrado de destaque (cubic ease-out).
    pub fn fator_destaque(&self) -> f32 {
        let t = self.progresso_destaque.clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }

    /// Escala suave de entrada da esfera 2D no slot `s` (pop-in suave com leve overshoot).
    pub fn escala_slot(&self, s: usize) -> f32 {
        let Some(p) = self.progresso_slots.get(s).copied() else {
            return 1.0;
        };
        if self.numeros_slots.get(s).copied().flatten().is_none() || p >= 1.0 {
            return 1.0;
        }
        let t = p.clamp(0.0, 1.0);
        // Ease-out-back suave: começa em 0,28 e assenta em 1,0 com leve respiro (máx ~1,07).
        let c1 = 1.15_f32;
        let c3 = c1 + 1.0;
        let back = 1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2);
        (0.28 + 0.72 * back).clamp(0.25, 1.08)
    }
}

/// Modo de exibição atual da tela 3D frontal de cada mesa (`tv_mesa_tela`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModoTelaTv {
    /// TVs da mesa desativadas no painel `[G]` -> tela escura apagada.
    Desligada,
    /// Bola na catraca/calha ou preview `[V]` ativo -> vídeo 3D ao vivo (`RenderTarget::Image`).
    AoVivo,
    /// Ociosa antes da 1ª bola cair na caixa -> tela 2D `"AGUARDANDO SORTEIO"` (`0 ms` de GPU).
    Aguardando,
    /// Ociosa após sorteio -> tela 2D `"BOLA SORTEADA"` com a última bola 2D colorida (`0 ms` de GPU).
    UltimaSorteada(usize),
}

/// Situação da catraca de um globo para a TV e a câmera: a última bola que já saiu dela (a catraca segura cada
/// bola por `espera_da_catraca_s`) e se a última capturada ainda está lá dentro.
/// O ciclo guarda o índice da bola (0 a 59); aqui sai o número (01 a 60).
fn situacao_da_catraca(globo: &Globe) -> (Option<usize>, bool) {
    let Some(ciclo) = globo.ciclo.as_ref() else {
        return (None, false);
    };
    let saiu = ciclo.sorteada_ha_pelo_menos(globo.config.ciclo.espera_da_catraca_s);
    let ultima = ciclo.sorteadas.last().copied();
    (saiu.map(|k| globo.numero(k)), ultima.is_some() && ultima != saiu)
}

/// Folga da câmera em volta da catraca aberta (TASK-RF-054). A abertura vem ~1 s depois do início de
/// "Preparando captura": a mistura desce de 1 a 0,30 em (1 - 0,30) × 1,4 s = 0,98 s antes de a gaveta abrir.
const FOLGA_CAMERA_NA_CATRACA_S: f64 = 1.0;

/// Janela da câmera na catraca: liga ao começar a preparar a captura (~1 s antes de abrir) e segue até
/// 1 s depois de a catraca fechar. Devolve o novo limite e se a câmera mostra a catraca agora.
fn janela_da_catraca(vista_ate: f64, tempo: f64, preparando: bool, aberta: bool) -> (f64, bool) {
    // Sorteio reiniciado: o relógio do globo volta, e um limite antigo não pode segurar a câmera.
    let mut ate = if vista_ate > tempo + FOLGA_CAMERA_NA_CATRACA_S { 0.0 } else { vista_ate };
    if preparando || aberta {
        ate = tempo + FOLGA_CAMERA_NA_CATRACA_S;
    }
    (ate, tempo < ate)
}

/// Número da última bola que já está na catraca há pelo menos `segundos`.
fn numero_ha_pelo_menos(globo: &Globe, segundos: f64) -> Option<usize> {
    globo.ciclo.as_ref().and_then(|c| c.sorteada_ha_pelo_menos(segundos)).map(|k| globo.numero(k))
}

/// Com a câmera da mesa desligada, quanto tempo a bola fica na catraca antes de o número ir para a TV.
const ESPERA_BOLA_2D_SEM_CAMERA_S: f64 = 1.0;

/// O que a TV de uma mesa mostra: apagada com as TVs desligadas; ao vivo só com a câmera ligada e uma
/// captura (ou o PiP) em andamento; senão, a última bola sorteada em 2D ou a tela de espera.
fn modo_da_tv(tvs_ligadas: bool, camera_ligada: bool, ao_vivo_pedido: bool, ultima_sorteada: Option<usize>) -> ModoTelaTv {
    if !tvs_ligadas {
        ModoTelaTv::Desligada
    } else if camera_ligada && ao_vivo_pedido {
        ModoTelaTv::AoVivo
    } else if let Some(bola) = ultima_sorteada {
        ModoTelaTv::UltimaSorteada(bola)
    } else {
        ModoTelaTv::Aguardando
    }
}

/// Recursos e cache de sprites 2D + texturas/materiais RenderTarget das 1..6 TVs frontais e `CAM 2`.
#[derive(Resource)]
pub(super) struct EstadoPlacarTv {
    pub visivel: bool,
    pub preview_camera: bool,
    pub monitores: [EstadoMonitorPip; MAX_GLOBOS],
    pub animacoes: [AnimacaoPlacarGlobo; MAX_GLOBOS],
    texturas_tv: [Handle<Image>; MAX_GLOBOS],
    materiais_tv: [Handle<StandardMaterial>; MAX_GLOBOS],
    tela_aguardando: Handle<Image>,
    telas_tv_bolas: HashMap<usize, Handle<Image>>,
    modo_tv: [ModoTelaTv; MAX_GLOBOS],
    rodizio_frame: usize,
    slots_vazios: [Handle<Image>; TOTAL_SLOTS],
    sprites_bolas: HashMap<usize, Handle<Image>>,
    ultimo_snapshot_sorteadas: Vec<usize>,
    ultima_bola_exibida: Option<usize>,
    ultima_fase: Option<FaseSorteio>,
    ultimo_pausado: bool,
    ultimo_aguardando_clima: bool,
    /// Até quando (relógio de cada globo) a câmera fica na catraca: 1 s depois de ela fechar.
    vista_da_catraca_ate: [f64; MAX_GLOBOS],
}

impl EstadoPlacarTv {
    pub(super) fn slot_vazio(&self, indice: usize) -> Handle<Image> {
        self.slots_vazios[indice.min(TOTAL_SLOTS - 1)].clone()
    }

    pub(super) fn obter_ou_criar_sprite(
        &mut self,
        numero: usize,
        cor: [f32; 3],
        imagens: &mut Assets<Image>,
    ) -> Handle<Image> {
        self.sprites_bolas
            .entry(numero)
            .or_insert_with(|| imagens.add(textura_esfera_placar(numero, cor)))
            .clone()
    }

    fn obter_ou_criar_tela_tv_bola(
        &mut self,
        numero: usize,
        cor: [f32; 3],
        imagens: &mut Assets<Image>,
    ) -> Handle<Image> {
        self.telas_tv_bolas
            .entry(numero)
            .or_insert_with(|| imagens.add(textura_tv_bola_sorteada(numero, cor)))
            .clone()
    }
}

/// Marca a câmera secundária 3D posicionada na mini câmera da mesa do globo `globo` (Render-to-Texture).
#[derive(Component)]
pub(super) struct CameraCatracaPip {
    pub globo: usize,
}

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

/// Quadrado animado de destaque (antes das 6 bolinhas) no placar inferior de 1 globo.
#[derive(Component)]
pub(super) struct DestaqueGloboPrincipalUi;

#[derive(Component)]
pub(super) struct ImagemDestaqueGloboPrincipal;

#[derive(Component)]
pub(super) struct SlotBolaPlacar {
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

/// Matriz compacta 5×7 para textos nítidos em telas 2D das TVs das mesas (sem dependência externa).
fn glifo_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'B' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'F' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000],
        'G' => [0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110],
        'I' => [0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001],
        'O' => [0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        'R' => [0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001],
        'S' => [0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110],
        'T' => [0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100],
        'U' => [0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110],
        '0' => [0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110],
        _ => [0; 7],
    }
}

/// Desenha uma linha de texto centralizada no buffer RGBA (`larg × alt`) com escala inteira.
fn desenhar_texto_tv(
    dados: &mut [u8],
    larg: u32,
    alt: u32,
    texto: &str,
    y_topo: u32,
    escala: u32,
    cor: [u8; 3],
) {
    let chars: Vec<char> = texto.chars().collect();
    if chars.is_empty() {
        return;
    }
    let passo_x = 6 * escala;
    let largura_total = chars.len() as u32 * passo_x - escala;
    let x_ini = larg.saturating_sub(largura_total) / 2;

    for (ci, ch) in chars.iter().enumerate() {
        let g = glifo_5x7(*ch);
        let ox = x_ini + ci as u32 * passo_x;
        for (row, &bits) in g.iter().enumerate() {
            for col in 0..5u32 {
                if (bits & (1 << (4 - col))) == 0 {
                    continue;
                }
                for dy in 0..escala {
                    let py = y_topo + row as u32 * escala + dy;
                    if py >= alt {
                        continue;
                    }
                    for dx in 0..escala {
                        let px = ox + col * escala + dx;
                        if px >= larg {
                            continue;
                        }
                        let i = ((py * larg + px) * 4) as usize;
                        dados[i] = cor[0];
                        dados[i + 1] = cor[1];
                        dados[i + 2] = cor[2];
                        dados[i + 3] = 255;
                    }
                }
            }
        }
    }
}

/// Fundo broadcast safira escuro com filetes dourado (topo) e ciano (base) para as TVs 2D das mesas.
fn criar_fundo_tela_tv(larg: u32, alt: u32) -> Vec<u8> {
    let mut dados = vec![0u8; (larg * alt * 4) as usize];
    let cx = larg as f32 * 0.5;
    let cy = alt as f32 * 0.52;
    let max_d = cx.hypot(cy);
    for y in 0..alt {
        for x in 0..larg {
            let idx = ((y * larg + x) * 4) as usize;
            if y < 6 {
                dados[idx..idx + 4].copy_from_slice(&[235, 198, 122, 255]);
                continue;
            }
            if y >= alt - 6 {
                dados[idx..idx + 4].copy_from_slice(&[92, 212, 255, 255]);
                continue;
            }
            let d = ((x as f32 - cx).hypot(y as f32 - cy) / max_d).clamp(0.0, 1.0);
            let brilho = (1.0 - d * d).max(0.0);
            let r = (10.0 + 18.0 * brilho) as u8;
            let g = (22.0 + 38.0 * brilho) as u8;
            let b = (48.0 + 66.0 * brilho) as u8;
            dados[idx..idx + 4].copy_from_slice(&[r, g, b, 255]);
        }
    }
    dados
}

/// Tela 2D estática `"AGUARDANDO SORTEIO"` exibida nas TVs antes da 1ª bola (`0 ms` de GPU).
fn textura_tv_aguardando() -> Image {
    let (larg, alt) = (PIP_LARGURA, PIP_ALTURA);
    let mut dados = criar_fundo_tela_tv(larg, alt);
    desenhar_texto_tv(&mut dados, larg, alt, "AGUARDANDO", 104, 5, [238, 202, 124]);
    desenhar_texto_tv(&mut dados, larg, alt, "SORTEIO", 158, 5, [215, 236, 255]);
    Image::new(
        Extent3d { width: larg, height: alt, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dados,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Tela 2D broadcast `"BOLA SORTEADA"` com a esfera 2D colorida da última bola confirmada na caixa
/// (`0 ms` de GPU fora da captura, gerada no máximo 1× por número).
pub(super) fn textura_tv_bola_sorteada(numero: usize, cor: [f32; 3]) -> Image {
    let (larg, alt) = (PIP_LARGURA, PIP_ALTURA);
    let mut dados = criar_fundo_tela_tv(larg, alt);
    desenhar_texto_tv(&mut dados, larg, alt, "BOLA SORTEADA", 24, 4, [242, 206, 126]);

    // Compõe o sprite 2D HD da esfera colorida centralizado na TV (`160×160` sobre `480×300`).
    let sprite = textura_esfera_placar(numero, cor);
    if let Some(sp) = sprite.data.as_ref() {
        let ox = (larg - TAMANHO_SPRITE) / 2;
        let oy = 76;
        for sy in 0..TAMANHO_SPRITE {
            let dy = oy + sy;
            if dy >= alt {
                continue;
            }
            for sx in 0..TAMANHO_SPRITE {
                let dx = ox + sx;
                if dx >= larg {
                    continue;
                }
                let si = ((sy * TAMANHO_SPRITE + sx) * 4) as usize;
                let a = sp[si + 3] as f32 / 255.0;
                if a <= 0.004 {
                    continue;
                }
                let di = ((dy * larg + dx) * 4) as usize;
                for c in 0..3 {
                    let fg = sp[si + c] as f32;
                    let bg = dados[di + c] as f32;
                    dados[di + c] = (bg + (fg - bg) * a).clamp(0.0, 255.0) as u8;
                }
                dados[di + 3] = 255;
            }
        }
    }

    let legenda = format!("BOLA {numero:02}");
    desenhar_texto_tv(&mut dados, larg, alt, &legenda, 250, 4, [242, 246, 255]);

    Image::new(
        Extent3d { width: larg, height: alt, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dados,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Monta o placar televisivo (barra inferior fixa + monitor `CAM 2` PiP + 1..6 câmeras/TVs das mesas)
/// e devolve os handles dos 6 slots vazios numerados para reuso imediato no placar lateral multi-globo.
pub(super) fn montar_placar_tv(
    commands: &mut Commands,
    imagens: &mut Assets<Image>,
    materiais: &mut Assets<StandardMaterial>,
    fonte: Handle<Font>,
    cubemap_ibl: Handle<Image>,
    visivel_inicial: bool,
) -> [Handle<Image>; TOTAL_SLOTS] {
    let slots_vazios = std::array::from_fn(|i| imagens.add(textura_slot_vazio(i + 1)));
    let tela_aguardando = imagens.add(textura_tv_aguardando());
    let texturas_tv: [Handle<Image>; MAX_GLOBOS] = std::array::from_fn(|i| {
        if i == 0 {
            imagens.add(criar_textura_pip(PIP_LARGURA, PIP_ALTURA))
        } else {
            imagens.add(criar_textura_pip(TV_EXTRA_LARGURA, TV_EXTRA_ALTURA))
        }
    });
    let materiais_tv: [Handle<StandardMaterial>; MAX_GLOBOS] = std::array::from_fn(|_| {
        materiais.add(StandardMaterial {
            // Começa exibindo a tela 2D estática `"AGUARDANDO SORTEIO"` (`0 ms` de GPU até a captura).
            base_color: Color::linear_rgb(1.16, 1.16, 1.16),
            base_color_texture: Some(tela_aguardando.clone()),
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

            // Corpo principal da barra inferior (largura acompanha suavemente a abertura do quadrado de destaque)
            raiz.spawn((
                Node {
                    height: Val::Px(90.0),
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
                    height: Val::Px(87.0),
                    padding: UiRect {
                        left: Val::Px(18.0),
                        right: Val::Px(18.0),
                        top: Val::Px(8.0),
                        bottom: Val::Px(8.0),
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

                    // Quadrado animado de destaque (1 globo): fica à esquerda do traço separador,
                    // ao lado de "SORTEIO · AO VIVO" com margem limpa, separando destaque da lista final.
                    linha
                        .spawn((
                            Node {
                                display: Display::None,
                                width: Val::Px(0.0),
                                height: Val::Px(70.0),
                                margin: UiRect::left(Val::Px(0.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(2.0)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.08, 0.17, 0.32, 0.0)),
                            BorderColor::all(Color::srgba(0.96, 0.80, 0.44, 0.0)),
                            DestaqueGloboPrincipalUi,
                        ))
                        .with_children(|dest| {
                            dest.spawn((
                                ImageNode::new(slots_vazios[0].clone()),
                                Node {
                                    width: Val::Px(0.0),
                                    height: Val::Px(0.0),
                                    ..default()
                                },
                                ImagemDestaqueGloboPrincipal,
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

                    // 6 esferas limpas da lista final (à direita do traço separador)
                    linha
                        .spawn(Node {
                            width: Val::Px(422.0),
                            height: Val::Px(62.0),
                            flex_shrink: 0.0,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|slots| {
                            for (i, sprite_vazio) in slots_vazios.iter().enumerate() {
                                slots
                                    .spawn(Node {
                                        width: Val::Px(62.0),
                                        height: Val::Px(62.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|moldura| {
                                        moldura.spawn((
                                            ImageNode::new(sprite_vazio.clone()),
                                            Node {
                                                width: Val::Px(56.0),
                                                height: Val::Px(56.0),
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

    let retorno_slots = slots_vazios.clone();
    commands.insert_resource(EstadoPlacarTv {
        visivel: visivel_inicial,
        preview_camera: false,
        monitores: std::array::from_fn(|_| EstadoMonitorPip::default()),
        animacoes: std::array::from_fn(|_| AnimacaoPlacarGlobo::default()),
        texturas_tv,
        materiais_tv,
        tela_aguardando,
        telas_tv_bolas: HashMap::new(),
        modo_tv: [ModoTelaTv::Aguardando; MAX_GLOBOS],
        rodizio_frame: 0,
        slots_vazios,
        sprites_bolas: HashMap::new(),
        ultimo_snapshot_sorteadas: Vec::new(),
        ultima_bola_exibida: None,
        ultima_fase: None,
        ultimo_pausado: false,
        ultimo_aguardando_clima: false,
        vista_da_catraca_ate: [0.0; MAX_GLOBOS],
    });
    retorno_slots
}

/// Localiza se há alguma bolinha na "cadeira" (catraca ou calha em V sob exibição de 3 s) em um globo.
pub(super) fn detectar_bola_na_cadeira_globo(globo: &Globe) -> Option<(usize, Vec3)> {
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

/// Retorna, na ordem cronológica de sorteio, apenas as bolas que **já caíram da calha para dentro
/// da caixa coletora zig-zag** (`Lugar::Canaleta` ou `Lugar::Bandeja`), mantendo fora da lista final
/// a bola que ainda está em exibição na catraca/calha.
pub(super) fn bolas_confirmadas_na_caixa(globo: &Globe) -> Vec<usize> {
    let y_mesa = globo.config.medidas().y_mesa;
    globo
        .numeros_sorteados()
        .into_iter()
        .filter(|&num| {
            let Some(b) = globo.scene.balls.get(num.saturating_sub(1)) else {
                return false;
            };
            matches!(globo.config.lugar(b.kin.pos), Lugar::Canaleta | Lugar::Bandeja)
                || b.kin.pos.y < y_mesa - 0.004
        })
        .collect()
}

/// Atualiza a barra inferior de transmissão, animações 2D (quadrado de destaque + 6 slots) e o estado das 1..6 câmeras.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_barra_placar_tv(
    time_real: Res<Time<Real>>,
    estado: Res<super::EstadoSorteio>,
    mut placar: ResMut<EstadoPlacarTv>,
    mut imagens: ResMut<Assets<Image>>,
    mut q_raiz: Query<&mut Visibility, (With<RaizPlacarTv>, Without<FaixaOrdemCrescente>)>,
    mut q_ordem_box: Query<&mut Visibility, (With<FaixaOrdemCrescente>, Without<RaizPlacarTv>)>,
    mut q_ordem_txt: Query<&mut Text, (With<TextoOrdemCrescente>, Without<TextoTituloPlacar>, Without<TextoSubstatusPlacar>)>,
    mut q_ponto: Query<&mut BackgroundColor, (With<PontoStatusAoVivo>, Without<DestaqueGloboPrincipalUi>)>,
    mut q_titulo: Query<&mut Text, (With<TextoTituloPlacar>, Without<TextoOrdemCrescente>, Without<TextoSubstatusPlacar>)>,
    mut q_sub: Query<&mut Text, (With<TextoSubstatusPlacar>, Without<TextoOrdemCrescente>, Without<TextoTituloPlacar>)>,
    mut q_destaque: Query<
        (&mut Node, &mut BackgroundColor, &mut BorderColor),
        (
            With<DestaqueGloboPrincipalUi>,
            Without<PontoStatusAoVivo>,
            Without<ImagemDestaqueGloboPrincipal>,
            Without<SlotBolaPlacar>,
        ),
    >,
    mut q_img_destaque: Query<
        (&mut ImageNode, &mut Node),
        (
            With<ImagemDestaqueGloboPrincipal>,
            Without<DestaqueGloboPrincipalUi>,
            Without<SlotBolaPlacar>,
        ),
    >,
    mut q_slots: Query<
        (&SlotBolaPlacar, &mut ImageNode, &mut Node),
        (Without<DestaqueGloboPrincipalUi>, Without<ImagemDestaqueGloboPrincipal>),
    >,
) {
    let vis_raiz = if placar.visivel && !estado.ocultar_toda_ui && estado.globos.len() == 1 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if let Ok(mut vis) = q_raiz.single_mut()
        && *vis != vis_raiz
    {
        *vis = vis_raiz;
    }

    let dt_real = time_real.delta_secs();
    let preview = placar.preview_camera;
    let mut mudou_captura = false;
    let mut bola_na_cadeira_g0 = None;
    let mut confirmadas_g0 = Vec::new();
    for idx in 0..MAX_GLOBOS {
        if let Some(inst) = estado.globos.get(idx) {
            let sort_i = inst.globo.numeros_sorteados();
            let confirmadas_i = bolas_confirmadas_na_caixa(&inst.globo);
            let bola_i = detectar_bola_na_cadeira_globo(&inst.globo);
            let mudou_i = placar.monitores[idx].atualizar(&sort_i, bola_i, preview, dt_real);
            placar.animacoes[idx].atualizar(bola_i.map(|(n, _)| n), &confirmadas_i, dt_real);
            if idx == 0 {
                bola_na_cadeira_g0 = bola_i;
                confirmadas_g0 = confirmadas_i;
                mudou_captura = mudou_i;
            }
        } else {
            placar.animacoes[idx] = AnimacaoPlacarGlobo::default();
        }
    }

    let fase = estado.globo_principal().estado();
    let num_exibida_g0 = bola_na_cadeira_g0.map(|(n, _)| n);

    // Garante sprite em cache para cada bola confirmada ou em exibição no G1 (gera no máximo 1× por número).
    for &num in &confirmadas_g0 {
        let cor = estado.globo_principal().config.cor_da_bola(num);
        placar.obter_ou_criar_sprite(num, cor, &mut imagens);
    }
    if let Some(num) = num_exibida_g0 {
        let cor = estado.globo_principal().config.cor_da_bola(num);
        placar.obter_ou_criar_sprite(num, cor, &mut imagens);
    }

    if mudou_captura
        || confirmadas_g0 != placar.ultimo_snapshot_sorteadas
        || num_exibida_g0 != placar.ultima_bola_exibida
        || fase != placar.ultima_fase
        || estado.pausado != placar.ultimo_pausado
        || estado.aguardando_clima() != placar.ultimo_aguardando_clima
    {
        placar.ultimo_snapshot_sorteadas = confirmadas_g0.clone();
        placar.ultima_bola_exibida = num_exibida_g0;
        placar.ultima_fase = fase;
        placar.ultimo_pausado = estado.pausado;
        placar.ultimo_aguardando_clima = estado.aguardando_clima();

        let qtd = confirmadas_g0.len();
        let (cor_ponto, titulo, subtitulo) = if estado.pausado {
            (COR_PONTO_ESPERA, "SORTEIO PAUSADO", format!("Pausado  ·  {qtd} / {TOTAL_SLOTS}"))
        } else if let Some(num_ex) = num_exibida_g0 {
            (
                COR_PONTO_VIVO,
                "SORTEIO · AO VIVO",
                format!("Exibindo bola {num_ex:02}  ·  {qtd} / {TOTAL_SLOTS}"),
            )
        } else {
            match fase {
                None | Some(FaseSorteio::Loading) if estado.aguardando_clima() => (
                    COR_PONTO_ESPERA,
                    "AGUARDANDO CLIMA",
                    format!("Consultando o clima de {}  ·  {qtd} / {TOTAL_SLOTS}", estado.localidade_atual.rotulo_curto()),
                ),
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

        for (slot, mut img, _) in &mut q_slots {
            if let Some(&num) = confirmadas_g0.get(slot.indice) {
                if let Some(handle) = placar.sprites_bolas.get(&num) {
                    img.image = handle.clone();
                }
            } else {
                img.image = placar.slots_vazios[slot.indice].clone();
            }
        }

        let mostrar_ordem = qtd >= TOTAL_SLOTS;
        if let Ok(mut vis) = q_ordem_box.single_mut() {
            *vis = if mostrar_ordem { Visibility::Inherited } else { Visibility::Hidden };
        }
        if mostrar_ordem && let Ok(mut txt) = q_ordem_txt.single_mut() {
            **txt = formatar_ordem_crescente(&confirmadas_g0);
        }
    }

    // Quadrado animado de destaque no placar inferior (1 globo): fica à esquerda do traço separador,
    // ao lado de "SORTEIO · AO VIVO" com margem limpa, expandindo na calha e retraindo ao cair na caixa.
    let f_dest = placar.animacoes[0].fator_destaque();
    if let Ok((mut node, mut bg, mut borda)) = q_destaque.single_mut() {
        if f_dest <= 0.005 {
            if node.display != Display::None {
                node.display = Display::None;
                node.width = Val::Px(0.0);
                node.margin = UiRect::axes(Val::Px(0.0), Val::Px(0.0));
            }
        } else {
            let w = Val::Px(70.0 * f_dest);
            let h = Val::Px(70.0);
            let m = UiRect {
                left: Val::Px(4.0 * f_dest),
                right: Val::Px(4.0 * f_dest),
                ..default()
            };
            let cor_bg = Color::srgba(0.08, 0.17, 0.32, 0.94 * f_dest);
            let cor_borda = BorderColor::all(Color::srgba(0.96, 0.80, 0.44, 0.94 * f_dest));
            if node.display != Display::Flex || node.width != w || node.height != h || node.margin != m {
                node.display = Display::Flex;
                node.width = w;
                node.height = h;
                node.margin = m;
            }
            if bg.0 != cor_bg {
                bg.0 = cor_bg;
            }
            if *borda != cor_borda {
                *borda = cor_borda;
            }
        }
    }
    if let Ok((mut img, mut node)) = q_img_destaque.single_mut() {
        if f_dest > 0.005
            && let Some(num) = placar.animacoes[0].numero_destaque
        {
            let cor = estado.globo_principal().config.cor_da_bola(num);
            let h = placar.obter_ou_criar_sprite(num, cor, &mut imagens);
            if img.image != h {
                img.image = h;
            }
            let tam = Val::Px((62.0 * f_dest).clamp(0.0, 64.0));
            if node.width != tam || node.height != tam {
                node.width = tam;
                node.height = tam;
            }
        } else if node.width != Val::Px(0.0) || node.height != Val::Px(0.0) {
            node.width = Val::Px(0.0);
            node.height = Val::Px(0.0);
        }
    }

    // Aplica escala suave de entrada (pop-in) nas bolas 2D do placar clássico ao caírem na caixa.
    for (slot, _, mut node) in &mut q_slots {
        let tam = Val::Px((56.0 * placar.animacoes[0].escala_slot(slot.indice)).clamp(16.0, 60.0));
        if node.width != tam || node.height != tam {
            node.width = tam;
            node.height = tam;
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

/// Atualiza o monitor HUD `CAM 2` (1 globo), as 1..6 câmeras sob demanda (`0 ms` ociosas),
/// os materiais das TVs frontais (`AoVivo` / `"BOLA SORTEADA"` / `"AGUARDANDO"` / `Desligada`)
/// e a rotação física das mini câmeras PTZ.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_monitor_pip_tv(
    estado: Res<super::EstadoSorteio>,
    config_grafica: Res<super::graficos_ui::ConfigGrafica>,
    mut placar: ResMut<EstadoPlacarTv>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    mut imagens: ResMut<Assets<Image>>,
    mut q_cam: Query<(&CameraCatracaPip, &mut Camera, &mut Transform)>,
    mut q_card: Query<(&mut Visibility, &mut Node, &mut BackgroundColor), With<CardMonitorPip>>,
    mut q_icone: Query<&mut ImageNode, With<IconeBolaPip>>,
    mut q_ordem: Query<&mut Text, (With<TextoOrdemPip>, Without<TextoNumeroPip>, Without<TextoProgressoPip>)>,
    mut q_num: Query<&mut Text, (With<TextoNumeroPip>, Without<TextoOrdemPip>, Without<TextoProgressoPip>)>,
    mut q_prog: Query<&mut Text, (With<TextoProgressoPip>, Without<TextoOrdemPip>, Without<TextoNumeroPip>)>,
) {
    let n = estado.globos.len().clamp(1, MAX_GLOBOS);
    // TVs e câmera da mesa se desligam em separado (TASK-RF-054): sem câmera, as TVs mostram as bolas em 2D.
    let tvs_ligadas = config_grafica.cameras_tv;
    let cameras_ligadas = config_grafica.camera_mesa;
    placar.rodizio_frame = placar.rodizio_frame.wrapping_add(1);

    // A câmera fica fixa na catraca: o vídeo vale de ~1 s antes de ela abrir até 1 s depois de fechar.
    let mut janela = [false; MAX_GLOBOS];
    for (idx, inst) in estado.globos.iter().enumerate().take(MAX_GLOBOS) {
        let preparando = inst.globo.estado() == Some(FaseSorteio::SlowingForCapture);
        let aberta = inst.globo.angulo_catraca().abs() > 1e-4;
        let (ate, ver) = janela_da_catraca(placar.vista_da_catraca_ate[idx], inst.globo.tempo, preparando, aberta);
        placar.vista_da_catraca_ate[idx] = ate;
        janela[idx] = ver;
    }
    let na_catraca = |idx: usize| janela.get(idx).copied().unwrap_or(false);
    let (_, entrada, opacidade) = placar.monitores[0].animacao();
    let mostrar_pip = cameras_ligadas && !estado.ocultar_toda_ui && n == 1 && placar.visivel && na_catraca(0);

    // 1. Câmeras secundárias sob demanda:
    //    - `camera_mesa == false` -> TODAS desligadas (`0,00 ms` GPU); com as TVs desligadas, só o PiP liga.
    //    - Ociosa (`!mon.ativo`) -> desligada (`0,00 ms` GPU; TV exibe tela 2D `"BOLA SORTEADA"` ou `"AGUARDANDO"`).
    //    - Captura ativa (`mon.ativo`) -> 60 FPS (até 2 capturas) ou 30 FPS intercalado (3..6 capturas simultâneas).
    let capturas_ativas = if cameras_ligadas {
        (0..n).filter(|&i| na_catraca(i)).count()
    } else {
        0
    };
    let paridade = placar.rodizio_frame & 1;
    for (cam_pip, mut cam, mut tf) in &mut q_cam {
        let idx = cam_pip.globo;
        let Some(inst) = estado.globos.get(idx) else {
            if cam.is_active {
                cam.is_active = false;
            }
            continue;
        };
        if !cameras_ligadas {
            if cam.is_active {
                cam.is_active = false;
            }
            continue;
        }
        let ativa_agora = if idx == 0 && mostrar_pip {
            true
        } else if tvs_ligadas && na_catraca(idx) {
            capturas_ativas <= 2 || (idx & 1) == paridade
        } else {
            false
        };
        if cam.is_active != ativa_agora {
            cam.is_active = ativa_agora;
        }
        if ativa_agora {
            let desloc = Vec3::X * inst.deslocamento_x;
            let pivo_mundo = PIVO_CAMERA_MESA + desloc;
            let alvo_mundo = ALVO_CATRACA_PIP + desloc;
            let dir = (alvo_mundo - pivo_mundo).normalize_or(Vec3::NEG_X);
            let pos_lente = pivo_mundo + dir * AVANCO_LENTE_PIP_M;
            *tf = Transform::from_translation(pos_lente).looking_at(alvo_mundo, Vec3::Y);
        }
    }

    // 2. Atualiza a textura/estado de cada TV 3D frontal apenas quando o modo muda (zero re-extração à toa).
    for idx in 0..MAX_GLOBOS {
        let novo_modo = match estado.globos.get(idx) {
            Some(inst) => {
                // Sem câmera, o número aparece 1 s depois de a bola cair na catraca. Com câmera (fixa na catraca),
                // a TV mostra a bola ao vivo lá dentro e passa ao número em 2D assim que ela sai.
                let (saiu_da_catraca, _) = situacao_da_catraca(&inst.globo);
                let um_segundo = numero_ha_pelo_menos(&inst.globo, ESPERA_BOLA_2D_SEM_CAMERA_S);
                let na_caixa = bolas_confirmadas_na_caixa(&inst.globo).last().copied();
                modo_da_tv(
                    tvs_ligadas,
                    cameras_ligadas,
                    na_catraca(idx),
                    if cameras_ligadas { saiu_da_catraca.or(na_caixa) } else { um_segundo.or(na_caixa) },
                )
            }
            None => ModoTelaTv::Desligada,
        };

        if novo_modo == placar.modo_tv[idx] {
            continue;
        }
        placar.modo_tv[idx] = novo_modo;
        let textura_alvo = match novo_modo {
            ModoTelaTv::Desligada => None,
            ModoTelaTv::AoVivo => Some(placar.texturas_tv[idx].clone()),
            ModoTelaTv::Aguardando => Some(placar.tela_aguardando.clone()),
            ModoTelaTv::UltimaSorteada(num) => {
                let cor = estado
                    .globos
                    .get(idx)
                    .map_or([0.93, 0.90, 0.82], |g| g.globo.config.cor_da_bola(num));
                Some(placar.obter_ou_criar_tela_tv_bola(num, cor, &mut imagens))
            }
        };
        if let Some(mut mat) = materiais.get_mut(&placar.materiais_tv[idx]) {
            if let Some(tex) = textura_alvo {
                mat.base_color = Color::linear_rgb(1.16, 1.16, 1.16);
                mat.base_color_texture = Some(tex);
            } else {
                mat.base_color = Color::srgb(0.014, 0.018, 0.028);
                mat.base_color_texture = None;
            }
        }
    }

    if let Ok((mut vis, mut node, mut bg)) = q_card.single_mut() {
        let vis_card = if mostrar_pip { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != vis_card {
            *vis = vis_card;
        }
        if mostrar_pip {
            let right = Val::Px(16.0 - (1.0 - entrada) * 70.0);
            if node.right != right {
                node.right = right;
            }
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
    fn pivo_da_camera_coincide_com_o_no_do_glb() {
        let glb = std::fs::read("assets/sorteio/globo_stresa_th.glb").expect("globo_stresa_th.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        let no = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == "cam_mesa_cabeca").expect("cam_mesa_cabeca");
        let t = &no["translation"];
        let origem = Vec3::new(t[0].as_f64().unwrap() as f32, t[1].as_f64().unwrap() as f32, t[2].as_f64().unwrap() as f32);
        assert!(origem.distance(PIVO_CAMERA_MESA) < 1e-4, "nó em {origem:?}, pivô do Rust em {PIVO_CAMERA_MESA:?}");
    }

    #[test]
    fn tv_mostra_bolas_em_2d_com_a_camera_desligada() {
        assert_eq!(modo_da_tv(true, true, true, Some(7)), ModoTelaTv::AoVivo);
        assert_eq!(modo_da_tv(true, false, true, Some(7)), ModoTelaTv::UltimaSorteada(7));
        assert_eq!(modo_da_tv(true, false, true, None), ModoTelaTv::Aguardando);
        assert_eq!(modo_da_tv(false, true, true, Some(7)), ModoTelaTv::Desligada);
        assert_eq!(modo_da_tv(true, true, false, Some(3)), ModoTelaTv::UltimaSorteada(3));
    }

    #[test]
    fn camera_ve_a_catraca_de_antes_de_abrir_ate_depois_de_fechar() {
        let mut ate = 0.0;
        let mut ver = |t: f64, preparando: bool, aberta: bool| {
            let (novo, v) = janela_da_catraca(ate, t, preparando, aberta);
            ate = novo;
            v
        };
        assert!(!ver(10.0, false, false), "misturando: sem câmera");
        assert!(ver(11.0, true, false), "preparando a captura: câmera já liga");
        assert!(ver(12.0, false, true), "aberta");
        assert!(ver(14.9, false, true), "segura a bola aberta");
        assert!(ver(15.5, false, false), "fechou em 14,9 s: ainda 1 s de imagem");
        assert!(!ver(16.0, false, false), "1 s depois de fechar, corta");
        assert!(!ver(0.5, false, false), "sorteio reiniciado: o limite antigo não segura a câmera");
    }

    /// O ciclo guarda índices de bola (0 a 59); a TV precisa do número (01 a 60). Antes, mostrava o índice:
    /// um número a menos, às vezes de bola não sorteada.
    #[test]
    fn tv_usa_o_numero_da_bola_e_nao_o_indice() {
        use crate::physics::globe::carregar_config;
        use crate::physics::sorteio::CicloSorteio;
        let config = carregar_config();
        let espera = config.ciclo.espera_da_catraca_s;
        let mut globo = Globe::vazio(config.clone(), 1);
        let mut ciclo = CicloSorteio::novo(config.ciclo.clone(), true);
        ciclo.sorteadas = vec![0, 41];
        ciclo.instantes_das_capturas = vec![1.0, 20.0];
        ciclo.tempo = 20.0 + espera + 0.1;
        globo.ciclo = Some(ciclo);
        assert_eq!(situacao_da_catraca(&globo).0, Some(42), "a bola de índice 41 é a de número 42");
        assert_eq!(numero_ha_pelo_menos(&globo, 1.0), Some(42));
        globo.ciclo.as_mut().unwrap().tempo = 20.5;
        assert_eq!(situacao_da_catraca(&globo), (Some(1), true), "a 42 ainda está na catraca; a última que saiu é a 01");
    }

    /// A cabeça desenhada no `.glb` aponta, fixa, para a catraca, como a câmera de vídeo (TASK-RF-054).
    #[test]
    fn cabeca_da_camera_aponta_para_a_catraca() {
        let glb = std::fs::read("assets/sorteio/globo_stresa_th.glb").expect("globo_stresa_th.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        let no = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == "cam_mesa_cabeca").expect("cam_mesa_cabeca");
        let r = &no["rotation"];
        let rotacao = Quat::from_xyzw(r[0].as_f64().unwrap() as f32, r[1].as_f64().unwrap() as f32, r[2].as_f64().unwrap() as f32, r[3].as_f64().unwrap() as f32);
        let frente = rotacao * Vec3::NEG_Z;
        let para_catraca = (ALVO_CATRACA_PIP - PIVO_CAMERA_MESA).normalize();
        assert!(frente.dot(para_catraca) > 0.999, "cabeça aponta para {frente:?}, catraca em {para_catraca:?}");
    }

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

    #[test]
    fn animacao_placar_destaque_expande_na_calha_e_retrai_ao_cair_na_caixa() {
        let mut anim = AnimacaoPlacarGlobo::default();
        assert_eq!(anim.fator_destaque(), 0.0);
        assert_eq!(anim.numero_destaque, None);

        // 1. Bola 49 sai do globo e fica na calha (ainda NÃO entrou na caixa): destaque expande suavemente
        anim.atualizar(Some(49), &[], 0.14);
        assert_eq!(anim.numero_destaque, Some(49));
        assert!(anim.fator_destaque() > 0.5 && anim.fator_destaque() < 1.0);
        assert_eq!(anim.numeros_slots[0], None);

        anim.atualizar(Some(49), &[], 0.30);
        assert!((anim.fator_destaque() - 1.0).abs() < 1e-4);

        // 2. Bola 49 cai na caixa coletora: sai da calha -> destaque começa a retrair e slot 0 inicia pop-in
        anim.atualizar(None, &[49], 0.05);
        assert_eq!(anim.numero_destaque, Some(49)); // preserva sprite durante fade-out
        assert!(anim.fator_destaque() < 1.0 && anim.fator_destaque() > 0.0);
        assert_eq!(anim.numeros_slots[0], Some(49));
        assert!(anim.escala_slot(0) < 0.6);

        // 3. Após concluir as animações, destaque some por completo e slot 0 estabiliza em escala 1.0
        anim.atualizar(None, &[49], 0.40);
        assert_eq!(anim.fator_destaque(), 0.0);
        assert_eq!(anim.numero_destaque, None);
        assert!((anim.escala_slot(0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn textura_tv_bola_sorteada_gera_cartao_broadcast_com_texto_e_esfera() {
        let img = textura_tv_bola_sorteada(49, [0.95, 0.55, 0.08]);
        assert_eq!((img.width(), img.height()), (PIP_LARGURA, PIP_ALTURA));
        let dados = img.data.as_ref().expect("bytes da tela 2D");
        // Topo tem filete dourado e centro tem a esfera 2D opaca.
        assert!(dados[0] > 200 && dados[1] > 160);
        let centro_idx = (((PIP_ALTURA / 2) * PIP_LARGURA + (PIP_LARGURA / 2)) * 4) as usize;
        assert_eq!(dados[centro_idx + 3], 255);
    }
}
