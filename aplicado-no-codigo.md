. O que JÁ foi aplicado do dicas-codigo.md no nosso motor (src/)
FixedUpdate + Interpolação Visual no Update:
O dicas-codigo.md recomenda rodar toda a física determinística no FixedUpdate e interpolar a posição/rotação visual no Update. Já fizemos isso em src/main.rs (step_physics_fixed + interpolate_ball_visuals com overstep_fraction_f64()).
Separação Data-Oriented (Hot vs. Cold Components sem herança OOP):
Em vez de classes dBody ou btRigidBody com ponteiros, separamos cinemática rápida (BallKinematics), estado lento (BallCondition) e perfil estático (BallProfile).
Integração Semi-Implícita (Symplectic Euler) + Quatérnions Normalizados:
Idêntico ao integrate_velocities e integrate_transforms do dicas-codigo.md, mas elevado para dupla precisão (f64 / DQuat).
Spatial Hash Grid 3D sem alocação no Hot Loop:
O dicas-codigo.md mostra um SpatialGrid usando HashMap<(i32, i32, i32), Vec<Entity>>. No nosso SpatialHashGrid, fomos um passo além (seguindo também o otimizacao_calculos.md): usamos buckets pré-alocados com .clear() e primos de spatial hashing (Teschner), tendo zero alocação de HashMap a cada frame.
Sistema de Sleeping (Desativação de corpos parados):
O dicas-codigo.md ensina a congelar corpos abaixo de um limiar linear/angular para poupar CPU. Já está ativo em step_ground_rolling_and_sleep.
2. Dicas do dicas-codigo.md que AINDA NÃO colocamos em src/ (e que serão ótimas para os próximos passos!)

Olhando para o que você mencionou antes ("pessoas chutando a bola, soltando, lançando, embaixadinhas, usando tacos, raquetes"), o dicas-codigo.md tem 4 mecânicas prontas que podemos trazer para o nosso código:

Parâmetros de Rigidez/Amortecimento do Contato via ERP e CFM (Estilo ODE — Linhas 501–576 e 1152–1211):

O que é: No ODE (Open Dynamics Engine), todo contato tem dois números mágicos muito intuitivos:
ERP (Error Reduction Parameter, 
0.1
 a 
0.8
0.1 a 0.8): Controla quão rápido uma penetração no chão/parede é corrigida.
CFM (Constraint Force Mixing, 
10
−
9
 a 
10
−
2
10
−9
 a 10
−2
): Transforma uma parede/chão duro em uma mola macia amortecida!
Por que pode te ajudar agora na calibração da queda alta: Lembra que você sentiu uma estranheza no impulso quando a bola cai de muito alto? Nos motores com impulso instantâneo puro, a bola inverte a velocidade em um único sub-passo (
1
 ms
1 ms), quando na vida real a bola de futebol fica 
9
,
5
 ms
9,5 ms amassando contra o chão antes de ser catapultada de volta! Usar a fórmula de mola/amortecedor contínuo (ERP/CFM ou Hertz-Hunt-Crossley durante os 
9
,
5
 ms
9,5 ms de contato) faz o quique ter aquele "tempo de esmagamento no chão" visível nos vídeos em câmera lenta!

Juntas Articuladas (BallJoint, HingeJoint com Motor e Limites de Ângulo — Linhas 456–576):

O que é: Estruturas prontas para ligar Quadril 
→
→ Coxa 
→
→ Joelho 
→
→ Canela 
→
→ Tornozelo 
→
→ Pé (ou Ombro 
→
→ Braço 
→
→ Punho 
→
→ Raquete/Taco), com ângulos mínimo/máximo (lo_stop, hi_stop), velocidade alvo do motor (vel) e força muscular máxima (fmax).
Onde entra: Vai ser a base exata para construirmos a perna articulada do Adulto e da Criança fazendo chute e embaixadinha!

Solucionador Sequencial de Impulsos (Sequential Impulse Solver com Accumulated Impulse Clamping — Linhas 1044–1211):

O que é: Quando várias coisas encostam ao mesmo tempo (ex: o pé prensa a bola contra o chão, ou 5 bolas se espremem no canto da sala), resolver 1 impacto por vez pode dar erro. O Sequential Impulse roda 4 a 8 iterações acumulando normal_impulse e tangent_impulse com warm-starting.

Sensores de Raycast e Steering (Estilo OpenSteer — Linhas 580–784):

O que é: Algoritmos leves para um personagem autônomo (IA de criança ou jogador) prever onde a bola vai cair (pursuit / interceptação) e posicionar o pé ou a raquete no lugar certo para fazer embaixadinhas sozinho ou rebater a bola!