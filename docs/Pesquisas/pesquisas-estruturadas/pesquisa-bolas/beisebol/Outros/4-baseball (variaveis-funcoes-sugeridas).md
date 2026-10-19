Sim. Com o que a gente levantou, eu faria a baseball como um **corpo rígido esférico + modelos não lineares simples**. Isso dá uma simulação muito mais convincente do que tentar representar cortiça, fios e couro individualmente.

E eu manteria no código a distinção entre dado real e ajuste de gameplay, porque nas pesquisas anteriores várias propriedades pertencem a baseballs reais semelhantes, mas não necessariamente à ROMLB exata — exatamente a separação que você definiu no levantamento. Texto colado

# 1. A estrutura que eu usaria

Pense na bola em quatro camadas lógicas:

```
Baseball
├── propriedades físicas fixas
├── estado dinâmico atual
├── interação com o ar
└── interação com superfícies
```

Você não precisa de um objeto interno para cork, wool, leather etc.

A engine enxerga simplesmente:

```
esfera rígida
+ massa
+ inércia
+ velocidade linear
+ velocidade angular
+ COR variável
+ atrito
+ drag
+ Magnus
+ rolling resistance
```

Isso já cobre praticamente tudo que o jogador percebe.

---

# 2. Variáveis fixas da baseball

Eu começaria com este perfil:

```
interface BaseballPhysics {
  mass: number;
  radius: number;
  area: number;

  inertia: number;

  gravityScale: number;

  airDensity: number;

  maxLiftCoefficient: number;

  spinDecayTime: number;

  sleepLinearSpeed: number;
  sleepAngularSpeed: number;
}
```

Valores:

```
const baseball = {
  mass: 0.145,                 // kg
  radius: 0.0364,              // m
  area: Math.PI * 0.0364 ** 2, // ≈ 0.004162 m²

  inertia: 7.68e-5,            // kg·m²

  gravityScale: 1.0,

  airDensity: 1.225,           // kg/m³

  maxLiftCoefficient: 0.35,

  spinDecayTime: 25.0,         // opcional; aproximação jogo

  sleepLinearSpeed: 0.08,      // m/s
  sleepAngularSpeed: 0.5       // rad/s
};
```

### Origem

`mass = 0.145 kg` e `radius ≈ 0.0364 m` são bons valores representativos de baseball MLB real.

O momento de inércia:

\[ I\approx\frac25mR^2 \]

dá:

\[ \boxed{I\approx7.68\times10^{-5}\ kg\,m^2} \]

Esse último é **APROXIMAÇÃO PARA JOGO**, tratando a bola como esfera homogênea.

---

# 3. Estado dinâmico da bola

Essas variáveis mudam a cada passo da física:

```
interface BaseballState {
  position: Vec3;
  velocity: Vec3;

  rotation: Quaternion;
  angularVelocity: Vec3;

  grounded: boolean;

  contactNormal?: Vec3;
  contactSurface?: SurfaceType;

  sleeping: boolean;
}
```

A `angularVelocity` é especialmente importante.

Não armazene apenas `rpm`.

Use:

```
angularVelocity: Vec3
```

porque você precisa saber **o eixo da rotação**.

Exemplos:

- eixo lateral → topspin/backspin;
- eixo vertical → sidespin;
- eixo paralelo ao movimento → gyrospin.

Isso muda totalmente a força Magnus.

---

# 4. Eu dividiria a simulação em 3 estados

Não precisa ser literalmente uma state machine, mas ajuda mentalmente:

```
AIRBORNE
   ↓
COLLISION
   ↓
ROLLING / SLIDING
   ↓
SLEEPING
```

Cada estado usa modelos diferentes.

---

# 5. Função principal

Algo deste tipo:

