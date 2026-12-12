# Alterações Feitas — Implementação da Super Ball Oficial (Zectron® / Polibutadieno)

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

Este documento registra todas as alterações arquiteturais, modificações no motor físico de simulação contínua e adições interativas implementadas para incorporar a **Super Ball Oficial (Zectron® / Polibutadieno)** ao projeto, coexistindo em tempo real com as bolas de **Futebol de Campo**, **Futsal**, **Basquete**, **Tênis de Mesa**, **Golfe**, **Tênis de Campo**, **Vôlei Indoor** e **Beisebol**.

---

## 1. Resumo Executivo

1. **Modelagem Físico-Matemática Completa:**
   - Incorporação do perfil canônico `CANONICAL_SUPERBALL` em `src/physics/profile.rs`, com base na patente original da Wham-O (`US Patent 3,241,834` de Norman H. Stingley) e nos estudos experimentais de Rod Cross (1999, 2002, 2007, 2010, 2014) e Tamiya (2010):
     - Massa: $0,0495\text{ kg}$ ($49,5\text{ g}$, centro da síntese canônica de $47,0\text{ mm}$; Cross 2002: $46,4\text{ g}$, Tamiya 2010: $52,5\text{ g}$)
     - Raio: $0,0235\text{ m}$ ($23,5\text{ mm}$, diâmetro $47,0\text{ mm}$, circunferência $14,77\text{ cm}$)
     - Momento de inércia: $I = 1,0934 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,400$, modelo de esfera homogênea sólida densa $\frac{2}{5} m R^2$ de polibutadieno com densidade $\rho = 910\text{ kg/m}^3$)
     - Modelo estrutural: `PneumaticModel::NonPressurized` com elastômero vulcanizado a alta pressão
     - Modelo de deformação: `DeformationModel::ElastomerPowerLaw` com rigidez de referência $k_{\text{ref}} = 45.000\text{ N/m}$ avaliada em $4,0\text{ mm}$, expoente não linear $1,32$ ($F \propto \delta^{1,32}$, Rod Cross 1999) e limite seguro de compressão de $6,0\text{ mm}$ (trava rígida em $7,5\text{ mm}$)
     - Duração de choque: $t_c \approx 2,75\text{--}3,3\text{ ms}$, reproduzindo os impactos instrumentados em placa e blocos rígidos
     - Coeficiente de rolamento: $C_{rr} = 0,012$ em piso rígido
     - Aerodinâmica de esfera lisa subcrítica: tabela de arrasto `SUPERBALL_CD_LUT` ($C_D = 0,47$ estável em regime laminar)
     - Sustentação Magnus: `MagnusModel::ExponentialSaturation` com $C_{L,\max} = 0,28$ e $s_{\text{char}} = 0,20$
     - Restituição tangencial elástica: $e_t = 0,55$ e atrito superficial $\mu_s = 0,60, \mu_k = 0,45$ (reproduzindo o efeito clássico de Garwin/Cross de reversão simultânea de rotação e velocidade horizontal, e *overspin* $R\omega_2 \approx 2 v_{x2}$).

2. **Alternância Dinâmica em Tempo Real (`[B]` ou `[0]`):**
   - No jogo e simulador 3D, pressionar as teclas **`[B]`** ou **`[0]`** agora circula entre as 9 modalidades oficiais:
     $$\text{Campo} \longrightarrow \text{Futsal} \longrightarrow \text{Basquete} \longrightarrow \text{Ping-Pong} \longrightarrow \text{Golfe} \longrightarrow \text{Tênis} \longrightarrow \text{Vôlei} \longrightarrow \text{Beisebol} \longrightarrow \mathbf{SuperBall} \longrightarrow \text{Campo}$$
   - A alternância ajusta instantaneamente:
     - Perfil físico da bola (massa de $49,5\text{ g}$, raio de $2,35\text{ cm}$, curvas de COR de alta resiliência e arrasto);
     - Escala dimensional 3D da malha ($11,0\text{ cm} \to 10,03\text{ cm} \to 12,0\text{ cm} \to 2,0\text{ cm} \to 2,135\text{ cm} \to 3,35\text{ cm} \to 10,5\text{ cm} \to 3,64\text{ cm} \to 2,35\text{ cm}$);
     - Materiais visuais PBR (corpo em magenta vibrante translúcido Wham-O com acabamento glossy `roughness: 0.18`, `metallic: 0.05` e faixas em violeta profundo);
     - Faixa da régua milimétrica do drop test adaptada para o quique ultrarresiliente da Super Ball ($1,40\text{--}1,65\text{ m}$ em queda de 2.0m);
     - Telemetria no HUD e registro de ápices.

