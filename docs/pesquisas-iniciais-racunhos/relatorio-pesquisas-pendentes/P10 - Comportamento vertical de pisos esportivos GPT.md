# EN 14904 — _Vertical ball behaviour_

## 1. Edições vigentes

Na consulta atual, em **18/10/2026**, a edição publicada e vigente da especificação para pisos indoor multiuso continua sendo **EN 14904:2006 — _Surfaces for sports areas — Indoor surfaces for multi-sports use — Specification_**. A implementação britânica **BS EN 14904:2006** também permanece marcada pela BSI como **Current / Under Review**. Não encontrei uma edição EN 14904:2026 publicada que a substitua. [BSI Knowledge](https://knowledge.bsigroup.com/products/surfaces-for-sports-areas-indoor-surfaces-for-multi-sports-use-specification?utm_source=chatgpt.com)

Para o ensaio de comportamento vertical da bola, a edição vigente é **EN 12235:2013 — _Surfaces for sports areas — Determination of vertical ball behaviour_**. A correspondente britânica é **BS EN 12235:2013**, que é a implementação britânica da mesma EN e substituiu a BS EN 12235:2004. A BSI ainda a lista como **Current / Under Review**; outros catálogos nacionais também a mantêm como vigente. Há processo de revisão, mas não encontrei uma edição posterior publicada. [BSI Knowledge](https://knowledge.bsigroup.com/products/surfaces-for-sports-areas-determination-of-vertical-ball-behaviour?utm_source=chatgpt.com)

Isso importa porque a EN 14904:2006 cita **EN 12235 sem ano** em suas referências normativas. A própria EN 14904 estabelece que, para referências não datadas, deve ser utilizada a edição mais recente, incluindo emendas. Portanto, para uma aplicação atual, a referência pertinente é **EN 12235:2013**; no Reino Unido, **BS EN 12235:2013**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf)

---

# 2. Limite exato da EN 14904

A exigência está na **EN 14904:2006, cláusula 5.1 — Vertical ball behaviour**.

O requisito é:

|Parâmetro|Exigência|
|---|---|
|Bola|Basketball|
|Método|EN 12235|
|Número de locais/testes EN 14904|mínimo de 4, mais 1 para cada 500 m²|
|Média do rebound relativo|**≥ 90 %**|
|Referência|rebound da mesma bola sobre concreto|
|Uniformidade|nenhum resultado individual pode diferir da média em mais de **±3 unidades**|

A redação normativa estabelece que a **média da altura relativa de rebote deve ser ≥90% da altura de rebote no concreto**. Portanto, o parâmetro de aceitação é um **percentual de alturas de rebote**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf?utm_source=chatgpt.com)

Um detalhe importante: a atual **EN 14904:2006 não diz que cada resultado individual precisa ser ≥90%**. Ela exige que a **média seja ≥90%** e que cada resultado individual fique a no máximo ±3 unidades da média. A frase adicional “no individual value should be under 90%” aparece em projetos posteriores de revisão, como o prEN 14904-2:2017, mas não deve ser importada para o texto vigente de 2006. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf?utm_source=chatgpt.com)

---

# 3. Bola exigida pela EN 12235:2013

Para basketball, a Tabela 1 da EN 12235:2013 especifica:

|Propriedade|Basketball|
|---|---|
|Tipo|**men's nylon wound basketball**|
|Regulamento|deve cumprir requisitos FIBA|
|Altura de queda|**1,80 ± 0,01 m**|
|Rebound de referência no concreto|**1,050 ± 0,025 m**|
|Correção acústica \(K_1\)|**0,025 s**|