```
function updateBaseball(
  ball: BaseballState,
  dt: number,
  environment: Environment
) {
  if (ball.sleeping) return;

  applyGravity(ball, dt);

  if (!ball.grounded) {
    applyAerodynamicDrag(ball, dt, environment);
    applyMagnusForce(ball, dt, environment);
    applyAirSpinDecay(ball, dt);
  }

  if (ball.grounded) {
    applyRollingResistance(ball, dt);
    applyGroundSpinDamping(ball, dt);
  }

  integrate(ball, dt);

  checkSleep(ball);
}
```

As colisões normalmente serão resolvidas pelo collision callback da engine.

---

# 6. Gravidade

Essa parte deve permanecer normal:

\[ \mathbf F_g=m\mathbf g \]

com:

\[ g=9.81\ m/s^2 \]

```
function applyGravity(ball, dt) {
  ball.velocity.y -= 9.81 * dt;
}
```

Não tente “compensar” aerodinâmica alterando gravidade.

Drag e Magnus fazem isso corretamente.

---

# 7. Arrasto do ar

Aqui já começa a baseball de verdade.

A força:

\[ \mathbf F_D = -\frac12 \rho A C_D v^2 \hat{\mathbf v} \]

Ou melhor computacionalmente:

\[ \mathbf F_D = -\frac12\rho A C_D|\mathbf v|\mathbf v \]

Use sempre velocidade relativa ao ar:

\[ \mathbf v_r= \mathbf v_{bola}-\mathbf v_{vento} \]

---

# 8. CD não deve ser constante

Uma esfera genérica com:

```
Cd = 0.47
```

não vai reproduzir bem uma baseball.

Use uma curva barata:

```
velocidade       CD

0 m/s            0.50
10               0.50
15               0.50
20               0.47
25               0.41
30               0.36
40               0.34
50+              0.33
```

Então:

```
function getDragCoefficient(speed: number): number {
  return sampleCurve(speed, [
    [0,  0.50],
    [15, 0.50],
    [20, 0.47],
    [25, 0.41],
    [30, 0.36],
    [40, 0.34],
    [50, 0.33]
  ]);
}
```

Essa LUT é muito barata.

---

# 9. Função completa do drag

```
function calculateDragForce(
  velocity: Vec3,
  wind: Vec3
): Vec3 {
  const relativeVelocity = velocity.sub(wind);

  const speed = relativeVelocity.length();

  if (speed < 0.001)
    return Vec3.zero();

  const Cd = getDragCoefficient(speed);

  const k =
    0.5 *
    1.225 *
    baseball.area *
    Cd;

  return relativeVelocity
    .mul(-k * speed);
}
```

---

# 10. Magnus

Esse efeito eu considero **obrigatório** para baseball.

Sem Magnus:

- curveball não curva;
- backspin não sustenta fly ball;
- topspin não derruba a bola;
- sidespin não desloca lateralmente.

Você precisa calcular:

\[ S= \frac{R\omega_\perp}{v} \]

onde \(S\) é o **spin parameter**.

---

# 11. Primeiro remova o gyrospin

Nem toda rotação produz Magnus.

Pegue:

\[ \hat v= \frac{\mathbf v}{|\mathbf v|} \]

Projete a rotação no movimento:

\[ \omega_\parallel = (\boldsymbol\omega\cdot\hat v)\hat v \]

Então:

\[ \boldsymbol\omega_\perp = \boldsymbol\omega-\boldsymbol\omega_\parallel \]

Use apenas:

\[ |\omega_\perp| \]

no cálculo do lift.

---

# 12. CL recomendado

Uma curva simples que funciona muito bem:

\[ \boxed{ C_L= \frac{S}{0.4+2.32S} } \]

e depois:

\[ C_L\le0.35 \]

Exemplo:

|S|CL|
|---|---|
|0|0|
|0.05|~0.097|
|0.10|~0.158|
|0.15|~0.200|
|0.20|~0.231|
|0.30|~0.274|
|0.50|~0.321|

Esse comportamento combina muito melhor com baseball do que um `MagnusMultiplier` arbitrário.

---

# 13. Função Magnus

