//! HUD do desafio da falta (TASK-RF-022): ajuste da cobrança, tentativas, estrelas e resultado.

use bevy::prelude::*;

use super::{
    Desafio, Fase, Resumo, campo,
    efeitos::cor_do_desfecho,
    regras::{self, Cobranca, Desfecho},
};

const PAINEL: Color = Color::srgba(0.03, 0.06, 0.09, 0.82);
const TRILHO: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const TINTA: Color = Color::srgb(0.95, 0.97, 1.0);
const APAGADO: Color = Color::srgb(0.62, 0.70, 0.78);
const OURO: Color = Color::srgb(1.0, 0.80, 0.25);

/// Textos que mudam a cada quadro.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Leitura {
    Direcao,
    Elevacao,
    Forca,
    Efeito,
    Tentativas,
    Titulo,
    Detalhe,
    Telemetria,
    Proximo,
    Estado,
}

/// Preenchimento da barra de um ajuste.
#[derive(Component, Clone, Copy)]
pub struct Barra(Leitura);

/// Uma das três estrelas, da primeira (0) à terceira (2).
#[derive(Component, Clone, Copy)]
pub struct Estrela(u8);

#[derive(Component)]
pub struct FaixaDeResultado;

/// Número em notação brasileira, com vírgula decimal.
fn br(valor: f64, casas: usize) -> String {
    format!("{valor:.casas$}").replace('.', ",")
}

fn texto_da_direcao(graus: f64) -> String {
    match graus {
        g if g > 0.05 => format!("{}° à direita", br(g, 1)),
        g if g < -0.05 => format!("{}° à esquerda", br(-g, 1)),
        _ => "reta".into(),
    }
}

fn texto_do_efeito(rpm: f64) -> String {
    match rpm {
        r if r > 0.5 => format!("{} rpm, curva à direita", br(r, 0)),
        r if r < -0.5 => format!("{} rpm, curva à esquerda", br(-r, 0)),
        _ => "sem efeito".into(),
    }
}

pub fn titulo(desfecho: Desfecho) -> &'static str {
    match desfecho {
        Desfecho::AnguloPorFora => "NO ÂNGULO, POR FORA DA BARREIRA!",
        Desfecho::AnguloPorCima => "NO ÂNGULO, MAS POR CIMA DA BARREIRA",
        Desfecho::Gol => "GOL, MAS FORA DO ÂNGULO",
        Desfecho::Trave => "NA TRAVE",
        Desfecho::Barreira => "NA BARREIRA",
        Desfecho::Fora => "PARA FORA",
    }
}

/// Onde a bola cruzou a linha em relação ao ângulo, em palavras.
fn erro_no_angulo(na_linha: regras::Cruzamento) -> String {
    let (lateral, vertical) = regras::desvio_do_alvo(na_linha);
    let partes: Vec<String> = [(lateral, "à direita", "à esquerda"), (vertical, "acima", "abaixo")]
        .into_iter()
        .filter(|(desvio, ..)| desvio.abs() >= 0.005)
        .map(|(desvio, mais, menos)| {
            format!("{} m {}", br(desvio.abs(), 2), if desvio > 0.0 { mais } else { menos })
        })
        .collect();
    if partes.is_empty() {
        "A bola cruzou a linha dentro do ângulo, mas desviou no caminho.".into()
    } else {
        format!("A bola cruzou a linha {} do ângulo.", partes.join(" e "))
    }
}

/// A frase que ensina o que ajustar na próxima cobrança.
pub fn detalhe(resumo: &Resumo, tentativas: u32) -> String {
    let voo = &resumo.voo;
    match resumo.desfecho {
        Desfecho::AnguloPorFora if tentativas == 1 => "Objetivo cumprido na primeira cobrança.".into(),
        Desfecho::AnguloPorFora => format!("Objetivo cumprido em {tentativas} cobranças."),
        Desfecho::AnguloPorCima => {
            let sobra = voo.na_barreira.map_or(0.0, |c| c.y - regras::BARREIRA_ALTURA - regras::RAIO);
            format!(
                "A bola passou {} m acima da barreira. O desafio é contorná-la pela ponta.",
                br(sobra.max(0.0), 2)
            )
        }
        Desfecho::Barreira => {
            "A bola parou na barreira. Abra a direção e traga a bola de volta com o efeito.".into()
        }
        Desfecho::Gol | Desfecho::Trave | Desfecho::Fora => {
            voo.na_linha.map_or_else(|| "A bola não chegou à linha do gol.".into(), erro_no_angulo)
        }
    }
}

