# Timestep, estabilidade numérica e integração para um motor de física de bolas

Pesquisando documentação de **Box2D, PhysX, Bullet e MuJoCo**, além de referências de integração numérica e trabalhos sobre timestep crítico em contatos Hertzianos/DEM, a arquitetura mais defensável para o seu jogo é:

> **fixed timestep + semi-implicit Euler + contatos por impulso como padrão + CCD seletivo + substeps seletivos quando houver uma escala temporal física realmente menor que o `fixedDt`.**

Para o seu caso, eu começaria em **120 Hz (`fixedDt = 1/120 s ≈ 8,33 ms`)**, não porque 120 Hz seja uma constante universal, mas porque você terá simultaneamente bolas pequenas, bolas leves, spin alto, velocidades esportivas e objetos pesados. Mesmo assim, **120 Hz não substitui CCD nem consegue resolver diretamente impactos que duram 2–5 ms**. Nesses casos você escolhe conscientemente entre impulso instantâneo ou substeps de contato.

Box2D recomenda timestep fixo e observa que 60 Hz normalmente dá boa qualidade, enquanto seu solver atual usa substeps para aumentar a resolução. Bullet também implementa internamente acumulação + `fixedTimeStep` e limita o número de passos para evitar uma espiral de atraso. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.cpp?utm_source=chatgpt.com)

---

# 1. Fixed timestep

A arquitetura clássica é exatamente esta:

```
accumulator += frameTime

while accumulator >= fixedDt:
    simulate(fixedDt)
    accumulator -= fixedDt
```

O artigo clássico de Glenn Fiedler, **Fix Your Timestep!**, descreve essa arquitetura e também a interpolação gráfica do estado físico. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/?utm_source=chatgpt.com)

Uma implementação adequada fica aproximadamente:

```
function updatePhysics(frameTime: number) {
    frameTime = Math.min(frameTime, settings.maxFrameTime);

    accumulator += frameTime;

    let steps = 0;

    while (
        accumulator >= settings.fixedDt &&
        steps < settings.maxPhysicsStepsPerFrame
    ) {
        previousPhysicsState = currentPhysicsState;

        stepPhysics(settings.fixedDt);

        accumulator -= settings.fixedDt;
        steps++;
    }

    // política explícita contra backlog infinito
    if (steps === settings.maxPhysicsStepsPerFrame) {
        accumulator = Math.min(accumulator, settings.fixedDt);
    }

    const alpha = accumulator / settings.fixedDt;

    interpolateRenderState(
        previousPhysicsState,
        currentPhysicsState,
        alpha
    );
}
```

## Variable timestep

```
simulate(frameTime)
```

é a alternativa mais simples, mas produz um problema fundamental: **a física passa a receber equações discretizadas diferentes quando o FPS muda**.

Se em um frame:

```
dt = 8 ms
```

e em outro:

```
dt = 25 ms
```

mudam simultaneamente:

- erro de integração;
- distância percorrida entre testes de colisão;
- erro de penetração;
- resposta de molas;
- damping;
- convergência do solver;
- comportamento do atrito;
- aproximação do drag;
- resposta rotacional.

Isso também piora replay e determinismo. A documentação do PhysX associa determinismo a uma sequência consistente de chamadas e a um esquema de time-stepping consistente. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.7.0/docs/Simulation.html?utm_source=chatgpt.com)

## Timestep limitado

Uma solução intermediária é:

```
dt = min(frameTime, maxDt)
```

ou quebrar:

```
35 ms
```

em:

```
16.7 + 16.7 + 1.6 ms
```

Isso impede passos absurdamente grandes, mas o último timestep continua variável.

É melhor que um `dt` totalmente livre, mas pior que consumir o tempo através de passos fixos.

## Accumulator

O accumulator desacopla:

```
FPS gráfico
```

de:

```
frequência física
```

Assim você pode ter:

```
render = 73 FPS
physics = 120 Hz
```

sem transformar `73 FPS` em parâmetro físico.

---

# 2. Interpolação gráfica

Depois dos passos físicos haverá geralmente:

```
0 <= accumulator < fixedDt
```

Defina:

\[ \alpha = \frac{accumulator}{fixedDt} \]

e renderize:

\[ x_{render} = (1-\alpha)x_{previous} + \alpha x_{current} \]

Para orientação 3D, use **quaternion slerp** ou nlerp normalizado em vez de interpolar diretamente os quatro componentes sem normalização.

Essa interpolação é apenas visual:

```
PhysicsState ≠ RenderState
```

A física continua perfeitamente fixa. É exatamente a abordagem apresentada por Fiedler. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/?utm_source=chatgpt.com)

---

# 3. 30, 60, 120 ou 240 Hz?

Os passos correspondentes são:

|Frequência|`dt`|característica|
|---|---|---|
|30 Hz|33,33 ms|barato, grosseiro|
|60 Hz|16,67 ms|padrão tradicional de jogos|
|120 Hz|8,33 ms|bom compromisso para bolas|
|240 Hz|4,17 ms|melhor resolução, custo elevado|

Box2D afirma que passos de 1/30 s ou menores são normalmente recomendáveis e que 1/60 s geralmente fornece simulação de alta qualidade; seu solver também recomenda substeps adicionais quando mais precisão é necessária. Isso não significa que 60 Hz seja suficiente para qualquer impacto. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

Veja um exemplo importante.

Uma bola a:

\[ v=30\,m/s \]

percorre aproximadamente:

|Física|distância por passo|
|---|---|
|30 Hz|1,00 m|
|60 Hz|0,50 m|
|120 Hz|0,25 m|
|240 Hz|0,125 m|

Uma bola de ping-pong tem escala de centímetros.

Portanto:

> Nem **240 Hz** elimina automaticamente tunneling.

Esse é problema de **detecção de colisão**, não apenas de integração.

---

# 4. Como escolher `dt` fisicamente

Não escolha somente:

```
60 ou 120 porque jogos usam isso
```

Olhe para as **menores escalas temporais e espaciais relevantes**.

Eu usaria quatro testes.

## Critério A — deslocamento

Calcule:

\[ d_{step}=v_{rel}dt \]

Compare com uma escala:

\[ L_{critical} \]

por exemplo:

```
raio da bola
espessura do obstáculo
contact offset
menor detalhe colisível
```

Um indicador útil:

\[ C_{motion} = \frac{v_{rel}dt}{L_{critical}} \]

Se:

```
Cmotion << 1
```

a discretização espacial está tranquila.

Se:

```
Cmotion ≈ 1
```

merece substep/CCD.

Se:

```
Cmotion > 1
```

CCD provavelmente é necessário.

Não é uma lei física, mas é um excelente critério de engenharia.

---

# 5. Semi-implicit Euler

Para movimento linear:

\[ a_n=\frac{F_n}{m} \]

primeiro:

\[ v_{n+1}=v_n+a_n\Delta t \]

depois:

\[ x_{n+1}=x_n+v_{n+1}\Delta t \]

Isso é **semi-implicit Euler**, também chamado **symplectic Euler**.

MuJoCo descreve exatamente essa formulação e observa que ela é padrão em simulação física; o explicit Euler não é sequer oferecido pelo MuJoCo como integrador de produção. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

## Euler explícito

Faria:

\[ x_{n+1}=x_n+v_n\Delta t \]

antes da nova velocidade.

Em sistemas oscilatórios, como:

```
massa + mola
```

o Euler explícito tende a adicionar energia e pode divergir.

## Symplectic Euler

Ainda é apenas de primeira ordem, mas possui propriedades muito melhores em sistemas mecânicos conservativos.

Integradores simpléticos não mantêm necessariamente a energia exatamente constante a cada passo; a energia tende a apresentar **erro limitado/oscilatório** em muitos problemas Hamiltonianos, em vez do crescimento sistemático típico do Euler explícito. A literatura de Hairer, Lubich e Wanner é a referência clássica para essa classe de métodos. [Springer Nature](https://link.springer.com/book/10.1007/978-3-662-05018-7?utm_source=chatgpt.com)

---

# 6. Caso gravidade

Com:

\[ a=g \]

constante:

```
v += g * dt
x += v * dt
```

a velocidade nos instantes discretos é extremamente bem comportada.

A posição, porém, ainda tem erro de discretização de primeira ordem.

Diminuir:

```
dt
```

faz a trajetória convergir para a solução analítica.

Para jogos, isso normalmente é mais que suficiente.

---

# 7. Movimento rotacional

Para uma bola esférica com inércia isotrópica:

\[ I = k_I mR^2 \]

fica muito mais simples que um corpo geral.

Podemos usar:

\[ \omega_{n+1} = \omega_n + I^{-1}\tau\,dt \]

e então integrar a orientação.

Para quaternion:

\[ \dot q= \frac12\Omega(\omega)q \]

seguido de normalização.

Para uma esfera perfeitamente isotrópica:

\[ \omega\times I\omega = 0 \]

porque:

\[ I\omega \]

é paralelo a \(\omega\).

Isso torna bolas particularmente agradáveis de integrar.

Para bolas em que orientação influencia:

- costuras;
- painéis;
- covinhas;
- eixo de bowling;
- aerodinâmica anisotrópica;

a orientação precisa continuar sendo integrada mesmo que a geometria de colisão seja uma esfera.

---

# 8. Semi-implicit Euler × Verlet × RK4

|Método|custo|ordem|pontos fortes|problemas|
|---|---|---|---|---|
|Euler explícito|1×|1|simples|péssimo para osciladores|
|Semi-implicit Euler|1×|1|barato, robusto, excelente para jogos|erro de primeira ordem|
|Verlet|~1×|2|excelente em sistemas conservativos|velocidades/impulsos menos naturais|
|RK4|~4×|4|excelente para ODE suave|caro; contato destrói boa parte da vantagem|

MuJoCo observa algo importante: em sistemas quase conservativos, RK4 pode ser excelente; porém com forças fortemente dependentes da velocidade, um integrador de primeira ordem implicitamente tratado pode ser **mais estável que RK4**. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

Isso é especialmente relevante para:

```
drag
damping
contato viscoso
```

### Para seu motor

Eu ficaria com:

```
semi-implicit Euler
```

e gastaria o orçamento computacional restante em:

```
CCD
substeps
solver
contatos
```

em vez de gastar 4 avaliações de força com RK4.

---

# 9. Erro de integração

**ERRO DE INTEGRAÇÃO** é a diferença causada por aproximar:

\[ \frac{dx}{dt} \]

por passos discretos.

Exemplos:

- trajetória de queda ligeiramente errada;
- drag integrado grosseiramente;
- orientação acumulando erro;
- mola ganhando/perdendo energia.

Aumentar solver iterations **não corrige isso**.

A solução normalmente é:

```
menor dt
integrador melhor
integração analítica de uma força específica
```

---

# 10. Erro do solver

**ERRO DO SOLVER** aparece porque contatos e constraints são resolvidos iterativamente.

Exemplo:

```
10 corpos empilhados
```

PGS executa:

```
constraint 1
constraint 2
...
constraint N

repete
```

Poucas iterations deixam a solução sem convergir completamente.

Sintomas:

- stack afundando;
- friction incorreta;
- joints moles;
- resting contact instável.

PhysX documenta explicitamente que mais iterations aumentam a precisão do constraint solver. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

---

# 11. Erro de colisão

**ERRO DE COLISÃO** é diferente dos dois anteriores.

Exemplo:

```
bola atravessa parede
```

porque a colisão não foi observada entre:

```
x(t)
```

e:

```
x(t+dt)
```

Nem:

```
100 solver iterations
```

resolve uma colisão que nunca foi detectada.

A solução é:

```
CCD
sweep
TOI
speculative contact
ou mais substeps
```

---

# 12. Instabilidade de contato

**INSTABILIDADE DE CONTATO** ocorre quando o modelo possui uma frequência natural muito maior que a capacidade temporal do integrador.

Imagine:

\[ F=k\delta \]

Para duas massas:

\[ m_{eff} = \frac{m_1m_2}{m_1+m_2} \]

ou:

\[ \frac1{m_{eff}} = \frac1{m_1}+\frac1{m_2} \]

A frequência natural é aproximadamente:

\[ \omega_n = \sqrt{\frac{k}{m_{eff}}} \]

e:

\[ f_n=\frac{\omega_n}{2\pi} \]

Quanto maior:

```
stiffness
```

ou menor:

```
effectiveMass
```

mais rápida é a dinâmica do contato.

Trabalhos sobre timestep crítico em DEM mostram precisamente essa dependência básica:

\[ dt_{crit}\propto\sqrt{\frac{m}{k}} \]

para contatos lineares. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/nme.6568?utm_source=chatgpt.com)

---

# 13. Limite matemático do symplectic Euler

Para o oscilador simples:

\[ \ddot x+\omega^2x=0 \]

o symplectic Euler possui limite de estabilidade associado a aproximadamente:

\[ \omega dt < 2 \]

Isso é **limite de estabilidade**, não critério de boa precisão.

Trabalhar perto de:

\[ \omega dt=2 \]

seria péssimo para um motor de jogo.

Como regra prática de engenharia, para algo cuja forma temporal realmente importa eu miraria algo mais conservador, por exemplo:

\[ \omega dt \lesssim 0.2\text{–}0.5 \]

dependendo da dissipação e do erro aceitável.

Esse segundo intervalo é uma **heurística de projeto**, não uma constante universal.

---

# 14. Hertz

Para Hertz:

\[ F=K\delta^{3/2} \]

não existe uma constante `k` linear.

Use a **rigidez tangente**:

\[ k_t = \frac{dF}{d\delta} \]

portanto:

\[ k_t = \frac32K\sqrt{\delta} \]

