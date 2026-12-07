# Revisão de documentação do motor (07/12/2026)

> Skill `revisao-de-documentacao`, rodada à parte da revisão geral, sobre o SHA `119277d`.
> Propõe; não editou nenhum documento do produto. Nenhum commit em `src/` ou `crates/` desde a
> TASK-DOC-006 (`e32d757`), então o que ela conferiu em 06/12 continua valendo.

## Resumo

12 achados: 2 bloqueantes, 6 recomendações e 4 observações. O padrão dominante não é texto errado.
É **cópia de código que envelheceu**: a separação do núcleo em `crates/nucleo_bolas` deixou
caminhos `src/physics/` mortos em 12 documentos, e tabelas copiadas do `profile.rs` já divergem do
código. O mapa da documentação manda a pergunta "parâmetros canônicos no código" para o desenho de
outubro, anterior ao código.

## Achados

### Bloqueantes

**A01 · `README.md` §2, linhas 76 e 82: a tecla `[C]` está trocada.**
- **O que o README diz:** que `[C]` liga a câmera seguindo a bola.
- **O que o código faz** (`src/main.rs`, sistema de teclado da sala): `KeyCode::KeyC` chama
  `toggle_slow_motion`, e quem alterna `camera_follow_ball` é `KeyCode::Digit8`. A §4 do próprio
  README está certa.
- **Impacto:** quem segue o roteiro de queda alta aperta `C` e ganha câmera lenta.
- **Proposta:** trocar `[C]` por `[8]` nas duas linhas da §2.

**A02 · `docs-mentor/referencias.json`, `MAPA-CATALOGO-BOLAS`: o mapa aponta para um documento que
o código desmente.**
- **Afirmação:** a pergunta "Quais são os parâmetros canônicos de cada bola no código?" leva ao
  `Catálogo Canônico das 11 Bolas em Rust (BALL_PROFILES).md`.
- **Evidência:** o documento é o desenho de 19/10. Usa `f32`, enquanto o código usa `f64`. Tem 11
  bolas, incluindo Vôlei de Praia (`BallCategory::VolleyballBeach`) e Softbol, que não existem em
  `BallCategory`, e não tem a bola de sorteio. As LUTs divergem: `FOOTBALL_COR_LUT` é 0,85 a
  0 m/s no documento e 0,865 no código (`crates/nucleo_bolas/src/profile.rs`).
- **Impacto:** o mapa existe para a próxima sessão confiar nele. Por esse ponteiro, ela calibra com
  números errados.
- **Proposta:**
  - A pergunta passa a apontar para `crates/nucleo_bolas/src/profile.rs` (`ALL_BALL_PROFILES`).
  - O comparativo legível fica com o README §5, que bate com o código: massa, raio, rigidez,
    pressão e Crr das 10 bolas.
  - O catálogo continua no lugar, marcado como desenho original (ver A11).

### Recomendações

**A03 · `README.md` §6, linha 171: a função citada não existe.**
- **Afirmação:** o contato contínuo viscoelástico estaria em `resolve_continuous_contact`, em
  `solver.rs`.
- **Evidência:** a função não existe. O contato contínuo é `step_continuous_plane_contacts`, em
  `crates/nucleo_bolas/src/solver.rs`.
- **Proposta:** trocar o nome.

**A04 · `README.md`, linhas 5 a 13: a contagem de bolas está errada.**
- **Afirmação:** "sete modalidades canônicas", seguida de uma lista de 8.
- **Evidência:** a lista não tem Beisebol nem Super Ball, e `ALL_BALL_PROFILES` tem 10 bolas.
- **Formatação:** a linha 11 tem o LaTeX quebrado (`$R=10,03\text{ cm}` sem o `$` de fechamento).
- **Proposta:** escrever "dez bolas" e completar a lista, ou trocar a lista por um ponteiro para a
  §5.

**A05 · Modo `--benchmark-sorteio` sem documentação em lugar nenhum.**
- **O que o modo faz:** é o primeiro ramo de `main()` em `src/main.rs`. Roda o sorteio completo sem
  janela (carga pelos tubos, mistura e capturas) e grava `telemetry/benchmark_sorteio.json`.
- **Onde falta:** não aparece no `--help`, que o README chama de "lista oficial", na tabela "Modos e
  comandos" nem na ficha do globo.
- **Proposta:**
  - Uma linha no `--help`. É mudança de código, então não cabe no Light.
  - Uma linha na tabela do README e outra no "Como rodar" da ficha do globo.

