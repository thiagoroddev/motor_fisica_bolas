> [!NOTE]
> Localize regras FIVB, fichas e estudos de bolas indoor identificadas por modelo (por exemplo V200W, MVA200, V5M5000 quando realmente presentes na fonte). Busque massa/dimensões/tolerâncias, pressão, materiais e construção de painéis, camadas, espessuras, câmara, massa radial e inércia. Não inclua bolas de praia como se fossem indoor.


Localizei um conjunto bom de fontes oficiais e estudos em que os modelos são realmente identificados. Mantive **vôlei indoor** separado de beach volleyball e, principalmente, não atribuí a V200W/MVA200/V5M5000 dados internos que só aparecem em regras genéricas ou em outra bola.

## 1. Regra FIVB vigente para bola indoor

A referência principal é o **Official Volleyball Rules 2025–2028**, aprovado pelo 39º Congresso Mundial da FIVB. Na regra 3.1, a bola indoor deve ser esférica, com cobertura de couro flexível ou couro sintético e uma câmara interna de borracha ou material semelhante. A circunferência é **65–67 cm**, a massa **260–280 g** e a pressão interna **0,30–0,325 kg/cm²**, equivalente no próprio documento a **4,26–4,61 psi** ou **294,3–318,82 hPa**. [FIVB](https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN.pdf)

Importante: isso é **regra da categoria**, não ficha de fabricação de um modelo específico. Portanto, não significa que toda V200W tenha exatamente 270 g ou que sua câmara tenha uma construção específica além do que o fabricante documentar.

