# Alterações Feitas — Implementação da Bola de Golfe Oficial Competitiva (USGA / R&A)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Golfe Oficial Competitiva** ao projeto, convivendo em tempo real com as bolas de **Futebol de Campo**, **Futsal**, **Basquete** e **Tênis de Mesa**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_GOLF` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas USGA / The R&A:
     - Massa: $0,04560\text{ kg}$ ($45,60\text{ g}$, norma $\le 45,93\text{ g}$)
     - Raio: $0,02135\text{ m}$ ($2,135\text{ cm}$, diâmetro $42,70\text{ mm}$, norma $\ge 42,67\text{ mm}$, circunferência nominal $13,41\text{ cm}$)
     - Momento de inércia: $I = 8,5 \times 10^{-6}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,409$, esfera sólida multicamada de polibutadieno com capas ionoméricas densas)
     - Pressão interna: `PneumaticModel::NonPressurized` (sólida multicamada, não possui bexiga inflada)
     - Modelo de deformação: `DeformationModel::SolidViscoelasticCore` com rigidez de contato secante linear $k_{\text{secant}} = 1\,850\,000\text{ N/m}$, expoente $1,0$ e amortecimento histerético $\beta = 0,08$ (Allen et al. 2012)
     - Duração de choque: $t_c \approx 0,50\text{ ms}$ ($500\text{ \mu s}$ analítico / $0,535\text{ ms}$ aferido), reproduzindo a faixa dos ensaios de Allen et al. (2012)
     - Coeficiente de rolamento: $C_{rr} = 0,005$ em piso liso rígido e $\rho_{\text{roll}} = 0,120$ no *green* de golfe (Penner)
     - Aerodinâmica com covinhas (*dimples*): $Re_{\text{crisis}} \approx 85\,000\text{ a }100\,000$, $C_D$ caindo de $0,50$ para $0,22$ no vale da crise de arrasto, e sustentação Magnus com saturação $C_{L,\max} = 0,30$.
2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula entre as 5 modalidades:
     $$\text{Campo} \longrightarrow \text{Futsal} \longrightarrow \text{Basquete} \longrightarrow \text{Ping-Pong} \longrightarrow \text{Golfe} \longrightarrow \text{Campo}$$
   - A alternância ajusta de imediato:
     - Perfil físico da bola (massa de $45,6\text{ g}$, raio de $2,135\text{ cm}$, curvas de COR e arrasto de covinhas);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm} \to 2,0\text{ cm} \to 2,135\text{ cm}$);
     - Materiais e texturas visuais (Golfe = branco puro brilhante com acabamento acetinado de uretano/Surlyn, rugosidade $0,22$, reflectância $0,55$);
     - Faixa verde da régua milimétrica do drop test adaptada para o quique de golfe ($1,30\text{--}1,45\text{ m}$ em queda de 2.0m);
     - Telemetria no HUD e registro de ápices.
3. **Calibração e Validação Automatizada por IA (Score: 98.4% — 8/8 testes aprovados):**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --golf`) avalia a categoria de golfe com aprovação integral em todos os critérios USGA/R&A:
     - Rebote Padronizado 2m: **$1,371\text{ m}$** (alvo $1,380\text{ m}$ [$1,300\text{--}1,450\text{ m}$], erro $0,6\%$)
     - Tempo de choque contínuo: **$0,535\text{ ms}$** (alvo $0,500\text{ ms}$ [$0,400\text{--}0,650\text{ ms}$], erro $7,0\%$)
     - Compressão elástica no impacto: **$0,095\text{ cm}$** ($0,95\text{ mm}$, alvo $0,100\text{ cm}$ [$0,060\text{--}0,180\text{ cm}$], erro $4,9\%$)
     - Comportamento em câmara fria ($5^\circ\text{C}$): **$1,404\text{ m}$** (estável, sem câmara pneumática)
     - Rebote em queda alta 10m: **$6,009\text{ m}$** (alvo $6,000\text{ m}$ [$4,800\text{--}6,600\text{ m}$], erro $0,2\%$)
     - Pico de aceleração na volta (10m): **$9760,7\text{ G}$** (alvo $9500\text{ G}$ [$5000\text{--}14000\text{ G}$], erro $2,7\%$)
     - Desvio lateral por curva Magnus a 22m: **$0,363\text{ m}$** (alvo $0,360\text{ m}$ [$0,250\text{--}0,550\text{ m}$], erro $0,9\%$)
     - Distância de parada no concreto (10 m/s): **$94,35\text{ m}$** (alvo $95,0\text{ m}$ [$75,0\text{--}115,0\text{ m}$], erro $0,7\%$).

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::Golf`, tabelas `GOLF_COR_LUT` e `GOLF_CD_LUT`, constante `CANONICAL_GOLF` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adição dos limites e limiares normativos para golfe nos 5 testes da suíte headless |
| `src/physics/mod.rs` | Adição do teste unitário nº 10 `test_golf_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de golfe, ciclo de 5 bolas em `[B]`/`[0]`, suporte a `--golf` e `--golfe` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/5 - Bola de Golfe/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa, a ficha técnica de auditoria e este registro de alterações |
| `README.md` | Documentação da bola de golfe, tabela comparativa das 5 modalidades e comandos CLI |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física
cargo test

# Executa o benchmark headless para todas as bolas do catálogo gerando relatórios JSON
cargo run -- --benchmark

# Executa benchmark específico para Golfe
cargo run -- --benchmark --golf

# Inicia o simulador visual 3D
cargo run
```
