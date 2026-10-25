//! Modo bancada de impacto com carrinho RC (`cargo run -- --carrinho`), fatia 1 da TASK-RF-001.
//!
//! O modo roda os mesmos sistemas do simulador principal para a bola (física, visual, comandos
//! de lançamento, prévia, HUD e câmera), com a sala na medida da arena e a bola de futebol de
//! campo, e acrescenta o carrinho RC com física própria (`physics::rc_car`). `Enter` alterna
//! entre dirigir o carrinho e usar o lançador do principal; o carrinho fica onde foi deixado.
//! O contato carrinho–bola e o carrinho com as traves chegam na fatia 2 (TASK-RF-003).

mod arena;
mod camera;

use std::f32::consts::FRAC_PI_2;

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::{
    ActiveBall, HudTelemetryText, OrbitCamera, RoomSimulationState,
    physics::{
        math::DVec3,
        profile::{ALL_BALL_PROFILES, BallCategory},
        rc_car::{RC_CAR_1_10, RcCarInput, RcCarParams, RcCarState, step_rc_car},
    },
};
use arena::{
    ARENA_BOUNDS, ARENA_HEIGHT_M, ARENA_LENGTH_M, ARENA_WIDTH_M, COURT_LENGTH_M, GoalSide,
    goal_scored,
};

const FIXED_HZ: f64 = 240.0;
const CAR_START: (f64, f64, f64) = (-4.0, 0.0, 0.0);
const GOAL_BANNER_S: f32 = 2.5;
/// A trava do placar se solta quando a bola volta a este ponto da quadra.
const GOAL_RELEASE_MARGIN_M: f64 = 1.0;

/// Abre a janela do modo carrinho. Não retorna enquanto a janela estiver aberta.
pub fn run() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Bancada de impacto · carrinho RC".into(),
                resolution: (1480, 920).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .insert_resource(arena_simulation_state())
        .insert_resource(CartMode::new())
        .insert_resource(GoalState::default())
        .insert_resource(ControlMode::Driving)
        .add_systems(Startup, (arena::spawn_arena, spawn_scene))
        .add_systems(
            FixedUpdate,
            (crate::step_physics_fixed, step_cart, register_goals).chain(),
        )
        .add_systems(
            Update,
            (
                toggle_control_mode,
                (
                    crate::handle_calibration_inputs,
                    enforce_arena.after(crate::handle_calibration_inputs),
                    crate::update_orbit_camera.after(enforce_arena),
                    crate::update_hud_text.after(enforce_arena),
                )
                    .run_if(resource_equals(ControlMode::Launcher)),
                (
                    handle_driving_keys,
                    camera::follow_car.after(update_cart_visual),
                )
                    .run_if(resource_equals(ControlMode::Driving)),
                crate::handle_character_shortcuts,
                crate::interpolate_ball_visuals,
                crate::draw_room_and_trajectory_gizmos,
                arena::draw_court_lines,
                update_cart_visual,
                update_goal_banner,
                update_hud_visibility,
                update_cart_hud,
            ),
        )
        .run();
}

/// Estado do simulador principal configurado para a arena: sala 44×8×24 m, sem céu aberto,
/// bola de futebol de campo e sem autosave em `telemetry/`.
fn arena_simulation_state() -> RoomSimulationState {
    let mut sim = RoomSimulationState {
        room_size: DVec3::new(ARENA_LENGTH_M, ARENA_HEIGHT_M, ARENA_WIDTH_M),
        open_sky_mode: false,
        autosave_enabled: false,
        ..default()
    };
    sim.active_ball_index = ALL_BALL_PROFILES
        .iter()
        .position(|p| p.category == BallCategory::FootballField)
        .unwrap_or(0);
    sim
}

