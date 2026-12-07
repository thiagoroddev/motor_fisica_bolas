# TASK-DOC-007 · Regra de documentacao em ADR: README como visao geral, ficha por modo com as teclas, diagrama da documentacao e correcoes da revisao de 07/12

<!-- mentor:plano:inicio -->
## Plano (Portao 1)

Pedido: cada modo tem teclas diferentes, entao o README da raiz nao tem mapa de teclas; cada modo
tem seu `.md` informativo, e isso vira padrao do projeto, registrado em ADR. O README e a visao
geral: quantas e quais bolas e modos, e o comando de cada. Um diagrama da estrutura da
documentacao, se ainda nao existe. Aplicar o restante dos achados da revisao de 07/12
(`docs-mentor/rascunhos/analises/2026-12-07--revisao-de-documentacao.md`).

Ja existe: o mapa por pergunta (`docs-mentor/referencias.md`, 10 documentos). Nao existe: diagrama
da estrutura. Problema canonico: documentation drift (docs-as-code); a divisao pedida e a do
Diataxis (porta de entrada + uma referencia por funcionalidade), usada como fundamento da ADR.

Arquivo por arquivo:
- `docs-mentor/decisoes/2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto.md` - novo, com
  diretrizes: README visao geral; ficha por modo com as teclas (modo de varias bolas em
  `2 — Sinteze.../Modos/`); diagrama mantido ao criar pasta ou tipo de documento; valor copiado do
  codigo aponta a constante e, em divergencia, vale o codigo; desenho anterior ao codigo marcado.
- `.../2 — Sinteze Detalhada por Modalidade/Modos/Sala de bolas.md` - novo: recebe do README o mapa
  de teclas (§4, conferido contra `src/main.rs`, `F9` incluido), quedas altas (§2, `[8]` no lugar de
  `[C]`), diagnostico F1-F6 (§3), onde editar valores (§6, `step_continuous_plane_contacts`) e
  calibracao sem janela e telemetria (§7).
- `README.md` - visao geral: o que e; as 10 bolas (lista corrigida; comparativo §5 mantido); tabela
  Modos e comandos com a sala apontando a ficha e a linha do `--benchmark-sorteio`; testes; onde
  fica o codigo; secao Documentacao com diagrama Mermaid das pastas e link para o mapa.
- `src/main.rs` - `--help` ganha a linha do `--benchmark-sorteio` (so `println!`).
- Ficha `Globo de sorteio.md` - `--benchmark-sorteio`; `.blend` pelo `ENTRADA_PADRAO` do script;
  flags como lista parcial. `ferramentas/blender/preparar_globo_th.py` - docstring sem "th-2.7".
- `0_Indice.md` - Softbol e Volei de Praia como nao implementadas; Sala de bolas na tabela de modos.
- `docs-mentor/referencias.json` e vista - MAPA-CATALOGO-BOLAS aponta `profile.rs`; MAPA-README
  com pergunta de visao geral; novas MAPA-MODO-SALA e MAPA-ESTRUTURA-DOCS.
- 12 documentos com `src/physics/` morto (9 fichas tecnicas, Catalogo de Formulas, Como funciona o
  sorteio, alcance da ADR de implementos) - troca para `crates/nucleo_bolas/src/`.
- 9 fichas tecnicas - ancora por linha vira constante; LUTs conferidas e corrigidas contra
  `profile.rs`, com linha de fonte.
- Parte I, Parte III, Catalogo das 11 Bolas e Parte 4 - cabecalho "desenho original de out/2026; o
  codigo e a fonte"; Parte 4 com o caminho atual dos docs de otimizacao.
- `dicas_codigo.md` e `dicas_codigo-parecer.md` - `git mv` para `docs/Pesquisas/pesquisas-iniciais-racunhos/`.
- `docs/arquivo-extenso-backup-nao-leia.md` e `docs/.obsidian/` - `git rm --cached` (ficam no
  disco) e `.gitignore`.
- Skill `ball-lifecycle-engineer` (Passo 4 cita a ADR-009), copias por `gerar`; `AGENTS.md` (Onde
  esta a documentacao); relatorio da revisao com o Destino.

Fora: o `.blend` de origem do globo segue fora do git (tamanho), salvo decisao do humano; catalogo
de atalhos testado para a sala principal fica como recomendacao na ADR (mudanca de codigo).

Criterios: (1) README sem teclas nem guia de modo, links da tabela abrem; (2) teclas da ficha da
sala = teclas de `src/main.rs`; (3) ADR-009 aceita pelo `verificar`; (4) pastas do diagrama
existem; (5) `--help` com `--benchmark-sorteio` e flags da tabela no `--help`; (6) nenhum
`src/physics/` morto nos vigentes e nenhuma ancora por linha nas fichas tecnicas; (7) LUTs das
fichas = `profile.rs`.

Proporcionalidade: 2 arquivos novos (ADR e ficha da sala); o diagrama vai no README, sem documento
novo; o resto e edicao dos existentes.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Ficha da sala em `2 — Sinteze Detalhada por Modalidade/Modos/`.** A sala usa as 10 bolas, entao
  nao pertence a pasta de uma bola; a ADR-009 (DIR-ADR-009-02) registra o lugar do modo de varias bolas.
