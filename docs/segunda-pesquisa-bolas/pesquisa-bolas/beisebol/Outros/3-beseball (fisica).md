> [!NOTE]
> Localize dados experimentais e técnicos de bolas de baseball reais que sejam suficientes para criar uma simulação física convincente em um jogo indie estilo Besiege.
> 
> O objetivo NÃO é reproduzir com precisão científica toda a estrutura interna da bola, mas obter parâmetros úteis para simular lançamento, queda, quique, colisões, rolamento, rotação e voo em ambientes fechados e ao ar livre.
> 
> Priorize bolas oficiais ou comerciais bem identificadas, como MLB/Rawlings, NCAA ou equivalentes. Quando não houver dados para o modelo exato, podem ser usados estudos com baseballs reais semelhantes, mas deixe claro quando o valor não pertence exatamente à mesma bola.
> 
> Extraia principalmente:
> 
> - massa;
>     
> - diâmetro ou circunferência;
>     
> - momento de inércia, se medido ou calculável;
>     
> - coeficiente de restituição (COR) e, principalmente, sua variação com a velocidade de impacto;
>     
> - velocidade incidente e velocidade de rebote nos ensaios;
>     
> - deformação aproximada durante impactos;
>     
> - força máxima e duração do contato, quando disponíveis;
>     
> - rigidez efetiva ou curva força–deformação, se houver;
>     
> - perda de energia/histerese relevante para modelar amortecimento;
>     
> - coeficiente de atrito contra superfícies úteis para jogos, como madeira, concreto, metal, terra e grama;
>     
> - comportamento em impactos oblíquos, incluindo perda de velocidade e geração/alteração de spin;
>     
> - resistência ao rolamento ou desaceleração da bola rolando;
>     
> - coeficiente de arrasto aerodinâmico CD em velocidades típicas de uma baseball;
>     
> - efeito da velocidade/Reynolds sobre o arrasto;
>     
> - coeficiente de sustentação CL ou dados suficientes para representar o efeito Magnus;
>     
> - relação entre rotação (rpm ou spin parameter) e força lateral/curvatura;
>     
> - efeito das costuras na aerodinâmica apenas se tiver impacto perceptível na trajetória;
>     
> - redução da rotação durante o voo, caso existam dados úteis.
>     
> 
> Para colisões, dê preferência a resultados contra superfícies rígidas e informe o material da superfície.
> 
> Não preciso de caracterização detalhada de cada camada interna, modelos hiperelásticos, elementos finitos, propriedades químicas, creep, DMA ou outros dados avançados, a menos que sejam necessários para determinar algum dos parâmetros acima.
> 
> No final, produza uma tabela compacta contendo os valores recomendados para implementação em um motor de física:
> 


> |Parâmetro|Valor/faixa|Unidade|Condição|Fonte|
> |---|---|---|---|---|
> |Massa||kg|||
> |Raio||m|||
> |Momento de inércia||kg·m²|||
> |COR baixa velocidade|||||
> |COR média velocidade|||||
> |COR alta velocidade|||||
> |Rigidez efetiva||N/m|||
> |Amortecimento/perda de energia|||||
> |Tempo de contato||ms|||
> |Atrito estático|||superfície||
> |Atrito cinético|||superfície||
> |Resistência ao rolamento|||superfície||
> |CD|||velocidade/Re||
> |CL / modelo Magnus|||spin/Re||
> |Spin decay|||||
> 
> Depois dos dados científicos, proponha um **modelo simplificado para videogame**, indicando quais parâmetros realmente vale a pena implementar.
> 
> Dê valores ou curvas simplificadas para:
> 
> 1. gravidade e movimento balístico;
>     
> 2. arrasto do ar;
>     
> 3. efeito Magnus devido à rotação;
>     
> 4. quique dependente da velocidade;
>     
> 5. atrito em colisões;
>     
> 6. transferência de spin em impactos oblíquos;
>     
> 7. rolamento e desaceleração no chão;
>     
> 8. amortecimento/deformação de colisão.
>     
> 
> Quando uma propriedade variar muito com velocidade, não forneça apenas uma constante: sugira uma curva simples, tabela por faixas ou função adequada para implementação em tempo real.
> 
> Separe claramente:
> 
> - **DADO MEDIDO** — proveniente de experimento;
>     
> - **REGULAMENTAR/FABRICANTE** — especificação oficial;
>     
> - **DERIVADO** — calculado a partir dos dados publicados;
>     
> - **APROXIMAÇÃO PARA JOGO** — valor simplificado recomendado para o motor de física.
>     
> 
> Priorize uma simulação perceptualmente convincente e computacionalmente barata, e não uma reprodução científica completa da baseball.



Sim. Para um jogo estilo **Besiege**, dá para montar uma baseball muito convincente sem simular cortiça, lã, couro e costuras como corpos separados. O conjunto de dados disponível é suficiente para modelar bem o que o jogador percebe: **peso, quique, perda de energia, geração de spin e voo aerodinâmico**.

