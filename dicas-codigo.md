Para um jogo **hyper-realista de física de bolas**, eu não criaria `Ball` como uma entidade com meia dúzia de propriedades tipo `mass`, `radius`, `bounciness` e `friction`.

O ideal é pensar na bola como um **sistema físico multicamada, pressurizado, deformável e aerodinâmico**.

A arquitetura ficaria mais ou menos assim:

```text
Ball
├── Geometry
├── MassProperties
├── Layers[]
├── InternalGas
├── StructuralModel
├── ContactMaterial
├── SurfaceGeometry
├── Aerodynamics
├── ThermalProperties
├── EnvironmentalResponse
├── WearAndDamage
└── DynamicState
```

A parte mais importante é separar **propriedades físicas reais** de **estado instantâneo da simulação**.

---

# 1. Identidade da bola

Primeiro, metadados.

```ts
interface BallIdentity {
  id: string;
  sport: "football" | "basketball" | "tennis" | "golf" | "baseball";
  manufacturer?: string;
  model?: string;
  year?: number;
  size?: string;
}
```

Exemplo:

```ts
{
  sport: "football",
  manufacturer: "Adidas",
  model: "Al Rihla Pro",
  year: 2022,
  size: "5"
}
```

Isso parece pouco importante para física, mas é fundamental para você poder associar propriedades experimentais específicas àquela bola.

---

# 2. Geometria

Uma bola real não deveria ser tratada sempre como uma esfera matemática perfeita.

```ts
interface BallGeometry {
  nominalRadius: number;
  diameterX: number;
  diameterY: number;
  diameterZ: number;

  circumference?: number;

  shellThickness?: number;

  sphericityError?: number;

  volume: number;

  panelCount?: number;
}
```

Por exemplo:

```text
diameterX = 0,2160 m
diameterY = 0,2182 m
diameterZ = 0,2173 m
```

Isso já permite representar pequenas assimetrias.

Para uma bola extremamente realista, essas diferenças podem afetar:

- quique;
- rotação;
- contato com o chão;
- aerodinâmica;
- trajetória.

---

# 3. Massa

Não basta ter:

```ts
mass = 0.43;
```

Eu criaria:

```ts
interface MassProperties {
  totalMass: number;

  centerOfMass: Vec3;

  inertiaTensor: Mat3;

  principalMoments: Vec3;
}
```

O **tensor de inércia** é muito mais importante que simplesmente calcular:

\[
I=\frac25mr^2
\]

ou

\[
I=\frac23mr^2
\]

porque bolas reais não possuem distribuição perfeitamente uniforme.

Por exemplo:

```text
Ix = 0,00317 kg·m²
Iy = 0,00325 kg·m²
Iz = 0,00328 kg·m²
```

Isso pode causar diferenças sutis de rotação dependendo do eixo.

---

# 4. Centro de massa

Também não assuma obrigatoriamente:

```text
centerOfMass = centro geométrico
```

Uma válvula, chip, emenda ou distribuição irregular de materiais pode deslocá-lo.

```ts
centerOfMass: {
  x: 0.0003,
  y: -0.0001,
  z: 0.0002
}
```

Estamos falando de milímetros.

Mas em uma bola girando rapidamente, pequenas assimetrias podem produzir comportamento observável.

---

# 5. Camadas

Aqui começa a parte realmente interessante.

Em vez de:

```ts
material: "rubber"
```

use:

```ts
layers: BallLayer[]
```

Algo assim:

```ts
interface BallLayer {
  name: string;

  material: string;

  innerRadius: number;
  outerRadius: number;
  thickness: number;

  density: number;

  youngModulus?: number;
  poissonRatio?: number;

  shearModulus?: number;

  damping?: number;

  yieldStress?: number;

  hardness?: number;

  viscoelasticity?: ViscoelasticModel;
}
```

Uma bola de futebol poderia conceitualmente ser:

```text
PU externo
↓
espuma EVA
↓
tecido/poliéster
↓
carcaça reforçada
↓
adesivo
↓
câmara de butil
↓
ar pressurizado
```

Cada material se comporta de forma diferente.

---

# 6. Densidade

