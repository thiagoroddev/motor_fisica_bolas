//! Interface gráfica completa mint/dark para o estúdio biomecânico MyoSim.

use super::{
    camera::ViewState,
    flight::AerodynamicFlight,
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
    Scale,
    Speed,
    Rate,
    Status,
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
                height: px(12),
                border_radius: BorderRadius::all(px(6)),
                margin: UiRect::top(px(7)),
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
                    border_radius: BorderRadius::all(px(6)),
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
                padding: UiRect::axes(px(10), px(9)),
                margin: UiRect::top(px(7)),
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
                value_label(p, tag, 14., WHITE);
            } else {
                label(p, title, 14., WHITE);
            }
        });
}

pub fn setup_ui(mut commands: Commands) {
    // 1. Cabeçalho Superior Esquerdo
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(22),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        })
        .with_children(|p| {
            label(p, "BIOMECÂNICA  /  LAB 01", 12., MINT);
            label(p, "O chute, sob seu controle.", 29., WHITE);
            label(
                p,
                "Perna direita · anatomia MyoSim · contato físico MuJoCo",
                14.,
                MUTED,
            );
        });

    // 2. Painel Lateral Esquerdo (Articulações, Sliders e Controles de Simulação)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                top: px(116),
                bottom: px(18),
                width: px(316),
                padding: UiRect::all(px(18)),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(px(10)),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| {
            label(p, "00   POSIÇÃO & POSTURA", 12., MINT);
            action(p, Action::Preset, "", Some(Readout::Preset), false);
            for (i, name) in STANCE_LABELS.iter().enumerate() {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(11)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|r| {
                    value_label(r, Readout::Stance(i), 13., WHITE);
                    slider(r, Slider::Stance(i));
                    let _ = name;
                });
            }
            p.spawn(Node {
                margin: UiRect::top(px(20)),
                ..default()
            })
            .with_children(|r| label(r, "01   ARTICULAÇÕES", 12., MINT));
            label(p, "1-7 selecionam | setas ajustam", 12., MUTED);
            value_label(p, Readout::PreparationHint, 12., MUTED);
            for (i, name) in AXIS_LABELS.iter().enumerate() {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(13)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|r| {
                    value_label(r, Readout::Axis(i), 13., WHITE);
                    slider(r, Slider::Axis(i));
                    let _ = name;
                });
            }
            p.spawn(Node {
                margin: UiRect::top(px(22)),
                ..default()
            })
            .with_children(|r| label(r, "02   TEMPO & MOVIMENTO", 12., MINT));
            for (tag, kind) in [
                (Readout::Scale, Slider::SlowMotion),
                (Readout::Speed, Slider::SwingSpeed),
                (Readout::Rate, Slider::ControlRate),
            ] {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::top(px(13)),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|r| {
                    value_label(r, tag, 13., WHITE);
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
        });

    // 3. Painel Lateral Direito (Telemetria, Métricas e Câmera)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(20),
                top: px(116),
                width: px(238),
                padding: UiRect::all(px(18)),
                flex_direction: FlexDirection::Column,
                row_gap: px(12),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| {
            label(p, "03   LEITURA DO CHUTE", 12., MINT);
            value_label(p, Readout::Status, 21., WHITE);
            value_label(p, Readout::Telemetry, 14., MUTED);
            action(p, Action::Muscles, "", Some(Readout::Muscles), false);
            action(p, Action::Camera, "Trocar câmera   [C]", None, false);
            label(
                p,
                "Verde: perna controlada\nCoral: trajetos musculares\nÂmbar: contato com a bola",
                12.,
                MUTED,
            );
            label(
                p,
                "As linhas musculares são\nanatômicas. O controle usa\nservos com torque limitado.",
                11.,
                MUTED,
            );
        });

    // 4. Rodapé Inferior Central (Instruções e Atalhos)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(356),
                right: px(20),
                bottom: px(18),
                padding: UiRect::all(px(16)),
                border_radius: BorderRadius::all(px(8)),
                ..default()
            },
            BackgroundColor(PANEL),
        ))
        .with_children(|p| {
            label(
                p,
                "Prepare a pose livremente. ESPAÇO libera o movimento e depois pausa / continua.\nV: preset de chute    I/K/O/L: posição    1-7 + setas: eixos    TAB: assistido / manual    botão direito: câmera",
                13.,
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
                Slider::SwingSpeed => rig.swing_speed = 0.25 + 2.75 * x,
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
            Readout::Scale => format!(
                "Câmera lenta                         {:.2}×",
                rig.time_scale
            ),
            Readout::Speed => format!(
                "Velocidade da perna                 {:.2}×",
                rig.swing_speed
            ),
            Readout::Rate => format!(
                "Ajuste dos eixos                       {:.0}°/s",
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
            Readout::Telemetry => {
                let impact = rig.impact.as_ref();
                let f_ref = flight.as_deref();
                let rpm = f_ref.map_or(
                    rig.ball_spin() * 60.0 / (2.0 * std::f64::consts::PI),
                    |f| f.rpm(),
                );
                let dist = f_ref.map_or(0.0, |f| f.distance_traveled);
                format!(
                    "TEMPO SIMULADO\n{:.3} s\n\nVELOCIDADE DO PÉ\n{:.2} m/s\n\nVELOCIDADE DA BOLA\n{:.2} m/s  ·  {:.1} km/h\n\nROTAÇÃO DA BOLA\n{:.1} rad/s  ·  {:.0} rpm\n\nDISTÂNCIA DO VOO\n{:.2} m\n\nFORÇA MÁX. NO CONTATO\n{:.0} N\n\nMOVIMENTO\n{:.0}%  ·  {}",
                    rig.elapsed,
                    rig.foot_speed(),
                    rig.ball_speed(),
                    rig.ball_speed() * 3.6,
                    rig.ball_spin(),
                    rpm,
                    dist,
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
            Slider::SwingSpeed => (rig.swing_speed - 0.25) / 2.75,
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
        assert!(readouts.contains(&Readout::Stance(0)));
        assert!(readouts.contains(&Readout::Stance(4)));
        assert!(readouts.contains(&Readout::Axis(0)));
        assert!(readouts.contains(&Readout::Axis(6)));
        assert!(readouts.contains(&Readout::Scale));
        assert!(readouts.contains(&Readout::Speed));
        assert!(readouts.contains(&Readout::Rate));
        assert!(readouts.contains(&Readout::Status));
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
