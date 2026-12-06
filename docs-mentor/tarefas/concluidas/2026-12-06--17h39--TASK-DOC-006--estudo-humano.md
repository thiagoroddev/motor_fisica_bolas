# TASK-DOC-006 · Fichas de modo na pasta da bola de origem, tabela de modos no README e mapa da documentacao

<!-- mentor:plano:inicio -->
## Plano aprovado (Portao 1)

Pedido: dar uma geral na documentacao; comandos de todos os modos no README; sistemas do jogo
documentados, atualizados e organizados para a IA achar as coisas sem gastar tokens. Correcao do
humano: a organizacao por bola em `docs/DOC IMPLEMENTADO - SINTEZE` ja e boa; faltava registrar a
doc completa de cada modo na pasta da bola de onde ele nasce.

Problema canonico: espalhamento de documentacao (documentation sprawl); uma fonte da verdade por
assunto. Direcao aprovada: cada pasta com um dono (`docs/` = produto, `docs-mentor/` = processo) e
um mapa unico (`docs-mentor/referencias.json`, titulo = pergunta que o documento responde), sem
copiar nem mover documentacao entre as pastas. O nucleo continua no `AGENTS.md` (o ponteiro para
arquivo separado ja falhou no Codex e no Antigravity ate a 0.13.0, `instalar.mjs:317`).

Mapa modo -> bola (conferido no codigo: todos usam `CANONICAL_FOOTBALL` em `src/<modo>/`, exceto o
sorteio): `--falta`, `--desafio`, `--carrinho`, `--biomecanica` nascem da bola 1 (futebol de
campo); `--sorteio` nasce da bola 10 (bola de sorteio); a sala principal (`cargo run`) e de todas e
fica no README.

Arquivo por arquivo:
- `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Cobranca de falta com chuteira.md` - novo, montado de `src/falta/`
- `.../1- Bola de Futebol de Campo/Modos/Desafio da falta.md` - novo, movido do README §4.2
- `.../1- Bola de Futebol de Campo/Modos/Bancada do carrinho RC.md` - novo, movido do README §4.1
- `.../1- Bola de Futebol de Campo/Modos/Laboratorio biomecanico.md` - novo, montado de `src/biomecanica/`
- `.../10 - Bola de Sorteio/Modos/Globo de sorteio.md` - novo (ver decisao abaixo)
- `README.md` - secao "Modos e comandos" a partir do `--help`; §1 sem o bloco do globo; §4.1/§4.2 viram link; caminho antigo da raiz corrigido
- `.../0_Indice.md` - secao "Modos de jogo por bola"
- `docs-mentor/skills/ball-lifecycle-engineer/SKILL.md` - Passo 4 (ficha de modo) e linha 7 no inventario; copias por `gerar`
- `docs-mentor/referencias.json` e vista `referencias.md` - mapa com 10 entradas
- `AGENTS.md` - fora do bloco do nucleo: secao "Onde esta a documentacao" e regra do modo novo no item 6

Modelo da ficha (so o que poupa leitura de codigo): cabecalho com bola de origem, codigo e tarefas;
como rodar; o que e; controles; regras que nao podem quebrar e hipoteses sem medicao; onde
aprofundar. Parametros da bola nao sao copiados (ADR de organizacao das pesquisas por modo).

Criterios: (1) os 5 modos do `--help` tem ficha na bola de origem; (2) flags da tabela existem no
`--help` e links abrem; (3) frases-chave do conteudo movido estao nas fichas; (4) skill com o passo
novo, copias iguais a fonte, `verificar` APROVADO.

