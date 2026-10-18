# Combinação de materiais para um motor genérico de bolas

A pesquisa aponta para uma conclusão importante: **não existe uma regra física universal do tipo “pegue o atrito da bola e o atrito do chão e faça X”**. Atrito, restituição, resistência ao rolamento e até parte da dissipação são, fisicamente, propriedades do **contato entre dois materiais**, não propriedades completamente independentes de cada material.

Engines de jogos resolvem isso armazenando valores individuais nos materiais e usando uma regra matemática barata como _fallback_. Quando existe informação melhor, permitem substituir o resultado do par. PhysX reconhece explicitamente que coeficientes de contato são determinados empiricamente para pares e que manter uma tabela completa de todos os pares seria impraticável; por isso oferece `average`, `min`, `multiply` e `max`. Unity, Unreal, Rapier, Box2D, Bullet, Chrono e MuJoCo fazem escolhas diferentes, o que por si só mostra que nenhuma dessas regras é uma “lei física” universal. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/_api_build/struct_px_combine_mode.html?utm_source=chatgpt.com)

Para o seu motor, eu adotaria exatamente esta filosofia:

```
BallPhysics
    ↓
BallMaterial ─────┐
                  ├──> CombineRule ──> ContactProperties ──> Solver
SurfaceMaterial ──┘           ↑
                              │
                       PairOverride
                              ↑
                              │
                        SurfaceState
```

Mas com uma pequena nuance:

```
PairOverride > CombineRule > Default
```

resolve o **contato base**. Depois, condições transitórias como água, óleo ou solo amolecido modificam esse contato sem alterar os materiais cadastrados.

---

# 1. As quatro coisas que não devem ser confundidas

|Camada|Significado|Exemplos|
|---|---|---|
|**PROPRIEDADE DA BOLA**|Característica associada à bola ou usada como descriptor dela|rigidez da carcaça, `COR_ball(v)` de referência, tendência de atrito, perda interna|
|**PROPRIEDADE DA SUPERFÍCIE**|Descriptor da superfície|rigidez, compliance, friction hint, restitution modifier|
|**PROPRIEDADE DO PAR**|Grandeza medida para os dois juntos|borracha–concreto, basquete–parquet, tênis–quadra|
|**REGRA DE COMBINAÇÃO**|Aproximação quando não conhecemos o par|geométrica, média, min, produto|
|**APROXIMAÇÃO PARA JOGO**|Modelo que sacrifica precisão em troca de generalidade e baixo custo|`sqrt(μA μB)`, `e_ball(v) × surfaceScale`, etc.|

Isso é especialmente importante para **atrito**. Um valor como:

```
rubber.staticFriction = 0.9
```

não deveria ser interpretado como:

> “borracha possui fisicamente μ = 0,9”.

Seria melhor pensar:

> “este é o valor de referência que meu sistema usa quando não conhece experimentalmente o outro material”.

O mesmo raciocínio vale para `restitution`.

---

# 2. O que engines reais fazem

Há uma diversidade enorme:

|Engine|Atrito|Restituição|Override/customização|
|---|---|---|---|
|**PhysX**|Average/Min/Multiply/Max|Average/Min/Multiply/Max|combine mode por material|
|**Unity 3D**|Average/Min/Multiply/Max|Average/Min/Multiply/Max|regras configuráveis|
|**Unreal**|Average/Min/Multiply/Max|Average/Min/Multiply/Max|override de combine mode|
|**Box2D**|**média geométrica**|**máximo**|callbacks customizados|
|**Bullet**|tradicionalmente produto|tradicionalmente produto|callbacks para friction, restitution, rolling, spinning etc.|
|**Rapier**|Average/Min/Multiply/Max|várias regras|modificação de contatos|
|**Chrono**|estratégia programável|estratégia programável|`CompositionStrategy`|
|**MuJoCo**|regras automáticas|regras automáticas|**explicit contact pair**|

PhysX explica a motivação diretamente: o solver precisa de um único valor para o contato, mas coeficientes físicos reais são empiricamente dependentes do par; a combinação matemática é uma aproximação prática. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/_api_build/struct_px_combine_mode.html?utm_source=chatgpt.com)

Box2D é particularmente interessante para seu projeto:

```
μeff = sqrt(μA μB)
```

para atrito e:

```
eeff = max(eA, eB)
```