Cada camada deve poder ter:

```ts
density: number; // kg/m³
```

Assim a distribuição de massa pode ser calculada fisicamente.

Você poderia obter:

\[
m_i=\rho_iV_i
\]

e então:

\[
m_{total}=\sum_i m_i
\]

Isso é muito melhor do que simplesmente distribuir os 430 g uniformemente pela superfície.

---

# 7. Elasticidade

Uma propriedade essencial seria o módulo de Young:

```ts
youngModulus: number;
```

\[
E
\]

Ele diz, aproximadamente, quanto o material resiste à deformação.

Muito simplificadamente:

- \(E\) pequeno → material mole;
- \(E\) grande → material rígido.

Mas sozinho ele não basta.

---

# 8. Razão de Poisson

```ts
poissonRatio: number;
```

\[
\nu
\]

Quando você comprime um material em uma direção, ele normalmente se expande lateralmente.

A razão de Poisson representa esse efeito.

Ela importa muito para deformação tridimensional.

---

# 9. Viscoelasticidade

Esse é um dos atributos **mais importantes** para seu jogo.

Borracha e polímeros não são puramente elásticos.

Eles são **viscoelásticos**.

Ou seja:

```text
força
↓
deformação
↓
parte da energia volta
↓
parte vira calor
```

Por isso eu teria algo como:

```ts
interface ViscoelasticModel {
  model:
    | "kelvin-voigt"
    | "maxwell"
    | "standard-linear-solid"
    | "prony";

  parameters: number[];
}
```

Por exemplo, num modelo simples Kelvin-Voigt:

\[
\sigma=E\varepsilon+\eta\dot{\varepsilon}
\]

Onde:

- \(E\) = elasticidade;
- \(\eta\) = viscosidade;
- \(\varepsilon\) = deformação;
- \(\dot\varepsilon\) = velocidade da deformação.

Isso significa que **a mesma bola pode reagir diferente dependendo da velocidade do impacto**.

Exatamente o que queremos.

---

# 10. Pressão interna

Para bolas infláveis, deveria ser uma entidade inteira.

```ts
interface InternalGas {
  pressure: number;
  temperature: number;

  volume: number;

  gasType: "air" | "nitrogen";

  moles?: number;

  leakageRate: number;
}
```

Em vez de pressão ser só:

```ts
pressure = 0.8;
```

ela poderia evoluir durante a simulação.

---

# 11. Compressão do gás

Quando a bola é esmagada:

```text
volume ↓
pressão ↑
```

Você pode aproximadamente usar:

\[
PV^\gamma=\text{constante}
\]

para uma compressão rápida.

Ou:

\[
PV=nRT
\]

para uma aproximação térmica mais simples.

Isso faz algo muito legal acontecer:

### quanto mais a bola deforma

menor fica seu volume interno

↓

a pressão aumenta

↓

ela passa a resistir ainda mais à deformação.

Ou seja, a rigidez da bola não é constante.

---

# 12. Rigidez estrutural

Eu teria também uma propriedade de nível macroscópico:

```ts
interface StructuralResponse {
  compressionCurve: Curve;

  unloadingCurve: Curve;

  maxDeformation: number;

  bucklingThreshold?: number;

  permanentDeformationThreshold?: number;
}
```

Em vez de:

```text
stiffness = 30000
```

você teria uma curva:

```text
deformação       força

0 mm              0 N
2 mm             50 N
5 mm            180 N
10 mm           500 N
20 mm          1600 N
```

Algo como:

\[
F=f(\delta,p,T,\dot\delta)
\]

Ou seja:

\[
F =
f(
\text{deformação},
\text{pressão},
\text{temperatura},
\text{velocidade}
)
\]

Isso já é muito mais próximo do mundo real.

---

# 13. Histerese

Extremamente importante.

Quando você comprime uma bola:

```text
compressão
    ↗
força
    │
    │
    ↘ retorno
```

a curva de descarga não é igual à curva de carga.

A área entre elas representa energia dissipada.

```ts
hysteresisLoss: number;
```

Mas o ideal seria uma curva, não um único valor.

Isso ajuda a determinar o quique.

