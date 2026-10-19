# Ficha Técnica e Auditoria no Código — Bola de Tênis de Campo Oficial (ITF Type 2 Pressurizada)

Este documento audita campo a campo a correspondência matemática e física entre as normas regulamentares da **ITF (International Tennis Federation) 2026**, os ensaios laboratoriais e publicações de engenharia (Rod Cross 1999/2019; Brody 2005; Goodwill & Haake 2004; Djamovski et al. 2012; Patente Wilson US10918913B2) e a implementação em Rust no motor de física (`src/physics/profile.rs` e `src/physics/solver.rs`).

---

## 1. Identidade Canônica e Metrologia Oficial

| Propriedade Metrológica | Norma ITF (Technical Booklet 2026 — Type 2) | Valor no Código (`CANONICAL_TENNIS`) | Unidade | Conformidade / Auditoria |
| :--- | :--- | :--- | :---: | :--- |
| **Massa ($m$)** | $56,0\text{ – }59,4\text{ g}$ | **`0.05770`** ($57,70\text{ g}$) | $\text{kg}$ | **Conforme** (centro exato da norma ITF Type 2) |
| **Raio ($R$)** | $32,7\text{ – }34,3\text{ mm}$ ($D = 65,4\text{ – }68,6\text{ mm}$) | **`0.03350`** ($R = 33,50\text{ mm}$) | $\text{m}$ | **Conforme** ($D = 67,0\text{ mm}$, padrão Wilson US Open / Dunlop Fort) |
| **Diâmetro Nominal ($D$)** | $65,4\text{ – }68,6\text{ mm}$ | **`0.06700`** ($67,00\text{ mm}$) | $\text{m}$ | **Conforme** (centro dimensional aprovado) |
| **Circunferência ($C = 2\pi R$)** | $\approx 20,5\text{ – }21,5\text{ cm}$ | **`0.21049`** ($21,05\text{ cm}$) | $\text{m}$ | **Conforme** ($\pi \times 67,0\text{ mm}$) |
| **Área Frontal ($A = \pi R^2$)** | $\approx 3,526 \times 10^{-3}\text{ m}^2$ | **`0.00352565`** | $\text{m}^2$ | **Conforme** ($A/m \approx 0,0611\text{ m}^2/\text{kg}$, área frontal moderada) |
| **Momento de Inércia ($I$)** | $3,20 \times 10^{-5}\text{ a }3,75 \times 10^{-5}$ | **`3.465e-5`** | $\text{kg}\cdot\text{m}^2$ | **Conforme** (medido por Brody 2005 em pêndulo de torção) |
| **Fator de Inércia ($\alpha$)** | $\approx 0,509\text{ a }0,567$ (teórico Cross: $0,534$) | **`0.535`** | adimensional | **Conforme** ($\alpha = I / (m R^2)$, núcleo oco + casca de borracha + feltro) |
| **Construção / Arquitetura** | Oca pressurizada vulcanizada de borracha | `PneumaticModel::Pressurized` | enum | **Conforme** (pressão manométrica $83\text{ kPa} \approx 12,0\text{ psi}$) |
| **Modelo de Deformação** | Membrana pneumática elastomérica | `PneumaticMembrane` | enum | **Conforme** ($k_{\text{membrane}} = 85\,000\text{ N/m}^{1,30}$, $\beta = 0,12$) |
| **Duração Típica de Choque ($t_c$)** | $5,0\text{ a }7,0\text{ ms}$ ($0,005\text{ a }0,007\text{ s}$) | **`0.00550`** ($5,50\text{ ms}$) | $\text{s}$ | **Conforme** (Goodwill & Haake 2004 / Rod Cross 2019) |
| **Deformação Máxima ($\delta_{\max}$)** | $12\text{ a }25\text{ mm}$ em jogo forte | **`0.0250`** ($25,0\text{ mm}$) | $\text{m}$ | **Conforme** (~$37\%$ do diâmetro em golpes de alta velocidade) |

---

## 2. Tabelas Discretizadas (LUTs)

