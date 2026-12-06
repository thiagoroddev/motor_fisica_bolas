//! Controle multi-globo (1 a 6 máquinas em linha reta), placar lateral direito com bolas 2D
//! coloridas, quadrado animado de destaque pré-caixa e auditoria estatística de aleatoriedade
//! (`TASK-RF-039` / `TASK-RF-040`).
//!
//! Arquitetura Data-Oriented (Bevy ECS):
//! - Cada globo possui `GloboId(usize)` independente, semente própria e deslocamento horizontal `X`.
//! - **Em 1 globo:** barra inferior compacta colada logo acima do placar clássico (`Quantidade de
//!   Globos  Aumentar [Q] : Diminuir [E]`), com controles extras ocultos via `Display::None`.
//! - **Em 2..6 globos:** barra única de controle e auditoria no rodapé + pilha vertical de cards
//!   coloridos na lateral direita (abaixo do card `[F]` de FPS), cada um com:
//!   1. **Quadrado animado de destaque** à esquerda (antes das 6 bolinhas): expande suavemente
//!      quando uma bola sai do globo (catraca/calha) e retrai suavemente quando ela cai na caixa.
//!   2. **6 esferas 2D HD coloridas** (mesmo visual do placar principal, em tamanho compacto),
//!      recebendo cada bola com animação pop-in somente depois que ela cai na caixa coletora.

use std::collections::HashSet;

use bevy::{picking::hover::Hovered, prelude::*};

use crate::physics::sorteio::EstadoSorteio as FaseSorteio;

/// Quantidade máxima de globos simultâneos em linha reta (6 × 60 = 360 bolas a 240 Hz).
pub(super) const MAX_GLOBOS: usize = 6;
/// Quantidade de dezenas por sorteio exibidas nos cards laterais.
const TOTAL_SLOTS: usize = 6;
/// Espaçamento centro-a-centro (m) entre globos lado a lado (cada mesa tem 0,80 m de largura).
pub(super) const ESPACAMENTO_GLOBOS_M: f32 = 1.02;

/// Calcula as posições horizontais `X` (m) simétricas centradas na origem para `1..=6` globos.
pub(super) fn posicoes_x_globos(quantidade: usize) -> Vec<f32> {
    let n = quantidade.clamp(1, MAX_GLOBOS);
    let metade = (n as f32 - 1.0) * 0.5;
    (0..n).map(|i| (i as f32 - metade) * ESPACAMENTO_GLOBOS_M).collect()
}

/// Enquadramento `(alvo, yaw, pitch, distancia)` que mantém todos os `1..=6` globos visíveis
/// em linha reta no estúdio (`RAIO_SALA = 6,10 m`), reservando folga à direita para a pilha
/// vertical de placares coloridos quando há 2..6 globos.
pub(super) fn enquadramento_camera_para_globos(quantidade: usize) -> (Vec3, f32, f32, f32) {
    match quantidade.clamp(1, MAX_GLOBOS) {
        1 => (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15),
        2 => (Vec3::new(0.28, 1.02, 0.0), 0.0, 0.07, 3.05),
        3 => (Vec3::new(0.36, 1.02, 0.0), 0.0, 0.07, 3.90),
        4 => (Vec3::new(0.46, 1.02, 0.0), 0.0, 0.06, 4.70),
        5 => (Vec3::new(0.56, 1.02, 0.0), 0.0, 0.06, 5.25),
        _ => (Vec3::new(0.68, 1.02, 0.0), 0.0, 0.06, 5.56),
    }
}

/// FOV vertical (graus) suave: 45° para 1–4 globos e ligeiramente mais aberto (50°–58°) para 5–6 globos
/// garantindo que todos os 6 globos fiquem livres à esquerda da coluna lateral direita de placares.
pub(super) fn fov_vertical_para_globos(quantidade: usize) -> f32 {
    match quantidade.clamp(1, MAX_GLOBOS) {
        1..=4 => 45.0,
        5 => 51.0,
        _ => 58.0,
    }
}

/// Snapshot puro de métricas de aleatoriedade calculadas sobre os globos ativos e o histórico.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct ResumoAleatoriedade {
    pub total_sorteadas_ativas: usize,
    pub distintas_ativas: usize,
    pub divergencia_pct: f32,
    pub pares_identicos: usize,
    pub sorteios_concluidos: usize,
    pub cobertura_universo: usize,
}