Tanto a altura de queda como a altura de rebote são referidas à **parte inferior da bola**, e não ao centro geométrico. A própria norma diz que não considerou necessário acrescentar requisitos específicos de massa ou circunferência além da conformidade com o órgão esportivo e das condições da Tabela 1. [ANSI Webstore](https://webstore.ansi.org/preview-pages/BSI/preview_30262909.pdf)

Portanto, não é correto substituir isso simplesmente por “qualquer bola tamanho 7” ou por um modelo comercial específico. O texto normativo pede uma **bola masculina, nylon-wound, conforme FIBA**, que também passe pelo ensaio de qualificação sobre a superfície rígida de referência.

A EN 12235:2013 também **não fixa nessa tabela uma pressão numérica de inflação para a bola de basquete**. Se o rebound medido sobre o concreto não estiver na faixa exigida, a norma permite, quando aplicável, ajustar a pressão da bola ou substituí-la até que a condição de referência seja satisfeita. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

---

# 4. Superfície de referência

A referência primária da EN 12235:2013 é uma superfície de **concreto estável** com:

- área mínima de **1,0 m × 1,0 m**;
- espessura mínima de **0,05 m**;
- impacto da bola a pelo menos **100 mm das bordas**.

Se uma superfície de concreto não estiver disponível, a EN 12235 permite utilizar um piso adequado sobre **substrato rígido**. Uma estrutura de piso suspensa não é considerada apropriada para essa referência. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Há, portanto, uma pequena distinção de linguagem que vale preservar: a **EN 12235** admite esse substituto rígido em determinadas circunstâncias, enquanto o requisito da **EN 14904 5.1** é expresso formalmente como comparação com o **“rebound height on concrete”**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf?utm_source=chatgpt.com)

---

# 5. Método completo do ensaio

O procedimento combinado EN 12235 + EN 14904 pode ser reconstruído assim:

1. **Condicionamento.** Em laboratório, o corpo de prova é condicionado por pelo menos 3 h na temperatura de ensaio. Se o material for particularmente sensível à umidade, são pelo menos 88 h a \(50\pm5\%\) UR. Salvo outra especificação, o ensaio é feito a \(23\pm2^\circ\text{C}\). Em ensaio _in situ_, a bola fica pelo menos 1 h nas condições locais de temperatura e umidade. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
2. **Liberação da bola.** Um dispositivo deve liberar a bola verticalmente sem fornecer impulso nem rotação. Para basketball, a parte inferior da bola começa a \(1,80\pm0,01\ \text{m}\) da superfície. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
3. **Medição temporal.** Um sistema acústico com precisão de **1 ms** mede o intervalo \(T\) entre o primeiro impacto da bola e o segundo impacto. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
4. **Cálculo da altura de rebote.** Para cada queda, a altura \(H\) é obtida por\[ H=1{,}23\,(T-K_1)^2 \]com \(H\) em metros, \(T\) em segundos e, para basketball, \(K_1=0{,}025\ \text{s}\). [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
5. **Qualificação da bola no concreto.** São feitas **cinco leituras**, todas dentro de um raio de 1,0 m. Calcula-se a média dessas cinco alturas. Para a bola de basquete ser adequada, essa média deve corresponder à faixa de referência da Tabela 1, ou seja,\[ R_C=1{,}050\pm0{,}025\ \text{m}. \]Se não corresponder, a bola é substituída ou, quando aplicável, sua pressão é ajustada e a sequência é repetida. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
6. **Ensaio do piso esportivo.** Em laboratório, o piso esportivo é colocado sobre a superfície de concreto utilizada como base e repete-se o procedimento. _In situ_, repete-se o procedimento diretamente sobre o piso esportivo. Isso fornece \(R_S\), a altura de rebound do piso esportivo. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
7. **Percentual relativo.** A EN 12235 define:\[ \boxed{ R_{\%}=100\,\frac{R_S}{R_C} } \]onde \(R_S\) é a altura de rebound no piso esportivo e \(R_C\) é a altura de rebound na referência de concreto. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)
8. **Aplicação da EN 14904.** Devem ser considerados pelo menos quatro testes, mais um para cada 500 m² da área. A média dos resultados relativos deve ser **≥90%**, e nenhum resultado individual pode se afastar da média em mais de ±3 unidades. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf?utm_source=chatgpt.com)

Há uma distinção de escala aí: dentro do método EN 12235 há **cinco quedas/leitura para formar um resultado de rebound**, enquanto a EN 14904 acrescenta o requisito espacial de vários **testes/localizações** na área do piso.

---

# 6. O que exatamente significa “90%”?

Esta é a parte mais importante:

\[ \boxed{ R_{\%}= \frac{\text{altura de rebote no piso esportivo}} {\text{altura de rebote no concreto}} \times100 } \]

