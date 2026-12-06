# TASK-REF-002 · E1 F1: física num crate próprio do workspace (crates/nucleo_bolas), sem mudar comportamento, com impressão digital de 8 sorteios e ADR-008

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md
<!-- mentor:plano:inicio sha256="38ca1427c8f52ce4d39b10a1a7a430feaca3a1341a5b1cdf19fcbfb6e9ba4cb0" -->

# Épico E1 · Núcleo independente (física, regras e semente sem Bevy, determinístico entre alvos)

- **Data:** 2026-12-06
- **Roteiro:** `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md` (E1, fase 1, primeiro da fila)
- **Status:** aprovado pelo mantenedor em 06/12/2026, com as três propostas da seção 11 (`nucleo_bolas`, ferramentas de arquivo no app, teste entre alvos no Node). F1 aberta como TASK-REF-002.
- **Cerimônia:** Strict. É uma decisão arquitetural (workspace com crate próprio e política de determinismo entre alvos) e pede ADR.

---

## 1. Problema de fundo

Tudo o que vem depois usa a mesma física, as mesmas regras e a mesma semente:

- **E2 e E6:** a web, em WebAssembly;
- **E4:** as simulações em massa, nativas e sem tela;
- **E9:** o sorteio oficial, com o servidor e a verificação no navegador.

Para isso funcionar, duas coisas precisam ser verdade:

1. **O núcleo compila sem o Bevy e sem dependência de sistema operacional:** sem arquivo, sem relógio do sistema e sem MuJoCo.
2. **A mesma semente dá o mesmo resultado, bit a bit, no desktop (x86_64), no navegador e no servidor (wasm32).** A física do globo é caótica: um último bit diferente num seno muda o sorteio, e a verificação pública deixa de valer.

**Problema canônico:** simulação de ponto flutuante determinística entre plataformas (*cross-platform deterministic floating point*, o mesmo dos jogos em *lockstep*). Somar, multiplicar, dividir e tirar raiz quadrada são exatos pelo IEEE 754 em toda plataforma, e o Rust não funde operações por conta própria. Já seno, cosseno, potência, exponencial, arco tangente e hipotenusa (`f64::sin`, `powf`, `exp`, `atan2`, `hypot`…) chamam a biblioteca matemática do sistema: no Linux é a glibc, e no wasm32 é a libm compilada junto. As duas podem diferir no último bit.

## 2. O que a investigação encontrou (05–06/12/2026)

| Fato | Evidência | Consequência |
|---|---|---|
| `src/physics/` já não usa Bevy | `grep bevy src/physics/*.rs`: só 2 comentários em `math.rs`; `DVec3`/`DQuat` são próprios | Separar é quase só mover arquivos |
| Dependências da física: só `serde`, mais 1 arquivo com `mujoco_rs` | `use` em `src/physics/*.rs`; `biomecanica.rs` usa MuJoCo (que não compila para web) | `biomecanica.rs` fica no app |
| Escrita em arquivo | `ai_calibration.rs` e `telemetry.rs` usam `std::fs` | Ficam no app, ou entram atrás de uma feature nativa |
| `std::time::Instant` dentro da simulação | `scene.rs:894`, `globe.rs:1400/1496/1963` (medidas de tempo de relógio) | `Instant::now` entra em pânico no wasm32-unknown-unknown: tem de sair do caminho do núcleo |
| Funções que dependem da biblioteca do sistema | cerca de 150 chamadas: `sin` 32, `cos` 33, `hypot` 31, `powf` 20, `powi` 13, `atan2` 8, `exp` 7… | Origem da divergência entre alvos; elas passam a usar a crate `libm` (Rust puro) |
| Ordem e acaso | Sem `HashMap`/`HashSet` na física; geradores xorshift64* próprios; threads só no SPIKE de teste | Nenhuma outra fonte de não determinismo |
| Determinismo nativo já provado | `scene_determinismo_bit_a_bit`, `globo_determinismo_bit_a_bit`, `sorteio_determinismo_bit_a_bit_por_semente` | Falta provar *entre* alvos, não dentro de um |
| Semente | `src/sorteio/entropia.rs` (app): `getrandom` + `SystemTime` + BLAKE3 | A mistura vai para o núcleo como função pura; a coleta de bytes aleatórios e do horário fica no chamador |
| Geometria do globo | `include_str!` do `globo_stresa.json` em `globe.rs` | Já é portátil |
| Ferramentas | alvos `wasm32-unknown-unknown` e `x86_64` instalados; `node` disponível; sem `wasmtime` nem `wasm-pack` | Teste entre alvos com um `.wasm` simples executado no Node, sem ferramenta nova |
| Workspace | `Cargo.toml` já tem `[workspace]` vazio na raiz | Basta incluir o membro |

