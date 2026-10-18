> [!NOTE]
> Por cada modelo de golfe, faça ficha com massa/diâmetro e limites USGA/R&A; número e dimensões de camadas, materiais, raio/espessura/massa/densidade por camada; número, perfil e dimensões de covinhas; inércia medida ou derivável dos dados publicados. Marque cada campo como regulamentar, fabricante, medido, derivado ou calibrado em modelo FE. Não trate um padrão de covinhas como universal.

baixo eu deixei **cada modelo/geração de golfe que conseguimos identificar nas fontes**, com os campos marcados por origem. Onde o dado não existe publicamente, deixei explícito em vez de completar por patente genérica ou por hipótese.

**Legenda:** **[R]** regulamentar USGA/R&A; **[F]** fabricante; **[M]** medição independente; **[D]** derivado diretamente de dimensões publicadas, sem introduzir propriedade material nova; **[FE]** parâmetro de modelo numérico/calibrado; **N/P** = não publicado.

Antes das fichas, o limite comum é: massa máxima **45,93 g (1,620 oz)** e diâmetro mínimo **42,67 mm (1,680")**. Não existe massa mínima nem diâmetro máximo nas Equipment Rules. No protocolo de peso/tamanho, usam-se 24 bolas; cada massa é comparada a 45,93 g e o tamanho é verificado com anel de 1,6800". [USGA](https://www.usga.org/content/dam/usga/pdf/Equipment/TPX3008-GolfBallWeightSizeTestProtocol.pdf?utm_source=chatgpt.com)

---

## 1. Bridgestone **USGA/R&A Calibration**

Essa é a ficha mais completa e mais segura geometricamente, porque é uma bola física de referência usada pela própria USGA/R&A, não uma bola comercial inferida.

|Campo|Valor|Classe|
|---|---|---|
|construção|2 peças|**[R/calibração]**|
|fabricante|Bridgestone|**[R/calibração]**|
|modelo|USGA/R&A Calibration|**[R/calibração]**|
|massa|**45,2 g**|**[R/calibração]**|
|diâmetro|**42,72 mm**|**[R/calibração]**|
|raio externo nominal|**21,36 mm**|**[D]**|
|núcleo|polybutadiene|**[R/calibração]**|
|diâmetro do núcleo|**38,5 mm**|**[R/calibração]**|
|raio do núcleo|**19,25 mm**|**[D]**|
|capa|Surlyn|**[R/calibração]**|
|dureza da capa|60 Shore D|**[R/calibração]**|
|espessura da capa|**2,1 mm**|**[R/calibração]**|
|massa do núcleo|N/P|—|
|massa da capa|N/P|—|
|densidade do núcleo|N/P|—|
|densidade da capa|N/P|—|
|covinhas|**432**|**[R/calibração]**|
|padrão|**quasi-icosahedron**|**[R/calibração]**|
|diâmetro individual das covinhas|N/P|—|
|profundidade individual|N/P|—|
|perfil radial individual|N/P|—|
|MOI da bola|N/P / não derivável unicamente|—|

A ficha oficial do protocolo ODS rev. 3.0 identifica explicitamente polybutadiene no núcleo, Surlyn na capa, 38,5 mm para o núcleo, 2,1 mm para a capa e o padrão “Quasi-Icosahedron 432”. [Randa Assets](https://assets.randa.org/c42c7bf4-dca7-00ea-4f2e-373223f80f76/0ebf4215-9436-4c53-9ddd-ce864e96e6b7/Overall%20Distance%20and%20Symmetry%20Test%20Protocol.pdf?utm_source=chatgpt.com) O protocolo mais antigo mostra os mesmos valores geométricos no Appendix A. [JGA](https://www.jga.or.jp/jga/html/rules/image/info1_ods_protocolphase_ii_en.pdf)

A revisão 4.0, vigente a partir da lista de bolas de dezembro de 2025, continua usando a **Bridgestone USGA/R&A Calibration** como control ball, mas muda a forma de determinar a velocidade-alvo do mechanical golfer a partir do COR e do tempo de contato. [USGA](https://www.usga.org/content/dam/usga/pdf/2025/equipment-standards/Overall-Distance-and-Symmetry-Test-Protocol-4.0-TPX.pdf?utm_source=chatgpt.com)

### Distribuição radial

Pelos valores publicados:

- núcleo: \(r=0\rightarrow19,25\) mm **[D]**
- capa: \(r=19,25\rightarrow21,35\text{–}21,36\) mm **[D]**

A diferença de ~0,01 mm vem apenas do arredondamento entre diâmetro total e espessura nominal.

### Momento de inércia

Apesar de termos massa total e raios das duas regiões, **não temos a massa ou densidade de núcleo e capa separadamente**.

Então não é possível calcular rigorosamente

\[ I= \frac{8\pi}{15} \left[ \rho_c r_c^5+ \rho_{\rm capa}(R^5-r_c^5) \right] \]

sem introduzir densidades externas.

O protocolo antigo traz números de MOI próximos da tabela, mas eles pertencem ao **test head**, não à bola. É importante não transplantá-los para a Calibration Ball. [JGA](https://www.jga.or.jp/jga/html/rules/image/info1_ods_protocolphase_ii_en.pdf?utm_source=chatgpt.com)

---

# 2. Callaway **Chrome Soft X 2021**

Aqui temos a melhor ficha radial de uma bola comercial que encontrei.

|Campo|Valor|Classe|
|---|---|---|
|construção|**4 peças**|**[F]**|
|massa|N/P|—|
|diâmetro comercial declarado|N/P|—|
|core total, diâmetro|**1,470" = 37,338 mm**|**[F]**|
|raio do core|**18,669 mm**|**[D]**|
|manta 1|**0,044" = 1,1176 mm**|**[F]**|
|manta 2|**0,037" = 0,9398 mm**|**[F]**|
|capa|**0,025" = 0,635 mm**|**[F]**|
|material do core|Large SoftFast Core|**[F]**|
|mantas|proprietary / ionomer|**[F]**|
|capa|soft urethane|**[F]**|
|massa por camada|N/P|—|
|densidade por camada|N/P|—|
|covinhas/geometrias|**332**|**[F]**|
|padrão|**HEX**|**[F]**|
|cobertura superficial|**100%** declarada|**[F]**|
|diâmetro/profundidade das covinhas|N/P para esse produto|—|
|MOI|não publicado/não derivável|—|

A tabela do catálogo corporativo Callaway fornece diretamente todos esses valores. [GolfSucht](https://www.golfsucht-online.de/WebRoot/Store14/Shops/62254242/MediaGallery/Callaway2021/CallawayKatalog2021.pdf?utm_source=chatgpt.com)

### Reconstrução radial

A partir exclusivamente das dimensões do fabricante:

\[ r_\text{core}=18,669\text{ mm} \]

Espessuras sucessivas publicadas:

\[ t_{m1}=1,1176\text{ mm} \]\[ t_{m2}=0,9398\text{ mm} \]\[ t_c=0,635\text{ mm} \]

Somando:

\[ R=18,669+1,1176+0,9398+0,635 =21,3614\text{ mm} \]

portanto:

\[ D\simeq42,7228\text{ mm}. \]

Isso é **[D]**, não diâmetro explicitamente declarado na ficha.

É um resultado interessante porque cai praticamente sobre o tamanho típico das bolas Tour e fica acima do mínimo regulamentar de 42,67 mm.

### Limitação importante

A tabela fornece os dois valores de manta como `0.044/0.037"`, mas não dá, no cabeçalho recuperado, uma descrição inequívoca de qual é inner mantle e qual é outer mantle.

Então não vou declarar como fato que:

- manta interna = 0,044";
- manta externa = 0,037";

embora essa seja uma leitura possível.

O que é seguro é:

> existem duas mantas publicadas com espessuras 1,1176 e 0,9398 mm.

Sem densidades e sem massa por camada, **MOI real não é derivável**.

---

# 3. Titleist **Pro V1 2017**

|Campo|Valor|Classe|
|---|---|---|
|construção|**3 peças**|**[F]**|
|massa|N/P na ficha|—|
|diâmetro|N/P na ficha|—|
|núcleo|Next Generation 2.0 ZG Process Core|**[F]**|
|casing|ionomeric casing layer|**[F]**|
|capa|soft Urethane Elastomer|**[F]**|
|raios/espessuras|N/P|—|
|massa/densidade por camada|N/P|—|
|covinhas|**352**|**[F]**|
|padrão|**spherically tiled tetrahedral**|**[F]**|
|diâmetros das covinhas|N/P|—|
|profundidades|N/P|—|
|MOI|N/P / não derivável|—|

A Titleist chama explicitamente a Pro V1 2017 de tecnologia **three-piece, multi-component** e informa core ZG, casing ionomérico, capa de urethane elastomer e **352 covinhas tetraédricas esfericamente ladrilhadas**. [Titleist](https://www.titleist.com/teamtitleist/b/tourblog/posts/titleist-introduces-the-new-2017-pro-v1-and-pro-v1x-golf-balls?utm_source=chatgpt.com)

Não encontrei, para essa geração comercial específica, uma ficha Titleist com:

- Ø do núcleo;
- espessura do casing;
- espessura da capa;
- densidades.

Logo não há base para calcular a distribuição radial de massa.

---

# 4. Titleist **Pro V1x 2017**

|Campo|Valor|Classe|
|---|---|---|
|construção|**4 peças**|**[F]**|
|massa|N/P|—|
|diâmetro|N/P|—|
|core|ZG Process **dual core**|**[F]**|
|casing|ionomeric|**[F]**|
|capa|soft Urethane Elastomer|**[F]**|
|raios/espessuras|N/P|—|
|massa/densidade por camada|N/P|—|
|covinhas|**328**|**[F]**|
|padrão|spherically tiled tetrahedral|**[F]**|
|diâmetro/profundidade das covinhas|N/P|—|
|MOI|N/P|—|

A identificação vem da mesma ficha Titleist 2017. [Titleist](https://www.titleist.com/teamtitleist/b/tourblog/posts/titleist-introduces-the-new-2017-pro-v1-and-pro-v1x-golf-balls?utm_source=chatgpt.com)

Aqui é especialmente importante não usar a arquitetura radial da Pro V1 como substituta: a **Pro V1x tem dual core e quatro peças**, enquanto a Pro V1 é três peças.

---

# 5. Titleist **Pro V1 2023**

A geração 2023 tem uma mistura útil de fabricante + laboratório independente.

## Estrutura

|Campo|Valor|Classe|
|---|---|---|
|construção|**3 peças**|**[M/F]**|
|core|high-gradient core|**[F]**|
|casing|speed-amplifying high-flex casing|**[F]**|
|capa|cast thermoset urethane|**[F]**|
|espessuras|N/P|—|
|densidades|N/P|—|
|massas por camada|N/P|—|
|covinhas|**388**|**[F/M]**|
|padrão|spherically tiled tetrahedral|**[F]**|
|dimensões das covinhas|N/P|—|

A Titleist informa o high-gradient core, casing de alto módulo/flexibilidade e a capa de uretano termofixo fundido. Também fixa o padrão em **388 covinhas tetraédricas**. [Mediacenter Titleist](https://mediacenter.titleist.com/en-US/221575-titleist-introduces-new-pro-v1-and-pro-v1x-golf-balls/?utm_source=chatgpt.com)

O Ball Lab independente confirma que a amostra de 2023 era uma **3-piece ball with a 388-dimple urethane cover**. [MyGolfSpy](https://mygolfspy.com/labs/ball-lab-titleist-pro-v1-2023-review/?utm_source=chatgpt.com)

## Massa e diâmetro

O artigo público do Ball Lab 2023 afirma que todas as bolas:

- atenderam à regra USGA de massa;
- atenderam ao critério de roundness da própria MyGolfSpy;

mas a página textual recuperada não expõe um único valor médio numérico de massa e diâmetro como faz nos relatórios 2025. [MyGolfSpy](https://mygolfspy.com/labs/ball-lab-titleist-pro-v1-2023-review/?utm_source=chatgpt.com)

Portanto:

- massa média 2023: **não vou inventar**
- diâmetro médio 2023: **não vou inferir do limite USGA**

## Covinhas

A Titleist também diz que, durante o desenvolvimento, alterou profundidades, diâmetros, formas e coverage de dezenas de versões antes de fechar a geometria final, mas **não publica essas dimensões numéricas** da bola comercial. [Mediacenter Titleist](https://mediacenter.titleist.com/en-GB/195908-titleist-introduces-new-pro-v1-and-pro-v1x-golf-balls-longer-distance-more-greenside-spin-softer-feel/?utm_source=chatgpt.com)

Logo:

> `388` não significa que as 388 cavidades tenham um único diâmetro ou uma profundidade universal.

---

# 6. Titleist **Pro V1x 2023**

Essa geração oferece um dado radial raro.

|Campo|Valor|Classe|
|---|---|---|
|construção|4 peças|**[F]**|
|núcleo|high-gradient **dual core**|**[F]**|
|Ø do centro interno|**1,13" = 28,702 mm**|**[F]**|
|raio do centro interno|**14,351 mm**|**[D]**|
|casing|speed-amplifying high-flex casing|**[F]**|
|capa|cast thermoset urethane|**[F]**|
|demais espessuras|N/P|—|
|massas/densidades|N/P|—|
|covinhas|**348**|**[F]**|
|padrão|spherically tiled tetrahedral|**[F]**|
|dimensões das covinhas|N/P|—|
|MOI|não derivável|—|

A Titleist afirma que o centro interno do dual core passou de **1,00" para 1,13"**, correspondendo a aumento de 44% no volume do centro. [Mediacenter Titleist](https://mediacenter.titleist.com/en-US/221575-titleist-introduces-new-pro-v1-and-pro-v1x-golf-balls/?utm_source=chatgpt.com)

Isso fornece uma fronteira radial real:

\[ r_\text{inner core}=14,351\text{ mm}. \]

Mas não temos:

- raio externo do segundo core;
- casing thickness;
- cover thickness;
- massas/densidades.

Logo não fecha o problema de inércia.

---

# 7. Titleist **Pro V1 2025**

Aqui a medição independente é bem mais quantitativa.

|Campo|Valor|Classe|
|---|---|---|
|construção|**3 peças urethane**|**[M]**|
|massa média|**1,6091 oz ≈ 45,62 g**|**[M]**|
|amostra|**36 bolas**|**[M]**|
|diâmetro médio|**1,6805" ≈ 42,6847 mm**|**[M]**|
|core|faster high-gradient core|**[F]**|
|casing|speed-amplifying high-flex|**[F]**|
|capa|soft cast Urethane Elastomer|**[F]**|
|espessuras/densidades|N/P|—|
|covinhas|**388**|**[F]**|
|padrão|spherically tiled tetrahedral|**[F]**|
|MOI|não publicado/não derivável|—|

O Ball Lab 2025 informa explicitamente 36 bolas, massa média **1,6091 oz** e diâmetro médio **1,6805"**. [MyGolfSpy](https://mygolfspy.com/labs/titleist-pro-v1-ball-lab/?utm_source=chatgpt.com)

Convertendo:

\[ 1.6091\,oz\times28.3495 \approx45.62\,g \]

e

\[ 1.6805"\times25.4 \approx42.685\,mm. \]

Essas conversões são **[D]** de medições independentes.

A Titleist confirma para o modelo 2025 o core mais rápido de gradiente elevado, casing de alto flex e capa soft cast Urethane Elastomer, com **388 tetrahedral dimples**. [Mediacenter Titleist](https://mediacenter.titleist.com/en-US/245600-titleist-introduces-new-pro-v1-and-pro-v1x-golf-balls/?utm_source=chatgpt.com)

### Comparação com regra

- limite de massa: 45,93 g **[R]**
- medido: ~45,62 g **[M/D]**
- mínimo de diâmetro: 42,67 mm **[R]**
- medido: ~42,685 mm **[M/D]**

Portanto a média está, como esperado, bem próxima dos limites competitivos.

---

# 8. Titleist **Pro V1x 2025**

Essa é uma das melhores fichas dimensionais independentes.

|Campo|Valor|Classe|
|---|---|---|
|construção|4 peças urethane|**[M/F]**|
|massa média|**1,6087 oz ≈ 45,61 g**|**[M]**|
|faixa de massa|**1,6028–1,6136 oz**|**[M]**|
|desvio-padrão|0,0025 oz|**[M]**|
|amostra|**36 bolas**|**[M]**|
|diâmetro médio|**1,6818" ≈ 42,718 mm**|**[M]**|
|roundness deviation|**0,0004" ≈ 0,0102 mm**|**[M]**|
|core|faster high-gradient dual core|**[F]**|
|casing|speed-amplifying high-flex|**[F]**|
|capa|soft cast Urethane Elastomer|**[F]**|
|covinhas|**348**|**[F]**|
|padrão|spherically tiled tetrahedral|**[F]**|
|raios internos|N/P para 2025|—|
|massa/densidade por camada|N/P|—|
|MOI|não derivável|—|

Os valores medidos são do Ball Lab 2025. [MyGolfSpy](https://mygolfspy.com/labs/titleist-pro-v1x-2025-ball-lab/?utm_source=chatgpt.com)

A Titleist confirma para a geração 2025:

- high-gradient dual core;
- high-flex casing;
- soft cast Urethane Elastomer;
- **348 tetrahedral dimples**. [Mediacenter Titleist](https://mediacenter.titleist.com/en-US/245600-titleist-introduces-new-pro-v1-and-pro-v1x-golf-balls/?utm_source=chatgpt.com)

Importante: eu **não carregaria automaticamente o inner core de 1,13" da Pro V1x 2023 para a 2025**. É outra geração e a ficha 2025 que encontrei não declara aquela dimensão.

---

# 9. TaylorMade **TP5 2021**

|Campo|Valor|Classe|
|---|---|---|
|construção|**5 layers**|**[F]**|
|massa|N/P|—|
|diâmetro|N/P|—|
|core|enlarged/reactive Tri-Fast Core|**[F]**|
|sistema interno|Speed Layer System / HFM|**[F]**|
|capa|cast urethane|**[F]**|
|raios/espessuras|N/P|—|
|massas/densidades|N/P|—|
|covinhas|**322**|**[F]**|
|padrão|Seamless Tour Flight Dimple|**[F]**|
|descrição de perfil|shallow overall dimple + steeper walls|**[F]**|
|profundidade numérica|N/P|—|
|ângulo numérico da parede|N/P|—|
|diâmetros das covinhas|N/P|—|
|MOI|N/P|—|

A ficha TaylorMade 2021 identifica 5 camadas, cast urethane e Tour Flight Dimple Pattern. [TaylorMade Golf](https://www.taylormadegolf.com/on/demandware.static/-/Sites-TMaG-Library/en_US/v1770354544444/docs/productspecs/2021/2021_TP5x_SellSheet.pdf?utm_source=chatgpt.com)

A própria TaylorMade informa **322 covinhas** e descreve o perfil qualitativamente:

- cavidades mais rasas para reduzir drag na subida;
- paredes mais íngremes para preservar lift na descida. [TaylorMade Golf](https://www.taylormadegolf.com/clubhouse/172077-dimple-deep-dive-the-testing-development-of-the-all-new-tour-flight-dimple-pattern.html?lang=en_US&utm_source=chatgpt.com)

Isso é justamente um exemplo de por que não devemos reduzir “geometria da covinha” a apenas uma contagem.

Não encontrei valores públicos da TaylorMade para:

- profundidade em mm;
- diâmetro das famílias de covinhas;
- edge angle;
- volume de cada família.

---

# 10. TaylorMade **TP5 2024**

É importante separar essa geração da 2021.

|Campo|Valor|Classe|
|---|---|---|
|construção|**5-layer Progressive Speed Construction**|**[F]**|
|core|**Speed Wrapped Core**|**[F]**|
|capa|soft cast urethane|**[F]**|
|padrão|Seamless Tour Flight Dimple|**[F]**|
|número de covinhas|não aparece numericamente na ficha 2024 recuperada|—|
|raios/espessuras|N/P|—|
|massa/densidade por camada|N/P|—|
|MOI|N/P|—|

A ficha específica da **2024 TP5** identifica o novo Speed Wrapped Core e a construção 5-layer. [TaylorMade Golf](https://www.taylormadegolf.com/2024-TP5-Golf-Balls/N7663901.html?lang=default&utm_source=chatgpt.com)

A página atual associa a família TP5 ao Seamless Tour Flight Dimple, mas como a página 2024 recuperada não dá explicitamente `322`, eu prefiro não propagar automaticamente a contagem da 2021 para toda geração subsequente sem uma identificação explícita. [TaylorMade Golf](https://www.taylormadegolf.com/TP5-Golf-Balls/DW-TA541.html?_kx=VUw_K-U5apMsV47cT-K2IzQH9WM-eK-pqcn4EE93i5LpChRpVbcbRUnLtiKE-VR3.WAfYzm&bvstate=pg%3A14%2Fct%3Ar&bxid=01F3B6DKF8G77DV866NFWW339S&dwvar_DW-TA541_color=N76639&lang=en_US&utm_source=chatgpt.com)

Isso segue exatamente sua regra de **não tratar padrão de covinhas como universal**.

---

# 11. Modelo FE baseado na **Bridgestone USGA/R&A Calibration**

## Liu, Quinn & Bergström — Abaqus/Explicit

Essa ficha tem que ficar separada da bola física.

|Campo|Valor|Classe|
|---|---|---|
|base geométrica|Bridgestone USGA/R&A Calibration|**[FE]**|
|construção|2 peças|**[FE/base calibrada]**|
|diâmetro|**42,72 mm**|**[FE, copiado da calibration ball]**|
|núcleo Ø|**38,5 mm**|**[FE]**|
|capa|**2,1 mm**|**[FE]**|
|padrão superficial|geodesic icosahedral|**[FE]**|
|número de elementos da capa|159.139 tetrahedra|**[FE]**|
|núcleo|27.269 brick/wedge elements|**[FE]**|
|material da capa|hyperelastic genérico da literatura|**[FE]**|
|núcleo|PNM calibrado com dados de alta taxa|**[FE calibrado]**|
|massa/densidade por camada|não publicadas na ficha recuperada|—|
|MOI|não tabulado e não derivável|—|

O artigo declara explicitamente que sua geometria é baseada na bola de calibração Bridgestone, com 42,72/38,5/2,1 mm. [imechanica.egr.uh.edu](https://imechanica.egr.uh.edu/sites/default/files/Liu_Veryst_final_2232012.pdf)

Mas há uma distinção crítica: para a capa eles usam um **hyperelastic model with generic properties from the literature**, enquanto o material do núcleo é calibrado usando dados experimentais de alta taxa de deformação. [imechanica.egr.uh.edu](https://imechanica.egr.uh.edu/sites/default/files/Liu_Veryst_final_2232012.pdf)

Então:

> geometria = baseada na bola física;

mas

> parâmetros constitutivos FE ≠ propriedades industriais certificadas da bola Bridgestone.

---

# 12. Modelo FE **COMSOL – Impact Analysis of a Golf Ball**

Esse modelo não corresponde a um modelo comercial identificado. É ótimo como caso onde conseguimos reconstruir quase toda a massa radial do **modelo numérico**.

|Campo|Valor|Classe|
|---|---|---|
|construção|3 peças|**[FE]**|
|diâmetro|**42,67 mm**|**[FE]**, escolhido igual ao mínimo regulamentar|
|raio total|21,335 mm|**[D/FE]**|
|inner core Ø|**34,67 mm**|**[FE]**|
|inner-core radius|**17,335 mm**|**[D/FE]**|
|mantle thickness|**3,0 mm**|**[FE]**|
|raio após mantle|**20,335 mm**|**[D/FE]**|
|cover thickness|**1,0 mm**|**[FE]**|
|densidade inner core|**1145 kg/m³**|**[FE calibrado/estimado]**|
|densidade mantle|**1145 kg/m³**|**[FE calibrado/estimado]**|
|densidade cover|**1145 kg/m³**|**[FE calibrado/estimado]**|
|massa total-alvo|**45,93 g**|**[FE]**|
|covinhas|**362**|**[FE]**|
|perfil/dimensões das covinhas|não tabulados no documento|—|

O próprio COMSOL deixa claro que as propriedades são **“realistic estimates”** e que a densidade foi escolhida para fazer a massa chegar a 45,93 g, não porque 1145 kg/m³ tenha sido medido em uma bola comercial. [Comsol](https://cds.comsol.com/model/download/944061/models.nsm.golf_ball_impact.pdf?__gda__=1753911233_23714d467f830599e406d41aed8cf5da&fileExt=.pdf)

## Massas radiais deriváveis

Ignorando inicialmente o material removido pelas covinhas e usando as geometrias esféricas das duas regiões internas:

### Inner core

\[ r_0=17,335\text{ mm} \]

com

\[ \rho=1145\text{ kg/m}^3 \]

resulta em aproximadamente

\[ m_\text{core}=24,98\text{ g} \]

**[D de parâmetros FE]**.

### Mantle

\[ 17,335<r<20,335\text{ mm} \]

resulta em

\[ m_\text{mantle}\approx15,35\text{ g} \]

**[D/FE]**.

A soma dá aproximadamente:

\[ 40,33\text{ g}. \]

Como a massa total imposta pelo modelo é 45,93 g, sobra aproximadamente:

\[ m_\text{cover+dimpled geometry}\approx5,60\text{ g}. \]

Isso é uma **derivação válida dentro do modelo COMSOL**, porque estamos usando:

- a massa total publicada;
- os dois volumes interiores;
- a densidade publicada.

Mas não significa que uma bola física tenha essas massas.

## MOI

Para as regiões perfeitamente esféricas internas, dá para derivar:

\[ I_\text{inner core}\approx 3,00\times10^{-6}\ \text{kg m}^2 \]

e

\[ I_\text{mantle}\approx 3,67\times10^{-6}\ \text{kg m}^2. \]

Já o MOI exato da capa **não fecha a partir dos dados textuais publicados**, porque as 362 cavidades removem material em posições e perfis específicos e o documento não fornece as dimensões completas dessas depressões.

Se fingíssemos uma capa esférica lisa, obteríamos um número, mas isso já seria uma geometria diferente da FE publicada. Portanto não classifico esse resultado como MOI da bola COMSOL.

---

# Comparação condensada

|Modelo|Peças|Massa disponível|Geometria radial suficiente?|Covinhas|Dimensões individuais das covinhas|MOI exato derivável?|
|---|---|---|---|---|---|---|
|Bridgestone USGA/R&A Calibration|2|45,2 g [R]|**sim, raios; não massas/densidades**|432|não|**não**|
|Callaway Chrome Soft X 2021|4|não|**sim, espessuras**|332|não|**não**|
|Titleist Pro V1 2017|3|não|não|352|não|não|
|Titleist Pro V1x 2017|4|não|não|328|não|não|
|Titleist Pro V1 2023|3|conformidade apenas|não|388|não|não|
|Titleist Pro V1x 2023|4|não|inner-core Ø apenas|348|não|não|
|Titleist Pro V1 2025|3|**45,62 g med.**|não|388|não|não|
|Titleist Pro V1x 2025|4|**45,61 g med.**|não|348|não|não|
|TaylorMade TP5 2021|5|não|não|322|perfil qualitativo|não|
|TaylorMade TP5 2024|5|não|não|não fixei|não|não|
|Liu et al. Calibration FE|2|não suficiente|sim|padrão icosaédrico|não|não|
|COMSOL FE|3|45,93 g [FE]|**sim**|362|não|**parcial apenas**|

## O ponto principal sobre a inércia

Mesmo para uma bola na qual temos \(M\) e \(D\), não é correto automaticamente usar

\[ I=\frac25MR^2 \]

como “momento de inércia da bola comercial”.

Essa fórmula exige distribuição volumétrica uniforme de massa. Uma Pro V1x, Chrome Soft X ou TP5 deliberadamente usa materiais e rigidezes diferentes em regiões radiais distintas; fabricantes inclusive exploram redistribuição de massa para alterar MOI. A Bridgestone, por exemplo, descreve tecnologia de mantle mais densa e “higher MOI” por deslocamento de massa para fora, sem publicar o valor absoluto. [Bridgestone Golf](https://www.bridgestonegolf.com/en-us/technology?utm_source=chatgpt.com)

Então, na base que você está montando, eu guardaria **três campos separados**:

- `I_measured`
- `I_radial_exact`
- `I_uniform_sphere_reference`

e **nunca colocaria o terceiro como se fosse o primeiro**.

**Dica:** a próxima busca mais valiosa seria sair das fichas comerciais e atacar especificamente **patentes vinculadas por número à Pro V1/Pro V1x 2023/2025, Chrome Soft X e TP5**, procurando exemplos cuja combinação de `core diameter + layer thickness + specific gravity` feche exatamente no modelo comercial. Só depois dessa correspondência dá para calcular massas por casca e \(I\) sem misturar uma realização patenteada possível com a bola que foi realmente vendida.