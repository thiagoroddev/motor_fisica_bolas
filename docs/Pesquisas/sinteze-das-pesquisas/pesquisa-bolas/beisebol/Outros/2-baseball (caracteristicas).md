> [!NOTE]
> Para cada bola de baseball identificada, extraia liga/modelo/ano; massa, circunferência/diâmetro e tolerâncias; núcleo, fios, capa e materiais; espessura/densidade/massa radial se publicados; geometria/número/altura das costuras; inércia medida ou derivável apenas com dados publicados. Cite página/tabela/ficha técnica e separe requisitos da liga de medidas da amostra


Sim. Refiz a separação com um critério mais rígido: **não vou transformar requisito de liga em medida de uma bola comercial** e não vou usar a construção detalhada de uma MLB histórica como se fosse automaticamente a ROMLB atual.

**Legenda:** **[R]** requisito regulamentar; **[F]** ficha/catálogo do fabricante; **[M]** medição experimental de amostra; **[D]** valor matematicamente derivado de dado publicado; **NR** = não publicado/localizado para aquele modelo.

O diâmetro abaixo, quando aparece como **[D]**, é somente o diâmetro esférico equivalente \(D=C/\pi\), não uma medição direta.

## 1. Requisitos de liga — não são medidas das amostras

|Liga / edição|Massa|Circunferência|Diâmetro equivalente [D]|Construção exigida|COR|
|---|---|---|---|---|---|
|**MLB 2026**, Rule 3.01, p. 5|5–5¼ oz = **141,75–148,83 g**|9–9¼ in = **228,60–234,95 mm**|**72,77–74,79 mm**|yarn sobre pequeno núcleo de cortiça, borracha ou similar; duas tiras de horsehide/cowhide|não especificado na Rule 3.01|
|**NCAA 2027–28**, Rule 1-11, p. 16|5–5¼ oz = **141,75–148,83 g**|9–9½ in = **228,60–241,30 mm**|**72,77–76,81 mm**|yarn sobre núcleo de rubber, cork ou combinação; duas peças de horsehide/cowhide|**≤0,555**|
|**NFHS**, Rule 1-3-1 / Ball Specifications|5–5¼ oz|9–9¼ in|**72,77–74,79 mm** [D]|yarn + cork/rubber/similar + duas peças horsehide/cowhide|**≤0,555** + NOCSAE|
|**NAIA 2026–27**|remete às NCAA Baseball Rules|portanto envelope NCAA, salvo modificação NAIA específica|idem|idem|idem|