## 3. Direção proposta

- **Crate `nucleo_bolas`** em `crates/nucleo_bolas/`, membro do workspace, com tudo de `src/physics/` menos o MuJoCo (`biomecanica.rs`) e as ferramentas que escrevem arquivo.
- **O app continua chamando `crate::physics::…`:** um `pub use nucleo_bolas as physics;` em `src/main.rs` evita mexer em centenas de caminhos.
- **Política de determinismo do núcleo:**
  - toda função transcendental passa por `math::det` (que usa `libm`);
  - o `clippy.toml` do núcleo proíbe `f64::sin`, `cos`, `powf`… (`disallowed_methods`), então uma chamada nova direta à biblioteca do sistema quebra o lint;
  - o núcleo não chama relógio, arquivo nem gerador aleatório do sistema: quem precisa disso recebe de fora.
- **Semente:** `nucleo_bolas::semente::misturar(bytes_aleatorios, instante_ns, local, clima) -> u64` (BLAKE3), uma função pura. O desktop coleta os bytes com `getrandom`; a web e o servidor coletam com o gerador seguro deles.
- **Prova entre alvos:** um `cdylib` mínimo exporta `digest_sorteio(semente) -> u64` (hash do estado final de um sorteio completo). Um script em Node carrega o `.wasm` e compara com o digest nativo de uma lista de sementes. O servidor previsto (Cloudflare Workers) roda o mesmo wasm32-unknown-unknown, então o mesmo teste cobre web e servidor.

## 4. Alternativas profissionais consideradas

| Prática | Pegaria o caso? | Custo |
|---|---|---|
| **Crate no workspace mais `libm` (escolhida)** | Sim: fronteira forçada pelo compilador e determinismo verificável | Mover arquivos, trocar cerca de 150 chamadas, um teste entre alvos |
| Mesmo crate com *features* (`--no-default-features` sem Bevy) | Em parte: nada impede um `use bevy` sem querer dentro da física | Menor agora, mais caro de manter |
| Ponto fixo (inteiros) na física | Sim, determinismo total | Reescrever o solver; perde a calibração em `f64` (decisão irreversível do contexto) |
| Física da engine com modo determinístico (Rapier `enhanced-determinism`, que também usa `libm`) | Sim para a engine dela | Troca o solver próprio, contra a DIR-ADR-003/005/006 |
| Simular só no servidor | Sim para o resultado oficial | A verificação pelo público deixa de existir; custo de CPU no servidor |

**Referência de mercado:** o modo `enhanced-determinism` do Rapier resolve o mesmo problema trocando a matemática do sistema pela `libm`. É a prova de que a abordagem escolhida é a prática consolidada no ecossistema Rust.

## 5. Contratos comuns do épico

- **Fronteira:** o núcleo não depende de `bevy`, `mujoco_rs`, `getrandom`, `std::fs` nem `std::time`. A checagem é o `cargo check -p nucleo_bolas --target wasm32-unknown-unknown`.
- **API pública estável dentro do épico:** `globe`, `scene`, `solver`, `kinematic`, `ball_contact`, `body_contact`, `profile`, `ambiente`, `sorteio`, `math`, mais o novo `semente`. O app não percebe a mudança de crate.
- **Digest de referência:** a fatia 1 grava o digest nativo de N sementes como teste de caracterização, e as fatias seguintes só podem mudá-lo de propósito. A F3 muda, porque troca a matemática: o novo digest é registrado e explicado.
- **Gates:** `cargo check/clippy/test/build` passam a usar `--workspace`, e entra um gate novo, `determinismo` (script do Node), na F5.

## 6. Fatias (planejamento em ondas)

