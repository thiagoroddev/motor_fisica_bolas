# Levantamento — bolas de boliche ten-pin reais

Achei uma base bem boa para esse tipo de bola. O material mais útil vem de três grupos: **regulamentos e ensaios da USBC**, **fichas oficiais dos fabricantes** e **estudos da própria USBC sobre RG, diferencial, dureza e superfície**.

Tem uma diferença importante em relação a futebol, basquete etc.: fabricantes de bolas de boliche publicam muito bem **RG, differential RG, tipo de núcleo, acabamento e coverstock**, mas normalmente **não publicam as densidades das peças internas, dimensões exatas do core, espessura do coverstock ou coordenadas exatas do centro de massa**. Então vou deixar esses campos como não publicados em vez de inventar valores.

## 1. Requisitos atuais da USBC

Usei como referência principal o **USBC Equipment Specifications and Certifications Manual atualizado em março de 2026**. A própria página da USBC aponta esse documento como o manual corrente; a lista de bolas aprovadas estava atualizada em **13 de outubro de 2026**. [Bowl](https://bowl.com/equipment-specifications/manufacturers)

|Propriedade|Requisito USBC|
|---|---|
|Massa máxima|**16,00 lb = 7,257 kg**|
|Massa mínima|nenhuma|
|Diâmetro|**8,500–8,595 in = 215,90–218,31 mm**|
|Fora de circularidade|≤ 0,010 in TIR|
|Dureza, cover não-slow-oil|≥ **73 Shore D**|
|Dureza, slow-oil-absorbing|≥ **78 Shore D** desde 31/12/2025|
|RG, bola ≥13 lb|**2,447–2,813 in**|
|RG médio dentro da classe de massa|**2,460–2,800 in**|
|Differential RG|≤ **0,060 in**|
|Rugosidade `Ra`, bola individual|≤ **65 µin**|
|`Ra` médio da classe|≤ **50 µin**|
|Coeficiente de atrito|≤ 0,320|
|Densidade de qualquer componente|≤ **3,80 g/mL**|
|Top weight, ≥10 lb|≤ 5 oz|

O limite antigo de COR continua impresso como 0,650–0,750, mas a própria USBC diz que essa especificação está **suspensa indefinidamente desde janeiro de 2024**. Portanto eu não usaria esse intervalo como uma restrição ativa do seu motor de física sem uma pesquisa específica posterior sobre impacto. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/26_231-26-march-es-manual.pdf)

Outra informação muito útil para modelar o interior: a USBC exige uma bola sólida, sem líquidos ou vazios internos, e nenhum componente individual — core, coverstock, weight block etc. — pode exceder **3,80 g/mL**. Isso é um limite físico real muito melhor do que tentar copiar densidades de patentes antigas. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/26_231-26-march-es-manual.pdf)

---

# 2. Coverstock: não misturar as três famílias

A USBC separa explicitamente as famílias modernas em **polyester/plastic, urethane e reactive resin**. Reactive resin é essencialmente uma química baseada em urethane modificada para apresentar maior porosidade/absorção de óleo; portanto não convém tratar “urethane” e “reactive” como a mesma superfície no videogame. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

Em ensaios com microscopia confocal, a USBC encontrou, para bolas novas estudadas, `Sa` médio de **44,02 para reactive**, **37,05 para urethane** e **31,96 para polyester**. Isso é **Sa, não Ra**, e são médias por química, não valores de modelos específicos; portanto eu não converteria esses números diretamente em `Ra` no jogo. O resultado é útil principalmente para confirmar a tendência relativa de textura entre as famílias. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf)

---

# 3. Polyester / plastic

## 3.1 900 Global Onyx Polyester — 2024

|Campo|Dados|
|---|---|
|Fabricante/modelo|**900 Global Onyx Polyester**|
|Lançamento|**18/10/2024**|
|Massa da ficha exibida|**16 lb**|
|Coverstock|**Clear Poly**, polyester/plastic|
|Acabamento|**3500 Grit Polished**|
|Dureza publicada|**82–84 Shore D**|
|Construção|**3 Piece**|
|Simetria|simétrica|
|RG publicado|**2,68 in**|
|Differential RG|**0,006 in**|
|Flare|baixo|
|Core/weight block|construção “3 Piece”; geometria dimensional não publicada|
|Densidades|não publicadas|
|CG exato|não publicado|
|Ra medido|não publicado|

