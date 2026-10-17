Sim. A partir da `BasketballPhysics_Default_v1` que sintetizamos, eu faria uma implementação **bem mais simples que a física real**, mas preservando exatamente as coisas que o jogador percebe: quique variável, bola murcha/cheia, spin, grip, derrapagem, rolamento, arrasto, vento e Magnus.

O princípio seria este:

> **no ar:** rigid body + drag + Magnus + spin decay.  
> **na colisão:** impulsos normal e tangencial + COR + atrito + pressão.  
> **a deformação física real não precisa ser integrada.**

---

# 1. Estrutura mínima da bola

Eu separaria **propriedades fixas** e **estado atual**.

## `BasketballPhysics`

```
type BasketballPhysics = {
    // Geometria / massa
    mass: number;              // kg
    radius: number;            // m
    inertia: number;           // kg·m²

    // Pneumática
    referencePressure: number; // kPa gauge
    pressure: number;          // kPa gauge

    // Contato
    referenceStiffness: number;// N/m
    damping: number;           // N·s/m

    // Aerodinâmica
    airDensity: number;        // kg/m³
    spinDecayAir: number;      // s^-1

    // limites
    maxCompression: number;    // m
    maxCOR: number;
    minCOR: number;
};
```

Configuração inicial:

```
const basketballPhysics: BasketballPhysics = {
    mass: 0.600,
    radius: 0.120,
    inertia: 0.00544,

    referencePressure: 55.0, // ≈ 8 psi
    pressure: 55.0,

    referenceStiffness: 45_000,
    damping: 18.0,

    airDensity: 1.225,
    spinDecayAir: 0.03,

    maxCompression: 0.025,

    minCOR: 0.68,
    maxCOR: 0.91,
};
```

---

# 2. Estado atual

Essas são as variáveis que mudam durante a simulação:

```
type BasketballState = {
    position: Vec3;

    velocity: Vec3;
    acceleration: Vec3;

    orientation: Quaternion;

    angularVelocity: Vec3;
    angularAcceleration: Vec3;

    force: Vec3;
    torque: Vec3;

    grounded: boolean;

    currentMaterial: MaterialPhysics | null;
};
```

Então temos:

\[ \mathbf x \]

posição,

\[ \mathbf v \]

velocidade linear,

\[ \mathbf a \]

aceleração,

\[ q \]

orientação,

e

\[ \boldsymbol\omega \]

velocidade angular.

---

# 3. Materiais do mundo

Não colocaria um único atrito dentro da bola.

O que interessa é:

\[ \text{bola} \leftrightarrow \text{material} \]

Crie:

```
type MaterialPhysics = {
    staticFriction: number;
    dynamicFriction: number;

    rollingResistance: number;

    restitutionScale: number;
};
```

Um conjunto inicial:

|superfície|μ estático|μ cinético|Crr|restitutionScale|
|---|---|---|---|---|
|parquet/madeira seca|**0,85**|**0,65**|**0,025**|1,00|
|madeira molhada|**0,55**|**0,40**|0,025|0,98|
|concreto|**0,80**|**0,60**|**0,045**|0,92|
|piso esportivo sintético|**0,95**|**0,72**|**0,030**|0,97|
|borracha|**1,05**|**0,78**|**0,035**|0,94|
|vidro/backboard|**0,60**|**0,45**|—|1,00|
|aro/metal|**0,50**|**0,38**|—|0,95|

Esses números são o ponto perfeito para depois fazer _game tuning_.

---

# 4. Gravidade

Cada passo de física:

\[ \mathbf F_g=m\mathbf g \]

com:

\[ \mathbf g=(0,-9,81,0) \]

se Y for vertical.

```
function gravityForce(mass: number): Vec3 {
    return new Vec3(0, -9.81 * mass, 0);
}
```

---

# 5. Movimento linear

Some todas as forças:

\[ \mathbf F = \mathbf F_g+ \mathbf F_D+ \mathbf F_M+ \cdots \]

