> [!NOTE]
> Para cada fabricante/modelo/ano de bola já identificado, localize estudos experimentais ou técnicos que caracterizem seu comportamento dinâmico e de contato. Procure preferencialmente a mesma amostra comercial identificada; quando isso não existir, não transfira propriedades de outra bola sem marcar explicitamente a diferença.
> 
> Extraia, quando publicados:
> 
> - curva força–deformação em compressão/indentação;
>     
> - rigidez secante e tangente e sua dependência da deformação;
>     
> - dependência da rigidez com pressão interna;
>     
> - curvas de carregamento e descarregamento;
>     
> - histerese e energia dissipada;
>     
> - coeficiente de restituição em função da velocidade de impacto;
>     
> - velocidade incidente e velocidade de rebote;
>     
> - deformação máxima;
>     
> - força máxima;
>     
> - duração do contato;
>     
> - área ou raio da região de contato;
>     
> - distribuição de pressão de contato, quando disponível;
>     
> - dependência desses resultados da pressão, temperatura e taxa de deformação;
>     
> - propriedades constitutivas dos materiais, incluindo módulo de Young, razão de Poisson, módulo de cisalhamento, dureza e, quando pertinente, parâmetros hiperelásticos como Mooney–Rivlin, Ogden, Yeoh ou Neo-Hookean;
>     
> - propriedades viscoelásticas, incluindo stress relaxation, creep, storage/loss modulus, loss tangent e séries de Prony quando disponíveis;
>     
> - atrito estático e cinético contra superfícies identificadas;
>     
> - resistência ao rolamento ou desaceleração durante rolamento;
>     
> - resposta de colisão oblíqua, incluindo velocidade tangencial, spin antes/depois e transferência de momento angular;
>     
> - coeficiente de arrasto em função de Reynolds;
>     
> - Reynolds crítico/transição de arrasto;
>     
> - coeficiente de sustentação/Magnus em função do spin parameter e Reynolds;
>     
> - força lateral, quando medida;
>     
> - torque aerodinâmico e decaimento da rotação;
>     
> - efeitos documentados de temperatura, água, umidade, desgaste e envelhecimento.
>     

Sim. A pesquisa inicial era de **bola de futebol de campo**, principalmente **tamanho 5**. E você acertou o ponto central: propriedades como deformação dinâmica, tempo de contato, histerese, força máxima ou transferência de spin **só podem entrar como dados reais se alguém efetivamente tiver feito o experimento**. Onde não há medição publicada, o correto é deixar `unknown` ou usar um modelo explicitamente calibrado — nunca inventar um número.

Depois de procurar especificamente essa segunda camada de dados, o cenário ficou bem mais claro.

## A melhor bola real para servir de base: Adidas Al Rihla Pro 2022

Hoje, entre as bolas modernas identificadas que encontramos, a **Adidas Al Rihla Pro da Copa de 2022** tem uma combinação excepcional de:

- construção conhecida;
- massa e dimensões medidas;
- momento de inércia medido;
- rigidez medida;
- COR medido;
- dependência da pressão;
- orientação em relação à válvula;
- geometria superficial;
- aerodinâmica em túnel de vento.

O trabalho de England et al. caracteriza mecanicamente uma **Al Rihla Pro comercial**, não uma bola genérica. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

### Caracterização mecânica medida

|Propriedade|0,6 bar|1,0 bar|
|---|---|---|
|Massa|**0,431 kg**|**0,433 kg**|
|Diâmetro, eixo da válvula|216,0 mm|216,4 mm|
|Diâmetro, eixo independente|218,2 mm|218,3 mm|
|MOI, eixo da válvula|31,57 kg·cm²|31,74 kg·cm²|
|MOI, eixo independente|32,53 kg·cm²|32,80 kg·cm²|
|Rigidez, eixo da válvula|**29,9 N/mm**|**38,3 N/mm**|
|Rigidez, eixo independente|**28,0 N/mm**|**36,3 N/mm**|
|COR, impacto sobre válvula|0,776|0,811|
|COR, lado oposto à válvula|0,794|0,823|
|COR, eixo independente|0,783|0,818|

Ou, em SI, os momentos de inércia ficam aproximadamente:

\[ I_{\rm valve}=0,003157\text{–}0,003174\ {\rm kg\,m^2} \]\[ I_{\rm independent}=0,003253\text{–}0,003280\ {\rm kg\,m^2} \]

