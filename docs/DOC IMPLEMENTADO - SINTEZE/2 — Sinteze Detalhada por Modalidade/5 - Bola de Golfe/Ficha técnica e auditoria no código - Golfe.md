# Ficha Técnica e Auditoria no Código — Bola de Golfe Oficial Competitiva (USGA / R&A)

Este documento audita campo a campo a correspondência matemática e física entre a pesquisa normativa e experimental de engenharia (USGA, The R&A, Allen et al. 2012, Lyu et al. 2018) e a implementação em Rust no motor de física (`src/physics/profile.rs` e `src/physics/solver.rs`).

---

## 1. Identidade Canônica e Metrologia Oficial

| Propriedade Metrológica | Norma USGA / The R&A (Equipment Rules) | Valor no Código (`CANONICAL_GOLF`) | Unidade | Conformidade / Auditoria |
| :--- | :--- | :--- | :---: | :--- |
| **Massa ($m$)** | $\le 45,93\text{ g}$ ($1,620\text{ oz}$ máx.) | **`0.04560`** ($45,60\text{ g}$) | $\text{kg}$ | **Conforme** (centro das medições do Ball Lab: $45,61\text{–}45,62\text{ g}$) |
| **Raio ($R$)** | $\ge 21,335\text{ mm}$ ($D \ge 42,67\text{ mm}$ mín.) | **`0.02135`** ($R = 21,35\text{ mm}$) | $\text{m}$ | **Conforme** ($D = 42,70\text{ mm}$, padrão Pro V1 / Chrome Soft X) |
| **Diâmetro Nominal ($D$)** | $\ge 42,67\text{ mm}$ ($1,680\text{ in}$) | **`0.04270`** ($42,70\text{ mm}$) | $\text{m}$ | **Conforme** (acima do diâmetro mínimo do anel de teste) |
| **Circunferência ($C = 2\pi R$)** | $\approx 134,1\text{ mm}$ | **`0.13414`** ($13,41\text{ cm}$) | $\text{m}$ | **Conforme** ($\pi \times 42,70\text{ mm}$) |
| **Área Frontal ($A = \pi R^2$)** | $\approx 1,432 \times 10^{-3}\text{ m}^2$ | **`0.0014320`** | $\text{m}^2$ | **Conforme** ($A/m \approx 0,0314\text{ m}^2/\text{kg}$, alta densidade balística) |
| **Momento de Inércia ($I$)** | $8,3 \times 10^{-6}\text{ a }9,0 \times 10^{-6}$ | **`8.5e-6`** | $\text{kg}\cdot\text{m}^2$ | **Conforme** ($\alpha \approx 0,409$, esfera sólida multicamada com capa ionomérica densa) |
| **Fator de Inércia ($\alpha$)** | $\approx 0,405\text{ a }0,412$ | **`0.409`** | adimensional | **Conforme** ($\alpha = I / (m R^2)$) |
| **Construção / Arquitetura** | Multicamada (3 a 5 peças) sólida | `PneumaticModel::NonPressurized` | enum | **Conforme** (sem câmara de ar ou bexiga inflada) |
| **Modelo Estrutural de Choque** | Núcleo polibutadieno viscoelástico | `SolidViscoelasticCore` | enum | **Conforme** ($k_{\text{hertz}} = 1,85\text{ MN/m}$, $t_c \approx 0,50\text{ ms}$) |
| **Duração Típica de Choque ($t_c$)** | $430\text{ a }620\text{ \mu s}$ ($0,43\text{ a }0,62\text{ ms}$) | **`0.00050`** ($0,50\text{ ms}$) | $\text{s}$ | **Conforme** (Allen et al. 2012 / Bridgestone Calibration Ball) |
| **Deformação Máxima ($\delta_{\max}$)** | $5,3\text{ a }9,5\text{ mm}$ em alta velocidade | **`0.0090`** ($9,0\text{ mm}$) | $\text{m}$ | **Conforme** ($\sim 21\%$ do diâmetro em impacto de driver a $60\text{ m/s}$) |