Vou seguir a regra do material que você anexou: quando o estudo não identifica exatamente o SKU, ele fica como **amostra independente e não é transferido silenciosamente para a ROMLB**. Texto colado

---

# 1. Qual baseball usar como referência?

A melhor referência prática é a **Rawlings ROMLB / Official MLB Baseball**.

A Rawlings confirma atualmente:

- modelo: **ROMLB**;
- liga: MLB;
- núcleo: **cushioned cork**;
- seam: **flat**;
- cada bola é montada, pesada, medida, testada e inspecionada. [Rawlings](https://www.rawlings.com/product/ROMLB.html?utm_source=chatgpt.com)

A regra MLB 2026, Rule 3.01, exige:

- massa: **5–5¼ oz = 141,75–148,83 g**;
- circunferência: **9–9¼ in = 228,60–234,95 mm**;
- yarn enrolado sobre núcleo de cork/rubber/similar;
- duas peças de horsehide ou cowhide. [Sport Ngin](https://cdn2.sportngin.com/attachments/document/0095/4660/2026-official-baseball-rules.pdf)

Para o jogo eu usaria como nominal:

\[ \boxed{m=0.145\ {\rm kg}} \]\[ \boxed{R=0.0364\ {\rm m}} \]

porque Nathan realmente realizou experimentos aerodinâmicos com uma **official Major League baseball** de:

- massa = **0,145 kg**;
- raio = **36,4 mm**. [ResearchGate](https://www.researchgate.net/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball)

### Atenção à identificação

Nathan não fornece o SKU `ROMLB`.

Portanto:

> **DADO MEDIDO — Official Major League baseball, SKU não identificado.**

e não:

> “DADO MEDIDO da ROMLB atual”.

Para videogame, porém, é uma excelente referência.

---

# 2. Momento de inércia

Não encontrei uma medição experimental confiável do momento de inércia de uma ROMLB.

Como a baseball é multicamada, massa + raio não bastam para conhecer seu \(I\) verdadeiro.

Mas para um jogo podemos usar a aproximação de uma esfera maciça:

\[ I=\frac{2}{5}mR^2 \]

com:

\[ m=0.145\,kg \]

e

\[ R=0.0364\,m \]

resultando em:

\[ \boxed{I\approx7.68\times10^{-5}\ kg\,m^2} \]

**Classificação: APROXIMAÇÃO PARA JOGO.**

Eu usaria exatamente isso. A diferença para o MOI real provavelmente terá muito menos impacto perceptivo do que acertar COR, Magnus e atrito.

---

# 3. COR — aqui está uma das propriedades mais importantes

Um erro comum seria colocar:

```
restitution = 0.55
```

e deixar assim.

A baseball real **não se comporta desse jeito**.

Hendee, Greenwald & Crisco testaram **19 modelos de baseball**, comprimindo-os quase estaticamente e depois lançando-os contra um **alvo plano estacionário** entre:

\[ 13.4-40.2\ m/s \]

ou aproximadamente:

\[ 30-90\ mph \]

O COR diminuiu com o aumento da velocidade em **todas as bolas** testadas. [ResearchGate](https://www.researchgate.net/publication/246109483_Evaluating_test_methods_used_to_characterize_softballs?utm_source=chatgpt.com)

### Identificação

Essas são baseballs comerciais/tradicionais de 1998, mas não uma ROMLB atual identificada.

> **AMOSTRA DIFERENTE — NÃO TRANSFERÍVEL AUTOMATICAMENTE PARA ROMLB.**

Mesmo assim, para um jogo, é justamente o tipo de dado que queremos.

---

## COR a ~60 mph

Cross resume os dados de Hendee para 11 baseballs tradicionais:

\[ v=60\,mph\approx26.8\,m/s \]

COR:

\[ \boxed{0.546-0.577} \]

média aproximadamente:

\[ \boxed{e\approx0.56} \] :chatgpt-content-reference{index="5"} Se a placa estiver parada e rígida: \[ v_{\rm rebote}\approx e\,v_{\rm impacto} \]

Então:

\[ 26.8\times0.56\approx15.0\,m/s \]

**DERIVADO:** rebote ≈ **15 m/s**.

---

# 4. COR a ~90 mph

As mesmas baseballs foram lançadas contra uma **placa rígida de alumínio** a:

\[ 90\,mph\approx40.2\,m/s \]

O COR médio foi:

\[ \boxed{e\approx0.50} \]

e a força máxima média ficou próxima de:

\[ \boxed{27\ kN} \]

com diferentes bolas aproximadamente entre:

\[ 21-31\ kN. \] :chatgpt-content-reference{index="6"} Velocidade de rebote aproximada: \[ 40.2\times0.50= \boxed{20.1\,m/s} \]

---

# 5. Curva de COR recomendada

Juntando os resultados disponíveis, uma curva barata e convincente para o motor é:

|Velocidade normal de impacto|COR recomendado|
|---|---|
|0–5 m/s|**0,60**|
|10 m/s|**0,59**|
|20 m/s|**0,57**|
|27 m/s|**0,55–0,56**|
|35 m/s|**0,52**|
|40 m/s|**0,50**|
|45 m/s|**0,48**|
|≥50 m/s|**0,47**|

Isso é uma **APROXIMAÇÃO PARA JOGO baseada nos experimentos**, e não uma tabela publicada exatamente assim.

Faça interpolação linear entre os pontos.

Importante: use a **componente normal da velocidade relativa à superfície**, não a velocidade total:

\[ v_n=|\vec v\cdot\vec n| \]

Assim, uma bola raspando uma parede a 40 m/s mas atingindo-a transversalmente a só 3 m/s não recebe o mesmo COR de uma pancada frontal a 40 m/s.

---

# 6. Quanto de energia a baseball perde?

Em uma colisão normal contra superfície fixa, considerando somente a componente normal:

\[ \frac{E_{\rm rebote}}{E_{\rm entrada}}=e^2 \]

Logo:

### COR 0,60

\[ 1-0.60^2=0.64 \]

→ perde aproximadamente **64%** da energia cinética normal.

### COR 0,56

\[ 1-0.56^2\approx0.686 \]

→ **69% perdida**.

### COR 0,50

\[ 1-0.50^2=0.75 \]

→ **75% perdida**.

### COR 0,485

≈ **76,5% perdida**.

Isso explica por que uma baseball parece dura, mas não é uma “superball”.

---

# 7. Rigidez

Esse também é um resultado interessante.

As 11 baseballs tradicionais de Hendee apresentaram rigidez em compressão lenta entre:

\[ 1939-3307\ N/cm \]

ou:

\[ \boxed{1.94\times10^5-3.31\times10^5\ N/m} \] :chatgpt-content-reference{index="7"} Mas essa rigidez **não permanece constante em impactos fortes**. A baseball endurece bastante quando comprimida rapidamente. No ensaio de aproximadamente 90 mph, Cross estima uma rigidez dinâmica próxima de: \[ 12\,000\ lb/in \]

≈

\[ \boxed{2.1\times10^6\ N/m} \] :chatgpt-content-reference{index="8"} Ou seja, aproximadamente **uma ordem de grandeza acima da rigidez quase estática**. ### Para videogame Você não precisa reproduzir isso com uma curva constitutiva complicada. Se o engine usar spring contacts: | \(v_n\) | \(k_{\rm efetivo}\) | |---:|---:| | <5 m/s | \(3\times10^5\) N/m | | 5–15 m/s | \(5\times10^5\) N/m | | 15–30 m/s | \(8\times10^5\) N/m | | 30–40 m/s | \(1.5\times10^6\) N/m | | >40 m/s | \(2.0\times10^6\) N/m | **APROXIMAÇÃO PARA JOGO.** Mas, para um Besiege-like, eu usaria **impulse collision + restitution**, em vez de uma mola real. --- # 8. Deformação durante impacto Nos ensaios de alta velocidade, a compressão não foi medida diretamente em todos os casos, mas Cross estima que uma baseball impactando a aproximadamente 90 mph pode comprimir algo próximo de: \[ 0.5\,in\approx12.7\,mm \]

durante o pico do impacto. [Scribd](https://ru.scribd.com/document/625735886/Rod-Cross-Auth-Physics-of-Baseball-Softball-Springer-Verlag-New-York-2011?utm_source=chatgpt.com)

Isso parece enorme para uma bola que visualmente parece “dura”, mas acontece durante um intervalo muito curto.

Para velocidades menores, a deformação é muito menor.

### Visual simplificado

Eu faria:

|Impacto normal|deformação visual máxima|
|---|---|
|5 m/s|1 mm|
|15 m/s|3 mm|
|27 m/s|6 mm|
|40 m/s|10–13 mm|
|>45 m/s|limitar a ~14 mm|

Isso é **APROXIMAÇÃO PARA JOGO**, não uma curva experimental completa.

E eu **não alteraria o collider físico**. Use apenas squash visual do mesh.

---

# 9. Força máxima

Para impactos a 90 mph contra a placa de alumínio:

\[ \boxed{F_{\max}\approx21-31\ kN} \]

com algo como:

\[ \boxed{27\ kN} \]

como valor representativo. [Paperzz](https://paperzz.com/doc/9194412/bats-and-balls---school-of-physics?utm_source=chatgpt.com)

Isso deixa claro por que modelar a colisão frame a frame com timestep de 16,7 ms seria ruim: a verdadeira colisão acontece numa fração minúscula desse tempo.

---

# 10. Tempo de contato

O contato baseball–bat típico é da ordem de aproximadamente **1 ms**.

Modelagens/medições de impacto de baseball apontam intervalos em torno de **1–1,5 ms**; um exemplo de modelo dinâmico encontra cerca de **1,4 ms** de interação. [People Math Wisc](https://people.math.wisc.edu/~spagnolie/COMAP/solns/2010mcmsolutions.pdf?utm_source=chatgpt.com)

Para a faixa de rigidez dinâmica anterior, um sistema massa-mola também resulta em tempos da ordem de **sub-milisegundos a ~1 ms**.

### Para jogo

Use:

\[ \boxed{t_c\approx1.0-1.5\ ms} \]

como referência física.

Mas não tente obrigatoriamente resolver isso temporalmente.

Se seu jogo rodar a:

- 60 Hz → 16,7 ms/frame;
- 120 Hz → 8,3 ms/frame;

o impacto real inteiro acontece dentro de uma pequena fração de um physics frame.

Por isso:

> **CCD + impulso instantâneo é melhor que tentar simular a deformação real da bola.**

---

# 11. Impactos oblíquos e geração de spin

Kensrud, Nathan & Smith fizeram um experimento excelente de colisão oblíqua.

Uma baseball estacionária foi atingida por um taco em movimento, com câmeras de alta velocidade.

Foram usados:

- velocidade do taco: **63–88 mph**;
- launch angle: **0–30°**;
- spin resultante: **0–3500 rpm**. [ResearchGate](https://www.researchgate.net/publication/309008798_Oblique_Collisions_of_Baseballs_and_Softballs_with_a_Bat?utm_source=chatgpt.com)

O resultado importante para seu jogo é que a bola:

1. adere parcialmente à superfície do taco;
2. deforma transversalmente;
3. recebe mais rotação que uma esfera rígida em simples rolling contact.

O spin medido chegou a ser aproximadamente:

\[ \boxed{40\%} \]

maior que a previsão de contato rígido puramente rolante. [ResearchGate](https://www.researchgate.net/publication/309008798_Oblique_Collisions_of_Baseballs_and_Softballs_with_a_Bat?utm_source=chatgpt.com)

---

# 12. Modelo barato de impacto oblíquo

Você não precisa reproduzir o modelo completo do artigo.

Calcule primeiro o impulso normal:

\[ J_n \]

usando o COR.

Depois calcule a velocidade tangencial no ponto de contato.

A força/impulso tangencial fica limitada por:

\[ |J_t|\le \mu J_n \]

e o impulso tangencial altera tanto:

- velocidade linear;
- velocidade angular.

Para a esfera:

\[ \Delta\boldsymbol{\omega} = I^{-1} (\mathbf r\times\mathbf J_t) \]

Isso sozinho já produz:

- topspin;
- backspin;
- sidespin;
- perda de spin;
- inversão de spin em colisões.

Para **bola contra parede/chão**, eu usaria isso sem nenhum fator especial.

Para **baseball contra taco**, você pode opcionalmente multiplicar a rotação calculada por:

\[ 1.2-1.4 \]

quando ocorrer sticking/gripping.

Isso é uma **APROXIMAÇÃO PARA JOGO inspirada no aumento experimental de até 40%**, não uma regra universal.

---

# 13. Atrito

Aqui existe uma lacuna importante.

Não encontrei um conjunto confiável que forneça para uma ROMLB ou baseball comercial bem identificada:

- \(\mu_s\) baseball–madeira;
- \(\mu_k\) baseball–madeira;
- baseball–concreto;
- baseball–terra;
- baseball–grama;

todos sob condições controladas.

Então não vou rotular números arbitrários como “medidos”.

Para o jogo, eles devem ser **parâmetros de superfície calibráveis**.

Sugestão inicial:

|Superfície|\(\mu_s\)|\(\mu_k\)|Classificação|
|---|---|---|---|
|metal liso|0,45|0,30|**APROX. JOGO**|
|madeira|0,50|0,35|**APROX. JOGO**|
|concreto|0,60|0,45|**APROX. JOGO**|
|terra compactada|0,55|0,40|**APROX. JOGO**|
|grama|0,45|0,35|**APROX. JOGO**|

O interessante é que, em gramado e terra, a diferença perceptiva não deve vir apenas de \(\mu\). A maior diferença deve vir da **resistência ao rolamento e absorção da superfície**.

---

# 14. Rolamento

Também não localizei um estudo confiável de resistência ao rolamento de uma ROMLB em:

- concreto;
- madeira;
- clay;
- grama.

Então eu não criaria um falso “coeficiente científico”.

Para videogame, uma desaceleração constante funciona muito bem:

\[ \frac{dv}{dt}=-a_r \]

Sugestão:

|Superfície|desaceleração de rolamento|
|---|---|
|metal liso|**0,15 m/s²**|
|madeira lisa|**0,15–0,25 m/s²**|
|concreto|**0,30–0,45 m/s²**|
|terra compactada|**0,6–1,0 m/s²**|
|grama curta|**1,2–1,8 m/s²**|
|grama alta|**2–3 m/s²**|

**Tudo aqui é APROXIMAÇÃO PARA JOGO.**

Faça a bola parar totalmente quando:

\[ v<0.05-0.1\,m/s \]

para evitar jitter.

---

# 15. Aerodinâmica: arrasto

Aqui os dados são muito melhores.

A revisão de aerodinâmica de baseball mostra um comportamento aproximadamente assim:

- até cerca de **20 m/s**:

\[ C_D\approx0.5 \]

- entre aproximadamente **20 e 50 m/s**, ocorre queda;
- em velocidades altas:

\[ C_D\approx0.3 \] :chatgpt-content-reference{index="14"} A NASA também usa uma baseball de ~2,9 in e mostra que a 100 mph: \[ Re\approx2.2\times10^5 \]

e um \(C_D\) típico da baseball na região de aproximadamente **0,3**, devido à rugosidade/costuras perturbarem a camada limite. [NASA](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-on-a-baseball/?utm_source=chatgpt.com)

---

# 16. Relação com Reynolds

Use:

\[ Re=\frac{\rho vD}{\mu} \]

Para:

- \(D\approx0.0728\,m\);
- \(\rho=1.225\,kg/m^3\);
- \(\mu\approx1.81\times10^{-5}\,Pa\,s\);

temos aproximadamente:

\[ \boxed{Re\approx4927\,v} \]

com \(v\) em m/s.

Então:

|velocidade|Reynolds aproximado|
|---|---|
|10 m/s|\(4.9\times10^4\)|
|20 m/s|\(9.9\times10^4\)|
|30 m/s|\(1.48\times10^5\)|
|40 m/s|\(1.97\times10^5\)|
|45 m/s|\(2.22\times10^5\)|

---

# 17. Curva de CD para o jogo

Não precisa calcular Reynolds explicitamente se não quiser.

Uma LUT por velocidade já resolve:

|velocidade|\(C_D\)|
|---|---|
|0–10 m/s|0,50|
|15 m/s|0,50|
|20 m/s|0,47|
|25 m/s|0,41|
|30 m/s|0,36|
|40 m/s|0,34|
|≥50 m/s|0,33|

**APROXIMAÇÃO PARA JOGO baseada nos dados aerodinâmicos.**

Interpole linearmente.

A força:

\[ \mathbf F_D= -\frac12 \rho C_D A |\mathbf v_r|\mathbf v_r \]

onde:

\[ A=\pi R^2 \]

Para \(R=0.0364\,m\):

\[ \boxed{A=0.004162\,m^2} \]

e \(\mathbf v_r\) é a velocidade em relação ao ar, portanto:

\[ \mathbf v_r=\mathbf v-\mathbf v_{\rm vento} \]

Isso já permite vento naturalmente.

---

# 18. Magnus — rotação realmente deve curvar a baseball

Nathan fez justamente o experimento que interessa.

Amostra:

> **official Major League baseball**, SKU não informado.

Características:

- \(m=0.145\) kg;
- \(R=36.4\) mm;
- 22 lançamentos;
- orientação two-seam;
- 50–110 mph;
- 1500–4500 rpm;
- \(Re=1.1\times10^5\) a \(2.4\times10^5\);
- spin parameter:

\[ S=\frac{R\omega}{v} \]

entre:

\[ 0.090-0.595. \] :chatgpt-content-reference{index="16"} Nathan verificou que, para a região mais relevante ao baseball: \[ S\approx0.15-0.25 \]

o \(C_L\) não depende fortemente da velocidade entre 50 e 110 mph. [ResearchGate](https://www.researchgate.net/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball)

Isso é ótimo para videogame.

---

# 19. Modelo simples de Magnus

Uma parametrização prática baseada nos dados experimentais é:

\[ C_L= \frac{1} {2.32+0.4/S} \]

onde:

\[ S=\frac{R|\omega_\perp|}{v} \]

A forma também pode ser escrita como:

\[ C_L= \frac{S}{0.4+2.32S}. \]

Cross mostra que essa expressão fornece, por exemplo, para:

- 90 mph;
- 2000 rpm;
- \(R=37\) mm;

aproximadamente:

\[ \boxed{C_L=0.23}. \] :chatgpt-content-reference{index="18"} Alguns exemplos: | \(S\) | \(C_L\) aprox. | |---:|---:| | 0 | 0 | | 0,05 | 0,097 | | 0,10 | 0,158 | | 0,15 | 0,200 | | 0,20 | 0,231 | | 0,30 | 0,274 | | 0,50 | 0,321 | Para jogo eu limitaria: \[ 0\le C_L\le0.35 \]

---

# 20. Direção do Magnus

A força deve ficar na direção:

\[ \boldsymbol{\omega}\times\mathbf v \]

ou o sinal inverso conforme a convenção dos eixos do engine.

Magnitude:

\[ F_M= \frac12\rho A C_L v^2 \]

Portanto:

\[ \mathbf F_M= \frac12\rho A C_L v^2 \frac{\boldsymbol{\omega}\times\mathbf v} {|\boldsymbol{\omega}\times\mathbf v|} \]

Só use a componente da rotação perpendicular ao movimento:

\[ \omega_\perp \]

porque **gyrospin**, paralelo à velocidade, praticamente não produz Magnus clássico.

---

# 21. Isso faz diferença perceptível?

Muito.

O artigo de Nathan calcula, para uma trajetória de 55 ft:

|velocidade|spin|\(S\)|desvio calculado|
|---|---|---|---|
|75 mph|1000 rpm|0,11|**16 in**|
|75 mph|1800 rpm|0,20|**21 in**|
|90 mph|1000 rpm|0,09|**14 in**|
|90 mph|1800 rpm|0,17|**19 in**|

Ou seja: em aproximadamente 16,8 m de voo, estamos falando de dezenas de centímetros.

Então Magnus definitivamente vale a pena implementar.

---

# 22. Costuras: vale a pena?

Para um jogo comum: **não individualmente**.

Mas elas alteram o arrasto de maneira mensurável.

Kensrud et al. lançaram baseballs com diferentes seam heights e encontraram aproximadamente:

### Low seam

\[ C_D=0.34\pm0.01 \]

distância média:

\[ 116.8\pm2.62\,m \]

### Medium seam

\[ C_D=0.39\pm0.02 \]

distância:

\[ 110.2\pm2.23\,m \]

### High seam

\[ C_D=0.42\pm0.02 \]

distância:

\[ 107.7\pm3.43\,m \] :chatgpt-content-reference{index="20"} Isso é grande o suficiente para alterar a trajetória de uma bola longa. ### Mas… Essas amostras não equivalem necessariamente à ROMLB atual. Então eu faria simplesmente: ```text baseball_aero_profile: low_seam: Cd multiplier ≈ 0.9 normal: Cd multiplier = 1.0 high_seam: Cd multiplier ≈ 1.1 ``` e só criaria esse recurso se o jogador puder escolher diferentes tipos de baseball. --- # 23. Two-seam versus four-seam O estudo mais recente de Lyu et al. mostra que drag e lift também dependem do eixo/orientação de spin. Um resultado interessante: - em baixa rotação, o lift da configuração **four-seam** era aproximadamente **três vezes maior** que o two-seam; - em rotação mais alta, ambas passam a crescer de modo mais semelhante; - o drag também muda com spin. :chatgpt-content-reference{index="21"} Isso já entra numa segunda camada de fidelidade. Para um Besiege-like eu **não começaria implementando isso**. Primeiro faça: \[ C_L=f(S) \]

independentemente da seam orientation.

Mais tarde você pode adicionar `seamFactor`.

---

# 24. Knuckleball / pouco spin

As costuras ficam especialmente perceptíveis quando a bola gira muito pouco.

A revisão aerodinâmica mostra que a orientação das costuras pode produzir forças não estacionárias e grandes variações para bolas quase sem rotação; a configuração four-seam chega a apresentar variações aerodinâmicas maiores que two-seam. [ResearchGate](https://www.researchgate.net/publication/330696053_On_the_Aerodynamic_Forces_on_a_Baseball_With_Applications?utm_source=chatgpt.com)

Para jogo, em vez de simular cada stitch, faça:

```
if spinRPM < 300:
    aplicar pequena força lateral oscilatória
```

Por exemplo:

\[ C_{\rm seam}\approx0.02-0.06 \]

com uma direção que varia lentamente.

Isso é **APROXIMAÇÃO PARA JOGO**, não coeficiente medido universal.

Acima de aproximadamente 500–700 rpm eu desligaria esse efeito.

---

# 25. Spin decay durante o voo

Aqui tem uma boa notícia para simplificar.

A revisão da literatura observa que modelos de baseball normalmente podem tratar \(\omega\) como constante porque os torques aerodinâmicos são pequenos. [ResearchGate](https://www.researchgate.net/publication/330696053_On_the_Aerodynamic_Forces_on_a_Baseball_With_Applications?utm_source=chatgpt.com)

Então:

### Para pitch de ~0,4–0,6 s

Ignore spin decay.

### Para fly ball de vários segundos

Ainda é possível ignorá-lo sem destruir a sensação do jogo.

Se quiser um detalhe opcional:

\[ \omega(t)=\omega_0e^{-t/\tau} \]

com um \(\tau\) muito grande, algo como:

\[ 20-30\,s \]

mas eu classificaria esse número como **APROXIMAÇÃO PARA JOGO**, não medição robusta da ROMLB.

Minha escolha inicial seria simplesmente:

\[ \boxed{\omega(t)=\omega_0} \]

durante voo livre.

---

# 26. Tabela compacta para implementação

Esta é a tabela que eu realmente colocaria no documento de design do jogo.

|Parâmetro|Valor/faixa|Unidade|Condição|Fonte/classificação|
|---|---|---|---|---|
|Massa|**0,145**|kg|baseball MLB de referência|**DADO MEDIDO**, official MLB, SKU não identificado [ResearchGate](https://www.researchgate.net/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball)|
|Raio|**0,0364**|m|mesma amostra|**DADO MEDIDO** [ResearchGate](https://www.researchgate.net/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball)|
|Momento de inércia|**7,68×10⁻⁵**|kg·m²|esfera homogênea|**APROX. JOGO**, \(0.4mR²\)|
|COR baixa velocidade|**0,60**|—|superfície rígida; poucos m/s|**APROX. JOGO** baseada em baseballs reais|
|COR média velocidade|**0,55–0,57**|—|~20–27 m/s|**MEDIDO + APROX.**; 0,546–0,577 @ 26,8 m/s [Paperzz](https://paperzz.com/doc/9194412/bats-and-balls---school-of-physics?utm_source=chatgpt.com)|
|COR alta velocidade|**0,48–0,50**|—|~40–45 m/s|**MEDIDO/APROX.**, placa rígida de alumínio [Scribd](https://ru.scribd.com/document/625735886/Rod-Cross-Auth-Physics-of-Baseball-Softball-Springer-Verlag-New-York-2011?utm_source=chatgpt.com)|
|Rigidez quase estática|**1,94–3,31×10⁵**|N/m|compressão lenta|**DADO MEDIDO**, baseballs tradicionais [Ndl](https://ndl.ethernet.edu.et/bitstream/123456789/37536/1/Rod_Cross.pdf?utm_source=chatgpt.com)|
|Rigidez dinâmica|**~1–2,1×10⁶**|N/m|impacto rápido|**DERIVADO/APROX.** [Scribd](https://ru.scribd.com/document/625735886/Rod-Cross-Auth-Physics-of-Baseball-Softball-Springer-Verlag-New-York-2011?utm_source=chatgpt.com)|
|Perda energia normal|**64–77%**|—|COR 0,60→0,48|**DERIVADO**, \(1-e²\)|
|Tempo de contato|**~1–1,5**|ms|impacto duro|ordem experimental/modelada [People Math Wisc](https://people.math.wisc.edu/~spagnolie/COMAP/solns/2010mcmsolutions.pdf?utm_source=chatgpt.com)|
|Força máxima|**21–31**|kN|~40,2 m/s, placa alumínio|**DADO MEDIDO** [Paperzz](https://paperzz.com/doc/9194412/bats-and-balls---school-of-physics?utm_source=chatgpt.com)|
|Deformação máxima|**~10–13**|mm|~40 m/s|**ESTIMADA**, não diretamente medida [Scribd](https://ru.scribd.com/document/625735886/Rod-Cross-Auth-Physics-of-Baseball-Softball-Springer-Verlag-New-York-2011?utm_source=chatgpt.com)|
|Atrito estático|**0,45–0,60**|—|depende da superfície|**APROX. JOGO**|
|Atrito cinético|**0,30–0,45**|—|depende da superfície|**APROX. JOGO**|
|Resistência ao rolamento|**0,15–3,0**|m/s²|hard floor→grama|**APROX. JOGO**|
|\(C_D\)|**0,50→0,33**|—|~10→50 m/s|**DADO LITERATURA + curva jogo** [DOI](https://doi.org/10.3389%2Ffams.2018.00066?utm_source=chatgpt.com)|
|\(C_L\) / Magnus|\(C_L=S/(0.4+2.32S)\)|—|\(S=R\omega_\perp/v\)|**modelo baseado em dados experimentais** [Ndl](https://ndl.ethernet.edu.et/bitstream/123456789/37536/1/Rod_Cross.pdf?utm_source=chatgpt.com)|
|\(C_L\) típico|**~0,15–0,30**|—|baseball pitch/hit|**experimental/modelado** [ResearchGate](https://www.researchgate.net/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball?utm_source=chatgpt.com)|
|Spin|1500–4500 testado|rpm|experimento MLB|**DADO MEDIDO** [ResearchGate](https://www.researchgate.net/publication/259103270_The_effect_of_spin_on_the_flight_of_a_baseball)|
|Spin transfer|até **~40% acima** de rigid rolling|—|baseball–bat oblíquo|**DADO MEDIDO** [AIP Publishing](https://pubs.aip.org/aapt/ajp/article-abstract/85/7/503/1039685/Oblique-collisions-of-baseballs-and-softballs-with?redirectedFrom=fulltext&utm_source=chatgpt.com)|
|Spin decay|desprezível em voos curtos|—|voo livre|**simplificação suportada pela literatura** [ResearchGate](https://www.researchgate.net/publication/330696053_On_the_Aerodynamic_Forces_on_a_Baseball_With_Applications?utm_source=chatgpt.com)|

---

# 27. Modelo simplificado que eu usaria no jogo

## 1. Gravidade

Sem segredo:

\[ \mathbf a_g=(0,-9.81,0)\ m/s^2 \]

Não altere gravidade especificamente para a baseball.

---

## 2. Arrasto

Implemente:

\[ \mathbf F_D= -\frac12\rho A C_D(v) |\mathbf v_r|\mathbf v_r \]

com:

\[ A=0.004162\,m^2 \]

e esta LUT:

```
speed m/s     Cd
0–15          0.50
20            0.47
25            0.41
30            0.36
40            0.34
50+           0.33
```

Interpolação linear.

Esse detalhe vale **muito mais** do que simular fibras ou camadas internas.

---

## 3. Magnus

Calcule:

\[ S=\frac{R|\omega_\perp|}{|\mathbf v_r|} \]

depois:

\[ C_L= \frac{S}{0.4+2.32S} \]

e limite:

\[ C_L\le0.35. \]

Força:

\[ F_M=\frac12\rho A C_Lv^2. \]

Direção:

\[ \hat{\mathbf F}_M \propto \boldsymbol{\omega}\times\mathbf v. \]

Esse é provavelmente o **segundo recurso aerodinâmico mais importante**, atrás do drag.

---

## 4. Quique dependente da velocidade

```
vn <= 5     e = .60
10          e = .59
20          e = .57
27          e = .56
35          e = .52
40          e = .50
45          e = .48
50+         e = .47
```

Não use um restitution fixo.

---

## 5. Atrito em colisão

Comece com:

```
wood:
    static  = 0.50
    kinetic = 0.35

metal:
    static  = 0.45
    kinetic = 0.30

concrete:
    static  = 0.60
    kinetic = 0.45

dirt:
    static  = 0.55
    kinetic = 0.40

grass:
    static  = 0.45
    kinetic = 0.35
```

Esses são **gameplay coefficients**, não medições ROMLB.

---

## 6. Spin em impacto oblíquo

Use o próprio impulso tangencial:

\[ \Delta\boldsymbol{\omega} = I^{-1} (\mathbf r\times\mathbf J_t) \]

com:

\[ |J_t|\le\mu J_n. \]

Isso já resolve quase tudo.

Somente para taco você pode criar:

```
batSpinGrip = 1.2–1.4
```

em contatos que atinjam o regime de aderência.

---

## 7. Rolamento

Em vez de um modelo deformável:

```
metal      0.15 m/s²
wood       0.20
concrete   0.35
dirt       0.8
shortGrass 1.5
tallGrass  2.5
```

aplicados no sentido oposto ao movimento.

Quando:

```
speed < 0.08 m/s
```

coloque a bola em repouso.

---

## 8. Amortecimento/deformação

Para a física:

**use COR, não duplique a dissipação.**

Para o visual:

```
compression ≈
1 mm @ 5 m/s
3 mm @ 15 m/s
6 mm @ 27 m/s
12 mm @ 40 m/s
```

com máximo:

```
~14 mm
```

e recuperação em aproximadamente 1–2 ms fisicamente, mas você pode estender o efeito visual para **1–2 frames** para que o jogador consiga enxergar.

---

# O que vale e o que não vale implementar

Para uma primeira versão eu faria, nesta ordem:

**Essencial:** massa/raio → CCD → COR dependente da velocidade → atrito com geração de spin → drag variável → Magnus → rolling damping.

**Depois:** diferenças de material do chão → vento → seam/knuckleball → diferenças entre modelos de baseball.

**Eu não gastaria CPU** simulando deformação física do núcleo, fios ou couro.

O resultado interessante é que uma baseball convincente pode ser representada por um corpo rígido esférico com cerca de **145 g**, mais somente umas poucas funções não lineares. O que faz ela “parecer baseball” não é a estrutura interna explícita: é principalmente a combinação de **COR caindo com a velocidade + colisão extremamente curta + spin gerado por atrito + \(C_D(v)\) + Magnus**.

**Minha dica:** se você estiver construindo isso de verdade, o melhor próximo passo é transformar esses dados em uma **especificação pronta para código**, com funções `getRestitution(v)`, `getDragCoefficient(v)`, `getLiftCoefficient(v, spin)`, `resolveObliqueImpact()` e `applyRollingResistance(surface)`. Isso te daria praticamente o “BaseballPhysicsMaterial” completo para Unity, Godot ou uma engine própria.