```
function getLiftCoefficient(S: number): number {
  if (S <= 0) return 0;

  return Math.min(
    S / (0.4 + 2.32 * S),
    0.35
  );
}
```

Depois:

```
function calculateMagnusForce(
  velocity: Vec3,
  angularVelocity: Vec3,
  wind: Vec3
): Vec3 {
  const v = velocity.sub(wind);
  const speed = v.length();

  if (speed < 0.1)
    return Vec3.zero();

  const vDir = v.normalized();

  const omegaParallel =
    vDir.mul(angularVelocity.dot(vDir));

  const omegaPerp =
    angularVelocity.sub(omegaParallel);

  const omega = omegaPerp.length();

  if (omega < 0.01)
    return Vec3.zero();

  const S =
    baseball.radius *
    omega /
    speed;

  const Cl =
    getLiftCoefficient(S);

  let direction =
    angularVelocity.cross(v);

  if (direction.lengthSquared() < 1e-8)
    return Vec3.zero();

  direction = direction.normalized();

  const magnitude =
    0.5 *
    baseball.airDensity *
    baseball.area *
    Cl *
    speed *
    speed;

  return direction.mul(magnitude);
}
```

Talvez você precise inverter o `cross()` dependendo do sistema de coordenadas da engine.

---

# 14. COR variável

Aqui está outro recurso **obrigatório**.

Não use:

```
restitution = 0.55
```

fixo.

As baseballs testadas mostraram COR diminuindo quando a velocidade aumenta.

Eu usaria:

```
velocidade normal       COR

0–5 m/s                 0.60
10                      0.59
20                      0.57
27                      0.56
35                      0.52
40                      0.50
45                      0.48
50+                     0.47
```

O ponto em ~27 m/s é sustentado por testes de baseball reais na região de aproximadamente `0.55–0.58`, enquanto próximo de 40 m/s resultados ficam por volta de `0.50`.

Os pontos muito baixos são mais uma extrapolação de gameplay.

---

# 15. Muito importante: use velocidade NORMAL

Isso:

```
const speed = velocity.length();
```

está errado para COR.

Você quer:

\[ v_n= |\mathbf v_{rel}\cdot\mathbf n| \]

Ou seja:

```
const normalSpeed =
  Math.abs(relativeVelocity.dot(contactNormal));
```

Uma bola passando a 40 m/s quase paralela a uma parede talvez esteja batendo nela a apenas 2 m/s.

O COR deve usar esses **2 m/s**.

---

# 16. Função COR

```
function getRestitution(normalSpeed: number): number {
  return sampleCurve(normalSpeed, [
    [0,  0.60],
    [5,  0.60],
    [10, 0.59],
    [20, 0.57],
    [27, 0.56],
    [35, 0.52],
    [40, 0.50],
    [45, 0.48],
    [50, 0.47]
  ]);
}
```

---

# 17. Superfície também importa

Crie:

```
interface SurfacePhysics {
  frictionStatic: number;
  frictionDynamic: number;

  restitutionMultiplier: number;

  rollingDeceleration: number;

  spinDamping: number;
}
```

Por exemplo:

```
const surfaces = {
  metal: {
    frictionStatic: 0.45,
    frictionDynamic: 0.30,
    restitutionMultiplier: 1.00,
    rollingDeceleration: 0.15,
    spinDamping: 0.15
  },

  wood: {
    frictionStatic: 0.50,
    frictionDynamic: 0.35,
    restitutionMultiplier: 0.92,
    rollingDeceleration: 0.20,
    spinDamping: 0.25
  },

  concrete: {
    frictionStatic: 0.60,
    frictionDynamic: 0.45,
    restitutionMultiplier: 0.95,
    rollingDeceleration: 0.35,
    spinDamping: 0.35
  },

  dirt: {
    frictionStatic: 0.55,
    frictionDynamic: 0.40,
    restitutionMultiplier: 0.55,
    rollingDeceleration: 0.80,
    spinDamping: 0.65
  },

  grass: {
    frictionStatic: 0.45,
    frictionDynamic: 0.35,
    restitutionMultiplier: 0.35,
    rollingDeceleration: 1.50,
    spinDamping: 1.00
  }
};
```

