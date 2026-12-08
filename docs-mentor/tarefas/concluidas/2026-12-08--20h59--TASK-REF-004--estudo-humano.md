# TASK-REF-004 · E1 F3: matemática determinística no núcleo, transcendentais por math::det com a libm e trava no clippy

Plano de referência: `docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md` (F3).
Aprovado pelo mantenedor em 08/12/2026 ("Aprovado").

<!-- mentor:plano:inicio -->

## 1. O que a investigação mostrou (08/12/2026)

- **109 chamadas transcendentais no código de produção do núcleo** (fora de `#[cfg(test)]`):
  - por função: `hypot` 22, `powf` 19, `cos` 17, `sin` 16, `powi` 13, `exp` 7, `atan2` 7, `sin_cos` 2, `acos` 2, e uma cada de `ln`, `cbrt`, `atan` e `asin`;
  - por arquivo: `solver.rs` 37, `globe.rs` 23, `rc_car.rs` 14, `kinematic.rs` 13, `interactor.rs` 6, `ball_contact.rs` 5, `ambiente.rs` 5, `body_contact.rs` 3, `scene.rs` 2, `math.rs` 1;
  - os testes têm mais 42, que ficam como estão (o gate de lint não olha testes).
- **`powi` só com expoente 2 ou 3.**
- **`libm` 0.2.16 já está no `Cargo.lock`:** o `bevy_math` a usa pelo mesmo motivo (determinismo). Mantida pela rust-lang, licença MIT. Sem download novo.
- **Recurso `arch` da `libm`:** no `x86_64` (SSE2) só troca `sqrt` e `fma`, exatos pelo IEEE 754; no wasm32, `ceil`, `floor`, `sqrt`, `trunc` e `fabs`, também exatos. Desligado mesmo assim (`default-features = false`), para o código ser idêntico em todos os alvos.
- **A matemática do app não alimenta a física:** as 34 chamadas em `src/sorteio/` são visuais (`f32`, câmera, texturas, placar).
- **Só um teste fixa valores:** `digest_de_referencia_de_8_sorteios`. Os outros usam tolerância ou constantes de perfil.
- **Motivo a mais:** hoje `f64::sin` vira intrínseco do LLVM, que pode ser dobrado em tempo de compilação com a biblioteca matemática da máquina que compila. A `libm` é Rust comum.

**Problema canônico:** ponto flutuante determinístico entre plataformas (*cross-platform deterministic floating point*); as operações básicas e a raiz quadrada são exatas pelo IEEE 754, as transcendentais não têm arredondamento garantido e dependem da biblioteca do sistema.

## 2. Consequência combinada com o mantenedor

O resultado de cada semente muda **uma vez**: a semente 2026, que dava `[32, 33, 24, 44, 5, 9]`, passa a dar outra sequência. O sorteio continua igualmente justo e, daí em diante, o mesmo resultado vale no desktop, na web e no servidor. Bolas dos outros modos podem mudar no último bit, porque a aerodinâmica do `solver.rs` é compartilhada.

## 3. Alternativas (direção do épico, reconfirmada)

| Prática | Resolve? | Custo |
|---|---|---|
| **`libm` com envoltórios em `math::det` (escolhida)** | Sim, e o lint garante que não volta | 109 chamadas a trocar |
| Trait de extensão (`x.dsin()`) | Sim | Diff menor, mas nomes próprios para funções conhecidas; mais fácil confundir com `x.sin()` |
| Ponto fixo | Sim, determinismo total | Reescrever o solver; contra a decisão de precisão `f64` |
| Física determinística de terceiros (Rapier `enhanced-determinism`) | Sim | Troca o solver próprio, contra as DIR-ADR-003, 005 e 006 |

## 4. O que muda, arquivo por arquivo