A própria FIVB mantém uma lista atual de bolas indoor aprovadas. Nela aparecem atualmente, entre outras, **Mikasa V200W**, **Mikasa V300W** e **Molten V5M5000**. A antiga **MVA200 não aparece na lista vigente**, embora tenha sido bola oficial FIVB em ciclos anteriores. [FIVB](https://www.fivb.com/inside-fivb/legal/homologation/?utm_source=chatgpt.com)

---

## 2. Protocolo FIVB de homologação para bolas indoor

A página atual de homologação da FIVB ainda fornece um PDF chamado **“Testing Protocol – Balls (Indoor)”**, identificado internamente como parte das **FIVB Homologation Regulations 2022**. Ou seja: a página de homologação é atual, mas o PDF técnico vinculado traz “2022” no cabeçalho. [FIVB](https://www.fivb.com/inside-fivb/legal/homologation/)

Para bolas tamanho 5, de **8 a 18 painéis**, o protocolo especifica:

|Parâmetro|Requisito FIVB de homologação|
|---|---|
|Material da cobertura|couro sintético: **non-woven fabric + PU**|
|Nº de painéis|**8–18**|
|Massa|**270 ± 10 g**|
|Circunferência|**66,0 ± 1,0 cm**|
|Esfericidade|**≤ 1,5%**|
|Pressão|**0,30–0,325 kg/cm²**|
|Força de impacto, queda de 1 m|**387,5–402,5 N**|
|Altura de rebote, queda de 1 m|**60–66 cm**|
|Durabilidade|≥ **10.000 impactos** a 50 ± 2 km/h|
|Perda de pressão|≤ **10%** em 72 h|
|Temperatura de laboratório|**20–25 °C**|

O protocolo ainda exige testes químicos para corantes azo, pentaclorofenol e tetraclorofenol. A medição de circunferência/esfericidade é indicada com máquina CSM1; impacto e rebote usam placa de força Kistler. [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)

Isso é especialmente útil porque fornece **tolerâncias e ensaios que a regra de jogo não fornece**, mas ainda não oferece espessuras de camada, massa radial ou momento de inércia.

---

# 3. Mikasa V200W

### Identificação

A própria Mikasa identifica a **V200W tamanho 5** como bola oficial FIVB e fornece:

- circunferência: **65–67 cm**
- massa: **260–280 g**
- cobertura: **Super Composite Cover**
- construção: **laminated**
- superfície: **Double Dimple**
- estrutura: **18 painéis**
- material superficial desenvolvido em **microfibra + PU**. [Mikasa Sports](https://mikasasports.co.jp/e/sports/vlb00001/?utm_source=chatgpt.com)

A ficha brasileira da Mikasa também especifica pressão recomendada de **4,27–4,62 psi**, praticamente coincidente com a faixa FIVB. [Mikasa Brasil](https://www.mikasa.com.br/MK000062.html?utm_source=chatgpt.com)

### Construção interna

Um catálogo Mikasa de 2021 é particularmente interessante porque mostra a construção da V200W em corte e identifica:

1. superfície/cobertura de microfibra;
2. **rubber layer**, descrita como borracha natural revestida;
3. **nylon winding layer**;
4. **bladder** com **borracha butílica**, usada para reduzir permeabilidade ao ar.

O catálogo também associa a V200W a 18 painéis aerodinâmicos e superfície Double Dimple. [FlipHTML5](https://fliphtml5.com/frfs/hrbf/Mikasa_21/?utm_source=chatgpt.com)

Portanto, para a V200W há documentação do fabricante para uma arquitetura do tipo:

**microfibra/PU → camada de borracha → enrolamento de nylon → câmara de butil.**

O que **não encontrei em documentação primária confiável** foi:

- espessura da microfibra/PU;
- espessura da camada de borracha;
- diâmetro dos fios ou espessura do enrolamento de nylon;
- espessura da câmara de butil;
- densidade de cada camada;
- massa individual de cada camada;
- posição radial do centro de massa das camadas;
- momento de inércia medido.

Há páginas comerciais na internet alegando espessuras de PU e butil, mas não encontrei rastreabilidade suficiente para tratá-las como especificação Mikasa. Eu não as usaria para modelagem física séria.

---

# 4. Mikasa MVA200

A MVA200 aparece bastante na literatura científica justamente porque foi uma mudança grande em relação às bolas tradicionais.

## Construção documentada pelo fabricante

O catálogo Mikasa descreve a **MVA200** como:

- tamanho 5;
- **8 painéis**;
- superfície embossed/dimpled;
- cobertura de **microfibra sintética**;
- nylon wound center;
- camada de borracha;
- enrolamento de nylon;
- câmara de **borracha butílica**. [Mikasa Sports](https://mikasasports.com/wp-content/uploads/2019/01/Mikasa-2019-Catalog.pdf?utm_source=chatgpt.com)

Uma publicação acadêmica secundária sobre desenvolvimento de equipamentos esportivos também registra aproximadamente **32.000 pequenas depressões/dimples**, oito painéis em forma de chama e redução de cerca de 30% no comprimento total das junções em comparação com desenhos anteriores. [ResearchGate](https://www.researchgate.net/publication/251300086_Ein_Beitrag_zur_systematischen_Sportgerateentwicklung_Untersuchung_der_Integrierten_Produktentwicklung_als_Vorgehensmodell_fur_die_systematische_Entwicklung_von_Sportgeraten?utm_source=chatgpt.com)

Essa fonte não deve substituir a ficha da Mikasa para materiais, mas é útil para caracterização geométrica da superfície.

---

# 5. Molten V5M5000

A documentação atual da Molten é bastante clara.

No catálogo Molten 2026, a **V5M5000 tamanho 5** é descrita como:

- bola indoor;
- cobertura **FLISTATEC microfibre synthetic leather**;
- **18 painéis**;
- construção **thermo-welded**;
- câmara **nylon-wound butyl**;
- superfície com estrutura elevada em padrão tipo honeycomb/hexagonal, usada pela tecnologia FLISTATEC para controlar perturbações do escoamento. [Molten](https://molten.playwiththebest.com/media/wysiwyg/pdfs/molten_catalogue_2026.pdf?utm_source=chatgpt.com)

Um catálogo oficial Molten mais antigo também confirma:

- premium micro-fiber composite cover;
- nylon wound;
- tamanho e massa oficiais;
- FIVB Approved. [Molten USA](https://moltenusa.com/product_images/uploaded_images/2016-Molten-USA-Catalogue-web.pdf?utm_source=chatgpt.com)

Outro catálogo Molten especifica explicitamente para a V5M5000:

- cobertura: PU;
- 18 painéis;
- construção laminada;
- câmara de butil;
- circunferência **65–67 cm**;
- massa **260–280 g**. [Website Start](https://cdn.website-start.de/proxy/apps/the5mu/uploads/gleichzwei/instances/A272FA96-47D4-4FCE-8097-00B5C6775530/wcinstances/epaper/f7e0c1af-5335-4b56-9703-1f7c6ee3a26c/pdf/MOLTEN-2020-VOLEYBOL.pdf?utm_source=chatgpt.com)

Há aqui uma pequena diferença de terminologia entre catálogos/mercados: documentação mais recente chama a construção de **“18-panel thermo-welded”**, enquanto catálogo anterior usa “laminated”. Eu não trataria esses termos como necessariamente equivalentes sem saber se houve mudança de geração fabril.

---

# 6. Estudo experimental com V200W, MVA200 e V5M5000 juntas

Uma das melhores fontes porque identifica explicitamente as três bolas é:

**Hong et al., “Aerodynamic Characteristics of New Volleyball for the 2020 Tokyo Olympics”, Applied Sciences, 2020.**

Foram ensaiadas:

- **Mikasa V200W**
- **Mikasa MVA200**
- **Molten V5M5000**

em túnel de vento. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

O artigo informa para o conjunto de bolas ensaiadas:

- diâmetro adotado/medido: **0,20 m**;
- massa: **0,269 ± 0,002 kg**;
- pressão interna: **0,3 kgf/cm²**;
- velocidades de vento: **7–35 m/s**;
- medições em duas orientações dos painéis;
- três repetições por condição. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

Aqui é importante interpretar direito: o artigo não fornece uma tabela dizendo “V200W = X g, MVA200 = Y g, V5M5000 = Z g”. Ele declara essas características como condições uniformizadas dos exemplares experimentais. Portanto, **não dá para transformar 269 ± 2 g em especificação comercial individual de cada modelo**.

Os números de painéis tratados pelo artigo são:

|Modelo|Painéis|
|---|---|
|V200W|**18**|
|MVA200|**8**|
|V5M5000|**18**|

O estudo encontrou diferenças grandes no regime aerodinâmico e no Reynolds crítico entre modelo e orientação, portanto é evidência direta de que as diferentes geometrias superficiais não são meramente cosméticas. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

---

# 7. Estudo MVA200CEV × V5M5000

O artigo **“Surface Patterns for Drag Modification in Volleyballs”**, de 2019, identifica explicitamente:

- **Mikasa MVA200CEV**
- **Molten V5M5000**

além de bolas Adidas e Mizuno de comparação. [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)

Para os modelos comerciais utilizados, informa:

- diâmetro: aproximadamente **21 cm**;
- circunferência normativa: **65–67 cm**;
- massa: **260–280 g**;
- MVA200CEV: **8 painéis, superfície dimpled**;
- V5M5000: descrita no artigo como superfície com padrão hexagonal. [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)

Vale uma cautela: o artigo usa uma descrição simplificada de “panel number/pattern” em alguns trechos que pode não coincidir perfeitamente com a nomenclatura industrial dos 18 painéis da V5M5000 documentada pela Molten. Para número de painéis, eu priorizaria a ficha do fabricante; para a **geometria superficial aerodinâmica**, o estudo é valioso.

---

# 8. MVA200 e V5M5000 em estudo aerodinâmico japonês

Também encontrei o trabalho de **Ito, Seo e Asai (2012), “Aerodynamic Difference between two official volley balls”**, que identifica explicitamente:

- Mikasa **MVA200**, oito painéis com dimples;
- Molten, bola com superfície de padrão hexagonal, correspondente à geração **V5M5000** descrita nos trabalhos associados.

O objetivo foi comparar as diferenças aerodinâmicas entre as duas bolas oficiais e observar a transição de arrasto em diferentes orientações. [J-STAGE](https://www.jstage.jst.go.jp/browse/jsmemecj/2012/0/_contents/-char/ja/?from=26&utm_source=chatgpt.com)

Essa fonte ajuda a caracterizar superfície e aerodinâmica, mas não fornece uma decomposição de massa das camadas.

---

# 9. Comparação física segura dos três modelos

|Campo|V200W|MVA200|V5M5000|
|---|---|---|---|
|Categoria|Indoor tamanho 5|Indoor tamanho 5|Indoor tamanho 5|
|Status FIVB atual|**Approved / bola oficial**|modelo histórico; não consta na lista atual|**Approved**|
|Circunferência comercial|65–67 cm|65–67 cm|65–67 cm|
|Massa comercial|260–280 g|260–280 g|260–280 g|
|Pressão FIVB aplicável|0,30–0,325 kg/cm²|idem durante seu regime FIVB|idem|
|Painéis|**18**|**8**|**18**|
|Cobertura|microfibra + PU / Super Composite|microfibra sintética|microfibra sintética FLISTATEC|
|Textura|Double Dimple|dimpled/embossed|honeycomb/hexagonal raised pattern|
|Construção|laminada|construção em camadas, nylon wound|termo-soldada/laminada conforme geração|
|Camada de borracha|documentada|documentada|não encontrei espessura/composição detalhada|
|Enrolamento|nylon|nylon|nylon|
|Câmara|butil|butil|butil|
|Espessuras quantitativas|**não publicadas**|**não publicadas**|**não publicadas**|
|Massa por camada|**não publicada**|**não publicada**|**não publicada**|
|Distribuição radial da massa|**não publicada**|**não publicada**|**não publicada**|
|Momento de inércia medido|**não localizado**|**não localizado**|**não localizado**|

Fontes principais: Mikasa para V200W/MVA200, Molten para V5M5000 e FIVB para requisitos gerais. [Mikasa Sports](https://mikasasports.co.jp/e/sports/vlb00001/?utm_source=chatgpt.com)

---

## 10. O principal buraco documental: massa radial e momento de inércia

Essa parte merece bastante cuidado. Nas fontes primárias e estudos identificáveis que consegui localizar, **não encontrei uma medição de momento de inércia axial das V200W, MVA200 ou V5M5000**, nem uma tabela suficientemente completa de:

\[ (m_i,r_i,t_i,\rho_i) \]

por camada que permita calcular a inércia real sem hipóteses.

Conhecer apenas massa total \(M\) e raio externo \(R\) **não basta** para determinar \(I\).

Por exemplo, assumir:

\[ I=\frac23 MR^2 \]

significaria modelar a bola como **casca esférica infinitamente fina e com massa uniformemente distribuída**, algo que não é exatamente verdadeiro para uma bola com:

- câmara;
- válvula;
- enrolamento;
- borracha;
- adesivo;
- cobertura;
- painéis;
- regiões de junção.

Do mesmo modo,

\[ I=\frac25MR^2 \]

seria o modelo de esfera maciça homogênea e seria ainda menos representativo.

Então eu classificaria qualquer \(I\) obtido apenas de massa e diâmetro como **modelo idealizado**, não como propriedade medida da V200W/MVA200/V5M5000.

### O que seria necessário para derivar uma inércia realmente defensável

Precisaríamos de algo como:

\[ I=\sum_i I_i \]

com a massa e raios interno/externo de cada camada. Para uma casca esférica homogênea de espessura finita, cada camada poderia ser tratada a partir de \(r_i\), \(r_o\) e densidade \(\rho\).

Isso exige justamente os dados que os fabricantes normalmente não publicam.

---

## Separação de beach volleyball

Não misturei aqui a **Mikasa BV550C**, Wilson OPTX ou outras bolas de praia. A FIVB mantém protocolo e lista de aprovação próprios para **Beach**, separados do protocolo “Balls (Indoor)”. [FIVB](https://www.fivb.com/beach-volleyball/the-game/official-rules-of-the-games/?utm_source=chatgpt.com)

Inclusive a bola de praia tem requisitos físicos diferentes, então usar dados dela para preencher lacunas da V200W seria incorreto.

### Fontes mais úteis encontradas

- **FIVB Official Volleyball Rules 2025–2028**, regra 3, especialmente 3.1. [FIVB](https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN.pdf)
- **FIVB Homologation Regulations — Testing Protocol: Balls (Indoor)**, pág. 13 do documento vinculado pela FIVB. [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)
- **Mikasa V200W — página técnica oficial**. [Mikasa Sports](https://mikasasports.co.jp/e/sports/vlb00001/?utm_source=chatgpt.com)
- **Mikasa Product Catalog — V200W/MVA200**, incluindo corte construtivo com borracha, nylon e butil. [Mikasa Sports](https://mikasasports.com/wp-content/uploads/2019/01/Mikasa-2019-Catalog.pdf?utm_source=chatgpt.com)
- **Molten Catalogue 2026 — V5M5000**, cobertura, 18 painéis, termo-soldagem e câmara nylon-wound butyl. [Molten](https://molten.playwiththebest.com/media/wysiwyg/pdfs/molten_catalogue_2026.pdf?utm_source=chatgpt.com)
- **Hong et al. 2020**, ensaio V200W + MVA200 + V5M5000 no mesmo túnel de vento. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)
- **Surface Patterns for Drag Modification in Volleyballs, 2019**, incluindo MVA200CEV e V5M5000. [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)
- **Ito, Seo & Asai 2012**, comparação aerodinâmica entre as gerações MVA200 e Molten. [J-STAGE](https://www.jstage.jst.go.jp/browse/jsmemecj/2012/0/_contents?from=26&utm_source=chatgpt.com)

**Minha dica:** para um modelo físico/simulador, eu criaria duas classes de parâmetros separadas: `documented` para valores efetivamente publicados e `assumed/measured` para espessuras, densidades e inércia. No caso dessas três bolas, o próximo salto de qualidade não virá de mais ficha comercial; provavelmente exigirá **patentes, desmontagem física ou medição pendular/bifilar do momento de inércia**. Isso evita colocar no simulador um número “preciso” de \(I\) que, na verdade, veio de uma esfera ideal.

> [!NOTE]
> Para cada modelo indoor, liste em tabela fabricante/modelo/ano; massa, circunferência/diâmetro e tolerância; pressão permitida/declarada; painelamento, costuras/textura; materiais, camadas, espessuras e dados de massa/densidade radial; inércia medida ou calculável a partir de dados publicados. Cite fonte e localização e mantenha separadas regra FIVB, declaração de fabricante e medição.

Abaixo eu mantenho **três níveis separados**:

- **[FIVB]** = limite regulamentar/homologação; não é medição de uma unidade específica.
- **[Fabricante]** = declaração comercial/técnica do modelo.
- **[Estudo]** = valor ou condição experimental realmente usada/medida no artigo.

Não incluí bolas de praia.

## Regra-base FIVB indoor

A regra vigente FIVB 2025–2028, **Regra 3.1, página impressa 16**, exige bola esférica, cobertura de couro flexível ou couro sintético, câmara de borracha ou material semelhante, **65–67 cm**, **260–280 g** e **0,30–0,325 kg/cm²**. [FIVB](https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN-v05.pdf)

O protocolo técnico de homologação indoor, **FIVB Homologation Regulations 2022, p. 13**, é mais específico para bola tamanho 5: **8–18 painéis**, couro sintético do tipo **non-woven fabric + PU**, massa **270 ± 10 g**, circunferência **66,0 ± 1,0 cm**, esfericidade ≤1,5% e pressão **0,30–0,325 kg/cm²**. [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)

### Conversão geométrica da faixa FIVB

A circunferência 65–67 cm corresponde, para uma esfera ideal, a:

- \(D=65/\pi\approx20,69\) cm
- \(D=67/\pi\approx21,33\) cm

Portanto, o valor nominal equivalente é cerca de **21,01 ± 0,32 cm de diâmetro**. Isso é **derivado matematicamente**, não uma tolerância de diâmetro publicada pela FIVB.

---

# Modelos identificados

|Fabricante / modelo / época|Massa e dimensão|Pressão|Painéis, junções e textura|Materiais e camadas|Espessura / massa / densidade radial|Inércia|
|---|---|---|---|---|---|---|
|**Mikasa V200W** — lançada para substituir a MVA200 e adotada como bola oficial para Tóquio 2020; documentada em estudo de 2020|**[Fabricante/FIVB]** tamanho 5; 65–67 cm e 260–280 g como especificação normativa/comercial. **[Estudo 2020]** exemplar(es) condicionado(s) com **D = 0,200 m** e **m = 0,269 ± 0,002 kg**. O artigo não individualiza uma massa diferente por modelo.|**[FIVB]** 0,30–0,325 kg/cm². **[Estudo]** pressão ajustada para **0,3 kgf/cm²** durante o túnel de vento.|**[Fabricante]** **18 painéis**, construção aerodinâmica; superfície **Double Dimple**. **[Estudo]** confirma V200W de 18 painéis e compara duas orientações de painel/seam, Faces A/B.|**[Fabricante]** cobertura **microfibra + PU**; documentação Mikasa descreve ainda camada de borracha natural revestida, enrolamento de nylon e bladder de borracha butílica.|**Não publicado** nas fontes localizadas: espessura da cobertura, da borracha, do enrolamento ou da câmara; massa de cada camada; densidade; posição radial das massas.|**Não localizada medição de \(I\)**. Também **não é calculável de modo específico para a V200W** a partir das fontes publicadas porque falta distribuição radial de massa.|
|**Mikasa MVA200** — introduzida em **2008**; bola oficial FIVB em ciclos anteriores|**[Fabricante]** tamanho 5, **65–67 cm**, **260–280 g** em catálogo Mikasa. **[Estudo 2020]** mesma condição experimental do conjunto: **D = 0,200 m**, **m = 0,269 ± 0,002 kg**. **[Estudo 2019]** outra amostra MVA200CEV descrita como aproximadamente **D = 21 cm**, circ. 65–67 cm e 260–280 g.|**[FIVB histórica/aplicável]** 0,30–0,325 kg/cm². **[Estudo 2020]** 0,3 kgf/cm².|**[Fabricante]** **8 painéis**; superfície **embossed and dimpled**; painéis colados/laminados, não costurados convencionalmente. **[Estudos]** identificada como bola de oito painéis e superfície dimpled.|**[Fabricante]** cobertura macia de **microfibra sintética**; camada de borracha natural revestida; **nylon winding layer**; bladder com **borracha butílica**.|**Não publicado**: espessuras individuais, densidade das camadas, massa por camada ou raios de interface.|**Nenhuma medição de momento de inércia localizada**. Dados publicados são insuficientes para derivação radial realista.|
|**Molten V5M5000** — introduzida na geração de bolas de **2008**; ainda FIVB Approved em 2026|**[FIVB/fabricante]** tamanho 5; “official size and weight”; portanto categoria 65–67 cm / 260–280 g, mas o catálogo Molten 2026 não imprime esses números na ficha mostrada. **[Estudo 2020]** D = **0,200 m**, conjunto de bolas com **0,269 ± 0,002 kg**. **[Estudo 2019]** D ≈ **21 cm**, circ. 65–67 cm, 260–280 g.|**[FIVB]** 0,30–0,325 kg/cm². **[Estudo 2020]** 0,3 kgf/cm².|**[Fabricante 2026]** **18 painéis termo-soldados**; superfície FLISTATEC de microtextura elevada em padrão **honeycomb**. **[Estudo]** descreve relevo hexagonal e testa orientação dos painéis.|**[Fabricante 2026]** cobertura **FLISTATEC Microfibre Synthetic Leather**; construção 18-panel thermo-welded; **nylon-wound butyl bladder**. Catálogos anteriores também chamam a cobertura de premium microfiber composite e o corpo de nylon-wound.|**Não publicados** espessura da microfibra/PU, espessura da carcaça/enrolamento, espessura do butil, massas ou densidades individuais.|**Nenhuma medição publicada localizada**. Não há dados radiais suficientes para calcular \(I\) específico.|

---

# 1. Mikasa V200W

### Identificação e época

Hong et al. (2020) identificam explicitamente a **Mikasa V200W** como a nova bola oficial prevista para os Jogos de Tóquio, contrapondo-a à MVA200 e à V5M5000. O artigo diz que a V200W possui **18 painéis**. Localização: **Introduction e §2 Methods; Fig. 2(a,b)**. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

A FIVB atualmente lista a **V200W como Official Supplier / Indoor** e também na relação FIVB Approved. [FIVB](https://www.fivb.com/inside-fivb/legal/homologation/?utm_source=chatgpt.com)

### Massa e dimensão: o que é realmente medição

O ponto mais importante é não transformar o experimento em ficha de fábrica. Hong et al. informam no §2:

> “diameter ... uniformly 0.2 m, its weight was 0.269 ± 0.002 kg”

para as bolas usadas no experimento, junto com pressão de 0,3 kgf/cm². [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

Portanto:

**[Estudo]**

- diâmetro: **0,200 m**
- massa: **0,269 ± 0,002 kg**
- pressão preparada: **0,3 kgf/cm²**

Mas o artigo **não fornece uma linha individual do tipo “V200W = 269 g”**. A formulação é comum ao conjunto experimental.

### Painéis/textura

A página Mikasa europeia declara:

- 18-panel aerodynamic construction;
- **Double Dimple**;
- material **Original Microfiber + PU**. [MikasaSport.EU](https://mikasasport.eu/en_US/c/Balls/54/1/full?utm_source=chatgpt.com)

A literatura experimental de Hong et al. trata explicitamente as costuras/junções e orientação superficial como variáveis aerodinâmicas; as posições A e B são mostradas na **Fig. 2**. [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

### Camadas

O material Mikasa da geração V200W descreve uma construção interna com:

1. cobertura de microfibra;
2. camada de borracha;
3. enrolamento de nylon;
4. câmara/bladder.

O catálogo da geração precedente explicita que a camada de borracha é baseada em **natural rubber**, o winding é nylon flexível e a câmara usa **butyl rubber**; a documentação da V200W mantém essa arquitetura construtiva. Não encontrei, porém, valores quantitativos de espessura ou massa para essas camadas em fonte primária acessível.

Assim, **não considero seguro atribuir milímetros específicos à V200W**.

---

# 2. Mikasa MVA200

Aqui a documentação interna é melhor.

O **Mikasa USA Product Catalog 2018, p. 9**, mostra a MVA200 e uma seção específica “CONSTRUCTION”. Ela declara:

- **8-panel design**;
- superfície **embossed and dimpled**;
- “exclusive soft micro-fiber cover”;
- nylon-wound center;
- tamanho 5. [Mikasa Sports](https://mikasasports.com/wp-content/uploads/2018/01/2018_MikasaUSA_Catalog_4Web.pdf?utm_source=chatgpt.com)

Na mesma página, o fabricante descreve três elementos internos:

**Rubber Layer** — borracha natural revestida para alterar toque/impacto;

**Nylon Winding Layer** — fio de nylon flexível enrolado para manter durabilidade e esfericidade;

**Bladder** — aplicação de **butyl rubber** para reduzir permeabilidade ao ar. [Mikasa Sports](https://mikasasports.com/wp-content/uploads/2018/01/2018_MikasaUSA_Catalog_4Web.pdf?utm_source=chatgpt.com)

Um catálogo Mikasa alemão de 2016 fornece explicitamente para a **MVA200**:

- circunferência: **65–67 cm**
- peso: **260–280 g**

e identifica o modelo como bola oficial FIVB daquele período. Localização: catálogo, **p. 21**. [MIKASA Deutschland](https://www.mikasa.de/files/mikasa/media/Mikasa-Katalog_2016_web.pdf?utm_source=chatgpt.com)

### Medições/condições experimentais

Hong et al. 2020:

- MVA200 identificada nominalmente;
- 8 painéis;
- exemplar submetido ao mesmo protocolo de **D=0,200 m**, \(m=0,269\pm0,002\) kg e \(p=0,3\) kgf/cm². [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

Já o estudo **Surface Patterns for Drag Modification in Volleyballs** usa a variante nominalmente identificada **MVA200CEV**. No §2 “Experiments” ela é descrita como:

- aproximadamente **21 cm de diâmetro**;
- circunferência nominal **65–67 cm**;
- peso **260–280 g**;
- **8 painéis**;
- superfície dimpled. [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)

Aqui também há uma distinção importante: **260–280 g nesse artigo é faixa descritiva/regulamentar**, não resultado de balança com incerteza.

---

# 3. Molten V5M5000

É a ficha atual mais limpa entre as três.

No **Molten Catalogue 2026, p. 26**, a ficha do V5M5000 informa diretamente:

|Item|Molten|
|---|---|
|Modelo|V5M5000 Size 5|
|Cover|**FLISTATEC Microfibre Synthetic Leather**|
|Build|**18-Panel Thermo-Welded**|
|Bladder|**Nylon-Wound Butyl**|
|Uso|Indoor|

A mesma página explica que o FLISTATEC controla perturbações do ar por um **raised honeycomb design**. [Molten](https://molten.playwiththebest.com/media/wysiwyg/pdfs/molten_catalogue_2026.pdf?utm_source=chatgpt.com)

Um catálogo Molten USA anterior caracteriza a V5M5000 como:

- FIVB Approved;
- “official size and weight”;
- premium microfiber composite cover;
- nylon wound.

Localização: **Molten Digital Catalogue 2020, pp. 8–9**. [Molten USA](https://moltenusa.com/product_images/uploaded_images/2020-Molten-DigitalCatalogue.pdf?utm_source=chatgpt.com)

### Medição experimental

Hong et al. utilizam explicitamente uma **V5M5000 Molten**:

- D experimental adotado: **0,200 m**;
- pressão: **0,3 kgf/cm²**;
- massa do conjunto de espécimes: **0,269 ± 0,002 kg**;
- 18 painéis segundo a caracterização do artigo;
- duas orientações de painel na Fig. 2(e,f). [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)

O estudo de 2019 descreve a V5M5000 como possuindo **hexagon-patterned surface**. Curiosamente, ali aparece a expressão “six-panel” para a Molten. [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)

Isso conflita com:

- a ficha Molten atual: **18-panel thermo-welded**;
- Hong et al. 2020: **18 panels**.

Por isso, eu classificaria o “six-panel” do artigo de 2019 como **descrição problemática ou uma convenção diferente de agrupamento visual**, e não usaria esse número contra a especificação direta do fabricante.

---

# Camadas, espessuras e distribuição radial: o que de fato sabemos

Esta é a parte em que as fontes ficam muito incompletas:

|Parâmetro interno|V200W|MVA200|V5M5000|
|---|---|---|---|
|Material da cobertura|Sim|Sim|Sim|
|Camada de borracha identificada|Sim, qualitativamente|**Sim**|não detalhada na ficha atual|
|Enrolamento/carcase de nylon|Sim|**Sim**|**Sim**|
|Câmara de butil|Sim|**Sim**|**Sim**|
|Espessura da cobertura|**não localizada**|**não localizada**|**não localizada**|
|Espessura da borracha|não localizada|não localizada|não localizada|
|Espessura do winding|não localizada|não localizada|não localizada|
|Espessura do bladder|não localizada|não localizada|não localizada|
|Densidade de cada camada|não localizada|não localizada|não localizada|
|Massa de cada camada|não localizada|não localizada|não localizada|
|Raio médio de cada camada|não localizado|não localizado|não localizado|
|Massa da válvula|não localizada|não localizada|não localizada|

Logo, não há uma distribuição radial documentada do tipo

\[ \{m_i,r_{i,\mathrm{in}},r_{i,\mathrm{out}},\rho_i\} \]

para qualquer uma das três bolas nas fontes que encontrei.

---

# Momento de inércia

## Medido

Para:

- **Mikasa V200W**
- **Mikasa MVA200**
- **Molten V5M5000**

não localizei estudo que publique diretamente um momento de inércia medido por pêndulo torsional, bifilar, trifilar ou outro método.

## Calculável a partir dos dados publicados?

**Não de forma específica ao modelo.**

Massa total e raio externo não bastam. É possível criar limites/modelos idealizados, mas isso seria uma **hipótese física**, não uma propriedade publicada.

Por exemplo, usando apenas \(m=0,269\) kg e \(R=0,100\) m do experimento de Hong:

### Casca esférica fina ideal

\[ I_{\rm shell}=\frac{2}{3}MR^2 \]

resultaria em aproximadamente

\[ I_{\rm shell}\approx1,79\times10^{-3}\ {\rm kg\,m^2} \]

Isso significaria assumir praticamente toda a massa na periferia a \(R=0,10\) m.

### Esfera maciça homogênea

\[ I_{\rm solid}=\frac{2}{5}MR^2 \]

daria:

\[ I_{\rm solid}\approx1,08\times10^{-3}\ {\rm kg\,m^2}. \]

Nenhum dos dois valores é uma **medição da V200W, MVA200 ou V5M5000**.

Na realidade, uma bola de vôlei deve ficar muito mais próxima conceitualmente de uma casca do que de uma esfera maciça, mas a presença de bladder, winding, adesivos, válvula e cobertura desloca a massa radialmente. Sem massas e espessuras internas, não dá para quantificar o erro.

---

## Resumo de rastreabilidade

|Dado|Fonte mais forte|Localização|
|---|---|---|
|FIVB 65–67 cm; 260–280 g; pressão|FIVB Official Rules 2025–2028|**Regra 3.1, p. 16 impressa / p. 17 física do PDF** [FIVB](https://www.fivb.com/wp-content/uploads/2025/01/FIVB-Volleyball_Rules2025_2028-EN-v05.pdf)|
|FIVB 270±10 g, 66±1 cm, 8–18 painéis, PU/nonwoven|FIVB Testing Protocol – Balls Indoor|**p. 13** [FIVB](https://www.fivb.com/wp-content/uploads/2024/05/Homologation-Regulations-Testing-protocol-Balls-indoor.pdf)|
|V200W: 18 painéis / Double Dimple / microfibra+PU|Mikasa|página de produto, seção principal do V200W [MikasaSport.EU](https://mikasasport.eu/en_US/c/Balls/54/1/full?utm_source=chatgpt.com)|
|V200W medida experimentalmente|Hong et al. 2020|**§2 Methods, Wind Tunnel Experiment; Fig. 2a–b** [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)|
|MVA200: 8 painéis / microfibra / rubber / nylon / butyl|Mikasa USA Catalog 2018|**p. 9, “CONSTRUCTION”** [Mikasa Sports](https://mikasasports.com/wp-content/uploads/2018/01/2018_MikasaUSA_Catalog_4Web.pdf?utm_source=chatgpt.com)|
|MVA200: 65–67 cm / 260–280 g|Mikasa Germany Catalog 2016|**p. 21** [MIKASA Deutschland](https://www.mikasa.de/files/mikasa/media/Mikasa-Katalog_2016_web.pdf?utm_source=chatgpt.com)|
|MVA200CEV experimento|Surface Patterns…, 2019|**§2 Experiments** [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)|
|V5M5000 construção atual|Molten Catalogue 2026|**p. 26** [Molten](https://molten.playwiththebest.com/media/wysiwyg/pdfs/molten_catalogue_2026.pdf?utm_source=chatgpt.com)|
|V5M5000 experimento|Hong et al. 2020|**§2 Methods; Fig. 2e–f** [MDPI](https://www.mdpi.com/2076-3417/10/9/3256?utm_source=chatgpt.com)|
|V5M5000 superfície hexagonal|Surface Patterns…, 2019|**§2 Experiments / Fig. 2** [MDPI](https://www.mdpi.com/2076-3417/9/19/4007?utm_source=chatgpt.com)|

A conclusão física mais importante é: **massa total, raio externo e descrição qualitativa das camadas existem; distribuição radial quantitativa e \(I\) específico não**. Portanto, hoje dá para construir um modelo de dinâmica translacional e aerodinâmica razoavelmente rastreável dessas bolas, mas um modelo rotacional de alta fidelidade ainda exige **medição própria de inércia ou desmontagem/CT para determinar as camadas**.