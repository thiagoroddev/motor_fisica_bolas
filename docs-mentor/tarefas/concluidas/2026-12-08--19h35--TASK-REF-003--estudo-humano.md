# TASK-REF-003 · E1 F2: núcleo portátil, relógio injetado nos benchmarks, trava de plataforma no clippy do núcleo e check wasm32 no gate de tipos

Plano de referência: `docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md` (F2, Revisão 1 de 08/12/2026).
Aprovado pelo mantenedor em 08/12/2026 ("aprovado").

<!-- mentor:plano:inicio -->

## 1. O que a investigação mostrou (08/12/2026)

- **O critério de aceite original da F2 não checava nada.** `cargo check -p nucleo_bolas --target wasm32-unknown-unknown` já passava com `Instant::now` dentro do núcleo: no wasm32-unknown-unknown o `Instant` compila e só entra em pânico ao executar. Varredura do núcleo §6, item 5 ("gate que existe e não checa nada"). O critério foi trocado por um que falha.
- **Só três pontos dependem de plataforma no código de produção do núcleo**, todos medições de tempo de CPU de benchmark:
  - `run_contact_benchmark` (`crates/nucleo_bolas/src/scene.rs:894`);
  - `run_globe_benchmark` (`crates/nucleo_bolas/src/globe.rs:1400`);
  - `rodar_sorteio` (`crates/nucleo_bolas/src/globe.rs:1496`), que também serve ao `run_sorteio_benchmark`.
- **Mais nada:** fora dos testes, o núcleo não usa `std::fs`, `thread`, `env` nem `SystemTime`. Os `println!` e o `thread::scope` estão só em `#[cfg(test)]` (rodam no nativo).
- **A ADR-008 já prevê a F2:** a DIR-ADR-008-01 tem exceção temporária para esse `Instant`, "até a F2 do E1 tirá-lo do núcleo".
- **Chamadores:** só `src/main.rs` (`--benchmark-sorteio`, `--benchmark-globo` e o de contato) e um teste do núcleo (`rodar_sorteio(2026, 150.0)`).
- **Executor de gates:** roda o comando com `shell: true` (`.mentor/scripts/executor-gates.ts`), então `&&` funciona no gate.

**Problema canônico:** dependência de relógio na lógica de domínio; a solução consolidada é a **injeção de relógio** (*clock injection*, porta e adaptador). É o mesmo padrão que o E1 usa para a semente: o que vem da plataforma entra como argumento.

## 2. Alternativas consideradas

| Prática | Resolve? | Custo e consequência |
|---|---|---|
| **Relógio injetado (escolhida):** os benchmarks recebem `relogio: &dyn Fn() -> f64`, em segundos e monotônico | Sim | Mede exatamente o mesmo trecho de antes, só o laço. Na web, o E4 passa `performance.now()` e mede o custo de CPU por sorteio no navegador |
| Levar os três benchmarks para o app | Sim | Cerca de 200 linhas que leem as entranhas do globo saem do núcleo; o E4 perde o benchmark na web |
| Crate `web-time` ou `instant` | Sim, no wasm | Dependência nova e acoplamento a JS dentro do núcleo; contraria a DIR-ADR-008-01 |
| `#[cfg(not(target_arch = "wasm32"))]` em volta do `Instant` | Esconde o problema | O código de plataforma continua no núcleo; na web o tempo sai 0 |
| `#![no_std]` no núcleo | Garantia máxima | Hoje inviável: `sqrt` e `sin` em `f64` precisam da `std`. Reavaliar depois da F3, com a `libm` |

## 3. O que muda, arquivo por arquivo

