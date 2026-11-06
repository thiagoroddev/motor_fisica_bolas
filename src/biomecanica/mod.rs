//! Modo de Estúdio Biomecânico MyoSim / MuJoCo com 7 eixos de controle e esqueleto anatômico.

pub mod camera;
pub mod flight;
pub mod input;
pub mod rig;
pub mod ui;
pub mod visual;

use bevy::prelude::*;
use camera::{orbit_camera, ViewState};
use flight::{step_aerodynamic_flight, AerodynamicFlight};
use input::{keyboard, simulate};
use rig::KickRig;
use ui::{buttons, set_ui_font, setup_ui, sliders, update_ui};
use visual::{draw_annotations, setup_scene, sync_geometry, update_footwear_visibility, FootwearStyle};

pub fn run() {
    let rig = KickRig::load().expect("Não foi possível carregar assets/models/free_kick.xml");
    let view = ViewState::default();
    let style = FootwearStyle::default();
    let flight = AerodynamicFlight::new();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.035, 0.065, 0.08)))
        .insert_resource(rig)
        .insert_resource(view)
        .insert_resource(style)
        .insert_resource(flight)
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
        .add_systems(Startup, (setup_scene, setup_ui))
        .add_systems(
            Update,
            (
                keyboard,
                set_ui_font,
                buttons,
                sliders,
                simulate,
                step_aerodynamic_flight,
                sync_geometry,
                update_footwear_visibility,
                orbit_camera,
                draw_annotations,
                update_ui,
            )
                .chain(),
        )
        .run();
}