/// Auditoria cumulativa de aleatoriedade dos sorteios executados na sessão.
#[derive(Debug, Default, Clone)]
pub(super) struct AuditoriaAleatoriedade {
    pub jogos_concluidos: Vec<Vec<usize>>,
    pub dezenas_vistas: HashSet<usize>,
}

impl AuditoriaAleatoriedade {
    pub fn registrar_jogo_concluido(&mut self, mut numeros: Vec<usize>) {
        if numeros.is_empty() {
            return;
        }
        for &n in &numeros {
            self.dezenas_vistas.insert(n);
        }
        numeros.sort_unstable();
        self.jogos_concluidos.push(numeros);
    }

    /// Calcula divergência entre os resultados atualmente confirmados nos globos ativos + histórico.
    pub fn resumir(&self, resultados_ativos: &[Vec<usize>]) -> ResumoAleatoriedade {
        let mut total = 0usize;
        let mut distintas = HashSet::new();
        let mut completos: Vec<Vec<usize>> = Vec::new();

        for r in resultados_ativos {
            total += r.len();
            for &n in r {
                distintas.insert(n);
            }
            if r.len() >= TOTAL_SLOTS {
                let mut ord = r.clone();
                ord.sort_unstable();
                completos.push(ord);
            }
        }

        // Conta pares de jogos completos (nos ativos ou no histórico) com combinação idêntica.
        let base_jogos: &[Vec<usize>] = if self.jogos_concluidos.len() >= completos.len() {
            &self.jogos_concluidos
        } else {
            &completos
        };
        let mut pares_identicos = 0usize;
        for i in 0..base_jogos.len() {
            for j in (i + 1)..base_jogos.len() {
                if base_jogos[i] == base_jogos[j] {
                    pares_identicos += 1;
                }
            }
        }

        let divergencia_pct = if total == 0 {
            100.0
        } else {
            100.0 * (distintas.len() as f32 / total as f32)
        };

        let mut cobertura = self.dezenas_vistas.clone();
        for &n in &distintas {
            cobertura.insert(n);
        }

        ResumoAleatoriedade {
            total_sorteadas_ativas: total,
            distintas_ativas: distintas.len(),
            divergencia_pct,
            pares_identicos,
            sorteios_concluidos: self.jogos_concluidos.len(),
            cobertura_universo: cobertura.len(),
        }
    }
}

/// Marcador ECS ligando cada nó/entidade 3D ao índice de seu globo (`0..6`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GloboId(pub usize);

/// Raiz da cena glTF `globo_stresa_th.glb` de uma instância específica.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct RaizGlobo3d {
    pub indice: usize,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AcaoMultiGlobo {
    RemoverGlobo,
    AdicionarGlobo,
    IniciarTodos,
    ReiniciarTodos,
    DispararGlobo(usize),
}

#[derive(Component)]
pub(super) struct RaizDeckMultiGlobo;

/// Coluna lateral direita com os placares coloridos empilhados (`G1..G6`) quando há 2..6 globos.
#[derive(Component)]
pub(super) struct FaixaCardsMultiGlobo;

/// Itens da barra inferior exibidos apenas quando há 2..6 globos (`Display::None` em 1 globo).
#[derive(Component)]
pub(super) struct SomenteMultiGloboUi;

#[derive(Component)]
pub(super) struct TextoResumoMultiGlobo;

#[derive(Component)]
pub(super) struct TextoQtdGlobos;

