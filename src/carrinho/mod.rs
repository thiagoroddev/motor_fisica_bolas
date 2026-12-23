//! Modo bancada de impacto com carrinho RC (`cargo run -- --carrinho`), fatia 1 da TASK-RF-001.
//!
//! O modo roda os mesmos sistemas do simulador principal para a bola (física, visual, comandos
//! de lançamento, prévia, HUD e câmera), com a sala na medida da arena e a bola de futebol de
//! campo, e acrescenta o carrinho RC com física própria (`physics::rc_car`). `Enter` alterna
//! entre dirigir o carrinho e usar o lançador do principal; o carrinho fica onde foi deixado.
//!
//! Fatia 2 (TASK-RF-003): a bola bate no carrinho (chassi e placa fixa à frente) e nas traves pelo
//! contato contínuo do solver (`BallContactBodies`), e o carrinho sente a reação. `M` troca a massa
//! do carrinho e `N` o material da placa.
//!
//! Fatia 3 (TASK-RF-004): `Tab` troca o implemento à frente do carrinho (placa fixa, pistão de
//! soco, lâmina e braço de escavadeira, `physics::implements`), com juntas movidas por atuador
//! cinemático. A entrada dos implementos é capturada no `Update` e consumida no passo fixo.
//!
//! A bola começa parada e solta no centro da quadra, à frente do carrinho (TASK-RF-064), e não
//! armada no ar à espera do Espaço, como no simulador principal.

mod arena;
mod camera;
mod implementos;

use std::f32::consts::FRAC_PI_2;

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
};

use crate::{
    ActiveBall, BallContactBodies, HudTelemetryText, OrbitCamera, RoomSimulationState,
    physics::{
        body_contact::{BodyImpact, ContactBodies, ContactBody, PLATE_MATERIALS, RoundedBox, SURFACE_ABS_PLASTIC},
        implements::{Implement, ImplementInput, ImplementKind, PUNCH_SPEEDS_M_S},
        math::{DQuat, DVec3},
        profile::{ALL_BALL_PROFILES, BallCategory},
        rc_car::{RC_CAR_1_10, RcCarInput, RcCarParams, RcCarState, resolve_round_obstacles, step_rc_car},
        solver::{BallKinematics, SurfaceMaterial},
    },
};
use arena::{
    ARENA_BOUNDS, ARENA_HEIGHT_M, ARENA_LENGTH_M, ARENA_WIDTH_M, COURT_LENGTH_M, GoalSide, POST_OBSTACLES,
    goal_bodies, goal_scored,
};

const FIXED_HZ: f64 = 240.0;
const CAR_START: (f64, f64, f64) = (-4.0, 0.0, 0.0);
/// Mira inicial do lançador: o gol leste, à frente do carrinho.
const LAUNCH_YAW_DEG: f64 = 90.0;
const GOAL_BANNER_S: f32 = 2.5;
/// A trava do placar se solta quando a bola volta a este ponto da quadra.
const GOAL_RELEASE_MARGIN_M: f64 = 1.0;
/// Massas do carrinho na tecla `M` (kg); a segunda é a do RC 1:10 de série.
const MASS_PRESETS_KG: [f64; 4] = [0.75, 1.5, 3.0, 6.0];
/// Posição do carrinho em `BallContactBodies` (os gols vêm depois). As formas dele são o chassi e,
/// depois, as peças do implemento.
const CART_BODY: usize = 0;

/// Abre a janela do modo carrinho. Não retorna enquanto a janela estiver aberta.
pub fn run() {
    let mode = CartMode::new();
    let bodies = BallContactBodies(arena_bodies(&mode));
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
        .insert_resource(bodies)
        .insert_resource(mode)
        .insert_resource(ImplementControls::default())
        .insert_resource(GoalState::default())
        .insert_resource(ControlMode::Driving)
        .add_systems(
            Startup,
            (
                arena::spawn_arena,
                spawn_scene,
                implementos::spawn_visuals.after(spawn_scene),
                rest_ball_at_start.after(spawn_scene),
            ),
        )
        .add_systems(
            FixedUpdate,
            (
                step_cart,
                step_implement,
                sync_cart_body,
                crate::step_physics_fixed,
                adopt_cart_contact,
                register_goals,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                toggle_control_mode,
                capture_implement_input,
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
                implementos::update_visuals,
                update_goal_banner,
                update_hud_visibility,
                update_cart_hud,
            ),
        )
        .run();
}

