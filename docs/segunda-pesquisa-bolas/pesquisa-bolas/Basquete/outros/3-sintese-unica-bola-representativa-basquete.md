Dá para sintetizar uma `BasketballPhysics` bem convincente sem virar uma simulação de engenharia pesada. O melhor núcleo experimental para isso é a bola NBA usada por Okubo & Hubbard: **0,591 kg, raio 0,12 m, 8 psi**, com \(C_D=0,54\), rigidez dinâmica de aproximadamente **45 kN/m**, contato de **11–12 ms** e amortecimento equivalente de **11–24 N·s/m**. Isso encaixa muito bem com a geometria/massa regulamentar de uma Size 7 e com os outros ensaios de pressão, atrito e aerodinâmica. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

A bola abaixo, porém, **não é uma Wilson, Molten ou Spalding específica**. É uma bola virtual representativa construída criticamente a partir de todas elas.

# 1. `BasketballPhysics` representativa

## Valores finais

|Parâmetro|Valor recomendado|Unidade|Faixa observada / contexto|Classificação|
|---|---|---|---|---|
|Massa|**0,600**|kg|0,580–0,620 regulamentar; 0,591–0,593 em ensaios identificados|**BASEADO EM DADOS**|
|Raio|**0,120**|m|≈0,119–0,123 pela circunferência Size 7; 0,1175 desinflada em WTB0935|**BASEADO EM DADOS**|
|Inércia|**0,00544**|kg·m²|0,005441 publicado para construção Size 7 de 600 g|**BASEADO EM DADOS**|
|Pressão|**55** / **8,0**|kPa gauge / psi|ensaios 34–69 kPa; COR explorado até 100 kPa; aero 30–60 kPa|**BASEADO EM DADOS**|
|Rigidez dinâmica|**45.000**|N/m|≈45 kN/m em impacto; 16,5–21 kN/m em análise modal diferente|**BASEADO EM DADOS**|
|Deformação típica|**≈11 mm a 3 m/s**|m|≈7–22 mm para 2–6 m/s no modelo simplificado|**DERIVADO**|
|Duração do contato|**11,5**|ms|11–12 ms medidos contra backboard; ≈15 ms em outros arranjos|**BASEADO EM DADOS**|
|COR nominal|**≈0,82**|—|≈0,79–0,90 nos impactos medidos; varia com \(v\) e \(P\)|**DERIVADO**|
|Amortecimento \(c\)|**18**|N·s/m|11–24 N·s/m|**BASEADO EM DADOS**|
|Razão de amortecimento|**≈0,055**|—|≈0,034–0,073 para \(k=45\) kN/m|**DERIVADO**|
|Atrito estático|**0,85 em madeira seca**|—|0,42–1,54 entre bolas reais em hardwood|**DERIVADO / REPRESENTATIVO**|
|Atrito cinético|**0,65 em madeira seca**|—|não medido adequadamente nos estudos encontrados|**APROXIMAÇÃO PARA JOGO**|
|Resistência ao rolamento \(C_{rr}\)|**0,025 madeira**|—|sem curva experimental model-specific|**APROXIMAÇÃO PARA JOGO**|
|\(C_D\)|**0,52 → 0,36**|—|≈0,50–0,55 baixa velocidade → 0,30–0,40 alta|**BASEADO EM DADOS**|
|\(C_L\)/Magnus|**\(C_L=\min(0,25,\;0,60S)\)**|—|nenhum \(C_L\) de basketball medido localizado|**APROXIMAÇÃO PARA JOGO**|
|Spin decay aéreo|**0,03**|s⁻¹|não quantificado experimentalmente|**APROXIMAÇÃO PARA JOGO**|