Então:

\[ \mathbf a=\frac{\mathbf F}{m} \]

e use Euler semi-implícito:

```
state.acceleration =
    state.force / physics.mass;

state.velocity +=
    state.acceleration * dt;

state.position +=
    state.velocity * dt;
```

Eu usaria **semi-implicit Euler** porque é barato e suficientemente estável.

---

# 6. Movimento rotacional

Como estamos tratando a bola como quase isotrópica:

\[ I_x=I_y=I_z=0,00544 \]

Logo:

\[ \boldsymbol\alpha= \frac{\boldsymbol\tau}{I}. \]

```
state.angularAcceleration =
    state.torque / physics.inertia;

state.angularVelocity +=
    state.angularAcceleration * dt;
```

Depois atualiza o quaternion:

```
state.orientation =
    integrateQuaternion(
        state.orientation,
        state.angularVelocity,
        dt
    );
```

Você não precisa de um tensor de inércia complexo para uma basketball.

---

# 7. Vento

Tenha uma variável global ou regional:

```
type Environment = {
    gravity: Vec3;
    windVelocity: Vec3;
    airDensity: number;
};
```

A aerodinâmica vê:

\[ \boxed{ \mathbf v_{rel}= \mathbf v-\mathbf v_{wind} } \]

e não simplesmente a velocidade da bola.

Exemplo:

```
const relativeAirVelocity =
    state.velocity - environment.windVelocity;
```

Isso permite vento lateral, frontal, rajadas etc.

---

# 8. Resistência do ar

A área frontal:

\[ A=\pi R^2 \]

Com:

\[ R=0,12 \]

temos:

\[ A\approx0,0452\,m^2. \]

Força de arrasto:

\[ \boxed{ \mathbf F_D= -\frac12\rho A C_D(v) |\mathbf v_{rel}| \mathbf v_{rel} } \]

---

# 9. `CD` dependente da velocidade

Não usaria \(C_D\) constante.

Nossa curva representativa:

```
function dragCoefficient(speed: number): number {

    if (speed <= 4.0)
        return 0.52;

    if (speed >= 7.0)
        return 0.36;

    const t =
        smoothstep(4.0, 7.0, speed);

    return lerp(
        0.52,
        0.36,
        t
    );
}
```

Assim temos aproximadamente:

|velocidade|CD|
|---|---|
|0–4 m/s|0,52|
|5 m/s|~0,48|
|6 m/s|~0,40|
|≥7 m/s|0,36|

É extremamente barato.

---

# 10. Força de drag

```
function calculateDrag(
    velocity: Vec3,
    wind: Vec3,
    radius: number,
    pressureKPa: number
): Vec3 {

    const vr =
        velocity - wind;

    const speed =
        length(vr);

    if (speed < 0.01)
        return Vec3.zero;

    const area =
        Math.PI * radius * radius;

    let Cd =
        dragCoefficient(speed);

    Cd *= pressureDragFactor(
        pressureKPa,
        speed
    );

    return (
        -0.5 *
        1.225 *
        area *
        Cd *
        speed *
        vr
    );
}
```

Observe o truque:

\[ |\mathbf v|\mathbf v \]

já produz \(v^2\) e mantém a direção.

---

# 11. Pressão alterando levemente o drag

Opcional, porque é um refinamento:

```
function pressureDragFactor(
    pressureKPa: number,
    speed: number
): number {

    if (speed >= 10)
        return 1;

    const underInflation =
        clamp(
            (55 - pressureKPa) / 25,
            0,
            1
        );

    return 1 +
        0.08 * underInflation;
}
```

Uma bola muito murcha passa a ter um pouco mais de resistência.

Se pressão não for mecânica importante no gameplay, pode remover isso.

---

# 12. Efeito Magnus

Use o parâmetro de spin:

\[ \boxed{ S= \frac{\omega R}{v} } \]

e:

\[ C_L= \min(0,25,\;0,60S). \]