**A06 · Caminhos `src/physics/*.rs` mortos depois da separação do núcleo em `crates/nucleo_bolas`.**
- **Onde estão os caminhos mortos:**
  - `Catálogo Geral de Fórmulas do Motor de Física.md`: 8 de 14 caminhos (`solver.rs`, `profile.rs`,
    `scene.rs`, `globe.rs`, `ball_contact.rs`, `interactor.rs`, `kinematic.rs`, `math.rs`). Os nomes
    de função citados existem.
  - As 9 fichas `Ficha técnica e auditoria no código - <bola>.md`, que citam `profile.rs` e
    `solver.rs`.
  - `Como funciona o sorteio e a aleatoriedade.md`: `ambiente.rs`, `globe.rs` e `sorteio.rs`.
  - A ADR `2026-10-26--implementos-com-atuadores-cinematicos.md`, no campo `alcance`
    (`src/physics/implements.rs`, hoje `crates/nucleo_bolas/src/implements.rs`). É dessa ADR que a
    skill gerada `consistencia-do-projeto` herda o caminho morto.
- **Fica de fora:** os `Alteraçoes feitas.md` por bola também têm caminhos antigos, mas são registro
  histórico.
- **Proposta:** substituição mecânica `src/physics/X.rs` → `crates/nucleo_bolas/src/X.rs` nos 12
  documentos, depois `node mentor.mjs gerar` para regenerar a skill.

**A07 · As fichas técnicas por bola copiam tabelas do código e já divergem.**
- **Evidência:** na ficha do futebol, a `FOOTBALL_COR_LUT` a 3,0 m/s diz 0,850, e o código diz
  0,855.
- **Âncoras instáveis:** a mesma ficha aponta por número de linha (`(L195-197)`, `(L199-201)`) em 6
  lugares.
- **Amostra que bate:** os parâmetros da ficha da bola de sorteio, que é recente, batem com o código
  (`typical_contact_time` 0,0035, `k_ref` 52 700, `rolling_resistance_base` 0,003).
- **Proposta:**
  - Onde a ficha só repete o valor, trocar a cópia por ponteiro para a constante.
  - Manter o que o código não diz: de onde veio a medição, a justificativa e a faixa da norma.
  - Trocar número de linha por nome da constante.

**A08 · A ficha do globo e o script do Blender discordam sobre o `.blend` de origem.**
- **O que a ficha diz:** o `.glb` é gerado a partir de `globo3-catraca-completo-editato-th-2.7.blend`.
- **O que o script faz:** `ferramentas/blender/preparar_globo_th.py` (`ENTRADA_PADRAO`) lê
  `...-th-2.8.1-atual.blend`. A docstring do próprio script ainda diz 2.7.
- **Problema extra:** nenhum `.blend` de `assets/sorteio/` está no git, então quem clona não
  consegue regenerar o `.glb`.
- **Proposta:**
  - A ficha aponta para `ENTRADA_PADRAO` do script em vez de nomear o arquivo.
  - Pôr ou não o `.blend` de origem no git é decisão sua, por causa do tamanho.

### Observações

**A09 · `README.md` §4, linhas 142 a 144: um parágrafo corta a tabela.** O parágrafo sobre teclas
lidas pelo caractere fica no meio da tabela de teclas. As linhas de `A`/`D` e `PgUp`/`PgDn` deixam
de ser tabela e aparecem como texto com barras. Mover o parágrafo para depois da tabela. De
passagem: `F9` também oculta o HUD (`src/main.rs`), e a tabela não diz.

**A10 · `0_Indice.md`, linhas 18 e 19: as marcações de progresso contradizem o código.** Softbol
está marcado `[x]` com "(nao feito)", e Vôlei de Praia `[x]` com "(Perdido)". As duas linhas
dizem "integradas na Parte III", mas o código não tem essas bolas. Proposta: desmarcar e escrever
"não implementada; só desenho na Parte III".

**A11 · Desenho de outubro dentro de "DOC IMPLEMENTADO".**
- **Os documentos:**
  - Parte I (149 linhas);
  - Parte III (990 linhas; `f32`, 11 bolas, 22 menções a Softbol);
  - Parte 4 (1973 linhas; cita `docs/otimizacao_*.md` na raiz, que hoje estão em
    `1 - Principios...`);
  - o Catálogo das 11 Bolas.
- **O problema:** todos são de 19/10 e anteriores ao código. O nome da pasta promete "implementado".
- **O que este achado não reabre:** o nome da pasta raiz, que você aprovou na TASK-DOC-006.
- **Proposta:** um cabeçalho de uma linha em cada um, "Desenho original (out/2026); o código é a
  fonte, ver `profile.rs` / `solver.rs`", ou uma subpasta `desenho-original/`. Nada se apaga.

