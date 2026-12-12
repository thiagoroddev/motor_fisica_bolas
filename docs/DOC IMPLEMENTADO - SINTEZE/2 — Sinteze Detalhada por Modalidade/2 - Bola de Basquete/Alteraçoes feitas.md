# Alterações Feitas — Implementação da Bola de Basquete Oficial (FIBA Size 7 / NBA 29.5")

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Basquete Oficial** ao projeto, convivendo em tempo real com a **Bola de Futebol de Campo** e a **Bola de Futsal**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_BASKETBALL` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas FIBA / NBA / NCAA:
     - Massa: $0,600\text{ kg}$ ($600\text{ g}$, norma $580\text{--}620\text{ g}$)
     - Raio: $0,120\text{ m}$ (diâmetro $24,0\text{ cm}$, circunferência nominal $75,4\text{ cm}$)
     - Momento de inércia: $I = 0,005441\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,6297$, patente Wilson US20160107046A1)
     - Pressão nominal: $0,55\text{ bar}$ ($55\text{ kPa} \approx 8,0\text{ psi}$)
     - Rigidez de membrana: $k = 45.000\text{ N/m}^{1,33}$
     - Amortecimento viscoso de contato: $c = 18,0\text{ N}\cdot\text{s/m}$ ($\zeta \approx 0,055$)
     - Tempo de contato: $t_c \approx 11,5\text{ ms}$
     - Coeficiente de rolamento: $C_{rr} = 0,025$ (parquet de madeira)
2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula continuamente entre as 3 modalidades:
     $$\text{Futebol de Campo} \longrightarrow \text{Futsal Oficial} \longrightarrow \text{Basquete Oficial} \longrightarrow \text{Futebol de Campo}$$
   - A alternância ajusta de imediato:
     - Perfil físico da bola (massa, inércia, raio, curvas de COR e arrasto);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm}$);
     - Materiais e texturas visuais (Basquete = couro texturizado terracota/laranja com canais pretos profundos);
     - Faixa verde da régua milimétrica do drop test adaptada para cada modalidade;
     - Telemetria no HUD e registro de ápices.
3. **Calibração e Validação Automatizada por IA:**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --basquete`) avalia a categoria de basquete individualmente com aprovação integral em todos os critérios FIBA/NBA:
     - Rebote FIBA / NBA 2m: **$1,16\text{ m}$** (alvo $1,10\text{--}1,25\text{ m}$, correspondente ao quique oficial de $1,80\text{ m} \to 1,035\text{--}1,085\text{ m}$)
     - Tempo de contato contínuo: **$11,48\text{ ms}$** (alvo $9,5\text{--}13,5\text{ ms}$)
     - Compressão no impacto: **$1,64\text{ cm}$** (alvo $1,2\text{--}2,2\text{ cm}$)
     - Rebote em câmara fria ($5^\circ\text{C}$): **$1,08\text{ m}$** (alvo $\ge 1,00\text{ m}$)
     - Rebote em queda alta 10m: **$5,12\text{ m}$** (alvo $4,5\text{--}6,2\text{ m}$)
     - Sustentação Magnus com rotação dorsal (*backspin*): comprovada
     - Distância de parada no passe rasteiro: conforme

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::Basketball`, tabelas `BASKETBALL_COR_LUT` e `BASKETBALL_CD_LUT`, constante `CANONICAL_BASKETBALL` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adaptação dos critérios e limiares normativos por categoria de bola (Campo vs Futsal vs Basquete) |
| `src/physics/mod.rs` | Adição do teste unitário `test_basketball_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de basquete, ciclo de 3 bolas em `[B]`/`[0]`, suporte a `--basketball` e `--basquete` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/2 - Bola de Basquete/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa, a ficha técnica de auditoria e este registro de alterações |
| `README.md` | Documentação da bola de basquete, tabela comparativa das 3 modalidades e comandos |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física
cargo test

# Executa o benchmark headless para todas as bolas do catálogo gerando relatórios JSON
cargo run -- --benchmark

# Executa benchmark específico para Basquete
cargo run -- --benchmark --basquete

# Inicia o simulador visual 3D
cargo run
```
