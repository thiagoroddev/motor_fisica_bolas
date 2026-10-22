use std::{env, time::Duration};

use avian3d::prelude::*;
use bevy::{prelude::*, time::TimeUpdateStrategy};

const BASE_HZ: f64 = 240.0;
const STEPS: usize = 1200;

#[derive(Resource, Clone, Copy)]
struct Rig {
    torso: Entity,
    thigh: Entity,
    shin: Entity,
    foot: Entity,
    ball: Entity,
    hip_joint: Entity,
    knee_joint: Entity,
}

#[derive(Component)]
struct HipMotor;

#[derive(Component)]
struct KneeMotor;

#[derive(Resource)]
struct RunMode(String);

fn main() {
    let mode = env::args().nth(1).unwrap_or_else(|| "control".to_owned());
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, PhysicsPlugins::new(FixedUpdate)))
        .insert_resource(Time::<Fixed>::from_hz(BASE_HZ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / BASE_HZ,
        )))
        .insert_resource(Time::<Physics>::default().with_relative_speed(0.5))
        .insert_resource(Gravity(Vec3::new(0.0, -9.81, 0.0)))
        .insert_resource(RunMode(mode.clone()))
        .add_systems(Startup, setup)
        .add_systems(FixedPreUpdate, drive_motors);

    app.finish();
    app.cleanup();
    app.update();

    let rig = *app.world().resource::<Rig>();
    println!("candidate=avian version=0.8.0 mode={mode} fixed_hz=240 physics_scale=0.5 steps={STEPS}");
    for step in 1..=STEPS {
        app.update();
        if matches!(step, 240 | 480 | 672 | 816 | 960 | 1200) {
            print_sample(app.world(), &rig, step);
        }
    }
}

fn setup(world: &mut World) {
    let mode = world.resource::<RunMode>().0.clone();
    let torso = world
        .spawn((
            RigidBody::Static,
            Collider::cuboid(0.2, 0.3, 0.18),
            Position(Vec3::new(0.0, 1.45, 0.0)),
        ))
        .id();

    let thigh = world
        .spawn((
            RigidBody::Dynamic,
            SleepingDisabled,
            Collider::capsule(0.12, 0.36),
            Position(Vec3::new(0.0, 0.85, 0.0)),
        ))
        .id();
    let hip_joint = world
        .spawn((
            RevoluteJoint::new(torso, thigh)
                .with_hinge_axis(Vec3::Z)
                .with_local_anchor1(Vec3::new(0.0, -0.3, 0.0))
                .with_local_anchor2(Vec3::new(0.0, 0.3, 0.0)),
            HipMotor,
        ))
        .id();

    let shin = world
        .spawn((
            RigidBody::Dynamic,
            SleepingDisabled,
            Collider::capsule(0.09, 0.32),
            Position(Vec3::new(0.0, 0.3, 0.0)),
        ))
        .id();
    let knee_joint = world
        .spawn((
            RevoluteJoint::new(thigh, shin)
                .with_hinge_axis(Vec3::Z)
                .with_local_anchor1(Vec3::new(0.0, -0.3, 0.0))
                .with_local_anchor2(Vec3::new(0.0, 0.25, 0.0)),
            KneeMotor,
        ))
        .id();

    let foot = world
        .spawn((
            RigidBody::Dynamic,
            SleepingDisabled,
            Collider::cuboid(0.22, 0.07, 0.09),
            Position(Vec3::new(0.2, 0.05, 0.0)),
        ))
        .id();
    world.spawn(
        FixedJoint::new(shin, foot)
            .with_local_anchor1(Vec3::new(0.0, -0.25, 0.0))
            .with_local_anchor2(Vec3::new(-0.2, 0.0, 0.0)),
    );

    let ball_x = if mode == "contact" { 0.62 } else { 1.5 };
    let ball_body = if mode == "contact" {
        RigidBody::Dynamic
    } else {
        RigidBody::Static
    };
    let ball = world
        .spawn((
            ball_body,
            SleepingDisabled,
            Collider::sphere(0.18),
            Position(Vec3::new(ball_x, 0.33, 0.0)),
            Restitution::new(0.35),
        ))
        .id();
    if mode == "contact" {
        world.spawn((
            RigidBody::Static,
            Collider::cuboid(6.0, 0.04, 2.0),
            Position(Vec3::new(0.0, -0.06, 0.0)),
        ));
    }

    world.insert_resource(Rig {
        torso,
        thigh,
        shin,
        foot,
        ball,
        hip_joint,
        knee_joint,
    });
}

fn drive_motors(
    time: Res<Time<Fixed>>,
    mode: Res<RunMode>,
    mut query: Query<(&mut RevoluteJoint, Option<&HipMotor>, Option<&KneeMotor>)>,
) {
    let t = time.elapsed_secs_f64();
    let enabled = mode.0 != "no-input";
    for (mut joint, hip, knee) in &mut query {
        let (target, enabled, max_torque) = if hip.is_some() {
            (
                if t < 2.8 { -0.7 } else { 0.8 },
                enabled && (1.0..4.5).contains(&t),
                30.0,
            )
        } else if knee.is_some() {
            (
                if t < 3.4 { 0.8 } else { 0.0 },
                enabled && (2.0..4.5).contains(&t),
                20.0,
            )
        } else {
            continue;
        };

        joint.motor.enabled = enabled;
        joint.motor.target_position = target;
        joint.motor.max_torque = max_torque;
        joint.motor.motor_model = MotorModel::SpringDamper {
            frequency: 4.0,
            damping_ratio: 0.9,
        };
    }
}

fn print_sample(world: &World, rig: &Rig, step: usize) {
    let pos = |entity| world.get::<Position>(entity).map(|p| p.0).unwrap_or(Vec3::ZERO);
    let velocity = |entity| {
        world
            .get::<LinearVelocity>(entity)
            .map(|v| v.0)
            .unwrap_or(Vec3::ZERO)
    };
    let hip = world.get::<RevoluteJoint>(rig.hip_joint).unwrap().motor.target_position;
    let knee = world.get::<RevoluteJoint>(rig.knee_joint).unwrap().motor.target_position;
    let joint_edges = world
        .resource::<dynamics::joints::joint_graph::JointGraph>()
        .graph()
        .edge_count();
    println!(
        "t={:.3} joint_edges={joint_edges} hip_target={hip:.3} knee_target={knee:.3} torso={:?} thigh={:?} shin={:?} foot={:?} foot_v={:?} ball={:?} ball_v={:?}",
        step as f64 / BASE_HZ,
        pos(rig.torso),
        pos(rig.thigh),
        pos(rig.shin),
        pos(rig.foot),
        velocity(rig.foot),
        pos(rig.ball),
        velocity(rig.ball),
    );
}
