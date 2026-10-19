# Ficha Técnica e Auditoria no Código — Futebol de Campo Oficial

Esta ficha técnica documenta exatamente como a bola de **Futebol de Campo (FIFA Quality Pro Size 5)** está modelada e parametrizada no código Rust (`src/physics/profile.rs`), quais fórmulas do motor físico incidem sobre ela e quais valores numéricos exatos são injetados em cada cálculo.

---

## 1. Ficha Geral de Características e Valores no Código

A constante global da bola está definida em [`src/physics/profile.rs` (linhas 219–266)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L219-L266) como `CANONICAL_FOOTBALL`:

| Propriedade no Código Rust | Valor Numérico | Unidade | Significado Físico / Norma |
| :--- | :--- | :--- | :--- |
| `category` | `BallCategory::FootballField` | Enum | Identificador da categoria no motor |
| `name` | `"Futebol de Campo Oficial (FIFA Quality Pro Size 5)"` | Texto | Nome de exibição na telemetria |
| `mass` | **`0.430`** | $\text{kg}$ ($430\text{ g}$) | Centro exato da faixa FIFA ($410\text{--}450\text{ g}$) |
| `radius` | **`0.110`** | $\text{m}$ ($11,0\text{ cm}$) | Diâmetro $22,0\text{ cm}$ (Circunferência FIFA $69,1\text{ cm}$) |
| `area` | **`0.038013`** | $\text{m}^2$ | Área frontal da seção reta $\pi R^2$ |
| `inertia_factor` ($\alpha$) | **`0.615`** | Adimensional | Relação de casca composta: $I = \alpha \cdot m R^2$ |
| `inertia` ($I$) | **`0.003200`** | $\text{kg}\cdot\text{m}^2$ | Momento de inércia em relação ao centro de massa |
| `p_nominal_bar` | **`0.90`** | $\text{bar}$ ($13,05\text{ psi}$) | Centro da faixa FIFA de calibragem ($0,8\text{--}1,0\text{ bar}$) |
| `p_min_bar` / `p_max_bar` | `0.60` / `1.10` | $\text{bar}$ | Limites de segurança operacional da câmara |
| `typical_contact_time` | **`0.0095`** | $\text{s}$ ($9,5\text{ ms}$) | Duração típica do impacto em chute forte |
| `max_visual_compression` | **`0.038`** | $\text{m}$ ($3,8\text{ cm}$) | Compressão máxima (Squash no Vertex Shader) |
| `static_friction_base` ($\mu_s$) | **`0.62`** | Adimensional | Atrito estático com chuteira / piso padrão |
| `kinetic_friction_base` ($\mu_k$) | **`0.48`** | Adimensional | Atrito cinético de deslizamento da capa de PU |
| `tangential_restitution` ($e_t$) | **`0.35`** | Adimensional | Restituição elástica tangencial da cobertura |
| `rolling_resistance_base` ($C_{rr}$)| **`0.008`** | Adimensional | Coeficiente de rolamento base em piso liso |
| `axial_spin_decay_ground` | **`1.8`** | $\text{rad/s}^2$ | Taxa de frenagem do giro vertical ("pião") no chão |
| `sleep_velocity_threshold` | **`0.18`** | $\text{m/s}$ | Limiar para congelar repouso físico e economizar CPU |

---

## 2. Tabelas Experimentais (LUTs) da Bola de Futebol

### A) Tabela de Coeficiente de Restituição Normal (`FOOTBALL_COR_LUT`)
Localizada em [`src/physics/profile.rs` (linhas 194–202)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L194-L202):

$$e(v_n) \text{ em superfície de aço/concreto a } 0,90\text{ bar e } 20^\circ\text{C}$$

