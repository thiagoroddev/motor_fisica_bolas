# TASK-CHORE-008 · Caminhos de habilidades e RNF da revisão de task apontam para crates/nucleo_bolas

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A03 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`). Cerimônia Standard, perfil compacto. Só configuração do mentor, sem código do produto: roda direto na `main`.

### Problema

`docs-mentor/contexto.json → revisao_de_task` diz ao `task revisar` quais habilidades carregar e quando mostrar o RNF-1, pelos arquivos que a tarefa tocou. Desde a TASK-REF-002 o núcleo está em `crates/nucleo_bolas/src/`, mas os caminhos continuam em `src/physics/`. Conferido com `git ls-files`:

| Entrada | Caminho atual | Arquivos que casam |
|---|---|---|
| RNF-1 | `src/physics/**/*.rs` | 4 (só o que ficou no app) |
| bevy-ball-physics | `src/physics/solver.rs`, `profile.rs` | 0 |
| bevy-ball-physics | `src/physics/mod.rs` | 1 (hoje só reexporta o núcleo) |
| bevy-articulated-mechanics | `src/physics/interactor.rs`, `kinematics.rs` | 0 (e o arquivo é `kinematic.rs`) |
| ball-lifecycle-engineer | `src/physics/profile.rs` | 0 |

Efeito: uma tarefa que mexe no solver, no contato ou no globo passa pela revisão de task sem a habilidade de física e sem o RNF-1 (§6, item 5).

**Nome canônico:** configuração desatualizada depois de mover código.

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Trocar os caminhos das quatro entradas pelos reais, alinhados aos gatilhos do `AGENTS.md` | Sim | Um bloco do `contexto.json` |
| B | Glob largo `crates/nucleo_bolas/src/**/*.rs` para as duas habilidades de física | Sim, e cobre arquivo novo | Carrega mecânica articular ao tocar `semente.rs` ou `sorteio.rs`; diverge do `AGENTS.md` |
| C | Além de A, o `mentor verificar` acusar caminho que não casa com nada | Evita a próxima vez | Mudança no próprio mentor, outro escopo |

### O que muda (opção A), só em `docs-mentor/contexto.json → revisao_de_task`

- **RNF-1:** `crates/nucleo_bolas/src/**/*.rs` e `src/physics/**/*.rs` (a calibração headless continua em `src/physics/ai_calibration.rs`).
- **bevy-ball-physics:** `crates/nucleo_bolas/src/solver.rs`, `profile.rs` e `lib.rs`, como no `AGENTS.md`.
- **bevy-articulated-mechanics:** `crates/nucleo_bolas/src/interactor.rs` e `kinematic.rs`.
- **ball-lifecycle-engineer:** `crates/nucleo_bolas/src/profile.rs` no lugar de `src/physics/profile.rs`; o resto da entrada fica.

### Critérios de aceite

1. Todo caminho trocado casa com pelo menos um arquivo rastreado (`git ls-files ':(glob)…'`).
2. Os caminhos batem com os gatilhos do `AGENTS.md`.
3. `mentor verificar` aprovado.

### Discordância e riscos

- **Fora do escopo da A03, para decisão:** dois gatilhos também não casam com nada hoje.
  - `physics-test-validator → tests/**/*.rs`: o projeto não tem pasta `tests/`; os testes ficam dentro dos módulos e na crate `determinismo`.
  - `bevy-procedural-shaders → *.wgsl`: não há shader WGSL no projeto. Esse é gatilho para arquivo futuro e está certo.
- Sem riscos: nenhum código, nenhum gate.

### Proporcionalidade

Pediram corrigir os caminhos que a revisão de task usa; proponho trocar os caminhos de quatro entradas de um bloco do `contexto.json`, nada além.

### Decisões, reuso e avaliação

- **DIR-ADR-008-01:** não se aplica; os caminhos passam a apontar para o crate que a ADR-008 criou.
- **Reuso:** os gatilhos já corretos do `AGENTS.md`.
- **Avaliação:** P/P, complexidade baixa.
- **Validação:** `git ls-files` por glob e `mentor verificar`. Gates do produto não se aplicam (nada compila diferente).
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor: os caminhos das quatro entradas passam a ser os reais, iguais aos gatilhos do `AGENTS.md`.
- `src/physics/mod.rs` saiu de `bevy-ball-physics`: hoje ele só reexporta o núcleo, e o gatilho do `AGENTS.md` é `lib.rs`.
- RNF-1 mantém `src/physics/**/*.rs` além do núcleo, porque a calibração headless (`ai_calibration.rs`) ficou no app.
- A edição foi feita pela estrutura JSON (carregar e regravar com indentação 2); o diff conferido mostra só as linhas dos caminhos e as contagens geradas.

## O que nao foi feito, e por que
- Gatilho `tests/**/*.rs` de `physics-test-validator`, que não casa com nada (os testes ficam dentro dos módulos e na crate `determinismo`): fora da A03, apresentado ao mantenedor para decisão própria.
- Gatilho `*.wgsl` de `bevy-procedural-shaders`: espera o primeiro shader e está certo.
- O `mentor verificar` acusar caminho que não casa com nenhum arquivo (opção C): mudança no próprio mentor, outro escopo.

## Testes de descoberta
Nenhum.

## Aprendizados
- Mover código sem atualizar os caminhos da revisão de task desliga a salvaguarda em silêncio: o `task revisar` continua rodando, só não acha mais a área. `git ls-files ':(glob)<caminho>'` mostra na hora o que casa.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: a mudança é só na configuração da revisão de task.

## Desfecho e Validacao Real

Entregue: `docs-mentor/contexto.json → revisao_de_task` com os caminhos do núcleo em `crates/nucleo_bolas/src/`. Conferido com `git ls-files ':(glob)…'`: todo caminho das quatro entradas casa com arquivo rastreado (o RNF-1 com 18 do núcleo e 4 de `src/physics/`; cada arquivo de habilidade com 1). O `task revisar` desta tarefa não tem código a revisar. Gates do produto não se aplicam: nada do produto muda. `mentor verificar` aprovado.

Validação manual: não se aplica (configuração da revisão de task).

```json mentor:memoria
{
  "resultado": "A revisao de task volta a reconhecer o nucleo da fisica: RNF-1 e as habilidades bevy-ball-physics, bevy-articulated-mechanics e ball-lifecycle-engineer apontam para crates/nucleo_bolas/src/.",
  "aprendizados": [
    "Caminho desatualizado em revisao_de_task desliga a salvaguarda em silencio; git ls-files ':(glob)<caminho>' confere"
  ],
  "limites_conhecidos": [
    "physics-test-validator ainda aponta tests/**/*.rs, que nao casa com nada"
  ]
}
```
