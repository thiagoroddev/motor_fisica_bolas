Sim. Com o esquema que você montou, já temos **dados específicos de cada bola**. O próximo passo é pesquisar a parte que **não pertence a nenhuma bola**, mas ao mundo físico do jogo.

Eu separaria assim:

> **Motor geral = leis e algoritmos universais**  
> **`BasketballPhysics`, `BaseballPhysics`, etc. = parâmetros que alimentam essas leis**

Ou seja, o motor sabe calcular colisão, atrito, rotação, drag etc. A bola só diz _quanto_ de COR, massa, rigidez, `CD`, `CL` etc. deve ser usado.

## O que vale pesquisar

|Área do motor|O que você precisa descobrir|Importância|
|---|---|---|
|Integração|atualizar posição, velocidade e rotação no tempo|🔴 essencial|
|Corpo rígido|massa, centro de massa, tensor de inércia, torque|🔴 essencial|
|Colisão normal|impulso, COR, penetração, contato|🔴 essencial|
|Contato deformável|rigidez + amortecimento|🔴 essencial|
|Atrito|estático, cinético, stick/slip|🔴 essencial|
|Colisão oblíqua|atrito + alteração de spin|🔴 essencial|
|Rolamento|rolling resistance e transição slide→roll|🔴 essencial|
|Aerodinâmica|drag, Magnus, vento|🔴 essencial para bolas|
|Materiais|madeira, concreto, grama, areia etc.|🔴 essencial|
|CCD|bolas muito rápidas atravessarem objetos|🟠 importante|
|Múltiplos contatos|bola contra várias coisas simultaneamente|🟠 importante|
|Solver|estabilidade e solução dos contatos|🟠 importante|
|Deformação visual|squash sem simular FEM|🟡 opcional|
|Temperatura/umidade|modificadores de parâmetros|🟢 depois|
|CFD/FEM|simulação científica detalhada|❌ desnecessário|

### 1. Dinâmica de corpo rígido

Pesquise primeiro a base:

- `F = ma`;
- integração de posição e velocidade;
- torque;
- velocidade angular;
- orientação por quaternion;
- momento/tensor de inércia;
- transformação do tensor entre espaço local e mundo;
- conservação de momento linear e angular.

Isso precisa funcionar para **qualquer objeto**, não só bolas.

Para uma esfera homogênea você pode ter um momento de inércia simples, mas seu motor deveria aceitar um **tensor de inércia genérico**, porque isso também resolve sua bola de boliche com distribuição interna não uniforme.

---

### 2. Colisão normal e restituição

Esse é provavelmente o bloco que mais merece pesquisa.

Você já está coletando `COR(v)` das bolas. Agora precisa pesquisar **como o motor transforma isso em resposta de colisão**.

Estude:

- impulso normal;
- velocidade relativa no contato;
- COR;
- restituição dependente da velocidade;
- effective mass;
- contato esfera–plano;
- esfera–esfera;
- penetração;
- separação pós-impacto.

E compare duas abordagens:

**Impulse-based**

Muito barata e comum em jogos.

**Compliant contact**

A colisão tem rigidez + amortecimento + pequena deformação.

Aqui entram Hertz, Hunt–Crossley, Lankarani–Nikravesh etc.

