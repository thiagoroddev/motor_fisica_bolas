//! Processamento de entradas do usuário e avanço da simulação física.

use super::{camera::ViewState, flight::AerodynamicFlight, rig::KickRig, visual::FootwearStyle};
use bevy::{app::AppExit, prelude::*};

pub fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut rig: ResMut<KickRig>,
    mut view: ResMut<ViewState>,
    mut style: ResMut<FootwearStyle>,
    mut flight: Option<ResMut<AerodynamicFlight>>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    if keys.just_pressed(KeyCode::Backspace) {
        if keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight) {
            rig.reset_to_factory();
        } else {
            rig.reset();
        }
        if let Some(ref mut f) = flight {
            f.reset(rig.ball_position());
        }
    }
    if keys.just_pressed(KeyCode::F5)
        || (keys.pressed(KeyCode::ControlLeft) && keys.just_pressed(KeyCode::KeyS))
    {
        rig.save_to_current_slot();
    }
    if keys.just_pressed(KeyCode::F6) || keys.just_pressed(KeyCode::KeyB) {
        rig.cycle_slot();
        if let Some(ref mut f) = flight {
            f.reset(rig.ball_position());
        }
    }
    if keys.just_pressed(KeyCode::Space) {
        rig.toggle_playback();
    }
    if keys.just_pressed(KeyCode::Tab) {
        rig.toggle_mode();
    }
    if keys.just_pressed(KeyCode::KeyP) {
        *style = style.next();
    }
    if keys.just_pressed(KeyCode::KeyV) {
        rig.next_preset();
        if rig.preparing
            && let Some(ref mut f) = flight
        {
            f.reset(rig.ball_position());
        }
    }
    if keys.just_pressed(KeyCode::KeyN) && !rig.playing {
        rig.single_step();
    }
    if keys.just_pressed(KeyCode::KeyM) {
        view.muscles = !view.muscles;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        let next = view.camera + 1;
        view.preset(next);
    }

    for (i, key) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
    ]
    .iter()
    .enumerate()
    {
        if keys.just_pressed(*key) {
            view.selected = i;
        }
    }

    let dt = time.delta_secs_f64().min(0.1);
    let rate = rig.control_rate.to_radians()
        * dt
        * if keys.pressed(KeyCode::ShiftLeft) {
            0.2
        } else {
            1.
        };

    let arrow_dir =
        i32::from(keys.pressed(KeyCode::ArrowRight)) - i32::from(keys.pressed(KeyCode::ArrowLeft));
    rig.adjust_axis(view.selected, arrow_dir as f64 * rate);

    for (i, (negative, positive)) in [
        (KeyCode::KeyS, KeyCode::KeyW), // 0: Quadril flexão
        (KeyCode::KeyA, KeyCode::KeyD), // 1: Quadril abertura
        (KeyCode::KeyQ, KeyCode::KeyE), // 2: Quadril rotação
        (KeyCode::KeyF, KeyCode::KeyR), // 3: Joelho flexão
        (KeyCode::KeyG, KeyCode::KeyT), // 4: Tornozelo flexão
        (KeyCode::KeyH, KeyCode::KeyY), // 5: Subtalar inclinação
        (KeyCode::KeyJ, KeyCode::KeyU), // 6: Antepé flexão
    ]
    .iter()
    .enumerate()
    {
        let direction = i32::from(keys.pressed(*positive)) - i32::from(keys.pressed(*negative));
        rig.adjust_axis(i, direction as f64 * rate);
    }

    let pos_rate = 0.25 * dt;
    let forward_dir = i32::from(keys.pressed(KeyCode::KeyK)) - i32::from(keys.pressed(KeyCode::KeyI));
    rig.adjust_stance(0, forward_dir as f64 * pos_rate);
    let lateral_dir = i32::from(keys.pressed(KeyCode::KeyL)) - i32::from(keys.pressed(KeyCode::KeyO));
    rig.adjust_stance(1, lateral_dir as f64 * pos_rate);

    if keys.pressed(KeyCode::BracketLeft) {
        rig.time_scale = (rig.time_scale - dt * 0.15).max(0.02);
    }
    if keys.pressed(KeyCode::BracketRight) {
        rig.time_scale = (rig.time_scale + dt * 0.15).min(1.);
    }
    if keys.pressed(KeyCode::Minus) {
        let next = (rig.swing_speed - dt * 0.45).max(0.25);
        rig.set_swing_speed(next);
    }
    if keys.pressed(KeyCode::Equal) {
        let next = (rig.swing_speed + dt * 0.45).min(1.50);
        rig.set_swing_speed(next);
    }
}

pub fn simulate(time: Res<Time>, mut rig: ResMut<KickRig>) {
    rig.advance(time.delta_secs_f64());
}