para restituição. A documentação explica que o `max` permite, por exemplo, uma bola muito elástica continuar quicando mesmo sobre um piso cujo material não foi configurado como elástico. Também há callbacks para substituir as regras. [Box2D](https://box2d.org/documentation/md_simulation.html)

MuJoCo chega ainda mais perto da sua arquitetura: um `<pair>` explicitamente definido fornece diretamente os parâmetros do contato e pode substituir as propriedades individuais utilizadas na geração automática de contatos. [mujoco.readthedocs.io](https://mujoco.readthedocs.io/en/stable/modeling.html?highlight=urdf&utm_source=chatgpt.com)

Chrono tem até uma classe chamada `ChContactMaterialCompositionStrategy`, com operações específicas para combinar friction, restitution, damping, compliance e stiffness. O material composto resultante armazena propriedades efetivas do contato, incluindo sliding, rolling e spinning friction. [Project Chrono](https://api.projectchrono.org/10.0.0/classchrono_1_1_ch_contact_material_composition_strategy.html?utm_source=chatgpt.com)

Ou seja: sua ideia de produzir um objeto `ContactProperties` não é gambiarra. É uma arquitetura muito próxima de sistemas de simulação consolidados.

---

# 3. Combinação de atrito

Considere:

```
μA = atrito de referência da bola
μB = atrito de referência da superfície
```

## Mínimo

```
μeff = min(μA, μB)
```

### Vantagem

O material mais escorregadio domina.

Bom para evitar contatos exageradamente aderentes.

### Problema

Um único material configurado com valor muito pequeno destrói praticamente todo o atrito.

Exemplo:

```
borracha = 1.0
piso = 0.1

μeff = 0.1
```

Isso pode subestimar muito um par real.

---

# 4. Máximo

```
μeff = max(μA, μB)
```

O material mais aderente domina.

Pode ser útil para certos modelos de gameplay, mas tem um problema óbvio:

```
borracha = 1.0
superfície oleada = 0.05

μeff = 1.0
```

O óleo praticamente desapareceria da física.

Eu não usaria `max` como regra geral de atrito.

---

# 5. Média aritmética

```
μeff = (μA + μB) / 2
```

É simples, suave e previsível.

Unity, Unreal, PhysX e Rapier usam ou oferecem essa abordagem. [Documentação do Unity](https://docs.unity3d.com/cn/6000.0/ScriptReference/PhysicsMaterialCombine.html?utm_source=chatgpt.com)

Mas existe um comportamento estranho:

```
μA = 1
μB = 0

μeff = 0.5
```

Uma superfície que deveria representar praticamente ausência de atrito ainda produz bastante atrito.

---

# 6. Média geométrica

```
μeff = sqrt(μA μB)
```

Exemplo:

```
μA = 0.8
μB = 0.2

μeff = sqrt(0.16)
μeff = 0.4
```

Ela tem várias propriedades interessantes:

```
μA = μB  → μeff = μA
μA = 0   → μeff = 0
μB = 0   → μeff = 0
```

Não privilegia A ou B e preserva razoavelmente a escala dos coeficientes.

Box2D usa exatamente essa regra para friction. [Box2D](https://box2d.org/documentation/md_simulation.html)

### Minha escolha para seu motor

Para:

- `staticFriction`;
- `dynamicFriction`;

eu adotaria:

```
μeff = sqrt(μA μB)
```

como **fallback genérico**.

Depois:

```
μstatic >= μdynamic
```

deve continuar verdadeiro.

Se algum processamento produzir:

```
μdynamic > μstatic
```

eu corrigiria ou rejeitaria a configuração.

---

# 7. Produto

```
μeff = μA μB
```

Bullet tradicionalmente usa produto como parte da composição de propriedades de contato. [Debian Sources](https://sources.debian.org/src/critterding/1.0-beta12.1%2Bdfsg-1/src/utils/bullet/BulletCollision/CollisionDispatch/btManifoldResult.cpp?utm_source=chatgpt.com)

Funciona matematicamente, mas é bastante sensível à escala.

Por exemplo:

```
0.5 × 0.5 = 0.25
0.2 × 0.2 = 0.04
```

Valores abaixo de `1` caem rapidamente.

Para um motor com dezenas de tipos de bola, eu considero a média geométrica mais fácil de calibrar.

---

# 8. Atrito estático e cinético

Faça as combinações separadamente:

```
μs_eff = sqrt(μs_A μs_B)

μk_eff = sqrt(μk_A μk_B)
```

e não derive um necessariamente do outro.

Depois valide:

```
μs_eff >= μk_eff
```

Isso permitirá que:

```
Basketball + Wood
TennisBall + Concrete
Football + Grass
BowlingBall + OiledLane
```

tenham transições `stick → slip` diferentes.

---

# 9. Torsional / spin friction

Aqui eu seria mais cuidadoso.

O atrito responsável por frear uma rotação da bola em torno da normal depende fortemente de:

- área efetiva de contato;
- deformação;
- pressão;
- materiais;
- geometria;
- estado da superfície.

MuJoCo inclusive possui coeficientes separados para sliding, torsional e rolling friction. No modelo do MuJoCo, os coeficientes torsional/rolling têm semântica e unidades específicas do solver e não devem simplesmente ser interpretados como o mesmo `μ` adimensional de Coulomb. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

Para seu motor:

```
PairOverride
    ↓
geometricMean fallback
```

seria razoável **desde que seu `torsionalFriction` tenha a mesma definição para todos os materiais**.

---

# 10. Restituição é ainda mais claramente uma propriedade do par

O coeficiente de restituição:

```
e = velocidade de separação / velocidade de aproximação
```

não é uma propriedade intrínseca simples da bola.

Ele depende de:

- bola;
- superfície;
- velocidade;
- temperatura;
- pressão interna em bolas infláveis;
- deformação;
- material;
- regime do impacto.

Há estudos mostrando explicitamente dependência do COR com velocidade de impacto, inclusive em bolas e colisões elastoplásticas. [CiNii Research](https://cir.nii.ac.jp/crid/1361418519278468096?utm_source=chatgpt.com)

Portanto:

```
COR_ball(v)
```

não deveria ser achatado para:

```
restitution = 0.72
```

se você já tem uma curva experimental melhor.

---

# 11. `min(eA,eB)`

```
eeff = min(eA,eB)
```

Interpretação:

> o componente mais dissipativo domina.

Chrono usa `min` como estratégia padrão para restitution em sua estratégia de composição padrão. [GitHub](https://github.com/projectchrono/chrono/blob/main/src/chrono/physics/ChContactMaterial.h)

Problema:

```
SuperBall = 0.90
Concrete = 0.20

eeff = 0.20
```

Sua Super Ball deixaria praticamente de ser uma Super Ball.

---

# 12. `max(eA,eB)`

```
eeff = max(eA,eB)
```

É o que Box2D usa. [Box2D](https://box2d.org/documentation/md_simulation.html)

Favorece o comportamento do objeto mais elástico.

É excelente para um motor estilizado:

```
SuperBall + Floor → continua quicando muito
```

mas não representa adequadamente:

```
SuperBall + espuma muito macia
```

porque a superfície deveria absorver boa parte da energia.

---

# 13. Média geométrica

```
eeff = sqrt(eA eB)
```

É um compromisso simétrico interessante.

Exemplo:

```
eA = 0.9
eB = 0.4

eeff = 0.6
```

Mas continua tendo um problema conceitual:

> o que exatamente significa `eB = 0.4` de um piso isolado?

Restituição física precisa de um segundo corpo.

---

# 14. Produto

```
eeff = eA eB
```

É muito interessante **se um dos números não representar COR**, mas sim um multiplicador.

Por exemplo:

```
COR_ball(v) = 0.82

surface.restitutionScale = 0.90
```

então:

```
e_eff(v) =
    COR_ball(v)
    × surface.restitutionScale
```

resulta:

```
0.82 × 0.90 = 0.738
```

Essa interpretação faz bastante sentido para seu motor.

Ela é diferente de afirmar:

```
COR_ball × COR_surface
```

porque `surface.restitutionScale` é deliberadamente um **modifier**, não um COR físico independente.

---

# 15. Minha recomendação para restituição

Eu modelaria assim:

```
BallPhysics
    restitutionCurve(vImpact)

PhysicsMaterial
    restitutionScale
```

e usaria:

```
e_eff(vn) =
    clamp(
        COR_ball(|vn|) *
        surface.restitutionScale(|vn|),
        0,
        1
    )
```

Quando houver dados medidos diretamente:

```
Basketball + Wood
```

você ignora essa aproximação:

```
e_eff(v) = pairOverride.restitutionCurve(v)
```

Portanto:

```
Pair curve
    >
Ball COR curve × Surface modifier
    >
Generic material combine
    >
Default
```

Isso é muito melhor para suas bolas esportivas do que fingir que concreto, madeira ou aço possuem um COR físico universal.

---

# 16. Rigidez: aqui existe uma combinação fisicamente fundamentada

Se você representar A e B como duas molas lineares em série:

```
1/k_eff = 1/kA + 1/kB
```

portanto:

```
k_eff = kA kB / (kA + kB)
```

Equivalentemente, usando compliance:

```
C = 1/k
```

temos:

```
C_eff = C_A + C_B
```

Essa construção é usada em modelos de contato equivalentes e aparece também em documentação de softwares de dinâmica multicorpos. [Altair Help 2023](https://2023.help.altair.com/2023.1/hwsolvers/ms/topics/solvers/ms/xml-format_57.htm?utm_source=chatgpt.com)

---

# 17. Corpo macio contra corpo muito rígido

Considere:

```
k_surface >> k_ball
```

Então:

```
k_eff =
k_ball k_surface
------------------
k_ball + k_surface
```

Se:

```
k_surface → ∞
```

temos:

```
k_eff → k_ball
```

Portanto:

```
k_eff ≈ k_ball
```

é uma ótima aproximação para:

```
bola deformável + concreto
bola deformável + aço
bola deformável + vidro
```

desde que a superfície seja realmente muito mais rígida no regime de contato considerado.

---

# 18. Duas bolas deformáveis

Agora a aproximação:

```
k_eff ≈ k_ball
```

não funciona.

As duas se deformam:

```
Ball A
 ↘
  Contact deformation
 ↗
Ball B
```

Use:

```
C_eff = C_A + C_B
```

ou o modelo Hertziano correspondente.

---

# 19. Hertz deixa isso ainda mais físico

Para duas superfícies elásticas, Hertz utiliza propriedades equivalentes dos dois corpos.

Uma forma clássica é:

```
1/E* =
(1 - νA²)/EA
+
(1 - νB²)/EB
```

e, para duas esferas:

```
1/R* = 1/RA + 1/RB
```

com força normal:

```
F = (4/3) E* sqrt(R*) δ^(3/2)
```

Assim, módulo elástico, Poisson e geometria dos **dois corpos** participam do contato. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10048234/?utm_source=chatgpt.com)

### Para o seu jogo

Eu teria dois níveis:

```
SimpleContact:
    linear stiffness/compliance

AdvancedBallContact:
    E
    nu
    radius
    Hertz/Hunt-Crossley
```

Você não precisa obrigar toda parede, objeto ou personagem a usar Hertz.

---

# 20. Damping: cuidado máximo com dupla dissipação

Existem várias coisas diferentes chamadas “damping”:

```
material internal damping
contact damping
linear/angular body damping
COR
numerical damping
```

Elas **não são automaticamente adicionais**.

Hunt & Crossley desenvolveram justamente uma formulação de contato em que dissipação durante impacto é incorporada ao contato deformável; trabalhos posteriores como Lankarani–Nikravesh relacionam parâmetros de dissipação à restituição e ao impacto. [Bishtref](https://bishtref.com/articles/10.1115/1.3423596?utm_source=chatgpt.com)

Portanto isto pode ser errado:

```
COR = 0.7
+
contact damping alto
+
material damping alto
```

se os três vieram originalmente do mesmo experimento de queda.

Você estaria cobrando a mesma perda de energia várias vezes.

---

# 21. Eu separaria dois modos de colisão normal

## Modo A — rigid impulse

Use:

```
restitution
```

para controlar a perda no impacto.

```
normal impulse
+
COR
```

Nesse modo:

```
contactNormalDamping ≈ 0
```

salvo estabilização numérica cuidadosamente controlada.

---

## Modo B — compliant contact

Use:

```
stiffness
+
damping
+
deformation
```

Nesse caso, a restituição desejada pode servir como **alvo para calibrar o damping**, e não como um segundo impulso aplicado depois.

PhysX moderno faz uma distinção parecida: damping de contato atua no modo de contatos complacentes associado à rigidez de mola, em vez de ser apenas mais uma restituição aplicada indiscriminadamente. [NVIDIA Omniverse](https://nvidia-omniverse.github.io/PhysX/physx/5.6.1/_api_build/classPxMaterial.html)

Uma aproximação barata, para uma mola-amortecedor **linear**, é:

```
ζ = -ln(e) / sqrt(π² + ln²(e))
```

depois:

```
m_eff = mA mB / (mA + mB)

c = 2 ζ sqrt(k_eff m_eff)
```

Assim:

```
e_target
→ ζ
→ damping
```

em vez de:

```
e_target + damping arbitrário
```

Para contato Hertziano/não linear, Hunt–Crossley ou Lankarani–Nikravesh são escolhas mais coerentes.

---

# 22. Rolling resistance

Aqui novamente estamos diante de algo essencialmente relacionado ao contato.

A resistência ao rolamento real surge, entre outros mecanismos, da deformação local e dissipação no contato. A documentação do MuJoCo descreve rolling friction justamente como perda associada a deformações locais; a literatura de rolling contact de corpos viscoelásticos também deriva essa resistência a partir das propriedades elásticas/dissipativas do contato. [MuJoCo Docs](https://mujoco.readthedocs.io/en/stable/computation/?utm_source=chatgpt.com)

Por isso:

```
rollingResistance_ball
```

isoladamente é incompleto.

Uma bola de futebol:

```
no concreto → rola muito
na grama   → perde velocidade
na areia   → quase imediatamente é freada/afunda
```

sem a bola mudar.

---

# 23. Regras possíveis para rolling resistance

### Min

```
Crr = min(A,B)
```

Ruim.

A superfície mais “fácil” apagaria a perda da outra.

---

### Produto

```
Crr = A × B
```

Também problemático:

```
A = 0
```

elimina completamente a resistência.

---

### Média

```
Crr = (A+B)/2
```

Estável, mas pode diluir demais uma superfície extrema.

---

### Soma

```
Crr = A+B
```

Pode ser fisicamente interpretável **se A e B forem deliberadamente definidos como contribuições independentes**.

Mas isso é uma definição sua, não um coeficiente universal de rolling resistance.

---

### Máximo

```
Crr = max(A,B)
```

É um bom fallback de jogo:

> o elemento que mais dissipa durante rolamento domina.

Grama, carpete ou material macio então conseguem dominar uma bola naturalmente eficiente.

### Recomendação

```
PairOverride > Max
```

para um sistema simples.

---

# 24. Areia e grama precisam de mais do que Coulomb

Isto é importante para seu jogo.

Tentar representar:

```
Football + Sand
```

apenas aumentando:

```
dynamicFriction
```

não produzirá necessariamente um comportamento convincente.

Areia envolve:

```
sinkage
deformação do terreno
drag granular
resistência ao rolamento
perda por deslocamento do material
```

Grama pode envolver:

```
rolling drag
deformação das folhas/solo
irregularidade
```

Para jogo, não precisa simular o solo.

Faça:

```
ContactProperties {
    friction
    rollingResistance
    surfaceDrag
}
```

e, opcionalmente:

```
softSurfaceFactor
```

Isso custará quase nada comparado a uma simulação granular.

---

# 25. Estado da superfície

Não transforme:

```
Wood
```

permanentemente em:

```
WetWood
OilWood
DirtyWood
```

para cada combinação possível.

Tenha:

```
interface SurfaceState {
    wetness: number;   // 0..1
    oilLevel: number;  // 0..1
    softness: number;  // 0..1
}
```

O material permanece:

```
Wood
```

enquanto o contato naquele instante vira:

```
Wood + state
```

---

# 26. Exemplos

## Bola sobre grama

Base:

```
Football + Grass
```

Contato:

```
μ         = combinado
rolling   = alto
drag      = moderado/alto
softness  = aplicado
```

---

## Bola sobre areia

```
Football + Sand
```

Além de friction:

```
rollingResistance ↑↑
surfaceDrag ↑↑
restitution ↓
```

idealmente por pair/state override.

---

## Piso esportivo

Para uma combinação conhecida:

```
Basketball + SportsFloor
```

use medidas experimentais diretamente.

É exatamente o tipo de par que merece `PairOverride`.

---

## Pista de boliche oleada

Não faça:

```
BowlingLane.material.friction = novoValor
```

Faça:

```
oilLevel = 0...1
```

e altere a curva de atrito do contato:

```
μ_eff = f(
    μ_dry,
    oilLevel,
    slipSpeed
)
```

Assim diferentes trechos da pista podem ter diferentes níveis de óleo.

---

## Bola molhada sobre madeira

Você pode ter estado nos dois lados:

```
ballState.wetness
surfaceState.wetness
```

O `ContactModifier` reduz principalmente:

```
staticFriction
dynamicFriction
torsionalFriction
```

sem modificar permanentemente `BallMaterial` nem `WoodMaterial`.

---

## Borracha contra concreto

Este é justamente um exemplo em que eu procuraria preferencialmente dados do **par**.

Se existirem:

```
Rubber + Concrete
```

use o override.

Caso contrário:

```
sqrt(μRubber μConcrete)
```

continua sendo um fallback utilizável.

---

# 27. Dependência da velocidade

Seu sistema deveria aceitar três representações:

```
constant
curve
small LUT
```

Eu não usaria splines complexas no solver.

Uma LUT com:

```
4–8 pontos
```

e interpolação linear já é extremamente barata.

Por exemplo:

```
type ScalarProperty =
    | {
        type: "constant";
        value: number;
      }
    | {
        type: "curve";
        points: readonly [number, number][];
      };
```

---

# 28. Qual velocidade alimenta qual propriedade?

Essa distinção é muito útil:

|Propriedade|Variável da curva|
|---|---|
|COR|velocidade normal pré-impacto `|
|static/dynamic friction|velocidade tangencial/slip `|
|rolling resistance|velocidade de rolamento|
|torsional friction|spin em torno da normal|
|damping|velocidade normal/deformação, dependendo do modelo|

Portanto:

```
restitutionCurve.evaluate(abs(vNormal))
```

e não:

```
restitutionCurve.evaluate(length(linearVelocity))
```

Uma bola viajando a 50 m/s paralelamente ao chão pode ter:

```
vn ≈ 0
```

no contato.

---

# 29. Pair override

Eu faria o override **por propriedade**, e não tudo-ou-nada.

Exemplo:

```
Basketball + Wood
```

pode possuir dados experimentais de:

```
staticFriction
dynamicFriction
restitutionCurve
```

mas não de:

```
rollingResistance
torsionalFriction
damping
```

Então:

```
friction       → override
restitution    → override
rolling        → automatic combine
torsional      → automatic combine
```

Isso evita obrigá-lo a inventar números apenas porque possui dados para uma parte do contato.

Chrono permite estratégia de composição e modificação do material composto por contato; MuJoCo permite pares explicitamente definidos substituírem a combinação automática. São bons precedentes para esse desenho. [GitHub](https://github.com/projectchrono/chrono/blob/main/src/demos/mbs/demo_MBS_callbackSMC.cpp?utm_source=chatgpt.com)

---

# 30. Prioridade

Eu implementaria assim:

```
1. Material property
       ↓
2. Missing? → Default
       ↓
3. Evaluate curve for current speed
       ↓
4. Combine A + B
       ↓
5. PairOverride replaces known properties
       ↓
6. Runtime state modifier
       ↓
7. Validation/clamping
       ↓
8. ContactProperties
```

Em termos conceituais:

```
PairOverride > CombineRule > Default
```

e depois:

```
ContactProperties = applyStateModifiers(ContactProperties)
```

Se futuramente você tiver dados específicos:

```
Basketball + Wood + Wet
```

pode criar um **state-specific pair override** que tenha prioridade até sobre o modifier genérico de chuva.

---

# 31. Tabela principal das combine rules

Legenda:

```
✓   boa escolha genérica
△   útil dependendo da semântica
✗   geralmente inadequada
★   preferível com dados reais
```

|Propriedade|Min|Max|Média|Geométrica|Produto|Pair Override|
|---|---|---|---|---|---|---|
|**Atrito**|△|△|△|**✓**|△|**★**|
|**Restituição**|△|△|✓/△|✓/△|✓ se B for modifier|**★**|
|**Rigidez**|✗|✗|✗|✗|✗|★|
|**Damping**|△|△|△|△|✗|**★**|
|**Rolling resistance**|✗|**✓ fallback**|△|△|✗|**★**|

Para rigidez, nenhuma coluna representa a escolha física adequada. Use:

```
C_eff = C_A + C_B
```

ou:

```
k_eff = kA kB / (kA+kB)
```

Para damping, minha recomendação é ainda mais forte: **não selecione cegamente uma combine rule** se ele representa a mesma dissipação já descrita pelo COR.

---

# 32. Regras padrão que eu usaria

|Propriedade|Default recomendado|
|---|---|
|`staticFriction`|**geometric mean**|
|`dynamicFriction`|**geometric mean**|
|`torsionalFriction`|Pair override; geométrica como fallback|
|`restitution`|**`COR_ball(v) × surfaceModifier`**|
|`stiffness`|**series stiffness**|
|`compliance`|**sum**|
|`damping`|derivado/calibrado pelo modelo de contato|
|`rollingResistance`|**pair override; max como fallback**|

Esse conjunto é simples o suficiente para jogo e não força a mesma lógica matemática em propriedades que têm significados físicos completamente diferentes.

---

# 33. `PhysicsMaterial`

Eu faria algo semelhante a:

```
type Curve = {
    points: readonly [x: number, y: number][];
};

type ScalarValue =
    | { kind: "constant"; value: number }
    | { kind: "curve"; curve: Curve };

type CombineRule =
    | "min"
    | "max"
    | "average"
    | "geometricMean"
    | "multiply";

interface PhysicsMaterial {
    id: string;

    staticFriction: ScalarValue;
    dynamicFriction: ScalarValue;

    restitution: ScalarValue;

    // Use um deles como representação canônica.
    stiffness?: number;   // N/m
    compliance?: number;  // m/N

    damping?: ScalarValue;

    rollingResistance: ScalarValue;
    torsionalFriction: ScalarValue;

    combineRules?: {
        staticFriction?: CombineRule;
        dynamicFriction?: CombineRule;
        restitution?: CombineRule;
        rollingResistance?: CombineRule;
        torsionalFriction?: CombineRule;
    };
}
```

### Observação importante

Internamente eu escolheria **stiffness ou compliance como representação canônica**.

Não deixaria:

```
stiffness = 10000
compliance = 0.003
```

serem configurados independentemente e talvez contraditórios.

Faça:

```
compliance = 1 / stiffness
```

ou vice-versa.

---

# 34. Material da bola

Como sua bola possui muito mais informação que uma superfície comum:

```
interface BallContactMaterial extends PhysicsMaterial {
    restitutionCurve?: Curve;

    youngModulus?: number;
    poissonRatio?: number;

    pressure?: number;
}
```

Enquanto massa, raio e momento de inércia continuam em:

```
interface BallPhysics {
    mass: number;
    radius: number;
    inertia: number;

    material: BallContactMaterial;
}
```

Ou seja:

```
massa ≠ material
raio ≠ material
inércia ≠ material
```

Eles pertencem ao corpo.

---

# 35. `MaterialPairOverride`

```
interface MaterialPairOverride {
    materialA: string;
    materialB: string;

    staticFriction?: ScalarValue;
    dynamicFriction?: ScalarValue;

    restitutionCurve?: Curve;

    stiffness?: number;
    compliance?: number;
    damping?: ScalarValue;

    rollingResistance?: ScalarValue;
    torsionalFriction?: ScalarValue;
}
```

Eu armazenaria a chave de forma simétrica:

```
Basketball|Wood
```

igual a:

```
Wood|Basketball
```

Por exemplo:

```
function pairKey(a: string, b: string): string {
    return [a, b].sort().join("|");
}
```

Isso elimina duplicação.

---

# 36. `ContactContext`

Falta uma estrutura importantíssima:

```
interface ContactContext {
    normalImpactSpeed: number;
    slipSpeed: number;

    rollingSpeed: number;
    spinSpeed: number;

    normalForce?: number;

    stateA?: MaterialState;
    stateB?: MaterialState;
}
```

É ela que permite transformar:

```
property
```

em:

```
property(v, state)
```

sem modificar o material original.

---

# 37. `MaterialState`

```
interface MaterialState {
    wetness?: number;
    oilLevel?: number;
    softness?: number;
}
```

Futuramente você poderia adicionar:

```
temperature
contamination
wear
```

sem quebrar a arquitetura.

---

# 38. Resultado final: `ContactProperties`

```
interface ContactProperties {
    staticFriction: number;
    dynamicFriction: number;

    restitution: number;

    stiffness?: number;
    compliance?: number;
    damping?: number;

    rollingResistance: number;
    torsionalFriction: number;
}
```

Esse objeto é importante porque **o solver não deveria ficar pensando sobre madeira, borracha, basquete ou concreto**.

O solver só recebe:

```
μs
μk
e
k
c
Crr
μspin
```

e executa a física.

---

# 39. Funções

Eu dividiria desta forma:

```
combineFriction(
    a: number,
    b: number,
    rule: CombineRule
): number
```

```
combineRestitution(
    a: number,
    b: number,
    rule: CombineRule
): number
```

```
combineCompliance(
    complianceA: number,
    complianceB: number
): number
```

com:

```
return complianceA + complianceB;
```

---

```
combineStiffness(
    kA: number,
    kB: number
): number
```

```
return (kA * kB) / (kA + kB);
```

---

```
combineDamping(...)
```

mas eu faria essa função depender também de:

```
contactModel
```

porque não quero aplicar damping normal no modo rigid impulse sem saber por quê.

---

```
combineRollingResistance(...)
```

fallback:

```
return Math.max(a, b);
```

---

```
getPairOverride(
    materialA,
    materialB
)
```

e finalmente:

```
buildContactProperties(
    materialA,
    materialB,
    contactContext
): ContactProperties
```

---

# 40. Fluxo de `buildContactProperties()`

Conceitualmente:

```
function buildContactProperties(
    a: PhysicsMaterial,
    b: PhysicsMaterial,
    ctx: ContactContext
): ContactProperties {

    // 1. Avaliar propriedades individuais na velocidade atual.

    // 2. Combinar friction.

    // 3. Combinar/obter restitution.

    // 4. Somar compliance / calcular stiffness equivalente.

    // 5. Resolver damping de acordo com o contact model.

    // 6. Combinar rolling/spin friction.

    // 7. Procurar MaterialPairOverride.

    // 8. Substituir somente os campos presentes no override.

    // 9. Aplicar wetness/oil/softness.

    // 10. Clamps e validação.

    // 11. Retornar ContactProperties.
}
```

Uma otimização futura simples é cachear:

```
MaterialA + MaterialB
```

quando nenhuma propriedade depende de estado/velocidade.

As curvas dependentes de velocidade continuam sendo avaliadas durante o contato.

---

# 41. Uma melhoria que eu colocaria desde o começo: provenance

Para depuração:

```
interface ContactProperties {
    // ...

    source: {
        friction:
            | "default"
            | "combine"
            | "pairOverride";

        restitution:
            | "default"
            | "ballCurve"
            | "combine"
            | "pairOverride";
    };
}
```

Imagine sua bola começando a se comportar estranhamente.

Em vez de tentar adivinhar, seu debug overlay mostra:

```
Basketball × Wood

μs = 0.71
source = PairOverride

μd = 0.54
source = PairOverride

e = 0.68 @ 4.2 m/s
source = restitutionCurve

Crr = 0.013
source = CombineRule(Max)
```

Para desenvolver dezenas de bolas isso vai economizar muito tempo.

---

# 42. O que eu consideraria **propriedade verdadeira do par**

Preferencialmente:

```
static friction
dynamic friction
torsional friction
rolling resistance
COR(v)
impact damping
```

quando medidos experimentalmente.

Já propriedades mais ligadas ao corpo/material, como:

```
Young's modulus
Poisson ratio
compliance
geometry
```

podem alimentar um cálculo físico de equivalentes.

Isso produz uma distinção elegante:

```
Material properties
        ↓
contact model
        ↓
Pair properties
        ↓
solver
```

---

# 43. Arquitetura final que eu escolheria para seu jogo

Eu resumiria seu sistema assim:

```
BALL
│
├── mass
├── radius
├── inertia
├── pressure
│
└── BallMaterial
     ├── friction hints
     ├── COR_ball(v)
     ├── stiffness/compliance
     └── rolling/spin hints


SURFACE
│
└── PhysicsMaterial
     ├── friction hints
     ├── restitutionScale
     ├── stiffness/compliance
     ├── rolling/spin hints
     │
     └── SurfaceState
          ├── wetness
          ├── oilLevel
          └── softness


BallMaterial + SurfaceMaterial
              │
              ▼
       Automatic Combine
              │
              ▼
        Pair Override
              │
              ▼
        State Modifiers
              │
              ▼
       ContactProperties
              │
              ▼
            Solver
```

Essa arquitetura permite tranquilamente:

```
Basketball × Wood
Basketball × Concrete
Basketball × Grass

GolfBall × Wood
GolfBall × Concrete
GolfBall × Grass

SuperBall × Wood
SuperBall × Concrete
SuperBall × Grass
```

sem cadastrar:

```
nBalls × nSurfaces
```

manualmente.

Você só cadastra exceções quando realmente possui dados.

---

# 44. Fontes que valem guardar

Para a parte de mecânica de contato, eu colocaria estes livros no topo da bibliografia:

**K. L. Johnson — _Contact Mechanics_**: Hertz, contato normal/tangencial, rolamento e fundamentos de contato elástico. [Cambridge University Press](https://www.cambridge.org/core/books/contact-mechanics/E3707F77C2EBCE727C3911AFBD2E4AC2?utm_source=chatgpt.com)  
[Contact Mechanics — Cambridge University Press](https://www.cambridge.org/core/books/contact-mechanics/E3707F77C2EBCE727C3911AFBD2E4AC2?utm_source=chatgpt.com)

**Valentin L. Popov — _Contact Mechanics and Friction_**, 2ª ed.: Hertz, atrito, rolling contact, materiais viscoelásticos, borracha e lubrificação. [Springer Nature](https://link.springer.com/book/10.1007/978-3-662-53081-8?utm_source=chatgpt.com)  
[Contact Mechanics and Friction — Springer](https://link.springer.com/book/10.1007/978-3-662-53081-8?utm_source=chatgpt.com)

**Popov, Heß & Willert — _Handbook of Contact Mechanics_**: referência moderna, inclusive com tratamentos matemáticos de contatos axisimétricos. [Springer Nature](https://link.springer.com/book/10.1007/978-3-662-58709-6?utm_source=chatgpt.com)  
[Handbook of Contact Mechanics — Springer](https://link.springer.com/book/10.1007/978-3-662-58709-6?utm_source=chatgpt.com)

Para dissipação e restituição:

**Hunt & Crossley (1975), _Coefficient of Restitution Interpreted as Damping in Vibroimpact_** — base clássica para relacionar dissipação e contato não linear. [Bishtref](https://bishtref.com/articles/10.1115/1.3423596?utm_source=chatgpt.com)

**Lankarani & Nikravesh (1990), _A Contact Force Model With Hysteresis Damping for Impact Analysis of Multibody Systems_** — extensão bastante útil para contato contínuo em dinâmica multicorpos. [CiNii Research](https://cir.nii.ac.jp/crid/1363670319900909184?utm_source=chatgpt.com)

**Thornton (1997)** — restituição dependente da velocidade em colisões de esferas elásticas/elastoplásticas. [CiNii Research](https://cir.nii.ac.jp/crid/1361418519278468096?utm_source=chatgpt.com)

Para implementações de referência, eu guardaria especialmente:

- PhysX `PxCombineMode`: [PhysX — material combine modes](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/_api_build/struct_px_combine_mode.html?utm_source=chatgpt.com)
- Box2D: [Box2D — friction/restitution mixing](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)
- MuJoCo: [MuJoCo — contact parameters e explicit pairs](https://mujoco.readthedocs.io/en/stable/modeling.html?highlight=urdf&utm_source=chatgpt.com)
- Project Chrono: [Chrono — Contact Material Composition Strategy](https://api.projectchrono.org/10.0.0/classchrono_1_1_ch_contact_material_composition_strategy.html?utm_source=chatgpt.com)
- Unreal Engine: [Unreal — Physical Materials Reference](https://dev.epicgames.com/documentation/unreal-engine/physical-materials-reference-for-unreal-engine?utm_source=chatgpt.com)
- Rapier: [Rapier — collider friction/restitution](https://rapier.rs/docs/user_guides/templates/collider_friction/?utm_source=chatgpt.com)

---

# Minha recomendação final

Para o seu motor indie, eu **não tentaria encontrar uma fórmula universal de combinação para tudo**. Isso parece elegante inicialmente, mas mistura grandezas com naturezas físicas diferentes.

Eu usaria esta tabela como especificação inicial:

```
FRICTION
    geometricMean
    → pair override quando houver dado

RESTITUTION
    COR_ball(v) × surfaceModifier(v)
    → pair restitutionCurve(v) quando houver dado

STIFFNESS
    compliance em série
    Ceff = CA + CB

DAMPING
    derivado/calibrado pelo modelo de impacto
    → nunca somado cegamente ao COR

ROLLING
    max como fallback barato
    → pair override quando conhecido

TORSIONAL/SPIN
    geometricMean como fallback
    → pair override preferível

WET/OIL/SOFTNESS
    runtime modifiers
    → nunca alterar permanentemente o material base
```

Isso entrega exatamente o equilíbrio que você está procurando: **qualquer bola funciona imediatamente sobre qualquer superfície**, porém o motor pode ficar progressivamente mais realista à medida que você adiciona ensaios de `Basketball + Wood`, `Tennis + Court`, `BowlingBall + OiledLane` etc., sem reescrever o solver.

**Dica:** eu faria `ContactProperties` ser a única linguagem entendida pelo solver. O solver nunca deveria saber que está lidando com “basquete”, “madeira”, “areia” ou “óleo”; toda essa inteligência fica na camada de construção do contato. Essa separação vai facilitar muito quando você começar a colocar as 10+ bolas que já pesquisamos dentro do mesmo motor.