Esses números são **calibração de jogo**, porque ainda faltam boas medidas específicas de basketball girando em túnel de vento.

```
function liftCoefficient(
    omega: number,
    speed: number,
    radius: number
): number {

    if (speed < 0.5)
        return 0;

    const S =
        omega * radius / speed;

    return clamp(
        0.60 * S,
        0,
        0.25
    );
}
```

---

# 13. Direção do Magnus

A direção vem de:

\[ \boxed{ \boldsymbol\omega \times \mathbf v_{rel} } \]

Então:

```
function calculateMagnus(
    velocity: Vec3,
    omega: Vec3,
    wind: Vec3,
    radius: number
): Vec3 {

    const vr =
        velocity - wind;

    const speed =
        length(vr);

    const spin =
        length(omega);

    if (speed < 0.5 ||
        spin < 0.01)
        return Vec3.zero;

    const Cl =
        liftCoefficient(
            spin,
            speed,
            radius
        );

    const magnusDirection =
        normalize(
            cross(omega, vr)
        );

    const area =
        Math.PI *
        radius *
        radius;

    const force =
        0.5 *
        1.225 *
        area *
        Cl *
        speed *
        speed;

    return magnusDirection * force;
}
```

Isso automaticamente cria curva para:

- topspin;
- backspin;
- sidespin.

---

# 14. Perda gradual do spin no ar

Não precisa simular camada limite giratória.

Use decaimento exponencial:

\[ \boxed{ \omega(t+\Delta t) = \omega(t)e^{-\lambda\Delta t} } \]

com:

\[ \lambda=0,03\,s^{-1}. \]

```
function applyAirSpinDecay(
    omega: Vec3,
    dt: number
): Vec3 {

    return omega *
        Math.exp(-0.03 * dt);
}
```

Isso é pequeno propositalmente.

A maior perda de spin acontece **nas colisões**, não no voo.

---

# 15. Pressão → rigidez

Use:

\[ \boxed{ k(P)= 45\,000 \left( \frac{P}{55} \right)^{0,33} } \]

```
function stiffness(
    pressureKPa: number
): number {

    const P =
        Math.max(
            pressureKPa,
            5
        );

    return (
        45_000 *
        Math.pow(
            P / 55,
            0.33
        )
    );
}
```

Exemplo:

|pressão|k|
|---|---|
|30 kPa|~36,8 kN/m|
|40 kPa|~40,5 kN/m|
|**55 kPa**|**45 kN/m**|
|70 kPa|~48,7 kN/m|

É uma curva leve e perceptível.

---

# 16. COR dependente da velocidade

Nossa curva base:

```
const corCurve = [
    [0.0,  0.88],
    [2.0,  0.88],
    [3.0,  0.82],
    [4.0,  0.80],
    [6.0,  0.76],
    [10.0, 0.72],
];
```

Interpolação linear.

```
function velocityCOR(
    impactSpeed: number
): number {

    return piecewiseLinear(
        impactSpeed,
        corCurve
    );
}
```

Isso significa:

> impactos fortes dissipam proporcionalmente mais energia.

Muito útil para chutes, máquinas, explosões e engenhocas estilo _Besiege_.

---

# 17. Pressão → COR

Depois aplique uma correção:

\[ \boxed{ e(P,v)= e_v(v)+ 0,06\ln \left( \frac{P}{55} \right) } \]

```
function calculateCOR(
    normalSpeed: number,
    pressureKPa: number
): number {

    const eVelocity =
        velocityCOR(
            Math.abs(normalSpeed)
        );

    const pressureTerm =
        0.06 *
        Math.log(
            pressureKPa / 55
        );

    return clamp(
        eVelocity +
        pressureTerm,
        0.68,
        0.91
    );
}
```

Resultado qualitativo:

```
murcha  -> quica menos
normal  -> comportamento esperado
cheia   -> quica mais
```

---

# 18. Material também altera COR

Faça o valor final:

\[ \boxed{ e_{final}= e(P,v)\times e_{surface} } \]

