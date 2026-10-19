Sim. Para o seu motor, a arquitetura mais sólida é tratar **material físico como fonte de parâmetros-base**, mas tratar **o contato bola × superfície como a entidade física final**. Isso bate tanto com tribologia quanto com o desenho de engines reais: o PhysX diz explicitamente que não existe uma regra física universal para combinar coeficientes de dois materiais, porque esses coeficientes são obtidos empiricamente para pares; tabelas completas de pares, porém, podem ser impraticáveis, daí surgirem regras de combinação. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.1.0/_build/physx/latest/struct_px_combine_mode.html?utm_source=chatgpt.com)

A conclusão prática fica assim:

```
BallPhysics
      │
      │ material da bola + COR(v)
      ▼
PhysicsMaterial ──────┐
                      │
                      ▼
                MaterialPair
                      │
SurfaceMaterial ──────┘
                      │
              ContactMaterial
                      │
                      ▼
                mesmo solver
```

Ou seja: **não fazer um solver de concreto, outro de grama e outro de areia**. O solver continua sendo o mesmo. O que muda é o `ContactMaterial` resolvido antes do contato.

---

# 1. A distinção mais importante: material ≠ par de contato

Uma boa divisão é esta:

|Propriedade|Natureza física|Onde eu colocaria|
|---|---|---|
|Young `E`|**VALOR DO MATERIAL**|`PhysicsMaterial`|
|Poisson `ν`|**VALOR DO MATERIAL**|`PhysicsMaterial`|
|densidade|**VALOR DO MATERIAL**|material/corpo|
|rugosidade `Ra/Rq`|**VALOR DA SUPERFÍCIE**|`SurfaceMaterial`|
|`μs`|principalmente **PROPRIEDADE DO PAR**|proxy no material + override no par|
|`μk`|principalmente **PROPRIEDADE DO PAR**|proxy no material + override no par|
|COR|**PROPRIEDADE DO PAR**, dependente de velocidade|`MaterialPair` ou `BallPhysics.COR(v)` contra referência|
|rolling resistance|**PROPRIEDADE DO PAR/SISTEMA**|proxy + `MaterialPair`|
|spin/torsional friction|**PROPRIEDADE DO PAR**|`MaterialPair`|
|rigidez de contato `k`|geometria + dois materiais + modelo|resolvida no contato|
|damping de contato `c`|modelo + par + velocidade|resolvido no contato|
|`restitutionModifier`|**APROXIMAÇÃO PARA JOGO**|superfície|
|`surfaceDrag`|**APROXIMAÇÃO PARA JOGO**|superfície|
|`softness`|**APROXIMAÇÃO PARA JOGO**|superfície|
|`sinkDepth`|**APROXIMAÇÃO PARA JOGO**|superfície|

