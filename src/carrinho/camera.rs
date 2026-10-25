//! Câmera em 3ª pessoa do carrinho: atrás e acima, mirando à frente, com mola amortecida.
//!
//! Botão direito arrastado gira a câmera em volta do carrinho; a roda do mouse ajusta a
//! distância. Depois de alguns segundos sem mexer o mouse, ela volta para trás do carrinho.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
};

use super::arena::{ARENA_HEIGHT_M, ARENA_LENGTH_M, ARENA_WIDTH_M};

const BASE_PITCH_RAD: f32 = 0.33;
const MIN_DISTANCE_M: f32 = 0.8;
const MAX_DISTANCE_M: f32 = 8.0;
const LOOK_AHEAD_M: f32 = 0.8;
const POSITION_RATE_PER_S: f32 = 6.0;
const FOCUS_RATE_PER_S: f32 = 10.0;
const RECENTER_AFTER_S: f32 = 2.0;
const RECENTER_RATE_PER_S: f32 = 1.5;
const WALL_MARGIN_M: f32 = 0.3;

#[derive(Component)]
pub struct ThirdPersonCamera {
    pub distance: f32,
    pub orbit_yaw: f32,
    pub orbit_pitch: f32,
    idle_s: f32,
    position: Vec3,
    focus: Vec3,
    initialized: bool,
}

impl Default for ThirdPersonCamera {
    fn default() -> Self {
        Self {
            distance: 1.65,
            orbit_yaw: 0.0,
            orbit_pitch: 0.0,
            idle_s: 0.0,
            position: Vec3::ZERO,
            focus: Vec3::ZERO,
            initialized: false,
        }
    }
}

impl ThirdPersonCamera {
    /// Faz o próximo quadro saltar direto para trás do carrinho, sem suavizar.
    pub fn snap_next_frame(&mut self) {
        self.initialized = false;
    }
}

/// Para a frente de um yaw, no mesmo sentido do carrinho (yaw 0 = +X, positivo para -Z).
fn forward(yaw: f32) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, -yaw.sin())
}

/// Posição e ponto de mira desejados para um carrinho em `target` com orientação `car_yaw`.
pub fn desired_view(target: Vec3, car_yaw: f32, camera: &ThirdPersonCamera) -> (Vec3, Vec3) {
    let yaw = car_yaw + camera.orbit_yaw;
    let pitch = (BASE_PITCH_RAD + camera.orbit_pitch).clamp(0.05, 1.35);
    let back = -forward(yaw);
    let offset = Vec3::new(back.x * pitch.cos(), pitch.sin(), back.z * pitch.cos()) * camera.distance;
    let focus = target + forward(car_yaw) * LOOK_AHEAD_M + Vec3::Y * 0.08;
    (target + offset, focus)
}

/// Mantém a câmera dentro da sala, acima do piso e abaixo do teto.
pub fn clamp_inside_arena(position: Vec3) -> Vec3 {
    let hx = ARENA_LENGTH_M as f32 * 0.5 - WALL_MARGIN_M;
    let hz = ARENA_WIDTH_M as f32 * 0.5 - WALL_MARGIN_M;
    Vec3::new(
        position.x.clamp(-hx, hx),
        position.y.clamp(0.15, ARENA_HEIGHT_M as f32 - WALL_MARGIN_M),
        position.z.clamp(-hz, hz),
    )
}

/// Aproximação exponencial independente da taxa de quadros.
pub fn smooth_toward(current: Vec3, target: Vec3, rate_per_s: f32, dt: f32) -> Vec3 {
    current + (target - current) * (1.0 - (-rate_per_s * dt).exp())
}

/// Atualiza a câmera a partir do carrinho já interpolado.
pub fn follow_car(
    time: Res<Time>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    car: Query<&Transform, (With<super::CartVisual>, Without<ThirdPersonCamera>)>,
    mut cameras: Query<(&mut ThirdPersonCamera, &mut Transform)>,
) {
    let (Ok(car), Ok((mut camera, mut transform))) = (car.single(), cameras.single_mut()) else {
        return;
    };
    let dt = time.delta_secs();

    if mouse_buttons.pressed(MouseButton::Right) {
        camera.orbit_yaw -= mouse_motion.delta.x * 0.005;
        camera.orbit_pitch = (camera.orbit_pitch + mouse_motion.delta.y * 0.004).clamp(-0.25, 1.0);
        camera.idle_s = 0.0;
    } else {
        camera.idle_s += dt;
        if camera.idle_s > RECENTER_AFTER_S {
            let keep = (-RECENTER_RATE_PER_S * dt).exp();
            camera.orbit_yaw *= keep;
            camera.orbit_pitch *= keep;
        }
    }
    if mouse_scroll.delta.y != 0.0 {
        camera.distance = (camera.distance * (1.0 - 0.1 * mouse_scroll.delta.y)).clamp(MIN_DISTANCE_M, MAX_DISTANCE_M);
    }

    let (car_yaw, _, _) = car.rotation.to_euler(EulerRot::YXZ);
    let target = car.translation + Vec3::Y * 0.06;
    let (position, focus) = desired_view(target, car_yaw, &camera);
    let position = clamp_inside_arena(position);
    if camera.initialized {
        camera.position = smooth_toward(camera.position, position, POSITION_RATE_PER_S, dt);
        camera.focus = smooth_toward(camera.focus, focus, FOCUS_RATE_PER_S, dt);
    } else {
        camera.position = position;
        camera.focus = focus;
        camera.initialized = true;
    }
    *transform = Transform::from_translation(camera.position).looking_at(camera.focus, Vec3::Y);
}

#[cfg(test)]
mod tests {
    use super::{ThirdPersonCamera, clamp_inside_arena, desired_view, forward, smooth_toward};
    use bevy::prelude::Vec3;

    #[test]
    fn camera_fica_atras_e_acima_do_carrinho() {
        for yaw in [0.0_f32, 1.0, -2.5] {
            let alvo = Vec3::new(3.0, 0.06, -2.0);
            let (posicao, mira) = desired_view(alvo, yaw, &ThirdPersonCamera::default());
            assert!((posicao - alvo).dot(forward(yaw)) < 0.0, "câmera não está atrás com yaw {yaw}");
            assert!(posicao.y > alvo.y);
            assert!((mira - alvo).dot(forward(yaw)) > 0.0, "mira não está à frente");
        }
    }

    #[test]
    fn camera_nunca_sai_da_arena() {
        let (posicao, _) = desired_view(Vec3::new(21.9, 0.06, 11.9), 3.14, &ThirdPersonCamera::default());
        let dentro = clamp_inside_arena(posicao);
        assert!(dentro.x.abs() < 22.0 && dentro.z.abs() < 12.0 && dentro.y > 0.0 && dentro.y < 8.0);
        assert_eq!(clamp_inside_arena(Vec3::new(0.0, -1.0, 0.0)).y, 0.15);
    }

    #[test]
    fn suavizacao_converge_sem_ultrapassar() {
        let alvo = Vec3::new(10.0, 0.0, 0.0);
        let mut atual = Vec3::ZERO;
        for _ in 0..600 {
            let proximo = smooth_toward(atual, alvo, 6.0, 1.0 / 120.0);
            assert!(proximo.x >= atual.x && proximo.x <= alvo.x);
            atual = proximo;
        }
        assert!((atual - alvo).length() < 1e-3);
    }
}
