# Sala de Bolas 3D — Motor de Física e Calibrador Experimental (Rust + Bevy)

Ambiente interativo em **Rust + Bevy Engine (0.20)** para calibrar a física e a biomecânica de bolas
esportivas. A física roda num solver próprio, em dupla precisão (`f64` / `DVec3` / `DQuat`), no crate
`crates/nucleo_bolas`, que não depende do Bevy; o desenho interpola em `f32`.

## Bolas

São **10 bolas**, todas na sala principal e listadas em `ALL_BALL_PROFILES`
(`crates/nucleo_bolas/src/profile.rs`):

| # | Bola | Constante | Referência |
| :-: | :--- | :--- | :--- |
| 1 | Futebol de campo | `CANONICAL_FOOTBALL` | FIFA Quality Pro, tamanho 5 |
| 2 | Basquete | `CANONICAL_BASKETBALL` | FIBA tamanho 7 / NBA 29,5" |
| 3 | Tênis de mesa (ping-pong) | `CANONICAL_TABLE_TENNIS` | ITTF 40+ |
| 4 | Tênis de campo | `CANONICAL_TENNIS` | ITF tipo 2, pressurizada |
| 5 | Golfe | `CANONICAL_GOLF` | USGA / R&A, multicamada |
| 6 | Beisebol | `CANONICAL_BASEBALL` | MLB / NCAA / WBSC |
| 7 | Super Ball | `CANONICAL_SUPERBALL` | elastômero maciço (polibutadieno) |
| 8 | Futsal | `CANONICAL_FUTSAL` | FIFA Quality Pro, tamanho 4 |
| 9 | Vôlei indoor | `CANONICAL_VOLLEYBALL` | FIVB tamanho 5 |
| 10 | Bola de sorteio | `CANONICAL_LOTTERY_DRAW` | borracha natural maciça, 50 mm; sem norma de federação (alvos da `TASK-RF-024`) |

O número é o da pasta da bola em `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/`.

### Comparativo físico

Valores de `profile.rs`; em divergência, vale o código (ADR-009).

