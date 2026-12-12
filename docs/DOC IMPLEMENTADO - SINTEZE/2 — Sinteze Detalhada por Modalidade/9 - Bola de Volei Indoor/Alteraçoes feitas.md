# Alterações Feitas — Implementação da Bola de Vôlei Indoor Oficial (FIVB Size 5)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Vôlei Indoor Oficial (FIVB Size 5)** ao projeto, coexistindo em tempo real com as bolas de **Futebol de Campo**, **Futsal**, **Basquete**, **Tênis de Mesa**, **Golfe** e **Tênis de Campo**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_VOLLEYBALL` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas FIVB (Official Volleyball Rules 2025–2028 e Homologation Protocol):
     - Massa: $0,270\text{ kg}$ ($270,0\text{ g}$, norma FIVB Size 5: $260\text{--}280\text{ g}$)
     - Raio: $0,1050\text{ m}$ ($10,50\text{ cm}$, diâmetro $21,0\text{ cm}$, circunferência regulamentar $66,0\text{ cm}$ [faixa $65\text{--}67\text{ cm}$])
     - Momento de inércia: $I = 1,905 \times 10^{-3}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,640$, casca laminada de microfibra não-tecida PU + bexiga de butil)
     - Pressão interna: `PneumaticModel::Pressurized` com $0,31\text{ bar}$ ($31,0\text{ kPa} \approx 4,50\text{ psi}$, faixa de homologação FIVB $29,4\text{--}31,9\text{ kPa}$)
     - Modelo de deformação: `DeformationModel::PneumaticMembrane` com rigidez de membrana $k_{\text{membrane}} = 68\,000\text{ N/m}^{1,30}$, expoente $1,30$ e amortecimento histerético $c = 13,5$
     - Duração de choque: $t_c \approx 10,0\text{ ms}$, reproduzindo os ensaios de impacto de Ho et al. (2015) e Schneider et al. (2019)
     - Coeficiente de rolamento: $C_{rr} = 0,020$ em piso esportivo / taraflex
     - Aerodinâmica com crise de arrasto de painéis: $C_D \approx 0,50$ no subcrítico caindo para $0,15$ na transição de $17\text{ a }22\text{ m/s}$ (Hong et al. 2020), recuperação para $0,185\text{--}0,20$ em alta velocidade
     - Instabilidade de esteira no saque flutuante: `LowSpinWakeModel::OrnsteinUhlenbeckForceRMS` ativo em $10\text{ a }25\text{ m/s}$ para spins $\le 8\text{ rad/s}$ ($F_{\text{RMS}} = 0,65\text{ N}$, $\tau = 0,15\text{ s}$).
2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula entre as 7 modalidades oficiais:
     $$\text{Campo} \longrightarrow \text{Futsal} \longrightarrow \text{Basquete} \longrightarrow \text{Ping-Pong} \longrightarrow \text{Golfe} \longrightarrow \text{Tênis} \longrightarrow \text{Vôlei} \longrightarrow \text{Campo}$$
   - A alternância ajusta de imediato:
     - Perfil físico da bola (massa de $270\text{ g}$, raio de $10,5\text{ cm}$, curvas de COR e arrasto de vôlei com float serve);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm} \to 2,0\text{ cm} \to 2,135\text{ cm} \to 3,35\text{ cm} \to 10,5\text{ cm}$);
     - Materiais visuais PBR inspirados na Mikasa V200W (painéis em azul royal e amarelo ouro com acabamento em couro sintético microfibra semi-mate);
     - Faixa da régua milimétrica do drop test adaptada para o quique normativo de vôlei ($1,00\text{--}1,25\text{ m}$ em queda de 2.0m);
     - Telemetria no HUD e registro de ápices.
3. **Calibração e Validação Automatizada por IA:**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --volleyball`) avalia a categoria de vôlei com aprovação integral em todos os critérios normativos FIVB:
     - Rebote Padronizado 2m: janela regulamentar $[1,000\text{--}1,250\text{ m}]$
     - Tempo de choque contínuo: janela experimental $[8,500\text{--}12,000\text{ ms}]$
     - Compressão elástica no impacto: janela $[1,100\text{--}2,200\text{ cm}]$
     - Comportamento em câmara fria ($5^\circ\text{C}$): redução pneumática pela lei dos gases ideais
     - Rebote em queda alta 10m: janela $[3,600\text{--}5,600\text{ m}]$
     - Pico de aceleração na volta (10m): janela de segurança $[250\text{--}700\text{ G}]$
     - Desvio lateral por curva Magnus a 22m: janela $[1,100\text{--}2,800\text{ m}]$
     - Distância de parada no piso (10 m/s): janela de atrito $[26,0\text{--}46,0\text{ m}]$.

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::Volleyball`, tabelas `VOLLEYBALL_COR_LUT` e `VOLLEYBALL_CD_LUT`, constante `CANONICAL_VOLLEYBALL` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adição dos limites e limiares normativos para vôlei nos 5 testes da suíte headless |
| `src/physics/mod.rs` | Adição do teste unitário nº 12 `test_volleyball_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de vôlei, ciclo de 7 bolas em `[B]`/`[0]`, suporte a `--volleyball` e `--volei` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/9 - Bola de Volei Indoor/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa, a ficha técnica de auditoria e este registro de alterações |
| `README.md` | Documentação da bola de vôlei indoor, tabela comparativa das 7 modalidades e comandos CLI |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física (12 testes)
cargo test

# Executa o benchmark headless para a bola de vôlei gerando relatório JSON
cargo run -- --benchmark --volleyball

# Executa o benchmark headless para todas as 7 bolas do catálogo
cargo run -- --benchmark
```