e estime:

\[ \omega_{contact} \approx \sqrt{\frac{k_t}{m_{eff}}} \]

no maior nível de deformação esperado.

Isso mostra um detalhe importante:

> Um contato Hertziano fica numericamente mais rígido conforme a deformação aumenta.

O trabalho de Burns, Piiroinen e Hanley é especificamente dedicado a timestep crítico para contatos Hertz-Mindlin e mostra que velocidade de impacto e damping também entram no problema. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/nme.6056?utm_source=chatgpt.com)

---

# 15. Hunt–Crossley

Uma forma geral é:

\[ F = K\delta^n + D(\delta)\dot\delta \]

ou equivalentemente alguma variante:

\[ F = K\delta^n(1+\alpha\dot\delta) \]

Temos simultaneamente:

```
rigidez não linear
+
força dependente da velocidade
```

Logo há duas fontes de exigência temporal.

MuJoCo chama atenção exatamente para o segundo problema: grandes forças dependentes da velocidade podem tornar integração explícita instável. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

---

# 16. Lankarani–Nikravesh

O modelo Lankarani–Nikravesh também combina Hertz com dissipação durante a duração finita do contato, frequentemente numa forma equivalente a:

\[ F_N = K\delta^n \left[ 1+ C\frac{\dot\delta}{\dot\delta^-} \right] \]

