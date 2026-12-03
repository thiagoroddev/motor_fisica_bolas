//! Trilha instrumental em loop e efeitos sonoros do modo `--sorteio` (Etapa 4 · `TASK-RF-035`).
//!
//! Todos os arquivos em `assets/sorteio/audio/*.ogg` são Ogg Vorbis portáteis gerados por
//! `ferramentas/audio/gerar_audio_sorteio.py` (livres de direitos autorais e substituíveis).
//! - Trilha contínua com volume adaptativo por fase e *ducking* suave durante o toque de captura.
//! - Efeitos nos marcos reais do ciclo: início (`ReleasingBalls`), captura (nova bola) e conclusão (`Finished`).
//! - Controles rápidos: `[M]` mudo instantâneo, `[-]` / `[+]` volume geral e flag CLI `--sem-audio`.

use bevy::{
    audio::{AudioPlayer, AudioSink, AudioSinkPlayback, PlaybackSettings, Volume},
    prelude::*,
};

use crate::physics::sorteio::EstadoSorteio as FaseSorteio;

const ASSET_TRILHA: &str = "sorteio/audio/trilha_sorteio.ogg";
const ASSET_SFX_INICIO: &str = "sorteio/audio/sfx_inicio.ogg";
const ASSET_SFX_CAPTURA: &str = "sorteio/audio/sfx_captura.ogg";
const ASSET_SFX_CONCLUSAO: &str = "sorteio/audio/sfx_conclusao.ogg";

/// Passo de ajuste de volume pelas teclas `[-]` e `[+]`/`[=]`.
pub(super) const PASSO_VOLUME: f32 = 0.10;

/// Eventos de efeito sonoro disparados em um quadro a partir das transições reais do globo.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct EventosAudio {
    pub tocar_inicio: bool,
    pub tocar_captura: bool,
    pub tocar_conclusao: bool,
}

/// Máquina de estado pura do áudio (testável sem dispositivo de som do SO).
#[derive(Debug, Clone)]
pub(super) struct ControladorAudio {
    pub mudo: bool,
    /// Liga/desliga exclusivamente a trilha musical em loop (`[M]` e botão na barra superior),
    /// preservando os efeitos sonoros do sorteio (`sfx_inicio`, `sfx_captura`, `sfx_conclusao`).
    pub musica_ativa: bool,
    pub volume_geral: f32,
    ducking_s: f32,
    volume_trilha_suave: f32,
    ultima_fase: Option<FaseSorteio>,
    ultimo_total_sorteadas: usize,
}

