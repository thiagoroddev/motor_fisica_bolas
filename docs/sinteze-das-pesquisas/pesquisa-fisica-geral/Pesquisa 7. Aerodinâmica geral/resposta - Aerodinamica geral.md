# Aerodinâmica geral para um motor de física de bolas

A pesquisa aponta para uma arquitetura bem clara: **não vale a pena criar uma equação aerodinâmica diferente para cada bola**. O núcleo pode ser único:

\[ \text{estado da bola}+\text{estado do ar} \rightarrow v_{rel}, Re, S \rightarrow C_D,\ C_L,\ C_m \rightarrow F_{drag},F_{Magnus},\tau_{aero} \]

O que muda entre uma bola de golfe, futebol, tênis, baseball, vôlei ou ping-pong são principalmente **as curvas e parâmetros adimensionais**, não as equações fundamentais.

A literatura clássica de esfera, começando por Achenbach e por Clift, Grace & Weber, dá a base de Reynolds, separação e drag crisis; Mehta faz a ponte para bolas esportivas. Experimentos específicos mostram que dimples, feltro, costuras e painéis deslocam bastante as curvas aerodinâmicas. [Cambridge University Press](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/experiments-on-the-flow-past-spheres-at-very-high-reynolds-numbers/439D96006E69382A21B5EBA9E5645C65?utm_source=chatgpt.com)

Minha recomendação para o seu jogo é: **Nível 2 como motor padrão**, deixando características do Nível 3 ligadas individualmente em `BallPhysics`.

---

# 1. Velocidade relativa ao ar

## LEI FÍSICA

A aerodinâmica não deve usar diretamente a velocidade da bola em relação ao mundo.

Use:

\[ \boxed{\vec v_{rel}=\vec v_{ball}-\vec v_{air}} \]

onde:

- `v_ball` = velocidade da bola no mundo;
- `v_air` = velocidade local do ar;
- `v_rel` = velocidade da bola em relação ao ar.

O módulo é:

\[ \boxed{U=|\vec v_{rel}|} \]

e a direção normalizada:

\[ \boxed{\hat v=\frac{\vec v_{rel}}{U}} \]

A direção do fluxo de ar **vista pela bola** é justamente a direção contrária:

\[ \hat f=-\hat v \]

### Exemplo

Bola:

\[ v_{ball}=30\ \text{m/s} \]

vento a favor:

\[ v_{air}=10\ \text{m/s} \]

então:

\[ v_{rel}=20\ \text{m/s} \]

É `20 m/s`, e não `30 m/s`, que entra em drag, Reynolds e spin parameter.

Com vento contra de `10 m/s`:

\[ v_{air}=-10 \]\[ v_{rel}=30-(-10)=40\ \text{m/s} \]

NASA também formula drag em termos da velocidade do corpo em relação ao fluido e relaciona Reynolds à velocidade característica do escoamento. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-of-a-sphere/?utm_source=chatgpt.com)

## APROXIMAÇÃO PARA JOGO

Em ambiente fechado:

```
windVelocity = (0, 0, 0)
```

Logo:

```
vRel = ball.velocity
```

Em ambiente externo você apenas troca `windVelocity`.

Nenhuma outra parte do solver precisa saber se existe vento ou não.

---

# 2. Força de arrasto

## LEI FÍSICA

A equação padrão é:

\[ \boxed{ F_D=\frac12\rho C_D A U^2 } \]

Para uma esfera:

\[ \boxed{ A=\pi R^2 } \]

onde:

|Símbolo|Significado|Unidade SI|
|---|---|---|
|\(\rho\)|densidade do ar|kg/m³|
|\(C_D\)|coeficiente de arrasto|adimensional|
|\(A\)|área frontal|m²|
|\(U\)|velocidade relativa|m/s|
|\(F_D\)|força de arrasto|N|

A NASA usa exatamente essa forma da drag equation e ressalta que `CD` incorpora efeitos complexos de forma e escoamento. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/?utm_source=chatgpt.com)

A direção é contrária ao movimento relativo:

\[ \boxed{ \vec F_D = -\frac12\rho C_D A U^2\hat v } \]

Uma implementação vetorial conveniente é:

\[ \boxed{ \vec F_D = -\frac12\rho C_D A U\vec v_{rel} } \]

porque:

\[ U\vec v_{rel}=U^2\hat v \]

---

# 3. Da força para aceleração

## LEI FÍSICA

Newton:

\[ F=ma \]

portanto:

\[ \boxed{ \vec a_D=\frac{\vec F_D}{m} } \]

Isso explica uma diferença enorme entre bolas.

Duas bolas com tamanho parecido podem receber forças aerodinâmicas semelhantes, mas a de menor massa sofrerá aceleração muito maior.

Esse é um dos motivos pelos quais uma bola de ping-pong é muito mais sensível à aerodinâmica do que uma bola pesada.

A razão importante é aproximadamente:

\[ \boxed{ \frac{A}{m} } \]

Quanto maior `A/m`, maior a influência do ar.

---

# 4. Reynolds

## LEI FÍSICA

O Reynolds para a bola é:

\[ \boxed{ Re=\frac{\rho U D}{\mu} } \]

com:

\[ D=2R \]

Também pode ser escrito usando viscosidade cinemática:

\[ \boxed{ Re=\frac{UD}{\nu} } \]

pois:

\[ \nu=\frac{\mu}{\rho} \]

NASA define Reynolds como a relação entre efeitos inerciais e viscosos e destaca sua importância na mudança do comportamento do arrasto de esferas. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-of-a-sphere/?utm_source=chatgpt.com)

`Re` não possui unidade.

---

# 5. O significado de Reynolds para o jogo

Em uma bola:

\[ Re\propto UD \]

portanto ele aumenta se:

- a bola viajar mais rápido;
- a bola for maior;
- a densidade aumentar;
- a viscosidade diminuir.

O Reynolds influencia principalmente o estado da camada limite e a posição em que o fluxo se separa da superfície.

Para uma esfera isso é importantíssimo porque a separação do fluxo determina grande parte do arrasto.

Achenbach mediu esferas lisas entre aproximadamente:

\[ 5\times10^4 < Re < 6\times10^6 \]

e identificou grandes mudanças no escoamento, transição da camada limite e drag. [Cambridge University Press](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/experiments-on-the-flow-past-spheres-at-very-high-reynolds-numbers/439D96006E69382A21B5EBA9E5645C65?utm_source=chatgpt.com)

