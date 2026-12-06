//! Painel interativo de capacidades gráficas nativas do Bevy 0.20 (`[G]`, `TASK-RF-036`).
//!
//! 100% construído sobre recursos nativos da engine (zero shader WGSL customizado):
//! - Alternância em tempo real entre **Modo Escuro (Show Neon)** e **Modo Claro (Estúdio TV)**.
//! - Iluminação: `RectLight` (área LTC), `SpotLight` + `VolumetricLight`/`VolumetricFog`,
//!   `ContactShadows`, `ShadowFilteringMethod`, `PointLight` neon, `GeneratedEnvironmentMapLight`
//!   (IBL), LEDs neon no acrílico do globo e rugosidade dinâmica do piso.
//! - Reflexos e oclusão (Deferred): `ScreenSpaceReflections` (SSR) e `ScreenSpaceAmbientOcclusion` (SSAO).
//! - Anti-Aliasing: `Off`, `MSAA 4×`, `FXAA`, `SMAA`, `TAA` e `ContrastAdaptiveSharpening` (CAS).
//! - Pós-processamento: `Tonemapping` (`AgX`, `AcesFitted`, `TonyMcMapface`, `BlenderFilmic`, `None`),
//!   `Bloom`, `DepthOfField`, `MotionBlur`, `Vignette`, `ChromaticAberration`, `DebandDither` e `ColorGrading`.

use bevy::{
    anti_alias::{
        contrast_adaptive_sharpening::ContrastAdaptiveSharpening,
        fxaa::Fxaa,
        smaa::{Smaa, SmaaPreset},
        taa::TemporalAntiAliasing,
    },
    camera::Hdr,
    core_pipeline::prepass::{DeferredPrepass, DepthPrepass, MotionVectorPrepass, NormalPrepass},
    input::mouse::AccumulatedMouseScroll,
    light::{FogVolume, RectLight, ShadowFilteringMethod, VolumetricFog, VolumetricLight},
    pbr::{
        ContactShadows, DefaultOpaqueRendererMethod, ScreenSpaceAmbientOcclusion,
        ScreenSpaceAmbientOcclusionQualityLevel, ScreenSpaceReflections,
    },
    picking::hover::Hovered,
    post_process::{
        bloom::{Bloom, BloomPrefilter},
        dof::{DepthOfField, DepthOfFieldMode},
        effect_stack::{ChromaticAberration, Vignette},
        motion_blur::MotionBlur,
    },
    prelude::*,
    render::{
        camera::{MipBias, TemporalJitter},
        view::{ColorGrading, DebandDither, Tonemapping},
    },
    ui::ScrollPosition,
    window::{PresentMode, PrimaryWindow},
};

/// Modo de cenário ativo: estúdio completo de TV ou cena mínima original ("Só Chão" de antes do estúdio).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModoCenario {
    EstudioTv,
    SoChaoAntes,
}

impl ModoCenario {
    pub fn alternar(self) -> Self {
        match self {
            Self::EstudioTv => Self::SoChaoAntes,
            Self::SoChaoAntes => Self::EstudioTv,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::EstudioTv => "ESTÚDIO TV",
            Self::SoChaoAntes => "SÓ CHÃO (ANTES)",
        }
    }
}

/// Snapshot dos toggles gráficos salvos ao entrar em `ModoCenario::SoChaoAntes`,
/// para restaurar o estúdio exatamente como estava ao voltar.
#[derive(Debug, Clone)]
struct EstadoAntesSoChao {
    rect_lights: bool,
    volumetric_fog: bool,
    sombras: bool,
    contact_shadows: bool,
    neon_globo: bool,
    ibl: bool,
    cameras_tv: bool,
    camera_mesa: bool,
    ssr: bool,
    ssao: bool,
    aa: ModoAA,
    cas: bool,
    tonemapping: ModoTonemapping,
    bloom: bool,
    dof: bool,
    motion_blur: bool,
    vignette: bool,
    chromatic_aberration: bool,
    deband_dither: bool,
}

/// Tema visual do estúdio (alternável em tempo real sem recarregar a cena).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TemaEstudio {
    Escuro,
    Claro,
}

impl TemaEstudio {
    pub fn alternar(self) -> Self {
        match self {
            Self::Escuro => Self::Claro,
            Self::Claro => Self::Escuro,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Escuro => "ESCURO (SHOW)",
            Self::Claro => "CLARO (TV)",
        }
    }
}

/// Cor personalizável dos LEDs do palco e do globo (sincronizada em tempo real).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CorLed {
    Ciano,
    Ouro,
    Magenta,
    Esmeralda,
    AzulRoyal,
    Vermelho,
    Branco,
}

impl CorLed {
    pub fn proxima(self) -> Self {
        match self {
            Self::Ciano => Self::Ouro,
            Self::Ouro => Self::Magenta,
            Self::Magenta => Self::Esmeralda,
            Self::Esmeralda => Self::AzulRoyal,
            Self::AzulRoyal => Self::Vermelho,
            Self::Vermelho => Self::Branco,
            Self::Branco => Self::Ciano,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Ciano => "Ciano",
            Self::Ouro => "Ouro",
            Self::Magenta => "Magenta",
            Self::Esmeralda => "Esmeralda",
            Self::AzulRoyal => "Azul Royal",
            Self::Vermelho => "Vermelho",
            Self::Branco => "Branco",
        }
    }

    /// Cor em espaço linear `[r, g, b]` usada tanto nos LEDs do estúdio quanto nos 7 frisos LED do globo e luzes neon.
    pub fn linear_rgb(self) -> [f32; 3] {
        match self {
            Self::Ciano => [0.06, 0.80, 1.0],
            Self::Ouro => [1.0, 0.56, 0.12],
            Self::Magenta => [1.0, 0.12, 0.54],
            Self::Esmeralda => [0.06, 0.92, 0.46],
            Self::AzulRoyal => [0.12, 0.36, 1.0],
            Self::Vermelho => [1.0, 0.14, 0.12],
            Self::Branco => [0.95, 0.97, 1.0],
        }
    }

    /// Cor sRGB contrastada para a pílula de amostra no painel `[G]`.
    pub fn cor_pilula_ui(self) -> Color {
        match self {
            Self::Ciano => Color::srgb(0.08, 0.56, 0.78),
            Self::Ouro => Color::srgb(0.76, 0.48, 0.10),
            Self::Magenta => Color::srgb(0.76, 0.16, 0.48),
            Self::Esmeralda => Color::srgb(0.10, 0.58, 0.34),
            Self::AzulRoyal => Color::srgb(0.18, 0.36, 0.82),
            Self::Vermelho => Color::srgb(0.76, 0.18, 0.16),
            Self::Branco => Color::srgb(0.48, 0.53, 0.62),
        }
    }
}

/// Modo de Anti-Aliasing selecionável ao vivo no painel `[G]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModoAA {
    Off,
    Msaa4,
    Fxaa,
    Smaa,
    Taa,
}

impl ModoAA {
    pub fn proximo(self) -> Self {
        match self {
            Self::Taa => Self::Smaa,
            Self::Smaa => Self::Fxaa,
            Self::Fxaa => Self::Off,
            Self::Off => Self::Msaa4,
            Self::Msaa4 => Self::Taa,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Msaa4 => "MSAA 4×",
            Self::Fxaa => "FXAA",
            Self::Smaa => "SMAA",
            Self::Taa => "TAA",
        }
    }
}

/// Curva de mapeamento de tons nativa do Bevy 0.20.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModoTonemapping {
    AgX,
    AcesFitted,
    TonyMcMapface,
    BlenderFilmic,
    None,
}

impl ModoTonemapping {
    pub fn proximo(self) -> Self {
        match self {
            Self::AgX => Self::AcesFitted,
            Self::AcesFitted => Self::TonyMcMapface,
            Self::TonyMcMapface => Self::BlenderFilmic,
            Self::BlenderFilmic => Self::None,
            Self::None => Self::AgX,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::AgX => "AgX",
            Self::AcesFitted => "ACES Fitted",
            Self::TonyMcMapface => "TonyMcMapface",
            Self::BlenderFilmic => "Blender Filmic",
            Self::None => "Nenhum",
        }
    }

    pub fn para_bevy(self) -> Tonemapping {
        match self {
            Self::AgX => Tonemapping::AgX,
            Self::AcesFitted => Tonemapping::AcesFitted,
            Self::TonyMcMapface => Tonemapping::TonyMcMapface,
            Self::BlenderFilmic => Tonemapping::BlenderFilmic,
            Self::None => Tonemapping::None,
        }
    }
}

/// Filtro de shadow map nativo do Bevy 0.20.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModoFiltroSombra {
    Gaussian,
    Temporal,
    Hardware2x2,
}

impl ModoFiltroSombra {
    pub fn proximo(self) -> Self {
        match self {
            Self::Gaussian => Self::Temporal,
            Self::Temporal => Self::Hardware2x2,
            Self::Hardware2x2 => Self::Gaussian,
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Gaussian => "Gaussian",
            Self::Temporal => "Temporal",
            Self::Hardware2x2 => "Hard 2×2",
        }
    }