São **medidos**, não calculados supondo esfera uniforme. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

### Como a rigidez foi medida

Isso é importante para sua engine porque sabemos exatamente o que significa aquele `29,9 N/mm`.

A bola foi comprimida:

- entre **duas placas circulares de 150 mm**;
- deslocamento total: **50 mm**;
- velocidade da placa: **5 mm/s**;
- máquina Instron 5569;
- célula de carga de 10 kN;
- cinco repetições;
- dois eixos da bola.

A força–deslocamento foi relativamente linear nesse intervalo, e os autores determinaram a rigidez na deformação máxima. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

Isso significa que para a Al Rihla já podemos implementar algo melhor do que um `softness = 0.5`.

Temos experimentalmente:

\[ k=k(p,\text{orientação}) \]

e sabemos que aproximadamente:

```
0,6 bar
~28–30 N/mm

↓

1,0 bar
~36–38 N/mm
```

A pressão interna aumentou a rigidez em torno de **29%** na Al Rihla. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

---

# E temos o COR dependendo da pressão e do lugar da bola

Esse resultado é especialmente interessante para seu jogo.

Na Al Rihla a 0,6 bar:

```
válvula         0,776
oposto válvula  0,794
outro eixo      0,783
```

A 1 bar:

```
válvula         0,811
oposto válvula  0,823
outro eixo      0,818
```

Ou seja, nem mesmo o "bounciness" de uma mesma bola é perfeitamente uniforme.

A estrutura produz anisotropia.

Isso justifica você ter algo parecido com:

```
interface RestitutionState {
  pressure: number;
  impactDirectionLocal: Vec3;
}
```

em vez de:

````
restitution = 0.8;
``` :chatgpt-content-reference{index="4"}


---

# Uniforia Pro 2020: outra bola extremamente bem medida

O mesmo trabalho testou a **Adidas Uniforia Pro**, bola oficial da Euro 2020.

| Propriedade | 0,6 bar | 1,0 bar |
|---|---:|---:|
| Massa | 435 g | 437 g |
| D, válvula | 217,0 mm | 217,6 mm |
| D, eixo independente | 216,7 mm | 217,5 mm |
| MOI, válvula | 32,04 | 32,34 kg·cm² |
| MOI, independente | 32,87 | 33,18 kg·cm² |
| Rigidez, válvula | 28,8 | 38,9 N/mm |
| Rigidez, independente | 27,0 | 37,3 N/mm |
| COR, válvula | .781 | .818 |
| COR, oposto | .800 | .825 |
| COR, independente | .791 | .818 |

A Uniforia teve uma variação ainda maior de rigidez com pressão: aproximadamente **36%** no conjunto. :chatgpt-content-reference{index="5"}

Isso é uma evidência fortíssima para a arquitetura que conversamos:

\[
k\neq\text{constante da bola}
\]

e sim:

\[
k=f(p,\text{orientação})
\]

---

# Agora vem um experimento ainda mais interessante: Nike PL Strike

Para o que você perguntou antes sobre:

- COR em velocidades diferentes;
- duração do contato;
- deformação máxima;

existe um experimento diretamente relevante.

Taha & Hassan usaram uma:

**Nike PL Strike**, pressão **0,9 bar**.

Eles dispararam a bola contra uma parede rígida nas velocidades:

\[
11,\ 13,\ 15,\ 20~{\rm m/s}
\]

e filmaram o impacto a **1.500 fps**.

Mediram experimentalmente:

- velocidade de entrada;
- velocidade de saída;
- **COR**;
- **tempo de contato**;
- **deformação longitudinal da bola**.

Além disso, deixaram a bola descansar **10 minutos entre impactos** para evitar que aquecimento interno contaminasse os resultados. :chatgpt-content-reference{index="6"}

Isso é praticamente o experimento que você gostaria de fazer para calibrar seu jogo.

### Uma limitação importante

O artigo apresenta boa parte dos resultados de:

\[
e(v)
\]

\[
t_c(v)
\]

\[
\delta_\max(v)
\]

em **gráficos**, e não como tabela numérica completa.

Então eu **não copiaria valores aproximados olhando visualmente o gráfico e chamaria de medição publicada**.

Para usar na engine, o procedimento correto seria:

```text
Figura original
      ↓
digitalização dos pontos
      ↓