/// Os números da cobrança: saída, giro, curva, folga na barreira e chegada.
pub fn telemetria(resumo: &Resumo) -> String {
    let (cobranca, voo) = (&resumo.cobranca, &resumo.voo);
    let mut partes = vec![
        format!("saída a {} km/h", br(cobranca.velocidade_m_s * 3.6, 0)),
        format!("{} rpm", br(cobranca.efeito_rpm.abs(), 0)),
    ];
    if let Some(na_linha) = voo.na_linha {
        let curva = na_linha.z - cobranca.lateral_em_linha_reta(regras::LINHA_DO_GOL_X);
        partes.push(format!("curva de {} m", br(curva.abs(), 2)));
    }
    if let Some(na_barreira) = voo.na_barreira.filter(|_| !voo.tocou_barreira) {
        let folga = if regras::passou_por_fora(na_barreira) {
            (na_barreira.z - regras::BARREIRA_Z_MAX).max(regras::BARREIRA_Z_MIN - na_barreira.z)
                - regras::RAIO
        } else {
            na_barreira.y - regras::BARREIRA_ALTURA - regras::RAIO
        };
        partes.push(format!("folga de {} m na barreira", br(folga.max(0.0), 2)));
    }
    if voo.na_linha.is_some() {
        partes.push(format!("{} km/h na linha", br(voo.velocidade_na_linha * 3.6, 0)));
    }
    partes.push(format!("auge de {} m", br(voo.altura_maxima, 2)));
    partes.join("  ·  ")
}

/// Fração preenchida da barra e onde ela começa, de 0 a 1. Direção e efeito crescem do meio.
fn barra(qual: Leitura, cobranca: &Cobranca) -> (f32, f32) {
    let do_meio = |valor: f64, maximo: f64| {
        let posicao = (0.5 + 0.5 * valor / maximo) as f32;
        (posicao.min(0.5), (posicao - 0.5).abs())
    };
    let da_esquerda =
        |valor: f64, minimo: f64, maximo: f64| (0.0, ((valor - minimo) / (maximo - minimo)) as f32);
    match qual {
        Leitura::Direcao => do_meio(cobranca.direcao_graus, Cobranca::DIRECAO_MAX_GRAUS),
        Leitura::Efeito => do_meio(cobranca.efeito_rpm, Cobranca::EFEITO_MAX_RPM),
        Leitura::Elevacao => {
            da_esquerda(cobranca.elevacao_graus, Cobranca::ELEVACAO_MIN_GRAUS, Cobranca::ELEVACAO_MAX_GRAUS)
        }
        _ => da_esquerda(cobranca.velocidade_m_s, Cobranca::VELOCIDADE_MIN_M_S, Cobranca::VELOCIDADE_MAX_M_S),
    }
}

fn rotulo(pai: &mut ChildSpawnerCommands, texto: &str, tamanho: f32, cor: Color) {
    pai.spawn((Text::new(texto), TextFont { font_size: FontSize::Px(tamanho), ..default() }, TextColor(cor)));
}

fn leitura(pai: &mut ChildSpawnerCommands, qual: Leitura, tamanho: f32, cor: Color) {
    pai.spawn((
        Text::new(""),
        TextFont { font_size: FontSize::Px(tamanho), ..default() },
        TextColor(cor),
        qual,
    ));
}

/// Uma linha do painel de ajuste: nome, teclas, valor e barra.
fn ajuste(pai: &mut ChildSpawnerCommands, nome: &str, teclas: &str, qual: Leitura) {
    pai.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).with_children(
        |linha| {
            linha
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Baseline,
                    ..default()
                })
                .with_children(|topo| {
                    topo.spawn(Node { column_gap: px(8), align_items: AlignItems::Baseline, ..default() })
                        .with_children(|nome_e_teclas| {
                            rotulo(nome_e_teclas, nome, 11.0, APAGADO);
                            rotulo(nome_e_teclas, teclas, 11.0, OURO);
                        });
                    leitura(topo, qual, 15.0, TINTA);
                });
            linha
                .spawn((
                    Node {
                        width: percent(100),
                        height: px(5),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(TRILHO),
                ))
                .with_children(|trilho| {
                    trilho.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            height: percent(100),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(OURO),
                        Barra(qual),
                    ));
                });
        },
    );
}

