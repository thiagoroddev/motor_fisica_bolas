//! Catálogo único das flags da linha de comando e o `--help` gerado dele (TASK-BG-019).
//! As flags continuam lidas onde sempre foram (`main.rs`, `sorteio/mod.rs`, `sorteio/multi_globo.rs`);
//! um teste garante que toda flag lida ali aparece aqui, e que nada aqui deixou de existir no código.

/// Uma flag como o usuário a digita: o nome, os apelidos, o que vem depois dela e o que faz.
pub struct Flag {
    pub nomes: &'static [&'static str],
    pub argumentos: &'static str,
    pub descricao: &'static str,
}

/// As flags de um modo (ou de vários), com a linha que diz quando valem.
pub struct GrupoFlags {
    pub titulo: &'static str,
    pub flags: &'static [Flag],
}

const fn flag(nomes: &'static [&'static str], argumentos: &'static str, descricao: &'static str) -> Flag {
    Flag { nomes, argumentos, descricao }
}

pub const CATALOGO_FLAGS: &[GrupoFlags] = &[
    GrupoFlags {
        titulo: "MODOS (sem argumentos: a sala de bolas)",
        flags: &[
            flag(&["--sorteio"], "", "Globo de sorteio (Stresa) no estudio de TV, de 1 a 7 globos. Rode com --release."),
            flag(
                &["--benchmark-engines"],
                "",
                "Benchmark de engines (E11): o globo k roda o sorteio de referencia k; Espaco mede 70 s com o\n\
                 roteiro de cameras e grava em benchmark/resultados/bevy/desktop/. Rode com --release.",
            ),
            flag(&["--falta"], "", "Cobranca de falta com chuteira anatomica, mira 3D e fisica continua."),
            flag(&["--desafio"], "", "Desafio da falta: por fora da barreira, no angulo, com a bola de futebol de campo."),
            flag(&["--carrinho"], "", "Bancada de impacto: quadra de futsal com gols e carrinho RC dirigivel."),
            flag(&["--biomecanica"], "", "Laboratorio de chutes com esqueleto MyoSim, perna multi-articulada e calcado 3D."),
            flag(&["--help", "-h"], "", "Esta ajuda."),
        ],
    },
    GrupoFlags {
        titulo: "BOLA DA SALA (tambem escolhe a bola da calibracao)",
        flags: &[
            flag(&["--campo", "--football"], "", "Futebol de campo (o padrao)."),
            flag(&["--futsal"], "", "Futsal."),
            flag(&["--basquete", "--basketball"], "", "Basquete."),
            flag(&["--ping-pong", "--table-tennis", "--tenis-de-mesa"], "", "Tenis de mesa."),
            flag(&["--golfe", "--golf"], "", "Golfe."),
            flag(&["--tenis", "--tennis"], "", "Tenis de campo."),
            flag(&["--volei", "--volleyball", "--voley"], "", "Volei indoor."),
            flag(&["--beisebol", "--baseball"], "", "Beisebol."),
            flag(&["--superball", "--super-ball"], "", "Super Ball."),
            flag(&["--bola-sorteio", "--lottery-ball"], "", "Bola de sorteio."),
        ],
    },
    GrupoFlags {
        titulo: "MEDIDAS SEM JANELA (rode com --release)",
        flags: &[
            flag(
                &["--benchmark", "--calibrate", "--headless", "--ai-eval"],
                "",
                "Calibracao das bolas contra as normas; com a flag de uma bola, so ela. Relatorio no stdout e\n\
                 em telemetry/ai_calibration_report.json.",
            ),
            flag(&["--benchmark-contato"], "", "CPU do contato: 60 bolas de sorteio numa caixa agitada, 10 s simulados.\nGrava telemetry/benchmark_contato.json."),
            flag(&["--benchmark-globo"], "", "CPU do globo: 60 bolas, rotores girando, 30 s no passo real do modo.\nGrava telemetry/benchmark_globo.json."),
            flag(&["--benchmark-sorteio"], "", "Sorteio completo: carga pelos tubos, mistura e capturas.\nGrava telemetry/benchmark_sorteio.json."),
        ],
    },
    GrupoFlags {
        titulo: "COM --sorteio E --benchmark-engines",
        flags: &[
            flag(&["--globos"], "<1..7>", "Quantos globos (padrao 1)."),
            flag(&["--arranjo"], "linha|anel|arco", "Como os globos ficam no estudio (padrao linha; anel e arco a partir de 3 globos)."),
            flag(&["--arranjo-raio"], "<m>", "Raio do anel ou do arco."),
            flag(&["--camera-raio"], "<m>", "Raio do caminho da camera movel no anel ou no arco."),
            flag(&["--camera-altura"], "<m>", "Altura da camera movel."),
            flag(&["--camera-vel"], "<rad/s>", "Velocidade da camera movel."),
            flag(&["--camera-fase"], "<graus>", "Onde a camera movel comeca no caminho."),
            flag(&["--preset"], "minima|media|alta", "Preset grafico do contrato (tambem --preset=<valor>). O benchmark sem ele abre na Alta."),
            flag(
                &["--sem-vsync"],
                "",
                "Desliga o VSync (FPS sem trava). Para comparar engines, meca com ele; o VSync entra no\n\
                 registro da rodada (configuracao.vsync).",
            ),
            flag(
                &["--medir"],
                "",
                "So com --benchmark-engines: mede sozinho depois de carregar e aquecer (120 quadros), grava\n\
                 a rodada como o Medir e fecha o app (codigo 1 se nao gravou).",
            ),
            flag(&["--sem-volumetric"], "", "Desliga a neblina volumetrica."),
            flag(&["--sem-estudio", "--so-chao"], "", "Sem o estudio: so o chao, com a luz direcional."),
            flag(&["--tema"], "claro", "Abre no tema claro (o padrao e o escuro)."),
            flag(&["--led"], "ouro|magenta|esmeralda|azul|vermelho|branco", "Cor principal dos LEDs (outro valor: ciano, o padrao)."),
            flag(&["--sem-audio"], "", "Abre mudo (o som comeca ligado; M liga e desliga a musica)."),
            flag(&["--sem-hud", "--sem-ui"], "", "Abre com toda a interface escondida (H ou F10 mostra)."),
            flag(&["--sem-painel"], "", "Abre com o painel grafico [G] fechado."),
            flag(&["--info"], "", "Abre com o painel de info tecnica [I]."),
            flag(&["--atalhos"], "", "Abre com o painel de atalhos [K]."),
            flag(&["--colisores"], "", "Mostra os colisores (como F8)."),
            flag(
                &["--foco"],
                "<preset> [distancia m]",
                "Enquadramento inicial com 1 globo: 2 de perto pela lateral (0,72 m), 3 de frente (2,10 m),\n\
                 4 mais aberto (3,85 m); outro numero, a vista padrao.",
            ),
            flag(&["--captura"], "<arquivo.png> [segundos]", "Salva a janela depois de alguns segundos simulados (padrao 2,5) e fecha."),
            flag(&["--stress-graficos"], "", "Percorre as trocas do painel grafico em sequencia e fecha (procura crash)."),
        ],
    },
    GrupoFlags {
        titulo: "SO COM --sorteio (o --benchmark-engines recusa: o globo k roda o sorteio de referencia k)",
        flags: &[
            flag(&["--semente"], "<n>", "Semente fixa: o primeiro sorteio usa n, e cada sorteio seguinte (outro globo ou R) soma 1009."),
            flag(
                &["--reproduzir"],
                "[arquivo]",
                "Refaz um sorteio gravado; sem arquivo, o ultimo (telemetry/sorteios/ultimo.json).\n\
                 --semente e --globos nao valem aqui: vem do registro.",
            ),
            flag(&["--iniciar"], "", "Comeca o sorteio sozinho, sem esperar o Espaco."),
            flag(&["--painel-local"], "", "Abre com o painel de local [L] (nao com --reproduzir)."),
        ],
    },
];

