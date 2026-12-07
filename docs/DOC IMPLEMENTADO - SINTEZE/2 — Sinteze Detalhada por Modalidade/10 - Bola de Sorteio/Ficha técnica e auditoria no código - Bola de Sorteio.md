# Ficha técnica e auditoria no código · Bola de Sorteio

Espelho do que está no código depois da `TASK-RF-025` (15/11/2026). Escrita por último, como manda o ciclo da bola (decisão D1 do épico `TASK-RF-023`). Fonte dos valores: `crates/nucleo_bolas/src/profile.rs` (`CANONICAL_LOTTERY_DRAW`) e `crates/nucleo_bolas/src/solver.rs`. Origem física de cada valor: dossiê `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/`, arquivo 3.

## 1. Valores injetados em `CANONICAL_LOTTERY_DRAW`

| Campo | Valor no código | Unidade | Origem |
|---|---|---|---|
| `category` | `BallCategory::LotteryDraw` | — | variante nova |
| `name` | "Bola de Sorteio (Borracha Natural Maciça, 50 mm)" | — | — |
| `mass` | 0.066 | kg | declarado (Caixa) |
| `radius` | 0.025 | m | declarado (Caixa) |
| `area` | PI · 0.025² = 0.0019635 | m² | derivado |
| `inertia_factor` | 0.400 | — | esfera maciça homogênea (hipótese) |
| `inertia` | 0.400 · 0.066 · 0.025² = 1.65e-5 | kg·m² | derivado |
| `cor_vs_speed` | `LOTTERY_DRAW_COR_LUT` (§2) | — | hipótese ancorada |
| `sleep_velocity_threshold` | 0.03 | m/s | decisão de projeto |
| `typical_contact_time` | 0.0035 | s | Hertz a 55 Shore A |
| `max_visual_compression` | 0.0070 | m | Hertz a 55 Shore A |
| `static_friction_base` | 1.00 | — | borracha contra borracha (hipótese) |
| `kinetic_friction_base` | 0.85 | — | borracha contra borracha (hipótese) |
| `tangential_restitution` | 0.30 | — | Cross 2008, topo da faixa |
| `rolling_resistance_base` | 0.003 | — | histerese (Greenwood, Minshall e Tabor) |
| `axial_spin_decay_ground` | 40.0 | rad/s² × μ_k da superfície | torque de pivô de Hertz |
| `pneumatic` | `PneumaticModel::NonPressurized` | — | bola maciça |
| `deformation` | `ElastomerPowerLaw { k_ref: 52_700.0, delta_ref: 0.004, exponent: 1.5, soft_limit_m: 0.0075, hard_limit_m: 0.0130, damping_ratio_ref: 0.071 }` | — | Hertz a 55 Shore A |
| `drag` | `SpeedLUT { lut: LOTTERY_DRAW_CD_LUT, spin_drag_slope: 0.10 }` | — | Morrison 2013; inclinação por giro igual à Super Ball |
| `magnus` | `ExponentialSaturation { cl_max: 0.28, s_char: 0.20 }` | — | igual à Super Ball (hipótese) |
| `spin_decay_air` | `ExponentialTimeConstant { tau_sec: 20.0 }` | s | igual à Super Ball (hipótese) |
| `low_spin_wake` | `LowSpinWakeModel::None` | — | esfera lisa |

**Peculiaridade no solver:** em `BallCondition::from_profile`, `squash_impulse_boost` vale **0.0** para `LotteryDraw` e 0.48 para as outras bolas (§3, B).

## 2. Tabelas

**Restituição (`LOTTERY_DRAW_COR_LUT`):**

| v_n (m/s) | e | Contexto |
|---|---|---|
| 0.0 | 0.850 | limite de baixa velocidade |
| 1.0 | 0.850 | toques leves no globo |
| 2.0 | 0.845 | queda de cerca de 20 cm |
| 3.0 | 0.835 | queda de cerca de 46 cm |
| 4.5 | 0.820 | — |
| 6.26 | 0.800 | queda de 2 m |
| 10.0 | 0.760 | queda de cerca de 5 m |
| 15.0 | 0.720 | — |
| 20.0 | 0.690 | — |
| 27.0 | 0.650 | faixa normativa da lacrosse a 26,8 m/s |

**Arrasto (`LOTTERY_DRAW_CD_LUT`):** 0.45 (0 m/s), 0.41 (1), 0.40 (2), 0.39 (3), 0.39 (6), 0.40 (10), 0.41 (20 m/s). Esfera lisa subcrítica, Re de 3 mil a 67 mil.

## 3. Fórmulas que incidem sobre a bola

### A. Comuns a todas as bolas

1. **Gravidade:** F_g = m · g. Relação área/massa A/m = 0,0019635 / 0,066 = 0,0297 m²/kg.
2. **Arrasto com giro:** C_D = LUT(v) + `spin_drag_slope` · S, com S = ω · R / v; F_drag = ½ · ρ · v² · C_D · A. A 1 m/s, o arrasto vale cerca de 0,08% do peso; a 3 m/s, 0,65%.
3. **Magnus:** C_L = `cl_max` · (1 − e^(−S / `s_char`)); F_M = ½ · ρ · v² · C_L · A, perpendicular a v e a ω.
4. **Giro:**
   - no ar: dω/dt = −ω / `tau_sec`;
   - no piso: |ω_n| cai `axial_spin_decay_ground` × μ_k da superfície × dt a cada passo. A teoria dá α = (3π/16) · μ · m · g · a / I ≈ 33,5 · μ rad/s².
