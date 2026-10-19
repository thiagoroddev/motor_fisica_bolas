# Ficha Técnica e Auditoria no Código — Bola de Basquete Oficial

Esta ficha técnica documenta exatamente como a bola de **Basquete Oficial (FIBA Size 7 Masculino / NBA 29.5" / NCAA)** está modelada e parametrizada no código Rust (`src/physics/profile.rs`), quais fórmulas do motor físico incidem sobre ela e quais valores numéricos exatos são injetados em cada cálculo.

---

## 1. Ficha Geral de Características e Valores no Código

A constante global da bola está definida em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) como `CANONICAL_BASKETBALL`:

| Propriedade no Código Rust | Valor Numérico | Unidade | Significado Físico / Norma |
| :--- | :--- | :--- | :--- |
| `category` | `BallCategory::Basketball` | Enum | Identificador da categoria no motor |
| `name` | `"Basquete Oficial (FIBA Size 7 / NBA 29.5\")"` | Texto | Nome canônico de exibição na telemetria |
| `mass` | **`0.600`** | $\text{kg}$ ($600\text{ g}$) | Centro da faixa regulamentar FIBA ($580\text{--}620\text{ g}$) e NBA ($22\text{ oz} \approx 623,7\text{ g}$) |
| `radius` | **`0.120`** | $\text{m}$ ($12,0\text{ cm}$) | Diâmetro $24,0\text{ cm}$ (Circunferência nominal $75,4\text{ cm}$, janela FIBA $750\text{--}770\text{ mm}$) |
| `area` | **`0.045239`** | $\text{m}^2$ | Área frontal da seção transversal $\pi R^2$ |
| `inertia_factor` ($\alpha$) | **`0.6297`** | Adimensional | Relação de inércia medida experimentalmente na patente Wilson US20160107046A1 |
| `inertia` ($I$) | **`0.005441`** | $\text{kg}\cdot\text{m}^2$ | Momento de inércia $I = \alpha \cdot m R^2$ |
| `p_nominal_bar` | **`0.55`** | $\text{bar}$ ($55\text{ kPa} \approx 8,0\text{ psi}$) | Centro exato da calibragem NBA ($7,5\text{--}8,5\text{ psi}$) e FIBA ($0,5\text{--}0,6\text{ bar}$) |
| `p_min_bar` / `p_max_bar` | `0.35` / `0.70` | $\text{bar}$ | Limites operacionais de pressão interna |
| `typical_contact_time` | **`0.0115`** | $\text{s}$ ($11,5\text{ ms}$) | Duração experimental de impacto contra tabela/piso (Okubo & Hubbard) |
| `max_visual_compression` | **`0.025`** | $\text{m}$ ($2,5\text{ cm}$) | Deformação máxima observada em impactos violentos |
| `static_friction_base` ($\mu_s$) | **`0.85`** | Adimensional | Atrito estático com quadra de madeira (parquet seco envernizado) |
| `kinetic_friction_base` ($\mu_k$) | **`0.65`** | Adimensional | Atrito cinético com madeira e dedos do arremessador |
| `tangential_restitution` ($e_t$) | **`0.32`** | Adimensional | Restituição elástica tangencial da cobertura granulada (*pebbled leather*) |
| `rolling_resistance_base` ($C_{rr}$)| **`0.025`** | Adimensional | Rolamento em parquet de madeira |
| `axial_spin_decay_ground` | **`1.5`** | $\text{rad/s}^2$ | Frenagem rotacional do giro vertical no piso |
| `sleep_velocity_threshold` | **`0.14`** | $\text{m/s}$ | Limiar para congelar repouso e otimizar CPU |

---

## 2. Tabelas Experimentais (LUTs) da Bola de Basquete

### A) Tabela de Coeficiente de Restituição Normal (`BASKETBALL_COR_LUT`)
Localizada em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):

$$e(v_n) \text{ em superfície de concreto/madeira rígida a } 0,55\text{ bar e } 20^\circ\text{C}$$

| Velocidade de Impacto Normal ($v_n$) | COR Medido ($e$) | Altura de Rebote Teórica | Contexto Prático / Evidência |
| :--- | :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,880$ | — | Limite quase-estático de drible suave |
| **$2,0\text{ m/s}$** | $0,880$ | $0,155\text{ m}$ (de $0,20\text{ m}$) | Drible baixo e controle de posse |
| **$3,0\text{ m/s}$** | $0,820$ | $0,309\text{ m}$ (de $0,46\text{ m}$) | Drible em velocidade de contra-ataque |
| **$4,0\text{ m/s}$** | $0,800$ | $0,522\text{ m}$ (de $0,82\text{ m}$) | Passe picado no chão (*bounce pass*) |
| **$5,94\text{ m/s}$** | **$0,767$** | **$1,06\text{ m}$** (de $1,80\text{ m}$) | **Ensaio Oficial FIBA** (janela regulamentar $1,035\text{--}1,085\text{ m}$) |
| **$6,26\text{ m/s}$** | **$0,760$** | **$1,16\text{ m}$** (de $2,00\text{ m}$) | **Queda Padronizada 2,00m** |
| **$10,0\text{ m/s}$** | $0,720$ | $2,64\text{ m}$ (de $5,10\text{ m}$) | Pancada forte na tabela (*backboard bank shot*) |
| **$20,0\text{ m/s}$** | $0,650$ | $8,62\text{ m}$ (de $20,4\text{ m}$) | Arremesso violento ou passe rápido rebatido |
| **$30,0\text{ m/s}$** | $0,580$ | $15,44\text{ m}$ (de $45,9\text{ m}$) | Impacto extremo com saturação viscoelástica |

