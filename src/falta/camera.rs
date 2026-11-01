//! Câmera do modo cobrança de falta (TASK-RF-007).
//!
//! Controla uma câmera orbital em 3ª pessoa focada na bola e no impacto durante a
//! fase de preparação e execução, e acompanha suavemente o voo da bola após o chute.
//! Suporta rotação com o botão direito do mouse e zoom através do scroll do mouse.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
};

use super::{FaltaPhase, FaltaState};
use crate::ActiveBall;

/// Componente que armazena os parâmetros orbitais da câmera de falta.
#[derive(Component)]
pub struct FaltaCamera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for FaltaCamera {
    fn default() -> Self {
        Self {
            target: Vec3::new(-0.17, 0.15, 0.0),
            yaw: -2.35, // Visão diagonal aproximada por trás e pelo lado do batedor
            pitch: 0.28,
            distance: 1.60,
        }
    }
}

/// Atualiza o enquadramento, órbita e perseguição da câmera de falta.
pub fn update_falta_camera(
    time: Res<Time>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    falta_state: Res<FaltaState>,
    q_ball: Query<&ActiveBall>,
    mut q_cam: Query<(&mut FaltaCamera, &mut Transform)>,
) {
    let Ok((mut cam, mut transform)) = q_cam.single_mut() else {
        return;
    };
    let dt = time.delta_secs();

    // Rotação orbital com botão direito pressionado
    if mouse_buttons.pressed(MouseButton::Right) {
        cam.yaw -= mouse_motion.delta.x * 0.005;
        cam.pitch = (cam.pitch - mouse_motion.delta.y * 0.005).clamp(0.05, 1.45);
    }

    // Zoom suave pela roda de rolagem do mouse
    if mouse_scroll.delta.y.abs() > 0.0 {
        cam.distance = (cam.distance - mouse_scroll.delta.y * 0.20).clamp(0.60, 25.0);
    }

    let Ok(ball) = q_ball.single() else {
        return;
    };
    let ball_pos = Vec3::new(
        ball.kin.pos.x as f32,
        ball.kin.pos.y as f32,
        ball.kin.pos.z as f32,
    );

    match falta_state.phase {
        FaltaPhase::Preparacao | FaltaPhase::Execucao => {
            // Em preparação, mira no ponto intermediário entre a bola e a chuteira
            let desired_target = Vec3::new(
                (ball_pos.x + falta_state.boot_body.x as f32) * 0.5,
                0.15,
                (ball_pos.z + falta_state.boot_body.z as f32) * 0.5,
            );
            cam.target = cam.target.lerp(desired_target, (dt * 8.0).min(1.0));
        }
        FaltaPhase::Voo => {
            // No voo, acompanha a trajetória da bola e afasta dinamicamente a câmera com a velocidade
            let desired_target = Vec3::new(ball_pos.x, ball_pos.y.max(0.20), ball_pos.z);
            cam.target = cam.target.lerp(desired_target, (dt * 6.0).min(1.0));
            let speed = ball.kin.vel.length() as f32;
            let dynamic_distance = (1.60 + speed * 0.15).clamp(1.60, 12.0);
            cam.distance = cam.distance.lerp(dynamic_distance, (dt * 2.0).min(1.0));
        }
    }

    let offset = Vec3::new(
        cam.yaw.sin() * cam.pitch.cos(),
        cam.pitch.sin(),
        cam.yaw.cos() * cam.pitch.cos(),
    ) * cam.distance;

    transform.translation = cam.target + offset;
    transform.look_at(cam.target, Vec3::Y);
}
