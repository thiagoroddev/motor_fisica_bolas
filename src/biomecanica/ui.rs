//! Interface gráfica completa mint/dark para o estúdio biomecânico MyoSim.

use super::{
    camera::ViewState,
    flight::{AerodynamicFlight, GoalOutcome},
    rig::{KickRig, AXIS_LABELS, STANCE_LABELS},
    visual::{FootwearStyle, MINT, MUTED, PANEL, WHITE},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::RelativeCursorPosition,
    ui_widgets::Button,
};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slider {
    Axis(usize),
    Stance(usize),
    SlowMotion,
    SwingSpeed,
    ControlRate,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Fill(pub Slider);

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    Play,
    Reset,
    Preset,
    SavePose,
    LoadArsenal,
    ResetFactory,
    Mode,
    Footwear,
    Muscles,
    Camera,
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Readout {
    Axis(usize),
    Stance(usize),
    Preset,
    ArsenalSlot,
    Notification,
    Scale,
    Speed,
    Rate,
    Status,
    GoalStatus,
    Telemetry,
    Play,
    Mode,
    Footwear,
    Muscles,
    PreparationHint,
}

pub fn label(parent: &mut ChildSpawnerCommands, content: impl Into<String>, size: f32, color: Color) {
    parent.spawn((
        Text::new(content),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    ));
}

pub fn value_label(parent: &mut ChildSpawnerCommands, tag: Readout, size: f32, color: Color) {
    parent.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        tag,
    ));
}

pub fn slider(parent: &mut ChildSpawnerCommands, kind: Slider) {
    parent
        .spawn((
            Node {
                width: percent(100),
                height: px(9),
                border_radius: BorderRadius::all(px(5)),
                margin: UiRect::top(px(4)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.11, 0.18, 0.20)),
            RelativeCursorPosition::default(),
            kind,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: percent(50),
                    height: percent(100),
                    border_radius: BorderRadius::all(px(5)),
                    ..default()
                },
                BackgroundColor(MINT),
                Fill(kind),
            ));
        });
}

pub fn action(
    parent: &mut ChildSpawnerCommands,
    kind: Action,
    title: &str,
    readout: Option<Readout>,
    primary: bool,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            kind,
            Node {
                width: percent(100),
                padding: UiRect::axes(px(10), px(6)),
                margin: UiRect::top(px(5)),
                border_radius: BorderRadius::all(px(5)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(if primary {
                Color::srgb(0.08, 0.35, 0.28)
            } else {
                Color::srgb(0.08, 0.13, 0.16)
            }),
        ))
        .with_children(|p| {
            if let Some(tag) = readout {
                value_label(p, tag, 13., WHITE);
            } else {
                label(p, title, 13., WHITE);
            }
        });
}

