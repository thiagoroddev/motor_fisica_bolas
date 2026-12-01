# Catálogo Geral de Fórmulas do Motor de Física (`BallPhysicsEngine`)

Este documento serve como mapa de auditoria e referência rápida do motor de física em Rust (`src/physics/`). Ele cataloga todas as equações matemáticas implementadas, seus nomes correspondentes no código-fonte, se a implementação foi **Completa** ou **Simplificada** (com justificativa técnica), e quais bolas utilizam cada fórmula.

---

## Índice

1. [Visão Geral da Arquitetura do Solver](#1-visão-geral-da-arquitetura-do-solver)
2. [Bloco I: Fórmulas Universais (Aplicadas a TODAS as 11 Bolas)](#2-bloco-i-fórmulas-universais-aplicadas-a-todas-as-11-bolas)
   - [U1. Integração Temporal e Cinemática (Euler Simplético)](#u1-integração-temporal-e-cinemática-euler-simplético)
   - [U2. Cinemática Rotacional via Quatérnions](#u2-cinemática-rotacional-via-quatérnions)
   - [U3. Força Gravitacional](#u3-força-gravitacional)
   - [U4. Velocidade Relativa ao Vento com Camada Limite](#u4-velocidade-relativa-ao-vento-com-camada-limite)
   - [U5. Número de Reynolds](#u5-número-de-reynolds)
   - [U6. Força de Arrasto Aerodinâmico Geral](#u6-força-de-arrasto-aerodinâmico-geral)
   - [U7. Força de Sustentação Magnus Geral (com Filtragem de Gyrospin)](#u7-força-de-sustentação-magnus-geral-com-filtragem-de-gyrospin)
   - [U8. CCD Analítico Esfera-Plano (Time of Impact)](#u8-ccd-analítico-esfera-plano-time-of-impact)
   - [U9. Impulso Normal de Impacto com Restituição (COR)](#u9-impulso-normal-de-impacto-com-restituição-cor)
   - [U10. Torque Normal Excêntrico por Braço de Alavanca](#u10-torque-normal-excêntrico-por-braço-de-alavanca)
   - [U11. Atrito Tangencial e Coulomb Limitado](#u11-atrito-tangencial-e-coulomb-limitado)
   - [U12. Sincronização de Escorregamento para Rolamento Puro (Slip-to-Roll)](#u12-sincronização-de-escorregamento-para-rolamento-puro-slip-to-roll)
   - [U13. Resistência ao Rolamento Contínua](#u13-resistência-ao-rolamento-contínua)
   - [U14. Decaimento de Giro Axial no Solo ("Pião")](#u14-decaimento-de-giro-axial-no-solo-pião)
   - [U15. Critério de Repouso Físico (Sleeping)](#u15-critério-de-repouso-físico-sleeping)
3. [Bloco II: Fórmulas Específicas / Condicionais (Variam por Categoria)](#3-bloco-ii-fórmulas-específicas--condicionais-variam-por-categoria)
   - [E1. Variação Termo-Pneumática da Pressão (Gay-Lussac)](#e1-variação-termo-pneumática-da-pressão-gay-lussac)
   - [E2. Modulação do COR por Pressão e Temperatura](#e2-modulação-do-cor-por-pressão-e-temperatura)
   - [E3. Modelos Estruturais de Deformação Normal (Pico de Força e Squash)](#e3-modelos-estruturais-de-deformação-normal-pico-de-força-e-squash)
   - [E4. Modelos de Arrasto (Velocidade vs. Reynolds Anisotrópico)](#e4-modelos-de-arrasto-velocidade-vs-reynolds-anisotrópico)
   - [E5. Modelos de Magnus (Saturação, Bilinear, Reverse Magnus)](#e5-modelos-de-magnus-saturação-bilinear-reverse-magnus)
   - [E6. Modelos de Instabilidade de Esteira (Knuckleball / Folha Seca)](#e6-modelos-de-instabilidade-de-esteira-knuckleball--folha-seca)
   - [E7. Modelos de Decaimento de Giro no Ar](#e7-modelos-de-decaimento-de-giro-no-ar)
   - [E8. Elasticidade Tangencial e Reversão de Giro (Grip/Overspin)](#e8-elasticidade-tangencial-e-reversão-de-giro-gripoverspin)
   - [Bloco III: Contato entre Bolas no Passo de Cena](#bloco-iii-contato-entre-bolas-no-passo-de-cena-task-rf-027-dir-adr-005-01) (C1 a C6)
   - [Bloco IV: Fronteiras Cinemáticas do Globo](#bloco-iv-fronteiras-cinemáticas-do-globo-task-rf-029-dir-adr-006-01) (K1 a K4)
4. [Matriz de Incidência de Fórmulas por Categoria de Bola](#4-matriz-de-incidência-de-fórmulas-por-categoria-de-bola)

---

## 1. Visão Geral da Arquitetura do Solver

O motor adota o padrão de sub-passos em **tempo fixo** (`FixedUpdate` a 240 Hz subdividido internamente em micro-passos de $\Delta t = 1\text{ ms}$). Toda a física roda em **dupla precisão** (`f64`), evitando acúmulo de erro numérico, enquanto o render na GPU usa precisão simples (`f32`) interpolada via `overstep_fraction()`.

* **Arquivo de dados/perfis:** [`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs)
* **Arquivo do solver e equações:** [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs)
* **Arquivo de interação/chute/lançamento:** [`src/physics/interactor.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/interactor.rs)
* **Arquivo da aplicação 3D / Bevy:** [`src/main.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/main.rs)

---

## 2. Bloco I: Fórmulas Universais (Aplicadas a TODAS as 11 Bolas)

As 15 formulações abaixo são executadas obrigatoriamente para qualquer esfera simulada pelo motor, garantindo coerência com as Leis de Newton e a conservação de energia/momento.

---

### U1. Integração Temporal e Cinemática (Euler Simplético)
* **Fórmula Matemática:**
  $$\vec{v}_{t+\Delta t} = \vec{v}_t + \frac{\sum \vec{F}_t}{m} \Delta t$$
  $$\vec{x}_{t+\Delta t} = \vec{x}_t + \vec{v}_{t+\Delta t} \Delta t$$
* **Nome no Código:** `step_single_ball` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1010-L1035))
* **Classificação:** **Completa** (Semi-Implícita / Symplectic Euler de 1ª ordem para sistemas conservativos/hamiltonianos).
* **Observação:** O uso de Euler semi-implícito com sub-passo de $\Delta t \le 1\text{ ms}$ preserva estabilidade orbital e energia melhor que Euler explícito padrão sem o custo computacional de Runge-Kutta 4.

---

### U2. Cinemática Rotacional via Quatérnions
* **Fórmula Matemática:**
  $$\vec{\omega}_{t+\Delta t} = \vec{\omega}_t + \frac{\sum \vec{\tau}_t}{I} \Delta t$$
  $$\Delta q = \left[ \frac{\vec{\omega}}{\|\vec{\omega}\|} \sin\left(\frac{\|\vec{\omega}\|\Delta t}{2}\right),\, \cos\left(\frac{\|\vec{\omega}\|\Delta t}{2}\right) \right], \quad q_{t+\Delta t} = \text{normalize}(\Delta q \otimes q_t)$$
* **Nome no Código:** `DQuat::integrate_angular_velocity` (em [`src/physics/math.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/math.rs#L182-L192))
* **Classificação:** **Completa** (Exata para quatérnions unitários, imune a *Gimbal Lock*).

---

### U3. Força Gravitacional
* **Fórmula Matemática:**
  $$\vec{F}_g = m \vec{g}, \quad \vec{g} = (0,\, -9.80665,\, 0)\text{ m/s}^2$$
* **Nome no Código:** `env.gravity * profile.mass` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1012))
* **Classificação:** **Completa**.

---

### U4. Velocidade Relativa ao Vento com Camada Limite
* **Fórmula Matemática:**
  $$\vec{v}_{\text{vento}}(y) = \vec{v}_{\text{topo}} \cdot \left[\min\left(1,\, \max\left(0.05,\, \frac{y}{h_{\text{ref}}}\right)\right)\right]^\alpha$$
  $$\vec{v}_{\text{rel}} = \vec{v}_{\text{bola}} - \vec{v}_{\text{vento}}(y)$$
* **Nome no Código:** `FluidEnvironment::wind_at_height` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L168-L177))
* **Classificação:** **Completa** (Perfil exponencial de Hellmann / Camada Limite Atmosférica da ABNT/WMO com $\alpha = 0,20$, $h_{\text{ref}} = 10\text{ m}$).

---

### U5. Número de Reynolds
* **Fórmula Matemática:**
  $$Re = \frac{\rho_{\text{ar}} \|\vec{v}_{\text{rel}}\| (2 R)}{\mu_{\text{ar}}}$$
* **Nome no Código:** Variável local `reynolds` em `evaluate_aerodynamics` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L529-L531))
* **Classificação:** **Completa** ($\rho_{\text{ar}} = 1,204\text{ kg/m}^3$, $\mu = 1,81 \times 10^{-5}\text{ Pa}\cdot\text{s}$).

---

### U6. Força de Arrasto Aerodinâmico Geral
* **Fórmula Matemática:**
  $$q_{\text{din}} = \frac{1}{2} \rho_{\text{ar}} \|\vec{v}_{\text{rel}}\|^2 A, \quad \vec{F}_{\text{drag}} = - q_{\text{din}} C_D \frac{\vec{v}_{\text{rel}}}{\|\vec{v}_{\text{rel}}\|}$$
* **Nome no Código:** `drag_force` em `evaluate_aerodynamics` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L554-L557))
* **Classificação:** **Completa** (a determinação de $C_D$ varia por bola conforme Bloco II).

---

### U7. Força de Sustentação Magnus Geral (com Filtragem de Gyrospin)
* **Fórmula Matemática:**
  $$\vec{\omega}_{\parallel} = (\vec{\omega} \cdot \hat{v}_{\text{rel}}) \hat{v}_{\text{rel}}, \quad \vec{\omega}_{\perp} = \vec{\omega} - \vec{\omega}_{\parallel}$$
  $$S_{p,\perp} = \frac{\|\vec{\omega}_{\perp}\| R}{\|\vec{v}_{\text{rel}}\|}, \quad \vec{F}_{\text{Magnus}} = q_{\text{din}} C_L \frac{\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}}{\|\vec{\omega}_{\perp} \times \vec{v}_{\text{rel}}\|}$$
* **Nome no Código:** `magnus_force` em `evaluate_aerodynamics` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L535-L562))
* **Classificação:** **Completa**.
* **Observação:** Isola a rotação axial de rifle/giroscópio ($\vec{\omega}_{\parallel}$), que não desvia a trajetória, garantindo que apenas a rotação perpendicular ($\vec{\omega}_{\perp}$) gere força lateral.

---

### U8. CCD Analítico Esfera-Plano (Time of Impact)
* **Fórmula Matemática:**
  $$t^* = - \frac{(\hat{n} \cdot \vec{x}_t - d) - R}{\hat{n} \cdot \vec{v}_{\text{pred}}}, \quad \text{se } \hat{n} \cdot \vec{v}_{\text{pred}} < 0 \text{ e } t^* \in [0, \Delta t]$$
* **Nome no Código:** `analytical_toi_sphere_plane` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L845-L870))
* **Classificação:** **Completa** (Solução analítica contínua exata para planos fixos, eliminando 100% de *tunneling* mesmo a $100\text{ m/s}$).

---

### U9. Impulso Normal de Impacto com Restituição (COR)
* **Fórmula Matemática:**
  $$v_{n,\text{aprox}} = -(\vec{v}_{\text{contato}} - \vec{v}_{\text{obstaculo}}) \cdot \hat{n}$$
  $$m_{\text{eff},n} = \left( \frac{1}{m_{\text{bola}}} + \frac{1}{M_{\text{outro}}} + \frac{\|\vec{b} \times \hat{n}\|^2}{I} \right)^{-1}$$
  $$J_n = (1 + e_{\text{efetivo}}) v_{n,\text{aprox}} m_{\text{eff},n}, \quad \vec{J}_n = J_n \hat{n}$$
* **Nome no Código:** Variáveis `j_n_mag`, `j_n_vec` em `resolve_oblique_impact` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L734-L751))
* **Classificação:** **Completa** (Mecânica clássica de contato com acoplamento inercial generalizado de Whittaker/Kane).

---

### U10. Torque Normal Excêntrico por Braço de Alavanca
* **Fórmula Matemática:**
  $$\vec{b} = \vec{p}_{\text{contato}} - \vec{c}_{\text{bola}}$$
  $$\Delta \vec{\omega}_{\text{normal}} = \frac{\vec{b} \times \vec{J}_n}{I}$$
* **Nome no Código:** `angular_impulse = lever_arm_b.cross(total_impulse)` em `resolve_oblique_impact` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L787-L789))
* **Classificação:** **Completa**.
* **Observação:** Em chutes/batidas fora de centro (ex: trivela), o ponto de impacto $\vec{p}$ gera um braço $\vec{b}$ que não é colinear com $\hat{n}$, produzindo torque normal elevadíssimo mesmo com atrito zero.

---

### U11. Atrito Tangencial e Coulomb Limitado
* **Fórmula Matemática:**
  $$\vec{v}_{\text{rel},t} = \vec{v}_{\text{rel}} - (\vec{v}_{\text{rel}} \cdot \hat{n}) \hat{n}, \quad \hat{t} = \frac{\vec{v}_{\text{rel},t}}{\|\vec{v}_{\text{rel},t}\|}$$
  $$m_{\text{eff},t} = \left( \frac{1}{m_{\text{bola}}} + \frac{1}{M_{\text{outro}}} + \frac{\|\vec{b} \times \hat{t}\|^2}{I} \right)^{-1}$$
  $$J_{t,\text{stick}} = (1 + e_t) \|\vec{v}_{\text{rel},t}\| m_{\text{eff},t}, \quad J_{t,\text{max}} = \mu_s J_n$$
  $$\vec{J}_t = - \min\left(J_{t,\text{stick}},\, \max(\mu_k J_n,\, J_{t,\text{stick}})\right) \hat{t}$$
* **Nome no Código:** Variáveis `j_t_vec` em `resolve_oblique_impact` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L759-L783))
* **Classificação:** **Simplificada / Híbrida Analítica**.
* **Como foi simplificada:** Em vez de integrar a equação diferencial contínua de Coulomb em micro-subpassos infinitesimais com transição de fase stick-slip durante os $8\text{ ms}$ de contato (o que exigiria passo de $10\text{ ns}$ e alto custo de CPU), o motor usa o modelo integral de Maw/Brach: calcula o impulso limite de Coulomb sobre o passo e aplica restituição elástica tangencial $e_t$ para determinar se houve reversão ou escorregamento puro.

---

### U12. Sincronização de Escorregamento para Rolamento Puro (Slip-to-Roll)
* **Fórmula Matemática:**
  $$\vec{v}_{\text{slip}} = \vec{v}_t + \vec{\omega} \times (-R \hat{n})$$
  $$\Delta v_{\text{transição}} = \frac{\vec{v}_{\text{slip}}}{1 + \frac{1}{\alpha}}, \quad \text{onde } \alpha = \frac{I}{m R^2}$$
  $$\vec{v}_{\text{novo}} = \vec{v} - \Delta v_{\text{transição}}, \quad \vec{\omega}_{\text{roll}} = \frac{\hat{n} \times \vec{v}_{\text{novo}}}{R}$$
* **Nome no Código:** Bloco 1 de `step_ground_rolling_and_sleep` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L983-L1017))
* **Classificação:** **Completa** (Dedução analítica exata da integral do atrito cinético constante: $\Delta v = \frac{\alpha}{1+\alpha} v_{\text{slip}}$).

---

### U13. Resistência ao Rolamento Contínua
* **Fórmula Matemática:**
  $$F_{rr} = C_{rr,\text{base}} \cdot \text{mult}_{\text{superfície}} \cdot \text{mult}_{\text{pressão}} \cdot (m g_n)$$
  $$a_{\text{decel}} = \frac{F_{rr}}{m} + \frac{\frac{1}{2}\rho v^2 A C_{D,\text{solo}}}{m}, \quad v_{t+\Delta t} = \max(0,\, v_t - a_{\text{decel}}\Delta t)$$
* **Nome no Código:** Bloco 2 de `step_ground_rolling_and_sleep` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1019-L1042))
* **Classificação:** **Simplificada**.
* **Como foi simplificada:** A deformação viscoelástica contínua da carcaça rolando sobre a grama/piso é modelada pelo coeficiente macroscópico de resistência ao rolamento $C_{rr}$ acoplado à pressão interna da câmara e ao arrasto aerodinâmico residual, em vez de elementos finitos (FEM) da carcaça contra o solo.

---

### U14. Decaimento de Giro Axial no Solo ("Pião")
* **Fórmula Matemática:**
  $$\omega_n = \vec{\omega} \cdot \hat{n}, \quad \frac{d\omega_n}{dt} = - \text{sign}(\omega_n) \cdot (\lambda_{\text{axial}} \mu_k)$$
* **Nome no Código:** Bloco 3 de `step_ground_rolling_and_sleep` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1044-L1054))
* **Classificação:** **Simplificada** (Taxa constante de torque de torção pivotante por unidade de atrito, suficiente para parar o giro vertical).

---

### U15. Critério de Repouso Físico (Sleeping)
* **Fórmula Matemática:**
  $$\text{Dormir se: } \|\vec{v}\|^2 < 0.04 v_{\text{threshold}}^2 \quad \text{e} \quad (\|\vec{\omega}\| R)^2 < 0.04 v_{\text{threshold}}^2$$
* **Nome no Código:** Bloco 5 de `step_ground_rolling_and_sleep` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1060-L1068))
* **Classificação:** **Completa** (Evita jitter numérico infinito no repouso).

---

## 3. Bloco II: Fórmulas Específicas / Condicionais (Variam por Categoria)

As formulações abaixo só são avaliadas quando a bola possui o componente ou subtipo correspondente ativado em seu perfil.

---

### E1. Variação Termo-Pneumática da Pressão (Gay-Lussac)
* **Fórmula Matemática:**
  $$P_{\text{abs}}(T) = (P_{\text{nom}} + P_{\text{atm}}) \cdot \left[1 + \beta_{\text{temp}} (T - 20^\circ\text{C})\right], \quad P_{\text{gauge}} = P_{\text{abs}} - P_{\text{atm}}$$
* **Nome no Código:** `BallCondition::set_temperature` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L96-L109))
* **Classificação:** **Completa** (Lei dos Gases Ideais a volume aproximadamente constante, $\beta \approx 1/293\text{ K}^{-1} = 0,0034$).
* **Quem usa:** **Futebol, Futsal, Basquete, Vôlei Indoor, Vôlei de Praia, Tênis de Campo**.
* **Quem NÃO usa:** Golfe, Beisebol, Softbol, Superball, Ping-Pong (`PneumaticModel::NonPressurized`).

---

### E2. Modulação do COR por Pressão e Temperatura
* **Fórmula Matemática:**
  $$e_{\text{bola}} = e_{\text{LUT}}(v_n) + \left(\frac{\partial e}{\partial P}\right) (P - P_{\text{nom}}) + \left(\frac{\partial e}{\partial T}\right) (T - 20^\circ\text{C}) - 0.03 \cdot \text{umidade}$$
  $$e_{\text{efetivo}} = \text{clamp}(e_{\text{bola}} \cdot \text{ret}_{\text{superfície}},\, 0.05,\, 0.96)$$
* **Nome no Código:** `compute_effective_cor` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L685-L712))
* **Classificação:** **Completa** (Expansão linear de Taylor calibrada contra dados experimentais da FIFA e ITF).
* **Quem usa:** Bolas com `PneumaticModel::Pressurized`.

