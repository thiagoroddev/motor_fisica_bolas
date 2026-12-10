# Decisão — ADR-008 · Núcleo independente e determinismo entre alvos

## Contexto e restrições

O roteiro do produto de sorteio na web (`docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md`) põe a mesma física em quatro lugares:

- no app desktop (Bevy);
- na web, em WebAssembly (E2 e E6);
- nas simulações em massa sem tela (E4);
- no servidor do sorteio oficial, com a verificação no navegador de quem quiser conferir (E9).

Para isso funcionar, duas coisas precisam ser verdade:

1. O núcleo compila sem o Bevy e sem dependência de sistema operacional: sem arquivo, sem relógio do sistema e sem MuJoCo.
2. A mesma semente dá o mesmo resultado bit a bit no desktop (x86_64) e no wasm32. A física do globo é caótica: um último bit diferente num seno muda o sorteio, e a verificação pública deixa de valer.

O problema canônico é o **ponto flutuante determinístico entre plataformas**:
- soma, subtração, multiplicação, divisão e raiz quadrada são exatas pelo IEEE 754 em toda plataforma, e o Rust não funde operações (sem FMA implícita nem *fast-math*);
- seno, cosseno, potência, exponencial, arco tangente e hipotenusa chamam a biblioteca matemática do sistema. No Linux é a glibc, e no wasm32 é a libm compilada junto, e as duas podem diferir no último bit.

Antes desta decisão, a física já não usava o Bevy (`DVec3`/`DQuat` próprios), mas vivia em `src/physics/` dentro do binário do app, junto de um módulo com MuJoCo e de ferramentas que gravam arquivo. Nada impedia um `use bevy` acidental na física.

O épico E1 (`docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md`) foi aprovado pelo mantenedor em 06/12/2026.

## Alternativas

1. **Crate próprio no workspace, com a matemática transcendental pela crate `libm`.** O compilador força a fronteira. A `libm` é Rust puro, mantida pelo projeto Rust, e dá o mesmo bit em todo alvo; o modo `enhanced-determinism` do Rapier resolve o mesmo problema assim.
2. **Mesmo crate com *features*** (`--no-default-features` sem Bevy). Custa menos agora, mas nada impede um `use bevy` dentro da física, e a fronteira depende de disciplina.
3. **Ponto fixo (inteiros) na física.** Determinismo total, mas reescreve o solver e perde a calibração em `f64`, que é decisão irreversível do contexto.
4. **Física de engine com modo determinístico** (Rapier `enhanced-determinism`). Troca o solver próprio, contra as DIR-ADR-003-01, 005-01 e 006-01.
5. **Simular só no servidor.** Garante o resultado oficial, mas acaba com a verificação pelo público e põe o custo de CPU no servidor.

## Decisão

Opção 1, em cinco fatias do E1:

- **F1 (TASK-REF-002):**
  - a física vai para `crates/nucleo_bolas`, membro do workspace, com dependência só de `serde` e `serde_json`;
  - o app reexporta o crate em `src/physics/mod.rs` (`pub use nucleo_bolas::*`), então os caminhos `crate::physics::…` não mudam;
  - ficam no app a biomecânica (MuJoCo) e as ferramentas que gravam arquivo (`ai_calibration.rs`, `telemetry.rs`);
  - o teste `digest_de_referencia_de_8_sorteios` grava a impressão digital do fim de 8 sorteios completos e prova que a mudança de crate não mexeu em nenhum bit;
  - os gates passam a usar `--workspace`.
- **F2 (TASK-REF-003):**
  - os benchmarks recebem o relógio do chamador (`relogio: &dyn Fn() -> f64`), e o núcleo fica sem `std::time::Instant`;
  - o `crates/nucleo_bolas/clippy.toml` proíbe relógio, arquivo, thread e ambiente (`disallowed_types` e `disallowed_methods`), e o gate de lint verifica a DIR-ADR-008-01;
  - o gate `tipos` inclui `cargo check -p nucleo_bolas --target wasm32-unknown-unknown`, que pega dependência que não compila para web. Sozinho ele não basta: no wasm32 o `Instant` compila e só entra em pânico ao executar.