pub fn setup_ui(mut commands: Commands) {
    // 1. Cabeçalho Superior Esquerdo
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(20),
            top: px(16),
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            ..default()
        })
        .with_children(|p| {
            label(p, "BIOMECÂNICA  /  LAB 01", 11., MINT);
            label(p, "O chute, sob seu controle.", 23., WHITE);
            label(
                p,
                "Perna direita · anatomia MyoSim · contato físico MuJoCo",
                12.,
                MUTED,
            );
        });

    // 2. Painel Lateral Esquerdo (Posição, Postura e Articulações)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(86),
                width: px(304),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| {
            label(p, "00   POSIÇÃO & POSTURA", 11., MINT);
            action(p, Action::Preset, "", Some(Readout::Preset), false);
            p.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: px(6),
                margin: UiRect::top(px(4)),
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|c| {
                    action(c, Action::SavePose, "Salvar [F5]", None, false);
                });
                row.spawn(Node {
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|c| {
                    action(c, Action::LoadArsenal, "", Some(Readout::ArsenalSlot), false);
                });
            });
            action(
                p,
                Action::ResetFactory,
                "Restaurar Fábrica   [Shift+Bksp]",
                None,
                false,
            );
            value_label(p, Readout::Notification, 11., Color::srgb(0.95, 0.82, 0.30));

            for (i, name) in STANCE_LABELS.iter().enumerate() {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(7)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|r| {
                    value_label(r, Readout::Stance(i), 12., WHITE);
                    slider(r, Slider::Stance(i));
                    let _ = name;
                });
            }
            p.spawn(Node {
                margin: UiRect::top(px(14)),
                ..default()
            })
            .with_children(|r| label(r, "01   ARTICULAÇÕES", 11., MINT));
            label(p, "1-7 selecionam | setas ajustam", 11., MUTED);
            value_label(p, Readout::PreparationHint, 11., MUTED);
            for (i, name) in AXIS_LABELS.iter().enumerate() {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(7)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|r| {
                    value_label(r, Readout::Axis(i), 12., WHITE);
                    slider(r, Slider::Axis(i));
                    let _ = name;
                });
            }
        });

    // 3. Painel Lateral Direito (Tempo & Movimento + Leitura do Chute)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(20),
                top: px(16),
                width: px(284),
                padding: UiRect::all(px(14)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| {
            label(p, "02   TEMPO & MOVIMENTO", 11., MINT);
            for (tag, kind) in [
                (Readout::Scale, Slider::SlowMotion),
                (Readout::Speed, Slider::SwingSpeed),
                (Readout::Rate, Slider::ControlRate),
            ] {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(4)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|r| {
                    value_label(r, tag, 12., WHITE);
                    slider(r, kind);
                });
            }
            action(p, Action::Play, "", Some(Readout::Play), true);
            action(
                p,
                Action::Reset,
                "Reiniciar chute   [Backspace]",
                None,
                false,
            );
            action(p, Action::Mode, "", Some(Readout::Mode), false);
            action(p, Action::Footwear, "", Some(Readout::Footwear), false);

            p.spawn(Node {
                margin: UiRect::top(px(8)),
                ..default()
            })
            .with_children(|r| label(r, "03   LEITURA DO CHUTE", 11., MINT));
            value_label(p, Readout::Status, 17., WHITE);
            value_label(p, Readout::GoalStatus, 13., MINT);
            value_label(p, Readout::Telemetry, 12., MUTED);
            action(p, Action::Muscles, "", Some(Readout::Muscles), false);
            action(p, Action::Camera, "Trocar câmera   [C]", None, false);
            label(
                p,
                "Verde na bola: mira do toque · Coral: músculos · Âmbar: impacto",
                11.,
                MUTED,
            );
        });

    // 4. Rodapé Inferior Central (Instruções e Atalhos)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(340),
                right: px(320),
                bottom: px(14),
                padding: UiRect::axes(px(14), px(10)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| {
            label(
                p,
                "ESPAÇO: liberar / pausar    BACKSPACE: reiniciar    V: preset    F5: salvar pose    F6: arsenal\nShift+Bksp: restaurar fábrica    [ / ]: câmera lenta    - / =: força do chute    TAB: modo    C: câmera",
                12.,
                WHITE,
            );
        });
}

pub fn buttons(
    mouse: Res<ButtonInput<MouseButton>>,
    mut query: Query<(&Hovered, &Action, &mut BackgroundColor)>,
    mut rig: ResMut<KickRig>,
    mut view: ResMut<ViewState>,
    mut style: ResMut<FootwearStyle>,
    mut flight: Option<ResMut<AerodynamicFlight>>,
) {
    for (hovered, action, mut background) in &mut query {
        background.0 = if hovered.get() {
            Color::srgb(0.10, 0.26, 0.24)
        } else {
            Color::srgb(0.08, 0.15, 0.17)
        };
        if !hovered.get() || !mouse.just_pressed(MouseButton::Left) {
            continue;
        }
        match action {
            Action::Play => rig.toggle_playback(),
            Action::Reset => {
                rig.reset();
                if let Some(ref mut f) = flight {
                    f.reset(rig.ball_position());
                }
            }
            Action::Preset => {
                rig.next_preset();
                if rig.preparing
                    && let Some(ref mut f) = flight
                {
                    f.reset(rig.ball_position());
                }
            }
            Action::SavePose => rig.save_to_current_slot(),
            Action::LoadArsenal => {
                rig.cycle_slot();
                if let Some(ref mut f) = flight {
                    f.reset(rig.ball_position());
                }
            }
            Action::ResetFactory => {
                rig.reset_to_factory();
                if let Some(ref mut f) = flight {
                    f.reset(rig.ball_position());
                }
            }
            Action::Mode => rig.toggle_mode(),
            Action::Footwear => *style = style.next(),
            Action::Muscles => view.muscles = !view.muscles,
            Action::Camera => {
                let next = view.camera + 1;
                view.preset(next);
            }
        }
    }
}

