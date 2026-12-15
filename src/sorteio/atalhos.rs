//! Catálogo único de atalhos do modo sorteio e o painel "Atalhos [K]" gerado dele (`TASK-RF-047`).
//! As teclas continuam tratadas em `teclas()` (`mod.rs`); um teste garante que toda tecla tratada
//! aparece aqui, e uma vez só.

use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::graficos_ui::{
    BOTAO_HOVER, BOTAO_MINI, PAINEL_BG, PAINEL_BORDA, SECAO_COR, TEXTO_PRINCIPAL, TEXTO_SUAVE,
};

const LARGURA_PAINEL: f32 = 640.0;

/// Um atalho como o usuário lê (`teclas`, `acao`) e as teclas físicas que o acionam.
pub(super) struct Atalho {
    pub teclas: &'static str,
    pub acao: &'static str,
    /// Teclas físicas e Shift: só os testes leem, para manter o catálogo igual ao código.
    #[cfg_attr(not(test), allow(dead_code))]
    pub codigos: &'static [KeyCode],
    #[cfg_attr(not(test), allow(dead_code))]
    pub com_shift: bool,
}

pub(super) struct CategoriaAtalhos {
    pub nome: &'static str,
    pub atalhos: &'static [Atalho],
}

const fn atalho(teclas: &'static str, acao: &'static str, codigos: &'static [KeyCode]) -> Atalho {
    Atalho { teclas, acao, codigos, com_shift: false }
}

pub(super) const CATALOGO_ATALHOS: &[CategoriaAtalhos] = &[
    CategoriaAtalhos {
        nome: "SORTEIO",
        atalhos: &[
            atalho("Espaço", "Iniciar todos os globos", &[KeyCode::Space]),
            atalho(
                "1..7",
                "Iniciar só o globo 1 a 7",
                &[KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7],
            ),
            atalho("R", "Reiniciar", &[KeyCode::KeyR]),
            atalho("P", "Pausar / continuar", &[KeyCode::KeyP]),
            atalho("C", "Câmera lenta (0,25×)", &[KeyCode::KeyC]),
        ],
    },
    CategoriaAtalhos {
        nome: "GLOBOS",
        atalhos: &[
            atalho("Q", "Mais um globo (até 7)", &[KeyCode::KeyQ]),
            atalho("E", "Menos um globo", &[KeyCode::KeyE]),
        ],
    },
    CategoriaAtalhos {
        nome: "CÂMERA",
        atalhos: &[
            atalho("F1 a F7", "Câmeras do globo 1 a 7", &[KeyCode::F1, KeyCode::F2, KeyCode::F3, KeyCode::F4, KeyCode::F5, KeyCode::F6, KeyCode::F7]),
            atalho("0", "Visão geral (todos os globos)", &[KeyCode::Digit0]),
            atalho("X / Shift+X", "Próxima / anterior câmera do grupo", &[KeyCode::KeyX]),
            atalho("V", "Prévia da CAM 2", &[KeyCode::KeyV]),
            atalho("A / D", "Orbitar (ou botão direito)", &[KeyCode::KeyA, KeyCode::KeyD]),
            atalho(
                "Setas",
                "Mover (ou botão do meio)",
                &[KeyCode::ArrowUp, KeyCode::ArrowDown, KeyCode::ArrowLeft, KeyCode::ArrowRight],
            ),
            atalho("Roda", "Zoom", &[]),
        ],
    },
    CategoriaAtalhos {
        nome: "PAINÉIS",
        atalhos: &[
            atalho("K", "Atalhos (este painel)", &[KeyCode::KeyK]),
            atalho("G", "Gráficos", &[KeyCode::KeyG]),
            atalho("I", "Info técnica", &[KeyCode::KeyI]),
            atalho("F / F9", "Desempenho (FPS)", &[KeyCode::KeyF, KeyCode::F9]),
            atalho("B", "Placar", &[KeyCode::KeyB]),
            atalho("N", "Cartão do benchmark (--benchmark-engines)", &[KeyCode::KeyN]),
            atalho("T", "Tema claro / escuro", &[KeyCode::KeyT]),
            atalho("H / F10", "Ocultar toda a interface", &[KeyCode::KeyH, KeyCode::F10]),
            atalho("Esc", "Fechar painel aberto", &[KeyCode::Escape]),
        ],
    },
    CategoriaAtalhos {
        nome: "LOCAL",
        atalhos: &[
            atalho("L", "Escolher o local", &[KeyCode::KeyL]),
            Atalho { teclas: "Shift+L", acao: "Cidade brasileira aleatória", codigos: &[KeyCode::KeyL], com_shift: true },
        ],
    },
    CategoriaAtalhos {
        nome: "ÁUDIO",
        atalhos: &[
            atalho("M", "Música liga / desliga", &[KeyCode::KeyM]),
            atalho(
                "- / +",
                "Volume",
                &[KeyCode::Minus, KeyCode::Equal, KeyCode::NumpadSubtract, KeyCode::NumpadAdd],
            ),
        ],
    },
    CategoriaAtalhos {
        nome: "DEPURAÇÃO",
        atalhos: &[atalho("F8", "Colisores", &[KeyCode::F8])],
    },
];

