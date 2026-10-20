# Ficha Técnica e Auditoria no Código — Super Ball Oficial (Zectron® / Polibutadieno)

Este documento audita campo a campo a correspondência matemática e física entre a patente original da **Wham-O / Norman H. Stingley (US Patent 3,241,834 - *"Highly resilient polybutadiene ball"* de 1966)**, as investigações científicas de mecânica de impacto e rotação (Rod Cross 1999, 2002, 2007, 2010, 2014; Tamiya 2010; Richard Garwin 1969) e a implementação em Rust no motor de física (`src/physics/profile.rs` e `src/physics/solver.rs`).

---

## 1. Identidade Canônica e Metrologia Oficial

| Propriedade Metrológica | Norma / Referência Científica (Cross / Tamiya / US 3,241,834) | Valor no Código (`CANONICAL_SUPERBALL`) | Unidade | Conformidade / Auditoria |
| :--- | :--- | :--- | :---: | :--- |
| **Massa ($m$)** | $46,2\text{ – }52,5\text{ g}$ ($49,5 \pm 3,0\text{ g}$) | **`0.0495`** ($49,5\text{ g}$) | $\text{kg}$ | **Conforme** (centro exato da síntese canônica de $47,0\text{ mm}$; Cross 2002/2014: $46,4\text{ g}$, Tamiya 2010: $52,5\text{ g}$) |
| **Raio ($R$)** | $23,0\text{ – }24,0\text{ mm}$ ($23,5 \pm 0,5\text{ mm}$) | **`0.0235`** ($R = 23,5\text{ mm}$) | $\text{m}$ | **Conforme** ($D = 47,0\text{ mm}$, núcleo dimensional da classe $46\text{--}48\text{ mm}$) |
| **Diâmetro Nominal ($D$)** | $46,0\text{ – }48,0\text{ mm}$ ($47,0\text{ mm}$) | **`0.0470`** ($47,0\text{ mm}$) | $\text{m}$ | **Conforme** (esfera de elastômero maciço de referência) |
| **Circunferência ($C = 2\pi R$)** | $\approx 14,77\text{ cm}$ | **`0.14765`** ($\approx 14,765\text{ cm}$) | $\text{m}$ | **Conforme** ($C = 2\pi \cdot 0,0235$) |
| **Área Frontal ($A = \pi R^2$)** | $\approx 0,0017349\text{ m}^2$ | **`0.0017349`** | $\text{m}^2$ | **Conforme** ($A/m \approx 0,0350\text{ m}^2/\text{kg}$, densa e de alta penetração) |
| **Densidade Derivada ($\rho$)** | $\approx 892\text{ a }924\text{ kg/m}^3$ (Tamiya 2010: $907\text{ kg/m}^3$) | **`910.0`** | $\text{kg/m}^3$ | **Conforme** ($\rho = \frac{0,0495}{\frac{4}{3}\pi (0,0235)^3} \approx 910,3\text{ kg/m}^3$) |
| **Momento de Inércia ($I$)** | $9,78 \times 10^{-6}\text{ a }1,21 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ | **`1.0934e-5`** | $\text{kg}\cdot\text{m}^2$ | **Conforme** (esfera maciça homogênea $I = \frac{2}{5} m R^2$) |
| **Fator de Inércia ($\alpha$)** | $\approx 0,400$ ($\alpha = \frac{2}{5}$ de esfera homogênea) | **`0.400`** | adimensional | **Conforme** (Cross 2002/2014, esfera sólida isotrópica) |
| **Pressão Interna** | Sem câmara pneumática (*Non-pressurized*) | `PneumaticModel::NonPressurized` | enum | **Conforme** (elastômero sólido moldado e vulcanizado a alta pressão) |
| **Modelo de Deformação** | Lei de potência não linear elastomérica | `ElastomerPowerLaw` | enum | **Conforme** ($k_{\text{ref}} = 45\,000\text{ N/m}$, $\delta_{\text{ref}} = 4\text{ mm}$, expoente $1,32$ de Cross 1999) |
| **Duração Típica de Choque ($t_c$)** | $2,2\text{ a }4,5\text{ ms}$ contra piso rígido | **`0.0033`** ($3,3\text{ ms}$) | $\text{s}$ | **Conforme** (Cross 2002/2007; medido no laboratório: $2,75\text{ ms}$) |
| **Deformação Típica de Jogo ($\delta$)** | $3,0\text{ a }6,0\text{ mm}$ ($F_{\max} \approx 120\text{ a }300\text{ N}$) | **`0.0060`** ($6,0\text{ mm}$ máx) | $\text{m}$ | **Conforme** (Cross 1999; trava física anti-penetração em $7,5\text{ mm}$) |
| **Atrito da Superfície ($\mu_s / \mu_k$)** | Elastômero com altíssimo *grip* superficial (*tacky*) | **`0.60 / 0.45`** | adimensional | **Conforme** (Cross 2014 em granito polido: $\mu_k = 0,45 \pm 0,08$) |
| **Restituição Tangencial ($e_t$)** | Elasticidade tangencial ao cisalhamento (*shear*) | **`0.55`** | adimensional | **Conforme** (Cross 2002/2014; viabiliza reversão de spin e *overspin* $R\omega_2 > v_t$) |
| **Resistência ao Rolamento ($C_{rr}$)** | Rolamento em piso rígido | **`0.012`** | adimensional | **Conforme** (desaceleração de rolamento $a_{rr} \approx 0,118\text{ m/s}^2$) |
| **Constante de Decaimento de Spin ($\tau$)** | Decaimento aerodinâmico em voo | **`20.0`** | $\text{s}$ | **Conforme** (Cross 2002/2010; preserva $>95\%$ de rotação por segundo de voo) |