| Propriedade Física | Futebol de Campo (Size 5) | Futsal Oficial (Size 4) | Basquete Oficial (Size 7) | Tênis de Mesa / Ping-Pong (ITTF 40+) | Golfe Oficial (USGA / R&A) | Tênis de Campo (ITF Type 2) | Vôlei Indoor Oficial (FIVB Size 5) | Beisebol Oficial (MLB / NCAA / WBSC) | Super Ball Oficial (Zectron® / Polibutadieno) | Bola de Sorteio (borracha natural maciça) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Massa ($m$)** | $430\text{ g}$ ($0,430\text{ kg}$) | $420\text{ g}$ ($0,420\text{ kg}$) | $600\text{ g}$ ($0,600\text{ kg}$) | $2,70\text{ g}$ ($0,0027\text{ kg}$) | $45,6\text{ g}$ ($0,0456\text{ kg}$) | $57,7\text{ g}$ ($0,0577\text{ kg}$) | $270\text{ g}$ ($0,270\text{ kg}$) | $145\text{ g}$ ($0,145\text{ kg}$) | $49,5\text{ g}$ ($0,0495\text{ kg}$) | $66\text{ g}$ ($0,066\text{ kg}$) |
| **Raio ($R$) e Circunferência** | $11,0\text{ cm}$ ($C = 69,1\text{ cm}$) | $10,03\text{ cm}$ ($C = 63,0\text{ cm}$) | $12,0\text{ cm}$ ($C = 75,4\text{ cm}$) | $2,00\text{ cm}$ ($C = 12,57\text{ cm}$) | $2,135\text{ cm}$ ($C = 13,41\text{ cm}$) | $3,35\text{ cm}$ ($C = 21,05\text{ cm}$) | $10,5\text{ cm}$ ($C = 66,0\text{ cm}$) | $3,64\text{ cm}$ ($C = 22,87\text{ cm}$) | $2,35\text{ cm}$ ($C = 14,77\text{ cm}$) | $2,5\text{ cm}$ ($D = 50\text{ mm}$) |
| **Rebote Queda 2m (c/ Ar)** | **$1,35\text{--}1,55\text{ m}$** | **$0,55\text{--}0,65\text{ m}$** | **$1,05\text{--}1,25\text{ m}$** | **$0,95\text{--}1,20\text{ m}$** ($1,04\text{ m}$) | **$1,30\text{--}1,45\text{ m}$** ($1,37\text{ m}$) | **$1,00\text{--}1,20\text{ m}$** ($1,15\text{ m}$) | **$1,00\text{--}1,25\text{ m}$** ($1,15\text{ m}$) | **$0,62\text{--}0,80\text{ m}$** ($0,70\text{ m}$) | **$1,40\text{--}1,65\text{ m}$** ($1,57\text{ m}$) | **$1,25\text{ m}$** (alvo sintetizado $1,19\text{--}1,42\text{ m}$) |
| **Duração do Choque ($t_c$)** | $\approx 9,5\text{ ms}$ | $\approx 10,6\text{--}12,1\text{ ms}$ | $\approx 10,5\text{--}11,5\text{ ms}$ | $\approx 0,67\text{--}0,70\text{ ms}$ | $\approx 0,45\text{--}0,55\text{ ms}$ ($0,50\text{ ms}$) | $\approx 5,0\text{--}6,0\text{ ms}$ ($5,39\text{ ms}$) | $\approx 8,5\text{--}12,0\text{ ms}$ ($10,99\text{ ms}$) | $\approx 1,0\text{--}1,5\text{ ms}$ ($1,40\text{ ms}$) | $\approx 2,2\text{--}4,5\text{ ms}$ ($2,75\text{ ms}$) | $\approx 3,1\text{ ms}$ |
| **Rigidez / Deformação ($k$)** | $195.000\text{ N/m}^{1,38}$ | $245.000\text{ N/m}^{1,34}$ | $185.000\text{ N/m}^{1,30}$ | $60.000\text{ N/m}$ (Casca oca) | $1.850.000\text{ N/m}$ (Núcleo sólido) | $62.000\text{ N/m}^{1,30}$ (Membrana borracha) | $68.000\text{ N/m}^{1,30}$ (Membrana laminada) | $1.200.000\text{ N/m}$ (Núcleo enrolado) | $45.000\text{ N/m}^{1,32}$ (Elastômero maciço) | $52.700\text{ N/m}$ em $4\text{ mm}$, expoente $1,5$ (Hertz) |
| **Pressão Nominal ($P$)** | $0,90\text{ bar}$ ($13,1\text{ psi}$) | $0,70\text{ bar}$ ($10,1\text{ psi}$) | $0,55\text{ bar}$ ($8,0\text{ psi}$) | Não pressurizada | Não pressurizada | $0,83\text{ bar}$ ($12,0\text{ psi}$) | $0,31\text{ bar}$ ($4,50\text{ psi}$) | Não pressurizada | Não pressurizada | Não pressurizada (maciça) |
| **Coeficiente de Rolamento ($C_{rr}$)** | $0,008$ (liso) / $0,050$ (grama) | $0,032$ (quadra indoor) | $0,025$ (parquet de madeira) | $0,005$ (mesa ITTF) | $0,005$ (liso) / $0,120$ (green) | $0,028$ (hard court) / $0,055$ (saibro) | $0,020$ (taraflex/piso poliesportivo) | $0,026$ (infield/concreto) | $0,012$ (concreto rígido) | $0,003$ (histerese) |
| **Cores e Visual 3D** | Branco c/ gomos pretos | Amarelo vibrante c/ azul | Laranja/terracota c/ canais pretos | Branco opaco fosco ITTF | Branco pérola PBR c/ covinhas | Amarelo fluorescente c/ costura | Azul royal c/ amarelo Mikasa V200W | Couro branco c/ costuras vermelhas | Magenta vibrante glossy Wham-O | Amarelo-laranja c/ números escuros |

---

## Modos e comandos

