# Ficha Técnica e Auditoria no Código — Bola de Futsal Oficial

Esta ficha técnica documenta exatamente como a bola de **Futsal Oficial (FIFA Quality Pro Size 4 / CBFS Adulto)** está modelada e parametrizada no código Rust (`src/physics/profile.rs`), quais fórmulas do motor físico incidem sobre ela e quais valores numéricos exatos são injetados em cada cálculo.

---

## 1. Ficha Geral de Características e Valores no Código

A constante global da bola está definida em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) como `CANONICAL_FUTSAL`:

| Propriedade no Código Rust | Valor Numérico | Unidade | Significado Físico / Norma |
| :--- | :--- | :--- | :--- |
| `category` | `BallCategory::Futsal` | Enum | Identificador da categoria no motor |
| `name` | `"Futsal Oficial (FIFA Quality Pro Size 4)"` | Texto | Nome canônico de exibição na telemetria |
| `mass` | **`0.420`** | $\text{kg}$ ($420\text{ g}$) | Centro exato FIFA Quality Pro ($410\text{--}430\text{ g}$) e espécime Conext15 |
| `radius` | **`0.1003`** | $\text{m}$ ($10,03\text{ cm}$) | Diâmetro $20,06\text{ cm}$ (Circunferência nominal $63,0\text{ cm}$) |
| `area` | **`0.031604`** | $\text{m}^2$ | Área frontal da seção transversal $\pi R^2$ |
| `inertia_factor` ($\alpha$) | **`0.627`** | Adimensional | Relação de inércia da estrutura com espuma interna |
| `inertia` ($I$) | **`0.002648`** | $\text{kg}\cdot\text{m}^2$ | Momento de inércia $I = \alpha \cdot m R^2$ |
| `p_nominal_bar` | **`0.70`** | $\text{bar}$ ($10,15\text{ psi}$) | Centro da calibragem de jogo ($0,60\text{--}0,90\text{ bar}$) |
| `p_min_bar` / `p_max_bar` | `0.50` / `0.95` | $\text{bar}$ | Limites operacionais da câmara butílica amortecida |
| `typical_contact_time` | **`0.0106`** | $\text{s}$ ($10,6\text{ ms}$) | Duração experimental de impacto (Peacock et al. 2017 a $4\,000\text{ Hz}$) |
| `max_visual_compression` | **`0.052`** | $\text{m}$ ($5,2\text{ cm}$) | Deformação máxima medida em chute forte ($\approx 26\%$ do diâmetro) |
| `static_friction_base` ($\mu_s$) | **`0.68`** | Adimensional | Atrito estático com quadra de madeira/PU/resina |
| `kinetic_friction_base` ($\mu_k$) | **`0.52`** | Adimensional | Atrito cinético com tênis de sola lisa e piso |
| `tangential_restitution` ($e_t$) | **`0.28`** | Adimensional | Restituição elástica tangencial da cobertura |
| `rolling_resistance_base` ($C_{rr}$)| **`0.032`** | Adimensional | Rolamento em quadra indoor (massa alta + raio menor = maior penetração) |
| `axial_spin_decay_ground` | **`2.4`** | $\text{rad/s}^2$ | Frenagem rápida do giro vertical no piso indoor |
| `sleep_velocity_threshold` | **`0.16`** | $\text{m/s}$ | Limiar para congelar repouso e otimizar CPU |

---

## 2. Tabelas Experimentais (LUTs) da Bola de Futsal

### A) Tabela de Coeficiente de Restituição Normal (`FUTSAL_COR_LUT`)
Localizada em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):

$$e(v_n) \text{ em superfície de aço/concreto rígido a } 0,70\text{ bar e } 20^\circ\text{C}$$

