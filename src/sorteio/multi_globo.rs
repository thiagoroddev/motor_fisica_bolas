//! Controle multi-globo (1 a 6 máquinas em linha reta), botões em tela, atalhos `1..6`/`Q`/`E`
//! e auditoria estatística de aleatoriedade ao vivo (`TASK-RF-039`).
//!
//! Arquitetura Data-Oriented (Bevy ECS):
//! - Cada globo possui `GloboId(usize)` independente, semente própria e deslocamento horizontal `X`.
//! - A barra/deck inferior adapta-se automaticamente entre 1 globo (pílula compacta acima do placar
//!   clássico) e 2..6 globos (cards lado a lado com disparo independente por globo e métricas de
//!   aleatoriedade/estresse em tempo real).

use std::collections::HashSet;

use bevy::{picking::hover::Hovered, prelude::*};

use crate::physics::sorteio::EstadoSorteio as FaseSorteio;

/// Quantidade máxima de globos simultâneos em linha reta (6 × 60 = 360 bolas a 240 Hz).
pub(super) const MAX_GLOBOS: usize = 6;
/// Espaçamento centro-a-centro (m) entre globos lado a lado (cada mesa tem 0,80 m de largura).
pub(super) const ESPACAMENTO_GLOBOS_M: f32 = 1.02;

/// Calcula as posições horizontais `X` (m) simétricas centradas na origem para `1..=6` globos.
pub(super) fn posicoes_x_globos(quantidade: usize) -> Vec<f32> {
    let n = quantidade.clamp(1, MAX_GLOBOS);
    let metade = (n as f32 - 1.0) * 0.5;
    (0..n).map(|i| (i as f32 - metade) * ESPACAMENTO_GLOBOS_M).collect()
}

/// Fator de escala em `X` para os nós `podio_*` do estúdio apoiarem todos os `N` globos sem flutuar.
pub(super) fn escala_x_podio(quantidade: usize) -> f32 {
    let n = quantidade.clamp(1, MAX_GLOBOS);
    if n <= 1 {
        return 1.0;
    }
    let borda_externa = (n as f32 - 1.0) * 0.5 * ESPACAMENTO_GLOBOS_M + 0.44;
    // O pódio superior original tem raio 1,16 m; alongamos em X com margem elegante de 0,34 m.
    ((borda_externa + 0.34) / 1.16).clamp(1.0, 2.86)
}

/// Enquadramento `(alvo, yaw, pitch, distancia)` que mantém todos os `1..=6` globos visíveis
/// em linha reta dentro do estúdio compacto (`RAIO_SALA = 6,10 m`).
pub(super) fn enquadramento_camera_para_globos(quantidade: usize) -> (Vec3, f32, f32, f32) {
    match quantidade.clamp(1, MAX_GLOBOS) {
        1 => (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15),
        2 => (Vec3::new(0.0, 1.04, 0.0), 0.0, 0.07, 2.85),
        3 => (Vec3::new(0.0, 1.04, 0.0), 0.0, 0.07, 3.65),
        4 => (Vec3::new(0.0, 1.04, 0.0), 0.0, 0.06, 4.45),
        5 => (Vec3::new(0.0, 1.04, 0.0), 0.0, 0.06, 5.10),
        _ => (Vec3::new(0.0, 1.05, 0.0), 0.0, 0.06, 5.58),
    }
}

