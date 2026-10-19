> [!NOTE]
> Localize fontes de superballs maciças de 2–5 cm, especialmente produtos/amostras próximas de 30 mm. Identifique fabricante/modelo/composição (incluindo Super Ball/Zectron apenas quando a fonte confirmar). Busque massa, diâmetro, densidade, dureza/módulos medidos, construção homogênea ou camadas, momento de inércia e especificação do fabricante. Diferencie patentes/composição declarada de caracterização experimental; não transfira dados de 43–60 mm para 30 mm.


Encontrei um conjunto pequeno, mas bem útil, de fontes que dá para usar sem misturar “Super Ball” de marca com qualquer bola de borracha de alto quique. A melhor amostra próxima de **30 mm** é uma **superball de 26 mm** caracterizada experimentalmente por Rod Cross; já a composição **Zectron/Wham-O** vem de documentação de fabricante/patente e não pode ser automaticamente atribuída a essa amostra de 26 mm.

|Fonte / amostra|Identificação|D|Massa|Densidade|Propriedades mecânicas|Construção / composição|Momento de inércia|
|---|---|---|---|---|---|---|---|
|Cross, AJP 2007, B3|“superball”, fabricante não informado|**26 mm**|**8,50 ± 0,02 g**|**0,924 g/cm³**, derivada de m e D|\(k_s=1,2\times10^4\) N/m; \(k_d=2,3\times10^4\) N/m; impacto 1,9 ±0,1 ms; COR 0,90 ±0,02|material/composição **não identificados**|não publicado; só calculável assumindo esfera maciça homogênea|
|Cross, AJP 2007, B2|“superball”, fabricante não informado|38 mm|24,8 g|0,863 g/cm³ derivada|\(k_s=1,3\times10^4\) N/m; \(k_d=3,6\times10^4\) N/m; COR 0,90|composição não identificada|idem|
|Wham-O Superball Original #72036|produto identificado, Zectron|**42,4 mm**|fabricante não fornece na ficha localizada|—|fabricante só declara alto quique|**Zectron®**, segundo catálogo/fabricante|não disponível|
|Stingley / Wham-O patent US 3,241,834|classe de bola de polibutadieno, não um exemplar dimensional específico|não especificado|não especificado|SG **1,0–1,3**, ótimo declarado ≈1,02|resiliência Yerzley >90%|esfera **maciça**, mistura vulcanizada de polibutadieno|pode ser derivado para qualquer D/m especificados, mas a patente não fornece um exemplar de 30 mm|

### 1. Melhor fonte para uma superball realmente próxima de 30 mm

Rod Cross, em _Vertical bounce of two vertically aligned balls_, mede diretamente três bolas denominadas pelo autor **superballs**. A menor, B3, tem:

- diâmetro: **26 mm**
- massa: **8,5 g**
- rigidez estática \(k_s\): **\(1,2\times10^4\) N/m**
- duração de impacto: **1,9 ms**
- rigidez dinâmica \(k_d\): **\(2,3\times10^4\) N/m**
- COR: **0,90**

O autor informa ainda as incertezas: ±0,02 g na massa, ±5% em \(k_s\), ±0,1 ms na duração do impacto e ±0,02 no COR. A rigidez estática foi medida em máquina de ensaio de materiais; a dinâmica foi calculada a partir da duração do impacto. Tudo isso está explicitamente na Seção IV e Tabela I, p. 1013. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

A densidade média externa pode ser derivada apenas de massa e diâmetro:

\[ \rho=\frac{m}{\frac43\pi r^3} \]

para B3:

\[ \rho \approx 923,6\ {\rm kg/m^3} =0,924\ {\rm g/cm^3}. \]

Isso é uma **densidade volumétrica derivada**, não uma densidade de material medida. Ela não prova composição nem homogeneidade.

Um cuidado importante: Cross **não identifica fabricante, modelo comercial, lote nem Zectron**. Portanto, seria incorreto escrever “Wham-O Super Ball/Zectron de 26 mm”. O máximo defensável é:

> “superball B3, 26 mm, usada por Cross (2007), composição comercial não informada.” [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

### 2. As outras superballs de Cross

A mesma tabela fornece:

- **B2:** 38 mm, 24,8 g, \(k_s=1,3\times10^4\) N/m, \(k_d=3,6\times10^4\) N/m, COR 0,90.
- **B1:** 58 mm, 101 g, \(k_s=4\times10^4\) N/m, \(k_d=5,4\times10^4\) N/m, COR 0,78. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

As densidades geométricas derivadas são aproximadamente:

- B2: **0,863 g/cm³**
- B1: **0,989 g/cm³**

Mas eu **não usaria B1 de 58 mm para parametrizar uma bola de 30 mm**, justamente pelo critério que você colocou. O próprio artigo mostra que a rigidez dinâmica escala aproximadamente com o raio das bolas ensaiadas; isso já é motivo suficiente para não transferir diretamente \(k_d\) de 58 para 26–30 mm. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

Aliás, B3 é muito mais valiosa para o seu caso do que a famosa superball de 60 mm usada em outros artigos de Cross.

### 3. Zectron / Wham-O: o que realmente está confirmado

Aqui vale separar três níveis.

O site atual da Wham-O identifica explicitamente o **The Original Superball® with Zectron** como feito de **Zectron®**. Portanto, a associação comercial Wham-O ↔ Superball ↔ Zectron está atualmente confirmada pelo próprio fabricante. [Wham-O®](https://wham-o.com/collections/superball%C2%AE?utm_source=chatgpt.com)

Um catálogo da linha Wham-O identifica o modelo **Superball Original #72036** e especifica:

- “Made of the amazing Zectron”
- diâmetro de produto: **1,67 in = 4,24 cm**

O catálogo dá o mesmo diâmetro para o Superball Color #73041 e Superball Sport #73088. Isso coloca os modelos claramente dentro da sua faixa de 2–5 cm, mas ainda longe dos 30 mm. [Unilog Assets](https://assets.unilogcorp.com/187/ITEM/DOC/Wham_O_102662157_Catalog.pdf?utm_source=chatgpt.com)

Portanto:

**Wham-O Original #72036 — 42,4 mm — Zectron: confirmado.**

O que a ficha **não fornece** é massa da bola, densidade, Shore, Young, módulo de cisalhamento ou momento de inércia.

Uma listagem de varejo fornece 51 g para uma bola de 1,67", o que produziria densidade de cerca de 1,28 g/cm³, mas eu não trataria esse número como especificação primária do fabricante sem confirmação independente; ele é dado de varejo, não da ficha Wham-O. [Walmart.com](https://www.walmart.com/ip/455558555?utm_source=chatgpt.com)

### 4. Patente original de Stingley/Wham-O: composição declarada

A fonte primária mais importante para composição é a patente **US 3,241,834, “Highly resilient polybutadiene ball”**, de Norman H. Stingley, atribuída à Wham-O Manufacturing Co., publicada em 1966. [Patentes do Google](https://patents.google.com/patent/US3241834A/en?utm_source=chatgpt.com)

Ela descreve uma **bola sólida/maciça**, moldada e vulcanizada, baseada em polibutadieno. A reivindicação principal especifica aproximadamente:

- **100 partes em peso de polibutadieno**
- **0,5–15 partes** de agente vulcanizante sulfurado
- **5–15 partes** de reforço inorgânico
- reforços possíveis: **sílica hidratada, negro de carbono ou óxido de lítio**
- gravidade específica final: aproximadamente **1,0–1,3**

A formulação preferida apresentada inclui ainda aproximadamente:

- ZnO: 4 partes
- ácido esteárico: 2
- sílica hidratada: 7,5
- enxofre: 5,25
- aceleradores e antioxidante.

A patente diz que, para máxima resiliência, uma gravidade específica próxima de **1,02** era desejável. Também declara resiliência Yerzley superior a 90%. [Patentes do Google](https://patents.google.com/patent/US3241834A/en?utm_source=chatgpt.com)

Isso é excelente informação sobre a tecnologia original, mas a classificação correta é:

**patente / formulação declarada**, não caracterização composicional de uma bola moderna específica.

Além disso, a patente não diz que “toda bola chamada superball no mercado” possui essa mistura.

### 5. A patente realmente confirma construção maciça

Sim. Isso é importante para o cálculo de inércia.

A reivindicação chama explicitamente o objeto de:

> “highly resilient solid ball”

e descreve uma mistura moldada uniformemente. Portanto, **para uma bola efetivamente fabricada segundo essa construção**, há fundamento para modelá-la como esfera maciça, em oposição a uma casca oca ou bola multicamada. [Patentes do Google](https://patents.google.com/patent/US3241834A/en?utm_source=chatgpt.com)

Já para as B1/B2/B3 de Cross, não há identificação suficiente para importar essa hipótese da patente.

### 6. Momento de inércia: o que pode e não pode ser calculado

Para uma esfera maciça e homogênea:

\[ I=\frac25mr^2. \]

Se eu aplicasse essa expressão à B3 de Cross, usando 8,5 g e raio 13 mm:

\[ I= \frac25(0,0085)(0,013)^2 \approx 5,75\times10^{-7}\ {\rm kg\,m^2}. \]

Mas esse número deve ser rotulado:

**hipotético/derivado sob hipótese de esfera maciça homogênea**, não “momento de inércia da B3 medido por Cross”.

Cross não publica a estrutura interna nem mede \(I\). Então eu não colocaria esse valor numa base experimental sem uma coluna explícita de hipótese.

Curiosamente, a distribuição de massa geométrica de uma esfera sólida é justamente o tipo de construção discutido por Cross em outro trabalho, onde ele corta uma **bola de borracha sintética sólida de 60 mm e 74 g** em cinco fatias para estudar massa e rigidez. Porém essa bola é de 60 mm, é outro exemplar e **não deve ser usada para inferir a estrutura interna da B3 de 26 mm**. [ResearchGate](https://www.researchgate.net/publication/228855665_Differences_between_bouncing_balls_springs_and_rods?utm_source=chatgpt.com)

### 7. Dureza Shore e módulos

Aqui encontrei uma lacuna importante.

Para as amostras B1/B2/B3 de Cross, o autor mede **rigidez da bola em N/m**, não:

- Shore A;
- módulo de Young \(E\);
- módulo de cisalhamento \(G\);
- módulo volumétrico.

Isso importa porque uma rigidez global \(k=F/\delta\) de uma esfera comprimida **não é igual ao módulo de Young do elastômero**. Ela depende de geometria, contato, deformação e nível de carga.

Existe literatura que usa valores como **\(E=2,2\) MPa e \(\nu=0,5\)** para modelar uma “superball”, mas o próprio artigo diz que são valores comuns para esse tipo de borracha, adotados de literatura de materiais — não módulo medido na bola experimental. Portanto eu não classificaria 2,2 MPa como caracterização da amostra. [ResearchGate](https://www.researchgate.net/publication/313574082_Inelastic_impact_and_the_coefficient_of_restitution?utm_source=chatgpt.com)

Esse é exatamente o tipo de transferência que vale evitar.

### 8. Um dado histórico interessante na faixa ainda menor

Uma patente de 1978 descreve o uso de uma bola comercial de borracha comprimida de **1 inch ≈25,4 mm**, vendida sob a marca registrada **SUPERBALL**, cortada para funcionar como inserto em raquete. Isso é uma evidência documental independente de que existiam Superballs comerciais aproximadamente no tamanho da B3. [Patentes do Google](https://patents.google.com/patent/US4082273A/en?utm_source=chatgpt.com)

Mas ela não fornece massa, densidade nem propriedades mecânicas da bola.

Há também documentação histórica de fabricação indicando variantes Wham-O de aproximadamente:

- 1⅛" ≈ **28,6 mm**
- 0,780" ≈ 19,8 mm
- grandes de ~1 15/16"

produzidas por uma contratada da Wham-O. Essa é uma fonte histórica secundária, útil principalmente para demonstrar que variantes genuínas na vizinhança de **29 mm** existiram, não para obter propriedades físicas precisas. [NoFrames](https://noframes.com/superballs/fullerton_manufacturing_co_history.htm?utm_source=chatgpt.com)

## O conjunto que eu usaria para uma bola ~30 mm

Para modelagem física, a combinação documental mais defensável hoje seria:

|Parâmetro|Valor recomendado|Status|
|---|---|---|
|Diâmetro de referência|**26 mm**|medido, Cross B3|
|Massa|**8,50 ± 0,02 g**|medida|
|Densidade bulk|**0,924 g/cm³**|derivada de m/D|
|Rigidez estática|**\(1,2\times10^4\) N/m ±5%)**|medida|
|Rigidez dinâmica|**\(2,3\times10^4\) N/m**|derivada do impacto|
|COR|**0,90 ±0,02**|medido|
|duração de contato|**1,9 ±0,1 ms**|medida|
|fabricante|desconhecido|lacuna|
|composição|desconhecida|lacuna|
|Zectron|**não confirmado**|não atribuir|
|Shore A|não encontrado|lacuna|
|Young \(E\)|não medido|lacuna|
|construção maciça|não informada para B3|lacuna|
|\(I\)|não medido|lacuna|
|\(I=\frac25mr^2=5,75\times10^{-7}\) kg·m²|somente se assumir esfera homogênea|derivação condicionada|

O achado mais importante é justamente esse: **há excelente caracterização mecânica de uma superball de 26 mm, mas sem composição; e há excelente documentação de composição/estrutura para a tecnologia Wham-O/Zectron, mas sem uma amostra experimental de ~30 mm que ligue inequivocamente as duas coisas.** Unir essas duas fontes como se descrevessem o mesmo objeto seria metodologicamente incorreto. [Física Sydney](https://www.physics.sydney.edu.au/~cross/PUBLICATIONS/38.%202BallBounce.pdf)

**Dica:** para uma base de dados de simulação, eu criaria campos separados `brand_confirmed`, `material_confirmed`, `solid_confirmed` e `property_source`. Assim você consegue usar a B3 de 26 mm como referência dinâmica sem, por acidente, transformar “superball” em “Wham-O Zectron”.


---------------
---------------------

> [!NOTE]
> Para cada superball identificada, registre marca/modelo, diâmetro, massa, densidade, composição, dureza/propriedades mecânicas e método, construção, inércia medida ou derivável e fonte. Separe rigorosamente tamanhos de 30, 43, 46 e 60 mm. Se não houver ficha para o alvo de 30 mm, deixe os campos em aberto e diga que valores de outras amostras não são transferíveis.


Sim. Reorganizando com um critério mais rígido, aparecem **objetos diferentes que coincidem aproximadamente em tamanho, mas não podem ser fundidos em uma única “superball”**. Em particular, a Wham-O comercial de ~43 mm não é automaticamente a amostra experimental de Cross de 43,1 mm; o mesmo vale para a Wham-O de ~46 mm e a amostra sólida de 46,0 mm usada em laboratório.

As densidades abaixo marcadas como **derivadas** foram calculadas exclusivamente com a massa e o diâmetro da **mesma amostra**:

\[ \rho=\frac{m}{(4/3)\pi(D/2)^3}. \]

### Fichas separadas por tamanho

|Classe|Marca/modelo/amostra|Diâmetro|Massa|Densidade|Composição|Construção|Dureza / propriedades mecânicas|Inércia|Status da evidência|
|---|---|---|---|---|---|---|---|---|---|
|**30 mm**|alvo ~30 mm|**30 mm: nenhuma ficha identificada**|—|—|—|—|—|—|**lacuna**|
|**43 mm comercial**|**Wham-O Superball Original #72036**|**42,4 mm**|—|—|**Zectron®**|não detalhada|fabricante declara alto quique; sem Shore/E/COR técnico|—|ficha comercial|
|**43 mm experimental**|Cross 1999, “Superball”, fabricante/modelo não informados|**43,1 mm**|**37,4 g**|**0,892 g/cm³ derivada**|não informada|não informada|impacto, histerese, compressão; \(t=3,00\) ms; COR ≈0,747 derivado; \(F\propto x^{1.32}\) no ensaio estático|não determinável rigorosamente|experimental|
|**46 mm comercial**|Wham-O Super Ball, reedição ~1998/99|**1-13/16 in = 46,04 mm**|—|—|**Zectron**, descrito como mesma fórmula da reedição|não detalhada|rebound comercial ~90%; sem Shore/E medidos|—|fonte comercial/jornalística|
|**46 mm experimental**|Cross 2014, “solid superball”, fabricante/modelo não informados|**46,0 mm**|**46,2 g**|**0,9065 g/cm³ derivada**|somente “rubber”; formulação não identificada|**maciça/solid**|\(\mu=0,45\pm0,08\) em granito; \(e_x=0,55\pm0,05\) em altos ângulos; vibrações e impacto medidos|**\(9,78\times10^{-6}\) kg·m²**, somente como valor do modelo \(I=0,4mR^2\)|experimental + modelo|
|**60 mm experimental**|Cross 2002, “large superball”, fabricante/modelo não informados|**60,0 mm**|**102,5 g**|**0,9063 g/cm³ derivada**|não informada|não informada|\(e_y=0,86\), \(e_x=0,76\) em bounce representativo; \(\mu_s=0,52\pm0,04\) em madeira|**não determinável rigorosamente**|experimental|

## 1. Alvo de 30 mm: deixar aberto

Para uma bola **realmente identificada como 30 mm**, não encontrei nesta busca uma ficha técnica ou estudo primário que forneça conjuntamente marca/modelo, massa e caracterização mecânica.

Portanto, para o alvo:

- marca/modelo: **—**
- \(D=30\) mm: **alvo, não amostra publicada**
- massa: **—**
- densidade: **—**
- composição: **—**
- Shore: **—**
- \(E\), \(G\), \(\nu\): **—**
- COR: **—**
- estrutura radial: **—**
- \(I\): **—**

Isso é importante porque existem amostras próximas, mas **elas não viram uma bola de 30 mm por escala**. Em particular, não vou usar massa/densidade/rigidez das bolas de 43, 46 ou 60 mm para preencher essa linha.

Mesmo propriedades de material não devem ser transferidas sem confirmação de que a formulação é a mesma.

---

# 2. Classe ~43 mm — Wham-O comercial

### Wham-O Superball Original, item #72036

O catálogo da Wham-O identifica explicitamente:

- modelo: **Superball Original**
- item: **#72036**
- material comercial: **Zectron®**
- diâmetro do produto: **1,67 in = 4,24 cm = 42,4 mm**

O mesmo catálogo dá 42,4 mm também para Superball Color #73041 e Sport #73088. [Unilog Assets](https://assets.unilogcorp.com/187/ITEM/DOC/Wham_O_102662157_Catalog.pdf?utm_source=chatgpt.com)

Essa é, portanto, uma **Superball identificada pelo fabricante**, mas não uma caracterização física completa.

### O que não aparece na ficha

Não encontrei nessa ficha:

- massa da esfera;
- densidade;
- Shore A/D;
- módulo de Young;
- módulo de cisalhamento;
- Poisson;
- COR medido em protocolo técnico;
- distribuição radial de massa;
- momento de inércia.

Logo **não há base para calcular \(I\)** apenas pelo fato de ser denominada Zectron.

O site atual da Wham-O continua dizendo explicitamente que a Original Superball é feita de Zectron. [Wham-O®](https://wham-o.com/products/superball-original?utm_source=chatgpt.com)

### Zectron não significa que podemos importar toda a patente

A patente US 3,241,834 de Norman Stingley, atribuída à Wham-O, descreve historicamente uma **bola maciça altamente resiliente de polibutadieno vulcanizado**, usando enxofre e reforços como sílica hidratada, negro de carbono ou óxido de lítio. A patente especifica gravidade específica aproximadamente **1,0–1,3**, com ~1,02 citado como favorável à máxima resiliência, e resiliência Yerzley superior a 90% segundo ASTM D945-59. [Patentes do Google](https://patents.google.com/patent/US3241834A/en?utm_source=chatgpt.com)

Mas isso deve ficar classificado como:

**patente histórica / formulação declarada**, e não como medição da Superball #72036 de 42,4 mm.

Ou seja, não vou colocar “densidade = 1,02 g/cm³” na ficha da #72036.

---

# 3. Classe 43 mm — amostra experimental de Cross 1999

Esta é outra bola.

Cross, em _The Bounce of a Ball_ (AJP 67, 1999), fornece na Tabela I:

- tipo: **Superball**
- marca: **não informada**
- modelo: **não informado**
- massa: **37,4 g**
- diâmetro: **43,1 mm**
- velocidade incidente: 3,12 m/s
- velocidade de retorno: 2,33 m/s
- duração do impacto: **3,00 ms**. [Physics Usyd](https://www.physics.usyd.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

### Densidade dessa amostra

Somente com seus próprios \(m,D\):

\[ \rho= \frac{0,0374} {\frac43\pi(0,02155)^3} = 892\ {\rm kg/m^3}. \]

Portanto:

**\(\rho=0,892\;g/cm^3\)** — derivada geometricamente.

Isso não é densidade do Zectron e não deve ser utilizada para a Wham-O #72036.

### COR

Usando os números da própria Tabela I:

\[ e=\frac{v_2}{v_1} =\frac{2,33}{3,12} \approx0,747. \]

Classificação:

**derivado dos dados experimentais de Cross**, não especificação de fabricante.

### Caracterização mecânica

Cross mede força de impacto com um disco piezoelétrico sobre uma barra de latão e mede as velocidades da bola utilizando dois feixes laser. [Physics Usyd](https://www.physics.usyd.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

A mesma bola também é submetida a compressão quase-estática entre placas metálicas. Cross relata que a curva estática da superball segue aproximadamente:

\[ F\propto x^{1.32}. \]

O estudo também compara histerese estática e dinâmica e observa que a perda estática da superball é pequena em relação à perda dinâmica. [Physics Usyd](https://www.physics.usyd.edu.au/~cross/PUBLICATIONS/BallBounce.pdf)

Portanto, temos **propriedades estruturais da bola**, mas não:

- Shore A;
- \(E\);
- \(G\);
- \(\nu\);
- composição química.

### Construção e inércia

O artigo **não identifica essa amostra de 43,1 mm como Wham-O/Zectron nem fornece distribuição radial da massa**.

Consequentemente:

\[ \boxed{I\ \text{não é derivável rigorosamente dos dados publicados}} \]

para essa amostra.

É possível escrever matematicamente \(2mR^2/5\), mas isso acrescentaria a hipótese de esfera maciça homogênea, que a caracterização dessa amostra não estabelece. Então não considero esse \(I\) um dado derivável da publicação.

---

# 4. Classe 46 mm — Wham-O comercial

Existe uma Wham-O comercial muito próxima de **46,0 mm**, mas ela deve permanecer separada da amostra científica abaixo.

Uma matéria de 1999 sobre o relançamento do produto informa que a Wham-O voltou a produzir uma Super Ball de:

\[ 1\frac{13}{16}"=1,8125"=46,04\ {\rm mm}. \]

A fonte diz que a empresa reutilizou os mesmos moldes e a fórmula Zectron para a reedição. [Christian Science Monitor](https://www.csmonitor.com/1999/0304/p23s3.html?utm_source=chatgpt.com)

Então podemos registrar:

**Marca:** Wham-O  
**Modelo comercial:** Super Ball / reedição  
**D:** ≈46,04 mm  
**Composição declarada:** Zectron  
**Massa:** não fornecida  
**Densidade:** não fornecida  
**Shore:** não fornecido  
**Módulos:** não fornecidos  
**Construção interna:** não caracterizada nessa fonte  
**I:** não disponível

A alegação de retorno de aproximadamente 90% também aparece nessa fonte, mas é uma descrição comercial/histórica, não um ensaio mecânico documentado com protocolo laboratorial. [Christian Science Monitor](https://www.csmonitor.com/1999/0304/p23s3.html?utm_source=chatgpt.com)

**Não vou combinar essa bola com a de Cross de 46,0 mm.**

Mesmo diâmetro não é identificação de exemplar.

---

# 5. Classe 46 mm — superball experimental sólida

Esta é provavelmente a melhor amostra experimental dentre as quatro classes.

Rod Cross, _Oblique Bounce of a Rubber Ball_, **Experimental Mechanics 54 (2014), 1523–1536**, identifica explicitamente:

- “solid superball”
- massa: **46,2 g**
- diâmetro: **46,0 mm**. [ResearchGate](https://www.researchgate.net/publication/278104773_Oblique_Bounce_of_a_Rubber_Ball?utm_source=chatgpt.com)

Não há fabricante/modelo comercial identificado.

### Densidade

\[ \rho= \frac{0,0462} {\frac43\pi(0,023)^3} =906,5\ {\rm kg/m^3} \]

ou:

\[ \boxed{\rho=0,9065\ {\rm g/cm^3}} \]

**Derivada exclusivamente dessa amostra.**

Curiosamente ela fica perto da densidade da bola de 60 mm de outro estudo, mas isso **não demonstra que sejam o mesmo material**.

### Construção

Aqui temos uma informação que a amostra de 43,1 mm não tinha:

> a própria publicação a caracteriza como **solid superball**. [ResearchGate](https://www.researchgate.net/publication/278104773_Oblique_Bounce_of_a_Rubber_Ball)

Logo:

**construção = maciça**, segundo o artigo.

Não aparecem núcleo, capa ou camadas distintas.

Mas “maciça” ainda não demonstra quimicamente que toda a esfera tem densidade microscópica perfeitamente uniforme.

### Método mecânico

As bolas foram lançadas contra uma placa de **granito polido**, tipicamente entre aproximadamente 4–7 m/s, com ângulos de incidência variados. A trajetória foi gravada com câmera Casio EX-F1 a **300, 600 ou 1200 fps**, com linhas no equador para determinar rotação; Cross estima erro máximo de ±2% para velocidades lineares e angulares. [ResearchGate](https://www.researchgate.net/publication/278104773_Oblique_Bounce_of_a_Rubber_Ball)

### Coeficiente de atrito

Para essa superball sobre granito polido:

\[ \boxed{\mu=0,45\pm0,08}. \]

Esse valor é obtido dos experimentos de bounce em baixos ângulos de incidência. [ResearchGate](https://www.researchgate.net/publication/278104773_Oblique_Bounce_of_a_Rubber_Ball)

Não é uma propriedade universal “da borracha”: é **superball + superfície de granito + condição experimental**.

### Restituição tangencial

Em ângulos elevados:

\[ \boxed{e_x=0,55\pm0,05}. \]

Cross relaciona o valor relativamente alto de \(e_x\) da superball à baixa frequência relativa da vibração tangencial e ao menor coeficiente de atrito comparado à bola oca usada no mesmo estudo. [ResearchGate](https://www.researchgate.net/publication/278104773_Oblique_Bounce_of_a_Rubber_Ball)

### Vibração

A superball foi fixada a uma placa/piezo e excitada por impacto de uma pequena esfera de aço.

Foram observados aproximadamente:

- vibração normal: período ≈ **4,5 ms**;
- vibração tangencial principal: ≈ **3,5 ms**;
- modo tangencial de baixa frequência: ≈ **25 ms**;
- impacto vertical da bola a <2 m/s: ≈ **3,4 ms**. [ResearchGate](https://www.researchgate.net/publication/278104773_Oblique_Bounce_of_a_Rubber_Ball)

Isso é particularmente útil porque são dados mecânicos da **própria esfera de 46 mm**, não propriedades genéricas de elastômero.

### Shore e módulos

Não encontrei:

- Shore A;
- Shore D;
- \(E\) medido;
- \(G\) medido;
- densidade do polímero separada da densidade bulk.

Portanto esses campos ficam abertos.

### Momento de inércia

O próprio formalismo de Cross escreve:

\[ I_{\rm cm}=\alpha mR^2, \]

e utiliza para uma esfera sólida:

\[ \alpha=0,4. \] :chatgpt-content-reference{index="14"} Aplicando a **hipótese do modelo de esfera sólida uniforme** à amostra explicitamente descrita como sólida: \[ I= 0,4(0,0462)(0,023)^2 \]\[ \boxed{I\approx9,78\times10^{-6}\ {\rm kg\,m^2}}. \]

Eu classificaria isso como:

**DERIVADO NO MODELO — não medido diretamente.**

É mais forte que simplesmente inventar uma distribuição de massa porque o próprio artigo modela esfera sólida com \(\alpha=0,4\), mas ainda não é uma medição experimental de \(I\).

---

# 6. Classe 60 mm — superball experimental de Cross 2002

Cross usa uma:

- “large superball”
- massa: **102,5 g**
- diâmetro: **60,0 mm**. [Physics UMD](https://physics.umd.edu/courses/Phys405/Hill/Fall05/Information/AJP/AJP00482.pdf)

Marca e modelo **não aparecem**.

Logo:

**não atribuir Wham-O**  
**não atribuir Zectron**

### Densidade

\[ \rho= \frac{0,1025} {\frac43\pi(0,030)^3} = 906,3\ {\rm kg/m^3}. \]

Portanto:

\[ \boxed{\rho=0,9063\ {\rm g/cm^3}}. \]

Novamente: isso é a densidade geométrica da **bola de 60 mm**, não da de 46 ou de 30 mm.

### Método

Cross lançou a bola manualmente sobre piso de madeira duro e liso, com backspin. Uma linha branca sobre o diâmetro permitiu determinar a rotação em vídeo.

Foram registrados **30 impactos**, sendo três impactos quase idênticos selecionados para análise. [Physics UMD](https://physics.umd.edu/courses/Phys405/Hill/Fall05/Information/AJP/AJP00482.pdf)

Em um dos impactos representativos:

\[ e_y=0,86 \]

e

\[ e_x=0,76. \] :chatgpt-content-reference{index="17"} Esses números são **resultados daquele impacto**, não propriedades universais da bola. ### Atrito estático Cross também mede quatro superballs idênticas comprimidas em uma caixa sobre a madeira, obtendo: \[ \boxed{\mu_s=0,52\pm0,04}. \] :chatgpt-content-reference{index="18"} Novamente, é específico para o par: **superball de 60 mm / madeira usada no experimento.** ### Construção Aqui aparece uma diferença importante em relação à bola de 46 mm. O artigo discute teoricamente tanto: \[ I=\frac25mR^2 \]

para esfera sólida uniforme, quanto:

\[ I=\frac23mR^2 \]

para casca esférica fina. [Physics UMD](https://physics.umd.edu/courses/Phys405/Hill/Fall05/Information/AJP/AJP00482.pdf)

Mas a seção experimental **não caracteriza a própria superball de 60 mm como “uniform solid sphere” nem publica distribuição radial de massa**.

Consequentemente, para cumprir seu critério:

\[ \boxed{I_{60\,mm}=\text{não determinado}} \]

Eu não registraria os \(3,69\times10^{-5}\ {\rm kg\,m^2}\) que resultariam de \(2mR^2/5\) como momento da amostra, porque isso importaria uma hipótese geométrica não confirmada experimentalmente.

---

## Resultado consolidado para banco de dados

Eu manteria exatamente estas entidades separadas:

|ID sugerido|Identificação segura|Não misturar com|
|---|---|---|
|`SB-30-TARGET`|30,0 mm alvo; **sem ficha encontrada**|qualquer 26/43/46/60 mm|
|`WHAMO-72036-42.4`|Wham-O #72036, 42,4 mm, Zectron|Cross 43,1 mm|
|`CROSS1999-43.1`|43,1 mm, 37,4 g, amostra experimental|Wham-O #72036|
|`WHAMO-REISSUE-46.04`|Wham-O reedição, ~46,04 mm, Zectron|Cross 46,0 mm|
|`CROSS2014-46.0`|46,0 mm, 46,2 g, **sólida**, experimental|Wham-O comercial|
|`CROSS2002-60.0`|60,0 mm, 102,5 g, experimental|todas as menores|

O ponto metodológico mais importante ficou bem claro: **hoje o melhor conjunto mecânico é o de 46,0 mm, mas ele não pode preencher a bola-alvo de 30 mm**. Para 30 mm, massa, densidade, Shore, módulo e inércia continuam genuinamente desconhecidos até aparecer uma amostra identificada desse tamanho.

**Dica:** para a próxima busca, eu focaria especificamente em catálogos antigos Wham-O de **1⅛" (~28,6 mm)** e em trabalhos de materiais que tenham ensaiado pequenas _high-bounce/super balls_. Isso é muito mais promissor para fechar o alvo ~30 mm do que tentar escalar as excelentes medições de 43–60 mm.