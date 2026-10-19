# Ficha Técnica e Auditoria no Código — Bola de Tênis de Mesa / Ping-Pong Oficial

Esta ficha técnica documenta exatamente como a bola de **Tênis de Mesa / Ping-Pong Oficial (ITTF 40+ Plástica Moderna)** está modelada e parametrizada no código Rust (`src/physics/profile.rs`), quais fórmulas do motor físico incidem sobre ela e quais valores numéricos exatos são injetados em cada cálculo.

---

## 1. Ficha Geral de Características e Valores no Código

A constante global da bola está definida em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) como `CANONICAL_TABLE_TENNIS`:

| Propriedade no Código Rust | Valor Numérico | Unidade | Significado Físico / Norma |
| :--- | :--- | :--- | :--- |
| `category` | `BallCategory::TableTennis` | Enum | Identificador da categoria no motor |
| `name` | `"Tênis de Mesa / Ping-Pong Oficial (ITTF 40+)"` | Texto | Nome canônico de exibição na telemetria |
| `mass` | **`0.00270`** | $\text{kg}$ ($2,70\text{ g}$) | Centro exato da tolerância ITTF ($2,67\text{--}2,77\text{ g}$) |
| `radius` | **`0.0200`** | $\text{m}$ ($2,0\text{ cm}$) | Diâmetro $40,0\text{ mm}$ (Circunferência nominal $12,57\text{ cm}$) |
| `area` | **`0.0012566`** | $\text{m}^2$ | Área frontal da seção transversal $\pi R^2$ |
| `inertia_factor` ($\alpha$) | **`0.657`** | Adimensional | Relação de inércia da casca oca fina de $t = 0,40\text{ mm}$ ($\alpha = \frac{2}{5} \frac{R_e^5 - R_i^5}{R_e^3 - R_i^3} / R_e^2$) |
| `inertia` ($I$) | **`0.00000071`** ($7,1 \times 10^{-7}$) | $\text{kg}\cdot\text{m}^2$ | Momento de inércia $I = \alpha \cdot m R^2$ |
| `pneumatic` | `PneumaticModel::NonPressurized` | Enum | Casca esférica oca rígida à pressão ambiente |
| `typical_contact_time` | **`0.00067`** | $\text{s}$ ($0,67\text{ ms}$) | Duração experimental de impacto na mesa/aço (Ruan et al. 2006 a $1000\text{ Hz}$) |
| `max_visual_compression` | **`0.0020`** | $\text{m}$ ($2,0\text{ mm}$) | Deformação máxima antes do início de flambagem permanente da casca |
| `static_friction_base` ($\mu_s$) | **`0.30`** | Adimensional | Atrito estático com a mesa de madeira oficial envernizada |
| `kinetic_friction_base` ($\mu_k$) | **`0.25`** | Adimensional | Atrito cinético com a mesa de madeira |
| `tangential_restitution` ($e_t$) | **`0.00`** | Adimensional | Quique na mesa rígida não devolve deformação elástica tangencial |
| `rolling_resistance_base` ($C_{rr}$)| **`0.005`** | Adimensional | Mesa oficial de acabamento fosco liso |
| `axial_spin_decay_ground` | **`5.0`** | $\text{rad/s}^2$ | Frenagem rápida de spin em contato deslizante |
| `sleep_velocity_threshold` | **`0.05`** | $\text{m/s}$ | Limiar reduzido adaptado à massa ultraleve |

---

## 2. Tabelas Experimentais (LUTs) da Bola de Ping-Pong

### A) Tabela de Coeficiente de Restituição Normal (`TABLE_TENNIS_COR_LUT`)
Localizada em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):

$$e(v_n) \text{ em superfície de madeira rígida / aço a } 20^\circ\text{C}$$

| Velocidade de Impacto Normal ($v_n$) | COR Medido ($e$) | Altura de Rebote Teórica | Contexto Prático / Evidência |
| :--- | :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,920$ | — | Limite quase-estático |
| **$2,45\text{ m/s}$** | **$0,900$** | **$0,247\text{ m}$** (de $0,305\text{ m}$) | **Ensaio Oficial ITTF T3 em Bloco de Aço** ($305\text{ mm} \to 240\text{--}265\text{ mm}$) |
| **$5,00\text{ m/s}$** | $0,880$ | $1,20\text{ m}$ (de $1,55\text{ m}$) | Troca de bola de média distância |
| **$6,26\text{ m/s}$** | **$0,855$** | **$1,46\text{ m}$** (de $2,00\text{ m}$) | **Queda Padronizada 2,00m** |
| **$10,0\text{ m/s}$** | $0,800$ | $3,26\text{ m}$ (de $5,10\text{ m}$) | Ataque de forehand rápido |
| **$15,0\text{ m/s}$** | $0,720$ | $5,94\text{ m}$ (de $11,5\text{ m}$) | Ponto de transição pré-flambagem (Tian et al. 2024) |
| **$20,0\text{ m/s}$** | $0,620$ | $7,84\text{ m}$ (de $20,4\text{ m}$) | Smash potente de atleta profissional |
| **$25,0\text{ m/s}$** | $0,550$ | $9,65\text{ m}$ (de $31,9\text{ m}$) | Limiar de deformação e início de microfratura |
| **$35,0\text{ m/s}$** | $0,450$ | $12,65\text{ m}$ (de $62,4\text{ m}$) | Colapso plástico / esmagamento da casca |

