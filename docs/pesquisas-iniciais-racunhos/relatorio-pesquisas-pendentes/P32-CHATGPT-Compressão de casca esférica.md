> [!NOTE]
> Encontre estudos primários de compressão de cascas esféricas pressurizadas por sonda esférica ou placa plana. Procure equações e resultados experimentais que indiquem geometria do contato, pressão e regime de indentação; mantenha estudos de esferas separados de elipsoides e cilindros.

Encontrei um conjunto relativamente pequeno de trabalhos que realmente satisfazem o critério **“casca/membrana esférica pressurizada + compressão por sonda esférica ou superfície plana”**. A distinção mais importante é esta: há bons experimentos com **sonda hemisférica muito pequena**, bons experimentos com **placas planas**, mas o tratamento mais direto de uma **sonda esférica de raio finito arbitrário** é, até onde encontrei, principalmente teórico/numerérico.

Vou usar \(R\) para o raio da esfera, \(h\) ou \(t\) para a espessura, \(E\) para Young, \(\nu\) para Poisson, \(p\) para a diferença de pressão interna–externa e \(\delta\) para a indentação.

## 1. Estudos realmente esféricos

|Estudo|Geometria de contato|Pressão|Regime|Experimento?|Resultado principal|
|---|---|---|---|---|---|
|**Vella et al. 2012**|sonda hemisférica pequena, quase carga pontual|\(p\) constante|\(\delta\ll h\) e \(\delta\gg h\)|**Sim**|dois regimes aproximadamente lineares|
|**Couturier, Vella & Boudaoud 2022**|sonda esférica de raio \(R_o\), incluindo \(R_o\to\infty\) = placa|\(p\) prescrita|principalmente pequena indentação/contato pequeno|**Não**; teoria + numérico|lei explícita incluindo geometria da sonda|
|**Lacorre et al. 2024**|esfera entre duas paredes planas|isobárica, isotérmica, adiabática, isocórica|principalmente \(\delta\gg t\)|**Sim**|no caso isobárico, \(F\propto\delta^{4/3}\)|
|**Liu, Williams & Briscoe 1996**|microcápsula entre duas placas|líquido incompressível; \(p\) evolui|até 60% do diâmetro|**Sim**|força, geometria e ruptura medidas|
|**Bando et al. 2013**|microcápsula esférica entre placas|volume constante; \(p_{tr}\) evolui|até grande compressão/ruptura|**Sim**|\(F=\pi a^2p_{tr}\) na região plana|
|**Feng & Yang 1973**|esfera inflada entre duas placas|membrana inflada|grande deformação|Não|teoria clássica não linear|
|**Nadler 2010; Kumar & DasGupta 2013**|esfera inflada entre placas|fluido/gás interno|grande deformação|Não|contato, pressão, enrugamento, atrito|

Essa separação entre **pressão mantida constante** e **pressão que muda durante a compressão** é fundamental. Duas curvas \(F(\delta)\) de uma esfera aparentemente igual podem ter expoentes totalmente diferentes só por causa da condição termodinâmica. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0022509624002643?utm_source=chatgpt.com)

---

# 2. Vella et al. (2012): o experimento mais limpo com uma esfera pressurizada e uma pequena sonda

**D. Vella, A. Ajdari, A. Vaziri & A. Boudaoud, “The indentation of pressurized elastic shells: from polymeric capsules to yeast cells”, J. R. Soc. Interface 9, 448–455.**

É provavelmente a referência experimental mais importante se sua situação é uma **esfera pressurizada indentada localmente**.

O objeto experimental era uma bola esférica de borracha tipo _Pezzi_ com aproximadamente

\[ R=18.5\ {\rm cm}, \qquad h=1\ {\rm mm}, \qquad E\simeq2.3\ {\rm MPa}, \]

com \(\nu\simeq0.5\). A carga era aplicada por um **indentador com ponta hemisférica de raio aproximadamente 3 mm**. A escala lateral da deformação era da ordem de 3 cm; portanto, os autores justificam tratar os 3 mm como uma **carga praticamente pontual** para a teoria. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC3262421/?utm_source=chatgpt.com)

Os experimentos mostrados no artigo incluem pressões de aproximadamente

\[ p=1.2\ {\rm kPa} \quad\text{e}\quad p=5.4\ {\rm kPa}. \]

As curvas de carga e descarga foram repetidas e mostraram boa reprodutibilidade; os autores usaram velocidades de aproximadamente \(200\,\mu{\rm m/s}\) na carga e \(1000\,\mu{\rm m/s}\) na descarga. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

### Pequena indentação

A rigidez flexional da casca é

\[ B=\frac{Eh^3}{12(1-\nu^2)}. \]

A escala horizontal natural da deformação é

\[ \ell_b = \left( \frac{BR^2}{Eh} \right)^{1/4} \sim \sqrt{hR}. \]

Eles introduzem o parâmetro de pressão

\[ \tau= \frac{pR^2} {4\sqrt{EhB}}. \]

Para

\[ \delta=w_0\ll h, \]

a resposta é linear:

\[ F=k_1w_0, \]

com

\[ \boxed{ k_1= \frac{4\pi B}{\ell_b^2} \frac{\sqrt{\tau^2-1}} {\operatorname{arctanh}\sqrt{1-\tau^{-2}}} } \]

