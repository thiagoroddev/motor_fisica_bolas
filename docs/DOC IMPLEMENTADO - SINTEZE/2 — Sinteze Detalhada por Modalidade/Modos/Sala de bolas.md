# Modo sala de bolas (`cargo run`)

> **Bolas:** as 10 de `ALL_BALL_PROFILES` (`crates/nucleo_bolas/src/profile.rs`), alternadas com `B` ·
> **Código:** `src/main.rs` (sala, teclado, HUD), `src/physics/ai_calibration.rs` e
> `src/physics/telemetry.rs` (calibração e telemetria), física em `crates/nucleo_bolas/src/`

## Como rodar

```bash
# Sala com a bola de futebol de campo
cargo run

# Sala já com outra bola
cargo run -- --futsal        # ou --campo, --basquete, --ping-pong, --golfe, --tenis,
                             #    --volei, --beisebol, --superball, --bola-sorteio

# Calibração sem janela: as 10 bolas, ou só a bola da flag
cargo run -- --benchmark     # ou --calibrate, --headless, --ai-eval
cargo run -- --benchmark --volei
```

## O que é

Uma sala 3D para calibrar a física das bolas contra vídeos e normas. Ela solta, lança e chuta a bola
ativa, mede cada quique e deixa ajustar ao vivo as variáveis de impulso, rebote e arrasto. A física
roda em passo fixo de 240 Hz, em `f64`, e o desenho interpola em `f32`.

## Teclas

As letras, os números e as teclas de função seguem a posição física da tecla. `[`, `]`, `-`, `+` e `=`
são lidos pelo caractere que a tecla produz e funcionam em qualquer layout (inclusive ABNT2) e no
teclado numérico. Fonte: o sistema de teclado em `src/main.rs` e `handle_character_shortcuts`.

| Tecla | Ação |
| :--- | :--- |
| **`B`** ou **`0`** | Alterna a bola, na ordem de `ALL_BALL_PROFILES`: campo, futsal, basquete, ping-pong, golfe, tênis, vôlei, beisebol, Super Ball, sorteio |
| **`9`** | Alterna o tamanho da sala (3 × 3 m ou 6 × 8 m) |
| **`ESPAÇO`** | Solta ou lança a bola; com a física pausada, continua |
| **`R`** | Põe a bola na posição de mira e pausa, mostrando a linha tracejada de previsão |
| **`P`** | Pausa ou continua a física |
| **`T`** | Alterna entre sala fechada (teto e paredes) e céu aberto (altura até 200 m) |
| **`C`** | Alterna câmera lenta: 1x ↔ 0,25x |
| **`8`** | Alterna a câmera seguindo a bola |
| **`1` a `7`** | Presets: `1` queda padrão de 2 m · `2` falta com curva · `3` knuckleball · `4` trivela · `5` embaixadinha · `6` queda de 15 m fora da sala · `7` queda de 35 m fora da sala |
| **`E` / `Q`** | Sobe / desce a altura inicial (`Y`), até 200 m; com `SHIFT`, 4,5 vezes mais rápido |
| **`F` / `H`** | Move a posição inicial no eixo `X` (esquerda / direita), inclusive para fora da sala |
| **`V` / `N`** | Move a posição inicial no eixo `Z` (trás / frente), inclusive para fora da sala |
| **Setas** | Direção horizontal da mira (yaw) e ângulo vertical do lançamento (pitch) |
| **`W` / `S`** | Aumenta / diminui a velocidade do lançamento (0 a 50 m/s) |
| **`I` / `K`** | Aumenta / diminui o topspin (positivo) e o backspin (negativo), em RPM |
| **`L` / `J`** | Aumenta / diminui o sidespin, em RPM |
| **`O` / `U`** | Aumenta / diminui o gyrospin, em RPM |
| **`Z`** | Zera os três spins e a excentricidade do contato |
| **`TAB`** | Troca o modo de interação: soltar, lançar direto, peito do pé, chapa, trivela, bico, canela, coxa, raquete, taco (`InteractorTool::ALL`) |
| **`M`** | Alterna o agente entre adulto (75 kg) e criança (32 kg) |
| **`G`** | Alterna o piso entre concreto rígido e grama natural FIFA |
| **`Y`** | Alterna o contato entre contínuo viscoelástico e impulso instantâneo |
| **`X`**, **`F9`** ou **`F10`** | Oculta ou mostra o HUD |
| **`F1` / `F2`** | Diminui / aumenta `cor_scale` (elasticidade geral do quique) |
| **`F3` / `F4`** | Diminui / aumenta `high_speed_cor_loss_scale` (perda de COR em quedas altas e chutes fortes) |
| **`F5` / `F6`** | Diminui / aumenta `drag_scale` (arrasto do ar e velocidade terminal) |
| **`F7` / `F8`** | Diminui / aumenta `squash_impulse_boost` (impulso ganho na volta por amassamento) |
| **`[` / `]`** | Diminui / aumenta a pressão interna da bola (bolas pressurizadas) |
| **`-` / `+`** (ou `=`) | Divide / multiplica por 2 a velocidade da simulação, de 0,0625x a 2x; aparece na segunda linha do HUD |
| **`F11`** | Roda a bateria de calibração e salva `telemetry/ai_calibration_report.json` |
| **`F12`** | Exporta a telemetria da sessão (`latest_run.json`, `impacts_latest.csv`, `session_history.jsonl`) |
| **`A` / `D`** | Orbita a câmera ao redor da bola e da sala |
| **`PageUp` / `PageDown`** | Aproxima / afasta a câmera (1,5 m a 45 m) |