---

### B) Tabela de Arrasto Aerodinâmico (`TABLE_TENNIS_CD_LUT`)
Localizada em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):

$$C_D(v) \text{ em ar ambiente padrão (Túnel de vento J-STAGE / Eur. J. Phys. 2016)}$$

| Velocidade Relativa do Ar ($v$) | $C_D$ Base | Regime Aerodinâmico / Comportamento |
| :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,46$ | Repouso |
| **$5,0\text{ m/s}$** ($18\text{ km/h}$) | $0,45$ | Troca suave sobre a mesa ($Re \approx 13\,000$) |
| **$10,0\text{ m/s}$** ($36\text{ km/h}$) | $0,43$ | Saque rápido ou bloqueio ($Re \approx 27\,000$) |
| **$15,0\text{ m/s}$** ($54\text{ km/h}$) | $0,41$ | Ataque clássico de topspin ($Re \approx 40\,000$) |
| **$25,0\text{ m/s}$** ($90\text{ km/h}$) | $0,38$ | Drive rápido / contra-ataque |
| **$35,0\text{ m/s}$** ($126\text{ km/h}$) | $0,35$ | Smash de alta velocidade ($Re \approx 90\,000$) |

---

## 3. Fórmulas que Incidem no Tênis de Mesa e Valores Aplicados

Abaixo está o detalhamento matemático das equações avaliadas pelo solver físico para a bola de tênis de mesa / ping-pong oficial:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,00270 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-0,026478},\, 0)\text{ N}$$
* *Nota:* A força peso é minúscula ($\sim 26,5\text{ mN}$), com uma das menores densidades seccionais do esporte mundial ($m/A = 2,148\text{ kg/m}^2$). Em consequência, o ar exerce influência dominante sobre todas as trajetórias.

---

### 2. Força de Arrasto Aerodinâmico em Regime Subcrítico Puro
* **Fórmulas:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,0012566\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,0007565}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,08}$
  * Regime sem crise de arrasto ($Re < 90\,000$, $C_D$ entre $0,46$ e $0,35$)
* **Exemplo Numérico:**
  * Em um ataque a $v = 15,0\text{ m/s}$ ($54\text{ km/h}$) com rotação pesada de $60\text{ rps}$ ($377\text{ rad/s}$):
    * $S_p = \frac{\omega R}{v} = \frac{377 \cdot 0,020}{15,0} = 0,5027$
    * $C_D = 0,410 + (0,08 \cdot 0,5027) = \mathbf{0,4502}$
    * $\|\vec{F}_{\text{drag}}\| = 0,0007565 \cdot (15,0)^2 \cdot 0,4502 = \mathbf{0,07663\text{ N}}$
    * **Desaceleração resultante:** $a = \frac{0,07663}{0,00270} = \mathbf{28,38\text{ m/s}^2} \approx \mathbf{2,89\text{ G}}$! A bola perde cerca de $30\%$ de velocidade linear ao cruzar o comprimento da mesa ($2,74\text{ m}$).

---

### 3. Força de Sustentação Magnus com Alta Intensidade Relativa
* **Fórmula:**
  $$C_L = \text{clamp}\left(C_{L,\max} \cdot (1 - e^{-S_p / s_{\text{char}}}),\; 0,0,\; 0,33\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,33}$
  * $s_{\text{char}} = \mathbf{0,35}$
* **Exemplo Numérico:**
  * Para o ataque de topspin ($v = 15,0\text{ m/s}$, $S_p = 0,5027$):
    * $C_L = 0,33 \cdot (1 - e^{-0,5027 / 0,35}) = 0,33 \cdot (1 - 0,2378) = \mathbf{0,2515}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,0007565 \cdot (15,0)^2 \cdot 0,2515 = \mathbf{0,04281\text{ N}}$
    * Em relação ao peso da bola ($0,02648\text{ N}$), a força Magnus é **$161,7\%$ da gravidade**! No topspin, essa força orientada para baixo gera aceleração vertical total de $a_y = 1,00\text{ G} + 1,62\text{ G} = \mathbf{2,62\text{ G}}$, curvando a trajetória para dentro do campo adversário.

---

### 4. Decaimento de Rotação no Ar e na Mesa
* **Fórmulas:**
  $$\text{No ar: } \frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{air}}} \quad (\tau_{\text{air}} = \mathbf{12,0\text{ s}})$$
  $$\text{Na mesa (deslizamento rotacional): } \frac{d\omega_y}{dt} = - \alpha_{\text{table}} \cdot \text{sign}(\omega_y) \quad (\alpha_{\text{table}} = \mathbf{5,0\text{ rad/s}^2})$$