---

### E3. Modelos Estruturais de Deformação Normal (Pico de Força e Squash)
Calcula a penetração máxima $\delta_{\max}$ e força de pico $F_{\text{pico}}$ para alimentar o shader de deformação visual nos vértices (`BallGpuDeformation`).

* **Modelos Implementados:**
  1. **Membrana Pneumática (`PneumaticMembrane`):**
     $$F = k_{\text{eff}} \delta^n, \quad \delta = \left[\frac{(n+1) E_{\text{cin}}}{k_{\text{eff}}}\right]^{\frac{1}{n+1}}$$
     *Usado por:* Futebol, Futsal, Basquete, Vôlei.
  2. **Núcleo Viscoelástico Sólido Hertziano (`SolidViscoelasticCore`):**
     $$F = k_{\text{Hertz}} \delta^{1.5}$$
     *Usado por:* Golfe, Beisebol, Softbol.
  3. **Flambagem de Casca Fina (`ThinShellBuckling`):**
     $$F = k_1 \delta + k_3 \delta^3 \quad (\text{se } \delta > \delta_{\text{buckling}} \implies \text{is\_dented} = \text{true})$$
     *Usado por:* Ping-Pong (Tênis de Mesa).
  4. **Elastômero Não-Linear (`ElastomerPowerLaw`):**
     $$F = k_{\text{ref}} \left(\frac{\delta}{\delta_{\text{ref}}}\right)^n$$
     *Usado por:* Superball.