1. **`crates/nucleo_bolas/Cargo.toml`** [MODIFY]: `libm = { version = "0.2.16", default-features = false }`.
2. **`crates/nucleo_bolas/src/math.rs`** [MODIFY]: módulo `math::det`, ponto único das transcendentais. `sin`, `cos`, `sin_cos`, `asin`, `acos`, `atan`, `atan2`, `exp`, `ln`, `powf`, `hypot` e `cbrt` chamam a `libm`; `powi(x, n)` só multiplica, na ordem do `__powidf2` do compilador, então `powi(2)` e `powi(3)` não devem mudar bit nenhum. O `DQuat` passa a usar `det::sin_cos`.
3. **`solver.rs`, `globe.rs`, `rc_car.rs`, `kinematic.rs`, `interactor.rs`, `ball_contact.rs`, `ambiente.rs`, `body_contact.rs`, `scene.rs`** [MODIFY]: troca mecânica `x.sin()` → `det::sin(x)`, `a.powf(b)` → `det::powf(a, b)` etc. Lei de contato e constantes intactas.
4. **`crates/nucleo_bolas/clippy.toml`** [MODIFY]: proíbe também as transcendentais de `f64` e `f32`, com "use `math::det`".
5. **`crates/nucleo_bolas/src/globe.rs` › `digest_de_referencia_de_8_sorteios`** [MODIFY]: os 8 digests novos; tabela antes e depois no desfecho.
6. **`docs-mentor/decisoes/2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos.md`** [MODIFY]: DIR-ADR-008-02 de "proposta" para "aceita".
7. **`docs-mentor/padroes-de-stack/rust.md`**, plano do E1 e esta narrativa [MODIFY].

**Proporcionalidade:** pediram a F3 do épico, e este é o tamanho dela: uma dependência que já está no lock, um módulo de envoltórios e a troca mecânica das chamadas. Nenhum artefato além do previsto.

## 5. Critérios de aceite

- **Prova da trava:** um `x.sin()` provisório no núcleo faz o lint falhar; sem ele, passa.
- **Busca:** nenhuma transcendental de `f64` chamada como método fora de `#[cfg(test)]` no núcleo.
- **Teste novo:** `det::powi(x, 2)` e `det::powi(x, 3)` iguais bit a bit a `x*x` e `x*(x*x)`.
- **Determinismo nativo:** os três testes bit a bit continuam passando.
- **Digest:** os 8 valores novos registrados, com antes e depois.
- **Gates:** `tipos`, `lint`, `testes` e `build`.
- **Testes pesados ignorados, em release:** `varredura_completa_sem_ganho_de_energia`, `varredura_completa_sem_ganho_alem_do_atuador` e `spike_reteste_pino_completo` (110 sorteios, zero pulos).
- **Desempenho:** benchmarks do globo e do sorteio antes e depois; até cerca de 5% de diferença aceita. O globo estava em 0,418 de razão para orçamento 0,5: se a `libm` custar mais de 15%, parar e apresentar opções.
- **Validação manual rápida:** `--sorteio` com um sorteio completo e algumas bolas na sala principal.
- Tudo pesado dentro de `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`, com `CARGO_BUILD_JOBS=4` e `RUST_TEST_THREADS=4` (lição da TASK-REF-003).

## 6. Riscos

- O clippy pode não aceitar caminho de método de primitivo (`f64::sin`) no `disallowed_methods`. A prova da trava mostra isso no começo; plano B: outro formato de caminho, ou teste que procura as chamadas no fonte, com aviso antes.
- Troca mecânica pode errar precedência (`-x.sin()`, `(a - b).powf(e)`): o compilador pega parte, os testes com tolerância o resto.
- Teste com tolerância apertada pode cair pela diferença no último bit: ajuste explicado, nunca afrouxado sem motivo.

## 7. Decisões, reuso, habilidades e avaliação