com a interpretação analítica apropriada para \(\tau<1\). [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

No limite de pressão elevada,

\[ \tau\gg1, \]

a rigidez fica aproximadamente

\[ \boxed{ k_1\simeq \frac{\pi pR}{\ln(2\tau)} } \]

e, portanto,

\[ F\simeq \frac{\pi pR} {\ln(2\tau)}\,\delta . \]

Isso mostra algo interessante: mesmo sendo dominada pela pressão, a rigidez de pequena indentação ainda guarda uma dependência logarítmica da elasticidade/espessura da casca.

### Grande indentação

Quando

\[ \delta\gg h \]

e a pressão é suficientemente grande, surge outro regime aproximadamente linear:

\[ \boxed{ F\simeq\pi pR\,\delta . } \]

A configuração de grande deformação se aproxima de uma região esférica **invertida**, o chamado _mirror buckling_. Os experimentos nas pressões de 1,2 e 5,4 kPa acompanham bem a transição prevista pela teoria e pelos elementos finitos. [iMechanica](https://imechanica.org/sites/default/files/Vella%20et%20al%202011-RSIF.pdf)

Então Vella dá uma sequência bastante clara:

\[ \boxed{ \delta\ll h: \quad F\simeq \frac{\pi pR}{\ln(2\tau)}\delta } \]

e

\[ \boxed{ \delta\gg h: \quad F\simeq \pi pR\delta. } \]

Mas existe uma limitação importante para o que você procura: **a ponta hemisférica foi propositalmente pequena**, de modo que esse experimento não valida sistematicamente os efeitos de um raio de sonda \(R_o\) comparável ao raio da casca.

---

# 3. Couturier, Vella & Boudaoud (2022): a referência direta para sonda esférica de raio finito

**E. Couturier, D. Vella & A. Boudaoud, “Compression of a pressurized spherical shell by a spherical or flat probe”, Eur. Phys. J. E 45, 13.**

Esse artigo é especialmente importante para sua pergunta porque considera explicitamente:

\[ \boxed{\text{sonda esférica de raio }R_o} \]

e o limite

\[ R_o\rightarrow\infty \]

representa uma **placa plana**. [DOI](https://doi.org/10.1140/epje/s10189-022-00166-6?urlappend=%3Futm_source%3Dresearchgate.net%26utm_medium%3Darticle&utm_source=chatgpt.com)

Porém, há que marcar isto claramente:

> **Não é um novo estudo experimental.**
> 
> É uma extensão teórica, resolvida numericamente, do trabalho de Vella.

Ou seja, é excelente para a equação de contato, mas não deve ser citado como validação experimental de diferentes raios de sonda.

A geometria é axisimétrica e sem atrito. O bordo da região de contato ocorre em \(s=s_c\).

No contato com a sonda,

\[ \Psi(s_c) = -s_c\left( \frac1R+\frac1{R_o} \right), \]

e

\[ \Psi'(s_c) = -\left( \frac1R+\frac1{R_o} \right). \]

Isso deixa explícito onde entra a **curvatura relativa do contato**:

\[ \boxed{ \frac1R+\frac1{R_o}. } \]

Para uma placa,

\[ \frac1{R_o}=0. \]

Para uma sonda convexa pequena, \(1/R_o\) aumenta e a região de contato muda substancialmente. [Yakari](https://yakari.polytechnique.fr/Django-pub/documents/vella2022rp-1pp.pdf)

Eles definem

\[ \epsilon = \sqrt{\frac{B}{EhR^2}} = \frac{h} {R\sqrt{12(1-\nu^2)}}, \]

e

\[ \hat p = \frac{pR}{\epsilon Eh}. \]

Note que

\[ \frac{\hat p}{4}=\tau \]

na notação do trabalho anterior de Vella.

Para **pequeno contato**,

\[ s_c\ll R\sqrt{\epsilon}, \]

e pequena deformação, eles obtêm uma relação da forma

\[ w_0= \frac{ R\epsilon(1+R/R_o) }{ k_1 \left[ k_2-k_3 \ln\left( \frac{s_c}{R\sqrt{\epsilon}} \right) \right] }, \]

com

\[ k_3=\frac1{4\pi}, \]

e uma expressão correspondente para a força:

\[ F= \frac{ \epsilon^2ERh(1+R/R_o) }{ k_2-k_3 \ln\left( \frac{s_c}{R\sqrt{\epsilon}} \right) }. \]

Ao dividir uma expressão pela outra, ocorre um resultado muito interessante:

\[ \boxed{ F=\epsilon Eh\,k_1\,w_0 . } \]

Ou seja, **no limite de contato muito pequeno**, o raio da sonda desaparece da rigidez \(F/w_0\) em primeira ordem. A geometria do indentador continua alterando o **raio da mancha de contato**, mas não a rigidez linear dominante. [Yakari](https://yakari.polytechnique.fr/Django-pub/documents/vella2022rp-1pp.pdf)

É justamente por isso que o pequeno indentador do experimento de Vella podia funcionar tão bem como “força pontual”.

O artigo também recupera aproximadamente

\[ k_1\rightarrow8 \]

em baixa pressão, enquanto em pressão elevada

\[ k_1 \sim \frac{\pi\hat p}{\ln\hat p}. \]

Portanto, esse é o melhor artigo que encontrei para fazer a ponte matemática

\[ \boxed{ \text{ponta quase pontual} \rightarrow \text{sonda esférica} \rightarrow \text{placa plana}. } \]

Mas repito a distinção: **teoria + solução numérica, sem campanha experimental própria variando \(R_o/R\)**. [arXiv](https://arxiv.org/abs/2111.09710?utm_source=chatgpt.com)

---

# 4. Lacorre et al. (2024): experimento moderno de esfera pressurizada entre placas planas

**P. Lacorre, L. Fiore, J.-M. Linares & L. Tadrist, “Pressurized membranes between walls: Thermodynamic process changes force and stiffness”, JMPS 192, 105798.**

Para **placa plana e grande deformação**, esse é provavelmente o estudo experimental mais diretamente útil que encontrei.

Eles comprimem uma **membrana esférica de borracha pressurizada entre duas paredes rígidas**, com contato assumido sem atrito. Força e indentação são medidas experimentalmente, e os mesmos testes são reproduzidos por elementos finitos. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0022509624002643?utm_source=chatgpt.com)

O grande diferencial é que eles separam explicitamente quatro condições:

\[ \text{isobárica}, \quad \text{isotérmica}, \quad \text{adiabática}, \quad \text{isocórica}. \]

No caso isobárico,

\[ p=\text{constante} \]

durante toda a compressão, porque o sistema pode trocar fluido com um reservatório.

É precisamente a condição mais próxima da hipótese usada no Vella/Couturier.

### Pequena indentação por parede plana

O artigo resume o resultado de Couturier para

\[ \delta\ll t \]

e alta pressão como

\[ \boxed{ F\simeq \frac{\pi pR_0} {3(1-\nu^2)} \,\delta . } \] :chatgpt-content-reference{index="10"} ### Grande indentação Para \[ \delta\gg t, \]

a física muda.

Em vez da lei pontual

\[ F\sim\delta, \]

o contato plano cresce de área e os experimentos isobáricos encontram

\[ \boxed{ F\propto\delta^{4/3}. } \]

A lei \(4/3\) aparece durante aproximadamente **1,5 décadas de indentação** tanto nos experimentos quanto nos elementos finitos. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0022509624002643?utm_source=chatgpt.com)

Isso é extremamente relevante para não fazer uma generalização incorreta:

\[ \boxed{ \text{sonda pontual, alta }p: F\sim\delta } \]

mas

\[ \boxed{ \text{placa plana, contato grande, alta }p: F\sim\delta^{4/3}. } \]

O motivo é geométrico: na placa, a área que recebe a reação de pressão aumenta conforme a compressão avança.

Eles também verificam experimentalmente casos **isobárico e adiabático**, e os FEA reproduzem as curvas força–indentação de pequena até grande indentação. A ordem de rigidez encontrada é

\[ \text{isobárica} < \text{isotérmica} < \text{adiabática} < \text{isocórica}. \] :chatgpt-content-reference{index="12"} Essa referência é, na minha avaliação, a melhor contraparte experimental moderna de **placa plana** ao artigo de Vella sobre **indentação localizada**. --- # 5. Liu, Williams & Briscoe (1996): cápsula esférica real entre placas **K. K. Liu, D. R. Williams & B. J. Briscoe, “Compressive deformation of a single microcapsule”, Phys. Rev. E 54, 6673–6680.** É um experimento clássico de compressão de uma única microcápsula. As cápsulas eram aproximadamente \[ D\simeq65\,\mu{\rm m} \]

e consistiam em uma película polimérica fina envolvendo líquido. Elas eram comprimidas entre **duas placas paralelas**, enquanto força e deslocamento eram medidos simultaneamente. [APS Journals](https://journals.aps.org/pre/abstract/10.1103/PhysRevE.54.6673?utm_source=chatgpt.com)

A compressão chegou a

\[ \frac{\Delta D}{D_0}\simeq0.60, \]

ou aproximadamente **60% do diâmetro inicial**.

Além de \(F(\delta)\), eles observaram por microscopia:

- crescimento do diâmetro lateral;
- forma deformada;
- falha/ruptura da membrana.

O modelo é uma membrana esférica elástica não linear contendo **fluido incompressível**, baseado na formulação de Feng & Yang modificada posteriormente por Lardner & Pujara. [APS Journals](https://journals.aps.org/pre/abstract/10.1103/PhysRevE.54.6673?utm_source=chatgpt.com)

Esse detalhe muda bastante a interpretação da pressão:

\[ \boxed{p\neq\text{constante}} \]

em geral.

Conforme a cápsula é esmagada, o modelo calcula a diferença de pressão necessária para satisfazer o equilíbrio e a restrição do fluido.

O artigo relata boa consistência entre teoria e observações experimentais. Nas informações do texto integral indexado, a compressão foi feita a cerca de

\[ 2\,\mu{\rm m/s}, \]

e uma condição próxima da ruptura fornece uma pressão calculada da ordem de

\[ p\sim26\ {\rm kPa} \]

para uma aproximação próxima de 58%. [ResearchGate](https://www.researchgate.net/publication/13323196_Compressive_deformation_of_a_single_microcapsule?utm_source=chatgpt.com)

Portanto, é um ótimo estudo para **contato plano esférico real**, mas não deve ser colocado na mesma curva de Vella como se ambos mantivessem \(p\) constante.

---

# 6. Bando et al.: contato plano, área de contato e pressão aparecem diretamente na equação

Os trabalhos de **Bando** são particularmente úteis se seu interesse é ligar

\[ \text{força} \leftrightarrow \text{pressão} \leftrightarrow \text{área de contato}. \]

No trabalho de 2013 sobre cápsulas APA, as microcápsulas tinham aproximadamente **200–300 μm de diâmetro** e eram comprimidas entre duas placas rígidas paralelas. O estudo compara cálculo e experimento. [ResearchGate](https://www.researchgate.net/publication/257789132_Deformation_analysis_of_microcapsules_compressed_by_two_rigid_parallel_plates?utm_source=chatgpt.com)

Um exemplar usado na análise tinha aproximadamente

\[ D_0=240\,\mu{\rm m}, \]

espessura

\[ h\simeq7.75\,\mu{\rm m}, \]

e módulo

\[ E\simeq1.9\ {\rm MPa}. \]

A compressão experimental alcançou aproximadamente

\[ \delta/R_0\simeq0.40, \]

com ruptura próxima de

\[ \delta/R_0\simeq0.50. \] :chatgpt-content-reference{index="17"} O equilíbrio normal da membrana é escrito como \[ \boxed{ \kappa_sT_s+ \kappa_\phi T_\phi = p_{tr}, } \]

onde

\[ p_{tr}=p_i-p_e \]

é a pressão transmural.

Mas o resultado mais interessante ocorre justamente na região plana de contato.

Se \(a\) é o raio da mancha circular de contato, então

\[ \boxed{ F=\pi a^2p_{tr}. } \] :chatgpt-content-reference{index="18"} Isso é fisicamente muito transparente: \[ F= \underbrace{p_{tr}}_{\text{pressão}} \times \underbrace{\pi a^2}_{\text{área de contato}}. \]

É exatamente o tipo de relação que desaparece numa aproximação de carga pontual.

O modelo assume volume interno constante, portanto

\[ p_{tr}=p_{tr}(\delta) \]

aumenta de modo não linear durante a compressão. A figura do artigo mostra essa subida e também o crescimento da região de contato. [J-STAGE](https://www.jstage.jst.go.jp/article/jbse/8/1/8_40/_pdf)

Há histerese na curva experimental força–deslocamento. Os autores atribuem parte dela à permeação de líquido. Na pequena deformação, o modelo tende a subestimar a força porque ele despreza rigidez flexional; em deformações maiores, a hipótese de impermeabilidade também começa a falhar. [J-STAGE](https://www.jstage.jst.go.jp/article/jbse/8/1/8_40/_pdf)

Isso faz de Bando um bom aviso metodológico: uma cápsula física pode ser fina, mas **não significa que dobramento seja desprezível justamente no começo do contato**.

O trabalho posterior de Bando & Yamaguchi (2017) adiciona ainda **pré-estiramento causado por diferença osmótica de pressão**, ajustado usando as curvas experimentais de compressão entre placas. [Life Science Global](https://lifescienceglobal.com/index.php/jmst/article/view/4841?utm_source=chatgpt.com)

---

# 7. Teoria clássica de esfera entre placas

Dois trabalhos antigos/teóricos ajudam a entender de onde vieram esses modelos.

**Feng & Yang (1973)** formularam o problema de uma **membrana esférica não linear inflada entre duas grandes placas rígidas**. Usaram uma lei constitutiva tipo Mooney e dividiram matematicamente a superfície em região livre e região em contato. O trabalho prevê a característica não linear de “mola” e possíveis instabilidades. É teoria, não uma campanha experimental. [SciSpace](https://scispace.com/institutions/carnegie-mellon-university-2nn2m0cz/1973?utm_source=chatgpt.com)

**Nadler (2010)** generalizou a situação para uma membrana esférica não linear contendo um fluido geral, calculando simultaneamente força de contato, tensões e pressão interna. Uma das previsões é a transição entre configuração sem enrugamento e configuração parcialmente enrugada. A rigidez flexional é considerada nula: é estritamente um modelo de membrana. [ScienceDirect](https://www.sciencedirect.com/science/article/abs/pii/S0020746209002030?utm_source=chatgpt.com)

**Kumar & DasGupta (2013)** tratam uma esfera hiperlástica Mooney–Rivlin pressionada entre duas placas, inclusive distinguindo contato sem atrito, _no-slip_ e _stick-slip_. A extensão da região plana é descrita por um ângulo de contato \(\Gamma_c\). O gás é tratado como um sistema isotérmico durante a compressão. Também é essencialmente teórico. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0020746213001303?utm_source=chatgpt.com)

---

# 8. O que não deve ser misturado: elipsoides e cilindros

Eu **não usaria resultados de elipsoides ou cilindros como validação das leis acima**.

Há, por exemplo, outro trabalho de Vella e colaboradores sobre **cascas elipsoidais e cilíndricas** e o trabalho de Lazarus, Florijn & Reis sobre rigidez induzida pela geometria em cascas pressurizadas não esféricas. São relevantes para entender efeitos de curvatura, mas pertencem a outra classe geométrica. [APS Journals](https://journals.aps.org/prl/abstract/10.1103/PhysRevLett.109.144302?utm_source=chatgpt.com)

Em uma esfera,

\[ \kappa_1=\kappa_2=\frac1R. \]

Num elipsoide,

\[ \kappa_1\neq\kappa_2 \]

em geral, e ambas mudam com a posição.

Num cilindro,

\[ \kappa_1=\frac1R, \qquad \kappa_2=0. \]

Isso muda a forma como tensão de membrana, pressão e curvatura participam da rigidez. Portanto, uma lei de indentação de cilindro ou elipsoide **não deve ser transplantada diretamente para a esfera**.

---

## O quadro físico que emerge

Os trabalhos permitem separar bem quatro regimes:

|Configuração|Regime|Tendência principal|
|---|---|---|
|sonda muito pequena|\(\delta\ll h\)|\(F=k\delta\), com \(k\) dependente de \(p,E,h,R\)|
|sonda quase pontual, alta \(p\)|\(\delta\gg h\)|\(\boxed{F\simeq\pi pR\delta}\)|
|sonda esférica, contato pequeno|\(\delta\) pequena|raio da sonda altera \(a\), mas pouco a rigidez dominante|
|placa plana, contato grande, \(p=\) constante|\(\delta\gg h\)|\(\boxed{F\propto\delta^{4/3}}\)|
|placa + cápsula fechada|deformação grande|\(p=p(\delta)\); resposta mais rígida e dependente da termodinâmica|

O ponto que eu consideraria mais importante para o seu projeto é: **não existe uma única “lei de compressão de esfera pressurizada”**. A geometria do indentador passa a ser crucial justamente quando a região de contato deixa de ser pequena. Vella e Couturier mostram por que a ponta pequena quase não “enxerga” seu próprio raio; Lacorre mostra experimentalmente o que acontece quando esse limite deixa de valer e a superfície de contato cresce.

Também encontrei um provável **vazio experimental interessante**: há validação física muito boa para a ponta hemisférica pequena de Vella e para a placa plana de Lacorre/Liu/Bando, mas não encontrei uma campanha experimental primária sistemática em que se varie, mantendo o resto controlado,

\[ \boxed{\frac{R_o}{R}} \]

de uma pequena sonda esférica até uma sonda grande, validando diretamente as equações de Couturier. Isso não prova que tal estudo não exista, mas ele não apareceu nesse levantamento primário.

**Minha dica:** se você está tentando construir ou validar uma fórmula para compressão de uma bola/casca real por uma superfície curva, eu usaria **Couturier 2022 como equação geométrica**, **Vella 2012 como limite experimental de \(R_o/R\ll1\)** e **Lacorre 2024 como limite experimental \(R_o/R\to\infty\)**. Essa combinação dá dois extremos experimentais e uma teoria contínua entre eles, sem misturar elipsoides ou cilindros.

> [!NOTE]
> Separe as expressões de Couturier et al. para probe esférica e placa plana, indicando raio/curvatura, pressão, indentação e regime de cada uma. Depois resuma o domínio geométrico distinto de Sun–Paulose. Cite as equações e não misture esfera, elipsoide e cilindro nem trate uma força de indentação como lei universal de uma bola.

Sim. A leitura correta é separar **o problema de contato de Couturier–Vella–Boudaoud** do **problema de rigidez local por força pontual de Sun–Paulose**. Eles compartilham linguagem de “indentação”, mas não representam a mesma geometria experimental.

## 1. Couturier et al. (2022): o corpo deformado é uma **casca esférica**

O objeto é sempre uma casca esférica pressurizada de raio \(R\), espessura \(h\), módulo \(E\) e Poisson \(\nu\). O que muda é o indentador: uma esfera rígida de raio \(R_o<\infty\), ou o limite \(R_o\rightarrow\infty\), que é a placa plana. A pressão \(p\) entra como parâmetro prescrito; no estado distante do contato,

\[ \Sigma(\infty)=\frac{pR}{2}. \]

O problema é axisimétrico e sem atrito. [arXiv](https://arxiv.org/abs/2111.09710)

Os autores usam

\[ \epsilon= \frac{h}{R\sqrt{12(1-\nu^2)}}, \tag{22} \]\[ \hat p=\frac{pR}{\epsilon Eh}, \tag{23} \]

e a escala lateral de flexão

\[ \ell_b=R\sqrt{\epsilon}\sim\sqrt{Rh}. \]

As fórmulas analíticas simples de Eqs. (24)–(29) requerem, além da casca fina,

\[ \boxed{ \hat s_c=\frac{s_c}{R\sqrt{\epsilon}}\ll1 } \]

e são derivadas no regime de **pequena compressão**, que o texto caracteriza como aproximadamente \(w_0\lesssim h\). O tratamento não linear numérico vai além disso, mas as fórmulas fechadas abaixo não devem ser extrapoladas automaticamente. [arXiv](https://arxiv.org/abs/2111.09710)

---

# 2. Couturier: **probe esférica**

Aqui

\[ \boxed{R_o<\infty} \]

é o raio da esfera rígida usada como indentador.

É importante distinguir:

- \(R\): raio da **casca esférica deformável**;
- \(R_o\): raio da **probe rígida**;
- \(s_c\): raio/coordenada meridional da borda da região de contato;
- \(w_0\): indentação vertical no centro.

### Curvatura do contato

A geometria entra diretamente nas condições de contato, Eq. (3):

\[ \boxed{ \Psi(s_c) = -s_c \left( \frac1R+\frac1{R_o} \right) } \]

e

\[ \boxed{ \Psi'(s_c) = -\left( \frac1R+\frac1{R_o} \right). } \]

Há ainda

\[ \Sigma'(s_c) = \frac{Eh\sqrt{\epsilon}\,s_c}{8R} \left[ 1-\left(\frac{R}{R_o}\right)^2 \right]. \tag{3} \]

Portanto, a curvatura da probe não é um detalhe: ela aparece explicitamente na **condição geométrica do contato**. [arXiv](https://arxiv.org/pdf/2111.09710)

O regime de _shallow shell_ exige localmente

\[ s\ll R, \qquad s\ll R_o, \tag{5} \]

além de pequenas deformações de membrana e rotações moderadas. Os autores ressaltam que isso não impõe necessariamente uma probe pequena; o requisito é que **a região efetivamente deformada/de contato seja pequena relativamente aos raios de curvatura**. [arXiv](https://arxiv.org/pdf/2111.09710)

---

## 2.1 Indentação versus tamanho do contato

No limite

\[ s_c\ll R\sqrt{\epsilon}, \]

Couturier et al. encontram

\[ \boxed{ w_0 = R\epsilon \frac{1+R/R_o} { k_1 \left[ k_2-k_3 \ln \left( \frac{s_c}{R\sqrt{\epsilon}} \right) \right] } } \tag{24} \]

com

\[ \boxed{ k_1= \frac{ 4\pi\sqrt{(\hat p/4)^2-1} }{ \operatorname{arctanh} \sqrt{1-(\hat p/4)^{-2}} } } \tag{25} \]\[ k_2= \frac{\hat p}{8k_1} + \frac{\gamma-\ln2}{4\pi}, \tag{26} \]\[ k_3=\frac1{4\pi}. \tag{27} \] :chatgpt-content-reference{index="4"} Já a força para essa mesma mancha de contato é \[ \boxed{ F= \epsilon^2ERh\, \frac{1+R/R_o} { k_2-k_3 \ln\left( s_c/(R\sqrt{\epsilon}) \right) } } \tag{28} \] :chatgpt-content-reference{index="5"} Aqui a dependência geométrica é muito clara: \[ \boxed{1+\frac{R}{R_o}}. \]

Quanto menor \(R_o\), maior a curvatura da probe e diferente será a relação entre \(s_c\) e \(w_0\).

---

## 2.2 Mas a rigidez linear perde \(R_o\) na ordem dominante

Eliminando \(s_c\) entre (24) e (28), os autores obtêm

\[ \boxed{ F=\epsilon Eh\,k_1\,w_0. } \tag{29} \]

Esse é um resultado bastante específico:

> para **pequena indentação + região de contato pequena**, a rigidez força–indentação de primeira ordem é independente de \(R_o\).

O próprio artigo chama isso de surpreendente. A dependência do tamanho da probe reaparece em ordens superiores da expansão; Eq. (30) mostra explicitamente uma correção dependente de \(R/R_o\). [arXiv](https://arxiv.org/abs/2111.09710)

Isso **não significa**

\[ \text{“o raio do objeto que comprime nunca importa”.} \]

Significa apenas

\[ \boxed{ \frac{s_c}{R\sqrt{\epsilon}}\ll1 \quad\Longrightarrow\quad \frac{F}{w_0} \text{ é independente de }R_o \text{ na ordem dominante.} } \]

A própria geometria de contato continua dependendo de \(R_o\).

---

## 2.3 Pressão baixa e pressão alta

A Eq. (25) contém a pressão através de \(\hat p\).

Os autores dão os limites:

\[ k_1\sim8, \qquad \hat p\ll1, \]

e

\[ k_1\sim \frac{\pi\hat p}{\ln\hat p}, \qquad \hat p\gg1. \] :chatgpt-content-reference{index="7"} Portanto, no mesmo regime **linear/local de pequeno contato**, Eq. (29) leva, em alta pressão, a \[ \frac{F}{w_0} \sim \epsilon Eh \frac{\pi\hat p}{\ln\hat p}. \]

Como

\[ \hat p=\frac{pR}{\epsilon Eh}, \]

segue

\[ \boxed{ F \sim \frac{\pi pR}{\ln\hat p}\,w_0, \qquad \hat p\gg1, } \]

como assíntota da rigidez local.

Isso continua sendo uma **lei de indentação local da casca esférica**, e não uma lei constitutiva universal de uma bola comprimida.

---

# 3. Couturier: **placa plana**

A placa não recebe uma teoria completamente diferente. Ela é o limite geométrico preciso

\[ \boxed{R_o\rightarrow\infty} \]

da mesma formulação.

Logo,

\[ \frac1{R_o}\rightarrow0, \qquad \frac{R}{R_o}\rightarrow0. \]

O artigo explicitamente identifica \(R/R_o=0\) como o caso plano. [arXiv](https://arxiv.org/abs/2111.09710)

## Curvatura

Agora a curvatura da ferramenta é

\[ \boxed{\kappa_o=0}. \]

As condições da Eq. (3) tornam-se

\[ \boxed{ \Psi(s_c)=-\frac{s_c}{R} } \]\[ \boxed{ \Psi'(s_c)=-\frac1R } \]

e

\[ \boxed{ \Sigma'(s_c) = \frac{Eh\sqrt{\epsilon}\,s_c}{8R}. } \]

Ou seja, isso é **contato entre uma casca esférica curva e uma superfície de curvatura zero**.

Não é equivalente a uma sonda pontual.

---

# 4. Expressões da placa no regime de pequeno contato

Basta aplicar

\[ R/R_o=0 \]

às Eqs. (24) e (28).

A indentação passa a ser

\[ \boxed{ w_0 = \frac{R\epsilon} { k_1 \left[ k_2-k_3 \ln \left( \frac{s_c}{R\sqrt{\epsilon}} \right) \right] } } \tag{24, }R_o\to\infty \]

e a força

\[ \boxed{ F= \frac{ \epsilon^2ERh }{ k_2-k_3 \ln \left( \frac{s_c}{R\sqrt{\epsilon}} \right) } } \tag{28, }R_o\to\infty . \]

Eliminando \(s_c\),

\[ \boxed{ F=\epsilon Eh\,k_1w_0. } \tag{29} \]

Portanto:

\[ K_{\text{flat}} \equiv\frac{F}{w_0} = \epsilon Eh\,k_1 \]

na ordem dominante de **pequena indentação + pequeno contato**. [arXiv](https://arxiv.org/pdf/2111.09710)

É aqui que pode surgir uma interpretação errada.

A Eq. (29) não diz que uma placa plana e uma esfera grande produzirão a mesma curva força–compressão para qualquer deformação. Ela diz somente que elas têm a mesma rigidez inicial dominante quando a região de contato ainda é assintoticamente pequena.

---

# 5. O que Couturier diz para placa em **grande indentação**

Aqui a distinção é crucial.

As fórmulas (24), (28) e (29) foram deduzidas após assumir

\[ \hat s_c\ll1 \]

e pequena compressão. Para deformações maiores, Couturier resolve o problema não linear numericamente. [arXiv](https://arxiv.org/abs/2111.09710)

Para placa plana, em pressão elevada e grande deslocamento, eles relatam que recuperam o **limite de membrana**:

\[ \boxed{ F\sim p\,A_c, } \]

isto é, força da ordem da pressão multiplicada pela área de contato. O artigo descreve esse comportamento, mas não apresenta ali uma nova expressão fechada universal \(F(w_0)\) para toda a grande compressão. [arXiv](https://arxiv.org/abs/2111.09710)

Portanto, seria incorreto pegar

\[ F=\epsilon Eh\,k_1w_0 \]

e usá-la até a esfera ficar fortemente achatada contra uma placa.

O regime mudou porque

\[ A_c=A_c(w_0) \]

cresce e passa a dominar a resposta.

---

## 6. Resumo: probe esférica versus placa em Couturier

||Probe esférica|Placa plana|
|---|---|---|
|Casca deformada|esfera, raio \(R\)|esfera, raio \(R\)|
|Ferramenta|esfera rígida \(R_o\)|plano|
|Curvatura da ferramenta|\(1/R_o\)|\(0\)|
|Limite geométrico|\(R_o<\infty\)|\(R_o\to\infty\)|
|Condição de contato|\(1/R+1/R_o\)|\(1/R\)|
|Parâmetro geométrico|\(R/R_o\)|\(0\)|
|Pressão|\(p\), via \(\hat p=pR/(\epsilon Eh)\)|idem|
|Indentação|\(w_0\)|\(w_0\)|
|Mancha de contato|\(s_c\)|\(s_c\)|
|Fórmula fechada simples|\(w_0\lesssim h,\ s_c\ll R\sqrt\epsilon\)|mesmo regime|
|Rigidez dominante|\(\epsilon Eh k_1\)|\(\epsilon Eh k_1\)|
|Grande contato|solução não linear|tende ao regime \(F\sim pA_c\)|

Esse é o sentido correto de “independente da geometria da probe” na conclusão de Couturier: **independência somente da rigidez linear de primeira ordem**, não independência completa da mecânica de contato. [arXiv](https://arxiv.org/abs/2111.09710)

---

# 7. Sun–Paulose é outro problema geométrico

Agora vale zerar mentalmente Couturier.

O artigo de **Wenqian Sun & Jayson Paulose, Phys. Rev. E 104, 025004 (2021)** estuda principalmente

\[ \boxed{\text{cascas esferoidais/elipsoidais e cilíndricas}} \]

submetidas a **uma força pontual localizada**, no regime de resposta linear.

Não é um artigo sobre contato de uma bola com uma segunda esfera de raio \(R_o\), nem sobre uma região circular de contato com placa. O próprio trabalho formula a carga como uma força pontual \(F\delta^2(\mathbf x)\). [APS Journals](https://journals.aps.org/pre/abstract/10.1103/PhysRevE.104.025004)

---

# 8. Geometria local de Sun–Paulose

Em vez de um único raio \(R\), aparecem **dois raios principais de curvatura**

\[ \boxed{R_x,\qquad R_y}. \]

Para o esferoide analisado no equador,

\[ R_x=\frac{a^2}{c}, \qquad R_y=\frac{b^2}{c}, \]

na parametrização usada pelos autores. [arXiv](https://arxiv.org/abs/2103.06307)

O operador geométrico da teoria de casca rasa é

\[ \boxed{ \Delta_V = \frac1{R_y}\partial_{xx} + \frac1{R_x}\partial_{yy}. } \]

Isso já mostra por que não se deve transformar esse problema em uma esfera colocando simplesmente algum “raio médio”.

---

## 9. É rigidez de **indentação pontual linear**

Sun–Paulose definem

\[ \boxed{ k = -\frac{F}{u_{3,1}(\mathbf x=0)} } \tag{3.2} \]

ou, chamando a indentação local de

\[ \delta=-u_{3,1}(0), \]

temos simplesmente

\[ \boxed{F=k\delta} \]

dentro da **linearização**.

A rigidez é obtida por

\[ \boxed{ k= \left[ \int \frac{d^2q}{(2\pi)^2} \frac1{\tilde k(\mathbf q)} \right]^{-1}. } \tag{3.2} \] :chatgpt-content-reference{index="15"} E \[ \begin{aligned} \tilde k(\mathbf q) ={}& \kappa q^4 + \frac{Y}{q^4} \left( \frac{q_x^2}{R_y} + \frac{q_y^2}{R_x} \right)^2 \\ &+ \frac12pR_yq^2 + \frac12pR_y \left( 1-\frac{R_y}{R_x} \right)q_y^2 . \end{aligned} \tag{3.1} \] :chatgpt-content-reference{index="16"} com \[ Y=Et, \qquad \kappa= \frac{Et^3}{12(1-\nu^2)}. \]

Note que não existe aí \(R_o\), \(s_c\) ou área de contato: **é outro problema**.

---

# 10. Parâmetro geométrico \(\beta\): esfera, elipsoide e cilindro ficam claramente separados

Sun–Paulose definem

\[ \boxed{ \beta=1-\frac{R_y}{R_x}. } \]

Eq. (3.3) usa \(\beta\) juntamente com a pressão adimensional

\[ \boxed{ \eta_{s,y} = \frac{pR_y^2}{4\sqrt{\kappa Y}}. } \] :chatgpt-content-reference{index="17"} Agora podemos separar as geometrias sem misturá-las. ### Esfera — somente o caso especial \[ R_x=R_y \]

portanto

\[ \boxed{\beta=0}. \]

Sun–Paulose recuperam nesse limite a expressão conhecida de rigidez pontual de uma **casca esférica**; a Eq. (3.8) é apresentada justamente como recuperação dos resultados anteriores de Vella/Paulose. [arXiv](https://arxiv.org/abs/2103.06307)

Isso não transforma as fórmulas gerais de Sun–Paulose numa teoria de contato esfera–esfera.

---

# 11. Esferoide prolato

Para

\[ R_x>R_y \]

temos

\[ \boxed{0<\beta<1}. \]

É uma superfície duplamente curva:

\[ K=\frac1{R_xR_y}>0, \]

mas as duas curvaturas principais são diferentes.

Portanto,

\[ R_x\neq R_y. \]

Não é uma esfera.

---

# 12. Esferoide oblato

Para

\[ R_x<R_y \]

temos

\[ \boxed{\beta<0}. \]

No desenvolvimento principal, os autores restringem-se a

\[ \boxed{-1<\beta\le1}, \]

porque para \(\beta\le-1\) surgem questões adicionais de tensão compressiva e instabilidade mesmo sob pressão interna. [arXiv](https://arxiv.org/abs/2103.06307)

Novamente:

\[ R_x\neq R_y. \]

É um domínio geométrico diferente da casca esférica de Couturier.

---

# 13. Cilindro

O cilindro surge somente no limite

\[ \boxed{ R_x\rightarrow\infty } \]

e, portanto,

\[ \boxed{\beta\rightarrow1}. \]

Nesse caso

\[ \frac1{R_x}=0, \qquad \frac1{R_y}\neq0, \]

e a curvatura gaussiana torna-se

\[ \boxed{ K= \frac1{R_xR_y}=0. } \]

Isso é qualitativamente diferente de esfera e esferoide, que possuem duas curvaturas não nulas.

Sun–Paulose enfatizam que o cilindro precisa inclusive de tratamento especial. [arXiv](https://arxiv.org/abs/2103.06307)

---

# 14. O cilindro sem pressão é uma exceção importante

No limite cilíndrico com

\[ p=0, \]

a teoria local de casca rasa usada no integral **falha**.

Ela tenderia incorretamente a prever rigidez nula porque não captura um modo global no qual a seção circular do tubo torna-se aproximadamente elíptica. [arXiv](https://arxiv.org/abs/2103.06307)

Sun–Paulose citam para o cilindro não pressurizado o resultado obtido por outra abordagem:

\[ \boxed{ k_{\mathrm{cyl},0} \approx 1.37 \frac{Et^{5/2}}{R^{3/2}}. } \tag{3.16} \] :chatgpt-content-reference{index="22"} Esse resultado é de **cilindro**. Não deve ser aplicado a uma bola. --- # 15. Cilindro pressurizado A pressão restaura a localização da deformação e torna novamente válida a abordagem de *shallow shell* quando, aproximadamente, \[ \boxed{ p\gg\frac{\kappa}{R_y^3}. } \]

O parâmetro de pressão continua sendo

\[ \boxed{ \eta_{s,y} = \frac{pR_y^2}{4\sqrt{\kappa Y}} = \frac14 \frac{pR_y^3}{\kappa} \frac1{\sqrt{\gamma_y}}. } \tag{3.17} \] :chatgpt-content-reference{index="23"} Para o regime cilíndrico de alta pressão, \[ \eta_{s,y}\gg1, \]

eles obtêm

\[ \boxed{ k_{\mathrm{cyl}} \approx \frac{4\pi\sqrt{\kappa Y}}{R_y} \sqrt2\, \frac{\eta_{s,y}} {\ln(8\eta_{s,y})}. } \tag{3.20} \] :chatgpt-content-reference{index="24"} Mais uma vez, isso significa \[ F=k_{\rm cyl}\,\delta \]

para **pequena indentação pontual de um cilindro longo pressurizado**.

Não significa força de esmagamento de uma esfera entre superfícies.

---

# 16. Onde exatamente está o domínio de validade geométrico de Sun–Paulose?

Para cascas duplamente curvas a pressão zero, eles identificam uma separação de escalas

\[ \boxed{ \sqrt{R_y t} \ll R_x \ll \frac{R_y^2}{t}. } \]

Nessa faixa, os modos que dominam a indentação são suficientemente localizados para que a teoria de casca rasa funcione. [arXiv](https://arxiv.org/abs/2103.06307)

Quando

\[ R_x\rightarrow\infty, \]

o limite superior quebra: chegamos ao cilindro e o caso \(p=0\) necessita de outra teoria.

Com pressão interna finita suficientemente grande, a perturbação volta a localizar-se e a teoria local volta a funcionar. [arXiv](https://arxiv.org/abs/2103.06307)

Esse é provavelmente o ponto mais importante para interpretar Sun–Paulose.

---

## 17. Os dois artigos lado a lado

||**Couturier et al.**|**Sun–Paulose**|
|---|---|---|
|Corpo|**casca esférica**|esferoide / cilindro; esfera como caso especial|
|Curvaturas do corpo|\(1/R,1/R\)|\(1/R_x,1/R_y\)|
|Indentador|esfera rígida ou plano|**força pontual ideal**|
|Raio da probe|\(R_o\) explícito|não existe \(R_o\)|
|Região de contato|\(s_c\) explícita|nenhuma mancha de contato finita|
|Grandeza principal|\(F(w_0,s_c,R_o,p)\)|rigidez local \(k=F/\delta\)|
|Indentação analítica|pequena|linear|
|Pressão|\(\hat p=pR/(\epsilon Eh)\)|\(\eta_{s,y}=pR_y^2/(4\sqrt{\kappa Y})\)|
|Esfera|problema principal|\(\beta=0\), caso especial|
|Elipsoide|não|problema principal|
|Cilindro|não|\(\beta=1\), tratamento especial|

Couturier explicitamente formula contato real com uma ferramenta, enquanto Sun–Paulose formula uma **função de Green/rigidez para carga pontual**. [arXiv](https://arxiv.org/abs/2111.09710)

## Conclusão operacional

Se a geometria física for uma **bola/casca esférica pressurizada tocada por outra esfera**, a expressão relevante de Couturier contém

\[ R,\quad R_o,\quad p,\quad s_c,\quad w_0 \]

e as Eqs. **(3), (24), (28), (29)** dizem exatamente em que sentido a curvatura do indentador entra — e em que limite ela desaparece da rigidez inicial.

Se for **a mesma casca esférica contra uma placa**, deve-se fazer explicitamente

\[ R_o\rightarrow\infty, \]

não substituir a geometria por cilindro ou elipsoide.

Sun–Paulose, por sua vez, é apropriado para perguntar:

\[ \text{“qual é a rigidez local linear de uma casca com } R_x,R_y \text{ sob uma força pontual?”} \]

e não

\[ \text{“qual é a força geral de compressão de uma bola?”}. \]

Essa última distinção é essencial: **\(F=k\delta\) nesses artigos é uma resposta de indentação sob hipóteses geométricas e assintóticas específicas; não é uma lei universal de força de uma bola pressurizada.** [arXiv](https://arxiv.org/abs/2111.09710)

**Dica:** para montar um modelo de colisão/compressão de uma esfera física, eu colocaria ao lado de cada equação uma etiqueta do tipo **[esfera–probe / pequeno contato]**, **[esfera–plano / pequeno contato]**, **[esferoide / ponto / linear]** ou **[cilindro / ponto / linear]**. Isso evita justamente o erro perigoso de encontrar uma expressão dimensionalmente atraente e aplicá-la fora da geometria que a originou.