* **Nome no Código:** `evaluate_structural_deformation` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L622-L683))
* **Classificação:** **Simplificada Quase-Estática**.
* **Como foi simplificada:** Avalia a energia cinética normal $E_{\text{cin}} = \frac{1}{2} m_{\text{eff}} v_n^2$ e resolve a integral de deformação elasticamente de forma fechada em vez de integrar equação diferencial estocástica de contato dinâmico (Hunt-Crossley) em micro-passos de nanossegundos.

---

### E4. Modelos de Arrasto (Velocidade vs. Reynolds Anisotrópico)
* **Modelos Implementados:**
  1. **Tabela de Velocidade com Arrasto Induzido por Spin (`SpeedLUT`):**
     $$C_D = \text{sample\_lut}(v_{\text{rel}}) + \left(\frac{\partial C_D}{\partial S_p}\right) S_p$$
     *Usado por:* Futebol, Futsal, Basquete, Vôlei, Tênis, Ping-Pong, Superball.
  2. **Tabela de Reynolds com Anisotropia de Costura (`ReynoldsLUT`):**
     $$C_D = \text{sample\_lut}(Re) + \left(\frac{\partial C_D}{\partial S_p}\right) S_p + \Delta C_{D,\text{costura}} \left(0.5 - \cos^2\theta_{\text{costura}}\right)$$
     *Usado por:* Beisebol (2-seam vs 4-seam), Softbol, Golfe.
