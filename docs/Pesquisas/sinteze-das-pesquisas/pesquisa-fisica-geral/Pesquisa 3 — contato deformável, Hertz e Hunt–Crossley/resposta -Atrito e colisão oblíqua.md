# Contato normal deformável simplificado para o motor de física

Pesquisando as fontes clássicas, revisões modernas, experimentos com bolas esportivas e implementações reais em simuladores, a arquitetura que mais faz sentido para o seu jogo é esta:

> **não usar Hertz puro como modelo universal da bola.**
> 
> Use uma lei genérica de potência
> 
> \[ F_\text{el}=k\delta^n \]
> 
> e acrescente dissipação no estilo **Hunt–Crossley**. Para bolas em que você já possui `COR(v)`, o **Lankarani–Nikravesh** é uma forma conveniente de obter aproximadamente o termo dissipativo a partir do COR.
> 
> Para bolas com comportamento muito irregular — tênis, ping-pong perto de buckling, algumas bolas pneumáticas — permita substituir a lei analítica por uma **curva ajustada/LUT**.

Isso mantém exatamente o que você quer: deformação, tempo de contato, pico de força e dissipação sem FEM.

---

# 1. Fontes fundamentais encontradas

As fontes mais importantes para construir o sistema são:

|Fonte|Papel|
|---|---|
|Hertz, 1881/1882|contato elástico entre corpos curvos|
|Goldsmith, _Impact_, 1960|teoria clássica de impactos|
|Hunt & Crossley, 1975|dissipação não linear durante o contato|
|Lankarani & Nikravesh, 1990|Hertz + histerese parametrizada por COR|
|Machado et al., 2012|revisão comparativa de modelos compliant|
|Flores & Lankarani, 2016|livro sobre modelos contínuos de contato|
|Silva et al., 2022|revisão de 15 modelos derivados de Hunt–Crossley|
|Cross, 1999|força, duração e histerese de bolas esportivas reais|
|Georgallas & Landry, 2015|pressão interna × COR em bolas infladas|
|Drake|implementação prática de Hunt–Crossley|
|Project Chrono|Hooke/Hertz/Flores em simulação dinâmica|
|Exudyn|Hunt–Crossley e generalizações implementadas|

Hunt e Crossley publicaram em 1975 justamente uma crítica ao modelo Kelvin–Voigt para impacto: o amortecedor linear pode exigir uma força de **tração** antes da separação. Eles introduziram um termo dissipativo proporcional a \(\delta^n\dot\delta\); para contato Hertziano esfera–plano, \(n=3/2\). [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

Lankarani e Nikravesh levaram essa ideia para dinâmica multicorpos em 1990 e construíram uma relação explícita entre o amortecimento de histerese e o coeficiente de restituição. O próprio artigo distingue análise impulsiva instantânea de análise contínua e argumenta que a segunda se torna importante quando a duração do contato não pode ser desprezada. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

---

# 2. TEORIA FÍSICA — contato elástico de Hertz

## 2.1 Lei básica

Para contato normal entre corpos esféricos elásticos:

\[ \boxed{ F=\frac{4}{3}E^*\sqrt{R^*}\,\delta^{3/2} } \]

ou, na forma genérica:

\[ \boxed{F=k\delta^n} \]

com:

\[ n=\frac32 \]

e

\[ \boxed{ k_H=\frac43E^*\sqrt{R^*} } \]

A potência \(3/2\) não é um número escolhido empiricamente: ela resulta da geometria do contato entre superfícies esféricas elásticas. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3615644/?utm_source=chatgpt.com)

---

# 3. Esfera–esfera

Para duas esferas externas:

\[ \boxed{ \frac1{R^*}= \frac1{R_1}+ \frac1{R_2} } \]

portanto:

\[ R^*= \frac{R_1R_2}{R_1+R_2} \]

O módulo elástico equivalente é:

\[ \boxed{ \frac1{E^*} = \frac{1-\nu_1^2}{E_1} + \frac{1-\nu_2^2}{E_2} } \]

Logo:

\[ \boxed{ F= \frac43 E^* \sqrt{\frac{R_1R_2}{R_1+R_2}} \,\delta^{3/2} } \]

Essas são as relações clássicas usadas inclusive nas formulações modernas de impacto Hertziano. [MDPI](https://www.mdpi.com/2075-4442/12/6/193?utm_source=chatgpt.com)

---

# 4. Esfera–plano

Um plano equivale a:

\[ R_2\rightarrow\infty \]

então:

\[ \frac1{R^*} = \frac1{R_1}+0 \]

e:

\[ \boxed{R^*=R_1} \]

Assim:

\[ \boxed{ k_H=\frac43E^*\sqrt R } \]

e:

\[ \boxed{ F_H=k_H\delta^{3/2} } \]

Se o plano for considerado perfeitamente rígido:

\[ E_2\rightarrow\infty \]

e então:

\[ E^*= \frac{E_1}{1-\nu_1^2} \]

Resultando em:

\[ F= \frac43 \frac{E_1}{1-\nu_1^2} \sqrt R\, \delta^{3/2} \]

---

# 5. Unidades

Para:

\[ F=k\delta^n \]

temos:

|Quantidade|Unidade SI|
|---|---|
|\(F\)|N|
|\(\delta\)|m|
|\(n\)|adimensional|
|\(k\)|\(N/m^n\)|
|\(E\), \(E^*\)|Pa = N/m²|
|\(R\), \(R^*\)|m|
|\(\dot\delta\)|m/s|

Para Hertz:

\[ n=1.5 \]

portanto:

\[ [k]=N/m^{3/2} \]

Isso é importante no código: um `stiffness` Hertziano **não possui a mesma unidade** de um `stiffness` de mola linear.

---

# 6. Hipóteses do contato Hertziano

O Hertz clássico pressupõe aproximadamente:

- materiais homogêneos e isotrópicos;
- elasticidade linear;
- deformações relativamente pequenas;
- contato inicial não conformante;
- área de contato pequena frente aos raios dos corpos;
- superfícies suaves;
- ausência de adesão;
- contato normal essencialmente sem atrito;
- corpos localmente tratáveis como meios elásticos semi-infinitos.

Essas limitações aparecem tanto na literatura moderna de contato quanto nas revisões de Hertz. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC6316095/?utm_source=chatgpt.com)

---

# 7. Por que Hertz não representa perfeitamente uma bola esportiva

