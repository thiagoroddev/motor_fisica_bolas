Sim. A separação correta é esta: **Reissner → pequena indentação por força concentrada**, **Pogorelov → grande indentação localizada / dimple pós-flambado**, enquanto **compressão de uma esfera entre placas rígidas é outro problema de contato**, tratado diretamente por autores como Updike & Kalnins.

## 1. Reissner: pequena indentação de casca esférica

As fontes primárias são os dois artigos de Eric Reissner no _Journal of Mathematics and Physics_:

1. **E. Reissner — “Stresses and Small Displacements of Shallow Spherical Shells. I”**, vol. 25, pp. 80–85, publicado em abril de 1946. DOI `10.1002/sapm194625180`. O primeiro artigo estabelece as equações da teoria de **shallow spherical shells**. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/pdf/10.1002/sapm194625180)
2. **E. Reissner — “Stresses and Small Displacements of Shallow Spherical Shells. II”**, vol. 25, pp. 279–300, também abril de 1946. DOI `10.1002/sapm1946251279`. É esta segunda parte que é usada pela literatura moderna para a solução de **carga concentrada no polo**. O próprio Wiley registra ainda uma correção editorial posterior para o artigo II. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/10.1002/sapm1946251279)

[Reissner — Parte I no Wiley](https://onlinelibrary.wiley.com/doi/pdf/10.1002/sapm194625180?utm_source=chatgpt.com)  
[Reissner — Parte II no Wiley](https://onlinelibrary.wiley.com/doi/10.1002/sapm1946251279?utm_source=chatgpt.com)

### Problema físico de Reissner

É essencial visualizar a condição de contorno:

```
             F
             ↓
             •  carga concentrada
          .-' '-.
       .-'       '-.
      /             \
     /               \
    -------------------
        casca esférica
```

Não existe uma placa plana criando uma área circular de contato. Matematicamente, trata-se de uma **força concentrada** aplicada à casca.

A forma moderna da solução de Reissner para o deslocamento no ponto de aplicação é

\[ \frac{\xi}{h} = -\frac{\sqrt{3(1-\nu^2)}}{4} \frac{R}{h} \frac{F}{E h^2}. \]

A fonte moderna que recupera explicitamente a solução de Reissner diz que \(F\) é uma **concentrated point force** e mostra a solução espacial em termos de uma função de Kelvin. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Tomando apenas magnitudes:

\[ \boxed{ F= \frac{4Eh^2} {R\sqrt{3(1-\nu^2)}}\, \xi } \]

Portanto,

\[ \boxed{F\propto \xi} \]

no regime linear.

Onde:

- \(F\): força concentrada;
- \(\xi\): indentação no polo;
- \(E\): módulo de Young;
- \(h\): espessura da casca;
- \(R\): raio da esfera;
- \(\nu\): coeficiente de Poisson.

A perturbação não afeta a esfera inteira uniformemente. Surge uma escala lateral característica aproximadamente

\[ \ell = \sqrt{Rh} \,[12(1-\nu^2)]^{-1/4}, \]

isto é, a deformação fica localizada numa região de dimensão da ordem de \(\sqrt{Rh}\). [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

### Regime de validade de Reissner

Esse resultado pertence à teoria de **pequenos deslocamentos de shallow shells**.

Para uma casca fina,

\[ \frac{h}{R}\ll1, \]

e, para a forma linear de indentação,

\[ \boxed{\frac{\xi}{h}\ll1} \]

é a condição assintótica segura.

Comparações modernas mostram que a transição real começa aproximadamente em

\[ 0.3\lesssim \frac{\xi}{h}\lesssim0.5, \]

e lembram o critério clássico aproximado \(\xi<h/3\) para teoria linear. Quando \(\xi\) passa a ser da ordem de \(h\), a geometria não linear já importa. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Então, para uso prático:

|Indentação|Modelo|
|---|---|
|\(\xi/h\ll1\)|Reissner é apropriado|
|\(\xi/h\sim0.3-1\)|região de transição|
|\(\xi/h\gg1\)|Reissner linear não serve|

Outro detalhe importante: **“shallow shell” não quer dizer simplesmente \(h/R\ll1\)**. São duas aproximações diferentes. A casca deve ser fina, mas a teoria rasa também pressupõe que a região deformada ocupe apenas uma pequena porção da esfera.

---

# 2. Pogorelov: grande indentação e dimple pós-flambado

Aqui a origem bibliográfica é um pouco mais complicada porque boa parte do trabalho original foi publicada em russo.

A bibliografia institucional de A. V. Pogorelov registra a sequência:

- **1965 — _Strictly Convex Shells under Postcritical Deformations. I. Spherical Shells_**, Kharkov University Press, 91 p.;
- **1965 — Parte II: _Loss of Stability of Shells_**;
- **1966 — _Geometric Theory of Stability of Shells_**, Nauka, Moscou, 296 p.;
- **1967 — _Geometrical Methods in Non-linear Theory of Elastic Shells_**, Nauka, Moscou, 280 p. [FTINT NΑN Ucrânia](https://ilt.kharkiv.ua/bvi/personnel/pogorelov_e.html)

Ou seja, a fonte conceitualmente original do que hoje chamamos de **Pogorelov dimple / Pogorelov ridge** está nessa série soviética de trabalhos sobre deformações pós-críticas.

A versão inglesa frequentemente citada hoje,

> **A. V. Pogorelov — _Bendings of Surfaces and Stability of Shells_**

é uma apresentação posterior e mais acessível do método, não a primeira publicação histórica da teoria.

---

# 3. Qual é a ideia física de Pogorelov?

Quando a indentação fica muito maior que a espessura, a esfera não responde simplesmente aumentando suavemente a deformação de Reissner.

Forma-se aproximadamente uma região invertida:

```
casca original

        ______
     .-'      '-.
    /            \
   /              \


grande indentação

        \      /
         \____/
        / ↑↑↑↑ \
       /  ridge \
```

Uma porção da casca fica aproximadamente **espelhada/invertida**, e a maior parte da energia elástica passa a concentrar-se numa faixa estreita ao redor do dimple, chamada de **Pogorelov ridge**.

A hipótese central é que boa parte da região invertida sofre uma deformação aproximadamente isométrica: há pouca extensão da superfície ali. A deformação de membrana e a flexão importantes ficam concentradas principalmente na região de transição. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Para esse regime, uma forma clássica da relação é

\[ \frac{\xi}{h} = \frac{1}{9\pi^2c^2} \left(\frac{R}{h}\right)^2 \left(\frac{F}{Eh^2}\right)^2, \]

com \(c\simeq0.19\) na formulação reproduzida na literatura moderna. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Isolando \(F\):

\[ \boxed{ F = 3\pi c \frac{E h^{5/2}}{R} \sqrt{\xi} } \]

e portanto a característica fundamental é

\[ \boxed{F\propto\sqrt{\xi}}. \]

Isso é radicalmente diferente da solução linear de Reissner:

\[ \text{Reissner:}\qquad F\propto\xi \]

versus

\[ \text{Pogorelov:}\qquad F\propto\sqrt{\xi}. \]

---

# 4. Regime de validade de Pogorelov

A condição assintótica fundamental é de **grande indentação em relação à espessura**:

\[ \boxed{\frac{\xi}{h}\gg1}. \]

Ao mesmo tempo, para continuar usando a descrição local/shallow-shell da esfera:

\[ \boxed{\xi\ll R}. \]

Então o regime ideal pode ser resumido como

\[ \boxed{ h\ll\xi\ll R } \]

para uma casca muito fina,

\[ h\ll R. \]

É nesse intervalo que aparece uma região invertida grande quando comparada à espessura, mas ainda pequena comparada ao raio global da esfera.

Estudos assintóticos modernos confirmam a lei

\[ F=O(\Delta^{1/2}), \qquad \Delta=\xi/h, \]

e recuperam o mecanismo energético do ridge de Pogorelov. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4841482/)

Mas existe uma sutileza importante.

## O modelo de “mirror buckling” não vale exatamente no ponto da força

Para uma **carga matemática pontual**, a solução puramente espelhada de Pogorelov produz comportamento singular quando \(r\to0\).

Uma análise assintótica moderna mostra que perto do indenter aparece outra região dominada por flexão; portanto, a imagem simples

> cap invertido + ridge + parte intacta

não é uniformemente válida até \(r=0\). [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4841482/)

Isso não destrói a famosa lei

\[ F\sim\sqrt{\xi}; \]

significa apenas que o **campo local imediatamente em torno de uma força pontual** precisa de uma solução interna adicional.

---

# 5. E aqui está a distinção fundamental: placas ≠ carga pontual

Se a esfera está entre duas placas:

```
=======================   placa superior
          ↓↓↓
        _______
      /         \
     |           |
      \_________/
          ↑↑↑
=======================   placa inferior
```

não existe uma carga matematicamente aplicada num único ponto.

Existe uma **região de contato** cujo:

- raio aumenta;
- perfil muda;
- pressão de contato não é uniforme;
- limite de contato se desloca;
- estado de tensão depende das condições de contato.

Portanto, não se deve simplesmente pegar a equação de Reissner ou Pogorelov e dizer que ela é a equação de uma esfera comprimida entre duas placas.

---

# 6. As fontes clássicas corretas para compressão entre placas

Para esse problema específico, as referências que você quer são **Updike & Kalnins**.

### Updike & Kalnins, 1970

**D. P. Updike & A. Kalnins**

> _Axisymmetric Behavior of an Elastic Spherical Shell Compressed Between Rigid Plates_

_Journal of Applied Mechanics_, **37(3)**, 635–640, 1970.

DOI:

`10.1115/1.3408592`

A referência bibliográfica e DOI são confirmados na literatura técnica. [Revista de Mecânica da China](https://pubs.cstam.org.cn/article/id/6888257bca140b564db48ff6)

Esse é o trabalho que deve ser associado a:

\[ \boxed{\text{casca esférica elástica + contato com placas rígidas}} \]

e não Reissner diretamente.

### Updike & Kalnins, 1972

Depois vem:

**D. P. Updike & A. Kalnins**

> _Axisymmetric Postbuckling and Nonsymmetric Buckling of a Spherical Shell Compressed Between Rigid Plates_

_Journal of Applied Mechanics_, **39(1)**, 172–178, 1972.

O trabalho descreve uma esfera completa comprimida entre duas placas paralelas. Inicialmente as regiões polares **achatam-se contra as placas**; a partir de uma deformação crítica, a região achatada pode flambear para dentro formando um dimple axisimétrico. Depois pode surgir uma instabilidade não axisimétrica secundária. O tratamento admite grandes deslocamentos/rotações, mantendo material elasticamente linear. [EurekaMag](https://eurekamag.com/research/105/763/105763785.php)

Essa sequência é fisicamente diferente do problema clássico de uma força pontual:

\[ \text{contato/achatamento} \rightarrow \text{flambagem do contato} \rightarrow \text{dimple} \rightarrow \text{possível flambagem não axisimétrica}. \]

---

# 7. Reissner × Pogorelov × placas

|Teoria|Carregamento|Deformação principal|Regime típico|Lei característica|
|---|---|---|---|---|
|**Reissner, 1946**|força concentrada|pequena indentação|\(\xi/h\ll1\)|\(F\propto\xi\)|
|**Pogorelov, 1960s**|indentação localizada / pós-flambagem|cap invertido + ridge|\(h\ll\xi\ll R\)|\(F\propto\sqrt{\xi}\)|
|**Updike–Kalnins, 1970**|placa(s) rígida(s)|achatamento com contato finito|contato pré-flambagem|problema de contato|
|**Updike–Kalnins, 1972**|duas placas rígidas|dimple e pós-flambagem|após instabilidade do contato|solução pós-crítica|

Essa é provavelmente a distinção mais importante para o seu levantamento.

---

## 8. Outra coisa que não devemos misturar: pressão externa

Pogorelov também trabalhou extensamente com **estabilidade de cascas sob pressão externa**, mas isso é um terceiro problema:

\[ p \rightarrow \text{toda a superfície da esfera} \]

e não

\[ F \rightarrow \text{um ponto} \]

nem

\[ F \rightarrow \text{área de contato da placa}. \]

A clássica pressão de flambagem de uma esfera perfeita,

\[ p_c= \frac{2E}{\sqrt{3(1-\nu^2)}} \left(\frac{h}{R}\right)^2, \]

é historicamente associada ao problema clássico de **Zoelly (1915)**; trabalhos modernos ainda apresentam explicitamente essa origem. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Então eu evitaria chamar essa expressão de “equação de Pogorelov”.

---

# Conclusão para sua pesquisa de bolas

Se a finalidade é construir uma lei física para uma **bola/casca esférica sendo comprimida**, eu classificaria as fontes assim:

\[ \boxed{ \text{pequena indentação pontual} \rightarrow \text{Reissner} } \]\[ \boxed{ \text{grande dimple localizado} \rightarrow \text{Pogorelov} } \]\[ \boxed{ \text{compressão contra superfície plana} \rightarrow \text{Updike \& Kalnins} } \]

Isso significa que **Reissner e Pogorelov são excelentes referências para os limites assintóticos da resposta da casca**, mas não devem ser apresentados como uma lei universal de força–deformação de uma bola entre duas placas.

**Dica:** para o seu modelo de física das bolas, eu usaria Reissner e Pogorelov como **regimes de referência/validação**, não como uma única curva de compressão. Para obter `rigidez`, `força × deformação` e `histerese` de uma bola comprimida entre placas, o caminho mais rigoroso é começar por **Updike–Kalnins + teoria de casca pneumática/contato**, acrescentando depois pressão interna e propriedades reais da carcaça. Isso evita justamente o erro de transformar uma equação de indentação pontual numa “lei universal de bola”.


-------------


# Reissner e Pogorelov — expressões publicadas e domínio de validade

Fui conferir as equações diretamente na fonte que as coloca lado a lado: **Abbasi et al., _Probing the buckling of pressurized spherical shells_, Journal of the Mechanics and Physics of Solids 155 (2021) 104545**. Apesar do título do artigo envolver cascas pressurizadas, a comparação específica com Reissner e Pogorelov é feita **sem carregamento de pressão**, \(p=0\), e para uma **força pontual concentrada**. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Há uma razão para eu usar essa transcrição, e não tentar reconstruir a fórmula a partir de trechos incompletos dos livros antigos: o PDF moderno imprime explicitamente as equações, numera-as como (6)–(8) e diz a quem são atribuídas. A edição original de Reissner está confirmada pelo Wiley, e a monografia de Pogorelov de 1988 pela AMS/Google Books, mas o acesso web ao interior completo dessas obras não permite conferir todas as páginas de forma segura. Não vou completar nada que não esteja visível na fonte. [Wiley Online Library](https://onlinelibrary.wiley.com/doi/pdf/10.1002/sapm1946251279?utm_source=chatgpt.com)

---

## 1. Reissner — pequena indentação por força concentrada

Abbasi et al. dizem explicitamente que estão recuperando a solução clássica de Reissner para

> um segmento de casca esférica fina e elástica submetido a uma **concentrated point force**. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

A expressão publicada por eles como Eq. (6), atribuída a Reissner, é:

\[ \boxed{ \frac{w_{\mathrm{Reissner}}(r)}{h} = \frac{\sqrt{12(1-\nu^2)}}{2\pi} \frac{R}{h} \frac{F}{Eh^2} \operatorname{kei} \left( \frac{r}{\ell} \right) } \tag{6} \]

com

\[ \boxed{ \ell= \sqrt{Rh}\, [12(1-\nu^2)]^{-1/4} } \]

A própria fonte define:

- \(r\): distância horizontal ao ponto de aplicação da força;
- \(F\): **força concentrada pontual**;
- \(\operatorname{kei}\): parte imaginária da função de Bessel–Kelvin modificada;
- \(R\): raio da casca;
- \(h\): espessura;
- \(E\): módulo de Young;
- \(\nu\): coeficiente de Poisson. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

No próprio ponto de indentação, \(r=0\), a mesma fonte fornece a Eq. (7):

\[ \boxed{ \frac{\xi}{h} = \frac{w_{\mathrm{Reissner}}(0)}{h} = - \frac{\sqrt{3(1-\nu^2)}}{4} \frac{R}{h} \frac{F}{Eh^2} } \tag{7} \] :chatgpt-content-reference{index="4"} Não estou rearranjando essa expressão nem introduzindo outra constante. ### Forma algébrica Mantendo apenas a estrutura publicada: \[ \frac{\xi}{h} \propto \frac{R}{h} \frac{F}{Eh^2}. \]

Portanto, a Eq. (7) é **linear em \(F\)**:

\[ F\sim\xi. \]

Isso também é declarado explicitamente pelos autores logo após a Eq. (7). [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

---

# 2. Qual é a geometria de contato da expressão de Reissner?

É importante ser rigoroso aqui.

Não é:

\[ \text{placa plana} \leftrightarrow \text{bola} \leftrightarrow \text{placa plana}. \]

É uma idealização do tipo

\[ \boxed{\text{casca esférica}+\text{força pontual localizada no polo}.} \]

Em uma formulação moderna das mesmas equações de shallow shell, Gomez, Moulton & Vella escrevem explicitamente:

\[ B\nabla^4w+ \frac{1}{R}\frac{1}{r}\frac{d}{dr}(r\psi) - \frac{1}{r}\frac{d}{dr} \left( \psi\frac{dw}{dr} \right) = -\frac{f}{2\pi}\frac{\delta(r)}{r}, \]

em que \(\delta(r)\) é a **delta de Dirac**. Ou seja, matematicamente a carga é aplicada em área de contato que tende a zero. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4841482/)

Isso é diferente de um indentador esférico de raio finito e, principalmente, diferente de uma placa rígida produzindo uma região de contato circular finita.

---

# 3. Estado de pressurização de Reissner nessa comparação

Aqui existe uma possível armadilha porque o artigo de Abbasi se chama _Probing the buckling of pressurized spherical shells_.

Mas as Eqs. (7) e (8) são comparadas especificamente no caso:

\[ \boxed{p=0} \]

O artigo diz que a curva da Fig. 7 corresponde à casca indentada no polo

> “in the absence of pressure loading”. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Portanto, a Eq. (7) transcrita acima **não inclui pressão interna**, nem pressão externa pré-aplicada como parâmetro.

Não devemos transformá-la em lei de uma bola pneumática simplesmente porque uma bola também é aproximadamente esférica.

---

# 4. Limite de validade publicado para Reissner

Abbasi et al. introduzem o regime como:

\[ \boxed{ \frac{\xi}{h}\lesssim1 } \]

e o chamam de **linear regime**. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Mas o próprio artigo fornece depois uma informação mais precisa.

Ao comparar FEM e teoria, eles observam que a transição ocorre aproximadamente em

\[ \boxed{ 0.3 \lesssim \frac{\xi}{h} \lesssim 0.5 } \]

e dizem que isso é consistente com o resultado clássico

\[ \boxed{ \xi<\frac{h}{3} } \]

para validade da teoria linear de cascas. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Portanto, eu não interpretaria

\[ \xi/h\lesssim1 \]

como um limite matemático rígido de validade. No artigo ele funciona mais como divisão prática entre os regimes.

A informação mais conservadora é:

\[ \xi/h\ll1 \]

como limite assintótico linear, enquanto o artigo identifica empiricamente a transição na faixa \(0.3\)–\(0.5\).

---

# 5. Outra condição: a aproximação de shallow shell

Abbasi et al. também afirmam que as equações simplificadas de Reissner são pertinentes a cascas rasas com relação aproximadamente

\[ \frac{\text{altura}}{\text{diâmetro}}\lesssim\frac18. \]

Mas fazem uma observação importante: elas também podem descrever uma casca globalmente profunda se **a carga, a deformação e as tensões estiverem localizadas numa região suficientemente rasa da superfície**. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Então existem duas condições conceitualmente diferentes:

\[ \text{pequena deformação} \]

e

\[ \text{região deformada geometricamente rasa/localizada}. \]

Uma não substitui a outra.

---

# 6. Pogorelov — grande indentação localizada

A mesma fonte passa então ao regime não linear.

Ela afirma:

> “When \(\xi/h\gtrsim1\), Pogorelov (1988) made use of geometric arguments and a general variational principle…”

e fornece a Eq. (8):

\[ \boxed{ \frac{\xi}{h} = \frac{w_{\mathrm{Pogorelov}}(0)}{h} = \frac{1}{9\pi^2c^2} \left(\frac{R}{h}\right)^2 \left( \frac{F}{Eh^2} \right)^2 } \tag{8} \]

com

\[ \boxed{c=0.19} \]

porque **esse valor está explicitamente impresso na fonte**. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Não acrescento outra expressão para \(c\), nem tento reconstruir sua definição a partir de outra convenção.

---

# 7. Forma algébrica de Pogorelov

Sem rearranjar coeficientes, a estrutura da Eq. (8) é:

\[ \frac{\xi}{h} \propto \left(\frac{R}{h}\right)^2 \left(\frac{F}{Eh^2}\right)^2. \]

Assim:

\[ F\sim\sqrt{\xi}. \]

Essa relação também é declarada explicitamente logo após a Eq. (8). [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

Portanto, comparando **somente a forma algébrica publicada**:

||Reissner|Pogorelov|
|---|---|---|
|Dependência de \(\xi\) em \(F\)|\(\xi\propto F\)|\(\xi\propto F^2\)|
|Equivalentemente, em termos de escala|\(F\sim\xi\)|\(F\sim\sqrt{\xi}\)|
|Regime indicado por Abbasi et al.|\(\xi/h\lesssim1\)|\(\xi/h\gtrsim1\)|
|Tipo|linear|não linear|

Não estou usando a continuidade entre as duas expressões para calcular ou “corrigir” nenhuma constante.

---

# 8. O que Pogorelov pressupõe geometricamente?

Essa é provavelmente a parte mais importante.

A fonte explica que o método de Pogorelov assume que, sob grande indentação, a superfície média da casca permanece próxima de um **mapeamento isométrico** da superfície inicial. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

A geometria é aproximadamente:

```
       superfície original

          _______
       .-'       '-.
     .'             '.
    /                 \


        após indentação

          \       /
           \_____/
          /     \
         /       \
```

Uma porção da casca é aproximadamente **refletida/invertida** em relação à configuração inicial.

Temos então:

\[ \text{região não deformada} \;|\; \text{ridge} \;|\; \text{região invertida}. \]

A energia fica fortemente concentrada na estreita região de transição — o **Pogorelov ridge**.

A fonte diz que a forma dessa região é obtida minimizando a energia de deformação associada à suavização da borda entre a parte não deformada e a parte refletida, usando deformações lineares de membrana e flexão na região de transição. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

---

# 9. Mas é novamente carga pontual

A Eq. (8) reproduzida por Abbasi não é uma equação de esmagamento entre duas placas.

Os autores apresentam Reissner e Pogorelov conjuntamente como soluções para

\[ \boxed{ \text{thin elastic spherical shell} + \text{concentrated point force}. } \] :chatgpt-content-reference{index="15"} E Gomez, Moulton & Vella definem explicitamente o problema de Pogorelov que analisam como: > **“point indentation of an unpressurized, spherical elastic shell.”** :chatgpt-content-reference{index="16"} Portanto, para essa formulação: \[ \boxed{p=0} \]

e

\[ \boxed{\text{indentação pontual}.} \]

---

# 10. Limite assintótico mais rigoroso para Pogorelov

Aqui vale distinguir o resumo prático de Abbasi da análise assintótica.

Abbasi escreve:

\[ \frac{\xi}{h}\gtrsim1. \]

Mas Gomez, Moulton & Vella, ao revisitar especificamente o problema de Pogorelov, formulam a análise no limite

\[ \boxed{ \Delta=\frac{\delta}{h}\gg1. } \] :chatgpt-content-reference{index="17"} Ou seja, o resultado de Pogorelov é propriamente uma teoria de **grande indentação relativa à espessura**, e não simplesmente uma lei universal válida a partir de exatamente \(\delta=h\). Além disso, como são usadas equações de shallow shell, eles exigem que a posição do ridge satisfaça \[ r_{\mathrm{ridge}} \sim (\delta R)^{1/2} \ll R. \] :chatgpt-content-reference{index="18"} Essa expressão implica geometricamente que o dimple ainda deve ser localizado numa pequena região da esfera. Os autores observam que isso pode coexistir com \[ \delta/h\gg1 \]

quando a casca é suficientemente fina,

\[ \boxed{ h/R\ll1. } \] :chatgpt-content-reference{index="19"} Portanto, o regime assintótico é melhor pensado como: \[ \boxed{ h\ll\delta \quad\text{e}\quad (\delta R)^{1/2}\ll R. } \]

Sem transformar isso numa nova fórmula força–deslocamento.

---

# 11. Há ainda um limite físico por perda de axisimetria

Gomez et al. apontam outra restrição muito importante: uma casca esférica submetida a essa indentação acaba perdendo a solução axisimétrica.

Eles relatam que isso ocorre aproximadamente quando

\[ \boxed{ \Delta\gtrsim10 } \]

e dão aproximadamente

\[ \Delta\approx14 \]

para

\[ \nu=0.3. \] :chatgpt-content-reference{index="20"} Isso cria uma situação interessante: \[ \underbrace{\Delta\gg1}_{\text{Pogorelov assintótico}} \]

mas, aumentando demais \(\Delta\),

\[ \underbrace{\text{instabilidade não axisimétrica}}_{\text{casca real pode abandonar a solução axisimétrica}}. \]

Portanto, a lei de Pogorelov é um resultado assintótico do ramo axisimétrico, mas não significa que uma casca física real permanecerá axisimétrica indefinidamente.

---

# 12. Uma limitação específica da indentação pontual de Pogorelov

Gomez et al. encontraram algo ainda mais importante.

O modelo clássico de **mirror buckling** não é uniformemente válido até o ponto \(r=0\).

A solução gera uma singularidade no campo de tensões quando se aproxima da força pontual. Por isso aparece uma região interna adicional, dominada por efeitos de flexão, perto do indenter. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4841482/)

Eles observam explicitamente que esse problema surge por causa da força pontual.

E fazem uma comparação muito pertinente:

> na indentação da casca **por um plano**, o contato ocorre na região do Pogorelov ridge e a estrutura da solução é diferente. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4841482/)

Esse trecho é praticamente uma advertência para **não confundir point indentation com flat-plate compression**.

---

# 13. Pressurização: resumo rigoroso

Para as duas equações transcritas:

### Reissner — Eq. (7)

No uso clássico comparado por Abbasi:

\[ \boxed{p=0} \]\[ \boxed{\text{força concentrada no polo}} \]\[ \boxed{\text{pequena indentação}} \]

Não há \(p\) na Eq. (7).

### Pogorelov — Eq. (8)

No problema clássico:

\[ \boxed{p=0} \]\[ \boxed{\text{força pontual localizada}} \]\[ \boxed{\text{grande indentação + região invertida/ridge}} \]

Gomez et al. descrevem expressamente o problema como uma casca esférica **unpressurized**. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC4841482/)

Isso deve ser separado de trabalhos posteriores que incorporam pressão interna ou externa às equações de shallow shell.

---

# 14. E uma bola esportiva comprimida entre placas?

Aqui eu **não aplicaria nenhuma das duas expressões** sem uma validação independente.

A situação de uma bola entre placas tem, em geral,

\[ a>0, \]

onde \(a\) é um raio de contato finito.

Então temos:

\[ \text{pressão de contato }q(r), \]

possível mudança de \(a\) com a deformação e, numa bola pneumática,

\[ p_{\mathrm{interno}}\neq0. \]

Nada disso aparece nas Eqs. (7) e (8).

A condição matemática usada nessas equações é muito mais próxima de

\[ q(r)\rightarrow \frac{F}{2\pi r}\delta(r), \]

isto é, uma força idealmente localizada.

Já compressão entre placas é um problema de **contato de área finita e duas condições de contato**.

A própria literatura distingue os dois problemas: trabalhos sobre esmagamento de cascas esféricas observam que Reissner tratou a pequena indentação causada por força pontual, enquanto Updike & Kalnins trataram diretamente o achatamento/compressão de casca esférica contra placas rígidas. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0734743X07001832?utm_source=chatgpt.com)

Portanto:

\[ \boxed{ \text{não há base nas fontes acima para usar Eq. (7) ou Eq. (8) como lei de uma bola esportiva comprimida entre placas.} } \]

---

# 15. Comparação final — sem extrapolar

|Propriedade|Reissner, Eq. (7)|Pogorelov, Eq. (8)|
|---|---|---|
|Objeto|casca esférica fina elástica|casca esférica fina elástica|
|Carga|força concentrada|força concentrada|
|Local|polo|polo|
|Contato matemático|pontual|pontual|
|Área finita de placa|não modelada|não modelada|
|Pressão na comparação clássica|\(p=0\)|\(p=0\)|
|Deformação|pequena|grande|
|Forma algébrica|\(\xi\propto F\)|\(\xi\propto F^2\)|
|Escala força–deslocamento|\(F\sim\xi\)|\(F\sim\sqrt{\xi}\)|
|Regime indicado por Abbasi|\(\xi/h\lesssim1\)|\(\xi/h\gtrsim1\)|
|Limite mais estrito|linearização; transição observada \(0.3\!-\!0.5\)|formalmente \(\delta/h\gg1\)|
|Hipótese espacial|deformação localizada/shallow|dimple localizado + ridge|
|Pressão interna de bola|não incluída|não incluída|

### Fontes primárias

A versão de registro do Wiley confirma:

**Eric Reissner, “Stresses and Small Displacements of Shallow Spherical Shells. I”, J. Math. Phys. 25 (1946), 80–85.** [Wiley Online Library](https://onlinelibrary.wiley.com/doi/pdf/10.1002/sapm194625180?utm_source=chatgpt.com)

**Eric Reissner, “Stresses and Small Displacements of Shallow Spherical Shells. II”, J. Math. Phys. 25 (1946), 279–300.** [Wiley Online Library](https://onlinelibrary.wiley.com/doi/pdf/10.1002/sapm1946251279?utm_source=chatgpt.com)

Para Pogorelov:

**A. V. Pogorelov, _Bendings of Surfaces and Stability of Shells_, Translations of Mathematical Monographs, vol. 72, AMS, 1988.** A AMS confirma a publicação e a série. [American Mathematical Society](https://www.ams.org/journals/notices/198810/198810FullIssue.pdf?utm_source=chatgpt.com)

Um detalhe bibliográfico: **a lista de referências de Abbasi et al. parece trocar os intervalos de páginas das Partes I e II de Reissner**. O metadata oficial do Wiley é inequívoco: **Parte I = 80–85; Parte II = 279–300**. [Infoscience](https://infoscience.epfl.ch/server/api/core/bitstreams/3072240c-3cb0-4822-97f3-2ab168639ff0/content)

**Dica:** para o levantamento das bolas, eu marcaria essas duas leis no banco de dados como `reference_limit_case: point_indentation_unpressurized_shell`, e não como `compression_force_curve`. Assim elas ficam disponíveis para validar tendências do motor físico sem acidentalmente virarem parâmetros experimentais de basquete, futebol, vôlei etc.