/// Mantém as regras da arena depois das teclas do principal: a sala não troca de tamanho, não
/// vira céu aberto e a posição de lançamento fica dentro dela (neutraliza `T`, `9` e os presets
/// de 15 m e 35 m, que não cabem numa quadra com teto de 8 m).
fn enforce_arena_rules(sim: &mut RoomSimulationState) {
    sim.room_size = DVec3::new(ARENA_LENGTH_M, ARENA_HEIGHT_M, ARENA_WIDTH_M);
    sim.open_sky_mode = false;
    let r = ALL_BALL_PROFILES[sim.active_ball_index].radius;
    let spawn = &mut sim.launch.spawn_pos;
    spawn.x = spawn.x.clamp(-ARENA_LENGTH_M * 0.5 + r, ARENA_LENGTH_M * 0.5 - r);
    spawn.y = spawn.y.clamp(r, ARENA_HEIGHT_M - r);
    spawn.z = spawn.z.clamp(-ARENA_WIDTH_M * 0.5 + r, ARENA_WIDTH_M * 0.5 - r);
}

fn enforce_arena(mut sim: ResMut<RoomSimulationState>) {
    enforce_arena_rules(&mut sim);
}

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
enum ControlMode {
    Driving,
    Launcher,
}

#[derive(Resource)]
struct CartMode {
    params: RcCarParams,
    car: RcCarState,
    /// Pausa do carrinho, separada da pausa do principal, que também marca a bola armada à
    /// espera do Espaço: o carrinho anda enquanto a bola espera o lançamento.
    paused: bool,
}

impl CartMode {
    fn new() -> Self {
        Self {
            params: RC_CAR_1_10,
            car: RcCarState::at(CAR_START.0, CAR_START.1, CAR_START.2),
            paused: false,
        }
    }
}

/// Placar com trava: um gol conta uma vez até a bola voltar à quadra.
#[derive(Resource, Default)]
struct GoalState {
    west: u32,
    east: u32,
    latched: bool,
    banner: Option<(GoalSide, f32)>,
}

impl GoalState {
    fn observe(&mut self, ball_center: DVec3, ball_radius: f64) -> Option<GoalSide> {
        if self.latched {
            if ball_center.x.abs() < COURT_LENGTH_M * 0.5 - GOAL_RELEASE_MARGIN_M {
                self.latched = false;
            }
            return None;
        }
        let side = goal_scored(ball_center, ball_radius)?;
        match side {
            GoalSide::West => self.west += 1,
            GoalSide::East => self.east += 1,
        }
        self.latched = true;
        self.banner = Some((side, GOAL_BANNER_S));
        Some(side)
    }
}

#[derive(Component)]
pub struct CartVisual;

#[derive(Component)]
struct WheelVisual {
    front: bool,
}

#[derive(Component)]
struct CartHud;

fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sim: ResMut<RoomSimulationState>,
    mode: Res<CartMode>,
) {
    // A mesma bola do simulador principal (materiais, anéis e gomos).
    crate::spawn_active_ball(&mut commands, &mut meshes, &mut materials, &mut sim);

    let p = &mode.params;
    let (length, width, height) = (p.length_m as f32, p.width_m as f32, p.height_m as f32);
    let wheel_radius = p.wheel_radius_m as f32;
    let chassis = materials.add(StandardMaterial {
        base_color: Color::srgb(0.12, 0.12, 0.14),
        perceptual_roughness: 0.6,
        ..default()
    });
    let shell = materials.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.10, 0.10),
        perceptual_roughness: 0.35,
        ..default()
    });
    let tire = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.05, 0.05),
        perceptual_roughness: 0.95,
        ..default()
    });
    let wheel_mesh = meshes.add(Cylinder::new(wheel_radius, 0.03));
    let half_wheelbase = p.wheelbase_m as f32 * 0.5;
    let half_track = p.track_m as f32 * 0.5;
    commands
        .spawn((CartVisual, Transform::default(), Visibility::default()))
        .with_children(|car| {
            car.spawn((
                Mesh3d(meshes.add(Cuboid::new(length, height * 0.4, width * 0.95))),
                MeshMaterial3d(chassis.clone()),
                Transform::from_xyz(0.0, wheel_radius + 0.012, 0.0),
            ));
            car.spawn((
                Mesh3d(meshes.add(Cuboid::new(length * 0.55, height * 0.45, width * 0.8))),
                MeshMaterial3d(shell),
                Transform::from_xyz(-length * 0.05, wheel_radius + height * 0.5, 0.0),
            ));
            for (x, front) in [(half_wheelbase, true), (-half_wheelbase, false)] {
                for z in [-half_track, half_track] {
                    car.spawn((
                        Mesh3d(wheel_mesh.clone()),
                        MeshMaterial3d(tire.clone()),
                        Transform::from_xyz(x, wheel_radius, z),
                        WheelVisual { front },
                    ));
                }
            }
        });

    commands.spawn((
        DirectionalLight {
            illuminance: 11_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-10.0, 20.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 3_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(12.0, 10.0, -10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    // A câmera tem os dois comportamentos: 3ª pessoa dirigindo e a órbita do principal no lançador.
    commands.spawn((
        Camera3d::default(),
        camera::ThirdPersonCamera::default(),
        OrbitCamera::default(),
        Transform::default(),
    ));
    // HUD do principal (só no lançador) e HUD do carrinho (rodapé, nos dois modos).
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 13.8.into(),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.96, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(12.0),
            ..default()
        },
        Visibility::Hidden,
        HudTelemetryText,
    ));
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 14.5.into(),
            ..default()
        },
        TextColor(Color::srgb(0.98, 0.95, 0.80)),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            left: Val::Px(12.0),
            ..default()
        },
        CartHud,
    ));
}

