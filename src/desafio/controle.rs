//! Teclado do desafio da falta (TASK-RF-022): ajuste da cobrança, disparo, repetição e pausa.

use bevy::prelude::*;

use super::{Desafio, Fase, camera::CameraDoDesafio, efeitos::Rastro, regras::Cobranca};
use crate::ActiveBall;

/// Variação por segundo de cada ajuste com a tecla segurada.
const DIRECAO_GRAUS_S: f64 = 10.0;
const ELEVACAO_GRAUS_S: f64 = 8.0;
const VELOCIDADE_M_S_S: f64 = 5.0;
const EFEITO_RPM_S: f64 = 350.0;
/// Com `Shift`, o ajuste anda nesta fração.
const AJUSTE_FINO: f64 = 0.15;
/// O toque curto anda devagar e a tecla segurada acelera até o ritmo cheio.
const RITMO_DO_TOQUE: f64 = 0.3;
const TEMPO_ATE_O_RITMO_CHEIO_S: f32 = 0.6;

/// Sentido pedido em cada ajuste: -1, 0 ou +1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Comando {
    pub direcao: f64,
    pub elevacao: f64,
    pub velocidade: f64,
    pub efeito: f64,
}

impl Comando {
    fn das_teclas(teclas: &ButtonInput<KeyCode>) -> Self {
        let eixo = |menos: KeyCode, mais: KeyCode| {
            f64::from(i8::from(teclas.pressed(mais)) - i8::from(teclas.pressed(menos)))
        };
        Self {
            direcao: eixo(KeyCode::ArrowLeft, KeyCode::ArrowRight),
            elevacao: eixo(KeyCode::ArrowDown, KeyCode::ArrowUp),
            velocidade: eixo(KeyCode::KeyS, KeyCode::KeyW),
            efeito: eixo(KeyCode::KeyA, KeyCode::KeyD),
        }
    }

    fn vazio(self) -> bool {
        self == Self::default()
    }
}

/// A cobrança depois de `passo` segundos do comando, dentro dos limites do batedor.
pub fn ajustar(cobranca: Cobranca, comando: Comando, passo: f64) -> Cobranca {
    Cobranca {
        direcao_graus: cobranca.direcao_graus + comando.direcao * DIRECAO_GRAUS_S * passo,
        elevacao_graus: cobranca.elevacao_graus + comando.elevacao * ELEVACAO_GRAUS_S * passo,
        velocidade_m_s: cobranca.velocidade_m_s + comando.velocidade * VELOCIDADE_M_S_S * passo,
        efeito_rpm: cobranca.efeito_rpm + comando.efeito * EFEITO_RPM_S * passo,
    }
    .limitada()
}

/// Lê o teclado: na mira, ajusta e chuta; fora dela, volta à mira. O relógio real mede o ajuste,
/// que assim não depende do tempo de jogo.
#[expect(clippy::too_many_arguments, reason = "sistema Bevy: cada recurso é um parâmetro")]
pub fn ler_teclado(
    teclas: Res<ButtonInput<KeyCode>>,
    relogio: Res<Time<Real>>,
    mut tempo: ResMut<Time<Virtual>>,
    mut desafio: ResMut<Desafio>,
    mut rastro: ResMut<Rastro>,
    mut bola: Query<&mut ActiveBall>,
    mut cameras: Query<&mut CameraDoDesafio>,
    mut segurando_s: Local<f32>,
) {
    let Ok(mut bola) = bola.single_mut() else {
        return;
    };
    if teclas.just_pressed(KeyCode::KeyC) {
        for mut camera in &mut cameras {
            camera.vista = camera.vista.proxima();
        }
    }
    if teclas.just_pressed(KeyCode::KeyP) && desafio.fase != Fase::Mira {
        if tempo.is_paused() {
            tempo.unpause();
        } else {
            tempo.pause();
        }
    }

    let espaco = teclas.just_pressed(KeyCode::Space);
    if desafio.fase != Fase::Mira {
        if espaco || teclas.just_pressed(KeyCode::KeyR) {
            desafio.voltar_a_mira(&mut bola, &mut rastro);
            tempo.unpause();
        }
        return;
    }
    if espaco {
        desafio.chutar(&mut bola, &mut rastro);
        return;
    }

    let comando = Comando::das_teclas(&teclas);
    if comando.vazio() {
        *segurando_s = 0.0;
        return;
    }
    *segurando_s += relogio.delta_secs();
    let ritmo = RITMO_DO_TOQUE
        + (1.0 - RITMO_DO_TOQUE) * f64::from((*segurando_s / TEMPO_ATE_O_RITMO_CHEIO_S).min(1.0));
    let fino = teclas.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let passo = relogio.delta_secs_f64() * ritmo * if fino { AJUSTE_FINO } else { 1.0 };
    desafio.cobranca = ajustar(desafio.cobranca, comando, passo);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajuste_respeita_os_limites_do_batedor() {
        let tudo_para_cima = Comando { direcao: 1.0, elevacao: 1.0, velocidade: 1.0, efeito: 1.0 };
        let no_teto = ajustar(Cobranca::INICIAL, tudo_para_cima, 1000.0);
        assert_eq!(no_teto.direcao_graus, Cobranca::DIRECAO_MAX_GRAUS);
        assert_eq!(no_teto.elevacao_graus, Cobranca::ELEVACAO_MAX_GRAUS);
        assert_eq!(no_teto.velocidade_m_s, Cobranca::VELOCIDADE_MAX_M_S);
        assert_eq!(no_teto.efeito_rpm, Cobranca::EFEITO_MAX_RPM);

        let tudo_para_baixo = Comando { direcao: -1.0, elevacao: -1.0, velocidade: -1.0, efeito: -1.0 };
        let no_piso = ajustar(Cobranca::INICIAL, tudo_para_baixo, 1000.0);
        assert_eq!(no_piso.direcao_graus, -Cobranca::DIRECAO_MAX_GRAUS);
        assert_eq!(no_piso.elevacao_graus, Cobranca::ELEVACAO_MIN_GRAUS);
        assert_eq!(no_piso.velocidade_m_s, Cobranca::VELOCIDADE_MIN_M_S);
        assert_eq!(no_piso.efeito_rpm, -Cobranca::EFEITO_MAX_RPM);

        // Sem comando a cobrança não muda; a direita abre a direção e o D curva para a direita.
        assert_eq!(ajustar(Cobranca::INICIAL, Comando::default(), 1.0), Cobranca::INICIAL);
        let um_decimo = ajustar(Cobranca::INICIAL, Comando { direcao: 1.0, efeito: 1.0, ..default() }, 0.1);
        assert!((um_decimo.direcao_graus - 1.0).abs() < 1e-12 && (um_decimo.efeito_rpm - 35.0).abs() < 1e-12);
    }
}