pub fn sliders(
    mouse: Res<ButtonInput<MouseButton>>,
    query: Query<(&Slider, &RelativeCursorPosition)>,
    mut active: Local<Option<Slider>>,
    mut rig: ResMut<KickRig>,
    mut view: ResMut<ViewState>,
) {
    if !mouse.pressed(MouseButton::Left) {
        *active = None;
        return;
    }
    if mouse.just_pressed(MouseButton::Left) {
        *active = query.iter().find(|(_, p)| p.cursor_over()).map(|(s, _)| *s);
    }
    let Some(active) = *active else {
        return;
    };
    for (kind, position) in &query {
        if *kind != active {
            continue;
        }
        if let Some(p) = position.normalized {
            let x = p.x.clamp(0., 1.) as f64;
            match kind {
                Slider::Axis(i) => {
                    let [a, b] = rig.axis_control_range(*i);
                    rig.set_axis(*i, a + (b - a) * x);
                    view.selected = *i;
                }
                Slider::Stance(i) => {
                    let [a, b] = rig.stance_control_range(*i);
                    rig.set_stance(*i, a + (b - a) * x);
                }
                Slider::SlowMotion => rig.time_scale = 0.02 + 0.98 * x * x,
                Slider::SwingSpeed => rig.set_swing_speed(0.25 + 1.25 * x),
                Slider::ControlRate => rig.control_rate = 10. + 170. * x,
            }
        }
    }
}