São **6 modos**, todos no mesmo binário. A lista oficial de flags é a do `cargo run -- --help`. Cada
modo tem uma ficha com como rodar, teclas, código e regras (ADR-009).

| Modo | Comando | Bolas | Ficha |
| :--- | :--- | :--- | :--- |
| Sala de bolas | `cargo run` (ou `cargo run -- --futsal`, `--campo`, `--basquete`, `--ping-pong`, `--golfe`, `--tenis`, `--volei`, `--beisebol`, `--superball`, `--bola-sorteio` para abrir com essa bola) | todas, `B` alterna | [Sala de bolas](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/Modos/Sala de bolas.md>) |
| Cobrança de falta com chuteira | `cargo run -- --falta` | futebol de campo | [Cobrança de falta](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Cobranca de falta com chuteira.md>) |
| Desafio da falta | `cargo run -- --desafio` | futebol de campo | [Desafio da falta](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Desafio da falta.md>) |
| Bancada do carrinho RC | `cargo run -- --carrinho` | futebol de campo | [Carrinho RC](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Bancada do carrinho RC.md>) |
| Laboratório biomecânico | `cargo run -- --biomecanica` | futebol de campo | [Laboratório biomecânico](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/1- Bola de Futebol de Campo/Modos/Laboratorio biomecanico.md>) |
| Globo de sorteio | `cargo run --release -- --sorteio [--globos 1..7] [--arranjo linha\|anel\|arco]` | bola de sorteio | [Globo de sorteio](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md>) |
| Benchmark de engines (E11) | `cargo run --release -- --benchmark-engines --sem-vsync [--globos 1..7] [--preset minima\|media\|alta] [--tema claro]` | bola de sorteio | [Benchmark de engines](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Benchmark de engines.md>) |

Comandos sem janela:

| Comando | O que faz | Ficha |
| :--- | :--- | :--- |
| `cargo run -- --benchmark` (ou `--calibrate`, `--headless`, `--ai-eval`), com a flag de uma bola para rodar só ela | calibração das bolas contra as normas | [Sala de bolas](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/Modos/Sala de bolas.md>) |
| `cargo run --release -- --benchmark-globo` | CPU do globo de sorteio | [Globo de sorteio](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md>) |
| `cargo run --release -- --benchmark-contato` | CPU do contato entre bolas | [Globo de sorteio](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md>) |
| `cargo run --release -- --benchmark-sorteio` | sorteio completo: carga, mistura e capturas | [Globo de sorteio](<docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Modos/Globo de sorteio.md>) |
| `cargo run -- --help` | lista as flags | — |

## Testes e build

Cada tipo de compilação gera artefatos em um perfil/pasta diferente dentro de `target/`:

| Tipo de compilação | Comando | Onde grava / Quando usar |
| :--- | :--- | :--- |
| **Normal (debug)** | `cargo build` ou `cargo run` | `target/debug/` — compilação mais rápida para desenvolvimento e testes no dia a dia |
| **Otimizada (release)** | `cargo build --release` ou `cargo run --release -- ...` | `target/release/` — recomendada para `--sorteio` e benchmarks (física em tempo real) |
| **Workspace completo** | `cargo build --workspace` | `target/debug/` — compila `sala_bolas`, `nucleo_bolas`, `determinismo` e `nucleo_nativo` |
| **Tipos (check)** | `cargo check --workspace` | `target/debug/` — verifica tipos sem gerar binário final |
| **Lint (clippy)** | `cargo clippy --workspace -- -D warnings` | `target/debug/` — análise estática exigida pelos gates |
| **Testes** | `cargo test --workspace` | `target/debug/` — suíte de validação física (normas FIFA, FIBA, ITTF, USGA, ITF, FIVB) e atalhos |
| **Núcleo WebAssembly** | `cargo check -p nucleo_bolas --target wasm32-unknown-unknown` | `target/wasm32-unknown-unknown/` — exige `rustup target add wasm32-unknown-unknown` (uma vez); usado nos gates |
| **Conferência do núcleo nativo** | `cargo run --release -p nucleo_nativo --example conferir` | `target/release/` — valida o `nucleo_nativo` contra a referência |
| **Extensão Godot (`fisica_godot`)** | `node benchmark/engines/godot/preparar.mjs` | `target/lab-nativo/` — fora do workspace (`benchmark/engines/godot/extensao/`); só precisa rodar se alterar `fisica_godot` |
| **Determinismo (Node 18+)** | `node ferramentas/determinismo/comparar_alvos.mjs` | Compara alvos de determinismo entre crates (gate `determinismo`) |