    pub fn para_bevy(self) -> ShadowFilteringMethod {
        match self {
            Self::Gaussian => ShadowFilteringMethod::Gaussian,
            Self::Temporal => ShadowFilteringMethod::Temporal,
            Self::Hardware2x2 => ShadowFilteringMethod::Hardware2x2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PresetGrafico {
    ShowMaximo,
    Equilibrado,
    Base,
}

/// Estado central de todas as opções gráficas da câmera, luzes, materiais e pós-processamento.
#[derive(Resource, Debug, Clone)]
pub(super) struct ConfigGrafica {
    pub painel_visivel: bool,
    pub mouse_sobre_painel: bool,
    pub cenario: ModoCenario,
    estado_antes_so_chao: Option<EstadoAntesSoChao>,
    pub vsync: bool,
    pub tema: TemaEstudio,
    pub cor_led_primaria: CorLed,
    pub cor_led_secundaria: CorLed,
    // Iluminação & Cena
    pub rect_lights: bool,
    pub volumetric_fog: bool,
    pub sombras: bool,
    pub filtro_sombra: ModoFiltroSombra,
    pub contact_shadows: bool,
    pub neon_globo: bool,
    pub ibl: bool,
    pub ibl_intensidade: f32,
    pub rugosidade_piso: f32,
    /// Liga/desliga as TVs frontais das mesas (sem elas, tela apagada).
    pub cameras_tv: bool,
    /// Liga/desliga a câmera da mesa (vídeo ao vivo na TV, PiP `CAM 2` e giro do gimbal); desligada, as
    /// TVs continuam mostrando as bolas sorteadas em 2D (TASK-RF-054).
    pub camera_mesa: bool,
    // Deferred PBR (SSR / SSAO)
    pub ssr: bool,
    pub ssao: bool,
    /// Salva o estado anterior de SSR/SSAO quando `MSAA 4×` os suspende temporariamente,
    /// restaurando-os automaticamente ao sair do `MSAA 4×` (evita perda silenciosa ao ciclar AA).
    ssr_antes_msaa: Option<bool>,
    ssao_antes_msaa: Option<bool>,
    // Anti-Aliasing
    pub aa: ModoAA,
    pub cas: bool,
    // Pós-processamento
    pub tonemapping: ModoTonemapping,
    pub bloom: bool,
    pub bloom_intensidade: f32,
    pub dof: bool,
    pub motion_blur: bool,
    pub vignette: bool,
    pub chromatic_aberration: bool,
    pub deband_dither: bool,
    pub exposicao: f32,
    pub saturacao: f32,
    /// Marca necessidade de reaplicar componentes/materiais na cena.
    pub sujo: bool,
    /// Marca necessidade de atualizar textos/cores dos botões do painel `[G]`.
    pub ui_suja: bool,
}

impl Default for ConfigGrafica {
    fn default() -> Self {
        let mut c = Self {
            painel_visivel: true,
            mouse_sobre_painel: false,
            cenario: ModoCenario::EstudioTv,
            estado_antes_so_chao: None,
            vsync: true,
            tema: TemaEstudio::Escuro,
            cor_led_primaria: CorLed::Ciano,
            cor_led_secundaria: CorLed::Ouro,
            rect_lights: true,
            volumetric_fog: true,
            sombras: true,
            filtro_sombra: ModoFiltroSombra::Gaussian,
            contact_shadows: true,
            neon_globo: true,
            ibl: true,
            ibl_intensidade: 160.0,
            rugosidade_piso: 0.08,
            cameras_tv: true,
            camera_mesa: true,
            ssr: false,
            ssao: true,
            ssr_antes_msaa: None,
            ssao_antes_msaa: None,
            aa: ModoAA::Smaa,
            cas: true,
            tonemapping: ModoTonemapping::AcesFitted,
            bloom: true,
            bloom_intensidade: 0.14,
            dof: false,
            motion_blur: false,
            vignette: true,
            chromatic_aberration: false,
            deband_dither: true,
            exposicao: 0.0,
            saturacao: 1.08,
            sujo: true,
            ui_suja: true,
        };
        c.normalizar_compatibilidade();
        c
    }
}

impl ConfigGrafica {
    pub fn definir_cenario(&mut self, destino: ModoCenario) {
        if self.cenario == destino {
            return;
        }
        match destino {
            ModoCenario::SoChaoAntes => {
                self.estado_antes_so_chao = Some(EstadoAntesSoChao {
                    rect_lights: self.rect_lights,
                    volumetric_fog: self.volumetric_fog,
                    sombras: self.sombras,
                    contact_shadows: self.contact_shadows,
                    neon_globo: self.neon_globo,
                    ibl: self.ibl,
                    cameras_tv: self.cameras_tv,
                    camera_mesa: self.camera_mesa,
                    ssr: self.ssr,
                    ssao: self.ssao,
                    aa: self.aa,
                    cas: self.cas,
                    tonemapping: self.tonemapping,
                    bloom: self.bloom,
                    dof: self.dof,
                    motion_blur: self.motion_blur,
                    vignette: self.vignette,
                    chromatic_aberration: self.chromatic_aberration,
                    deband_dither: self.deband_dither,
                });
                self.cenario = ModoCenario::SoChaoAntes;
                self.rect_lights = false;
                self.volumetric_fog = false;
                self.sombras = false;
                self.contact_shadows = false;
                self.neon_globo = false;
                self.ibl = false;
                self.cameras_tv = false;
                self.camera_mesa = false;
                self.ssr = false;
                self.ssao = false;
                self.ssr_antes_msaa = None;
                self.ssao_antes_msaa = None;
                self.aa = ModoAA::Off;
                self.cas = false;
                self.tonemapping = ModoTonemapping::None;
                self.bloom = false;
                self.dof = false;
                self.motion_blur = false;
                self.vignette = false;
                self.chromatic_aberration = false;
                self.deband_dither = false;
            }
            ModoCenario::EstudioTv => {
                self.cenario = ModoCenario::EstudioTv;
                if let Some(prev) = self.estado_antes_so_chao.take() {
                    self.rect_lights = prev.rect_lights;
                    self.volumetric_fog = prev.volumetric_fog;
                    self.sombras = prev.sombras;
                    self.contact_shadows = prev.contact_shadows;
                    self.neon_globo = prev.neon_globo;
                    self.ibl = prev.ibl;
                    self.cameras_tv = prev.cameras_tv;
                    self.camera_mesa = prev.camera_mesa;
                    self.ssr = prev.ssr;
                    self.ssao = prev.ssao;
                    self.aa = prev.aa;
                    self.cas = prev.cas;
                    self.tonemapping = prev.tonemapping;
                    self.bloom = prev.bloom;
                    self.dof = prev.dof;
                    self.motion_blur = prev.motion_blur;
                    self.vignette = prev.vignette;
                    self.chromatic_aberration = prev.chromatic_aberration;
                    self.deband_dither = prev.deband_dither;
                }
            }
        }
        self.normalizar_compatibilidade();
        self.marcar_sujo();
    }

    pub fn alternar_cenario(&mut self) {
        let proximo = self.cenario.alternar();
        self.definir_cenario(proximo);
    }

    pub fn aplicar_preset(&mut self, preset: PresetGrafico) {
        self.cenario = ModoCenario::EstudioTv;
        self.estado_antes_so_chao = None;
        match preset {
            PresetGrafico::ShowMaximo => {
                self.rect_lights = true;
                self.volumetric_fog = true;
                self.sombras = true;
                self.filtro_sombra = ModoFiltroSombra::Gaussian;
                self.contact_shadows = true;
                self.neon_globo = true;
                self.ibl = true;
                self.ibl_intensidade = if self.tema == TemaEstudio::Escuro { 160.0 } else { 400.0 };
                self.rugosidade_piso = if self.tema == TemaEstudio::Escuro { 0.08 } else { 0.18 };
                self.cameras_tv = true;
                self.camera_mesa = true;
                self.ssr = true;
                self.ssao = true;
                self.aa = ModoAA::Taa;
                self.cas = true;
                self.tonemapping = ModoTonemapping::AcesFitted;
                self.bloom = true;
                self.bloom_intensidade = 0.14;
                self.dof = false;
                self.motion_blur = false;
                self.vignette = true;
                self.chromatic_aberration = false;
                self.deband_dither = true;
                self.exposicao = 0.0;
                self.saturacao = 1.08;
            }
            PresetGrafico::Equilibrado => {
                self.rect_lights = true;
                self.volumetric_fog = false;
                self.sombras = true;
                self.filtro_sombra = ModoFiltroSombra::Gaussian;
                self.contact_shadows = true;
                self.neon_globo = true;
                self.ibl = true;
                self.ibl_intensidade = if self.tema == TemaEstudio::Escuro { 320.0 } else { 400.0 };
                self.rugosidade_piso = if self.tema == TemaEstudio::Escuro { 0.12 } else { 0.20 };
                self.cameras_tv = true;
                self.camera_mesa = true;
                self.ssr = false;
                self.ssao = true;
                self.aa = ModoAA::Smaa;
                self.cas = true;
                self.tonemapping = ModoTonemapping::AcesFitted;
                self.bloom = true;
                self.bloom_intensidade = 0.10;
                self.dof = false;
                self.motion_blur = false;
                self.vignette = true;
                self.chromatic_aberration = false;
                self.deband_dither = true;
                self.exposicao = 0.0;
                self.saturacao = 1.02;
            }
            PresetGrafico::Base => {
                self.rect_lights = false;
                self.volumetric_fog = false;
                self.sombras = false;
                self.contact_shadows = false;
                self.neon_globo = false;
                self.ibl = false;
                self.cameras_tv = false;
                self.camera_mesa = false;
                self.ssr = false;
                self.ssao = false;
                self.aa = ModoAA::Off;
                self.cas = false;
                self.tonemapping = ModoTonemapping::None;
                self.bloom = false;
                self.dof = false;
                self.motion_blur = false;
                self.vignette = false;
                self.chromatic_aberration = false;
                self.deband_dither = false;
                self.exposicao = 0.0;
                self.saturacao = 1.0;
            }
        }
        self.ssr_antes_msaa = None;
        self.ssao_antes_msaa = None;
        self.normalizar_compatibilidade();
        self.marcar_sujo();
    }

    pub fn alternar_tema(&mut self) {
        if self.cenario == ModoCenario::SoChaoAntes {
            self.definir_cenario(ModoCenario::EstudioTv);
        }
        self.tema = self.tema.alternar();
        match self.tema {
            TemaEstudio::Escuro => {
                self.ibl_intensidade = 160.0;
                self.rugosidade_piso = 0.08;
                self.bloom_intensidade = 0.14;
                self.exposicao = 0.0;
            }
            TemaEstudio::Claro => {
                self.ibl_intensidade = 400.0;
                self.rugosidade_piso = 0.18;
                self.bloom_intensidade = 0.08;
                self.exposicao = 0.0;
            }
        }
        self.marcar_sujo();
    }

    /// Garante invariantes nativos do Bevy 0.20: `SSR`, `SSAO` e `TAA` exigem `Msaa::Off`.
    pub fn normalizar_compatibilidade(&mut self) {
        if self.aa == ModoAA::Msaa4 && (self.ssr || self.ssao) {
            self.aa = ModoAA::Taa;
        }
        self.ibl_intensidade = self.ibl_intensidade.clamp(0.0, 900.0);
        self.rugosidade_piso = self.rugosidade_piso.clamp(0.04, 0.70);
        self.bloom_intensidade = self.bloom_intensidade.clamp(0.0, 0.45);
        self.exposicao = self.exposicao.clamp(-2.0, 2.0);
        self.saturacao = self.saturacao.clamp(0.4, 1.8);
    }

    pub fn selecionar_aa(&mut self, novo: ModoAA) {
        let saindo_de_msaa = self.aa == ModoAA::Msaa4 && novo != ModoAA::Msaa4;
        self.aa = novo;
        if novo == ModoAA::Msaa4 {
            // MSAA 4× no Bevy exige suspender SSR e SSAO; guardamos o estado anterior
            // para restaurar automaticamente quando o usuário sair do MSAA 4×.
            if self.ssr_antes_msaa.is_none() {
                self.ssr_antes_msaa = Some(self.ssr);
                self.ssao_antes_msaa = Some(self.ssao);
            }
            self.ssr = false;
            self.ssao = false;
        } else if saindo_de_msaa {
            if let Some(ssr) = self.ssr_antes_msaa.take() {
                self.ssr = ssr;
            }
            if let Some(ssao) = self.ssao_antes_msaa.take() {
                self.ssao = ssao;
            }
        }
        self.marcar_sujo();
    }

    pub fn precisa_deferred(&self) -> bool {
        self.ssr
    }

    pub fn precisa_msaa_off(&self) -> bool {
        self.ssr || self.ssao || self.aa != ModoAA::Msaa4
    }

    pub fn marcar_sujo(&mut self) {
        self.sujo = true;
        self.ui_suja = true;
    }
}

/// Marcador da câmera principal do sorteio (distinta da `CAM 2` PiP).
#[derive(Component)]
pub(super) struct CameraPrincipalSorteio;

/// Raiz da cena `estudio_tv.glb` (ocultada no modo `Só Chão (Antes)` para eliminar as 156 malhas do estúdio).
#[derive(Component)]
pub(super) struct RaizEstudioTv;

/// Plano de chão simples fosco original (`Plane3d` 10×8 m), exibido apenas no modo `Só Chão (Antes)`.
#[derive(Component)]
pub(super) struct PisoSimplesAntes;

/// Par de `DirectionalLight` simples do modelo original pré-estúdio (`5420f2a`).
#[derive(Component, Clone, Copy)]
pub(super) struct LuzDirecionalAntes {
    pub chave: bool,
}

/// Handle do cubemap HDRI do estúdio, permitindo remover `GeneratedEnvironmentMapLight`
/// completamente da câmera quando IBL está OFF ou no modo `Só Chão`.
#[derive(Resource, Clone)]
pub(super) struct MapaAmbienteEstudio(pub Handle<Image>);

/// Papéis das luzes cenográficas para ajuste dinâmico de tema Claro/Escuro e toggles.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum PapelLuz {
    SpotKey,
    SpotShowEsq,
    SpotShowDir,
    SpotRim,
    PointBanhoEsq,
    PointBanhoDir,
    PointNeonGlobo,
    RectSoftboxEsq,
    RectSoftboxDir,
    RectTelao,
}

#[derive(Component)]
pub(super) struct VolumeNeblinaEstudio;

/// Classificação das malhas glTF carregadas (`estudio_tv.glb` e `globo_stresa_th.glb`) para troca instantânea de tema.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum PapelMaterialCena {
    Piso,
    PodioTopo,
    PodioBase,
    Parede,
    Teto,
    Ripado,
    Arco,
    TelaoLed,
    LedPrimario,
    LedSecundario,
    SoftboxLuz,
    NeonGloboPrimario,
    NeonGloboSecundario,
    AcrilicoCamara,
    /// Peças de câmera PTZ e TV 3D acopladas à mesa (`cam_mesa_*` / `tv_mesa_*`), ocultas em `Só Chão`.
    AcessorioTvCam,
}

/// Ações dos botões clicáveis no painel interativo `[G]`.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum AcaoGrafica {
    AlternarCenario,
    ToggleVsync,
    AlternarTema,
    Preset(PresetGrafico),
    ToggleRectLights,
    ToggleVolumetric,
    ToggleSombras,
    CiclarFiltroSombra,
    ToggleContactShadows,
    ToggleNeonGlobo,
    ToggleCamerasTv,
    ToggleCameraMesa,
    CiclarCorLedPrimaria,
    CiclarCorLedSecundaria,
    ToggleIbl,
    IblMenos,
    IblMais,
    RugPisoMenos,
    RugPisoMais,
    ToggleSsr,
    ToggleSsao,
    CiclarAA,
    ToggleCas,
    CiclarTonemapping,
    ToggleBloom,
    BloomMenos,
    BloomMais,
    ToggleDof,
    ToggleMotionBlur,
    ToggleVignette,
    ToggleChromatic,
    ToggleDeband,
    ExposicaoMenos,
    ExposicaoMais,
    SaturacaoMenos,
    SaturacaoMais,
}