* **Valores Aplicados:**
  * Durante o tempo típico de voo sobre a mesa ($t \approx 0,25\text{--}0,40\text{ s}$), a bola retém $e^{-0,30/12,0} \approx \mathbf{97,5\%}$ de sua rotação original.

---

### 5. Contato Estrutural de Casca Fina Oca (`ThinShellBuckling`)
* **Fórmulas:**
  $$F_n(\delta) = k_{\text{linear}} \cdot \delta \quad (\text{para } \delta \le \delta_{\text{buckling}})$$
  $$t_c \approx \pi \sqrt{\frac{m}{k_{\text{linear}}}}$$
* **Valores Aplicados:**
  * $k_{\text{linear}} = \mathbf{60.000,0\text{ N/m}}$
  * Limiar de flambagem plástica: $\delta_{\text{buckling}} = \mathbf{0,0028\text{ m}} = \mathbf{2,8\text{ mm}}$
  * Duração do choque calculada:
    $$t_c = \pi \sqrt{\frac{0,00270}{60\,000}} = \mathbf{0,666\text{ ms}}$$
  * Crava rigorosamente os $0,66\text{--}0,67\text{ ms}$ medidos por Ruan et al. (2006) com fotografia de alta velocidade.

---

### 6. Deformação Visual e Squash na GPU
* **Fórmulas:**
  $$\delta_{\max} = \min\left(0,0020,\, \sqrt{\frac{m v_n^2}{k_{\text{linear}}}}\right)$$
* **Valores Aplicados:**
  * Limite visual no vertex shader: $\delta_{\max} = \mathbf{0,0020\text{ m}} = \mathbf{2,0\text{ mm}}$ ($\approx 10\%$ do raio de $20\text{ mm}$).
* **Exemplo Numérico:** Em queda livre do teste ITTF de $305\text{ mm}$ ($v_n \approx 2,446\text{ m/s} \implies E_k = 0,00808\text{ J}$):
  $$\delta = \sqrt{\frac{2 \cdot 0,00808}{60000}} = \sqrt{2,69 \times 10^{-7}} \approx \mathbf{0,519\text{ mm}}$$
  A bola amortece quase sem esmagamento visual perceptível, comportando-se como casca esférica altamente rígida.

---

### 7. Impacto Oblíquo e Atrito com Mesa vs Borracha de Raquete
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de inércia: $I = \mathbf{7,10 \times 10^{-7}\text{ kg}\cdot\text{m}^2}$ ($\alpha = 0,657$)
  * Mesa Oficial Envernizada: $\mu_s = \mathbf{0,30}$, $\mu_k = \mathbf{0,25}$, $e_t = \mathbf{0,00}$
  * Borracha da Raquete (*Inverted Rubber*): $\mu_s \approx \mathbf{1,20}$, $\mu_k \approx \mathbf{0,90}$, $e_t = \mathbf{0,40}$
* **Efeito:** O baixo atrito da mesa permite que giros intensos deslizem e "escorreguem" com aceleração lateral ou aceleração para frente (no topspin), enquanto a borracha de alta aderência agarra a bola gerando rotações de até $120\text{ rps}$ ($750\text{ rad/s}$).

---

### 8. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento na Mesa
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,657}} = \frac{v_{\text{slip}}}{2,522} = \mathbf{0,3965 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem}} = C_{rr} g = 0,005 \cdot 9,80665 = \mathbf{0,0490\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $C_{rr} = \mathbf{0,005}$ (madeira compensada lisa de alta densidade).
  * Devido à baixíssima resistência ao rolamento, a desaceleração de rolamento puro é de apenas $\sim 0,05\text{ m/s}^2$; no entanto, a resistência do ar a $3\text{--}5\text{ m/s}$ sobre a mesa desacelera a bola a mais de $1,2\text{ m/s}^2$, demonstrando novamente a primazia aerodinâmica.

---

### 9. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia:** Em smashes a até $35\text{ m/s}$ ($126\text{ km/h}$) sobre uma mesa de espessura de $25\text{ mm}$, a bola percorre $0,146\text{ m}$ por frame a $240\text{ Hz}$ (mais de 7 vezes o seu próprio raio). O CCD analítico impede integralmente o atravessamento da mesa ou da rede.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Ping-Pong?

| O que você quer alterar no Ping-Pong? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica fora da norma ITTF T3 (240–265mm de 305mm)** | Ajustar o ponto de $2,45\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`TABLE_TENNIS_COR_LUT`) | Ajuste para `0.900` |
| **O smash amortece pouco no impacto violento** | Baixar o patamar de 25 a 35 m/s no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`TABLE_TENNIS_COR_LUT`) | Reduzir para `0.550 / 0.450` |
| **A bola faz curva de topspin fraca demais** | Aumentar $C_{L,\max}$ do Magnus | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`cl_max`) | Aumentar de `0.33` para `0.38` |
| **A bola perde velocidade rápido demais no ar** | Reduzir escala de arrasto | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`TABLE_TENNIS_CD_LUT`) | Reduzir pontos de $C_D$ |
| **Alternar para o Ping-Pong no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou selecione Ping-Pong |