valor classificado como
DIGITIZED_FROM_FIGURE
````

e preservar o erro da digitalização.

Ainda assim, é uma descoberta excelente: existe de fato uma **curva dinâmica experimental para uma Nike PL Strike identificada**, não apenas uma bola genérica. [ResearchGate](https://www.researchgate.net/publication/292673453_A_reaction-force-validated_soccer_ball_finite_element_model?utm_source=chatgpt.com)

---

# Fevernova Tri-Lance: temos rigidez × pressão

Outro conjunto excelente e que já tínhamos parcialmente encontrado é a **Adidas Fevernova Tri-Lance**.

Shewchenko et al. forneceram:

|Pressão|Rigidez em carregamento|
|---|---|
|0,4 bar|**17,7 kN/m**|
|0,6 bar|**31,1 kN/m**|
|0,8 bar|**33,6 kN/m**|
|1,1 bar|**39,1 kN/m**|

Massa seca da bola:

**0,444 kg**

Raio:

**110 mm**

E o modelo utilizado no estudo empregou:

\[ I=0,0021\ {\rm kg\,m^2} \]

Aqui precisamos fazer uma distinção: a rigidez foi baseada na caracterização da bola, mas o momento de inércia aparece na tabela de **parâmetros do modelo numérico**, portanto eu armazenaria como `MODEL_PARAMETER`, não com o mesmo status do MOI experimental da Al Rihla. [British Journal of Sports Medicine](https://bjsm.bmj.com/content/bjsports/39/suppl_1/i33.full.pdf?utm_source=chatgpt.com)

Olha como a resposta não é linear:

```
0,4 bar → 17,7 N/mm

0,6 bar → 31,1 N/mm

0,8 bar → 33,6 N/mm

1,1 bar → 39,1 N/mm
```

Isso já é muito mais interessante que fazer:

\[ k=a+bp \]

sem evidência.

---

# Também temos experimento com a Fevernova molhada

A mesma linha de pesquisa molhou bolas reais e pesou novamente.

Para a Fevernova Tri-Lance:

```
seca     0,444 kg
molhada  0,458 kg
```

aproximadamente **+3% de massa**.

Outras bolas antigas mostraram efeitos muito maiores:

````
Mitre White:
0,428 → 0,603 kg

Adidas World Cup 1974:
0,439 → 0,534 kg

Adidas Santiago:
0,445 → 0,463 kg
``` :chatgpt-content-reference{index="9"}


Então para seu sistema:

```ts
ball.waterMass
````

não é uma invenção exagerada.

Dependendo da construção, historicamente a diferença pode ser enorme.

---

# Impacto real de Jabulani, Cafusa, Teamgeist 2 e Pelias

Koizumi et al. fizeram outra coisa muito boa para sua engine.

Usaram um **robô de chute equipado com dinamômetro** e testaram quatro bolas tamanho 5:

- Adidas Cafusa;
- Adidas Jabulani;
- Adidas Teamgeist 2;
- Adidas Pelias.

Nas velocidades:

\[ 15,\ 20,\ 25,\ 30~{\rm m/s} \] :chatgpt-content-reference{index="10"} A 25 m/s os impulsos medidos foram: | Bola | Impulso | |---|---:| | **Jabulani** | **12,11 N·s** | | Pelias | 11,89 N·s | | Teamgeist 2 | 11,87 N·s | | Cafusa | 11,84 N·s | A Jabulani apresentou o maior impulso em todas as velocidades analisadas; a Cafusa apresentou a menor força impulsiva máxima. Os autores relacionam as diferenças à estrutura e flexibilidade dos materiais. :chatgpt-content-reference{index="11"} Esse resultado comprova outra coisa importante para seu jogo: > Duas bolas de futebol regulamentares, com aproximadamente o mesmo tamanho e massa, **não precisam produzir o mesmo impacto**. A construção importa. --- # E existe experimento de quique oblíquo com spin Esse é extremamente valioso para construir seu solver de contato. Rezaei et al. lançaram uma bola de futebol pressurizada a **1 bar** contra uma superfície formada por: - concreto rígido; - camada de **SBR de 7 mm**. Mediram: - velocidade antes; - velocidade depois; - ângulo antes/depois; - spin antes/depois; - deformação; - força normal; - força tangencial/friccional. O coeficiente de atrito dinâmico bola–SBR foi experimentalmente determinado como: \[ \mu=0,78 \] :chatgpt-content-reference{index="12"} ### Caso com topspin Entrada: \[ v=19,05~m/s \]\[ \theta=29,60^\circ \]\[ \omega=-59,66~rad/s \]

Saída experimental:

\[ v'=14,94~m/s \]\[ \theta'=33,60^\circ \]\[ \omega'=-100,48~rad/s \] :chatgpt-content-reference{index="13"} Repare nisso: \[ |\omega'|>|\omega| \]

O contato com a superfície **aumentou o topspin**.

É exatamente por isso que implementar:

```
angularVelocity *= restitution;
```

seria fisicamente errado.

---

# Caso com backspin

Outro teste:

Entrada:

\[ v=18,08~m/s \]\[ \theta=22,90^\circ \]\[ \omega=+58,40~rad/s \]

backspin.

Saída experimental:

\[ v'=9,22~m/s \]\[ \theta'=46,50^\circ \]\[ \omega'=-77,78~rad/s \]

Ou seja, o impacto foi capaz até de **reverter o sentido do spin**, transformando backspin em topspin. [ResearchGate](https://www.researchgate.net/publication/51509670_Finite_element_modelling_and_experimental_study_of_oblique_soccer_ball_bounce?utm_source=chatgpt.com)

O contato durou aproximadamente:

\[ t_c\approx8~ms \]

nesse conjunto de testes. [ResearchGate](https://www.researchgate.net/publication/51509670_Finite_element_modelling_and_experimental_study_of_oblique_soccer_ball_bounce?utm_source=chatgpt.com)

Isso é ouro para validar seu futuro solver.

### Porém há uma limitação

A bola experimental desse estudo **não é identificada claramente por marca/modelo comercial**.

Então eu usaria os dados como:

```
MEASURED_GENERIC_SIZE5_SOCCER_BALL
```

e **não** como propriedade da Al Rihla, Jabulani etc.

---

# Atrito: existem medições por modelo

Também encontrei um experimento específico medindo coeficiente de atrito de nove bolas reais contra **uma folha de couro**.

Resultados:

|Bola|μ médio|
|---|---|
|Jabulani|**0,62 ± 0,05**|
|Nike Ordem 3|**0,63 ± 0,02**|
|Brazuca|0,45 ± 0,01|
|Adidas Fracas|0,41 ± 0,01|
|Kopanya|0,39 ± 0,01|
|Finale 15|0,39 ± 0,06|
|Teamgeist|0,38 ± 0,01|
|Nike React|0,37 ± 0,01|

Foram **15 repetições**, força normal média de 63,6 N e velocidade de deslizamento média de 15 mm/s. [MDPI](https://www.mdpi.com/2504-3900/49/1/92?utm_source=chatgpt.com)

Mas isso deve entrar no banco como:

```
surfacePair:
    ball = Jabulani
    other = leather

mu = 0.62
```

e **não**:

```
Jabulani.friction = 0.62
```

Porque não sabemos daí o μ contra:

- grama;
- grama molhada;
- concreto;
- chuteira sintética;
- pele;
- madeira.

---

# Aerodinâmica: aqui temos uma quantidade enorme de experimento real

Para as bolas mais modernas, a aerodinâmica é provavelmente a parte mais bem documentada.

O estudo de Goff et al. 2026 colocou, sob **o mesmo método de túnel de vento**:

- Jabulani 2010;
- Brazuca 2014;
- Telstar 18 2018;
- Al Rihla 2022;
- Trionda 2026.

Os testes foram de:

\[ 7 \le v \le 35~m/s \]

em incrementos próximos de 1 m/s. Foram medidos coeficientes de:

- arrasto \(C_D\);
- força lateral;
- sustentação;

em duas orientações de cada bola sem spin. [MDPI](https://www.mdpi.com/2076-3417/16/6/2808?utm_source=chatgpt.com)

### Crise de arrasto medida

|Bola|Orientação|Velocidade crítica|\(Re_c\)|\(C_D\) crítico|
|---|---|---|---|---|
|Trionda|A|11,9 m/s|1,79×10⁵|0,169|
|Trionda|B|11,9|1,79×10⁵|0,172|
|**Al Rihla**|A|**15,8**|**2,38×10⁵**|**0,166**|
|**Al Rihla**|B|**13,9**|**2,07×10⁵**|**0,170**|
|Telstar 18|A|16,8|2,49×10⁵|0,166|
|Telstar 18|B|17,9|2,69×10⁵|0,157|
|Brazuca|A|15,8|2,37×10⁵|0,156|
|Brazuca|B|15,0|2,23×10⁵|0,148|
|Jabulani|A|21,9|3,30×10⁵|0,107|
|Jabulani|B|26,9|4,00×10⁵|0,124|

Isso prova que sua engine realmente deveria ter:

\[ C_D=f(Re,\text{orientação}) \]

e não:

```
Cd = 0.3
```

---

# E os dados estruturais explicam parte disso

No mesmo experimento:

|Bola|Massa|Painéis|Comprimento das juntas|largura|profundidade|
|---|---|---|---|---|---|
|Trionda|431 g|4|2,50 m|5,1 mm|1,3 mm|
|Al Rihla|428 g|20|3,52 m|5,8 mm|1,6 mm|
|Telstar 18|430 g|6|4,32 m|3,3 mm|1,1 mm|
|Brazuca|430 g|6|3,32 m|4,0 mm|1,4 mm|
|Jabulani|438 g|8|1,98 m|2,2 mm|0,5 mm|

Você tem então experimentalmente a cadeia:

```
painéis/juntas/textura
          ↓
rugosidade aerodinâmica
          ↓
transição da camada limite
          ↓
Re crítico
          ↓
Cd(v)
          ↓
trajetória
```

---

# Para bolas antigas também há aerodinâmica identificada

Asai et al. colocaram em túnel de vento:

- **Adidas Fevernova**, tamanho 5;
- **Adidas Roteiro**, tamanho 5;
- **Adidas Teamgeist**, tamanho 5.

O Reynolds crítico encontrado ficou aproximadamente:

\[ Re_c\approx2,2\times10^5 \]

para Fevernova e Roteiro, contra cerca de:

\[ Re_c\approx3,1\times10^5 \]

para Teamgeist. [ResearchGate](https://www.researchgate.net/publication/225711147_Fundamental_aerodynamics_of_the_soccer_ball?utm_source=chatgpt.com)

Para spinning ball, porém, é preciso cuidado: em parte dos experimentos o Teamgeist utilizado foi uma **réplica rígida de FRP do formato da bola**, e não a bola comercial deformável. Portanto os coeficientes aerodinâmicos podem ser úteis, mas eu marcaria:

```
GEOMETRIC_REPLICA_WIND_TUNNEL
```

e não `MEASURED_COMMERCIAL_BALL`.

---

# Também temos dados muito bons que NÃO podemos atribuir a uma marca

Há um estudo de 2026 que talvez seja o mais interessante de todos para desenvolver sua engine.

Mills, Billingham & Goodwill conseguiram **12 bolas tamanho 5, FIFA Quality Pro, termocoladas e de 32 painéis**.

Só que os fabricantes permitiram uso dos dados sob anonimato.

Todas foram testadas a:

\[ 0,8\pm0,01~bar \]

Primeiro fizeram compressão quasi-estática até:

\[ 45~mm \]

Depois impactos reais em:

\[ 5,93\pm0,06~m/s \]

e

\[ 19,2\pm0,4~m/s \]

Foram **25 impactos por bola em cada velocidade**, totalizando:

\[ 300\text{ impactos por velocidade} \]

com plataforma piezoelétrica e câmera de alta velocidade. [Sage Journals](https://journals.sagepub.com/doi/10.1177/17543371261455701?utm_source=chatgpt.com)

Eles mediram justamente:

- deformação;
- duração do contato;
- COR;
- força máxima;
- rigidez dinâmica;
- energia perdida;
- curvas carga–descarga.

E mostraram que **rigidez e perda de energia conseguem explicar grande parte das diferenças dinâmicas entre as bolas**; os melhores modelos chegaram a até 96% de explicação para determinados comportamentos. [Sage Journals](https://journals.sagepub.com/doi/abs/10.1177/17543371261455701?utm_source=chatgpt.com)

Isso valida diretamente a arquitetura que estávamos discutindo.

Mas como os modelos estão anonimizados, você não pode escrever:

```
Al Rihla.dynamicEnergyLoss = X
```

a partir desse estudo.

Só pode usá-lo para **construir e validar o solver geral**.

---

# Estado atual da Al Rihla para o seu jogo

Se montarmos agora uma ficha apenas com o que é realmente conhecido experimentalmente:

|Propriedade física|Al Rihla 2022|
|---|---|
|Massa|✅ medida|
|Diâmetro por eixo|✅ medido|
|Momento de inércia|✅ medido|
|Centro de massa|❌ não achei medição publicada|
|Pressão|✅ controlada|
|Rigidez a 0,6 bar|✅|
|Rigidez a 1,0 bar|✅|
|anisotropia de rigidez|✅|
|COR a 0,6 bar|✅|
|COR a 1,0 bar|✅|
|COR conforme posição|✅|
|curva completa \(F(\delta)\)|🟡 experimento existe, mas publicada principalmente como caracterização de rigidez|
|histerese carga/descarga|❌ específica da Al Rihla|
|energia dissipada por impacto|❌ específica da Al Rihla|
|COR × velocidade|❌ específica da Al Rihla|
|deformação × velocidade|❌ específica da Al Rihla|
|duração de impacto × velocidade|❌ específica|
|força máxima × velocidade|❌ específica|
|área de contato|❌ específica|
|atrito contra couro|❌ para Al Rihla|
|atrito contra grama|❌|
|resistência ao rolamento|❌|
|\(C_D(v)\)|✅ medido|
|\(C_D(Re)\)|✅|
|força lateral sem spin|✅|
|lift sem spin|✅|
|Magnus \(C_L(Sp,Re)\) específico|❌|
|torque aerodinâmico|❌|
|spin decay|❌|
|comportamento molhado|❌ experimento específico|
|temperatura|❌ experimento específico|

Portanto, **a Al Rihla ainda não está 100% resolvida fisicamente**.

Mas já está muito além do que normalmente teríamos para um objeto comercial.

---

# Uma descoberta importante para o design do jogo

Você provavelmente **não vai encontrar uma bola real com 100% das propriedades necessárias**.

Então a arquitetura do banco deveria aceitar níveis de evidência:

```
type Evidence =
  | "MEASURED_EXACT_MODEL"
  | "MEASURED_SAME_FAMILY"
  | "MEASURED_GENERIC_SOCCER_BALL"
  | "MANUFACTURER"
  | "REGULATION"
  | "DIGITIZED_FROM_FIGURE"
  | "DERIVED"
  | "NUMERICAL_MODEL"
  | "CALIBRATED"
  | "UNKNOWN";
```

Exemplo:

```
alRihla.stiffness = {
  value: 38.3,
  unit: "N/mm",
  pressure: 1.0,
  axis: "valve",
  evidence: "MEASURED_EXACT_MODEL"
};

alRihla.rollingResistance = {
  value: null,
  evidence: "UNKNOWN"
};
```

Isso seria cientificamente muito mais sério do que preencher todos os campos só porque o motor exige um número.

---

## O que eu usaria hoje como “bola de futebol de campo de referência”

Para a sua primeira implementação, eu faria:

```
BALL MODEL
Adidas Al Rihla Pro 2022
```

e preencheria **somente os parâmetros reais da Al Rihla**.

Para os campos ausentes, eu usaria temporariamente um modelo calibrado a partir de:

```
Nike PL Strike
→ COR(v)
→ deformação(v)
→ contact time(v)

12 FIFA Quality Pro anônimas
→ histerese
→ energia dissipada
→ Fmax
→ rigidez dinâmica

Rezaei generic size-5
→ impacto oblíquo
→ spin transfer
→ forças tangenciais

estudos aerodinâmicos
→ Cd(Re)
→ lateral forces
```

Mas esses valores continuariam etiquetados como **proxy/calibração**, não como propriedade verdadeira da Al Rihla.

Essa distinção vai ser essencial quando você trocar depois o proxy por um experimento específico.

**Minha dica:** a próxima pesquisa que mais agregaria ao projeto não é procurar mais massa ou materiais da bola de futebol — isso já está muito bem coberto. É tentar localizar/digitalizar as **curvas completas dos experimentos da Nike PL Strike e dos estudos de impacto**, porque elas podem fornecer diretamente funções como \(COR(v)\), \(\delta_{\max}(v)\), \(t_c(v)\) e \(F(v)\). Essas curvas são praticamente matéria-prima pronta para transformar a pesquisa científica em um solver de jogo.