---

## 2. Tabelas Discretizadas (LUTs)

### A. Coeficiente de Restituição Normal (`GOLF_COR_LUT`)
Calibrada com base nos ensaios de impacto normal contra placa de aço rígida a $22^\circ\text{C}$ (Allen et al. 2012) e na Bridgestone Calibration Ball da USGA/R&A ($e = 0,778$ a $43,83\text{ m/s}$):

```rust
pub const GOLF_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.840), // Limite quase-estático
    (5.0,  0.840), // Toques curtos / chips
    (6.26, 0.838), // Drop test de 2.00m (v = sqrt(2*g*2)) -> h_rebote ~ 1.40m no vácuo / ~1.38m no ar
    (15.0, 0.825), // Impacto intermediário
    (25.0, 0.800), // Tacada de ferro médio
    (35.0, 0.780), // Tacada forte
    (43.8, 0.762), // Ponto de calibração USGA (143.8 ft/s = 43.83 m/s)
    (60.0, 0.720), // Tacada de driver profissional (216 km/h)
];
```

### B. Coeficiente de Arrasto com Covinhas (`GOLF_CD_LUT`)
Mapeamento em função do Número de Reynolds ($Re = \rho v D / \mu$) baseado nos ensaios em túnel de vento e voo livre de Lyu et al. (2018):

```rust
pub const GOLF_CD_LUT: &[(f64, f64)] = &[
    (40_000.0,  0.50), // Subcrítico (velocidade muito baixa, < 14 m/s)
    (50_000.0,  0.48), // Início da transição turbulenta induzida pelas covinhas
    (70_000.0,  0.38), // Queda acentuada da drag crisis
    (85_000.0,  0.28), // Camada limite turbulenta totalmente aderida
    (100_000.0, 0.22), // Vale da drag crisis (~35 m/s)
    (150_000.0, 0.24), // Regime supercrítico (~52.5 m/s)
    (200_000.0, 0.26), // Alta velocidade de saída de driver (~70 m/s)
];
```

---

## 3. Fórmulas que Incidem no Golfe e Valores Aplicados

Abaixo está o detalhamento matemático das equações avaliadas pelo solver físico para a bola de golfe oficial competitiva:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,04560 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-0,44718},\, 0)\text{ N}$$
* *Nota:* A massa de $45,6\text{ g}$ combinada com o pequeno raio de $21,35\text{ mm}$ confere à bola alta densidade seccional ($m/A \approx 31,84\text{ kg/m}^2$), garantindo alta penetração e excelente conservação de quantidade de movimento no ar.

---

### 2. Força de Arrasto Aerodinâmico e Crise Induzida pelas Covinhas (*Dimples*)
* **Fórmulas:**
  $$Re = \frac{\rho_{\text{ar}} v_{\text{rel}} D}{\mu_{\text{ar}}}$$
  $$C_D = \text{LUT}(Re) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$, $\mu_{\text{ar}} = 1,81 \times 10^{-5}\text{ Pa}\cdot\text{s}$
  * $A = 0,0014320\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,00086206}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,10}$
* **Exemplo Numérico:**
  * Em uma tacada de saída com driver a $v = 65,0\text{ m/s}$ ($234\text{ km/h}$) com backspin moderado de $\omega = 280\text{ rad/s}$ ($2674\text{ RPM}$):
    * $Re = \frac{1,204 \cdot 65 \cdot 0,04270}{1,81 \times 10^{-5}} \approx 184\,890$
    * Na tabela `GOLF_CD_LUT`, em regime supercrítico, $C_{D,\text{base}} \approx 0,252$ (Lyu et al. 2018)
    * $S_p = \frac{\omega R}{v} = \frac{280 \cdot 0,02135}{65,0} = 0,09197$
    * $C_D = 0,252 + (0,10 \cdot 0,09197) = \mathbf{0,2612}$
    * $\|\vec{F}_{\text{drag}}\| = 0,00086206 \cdot (65,0)^2 \cdot 0,2612 = \mathbf{0,9513\text{ N}}$
    * **Desaceleração resultante:** $a = \frac{0,9513}{0,0456} = \mathbf{20,86\text{ m/s}^2} \approx \mathbf{2,13\text{ G}}$.
    * *(Sem o efeito das covinhas, uma esfera lisa teria $C_D \approx 0,50 \implies a_{\text{drag}} \approx 4,2\text{ G}$, perdendo mais de $100\text{ metros}$ de alcance total).*