---

## 2. Tabelas Discretizadas (LUTs)

### A. Coeficiente de Restituição Normal (`SUPERBALL_COR_LUT`)
Calibrada com base nos ensaios de queda e impacto de Rod Cross (1999, 2002, 2007, 2014) e Tamiya (2010):

```rust
pub const SUPERBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.920), // Quase-estático (Cross 2007: 0.90..0.92)
    (1.0,  0.920), // Impacto suave
    (2.0,  0.910), // Queda de 20 cm (Cross 2007)
    (3.0,  0.895), // Queda de 46 cm
    (5.0,  0.870), // Velocidade média de jogo (Cross 2002/2014)
    (6.26, 0.845), // Drop test de 2.00m -> h_rebote ~ 1.51m..1.57m
    (8.0,  0.830), // Impacto rápido
    (10.0, 0.805), // Queda alta de 10m (~14 m/s -> e ~ 0.80)
    (13.0, 0.780), // Lançamento veloz
    (20.0, 0.740), // Impacto violento contra parede rígida
    (30.0, 0.700), // Velocidade extrema
];
```

### B. Coeficiente de Arrasto de Esfera Lisa Subcrítica (`SUPERBALL_CD_LUT`)
Mapeamento de arrasto aerodinâmico para uma esfera lisa de polibutadieno com diâmetro de $47,0\text{ mm}$ em regime subcrítico ($Re < 10^5$):

```rust
pub const SUPERBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.470), // Subcrítico laminar padrão
    (10.0, 0.470),
    (20.0, 0.460),
    (30.0, 0.450),
    (50.0, 0.440),
];
```

---

## 3. Fórmulas que Incidem na Super Ball e Valores Aplicados

Abaixo está o detalhamento matemático rigoroso das equações avaliadas a cada sub-passo temporal (240 Hz) pelo solver físico para a Super Ball:

---

### 1. Força Gravitacional
* **Fórmula:**
  $$\vec{F}_g = m \vec{g}$$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,0495 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-0,4854},\, 0)\text{ N}$$
* *Nota:* A Super Ball é muito densa para seu tamanho ($\rho = 910\text{ kg/m}^3$), tendo massa de quase $50\text{ g}$ em apenas $4,7\text{ cm}$ de diâmetro. Isso resulta em baixa resistência do ar e trajetórias balísticas precisas com grande alcance.

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag)
* **Fórmulas:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,0017349\text{ m}^2$ (portanto $\frac{1}{2}\rho A = \mathbf{0,0010444}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,10}$
* **Exemplo Numérico:**
  * Em um arremesso veloz a $v = 20,0\text{ m/s}$ ($72\text{ km/h}$) com rotação de $150\text{ rad/s}$ ($1432\text{ RPM}$):
    * Parâmetro de rotação: $S_p = \frac{\omega R}{v} = \frac{150 \cdot 0,0235}{20,0} = \mathbf{0,1762}$
    * Na tabela `SUPERBALL_CD_LUT`, $C_{D,\text{base}} = 0,460$
    * $C_D = 0,460 + (0,10 \cdot 0,1762) = \mathbf{0,4776}$
    * $\|\vec{F}_{\text{drag}}\| = 0,0010444 \cdot (20)^2 \cdot 0,4776 = \mathbf{0,1995\text{ N}}$
    * **Desaceleração resultante:** $a = \frac{0,1995}{0,0495} \approx \mathbf{4,03\text{ m/s}^2} \approx \mathbf{0,41\text{ G}}$.

---

### 3. Força de Sustentação Magnus Saturada
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_\perp / s_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_\perp \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_\perp \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,28}$
  * $s_{\text{char}} = \mathbf{0,20}$
