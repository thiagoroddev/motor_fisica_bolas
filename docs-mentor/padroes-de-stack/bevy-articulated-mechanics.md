# bevy-articulated-mechanics

Papel no projeto: Mecânica articular desacoplada e impactos excêntricos de chutes e implementos · Versao: 1.0

## Decidido

- Trate membros e implementos como corpos articulados que transferem impulso e momento angular emergentes
- Calcule o torque de impacto excêntrico via produto vetorial do braço de alavanca com as forças normal e de atrito: $\vec{\tau} = \vec{b} \times (\vec{F}_n + \vec{F}_t)$
- Parametrize o chute através de velocidade do membro, massa efetiva biomecânica ($M_{\text{ef}}$) e complacência articular
- Resolva o contato de membros e implementos com a bola pelo contato contínuo com corpos do solver (ADR `2026-10-26--contato-da-bola-com-corpos-rigidos`); o golpe instantâneo de `crates/nucleo_bolas/src/interactor.rs` fica só no lançador do simulador principal
- Mantenha juntas e cinemática direta de implementos em `crates/nucleo_bolas/src/implements.rs`, sem Bevy, com atuador cinemático e trabalho registrado (ADR `2026-10-26--implementos-com-atuadores-cinematicos`)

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
