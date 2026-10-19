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

Abaixo está o detalhamento matemático das equações avaliadas pelo solver físico para a bola de basquete oficial:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,600 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-5,88399},\, 0)\text{ N}$$
* *Nota:* A massa de $600\text{ g}$ combinada com o raio de $12\text{ cm}$ confere à bola alta inércia linear e angular, tornando o drible estável e previsível contra o parquet envernizado.

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag) e Crise por Rugosidade (*Pebbled Texture*)
* **Fórmulas:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,045239\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,027234}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,15}$
* **Exemplo Numérico:**
  * Em um arremesso de três pontos disparado a $v = 8,0\text{ m/s}$ ($28,8\text{ km/h}$) com backspin de $\omega = 20\text{ rad/s}$ ($191\text{ RPM}$):
    * $S_p = \frac{\omega R}{v} = \frac{20 \cdot 0,120}{8,0} = 0,300$
    * Na tabela `BASKETBALL_CD_LUT`, em $v = 8,0\text{ m/s}$, a textura granulada induz transição precoce para $C_D = 0,355$ (Zhang et al. 2026)
    * $C_D = 0,355 + (0,15 \cdot 0,300) = \mathbf{0,400}$
    * $\|\vec{F}_{\text{drag}}\| = 0,027234 \cdot (8,0)^2 \cdot 0,400 = \mathbf{0,697\text{ N}}$
    * Desaceleração aerodinâmica: $a = \frac{0,697}{0,600} \approx \mathbf{1,16\text{ m/s}^2}$ ($\approx 0,12\text{ G}$).

---

### 3. Força de Sustentação Magnus com Saturação (Backspin de Arremesso Suave)
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / s_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,25}$
  * $s_{\text{char}} = \mathbf{0,20}$
* **Exemplo Numérico:**
  * Para o arremesso com backspin clássico ($v = 8,0\text{ m/s}$, $\omega = 20\text{ rad/s}$, $S_p = 0,300$):
    * $C_L = 0,25 \cdot (1 - e^{-0,300 / 0,20}) = 0,25 \cdot (1 - e^{-1,50}) = 0,25 \cdot (1 - 0,2231) = \mathbf{0,1942}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,027234 \cdot (8,0)^2 \cdot 0,1942 = \mathbf{0,3385\text{ N}}$
    * Como o vetor $\vec{\omega} \times \vec{v}$ aponta para cima no backspin, essa sustentação ascendente anula **$5,75\%$ do peso da bola**, permitindo a clássica "queda macia" e menor ângulo de choque contra o aro.

---

### 4. Decaimento de Rotação no Ar e no Solo
* **Fórmulas:**
  $$\text{No ar: } \frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{air}}} \quad (\tau_{\text{air}} = \mathbf{33,3\text{ s}})$$
  $$\text{No solo (giro axial de pião): } \frac{d\omega_y}{dt} = - \alpha_{\text{ground}} \cdot \text{sign}(\omega_y) \quad (\alpha_{\text{ground}} = \mathbf{1,5\text{ rad/s}^2})$$
* **Valores Aplicados:**
  * Em um voo longo de arremesso parabólico ($t \approx 1,5\text{ s}$), a bola retém $e^{-1,5/33,3} \approx \mathbf{95,6\%}$ de seu giro inicial.
  * No solo, uma rotação axial de $15\text{ rad/s}$ é completamente extinta por atrito em $10\text{ segundos}$.

---

### 5. Modelo Termo-Pneumático e Modulação do COR (Gay-Lussac e Norma FIBA)
* **Fórmulas:**
  $$\Delta P(T) = (P_{\text{nom}} + P_{\text{atm}}) \cdot \beta \cdot (T - 20)$$
  $$e = \left[\text{LUT}(v_n) + 0,050 \cdot (P - 0,55) + 0,0015 \cdot (T - 20) - 0,02 \cdot \text{umidade}\right] \cdot \text{ret}_{\text{superfície}}$$
* **Valores Aplicados:**
  * $P_0 = \mathbf{0,55\text{ bar}}$ ($55,0\text{ kPa} \approx 8,0\text{ psi}$)
  * Sensibilidade à pressão: $\text{cor\_pressure\_slope} = \mathbf{+0,050\text{ / bar}}$
  * Coeficiente de dilatação térmica: $\beta = \mathbf{0,0034\text{ K}^{-1}}$