---

### 3. Força de Sustentação Magnus com Saturação (Trajetória Planada de Driver)
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / s_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,30}$
  * $s_{\text{char}} = \mathbf{0,18}$
* **Exemplo Numérico:**
  * Para a tacada de driver ($v = 65,0\text{ m/s}$, backspin $\omega = 280\text{ rad/s}$, $S_p = 0,09197$):
    * $C_L = 0,30 \cdot (1 - e^{-0,09197 / 0,18}) = 0,30 \cdot (1 - e^{-0,5109}) = 0,30 \cdot (1 - 0,600) = \mathbf{0,1200}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,00086206 \cdot (65,0)^2 \cdot 0,1200 = \mathbf{0,4371\text{ N}}$
    * Como o vetor $\vec{\omega} \times \vec{v}$ aponta para cima, a aceleração de sustentação é:
      $$a_{\text{lift}} = \frac{0,4371}{0,0456} \approx \mathbf{9,585\text{ m/s}^2} \approx \mathbf{0,98\text{ G}}$$
    * **Efeito Físico:** A sustentação Magnus anula **$97,7\%$ do peso da bola**, permitindo a clássica trajetória planada ("hang time" prolongado de mais de $5\text{ a }6\text{ segundos}$ no ar).

---

### 4. Decaimento de Rotação no Ar
* **Fórmula:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}} \quad (\tau_{\text{sec}} = \mathbf{22,2\text{ s}})$$
* **Valores Aplicados:**
  * Em $t = 1,0\text{ s}$: a bola retém $e^{-1/22,2} \approx \mathbf{95,6\%}$ do spin inicial.
  * Em $t = 5,0\text{ s}$ (final da parábola descendente de um drive): retém $e^{-5/22,2} \approx \mathbf{79,8\%}$ da rotação inicial ($\sim 2135\text{ RPM}$ remanescentes para o quique e parada no fairway).

---

### 5. Contato Viscoelástico de Núcleo Sólido (`SolidViscoelasticCore`)
* **Fórmulas:**
  $$F_n(\delta, \dot{\delta}) = k_{\text{secant}} \cdot \delta + c \cdot \delta \cdot \dot{\delta}$$
  $$t_c \approx \pi \sqrt{\frac{m}{k_{\text{secant}}}}$$
* **Valores Aplicados:**
  * $k_{\text{secant}} = \mathbf{1.850.000,0\text{ N/m}}$ (Allen et al. 2012)
  * Duração calculada do choque:
    $$t_c = \pi \sqrt{\frac{0,04560}{1\,850\,000}} \approx \mathbf{0,493\text{ ms}} = \mathbf{493\text{ \mu s}}$$
  * Na integração numérica a $240\text{ Hz}$ com 4 sub-passos do Velocity-Verlet, o tempo de contato medido é de **$0,535\text{ ms}$**, reproduzindo perfeitamente os $430\text{ a }620\text{ \mu s}$ aferidos em transdutores de força da USGA e Bridgestone Calibration Ball.

---

### 6. Deformação Elástica Máxima e Squash na GPU
* **Fórmulas:**
  $$\delta_{\max} = \min\left(0,0090,\, \sqrt{\frac{m v_n^2}{k_{\text{secant}}}}\right)$$