```
e =
    calculateCOR(
        impactSpeed,
        pressure
    ) *
    material.restitutionScale;
```

Depois:

```
e = clamp(e, 0, 0.95);
```

Assim concreto, borracha, madeira etc. podem reagir de forma diferente.

---

# 19. Colisão normal

Primeiro calcule a velocidade do ponto de contato.

Para uma superfície estática:

\[ \mathbf v_c= \mathbf v+ \boldsymbol\omega \times \mathbf r \]

onde:

\[ \mathbf r=-R\mathbf n. \]

```
const r =
    -normal * radius;

const contactVelocity =
    velocity +
    cross(
        angularVelocity,
        r
    );
```

A componente normal:

\[ v_n= \mathbf v_c\cdot\mathbf n. \]

```
const vn =
    dot(
        contactVelocity,
        normal
    );
```

Se:

```
if (vn >= 0)
    return;
```

a bola já está se afastando.

---

# 20. Impulso normal

Contra um chão imóvel:

\[ \boxed{ J_n= -(1+e)m v_n } \]

```
const Jn =
    -(1 + e) *
    mass *
    vn;
```

E:

```
velocity +=
    normal *
    Jn / mass;
```

---

# 21. Colisão com objetos móveis

Para duas massas:

\[ m_{eff} = \frac{1} {\frac1{m_1}+\frac1{m_2}} \]

Logo:

\[ J_n= -(1+e)m_{eff}v_{rel,n}. \]

```
function effectiveMass(
    m1: number,
    m2: number
): number {

    return 1 /
        (
            1 / m1 +
            1 / m2
        );
}
```

Isso permite:

- bola contra personagem;
- bola contra bloco;
- duas bolas;
- bola contra objeto lançado.

Contra objeto estático:

\[ m_2\rightarrow\infty \]

então:

\[ m_{eff}=m_1. \]

---

# 22. Deformação simplificada

Não use a deformação para resolver a colisão.

Calcule apenas depois:

\[ \boxed{ \delta_{max}\approx |v_n| \sqrt{ \frac{m_{eff}}{k(P)} } } \]

```
function estimateCompression(
    impactSpeed: number,
    effectiveMass: number,
    pressure: number
): number {

    const k =
        stiffness(pressure);

    const delta =
        impactSpeed *
        Math.sqrt(
            effectiveMass / k
        );

    return clamp(
        delta,
        0,
        0.025
    );
}
```

Isso alimenta:

- squash visual;
- volume do som;
- partículas;
- intensidade de câmera;
- efeitos.

---

# 23. Amortecimento

Temos:

```
damping = 18; // N·s/m
```

Mas eu **não usaria isso diretamente na resolução do impulso** se já estiver usando COR.

Senão você faz:

1. COR perde energia;
2. damping perde energia;
3. a bola fica morta demais.

Use damping para:

```
deformação visual
oscilações da malha
som do impacto
tempo para recuperar formato
```

Por exemplo:

```
visualCompressionVelocity +=
    (
        -kVisual *
        compression
        -
        dampingVisual *
        visualCompressionVelocity
    ) * dt;
```

---

# 24. Tempo de contato visual

Pode estimar:

\[ \boxed{ t_c= \pi \sqrt{ \frac{m_{eff}}{k(P)} } } \]

Normal:

\[ t_c\approx11,5\,ms. \]

```
function contactDuration(
    effectiveMass: number,
    pressure: number
): number {

    return Math.PI *
        Math.sqrt(
            effectiveMass /
            stiffness(pressure)
        );
}
```

Não precisa realmente manter o contato físico durante esses 11 ms.

O impulso já resolveu a colisão.

---

# 25. Colisão oblíqua

Aqui entra uma das partes mais importantes para uma bola convincente.

Depois de resolver a componente normal, pegue a velocidade tangencial:

\[ \mathbf v_t= \mathbf v_c- v_n\mathbf n. \]