- **Teclas conferidas contra o codigo antes de mover.** Alem do `[C]`/`[8]` (A01), o README tinha
  `J`/`L` e `U`/`O` com o sentido invertido (J e U diminuem), so 7 dos 10 modos de interacao do `TAB`,
  e nao citava `F9` (HUD) nem o `Z` zerando a excentricidade. A ficha segue o codigo.
- **Correcao de uma regra minha.** Escrevi que a camera lenta nao muda o passo; na sala ela muda
  (`step_physics_fixed` multiplica o `dt` por `time_scale`). A ficha diz isso e aponta a diferenca
  para o globo (TASK-BG-005).
- **LUTs: o codigo vence.** Divergiam a `FOOTBALL_COR_LUT` (3,0 e 6,26 m/s) e as duas tabelas do
  futsal (COR com um ponto de 14 m/s que nao existe e valores antigos; CD com outras velocidades).
  As tabelas foram reescritas com os valores de `profile.rs`, e a altura de rebote das linhas
  mudadas foi recalculada por e^2 * v^2 / 2g (sem ar), formula agora escrita acima da tabela.
- **Diagrama no README, no nivel de pasta**, com o mapa por pergunta para o nivel de arquivo.
- Mais duas ADRs tinham caminho `src/physics/` morto (globo e contato entre bolas) e foram corrigidas
  junto, porque alimentam a skill `consistencia-do-projeto`.

## O que nao foi feito, e por que
- O `.blend` de origem do globo segue fora do git (tamanho); a ficha aponta o `ENTRADA_PADRAO` do script.
- Catalogo de atalhos testado para a sala (como `src/sorteio/atalhos.rs`): mudanca de codigo; fica
  como caminho preferido na ADR-009.
- A coluna "altura de rebote teorica" das demais fichas tecnicas nao foi recalculada: so as linhas
  cujo COR mudou. Ha valores antigos inconsistentes com e^2*h nessa coluna (ex.: futebol a 12 m/s).
- Conteudo fisico das sinteses por bola (`N - Bola X.md`) nao foi revisado; so caminhos.

## Testes de descoberta
Nenhum teste do produto. O conferidor de LUTs nao lia linhas com `($29\text{ km/h}$)` e acusou falsa
falta no CD de futebol, basquete e ping-pong; corrigido antes de valer como evidencia. Tres CD por
Reynolds (golfe, tenis, sorteio) usam `40_000.0` e foram conferidos a mao: batem.

## Aprendizados
- A troca de pasta do nucleo (E1) deixou 117 caminhos mortos em 13 arquivos (12 documentos e a ADR de implementos), mais 2 ADRs achadas depois; mover codigo
  pede um `grep` do caminho antigo em `docs/` e `docs-mentor/decisoes/` na mesma tarefa.
- Substituicao por regex dentro de tabela markdown: `index("---")` casa o separador `| :--- |`; usar
  o marcador de linha inteira.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Abrir o `README.md` no GitHub: conferir a tabela das 10 bolas, os 6 modos e o diagrama Mermaid.
2. Clicar em "Sala de bolas" na tabela e, com `cargo run`, testar `C` (camera lenta), `8` (camera
   seguindo) e `J`/`L` (sidespin).
3. `cargo run -- --help`: ver a linha do `--benchmark-sorteio`.

## Desfecho e Validacao Real
- ADR-009 com 5 diretrizes; ficha `Modos/Sala de bolas.md` com 33 linhas de teclas conferidas contra
  `src/main.rs`; README de 206 para 118 linhas, so visao geral, com as 10 bolas, os 6 modos, os
  comandos sem janela e o diagrama Mermaid das pastas; `--help` com `--benchmark-sorteio`; mapa com
  12 entradas (MAPA-MODO-SALA e MAPA-ESTRUTURA-DOCS novas, MAPA-CATALOGO-BOLAS em `profile.rs`).
- Criterios por script (`task criterio`): README sem teclas e 11 linhas de comando com ficha; 58
  KeyCode e 5 caracteres de `src/main.rs` presentes na ficha, nenhuma tecla da ficha fora do codigo;
  18 pastas do diagrama existem; 23 flags da tabela no `--help`; 0 caminhos `.rs` mortos em 65
  documentos vigentes e 0 ancoras por linha; 17 LUTs conferidas por script + 3 a mao, todas iguais
  ao codigo.
- `cargo run -- --help` compilou e mostra a linha nova. Gate de tipos rodado pelo `task gate`
  (resultado no JSON da tarefa). Lint, testes e build completos nao rodados: a unica mudanca de
  codigo e um `println!` no `--help`, e o perfil e prototipo (gates aconselhados).
- `docs/arquivo-extenso-backup-nao-leia.md` e `docs/.obsidian/` sairam do indice e continuam no
  disco; `.gitignore` atualizado. Validacao manual: roteiro acima, sem bloqueio (prototipo).


Exclusao explicita de entradas locais no fechamento: 36 artefato(s) local(is) nao rastreado(s) fora da tarefa e do commit: Arquivos .blend, .blend1 e .glb de trabalho do mantenedor em assets/sorteio, modelados no Blender antes desta tarefa; nao sao desta tarefa e ficam fora do commit
