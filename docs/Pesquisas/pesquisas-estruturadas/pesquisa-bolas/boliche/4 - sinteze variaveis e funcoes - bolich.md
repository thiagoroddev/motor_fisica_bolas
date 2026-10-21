# Variáveis e funções mínimas para `BowlingBallPhysics`

Para o seu jogo estilo **Besiege**, eu faria a bola de boliche como um **rigid body esférico com tensor de inércia anisotrópico**. Ela continua simples o bastante para rodar em tempo real, mas consegue representar:

- lançamento e arremesso;
- empurrão/chute;
- queda;
- colisão com chão, parede, objetos e outras bolas;
- deslizamento;
- rolamento;
- spin;
- hook;
- transferência `velocidade linear ↔ rotação`;
- pista seca/oleada;
- colisão forte com pinos.

A ideia principal é **não criar scripts separados para “slide”, “hook” e “roll”**. Esses comportamentos devem sair das mesmas equações de contato.

---

# 1. Estado dinâmico da bola

Essas são as variáveis que realmente mudam durante a simulação.

```
interface BowlingBallState {
  position: Vec3;
  orientation: Quat;

  linearVelocity: Vec3;   // m/s
  angularVelocity: Vec3;  // rad/s

  force: Vec3;            // N
  torque: Vec3;           // N·m

  sleeping: boolean;
}
```

## Posição

```
position: Vec3
```

Unidade:

\[ m \]

Exemplo:

```
position = [2.5, 1.0, -4.0];
```

---

# 2. Velocidade linear

```
linearVelocity: Vec3
```

Unidade:

\[ m/s \]

Por exemplo, aproximadamente 17 mph:

\[ 17\ mph\approx7,60\ m/s \]

Então:

```
linearVelocity = [0, 0, 7.6];
```

---

# 3. Orientação

Use quaternion:

```
orientation: Quat
```

Não Euler angles.

Isso evita:

- gimbal lock;
- problemas com rotação contínua;
- erros quando a bola gira milhares de graus.

---

# 4. Velocidade angular

```
angularVelocity: Vec3
```

Unidade:

\[ rad/s \]

Conversão de RPM:

\[ \omega= RPM\frac{2\pi}{60} \]

Por exemplo:

\[ 300\ RPM \]

vira:

\[ \omega \approx31,42\ rad/s \]

---

# 5. Massa

Use:

```
mass = 6.8039; // kg
inverseMass = 1 / mass;
```

Valor representativo:

\[ \boxed{6,80\ kg} \]

equivalente a uma bola de 15 lb.

---

# 6. Raio

```
radius = 0.108585; // m
```

Diâmetro:

\[ D\approx0,21717\ m \]

---

# 7. Centro de massa

Inicialmente:

```
centerOfMassLocal = [0, 0, 0];
```

Para sua primeira implementação eu **não deslocaria o centro de massa**.

A personalidade rotacional entra pelo tensor de inércia.

---

# 8. Tensor de inércia

Esse é um dos parâmetros mais importantes da bola de boliche.

```
inertiaBody = [
  0.02810, 0,       0,
  0,       0.02888, 0,
  0,       0,       0.02888
];
```

Unidade:

\[ kg\cdot m^2 \]

Também pré-calcule:

```
inverseInertiaBody
```

No mundo:

\[ I_{world} = R I_{body} R^T \]

e:

\[ I^{-1}_{world} = R I^{-1}_{body}R^T \]

onde `R` é a matriz da orientação atual.

---

# 9. Por que não usar apenas `momentOfInertia: number`

Porque uma bola real de boliche não precisa responder igual em todos os eixos.

Se você fizer:

```
I = 0.0285;
```

você perde boa parte de:

- precessão;
- axis migration;
- comportamento do core;
- track flare;
- resposta diferente dependendo do eixo.

Para basquete uma aproximação escalar seria muito mais aceitável.

Para boliche, vale muito a pena usar `Mat3`.

---

# 10. RG e differential

Você pode manter esses valores para configuração/debug:

```
lowRG = 0.064262;        // m
highRG = 0.065151;       // m

differentialRG =
  highRG - lowRG;        // 0.000889 m
```

Mas depois de gerar o tensor:

```
inertiaTensor
```

o solver não precisa ficar consultando RG a cada frame.

Ou seja:

```
RG / Differential
        ↓
gera
        ↓
Tensor de inércia
        ↓
simulação
```

---

# 11. Variáveis de contato

Eu usaria:

```
interface BowlingContactMaterial {
  restitution: number;

  staticFriction: number;
  kineticFriction: number;

  rollingResistance: number;

  stiffness?: number;
  damping?: number;
}
```

Preset inicial:

```
staticFriction = 0.22;
kineticFriction = 0.18;

rollingResistance = 0.002;

restitution = 0.40;
```

---

# 12. Pista oleada

Adicione uma variável da superfície:

```
oilLevel: number;
```

onde:

```
0 = completamente seca
1 = completamente oleada
```

Use:

```
dryFriction = 0.18;
oiledFriction = 0.04;
```

Então:

\[ \mu = \mu_{dry} + (\mu_{oil}-\mu_{dry})O \]

onde:

\[ O\in[0,1] \]

Exemplo:

```
function laneFriction(oilLevel: number) {
  return lerp(0.18, 0.04, clamp01(oilLevel));
}
```

Assim:

```
oilLevel = 0
μ = 0.18

oilLevel = 0.5
μ = 0.11

oilLevel = 1
μ = 0.04
```

Isso já produz uma diferença enorme na trajetória.

---

# 13. Gravidade

A força:

\[ \mathbf F_g=m\mathbf g \]

com:

\[ \mathbf g=(0,-9,81,0) \]

Função:

```
function applyGravity(ball: Ball) {
  ball.force += ball.mass * gravity;
}
```

Ou atualize diretamente:

\[ \mathbf v_{t+\Delta t} = \mathbf v_t+\mathbf g\Delta t \]

---

# 14. Movimento linear

Aceleração:

\[ \mathbf a= \frac{\mathbf F}{m} \]

Atualize velocidade:

\[ \mathbf v_{t+\Delta t} = \mathbf v_t+\mathbf a\Delta t \]

Depois posição:

\[ \mathbf x_{t+\Delta t} = \mathbf x_t+\mathbf v_{t+\Delta t}\Delta t \]

Eu usaria **semi-implicit Euler**.

```
velocity += acceleration * dt;
position += velocity * dt;
```

É barato e costuma ser melhor para física de jogos do que Euler explícito.

---

# 15. Movimento rotacional

Torque:

\[ \boldsymbol\tau \]

produz aceleração angular.

Na versão simples:

\[ \boldsymbol\alpha = I^{-1}\boldsymbol\tau \]

Para rigid body 3D mais correto:

\[ \dot{\boldsymbol\omega} = I^{-1} [ \boldsymbol\tau - \boldsymbol\omega\times(I\boldsymbol\omega) ] \]

Esse segundo termo:

\[ \omega\times(I\omega) \]

é importante justamente quando:

\[ I_x\neq I_y\neq I_z \]

como numa bola de boliche.

---

# 16. Atualizar orientação

Depois da velocidade angular, atualize o quaternion:

\[ \dot q= \frac12\Omega(\omega)q \]

Em código conceitual:

```
orientation +=
  0.5 * quat(0, angularVelocity) *
  orientation * dt;

orientation = normalize(orientation);
```

---

# 17. Aplicar força fora do centro

Essa função é obrigatória:

```
applyForceAtPoint(
  force: Vec3,
  worldPoint: Vec3
)
```

A força altera a translação:

\[ \mathbf F += \mathbf F_{applied} \]

e também produz torque:

\[ \boldsymbol\tau += \mathbf r\times\mathbf F \]

com:

\[ \mathbf r = \mathbf p_{contact}-\mathbf x_{CM} \]

Isso permite:

- chute fora do centro;
- pancada lateral;
- objeto batendo na bola;
- bola adquirindo spin.

---

# 18. Aplicar impulso

Para impactos rápidos, use:

```
applyImpulseAtPoint(
  impulse: Vec3,
  point: Vec3
)
```

Movimento linear:

\[ \Delta\mathbf v = \frac{\mathbf J}{m} \]

Movimento angular:

\[ \Delta\boldsymbol\omega = I^{-1} (\mathbf r\times\mathbf J) \]

Essa função sozinha já permite implementar:

- chute;
- arremesso;
- martelada;
- colisão;
- explosão;
- máquinas estilo Besiege.

