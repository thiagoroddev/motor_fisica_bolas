# Alterações feitas · Bola de Sorteio

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Registro executivo da `TASK-RF-025` (F2 do épico `TASK-RF-023`), em 15/11/2026.

## Resumo

A bola de sorteio entrou no motor e no simulador 3D como décima bola (`BallCategory::LotteryDraw`, `CANONICAL_LOTTERY_DRAW`), com os valores da pesquisa da F1. A suíte headless aprova os oito ensaios com score de 95,1%. A suíte inteira de testes passou (150 testes, nenhuma regressão).

**Uma peculiaridade exigiu mudança no solver**, aprovada pelo mantenedor durante a execução ("opção 1, cada bola tem sua peculiaridade"):
- **O problema:** o solver aplica a todas as bolas um ganho de restituição por amassamento (`squash_impulse_boost = 0.48`), pensado para a catapulta pneumática de bolas de ar. Como a bola de sorteio é macia, amassa 24% do raio na queda de 2 m, e o ganho levava a restituição de 0,800 para cerca de 0,843. Os rebotes de 2 m (1,436 m) e de 10 m (6,79 m) estouravam as faixas.
- **A correção:** `BallCondition::from_profile` zera o ganho só para a bola de sorteio, que é borracha maciça e não tem catapulta pneumática. As outras bolas seguem com 0,48.

**O que ficou como está.** O solver também multiplica a força por um endurecimento progressivo, `1 + 1,6 s + 4,5 s²`, com `s = δ/R`, aplicado a todas as bolas. Na bola de sorteio, ele deixa a compressão de 2 m em 5,9 mm (Hertz puro daria 6,85 mm) e o pico da queda de 10 m em cerca de 2.980 g. Esse efeito ficou porque tem amparo na pesquisa: esferas de borracha endurecem além de Hertz em grande deformação, e Wang et al. (2025) ajustam o expoente 5/2 (dossiê, arquivo 2, §2). Além disso, os resultados ficam dentro das faixas da F1.

## Arquivos

| Arquivo | O que mudou |
|---|---|
| `src/physics/profile.rs` | variante `LotteryDraw`, `LOTTERY_DRAW_COR_LUT`, `LOTTERY_DRAW_CD_LUT`, `CANONICAL_LOTTERY_DRAW` e registro em `ALL_BALL_PROFILES` |
| `src/physics/solver.rs` | `squash_impulse_boost` zerado para `LotteryDraw` em `BallCondition::from_profile` |
| `src/physics/ai_calibration.rs` | braços `LotteryDraw` nos ensaios da suíte |
| `src/physics/mod.rs` | `test_lottery_draw_normative_drop_and_ai_suite` |
| `src/main.rs` | flags `--bola-sorteio` e `--lottery-ball`, slug `lottery_draw`, materiais, troca [B]/[0] (índice 9), telemetria de ápice e régua de queda |
| `README.md` | introdução, comando, tecla e coluna na tabela comparativa |
| `telemetry/ai_calibration_report_lottery_draw.json` | novo relatório da suíte |
| `telemetry/ai_calibration_report.json` | último relatório gerado pelo benchmark |
| esta pasta | estrutura tripartite |

## Resultados da suíte headless

| Ensaio | Medido | Alvo [faixa] | Origem do alvo |
|---|---|---|---|
| Rebote na queda de 2 m | 1,249 m | 1,28 [1,19 a 1,42] m | sintetizado na F1 (tabela de restituição) |
| Tempo de contato na queda de 2 m | 3,07 ms | 3,2 [2,4 a 3,6] ms | Hertz, 50 a 60 Shore A, três relações dureza–módulo |
| Compressão máxima na queda de 2 m | 0,593 cm | 0,69 [0,52 a 0,77] cm | Hertz, idem |
| Rebote na câmara fria a 5 °C | 1,280 m | 1,28 [1,19 a 1,42] m | o motor não aplica temperatura a bola não pressurizada |
| Rebote na queda de 10 m | 4,82 m | 5,3 [4,4 a 6,0] m | tabela de restituição a 14 m/s (cerca de 0,73) |
| Pico de aceleração na queda de 10 m | 2.978 g | 1.900 [1.000 a 3.200] g | Hertz (fora da validade nessa deformação) |
| Curva por Magnus a 22 m | 0,336 m | 0,34 [0,20 a 0,57] m | **derivado do próprio modelo** (Magnus igual ao da Super Ball, hipótese) |
| Distância de parada, passe de 10 m/s em piso rígido | 98,5 m | 98 [80 a 120] m | **derivado do próprio modelo** (C_rr de 0,0026 a 0,0035) |

**Status:** `CALIBRATED_FIFA_PASS`, 8 de 8, score de 95,1%. Os dois alvos derivados do modelo não validam nada contra a realidade; eles prendem o comportamento atual contra regressão.

## Comandos

```bash
cargo run -- --benchmark --bola-sorteio
cargo run -- --bola-sorteio
cargo test test_lottery_draw_normative_drop_and_ai_suite
```

No Windows desta máquina, `MUJOCO_DYNAMIC_LINK_DIR` e o PATH com a `mujoco.dll` estão configurados no ambiente do usuário.
