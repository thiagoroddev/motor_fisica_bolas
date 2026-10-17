Sim. E aqui eu mudaria a arquitetura do projeto para pensar não em uma **“bola de vôlei programada à mão”**, mas em um **motor genérico de bolas**, em que V200W, MVA200, V5M5000, basquete, ping-pong, beisebol etc. são apenas perfis de parâmetros.

Para a bola de vôlei indoor, você já tem dados suficientes para fazer algo muito convincente.

# 1. Divida a bola em `BallProfile` + `BallState`

O `BallProfile` contém propriedades permanentes daquele modelo comercial. O `BallState` contém o que muda durante a simulação.

```
interface BallProfile {
  id: string

  // Corpo
  mass: number
  radius: number
  inertia: number

  // Pneumática
  nominalPressure: number
  minPressure: number
  maxPressure: number

  // Colisão
  restitutionCurve: Curve
  stiffnessLinear: number
  stiffnessCubic: number
  dampingScale: number

  // Contato
  friction: {
    handDry: number
    handWet: number
    wood: number
    sportFloor: number
    concrete: number
  }

  rollingResistance: number

  // Aerodinâmica
  aero: {
    dragProfile: DragProfile
    magnusScale: number
    floatProfile: FloatProfile
    spinDecayTime: number
  }
}

interface BallState {
  position: Vec3
  velocity: Vec3

  orientation: Quaternion
  angularVelocity: Vec3

  pressure: number

  wetness: number
  wear: number

  isGrounded: boolean
}
```

Essa separação vai ser extremamente útil para o tipo de jogo que você está imaginando.

O solver não sabe o que é uma V200W.

Ele apenas pergunta:

```
ball.profile.dragProfile
ball.profile.restitutionCurve
ball.profile.friction
```

Então trocar V200W por V5M5000 muda a física sem mudar o código do motor.

---

# 2. Perfil-base de uma bola de vôlei indoor

Usando os dados que levantamos:

|propriedade|valor-base|
|---|---|
|massa|`0.270 kg`|
|raio|`0.105 m`|
|diâmetro|`0.210 m`|
|inércia aproximada|`0.00199 kg·m²`|
|pressão normal|`31 kPa`|
|faixa FIVB|`29.4–31.9 kPa`|
|COR perto de 4,4 m/s|`~0.79`|
|contato com piso|`~10 ms`|
|contato de ataque com mão|`~16–27 ms`|
|força típica forte mão–bola|centenas de N|
|`Cd` antes da drag crisis|`~0.48–0.52`|
|`Cd` depois da crise|`~0.13–0.20`|

A inércia vem da aproximação de casca:

\[ I=\frac23mR^2 \]

que para:

\[ m=0.270,\quad R=0.105 \]

dá:

\[ \boxed{I\approx0.00199\ kg\,m^2} \]

É uma **DERIVAÇÃO/APROXIMAÇÃO PARA JOGO**, não uma medição da V200W.

---

# 3. O loop principal da física

Sua bola pode ter essencialmente esta sequência em cada physics tick:

```
function simulateBall(ball: Ball, env: Environment, dt: number) {
  const vAir = ball.velocity.sub(env.wind)

  applyGravity(ball, env)

  applyAerodynamicDrag(ball, vAir)
  applyMagnus(ball, vAir)
  applyFloatEffect(ball, vAir, dt)

  applySpinDecay(ball, dt)

  integrateVelocity(ball, dt)

  detectAndResolveContacts(ball, env, dt)

  applyRollingResistance(ball, dt)

  integrateTransform(ball, dt)
}
```

A ordem exata depende do motor, mas conceitualmente é isso.

---

# 4. Use timestep fixo e substeps

Isso é importante.

O contato real da bola com o piso dura algo na ordem de:

\[ \approx10\,ms \]

Se sua física roda a:

```
60 Hz
```

cada frame físico dura:

\[ 16.67\,ms \]

ou seja: **o contato inteiro pode acontecer entre dois frames**.

Para esse jogo eu miraria:

```
renderização: 60–144 Hz
physics: 120–240 Hz
```

Uma opção excelente:

```
60 Hz physics frame
4 substeps
= 240 Hz efetivos
```

Cada substep:

\[ 4.17\,ms \]

Já captura colisões muito melhor.

Também use **CCD — Continuous Collision Detection** nas bolas rápidas.

Um ataque a 25 m/s percorre:

\[ 25 \times 0.0167\approx0.42m \]

em um frame de 60 Hz.

A bola tem apenas ~21 cm de diâmetro.

Sem CCD ela pode literalmente atravessar objetos.

---

# 5. Gravidade

Nada especial:

```
function gravityForce(ball: Ball) {
  return vec3(0, -9.81 * ball.mass, 0)
}
```

\[ \mathbf F_g=m\mathbf g \]

Para modo arcade você até poderia aumentar ligeiramente a gravidade, mas eu começaria fisicamente correto.

---

# 6. Arrasto aerodinâmico

Aqui começa a parte que realmente dá personalidade à bola.

Use:

\[ \mathbf F_D= -\frac12\rho C_D A |\mathbf v_r|\mathbf v_r \]

onde:

\[ A=\pi R^2 \]

Para \(R=0.105\):

\[ A\approx0.0346m^2 \]

e:

\[ \mathbf v_r=\mathbf v_{bola}-\mathbf v_{vento} \]

No código:

```
function dragForce(ball: Ball, airVelocity: Vec3, rho: number) {
  const speed = airVelocity.length()

  if (speed < 0.001)
    return Vec3.zero()

  const area = Math.PI * ball.radius ** 2

  const cd = getDragCoefficient(
    ball,
    speed,
    airVelocity
  )

  return airVelocity
    .normalized()
    .mul(
      -0.5 *
      rho *
      cd *
      area *
      speed *
      speed
    )
}
```

---

# 7. Não use `Cd` constante

Esse é provavelmente o erro mais fácil de cometer.

Os experimentos mostraram drag crisis diferente nas três bolas.

Use como referência:

|modelo|orientação|velocidade de crise aprox.|`Cd` mínimo|
|---|---|---|---|
|V200W|A|21.8 m/s|0.17|
|V200W|B|20.3 m/s|0.15|
|MVA200|A|20.3 m/s|0.14|
|MVA200|B|23.3 m/s|0.13|
|V5M5000|A|16.5 m/s|0.16|
|V5M5000|B|21.0 m/s|0.14|

Então o `Cd` pode funcionar assim:

```
function volleyballCd(
  speed: number,
  criticalSpeed: number,
  cdMin: number
) {
  const cdLow = 0.50
  const transitionWidth = 3

  const t = smoothstep(
    criticalSpeed - transitionWidth,
    criticalSpeed + transitionWidth,
    speed
  )

  let cd = lerp(cdLow, cdMin, t)

  // pequena recuperação em velocidades altas
  cd += 0.03 * smoothstep(27, 35, speed)

  return cd
}
```

Isso custa quase nada computacionalmente.

Mas já dá uma física bem mais interessante que:

```
const Cd = 0.2
```

---

# 8. Faça a orientação da bola afetar o `Cd`

Você já tem `orientation: Quaternion`.

Então use a orientação visual real da bola.

Defina um eixo aerodinâmico local:

```
const localAeroAxis = vec3(0, 0, 1)
```

Transforme para mundo:

```
const aeroAxis =
  ball.orientation.rotate(localAeroAxis)
```

Compare com a direção do vento relativo:

```
const orientationFactor =
  Math.abs(
    dot(
      aeroAxis,
      airVelocity.normalized()
    )
  )
```

Isso resulta em:

\[ q\in[0,1] \]

Depois:

```
criticalSpeed =
  lerp(criticalSpeedA, criticalSpeedB, q)

cdMin =
  lerp(cdMinA, cdMinB, q)
```

Não é uma reprodução exata das 18 ou 8 faces.

Mas para gameplay é excelente.

E significa que a bola girando muda continuamente sua aerodinâmica.