/// O texto do `--help`, gerado do catálogo.
pub fn texto_da_ajuda() -> String {
    let mut texto = String::from("=== SALA DE BOLAS 3D — AJUDA ===\nOpcoes de linha de comando:\n");
    for grupo in CATALOGO_FLAGS {
        texto.push_str(&format!("\n{}\n", grupo.titulo));
        for flag in grupo.flags {
            let mut linha = format!("  {}", flag.nomes.join(", "));
            if !flag.argumentos.is_empty() {
                linha.push(' ');
                linha.push_str(flag.argumentos);
            }
            texto.push_str(&linha);
            texto.push('\n');
            for trecho in flag.descricao.lines() {
                texto.push_str(&format!("      {trecho}\n"));
            }
        }
    }
    texto
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashSet;

    /// Os arquivos que leem flags. Flag lida em arquivo novo exige acrescentá-lo aqui.
    const FONTES_COM_FLAGS: &[&str] = &[
        include_str!("main.rs"),
        include_str!("sorteio/mod.rs"),
        include_str!("sorteio/multi_globo.rs"),
        include_str!("sorteio/benchmark.rs"),
    ];

    /// Literais `"--nome"` que não são flags do app. `--version` é passado ao `node` em `benchmark.rs`.
    const NAO_SAO_FLAGS_DO_APP: &[&str] = &["--version"];

    /// Os literais `"--nome"` (letras minúsculas, dígitos e hífen) das fontes.
    fn flags_lidas() -> HashSet<String> {
        let mut lidas = HashSet::new();
        for fonte in FONTES_COM_FLAGS {
            for trecho in fonte.split("\"--").skip(1) {
                let nome: String = trecho.chars().take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-').collect();
                let fecha = trecho[nome.len()..].starts_with('"');
                if !nome.is_empty() && fecha && !NAO_SAO_FLAGS_DO_APP.contains(&format!("--{nome}").as_str()) {
                    lidas.insert(format!("--{nome}"));
                }
            }
        }
        lidas
    }

    fn nomes_do_catalogo() -> Vec<&'static str> {
        CATALOGO_FLAGS.iter().flat_map(|g| g.flags.iter()).flat_map(|f| f.nomes.iter().copied()).collect()
    }

    #[test]
    fn catalogo_cobre_todas_as_flags_lidas() {
        let no_catalogo: HashSet<&str> = nomes_do_catalogo().into_iter().collect();
        let mut faltam: Vec<String> = flags_lidas().into_iter().filter(|f| !no_catalogo.contains(f.as_str())).collect();
        faltam.sort();
        assert!(faltam.is_empty(), "flags lidas no código que faltam no catálogo do --help: {faltam:?}");
    }

    #[test]
    fn catalogo_sem_flag_fantasma_nem_repetida() {
        let lidas = flags_lidas();
        let mut vistos = HashSet::new();
        for nome in nomes_do_catalogo() {
            assert!(vistos.insert(nome), "{nome} aparece mais de uma vez no catálogo");
            // `-h` não é lido como literal "--"; o próprio `--help` é.
            if nome.starts_with("--") {
                assert!(lidas.contains(nome), "{nome} está no catálogo mas nenhuma fonte o lê");
            }
        }
        assert!(vistos.contains("--help"), "o próprio --help precisa estar no catálogo");
    }
}