com parâmetros dependentes de COR e velocidade inicial de impacto. [MDPI](https://www.mdpi.com/2076-0825/12/2/89?utm_source=chatgpt.com)

Numericamente isso significa:

> Hertz, Hunt–Crossley e Lankarani–Nikravesh **não podem ser tratados apenas como uma fórmula de força qualquer em 60 Hz**.

Se a dinâmica do contato ocorre em milissegundos, o integrador precisa enxergar esses milissegundos.

---

# 17. Contact duration como critério

Esse dado que você está pesquisando para cada bola é extremamente útil.

Defina:

\[ N_c = \frac{contactTime}{dt_{effective}} \]

onde:

```
dtEffective = fixedDt / substeps
```

Por exemplo:

```
contactTime = 5 ms
physics = 120 Hz
dt = 8.33 ms
```

temos:

\[ N_c < 1 \]

Ou seja:

> O impacto inteiro começa e termina dentro de um único timestep.

Você **não está resolvendo uma força deformável** de 5 ms nesse caso.

Está apenas aproximando alguma consequência dela.

---

# 18. Quantas amostras do contato?

Não há um número universal.

Eu separaria assim como regra prática:

|`contactTime / dt`|interpretação|
|---|---|
|< 1|contato não resolvido|
|1–2|extremamente grosseiro|
|4|representação mínima|
|8–12|boa resolução para jogo|
|20+|análise da curva de força|

Esses valores são uma **heurística de engenharia**.

Catto aborda problema parecido através da frequência de soft constraints e observa que a frequência do sistema deve permanecer abaixo do limite temporal permitido pela amostragem; por exemplo, apresenta 30 Hz como limite superior típico para uma simulação de 60 Hz. [Box2D](https://box2d.org/posts/2024/02/solver2d/?utm_source=chatgpt.com)

---

# 19. Impulso versus contato deformável

Isso cria uma decisão importante para seu motor.

## Modelo por impulso

Você não tenta simular:

```
0 ms
1 ms
2 ms
3 ms
4 ms
5 ms
```

O impacto é:

\[ J = \int F\,dt \]

e ocorre numericamente como uma mudança instantânea:

\[ v^+ = v^-+M^{-1}J \]

Nesse caso, **não é necessário resolver `contactTime` diretamente**.

É ideal para jogo.

## Modelo deformável

Se quiser representar:

- compressão;
- força máxima;
- duração;
- histerese;

precisa de:

\[ dt_{contact} \ll contactTime \]

O custo sobe brutalmente.

### Para seu jogo

Eu faria:

```
colisão normal padrão → impulso + COR
```

e reservaria:

```
Hertz / Hunt–Crossley
```

para situações especiais.

---

# 20. Substepping

Se:

\[ dt=8.33ms \]

e:

```
N = 4
```

então:

\[ dt_{sub}=2.08ms \]

O Box2D moderno recomenda normalmente quatro substeps e menciona explicitamente que eles melhoram a precisão de contatos e joints. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

PhysX TGS emprega uma ideia muito semelhante: as position iterations funcionam temporalmente como substeps, integrando posições entre soluções de constraints. A documentação destaca melhor tratamento de efeitos de alta frequência e de altos mass ratios. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

---

# 21. Global versus seletivo

## Substep global

```
todos os corpos:
    dt / N
```

Vantagens:

- simples;
- determinístico;
- todas as interações sincronizadas.

Problema:

```
custo × N
```

## Substep por corpo

Mais barato, mas perigoso:

```
bola A = 4 passos
bola B = 1 passo
```

e elas colidem entre si.

Quem está em qual instante?

Para um motor próprio, eu evitaria substepping arbitrário **por corpo isolado**.

Melhor:

> faça substepping por **island de interação**.

Se A está em contato/risco de contato com B:

```
A + B
```

entram no mesmo regime temporal.

---

# 22. Adaptive substepping

Você pode calcular:

```
N = computeRequiredSubsteps(bodyOrIsland)
```

a partir de vários critérios:

\[ N= \max( N_{motion}, N_{contact}, N_{aero}, N_{rotation} ) \]

e quantizar:

```
1
2
4
8
```

em vez de permitir:

```
3
5
7
11...
```

Isso simplifica:

- sincronização;
- determinismo;
- profiling;
- testes.

---

# 23. Quando CCD continua necessário

Imagine:

```
ball speed = 80 m/s
substep = 2 ms
```

ela ainda percorre:

\[ 0.16m \]

por substep.

Uma parede de:

```
2 cm
```

ainda pode desaparecer entre estados discretos.

Portanto:

> **Substepping reduz tunneling. Não garante ausência de tunneling.**

CCD pergunta:

```
houve uma colisão ao longo da trajetória?
```

Substepping pergunta:

```
vamos amostrar a trajetória mais vezes?
```

São problemas relacionados, mas diferentes.

---

# 24. Solver iterations ≠ substeps

Essa diferença é central.

Considere:

```
dt = 16 ms
10 solver iterations
```

O solver pode resolver dez vezes os mesmos constraints aproximadamente no mesmo instante.

Compare com:

```
10 passos de 1.6 ms
1 iteration
```

Nesse segundo caso, você atualiza:

- posição;
- velocidade;
- geometria;
- contatos;
- forças;

a cada pequeno intervalo.

PhysX recomenda explicitamente experimentar passos temporais menores em vez de simplesmente aumentar iterations; sua documentação dá justamente a comparação entre `N` iterations em um timestep e `N` chamadas com `dt/N`. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.1.1/docs/BestPractices.html?utm_source=chatgpt.com)

---

# 25. Mais iterations serve para quê?

Principalmente:

```
convergência dos constraints
```

Logo ajuda:

- resting contacts;
- stacks;
- friction;
- joints;
- múltiplos contatos simultâneos;
- grandes mass ratios.

Mas não melhora diretamente:

```
trajetória sob drag
```

nem:

```
momento exato da colisão
```

nem:

```
amostragem de um contato de 2 ms.
```

---

# 26. Baumgarte stabilization

Na forma clássica aparece algo parecido com:

\[ v_{bias} = \frac{\beta}{dt}C \]

onde `C` representa erro de constraint/penetração.

Catto mostra uma implementação típica:

\[ v_n + 0.2\frac{separation}{dt} \]

dentro da solução do impulso. Ele também ressalta que Baumgarte é barato, mas pode gerar energia e jitter se mal ajustado. [Box2D](https://box2d.org/posts/2024/02/solver2d/?utm_source=chatgpt.com)

Aqui está um detalhe importante.

Se:

```
beta = 0.2
```

significa aproximadamente:

```
corrigir 20% do erro por timestep
```

então:

```
60 passos/s
```

e:

```
120 passos/s
```

não representam a mesma taxa de correção por segundo.

---

# 27. Baumgarte independente de frequência

Uma forma mais consistente é especificar uma constante temporal:

\[ \tau \]

e calcular:

\[ \beta(dt) = 1-e^{-dt/\tau} \]

depois:

\[ v_{bias} = \frac{\beta(dt)}{dt}C \]

Agora mudar de:

```
60 → 120 Hz
```

preserva aproximadamente a taxa de correção no tempo real.

Outra alternativa melhor é parametrizar o soft contact através de:

```
frequencyHz
dampingRatio
```

como faz a formulação moderna discutida por Catto. [Box2D](https://box2d.org/posts/2024/02/solver2d/?utm_source=chatgpt.com)

---

# 28. Penetration slop

Não tente corrigir:

```
0.0000000001 m
```

de penetração.

Floating point + contact generation garantem pequenos erros.

Use:

\[ penetrationCorrected= \max(penetration-slop,0) \]

`slop` deve estar em **metros**, ligado à escala física, e não em:

```
pixels
frames
```

Para bolas de centímetros a dezenas de centímetros, eu começaria testando algo da ordem de:

```
0.1–1 mm
```

ou uma fração pequena do menor raio.

Isso é ajuste de motor, não constante física.

---

# 29. Split impulse

Uma das melhores ideias para evitar energia artificial é separar:

```
velocidade física
```

da:

```
correção geométrica de penetração.
```

PhysX documenta sua estratégia de split impulse: position iterations incluem bias geométrico, enquanto velocity iterations resolvem o erro de velocidade sem carregar esse bias da mesma maneira. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

Conceitualmente:

```
physicalVelocity
```

não deve receber toda a energia usada apenas para:

```
desgrudar dois objetos interpenetrados.
```

---

# 30. Restituição e timestep

COR ideal:

\[ e = -\frac{v_{separation}}{v_{approach}} \]

O impulso deve ser calculado a partir da velocidade normal **pré-impacto**.

Um bom solver guarda algo como:

```
preImpactNormalVelocity
```

e calcula o alvo:

\[ v_n^{target} = -e\,v_n^{-} \]

PhysX também formula restitution a partir da velocidade de impacto inicial e aplica um `bounceThreshold`; abaixo desse threshold, o contato é tratado sem bounce. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/Joints.html?utm_source=chatgpt.com)

---

# 31. Restitution threshold

Isso é essencial para resting contacts.

Sem ele uma bola quase parada poderia fazer:

```
-0.001 m/s
→
+0.0008 m/s
→
-...
```

indefinidamente.

Box2D usa um restitution threshold e recomenda não fazê-lo excessivamente pequeno, inclusive porque isso prejudica sleeping. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/box2d.h?utm_source=chatgpt.com)

Use uma unidade física:

```
m/s
```

não:

```
metros por frame.
```

---

# 32. Evitar COR dependente do timestep

Para manter aproximadamente o mesmo quique em 60, 120 e 240 Hz:

1. capture a velocidade normal no início do impacto;
2. calcule restitution a partir dela;
3. não recalcule o alvo de restitution a cada iteration usando a velocidade já alterada;
4. não reaplique restitution em resting contact;
5. use threshold em m/s;
6. mantenha penetration correction separada;
7. teste a altura do primeiro e dos rebotes seguintes.

Box2D admite que restitution com múltiplos contatos é aproximada devido ao solver sequencial. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

---

# 33. Atrito

O modelo Coulomb por impulso fica:

\[ |J_t|\le\mu J_n \]

O solver calcula a velocidade tangencial relativa no contato e acumula:

\[ J_t \]

clampando o total dentro do cone/disco de atrito.

A implementação deve usar:

```
accumulated tangential impulse
```

e não aplicar:

```
μ * alguma constante
```

uma vez por frame.

PhysX também implementa friction através de constraints e friction anchors; TGS processa friction em todas as iterations, enquanto PGS normalmente a processa apenas em parte delas. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

---

# 34. Stick/slip independente de FPS

Critérios de transição devem usar:

\[ |v_t| \]

em:

```
m/s
```

e limites de Coulomb em impulso.

Evite lógica:

```
if (tangentialDistanceThisFrame < 0.01)
    stick = true;
```

porque:

\[ distance/frame = velocity \times dt \]

e mudaria com a frequência.

---

# 35. Rolling resistance

Mesma regra.

Evite:

```
omega *= 0.99;
```

a cada physics step.

A 60 Hz:

\[ 0.99^{60} \]

e a 120 Hz:

\[ 0.99^{120} \]

produzem decaimentos completamente diferentes por segundo.

Use:

\[ \omega(t+\Delta t) = \omega(t)e^{-\lambda\Delta t} \]

ou torque físico:

\[ \tau_{rr} \]

e integre:

\[ \Delta\omega = I^{-1}\tau_{rr}\Delta t \]

---

# 36. Aerodinâmica

Para drag:

\[ F_D = -\frac12\rho C_D A |v_{rel}|v_{rel} \]

Defina:

\[ k_D= \frac12\rho C_DA \]

então:

\[ a_D = -\frac{k_D}{m} |v|v \]

A escala temporal característica é aproximadamente:

\[ \tau_D = \frac{|v|}{|a_D|} = \frac{m}{k_D|v|} \]

Isso é extremamente útil.

Se:

\[ dt \ll \tau_D \]

a integração explícita funciona bem.

Se:

\[ dt \sim \tau_D \]

a velocidade muda enormemente em um único passo.

Esse risco aumenta com:

- massa pequena;
- área grande;
- velocidade alta;
- `CD` alto.

Ou seja:

> **Ping-pong é exatamente o caso difícil.**

MuJoCo chama grandes forças dependentes da velocidade de uma das situações em que tratamento implícito aumenta muito a estabilidade. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

---

# 37. Em vez de clamp arbitrário no drag

Existe uma opção muito melhor.

Para drag quadrático puro:

\[ \dot v=-kv|v| \]

a magnitude possui solução analítica:

\[ v(t+\Delta t) = \frac{v(t)} {1+k|v(t)|\Delta t} \]

para fluxo unidirecional sem outras forças mudando a direção durante o intervalo.

Você pode usar isso como:

```
drag integrator especializado
```

ou usar substeps quando drag + Magnus + gravidade estão todos ativos.

Muito melhor do que:

```
if (drag > maxDrag)
    drag = maxDrag;
```

---

# 38. Magnus

A força Magnus geralmente tem estrutura:

\[ F_M \propto v_{rel}^2 \]

ou:

\[ F_M \propto \omega\times v_{rel} \]

dependendo da parametrização.

Também podemos estimar:

\[ \tau_M \approx \frac{|v|}{|a_M|} \]

Se:

\[ dt/\tau_M \]

fica grande, a direção da velocidade tenta girar demais durante um único passo.

Nesse caso:

```
substep aerodinâmico
```

faz muito mais sentido que clamp.

---

# 39. Escala física

Para o seu motor eu usaria integralmente:

```
comprimento = metro
massa       = kg
tempo       = segundo
ângulo      = radiano
força       = newton
torque      = N·m
```

Box2D foi explicitamente calibrado ao redor de MKS; sua documentação recomenda trabalhar perto dessas escalas e alerta contra representar o mundo diretamente em pixels. [Box2D](https://box2d.org/posts/2011/12/pixels/?utm_source=chatgpt.com)

PhysX também usa um `PxTolerancesScale` para que thresholds internos acompanhem a escala típica do mundo. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.1.0/_build/physx/latest/class_px_tolerances_scale.html?utm_source=chatgpt.com)

---

# 40. Envelope numérico recomendado para o seu jogo

Isto não é clamp; é apenas uma faixa de projeto desejável:

|grandeza|ordem de grandeza útil|
|---|---|
|raio|`0.01 – 0.2 m`|
|posição local|`10^-3 – 10^3 m`|
|velocidade|`10^-3 – 10^2 m/s` normalmente|
|massa|`10^-3 – 10^1 kg`|
|força contínua|`10^-4 – 10^4 N`|
|contato deformável|pode ultrapassar `10^4–10^5 N`|
|torque|aproximadamente `10^-5 – 10^3 N·m`|
|angular speed|`10^-2 – 10^3 rad/s`|

O objetivo não é impedir valores fora disso.

É detectar:

```
alguma coisa saiu 12 ordens de grandeza?
```

e então investigar.

---

# 41. Floating point

Float de 32 bits possui precisão relativa limitada.

Quanto maior:

\[ |position| \]

maior a distância entre números representáveis.

Assim uma diferença de:

```
0.1 mm
```

que é fácil de representar perto da origem pode desaparecer quando você está muitos quilômetros distante dela.

PhysX oferece `shiftOrigin()` exatamente para deslocar a cena novamente para perto de zero em mundos grandes. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.2.1/docs/Simulation.html?utm_source=chatgpt.com)