---

# 19. Velocidade no ponto de contato

Esse cálculo é essencial.

Para um ponto:

\[ \mathbf r = \mathbf p-\mathbf x_{CM} \]

a velocidade é:

\[ \boxed{ \mathbf v_p = \mathbf v+ \boldsymbol\omega\times\mathbf r } \]

Não use apenas:

```
linearVelocity
```

em colisões.

Uma bola com muito spin pode ter velocidade de contato muito diferente da velocidade do centro.

---

# 20. Velocidade relativa

Se a outra superfície possui velocidade:

\[ \mathbf v_B \]

então:

\[ \mathbf v_{rel} = \mathbf v_A+ \boldsymbol\omega_A\times\mathbf r_A - \left( \mathbf v_B+ \boldsymbol\omega_B\times\mathbf r_B \right) \]

Para chão parado:

\[ \mathbf v_B=0 \]

---

# 21. Separar normal e tangencial

Normal:

\[ v_n= \mathbf v_{rel}\cdot\mathbf n \]

Tangencial:

\[ \mathbf v_t = \mathbf v_{rel} - v_n\mathbf n \]

Esse:

\[ \mathbf v_t \]

é praticamente a sua **slip velocity**.

---

# 22. Impulso normal

Para uma bola batendo num corpo rígido:

\[ J_n = -\frac{ (1+e)v_n }{ m_A^{-1}+m_B^{-1}+ D } \]

onde `D` inclui os termos de inércia rotacional.

Forma completa:

\[ D= \mathbf n\cdot [ (I_A^{-1}(r_A\times n))\times r_A + (I_B^{-1}(r_B\times n))\times r_B ] \]

Então:

```
normalImpulse = normal * Jn;
```

---

# 23. Só aplique restituição se os corpos estiverem se aproximando

Verifique:

\[ v_n<0 \]

Se:

\[ v_n\ge0 \]

os corpos já estão se separando.

Não aplique novo impulso de restituição.

Isso evita:

- jitter;
- energia artificial;
- quique infinito.

---

# 24. Atrito tangencial

Primeiro:

\[ \mathbf v_t = \mathbf v_{rel} - (\mathbf v_{rel}\cdot n)n \]

Direção:

\[ \mathbf t= \frac{\mathbf v_t}{|\mathbf v_t|} \]

Calcule o impulso necessário para cancelar o slip:

\[ J_t^* \]

Mas limite por Coulomb:

\[ |J_t| \le \mu J_n \]

Então:

\[ J_t= clamp(J_t^*,-\mu J_n,\mu J_n) \]

Esse impulso deve alterar simultaneamente:

\[ \mathbf v \]

e:

\[ \boldsymbol\omega \]

---

# 25. É daí que nasce o hook

Imagine a bola indo para frente com spin inclinado.

A velocidade no ponto de contato:

\[ \mathbf v_{contact} = \mathbf v+ \omega\times r \]

possui uma componente lateral.

O atrito atua contra essa velocidade.

Logo aparece:

\[ F_x \]

e:

\[ F_z \]

ao mesmo tempo.

Uma componente desacelera a bola.

A outra curva sua trajetória.

E o mesmo atrito gera:

\[ \tau=r\times F \]

que muda a rotação.

Resultado:

```
slide
  ↓
friction torque
  ↓
mudança de ω
  ↓
hook
  ↓
slip diminui
  ↓
roll
```

Nenhum `if (hook)` é necessário.

---

# 26. Detectar slide

Você pode calcular:

```
slipSpeed = length(tangentialRelativeVelocity);
```

Use algo como:

```
if (slipSpeed > 0.10) {
  // sliding
}
```

Não precisa mudar o solver.

É só uma classificação útil para:

- debug;
- efeitos sonoros;
- partículas;
- telemetria.

---

# 27. Detectar rolling

Quando:

\[ |\mathbf v_t|<\varepsilon \]

por exemplo:

```
slipSpeed < 0.05 // m/s
```

a bola está praticamente em rolamento sem deslizamento.

De novo:

```
rolling
```

deve ser **uma medida**, não um modo físico separado.

---

# 28. Resistência ao rolamento

Quando o slip está pequeno, aplique torque resistente:

\[ |\tau_{rr}| = C_{rr}N R \]

Com nossa bola:

\[ C_{rr}=0,002 \]

temos aproximadamente:

\[ |\tau_{rr}| \approx0,0145\ N\,m \]

Aplicação:

```
function applyRollingResistance(ball, contact) {
  const torqueDir =
    -normalize(ball.angularVelocity);

  ball.torque +=
    torqueDir * rollingTorque;
}
```

Só tome cuidado quando:

\[ |\omega|\approx0 \]

para evitar divisão por zero.

---

# 29. Melhor versão da resistência ao rolamento

Em vez de guardar:

```
rollingTorque = 0.0145;
```

eu calcularia:

```
rollingTorque =
  rollingResistance *
  normalForce *
  radius;
```

Assim funciona quando:

- a gravidade muda;
- uma máquina aperta a bola;
- ela está numa parede;
- existe força normal maior que `mg`.

---

# 30. Spin decay

No ar:

```
angularVelocity *=
  exp(-spinDecay * dt);
```

com:

```
spinDecay = 0.005;
```

Mas na pista, **não deixe spinDecay dominar**.

O comportamento principal deve vir dos torques reais:

```
friction torque
rolling resistance
impact torque
```

---

# 31. Colisão com parede

Nada especial é necessário.

Se tiver:

```
sphere ↔ plane
```

o mesmo solver funciona para:

- chão;
- parede;
- teto.

A normal muda.

Por exemplo, parede:

```
normal = [-1, 0, 0];
```

O impulso normal:

\[ J_n \]

faz a bola rebater.

O tangencial:

\[ J_t \]

altera o spin.

Assim uma bola girando quando bate numa parede pode sair em uma direção diferente de uma bola sem spin.

---

# 32. Bola contra bola

Para duas bolas:

\[ d= |\mathbf x_B-\mathbf x_A| \]

há contato se:

\[ d<R_A+R_B \]

Normal:

\[ \mathbf n= \frac{x_B-x_A}{|x_B-x_A|} \]

Penetração:

\[ \delta= R_A+R_B-d \]

Depois use o mesmo solver de impulso.

---

# 33. Bola contra caixa/objeto

Para esfera–caixa:

1. encontre o ponto da caixa mais próximo do centro da esfera;
2. calcule vetor esfera→ponto;
3. veja se a distância é menor que `R`;
4. use esse vetor para obter a normal.

Não precisa criar física especial para boliche.

---

# 34. COR por material

Eu faria um sistema:

```
interface MaterialPair {
  restitution: number;
  staticFriction: number;
  kineticFriction: number;
  rollingResistance: number;
}
```

Exemplo:

```
bowlingBall_laneDry
bowlingBall_laneOiled
bowlingBall_pin
bowlingBall_concrete
bowlingBall_steel
bowlingBall_wood
```

Assim você evita colocar:

```
ball.restitution = 0.4;
```

como se toda colisão fosse igual.

---

# 35. Bola contra pino

Use:

```
restitution ≈ 0.68
```

como primeira aproximação específica do par.

O impulso normal:

\[ J_n \]

transfere momento para o pino.

O impacto fora do centro também gera:

\[ \Delta L = r\times J \]

Então o pino:

- desliza;
- inclina;
- gira;
- bate nos outros pinos.

Não programe:

```
pin.fall();
```

A física deve derrubá-lo.

---

# 36. Rigidez e damping: cuidado importante

Você tem:

```
effectiveStiffness = 1.5e7;
normalDamping = 5.5e3;
```

Mas precisa escolher **como seu solver funciona**.

Existem duas opções.

### Solver por impulso

Use:

```
COR
normal impulse
friction impulse
```

Nesse caso você provavelmente **não precisa de `k` e `c`** para cada impacto.

### Soft-contact / penalty solver

Use algo como:

\[ F_n = k\delta+c\dot\delta \]

Nesse caso `k` e `c` entram diretamente.

**Não aplique indiscriminadamente COR + spring + damping completos ao mesmo impacto**, senão você dissipa energia duas vezes.

Para jogo indie, eu começaria com **impulse solver**.

---

# 37. Penetração

Você ainda pode fazer uma pequena correção posicional:

\[ \delta= penetration \]

Use algo como:

```
correction =
  beta *
  max(penetration - slop, 0);
```

com:

```
slop ≈ 0.001; // 1 mm
beta ≈ 0.2;
```

