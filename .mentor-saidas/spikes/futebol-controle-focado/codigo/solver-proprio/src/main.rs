#[allow(dead_code)]
#[path = "../../../../../../src/physics/interactor.rs"]
mod interactor;
#[allow(dead_code)]
#[path = "../../../../../../src/physics/math.rs"]
mod math;
#[allow(dead_code)]
#[path = "../../../../../../src/physics/profile.rs"]
mod profile;
#[allow(dead_code)]
#[path = "../../../../../../src/physics/solver.rs"]
mod solver;

use interactor::{AgentAgeGroup, InteractorTool};
use math::DVec3;
use profile::CANONICAL_FOOTBALL;
use solver::{
    ArticulatedStriker, BallCondition, BallGpuDeformation, BallKinematics,
    apply_articulated_strike,
};

fn main() {
    let profile = &CANONICAL_FOOTBALL;
    let ball_position = DVec3::new(0.62, profile.radius + 0.02, 0.0);
    let forward = DVec3::X;
    let (base_mass, cor, friction, tangential_restitution, stiffness) =
        InteractorTool::FootInstep.base_properties();

    for (label, striker_velocity) in [
        ("no-input", DVec3::ZERO),
        ("measured-speed-reference", DVec3::new(1.3, 0.0, 0.0)),
    ] {
        let mut ball = BallKinematics::new(ball_position, DVec3::ZERO, DVec3::ZERO);
        let mut condition = BallCondition::from_profile(profile, 1);
        let mut deformation = BallGpuDeformation::default();
        let striker = ArticulatedStriker {
            contact_point_world: ball_position - forward * profile.radius,
            striker_normal_world: forward,
            striker_velocity,
            effective_mass_kg: base_mass * AgentAgeGroup::Adult.effective_mass_scale(),
            joint_stiffness: stiffness,
            anatomical_cor_factor: cor,
            surface_friction: friction,
            tangential_restitution,
        };

        let (normal_impulse, tangential_impulse, max_deformation) = apply_articulated_strike(
            profile,
            &mut ball,
            &mut condition,
            &mut deformation,
            &striker,
        );

        println!(
            "case={label} striker_velocity={striker_velocity:?} ball_velocity={:?} normal_impulse={normal_impulse:?} tangential_impulse={tangential_impulse:?} max_deformation={max_deformation:.6}",
            ball.vel,
        );
    }
}