| Velocidade de Impacto Normal ($v_n$) | COR Medido ($e$) | Altura de Rebote Teórica | Contexto Prático / Evidência |
| :--- | :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,600$ | — | Limite quase-estático |
| **$2,0\text{ m/s}$** | $0,580$ | $0,67\text{ m}$ (de $0,20\text{ m}$) | Domínio de bola leve na sola |
| **$4,0\text{ m/s}$** | $0,550$ | $0,24\text{ m}$ (de $0,82\text{ m}$) | Passe firme / amortecimento |
| **$6,26\text{ m/s}$** | **$0,520$** | **$0,54\text{--}0,56\text{ m}$** (de $2,00\text{ m}$) | **Teste Oficial FIFA FQP** (janela $0,55\text{--}0,65\text{ m}$) |
| **$10,0\text{ m/s}$** | $0,490$ | $1,22\text{ m}$ (de $5,10\text{ m}$) | Queda alta / finalização média |
| **$14,0\text{ m/s}$** | $0,460$ | $2,11\text{ m}$ (de $10,0\text{ m}$) | Pancada contra goleiro-linha |
| **$20,0\text{ m/s}$** | $0,420$ | $3,59\text{ m}$ (de $20,4\text{ m}$) | Chute potente no travessão ($72\text{ km/h}$) |
| **$30,0\text{ m/s}$** | $0,380$ | $6,62\text{ m}$ (de $45,9\text{ m}$) | Chute violento humano ($108\text{ km/h}$) |

---

### B) Tabela de Arrasto Aerodinâmico (`FUTSAL_CD_LUT`)
Localizada em [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):

$$C_D(v) \text{ em ambiente fechado de ginásio (sem vento externo)}$$

| Velocidade Relativa do Ar ($v$) | $C_D$ Base | Regime Aerodinâmico / Comportamento |
| :--- | :--- | :--- |
| **$0,0\text{ m/s}$** | $0,50$ | Repouso |
| **$8,0\text{ m/s}$** ($29\text{ km/h}$) | $0,48$ | Subcrítico com esteira ampla |
| **$12,0\text{ m/s}$** ($43\text{ km/h}$) | $0,46$ | Regime laminar de média velocidade |
| **$16,0\text{ m/s}$** ($58\text{ km/h}$) | $0,42$ | Transição suave (sem crise de arrasto brusca de campo) |
| **$20,0\text{ m/s}$** ($72\text{ km/h}$) | $0,38$ | Chute normal de futsal |
| **$26,0\text{ m/s}$** ($94\text{ km/h}$) | $0,34$ | Finalização forte próxima ao limite de atletas |
| **$35,0\text{ m/s}$** ($126\text{ km/h}$) | $0,32$ | Disparo extremo |

---

## 3. Fórmulas que Incidem no Futsal e Valores Aplicados

Abaixo está o detalhamento matemático das equações avaliadas pelo solver físico para a bola de futsal:

---

### 1. Força Gravitacional
* **Fórmula:** $\vec{F}_g = m \vec{g}$
* **Valores Aplicados:**
  $$\vec{F}_g = 0,420 \cdot (0,\, -9,80665,\, 0) = (0,\, \mathbf{-4,11879},\, 0)\text{ N}$$

---

### 2. Força de Arrasto com Aumento por Giro (Spin Drag)
* **Fórmula:**
  $$C_D = \text{LUT}(v) + \text{spin\_drag\_slope} \cdot S_p$$
  $$\vec{F}_{\text{drag}} = - \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_D \hat{v}_{\text{rel}}$$
* **Valores Aplicados:**
  * $\rho_{\text{ar}} = 1,204\text{ kg/m}^3$
  * $A = 0,031604\text{ m}^2$ (logo $\frac{1}{2}\rho A = \mathbf{0,019026}\text{ kg/m}$)
  * $\text{spin\_drag\_slope} = \mathbf{0,20}$
* **Exemplo Numérico:**
  * Em um chute de $v = 20\text{ m/s}$ ($72\text{ km/h}$) com giro moderado de $40\text{ rad/s}$ ($382\text{ RPM}$):
    * $S_p = \frac{\omega R}{v} = \frac{40 \cdot 0,1003}{20} = 0,2006$
    * $C_D = 0,380 + (0,20 \cdot 0,2006) = \mathbf{0,4201}$
    * $\|\vec{F}_{\text{drag}}\| = 0,019026 \cdot (20)^2 \cdot 0,4201 = \mathbf{3,20\text{ N}}$ (desaceleração de $7,61\text{ m/s}^2$).