Logo:

> **90% significa uma razão de alturas de rebote.**

Não é:

\[ \frac{h_{\text{rebote}}}{h_{\text{queda}}} \]

e também **não é**:

\[ \frac{e_{\text{piso}}}{e_{\text{concreto}}} \]

onde \(e\) seria um coeficiente de restituição.

A própria EN 12235 denomina a grandeza **relative percentage rebound height** e define explicitamente \(R_S/R_C\). Ela não chama esse percentual de coeficiente de restituição. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

---

# 7. Qual seria a altura mínima de retorno?

Aqui é preciso separar **norma** de **cálculo derivado**.

A bola de referência deve produzir no concreto:

\[ R_C=1{,}050\pm0{,}025\ \text{m}. \]

Se, **apenas como exemplo de cálculo**, usarmos exatamente o valor nominal:

\[ R_C=1{,}050\ \text{m}, \]

então o limite de 90% resultaria em:

\[ R_S\ge0{,}90(1{,}050) \]\[ \boxed{R_S\ge0{,}945\ \text{m}} \]

ou **94,5 cm**.

**Esse 0,945 m não é um novo limite absoluto escrito na EN 14904.** É apenas o resultado calculado usando o rebound nominal de 1,050 m.

No ensaio real, deve-se usar o \(R_C\) efetivamente determinado para a bola qualificada:

\[ \boxed{ R_{S,\min}=0{,}90\,R_C } \]

Por exemplo, se a bola qualificada tiver efetivamente \(R_C=1{,}040\ \text{m}\), o cálculo correspondente seria:

\[ R_{S,\min}=0{,}936\ \text{m}. \]

A conformidade continua sendo expressa como **90% da referência medida**, não como um limite universal de 0,945 m. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

---

# 8. E a relação com o coeficiente de restituição?

Somente como **cálculo físico derivado**, e não como definição da norma, para uma queda vertical ideal pode-se escrever aproximadamente:

\[ e_{\text{efetivo}}\approx \sqrt{\frac{h_{\text{rebote}}}{h_{\text{queda}}}}. \]

Se a mesma altura de queda for utilizada nos dois ensaios, então matematicamente:

\[ \frac{e_S}{e_C} \approx \sqrt{\frac{R_S}{R_C}}. \]

No limite EN 14904:

\[ \frac{R_S}{R_C}=0{,}90 \]

produziria, **por cálculo**,

\[ \frac{e_S}{e_C}\approx\sqrt{0{,}90} =0{,}94868. \]

Ou seja, seria aproximadamente **94,87% numa razão de COR efetivo**, sob essas hipóteses físicas.

Mas isso **não é o requisito da EN 14904**.

A norma exige:

\[ \boxed{\frac{R_S}{R_C}\ge0{,}90} \]

e não:

\[ \boxed{\frac{e_S}{e_C}\ge0{,}90}. \]

Confundir esses dois números muda a física do requisito, porque a altura de rebote varia com aproximadamente o **quadrado** da razão das velocidades.

## Resumo correto para usar no seu levantamento

> **EN 14904:2006, 5.1 — Vertical ball behaviour:** ensaio segundo EN 12235 com basketball. A edição atualmente aplicável do método é EN 12235:2013 / BS EN 12235:2013. A bola é uma _men's nylon wound basketball_ conforme FIBA, largada verticalmente de \(1,80\pm0,01\) m, medida pela parte inferior da bola. A bola é previamente qualificada sobre concreto, devendo apresentar rebound médio de \(1,050\pm0,025\) m. A EN 12235 calcula a altura a partir do intervalo entre o primeiro e o segundo impactos e expressa o resultado relativo como \(R_{\%}=100R_S/R_C\). A EN 14904 exige média \(R_{\%}\ge90\%\), com nenhum resultado individual diferindo da média em mais de ±3 unidades. **Os 90% são uma razão de alturas de rebote piso/concreto, não uma razão de coeficientes de restituição.** Qualquer conversão para COR é um cálculo físico separado e não faz parte do critério normativo. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf?utm_source=chatgpt.com)

