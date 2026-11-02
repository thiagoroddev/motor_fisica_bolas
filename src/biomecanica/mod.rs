//! Modo de Estúdio Biomecânico MyoSim / MuJoCo com 7 eixos de controle e esqueleto anatômico.

pub mod camera;
pub mod input;
pub mod rig;
pub mod visual;

use bevy::prelude::*;
use camera::{orbit_camera, ViewState};
use input::{keyboard, simulate};
use rig::KickRig;
use visual::{draw_annotations, setup_scene, sync_geometry};

pub fn run() {
    let rig = KickRig::load().expect("Não foi possível carregar assets/models/free_kick.xml");
    let view = ViewState::default();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.035, 0.065, 0.08)))
        .insert_resource(rig)
        .insert_resource(view)
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Biomecânica · Laboratório de Chutes (MyoSim + MuJoCo)".into(),
                        resolution: (1440, 900).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            (
                keyboard,
                simulate,
                sync_geometry,
                orbit_camera,
                draw_annotations,
            )
                .chain(),
        )
        .run();
}