1. **`crates/nucleo_bolas/src/scene.rs`** e **`crates/nucleo_bolas/src/globe.rs`** [MODIFY]: os benchmarks recebem `relogio: &dyn Fn() -> f64`. `run_contact_benchmark`, `run_globe_benchmark`, `run_sorteio_benchmark` e `rodar_sorteio` repassam o relógio. Os relatórios mantêm os mesmos campos (`tempo_cpu_s`, `razao_…`, `dentro_do_orcamento`). O teste do núcleo que chama `rodar_sorteio` passa `&|| 0.0`.
2. **`src/main.rs`** [MODIFY]: os três ramos de benchmark criam um `Instant` no app e passam `&|| t0.elapsed().as_secs_f64()`.
3. **`crates/nucleo_bolas/clippy.toml`** [NEW]: a trava. `disallowed_types` e `disallowed_methods` para `Instant`, `SystemTime`, `std::fs::{write, read, read_to_string, create_dir_all}`, `File`, `OpenOptions`, `thread::{spawn, sleep}` e `env::{var, args}`. Uma chamada nova de plataforma no núcleo quebra o gate de lint. A F3 acrescenta as transcendentais ao mesmo arquivo.
4. **`docs-mentor/contexto.json`** [MODIFY]: gate `tipos` = `cargo check --workspace && cargo check -p nucleo_bolas --target wasm32-unknown-unknown` (cerca de 10 s; pega dependência que não compila para web).
5. **`docs-mentor/decisoes/2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos.md`** [MODIFY]: sai a exceção do `Instant` na DIR-ADR-008-01; entra o mecanismo de verificação (`clippy.toml` mais o check no wasm32).
6. **`docs-mentor/padroes-de-stack/rust.md`** [MODIFY]: seção curta sobre o alvo wasm32 (`Instant` compila e entra em pânico; `clippy.toml` por crate e o fato de ele esconder um da raiz; por que ainda não `no_std`).
7. **`docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md`** [MODIFY]: critério da F2 corrigido e Revisão 1.

**Proporcionalidade:** pediram tirar `Instant` e `fs` do núcleo; proponho isso mais uma trava de lint de um arquivo, que a F3 já criaria. É do tamanho do pedido, porque sem a trava o critério da F2 continua sem checar nada.

## 4. Critérios de aceite

- **Prova da trava:** um `std::time::Instant::now()` provisório no núcleo faz `cargo clippy --workspace -- -D warnings` falhar; sem ele, passa. As duas saídas ficam registradas no desfecho.
- `grep` de `std::time`, `std::fs`, `std::thread` e `std::env` fora de `#[cfg(test)]` em `crates/nucleo_bolas/src` não acha nada.
- Gates `tipos` (com o wasm32), `lint`, `testes` e `build` passam.
- Os 8 digests de referência continuam iguais (`digest_de_referencia_de_8_sorteios`).
- `cargo run --release -- --benchmark-sorteio` mostra os mesmos números sorteados e tempo de CPU diferente de zero. Atenção: sobrescreve `telemetry/benchmark_sorteio.json`.

## 5. Riscos

- A lista do `clippy.toml` não cobre a `std` inteira (por exemplo, `fs::metadata`). Pega os casos comuns; o check no wasm32 pega dependências de plataforma. A garantia total viria do `no_std`, a reavaliar depois da F3.
- Os testes do núcleo continuam usando `Instant` e `thread::scope`: só rodam no nativo, e o gate de lint não olha testes (registrado na TASK-REF-002).
- A assinatura pública dos benchmarks muda; só `src/main.rs` chama.

## 6. Decisões, reuso, habilidades e avaliação

- **Decisões:** DIR-ADR-008-01 cumprida e exceção encerrada; DIR-ADR-003/005/006 (solver próprio) sem mudança de física; ADR-007, o check no wasm32 compila em `target/wasm32-unknown-unknown`.
- **Reuso:** teste de caracterização dos 8 digests; `docs-mentor/padroes-de-stack/rust.md`; executor de gates; o `clippy.toml` que a F3 estende.
- **Habilidades:** `port-oop-to-bevy-ecs` (fronteira núcleo × app), `test-design` (prova de que a trava falha), `physics-test-validator` (digests).
- **Dependências novas:** nenhuma.
- **Cerimônia:** Standard, refatoração local já prevista na ADR-008.
- **Avaliação da execução:** tamanho M, complexidade Moderada, dimensão dominante acoplamento (assinatura pública); perfil geral, effort médio.
- **Validação manual:** só o `--benchmark-sorteio`; sem mudança de UI nem de física.

<!-- mentor:plano:fim -->

## Execução

- Relógio injetado em `run_contact_benchmark`, `run_globe_benchmark`, `rodar_sorteio` e `run_sorteio_benchmark`; `src/main.rs` passa `&|| t0.elapsed().as_secs_f64()`.
- `crates/nucleo_bolas/clippy.toml` criado; ADR-008, `rust.md`, gate `tipos` e plano do E1 atualizados; `node mentor.mjs gerar` regenerou a skill `consistencia-do-projeto` (cópias em `.agents/` e `.claude/`), `contexto.md` e `backlog.md`.

## Desfecho e Validação Real