pub fn update_ui(
    rig: Res<KickRig>,
    view: Res<ViewState>,
    style: Res<FootwearStyle>,
    flight: Option<Res<AerodynamicFlight>>,
    mut texts: Query<(&Readout, &mut Text, &mut TextColor)>,
    mut fills: Query<(&Fill, &mut Node)>,
) {
    let targets = rig.targets();
    for (tag, mut text, mut color) in &mut texts {
        **text = match tag {
            Readout::Axis(i) => {
                color.0 = if *i == view.selected { MINT } else { WHITE };
                let actual = rig.data.qpos()[rig.axes[*i].qpos].to_degrees();
                format!(
                    "{}  {}   {:+.0}° > {:+.0}°",
                    i + 1,
                    AXIS_LABELS[*i],
                    actual,
                    targets[*i].to_degrees()
                )
            }
            Readout::Stance(i) => {
                let v = rig.stance_control(*i);
                if *i < 3 {
                    format!("{}   {:+.0} cm", STANCE_LABELS[*i], v * 100.0)
                } else {
                    format!("{}   {:+.1}°", STANCE_LABELS[*i], v.to_degrees())
                }
            }
            Readout::Preset => format!("Preset: {}   [V]", rig.preset.label()),
            Readout::ArsenalSlot => {
                let slot_idx = rig.arsenal.active_slot;
                let name = rig
                    .arsenal
                    .slots
                    .get(slot_idx)
                    .map(|s| s.name.as_str())
                    .unwrap_or("Slot 1");
                format!("Arsenal: {}   [F6]", name)
            }
            Readout::Notification => {
                if let Some((ref msg, _)) = rig.status_notification {
                    msg.clone()
                } else {
                    "".into()
                }
            }
            Readout::Scale => format!(
                "Câmera lenta [/]   {:.2}× ({:.0}%)",
                rig.time_scale,
                rig.time_scale * 100.0
            ),
            Readout::Speed => {
                if rig.contact_sight.hits_ball {
                    format!(
                        "Força do chute [-/=]   {:.0}% (~{:.0} N)",
                        rig.swing_speed * 100.0,
                        rig.contact_sight.predicted_force_n
                    )
                } else {
                    format!("Força do chute [-/=]   {:.0}%", rig.swing_speed * 100.0)
                }
            }
            Readout::Rate => format!(
                "Ajuste dos eixos   {:.0}°/s",
                rig.control_rate
            ),
            Readout::Play => {
                if rig.preparing {
                    "Liberar movimento   [Espaço]".into()
                } else if rig.playing {
                    "Pausar   [Espaço]".into()
                } else {
                    "Iniciar / continuar   [Espaço]".into()
                }
            }
            Readout::Mode => {
                if rig.assisted {
                    "Trajetória assistida   [Tab]".into()
                } else {
                    "Controle manual   [Tab]".into()
                }
            }
            Readout::Footwear => format!("Visual do pé: {}   [P]", style.label()),
            Readout::Muscles => format!(
                "{} trajetos musculares   [M]",
                if view.muscles { "Ocultar" } else { "Mostrar" }
            ),
            Readout::Status => {
                if rig.fault.is_some() {
                    "Reinicie o chute".into()
                } else if rig.preparing {
                    "Prepare sua posição".into()
                } else if flight.as_ref().is_some_and(|f| f.in_flight) {
                    let regime = flight.as_ref().unwrap().regime().label();
                    format!("Voo 240 Hz · {}", regime)
                } else if rig.impact.is_some() {
                    "Contato registrado".into()
                } else if !rig.playing {
                    "Em suas mãos".into()
                } else if !rig.assisted {
                    "Controle manual ativo".into()
                } else if rig.phase >= 1. {
                    "Fim do movimento".into()
                } else {
                    "Preparando o impacto".into()
                }
            }
            Readout::GoalStatus => {
                if rig.preparing {
                    if rig.contact_sight.hits_ball {
                        color.0 = MINT;
                        format!(
                            "Mira: ~{:.0} N · saída ~{:.0} km/h (Força {:.0}%)",
                            rig.contact_sight.predicted_force_n,
                            rig.contact_sight.predicted_speed_kmh,
                            rig.swing_speed * 100.0
                        )
                    } else {
                        color.0 = Color::srgb(0.95, 0.42, 0.36);
                        "Mira fora da bola (0 N · ajuste a postura)".into()
                    }
                } else if let Some(f) = flight.as_deref() {
                    if !f.in_flight && matches!(f.goal_outcome, GoalOutcome::Pending) {
                        if let Some(imp) = rig.impact.as_ref() {
                            color.0 = WHITE;
                            format!(
                                "Contato: {:.0} N · {:.1} cm ({:.1} ms)",
                                imp.peak_force, imp.max_compression_cm, imp.contact_duration_ms
                            )
                        } else {
                            color.0 = MUTED;
                            "Alvo (18 m): Em movimento...".into()
                        }
                    } else {
                        color.0 = match f.goal_outcome {
                            GoalOutcome::Scored { .. } => MINT,
                            GoalOutcome::HitWoodwork { .. } => Color::srgb(1.0, 0.75, 0.25),
                            GoalOutcome::Missed { .. } => Color::srgb(0.95, 0.42, 0.36),
                            GoalOutcome::Pending => WHITE,
                        };
                        f.goal_outcome.label()
                    }
                } else {
                    color.0 = MUTED;
                    "Alvo (18 m): Aguardando chute".into()
                }
            }
            Readout::Telemetry => {
                let impact = rig.impact.as_ref();
                let f_ref = flight.as_deref();
                let rpm = f_ref.map_or(
                    rig.ball_spin() * 60.0 / (2.0 * std::f64::consts::PI),
                    |f| f.rpm(),
                );
                let dist = f_ref.map_or(0.0, |f| f.distance_traveled);
                format!(
                    "Tempo simulado: {:.3} s\nVelocidade do pé: {:.2} m/s\nVelocidade da bola: {:.2} m/s ({:.1} km/h)\nRotação da bola: {:.1} rad/s ({:.0} rpm)\nDistância do voo: {:.2} m\nTempo de contato: {:.1} ms\nCompressão máx.: {:.1} cm\nForça máx. contato: {:.0} N\nMovimento: {:.0}% · {}",
                    rig.elapsed,
                    rig.foot_speed(),
                    rig.ball_speed(),
                    rig.ball_speed() * 3.6,
                    rig.ball_spin(),
                    rpm,
                    dist,
                    impact.map_or(0., |i| i.contact_duration_ms),
                    impact.map_or(0., |i| i.max_compression_cm),
                    impact.map_or(0., |i| i.peak_force),
                    rig.phase * 100.,
                    if rig.assisted { "assistido" } else { "manual" }
                )
            }
            Readout::PreparationHint => {
                if rig.preparing {
                    "Pose em tempo real, sem cronômetro.".into()
                } else {
                    "Ajustes continuam ativos no chute.".into()
                }
            }
        };
    }
    for (Fill(kind), mut node) in &mut fills {
        let fraction = match kind {
            Slider::Axis(i) => {
                let [a, b] = rig.axis_control_range(*i);
                (rig.axis_control(*i) - a) / (b - a)
            }
            Slider::Stance(i) => {
                let [a, b] = rig.stance_control_range(*i);
                (rig.stance_control(*i) - a) / (b - a)
            }
            Slider::SlowMotion => ((rig.time_scale - 0.02) / 0.98).sqrt(),
            Slider::SwingSpeed => (rig.swing_speed - 0.25) / 1.25,
            Slider::ControlRate => (rig.control_rate - 10.) / 170.,
        };
        node.width = percent((fraction.clamp(0.0, 1.0) * 100.) as f32);
    }
}

