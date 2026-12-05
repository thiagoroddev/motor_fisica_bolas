//! Painel "Local do estúdio" (`[L]`): busca por nome na geocodificação do Open-Meteo, lista offline
//! País → Estado → Cidade do catálogo embutido e sorteio de cidade brasileira (`TASK-RF-046`).

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::{EditableText, LineBreak, TextCursorStyle};
use bevy::ui_widgets::TextInput;

use crate::physics::ambiente::{calcular_parametros_ambientais, AmbienteLocal, ModoFisicaAmbiental};

use super::graficos_ui::{
    BOTAO_HOVER, BOTAO_MINI, BOTAO_ON, PAINEL_BG, PAINEL_BORDA, SECAO_COR, TEXTO_PRINCIPAL, TEXTO_SUAVE,
};
use super::localidade::{
    AlcanceBusca, EstadoBusca, EstadoLocalidadeSorteio, Localidade, MAX_RESULTADOS_BUSCA,
};

const LARGURA_PAINEL: f32 = 600.0;
const MIN_LETRAS_BUSCA: usize = 2;
const ESPERA_DIGITACAO_S: f32 = 0.4;

/// Estado do painel. A busca em si mora em `EstadoLocalidadeSorteio`.
#[derive(Resource, Default)]
pub(super) struct PainelLocal {
    pub visivel: bool,
    pub mouse_sobre: bool,
    alcance: AlcanceBusca,
    pais: Option<String>,
    uf: Option<String>,
    listas_sujas: bool,
    focar_campo: bool,
    texto_anterior: String,
    parado_s: f32,
    ultimo_buscado: Option<(String, AlcanceBusca)>,
    /// Cidade escolhida durante um sorteio: espera "Encerrar sorteio e trocar".
    escolha_bloqueada: Option<Localidade>,
}

impl PainelLocal {
    pub fn alternar(&mut self) {
        if self.visivel {
            self.visivel = false;
        } else {
            self.abrir();
        }
    }

    pub fn abrir(&mut self) {
        self.visivel = true;
        self.focar_campo = true;
        self.listas_sujas = true;
    }

    /// Abre já com a trava visível, para uma troca pedida durante o sorteio (`Shift+L`).
    pub fn abrir_com_escolha_bloqueada(&mut self, escolhida: Localidade) {
        self.abrir();
        self.escolha_bloqueada = Some(escolhida);
    }

    fn fechar(&mut self) {
        self.visivel = false;
        self.escolha_bloqueada = None;
    }
}

/// Troca o local se não houver sorteio em andamento; senão guarda a escolha e mostra a trava.
fn escolher_local(
    estado: &super::EstadoSorteio,
    localidade: &mut EstadoLocalidadeSorteio,
    painel: &mut PainelLocal,
    escolhida: Localidade,
) {
    if estado.sorteio_em_andamento() {
        painel.escolha_bloqueada = Some(escolhida);
    } else {
        localidade.definir_localidade(escolhida);
        painel.fechar();
    }
}

/// O usuário aceitou perder o sorteio em andamento para trocar de local.
fn encerrar_e_trocar(estado: &mut super::EstadoSorteio, localidade: &mut EstadoLocalidadeSorteio, painel: &mut PainelLocal) {
    if let Some(escolhida) = painel.escolha_bloqueada.take() {
        estado.reiniciar_todos_globos();
        localidade.definir_localidade(escolhida);
        painel.fechar();
    }
}

#[derive(Component)]
pub(super) struct RaizPainelLocal;

#[derive(Component)]
pub(super) struct CampoBusca;

#[derive(Component)]
pub(super) struct TextoStatusBusca;

#[derive(Component)]
pub(super) struct TextoLocalAtual;

/// Aviso de sorteio em andamento com o botão "Encerrar sorteio e trocar"; some sem escolha bloqueada.
#[derive(Component)]
pub(super) struct LinhaAvisoTrava;

#[derive(Component)]
pub(super) struct TextoAvisoTrava;

/// Corpo de um dos quatro grupos de dados do local atual (`0..4`).
#[derive(Component)]
pub(super) struct CorpoDadoLocal(usize);

#[derive(Component)]
pub(super) struct LinhaEstados;