---

# 14. COR — coeficiente de restituição

Motores normalmente fazem:

```ts
restitution = 0.8;
```

Para um jogo hyper-realista, isso é simplista demais.

O COR deveria ser:

\[
e=f(v,p,T,\text{material},\text{superfície})
\]

Por exemplo:

```ts
interface RestitutionModel {
  impactVelocityCurve: Curve;

  pressureInfluence: number;

  temperatureInfluence: number;
}
```

Uma bola poderia ter:

```text
impacto 2 m/s → COR 0,82
impacto 5 m/s → COR 0,78
impacto 15 m/s → COR 0,68
```

Não há motivo físico para o COR ser necessariamente constante.

---

# 15. Atrito estático

```ts
staticFriction: number;
```

Determina quando a bola começa a deslizar.

---

# 16. Atrito dinâmico

```ts
dynamicFriction: number;
```

Quando já está deslizando.

---

# 17. Resistência ao rolamento

Muito importante e frequentemente ignorada.

```ts
rollingResistance: number;
```

Sem isso uma bola pode continuar rolando eternamente em um motor de física.

Mas a resistência real depende de:

\[
C_{rr}=f(
\text{bola},
\text{solo},
p,
v
)
\]

Uma bola mole no gramado perde energia muito mais rapidamente que uma bola rígida no concreto.

---

# 18. Atrito torsional

Quando uma bola girando toca o chão:

```ts
torsionalFriction: number;
```

É importante para:

- backspin;
- topspin;
- mudança de rotação;
- quique lateral.

---

# 19. Material de contato

Não deveria existir:

```text
ball.friction = 0.6
```

sozinho.

O correto seria algo parecido com:

```text
interaction(ballSurface, groundSurface)
```

Porque atrito é uma propriedade do **par de superfícies**.

Por exemplo:

| Bola | Solo | μ |
|---|---|---:|
| futebol PU | grama seca | X |
| futebol PU | grama molhada | Y |
| futebol PU | concreto | Z |
| basquete borracha | madeira | W |

Então eu criaria:

```ts
interface SurfaceInteraction {
  staticFriction: number;
  dynamicFriction: number;
  rollingResistance: number;
  restitutionModifier: number;
}
```

---

# 20. Painéis

Para futebol, vôlei etc.:

```ts
interface PanelGeometry {
  count: number;

  panels: Panel[];
}
```

Cada painel poderia ter:

```ts
interface Panel {
  vertices: Vec3[];

  thickness: number;

  mass?: number;

  materialId: string;
}
```

Isso permitiria simular pequenas diferenças locais de rigidez.

---

# 21. Costuras/juntas

Muito importante para aerodinâmica.

```ts
interface SeamProperties {
  totalLength: number;

  meanWidth: number;

  meanDepth: number;

  profile: "V" | "U" | "flat";

  roughness: number;
}
```

Para futebol moderno:

```text
comprimento total
largura
profundidade
orientação
```

podem modificar a transição da camada limite.

---

# 22. Rugosidade

Algo como:

```ts
surfaceRoughness: number;
```

Mas idealmente você teria uma distribuição espacial:

```ts
roughnessMap: Texture2D;
```

Assim:

```text
área lisa
área rugosa
microtextura
costura
relevo
```

podem afetar a aerodinâmica local.

---

# 23. Aerodinâmica

Não faça simplesmente:

```ts
dragCoefficient = 0.47;
```

Para bolas esportivas isso seria muito limitado.

Tenha:

```ts
interface Aerodynamics {
  dragCurve: Curve;

  liftCurve: Curve;

  magnusCurve: Curve;

  sideForceCurve?: Curve;

  rotationalDragCurve: Curve;
}
```

---

# 24. Número de Reynolds

O coeficiente de arrasto deveria depender de:

\[
Re=\frac{\rho vD}{\mu}
\]

Portanto:

\[
C_D=f(Re)
\]

Isso permite representar a famosa **crise do arrasto**.

Uma bola de futebol pode apresentar:

```text
velocidade baixa
Cd alto
     ↓
transição
     ↓
Cd cai muito
```

Por isso costuras e rugosidade são tão importantes.