| Fatia | Resultado observável | Depende de | Tamanho | Complexidade (dimensão dominante) |
|---|---|---|---|---|
| **F1 · Crate e mudança sem efeito** | `crates/nucleo_bolas` com a física; app compila e roda igual; suíte inteira verde; digest de referência gravado; ADR-008 | — | G | Moderada (acoplamento) |
| **F2 · Núcleo portátil** | sem `Instant`/`fs` no núcleo; `cargo check -p nucleo_bolas --target wasm32-unknown-unknown` passa | F1 | M | Moderada (acoplamento) |
| **F3 · Matemática determinística** | `math::det` com `libm`; zero transcendental do sistema no núcleo (lint); determinismo nativo bit a bit mantido; novo digest registrado | F1 | G | Alta (validação discriminatória) |
| **F4 · Semente no núcleo** | `semente::misturar` pura e testada; `entropia.rs` do app só coleta e chama; as mesmas sementes de antes para as mesmas entradas | F1 | P | Moderada (profundidade de raciocínio) |
| **F5 · Prova entre alvos** | `cdylib` mais script do Node: digests do wasm32 iguais aos nativos para N sementes; gate `determinismo` no contexto | F2, F3, F4 | M | Alta (validação discriminatória) |

Paralelismo possível depois da F1: F2 (`globe.rs`/`scene.rs`, só a medição de tempo), F3 (matemática, toca muitos arquivos) e F4 (`entropia.rs` e o novo `semente.rs`). F2 e F3 tocam `globe.rs`/`scene.rs`, então ficam **em sequência** (F2 antes, por ser menor). F4 pode correr ao lado de qualquer uma.

### F1 · Detalhe (próxima onda)

- **`Cargo.toml` (raiz):** `[workspace] members = ["crates/nucleo_bolas"]`; dependência `nucleo_bolas = { path = "crates/nucleo_bolas" }`.
- **`crates/nucleo_bolas/Cargo.toml`:**
  - `edition = "2024"`;
  - dependências: `serde` (com `derive`) e `serde_json` (já usados).
- **`crates/nucleo_bolas/src/`:** `git mv` de `src/physics/{ambiente,ball_contact,body_contact,chuteira,globe,implements,interactor,kinematic,math,profile,rc_car,scene,solver,sorteio}.rs` e de `spike_ambiente.rs` (só em teste); `lib.rs` a partir do `mod.rs`.
  - O `include_str!` do JSON passa a apontar para `../../../assets/sorteio/globo_stresa.json`.
- **Ficam no app**, num `src/fisica_app/` ou no módulo de quem usa:
  - `biomecanica.rs`, que usa MuJoCo e é chamado por `src/biomecanica/*`;
  - `ai_calibration.rs` e `telemetry.rs`, que escrevem arquivo e são chamados por `src/main.rs` e `src/desafio`.
  - Se algum desses depender de tipos privados do núcleo, os tipos viram `pub`, e cada um é listado no plano da tarefa.
- **`src/main.rs`:** `pub use nucleo_bolas as physics;`, mais os módulos que ficaram no app reexportados para os caminhos atuais continuarem válidos.
- **Teste de caracterização** (`crates/nucleo_bolas`): digest nativo de 8 sementes de sorteio completo, gravado antes de mover e conferido depois.
- **Gates no `contexto.json`:** `--workspace` nos quatro comandos.
- **ADR-008** "Núcleo independente e determinismo entre alvos", com o bloco `mentor:diretrizes`:
  - DIR-ADR-008-01: o núcleo sem dependência de plataforma;
  - DIR-ADR-008-02: transcendentais só por `math::det`.
- **Critérios de aceite da F1:**
  - suíte inteira verde, com as mesmas contagens de testes;
  - digest de referência igual antes e depois;
  - `cargo tree -p nucleo_bolas` sem `bevy`/`mujoco`;
  - o app roda o `--sorteio` igual (validação manual rápida).

## 7. Avaliação

- **Épico:**
  - tamanho G (agregado); a complexidade é **Alta**;
  - dimensão dominante: **validação discriminatória**. Provar igualdade bit a bit entre alvos é o centro do épico, e um teste fraco aqui dá falsa segurança para o E9.
- **Planejamento desta peça:** M, moderada, perfil geral, effort médio.
- **Execução por fatia:**
  - F1 e F2: perfil geral, effort médio;
  - F3 e F5: perfil avançado, effort alto;
  - F4: perfil geral, effort médio.

## 8. Decisões aplicáveis