/// Estado do simulador principal configurado para a arena: sala 44×8×24 m, sem céu aberto,
/// bola de futebol de campo e sem autosave em `telemetry/`. A física já começa solta, e o lançador
/// parte do chão, no centro da quadra, mirando o gol leste.
fn arena_simulation_state() -> RoomSimulationState {
    let mut sim = RoomSimulationState {
        room_size: DVec3::new(ARENA_LENGTH_M, ARENA_HEIGHT_M, ARENA_WIDTH_M),
        open_sky_mode: false,
        autosave_enabled: false,
        paused: false,
        ..default()
    };
    sim.active_ball_index = ALL_BALL_PROFILES
        .iter()
        .position(|p| p.category == BallCategory::FootballField)
        .unwrap_or(0);
    sim.launch.spawn_pos = ball_start(ALL_BALL_PROFILES[sim.active_ball_index].radius);
    sim.launch.yaw_deg = LAUNCH_YAW_DEG;
    sim.launch.sidespin_rpm = 0.0;
    sim
}

/// Centro da bola encostada no chão, no meio da quadra.
fn ball_start(radius: f64) -> DVec3 {
    DVec3::new(0.0, radius, 0.0)
}

/// Deixa a bola parada no chão, no meio da quadra. Não mexe na mira do lançador.
fn rest_ball(sim: &mut RoomSimulationState, ball: &mut ActiveBall) {
    let profile = ball.profile;
    // O lançador limpa os contatos e a deformação do lance anterior; depois a bola fica em repouso.
    sim.launch.execute_on_ball(profile, &mut ball.kin, &mut ball.cond, &mut ball.gpu_deform);
    ball.kin = BallKinematics::new(ball_start(profile.radius), DVec3::ZERO, DVec3::ZERO);
    ball.kin.is_grounded = true;
    sim.reset_telemetry(ball.kin.pos.y, profile.radius, profile.name, &ball.cond);
}

fn rest_ball_at_start(mut sim: ResMut<RoomSimulationState>, mut balls: Query<&mut ActiveBall>) {
    if let Ok(mut ball) = balls.single_mut() {
        rest_ball(&mut sim, &mut ball);
    }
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
    /// Posições em `MASS_PRESETS_KG` e `PLATE_MATERIALS` (teclas `M` e `N`)
    mass_index: usize,
    material_index: usize,
    /// Implemento à frente do carrinho (tecla `Tab`)
    implement: Implement,
    /// Segundos restantes do aviso de troca recusada (a bola ocupa o lugar do implemento novo)
    blocked_switch_s: f32,
}

impl CartMode {
    fn new() -> Self {
        let mut mode = Self {
            params: RC_CAR_1_10,
            car: RcCarState::at(CAR_START.0, CAR_START.1, CAR_START.2),
            paused: false,
            mass_index: 1,
            material_index: 0,
            implement: Implement::new(ImplementKind::Plate),
            blocked_switch_s: 0.0,
        };
        mode.refresh_params();
        mode
    }

    /// Material das faces de impacto do implemento (tecla `N`).
    fn strike_material(&self) -> SurfaceMaterial {
        PLATE_MATERIALS[self.material_index]
    }

    /// Massa e alcance do carrinho com o implemento atual.
    fn refresh_params(&mut self) {
        self.params.mass_kg = MASS_PRESETS_KG[self.mass_index] + self.implement.mass_kg;
        self.params.front_overhang_m = self.implement.front_overhang_m(self.params.length_m * 0.5);
    }