A literatura clássica de contato e tribologia é bastante clara sobre a importância conjunta de deformação, atrito, rugosidade, deslizamento e rolamento. Johnson é uma excelente base para contato, rolamento, deslizamento e colisão; Popov é especialmente útil para contato rugoso, Coulomb, rolamento, lubrificação, elastômeros e atrito da borracha. Bowden & Tabor é uma referência clássica para a física real do atrito e lubrificação. [Cambridge University Press](https://www.cambridge.org/core/books/contact-mechanics/E3707F77C2EBCE727C3911AFBD2E4AC2?utm_source=chatgpt.com)

Para a parte diretamente relacionada a engines e rigid bodies, eu usaria como referências principais:

- Baraff, _Coping with Friction for Non-Penetrating Rigid Body Simulation_, 1991. [CMU School of Computer Science](https://www.cs.cmu.edu/~baraff/papers/index.html?utm_source=chatgpt.com)
- Stewart & Trinkle, _An Implicit Time-Stepping Scheme for Rigid Body Dynamics with Inelastic Collisions and Coulomb Friction_, 1996. [Colégio de Engenharia P.C. Rossin](https://www.cse.lehigh.edu/~trink/trink_bib.html?utm_source=chatgpt.com)
- Mirtich, _Impulse-Based Dynamic Simulation of Rigid Body Systems_, 1996. [EECS Berkeley](https://www2.eecs.berkeley.edu/Pubs/TechRpts/1996/7978.html?utm_source=chatgpt.com)
- Johnson, _Contact Mechanics_. [Cambridge University Press](https://www.cambridge.org/core/books/contact-mechanics/E3707F77C2EBCE727C3911AFBD2E4AC2?utm_source=chatgpt.com)
- Popov, _Contact Mechanics and Friction_. [Springer Nature](https://link.springer.com/book/10.1007/978-3-662-53081-8?utm_source=chatgpt.com)

---

# 2. Atrito de Coulomb

Para um contato simples:

\[ |F_t|\leq \mu_s N \]

enquanto o contato estiver aderindo.

Se começar a deslizar:

\[ F_t=-\mu_kN\frac{\mathbf v_t}{|\mathbf v_t|} \]

com:

- `N` = força normal;
- `μs` = atrito estático;
- `μk` = atrito cinético/dinâmico;
- `v_t` = velocidade relativa tangencial no ponto de contato.

Normalmente:

\[ \mu_k\leq \mu_s \]

## Velocidade que realmente interessa

Não é simplesmente a velocidade linear da bola.

Para uma bola:

\[ \mathbf v_{contact} = \mathbf v_{CM} + \boldsymbol\omega\times\mathbf r \]

Para dois corpos A e B:

\[ \mathbf v_{rel} = (\mathbf v_A+\boldsymbol\omega_A\times\mathbf r_A) - (\mathbf v_B+\boldsymbol\omega_B\times\mathbf r_B) \]

Depois:

\[ v_n=\mathbf v_{rel}\cdot\mathbf n \]

e:

\[ \mathbf v_t = \mathbf v_{rel}-v_n\mathbf n \]

É `v_t` que determina para onde o atrito deve agir.

Isso é justamente o que permite:

```
velocidade linear ⇄ spin
```

Uma bola deslizando com backspin pode perder velocidade linear enquanto ganha ou perde velocidade angular até alcançar rolamento.

---

# 3. Friction cone

No caso isotrópico 3D:

\[ \sqrt{F_{t1}^2+F_{t2}^2}\leq\mu_sN \]

É literalmente um cone no espaço das forças.

MuJoCo diferencia cones **elípticos** e **piramidais** e também estende o contato para atrito tangencial, torsional e rolling. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

Para seu jogo, eu faria o solver trabalhar com o vetor tangencial inteiro em vez de limitar cada eixo separadamente.

Em impulsos:

\[ |\mathbf J_t|\leq\mu J_n \]

Fluxo:

```
calcular impulso normal Jn
        ↓
calcular velocidade tangencial vt
        ↓
calcular Jt necessário para zerar vt
        ↓
Jt cabe dentro de μs Jn?
   ├─ sim → stick
   └─ não → clamp para μk Jn → slip
```

É barato e funciona muito bem em solver de impulsos sequenciais.

---

# 4. `μ` não é verdadeiramente “do concreto”

Isso é crucial.

Na vida real:

```
μborracha-concreto
≠
μaço-concreto
≠
μtênis-concreto
```

E mesmo:

```
borracha × concreto seco
≠
borracha × concreto molhado
```

Um estudo recente de roda de SBR sobre concreto encontrou aproximadamente:

- condição seca: `μ ≈ 0.74`;
- condição molhada por spray: `μ ≈ 0.31`.

Uma queda de aproximadamente 58%. O mesmo estudo também mediu rugosidades e propriedades mecânicas dos dois materiais. [SciELO Mexic](https://www.scielo.org.mx/scielo.php?pid=S0035-001X2025000300012&script=sci_arttext&utm_source=chatgpt.com)

Portanto isto:

```
Concrete.friction = 0.72;
```

não deve significar:

> o concreto possui coeficiente físico universal 0,72.

Deve significar:

> proxy/default de atrito usado quando não existe informação melhor sobre o par.

---

# 5. Como engines reais combinam atrito

Aqui a comparação fica interessante.

|Engine|combinação default/relevante|
|---|---|
|Box2D|`sqrt(μA μB)`|
|Jolt|`sqrt(μA μB)`|
|PhysX|Average / Min / Multiply / Max|
|Unity|Average / Minimum / Multiply / Maximum|
|Unreal|Average / Min / Multiply / Max|
|MuJoCo|`max()` se prioridades iguais; par explícito pode substituir tudo|

Box2D usa média geométrica e explica explicitamente que zero em um dos materiais produz zero no contato. Também permite callback personalizado para a combinação. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

Jolt usa igualmente:

\[ \mu=\sqrt{\mu_A\mu_B} \]

por padrão. [Jrouwe](https://jrouwe.github.io/JoltPhysics/?utm_source=chatgpt.com)

PhysX disponibiliza quatro regras e ainda observa algo muito importante: **a física não fornece uma regra de combinação inerentemente correta para esses coeficientes; eles são empíricos e dependem do caso**. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.1.0/_build/physx/latest/struct_px_combine_mode.html?utm_source=chatgpt.com)

Unity 6 usa Average, Minimum, Multiply ou Maximum, inclusive com prioridade caso os dois materiais peçam regras diferentes. [Documentação do Unity](https://docs.unity3d.com/cn/6000.0/ScriptReference/PhysicsMaterialCombine.html?utm_source=chatgpt.com)

Unreal expõe exatamente Average, Min, Multiply e Max para materiais físicos. [Epic Games Developers](https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/PhysicsCore/EFrictionCombineMode__Type?lang=en-US&utm_source=chatgpt.com)

MuJoCo vai ainda mais longe: um `contact/pair` explícito pode determinar diretamente as propriedades do contato, ignorando as propriedades individuais dos geoms. Isso é praticamente o equivalente ao seu `MaterialPair`. [MuJoCo Docs](https://mujoco.readthedocs.io/en/latest/modeling.html?utm_source=chatgpt.com)

---

# 6. Qual regra usar para atrito?

## Média

\[ \mu=\frac{\mu_A+\mu_B}{2} \]

Exemplo:

```
0.8 e 0.2 → 0.5
```

### Vantagens

Simples, suave e intuitiva.

### Problema

Uma superfície perfeitamente escorregadia:

```
μA = 0
μB = 1
```

vira:

```
μ = 0.5
```

Isso pode ser contraintuitivo.

---

## Média geométrica

\[ \boxed{ \mu=\sqrt{\mu_A\mu_B} } \]

Para:

```
0.8 × 0.2
```

temos aproximadamente:

```
μ = 0.40
```

E:

```
μA = 0
```

produz:

```
μ = 0
```

### Minha escolha para seu fallback

**Essa é a melhor regra default para seu jogo.**

Não porque seja uma “lei física”, mas porque:

- é simétrica;
- permanece entre os dois valores;
- zero domina;
- não reduz brutalmente como multiplicação;
- já é usada por Box2D e Jolt. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

Então:

```
muS = Math.sqrt(ball.staticFriction * surface.staticFriction);
muK = Math.sqrt(ball.dynamicFriction * surface.dynamicFriction);
```

E depois:

```
muK = Math.min(muK, muS);
```

---

# 7. Min, Max e Multiply

### `min(A,B)`

A superfície mais escorregadia domina.

É interessante para casos como gelo/óleo, mas pode reduzir demais o efeito da outra superfície.

### `max(A,B)`

O material mais aderente domina.

MuJoCo usa `max` na combinação automática de coeficientes quando as prioridades são iguais. [MuJoCo Docs](https://mujoco.readthedocs.io/en/latest/modeling.html?utm_source=chatgpt.com)

Para um jogo de bolas, eu **não usaria como fallback global**, pois uma bola muito aderente poderia se comportar como se qualquer piso fosse aderente.

### Multiplicação

\[ \mu=\mu_A\mu_B \]

Para:

```
0.7 × 0.7 = 0.49
```

e:

```
0.3 × 0.3 = 0.09
```

Ela tende a reduzir muito.

É melhor quando um dos números é deliberadamente um **modifier**, e não um coeficiente físico.

---

# 8. Recomendação para atrito

Minha hierarquia seria:

```
1. MaterialPair específico
2. MaterialPair + estado superficial
3. média geométrica dos proxies
4. default global
```

Por exemplo:

```
Basketball × Wood
Football × NaturalGrass
TennisBall × Clay
BowlingBall × LaneDry
BowlingBall × LaneOiled
```

Assim você consegue usar dados reais quando eles existem sem tornar todos os contatos obrigatoriamente tabelados.

---

# 9. Restituição é ainda mais dependente do par

O COR:

\[ e=-\frac{v_{rel,n}^{after}} {v_{rel,n}^{before}} \]

não deveria ser encarado como uma propriedade universal da bola ou do chão.

Depende de:

- bola;
- alvo;
- velocidade;
- temperatura;
- pressão;
- deformação;
- orientação/estrutura;
- estado da superfície.

Um exemplo excelente é a bola de tênis.

Cross mediu em concreto liso, em velocidades baixas:

\[ \mu\approx0.42 \]

e:

\[ e\approx0.74 \]

enquanto outras superfícies de quadra apresentaram respostas diferentes. O próprio trabalho discute a dependência do COR com velocidade e superfície. [ResearchGate](https://www.researchgate.net/publication/225514950_Measurements_of_the_horizontal_and_vertical_speeds_of_tennis_courts?utm_source=chatgpt.com)

Isso é exatamente uma:

> **PROPRIEDADE DO PAR DE CONTATO**

e não simplesmente:

```
Concrete.restitution = 0.74
```

---

# 10. Como engines combinam restituição

Box2D faz:

\[ e=\max(e_A,e_B) \]

A justificativa dada na documentação é permitir que uma Super Ball continue quicando em um piso que por si só não seja configurado como “bouncy”. Box2D também desliga a restituição em impactos suficientemente lentos para evitar jitter. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

Jolt também usa:

\[ e=\max(e_A,e_B) \]

por padrão. [Jrouwe](https://jrouwe.github.io/JoltPhysics/?utm_source=chatgpt.com)

PhysX, Unity e Unreal disponibilizam várias regras. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.1.0/_build/physx/latest/struct_px_combine_mode.html?utm_source=chatgpt.com)

---

# 11. Comparação das regras de restituição

|Regra|Resultado|Comentário|
|---|---|---|
|`min(a,b)`|menor|perdas dominam|
|`max(a,b)`|maior|ótimo para gameplay|
|`(a+b)/2`|intermediário|previsível|
|`sqrt(ab)`|intermediário|zero domina|
|`a*b`|normalmente menor|bom para modifiers|
|override do par|específico|**fisicamente preferível**|

Nenhuma é universalmente correta.

## Para seu motor eu mudaria a interpretação

Em vez de:

```
surface.restitution = 0.8;
```

eu usaria:

```
surface.restitutionModifier = 0.8;
```

E a bola teria:

```
ball.corCurve(vImpact)
```

calibrada contra uma superfície rígida de referência.

Então:

\[ \boxed{ e_{eff}(v) = COR_{ball}(v)\,M_{surface} } \]

com clamp:

\[ 0\leq e_{eff}\leq1 \]

Por exemplo:

```
Basketball.COR(5 m/s) = 0.82
Grass.restitutionModifier = 0.70
```

daria:

\[ e=0.82(0.70)=0.574 \]

Isso é bem mais coerente do que fingir que a grama possui um “COR intrínseco”.

Se houver ensaio:

```
Basketball × Hardwood
```

usa-se diretamente:

```
pair.restitutionCurve(v);
```

e o modifier deixa de ser necessário.

---

# 12. Atenção: energia e COR não são lineares

Se:

\[ e=0.8 \]

a velocidade normal de retorno é 80%, mas a energia cinética associada fica aproximadamente:

\[ e^2=0.64 \]

ou 64%.

Por isso alterar:

```
COR 0.80 → 0.70
```

parece uma mudança pequena numericamente, mas produz uma diferença perceptível no quique.

---

# 13. Restitution threshold

Eu colocaria:

```
restitutionVelocityThreshold
```

global ou por material.

Por exemplo:

```
if (Math.abs(vn) < restitutionThreshold) {
    restitution = 0;
}
```

Isso evita a clássica bola:

```
quica 3 mm
quica 2 mm
quica 1 mm
quica eternamente...
```

Box2D e Unreal usam conceitos equivalentes de velocidade mínima para bounce. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

---

# 14. Rigidez: `E` é material; `k` é contato

Aqui eu faria uma pequena mudança na sua arquitetura inicial.

Guardar:

```
Concrete.stiffness = 5_000_000;
```

é fisicamente ambíguo.

O módulo de Young:

\[ E \]

é uma propriedade do material, em Pa.

Já:

\[ F=k\delta \]

usa uma rigidez de **contato/sistema**, em N/m.

Ela depende de:

- materiais;
- geometria;
- raio;
- área de contato;
- modelo de força.

Valores aproximados de engenharia mostram a enorme diferença de escala entre materiais: concreto está na ordem de dezenas de GPa, vidro em ~50–90 GPa, aço ~200 GPa, enquanto borrachas podem estar muitos milhares de vezes abaixo disso. Esses números variam substancialmente com composição; concreto, madeira, polímeros e elastômeros merecem ainda mais cuidado. [Engineering Toolbox](https://www.engineeringtoolbox.com/young-modulus-d_417.html?utm_source=chatgpt.com)

---

# 15. Dois corpos deformáveis

Para um modelo linear simplificado, pense nas compliances em série.

\[ C=\frac1k \]

Então:

\[ \boxed{ C_{eq}=C_A+C_B } \]

e:

\[ \boxed{ k_{eq} = \frac{1}{C_A+C_B} = \frac{k_Ak_B}{k_A+k_B} } \]

Esse é um excelente fallback barato.

---

# 16. Para contato Hertziano

Sem repetir toda a pesquisa anterior, a quantidade material relevante é:

\[ \frac1{E^*} = \frac{1-\nu_A^2}{E_A} + \frac{1-\nu_B^2}{E_B} \]

Depois entram a geometria e o raio equivalente.

Consequência importante:

Se:

\[ E_{surface}\gg E_{ball} \]

então praticamente toda a deformação ocorre na bola.

Isso permite tratar:

- aço;
- vidro;
- concreto;

como praticamente rígidos em muitas interações com:

- basquete;
- futebol;
- tênis;
- vôlei.

Mas não necessariamente:

```
bola × piso de borracha
bola × grama
bola × turf
bola × areia
```

---

# 17. Piso de madeira merece cuidado

Uma peça maciça de madeira é uma coisa.

Um piso esportivo instalado:

```
verniz
madeira
subpiso
espuma
suportes
estrutura
```

é outra.

Logo:

```
YoungModulus(wood)
```

não basta para prever a resposta vertical de um parquet esportivo.

O USDA dedica um handbook inteiro às propriedades mecânicas e à anisotropia da madeira. [Serviço Florestal dos EUA](https://research.fs.usda.gov/treesearch/62200?utm_source=chatgpt.com)

Para um piso esportivo real eu usaria:

```
effectiveContactStiffness
effectiveDamping
```

obtidos de ensaio do **sistema instalado**, quando disponíveis.

---

# 18. Damping

Eu também evitaria:

```
combinedDamping =
    (dampingA + dampingB) / 2;
```

como se fosse uma lei física.

Para um contato linear equivalente:

\[ c=2\zeta\sqrt{k_{eq}m_{eff}} \]

onde:

\[ m_{eff} = \frac{m_Am_B}{m_A+m_B} \]

e `ζ` é a razão de amortecimento desejada.

Para chão estático:

\[ m_B\rightarrow\infty \]

portanto:

\[ m_{eff}\approx m_A \]

Isso gera uma representação mais consistente em diferentes massas.

Hunt–Crossley é uma referência clássica justamente para conectar dissipação de energia, deformação e impacto sem usar um simples dashpot linear ingênuo. [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

No seu caso, como você já vai possuir:

```
COR(v)
```

das bolas, eu faria o **COR calibrado ser a autoridade principal da dissipação** e derivaria/ajustaria o damping do contato para reproduzi-lo.

---

# 19. Rolling resistance

Aqui também não existe um único:

```
rollingResistance da bola
```

nem:

```
rollingResistance do chão
```

O efeito surge principalmente da deformação e dissipação na zona de contato.

Uma aproximação simples é:

\[ F_{rr}=C_{rr}N \]

ou, melhor para uma esfera:

\[ \boxed{ \tau_{rr}=C_{rr}NR } \]

oposto à rotação de rolamento.

Onde `Crr` aqui é adimensional por definição do seu solver.

---

# 20. Não confundir convenções

MuJoCo modela rolling e torsional friction de maneira um pouco diferente.

Ele pode usar contatos com:

```
condim = 3 → tangential
condim = 4 → + torsional
condim = 6 → + rolling
```

e seus coeficientes torsional/rolling têm **dimensão de comprimento**, com interpretação relacionada à área/deformação da zona de contato. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

Isso é muito interessante como referência, mas você não precisa copiar exatamente a unidade do MuJoCo.

Para seu motor, eu definiria explicitamente:

\[ |\tau_{spin}| \leq \mu_{spin}NR \]

onde:

```
μspin = adimensional
```

Assim não há ambiguidade.

---

# 21. Nunca usar o mesmo rolling resistance para tudo

Esse efeito deve diferenciar fortemente:

```
aço
vidro
concreto
madeira
grama
areia
```

Um experimento com esferas rolando sobre leito granular encontrou coeficientes efetivos da ordem de:

```
vidro: 0.45–0.50
aço:   0.60–0.65
```

naquela configuração experimental específica. Isso não é um “Crr universal da areia”, mas demonstra como um leito granular pode produzir resistência enormemente superior a uma superfície rígida lisa. [APS Journals](https://journals.aps.org/pre/abstract/10.1103/PhysRevE.79.022301?utm_source=chatgpt.com)

Por isso uma bola na areia deve poder parar muito rapidamente mesmo sem inventar um solver granular.

---

# 22. Transição para repouso

Um problema clássico é:

```
τrr = constante
```

mudar o sinal de `ω` quando a bola quase para.

Evite isso.

Use algo como:

\[ s= \min\left( 1, \frac{|\omega|}{\omega_\epsilon} \right) \]

e:

\[ \tau_{rr} = -C_{rr}NR\,s\,\hat\omega \]

Depois aplique `sleep`.

```
if (
  speed < sleepLinear &&
  angularSpeed < sleepAngular
) {
  sleep();
}
```

Assim a bola não fica tremendo ao tentar parar.

---

# 23. Grass, dirt e sand sem FEM

Aqui dá para chegar muito longe com cinco parâmetros.

## Grama

```
restitution ↓
rollingResistance ↑
normalDamping ↑
surfaceDrag ↑
softness ↑
```

## Terra

Um pouco mais:

```
rollingResistance
damping
tangentialDrag
```

e eventualmente menor restituição.

## Areia

Aumentar bastante:

```
rollingResistance
surfaceDrag
normalDamping
softness
```

e reduzir:

```
restitution
```

---

# 24. Sink simplificado

Você não precisa deformar centenas de partículas.

Pode ter:

```
maxSinkDepth
```

e uma força normal adicional dependente da penetração:

\[ F_{soft} = k_s\delta+c_s\dot\delta \]

limitada a:

\[ 0\leq\delta\leq\delta_{max} \]

Visualmente, você pode baixar ligeiramente o ponto efetivo de contato ou o modelo gráfico.

Isso já produz sensação de:

- grama macia;
- terra;
- areia;
- lama leve;

sem granular simulation.

---

# 25. Surface drag

Em superfícies macias eu adicionaria uma perda tangencial adicional:

\[ \mathbf F_{drag} = -k_tv_t \]

somente enquanto existir contato.

Para não gerar forças absurdas:

\[ |F_{drag}|\leq F_{drag,max} \]

Isso não é Coulomb friction.

É uma:

> **APROXIMAÇÃO PARA JOGO**

que representa perdas como:

- fibras dobrando;
- material sendo deslocado;
- areia cedendo;
- solo deformando.

---

# 26. Superfícies molhadas e oleadas

Aqui sua ideia de **state modifier** é melhor que criar outro solver.

Por exemplo:

```
Wood
```

continua sendo o material base.

Depois:

```
Wet
```

modifica o contato.

Algo assim:

```
interface SurfaceStateModifier {
  staticFrictionScale: number;
  dynamicFrictionScale: number;

  restitutionScale: number;
  rollingResistanceScale: number;

  torsionalFrictionScale: number;

  dampingScale: number;
  surfaceDragAdd: number;
}
```

---

# 27. Água e óleo não devem ser tratados igualmente

A física real de contatos lubrificados varia com:

- viscosidade;
- espessura do filme;
- velocidade;
- carga;
- rugosidade;
- materiais.

Ou seja, um único:

```
Wet = μ × 0.5
```

é apenas um fallback.

O exemplo SBR–concreto encontrado anteriormente é muito útil:

```
seco ≈ 0.74
molhado por spray ≈ 0.31
```

mas não significa que todas as superfícies molhadas devem ter:

````
frictionScale = 0.42
``` :chatgpt-content-reference{index="27"}


---

# 28. Bowling é exatamente o caso de `MaterialPair`

Em trabalhos de dinâmica de bowling aparecem valores aproximados de:

```text
região oleada:   μ ≈ 0.04
região não oleada: μ ≈ 0.20
````

para a interação bola–pista usada no modelo. [ResearchGate](https://www.researchgate.net/publication/275540094_A_Volumetric_Contact_Model_to_Study_the_Effect_of_Lane_Friction_and_the_Radii_of_Gyration_on_the_Hook_Shot_in_Indoor_Bowling?utm_source=chatgpt.com)

Então isto:

```
BowlingBall × BowlingLaneOiled
```

não deveria depender da combinação automática.

Você pode possuir:

```
MaterialPair {
  staticFriction: ...
  dynamicFriction: 0.04
}
```

e outra região:

```
BowlingBall × BowlingLaneDry
```

com aproximadamente:

```
μ ≈ 0.20
```

Isso é muito mais interessante para seu jogo porque permite reproduzir o hook.

---

# 29. Ordem dos modifiers

Eu usaria esta prioridade:

```
1. pair + estado específico
2. pair específico
3. materiais + state modifier
4. combinação automática
5. fallback global
```

Exemplo:

```
BowlingBall × BowlingLane × Oiled
```

vence tudo.

Depois:

```
Basketball × Wood
```

Se não existir:

```
Basketball material
+
Wood material
+
Wet modifier
```

---

# 30. Arquitetura recomendada

Eu faria uma pequena evolução da sua ideia.

```
type CombineMode =
  | "geometricMean"
  | "average"
  | "min"
  | "max"
  | "multiply";

interface PhysicsMaterial {
  id: string;

  // proxies usados quando não há MaterialPair
  staticFriction: number;
  dynamicFriction: number;

  // NÃO é COR da superfície
  restitutionModifier: number;

  // proxies de perdas
  rollingResistance: number;
  torsionalFriction: number;

  // propriedades materiais
  youngModulusPa?: number;
  poissonRatio?: number;

  // alternativa simplificada
  compliance?: number;

  // perda do contato
  dampingRatio?: number;

  // opcionais
  roughness?: number;
  softness?: number;
  surfaceDrag?: number;

  frictionCombine?: CombineMode;
}
```

---

# 31. Não armazenaria `stiffness` e `compliance` independentemente

Se o modelo for linear:

\[ C=\frac1k \]

Logo são redundantes.

Você pode ter:

```
contactStiffnessOverride?
contactComplianceOverride?
```

mas não deixar os dois livres ao mesmo tempo.

Na configuração base eu preferiria:

```
youngModulusPa
poissonRatio
```

e no contato:

```
effectiveStiffness
```

---

# 32. `BallPhysics`

A bola pode ficar responsável por:

```
interface BallPhysics {
  mass: number;
  radius: number;
  inertia: number;

  material: PhysicsMaterial;

  corCurve: (impactSpeed: number) => number;

  pressurePa?: number;

  stiffnessModifier?: number;
  dampingModifier?: number;

  spinDecayAir?: number;
}
```

Repare que:

```
COR(v)
```

fica na bola como curva **calibrada contra uma referência**, não porque seja estritamente intrínseca.

---

# 33. `MaterialPair`

Aqui fica a informação experimental boa.

```
interface MaterialPair {
  materialA: string;
  materialB: string;

  staticFriction?: number;
  dynamicFriction?: number;

  restitutionCurve?: (
    impactSpeed: number
  ) => number;

  rollingResistance?: number;
  torsionalFriction?: number;

  contactStiffness?: number;
  contactDamping?: number;

  surfaceDrag?: number;

  maxSinkDepth?: number;
}
```

Tudo é opcional.

Isso permite começar pequeno e preencher sua biblioteca aos poucos.

---

# 34. Resultado consumido pelo solver

Eu criaria outra estrutura:

```
interface ContactMaterial {
  staticFriction: number;
  dynamicFriction: number;

  restitution: number;

  rollingResistance: number;
  torsionalFriction: number;

  normalStiffness: number;
  normalDamping: number;

  surfaceDrag: number;
  maxSinkDepth: number;
}
```

O solver **só conhece isso**.

Não precisa saber se está tocando:

```
grama
madeira
aço
areia
pista de boliche
```

Isso é uma separação muito boa de arquitetura.

---

# 35. `combineStaticFriction()`

Minha regra:

```
function combineStaticFriction(a: number, b: number) {
  return Math.sqrt(a * b);
}
```

Exceto se existir `MaterialPair`.

---

# 36. `combineDynamicFriction()`

Mesma coisa:

```
function combineDynamicFriction(a: number, b: number) {
  return Math.sqrt(a * b);
}
```

Depois:

```
dynamic = Math.min(dynamic, static);
```

---

# 37. `combineRestitution()`

Eu **não faria**:

```
max(ballRestitution, surfaceRestitution)
```

no seu sistema especializado em bolas.

Faria:

```
const ballCOR =
  ball.corCurve(Math.abs(normalImpactSpeed));

const restitution =
  ballCOR *
  surface.restitutionModifier;
```

Se existir pair override:

```
restitution =
  pair.restitutionCurve(speed);
```

E finalmente:

```
restitution =
  clamp(restitution, 0, 1);
```

---

# 38. `combineStiffness()`

Primeiro:

```
if (pair.contactStiffness !== undefined)
    return pair.contactStiffness;
```

Senão:

```
E*, ν e geometria
```

para seu modelo de contato deformável.

Se estiver usando uma aproximação linear:

\[ k_{eq} = \frac{k_Ak_B}{k_A+k_B} \]

---

# 39. `combineDamping()`

Prioridade:

```
pair override
↓
damping derivado do COR alvo
↓
dampingRatio combinado
↓
fallback
```

Para contato linear:

\[ c=2\zeta\sqrt{k_{eq}m_{eff}} \]

Não use um `damping` absoluto universal para tudo.

---

# 40. `combineRollingResistance()`

Aqui eu **não usaria média geométrica obrigatoriamente**.

Não existe regra universal semelhante à fricção.

Se você definir os valores individuais como contribuições de perda:

\[ C_{rr,pair} = C_{rr,ball} + C_{rr,surface} \]

pode fazer sentido.

Então:

```
return clamp(
  ball.rollingResistance +
  surface.rollingResistance,
  0,
  maxRollingResistance
);
```

Mas:

> para pares importantes, `MaterialPair` continua sendo preferível.

---

# 41. `getContactMaterial()`

O coração do sistema:

```
function getContactMaterial(
  ball: BallPhysics,
  surface: PhysicsMaterial,
  state: SurfaceState,
  vn: number
): ContactMaterial {

  const pair = findMaterialPair(
    ball.material.id,
    surface.id,
    state
  );

  const muS =
    pair?.staticFriction ??
    combineStaticFriction(
      ball.material.staticFriction,
      surface.staticFriction
    );

  const muK =
    pair?.dynamicFriction ??
    combineDynamicFriction(
      ball.material.dynamicFriction,
      surface.dynamicFriction
    );

  const e =
    pair?.restitutionCurve?.(Math.abs(vn)) ??
    ball.corCurve(Math.abs(vn)) *
      surface.restitutionModifier;

  return {
    staticFriction: muS,
    dynamicFriction: Math.min(muK, muS),

    restitution: clamp(e, 0, 1),

    rollingResistance:
      resolveRollingResistance(ball, surface, pair),

    torsionalFriction:
      resolveTorsionalFriction(ball, surface, pair),

    normalStiffness:
      resolveContactStiffness(ball, surface, pair),

    normalDamping:
      resolveContactDamping(ball, surface, pair),

    surfaceDrag:
      pair?.surfaceDrag ??
      surface.surfaceDrag ??
      0,

    maxSinkDepth:
      pair?.maxSinkDepth ??
      surface.softness ??
      0
  };
}
```

---

# 42. DADOS MEDIDOS que já são bons para validar o sistema

Essa tabela é diferente da tabela de gameplay abaixo.

|Par/experimento|Quantidade|Resultado|Classificação|
|---|---|---|---|
|tênis × concreto liso|COF|≈ `0.42`|**DADO MEDIDO / PAR**|
|tênis × concreto liso|COR|≈ `0.74`|**DADO MEDIDO / PAR**|
|tênis × grama|COF|~`0.6` em estudo de quadras|**DADO MEDIDO / PAR**|
|tênis × clay|COF|~`0.8`|**DADO MEDIDO / PAR**|
|SBR × concreto seco|atrito|≈ `0.74`|**DADO MEDIDO / PAR**|
|SBR × concreto molhado|atrito|≈ `0.31`|**DADO MEDIDO / PAR**|
|bowling × pista oleada|atrito usado em modelos|~`0.04`|**PAR / MODELO EXPERIMENTAL**|
|bowling × pista seca|atrito usado em modelos|~`0.20`|**PAR / MODELO EXPERIMENTAL**|
|esfera vidro × leito granular|rolling efetivo|`0.45–0.50`|**DADO MEDIDO / PAR**|
|esfera aço × leito granular|rolling efetivo|`0.60–0.65`|**DADO MEDIDO / PAR**|

Fontes: Cross para quadras de tênis; experimento SBR–concreto; estudos/modelos de bowling; De Blasio & Saeter para rolling sobre leito granular. [ResearchGate](https://www.researchgate.net/publication/225514950_Measurements_of_the_horizontal_and_vertical_speeds_of_tennis_courts?utm_source=chatgpt.com)

Essa tabela sozinha mostra por que um catálogo:

```
Concrete.friction
Grass.friction
Sand.friction
```

não é suficiente para representar física real.

---

# 43. VALORES DO MATERIAL úteis para rigidez

São ordens de grandeza, não `contactStiffness` diretamente.

|Material|`E` típico aproximado|Tipo|
|---|---|---|
|aço|~`190–210 GPa`|**VALOR DO MATERIAL**|
|vidro|~`50–90 GPa`|**VALOR DO MATERIAL**|
|concreto|~`17–40 GPa`|**VALOR DO MATERIAL**, composição dependente|
|madeira, paralelo às fibras|~`7–14 GPa`|**VALOR DO MATERIAL**, anisotrópico|
|PVC rígido|~`2.4–4.1 GPa`|**VALOR DO MATERIAL**|
|borracha, pequena deformação|~`0.01–0.1 GPa`|**VALOR DO MATERIAL**, muito dependente da formulação|

São faixas gerais de engenharia; madeira e concreto em particular variam bastante, e pisos multicamadas não devem ser reduzidos ao `E` do material superficial. [Engineering Toolbox](https://www.engineeringtoolbox.com/young-modulus-d_417.html?utm_source=chatgpt.com)

---

# 44. Tabela recomendada de materiais do jogo

Agora sim: esta é uma **APROXIMAÇÃO PARA JOGO**, não uma tabela de constantes universais medidas.

Assumirei:

- `μsProxy` e `μkProxy`: proxies unilaterais para média geométrica;
- `restMod`: multiplicador do `COR_ball(v)`;
- `Crr`: seu coeficiente adimensional de rolling;
- `μspin`: usado em `τspin ≤ μspin N R`;
- `ζ`: damping ratio de contato simplificado.

|Superfície|`μsProxy`|`μkProxy`|`restMod`|`Crr`|`μspin`|rigidez|`ζ`|
|---|---|---|---|---|---|---|---|
|concreto|0.65–0.85|0.50–0.70|0.98–1.00|.005–.015|.015–.03|praticamente rígido|.02–.05|
|madeira/parquet|0.50–0.70|0.40–0.60|.95–1.00|.008–.020|.02–.04|rígido; piso pode ceder|.03–.08|
|aço|.35–.60|.25–.50|~1.00|.002–.008|.01–.025|muito rígido|.01–.03|
|vidro|.30–.55|.20–.45|.98–1.00|.002–.008|.01–.025|muito rígido|.01–.03|
|borracha|.85–1.20|.70–1.00|.70–.90|.03–.08|.04–.10|macio|.15–.35|
|PU/PVC|.55–.85|.45–.70|.80–.95|.02–.06|.03–.08|depende da camada|.10–.25|
|piso esportivo|.65–.90|.50–.75|.80–.95|.02–.06|.04–.08|usar rigidez efetiva|.12–.30|
|grama natural|.55–.75|.45–.65|.65–.85|.06–.15|.05–.12|macia|.20–.40|
|grama sintética|.60–.85|.50–.70|.70–.90|.04–.12|.05–.12|multicamada|.18–.35|
|terra/clay|.65–.90|.55–.75|.55–.80|.08–.18|.06–.15|deformável|.25–.45|
|areia|.50–.80|.40–.65|.25–.55|.15–.35|.08–.20|muito deformável|.35–.65|
|superfície rígida oleada|.04–.15|.03–.10|.95–1.00|.003–.015|.005–.02|igual à base|base|

**Todos os números dessa tabela, exceto quando substituídos por um `MaterialPair` medido, são parâmetros iniciais de calibração para o jogo.** Eles não devem ser documentados no código como “coeficientes físicos universais”.

---

# 45. Como eu nomearia cada classe de número no banco

Isso pode evitar muita confusão daqui a meses.

```
enum ParameterOrigin {
  MeasuredPair,
  MaterialProperty,
  ManufacturerData,
  Derived,
  GameApproximation
}
```

Exemplo:

```
{
  value: 0.42,
  origin: "MeasuredPair",
  pair: "TennisBall × SmoothConcrete",
  source: "Cross 2003"
}
```

Enquanto:

```
{
  value: 0.70,
  origin: "GameApproximation",
  material: "Concrete",
  property: "staticFrictionProxy"
}
```

Essa distinção vai ser extremamente valiosa no seu projeto.

---

# 46. Rugosidade

Eu manteria:

```
roughness
```

opcionalmente, mas **não faria inicialmente**:

\[ \mu=f(R_a) \]

Não existe uma relação simples universal.

Rugosidade pode alterar:

- adesão;
- histerese da borracha;
- contato real;
- filme de água;
- dissipação;
- desgaste.

O estudo SBR–concreto, por exemplo, mede rugosidade dos dois materiais junto com os valores de atrito, mas o resultado continua sendo específico daquele sistema. [ResearchGate](https://www.researchgate.net/publication/391417735_Friction_coefficient_behaviour_between_rubber_wheel_and_hydraulic_concrete_under_different_contact_conditions?utm_source=chatgpt.com)

Então `roughness` pode servir inicialmente para:

```
metadata
efeitos visuais
seleção de preset
modificadores futuros
```

e não diretamente como entrada obrigatória do solver.

---

# 47. Minha arquitetura final

Eu separaria em quatro camadas:

```
PhysicsMaterial
│
├── proxies genéricos
├── propriedades mecânicas
└── metadata

SurfaceState
│
├── wet
├── oiled
├── dusty
└── etc.

MaterialPair
│
├── dados experimentais
├── curvas
└── overrides

ContactMaterial
│
└── parâmetros finais enviados ao solver
```

Então:

```
BallPhysics
       │
       ▼
PhysicsMaterial ───┐
                   │
SurfaceMaterial ───┼──► Resolver ───► ContactMaterial
                   │
SurfaceState ──────┤
                   │
MaterialPair ──────┘
```

---

# 48. Ordem de resolução que eu implementaria

```
MaterialPair exato com estado?
        │
       SIM
        ▼
usa override
        │
       NÃO
        ▼
MaterialPair base existe?
        │
       SIM
        ▼
usa pair + state modifier
        │
       NÃO
        ▼
combina PhysicsMaterial da bola
        +
PhysicsMaterial da superfície
        │
        ▼
aplica SurfaceState
        │
        ▼
ContactMaterial
```

Assim seu solver nunca precisa saber qual bola está sendo simulada.

---

# 49. Quais propriedades eu realmente implementaria na versão 1

Apesar de termos uma arquitetura preparada para bastante coisa, eu **não implementaria todas logo de cara**.

O primeiro sistema poderia ter somente:

```
interface ContactMaterial {
  staticFriction: number;
  dynamicFriction: number;

  restitution: number;

  rollingResistance: number;
  torsionalFriction: number;

  normalStiffness: number;
  normalDamping: number;

  surfaceDrag: number;
}
```

Isso já permite reproduzir de maneira convincente:

```
basquete × madeira
futebol × grama
futsal × quadra
tênis × clay
golfe × grass
boliche × óleo
Super Ball × concreto
ping-pong × mesa
softball × terra
```

sem trocar de solver.

---

# 50. O que eu deixaria para depois

Somente quando os testes mostrarem necessidade:

```
roughness física
anisotropic friction
Stribeck completo
temperatura
viscosidade do óleo
sink variável
plasticidade
soil deformation
velocity-dependent rolling resistance
pressure-dependent surface response
```

Sua regra pode ser:

> **um parâmetro só entra no motor quando produz um efeito perceptível ou resolve um erro mensurável.**

Isso é especialmente importante para um jogo indie.

---

# 51. Arquitetura final que eu recomendo

Se fosse congelar a especificação agora, ficaria:

```
PhysicsMaterial {
    staticFrictionProxy
    dynamicFrictionProxy

    restitutionModifier

    rollingResistanceProxy
    torsionalFrictionProxy

    youngModulus
    poissonRatio
    dampingRatio

    roughness?
    softness?
    surfaceDrag?
}
```

mais:

```
MaterialPair {
    materialA
    materialB

    staticFriction?
    dynamicFriction?

    restitutionCurve?

    rollingResistance?
    torsionalFriction?

    contactStiffness?
    contactDamping?

    surfaceDrag?
    maxSinkDepth?
}
```

mais:

```
SurfaceState {
    frictionScale
    restitutionScale
    rollingResistanceScale
    torsionalFrictionScale
    dampingScale
    surfaceDragAdd
}
```

e finalmente:

```
ContactMaterial {
    muStatic
    muDynamic

    restitution

    rollingResistance
    torsionalFriction

    stiffness
    damping

    surfaceDrag
    sinkLimit
}
```

Essa separação é suficientemente física para você aproveitar os dados reais que está levantando para cada bola, mas continua barata e simples para um jogo em tempo real.

### Referências que eu considero mais importantes

Para estudar essa parte do motor em profundidade, eu priorizaria [Contact Mechanics — K. L. Johnson](https://www.cambridge.org/core/books/contact-mechanics/E3707F77C2EBCE727C3911AFBD2E4AC2?utm_source=chatgpt.com), [Contact Mechanics and Friction — Valentin Popov](https://link.springer.com/book/10.1007/978-3-662-53081-8?utm_source=chatgpt.com), [Baraff — trabalhos sobre rigid-body contact/friction](https://www.cs.cmu.edu/~baraff/papers/index.html?utm_source=chatgpt.com), [Mirtich — Impulse-Based Dynamic Simulation](https://www2.eecs.berkeley.edu/Pubs/TechRpts/1996/7978.html?utm_source=chatgpt.com) e [Stewart & Trinkle — rigid bodies com Coulomb friction](https://www.cse.lehigh.edu/~trink/trink_bib.html?utm_source=chatgpt.com). Como implementações/documentação de referência, Box2D, Jolt, PhysX e principalmente a documentação de contatos do MuJoCo mostram quatro filosofias úteis de material mixing. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

**Dica:** eu faria o próximo passo do projeto ser transformar isso em uma especificação formal de `PhysicsMaterial`, `SurfaceMaterial`, `SurfaceState`, `MaterialPair` e `ContactMaterial`, com **unidade, significado físico, valor default, regra de combinação e fórmula usada no solver para cada variável**. Depois disso, fica muito mais fácil encaixar toda a pesquisa que você já fez de basquete, futebol, tênis, boliche, Super Ball etc. sem criar exceções espalhadas pelo motor.