Esses números colocam a Onyx exatamente no comportamento esperado de uma spare ball: RG alto, diferencial minúsculo, superfície dura e polida. [Storm Bowling](https://www.stormbowling.com/900-global-onyx-polyester-bowling-ball?utm_source=chatgpt.com)

[Ficha oficial — 900 Global Onyx Polyester](https://www.stormbowling.com/900-global-onyx-polyester-bowling-ball?utm_source=chatgpt.com)

### Interpretação física

O `RG = 2,68"` indica uma distribuição de massa relativamente afastada do eixo em comparação com uma bola de performance de RG baixo. O diferencial de apenas `0,006"` significa que os momentos de inércia dos eixos principais são muito semelhantes. É uma ótima referência para o extremo **“quase isotrópico / pouca precessão e pouco flare”**.

---

## 3.2 Brunswick TZone Berry Blast — 2025

|Campo|Dados|
|---|---|
|Fabricante/modelo|**Brunswick TZone Berry Blast**|
|Lançamento|**12/06/2025**|
|Pesos vendidos|**6, 8–15 lb**|
|Coverstock|**Polyester**|
|Core|**TZone Bullet**|
|Acabamento|**Crown Factory Polish**|
|RG atual|não publicado na ficha atual|
|Differential atual|não publicado|
|Dureza|não publicada|
|Densidades|não publicadas|
|CG/coordenadas internas|não publicados|
|Ra|não publicado|

Um catálogo histórico da Brunswick de 2012 atribui à família **TZone Polyester** `RGmin = 2,696"`, `RGmax = 2,715"` e diferencial `0,019"`. Eu manteria esses valores **somente como dado histórico da família**, e não os copiaria automaticamente para a Berry Blast 2025 sem confirmação da construção atual. [Brunswick Bowling](https://brunswickbowling.com/uploads/downloads/Catalogs/Ball/Brunswick_Ball_Catalog_2012.pdf?utm_source=chatgpt.com)

Essa distinção é importante para o seu projeto: mesmo quando o nome comercial e o core parecem continuar iguais, uma bola moderna não deve herdar silenciosamente densidades/RG de uma geração antiga.

---

# 4. Urethane

## 4.1 Storm Mix Black/Silver — 2015

|Campo|Dados|
|---|---|
|Lançamento|**30/06/2015**|
|Massa da ficha exibida|**16 lb**|
|Coverstock|**U1S Urethane Pearl**|
|Construção|**3 Piece**|
|Core|construção tradicional 3-piece|
|Acabamento|**3500 Grit Polished**|
|Dureza|**82–84 Shore D**|
|Simetria|simétrica|
|RG|**2,68 in**|
|Differential|**0,006 in**|
|Densidades/cotas do core|não publicadas|
|Ra|não publicado|

Curiosamente, a Mix tem praticamente os mesmos números inerciais da Onyx polyester, mas troca a química da casca por urethane. Isso a torna um excelente caso de controle para o seu videogame: você consegue deixar **massa/core praticamente iguais e mudar principalmente o modelo de contato/atrito da superfície**.

---

## 4.2 Storm Pitch Black — 2014

|Campo|Dados|
|---|---|
|Lançamento|**27/05/2014**|
|Massa da ficha usada|**16 lb**|
|Coverstock|**Controll Urethane**|
|Core|**Capacitor Core**|
|Geometria|core simétrico|
|Acabamento|**1000 Grit**|
|Dureza da ficha atual|**74–76 Shore D**|
|RG|**2,56 in**|
|Differential|**0,023 in**|
|Densidades/cotas internas|não publicadas|
|CG exato|não publicado|
|Ra|não publicado|

Aqui já aparece uma urethane de performance: RG cai de 2,68 para 2,56 e o diferencial sobe de 0,006 para 0,023. Portanto não seria correto modelar “urethane” sempre como uma spare ball.

Há ainda uma questão histórica importante: uma Pitch Black antiga pode ter dureza nominal inferior às novas exigências para determinadas classes de slow-oil balls e determinados torneios. A USBC atualmente possui regras específicas para slow-oil equipment e listas próprias de elegibilidade; isso não altera os dados físicos históricos da bola. [Bowl](https://bowl.com/news/usbc-announces-new-national-tournament-rules-regarding-slow-oil-absorbing-high-performance-ball-use?utm_source=chatgpt.com)

---

## 4.3 Brunswick Crown 78U — 2025

Essa é especialmente interessante para o jogo por ser uma urethane moderna projetada já na era da regra 78D.

|Campo|Dados|
|---|---|
|Lançamento|**11/12/2025**|
|Pesos|**12–16 lb**|
|Massa usada aqui|**15 lb**|
|Coverstock|**Urethane Solid 78D**|
|Core|**Tiered Hexagon**|
|Outer core/filler|**DynamiCore**|
|Simetria|geometria de core de performance sem ASY publicado|
|RG, 15 lb|**2,549 in**|
|Differential, 15 lb|**0,046 in**|
|Acabamento|**500 + 1000 Siaair**|
|Dureza declarada|**78D**|
|Densidades|não publicadas|
|Cotas geométricas|não publicadas|
|Ra|não publicado|

A Brunswick informa que o **Tiered Hexagon** foi escolhido para dar à urethane mais diferencial e movimento, e que o DynamiCore funciona como material de outer core. [Brunswick Bowling](https://brunswickbowling.com/products/balls/current/crown-78u)

Essa bola é um ótimo exemplo de por que **coverstock e core precisam ser módulos independentes** no seu futuro motor: apesar do cover ser urethane, o differential `0,046"` já se aproxima bastante de bolas reactive de performance.

---

# 5. Reactive resin

## 5.1 Storm Phaze II — 2016

|Campo|Dados|
|---|---|
|Lançamento|**04/10/2016**|
|Massa da ficha exibida|**16 lb**|
|Coverstock|**TX-16 Solid Reactive**|
|Core|**Velocity Core**|
|Geometria|simétrica|
|RG|**2,48 in**|
|Differential|**0,051 in**|
|Acabamento|**3000 Grit**|
|Dureza|**73–75 Shore D**|
|Densidades internas|não publicadas|
|CG exato|não publicado|
|Ra|não publicado|

Comparada à Onyx/Mix, essa já representa outro extremo: baixo RG e alto differential. Há muito mais anisotropia na distribuição de massa e maior diferença entre os momentos de inércia principais.

---

## 5.2 MOTIV Venom Shock — 2014

|Campo|Dados|
|---|---|
|Lançamento|**28/03/2014**|
|Pesos|**12–16 lb**|
|Massa usada|**15 lb**|
|Coverstock|**Turmoil MFS Solid Reactive**|
|Inner core|**Gear Symmetric**|
|Outer core|**Reverb** indicado na ficha original|
|RG, 15 lb|**2,48 in**|
|Differential, 15 lb|**0,034 in**|
|Acabamento atual|**4000 Grit LSS**|
|Dureza|não publicada|
|Densidades|não publicadas|
|Cotas exatas|não publicadas|
|Ra|não publicado|

É uma referência interessante de **low-RG + differential moderado**, em oposição ao Phaze II, que combina low-RG com differential bem maior.

---

## 5.3 Hammer Black Widow 3.0 — 2024

|Campo|Dados|
|---|---|
|Lançamento|**25/01/2024**|
|Pesos|**12–16 lb**|
|Massa usada|**15 lb**|
|Coverstock|**HK22 – Aggression Solid**|
|Tipo|**Solid Reactive**|
|Core|**Gas Mask**|
|Geometria|assimétrica|
|RG, 15 lb|**2,500 in**|
|Differential|**0,058 in**|
|ASY|**0,016 in**|
|Acabamento|**500 + 1000 + 2000 Siaair**|
|Dureza|não publicada|
|Densidades/cotas|não publicadas|
|Ra|não publicado|

Ela está quase no limite USBC de differential de `0,060"`. Para o motor do jogo, é uma referência excelente para uma bola com **tensor de inércia fortemente anisotrópico**, em vez de aproximá-la por uma esfera homogênea.

---

## 5.4 Brunswick Energize — 2025

|Campo|Dados|
|---|---|
|Lançamento|**23/10/2025**|
|Pesos|**12–16 lb**|
|Massa usada|**15 lb**|
|Coverstock|**HK22C – EVO Hybrid**|
|Tipo|**Hybrid Reactive**|
|Core|**Zone Asymmetric**|
|Outer core|**DynamiCore2**|
|RG, 15 lb|**2,478 in**|
|Differential|**0,048 in**|
|ASY|**0,017 in**|
|Acabamento|**500 + 1000 + 1500 Siaair + Crown Factory Compound**|
|Dureza|não publicada|
|Densidades|não publicadas|
|Cotas geométricas|não publicadas|
|Ra|não publicado|

A Brunswick descreve o HK22 como uma estrutura obtida por **nano-micellular phase separation** e identifica explicitamente o DynamiCore2 como tecnologia de **outer core**. Isso confirma pelo menos três regiões úteis para modelagem conceitual: coverstock, weight block/core e outer core/filler. [Brunswick Bowling](https://brunswickbowling.com/products/balls/current/energize)

---

# 6. Momento de inércia derivado dos RG publicados

Aqui temos uma vantagem enorme: mesmo que o fabricante não publique `I` diretamente, o **radius of gyration existe justamente como uma forma de representar o momento de inércia**.

Por definição:

\[ I=m k^2 \]

onde:

- \(I\) = momento de inércia sobre o eixo;
- \(m\) = massa total da bola;
- \(k\) = radius of gyration daquele eixo.

A USBC explica que o RG indica onde a massa equivalente poderia ser concentrada sem alterar o momento de inércia. Ela também define o differential como a diferença entre os RG dos eixos de baixo e alto RG. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf?utm_source=chatgpt.com)

Para esta tabela usei:

\[ k_{high}\approx k_{low}+Differential \]

e os pesos nominais indicados acima.

|Bola|Massa usada|RG low|RG high derivado|\(I_{low}\)|\(I_{high}\)|
|---|---|---|---|---|---|
|Onyx Polyester|7,2575 kg|2,680"|2,686"|**0,033630 kg·m²**|**0,033780 kg·m²**|
|Storm Mix|7,2575 kg|2,680"|2,686"|**0,033630**|**0,033780**|
|Pitch Black|7,2575 kg|2,560"|2,583"|**0,030685**|**0,031239**|
|Crown 78U|6,8039 kg|2,549"|2,595"|**0,028521**|**0,029560**|
|Phaze II|7,2575 kg|2,480"|2,531"|**0,028798**|**0,029994**|
|Venom Shock|6,8039 kg|2,480"|2,514"|**0,026998**|**0,027743**|
|Black Widow 3.0|6,8039 kg|2,500"|2,558"|**0,027435**|**0,028723**|
|Energize|6,8039 kg|2,478"|2,526"|**0,026954**|**0,028009**|

Esses são **valores derivados**, não medições independentes. Eles são particularmente úteis para videogame porque significam que você nem precisa reproduzir a geometria secreta do core para obter uma primeira aproximação muito boa da dinâmica rotacional: pode construir diretamente um **tensor de inércia equivalente**.

Para bolas assimétricas como Black Widow e Energize, ainda existe um terceiro eixo principal. O `ASY` publicado fornece informação sobre essa assimetria, mas eu não transformei esse número automaticamente em \(I_z\), porque fabricantes e normas precisam ser tratados com cuidado quanto à definição exata usada para intermediate differential.

---

# 7. Centro de massa, pin e posição do core

A USBC fornece uma informação extremamente útil que os catálogos comuns quase nunca explicam:

- o **CG da bola não furada precisa ser marcado**;
- o **pin indica o topo do weight block**;
- uma extremidade do eixo de **baixo RG deve estar dentro de 1" do pin**, salvo exceções de pancake core;
- em uma bola assimétrica, o **PSA corresponde ao eixo de alto RG** e possui regras próprias de marcação. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/26_231-26-march-es-manual.pdf)

Portanto, sabemos a **orientação dos eixos principais em relação às marcações externas**, mas não sabemos publicamente algo como:

```
centerOfMass = (0.8 mm, -1.1 mm, 2.3 mm)
coreCenter   = (...)
coreRadius   = (...)
coreDensity  = (...)
```

para Phaze II, Black Widow, Energize etc.

Eu manteria esses campos como **não determinados** até existir CT scan, patente diretamente vinculada ao modelo, desenho de engenharia ou medição destrutiva do exemplar.

---

# 8. Distribuição de massa: o que realmente podemos inferir

Aqui o RG é mais confiável do que tentar adivinhar densidades.

A própria pesquisa da USBC mostra que aumentar a densidade perto do centro reduz RG e facilita acelerar a rotação, enquanto deslocar massa para longe do eixo aumenta RG. Alterar a geometria do core muda o **differential RG**. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf?utm_source=chatgpt.com)

Então podemos classificar os exemplares pesquisados aproximadamente assim:

|Modelo|Distribuição de massa inferida|
|---|---|
|Onyx / Mix|**RG alto + diff mínimo:** quase isotrópica|
|Pitch Black|RG médio-alto + diff baixo|
|Crown 78U|RG médio + diff relativamente alto|
|Venom Shock|**RG baixo + diff moderado**|
|Phaze II|**RG baixo + diff alto**|
|Energize|RG baixo + diff alto + assimetria|
|Black Widow 3.0|RG baixo + **diff quase máximo** + assimetria|

Isso é uma inferência física derivada dos RG, não um mapa de densidade fornecido pelos fabricantes.

A pesquisa da USBC também encontrou efeito mensurável do RG e especialmente do differential na rotação e no movimento da bola; em um de seus testes, a diferença entre bolas de RG 2,46 e 2,62 correspondeu a cerca de **19 RPM para um jogador típico de 300 RPM**, enquanto differential maior aumentou significativamente o flare e a capacidade de hook. [Bowl.com](https://images.bowl.com/bowl/media/legacy/internap/bowl/equipandspecs/pdfs/TechnologyStudy/FullStudy.pdf?utm_source=chatgpt.com)

---

# 9. Densidade: o que temos e o que não temos

Para **nenhuma dessas bolas modernas selecionadas** encontrei ficha oficial divulgando algo como:

```
coverstock = 1.17 g/cm³
outerCore  = 0.82 g/cm³
weightBlock = 2.74 g/cm³
```

Os fabricantes publicam o comportamento inercial resultante — RG e differential — mas não a receita de densidades.

O dado seguro é o limite USBC:

\[ \rho_{\text{qualquer componente}}\le3,80\;g/cm^3 \] :chatgpt-content-reference{index="23"} Podemos, entretanto, calcular uma **densidade média volumétrica da bola inteira**, que é diferente da densidade das peças. Usando somente massa nominal e o intervalo regulamentar de diâmetro: - bola de **15 lb:** aproximadamente **1,249–1,291 g/cm³**; - bola de **16 lb:** aproximadamente **1,332–1,377 g/cm³**. Isso é derivado e já é bem útil para validar futuramente um modelo multicamada: a soma `cover + filler + core` tem de fechar aproximadamente nesse valor médio. --- # 10. Rugosidade: grit não é Ra Esse ponto merece ficar marcado no seu projeto. `1000 grit`, `2000 Siaair`, `3000 grit`, `4000 LSS`, `Factory Polish` etc. são **processos/estados de acabamento**, não valores diretos de `Ra`. Portanto, algo como: \[ 1000\ grit \Rightarrow Ra = X \]

não deve ser feito sem ensaio específico.

A USBC mede oficialmente `Ra` e limita uma bola individual a **65 µin**, com média da classe de peso até **50 µin**. Em pesquisa separada, ela usou microscopia confocal 3D e `Sa` para comparar quimicamente polyester, urethane e reactive. São métricas diferentes. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/26_231-26-march-es-manual.pdf)

Para o videogame, eu armazenaria portanto os dois conceitos separadamente:

```
surfaceFinish = "1000 Siaair"
surfaceRa = null // até existir medição
```

em vez de fabricar uma conversão.

---

# 11. Dureza medida em campo

Também existe uma diferença importante entre **dureza da ficha/fábrica** e **dureza da bola usada**.

Em um estudo de campo de 2023 com 751 bolas, a USBC mediu:

|Família|N|mínimo|média|máximo|
|---|---|---|---|---|
|Reactive|616|72,2 D|**75,1 D**|80,1 D|
|Urethane|135|67,6 D|**74,5 D**|82,4 D|

Mas as amostras publicadas nesse levantamento não permitem ligar cada leitura com segurança a cada um dos modelos acima; portanto não transferi a média 74,5D para Pitch Black, por exemplo. [Bowl](https://bowl.com/getmedia/caf64589-1cdd-495c-9b74-b2f95c22f488/2023oc_hardness-research-report.pdf?utm_source=chatgpt.com)

O levantamento mais recente, de **julho de 2026**, já reuniu mais de **2.600 bolas slow-oil** em sete competições. Entre bolas produzidas para a nova especificação 78D, cerca de **1,1%** das amostras elegíveis ficaram abaixo de 73D no ensaio de campo. A USBC concluiu que a grande maioria permanece acima de 73D após uso. [Bowl.com](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/2026-hardness-field-testing-summary_final.pdf)

Isso mostra que, para uma simulação mais sofisticada no futuro, `surfaceHardness` pode até ser uma propriedade sujeita a envelhecimento, em vez de uma constante eterna.

---

# 12. O conjunto que eu usaria como referência para a síntese

Para a etapa seguinte, você já tem um conjunto bem equilibrado de exemplos reais:

|Papel no conjunto|Modelo|
|---|---|
|Plastic quase isotrópica|**900 Global Onyx Polyester**|
|Plastic tradicional|**Brunswick TZone**|
|Urethane dura/spare-like|**Storm Mix**|
|Urethane tradicional|**Storm Pitch Black**|
|Urethane moderna 78D de alto diff|**Brunswick Crown 78U**|
|Reactive simétrica de alto diff|**Storm Phaze II**|
|Reactive simétrica de diff médio|**MOTIV Venom Shock**|
|Reactive assimétrica extrema|**Hammer Black Widow 3.0**|
|Reactive hybrid assimétrica moderna|**Brunswick Energize**|

Esse grupo cobre aproximadamente:

\[ RG=2,478\rightarrow2,680" \]

e

\[ Differential=0,006\rightarrow0,058" \]

ou seja, praticamente vai de uma spare ball quase isotrópica até uma performance ball próxima do teto regulamentar de `0,060"`.

## Documentos principais localizados

[USBC Equipment Specifications Manual — versão março de 2026](https://images.bowl.com/bowl/media/assets/usbc/equipment%20specs/26_231-26-march-es-manual.pdf?utm_source=chatgpt.com)

[USBC — lista atual de bolas aprovadas](https://bowl.com/approved-ball-list?utm_source=chatgpt.com)

[USBC Bowling Technology Study](https://bowl.com/equipment-specifications2024/bowling-technology-study?utm_source=chatgpt.com)

[USBC Ball Hardness Research](https://bowl.com/equipment-specifications/ball-hardness-research?utm_source=chatgpt.com)

---

## O que eu levaria para a próxima pesquisa

Para a sua futura **`BowlingBallPhysics`**, eu não tentaria sintetizar ainda simplesmente fazendo a média de todas essas bolas. Polyester, urethane e reactive estão representando intenções físicas bem diferentes.

Eu faria a bola representativa em duas camadas de parâmetros:

```
BowlingBallPhysics
├── geometria externa
│   ├── massa
│   ├── raio
│   ├── dureza
│   ├── rugosidade
│   └── coverstock/contact model
│
└── distribuição interna
    ├── Ixx
    ├── Iyy
    ├── Izz
    ├── centro de massa
    ├── orientação dos eixos
    ├── RG
    ├── differential RG
    └── intermediate differential / asymmetry
```

Assim você **não precisa reproduzir literalmente o Gas Mask, Velocity ou Tiered Hexagon** para obter a rotação correta. Você pode usar o tensor de inércia equivalente produzido por esses cores. Isso é muito mais adequado para um jogo indie de física.

**Dica:** na próxima etapa de pesquisa, eu iria atrás de **impacto e movimento de bola de boliche**, não de mais fichas estáticas: COR bola–pino, duração de contato, deformação do coverstock, atrito bola–pista seca/oleada, slip→hook→roll, relação entre axis tilt/axis rotation e precessão, rolling resistance e colisão bola–pino. Aí você fecha justamente a parte dinâmica que falta para transformar esses dados estáticos em uma bola realmente convincente no jogo.