#[derive(Component)]
pub(super) struct CardGloboUi {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct BotaoDisparoGlobo {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct TextoBotaoGlobo {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct TextoStatusGlobo {
    pub indice: usize,
}

/// Quadrado animado de destaque (posicionado antes das 6 bolinhas) que aparece enquanto a bola
/// está em exibição na catraca/calha e some suavemente ao cair na caixa coletora.
#[derive(Component)]
pub(super) struct DestaqueGloboUi {
    pub indice: usize,
}

/// Traço vertical dourado separando o quadrado de destaque das 6 esferas no card lateral.
#[derive(Component)]
pub(super) struct SeparadorDestaqueGlobo {
    pub indice: usize,
}

#[derive(Component)]
pub(super) struct ImagemDestaqueGlobo {
    pub indice: usize,
}

/// Imagem da esfera 2D HD colorida (ou slot vazio numerado) dentro da moldura circular.
#[derive(Component)]
pub(super) struct ImagemSlotMultiGlobo {
    pub globo: usize,
    pub slot: usize,
}

const DECK_BG: Color = Color::srgba(0.038, 0.062, 0.125, 0.90);
const DECK_BORDA: Color = Color::srgba(0.86, 0.72, 0.44, 0.48);
const CARD_BG: Color = Color::srgba(0.038, 0.072, 0.152, 0.92);
const CARD_BORDA: Color = Color::srgba(0.36, 0.56, 0.82, 0.46);
const BTN_NORMAL: Color = Color::srgb(0.14, 0.21, 0.34);
const BTN_HOVER: Color = Color::srgb(0.22, 0.33, 0.50);
const BTN_ACAO: Color = Color::srgb(0.12, 0.54, 0.34);
const BTN_ATIVO: Color = Color::srgb(0.86, 0.46, 0.12);
const BTN_CONCLUIDO: Color = Color::srgb(0.14, 0.48, 0.76);
const TXT_CLARO: Color = Color::srgb(0.95, 0.97, 1.0);
const TXT_SUAVE: Color = Color::srgb(0.75, 0.82, 0.92);
const TXT_OURO: Color = Color::srgb(0.94, 0.79, 0.45);

/// Monta a barra inferior de controle multi-globo e a coluna lateral direita com até 6 placares
/// coloridos empilhados (cada um com quadrado de destaque animado à esquerda das 6 esferas 2D).
pub(super) fn montar_ui_multi_globo(
    commands: &mut Commands,
    fonte: Handle<Font>,
    slots_vazios: [Handle<Image>; TOTAL_SLOTS],
) {
    // 1. Barra inferior centralizada (compacta em 1 globo; expande em linha única em 2..6 globos)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(112.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            RaizDeckMultiGlobo,
        ))
        .with_children(|raiz| {
            raiz.spawn((
                Node {
                    height: Val::Px(34.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(0.0)),
                    column_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(10.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(DECK_BG),
                BorderColor::all(DECK_BORDA),
                Hovered::default(),
            ))
            .with_children(|barra| {
                barra.spawn((
                    Text::new("Quantidade de Globos"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 11.5.into(),
                        ..default()
                    },
                    TextColor(TXT_OURO),
                ));
                botao_acao(barra, &fonte, "Aumentar [Q]", AcaoMultiGlobo::AdicionarGlobo, 88.0, BTN_NORMAL, false);
                barra.spawn((
                    Text::new(":"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 12.0.into(),
                        ..default()
                    },
                    TextColor(TXT_SUAVE),
                ));
                botao_acao(barra, &fonte, "Diminuir [E]", AcaoMultiGlobo::RemoverGlobo, 84.0, BTN_NORMAL, false);
                barra.spawn((
                    Node {
                        display: Display::None,
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new("1 / 6"),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 12.0.into(),
                        ..default()
                    },
                    TextColor(TXT_CLARO),
                    TextoQtdGlobos,
                    SomenteMultiGloboUi,
                ));
                botao_acao(barra, &fonte, "Iniciar Todos", AcaoMultiGlobo::IniciarTodos, 94.0, BTN_ACAO, true);
                botao_acao(barra, &fonte, "Reiniciar", AcaoMultiGlobo::ReiniciarTodos, 70.0, BTN_NORMAL, true);
                barra.spawn((
                    Node {
                        display: Display::None,
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new(""),
                    TextFont {
                        font: fonte.clone().into(),
                        font_size: 11.5.into(),
                        ..default()
                    },
                    TextColor(TXT_SUAVE),
                    TextoResumoMultiGlobo,
                    SomenteMultiGloboUi,
                ));
            });
        });

    // 2. Coluna lateral direita com até 6 placares coloridos empilhados (`Display::None` em 1 globo)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(182.0),
                right: Val::Px(16.0),
                display: Display::None,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Visibility::Hidden,
            FaixaCardsMultiGlobo,
        ))
        .with_children(|coluna| {
            for idx in 0..MAX_GLOBOS {
                coluna
                    .spawn((
                        Node {
                            display: Display::None,
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.0),
                            border_radius: BorderRadius::all(Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(CARD_BG),
                        BorderColor::all(CARD_BORDA),
                        Visibility::Hidden,
                        CardGloboUi { indice: idx },
                    ))
                    .with_children(|card| {
                        // Cabeçalho compacto: botão individual G1..G6 + status/semente
                        card.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Node {
                                    height: Val::Px(20.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(0.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    ..default()
                                },
                                BackgroundColor(BTN_ACAO),
                                Hovered::default(),
                                AcaoMultiGlobo::DispararGlobo(idx),
                                BotaoDisparoGlobo { indice: idx },
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(format!("G{} [{}]", idx + 1, idx + 1)),
                                    TextFont {
                                        font: fonte.clone().into(),
                                        font_size: 11.0.into(),
                                        ..default()
                                    },
                                    TextColor(TXT_CLARO),
                                    TextoBotaoGlobo { indice: idx },
                                ));
                            });

                            top.spawn((
                                Text::new("Pronto"),
                                TextFont {
                                    font: fonte.clone().into(),
                                    font_size: 10.5.into(),
                                    ..default()
                                },
                                TextColor(TXT_SUAVE),
                                TextoStatusGlobo { indice: idx },
                            ));
                        });

                        // Linha das esferas 2D: [Quadrado de destaque animado (antes das 6)] + [6 esferas coloridas]
                        card.spawn(Node {
                            height: Val::Px(48.0),
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|linha| {
                            // Quadrado de destaque (aparece suavemente à esquerda só enquanto a bola está na calha)
                            linha
                                .spawn((
                                    Node {
                                        display: Display::None,
                                        width: Val::Px(0.0),
                                        height: Val::Px(46.0),
                                        margin: UiRect::right(Val::Px(0.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border_radius: BorderRadius::all(Val::Px(8.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        overflow: Overflow::clip(),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.08, 0.16, 0.30, 0.0)),
                                    BorderColor::all(Color::srgba(0.95, 0.80, 0.46, 0.0)),
                                    DestaqueGloboUi { indice: idx },
                                ))
                                .with_children(|dest| {
                                    dest.spawn((
                                        ImageNode::new(slots_vazios[0].clone()),
                                        Node {
                                            width: Val::Px(0.0),
                                            height: Val::Px(0.0),
                                            ..default()
                                        },
                                        ImagemDestaqueGlobo { indice: idx },
                                    ));
                                });

                            // Traço vertical dourado separando o quadrado de destaque das 6 bolas finais
                            linha.spawn((
                                Node {
                                    display: Display::None,
                                    width: Val::Px(2.0),
                                    height: Val::Px(36.0),
                                    margin: UiRect::axes(Val::Px(0.0), Val::Px(0.0)),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.92, 0.78, 0.48, 0.0)),
                                SeparadorDestaqueGlobo { indice: idx },
                            ));

                            // 6 esferas 2D coloridas (mesmo estilo do placar principal, compactadas para caber 6 cards)
                            linha
                                .spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|slots| {
                                    for (s, sprite_vazio) in slots_vazios.iter().enumerate() {
                                        slots
                                            .spawn(Node {
                                                width: Val::Px(34.0),
                                                height: Val::Px(34.0),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            })
                                            .with_children(|mold| {
                                                mold.spawn((
                                                    ImageNode::new(sprite_vazio.clone()),
                                                    Node {
                                                        width: Val::Px(32.0),
                                                        height: Val::Px(32.0),
                                                        ..default()
                                                    },
                                                    ImagemSlotMultiGlobo { globo: idx, slot: s },
                                                ));
                                            });
                                    }
                                });
                        });
                    });
            }
        });
}

fn botao_acao(
    pai: &mut ChildSpawnerCommands,
    fonte: &Handle<Font>,
    rotulo: &str,
    acao: AcaoMultiGlobo,
    largura: f32,
    cor: Color,
    somente_multi: bool,
) {
    let mut cmd = pai.spawn((
        Node {
            display: if somente_multi { Display::None } else { Display::Flex },
            width: Val::Px(largura),
            height: Val::Px(24.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BackgroundColor(cor),
        Hovered::default(),
        acao,
    ));
    if somente_multi {
        cmd.insert(SomenteMultiGloboUi);
    }
    cmd.with_children(|b| {
        b.spawn((
            Text::new(rotulo),
            TextFont {
                font: fonte.clone().into(),
                font_size: 11.5.into(),
                ..default()
            },
            TextColor(TXT_CLARO),
        ));
    });
}

/// Processa cliques nos botões do deck multi-globo e atualiza hover visual.
#[allow(clippy::type_complexity)]
pub(super) fn interagir_ui_multi_globo(
    mut estado: ResMut<super::EstadoSorteio>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut q_botoes: Query<(&Hovered, &AcaoMultiGlobo, &mut BackgroundColor), Without<BotaoDisparoGlobo>>,
    q_disparos: Query<(&Hovered, &AcaoMultiGlobo), With<BotaoDisparoGlobo>>,
) {
    if estado.ocultar_toda_ui {
        return;
    }
    let clicou = mouse.just_pressed(MouseButton::Left);
    let mut acao_clicada = None;

    for (hov, &acao, mut bg) in &mut q_botoes {
        let base = if acao == AcaoMultiGlobo::IniciarTodos {
            BTN_ACAO
        } else {
            BTN_NORMAL
        };
        if hov.get() {
            bg.0 = if clicou { BTN_ATIVO } else { BTN_HOVER };
            if clicou {
                acao_clicada = Some(acao);
            }
        } else {
            bg.0 = base;
        }
    }

    if clicou && acao_clicada.is_none() {
        for (hov, &acao) in &q_disparos {
            if hov.get() {
                acao_clicada = Some(acao);
                break;
            }
        }
    }

    let Some(acao) = acao_clicada else {
        return;
    };
    match acao {
        AcaoMultiGlobo::RemoverGlobo => estado.alterar_quantidade_globos(-1),
        AcaoMultiGlobo::AdicionarGlobo => estado.alterar_quantidade_globos(1),
        AcaoMultiGlobo::IniciarTodos => estado.iniciar_todos_globos(),
        AcaoMultiGlobo::ReiniciarTodos => estado.reiniciar_todos_globos(),
        AcaoMultiGlobo::DispararGlobo(idx) => estado.disparar_globo_individual(idx),
    }
}

/// Atualiza barra inferior, slide-in da coluna lateral direita, visibilidade dos cards, botões,
/// status por globo e resumo de aleatoriedade ao vivo.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_barra_e_cards_multi_globo(
    time_real: Res<Time<Real>>,
    estado: Res<super::EstadoSorteio>,
    placar: Res<super::placar_tv::EstadoPlacarTv>,
    mut progresso_painel: Local<f32>,
    mut q_raiz: Query<
        (&mut Visibility, &mut Node),
        (
            With<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<CardGloboUi>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_faixa: Query<
        (&mut Visibility, &mut Node),
        (
            With<FaixaCardsMultiGlobo>,
            Without<RaizDeckMultiGlobo>,
            Without<CardGloboUi>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_somente_multi: Query<
        &mut Node,
        (
            With<SomenteMultiGloboUi>,
            Without<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<CardGloboUi>,
        ),
    >,
    mut q_qtd: Query<&mut Text, (With<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>)>,
    mut q_resumo: Query<&mut Text, (With<TextoResumoMultiGlobo>, Without<TextoQtdGlobos>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>)>,
    mut q_cards: Query<
        (&CardGloboUi, &mut Node, &mut Visibility),
        (
            Without<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_btn_bg: Query<(&BotaoDisparoGlobo, &mut BackgroundColor)>,
    mut q_btn_txt: Query<(&TextoBotaoGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoStatusGlobo>)>,
    mut q_status: Query<(&TextoStatusGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>)>,
) {
    let dt = time_real.delta_secs().max(0.0);
    let n = estado.globos.len();
    let modo_multi = n > 1;
    let vis_raiz = if estado.ocultar_toda_ui {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    // Animação suave de entrada/saída da coluna lateral direita (slide-in da direita).
    if modo_multi && !estado.ocultar_toda_ui {
        *progresso_painel = (*progresso_painel + dt / 0.26).min(1.0);
    } else {
        *progresso_painel = (*progresso_painel - dt / 0.20).max(0.0);
    }
    let ease_painel = 1.0 - (1.0 - *progresso_painel).powi(3);

    let confirmadas_g0_len = super::placar_tv::bolas_confirmadas_na_caixa(estado.globo_principal()).len();
    if let Ok((mut vis, mut node)) = q_raiz.single_mut() {
        if *vis != vis_raiz {
            *vis = vis_raiz;
        }
        // Em 1 globo, a pílula compacta fica colada (~7 px) acima do placar clássico (`bottom: 18 + 90 = 108 px`).
        let bottom_1_globo = if !placar.visivel {
            18.0
        } else if confirmadas_g0_len >= TOTAL_SLOTS {
            153.0
        } else {
            115.0
        };
        let novo_bottom = Val::Px(if modo_multi { 14.0 } else { bottom_1_globo });
        if node.bottom != novo_bottom {
            node.bottom = novo_bottom;
        }
    }
    let disp_multi = if modo_multi { Display::Flex } else { Display::None };
    for mut node in &mut q_somente_multi {
        if node.display != disp_multi {
            node.display = disp_multi;
        }
    }
    if let Ok((mut vis, mut node)) = q_faixa.single_mut() {
        let exibir_coluna = !estado.ocultar_toda_ui && (modo_multi || *progresso_painel > 0.01);
        let novo_disp = if exibir_coluna { Display::Flex } else { Display::None };
        let novo_right = Val::Px(16.0 - (1.0 - ease_painel) * 64.0);
        let nova_vis = if exibir_coluna { Visibility::Inherited } else { Visibility::Hidden };
        if node.display != novo_disp {
            node.display = novo_disp;
        }
        if exibir_coluna && node.right != novo_right {
            node.right = novo_right;
        }
        if *vis != nova_vis {
            *vis = nova_vis;
        }
    }

    if estado.ocultar_toda_ui || !modo_multi {
        return;
    }

    if let Ok(mut txt) = q_qtd.single_mut() {
        **txt = format!("{n} / {MAX_GLOBOS}");
    }

    // Usa apenas bolas já confirmadas na caixa coletora para a lista final e auditoria ao vivo.
    let confirmadas: Vec<Vec<usize>> = estado
        .globos
        .iter()
        .map(|g| super::placar_tv::bolas_confirmadas_na_caixa(&g.globo))
        .collect();
    let resumo = estado.auditoria.resumir(&confirmadas);
    let total_bolas: usize = estado.globos.iter().map(|g| g.globo.scene.balls.len()).sum();

    if let Ok(mut txt) = q_resumo.single_mut() {
        **txt = if resumo.total_sorteadas_ativas == 0 && resumo.sorteios_concluidos == 0 {
            format!("{total_bolas} bolas · aguardando início")
        } else {
            format!(
                "{total_bolas} bolas · Únicas: {}/{} ({:.0}%) · Universo: {}/60 · Jogos iguais: {} ({} concl.)",
                resumo.distintas_ativas,
                resumo.total_sorteadas_ativas,
                resumo.divergencia_pct,
                resumo.cobertura_universo,
                resumo.pares_identicos,
                resumo.sorteios_concluidos,
            )
        };
    }

    for (card, mut node, mut vis) in &mut q_cards {
        let ativo = card.indice < n;
        node.display = if ativo { Display::Flex } else { Display::None };
        *vis = if ativo { Visibility::Inherited } else { Visibility::Hidden };
    }

    for (btn, mut bg) in &mut q_btn_bg {
        let Some(inst) = estado.globos.get(btn.indice) else {
            continue;
        };
        bg.0 = match inst.globo.estado() {
            None | Some(FaseSorteio::Loading) => BTN_ACAO,
            Some(FaseSorteio::Finished) => BTN_CONCLUIDO,
            Some(_) => BTN_ATIVO,
        };
    }

    for (bt, mut txt) in &mut q_btn_txt {
        let Some(inst) = estado.globos.get(bt.indice) else {
            continue;
        };
        let acao_lbl = match inst.globo.estado() {
            None | Some(FaseSorteio::Loading) => "Iniciar",
            Some(FaseSorteio::Finished) => "Novo",
            Some(_) => "Ativo",
        };
        **txt = format!("G{} [{}] · {acao_lbl}", bt.indice + 1, bt.indice + 1);
    }

    for (st, mut txt) in &mut q_status {
        let Some(inst) = estado.globos.get(st.indice) else {
            continue;
        };
        let qtd_ok = confirmadas.get(st.indice).map_or(0, Vec::len);
        let em_exibicao = placar.animacoes[st.indice]
            .numero_destaque
            .filter(|_| placar.animacoes[st.indice].progresso_destaque > 0.15);
        **txt = if let Some(num) = em_exibicao {
            format!("Exibindo {num:02} · {qtd_ok}/6")
        } else {
            let fase = match inst.globo.estado() {
                None | Some(FaseSorteio::Loading) => "Pronto",
                Some(FaseSorteio::Finished) => "Fim",
                Some(_) => "Rodando",
            };
            format!("{fase} · {qtd_ok}/6 · s{}", inst.semente)
        };
    }
}

/// Atualiza o quadrado animado de destaque (primeiro à esquerda) e as 6 esferas 2D HD coloridas
/// (pós-caixa coletora com pop-in suave) dos cards laterais `G1..G6`.
#[allow(clippy::type_complexity)]
pub(super) fn atualizar_bolas_e_destaques_multi_globo(
    estado: Res<super::EstadoSorteio>,
    mut placar: ResMut<super::placar_tv::EstadoPlacarTv>,
    mut imagens: ResMut<Assets<Image>>,
    mut q_destaques: Query<
        (&DestaqueGloboUi, &mut Node, &mut BackgroundColor, &mut BorderColor),
        (Without<SeparadorDestaqueGlobo>, Without<ImagemDestaqueGlobo>, Without<ImagemSlotMultiGlobo>),
    >,
    mut q_separadores: Query<
        (&SeparadorDestaqueGlobo, &mut Node, &mut BackgroundColor),
        (Without<DestaqueGloboUi>, Without<ImagemDestaqueGlobo>, Without<ImagemSlotMultiGlobo>),
    >,
    mut q_img_destaque: Query<
        (&ImagemDestaqueGlobo, &mut ImageNode, &mut Node),
        (Without<DestaqueGloboUi>, Without<SeparadorDestaqueGlobo>, Without<ImagemSlotMultiGlobo>),
    >,
    mut q_slots: Query<
        (&ImagemSlotMultiGlobo, &mut ImageNode, &mut Node),
        (Without<DestaqueGloboUi>, Without<SeparadorDestaqueGlobo>, Without<ImagemDestaqueGlobo>),
    >,
) {
    let n = estado.globos.len();
    if estado.ocultar_toda_ui || n <= 1 {
        return;
    }

    let confirmadas: Vec<Vec<usize>> = estado
        .globos
        .iter()
        .map(|g| super::placar_tv::bolas_confirmadas_na_caixa(&g.globo))
        .collect();

    // Quadrado animado de destaque (primeiro à esquerda, antes das 6 esferas)
    for (dest, mut node, mut bg, mut borda) in &mut q_destaques {
        let ativo = dest.indice < n;
        let f = if ativo { placar.animacoes[dest.indice].fator_destaque() } else { 0.0 };
        if f <= 0.005 {
            node.display = Display::None;
            node.width = Val::Px(0.0);
            node.margin = UiRect::right(Val::Px(0.0));
        } else {
            node.display = Display::Flex;
            node.width = Val::Px(46.0 * f);
            node.height = Val::Px(46.0);
            node.margin = UiRect::right(Val::Px(0.0));
            bg.0 = Color::srgba(0.08, 0.17, 0.32, 0.94 * f);
            *borda = BorderColor::all(Color::srgba(0.96, 0.80, 0.44, 0.92 * f));
        }
    }

    // Traço vertical dourado separando suavemente o quadrado de destaque das 6 esferas finais
    for (sep, mut node, mut bg) in &mut q_separadores {
        let ativo = sep.indice < n;
        let f = if ativo { placar.animacoes[sep.indice].fator_destaque() } else { 0.0 };
        if f <= 0.005 {
            node.display = Display::None;
            node.margin = UiRect::axes(Val::Px(0.0), Val::Px(0.0));
        } else {
            node.display = Display::Flex;
            node.height = Val::Px(36.0 * f);
            node.margin = UiRect::axes(Val::Px(8.0 * f), Val::Px(0.0));
            bg.0 = Color::srgba(0.92, 0.78, 0.48, 0.44 * f);
        }
    }

    for (img_d, mut img, mut node) in &mut q_img_destaque {
        let ativo = img_d.indice < n;
        let f = if ativo { placar.animacoes[img_d.indice].fator_destaque() } else { 0.0 };
        if f > 0.005
            && let Some(num) = placar.animacoes[img_d.indice].numero_destaque
            && let Some(inst) = estado.globos.get(img_d.indice)
        {
            let cor = inst.globo.config.cor_da_bola(num);
            img.image = placar.obter_ou_criar_sprite(num, cor, &mut imagens);
            let tam = (40.0 * f).clamp(0.0, 42.0);
            node.width = Val::Px(tam);
            node.height = Val::Px(tam);
        } else {
            node.width = Val::Px(0.0);
            node.height = Val::Px(0.0);
        }
    }

    // 6 esferas 2D HD coloridas + animação pop-in suave ao cair na caixa (sem borda extra na última)
    for (sl, mut img, mut node) in &mut q_slots {
        if sl.globo >= n {
            continue;
        }
        if let Some(&num) = confirmadas.get(sl.globo).and_then(|v| v.get(sl.slot))
            && let Some(inst) = estado.globos.get(sl.globo)
        {
            let cor = inst.globo.config.cor_da_bola(num);
            img.image = placar.obter_ou_criar_sprite(num, cor, &mut imagens);
            let tam = (32.0 * placar.animacoes[sl.globo].escala_slot(sl.slot)).clamp(8.0, 34.0);
            node.width = Val::Px(tam);
            node.height = Val::Px(tam);
        } else {
            img.image = placar.slot_vazio(sl.slot);
            node.width = Val::Px(32.0);
            node.height = Val::Px(32.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posicoes_simetricas_para_1_a_6_globos_em_linha_reta() {
        assert_eq!(posicoes_x_globos(1), vec![0.0]);
        let p6 = posicoes_x_globos(6);
        assert_eq!(p6.len(), 6);
        assert!((p6[0] + p6[5]).abs() < 1e-5);
        assert!((p6[1] - p6[0] - ESPACAMENTO_GLOBOS_M).abs() < 1e-5);
        // Largura total dos 6 globos cabe dentro da sala (raio 6,10 m) com folga confortável.
        assert!(p6[5] + 0.40 < 3.20);
        // Em 2..6 globos o alvo desloca levemente à direita para deixar espaço à coluna de placares.
        assert!(enquadramento_camera_para_globos(6).0.x > 0.5);
    }

    /// Palco de tamanho fixo (TASK-RF-054): o degrau de cima de `estudio_tv.glb` apoia 7 mesas lado a
    /// lado, sem o jogo esticar o pódio conforme a quantidade de globos.
    #[test]
    fn palco_do_estudio_comporta_7_mesas() {
        const MESAS: usize = 7;
        const MEIA_LARGURA_MESA_M: f32 = 0.405;
        let glb = std::fs::read("assets/sorteio/estudio_tv.glb").expect("estudio_tv.glb");
        let tamanho_json = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let gltf: serde_json::Value = serde_json::from_slice(&glb[20..20 + tamanho_json]).unwrap();
        let no = gltf["nodes"].as_array().unwrap().iter().find(|n| n["name"] == "podio_superior").expect("podio_superior");
        let malha = &gltf["meshes"][no["mesh"].as_u64().unwrap() as usize];
        let posicoes = &gltf["accessors"][malha["primitives"][0]["attributes"]["POSITION"].as_u64().unwrap() as usize];
        let origem_x = no["translation"][0].as_f64().unwrap_or(0.0) as f32;
        let (x_min, x_max) = (posicoes["min"][0].as_f64().unwrap() as f32 + origem_x, posicoes["max"][0].as_f64().unwrap() as f32 + origem_x);
        let borda_das_mesas = (MESAS as f32 - 1.0) * 0.5 * ESPACAMENTO_GLOBOS_M + MEIA_LARGURA_MESA_M;
        assert!(x_max >= borda_das_mesas + 0.2 && -x_min >= borda_das_mesas + 0.2, "palco de {x_min:.2} a {x_max:.2} m não apoia {MESAS} mesas (borda {borda_das_mesas:.2} m)");
    }

    #[test]
    fn auditoria_aleatoriedade_mede_divergencia_e_jogos_identicos() {
        let mut aud = AuditoriaAleatoriedade::default();
        let ativos = vec![
            vec![4, 12, 23, 31, 45, 58],
            vec![2, 12, 19, 38, 44, 60],
        ];
        aud.registrar_jogo_concluido(ativos[0].clone());
        aud.registrar_jogo_concluido(ativos[1].clone());

        let r = aud.resumir(&ativos);
        assert_eq!(r.total_sorteadas_ativas, 12);
        assert_eq!(r.distintas_ativas, 11);
        assert_eq!(r.pares_identicos, 0);
        assert_eq!(r.sorteios_concluidos, 2);
        assert_eq!(r.cobertura_universo, 11);
        assert!(r.divergencia_pct > 90.0 && r.divergencia_pct < 92.0);

        // Registrar um jogo idêntico em ordem diferente deve contar 1 par idêntico.
        aud.registrar_jogo_concluido(vec![58, 45, 31, 23, 12, 4]);
        let r2 = aud.resumir(&ativos);
        assert_eq!(r2.pares_identicos, 1);
    }
}
