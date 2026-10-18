> [!NOTE]
> Localize dados experimentais e técnicos de bolas de vôlei indoor reais que sejam suficientes para criar uma simulação física convincente em um jogo indie estilo Besiege.
> 
> O objetivo NÃO é reproduzir cientificamente todas as camadas internas da bola, mas obter parâmetros úteis para simular lançamento, saque, ataque, queda, quique, colisões, contato com objetos/personagens, rotação e voo em ambientes fechados ou abertos.
> 
> Priorize bolas comerciais bem identificadas, especialmente modelos oficiais da Mikasa, Molten e outros fabricantes relevantes. Mantenha gerações e modelos separados.
> 
> Não utilize dados de bolas de vôlei de praia como equivalentes às bolas indoor.
> 
> Extraia principalmente:
> 
> - massa;
>     
> - diâmetro ou circunferência;
>     
> - momento de inércia, se medido ou calculável;
>     
> - pressão interna recomendada e pressão utilizada nos experimentos;
>     
> - influência da pressão interna no quique e na rigidez;
>     
> - perda de pressão, se houver dados relevantes;
>     
> - coeficiente de restituição (COR) ou relação entre velocidade incidente e velocidade de rebote;
>     
> - COR em diferentes velocidades e pressões, quando disponível;
>     
> - deformação máxima durante impacto;
>     
> - rigidez efetiva ou curva força–deformação;
>     
> - perda de energia/histerese suficiente para representar amortecimento;
>     
> - força máxima e duração aproximada do contato;
>     
> - coeficiente de atrito da bola contra pisos esportivos relevantes;
>     
> - coeficiente de atrito mão–bola, quando disponível;
>     
> - comportamento de impactos oblíquos;
>     
> - geração e alteração de spin após impactos;
>     
> - resistência ao rolamento, somente quando houver dados úteis;
>     
> - coeficiente de arrasto aerodinâmico CD em função da velocidade ou Reynolds;
>     
> - coeficiente de sustentação CL ou dados úteis para efeito Magnus;
>     
> - relação entre rotação e força lateral;
>     
> - redução da rotação durante o voo, se publicada;
>     
> - influência do painelamento, textura e costuras na aerodinâmica;
>     
> - dados experimentais sobre float serve e trajetórias com pouca rotação.
>     
> 
> Para contato mão–bola, procure apenas dados úteis para uma simulação de jogo, como:
> 
> - velocidade da bola antes e depois do contato;
>     
> - duração do contato;
>     
> - força ou impulso;
>     
> - deformação aproximada;
>     
> - geração de spin.
>     
> 
> Não é necessário modelar individualmente pele, espuma, bladder, adesivos ou outras camadas internas, a menos que esses dados sejam necessários para determinar a rigidez, amortecimento ou resposta global da bola.
> 
> Para aerodinâmica, dê atenção especial a:
> 
> - arrasto em diferentes velocidades;
>     
> - efeito Magnus;
>     
> - comportamento com baixa rotação;
>     
> - float serve;
>     
> - forças laterais não estacionárias;
>     
> - influência da orientação dos painéis;
>     
> - influência da textura e das costuras.
>     
> 
> Quando houver medições de trajetória de saques, extraia:
> 
> - velocidade inicial;
>     
> - spin/rpm;
>     
> - desvio lateral;
>     
> - queda vertical;
>     
> - oscilações da trajetória;
>     
> - relação entre trajetória e orientação da bola.
>     
> 
> No final, produza uma tabela compacta para uso em um motor de física:
> 


> |Parâmetro|Valor/faixa|Unidade|Condição|Fonte|
> |---|---|---|---|---|
> |Massa||kg|||
> |Raio||m|||
> |Momento de inércia||kg·m²|||
> |Pressão interna||kPa/bar|||
> |COR baixa velocidade|||||
> |COR média velocidade|||||
> |COR alta velocidade|||||
> |Rigidez efetiva||N/m|pressão||
> |Amortecimento/perda de energia|||||
> |Tempo de contato||ms|||
> |Atrito mão–bola|||condição||
> |Atrito bola–piso|||superfície||
> |Resistência ao rolamento|||superfície||
> |CD|||velocidade/Re||
> |CL / Magnus|||spin/Re||
> |Spin decay|||||
> |Float serve / força lateral|||velocidade/spin||
> 
> Depois dos dados científicos, proponha um **modelo simplificado para videogame**, indicando quais propriedades realmente precisam entrar na simulação em tempo real.
> 
> Dê valores, curvas ou aproximações para:
> 
> 1. gravidade e movimento balístico;
>     
> 2. arrasto do ar;
>     
> 3. efeito Magnus;
>     
> 4. comportamento de float serve em baixa rotação;
>     
> 5. quique dependente da velocidade e da pressão interna;
>     
> 6. deformação/amortecimento durante colisões;
>     
> 7. atrito;
>     
> 8. transferência de spin em impactos;
>     
> 9. rolamento e desaceleração no chão.
>     
> 
> Quando uma propriedade variar significativamente com velocidade, pressão ou spin, não forneça somente uma constante. Sugira uma tabela pequena, curva simplificada ou função apropriada para implementação em tempo real.
> 
> Separe claramente:
> 
> - **DADO MEDIDO** — resultado experimental;
>     
> - **REGULAMENTAR/FABRICANTE** — especificação oficial;
>     
> - **DERIVADO** — calculado a partir dos dados disponíveis;
>     
> - **APROXIMAÇÃO PARA JOGO** — valor simplificado recomendado para o motor de física.
>     
> 
> Não trate:
> 
> - COR como constante independente da pressão;
>     
> - rigidez como independente da pressão interna;
>     
> - float serve como ausência absoluta de rotação;
>     
> - coeficientes aerodinâmicos de uma Mikasa como automaticamente válidos para uma Molten;
>     
> - gerações diferentes da mesma bola como fisicamente idênticas.
>     
> 
> Priorize uma simulação perceptualmente convincente, estável e computacionalmente barata em vez de uma reprodução científica completa da estrutura interna da bola.