Aqui está uma distinção muito importante para o seu motor.

Uma esfera maciça de aço é relativamente próxima do problema Hertziano.

Uma bola de futebol não.

Uma bola esportiva pode possuir:

\[ \text{capa} + \text{tecido} + \text{espuma} + \text{carcaça} + \text{bladder} + \text{gás} \]

e sofrer:

- achatamento global;
- flexão da casca;
- flambagem;
- compressão do gás;
- redistribuição de pressão;
- viscoelasticidade;
- vibração;
- perdas na cobertura;
- histerese;
- deformação dependente da velocidade.

Cross mostrou experimentalmente que bolas reais têm curvas dinâmicas bastante diferentes entre si. Em particular, uma bola de tênis pode apresentar mudança abrupta de rigidez durante o impacto, e curvas estáticas não reproduzem necessariamente a dissipação dinâmica. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

Para bolas infladas de parede fina, modelos específicos mostram ainda que a pressão interna pode contribuir fortemente para a reação normal durante o achatamento. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0734743X06000789?utm_source=chatgpt.com)

Portanto:

> **Hertz é uma teoria física. `F=kδ^1.5` é uma excelente base matemática. Mas não devemos interpretar obrigatoriamente o `k` de uma bola esportiva como sendo simplesmente calculado a partir do Young's modulus da capa.**

---

# 8. MODELO DE CONTATO — lei genérica de potência

Para seu motor eu generalizaria Hertz como:

\[ \boxed{ F_\text{elastic}=k\delta^n } \]

Essa fórmula é extremamente útil.

## Mola linear

\[ n=1 \]\[ F=k\delta \]

Simples, barata e fácil de integrar.

Mas não captura a não linearidade geométrica de muitos impactos.

---

## Hertz

\[ n=1.5 \]\[ F=k\delta^{1.5} \]

Excelente quando a física é aproximadamente Hertziana.

---

## Expoente experimental

Nada impede:

\[ n=1.27 \]

ou:

\[ n=1.8 \]

ou:

\[ n=2.1 \]

se os dados da bola indicarem isso.

Ou seja:

\[ \boxed{ k,n=\operatorname{fit}(F(\delta)) } \]

Nesse caso, eles passam a ser **parâmetros ajustados do objeto**, e não constantes fundamentais do material.

---

# 9. Quando usar a curva medida em vez do módulo de Young

Para bolas esportivas, quase sempre que existirem dados experimentais dinâmicos bons.

Imagine que você conhece:

```
Young da borracha = 8 MPa
Poisson = 0.49
raio = 0.12 m
```

Você poderia calcular um Hertz `k`.

Só que isso ignora:

```
bladder
tecido
painéis
costuras
espuma
gás
estrutura interna
geometria da casca
pré-tensão
```

Muito melhor:

```
impacto real
       ↓
F(t)
δ(t)
       ↓
F(δ)
       ↓
fit
       ↓
k e n efetivos
```

Cross mediu justamente curvas força–deslocamento/histerese dinâmicas para tênis, baseball, golf e superball, mostrando que as diferentes bolas não compartilham uma única lei constitutiva simples. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

---

# 10. PARÂMETRO MEDIDO vs PARÂMETRO AJUSTADO

Eu separaria isso no banco de dados desde agora.

|Tipo|Exemplo|
|---|---|
|**TEORIA FÍSICA**|\(F=k\delta^{3/2}\) de Hertz|
|**PARÂMETRO MEDIDO**|COR = 0.78 a 5 m/s|
|**PARÂMETRO MEDIDO**|contato = 6.2 ms|
|**PARÂMETRO MEDIDO**|deformação máxima = 32 mm|
|**PARÂMETRO MEDIDO**|curva \(F(\delta)\)|
|**PARÂMETRO AJUSTADO**|\(k=...\)|
|**PARÂMETRO AJUSTADO**|\(n=1.31\)|
|**PARÂMETRO AJUSTADO**|damping = ...|
|**APROXIMAÇÃO PARA JOGO**|clamp `F >= 0`|
|**APROXIMAÇÃO PARA JOGO**|LUT de 32 pontos|
|**APROXIMAÇÃO PARA JOGO**|8 substeps por impacto|

Essa separação vai evitar muita confusão depois.

---

# 11. Amortecimento — Kelvin–Voigt

O modelo clássico é:

\[ \boxed{ F=k\delta+c\dot\delta } \]

onde:

- `k` = rigidez;
- `c` = amortecimento;
- \(\delta\) = penetração;
- \(\dot\delta\) = velocidade de penetração.

Durante compressão:

\[ \dot\delta>0 \]

e o amortecedor aumenta a força.

Durante restituição:

\[ \dot\delta<0 \]

e o amortecedor reduz a força.

Problema: próximo da separação:

\[ \delta\rightarrow0 \]

mas:

\[ \dot\delta<0 \]

então:

\[ F\approx c\dot\delta<0 \]

Ou seja, o modelo prevê que os corpos se **puxem**.

