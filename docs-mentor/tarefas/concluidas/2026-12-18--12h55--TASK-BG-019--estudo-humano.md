# TASK-BG-019 · O --help lista todas as flags que o app aceita, de um catálogo único conferido por teste

Origem: achado D01 da revisão de documentação de 18/12/26 (sobre o `main` em `dd17203`), feita na sessão e
apresentada no chat; os achados D02 a D04 foram corrigidos no commit `d250fe3`.

## Plano técnico

**Problema.** O `README.md` ("Modos e comandos") diz que a lista oficial de flags é a do `cargo run -- --help`.
O `--help` era escrito à mão em `src/main.rs` e omitia cerca de 25 flags que o app lê: quase todas as do
`--sorteio` (`src/sorteio/mod.rs`, `run`, e `src/sorteio/multi_globo.rs`, `Arranjo::da_linha_de_comando`).
Dezessete delas não apareciam em documento nenhum, entre elas `--sem-estudio`, a saída decidida para quando os
globos passam do que cabe no estúdio.

**Alternativas.**

| Prática | Pega o caso? | Custo |
|---|---|---|
| `clap` (derive): gera o `--help` das definições | Sim, por construção | Reescreve o parse à mão em três arquivos (valor opcional em `--reproduzir`, dois posicionais em `--foco`, apelidos das bolas); dependência nova; risco de mudar a linha de comando dos roteiros do benchmark |
| `println!` à mão | Hoje sim | Foi assim que divergiu: nada avisa a próxima flag esquecida |
| **Catálogo único + teste que varre o código** (padrão de `src/sorteio/atalhos.rs`) | Sim: o teste falha quando entra flag sem documentação | Um módulo de dados e dois testes; o parse não muda |

**Escolhida: catálogo + teste.**

**Mudança por arquivo.**

- `[NEW] src/ajuda.rs`: `CATALOGO_FLAGS` (grupos: modos, bola da sala, medidas sem janela, flags do `--sorteio`
  e do `--benchmark-engines`, flags só do `--sorteio`), cada `Flag` com nomes e apelidos, argumentos e descrição;
  `texto_da_ajuda()` gera o texto. Testes:
  - `catalogo_cobre_todas_as_flags_lidas`: todo literal `"--nome"` de `main.rs`, `sorteio/mod.rs`,
    `sorteio/multi_globo.rs` e `sorteio/benchmark.rs` está no catálogo. Exceção comentada: `--version`, passado
    ao `node` em `benchmark.rs`;
  - `catalogo_sem_flag_fantasma_nem_repetida`: nenhum nome do catálogo deixou de ser lido, nenhum se repete, e o
    próprio `--help` está lá.
- `[MODIFY] src/main.rs`: `mod ajuda;` e o bloco do `--help` imprime `ajuda::texto_da_ajuda()`; o bloco de atalhos
  da sala continua, com título que aponta o painel `[K]` do sorteio.
- `[MODIFY] .../10 - Bola de Sorteio/Modos/Globo de sorteio.md`: uma linha aponta o `--help` e `src/ajuda.rs`
  em vez de copiar a lista (DIR-ADR-009-04), como a ficha já faz com os atalhos.

**Proporcionalidade.** Pediram documentar as flags; o catálogo tem o tamanho do de atalhos, e só o teste impede a
próxima divergência. O parse e o comportamento dos modos não mudam.

## Decisoes tomadas

- **Varredura textual de literais `"--nome"`**, como a de `KeyCode::` no catálogo de atalhos. Todas as flags hoje
  são lidas por literal; uma montada em tempo de execução escaparia, e o comentário de `FONTES_COM_FLAGS` diz que
  arquivo novo que leia flags entra na lista.
- **Cada descrição conferida no ponto que lê a flag.** Quatro textos do primeiro rascunho estavam errados e foram
  corrigidos antes do gate: anel e arco só a partir de 3 globos (`MIN_GLOBOS_ARRANJO`); sem estúdio fica o chão com
  a luz direcional (não "sem palco"); `--sem-hud` esconde toda a interface (`ocultar_toda_ui`, volta com `H` ou
  `F10`); `--semente` soma 1009 a cada sorteio seguinte, inclusive o reinício, não a cada globo.
- **Texto do `--help` sem acentos**, como o anterior (saída de terminal; o resto do app imprime assim).

## O que nao foi feito, e por que

- O parser não mudou (nem `clap`): fora do tamanho do problema.
- As flags de `--biomecanica` aceitam prefixo (`starts_with("--biomecanica")`); o catálogo registra só a forma
  usada.
- O README não ganhou a lista: ele já aponta o `--help` (DIR-ADR-009-01).

## Testes de descoberta

- Primeira execução, com catálogo vazio: o teste listou as 60 flags lidas no código, confirmando que a varredura
  enxerga as três fontes.

## Aprendizados

- O `"--preset="` (forma com igual) não fecha aspas logo depois do nome e não entra na varredura; a flag está no
  catálogo pelo literal `"--preset"`, e a descrição cita a forma com igual.

## Roteiro Sugerido de Validacao Manual (Usuario)

```bash
cargo run --release -- --help
```

Ler as seções "COM --sorteio E --benchmark-engines" e "SO COM --sorteio" e conferir se as descrições batem com o
que você espera de cada flag (por exemplo, abrir com `--sorteio --globos 3 --arranjo anel --sem-estudio`).

## Desfecho e Validacao Real

**Comportamento observado.**

- Antes: `catalogo_cobre_todas_as_flags_lidas` falhou listando 60 flags; `catalogo_sem_flag_fantasma_nem_repetida`
  falhou porque o `--help` não estava no catálogo.
- Depois: os dois passam. `cargo run --release -- --help` mostra as flags em 5 grupos, com argumentos, e os atalhos
  da sala no fim (saída conferida na sessão).
- Mutação: com um apelido inventado (`--inexistente`) no catálogo, o teste de fantasma falhou nomeando-o; desfeita
  a mutação, passou.

**Armadilhas de ambiente.** Nenhuma.

**Gates.** `tipos`, `lint` e `testes` APROVADOS pela `task gate` (111 + 6 + 185 testes, 0 falhas); o log do `lint`
mostra `Checking sala_bolas`. `determinismo` e `build` não rodados: núcleo não mudou, e o `tipos` compila o binário.
