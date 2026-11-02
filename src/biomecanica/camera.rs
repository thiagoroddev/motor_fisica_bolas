//! Câmera orbital e presets de visualização para o estúdio biomecânico.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
};

#[derive(Component)]
pub struct MainCamera;

#[derive(Resource)]
pub struct ViewState {
    pub selected: usize,
    pub muscles: bool,
    pub camera: usize,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target: Vec3,
    pub frames: u32,
    pub capture: Option<String>,
    pub captured: bool,
}

impl ViewState {
    pub fn preset(&mut self, index: usize) {
        self.camera = index % 3;
        (self.yaw, self.pitch, self.distance, self.target) = match self.camera {
            1 => (-1.10, 0.24, 1.45, Vec3::new(-0.13, 0.32, 0.12)), // Detalhe do Pé
            2 => (-2.50, 0.30, 7.0, Vec3::new(0., 0.9, 1.3)),       // Visão de Campo
            _ => (-2.45, 0.18, 3.8, Vec3::new(-0.03, 0.85, 0.1)),    // Visão Geral
        };
    }
}

impl Default for ViewState {
    fn default() -> Self {
        let mut view = Self {
            selected: 4, // Começa no tornozelo por padrão
            muscles: true,
            camera: 0,
            yaw: 0.,
            pitch: 0.,
            distance: 0.,
            target: Vec3::ZERO,
            frames: 0,
            capture: None,
            captured: false,
        };
        view.preset(0);
        view
    }
}

pub fn orbit_camera(
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut view: ResMut<ViewState>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    if mouse.pressed(MouseButton::Right) {
        view.yaw -= motion.delta.x * 0.006;
        view.pitch = (view.pitch + motion.delta.y * 0.004).clamp(0.02, 1.3);
    }
    if scroll.delta.y.abs() > 0.0 {
        view.distance = (view.distance - scroll.delta.y * 0.25).clamp(0.6, 20.);
    }
    let rotation = Quat::from_rotation_y(view.yaw) * Quat::from_rotation_x(-view.pitch);
    camera.translation = view.target + rotation * (Vec3::Z * view.distance);
    camera.look_at(view.target, Vec3::Y);
}