    /// Inércia de guinada do corpo de contato: a do carrinho mais a do implemento, somada no centro
    /// das peças.
    fn yaw_inertia(&self) -> f64 {
        let (cx, cz) = self.implement.mass_center_xz();
        self.params.yaw_inertia() + self.implement.mass_kg * (cx * cx + cz * cz)
    }
}

/// O implemento `kind`, em repouso no carrinho onde ele está, não toca a bola: trocar para ele não
/// faz o contato começar com a bola já enterrada.
fn implement_fits(mode: &CartMode, kind: ImplementKind, ball_center: DVec3, ball_radius: f64) -> bool {
    let shapes: Vec<RoundedBox> =
        Implement::new(kind).shapes_at(1.0, mode.strike_material());
    let body = ContactBody::fixed(mode.car.x, mode.car.z, mode.car.yaw, &shapes);
    body.shapes.iter().all(|s| body.hit(&s.geometry, ball_center, ball_radius).depth < 0.0)
}

/// Chassi do carrinho que a bola toca, no referencial dele (rodas incluídas).
fn chassis_shape(params: &RcCarParams) -> RoundedBox {
    let rounding = 0.01;
    let (hl, hh, hw) = (params.length_m * 0.5, params.height_m * 0.5, params.width_m * 0.5);
    RoundedBox {
        name: "chassi",
        center: DVec3::new(0.0, hh, 0.0),
        rotation: DQuat::IDENTITY,
        half_extents: DVec3::new(hl - rounding, hh - rounding, hw - rounding),
        rounding,
        material: SURFACE_ABS_PLASTIC,
    }
}

/// Formas do carrinho: o chassi e as peças do implemento no início do passo.
fn cart_shapes(mode: &CartMode) -> Vec<RoundedBox> {
    let mut shapes = vec![chassis_shape(&mode.params)];
    shapes.extend(mode.implement.shapes_at_step_start(mode.strike_material()).iter().map(|(s, _)| *s));
    shapes
}

/// Corpos da arena: o carrinho primeiro (`CART_BODY`) e os dois gols.
fn arena_bodies(mode: &CartMode) -> ContactBodies {
    let car = &mode.car;
    let mut bodies = vec![ContactBody::dynamic(
        car.x,
        car.z,
        car.yaw,
        mode.params.mass_kg,
        mode.yaw_inertia(),
        &cart_shapes(mode),
    )];
    bodies.extend(goal_bodies());
    ContactBodies { bodies, ..Default::default() }
}

/// O corpo do carrinho parte da pose do início do passo, com a velocidade que o carrinho acabou de
/// integrar: sem contato, a bola vê o mesmo caminho que o carrinho fez.
fn sync_body_with_car(body: &mut ContactBody, mode: &CartMode) {
    let (car, p) = (&mode.car, &mode.params);
    body.x = car.prev_x;
    body.z = car.prev_z;
    body.yaw = car.prev_yaw;
    // O carrinho andou o passo na direção da guinada do início (integração semi-implícita).
    let mut at_start = *car;
    at_start.yaw = car.prev_yaw;
    let (vx, vz) = if mode.paused { (0.0, 0.0) } else { at_start.world_velocity() };
    body.vel = DVec3::new(vx, 0.0, vz);
    body.yaw_rate = if mode.paused { 0.0 } else { car.yaw_rate };
    body.inv_mass = 1.0 / p.mass_kg;
    body.inv_yaw_inertia = 1.0 / mode.yaw_inertia();
    // Peças do implemento na pose do início do passo e com o movimento do passo. Outro implemento
    // (Tab) troca as formas; o mesmo implemento só as move, sem perder o contato em andamento.
    let parts = mode.implement.shapes_at_step_start(mode.strike_material());
    let same_parts = body.shapes.len() == parts.len() + 1
        && body.shapes[1..].iter().zip(&parts).all(|(s, (g, _))| s.geometry.name == g.name);
    if !same_parts {
        *body = ContactBody { touched: body.touched, ..ContactBody::dynamic(body.x, body.z, body.yaw, p.mass_kg, mode.yaw_inertia(), &cart_shapes(mode)) };
        body.vel = DVec3::new(vx, 0.0, vz);
        body.yaw_rate = if mode.paused { 0.0 } else { car.yaw_rate };
    }
    for (shape, (geometry, motion)) in body.shapes[1..].iter_mut().zip(parts) {
        shape.geometry = geometry;
        shape.motion = motion;
    }
    body.touched = false;
}