Os comandos completos de cada gate ficam em `docs-mentor/contexto.json` (`gates`). O alvo wasm32 do núcleo está explicado em `docs-mentor/padroes-de-stack/rust.md`.

### Engines do benchmark e plataforma web (Bevy, Godot, Unity, Unreal, Babylon, Three)

Ficam fora do workspace principal e gravam seus builds em pastas separadas dentro de `target/`:

| Alvo | Compilar / Preparar | Rodar |
| :--- | :--- | :--- |
| **Núcleo nativo (E11)** | `node benchmark/construir.mjs` (ou `--android`) → `target/lab-nativo/` | `cargo run --release -p nucleo_nativo --example conferir` |
| **Servidor do benchmark (E11)** | — | `node benchmark/servidor/servir.mjs` (porta `8093`, recebe `POST /medida` e serve `/godot/`, `/unity/`, `/babylon/`, `/apk/` e `/nativo.html`) |
| **Godot Desktop / Android (E11)** | `node benchmark/engines/godot/preparar.mjs --exportar` → `benchmark/engines/godot/exportado/linux/`; com `--exportar --android` também `benchmark/servidor/web/apk/e11-godot.apk` (a extensão compila em `target/lab-nativo/`) | `benchmark/engines/godot/exportado/linux/e11-godot.x86_64 --preset=alta --globos=1 --vsync=0` |
| **Godot Web (E11)** | `node benchmark/engines/godot/preparar.mjs --exportar --web` → `benchmark/servidor/web/godot/` (só `--web` compila a extensão e não regera a página) | `http://127.0.0.1:8093/godot/index.html?preset=alta&globos=1` |
| **Unity 6.7 URP Desktop (E11)** | `node benchmark/engines/unity/preparar.mjs --exportar` → `benchmark/engines/unity/exportado/linux/` | `benchmark/engines/unity/exportado/linux/e11-unity.x86_64 --preset=alta --globos=1 --vsync=0` |
| **Unity 6.7 URP Android (E11)** | `node benchmark/engines/unity/preparar.mjs --android` → `benchmark/servidor/web/apk/e11-unity.apk` | Baixar `http://<IP-LAN>:8093/apk/e11-unity.apk` no celular e usar **Medir (70 s)** |
| **Unity 6.7 URP Web (E11)** | `node benchmark/engines/unity/preparar.mjs --web` → `benchmark/servidor/web/unity/` | `http://127.0.0.1:8093/unity/index.html?preset=alta&globos=1` (WebGPU; adicione `&webgl2=1` para WebGL2) |
| **Unreal 5.9 Desktop (E11)** | `node benchmark/engines/unreal/preparar.mjs --exportar` → `benchmark/engines/unreal/exportado/Linux/` (Shipping, ~712 MiB) | `benchmark/engines/unreal/exportado/Linux/E11Unreal.sh -preset=alta -globos=1` |
| **Babylon.js Web (E11)** | `node benchmark/engines/babylon/preparar.mjs` → `benchmark/servidor/web/babylon/` | `http://127.0.0.1:8093/babylon/index.html?preset=alta&globos=1` (WebGPU; adicione `&webgl2` para WebGL2) |
| **Three.js (Web / E2 legado)** | `node .mentor-saidas/spikes/e2-plataforma-web/codigo/construir.mjs` → `target/lab-e2/` | `node .mentor-saidas/spikes/e2-plataforma-web/codigo/servir.mjs` (porta `8091`) |

### Roteiro em ordem para medir todas as engines sem trava de FPS