| Velocidade de Impacto Normal ($v_n$) | COR Medido ($e$) | Altura de Rebote Teórica | Contexto Prático |
| :--- | :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,865$ | — | Limite quase-estático de baixa energia |
| **$3,0\text{ m/s}$** | $0,850$ | $0,46\text{ m}$ (de $0,64\text{ m}$) | Toque leve / quique baixo |
| **$6,26\text{ m/s}$** | **$0,832$** | **$1,384\text{ m}$** (de $2,00\text{ m}$) | **Teste Oficial FIFA** (janela $1,35\text{--}1,55\text{ m}$) |
| **$12,0\text{ m/s}$** | $0,800$ | $7,33\text{ m}$ (de $11,4\text{ m}$) | Queda alta / cabeceio forte |
| **$20,0\text{ m/s}$** | $0,760$ | $11,7\text{ m}$ (de $20,4\text{ m}$) | Chute de média distância ($72\text{ km/h}$) |
| **$30,0\text{ m/s}$** | $0,710$ | $23,1\text{ m}$ (de $45,9\text{ m}$) | Chute violento / finalização ($108\text{ km/h}$) |
| **$40,0\text{ m/s}$** | $0,680$ | $37,7\text{ m}$ (de $81,6\text{ m}$) | Pancada de falta estilo Roberto Carlos |

---

### B) Tabela de Arrasto Aerodinâmico (`FOOTBALL_CD_LUT`)
Localizada em [`src/physics/profile.rs` (linhas 208–217)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L208-L217):

$$C_D(v) \text{ em túnel de vento (dados sintetizados Brazuca / Telstar / Al Rihla)}$$

| Velocidade Relativa do Ar ($v$) | $C_D$ Base | Regime Aerodinâmico / Comportamento |
| :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,48$ | Repouso |
| **$8,0\text{ m/s}$** ($29\text{ km/h}$) | $0,46$ | **Subcrítico:** camada limite laminar, esteira larga, alto arrasto |
| **$10,5\text{ m/s}$** ($38\text{ km/h}$) | $0,28$ | **Início da Crise de Arrasto:** transição induzida pelas costuras |
| **$12,5\text{ m/s}$** ($45\text{ km/h}$) | **$0,16$** | **Fundo da Crise (Mínimo de Arrasto):** penetração aerodinâmica máxima |
| **$16,0\text{ m/s}$** ($58\text{ km/h}$) | $0,18$ | Recuperação turbulenta precoce |
| **$22,0\text{ m/s}$** ($79\text{ km/h}$) | $0,20$ | **Supercrítico (Chute Normal):** esteira turbulenta estreita |
| **$30,0\text{ m/s}$** ($108\text{ km/h}$) | $0,215$ | Chute potente de falta |
| **$40,0\text{ m/s}$** ($144\text{ km/h}$) | $0,22$ | Limite superior de chute profissional |

---

## 3. Fórmulas que Incidem no Futebol de Campo e Valores Aplicados

Abaixo está o detalhamento matemático das equações avaliadas pelo solver para a bola de futebol de campo:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,430 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-4,21686},\, 0)\text{ N}$$

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag)
* **Fórmula:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,038013\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,022884}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,25}$
* **Exemplo Numérico:**
  * Em um chute de $v = 28\text{ m/s}$ ($101\text{ km/h}$) com spin de $60\text{ rad/s}$ ($573\text{ RPM}$):
    * $S_p = \frac{\omega R}{v} = \frac{60 \cdot 0,11}{28} = 0,2357$
    * $C_D = 0,212 + (0,25 \cdot 0,2357) = \mathbf{0,2709}$
    * $\|\vec{F}_{\text{drag}}\| = 0,022884 \cdot (28)^2 \cdot 0,2709 = \mathbf{4,86\text{ N}}$ (desaceleração de $11,3\text{ m/s}^2$).

---

### 3. Força de Sustentação Magnus (Curva da Falta)
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / S_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,36}$
  * $S_{\text{char}} = \mathbf{0,18}$
