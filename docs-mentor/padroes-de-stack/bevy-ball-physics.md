# bevy-ball-physics

Papel no projeto: Solver físico contínuo de bola, aerodinâmica e contato viscoelástico · Versao: 1.0

## Decidido

- Execute toda a integração de física estritamente no schedule `FixedUpdate` usando o recurso `Time<Fixed>`
- Isole os cálculos vetoriais em dupla precisão `f64` (`DVec3`, `DQuat`), convertendo para `f32` apenas no render
- Implemente contato contínuo viscoelástico (Hunt-Crossley / Flores) com substepping adaptativo microscópico
- Aplique aerodinâmica não linear com LUT de arrasto ($C_D$), sustentação Magnus saturada ($C_L \le 0.50$) e decaimento exponencial de spin
- Mantenha estruturas cinemáticas puras desacopladas de componentes visuais

## Por quê

- Inversão instantânea de velocidade em 1 frame deforma a resposta de rebote e anula a histerese interna da bola. O modelo viscoelástico contínuo preserva o tempo real de contato ($\sim 10\text{ ms}$) e a compressão dependente de velocidade.

## Não usamos

- Motores de corpo rígido convencionais (Rapier / PhysX / XPBD) para dinâmica de bola: não suportam deformação viscoelástica dependente de velocidade nem modelos pneumáticos.
- Alocações no loop quente de física: prejudica a taxa de atualização a 240 Hz.

## Exemplo curto

```rust
let sub_dt = total_dt / (substeps as f64);
let (fn_mag, ft_vec) = resolve_continuous_contact(profile, cond, penetration, v_rel, sub_dt);
```

## Revisar quando

- Caso o solver seja transferido para Compute Shaders na GPU.