impl ControladorAudio {
    pub fn novo(mudo_inicial: bool) -> Self {
        let mut c = Self {
            mudo: mudo_inicial,
            musica_ativa: !mudo_inicial,
            volume_geral: 0.75,
            ducking_s: 0.0,
            volume_trilha_suave: 0.0,
            ultima_fase: None,
            ultimo_total_sorteadas: 0,
        };
        c.volume_trilha_suave = c.volume_trilha_alvo(Some(FaseSorteio::Loading));
        c
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn alternar_mudo(&mut self) {
        self.mudo = !self.mudo;
    }

    /// Alterna somente a trilha musical de fundo, mantendo os efeitos sonoros ativos.
    pub fn alternar_musica(&mut self) {
        self.musica_ativa = !self.musica_ativa;
        if self.musica_ativa && self.mudo {
            self.mudo = false;
        }
    }

    pub fn musica_tocando(&self) -> bool {
        !self.mudo && self.musica_ativa
    }

    pub fn ajustar_volume(&mut self, delta: f32) {
        self.volume_geral = (self.volume_geral + delta).clamp(0.0, 1.0);
        if delta > 0.0 && self.mudo && self.volume_geral > 0.0 {
            self.mudo = false;
        }
    }

    /// Volume alvo da trilha de fundo de acordo com a fase do sorteio e o *ducking* ativo.
    pub fn volume_trilha_alvo(&self, fase: Option<FaseSorteio>) -> f32 {
        if !self.musica_tocando() {
            return 0.0;
        }
        let base_fase = match fase {
            None | Some(FaseSorteio::Loading) => 0.26,
            Some(FaseSorteio::Finished) => 0.24,
            Some(_) => 0.46,
        };
        let fator_duck = if self.ducking_s > 0.0 { 0.45 } else { 1.0 };
        (base_fase * fator_duck * self.volume_geral).clamp(0.0, 1.0)
    }

    /// Volume linear dos efeitos sonoros (nivelado com a trilha; 0 quando em mudo).
    pub fn volume_sfx(&self) -> f32 {
        if self.mudo {
            0.0
        } else {
            (0.52 * self.volume_geral).clamp(0.0, 1.0)
        }
    }

    /// Volume atual suavizado da trilha de fundo.
    pub fn volume_trilha_atual(&self) -> f32 {
        if !self.musica_tocando() { 0.0 } else { self.volume_trilha_suave }
    }

    /// Atualiza transições do sorteio, temporizador de *ducking* e suavização de volume.
    pub fn atualizar(
        &mut self,
        fase: Option<FaseSorteio>,
        total_sorteadas: usize,
        dt_real_s: f32,
    ) -> EventosAudio {
        let dt = dt_real_s.max(0.0);
        let mut eventos = EventosAudio::default();

        // Reinício ([R]): limpa histórico sem disparar SFX falso
        if total_sorteadas < self.ultimo_total_sorteadas
            || (matches!(fase, Some(FaseSorteio::Loading)) && !matches!(self.ultima_fase, None | Some(FaseSorteio::Loading)))
        {
            self.ultimo_total_sorteadas = total_sorteadas;
            self.ultima_fase = fase;
            self.ducking_s = 0.0;
        } else {
            if matches!(fase, Some(FaseSorteio::ReleasingBalls))
                && matches!(self.ultima_fase, Some(FaseSorteio::Loading))
            {
                eventos.tocar_inicio = true;
                self.ducking_s = self.ducking_s.max(0.90);
            }
            if total_sorteadas > self.ultimo_total_sorteadas {
                eventos.tocar_captura = true;
                self.ducking_s = self.ducking_s.max(1.35);
            }
            if matches!(fase, Some(FaseSorteio::Finished))
                && !matches!(self.ultima_fase, Some(FaseSorteio::Finished))
            {
                eventos.tocar_conclusao = true;
                self.ducking_s = self.ducking_s.max(2.10);
            }
            self.ultimo_total_sorteadas = total_sorteadas;
            self.ultima_fase = fase;
        }

        if self.ducking_s > 0.0 {
            self.ducking_s = (self.ducking_s - dt).max(0.0);
        }

        let alvo = self.volume_trilha_alvo(fase);
        let taxa = if alvo < self.volume_trilha_suave { 7.5 } else { 2.5 };
        let alfa = (taxa * dt).clamp(0.0, 1.0);
        self.volume_trilha_suave += (alvo - self.volume_trilha_suave) * alfa;

        eventos
    }

    /// Texto curto para a HUD técnica (ex.: `"75%"`, `"75% (música OFF)"` ou `"MUDO"`).
    pub fn rotulo_hud(&self) -> String {
        if self.mudo {
            "MUDO".to_string()
        } else if !self.musica_ativa {
            format!("{:.0}% (música OFF)", self.volume_geral * 100.0)
        } else {
            format!("{:.0}%", self.volume_geral * 100.0)
        }
    }
}

/// Recurso com os handles pré-carregados e o controlador de estado do áudio do sorteio.
#[derive(Resource)]
pub(super) struct EstadoAudioSorteio {
    pub ctrl: ControladorAudio,
    sfx_inicio: Handle<AudioSource>,
    sfx_captura: Handle<AudioSource>,
    sfx_conclusao: Handle<AudioSource>,
}

/// Marca a entidade da trilha sonora em loop para controle dinâmico de volume e pausa.
#[derive(Component)]
pub(super) struct TrilhaFundoSorteio;

/// Carrega os 4 arquivos `.ogg` e inicia a trilha de estúdio em loop contínuo.
pub(super) fn montar_audio_sorteio(
    commands: &mut Commands,
    asset_server: &AssetServer,
    mudo_inicial: bool,
) {
    let trilha: Handle<AudioSource> = asset_server.load(ASSET_TRILHA);
    let sfx_inicio: Handle<AudioSource> = asset_server.load(ASSET_SFX_INICIO);
    let sfx_captura: Handle<AudioSource> = asset_server.load(ASSET_SFX_CAPTURA);
    let sfx_conclusao: Handle<AudioSource> = asset_server.load(ASSET_SFX_CONCLUSAO);

    let ctrl = ControladorAudio::novo(mudo_inicial);
    let vol_inicial = ctrl.volume_trilha_atual();

    commands.spawn((
        AudioPlayer::new(trilha),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(vol_inicial)),
        TrilhaFundoSorteio,
    ));

    commands.insert_resource(EstadoAudioSorteio {
        ctrl,
        sfx_inicio,
        sfx_captura,
        sfx_conclusao,
    });
}