pub fn montar_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let estrela = images.add(campo::imagem_da_estrela());

    // Título e objetivo.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                top: px(16),
                padding: UiRect::axes(px(16), px(12)),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PAINEL),
        ))
        .with_children(|p| {
            rotulo(p, "DESAFIO DA FALTA", 11.0, OURO);
            rotulo(p, "Por fora da barreira, no ângulo", 24.0, TINTA);
            rotulo(p, "Bola de futebol de campo  ·  20 m do gol  ·  barreira a 9,15 m", 12.0, APAGADO);
        });

    // Tentativas e estrelas.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(22),
                top: px(16),
                padding: UiRect::axes(px(16), px(12)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                row_gap: px(6),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PAINEL),
        ))
        .with_children(|p| {
            leitura(p, Leitura::Tentativas, 13.0, TINTA);
            p.spawn(Node { column_gap: px(6), ..default() }).with_children(|estrelas| {
                for i in 0..3 {
                    estrelas.spawn((
                        ImageNode::new(estrela.clone()),
                        Node { width: px(30), height: px(30), ..default() },
                        Estrela(i),
                    ));
                }
            });
        });

    // Painel de ajuste.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22),
                bottom: px(20),
                width: px(330),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(11),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            BackgroundColor(PAINEL),
        ))
        .with_children(|p| {
            ajuste(p, "DIREÇÃO", "setas esq./dir.", Leitura::Direcao);
            ajuste(p, "ALTURA", "setas cima/baixo", Leitura::Elevacao);
            ajuste(p, "FORÇA", "W / S", Leitura::Forca);
            ajuste(p, "EFEITO", "A / D", Leitura::Efeito);
            rotulo(p, "Shift: ajuste fino  ·  C: câmera  ·  P: pausa", 11.0, APAGADO);
            leitura(p, Leitura::Proximo, 14.0, OURO);
        });

    // Aviso de pausa.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(22),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|p| leitura(p, Leitura::Estado, 13.0, OURO));

    // Faixa de resultado.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(96),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            FaixaDeResultado,
        ))
        .with_children(|centro| {
            centro
                .spawn((
                    Node {
                        padding: UiRect::axes(px(26), px(16)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(6),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    BackgroundColor(PAINEL),
                ))
                .with_children(|p| {
                    leitura(p, Leitura::Titulo, 30.0, TINTA);
                    leitura(p, Leitura::Detalhe, 15.0, TINTA);
                    leitura(p, Leitura::Telemetria, 12.0, APAGADO);
                });
        });
}

/// Quantas estrelas a rodada vale: as ganhas, ou as que a próxima cobrança ainda pode valer.
fn estrelas_em_jogo(desafio: &Desafio) -> (u8, bool) {
    match desafio.estrelas {
        Some(ganhas) => (ganhas, true),
        None => (regras::estrelas(desafio.tentativas + u32::from(desafio.fase == Fase::Mira)), false),
    }
}

pub fn atualizar_hud(
    desafio: Res<Desafio>,
    tempo: Res<Time<Virtual>>,
    mut textos: Query<(&Leitura, &mut Text, &mut TextColor)>,
    mut barras: Query<(&Barra, &mut Node)>,
    mut estrelas: Query<(&Estrela, &mut ImageNode)>,
    mut faixa: Query<&mut Visibility, With<FaixaDeResultado>>,
) {
    let cobranca = &desafio.cobranca;
    let resultado = desafio.ultimo.as_ref().filter(|_| desafio.fase == Fase::Resultado);
    for (qual, mut texto, mut cor) in &mut textos {
        let novo = match qual {
            Leitura::Direcao => texto_da_direcao(cobranca.direcao_graus),
            Leitura::Elevacao => format!("{}°", br(cobranca.elevacao_graus, 1)),
            Leitura::Forca => format!("{} km/h", br(cobranca.velocidade_m_s * 3.6, 0)),
            Leitura::Efeito => texto_do_efeito(cobranca.efeito_rpm),
            Leitura::Tentativas => format!("TENTATIVAS  {}", desafio.tentativas),
            Leitura::Titulo => resultado.map_or_else(String::new, |r| titulo(r.desfecho).into()),
            Leitura::Detalhe => resultado.map_or_else(String::new, |r| detalhe(r, desafio.tentativas)),
            Leitura::Telemetria => resultado.map_or_else(String::new, telemetria),
            Leitura::Proximo => match (desafio.fase, desafio.estrelas) {
                (Fase::Mira, _) => "Espaço: chutar",
                (Fase::Voo, _) => "R: repetir",
                (Fase::Resultado, None) => "Espaço: cobrar de novo",
                (Fase::Resultado, Some(_)) => "Espaço: nova rodada",
            }
            .into(),
            Leitura::Estado => if tempo.is_paused() { "PAUSADO" } else { "" }.into(),
        };
        if texto.0 != novo {
            texto.0 = novo;
        }
        if *qual == Leitura::Titulo
            && let Some(resumo) = resultado
        {
            cor.0 = cor_do_desfecho(resumo.desfecho);
        }
    }
    for (Barra(qual), mut node) in &mut barras {
        let (inicio, largura) = barra(*qual, cobranca);
        (node.left, node.width) = (percent(inicio * 100.0), percent(largura * 100.0));
    }
    let (em_jogo, ganhas) = estrelas_em_jogo(&desafio);
    for (Estrela(i), mut imagem) in &mut estrelas {
        imagem.color = match (*i < em_jogo, ganhas) {
            (true, true) => OURO,
            (true, false) => OURO.with_alpha(0.38),
            (false, _) => Color::srgba(1.0, 1.0, 1.0, 0.12),
        };
    }
    for mut visivel in &mut faixa {
        *visivel = if resultado.is_some() { Visibility::Visible } else { Visibility::Hidden };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desafio::regras::{REFERENCIA, classificar, simular};

    fn resumo(cobranca: Cobranca) -> Resumo {
        let voo = simular(&cobranca);
        Resumo { desfecho: classificar(&voo), cobranca, voo }
    }

    #[test]
    fn textos_do_ajuste_dizem_o_lado() {
        assert_eq!(texto_da_direcao(11.94), "11,9° à direita");
        assert_eq!(texto_da_direcao(-3.0), "3,0° à esquerda");
        assert_eq!(texto_da_direcao(0.0), "reta");
        assert_eq!(texto_do_efeito(-500.0), "500 rpm, curva à esquerda");
        assert_eq!(texto_do_efeito(120.4), "120 rpm, curva à direita");
        assert_eq!(texto_do_efeito(0.0), "sem efeito");
    }

    #[test]
    fn barras_crescem_do_meio_ou_da_esquerda() {
        let no_meio = Cobranca { direcao_graus: 0.0, efeito_rpm: 0.0, ..Cobranca::INICIAL };
        assert_eq!(barra(Leitura::Direcao, &no_meio), (0.5, 0.0));
        let aberta = Cobranca {
            direcao_graus: Cobranca::DIRECAO_MAX_GRAUS,
            efeito_rpm: -Cobranca::EFEITO_MAX_RPM,
            ..no_meio
        };
        assert_eq!(barra(Leitura::Direcao, &aberta), (0.5, 0.5));
        assert_eq!(barra(Leitura::Efeito, &aberta), (0.0, 0.5));
        let forte = Cobranca {
            velocidade_m_s: Cobranca::VELOCIDADE_MAX_M_S,
            elevacao_graus: Cobranca::ELEVACAO_MIN_GRAUS,
            ..no_meio
        };
        assert_eq!(barra(Leitura::Forca, &forte), (0.0, 1.0));
        assert_eq!(barra(Leitura::Elevacao, &forte), (0.0, 0.0));
    }

    #[test]
    fn resultado_explica_o_erro_e_mostra_a_telemetria() {
        // Objetivo: a frase conta as cobranças e a telemetria traz curva e folga na barreira.
        let acerto = resumo(REFERENCIA);
        assert_eq!(titulo(acerto.desfecho), "NO ÂNGULO, POR FORA DA BARREIRA!");
        assert_eq!(detalhe(&acerto, 1), "Objetivo cumprido na primeira cobrança.");
        assert_eq!(detalhe(&acerto, 4), "Objetivo cumprido em 4 cobranças.");
        let numeros = telemetria(&acerto);
        for trecho in ["saída a 94 km/h", "500 rpm", "curva de ", "folga de ", " km/h na linha", "auge de "]
        {
            assert!(numeros.contains(trecho), "{numeros:?} sem {trecho:?}");
        }

        // A mesma mira sem efeito sai pela direita, e o HUD diz quanto.
        let reta = resumo(Cobranca { efeito_rpm: 0.0, ..REFERENCIA });
        let frase = detalhe(&reta, 1);
        assert!(frase.starts_with("A bola cruzou a linha ") && frase.contains(" m à direita"), "{frase}");

        // Na barreira não há cruzamento a medir: a frase orienta e a telemetria não inventa folga.
        let barreira = resumo(Cobranca::INICIAL);
        assert_eq!(barreira.desfecho, Desfecho::Barreira);
        assert!(detalhe(&barreira, 1).starts_with("A bola parou na barreira."));
        assert!(!telemetria(&barreira).contains("folga") && !telemetria(&barreira).contains("na linha"));
    }
}
