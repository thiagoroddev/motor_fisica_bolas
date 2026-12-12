# Alterações Feitas — Implementação da Bola de Beisebol Oficial (MLB / NCAA / WBSC)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Bola de Beisebol Oficial (MLB / NCAA / WBSC)** ao projeto, coexistindo em tempo real com as bolas de **Futebol de Campo**, **Futsal**, **Basquete**, **Tênis de Mesa**, **Golfe**, **Tênis de Campo** e **Vôlei Indoor**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_BASEBALL` em `src/physics/profile.rs`, com base em ensaios laboratoriais e normativas oficiais (MLB Official Baseball Rules 2026, Rule 3.01; WBSC 2025–2026; NCAA 2027–2028):
     - Massa: $0,145\text{ kg}$ ($145,0\text{ g}$, norma MLB/WBSC: $141,75\text{--}148,83\text{ g}$)
     - Raio: $0,0364\text{ m}$ ($36,4\text{ mm}$, diâmetro $72,8\text{ mm}$, circunferência $22,87\text{ cm} / 9,0\text{ in}$)
     - Momento de inércia: $I = 7,684 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,400$, modelo de esfera homogênea densa $\frac{2}{5} m R^2$ com núcleo de cortiça/borracha vulcanizada e 4 camadas concêntricas de fios de lã/algodão)
     - Modelo estrutural: `PneumaticModel::NonPressurized` com núcleo sólido enrolado (*wound core*)
     - Modelo de deformação: `DeformationModel::SolidViscoelasticCore` com rigidez dinâmica secante $k_{\text{eff}} = 1.200.000\text{ N/m}$ ($1,2\text{ MN/m}$), expoente elástico $1,0$ e fator histerético $\beta = 0,25$ (Hendee et al. 1998 / Rod Cross 2011)
     - Duração de choque: $t_c \approx 1,1\text{--}1,4\text{ ms}$, reproduzindo os impactos instrumentados em placa de aço e taco de Takashima et al. (2015) e Rod Cross (2011)
     - Coeficiente de rolamento: $C_{rr} = 0,026$ em piso rígido / terra batida de *infield*
     - Aerodinâmica de costuras planas (*flat/low seams* MLB): tabela de arrasto `BASEBALL_CD_LUT` ($C_D = 0,50$ no subcrítico descendo suavemente para $0,34\text{--}0,33$ em alta velocidade, Nathan 2008 / Kensrud et al. 2015)
     - Sustentação Magnus: `MagnusModel::ExponentialSaturation` com $C_{L,\max} = 0,35$ e $s_{\text{char}} = 0,22$ (Nathan 2008 / Cross 2011)
     - Decaimento de spin: constante de tempo aerodinâmica $\tau = 25,0\text{ s}$ e frenagem axial de pião no solo de $3,0\text{ rad/s}^2$.

2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula entre as 8 modalidades oficiais:
     $$\text{Campo} \longrightarrow \text{Futsal} \longrightarrow \text{Basquete} \longrightarrow \text{Ping-Pong} \longrightarrow \text{Golfe} \longrightarrow \text{Tênis} \longrightarrow \text{Vôlei} \longrightarrow \text{Beisebol} \longrightarrow \text{Campo}$$
   - A alternância ajusta instantaneamente:
     - Perfil físico da bola (massa de $145\text{ g}$, raio de $3,64\text{ cm}$, curvas de COR e arrasto de beisebol com costuras);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm} \to 2,0\text{ cm} \to 2,135\text{ cm} \to 3,35\text{ cm} \to 10,5\text{ cm} \to 3,64\text{ cm}$);
     - Materiais visuais PBR (corpo em couro bovino branco acetinado com rugosidade $0,55$ e costuras duplas em relevo vermelho algodão);
     - Faixa da régua milimétrica do drop test adaptada para o quique regulamentar de beisebol ($0,62\text{--}0,80\text{ m}$ em queda de 2.0m);
     - Telemetria no HUD e registro de ápices.

3. **Calibração e Validação Automatizada por IA:**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --baseball`) obteve score de **`95.4%`** com aprovação integral em todos os 8 critérios regulamentares:
     - Rebote Padronizado 2m: medido $0,702\text{ m}$ [PASS, janela $0,620\text{--}0,800\text{ m}$]
     - Tempo de choque contínuo: medido $1,402\text{ ms}$ [PASS, janela $1,000\text{--}1,500\text{ ms}$]
     - Compressão elástica no impacto: medido $0,126\text{ cm}$ [PASS, janela $0,100\text{--}0,200\text{ cm}$]
     - Comportamento em câmara fria ($5^\circ\text{C}$): medido $0,708\text{ m}$ [PASS, estabilidade de núcleo não-pressurizado]
     - Rebote em queda alta 10m: medido $3,113\text{ m}$ [PASS, janela $2,200\text{--}3,600\text{ m}$]
     - Pico de aceleração na volta (10m): medido $2463\text{ G}$ [PASS, rigidez dinâmica de núcleo sólido]
     - Desvio lateral por curva Magnus a 22m: medido $0,511\text{ m}$ [PASS, janela $0,350\text{--}0,700\text{ m}$]
     - Distância de parada no piso (10 m/s): medido $66,65\text{ m}$ [PASS, janela de atrito $40,0\text{--}75,0\text{ m}$].

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::Baseball`, tabelas `BASEBALL_COR_LUT` e `BASEBALL_CD_LUT`, constante `CANONICAL_BASEBALL` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adição dos limites e limiares normativos para beisebol nos 5 testes da suíte headless |
| `src/physics/mod.rs` | Adição do teste unitário nº 13 `test_baseball_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de beisebol (couro e costura vermelha), ciclo de 8 bolas em `[B]`/`[0]`, suporte a `--baseball` e `--beisebol` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/6 - Bola de Beisebol/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa (`6 - Bola de Beisebol.md`), a ficha técnica de auditoria (`Ficha técnica e auditoria no código - Beisebol.md`) e este registro de alterações (`Alteraçoes feitas.md`) |
| `README.md` | Documentação da bola de beisebol oficial, tabela comparativa das 8 modalidades e comandos CLI |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física (13 testes aprovados)
cargo test

# Executa o benchmark headless para a bola de beisebol gerando relatório JSON estruturado
cargo run -- --benchmark --baseball

# Executa o simulador 3D inicializando diretamente na bola de beisebol
cargo run -- --baseball
```
