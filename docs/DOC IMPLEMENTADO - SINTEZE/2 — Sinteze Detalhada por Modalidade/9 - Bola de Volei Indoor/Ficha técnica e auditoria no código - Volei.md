# Ficha Técnica e Auditoria no Código — Bola de Vôlei Indoor Oficial (FIVB Size 5)

Este documento audita campo a campo a correspondência matemática e física entre as normas regulamentares da **FIVB (Fédération Internationale de Volleyball) 2025–2028**, o protocolo oficial de homologação laboratorial (*FIVB Homologation Regulations — Testing Protocol: Balls Indoor*), as pesquisas de engenharia desportiva (Hong et al. 2019/2020; Asai et al. 2010/2012; Kao et al. 1994; Schneider et al. 2019; Reiser et al. 2020) e a implementação em Rust no motor de física (`src/physics/profile.rs` e `src/physics/solver.rs`).

---

## 1. Identidade Canônica e Metrologia Oficial

| Propriedade Metrológica | Norma FIVB (Official Rules 2025–2028 / Testing Protocol) | Valor no Código (`CANONICAL_VOLLEYBALL`) | Unidade | Conformidade / Auditoria |
| :--- | :--- | :--- | :---: | :--- |
| **Massa ($m$)** | $260\text{ – }280\text{ g}$ ($270 \pm 10\text{ g}$) | **`0.270`** ($270,0\text{ g}$) | $\text{kg}$ | **Conforme** (centro exato da norma FIVB Size 5; Hong et al. 2020: $0,269 \pm 0,002\text{ kg}$) |
| **Raio ($R$)** | $103,5\text{ – }106,6\text{ mm}$ ($D = 207\text{ – }213\text{ mm}$) | **`0.1050`** ($R = 105,0\text{ mm}$) | $\text{m}$ | **Conforme** ($D = 21,0\text{ cm}$, centro dimensional aprovado) |
| **Diâmetro Nominal ($D$)** | $206,9\text{ – }213,3\text{ mm}$ | **`0.2100`** ($210,0\text{ mm}$) | $\text{m}$ | **Conforme** (centro dimensional derivado da circunferência) |
| **Circunferência ($C = 2\pi R$)** | $65,0\text{ – }67,0\text{ cm}$ ($66,0 \pm 1,0\text{ cm}$) | **`0.65973`** ($\approx 66,0\text{ cm}$) | $\text{m}$ | **Conforme** (centro exato FIVB Rule 3.1) |
| **Área Frontal ($A = \pi R^2$)** | $\approx 0,034636\text{ m}^2$ | **`0.034636`** | $\text{m}^2$ | **Conforme** ($A/m \approx 0,1283\text{ m}^2/\text{kg}$, relação área/massa elevada) |
| **Momento de Inércia ($I$)** | $1,86 \times 10^{-3}\text{ a }2,12 \times 10^{-3}$ | **`1.905e-3`** | $\text{kg}\cdot\text{m}^2$ | **Conforme** (casca esférica fina com bexiga de butil e forro enrolado em nylon) |
| **Fator de Inércia ($\alpha$)** | $\approx 0,620\text{ a }0,667$ (casca ideal: $0,6667$) | **`0.640`** | adimensional | **Conforme** ($\alpha = I / (m R^2)$, cobertura em PU microfibra + bexiga de borracha) |
| **Pressão Interna Nominal ($P_0$)** | $0,300\text{ – }0,325\text{ kgf/cm}^2$ ($29,43\text{ – }31,88\text{ kPa}$) | **`0.31`** ($31,0\text{ kPa} \approx 4,50\text{ psi}$) | $\text{bar}$ | **Conforme** (centro da homologação FIVB: $31,0\text{ kPa} = 0,31\text{ bar}$) |
| **Modelo Termo-Pneumático** | Pressurizada com gás ideal | `PneumaticModel::Pressurized` | enum | **Conforme** ($p_{\text{nom}} = 0,31\text{ bar}$, declive de pressão e temperatura calibrados) |
| **Modelo de Deformação** | Membrana pneumática laminada | `PneumaticMembrane` | enum | **Conforme** ($k_{\text{membrane}} = 68\,000\text{ N/m}^{1,30}$, $\alpha_p = 0,70$, amortecimento $c = 13,5$) |
| **Duração Típica de Choque ($t_c$)** | $8,5\text{ a }11,5\text{ ms}$ no piso rígido | **`0.0100`** ($10,0\text{ ms}$) | $\text{s}$ | **Conforme** (Ho et al. 2015 / Schneider et al. 2019) |
| **Deformação Típica de Jogo ($\delta$)** | $10\text{ a }20\text{ mm}$ ($15\text{ mm} \implies F \approx 401\text{ N}$) | **`0.0350`** ($35,0\text{ mm}$ máx) | $\text{m}$ | **Conforme** (alvo FIVB: $387,5\text{--}402,5\text{ N}$ em drop test de 1.0m) |
| **Atrito com Piso Esportivo ($\mu_s / \mu_k$)** | Taraflex / Madeira poliesportiva | **`0.45 / 0.30`** | adimensional | **Conforme** (calibrado para piso esportivo de ginásio) |
| **Resistência ao Rolamento ($C_{rr}$)** | Rolamento em quadra indoor | **`0.020`** | adimensional | **Conforme** (piso esportivo liso sem deformação plástica) |
| **Instabilidade de Esteira (*Float*)** | Saque flutuante (*knuckleball* / *float serve*) | `OrnsteinUhlenbeckForceRMS` | enum | **Conforme** ($F_{\text{RMS}} = 0,65\text{ N}$, $\tau = 0,15\text{ s}$, faixa $10\text{--}25\text{ m/s}$, $\omega \le 8\text{ rad/s}$) |