Sim. Para um jogo estilo **Besiege**, já existe informação suficiente para uma bola indoor bastante convincente sem simular bladder, nylon, espuma e cobertura como corpos separados.

A abordagem que faz mais sentido é combinar três coisas: **geometria/pressão real da bola**, **colisão global calibrada pelo comportamento FIVB e pelos estudos mecânicos**, e **aerodinâmica específica da geração comercial**. A maior quantidade de dados úteis existe para **Mikasa V200W, Mikasa MVA200 e Molten V5M5000**. A V300W tem especificação boa, mas muito menos caracterização experimental.

Vou usar estas etiquetas:

**MEDIDO** = ensaio experimental; **REG/FAB** = regulamento ou fabricante; **DERIVADO** = calculado a partir de dados publicados; **JOGO** = aproximação que estou propondo para o motor.

---

# 1. As bolas que valem a pena modelar

|Bola|Geração|Massa / tamanho|Pressão|Evidência física útil|
|---|---|---|---|---|
|**Mikasa V200W**|lançada 2018, geração Tóquio|260–280 g; 65–67 cm|fabricante: 0,300 kgf/cm²|excelente aero; float; orientação dos painéis; forças laterais|
|**Mikasa MVA200**|2008, Pequim–Rio|260–280 g; 65–67 cm|padrão FIVB|aero; float; impacto em force plate; COR comparativo|
|**Molten V5M5000**|2008, FLISTATEC|260–280 g; 65–67 cm|4,26–4,63 psi|excelente aero; float; velocidade real de saque/ataque|
|**Mikasa V300W**|geração ~2019|260–280 g; 65–67 cm|fabricante: 0,300 kgf/cm²|alguma aero; poucos dados quantitativos publicados|

