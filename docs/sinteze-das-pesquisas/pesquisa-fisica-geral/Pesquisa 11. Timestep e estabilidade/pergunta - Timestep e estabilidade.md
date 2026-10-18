Localize livros, artigos, documentação técnica e implementações de referência sobre **timestep, estabilidade numérica e integração de física em tempo real**, com foco em motores de corpos rígidos e bolas.

O motor deverá simular objetos com massas, velocidades, rigidezes e escalas muito diferentes, incluindo bolas leves como ping-pong e pesadas como boliche.

Priorize métodos estáveis, determinísticos e baratos computacionalmente.

## Fixed timestep

Pesquise o uso de **fixed timestep** para física.

Compare com:

- variable timestep;
    
- timestep limitado;
    
- timestep acumulado.
    

Explique por que a física não deve depender diretamente do FPS gráfico.

Considere arquitetura baseada em:

`accumulator += frameTime`

e execução repetida de:

`simulate(fixedDt)`

enquanto houver tempo acumulado suficiente.

Explique também como interpolar a renderização entre estados físicos.

## Escolha de `dt`

Pesquise como o tamanho do timestep influencia:

- erro de integração;
    
- colisões;
    
- COR;
    
- contato deformável;
    
- atrito;
    
- rolamento;
    
- drag;
    
- Magnus;
    
- estabilidade rotacional.
    

Compare frequências típicas como:

- 30 Hz;
    
- 60 Hz;
    
- 120 Hz;
    
- 240 Hz;
    

sem assumir que uma delas seja universalmente correta.

Determine critérios físicos para escolher `dt`.

## Semi-implicit Euler

Dê atenção especial ao **semi-implicit/symplectic Euler**.

Explique:

- atualização da velocidade;
    
- atualização da posição;
    
- estabilidade;
    
- dissipação/ganho numérico de energia;
    
- comportamento sob gravidade;
    
- comportamento com forças dependentes da velocidade.
    

Compare brevemente com Euler explícito, Verlet e RK4.

O objetivo não é encontrar o integrador matematicamente mais preciso, mas o melhor compromisso para um jogo.

## Substepping

Pesquise quando dividir:

`dt → dt/N`

em vários substeps.

Considere:

- bolas muito rápidas;
    
- contatos rígidos;
    
- rigidez elevada;
    
- objetos muito leves;
    
- múltiplas colisões;
    
- aerodinâmica forte.
    

Compare:

- substeps globais;
    
- substeps apenas para certos corpos;
    
- substeps adaptativos;
    
- CCD.
    

Explique quando substepping é suficiente e quando CCD ainda é necessário.

## Contato rígido

Pesquise como `dt` afeta modelos como:

- mola linear;
    
- Hertz;
    
- Hunt–Crossley;
    
- Lankarani–Nikravesh.
    

Relacione estabilidade com:

- stiffness;
    
- effective mass;
    
- damping;
    
- frequência natural do contato.
    

Investigue regras práticas para escolher `dt` pequeno o suficiente em relação ao tempo de contato ou frequência natural.

## Contact duration

Como as pesquisas das bolas poderão fornecer duração de impacto, investigue como utilizar:

`contactTime`

para determinar se o timestep atual consegue resolver o impacto adequadamente.

Exemplo conceitual:

um contato de poucos milissegundos não pode ser representado corretamente por apenas um passo muito maior que sua duração.

Compare:

- resolver como impulso instantâneo;
    
- usar substeps;
    
- usar contato deformável.
    

## Solver iterations

Pesquise a relação entre:

- timestep;
    
- número de iterations;
    
- convergência;
    
- penetração;
    
- atrito;
    
- resting contacts.
    

Compare aumentar:

- frequência da física;
    
- substeps;
    
- solver iterations.
    

Explique que essas três opções não são equivalentes.

## Baumgarte e bias

Pesquise como estabilização de penetração depende de `dt`.

Inclua:

- Baumgarte stabilization;
    
- penetration slop;
    
- bias velocity;
    
- split impulse.
    

Mostre por que constantes escolhidas para 60 Hz podem se comportar diferente em 120 Hz se não forem formuladas considerando `dt`.

## Restituição

Pesquise como timestep e solver afetam COR medido numericamente.

Verifique problemas como:

- quique maior que o esperado;
    
- perda excessiva de energia;
    
- múltiplos impulsos sobre o mesmo impacto;
    
- restitution aplicado durante resting contact.
    

Explique como manter a resposta aproximadamente independente da frequência da física.

## Atrito

Pesquise dependência numérica de:

- friction impulse;
    
- stick/slip;
    
- transição para rolamento;
    
- torsional friction.
    

Determine como evitar resultados muito diferentes quando `dt` muda.

## Aerodinâmica

Pesquise integração de forças dependentes de velocidade, especialmente:

`F_drag ∝ v²`

e Magnus.

Considere bolas leves e rápidas.

Explique quando grandes forças aerodinâmicas podem exigir:

- timestep menor;
    