#[derive(Component)]
pub(super) struct LinhaCidades;

#[derive(Component)]
pub(super) struct TextoSlotResultado(usize);

/// O que um botão do painel faz quando clicado.
#[derive(Component, Clone)]
pub(super) enum AcaoPainelLocal {
    Fechar,
    Alcance(AlcanceBusca),
    Resultado(usize),
    Pais(String),
    Estado(String),
    Cidade(Box<Localidade>),
    SortearBrasil,
    EncerrarETrocar,
}

/// Termo a buscar agora, ou `None`: precisa de 2 letras, 0,4 s sem digitar e ser diferente da última
/// busca feita com o mesmo alcance.
fn termo_para_buscar(
    texto: &str,
    alcance: AlcanceBusca,
    ultimo_buscado: Option<&(String, AlcanceBusca)>,
    parado_s: f32,
) -> Option<String> {
    let termo = texto.trim();
    if termo.chars().count() < MIN_LETRAS_BUSCA || parado_s < ESPERA_DIGITACAO_S {
        return None;
    }
    if ultimo_buscado.is_some_and(|(t, a)| t == termo && *a == alcance) {
        return None;
    }
    Some(termo.to_string())
}

/// Rótulo de um resultado: cidade, município quando é distrito, UF ou estado, país e altitude.
fn rotulo_resultado(l: &Localidade) -> String {
    let regiao = if l.uf.is_empty() { l.estado.as_str() } else { l.uf.as_str() };
    let municipio = if l.municipio.is_empty() || l.municipio == l.cidade {
        String::new()
    } else {
        format!(" · {}", l.municipio)
    };
    format!("{}{municipio} · {regiao}, {} · {:.0} m", l.cidade, l.pais, l.altitude_m)
}

/// Os dados do local em uso, em quatro grupos: clima, ar, posição e o que eles mudam na física.
fn dados_do_local(amb: &AmbienteLocal, modo: ModoFisicaAmbiental) -> [(&'static str, String); 4] {
    let fisica = calcular_parametros_ambientais(amb, modo);
    [
        (
            "CLIMA",
            format!(
                "Temperatura {:.1} °C\nUmidade {:.0}%\nPressão {:.1} hPa",
                amb.temperatura_c, amb.umidade_pct, amb.pressao_sup_hpa
            ),
        ),
        (
            "AR",
            format!(
                "PM2.5 {:.1} µg/m³\nPM10 {:.1} µg/m³\nPoeira {:.1} µg/m³",
                amb.pm2_5_ug_m3, amb.pm10_ug_m3, amb.poeira_ug_m3
            ),
        ),
        (
            "POSIÇÃO",
            format!(
                "Latitude {:.2}°\nLongitude {:.2}°\nAltitude {:.0} m",
                amb.latitude_deg, amb.longitude_deg, amb.altitude_m
            ),
        ),
        (
            "NA FÍSICA",
            format!(
                "Gravidade {:.4} m/s²\nAr {:.3} kg/m³\nQuique ×{:.3}\nAtrito ×{:.3}",
                -fisica.env.gravity.y, fisica.env.air_density, fisica.cor_scale, fisica.mu_scale
            ),
        ),
    ]
}

fn texto_status(busca: &EstadoBusca, alcance: AlcanceBusca) -> String {
    let onde = match alcance {
        AlcanceBusca::Brasil => "no Brasil",
        AlcanceBusca::Mundo => "no mundo",
    };
    match busca {
        EstadoBusca::Vazia => format!("Digite ao menos {MIN_LETRAS_BUSCA} letras para buscar {onde}."),
        EstadoBusca::Carregando => "Buscando...".to_string(),
        EstadoBusca::Resultados(r) => format!("{} cidade(s) {onde}. Clique para escolher.", r.len()),
        EstadoBusca::Nenhum => format!("Nenhuma cidade encontrada {onde}."),
        EstadoBusca::Erro => "Sem resposta da busca (internet?). Use a lista abaixo.".to_string(),
    }
}

fn fonte_de(fonte: &Handle<Font>, tamanho: f32) -> TextFont {
    TextFont {
        font: fonte.clone().into(),
        font_size: tamanho.into(),
        ..default()
    }
}

fn botao(pai: &mut ChildSpawnerCommands, fonte: &Handle<Font>, texto: &str, acao: AcaoPainelLocal) {
    pai.spawn((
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
        acao,
    ))
    .with_children(|b| {
        b.spawn((Text::new(texto), fonte_de(fonte, 11.0), TextColor(TEXTO_PRINCIPAL)));
    });
}

fn titulo_secao(pai: &mut ChildSpawnerCommands, fonte: &Handle<Font>, texto: &str) {
    pai.spawn((Text::new(texto), fonte_de(fonte, 11.0), TextColor(SECAO_COR)));
}

/// Linha fina que separa as fileiras de países, estados e cidades.
fn divisoria(pai: &mut ChildSpawnerCommands) {
    pai.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            margin: UiRect::vertical(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(PAINEL_BORDA),
    ));
}