Hunt e Crossley propuseram justamente um modelo de contato com termo dissipativo que relaciona deformação, velocidade de deformação e perda de energia; versões posteriores trabalham explicitamente a relação com COR. [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

Para seu jogo eu pesquisaria ambos porque talvez você termine com:

`impacto comum → impulse solver`

`impacto que precisa deformação convincente → compliant contact simplificado`

---

### 3. Atrito e colisão oblíqua

Aqui está boa parte da sensação das bolas.

Pesquise:

- Coulomb friction;
- atrito estático;
- atrito cinético;
- cone de atrito;
- impulso tangencial;
- velocidade relativa no ponto de contato;
- stick;
- slip;
- transição slip→stick;
- torque produzido pelo atrito.

Isso permite algo importantíssimo:

**velocidade linear ↔ velocidade angular**

Exemplo:

uma bola chega deslizando para frente com backspin → bate no chão → o atrito muda simultaneamente `v` e `ω`.

Modelos de dinâmica de corpos rígidos com colisões inelásticas e atrito de Coulomb são uma base clássica para esse tipo de solver. [DOI](https://doi.org/10.1002/%28SICI%291097-0207%2819960815%2939%3A15%3C2673%3A%3AAID-NME972%3E3.0.CO%3B2-I?utm_source=chatgpt.com)

---

### 4. Rolamento

Não use simplesmente:

`velocidade *= 0.99`

Pesquise:

- rolling without slipping;
- condição `v = ωR`;
- rolling resistance;
- rolling friction torque;
- transição sliding → rolling;
- resistência dependente da superfície;
- spin friction / torsional friction.

Isso vai servir para praticamente todas:

basquete, futebol, futsal, golfe, baseball, boliche etc.

E a diferença vem da combinação:

`BallPhysics × SurfaceMaterial`

---

### 5. Sistema geral de materiais

Essa pesquisa é **muito importante** e eu faria separada das bolas.

Você precisa obter propriedades representativas para:

- concreto;
- aço;
- vidro;
- madeira;
- parquet esportivo;
- borracha;
- PU/PVC;
- grama;
- grama sintética;
- terra;
- areia.

Mas o motor não precisa conhecer composição química.

Ele pode conhecer algo assim:

```
SurfaceMaterial
frictionStatic
frictionDynamic
restitutionModifier
rollingResistance
compliance
damping
roughness
```

Então:

```
Basketball + Wood
GolfBall + Grass
BowlingBall + WoodOil
Football + Concrete
```

produzem contatos diferentes sem você codificar uma colisão específica para cada combinação.

---

### 6. Como combinar material da bola + material da superfície

Isso merece uma pesquisa própria.

Suponha:

```
bola:
μ = 0.6

madeira:
μ = 0.4
```

Qual usar?

Motores adotam diferentes **combine rules**:

```
mínimo
máximo
média
média geométrica
multiplicação
```

Você precisa definir regras para:

- friction combine;
- restitution combine;
- compliance combine;
- damping combine;
- rolling resistance.

Esse pequeno detalhe vai influenciar o motor inteiro.

---

### 7. Aerodinâmica geral

Essa é a segunda grande área específica do seu projeto.

Não crie:

```
simulateFootballAir()
simulateBaseballAir()
simulateTennisAir()
```

Crie um sistema geral.

Pesquise:

**Drag**

dependente de:

`ρ, A, CD, |v_rel|²`

com:

`v_rel = velocidadeBola - velocidadeAr`

Depois `CD` pode vir da configuração da bola.

**Magnus**

dependente de:

`ω × v`

com `CL` ou outra parametrização baseada no spin parameter.

**Reynolds**

Para algumas bolas, principalmente futebol e golfe:

`CD = f(Re)`

pode importar.

A literatura de aerodinâmica esportiva mostra claramente que drag e Magnus podem depender de Reynolds e spin, em vez de serem constantes universais; isso aparece tanto em tênis quanto em futebol. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/jst.11?utm_source=chatgpt.com)

---

### 8. Spin decay

Você já está pedindo isso nas pesquisas das bolas, mas falta pesquisar **como implementar genericamente**.

Pesquise:

- aerodynamic torque;
- rotational drag;
- spin damping;
- spin decay;
- rolling spin loss;
- torsional friction.

Provavelmente seu motor terá algo tipo:

```
ω_dot = torque / I
```

e diferentes fontes de torque:

```
aerodynamicTorque
contactFrictionTorque
rollingResistanceTorque
```

---

### 9. Vento

O vento deveria ser propriedade do **mundo**, não da bola.

Algo como:

```
EnvironmentPhysics
gravity
airDensity
windVelocity
airTemperature
```

E:

```
relativeAirVelocity =
ballVelocity - windVelocity
```

Assim todas as bolas automaticamente respondem ao vento.

---

### 10. Colisões em alta velocidade e CCD

Essa pesquisa eu considero obrigatória para o seu jogo, porque você já disse que as bolas poderão ser:

- chutadas;
- disparadas;
- arremessadas violentamente;
- lançadas contra paredes.

Pesquise:

**Continuous Collision Detection — CCD**

Sem isso, uma baseball ou golf ball muito rápida pode fazer:

```
frame 1: antes da parede

frame 2: depois da parede
```

e nunca detectar contato.

Pesquise:

- swept sphere;
- time of impact — TOI;
- sphere-plane TOI;
- sphere-sphere TOI;
- conservative advancement;
- speculative contacts.

Para bolas, **swept sphere** é especialmente interessante porque a geometria é simples.

---

### 11. Timestep e estabilidade

Esse é outro tema crítico.

Pesquise:

- fixed timestep;
- variable timestep;
- semi-implicit Euler;
- Verlet;
- RK methods;
- substepping;
- solver iterations;
- numerical damping;
- energy drift.

Para um jogo tipo Besiege eu começaria estudando fortemente:

**fixed timestep + semi-implicit Euler + substeps quando necessário.**

Os métodos de time-stepping para dinâmica de corpos rígidos existem justamente para lidar de maneira estável com contatos, impactos e atrito, inclusive múltiplos contatos. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0045782598003806?utm_source=chatgpt.com)