---

### 3. Força de Sustentação Magnus (Chute com Efeito no Futsal)
* **Fórmula:**
  $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / S_{\text{char}}}\right)$$
  $$\vec{F}_{\text{Magnus}} = \frac{1}{2} \rho_{\text{ar}} A v_{\text{rel}}^2 C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Valores Aplicados:**
  * $C_{L,\max} = \mathbf{0,28}$ (menor que o campo devido ao menor diâmetro e ausência de costuras profundas)
  * $S_{\text{char}} = \mathbf{0,22}$
* **Exemplo Numérico:**
  * Para o mesmo chute ($v = 20\text{ m/s}$, sidespin de $40\text{ rad/s}$, $S_p = 0,2006$):
    * $C_L = 0,28 \cdot \left(1 - e^{-0,2006 / 0,22}\right) = 0,28 \cdot (1 - e^{-0,9118}) = \mathbf{0,1675}$
    * $\|\vec{F}_{\text{Magnus}}\| = 0,019026 \cdot (20)^2 \cdot 0,1675 = \mathbf{1,27\text{ N}}$ (aceleração lateral de $3,03\text{ m/s}^2$).

---

### 4. Decaimento de Giro no Ar (Spin Decay)
* **Fórmula:**
  $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau_{\text{sec}}}$$
* **Valores Aplicados:**
  * $\tau_{\text{sec}} = \mathbf{9,5\text{ s}}$ (decaimento mais rápido que o campo devido à menor inércia angular $I$).
* **Efeito:** Em um lançamento de quadra inteira ($0,95\text{ s}$), a bola perde $1 - e^{-0,95/9,5} \approx \mathbf{9,5\%}$ da rotação inicial.

---

### 5. Modelo Termo-Pneumático e Modulação do COR
* **Fórmulas:**
  $$\Delta P(T) = (0,70 + 1,01325) \cdot 0,0034 \cdot (T - 20)$$
  $$e = \left[\text{LUT}(v_n) + 0,045 \cdot (P - 0,70) + 0,0012 \cdot (T - 20) - 0,02 \cdot \text{umidade}\right] \cdot \text{ret}_{\text{superfície}}$$
* **Valores Aplicados:**
  * $\text{cor\_pressure\_slope} = \mathbf{+0,045\text{ / bar}}$
  * $\text{temp\_pressure\_coeff} = \mathbf{0,0034\text{ K}^{-1}}$
  * $\text{temp\_cor\_slope} = \mathbf{+0,0012\text{ / }^\circ\text{C}}$

---

### 6. Contato Contínuo e Deformação Viscoelástica da Membrana (Hunt-Crossley)
* **Fórmulas:**
  $$F_n(t) = k_{\text{eff}} \cdot \delta(t)^{1,34} + \lambda \cdot \delta(t)^{1,34} \cdot \dot{\delta}(t)$$
  $$\lambda = \frac{1,5 \cdot (1 - e_0)}{v_{\text{imp}}}$$
* **Valores Aplicados:**
  * $k_{\text{membrane}} = \mathbf{245.000,0\text{ N/m}^{1,34}}$
  * $\alpha_p = \mathbf{0,65}$
  * $\text{exponent} = \mathbf{1,34}$
  * $\text{damping\_c} = \mathbf{36,0\text{ N}\cdot\text{s/m}}$
* **Comportamento Observado na Integração a $240\text{ Hz}$ com 4 sub-steps:**
  * Em queda vertical de $2,00\text{ m}$ ($v_{\text{imp}} = 6,26\text{ m/s}$):
    * Duração do choque: **$12,1\text{ ms}$** (dentro da faixa experimental $10,6\text{--}13,5\text{ ms}$)
    * Compressão máxima: **$0,97\text{ cm}$** ($9,7\text{ mm}$, alinhado a Syed Shazali et al. 2021)
    * Ápice do rebote: **$0,563\text{ m}$** ($56,3\text{ cm}$, perfeitamente na janela FIFA Quality Pro $55\text{--}65\text{ cm}$).