---

# 25. Efeito Magnus

Para bola girando:

\[
\mathbf F_M
\propto
\boldsymbol{\omega}\times\mathbf v
\]

Eu usaria o parâmetro:

\[
S=\frac{\omega R}{v}
\]

e então:

\[
C_L=f(S,Re)
\]

Em vez de colocar uma constante tipo:

```ts
magnusStrength = 0.5;
```

---

# 26. Torque aerodinâmico

O ar também reduz a rotação:

```ts
aerodynamicTorque: Vec3
```

Então:

\[
\omega(t)
\]

diminui ao longo do voo.

É um detalhe importante para trajetórias longas.

---

# 27. Temperatura

A bola deveria ter:

```ts
temperature: number;
```

porque temperatura altera:

- pressão interna;
- elasticidade;
- viscosidade;
- COR;
- rigidez;
- densidade do ar.

Imagine jogar:

```text
Rio de Janeiro: 35 °C
```

versus:

```text
Moscou: -5 °C
```

A mesma bola não deveria reagir exatamente igual.

---

# 28. Umidade e água

Para materiais que absorvem água:

```ts
waterAbsorption: number;
waterMass: number;
surfaceWetness: number;
```

Isso pode alterar:

- massa;
- centro de massa;
- atrito;
- aerodinâmica;
- COR.

Uma bola de couro antiga molhada ficaria dramaticamente diferente.

---

# 29. Desgaste

Muito legal para um simulador profundo.

```ts
interface WearState {
  surfaceWear: number;
  roughnessChange: number;
  seamWear: number;
  materialFatigue: number;
}
```

Depois de milhares de impactos:

```text
textura ↓
rugosidade muda
rigidez muda
pressão pode cair
```

---

# 30. Dano

Pode ter:

```ts
interface DamageState {
  deformationPermanent: number;

  seamDamage: number;

  bladderDamage: number;

  punctures: Puncture[];

  structuralIntegrity: number;
}
```

Uma bola furada poderia então fisicamente:

```text
perder pressão
↓
ficar mais mole
↓
deformar mais
↓
quicar menos
↓
rolar diferente
```

Tudo saindo do mesmo modelo.

---

# 31. Vazamento de pressão

Algo extremamente interessante:

\[
\frac{dP}{dt}
\]

```ts
pressureLeakRate: number;
```

E poderia depender de:

```text
temperatura
estado da válvula
perfuração
material da câmara
```

---

# 32. Estado dinâmico

Isso muda a cada frame.

```ts
interface BallDynamicState {
  position: Vec3;
  orientation: Quaternion;

  linearVelocity: Vec3;
  angularVelocity: Vec3;

  linearAcceleration: Vec3;
  angularAcceleration: Vec3;

  deformation: number;

  pressure: number;
  internalVolume: number;

  temperature: number;

  contactPoints: ContactPoint[];
}
```

---

# 33. Deformação local

Uma bola hyper-realista não deveria ter apenas:

```ts
deformation = 0.03;
```

Pode existir:

```ts
interface DeformationState {
  nodes: DeformationNode[];
}
```

Ou, num modelo simplificado:

```text
contact patch
    ↓

     _____
   /       \
  /         \
 |           |
  \____ ____/
       V
```

Você guarda:

```ts
contactRadius
indentationDepth
contactArea
```

---

# 34. Área de contato

Outra variável importantíssima:

\[
A_c
\]

Quanto mais a bola deforma:

```text
área de contato ↑
```

Isso altera:

- pressão de contato;
- atrito;
- torque;
- quique;
- transferência de spin.

---

# 35. Não use FEM completo em cada bola

Aqui entra uma decisão de arquitetura importante.

Você poderia pensar:

> “Vou fazer cada bola com milhares de elementos finitos.”

Fisicamente seria maravilhoso.

Para gameplay com dezenas ou centenas de objetos, provavelmente inviável.

Eu usaria um **Reduced Order Model**.

Algo assim:

```text
dados reais / FEM offline
         ↓
gera curvas
         ↓
jogo usa modelo reduzido
```

Por exemplo, previamente calcular:

\[
F=f(\delta,\dot\delta,p)
\]

e durante o jogo apenas consultar/interpolar essa função.

Você ganha quase toda a aparência física por uma fração do processamento.

---

# 36. Eu dividiria em três níveis de simulação

Isso seria muito bom para sua engine.

### LOD físico 0 — distante

```text
Rigid sphere
mass
radius
basic drag
simple restitution
```

Baratíssimo.

### LOD físico 1 — gameplay

```text
nonlinear deformation
pressure
velocity-dependent restitution
spin
Magnus
rolling
```

Provavelmente usado na maior parte do tempo.

### LOD físico 2 — impacto importante

Quando estiver:

```text
chute
rebote
slow motion
close-up
```

ativa:

```text
local deformation
contact patch
layer response
nonlinear pressure
advanced friction
```

Isso permitiria colocar muita física sem destruir a performance.

---

# Uma `BallDefinition` que eu usaria

Algo próximo disso:

```ts
interface BallDefinition {
  identity: BallIdentity;

  geometry: {
    radius: number;
    dimensions: Vec3;
    volume: number;
    sphericity: number;
  };

  mass: {
    total: number;
    centerOfMass: Vec3;
    inertiaTensor: Mat3;
  };

  layers: BallLayer[];

  gas?: {
    type: "air" | "nitrogen";
    referencePressure: number;
    referenceTemperature: number;
    leakageRate: number;
  };

  structure: {
    compressionCurve: Curve;
    unloadingCurve: Curve;
    dampingCurve: Curve;
    maxElasticDeformation: number;
  };

  surface: {
    roughness: number;
    hardness?: number;

    panelCount?: number;

    seamLength?: number;
    seamWidth?: number;
    seamDepth?: number;
  };

  contact: {
    frictionModel: string;
    restitutionModel: string;
    rollingResistanceModel: string;
  };

  aerodynamics: {
    dragVsReynolds: Curve;
    liftVsSpin: Curve;
    rotationalDrag: Curve;
  };

  thermal: {
    thermalExpansion: number;
    heatCapacity: number;
  };

  environment: {
    waterAbsorption: number;
  };

  durability: {
    wearRate: number;
    fatigueRate: number;
    punctureResistance: number;
  };
}
```

E separadamente:

```ts
interface BallState {
  position: Vec3;

  orientation: Quaternion;

  velocity: Vec3;

  angularVelocity: Vec3;

  pressure: number;

  temperature: number;

  deformation: DeformationState;

  waterMass: number;

  wear: number;

  damage: DamageState;
}
```

Essa separação é muito boa:

```text
BallDefinition
      │
      │ propriedades da bola
      ↓
BallState
      │
      │ situação atual
      ↓
Physics Solver
```

---

# O ponto mais importante de todos

Eu evitaria propriedades artificiais como:

```ts
bounciness: 0.8
softness: 0.4
spinPower: 0.7
```

Essas são boas para jogos arcade.

No seu simulador, seria muito mais interessante que o comportamento **emergisse das propriedades físicas**.

Por exemplo:

```text
pressão
+
geometria
+
espessura
+
Young
+
viscoelasticidade
+
massa
+
momento de inércia
+
velocidade do impacto
+
material do chão
────────────────────────
          ↓
       quique
```

Então você não precisaria dizer ao jogo:

> “bola de basquete quica muito.”

Você diria ao jogo:

> “esta é a geometria, pressão, borracha, espessura, massa e propriedades mecânicas desta bola.”

E **ela quicaria muito como consequência**.

Esse, para mim, seria o diferencial de um jogo de física de bolas verdadeiramente hyper-realista.

### Minha dica

Se você for realmente levar esse projeto adiante, eu começaria implementando apenas **6 pilares**: `mass/inertia`, `geometry`, `pressure`, `nonlinear deformation`, `viscoelastic energy loss` e `surface interaction`. Depois entraria em aerodinâmica, costuras, temperatura, água e desgaste. Esses seis primeiros já permitem que uma bola de futebol, tênis, basquete, ping-pong e Super Ball se comportem de formas radicalmente diferentes **sem criar regras especiais para cada esporte**.