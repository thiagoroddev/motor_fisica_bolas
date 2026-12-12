# Alterações Feitas — Implementação da Bola de Futsal Oficial (FIFA Quality Pro Size 4)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Futsal Oficial** ao projeto, convivendo em tempo real com a **Bola de Futebol de Campo**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_FUTSAL` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas FIFA/CBFS:
     - Massa: $0,420\text{ kg}$ ($420\text{ g}$)
     - Raio: $0,1003\text{ m}$ (Circunferência nominal $63,0\text{ cm}$)
     - Momento de inércia: $I = 0,002648\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,627$)
     - Pressão nominal: $0,70\text{ bar}$ ($70\text{ kPa}$)
     - Rigidez de membrana: $k_{\text{eff}} = 245.000\text{ N/m}^{1,34}$
     - Amortecimento viscoso de contato: $c = 36\text{ N}\cdot\text{s/m}$
     - Respiro / compressão máxima: $5,2\text{ cm}$
     - Coeficiente de rolamento: $C_{rr} = 0,032$ (quadra indoor de madeira/poliuretano)
2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** alterna instantaneamente entre Futebol de Campo e Futsal Oficial.
   - A alternância ajusta de imediato:
     - Perfil físico da bola (massa, inércia, raio, curvas de COR e arrasto);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm}$);
     - Materiais e texturas visuais (Campo = branco com costuras pretas; Futsal = amarelo vibrante com gomos azul marinho);
     - Faixa verde da régua milimétrica do FIFA Drop ($1,35\text{--}1,55\text{ m}$ no Campo; $0,55\text{--}0,65\text{ m}$ no Futsal);
     - Telemetria no HUD e registro de ápices.
   - O redimensionamento da sala foi remapeado para **`[9]`**.
3. **Calibração e Validação Automatizada por IA:**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark`) avalia ambas as categorias individualmente.
   - A bola de Futsal atingiu **91.6% de score** com aprovação em 8 de 8 critérios rigorosos:
     - Rebote FIFA 2m: **$0,563\text{ m}$** (alvo $0,55\text{--}0,65\text{ m}$)
     - Tempo de contato contínuo: **$12,14\text{ ms}$** (alvo $8,5\text{--}13,5\text{ ms}$)
     - Compressão no impacto: **$0,97\text{ cm}$** (alvo $0,9\text{--}1,8\text{ cm}$)
     - Rebote em câmara fria ($5^\circ\text{C}$): **$0,478\text{ m}$** (alvo $\ge 0,46\text{ m}$)
     - Rebote em queda alta 10m: **$2,72\text{ m}$** (alvo $2,0\text{--}3,6\text{ m}$)
     - Desvio Magnus lateral: **$1,95\text{ m}$** (alvo $1,0\text{--}3,0\text{ m}$)
     - Distância de parada no passe rasteiro: **$35,28\text{ m}$** (alvo $22\text{--}36\text{ m}$)

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::Futsal`, tabelas `FUTSAL_COR_LUT` e `FUTSAL_CD_LUT`, constante `CANONICAL_FUTSAL`, catálogo `ALL_BALL_PROFILES` e métodos de circunferência |
| `src/physics/ai_calibration.rs` | Adaptação dos critérios e limiares normativos por categoria de bola (Campo vs Futsal) |
| `src/physics/mod.rs` | Adição do teste unitário `test_futsal_normative_drop_and_ai_suite` |
| `src/main.rs` | Adição de `active_ball_index`, suporte a chaveamento visual e de materiais, remapeamento de teclas (`[B]`/`[0]` para bola, `[9]` para tamanho de sala), régua e telemetria adaptativa no HUD e exportação multi-bola no CLI `--benchmark` |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/8 - Bola de Futsal/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa, a ficha técnica de auditoria e este registro de alterações |
| `README.md` | Documentação dos novos atalhos e tabela comparativa de física |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física
cargo test

# Executa o benchmark headless para todas as bolas do catálogo gerando relatórios JSON
cargo run -- --benchmark

# Executa benchmark específico para Futsal
cargo run -- --benchmark --futsal

# Inicia o simulador visual 3D
cargo run
```