**Dica:** para o seu banco de física de bolas, eu guardaria esse dado como `relativeReboundHeight = 0.90`, e **não** como `COR = 0.90`. Isso evita justamente transformar um requisito de piso em uma propriedade mecânica errada da bola.



--------------


# EN 14904 × EN 12235 — comportamento vertical da bola

A distinção central é esta:

- **EN 14904:2006, §5.1** estabelece o **critério de aceitação do piso**.
- **EN 12235:2013** estabelece **como o rebote é medido e como o percentual é calculado**.

A referência da EN 14904 a EN 12235 é **não datada**. A própria EN 14904 determina que, para referências não datadas, vale a edição mais recente, incluindo emendas. Hoje, a **EN 12235:2013** substitui a EN 12235:2004 e continua indicada como vigente. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf)

## 1. Edições que consegui confirmar

|Documento|Edição|Situação encontrada|
|---|---|---|
|**EN 14904**|**EN 14904:2006**, abril de 2006|BS EN 14904:2006 aparece como **Current, Under Review**|
|adoção britânica|**BS EN 14904:2006**, publicada 30/06/2006|vigente segundo BSI|
|**EN 12235**|**EN 12235:2013**, setembro de 2013|vigente; substitui EN 12235:2004|
|adoção britânica|**BS EN 12235:2013**, publicada 30/09/2013|**Current, Under Review**|

O registro atual da BSI ainda identifica **BS EN 14904:2006 como idêntica a EN 14904:2006**. O catálogo consultado também não lista _amendments or corrections_ para a BS EN 14904:2006. [BSI Knowledge](https://knowledge.bsigroup.com/products/surfaces-for-sports-areas-indoor-surfaces-for-multi-sports-use-specification?utm_source=chatgpt.com) A mesma situação vale para BS EN 12235:2013: ela permanece atual e não há emenda/correção indicada no catálogo consultado. [BSI Knowledge](https://knowledge.bsigroup.com/products/surfaces-for-sports-areas-determination-of-vertical-ball-behaviour?utm_source=chatgpt.com)

Há, entretanto, uma questão jurídica separada: em 2017 a Comissão Europeia manteve a referência harmonizada da **EN 14904:2006**, mas excluiu do âmbito da referência publicada a **Nota 1 do Anexo ZA.1**. Isso não é uma alteração do ensaio de comportamento vertical da bola do §5.1. [Eur-Lex](https://eur-lex.europa.eu/eli/dec/2017/145/oj/eng?utm_source=chatgpt.com)

---

# 2. O que a EN 14904:2006 exige

A cláusula relevante é:

> **EN 14904:2006, §5.1 — Vertical ball behaviour**

O trecho essencial pode ser transcrito de forma curta como:

> “mean relative rebound height shall be ≥ 90 % of the rebound height on concrete”

Além disso, a cláusula determina:

- ensaio segundo **EN 12235**;
- uso de uma **basketball**;
- mínimo de **4 testes**;
- mais **1 teste para cada 500 m² de área**;
- média do rebote relativo **≥ 90%** do rebote no concreto;
- nenhum resultado individual pode diferir da média em mais de **±3 units**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf)

Portanto, o requisito da EN 14904 pode ser resumido normativamente como:

\[ \boxed{\text{média de }R_\%\ge90\%} \]

com a restrição de uniformidade:

\[ \boxed{|\;R_i-\overline{R}\;|\le3\text{ unidades}} \]

A segunda expressão acima é apenas uma escrita matemática equivalente da condição textual; a norma escreve a condição em palavras.

### Importante sobre os “pontos”

A EN 14904 não diz literalmente “quatro pontos”. Ela diz **“minimum of four tests plus one test for every 500 m²”**. Então, para manter fidelidade normativa, é melhor registrar como **número de testes/localizações**, não transformar automaticamente a palavra _tests_ em “pontos”. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf)

---

# 3. O que a EN 12235:2013 prescreve para a bola de basquete

A **Tabela 1 da EN 12235:2013** contém a configuração específica.

### Bola

A exigência curta é:

> “Use a men's nylon wound basketball. Conform to FIBA requirements”

Portanto:

- tipo: **basketball masculina**;
- construção especificada: **nylon wound**;
- deve satisfazer requisitos **FIBA**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Não encontrei na EN 12235:2013 um fabricante/modelo comercial obrigatório.

---

# 4. Pressão da bola: ponto importante

## A EN 12235:2013 não fornece uma pressão numérica

Isso corrige uma possível interpretação errada.

Na Tabela 1 não aparece algo como:

- 0,5 bar;
- 0,6 bar;
- 7,5 psi;
- 8,5 psi;

ou qualquer outra faixa numérica de inflação para o basquete.

Em vez disso, a bola é **qualificada pelo rebote no concreto**. Se seu rebote não satisfizer o valor da Tabela 1, o procedimento manda:

1. descartar/trocar a bola; **ou**
2. quando aplicável, ajustar sua pressão de inflação;
3. repetir o ensaio até atingir o requisito de rebote. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Logo, para uma ficha estritamente baseada nessas duas EN:

```
Pressão prescrita numericamente pela EN 14904: não.
Pressão prescrita numericamente pela EN 12235:2013: não.
```

A EN 12235 exige conformidade FIBA, mas **não transcreve ali uma pressão FIBA numérica**. Uma pressão específica extraída de um documento FIBA seria uma fonte normativa adicional e deve ser identificada como tal, não como um número dado pela EN 12235.

---

# 5. Altura de queda e altura de retorno de referência

Para basketball, a EN 12235:2013, Tabela 1, dá:

|Grandeza|Valor normativo|
|---|---|
|altura de queda|**1,80 ± 0,01 m**|
|rebote no concreto para qualificação da bola|**1,050 ± 0,025 m**|
|\(K_1\)|**0,025 s**|

A nota da tabela determina que tanto a altura de queda quanto a altura de rebote são medidas a partir da **parte inferior da bola**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

É importante não misturar os dois números:

\[ 1,80\pm0,01\ {\rm m} \]

é a **altura inicial de queda**.

Enquanto:

\[ 1,050\pm0,025\ {\rm m} \]

é a **faixa de rebote sobre concreto utilizada para verificar se a bola é adequada ao ensaio**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

---

# 6. Superfície de referência

A EN 12235:2013 §7.1 especifica uma superfície de ensaio de:

- **concreto estável**;
- tamanho mínimo **1,0 m × 1,0 m**;
- espessura mínima **0,05 m**;
- a bola não deve atingir a superfície a menos de **100 mm da borda**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Existe uma concessão importante no próprio método:

> se concreto não estiver disponível, pode ser utilizado um piso apropriado sobre **substrato rígido**.

Uma estrutura de piso suspensa não é considerada adequada como referência. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Então há uma pequena diferença de função entre os documentos:

**EN 14904:**

\[ \text{critério relativo ao rebote “on concrete”} \]

**EN 12235:**

define concretamente como obter \(R_C\), admitindo a alternativa rígida descrita quando a superfície de concreto não está disponível.

---

# 7. Como a altura de rebote é medida

A EN 12235 não exige medir diretamente com régua a altura máxima da bola.

O método emprega:

- dispositivo que solta a bola verticalmente;
- sem transmitir impulso;
- sem transmitir spin;
- sistema acústico;
- precisão temporal de **1 ms**;
- medição do intervalo entre o **primeiro e o segundo impacto**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Esse intervalo é \(T\).

A altura calculada é:

\[ \boxed{ H=1{,}23\,(T-K_1)^2 } \]

onde:

- \(H\) = altura de rebote, em metros;
- \(T\) = intervalo entre primeiro e segundo impactos, em segundos;
- \(K_1\) = fator de correção da Tabela 1.

Para basketball:

\[ \boxed{K_1=0{,}025\ {\rm s}} \]

A equação aparece no **§7.1 da EN 12235:2013**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

---

# 8. Número de leituras na EN 12235

Aqui não convém misturar a EN 12235 com o requisito espacial da EN 14904.

A EN 12235 §7.1 determina uma série de:

\[ \boxed{5\text{ leituras}} \]

todas dentro de um raio de:

\[ \boxed{1,0\ {\rm m}} \]

