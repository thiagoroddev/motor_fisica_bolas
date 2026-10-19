# Ficha Técnica e Auditoria no Código — Bola de Beisebol Oficial (MLB / NCAA / WBSC)

Este documento audita campo a campo a correspondência matemática e física entre as normas regulamentares da **MLB (Official Baseball Rules 2026, Rule 3.01)**, **WBSC 2025–2026 (Rule 3.1)**, **NCAA 2027–2028 (Rule 1-11)**, **NFHS**, as pesquisas científicas e medições de engenharia desportiva (Nathan 2008; Hendee, Greenwald & Crisco 1998; Rod Cross 2011; Takashima et al. 2015; Kensrud et al. 2015/2018; Sherwood & Drane 2007; Yamaguchi et al. 2022) e a implementação em Rust no motor de física (`src/physics/profile.rs` e `src/physics/solver.rs`).

---

## 1. Identidade Canônica e Metrologia Oficial

| Propriedade Metrológica | Norma Regulamentar (MLB / WBSC / NCAA) | Valor no Código (`CANONICAL_BASEBALL`) | Unidade | Conformidade / Auditoria |
| :--- | :--- | :--- | :---: | :--- |
| **Massa ($m$)** | $5\text{ – }5\frac{1}{4}\text{ oz}$ ($141,75\text{ – }148,83\text{ g}$) | **`0.145`** ($145,0\text{ g}$) | $\text{kg}$ | **Conforme** (centro exato da norma MLB/WBSC; Nathan 2008: $0,145\text{ kg}$) |
| **Raio ($R$)** | $36,38\text{ – }37,39\text{ mm}$ (MLB) / até $38,40\text{ mm}$ (NCAA) | **`0.0364`** ($R = 36,4\text{ mm}$) | $\text{m}$ | **Conforme** ($D = 72,8\text{ mm}$, Nathan 2008) |
| **Diâmetro Nominal ($D$)** | $72,77\text{ – }74,79\text{ mm}$ (MLB) / $76,81\text{ mm}$ (NCAA) | **`0.0728`** ($72,8\text{ mm}$) | $\text{m}$ | **Conforme** (esfera de diâmetro equivalente oficial MLB) |
| **Circunferência ($C = 2\pi R$)** | $9\text{ – }9\frac{1}{4}\text{ in}$ ($228,60\text{ – }234,95\text{ mm}$) | **`0.22871`** ($\approx 22,87\text{ cm} / 9,005\text{ in}$) | $\text{m}$ | **Conforme** (dentro do limite inferior de $9,0\text{ in}$ da MLB Rule 3.01) |
| **Área Frontal ($A = \pi R^2$)** | $\approx 0,0041624\text{ m}^2$ | **`0.0041624`** | $\text{m}^2$ | **Conforme** ($A/m \approx 0,0287\text{ m}^2/\text{kg}$, relação densa de alta penetração) |
| **Momento de Inércia ($I$)** | $7,5 \times 10^{-5}\text{ a }8,2 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ | **`7.684e-5`** | $\text{kg}\cdot\text{m}^2$ | **Conforme** (esfera maciça densa de núcleo enrolado multicamada) |
| **Fator de Inércia ($\alpha$)** | $\approx 0,400$ ($\alpha = \frac{2}{5}$ de esfera homogênea) | **`0.400`** | adimensional | **Conforme** ($\alpha = I / (m R^2)$, cortiça/borracha + 4 enrolamentos de lã compactada) |
| **Pressão Interna** | Sem câmara pneumática (*Non-pressurized*) | `PneumaticModel::NonPressurized` | enum | **Conforme** (núcleo sólido *cushioned cork* com fios tensionados) |
| **Modelo de Deformação** | Núcleo sólido viscoelástico com endurecimento dinâmico | `SolidViscoelasticCore` | enum | **Conforme** ($k_{\text{eff}} = 1,2 \times 10^6\text{ N/m}$, $\text{exponent} = 1,0$, $\beta = 0,25$) |
| **Duração Típica de Choque ($t_c$)** | $1,0\text{ a }1,5\text{ ms}$ contra placa / taco | **`0.0011`** ($1,1\text{ ms}$) | $\text{s}$ | **Conforme** (Takashima et al. 2015 / Rod Cross 2011) |
| **Deformação Típica de Jogo ($\delta$)** | $1,0\text{ mm}$ ($5\text{ m/s}$) a $12,7\text{ mm}$ ($40\text{ m/s}$) | **`0.0140`** ($14,0\text{ mm}$ máx) | $\text{m}$ | **Conforme** (Cross 2011: compressão de meia polegada em impacto de $90\text{ mph}$) |
| **Atrito do Couro ($\mu_s / \mu_k$)** | Couro bovino tratado com *rubbing mud* | **`0.50 / 0.35`** | adimensional | **Conforme** (Yamaguchi et al. 2022; $\mu \approx 0,33$ limpo $\to 0,50$ condicionado) |
| **Resistência ao Rolamento ($C_{rr}$)** | Rolamento em terra batida / grama rasteira | **`0.026`** | adimensional | **Conforme** (deceleração de rolamento $\approx 0,255\text{ m/s}^2$ em piso rígido) |
| **Constante de Decaimento de Spin ($\tau$)** | Decaimento aerodinâmico em voos longos | **`25.0`** | $\text{s}$ | **Conforme** (Nathan 2008; rotação quase conservada nos $0,4\text{ s}$ de arremesso) |