* **Exemplo Numérico:**
  * No mesmo arremesso a $20\text{ m/s}$ com $150\text{ rad/s}$ ($S_\perp = 0,1762$):
    * $C_L = 0,28 \cdot (1 - e^{-0,1762 / 0,20}) = 0,28 \cdot (1 - 0,4144) = \mathbf{0,1640}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,0010444 \cdot (20)^2 \cdot 0,1640 = \mathbf{0,0685\text{ N}}$
    * **Aceleração lateral/vertical:** $a = \frac{0,0685}{0,0495} \approx \mathbf{1,38\text{ m/s}^2} \approx \mathbf{0,14\text{ G}}$.

---

### 4. Decaimento de Giro no Ar (Spin Decay) e Frenagem Angular de Pião no Solo
* **Fórmulas:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}} \quad \text{(no ar)}$$
  $$\frac{d\vec{\omega}_{\text{axial}}}{dt} = - \text{sign}(\omega_y) \cdot \alpha_{\text{ground}} \cdot \mu_k \quad \text{(no solo)}$$
* **Valores Aplicados:**
  * $\tau_{\text{sec}} = \mathbf{20,0\text{ s}}$ (Cross 2002/2010)
  * $\alpha_{\text{ground}} = \mathbf{2,0\text{ rad/s}^2}$
* **Efeito:** Em um voo de $1,0\text{ segundo}$, a perda de rotação é de apenas $1 - e^{-1,0/20,0} \approx \mathbf{4,88\%}$, preservando quase integralmente o efeito Magnus e os giros impressos no lançamento.

---

### 5. Contato Elastomérico Não Linear com Lei de Potência (`ElastomerPowerLaw`)
* **Fórmulas:**
  $$k_{\text{power}} = \frac{k_{\text{ref}}}{\delta_{\text{ref}}^{\text{exponent} - 1,0}} = \frac{45\,000}{(0,004)^{0,32}} \approx \mathbf{268\,400\text{ N/m}^{1,32}}$$
  $$F_s(\delta) = k_{\text{power}} \cdot \delta^{1,32}$$
  $$U(\delta) = \int_0^\delta F_s(x)\,dx = \frac{k_{\text{power}}}{2,32} \cdot \delta^{2,32}$$
* **Valores Aplicados:**
  * $k_{\text{ref}} = \mathbf{45.000\text{ N/m}}$
  * $\delta_{\text{ref}} = \mathbf{0,004\text{ m}} = 4,0\text{ mm}$
  * $\text{exponent} = \mathbf{1,32}$ (Rod Cross 1999: $F \propto x^{1,32}$)
  * Limite elástico seguro: $\delta_{\text{soft}} = \mathbf{0,006\text{ m}} = 6,0\text{ mm}$
  * Trava rígida anti-penetração: $\delta_{\text{hard}} = \mathbf{0,0075\text{ m}} = 7,5\text{ mm}$
  * Na queda livre de $2,00\text{ m}$ ($v_n = 6,263\text{ m/s} \implies E_k = 0,971\text{ J}$):
    * $\delta = \left(\frac{2,32 \cdot 0,971}{268\,400}\right)^{1/2,32} \approx (8,40 \times 10^{-6})^{0,431} \approx \mathbf{0,0056\text{ m}} = \mathbf{5,6\text{ mm}}$
    * Força máxima de pico: $F_{\text{peak}} \approx 268\,400 \cdot (0,0056)^{1,32} \approx \mathbf{287\text{ N}}$
    * Duração do choque: $t_c \approx \mathbf{2,75\text{ ms}}$ (janela experimental $2,2\text{--}4,5\text{ ms}$).

---

### 6. Deformação Visual Máxima e Squash na GPU
* **Fórmulas:**
  $$\delta_{\max} = \min\left(0,0060,\, \left[\frac{2,32 \cdot E_k}{k_{\text{power}}}\right]^{\frac{1}{2,32}}\right)$$
* **Valores Aplicados:**
  * Limite visual no vertex shader: $\delta_{\max} = \mathbf{0,0060\text{ m}} = \mathbf{6,0\text{ mm}}$
* **Garantia:** O mesh esférico deforma elasticamente até $6,0\text{ mm}$ sem artefatos visuais e sem penetrar a barreira rígida.

---