- **F3 (TASK-REF-004):**
  - toda transcendental do núcleo passa por `math::det`, que chama a `libm` 0.2.16 sem o recurso `arch` (o mesmo código no x86_64 e no wasm32); `powi` só multiplica, na ordem do compilador;
  - o `clippy.toml` do núcleo, criado na F2, passa a proibir também as transcendentais de `f64` e `f32` (`disallowed_methods`);
  - os 8 digests de referência mudaram de propósito (diferença de último bit entre glibc e `libm`, ampliada pelo caos do globo), e o número de cada semente mudou uma vez.
- **F4 (TASK-REF-005):**
  - a mistura BLAKE3 da semente vira `semente::misturar`, função pura no núcleo (`blake3` sem `std` por padrão; só inteiros, o mesmo hash em todo alvo);
  - o app (`src/sorteio/entropia.rs`) só coleta os bytes do `getrandom` e o horário e passa país, UF, cidade e ambiente da `Localidade`;
  - um teste de caracterização gravado contra a mistura antiga prova as mesmas sementes para os mesmos insumos.
- **F5 (TASK-TEST-002):**
  - `referencia::CASOS` no núcleo: os 8 sorteios de referência mais 2 com clima (La Paz em `AmbienteRealCompleto` e Manaus em `EstudioClimatizado`), com o digest do estado final de cada um;
  - o crate `determinismo` exporta os casos para o wasm32 (`cdylib`, exportações C sem `wasm-bindgen`) e os calcula no nativo (binário);
  - `ferramentas/determinismo/comparar_alvos.mjs` roda os casos no wasm32 dentro do Node (V8, o motor da web) e compara referência, nativo e wasm32: é o gate `determinismo`;
  - provado discriminante: com a `exp` da glibc no lugar da `libm`, o nativo divergiu em 3 dos 10 casos e o wasm32 não.

## Consequências

- O app, as simulações em massa, a web e o servidor usam o mesmo código de física. Uma mudança no núcleo vale para todos.
- O digest de referência só muda de propósito, com o motivo registrado. A F3 muda o digest porque a `libm` difere da glibc em algumas entradas, e o novo valor é registrado lá.
- Tipos do núcleo usados só pelo app precisam ser `pub`. `pub(crate)` passa a significar "interno ao núcleo".
- O workspace compartilha o `target/` da raiz (ADR-007).
- A precisão `f64` e o solver próprio (DIR-ADR-003-01, 005-01 e 006-01) continuam valendo.
- Mudança no núcleo roda o gate `determinismo` (cerca de 1,5 min): o mesmo sorteio no x86_64 e no wasm32 deixa de ser promessa e passa a ser verificado. No perfil enxuto do projeto o gate é aconselhado, não obrigatório.
- A flag de `rpath` do MuJoCo no `.cargo/config.toml` vale só para alvos Linux: o `rust-lld` do wasm32 a recusa.
- O app avança o globo do sorteio com o passo do núcleo (`GlobeConfig::passo_s`, 1/960 s), e não com o intervalo do `Time<Fixed>` do Bevy, que guarda 1/240 s arredondado ao nanossegundo. Sem isso, o sorteio do desktop não bate com o do núcleo e da web (TASK-BG-010).

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-008-01",
    "adr": "2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos",
    "titulo": "Núcleo da física sem dependência de plataforma",
    "estado": "aceita",
    "regra": "A física (solver, cenas, globo, ciclo do sorteio e semente) vive no crate crates/nucleo_bolas, que não depende de bevy, mujoco_rs, getrandom, std::fs, std::time nem de rede. O que vem da plataforma (bytes aleatórios, horário, clima, arquivos) entra como argumento. Módulos que precisam da plataforma ficam no app (src/physics/mod.rs reexporta o núcleo).",
    "alcance": "crates/nucleo_bolas e src/physics",
    "excecoes": [],
    "substitui": []
  },
  {
    "id": "DIR-ADR-008-02",
    "adr": "2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos",
    "titulo": "Transcendentais do núcleo só pela libm",
    "estado": "aceita",
    "regra": "Seno, cosseno, tangente, arco tangente, potência, exponencial, logaritmo, hipotenusa e raiz cúbica no núcleo passam por math::det, que usa a crate libm; as versões de f64 do sistema ficam proibidas pelo clippy.toml do núcleo (disallowed_methods). Aceita na F3 do E1 (TASK-REF-004).",
    "alcance": "crates/nucleo_bolas",
    "excecoes": [],
    "substitui": []
  }
]
```