Todas as engines abaixo compartilham os mesmos atalhos na janela: **`1` / `2` / `3`** (`Mínima` / `Média` / `Alta`), **`Q` / `E`** (`1` a `7` globos), **`M`** (música ON/OFF — manter igual entre todas para comparação justa) e **`Espaço`** (grava a medição padronizada de `70 s` em `benchmark/resultados/`).

#### Passo 0 · Subir o servidor de medidas (manter aberto em um terminal)

```bash
node benchmark/servidor/servir.mjs
```

#### Passo 1 · Bevy 0.20 Desktop (Vulkan, sem trava de FPS)

```bash
cargo run --release -- --benchmark-engines --sem-vsync --preset alta --globos 1
```

*(Na própria janela, você pode medir `1` globo em `Alta`/`Média`/`Mínima` com `3`/`2`/`1` + `Espaço`, depois apertar `Q` seis vezes até `7/7` e repetir `3`/`2`/`1` + `Espaço` — ou abrir direto com `--globos 7`. Para medir sem apertar nada, acrescente `--medir`: a rodada começa sozinha depois do aquecimento, grava e o app fecha.)*

#### Passo 2 · Godot 4.8 Desktop (`forward_plus` Vulkan, sem trava de FPS)

```bash
benchmark/engines/godot/exportado/linux/e11-godot.x86_64 --preset=alta --globos=1 --vsync=0
```

*(Meça pelo executável exportado, como Unity e Unreal. Se alterar o GDScript, a extensão ou o contrato, reexporte antes com `node benchmark/engines/godot/preparar.mjs --exportar`. Para depurar sem exportar: `godot --path benchmark/engines/godot/projeto -- --preset=alta --globos=1 --vsync=0`, que roda pelo binário do editor e não pelo executável final: para medir, use o exportado. Use `1`/`2`/`3`, `Q`/`E` e `Espaço` como no Bevy.)*

#### Passo 3 · Unity 6.7 URP Desktop (`urp_forward_plus` Vulkan, sem trava de FPS)

```bash
benchmark/engines/unity/exportado/linux/e11-unity.x86_64 --preset=alta --globos=1 --vsync=0
```