Calcula-se então a **média dos cinco valores de \(H\)** para determinar o rebote da bola no concreto. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Para a superfície esportiva, o §7.2 manda repetir o procedimento de §7.1, substituindo ou recobrindo a superfície de concreto conforme seja ensaio _in situ_ ou em laboratório. Portanto, o procedimento de cinco leituras é reutilizado para determinar o rebote da superfície esportiva. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Isso deve ser mantido separado de:

\[ \boxed{\text{EN 14904: mínimo 4 testes + 1 teste/500 m²}} \]

São dois níveis diferentes:

|Norma|Contagem|
|---|---|
|EN 12235|**5 leituras** que compõem a determinação de rebote|
|EN 14904|**mínimo 4 testes + 1/500 m²** para avaliação do piso|

---

# 9. Equação do percentual

Esta é provavelmente a parte mais importante para o seu levantamento.

A **EN 12235:2013 §8 — Expression of results** define explicitamente:

\[ \boxed{ R_\%=\frac{R_S}{R_C}\times100 } \]

onde:

\[ R_\%=\text{relative percentage rebound height} \]\[ R_S=\text{rebound height from the sports surface} \]

e

\[ R_C=\text{rebound height from concrete}. \]

Isso está diretamente no texto normativo. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

---

# 10. Os 90% são razão de alturas ou razão de COR?

A resposta normativa é inequívoca:

\[ \boxed{\textbf{razão de alturas de rebote}} \]

A EN 12235 chama a grandeza de:

> “relative percentage rebound height”

e define:

\[ R_\%=\frac{R_S}{R_C}\times100. \]