- **Decisões:** DIR-ADR-008-02 passa a aceita; DIR-ADR-008-01 mantida (`libm` é Rust puro); DIR-ADR-003/005/006 sem mudança de lei; precisão `f64` e zero alocação no laço mantidas.
- **Reuso:** `libm` já no lock; `clippy.toml` da F2; teste do digest; varreduras de energia; benchmarks.
- **Habilidades:** `bevy-ball-physics` (gatilho `solver.rs`; não mudar a lei), `physics-test-validator` (energia e digest), `test-design` (prova da trava e teste do `powi`).
- **Cerimônia:** Standard; decisão já na ADR-008.
- **Avaliação da execução:** tamanho G; complexidade Alta, dimensão dominante validação discriminatória; perfil avançado, effort alto.

<!-- mentor:plano:fim -->

## Execução

- `libm` 0.2.16 sem `arch` no `crates/nucleo_bolas/Cargo.toml`; `math::det` com os envoltórios e o `powi` só com multiplicações; `DQuat::from_axis_angle` com `det::sin_cos`.
- `clippy.toml` do núcleo com as transcendentais de `f64` e `f32` em `disallowed-methods`. Antes da troca, `cargo clippy -p nucleo_bolas -- -D warnings` acusou exatamente as 108 chamadas restantes (109 menos o `sin_cos` do `math.rs`, já trocado): `hypot` 22, `powf` 19, `cos` 17, `sin` 16, `powi` 13, `exp` 7, `atan2` 7, `acos` 2, `sin_cos`, `ln`, `cbrt`, `atan` e `asin` 1 cada. O caminho de primitivo (`f64::sin`) funciona.
- Troca mecânica guiada pelas posições que o clippy informa (o clippy aponta o nome do método; o receptor é lido de trás para frente a partir do `.`), em 4 passadas até zerar: 52, 52, 2 e 0 restantes (chamadas aninhadas, como `det::powi(det::sin(phi), 2)`, saem em passadas seguidas). Diff conferido linha a linha.
- Achado da revisão de task (corrigido): a skill `bevy-ball-physics` ensinava `omega *= (-dt / tau).exp()`; passou a `det::exp(-dt / tau)`, com cópias regeneradas.
- ADR-008 (DIR-ADR-008-02 aceita), `rust.md`, plano do E1 e skill `consistencia-do-projeto` regenerada.

## Desfecho e Validação Real

- **Prova da trava (lint):** com `x.sin() + x.powf(1.5)` provisórios em `math.rs`, `cargo clippy --workspace -- -D warnings` saiu 101 (`disallowed method f64::sin` e `f64::powf`); restaurado, saiu 0.
- **Busca:** nenhuma transcendental chamada como método fora de `#[cfg(test)]` no núcleo (a única ocorrência é um comentário de documentação em `math::det::atan2`).
- **Gates** (`task gate`, dentro de `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`):
  - `tipos` (com o wasm32) APROVADO; `lint` APROVADO; `build` APROVADO;
  - `testes`: **FALHOU primeiro, como esperado** — só `digest_de_referencia_de_8_sorteios` caiu (104 passaram), mostrando que o teste percebe a troca da matemática; com os digests novos, APROVADO: 105 no núcleo (103 anteriores mais `powi_so_multiplica_na_ordem_do_compilador` e `det_usa_a_libm`, 6 ignorados) e 151 no app (1 ignorado). Os três testes de determinismo bit a bit e todos os testes com tolerância passaram sem ajuste.
- **Digests (sementes 1 a 8):**

  | Semente | Antes (glibc) | Depois (`libm`) |
  |:-:|---|---|
  | 1 | `0x5c17_97f6_b45c_9ef8` | `0x34fd_7be2_d5a9_0bd0` |
  | 2 | `0xe9c3_14ad_0d18_8f9d` | `0x0a9d_8f62_4d56_574c` |
  | 3 | `0xc57c_cd02_ded4_4c83` | `0xe7e2_cdb9_ec02_eed6` |
  | 4 | `0x5968_503a_740b_d91d` | `0x9b5d_c5c5_c062_d4b5` |
  | 5 | `0x8cb9_0a87_b803_5c3c` | `0x393b_5043_b8ec_fd4f` |
  | 6 | `0xb643_ac99_e5b8_9983` | `0x6f1c_b485_af8a_60b3` |
  | 7 | `0x6e47_6c42_acef_2e9a` | `0x7284_b619_9e31_ee6a` |
  | 8 | `0xb73f_07c9_c1e3_9fdb` | `0xaf21_5870_409b_13eb` |

