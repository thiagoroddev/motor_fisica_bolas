use std::{env, time::Duration};

use bevy::{prelude::*, time::TimeUpdateStrategy};
use bevy_rapier3d::prelude::*;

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
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        RapierPhysicsPlugin::<NoUserData>::default().in_schedule(FixedUpdate),
    ))
    .insert_resource(Time::<Fixed>::from_hz(BASE_HZ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / BASE_HZ,
    )))
    .insert_resource(TimestepMode::Fixed {
        dt: 1.0 / 480.0,
        substeps: 4,
    })
    .insert_resource(RunMode(mode.clone()))
    .add_systems(Startup, setup)
    .add_systems(FixedPreUpdate, drive_motors);

    app.finish();
    app.cleanup();
    app.update();

    let rig = *app.world().resource::<Rig>();
    println!("candidate=rapier version=0.37.0 mode={mode} fixed_hz=240 rapier_dt=1/480 substeps=4 steps={STEPS}");
    for step in 1..=STEPS {
        app.update();
        if matches!(step, 240 | 480 | 672 | 816 | 960 | 1200) {
            print_sample(app.world(), &rig, step);
        }
    }
}

fn setup(mut commands: Commands, mode: Res<RunMode>) {
    let torso = commands
        .spawn((
            RigidBody::Fixed,
            Collider::cuboid(0.1, 0.15, 0.09),
            Transform::from_xyz(0.0, 1.45, 0.0),
        ))
        .id();

    let thigh = commands
        .spawn((
            RigidBody::Dynamic,
            Collider::capsule_y(0.18, 0.12),
            Transform::from_xyz(0.0, 0.85, 0.0),
            ImpulseJoint::new(
                torso,
                RevoluteJointBuilder::new(Vec3::Z)
                    .local_anchor1(Vec3::new(0.0, -0.3, 0.0))
                    .local_anchor2(Vec3::new(0.0, 0.3, 0.0))
                    .motor_max_force(0.0),
            ),
            HipMotor,
        ))
        .id();

    let shin = commands
        .spawn((
            RigidBody::Dynamic,
            Collider::capsule_y(0.16, 0.09),
            Transform::from_xyz(0.0, 0.3, 0.0),
            ImpulseJoint::new(
                thigh,
                RevoluteJointBuilder::new(Vec3::Z)
                    .local_anchor1(Vec3::new(0.0, -0.3, 0.0))
                    .local_anchor2(Vec3::new(0.0, 0.25, 0.0))
                    .motor_max_force(0.0),
            ),
            KneeMotor,
        ))
        .id();

    let foot = commands
        .spawn((
            RigidBody::Dynamic,
            Collider::cuboid(0.11, 0.035, 0.045),
            Transform::from_xyz(0.2, 0.05, 0.0),
            ImpulseJoint::new(
                shin,
                FixedJointBuilder::new()
                    .local_anchor1(Vec3::new(0.0, -0.25, 0.0))
                    .local_anchor2(Vec3::new(-0.2, 0.0, 0.0)),
            ),
        ))
        .id();

    let ball_x = if mode.0 == "contact" { 0.62 } else { 1.5 };
    let ball_body = if mode.0 == "contact" {
        RigidBody::Dynamic
    } else {
        RigidBody::Fixed
    };
    let ball = commands
        .spawn((
            ball_body,
            Collider::ball(0.18),
            Transform::from_xyz(ball_x, 0.33, 0.0),
            Restitution::coefficient(0.35),
        ))
        .id();
    if mode.0 == "contact" {
        commands.spawn((
            RigidBody::Fixed,
            Collider::cuboid(3.0, 0.02, 1.0),
            Transform::from_xyz(0.0, -0.06, 0.0),
        ));
    }

    commands.insert_resource(Rig {
        torso,
        thigh,
        shin,
        foot,
        ball,
        hip_joint: thigh,
        knee_joint: shin,
    });
}

fn drive_motors(
    time: Res<Time<Fixed>>,
    mode: Res<RunMode>,
    mut query: Query<(&mut ImpulseJoint, Option<&HipMotor>, Option<&KneeMotor>)>,
) {
    let t = time.elapsed_secs_f64();
    let enabled = mode.0 != "no-input";
    for (mut joint, hip, knee) in &mut query {
        let (target, motor_on) = if hip.is_some() {
            (if t < 2.8 { -0.7 } else { 0.8 }, enabled && (1.0..4.5).contains(&t))
        } else if knee.is_some() {
            (if t < 3.4 { 0.8 } else { 0.0 }, enabled && (2.0..4.5).contains(&t))
        } else {
            continue;
        };

        if let TypedJoint::RevoluteJoint(revolute) = &mut joint.data {
            revolute.set_motor_max_force(if motor_on { 300.0 } else { 0.0 });
            if motor_on {
                revolute.set_motor_position(target, 800.0, 40.0);
            }
        }
    }
}

fn print_sample(world: &World, rig: &Rig, step: usize) {
    let position = |entity| world.get::<Transform>(entity).map(|t| t.translation).unwrap_or(Vec3::ZERO);
    let rotation = |entity| world.get::<Transform>(entity).map(|t| t.rotation).unwrap_or(Quat::IDENTITY);
    let velocity = |entity| {
        world
            .get::<Velocity>(entity)
            .map(|v| v.linear)
            .unwrap_or(Vec3::ZERO)
    };
    let joint_state = |joint_entity, parent, child| {
        let joint = world.get::<ImpulseJoint>(joint_entity).unwrap();
        match &joint.data {
            TypedJoint::RevoluteJoint(revolute) => {
                let motor = revolute.motor();
                let motor = motor.map(|m| (m.target_pos, m.max_force));
                let relative = rotation(parent).inverse() * rotation(child);
                let angle = relative.to_euler(EulerRot::XYZ).2;
                (angle, motor)
            }
            _ => (0.0, None),
        }
    };
    let (hip_angle, hip_motor) = joint_state(rig.hip_joint, rig.torso, rig.thigh);
    let (knee_angle, knee_motor) = joint_state(rig.knee_joint, rig.thigh, rig.shin);
    let elapsed = world.resource::<Time<Fixed>>().elapsed_secs_f64();
    println!(
        "t={:.3} fixed_elapsed={elapsed:.3} hip=(angle={hip_angle:.3},motor={hip_motor:?}) knee=(angle={knee_angle:.3},motor={knee_motor:?}) torso={:?} thigh={:?} shin={:?} foot={:?} foot_v={:?} ball={:?} ball_v={:?}",
        step as f64 / BASE_HZ,
        position(rig.torso),
        position(rig.thigh),
        position(rig.shin),
        position(rig.foot),
        velocity(rig.foot),
        position(rig.ball),
        velocity(rig.ball),
    );
}