fn toggle_control_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mut control: ResMut<ControlMode>,
    mut cameras: Query<&mut camera::ThirdPersonCamera>,
) {
    if !keys.just_pressed(KeyCode::Enter) {
        return;
    }
    *control = match *control {
        ControlMode::Driving => ControlMode::Launcher,
        ControlMode::Launcher => {
            // Volta a câmera para trás do carrinho de uma vez, sem atravessar a quadra.
            for mut camera in &mut cameras {
                camera.snap_next_frame();
            }
            ControlMode::Driving
        }
    };
}

fn driver_input(keys: &ButtonInput<KeyCode>) -> RcCarInput {
    let axis = |positive: [KeyCode; 2], negative: [KeyCode; 2]| {
        let on = |set: [KeyCode; 2]| set.iter().any(|k| keys.pressed(*k));
        f64::from(u8::from(on(positive))) - f64::from(u8::from(on(negative)))
    };
    RcCarInput {
        throttle: axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]),
        steer: axis([KeyCode::KeyA, KeyCode::ArrowLeft], [KeyCode::KeyD, KeyCode::ArrowRight]),
        handbrake: keys.pressed(KeyCode::Space),
    }
}

/// Passo fixo do carrinho, na mesma escala de tempo da bola. Fora do modo dirigir ele não recebe
/// entrada e para sozinho onde estiver.
fn step_cart(
    time: Res<Time<Fixed>>,
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlMode>,
    sim: Res<RoomSimulationState>,
    mut mode: ResMut<CartMode>,
) {
    let mode = &mut *mode;
    mode.car.save_previous_step();
    if mode.paused {
        return;
    }
    let input = if *control == ControlMode::Driving {
        driver_input(&keys)
    } else {
        RcCarInput::default()
    };
    let dt = time.delta_secs_f64() * sim.time_scale;
    step_rc_car(&mode.params, &mut mode.car, &input, &ARENA_BOUNDS, dt);
}

fn register_goals(balls: Query<&ActiveBall>, mut goals: ResMut<GoalState>) {
    if let Ok(ball) = balls.single() {
        goals.observe(ball.kin.pos, ball.profile.radius);
    }
}

/// Teclas do modo dirigir: `R` volta o carrinho ao início, `P` pausa tudo e `C` alterna a câmera
/// lenta (`-` e `+` vêm de `handle_character_shortcuts`, comum aos dois modos).
fn handle_driving_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<CartMode>,
    mut sim: ResMut<RoomSimulationState>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        mode.car = RcCarState::at(CAR_START.0, CAR_START.1, CAR_START.2);
    }
    if keys.just_pressed(KeyCode::KeyP) {
        mode.paused = !mode.paused;
        sim.paused = mode.paused;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        sim.time_scale = crate::toggle_slow_motion(sim.time_scale);
    }
}