- **Testes pesados em release (`--ignored`), 383 s:** `varredura_completa_sem_ganho_de_energia` (parede e corpos) e `varredura_completa_sem_ganho_alem_do_atuador` ok; `spike_reteste_pino_completo` ok: 110 sorteios em 5 cidades e 3 modos de ambiente, todos 6/6, sem bola fora, repetida ou vazia, **zero pulos de pino**, zero divergências.
- **Desempenho (release, duas rodadas cada):**

  | Benchmark | Antes | Depois |
  |---|---|---|
  | Globo, razão CPU/tempo simulado | 0,296 e 0,285 | 0,286 e 0,286 |
  | Sorteio completo, razão | 0,313 e 0,314 | 0,310 e 0,311 |
  | Semente 2026 | `[32, 33, 24, 44, 5, 9]` em 68,1 s | `[31, 24, 51, 40, 41, 56]` em 68,3 s |

  A `libm` não custou nada mensurável; o orçamento (0,5) segue com folga. O número da semente 2026 mudou uma vez, como combinado, e se repete igual nas duas rodadas.
- **Validação manual:** aprovada pelo mantenedor em 08/12/2026 ("Validado, está ok"): `--sorteio` com um sorteio completo e bolas lançadas na sala principal.
- **Armadilhas:**
  - **O clippy aponta o nome do método, não o começo do receptor:** a primeira versão do script de troca supunha o contrário e parou antes de gravar qualquer arquivo; depois, leitura do receptor de trás para frente a partir do `.`.
  - **Arquivo sem nenhum `use`** (`rc_car.rs`): o import de `det` entra logo depois da documentação do módulo (`//!`).
  - **`rustfmt`:** o repositório já divergia do `rustfmt` antes desta tarefa; não foi rodado, para não espalhar diff alheio. Algumas linhas trocadas ficaram mais longas.

### Varredura obrigatória (núcleo §6)

1. Segurança: nada encontrado (`libm` é da rust-lang, MIT, já no lock via `bevy_math`).
2. Dado pessoal exposto: nada encontrado.
3. Performance com impacto de usuário: nada; benchmarks iguais.
4. Requisito ausente ou contradito pelo código: a skill `bevy-ball-physics` contradizia a nova regra do núcleo; corrigida nesta tarefa.
5. Gate que existe e não checa nada: nada encontrado; o lint foi visto acusar as 108 chamadas e a chamada provisória.

```json mentor:memoria
{
  "resultado": "Núcleo sem transcendental da std: 109 chamadas passaram por math::det (libm 0.2.16 sem arch); clippy.toml barra f64/f32::sin, powf, exp e afins (caminho de primitivo funciona); digests dos 8 sorteios mudaram de propósito; energia, determinismo nativo e 110 sorteios sem pulo mantidos; desempenho igual.",
  "aprendizados": [
    "disallowed-methods aceita caminho de método de primitivo (f64::sin) e o clippy aponta o nome do método, não o início do receptor.",
    "Trocar chamadas guiado pelas posições do clippy, em passadas até zerar, resolve chamadas aninhadas sem parser de Rust.",
    "A libm não custou desempenho mensurável no globo nem no sorteio (razões 0,286 e 0,31 contra orçamento 0,5).",
    "powi(2) e powi(3) por multiplicação na ordem do __powidf2 dão os mesmos bits de x*x e x*(x*x)."
  ],
  "limites_conhecidos": [
    "Igualdade entre x86_64 e wasm32 ainda não foi executada: é a F5.",
    "O lint não olha código de teste (gate sem --all-targets).",
    "O repositório não segue o rustfmt; linhas trocadas não foram reformatadas."
  ]
}
```