Proporcionalidade: nenhuma skill, formato ou pasta raiz nova; a maior parte do conteudo e movida.
Onda 2 (pacote mentor-agent, outra sessao): revisao de documentacao como etapa da revisao geral,
skill canonica `revisao-de-documentacao`, regra de dono das pastas e mapa como vista gerada.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Ficha do sorteio escrita a partir do codigo, nao movida.** O bloco do globo no README (TASK-RF-031,
  "em desenvolvimento") estava desatualizado: as teclas dele (`1`/`2` e `3`/`4` para rpm, `F2`/`F`
  macro, `X` para HUD) nao batem com o catalogo atual em `src/sorteio/atalhos.rs`. Mover texto que o
  codigo contradiz violaria a lei 3. A ficha aponta para o painel `K` e para `atalhos.rs`, que um
  teste mantem igual ao codigo, em vez de copiar a lista; os trechos ainda validos (pecas, flags de
  conferencia, benchmarks, preparo no Blender) foram conferidos e mantidos.
- Desafio e carrinho foram movidos sem reescrita, depois de conferir as teclas contra `src/desafio/`
  e `src/carrinho/` (o `-`/`+` do carrinho vem dos sistemas compartilhados do simulador principal).
  Unica edicao: "as teclas da secao 4" virou "o mapa de teclas do `README.md` (§4)".
- Links com espaco, acento e travessao usam destino entre `<>` (CommonMark), conferidos por script.

## O que nao foi feito, e por que
- A vista gerada `docs-mentor/referencias.md` sai com links sem `<>` e com crase quebrando o codigo
  em linha; e defeito do gerador do pacote, anotado em `melhorias-do-pacote.md` para a Onda 2. Os
  caminhos seguem legiveis para a IA.
- Renomear `DOC IMPLEMENTADO - SINTEZE` e as fichas por bola: fora do escopo, o humano aprovou a
  organizacao atual.

## Testes de descoberta
Nenhuma borda virou teste do produto. O script de conferencia pegou dois falsos positivos dele
mesmo (`--runtime` vindo de ancora e `--help`, que nao se lista) e foi corrigido.

## Aprendizados
- Documento que repete o codigo envelhece calado: o README ja tinha teclas erradas do sorteio e o
  caminho da raiz de outra maquina. Onde o codigo ja tem catalogo testado (`atalhos.rs`), apontar
  para ele e melhor que copiar.
- Os 4 modos de futebol nao tinham ficha juntos em lugar nenhum; `--falta` e `--biomecanica` nem
  apareciam no README.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Abrir o `README.md` no GitHub ou no editor e clicar nos links da tabela "Modos e comandos".
2. Rodar um comando da tabela, por exemplo `cargo run -- --falta`, e conferir duas teclas da ficha.
3. Abrir `docs-mentor/referencias.md` e ver se as perguntas do mapa batem com o que voce procuraria.

## Desfecho e Validacao Real
- 5 fichas criadas em `<bola>/Modos/`; README com tabela de 11 linhas; indice com a secao de modos;
  skill com o Passo 4; mapa com 10 entradas; `AGENTS.md` com a secao "Onde esta a documentacao".
- Conferencia (`conferir_docs.py`, registrada com `task criterio` 0 a 2): 5 fichas batem com os 5
  modos do `--help`; 22 flags da tabela existem no binario; 15 links abrem; 14 frases-chave do
  conteudo movido presentes; todos os caminhos de codigo citados existem. APROVADO.
- `node mentor.mjs gerar`: copias `.claude/` e `.agents/` da skill iguais a fonte.
- Nenhum arquivo de `src/` ou `crates/` mudou; gates de produto nao executados nesta tarefa de
  documentacao.

```json mentor:memoria
{
  "resultado": "Cada modo com flag tem ficha na subpasta Modos/ da bola de origem; README com tabela Modos e comandos tirada do --help; mapa da documentacao em docs-mentor/referencias.json; skill ball-lifecycle-engineer com o passo da ficha de modo.",
  "aprendizados": [
    "Bloco do globo no README estava desatualizado frente a src/sorteio/atalhos.rs; ficha aponta para o catalogo testado em vez de copiar teclas.",
    "Links com espaco e travessao precisam de destino entre <>; a vista referencias.md do pacote nao faz isso."
  ],
  "limites_conhecidos": [
    "Tabela do README repete o --help e pode envelhecer; a revisao de documentacao da Onda 2 e quem confere.",
    "Sala principal nao tem ficha propria; fica no README (§4)."
  ]
}
```