## Quedas de grande altura

Para comparar com vídeos de bolas soltas de prédios, arquibancadas ou guindastes:

1. **`6`** põe a bola fora da sala (`X = +4,5 m`) a 15 m de altura, com céu aberto e a câmera
   seguindo a bola. **`7`** faz o mesmo a 35 m (cerca de 11 andares).
2. Para escolher a posição: **`T`** liga o céu aberto, **`F`/`H`** e **`V`/`N`** movem a bola nos eixos
   `X` e `Z`, e **`E`/`Q`** ajustam a altura de 0 a 200 m.
3. **`8`** faz a câmera acompanhar a queda, e **`PageDown`/`PageUp`** afastam ou aproximam.
4. **`ESPAÇO`** solta.

## Qual variável mexer se o quique parecer estranho

Quando uma queda de 10 a 50 m parece errada comparada a vídeos reais, a causa está numa destas três
variáveis, todas ajustáveis ao vivo:

- **Perda de COR em alta velocidade** (`high_speed_cor_loss_scale`, `F3`/`F4`). Bola pressurizada
  perde energia conforme a velocidade de impacto: a 6,26 m/s (queda de 2 m) o COR é alto; perto de
  20 m/s (queda de 25 m) cai bastante. "Quica pouco de muito alto" pede `F3`; "quica alto demais"
  pede `F4`. No código: as LUTs `*_COR_LUT` em `crates/nucleo_bolas/src/profile.rs` e
  `compute_effective_cor` em `crates/nucleo_bolas/src/solver.rs`.
- **COR geral e pressão** (`cor_scale`, `F1`/`F2`, e `[`/`]`). Mudam o impulso normal
  $|\vec{J}_n| = m (1 + e) v_{\text{imp}}$ em todas as velocidades. O preset `1` (2 m em piso rígido)
  mostra na régua a faixa da norma de cada bola. No código: as LUTs de COR e
  `PneumaticModel::Pressurized` em `profile.rs`.
- **Arrasto** (`drag_scale`, `F5`/`F6`). No código: as LUTs `*_CD_LUT` em `profile.rs`.

## Onde gravar os valores definitivos

Achado no teclado o comportamento igual ao vídeo, os valores vão para o código:

- `crates/nucleo_bolas/src/profile.rs`: as constantes `CANONICAL_*` de cada bola e as LUTs de COR e de
  arrasto.
- `crates/nucleo_bolas/src/solver.rs`: aerodinâmica (`evaluate_aerodynamics`), impacto oblíquo
  (`resolve_oblique_impact`), contato contínuo com planos (`step_continuous_plane_contacts`) e
  rolamento (`step_ground_rolling_and_sleep`).
- `crates/nucleo_bolas/src/interactor.rs`: adulto e criança, partes do pé, raquete e taco.
- `crates/nucleo_bolas/src/ball_contact.rs` e `crates/nucleo_bolas/src/scene.rs`: contato entre bolas
  (`PairSpring`, `tangential_spring_force`, `rolling_and_pivot_torque`) e o passo de cena com ilhas
  (`BallScene`). A decisão está na ADR `docs-mentor/decisoes/2026-11-15--contato-entre-bolas-no-passo-de-cena.md`.

## Calibração e telemetria

**Sem janela** (`--benchmark`, `--calibrate`, `--headless` ou `--ai-eval`): roda os 8 critérios de
calibração de cada bola (ou só da bola da flag), imprime a tabela (status, medido, alvo, tolerância,
erro e sugestão) e grava `telemetry/ai_calibration_report_<bola>.json` e
`telemetry/ai_calibration_report.json`.

**Na sala**, o terminal recebe eventos com prefixo fixo, para captura por script:

- `[AI_TELEMETRY:LAUNCH]`: posição, velocidade, rotação (RPM) e ferramenta do lançamento.
- `[AI_TELEMETRY:IMPACT]`: número do quique, velocidade de chegada e de saída, COR medido, tempo
  de contato, amassamento máximo e pico de aceleração em g.
- `[AI_TELEMETRY:APEX]`: altura máxima do rebote e distância percorrida.
- `[AI_TELEMETRY:SLEEP]`: distância final e tempo até a parada.

`F12` grava em `telemetry/`:

- `latest_run.json`: os parâmetros do último lançamento.
- `impacts_latest.csv`: colunas `bounce_index, t_contact_sec, v_in_ms, v_out_ms, effective_cor,
  contact_time_ms, max_compression_cm, peak_accel_g, is_continuous`.
- `session_history.jsonl`: histórico acumulado.

## Regras que não podem quebrar

- A física roda em `FixedUpdate` a 240 Hz, com 4 subpassos, em `f64`; o desenho só interpola (`f32`).
- Na sala, a escala de tempo multiplica o passo da física (`step_physics_fixed`): em câmera lenta
  cada subpasso fica menor. É diferente do globo, onde a câmera lenta não toca no passo (TASK-BG-005).
- A física vive em `crates/nucleo_bolas`, sem Bevy (ADR-008).

## Onde aprofundar

- Cada bola: a pasta dela em `2 — Sinteze Detalhada por Modalidade/` (ficha técnica e auditoria no código).
- Fórmulas: `../../4 - Sinteze motor e formulas/Catálogo Geral de Fórmulas do Motor de Física.md`
- Teste dos atalhos de caractere: `src/main.rs`, testes de `handle_character_shortcuts`.