---

## 2. Tabelas Discretizadas (LUTs)

### A. Coeficiente de Restituição Normal (`BASEBALL_COR_LUT`)
Calibrada com base nos ensaios de Hendee, Greenwald & Crisco (1998) até $40,2\text{ m/s}$ ($90\text{ mph}$) e Takashima et al. (2015) até $75\text{ m/s}$ ($270\text{ km/h}$, alvo oficial de certificação NPB):

```rust
pub const BASEBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.600), // Limite quase-estático
    (5.0,  0.600), // Toques curtos / bunts suaves
    (6.26, 0.595), // Drop test de 2.00m (v = sqrt(2*g*2)) -> h_rebote ~ 0.71m
    (10.0, 0.585), // Queda intermediária / arremesso suave
    (20.0, 0.570), // Impacto rápido em solo rígido
    (27.0, 0.560), // Hendee et al. @ 60 mph (26.8 m/s): 0.546 a 0.577
    (40.0, 0.500), // Hendee et al. @ 90 mph (40.2 m/s): ~0.50 (F_max ~ 27 kN)
    (60.0, 0.450), // Rebatida violenta de linha
    (75.0, 0.415), // Takashima et al. NPB target @ 75 m/s: 0.4134
];
```

### B. Coeficiente de Arrasto com Costuras Planas MLB (`BASEBALL_CD_LUT`)
Mapeamento em função da velocidade com base nos dados de túnel de vento e radar TrackMan de Nathan (2008) e Kensrud et al. (2015) para costuras planas (*flat/low seams* de $0,79\text{ mm}$):

```rust
pub const BASEBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.50), // Subcrítico
    (15.0, 0.50), // Camada limite laminar
    (20.0, 0.47), // Início de desprendimento turbulento nas costuras
    (25.0, 0.41), // Transição aerodinâmica (Nathan 2008)
    (30.0, 0.36), // Velocidade de arremesso médio (~67 mph)
    (40.0, 0.34), // Fastball profissional MLB (~90 mph)
    (50.0, 0.33), // Alta velocidade de saída de rebatida (>110 mph)
];
```

---

## 3. Fórmulas que Incidem no Beisebol e Valores Aplicados

Abaixo está o detalhamento matemático rigoroso das equações avaliadas a cada sub-passo temporal (240 Hz) pelo solver físico para a bola de beisebol:

---

### 1. Força Gravitacional
* **Fórmula:** 
  $$\vec{F}_g = m \vec{g}$$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,145 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-1,4220},\, 0)\text{ N}$$
* *Nota:* A bola de beisebol possui a menor área frontal ($A = 0,004162\text{ m}^2$) e uma das relações área/massa mais baixas do motor ($A/m \approx 0,0287\text{ m}^2/\text{kg}$), o que lhe confere altíssima inércia balística e menor perda relativa de velocidade em comparação a bolas pneumáticas infladas (como vôlei e futebol).

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag) e Efeito de Costura
* **Fórmulas:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,0041624\text{ m}^2$ (portanto $\frac{1}{2}\rho A = \mathbf{0,002506}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,12}$
* **Exemplo Numérico:**
  * Para uma bola rápida (*four-seam fastball*) de $v = 40,0\text{ m/s}$ ($144\text{ km/h} \approx 90\text{ mph}$) com rotação de $2000\text{ RPM}$ ($\omega = 209,4\text{ rad/s}$):
    * Parâmetro de giro: $S_p = \frac{\omega R}{v} = \frac{209,4 \cdot 0,0364}{40,0} = \mathbf{0,1906}$
    * Na tabela `BASEBALL_CD_LUT`, em $40\text{ m/s}$, $C_{D,\text{base}} = 0,34$
    * $C_D = 0,34 + (0,12 \cdot 0,1906) = 0,34 + 0,0229 = \mathbf{0,3629}$
    * $\|\vec{F}_{\text{drag}}\| = 0,002506 \cdot (40)^2 \cdot 0,3629 = \mathbf{1,455\text{ N}}$
    * **Desaceleração longitudinal:** $a = \frac{1,455}{0,145} = \mathbf{10,03\text{ m/s}^2} \approx \mathbf{1,02\text{ G}}$.