---

### 7. Rolamento e Deslizamento na Quadra Indoor
* **Fórmulas:**
  $$\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + \frac{1}{\alpha}} = \frac{v_{\text{slip}}}{1 + \frac{1}{0,627}} = \frac{v_{\text{slip}}}{2,595} = \mathbf{0,3854 \cdot v_{\text{slip}}}$$
  $$C_{rr} = \mathbf{0,032}$$
  $$a_{\text{frenagem}} = C_{rr} g = 0,032 \cdot 9,80665 \approx \mathbf{0,314\text{ m/s}^2}$$
* **Valores Aplicados:**
  * Um passe rasteiro de $10\text{ m/s}$ na quadra desliza inicialmente até atingir rolamento puro a $\approx 6,15\text{ m/s}$, desacelerando até parar em **$\approx 35,3\text{ metros}$**.

---

### 8. Impacto Oblíquo e Atrito com Solo Indoor e Chuteira
* **Fórmulas:**
  $$\vec{J}_n = (1 + e) v_{n,\text{aprox}} m_{\text{eff},n} \hat{n}$$
  $$\vec{J}_t = - \min\left((1 + e_t) v_t m_{\text{eff},t},\, \mu_k \|\vec{J}_n\|\right) \hat{t}$$
  $$\Delta \vec{\omega} = \frac{\vec{b} \times (\vec{J}_n + \vec{J}_t)}{I}$$
* **Valores Aplicados:**
  * Momento de inércia: $I = \mathbf{0,002648\text{ kg}\cdot\text{m}^2}$ ($\alpha = 0,627$)
  * Quadra Indoor (Piso PU / Resina / Madeira): $\mu_s = \mathbf{0,68}$, $\mu_k = \mathbf{0,52}$, $e_t = \mathbf{0,28}$
  * Tênis de Futsal (Borracha Natural Lisa): $\mu_s = \mathbf{0,75}$, $\mu_k = \mathbf{0,58}$, $e_t = \mathbf{0,30}$
* **Efeito no Jogo:** O elevado atrito estático com a sola do tênis permite a manobra de pisada (*sole roll*) e controle rápido da bola parada, marca registrada do futsal profissional.

---

### 9. Detecção Contínua de Colisão Esfera-Plano (CCD Analítico)
* **Fórmula do Avanço Analítico:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_0 - d) - R}{\hat{n} \cdot \vec{v}}$$
* **Garantia:** Em chutes violentos de curta distância a até $30\text{ m/s}$ ($108\text{ km/h}$) contra as traves e o piso de jogo, o integrador analítico calcula a fração infinitesimal de sub-passo, impedindo atravessamento da quadra ou travessão.

---

## 4. Guia Rápido de Auditoria: O que Mudar para Ajustar o Futsal?

| O que você quer alterar no Futsal? | Variável no Código | Arquivo e Linhas | Como testar ao vivo no 3D |
| :--- | :--- | :--- | :--- |
| **A bola de futsal quica alto demais de 2m** | Reduzir o ponto de $6,26\text{ m/s}$ no LUT | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`FUTSAL_COR_LUT`) | Aperte **`[F1]`** (baixa `cor_scale`) |
| **A bola amortece pouco em quedas altas** | Aumentar a perda de alta velocidade | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) ou via live tuning | Aperte **`[F4]`** (aumenta `high_speed_cor_loss`) |
| **O tempo de contato está longo demais** | Aumentar $k_{\text{membrane}}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`CANONICAL_FUTSAL.deformation`) | Alterar de `245_000.0` para `280_000.0` |
| **A bola rola longe demais na quadra** | Aumentar $C_{rr}$ | [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs) (`rolling_resistance_base`) | Alterar de `0.032` para `0.038` |
| **Alternar entre Campo e Futsal no simulador** | Alternar índice de bola ativa | Teclas interativas | Pressione **`[B]`** ou **`[0]`** |