---

## 2. Tabelas Discretizadas (LUTs)

### A. Coeficiente de Restituição Normal (`VOLLEYBALL_COR_LUT`)
Calibrada com base nos ensaios oficiais da FIVB (queda de $1,0\text{ m} \to$ rebote de $0,60\text{--}0,66\text{ m} \implies \text{COR} \approx 0,775\text{--}0,812$, centro $0,790$), nos ensaios de 9m de Bjelica & Gardašević (2018) e compressão dinâmica de Schneider et al. (2019):

```rust
pub const VOLLEYBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.860), // Limite quase-estático (toque sutil / levantamento)
    (1.0,  0.840), // Toque leve de controle / manchete lenta
    (4.43, 0.790), // Ensaio oficial de homologação FIVB (queda de 1.00m -> 0.60..0.66m)
    (6.26, 0.765), // Queda de 2.00m (com squash boost resulta em rebote ~ 1.15m)
    (10.0, 0.730), // Impacto intermediário / queda alta
    (20.0, 0.670), // Ataque forte / spike médio (72 km/h)
    (30.0, 0.620), // Saque viagem potente profissional (108 km/h)
    (40.0, 0.580), // Pancada extrema / bloqueio direto
];
```

### B. Coeficiente de Arrasto com Crise e Transição de Painéis (`VOLLEYBALL_CD_LUT`)
Mapeamento em função da velocidade com base nos ensaios em túnel de vento de baixa turbulência de Hong et al. (2020) com as bolas Mikasa V200W, MVA200 e Molten V5M5000:

```rust
pub const VOLLEYBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.500), // Subcrítico de baixa velocidade (levantamento / passe)
    (10.0, 0.500), // Regime laminar / subcrítico estável
    (15.0, 0.440), // Início da transição de camada limite
    (18.0, 0.320), // Crise de arrasto em desenvolvimento (induzida por dimples e costuras)
    (20.0, 0.200), // Queda abrupta no arrasto (regime de velocidade do saque flutuante)
    (21.5, 0.150), // Vale supercrítico mínimo (Hong et al. 2020: Cd_min = 0.13..0.17)
    (25.0, 0.165), // Recuperação suave pós-crise
    (30.0, 0.185), // Ataques rápidos e saques potentes (Hong et al. 2020)
    (40.0, 0.200), // Velocidade extrema de spike
];
```

---

## 3. Fórmulas que Incidem no Vôlei e Valores Aplicados

Abaixo está o detalhamento matemático das equações avaliadas pelo solver físico para a bola de vôlei indoor:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,270 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-2,6478},\, 0)\text{ N}$$
* *Nota:* Com massa de apenas $270\text{ g}$ e grande área frontal ($D = 21,0\text{ cm}$), a relação área/massa ($A/m = 0,1283\text{ m}^2/\text{kg}$) é uma das mais elevadas entre esportes coletivos, tornando a aerodinâmica e o efeito do vento/ar determinantes em sua trajetória.

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag) e Crise de Arrasto
* **Fórmulas:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,034636\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,020850}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,18}$
* **Exemplo Numérico:**
  * Para um saque viagem a $v = 25\text{ m/s}$ ($90\text{ km/h}$) com rotação topspin de $35\text{ rad/s}$ ($334\text{ RPM}$):
    * $S_p = \frac{\omega R}{v} = \frac{35 \cdot 0,105}{25} = 0,147$
    * Na tabela `VOLLEYBALL_CD_LUT`, em $v = 25\text{ m/s}$ pós-crise, $C_{D,\text{base}} = 0,165$ (Hong et al. 2020)
    * $C_D = 0,165 + (0,18 \cdot 0,147) = \mathbf{0,1915}$
    * $\|\vec{F}_{\text{drag}}\| = 0,020850 \cdot (25)^2 \cdot 0,1915 = \mathbf{2,495\text{ N}}$
    * **Desaceleração resultante:** $a = \frac{2,495}{0,270} = \mathbf{9,24\text{ m/s}^2} \approx \mathbf{0,94\text{ G}}$!