- **Prova da trava (lint):** sem mudança, `cargo clippy --workspace -- -D warnings` saiu 0. Com um `std::time::Instant::now()` e um `std::fs::read_to_string` provisórios em `math.rs`, saiu 101 com três erros (`disallowed method std::time::Instant::now`, `disallowed type std::time::Instant`, `disallowed method std::fs::read_to_string`). Arquivo restaurado, saiu 0 de novo.
- **Grep:** nenhum `std::time`, `std::fs`, `std::thread` ou `std::env` fora de `#[cfg(test)]` em `crates/nucleo_bolas/src`.
- **Gates** (`task gate`): `tipos` (com o wasm32) APROVADO; `lint` APROVADO; `testes` APROVADO (103 no núcleo com 6 ignorados, 151 no app com 1 ignorado, as mesmas contagens da TASK-REF-002; `digest_de_referencia_de_8_sorteios` ok); `build` APROVADO.
- **Benchmark:** `cargo run --release -- --benchmark-sorteio` sorteou `[32, 33, 24, 44, 5, 9]`, igual ao teste do núcleo com a mesma semente 2026, em 20,70 s de tempo decorrido (razão 0,304, orçamento 0,50). O `telemetry/benchmark_sorteio.json` foi regravado. A referência anterior desse arquivo era de 01/12 e não servia de base, porque a física mudou depois (TASK-BG-004); quem prova que a física não mudou é o digest.
- **Armadilhas:**
  - **Falta de memória no gate de testes:** a primeira bateria (`task gates`, 12 compilações em paralelo, com o Chrome aberto) levou a máquina de 14 GB à pressão de memória; o `systemd-oomd` matou o app do Claude (7,5 GB no grupo) e o mantenedor teve de reiniciar o PC. `tipos` e `lint` já tinham passado. Os gates restantes rodaram dentro de `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0` com `CARGO_BUILD_JOBS=4` e `RUST_TEST_THREADS=4`: pico de 6,3 GB nos testes, 2,3 GB no build e 2,6 GB no benchmark em release. O comando do gate continua o declarado; as variáveis só reduzem o paralelismo.
  - **`cargo check` no wasm32 engana:** já passava com `Instant::now` no núcleo; quem barra é o lint.
  - **`clippy.toml` por crate:** vale só para o núcleo; o `main.rs` do app continua usando `Instant` sem acusar.

### Varredura obrigatória (núcleo §6)

1. Segurança: nada encontrado.
2. Dado pessoal exposto: nada encontrado.
3. Performance com impacto de usuário: nada no produto. No ambiente de desenvolvimento, o gate de testes passa de 6 GB com 4 compilações e derrubou a máquina com 12; proposta ao mantenedor de limitar `jobs` no `.cargo/config.toml` (não aplicada sem autorização).
4. Requisito ausente ou contradito pelo código: nada encontrado.
5. Gate que existe e não checa nada: o critério original da F2 (`cargo check` no wasm32) ficava verde com `Instant` no núcleo. Corrigido nesta tarefa com a trava de lint, e registrado na Revisão 1 do plano do E1.

```json mentor:memoria
{
  "resultado": "Núcleo sem relógio, arquivo, thread nem ambiente no código de produção; benchmarks recebem relogio: &dyn Fn() -> f64; clippy.toml do núcleo barra a volta (provado com Instant provisório); gate tipos compila o núcleo para wasm32; digests e contagens de testes iguais.",
  "aprendizados": [
    "No wasm32-unknown-unknown, std::time::Instant::now, SystemTime::now, std::fs e thread::spawn compilam e só falham ao executar: cargo check no wasm32 não prova portabilidade; o lint disallowed_types/disallowed_methods prova.",
    "O gate de testes (cargo test --workspace) chega a 6,3 GB com 4 compilações; com 12 e o Chrome aberto, a máquina de 14 GB entrou em pressão de memória e o systemd-oomd matou o app do Claude. Rodar gates pesados dentro de systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0 com CARGO_BUILD_JOBS=4 e RUST_TEST_THREADS=4.",
    "O clippy.toml do crate do núcleo esconde um clippy.toml da raiz para esse crate."
  ],
  "limites_conhecidos": [
    "A lista do clippy.toml não cobre a std inteira (ex.: fs::metadata); garantia total só com no_std, a reavaliar depois da F3.",
    "Testes do núcleo continuam usando Instant e thread::scope (só nativo; o gate de lint não olha testes).",
    "O núcleo ainda não foi executado no wasm32; isso é a F5."
  ]
}
```


Exclusao explicita de entradas locais no fechamento: 36 artefato(s) local(is) nao rastreado(s) fora da tarefa e do commit: Arquivos .blend, .blend1 e .glb de trabalho do mantenedor no Blender (globo Stresa, catraca e banheira), anteriores a esta tarefa e sem relacao com o nucleo; ficam fora da tarefa e do commit.