Esses valores são **APROXIMAÇÕES PARA JOGO**, porque não encontramos um banco experimental robusto ROMLB × cada uma dessas superfícies.

Eu armazenaria isso explicitamente no projeto, porque sua própria metodologia pede que dado medido, derivado e aproximação fiquem diferenciados. Texto colado

---

# 18. COR final

Você pode fazer:

```
const ballCOR = getRestitution(normalSpeed);

const effectiveCOR =
  ballCOR *
  surface.restitutionMultiplier;
```

E limitar:

```
effectiveCOR =
  clamp(effectiveCOR, 0, 0.65);
```

Assim:

### metal a 27 m/s

\[ e\approx0.56 \]

### madeira

\[ 0.56\times0.92\approx0.52 \]

### terra

\[ 0.56\times0.55\approx0.31 \]

### grama

\[ 0.56\times0.35\approx0.20 \]

Visualmente isso vai parecer muito mais natural.

---

# 19. Impacto oblíquo

Aqui é onde a bola ganha e perde spin.

Você deve dividir velocidade relativa em:

### normal

\[ \mathbf v_n= (\mathbf v\cdot\mathbf n)\mathbf n \]

### tangencial

\[ \mathbf v_t= \mathbf v-\mathbf v_n \]

O impulso normal controla o quique.

O impulso tangencial controla:

- deslizamento;
- mudança de velocidade;
- spin.

---

# 20. Impulso tangencial

Limite usando Coulomb:

\[ |J_t|\le\mu |J_n| \]

Se o impulso necessário para eliminar o slip for menor que esse limite:

```
stick
```

Caso contrário:

```
slip
```

Isso é muito melhor que aplicar uma perda percentual arbitrária.

---

# 21. Mudança de rotação

O impulso aplicado longe do centro gera torque:

\[ \Delta\mathbf L= \mathbf r\times\mathbf J \]

e:

\[ \Delta\boldsymbol\omega= I^{-1}\Delta\mathbf L \]

Como temos uma esfera isotrópica:

\[ I_x=I_y=I_z=I \]

então fica barato:

```
const deltaOmega =
  contactOffset
    .cross(tangentImpulse)
    .div(baseball.inertia);
```

Depois:

```
ball.angularVelocity =
  ball.angularVelocity.add(deltaOmega);
```

Isso automaticamente produz:

- topspin;
- backspin;
- sidespin.

---

# 22. Contato com taco

Nos experimentos de impacto oblíquo baseball–bat, o spin pode ficar maior do que um modelo de contato rígido simples prevê.

Para gameplay eu criaria:

```
interface BatSurface extends SurfacePhysics {
  spinGripMultiplier: number;
}
```

Algo como:

```
spinGripMultiplier = 1.25;
```

e talvez:

```
1.0–1.4
```

dependendo do tipo de taco.

Aplicado **somente ao spin**, não ao impulso linear inteiro.

---

# 23. Rolling

Depois que a bola para de saltar:

```
sliding → rolling → rest
```

Para um indie eu não usaria uma equação complexa de rolling resistance.

Usaria:

\[ \frac{dv}{dt}=-a_r \]

---

# 24. Rolling por material

Valores iniciais:

```
metal       0.15 m/s²
wood        0.20
concrete    0.35
dirt        0.80
shortGrass  1.50
tallGrass   2.50
```

Função:

```
function applyRollingResistance(
  ball: BaseballState,
  surface: SurfacePhysics,
  dt: number
) {
  const horizontal =
    new Vec3(
      ball.velocity.x,
      0,
      ball.velocity.z
    );

  const speed = horizontal.length();

  if (speed < 0.001)
    return;

  const dv =
    surface.rollingDeceleration * dt;

  const newSpeed =
    Math.max(0, speed - dv);

  ball.velocity.x =
    horizontal.x / speed * newSpeed;

  ball.velocity.z =
    horizontal.z / speed * newSpeed;
}
```