A massa/raio escolhidos ficam praticamente no meio da Size 7 real. A patente Wilson de construção multicamada fornece \(I=54,41\ \mathrm{kg\,cm^2}=0,005441\ \mathrm{kg\,m^2}\), o que é excelente como inércia representativa sem precisar fingir uma esfera maciça ou uma casca infinitamente fina. [Patentes do Google](https://patents.google.com/patent/US20160107046A1/en)

---

# 2. Pressão de referência

Use:

\[ \boxed{P_0=55\ {\rm kPa\ gauge}\approx8,0\ psi} \]

Isso coincide diretamente com a bola NBA experimental de Okubo & Hubbard, ensaiada a **8 psi**. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

Eu guardaria pressão como **manométrica**, não absoluta:

```
pressureGauge = 55_000; // Pa
```

Se algum dia precisar da absoluta:

\[ P_{abs}=P_{atm}+P_g. \]

Ao nível do mar seria aproximadamente:

\[ 156\ {\rm kPa}. \]

Mas para a mecânica simplificada da bola, use o gauge.

---

# 3. Rigidez dependente da pressão

O valor mais útil para colisão em tempo real é:

\[ \boxed{k_0=45\,000\ {\rm N/m}} \]

porque ele foi estimado a partir do **tempo real de contato bola–backboard**, e não apenas de uma análise modal. A mesma experiência mediu aproximadamente 11–12 ms de contato. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

Outro estudo encontrou aproximadamente:

- 34,47 kPa → 16,5–16,8 kN/m;
- 68,94 kPa → 20,7–21,0 kN/m,

usando outra definição/modalidade de rigidez. Portanto os valores absolutos não devem ser misturados, mas a **sensibilidade à pressão** é útil. [ResearchGate](https://www.researchgate.net/publication/390425564_Empirical_Modal_and_Theoretical_Finite_Element_Analyses_of_Basketball-Rim_Parameters_versus_Changes_in_Inflation_Pressure?utm_source=chatgpt.com)

Uma curva barata para o jogo:

\[ \boxed{ k(P)=45\,000 \left(\frac{P}{55}\right)^{0,33} } \]

com \(P\) em kPa.

Exemplos:

- 35 kPa → ≈ **38,8 kN/m**
- 55 kPa → **45,0 kN/m**
- 70 kPa → ≈ **48,7 kN/m**

Isso é uma **síntese derivada**, não uma equação publicada para uma bola específica.

---

# 4. Deformação

Para gameplay não precisa deformar malha fisicamente.

Uma aproximação de compressão máxima:

\[ \delta_{\max} \approx |v_n| \sqrt{\frac{m_{\rm eff}}{k}}. \]

Para \(m=0,60\) kg e \(k=45.000\) N/m:

|velocidade normal|deformação aproximada|
|---|---|
|2 m/s|**7 mm**|
|3 m/s|**11 mm**|
|4 m/s|**15 mm**|
|6 m/s|**22 mm**|

Em baixa pressão, deformações próximas a **2 cm** foram realmente observadas no estudo de bolas pressurizadas, então a ordem de grandeza é razoável. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

Use isso principalmente para:

- squash visual;
- som;
- partículas;
- intensidade do impacto.

Não precisa alterar centenas de vértices da bola.

---

# 5. Tempo de contato

Com mola equivalente:

\[ t_c\approx \pi\sqrt{\frac{m}{k}}. \]

Com os valores escolhidos:

\[ t_c= \pi\sqrt{\frac{0,60}{45000}} \approx0,0115\,s. \]

Ou:

\[ \boxed{t_c\approx11,5\ {\rm ms}} \]

que praticamente coincide com os **11–12 ms medidos experimentalmente**. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

Essa coincidência é ótima para nosso modelo.

---

# 6. Amortecimento

Os impactos medidos deram aproximadamente:

- **24 N·s/m**;
- **19 N·s/m**;
- **11 N·s/m**,

dependendo das condições de velocidade/spin. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

Use:

\[ \boxed{c=18\ {\rm N\,s/m}} \]

como centro representativo.

Para referência:

\[ \zeta= \frac{c}{2\sqrt{km}} \]

dá:

\[ \boxed{\zeta\approx0,055}. \]

Mas tem uma regra importante:

> Se seu motor já resolve o impacto usando **COR**, não use ao mesmo tempo esse damping para retirar novamente toda a energia.

Senão você dissipa energia duas vezes.

Minha recomendação:

- **COR controla o rebote físico**;
- \(k\) e \(c\) controlam principalmente deformação visual, tempo de contato e efeitos especiais.

---

# 7. COR dependente da velocidade

Nos testes de Okubo & Hubbard, combinações normalizadas de velocidade antes/depois deram aproximadamente:

- \(1,92\rightarrow1,73\) m/s → \(e≈0,90\)
- \(2,30\rightarrow1,92\) → \(e≈0,835\)
- \(3,02\rightarrow2,40\) → \(e≈0,795\)

sob diferentes condições de spin. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

Além disso, o estudo de Georgallas mostra claramente que **COR aumenta com pressão**. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

Para uma bola virtual eu usaria esta curva deliberadamente simples:

|impacto normal|COR recomendado|
|---|---|
|≤2 m/s|**0,88**|
|3 m/s|**0,82**|
|4 m/s|**0,80**|
|6 m/s|**0,76**|
|≥10 m/s|**0,72**|

Interpolação linear entre pontos.

```
function baseCOR(speed: number): number {
    return piecewiseLinear(speed, [
        [0.0, 0.88],
        [2.0, 0.88],
        [3.0, 0.82],
        [4.0, 0.80],
        [6.0, 0.76],
        [10.0, 0.72],
    ]);
}
```

### Pressão

Adicione uma correção pequena:

\[ e(P,v)= \operatorname{clamp} \left[ e_v(v)+ 0,06\ln\left(\frac{P}{55}\right), 0,68,\, 0,91 \right]. \]

Esse coeficiente `0.06` é **calibração para jogo baseada na tendência experimental**, não ajuste publicado.

Assim bola murcha perde rebound sem criar mudanças absurdas.

---

# 8. Atrito: não existe um único valor

Os ensaios de quatro bolas Size 7 encontraram em **hardwood seco**:

\[ \mu_s=0,42\rightarrow1,54 \]

dependendo fortemente da cobertura.

Com solução salina, uma bola sintética caiu de **1,54 para 0,57**, enquanto a bola de couro permaneceu perto de **0,42**. [ResearchGate](https://www.researchgate.net/publication/226716252_Determining_Friction_Coefficients_for_Round_Balls_Comparing_Basketballs_P213)

Então uma bola virtual neutra deve ficar no meio, não em um extremo.

## Perfis recomendados

|Superfície|\(\mu_s\)|\(\mu_k\)|\(C_{rr}\)|Origem|
|---|---|---|---|---|
|madeira/parquet seco|**0,85**|**0,65**|**0,025**|estático baseado em dados; demais calibrados|
|madeira molhada|**0,55**|**0,40**|0,025|tendência experimental|
|vidro/backboard|**0,60**|**0,45**|—|estático baseado em dados|
|metal/aro|**0,50**|**0,38**|—|dados antigos dão ≈0,5|
|piso sintético esportivo|**0,95**|**0,72**|**0,030**|aproximação para jogo|
|borracha|**1,05**|**0,78**|**0,035**|aproximação para jogo|
|concreto seco|**0,80**|**0,60**|**0,045**|aproximação para jogo|

Os ensaios reais em madeira, vidro, acrílico e aço mostram claramente que material da bola e superfície mudam muito o atrito. [ResearchGate](https://www.researchgate.net/publication/226716252_Determining_Friction_Coefficients_for_Round_Balls_Comparing_Basketballs_P213)

---

# 9. Resistência ao rolamento

Aqui não há um bom dataset experimental para as bolas comerciais estudadas.

Então:

\[ \boxed{C_{rr}=0,025} \]

em madeira é **APROXIMAÇÃO PARA JOGO**.

Pode usar:

\[ F_{rr}=C_{rr}N \]

oposta ao movimento.

Ou, melhor ainda para estabilidade, torque:

\[ \tau_{rr}=C_{rr}NR. \]

Não precisa simular deformação do pneu — perdão, da bola 😄 — durante rolamento.

---

# 10. Arrasto aerodinâmico

O estudo em túnel de vento de 2026 muda bastante o modelo antigo de \(C_D=0,54\) constante.

Para Size 7 real:

- baixa velocidade → **0,50–0,55**;
- aumentando \(v\) ocorre uma pequena drag crisis;
- acima de aproximadamente 6 m/s → **0,30–0,40**. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S2589004226012484?utm_source=chatgpt.com)

O valor antigo de Okubo:

\[ C_D=0,54 \]

foi obtido em queda livre a velocidades relativamente baixas, então os dois estudos são compatíveis. [ResearchGate](https://www.researchgate.net/publication/245481335_Identification_of_basketball_parameters_for_a_simulation_model)

## Curva recomendada

```
function dragCoefficient(speed: number): number {
    if (speed <= 4.0) return 0.52;
    if (speed >= 7.0) return 0.36;

    const t = smoothstep(4.0, 7.0, speed);
    return lerp(0.52, 0.36, t);
}
```

É muito melhor que:

```
Cd = 0.47;
```

constante.

---

# 11. Efeito da pressão sobre o arrasto

O túnel de vento testou:

- 0,3 bar;
- 0,4;
- 0,5;
- 0,6.

Em velocidades abaixo de 10 m/s, bolas menos cheias apresentaram maior \(C_D\), com diferença máxima chegando a **15,4%**; acima disso as curvas convergiram. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

Para jogo, eu simplificaria:

```
function pressureDragFactor(PkPa: number, speed: number): number {
    if (speed > 10) return 1.0;

    const underInflation = clamp((55 - PkPa) / 25, 0, 1);
    return 1.0 + 0.08 * underInflation;
}
```

Só vale a pena se o jogador puder deixar a bola murcha.

---

# 12. Magnus

Aqui não há dado experimental basketball-specific confiável suficiente.

Então use um **modelo pequeno e conservador**.

Defina o _spin parameter_:

\[ S=\frac{|\omega|R}{|v_{rel}|}. \]

E:

\[ \boxed{ C_L=\min(0,25,\;0,60S) } \]

**APROXIMAÇÃO PARA JOGO.**

Exemplo:

\[ S=0,20 \]

resulta:

\[ C_L=0,12. \]

Isso produz curvatura perceptível sem transformar a bola em futebol com efeito absurdo.

---

# 13. Spin decay

O levantamento não encontrou medição confiável de torque aerodinâmico/spin-decay de basketball.

Então use:

\[ \boxed{ \omega(t)=\omega_0e^{-0,03t} } \]

ou:

```
angularVelocity *= Math.exp(-0.03 * dt);
```

Isso perde aproximadamente apenas **3% do spin por segundo no ar**.

O principal spin loss deve ocorrer em:

- colisão;
- rolamento;
- atrito;
- contato com personagens/objetos.

Não no ar.

---

# 14. `BasketballPhysics` final

Algo conceitualmente assim:

```
BasketballPhysics {
    mass: 0.600
    radius: 0.120
    inertia: 0.00544

    pressureRefKPa: 55.0

    stiffnessRef: 45000
    dampingRef: 18

    contactTimeRef: 0.0115

    corCurve: [
        (0.0, 0.88),
        (2.0, 0.88),
        (3.0, 0.82),
        (4.0, 0.80),
        (6.0, 0.76),
        (10.0, 0.72)
    ]

    cdLow: 0.52
    cdHigh: 0.36
    dragCrisisStart: 4.0
    dragCrisisEnd: 7.0

    magnusSlope: 0.60
    clMax: 0.25

    spinDecayAir: 0.03

    defaultStaticFriction: 0.85
    defaultDynamicFriction: 0.65
    defaultRollingResistance: 0.025
}
```

---

# 15. Estado dinâmico da bola

Esses são os valores que mudam durante o jogo:

```
BasketballState {
    position: Vec3
    velocity: Vec3
    acceleration: Vec3

    orientation: Quaternion
    angularVelocity: Vec3
    angularAcceleration: Vec3

    pressureKPa: number

    accumulatedForce: Vec3
    accumulatedTorque: Vec3

    isGrounded: boolean
    contactMaterial: Material | null
}
```

Os dados fixos ficam em `BasketballPhysics`.

Isso evita duplicar parâmetros para centenas de bolas.

---

# 16. 1 — Gravidade e movimento linear

Cada passo de física:

\[ F_g=m\vec g. \]

Depois:

\[ \vec a=\frac{\vec F}{m}. \]\[ \vec v_{t+\Delta t} = \vec v_t+\vec a\Delta t. \]\[ \vec x_{t+\Delta t} = \vec x_t+\vec v\Delta t. \]

Prefira **semi-implicit Euler**:

```
velocity += acceleration * dt;
position += velocity * dt;
```

É simples e mais estável que Euler explícito.

---

# 17. 2 — Rotação

Para nossa bola quase esférica:

\[ I=0,00544\ {\rm kg\,m^2}. \]

Então:

\[ \vec\alpha=\frac{\vec\tau}{I}. \]

```
angularVelocity += torque / inertia * dt;
orientation = integrateQuaternion(
    orientation,
    angularVelocity,
    dt
);
```

Não precisa tensor de inércia complexo.

Use:

```
Ixx = Iyy = Izz = 0.00544
```

---

# 18. 3 — Resistência do ar

Velocidade relativa:

\[ \vec v_r=\vec v-\vec v_{wind}. \]

Área frontal:

\[ A=\pi R^2. \]

Para \(R=0,12\):

\[ A\approx0,0452\ {\rm m^2}. \]

Força:

\[ \boxed{ \vec F_D= -\frac12\rho A C_D |\vec v_r|\vec v_r } \]

```
function dragForce(ball, wind) {
    const vr = ball.velocity - wind;
    const speed = length(vr);

    const Cd = dragCoefficient(speed);
    const A = Math.PI * R * R;

    return -0.5 * rho * A * Cd * speed * vr;
}
```

---

# 19. 4 — Magnus

Direção:

\[ \vec F_M \propto \vec\omega\times\vec v_r. \]

Magnitude:

\[ F_M= \frac12\rho A C_Lv_r^2. \]

```
function magnusForce(v, omega, wind) {
    const vr = v - wind;
    const speed = length(vr);

    if (speed < 0.5) return Vec3.zero;

    const S =
        length(omega) * radius / speed;

    const Cl =
        clamp(0.60 * S, 0, 0.25);

    const dir =
        normalize(cross(omega, vr));

    return (
        0.5 *
        airDensity *
        area *
        Cl *
        speed * speed *
        dir
    );
}
```

---

# 20. 5 — Perda gradual de spin

No ar:

```
angularVelocity *= Math.exp(
    -spinDecayAir * dt
);
```

com:

```
spinDecayAir = 0.03;
```

Só isso.

Contato com superfície será responsável pela maior mudança de spin.

---

# 21. 6 — Colisão normal

Calcule a velocidade relativa no contato:

```
vn = dot(relativeContactVelocity, normal);
```

Se:

```
vn >= 0
```

a bola está se afastando; não aplique bounce.

Caso contrário:

```
e = getCOR(abs(vn), pressure);
```

Para uma parede estática:

\[ J_n=-(1+e)m v_n. \]

```
Jn = -(1 + e) * vn * mass;
velocity += normal * Jn / mass;
```

Para colisão bola–bola ou objeto móvel, use massa efetiva.

---

# 22. 7 — COR dependente da velocidade

```
function getCOR(vn, pressureKPa) {
    const eVel =
        interpolateCORCurve(vn);

    const pressureCorrection =
        0.06 * Math.log(
            pressureKPa / 55
        );

    return clamp(
        eVel + pressureCorrection,
        0.68,
        0.91
    );
}
```

Isso sozinho já cria diferenças legais entre:

- bola murcha;
- normal;
- muito cheia.

---

# 23. 8 — Deformação simplificada

Não use a deformação para resolver FEM.

Apenas:

```
function estimateCompression(vn, P) {
    const k = stiffness(P);

    return Math.abs(vn) *
           Math.sqrt(mass / k);
}
```

E limite:

```
compression = clamp(
    compression,
    0,
    0.025
);
```

Pode usar isso para alterar temporariamente o mesh:

```
eixo normal: -δ
eixos tangenciais: +δ/2
```

preservando aproximadamente volume visual.

---

# 24. 9 — Colisão oblíqua

Aqui está uma das partes mais importantes.

Velocidade do ponto de contato:

\[ \vec v_c= \vec v+ \vec\omega\times\vec r. \]

Com:

\[ \vec r=-R\vec n. \]

Separe normal e tangencial:

\[ \vec v_t= \vec v_c- (\vec v_c\cdot\vec n)\vec n. \]

Essa é a velocidade de **slip**.

---

# 25. 10 — Atrito e geração de spin

O impulso necessário para cancelar todo o slip seria aproximadamente:

\[ \vec J_t^*= -\frac{\vec v_t} {\frac1m+\frac{R^2}{I}}. \]

Mas Coulomb limita isso:

\[ |J_t| \le \mu J_n. \]

Então:

```
JtDesired =
    -vt /
    (1 / mass + radius * radius / inertia);

JtMax =
    friction * Jn;

Jt =
    clampMagnitude(
        JtDesired,
        JtMax
    );
```

Atualize translação:

```
velocity += Jt / mass;
```

e rotação:

```
angularVelocity +=
    cross(r, Jt) / inertia;
```

Isso automaticamente cria:

- topspin;
- backspin;
- redução de spin;
- aumento de spin;
- conversão spin → velocidade;
- conversão velocidade → spin.

É exatamente o comportamento qualitativo visto nos experimentos de impacto oblíquo.

---

# 26. Slip → stick

Não precisa criar um sistema complexo.

Faça:

```
if (length(JtDesired) <= JtMax) {
    // contato consegue eliminar o slip
    state = STICK;
} else {
    // ainda deslizando
    state = SLIP;
}
```

Isso já cria um comportamento muito convincente.

---

# 27. 11 — Rolamento

Considere rolamento quando:

\[ |\vec v_t|<v_{\rm threshold}. \]

Por exemplo:

```
rollingThreshold = 0.05; // m/s
```

Depois aplique resistência:

\[ \tau_{rr}=C_{rr}NR. \]

```
function rollingResistanceTorque(
    omega,
    normalForce,
    material
) {
    if (length(omega) < EPS)
        return Vec3.zero;

    const Crr =
        material.rollingResistance;

    return (
        -normalize(omega) *
        Crr *
        normalForce *
        radius
    );
}
```

---

# 28. 12 — Materiais diferentes

Crie algo assim:

```
MaterialPhysics {
    staticFriction
    dynamicFriction
    rollingResistance
    restitutionScale
}
```

Exemplo:

```
hardwood = {
    staticFriction: 0.85,
    dynamicFriction: 0.65,
    rollingResistance: 0.025,
    restitutionScale: 1.00
};

concrete = {
    staticFriction: 0.80,
    dynamicFriction: 0.60,
    rollingResistance: 0.045,
    restitutionScale: 0.92
};

rubberFloor = {
    staticFriction: 1.05,
    dynamicFriction: 0.78,
    rollingResistance: 0.035,
    restitutionScale: 0.95
};

wetHardwood = {
    staticFriction: 0.55,
    dynamicFriction: 0.40,
    rollingResistance: 0.025,
    restitutionScale: 0.98
};
```

Não coloque essas propriedades na bola.

Coloque na **combinação bola × superfície**.

---

# 29. 13 — Influência da pressão

Uma única variável:

```
pressureKPa
```

pode afetar quatro coisas perceptíveis.

## Rigidez

```
k =
    45000 *
    Math.pow(
        pressureKPa / 55,
        0.33
    );
```

## COR

```
e += 0.06 *
     Math.log(
         pressureKPa / 55
     );
```

## Drag

Só se quiser modo avançado:

```
Cd *= pressureDragFactor(
    pressureKPa,
    speed
);
```

## Deformação

Ela já muda automaticamente porque:

\[ \delta\propto1/\sqrt{k(P)}. \]

Muito barato computacionalmente.

---

# 30. O que calcular a cada frame

### Sempre

Calcule:

1. gravidade;
2. velocidade relativa ao vento;
3. \(C_D(v)\);
4. drag;
5. Magnus;
6. spin-decay;
7. aceleração;
8. integração da velocidade;
9. integração da posição;
10. integração da orientação.

Isso é pouquíssima matemática.

---

# 31. O que calcular somente durante contato

Somente quando o broad/narrow-phase do motor detectar colisão:

1. normal;
2. velocidade relativa do contato;
3. \(COR(v,P)\);
4. impulso normal;
5. slip tangencial;
6. \(\mu\) do material;
7. impulso tangencial;
8. alteração do spin;
9. slip/stick;
10. compressão visual estimada;
11. resistência ao rolamento se permanecer apoiada.

Não calcule deformação ou atrito quando a bola estiver voando.

---

# 32. Um detalhe importante sobre timestep

O contato real dura:

\[ \approx11\ {\rm ms}. \]

Mas a 60 FPS:

\[ \Delta t=16,67\ {\rm ms}. \]

Ou seja:

> **um impacto real pode começar e acabar dentro de um único frame de física.**

Isso é mais um motivo para **não** tentar integrar a mola de 45 kN/m explicitamente em 60 Hz.

Use:

- CCD;
- impulso instantâneo baseado em COR;
- estimativa analítica da deformação/contact time.

Se seu motor trabalhar a 120 Hz:

\[ \Delta t=8,33\ {\rm ms}, \]

fica ainda melhor.

---

# 33. Arquitetura final que eu usaria

O fluxo seria:

```
PHYSICS STEP
│
├─ gravity
├─ wind-relative velocity
├─ drag
├─ Magnus
├─ air spin decay
│
├─ integrate linear movement
├─ integrate rotation
│
└─ collision?
      │
      ├─ material lookup
      ├─ COR(speed, pressure)
      ├─ normal impulse
      ├─ contact slip velocity
      ├─ static/dynamic friction
      ├─ tangential impulse
      ├─ modify spin
      ├─ slip ↔ stick
      ├─ rolling resistance
      └─ visual squash
```

Não precisa:

- FEM;
- malha deformável física;
- simular bladder;
- resolver pressão do gás a cada impacto;
- Prony series;
- integração termodinâmica;
- colisão molecular;
- CFD.

Apesar disso, você ainda terá uma bola em que **bola murcha quica menos e achata mais; bola cheia fica mais dura; backspin muda o impacto; chão molhado reduz grip; concreto rola diferente de parquet; altas velocidades diminuem \(C_D\); e vento/Magnus alteram a trajetória**. Isso já passa de longe da clássica “esfera com restitution=0.8” usada em muitos jogos. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

**Minha dica:** eu trataria esta configuração como `BasketballPhysics_Default_v1`. Depois você poderá criar variações como `LeatherIndoor`, `CompositeIndoor`, `RubberOutdoor`, `UnderInflated` e `WornBall` alterando só 5–8 parâmetros, sem escrever outro sistema físico. Isso combina muito bem com a ideia de um jogo estilo _Besiege_, em que diferentes bolas começam a desenvolver personalidade física própria.