---

# 6. Por que `CD` não deve necessariamente ser constante

## LEI FÍSICA

Para uma esfera:

\[ C_D=C_D(Re,\text{superfície},\ldots) \]

não simplesmente:

\[ C_D=\text{constante} \]

A característica mais importante é a chamada **drag crisis**.

De forma simplificada:

```
Re pequeno/médio
       ↓
regime subcrítico
       ↓
transição da camada limite
       ↓
drag crisis
       ↓
queda forte de CD
       ↓
regime supercrítico
```

Achenbach é uma referência clássica para esse comportamento em esferas. [Cambridge University Press](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/experiments-on-the-flow-past-spheres-at-very-high-reynolds-numbers/439D96006E69382A21B5EBA9E5645C65?utm_source=chatgpt.com)

---

# 7. Rugosidade muda a drag crisis

Esse ponto é crucial para bolas esportivas.

Uma superfície rugosa pode promover a transição da camada limite mais cedo e deslocar a região crítica.

Por isso duas bolas com aproximadamente a mesma:

- massa;
- diâmetro;
- velocidade;

podem possuir aerodinâmica bastante diferente.

Haake, Goodwill & Carré encontraram correlação entre medidas de rugosidade de bolas esportivas, Reynolds de transição e `CD` após a transição. [Sage Journals](https://journals.sagepub.com/doi/10.1243/0954406jmes414?utm_source=chatgpt.com)

---

# 8. Futebol: um ótimo exemplo

Os experimentos com bolas modernas mostram que simplesmente trocar o painelamento altera a drag crisis.

Valores experimentais reportados para quatro modelos incluíram aproximadamente:

|Bola|\(Re_{cr}\)|
|---|---|
|Roteiro|\(2.2\times10^5\)|
|Teamgeist II|\(2.8\times10^5\)|
|Jabulani|\(3.3\times10^5\)|
|Tango 12|\(2.4\times10^5\)|

Os mínimos de `CD` medidos estavam aproximadamente na região de `0.12–0.15`. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3657093/?utm_source=chatgpt.com)

Estudos posteriores confirmaram que geometria, comprimento e volume das ranhuras dos painéis alteram a separação do fluxo e a região crítica. [MDPI](https://www.mdpi.com/2076-3417/11/1/296?utm_source=chatgpt.com)

Portanto:

> não existe uma única `CDCurve` universal de “bola de futebol”.

Mas existe uma **mesma equação de drag usando curvas diferentes**.

---

# 9. Bola de golfe

Os dimples são um exemplo ainda mais forte.

Bearman & Harvey mediram drag e lift em função de Reynolds e spin e mostraram que as covinhas fazem a transição crítica ocorrer em Reynolds menor do que em uma esfera lisa. Até o formato das covinhas alterou `CD` e `CL`. [Cambridge University Press](https://www.cambridge.org/core/journals/aeronautical-quarterly/article/abs/golf-ball-aerodynamics/67FE0903DB1CC12001F1ED1B1261C4B9?utm_source=chatgpt.com)

Logo:

```
golfBall.dragCurve
```

é diferente de:

```
smoothSphere.dragCurve
```

mesmo que ambas usem:

\[ F_D=\frac12\rho C_DA U^2 \]

---

# 10. Tênis

Tênis é outro caso interessante porque o feltro não é apenas uma pequena rugosidade.

A revisão de Mehta, Alam & Subic encontrou valores de:

\[ C_D\approx0.6-0.7 \]

para bolas novas sem rotação e comportamento bastante diferente de uma esfera lisa; os filamentos do feltro contribuem diretamente para o arrasto. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/jst.11?utm_source=chatgpt.com)

Além disso, Haake et al. encontraram spin decay do tênis mais de seis vezes maior que o de bolas de golfe, atribuído ao maior atrito aerodinâmico do feltro. [Sage Journals](https://journals.sagepub.com/doi/10.1243/0954406jmes414?utm_source=chatgpt.com)

Isso reforça a ideia de separar:

```
dragCurve
```

de:

```
spinDecay
```

---

# 11. Baseball e softball

As costuras alteram tanto drag quanto forças laterais.

Experimentos com baseball e softball mostraram que suas costuras e orientação podem impedir uma drag crisis tão limpa quanto a observada em uma esfera lisa. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1877705812016293?utm_source=chatgpt.com)

Kensrud, Smith, Nathan e Nevins encontraram correlação forte entre altura da costura e `CD` de baseballs. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1877705815014654?utm_source=chatgpt.com)

Isso significa que `surfaceRoughnessFactor` sozinho não representa tudo.

Para baseball eu usaria principalmente:

```
CDCurve
CLCurve
lowSpinInstability
aeroStabilityFactor
```

e deixaria `surfaceRoughnessFactor` como um parâmetro auxiliar.

---

# 12. Vôlei e orientação dos painéis

Vôlei é especialmente interessante porque o painelamento influencia inclusive o voo de float serve.

