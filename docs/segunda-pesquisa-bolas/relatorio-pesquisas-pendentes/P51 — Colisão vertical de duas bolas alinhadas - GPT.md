Encontrei duas fontes que são especialmente fortes para isso: **Rod Cross (2007)**, porque publica massas, velocidades, alturas, COR individual e vários pares de bolas; e **Berdeni, Champneys & Szalai (2015)**, porque faz um experimento muito mais controlado com torre de queda, separação inicial variável e câmera de **20.000 fps**. Há trabalhos mais antigos, mas alguns são demonstrações ou não fornecem no texto acessível todos os dados quantitativos.

Um cuidado importante: em Cross, os símbolos \(e_1=v_1/v_0\) e \(e_2=v_2/v_0\) da Tabela II **não são coeficientes de restituição entre as bolas**. São razões entre velocidade de saída e velocidade incidente. O COR verdadeiro aparece separadamente na Tabela I para cada Superball contra uma superfície rígida. Isso é fácil de confundir.

## 1. Cross (2007) — experimento direto basquete + tênis

**R. Cross, “Vertical bounce of two vertically aligned balls”, American Journal of Physics 75, 1009–1016 (2007), DOI 10.1119/1.2772286.** É a publicação original em periódico. [AIP Publishing](https://pubs.aip.org/aapt/ajp/article-abstract/75/11/1009/984145/Vertical-bounce-of-two-vertically-aligned-balls?utm_source=chatgpt.com)

[Publicação original na AIP/American Journal of Physics](https://pubs.aip.org/aapt/ajp/article-abstract/75/11/1009/984145/Vertical-bounce-of-two-vertically-aligned-balls?utm_source=chatgpt.com)  
[PDF disponibilizado pelo próprio Rod Cross/University of Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf?utm_source=chatgpt.com)

O ensaio principal é exatamente o que você procura. Cross colocou manualmente uma bola de tênis de **57 g e 66 mm** sobre uma pequena bola de basquete de **150 g e 160 mm**, largando o conjunto de **0,71 m** sobre piso rígido. O impacto foi filmado e analisado quadro a quadro. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

|Quantidade|**Medido experimentalmente**|
|---|---|
|massa da bola inferior, basquete|**150 g**|
|massa da bola superior, tênis|**57 g**|
|razão de massas \(m_1/m_2\)|**2,63**|
|altura de soltura|**0,71 m**|
|velocidade imediatamente antes do impacto \(v_0\)|**3,53 m/s**|
|velocidade de rebote do basquete \(v_1\)|**0,44 m/s**|
|velocidade de rebote do tênis \(v_2\)|**5,8 m/s**|
|\(v_2/v_0\)|**1,64**|
|altura final do basquete|**≈0,01 m**|
|altura final do tênis|**1,72 ± 0,03 m**|
|basquete sozinho, mesma soltura|**0,42 m**|
|tênis sozinho, mesma soltura|**0,40 m**|

Esses valores são dados experimentais, não previsão do modelo. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Isso é um resultado muito útil para simulação: o tênis sai a **5,8 m/s**, apesar de chegar ao evento a apenas **3,53 m/s**, enquanto praticamente toda a altura de rebote do basquete desaparece.

### Restituição: o que Cross mediu e o que ele apenas assumiu

Aqui existe uma diferença importante. Cross **não mede um único “COR basquete–tênis = 0,9” nesse ensaio**. Ele insere \(e=0,9\) no modelo simplificado de colisões sucessivas e obtém:

\[ v_1^{T}=0,33\ {\rm m/s}, \qquad v_2^{T}=5,70\ {\rm m/s}. \]

Os valores realmente observados foram:

\[ v_1^{M}=0,44\ {\rm m/s}, \qquad v_2^{M}=5,8\ {\rm m/s}. \]

Portanto:

> **\(e=0,9\) é parâmetro da previsão teórica nesse trecho, não COR medido diretamente do contato basquete–tênis.**

Cross inclusive alerta que a boa concordância foi praticamente fortuita. O modelo supõe que o basquete primeiro termina sua colisão com o piso e depois colide com a bola de tênis; experimentalmente isso não aconteceu. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

### Medição temporal do contato

Cross repetiu o teste com dois sensores piezoelétricos:

- P1 embaixo do basquete;
- P2 entre o topo do basquete e a bola de tênis;
- queda de aproximadamente **0,30 m** nesse ensaio específico.

Os sinais mostraram duração total de impacto de aproximadamente **30 ms** e praticamente nenhuma força entre as bolas durante os primeiros **7 ms**. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Isso muda bastante a interpretação física. Para as colisões serem realmente independentes, com \(v_0=3,53\) m/s e 30 ms de contato com o piso, Cross calcula que seria necessária separação inicial de pelo menos **106 mm**. Na experiência real, a separação era no máximo aproximadamente **2 mm**. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Ou seja: **não é realmente “piso → basquete terminou de quicar → basquete acerta tênis”**, apesar de o modelo impulsivo simples às vezes reproduzir bem a velocidade final.

---

# 2. Cross (2007) — experimentos muito melhores para extrair dados de duas bolas

Para o seu objetivo de montar física de jogo, esta parte do artigo é ainda mais interessante.

Cross utilizou três bolas maciças elásticas, que chamou de B1, B2 e B3. Antes do experimento empilhado, cada uma foi largada isoladamente de **20 cm** contra uma placa metálica pesada com sensor piezoelétrico. Assim ele mediu independentemente o COR bola–piso. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

|Bola|Diâmetro|Massa|duração de impacto|**COR bola–placa medido**|
|---|---|---|---|---|
|B1|58 mm|**101 g**|4,3 ms|**0,78**|
|B2|38 mm|**24,8 g**|2,6 ms|**0,90**|
|B3|26 mm|**8,5 g**|1,9 ms|**0,90**|

Incerteza publicada para o COR: **±0,02**; para duração: **±0,1 ms**; para massa: **±0,02 g**. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Depois Cross empilhou duas bolas, com a inferior aproximadamente **20 cm acima do sensor**, filmando o movimento a **25 fps**. Foram consideradas três ou quatro quedas “boas” por configuração e descartados rebotes desviados mais de 10° da vertical. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

## Resultados experimentais

Aqui vou manter exatamente a distinção de Cross:

\[ e_1=\frac{v_1}{v_0}, \qquad e_2=\frac{v_2}{v_0}. \]

**Esses \(e_1,e_2\) não são COR.**

|Inferior|Superior|massas|\(v_1/v_0\) medido|\(v_2/v_0\) medido|\(h_1/h_0\)|\(h_2/h_0\)|
|---|---|---|---|---|---|---|
|B1|B2|101 / 24,8 g|**0,28**|**1,91**|**0,08**|**3,65**|
|B2|B1|24,8 / 101 g|**0,17**|**0,84**|**0,033**|**0,71**|
|B1|B3|101 / 8,5 g|**0,68**|**2,26**|**0,46**|**5,11**|
|B3|B1|8,5 / 101 g|**0,51**|**0,70**|**0,26**|**0,49**|
|B1|B1|aproximadamente iguais|**0,76**|**0,76**|**0,58**|**0,58**|
|basquete|tênis|150 / 57 g|**0,18**|**1,64**|**0,03**|**2,69**|

Tabela experimental original: [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

O caso mais espetacular é:

\[ B1=101\ {\rm g}, \qquad B3=8,5\ {\rm g}. \]

A razão de massas é **12,3:1**, e a bola de cima sai com:

\[ \frac{v_2}{v_0}=2,26 \]

e o artigo reporta:

\[ \frac{h_2}{h_0}=5,11. \]

Isso é excelente como ponto de validação para um motor de física.

## Atenção à “altura” dessa tabela

Cross define:

\[ \frac{h_i}{h_0}=e_i^2 \]

a partir das razões de velocidade. Portanto, os números de altura da Tabela II são intimamente ligados às velocidades medidas e à relação balística, e não representam uma segunda medição completamente independente da velocidade. O próprio artigo explica essa definição. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Já os **1,72 ± 0,03 m do experimento tênis + basquete** são explicitamente apresentados como altura observada no ensaio. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

---

# 3. O artigo de Cross separa claramente medição e modelo

Um exemplo ótimo é B1 embaixo de B2.

### Medição

\[ h_{\rm B2}/h_0=3,65, \qquad h_{\rm B1}/h_0=0,08. \]

### Modelo de colisões independentes com \(e=0,90\)

Cross calcula:

\[ h_{\rm B2}/h_0=3,68, \qquad h_{\rm B1}/h_0=0,04. \]

Então **3,65 é experimental**, enquanto **3,68 é previsão**. O \(e=0,90\) usado nessa previsão não deve ser confundido automaticamente com um COR bola–bola medido. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Isso é exatamente o tipo de separação que vale manter no seu banco de dados.

---

# 4. Berdeni, Champneys & Szalai (2015) — experimento sistemático de referência

**Y. Berdeni, A. Champneys & R. Szalai, “The two-ball bounce problem”, Proceedings of the Royal Society A 471, 20150286 (2015), DOI 10.1098/rspa.2015.0286.**

Esse é provavelmente o trabalho experimental mais cuidadoso que encontrei sobre o problema propriamente dito. A publicação é revisada por pares e saiu em 2015. [University of Bristol](https://research-information.bris.ac.uk/en/publications/the-two-ball-bounce-problem/?utm_source=chatgpt.com)

[Registro da publicação e manuscrito na University of Bristol](https://research-information.bris.ac.uk/en/publications/the-two-ball-bounce-problem/?utm_source=chatgpt.com)

### Método experimental

Eles construíram uma **torre de queda** que mantinha os centros das duas bolas verticalmente alinhados.

Cada corpo era sustentado por um pino acionado por solenoide e mola, permitindo controlar o instante de liberação separadamente. Assim eles conseguiam ajustar precisamente a distância inicial:

\[ \Delta x \]

entre as duas bolas. [University of Bristol](https://research-information.bris.ac.uk/files/40802586/twoballbounce_revised.pdf?utm_source=chatgpt.com)

A torre ficava sobre **piso de concreto rígido e liso**, e a altura de queda podia variar aproximadamente entre:

\[ 0,2\ {\rm m}\le h\le1,0\ {\rm m}. \]

A câmera ficava a aproximadamente **2 m** da montagem e registrava:

\[ \boxed{20\,000\ {\rm frames/s}}. \]

As velocidades imediatamente antes e imediatamente depois de cada contato eram obtidas por análise quadro a quadro e pixel a pixel. Eles também acompanharam o contorno deformado da bola inferior durante o impacto. [University of Bristol](https://research-information.bris.ac.uk/files/40802586/twoballbounce_revised.pdf?utm_source=chatgpt.com)

Isso é muito mais rigoroso que apenas filmar a altura máxima.

### Restituição

Aqui existe uma vantagem grande sobre o experimento basquete–tênis de Cross: Berdeni et al. afirmam explicitamente que mediram **independentemente**:

\[ e_2 = \text{COR da bola inferior contra o piso} \]

e

\[ e_{12} = \text{COR entre as duas bolas}. \]

Esses parâmetros foram então colocados no Independent Contact Model, ou ICM. [University of Bristol](https://research-information.bris.ac.uk/files/40802586/twoballbounce_revised.pdf?utm_source=chatgpt.com)

Nos trechos integrais indexados que consegui recuperar, entretanto, **a tabela completa com cada valor numérico de \(e_2\) e \(e_{12}\) para cada par não ficou exposta**. Prefiro deixar esses campos em aberto do que completar com números de outra bola.

---

# 5. Berdeni — caso quantitativo do basquete

O manuscrito fornece um conjunto de parâmetros medidos para o experimento com basquete:

|Parâmetro|Valor|
|---|---|
|massa do basquete \(m\)|**0,567 kg**|
|raio \(R\)|**0,12 m**|
|pressão interna|**77 200 Pa**|
|posição/altura experimental especificada \(x_2\)|**0,92 m**|
|velocidade incidente medida \(v_0\)|**−4,1 m/s**|
|razão de velocidade da massa superior perto de \(\Delta x\to0\)|**≈0,9**|
|duração/característica de lançamento \(t_l\)|**≈0,01 s**|

Aqui, porém, a variável principal do experimento não é simplesmente “altura máxima”. Eles estudam sobretudo:

\[ v_{\rm rebound}=f(\Delta x), \]

ou seja, como a **velocidade de saída depende da distância inicial entre as bolas**.

Isso torna o artigo especialmente útil para o seu jogo, porque mostra que simplesmente usar:

```
massa + COR
```

não é suficiente quando:

```
gap ≈ 0
```

e a bola inferior ainda está deformada contra o piso.

---

# 6. Principal resultado experimental de Berdeni

O modelo clássico de impactos independentes funciona surpreendentemente bem quando existe uma separação inicial suficientemente grande. Mas quando:

\[ \Delta x\rightarrow0, \]

ele **superestima a velocidade de rebote da bola superior**. [ResearchGate](https://www.researchgate.net/publication/281169309_The_two-ball_bounce_problem?utm_source=chatgpt.com)

O experimento mostra que, com as bolas quase ou completamente encostadas, a bola inferior continua deformada contra o chão quando começa a acelerar a bola superior.

Berdeni então propõe outro mecanismo: uma onda elástica percorre a membrana da bola inferior e a massa superior é lançada de forma mais parecida com uma partícula sobre um **trampolim deformável** do que por uma colisão rígida instantânea. [ResearchGate](https://www.researchgate.net/publication/281169309_The_two-ball_bounce_problem?utm_source=chatgpt.com)

Essa conclusão combina muito bem com as medições de Cross de **30 ms** de contato do basquete com o chão.

---

# 7. Trabalhos históricos que encontrei, mas que eu separaria

Há fontes anteriores importantes, mas eu não colocaria seus números na mesma tabela de Cross/Berdeni sem recuperar o artigo integral.

**Walter R. Mellen — “Superball Rebound Projectiles”, American Journal of Physics 36, 845 (1968).** A publicação original existe na AIP, mas o conteúdo disponível publicamente no publisher é apenas o PDF pago, sem dados quantitativos suficientes no preview. [AIP Publishing](https://pubs.aip.org/aapt/ajp/article-abstract/36/9/845/1043071/Superball-Rebound-Projectiles?redirectedFrom=fulltext&utm_source=chatgpt.com)

**William G. Harter — “Velocity Amplification in Collision Experiments Involving Superballs”, AJP 39, 656–663 (1971).** Esse realmente contém experimento, mas o arranjo clássico usa **uma caneta/projétil associada a uma Superball**, e não simplesmente duas esferas livres empilhadas. Foram medidos ganhos de altura para diferentes razões de massa. Portanto, é um precursor experimental importantíssimo, mas não é geometricamente equivalente ao problema de duas bolas livres. [ResearchGate](https://www.researchgate.net/publication/253578309_Velocity_Amplification_in_Collision_Experiments_Involving_Superballs?utm_source=chatgpt.com)

**Joseph L. Spradley — “Velocity amplification in vertical collisions”, AJP 55, 183–184 (1987).** A publicação original foi localizada, mas novamente o texto integral não está acessível no publisher pesquisado; não vou atribuir massas ou alturas a ele sem verificar o artigo. [AIP Publishing](https://pubs.aip.org/aapt/ajp/article-abstract/55/2/183/1040651/Velocity-amplification-in-vertical-collisions?redirectedFrom=fulltext&utm_source=chatgpt.com)

**Huebner & Smith — “Multi-Ball Collisions” (1992).** Discute explicitamente duas e várias bolas, mas o texto é principalmente a construção idealizada \(V,3V,7V,\ldots\), assumindo colisões perfeitamente elásticas, sequenciais e massas sucessivamente muito menores. Não é uma boa fonte de dados experimentais para calibrar restituição real. [UNF Perfis de Pesquisa](https://scholars.unf.edu/files/39753137/fulltext.pdf?utm_source=chatgpt.com)

---

# 8. Um artigo que parece experimental, mas não deve entrar como tal

**Sean P. Bartz, “Delayed rebounds in the two-ball bounce problem”, European Journal of Physics 43, 035002 (2022)** começa com uma observação de sala de aula: substituir a bola de tênis por uma de ping-pong às vezes produz um primeiro rebote baixo e um segundo mais alto.

Mas o desenvolvimento quantitativo do artigo usa um **modelo de massa–mola–amortecedor e simulação numérica**, parametrizados por razão de massas e COR. O próprio artigo diz que um estudo experimental rigoroso do segundo rebote ainda exigiria um sistema que mantivesse os corpos alinhados. Portanto, eu o classificaria como:

**observação qualitativa + teoria/simulação, não conjunto de dados experimental controlado.** [arXiv](https://arxiv.org/abs/2007.15005?utm_source=chatgpt.com)

---

# O melhor conjunto para usar como referência

Para calibrar uma implementação de duas bolas no seu jogo, eu salvaria primeiro estes casos:

|Caso|\(m_{\rm baixo}\)|\(m_{\rm cima}\)|COR individual medido|\(v_{\rm baixo}/v_0\)|\(v_{\rm cima}/v_0\)|retorno superior|
|---|---|---|---|---|---|---|
|Cross B1+B2|101 g|24,8 g|0,78 / 0,90 contra placa|0,28|**1,91**|**3,65 \(h_0\)**|
|Cross B1+B3|101 g|8,5 g|0,78 / 0,90 contra placa|0,68|**2,26**|**5,11 \(h_0\)**|
|Cross B2+B1|24,8 g|101 g|0,90 / 0,78 contra placa|0,17|0,84|0,71 \(h_0\)|
|Cross B3+B1|8,5 g|101 g|0,90 / 0,78 contra placa|0,51|0,70|0,49 \(h_0\)|
|basquete+tênis|150 g|57 g|**COR do par não medido nesse ensaio**|**0,18**|**1,64**|**1,72±0,03 m**, queda 0,71 m|

E manteria três propriedades separadas no seu banco:

\[ e_{\text{bola-piso}},\qquad e_{\text{bola-bola}},\qquad \frac{v_{\text{rebound}}}{v_{\text{impact}}}. \]

**Não use uma única variável `COR` para representar as três.** O artigo de Cross mostra justamente por que isso causa confusão.

### Dica

Para a sua física estilo Besiege, **Cross 2007 é um ótimo teste unitário**, mas **Berdeni 2015 é mais importante para desenhar o algoritmo**. Eu implementaria dois regimes: colisão impulsiva/sequencial quando o intervalo entre os contatos for grande diante do tempo de contato, e contato simultâneo/compliant quando a segunda bola atingir a primeira enquanto ela ainda estiver comprimida contra o chão. Isso evita o erro clássico de gerar automaticamente o famoso “\(3v\) e \(9h\)” sempre que duas bolas estiverem empilhadas.