---

### B) Tabela de Arrasto Aerodinâmico (`BASKETBALL_CD_LUT`)
Localizada em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):

$$C_D(v) \text{ com transição e crise de arrasto precoce por rugosidade superficial e canais (Zhang et al. 2026)}$$

| Velocidade Relativa do Ar ($v$) | $C_D$ Base | Regime Aerodinâmico / Comportamento |
| :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,52$ | Repouso |
| **$4,0\text{ m/s}$** ($14,4\text{ km/h}$) | $0,52$ | Subcrítico com esteira laminar ampla |
| **$5,5\text{ m/s}$** ($19,8\text{ km/h}$) | $0,42$ | Transição crítica induzida pela textura de relevo (*pebbles*) |
| **$7,0\text{ m/s}$** ($25,2\text{ km/h}$) | $0,36$ | Pós-crítico de arremesso médio |
| **$12,0\text{ m/s}$** ($43,2\text{ km/h}$) | $0,34$ | Passe longo de transição |
| **$20,0\text{ m/s}$** ($72,0\text{ km/h}$) | $0,32$ | Passe muito forte de beisebol (*baseball pass*) |
| **$30,0\text{ m/s}$** ($108,0\text{ km/h}$) | $0,30$ | Regime supercrítico extremo |

---

## 3. Fórmulas que Incidem no Basquete e Valores Aplicados

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,600 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-5,88399},\, 0)\text{ N}$$

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag)
* **Fórmula:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,045239\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,027234}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,15}$
* **Exemplo Numérico:**
  * Em um arremesso de $v = 8\text{ m/s}$ ($28,8\text{ km/h}$) com rotação dorsal (*backspin*) de $20\text{ rad/s}$ ($191\text{ RPM}$):
    * $S_p = \frac{\omega R}{v} = \frac{20 \cdot 0,120}{8} = 0,30$
    * $C_D = 0,36 + (0,15 \cdot 0,30) = \mathbf{0,405}$
    * $\|\vec{F}_{\text{drag}}\| = 0,027234 \cdot (8)^2 \cdot 0,405 = \mathbf{0,706\text{ N}}$ (desaceleração de $1,18\text{ m/s}^2$).

---

### 3. Força de Sustentação Magnus (Trajetória de Arremesso)
* **Fórmula:**
  $$C_L = \text{clamp}(C_{L,\max} \cdot (1 - e^{-S_p / s_{\text{char}}}),\; 0,0,\; 0,25)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L (\hat{\omega} \times \hat{v}_{\text{rel}})$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,25}$
  * $s_{\text{char}} = \mathbf{0,20}$
* **Exemplo Numérico:**
  * Para $S_p = 0,30$:
    * $C_L = 0,25 \cdot (1 - e^{-0,30 / 0,20}) = 0,25 \cdot (1 - 0,2231) = \mathbf{0,194}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,027234 \cdot (8)^2 \cdot 0,194 = \mathbf{0,338\text{ N}}$
    * Essa sustentação vertical ascendente alivia $\approx 5,7\%$ do peso da bola, produzindo a "queda suave" e o toque delicado no aro tão valorizados no arremesso clássico.

---

### 4. Contato Viscoelástico Normal Contínuo (Hunt-Crossley / Okubo & Hubbard)
* **Fórmulas:**
  $$k(P) = 45\,000 \cdot \left(\frac{P}{55}\right)^{0,33}$$
  $$F_n(\delta, \dot{\delta}) = \left(k \delta^{1,33} + c \dot{\delta}\right)^+$$
* **Valores Aplicados a Pressão Nominal ($P = 55\text{ kPa}$):**
  * $k = \mathbf{45\,000\text{ N/m}}$
  * $c = \mathbf{18,0\text{ N}\cdot\text{s/m}}$
  * Duração do choque: $t_c \approx \pi \sqrt{\frac{m}{k}} = \pi \sqrt{\frac{0,600}{45\,000}} = \mathbf{11,47\text{ ms}}$ (coincide rigorosamente com os $11\text{--}12\text{ ms}$ experimentais de Okubo & Hubbard).

---

### 5. Decaimento de Rotação Aéreo e no Solo
* **Fórmula no Ar:** $\frac{d\omega}{dt} = - \frac{\omega}{\tau_{\text{air}}}$ com $\tau_{\text{air}} = \mathbf{33,3\text{ s}}$ ($\sim 3\%/\text{s}$ de perda durante o voo).
* **Fórmula no Solo:** $\frac{d\omega_y}{dt} = - 1,5\text{ rad/s}^2 \cdot \text{sign}(\omega_y)$.
