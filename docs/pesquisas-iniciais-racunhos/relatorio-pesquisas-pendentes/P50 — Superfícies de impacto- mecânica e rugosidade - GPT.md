Sim. Encontrei um conjunto de fontes que permite separar bem **propriedade intrínseca do material/camada** de **resposta do piso completo instalado**. Essa separação é especialmente importante para o seu jogo: um `E = 70 GPa` do vidro é propriedade do material; já “60% de absorção de choque” de um piso esportivo de madeira é uma resposta emergente do **conjunto madeira + sarrafos + pads de borracha + fixações + contrapiso**.

Também tem um detalhe importante para `Ra`: vários artigos ainda citam **ISO 4287**, mas ela foi substituída pela **ISO 21920-2:2021**; a antiga ISO 4288 foi substituída pela **ISO 21920-3:2021**. Então os resultados antigos continuam válidos como resultados experimentais, mas eu não usaria ISO 4287 como referência metrológica vigente. [iso.org](https://www.iso.org/standard/72226.html?utm_source=chatgpt.com)

## Fontes encontradas

|Material / nível|Propriedade|Fonte e método de ensaio|Direção / faixa / resultado útil|Texto integral|
|---|---|---|---|---|
|**Concreto — material**|Módulo estático \(E\)|**ASTM C469/C469M-22**. Compressão uniaxial de cilindros ou testemunhos; módulo obtido da relação tensão–deformação.|Longitudinal à carga. O método declara aplicação no intervalo usual de trabalho de aproximadamente **0–40% da resistência última à compressão**. Não é um módulo de contato superficial. [ASTM Store](https://store.astm.org/standards/c469_c469m?utm_source=chatgpt.com)|⚠️ norma oficial paga; escopo público|
|**Concreto — material**|Módulo dinâmico|**ASTM C215-19**. Frequências fundamentais transversal, longitudinal e torsional de prismas/cilindros; calcula \(E_d\), \(G_d\) e \(\nu_d\).|Modos **longitudinal, flexional/transversal e torsional** devem permanecer separados. A própria ASTM alerta que o módulo dinâmico normalmente é maior que o C469 estático e que tamanho/forma/modo alteram o resultado. [ASTM Store](https://store.astm.org/c0215-19.html?utm_source=chatgpt.com)|⚠️ norma paga; há relatórios técnicos abertos reproduzindo o procedimento|
|**Concreto — material**|Amortecimento|Ensaio de **excitação por impacto + decaimento/FFT**, usando martelo e resposta acústica/vibracional; estudos de concreto usam procedimentos relacionados a C215/E1876.|O amortecimento é obtido do decaimento ou largura de banda modal, portanto depende da frequência, dano, umidade e geometria. Não deve ser confundido com COR de uma colisão localizada.|✅ há artigos completos abertos|
|**Concreto — superfície**|`Ra`|Kadhim & Alyounis, 2024: **SRT-6210 contact profilometer**, cutoff **2,5 mm**; amostras preparadas com diferentes níveis de rugosidade.|Concreto ensaiado: **Ra = 3,151; 6,871; 11,05; 15,19; 19,01 μm**. Portanto faixa experimental **3,15–19,01 μm**. É uma faixa proposital de superfícies, **não “o Ra do concreto” universal**. [De Gruyter Brill](https://www.degruyterbrill.com/document/doi/10.1515/eng-2022-0578/html?utm_source=chatgpt.com)|✅ artigo integral open access|
|**Vidro — material**|\(E,G,\nu\)|**ASTM C623-21**, ressonância. \(E\): modo flexional; \(G\): modo torsional; \(\nu\) derivado deles.|Para vidro/vidro-cerâmica elástico, homogêneo e isotrópico. Corpos com trincas/vazios representativos não atendem às hipóteses. [ASTM Store](https://store.astm.org/c0623-21.html?utm_source=chatgpt.com)|⚠️ norma paga; escopo oficial aberto|
|**Vidro — material/superfície**|Impacto + resistência|Roumili, Benbahouche & Sangleboeuf: vidro soda-cal danificado por jateamento; **falling/shock ball** e flexão biaxial em suportes circulares, associados a medições de `Ra`, `Rq`, `Rmax`.|Muito interessante porque relaciona **dano superficial → rugosidade → resistência a impacto/flexão** na mesma amostra. Não mede COR do vidro. [Springer Nature](https://link.springer.com/article/10.1007/s40544-015-0075-5?utm_source=chatgpt.com)|✅ artigo integral CC BY|
|**Vidro — superfície lisa**|`Ra`|AFM em vidro float de referência em estudo de 2026.|**Ra = 0,40 ± 0,01 nm** para vidro float. Mostra a escala extremamente lisa da face industrial não danificada. [ACerS](https://ceramics.onlinelibrary.wiley.com/doi/10.1111/jace.70885?af=R&utm_source=chatgpt.com)|⚠️ artigo acessível parcialmente|
|**Vidro — superfície usinada**|`Ra`|Vidro soda-cal de 8 mm cortado por **abrasive water jet**.|Fonte compilada reporta **Ra = 2,12–4,99 μm** para soda-cal. Isso é cerca de milhares de vezes mais rugoso que uma face float polida — não se deve misturar as duas superfícies. [MDPI](https://www.mdpi.com/1996-1944/15/19/6894?utm_source=chatgpt.com)|✅ integral open access|
|**Vidro — superfície**|Método `Ra` detalhado|Silvestru et al.: microscópio confocal a laser; imagem 2,83×2,83 mm; perfil representativo; filtro gaussiano **cutoff 0,25 mm**; comprimento de avaliação **2,0 mm**.|Diferencia lado **air**, lado **tin**, vidro tratado e regiões com diferentes tratamentos. Muito boa referência para controlar escala de medição. [Springer Nature](https://link.springer.com/article/10.1007/s40940-022-00208-7)|✅ integral CC BY|
|**Aço — material**|\(E\), módulo tangente e cordal|**ASTM E111-17(2025)e1**, carregamento uniaxial.|Deve ser ensaiado no **modo de tensão relevante**; a ASTM chama atenção para a possibilidade de \(E\) em tração e compressão diferirem. Aplicável ao comportamento elástico. [ASTM Store](https://store.astm.org/standards/e111?utm_source=chatgpt.com)|⚠️ norma paga|
|**Aço — material**|Módulo dinâmico|**ASTM E1876-22**, impulse excitation. Impacto leve → frequência de ressonância → \(E_d,G_d,\nu\).|Flexão/longitudinal para \(E_d\); torsão para \(G_d\). Válido, na formulação padrão, para material elástico, homogêneo e isotrópico. [ASTM Store](https://store.astm.org/e1876-22.html?utm_source=chatgpt.com)|⚠️ norma paga; escopo extenso aberto|
|**Aço — corpo de prova**|Amortecimento|Estudo open access de vigas metálicas em balanço: **impact hammer → FFT → half-power bandwidth**, comparando aço, latão e alumínio.|Obtém frequência natural e **damping ratio modal**. O resultado pertence ao corpo de prova/modo/frequência; não é automaticamente o amortecimento de contato aço-bola. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S1877705816302284?utm_source=chatgpt.com)|✅ integral open access|
|**Aço — superfície**|`Ra`|Mesmo estudo de Kadhim & Alyounis: SRT-6210, cutoff 2,5 mm.|Aço: **Ra = 1,173; 3,81; 7,675; 12,96; 27,51 μm**, isto é **1,17–27,51 μm** nas superfícies deliberadamente preparadas. [De Gruyter Brill](https://www.degruyterbrill.com/document/doi/10.1515/eng-2022-0578/html?utm_source=chatgpt.com)|✅ integral open access|
|**Madeira — material**|Rigidez, flexão, compressão e impacto|**ASTM D143-25**, pequenos corpos de prova sem defeitos. Inclui flexão estática, compressão **paralela e perpendicular ao grão**, impact bending, toughness, dureza, cisalhamento etc.|A orientação é essencial. Uma única constante isotrópica para madeira não representa o ensaio. Controla tamanho, umidade, temperatura e taxa de carregamento. [ASTM Store](https://store.astm.org/d0143-25.html?utm_source=chatgpt.com)|⚠️ norma oficial paga|
|**Madeira — superfície nua**|`Ra` × direção do grão|Artigo integral com 13 folhosas; Surfcom 130A; comprimento total **12,5 mm**, comprimento básico **2,5 mm**. Perfis explicitamente **paralelos e perpendiculares às fibras**.|`Ra` paralelo: aproximadamente **3,6–10,4 μm**; perpendicular: **4,2–17,6 μm**. Médias: **7,0 μm paralelo** e **10,4 μm perpendicular** — +48,2% transversalmente. [MDPI](https://www.mdpi.com/2076-3417/11/1/67?utm_source=chatgpt.com)|✅ integral open access|
|**Madeira para piso — camada/acabamento**|`Ra`|Blanco-Flórez et al.: teca para piso; Surtronic 3+, cutoff **0,8 mm**, comprimento de medição **8 mm**, 10 repetições/tratamento.|`Ra`: **2,36 μm sem acabamento; 0,98 μm com 3 camadas de stain; 1,24 μm com cera**. Ou seja, o acabamento muda brutalmente aquilo com que a bola realmente encosta. [SciELO](https://www.scielo.br/j/rmat/a/gxc45ZtZDncgddxjLhtQnhx/?lang=pt)|✅ texto integral SciELO|
|**Madeira para piso — camada**|Resposta a impacto superficial|Mesmo trabalho, baseado em ASTM D2394: esfera de aço **535 g, Ø51 mm**, liberada de **12 alturas entre 0,15 e 1,80 m**; mede a depressão residual com micrômetro.|Impacto normal à superfície. É excelente para dano/endenta­ção de madeira, mas **não é ensaio de restituição da bola**. [SciELO](https://www.scielo.br/j/rmat/a/gxc45ZtZDncgddxjLhtQnhx/?lang=pt)|✅ integral SciELO|
|**Piso esportivo de madeira — sistema completo**|Absorção de choque|EN 14904 → EN 14808; alternativa MFMA/ASTM F2569. Na descrição MFMA: **3 quedas** por ponto, massa de **40 lb**, mola rígida sobre célula de carga; pico comparado ao concreto.|Mede **redução de força do sistema**, não `ζ`, `c`, `E` da madeira nem COR. [MFMA](https://www.maplefloor.org/en/astm-performance-test-methods/)|✅ descrição MFMA integral; norma EN/ASTM integral é paga|
|**Piso esportivo — sistema completo**|Deflexão e área de deflexão|MFMA usa ASTM F3248; mede em **0°, 90°, 180°, 270°**, até **500 mm** do ponto de impacto. Para deflexão vertical, ajuste da queda para **120 ± 0,25 mm**.|Aqui a direção no plano do piso é explicitamente medida — importante em sistemas de sarrafos, que podem ser anisotrópicos. [MFMA](https://www.maplefloor.org/en/astm-performance-test-methods/)|✅ método resumido integral|
|**Piso esportivo — sistema completo real**|Choque / deflexão / quique|**Junckers UnoBAT 45**: tábua de madeira maciça **22 mm** sobre sarrafo resiliente com tiras de borracha; espaçamento 336 ou 411 mm.|Resultado publicado: **60% absorção**, **2,5–3,0 mm deflexão vertical**, **95% quique da bola**. Esses números pertencem ao **UnoBAT montado**, não à madeira de 22 mm isolada. [Junckers](https://www.junckers.com.br/pisos-esportivos/unobat-45)|✅ página técnica integral|

## O ponto mais importante para concreto

Para concreto, eu usaria duas propriedades diferentes no seu banco de materiais:

**rigidez volumétrica**

\[ E_\text{concreto} \]

medida, por exemplo, por C469 ou C215;

e **rugosidade superficial**

\[ Ra_\text{concreto} \]

medida por perfilometria.

Elas não são intercambiáveis. O estudo aberto de Kadhim & Alyounis é especialmente interessante para você porque produz superfícies de concreto com `Ra ≈ 3–19 μm` e superfícies de aço com `Ra ≈ 1–28 μm`, todas medidas pelo **mesmo instrumento e mesmo cutoff de 2,5 mm**. Isso torna a comparação concreto↔aço muito mais defensável do que juntar números de laboratórios diferentes. [De Gruyter Brill](https://www.degruyterbrill.com/document/doi/10.1515/eng-2022-0578/html?utm_source=chatgpt.com)

Ao mesmo tempo, a revisão específica de superfícies de concreto alerta que `Ra` sozinho pode esconder texturas muito diferentes: duas superfícies podem ter o mesmo `Ra` e topografias bastante distintas. Para concreto, métodos ópticos/laser e parâmetros adicionais à média aritmética são particularmente úteis. [ScienceDirect](https://www.sciencedirect.com/science/article/pii/S0950061812007076?utm_source=chatgpt.com)

## Vidro: a faixa de Ra mostra por que não existe “rugosidade do vidro”

Aqui a diferença encontrada é enorme:

\[ Ra_\text{float}\approx0{,}00040\;\mu m \]

contra aproximadamente

\[ Ra_\text{AWJ}=2{,}12-4{,}99\;\mu m \]

para uma superfície de vidro soda-cal cortada por jato abrasivo. [ACerS](https://ceramics.onlinelibrary.wiley.com/doi/10.1111/jace.70885?af=R&utm_source=chatgpt.com)

Ou seja, dizer simplesmente:

```
glass.roughness = 2 μm
```

seria fisicamente fraco.

Melhor:

```
floatGlass
roughenedGlass
groundGlass
sandblastedGlass
```

porque é a **condição superficial** que determina `Ra`, não apenas a composição química “vidro”.

O trabalho de Silvestru et al. é particularmente bom metodologicamente porque separa inclusive **air side** e **tin side** de vidro float e informa área observada, resolução, cutoff e comprimento de avaliação. [Springer Nature](https://link.springer.com/article/10.1007/s40940-022-00208-7)

## Madeira: direção não pode ser ignorada

Esse é provavelmente o achado mais importante para a madeira.

No estudo das 13 folhosas:

\[ Ra_{\parallel}\approx3{,}6-10{,}4\;\mu m \]\[ Ra_{\perp}\approx4{,}2-17{,}6\;\mu m \]

e as médias foram:

\[ \overline{Ra}_{\parallel}=7{,}0\;\mu m \]\[ \overline{Ra}_{\perp}=10{,}4\;\mu m \]

A rugosidade perpendicular às fibras ficou, em média, **48,2% maior**. [MDPI](https://www.mdpi.com/2076-3417/11/1/67?utm_source=chatgpt.com)

Isso significa que, se você algum dia quiser que sua simulação diferencie rolamento/deslizamento no sentido das tábuas e transversalmente às tábuas, existe fundamento experimental para uma superfície anisotrópica.

Mas há outra camada por cima disso: **verniz/stain/cera**.

Na teca de piso:

\[ Ra_\text{madeira nua}=2{,}36\;\mu m \]\[ Ra_\text{stain}=0{,}98\;\mu m \]\[ Ra_\text{cera}=1{,}24\;\mu m \]

com exatamente o mesmo protocolo de medição. [SciELO](https://www.scielo.br/j/rmat/a/gxc45ZtZDncgddxjLhtQnhx/?lang=pt)

Portanto, para uma quadra esportiva acabada, o contato bola–piso é muito mais corretamente descrito como:

**bola ↔ acabamento/laca superficial**

e não simplesmente:

**bola ↔ madeira maple**.

A própria MFMA reforça essa separação ao dizer que o comportamento de atrito é função do **floor finish** e testa o produto de acabamento aplicado a painéis de maple, em vez de atribuí-lo ao sistema estrutural completo. [MFMA](https://www.maplefloor.org/en/astm-performance-test-methods/)

---

# Material isolado × piso esportivo instalado

Essa distinção eu manteria rígida no seu levantamento.

### Propriedades que podem alimentar diretamente um material físico

Para **concreto, vidro, aço e madeira**:

```
density
YoungModulus
shearModulus
PoissonRatio

materialDamping / lossFactor
surfaceRa
surfaceRq
surfaceRz

grainDirection        // madeira
surfaceLayDirection   // aço usinado etc.
surfaceTreatment
```

`E`, `G`, `ν` e eventualmente um `lossFactor`/`ζ` modal são propriedades do corpo/material **dentro das condições do ensaio**.

### Propriedades que NÃO devem ser convertidas diretamente em material

Para um piso esportivo instalado:

```
shockAbsorption = 60 %
verticalDeflection = 3.0 mm
ballRebound = 95 %
areaOfDeflection = ...
```

Esses números são **funções de transferência do conjunto**.

O exemplo UnoBAT mostra isso muito bem. A superfície é uma tábua de madeira maciça de 22 mm, mas abaixo dela existem sarrafos e tiras resilientes. Mudar o espaçamento dos sarrafos de 411 para 336 mm mantém a absorção publicada em 60%, mas altera a deflexão de **3,0 para 2,5 mm**. [Junckers](https://www.junckers.com.br/pisos-esportivos/unobat-45)

Portanto:

\[ E_\text{madeira}\ne k_\text{piso} \]

e:

\[ \text{shock absorption}\ne\text{damping ratio }\zeta \]

e também:

\[ \text{ball rebound}\ne COR_\text{madeira} \]

Essas três separações são essenciais.

## Uma fonte especialmente boa para impacto de piso de madeira

O artigo brasileiro da teca vale guardar. Ele tem **texto integral**, descrição física do equipamento e uma faixa grande de energias de impacto.

A esfera tem:

\[ m=0{,}535\;kg \]

e as alturas vão de:

\[ h=0{,}15\text{ a }1{,}80\;m \]

Logo, só para termos noção da faixa energética, usando \(E_p=mgh\):

\[ E_{min}\approx0{,}79\;J \]\[ E_{max}\approx9{,}45\;J \]

Isso é **meu cálculo a partir do protocolo publicado**, não um valor declarado pelo artigo. O artigo mede a **indentação produzida**, e não a velocidade de retorno ou COR. O protocolo experimental original está descrito diretamente no texto integral. [SciELO](https://www.scielo.br/j/rmat/a/gxc45ZtZDncgddxjLhtQnhx/?lang=pt)

---

# O que eu consideraria as melhores fontes para a sua pesquisa

Se o objetivo agora é transformar isso em parâmetros de superfície para as bolas do jogo, eu priorizaria:

1. **Concreto:** ASTM C469 + ASTM C215 para rigidez; Kadhim & Alyounis para `Ra`; revisão de Santos & Júlio para entender a limitação de `Ra`. [ASTM Store](https://store.astm.org/standards/c469_c469m?utm_source=chatgpt.com)
2. **Vidro:** ASTM C623 para rigidez; Roumili et al. para impacto/dano; Silvestru et al. para metodologia de rugosidade; estudo AFM/AWJ para delimitar superfícies extremamente lisas e usinadas. [ASTM Store](https://store.astm.org/c0623-21.html?utm_source=chatgpt.com)
3. **Aço:** ASTM E111 para \(E\) estático; ASTM E1876 para \(E_d\); ensaio de viga por impacto para amortecimento; Kadhim & Alyounis para uma faixa controlada de `Ra`. [ASTM Store](https://store.astm.org/standards/e111?utm_source=chatgpt.com)
4. **Madeira/piso:** ASTM D143 para propriedades direcionais; estudo das 13 folhosas para `Ra` paralelo/perpendicular; Blanco-Flórez para acabamento + impacto; EN 14904/MFMA/UnoBAT somente como **resposta do sistema esportivo instalado**. [ASTM Store](https://store.astm.org/d0143-25.html?utm_source=chatgpt.com)

[ASTM C469/C469M — concreto, módulo estático](https://store.astm.org/standards/c469_c469m?utm_source=chatgpt.com)  
[ASTM C215 — concreto, ressonância](https://store.astm.org/c0215-19.html?utm_source=chatgpt.com)  
[ASTM C623 — vidro, módulos por ressonância](https://store.astm.org/c0623-21.html?utm_source=chatgpt.com)  
[ASTM E111 — módulo estático de materiais](https://store.astm.org/standards/e111?utm_source=chatgpt.com)  
[ASTM E1876 — módulo dinâmico por impulso](https://store.astm.org/e1876-22.html?utm_source=chatgpt.com)  
[ASTM D143 — propriedades de madeira](https://store.astm.org/d0143-25.html?utm_source=chatgpt.com)  
[Artigo integral — Ra de aço e concreto](https://www.degruyter.com/document/doi/10.1515/eng-2022-0578/html?utm_source=chatgpt.com)  
[Artigo integral — vidro, impacto e rugosidade](https://link.springer.com/article/10.1007/s40544-015-0075-5?utm_source=chatgpt.com)  
[Artigo integral — rugosidade da madeira em duas direções](https://www.mdpi.com/2076-3417/11/1/67?utm_source=chatgpt.com)  
[Artigo integral SciELO — impacto e rugosidade de piso de madeira](https://www.scielo.br/j/rmat/a/gxc45ZtZDncgddxjLhtQnhx/?lang=pt&utm_source=chatgpt.com)  
[MFMA — ensaios de pisos esportivos de maple](https://www.maplefloor.org/en/astm-performance-test-methods/?utm_source=chatgpt.com)  
[Junckers UnoBAT 45 — resultados do sistema instalado](https://www.junckers.com.br/pisos-esportivos/unobat-45?utm_source=chatgpt.com)

**Minha dica para a próxima etapa:** eu não faria ainda uma “média” de concreto, vidro, aço e madeira. O melhor próximo passo é pegar essas fontes e montar **quatro fichas `SurfacePhysics`**, uma para cada superfície, separando `E`, damping/loss factor, `Ra`, tratamento superficial, direção, e principalmente os dados de **impacto bola-superfície**. Aí conseguimos decidir quais propriedades entram na lei de contato Hertz/Hunt–Crossley e quais devem ficar só como parâmetros macroscópicos do piso.