Ensaios encontraram Reynolds críticos diferentes não só entre diferentes bolas, mas entre **orientações diferentes da mesma bola**. [Repositório NMU](https://commons.nmu.edu/isbs/vol36/iss1/212/?utm_source=chatgpt.com)

Então a versão ultra-realista teria:

\[ C_D=C_D(Re,\text{orientation}) \]

Mas isso já começa a ficar caro e excessivamente específico.

## APROXIMAÇÃO PARA JOGO

Use:

\[ C_D=C_D(Re) \]

e transforme a variação por orientação em uma pequena instabilidade aerodinâmica opcional.

Muito melhor custo/benefício.

---

# 13. Vale a pena calcular Reynolds em tempo real?

Sim.

O custo é praticamente irrelevante:

```
Re = rho * speed * diameter / mu
```

São apenas algumas operações por bola.

Para o seu motor genérico eu prefiro:

```
CD = dragCurve(Re)
```

em vez de:

```
CD = dragCurve(speed)
```

porque Reynolds já incorpora:

- tamanho da bola;
- velocidade;
- densidade do ar;
- viscosidade.

Uma curva por velocidade só é equivalente se:

- diâmetro permanecer fixo;
- densidade permanecer fixa;
- viscosidade permanecer fixa.

## Recomendação

### Motor geral

```
CD(Re)
```

### Bola simplificada

Também permita:

```
CD = constant
```

### Preset extremamente otimizado

Uma bola específica pode usar:

```
CD(speed)
```

se você quiser pré-calibrar tudo.

---

# 14. Representando `CD(Re)` barato

Não precisa de função complicada.

Minha preferência seria uma pequena LUT.

Por exemplo:

```
dragCurve = [
  { re: 5.0e4, cd: 0.48 },
  { re: 1.5e5, cd: 0.46 },
  { re: 2.2e5, cd: 0.35 },
  { re: 2.8e5, cd: 0.18 },
  { re: 4.0e5, cd: 0.20 },
  { re: 8.0e5, cd: 0.22 },
];
```

Os valores acima são apenas **exemplo de estrutura**, não uma curva universal.

Faça interpolação entre dois pontos.

Com algo como 6–16 pontos por bola você já consegue representar muito bem:

```
subcrítico
↓
entrada da crise
↓
mínimo
↓
saída da crise
↓
supercrítico
```

Não precisa de spline pesada.

---

# 15. Efeito Magnus

## LEI FÍSICA

Uma bola em rotação produz uma força aproximadamente perpendicular ao movimento.

A forma baseada em coeficiente é:

\[ \boxed{ F_L= \frac12\rho C_L A U^2 } \]

A direção Magnus pode ser determinada pelo produto vetorial:

\[ \boxed{ \vec d_M=\vec\omega\times\vec v_{rel} } \]

e depois normalizada:

\[ \hat d_M= \frac{\vec\omega\times\vec v_{rel}} {|\vec\omega\times\vec v_{rel}|} \]

Logo:

\[ \boxed{ \vec F_M= \frac12\rho C_L A U^2\hat d_M } \]

Rubinow & Keller derivaram a força transversal para uma esfera rotativa no regime de baixo Reynolds, enquanto os trabalhos modernos sobre bolas esportivas geralmente expressam a força por um coeficiente de lift medido experimentalmente. [Cambridge University Press](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/abs/transverse-force-on-a-spinning-sphere-moving-in-a-viscous-fluid/4AC1970527C8C9EAD7D65A412431A492?utm_source=chatgpt.com)

---

# 16. Só o spin perpendicular importa para Magnus clássico

Em 3D, vale a pena calcular:

\[ \boxed{ \vec\omega_\perp = \vec\omega- (\vec\omega\cdot\hat v)\hat v } \]

Ou seja, remove a componente de rotação paralela ao voo.

Depois:

\[ \boxed{ \vec F_M \parallel \vec\omega_\perp\times\vec v_{rel} } \]

Assim o mesmo código produz:

```
backspin  → força para cima
topspin   → força para baixo
sidespin  → força lateral
spin 3D   → combinação lateral + vertical
```

Esse tratamento vetorial também aparece em simuladores modernos de voo de bolas como implementações de golf ball flight. [GitHub](https://github.com/WillerZ/golf-ball-flight/blob/main/specs/ni_slow-detail-spec.md?utm_source=chatgpt.com)

---

# 17. Spin parameter

## LEI FÍSICA / MODELO AERODINÂMICO

Uma variável extremamente útil é:

\[ \boxed{ S=\frac{\omega R}{U} } \]

Para o sistema 3D eu usaria:

\[ \boxed{ S= \frac{|\omega_\perp|R} {\max(U,\epsilon)} } \]

`S` é adimensional.

Ele compara aproximadamente:

```
velocidade superficial causada pela rotação
                 ωR

com

velocidade de translação da bola
                 U
```

Nathan mediu baseballs entre aproximadamente `S = 0.09–0.595` e encontrou que, a `S` fixo, `CL` não dependia fortemente da velocidade na faixa experimental estudada. Isso torna `CL(S)` uma aproximação bastante atraente para jogos. [DOI](https://doi.org/10.1119/1.2805242?utm_source=chatgpt.com)

---

# 18. Melhor modelo de `CL` para o jogo

A forma completa poderia ser:

\[ \boxed{ C_L=f(S,Re) } \]

Mas para um indie eu usaria como padrão:

\[ \boxed{ C_L=f(S) } \]

e somente bolas especiais teriam correção de Reynolds.

Isso é um ótimo compromisso entre custo e realismo.

---

# 19. Evite `CL` constante perto de spin zero

Se você usar:

```
CL = 0.20
```

mesmo quando:

```
ω → 0
```

a bola continuará recebendo lift.

Isso não é desejável para Magnus.

Uma aproximação mínima melhor seria:

\[ \boxed{ C_L=k_LS } \]

com saturação:

\[ C_L= \min(C_{L,max},k_LS) \]

Assim:

\[ \omega\rightarrow0 \Rightarrow S\rightarrow0 \Rightarrow C_L\rightarrow0 \]

Praticamente o mesmo custo de uma constante, mas fisicamente muito melhor.

---

# 20. `CLCurve`

Uma versão Nível 2:

```
liftCurve = [
  { spin: 0.00, cl: 0.00 },
  { spin: 0.10, cl: 0.08 },
  { spin: 0.20, cl: 0.15 },
  { spin: 0.40, cl: 0.24 },
  { spin: 0.70, cl: 0.30 },
];
```

Novamente, apenas exemplo estrutural.

Interpolação linear é suficiente.

Experimentos de futebol também extraíram `CL` em função do spin parameter a partir da trajetória das bolas. [DOI](https://doi.org/10.1088/0143-0807/31/4/007?utm_source=chatgpt.com)

---

# 21. Drag e Magnus podem compartilhar cálculo

Primeiro:

\[ q=\frac12\rho U^2 \]

`q` é a pressão dinâmica.

Depois:

\[ F_D=qAC_D \]\[ F_M=qAC_L \]

Então cada step pode calcular apenas uma vez:

```
const q = 0.5 * rho * speed * speed;
const qA = q * referenceArea;
```

e reutilizar:

```
dragMagnitude   = qA * cd;
magnusMagnitude = qA * cl;
```

Bem barato.

---

# 22. Spin decay aerodinâmico

Aqui existem dois níveis de modelagem.

## LEI FÍSICA

O ar pode exercer torque contrário à rotação.

Uma forma aerodinâmica genérica é:

\[ \boxed{ \tau_A=qAR C_m } \]

onde:

- `q` = pressão dinâmica;
- `A` = área de referência;
- `R` = raio;
- `Cm` = coeficiente de momento.

Direção:

\[ \boxed{ \vec\tau_A = -qAR C_m\hat\omega } \]

E:

\[ \boxed{ \dot{\vec\omega}=I^{-1}\vec\tau } \]

Para uma esfera com inércia escalar:

\[ \boxed{ \alpha=\frac{\tau}{I} } \]

Modelos de partículas esféricas em fluidos frequentemente escrevem um torque de drag rotacional utilizando um coeficiente próprio e velocidade angular relativa. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0920410517304825?utm_source=chatgpt.com)

---

# 23. `Cm` não deveria continuar constante até `ω = 0`

Se você simplesmente usar:

\[ \tau=-qAR C_m \]

com `Cm` constante, terá torque finito mesmo quando:

\[ \omega\rightarrow0 \]

e isso pode atravessar zero numericamente.

Melhor:

\[ C_m=C_m(S,Re) \]

com:

\[ C_m\rightarrow0 \quad\text{quando}\quad S\rightarrow0 \]

ou usar diretamente um modelo de amortecimento angular.

---

# 24. Spin decay exponencial

## APROXIMAÇÃO PARA JOGO

A opção mais simples e robusta:

\[ \boxed{ \frac{d\omega}{dt}=-\lambda\omega } \]

cuja solução é:

\[ \boxed{ \omega(t)=\omega_0e^{-\lambda t} } \]

No código:

```
omega *= Math.exp(-lambda * dt);
```

Isso é melhor que:

```
omega *= 1 - lambda * dt;
```

porque a exponencial:

- não depende tanto do timestep;
- nunca troca o sinal acidentalmente;
- continua estável para `dt` maior.

---

# 25. Spin decay dependente da velocidade

Uma aproximação ainda melhor:

\[ \boxed{ \frac{d\omega}{dt} = -k_sU\omega } \]

Então:

\[ \omega_{new} = \omega e^{-k_sU\Delta t} \]

Essa formulação faz o spin cair mais depressa quando a bola atravessa o ar mais rapidamente.

Implementações de voo de golf ball usam modelos desse tipo; um exemplo aberto aplica decay proporcional a `U ω / R`. [GitHub](https://github.com/WillerZ/golf-ball-flight/blob/main/specs/ni_slow-detail-spec.md?utm_source=chatgpt.com)

Nathan também analisou modelos de spin-down em baseball nos quais o decay é aproximadamente exponencial sob hipóteses simples. [StudyLib](https://studylib.net/doc/18725248/the-effect-of-spin-down-on-the-flight-of-a-baseball?utm_source=chatgpt.com)

---

# 26. Comparação dos modelos de spin decay

|Modelo|Forma|Custo|Uso|
|---|---|---|---|
|linear|`ω -= k dt`|mínimo|pouco recomendável|
|exponencial|`ω *= exp(-λdt)`|mínimo|excelente para jogo|
|dependente de velocidade|`exp(-k U dt)`|mínimo|**minha escolha**|
|torque físico|`τ=qARCm`|baixo|bolas com dados bons|
|`Cm(S,Re)`|curva/LUT|baixo-médio|modo avançado|

Eu faria:

```
spinDecayMode:
  none
  exponential
  airspeedExponential
  momentCoefficient
```

Não aplique `spinDecay` e `Cm` ao mesmo tempo, senão você duplica a dissipação.

---

# 27. Efeito da superfície

A literatura confirma algo muito importante para o seu design:

> detalhes geométricos pequenos podem ser eliminados do mesh físico e reaparecer como coeficientes aerodinâmicos.

Isso vale especialmente para:

|Bola|Principal efeito|
|---|---|
|golfe|dimples deslocam crise e alteram `CD/CL`|
|tênis|feltro aumenta drag e torque de spin|
|baseball|costuras alteram drag e forças laterais|
|softball|costuras/orientação alteram aerodinâmica|
|futebol|sulcos/painéis deslocam crise|
|vôlei|painéis e orientação alteram crise/instabilidade|
|basquete|textura/ribs podem ser absorvidos no perfil aerodinâmico|
|ping-pong|seam/textura podem ser tratados por perfil medido|

Golfe, tênis, baseball/softball, futebol e vôlei possuem evidência experimental particularmente forte para esse tipo de efeito. [Cambridge University Press](https://www.cambridge.org/core/journals/aeronautical-quarterly/article/abs/golf-ball-aerodynamics/67FE0903DB1CC12001F1ED1B1261C4B9?utm_source=chatgpt.com)

---

# 28. `surfaceRoughnessFactor`

Eu evitaria interpretar isso literalmente como algo como:

```
rugosidade Ra = X
```

e transformar diretamente em força.

A relação entre rugosidade real e aerodinâmica depende de:

- tamanho da rugosidade;
- razão rugosidade/diâmetro;
- geometria;
- distribuição;
- Reynolds.

## APROXIMAÇÃO PARA JOGO

Faça `surfaceRoughnessFactor` agir sobre **a curva**, não diretamente sobre a força.

Exemplo:

\[ Re_{effective}=Re\cdot f_{roughness} \]

Assim uma superfície que provoca transição mais cedo pode deslocar a drag crisis horizontalmente.

---

# 29. `dragCrisisModifier`

Eu daria a ele uma interpretação bem definida.

Por exemplo:

```
dragCrisisModifier: {
    reynoldsScale: number;
    depthScale: number;
    transitionWidth: number;
}
```

Assim você pode alterar:

```
posição da crise
profundidade da queda de CD
largura da transição
```

sem inventar geometria de painel ou covinha.

---

# 30. `surfaceAeroFactor`

Deixaria como multiplicador final opcional:

\[ C_D'=C_D\cdot surfaceAeroFactor \]

Mas cuidado.

Se você já tem uma `CDCurve` experimental para aquela bola, o efeito da superfície **já está dentro dela**.

Nesse caso:

```
surfaceAeroFactor = 1
```

É principalmente útil quando você estiver partindo de uma curva genérica.

---

# 31. Instabilidade em baixo spin

Aqui entramos em outro fenômeno.

Não é Magnus comum.

Exemplos:

- baseball knuckleball;
- soccer knuckleball;
- float serve de vôlei;
- seam-shifted wake.

Watts & Sawyer mostraram experimentalmente que um baseball com rotação muito lenta pode sofrer forças laterais que mudam conforme as costuras mudam de orientação. [ResearchGate](https://www.researchgate.net/publication/239748618_Aerodynamics_of_a_knuckleball?utm_source=chatgpt.com)

Experimentos de soccer knuckleball encontraram forças aerodinâmicas laterais/verticais oscilatórias e associação com estruturas de vórtice; um estudo mediu frequência média de força da ordem de `3,5 Hz` naquele experimento específico. Isso não deve ser transformado em frequência universal para todas as bolas. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1877705810002699?utm_source=chatgpt.com)

---

# 32. Seam-shifted wake

É importante separar isso de “ruído”.

Experimentos modernos com baseball mostraram que determinadas orientações das costuras deslocam assimetricamente o ponto de separação e produzem força lateral **repetível**. [Sage Journals](https://journals.sagepub.com/doi/10.1177/1754337120961609?utm_source=chatgpt.com)

Ou seja:

```
seam-shifted wake ≠ random()
```

Existe uma relação causal com:

```
orientação
costura
escoamento
```

---

# 33. Modelo low-spin barato

## MODELO AERODINÂMICO

Ative somente quando:

\[ U>U_{min} \]

e:

\[ S<S_{threshold} \]

Crie:

\[ qA=\frac12\rho U^2A \]

e uma pequena força perpendicular:

\[ \boxed{ F_{instability} = qA C_{inst}\,g(U)\,h(S) } \]

onde:

- `g(U)` ativa gradualmente com velocidade;
- `h(S)` desaparece quando o spin sobe;
- `Cinst` é específico da bola.

Por exemplo:

```
spinGate =
1 - smoothstep(
    lowSpinThreshold,
    lowSpinThreshold * 1.5,
    spinParameter
)
```

---

# 34. A direção da instabilidade

Construa dois eixos perpendiculares a `vRel`:

```
e1
e2
```

e use um estado persistente:

\[ \phi_{t+\Delta t} = \phi_t+2\pi f\Delta t \]

Depois:

\[ \hat d= \cos(\phi)e_1+\sin(\phi)e_2 \]

Isso produz uma força lateral oscilatória correlacionada no tempo.

Muito melhor que:

```
randomVectorEveryFrame()
```

---

# 35. `aeroNoise`

Se quiser irregularidade:

```
aeroNoise
```

deve ser **ruído filtrado e contínuo**, por exemplo:

- Perlin/simplex temporal;
- ruído de baixa frequência;
- Ornstein–Uhlenbeck;
- noise interpolado.

Nunca:

```
Math.random()
```

a cada physics step.

Isso produziria jitter artificial de alta frequência, não wake instability.

---

# 36. Estrutura sugerida para low-spin

```
interface LowSpinInstability {
    enabled: boolean;

    lowSpinThreshold: number;      // spin parameter S
    minimumAirSpeed: number;       // m/s

    instabilityStrength: number;   // coefficient-like scale
    instabilityFrequency: number;  // Hz

    aeroNoise: number;
    aeroStabilityFactor: number;

    orientationCoupling?: number;
}
```

Para baseball, `orientationCoupling` pode ter importância.

Para futebol/vôlei, você pode usar principalmente força oscilatória e noise correlacionado.

---

# 37. Vento

## PARÂMETRO DO AMBIENTE

O vento não deve adicionar uma “força de vento” diretamente.

Ele muda:

\[ \vec v_{rel} \]

e daí automaticamente muda:

\[ Re \]\[ q \]\[ C_D \]\[ C_L \]\[ F_D \]\[ F_M \]

Essa é a arquitetura fisicamente coerente.

---

# 38. Vento constante

```
vAir = environment.windVelocity;
```

Então:

```
vRel = ball.velocity - vAir;
```

Só isso.

---

# 39. Rajadas

Uma rajada pode ser:

\[ v_{air}(t) = v_{base}+v_{gust}(t) \]

Faça `vGust(t)` suave.

Exemplo conceitual:

```
base wind
+
low-frequency noise
+
occasional gust envelope
```

---

# 40. Vento espacial

Para mapas externos:

\[ \boxed{ \vec v_{air} = \vec v_{air}(\vec x,t) } \]

A interface fica muito simples:

```
sampleWind(position, time)
```

Pode existir:

```
campo aberto
prédio protegendo vento
túnel
ventilador
rajada local
explosão
corrente ascendente
```

sem modificar o solver da bola.

---

# 41. AirEnvironment

Eu faria:

```
interface AirEnvironment {
    airDensity: number;          // kg/m³
    dynamicViscosity: number;    // Pa·s

    windVelocity: Vec3;          // m/s

    temperature?: number;        // K
    altitude?: number;           // m

    sampleWind?: (
        position: Vec3,
        time: number
    ) => Vec3;
}
```

Apesar de você ter pedido `airViscosity`, eu usaria o nome:

```
dynamicViscosity
```

para deixar claro que é:

\[ \mu \]

e não a viscosidade cinemática:

\[ \nu \]

---

# 42. O que realmente precisa existir em runtime

Normalmente:

```
airDensity
dynamicViscosity
windVelocity
```

Só.

`temperature`, `altitude` e `pressure` podem ser utilizados para **calcular os valores acima quando o cenário carregar**.

Não precisam necessariamente participar de cada physics step.

---

# 43. Altitude e densidade

A densidade depende de:

- pressão;
- temperatura;
- altitude;
- umidade, se você quiser ser ainda mais preciso.

NASA fornece aproximadamente, em condições padrão ao nível do mar:

\[ \rho\approx1.229\;kg/m^3 \]

e:

\[ \mu\approx1.73\times10^{-5}\;Pa\,s \]

com temperatura padrão de aproximadamente `15 °C`. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/air-properties-definitions/?utm_source=chatgpt.com)

Para gás ideal seco:

\[ \boxed{ \rho=\frac{p}{R_{air}T} } \]

---

# 44. Só `airDensity` é suficiente?

### Nível 1

Sim.

Se:

```
CD = constante
CL = simples
```

então altitude e temperatura podem ser resumidas praticamente em:

```
airDensity
```

### Nível 2/3

Se:

```
CD = CD(Re)
```

então Reynolds também depende de:

\[ \mu \]

Nesse caso é interessante manter:

```
dynamicViscosity
```

Mesmo assim não precisa simular atmosfera.

Calcule uma vez quando o ambiente mudar.

---

# 45. Integração numérica

As forças totais em voo seriam:

\[ \boxed{ \vec F= m\vec g + \vec F_D + \vec F_M + \vec F_{instability} } \]

Então:

\[ \boxed{ \vec a=\frac{\vec F}{m} } \]

e torque:

\[ \boxed{ \vec\alpha=I^{-1}\vec\tau } \]

---

# 46. Semi-implicit Euler

Para jogo eu continuaria com semi-implicit Euler:

```
velocity += acceleration * dt;
position += velocity * dt;
```

em vez de:

```
position += velocity * dt;
velocity += acceleration * dt;
```

Fiedler mostra por que semi-implicit Euler tende a ser muito mais estável para sistemas físicos em tempo real e recomenda timestep fixo. [Gaffer On Games](https://www.gafferongames.com/post/integration_basics/?utm_source=chatgpt.com)

Box2D também recomenda fixed timestep e utiliza substeps para aumentar precisão quando necessário. [Box2D](https://box2d.org/documentation/md_simulation.html?utm_source=chatgpt.com)

---

# 47. Problema das bolas leves

Drag produz:

\[ a_D = \frac{ \frac12\rho C_DAU^2 }{m} \]

Portanto:

\[ a_D\propto\frac{A}{m}U^2 \]

Uma bola muito leve pode sofrer grande variação de velocidade durante um único frame.

Isso é particularmente relevante para ping-pong.

---

# 48. Um teste barato de estabilidade

Defina:

\[ \beta= \frac{\frac12\rho C_DA}{m} \]

Então:

\[ a_D=\beta U^2 \]

Durante um step:

\[ \frac{\Delta U}{U} \approx \beta U\Delta t \]

Defina:

\[ \boxed{ \chi=\beta U\Delta t } \]

`χ` mede aproximadamente quanto o drag quer mudar a velocidade relativa em um timestep.

## APROXIMAÇÃO PARA JOGO

Uma regra prática que eu usaria:

```
χ < 0.05 → tranquilo
χ < 0.10 → normalmente ótimo
χ grande → substep
```

Esses limites são critérios de engenharia para o jogo, não constantes físicas.

---

# 49. Substeps adaptativos

Em vez de executar tudo a `240 Hz`, você pode fazer:

```
heavy slow ball       → 1 aero step
normal sports ball    → 1 aero step
fast/light ball       → 2 aero steps
extreme ping-pong     → 4 aero steps
```

Isso mantém custo baixo.

---

# 50. Um truque ainda mais estável para drag

Para drag quadrático puro:

\[ \frac{dU}{dt} = -\beta U^2 \]

a solução durante um pequeno intervalo é:

\[ \boxed{ U_{new} = \frac{U} {1+\beta U\Delta t} } \]

Isso significa que você pode tratar o drag de forma quase analítica.

Grande vantagem:

```
drag nunca atravessa zero
```

e não pode artificialmente lançar a bola na direção contrária por overshoot numérico.

É uma excelente otimização opcional para bolas muito leves.

---

# 51. Estrutura `AerodynamicProperties`

Eu mudaria levemente sua proposta para permitir níveis diferentes de complexidade:

```
interface AerodynamicProperties {
    referenceArea: number; // m², normalmente PI * R²

    drag: {
        mode: "constant" | "reynoldsCurve";
        coefficient?: number;
        curve?: Curve1D;
    };

    lift: {
        mode: "linearSpin" | "spinCurve" | "spinReCurve";
        coefficient?: number;
        curve?: Curve1D;
        maxCoefficient?: number;
    };

    spinDecay: {
        mode:
            | "none"
            | "exponential"
            | "airspeedExponential"
            | "momentCoefficient";

        rate?: number;
        airspeedRate?: number;
    };

    aerodynamicTorqueCoefficient?: Curve1D;

    surfaceAeroFactor: number;

    surfaceRoughnessFactor: number;

    dragCrisisModifier?: {
        reynoldsScale: number;
        depthScale: number;
        transitionWidth: number;
    };

    aeroStabilityFactor: number;

    lowSpinInstability?: LowSpinInstability;
}
```

---

# 52. Área de referência pode ser derivada

Para todas as suas bolas esféricas:

\[ A=\pi R^2 \]

Logo, na prática `referenceArea` nem precisa ser armazenada.

Pode ser:

```
referenceArea = Math.PI * radius * radius;
```

Eu só manteria um override para experimentos.

---

# 53. Estrutura global

```
interface AirEnvironment {
    airDensity: number;        // rho, kg/m³
    dynamicViscosity: number;  // mu, Pa·s

    windVelocity: Vec3;        // m/s

    sampleWind?: (
        position: Vec3,
        time: number
    ) => Vec3;
}
```

Isso já é suficiente para praticamente todo o motor.

---

# 54. Funções do núcleo

```
computeRelativeAirVelocity(
    ballVelocity,
    airVelocity
)

computeReynolds(
    airDensity,
    speed,
    diameter,
    dynamicViscosity
)

getDragCoefficient(
    aerodynamicProperties,
    reynolds
)

computeDragForce(
    vRel,
    airDensity,
    referenceArea,
    cd
)

computeSpinParameter(
    angularVelocity,
    radius,
    vRel
)

getLiftCoefficient(
    aerodynamicProperties,
    spinParameter,
    reynolds
)

computeMagnusForce(
    vRel,
    angularVelocity,
    airDensity,
    referenceArea,
    cl
)

computeAerodynamicTorque(
    angularVelocity,
    speed,
    reynolds,
    spinParameter,
    properties
)

applySpinDecay(
    angularVelocity,
    airSpeed,
    dt,
    properties
)

computeLowSpinInstability(
    state,
    environment,
    dt
)
```

---

# 55. Pipeline completo de um timestep

A ordem que eu usaria é:

```
Ball state
   ↓
sampleWind(position, time)
   ↓
vRel = velocity - wind
   ↓
speed = |vRel|
   ↓
Reynolds
   ↓
CD
   ↓
Drag
   ↓
ω perpendicular
   ↓
Spin parameter
   ↓
CL
   ↓
Magnus
   ↓
Low-spin instability (opcional)
   ↓
Aerodynamic torque / spin decay
   ↓
Σ forces
   ↓
Σ torques
   ↓
integrator
```

Essa estrutura é extremamente reutilizável.

---

# 56. Pseudocódigo

```
function computeAerodynamics(
    ball: BallState,
    physics: BallPhysics,
    air: AirEnvironment,
    time: number,
    dt: number
) {
    const wind =
        air.sampleWind?.(ball.position, time)
        ?? air.windVelocity;

    const vRel = ball.velocity.sub(wind);
    const speed = vRel.length();

    if (speed < 1e-5) {
        return zeroAerodynamicResult();
    }

    const vHat = vRel.div(speed);

    const radius = physics.radius;
    const diameter = radius * 2;
    const area = Math.PI * radius * radius;

    const re =
        air.airDensity *
        speed *
        diameter /
        air.dynamicViscosity;

    const cd =
        getDragCoefficient(
            physics.aerodynamics,
            re
        );

    const dynamicPressure =
        0.5 *
        air.airDensity *
        speed *
        speed;

    const drag =
        vHat.mul(
            -dynamicPressure *
            area *
            cd
        );

    const omegaParallel =
        vHat.mul(
            ball.angularVelocity.dot(vHat)
        );

    const omegaPerp =
        ball.angularVelocity.sub(
            omegaParallel
        );

    const spinParameter =
        omegaPerp.length() *
        radius /
        speed;

    const cl =
        getLiftCoefficient(
            physics.aerodynamics,
            spinParameter,
            re
        );

    let magnus = Vec3.zero();

    const magnusAxis =
        omegaPerp.cross(vHat);

    if (magnusAxis.lengthSq() > 1e-10) {
        magnus =
            magnusAxis.normalized().mul(
                dynamicPressure *
                area *
                cl
            );
    }

    const instability =
        computeLowSpinInstability(
            ball,
            physics,
            air,
            speed,
            spinParameter,
            time,
            dt
        );

    const torque =
        computeAerodynamicTorque(
            ball,
            physics,
            air,
            speed,
            re,
            spinParameter
        );

    return {
        force:
            drag
            .add(magnus)
            .add(instability),

        torque,

        reynolds: re,
        spinParameter,
        cd,
        cl
    };
}
```

Isso já é basicamente o coração do sistema.

---

# 57. O que pertence à lei física e o que pertence à bola

|Item|Categoria|
|---|---|
|`vRel = vBall - vAir`|**LEI FÍSICA**|
|`A = πR²`|**LEI FÍSICA**|
|`q = ½ρv²`|**LEI FÍSICA**|
|`Fd = qACD`|**LEI FÍSICA**|
|`Fl = qACL`|**LEI FÍSICA**|
|`Re = ρvD/μ`|**LEI FÍSICA**|
|`S = ωR/v`|**MODELO AERODINÂMICO**|
|direção `ω × v`|**LEI FÍSICA / MODELO MAGNUS**|
|`CDCurve`|**PARÂMETRO DA BOLA**|
|`CLCurve`|**PARÂMETRO DA BOLA**|
|spin decay|**PARÂMETRO/MODELO DA BOLA**|
|drag crisis|**MODELO + SUPERFÍCIE DA BOLA**|
|low-spin instability|**MODELO OPCIONAL DA BOLA**|
|densidade|**PARÂMETRO DO AMBIENTE**|
|viscosidade|**PARÂMETRO DO AMBIENTE**|
|vento|**PARÂMETRO DO AMBIENTE**|
|substeps|**APROXIMAÇÃO PARA JOGO**|
|LUT/interpolação|**APROXIMAÇÃO PARA JOGO**|

---

# 58. Nível 1

```
vRel
+
drag com CD constante
+
Magnus simples
+
airDensity
+
wind
```

Eu faria o Magnus mínimo como:

\[ C_L=kS \]

em vez de um `CL` constante.

### Vantagens

Muito barato e já produz:

- curva;
- topspin;
- backspin;
- sidespin;
- influência do vento.

### Problema

Golf, futebol e outras bolas podem atravessar a drag crisis durante o voo, então `CD` constante perde uma parte importante da personalidade.

---

# 59. Nível 2 — recomendado como motor base

```
vRel
Re
CD(Re)
S
CL(S)
spin decay
wind
```

Esse é, na minha visão, o **ponto ideal para o seu jogo**.

O custo adicional sobre o Nível 1 é ridiculamente pequeno.

Uma lookup table com 8–16 pontos custa quase nada comparada com:

- colisões;
- broad phase;
- rendering;
- animação;
- scripts.

E já consegue diferenciar convincentemente:

```
golfe
futebol
tênis
baseball
softball
vôlei
basquete
ping-pong
```

---

# 60. Nível 3 — opcional por `BallPhysics`

Ative individualmente:

```
drag crisis especializada
surface modifiers
CL(Re,S)
low-spin instability
seam/panel orientation approximation
aerodynamic torque curve
wind field espacial
```

Exemplo:

```
basketball:
    level2

tennis:
    level2 + strongSpinDecay

golf:
    level2 + detailedDragCurve

baseball:
    level2 + lowSpinInstability

volleyball:
    level2 + lowSpinInstability

soccer:
    level2 + dragCrisis
           + optionalKnuckleball

pingPong:
    level2
    + carefulSubstepping
```

---

# 61. O que eu NÃO colocaria no motor geral

Não colocaria:

```
geometria real das costuras
geometria real dos painéis
covinhas individuais
fios individuais do feltro
CFD
boundary-layer mesh
vortex solver
Navier-Stokes
```

Você já consegue capturar quase tudo que importa visualmente usando:

\[ C_D(Re) \]\[ C_L(S) \]\[ spinDecay \]\[ lowSpinInstability \]

---

# 62. Fontes de referência principais

Para fundamentos de esferas, **Clift, Grace & Weber — _Bubbles, Drops, and Particles_** é uma referência clássica sobre dinâmica de partículas e drag. [Google Livros](https://books.google.com/books/about/Bubbles_Drops_and_Particles.html?id=n8gRAQAAIAAJ&utm_source=chatgpt.com)

Para camada limite, separação e transição, **Schlichting & Gersten — _Boundary-Layer Theory_** é uma referência fundamental. [Springer Nature](https://link.springer.com/book/10.1007/978-3-662-52919-5?utm_source=chatgpt.com)

Para esportes, **R. D. Mehta — “Aerodynamics of Sports Balls”**, Annual Review of Fluid Mechanics, 1985, é provavelmente uma das referências centrais para conectar a aerodinâmica de esferas às bolas esportivas. [Annual Reviews](https://www.annualreviews.org/content/journals/10.1146/annurev.fl.17.010185.001055?utm_source=chatgpt.com)

O livro **Sport Aerodynamics**, editado por Helge Nørstrud, contém um extenso capítulo de Mehta dedicado à aerodinâmica de bolas esportivas. [Springer Nature](https://link.springer.com/book/10.1007/978-3-211-89297-8?utm_source=chatgpt.com)

Para baseball, **Robert Adair — _The Physics of Baseball_** é uma referência acessível que trata de drag, Magnus, costuras e trajetórias. [Google Livros](https://books.google.com/books/about/The_Physics_of_Baseball.html?id=Zr2VBQAAQBAJ&utm_source=chatgpt.com)

Para esfera lisa e drag crisis, o artigo clássico de **Elmar Achenbach, 1972**, é especialmente importante. [Cambridge University Press](https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/experiments-on-the-flow-past-spheres-at-very-high-reynolds-numbers/439D96006E69382A21B5EBA9E5645C65?utm_source=chatgpt.com)

Para Magnus quantitativo em baseball, **Alan Nathan, 2008** fornece medidas experimentais em função de spin parameter. [DOI](https://doi.org/10.1119/1.2805242?utm_source=chatgpt.com)

Para golf ball, **Bearman & Harvey, 1976** é uma referência clássica sobre dimples, Reynolds, drag e lift. [Cambridge University Press](https://www.cambridge.org/core/journals/aeronautical-quarterly/article/abs/golf-ball-aerodynamics/67FE0903DB1CC12001F1ED1B1261C4B9?utm_source=chatgpt.com)

Para tênis, a revisão de **Mehta, Alam & Subic, 2008** reúne dados de drag/lift e explica a importância do feltro. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/full/10.1002/jst.11?utm_source=chatgpt.com)

Para superfície/roughness e spin decay, o trabalho de **Haake, Goodwill & Carré, 2007** é particularmente útil. [Sage Journals](https://journals.sagepub.com/doi/10.1243/0954406jmes414?utm_source=chatgpt.com)

Para futebol, Goff & Carré publicaram trabalhos de análise de trajetória e `CL`; outro conjunto de estudos mediu diretamente como diferentes painéis deslocam a drag crisis. [DOI](https://doi.org/10.1088/0143-0807/31/4/007?utm_source=chatgpt.com)

Para baseball/softball e costuras, há dados experimentais de Alam et al. e Kensrud et al. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1877705812016293?utm_source=chatgpt.com)

Para knuckleball e wake instável, Watts & Sawyer são uma referência histórica e Smith & Smith fornecem evidência experimental moderna de seam-shifted wake. [ResearchGate](https://www.researchgate.net/publication/239748618_Aerodynamics_of_a_knuckleball?utm_source=chatgpt.com)

---

# 63. Implementações de referência

Há alguns projetos úteis não como “verdade experimental”, mas como **referência de implementação**.

Goff & Carré informam que os códigos usados na análise de trajetória de soccer ball foram disponibilizados para fins educacionais. [DOI](https://doi.org/10.1119/1.3197187?utm_source=chatgpt.com)

Alan Nathan mantém calculadoras e material sobre trajetórias de baseball, incluindo versões 2D e 3D. [Física do Beisebol](https://baseball.physics.illinois.edu/aero.html?utm_source=chatgpt.com)

`pitchphys` é uma implementação educacional aberta de baseball com gravity, drag e Magnus. [GitHub](https://github.com/jman4162/pitchphys?utm_source=chatgpt.com)

O projeto aberto `golf-ball-flight` é particularmente próximo da arquitetura que estamos discutindo: usa `CD(Re,spin)`, `CL`, força vetorial de Magnus e spin decay. [GitHub](https://github.com/WillerZ/golf-ball-flight/blob/main/specs/ni_slow-detail-spec.md?utm_source=chatgpt.com)

Para integração numérica de jogos, Fiedler e a documentação do Box2D são boas referências práticas para timestep fixo, semi-implicit Euler e substeps. [Gaffer On Games](https://www.gafferongames.com/post/integration_basics/?utm_source=chatgpt.com)

---

# 64. Arquitetura final que eu usaria

No seu projeto, eu fecharia o sistema assim:

```
BallPhysics
│
├── mass
├── radius
├── inertia
├── contactPhysics
│
└── aerodynamics
    │
    ├── dragCurve(Re)
    ├── liftCurve(S)
    ├── spinDecay
    ├── torqueCoefficient
    │
    ├── surfaceRoughnessFactor
    ├── dragCrisisModifier
    ├── surfaceAeroFactor
    │
    └── lowSpinInstability
```

Separado:

```
AirEnvironment
│
├── airDensity
├── dynamicViscosity
├── windVelocity
│
└── optionalWindField(x,t)
```

E um único solver:

```
AerodynamicsSystem
```

que não sabe se está simulando:

```
uma bola de golfe
uma bola de futebol
uma Super Ball
uma bola de tênis
ou ping-pong
```

Ele só recebe coeficientes.

---

# 65. Minha recomendação para o motor

Eu adotaria **Nível 2 como padrão obrigatório**:

\[ \boxed{ v_{rel} + Re + C_D(Re) + S + C_L(S) + spinDecay } \]

Isso adiciona pouquíssimo custo e já captura praticamente todas as diferenças aerodinâmicas importantes entre as suas bolas.

No **Nível 3**, eu colocaria três extensões independentes:

```
supportsDragCrisis
supportsLowSpinInstability
supportsAdvancedAeroTorque
```

Assim uma bola não paga pelo recurso que não utiliza.

A parte mais importante é não transformar coisas como `surfaceRoughnessFactor` em forças arbitrárias. Use a superfície para **selecionar ou modificar `CD`, `CL`, drag crisis, spin decay e instabilidade**. Isso preserva uma separação muito boa entre física universal e comportamento específico da bola.

**Dica:** para o seu jogo estilo Besiege, eu faria `CDCurve` e `CLCurve` como assets/tabelas editáveis no inspector. Aí você consegue calibrar cada bola visualmente sem recompilar o solver — e mais tarde substituir os valores provisórios pelos dados experimentais que você já está levantando para basquete, baseball, futebol, futsal, golfe, tênis, vôlei, ping-pong etc.