para impedir que a esfera afunde lentamente no chão.

---

# 38. Queda

Nenhum código especial.

Exemplo:

```
position.y = 10;
velocity = [0, 0, 0];
```

A gravidade acelera:

\[ v_y=-gt \]

e antes do impacto de 10 m:

\[ v\approx\sqrt{2gh} \]\[ v\approx14\ m/s \]

Quando bate no chão, o material pair define o quique.

Com COR baixo, ela deve:

- bater forte;
- quicar pouco;
- conservar bastante movimento horizontal se tiver;
- produzir torque dependendo do spin.

---

# 39. Chute

Chute é apenas um impulso aplicado no contato:

```
applyImpulseAtPoint(
  kickImpulse,
  footContactPoint
);
```

Se o pé acertar abaixo do centro:

\[ r\times J\neq0 \]

e a bola ganha spin.

Se atingir exatamente pelo centro:

\[ r\times J\approx0 \]

o spin adicionado é pequeno.

---

# 40. Empurrão

Empurrar é melhor modelado como força durante algum tempo:

```
applyForceAtPoint(force, point);
```

Se:

\[ F=100\ N \]

durante:

\[ 0,3s \]

o impulso total fica aproximadamente:

\[ J=F\Delta t \]\[ J=30\ N\,s \]

---

# 41. Arremesso

No lançamento, defina:

```
linearVelocity
angularVelocity
```

diretamente ou aplique impulsos.

Exemplo estilo bowling:

```
linearVelocity = [0, 0, 7.5];

angularVelocity =
  axis * 31.4; // ~300 RPM
```

Depois o solver assume.

---

# 42. Drag no ar

Só vale a pena se a bola puder viajar distâncias grandes.

\[ F_D= \frac12\rho C_DA v^2 \]

com:

```
Cd = 0.47;
airDensity = 1.225;
area = Math.PI * radius * radius;
```

Direção:

\[ -\hat v \]

Função:

```
function applyDrag(ball, airVelocity) {
  const vr =
    ball.linearVelocity - airVelocity;

  const speed = length(vr);

  if (speed < EPSILON) return;

  const area =
    Math.PI * ball.radius * ball.radius;

  const forceMagnitude =
    0.5 *
    airDensity *
    ball.dragCoefficient *
    area *
    speed * speed;

  ball.force +=
    -normalize(vr) * forceMagnitude;
}
```

Para bowling normal, você pode até desligar.

---

# 43. Magnus?

Eu **não colocaria Magnus na primeira versão da bola de boliche**.

Ela é grande e pode ter spin, então alguma força aerodinâmica transversal existe em princípio.

Mas:

- tempo de voo normal é curtíssimo;
- contato com pista domina completamente;
- não temos bons dados específicos;
- custo/complexidade não compensa.

Para arremessos estilo catapulta no seu jogo, pode entrar depois.

---

# 44. Axis tilt e axis rotation

Eu não armazenaria necessariamente essas grandezas como variáveis fundamentais.

Calcule a partir de:

```
angularVelocity
linearVelocity
orientation
```

Elas são excelentes para:

- HUD;
- telemetria;
- debug;
- comparação com bowling real.

Mas o solver precisa apenas dos vetores reais.

---

# 45. Track flare

Mesma ideia.

Não precisa ser uma “força”.

O track flare emerge da:

- orientação;
- angular velocity;
- tensor de inércia;
- torque de contato.

Se quiser visualizá-lo, registre os pontos de contato da superfície da esfera ao longo do tempo.

Assim você literalmente verá o track migrando.

---

# 46. Funções mínimas

Eu reduziria o motor da bola a estas funções principais:

```
applyForce()
applyForceAtPoint()

applyImpulse()
applyImpulseAtPoint()

applyGravity()

computeWorldInertia()

integrateLinearMotion()
integrateAngularMotion()

detectContact()

computeRelativeContactVelocity()

solveNormalImpulse()
solveFrictionImpulse()

computeSurfaceFriction()

applyRollingResistance()

applySpinDecay()

applyDrag()

correctPenetration()

updateSleepState()
```

É muito menos coisa do que parece.

---

# 47. Estrutura mínima sugerida