---

# 9. Magnus

Para uma bola girando:

\[ \mathbf F_M\perp\mathbf v \]

e:

\[ \mathbf F_M\perp\boldsymbol\omega \]

A direção é:

\[ \boldsymbol\omega\times\mathbf v \]

Temos o ajuste experimental de uma bola indoor oficial:

\[ F_M = 4.1\times10^{-5} n^{0.8}V^{2.4} \]

com:

\[ n=\frac{\omega}{2\pi} \]

em rotações/s.

Então:

```
function magnusForce(ball: Ball, vAir: Vec3) {
  const speed = vAir.length()
  const omega = ball.angularVelocity.length()

  if (speed < 0.1 || omega < 0.1)
    return Vec3.zero()

  const n = omega / (2 * Math.PI)

  const magnitude =
    4.1e-5 *
    Math.pow(n, 0.8) *
    Math.pow(speed, 2.4) *
    ball.profile.aero.magnusScale

  const direction =
    cross(ball.angularVelocity, vAir)
      .normalized()

  return direction.mul(magnitude)
}
```

Esse ajuste experimental não pertence especificamente à V200W, portanto:

```
magnusScale = 1.0
```

deve ser tratado como baseline genérico.

Mais tarde você pode calibrar bolas diferentes.

---

# 10. O parâmetro de spin

Tenha sempre disponível:

\[ S=\frac{\omega R}{V} \]

```
function spinParameter(ball: Ball) {
  const speed = ball.velocity.length()

  if (speed < 0.1)
    return 0

  return (
    ball.angularVelocity.length() *
    ball.radius /
    speed
  )
}
```

Esse número é ótimo porque permite diferenciar:

```
bola praticamente sem spin
float
spin leve
topspin
spin muito forte
```

sem depender diretamente de RPM.

---

# 11. Float serve

Aqui seu jogo pode ficar muito legal.

Não modele float como:

```
random(-1, 1)
```

a cada frame.

Isso pareceria uma mosca voando.

As forças reais variam continuamente.

Use **ruído correlacionado**.

Pode ser:

```
Perlin
Simplex
Ornstein–Uhlenbeck
```

Eu prefiro OU porque ele representa uma força que deriva lentamente.

Algo como:

```
floatNoise +=
  (-floatNoise / tau) * dt
  + sigma * sqrt(dt) * randomGaussian()
```

Use:

```
tau ≈ 0.10–0.25 s
```

como **APROXIMAÇÃO PARA JOGO**.

---

# 12. Ligue o float apenas em baixa rotação

Dos experimentos:

float ≠ necessariamente spin zero.

Então:

```
function floatSpinWeight(S: number) {
  if (S <= 0.02)
    return 1

  if (S >= 0.08)
    return 0

  return 1 - smoothstep(0.02, 0.08, S)
}
```

Esses limites são **APROXIMAÇÃO PARA JOGO**.

Assim:

```
sem/quase sem rotação
→ float forte

alguma rotação
→ float parcial

topspin significativo
→ Magnus domina
```

Isso cria uma transição natural.

---

# 13. Escale o float pela velocidade

A força aerodinâmica cresce aproximadamente com:

\[ V^2 \]

Então:

```
floatAmplitude =
  measuredAmplitude *
  (speed / 15) ** 2
```

porque os dados importantes que encontramos foram medidos a aproximadamente:

\[ 15m/s \]

Use também uma janela em torno da drag crisis.

```
const crisisWeight =
  bellCurve(
    speed,
    profile.criticalSpeed,
    7
  )
```

Então:

```
Ffloat =
  noise *
  floatAmplitude *
  floatSpinWeight *
  crisisWeight
```

---

# 14. Amplitudes de float

Nos ensaios a 15 m/s apareceram flutuações aproximadamente nessa ordem:

|bola|amplitude de força útil como referência|
|---|---|
|V200W|~0.7–0.9 N|
|MVA200|~0.7–0.85 N|
|V5M5000|~0.2–0.8 N dependendo da orientação|

