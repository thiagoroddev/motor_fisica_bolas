> [!NOTE]
> Para cada modelo coberto pelas fontes selecionadas, extraia uma ficha estática: identificação/ano; regra e categoria; massa e dimensões com tolerância; pressão; camadas e materiais; espessura/raio/massa/densidade por camada; construção da câmara; número e geometria documentada de painéis/costuras/textura; momento de inércia medido ou dados suficientes para derivá-lo. Cite localização, método, incerteza e classificação de cada campo. Não misture modelos nem limites IFAB com homologação FIFA.

Sim. Montei abaixo uma **ficha estática por modelo**, mantendo separados: **regra IFAB**, **homologação FIFA**, **declaração do fabricante**, **medição experimental** e **valor derivado/modelado**.

### Legenda de classificação

- **N** = normativo, regra IFAB.
- **H** = requisito/categoria de homologação FIFA.
- **F** = fabricante/ficha comercial.
- **M** = medição experimental de uma amostra física.
- **D** = derivado matematicamente de dados publicados.
- **FE** = parâmetro de modelo numérico; **não é medição material da bola**.
- **NR** = não reportado.
- “Faixa” ou “limite” não é incerteza experimental.
- Quando o autor não fornece incerteza, marco **incerteza NR**.

A regra IFAB deve ficar fora das fichas dos modelos: para bola de campo tamanho 5, a Law 2 estabelece **circunferência 68–70 cm, massa inicial 410–450 g e pressão 0,6–1,1 atm ao nível do mar**. Esses são requisitos legais mínimos, não a especificação de uma Al Rihla, Telstar etc. A própria IFAB diz que os selos FIFA têm requisitos técnicos adicionais. [IFAB](https://www.theifab.com/laws/2025-26/the-ball/?utm_source=chatgpt.com)

---

# 1. adidas Al Rihla Pro — 2022

## Identificação e categoria

|Campo|Valor|Classe|Localização / método|Incerteza|
|---|---|---|---|---|
|Fabricante/modelo|adidas **Al Rihla Pro**|F/M|adidas; England et al.; Phillips et al.|—|
|Ano|2022|F/M|bola oficial FIFA World Cup 2022|—|
|Uso|Official Match Ball, Copa do Mundo 2022|F|adidas|—|
|Categoria FIFA|bola profissional/oficial; não reutilizo limites do manual FIFA 2026 como se fossem ficha dimensional da unidade|—|—|—|
|Tamanho|5|M|Sharma, Tabela 2-1|—|

A adidas identifica explicitamente a Al Rihla como bola oficial de 2022 e descreve SPEEDSHELL e CTR-CORE. [adidas News](https://news.adidas.com/sports-performance/adidas-reveals--al-rihla----the-new-official-match-ball-of-the-fifa-world-cup-2022-/s/8b209500-0743-4cf6-a0b0-3a5cd64fde9c?utm_source=chatgpt.com)

## Massa

Há **três amostras diferentes**, portanto não devem ser fundidas:

|Fonte/amostra|Massa|Classe|Localização|Incerteza|
|---|---|---|---|---|
|Goff et al.|**428 g**|M|Table 2|NR|
|England et al., 0,6 bar|**431 g**|M|Table 4|NR para massa|
|England et al., 1,0 bar|**433 g**|M|Table 4|NR para massa|
|Sharma|**433,4 g**|M|dissertação, Tabela 2-1, PDF p.32|NR|

Sharma identifica a unidade como “Adidas Al Rihla”, 20 painéis bonded, 433,4 g, release 2022. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Goff mediu 428 g na unidade usada para caracterização aerodinâmica. [DOI](https://doi.org/10.3390/app16062808?utm_source=chatgpt.com)

**Não existe base para declarar “massa da Al Rihla = 431 g ± 3 g”**: a dispersão acima é entre amostras/fontes diferentes, não uma incerteza experimental.

## Diâmetro

England et al. caracterizaram a mesma bola em dois eixos, repetindo a caracterização três vezes:

|Pressão|Eixo|Diâmetro|Classe|Incerteza publicada|
|---|---|---|---|---|
|0,6 bar|eixo da válvula|**216,0 mm**|M|SD **0,12 mm**|
|0,6 bar|perpendicular|**218,2 mm**|M|SD **0,01 mm**|
|1,0 bar|eixo da válvula|**216,4 mm**|M|SD **0,03 mm**|
|1,0 bar|perpendicular|**218,3 mm**|M|SD **0,40 mm**|

O estudo afirma que massa, MOI, COR, rigidez e diâmetro foram caracterizados em **0,6 e 1,0 bar**, repetindo três vezes nos eixos da válvula e perpendicular. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

Isso é um ótimo aviso contra assumir raio único perfeito.

### Raios externos derivados

Por \(R=D/2\):

- 0,6 bar, válvula: **108,00 mm** — D.
- 0,6 bar, perpendicular: **109,10 mm** — D.
- 1,0 bar, válvula: **108,20 mm** — D.
- 1,0 bar, perpendicular: **109,15 mm** — D.

A incerteza em \(R\), se simplesmente propagada da SD de \(D\), é metade da de \(D\).

## Pressão

|Valor|Significado|
|---|---|
|**0,6 bar**|condição experimental, M|
|**1,0 bar**|condição experimental, M|

Não interpreto 0,6–1,0 bar como “tolerância dimensional”. São dois estados de inflação usados no ensaio. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

## Parede, materiais e camadas

### Fabricante

A adidas documenta:

- **SPEEDSHELL**: pele externa de **PU**;
- microtextura;
- macrotextura;
- geometria de 20 painéis;
- **CTR-CORE** como núcleo interno destinado a retenção de forma/ar e consistência. [adidas News](https://news.adidas.com/sports-performance/adidas-reveals--al-rihla----the-new-official-match-ball-of-the-fifa-world-cup-2022-/s/8b209500-0743-4cf6-a0b0-3a5cd64fde9c?utm_source=chatgpt.com)

Não fornece publicamente nessa fonte:

- espessura individual do PU;
- espessura da espuma;
- tecido/carcass thickness;
- massa de cada camada;
- densidade de cada camada.

### Espessura total experimental

Phillips et al. desmontaram uma Al Rihla Pro.

**Espessura da casca incluindo bladder = 5,21 mm.**

Classe: **M**.

Método:

- uma bola idêntica foi desmontada;
- corpos de prova de aproximadamente **5 × 3 mm** foram retirados do centro do painel;
- espessura determinada em **três locais**;
- microscópio óptico OGP Smartscope Flash 200;
- ampliação entre **33,2× e 156×**;
- valor reportado como média. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

A fonte não fornece desvio-padrão dessa espessura na tabela apresentada, portanto:

**5,21 mm; incerteza NR.**

### Raio interno aproximado

Se for feita a aproximação de parede esférica uniforme:

\[ R_i=R_o-t \]

Por exemplo, usando \(R_o=108,2\) mm a 1 bar:

\[ R_i\approx108,2-5,21=\mathbf{102,99\ mm} \]

Classe: **D / aproximação geométrica**.

Isso **não é um raio interno medido**, porque válvula, juntas e macrotextura quebram a uniformidade.

## Câmara

O estudo England descreve a Al Rihla apenas como sendo estruturalmente diferente da Uniforia; a ficha pública adidas utilizada não abre a construção da câmara suficientemente para extrair:

- material exato;
- espessura;
- massa;
- densidade.

Portanto:

**câmara: NR na fonte primária selecionada.**

## Painéis e superfície

|Parâmetro|Valor|Classe|
|---|---|---|
|Painéis|**20**|F/M|
|União|bonded/termicamente unida|M|
|Comprimento total das junções|**3,52 m**|M|
|largura média|**5,8 mm**|M|
|profundidade|**1,6 mm**|M|
|microtextura|presente|F|
|macrotextura / debossing|presente|F/M|

Goff et al., Table 2. [MDPI](https://www.mdpi.com/2076-3417/16/6/2808?utm_source=chatgpt.com)

O artigo não fornece incertezas para essas três métricas da Table 2: **NR**.

## Momento de inércia

Aqui há medição real:

|Pressão|Eixo|\(I\)|SD|
|---|---|---|---|
|0,6 bar|válvula|**31,57 kg·cm²**|0,00|
|0,6 bar|perpendicular|**32,53 kg·cm²**|0,01|
|1,0 bar|válvula|**31,74 kg·cm²**|0,00|
|1,0 bar|perpendicular|**32,80 kg·cm²**|0,00|

Classe: **M**. [ResearchGate](https://www.researchgate.net/publication/394284026_Does_Reduced_Ball_Inflation_Pressure_in_Association_Football_Decrease_Head_Impact_Kinematics?utm_source=chatgpt.com)

Portanto, para Al Rihla **não há motivo para substituir o MOI real por \(2mR^2/3\)**.

---

# 2. adidas Uniforia Pro — UEFA Euro 2020

Essa precisa ser distinguida das **Uniforia Replica** que aparecem na tese de Sharma.

## Identificação

England et al. usa a:

**adidas Uniforia Pro — UEFA Euro 2020 match ball**.

Não é a Uniforia Replica de 54 painéis de Sharma. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

## Construção documentada

O artigo descreve:

- painéis de espuma laminada;
- união térmica;
- **carcaça de poliéster impregnada com látex**;
- **câmara de borracha contrabalanceada**;
- juntas rebaixadas;
- filme superficial polimérico microtexturizado. [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

Classe: **descrição experimental/documental M**.

Não fornece espessuras individuais.

## Massa

|Pressão|Massa|
|---|---|
|0,6 bar|**435 g**|
|1,0 bar|**437 g**|

M; Table 4. [ResearchGate](https://www.researchgate.net/publication/394284026_Does_Reduced_Ball_Inflation_Pressure_in_Association_Football_Decrease_Head_Impact_Kinematics?utm_source=chatgpt.com)

Incerteza da massa: **NR**.

## Diâmetro

|Pressão|eixo|D|SD|
|---|---|---|---|
|0,6 bar|válvula|**217,0 mm**|0,06|
|0,6 bar|perpendicular|**216,7 mm**|0,18|
|1,0 bar|válvula|**217,6 mm**|0,13|
|1,0 bar|perpendicular|**217,5 mm**|0,04|

Classe: M. [ResearchGate](https://www.researchgate.net/publication/394284026_Does_Reduced_Ball_Inflation_Pressure_in_Association_Football_Decrease_Head_Impact_Kinematics?utm_source=chatgpt.com)

Raios derivados, respectivamente:

- 108,50 mm;
- 108,35 mm;
- 108,80 mm;
- 108,75 mm.

## Pressão

Estados ensaiados:

**0,6 bar e 1,0 bar**, M.

## Câmara

A descrição é excepcionalmente útil:

> rubber bladder + counterweight.

Ou seja:

- câmara de borracha;
- distribuição de massa propositalmente corrigida por contrapeso.

Mas:

- massa da câmara: NR;
- espessura: NR;
- densidade: NR.

## Momento de inércia

|Pressão|eixo|\(I\)|SD|
|---|---|---|---|
|0,6 bar|válvula|**32,04 kg·cm²**|0,00|
|0,6 bar|perpendicular|**32,87 kg·cm²**|0,14|
|1,0 bar|válvula|**32,34 kg·cm²**|0,10|
|1,0 bar|perpendicular|**33,18 kg·cm²**|0,01|

M. [ResearchGate](https://www.researchgate.net/publication/394284026_Does_Reduced_Ball_Inflation_Pressure_in_Association_Football_Decrease_Head_Impact_Kinematics?utm_source=chatgpt.com)

Esse é outro caso em que a assimetria entre eixos é efetivamente medida.

---

# 3. adidas Telstar 18 — 2018

É o modelo mais útil do conjunto para **parede multicamada**.

## Identificação

A tese identifica explicitamente:

**Adidas Telstar 18, tamanho 5, bonded, 6 painéis, 2018.**

O texto diz ainda que a Fig. 1-1 é a seção transversal da **Telstar-18**, descrita pela Table 1-2. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

## Massa

Duas amostras:

- Sharma: **420,7 g** — M.
- Goff: **430 g** — M.

Não misturar ou calcular média. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

## Camadas

A Table 1-2 é extremamente importante:

|ordem radial|camada|espessura|
|---|---|---|
|1|bladder|**0,835 mm**|
|2|inner fabric|**0,515 mm**|
|3|foam|**2,881 mm**|
|4|outer fabric|**0,296 mm**|
|5|outer shell|**0,830 mm**|

Classe: **M/documentação da tese atribuída explicitamente à Telstar 18**. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

### Espessura acumulada derivada

\[ 0,835+0,515+2,881+0,296+0,830 =\mathbf{5,357\ mm} \]

Classe: **D**.

Não é uma medição independente da parede total.

### Função das camadas

Segundo a própria tabela:

- bladder → retenção da pressão;
- inner fabric → resistência e retenção de forma;
- foam → flexibilidade/cushioning;
- outer fabric → resistência e manutenção da esfera;
- outer shell → resistência a abrasão e água. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

## Densidade e massa das camadas

**Não fornecidas.**

E aqui existe um risco grande de erro.

Mais adiante, Sharma escreve:

> uma densidade de casca de **549,7 kg/m³** produziu uma bola de **435 g**

e usa esse valor no **modelo FE viscoelástico homogeneizado**. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Portanto:

**549,70 kg/m³ = FE**, não:

- densidade do bladder;
- densidade da espuma;
- densidade do PU;
- densidade média medida da Telstar 18.

O próprio modelo teve seus parâmetros empiricamente ajustados ao impacto. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

## Painéis/junções

|parâmetro|valor|
|---|---|
|painéis|**6**|
|montagem|bonded|
|comprimento total das juntas|**4,32 m**|
|largura|**3,3 mm**|
|profundidade|**1,1 mm**|

Sharma confirma 6 bonded; Goff fornece geometria. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Incertezas geométricas: NR.

## Pressão

Sharma submeteu suas bolas a:

- pressão recomendada nominal do fabricante;
- +17%;
- −17%.

A pressão foi lida com SSI MG Series e o autor informa precisão de medição de aproximadamente **0,7 kPa**. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Entretanto a Table 2-1 não publica, por modelo, o valor nominal da Telstar.

Logo:

**pressão nominal específica da Telstar na tese: NR no trecho tabulado.**

Não substituo isso pela faixa IFAB.

## MOI

**Não medido nas fontes selecionadas.**

Massa + raio exterior sozinhos **não são suficientes para derivar o MOI verdadeiro**, porque a distribuição radial de massa é desconhecida.

Mesmo conhecendo as espessuras, faltam as massas/densidades das cinco camadas.

Logo:

**MOI verdadeiro: indeterminado com esses dados.**

Pode-se calcular apenas uma idealização de casca homogênea, que não deve ser rotulada como MOI da Telstar.

---

# 4. adidas Brazuca — 2014

## Identificação

Sharma:

- adidas Brazuca;
- tamanho 5;
- bonded;
- **6 painéis**;
- 2014. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

## Massa

- Sharma: **430,4 g**, M.
- Goff: **430 g**, M. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Incerteza: NR.

## Superfície

Goff:

- 6 painéis;
- juntas totais **3,32 m**;
- largura **4,0 mm**;
- profundidade **1,4 mm**. [DOI](https://doi.org/10.3390/app16062808?utm_source=chatgpt.com)

O estudo observa qualitativamente que a textura da Brazuca possui protrusões superficiais mais evidentes que as da Telstar, mas a resolução do sistema não permitiu resolver integralmente a microtextura. [MDPI](https://www.mdpi.com/2076-3417/16/6/2808?utm_source=chatgpt.com)

## Camadas/câmara/espessura

NR nas fontes selecionadas com identificação suficientemente segura da unidade.

## MOI

NR.

Não derivável exatamente apenas da massa e dimensões regulamentares.

---

# 5. adidas Jabulani — modelo de Copa de 2010

Aqui há uma pequena particularidade documental: Sharma registra **release 2009**, embora seja o OMB da Copa de **2010**.

## Identificação

Tabela de Sharma:

- “Jabulani official match ball”;
- tamanho 5;
- bonded;
- 8 painéis;
- massa 431,4 g;
- release 2009. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Portanto eu registraria:

**modelo/release: 2009; competição: FIFA World Cup 2010.**

Não alteraria 2009 para 2010 na coluna “release year”.

## Massa

- Sharma: **431,4 g**.
- Goff: **438 g**.

Duas amostras; ambas M. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

## Painéis e costuras

Goff:

- 8 painéis;
- seam length **1,98 m**;
- largura **2,2 mm**;
- profundidade **0,5 mm**. [DOI](https://doi.org/10.3390/app16062808?utm_source=chatgpt.com)

Esse conjunto é particularmente importante porque a Jabulani possui as junções mais curtas, estreitas e rasas da série analisada.

## Camadas / bladder / densidade

NR nas fontes selecionadas.

## MOI

NR.

Não há dados suficientes para derivação física exata.

---

# 6. adidas Trionda Pro — 2025/2026

Convém distinguir **Trionda Pro**, bola oficial, da **Trionda Competition**, League, Club etc.

## Identificação

- apresentada em **2 de outubro de 2025**;
- Official Match Ball FIFA World Cup 2026;
- adidas **Trionda Pro**;
- product code **JD8021_720**. [FIFA](https://www.fifa.com/en/tournaments/mens/worldcup/canadamexicousa2026/articles/ball-balls-history?searchOverlay=1&utm_source=chatgpt.com)

## Homologação

A própria adidas declara:

**FIFA Quality Pro certified**.

Classe: **H/F**, porque é uma declaração explícita da ficha do produto, não uma inferência a partir da Copa. [adidas](https://www.adidas.com/qa/en/fifa-world-cup-26%E2%84%A2-trionda-pro-ball/JD8021_720.html?utm_source=chatgpt.com)

Não transfiro automaticamente os limites do Testing Manual para a massa individual medida.

## Massa

Goff et al.:

**431 g**, M.

Incerteza: NR. [DOI](https://doi.org/10.3390/app16062808?utm_source=chatgpt.com)

## Diâmetro

Outro estudo experimental de 2026 caracteriza a Trionda como:

- diâmetro nominal da amostra **0,22 m**;
- massa 431 g;
- quatro painéis irregulares. [MDPI](https://www.mdpi.com/2311-5521/11/5/128?utm_source=chatgpt.com)

Esse “0,22 m” tem apenas duas casas decimais e não deve ser tratado como 220,000 mm.

Classe: M/descritivo.

## Construção e materiais

Ficha adidas:

- outer: **100% polyurethane**;
- inner: **67% polyester reciclado + 33% viscose**;
- outro componente de material: **50% EVA + 50% EPDM**;
- construção **thermally bonded seamless**;
- **high-grade butyl bladder**. [adidas](https://www.adidas.com/qa/en/fifa-world-cup-26%E2%84%A2-trionda-pro-ball/JD8021_720.html?utm_source=chatgpt.com)

Isso é muito mais útil que uma descrição genérica de “PU ball”.

### O que não é fornecido

- espessura do PU;
- espessura EVA/EPDM;
- espessura do backing;
- espessura da câmara;
- massa de cada componente;
- densidade de cada componente.

Portanto todos esses campos = **NR**.

## Câmara

**high-grade butyl bladder**, F. [adidas](https://www.adidas.com/om/en/fifa-world-cup-26%E2%84%A2-trionda-pro-ball/JD8021_720.html?utm_source=chatgpt.com)

Nenhum dado público encontrado de:

- espessura;
- massa;
- raio;
- densidade.

## Painéis

FIFA:

- **4 painéis**;
- geometria fluida/irregular;
- painéis convergem geometricamente formando uma região triangular;
- costuras propositalmente profundas. [Inside FIFA](https://inside.fifa.com/organisation/media-releases/fifa-celebrates-launch-official-match-ball-world-cup-26-trionda?utm_source=chatgpt.com)

## Geometria medida das junções

Goff:

|campo|valor|
|---|---|
|painéis|**4**|
|seam length|**2,50 m**|
|seam width|**5,1 mm**|
|seam depth|**1,3 mm**|

M; incerteza NR. [DOI](https://doi.org/10.3390/app16062808?utm_source=chatgpt.com)

## Sulcos/textura

A Trionda é especialmente bem documentada.

O artigo mede três regiões representativas de um groove:

- grande: **9,04 mm largura × 1,29 mm profundidade**;
- intermediária: **6,08 × 0,85 mm**;
- pequena: **3,26 × 0,48 mm**. [ResearchGate](https://www.researchgate.net/publication/402029240_Trionda_Enhanced_Surface_Roughness_Relative_to_Previous_FIFA_World_Cup_Match_Balls?utm_source=chatgpt.com)

Além disso há:

- textura superficial;
- debossing estrategicamente posicionado;
- ícones em relevo para aderência. [FIFA](https://www.fifa.com/en/tournaments/mens/worldcup/canadamexicousa2026/articles/official-match-ball-trionda?searchOverlay=1&utm_source=chatgpt.com)

O estudo reconhece que a microtextura mais fina não foi totalmente resolvida pelo sistema de medição. [MDPI](https://www.mdpi.com/2076-3417/16/6/2808?utm_source=chatgpt.com)

Essa é uma **incerteza/resolução metodológica qualitativa**, não uma barra de erro numérica.

## Sensor

FIFA declara sensor de movimento de **500 Hz** na Official Match Ball conectada. [Inside FIFA](https://inside.fifa.com/organisation/media-releases/fifa-celebrates-launch-official-match-ball-world-cup-26-trionda?utm_source=chatgpt.com)

Esse componente é importante para distribuição de massa, mas não encontrei massa/posição radial pública suficiente para derivar seu efeito no MOI.

## MOI

NR.

Mesmo conhecendo massa e diâmetro, a presença de:

- bladder;
- EVA/EPDM;
- tecidos;
- válvula;
- sensor eletrônico;

impede derivação rigorosa a partir de uma casca uniforme.

---

# 7. Joma Gioco II — ref. 400646

Aqui a fonte é diferente: é uma **ficha técnica de fabricante**, não ensaio independente.

## Identificação

- Joma **Gioco II**;
- ref. **400646**;
- tamanho 5;
- catálogo 2021;
- **FIFA Quality Pro**. [Circolo Tennis Italia](https://www.circolotennisitalia.it/wp-content/uploads/2021/05/CATALOGO-JOMA-TEAMWEAR-2021.pdf?utm_source=chatgpt.com)

## Massa, circunferência e pressão

|campo|fabricante|
|---|---|
|massa|**420–445 g**|
|circunferência|**68,5–69,5 cm**|
|pressão|**0,9–1,1 bar**|
|rebound|**135–155 cm**|

Classe: **F**.

Apesar de coincidir com valores associados ao FIFA Quality Pro, nesta ficha estou registrando-os como **especificação Joma**, não como regra FIFA.

Não são medições de uma unidade nem incertezas.

## Camadas

A ficha informa:

### Exterior

**Hi-Tech Micro-Fiber Japanese Texture PU — 1,2 mm.**

Classe F.

### Backing

**EPDM foam — 5,0 mm.**

Classe F.

### Reforço

**1 camada de tecido tratado 100% PES.**

Espessura: NR.

### Câmara

**Winding Taiwan Butyl Bladder**, com válvula de butil Air-Lock. [Circolo Tennis Italia](https://www.circolotennisitalia.it/wp-content/uploads/2021/05/CATALOGO-JOMA-TEAMWEAR-2021.pdf?utm_source=chatgpt.com)

O diagrama ainda identifica:

- core wound bladder;
- butyl bladder;
- balance point;
- seam sealed;
- PU foam;
- EPDM foam;
- fabric PES. [Circolo Tennis Italia](https://www.circolotennisitalia.it/wp-content/uploads/2021/05/CATALOGO-JOMA-TEAMWEAR-2021.pdf?utm_source=chatgpt.com)

### Espessura mínima conhecida

Apenas somando os dois componentes numericamente definidos:

\[ 1,2+5,0=\mathbf{6,2\ mm} \]

Mas isso **não é a espessura total da parede**, porque faltam:

- tecido PES;
- bladder;
- cola/interfases;
- eventuais filmes.

Portanto 6,2 mm = **D parcial**, não espessura da casca.

## Composição percentual

O catálogo extraído informa:

- 20% PU;
- 40% EPDM Foam;
- 20% PES.

O trecho recuperado não fecha em 100%.

Portanto **não uso esses percentuais para calcular massas de camada**; ou a extração perdeu um item, ou a ficha utiliza uma convenção não explicitada no trecho. [Circolo Tennis Italia](https://www.circolotennisitalia.it/wp-content/uploads/2021/05/CATALOGO-JOMA-TEAMWEAR-2021.pdf?utm_source=chatgpt.com)

## Painéis

Versões posteriores do catálogo especificam explicitamente:

**12 panels**. [Scribd](https://www.scribd.com/document/815113251/Joma-Katalog-2025?utm_source=chatgpt.com)

A tecnologia é híbrida/com juntas seladas.

## MOI

NR.

Não é possível derivá-lo porque não conhecemos:

- massa de cada camada;
- massa do bladder;
- distribuição do winding;
- massa do “balance point”.

---

# 8. Macron VERTEX — 2026/27

## Identificação

- Macron **VERTEX**;
- official match ball;
- Swiss Football League **2026/27**;
- lançada/anunciada em **8 de junho de 2026**. [About Macron](https://about.macron.com/en/news/kit-launches/sfl-macron-vertex-2026-27-official-match-ball/?utm_source=chatgpt.com)

## Categoria

Macron declara explicitamente:

**FIFA Quality Pro certified.** [About Macron](https://about.macron.com/en/news/kit-launches/sfl-macron-vertex-2026-27-official-match-ball/?utm_source=chatgpt.com)

Classe H/F.

## Especificação comercial

|campo|valor|
|---|---|
|tamanho|5|
|massa|**420–445 g**|
|circunferência|**68,5–69,5 cm**|
|pressão recomendada|**0,8–1,0 bar**|

F. [Macron](https://www.macron.com/en/swiss-football-league-2026-27-official-match-ball.html?utm_source=chatgpt.com)

Novamente: são **faixas de produto**, não massa/circunferência medidas de um exemplar.

## Materiais

Macron declara:

**POLYURETHANE: 100% polyurethane** no campo comercial “Material”. [Macron](https://www.macron.com/en/swiss-football-league-2026-27-official-match-ball.html?utm_source=chatgpt.com)

Isso não significa que 100% da massa da bola inteira seja PU; a bola obviamente precisa de estrutura pneumática interna.

Portanto interpreto como **material exterior/comercial declarado**, F.

## Construção superficial

- **16 painéis**;
- superfície PU texturizada;
- thermobonded;
- ausência de costura tradicional segundo a descrição de lançamento. [About Macron](https://about.macron.com/en/news/kit-launches/sfl-macron-vertex-2026-27-official-match-ball/?utm_source=chatgpt.com)

## Câmara/camadas

NR nas fontes oficiais localizadas.

## MOI

NR.

Não derivável rigorosamente.

---

# 9. Nike Flight — amostra Phillips 2025

Essa ficha é muito mais pobre, mas a amostra é identificável.

|campo|dado|
|---|---|
|modelo|Nike Flight|
|classe da bola|elite|
|material geral|synthetic|
|união|**fuse welded**|
|stitched?|stitchless|
|espessura total, incluindo bladder|**4,62 mm**|
|pressão no ensaio de água|**1,00 bar**|
|massa seca|não fornecida na tabela estrutural recuperada|
|layers individuais|NR|
|bladder|incluído na espessura; material individual NR|
|MOI|NR|

Phillips et al. desmontaram **uma bola idêntica** de cada categoria e mediram a seção no centro do painel por microscopia óptica; espessura é média de três locais. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

Portanto:

**4,62 mm = M; incerteza numérica NR.**

---

# 10. Mitre Delta Max

|campo|valor|
|---|---|
|modelo|Mitre Delta Max|
|material geral|synthetic|
|categoria|elite|
|montagem|**machine stitched**|
|espessura total com bladder|**6,38 mm**|
|pressão experimental Phillips|**1,00 bar**|
|camadas individuais|NR|
|câmara|incluída no total; material NR|
|massa|NR nessa tabela|
|MOI|NR|

Classe da espessura: M. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

---

# 11. Derbystar Brilliant APS

|campo|valor|
|---|---|
|modelo|Derbystar Brilliant APS|
|material|synthetic|
|categoria|elite|
|montagem|**hand stitched**|
|espessura total com bladder|**3,87 mm**|
|pressão|1,00 bar no protocolo Phillips|
|camadas individuais|NR|
|MOI|NR|

M; média de três posições microscópicas no centro do painel. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

---

# 12. Mitre Mouldmaster

|campo|valor|
|---|---|
|modelo|Mitre Mouldmaster|
|categoria no artigo|**non-elite**|
|material|synthetic|
|fabricação|**moulded**|
|stitched|não|
|espessura total com bladder|**1,93 mm**|
|pressão experimental|1,00 bar|
|camadas|NR|
|MOI|NR|

M. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

Essa é a menor espessura da série Phillips.

---

# 13. Mitre Permawhite Max

|campo|valor|
|---|---|
|modelo|Mitre Permawhite Max|
|categoria|elite|
|material|synthetic|
|montagem|hand stitched|
|espessura total incluindo bladder|**3,55 mm**|
|pressão Phillips|1,00 bar|
|MOI|NR|

M. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

---

# 14. John Woodbridge leather ball

Esta requer cuidado especial porque é uma **réplica moderna selecionada para representar bola histórica**, não uma bola histórica original datada.

Phillips deixa explícito que bolas históricas reais sofrem envelhecimento/degradação; por isso foram usadas réplicas modernas cuidadosamente selecionadas. [Springer Nature Link](https://link.springer.com/article/10.1007/s12283-025-00521-8?utm_source=chatgpt.com)

|campo|valor|
|---|---|
|identificação|John Woodbridge leather|
|ano histórico exato|**não atribuível**|
|material|couro|
|montagem|hand stitched with laces|
|bladder|látex, segundo critério de seleção das réplicas|
|espessura total com bladder|**3,95 mm**|
|pressão experimental|1,00 bar|
|MOI|NR|

O valor 3,95 mm caracteriza **a réplica ensaiada**, não automaticamente uma bola usada em determinada temporada histórica. [ResearchGate](https://www.researchgate.net/publication/395630453_Investigating_static_water_uptake_characteristics_and_mechanisms_for_leather_and_synthetic_association_footballs?utm_source=chatgpt.com)

---

# 15. Comparação dos campos mais robustos

|Modelo|massa experimental|D experimental|parede|camadas individuais|câmara|superfície quantitativa|MOI|
|---|---|---|---|---|---|---|---|
|**Al Rihla Pro**|✓|**✓**|**5,21 mm**|não|parcial|**✓**|**✓ medido**|
|**Uniforia Pro**|✓|**✓**|—|—|**✓**|qualitativa|**✓ medido**|
|**Telstar 18**|✓|—|**5,357 mm derivado**|**✓ 5 camadas**|espessura ✓|**✓**|—|
|Brazuca|✓|—|—|—|—|**✓**|—|
|Jabulani|✓|—|—|—|—|**✓**|—|
|**Trionda Pro**|✓|~0,22 m|—|materiais ✓, espessuras —|**butil**|**✓✓**|—|
|**Joma Gioco II**|faixa F|circ. F|parcial|**PU + EPDM + PES**|**butil wound**|parcial|—|
|Macron Vertex|faixa F|circ. F|—|—|—|qualitativa|—|
|Nike Flight|—|—|**4,62 mm**|—|incluída|—|—|
|Mitre Delta Max|—|—|**6,38 mm**|—|incluída|—|—|
|Brilliant APS|—|—|**3,87 mm**|—|incluída|—|—|
|Mouldmaster|—|—|**1,93 mm**|—|incluída|—|—|
|Permawhite Max|—|—|**3,55 mm**|—|incluída|—|—|

---

# 16. O que pode e o que não pode ser derivado

Há uma diferença grande entre “temos massa + raio” e “temos dados suficientes para o momento de inércia”.

Para uma esfera real,

\[ I=\int r_\perp^2\,dm \]

Portanto precisamos saber **onde a massa está**, não apenas quanta massa existe.

### Al Rihla e Uniforia

Não precisamos derivar: **MOI foi medido**.

### Telstar 18

Temos espessuras radiais, mas faltam:

\[ \rho_\text{bladder}, \rho_\text{inner fabric}, \rho_\text{foam}, \rho_\text{outer fabric}, \rho_\text{shell} \]

ou, equivalentemente, as massas \(m_i\).

Logo, ainda **não há dados suficientes para MOI físico**.

### Brazuca/Jabulani/Trionda/Joma/Vertex

Ainda menos informação sobre a distribuição radial da massa.

Portanto qualquer aplicação direta de:

\[ I=\frac23 mR^2 \]

seria apenas um **modelo de casca esférica infinitamente fina**, classe **D-modelo**, não propriedade medida daquela bola.

---

# 17. A densidade FE de 549,70 kg/m³ merece ficar isolada

Na tese de Sharma, a formulação é explicitamente uma casca FE viscoelástica. O texto diz que:

> a shell density de 549,7 kg/m³ produziu uma bola de 435 g.

Em seguida aparecem:

- \(\rho=549,70\) kg/m³;
- \(K=7,244\times10^9\) Pa;
- \(G_\infty=9,76\times10^6\) Pa;
- \(G_0=3,13\times10^9\) Pa;
- \(\beta=1,12\times10^6\). [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

E os parâmetros são posteriormente descritos como **empiricamente ajustados até o impacto FE concordar com força e COR experimentais**. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

Então a classificação correta é:

> **FE — propriedade efetiva/homogeneizada do modelo numérico.**

Não:

> “densidade da Telstar = 549,7 kg/m³”.

Essa distinção é essencial.

---

# 18. Fontes e localização exata mais úteis

**Sharma, PhD, WSU, 2024**

- PDF p.15: identificação dos modelos/painéis de Copas.
- PDF p.17, **Table 1-2**: Telstar 18, cinco espessuras.
- PDF p.29–32: método de impacto, instrumentação, precisão de pressão e **Table 2-1**.
- PDF p.51 e p.57, **Table 3-1**: casca FE e densidade homogeneizada.
- A pressão foi medida com gauge SSI MG Series a aproximadamente **0,7 kPa**; velocidade incidente ±0,22 m/s. [Portal de Pesquisa Rex](https://rex.libraries.wsu.edu/view/pdfCoverPage?download=true&filePid=13417217560001842&instCode=01ALLIANCE_WSU)

[Dissertação integral da WSU](https://rex.libraries.wsu.edu/esploro/outputs/doctoral/EVALUATION-OF-SOCCER-BALL-PROPERTIES-AND/99901152539301842?utm_source=chatgpt.com)

**England et al., 2025**

- seção de caracterização das bolas;
- Table 4: massa, D, MOI, stiffness e COR;
- três repetições;
- dois eixos;
- 0,6 e 1,0 bar;
- valores de D/MOI reportados como média (SD). [PubMed Central (PMC)](https://pmc.ncbi.nlm.nih.gov/articles/PMC12575582/?utm_source=chatgpt.com)

**Phillips et al., Sports Engineering 2025**

- §2.1;
- Table 1;
- uma bola para ensaio + uma idêntica desmontada;
- espécime de 5 × 3 mm;
- três posições;
- OGP Smartscope Flash 200;
- 33,2–156×. [Springer Nature Link](https://link.springer.com/article/10.1007/s12283-025-00521-8?utm_source=chatgpt.com)

[Phillips et al. – artigo integral](https://link.springer.com/article/10.1007/s12283-025-00521-8?utm_source=chatgpt.com)

**Goff et al., Applied Sciences 2026**

- Table 2: massa, número de painéis, comprimento/largura/profundidade de junções;
- seção da Trionda: três dimensões de groove;
- comparação das cinco Official Match Balls sob o mesmo programa aerodinâmico. [MDPI](https://www.mdpi.com/2076-3417/16/6/2808?utm_source=chatgpt.com)

[Goff et al. 2026](https://doi.org/10.3390/app16062808?utm_source=chatgpt.com)

**Fabricantes**

- adidas Al Rihla: CTR-CORE/SPEEDSHELL, 20 painéis. [adidas News](https://news.adidas.com/sports-performance/adidas-reveals--al-rihla----the-new-official-match-ball-of-the-fifa-world-cup-2022-/s/8b209500-0743-4cf6-a0b0-3a5cd64fde9c?utm_source=chatgpt.com)
- adidas Trionda Pro: composição, bladder e FIFA Quality Pro. [adidas](https://www.adidas.com/om/en/fifa-world-cup-26%E2%84%A2-trionda-pro-ball/JD8021_720.html?utm_source=chatgpt.com)
- Macron Vertex: 16 painéis, pressão e especificação comercial. [Macron](https://www.macron.com/en/swiss-football-league-2026-27-official-match-ball.html?utm_source=chatgpt.com)
- Joma Gioco II: corte construtivo e ficha dimensional. [Circolo Tennis Italia](https://www.circolotennisitalia.it/wp-content/uploads/2021/05/CATALOGO-JOMA-TEAMWEAR-2021.pdf?utm_source=chatgpt.com)

## Conclusão para modelagem

Hoje, as duas fichas que podem ser usadas com menor quantidade de suposições são:

**Al Rihla 2022:** melhor para **massa + diâmetro anisotrópico + parede total + superfície + MOI real**.

**Telstar 18:** melhor para **estrutura radial da parede**, porque temos cinco espessuras individuais.

A combinação ideal para construir um modelo de bola de engenharia seria, portanto, não misturar numericamente as duas, mas usar a **Telstar como referência de arquitetura multicamada** e a **Al Rihla como referência do nível de caracterização necessário**. O principal dado que ainda falta para fechar um modelo multicamada fisicamente identificável é medir, na **mesma unidade**, a **massa e densidade de cada camada**; sem isso, o MOI de uma Telstar ou a distribuição radial de massa de uma Al Rihla continuam subdeterminados.