/// Com contato no passo, o carrinho fica com a pose e a velocidade que o contato devolveu; sem
/// contato, segue como ele mesmo integrou.
fn adopt_contact(car: &mut RcCarState, body: &ContactBody) {
    if !body.touched {
        return;
    }
    car.x = body.x;
    car.z = body.z;
    car.yaw = body.yaw;
    car.set_world_velocity(body.vel.x, body.vel.z);
    car.yaw_rate = body.yaw_rate;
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

/// Entrada dos implementos entre o `Update` e o passo fixo.
#[derive(Resource, Default)]
struct ImplementControls(ImplementInput);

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
    resolve_round_obstacles(&mode.params, &mut mode.car, &POST_OBSTACLES);
}

/// Passo fixo do implemento com o comando capturado no `Update`, na escala de tempo da bola.
fn step_implement(
    time: Res<Time<Fixed>>,
    sim: Res<RoomSimulationState>,
    mut controls: ResMut<ImplementControls>,
    mut mode: ResMut<CartMode>,
) {
    let command = controls.0.take_command();
    let dt = if mode.paused { 0.0 } else { time.delta_secs_f64() * sim.time_scale };
    mode.implement.step(&command, dt);
}

/// Eixos dos implementos (`I/K`, `J/L`, `U/O`, `Y/H`) e o gatilho do soco (`F`), só dirigindo.
fn capture_implement_input(
    keys: Res<ButtonInput<KeyCode>>,
    control: Res<ControlMode>,
    mut controls: ResMut<ImplementControls>,
) {
    let driving = *control == ControlMode::Driving;
    let axis = |positive: KeyCode, negative: KeyCode| {
        if !driving {
            return 0.0;
        }
        f64::from(u8::from(keys.pressed(positive))) - f64::from(u8::from(keys.pressed(negative)))
    };
    controls.0.axes = [
        axis(KeyCode::KeyI, KeyCode::KeyK),
        axis(KeyCode::KeyJ, KeyCode::KeyL),
        axis(KeyCode::KeyU, KeyCode::KeyO),
        axis(KeyCode::KeyY, KeyCode::KeyH),
    ];
    if driving && keys.just_pressed(KeyCode::KeyF) {
        controls.0.press_punch();
    }
}

fn sync_cart_body(mode: Res<CartMode>, mut bodies: ResMut<BallContactBodies>) {
    if let Some(body) = bodies.0.bodies.get_mut(CART_BODY) {
        sync_body_with_car(body, &mode);
    }
}

fn adopt_cart_contact(mut mode: ResMut<CartMode>, bodies: Res<BallContactBodies>) {
    if let Some(body) = bodies.0.bodies.get(CART_BODY) {
        adopt_contact(&mut mode.car, body);
    }
}

fn register_goals(balls: Query<&ActiveBall>, mut goals: ResMut<GoalState>) {
    if let Ok(ball) = balls.single() {
        goals.observe(ball.kin.pos, ball.profile.radius);
    }
}

