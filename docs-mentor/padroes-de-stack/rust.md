# rust

Papel no projeto: Linguagem e compilador de sistemas para o motor físico de alta precisão · Versao: 1.97.1+ (Edition 2024)

## Decidido

- Use `f64` (`DVec3`, `DQuat`) para todos os cálculos de física, vetores e integrações no solver
- Mantenha zero-allocation (sem `Vec`, `String` ou `Box`) dentro do ciclo de substepping físico
- Trate divisões e aproximações numericamente com `clamp` defensivo para impedir `NaN` e panics
- Exponha perfis de bola como constantes estáticas imutáveis (`BallProfile`)
- Mantenha a suíte de testes determinística com tolerâncias numéricas explícitas

- No núcleo (`crates/nucleo_bolas`), o que vem da plataforma entra como argumento: relógio, bytes aleatórios, arquivo e ambiente (DIR-ADR-008-01). O `crates/nucleo_bolas/clippy.toml` proíbe essas chamadas, e o gate `tipos` compila o núcleo para `wasm32-unknown-unknown`

## Alvo wasm32 (núcleo)

- **`cargo check` no wasm32 não basta:** `std::time::Instant::now`, `SystemTime::now`, `std::fs` e `std::thread::spawn` compilam no `wasm32-unknown-unknown` e só falham ao executar (pânico ou erro). Quem barra é o lint (`disallowed_types`/`disallowed_methods` no `clippy.toml` do núcleo).
- **Relógio injetado:** o benchmark recebe `relogio: &dyn Fn() -> f64` (segundos, monotônico). Desktop: `let t0 = Instant::now(); &|| t0.elapsed().as_secs_f64()`. Web: `performance.now() / 1000`. Teste: `&|| 0.0`.
- **`clippy.toml` por crate:** o clippy usa o primeiro `clippy.toml` achado a partir da pasta do crate, subindo. O do núcleo esconde um da raiz, se um dia existir; nesse caso, copie as regras para o do núcleo.
- **Lint só no código de produção:** o gate é `cargo clippy --workspace -- -D warnings`, sem `--all-targets`. Os testes do núcleo (só nativos) podem usar `Instant` e `thread::scope`.
- **Transcendentais só por `math::det`** (DIR-ADR-008-02): `det::sin(x)`, `det::powf(a, b)`, `det::atan2(y, x)`, `det::hypot(a, b)`, `det::powi(x, n)`… no lugar de `x.sin()`, `a.powf(b)` etc. As da `std` chamam a biblioteca do sistema (glibc × libm do wasm) e podem ser dobradas pelo LLVM com a matemática da máquina que compila; a `libm` (sem o recurso `arch`) é Rust puro, igual em todo alvo. `sqrt`, `abs`, `floor`, `min`/`max` e as quatro operações são exatas pelo IEEE 754 e continuam como métodos. O `clippy.toml` do núcleo acusa `f64::sin` e afins (o caminho de primitivo funciona em `disallowed-methods`).
- **Testes do núcleo** podem usar as transcendentais da `std` para calcular o esperado com tolerância; comparação bit a bit só contra `math::det`.
- **Gate `determinismo`** (`node ferramentas/determinismo/comparar_alvos.mjs`, ~1,5 min; pede o alvo wasm32 e Node 18+): compara `referencia::CASOS` na referência, no nativo e no wasm32. Rode em toda mudança no núcleo. Se só um alvo divergir, é bug: não regrave os digests.
- **Flag de linker nativo** vai em `[target.'cfg(target_os = "linux")']` no `.cargo/config.toml`, não em `[build]`: o `rust-lld` do wasm32 recusa `-Wl,-rpath`, e só o link acusa.
- **Ainda não `#![no_std]`:** daria a garantia completa, mas `f64::sqrt`/`sin` precisam da `std`. Reavaliar depois da F3 do E1, com a `libm`.

## Por que

- Dupla precisão (`f64`) é indispensável para evitar desvios cumulativos de energia em sub-passos de $35\ \mu\text{s}$ no contato viscoelástico contínuo e saturação aerodinâmica.

## Nao usamos

- `f32` no solver de física: causa instabilidade numérica e perda de energia em impactos rápidos.
- Alocações dinâmicas no loop de substepping: geram fragmentação de memória e micro-engasgos.

## Exemplo curto

```rust
let sub_dt = total_dt / (substeps as f64);
let v_norm = vel.dot(plane_normal);
let cor_effective = compute_effective_cor(profile, cond, v_norm.abs());
```

## Revisar quando

- Se o solver de física for portado para shaders computacionais (Compute Shaders WGSL na GPU).