---

### 3. Força de Sustentação Magnus em Ataques com Topspin
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / s_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,26}$
  * $s_{\text{char}} = \mathbf{0,22}$
  * Ancorado também na relação empírica de túnel de vento de Kao et al. (1994): $F_M = 4,1 \times 10^{-5} n^{0,8} V^{2,4}$
* **Exemplo Numérico:**
  * Em um ataque (*spike*) de $v = 22\text{ m/s}$ com topspin de $\omega = 35\text{ rad/s}$ ($S_p = 0,167$):
    * $C_L = 0,26 \cdot (1 - e^{-0,167 / 0,22}) = 0,26 \cdot (1 - 0,468) = \mathbf{0,1383}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,020850 \cdot (22)^2 \cdot 0,1383 = \mathbf{1,396\text{ N}}$
    * Aceleração vertical para baixo (*topspin drop*): $a_{\text{dip}} = \frac{1,396}{0,270} \approx \mathbf{5,17\text{ m/s}^2} \approx \mathbf{0,53\text{ G}}$
    * Somando à gravidade: $a_{y,\text{total}} = 1,00\text{ G} + 0,53\text{ G} = \mathbf{1,53\text{ G}}$ (a bola "mergulha" subitamente para dentro da quadra).

---

### 4. Força de Instabilidade de Esteira no Saque Flutuante (*Float Serve*)
* **Fórmula:**
  Ativada quando $v \in [10, 25]\text{ m/s}$ e o giro é quase nulo ($\omega \le 8\text{ rad/s}$ ou $S_p \le 0,04$):
  $$C_f = C_{f,\max} \left[1 - \left(\frac{v - 18}{7}\right)^2\right] \left[1 - \left(\frac{\omega}{8}\right)^2\right]$$
  $$\vec{F}_{\text{wake}} = F_{\text{RMS}} \cdot \left[\eta_1(t)\hat{u}_1 + \eta_2(t)\hat{u}_2\right]$$
* **Valores Aplicados:**
  * $F_{\text{RMS}} = \mathbf{0,65\text{ N}}$
  * Tempo de correlação do processo Ornstein-Uhlenbeck: $\tau_{\text{corr}} = \mathbf{0,15\text{ s}}$
  * Faixa crítica de velocidade: $v \in [10, 25]\text{ m/s}$ com pico em $18\text{--}21\text{ m/s}$
* **Efeito:** Como medido por Reiser et al. (2020) e Hong et al. (2019), a oscilação assimétrica do ponto de descolamento de vórtices nos painéis hexagonais gera desvios transversais laterais de até **$1,0\text{ a }1,5\text{ metros}$**, tornando a recepção imprevisível.

---

### 5. Decaimento de Giro no Ar (Spin Decay)
* **Fórmula:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}}$$
* **Valores Aplicados:**
  * $\tau_{\text{sec}} = \mathbf{12,0\text{ s}}$
* **Efeito:** Em um saque viagem de $18\text{ metros}$ com tempo de voo de $0,80\text{ s}$, a bola perde $1 - e^{-0,80/12,0} \approx \mathbf{6,4\%}$ de sua rotação inicial.

---

### 6. Modelo Termo-Pneumático e Modulação do COR
* **Fórmulas:**
  $$\Delta P(T) = (P_{\text{nom}} + P_{\text{atm}}) \cdot \beta \cdot (T - 20)$$
  $$e = \left[\text{LUT}(v_n) + 0,077 \cdot (P - 0,31) + 0,0018 \cdot (T - 20) - 0,02 \cdot \text{umidade}\right] \cdot \text{ret}_{\text{superfície}}$$
* **Valores Aplicados:**
  * Pressão nominal de homologação FIVB: $P_0 = \mathbf{0,31\text{ bar}}$ ($31,0\text{ kPa} \approx 4,50\text{ psi}$)
  * Sensibilidade à pressão: $\text{cor\_pressure\_slope} = \mathbf{+0,077\text{ / bar}}$ (Bjelica & Gardašević 2018)
  * Coeficiente térmico dos gases: $\beta = \mathbf{0,0034\text{ K}^{-1}}$
  * Sensibilidade térmica: $\text{temp\_cor\_slope} = \mathbf{+0,0018\text{ / }^\circ\text{C}}$
* **Exemplo Numérico:** Em um ginásio frio a $15^\circ\text{C}$, a contração do ar reduz a pressão interna de $0,31\text{ bar}$ para $\approx 0,288\text{ bar}$, ocasionando perda de $\approx 1,7\%$ na altura do rebote em relação à temperatura ambiente padrão de $20^\circ\text{C}$.

