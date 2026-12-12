# TASK-DOC-010 · README indica o alvo wasm32 e o Node exigidos pelos gates

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A09. Cerimônia Standard, perfil compacto. Só documentação: direto na `main`.

### Problema

O bloco "Testes e build" do `README.md` lista `cargo test --workspace` e `cargo check --workspace`. O gate `tipos` também compila o núcleo para `wasm32-unknown-unknown`, e o gate `determinismo` pede esse alvo e Node 18+ (cabeçalho de `ferramentas/determinismo/comparar_alvos.mjs`). Quem chega roda os gates e eles falham sem dizer o preparo (`rustup target add wasm32-unknown-unknown`).

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Uma linha de preparo no bloco e um parágrafo que aponta os comandos dos gates e o `rust.md`, citando o Node 18+ | Sim; os comandos continuam numa fonte só | Uma linha e um parágrafo |
| B | Copiar os cinco comandos dos gates para o README | Sim hoje | Duplica o `contexto.json` e diverge na primeira mudança |
| C | Só o ponteiro | Parcial: quem só lê o README não vê o preparo | Menor |

### O que muda (opção A)

- Primeira linha do bloco:

  ```bash
  rustup target add wasm32-unknown-unknown   # uma vez: os gates compilam o núcleo também para a web
  ```

- Logo depois do bloco:

  > Os comandos completos de cada gate ficam em `docs-mentor/contexto.json` (`gates`); o gate `determinismo` também pede Node 18 ou mais novo. O alvo wasm32 do núcleo está explicado em `docs-mentor/padroes-de-stack/rust.md`.

### Critérios de aceite

1. O README mostra o preparo do wasm32 e o Node 18+ antes de rodar os gates.
2. O README aponta para o `contexto.json` e o `rust.md` em vez de copiar os comandos dos gates.
3. Os pré-requisitos batem com o gate `tipos` e com o cabeçalho do `comparar_alvos.mjs`.

### Proporcionalidade

Pediram que o README avise do alvo wasm32 e do Node; proponho uma linha de preparo e um parágrafo de ponteiros, sem copiar os comandos dos gates.

### Decisões, reuso e avaliação

- **DIR-ADR-009-02:** o README continua visão geral e comandos; o detalhe fica no padrão de stack e no contexto. **Reuso:** `rust.md` e `contexto.json`. **Avaliação:** P/P, baixa.
- **Validação:** leitura do diff contra o código e `mentor verificar` (links); gates do produto não se aplicam.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor com o texto proposto, sem mudança.

## O que nao foi feito, e por que
- Copiar os comandos dos gates (B): descartado; a fonte continua sendo o `contexto.json`.

## Testes de descoberta
Nenhum.

## Aprendizados
Nada novo.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: só o README muda.

## Desfecho e Validacao Real

Entregue: o bloco "Testes e build" do `README.md` começa com `rustup target add wasm32-unknown-unknown`, e um parágrafo aponta os comandos dos gates (`contexto.json`), o Node 18+ do gate `determinismo` e o `rust.md`. Conferido contra o gate `tipos` (`--target wasm32-unknown-unknown`) e o cabeçalho de `ferramentas/determinismo/comparar_alvos.mjs`. Gates do produto não se aplicam (só documentação); `mentor verificar` aprovado.

Validação manual: não se aplica (só documentação).

```json mentor:memoria
{
  "resultado": "O README avisa o preparo do alvo wasm32 e o Node 18+ dos gates, apontando para contexto.json e rust.md sem copiar os comandos.",
  "aprendizados": [],
  "limites_conhecidos": []
}
```