* **Exemplo Numérico:**
  * Para a mesma cobrança de falta ($v = 28\text{ m/s}$, sidespin perpendicular de $60\text{ rad/s}$, $S_p = 0,2357$):
    * $C_L = 0,36 \cdot \left(1 - e^{-0,2357 / 0,18}\right) = 0,36 \cdot (1 - e^{-1,309}) = \mathbf{0,2628}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,022884 \cdot (28)^2 \cdot 0,2628 = \mathbf{4,71\text{ N}}$ (aceleração lateral de $10,95\text{ m/s}^2 \approx 1,12\text{ G}$ desviando a bola da barreira para o ângulo do gol!).

---

### 4. Força de Esteira / "Folha Seca" (Knuckleball)
* **Fórmula:**
  Ativada apenas quando $v \in [13, 29]\text{ m/s}$ e o giro é quase nulo ($S_p \le 0,06$ ou $\omega \le 12\text{ rad/s}$):
  $$C_f = C_{f,\max} \left[1 - \left(\frac{v - 21}{8}\right)^2\right] \left[1 - \left(\frac{S_p}{0,06}\right)^2\right]$$
  $$\vec{F}_{\text{wake}} = \left(\frac{1}{2}\rho A v^2 C_f\right) \left[\eta_1(t)\hat{u}_1 + \eta_2(t)\hat{u}_2\right]$$
* **Valores Aplicados:**
  * $C_{f,\max} = \mathbf{0,18}$
  * $v_{\min} = 13,0\text{ m/s}$, $v_{\max} = 29,0\text{ m/s}$ ($v_{\text{mid}} = 21,0\text{ m/s}$, $v_{\text{half}} = 8,0\text{ m/s}$)
  * $S_{\text{cutoff}} = 0,06$
  * Frequência de Strouhal: $f = \frac{0,20 \cdot v}{2 \cdot 0,11} \approx 0,91 \cdot v\text{ Hz}$ (para $22\text{ m/s}$, oscila a $\approx 20\text{ Hz}$).
  * Processo Ornstein-Uhlenbeck: $\eta(t + \Delta t) = \eta(t) e^{-\Delta t / \tau} + \sigma W_t$.
* **Efeito:** Faz a bola "vibrar" e mudar de rumo repentinamente no ar nos últimos metros antes do goleiro.

---

### 5. Decaimento de Giro no Ar (Spin Decay)
* **Fórmula:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}}$$
* **Valores Aplicados:**
  * $\tau_{\text{sec}} = \mathbf{12,5\text{ s}}$
* **Efeito:** Em um voo de $1,25\text{ segundos}$ (cobrança de falta até o gol), a bola perde $1 - e^{-1,25/12,5} \approx \mathbf{9,5\%}$ da rotação inicial.

---

### 6. Modelo Termo-Pneumático e Modulação do COR
* **Fórmulas:**
  $$\Delta P(T) = (0,90 + 1,01325) \cdot 0,0034 \cdot (T - 20)$$
  $$e = \left[\text{LUT}(v_n) + 0,065 \cdot (P - 0,90) + 0,0018 \cdot (T - 20) - 0,03 \cdot \text{umidade}\right] \cdot \text{ret}_{\text{superfície}}$$
* **Valores Aplicados:**
  * $\text{cor\_pressure\_slope} = \mathbf{+0,065\text{ / bar}}$ (cada $0,1\text{ bar}$ a mais aumenta o COR em $+0,0065$)
  * $\text{temp\_pressure\_coeff} = \mathbf{0,0034\text{ K}^{-1}}$ (Lei dos gases)
  * $\text{temp\_cor\_slope} = \mathbf{+0,0018\text{ / }^\circ\text{C}}$

---

### 7. Deformação Estrutural da Membrana (Squash na GPU)
* **Fórmulas:**
  $$k_{\text{eff}} = k_{\text{membrane}} \cdot \left[1 + \alpha_p \left(\frac{P}{0,90} - 1\right)\right]$$
  $$\delta_{\max} = \min\left(0,038,\, \left[\frac{2,38 \cdot E_{\text{cin,normal}}}{k_{\text{eff}}}\right]^{\frac{1}{2,38}}\right)$$
