# Modelagem de vento para um motor geral de física

A pesquisa aponta para uma arquitetura bem limpa para o seu motor: **vento não deve ser uma força aplicada diretamente à bola**. Ele deve produzir uma **velocidade local do ar**, e o sistema aerodinâmico transforma essa velocidade em drag, Magnus e outros efeitos.

A ideia central fica:

```
WorldPhysics
    ↓
AirEnvironment
    ↓
WindField.getWindVelocity(position, time)
    ↓
v_air
    ↓
v_rel = v_body - v_air
    ↓
Aerodynamics
   ├─ Drag
   ├─ Magnus
   └─ Aerodynamic torque
    ↓
RigidBody / BallPhysics
```

Isso permite que exatamente o mesmo vento atue naturalmente sobre ping-pong, vôlei, futebol, baseball, golfe ou boliche sem qualquer `if (ballType === ...)`.

---

# 1. Velocidade relativa ao ar

A variável fundamental deve ser:

```
v_rel = v_body - v_air
```

onde:

- `v_body`: velocidade do centro da bola no referencial do mundo;
- `v_air`: velocidade do ar naquele ponto do mundo;
- `v_rel`: velocidade da bola **em relação ao ar**.

A NASA formula explicitamente as forças aerodinâmicas em função da velocidade entre o objeto e o ar; drag depende do quadrado dessa velocidade relativa, e o lift de uma bola girando também depende das condições do fluxo relativo. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/modern-drag-equation/?utm_source=chatgpt.com)

Isso resolve automaticamente todos os casos.

|Situação|`v_body`|`v_air`|resultado|
|---|---|---|---|
|bola parada, sem vento|`0`|`0`|`v_rel = 0`|
|bola parada, vento +10|`0`|`+10`|`v_rel = -10`|
|bola +20, vento +10|`+20`|`+10`|`v_rel = +10`|
|bola +20, vento -10|`+20`|`-10`|`v_rel = +30`|
|bola +20 X, vento +10 Z|`(20,0,0)`|`(0,0,10)`|`(20,0,-10)`|

Portanto, uma bola parada pode sofrer drag.

Por exemplo:

```
v_body = (0, 0, 0)
v_air  = (10, 0, 0)

v_rel = (-10, 0, 0)
```

Usando a forma vetorial:

```
F_drag =
    -0.5 * ρ * CD * A *
    |v_rel| * v_rel
```

a força aparece na direção do vento.

Esse ponto é importante: **não crie `windForce` e depois some ao drag**. O vento deve alterar o fluxo aerodinâmico.

---

# 2. Convenção de direção

Internamente eu recomendo que:

```
windVelocity
```

signifique literalmente:

> velocidade com que o ar está se deslocando no sistema de coordenadas do mundo.

Por exemplo:

```
windVelocity = Vector3(5, 0, 0)
```

significa ar movendo-se a `5 m/s` no eixo `+X`.

Isso evita confusão com meteorologia, onde "vento norte" normalmente significa **vento vindo do norte**, não apontando para o norte.

Para física:

```
airVelocity: Vector3 // direção PARA onde o ar se move
```

é muito mais seguro.

---

# 3. Vento uniforme

O primeiro `WindField` pode ser quase trivial:

```
class UniformWindField implements WindField {
    velocity: Vector3;

    getWindVelocity(
        position: Vector3,
        time: number
    ): Vector3 {
        return this.velocity;
    }
}
```

Exemplo:

```
(5, 0, 0)      vento horizontal
(5, 1, 0)      vento horizontal + corrente ascendente
(0, -3, 0)     corrente descendente
(0, 0, 0)      ambiente interno
```

Esse modelo já é fisicamente coerente porque toda a física complicada continua acontecendo posteriormente:

```
windVelocity
       ↓
relativeAirVelocity
       ↓
Re / CD / CL
       ↓
Drag + Magnus
```

---

# 4. Vento médio, rajadas e turbulência devem ser separados

A separação encontrada em sistemas de simulação aeronáutica é muito útil:

```
v_air(x,t) =
    v_mean(x,t)
  + v_gust(x,t)
  + v_turbulence(x,t)
```