#[derive(Component)]
pub(super) struct RaizPainelGraficos;

#[derive(Component)]
pub(super) struct ListaRolavelPainel;

#[derive(Component)]
pub(super) struct ValorBotaoGrafico(AcaoGrafica);

#[derive(Component)]
pub(super) struct PilulaBotaoGrafico(AcaoGrafica);

// Paleta visual inspirada no inspector do PlayCanvas (grafite fosco + âmbar ativo + ciano).
pub(super) const PAINEL_BG: Color = Color::srgba(0.055, 0.070, 0.098, 0.90);
pub(super) const PAINEL_BORDA: Color = Color::srgba(0.28, 0.36, 0.48, 0.55);
pub(super) const SECAO_COR: Color = Color::srgb(0.95, 0.64, 0.24);
const BOTAO_OFF: Color = Color::srgb(0.16, 0.20, 0.27);
pub(super) const BOTAO_ON: Color = Color::srgb(0.92, 0.46, 0.12);
const BOTAO_CLARO: Color = Color::srgb(0.16, 0.52, 0.86);
pub(super) const BOTAO_HOVER: Color = Color::srgb(0.24, 0.30, 0.40);
pub(super) const BOTAO_MINI: Color = Color::srgb(0.18, 0.23, 0.31);
pub(super) const TEXTO_PRINCIPAL: Color = Color::srgb(0.94, 0.96, 1.0);
pub(super) const TEXTO_SUAVE: Color = Color::srgb(0.76, 0.82, 0.90);

/// Holofotes da treliça em `estudio_tv.glb` (`gerar_estudio_tv.py`): círculo de raio 2,85 m em torno do palco,
/// a 3,08 m de altura, um a cada 36° a partir de 18°.
const RAIO_TRELICA_HOLOFOTES_M: f32 = 2.85;
const ALTURA_HOLOFOTES_M: f32 = 3.08;
const CENTRO_PALCO_Z_M: f32 = -0.185;
/// Do centro do corpo do holofote até um pouco à frente da lente (a lente fica a 0,115 m).
const AVANCO_FEIXE_NA_LENTE_M: f32 = 0.145;
const ALVO_FEIXE_ESQ: Vec3 = Vec3::new(0.85, 0.15, -1.05);
const ALVO_FEIXE_DIR: Vec3 = Vec3::new(-0.85, 0.15, -1.05);

/// Ponto onde nasce o feixe volumétrico do holofote `indice`, logo à frente da lente apontada para `alvo`
/// (TASK-RF-054: antes o `SpotLight` ficava solto no ar, longe do holofote desenhado).
fn origem_do_feixe(indice: usize, alvo: Vec3) -> Vec3 {
    let angulo = (indice as f32 * 36.0 + 18.0).to_radians();
    let corpo = Vec3::new(
        RAIO_TRELICA_HOLOFOTES_M * angulo.sin(),
        ALTURA_HOLOFOTES_M,
        CENTRO_PALCO_Z_M - RAIO_TRELICA_HOLOFOTES_M * angulo.cos(),
    );
    corpo + (alvo - corpo).normalize() * AVANCO_FEIXE_NA_LENTE_M
}

/// Cria todas as luzes nativas do palco (SpotLights + VolumetricLight + RectLights + PointLights + FogVolume).
pub(super) fn montar_luzes_estudio(commands: &mut Commands, centro_globo: Vec3) {
    let foco_luz = Vec3::new(0.0, centro_globo.y, centro_globo.z);

    // 1. Key principal na treliça (ilumina globo e bolas com luz neutra fiel às 10 cores, sem véu na frente das bolas)
    commands.spawn((
        SpotLight {
            color: Color::srgb(1.0, 0.97, 0.94),
            intensity: 480_000.0,
            range: 14.0,
            radius: 0.16,
            shadow_maps_enabled: true,
            inner_angle: 0.36,
            outer_angle: 0.88,
            ..default()
        },
        Transform::from_xyz(-1.95, 3.22, 2.05).looking_at(foco_luz, Vec3::Y),
        PapelLuz::SpotKey,
    ));

    // 2. Holofote de show esquerdo (feixe volumétrico ciano/primário cruzando o palco em diagonal)
    commands.spawn((
        SpotLight {
            color: Color::srgb(0.35, 0.85, 1.0),
            intensity: 680_000.0,
            range: 14.0,
            radius: 0.14,
            shadow_maps_enabled: true,
            inner_angle: 0.06,
            outer_angle: 0.23,
            ..default()
        },
        VolumetricLight,
        Transform::from_translation(origem_do_feixe(8, ALVO_FEIXE_ESQ)).looking_at(ALVO_FEIXE_ESQ, Vec3::Y),
        PapelLuz::SpotShowEsq,
    ));

    // 3. Holofote de show direito (feixe volumétrico dourado/secundário cruzando o palco em diagonal)
    commands.spawn((
        SpotLight {
            color: Color::srgb(1.0, 0.78, 0.45),
            intensity: 640_000.0,
            range: 14.0,
            radius: 0.14,
            shadow_maps_enabled: true,
            inner_angle: 0.06,
            outer_angle: 0.23,
            ..default()
        },
        VolumetricLight,
        Transform::from_translation(origem_do_feixe(1, ALVO_FEIXE_DIR)).looking_at(ALVO_FEIXE_DIR, Vec3::Y),
        PapelLuz::SpotShowDir,
    ));

    // 4. Rim traseiro destacando aro metálico, acrílico e tubos
    commands.spawn((
        SpotLight {
            color: Color::srgb(0.95, 0.98, 1.0),
            intensity: 380_000.0,
            // Alcance curto (antes 13 m): o eixo do contraluz atravessa o globo e cai no piso polido na frente
            // da mesa, a ~4,7 m, onde o reflexo dele virava uma bola branca no chão (TASK-RF-054). O globo fica
            // a ~2,9 m, ainda dentro do alcance.
            range: 3.9,
            radius: 0.16,
            shadow_maps_enabled: false,
            inner_angle: 0.40,
            outer_angle: 1.00,
            ..default()
        },
        Transform::from_xyz(0.20, 3.24, -2.35).looking_at(foco_luz, Vec3::Y),
        PapelLuz::SpotRim,
    ));

    // 5. Luzes de área retangulares nativas (`RectLight` via LTC — igual à demo do PlayCanvas!)
    // Softbox esquerda, softbox direita e grande telão LED curvo refletindo no piso espelhado
    commands.spawn((
        RectLight {
            color: Color::srgb(1.0, 0.95, 0.88),
            intensity: 260_000.0,
            range: 12.0,
            width: 1.50,
            height: 0.72,
        },
        Transform::from_xyz(-1.75, 3.62, 1.45).looking_at(foco_luz, Vec3::Y),
        PapelLuz::RectSoftboxEsq,
    ));
    commands.spawn((
        RectLight {
            color: Color::srgb(0.76, 0.92, 1.0),
            intensity: 260_000.0,
            range: 12.0,
            width: 1.50,
            height: 0.72,
        },
        Transform::from_xyz(1.75, 3.62, 1.45).looking_at(foco_luz, Vec3::Y),
        PapelLuz::RectSoftboxDir,
    ));
    commands.spawn((
        RectLight {
            color: Color::srgb(0.22, 0.66, 1.0),
            intensity: 340_000.0,
            range: 13.0,
            width: 4.40,
            height: 2.30,
        },
        Transform::from_xyz(0.0, 1.75, -4.65).looking_at(Vec3::new(0.0, 0.90, 0.0), Vec3::Y),
        PapelLuz::RectTelao,
    ));

    // 6. Luzes pontuais auxiliares (banhos neon + brilho neon no globo). A luz esférica de teto saiu
    //    (TASK-RF-054): o reflexo dela no piso polido virava um disco branco na frente da mesa.
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.76, 0.36),
            intensity: 130_000.0,
            range: 10.5,
            // Fonte pequena: o reflexo no piso polido vira um ponto, não um disco grande.
            radius: 0.08,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(-2.45, 1.35, -3.15),
        PapelLuz::PointBanhoEsq,
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.20, 0.82, 1.0),
            intensity: 130_000.0,
            range: 10.5,
            radius: 0.08,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(2.45, 1.35, -3.15),
        PapelLuz::PointBanhoDir,
    ));
    // Preenchimento neon suave atrás/abaixo da base do globo (nunca na frente do acrílico, evitando ofuscar as bolas)
    commands.spawn((
        PointLight {
            color: Color::srgb(0.18, 0.84, 1.0),
            intensity: 12_000.0,
            range: 2.8,
            radius: 0.04,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 0.74, -0.18),
        PapelLuz::PointNeonGlobo,
    ));

    // 7. Volume de neblina atmosférica do palco (`light_tint: WHITE`, `light_intensity > 0`):
    // no shader `volumetric_fog.wesl` do Bevy 0.20, `light_tint * light_intensity` multiplica
    // diretamente os feixes de `VolumetricLight` (valores zero anulavam os cones de luz!).
    // A caixa cobre o palco e o plano dos holofotes (`z ∈ [-4.1, +1.7]`), deixando o ar imediato
    // diante da câmera limpo e os feixes diagonais ciano/ouro nítidos atrás do globo.
    commands.spawn((
        FogVolume {
            fog_color: Color::srgb(0.92, 0.96, 1.0),
            density_factor: 0.030,
            absorption: 0.008,
            scattering: 0.42,
            scattering_asymmetry: 0.35,
            light_tint: Color::WHITE,
            light_intensity: 10.5,
            ..default()
        },
        Transform::from_xyz(0.0, 1.90, -1.25).with_scale(Vec3::new(8.8, 3.9, 5.4)),
        VolumeNeblinaEstudio,
    ));
}