* **Exemplo Numérico:** Uma redução de calibragem de $8,0\text{ psi}$ ($0,55\text{ bar}$) para $6,5\text{ psi}$ ($0,45\text{ bar}$) diminui o COR em $\Delta e = -0,005$, baixando o rebote no teste de $1,80\text{ m}$ em $\approx 1,5\text{ cm}$, saindo da janela de conformidade FIBA ($1,035\text{--}1,085\text{ m}$).

---

### 6. Contato Viscoelástico Normal Contínuo e Squash na GPU (Hunt-Crossley / Okubo & Hubbard)
* **Fórmulas:**
  $$k_{\text{eff}} = k_{\text{membrane}} \cdot \left[1 + \alpha_p \left(\frac{P}{0,55} - 1\right)\right]$$
  $$F_n(\delta, \dot{\delta}) = k_{\text{eff}} \cdot \delta^{1,33} + c \cdot \delta^{1,33} \cdot \dot{\delta}$$
  $$\delta_{\max} = \min\left(0,025,\, \left[\frac{2,33 \cdot E_{\text{cin,normal}}}{k_{\text{eff}}}\right]^{\frac{1}{2,33}}\right)$$
* **Valores Aplicados:**
  * $k_{\text{membrane}} = \mathbf{45.000,0\text{ N/m}^{1,33}}$
  * $\alpha_p = \mathbf{0,75}$
  * $c = \mathbf{18,0\text{ N}\cdot\text{s/m}}$
  * Compressão máxima visual na GPU: $\delta_{\max} = \mathbf{0,025\text{ m}} = \mathbf{2,5\text{ cm}}$
* **Concordância Experimental:**
  * Duração do choque calculada: $t_c \approx \pi \sqrt{\frac{m}{k}} = \pi \sqrt{\frac{0,600}{45\,000}} = \mathbf{11,47\text{ ms}}$
  * Reproduz rigorosamente os $11,0\text{ a }12,0\text{ ms}$ medidos por Okubo & Hubbard em impactos instrumentados de basquete.

---

### 7. Impacto Oblíquo e Atrito com Parquet, Tabela e Aro
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de inércia: $I = \mathbf{0,005441\text{ kg}\cdot\text{m}^2}$ ($\alpha = 0,6297$)
  * Madeira Parquet Seco: $\mu_s = \mathbf{0,85}$, $\mu_k = \mathbf{0,65}$, $e_t = \mathbf{0,32}$
  * Tabela de Vidro / Acrílico: $\mu_s = 0,60$, $\mu_k = 0,40$, $e_t = 0,35$
  * Aro Metálico com Tinta Epóxi: $\mu_s = 0,55$, $\mu_k = 0,38$, $e_t = 0,25$
* **Efeito no Drible:** O elevado atrito com o piso envernizado ($\mu_s = 0,85$) converte eficientemente velocidade horizontal em rotação dorsal ao quicar, fazendo o drible retornar obedientemente às mãos do condutor.

---

### 8. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento no Parquet
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,6297}} = \frac{v_{\text{slip}}}{2,588} = \mathbf{0,3864 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem}} = C_{rr} g = 0,025 \cdot 9,80665 = \mathbf{0,2452\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $C_{rr} = \mathbf{0,025}$
  * Um passe picado lançado rasteiro a $8,0\text{ m/s}$ escorrega brevemente perdendo $38,6\%$ de velocidade tangencial relativa até acoplar rolamento puro a $\approx 4,9\text{ m/s}$, desacelerando até parar em **$\approx 49,0\text{ metros}$**.

---

### 9. Detecção Contínua de Colisão Esfera-Plano e Esfera-Aro (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia:** Em passes rápidos e cravadas violentas onde a velocidade normal atinge $15\text{ a }25\text{ m/s}$, o integrador contínuo subdividido intercepta a superfície da tabela e o aro milimetricamente, eliminando qualquer risco de transfixação fantasma (*tunneling*).

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Basquete?

| O que você quer alterar no Basquete? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica fora da faixa FIBA (1,035–1,085m de 1,80m)** | Ajustar o ponto de $5,94\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`BASKETBALL_COR_LUT`) | Ajuste para `0.767` |
| **O drible está rápido/elástico demais** | Aumentar o amortecimento de choque | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`damping_c`) | Altere de `18.0` para `22.0` |
| **A bola desliza demais no piso ao quicar** | Aumentar os atritos estático e cinético | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`static_friction_base`) | Ajuste $\mu_s = 0,85, \mu_k = 0,65$ |
| **A bola rola longe demais na quadra** | Aumentar $C_{rr}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`rolling_resistance_base`) | Altere de `0.025` para `0.030` |
| **Alternar para o Basquete no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou selecione Basquete |