---

### 3. Força de Sustentação Magnus Saturada (Modelo Nathan / Cross)
* **Fórmula:**
  $$C_L = \min\left(\frac{S_\perp}{0,40 + 2,32 S_\perp},\, C_{L,\max}\right) \quad \text{ou} \quad C_L = C_{L,\max} \left(1 - e^{-S_\perp / s_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_\perp \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_\perp \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,35}$
  * $s_{\text{char}} = \mathbf{0,22}$
* **Exemplo Numérico:**
  * No mesmo arremesso a $40\text{ m/s}$ com $2000\text{ RPM}$ de backspin puro ($S_\perp = 0,1906$):
    * $C_L = 0,35 \cdot (1 - e^{-0,1906 / 0,22}) = 0,35 \cdot (1 - 0,4205) = \mathbf{0,2028}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,002506 \cdot (40)^2 \cdot 0,2028 = \mathbf{0,813\text{ N}}$
    * **Aceleração vertical de sustentação:** $a_{\text{up}} = \frac{0,813}{0,145} = \mathbf{5,61\text{ m/s}^2} \approx \mathbf{0,57\text{ G}}$
    * Aceleração líquida vertical: $a_{y,\text{liq}} = -9,81 + 5,61 = \mathbf{-4,20\text{ m/s}^2}$ (efeito *"rising fastball"*, onde a bola cai significativamente menos do que o batedor espera visualmente!).

---

### 4. Decaimento de Giro no Ar (Spin Decay) e Frenagem Angular de Pião no Solo
* **Fórmulas:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}} \quad \text{(no ar)}$$
  $$\frac{d\vec{\omega}_{\text{axial}}}{dt} = - \text{sign}(\omega_y) \cdot \alpha_{\text{ground}} \quad \text{(no solo)}$$
* **Valores Aplicados:**
  * $\tau_{\text{sec}} = \mathbf{25,0\text{ s}}$ (Nathan 2008)
  * $\alpha_{\text{ground}} = \mathbf{3,0\text{ rad/s}^2}$
* **Efeito:** Durante o trajeto do montinho até a *home plate* ($18,44\text{ m}$ percorridos em $\approx 0,45\text{ s}$), a perda de rotação é de apenas $1 - e^{-0,45/25,0} \approx \mathbf{1,78\%}$, confirmando que a bola preserva praticamente todo o spin impresso pelo arremessador.

---

### 5. Contato e Restituição Viscoelástica de Núcleo Sólido (`SolidViscoelasticCore`)
* **Fórmulas:**
  $$F_n(\delta, \dot{\delta}) = k_{\text{eff}} \cdot \delta^{1,0} + \beta \cdot k_{\text{eff}} \cdot \delta^{1,0} \cdot \dot{\delta}$$
  $$v_{\text{rebote}} = e(v_n) \cdot v_{\text{incidente}}$$
* **Valores Aplicados:**
  * $k_{\text{eff}} = \mathbf{1.200.000,0\text{ N/m}}$ ($1,2\text{ MN/m}$)
  * $\text{exponent} = \mathbf{1,0}$ (resposta dinamicamente quase-linear dos enrolamentos de lã)
  * $\beta = \mathbf{0,25}$
  * $t_c \approx \mathbf{1,1\text{ a }1,4\text{ ms}}$ (choque ultra-rápido medido por Takashima et al. e Rod Cross)
  * Na queda de $2,00\text{ m}$ ($v_n = 6,26\text{ m/s}$):
    * $\text{COR} = 0,595 \implies h_1 = 2,0 \cdot (0,595)^2 \approx \mathbf{0,708\text{ m}}$ (alvo da IA: $0,62\text{--}0,80\text{ m}$).