A Mikasa dá para V200W e V300W exatamente **65–67 cm, 260–280 g e pressão recomendada de 0,300 kgf/cm²**. A V200W utiliza superfície texturizada/dimple; a V300W usa Single Dimple. [Mikasa Sports](https://mikasasports.co.jp/sports/v200w/?utm_source=chatgpt.com)

A Molten especifica para V5M5000 **650–670 mm, 260–280 g, 4,26–4,63 psi, PU/microfibra e bladder butílico**. [Molten](https://www.molten.com.br/bola-de-volei-molten-v5m5000-volleyball-fivb-approved-com-flistatec-1?utm_source=chatgpt.com)

Para o videogame eu escolheria:

\[ m=0,270\ {\rm kg} \]

e

\[ R \approx \frac{0,66}{2\pi}=0,1050\ {\rm m}. \]

Isso representa muito bem uma bola tamanho 5 nominal.

---

# 2. Momento de inércia

Não encontrei momento de inércia medido de V200W, MVA200 ou V5M5000.

Como a maior parte da massa está concentrada perto da periferia, uma **casca esférica fina** é uma aproximação muito melhor que uma esfera sólida.

### DERIVADO / JOGO

\[ I=\frac23mR^2 \]

com \(m=0,270\) kg e \(R=0,1050\) m:

\[ \boxed{I\approx1,99\times10^{-3}\ {\rm kg\,m^2}} \]

Eu usaria:

\[ \boxed{I=0,0019\text{–}0,0020\ {\rm kg\,m^2}} \]

nos três modelos.

Não é uma medição da bola real; é uma simplificação física bastante razoável para gameplay.

---

# 3. Pressão e quique

O protocolo de homologação indoor FIVB é extremamente útil para calibrar o motor.

Ele exige:

- pressão: **0,300–0,325 kgf/cm²** ≈ **29,4–31,9 kPa**;
- queda de **1 m**;
- força registrada na Kistler Force Plate: **387,5–402,5 N**;
- rebote: **60–66 cm**;
- temperatura: **20–25 °C**;
- perda máxima de pressão: **10% em 72 h**;
- ensaio de durabilidade: mínimo **10.000 impactos a 50 ±2 km/h**. [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)

Isso é **REGULAMENTAR**, não significa que todas as bolas tenham exatamente 395 N.

## COR derivado da homologação FIVB

Para queda vertical:

\[ e\simeq\sqrt{\frac{h_{\rm rebound}}{h_{\rm drop}}}. \]

Então:

\[ e_{\min}=\sqrt{0,60}=0,775 \]\[ e_{\max}=\sqrt{0,66}=0,812. \]

Portanto:

\[ \boxed{e\simeq0,78\text{–}0,81} \]

para uma queda de aproximadamente 1 m nas condições do ensaio FIVB.

A velocidade imediatamente antes do impacto é aproximadamente:

\[ v=\sqrt{2gh}=4,43\ {\rm m/s}. \]

Isso fornece um excelente ponto de calibração para o jogo:

> **COR ≈ 0,79 a aproximadamente 4,4 m/s e aproximadamente 31 kPa.**

É **DERIVADO**, não um COR medido diretamente.

---

# 4. COR realmente depende de pressão e velocidade

Schneider et al. fizeram exatamente o tipo de estudo necessário para um motor físico:

- drop test;
- detecção dos impactos por microfone a **44,1 kHz**;
- compressão até **50 mm**;
- aquisição da compressão a **12,5 kHz**;
- diferentes modelos;
- diferentes pressões manométricas;
- diferentes velocidades incidentes.

Eles encontraram influência significativa de:

**modelo + pressão + velocidade incidente**

sobre o COR, além de diferenças significativas em **rigidez e histerese**. [Sage Journals](https://journals.sagepub.com/doi/10.1177/1754337118823996?utm_source=chatgpt.com)

Infelizmente, o texto público acessível não preserva a identificação de cada bola de forma segura o bastante para dizer:

> “V200W possui COR X a 10 m/s”.

Então isso serve para definir **a forma do modelo**, não valores específicos de uma Mikasa.

---

# 5. Efeito quantitativo da pressão

Bjelica e Gardašević fizeram um experimento com uma bola indoor tamanho adulto:

- massa: **0,270 kg**;
- raio: **0,105 m**;
- queda de 9 m;
- câmera JVC a **50 fps**;
- quatro níveis de pressão.

A bola comercial não é identificada pelo modelo, então esses números **não pertencem à V200W ou V5M5000**.

Os coeficientes médios de “repulsion” publicados foram:

|pressão|coeficiente médio|
|---|---|
|0,320|0,72|
|0,304|0,69|
|0,289|0,67|
|0,275|0,64|

O valor absoluto não deve ser confundido sem cuidado com o COR clássico de um único impacto, porque o método do artigo utiliza uma sequência de rebotes.

Mas a **sensibilidade à pressão** é muito útil.

Normalizando pelo caso 0,320, uma aproximação simples para o jogo é:

\[ f_p\approx1+0,77\left(\frac{p}{p_{\rm ref}}-1\right) \]

com

\[ p_{\rm ref}=31\text{–}32\ {\rm kPa}. \]

Assim:

\[ e(v,p)=e_{\rm base}(v)\,f_p. \]

Isso reproduz qualitativamente a observação experimental de que reduzir a pressão reduz o rebote.

---

# 6. Curva de COR recomendada para o jogo

Não existe uma curva publicada completa \(e(v,p)\) para V200W.

Então eu usaria esta curva **JOGO**, ancorada pelo ensaio FIVB em aproximadamente 4,4 m/s e pela evidência experimental de que COR cai/varia com velocidade e pressão:

|velocidade normal de impacto|COR base a ~31 kPa|
|---|---|
|1 m/s|**0,84**|
|4,4 m/s|**0,79**|
|10 m/s|**0,74**|
|20 m/s|**0,68**|
|30 m/s|**0,64**|

Interpole linearmente ou com cubic spline.

Depois aplique:

\[ e(v,p)= \operatorname{clamp} \left[ e_{\rm base}(v) \left( 1+0,77\left(\frac p{31}-1\right) \right), 0,45,0,90 \right] \]

onde \(p\) está em kPa.

Isso evita o erro clássico de colocar `restitution = 0.8` para tudo.

---

# 7. Rigidez, deformação e amortecimento

A FIVB fornece ~395 N no impacto de queda de 1 m, mas não fornece a deformação máxima. O estudo de Schneider comprimiu bolas até **50 mm**, demonstrando comportamento global mensurável, rigidez e histerese, mas os números model-specific completos não estão disponíveis publicamente. [Sage Journals](https://journals.sagepub.com/doi/10.1177/1754337118823996?utm_source=chatgpt.com)

Para um jogo, eu não modelaria parede pneumática de verdade.

Usaria uma mola não linear:

\[ \boxed{ F_n=k_1x+k_3x^3 } \]

com, como ponto inicial:

\[ k_1=20\,000\ {\rm N/m} \]\[ k_3=3,0\times10^7\ {\rm N/m^3}. \]

### JOGO

Isso dá aproximadamente:

|compressão|força|
|---|---|
|5 mm|104 N|
|10 mm|230 N|
|15 mm|401 N|
|20 mm|640 N|

O ponto de 15 mm / ~400 N foi escolhido para ficar coerente com o alvo de impacto FIVB — **a deformação de 15 mm em si não foi medida pela FIVB**.

Faça a rigidez aumentar com a pressão:

\[ F(x,p)= \left[ 0,4+0,6\frac{p}{31} \right] \left(k_1x+k_3x^3\right). \]

Assim uma bola murcha fica perceptivelmente mais macia sem virar uma almofada.

---

# 8. Tempo de contato

A partir da queda FIVB:

- \(m≈0,27\) kg;
- \(v_i≈4,43\) m/s;
- \(e≈0,78–0,81\);

o impulso normal fica por volta de:

\[ J\approx2,12\text{–}2,17\ {\rm N\,s}. \]

Com força de pico próxima de 395 N, uma aproximação de pulso triangular ou meio-seno fornece contato da ordem de:

\[ \boxed{t_c\approx8,5\text{–}11\ {\rm ms}} \]

para esse impacto.

**DERIVADO**, não medido diretamente.

Para game physics eu usaria aproximadamente:

\[ \boxed{10\ {\rm ms}} \]

como referência de colisão rígida bola–piso.

---

# 9. Amortecimento

Se seu motor implementar contato mola-amortecedor:

\[ F=kx+c\dot x \]

você pode calcular \(c\) a partir do COR desejado.

Para um sistema linear:

\[ \zeta= \frac{-\ln e} {\sqrt{\pi^2+(\ln e)^2}} \]

e

\[ c=2\zeta\sqrt{k\,m_{\rm eff}}. \]

Com:

\[ k=30\,000\ {\rm N/m},\qquad m=0,27\,{\rm kg} \]

resulta aproximadamente:

|COR|\(c\)|
|---|---|
|0,84|10 N·s/m|
|0,79|13,5 N·s/m|
|0,74|17,2 N·s/m|
|0,68|21,9 N·s/m|
|0,64|25,3 N·s/m|

Isso é muito mais interessante do que um damping fixo.

Se estiver usando PhysX/Jolt/Bullet e não quiser contato deformável real, eu usaria simplesmente **COR variável + squash visual**, que é muito mais barato e estável.

---

# 10. Impacto específico da MVA200

Ho et al. ensaiaram explicitamente a **Mikasa MVA200**.

Usaram:

- MVA200 de **270 ±10 g**;
- máquina de saque;
- lançamento vertical para baixo de **3 m**;
- force plate;
- radar.

Mediram:

- velocidade;
- contact time;
- força média;
- força máxima;
- impulso;
- momento inicial;
- impulso incidente;
- momento perdido.

A repetibilidade da MVA200 foi altíssima: **ICC = 0,998**. Mais importante, os autores verificaram que bolas com **mesmo tamanho, mesma massa e mesma pressão** ainda apresentavam resposta mecânica diferente por causa da construção. [Sage Journals](https://journals.sagepub.com/doi/10.1177/1754337115579607?utm_source=chatgpt.com)

Ou seja: para o seu jogo faz sentido deixar a MVA200/V200W/V5M5000 ter pequenos multiplicadores de colisão diferentes, mas **não existe base pública suficiente para eu atribuir números exatos às três**.

Outro estudo específico concluiu que a **MVA200 tinha COR significativamente menor que a antiga MVP200**. [NCL](https://tpl.ncl.edu.tw/NclService/JournalContentDetail?SysId=A13002956&directQuery=true&nestedSearch=false&orderField=score&orderType=desc&page=1&pageSize=1&q%5B0%5D.f=AU&q%5B0%5D.i=Chen%2C+Ming-wei&queryType=normal&utm_source=chatgpt.com)

Isso também confirma que gerações Mikasa não são intercambiáveis.

---

# 11. Contato mão–bola

Existe um estudo biomecânico interessante de spike, embora a bola comercial não seja identificada de forma suficiente para associá-la a V200W/Molten.

Foram encontrados:

- velocidade pós-contato: **13,4 ±2,4 m/s**;
- duração do contato: **16–27 ms**;
- força estimada da mão: **416 ±99 N**;
- faixa: **242–681 N**;
- componente ligada à rotação: **8–82 N**. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10499142/?utm_source=chatgpt.com)

Para uma simulação isso é ótimo.

Eu usaria:

\[ \boxed{t_{\rm hand}=15\text{–}25\ {\rm ms}} \]

e forças de pico da ordem de algumas centenas de newtons quando precisar explicitamente delas.

Mas, para gameplay, é melhor o golpe determinar um **impulso alvo**, em vez de integrar literalmente 400 N durante 20 ms.

---

# 12. Velocidades reais com Molten V5M5000

Um estudo de jogadores usou explicitamente a **Molten V5M5000**, medida por radar.

Resultados aproximadamente:

|ação|velocidade|
|---|---|
|ataque parado|79–82 km/h|
|ataque|81–85 km/h|
|saque|86–88 km/h|

A bola utilizada nos testes era exatamente V5M5000. [Semantic Scholar](https://pdfs.semanticscholar.org/9088/cc26832864f8c3384977a4e3167764c9e3c5.pdf)

Convertendo:

- 80 km/h ≈ **22,2 m/s**;
- 85 km/h ≈ **23,6 m/s**;
- 88 km/h ≈ **24,4 m/s**.

Para gameplay, portanto:

- toque/levantamento: ~3–10 m/s;
- manchete: ~5–15 m/s;
- saque float: ~15–20 m/s;
- ataque forte/topspin: ~20–30 m/s.

Os três primeiros intervalos são valores de design; o intervalo de ataque/saque é compatível com os estudos reais.

---

# 13. Aerodinâmica — aqui estão os melhores dados

Hong et al. fizeram um excelente experimento comparando exatamente:

**V200W × MVA200 × V5M5000.**

Condições:

- diâmetro adotado: **0,200 m**;
- massa: **0,269 ±0,002 kg**;
- pressão interna: **0,300 kgf/cm²**;
- vento: **7–35 m/s**;
- passo de 1 m/s;
- três medições por condição;
- duas orientações de painel;
- túnel fechado;
- turbulência ≤0,1%;
- força adquirida a **1000 Hz durante 10 s**;
- densidade do ar: **1,2 kg/m³**. [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)

A referência da pressão — absoluta ou manométrica — não é especificada no artigo; portanto não vou inventá-la.

---

# 14. Drag crisis de cada modelo

Os resultados no corpo do artigo são:

|bola|orientação|\(Re_{cr}\)|\(C_D\) próximo da transição|velocidade equivalente aproximada*|
|---|---|---|---|---|
|**V200W**|A|2,9×10⁵|0,17|~21,8 m/s|
|V200W|B|2,7×10⁵|0,15|~20,3 m/s|
|**MVA200**|A|2,7×10⁵|0,14|~20,3 m/s|
|MVA200|B|3,1×10⁵|0,13|~23,3 m/s|
|**V5M5000**|A|2,2×10⁵|0,16|~16,5 m/s|
|V5M5000|B|2,8×10⁵|0,14|~21,0 m/s|

* **DERIVADO**, usando \(D≈0,20\) m e viscosidade cinemática do ar próxima de \(1,5\times10^{-5}\rm\,m^2/s\).

Os \(Re\) e \(C_D\) são **MEDIDOS**. [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)

Isso é um achado importantíssimo para um jogo:

> **não use o mesmo \(C_D\) nas três bolas.**

A V5M5000, em particular, muda brutalmente dependendo da orientação no regime do float.

---

# 15. Uma curva \(C_D(v)\) barata para o jogo

A Figura 3 experimental mostra:

- regime subcrítico perto de **\(C_D≈0,48–0,52\)**;
- queda rápida durante a drag crisis;
- mínimo por volta de **0,13–0,17**;
- subida gradual novamente para algo perto de **0,18–0,21** em Reynolds maiores. [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)

Em vez de uma lookup table enorme, use:

\[ C_D(v)= C_{\min} +(0,50-C_{\min}) [1-\operatorname{smoothstep}(v_c-3,v_c+2,v)] \]

e depois uma pequena recuperação:

\[ C_D\mathrel{+}= 0,03\,\operatorname{smoothstep}(27,35,v). \]

Os parâmetros podem ser:

|modelo/orientação|\(v_c\)|\(C_{\min}\)|
|---|---|---|
|V200W A|21,8|0,17|
|V200W B|20,3|0,15|
|MVA200 A|20,3|0,14|
|MVA200 B|23,3|0,13|
|V5M5000 A|16,5|0,16|
|V5M5000 B|21,0|0,14|

**JOGO**, construído para aproximar os dados experimentais.

Você pode simplesmente interpolar entre A e B conforme a orientação atual da bola.

---

# 16. Força de arrasto

Use a equação padrão:

\[ \mathbf F_D= -\frac12\rho A C_D |\mathbf v_{\rm rel}|\mathbf v_{\rm rel}. \]

Com:

\[ A=\pi R^2\approx0,0346\ {\rm m^2}. \]

E sempre:

\[ \mathbf v_{\rm rel}= \mathbf v_{\rm bola}-\mathbf v_{\rm ar}. \]

Isso já faz vento funcionar automaticamente em ambiente aberto.

Indoor:

\[ \rho\approx1,20\ {\rm kg/m^3} \]

é exatamente o valor utilizado no experimento de Hong et al. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

---

# 17. Float serve: aqui dá para fazer algo bem legal

Hong et al. mantiveram as bolas estacionárias em vento de **15 m/s** durante 10 s e mediram forças verticais e laterais altamente irregulares.

### MEDIDO

|bola|orientação|lateral média ± SD|lift média ± SD|
|---|---|---|---|
|V200W|A|−0,06 ± **0,81 N**|−0,66 ± **0,92 N**|
|V200W|B|+0,27 ± **0,88 N**|−0,46 ± **0,73 N**|
|MVA200|A|−0,38 ± **0,73 N**|−0,77 ± **0,70 N**|
|MVA200|B|+0,21 ± **0,84 N**|−0,20 ± **0,86 N**|
|V5M5000|A|−0,48 ± **0,19 N**|−0,61 ± **0,26 N**|
|V5M5000|B|+0,35 ± **0,80 N**|+0,33 ± **0,66 N**|

Veja o caso da V5M5000:

- numa orientação: lateral SD **0,19 N**;
- noutra: **0,80 N**.

Isso é uma diferença de mais de **4×** só pela orientação.

É ouro para um simulador.

---

# 18. Como transformar isso em float barato

Não aplique “random force” completamente aleatória a cada frame. Vai parecer jitter de videogame.

Use ruído correlacionado no tempo, tipo **Ornstein–Uhlenbeck** ou Simplex/Perlin de baixa frequência.

Por exemplo:

\[ \mathbf F_{\rm float} =A(v,S,\theta)\,\mathbf n(t) \]

onde \(\mathbf n(t)\) muda suavemente.

### Amplitude

Na velocidade de referência:

\[ v_0=15\ {\rm m/s} \]

use os SD medidos acima.

Depois:

\[ A(v)=A_{15} \left(\frac{v}{15}\right)^2 W(Re) \]

onde \(W(Re)\) vale perto de 1 na zona de drag crisis e cai fora dela.

### Dependência da rotação

Defina:

\[ S=\frac{|\omega|R}{|\mathbf v|}. \]

Para gameplay:

- \(S<0,02\): float completo;
- \(0,02<S<0,08\): faça fade;
- \(S>0,08\): praticamente desligado.

Esses limites são **JOGO**, não medições experimentais.

Isso é importante porque float **não significa spin = 0**.

---

# 19. Evidência experimental de trajetória float

Asai et al. lançaram MVA200 e V5M5000 a cerca de:

\[ 15\ {\rm m/s} \]

com rotação descrita como **“almost nil”** — quase nula, não exatamente zero.

Foram:

- três orientações;
- dez lançamentos por orientação.

A V5M5000 apresentou dispersão aproximadamente:

- **0,91 m** longitudinal;
- **0,53 m** lateral.

A MVA200:

- **1,14 m** longitudinal;
- **0,71 m** lateral. [ResearchGate](https://www.researchgate.net/publication/245481346_Aerodynamics_of_a_New_Volleyball?utm_source=chatgpt.com)

Os autores explicitamente citam a pequena rotação residual como uma das possíveis fontes de dispersão.

Então não devemos registrar:

\[ \omega=0. \]

O correto é:

> baixa rotação, não quantificada.

---

# 20. Float real de atletas — MVA200

Reiser et al. fizeram algo ainda melhor: saques reais de atletas elite usando especificamente a **Mikasa MVA200 indoor**.

Foram analisados **92 float serves válidos**, com cinco câmeras a **100 Hz**.

Valores médios:

\[ v_0=17,79\pm0,99\ {\rm m/s} \]\[ \theta=9,87\pm2,25^\circ \]\[ h=2,56\pm0,07\ {\rm m}. \] :chatgpt-content-reference{index="16"} O efeito float observado chegou a aproximadamente: - **1,5 m** de erro/desvio vertical; - **1 m** horizontal, nos casos mais significativos. :chatgpt-content-reference{index="17"} Outra vez: a rotação **não foi medida**, portanto não deve ser codificada como zero. --- # 21. V200W × MVA200 × FLISTATEC: trajetória controlada Tamaru et al. testaram: - MVA200; - V200W; - Molten identificada como **FLISTATEC**. Importante: nesse estudo eu não transformaria automaticamente “FLISTATEC” em código V5M5000, embora a tecnologia esteja ligada a ele. No lançador: - altura: **3,0 m**; - velocidade: **60 ±1,5 km/h**; - ≈16,7 m/s; - ângulo: **5,5°**; - cinco lançamentos por orientação. Distância média de queda: | bola | distância média | |---|---:| | MVA200 | **6,8 m** | | V200W | **7,0 m** | | FLISTATEC | **7,5 m** | Além disso, mudar orientação de painel, válvula e logotipo alterou a trajetória. :chatgpt-content-reference{index="18"} Para FLISTATEC, só mudar a posição/orientação da válvula chegou a gerar **2–3 m de diferença de distância** em alguns testes. :chatgpt-content-reference{index="19"} Isso mostra que não é necessário inventar “vento mágico” para fazer float: a própria assimetria aerodinâmica da superfície consegue produzir diferenças grandes. --- # 22. Magnus e topspin Aqui existe uma limitação importante: **não encontrei uma curva moderna \(C_L(S)\) experimental específica para V200W, MVA200 ou V5M5000.** Existe, porém, um excelente estudo experimental indoor clássico de 1994 com uma **bola oficial olímpica**, mas o modelo comercial não é informado. Os autores mediram: - velocidade de spikes reais; - rotação; - Magnus em túnel de vento. Jogadores habilidosos produziram aproximadamente: \[ V=15\text{–}35\ {\rm m/s} \]

e

\[ n=3\text{–}8\ {\rm rev/s} \]

com média experimental de aproximadamente:

\[ V=19,85\pm1,89\ {\rm m/s} \]\[ n=5,79\pm1,08\ {\rm rev/s}. \] :chatgpt-content-reference{index="20"} O ajuste experimental de força Magnus foi: \[ \boxed{ F_M= 0,000041\,n^{0,8}V^{2,4} } \]

com:

- \(F_M\) em N;
- \(n\) em rev/s;
- \(V\) em m/s;

e:

\[ R^2=0,946. \]

O domínio validado é aproximadamente:

\[ n=3\text{–}8\ {\rm rev/s} \]\[ V=15\text{–}35\ {\rm m/s}. \] :chatgpt-content-reference{index="21"} Para um jogo indie, eu usaria **esse ajuste como modelo Magnus genérico**, deixando explícito que ele **não é um coeficiente medido da V200W**. --- # 23. Implementação vetorial do Magnus Converta: \[ n=\frac{|\omega|}{2\pi} \]

caso seu engine armazene rad/s.

Calcule:

\[ F_M=0,000041n^{0,8}V^{2,4}. \]

A direção é:

\[ \hat{\mathbf F}_M= \frac{\boldsymbol\omega\times\mathbf v} {|\boldsymbol\omega\times\mathbf v|}. \]

Então:

\[ \boxed{ \mathbf F_M=F_M\hat{\mathbf F}_M } \]

Isso automaticamente permite:

- topspin;
- backspin;
- sidespin;
- rotação inclinada.

Eu faria clamp ao intervalo experimental e extrapolaria suavemente fora dele.

---

# 24. Spin decay

Não encontrei uma curva experimental confiável de **spin decay da V200W/MVA200/V5M5000**.

Para gameplay:

### JOGO

\[ \omega(t)=\omega_0e^{-t/\tau} \]

com:

\[ \boxed{\tau=10\text{–}15\ {\rm s}} \]

é um começo sensato.

Como um voo típico dura menos de ~1 s, a rotação cai relativamente pouco.

Isso é proposital: não invente um freio aerodinâmico enorme só porque a bola está girando.

---

# 25. Atrito

Aqui temos uma lacuna séria.

Não localizei coeficientes experimentais model-specific para:

- V200W–mão seca;
- V200W–mão suada;
- V5M5000–mão;
- V200W–madeira;
- V5M5000–Taraflex;
- MVA200–PVC.

Mikasa declara que o tratamento da V200W reduz escorregamento com suor, mas isso é **FABRICANTE**, sem \(\mu\) publicado. [Mikasa Brasil](https://www.mikasa.com.br/produto/bola-oficial-de-voleibol-v200w-cev-amarelo-verde-mikasa/MK000119.html?utm_source=chatgpt.com)

Portanto qualquer valor de atrito abaixo é **JOGO**, não literatura:

|contato|\(\mu_s\)|\(\mu_k\)|
|---|---|---|
|mão seca–bola|**0,60**|**0,45**|
|mão úmida/suada–bola|**0,40**|**0,30**|
|bola–madeira|**0,35**|**0,25**|
|bola–Taraflex/PVC esportivo|**0,45**|**0,30**|
|bola–concreto áspero|**0,55**|**0,40**|

Eu trataria isso como parâmetros de tuning.

---

# 26. Impacto oblíquo e transferência de spin

Também não encontrei ensaio quantitativo suficientemente identificado por modelo.

Mas não precisa inventar uma fórmula arbitrária.

Use um solver de impulso tangencial.

No ponto de contato:

\[ \mathbf v_c= \mathbf v+ \boldsymbol\omega\times\mathbf r. \]

Separe a velocidade relativa em:

\[ v_n,\quad \mathbf v_t. \]

Impulso normal:

\[ J_n=-\frac{(1+e)v_n}{1/m_1+1/m_2}. \]

Depois calcule o impulso necessário para zerar o slip tangencial e limite por Coulomb:

\[ \boxed{|J_t|\le\mu J_n}. \]

Finalmente:

\[ \Delta\boldsymbol\omega= I^{-1} (\mathbf r\times\mathbf J_t). \]

Essa única rotina lhe dá naturalmente:

- rebound angle;
- slip;
- stick;
- geração de topspin;
- backspin;
- sidespin;
- perda/ganho de spin.

Para objetos e personagens isso funciona muito melhor que “adicionar rotação” manualmente.

---

# 27. Rolamento

Não encontrei resistência ao rolamento específica dessas bolas indoor.

Para o jogo, depois que:

\[ |v_n|<0,2\ {\rm m/s} \]

e a bola estiver em contato contínuo com o chão, aplique:

\[ F_{rr}=C_{rr}mg \]

contra o movimento.

### JOGO

Use aproximadamente:

- madeira: \(C_{rr}=0,015\);
- piso esportivo macio: \(C_{rr}=0,025\);
- piso áspero: \(C_{rr}=0,03\).

Isso equivale a desacelerações aproximadamente entre:

\[ 0,15\text{–}0,30\ {\rm m/s^2}. \]

Tuning puro, não medição de V200W.

---

# Tabela compacta para o motor

Uma configuração de **bola indoor FIVB moderna**, usando V200W como geometria de referência e mantendo perfis aerodinâmicos separados, ficaria assim:

|Parâmetro|Valor/faixa|Unidade|Condição|Fonte/classificação|
|---|---|---|---|---|
|Massa|**0,270**|kg|nominal|REG/FAB; FIVB 0,260–0,280 [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)|
|Raio|**0,1050**|m|C=0,66 m|DERIVADO|
|Momento de inércia|**0,00199**|kg·m²|casca fina|DERIVADO/JOGO|
|Pressão interna|**29,4–31,9**|kPa|homologação|REGULAMENTAR [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)|
|Pressão nominal jogo|**31**|kPa|bola normal|JOGO|
|COR baixa velocidade|**~0,84**|—|1 m/s, 31 kPa|JOGO|
|COR média|**0,775–0,812**|—|queda 1 m, vi≈4,43 m/s|DERIVADO de FIVB|
|COR alta|**~0,64–0,70**|—|20–30 m/s|JOGO; dependência de v experimentalmente comprovada [Sage Journals](https://journals.sagepub.com/doi/10.1177/1754337118823996?utm_source=chatgpt.com)|
|Rigidez efetiva|**~25–35 kN/m**|N/m|região ~10–15 mm, 31 kPa|JOGO/DERIVADO aproximado|
|Força impacto|**387,5–402,5**|N|queda 1 m|REGULAMENTAR [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)|
|Deformação típica jogo|**~10–20**|mm|impactos moderados|JOGO|
|Deformação máxima visual|**~40–50**|mm|impactos extremos|JOGO; compressão experimental foi até 50 mm [Sage Journals](https://journals.sagepub.com/doi/10.1177/1754337118823996?utm_source=chatgpt.com)|
|Amortecimento|**10–25**|N·s/m|depende do COR|DERIVADO/JOGO|
|Tempo contato piso|**~9–11**|ms|queda 1 m|DERIVADO|
|Tempo contato mão|**16–27**|ms|spike|MEDIDO, bola não identificada [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10499142/?utm_source=chatgpt.com)|
|Força mão–bola|**416 ±99**|N|spike|MEDIDO, bola não identificada [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC10499142/?utm_source=chatgpt.com)|
|Atrito mão–bola|**0,4–0,6**|—|molhada→seca|JOGO|
|Atrito bola–madeira|**~0,25 dinâmico**|—|hardwood|JOGO|
|Resistência rolamento|**Crr≈0,015–0,03**|—|depende do piso|JOGO|
|\(C_D\) subcrítico|**~0,48–0,52**|—|baixa Re|MEDIDO/aprox. gráfico [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)|
|\(C_D\) pós-crise|**~0,13–0,20**|—|depende modelo/orientação|MEDIDO [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)|
|Magnus|\(F=4,1×10^{-5}n^{0,8}V^{2,4}\)|N|3–8 rps; 15–35 m/s|MEDIDO, bola olímpica antiga não identificada [St. FX People](https://people.stfx.ca/smackenz/courses/HK474/Labs/Jump%20Float%20Lab/Kao%201994%20A%20mathematical%20model%20for%20the%20trajectory%20of%20a%20spiked%20volleyball%20and%20its%20coaching%20application.pdf)|
|Spin decay|\(\tau≈10–15\)|s|exponencial|JOGO|
|Float|**~0,2–0,9 N RMS**|N|15 m/s, depende bola/orientação|MEDIDO [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)|

---

# Modelo final que eu colocaria no jogo

## 1. Gravidade

Normal:

\[ \boxed{\mathbf a_g=(0,-9,81,0)} \]

Nada especial aqui.

---

## 2. Arrasto

A cada physics tick:

\[ \mathbf F_D= -\frac12\rho A C_D(v,\theta) |\mathbf v_{\rm rel}|\mathbf v_{\rm rel}. \]

Não use `Cd = 0.2` constante.

Use a pequena curva de drag crisis mostrada acima e dê a cada bola seu próprio \(v_c\).

Essa diferença sozinha já faz:

- V200W;
- MVA200;
- V5M5000

voarem de maneiras perceptivelmente diferentes.

---

## 3. Magnus

Para spin significativo:

\[ F_M= 4,1\times10^{-5} n^{0,8}V^{2,4} \]

e direção:

\[ \omega\times v. \]

Como a bola usada no experimento de Magnus de 1994 não teve modelo comercial identificado, eu aplicaria isso como **baseline comum**, não como propriedade “V200W”.

Depois você pode criar um multiplicador de tuning:

```
magnusScale = 1.0
```

sem fingir que diferenças entre marcas foram medidas.

---

## 4. Float serve

Este é o recurso mais interessante para o seu jogo.

Faça:

```
spinParameter = omega * radius / speed
```

e um peso:

```
S <= 0.02        float = 1
0.02 < S < 0.08  interpolar 1 -> 0
S >= 0.08        float = 0
```

Aplique força lateral e vertical de baixa frequência usando ruído correlacionado.

A amplitude a 15 m/s pode vir diretamente dos SD experimentais:

```
V200W   ≈ 0.8 N
MVA200  ≈ 0.7–0.85 N
V5M5000 ≈ 0.2–0.8 N dependendo da orientação
```

E:

\[ F_{\rm float}\propto v^2. \]

Com isso o float deixa de ser uma curva aleatória falsa e vira um comportamento emergente dependente de:

**velocidade + baixa rotação + modelo + orientação.**

---

## 5. Quique

Use:

```
COR = curve(normalImpactSpeed)
COR *= pressureMultiplier
```

Curva base:

```
1 m/s    -> 0.84
4.4 m/s  -> 0.79
10 m/s   -> 0.74
20 m/s   -> 0.68
30 m/s   -> 0.64
```

E:

\[ f_p= 1+0,77(p/31-1). \]

Assim uma bola com 27 kPa não quica igual a uma com 32 kPa.

---

## 6. Deformação

Não simule os vértices físicos da bola.

Calcule uma deformação virtual:

\[ F=20\,000x+3\times10^7x^3. \]

Use `x` apenas para:

- resposta da colisão;
- squash visual;
- deslocamento temporário do ponto de contato.

A malha pode deformar puramente no shader/animação.

---

## 7. Atrito

Use Coulomb:

\[ |J_t|\le\mu J_n. \]

Isso vale tanto para:

- mão;
- chão;
- parede;
- robô;
- bloco;
- qualquer objeto que o jogador construa.

---

## 8. Transferência de spin

Nunca trate spin como propriedade independente da colisão.

Use a velocidade tangencial no ponto de contato:

\[ v_t=v+\omega\times r. \]

O impulso de atrito altera simultaneamente:

- velocidade linear;
- velocidade angular.

Essa parte é especialmente importante num jogo estilo **Besiege**, porque uma bola atingindo peças inclinadas, rodas, pás ou mecanismos construídos pelo jogador precisa reagir naturalmente.

---

## 9. Rolamento

Quando a bola deixa de quicar:

\[ a_{roll}\approx0,15\text{–}0,30\ {\rm m/s^2} \]

mais o atrito angular.

Não aplique isso enquanto ela ainda estiver fazendo micro-quiques; senão parecerá grudenta.

---

# O que eu realmente implementaria

Para uma bola, seu estado físico precisa basicamente de:

```
mass
radius
inertia

pressure

linearVelocity
angularVelocity
orientation

restitutionCurve
pressureRestitutionScale

frictionStatic
frictionDynamic
rollingResistance

dragProfile
magnusScale
floatProfile
```

E só.

Não precisa existir no runtime:

```
bladder
foam
nylon carcass
PU layer
adhesive
8000 dimples individuais
```

A influência de tudo isso já está “condensada” em:

\[ e(v,p),\quad k(x,p),\quad C_D(Re,\theta), \quad F_{\rm float}, \quad\mu. \]

Essa é justamente a abstração certa para um **jogo indie de construção/física**.

A grande diferença perceptual entre as bolas pode ficar concentrada principalmente na aerodinâmica: **V200W com resposta relativamente estável à orientação; MVA200 com drag crisis diferente e maior dispersão de float; V5M5000 com forte sensibilidade de certas orientações da superfície honeycomb**. Isso é sustentado pelos experimentos, não apenas uma diferença cosmética. [MDPI](https://mdpi-res.com/d_attachment/applsci/applsci-10-03256/article_deploy/applsci-10-03256-v2.pdf)

**Dica:** eu faria o primeiro protótipo só com **massa + inércia de casca + \(e(v,p)\) + atrito + \(C_D(v,\theta)\) + Magnus + float noise correlacionado**. Isso já entrega uns 90% do que o jogador perceberia. Só depois valeria adicionar deformação explícita por mola/amortecedor; internamente modelar as camadas da bola provavelmente custaria muito mais desenvolvimento do que qualidade perceptível.