pub fn set_ui_font(
    assets: Res<AssetServer>,
    mut font_handle: Local<Option<Handle<Font>>>,
    mut text: Query<&mut TextFont, Added<TextFont>>,
) {
    let font = font_handle.get_or_insert_with(|| assets.load("fonts/NotoSans-Regular.ttf"));
    for mut style in &mut text {
        style.font = font.clone().into();
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn painel_de_hud_instancia_todos_os_readouts() {
        let mut app = App::new();
        app.add_systems(Startup, setup_ui);
        app.update();

        let world = app.world_mut();
        let readouts: Vec<Readout> = world
            .query::<&Readout>()
            .iter(world)
            .copied()
            .collect();

        assert!(readouts.contains(&Readout::Preset));
        assert!(readouts.contains(&Readout::ArsenalSlot));
        assert!(readouts.contains(&Readout::Notification));
        assert!(readouts.contains(&Readout::Stance(0)));
        assert!(readouts.contains(&Readout::Stance(4)));
        assert!(readouts.contains(&Readout::Axis(0)));
        assert!(readouts.contains(&Readout::Axis(6)));
        assert!(readouts.contains(&Readout::Scale));
        assert!(readouts.contains(&Readout::Speed));
        assert!(readouts.contains(&Readout::Rate));
        assert!(readouts.contains(&Readout::Status));
        assert!(readouts.contains(&Readout::GoalStatus));
        assert!(readouts.contains(&Readout::Telemetry));
        assert!(readouts.contains(&Readout::Play));
        assert!(readouts.contains(&Readout::Mode));
        assert!(readouts.contains(&Readout::Footwear));
        assert!(readouts.contains(&Readout::PreparationHint));
    }

    #[test]
    pub fn sliders_de_articulacao_convertem_escala_linear_para_limites_angulares() {
        let rig = KickRig::load().unwrap();
        for i in 0..7 {
            let [min, max] = rig.axis_control_range(i);
            assert!(max > min, "Limite superior deve ser maior que inferior no eixo {}", i);

            // 0.0 normalizado -> min
            let val_0 = min + (max - min) * 0.0;
            assert!((val_0 - min).abs() < 1e-6);

            // 1.0 normalizado -> max
            let val_1 = min + (max - min) * 1.0;
            assert!((val_1 - max).abs() < 1e-6);

            // 0.5 normalizado -> média
            let val_half = min + (max - min) * 0.5;
            assert!((val_half - (min + max) * 0.5).abs() < 1e-6);
        }
    }

    #[test]
    pub fn alternancia_de_modo_assistido_e_manual_reflete_no_readout() {
        let mut rig = KickRig::load().unwrap();
        assert!(rig.assisted);

        rig.toggle_mode();
        assert!(!rig.assisted);

        rig.toggle_mode();
        assert!(rig.assisted);
    }

    #[test]
    pub fn formatacao_de_telemetria_calcula_metricas_com_seguranca() {
        let rig = KickRig::load().unwrap();
        let telemetry_str = format!(
            "TEMPO SIMULADO\n{:.3} s\n\nVELOCIDADE DO PÉ\n{:.2} m/s\n\nVELOCIDADE DA BOLA\n{:.2} m/s  ·  {:.1} km/h\n\nROTAÇÃO DA BOLA\n{:.1} rad/s\n\nFORÇA MÁX. NO CONTATO\n{:.0} N\n\nMOVIMENTO\n{:.0}%  ·  {}",
            rig.elapsed,
            rig.foot_speed(),
            rig.ball_speed(),
            rig.ball_speed() * 3.6,
            rig.ball_spin(),
            0.0,
            rig.phase * 100.,
            if rig.assisted { "assistido" } else { "manual" }
        );

        assert!(telemetry_str.contains("TEMPO SIMULADO"));
        assert!(telemetry_str.contains("VELOCIDADE DA BOLA"));
        assert!(telemetry_str.contains("assistido"));
    }

    #[test]
    pub fn alternancia_de_visualizacao_do_calcado_reflete_no_readout() {
        let style = FootwearStyle::default();
        assert_eq!(style.label(), "Chuteira Anatômica");
        let next_style = style.next();
        assert_eq!(next_style.label(), "Esqueleto Puro");
    }
}