Unreal adotou coordenadas maiores/double precision justamente para combater perda de precisão em grandes mundos. [Epic Games Developers](https://dev.epicgames.com/documentation/en-us/unreal-engine/large-world-coordinates-in-unreal-engine-5?utm_source=chatgpt.com)

---

# 42. Para seu jogo de bolas

Você provavelmente não precisa de um mundo de milhares de quilômetros.

Eu faria:

```
world position/global position → double, se necessário
physics local coordinates     → float ou double
```

e manteria a zona ativa perto de:

```
(0,0,0)
```

Para arenas esportivas e cenários estilo Besiege, isso elimina praticamente todo o problema.

---

# 43. Epsilon

Nunca crie um:

```
const EPSILON = 0.000001;
```

e use para tudo.

Use tolerâncias dependentes da grandeza:

```
positionEpsilon
velocityEpsilon
angularEpsilon
penetrationSlop
normalEpsilon
```

Comparações numéricas genéricas podem usar:

\[ |a-b| \le \epsilon_{abs} + \epsilon_{rel}\max(|a|,|b|) \]

---

# 44. Mass ratio

O caso:

```
PingPongBall × BowlingBall
```

é enorme.

Fisicamente isso não é um problema.

A fórmula exata de impulso normal usa:

\[ m_{eff} = \frac1{ m_1^{-1}+m_2^{-1} } \]

e funciona.

O problema surge principalmente em:

```
solvers iterativos
stacks
cadeias de constraints
resting contacts
```

PhysX alerta que mass ratios elevados prejudicam convergência em sistemas constrained; em joints, sua documentação recomenda evitar ratios acima de aproximadamente 10 quando possível. Isso é uma orientação para constraints iterativos, não uma proibição física de colisões entre massas com razão superior a 10. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/Joints.html?utm_source=chatgpt.com)

---

# 45. Ping-pong contra bowling não deve virar massa falsa

Não faria:

```
ping-pong = 0.1 kg
```

apenas para ajudar o solver.

Uma colisão isolada:

```
ping-pong ↔ bowling
```

deve preservar as massas verdadeiras.

Se o objeto pesado for realmente cenário imóvel:

```
static body
```

é perfeito.

Se ele precisa reagir:

```
dynamic
```

mantenha a massa.

Para casos ruins:

```
TGS/substeps
mais iterations
boa warm start
islands
```

antes de distorcer a física.

PhysX destaca TGS como melhor que PGS para high-mass-ratio systems. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

---

# 46. Energy drift

Calcule energia linear:

\[ E_{lin} = \frac12m|v|^2 \]

energia rotacional:

\[ E_{rot} = \frac12 \omega^T I\omega \]

Para esfera isotrópica:

\[ E_{rot} = \frac12I|\omega|^2 \]

energia potencial:

\[ E_p=mgh \]

e:

\[ E_{total} = E_{lin}+E_{rot}+E_p \]

---

# 47. Métrica de drift

Em um teste sem dissipação:

\[ error_E(t) = \frac{E(t)-E(0)} {\max(|E(0)|,E_{scale})} \]

Plote:

```
tempo × energia
```

para:

```
60 Hz
120 Hz
240 Hz
480 Hz de referência
```

Você quer ver:

```
convergência ao diminuir dt
```

e não:

```
energia crescendo sem limite.
```

---

# 48. Não misture dissipação física com erro numérico

Faça primeiro testes com:

```
COR = 1
friction = 0
drag = 0
damping = 0
rollingResistance = 0
```

Só depois habilite um de cada vez.

Assim você separa:

```
energia perdida pelo integrador
```

de:

```
energia perdida propositalmente.
```

---

# 49. Sleeping

Uma abordagem robusta usa simultaneamente:

\[ |v|<v_{sleep} \]\[ |\omega|<\omega_{sleep} \]

por:

\[ t>t_{sleep} \]

PhysX usa um mecanismo baseado em energia cinética normalizada pela massa mais um wake counter temporal. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.3.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

Box2D também possui sleep threshold configurável; sua configuração atual documenta um default de velocidade de repouso de ordem de centímetros por segundo. [GitHub](https://github.com/erincatto/box2d/blob/main/include/box2d/types.h?utm_source=chatgpt.com)

---

# 50. Para bolas, cuidado extra com sleeping

Uma bola pode ter:

```
v pequeno
```

mas:

```
ω significativo
```

ou vice-versa.

Por isso não use somente:

```
if (speed < threshold)
    sleep();
```

Cheque:

```
linear
angular
contatos
inclinação
forças
torques
```

---

# 51. Superfície inclinada

Antes de dormir, cheque se a gravidade possui componente tangencial significativa.

Se:

\[ g_t = g-(g\cdot n)n \]

não for suficientemente equilibrada pelo atrito estático, a bola deveria começar a mover.

Não durma apenas porque:

```
v ≈ 0
```

naquele instante.

---

# 52. Determinismo

Fixed timestep resolve uma enorme fonte de divergência, mas não todas.

Fontes restantes:

```
ordem dos contatos
ordem de iteração
multithreading
reduções paralelas
floating point
random
branching dependente de epsilon
número variável de solver iterations
adaptive substeps não determinísticos
```

PhysX oferece um bom exemplo de níveis de determinismo: na mesma plataforma/build, recriando a cena da mesma maneira e usando o mesmo time-stepping, consegue comportamento determinístico; diferenças de arquitetura/compilador/floating point podem destruir determinismo cross-platform. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.7.0/docs/Simulation.html?utm_source=chatgpt.com)

---

# 53. Níveis de determinismo para seu projeto

Eu separaria:

### Nível 1 — gameplay consistente

Mesmo input produz algo visualmente equivalente.

Fácil.

### Nível 2 — replay determinístico na mesma máquina/build

```
fixed dt
fixed iterations
stable contact ordering
seed fixo
deterministic substep choice
```

Perfeitamente viável.

### Nível 3 — bit-for-bit mesma plataforma/build

Bem mais trabalhoso.

### Nível 4 — bit-for-bit Windows/Linux/x86/ARM

Não vale o custo para seu jogo indie.

---

# 54. Adaptive substeps e determinismo

Se usar:

```
N = ceil(value)
```

perto de uma fronteira floating point:

```
3.9999999
4.0000001
```

duas máquinas podem escolher:

```
4
5
```

e divergir completamente.

Prefira thresholds discretos:

```
if criterion < T1: 1
else if criterion < T2: 2
else if criterion < T3: 4
else: 8
```

e mantenha esses cálculos simples.

---

# 55. Spiral of death

Suponha que simular:

```
16 ms físicos
```

leve:

```
25 ms de CPU.
```

A cada frame você fica:

```
9 ms mais atrasado.
```

No próximo frame precisa recuperar esses 9 ms, o que produz ainda mais trabalho.

Fiedler chama isso de **spiral of death** e recomenda manter margem computacional e limitar o trabalho de recuperação. [Gaffer On Games](https://gafferongames.com/post/fix_your_timestep/?utm_source=chatgpt.com)

Bullet também limita explicitamente `maxSubSteps` para evitar que a simulação fique presa tentando recuperar tempo indefinidamente. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.cpp?utm_source=chatgpt.com)

---

# 56. Proteções

Use:

```
maxFrameTime
maxPhysicsStepsPerFrame
maxSubsteps
maxCCDIterations
```

Por exemplo:

```
fixedDt = 1/120
maxFrameTime = 0.10 s
maxPhysicsStepsPerFrame = 8
```

Se o jogo congelou por:

```
500 ms
```

não tente executar:

```
60 passos físicos
```

antes de desenhar novamente.

---

# 57. O que fazer com tempo atrasado

Há três opções aceitáveis.

### A. descartar backlog

Mantém interatividade.

O tempo físico fica um pouco atrás durante hitch extremo.

### B. desacelerar temporariamente

Boa para simuladores.

### C. reduzir qualidade

Por exemplo:

```
substeps 4 → 2
iterations 8 → 6
```

temporariamente.

Para um jogo, eu priorizaria:

```
limite de passos
+
descarte controlado de backlog extremo.
```

Nunca:

```
while accumulator >= dt
    forever
```

sem teto.

---

# 58. Arquitetura sugerida

```
interface PhysicsSettings {
    fixedDt: number;

    maxFrameTime: number;
    maxPhysicsStepsPerFrame: number;

    maxSubsteps: number;

    velocityIterations: number;
    positionIterations: number;

    sleepLinearThreshold: number;
    sleepAngularThreshold: number;
    sleepTime: number;

    penetrationSlop: number;
    penetrationRecoveryTime: number;
    maxDepenetrationSpeed: number;

    restitutionVelocityThreshold: number;

    maxCCDIterations: number;

    enableCCD: boolean;
    enableSleeping: boolean;
}
```

Eu acrescentaria também:

```
interface AdaptivePhysicsSettings {
    maxTranslationFraction: number;
    maxRotationPerStep: number;

    minContactSamples: number;

    maxDragVelocityFraction: number;
    maxMagnusDirectionChange: number;
}
```

---

# 59. Pipeline mínimo

```
updatePhysics(frameTime)

    ↓

accumulator

    ↓

stepPhysics(fixedDt)

    ↓

broadPhase

    ↓

CCD / speculative detection

    ↓

computeRequiredSubsteps()

    ↓

for each substep:

    integrateExternalForces()

    detect/updateContacts()

    solveVelocityConstraints()

    integratePositions()

    solvePositionConstraints()

    updateContactCache()

    ↓

checkSleeping()

    ↓

interpolateRenderState()
```

Para TGS-like:

```
solve → integrate
solve → integrate
solve → integrate
```

em pequenos intervalos é ainda melhor.

---

# 60. `computeRequiredSubsteps()`

Uma primeira versão:

```
function computeRequiredSubsteps(body: Body, dt: number): number {
    let n = 1;

    const travel = length(body.velocity) * dt;
    const motionScale = body.radius * settings.maxTranslationFraction;

    n = Math.max(n, Math.ceil(travel / motionScale));

    if (body.contactTime) {
        const targetDt =
            body.contactTime /
            settings.minContactSamples;

        n = Math.max(
            n,
            Math.ceil(dt / targetDt)
        );
    }

    n = Math.max(
        n,
        computeAerodynamicSubsteps(body, dt)
    );

    return quantizePowerOfTwo(
        Math.min(n, settings.maxSubsteps)
    );
}
```

Mas atenção:

> deslocamento grande deveria muitas vezes ligar **CCD**, em vez de produzir 64 substeps.

---

# 61. Política melhor