```
const vt =
    contactVelocity -
    normal *
    dot(
        contactVelocity,
        normal
    );
```

Isso representa a velocidade com que a superfície da bola está **raspando o chão**.

---

# 26. Atrito estático ou cinético?

Calcule quanto impulso seria necessário para zerar totalmente o slip.

Para uma esfera:

\[ \boxed{ \mathbf J_t^*= - \frac{\mathbf v_t} { \frac1m+ \frac{R^2}{I} } } \]

```
const tangentialEffectiveMass =
    1 /
    (
        1 / mass +
        radius * radius / inertia
    );

const JtRequired =
    -vt *
    tangentialEffectiveMass;
```

---

# 27. Limite de atrito

O máximo permitido pelo atrito estático:

\[ \boxed{ J_{t,max} = \mu_sJ_n } \]

Então:

```
if (
    length(JtRequired) <=
    material.staticFriction * Jn
) {

    // STICK

    Jt = JtRequired;

} else {

    // SLIP

    Jt =
        -normalize(vt) *
        material.dynamicFriction *
        Jn;
}
```

Isso é simples e extremamente poderoso.

---

# 28. Aplicar impulso tangencial

Na velocidade linear:

\[ \Delta\mathbf v= \frac{\mathbf J_t}{m}. \]

```
velocity +=
    Jt / mass;
```

Na rotação:

\[ \Delta\boldsymbol\omega= \frac{ \mathbf r\times\mathbf J_t }{I}. \]

```
angularVelocity +=
    cross(r, Jt) /
    inertia;
```

Isso automaticamente cria:

- topspin;
- backspin;
- sidespin;
- spin após quique;
- redução de spin;
- aceleração tangencial;
- perda de velocidade tangencial.

---

# 29. Exemplo intuitivo

Imagine uma bola avançando para a direita com backspin.

No ponto de contato, a superfície pode estar movendo-se:

```
para trás em relação ao chão
```

Então o atrito aponta para frente.

Resultado:

```
spin ↓
velocidade linear →
pode aumentar
```

Ou seja, energia rotacional virou energia translacional.

Esse efeito apareceu nos ensaios de impacto oblíquo que vimos.

---

# 30. Chute com spin

Você nem precisa de uma função especial de “chute”.

Qualquer força aplicada fora do centro gera torque:

\[ \boxed{ \boldsymbol\tau= \mathbf r\times\mathbf F } \]

Então:

```
function applyHit(
    force: Vec3,
    hitPoint: Vec3
) {

    const r =
        hitPoint -
        ball.position;

    ball.force += force;

    ball.torque +=
        cross(r, force);
}
```

Bateu no centro:

```
muito movimento linear
pouco spin
```

Bateu fora do centro:

```
movimento linear + spin
```

Esse único sistema serve para:

- mão;
- pé;
- martelo;
- pistão;
- raquete;
- máquina;
- explosão;
- braço de robô.

---

# 31. Rolamento

A bola está aproximadamente em rolling sem slip quando:

\[ |\mathbf v_t| < 0,05\ {\rm m/s}. \]

```
const rolling =
    length(vt) <
    0.05;
```

Quando estiver rolando, não continue usando o atrito cinético.

Use resistência ao rolamento.

---

# 32. Resistência ao rolamento

Uma versão simples:

\[ F_{rr}=C_{rr}N. \]

Com:

\[ N\approx mg \]

em chão horizontal.

Para madeira:

\[ C_{rr}=0,025. \]

Então:

\[ F_{rr} \approx 0,025(0,6)(9,81) \approx 0,147N. \]

Em vez de aplicar uma força que possa inverter a velocidade, limite a desaceleração:

```
function applyRollingResistance(
    velocity: Vec3,
    Crr: number,
    dt: number
): Vec3 {

    const horizontalSpeed =
        length(velocity);

    if (horizontalSpeed < 0.001)
        return Vec3.zero;

    const deceleration =
        Crr * 9.81;

    const newSpeed =
        Math.max(
            0,
            horizontalSpeed -
            deceleration * dt
        );

    return (
        normalize(velocity) *
        newSpeed
    );
}
```

