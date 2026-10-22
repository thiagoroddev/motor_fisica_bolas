use bevy::prelude::*;
use bevy_rapier3d::prelude::*;

fn main() {
    let mut app = App::new();
    app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default());
}