* **Valores Aplicados:**
  * $k_{\text{membrane}} = \mathbf{42.000,0\text{ N/m}^{1,38}}$
  * $\alpha_p = \mathbf{0,85}$
  * $\text{exponent} = \mathbf{1,38}$ ($n + 1 = 2,38$)
  * $\text{damping\_c} = \mathbf{32,0}$
* **Exemplo Numérico:**
  * Em um chute de $v_n = 25\text{ m/s}$ com pé de massa efetiva $M_{\text{ef}} = 2,6\text{ kg}$:
    * $m_{\text{eff},n} \approx 0,369\text{ kg} \implies E_{\text{cin}} \approx 115\text{ J}$
    * $\delta_{\max} = \left(\frac{2,38 \cdot 115}{42000}\right)^{1/2,38} = (0,006517)^{0,420} = \mathbf{0,038\text{ m}} = \mathbf{3,8\text{ cm}}$ (achatamento atinge o limite máximo de segurança visual da bola).

---

### 8. Impacto Oblíquo e Atrito com o Chute / Solo
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + 0,35) v_{t} m_{\text{eff},t},\, 0,48 \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{0,003200}$$
* **Valores Aplicados:**
  * $\mu_s = \mathbf{0,62}$, $\mu_k = \mathbf{0,48}$, $e_t = \mathbf{0,35}$
  * $I = \mathbf{0,003200\text{ kg}\cdot\text{m}^2}$

---

### 9. Rolamento e Parada no Gramado Natural FIFA
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,615}} = \frac{v_{\text{slip}}}{2,626} = \mathbf{0,3808 \cdot v_{\text{slip}}}$$
  $$C_{rr,\text{grama}} = 0,008 \times 6,25 = \mathbf{0,050}$$
  $$a_{\text{frenagem}} = C_{rr} g + \frac{\frac{1}{2}\rho v^2 A \cdot 0,35}{0,430} = \mathbf{0,490\text{ m/s}^2} + 0,0186 v^2$$
* **Valores Aplicados:**
  * Na grama natural, um passe rasteiro lançado a $10\text{ m/s}$ perde $38\%$ de velocidade nos primeiros $0,6\text{ s}$ de deslizamento até atingir rolamento puro a $\approx 6,0\text{ m/s}$, parando suavemente em **$25,8\text{ metros}$**.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Comportamento?

Use o quadro abaixo para saber exatamente qual número alterar se um experimento em vídeo discordar da simulação:

| O que você quer alterar no Futebol? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica pouco em queda de grande altura** | Diminuir a queda de COR na tabela ou zerar a perda | [`src/physics/profile.rs` (L199-201)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L199-L201) (`FOOTBALL_COR_LUT`) | Aperte **`[F3]`** (diminui `high_speed_cor_loss`) |
| **A bola quica alto demais em qualquer altura** | Baixar o COR geral | [`src/physics/profile.rs` (L195-197)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L195-L197) | Aperte **`[F1]`** (baixa `cor_scale`) |
| **A falta faz curva demais (ou de menos)** | Aumentar/diminuir $C_{L,\max}$ ou $S_{\text{char}}$ | [`src/physics/profile.rs` (L254-257)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L254-L257) (`cl_max`, `s_char`) | Altere o valor de `cl_max: 0.36` |
| **A bola cai rápido demais / freia pouco no ar** | Aumentar/diminuir os valores de $C_D$ | [`src/physics/profile.rs` (L208-217)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L208-L217) (`FOOTBALL_CD_LUT`) | Aperte **`[F5]` / `[F6]`** (`drag_scale`) |
| **O passe rasteiro na grama corre longe demais** | Aumentar o $C_{rr}$ da grama | [`src/physics/solver.rs` (L217)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L217) (`rolling_resistance_mult`) | Aumente de `6.25` para `7.5` ou `8.0` |
| **O chute de trivela pega pouco efeito** | Aumentar a excentricidade do ponto de contato | [`src/physics/interactor.rs` (L140)](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/interactor.rs#L140) ou no Preset `[4]` | No 3D, ajuste o Preset `[4]` |