Na prática, aplique apenas à componente tangente ao chão.

---

# 33. Manter rotação coerente no rolling

Durante rolamento puro:

\[ v=\omega R. \]

Então conforme \(v\) diminui:

\[ \omega= \frac{v}{R}. \]

Você não precisa forçar isso imediatamente.

Pode fazer uma correção suave:

```
targetOmega =
    speed / radius;

omega =
    lerp(
        omega,
        targetOmega,
        rollingCorrection * dt
    );
```

Isso evita jitter.

---

# 34. Pressão interna como variável de gameplay

Uma única propriedade:

```
pressureKPa
```

pode controlar tudo isto:

```
pressure
   │
   ├─ stiffness
   ├─ COR
   ├─ compression
   ├─ contact duration
   └─ pequeno ajuste de drag
```

Ótimo custo-benefício.

---

# 35. Bola muito murcha

Exemplo:

```
pressure = 30; // kPa
```

Resulta em:

- rigidez menor;
- COR menor;
- deformação maior;
- contato ligeiramente maior;
- arrasto ligeiramente maior.

Visualmente e mecanicamente ela parece murcha sem simular gás algum.

---

# 36. Bola muito cheia

Exemplo:

```
pressure = 70;
```

Tem:

- rigidez maior;
- deformação menor;
- COR maior;
- contato menor;
- rebound mais seco.

Perceptível imediatamente para o jogador.

---

# 37. Passo de física completo

Eu faria algo assim:

```
function physicsStep(
    ball: Basketball,
    environment: Environment,
    dt: number
) {

    ball.force = Vec3.zero;
    ball.torque = Vec3.zero;

    // 1. Gravidade
    ball.force +=
        gravityForce(ball.mass);

    // 2. Aerodinâmica
    ball.force +=
        calculateDrag(
            ball.velocity,
            environment.windVelocity,
            ball.radius,
            ball.pressure
        );

    // 3. Magnus
    ball.force +=
        calculateMagnus(
            ball.velocity,
            ball.angularVelocity,
            environment.windVelocity,
            ball.radius
        );

    // 4. Decaimento aerodinâmico do spin
    ball.angularVelocity *=
        Math.exp(
            -ball.spinDecayAir *
            dt
        );

    // 5. Integração linear
    ball.acceleration =
        ball.force /
        ball.mass;

    ball.velocity +=
        ball.acceleration *
        dt;

    ball.position +=
        ball.velocity *
        dt;

    // 6. Integração angular
    ball.angularAcceleration =
        ball.torque /
        ball.inertia;

    ball.angularVelocity +=
        ball.angularAcceleration *
        dt;

    ball.orientation =
        integrateOrientation(
            ball.orientation,
            ball.angularVelocity,
            dt
        );
}
```

---

# 38. E colisões ficam fora desse loop

O collision system chama:

```
onCollision(
    ball,
    otherBody,
    contactPoint,
    contactNormal,
    material
);
```

E aí sim fazemos:

```
relative contact velocity
        ↓
normal velocity
        ↓
COR(speed, pressure)
        ↓
normal impulse
        ↓
tangential slip
        ↓
static / kinetic friction
        ↓
tangential impulse
        ↓
linear velocity + spin
        ↓
compression visual
```

---

# 39. Pseudocódigo completo da colisão

