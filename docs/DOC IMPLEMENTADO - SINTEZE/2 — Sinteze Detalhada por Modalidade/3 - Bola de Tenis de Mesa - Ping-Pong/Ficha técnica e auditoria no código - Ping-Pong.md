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

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,00270 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-0,02648},\, 0)\text{ N}$$
* *Nota:* A força peso é diminuta ($\sim 26,5\text{ mN}$), o que faz as forças aerodinâmicas dominarem o comportamento em voo muito mais do que no futebol ou basquete!

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag)
* **Fórmula:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,0012566\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,0007565}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,08}$
* **Exemplo Numérico:**
  * Em um ataque a $v = 15\text{ m/s}$ ($54\text{ km/h}$) com rotação pesada de $60\text{ rps}$ ($377\text{ rad/s}$):
    * $S_p = \frac{\omega R}{v} = \frac{377 \cdot 0,020}{15} = 0,503$
    * $C_D = 0,41 + (0,08 \cdot 0,503) = \mathbf{0,450}$
    * $\|\vec{F}_{\text{drag}}\| = 0,0007565 \cdot (15)^2 \cdot 0,450 = \mathbf{0,0766\text{ N}}$
    * **Desaceleração resultante:** $a = \frac{F}{m} = \frac{0,0766}{0,00270} = \mathbf{28,37\text{ m/s}^2} \approx \mathbf{2,89\text{ Gs}}$! Isso explica por que a bola de ping pong perde quase $30\%$ de sua velocidade ao atravessar a mesa no ar!

---

### 3. Força de Sustentação Magnus (Topspin Curvado para a Mesa)
* **Fórmula:**
  $$C_L = \text{clamp}(C_{L,\max} \cdot (1 - e^{-S_p / s_{\text{char}}}),\; 0,0,\; 0,33)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L (\hat{\omega} \times \hat{v}_{\text{rel}})$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,33}$
  * $s_{\text{char}} = \mathbf{0,35}$
* **Exemplo Numérico:**
  * Para $S_p = 0,503$:
    * $C_L = 0,33 \cdot (1 - e^{-0,503 / 0,35}) = 0,33 \cdot (1 - 0,2376) = \mathbf{0,2516}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,0007565 \cdot (15)^2 \cdot 0,2516 = \mathbf{0,0428\text{ N}}$
    * Em relação ao peso da bola ($0,0265\text{ N}$), a força Magnus é **$161\%$ da gravidade**! No topspin, essa força aponta para baixo, curvando a bola com extrema agressividade para dentro da mesa.

---

### 4. Contato de Casca Fina e Duração do Choque (`ThinShellBuckling`)
* **Fórmula da Casca:**
  $$F_n(\delta) = k_{\text{linear}} \cdot \delta$$
* **Valores Aplicados:**
  * $k_{\text{linear}} = \mathbf{60\,000\text{ N/m}}$
  * Tempo de contato harmônico:
    $$t_c \approx \pi \sqrt{\frac{m}{k_{\text{linear}}}} = \pi \sqrt{\frac{0,00270}{60\,000}} = \mathbf{0,666\text{ ms}}$$
  * Crava rigorosamente a medição experimental com câmera ultra-lenta de **$0,66\text{ ms}$** de Ruan et al. (2006).

---

### 5. Decaimento de Rotação Aéreo e no Solo
* **Fórmula no Ar:** $\frac{d\omega}{dt} = - \frac{\omega}{\tau_{\text{air}}}$ com $\tau_{\text{air}} = \mathbf{12,0\text{ s}}$ ($\sim 4\%$ de perda em $0,5\text{ s}$ de voo).
* **Fórmula na Mesa:** $\frac{d\omega_y}{dt} = - 5,0\text{ rad/s}^2 \cdot \text{sign}(\omega_y)$.