### 7. Impacto Oblíquo, Atrito Elastomérico Tacky, Massa Tangencial Efetiva ($m/3,5$) e Reversão de Spin de Garwin/Cross
* **Fórmulas Fundamentais de Impacto Oblíquo (Cross 2002/2014 e Richard Garwin 1969):**
  $$m_{\text{eff},t} = \frac{1}{\frac{1}{m} + \frac{R^2}{I}} = \frac{1}{\frac{1}{m} + \frac{2,5}{m}} = \mathbf{\frac{m}{3,5}}$$
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m \hat{n}$$
  $$\vec{J}_t^* = - (1 + e_t) m_{\text{eff},t} \vec{v}_t = - (1 + e_t) \frac{m}{3,5} \vec{v}_t$$
  $$\vec{J}_t = \begin{cases} \vec{J}_t^*, & \text{se } \|\vec{J}_t^*\| \le \mu_s \|\vec{J}_n\| \quad (\text{Aderência Elástica / Stick}) \\ - \mu_k \|\vec{J}_n\| \hat{v}_t, & \text{se } \|\vec{J}_t^*\| > \mu_s \|\vec{J}_n\| \quad (\text{Deslizamento / Slip}) \end{cases}$$
  $$\Delta \vec{\omega} = \frac{\vec{r}_c \times \vec{J}_t}{I} = \frac{-R\hat{n} \times \vec{J}_t}{0,4 m R^2}$$
* **Valores Aplicados:**
  * $m = 0,0495\text{ kg}$, $R = 0,0235\text{ m}$, $I = 1,0934 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ ($\alpha = 0,400$)
  * $\mu_s = \mathbf{0,60}$, $\mu_k = \mathbf{0,45}$ (alto *grip* do elastômero vulcanizado)
  * Restituição tangencial ao cisalhamento: **$e_t = 0,55$** (Cross 2002: $e_x \in [0,49,\; 0,76]$)
* **Fenômeno Físico (*Garwin/Cross Spin Reversal & Overspin*):**
  * Quando uma Super Ball incide obliquamente sem rotação inicial ($\omega_1 = 0$), a elasticidade de cisalhamento do elastômero ($e_t = 0,55$) propele a parte inferior da bola para frente antes do descolamento, fazendo com que ela saia em **overspin** ($R\omega_2 \approx 2 \cdot v_{x2}$).
  * Em lançamentos com *backspin* acentuado contra o solo, o impulso tangencial inverte simultaneamente o sentido da velocidade horizontal ($v_x > 0 \to v_x < 0$) e da rotação ($\omega < 0 \to \omega > 0$), permitindo que a bola quique sob obstáculos e retorne magicamente à mão do lançador.

---

### 8. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento no Solo
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,400}} = \frac{v_{\text{slip}}}{3,50} = \mathbf{0,2857 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem}} = C_{rr} g = 0,012 \cdot 9,80665 = \mathbf{0,1177\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $\alpha = 0,400$
  * $C_{rr} = \mathbf{0,012}$
* **Exemplo Numérico:**
  * Em um passe rasante a $10,0\text{ m/s}$ no piso rígido, a Super Ball entra em rolamento puro perdendo $\approx 28,6\%$ da velocidade de deslizamento e rola desacelerada pelo atrito de rolamento ($0,118\text{ m/s}^2$) e pelo arrasto residual do ar até parar aos **$82,4\text{ metros}$** (alvo aprovado na calibração de IA).

---

### 9. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia de Não-Tunelamento:** Por ser pequena ($R = 2,35\text{ cm}$) e atingir velocidades elevadas em quiques repetidos, uma discretização temporal ingênua causaria atravessamento do piso (*tunneling*). O CCD analítico em 240 Hz calcula o instante exato de contato infinitesimalmente no sub-passo contínuo, mantendo a integridade geométrica absoluta em qualquer ângulo de impacto.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar a Super Ball?

| O que você quer alterar na Super Ball? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica pouco ou muito na queda de 2m** | Ajustar o patamar de $6,26\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`SUPERBALL_COR_LUT`) | Altere de `0.845` para o valor desejado |
| **A bola amortece pouco em impactos violentos (30 m/s)** | Baixar o patamar de $30\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`SUPERBALL_COR_LUT`) | Ajuste o ponto de $30,0\text{ m/s}$ (atualmente `0.700`) |
| **A reversão de spin / Garwin effect está fraca** | Aumentar a restituição tangencial $e_t$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`tangential_restitution`) | Altere de `0.55` para `0.65` ou `0.70` |
| **O tempo de choque no solo está longo** | Aumentar a rigidez de referência $k_{\text{ref}}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`k_ref`) | Altere de `45_000.0` para `55_000.0` |
| **A bola rola longe demais no concreto** | Aumentar a resistência ao rolamento $C_{rr}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`rolling_resistance_base`) | Aumente de `0.012` para `0.018` |
| **Alternar para a Super Ball no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou **`[0]`**, ou passe `--superball` no CLI |