* **Nome no Código:** `compute_drag_coefficient` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L358-L382))
* **Classificação:** **Completa** (Interpolação linear de pontos experimentais de túnel de vento com modulação angular).

---

### E5. Modelos de Magnus (Saturação, Bilinear, Reverse Magnus)
Determina o coeficiente de sustentação $C_L$ em função do *spin ratio* perpendicular $S_{p,\perp} = \frac{\|\vec{\omega}_{\perp}\| R}{v}$:

1. **Saturação Exponencial (`ExponentialSaturation`):**
   $$C_L = C_{L,\max} \left(1 - e^{-S_{p,\perp} / S_{\text{char}}}\right)$$
   *Usado por:* Futebol, Vôlei, Tênis.
2. **Linear com Teto (`LinearClamped`):**
   $$C_L = \min(k \cdot S_{p,\perp},\, C_{L,\max})$$
   *Usado por:* Basquete, Superball.
3. **Lei de Potência (`PowerLaw`):**
   $$C_L = \min(k \cdot S_{p,\perp}^\gamma,\, C_{L,\max})$$
   *Usado por:* Beisebol, Softbol.
4. **Saturação Racional (`RationalSaturation`):**
   $$C_L = \frac{a S_{p,\perp}}{1 + b S_{p,\perp}}$$
   *Usado por:* Futsal.
5. **Bilinear (`BiLinear`):**
   Ramo de alta inclinação para giros baixos e inclinação atenuada para giros altos.
   *Usado por:* Tênis com feltro felpudo.