*(Para reproduzir o último sorteio gravado: `benchmark/engines/unity/exportado/linux/e11-unity.x86_64 --reproduzir --vsync=0`. Se alterar algum script C# ou shader, reexporte antes com `node benchmark/engines/unity/preparar.mjs --exportar`. Use `1`/`2`/`3`, `Q`/`E` e `Espaço` como no Bevy.)*

#### Passo 4 · Unreal 5.9 Desktop (Vulkan SM6, sem trava de FPS)

```bash
benchmark/engines/unreal/exportado/Linux/E11Unreal.sh -preset=alta -globos=1
```

*(Argumentos no estilo do Unreal, com um traço. O painel salvo fica em `~/.config/Epic/E11Unreal/Saved/E11Painel.json`: aperte `1`/`2`/`3` antes de medir, para sair do Personalizado. A medida grava sozinha pelo `node benchmark/registro.mjs`, sem o servidor. Se alterar o C++ ou o contrato, reexporte com `node benchmark/engines/unreal/preparar.mjs --exportar`; o primeiro preparo importa os modelos pelo editor e precisa do Unreal 5.9 instalado.)*

#### Passo 5 · Abrir no Chrome sem trava de FPS (VSync OFF no navegador)

> **Importante:** o `--user-data-dir=/tmp/chrome-bench` é obrigatório para criar uma instância isolada — sem ele, se já houver outro Chrome aberto, as flags de desbloqueio de FPS são ignoradas. **Rode uma engine web por vez** (fechando a aba 3D anterior) para não disputar GPU entre abas.

**5a · Godot 4.8 Web (`gl_compatibility` / WebGL2):**

```bash
google-chrome --disable-frame-rate-limit --disable-gpu-vsync --user-data-dir=/tmp/chrome-bench \
  "http://127.0.0.1:8093/godot/index.html?preset=alta&globos=1"
```

**5b · Babylon.js 9.39 Web — WebGPU (padrão no Chrome, sem `&webgl2`):**

*(No Linux, um `--user-data-dir` limpo não herda as `chrome://flags` do perfil pessoal; feche a janela anterior do `/tmp/chrome-bench` antes de rodar com `--enable-unsafe-webgpu --enable-features=Vulkan`.)*

```bash
google-chrome \
  --enable-unsafe-webgpu \
  --enable-features=Vulkan \
  --disable-frame-rate-limit \
  --disable-gpu-vsync \
  --user-data-dir=/tmp/chrome-bench \
  "http://127.0.0.1:8093/babylon/index.html?preset=alta&globos=1"
```

**5c · Babylon.js 9.39 Web — WebGL2 (forçado com `&webgl2`):**

```bash
google-chrome --disable-frame-rate-limit --disable-gpu-vsync --user-data-dir=/tmp/chrome-bench \
  "http://127.0.0.1:8093/babylon/index.html?preset=alta&globos=1&webgl2"
```

**5d · Unity 6.7 URP Web — WebGPU (padrão no Chrome, sem `&webgl2=1`):**

```bash
google-chrome \
  --enable-unsafe-webgpu \
  --enable-features=Vulkan \
  --use-angle=vulkan \
  --disable-frame-rate-limit \
  --disable-gpu-vsync \
  --user-data-dir=/tmp/chrome-bench \
  "http://127.0.0.1:8093/unity/index.html?preset=alta&globos=1"
```

**5e · Unity 6.7 URP Web — WebGL2 (forçado com `&webgl2=1`):**

```bash
google-chrome --disable-frame-rate-limit --disable-gpu-vsync --user-data-dir=/tmp/chrome-bench \
  "http://127.0.0.1:8093/unity/index.html?webgl2=1&preset=alta&globos=1"
```

*(Links diretos se o Chrome de benchmark já estiver aberto:)*
- **Godot Web:** `http://127.0.0.1:8093/godot/index.html?preset=alta&globos=1`
- **Babylon WebGPU:** `http://127.0.0.1:8093/babylon/index.html?preset=alta&globos=1`
- **Babylon WebGL2:** `http://127.0.0.1:8093/babylon/index.html?preset=alta&globos=1&webgl2`
- **Babylon Reproduzir:** `http://127.0.0.1:8093/babylon/index.html?reproduzir`
- **Unity WebGPU:** `http://127.0.0.1:8093/unity/index.html?preset=alta&globos=1`
- **Unity WebGL2:** `http://127.0.0.1:8093/unity/index.html?webgl2=1&preset=alta&globos=1`

*(Em cada URL, use `3`/`2`/`1` para `Alta`/`Média`/`Mínima`, `Q`/`E` para `1` a `7` globos e `Espaço` para gravar a rodada de `70 s`.)*

#### Passo 6 · Android no celular (via LAN com `servir.mjs` aberto no Passo 0)

- **Godot 4.8 Android:** `http://<IP-LAN>:8093/apk/e11-godot.apk` (reexportar: `node benchmark/engines/godot/preparar.mjs --exportar --android`)
- **Unity 6.7 URP Android (ARM64 Vulkan):** `http://<IP-LAN>:8093/apk/e11-unity.apk` (reexportar: `node benchmark/engines/unity/preparar.mjs --android`)

#### Passo 7 · Conferir resultados e painel comparativo

```bash
node benchmark/registro.mjs indice
```

O comparativo consolidado fica acessível em `http://127.0.0.1:8093/nativo.html` e gravado em `benchmark/resultados/indice.json`.

O build vai para o `target/` da raiz (ADR-007). O `.cargo/config.toml` grava no binário o caminho do
`libmujoco` de `vendor/` (usado pelo `--biomecanica`); ao mover o repositório, atualize esse caminho.

## Onde fica o código

- `crates/nucleo_bolas/`: a física, sem Bevy (ADR-008): perfis das bolas (`profile.rs`), solver,
  contato entre bolas, globo e ciclo do sorteio.
- `src/main.rs`: a sala de bolas e a escolha do modo pela linha de comando.
- `src/falta/`, `src/desafio/`, `src/carrinho/`, `src/biomecanica/`, `src/sorteio/`: um módulo por modo.
- `src/physics/`: o que precisa da plataforma (calibração, telemetria, MuJoCo); reexporta o núcleo.

### Modelo 3D do globo: de onde vem a malha

A malha do globo tem duas origens:
- **Partes modeladas à mão** no `.blend` do mantenedor, que fica **fora do git**, em
  `HD-Ubuntu/Documentos-ubuntu/globo3-catraca-completo-editato-th-2.8.1-atual.blend`. É o único `.blend`
  fonte, e não é editado à mão desde 01/12/2026.
- **Partes geradas por código** pelo script `ferramentas/blender/preparar_globo_th.py`, que também
  ajusta os materiais (mesa, rodízios, tubos, LEDs, cadeira da catraca…) e troca os parafusos e porcas
  que vieram de um addon do Blender por versões simples, com o mesmo lugar, tamanho e material: eram 57%
  dos triângulos do globo.

O script é o **gerador único**. Toda mudança visual na malha ou nos materiais do globo é feita nele, e
nunca no `.glb`:

```bash
blender --background --factory-startup --python-exit-code 1 --python ferramentas/blender/preparar_globo_th.py -- --entrada "<caminho do .blend acima>"
```

O `--entrada` é obrigatório. O resultado é `assets/sorteio/globo_stresa_th.glb`, que o app usa; a
auditoria do script falha se o globo passar de 120 mil triângulos. As versões para a web e para as
engines nativas (Babylon, Three, Godot, Unity, Unreal) são cópias dele: o
`.mentor-saidas/spikes/e2-plataforma-web/codigo/cena/preparar.mjs` só comprime. Cada engine pode
ajustar materiais em tempo de execução (por exemplo, a opacidade mínima do acrílico na web).

## Documentação

O diagrama mostra as pastas; o [mapa da documentação](docs-mentor/referencias.md) aponta cada
documento pela pergunta que ele responde. As regras de onde cada coisa mora estão na ADR-009
(`docs-mentor/decisoes/2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto.md`).

```mermaid
flowchart TD
    R["README.md<br/>visão geral: bolas, modos, comandos"]

    R --> D["docs/<br/>documentação do produto"]
    R --> M["docs-mentor/<br/>processo e decisões"]
    R --> B["benchmark/<br/>contrato do painel, esquema e resultados<br/>das engines, observações e o código do teste"]

    D --> S["DOC IMPLEMENTADO - SINTEZE/"]
    S --> S1["1 - Principios Fundamentais e Arquitetura/<br/>princípios e otimização"]
    S --> S2["2 — Sinteze Detalhada por Modalidade/<br/>uma pasta por bola + 0_Indice.md"]
    S2 --> SB["&lt;bola&gt;/<br/>síntese, ficha técnica, alterações"]
    SB --> SBM["&lt;bola&gt;/Modos/<br/>ficha de cada modo nascido da bola"]
    S2 --> S2M["Modos/<br/>modo de várias bolas (sala)"]
    S --> S3["3 - Catalogos gerais/<br/>desenho original das bolas"]
    S --> S4["4 - Sinteze motor e formulas/<br/>fórmulas do motor"]

    D --> P["Pesquisas/"]
    P --> PE["pesquisas-estruturadas/<br/>pesquisa-bolas, pesquisa-modos,<br/>pesquisa-fisica-geral"]
    P --> PI["pesquisas-iniciais-racunhos/<br/>rascunhos e textos de origem"]

    M --> MD["decisoes/<br/>ADRs: regras do projeto"]
    M --> MR["referencias.md<br/>mapa por pergunta"]
    M --> MP["padroes-de-stack/ e skills/<br/>como usar cada ferramenta"]
    M --> MT["tarefas/<br/>abertas, reserva, concluídas"]
    M --> MRa["rascunhos/<br/>análises, planejamentos, ideias"]
    M --> MO["requisitos/, invariantes.json,<br/>glossario.md, dividas/"]
```
