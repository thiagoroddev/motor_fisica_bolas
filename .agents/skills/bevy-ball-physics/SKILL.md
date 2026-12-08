---
name: bevy-ball-physics
description: >-
  Simulate realistic ball aerodynamics (drag, drag crisis, Magnus with Robinson saturation, spin decay)
  and impact mechanics (Hertz contact, Hunt-Crossley damping, pressurized shell dynamics) in Rust and Bevy Engine.
---

# Bevy Real-World Ball Physics

Esta habilidade orienta a implementação e manutenção do solver físico da bola no **Bevy Engine** (Rust), fundamentado em mecânica dos sólidos, aerodinâmica experimental e integração numérica de alto desempenho.

---

## 1. Diretrizes de Arquitetura no Bevy (ECS)

1. **Schedule de Integração:**
   * Toda a física roda estritamente no schedule `FixedUpdate` usando o recurso `Time<Fixed>`.
   * Desacople a taxa física da taxa visual: no schedule `Update`, apenas interpole o `Transform` gráfico via `time_fixed.overstep_fraction()`.
2. **Precisão Numérica:**
   * Mantenha o estado cinemático acumulado (`pos`, `vel`, `rot`, `ang_vel`) em `f64` (`glam::DVec3`, `glam::DQuat`) para evitar deriva em sub-passos microscópicos.
   * Faça o cast para `f32` apenas na barreira de gravação do `Transform` do Bevy.
3. **Zero Alocações no Loop Quente:**
   * Reutilize coleções temporárias de contato em recursos (`Resource`) com `Vec::clear()`.
   * Separe dados cinemáticos quentes (`Kinematics`) de propriedades físicas frias (`BallProperties`).

---

## 2. Modelos Físicos e Equações

Ao escrever sistemas físicos, aplique as fórmulas catalogadas em `docs/02_sintese/02_formulas.md`:

### A. Aerodinâmica em Voo
* **Arrasto Quadrático:**
  $$\vec{F}_d = -\frac{1}{2} \rho A |\vec{v}_{\text{rel}}| \vec{v}_{\text{rel}} \cdot C_d$$
  * Onde $\vec{v}_{\text{rel}} = \vec{v} - \vec{v}_{\text{vento}}$.
  * Para $C_d(Re)$ ou $C_d(v)$, use interpolação linear rápida dos dados da bola (tabela `.ron` ou LUT compacta) em vez de recalcular funções exponenciais complexas por tick.
* **Efeito Magnus (Sustentação por Rotação):**
  $$\vec{F}_M = \frac{1}{2} \rho A |\vec{v}_{\text{rel}}|^2 C_L \left(\frac{\vec{\omega} \times \vec{v}_{\text{rel}}}{|\vec{\omega} \times \vec{v}_{\text{rel}}|}\right)$$
  * Parâmetro de spin: $S_p = \frac{R |\omega|}{|v|}$.
  * **Saturação de Robinson:** Limitar $C_L \le 0.50$ para $S_p \ge 0.40$.
* **Decaimento do Spin:** $\omega(t) = \omega_0 e^{-t / \tau_{\text{spin}}}$, aplicado de forma fechada por passo: `omega *= det::exp(-dt / tau)`. No núcleo, toda transcendental passa por `math::det` (DIR-ADR-008-02): `x.exp()`, `x.powf(e)`, `x.sin()` e afins são barrados pelo `clippy.toml` do crate.

### B. Contato Normal e Quique
* **Detecção Contínua (CCD Analítico):**
  * Para esfera–plano: calcule $t^* = \frac{R - (\hat{n} \cdot x - d)}{\hat{n} \cdot v}$. Ative o contato se $0 \le t^* < \Delta t$.
* **Mola Não-Linear Hertziana com Amortecimento (Hunt-Crossley / Flores):**
  $$F_n = k \delta^{1.5} + \chi \delta^{1.5} \dot{\delta}$$
  * Dissipação de Flores: $\chi = \frac{8 k (1 - e)}{5 e v^-}$.
* **Bolas de Ar (Casca Pressurizada):**
  * Componente pneumático: $F_p = p_{\text{man}}(\delta) \pi (2R\delta - \delta^2)$, com endurecimento adiabático $p_{\text{abs}}(\delta) = p_0 \left(\frac{V_0}{V_0 - V_{\text{cap}}}\right)^\gamma$.
  * Rigidez de casca: transição contínua de Reissner ($\delta \lesssim t$) para Pogorelov ($\delta \gg t$).

### C. Atrito Tangencial e Rotação
* **Velocidade de Deslize no Ponto de Contato:**
  $$\vec{u} = \vec{v}_c - (\vec{v}_c \cdot \hat{n})\hat{n}, \quad \text{com } \vec{v}_c = \vec{v} + \vec{\omega} \times (-R\hat{n})$$
* **Modelo Impulsivo com Restituição Tangencial ($e_x$):**
  $$\vec{J}_t = -m_t (1 + e_x) \vec{u}, \quad \text{limitado por } \mu J_n \text{ (Coulomb)}$$
  * Onde $m_t = m \frac{\alpha}{1 + \alpha}$ é a massa efetiva tangencial.
* **Torque do Contato:** $\vec{\tau} = (-R\hat{n}) \times \vec{F}_t$.

---

## 3. Sub-stepping Adaptativo Local

* Mantenha o passo base de voo em $\Delta t_{\text{base}} = 1\text{ ms}$ (1 kHz).
* Quando $\delta > 0$ ou $t^* < \Delta t_{\text{base}}$, ative sub-passos microscópicos **apenas para as entidades envolvidas no impacto**:
  $$\Delta t_{\text{contato}} = \min\left(\Delta t_{\text{base}},\, \frac{t_c}{20}\right)$$
* Finalizado o contato ($\delta \le 0$), a entidade hiberna o solver de contato e retorna ao passo de voo livre.

---

## 4. Referências do Projeto
* Fórmulas consolidadas: `docs/02_sintese/02_formulas.md`
* Constantes físicas: `docs/02_sintese/01_constantes.md`
* Arquitetura e otimização: `docs/otimizacao_calculos.md`