- limitador;
    
- substeps.
    

Evite clamps arbitrários que destruam conservação sem necessidade.

## Escala física

Pesquise influência da escala numérica.

Considere o uso de:

- metros;
    
- quilogramas;
    
- segundos;
    
- radians.
    

Explique problemas causados por representar uma bola real de poucos centímetros com unidades extremamente pequenas ou gigantes.

Defina uma faixa de escala recomendada para:

- posição;
    
- velocidade;
    
- massa;
    
- forças;
    
- torque.
    

## Floating point

Pesquise limitações de precisão em:

- posições muito distantes da origem;
    
- velocidades muito pequenas;
    
- diferenças grandes de massa;
    
- objetos extremamente pequenos;
    
- acumulação de erro.
    

Considere técnicas como:

- world origin rebasing;
    
- tolerâncias relativas;
    
- epsilon adequado à escala.
    

## Mass ratio

Pesquise estabilidade em colisões entre corpos com massas muito diferentes.

Exemplo:

`PingPongBall × BowlingBall`

Determine:

- limites práticos de mass ratio;
    
- impacto no solver;
    
- necessidade de mais iterations;
    
- aproximações aceitáveis para corpos praticamente imóveis.
    

## Energy drift

Investigue como medir:

- energia cinética linear;
    
- energia rotacional;
    
- energia potencial;
    
- energia total.
    

Crie testes sem dissipação para detectar:

- ganho artificial de energia;
    
- perda numérica excessiva.
    

Depois diferencie essa perda de:

- COR;
    
- damping;
    
- drag;
    
- rolling resistance.
    

## Sleeping

Pesquise critérios robustos para colocar corpos em repouso.

Inclua:

- linear velocity threshold;
    
- angular velocity threshold;
    
- tempo mínimo abaixo do threshold;
    
- wake conditions.
    

Evite sleeping prematuro durante:

- rolamento lento;
    
- pequenas colisões;
    
- superfícies inclinadas.
    

## Determinismo

Pesquise como fixed timestep ajuda:

- replay;
    
- testes automatizados;
    
- multiplayer;
    
- depuração.
    

Investigue fontes de não determinismo:

- ordem dos contatos;
    
- threading;
    
- floating point;
    
- random noise;
    
- alterações no número de iterations.
    

Não é necessário garantir determinismo bit-a-bit entre todas as plataformas, mas indique níveis possíveis.

## Spiral of death

Pesquise o problema em que o jogo demora mais para simular a física do que o tempo real disponível.

Explique estratégias como:

- limite de physics steps por frame;
    
- clamp de frameTime;
    
- descarte controlado de tempo acumulado;
    
- degradação temporária de qualidade.
    

Não deixe o motor tentar recuperar infinitamente passos atrasados.

## Arquitetura mínima

Proponha algo como:

`PhysicsSettings`

- fixedDt;
    
- maxFrameTime;
    
- maxSubsteps;
    
- solverIterations;
    
- velocityIterations;
    
- positionIterations;
    
- sleepLinearThreshold;
    
- sleepAngularThreshold;
    
- sleepTime;
    
- penetrationSlop;
    
- maxCCDIterations.
    

E funções:

- `updatePhysics(frameTime)`;
    
- `stepPhysics(dt)`;
    
- `computeRequiredSubsteps()`;
    
- `integrateBodies()`;
    
- `solveContacts()`;
    
- `checkSleeping()`;
    
- `interpolateRenderState()`.
    

## Testes recomendados

Proponha testes automáticos para estabilidade:

1. bola em queda livre;
    
2. rebotes sucessivos;
    
3. bola em repouso no chão;
    
4. rolamento até parar;
    
5. bola descendo rampa;
    
6. duas bolas colidindo;
    
7. bola rápida contra parede;
    
8. bola leve sob forte drag;
    
9. spin prolongado;
    
10. contato rígido com alta stiffness.
    

Execute conceitualmente os mesmos testes com diferentes `dt` e compare resultados.

## Resultado esperado

Compare pelo menos três configurações:

**Baixo custo**

- timestep moderado;
    
- poucas iterations;
    
- CCD seletivo.
    

**Equilibrado**

- fixed timestep;
    
- substeps seletivos;
    
- iterations suficientes para contatos estáveis.
    

**Alta precisão**

- timestep menor;
    
- mais substeps;
    
- maior número de iterations.
    

Recomende uma configuração inicial para um jogo indie centrado em bolas e explique quais parâmetros devem ser ajustáveis.

Separe claramente:

- **ERRO DE INTEGRAÇÃO**;
    
- **ERRO DO SOLVER**;
    
- **ERRO DE COLISÃO**;
    
- **INSTABILIDADE DE CONTATO**;
    
- **APROXIMAÇÃO PARA JOGO**.
    

O objetivo final é obter uma simulação em que alterações razoáveis no FPS gráfico não mudem o comportamento físico, evitando explosões numéricas, tunneling, jitter e ganho artificial de energia.