- **DIR-ADR-003-01, 005-01 e 006-01 (solver próprio):** cumpridas. O solver é movido sem mudar a lei de contato, e a F3 só troca a implementação das funções matemáticas.
- **Decisão irreversível do contexto, "precisão f64 na física":** mantida. A `libm` é `f64`.
- **"Zero alocação no laço de 240 Hz":** mantida. `math::det` é uma chamada direta, sem alocação.
- **ADR-007 (build na pasta `target/`):** sem impacto. O workspace compartilha o `target/`.
- **Nova:** ADR-008, escrita na F1.

## 9. Reuso e habilidades

- **Reuso:**
  - `math.rs` (`DVec3`/`DQuat` próprios);
  - geradores xorshift64*;
  - os três testes de determinismo bit a bit;
  - `GlobeConfig`/`include_str!`;
  - `entropia.rs` (a mistura BLAKE3 já existe; só muda de lugar);
  - padrões `docs-mentor/padroes-de-stack/rust.md` e `bevy.md`.
- **Novos:**
  - crate `nucleo_bolas`, para ter uma fronteira que o compilador força;
  - `math::det`, o ponto único das transcendentais;
  - `semente.rs`, a mistura pura;
  - o `cdylib` e o script do Node, a prova entre alvos;
  - a ADR-008.
- **Dependências novas:**
  - `libm`, pura em Rust e mantida pelo próprio projeto Rust (rust-lang);
  - `blake3`, que passa do app para o núcleo (já é usada).
- **Habilidades:**
  - `port-oop-to-bevy-ecs` (fronteira ECS × lógica pura);
  - `physics-test-validator` (testes bit a bit e digest);
  - `test-design` (caracterização antes de refatorar);
  - `bevy-ball-physics` (não mudar a lei de contato).
  - Nenhuma lacuna pede skill nova: o conhecimento de alvo wasm vai para `padroes-de-stack/rust.md` na F2/F5.

## 10. Riscos

- **A F3 muda os números nativos** (a `libm` difere da glibc em algumas entradas):
  - calibrações com tolerância devem passar;
  - um teste com valor exato pode precisar de ajuste explicado;
  - o SPIKE ambiental pesado (110 sorteios) roda em release como conferência.
- **Performance:** a `libm` pode ser um pouco mais lenta que a glibc em `sin`/`cos`. Medir com o benchmark do globo e aceitar até ~5% de diferença no passo de física, registrando o valor.
- **Mudança grande de caminhos na F1:** mitigada pela reexportação `physics`; o diff é quase só `git mv`.
- **MuJoCo e biomecânica:** se `src/biomecanica` usar tipos do núcleo junto com MuJoCo, a fronteira exige `pub` em alguns tipos, sem mudar comportamento.
- **Falsa segurança no teste entre alvos:** o digest precisa cobrir o estado completo (posições, velocidades e giros de todas as bolas, mais as sorteadas), não só a lista de números.

## 11. Pendências para o Portão 1

1. **Nome do crate:** proposta `nucleo_bolas` (o idioma do projeto é português).
2. **Ferramentas de arquivo** (`ai_calibration.rs`, `telemetry.rs`): a proposta é ficarem no app (mais simples). A alternativa é feature `ferramentas` no núcleo.
3. **Teste entre alvos:** a proposta é Node com `.wasm` puro, sem ferramenta nova. A alternativa é `wasm-bindgen-test`, que exige instalar `wasm-bindgen-cli`.

## Destino

Aprovado em 06/12/2026. F1 → TASK-REF-002 (Strict, com a ADR-008). F2 a F5 são refinadas antes de cada uma entrar no ciclo.

<!-- mentor:plano:fim -->

## Execução

1. **Caracterização antes de mover.**
   - Entrou em `globe.rs` o teste `digest_de_referencia_de_8_sorteios`: FNV-1a de 64 bits sobre os bits de posição, velocidade e giro das 60 bolas, os números sorteados e o tempo no fim de 8 sorteios completos (sementes 1 a 8).
   - Rodado primeiro em sequência (189 s), com o código ainda em `src/physics/`, para gravar os valores.
   - Depois passou a um sorteio por thread (`std::thread::scope`, 33 s): os mesmos 8 valores, prova de que a ordem não mexe em nenhum bit.
2. **Mudança de crate.**
   - `git mv` dos 15 arquivos do núcleo para `crates/nucleo_bolas/src/`;
   - `lib.rs` com os mesmos `pub mod`;
   - `crate::physics::` virou `crate::` nos arquivos movidos;
   - o `include_str!` do JSON desceu um nível.