Foi justamente um dos problemas destacados por Hunt e Crossley. [CiNii Research](https://cir.nii.ac.jp/crid/1363107371180601344?utm_source=chatgpt.com)

---

# 12. APROXIMAÇÃO PARA JOGO — Kelvin–Voigt unilateral

É comum fazer:

\[ \boxed{ F_N=\max(0,k\delta+c\dot\delta) } \]

Isso elimina tração.

Mas note:

> isso já não é exatamente o Kelvin–Voigt matemático original.

O clamp muda o instante da separação e portanto altera COR e energia.

Serve para jogos. Não é uma equivalência física exata.

---

# 13. Amortecimento dependente da deformação

Uma solução melhor é:

\[ F= k\delta^n + c\delta^p\dot\delta \]

Se:

\[ p>0 \]

o amortecimento desaparece quando:

\[ \delta\rightarrow0 \]

Isso resolve boa parte do comportamento estranho do amortecedor linear.

O caso mais famoso é Hunt–Crossley.

---

# 14. Hunt–Crossley

A forma constitutiva básica proposta é:

\[ \boxed{ F_N= k\delta^n + \lambda\delta^n\dot\delta } \]

ou:

\[ \boxed{ F_N= k\delta^n \left( 1+d\dot\delta \right) } \]

onde:

\[ d=\frac{\lambda}{k} \]

O artigo original de 1975 introduziu explicitamente o termo dissipativo:

\[ \lambda x^n\dot x \]

e observou que, para esfera–plano Hertziano:

\[ n=\frac32 \] :chatgpt-content-reference{index="9"} --- # 15. Unidades de Hunt–Crossley Na forma: \[ F=k\delta^n+\lambda\delta^n\dot\delta \]

temos:

\[ [\lambda] = \frac{N\,s}{m^{n+1}} \]

Já usando:

\[ F=k\delta^n(1+d\dot\delta) \]

temos:

\[ [d]=s/m \]

Essa segunda parametrização é bastante prática.

Inclusive o Drake usa seu parâmetro de dissipação Hunt–Crossley em:

\[ s/m \]

e implementa essencialmente:

\[ F= F_e(1-dv_n)_+ \]

com sinal de velocidade diferente por convenção. [Drake](https://drake.mit.edu/doxygen_cxx/group__compliant__contact.html?utm_source=chatgpt.com)

---

# 16. Evolução do impacto em Hunt–Crossley

Adotando:

\[ \dot\delta>0 \]

durante compressão:

## 1. Primeiro toque

\[ \delta=0 \]

Logo:

\[ F=0 \]

mesmo que:

\[ \dot\delta=v_\text{impact} \]

Isso é uma grande vantagem sobre Kelvin–Voigt.

---

## 2. Compressão

\[ \delta>0 \]

e:

\[ \dot\delta>0 \]

então:

\[ F> k\delta^n \]

O termo dissipativo aumenta a reação.

---

## 3. Compressão máxima

Aqui:

\[ \dot\delta=0 \]

portanto:

\[ \boxed{ F=k\delta_\max^n } \]

Naquele instante, o termo viscoso desaparece.

---

## 4. Restituição

Agora:

\[ \dot\delta<0 \]

e:

\[ F< k\delta^n \]

A curva de descarregamento fica abaixo da curva de carregamento.

Surge a histerese.

---

## 5. Separação

Idealmente:

\[ \delta\rightarrow0 \]

e:

\[ F\rightarrow0 \]

Isso é muito mais natural para um contato unilateral.

---

# 17. Energia dissipada

No modelo:

\[ F= k\delta^n+ \lambda\delta^n\dot\delta \]

o trabalho dissipativo é relacionado a:

\[ \int \lambda\delta^n\dot\delta^2dt \]

que é não negativo se:

\[ \lambda\ge0 \]

Ou seja, há perda contínua de energia enquanto existe deformação e movimento relativo normal.

Visualmente, essa energia aparece como a área do loop:

\[ F\times\delta \]

Cross utilizou exatamente essa interpretação em experimentos com bolas: a área da curva de histerese dinâmica representa a energia perdida durante o choque. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

---

# 18. Possível força negativa no Hunt–Crossley

Há uma sutileza.

Na restituição:

\[ 1+d\dot\delta \]

pode eventualmente ficar negativo.

Então:

\[ F<0 \]

poderia aparecer.

Revisões modernas destacam que algumas parametrizações Hunt–Crossley podem produzir força atrativa em certas condições, especialmente fora do regime para o qual foram desenvolvidas. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0094114X21002573?utm_source=chatgpt.com)

Para jogo:

\[ \boxed{ F_N=\max(0,F_N) } \]

é uma solução extremamente razoável.

O próprio Drake emprega a "positive part":

\[ (a)_+=\max(0,a) \]

para manter a reação unilateral. [Drake](https://drake.mit.edu/doxygen_cxx/group__compliant__contact.html?utm_source=chatgpt.com)

---

# 19. Hunt–Crossley parametrizado por COR

Uma aproximação clássica de baixo amortecimento escreve:

\[ F_N= k\delta^n \left[ 1+ \frac32 \frac{1-e}{v_0} \dot\delta \right] \]

onde:

- \(v_0\) = velocidade normal relativa no início do contato;
- \(e\) = COR desejado.

Assim:

\[ \boxed{ d_{HC} \approx \frac{3(1-e)} {2v_0} } \]

Essa relação está ligada ao tratamento original de impacto com perdas relativamente pequenas; revisões modernas alertam que o Hunt–Crossley clássico perde precisão em impactos muito dissipativos. [MDPI](https://www.mdpi.com/2075-1702/10/11/966?utm_source=chatgpt.com)

---

# 20. Lankarani–Nikravesh

Lankarani e Nikravesh mantiveram a estrutura:

\[ F= k\delta^n+\mu\delta^n\dot\delta \]

mas relacionaram o fator de histerese com o COR.

A expressão resultante é:

\[ \boxed{ F_N = k\delta^n \left[ 1+ \frac{3(1-e^2)}{4} \frac{\dot\delta}{v_0} \right] } \]

ou:

\[ \boxed{ \mu= \frac{3k(1-e^2)} {4v_0} } \]

A equação aparece diretamente no trabalho de 1990 e nas revisões posteriores. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

---

# 21. Limite do Lankarani–Nikravesh

Esse detalhe é importante.

Na derivação original, os autores reconhecem que a expressão de dissipação é aproximada porque pressupõe:

\[ e\approx1 \]

ou, em outras palavras, perdas relativamente pequenas. O próprio artigo diz que a expressão é aproximada porque a análise precedente assume coeficiente de restituição próximo da unidade. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

Portanto:

### Muito bom

```
e = 0.95
e = 0.90
e = 0.85
```

### Começar a desconfiar

```
e = 0.50
```

### Muito dissipativo

```
e = 0.20
```

Nesse último caso é melhor calibrar numericamente ou utilizar variantes desenvolvidas especificamente para baixo COR.

---

# 22. Flores, Gonthier e modelos posteriores

Essa limitação gerou vários descendentes de Hunt–Crossley.

Por exemplo, Flores et al. propõem:

\[ F= k\delta^{3/2} \left[ 1+ \frac{8(1-e)} {5e} \frac{\dot\delta}{v_0} \right] \]

visando melhorar comportamento para valores menores de restituição. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0094114X21002573?utm_source=chatgpt.com)

Gonthier e posteriormente Carvalho & Martins desenvolveram relações mais precisas entre damping e restituição, inclusive para intervalos maiores de `e`. Exudyn atualmente implementa tanto Hunt–Crossley quanto versões Gonthier/Carvalho para esse motivo. [Exudyn](https://exudyn.readthedocs.io/en/latest/docs/generated/items/ObjectContactSphereSphere.html)

Para seu jogo, porém, eu **não começaria** com cinco variantes.

Começaria com:

```
PowerLawElastic
HuntCrossley
LankaraniNikravesh
CurveLUT
Impulse
```

Já cobre praticamente tudo.

---

# 23. Kelvin–Voigt × Hunt–Crossley × Lankarani

|Modelo|Força|Vantagem|Problema|
|---|---|---|---|
|Linear|\(kδ\)|muito barato|sem dissipação|
|Kelvin–Voigt|\(kδ+c\dotδ\)|simples|força inicial/tração|
|Hertz|\(kδ^{3/2}\)|base física sólida|conservativo|
|Hunt–Crossley|\(kδ^n+\lambda δ^n\dotδ\)|suave + histerese|damping precisa calibração|
|Lankarani–Nikravesh|HC parametrizado por COR|fácil usar COR experimental|aproximação melhor perto de \(e=1\)|
|Curve/LUT|experimental|alta fidelidade|dados necessários|

---

# 24. COR não é a mesma coisa que o modelo força–tempo

Esse é provavelmente o ponto mais importante da pesquisa.

Para um impacto normal contra superfície rígida:

\[ e= \frac{|v_\text{out}|} {|v_\text{in}|} \]

Para dois corpos:

\[ e= \frac{\text{velocidade relativa de separação}} {\text{velocidade relativa de aproximação}} \]

A energia normal inicial é:

\[ E_i= \frac12m_\text{eff}v_0^2 \]

e, aproximadamente:

\[ E_f= \frac12m_\text{eff}e^2v_0^2 \]

Logo:

\[ \boxed{ \Delta E= \frac12 m_\text{eff}v_0^2 (1-e^2) } \]

COR informa **quanta energia cinética normal não retorna**.

Mas não informa **como ela foi perdida**.

---

# 25. Dois modelos podem ter o mesmo COR e impactos totalmente diferentes

Modelo A:

```
δmax = 5 mm
tcontact = 2 ms
Fpeak = 1800 N
COR = 0.80
```

Modelo B:

```
δmax = 30 mm
tcontact = 9 ms
Fpeak = 450 N
COR = 0.80
```

Ambos:

\[ e=0.8 \]

Mas o jogador perceberia impactos completamente diferentes.

E isso não é só argumento teórico. Um estudo recente com 12 bolas de futebol certificadas encontrou diferenças pequenas de COR — menos de aproximadamente 6% entre grupos — enquanto deformação, duração do contato e força máxima apresentaram diferenças muito maiores e fortemente relacionadas à rigidez. [Sage Journals](https://journals.sagepub.com/doi/10.1177/17543371261455701?utm_source=chatgpt.com)

Isso reforça sua decisão de pesquisar separadamente:

```
COR
rigidez
deformação
tempo de contato
```

---

# 26. Massa efetiva

Para integrar o contato:

\[ \boxed{ m_\text{eff} = \frac{m_1m_2} {m_1+m_2} } \]

ou:

\[ \frac1{m_\text{eff}} = \frac1{m_1} + \frac1{m_2} \]

Para bola contra piso fixo:

\[ m_2\rightarrow\infty \]

portanto:

\[ \boxed{ m_\text{eff}=m_\text{bola} } \]

Isso aparece tanto em Hertz quanto na formulação de Lankarani–Nikravesh. [MDPI](https://www.mdpi.com/2075-4442/12/6/193?utm_source=chatgpt.com)

---

# 27. Deformação máxima no Hertz elástico

Da conservação de energia:

\[ \frac12m_\text{eff}v_0^2 = \int_0^{\delta_\max} k\delta^{3/2}d\delta \]

como:

\[ \int k\delta^{3/2}d\delta = \frac25k\delta^{5/2} \]

temos:

\[ \frac12mv_0^2 = \frac25k\delta_\max^{5/2} \]

portanto:

\[ \boxed{ \delta_\max = \left( \frac{5m_\text{eff}v_0^2} {4k} \right)^{2/5} } \]

Essa expressão também aparece na literatura de impacto Hertziano. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10048234/?utm_source=chatgpt.com)

Ela deixa uma coisa clara:

\[ k\uparrow \Rightarrow \delta_\max\downarrow \]

---

# 28. Duração do contato Hertziano

Para o caso puramente elástico:

\[ \boxed{ t_c \approx 3.218 \left( \frac{m_\text{eff}} {k} \right)^{2/5} v_0^{-1/5} } \]

quando `k` é definido em:

\[ F=k\delta^{3/2} \]

Forma equivalente pode ser escrita com \(E^*\) e \(R^*\). A literatura Hertziana dá a mesma dependência característica:

\[ t_c\propto m^{2/5} E^{-2/5} R^{-1/5} v^{-1/5} \] :chatgpt-content-reference{index="22"} Então: \[ k\uparrow \Rightarrow t_c\downarrow \]

---

# 29. Um dado fantástico para validar o seu motor

Cross mediu aproximadamente, em um conjunto experimental:

|Bola|velocidade incidente|duração|
|---|---|---|
|tênis|2,95 m/s|5,75 ms|
|superball|3,12 m/s|3,00 ms|
|golfe|1,47 m/s|0,94 ms|
|baseball|1,25 m/s|2,20 ms|
|esfera de aço|0,77 m/s|0,13 ms|

Isso mostra o problema dos jogos.

A:

```
60 Hz
```

cada frame dura:

\[ 16.67\text{ ms} \]

Ou seja, um impacto de golfe de:

\[ 0.94\text{ ms} \]

aconteceria inteiro dentro de apenas:

\[ 5.6\% \]

de um frame.

Sem substepping ou método impulsivo, você nem resolve o evento direito.

---

# 30. Como calibrar usando COR + deformação + duração

Eu faria em três etapas.

## Etapa A — elasticidade

Ajuste:

\[ F_\text{load}(\delta) = k\delta^n \]

usando o ramo de compressão experimental.

Obtenha:

```
k
n
```

---

## Etapa B — dissipação

Com `k` e `n` quase fixos, ajuste:

```
damping
```

para reproduzir:

\[ COR(v) \]

ou a curva de descarregamento.

---

## Etapa C — validação temporal

Compare:

\[ \delta_\max \]\[ t_c \]\[ F_\max \]

Se COR bater mas `tContact` não:

> o modelo ainda está errado.

---

# 31. Função objetivo para calibração automática

Você pode futuramente fazer algo assim:

\[ J= w_eE_e+ w_\delta E_\delta+ w_tE_t+ w_FE_F \]

onde:

\[ E_e= (e_\text{sim}-e_\text{exp})^2 \]\[ E_\delta= (\delta_{\max,\text{sim}} -\delta_{\max,\text{exp}})^2 \]\[ E_t= (t_{\text{sim}} -t_{\text{exp}})^2 \]

e, se possuir a curva completa:

\[ E_F= \sum_t (F_\text{sim}(t)-F_\text{exp}(t))^2 \]

Então:

```
optimizer(k, n, damping)
```

procura a combinação que minimiza `J`.

Isso daria um pequeno **calibrador de bolas** para o seu projeto.

---

# 32. Curva força × deformação experimental

Existem três níveis interessantes.

## Analítico

```
F = k * δ^n
```

Custo:

```
baixíssimo
```

Flexibilidade:

```
média
```

---

## Curva ajustada

Por exemplo:

\[ F= a\delta+ b\delta^2+ c\delta^3 \]

ou power-law:

\[ F=k\delta^n \]

Custo continua praticamente irrelevante.

---

## LUT

Exemplo:

```
δ/R     F
0.00    0
0.02    15
0.04    43
0.06    80
...
```

Interpolação linear:

```
F = lerp(F[i], F[i+1], t)
```

É extremamente barata.

---

# 33. Qual eu escolheria

Para a maioria das bolas:

\[ \boxed{ F= k\delta^n (1+d\dot\delta) } \]

Para uma bola com curva muito peculiar:

\[ \boxed{ F_\text{elastic} = LUT(\delta) } \]

mais damping/histerese.

Não há necessidade de FEM.

Uma LUT com 16–64 valores tem custo insignificante em um jogo.

---

# 34. Loading e unloading

Se existir uma curva experimental completa:

```
loadingCurve
unloadingCurve
```

você pode representar histerese diretamente.

Porém há um problema:

a unloading curve geralmente depende de:

```
δmax
velocidade de impacto
temperatura
pressão
histórico
```

Então simplesmente guardar duas curvas pode não generalizar.

Por isso, para seu caso:

> **power law + damping** generaliza melhor.

E:

> **LUT** entra quando o power law claramente falha.

---

# 35. Pressão interna

Em uma bola pneumática:

\[ P\uparrow \]

normalmente provoca:

\[ k_\text{eff}\uparrow \]

e portanto tende a:

\[ \delta_\max\downarrow \]\[ t_c\downarrow \]

além de poder alterar COR.

Mas não existe uma função universal que sirva para futebol, basquete, vôlei e tênis.

Georgallas & Landry mostraram experimentalmente dependência do COR com pressão em basketball, volleyball e soccer ball, obtendo bom ajuste do modelo especialmente para pressões manométricas acima de 25 kPa. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0008420415000483?utm_source=chatgpt.com)

Experimentos recentes com bolas de futebol também encontraram aumento significativo de rigidez com pressão: em duas bolas avaliadas, o aumento medido ficou aproximadamente entre 28% e 38%, enquanto o COR subiu apenas cerca de 4%. [Springer Nature](https://link.springer.com/article/10.1007/s10439-025-03804-0?utm_source=chatgpt.com)

---

# 36. APROXIMAÇÃO PARA JOGO — pressão

Não simular gás.

Use:

\[ \boxed{ k_\text{eff}=f(P) } \]

Exemplo linear, **somente se os experimentos justificarem**:

\[ k(P)= k_0 [ 1+\alpha(P-P_0) ] \]

Ou melhor:

```
pressureStiffnessCurve = [
    { P: 0.5, k: ... },
    { P: 0.7, k: ... },
    { P: 0.9, k: ... },
    { P: 1.1, k: ... }
]
```

e:

```
k = interpolate(P)
```

Isso é muito mais seguro.

Você pode fazer também:

```
n = f(P)
COR = f(P, vImpact)
```

se os dados justificarem.

---

# 37. Integração numérica

A dinâmica normal fica aproximadamente:

\[ m_\text{eff}\ddot\delta + F_N(\delta,\dot\delta) = 0 \]

Esse sistema pode ficar extremamente rígido.

Quanto maior:

\[ k \]

menor é o tempo característico do impacto.

---

# 38. Mola linear — escala temporal

Para:

\[ F=k\delta \]

a frequência natural é:

\[ \omega_n= \sqrt{\frac{k}{m_\text{eff}}} \]

e o tempo característico escala como:

\[ \boxed{ t\sim \sqrt{\frac{m_\text{eff}}k} } \]

Estudos de estabilidade em DEM mostram exatamente essa dependência do timestep crítico com \(\sqrt{m/k}\). [Explorador de Pesquisa da Universidade de Edimburgo](https://www.research.ed.ac.uk/en/publications/establishing-stable-time-steps-for-dem-simulations-of-non-colline/?utm_source=chatgpt.com)

Para um Symplectic Euler linear idealizado:

\[ \Delta t_\text{crit} \approx 2\sqrt{\frac mk} \]

mas operar perto do limite não é uma boa ideia em jogo com contatos não lineares.

---

# 39. Hertz é ainda mais complicado

A rigidez tangente é:

\[ k_t= \frac{dF}{d\delta} \]

para:

\[ F=k\delta^n \]

temos:

\[ \boxed{ k_t= nk\delta^{n-1} } \]

Para Hertz:

\[ k_t= \frac32k\sqrt\delta \]

Então a rigidez aumenta à medida que a bola comprime.

Isso significa que seu `dt` seguro também muda durante o impacto.

Softwares DEM calculam timestep justamente considerando rigidez de contato e massa; aumentar demais a rigidez reduz o timestep estável. [Ansys Help](https://ansyshelp.ansys.com/public/Views/Secured/corp/v242/en/dem_tec/timestep-calculations.html?utm_source=chatgpt.com)

---

# 40. Regra prática para o jogo

Eu não deixaria o timestep global obedecer à bola mais rígida.

Faça:

```
game dt = 1 / 60
```

ou:

```
physics dt = 1 / 120
```

e durante contatos deformáveis:

```
contact substeps
```

Uma aproximação razoável inicialmente:

\[ \boxed{ dt_\text{sub} \lesssim \frac{t_\text{contact}} {10} } \]

Melhor ainda para impactos violentos:

\[ dt_\text{sub} \lesssim \frac{t_\text{contact}} {20} \]

Esses `10–20` não são uma lei física: são uma **margem de engenharia para o jogo**.

Depois você pode testar convergência:

```
4 substeps
8
16
32
```

e observar quando:

```
COR
δmax
Fmax
tContact
```

param de mudar significativamente.

---

# 41. Exemplo

Suponha:

```
contactDuration = 4 ms
```

Com 16 amostras:

\[ dt_\text{sub} = \frac{4}{16} = 0.25\text{ ms} \]

ou:

\[ 4000\text{ Hz} \]

Isso parece enorme.

Mas você não precisa executar o **mundo inteiro** a 4000 Hz.

Somente o pequeno solver de contato pode subdividir aquele intervalo.

---

# 42. O perigo de simplesmente reduzir `k`

É tentador:

```
impacto instável
→ diminuir k
→ problema resolvido
```

Sim, numericamente melhora.

Mas fisicamente você alterou:

\[ \delta_\max \]\[ t_c \]\[ F_\max \]

Documentações de DEM e penalty contact alertam exatamente sobre esse compromisso: reduzir stiffness aumenta o timestep permitido, mas causa maiores penetrações e pode alterar significativamente a resposta física. [Welcome to the LS-DYNA support site](https://www.dynasupport.com/tutorial/contact-modeling-in-ls-dyna/contact-stiffness-calculation?utm_source=chatgpt.com)

---

# 43. MODELO IMPULSIVO vs CONTATO DEFORMÁVEL

## Impulse model

A colisão vira aproximadamente:

\[ J= -(1+e) \frac{v_n} {m_\text{eff}^{-1}} \]

e a velocidade muda instantaneamente.

Excelente para:

```
parede
chão
objetos rígidos
muitos contatos
impactos muito rápidos
```

Custo baixíssimo.

Mas não existe:

```
δ(t)
F(t)
Fpeak
contact duration
```

---

# 44. Compliant contact

Aqui:

\[ F=F(\delta,\dot\delta) \]

é integrada ao longo do tempo.

Você ganha:

```
deformação
força contínua
tempo de contato
energia
pico de força
múltiplos contatos reais
```

mas precisa de substeps.

---

# 45. Os dois devem coexistir?

**Sim.**

Inclusive a literatura clássica separa explicitamente análise instantânea por impulso de análise contínua por força de contato. Lankarani & Nikravesh descrevem exatamente essas duas abordagens. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

Eu criaria:

```
type ContactModel =
  | "Impulse"
  | "LinearSpring"
  | "Hertz"
  | "HuntCrossley"
  | "LankaraniNikravesh"
  | "CurveLUT";
```

---

# 46. Critério prático

### Use impulso se

```
deformação não é visualmente relevante
força durante impacto não é necessária
contato é muito curto
muitos objetos colidem simultaneamente
```

### Use compliant se

```
δmax importa
contactDuration importa
bola é macia
pressão é ajustável
impacto é parte do gameplay
há empilhamento/múltiplos contatos
você quer medir Fpeak
```

Uma heurística de jogo poderia ser:

```
if contactDuration < 2 * solverDt
    use impulse
else
    use compliant
```

ou baseada em:

\[ \frac{\delta_\max}{R} \]

Por exemplo, deformação abaixo de alguns poucos por cento do raio poderia ser tratada impulsivamente quando não houver interesse visual.

Esses thresholds são **APROXIMAÇÕES PARA JOGO**, não fronteiras físicas.

---

# 47. Muito importante: escolha o modelo no começo do impacto

Não faça:

```
frame 1 → compliant
frame 2 → impulse
frame 3 → compliant
```

Escolha:

```
contact.model
```

no momento em que:

\[ \delta:0\rightarrow+ \]

e mantenha até:

\[ \delta\le0 \]

Isso evita inconsistência de energia.

---

# 48. Interface `ContactMaterial`

Eu faria algo nessa direção:

```
interface ContactMaterial {
  contactModel:
    | "impulse"
    | "linear"
    | "powerLaw"
    | "huntCrossley"
    | "lankaraniNikravesh"
    | "lut";

  // elasticidade
  stiffness: number;
  exponent: number;

  // dissipação
  damping?: number;

  // dados experimentais
  restitutionCurve?: Curve1D;
  pressureStiffnessCurve?: Curve1D;

  // limites
  maxDeformation?: number;

  // curvas opcionais
  loadingCurve?: Curve1D;
  unloadingCurve?: Curve1D;

  // referência
  referencePressure?: number;
}
```

Mas eu adicionaria outra informação importante:

```
calibrationMode:
  | "directDamping"
  | "restitution"
  | "experimentalCurve";
```

---

# 49. Por quê?

Porque você **não deve tratar simultaneamente** isto:

```
COR = 0.78
damping = 0.32
```

como dois parâmetros independentes se o damping foi calculado justamente para gerar:

```
COR = 0.78
```

Senão surge redundância.

Melhor:

```
COR experimental
       ↓
calibrateFromCOR()
       ↓
damping interno
```

---

# 50. Estado do contato

Eu teria também:

```
interface NormalContactState {
  penetration: number;
  penetrationVelocity: number;

  impactVelocity: number;

  maxPenetration: number;
  elapsedContactTime: number;

  normalForce: number;
}
```

`impactVelocity` deve ser armazenada quando o contato começa.

Isso é especialmente importante para:

\[ \frac{\dot\delta}{v_0} \]

em Hunt–Crossley/Lankarani.

Não recalcule `v0` a cada frame.

---

# 51. `computePenetration()`

Para esfera–plano:

\[ \delta= R-d \]

onde `d` é a distância do centro ao plano.

```
function computePenetration(
  sphereCenter,
  radius,
  plane
) {
  const distance = signedDistanceToPlane(
    sphereCenter,
    plane
  );

  return Math.max(0, radius - distance);
}
```

---

# 52. `computePenetrationVelocity()`

Usando normal do contato:

\[ \boxed{ \dot\delta=-\vec v_\text{rel}\cdot\vec n } \]

se a normal aponta para fora.

Assim:

```
approaching  → δdot > 0
separating   → δdot < 0
```

```
function computePenetrationVelocity(
  relativeVelocity,
  normal
) {
  return -dot(relativeVelocity, normal);
}
```

---

# 53. Pseudocódigo — mola linear amortecida

```
function linearDampedContact(
  delta,
  deltaDot,
  k,
  c
) {
  if (delta <= 0) {
    return 0;
  }

  const elastic =
    k * delta;

  const damping =
    c * deltaDot;

  const force =
    elastic + damping;

  // contato unilateral
  return Math.max(0, force);
}
```

### MODELO

\[ F= k\delta+c\dot\delta \]

### APROXIMAÇÃO PARA JOGO

\[ F\leftarrow\max(0,F) \]

---

# 54. Pseudocódigo — Hertz simplificado

```
function hertzContact(
  delta,
  k
) {
  if (delta <= 0) {
    return 0;
  }

  return k * Math.pow(delta, 1.5);
}
```

onde:

```
function hertzStiffness(
  E1, nu1, R1,
  E2, nu2, R2
) {
  const invE =
      (1 - nu1 * nu1) / E1
    + (1 - nu2 * nu2) / E2;

  const effectiveE =
    1 / invE;

  const effectiveR =
    1 / (1 / R1 + 1 / R2);

  return (
    4 / 3
    * effectiveE
    * Math.sqrt(effectiveR)
  );
}
```

Para plano:

```
R2 = Infinity;
```

---

# 55. Pseudocódigo — power law genérico

Esse provavelmente deveria ser o núcleo real:

```
function elasticPowerLaw(
  delta,
  stiffness,
  exponent
) {
  if (delta <= 0) {
    return 0;
  }

  return (
    stiffness
    * Math.pow(delta, exponent)
  );
}
```

Então:

```
linear → exponent = 1
Hertz  → exponent = 1.5
bola medida → exponent = fitted
```

Muito elegante.

---

# 56. Pseudocódigo — Hunt–Crossley

Usando:

\[ F= k\delta^n (1+d\dot\delta) \]

```
function huntCrossleyContact(
  delta,
  deltaDot,
  k,
  n,
  dissipation
) {
  if (delta <= 0) {
    return 0;
  }

  const elastic =
    k * Math.pow(delta, n);

  const factor =
    1 + dissipation * deltaDot;

  const force =
    elastic * factor;

  return Math.max(0, force);
}
```

Aqui:

```
dissipation unit = s/m
```

Essa forma é muito parecida conceitualmente com a usada pelo Drake. [Drake](https://drake.mit.edu/doxygen_cxx/group__compliant__contact.html?utm_source=chatgpt.com)

---

# 57. Hunt–Crossley usando COR

Uma aproximação inicial:

```
function huntCrossleyDissipation(
  restitution,
  impactVelocity
) {
  return (
    1.5
    * (1 - restitution)
    / impactVelocity
  );
}
```

Depois:

```
const e =
  restitutionCurve.evaluate(
    impactVelocity
  );

const d =
  huntCrossleyDissipation(
    e,
    impactVelocity
  );
```

e o valor fica congelado para aquele contato.

---

# 58. Pseudocódigo — Lankarani–Nikravesh

Eu colocaria também:

```
function lankaraniNikraveshContact(
  delta,
  deltaDot,
  impactVelocity,
  k,
  n,
  restitution
) {
  if (delta <= 0) {
    return 0;
  }

  const elastic =
    k * Math.pow(delta, n);

  const dissipation =
    (
      3
      * (1 - restitution * restitution)
    ) / (
      4 * impactVelocity
    );

  const force =
    elastic
    * (
        1
        + dissipation
        * deltaDot
      );

  return Math.max(0, force);
}
```

Isso implementa:

\[ F= k\delta^n \left[ 1+ \frac{3(1-e^2)} {4v_0} \dot\delta \right] \]

---

# 59. `getStiffnessFromPressure()`

```
function getStiffnessFromPressure(
  pressure,
  curve
) {
  return curve.interpolate(
    pressure
  );
}
```

Nada de inventar:

```
k = pressure * algumNumero
```

para todas as bolas.

Cada tipo terá sua curva.

---

# 60. `calibrateFromCOR()`

Eu não faria uma função universal fechada.

Faria:

```
function calibrateFromCOR(
  model,
  e,
  impactVelocity
) {
  switch (model) {

    case "huntCrossley":
      return (
        1.5
        * (1 - e)
        / impactVelocity
      );

    case "lankaraniNikravesh":
      return (
        3
        * (1 - e * e)
        / (4 * impactVelocity)
      );

    default:
      return numericalCalibration();
  }
}
```

Para dados melhores, use o calibrador numérico.

---

# 61. `estimateContactDuration()`

Existem três possibilidades.

Para mola linear sem damping:

\[ \boxed{ t_c= \pi\sqrt{ \frac{m_\text{eff}}k } } \]

Para Hertz:

\[ \boxed{ t_c \approx 3.218 \left( \frac{m_\text{eff}} k \right)^{2/5} v_0^{-1/5} } \]

Para modelo arbitrário:

```
simular pequeno impacto 1D
→ detectar δ volta a zero
→ medir duração
```

Eu usaria a terceira abordagem para calibração offline.

---

# 62. Implementação genérica

O fluxo do solver poderia ser:

```
detect contact
      ↓
compute δ
      ↓
compute δdot
      ↓
new contact?
      ↓
store vImpact
      ↓
evaluate e(vImpact)
      ↓
calculate damping
      ↓
calculate elastic force
      ↓
calculate damping force
      ↓
Fnormal = max(0, Felastic + Fdamping)
      ↓
apply equal/opposite forces
      ↓
integrate
      ↓
repeat substeps
```

---

# 63. Uma arquitetura ainda melhor

Separaria:

```
interface ElasticContactLaw {
  computeForce(delta: number): number;
}

interface DissipationLaw {
  computeFactor(
    delta: number,
    deltaDot: number,
    contact: ContactState
  ): number;
}
```

Então você combina:

```
Elastic:
    Linear
    PowerLaw
    Hertz
    LUT

Dissipation:
    None
    LinearDashpot
    HuntCrossley
    Lankarani
```

Isso evita duplicar código.

---

# 64. Minha arquitetura recomendada para suas bolas

## Nível 1 — padrão

```
Elastic:
    F = k δ^n

Dissipation:
    Hunt–Crossley

COR:
    curve e(v)

Pressure:
    k(P)
```

Esse seria o modelo universal.

---

## Nível 2 — quando você possui bom COR mas pouco damping experimental

```
Elastic:
    F = k δ^n

Dissipation:
    Lankarani–Nikravesh

Input:
    e(v)
```

Muito conveniente.

---

## Nível 3 — bola altamente não linear

```
Elastic:
    LUT F(δ)

Dissipation:
    Hunt–Crossley ou unloading LUT
```

Boa candidata:

```
tênis
ping-pong
bola de casca fina
```

quando houver dados suficientes.

---

# 65. O caso da bola de tênis mostra por que essa flexibilidade importa

Nos experimentos de Cross, a bola de tênis apresenta grande rigidez logo no início do impacto e depois uma queda de rigidez quando a parede/casca passa para outro regime de deformação. O autor também encontrou contribuição significativa do feltro e diferenças entre histerese estática e dinâmica. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

Uma simples:

\[ F=k\delta^{1.5} \]

não reproduz perfeitamente isso.

Mas uma LUT pequena reproduz.

---

# 66. E ping-pong pode sair completamente do regime Hertziano

Estudos de impacto de bolas de tênis de mesa mostram regime de buckling da casca; abaixo da velocidade crítica o tempo de contato segue aproximadamente a tendência Hertziana \(v^{-1/5}\), mas o comportamento muda quando a casca flamba. [ResearchGate](https://www.researchgate.net/publication/361954850_Dynamical_buckling_of_a_table-tennis_ball_impinging_normally_on_a_rigid_target_Experimental_and_numerical_studies?utm_source=chatgpt.com)

Ou seja:

```
low impact:
    power law

high impact:
    piecewise/LUT/buckling approximation
```

Sem FEM.

---

# 67. O que motores reais fazem

Isso também confirma que sua ideia é totalmente prática.

### Drake

Possui contato compliant e dissipação inspirada em Hunt–Crossley:

\[ f=f_e(1-dv_n)_+ \]

e recomenda valores de stiffness/damping voltados à estabilidade numérica em vez de simplesmente copiar módulos gigantes de materiais rígidos. [Drake](https://drake.mit.edu/doxygen_cxx/group__compliant__contact.html?utm_source=chatgpt.com)

### Project Chrono

O sistema SMC oferece explicitamente modelos:

```
Hooke
Hertz
Flores
```

para contato compliant. [api.projectchrono.org](https://api.projectchrono.org/10.0.0/classchrono_1_1_ch_system_s_m_c.html?utm_source=chatgpt.com)

### Exudyn

Implementa:

```
linear
Hunt–Crossley
Gonthier/Carvalho–Martins
```

inclusive armazenando a velocidade inicial de impacto para calcular restituição. [Exudyn](https://exudyn.readthedocs.io/en/latest/docs/generated/items/ObjectContactSphereSphere.html)

Então a arquitetura que estamos montando não é uma invenção exótica; ela é muito parecida com sistemas usados em simuladores de dinâmica.

---

# 68. Modelo mínimo que eu escolheria para o seu jogo

Se eu tivesse que travar a arquitetura hoje, faria:

\[ \boxed{ F_N= k(P,v) \delta^n \left[ 1+d(e,v)\dot\delta \right] } \]

com:

\[ F_N\ge0 \]

e limites:

\[ 0\le\delta\le\delta_\text{maxAllowed} \]

Onde:

### `k`

**PARÂMETRO AJUSTADO**

Obtido de força × deformação.

### `n`

**PARÂMETRO AJUSTADO**

Não assumir 1.5 para todas as bolas.

### `e(v)`

**PARÂMETRO MEDIDO**

Vindo das pesquisas de COR.

### `d`

**PARÂMETRO DERIVADO/AJUSTADO**

Obtido de COR ou diretamente da histerese.

### `P`

**PARÂMETRO FÍSICO MEDIDO**

Pressão interna quando houver.

### `k(P)`

**APROXIMAÇÃO AJUSTADA**

Obtida experimentalmente.

---

# 69. Estrutura final

```
interface ContactMaterial {

  // seleção
  contactModel: ContactModel;

  // elasticidade
  stiffness: number;
  exponent: number;

  // dissipação
  damping?: number;

  // experimental
  restitutionCurve?: Curve1D;

  // bola pneumática
  referencePressure?: number;
  stiffnessVsPressure?: Curve1D;

  // limites
  maxDeformation: number;

  // alternativa experimental
  loadingCurve?: Curve1D;
  unloadingCurve?: Curve1D;

  // calibração
  calibrationMode:
    | "damping"
    | "COR"
    | "curve";
}
```

Estado separado:

```
interface ContactState {

  penetration: number;

  penetrationVelocity: number;

  impactVelocity: number;

  maxPenetration: number;

  contactTime: number;

  normalForce: number;

  active: boolean;
}
```

---

# 70. Conclusão para o seu motor

A escolha que eu faria é:

\[ \boxed{\textbf{Power-law + Hunt–Crossley}} \]

como **modelo compliant normal padrão**.

Não:

\[ F=k\delta^{3/2} \]

fixo para todas as bolas.

Mas:

\[ \boxed{ F= k\delta^n (1+d\dot\delta) } \]

onde cada bola fornece:

```
k
n
COR(v)
δmax
contactTime
```

e bolas pneumáticas acrescentam:

```
k(P)
COR(P,v)
```

Quando houver apenas propriedades de materiais e geometria confiáveis:

\[ n=1.5 \]

e:

\[ k=\frac43E^*\sqrt{R^*} \]

permitem usar Hertz verdadeiro.

Quando houver dados reais da bola:

\[ \boxed{\text{dados experimentais > Hertz teórico}} \]

para o `k` efetivo.

Para usar diretamente seu banco de `COR(v)`, **Lankarani–Nikravesh** é uma boa opção inicial, mas eu não o trataria como exato para bolas de COR muito baixo porque a própria derivação original assume restituição próxima de 1. [ResearchGate](https://www.researchgate.net/publication/230554857_A_Contact_Force_Model_With_Hysteresis_Damping_for_Impact_Analysis_of_Multibody_Systems)

E o motor deve permitir:

```
Impulse
        +
Compliant
```

simultaneamente.

Isso te dá uma arquitetura muito boa para um indie: impactos irrelevantes continuam baratos, enquanto as bolas nas quais deformação e impacto importam realmente executam o solver contínuo.

**Dica:** eu faria o próximo levantamento especificamente sobre **calibração numérica de `k`, `n` e damping a partir de `COR(v)`, `δmax(v)` e `tContact(v)`**. Esse é o elo que falta entre todas aquelas pesquisas que você fez para cada bola e o código do motor. A partir disso dá para criar uma função automática `fitContactModel(experimentalData)` que gera os parâmetros físicos de cada tipo de bola.