```
function resolveBallCollision(
    ball,
    other,
    normal,
    contactPoint,
    material
) {

    const r =
        contactPoint -
        ball.position;

    // velocidade da superfície da bola
    const ballContactVelocity =
        ball.velocity +
        cross(
            ball.angularVelocity,
            r
        );

    const otherContactVelocity =
        getContactVelocity(
            other,
            contactPoint
        );

    const relativeVelocity =
        ballContactVelocity -
        otherContactVelocity;

    const vn =
        dot(
            relativeVelocity,
            normal
        );

    if (vn >= 0)
        return;

    // ---------------------
    // NORMAL
    // ---------------------

    let e =
        calculateCOR(
            Math.abs(vn),
            ball.pressure
        );

    e *=
        material.restitutionScale;

    const effectiveMassNormal =
        calculateNormalEffectiveMass(
            ball,
            other,
            contactPoint,
            normal
        );

    const Jn =
        -(1 + e) *
        vn *
        effectiveMassNormal;

    const normalImpulse =
        normal * Jn;

    applyImpulse(
        ball,
        normalImpulse,
        contactPoint
    );

    applyImpulse(
        other,
        -normalImpulse,
        contactPoint
    );

    // ---------------------
    // TANGENTE
    // ---------------------

    const tangentVelocity =
        relativeVelocity -
        normal * vn;

    if (
        length(tangentVelocity) >
        0.001
    ) {

        const JtRequired =
            calculateTangentialImpulseToStick(
                ball,
                other,
                contactPoint,
                tangentVelocity
            );

        let tangentImpulse;

        if (
            length(JtRequired) <=
            material.staticFriction *
            Jn
        ) {

            tangentImpulse =
                JtRequired;

        } else {

            tangentImpulse =
                -normalize(
                    tangentVelocity
                ) *
                material.dynamicFriction *
                Jn;
        }

        applyImpulse(
            ball,
            tangentImpulse,
            contactPoint
        );

        applyImpulse(
            other,
            -tangentImpulse,
            contactPoint
        );
    }

    // ---------------------
    // VISUAL
    // ---------------------

    ball.visualCompression =
        estimateCompression(
            Math.abs(vn),
            effectiveMassNormal,
            ball.pressure
        );
}
```

Esse já é praticamente o coração inteiro da bola.

---

# 40. O que roda a cada timestep

## Sempre

Só estas coisas:

1. gravidade;
2. vento relativo;
3. `CD(speed)`;
4. drag;
5. `CL(spinParameter)`;
6. Magnus;
7. spin decay aéreo;
8. integração linear;
9. integração angular.

Custo baixíssimo.

---

# 41. O que só roda durante colisão

Apenas quando existe contato:

1. velocidade relativa;
2. normal de contato;
3. COR;
4. impulso normal;
5. velocidade de slip;
6. lookup do material;
7. μ estático/cinético;
8. impulso tangencial;
9. alteração do spin;
10. slip/stick;
11. deformação visual;
12. som/efeitos.

Então mesmo com centenas de bolas voando, grande parte do sistema fica barata.

---

# 42. O que só roda se estiver tocando uma superfície

Quando estiver apoiada:

```
rolling detection
rolling resistance
ground contact stabilization
```

Não precisa calcular isso no ar.

---

# 43. Coisas que eu NÃO implementaria

Para esse jogo, eu descartaria:

- FEM;
- tecido real da cobertura;
- winding individual;
- bladder deformável;
- pressão dinâmica do gás a cada impacto;
- equação adiabática durante cada colisão;
- área real do footprint;
- Prony series completa;
- CFD;
- milhares de pontos de contato;
- deformação da collision mesh;
- vibrações reais dos painéis.

São interessantes cientificamente, mas péssimo retorno de gameplay/custo.

---

# 44. Frequência da física

Aqui eu daria bastante atenção.

O contato real da basketball dura aproximadamente:

\[ 11-12\,ms. \]

### 60 Hz

\[ dt=16,67\,ms. \]

O contato real é menor que um timestep.

### 120 Hz

\[ dt=8,33\,ms. \]

Muito melhor.

Eu escolheria:

\[ \boxed{120\ Hz} \]

para a simulação principal, se o orçamento permitir.

Mas como nossa colisão é **impulse-based**, 60 Hz ainda pode funcionar bem se houver **CCD**.

---

# 45. CCD é mais importante que FEM

Para um jogo cheio de:

- canhões;
- pistões;
- máquinas;
- chutes fortes;
- paredes;
- peças móveis;