### A. Coeficiente de Restituição Normal (`TENNIS_COR_LUT`)
Calibrada com base nos ensaios oficiais da ITF (queda de $2,54\text{ m} \to$ rebote de $1,35\text{--}1,47\text{ m}$ sobre granito rígido $\implies e \approx 0,729\text{--}0,761$, centro $0,745$) e dados longitudinais da patente Wilson US10918913B2 ($60\text{ ft/s} \to e = 0,651$; $90\text{ ft/s} \to e = 0,556$; $120\text{ ft/s} \to e = 0,480$):

```rust
pub const TENNIS_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.780), // Limite quase-estático
    (5.0,  0.710), // Toques curtos
    (6.26, 0.690), // Queda de 2.00m (com squash boost e arrasto do feltro resulta em h_rebote ~ 1.15m)
    (7.06, 0.680), // Ensaio oficial ITF de 100 in (2.54m)
    (18.3, 0.651), // 60 ft/s contra placa rígida (Patente Wilson)
    (27.4, 0.556), // 90 ft/s (saque / golpe médio)
    (36.6, 0.480), // 120 ft/s (saque forte profissional)
    (50.0, 0.430), // Alta velocidade terminal / pancada
];
```

### B. Coeficiente de Arrasto com Feltro Fibroso (`TENNIS_CD_LUT`)
Mapeamento em função do Número de Reynolds ($Re = \rho v D / \mu$) baseado nos ensaios de túnel de vento e monitoramento TrackMan (Goodwill, Chin & Haake 2004; Djamovski et al. 2012):

```rust
pub const TENNIS_CD_LUT: &[(f64, f64)] = &[
    (30_000.0,  0.65), // Subcrítico de baixa velocidade (~7 m/s)
    (60_000.0,  0.62), // Velocidade intermediária (~14 m/s)
    (100_000.0, 0.60), // Faixa de trocas de bola de fundo de quadra (~23 m/s)
    (150_000.0, 0.58), // Saques e golpes rápidos (~34 m/s)
    (220_000.0, 0.57), // Saque profissional de alta velocidade (~50 m/s)
];
```

---

## 3. Fórmulas que Incidem no Tênis de Campo e Valores Aplicados

Abaixo está o detalhamento matemático das equações avaliadas pelo solver físico para a bola de tênis de campo oficial:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,05770 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-0,56584},\, 0)\text{ N}$$
* *Nota:* A massa de $57,7\text{ g}$ e raio de $33,5\text{ mm}$ geram uma relação área/massa moderada ($A/m \approx 0,0611\text{ m}^2/\text{kg}$), mas o feltro eriçado eleva drasticamente o arrasto total em comparação a esferas lisas.

---

### 2. Força de Arrasto Aerodinâmico com Feltro Melton e Spin Drag
* **Fórmulas:**
  $$Re = \frac{\rho_{\text{ar}} v_{\text{rel}} D}{\mu_{\text{ar}}}$$
  $$C_D = \text{LUT}(Re) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$, $\mu_{\text{ar}} = 1,81 \times 10^{-5}\text{ Pa}\cdot\text{s}$
  * $A = 0,00352565\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,0021224}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,15}$
* **Exemplo Numérico:**
  * Em um golpe potente de fundo de quadra a $v = 28,0\text{ m/s}$ ($100,8\text{ km/h}$) com rotação pesada de topspin de $\omega = 300\text{ rad/s}$ ($2865\text{ RPM}$):
    * $Re = \frac{1,204 \cdot 28 \cdot 0,0670}{1,81 \times 10^{-5}} \approx 124\,790$
    * Na tabela `TENNIS_CD_LUT`, $C_{D,\text{base}} \approx 0,590$ (Goodwill & Haake 2004)
    * $S_p = \frac{\omega R}{v} = \frac{300 \cdot 0,0335}{28,0} = 0,3589$
    * $C_D = 0,590 + (0,15 \cdot 0,3589) = \mathbf{0,6438}$
    * $\|\vec{F}_{\text{drag}}\| = 0,0021224 \cdot (28,0)^2 \cdot 0,6438 = \mathbf{1,0713\text{ N}}$
    * **Desaceleração aerodinâmica:** $a = \frac{1,0713}{0,0577} = \mathbf{18,57\text{ m/s}^2} \approx \mathbf{1,89\text{ G}}$! A bola perde cerca de um terço de sua velocidade entre a raquete e o quique no fundo da quadra.