### 12. Contato entre bolas

Acrescentada em 15/11/2026 pela `TASK-RF-026` (F3 do épico do simulador de sorteio). Pasta: `Pesquisa 12. Contato entre bolas/`, com pergunta e resposta.

Trata o contato entre duas bolas que se deformam: força normal, mola tangencial e troca de giro, resistência ao rolamento e ao pivô entre bolas, muitos contatos ao mesmo tempo e pilhas em repouso, combinação de dois perfis, casos de validação (testes de referência de Chung e Ooi, 2011) e detecção. Responde em parte aos itens 11 ("Múltiplos contatos e solver") e 12 ("Validação experimental do motor") da ordem recomendada abaixo.

---

## Eu transformaria isso em pesquisas próprias

Você poderia adicionar ao projeto algo assim:

```
BALL DATA
│
├─ BasketballPhysics
├─ BaseballPhysics
├─ FootballPhysics
├─ FutsalPhysics
├─ GolfBallPhysics
├─ PingPongPhysics
├─ TennisBallPhysics
├─ VolleyballPhysics
├─ BowlingBallPhysics
└─ ...
        │
        ▼
GENERAL PHYSICS ENGINE
│
├─ RigidBody
├─ Integrator
├─ CollisionDetection
├─ ContactSolver
│   ├─ Normal
│   ├─ Restitution
│   ├─ Friction
│   └─ Rolling
│
├─ Aerodynamics
│   ├─ Drag
│   ├─ Magnus
│   ├─ Wind
│   └─ SpinDecay
│
├─ SurfaceMaterial
├─ CCD
└─ WorldPhysics
```

Isso é exatamente onde eu iria agora.

### Ordem que eu recomendo pesquisar

1. **Dinâmica de corpo rígido + integração**
2. **Colisão normal + COR**
3. **Hertz/Hunt–Crossley e contato deformável simplificado**
4. **Atrito + stick/slip + colisão oblíqua**
5. **Rolamento e resistência ao rolamento**
6. **Materiais de superfície e combine rules**
7. **Drag + Reynolds**
8. **Magnus + spin parameter**
9. **Spin decay**
10. **CCD para esferas**
11. **Múltiplos contatos e solver**
12. **Validação experimental do motor**

Essa última merece destaque: crie depois alguns **testes padrão** que todas as bolas devem passar:

`queda → altura de rebote`

`lançamento horizontal → alcance`

`spin + queda → desvio`

`rolamento → distância até parar`

`impacto oblíquo → velocidade + spin depois`

`bola-bola → conservação de momento`

Aí você compara motor vs. dados experimentais reais.

### Dica

Eu **não começaria pesquisando “como fazer uma physics engine completa”**. Isso provavelmente vai te levar direto para joint constraints, carros, tecidos, fluidos, ragdolls e dezenas de coisas que o seu projeto ainda não precisa.

Seu escopo inicial pode ser muito mais elegante:

> **Motor 3D de corpos rígidos especializado em objetos esféricos, com colisão, atrito, rolamento, spin e aerodinâmica.**

Isso já é suficiente para construir um sistema bastante sofisticado para todas essas bolas — e depois você expande para caixas, personagens, mecanismos e máquinas do estilo Besiege.