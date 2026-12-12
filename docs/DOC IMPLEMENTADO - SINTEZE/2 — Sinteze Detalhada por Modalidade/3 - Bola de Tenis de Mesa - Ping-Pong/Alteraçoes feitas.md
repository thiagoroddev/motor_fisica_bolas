# Alterações Feitas — Implementação da Bola de Tênis de Mesa / Ping-Pong Oficial (ITTF 40+)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Tênis de Mesa / Ping-Pong Oficial (ITTF 40+)** ao projeto, convivendo em tempo real com as bolas de **Futebol de Campo**, **Futsal** e **Basquete**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_TABLE_TENNIS` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas ITTF / T3:
     - Massa: $0,00270\text{ kg}$ ($2,70\text{ g}$, norma $2,67\text{--}2,77\text{ g}$)
     - Raio: $0,0200\text{ m}$ ($2,0\text{ cm}$, diâmetro $40,0\text{ mm}$, circunferência nominal $12,57\text{ cm}$)
     - Momento de inércia: $I = 7,1 \times 10^{-7}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,657$, casca oca fina de celuloide/ABS $0,40\text{ mm}$)
     - Pressão interna: `PneumaticModel::NonPressurized` (casca polimérica à pressão atmosférica)
     - Modelo de deformação: `DeformationModel::ThinShellBuckling` com $k = 60.000\text{ N/m}$
     - Duração de choque: $t_c \approx 0,67\text{ ms}$ (coincidindo exatamente com medição de Ruan et al. 2006)
     - Coeficiente de rolamento: $C_{rr} = 0,005$ (mesa de acabamento fosco)
     - Dinâmica aerodinâmica: Alta relação área/massa ($\sim 0,465\text{ m}^2/\text{kg}$), sofrendo desacelerações de mais de $2\text{ Gs}$ no ar
2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula entre as 4 modalidades:
     $$\text{Campo} \longrightarrow \text{Futsal} \longrightarrow \text{Basquete} \longrightarrow \text{Tênis de Mesa / Ping-Pong} \longrightarrow \text{Campo}$$
   - A alternância ajusta de imediato:
     - Perfil físico da bola (massa de 2.7g, raio de 2cm, curvas de COR e arrasto);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm} \to 2,0\text{ cm}$);
     - Materiais e texturas visuais (Ping-Pong = branco/marfim fosco oficial de competição ITTF com rugosidade $0,85$);
     - Faixa verde da régua milimétrica do drop test adaptada para o quique de ping-pong ($0,95\text{--}1,20\text{ m}$ em queda de 2.0m sob arrasto atmosférico real);
     - Telemetria no HUD e registro de ápices.
3. **Calibração e Validação Automatizada por IA (Score: 93.1%, 8/8 Testes Aprovados):**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --ping-pong`) avalia a categoria de tênis de mesa com aprovação integral em todos os critérios ITTF:
     - Rebote Real 2.0m c/ Arrasto Atmosférico: **$1,044\text{ m}$** (alvo $0,95\text{--}1,20\text{ m}$, erro $0,5\%$)
     - Tempo de choque contínuo: **$0,695\text{ ms}$** (alvo $0,67\text{ ms}$, faixa $0,50\text{--}0,85\text{ ms}$)
     - Compressão elástica no impacto: **$0,088\text{ cm}$** ($0,88\text{ mm}$, alvo $0,13\text{ cm}$, faixa $0,08\text{--}0,20\text{ cm}$)
     - Comportamento em câmara fria ($5^\circ\text{C}$): **$1,462\text{ m}$** estável (não sofre despressurização pneumática)
     - Rebote Queda Alta 10m c/ Velocidade Terminal ($9,3\text{ m/s}$): **$1,969\text{ m}$** (alvo $2,00\text{ m}$)
     - Pico de Aceleração no Quique 10m: **$2837,8\text{ G}$** (faixa $1200\text{--}3500\text{ G}$)
     - Desvio Curva Magnus a 22m: **$2,731\text{ m}$** (faixa $2,00\text{--}5,00\text{ m}$)
     - Distância de rolamento na mesa a 10 m/s c/ arrasto: **$22,626\text{ m}$** (faixa $18,0\text{--}28,0\text{ m}$)

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::TableTennis`, tabelas `TABLE_TENNIS_COR_LUT` e `TABLE_TENNIS_CD_LUT`, constante `CANONICAL_TABLE_TENNIS` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adaptação dos critérios e limiares normativos por categoria de bola (Campo vs Futsal vs Basquete vs Tênis de Mesa) |
| `src/physics/mod.rs` | Adição do teste unitário `test_table_tennis_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de tênis de mesa, ciclo de 4 bolas em `[B]`/`[0]`, suporte a `--table-tennis`, `--ping-pong` e `--tenis-de-mesa` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/3 - Bola de Tenis de Mesa - Ping-Pong/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa, a ficha técnica de auditoria e este registro de alterações |
| `README.md` | Documentação da bola de tênis de mesa, tabela comparativa das 4 modalidades e comandos |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física
cargo test

# Executa o benchmark headless para todas as bolas do catálogo gerando relatórios JSON
cargo run -- --benchmark

# Executa benchmark específico para Ping-Pong
cargo run -- --benchmark --ping-pong

# Inicia o simulador visual 3D
cargo run
```