fn linha_de_chips() -> Node {
    Node {
        width: Val::Percent(100.0),
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(4.0),
        row_gap: Val::Px(4.0),
        ..default()
    }
}

pub(super) fn spawn_painel_local(commands: &mut Commands, fonte: &Handle<Font>, catalogo_paises: &[(String, String)]) {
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
            Hovered::default(),
            Visibility::Hidden,
            RaizPainelLocal,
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
                    cab.spawn((Text::new("LOCAL DO ESTÚDIO [L]"), fonte_de(fonte, 11.5), TextColor(TEXTO_PRINCIPAL)));
                    botao(cab, fonte, "Fechar [Esc]", AcaoPainelLocal::Fechar);
                });

            painel
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(12.0)),
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|corpo| {
                    corpo
                        .spawn((
                            Node {
                                display: Display::None,
                                width: Val::Percent(100.0),
                                padding: UiRect::all(Val::Px(8.0)),
                                column_gap: Val::Px(10.0),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.30, 0.20, 0.04, 0.85)),
                            BorderColor::all(SECAO_COR),
                            LinhaAvisoTrava,
                        ))
                        .with_children(|aviso| {
                            aviso.spawn((Text::new(""), fonte_de(fonte, 11.0), TextColor(TEXTO_PRINCIPAL), TextoAvisoTrava));
                            botao(aviso, fonte, "Encerrar sorteio e trocar", AcaoPainelLocal::EncerrarETrocar);
                        });
                    titulo_secao(corpo, fonte, "BUSCAR CIDADE PELO NOME");
                    corpo
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(6.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|linha| {
                            linha.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    height: Val::Px(26.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                TextInput,
                                EditableText {
                                    max_characters: Some(40),
                                    ..default()
                                },
                                TextLayout {
                                    linebreak: LineBreak::NoWrap,
                                    ..default()
                                },
                                TextCursorStyle {
                                    color: SECAO_COR,
                                    ..default()
                                },
                                fonte_de(fonte, 12.5),
                                TextColor(TEXTO_PRINCIPAL),
                                BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.92)),
                                BorderColor::all(PAINEL_BORDA),
                                CampoBusca,
                            ));
                            botao(linha, fonte, "Brasil", AcaoPainelLocal::Alcance(AlcanceBusca::Brasil));
                            botao(linha, fonte, "Mundo", AcaoPainelLocal::Alcance(AlcanceBusca::Mundo));
                        });
                    corpo.spawn((Text::new(""), fonte_de(fonte, 11.0), TextColor(TEXTO_SUAVE), TextoStatusBusca));
                    corpo
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            ..default()
                        })
                        .with_children(|lista| {
                            for idx in 0..MAX_RESULTADOS_BUSCA {
                                lista
                                    .spawn((
                                        Hovered::default(),
                                        Node {
                                            display: Display::None,
                                            height: Val::Px(22.0),
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(0.0)),
                                            align_items: AlignItems::Center,
                                            border_radius: BorderRadius::all(Val::Px(5.0)),
                                            ..default()
                                        },
                                        BackgroundColor(BOTAO_MINI),
                                        AcaoPainelLocal::Resultado(idx),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new(""),
                                            fonte_de(fonte, 11.0),
                                            TextColor(TEXTO_PRINCIPAL),
                                            TextoSlotResultado(idx),
                                        ));
                                    });
                            }
                        });

                    titulo_secao(corpo, fonte, "OU ESCOLHA NA LISTA (FUNCIONA SEM INTERNET)");
                    corpo.spawn(linha_de_chips()).with_children(|linha| {
                        for (codigo, nome) in catalogo_paises {
                            botao(linha, fonte, nome, AcaoPainelLocal::Pais(codigo.clone()));
                        }
                    });
                    divisoria(corpo);
                    corpo.spawn((linha_de_chips(), LinhaEstados));
                    divisoria(corpo);
                    corpo.spawn((linha_de_chips(), LinhaCidades));

                    divisoria(corpo);
                    corpo
                        .spawn(Node {
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|linha| {
                            titulo_secao(linha, fonte, "LOCAL ATUAL");
                            linha.spawn((Text::new(""), fonte_de(fonte, 11.0), TextColor(TEXTO_PRINCIPAL), TextoLocalAtual));
                        });
                    corpo
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(10.0),
                            ..default()
                        })
                        .with_children(|grade| {
                            let titulos = dados_do_local(&AmbienteLocal::default(), ModoFisicaAmbiental::default()).map(|(t, _)| t);
                            for (idx, titulo) in titulos.into_iter().enumerate() {
                                grade
                                    .spawn(Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(2.0),
                                        padding: UiRect::all(Val::Px(6.0)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        ..default()
                                    })
                                    .insert(BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.55)))
                                    .with_children(|cartao| {
                                        cartao.spawn((Text::new(titulo), fonte_de(fonte, 10.5), TextColor(SECAO_COR)));
                                        cartao.spawn((
                                            Text::new(""),
                                            fonte_de(fonte, 10.5),
                                            TextColor(TEXTO_SUAVE),
                                            CorpoDadoLocal(idx),
                                        ));
                                    });
                            }
                        });
                    corpo
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            margin: UiRect::top(Val::Px(2.0)),
                            ..default()
                        })
                        .with_children(|rodape| {
                            botao(rodape, fonte, "Sortear cidade brasileira [Shift+L]", AcaoPainelLocal::SortearBrasil);
                        });
                });
        });
}

