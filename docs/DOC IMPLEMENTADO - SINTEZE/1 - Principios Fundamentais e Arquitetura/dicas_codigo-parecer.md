

---

### 1. O que JÁ foi aplicado do `dicas-codigo.md` no nosso motor (`src/`)

1. **`FixedUpdate` + Interpolação Visual no `Update`:**
   - O [dicas-codigo.md](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md#L791-L825) recomenda rodar toda a física determinística no `FixedUpdate` e interpolar a posição/rotação visual no `Update`. Já fizemos isso em [`src/main.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/main.rs#L172-L185) (`step_physics_fixed` + `interpolate_ball_visuals` com `overstep_fraction_f64()`).
2. **Separação *Data-Oriented* (Hot vs. Cold Components sem herança OOP):**
   - Em vez de classes `dBody` ou `btRigidBody` com ponteiros, separamos cinemática rápida ([`BallKinematics`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L13-L26)), estado lento ([`BallCondition`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L58-L76)) e perfil estático ([`BallProfile`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs#L150-L181)).
3. **Integração Semi-Implícita (Symplectic Euler) + Quatérnions Normalizados:**
   - Idêntico ao `integrate_velocities` e `integrate_transforms` do [dicas-codigo.md](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md#L922-L980), mas elevado para dupla precisão (`f64` / [`DQuat`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/math.rs#L131-L192)).
4. **Spatial Hash Grid 3D sem alocação no *Hot Loop*:**
   - O [dicas-codigo.md](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md#L842-L919) mostra um `SpatialGrid` usando `HashMap<(i32, i32, i32), Vec<Entity>>`. No nosso [`SpatialHashGrid`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L906-L958), fomos um passo além (seguindo também o [otimizacao_calculos.md](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/otimizacao_calculos.md)): usamos *buckets* pré-alocados com `.clear()` e primos de *spatial hashing* (Teschner), tendo **zero alocação de `HashMap`** a cada frame.
5. **Sistema de *Sleeping* (Desativação de corpos parados):**
   - O [dicas-codigo.md](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md#L1215-L1256) ensina a congelar corpos abaixo de um limiar linear/angular para poupar CPU. Já está ativo em [`step_ground_rolling_and_sleep`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1060-L1068).

---

### 2. Dicas do `dicas-codigo.md` que AINDA NÃO colocamos em `src/` (e que serão ótimas para os próximos passos!)

Olhando para o que você mencionou antes (*"pessoas chutando a bola, soltando, lançando, embaixadinhas, usando tacos, raquetes"*), o [dicas-codigo.md](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md) tem **4 mecânicas prontas** que podemos trazer para o nosso código:

1. **Parâmetros de Rigidez/Amortecimento do Contato via ERP e CFM (Estilo ODE — Linhas 501–576 e 1152–1211):**
   - **O que é:** No ODE (*Open Dynamics Engine*), todo contato tem dois números mágicos muito intuitivos:
     - **`ERP` (*Error Reduction Parameter*, $0.1\text{ a }0.8$):** Controla quão rápido uma penetração no chão/parede é corrigida.
     - **`CFM` (*Constraint Force Mixing*, $10^{-9}\text{ a }10^{-2}$):** Transforma uma parede/chão duro em uma **mola macia amortecida**!
   - **Por que pode te ajudar agora na calibração da queda alta:** Lembra que você sentiu uma estranheza no impulso quando a bola cai de muito alto? Nos motores com impulso instantâneo puro, a bola inverte a velocidade em **um único sub-passo ($1\text{ ms}$)**, quando na vida real a bola de futebol fica **$9,5\text{ ms}$ amassando contra o chão** antes de ser catapultada de volta! Usar a fórmula de mola/amortecedor contínuo (ERP/CFM ou Hertz-Hunt-Crossley durante os $9,5\text{ ms}$ de contato) faz o quique ter aquele "tempo de esmagamento no chão" visível nos vídeos em câmera lenta!

2. **Juntas Articuladas (`BallJoint`, `HingeJoint` com Motor e Limites de Ângulo — Linhas 456–576):**
   - **O que é:** Estruturas prontas para ligar **Quadril $\to$ Coxa $\to$ Joelho $\to$ Canela $\to$ Tornozelo $\to$ Pé** (ou **Ombro $\to$ Braço $\to$ Punho $\to$ Raquete/Taco**), com ângulos mínimo/máximo (`lo_stop`, `hi_stop`), velocidade alvo do motor (`vel`) e força muscular máxima (`fmax`).
   - **Onde entra:** Vai ser a base exata para construirmos a perna articulada do Adulto e da Criança fazendo chute e embaixadinha!

3. **Solucionador Sequencial de Impulsos (*Sequential Impulse Solver* com `Accumulated Impulse Clamping` — Linhas 1044–1211):**
   - **O que é:** Quando várias coisas encostam ao mesmo tempo (ex: o pé prensa a bola contra o chão, ou 5 bolas se espremem no canto da sala), resolver 1 impacto por vez pode dar erro. O *Sequential Impulse* roda `4 a 8 iterações` acumulando `normal_impulse` e `tangent_impulse` com *warm-starting*.

4. **Sensores de *Raycast* e *Steering* (Estilo *OpenSteer* — Linhas 580–784):**
   - **O que é:** Algoritmos leves para um personagem autônomo (IA de criança ou jogador) **prever onde a bola vai cair** (`pursuit` / interceptação) e posicionar o pé ou a raquete no lugar certo para fazer embaixadinhas sozinho ou rebater a bola!

---