5. **Contato normal e deformação:** `ElastomerPowerLaw` vira F = k_power · δ^n · (1 + 1,6 s + 4,5 s²), com:
   - k_power = `k_ref` / `delta_ref`^(n − 1) = 52.700 / 0,004^0,5 ≈ 833.300 N/m^1,5;
   - n = 1,5;
   - s = δ / R (limitado a 0,65).

   O fator entre parênteses é o endurecimento progressivo do solver, aplicado a todas as bolas. Na volta, a força é e_retorno² vezes a elástica, com e_retorno vindo de `compute_effective_cor` (§3, B). Comparação na queda de 2 m:

   | Grandeza | Hertz puro | Motor |
   |---|---|---|
   | δ máxima | 6,85 mm | 5,93 mm |
   | Tempo de contato | 3,22 ms | 3,07 ms |

6. **Deformação visual:** a deformação enviada ao shader é limitada a `max_visual_compression` = 7,0 mm.
7. **Impacto oblíquo e atrito com superfícies:**
   - μ_s e μ_k do par são a média entre a base da bola e o μ da superfície;
   - a restituição tangencial é e_t = `tangential_restitution` × `tangential_retention` da superfície;
   - o impulso tangencial é limitado por Coulomb, e o torque sai de Δω = r × J / I.
8. **Deslizamento para rolamento e rolamento:**
   - a transição tira Δv = v_slip / (1 + 1/α), com α = 0,4;
   - a desaceleração de rolamento é C_rr · g, com C_rr = `rolling_resistance_base` × multiplicador da superfície × 1,0 (sem pressão), mais o arrasto residual do rolamento com C_D fixo de 0,35;
   - na suíte, a parada do passe de 10 m/s em piso rígido ocorre a 98,5 m.
9. **Detecção contínua:** `analytical_toi_sphere_plane` acha o instante de toque pelo raio. Abaixo de cerca de 7 m/s relativos, o avanço por subpasso (cerca de 7 mm) fica bem menor que o raio de 25 mm.

### B. Peculiares da bola de sorteio

- **Sem modelo termopneumático:** `NonPressurized` deixa a pressão em 0, e a temperatura não muda a restituição. O ensaio da câmara fria a 5 °C dá o mesmo rebote de 20 °C.
- **Restituição sem catapulta:** `compute_effective_cor` lê a tabela na velocidade normal de impacto. Ela aplica `high_speed_cor_loss_scale` e `cor_scale` (1,0 no perfil), limita entre 0,10 e 0,96 e multiplica pelo `cor_retention` da superfície. Na volta do contato contínuo, o solver soma o ganho por amassamento:
  - e_retorno = e_base + g · (1 − 0,45 · e_base);
  - g = `squash_impulse_boost` · (0,25 · s_max + 1,35 · max(s_max − 0,14, 0)).

  **Para a bola de sorteio, `squash_impulse_boost` = 0, então e_retorno = e_base.** Com o ganho de 0,48, a bola macia (s_max = 0,24 em 2 m) teria e de 0,843 em vez de 0,800.
- **Campos não lidos pelo solver:** `soft_limit_m` (7,5 mm) e `damping_ratio_ref` (0,071) estão no perfil por padrão e não mudam a simulação. `hard_limit_m` (13 mm) limita a penetração; na queda de 10 m, a deformação estimada fica perto de 10 mm, abaixo do limite.

## 4. Guia rápido de ajuste

| Sintoma | O que mudar | Onde |
|---|---|---|
| Rebote alto ou baixo em toda a faixa | valores de `LOTTERY_DRAW_COR_LUT` | `crates/nucleo_bolas/src/profile.rs` |
| Rebote alto só em quedas grandes | pontos de 10 a 27 m/s da tabela | `crates/nucleo_bolas/src/profile.rs` |
| Contato longo ou curto, bola mole ou dura | `k_ref` (de 39,8 a 104,6 kN/m pela faixa de dureza) ou `exponent` (de 1,3 a 2,5) | `crates/nucleo_bolas/src/profile.rs` |
| Bola some no piso em queda alta | `hard_limit_m` | `crates/nucleo_bolas/src/profile.rs` |
| Escorrega demais ou de menos nas paredes | `static_friction_base` e `kinetic_friction_base` (medição pendente, F5) | `crates/nucleo_bolas/src/profile.rs` |
| Giro no quique demais ou de menos | `tangential_restitution` | `crates/nucleo_bolas/src/profile.rs` |
| Rola longe demais ou para cedo | `rolling_resistance_base` | `crates/nucleo_bolas/src/profile.rs` |
| Pião no piso demora a parar | `axial_spin_decay_ground` | `crates/nucleo_bolas/src/profile.rs` |
| Ganho de restituição por amassamento indesejado ou necessário | braço `LotteryDraw` de `squash_impulse_boost` | `crates/nucleo_bolas/src/solver.rs`, `BallCondition::from_profile` |
| Alvos da suíte | braços `LotteryDraw` dos ensaios | `src/physics/ai_calibration.rs` |
