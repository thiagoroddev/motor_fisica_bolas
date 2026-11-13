//! Câmeras do desafio da falta (TASK-RF-022).

use bevy::{camera::Hdr, post_process::bloom::Bloom, prelude::*};

use super::{
    Desafio, Fase, campo,
    regras::{BARREIRA_X, GOL_ALTURA, LINHA_DO_GOL_X, TRAVE_DE_PERTO_Z},
};
use crate::ActiveBall;

/// Rapidez com que a câmera chega ao enquadramento (1/s, em tempo real).
const SUAVIZACAO_DA_CAMERA: f32 = 3.5;

/// De onde se vê a cobrança.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vista {
    /// Atrás e acima da bola, como o batedor.
    #[default]
    AtrasDaBola,
    /// Atrás do gol, de frente para a cobrança.
    AtrasDoGol,
}

impl Vista {
    pub fn proxima(self) -> Self {
        match self {
            Self::AtrasDaBola => Self::AtrasDoGol,
            Self::AtrasDoGol => Self::AtrasDaBola,
        }
    }
}

#[derive(Component, Default)]
pub struct CameraDoDesafio {
    pub vista: Vista,
    /// Ponto para onde a câmera olha, suavizado entre quadros.
    olhar: Vec3,
}

/// Posição e ponto de mira da câmera para a fase, a vista e a bola.
fn enquadrar(vista: Vista, fase: Fase, direcao_graus: f32, bola: Vec3) -> (Vec3, Vec3) {
    let angulo = Vec3::new(LINHA_DO_GOL_X as f32, GOL_ALTURA as f32 * 0.45, TRAVE_DE_PERTO_Z as f32 - 1.6);
    match vista {
        Vista::AtrasDaBola => {
            // A câmera gira metade do que a mira gira: o batedor sente a direção sem perder o gol.
            let giro = Quat::from_rotation_y(-direcao_graus.to_radians() * 0.5);
            // Alta o bastante para o ângulo aparecer inteiro por cima da barreira.
            let base = giro * Vec3::new(-6.6, 2.75, -0.35);
            if fase == Fase::Mira {
                (base, giro * angulo)
            } else {
                // No voo a câmera avança atrás da bola sem passar da barreira.
                let avanco = (bola.x * 0.5).clamp(0.0, BARREIRA_X as f32 - 3.0);
                (base + Vec3::new(avanco, avanco * 0.05, bola.z * 0.2), bola.lerp(angulo, 0.45))
            }
        }
        Vista::AtrasDoGol => {
            // Atrás da rede e abaixo do travessão: a bola vem na direção da câmera.
            let posicao = Vec3::new(LINHA_DO_GOL_X as f32 + 5.6, 1.5, TRAVE_DE_PERTO_Z as f32 - 2.0);
            let barreira = Vec3::new(BARREIRA_X as f32 * 0.5, 1.3, 0.4);
            (posicao, if fase == Fase::Mira { barreira } else { barreira.lerp(bola, 0.5) })
        }
    }
}

pub fn montar_camera(mut commands: Commands) {
    let (posicao, olhar) = enquadrar(Vista::default(), Fase::Mira, 0.0, Vec3::ZERO);
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Bloom::NATURAL,
        Projection::Perspective(PerspectiveProjection { fov: 38.0_f32.to_radians(), ..default() }),
        campo::neblina(),
        Transform::from_translation(posicao).looking_at(olhar, Vec3::Y),
        CameraDoDesafio { vista: Vista::default(), olhar },
    ));
}

pub fn mover_camera(
    relogio: Res<Time<Real>>,
    desafio: Res<Desafio>,
    bola: Query<&Transform, (With<ActiveBall>, Without<CameraDoDesafio>)>,
    mut cameras: Query<(&mut CameraDoDesafio, &mut Transform)>,
) {
    let Ok(bola) = bola.single() else {
        return;
    };
    let mistura = (relogio.delta_secs() * SUAVIZACAO_DA_CAMERA).min(1.0);
    for (mut camera, mut transform) in &mut cameras {
        let (posicao, olhar) =
            enquadrar(camera.vista, desafio.fase, desafio.cobranca.direcao_graus as f32, bola.translation);
        transform.translation = transform.translation.lerp(posicao, mistura);
        camera.olhar = camera.olhar.lerp(olhar, mistura);
        transform.look_at(camera.olhar, Vec3::Y);
    }
}