/// Constrói o painel lateral interativo `[G]` (inspirado no inspector do PlayCanvas).
pub(super) fn montar_painel_graficos(
    commands: &mut Commands,
    fonte: Handle<Font>,
    config: &ConfigGrafica,
) {
    let vis = if config.painel_visivel {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                top: Val::Px(64.0),
                bottom: Val::Px(134.0),
                width: Val::Px(286.0),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PAINEL_BG),
            BorderColor::all(PAINEL_BORDA),
            Hovered::default(),
            vis,
            RaizPainelGraficos,
        ))
        .with_children(|painel| {
            // Cabeçalho fixo do inspector
            painel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(32.0),
                        flex_shrink: 0.0,
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.09, 0.12, 0.18, 0.96)),
                ))
                .with_children(|cab| {
                    cab.spawn((
                        Text::new("GRÁFICOS · BEVY 0.20 (NATIVO)"),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: 11.5.into(),
                            ..default()
                        },
                        TextColor(TEXTO_PRINCIPAL),
                    ));
                    cab.spawn((
                        Text::new("[G]"),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: 11.0.into(),
                            ..default()
                        },
                        TextColor(SECAO_COR),
                    ));
                });

            // Corpo rolável com todas as seções
            painel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                        row_gap: Val::Px(5.0),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    ScrollPosition::default(),
                    ListaRolavelPainel,
                ))
                .with_children(|lista| {
                    secao(lista, &fonte, "TEMA & PRESETS");
                    linha_toggle(lista, &fonte, "Cenário", AcaoGrafica::AlternarCenario, 128.0);
                    linha_toggle(lista, &fonte, "VSync (Monitor)", AcaoGrafica::ToggleVsync, 88.0);
                    linha_toggle(lista, &fonte, "Modo Estúdio", AcaoGrafica::AlternarTema, 118.0);
                    // Linha dos 3 presets rápidos
                    lista
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(5.0),
                            margin: UiRect::bottom(Val::Px(3.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            botao_preset(row, &fonte, "Show Máx", AcaoGrafica::Preset(PresetGrafico::ShowMaximo));
                            botao_preset(row, &fonte, "Equilib.", AcaoGrafica::Preset(PresetGrafico::Equilibrado));
                            botao_preset(row, &fonte, "Base", AcaoGrafica::Preset(PresetGrafico::Base));
                        });

                    secao(lista, &fonte, "ILUMINAÇÃO & ESTÚDIO");
                    linha_toggle(lista, &fonte, "TVs da mesa", AcaoGrafica::ToggleCamerasTv, 68.0);
                    linha_toggle(lista, &fonte, "Câmera da mesa", AcaoGrafica::ToggleCameraMesa, 68.0);
                    linha_toggle(lista, &fonte, "Área (RectLight)", AcaoGrafica::ToggleRectLights, 68.0);
                    linha_toggle(lista, &fonte, "Feixes Volumétr.", AcaoGrafica::ToggleVolumetric, 68.0);
                    linha_toggle(lista, &fonte, "Sombras Holofote", AcaoGrafica::ToggleSombras, 68.0);
                    linha_toggle(lista, &fonte, "Filtro Sombras", AcaoGrafica::CiclarFiltroSombra, 88.0);
                    linha_toggle(lista, &fonte, "Sombras Contato", AcaoGrafica::ToggleContactShadows, 68.0);
                    linha_toggle(lista, &fonte, "LEDs Neon Globo", AcaoGrafica::ToggleNeonGlobo, 68.0);
                    linha_toggle(lista, &fonte, "Cor LED Principal", AcaoGrafica::CiclarCorLedPrimaria, 96.0);
                    linha_toggle(lista, &fonte, "Cor LED Secund.", AcaoGrafica::CiclarCorLedSecundaria, 96.0);
                    linha_toggle(lista, &fonte, "IBL (HDRI)", AcaoGrafica::ToggleIbl, 68.0);
                    linha_passo(lista, &fonte, "IBL Força", AcaoGrafica::IblMenos, AcaoGrafica::IblMais);
                    linha_passo(lista, &fonte, "Rugosidade Piso", AcaoGrafica::RugPisoMenos, AcaoGrafica::RugPisoMais);

                    secao(lista, &fonte, "REFLEXOS & OCLUSÃO (DEFERRED)");
                    linha_toggle(lista, &fonte, "Reflexos SSR", AcaoGrafica::ToggleSsr, 68.0);
                    linha_toggle(lista, &fonte, "Oclusão SSAO", AcaoGrafica::ToggleSsao, 68.0);

                    secao(lista, &fonte, "ANTI-ALIASING");
                    linha_toggle(lista, &fonte, "Modo AA", AcaoGrafica::CiclarAA, 88.0);
                    linha_toggle(lista, &fonte, "Nitidez CAS", AcaoGrafica::ToggleCas, 68.0);

                    secao(lista, &fonte, "PÓS-PROCESSAMENTO");
                    linha_toggle(lista, &fonte, "Tonemapping", AcaoGrafica::CiclarTonemapping, 104.0);
                    linha_toggle(lista, &fonte, "Bloom", AcaoGrafica::ToggleBloom, 68.0);
                    linha_passo(lista, &fonte, "Bloom Força", AcaoGrafica::BloomMenos, AcaoGrafica::BloomMais);
                    linha_toggle(lista, &fonte, "Foco (DOF Bokeh)", AcaoGrafica::ToggleDof, 68.0);
                    linha_toggle(lista, &fonte, "Motion Blur", AcaoGrafica::ToggleMotionBlur, 68.0);
                    linha_toggle(lista, &fonte, "Vinheta", AcaoGrafica::ToggleVignette, 68.0);
                    linha_toggle(lista, &fonte, "Aberração Crom.", AcaoGrafica::ToggleChromatic, 68.0);
                    linha_toggle(lista, &fonte, "Deband Dither", AcaoGrafica::ToggleDeband, 68.0);
                    linha_passo(lista, &fonte, "Exposição", AcaoGrafica::ExposicaoMenos, AcaoGrafica::ExposicaoMais);
                    linha_passo(lista, &fonte, "Saturação", AcaoGrafica::SaturacaoMenos, AcaoGrafica::SaturacaoMais);
                });
        });
}

fn secao(pai: &mut ChildSpawnerCommands, fonte: &Handle<Font>, titulo: &str) {
    pai.spawn(Node {
        width: Val::Percent(100.0),
        margin: UiRect::top(Val::Px(4.0)),
        padding: UiRect::bottom(Val::Px(2.0)),
        border: UiRect::bottom(Val::Px(1.0)),
        ..default()
    })
    .insert(BorderColor::all(Color::srgba(0.95, 0.64, 0.24, 0.30)))
    .with_children(|n| {
        n.spawn((
            Text::new(titulo),
            TextFont {
                font: fonte.clone().into(),
                font_size: 10.5.into(),
                ..default()
            },
            TextColor(SECAO_COR),
        ));
    });
}

fn botao_preset(pai: &mut ChildSpawnerCommands, fonte: &Handle<Font>, texto: &str, acao: AcaoGrafica) {
    pai.spawn((
        Hovered::default(),
        Node {
            flex_grow: 1.0,
            height: Val::Px(22.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(5.0)),
            ..default()
        },
        BackgroundColor(BOTAO_MINI),
        acao,
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(texto),
            TextFont {
                font: fonte.clone().into(),
                font_size: 11.0.into(),
                ..default()
            },
            TextColor(TEXTO_PRINCIPAL),
        ));
    });
}

fn linha_toggle(
    pai: &mut ChildSpawnerCommands,
    fonte: &Handle<Font>,
    rotulo: &str,
    acao: AcaoGrafica,
    largura_pilula: f32,
) {
    pai.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Px(22.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new(rotulo),
            TextFont {
                font: fonte.clone().into(),
                font_size: 11.5.into(),
                ..default()
            },
            TextColor(TEXTO_SUAVE),
        ));
        row.spawn((
            Hovered::default(),
            Node {
                width: Val::Px(largura_pilula),
                height: Val::Px(20.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(BOTAO_OFF),
            acao,
            PilulaBotaoGrafico(acao),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(""),
                TextFont {
                    font: fonte.clone().into(),
                    font_size: 10.5.into(),
                    ..default()
                },
                TextColor(TEXTO_PRINCIPAL),
                ValorBotaoGrafico(acao),
            ));
        });
    });
}

fn linha_passo(
    pai: &mut ChildSpawnerCommands,
    fonte: &Handle<Font>,
    rotulo: &str,
    acao_menos: AcaoGrafica,
    acao_mais: AcaoGrafica,
) {
    pai.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Px(22.0),
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Text::new(rotulo),
            TextFont {
                font: fonte.clone().into(),
                font_size: 11.5.into(),
                ..default()
            },
            TextColor(TEXTO_SUAVE),
        ));
        row.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|ctrl| {
            for (sinal, acao) in [("-", acao_menos), ("+", acao_mais)] {
                if sinal == "+" {
                    ctrl.spawn((
                        Text::new(""),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: 11.0.into(),
                            ..default()
                        },
                        TextColor(TEXTO_PRINCIPAL),
                        Node {
                            min_width: Val::Px(36.0),
                            ..default()
                        },
                        ValorBotaoGrafico(acao_menos),
                    ));
                }
                ctrl.spawn((
                    Hovered::default(),
                    Node {
                        width: Val::Px(22.0),
                        height: Val::Px(20.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(BOTAO_MINI),
                    acao,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(sinal),
                        TextFont {
                            font: fonte.clone().into(),
                            font_size: 12.0.into(),
                            ..default()
                        },
                        TextColor(TEXTO_PRINCIPAL),
                    ));
                });
            }
        });
    });
}