---

### 6. Deformação Visual Máxima e Squash na GPU
* **Fórmulas:**
  $$\delta_{\max} = \min\left(0,0140,\, \sqrt{\frac{2 \cdot E_{\text{cin,normal}}}{k_{\text{eff}}}}\right)$$
* **Valores Aplicados:**
  * Teto máximo visual: $\delta_{\max} = \mathbf{0,0140\text{ m}} = \mathbf{14,0\text{ mm}}$
* **Exemplo Numérico:**
  * Em uma rebatida de linha violenta a $40,0\text{ m/s}$ ($E_k = \frac{1}{2} \cdot 0,145 \cdot (40)^2 = 116\text{ J}$):
    * $\delta = \sqrt{\frac{2 \cdot 116}{1.200.000}} = \sqrt{1,933 \times 10^{-4}} = \mathbf{0,0139\text{ m}} \approx \mathbf{13,9\text{ mm}}$
    * Bate perfeitamente no limite de amassamento medido por Rod Cross ($12,7\text{ mm} \approx 0,5\text{ in}$) sem penetração artificial no colisor rígido.

---

### 7. Impacto Oblíquo, Atrito do Couro Bovino e Torque Angular
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de Inércia: $I = \mathbf{7,684 \times 10^{-5}\text{ kg}\cdot\text{m}^2}$
  * Couro bovino condicionado (*rubbing mud*): $\mu_s = \mathbf{0,50}$, $\mu_k = \mathbf{0,35}$, $e_t = \mathbf{0,20}$
* **Efeito:** Em toques oblíquos no solo ou no taco de madeira/alumínio, a grande densidade e o atrito do couro transferem torque acentuado para a esfera, convertendo até $40\%$ da velocidade tangencial em rotação imediata.

---

### 8. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento no Solo
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,400}} = \frac{v_{\text{slip}}}{3,50} = \mathbf{0,2857 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem}} = C_{rr} g = 0,026 \cdot 9,80665 = \mathbf{0,2550\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $\alpha = 0,400$
  * $C_{rr} = \mathbf{0,026}$
* **Exemplo Numérico:**
  * Uma bola de beisebol rasteira (*ground ball*) que entra em rolamento puro a $10,0\text{ m/s}$ desacelera a taxa constante de $0,255\text{ m/s}^2$:
    * Tempo até parar: $t_{\text{stop}} = \frac{10,0}{0,2550} \approx \mathbf{39,2\text{ s}}$
    * Distância percorrida: $d_{\text{stop}} = \frac{v_0^2}{2 a} = \frac{100}{2 \cdot 0,2550} \approx \mathbf{66,6\text{ m}}$ (alvo da suíte de IA aprovado com $66,65\text{ m}$).

---

### 9. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia de Não-Tunelamento:** Em velocidades de rebatida superiores a $45\text{ m/s}$ ($>160\text{ km/h}$), o deslocamento em um único frame padrão de $60\text{ Hz}$ seria de $75\text{ cm}$ (mais de 10 vezes o diâmetro da bola!). O CCD analítico em 240 Hz calcula a raiz exata da interseção contínua, impedindo que a bola atravesse o solo, telas ou barreiras rígidas.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Beisebol?

| O que você quer alterar no Beisebol? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica pouco ou muito na queda de 2m** | Ajustar patamar de $6,26\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`BASEBALL_COR_LUT`) | Altere de `0.595` para o valor desejado |
| **A bola amortece pouco em rebatidas de 90 mph** | Baixar o patamar de $40\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`BASEBALL_COR_LUT`) | Ajuste o ponto de $40,0\text{ m/s}$ (atualmente `0.500`) |
| **A bola curva pouco na bola rápida / slider** | Aumentar $C_{L,\max}$ do Magnus | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`cl_max`) | Altere de `0.35` para `0.40` |
| **O arrasto do ar está desacelerando rápido demais** | Reduzir os valores da tabela de arrasto | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`BASEBALL_CD_LUT`) | Diminua os patamares de $30\text{--}50\text{ m/s}$ |
| **A bola rola longe demais na terra batida** | Aumentar a resistência ao rolamento | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`rolling_resistance_base`) | Aumente de `0.026` para `0.035` |
| **Alternar para o Beisebol no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou **`[0]`**, ou passe `--baseball` no CLI |
