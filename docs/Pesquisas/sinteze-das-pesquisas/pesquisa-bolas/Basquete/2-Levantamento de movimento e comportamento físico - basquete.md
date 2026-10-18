Sim. Fazendo o filtro pensando em **simulação em tempo real**, o que realmente vale levar para o jogo é: **pressão → rigidez/quique**, **COR dependente de pressão e velocidade**, **atrito dependente de material/superfície/umidade**, **troca entre spin e velocidade tangencial em impacto oblíquo**, e **arrasto dependente de velocidade, pressão, orientação e desgaste**.

O problema é que os modelos comerciais modernos que identificamos antes — **Molten BG5000, Wilson Evo NXT, Wilson Evolution e Spalding TF-1000** — quase não aparecem em estudos acadêmicos quantitativos. Então abaixo eu separo rigorosamente: **modelo exato**, **modelo comercial identificado diferente**, e **basketball experimental genérica**.

---

# 1. Wilson WTB0935 — melhor estudo para quique × pressão

Georgallas & Landry ensaiaram uma **Wilson WTB0935** real, com massa de **0,5929 kg**, raio desinflado **0,1175 m** e parede global **3,10 ± 0,09 mm**. Não é Evo NXT nem Evolution moderna. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

### Condições

- superfície: **hard floor**;
- alturas de queda: **0,75 m e 1,50 m**;
- pressão manométrica: **0–100 kPa**;
- inflação manual com bomba;
- pressão medida por sensor;
- pressão checada antes e depois de cada ensaio;
- **5 quedas por condição** para a basketball. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model)

Isso produz aproximadamente dois níveis de velocidade de impacto gravitacional:

- 0,75 m → ordem de **3,8 m/s**;
- 1,50 m → ordem de **5,4 m/s**.

Essas velocidades são derivadas das alturas, não medidas diretamente pelo artigo.

## COR

O estudo calculou o COR pelo tempo entre o primeiro e segundo impacto.

A tendência experimental é clara:

> **pressão ↑ → COR ↑.**