---

# 25. Rolling também precisa casar com spin

Para rolamento sem escorregamento:

\[ v=\omega R \]

Então compare:

```
const surfaceSpeed =
  ball.angularVelocity.length() *
  baseball.radius;
```

com:

```
ball.velocity.length()
```

Se forem muito diferentes, a bola ainda está:

```
sliding
```

Não:

```
rolling
```

O atrito deve gradualmente levar o sistema para:

\[ v\approx\omega R \]

Isso deixa coisas como backspin muito legais.

Imagine uma bola chegando ao chão com backspin forte:

1. toca o chão;
2. o atrito reduz a velocidade para frente;
3. o spin também muda;
4. a bola pode “segurar” ou alterar bastante o quique.

É um efeito muito perceptível.

---

# 26. Spin decay

No ar eu quase ignoraria.

Faça:

```
angularVelocity *= exp(-dt / 25);
```

Ou mesmo:

```
// sem damping
```

em voos curtos.

A maior perda de spin deve vir de:

- impacto;
- rolamento;
- deslizamento.

Não do ar.

---

# 27. Deformação da bola

Fisicamente encontramos referências de aproximadamente:

```
impactos fortes (~40 m/s):
~10–13 mm de compressão possível
```

Mas eu **não deformaria o collider**.

Faça:

```
collider = esfera rígida
mesh = deformável visualmente
```

Curva:

```
vn           squash visual

5 m/s        1 mm
15           3 mm
27           6 mm
40           12 mm
45+          14 mm max
```

Função:

```
function getVisualCompression(vn: number) {
  return sampleCurve(vn, [
    [0, 0],
    [5, 0.001],
    [15, 0.003],
    [27, 0.006],
    [40, 0.012],
    [45, 0.014]
  ]);
}
```

---

# 28. Não tente simular o tempo real de deformação

O impacto real está na ordem de:

\[ \boxed{1-1.5\ ms} \]

Isso é muito menor que:

### 60 Hz

\[ 16.7\ ms \]

### 120 Hz

\[ 8.3\ ms \]

Então não faça:

```
spring funcionando ao longo de vários physics frames
```

para tentar reproduzir literalmente o contato.

Use:

```
CCD
+
impulse collision
+
visual squash
```

---

# 29. CCD é praticamente obrigatório

Uma baseball a:

\[ 40m/s \]

em 60 Hz percorre:

\[ 40/60 = 0.667m \]

em um único frame.

A bola tem só:

\[ 0.073m \]

de diâmetro.

Ou seja:

> ela percorre aproximadamente **9 diâmetros por frame**.

Sem Continuous Collision Detection ela pode atravessar:

- paredes;
- tacos;
- objetos finos.

Mesmo em 120 Hz são vários diâmetros.

---

# 30. Seam / costura

Eu faria isso como sistema opcional.

Não simularia fisicamente os 108 pontos.

Crie:

```
enum SeamProfile {
  Low,
  Normal,
  High
}
```

e altere levemente drag:

```
const seamDragMultiplier = {
  Low: 0.92,
  Normal: 1.00,
  High: 1.08
};
```

Então:

```
CdFinal =
  CdBase *
  seamDragMultiplier[ball.seam];
```

Isso é suficiente para diferenças perceptíveis de distância.

---

# 31. Knuckleball

Aqui as seams podem ficar divertidas.

Se:

```
spinRPM < 300
```

adicione uma força lateral pequena e variável.

Algo como:

\[ F_K= \frac12\rho A C_Kv^2 \]

com:

```
Ck ≈ 0.02–0.05
```

e direção variando lentamente.

Por exemplo:

```
noise(time * 4.0)
```

Você consegue aquele voo instável sem fazer CFD.