6. **Reverse Magnus (`ReverseAndMain`):**
   $$C_L = C_{L,\text{rev}} \sin\left(\pi \frac{S_{p,\perp}}{S_{\text{rev}}}\right) \quad (\text{se } Re \in [Re_{\min}, Re_{\max}] \text{ e } S_p < S_{\text{rev}})$$
   *Usado por:* Golfe, Ping-Pong (em alta velocidade com baixo giro, onde o lado a favor do fluxo transiciona para turbulento antes).
* **Nome no Código:** `compute_magnus_coefficient` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L384-L440))
* **Classificação:** **Completa**.

---

### E6. Modelos de Instabilidade de Esteira (Knuckleball / Folha Seca)
Força lateral caótica gerada pelo desprendimento de vórtices assimétricos quando a bola viaja rápido com **quase nenhum giro**.

1. **Janela Passa-Banda (`BandpassCoefficient`):**
   $$C_f = C_{f,\max} \left[1 - \left(\frac{v - v_{\text{mid}}}{v_{\text{half}}}\right)^2\right] \left[1 - \left(\frac{S_p}{S_{\text{cutoff}}}\right)^2\right]$$
   Acoplado ao processo estocástico Ornstein-Uhlenbeck na frequência de Strouhal $f = \frac{St \cdot v}{2R}$.
   *Usado por:* Futebol (Falta estilo Cristiano Ronaldo).
2. **Processo Estocástico com Força RMS (`OrnsteinUhlenbeckForceRMS`):**
   $$F_{\text{wake}} = F_{\text{RMS}} \cdot \eta(t) \cdot \left[1 - \left(\frac{\|\vec{\omega}\|}{\omega_{\text{cutoff}}}\right)^2\right]$$
   *Usado por:* Vôlei Indoor (Saque Flutuante).
3. **Gaussiano em Reynolds (`GaussianReynoldsFloat`):**
   *Usado por:* Vôlei de Praia.
4. **Esteira Determinística de Costura (`DeterministicSeamWake`):**
   *Usado por:* Beisebol / Knuckleball clássico.
5. **Nenhum (`None`):**
   *Usado por:* Golfe, Ping-Pong, Superball, Basquete.
* **Nome no Código:** `compute_low_spin_wake_force` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L442-L500))
* **Classificação:** **Simplificada / Estocástica**.
* **Como foi simplificada:** Em vez de resolver as equações Navier-Stokes via CFD (impossível em 240 Hz em tempo real), simula a força transversal resultante via processo estocástico de Ornstein-Uhlenbeck sintonizado na frequência de vórtices de Strouhal ($St \approx 0,20$).

---

### E7. Modelos de Decaimento de Giro no Ar
Determina a taxa $\frac{d\vec{\omega}}{dt}$ pelo atrito viscoso do ar contra a capa da bola.

1. **Constante de Tempo Exponencial (`ExponentialTimeConstant`):**
   $$\frac{d\vec{\omega}}{dt} = - \frac{\vec{\omega}}{\tau}$$
   *Usado por:* Futebol ($\tau = 12,5\text{ s}$), Futsal, Basquete, Superball.
2. **Arrasto Quadrático (`QuadraticDrag`):**
   $$\frac{d\vec{\omega}}{dt} = - c_\omega \|\vec{\omega}\| \vec{\omega}$$
   *Usado por:* Ping-Pong, Golfe.
3. **Acoplado à Velocidade (`VelocityCoupled`):**
   $$\frac{d\vec{\omega}}{dt} = - \left(\frac{c_{\text{spin}} \rho A R^2}{I}\right) \|\vec{v}_{\text{rel}}\| \vec{\omega}$$
   *Usado por:* Tênis de Campo (o feltro dissipa giro proporcionalmente à velocidade de voo).
4. **Linear + Quadrático (`LinearPlusQuadratic`):**
   *Usado por:* Beisebol, Softbol.