3. **Calibração e Validação Automatizada por IA:**
   - A suíte de calibração (`cargo test` e `cargo run -- --benchmark --superball`) obteve score de **`92.4%`** com aprovação integral em todos os 8 critérios regulamentares:
     - Rebote Padronizado 2m: medido $1,570\text{ m}$ [PASS, janela $1,400\text{--}1,650\text{ m}$]
     - Tempo de choque contínuo: medido $2,753\text{ ms}$ [PASS, janela $2,200\text{--}4,500\text{ ms}$]
     - Compressão elástica no impacto: medido $0,560\text{ cm}$ [PASS, janela $0,300\text{--}0,650\text{ cm}$]
     - Comportamento em câmara fria ($5^\circ\text{C}$): medido $1,428\text{ m}$ [PASS, estabilidade térmica do elastômero sólido]
     - Rebote em queda alta 10m: medido $7,183\text{ m}$ [PASS, janela $5,500\text{--}7,800\text{ m}$]
     - Pico de aceleração na volta (10m): medido $2832\text{ G}$ [PASS, rigidez dinâmica com endurecimento elástico]
     - Desvio lateral por curva Magnus a 22m: medido $0,381\text{ m}$ [PASS, janela $0,250\text{--}0,700\text{ m}$]
     - Distância de parada no piso (10 m/s): medido $82,41\text{ m}$ [PASS, janela de atrito $50,0\text{--}110,0\text{ m}$].

---

## 2. Arquivos Modificados e Criados

| Arquivo | Natureza da Alteração |
| :--- | :--- |
| `src/physics/profile.rs` | Adição de `BallCategory::SuperBall`, tabelas `SUPERBALL_COR_LUT` e `SUPERBALL_CD_LUT`, constante `CANONICAL_SUPERBALL` e inclusão em `ALL_BALL_PROFILES` |
| `src/physics/ai_calibration.rs` | Adição dos limites e limiares normativos para Super Ball nos 5 testes da suíte headless |
| `src/physics/mod.rs` | Adição do teste unitário nº 14 `test_superball_normative_drop_and_ai_suite` |
| `src/main.rs` | Suporte a materiais visuais de Super Ball (elastômero glossy magenta e violeta), ciclo de 9 bolas em `[B]`/`[0]`, suporte a `--superball` e `--super-ball` no CLI |
| `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/7 - Super Ball/` | Estruturação da pasta oficial da modalidade contendo a síntese de pesquisa (`7 - Super Ball.md`), a ficha técnica de auditoria (`Ficha técnica e auditoria no código - Super Ball.md`) e este registro de alterações (`Alteraçoes feitas.md`) |
| `README.md` | Documentação da Super Ball Oficial, tabela comparativa das 9 modalidades e comandos CLI |

---

## 3. Comandos Úteis para Validação

```bash
# Executa todos os testes unitários da suíte de física (14 testes aprovados)
cargo test

# Executa o benchmark headless para a Super Ball gerando relatório JSON estruturado
cargo run -- --benchmark --superball

# Executa o simulador 3D inicializando diretamente na Super Ball
cargo run -- --superball
```