3. **Fachada em vez de `pub use nucleo_bolas as physics` em `main.rs`.**
   - `src/physics/mod.rs` ficou com `pub use nucleo_bolas::*;` mais os três módulos de plataforma (`biomecanica`, `ai_calibration`, `telemetry`) e os testes normativos que usam `ai_calibration`.
   - Mesmo efeito do plano, com menos arquivos movidos: `crate::physics::biomecanica` e os outros caminhos não mudaram, e nenhum arquivo do app fora de `src/physics/` precisou de ajuste.
   - Nenhum item `pub(crate)` do núcleo precisou virar `pub`.
4. **Gates e documentos.**
   - Os quatro gates passaram a `--workspace`.
   - Caminhos vivos (`AGENTS.md`, `README.md`, padrões, skill `ball-lifecycle-engineer`, descrição do JSON, comentário de `flight.rs`) apontam para o crate. Os gatilhos do `AGENTS.md` citavam `src/physics/kinematics.rs`, que nunca existiu; agora citam `kinematic.rs`.
   - O histórico (pesquisas, tarefas concluídas, rascunhos, ADRs antigas) ficou como estava.
5. **ADR-008:**
   - DIR-ADR-008-01 aceita, com exceção para o `Instant` dos benchmarks até a F2;
   - DIR-ADR-008-02 proposta, passa a aceita na F3.

## Desfecho e Validação Real

- **Digest:** os 8 valores gravados antes da mudança batem depois dela, no crate novo:

  | Semente | Digest |
  |:-:|---|
  | 1 | `0x5c17_97f6_b45c_9ef8` |
  | 2 | `0xe9c3_14ad_0d18_8f9d` |
  | 3 | `0xc57c_cd02_ded4_4c83` |
  | 4 | `0x5968_503a_740b_d91d` |
  | 5 | `0x8cb9_0a87_b803_5c3c` |
  | 6 | `0xb643_ac99_e5b8_9983` |
  | 7 | `0x6e47_6c42_acef_2e9a` |
  | 8 | `0xb73f_07c9_c1e3_9fdb` |

- **Contagem de testes:** antes eram 260 no binário, mais o digest, 261. Agora são 109 no núcleo (103 passam e 6 são ignorados) e 152 no app (151 passam e 1 é ignorado), também 261.
- **Fronteira:** `cargo tree -p nucleo_bolas` lista só `serde`, `serde_derive` e `serde_json` e suas dependências, sem bevy, mujoco nem getrandom.
- **Gates** (`task gates`): tipos, lint, testes e build aprovados com `--workspace`.
- **App:** `cargo run --release -- --sorteio --captura` abriu o estúdio com o globo e as bolas nos tubos, sem erro.
- **Armadilhas:**
  - **Doc-tests do crate novo:** o cargo imprime "running 0 tests" para eles, e o gate de testes do mentor (`executor-gates.ts`, padrão `\b0 tests\b`) recusa a execução inteira, mesmo com 261 testes passando. Ficou `[lib] doctest = false` no núcleo, que não tem exemplos em documentação. O padrão do mentor dá falso negativo em qualquer workspace Rust com mais de um binário de teste.
  - **Insumos alterados durante a execução:** editar documentos com os gates rodando invalidou o cache da primeira execução, que foi repetida sem mexer em nada.
  - **Clippy só no código de produção:** o gate de lint (`cargo clippy --workspace -- -D warnings`) não olha os testes. Com `--all-targets`, os testes de `solver.rs` acusam `excessive_precision`. Era assim antes da tarefa, e o comando não foi ampliado.

### Varredura obrigatória (núcleo §6)

1. **Segurança:** nada encontrado.
2. **Dado pessoal exposto:** nada encontrado.
3. **Performance com impacto de usuário:** nada encontrado. O digest roda em paralelo para não somar 3 minutos à suíte.
4. **Requisito ausente ou contradito:** nada encontrado.
5. **Gate que não checa:** o gate de lint não cobre o código de teste (ver acima). Fica registrado e não foi corrigido, porque está fora do escopo.

### Validação manual sugerida (rápida)

1. Rodar `cargo run --release -- --sorteio` e assistir a um sorteio inteiro. Deve sair igual ao de antes: bolas, catraca, TV.
2. Abrir um modo que não seja o sorteio (o padrão `cargo run`), para conferir que futebol e biomecânica continuam abrindo.