/// Visibilidade, foco do campo, `Esc` e cliques em todos os botões do painel.
#[allow(clippy::too_many_arguments)]
pub(super) fn interagir_painel_local(
    mouse: Res<ButtonInput<MouseButton>>,
    teclas: Res<ButtonInput<KeyCode>>,
    mut estado: ResMut<super::EstadoSorteio>,
    mut painel: ResMut<PainelLocal>,
    mut localidade: ResMut<EstadoLocalidadeSorteio>,
    mut foco: ResMut<InputFocus>,
    mut q_raiz: Query<(&Hovered, &mut Visibility), With<RaizPainelLocal>>,
    q_campo: Query<Entity, With<CampoBusca>>,
    mut q_botoes: Query<(&Hovered, &AcaoPainelLocal, &mut BackgroundColor)>,
) {
    if painel.visivel && teclas.just_pressed(KeyCode::Escape) {
        painel.fechar();
    }
    let mostrar = painel.visivel && !estado.ocultar_toda_ui;
    let campo = q_campo.single().ok();
    if let Ok((hov, mut vis)) = q_raiz.single_mut() {
        let nova = if mostrar { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != nova {
            *vis = nova;
        }
        painel.mouse_sobre = mostrar && hov.get();
    }
    if !mostrar {
        if campo.is_some() && foco.get() == campo {
            foco.clear();
        }
        return;
    }
    if painel.focar_campo
        && let Some(campo) = campo
    {
        foco.set(campo, FocusCause::Navigated);
        painel.focar_campo = false;
    }

    let clicou = mouse.just_pressed(MouseButton::Left);
    let mut acao_clicada = None;
    for (hov, acao, mut bg) in &mut q_botoes {
        let selecionado = match acao {
            AcaoPainelLocal::Alcance(a) => *a == painel.alcance,
            AcaoPainelLocal::Pais(p) => painel.pais.as_deref() == Some(p.as_str()),
            AcaoPainelLocal::Estado(uf) => painel.uf.as_deref() == Some(uf.as_str()),
            AcaoPainelLocal::Cidade(l) => **l == localidade.localidade,
            _ => false,
        };
        let cor = if hov.get() {
            if clicou {
                acao_clicada = Some(acao.clone());
            }
            BOTAO_HOVER
        } else if selecionado {
            BOTAO_ON
        } else {
            BOTAO_MINI
        };
        if bg.0 != cor {
            bg.0 = cor;
        }
    }

    match acao_clicada {
        Some(AcaoPainelLocal::Fechar) => painel.fechar(),
        Some(AcaoPainelLocal::Alcance(a)) => painel.alcance = a,
        Some(AcaoPainelLocal::Resultado(idx)) => {
            if let EstadoBusca::Resultados(achadas) = &localidade.busca
                && let Some(escolhida) = achadas.get(idx).cloned()
            {
                escolher_local(&estado, &mut localidade, &mut painel, escolhida);
            }
        }
        Some(AcaoPainelLocal::Pais(codigo)) => {
            painel.pais = Some(codigo);
            painel.uf = None;
            painel.listas_sujas = true;
        }
        Some(AcaoPainelLocal::Estado(uf)) => {
            painel.uf = Some(uf);
            painel.listas_sujas = true;
        }
        Some(AcaoPainelLocal::Cidade(escolhida)) => {
            escolher_local(&estado, &mut localidade, &mut painel, *escolhida);
        }
        Some(AcaoPainelLocal::SortearBrasil) => {
            let atual = localidade.localidade.cidade.clone();
            let sorteada = localidade.catalogo().sortear_cidade_brasileira(Some(&atual));
            escolher_local(&estado, &mut localidade, &mut painel, sorteada);
        }
        Some(AcaoPainelLocal::EncerrarETrocar) => encerrar_e_trocar(&mut estado, &mut localidade, &mut painel),
        None => {}
    }
}

/// Lê o campo de texto e dispara a busca quando a digitação para.
pub(super) fn buscar_ao_digitar(
    tempo: Res<Time<Real>>,
    mut painel: ResMut<PainelLocal>,
    mut localidade: ResMut<EstadoLocalidadeSorteio>,
    q_campo: Query<&EditableText, With<CampoBusca>>,
) {
    let Ok(campo) = q_campo.single() else {
        return;
    };
    let texto = campo.value().to_string();
    if texto != painel.texto_anterior {
        painel.texto_anterior = texto.clone();
        painel.parado_s = 0.0;
        if texto.trim().chars().count() < MIN_LETRAS_BUSCA {
            painel.ultimo_buscado = None;
            if localidade.busca != EstadoBusca::Vazia {
                localidade.limpar_busca();
            }
        }
    } else {
        painel.parado_s += tempo.delta_secs();
    }
    let alcance = painel.alcance;
    if let Some(termo) = termo_para_buscar(&texto, alcance, painel.ultimo_buscado.as_ref(), painel.parado_s) {
        localidade.buscar(&termo, alcance);
        painel.ultimo_buscado = Some((termo, alcance));
    }
}

/// Textos do status, dos resultados e do local atual; refaz as linhas de estados e cidades.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn atualizar_painel_local(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut painel: ResMut<PainelLocal>,
    localidade: Res<EstadoLocalidadeSorteio>,
    mut q_status: Query<&mut Text, (With<TextoStatusBusca>, Without<TextoLocalAtual>, Without<TextoSlotResultado>, Without<CorpoDadoLocal>)>,
    mut q_atual: Query<&mut Text, (With<TextoLocalAtual>, Without<TextoStatusBusca>, Without<TextoSlotResultado>, Without<CorpoDadoLocal>)>,
    mut q_slots_txt: Query<(&TextoSlotResultado, &mut Text), (Without<TextoStatusBusca>, Without<TextoLocalAtual>, Without<CorpoDadoLocal>)>,
    mut q_dados: Query<(&CorpoDadoLocal, &mut Text), (Without<TextoStatusBusca>, Without<TextoLocalAtual>, Without<TextoSlotResultado>)>,
    mut q_slots: Query<(&AcaoPainelLocal, &mut Node)>,
    q_estados: Query<Entity, With<LinhaEstados>>,
    q_cidades: Query<Entity, With<LinhaCidades>>,
    mut q_linha_aviso: Query<&mut Node, (With<LinhaAvisoTrava>, Without<AcaoPainelLocal>)>,
    mut q_texto_aviso: Query<
        &mut Text,
        (With<TextoAvisoTrava>, Without<TextoStatusBusca>, Without<TextoLocalAtual>, Without<TextoSlotResultado>, Without<CorpoDadoLocal>),
    >,
) {
    if !painel.visivel {
        return;
    }
    if let Ok(mut linha) = q_linha_aviso.single_mut() {
        let display = if painel.escolha_bloqueada.is_some() { Display::Flex } else { Display::None };
        if linha.display != display {
            linha.display = display;
        }
    }
    if let (Ok(mut txt), Some(escolhida)) = (q_texto_aviso.single_mut(), painel.escolha_bloqueada.as_ref()) {
        let novo = format!("Sorteio em andamento: termine ou encerre para trocar para {}.", escolhida.rotulo_curto());
        if txt.as_str() != novo {
            **txt = novo;
        }
    }
    if let Ok(mut txt) = q_status.single_mut() {
        let novo = texto_status(&localidade.busca, painel.alcance);
        if txt.as_str() != novo {
            **txt = novo;
        }
    }
    if let Ok(mut txt) = q_atual.single_mut() {
        let novo = format!("{} · {}", localidade.localidade.rotulo_curto(), localidade.selo_origem().0);
        if txt.as_str() != novo {
            **txt = novo;
        }
    }
    let dados = dados_do_local(&localidade.ambiente, localidade.modo_fisica);
    for (corpo, mut txt) in &mut q_dados {
        let novo = &dados[corpo.0].1;
        if txt.as_str() != novo {
            **txt = novo.clone();
        }
    }

    let achadas: &[Localidade] = match &localidade.busca {
        EstadoBusca::Resultados(r) => r,
        _ => &[],
    };
    for (slot, mut txt) in &mut q_slots_txt {
        let novo = achadas.get(slot.0).map(rotulo_resultado).unwrap_or_default();
        if txt.as_str() != novo {
            **txt = novo;
        }
    }
    for (acao, mut node) in &mut q_slots {
        if let AcaoPainelLocal::Resultado(idx) = acao {
            let display = if *idx < achadas.len() { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
    }

    if !painel.listas_sujas {
        return;
    }
    painel.listas_sujas = false;
    if painel.pais.is_none() {
        painel.pais = Some(localidade.localidade.codigo_pais.clone());
        painel.uf = Some(localidade.localidade.uf.clone());
    }
    let fonte: Handle<Font> = asset_server.load("fonts/NotoSans-Regular.ttf");
    let catalogo = localidade.catalogo();
    let pais = painel.pais.clone().unwrap_or_default();
    if let Ok(linha) = q_estados.single() {
        commands.entity(linha).despawn_related::<Children>();
        let mut estados = catalogo.estados(&pais);
        if pais == "BR" {
            estados.sort_by(|a, b| a.0.cmp(&b.0));
        }
        commands.entity(linha).with_children(|l| {
            for (uf, nome) in &estados {
                let rotulo = if pais == "BR" { uf } else { nome };
                botao(l, &fonte, rotulo, AcaoPainelLocal::Estado(uf.clone()));
            }
        });
    }
    if let Ok(linha) = q_cidades.single() {
        commands.entity(linha).despawn_related::<Children>();
        let cidades = painel.uf.as_deref().map(|uf| catalogo.cidades(&pais, uf)).unwrap_or_default();
        commands.entity(linha).with_children(|l| {
            for cidade in cidades {
                let rotulo = cidade.cidade.clone();
                botao(l, &fonte, &rotulo, AcaoPainelLocal::Cidade(Box::new(cidade)));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn troca_de_local_travada_durante_o_sorteio() {
        let mut localidade = EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        let atual = localidade.localidade.clone();
        let mut estado = super::super::EstadoSorteio::novo(
            Some(7),
            1,
            atual.clone(),
            localidade.ambiente,
            ModoFisicaAmbiental::default(),
        );
        let outra = localidade.catalogo().sortear_cidade_brasileira(Some(&atual.cidade));
        let mut painel = PainelLocal::default();
        painel.abrir();

        estado.iniciar_todos_globos();
        escolher_local(&estado, &mut localidade, &mut painel, outra.clone());
        assert_eq!(localidade.localidade, atual, "durante o sorteio o local não muda");
        assert_eq!(painel.escolha_bloqueada.as_ref(), Some(&outra));
        assert!(painel.visivel, "o painel fica aberto mostrando a trava");

        encerrar_e_trocar(&mut estado, &mut localidade, &mut painel);
        assert_eq!(localidade.localidade, outra);
        assert!(!estado.sorteio_em_andamento(), "os globos voltaram aos tubos");
        assert!(!painel.visivel && painel.escolha_bloqueada.is_none());

        let terceira = localidade.catalogo().sortear_cidade_brasileira(Some(&outra.cidade));
        painel.abrir();
        escolher_local(&estado, &mut localidade, &mut painel, terceira.clone());
        assert_eq!(localidade.localidade, terceira, "sem sorteio a troca é direta");
    }

    #[test]
    fn busca_espera_e_nao_repete_termo() {
        let br = AlcanceBusca::Brasil;
        assert_eq!(termo_para_buscar("P", br, None, 5.0), None, "uma letra só");
        assert_eq!(termo_para_buscar("Porto", br, None, 0.2), None, "ainda digitando");
        assert_eq!(termo_para_buscar("  Porto ", br, None, 0.5), Some("Porto".to_string()));

        let feita = ("Porto".to_string(), br);
        assert_eq!(termo_para_buscar("Porto", br, Some(&feita), 3.0), None, "mesma busca de novo");
        assert_eq!(
            termo_para_buscar("Porto", AlcanceBusca::Mundo, Some(&feita), 3.0),
            Some("Porto".to_string()),
            "trocar Brasil/Mundo refaz a busca"
        );
    }

    #[test]
    fn dados_do_local_mostram_clima_ar_posicao_e_efeito_na_fisica() {
        let mut la_paz = AmbienteLocal::padrao_na_altitude(-16.49, -68.12, 3640.0);
        la_paz.temperatura_c = 10.6;
        la_paz.umidade_pct = 56.0;
        la_paz.pressao_sup_hpa = 668.9;
        let real = dados_do_local(&la_paz, ModoFisicaAmbiental::AmbienteRealCompleto);
        assert_eq!(real.clone().map(|(t, _)| t), ["CLIMA", "AR", "POSIÇÃO", "NA FÍSICA"]);
        assert_eq!(real[0].1, "Temperatura 10.6 °C\nUmidade 56%\nPressão 668.9 hPa");
        assert!(real[2].1.ends_with("Altitude 3640 m"), "{}", real[2].1);
        let g = crate::physics::ambiente::gravidade_wgs84(-16.49, 3640.0);
        assert!(real[3].1.starts_with(&format!("Gravidade {g:.4} m/s²")), "{}", real[3].1);
        assert!(real[3].1.contains("Quique ×0.967"), "a borracha fria quica menos: {}", real[3].1);

        let estudio = dados_do_local(&la_paz, ModoFisicaAmbiental::EstudioClimatizado);
        assert!(estudio[3].1.contains("Quique ×1.000"), "no estúdio climatizado o quique não muda: {}", estudio[3].1);
    }

    #[test]
    fn rotulo_mostra_municipio_so_quando_e_distrito() {
        let mut l = Localidade {
            pais: "Brasil".into(),
            codigo_pais: "BR".into(),
            estado: "Minas Gerais".into(),
            uf: "MG".into(),
            cidade: "Monte Verde".into(),
            lat: -22.86,
            lon: -46.03,
            altitude_m: 1551.0,
            municipio: "Camanducaia".into(),
            clima_salvo: None,
        };
        assert_eq!(rotulo_resultado(&l), "Monte Verde · Camanducaia · MG, Brasil · 1551 m");
        l.municipio = "Monte Verde".into();
        assert_eq!(rotulo_resultado(&l), "Monte Verde · MG, Brasil · 1551 m");
        l.uf.clear();
        l.estado = "Puebla".into();
        l.pais = "México".into();
        assert_eq!(rotulo_resultado(&l), "Monte Verde · Puebla, México · 1551 m");
    }
}