#[derive(Resource, Default)]
pub(super) struct PainelAtalhos {
    pub visivel: bool,
}

#[derive(Component)]
pub(super) struct RaizPainelAtalhos;

#[derive(Component)]
pub(super) struct BotaoFecharAtalhos;

fn fonte_de(fonte: &Handle<Font>, tamanho: f32) -> TextFont {
    TextFont {
        font: fonte.clone().into(),
        font_size: tamanho.into(),
        ..default()
    }
}

pub(super) fn spawn_painel_atalhos(commands: &mut Commands, fonte: &Handle<Font>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(64.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-LARGURA_PAINEL / 2.0)),
                width: Val::Px(LARGURA_PAINEL),
                flex_direction: FlexDirection::Column,
                border_radius: BorderRadius::all(Val::Px(12.0)),
                border: UiRect::all(Val::Px(1.0)),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(PAINEL_BG),
            BorderColor::all(PAINEL_BORDA),
            Visibility::Hidden,
            RaizPainelAtalhos,
        ))
        .with_children(|painel| {
            painel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(32.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(0.0)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.09, 0.12, 0.18, 0.96)),
                ))
                .with_children(|cab| {
                    cab.spawn((Text::new("ATALHOS [K]"), fonte_de(fonte, 11.5), TextColor(TEXTO_PRINCIPAL)));
                    cab.spawn((
                        Hovered::default(),
                        Node {
                            height: Val::Px(22.0),
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(0.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(BOTAO_MINI),
                        BotaoFecharAtalhos,
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new("Fechar [Esc]"), fonte_de(fonte, 11.0), TextColor(TEXTO_PRINCIPAL)));
                    });
                });

            painel
                .spawn(Node {
                    padding: UiRect::all(Val::Px(12.0)),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(14.0),
                    row_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|grade| {
                    for categoria in CATALOGO_ATALHOS {
                        grade
                            .spawn(Node {
                                width: Val::Px(192.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(3.0),
                                ..default()
                            })
                            .with_children(|cartao| {
                                cartao.spawn((Text::new(categoria.nome), fonte_de(fonte, 11.0), TextColor(SECAO_COR)));
                                for atalho in categoria.atalhos {
                                    cartao
                                        .spawn(Node {
                                            column_gap: Val::Px(6.0),
                                            align_items: AlignItems::Center,
                                            ..default()
                                        })
                                        .with_children(|linha| {
                                            linha
                                                .spawn((
                                                    Node {
                                                        min_width: Val::Px(56.0),
                                                        height: Val::Px(18.0),
                                                        padding: UiRect::axes(Val::Px(4.0), Val::Px(0.0)),
                                                        justify_content: JustifyContent::Center,
                                                        align_items: AlignItems::Center,
                                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                                        ..default()
                                                    },
                                                    BackgroundColor(BOTAO_MINI),
                                                ))
                                                .with_children(|tecla| {
                                                    tecla.spawn((
                                                        Text::new(atalho.teclas),
                                                        fonte_de(fonte, 10.5),
                                                        TextColor(TEXTO_PRINCIPAL),
                                                    ));
                                                });
                                            linha.spawn((Text::new(atalho.acao), fonte_de(fonte, 10.5), TextColor(TEXTO_SUAVE)));
                                        });
                                }
                            });
                    }
                });
        });
}