O JSBSim, por exemplo, separa vento, rajadas e turbulência e oferece modelos de turbulência incluindo Dryden. [JSBSim Team](https://jsbsim-team.github.io/jsbsim/classJSBSim_1_1FGWinds.html?utm_source=chatgpt.com)

Para o seu motor:

```
getWindVelocity(position, time) =
      getBaseWind(position, time)
    + computeGust(position, time)
    + computeTurbulence(position, time)
```

Essa separação vale muito a pena.

---

# 5. Rajadas

Rajada é uma alteração relativamente grande do vento durante algum intervalo.

## 5.1 Mudança abrupta

```
V = 5 m/s
↓
V = 12 m/s
```

É barato, mas ruim.

Cria uma descontinuidade em `v_air`, portanto uma descontinuidade em:

```
v_rel
```

e como:

```
F_drag ∝ |v_rel|²
```

a força pode saltar violentamente.

Eu evitaria.

---

# 6. Pulso suave

Existe bastante precedente em engenharia para rajadas com forma suave. Modelos aeronáuticos tradicionais usam, entre outros, rajadas **1-minus-cosine**. A NASA distingue modelos de rajada discretos de modelos contínuos de turbulência e cita explicitamente formas one-minus-cosine, step, spike etc. [NTRS](https://ntrs.nasa.gov/api/citations/19700027637/downloads/19700027637.pdf?utm_source=chatgpt.com)

Uma forma clássica é:

```
g(s) = 0.5 [1 - cos(πs)]
```

durante a subida, ou uma versão completa que sobe e desce.

Por exemplo:

```
        /\
       /  \
______/-  -\______
```

mas com derivadas suaves.

A formulação de um modelo NASA/MIL aparece como:

```
V(d) =
Vm/2 [1 - cos(π d / dm)]
```

dentro da região da rajada. [NTRS](https://ntrs.nasa.gov/api/citations/20170003920/downloads/20170003920.pdf?utm_source=chatgpt.com)

Para jogo isso é excelente.

Você pode simplesmente definir:

```
gustVelocity =
    gustDirection *
    gustStrength *
    gustEnvelope
```

---

# 7. Interpolação entre estados de vento

Outra solução ainda mais simples:

```
Wind A
   ↓
interpolação
   ↓
Wind B
   ↓
interpolação
   ↓
Wind C
```

Não use:

```
wind = randomVector();
```

todo frame.

Faça:

```
target0 = deterministicRandom(seed, 10)
target1 = deterministicRandom(seed, 11)

u = (time - t0) / duration

wind = lerp(target0, target1, smoothstep(u))
```

ou melhor:

```
smoothstep(u) = u²(3 - 2u)
```

Assim a velocidade permanece contínua.

Uma interpolação quintic ainda deixa derivadas mais suaves:

```
s(u) = 6u⁵ - 15u⁴ + 10u³
```

É justamente o tipo de interpolação suave associado às melhorias do gradient noise de Perlin. [OpenGL](https://opengl.org.ru/ext/mrl.cs.nyu.edu/perlin/paper445.pdf?utm_source=chatgpt.com)

### Para jogos

Eu colocaria essa técnica como a melhor solução para **rajadas grandes e lentas**.

---

# 8. Senoides

Outra opção extremamente barata:

```
gust(t) = A sin(2π f t + φ)
```

Vantagens:

- contínua;
- determinística;
- baratíssima;
- independente do frame rate.

Desvantagem:

- fica claramente periódica se usada sozinha.

Uma solução melhor é combinar frequências:

```
g(t) =
    A1 sin(2πf1t + φ1)
  + A2 sin(2πf2t + φ2)
  + A3 sin(2πf3t + φ3)
```

com frequências não múltiplas entre si.

Boa solução barata, mas procedural noise costuma parecer mais natural.

---

# 9. Perlin/Simplex para vento

Gradient noise é particularmente interessante porque valores próximos no espaço/tempo são correlacionados.

O trabalho de Perlin descreve a geração de noise pseudoaleatório com interpolação espacial suave, e a literatura de procedural noise trata essas funções justamente como ferramentas para produzir variação coerente. [OpenGL](https://opengl.org.ru/ext/mrl.cs.nyu.edu/perlin/paper445.pdf?utm_source=chatgpt.com)

Por exemplo:

```
n = noise(time * frequency);
```

e:

```
gustStrength =
    baseStrength +
    n * gustAmplitude;
```

Para vetor 3D:

```
x = noise(seed + 0, time * f);
y = noise(seed + 100, time * f);
z = noise(seed + 200, time * f);
```

produzindo:

```
turbulence = Vector3(x, y, z) * strength
```

---

# 10. Turbulência espacial

Melhor ainda:

```
noise(
    position.x * spatialScale,
    position.z * spatialScale,
    time * temporalScale
)
```

Agora duas bolas próximas experimentam vento parecido.

Duas bolas distantes podem experimentar vento diferente.

Isso aproxima:

```
v_air(x,t)
```

em vez de somente:

```
v_air(t)
```

---

# 11. Soma de frequências

Você pode criar turbulence usando algumas escalas:

```
T =
    1.00 * noise(p / 8m,  t / 4s)
  + 0.40 * noise(p / 3m,  t / 1.5s)
  + 0.15 * noise(p / 1m,  t / 0.4s)
```

Depois normalize.

Visualmente:

```
escala grande
     +
escala média
     +
escala pequena
     ↓
vento irregular
```

É essencialmente a filosofia de noise multi-octave, amplamente usada em geração procedural. [Processing](https://www.processing.org/reference/noise_?utm_source=chatgpt.com)

Para jogo, não precisa de muitas octaves.

**2–3 componentes já são suficientes.**

---

# 12. Filtered random noise

Há uma alternativa mais "engenharia" que Perlin:

```
white noise
     ↓
low-pass filter
     ↓
vento suavizado
```

Isso tem relação direta com modelos reais de turbulência.

A NASA descreve modelos contínuos de turbulência em que sequências aleatórias são passadas através de **shaping filters** para obter o espectro desejado; Dryden é um exemplo clássico. [NTRS](https://ntrs.nasa.gov/api/citations/20170005202/downloads/20170005202.pdf?utm_source=chatgpt.com)

Uma opção muito simples é o processo Ornstein-Uhlenbeck:

```
dx = -(x/τ)dt + σ dW
```

Ele equivale conceitualmente a ruído branco submetido a uma dinâmica de baixa passagem e apresenta correlação temporal exponencial. [Grupo de Óptica Atômica UO](https://atomoptics.uoregon.edu/~dsteck/teaching/stochastic-processes/stochastic-notes.pdf?utm_source=chatgpt.com)

Uma atualização discreta útil é:

```
a = exp(-dt / τ)

x_next =
    a * x
    + σ∞ * sqrt(1 - a²) * randomGaussian()
```

onde:

- `τ`: tempo de correlação;
- `σ∞`: intensidade estacionária desejada.

Isso é muito melhor que:

```
random(-1,1)
```

por frame.

---

# 13. Comparação das técnicas

|Método|Custo|Continuidade|Naturalidade|Uso|
|---|---|---|---|---|
|random por frame|mínimo|péssima|péssima|evitar|
|seno|mínimo|excelente|baixa|efeitos simples|
|soma de senos|mínimo|excelente|média|vento barato|
|smooth random targets|muito baixo|excelente|boa|**rajadas**|
|Perlin/Simplex|baixo|excelente|muito boa|**turbulência de jogo**|
|filtered random / OU|baixo|excelente|muito boa|turbulência temporal|
|Dryden|médio|excelente|física melhor|simulação aeronáutica|
|Von Kármán|maior|excelente|física melhor|referência/alta fidelidade|

---

# 14. Dryden e Von Kármán

Esses dois aparecem muito em simuladores de voo.

O JSBSim implementa variantes baseadas no espectro de Dryden e utiliza parâmetros derivados do MIL-F-8785C. [JSBSim Team](https://jsbsim-team.github.io/jsbsim/classJSBSim_1_1FGWinds.html?utm_source=chatgpt.com)

A NASA também documenta geração de turbulência passando white noise por filtros de conformação e observa que modelos Von Kármán podem representar melhor certas regiões do espectro, embora a implementação seja mais complexa. [NTRS](https://ntrs.nasa.gov/api/citations/20170005202/downloads/20170005202.pdf?utm_source=chatgpt.com)

Para o seu jogo:

> **Eu não implementaria Dryden nem Von Kármán inicialmente.**

Eles são referências excelentes para entender o problema, mas um corpo esférico de um jogo indie não precisa reproduzir o espectro estatístico da turbulência atmosférica com fidelidade aeronáutica.

Você consegue quase todo o benefício perceptível com:

```
baseWind
+
smooth gust
+
2–3 octaves de noise
```

---

# 15. Campo espacial

A interface central pode ser:

```
interface WindField {
    getWindVelocity(
        position: Vector3,
        time: number
    ): Vector3;
}
```

E nada no sistema aerodinâmico precisa saber como o vento foi produzido.

---

# 16. `UniformWindField`

```
class UniformWindField implements WindField {
    baseVelocity: Vector3;

    getWindVelocity(
        position: Vector3,
        time: number
    ): Vector3 {
        return this.baseVelocity;
    }
}
```

Custo praticamente irrelevante.

---

# 17. `ProceduralWindField`

```
class ProceduralWindField implements WindField {
    baseVelocity: Vector3;

    gustStrength: number;
    gustFrequency: number;

    turbulenceStrength: number;
    turbulenceScale: number;

    seed: number;

    getWindVelocity(position, time) {
        return (
            this.baseVelocity
            + this.computeGust(time)
            + this.computeTurbulence(position, time)
        );
    }
}
```

Essa seria minha implementação principal.

---

# 18. `VolumeWindField`

Para situações locais:

```
fan
túnel
corredor
updraft
downdraft
zona protegida
wake
```

um volume pode retornar uma contribuição:

```
velocity =
    direction *
    strength *
    falloff(position)
```

A Unity possui a distinção entre zonas direcionais, que afetam grandes regiões, e zonas esféricas com raio/falloff; também separa força principal, turbulence, pulse magnitude e pulse frequency. É uma boa referência de design, embora o `WindZone` da Unity não seja um solver aerodinâmico de rigid bodies. [Documentação do Unity](https://docs.unity3d.com/jp/current/ScriptReference/WindZone.html?utm_source=chatgpt.com)

Godot segue uma ideia parecida com `Area3D`, origem, direção, magnitude e atenuação espacial; a documentação atual ressalta que seu vento embutido atua em `SoftBody3D`, portanto para suas bolas você teria que usar sua própria camada aerodinâmica. [Godot Engine documentation](https://docs.godotengine.org/en/4.7/classes/class_area3d.html?utm_source=chatgpt.com)

---

# 19. Composição de volumes

Eu permitiria:

```
globalWind
+
volume1
+
volume2
+
proceduralTurbulence
```

Mas não necessariamente tudo como soma.

Crie modos:

```
enum WindBlendMode {
    Add,
    Multiply,
    Override
}
```

### `Add`

Fan:

```
worldWind + fanWind
```

### `Multiply`

Abrigo:

```
worldWind * 0.2
```

### `Override`

Túnel de vento:

```
wind = tunnelVelocity
```

Isso resolve muitos cenários sem CFD.

---

# 20. Obstáculos

Você não precisa descobrir automaticamente o escoamento em torno de cada prédio.

Seria praticamente reinventar um solver de fluidos.

Use **aproximações autorais do cenário**.

## Parede

Atrás dela:

```
ShelterVolume
windMultiplier = 0.15
```

---

## Corredor entre prédios

```
DirectionalWindVolume
direction = corridorAxis
multiplier = 1.4
```

---

## Wake

Atrás de um objeto grande:

```
WakeVolume {
    baseMultiplier: 0.6
    turbulenceMultiplier: 1.8
}
```

Ou seja:

```
vento médio ↓
turbulência ↑
```

---

## Ventilador

Campo cônico:

```
strength =
    maxStrength *
    distanceFalloff *
    angleFalloff
```

---

## Updraft

```
velocity = (0, +5, 0)
```

---

## Downdraft

```
velocity = (0, -5, 0)
```

Essas aproximações são conceitualmente semelhantes ao uso de fontes, zonas e atenuação espacial encontrado em engines de jogo. [Documentação do Unity](https://docs.unity3d.com/ja/current/ScriptReference/WindZoneMode.html?utm_source=chatgpt.com)

---

# 21. Grid vetorial de baixa resolução

Se algum mapa realmente precisar de vento complexo:

```
[x,y,z] → Vector3
```

Você pode ter um grid muito grosso.

Por exemplo:

```
20 × 5 × 20
```

Cada célula armazena:

```
Vector3 wind
```

e:

```
getWindVelocity(position)
```

faz interpolação trilinear.

Isso permite criar externamente:

```
→ → → ↑ ↑
→ → ↗ ↑ ↑
→ ↗ ↑ ↑ ←
```

sem CFD em runtime.

Para o jogo isso pode funcionar como um **wind lightmap**, mas vetorial.

---

# 22. Wind shear com altura

Dois modelos clássicos são úteis como referência.

## Power law

```
U(z) =
Uref (z / zref)^α
```

Esse tipo de perfil é amplamente utilizado como aproximação de velocidade média com altura. [WES](https://wes.copernicus.org/articles/11/509/2026/index.html?utm_source=chatgpt.com)

---

# 23. Perfil logarítmico

Sob hipóteses adequadas da camada superficial:

```
U(z) =
u* / κ
ln(z / z0)
```

ou versões incluindo altura de deslocamento e estabilidade atmosférica.

Stull é uma referência clássica para camada limite atmosférica, teoria de similaridade, turbulência e efeitos próximos da superfície. [Springer Nature](https://link.springer.com/book/10.1007/978-94-009-3027-8?utm_source=chatgpt.com)

Mas aqui existe uma armadilha.

Uma bola normalmente está a:

```
0–30 m
```

e muitas vezes:

```
0–5 m
```

do solo, dentro de um ambiente em que:

- prédios;
- arquibancadas;
- árvores;
- muros;
- corredores;
- superfícies locais

podem dominar a estrutura do vento.

Por isso, eu faria:

```
verticalWindProfile = disabled
```

por padrão.

---

# 24. Quando ativar wind shear

Faz sentido para:

- campos esportivos externos grandes;
- lançamentos muito altos;
- mapas abertos;
- bolas muito leves;
- vento forte;
- gameplay envolvendo grandes diferenças de altitude.

Não vale a pena para:

- sala;
- ginásio;
- mesa de ping-pong;
- boliche;
- objetos voando por poucos metros.

### Padrão recomendado

```
heightMultiplier = 1
```

---

# 25. Vento + Drag

O fluxo correto é:

```
WindField
      ↓
v_air
      ↓
v_rel = v_body - v_air
      ↓
Reynolds
      ↓
CD
      ↓
Drag
```

A NASA expressa a equação clássica:

```
D = 1/2 ρ CD A V²
```

e ressalta que a velocidade relevante é a velocidade entre corpo e ar. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/?utm_source=chatgpt.com)

Portanto:

```
bola parada + vento ≠ zero drag
```

---

# 26. Vento + Magnus

O mesmo deve acontecer com Magnus.

```
WindField
      ↓
v_air
      ↓
v_rel
      ↓
spin parameter
      ↓
CL
      ↓
Magnus
```

A NASA descreve explicitamente lift de bolas girando como dependente da velocidade entre objeto e ar. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/forces-on-a-soccer-ball/?utm_source=chatgpt.com)

Uma representação genérica pode usar:

```
S = |ω| R / |v_rel|
```

e depois:

```
CL = CL(S, Re, ballProperties)
```

se seu modelo já suporta isso.

Então:

### Bola contra o vento

```
|v_rel| ↑
```

podem mudar:

```
Re
CD
S
CL
Drag
Magnus
```

### Bola a favor do vento

```
|v_rel| ↓
```

o contrário acontece.

Portanto, isto seria errado:

```
force += windDirection * windStrength;
```

para uma bola aerodinâmica.

---

# 27. Sensibilidade das diferentes bolas

Para drag:

```
a_drag = F_drag / m
```

e aproximadamente:

```
a_drag ∝ CD A / m
```

para as mesmas condições do ar.

Portanto, um parâmetro extremamente útil para entender a sensibilidade é:

```
CD * A / mass
```

ou, ignorando temporariamente `CD`:

```
A / mass
```

Isso já explica grande parte das diferenças.

### Tendência qualitativa

|Bola|resposta ao vento|
|---|---|
|ping-pong|extremamente alta|
|vôlei|muito alta|
|futebol|alta|
|basquete|moderada-alta|
|tênis|moderada|
|baseball|relativamente baixa|
|golfe|relativamente baixa|
|boliche|extremamente baixa|

Isso não quer dizer que essa seja uma ordenação universal em qualquer regime — `CD`, `CL`, superfície, Reynolds e spin podem mudar o resultado.

Mas explica o comportamento geral.

A própria discussão da NASA sobre bolas girando observa que massas menores, como uma bola de ping-pong, sofrem acelerações aerodinâmicas muito maiores para forças comparáveis. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/curveball-trajectory/?utm_source=chatgpt.com)

---

# 28. Papel do raio

A área frontal de uma esfera é:

```
A = πR²
```

Então:

```
R ↑
→ área ↑
→ força aerodinâmica ↑
```

Mas isso não basta.

A massa também cresce entre tipos de bolas.

Portanto o que realmente interessa para a aceleração é aproximadamente:

```
R² / m
```

multiplicado pelos coeficientes aerodinâmicos.

---

# 29. Papel do momento de inércia

Aqui é importante separar as coisas.

O momento de inércia **não entra diretamente na aceleração translacional causada pelo drag**:

```
a = F / m
```

Mas entra em:

```
α = I⁻¹ τ
```

Portanto ele influencia:

- quanto o vento/arrasto aerodinâmico consegue alterar o spin;
- spin decay;
- orientação do eixo de rotação;
- evolução posterior do Magnus.

Então:

```
massa → resposta translacional
inércia → resposta rotacional
```

---

# 30. Tempo independente de framerate

Isto:

```
wind += random() * deltaTime;
```

não é uma boa base.

E isto é ainda pior:

```
wind = randomWind();
```

a cada render frame.

Você quer que:

```
wind = f(position, simulationTime)
```

Então:

```
const vAir =
    windField.getWindVelocity(
        body.position,
        physicsTime
    );
```

e o `physicsTime` avança pelo timestep da simulação:

```
t += fixedDt
```

Não pelo renderizador.

---

# 31. Vento procedural determinístico

Um `WindField` ideal pode ser uma função pura:

```
(position, time, seed)
          ↓
       wind
```

Assim:

```
noise(seed, position, time)
```

sempre devolve o mesmo resultado.

Isso é ótimo para:

- replay;
- teste automatizado;
- depuração;
- gravação;
- multiplayer determinístico;
- comparar versões do solver.

---

# 32. Não use RNG global no vento

Evite:

```
Math.random()
```

dentro de:

```
getWindVelocity()
```

Use algo como:

```
hash(seed, index)
```

ou noise deterministicamente inicializado.

Por exemplo:

```
gustIndex =
floor(time / gustDuration)
```

e:

```
gustA = hash(seed, gustIndex)
gustB = hash(seed, gustIndex + 1)
```

Depois interpolate entre os dois.

Não importa quantas vezes a função seja chamada:

```
mesma posição
mesmo tempo
mesma seed
→ mesmo vento
```

---

# 33. Turbulência "viajando" com o vento

Existe um truque particularmente interessante.

Em vez de:

```
noise(position, time)
```

use:

```
samplePosition =
    position - baseVelocity * time;
```

e:

```
noise(samplePosition / turbulenceScale)
```

Imagine que o padrão de turbulência está sendo carregado pelo vento:

```
~~~~~~~>
```

Isso cria coerência espacial muito boa por quase nenhum custo.

Uma bola pode atravessar uma região turbulenta, e a própria região também se desloca.

Para jogo isso dá um resultado muito convincente.

---

# 34. `AirEnvironment`

Eu separaria o estado atmosférico do próprio vento:

```
interface AirEnvironment {
    airDensity: number;
    airViscosity: number;

    temperature: number;
    atmosphericPressure: number;

    windField: WindField;
}
```

Mas as responsabilidades não são iguais.

---

# 35. O que realmente pertence ao vento?

## CAMPO DE VENTO

```
baseVelocity
gusts
turbulence
spatial zones
height profile
seed
```

Produz:

```
v_air
```

---

# 36. O que pertence à atmosfera?

## PARÂMETRO DO AMBIENTE

```
airDensity
airViscosity
temperature
atmosphericPressure
```

A densidade entra diretamente nas forças:

```
F ∝ ρ
```

A viscosidade pode entrar em:

```
Re = ρ v D / μ
```

e assim alterar `CD` e eventualmente `CL`.

Temperatura e pressão não precisam atuar diretamente no vento do seu modelo simples.

Podem apenas ser usadas para obter:

```
ρ
μ
```

se você quiser.

---

# 37. O que pertence à bola?

## PARÂMETRO DA BOLA

Por exemplo:

```
mass
radius
inertia

dragModel
liftModel

CD
CL

spinDecay

surfaceRoughness
seamFactor
panelFactor
```

O vento não deve conhecer esses valores.

---

# 38. O que pertence ao modelo aerodinâmico?

## MODELO AERODINÂMICO

```
relativeAirVelocity
speed
Reynolds
CD
drag
spinParameter
CL
Magnus
aerodynamicTorque
```

Então:

```
const air = environment.windField
    .getWindVelocity(body.position, time);

const relativeVelocity =
    body.velocity - air;

const forces =
    aerodynamics.compute(
        ball,
        environment,
        relativeVelocity
    );
```

Essa separação é excelente.

---

# 39. Interface sugerida

Eu mudaria ligeiramente a interface proposta por você.

Em vez de colocar todos os parâmetros diretamente em `WindField`, faria:

```
interface WindField {
    getWindVelocity(
        position: Vector3,
        time: number
    ): Vector3;
}
```

E uma implementação procedural:

```
interface ProceduralWindSettings {
    baseVelocity: Vector3;

    gustStrength: number;
    gustFrequency: number;
    gustDirectionVariation: number;

    turbulenceStrength: number;
    turbulenceSpatialScale: number;
    turbulenceTimeScale: number;

    seed: number;
}
```

Isso mantém a interface genérica.

---

# 40. Funções

```
getBaseWind(
    position: Vector3,
    time: number
): Vector3
```

```
computeGust(
    position: Vector3,
    time: number
): Vector3
```

```
computeTurbulence(
    position: Vector3,
    time: number
): Vector3
```

```
getWindVelocity(
    position: Vector3,
    time: number
): Vector3
```

e fora do `WindField`:

```
computeRelativeAirVelocity(
    bodyVelocity: Vector3,
    airVelocity: Vector3
): Vector3 {
    return bodyVelocity - airVelocity;
}
```

Eu colocaria a última em:

```
Aerodynamics
```

e não em `WindField`.

Porque o vento conhece o ar.

O sistema aerodinâmico conhece a relação:

```
corpo ↔ ar
```

---

# 41. Estrutura completa

```
class WorldPhysics {
    environment: AirEnvironment;
}
```

```
class AirEnvironment {
    airDensity: number;
    airViscosity: number;

    temperature: number;
    atmosphericPressure: number;

    windField: WindField;
}
```

```
interface WindField {
    getWindVelocity(
        position: Vector3,
        time: number
    ): Vector3;
}
```

Implementações:

```
UniformWindField
ProceduralWindField
CompositeWindField
VolumeWindField
GridWindField
```

---

# 42. `CompositeWindField`

Essa classe pode ser especialmente útil:

```
class CompositeWindField implements WindField {
    globalWind: WindField;
    modifiers: WindVolume[];
}
```

Fluxo:

```
global wind
    ↓
gust
    ↓
turbulence
    ↓
local volumes
    ↓
final v_air
```

---

# 43. Nível 1

### Inclui

```
UniformWindField
```

com:

```
baseVelocity: Vector3
```

### Vantagens

- quase grátis;
- correto fisicamente;
- fácil testar;
- resolve indoor/outdoor;
- já interage naturalmente com todas as bolas.

Eu implementaria obrigatoriamente.

---

# 44. Nível 2

Adicione:

```
base wind
+
smooth gust
+
low-frequency turbulence
```

por exemplo:

```
gust = smooth deterministic noise temporal

turbulence =
    2–3 octaves de spatial/temporal noise
```

Esse já produz vento muito convincente.

### Custo

Baixo.

### Complexidade de código

Baixa.

### Benefício perceptível

Grande.

---

# 45. Nível 3

Adicione:

```
WindVolumes
shelter zones
fans
updrafts
downdrafts
corridors
wakes
low-resolution vector grids
height profile
```

Esse nível permite construir cenários realmente interessantes.

Mas ele pode chegar depois.

---

# 46. O nível que eu colocaria no motor inicial

Eu faria **Nível 2**, mas com a arquitetura preparada para Nível 3.

Ou seja, versão 1:

```
UniformWind
+
SmoothGust
+
ProceduralTurbulence
```

com a interface:

```
getWindVelocity(position, time)
```

Isso é crucial.

Mesmo que inicialmente:

```
position
```

nem seja usado, mantenha-o na API.

Hoje:

```
return baseWind;
```

amanhã:

```
return
    baseWind
  + turbulence(position, time)
  + volumes(position)
  + wake(position);
```

e nenhuma bola precisa mudar.

---

# 47. Modelo inicial que eu usaria

Algo desse tipo:

```
V_air(p,t) =
    V_base
  + G(t)
  + T(p,t)
```

com:

### Vento médio

```
V_base = constante
```

### Rajada

```
G(t) =
direction(t) × amplitude(t)
```

produzida por smooth noise de baixa frequência.

### Turbulência

```
T(p,t) =
σ [
    N1(p/L1, t/T1),
    N2(p/L2, t/T2),
    N3(p/L3, t/T3)
]
```

com noise determinístico.

Nada disso depende do tipo de bola.

---

# 48. Pipeline por physics tick

Eu faria literalmente assim:

```
1. body.position
2. body.velocity
3. body.angularVelocity
        ↓
4. v_air =
   windField.getWindVelocity(position, time)
        ↓
5. v_rel =
   velocity - v_air
        ↓
6. relativeSpeed =
   |v_rel|
        ↓
7. Reynolds
        ↓
8. CD / CL
        ↓
9. Drag
10. Magnus
11. aerodynamic spin torque
        ↓
12. Σ forces
13. Σ torques
        ↓
14. rigid body integration
```

Esse é o encaixe certo com o motor geral que você está montando.

---

# 49. O que eu não implementaria

No seu caso eu evitaria inicialmente:

```
CFD
Navier-Stokes grid
vorticity solver
pressure field simulation
fluid particles
SPH
LES
RANS
full atmospheric boundary layer
Von Kármán completo
Dryden completo
dynamic building wakes
```

Isso teria uma relação custo/benefício horrível para o objetivo.

---

# 50. Referências mais úteis

### Física do fluxo relativo e drag

NASA Glenn — Drag Equation. A referência direta para `ρ`, `CD`, área e velocidade relativa. [NASA — Drag Equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/?utm_source=chatgpt.com)

NASA Glenn — forças sobre uma bola de futebol, incluindo dependência da velocidade entre a bola e o ar e efeito Magnus. [NASA — Forces on a Soccer Ball](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/forces-on-a-soccer-ball/?utm_source=chatgpt.com)

### Rajadas e turbulência

NASA — documentação de modelos discretos e contínuos de rajada; inclui one-minus-cosine. [NASA — Discrete Gust Model](https://ntrs.nasa.gov/archive/nasa/casi.ntrs.nasa.gov/20080014847.pdf?utm_source=chatgpt.com)

NASA TM 2017 — exemplo de Dryden gerado com white noise + shaping filter. [NASA — Turbulence simulation / Dryden](https://ntrs.nasa.gov/api/citations/20170005202/downloads/20170005202.pdf?utm_source=chatgpt.com)

### Implementação real

JSBSim `FGWinds`, provavelmente a referência de código mais interessante desta pesquisa: vento, rajadas, turbulência, downburst e Dryden em um simulador real. [JSBSim — FGWinds](https://jsbsim-team.github.io/jsbsim/classJSBSim_1_1FGWinds.html?utm_source=chatgpt.com)

Também vale olhar diretamente o código. [JSBSim — FGWinds.cpp](https://jsbsim-team.github.io/jsbsim/FGWinds_8cpp_source.html?utm_source=chatgpt.com)

### Engines

Unity 6 `WindZone`: `Main`, `Turbulence`, `Pulse Magnitude`, `Pulse Frequency`, e modos directional/spherical. [Unity 6 — WindZone](https://docs.unity3d.com/jp/current/ScriptReference/WindZone.html?utm_source=chatgpt.com)

Godot `Area3D`: vento localizado, direção/origem e atenuação espacial. [Godot — Area3D wind properties](https://docs.godotengine.org/en/4.7/classes/class_area3d.html?utm_source=chatgpt.com)

### Procedural noise

Ken Perlin, **Improving Noise**, SIGGRAPH/ACM 2002. [Perlin — Improving Noise](https://opengl.org.ru/ext/mrl.cs.nyu.edu/perlin/paper445.pdf?utm_source=chatgpt.com)

Lagae et al., **A Survey of Procedural Noise Functions**, excelente revisão para escolher Perlin/Simplex/fBm e outras variantes. [Survey of Procedural Noise Functions](https://onlinelibrary.wiley.com/doi/pdf/10.1111/j.1467-8659.2010.01827.x?utm_source=chatgpt.com)

### Atmosfera e altura

Roland Stull, **An Introduction to Boundary Layer Meteorology** — referência forte para camada limite, perfis de vento e turbulência atmosférica. [Stull — An Introduction to Boundary Layer Meteorology](https://link.springer.com/book/10.1007/978-94-009-3027-8?utm_source=chatgpt.com)

Stevens, Lewis & Johnson, **Aircraft Control and Simulation** — boa ponte entre modelos de atmosfera/turbulência e simulação numérica. [Aircraft Control and Simulation](https://onlinelibrary.wiley.com/doi/book/10.1002/9781119174882?utm_source=chatgpt.com)

---

# Arquitetura final recomendada

Eu fecharia esta parte do seu motor assim:

```
WorldPhysics
│
├── AirEnvironment
│   ├── airDensity
│   ├── airViscosity
│   ├── temperature
│   ├── atmosphericPressure
│   │
│   └── WindField
│       ├── UniformWindField
│       ├── ProceduralWindField
│       ├── VolumeWindField
│       └── CompositeWindField
│
├── Aerodynamics
│   │
│   ├── v_air =
│   │   WindField.getWindVelocity(position,time)
│   │
│   ├── v_rel =
│   │   v_body - v_air
│   │
│   ├── Reynolds
│   ├── Drag
│   ├── Magnus
│   └── aerodynamic torque
│
└── BallPhysics
    ├── mass
    ├── radius
    ├── inertia
    ├── CD model
    ├── CL model
    └── spin properties
```

E a regra conceitual mais importante seria:

```
VENTO
não conhece
A BOLA.

BOLA
não conhece
O VENTO.

Aerodynamics
faz a ligação dos dois
através de v_rel.
```

Isso é exatamente o que permite que uma rajada de `8 m/s` quase não mova uma bola de boliche, altere perceptivelmente uma bola de futebol e desvie brutalmente uma bola de ping-pong **sem nenhuma regra especial por modalidade**.

**Minha dica:** implemente agora `UniformWindField + ProceduralWindField` e faça `getWindVelocity(position, time)` ser a única porta de entrada do vento. Essa decisão arquitetural é mais importante que escolher hoje entre Perlin, Simplex, OU ou Dryden, porque depois você consegue trocar ou combinar todos esses modelos sem tocar no solver de bolas.