/// Teclas do modo dirigir: `R` volta o carrinho e a bola ao início, `P` pausa tudo, `C` alterna a câmera
/// lenta (`-` e `+` vêm de `handle_character_shortcuts`, comum aos dois modos), `M` troca a massa,
/// `N` o material das faces de impacto, `Tab` o implemento e `G` a velocidade do soco.
fn handle_driving_keys(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut balls: Query<&mut ActiveBall>,
    mut mode: ResMut<CartMode>,
    mut sim: ResMut<RoomSimulationState>,
) {
    mode.blocked_switch_s = (mode.blocked_switch_s - time.delta_secs()).max(0.0);
    if keys.just_pressed(KeyCode::KeyR) {
        mode.car = RcCarState::at(CAR_START.0, CAR_START.1, CAR_START.2);
        if let Ok(mut ball) = balls.single_mut() {
            rest_ball(&mut sim, &mut ball);
        }
        // Solta a bola que o lançador tenha deixado armada; a pausa do `P` continua valendo.
        sim.paused = mode.paused;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        mode.paused = !mode.paused;
        sim.paused = mode.paused;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        sim.time_scale = crate::toggle_slow_motion(sim.time_scale);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        mode.mass_index = (mode.mass_index + 1) % MASS_PRESETS_KG.len();
        mode.refresh_params();
    }
    if keys.just_pressed(KeyCode::KeyN) {
        mode.material_index = (mode.material_index + 1) % PLATE_MATERIALS.len();
    }
    if keys.just_pressed(KeyCode::Tab) {
        let next = mode.implement.kind.next();
        let fits = balls.single().map_or(true, |ball| implement_fits(&mode, next, ball.kin.pos, ball.profile.radius));
        if fits {
            mode.implement = Implement::new(next);
            mode.refresh_params();
        } else {
            mode.blocked_switch_s = 2.0;
        }
    }
    if keys.just_pressed(KeyCode::KeyG) {
        mode.implement.punch_speed_index = (mode.implement.punch_speed_index + 1) % PUNCH_SPEEDS_M_S.len();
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

/// Linha do HUD com o último impacto da bola num corpo (ASCII, como o HUD do principal).
fn impact_line(impact: Option<BodyImpact>) -> String {
    let Some(i) = impact else {
        return "Ultimo impacto: nenhum".into();
    };
    format!(
        "Ultimo impacto ({}): angulo {:.0} graus | v rel {:.1} m/s (normal {:.1}) | contato {:.1} ms | \
         compressao {:.1} cm\nBola sai a {:.1} m/s, {:.0} rpm | reacao no corpo: {:.2} m/s, impulso {:.2} N.s | \
         atuador {:.2} J",
        i.shape,
        i.incidence_deg,
        i.relative_speed,
        i.approach_speed,
        i.duration_s * 1e3,
        i.max_compression_m * 100.0,
        i.ball_exit_speed,
        i.ball_exit_spin_rpm,
        i.body_delta_v,
        i.impulse_on_body.x.hypot(i.impulse_on_body.z),
        i.actuator_work_j,
    )
}

/// Linha do HUD com os comandos e as juntas do implemento atual.
fn implement_line(implement: &Implement) -> String {
    let deg = |i: usize| implement.joints[i].q.to_degrees();
    match implement.kind {
        ImplementKind::Plate => "Placa fixa: sem comandos".into(),
        ImplementKind::Punch => format!(
            "F: soco | G: velocidade {:.0} m/s | curso {:.0} cm",
            PUNCH_SPEEDS_M_S[implement.punch_speed_index],
            implement.joints[0].q * 100.0
        ),
        ImplementKind::Blade => format!("I/K: inclinacao {:+.0} graus | J/L: angulo {:+.0} graus", deg(1), deg(0)),
        ImplementKind::Excavator => format!(
            "J/L: giro {:+.0} | I/K: lanca {:+.0} | U/O: braco {:+.0} | Y/H: cacamba {:+.0} (graus)",
            deg(0),
            deg(1),
            deg(2),
            deg(3)
        ),
    }
}

fn update_cart_hud(
    diagnostics: Res<DiagnosticsStore>,
    control: Res<ControlMode>,
    mode: Res<CartMode>,
    sim: Res<RoomSimulationState>,
    goals: Res<GoalState>,
    bodies: Res<BallContactBodies>,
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
    let impact = impact_line(bodies.0.last_impact);
    **text = match *control {
        ControlMode::Launcher => format!(
            "MODO LANCADOR | Espaco: lanca a bola | R: arma a bola | Enter: volta ao carrinho | FPS {fps:.0}\n{impact}\n{score}"
        ),
        ControlMode::Driving => format!(
            "MODO CARRINHO - RC 1:10 | Enter: lancador (la o Espaco lanca a bola) | FPS {fps:.0}{}\n\
             Velocidade [C: 1x/0.25x | - / +]: {:.2}x{}\n\
             Carrinho: {:.1} km/h ({:.2} m/s) | Direcao: {:+.0} graus\n\
             Implemento [Tab]: {}{} | Massa [M]: {:.2} kg | Faces [N]: {} (coeficientes hipoteticos, sem medicao)\n\
             {}\n\
             {impact}\n\
             {score}\n\
             W/S ou setas: acelera, freia e re | A/D: direcao | Espaco: freio de mao | R: reinicia carrinho e bola | P: pausa\n\
             Mouse: botao direito gira a camera, roda ajusta a distancia",
            if mode.paused {
                "   [PAUSADO]"
            } else if sim.paused {
                "   [BOLA ARMADA E PARADA: R solta no chao]"
            } else {
                ""
            },
            sim.time_scale,
            speed_label,
            car.speed() * 3.6,
            car.forward_speed,
            car.steer_angle.to_degrees(),
            mode.implement.kind.label(),
            if mode.blocked_switch_s > 0.0 { "  [TAB RECUSADO: a bola esta no lugar do proximo implemento]" } else { "" },
            mode.params.mass_kg,
            mode.strike_material().name,
            implement_line(&mode.implement),
        ),
    };
}

#[cfg(test)]
mod tests {
    use super::{
        ARENA_BOUNDS, CART_BODY, CartMode, GoalState, MASS_PRESETS_KG, adopt_contact, arena_bodies,
        arena_simulation_state, enforce_arena_rules, implement_fits, rest_ball, sync_body_with_car,
    };
    use crate::ActiveBall;
    use crate::physics::implements::{Implement, ImplementKind};
    use crate::physics::{
        body_contact::ContactBodies,
        interactor::InteractorTool,
        math::DVec3,
        profile::{ALL_BALL_PROFILES, BallCategory, CANONICAL_FOOTBALL},
        rc_car::{RcCarInput, RcCarState, step_rc_car},
        solver::{
            BallCondition, BallGpuDeformation, BallKinematics, CollisionPlane, FluidEnvironment,
            step_ball_with_bodies, step_single_ball,
        },
    };

    /// Trocar o implemento troca as formas do corpo, a massa e o alcance do carrinho; com o mesmo
    /// implemento, a sincronização só move as peças e não perde o contato em andamento.
    #[test]
    fn trocar_implemento_troca_formas_massa_e_alcance() {
        let mut modo = CartMode::new();
        let mut corpo = arena_bodies(&modo).bodies.swap_remove(CART_BODY);
        assert_eq!(corpo.shapes.len(), 2);
        assert!((modo.params.front_overhang_m - 0.035).abs() < 1e-12, "a placa deveria passar 3,5 cm: {}", modo.params.front_overhang_m);
        modo.implement = Implement::new(ImplementKind::Excavator);
        modo.refresh_params();
        sync_body_with_car(&mut corpo, &modo);
        assert_eq!(corpo.shapes.len(), 1 + modo.implement.parts.len());
        assert!((modo.params.mass_kg - (MASS_PRESETS_KG[1] + 0.6)).abs() < 1e-12);
        assert!(modo.params.front_overhang_m > 0.2, "a escavadeira alcança mais longe: {}", modo.params.front_overhang_m);
        corpo.shapes[3].contact = Some(Default::default());
        sync_body_with_car(&mut corpo, &modo);
        assert!(corpo.shapes[3].contact.is_some(), "a sincronização perdeu o contato em andamento");
    }

    /// Com a bola parada encostada na placa, a escavadeira nasceria com a caçamba dentro dela:
    /// a troca é recusada. Com a bola longe, a troca passa.
    #[test]
    fn tab_recusa_implemento_que_nasceria_dentro_da_bola() {
        let modo = CartMode::new();
        let r = CANONICAL_FOOTBALL.radius;
        let encostada = DVec3::new(modo.car.x + 0.26 + r + 0.002, r, 0.0);
        assert!(implement_fits(&modo, ImplementKind::Plate, encostada, r));
        assert!(!implement_fits(&modo, ImplementKind::Excavator, encostada, r));
        assert!(implement_fits(&modo, ImplementKind::Excavator, DVec3::new(modo.car.x + 3.0, r, 0.0), r));
    }

    fn estado(c: &RcCarState) -> [f64; 7] {
        [c.x, c.z, c.yaw, c.forward_speed, c.lateral_speed, c.yaw_rate, c.steer_angle]
    }

    /// Passo fixo do modo carrinho sem o Bevy: carrinho sem acelerar, corpo, 4 subpassos da bola e
    /// adoção da reação, na ordem do `FixedUpdate`.
    fn passo_fixo(modo: &mut CartMode, corpos: &mut ContactBodies, bola: &mut BallKinematics, cond: &mut BallCondition, planos: &[CollisionPlane]) {
        let dt = 1.0 / 240.0;
        modo.car.save_previous_step();
        step_rc_car(&modo.params, &mut modo.car, &RcCarInput::default(), &ARENA_BOUNDS, dt);
        sync_body_with_car(&mut corpos.bodies[CART_BODY], modo);
        let mut deformacao = BallGpuDeformation::default();
        for _ in 0..4 {
            step_ball_with_bodies(
                &CANONICAL_FOOTBALL,
                bola,
                cond,
                &mut deformacao,
                planos,
                corpos,
                &FluidEnvironment::default(),
                dt / 4.0,
                true,
            );
        }
        adopt_contact(&mut modo.car, &corpos.bodies[CART_BODY]);
    }

    /// A bola do modo, como a janela a cria e com a posição inicial aplicada.
    fn bola_inicial() -> (crate::RoomSimulationState, ActiveBall) {
        let mut sim = arena_simulation_state();
        let profile = ALL_BALL_PROFILES[sim.active_ball_index];
        let mut bola = ActiveBall {
            profile,
            kin: BallKinematics::new(DVec3::new(9.0, 3.0, 4.0), DVec3::new(5.0, 2.0, 1.0), DVec3::ZERO),
            cond: BallCondition::from_profile(profile, 42),
            gpu_deform: BallGpuDeformation::default(),
        };
        rest_ball(&mut sim, &mut bola);
        (sim, bola)
    }

    /// TASK-RF-064: a física começa solta e a bola fica parada no chão, à frente do carrinho; depois
    /// de um tempo em repouso (já adormecida), o carrinho bate nela e a empurra.
    #[test]
    fn bola_comeca_parada_no_chao_e_o_carrinho_a_empurra() {
        let (sim, mut bola) = bola_inicial();
        assert!(!sim.paused, "a bola começaria congelada");
        let r = bola.profile.radius;
        let planos = sim.build_planes();
        let mut modo = CartMode::new();
        let mut corpos = arena_bodies(&modo);
        for _ in 0..480 {
            passo_fixo(&mut modo, &mut corpos, &mut bola.kin, &mut bola.cond, &planos);
        }
        let p = bola.kin.pos;
        assert!(p.x.abs() < 1e-6 && (p.y - r).abs() < 1e-3 && p.z.abs() < 1e-6, "a bola saiu do lugar: {p:?}");
        modo.car.forward_speed = 6.0;
        for _ in 0..480 {
            passo_fixo(&mut modo, &mut corpos, &mut bola.kin, &mut bola.cond, &planos);
        }
        assert!(corpos.last_impact.is_some(), "o carrinho não bateu na bola");
        assert!(bola.kin.pos.x > 1.0, "a bola não andou: {:?}", bola.kin.pos);
    }

    /// O lançador parte do chão e mira o gol leste (+X).
    #[test]
    fn lancador_da_arena_parte_do_chao_mirando_o_gol_leste() {
        let (sim, mut bola) = bola_inicial();
        sim.launch.execute_on_ball(bola.profile, &mut bola.kin, &mut bola.cond, &mut bola.gpu_deform);
        assert!((bola.kin.pos.y - bola.profile.radius).abs() < 1e-12);
        assert!(bola.kin.vel.x > 10.0 && bola.kin.vel.y > 0.0 && bola.kin.vel.z.abs() < 1e-9, "{:?}", bola.kin.vel);
    }

    /// O contato dura mais que um passo fixo (~9 ms contra 4,2 ms): o carrinho tem de sentir a
    /// reação do contato inteiro, não só do passo em que ele começa.
    #[test]
    fn carrinho_sente_a_reacao_da_bola_em_todo_o_contato() {
        let planos = arena_simulation_state().build_planes();
        let r = CANONICAL_FOOTBALL.radius;
        let correr = |bola_x: f64| {
            let mut modo = CartMode::new();
            modo.car.forward_speed = 6.0;
            let mut corpos = arena_bodies(&modo);
            let mut bola = BallKinematics::new(DVec3::new(bola_x, r, 0.0), DVec3::ZERO, DVec3::ZERO);
            bola.is_grounded = true;
            let mut cond = BallCondition::from_profile(&CANONICAL_FOOTBALL, 42);
            for _ in 0..120 {
                passo_fixo(&mut modo, &mut corpos, &mut bola, &mut cond, &planos);
            }
            (modo.car.forward_speed, corpos.last_impact, bola.vel.x)
        };
        let (com_bola, impacto, bola_vx) = correr(-3.2);
        let (sem_bola, nenhum, _) = correr(15.0);
        assert!(nenhum.is_none());
        let impacto = impacto.expect("o carrinho não bateu na bola");
        let esperado = impacto.impulse_on_body.x / modo_massa();
        let medido = com_bola - sem_bola;
        assert!(
            (medido - esperado).abs() < 0.1 * esperado.abs() + 0.02,
            "o carrinho perdeu {medido:.3} m/s; o impulso do contato pede {esperado:.3} m/s"
        );
        // A bola sai do contato mais rápida que o carrinho chegou e segue à frente dele (rolando,
        // ela perde parte da velocidade para o giro).
        assert!(impacto.ball_exit_speed > 6.0, "a bola saiu a {:.3} m/s", impacto.ball_exit_speed);
        assert!(bola_vx > com_bola, "a bola ({bola_vx:.3} m/s) ficou atrás do carrinho ({com_bola:.3} m/s)");
    }

    fn modo_massa() -> f64 {
        CartMode::new().params.mass_kg
    }

    /// Sem contato no passo, o carrinho termina exatamente como ele mesmo integrou, e o corpo que a
    /// bola viu fez o mesmo caminho; com contato, o carrinho adota pose e velocidade do corpo.
    #[test]
    fn sem_contato_o_carrinho_segue_igual() {
        let dt = 1.0 / 240.0;
        let mut modo = CartMode::new();
        let mut corpo = arena_bodies(&modo).bodies.swap_remove(CART_BODY);
        for _ in 0..120 {
            modo.car.save_previous_step();
            let entrada = RcCarInput { throttle: 1.0, steer: 0.4, handbrake: false };
            step_rc_car(&modo.params, &mut modo.car, &entrada, &ARENA_BOUNDS, dt);
            sync_body_with_car(&mut corpo, &modo);
            corpo.advance_free(dt);
            let antes = estado(&modo.car);
            adopt_contact(&mut modo.car, &corpo);
            assert_eq!(antes, estado(&modo.car));
            assert!((corpo.x - modo.car.x).abs() < 1e-12 && (corpo.z - modo.car.z).abs() < 1e-12);
            assert!((corpo.yaw - modo.car.yaw).abs() < 1e-12);
        }
        corpo.touched = true;
        corpo.vel = DVec3::new(-1.0, 0.0, 0.5);
        corpo.yaw_rate = 2.0;
        adopt_contact(&mut modo.car, &corpo);
        let (vx, vz) = modo.car.world_velocity();
        assert!((vx + 1.0).abs() < 1e-12 && (vz - 0.5).abs() < 1e-12 && modo.car.yaw_rate == 2.0);
    }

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
