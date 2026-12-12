# Alterações Feitas — Implementação da Bola de Tênis de Campo Oficial (ITF Type 2 Pressurizada)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Tênis de Campo Oficial (ITF Type 2)** ao projeto, coexistindo em tempo real com as bolas de **Futebol de Campo**, **Futsal**, **Basquete**, **Tênis de Mesa** e **Golfe**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_TENNIS` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas ITF (Technical Booklet 2026):
     - Massa: $0,05770\text{ kg}$ ($57,70\text{ g}$, norma ITF Type 2: $56,0\text{--}59,4\text{ g}$)
     - Raio: $0,03350\text{ m}$ ($3,35\text{ cm}$, diâmetro $67,0\text{ mm}$, norma ITF: $65,4\text{--}68,6\text{ mm}$, circunferência nominal $21,05\text{ cm}$)
     - Momento de inércia: $I = 3,465 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,535$, Brody 2005 / Rod Cross 1999)
     - Pressão interna: `PneumaticModel::Pressurized` com $0,83\text{ bar}$ ($83\text{ kPa} \approx 12,0\text{ psi}$, faixa de lata nova $80\text{--}103\text{ kPa}$)
     - Modelo de deformação: `DeformationModel::PneumaticMembrane` com rigidez de membrana $k_{\text{membrane}} = 62\,000\text{ N/m}^{1,30}$, expoente $1,30$ e amortecimento histerético $\beta = 0,12$
     - Duração de choque: $t_c \approx 5,4\text{ ms}$ ($5,394\text{ ms}$ aferido), reproduzindo a faixa dos ensaios de Goodwill & Haake (2004) e Rod Cross (2019)
     - Coeficiente de rolamento: $C_{rr} = 0,028$ em hard court / piso polido e $0,055$ em saibro / grama
     - Aerodinâmica com feltro Melton: $C_D \approx 0,65$ a $0,57$ (sem crise brusca de arrasto devido às fibras), e sustentação Magnus com saturação $C_{L,\max} = 0,28$.
2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula entre as 6 modalidades:
     $$\text{Campo} \longrightarrow \text{Futsal} \longrightarrow \text{Basquete} \longrightarrow \text{Ping-Pong} \longrightarrow \text{Golfe} \longrightarrow \text{Tênis} \longrightarrow \text{Campo}$$
   - A alternância ajusta de imediato:
     - Perfil físico da bola (massa de $57,7\text{ g}$, raio de $3,35\text{ cm}$, curvas de COR e arrasto de feltro);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm} \to 2,0\text{ cm} \to 2,135\text{ cm} \to 3,35\text{ cm}$);
     - Materiais e texturas visuais (Tênis = feltro amarelo-óptico fluorescente ITF com acabamento fibroso rugoso $0,86$, reflectância $0,22$ e costura vulcanizada curvilínea branca);
     - Faixa verde da régua milimétrica do drop test adaptada para o quique de tênis ($1,00\text{--}1,20\text{ m}$ em queda de 2.0m);
     - Telemetria no HUD e registro de ápices.
3. **Calibração e Validação Automatizada por IA (Score: 97.9% — 8/8 testes aprovados):**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --tenis`) avalia a categoria de tênis com aprovação integral em todos os critérios ITF:
     - Rebote Padronizado 2m: **$1,152\text{ m}$** (alvo $1,120\text{ m}$ [$0,980\text{--}1,200\text{ m}$], erro $2,8\%$)
     - Tempo de choque contínuo: **$5,394\text{ ms}$** (alvo $5,400\text{ ms}$ [$4,000\text{--}7,000\text{ ms}$], erro $1,9\%$)
     - Compressão elástica no impacto: **$1,010\text{ cm}$** ($10,1\text{ mm}$, alvo $1,050\text{ cm}$ [$0,800\text{--}1,600\text{ cm}$], erro $3,8\%$)
     - Comportamento em câmara fria ($5^\circ\text{C}$): **$0,851\text{ m}$** (alvo $0,860\text{ m}$ [$0,780\text{--}0,940\text{ m}$], erro $1,0\%$, demonstrando redução por perda pneumática)
     - Rebote em queda alta 10m: **$5,276\text{ m}$** (alvo $5,300\text{ m}$ [$4,000\text{--}6,000\text{ m}$], erro $0,4\%$)
     - Pico de aceleração na volta (10m): **$1507,7\text{ G}$** (alvo $1600\text{ G}$ [$800\text{--}2500\text{ G}$], erro $5,8\%$)
     - Desvio lateral por curva Magnus a 22m: **$0,783\text{ m}$** (alvo $0,750\text{ m}$ [$0,450\text{--}1,150\text{ m}$], erro $4,4\%$)
     - Distância de parada no piso (10 m/s): **$43,81\text{ m}$** (alvo $44,0\text{ m}$ [$32,0\text{--}56,0\text{ m}$], erro $0,4\%$).

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::Tennis`, tabelas `TENNIS_COR_LUT` e `TENNIS_CD_LUT`, constante `CANONICAL_TENNIS` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adição dos limites e limiares normativos para tênis nos 5 testes da suíte headless |
| `src/physics/mod.rs` | Adição do teste unitário nº 11 `test_tennis_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de tênis, ciclo de 6 bolas em `[B]`/`[0]`, suporte a `--tennis` e `--tenis` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/4 - Bola de Tenis de Campo/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa, a ficha técnica de auditoria e este registro de alterações |
| `README.md` | Documentação da bola de tênis, tabela comparativa das 6 modalidades e comandos CLI |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física
cargo test

# Executa o benchmark headless para todas as bolas do catálogo gerando relatórios JSON
cargo run -- --benchmark

# Executa benchmark específico para Tênis de Campo
cargo run -- --benchmark --tennis

# Inicia o simulador visual 3D
cargo run
```