implemente **Continuous Collision Detection**.

Senão uma bola rápida poderá atravessar uma placa entre dois frames.

Se tiver que escolher entre:

> deformação avançada

e

> CCD,

escolha **CCD sem pensar duas vezes**.

---

# 46. Sleep

Outra otimização importante.

Se:

```
speed < 0.02 m/s
```

e:

```
angularSpeed < 0.1 rad/s
```

por algum tempo:

```
ball.sleep();
```

Pare de atualizar:

- drag;
- Magnus;
- rotação;
- rolling resistance.

Só acorde com:

- colisão;
- força;
- movimento da superfície;
- explosão etc.

Em um jogo estilo _Besiege_, isso faz enorme diferença quando existem muitas bolas.

---

# 47. Uma arquitetura boa

Eu separaria assim:

```
Basketball
│
├── RigidbodyState
│   ├── position
│   ├── velocity
│   ├── orientation
│   └── angularVelocity
│
├── BasketballPhysics
│   ├── mass
│   ├── radius
│   ├── inertia
│   ├── pressure
│   ├── stiffness
│   ├── COR curve
│   ├── drag
│   └── Magnus
│
├── ContactModel
│   ├── normalImpulse
│   ├── tangentialImpulse
│   ├── staticFriction
│   ├── dynamicFriction
│   ├── slip / stick
│   └── rolling
│
├── Aerodynamics
│   ├── drag
│   ├── Magnus
│   └── spinDecay
│
└── Presentation
    ├── visualSquash
    ├── impactSound
    ├── particles
    └── rotationAnimation
```

Essa separação também facilita testar cada parte.

---

# 48. O mínimo absoluto para MVP

Se você quiser começar ainda menor, eu implementaria nesta ordem:

1. esfera rigid body;
2. massa + raio + inércia corretos;
3. COR dependente de velocidade;
4. materiais com atrito diferente;
5. impulso tangencial gerando spin;
6. rolling resistance;
7. drag dependente de velocidade;
8. Magnus;
9. pressão alterando COR + stiffness;
10. deformação apenas visual.

O item **5**, principalmente, é muito importante.

É ele que faz a bola deixar de parecer:

> “uma esfera que rebate”

e começar a parecer:

> **“uma bola que interage com o chão”.**

---

## `BasketballPhysics_Default_v1` resumida

```
const BasketballPhysics_Default_v1 = {

    mass: 0.600,
    radius: 0.120,
    inertia: 0.00544,

    pressureKPa: 55,

    stiffnessNPerM: 45_000,
    dampingNsPerM: 18,

    maxCompression: 0.025,

    cor: {
        min: 0.68,
        max: 0.91,

        curve: [
            [0, 0.88],
            [2, 0.88],
            [3, 0.82],
            [4, 0.80],
            [6, 0.76],
            [10, 0.72],
        ]
    },

    aerodynamics: {

        cdLow: 0.52,
        cdHigh: 0.36,

        dragTransitionStart: 4,
        dragTransitionEnd: 7,

        magnusSlope: 0.60,
        maxCL: 0.25,

        airSpinDecay: 0.03
    },

    contact: {

        staticFriction: 0.85,
        dynamicFriction: 0.65,

        rollingResistance: 0.025
    }
};
```

Com algo dessa ordem de complexidade você já consegue uma bola que reage de forma diferente quando é **arremessada, chutada com efeito, esmagada por uma máquina, lançada contra parede, quicada em parquet, rolada sobre concreto, atingida lateralmente ou soprada pelo vento**, sem precisar simular a estrutura interna da bola.

**Minha dica:** eu implementaria primeiro `normal impulse + tangential impulse + spin`. Só depois adicionaria Magnus e pressão. O sistema de **impulso tangencial com slip/stick** provavelmente vai gerar o maior salto de realismo perceptível por linha de código — e ainda poderá ser reutilizado quase inteiro para futebol, vôlei, tênis, ping-pong e as outras bolas do seu jogo.