```
fast movement
        ↓
CCD

stiff contact
        ↓
substep

strong drag/Magnus
        ↓
substep ou integração especial

solver not converging
        ↓
iterations

resting jitter
        ↓
solver/slop/bias/split impulse
```

Essa separação evita tentar resolver todo problema diminuindo `dt`.

---

# 62. Dez testes automáticos

Eu rodaria todos em:

```
30
60
120
240 Hz
```

e, para referência:

```
480 ou 960 Hz
```

quando o teste permitir.

|teste|métrica principal|sintoma de timestep grande|
|---|---|---|
|queda livre|posição/velocidade|erro de trajetória|
|rebotes|altura dos picos|COR aparente muda|
|repouso|jitter/penetração|energia residual|
|rolamento|distância até parar|damping dependente de Hz|
|rampa|aceleração|friction incorreta|
|2 bolas|momentum/COR|solver/contato|
|bola rápida × parede|colisão detectada|tunneling|
|bola leve + drag|curva `v(t)`|overshoot|
|spin|`ω(t)`|decay dependente de Hz|
|contato rígido|δ/F/energia|explosão numérica|

---

# 63. Teste 1 — queda livre

Sem colisão:

\[ x(t)=x_0+v_0t+\frac12gt^2 \]

Compare simulação com solução analítica.

Você espera:

```
erro(30 Hz)
>
erro(60 Hz)
>
erro(120 Hz)
>
erro(240 Hz)
```

Se aumentar solver iterations altera isso:

```
há alguma coisa errada
```

porque não há constraints.

---

# 64. Teste 2 — rebotes sucessivos

Teoricamente:

\[ v_{after}=e\,v_{before} \]

e aproximadamente:

\[ h_{n+1}=e^2h_n \]

quando outras perdas estão desligadas.

Compare o `e` medido:

\[ e_{numeric} = \frac{|v_{after}|} {|v_{before}|} \]

em várias frequências.

Se:

```
e60 = 0.72
e120 = 0.81
e240 = 0.88
```

para `e=0.9`, seu contato ainda depende demais do timestep.

---

# 65. Teste 3 — repouso

Uma bola parada no chão deve tender para:

```
v = 0
ω = 0
```

sem:

```
jitter
sinking
microbounces
energy growth
```

Teste:

```
solver iterations
penetration slop
bias
sleep
```

---

# 66. Teste 4 — rolamento

Inicialize:

\[ v=\omega R \]

com rolling resistance conhecida.

Compare:

```
tempo até parar
distância total
spin final
```

Se dobrar physics Hz corta pela metade a distância:

```
seu rolling decay está por frame.
```

---

# 67. Teste 5 — rampa

Excelente para testar:

```
static friction
slip
rolling
sleep
```

Varie gradualmente o ângulo.

A transição:

```
repouso → movimento
```

não deveria mudar muito entre 120 e 240 Hz.

---

# 68. Teste 6 — duas bolas

Desligue:

```
drag
friction
gravity
```

Meça:

\[ P=\sum mv \]

antes e depois.

Para colisão sem forças externas:

\[ P_{before}\approx P_{after} \]

Também teste:

```
igual massa
1:10
1:100
1:1000
```

---

# 69. Teste 7 — bola rápida contra parede

Esse é principalmente um teste de **COLISÃO**, não de solver.

Faça velocidades crescentes até:

```
v * dt > espessura da parede
```

Discrete deverá começar a falhar.

CCD deve continuar detectando.

Isso separa perfeitamente:

```
ERRO DE COLISÃO
```

de:

```
ERRO DO SOLVER.
```

---

# 70. Teste 8 — ping-pong com drag

Compare com uma solução de referência.

Observe:

```
v(t)
```

Se um passo faz a velocidade mudar:

```
30%
50%
100%
```

pela aerodinâmica, `dt` está muito grande.

Substep ou integração semi-analítica.

---

# 71. Teste 9 — spin prolongado

Sem torque:

\[ \omega(t)=constante \]

Com decay exponencial:

\[ \omega(t)=\omega_0e^{-\lambda t} \]

Compare diretamente com a expressão analítica.

É excelente para encontrar:

```
damping por frame.
```

---

# 72. Teste 10 — contato rígido

Use:

\[ F=k\delta \]

e vá aumentando `k`.

Você deverá encontrar uma fronteira onde:

```
stable → oscillatory → exploding
```

Repita para:

```
30
60
120
240 Hz
```

Você verá empiricamente a dependência:

\[ dt_{crit}\propto\sqrt{\frac{m}{k}} \]

observada na literatura de DEM. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/nme.6056?utm_source=chatgpt.com)

---

# 73. Três configurações

## Baixo custo

```
physicsHz: 60
fixedDt: 0.0166667

globalSubsteps: 1
selectiveSubsteps: 1-2

velocityIterations: 6
positionIterations: 2

CCD: fast balls only
maxCCDIterations: 2-3

contacts: impulse
```

Bom para:

```
muitas bolas
hardware modesto
impactos visualmente convincentes
```

Não tente resolver fisicamente contato de poucos milissegundos aqui.

---

# 74. Equilibrado — minha recomendação

```
physicsHz: 120
fixedDt: 0.0083333

globalSubsteps: 1
adaptiveIslandSubsteps: 1 / 2 / 4

velocityIterations: 8
positionIterations: 3

CCD: automatic/selective
maxCCDIterations: 4

contacts:
  default: impulse
  optional: compliant

sleepTime: ~0.5 s
```

O critério de substep considera:

```
contactTime
stiffness/effectiveMass
aerodynamics
angular change
```

Essa seria minha configuração inicial para o seu jogo.

---

# 75. Alta precisão

```
physicsHz: 240
fixedDt: 0.0041667

adaptiveIslandSubsteps: 1 / 2 / 4 / 8

velocityIterations: 12-16
positionIterations: 4-6

CCD: extensive
maxCCDIterations: 6-8

contacts:
  impulse
  compliant with temporal-resolution test
```

Isso já começa a entrar numa região cara para jogo.

Eu usaria principalmente para:

```
modo de validação
testes
comparação
slow motion
poucos objetos
```

---

# 76. Um problema importante com `contactTime`

Suponha:

```
120 Hz
dt = 8.33 ms
```

e uma bola com:

```
contactTime = 5 ms
```

Para apenas 4 amostras:

\[ dt_{contact}=1.25ms \]

Você precisa de aproximadamente:

```
7 microsteps
```

dentro de um timestep de 120 Hz.

Para 8 amostras:

\[ dt_{contact}=0.625ms \]

isso equivale a:

```
≈1600 Hz
```

localmente.

Esse cálculo mostra por que engines de jogos usam **impulse contact**.

É muito mais barato representar:

```
efeito integrado do impacto
```

que integrar literalmente toda a deformação.

---

# 77. Melhor arquitetura para suas `BallPhysics`

Eu colocaria em cada bola algo como:

```
interface BallNumericalHints {
    characteristicRadius: number;

    typicalContactTime?: number;

    maxRecommendedPenetration?: number;

    useCompliantContact: boolean;

    enableCCD: boolean;

    aerodynamicStiffnessHint?: number;
}
```

Mas esses valores **não determinam diretamente o timestep global**.

Eles alimentam:

```
CCD decision
substep decision
contact model decision
```

---

# 78. Classificação final dos problemas

## **ERRO DE INTEGRAÇÃO**

Causa:

```
dt grande / integrador
```

Sintomas:

- trajetória errada;
- energy drift;
- drag errado;
- rotação errada.

Corrige com:

```
menor dt
substeps
integrador adequado
integração analítica
```

---

## **ERRO DO SOLVER**

Causa:

```
constraint solver sem convergir
```

Sintomas:

- atrito incorreto;
- stacks ruins;
- resting contact;
- mass-ratio problem.

Corrige com:

```
iterations
warm starting
TGS/substeps
melhor conditioning
```

---

## **ERRO DE COLISÃO**

Causa:

```
objeto cruzou a geometria entre timesteps
```

Sintoma:

```
tunneling
```

Corrige com:

```
CCD
sweeps
TOI
speculative contact
```

---

## **INSTABILIDADE DE CONTATO**

Causa:

\[ dt \]

grande comparado com:

\[ \sqrt{\frac{m_{eff}}{k}} \]

ou:

```
contactTime.
```

Sintomas:

- explosões;
- força oscilante;
- penetração excessiva;
- ganho de energia.

Corrige com:

```
substeps
softening
implicit treatment
ou contato impulsivo
```

---

## **APROXIMAÇÃO PARA JOGO**

É quando você deliberadamente diz:

```
não vou resolver um impacto de 3 ms
```

e usa:

```
COR + impulse
```

para reproduzir:

```
velocidade pós-impacto
spin
friction impulse
```

sem representar toda a curva interna de força.

Isso não é erro.

É uma decisão de modelagem.

---

# 79. Fontes que eu colocaria na bibliografia do projeto

As mais importantes seriam:

**Glenn Fiedler — Fix Your Timestep!**: accumulator, fixed timestep, interpolation e spiral of death. [Fix Your Timestep!](https://gafferongames.com/post/fix_your_timestep/?utm_source=chatgpt.com)

**Box2D — Simulation documentation**: fixed timestep, substeps, contatos, restitution e implementação prática moderna. [GitHub](https://github.com/erincatto/box2d/blob/main/docs/simulation.md?utm_source=chatgpt.com)

**Erin Catto — Solver2D**: PGS, TGS, substepping, Baumgarte e soft constraints. [Solver2D article](https://box2d.org/posts/2024/02/solver2d/?utm_source=chatgpt.com)

**Solver2D reference implementation**: código experimental de vários solvers de rigid bodies. [GitHub](https://github.com/erincatto/solver2d?utm_source=chatgpt.com)

**NVIDIA PhysX — Rigid Body Dynamics / Simulation**: solver iterations, PGS/TGS, split impulse, friction, mass ratios, sleeping e determinismo. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/RigidBodyDynamics.html?utm_source=chatgpt.com)

**Bullet Physics — `stepSimulation`**: implementação real de fixed timestep, accumulator, substeps e proteção contra spiral of death. [GitHub](https://github.com/bulletphysics/bullet3/blob/master/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorld.cpp?utm_source=chatgpt.com)

**MuJoCo — Computation / Numerical Integration**: comparação clara entre explicit, semi-implicit, implicit Euler e RK4 e discussão de estabilidade com forças dependentes da velocidade. [MuJoCo numerical integration](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

**Burns, Piiroinen & Hanley — Critical time step for DEM simulations using a Hertzian contact model**: referência especialmente relevante para sua pesquisa de rigidez, effective mass e timestep. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/nme.6056?utm_source=chatgpt.com)

**Hairer, Lubich & Wanner — Geometric Numerical Integration**: referência matemática para integradores simpléticos e conservação estrutural. [DOI](https://doi.org/10.1007/3-540-30666-8?utm_source=chatgpt.com)

**Baraff & Witkin — Physically Based Modeling: Principles and Practice, SIGGRAPH 1997**: dinâmica, ODEs, métodos implícitos e rigid bodies. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/sigcourse/index.html?utm_source=chatgpt.com)

**Ian Millington — Game Physics Engine Development, 2nd ed.**: excelente ponte entre teoria e construção efetiva de um engine; inclui rigid bodies, collision resolution, resting contacts, friction, stability e optimization. [Elsevier Shop](https://shop.elsevier.com/books/game-physics-engine-development/millington/978-0-12-381976-5?utm_source=chatgpt.com)

**Christer Ericson — Real-Time Collision Detection**: referência clássica para robustez geométrica, tolerâncias e detecção de colisões em tempo real. [ScienceDirect](https://www.sciencedirect.com/book/9781558607323/real-time-collision-detection?utm_source=chatgpt.com)

---

# 80. Configuração inicial que eu usaria no seu motor

Se fosse começar a implementar o `BallPhysicsEngine` agora:

```
const PhysicsSettings = {
    fixedDt: 1 / 120,

    maxFrameTime: 0.10,
    maxPhysicsStepsPerFrame: 8,

    maxSubsteps: 4,

    velocityIterations: 8,
    positionIterations: 3,

    sleepLinearThreshold: 0.02,
    sleepAngularThreshold: 0.5,
    sleepTime: 0.5,

    restitutionVelocityThreshold: 0.5,

    maxCCDIterations: 4,

    enableCCD: true,
    enableSleeping: true,
};
```

Esses números são **pontos de partida de engenharia**, não propriedades universais.

Eu faria os parâmetros realmente importantes ajustáveis:

```
fixedDt
maxSubsteps
velocityIterations
positionIterations
restitutionVelocityThreshold
penetrationSlop
penetrationRecoveryTime
CCD threshold
sleep thresholds
sleepTime
```

E, principalmente, não colocaria:

```
stiffness física real da bola
```

diretamente num contato deformável global sem verificar primeiro:

\[ contactTime \]

e:

\[ \omega_{contact}dt. \]

## Minha dica

Para esse seu motor específico, eu dividiria a física em **três escalas temporais**:

```
120 Hz
↓
simulação normal

1/2/4 substeps
↓
contato, atrito e aerodinâmica difíceis

CCD / TOI
↓
eventos rápidos demais para depender de amostragem
```

E faria **impulse + COR** ser o contato principal. Os dados reais de `contactTime`, rigidez e Hunt–Crossley que você está coletando ainda terão grande valor: eles podem determinar quando um impacto precisa de tratamento especial e podem calibrar o resultado macroscópico, sem obrigar o jogo inteiro a rodar a 1–5 kHz. Isso tende a dar o melhor equilíbrio entre física convincente, estabilidade e custo para um indie centrado em bolas.