**A12 · Arquivos que não são documentação vigente.**
- **`1 - Principios.../dicas_codigo.md` (1209 linhas).** Começa com o frontmatter da skill
  `bevy-articulated-mechanics` e é o texto de origem dela. A skill vive hoje em
  `docs-mentor/skills/`, com 79 linhas. O `dicas_codigo-parecer.md` cita esse arquivo por número de
  linha.
- **`docs/arquivo-extenso-backup-nao-leia.md` (458 KB).** Backup versionado dentro de `docs/`. O
  histórico do git já guarda esse conteúdo.
- **`docs/.obsidian/`.** Configuração pessoal do editor, versionada.
- **Proposta:** mover `dicas_codigo.md` e o parecer para a pesquisa ou para os rascunhos. O backup e
  o `.obsidian` podem sair do git: o backup pelo histórico, e o `.obsidian` pelo `.gitignore`.
  Decisão sua.

## Lacunas

Só uma lacuna cara de derivar: **A05** (`--benchmark-sorteio`).

As 14 flags de conferência do sorteio que a ficha não lista (`--sem-hud`, `--tema`, `--preset`,
`--led` e outras) não contam como lacuna. Estão todas em um único bloco de `src/sorteio/mod.rs`, a
ficha já aponta para lá e um `grep` resolve. Basta a ficha dizer "lista parcial".

A sala principal sem ficha própria também não é lacuna: o README §4 cobre, e ficou assim de
propósito na TASK-DOC-006.

## Destino sugerido (agrupado; você decide)

| Grupo | Achados | Cerimônia |
|---|---|---|
| Correções pontuais de texto | A01, A03, A04, A09, A10 e o novo destino do mapa em A02 | Light (documentação isolada sem mudar regra) |
| `--benchmark-sorteio` no `--help` e na documentação | A05 | Standard pequena, porque toca código |
| Caminhos mortos e âncoras por linha | A06 e a parte de âncoras de A07 | Standard pequena, mecânica |
| Decisões de organização | A07 (cópia → ponteiro), A08 (`.blend` no git), A11, A12 | precisam do seu sim antes de virar trabalho |

## Cobertura

- **Conferido por inteiro:**
  - `README.md`: todas as flags contra `src/main.rs`, todas as teclas contra o sistema de teclado,
    os identificadores da §3 e da §6 e os valores da §5 contra `profile.rs`;
  - `docs-mentor/referencias.json`: as 10 entradas e os destinos;
  - a ficha `Globo de sorteio.md`;
  - o `0_Indice.md`.
- **Conferido por script:** os caminhos de código citados nos 49 documentos de `DOC IMPLEMENTADO -
  SINTEZE`, nos padrões de stack e nas skills. Nos padrões de stack, nenhum caminho morto.
- **Amostrado:**
  - ficha técnica do futebol (LUT de COR);
  - ficha técnica da bola de sorteio (parâmetros);
  - Catálogo de Fórmulas: 45 nomes citados, todos existem (`overstep_fraction` é da API do Bevy);
  - Catálogo das 11 Bolas (cabeçalho, tipos e LUT do futebol);
  - cabeçalhos de Parte I, III e 4 e do `dicas_codigo.md`.
- **Não reconferido:** as fichas de modo falta, desafio, carrinho e biomecânica. A TASK-DOC-006 as
  conferiu em 06/12, e o código não mudou desde então.
- **Fora, por serem históricos por natureza:**
  - `docs/Pesquisas/` (337 arquivos de pesquisa datada);
  - `docs-mentor/rascunhos/`;
  - os estudos humanos;
  - os `Alteraçoes feitas.md`.
- **Não examinado:** o conteúdo físico das sínteses por bola (`N - Bola X.md`, de 200 a 930 linhas
  cada). São sínteses de pesquisa, e só os caminhos de código delas foram conferidos.

## Destino

**Tarefa: TASK-DOC-007.**

O mantenedor decidiu:

- o README da raiz é visão geral, sem mapa de teclas;
- cada modo tem uma ficha com as suas teclas;
- a regra fica numa ADR, a ADR-009;
- o README ganha um diagrama da estrutura da documentação, que não existia;
- os demais achados podem ser aplicados.

Na TASK-DOC-007 entraram A01 a A12, com quatro ressalvas:

- **A01, A03 e A09:** o conteúdo da sala saiu do README e foi corrigido na ficha
  `Modos/Sala de bolas.md`.
- **A08:** o `.blend` de origem continua fora do git.
- **A12:** o backup e o `docs/.obsidian/` saíram do git, mas continuam no disco.
- **A06:** a correção também pegou mais duas ADRs com caminho morto: `globo-com-fronteiras-cinematicas`
  e `contato-entre-bolas-no-passo-de-cena`.