---

# 32. Não use ruído aleatório a cada frame

Isso parece jitter.

Use ruído suave:

```
Perlin
Simplex
senoides combinadas
```

Exemplo:

```
sideForce =
    Math.sin(time * 5.1) * 0.6
  + Math.sin(time * 8.3) * 0.4;
```

Assim parece força aerodinâmica, não bug.

---

# 33. Uma interface completa

Eu faria mais ou menos assim:

```
interface BaseballDefinition {
  mass: number;
  radius: number;
  inertia: number;
  area: number;

  restitutionCurve: Curve;
  dragCurve: Curve;

  maxLiftCoefficient: number;

  seamProfile: SeamProfile;

  visualCompressionCurve: Curve;
}
```

Superfície:

```
interface SurfaceDefinition {
  staticFriction: number;
  dynamicFriction: number;

  restitutionMultiplier: number;

  rollingDeceleration: number;

  angularDamping: number;

  spinGripMultiplier: number;
}
```

Ambiente:

```
interface Environment {
  gravity: Vec3;

  airDensity: number;

  windVelocity: Vec3;
}
```

---

# 34. Funções principais

Seu sistema poderia terminar com apenas estas:

```
getRestitution(vNormal)

getDragCoefficient(speed)

getLiftCoefficient(spinParameter)

calculateDragForce(...)

calculateMagnusForce(...)

resolveNormalImpact(...)

resolveTangentialImpact(...)

calculateSpinTransfer(...)

applyRollingResistance(...)

applyGroundSpinDamping(...)

getVisualCompression(...)

applyKnuckleballForce(...)
```

Isso já é praticamente sua biblioteca física de baseball.

---

# 35. Ordem de importância

Se eu tivesse que implementar um recurso de cada vez:

### Nível 1 — obrigatório

```
massa
raio
gravidade
CCD
COR dependente da velocidade
```

Só isso já deixa o quique bom.

### Nível 2

```
fricção
spin gerado em colisão
```

A bola começa a reagir corretamente ao chão, paredes e tacos.

### Nível 3

```
drag variável
```

Agora lançamentos fortes começam a parecer realisticamente baseball.

### Nível 4

```
Magnus
```

Aí aparecem:

- curveball;
- topspin;
- backspin;
- sidespin.

### Nível 5

```
rolling resistance
surface materials
```

Chão, terra e grama passam a realmente parecer materiais diferentes.

### Nível 6

```
seam effects
knuckleball
visual deformation
```

São detalhes excelentes, mas secundários.

---

# 36. O modelo que eu usaria como primeira versão

Se eu estivesse fazendo seu protótipo hoje, começaria exatamente com:

```
Baseball {
    mass       = 0.145 kg
    radius     = 0.0364 m
    inertia    = 7.68e-5 kg*m²

    gravity    = 9.81 m/s²

    COR        = curve(normalImpactSpeed)

    friction   = surface dependent

    drag       = Cd(speed)

    Magnus     = Cl(spinParameter)

    spin       = angular impulse

    rolling    = constant surface deceleration

    spinDecayAir = ~0

    CCD = true
}
```

E essa combinação já seria **bem superior ao modelo de “sphere + gravity + fixed bounce”** usado em muito jogo.

O principal insight aqui é que a baseball não precisa de uma física interna monstruosa. O que dá identidade física a ela é a combinação:

\[ \boxed{ COR(v) + C_D(v) + C_L(S) + atrito + spin + rolling } \]

Essas seis coisas são o coração da simulação.

**Minha dica:** no seu projeto, eu criaria um sistema genérico chamado algo como `BallPhysicsProfile`, em vez de `BaseballPhysics`. Aí baseball, futebol, tênis, ping-pong, golf, vôlei etc. usam **a mesma engine**, mudando apenas curvas e parâmetros. Isso combina perfeitamente com aquela ideia maior de um jogo estilo Besiege em que diferentes objetos obedecem a física realista.