/// Processa cliques e rolagem no painel interativo `[G]` sem conflitar com o zoom da câmera 3D.
#[allow(clippy::too_many_arguments)]
pub(super) fn interagir_painel_graficos(
    mut config: ResMut<ConfigGrafica>,
    estado: Res<super::EstadoSorteio>,
    mouse: Res<ButtonInput<MouseButton>>,
    roda: Res<AccumulatedMouseScroll>,
    mut q_raiz: Query<(&Hovered, &mut Visibility), With<RaizPainelGraficos>>,
    mut q_lista: Query<&mut ScrollPosition, With<ListaRolavelPainel>>,
    mut q_botoes: Query<(&Hovered, &AcaoGrafica, &mut BackgroundColor), Without<PilulaBotaoGrafico>>,
    q_pilulas: Query<(&Hovered, &AcaoGrafica), With<PilulaBotaoGrafico>>,
) {
    let mostrar = config.painel_visivel && !estado.ocultar_toda_ui;
    let mut hover_painel = false;
    if let Ok((hov, mut vis)) = q_raiz.single_mut() {
        let nova_vis = if mostrar { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != nova_vis {
            *vis = nova_vis;
        }
        hover_painel = mostrar && hov.get();
    }
    if config.mouse_sobre_painel != hover_painel {
        config.mouse_sobre_painel = hover_painel;
    }

    if !mostrar {
        return;
    }

    if config.mouse_sobre_painel && roda.delta.y != 0.0 && let Ok(mut scroll) = q_lista.single_mut() {
        scroll.y = (scroll.y - roda.delta.y * 26.0).clamp(0.0, 520.0);
    }

    let clicou = mouse.just_pressed(MouseButton::Left);
    let mut acao_clicada = None;
    for (hov, &acao, mut bg) in &mut q_botoes {
        let cor = if hov.get() {
            if clicou {
                acao_clicada = Some(acao);
                BOTAO_ON
            } else {
                BOTAO_HOVER
            }
        } else {
            BOTAO_MINI
        };
        if bg.0 != cor {
            bg.0 = cor;
        }
    }
    if clicou && acao_clicada.is_none() {
        for (hov, &acao) in &q_pilulas {
            if hov.get() {
                acao_clicada = Some(acao);
                break;
            }
        }
    }

    let Some(acao) = acao_clicada else {
        return;
    };
    match acao {
        AcaoGrafica::AlternarCenario => config.alternar_cenario(),
        AcaoGrafica::ToggleVsync => {
            config.vsync = !config.vsync;
            config.marcar_sujo();
        }
        AcaoGrafica::AlternarTema => config.alternar_tema(),
        AcaoGrafica::Preset(p) => config.aplicar_preset(p),
        AcaoGrafica::ToggleRectLights => {
            config.rect_lights = !config.rect_lights;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleVolumetric => {
            config.volumetric_fog = !config.volumetric_fog;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleSombras => {
            config.sombras = !config.sombras;
            config.marcar_sujo();
        }
        AcaoGrafica::CiclarFiltroSombra => {
            config.filtro_sombra = config.filtro_sombra.proximo();
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleContactShadows => {
            config.contact_shadows = !config.contact_shadows;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleNeonGlobo => {
            config.neon_globo = !config.neon_globo;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleCamerasTv => {
            config.cameras_tv = !config.cameras_tv;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleCameraMesa => {
            config.camera_mesa = !config.camera_mesa;
            config.marcar_sujo();
        }
        AcaoGrafica::CiclarCorLedPrimaria => {
            config.cor_led_primaria = config.cor_led_primaria.proxima();
            config.marcar_sujo();
        }
        AcaoGrafica::CiclarCorLedSecundaria => {
            config.cor_led_secundaria = config.cor_led_secundaria.proxima();
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleIbl => {
            config.ibl = !config.ibl;
            config.marcar_sujo();
        }
        AcaoGrafica::IblMenos => {
            config.ibl_intensidade -= 40.0;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::IblMais => {
            config.ibl_intensidade += 40.0;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::RugPisoMenos => {
            config.rugosidade_piso -= 0.04;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::RugPisoMais => {
            config.rugosidade_piso += 0.04;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleSsr => {
            config.ssr = !config.ssr;
            config.ssr_antes_msaa = None;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleSsao => {
            config.ssao = !config.ssao;
            config.ssao_antes_msaa = None;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::CiclarAA => {
            let prox = config.aa.proximo();
            config.selecionar_aa(prox);
        }
        AcaoGrafica::ToggleCas => {
            config.cas = !config.cas;
            config.marcar_sujo();
        }
        AcaoGrafica::CiclarTonemapping => {
            config.tonemapping = config.tonemapping.proximo();
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleBloom => {
            config.bloom = !config.bloom;
            config.marcar_sujo();
        }
        AcaoGrafica::BloomMenos => {
            config.bloom_intensidade -= 0.03;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::BloomMais => {
            config.bloom_intensidade += 0.03;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleDof => {
            config.dof = !config.dof;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleMotionBlur => {
            config.motion_blur = !config.motion_blur;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleVignette => {
            config.vignette = !config.vignette;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleChromatic => {
            config.chromatic_aberration = !config.chromatic_aberration;
            config.marcar_sujo();
        }
        AcaoGrafica::ToggleDeband => {
            config.deband_dither = !config.deband_dither;
            config.marcar_sujo();
        }
        AcaoGrafica::ExposicaoMenos => {
            config.exposicao -= 0.2;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::ExposicaoMais => {
            config.exposicao += 0.2;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::SaturacaoMenos => {
            config.saturacao -= 0.1;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        AcaoGrafica::SaturacaoMais => {
            config.saturacao += 0.1;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
    }
}

/// Atualiza rótulos e cores das pílulas do painel `[G]` somente quando algo mudou.
pub(super) fn atualizar_textos_painel_graficos(
    mut config: ResMut<ConfigGrafica>,
    mut q_valores: Query<(&ValorBotaoGrafico, &mut Text)>,
    mut q_pilulas: Query<(&PilulaBotaoGrafico, &mut BackgroundColor)>,
) {
    if !config.ui_suja {
        return;
    }
    config.ui_suja = false;

    let on_off = |b: bool| if b { "ON" } else { "OFF" };

    for (v, mut txt) in &mut q_valores {
        **txt = match v.0 {
            AcaoGrafica::AlternarCenario => config.cenario.rotulo().to_string(),
            AcaoGrafica::ToggleVsync => if config.vsync { "ON (VSync)" } else { "OFF (Livre)" }.to_string(),
            AcaoGrafica::AlternarTema => config.tema.rotulo().to_string(),
            AcaoGrafica::ToggleRectLights => on_off(config.rect_lights).to_string(),
            AcaoGrafica::ToggleVolumetric => on_off(config.volumetric_fog).to_string(),
            AcaoGrafica::ToggleSombras => on_off(config.sombras).to_string(),
            AcaoGrafica::CiclarFiltroSombra => config.filtro_sombra.rotulo().to_string(),
            AcaoGrafica::ToggleContactShadows => on_off(config.contact_shadows).to_string(),
            AcaoGrafica::ToggleNeonGlobo => on_off(config.neon_globo).to_string(),
            AcaoGrafica::ToggleCamerasTv => on_off(config.cameras_tv).to_string(),
            AcaoGrafica::ToggleCameraMesa => on_off(config.camera_mesa).to_string(),
            AcaoGrafica::CiclarCorLedPrimaria => config.cor_led_primaria.rotulo().to_string(),
            AcaoGrafica::CiclarCorLedSecundaria => config.cor_led_secundaria.rotulo().to_string(),
            AcaoGrafica::ToggleIbl => on_off(config.ibl).to_string(),
            AcaoGrafica::IblMenos => format!("{:.0}", config.ibl_intensidade),
            AcaoGrafica::RugPisoMenos => format!("{:.2}", config.rugosidade_piso),
            AcaoGrafica::ToggleSsr => on_off(config.ssr).to_string(),
            AcaoGrafica::ToggleSsao => on_off(config.ssao).to_string(),
            AcaoGrafica::CiclarAA => config.aa.rotulo().to_string(),
            AcaoGrafica::ToggleCas => on_off(config.cas).to_string(),
            AcaoGrafica::CiclarTonemapping => config.tonemapping.rotulo().to_string(),
            AcaoGrafica::ToggleBloom => on_off(config.bloom).to_string(),
            AcaoGrafica::BloomMenos => format!("{:.2}", config.bloom_intensidade),
            AcaoGrafica::ToggleDof => on_off(config.dof).to_string(),
            AcaoGrafica::ToggleMotionBlur => on_off(config.motion_blur).to_string(),
            AcaoGrafica::ToggleVignette => on_off(config.vignette).to_string(),
            AcaoGrafica::ToggleChromatic => on_off(config.chromatic_aberration).to_string(),
            AcaoGrafica::ToggleDeband => on_off(config.deband_dither).to_string(),
            AcaoGrafica::ExposicaoMenos => format!("{:+.1}", config.exposicao),
            AcaoGrafica::SaturacaoMenos => format!("{:.2}", config.saturacao),
            _ => continue,
        };
    }

    for (p, mut bg) in &mut q_pilulas {
        bg.0 = match p.0 {
            AcaoGrafica::AlternarCenario => match config.cenario {
                ModoCenario::EstudioTv => BOTAO_ON,
                ModoCenario::SoChaoAntes => Color::srgb(0.14, 0.56, 0.50),
            },
            AcaoGrafica::ToggleVsync => if config.vsync { BOTAO_ON } else { BOTAO_CLARO },
            AcaoGrafica::AlternarTema => match config.tema {
                TemaEstudio::Escuro => BOTAO_ON,
                TemaEstudio::Claro => BOTAO_CLARO,
            },
            AcaoGrafica::ToggleRectLights => if config.rect_lights { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleVolumetric => if config.volumetric_fog { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleSombras => if config.sombras { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleContactShadows => if config.contact_shadows { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleNeonGlobo => if config.neon_globo { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleCamerasTv => if config.cameras_tv { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleCameraMesa => if config.camera_mesa { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::CiclarCorLedPrimaria => config.cor_led_primaria.cor_pilula_ui(),
            AcaoGrafica::CiclarCorLedSecundaria => config.cor_led_secundaria.cor_pilula_ui(),
            AcaoGrafica::ToggleIbl => if config.ibl { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleSsr => if config.ssr { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleSsao => if config.ssao { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleCas => if config.cas { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleBloom => if config.bloom { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleDof => if config.dof { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleMotionBlur => if config.motion_blur { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleVignette => if config.vignette { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleChromatic => if config.chromatic_aberration { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::ToggleDeband => if config.deband_dither { BOTAO_ON } else { BOTAO_OFF },
            AcaoGrafica::CiclarAA => if config.aa == ModoAA::Off { BOTAO_OFF } else { BOTAO_CLARO },
            AcaoGrafica::CiclarTonemapping => if config.tonemapping == ModoTonemapping::None { BOTAO_OFF } else { BOTAO_CLARO },
            _ => BOTAO_CLARO,
        };
    }
}

fn classificar_nome_malha(nome: &str) -> Option<PapelMaterialCena> {
    if nome.starts_with("piso_estudio") {
        Some(PapelMaterialCena::Piso)
    } else if nome.starts_with("podio_superior") {
        Some(PapelMaterialCena::PodioTopo)
    } else if (nome.starts_with("podio_base") && !nome.contains("led") && !nome.contains("metal"))
        || nome.starts_with("painel_led_base")
        || nome.starts_with("painel_led_topo")
    {
        Some(PapelMaterialCena::PodioBase)
    } else if nome.starts_with("parede_estudio") {
        Some(PapelMaterialCena::Parede)
    } else if nome.starts_with("forro_estudio") {
        Some(PapelMaterialCena::Teto)
    } else if nome.starts_with("ripa_") {
        Some(PapelMaterialCena::Ripado)
    } else if (nome.starts_with("arco_tv_") && !nome.ends_with("_led")) || nome.starts_with("forro_rebaixo") {
        Some(PapelMaterialCena::Arco)
    } else if nome.starts_with("painel_led_central") {
        Some(PapelMaterialCena::TelaoLed)
    } else if nome.starts_with("podio_base_led")
        || nome.starts_with("arco_tv_2_led")
        || nome.starts_with("painel_led_friso_inf")
        || nome.starts_with("coluna_led_")
    {
        Some(PapelMaterialCena::LedPrimario)
    } else if nome.starts_with("podio_led")
        || nome.starts_with("arco_tv_1_led")
        || nome.starts_with("arco_tv_3_led")
        || nome.starts_with("rodape_led")
        || nome.starts_with("forro_sanca_led")
        || nome.starts_with("painel_led_friso_sup")
    {
        Some(PapelMaterialCena::LedSecundario)
    } else if nome.starts_with("softbox_luz") {
        Some(PapelMaterialCena::SoftboxLuz)
    } else if nome == "globo_neon_boca"
        || nome == "globo_neon_emenda"
        || nome == "globo_neon_mesa_contorno"
        || nome == "globo_neon_mesa_rodape"
        || nome == "globo_neon_vitrine_base"
        || nome == "tv_mesa_led_base"
    {
        Some(PapelMaterialCena::NeonGloboPrimario)
    } else if nome == "globo_neon_tubos_topo"
        || nome == "globo_neon_mesa_quinas"
    {
        Some(PapelMaterialCena::NeonGloboSecundario)
    } else if nome == "camara" {
        Some(PapelMaterialCena::AcrilicoCamara)
    } else if nome.starts_with("cam_mesa_") || nome.starts_with("tv_mesa_") {
        Some(PapelMaterialCena::AcessorioTvCam)
    } else {
        None
    }
}

/// Classifica uma vez todas as malhas carregadas de `estudio_tv.glb` e `globo_stresa_th.glb`,
/// conferindo tanto o nome próprio quanto o nome do nó pai glTF (cilindros/caixas do Blender).
#[allow(clippy::type_complexity)]
pub(super) fn classificar_malhas_tema(
    mut commands: Commands,
    mut config: ResMut<ConfigGrafica>,
    malhas: Query<(Entity, Option<&Name>, Option<&ChildOf>), (With<MeshMaterial3d<StandardMaterial>>, Without<PapelMaterialCena>)>,
    nomes_pais: Query<&Name>,
) {
    let mut marcou_algo = false;
    for (ent, nome_opt, pai_opt) in &malhas {
        let papel = nome_opt
            .and_then(|n| classificar_nome_malha(n.as_str()))
            .or_else(|| {
                pai_opt
                    .and_then(|p| nomes_pais.get(p.parent()).ok())
                    .and_then(|n| classificar_nome_malha(n.as_str()))
            });
        if let Some(p) = papel {
            commands.entity(ent).insert(p);
            marcou_algo = true;
        }
    }
    if marcou_algo {
        config.sujo = true;
    }
}

/// Aplica em tempo real toda a pilha gráfica nativa do Bevy 0.20 na câmera principal, `CAM 2`, luzes e materiais.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn aplicar_config_grafica(
    mut commands: Commands,
    mut config: ResMut<ConfigGrafica>,
    mut metodo_opaco: ResMut<DefaultOpaqueRendererMethod>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut materiais: ResMut<Assets<StandardMaterial>>,
    q_cam_principal: Query<(Entity, &super::OrbitaGlobo), With<CameraPrincipalSorteio>>,
    q_cam_pip: Query<Entity, With<super::placar_tv::CameraCatracaPip>>,
    mut q_spots: Query<(&PapelLuz, &mut SpotLight)>,
    mut q_rects: Query<(&PapelLuz, &mut RectLight, &mut Visibility), Without<PapelMaterialCena>>,
    mut q_points: Query<(&PapelLuz, &mut PointLight)>,
    mut q_fog_vol: Query<&mut FogVolume, With<VolumeNeblinaEstudio>>,
    mut q_malhas_tema: Query<(&PapelMaterialCena, &MeshMaterial3d<StandardMaterial>, &mut Visibility)>,
    mut ultimo_deferred: Local<Option<bool>>,
) {
    // Atualiza foco do DOF dinamicamente quando a câmera orbita com DOF ligado
    if !config.sujo {
        if config.dof && let Ok((cam_ent, orbita)) = q_cam_principal.single() {
            commands.entity(cam_ent).insert(DepthOfField {
                mode: DepthOfFieldMode::Bokeh,
                focal_distance: orbita.distancia.clamp(0.45, 5.0),
                aperture_f_stops: 2.8,
                sensor_height: 0.024,
                max_circle_of_confusion_diameter: 18.0,
                max_depth: 12.0,
            });
        }
        return;
    }
    config.sujo = false;

    let so_chao = config.cenario == ModoCenario::SoChaoAntes;
    let escuro = config.tema == TemaEstudio::Escuro;
    let c1 = config.cor_led_primaria.linear_rgb();
    let c2 = config.cor_led_secundaria.linear_rgb();
    let cor_neon_1 = Color::linear_rgb(c1[0], c1[1], c1[2]);
    let cor_neon_2 = Color::linear_rgb(c2[0], c2[1], c2[2]);

    // 1. Método de renderização opaca (Deferred obrigatório para SSR nativo).
    // No Bevy 0.20, `PreparedMaterial` grava `OpaqueRendererMethod` apenas quando o asset é criado/modificado:
    // ao alternar Deferred <-> Forward em runtime, tocamos todos os `StandardMaterial` para forçar
    // re-extração imediata no mesmo frame antes de remover/inserir `DeferredPrepass` nas câmeras.
    let usar_deferred = !so_chao && config.precisa_deferred();
    if *ultimo_deferred != Some(usar_deferred) {
        *ultimo_deferred = Some(usar_deferred);
        *metodo_opaco = if usar_deferred {
            DefaultOpaqueRendererMethod::deferred()
        } else {
            DefaultOpaqueRendererMethod::forward()
        };
        for (_, mat) in materiais.iter_mut() {
            // Acesso mutável dispara `AssetEvent::Modified` para re-preparar `PreparedMaterial`
            // com o novo `DefaultOpaqueRendererMethod` sem alterar os campos do material.
            let _ = &mut *mat;
        }
    }

    // 2. Ambiente e cor de fundo da sala
    clear_color.0 = if so_chao {
        Color::srgb(0.22, 0.24, 0.28)
    } else if escuro {
        Color::srgb(0.015, 0.022, 0.042)
    } else {
        Color::srgb(0.46, 0.51, 0.58)
    };
    ambient.color = if so_chao {
        Color::WHITE
    } else if escuro {
        Color::srgb(0.55, 0.70, 0.95)
    } else {
        Color::srgb(0.95, 0.96, 1.0)
    };
    ambient.brightness = if so_chao {
        80.0
    } else if escuro {
        14.0
    } else {
        42.0
    };

    // 3. Configuração completa da câmera principal
    if let Ok((cam_ent, orbita)) = q_cam_principal.single() {
        let mut ec = commands.entity(cam_ent);

        if so_chao {
            // Cena mínima pré-estúdio (`5420f2a`): remove `Hdr` e toda a pilha de pós-processamento
            // para evitar render target Rgba16Float e passagens extras de GPU.
            ec.remove::<(
                Hdr,
                DepthPrepass,
                DeferredPrepass,
                MotionVectorPrepass,
                NormalPrepass,
                Fxaa,
                Smaa,
                TemporalAntiAliasing,
                TemporalJitter,
                MipBias,
            )>();
            ec.remove::<(
                ContrastAdaptiveSharpening,
                ScreenSpaceReflections,
                ScreenSpaceAmbientOcclusion,
                ContactShadows,
                VolumetricFog,
                Bloom,
                DepthOfField,
                MotionBlur,
                Vignette,
                ChromaticAberration,
                ColorGrading,
            )>();
            ec.insert((Msaa::Off, Tonemapping::None, DebandDither::Disabled));
        } else {
            ec.insert(Hdr);

            // Prepasses exigidos pelos recursos selecionados
            if config.ssr || config.ssao || config.contact_shadows || config.aa == ModoAA::Taa || config.motion_blur {
                ec.insert(DepthPrepass);
            } else {
                ec.remove::<DepthPrepass>();
            }
            if config.precisa_deferred() {
                ec.insert(DeferredPrepass);
            } else {
                ec.remove::<DeferredPrepass>();
            }
            if config.aa == ModoAA::Taa || config.motion_blur {
                ec.insert(MotionVectorPrepass);
            } else {
                ec.remove::<MotionVectorPrepass>();
            }
            if !config.ssao {
                ec.remove::<NormalPrepass>();
            }

            // Anti-Aliasing (respeitando Msaa::Off quando SSR/SSAO/TAA estão ativos)
            let msaa = if config.precisa_msaa_off() {
                Msaa::Off
            } else {
                Msaa::Sample4
            };
            ec.insert(msaa);
            ec.remove::<(Fxaa, Smaa, TemporalAntiAliasing, TemporalJitter, MipBias)>();
            match config.aa {
                ModoAA::Off | ModoAA::Msaa4 => {}
                ModoAA::Fxaa => {
                    ec.insert(Fxaa::default());
                }
                ModoAA::Smaa => {
                    ec.insert(Smaa { preset: SmaaPreset::High });
                }
                ModoAA::Taa => {
                    ec.insert(TemporalAntiAliasing::default());
                }
            }
            ec.insert(ContrastAdaptiveSharpening {
                enabled: config.cas,
                sharpening_strength: 0.45,
                denoise: true,
            });

            // SSR, SSAO, ContactShadows e VolumetricFog (calibrados para alta fidelidade e 60–110+ FPS).
            // Recursos estocásticos (jitter volumétrico e SSAO Low) dependem de TAA para suavização temporal;
            // sem TAA, desligamos jitter volumétrico e elevamos SSAO para Medium, evitando granulação/pixelado.
            let taa_ativo = config.aa == ModoAA::Taa;
            if config.ssr {
                ec.insert(ScreenSpaceReflections {
                    min_perceptual_roughness: 0.0..0.05,
                    max_perceptual_roughness: if taa_ativo { 0.42..0.56 } else { 0.24..0.34 },
                    thickness: 0.22,
                    linear_steps: 20,
                    linear_march_exponent: 1.0,
                    bisection_steps: 3,
                    use_secant: true,
                    edge_fadeout: 0.08..0.22,
                });
            } else {
                ec.remove::<ScreenSpaceReflections>();
            }
            if config.ssao {
                ec.insert(ScreenSpaceAmbientOcclusion {
                    quality_level: if taa_ativo {
                        ScreenSpaceAmbientOcclusionQualityLevel::Low
                    } else {
                        ScreenSpaceAmbientOcclusionQualityLevel::Medium
                    },
                    constant_object_thickness: 0.16,
                    ..default()
                });
            } else {
                ec.remove::<ScreenSpaceAmbientOcclusion>();
            }
            if config.contact_shadows {
                ec.insert(ContactShadows {
                    linear_steps: 8,
                    thickness: 0.04,
                    length: 0.20,
                });
            } else {
                ec.remove::<ContactShadows>();
            }
            if config.volumetric_fog {
                ec.insert(VolumetricFog {
                    ambient_color: Color::BLACK,
                    ambient_intensity: 0.0,
                    jitter: if taa_ativo { 0.5 } else { 0.0 },
                    step_count: if taa_ativo { 28 } else { 32 },
                });
            } else {
                ec.remove::<VolumetricFog>();
            }

            // Filtro de sombra, Tonemapping, DebandDither, ColorGrading
            ec.insert(config.filtro_sombra.para_bevy());
            ec.insert(config.tonemapping.para_bevy());
            let sem_tonemap = config.tonemapping == ModoTonemapping::None;
            ec.insert(if config.deband_dither && !sem_tonemap {
                DebandDither::Enabled
            } else {
                DebandDither::Disabled
            });

            let mut grading = ColorGrading::default();
            if !sem_tonemap {
                grading.global.exposure = config.exposicao;
                grading.global.post_saturation = config.saturacao;
                if escuro {
                    grading.shadows.gamma = 1.04;
                    grading.highlights.gain = 1.04;
                }
            }
            ec.insert(grading);

            // Bloom, DOF, MotionBlur, Vignette, ChromaticAberration
            if config.bloom {
                ec.insert(Bloom {
                    intensity: config.bloom_intensidade,
                    low_frequency_boost: 0.50,
                    prefilter: BloomPrefilter {
                        threshold: if escuro { 1.10 } else { 1.35 },
                        threshold_softness: 0.40,
                    },
                    ..default()
                });
            } else {
                ec.remove::<Bloom>();
            }
            if config.dof {
                ec.insert(DepthOfField {
                    mode: DepthOfFieldMode::Bokeh,
                    focal_distance: orbita.distancia.clamp(0.45, 5.0),
                    aperture_f_stops: 2.8,
                    sensor_height: 0.024,
                    max_circle_of_confusion_diameter: 18.0,
                    max_depth: 12.0,
                });
            } else {
                ec.remove::<DepthOfField>();
            }
            if config.motion_blur {
                ec.insert(MotionBlur {
                    shutter_angle: 0.45,
                    samples: 3,
                });
            } else {
                ec.remove::<MotionBlur>();
            }
            if config.vignette {
                ec.insert(Vignette {
                    intensity: if escuro { 0.34 } else { 0.16 },
                    radius: 0.85,
                    smoothness: 0.45,
                    ..default()
                });
            } else {
                ec.remove::<Vignette>();
            }
            if config.chromatic_aberration {
                ec.insert(ChromaticAberration {
                    intensity: 0.012,
                    max_samples: 8,
                    ..default()
                });
            } else {
                ec.remove::<ChromaticAberration>();
            }
        }
    }

    // 4. Sincroniza todas as 1..6 câmeras de TV/`CAM 2` com o método opaco (Deferred/Forward) e tonemapping
    for pip_ent in &q_cam_pip {
        let mut ep = commands.entity(pip_ent);
        ep.insert(config.tonemapping.para_bevy());
        ep.insert(if config.tonemapping == ModoTonemapping::None {
            DebandDither::Disabled
        } else {
            DebandDither::Enabled
        });
        if config.precisa_deferred() {
            ep.insert((DepthPrepass, DeferredPrepass));
        } else {
            ep.remove::<(DeferredPrepass, DepthPrepass)>();
        }
    }

    // 5. Atualiza intensidades e cores das luzes para Modo Escuro vs Claro
    for (papel, mut spot) in &mut q_spots {
        match papel {
            PapelLuz::SpotKey => {
                spot.intensity = if escuro { 460_000.0 } else { 640_000.0 };
                spot.shadow_maps_enabled = config.sombras;
            }
            PapelLuz::SpotShowEsq => {
                spot.color = if escuro { cor_neon_1 } else { Color::srgb(0.90, 0.96, 1.0) };
                // Sem feixes volumétricos, os holofotes de show só pintariam duas manchas no chão: apagam
                // junto (TASK-RF-054).
                spot.intensity = match (config.volumetric_fog, escuro) {
                    (false, _) => 0.0,
                    (true, true) => 680_000.0,
                    (true, false) => 420_000.0,
                };
                // No Bevy 0.20, `VolumetricLight` projeta feixe nítido com sombra recortada quando `shadow_maps_enabled = true`.
                spot.shadow_maps_enabled = config.volumetric_fog;
            }
            PapelLuz::SpotShowDir => {
                spot.color = if escuro { cor_neon_2 } else { Color::srgb(1.0, 0.96, 0.90) };
                spot.intensity = match (config.volumetric_fog, escuro) {
                    (false, _) => 0.0,
                    (true, true) => 640_000.0,
                    (true, false) => 380_000.0,
                };
                spot.shadow_maps_enabled = config.volumetric_fog;
            }
            PapelLuz::SpotRim => {
                // Mais forte para compensar o fim de alcance suave (o globo recebe cerca de metade a 2,9 m).
                spot.intensity = if escuro { 560_000.0 } else { 720_000.0 };
            }
            _ => {}
        }
    }

    for (papel, mut rect, mut vis) in &mut q_rects {
        if !config.rect_lights {
            rect.intensity = 0.0;
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        match papel {
            PapelLuz::RectSoftboxEsq => {
                rect.color = if escuro { Color::srgb(0.96, 0.92, 0.86) } else { Color::srgb(1.0, 0.98, 0.95) };
                rect.intensity = if escuro { 150_000.0 } else { 240_000.0 };
            }
            PapelLuz::RectSoftboxDir => {
                rect.color = if escuro { cor_neon_1 } else { Color::srgb(0.88, 0.95, 1.0) };
                rect.intensity = if escuro { 150_000.0 } else { 220_000.0 };
            }
            PapelLuz::RectTelao => {
                rect.color = if escuro { cor_neon_1 } else { Color::srgb(0.65, 0.85, 1.0) };
                rect.intensity = if escuro { 320_000.0 } else { 240_000.0 };
            }
            _ => {}
        }
    }

    for (papel, mut pt) in &mut q_points {
        match papel {
            // Os banhos coloridos fazem parte do show com os feixes: sem feixes, apagam (TASK-RF-054). As
            // manchas redondas no chão eram o reflexo deles no piso polido.
            PapelLuz::PointBanhoEsq => {
                pt.color = cor_neon_2;
                pt.intensity = if !config.volumetric_fog { 0.0 } else if escuro { 160_000.0 } else { 150_000.0 };
            }
            PapelLuz::PointBanhoDir => {
                pt.color = cor_neon_1;
                pt.intensity = if !config.volumetric_fog { 0.0 } else if escuro { 160_000.0 } else { 150_000.0 };
            }
            // Preenchimento ciano sob o globo: deixava uma mancha no tampo e o reflexo dela no piso. Agora vai
            // junto com o show (feixes) e com o neon do globo (TASK-RF-054).
            PapelLuz::PointNeonGlobo => {
                pt.color = cor_neon_1;
                // Suave, como se fosse o resto do feixe volumétrico batendo no tampo.
                pt.intensity = match (config.neon_globo && config.volumetric_fog, escuro) {
                    (false, _) => 0.0,
                    (true, true) => 2_500.0,
                    (true, false) => 1_200.0,
                };
            }
            _ => {}
        }
    }

    if let Ok(mut vol) = q_fog_vol.single_mut() {
        vol.density_factor = if config.volumetric_fog {
            if escuro { 0.030 } else { 0.016 }
        } else {
            0.0
        };
        vol.light_intensity = if config.volumetric_fog {
            if escuro { 10.5 } else { 4.2 }
        } else {
            0.0
        };
    }

    // 6. Atualiza materiais do estúdio, LEDs neon e visibilidade dos acessórios de câmera/TV em 1 frame
    for (papel, mat_h, mut vis) in &mut q_malhas_tema {
        if matches!(papel, PapelMaterialCena::NeonGloboPrimario | PapelMaterialCena::NeonGloboSecundario) {
            *vis = if config.neon_globo && !so_chao {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        } else if *papel == PapelMaterialCena::AcessorioTvCam {
            *vis = if so_chao {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            continue;
        }
        let Some(mut mat) = materiais.get_mut(&mat_h.0) else {
            continue;
        };
        match papel {
            PapelMaterialCena::Piso => {
                mat.base_color = if escuro {
                    Color::srgb(0.035, 0.045, 0.072)
                } else {
                    Color::srgb(0.24, 0.28, 0.35)
                };
                mat.perceptual_roughness = config.rugosidade_piso;
                mat.metallic = if escuro { 0.22 } else { 0.08 };
                mat.clearcoat = 0.92;
                mat.clearcoat_perceptual_roughness = (config.rugosidade_piso * 0.55).clamp(0.03, 0.25);
            }
            PapelMaterialCena::PodioTopo => {
                mat.base_color = if escuro {
                    Color::srgb(0.075, 0.095, 0.145)
                } else {
                    Color::srgb(0.86, 0.88, 0.91)
                };
                mat.perceptual_roughness = if escuro { 0.10 } else { 0.20 };
                mat.metallic = if escuro { 0.18 } else { 0.05 };
                mat.clearcoat = 0.88;
            }
            PapelMaterialCena::PodioBase => {
                mat.base_color = if escuro {
                    Color::srgb(0.055, 0.072, 0.115)
                } else {
                    Color::srgb(0.68, 0.72, 0.78)
                };
                mat.perceptual_roughness = if escuro { 0.16 } else { 0.24 };
            }
            PapelMaterialCena::Parede => {
                mat.base_color = if escuro {
                    Color::srgb(0.042, 0.056, 0.092)
                } else {
                    Color::srgb(0.54, 0.59, 0.67)
                };
            }
            PapelMaterialCena::Teto => {
                mat.base_color = if escuro {
                    Color::srgb(0.032, 0.042, 0.070)
                } else {
                    Color::srgb(0.68, 0.72, 0.78)
                };
            }
            PapelMaterialCena::Ripado => {
                mat.base_color = if escuro {
                    Color::srgb(0.085, 0.105, 0.155)
                } else {
                    Color::srgb(0.78, 0.80, 0.84)
                };
            }
            PapelMaterialCena::Arco => {
                mat.base_color = if escuro {
                    Color::srgb(0.16, 0.20, 0.28)
                } else {
                    Color::srgb(0.88, 0.90, 0.94)
                };
                mat.metallic = if escuro { 0.35 } else { 0.08 };
                mat.perceptual_roughness = if escuro { 0.16 } else { 0.22 };
            }
            PapelMaterialCena::TelaoLed => {
                mat.emissive = if escuro {
                    LinearRgba::rgb(0.28, 0.42, 0.68)
                } else {
                    LinearRgba::rgb(0.72, 0.72, 0.72)
                };
            }
            PapelMaterialCena::LedPrimario => {
                let forca = if escuro { 5.2 } else { 2.8 };
                mat.base_color = cor_neon_1;
                mat.emissive = LinearRgba::rgb(c1[0] * forca, c1[1] * forca, c1[2] * forca);
            }
            PapelMaterialCena::LedSecundario => {
                let forca = if escuro { 4.8 } else { 2.8 };
                mat.base_color = cor_neon_2;
                mat.emissive = LinearRgba::rgb(c2[0] * forca, c2[1] * forca, c2[2] * forca);
            }
            PapelMaterialCena::SoftboxLuz => {
                let forca = if config.rect_lights {
                    if escuro { 3.6 } else { 3.0 }
                } else {
                    0.3
                };
                mat.emissive = LinearRgba::rgb(forca, forca, forca * 1.03);
            }
            PapelMaterialCena::NeonGloboPrimario => {
                let forca = if escuro { 7.2 } else { 3.6 };
                mat.base_color = cor_neon_1;
                mat.emissive = LinearRgba::rgb(c1[0] * forca, c1[1] * forca, c1[2] * forca);
            }
            PapelMaterialCena::NeonGloboSecundario => {
                let forca = if escuro { 6.0 } else { 3.2 };
                mat.base_color = cor_neon_2;
                mat.emissive = LinearRgba::rgb(c2[0] * forca, c2[1] * forca, c2[2] * forca);
            }
            PapelMaterialCena::AcrilicoCamara => {
                // Mantém o acrílico frontal cristalino tanto com SSR ligado quanto desligado (Forward),
                // evitando reflexo especular intenso do IBL sobre a frente das 60 bolas.
                mat.clearcoat = if config.ssr { 0.65 } else { 0.18 };
                mat.reflectance = if config.ssr { 0.42 } else { 0.16 };
            }
            PapelMaterialCena::AcessorioTvCam => {}
        }
    }
}

/// Alterna visibilidade do estúdio completo (`estudio_tv.glb` + 11 luzes de palco + `FogVolume`)
/// versus a cena mínima original (`Plane3d` fosco + 2 `DirectionalLight` simples).
/// Separado de `aplicar_config_grafica` para manter baixa contagem de parâmetros ECS.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn aplicar_modo_cenario(
    config: Res<ConfigGrafica>,
    mut q_janela: Query<&mut Window, With<PrimaryWindow>>,
    mut q_estudio: Query<&mut Visibility, (With<RaizEstudioTv>, Without<PisoSimplesAntes>, Without<LuzDirecionalAntes>, Without<PapelLuz>, Without<VolumeNeblinaEstudio>)>,
    mut q_piso_antes: Query<&mut Visibility, (With<PisoSimplesAntes>, Without<RaizEstudioTv>, Without<LuzDirecionalAntes>, Without<PapelLuz>, Without<VolumeNeblinaEstudio>)>,
    mut q_luzes_antes: Query<(&LuzDirecionalAntes, &mut DirectionalLight, &mut Visibility), (Without<RaizEstudioTv>, Without<PisoSimplesAntes>, Without<PapelLuz>, Without<VolumeNeblinaEstudio>)>,
    mut q_luzes_estudio: Query<(&PapelLuz, &mut Visibility), (Without<RaizEstudioTv>, Without<PisoSimplesAntes>, Without<LuzDirecionalAntes>, Without<VolumeNeblinaEstudio>)>,
    mut q_fog_vis: Query<&mut Visibility, (With<VolumeNeblinaEstudio>, Without<RaizEstudioTv>, Without<PisoSimplesAntes>, Without<LuzDirecionalAntes>, Without<PapelLuz>)>,
    mut ultimo_estado: Local<Option<(ModoCenario, bool, bool, bool)>>,
) {
    let estado_atual = (config.cenario, config.sombras, config.rect_lights, config.vsync);
    if *ultimo_estado == Some(estado_atual) {
        return;
    }
    *ultimo_estado = Some(estado_atual);

    if let Ok(mut janela) = q_janela.single_mut() {
        let modo = if config.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        if janela.present_mode != modo {
            janela.present_mode = modo;
        }
    }

    let so_chao = config.cenario == ModoCenario::SoChaoAntes;
    for mut vis in &mut q_estudio {
        *vis = if so_chao { Visibility::Hidden } else { Visibility::Inherited };
    }
    for mut vis in &mut q_piso_antes {
        *vis = if so_chao { Visibility::Inherited } else { Visibility::Hidden };
    }
    for (papel, mut dir, mut vis) in &mut q_luzes_antes {
        if so_chao {
            *vis = Visibility::Inherited;
            dir.illuminance = if papel.chave { 9_000.0 } else { 4_000.0 };
            dir.shadow_maps_enabled = papel.chave && config.sombras;
        } else {
            *vis = Visibility::Hidden;
            dir.illuminance = 0.0;
            dir.shadow_maps_enabled = false;
        }
    }
    for (papel, mut vis) in &mut q_luzes_estudio {
        let eh_rect = matches!(papel, PapelLuz::RectSoftboxEsq | PapelLuz::RectSoftboxDir | PapelLuz::RectTelao);
        let ocultar = so_chao || (eh_rect && !config.rect_lights);
        *vis = if ocultar { Visibility::Hidden } else { Visibility::Inherited };
    }
    for mut vis in &mut q_fog_vis {
        *vis = if so_chao { Visibility::Hidden } else { Visibility::Inherited };
    }
}

/// Atualiza ou remove completamente o IBL nas câmeras (`Camera3d`) para evitar leitura de cubemap
/// quando `IBL` está desligado ou no modo `Só Chão (Antes)`.
pub(super) fn sincronizar_ibl_cameras(
    mut commands: Commands,
    config: Res<ConfigGrafica>,
    mapa: Option<Res<MapaAmbienteEstudio>>,
    q_cams: Query<Entity, With<Camera3d>>,
    mut ultimo: Local<Option<(bool, u32)>>,
) {
    let ativo = config.ibl && config.cenario == ModoCenario::EstudioTv;
    let chave = (ativo, config.ibl_intensidade.to_bits());
    if *ultimo == Some(chave) {
        return;
    }
    *ultimo = Some(chave);

    for ent in &q_cams {
        if ativo && let Some(ref ibl_res) = mapa {
            commands.entity(ent).insert(GeneratedEnvironmentMapLight {
                environment_map: ibl_res.0.clone(),
                intensity: config.ibl_intensidade,
                ..default()
            });
        } else {
            commands.entity(ent).remove::<GeneratedEnvironmentMapLight>();
        }
    }
}

/// Sequência automatizada de transições em runtime (`--stress-graficos`) para validar ausência de crash.
#[derive(Resource)]
pub(super) struct StressTransicoesGraficas {
    pub etapa: usize,
    pub quadros_na_etapa: u32,
}

pub(super) fn executar_stress_graficos(
    stress: Option<ResMut<StressTransicoesGraficas>>,
    mut config: ResMut<ConfigGrafica>,
    mut placar: ResMut<super::placar_tv::EstadoPlacarTv>,
    mut saida: MessageWriter<AppExit>,
) {
    let Some(mut stress) = stress else {
        return;
    };
    stress.quadros_na_etapa += 1;
    // Espera 12 quadros por etapa para o RenderWorld e os pipelines processarem completamente a mudança.
    if stress.quadros_na_etapa < 12 {
        return;
    }
    stress.quadros_na_etapa = 0;
    let etapa = stress.etapa;
    stress.etapa += 1;
    match etapa {
        0 => {
            // Ativa CAM 2 PiP durante toda a bateria para validar sincronização das duas câmeras 3D.
            placar.preview_camera = true;
            eprintln!("[STRESS 0] Ciclando Modo AA: TAA -> SMAA");
            let prox = config.aa.proximo();
            config.selecionar_aa(prox);
        }
        1 => {
            eprintln!("[STRESS 1] Ciclando Modo AA: SMAA -> FXAA");
            let prox = config.aa.proximo();
            config.selecionar_aa(prox);
        }
        2 => {
            eprintln!("[STRESS 2] Ciclando Modo AA: FXAA -> Off");
            let prox = config.aa.proximo();
            config.selecionar_aa(prox);
        }
        3 => {
            eprintln!("[STRESS 3] Ciclando Modo AA: Off -> MSAA 4x (suspende SSR/SSAO)");
            let prox = config.aa.proximo();
            config.selecionar_aa(prox);
        }
        4 => {
            eprintln!("[STRESS 4] Ciclando Modo AA: MSAA 4x -> TAA (restaura SSR/SSAO)");
            let prox = config.aa.proximo();
            config.selecionar_aa(prox);
            assert!(config.ssr && config.ssao, "SSR e SSAO devem ser restaurados ao sair de MSAA 4x");
        }
        5 => {
            eprintln!("[STRESS 5] Religando SSR");
            config.ssr = true;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        6 => {
            eprintln!("[STRESS 6] Desligando SSR");
            config.ssr = false;
            config.marcar_sujo();
        }
        7 => {
            eprintln!("[STRESS 7] Preset Show Maximo");
            config.aplicar_preset(PresetGrafico::ShowMaximo);
        }
        8 => {
            eprintln!("[STRESS 8] Preset Equilibrado");
            config.aplicar_preset(PresetGrafico::Equilibrado);
        }
        9 => {
            eprintln!("[STRESS 9] Preset Base");
            config.aplicar_preset(PresetGrafico::Base);
        }
        10 => {
            eprintln!("[STRESS 10] Reativando TAA direto do Base");
            config.selecionar_aa(ModoAA::Taa);
        }
        11 => {
            eprintln!("[STRESS 11] Religando SSR + SSAO + DOF + MotionBlur + ChromaticAberration");
            config.ssr = true;
            config.ssao = true;
            config.dof = true;
            config.motion_blur = true;
            config.chromatic_aberration = true;
            config.normalizar_compatibilidade();
            config.marcar_sujo();
        }
        12 => {
            eprintln!("[STRESS 12] Alternando Tema Claro + desligando SSAO/DOF/MotionBlur");
            config.alternar_tema();
            config.ssao = false;
            config.dof = false;
            config.motion_blur = false;
            config.chromatic_aberration = false;
            config.marcar_sujo();
        }
        13 => {
            eprintln!("[STRESS 13] Voltando Tema Escuro + Show Maximo");
            config.alternar_tema();
            config.aplicar_preset(PresetGrafico::ShowMaximo);
        }
        _ => {
            eprintln!("[STRESS OK] Todas as 14 transicoes graficas (com CAM 2 ativa) passaram sem crash!");
            saida.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O feixe volumétrico nasce na lente do holofote desenhado no `estudio_tv.glb` (TASK-RF-054).
    #[test]
    fn feixe_volumetrico_sai_da_lente_do_holofote() {
        let glb = std::fs::read("assets/sorteio/estudio_tv.glb").expect("estudio_tv.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        for (indice, alvo) in [(8, ALVO_FEIXE_ESQ), (1, ALVO_FEIXE_DIR)] {
            let nome = format!("holofote_lente_{indice}");
            let no = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == nome.as_str()).expect("lente");
            let t = &no["translation"];
            let lente = Vec3::new(t[0].as_f64().unwrap() as f32, t[1].as_f64().unwrap() as f32, t[2].as_f64().unwrap() as f32);
            let origem = origem_do_feixe(indice, alvo);
            let do_feixe = (alvo - origem).normalize();
            assert!(origem.distance(lente) < 0.05, "{nome}: feixe em {origem:?}, lente em {lente:?}");
            assert!((origem - lente).dot(do_feixe) > 0.0, "{nome}: o feixe precisa nascer à frente da lente");
            let eixo_lente = (Quat::from_xyzw(
                no["rotation"][0].as_f64().unwrap() as f32,
                no["rotation"][1].as_f64().unwrap() as f32,
                no["rotation"][2].as_f64().unwrap() as f32,
                no["rotation"][3].as_f64().unwrap() as f32,
            ) * Vec3::Y)
                .normalize();
            assert!(eixo_lente.dot(do_feixe).abs() > 0.99, "{nome}: lente não aponta para o feixe ({eixo_lente:?} x {do_feixe:?})");
        }
    }

    #[test]
    fn compatibilidade_msaa_e_recursos_deferred() {
        let mut cfg = ConfigGrafica::default();
        cfg.aplicar_preset(PresetGrafico::ShowMaximo);
        assert!(cfg.ssr && cfg.ssao && cfg.aa == ModoAA::Taa);
        assert!(cfg.precisa_deferred());
        assert!(cfg.precisa_msaa_off());

        // Escolher MSAA 4x desativa SSR e SSAO automaticamente (invariante do Bevy 0.20)
        cfg.selecionar_aa(ModoAA::Msaa4);
        assert_eq!(cfg.aa, ModoAA::Msaa4);
        assert!(!cfg.ssr && !cfg.ssao);
        assert!(!cfg.precisa_msaa_off());

        // Religar SSR força saída do MSAA para TAA sem crash
        cfg.ssr = true;
        cfg.normalizar_compatibilidade();
        assert_eq!(cfg.aa, ModoAA::Taa);
        assert!(cfg.precisa_deferred());
    }

    #[test]
    fn alternar_tema_claro_escuro_e_presets() {
        let mut cfg = ConfigGrafica::default();
        assert_eq!(cfg.tema, TemaEstudio::Escuro);

        cfg.alternar_tema();
        assert_eq!(cfg.tema, TemaEstudio::Claro);
        assert!(cfg.rugosidade_piso > 0.14);

        cfg.alternar_tema();
        assert_eq!(cfg.tema, TemaEstudio::Escuro);
        assert!(cfg.rugosidade_piso <= 0.10);

        cfg.aplicar_preset(PresetGrafico::Base);
        assert!(!cfg.ssr && !cfg.ssao && !cfg.bloom && !cfg.volumetric_fog && !cfg.rect_lights && !cfg.cameras_tv);
        assert_eq!(cfg.aa, ModoAA::Off);
        assert_eq!(cfg.tonemapping, ModoTonemapping::None);

        cfg.aplicar_preset(PresetGrafico::ShowMaximo);
        assert!(cfg.ssr && cfg.ssao && cfg.bloom && cfg.volumetric_fog && cfg.rect_lights && cfg.neon_globo);
        assert_eq!(cfg.tonemapping, ModoTonemapping::AcesFitted);
    }

    #[test]
    fn padrao_aces_fitted_smaa_sem_ssr_e_cores_led_sincronizadas() {
        let mut cfg = ConfigGrafica::default();
        assert_eq!(cfg.tonemapping, ModoTonemapping::AcesFitted);
        assert!(!cfg.ssr);
        assert!(cfg.ssao && cfg.cas && cfg.volumetric_fog && cfg.cameras_tv);
        assert_eq!(cfg.aa, ModoAA::Smaa);
        assert_eq!(cfg.cor_led_primaria, CorLed::Ciano);
        assert_eq!(cfg.cor_led_secundaria, CorLed::Ouro);

        // Ciclar as 7 cores de LED percorre todas e retorna à original
        let mut cor = cfg.cor_led_primaria;
        for _ in 0..7 {
            cor = cor.proxima();
        }
        assert_eq!(cor, CorLed::Ciano);

        cfg.cor_led_primaria = cfg.cor_led_primaria.proxima();
        assert_eq!(cfg.cor_led_primaria, CorLed::Ouro);
        assert_ne!(cfg.cor_led_primaria.linear_rgb(), CorLed::Ciano.linear_rgb());
    }

    #[test]
    fn ciclo_aa_restaura_ssr_e_ssao_ao_voltar_para_taa() {
        let mut cfg = ConfigGrafica::default();
        cfg.aplicar_preset(PresetGrafico::ShowMaximo);
        assert_eq!(cfg.aa, ModoAA::Taa);
        assert!(cfg.ssr && cfg.ssao);

        // TAA -> SMAA -> FXAA -> Off mantêm SSR e SSAO intactos
        for esperado in [ModoAA::Smaa, ModoAA::Fxaa, ModoAA::Off] {
            let prox = cfg.aa.proximo();
            cfg.selecionar_aa(prox);
            assert_eq!(cfg.aa, esperado);
            assert!(cfg.ssr && cfg.ssao);
        }

        // Off -> MSAA 4x suspende SSR/SSAO temporariamente
        let prox = cfg.aa.proximo();
        cfg.selecionar_aa(prox);
        assert_eq!(cfg.aa, ModoAA::Msaa4);
        assert!(!cfg.ssr && !cfg.ssao);

        // MSAA 4x -> TAA restaura SSR e SSAO exatamente como estavam no início
        let prox = cfg.aa.proximo();
        cfg.selecionar_aa(prox);
        assert_eq!(cfg.aa, ModoAA::Taa);
        assert!(cfg.ssr && cfg.ssao);
    }

    #[test]
    fn alternar_cenario_so_chao_e_restaurar_estudio() {
        let mut cfg = ConfigGrafica::default();
        assert_eq!(cfg.cenario, ModoCenario::EstudioTv);
        assert!(cfg.cameras_tv && cfg.volumetric_fog && cfg.ssao && cfg.aa == ModoAA::Smaa);

        // Entrar em Só Chão (Antes) desativa todos os recursos pesados do estúdio/câmeras
        cfg.alternar_cenario();
        assert_eq!(cfg.cenario, ModoCenario::SoChaoAntes);
        assert!(
            !cfg.cameras_tv
                && !cfg.rect_lights
                && !cfg.volumetric_fog
                && !cfg.sombras
                && !cfg.contact_shadows
                && !cfg.neon_globo
                && !cfg.ibl
                && !cfg.ssr
                && !cfg.ssao
                && !cfg.bloom
                && !cfg.cas
        );
        assert_eq!(cfg.aa, ModoAA::Off);
        assert_eq!(cfg.tonemapping, ModoTonemapping::None);

        // Voltar para Estúdio TV restaura exatamente a configuração anterior
        cfg.alternar_cenario();
        assert_eq!(cfg.cenario, ModoCenario::EstudioTv);
        assert!(cfg.cameras_tv && cfg.volumetric_fog && cfg.ssao && cfg.cas && cfg.bloom);
        assert_eq!(cfg.aa, ModoAA::Smaa);
        assert_eq!(cfg.tonemapping, ModoTonemapping::AcesFitted);
    }
}