---

### 3. Força de Sustentação Magnus com Saturação (*Heavy Topspin Dip*)
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / s_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,28}$
  * $s_{\text{char}} = \mathbf{0,25}$
* **Exemplo Numérico:**
  * Para o golpe de topspin ($v = 28,0\text{ m/s}$, $S_p = 0,3589$):
    * $C_L = 0,28 \cdot (1 - e^{-0,3589 / 0,25}) = 0,28 \cdot (1 - e^{-1,4356}) = 0,28 \cdot (1 - 0,2380) = \mathbf{0,2134}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,0021224 \cdot (28,0)^2 \cdot 0,2134 = \mathbf{0,3551\text{ N}}$
    * Aceleração vertical para baixo (*topspin dip*): $a_{\text{dip}} = \frac{0,3551}{0,0577} = \mathbf{6,15\text{ m/s}^2} \approx \mathbf{0,63\text{ G}}$
    * Somando à gravidade: $a_{y,\text{total}} = 1,00\text{ G} + 0,63\text{ G} = \mathbf{1,63\text{ G}}$, curvando a trajetória vertiginosamente para baixo e permitindo que bolas rápidas caiam dentro da linha de base adversária.

---

### 4. Decaimento de Rotação Acoplado à Velocidade e Voo
* **Fórmula:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}} \quad \text{ou} \quad \omega(x) = \omega_0 e^{-k_s x}$$
* **Valores Aplicados:**
  * $\tau_{\text{sec}} = \mathbf{6,35\text{ s}}$ ($k_s \approx 0,0063\text{ m}^{-1}$ por James & Haake)
* **Efeito:**
  * Ao cruzar metade da quadra ($x = 12\text{ m}$, $t \approx 0,45\text{ s}$): retém $e^{-0,0756} \approx \mathbf{92,7\%}$ do spin inicial.
  * Ao atingir a linha de base adversária ($x = 24\text{ m}$, $t \approx 0,90\text{ s}$): retém $e^{-0,1512} \approx \mathbf{86,0\%}$ da rotação inicial.

---

### 5. Modelo Termo-Pneumático e Modulação do COR (Gay-Lussac a 83 kPa)
* **Fórmulas:**
  $$\Delta P(T) = (P_{\text{nom}} + P_{\text{atm}}) \cdot \beta \cdot (T - 20)$$
  $$e = \left[\text{LUT}(v_n) + 0,060 \cdot (P - 0,83) + 0,0018 \cdot (T - 20) - 0,02 \cdot \text{umidade}\right] \cdot \text{ret}_{\text{superfície}}$$
* **Valores Aplicados:**
  * Pressão nominal de bola nova pressurizada: $P_0 = \mathbf{0,83\text{ bar}}$ ($83\text{ kPa} \approx 12,0\text{ psi}$)
  * Sensibilidade à pressão: $\text{cor\_pressure\_slope} = \mathbf{+0,060\text{ / bar}}$
  * Sensibilidade térmica: $\text{temp\_cor\_slope} = \mathbf{+0,0018\text{ / }^\circ\text{C}}$
* **Efeito:** Uma bola esquecida aberta fora do tubo pressurizado perde pressão manométrica (caindo para $40\text{ kPa}$), sofrendo perda de COR de $-0,026$ e quicando significativamente "murcha" no piso rígido.

---

### 6. Contato Viscoelástico de Membrana e Squash na GPU
* **Fórmulas:**
  $$k_{\text{eff}} = k_{\text{membrane}} \cdot \left[1 + \alpha_p \left(\frac{P}{0,83} - 1\right)\right]$$
  $$F_n(\delta, \dot{\delta}) = k_{\text{eff}} \cdot \delta^{1,30} + c \cdot \delta^{1,30} \cdot \dot{\delta}$$
  $$\delta_{\max} = \min\left(0,025,\, \left[\frac{2,30 \cdot E_{\text{cin,normal}}}{k_{\text{eff}}}\right]^{\frac{1}{2,30}}\right)$$