/// Carrinho desenhado entre os dois últimos passos fixos, como a bola do principal.
fn update_cart_visual(
    time: Res<Time<Fixed>>,
    mode: Res<CartMode>,
    mut car: Query<&mut Transform, (With<CartVisual>, Without<WheelVisual>)>,
    mut wheels: Query<(&WheelVisual, &mut Transform), Without<CartVisual>>,
) {
    let alpha = time.overstep_fraction_f64();
    let state = &mode.car;
    let lerp = |a: f64, b: f64| a + (b - a) * alpha;
    let yaw_delta = (state.yaw - state.prev_yaw + std::f64::consts::PI)
        .rem_euclid(std::f64::consts::TAU)
        - std::f64::consts::PI;
    if let Ok(mut transform) = car.single_mut() {
        transform.translation = Vec3::new(
            lerp(state.prev_x, state.x) as f32,
            0.0,
            lerp(state.prev_z, state.z) as f32,
        );
        transform.rotation = Quat::from_rotation_y((state.prev_yaw + yaw_delta * alpha) as f32);
    }
    for (wheel, mut transform) in &mut wheels {
        let steer = if wheel.front { state.steer_angle as f32 } else { 0.0 };
        transform.rotation = Quat::from_rotation_y(steer)
            * Quat::from_rotation_z(-state.wheel_angle as f32)
            * Quat::from_rotation_x(FRAC_PI_2);
    }
}

fn update_goal_banner(time: Res<Time>, mut goals: ResMut<GoalState>) {
    if let Some((_, remaining)) = goals.banner.as_mut() {
        *remaining -= time.delta_secs();
        if *remaining <= 0.0 {
            goals.banner = None;
        }
    }
}