As duas grandezas no quociente são expressamente definidas em **metros**. [Iteh Standards](https://cdn.standards.iteh.ai/samples/34586/1edfd527cb5a49f4b33450927c6bf3df/SIST-EN-12235-2013.pdf)

Portanto, o requisito:

\[ R_\%\ge90\% \]

significa:

\[ \boxed{ \frac{\text{altura de rebote sobre o piso esportivo}} {\text{altura de rebote sobre a referência}} \times100 \ge90\% } \]

### Não é uma razão de coeficientes de restituição

A transcrição normativa **não contém**:

\[ \frac{e_S}{e_C} \]

nem define \(R_\%\) como COR.

Logo, no seu banco de dados, eu não registraria:

```
COR mínimo = 0.90
```

porque isso **não é o que EN 14904/EN 12235 especificam**.

O registro fiel é:

```
relativeReboundHeight >= 90 %
reference = concrete
definition = 100 * Rs / Rc
```

Sem converter esse valor para COR dentro da informação normativa.

---

# 11. Comparação direta

|Item|EN 14904:2006|EN 12235:2013|
|---|---|---|
|Função|requisito de desempenho|método de ensaio|
|Bola|basketball|men's nylon wound basketball, conforme FIBA|
|Pressão numérica|**não especificada**|**não especificada**|
|Altura de queda|remetida ao EN 12235|**1,80 ± 0,01 m**|
|Rebote de referência|concreto|**1,050 ± 0,025 m** para qualificação da bola|
|\(K_1\)|—|**0,025 s**|
|Leituras por determinação|remetida ao método|**5**, dentro de raio de 1,0 m|
|Cobertura espacial|**≥4 testes + 1/500 m²**|não substitui o requisito espacial da EN 14904|
|critério|média **≥90%**|fornece \(R_\%\)|
|uniformidade|resultado individual dentro de **±3 units da média**|—|
|equação de \(H\)|—|\(H=1,23(T-K_1)^2\)|
|equação percentual|implícita por remissão|\(R_\%=100R_S/R_C\)|
|natureza dos 90%|altura relativa|razão \(R_S/R_C\)|
|COR|**não é o critério**|**não aparece na equação do percentual**|

---

# 12. A “prévia” da EN 14904:2006 ainda pode ser usada?

Aqui vale separar três coisas.

### 1. O arquivo _preview_

O PDF acessível que consultei está claramente identificado como:

**EN 14904:2006 (E)**

e sua cláusula **5.1** contém o requisito dos 90%, quatro testes + um por 500 m² e ±3 unidades. [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf)

Ele é um **preview/reprodução parcial**, não o acesso oficial integral que eu trataria como cópia controlada para certificação.

### 2. A edição vigente

A BSI continua marcando **BS EN 14904:2006 como Current, Under Review**, idêntica a EN 14904:2006. Não encontrei uma EN 14904 posterior publicada que a tenha substituído. [BSI Knowledge](https://knowledge.bsigroup.com/products/surfaces-for-sports-areas-indoor-surfaces-for-multi-sports-use-specification?utm_source=chatgpt.com)

Existiram projetos de revisão, inclusive **prEN 14904-2:2017**, mas um _prEN_ é projeto de norma e não substitui automaticamente a EN publicada. [iTeh Standards](https://standards.iteh.ai/catalog/standards/sist/a965bf45-3e2b-4a37-9eeb-d3be5bda88e5/osist-pren-14904-2-2017?utm_source=chatgpt.com)

### 3. “Emendas”

Para a **BS EN 14904:2006**, o catálogo consultado declara que não há _amendments or corrections_. [ANSI Webstore](https://webstore.ansi.org/standards/bsi/BSEN149042006?utm_source=chatgpt.com)

Existe a já mencionada **restrição europeia de 2017 sobre a Nota 1 do Annex ZA.1**. Ela não altera §5.1 _Vertical ball behaviour_. [Eur-Lex](https://eur-lex.europa.eu/eli/dec/2017/145/oj/eng?utm_source=chatgpt.com)

Portanto, com as fontes disponíveis, **o conteúdo de §5.1 mostrado no preview de 2006 continua compatível com a edição que os catálogos atuais tratam como vigente**.

---

# 13. O que eu não consigo confirmar integralmente

Para não dar uma certeza maior que as fontes permitem:

1. **Não tenho diante de mim uma cópia paga/controlada, integral e atualizada diretamente pelo CEN ou BSI da EN 14904:2006.** Tenho o preview que contém §5.1 e registros atuais BSI/ANSI confirmando que a edição continua corrente.
    
2. **Não posso afirmar a partir dessas duas EN uma pressão de inflação numérica para o basketball**, porque a EN 12235:2013 não fornece uma. Ela exige conformidade FIBA e usa o rebote de referência para qualificar a bola.
    
3. **Não estou atribuindo à EN 14904:2006 textos adicionais dos drafts de 2014/2017.** Em particular, requisitos encontrados em _prEN_ posteriores não devem ser adicionados à cláusula vigente de 2006 sem uma edição final publicada.
    
4. **A situação de uma adoção nacional específica pode conter suplementos nacionais**, como anexos ZA nacionais. Isso não equivale automaticamente a uma emenda CEN ao §5.1. Para a versão britânica consultada, não aparecem emendas/correções. [ANSI Webstore](https://webstore.ansi.org/standards/ds/dsen149042006?utm_source=chatgpt.com)
    

## Formulação que eu usaria na sua pesquisa

> **EN 14904:2006 §5.1 + EN 12235:2013:** o comportamento vertical é determinado com basketball masculina _nylon wound_ conforme FIBA, queda de \(1,80\pm0,01\) m medida pela parte inferior da bola. A bola de ensaio deve produzir sobre concreto rebound de \(1,050\pm0,025\) m; a EN 12235 não prescreve pressão de inflação numérica, permitindo ajustá-la para satisfazer essa condição. A altura é calculada por \(H=1,23(T-K_1)^2\), com \(K_1=0,025\) s para basketball, e o resultado relativo por \(R_\%=100R_S/R_C\). A EN 14904 requer média \(R_\%\ge90\%\), mínimo de quatro testes mais um para cada 500 m², e nenhum resultado individual afastado da média por mais de ±3 unidades. **Os 90% representam a razão das alturas de rebote \(R_S/R_C\), não uma razão de coeficientes de restituição.** [Iteh Standards](https://cdn.standards.iteh.ai/samples/10077/9f3dc4d314154fe7a40094c2e7ac1603/SIST-EN-14904-2006.pdf)

**Dica para o seu projeto de física:** eu manteria `EN14904_relative_rebound` completamente separado de `COR`. Esse é exatamente o tipo de dado que, se for renomeado como COR no começo da base, depois contamina a calibração física de todas as bolas.