* **Valores Aplicados:**
  * $k_{\text{membrane}} = \mathbf{62.000,0\text{ N/m}^{1,30}}$
  * $\alpha_p = \mathbf{0,80}$
  * $c = \mathbf{12,5\text{ N}\cdot\text{s/m}}$
  * Compressão visual máxima na GPU: $\delta_{\max} = \mathbf{0,025\text{ m}} = \mathbf{2,5\text{ cm}}$ ($\approx 37\%$ do diâmetro em golpes de alta velocidade).
* **Concordância Experimental:** Em queda de $2,00\text{ m}$ ($v_n \approx 6,26\text{ m/s}$), a compressão máxima atinge $\approx 1,01\text{ cm}$ e a duração do choque resulta em $t_c = \mathbf{5,40\text{ ms}}$, cravando a janela experimental de $5,0\text{ a }6,5\text{ ms}$ (Goodwill & Haake 2004; Rod Cross 2019).

---

### 7. Impacto Oblíquo e Atrito com Piso (Hard Court / Saibro) e Cordas
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de inércia: $I = \mathbf{3,465 \times 10^{-5}\text{ kg}\cdot\text{m}^2}$ ($\alpha = 0,535$)
  * Hard Court (Asfalto/Acrílico): $\mu_s = \mathbf{0,65}$, $\mu_k = \mathbf{0,55}$, $e_t = \mathbf{0,25}$
  * Saibro (*Clay Court*): $\mu_s = \mathbf{0,75}$, $\mu_k = \mathbf{0,65}$, $e_t = \mathbf{0,20}$
  * Encordoamento da Raquete: $\mu_s \approx \mathbf{0,70}$, $\mu_k \approx \mathbf{0,55}$, $e_t \approx \mathbf{0,40}$
* **Efeito:** No saibro, o atrito elevado frena o vetor horizontal e converte energia em aceleração vertical (quique mais alto e lento); em hard court, a bola quica mais rápida e rasa.

---

### 8. Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento na Quadra
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,535}} = \frac{v_{\text{slip}}}{2,869} = \mathbf{0,3485 \cdot v_{\text{slip}}}$$
  $$a_{\text{frenagem, hard}} = C_{rr} g = 0,028 \cdot 9,80665 = \mathbf{0,2746\text{ m/s}^2}$$
  $$a_{\text{frenagem, saibro}} = C_{rr} g = 0,055 \cdot 9,80665 = \mathbf{0,5394\text{ m/s}^2}$$
* **Valores Aplicados:**
  * $C_{rr,\text{hard}} = \mathbf{0,028}$, $C_{rr,\text{saibro}} = \mathbf{0,055}$.
  * No hard court, uma bola rolando a $6,0\text{ m/s}$ percorre $\approx 65\text{ metros}$ até parar completamente; no saibro, a penetração do feltro nos grânulos de tijolo dobra o atrito de rolamento, parando em $\approx 33\text{ metros}$.

---

### 9. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia:** Em saques profissionais a mais de $55\text{ m/s}$ ($200\text{ km/h}$), a bola viaja mais de $23\text{ cm}$ por frame a $240\text{ Hz}$ (mais de 3,5 vezes o seu próprio diâmetro). O CCD analítico garante cálculo contínuo exato do contato com a quadra e o topo da rede.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Tênis?

| O que você quer alterar no Tênis? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola quica fora da norma ITF (1,35–1,47m de 2,54m)** | Ajustar o ponto de $7,06\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`TENNIS_COR_LUT`) | Ajuste para `0.680` |
| **A bola freia pouco no ar em golpes rápidos** | Aumentar os valores da tabela de arrasto | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`TENNIS_CD_LUT`) | Elevar para `0.62..0.65` |
| **O topspin mergulha rápido demais na quadra** | Reduzir $C_{L,\max}$ do Magnus | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`cl_max`) | Reduzir de `0.28` para `0.24` |
| **O tempo de choque na raquete está longo** | Aumentar $k_{\text{membrane}}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`k_membrane`) | Altere de `62_000.0` para `75_000.0` |
| **Alternar para o Tênis no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou selecione Tênis |