Para gameplay eu não começaria aplicando 100% disso.

Use:

```
floatGain = 0.5
```

por exemplo.

Então V200W começaria aproximadamente em:

```
0.35–0.45 N efetivos a 15 m/s
```

Se ficar fraco visualmente, aumente.

Se parecer sobrenatural, reduza.

---

# 15. O float também deve depender da orientação

A V5M5000 é o exemplo mais interessante.

Uma orientação apresentou aproximadamente:

```
SD lateral ≈ 0.19 N
```

outra:

```
≈ 0.80 N
```

Mais de quatro vezes a diferença.

Então:

```
floatAmplitude =
  lerp(
    amplitudeOrientationA,
    amplitudeOrientationB,
    orientationFactor
  )
```

Isso significa que duas bolas com:

```
mesma velocidade
mesmo spin
mesmo modelo
```

podem fazer trajetórias diferentes simplesmente porque saíram da mão com os painéis orientados de outra maneira.

Isso é exatamente o tipo de coisa que deixa um sandbox físico interessante.

---

# 16. COR dependente da velocidade

Não faça:

```
restitution = 0.8
```

Use uma curva.

Eu começaria com esta **APROXIMAÇÃO PARA JOGO**:

|velocidade normal|COR|
|---|---|
|1 m/s|0.84|
|4.4 m/s|0.79|
|10 m/s|0.74|
|20 m/s|0.68|
|30 m/s|0.64|

O ponto em aproximadamente:

```
4.4 m/s -> ~0.78–0.81
```

é sustentado pelo ensaio de rebote FIVB.

Os demais servem para criar uma curva fisicamente plausível baseada na tendência experimental observada.

```
function restitutionFromSpeed(vn: number) {
  return sampleCurve([
    [1, 0.84],
    [4.4, 0.79],
    [10, 0.74],
    [20, 0.68],
    [30, 0.64],
  ], vn)
}
```

---

# 17. Faça o COR depender da pressão

Adicione:

```
function pressureRestitutionScale(
  pressureKPa: number
) {
  const pRef = 31

  return clamp(
    1 + 0.77 * (pressureKPa / pRef - 1),
    0.75,
    1.08
  )
}
```

Então:

```
e =
  restitutionFromSpeed(normalSpeed) *
  pressureRestitutionScale(ball.pressure)
```

Isso é uma **APROXIMAÇÃO PARA JOGO baseada na tendência medida em bola indoor genérica**.

Não é curva específica da V200W.

---

# 18. A colisão normal

Para um piso parado:

\[ J_n=-m(1+e)v_n \]

Para colisão entre dois corpos:

\[ J_n= -\frac{(1+e)v_n} { 1/m_1+ 1/m_2+ \text{termos rotacionais} } \]

Se estiver usando PhysX, Jolt, Bullet, Godot Physics etc., o solver já faz grande parte disso.

Seu trabalho seria principalmente fornecer:

```
restitution
friction
mass
inertia
```

corretos.

---

# 19. Velocidade no ponto de contato

Essa função é fundamental.

Não use apenas a velocidade do centro da bola.

O ponto da superfície está se movendo devido à rotação:

\[ \boxed{ \mathbf v_c= \mathbf v+ \boldsymbol\omega\times\mathbf r } \]

```
function pointVelocity(
  ball: Ball,
  contactPoint: Vec3
) {
  const r =
    contactPoint.sub(ball.position)

  return ball.velocity.add(
    cross(ball.angularVelocity, r)
  )
}
```

Isso permite que o motor entenda corretamente:

```
topspin
backspin
sidespin
bola rolando
bola escorregando
```

---

# 20. Atrito e transferência de spin

Calcule a velocidade tangencial relativa:

\[ \mathbf v_t= \mathbf v_{rel} - (\mathbf v_{rel}\cdot\mathbf n)\mathbf n \]

O atrito tenta reduzir \(v_t\).

Mas limite:

\[ |J_t|\le\mu J_n \]

Isso é Coulomb.

Depois aplique o torque:

\[ \Delta\boldsymbol\omega= I^{-1} (\mathbf r\times\mathbf J_t) \]

Resultado:

uma colisão oblíqua pode naturalmente:

```
gerar spin
remover spin
inverter parte do spin
alterar ângulo de rebote
```

Sem precisar programar cada caso manualmente.

---

# 21. Atrito inicial para tuning

Não temos coeficientes experimentais específicos publicados para V200W/V5M5000 nessas superfícies.

Então eu começaria com **APROXIMAÇÕES PARA JOGO**:

|contato|μ estático|μ dinâmico|
|---|---|---|
|mão seca|0.60|0.45|
|mão suada|0.40|0.30|
|madeira|0.35|0.25|
|piso esportivo|0.45|0.30|
|concreto|0.55|0.40|

Depois você calibra perceptualmente.

---

# 22. Colisão com a mão

Não crie uma função completamente diferente para a mão.

Ela também deve ser um corpo em movimento.

Calcule:

\[ v_{rel}= v_{bola,ponto}-v_{mão,ponto} \]

Então resolva a colisão normalmente.

Mas para gameplay você pode adicionar um componente de **golpe intencional**.

Por exemplo:

```
interface HitInput {
  handVelocity: Vec3
  contactPoint: Vec3

  power: number
  spinIntent: Vec3

  technique:
    | "set"
    | "forearm"
    | "floatServe"
    | "topspinServe"
    | "spike"
}
```

---

# 23. O golpe pode gerar impulso-alvo

Para atingir uma velocidade desejada:

\[ \mathbf J= m( \mathbf v_{target}- \mathbf v ) \]

```
function impulseForTargetVelocity(
  ball: Ball,
  targetVelocity: Vec3
) {
  return targetVelocity
    .sub(ball.velocity)
    .mul(ball.mass)
}
```

Isso permite colocar limites realistas.

Por exemplo, para ataque/saque forte:

```
~20–25 m/s
```

é um excelente intervalo.

Nos dados reais de V5M5000 apareceram aproximadamente:

```
22–24 m/s
```

em ataques/saques fortes.

---

# 24. Contato mão–bola não deve ser instantâneo visualmente

Use aproximadamente:

\[ 16\text{–}27ms \]

para um ataque forte.

Você não precisa realmente prender a bola por 25 ms fisicamente.

Pode usar:

```
contactVisualTime = 20 ms
```

para:

```
squash
movimento da mão
efeito sonoro
animação
```

enquanto o solver aplica o impulso.

---

# 25. Deformação da bola

Aqui eu não usaria soft body.

Faça um Rigidbody esférico perfeito.

E calcule uma **deformação virtual**:

\[ F(x)=k_1x+k_3x^3 \]

Comece com:

\[ k_1=20\,000N/m \]\[ k_3=3\times10^7N/m^3 \]

Então:

|compressão|força aproximada|
|---|---|
|5 mm|104 N|
|10 mm|230 N|
|15 mm|401 N|
|20 mm|640 N|

Isso é **APROXIMAÇÃO PARA JOGO**.

O ponto de aproximadamente 400 N fica coerente com a região do ensaio FIVB.

---

# 26. Pressão também altera rigidez

Faça:

\[ s_p= 0.4+ 0.6\frac{p}{31} \]

Então:

\[ F(x,p)= s_p (k_1x+k_3x^3) \]

Código:

```
function compressionForce(
  x: number,
  pressure: number
) {
  const k1 = 20_000
  const k3 = 30_000_000

  const pressureScale =
    0.4 + 0.6 * pressure / 31

  return pressureScale *
    (k1 * x + k3 * x ** 3)
}
```

Isso faz uma bola murcha:

```
deformar mais
quicar menos
parecer mais pesada/borrachuda
```

sem simular o bladder.

---

# 27. Deformação visual

O collider continua esférico.

A malha pode sofrer:

```
scaleY = 1 - squash
scaleX = 1 + squash * 0.5
scaleZ = 1 + squash * 0.5
```

na direção do contato.