* **Nome no Código:** `compute_air_spin_decay_rate` (em [`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L502-L525))
* **Classificação:** **Completa**.

---

### E8. Elasticidade Tangencial e Reversão de Giro (Grip/Overspin)
* **Fórmula Matemática:**
  $$J_{t,\text{stick}} = (1 + e_t) \|\vec{v}_{\text{rel},t}\| m_{\text{eff},t}$$
  Quando $J_{t,\text{stick}} \le \mu_s J_n$, o contato entra no regime elástico de **Aderência (Grip)**, invertendo o sentido do spin no quique se $e_t > 0$.
* **Nome no Código:** `tangential_restitution` em `BallProfile` e `resolve_oblique_impact`.
* **Classificação:** **Completa**.
* **Valores Típicos:**
  * **Superball:** $e_t = 0,60$ (reversão violenta de giro / ziguezague no piso).
  * **Basquete / Tênis:** $e_t = 0,40\text{--}0,45$ (alto bite/agarre).
  * **Futebol:** $e_t = 0,35$.
  * **Futsal:** $e_t = 0,25$.
  * **Ping-Pong:** $e_t = 0,15$ (desliza quase sem elasticidade na mesa).

---

## Bloco III: Contato entre Bolas no Passo de Cena (TASK-RF-027, DIR-ADR-005-01)

Valem para qualquer par de bolas da cena (`src/physics/scene.rs` e `src/physics/ball_contact.rs`). A bola isolada não passa por elas: segue o `step_single_ball`, bit a bit igual ao de antes. Fundamento na Pesquisa 12 (`docs/Pesquisas/pesquisas-estruturadas/pesquisa-fisica-geral/Pesquisa 12. Contato entre bolas/`).

### C1. Ilhas de contato e micro-passos da cena
* **Regra:** o par $(i, j)$ entra na ilha quando está em contato ou quando a folga cabe no subpasso:
  $$d_{ij} - R_i - R_j < (v_i + v_j)\,\Delta t + g\,\Delta t^2 + 1\text{ mm}$$
  A velocidade de alcance de cada bola sobe até a maior da ilha, e a busca se repete (até 4 passadas). A ilha roda em micro-passos de $\Delta t / \lceil \Delta t / 20\,\mu s \rceil$ (8 a 64), como o contato com planos.
* **Integração:** Velocity-Verlet na posição e na velocidade; no giro, o torque da força do par entra em duas metades:
  $$\vec\omega \mathrel{+}= \frac{\vec\tau_0 + \vec\tau_1}{2I}\Delta t$$
  Assim, o momento angular orbital mais o de giro se conserva até a terceira ordem do micro-passo.
* **Nome no Código:** `BallScene::formar_ilhas`, `BallScene::integrar_ilha`.
* **Classificação:** **Completa** para até 100 bolas (fase larga de todos os pares).

### C2. Força normal do par (Hertz composto, duas fases)
* **Fórmula Matemática:** cada bola tem a lei calibrada contra plano rígido, $F = k_i\,\delta^{n_i}(1 + 1{,}6s + 4{,}5s^2)$. A flexibilidade de cada uma é $c_i = R_i^{\,n_i-1}/k_i$ (para $n = 1{,}5$, $c_i = 3/(4E^*_i)$), e o par vale:
  $$K = \frac{R^{*\,(n-1)}}{c_1 + c_2},\quad R^* = \frac{R_1R_2}{R_1+R_2},\quad n = \frac{n_1+n_2}{2}$$
  $$\delta_i = \delta\,\frac{c_i}{c_1+c_2},\qquad s = \frac{c_1\,\delta_1/R_1 + c_2\,\delta_2/R_2}{c_1+c_2}$$
  $$F_n = \begin{cases} K\delta^n(1+1{,}6s+4{,}5s^2) & \text{aproximando} \\ e^2\,K\delta^n(1+1{,}6s+4{,}5s^2) & \text{separando}\end{cases}$$
  Duas bolas iguais dão $K = k/2^n$; com $n = 1{,}5$ é exatamente Hertz com $E^*_{par} = E^*/2$ e $R^* = R/2$.
* **Nome no Código:** `PairSpring`, `pair_forces_first_half`, `pair_force_second_half`.
* **Classificação:** **Completa** para $n = 1{,}5$ (Hertz); para os outros expoentes a média de $n$ é aproximação declarada.

### C3. Restituição do par
* **Fórmula Matemática:** cada bola devolve a fração $e_i^2$ da energia que guardou, e a energia se divide como a deformação:
  $$e^2 = \frac{c_1 e_1^2 + c_2 e_2^2}{c_1 + c_2}$$
  com $e_i$ = `return_restitution` (o COR efetivo da bola na velocidade de entrada, mais o ganho por amassamento da parte $\delta_i/R_i$), superfície neutra.
* **Classificação:** **Completa** para perfis iguais; **hipótese** para perfis diferentes (Pesquisa 12, G5), a calibrar na F5.

### C4. Atrito tangencial com histórico (Mindlin linearizado, Coulomb)
* **Fórmula Matemática:** mola incremental por par, girada para o plano tangente atual:
  $$\vec F_{el} \leftarrow \vec F_{el} - k_t\,\vec v_t\,\Delta t_\mu,\qquad k_t = \tfrac{2}{3}\max_{\text{contato}}\frac{dF_n}{d\delta}$$
  $$\vec F_t = \vec F_{el} - 2\zeta\sqrt{m_t k_t}\,\vec v_t,\qquad \|\vec F_t\| \le \mu F_n,\quad \mu = \tfrac{\mu_1+\mu_2}{2}$$
  Com $\zeta = 0{,}5$ e $k_t \le m_t(0{,}3/\Delta t_\mu)^2$ (estabilidade). A rigidez acompanha o pico do contato e não desce na descarga: a mola não cria energia e não perde força com a vibração mínima da pilha em repouso.
* **Nos planos, dentro da ilha:** a mesma mola, com $k_n$ tirado da carga normal inteira (suporte incluído): $\delta_{eq} = (F_n/k)^{1/n}$, $k_n = nF_n/\delta_{eq}$. A bola sozinha mantém o atrito por velocidade de U11.
* **Nome no Código:** `tangential_spring_force`, `plane_scene_friction`.
* **Classificação:** **Completa** (Cundall–Strack/Mindlin com a rigidez do pico).

### C5. Freio de rolamento e de pivô
* **Fórmula Matemática:** sobre o giro relativo $\vec\omega_{rel}$, decomposto em rolamento (no plano tangente) e pivô (na normal):
  $$\tau_{rol} = c_{rr}F_nR^*,\qquad \tau_{piv} = \tfrac{3\pi}{16}\mu F_n a,\quad a = \sqrt{R^*\delta}$$
  Cada parcela é limitada a $I_{ef}\|\vec\omega\|/\Delta t_\mu$, para nunca inverter o giro. É um binário puro (igual e oposto nas duas bolas).
* **Nome no Código:** `rolling_and_pivot_torque`.
* **Classificação:** **Completa** (tipo A de Ai et al. 2011).

### C6. Repouso por grupo
* **Regra:** a ilha em que toda bola fica abaixo de 0,01 m/s (linear e de giro na superfície) por 0,5 s dorme inteira, com velocidade zerada; acorda quando outra bola chega ao alcance ou é mexida de fora (`BallScene::wake`).
* **Nome no Código:** `BallScene::atualizar_repouso`.
* **Classificação:** **Completa**.

---

## Bloco IV: Fronteiras Cinemáticas do Globo (TASK-RF-029, DIR-ADR-006-01)

Paredes e peças com movimento prescrito no passo de cena (`src/physics/kinematic.rs`), montadas para o globo da Stresa em `src/physics/globe.rs`, a partir de `assets/sorteio/globo_stresa.json`.

### K1. Casca esférica vista por dentro
* **Fórmula Matemática:** com $\vec d = \vec x - \vec c$:
  $$\delta = \|\vec d\| + r - R,\qquad \hat n = -\frac{\vec d}{\|\vec d\|},\qquad \vec p = \vec c + R\,\frac{\vec d}{\|\vec d\|}$$
  A zona atrás da emenda ($(\vec p - \vec c)\cdot\hat e < z_{emenda}$) gira:
  $$\vec v_{sup} = \omega_{calota}\,\hat e \times (\vec p - \vec c)$$
  O resto é fixo. A janela da frente é um plano fixo.
* **Nome no Código:** `CascaEsferica::toque`, `JanelaPlana::toque`.
* **Classificação:** **Completa** (forma analítica, sem frestas).

### K2. Rotor 3D com formas de caixa arredondada
* **Fórmula Matemática:** a pose dentro do subpasso é função do tempo, $q(\tau) = q(\hat e,\ \theta_0 + \omega\tau)$. O toque é o da caixa arredondada no referencial do rotor (`rounded_box_hit`), levado ao mundo por $q(\tau)$, com:
  $$\vec v_{sup} = \omega\,\hat e \times (\vec p - \vec o)$$
  Cápsula = caixa com dois semieixos zerados (hastes, cubo e eixo); placa = caixa com espessura zerada (pás).
* **Nome no Código:** `Rotor::toque`, `rounded_box_hit`.
* **Classificação:** **Completa**. As pás curvas viram placas planas (aproximação declarada).

### K3. Contato bola–fronteira
* **Fórmula Matemática:** a mesma mola de duas fases e o mesmo suporte do contato com plano (E3, C4), com a velocidade relativa à superfície:
  $$v_n = (\vec v - \vec v_{sup})\cdot\hat n,\qquad \vec v_t = \big(\vec v + \vec\omega\times(-r\hat n) - \vec v_{sup}\big)_{\perp}$$
  O freio de rolamento usa o giro relativo $\vec\omega - \vec\omega_{sup}$. A fronteira não recebe reação.
* **Nome no Código:** `fronteira_primeira_metade`, `fronteira_segunda_metade` (em `scene.rs`).
* **Classificação:** **Completa**. O teste da queda de 2 m reproduz o rebote do passo de uma bola: 1,2733 m contra 1,2732 m.

### K4. Micro-passo pelo tempo de contato
* **Regra:** na ilha, o micro-passo é o menor tempo de contato típico dos perfis dividido por 50:
  $$n_{sub} = \left\lceil \frac{\Delta t \cdot 50}{t_{contato}} \right\rceil \in [8, 64]$$
  Para a bola de sorteio, num subpasso de 1/960 s, isso dá 15 micro-passos de ~70 µs. Substitui os ~20 µs fixos (contrato do épico desde o Portão 1 da F6a).
* **Nome no Código:** `BallScene::integrar_ilha` (`micro_passos_por_contato`).
* **Classificação:** **Completa**.

### V.3 · Efeito Orbital Giroscópico de Routh em Tubos Estreitos e Contato Conformal Côncavo
* **Motivo da Mudança (Diagnóstico Real):** Nos 10 tubos verticais de carga ($R_{\text{tubo}} = 28{,}5\text{ mm}$, bola de $r = 25\text{ mm}$, folga radial de apenas $3{,}5\text{ mm}$), um leve impulso lateral inicial ($\sim 0{,}25\text{ m/s}$) acoplava a esfera no **aprisionamento orbital giroscópico de Routh**: a força centrífuga contra a parede interna atingia $\sim 1{,}8\,g$, que combinada com atrito elevado ($\mu = 0{,}90$) e resistência ao rolamento calibrada para piso plano ($0{,}003$) sustentava uma órbita helicoidal descendente lentíssima (até $1{,}58\text{ s}$ para cair $0{,}36\text{ m}$). Em paralelo, nos tubos laterais inclinados em relação à calota, o teste radial de abertura em `Tambor::toque_parede` podia reativar contato na borda antes de a bola terminar de sair do cilindro.
* **Equação / Modelo Adotado:** Em contato esfera–cilindro côncavo conformal, o raio efetivo de curvatura é ampliado:
  $$R_{\text{eff}} = \frac{R_{\text{tubo}} \cdot r}{R_{\text{tubo}} - r} \approx 8{,}1\,r$$
  Aplicou-se exclusivamente aos 10 tubos de carga o material conformal côncavo (`rolling_resistance_mult = 12.0`, acrílico polido $\mu_s = 0{,}45$, $\mu_k = 0{,}35$), dissipando rapidamente o modo orbital sem alterar câmara, pás, catraca ou rampas, somado ao silenciamento cilíndrico vertical `(d.x - f.x, d.z - f.z) < f.raio` em `Tambor::toque_parede`.
* **Nome no Código:** `Tambor::toque_parede` (`src/physics/kinematic.rs`), `GlobeConfig::fronteiras` (`src/physics/globe.rs`) e teste multi-semente `sorteio_bolas_caem_dos_tubos_sem_se_debater` (10/10 sementes esvaziam em `0,33–0,53 s`).
* **Classificação:** **Completa**.

### V.4 · Coerência Polar 3D entre Fronteira Analítica e Malha Visual (Hastes, Pedestal e Pás)
* **Motivo da Mudança (Diagnóstico Real):** Um desvio angular de apenas $5{,}72^\circ$ ($24{,}5\text{ mm}$ na ponta, quase $1$ raio de bola) entre o colisor analítico da haste/pedestal (em $0{,}00^\circ$) e a malha visual real (`th-2.8.1`, base em $-1{,}49^\circ$ e ponta em $+5{,}72^\circ$) fazia bolas apoiadas no colisor invisível serem visualmente atravessadas pela haste metálica e entrarem em repouso aparentemente "flutuando" abaixo da pá.
* **Modelo Adotado:** Parametrização polar 3D explícita (`base_angulo_graus`, `ponta_angulo_graus`, `angulo_inicio_graus`, `pedestal_angulo_graus`) em `HastesConfig` e `AsaConfig`, alinhando haste, pedestal, placa e abas diretamente à malha exportada, com verificação por sobreposição Raio-X 3D.
* **Nome no Código:** `GlobeConfig::fronteiras`, `globo_geometria_bate_com_o_json` e `sorteio_bolas_nao_atravessam_haste_alinhada_do_agitador` (`src/physics/globe.rs`).
* **Classificação:** **Completa**.

### V.5 · Transições de Rotação por Curva `smoothstep` e Otimização Exata de Pilha Densa
* **Motivo da Mudança (Diagnóstico Real):**
  1. **Trancos mecânicos:** rampas lineares de RPM geravam descontinuidade na aceleração angular nas transições entre mistura ($57\text{ rpm}$), captura lenta ($6{,}75\text{ rpm}$) e parada.
  2. **Espiral da morte em pilha densa:** na fase lenta com $66\text{–}83$ pares simultâneos em contato, o passo físico chegava a $3{,}88\text{ ms}$ (pico $5{,}34\text{ ms} > 4{,}17\text{ ms}$ do alvo de $240\text{ Hz}$), acumulando $6\text{–}10$ passos fixos por frame e derrubando o FPS para $25{,}7\text{ FPS}$ (benchmark em `0,708 > 0,50`).
  3. **Bola presa no sono por peça translacional:** ao habilitar repouso em `Finishing` com rotores parados, a 6ª bola apoiada contra `ROTOR_PINO` dormiu e não acordou quando o pino recuou em `Y`, porque peças translacionais sem giro angular têm `velocidade_maxima() == 0`.
* **Soluções Exatas Adotadas (zero aproximação da física, determinismo bit-a-bit preservado):**
  * **Curva S (`smoothstep`):** $S(x) = 3x^2 - 2x^3$ com $S'(0) = S'(1) = 0$ em `Globe::comandar`.
  * **Aceleração exata do solver (`scene.rs`, `kinematic.rs`, `ball_contact.rs`, `solver.rs`):** `ZONA_CALHA` isolando as 15 formas da calha/zigue-zague das bolas da câmara; pré-cálculo das esferas envolventes dos rotores (1×/subpasso) e rotações dos 6 rotores (1×/micro-passo) sem alocações; descarte rápido por `length_squared`; reuso de `Toque` de fronteira e `geom_pares` entre a atualização de contatos e a 1ª metade do Velocity-Verlet; caminho rápido sem `libm::powf` para expoente Hertziano $n = 1{,}5$ ($\delta^{1,5} = \delta\sqrt{\delta}$ e razão cúbica via `cbrt`); pulo das rotinas de planos quando `planes.is_empty()`.
  * **Despertar explícito e teto de passo virtual:** `scene.wake` automático abaixo da câmara sempre que `ROTOR_PINO.origem.y` muda; `Time::<Virtual>::set_max_delta(1/30 s)` (máx. 8 passos fixos/frame) no modo interativo; razão de benchmark reduzida de `0,708` para `0,358` e pós-sorteio em `0,11–0,17 ms/passo` com `60/60` bolas dormindo.
* **Nota Técnica sobre `support_force` (`src/physics/solver.rs`):** em contato contínuo ($\delta > 0$), a normal efetiva soma $(-m\,\mathbf{g}\cdot\mathbf{n})^+$ para sustentar repouso estático sem afundamento excessivo em pisos planos; em superfícies inclinadas rasas isso aumenta levemente o atrito inicial, mas não detém esferas livres sem batente físico.
* **Classificação:** **Completa**.

---

## 4. Matriz de Incidência de Fórmulas por Categoria de Bola

A tabela abaixo resume quais sub-modelos cada uma das 11 bolas utiliza:

| Categoria da Bola | Modelo Pneumático | Modelo Deformação | Modelo Arrasto | Modelo Magnus | Decaimento Spin Ar | Esteira Knuckleball | Elasticidade Tangencial ($e_t$) |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **1. Futebol de Campo** | Pressurizada ($0,90\text{ bar}$) | Membrana Pneumática | `SpeedLUT` + Spin | `ExponentialSaturation` | Tempo ($\tau = 12,5\text{ s}$) | `BandpassCoefficient` | $0,35$ |
| **2. Futsal** | Pressurizada ($0,60\text{ bar}$) | Membrana Amortecida | `SpeedLUT` | `RationalSaturation` | Tempo ($\tau = 10,0\text{ s}$) | Nenhuma | $0,25$ (Quique baixo) |
| **3. Basquete** | Pressurizada ($0,55\text{ bar}$) | Membrana Rígida | `SpeedLUT` | `LinearClamped` | Tempo ($\tau = 18,0\text{ s}$) | Nenhuma | $0,45$ (Alto agarre) |
| **4. Vôlei Indoor** | Pressurizada ($0,31\text{ bar}$) | Membrana Macia | `SpeedLUT` | `ExponentialSaturation` | Tempo ($\tau = 14,0\text{ s}$) | `OrnsteinUhlenbeckRMS` | $0,30$ |
| **5. Vôlei de Praia** | Pressurizada ($0,20\text{ bar}$) | Membrana Muito Macia | `SpeedLUT` | `ExponentialSaturation` | Tempo ($\tau = 12,0\text{ s}$) | `GaussianReynolds` | $0,28$ |
| **6. Tênis de Campo** | Pressurizada ($0,95\text{ bar}$) | Membrana + Núcleo | `SpeedLUT` + Feltro | `BiLinear` | Acoplado à Velocidade | Nenhuma | $0,40$ (Bite no saibro) |
| **7. Tênis de Mesa (Ping-Pong)** | **Não-Pressurizada** | **Flambagem Casca Fina** | `SpeedLUT` | `ReverseAndMain` | Quadrático | Nenhuma | $0,15$ (Desliza na mesa) |
| **8. Golfe** | **Não-Pressurizada** | **Núcleo Viscoelástico** | `ReynoldsLUT` (Dimples) | `ReverseAndMain` | Quadrático | Nenhuma | $0,30$ |
| **9. Beisebol** | **Não-Pressurizada** | **Núcleo Cortiça/Fio** | `ReynoldsLUT` (Costuras) | `PowerLaw` | Linear + Quadrático | `DeterministicSeamWake` | $0,25$ |
| **10. Softbol** | **Não-Pressurizada** | **Núcleo PU Sólido** | `ReynoldsLUT` | `PowerLaw` | Linear + Quadrático | `DeterministicSeamWake` | $0,28$ |
| **11. Superball** | **Não-Pressurizada** | **Elastômero Power-Law** | `SpeedLUT` | `LinearClamped` | Tempo ($\tau = 33,3\text{ s}$) | Nenhuma | **$0,60$ (Reversão pura)** |
