# bevy-ball-physics

Papel no projeto: Solver físico contínuo de bola, aerodinâmica e contato viscoelástico · Versao: 1.0

## Decidido

- Execute toda a integração de física estritamente no schedule `FixedUpdate` usando o recurso `Time<Fixed>` e limite `Time::<Virtual>::set_max_delta(1/30 s)` para impedir espiral da morte em picos de GPU
- Isole os cálculos vetoriais em dupla precisão `f64` (`DVec3`, `DQuat`), convertendo para `f32` apenas no render
- Implemente contato contínuo viscoelástico (Hunt-Crossley / Flores) com substepping adaptativo microscópico, usando caminho rápido sem `powf` para expoente Hertziano $n = 1{,}5$ e reaproveitamento de geometria na 1ª metade do Velocity-Verlet
- Aplique aerodinâmica não linear com LUT de arrasto ($C_D$), sustentação Magnus saturada ($C_L \le 0.50$) e decaimento exponencial de spin
- Mantenha estruturas cinemáticas puras desacopladas de componentes visuais, validando alinhamento 3D exato entre fronteiras analíticas e malhas visuais (sem desvios angulares)
- Em canais/tubos cilíndricos estreitos (folga de poucos milímetros), aplique material conformal côncavo localizado para dissipar o aprisionamento orbital giroscópico de Routh sem alterar o restante da cena
- Ao ativar sono por ilhas com fronteiras cinemáticas translacionais (sem giro angular), chame `scene.wake` explicitamente quando a posição da fronteira mudar

## Por quê

- Inversão instantânea de velocidade em 1 frame deforma a resposta de rebote e anula a histerese interna da bola. O modelo viscoelástico contínuo preserva o tempo real de contato ($\sim 10\text{ ms}$) e a compressão dependente de velocidade.
- Sem `max_delta`, pré-cálculo de rotores/esferas envolventes por subpasso e isolamento por zonas, pilhas densas ($>60$ pares) ultrapassam o orçamento de $4{,}17\text{ ms}$ a $240\text{ Hz}$ e entram em espiral da morte.
- Sem contato conformal nos tubos estreitos, o efeito centrífugo de Routh mantém a bola orbitando a parede interna em vez de cair; sem alinhamento polar 3D exato das hastes/pás, colisores deslocados produzem penetração visual e apoios fantasmas.
- Referência detalhada de causa raiz e medições: `docs/DOC IMPLEMENTADO - SINTEZE/4 - Sinteze motor e formulas/Catálogo Geral de Fórmulas do Motor de Física.md` (Bloco V.3–V.5) e `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md`.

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