/// Atualiza volume, pausa, *ducking* e dispara efeitos sonoros sincronizados com o sorteio.
pub(super) fn atualizar_audio_sorteio(
    mut commands: Commands,
    time_real: Res<Time<Real>>,
    estado: Res<super::EstadoSorteio>,
    mut audio: ResMut<EstadoAudioSorteio>,
    mut trilha_q: Query<&mut AudioSink, With<TrilhaFundoSorteio>>,
) {
    let fase = estado.globo_principal().estado();
    let total_sorteadas = estado.globo_principal().numeros_sorteados().len();
    let eventos = audio.ctrl.atualizar(fase, total_sorteadas, time_real.delta_secs());

    if let Ok(mut sink) = trilha_q.single_mut() {
        let pausar_trilha = estado.pausado || !audio.ctrl.musica_tocando();
        if pausar_trilha {
            if !sink.is_paused() {
                sink.pause();
            }
        } else if sink.is_paused() {
            sink.play();
        }
        sink.set_volume(Volume::Linear(audio.ctrl.volume_trilha_atual()));
    }

    let vol_sfx = audio.ctrl.volume_sfx();
    if vol_sfx <= 0.001 {
        return;
    }

    let tocar = |commands: &mut Commands, handle: Handle<AudioSource>| {
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(vol_sfx)),
        ));
    };

    if eventos.tocar_inicio {
        tocar(&mut commands, audio.sfx_inicio.clone());
    }
    if eventos.tocar_captura {
        tocar(&mut commands, audio.sfx_captura.clone());
    }
    if eventos.tocar_conclusao {
        tocar(&mut commands, audio.sfx_conclusao.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arquivos_ogg_do_sorteio_existem_e_tem_cabecalho_valido() {
        for caminho in [
            "assets/sorteio/audio/trilha_sorteio.ogg",
            "assets/sorteio/audio/sfx_inicio.ogg",
            "assets/sorteio/audio/sfx_captura.ogg",
            "assets/sorteio/audio/sfx_conclusao.ogg",
        ] {
            let bytes = std::fs::read(caminho).unwrap_or_else(|e| panic!("arquivo ausente {caminho}: {e}"));
            assert!(bytes.len() > 4_096, "arquivo de áudio pequeno demais: {caminho} ({} bytes)", bytes.len());
            assert_eq!(&bytes[..4], b"OggS", "cabeçalho Ogg Vorbis inválido em {caminho}");
        }
    }

    #[test]
    fn controlador_audio_dispara_eventos_corretos_e_ducking() {
        let mut c = ControladorAudio::novo(false);
        assert_eq!(c.atualizar(Some(FaseSorteio::Loading), 0, 0.016), EventosAudio::default());

        // Início do sorteio
        let ev_ini = c.atualizar(Some(FaseSorteio::ReleasingBalls), 0, 0.016);
        assert!(ev_ini.tocar_inicio && !ev_ini.tocar_captura && !ev_ini.tocar_conclusao);

        // Misturando sem captura
        assert_eq!(c.atualizar(Some(FaseSorteio::Mixing), 0, 1.5), EventosAudio::default());
        let vol_mistura = c.volume_trilha_alvo(Some(FaseSorteio::Mixing));

        // Captura de bola dispara toque e aplica ducking na trilha
        let ev_cap = c.atualizar(Some(FaseSorteio::Capturing), 1, 0.016);
        assert!(ev_cap.tocar_captura && !ev_cap.tocar_inicio && !ev_cap.tocar_conclusao);
        let vol_com_duck = c.volume_trilha_alvo(Some(FaseSorteio::Capturing));
        assert!(vol_com_duck < vol_mistura * 0.6, "ducking não reduziu a trilha: {vol_com_duck} vs {vol_mistura}");

        // Conclusão dispara acorde festivo
        let ev_fim = c.atualizar(Some(FaseSorteio::Finished), 6, 0.016);
        assert!(ev_fim.tocar_conclusao);

        // Reinício ([R]) volta ao início sem disparar efeitos falsos
        assert_eq!(c.atualizar(Some(FaseSorteio::Loading), 0, 0.016), EventosAudio::default());
    }

    #[test]
    fn controlador_audio_respeita_mudo_e_limites_de_volume() {
        let mut c = ControladorAudio::novo(false);
        c.alternar_mudo();
        assert_eq!(c.volume_trilha_atual(), 0.0);
        assert_eq!(c.volume_sfx(), 0.0);
        assert_eq!(c.rotulo_hud(), "MUDO");

        // Subir volume tira do mudo e respeita teto 1.0
        c.ajustar_volume(0.50);
        assert!(!c.mudo);
        assert!((c.volume_geral - 1.0).abs() < 1e-6);

        // Reduzir abaixo de 0 satura em 0.0
        c.ajustar_volume(-5.0);
        assert_eq!(c.volume_geral, 0.0);
    }

    #[test]
    fn controlador_audio_alterna_musica_sem_afetar_efeitos() {
        let mut c = ControladorAudio::novo(false);
        assert!(c.musica_tocando());
        assert!(c.volume_trilha_atual() > 0.0);
        assert!(c.volume_sfx() > 0.0);

        // Desativar somente a música zera a trilha e mantém efeitos sonoros ativos
        c.alternar_musica();
        assert!(!c.musica_tocando());
        assert_eq!(c.volume_trilha_atual(), 0.0);
        assert_eq!(c.volume_trilha_alvo(Some(FaseSorteio::Mixing)), 0.0);
        assert!(c.volume_sfx() > 0.0);
        assert!(c.rotulo_hud().contains("música OFF"));

        // Religar a música restaura o volume alvo da trilha
        c.alternar_musica();
        assert!(c.musica_tocando());
        assert!(c.volume_trilha_alvo(Some(FaseSorteio::Mixing)) > 0.0);
        assert!(c.volume_sfx() > 0.0);
    }
}