/// FOV vertical (graus) suave: 45° para 1–4 globos e ligeiramente mais aberto (50°–55°) para 5–6 globos
/// para que os 6 globos caibam inteiros lado a lado mesmo com margem lateral confortável.
pub(super) fn fov_vertical_para_globos(quantidade: usize) -> f32 {
    match quantidade.clamp(1, MAX_GLOBOS) {
        1..=4 => 45.0,
        5 => 49.0,
        _ => 54.0,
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

    /// Calcula divergência entre os resultados atualmente sorteados nos globos ativos + histórico.
    pub fn resumir(&self, resultados_ativos: &[Vec<usize>]) -> ResumoAleatoriedade {
        let mut total = 0usize;
        let mut distintas = HashSet::new();
        let mut completos: Vec<Vec<usize>> = Vec::new();

        for r in resultados_ativos {
            total += r.len();
            for &n in r {
                distintas.insert(n);
            }
            if r.len() >= 6 {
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

/// Marcador nos nós `podio_*` do estúdio para alongamento dinâmico em `X` quando há 2..6 globos.
#[derive(Component)]
pub(super) struct PodioEstudioEscalavel;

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

#[derive(Component)]
pub(super) struct FaixaCardsMultiGlobo;

/// Itens da barra exibidos apenas quando há 2..6 globos (ocultos com `Display::None` no modo 1 globo).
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

#[derive(Component)]
pub(super) struct TextoNumerosGlobo {
    pub indice: usize,
}

const DECK_BG: Color = Color::srgba(0.038, 0.062, 0.125, 0.90);
const DECK_BORDA: Color = Color::srgba(0.86, 0.72, 0.44, 0.48);
const CARD_BG: Color = Color::srgba(0.06, 0.095, 0.175, 0.94);
const CARD_BORDA: Color = Color::srgba(0.32, 0.48, 0.72, 0.45);
const BTN_NORMAL: Color = Color::srgb(0.14, 0.21, 0.34);
const BTN_HOVER: Color = Color::srgb(0.22, 0.33, 0.50);
const BTN_ACAO: Color = Color::srgb(0.12, 0.54, 0.34);
const BTN_ATIVO: Color = Color::srgb(0.86, 0.46, 0.12);
const BTN_CONCLUIDO: Color = Color::srgb(0.14, 0.48, 0.76);
const TXT_CLARO: Color = Color::srgb(0.95, 0.97, 1.0);
const TXT_SUAVE: Color = Color::srgb(0.75, 0.82, 0.92);
const TXT_OURO: Color = Color::srgb(0.94, 0.79, 0.45);

/// Monta o deck interativo multi-globo (sempre disponível na parte inferior para adicionar/remover
/// globos, disparar todos juntos ou disparar individualmente `G1..G6`).
pub(super) fn montar_ui_multi_globo(commands: &mut Commands, fonte: Handle<Font>) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(112.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                ..default()
            },
            RaizDeckMultiGlobo,
        ))
        .with_children(|raiz| {
            // 1. Barra compacta (1 globo: apenas Quantidade de Globos Aumentar[Q] : Diminuir[E];
            //    2..6 globos: expande automaticamente com contador, Iniciar Todos, Reiniciar e auditoria)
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

            // 2. Faixa horizontal com até 6 cards individuais (`G1..G6`, `Display::None` em 1 globo!)
            raiz.spawn((
                Node {
                    display: Display::None,
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Stretch,
                    column_gap: Val::Px(8.0),
                    ..default()
                },
                Visibility::Hidden,
                FaixaCardsMultiGlobo,
            ))
            .with_children(|faixa| {
                for idx in 0..MAX_GLOBOS {
                    faixa
                        .spawn((
                            Node {
                                width: Val::Px(212.0),
                                min_height: Val::Px(64.0),
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(9.0)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                row_gap: Val::Px(6.0),
                                border_radius: BorderRadius::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(CARD_BG),
                            BorderColor::all(CARD_BORDA),
                            CardGloboUi { indice: idx },
                        ))
                        .with_children(|card| {
                            // Linha superior: botão individual + status/semente
                            card.spawn(Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.0),
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn((
                                    Node {
                                        height: Val::Px(24.0),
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
                                            font_size: 11.5.into(),
                                            ..default()
                                        },
                                        TextColor(TXT_CLARO),
                                        TextoBotaoGlobo { indice: idx },
                                    ));
                                });

                                top.spawn((
                                    Text::new("Aguardando"),
                                    TextFont {
                                        font: fonte.clone().into(),
                                        font_size: 10.5.into(),
                                        ..default()
                                    },
                                    TextColor(TXT_SUAVE),
                                    TextoStatusGlobo { indice: idx },
                                ));
                            });

                            // Linha inferior: dezenas sorteadas desse globo
                            card.spawn((
                                Text::new("-- · -- · -- · -- · -- · --"),
                                TextFont {
                                    font: fonte.clone().into(),
                                    font_size: 12.5.into(),
                                    ..default()
                                },
                                TextColor(TXT_OURO),
                                TextoNumerosGlobo { indice: idx },
                            ));
                        });
                }
            });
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

/// Marca os nós `podio_*` de `estudio_tv.glb` para escalonamento dinâmico em X quando há múltiplos globos.
pub(super) fn marcar_podio_escalavel(
    mut commands: Commands,
    nos: Query<(Entity, &Name), Without<PodioEstudioEscalavel>>,
) {
    for (ent, nome) in &nos {
        if nome.as_str().starts_with("podio_") {
            commands.entity(ent).insert(PodioEstudioEscalavel);
        }
    }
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

/// Atualiza visibilidade, posicionamento, textos dos cards `G1..G6` e resumo de aleatoriedade.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_ui_multi_globo(
    estado: Res<super::EstadoSorteio>,
    placar: Res<super::placar_tv::EstadoPlacarTv>,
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
    mut q_qtd: Query<&mut Text, (With<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>, Without<TextoNumerosGlobo>)>,
    mut q_resumo: Query<&mut Text, (With<TextoResumoMultiGlobo>, Without<TextoQtdGlobos>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>, Without<TextoNumerosGlobo>)>,
    mut q_cards: Query<
        (&CardGloboUi, &mut Node, &mut Visibility),
        (
            Without<RaizDeckMultiGlobo>,
            Without<FaixaCardsMultiGlobo>,
            Without<SomenteMultiGloboUi>,
        ),
    >,
    mut q_btn_bg: Query<(&BotaoDisparoGlobo, &mut BackgroundColor)>,
    mut q_btn_txt: Query<(&TextoBotaoGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoStatusGlobo>, Without<TextoNumerosGlobo>)>,
    mut q_status: Query<(&TextoStatusGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>, Without<TextoNumerosGlobo>)>,
    mut q_nums: Query<(&TextoNumerosGlobo, &mut Text), (Without<TextoQtdGlobos>, Without<TextoResumoMultiGlobo>, Without<TextoBotaoGlobo>, Without<TextoStatusGlobo>)>,
) {
    let n = estado.globos.len();
    let modo_multi = n > 1;
    let vis_raiz = if estado.ocultar_toda_ui {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };

    if let Ok((mut vis, mut node)) = q_raiz.single_mut() {
        *vis = vis_raiz;
        // Em 1 globo, a pílula compacta fica colada (~7 px) acima do placar clássico (`bottom: 18 + 87 = 105 px`).
        // Quando a faixa de ordem crescente (6/6) aparece sobre o placar, sobe apenas o necessário para não sobrepor.
        let bottom_1_globo = if !placar.visivel {
            18.0
        } else if estado.globo_principal().numeros_sorteados().len() >= 6 {
            150.0
        } else {
            112.0
        };
        node.bottom = Val::Px(if modo_multi { 14.0 } else { bottom_1_globo });
    }
    let disp_multi = if modo_multi { Display::Flex } else { Display::None };
    for mut node in &mut q_somente_multi {
        node.display = disp_multi;
    }
    if let Ok((mut vis, mut node)) = q_faixa.single_mut() {
        node.display = disp_multi;
        *vis = if !estado.ocultar_toda_ui && modo_multi {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if estado.ocultar_toda_ui || !modo_multi {
        return;
    }

    if let Ok(mut txt) = q_qtd.single_mut() {
        **txt = format!("{n} / {MAX_GLOBOS}");
    }

    let resultados: Vec<Vec<usize>> = estado
        .globos
        .iter()
        .map(|g| g.globo.numeros_sorteados())
        .collect();
    let resumo = estado.auditoria.resumir(&resultados);
    let total_bolas: usize = estado.globos.iter().map(|g| g.globo.scene.balls.len()).sum();

    if let Ok(mut txt) = q_resumo.single_mut() {
        **txt = if resumo.total_sorteadas_ativas == 0 && resumo.sorteios_concluidos == 0 {
            format!("{total_bolas} bolas · [1..{n}] individual · [ESPAÇO] todos")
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
        let fase = match inst.globo.estado() {
            None | Some(FaseSorteio::Loading) => "Pronto",
            Some(FaseSorteio::Finished) => "Fim",
            Some(_) => "Rodando",
        };
        **txt = format!("{fase} · s{}", inst.semente);
    }

    for (nm, mut txt) in &mut q_nums {
        let Some(nums) = resultados.get(nm.indice) else {
            continue;
        };
        let mut partes = Vec::with_capacity(6);
        for slot in 0..6 {
            if let Some(&v) = nums.get(slot) {
                partes.push(format!("{v:02}"));
            } else {
                partes.push("--".to_string());
            }
        }
        **txt = partes.join(" · ");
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
        assert!(escala_x_podio(6) > 2.5);
        assert_eq!(escala_x_podio(1), 1.0);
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
