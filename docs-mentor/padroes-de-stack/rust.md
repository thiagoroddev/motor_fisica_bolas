# rust

Papel no projeto: Linguagem e compilador de sistemas para o motor físico de alta precisão · Versao: 1.97.1+ (Edition 2024)

## Decidido

- Use `f64` (`DVec3`, `DQuat`) para todos os cálculos de física, vetores e integrações no solver
- Mantenha zero-allocation (sem `Vec`, `String` ou `Box`) dentro do ciclo de substepping físico
- Trate divisões e aproximações numericamente com `clamp` defensivo para impedir `NaN` e panics
- Exponha perfis de bola como constantes estáticas imutáveis (`BallProfile`)
- Mantenha a suíte de testes determinística com tolerâncias numéricas explícitas

## Por que

- Dupla precisão (`f64`) é indispensável para evitar desvios cumulativos de energia em sub-passos de $35\ \mu\text{s}$ no contato viscoelástico contínuo e saturação aerodinâmica.

## Nao usamos

- `f32` no solver de física: causa instabilidade numérica e perda de energia em impactos rápidos.
- Alocações dinâmicas no loop de substepping: geram fragmentação de memória e micro-engasgos.

## Exemplo curto

```rust
let sub_dt = total_dt / (substeps as f64);
let v_norm = vel.dot(plane_normal);
let cor_effective = compute_effective_cor(profile, cond, v_norm.abs());
```

## Revisar quando

- Se o solver de física for portado para shaders computacionais (Compute Shaders WGSL na GPU).