Depois retorna por uma mola visual.

Isso vende muito bem a colisão.

O jogador vê a bola comprimindo.

O solver continua estável.

---

# 28. Rolamento

Quando:

```
velocidade normal < 0.2 m/s
```

e a bola permanece em contato:

considere que entrou em estado de rolling.

Para rolling puro:

\[ v=\omega R \]

Pode medir o slip:

```
slip =
  linearSpeed -
  angularSpeed * radius
```

Se `slip ≈ 0`, ela está rolando.

---

# 29. Resistência ao rolamento

Não temos dados específicos da V200W.

Então use tuning:

```
madeira:
Crr ≈ 0.015

piso esportivo:
Crr ≈ 0.025

piso áspero:
Crr ≈ 0.03
```

Uma aproximação:

\[ F_{rr}=C_{rr}mg \]

ou simplesmente:

```
velocity *= exp(-rollingDamping * dt)
```

quando estiver em rolling.

---

# 30. Spin decay no ar

Não temos curva experimental específica confiável.

Então:

\[ \omega(t)= \omega_0e^{-t/\tau} \]

Use:

```
tau = 10–15 s
```

como **APROXIMAÇÃO PARA JOGO**.

Código:

```
omega *= Math.exp(-dt / spinDecayTime)
```

Como um voo dura normalmente menos de 2 segundos, o spin não some magicamente no meio do ar.

---

# 31. Pressão pode ser uma propriedade dinâmica

Isso é muito interessante para sandbox.

```
interface BallState {
  pressure: number
}
```

Agora o jogador poderia:

```
encher a bola
esvaziar
furar
aquecer
resfriar
```

e a mesma bola muda de comportamento.

A pressão afeta:

\[ e(v,p) \]

e:

\[ k(x,p) \]

Isso já produz mudanças bem perceptíveis.

---

# 32. Perda de pressão

A homologação FIVB permite no máximo aproximadamente:

\[ 10\% \]

em:

\[ 72h \]

de teste.

Se quiser usar esse limite como pior caso:

\[ p(t)=p_0e^{-\lambda t} \]

com:

\[ \lambda\approx4.06\times10^{-7}s^{-1} \]

equivalente a aproximadamente:

\[ 0.146\%\ /\ hora. \]

Mas eu só ligaria isso em:

```
modo sobrevivência
simulação longa
bola danificada
sandbox persistente
```

Durante uma partida normal é desnecessário.

---

# 33. Colisão bola–bola

Seu jogo sandbox provavelmente permitirá isso.

Use exatamente o mesmo solver.

Para duas bolas:

```
relativeVelocity =
  velocityAtContact(ballA) -
  velocityAtContact(ballB)
```

Calcule:

```
normal impulse
tangential impulse
angular impulse
```

O COR pode ser combinado:

```
e = Math.min(eA, eB)
```

ou:

```
e = Math.sqrt(eA * eB)
```

Eu prefiro a média geométrica.

---

# 34. Bola contra objetos móveis

É aqui que o estilo Besiege começa a aparecer.

Imagine:

```
roda giratória
pá
martelo
catapulta
esteira
ventilador
robô
parede móvel
canhão de bolas
```

Você não cria códigos especiais.

Só precisa da velocidade do objeto no ponto de contato:

\[ v_{obj,p}= v_{obj}+ \omega_{obj}\times r \]

E então:

\[ v_{rel}= v_{bola,p}- v_{obj,p} \]

O sistema de impulsos resolve o resto.

Isso é extremamente poderoso.

---

# 35. Perfil das três bolas

Eu criaria algo assim.

### V200W

```
V200W = {
  mass: 0.270,
  radius: 0.105,
  inertia: 0.00199,

  nominalPressure: 31,

  drag: {
    criticalA: 21.8,
    criticalB: 20.3,
    cdMinA: 0.17,
    cdMinB: 0.15
  },

  float: {
    amplitudeA: 0.8,
    amplitudeB: 0.88
  }
}
```

Características perceptuais:

**aerodinâmica relativamente consistente entre orientações, float forte e moderno.**