A MLB 2026 fornece exatamente massa, circunferência e construção geral na Rule 3.01; ela **não publica ali altura/número de costuras, COR, espessuras ou distribuição radial**. [Sport Ngin](https://cdn2.sportngin.com/attachments/document/0095/4660/2026-official-baseball-rules.pdf)

A NCAA atual é realmente diferente: permite até **9½ in**, contra 9¼ in na MLB, e estabelece COR máximo de 0,555. [NCAA](https://ncaaorg.s3.amazonaws.com/championships/sports/baseball/rules/PRMBA_RulesBook.pdf)

A documentação oficial NFHS mantém 5–5¼ oz, 9–9¼ in, COR ≤0,555 e conformidade NOCSAE. [NFHS](https://nfhs.org/resources/sports/baseball-rules-changes-2018?utm_source=chatgpt.com) A página atual da NAIA aponta diretamente para as **NCAA Baseball Rules** como regras esportivas do baseball. [NAIA](https://www.naia.org/membership/resources/coaches-corner/)

Agora vêm as bolas propriamente ditas.

---

# 2. MLB — Rawlings ROMLB

### Identificação

**Liga:** MLB  
**Fabricante:** Rawlings  
**Modelo:** **ROMLB**  
**Ano:** produto corrente em 2026; a ficha atual não fornece “Year Released”.

A Rawlings identifica ROMLB como sua **MLB Official Baseball**, com centro `Cushioned Cork`, liga MLB e costura `Flat`. Também diz que as ROMLB são individualmente montadas, pesadas, medidas, testadas e inspecionadas. [Rawlings](https://www.rawlings.com/product/ROMLB.html)

### Dimensões

Não encontrei na ficha pública ROMLB uma distribuição estatística de massa/diâmetro de amostras.

Portanto:

- **[R MLB] massa permitida:** 141,75–148,83 g;
- **[R MLB] circunferência:** 228,60–234,95 mm;
- **[D da regra] diâmetro equivalente:** 72,77–74,79 mm;
- **[M ROMLB atual] massa individual:** NR;
- **[M ROMLB atual] diâmetro individual:** NR.

É importante não escrever “ROMLB mede 73,8 mm” como se fosse medição: a fonte pública só garante o **envelope regulamentar**. [Sport Ngin](https://cdn2.sportngin.com/attachments/document/0095/4660/2026-official-baseball-rules.pdf)

### Construção

Da ficha ROMLB atual:

- **[F] centro:** cushioned cork;
- **[F] seam:** flat;
- **capa:** não detalhada na ficha atual;
- **percentual/composição dos windings:** NR na ficha ROMLB atual;
- **espessuras radiais:** NR;
- **densidades:** NR;
- **massas por camada:** NR. [Rawlings](https://www.rawlings.com/product/ROMLB.html)

A regra MLB exige apenas genericamente yarn, núcleo de cork/rubber/similar e duas tiras de horsehide ou cowhide. Isso é **[R]**, não uma análise destrutiva da ROMLB 2026. [Sport Ngin](https://cdn2.sportngin.com/attachments/document/0095/4660/2026-official-baseball-rules.pdf)

### Costuras

- **[F 2026] tipo:** flat.
- **altura numérica específica da ROMLB atual:** NR.
- **número específico publicado na ficha ROMLB:** NR.

Há documentação Rawlings de processo profissional de 2010 mostrando duas peças de couro em **figure-eight**, 108 pontos e posterior prensagem/rolagem das costuras. [Rawlings Gear](https://rawlingsgear.blogspot.com/2010/02/rawlings-baseballs-made-with-care-from.html) Porém isso é documentação geral de fabricação Rawlings, e não uma inspeção metrológica da ROMLB 2026.

### Inércia

**Momento de inércia medido da ROMLB: não localizado.**

**Momento de inércia estritamente derivável de dados específicos da ROMLB atual: não.**

Usar \(I=2MR^2/5\) significaria substituir a bola multicamada por uma esfera homogênea; por isso não considero esse número uma propriedade da ROMLB.

---

# 3. MLB-spec — Rawlings ROML

Essa distinção é importante.

### Identificação

**Modelo:** ROML  
**Categoria:** `Major League Specification Baseball`  
**Não é a mesma identificação que ROMLB.**

A ficha atual informa:

- **[F] cushioned cork center**;
- **[F] full-grain leather cover**;
- **[F] Rawlings Major League seam**;
- **[F] flat seam**;
- uso: game. [Rawlings](https://www.rawlings.com/product/ROML.html?cgid=balls)

O catálogo Rawlings 2023 adiciona:

- **[F] 85% wool windings**;
- premium leather cover;
- cushioned cork;
- Major League seam. [device.report](https://device.report/m/fe06b74a92a4cee9497b74e171ae8cb89286d73e26e77ddf0009e10447d2bdb0?utm_source=chatgpt.com)

### Ano

- modelo documentado pelo menos em catálogos anteriores e atuais;
- ano original de lançamento: **NR**.

### Massa/dimensão

A Rawlings chama a bola de “Official Major League specifications”, mas a ficha não fornece medidas individuais.

Assim:

- **[R/especificação declarada]** 5–5¼ oz;
- **[R/especificação declarada]** 9–9¼ in;
- **[D]** 72,77–74,79 mm;
- **[M ROML]** valores médios/lote: NR.

### Construção

|Campo|ROML|
|---|---|
|núcleo|**Cushioned cork [F]**|
|windings|**85% wool [F, catálogo]**|
|número de windings|não informado na ficha ROML|
|capa|**full-grain/premium leather [F]**|
|espessura da capa|NR|
|densidade do couro|NR|
|massa do couro|NR|
|raios das camadas|NR|
|massa radial|NR|

### Costura

- tipo: **flat / Major League seam [F]**;
- altura: NR;
- 108 pontos: não consta da ficha ROML; não vou transferir automaticamente o número da construção MLB histórica.

### Inércia

**NR e não derivável rigorosamente dos dados ROML publicados.**

---

# 4. NCAA — Rawlings FSR1NCAA

Esta é a identificação institucional mais forte entre as bolas universitárias.

A NCAA lista atualmente:

**Rawlings — Baseball — Low Seam — FSR1NCAA**, com contrato até **31/08/2027**. [NCAA.org](https://www.ncaa.org/championships/brand-licensing/official-vendors-suppliers-and-licensees/)

### Ano

A geração flat-seam passou a ser adotada pela NCAA em **fevereiro de 2015**. Catálogos Rawlings da época apresentam a FSR1NCAA como bola oficial dos NCAA Championships. [doczz.net](https://doczz.net/doc/1106770/rawlings-2016-catalog-web?utm_source=chatgpt.com)

Então eu registraria:

**2015–atual**, com contrato NCAA documentado até 2027.

### Massa e dimensão

**Requisito NCAA — não medição da FSR1NCAA:**

- 141,75–148,83 g;
- 228,60–241,30 mm;
- \(D_\mathrm{eq}=72,77–76,81\) mm [D];
- COR ≤0,555. [NCAA](https://ncaaorg.s3.amazonaws.com/championships/sports/baseball/rules/PRMBA_RulesBook.pdf)

Não localizei média, desvio ou tolerância de fabricação própria da FSR1NCAA além desse envelope.

### Costura — aqui há dado numérico

O catálogo Rawlings da geração 2016 apresenta:

- raised seam: **0,048 in**;
- flat seam: **0,031 in**;
- FSR1NCAA classificada como **FLAT SEAM**.

Assim, para a geração FSR1NCAA documentada nesse catálogo:

\[ h_s = 0.031~in = \mathbf{0,7874~mm} \]

**[F — nominal de catálogo]**, não medição de um lote individual. [Sports World Inc](https://www.sportsworldinc.com/sports/baseball/mens/Rawlings/2016/Rawlings-2016-Baseball.pdf?utm_source=chatgpt.com)

A NCAA atual chama o modelo de **Low Seam**, confirmando sua categoria atual, embora não forneça ali a altura em mm. [NCAA.org](https://www.ncaa.org/championships/brand-licensing/official-vendors-suppliers-and-licensees/)

### Materiais

Existe uma variante identificada:

**EA-FSR1NCAA-CWS**, College World Series 2021.

Para ela, a própria Rawlings publica:

- cushioned cork;
- full-grain leather;
- **3-part wool binding**;
- flat seams;
- EIT. [Rawlings](https://production.rawlings.com/product/EA-FSR1NCAA-CWS.html?utm_source=chatgpt.com)

Mas ela é uma **variante CWS específica**. Portanto eu **não transfiro automaticamente “3-part wool binding” para toda FSR1NCAA de todos os anos/lotes**.

Para a FSR1NCAA padrão atual:

- núcleo detalhado: não localizado em ficha atual específica;
- capa/material completo atual: não localizado em ficha do SKU padrão;
- espessuras/densidades: NR;
- massa radial: NR.

### Número de costuras

NR para o SKU FSR1NCAA nas fontes específicas encontradas.

### Inércia

- medida: NR;
- derivável sem hipóteses adicionais: **não**.

---

# 5. NAIA — Rawlings FSR100NAIA

### Identificação/ano

**Modelo:** FSR100NAIA  
**Liga:** NAIA  
**Introdução da geração flat-seam:** fevereiro de **2015**.

A ficha Rawlings atual confirma:

- cushioned cork center;
- flat seam;
- Extra Innings Technology;
- liga/series NAIA;
- uso game. [Rawlings](https://production.rawlings.com/product/FSR100NAIA.html)

### Regra dimensional

A página atual da NAIA direciona baseball para NCAA Baseball Rules. Assim, **como requisito da competição**, não medida do produto:

- massa: 141,75–148,83 g;
- circunferência: 228,60–241,30 mm;
- diâmetro equivalente: 72,77–76,81 mm [D];
- COR ≤0,555. [NAIA](https://www.naia.org/membership/resources/coaches-corner/)

Não localizei uma modificação dimensional NAIA específica que substitua a NCAA para essa bola.

### Costura

No catálogo Rawlings que coloca FSR1NCAA e FSR100NAIA juntas na categoria collegiate:

- **flat-seam nominal = 0,031 in = 0,7874 mm**;
- raised-seam comparativa = 0,048 in = 1,2192 mm. [Sports World Inc](https://www.sportsworldinc.com/sports/baseball/mens/Rawlings/2016/Rawlings-2016-Baseball.pdf?utm_source=chatgpt.com)

Registro da FSR100NAIA:

- **tipo:** flat [F];
- **altura nominal da geração catalogada:** 0,787 mm [F];
- **número de pontos:** NR.

### Materiais/radial

- cushioned cork: **sim [F]**;
- EIT: **sim [F]**;
- composição detalhada dos fios: NR na ficha atual;
- espessura EIT: NR;
- massa EIT: NR;
- capa e espessura: não quantificadas na ficha atual;
- densidades: NR;
- distribuição radial: NR.

### Inércia

**Não medida/localizada e não derivável rigorosamente.**

---

# 6. NFHS — Rawlings R100-H2

### Identificação

**Modelo:** R100-H2  
**Liga:** NFHS  
**Ano de lançamento:** NR; ficha corrente em 2026.

### Regra NFHS

Não confundir com medida do produto:

- massa: **141,75–148,83 g [R]**;
- C: **228,60–234,95 mm [R]**;
- D equivalente: **72,77–74,79 mm [D]**;
- COR ≤0,555;
- NOCSAE. [NFHS Tools](https://tools.nfhs.org/AuthenticatingMark/Authenticating_Mark_Manual_2025.pdf?utm_source=chatgpt.com)

### Construção do modelo

A Rawlings especifica diretamente:

- **[F] cushioned cork center**;
- **[F] 15% wool windings**;
- **[F] full-grain leather cover**;
- **[F] Core Bond adhesive**;
- **[F] EIT**;
- **[F] raised seams**;
- NFHS stamp approved. [Rawlings](https://www.rawlings.com/product/R100-H2.html)

A porcentagem de 15% é um ótimo exemplo de por que não se deve transferir os **~85% natural wool** históricos da bola MLB para uma high-school ball.

### Camadas quantitativas

Não publicados para R100-H2:

- diâmetro do pill;
- massa do pill;
- espessura dos windings;
- massa individual dos windings;
- espessura/massa do couro;
- densidade;
- perfil radial.

### Costura

- geometria/classe: **raised [F]**;
- altura numérica específica: NR;
- número de pontos: NR.

Não atribuo os **0,048 in** da figura geral do catálogo Rawlings ao R100-H2 porque a fonte não demonstra que aquele valor seja tolerância específica desse SKU.

### Inércia

**NR; não derivável.**

---

# 7. NFHS — Rawlings R100-H3

### Identificação

Aqui o ano é explícito:

**Year Released: 2021.** [Rawlings](https://www.rawlings.com/product/R100-H3.html)

### Regra

Mesmo envelope NFHS do H2:

- 141,75–148,83 g;
- 228,60–234,95 mm;
- \(D_\mathrm{eq}=72,77–74,79\) mm;
- COR ≤0,555;
- NOCSAE. [NFHS Tools](https://tools.nfhs.org/AuthenticatingMark/Authenticating_Mark_Manual_2025.pdf?utm_source=chatgpt.com)

### Construção

Rawlings publica:

- cushioned cork;
- full-grain leather;
- **15% wool windings**;
- Core Bond adhesive;
- raised seams;
- NFHS stamp. [Rawlings](https://www.rawlings.com/product/R100-H3.html)

A ficha H3 atual **não lista EIT**, então não vou copiar essa tecnologia do H2 para H3.

### Quantificação radial

NR para:

- espessuras;
- raios internos;
- densidades;
- massas de cada winding;
- massa/espessura do couro.

### Costura

- raised [F];
- altura: NR;
- contagem: NR.

### Inércia

**NR/não derivável.**

---

# 8. Diamond D1-CL LS

### Identificação

**Linha:** Pro, College & Adult  
**Modelo:** D1-CL LS.

Foi oficialmente escolhido como bola da **Western Canadian Baseball League (WCBL)** para as temporadas **2024 e 2025**. [WCBL Baseball](https://wcblbaseball.com/view-news/2731/scoreboard?seasonid=34068&utm_source=chatgpt.com)

Não extrapolo isso para 2026.

### Materiais — fabricante

Diamond publica diretamente:

- **cushioned cork center**;
- **white virgin wool winding**;
- **ultra-premium full-grain leather cover**;
- **low seam**. [diamond-sports](https://www.diamond-sports.com/pro-college-adult-baseballs)

### Massa/dimensão

A página desse SKU não publica números.

Portanto:

- massa da amostra: NR;
- circunferência: NR;
- diâmetro: NR;
- tolerâncias: NR.

Eu não aplicaria a faixa NCAA só porque a bola também pertence à categoria “college”.

### Costura

- low seam [F];
- altura quantitativa: NR;
- número de pontos: NR;
- forma/perfil transversal: NR.

### Radial/inércia

Nenhuma dimensão radial, massa por camada ou densidade publicada na ficha encontrada.

**MOI: não derivável.**

---

# 9. Diamond D1-PRO LS

### Identificação

**Modelo:** D1-PRO LS  
**Linha:** Pro/College/Adult.

O rulebook NABF 2025–2026 o identifica como uma das bolas oficiais da **National Amateur Baseball Federation**. [Sport Ngin](https://cdn4.sportngin.com/attachments/document/9938-2101811/NABF_2025-2026_Rulebook-FINAL-ONLINE_VERSION-5-25-mdpd.pdf?utm_source=chatgpt.com)

### Construção

Diamond:

- cushioned cork center;
- **finest-grade grey wool winding**;
- ultra-premium full-grain leather cover;
- **low seam**. [diamond-sports](https://www.diamond-sports.com/pro-college-adult-baseballs)

### Dimensões

Não publicadas na ficha específica encontrada.

Não transferi MLB/NCAA/NFHS.

### Costura

- low seam [F];
- altura: NR;
- contagem: NR;
- perfil geométrico: NR.

### Dados radiais

NR:

- diâmetro do pill;
- espessura dos windings;
- massa dos windings;
- espessura/massa da capa;
- densidades.

### Inércia

**NR e não derivável.**

---

# 10. Diamond D1-PRO DS

### Identificação

**Modelo:** D1-PRO DS  
**Linha comercial:** Pro/College/Adult.

Não localizei, nesta rodada, uma única liga que defina intrinsecamente esse SKU como sua bola universal.

### Construção

Diamond publica:

- cushioned cork center;
- finest-grade grey wool winding;
- ultra-premium full-grain leather cover. [diamond-sports](https://www.diamond-sports.com/pro-college-adult-baseballs)

Ao contrário da versão LS, a página não fornece um valor quantitativo de seam height.

### Dimensões, radial e MOI

Todos **NR** na ficha:

- massa;
- circunferência/diâmetro;
- camada radial;
- espessura;
- densidade;
- massa por camada;
- altura de seam;
- número de pontos;
- momento de inércia.

Portanto não há base para fabricar um MOI a partir da ficha.

---

# 11. A fonte mais importante para massa radial: especificação MLB histórica de 2007

Aqui existe finalmente algo muito mais detalhado.

Sherwood & Drane, no capítulo **“Design and materials in baseball”**, _Materials in Sports Equipment_, vol. 2, 2007, pp. 159–184, apresentam na **Table 6.1, p.165**, uma especificação da bola MLB com massa e dimensão durante sucessivas etapas de construção. A existência e autoria do capítulo também são confirmadas pelo catálogo ScienceDirect. [UMass Lowell](https://faculty.uml.edu/james_sherwood/Publications/Publications.aspx?utm_source=chatgpt.com)

**Importante:** vou criar mentalmente um registro separado:

`MLB_spec_Sherwood_Drane_2007`

e **não** chamar isso de “ROMLB 2026”.

### Valores publicados — Table 6.1

|Etapa/componente|Massa publicada|Geometria publicada|Conversão/raio equivalente|
|---|---|---|---|
|pill|**0,80–0,90 oz = 22,68–25,51 g**|diâmetro **1,365–1,385 in**|raio **17,34–17,59 mm [D]**|
|após 1º winding|**2,812–2,938 oz = 79,72–83,29 g**|C = **7,365–7,563 in**|R_eq = **29,77–30,57 mm [D]**|
|após 2º winding|**3,312–3,438 oz = 93,89–97,47 g**|C = **7,937–8,063 in**|**32,09–32,60 mm [D]**|
|após 3º winding|**4,062–4,188 oz = 115,16–118,73 g**|C = **8,687–8,813 in**|**35,12–35,63 mm [D]**|
|após 4º winding|**4,375–4,438 oz = 124,03–125,82 g**|C = **8,750–8,813 in**|**35,37–35,63 mm [D]**|
|cement coating|**4,437–4,500 oz = 125,79–127,57 g**|C = **8,750–8,813 in**|**35,37–35,63 mm [D]**|
|cover|**≈0,625 oz = ≈17,72 g**|espessura **0,046–0,056 in**|**1,168–1,422 mm**|
|bola pronta|**5,000–5,250 oz**|**9,000–9,250 in**|R_eq 36,38–37,39 mm|

Os números vêm diretamente da Table 6.1. [epdf.mx](https://epdf.mx/materials-in-sports-equipment-volume-2-woodhead-publishing-in-materials.html)

Os valores de massa crescentes dos windings são massas do conjunto durante a construção, não devem ser lidos como “o primeiro fio sozinho pesa 2,9 oz”.

---

## 12. Massa aproximadamente atribuível a cada região — somente derivação dos pontos médios

Dá para extrair uma informação útil sem inventar densidade.

Tomando os **pontos médios das massas cumulativas publicadas** e subtraindo etapas consecutivas:

|Região|Massa incremental nominal [D]|
|---|---|
|pill|**≈24,10 g**|
|winding 1|**≈57,41 g**|
|winding 2|**≈14,17 g**|
|winding 3|**≈21,26 g**|
|winding 4|**≈7,98 g**|
|cement|**≈1,76 g**|
|cover|**≈17,72 g**|

Isso é uma **derivação de valores centrais**, não uma tolerância real de cada camada. As tolerâncias não podem ser obtidas simplesmente subtraindo mínimos de mínimos, porque não sabemos as correlações de fabricação entre as etapas.

A tabela original também informa **~85% natural wool** nos três primeiros windings. [epdf.mx](https://epdf.mx/materials-in-sports-equipment-volume-2-woodhead-publishing-in-materials.html)

---

# 13. Materiais da MLB histórica

O mesmo capítulo descreve:

- pill com pequena esfera de cork;
- cork envolvido por **duas camadas de rubber**;
- 1º winding: grey **4-ply**;
- 2º: white **3-ply**;
- 3º: grey **3-ply**;
- esses três com aproximadamente **85% natural wool / 15% synthetic**;
- 4º winding fino;
- cement;
- duas peças de cowhide. [epdf.mx](https://epdf.mx/materials-in-sports-equipment-volume-2-woodhead-publishing-in-materials.html)

A fonte de processo Rawlings de 2010 é um pouco diferente ao chamar o winding final de **poly-wool blend**, enquanto o capítulo de 2007 descreve a bola MLB profissional com um quarto winding fino de cotton thread. [Rawlings Gear](https://rawlingsgear.blogspot.com/2010/02/rawlings-baseballs-made-with-care-from.html)

Isso deve ficar registrado como **diferença entre fontes/épocas**, não “resolvido” escolhendo arbitrariamente uma delas.

---

# 14. Costura histórica MLB — dado muito melhor

Na Table 6.1:

- **count = 108**;
- **seam height = “Even”**. [epdf.mx](https://epdf.mx/materials-in-sports-equipment-volume-2-woodhead-publishing-in-materials.html)

O texto explica que as seams MLB eram roladas/comprimidas para ficarem essencialmente niveladas com a superfície de couro. [epdf.mx](https://epdf.mx/materials-in-sports-equipment-volume-2-woodhead-publishing-in-materials.html)

A Rawlings em sua descrição de fabricação mostra ainda:

1. duas peças de couro cortadas em formato **figure-eight**;
2. furos produzidos ao redor da periferia;
3. duas peças aplicadas ao centro;
4. **108 stitches**;
5. prensagem/rolagem final das seams. [Rawlings Gear](https://rawlingsgear.blogspot.com/2010/02/rawlings-baseballs-made-with-care-from.html)

Novamente: muito útil para modelagem histórica/profissional, mas não é uma metrologia de lote da ROMLB 2026.

---

# 15. Medições de bolas MLB reais — manter separadas da ROMLB comercial

Há um estudo experimental importante de Beals et al., _ACS Omega_ 2019.

As amostras foram:

- **certified game-used MLB baseballs**;
- grupo 2014/pre-All-Star Game 2015;
- grupo 2017;
- pelo menos três bolas diferentes de cada grupo;
- CT com scanner Toshiba Aquilion One;
- “density” avaliada via **Hounsfield units**, portanto radiodensidade de CT, não simplesmente densidade volumétrica em kg/m³. [Publicações da ACS](https://pubs.acs.org/acsodf/article/4/23/20109/618336/Physicochemical-Investigation-into-Major-League?utm_source=chatgpt.com)

O estudo encontrou uma diferença de **56,7%** na resposta de densidade/radiodensidade do núcleo entre as coortes, além de maior porosidade e mudanças químicas no material. [Publicações da ACS](https://pubs.acs.org/acsodf/article/4/23/20109/618336/Physicochemical-Investigation-into-Major-League?utm_source=chatgpt.com)

### O que não podemos fazer

O artigo identifica as bolas por:

**MLB game-used + temporada**,

não por:

**Rawlings SKU ROMLB + lote X**.

Então os resultados ficam como:

`MLB_game_used_2014_preASG2015`

e

`MLB_game_used_2017`

e **não** são copiados para `ROMLB_2026`.

---

# 16. Medição experimental de seam height em MLB 2019

Outro conjunto técnico é particularmente interessante para mostrar a variabilidade real.

Barton Smith relata uma caixa de **seis dúzias = 72 bolas MLB de 2019**. A diferença média entre medições “on seam/off seam” forneceu:

- seam height média = **0,0314 in ≈ 0,798 mm**;
- desvio-padrão = **0,0038 in ≈ 0,097 mm**;
- houve ampla variação bola a bola. [Baseball Aero](https://baseballaero.com/2019/09/15/seam-height-ball-to-ball-year-to-year-variation-post-32/?utm_source=chatgpt.com)

Em teste subsequente, o mesmo conjunto apresentou bolas aproximadamente entre **0,022 e 0,040 in** de seam height, isto é, cerca de **0,56–1,02 mm**. [Baseball Aero](https://baseballaero.com/2019/10/06/effect-of-seam-height-on-wake-of-mlb-baseballs-post-34/?utm_source=chatgpt.com)

Esse resultado é **[M]**, mas:

- não é tolerância regulamentar;
- não é ficha Rawlings;
- não identifica cada bola pelo SKU ROMLB;
- o método é diferente do nominal `0.031 in` usado no catálogo FSR1NCAA.

É importante não concluir que a seam NCAA e a seam MLB eram “iguais” só porque os números nominais ficam próximos.

---

# 17. Resultado sobre momento de inércia

Depois de separar tudo corretamente, a situação é esta:

|Bola|MOI medido publicado encontrado?|MOI rigorosamente derivável de dados do modelo?|
|---|---|---|
|Rawlings ROMLB|**Não**|**Não**|
|Rawlings ROML|**Não**|**Não**|
|Rawlings FSR1NCAA|**Não**|**Não**|
|Rawlings FSR100NAIA|**Não**|**Não**|
|Rawlings R100-H2|**Não**|**Não**|
|Rawlings R100-H3|**Não**|**Não**|
|Diamond D1-CL LS|**Não**|**Não**|
|Diamond D1-PRO LS|**Não**|**Não**|
|Diamond D1-PRO DS|**Não**|**Não**|
|MLB specification 2007|**Não**|**não de forma única/exata**|

A última linha merece atenção. A especificação de 2007 fornece muito mais informações — massas cumulativas e raios equivalentes — mas ainda não fornece a distribuição tridimensional de massa dentro de cada winding, densidade aparente/porosidade ou distribuição das costuras de maneira suficiente para obter **um MOI exato sem hipótese de modelagem**. [epdf.mx](https://epdf.mx/materials-in-sports-equipment-volume-2-woodhead-publishing-in-materials.html)

Seria possível construir um modelo:

> camadas esféricas concêntricas, uniformes e isotrópicas

e calcular uma **inércia efetiva modelada**. Mas aí o resultado deveria ser marcado como:

**[MODELO DERIVADO COM HIPÓTESES]**

e não como propriedade publicada da baseball.

---

## Ficha consolidada

|Liga/modelo|Ano/período documentado|Massa/dimensão própria medida?|Núcleo/fios/capa confirmados|Seam|radial quantitativo|MOI|
|---|---|---|---|---|---|---|
|**MLB Rawlings ROMLB**|corrente 2026|**não**; só regra MLB|cushioned cork; demais detalhes públicos incompletos|flat|não|não|
|**Rawlings ROML**|corrente; cat. 2023+|não; MLB-spec|cushioned cork; 85% wool; full-grain leather|flat/Major League|não|não|
|**NCAA FSR1NCAA**|2015–atual; contrato até 2027|só regra NCAA|variante CWS confirma cork + leather + 3-part wool; não transferido automaticamente|flat/low; **0,031 in nominal** na geração catalogada|não|não|
|**NAIA FSR100NAIA**|2015–atual|só regra NCAA usada pela NAIA|cushioned cork; EIT|flat; **0,031 in nominal**|não|não|
|**NFHS R100-H2**|corrente|só regra NFHS|cork; 15% wool; full-grain leather; Core Bond; EIT|raised|não|não|
|**NFHS R100-H3**|**2021–**|só regra NFHS|cork; 15% wool; full-grain leather; Core Bond|raised|não|não|
|**Diamond D1-CL LS**|WCBL 2024–25|não localizado|cork; white virgin wool; full-grain leather|low|não|não|
|**Diamond D1-PRO LS**|NABF 2025–26|não localizado|cork; grey wool; full-grain leather|low|não|não|
|**Diamond D1-PRO DS**|atual|não localizado|cork; grey wool; full-grain leather|altura NR|não|não|
|**MLB technical spec 2007**|2007|especificação, não amostra atual|pill cork/rubber + 3 wool + 4º winding + cement + cowhide|108, “even”|**sim, parcialmente**|ainda não exato|

### O achado mais útil para sua física

Para fazer uma baseball mecanicamente convincente, a **MLB technical specification de Sherwood & Drane** é, até agora, nossa melhor fonte de geometria radial. Ela dá pill, raios sucessivos, massas cumulativas, conteúdo de lã, espessura/massa da capa e costura. Mas eu manteria esse conjunto como **`MLB_2007_reference`**, separado da **ROMLB moderna**, porque já sabemos experimentalmente que bolas MLB de 2014/15 e 2017 apresentaram mudanças mensuráveis no núcleo. [Publicações da ACS](https://pubs.acs.org/acsodf/article/4/23/20109/618336/Physicochemical-Investigation-into-Major-League?utm_source=chatgpt.com)

**Minha dica:** a próxima pesquisa de baseball deve mirar especificamente **ROMLB por ano/lote e estudos destrutivos/CT**, procurando diâmetros das três regiões do pill (cork + black rubber + outer rubber), espessura de cada winding, massa de cada camada e massa/espessura do couro. Com só mais esses dados, já dá para sair de uma “esfera equivalente” e construir um modelo radial de inércia muito mais defensável.