Acima de aproximadamente **25 kPa gauge**, o modelo ajustado reproduziu os COR medidos com dispersão inferior a cerca de **2,5%**. Em pressões muito baixas, a bola deforma tanto que o modelo linear perde validade; deformações próximas de **2 cm** foram observadas. [ResearchGate](https://www.researchgate.net/publication/281791329_The_coefficient_of_restitution_of_pressurized_balls_a_mechanistic_model?utm_source=chatgpt.com)

### Para o jogo

Não use:

```
COR = 0.8
```

como constante.

Use algo conceitualmente assim:

```
COR = f(pressao, velocidadeImpacto)
```

com COR aumentando com a pressão e podendo variar também com energia de impacto.

---

# 2. Rigidez efetiva × pressão

Outro trabalho, de Winarski et al., ensaiou uma **A12N Size-7**, não Wilson/Molten/Spalding identificável com os nossos SKUs.

O estudo é um **preprint de 2025**, portanto eu usaria como evidência técnica complementar, não como referência definitiva.

### Dados experimentais

Com pressão:

**34,47 kPa**

foram obtidas rigidezes radiais de aproximadamente:

- **16.457 N/m**
- **16.812 N/m**

dependendo da configuração de massa adicionada.

Com:

**68,94 kPa**

a rigidez subiu para:

- **20.748 N/m**
- **21.029 N/m**. [Preprints](https://www.preprints.org/manuscript/202504.0177)

Ou seja, dobrar aproximadamente a pressão aumentou a rigidez radial em cerca de **25%**.

Também houve redução do amortecimento modal conforme a pressão aumentava. Por exemplo, em uma configuração:

- 34,47 kPa → damping ratio ≈ **4,07%**
- 68,94 kPa → ≈ **2,72%**. [Preprints](https://www.preprints.org/manuscript/202504.0177)

### O comportamento perceptível

Bola mais cheia:

- achata menos;
- contato é mais curto;
- responde mais “seca”;
- conserva mais energia;
- quica mais alto.

Isso bate com os estudos de rebound.

---

# 3. Compressão real — Wilson NCAA Game Ball

Uma patente da Wilson fornece algo bastante raro: compressão da bola com **placa plana em máquina universal de ensaio**.

Ela compara protótipos com uma **Wilson NCAA Game Ball**.

### 7 psi

Wilson NCAA:

- deformação **1 cm** → **18,1–18,5 lbf**
- deformação **2 cm** → **41,8–42,2 lbf**

### 8 psi

- 1 cm → **18,9–19,1 lbf**
- 2 cm → **44,9–45,3 lbf**. [Patentes do Google](https://patents.google.com/patent/US10252118B2/en)

Isso mostra duas coisas muito úteis.

Primeiro, a força **não cresce linearmente** com deformação: dobrar a deformação de 1 para 2 cm exige mais que o dobro da força.

Segundo:

> pressão maior → bola mais rígida.

Isso é exatamente o tipo de curva que você pode aproximar no jogo com algo como:

```
F = k1(P) * x + k2 * x²
```

em vez de uma mola perfeitamente linear.

Não atribua esses valores à Evo NXT ou Evolution atual.

---

# 4. Rebound Wilson × pressão

A mesma patente mede rebound em diferentes pressões para a bola protótipo Wilson com eletrônica.

Para uma das orientações:

|Pressão|Rebound|
|---|---|
|6 psi|47,8"|
|7 psi|50,0"|
|8 psi|51,5"|

Na outra orientação:

|Pressão|Rebound|
|---|---|
|6 psi|44,1"|
|7 psi|48,4"|
|8 psi|50,2"|

O próprio objetivo do projeto era reduzir diferenças de rebound dependendo de qual região da bola atingisse a superfície. [Patentes do Google](https://patents.google.com/patent/US10252118B2/en)

Mesmo sem usar essa bola como substituta da Evolution, isso é excelente evidência de que:

```
reboundHeight = f(pressao, orientacao)
```

pode existir numa bola real.

---

# 5. Pressão × contato × energia perdida

Njock-Libii fez ensaios experimentais variando pressão da mesma basketball.

Foram usadas pressões manométricas:

- **1,4 psi**
- 2,9
- 4,4
- 5,9
- 7
- 9,25
- 11,1
- **13,6 psi**

com alturas de queda de:

- **4 ft**
- **6 ft**
- **8,7 ft**

e **5 quedas por pressão**. A pressão foi controlada com bomba esportiva e manômetro. [Peer ASEE](https://peer.asee.org/applying-dynamics-to-the-engineering-of-the-perfect-bounce-experimental-investigation-of-why-the-nba-requires-a-specific-inflation-pressure-for-basketballs-used-in-professional-games?utm_source=chatgpt.com)

O modelo comercial não ficou bem identificado, então não associe ao BG5000/Evolution.

### Resultado perceptível

À medida que a pressão aumenta:

- **tempo de contato diminui**;
- **energia dissipada diminui**;
- **altura de rebote aumenta**. [Peer ASEE](https://peer.asee.org/applying-dynamics-to-the-engineering-of-the-perfect-bounce-experimental-investigation-of-why-the-nba-requires-a-specific-inflation-pressure-for-basketballs-used-in-professional-games?utm_source=chatgpt.com)

Isso sugere uma regra muito boa para jogo:

```
pressao baixa:
    mais deformacao
    contato mais longo
    mais perda de energia
    menos quique

pressao alta:
    menos deformacao
    contato curto
    menos perda
    mais quique
```

---

# 6. Atrito bola–quadra — quatro basketballs comerciais

Aqui temos um estudo excelente porque os modelos são identificados.

Foram usados quatro Size-7 / 29,5":

- **Spalding 071339279**, NBA Synthetic Game Ball;
- **Spalding 64-530E**, NBA Leather Game Ball;
- **Wilson 2189029**, NCAA Game Ball;
- Spalding Playground, modelo não informado. [ResearchGate](https://www.researchgate.net/publication/226716252_Determining_Friction_Coefficients_for_Round_Balls_Comparing_Basketballs_P213?utm_source=chatgpt.com)

Não são TF1000, Evolution ou NBA Wilson atual.

## Hardwood seco

Coeficiente de atrito estático:

|Bola|μs em hardwood|
|---|---|
|Spalding NBA sintética|**1,54 ±0,084**|
|Spalding NBA couro|**0,42 ±0,087**|
|Wilson NCAA|**0,93 ±0,019**|
|Spalding playground|**1,01 ±0,036**|

Cada condição teve **n=5**. [ResearchGate](https://www.researchgate.net/publication/226716252_Determining_Friction_Coefficients_for_Round_Balls_Comparing_Basketballs_P213)

A diferença é enorme.

Uma bola sintética pode aderir muito mais à madeira seca que couro.

---

# 7. Água/suor muda completamente o atrito

Os pesquisadores repetiram usando **solução salina**, simulando condição úmida.

Em hardwood:

|Bola|seco|salino|
|---|---|---|
|Spalding NBA sintética|1,54|**0,57**|
|Spalding NBA couro|0,42|**0,42**|
|Wilson NCAA|0,93|**0,70**|
|Playground|1,01|**0,72**|

Isso é uma das informações mais importantes para o simulador.

Não faça:

```
frictionBasketball = 0.9
```

Faça:

```
mu = f(
  materialCobertura,
  superficie,
  umidade,
  desgaste
)
```

A antiga bola NBA sintética perdeu mais da metade do grip na madeira quando molhada, enquanto a de couro praticamente não mudou naquele ensaio. [ResearchGate](https://www.researchgate.net/publication/226716252_Determining_Friction_Coefficients_for_Round_Balls_Comparing_Basketballs_P213)

---

# 8. Outras superfícies

No mesmo estudo, em condição seca:

### Spalding NBA sintética

- vidro: **1,22**
- acrílico: **0,96**
- hardwood: **1,54**
- metal powder-coated: **0,81**

### Wilson NCAA

- vidro: **1,10**
- acrílico: **0,64**
- hardwood: **0,93**
- metal: **0,62**. [ResearchGate](https://www.researchgate.net/publication/226716252_Determining_Friction_Coefficients_for_Round_Balls_Comparing_Basketballs_P213)

Ou seja:

> até com a mesma bola, mudar a superfície muda fortemente o atrito.

Para madeira, concreto, borracha e piso sintético eu manteria perfis separados.

---

# 9. Atrito cinético

Aqui existe uma lacuna.

O estudo acima mede essencialmente **limiar de escorregamento / atrito estático**.

Não encontrei para BG5000, Evolution, Evo NXT ou TF1000 uma matriz confiável publicada do tipo:

\[ \mu_k(v,N,\text{surface}) \]

com velocidade de deslizamento controlada.

Para simulação, portanto, é razoável usar:

```
muStatic > muDynamic
```

mas os valores de `muDynamic` precisariam ser calibrados ou medidos, não copiados dos valores estáticos.

---

# 10. Atrito mão–bola

Também não encontrei um estudo experimental moderno com:

> mão humana + BG5000/Evolution/Evo NXT + carga controlada + suor controlado + velocidade controlada.

O que temos para os modelos modernos são afirmações qualitativas dos fabricantes sobre microtextura e grip.

Logo, para gameplay, eu não inventaria um μ mão–bola absoluto.

Eu usaria uma variável relativa:

```
handGrip = baseGrip *
           moistureFactor *
           textureFactor *
           wearFactor
```

e calibraria pelo comportamento desejado.

---

# 11. Impacto oblíquo e geração/perda de spin

Rocha et al. fizeram um experimento muito útil para gameplay.

A basketball foi lançada horizontalmente de aproximadamente **1,5 m**, já com translação e rotação, contra piso coberto com material **rugoso e emborrachado**. A massa era **0,301 kg**, portanto não é uma Size-7 adulta normal e não deve ser tratada como BG5000/Evolution. [SciELO](https://www.scielo.br/j/rbef/a/qcwF7VnRbJZYtmbCk9Tz4yk/?lang=en&utm_source=chatgpt.com)

Eles mediram sucessivos impactos por vídeo.

A variável principal foi o coeficiente tangencial:

\[ \beta=\frac{v_{x,\text{depois}}} {v_{x,\text{antes}}}. \]

Em uma condição, no primeiro impacto:

- \(v_x\) antes ≈ **0,337 m/s**
- depois ≈ **0,446 m/s**

resultando em:

\[ \beta\approx1,325. \]

Ou seja, a bola saiu horizontalmente **mais rápida** do que entrou.

Isso ocorre porque energia rotacional foi convertida em translação pela força de atrito. O artigo observa inclusive inversões da direção do atrito entre impactos sucessivos. [SciELO](https://www.scielo.br/j/rbef/a/qcwF7VnRbJZYtmbCk9Tz4yk/?lang=en&utm_source=chatgpt.com)

---

# 12. Regra essencial para spin

O que importa é a velocidade relativa no ponto de contato:

\[ v_{\rm rel,t} = v_t-R\omega. \]

Se a periferia da bola estiver deslizando para trás em relação ao chão, a força de atrito aponta para frente.

Se estiver deslizando para frente, o atrito aponta para trás.

Assim, no motor:

```
relativeSurfaceSpeed = tangentialLinearVelocity - radius * angularVelocity
```

e o sentido do impulso tangencial deve vir do sinal desse valor.

Isso permite:

- backspin desacelerar ou acelerar o CM;
- topspin;
- spin reduzir após colisão;
- spin aumentar em certos casos;
- transição slip → stick.

Isso é muito mais realista do que simplesmente:

```
vx *= 0.8
spin *= 0.8
```

---

# 13. Rebotes sucessivos

O mesmo experimento oblíquo mostra que o comportamento muda a cada impacto porque:

- velocidade vertical cai;
- velocidade horizontal muda;
- spin muda;
- o sinal do deslizamento pode mudar.

Logo, cada colisão deve recalcular o estado.

Não reutilize simplesmente a mesma fração fixa de energia por bounce.

---

# 14. Força máxima e impulso

Para basketballs comerciais identificadas, a literatura que encontrei não fornece um bom conjunto simultâneo de:

- \(F_{\max}\);
- deformação máxima;
- tempo de contato;
- pressão;
- velocidade;
- modelo comercial;
- superfície.

Existem experimentos didáticos com force plate medindo impulso de basketball, mas o modelo comercial e as condições geralmente são insuficientemente descritos para usar como parâmetro físico robusto. [Paperzz](https://paperzz.com/doc/7331637/impulse-and-momentum?utm_source=chatgpt.com)

Para jogo, eu derivaria o impulso pela mudança de momento:

\[ J_n=m(v_{n,\text{out}}-v_{n,\text{in}}) \]

e trataria força máxima apenas se você realmente precisar renderizar deformação detalhada.

---

# 15. Resistência ao rolamento

Essa continua sendo uma lacuna surpreendente.

Não encontrei um experimento confiável com algo como:

> Wilson/Molten/Spalding em parquet → velocidade inicial → desaceleração → \(C_{rr}\).

Existe um estudo detalhado de basketball rolando no **aro**, incluindo rolling/slipping e resistência dissipativa, mas é um modelo teórico do contato bola–aro, não bola–quadra. [Springer Nature Link](https://link.springer.com/article/10.1007/s11071-021-06507-y?utm_source=chatgpt.com)

Para gameplay, eu usaria inicialmente:

```
rollingResistance = surfaceRollingCoefficient * normalForce
```

e calibraria por superfície:

```
hardwood  -> baixo
synthetic -> baixo/moderado
rubber    -> moderado
rough concrete -> alto
```

mas trataria esses números como calibração de jogo, não como dados experimentais das bolas.

---

# 16. Aerodinâmica Size 7 — melhor estudo encontrado

O estudo de Zhang et al., publicado em 2026, é extremamente útil.

Foram ensaiadas bolas **Size 7**:

- bola oficial da CUBAL;
- Li-Ning comercial.

O SKU específico da Li-Ning não foi publicado, portanto elas não equivalem a BG5000/Evo NXT etc. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S2589004226012484?utm_source=chatgpt.com)

### Condições

Velocidade:

\[ 2,6-17,2\ {\rm m/s} \]

Pressões da CUBAL:

- 0,3 bar
- 0,4
- 0,5
- 0,6 bar

Li-Ning:

- 0,5 bar.

Yaw da CUBAL nova:

- 0°
- 45°
- 90°.

Foram comparadas:

- nova;
- duas usadas;
- textura pebbled;
- textura ribbed. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

O túnel possuía balança ATI de seis componentes, amostragem a **1000 Hz**, com aquisição de 30 s após estabilização do fluxo. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

---

# 17. CD não é constante

A tendência medida foi aproximadamente:

baixa velocidade:

\[ C_D\approx0,50-0,55 \]

passando, após a região crítica, para aproximadamente:

\[ C_D\approx0,30-0,40. \] :chatgpt-content-reference{index="21"} Para CUBAL a 0°, houve queda rápida perto de: \[ Re\approx8,9\times10^4 \]

correspondente a aproximadamente:

\[ v\approx5,2\ {\rm m/s}. \]

Os autores estimam uma faixa crítica de aproximadamente:

\[ Re\approx6,9\times10^4-8,9\times10^4. \] :chatgpt-content-reference{index="22"} Para um jogo, isso justifica algo como: ```text if speed < dragCrisisSpeed: Cd ≈ 0.5 else: Cd ≈ 0.35 ``` com uma transição suave em vez de degrau. --- # 18. Pressão também altera aerodinâmica A pressão teve efeito mensurável. Menor inflação resultou em **CD ligeiramente maior**, sobretudo em velocidades baixas. Comparando o caso de 0,3 bar com as outras pressões, diferenças relativas em \(C_D\) chegaram a aproximadamente **15,4%**. :chatgpt-content-reference{index="23"} Os autores sugerem: - microdeformação da bola; - vibração da superfície; - alteração na separação do fluxo. Então: ```text Cd = f(speed, pressure) ``` pode fazer sentido se você quiser um modo de física avançado. --- # 19. Canais/orientação mudam muito o arrasto Na mesma CUBAL nova, com pressão de 0,5 bar: - yaw 0° → menor \(C_D\); - 45° e 90° → maior. Abaixo de 10 m/s, o caso 90° chegou a ter: \[ C_D\approx176,5\% \]

do valor em 0°.

Acima de 10 m/s, 45°/90° ainda podiam chegar aproximadamente a:

\[ 139,3\% \]

do 0°. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

Então os canais fazem a basketball ser aerodinamicamente **anisotrópica**.

Para uma simulação normal isso talvez seja luxo, mas para um simulador de física de bolas como você quer fazer, seria um diferencial bem interessante.

---

# 20. Desgaste da superfície altera o voo

O mesmo experimento comparou uma bola nova com duas usadas.

Em alguns regimes uma bola usada apresentou \(C_D\) até aproximadamente **116,7% maior** que a nova. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

Assim você pode implementar:

```
surfaceWear = 0..1
```

que altera:

- grip;
- atrito;
- \(C_D\);
- ponto da drag crisis.

Isso faria bola nova e bola velha realmente parecerem diferentes.

---

# 21. Textura pebbled × ribbed

A CUBAL possuía textura predominantemente **pebbled**.

A Li-Ning possuía superfície mais **ribbed/grooved**.

Os perfis de \(C_D(v)\) foram diferentes; a região de transição/drag crisis também mudou bastante entre as duas. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

Isso dá fundamento para diferenciar no jogo:

```
surfaceTexture:
    pebbled
    ribbed
    smooth
```

em vez de tratar todas as basketballs como esfera rugosa idêntica.

---

# 22. Magnus / CL

Aqui continua a maior lacuna aerodinâmica.

O experimento de 2026 **não girou a bola** e, portanto:

- não mediu \(C_L\);
- não mediu Magnus;
- não mediu torque aerodinâmico;
- não mediu spin decay. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC13429921/?utm_source=chatgpt.com)

Portanto não existe base para dizer que:

```
basketball_CL = X
```

para BG5000 ou Evo NXT.

Para jogo, você pode usar um modelo Magnus genérico calibrado, mas marque-o como **modelo de simulação**, não como dado experimental específico de basketball.

---

# 23. Modelos modernos que identificamos anteriormente

Depois dessa busca, fica assim:

|Modelo|tamanho|estudo dinâmico específico encontrado?|
|---|---|---|
|Molten **B7G5000**|7|não|
|Molten **B6G5000**|6|não|
|Molten **B5G2000**|5|não|
|Wilson **Evo NXT**|7|não|
|Wilson **Evo NXT**|6|não|
|Wilson **Evolution**|7|não|
|Wilson Evolution|6|não|
|Wilson Evolution|5|não|
|Spalding **Legacy TF-1000**|7|não|
|Spalding TF-1000|6|não|
|Wilson NBA Official atual|7|não|
|Wilson **WTB0935**|~Size 7|**sim: COR × pressão**|
|Wilson NCAA Game Ball histórica|Size 7|**sim: compressão**|
|Wilson **2189029 NCAA**|7|**sim: atrito**|
|Spalding **64-530E NBA leather**|7|**sim: atrito**|
|Spalding **071339279 NBA synthetic**|7|**sim: atrito**|
|CUBAL official ball|7|**sim: aerodinâmica**|
|Li-Ning não especificada|7|**sim: aerodinâmica**|

Portanto o mais correto para seu projeto é manter esses dados como **baseline experimental de classe**, e não falsamente chamar de “parâmetro da BG5000”.

---

# 24. Conjunto mínimo para simulação convincente

Se eu reduzisse toda a pesquisa às variáveis que o jogador realmente perceberia, ficaria assim:

|variável|deve depender de|
|---|---|
|`normalCOR`|pressão, velocidade de impacto|
|`radialStiffness`|pressão, deformação|
|`contactTime`|pressão, velocidade|
|`energyLoss`|deformação, pressão|
|`staticFriction`|superfície, cobertura, umidade, desgaste|
|`dynamicFriction`|superfície, cobertura, velocidade de slip|
|`tangentialRestitution`|slip, spin, superfície|
|`rollingResistance`|superfície, pressão|
|`dragCoefficient`|velocidade/Re, pressão, textura, desgaste, orientação|
|`magnusCoefficient`|spin parameter — **a calibrar**, pois faltam dados específicos|
|`spinDampingAir`|**a calibrar**|
|`spinDampingContact`|atrito + impulso normal|

Para impacto normal:

\[ v_n'=-e(P,v_n)v_n. \]

Para tangencial:

\[ v_{\rm slip}=v_t-R\omega. \]

O impulso tangencial deve tentar reduzir esse slip respeitando o limite de Coulomb:

\[ |J_t|\le \mu J_n. \]

Para voo:

\[ F_D= \frac12\rho A C_D(v,P,\theta,\text{wear})v^2. \]

Esse conjunto já seria **muito mais convincente que a física padrão de uma esfera de engine**, sem precisar resolver FEM ou deformar todas as camadas da bola em tempo real.

**Minha dica:** no seu jogo, eu faria dois níveis. Um modo normal usando `COR + friction + rolling + drag + Magnus`; e internamente um modo “material avançado” onde pressão muda `COR`, `stiffness`, `contactTime` e até `Cd`. É justamente essa interação entre **pressão + superfície + spin** que faria uma basketball parecer basketball, e não apenas uma esfera laranja com textura.