---

### MVA200

```
MVA200 = {
  mass: 0.270,
  radius: 0.105,
  inertia: 0.00199,

  nominalPressure: 31,

  drag: {
    criticalA: 20.3,
    criticalB: 23.3,
    cdMinA: 0.14,
    cdMinB: 0.13
  },

  float: {
    amplitudeA: 0.73,
    amplitudeB: 0.84
  }
}
```

Características:

**mais dependente da orientação e com grande dispersão de float observada experimentalmente.**

---

### V5M5000

```
V5M5000 = {
  mass: 0.270,
  radius: 0.105,
  inertia: 0.00199,

  nominalPressure: 31,

  drag: {
    criticalA: 16.5,
    criticalB: 21.0,
    cdMinA: 0.16,
    cdMinB: 0.14
  },

  float: {
    amplitudeA: 0.19,
    amplitudeB: 0.80
  }
}
```

Características:

**superfície honeycomb com diferença aerodinâmica enorme dependendo da orientação.**

Isso pode criar uma bola extremamente interessante num sandbox.

---

# 36. A arquitetura que eu faria

O seu sistema poderia ficar assim:

```
BallPhysics
│
├── BallProfile
│   ├── VolleyballV200W
│   ├── VolleyballMVA200
│   ├── VolleyballV5M5000
│   ├── Basketball
│   ├── TennisBall
│   ├── Baseball
│   └── PingPongBall
│
├── BallState
│
├── Aerodynamics
│   ├── Drag
│   ├── Magnus
│   ├── Float
│   └── Wind
│
├── Collision
│   ├── NormalImpulse
│   ├── FrictionImpulse
│   ├── SpinTransfer
│   └── Deformation
│
├── GroundInteraction
│   ├── Bounce
│   ├── Slip
│   ├── Roll
│   └── RollingResistance
│
└── Environment
    ├── Gravity
    ├── AirDensity
    ├── Wind
    └── SurfaceMaterial
```

Esse desenho é muito mais interessante para o projeto que criar um sistema separado para cada esporte.

---

# As variáveis realmente indispensáveis

Se eu tivesse que fazer o **MVP**, colocaria somente estas:

|grupo|variável|
|---|---|
|geometria|`mass`, `radius`, `inertia`|
|estado|`position`, `velocity`, `orientation`, `angularVelocity`|
|pneumática|`pressure`|
|colisão|`restitutionCurve(v,p)`|
|contato|`friction(material)`|
|aerodinâmica|`Cd(v,orientation)`|
|rotação|`magnus(ω,v)`|
|float|`floatForce(v,ω,orientation,time)`|
|chão|`rollingResistance`|

E as funções fundamentais seriam:

```
getRestitution(vNormal, pressure)

getStiffness(compression, pressure)

getDragCoefficient(
  speed,
  orientation
)

computeDrag()

computeMagnus()

computeFloatForce()

resolveNormalCollision()

resolveFrictionImpulse()

transferSpin()

computeRollingResistance()

updatePressure()
```

Com isso você já consegue simular de forma convincente:

**lançamento → voo → topspin → sidespin → float → choque na parede → quique no chão → escorregamento → geração de spin → rolamento → parada**, além de golpes de personagens e mecanismos construídos pelo jogador.

E o mais interessante para sua ideia de um **“Besiege de esportes com bolas”** é que essa mesma arquitetura escala muito bem: uma bola de ping-pong muda drasticamente `mass`, `inertia`, `Cd`, Magnus e bounce; uma de beisebol muda `Cd`, seams, spin e contato; basquete muda pressão, deformação e restitution. O solver continua sendo praticamente o mesmo.

**Dica:** eu começaria implementando somente **V200W + piso plano + parede + lançador ajustável + controle de spin + vento**. Faça uma tela de laboratório mostrando velocidade, RPM, `Cd`, COR, força Magnus e força float em tempo real. Quando essa bola estiver convincente, transformar o sistema num motor genérico para dezenas de bolas ficará muito mais fácil.