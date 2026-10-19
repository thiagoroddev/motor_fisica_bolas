# bevy-articulated-mechanics

Papel no projeto: Mecânica articular desacoplada e impactos excêntricos de chutes e implementos · Versao: 1.0

## Decidido

- Trate membros e implementos como corpos articulados que transferem impulso e momento angular emergentes
- Calcule o torque de impacto excêntrico via produto vetorial do braço de alavanca com as forças normal e de atrito: $\vec{\tau} = \vec{b} \times (\vec{F}_n + \vec{F}_t)$
- Parametrize o chute através de velocidade do membro, massa efetiva biomecânica ($M_{\text{ef}}$) e complacência articular
- Isole a cinemática do impacto em `src/physics/interactor.rs`

## Por quê

- Chutes e toques com efeito (trivela, chapa, folha seca) nascem da excentricidade geométrica do contato e da normal do membro, e não de animações pré-gravadas.

## Não usamos

- Animações travadas com trajetórias pré-determinadas (chute "enlatado").
- Aplicação de efeito artificial desvinculado do ponto de contato real na bola.

## Exemplo curto

```rust
let r_contact = contact_pos - ball_pos;
let torque = r_contact.cross(impulse_n + impulse_t);
ball_omega += torque / ball_inertia;
```

## Revisar quando

- Ao introduzir esqueletos articulados completos de atletas (ragdoll / IK) na simulação.