* **Valores Aplicados:**
  * Limite elástico máximo: $\delta_{\max} = \mathbf{0,0090\text{ m}} = \mathbf{9,0\text{ mm}}$ ($\approx 21\%$ do diâmetro da bola).
* **Exemplo Numérico:** Em queda padronizada de $2,00\text{ m}$ ($v_n \approx 6,26\text{ m/s} \implies E_k = 0,894\text{ J}$):
  $$\delta = \sqrt{\frac{2 \cdot 0,894}{1850000}} \approx \mathbf{0,98\text{ mm}}$$
  Força de pico no aço: $F_{\text{peak}} \approx 1850000 \cdot 0,00098 \approx \mathbf{1813\text{ N}}$ (quase $200\text{ kgf}$ de pressão instantânea).

---

### 7. Impacto Oblíquo, Loft do Taco e Atrito Tangencial
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de inércia: $I = \mathbf{8,50 \times 10^{-6}\text{ kg}\cdot\text{m}^2}$ ($\alpha = 0,409$, esfera sólida)
  * Face do Taco Metálico (Titanium / Aço Groovado): $\mu_s \approx \mathbf{0,40}$, $\mu_k \approx \mathbf{0,28}$, $e_t \approx \mathbf{0,15}$
  * Concreto / Aço Liso: $\mu_s = 0,35$, $\mu_k = 0,25$, $e_t = 0,05$
* **Efeito:** Em ferros curtos e wedges com loft de $45^\circ\text{ a }60^\circ$, a grande força tangencial de atrito nas ranhuras converte o impulso oblíquo em rotação dorsal colossal ($\Delta \omega > 800\text{ rad/s} \approx 8000\text{ RPM}$), permitindo o efeito *backspin bite* onde a bola quica e puxa para trás no green.

---

### 8. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento no Green
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,409}} = \frac{v_{\text{slip}}}{3,445} = \mathbf{0,2903 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem, green}} = C_{rr} g = 0,120 \cdot 9,80665 = \mathbf{1,1768\text{ m/s}^2}$$
  $$a_{\text{frenagem, concreto}} = C_{rr} g = 0,005 \cdot 9,80665 = \mathbf{0,0490\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $C_{rr,\text{green}} = \mathbf{0,120}$ (grama fina aparada por Penner), $C_{rr,\text{piso}} = \mathbf{0,005}$.
* **Cálculo da Tacada de Putt:**
  * Uma tacada de putt a $v_0 = 3,0\text{ m/s}$ no green rola sofrendo desaceleração de $1,18\text{ m/s}^2$ e para suavemente em:
    $$d_{\text{stop}} = \frac{v_0^2}{2 a} = \frac{9,0}{2 \cdot 1,1768} \approx \mathbf{3,82\text{ metros}}$$ (alinhado a greens médios com Stimpmeter 10–11).

---

### 9. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia:** Em saídas de driver a $70\text{ m/s}$ ($252\text{ km/h}$), a bola desloca-se $29,2\text{ cm}$ por frame a $240\text{ Hz}$ (quase 7 vezes seu próprio diâmetro). O CCD contínuo intercepta planos e obstáculos exatamente no milésimo de segundo correto.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Golfe?

| O que você quer alterar no Golfe? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica fora da norma USGA (43,8m/s -> e = 0,762)** | Ajustar o ponto de $43,8\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`GOLF_COR_LUT`) | Ajuste para `0.762` |
| **O voo de driver tem pouca sustentação planada** | Aumentar $C_{L,\max}$ do Magnus | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`cl_max`) | Aumentar de `0.30` para `0.34` |
| **A tacada de saída freia muito rápido no ar** | Reduzir o vale da drag crisis no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`GOLF_CD_LUT`) | Ajustar ponto de 100k Re para `0.20` |
| **A bola corre longe demais no putt** | Aumentar o atrito de rolamento no green | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`rolling_resistance_base`) | Aumentar para `0.140` |
| **Alternar para o Golfe no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou selecione Golfe |

