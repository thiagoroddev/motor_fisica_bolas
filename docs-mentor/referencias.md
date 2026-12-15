# Referencias e Documentos do Projeto

<!-- Gerado por `node mentor.mjs gerar`. Nao edite a mao: a proxima geracao sobrescreve. -->

## Mapa da documentacao

> Que pergunta cada documento responde que o codigo nao responde. O mapa aponta; nao copia.

| Pergunta | Documento | ID |
|---|---|---|
| Quais e quantas bolas e modos existem, e qual o comando para rodar cada um? | [`README.md`](<../README.md>) | `MAPA-README` |
| Quais bolas existem, que modos nascem de cada uma e onde esta a ficha de cada modo? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/0_Indice.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/0_Indice.md>) | `MAPA-BOLAS-E-MODOS` |
| Como rodar e controlar o --falta, e onde esta o codigo dele? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Cobranca de falta com chuteira.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Cobranca de falta com chuteira.md>) | `MAPA-MODO-FALTA` |
| Como rodar e controlar o --desafio, e quais hipoteses da rede faltam medir? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Desafio da falta.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Desafio da falta.md>) | `MAPA-MODO-DESAFIO` |
| Como rodar e controlar o --carrinho, e como funcionam implementos e contato com a bola? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Bancada do carrinho RC.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Bancada do carrinho RC.md>) | `MAPA-MODO-CARRINHO` |
| Como rodar e controlar o --biomecanica, o que ele exige (MuJoCo) e onde ficam as poses salvas? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Laboratorio biomecanico.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Laboratorio biomecanico.md>) | `MAPA-MODO-BIOMECANICA` |
| Como rodar o --sorteio e seus benchmarks, onde estao os atalhos e quais regras nao podem quebrar? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md>) | `MAPA-MODO-SORTEIO` |
| Quais sao os parametros canonicos de cada bola no codigo? | [`crates/nucleo_bolas/src/profile.rs`](<../crates/nucleo_bolas/src/profile.rs>) | `MAPA-CATALOGO-BOLAS` |
| Quais formulas fisicas o motor de bolas usa? | [`docs/DOC IMPLEMENTADO - SINTEZE/4 - Sinteze motor e formulas/Catálogo Geral de Fórmulas do Motor de Física.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/4 - Sinteze motor e formulas/Catálogo Geral de Fórmulas do Motor de Física.md>) | `MAPA-FORMULAS` |
| Que pesquisas existem sobre as interacoes fisicas de cada modo de jogo? | [`docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Índice de interações físicas por modo.md`](<../docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Índice de interações físicas por modo.md>) | `MAPA-PESQUISA-MODOS` |
| Quais sao as teclas da sala principal, como calibrar as bolas nela e onde gravar os valores no codigo? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/Modos/Sala de bolas.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/Modos/Sala de bolas.md>) | `MAPA-MODO-SALA` |
| Como a documentacao esta organizada em pastas e onde mora cada tipo de documento? | [`README.md`](<../README.md>) | `MAPA-ESTRUTURA-DOCS` |
| O que as medidas de engines e linguagens já mostraram (desempenho de cada linguagem, determinismo entre processadores)? | [`benchmark/OBSERVACOES.md`](<../benchmark/OBSERVACOES.md>) | `MAPA-BENCHMARK-OBSERVACOES` |
| Que configurações gráficas cada engine tem no painel, com que nomes, e o que os presets Mínima, Média e Alta ligam? | [`benchmark/contrato/painel.json`](<../benchmark/contrato/painel.json>) | `MAPA-BENCHMARK-PAINEL` |
| Como medir o Bevy no benchmark de engines (--benchmark-engines), com quais teclas, e onde a rodada é gravada? | [`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Benchmark de engines.md`](<../docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Benchmark de engines.md>) | `MAPA-MODO-BENCHMARK-ENGINES` |