fn update_hud_visibility(
    control: Res<ControlMode>,
    mut main_hud: Query<&mut Visibility, With<HudTelemetryText>>,
) {
    if !control.is_changed() {
        return;
    }
    let wanted = if *control == ControlMode::Launcher {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut main_hud {
        *visibility = wanted;
    }
}

fn update_cart_hud(
    diagnostics: Res<DiagnosticsStore>,
    control: Res<ControlMode>,
    mode: Res<CartMode>,
    sim: Res<RoomSimulationState>,
    goals: Res<GoalState>,
    mut texts: Query<&mut Text, With<CartHud>>,
) {
    let Ok(mut text) = texts.single_mut() else {
        return;
    };
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    let speed_label = if sim.time_scale < 1.0 - 1e-9 {
        "  << CAMERA LENTA >>"
    } else if sim.time_scale > 1.0 + 1e-9 {
        "  (ACELERADO)"
    } else {
        ""
    };
    let banner = goals
        .banner
        .map(|(side, _)| format!("   >>> GOL NO GOL {} <<<", side.label()))
        .unwrap_or_default();
    let score = format!("Placar: OESTE {} x {} LESTE{}", goals.west, goals.east, banner);
    let car = &mode.car;
    **text = match *control {
        ControlMode::Launcher => format!(
            "MODO LANCADOR (comandos do simulador principal) | Enter: volta ao carrinho | FPS {fps:.0}\n{score}"
        ),
        ControlMode::Driving => format!(
            "MODO CARRINHO - RC 1:10, ABS ({:.1} kg) | Enter: lancador | FPS {fps:.0}{}\n\
             Velocidade [C: 1x/0.25x | - / +]: {:.2}x{}\n\
             Carrinho: {:.1} km/h ({:.2} m/s) | Direcao: {:+.0} graus\n\
             {score}\n\
             W/S ou setas: acelera, freia e re | A/D: direcao | Espaco: freio de mao | R: reinicia | P: pausa\n\
             Mouse: botao direito gira a camera, roda ajusta a distancia\n\
             Fatia 1: o carrinho ainda atravessa a bola e as traves (contato na fatia 2)",
            mode.params.mass_kg,
            if mode.paused { "   [PAUSADO]" } else { "" },
            sim.time_scale,
            speed_label,
            car.speed() * 3.6,
            car.forward_speed,
            car.steer_angle.to_degrees(),
        ),
    };
}

#[cfg(test)]
mod tests {
    use super::{GoalState, arena_simulation_state, enforce_arena_rules};
    use crate::physics::{
        interactor::InteractorTool,
        math::DVec3,
        profile::{ALL_BALL_PROFILES, BallCategory},
        solver::{BallCondition, BallGpuDeformation, BallKinematics, step_single_ball},
    };

    #[test]
    fn arena_comeca_com_futebol_de_campo_sem_autosave_nem_ceu_aberto() {
        let sim = arena_simulation_state();
        assert_eq!(ALL_BALL_PROFILES[sim.active_ball_index].category, BallCategory::FootballField);
        assert!(!sim.autosave_enabled && !sim.open_sky_mode);
        assert_eq!((sim.room_size.x, sim.room_size.y, sim.room_size.z), (44.0, 8.0, 24.0));
    }

    #[test]
    fn regra_da_arena_desfaz_ceu_aberto_tamanho_e_posicao_fora() {
        let mut sim = arena_simulation_state();
        // O que T, 9 e o preset de 35 m fazem no simulador principal.
        sim.open_sky_mode = true;
        sim.room_size = DVec3::new(3.0, 3.0, 3.0);
        sim.launch.spawn_pos = DVec3::new(30.0, 35.0, -20.0);
        enforce_arena_rules(&mut sim);
        let r = ALL_BALL_PROFILES[sim.active_ball_index].radius;
        assert!(!sim.open_sky_mode);
        assert_eq!((sim.room_size.x, sim.room_size.y, sim.room_size.z), (44.0, 8.0, 24.0));
        let s = sim.launch.spawn_pos;
        assert_eq!((s.x, s.y, s.z), (22.0 - r, 8.0 - r, -12.0 + r));
    }

    #[test]
    fn trava_conta_um_gol_e_solta_quando_a_bola_volta_a_quadra() {
        let mut gols = GoalState::default();
        let r = 0.11;
        assert!(gols.observe(DVec3::new(20.3, 0.5, 0.0), r).is_some());
        // Sai pelo fundo e volta para a boca do gol: não conta de novo.
        assert!(gols.observe(DVec3::new(21.5, 0.5, 0.0), r).is_none());
        assert!(gols.observe(DVec3::new(20.3, 0.5, 0.0), r).is_none());
        assert_eq!(gols.east, 1);
        // Voltou à quadra: o próximo gol conta.
        assert!(gols.observe(DVec3::new(10.0, r, 0.0), r).is_none());
        assert!(gols.observe(DVec3::new(20.3, 0.5, 0.0), r).is_some());
        assert_eq!(gols.east, 2);
    }

    /// Mesmo laço do `step_physics_fixed` do principal (4 subpassos), sem o Bevy.
    #[test]
    fn lancamento_do_principal_contra_o_gol_conta_um_unico_gol() {
        let mut sim = arena_simulation_state();
        let profile = ALL_BALL_PROFILES[sim.active_ball_index];
        sim.launch.tool = InteractorTool::DirectLaunch;
        sim.launch.spawn_pos = DVec3::new(8.0, profile.radius, 0.0);
        sim.launch.yaw_deg = 90.0;
        sim.launch.pitch_deg = 4.0;
        sim.launch.speed_m_s = 14.0;
        sim.launch.topspin_rpm = 0.0;
        sim.launch.sidespin_rpm = 0.0;
        sim.launch.gyrospin_rpm = 0.0;
        let mut kin = BallKinematics::new(sim.launch.spawn_pos, DVec3::ZERO, DVec3::ZERO);
        let mut cond = BallCondition::from_profile(profile, 42);
        let mut deform = BallGpuDeformation::default();
        sim.launch.execute_on_ball(profile, &mut kin, &mut cond, &mut deform);
        assert!(kin.vel.x > 10.0, "a mira precisa apontar para o gol leste: {:?}", kin.vel);
        let planes = sim.build_planes();
        let mut gols = GoalState::default();
        let mut maior_x = 0.0_f64;
        for _ in 0..(12 * 240) {
            for _ in 0..4 {
                step_single_ball(
                    profile,
                    &mut kin,
                    &mut cond,
                    &mut deform,
                    &planes,
                    &sim.env,
                    1.0 / 960.0,
                    sim.use_continuous_contact,
                );
            }
            maior_x = maior_x.max(kin.pos.x);
            gols.observe(kin.pos, profile.radius);
        }
        assert!(maior_x > 20.0, "a bola não chegou ao gol");
        assert_eq!((gols.west, gols.east), (0, 1));
    }
}