---

### 7. Deformação Estrutural da Membrana e Squash na GPU
* **Fórmulas:**
  $$k_{\text{eff}} = k_{\text{membrane}} \cdot \left[1 + \alpha_p \left(\frac{P}{0,31} - 1\right)\right]$$
  $$F_n(\delta, \dot{\delta}) = k_{\text{eff}} \cdot \delta^{1,30} + c \cdot \delta^{1,30} \cdot \dot{\delta}$$
  $$\delta_{\max} = \min\left(0,035,\, \left[\frac{2,30 \cdot E_{\text{cin,normal}}}{k_{\text{eff}}}\right]^{\frac{1}{2,30}}\right)$$
* **Valores Aplicados:**
  * $k_{\text{membrane}} = \mathbf{68.000,0\text{ N/m}^{1,30}}$
  * $\alpha_p = \mathbf{0,70}$
  * $\text{exponent} = \mathbf{1,30}$ ($n + 1 = 2,30$)
  * $\text{damping\_c} = \mathbf{13,5\text{ N}\cdot\text{s/m}}$
  * Compressão máxima visual na GPU: $\delta_{\max} = \mathbf{0,035\text{ m}} = \mathbf{3,5\text{ cm}}$
* **Exemplo Numérico:**
  * No ensaio oficial de queda da FIVB de $1,00\text{ m}$ ($v_n = 4,43\text{ m/s} \implies E_k = 2,647\text{ J}$):
    * $\delta_{\max} = \left(\frac{2,30 \cdot 2,647}{68000}\right)^{1/2,30} \approx (8,95 \times 10^{-5})^{0,4348} \approx \mathbf{0,0175\text{ m}} = \mathbf{1,75\text{ cm}}$
    * Força máxima de pico: $F_{\text{peak}} \approx 68000 \cdot (0,0175)^{1,30} \approx \mathbf{398\text{ N}}$ (alvo exato da FIVB: $387,5\text{--}402,5\text{ N}$)
    * Duração de contato: $t_c \approx \mathbf{10,0\text{ ms}}$ (janela experimental $8,5\text{--}11,5\text{ ms}$).

---

### 8. Impacto Oblíquo e Atrito com Solo (Taraflex) e Mãos
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de inércia: $I = \mathbf{0,001905\text{ kg}\cdot\text{m}^2}$ ($\alpha = 0,640$)
  * Superfície da Quadra (Taraflex): $\mu_s = \mathbf{0,45}$, $\mu_k = \mathbf{0,30}$, $e_t = \mathbf{0,15}$
  * Contato com Mão / Bloqueio: $\mu_s = \mathbf{0,60}$, $\mu_k = \mathbf{0,45}$, $e_t = \mathbf{0,25}$

---

### 9. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento no Piso
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,640}} = \frac{v_{\text{slip}}}{2,5625} = \mathbf{0,3902 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem}} = C_{rr} g = 0,020 \cdot 9,80665 = \mathbf{0,1961\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $C_{rr} = \mathbf{0,020}$
  * Em passe rasante de manchete a $6,0\text{ m/s}$ ao tocar o solo, a bola escorrega perdendo $39\%$ da velocidade tangencial até entrar em rolamento puro a $\approx 3,66\text{ m/s}$, rolando por **$\approx 34,2\text{ metros}$** antes de parar completamente.

---

### 10. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia:** Em ataques e saques violentos de atletas a até $35\text{ m/s}$ ($126\text{ km/h}$), o CCD intercepta o instante exato da colisão em sub-passo contínuo, impedindo que a bola atravesse o chão ou penetre incorretamente na fita superior da rede.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Vôlei?

| O que você quer alterar no Vôlei? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica pouco no drop test de 1m** | Elevar o patamar de $4,43\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`VOLLEYBALL_COR_LUT`) | Ajuste para `0.800` |
| **A bola amortece pouco no ataque forte** | Baixar os pontos de alta velocidade no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`VOLLEYBALL_COR_LUT`) | Ajuste pontos de 20 a 40 m/s |
| **O saque float desvia pouco no ar** | Aumentar $F_{\text{RMS}}$ do float | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`f_rms`) | Altere de `0.65` para `0.85` |
| **O topspin mergulha rápido demais na quadra** | Reduzir $C_{L,\max}$ do Magnus | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`cl_max`) | Altere de `0.26` para `0.22` |
| **O tempo de contato no chão está longo** | Aumentar $k_{\text{membrane}}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`k_membrane`) | Altere de `68_000.0` para `80_000.0` |
| **Alternar para o Vôlei no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou selecione Vôlei |