```
interface BowlingBallPhysics {
  // Corpo
  mass: number;
  inverseMass: number;

  radius: number;

  // Transform
  position: Vec3;
  orientation: Quat;

  // Movimento
  linearVelocity: Vec3;
  angularVelocity: Vec3;

  force: Vec3;
  torque: Vec3;

  // Inércia
  inertiaBody: Mat3;
  inverseInertiaBody: Mat3;

  // Dados físicos equivalentes
  lowRG: number;
  highRG: number;
  differentialRG: number;

  // Contato
  restitution: number;

  staticFriction: number;
  kineticFriction: number;

  oiledFriction: number;
  rollingResistance: number;

  // Opcional
  effectiveStiffness: number;
  normalDamping: number;

  // Perdas
  spinDecay: number;

  // Ar
  dragCoefficient: number;

  // Runtime
  sleeping: boolean;
}
```

---

# 48. Preset final

```
const bowlingBall: BowlingBallPhysics = {
  mass: 6.8039,
  inverseMass: 1 / 6.8039,

  radius: 0.108585,

  position: [0, 0, 0],
  orientation: quatIdentity(),

  linearVelocity: [0, 0, 0],
  angularVelocity: [0, 0, 0],

  force: [0, 0, 0],
  torque: [0, 0, 0],

  inertiaBody: mat3Diagonal(
    0.02810,
    0.02888,
    0.02888
  ),

  inverseInertiaBody: mat3Diagonal(
    1 / 0.02810,
    1 / 0.02888,
    1 / 0.02888
  ),

  lowRG: 0.064262,
  highRG: 0.065151,
  differentialRG: 0.000889,

  restitution: 0.40,

  staticFriction: 0.22,
  kineticFriction: 0.18,

  oiledFriction: 0.040,
  rollingResistance: 0.002,

  effectiveStiffness: 1.5e7,
  normalDamping: 5.5e3,

  spinDecay: 0.005,

  dragCoefficient: 0.47,

  sleeping: false
};
```

---

# 49. Ordem do `physicsStep`

Eu faria aproximadamente nesta sequência:

```
1. zerar acumuladores de força/torque

2. gravidade

3. drag opcional

4. integrar forças externas
      ↓
   atualizar v e ω

5. detectar colisões

6. para cada contato:
      calcular velocidade relativa
      calcular impulso normal
      calcular impulso tangencial
      aplicar impulsos

7. rolling resistance

8. pequeno spin decay

9. corrigir penetrações

10. integrar posição/orientação

11. atualizar sleep
```

Em um solver iterativo de contatos real, as etapas 5–8 podem ter outra organização, mas conceitualmente é isso.

---

# 50. Os cinco testes que eu usaria

Antes de adicionar mais complexidade, validaria a bola assim:

|Teste|O que observar|
|---|---|
|**Queda de 1–5 m**|quique baixo e impacto pesado|
|**Empurrão no chão**|aceleração baixa devido aos 6,8 kg|
|**Lançamento com 0 RPM**|forte slip inicial|
|**7,5 m/s + ~300 RPM em óleo→seco**|slide → hook → roll|
|**Impacto oblíquo com objeto/pino**|transferência linear + rotação|

Se esses cinco funcionarem, praticamente toda a fundação da bola de boliche já está pronta.

## O que eu considero realmente mínimo

Se quiser cortar ainda mais para uma **primeira versão indie**, os indispensáveis são:

```
position
orientation

linearVelocity
angularVelocity

mass
inverseMass

radius

inertiaTensor
inverseInertiaTensor

restitution

staticFriction
kineticFriction

oilFrictionMultiplier

rollingResistance
```

e somente estas funções:

```
integrateLinear()
integrateAngular()

applyForceAtPoint()
applyImpulseAtPoint()

contactVelocity()

solveNormalImpulse()
solveFrictionImpulse()

applyRollingResistance()
```

Com isso você já consegue uma bola de boliche **muito mais convincente do que simplesmente usar uma esfera do motor com `mass = 6.8` e friction alto**.

**Dica:** eu implementaria primeiro o contato usando **impulsos + Coulomb friction + tensor de inércia** e deixaria `stiffness/damping`, deformação real e modelo Stribeck para uma segunda versão. O ganho visual de acertar `v_contact`, torque de atrito e tensor anisotrópico é muito maior do que começar tentando simular deformação microscópica da bola.