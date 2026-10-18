Localize livros, artigos, documentação técnica e implementações de referência sobre **rolamento de corpos rígidos esféricos**, com foco em bolas usadas em jogos de física em tempo real.

O motor deverá simular bolas com diferentes massas, raios, momentos de inércia, velocidades e spins rolando ou deslizando sobre diferentes superfícies.

Priorize modelos fisicamente coerentes, estáveis e computacionalmente baratos.

## Rolamento sem deslizamento

Pesquise a condição de pure rolling:

`v_t = ω × r`

ou, no caso simples:

`v = ωR`

Explique:

- velocidade do centro de massa;
    
- velocidade angular;
    
- velocidade do ponto de contato;
    
- condição para não haver deslizamento;
    
- diferença entre rolamento puro e deslizamento.
    

Mostre como calcular a velocidade tangencial relativa no ponto de contato.

## Transição deslizamento → rolamento

Pesquise como uma esfera inicialmente deslizando evolui até atingir rolamento puro.

Inclua:

- atrito cinético durante o deslizamento;
    
- força tangencial;
    
- torque produzido pelo atrito;
    
- alteração simultânea da velocidade linear e angular;
    
- condição para entrar em rolling without slipping.
    

Analise casos como:

- bola sem spin deslizando;
    
- bola com topspin;
    
- bola com backspin;
    
- bola com sidespin.
    

Mostre como `v` e `ω` evoluem durante essa transição.

## Atrito estático durante rolamento

Explique o papel do atrito estático em uma bola que já está rolando.

Diferencie:

- atrito estático;
    
- atrito cinético;
    
- rolling resistance.
    

Não trate rolling resistance como simplesmente outro coeficiente de atrito cinético.

## Resistência ao rolamento

Pesquise modelos de rolling resistance adequados para jogos.

Compare:

- força resistente constante;
    
- coeficiente de resistência ao rolamento;
    
- torque resistente;
    
- resistência proporcional à força normal;
    
- modelos dependentes da velocidade;
    
- modelos resultantes de deformação da bola ou da superfície.
    

Inclua formulações simples como:

`F_rr = C_rr N`

e/ou

`τ_rr = C_rr N R`

quando apropriadas, explicando unidades e convenções.

Mostre como rolling resistance reduz gradualmente velocidade linear e angular sem causar inversão artificial do movimento.

## Spin no ponto de contato

Pesquise também rotação que não corresponde diretamente ao rolamento para frente, como:

- sidespin;
    
- spin em torno da normal da superfície;
    
- torsional friction;
    
- spin friction.
    

Explique como esse spin pode decair durante contato prolongado com o chão.

## Superfícies

Investigue como representar diferenças entre:

- madeira;
    
- concreto;
    
- metal;
    
- borracha;
    
- piso esportivo;
    
- grama;
    
- terra;
    
- areia;
    
- superfície oleada.
    

Determine quais propriedades devem pertencer à bola e quais à superfície.

Proponha parâmetros como:

- staticFriction;
    
- dynamicFriction;
    
- rollingResistance;
    
- torsionalFriction;
    
- compliance.
    

Explique como combinar propriedades da bola e da superfície.

## Inclinações

Pesquise rolamento de uma esfera em:

- plano horizontal;
    
- rampa;
    
- superfícies inclinadas.
    

Mostre como decompor a gravidade ao longo da superfície e como torque, inércia e atrito determinam a aceleração.

Inclua o efeito do momento de inércia sobre a aceleração de bolas diferentes descendo a mesma rampa.

## Bola não homogênea

Explique como centro de massa deslocado ou tensor de inércia não uniforme pode alterar o rolamento.

Use como exemplo uma bola de boliche, mas mantenha o modelo genérico.

Determine quando uma esfera pode usar inércia escalar e quando o tensor completo deve participar do cálculo.

## Repouso e estabilidade

Pesquise:

- velocidade mínima para considerar a bola parada;
    
- angular velocity threshold;
    
- sleeping;
    
- jitter em baixas velocidades;
    
- como evitar que rolling resistance faça a bola inverter direção;
    
- transição estável entre rolamento e repouso.
    

## Integração com colisões

Explique o fluxo:

`impacto → deslizamento → transição para rolamento → rolling resistance → repouso`

Mostre como uma colisão oblíqua pode produzir simultaneamente:

- velocidade linear;
    
- spin;
    
- deslizamento inicial;
    
- posterior rolamento.
    

Não desenvolva novamente o solver de colisão normal; use os resultados dos itens anteriores como entrada.

## Modelo mínimo para o jogo

No final, proponha variáveis genéricas como:

- linearVelocity;
    
- angularVelocity;
    
- contactNormal;
    
- contactPoint;
    
- relativeTangentialVelocity;
    
- staticFriction;
    
- dynamicFriction;
    
- rollingResistance;
    
- torsionalFriction;
    
- normalForce;
    
- radius;
    
- inertiaTensor.
    

E funções como:

- `computeContactVelocity()`;
    
- `isSliding()`;
    
- `applySlidingFriction()`;
    
- `applyFrictionTorque()`;
    
- `isPureRolling()`;
    
- `applyRollingResistance()`;
    
- `applyTorsionalFriction()`;
    
- `updateSlideToRollTransition()`;
    
- `checkSleepState()`.
    

Forneça equações e pseudocódigo suficientes para implementação.

Separe claramente:

- **LEI FÍSICA**;
    
- **MODELO DE ATRITO/ROLAMENTO**;
    
- **PARÂMETRO DA BOLA**;
    
- **PARÂMETRO DA SUPERFÍCIE**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

Não entre em drag, Magnus ou aerodinâmica.

O objetivo final é criar um sistema genérico capaz de simular de forma convincente bolas que **deslizam, ganham ou perdem spin, entram em rolamento e gradualmente param**, funcionando para todas as `BallPhysics` do jogo.