/// Visibilidade, `Esc` e o botão Fechar.
pub(super) fn interagir_painel_atalhos(
    mouse: Res<ButtonInput<MouseButton>>,
    teclas: Res<ButtonInput<KeyCode>>,
    estado: Res<super::EstadoSorteio>,
    mut painel: ResMut<PainelAtalhos>,
    mut q_raiz: Query<&mut Visibility, With<RaizPainelAtalhos>>,
    mut q_fechar: Query<(&Hovered, &mut BackgroundColor), With<BotaoFecharAtalhos>>,
) {
    if painel.visivel && teclas.just_pressed(KeyCode::Escape) {
        painel.visivel = false;
    }
    if let Ok((hov, mut bg)) = q_fechar.single_mut() {
        if painel.visivel && hov.get() && mouse.just_pressed(MouseButton::Left) {
            painel.visivel = false;
        }
        let cor = if hov.get() { BOTAO_HOVER } else { BOTAO_MINI };
        if bg.0 != cor {
            bg.0 = cor;
        }
    }
    let mostrar = painel.visivel && !estado.ocultar_toda_ui;
    if let Ok(mut vis) = q_raiz.single_mut() {
        let nova = if mostrar { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != nova {
            *vis = nova;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    /// Arquivos onde o modo trata teclas.
    const FONTES_COM_TECLAS: [&str; 3] = [include_str!("mod.rs"), include_str!("painel_local.rs"), include_str!("benchmark.rs")];

    fn todos_os_atalhos() -> impl Iterator<Item = &'static Atalho> {
        CATALOGO_ATALHOS.iter().flat_map(|c| c.atalhos.iter())
    }

    #[test]
    fn catalogo_sem_tecla_repetida() {
        assert!(CATALOGO_ATALHOS.iter().all(|c| !c.atalhos.is_empty()), "categoria vazia");
        let mut vistas = HashSet::new();
        for atalho in todos_os_atalhos() {
            for codigo in atalho.codigos {
                assert!(vistas.insert((*codigo, atalho.com_shift)), "{codigo:?} repetida em '{}'", atalho.acao);
            }
        }
        assert!(vistas.contains(&(KeyCode::KeyK, false)), "o próprio catálogo precisa estar no catálogo");
    }

    /// A rpm é sempre a padrão fora do sandbox, antes e durante o sorteio. Toda tecla tratada está
    /// no catálogo (teste abaixo), então basta o catálogo não ter atalho de rpm.
    #[test]
    fn nenhuma_tecla_muda_a_rpm() {
        let de_rpm: Vec<&str> = todos_os_atalhos().filter(|a| a.acao.to_lowercase().contains("rpm")).map(|a| a.teclas).collect();
        assert!(de_rpm.is_empty(), "atalhos que mudam a rpm: {de_rpm:?}");
    }

    #[test]
    fn catalogo_cobre_todas_as_teclas_tratadas() {
        let no_catalogo: HashSet<String> =
            todos_os_atalhos().flat_map(|a| a.codigos.iter().map(|c| format!("{c:?}"))).collect();
        let modificadores = ["ShiftLeft", "ShiftRight"];
        for fonte in FONTES_COM_TECLAS {
            for trecho in fonte.split("KeyCode::").skip(1) {
                let nome: String = trecho.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                if modificadores.contains(&nome.as_str()) {
                    continue;
                }
                assert!(no_catalogo.contains(&nome), "a tecla {nome} é tratada no código mas falta no catálogo");
            }
        }
    }
}
