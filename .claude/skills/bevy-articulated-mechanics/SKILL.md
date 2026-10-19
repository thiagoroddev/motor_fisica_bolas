---
name: bevy-articulated-mechanics
description: >-
  Design and implement articulated body mechanics (kicks, decoupled ankle/leg control, QWOP-style kick-ups,
  and racket strikes) with eccentric impact torque in Bevy Engine.
---

# Bevy Articulated Mechanics & Kicking

Esta habilidade orienta a implementação das interações físicas entre a bola e os membros ou implementos do jogador (pé, perna, raquete, mão), focando no controle articular desacoplado (estilo *QWOP / Session*) e na resposta física emergente de impactos fora do centro.

---

## 1. Princípios da Mecânica Articular Desacoplada

Em vez de disparar animações pré-gravadas, a perna e o tornozelo do jogador são subsistemas cinemáticos que alimentam o solver físico em tempo real:

1. **Quadril e Joelho (Controlam $\vec{v}_{\text{pé}}$ e alcance $\vec{p}$):**
   * Definem o posicionamento horizontal e o impulso seco vertical de subida.
   * Em baixas velocidades ($1\text{ a }3\text{ m/s}$), o coeficiente $e$ da bola de futebol é alto ($0,75\text{--}0,80$), de modo que toques leves já impulsionam a bola com facilidade.
2. **Tornozelo 3D Independente (Controla a Normal $\hat{n}_{\text{pé}}$):**
   * **Dorsiflexão / Plantarflexão (Pitch):** Ponta do pé levantada faz a normal apontar para trás/cima, puxando a bola em direção ao corpo e gerando *backspin* estabilizador via atrito tangencial.
   * **Inversão / Eversão (Roll):** Permite rebater de chapa (para dentro) ou de trivela (para fora), recuperando bolas que escapam lateralmente.
3. **Amortecimento ("Dormir a bola no pé"):**
   * Descer o pé acompanhando a velocidade de queda ($\vec{v}_{\text{pé}} \approx \vec{v}_{\text{bola}}$) e relaxar a rigidez do tornozelo anula a velocidade relativa no choque, eliminando a mola de repulsão.

---

## 2. Impactos Excêntricos e Cálculo de Torque

Quando o calçado atinge a bola fora do centro:

* **Braço de Alavanca (Excentricidade):**
  $$\vec{b} = \vec{p}_{\text{contato}} - \vec{c}_{\text{bola}}$$
* **Torque Total Aplicado:**
  $$\vec{\tau}_{\text{total}} = \underbrace{\vec{b} \times \vec{F}_n}_{\text{Torque da Força Normal}} + \underbrace{\vec{b} \times \vec{F}_t}_{\text{Torque do Atrito Tangencial}}$$
  * A força normal do pé $\vec{F}_n$ (que atua na direção da normal da chuteira $\hat{n}_{\text{pé}}$) não passa pelo centro da esfera, gerando o giro violento característico de chutes de efeito e curvas.
* **Direção de Ejeção (*Launch Angle*):**
  $$\vec{v}_{\text{saída}} = \vec{v}_{\text{pé}} + \frac{\vec{J}_n \hat{n}_{\text{pé}} + \vec{J}_t}{m}$$

---

## 3. Biomecânica da Força Muscular e Massa Efetiva

A "força" do chute ou toque é parametrizada no código por dois fatores:

1. **Massa Efetiva ($M_{\text{ef}}$):**
   $$v_{\text{bola}} \approx \frac{(1 + e) \cdot M_{\text{ef}}}{M_{\text{ef}} + m_{\text{bola}}} \cdot v_{\text{pé}}$$
   * Varia de $0,6\text{ kg}$ (criança/membro leve) até $3,5\text{ kg}$ (adulto com perna travada). Membros leves perdem velocidade no choque contra bolas pesadas.
2. **Complacência do Tornozelo ($k_{\text{tornozelo}}$):**
   * Modula o coeficiente de restituição aparente $e$ entre $0,20$ (tornozelo relaxado/frouxo que absorve impacto) e $0,65$ (tornozelo travado que transfere impulso elástico seco).

---

## 4. Estrutura de Componentes no Bevy ECS

```rust
use bevy::prelude::*;

#[derive(Component)]
pub struct PernaCinematica {
    pub vel_pe: DVec3,
    pub pos_pe: DVec3,
    pub massa_efetiva: f64,
}

#[derive(Component)]
pub struct TornozeloOrientacao {
    pub pitch: f32, // Ponta para cima/baixo
    pub roll: f32,  // Chapa / Trivela
    pub rigidez: f32, // 0.0 (relaxado) a 1.0 (travado)
}
```

---

## 5. Referências do Projeto
* Mecânica detalhada de impacto e embaixadinhas: `docs/mecanicas_impacto_e_ambiente.md`
* Fórmulas de atrito e rotação: `docs/02_sintese/02_formulas.md` (F40 a F48)
