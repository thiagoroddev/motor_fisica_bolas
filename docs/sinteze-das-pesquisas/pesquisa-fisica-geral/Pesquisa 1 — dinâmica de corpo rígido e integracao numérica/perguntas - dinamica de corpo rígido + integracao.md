Localize livros, artigos, documentação técnica e implementações de referência sobre **dinâmica 3D de corpos rígidos e integração numérica em tempo real**, com foco em um motor de física para objetos esféricos usados em jogos.

O motor deverá simular bolas com diferentes massas, raios, distribuição de massa e momento de inércia, permitindo lançamentos, arremessos, chutes, quedas, rolamento, spin e colisões.

Priorize métodos adequados para jogos em tempo real, estáveis e computacionalmente baratos.

Pesquise e explique:

### Movimento linear

- posição;
    
- velocidade;
    
- aceleração;
    
- massa e massa inversa;
    
- força resultante;
    
- gravidade;
    
- impulso linear;
    
- relação entre força, aceleração, velocidade e posição;
    
- transformação entre unidades físicas e unidades do jogo.
    

Identifique as equações mínimas necessárias para atualizar:

- posição;
    
- velocidade;
    
- aceleração.
    

### Movimento rotacional

Pesquise:

- orientação 3D;
    
- velocidade angular;
    
- aceleração angular;
    
- torque;
    
- momento de inércia;
    
- tensor de inércia;
    
- tensor inverso;
    
- transformação do tensor do espaço local para o espaço global;
    
- momento angular;
    
- aplicação de forças fora do centro de massa;
    
- relação entre torque, inércia e velocidade angular.
    

Compare o caso simples de uma esfera homogênea com corpos de distribuição de massa não uniforme, como uma bola de boliche.

Determine quando é suficiente usar um momento de inércia escalar e quando é necessário usar tensor de inércia.

### Representação da orientação

Compare:

- Euler angles;
    
- matrizes de rotação;
    
- quaternions.
    

Explique qual representação é mais adequada para atualizar continuamente a orientação de objetos 3D em um jogo e como normalizar a orientação para evitar erros numéricos.

### Integração numérica

Compare principalmente:

- Euler explícito;
    
- Euler semi-implícito/symplectic Euler;
    
- Verlet;
    
- Velocity Verlet;
    
- Runge–Kutta;
    
- outros métodos relevantes para jogos.
    

Para cada método, informe:

- equações;
    
- custo computacional;
    
- estabilidade;
    
- conservação aproximada de energia;
    
- comportamento com forças fortes;
    
- adequação para timestep fixo;
    
- vantagens/desvantagens em jogos.
    

Dê atenção especial ao **semi-implicit Euler**, por ser comum em engines de física em tempo real.

### Timestep

Pesquise:

- fixed timestep;
    
- variable timestep;
    
- accumulator;
    
- interpolation gráfica;
    
- substepping;
    
- influência do tamanho de `dt` na estabilidade;
    
- relação entre timestep e colisões rápidas;
    
- problemas causados por FPS variável.
    

Proponha uma arquitetura em que a física seja calculada em frequência fixa e a renderização possa operar em frequência diferente.

### Conservação e estabilidade

Explique como monitorar:

- momento linear;
    
- momento angular;
    
- energia cinética;
    
- energia potencial;
    
- drift numérico;
    
- crescimento artificial de energia.
    

Diferencie perda física de energia, causada por amortecimento ou colisões, de perda causada apenas pelo integrador.

### Arquitetura mínima

No final, proponha uma estrutura genérica:

`RigidBody`

contendo pelo menos:

- position;
    
- orientation;
    
- linearVelocity;
    
- angularVelocity;
    
- forceAccumulator;
    
- torqueAccumulator;
    
- mass;
    
- inverseMass;
    
- inertiaTensor;
    
- inverseInertiaTensor;
    
- centerOfMass.
    

E funções mínimas como:

- `addForce()`;
    
- `addForceAtPoint()`;
    
- `addTorque()`;
    
- `applyImpulse()`;
    
- `applyAngularImpulse()`;
    
- `integrateLinear()`;
    
- `integrateAngular()`;
    
- `updateInertiaTensor()`;
    
- `clearForces()`.
    

Forneça as equações matemáticas e pseudocódigo suficientes para implementar cada etapa.

Separe claramente:

- **LEI FÍSICA** — equação física original;
    
- **MÉTODO NUMÉRICO** — aproximação usada para integrar no tempo;
    
- **APROXIMAÇÃO PARA JOGO** — simplificação aceitável para tempo real.
    

Não entre ainda em colisão, COR, atrito, drag ou Magnus, exceto quando necessário para explicar como forças e impulsos entram no `RigidBody`.

O objetivo final é definir uma base de dinâmica rígida 3D estável e reutilizável sobre a qual serão implementados posteriormente colisões, atrito, rolamento e aerodinâmica das bolas.