# Processo de pesquisa · bola de sorteio

Roteiro da tarefa `TASK-RF-024` (F1 do épico `TASK-RF-023`, simulador de sorteio de alta fidelidade). Plano do épico: `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.

Este arquivo é o contrato da pesquisa: qualquer IA ou pessoa pode refazer uma frente a partir dele e comparar com o que está nos arquivos 1 a 4. Ele é atualizado conforme as perguntas são respondidas.

## Objetivo

Sustentar com evidência os valores do perfil canônico da bola de sorteio que a F2 (`TASK-RF-025`) vai declarar em `src/physics/profile.rs`: uma esfera maciça de borracha de cerca de 50 mm e 66 g, como as usadas em globos de sorteio.

## Escopo

- **Dentro:** a bola sozinha. Dimensões, massa, material, construção, restituição, deformação, tempo de contato, atrito, giro, rolamento e arrasto, nas condições de um globo de sorteio.
- **Fora (vai para a F3, `TASK-RF-026`):** o globo, a captura, as velocidades reais dentro do globo e o contato entre duas bolas como interação. O atrito borracha–borracha é levantado aqui só como dado de material, porque a F3 vai precisar dele.
- **Fora do épico:** estatística de sorteios reais e identidade visual de qualquer loteria.

## Hipótese de trabalho sobre as velocidades

As tabelas cobrem impactos de 0 a cerca de 6 m/s, porque bolas num globo de cerca de 0,7 m de diâmetro (a Stresa da Ryo-Catteau tem 700 mm) caem no máximo algumas dezenas de centímetros. O ponto de 6,26 m/s (queda de 2 m) entra para comparar com as outras bolas do motor. A F3 confirma a faixa real.

## Regras de evidência

- Cada valor recebe uma situação: **medido**, **normativo**, **fabricante**, **derivado**, **hipótese a calibrar** ou **desconhecido**.
- Fonte direta sempre (URL, DOI, norma). Resposta de modelo de IA ou página que só repete outra não conta como fonte.
- Relatório gerado pela função de pesquisa de um caderno de IA (NotebookLM, Gemini Notebook, Deep Research) também é resposta de IA, mesmo que apareça na lista de fontes do caderno. Ele se reconhece pelo título que repete a busca e pelos marcadores `[cite: N]`. Antes de perguntar ao caderno, exclua esses relatórios das fontes marcadas, ou confira toda citação que apontar para eles.
- Registrar as condições de cada número: velocidade, superfície, temperatura, tamanho e material da amostra.
- Não fazer média de amostras, fabricantes, borrachas ou tamanhos diferentes. Não transferir valores da Super Ball (polibutadieno de alta resiliência) para borracha natural sem aviso.
- Toda conversão ou cálculo fica escrito, com a fórmula.
- Nenhum nome de arquivo leva `:`.

## Destino dos arquivos

| Arquivo | Etapa |
|---|---|
| `1. Levantamento de características estáticas - bola de sorteio.md` | perguntas E1 a E6 |
| `2. Levantamento de movimento e comportamento físico - bola de sorteio.md` | perguntas D1 a D9 |
| `3. Síntese em uma única bola de sorteio.md` | a ficha de dados: um valor por campo de `BallProfile`, com faixa, situação e fonte, e a matriz de suficiência |
| `4. Funções e variáveis para o motor de física - bola de sorteio.md` | como cada valor entra nos modelos do solver |

## Inventário de perguntas

Estado: **pendente**, **respondida**, **parcial** (há dado, mas não para todas as condições) ou **lacuna** (não há evidência; vira hipótese).

| ID | Pergunta | Decisão que sustenta | Campos de `BallProfile` | Depende de | Estado e resposta |
|---|---|---|---|---|---|
| E1 | Que massa, diâmetro e tolerâncias as loterias e os fabricantes declaram para bolas de sorteio maciças de 40 a 60 mm? | Massa e raio canônicos e a tolerância dos testes | `mass`, `radius`, `area` | — | parcial: nominal declarado; tolerância de procedimentos e de dois fabricantes (arquivo 1, §1, §3 e §7) |
| E2 | Que composição, densidade e dureza Shore A têm as borrachas naturais maciças vulcanizadas comparáveis, e o que a densidade de cerca de 1,01 g/cm³ da bola da Caixa indica sobre o composto? | Rigidez de partida e faixa de restituição | `deformation`, `cor_vs_speed` | E1 | parcial: borracha natural; dureza é hipótese, não publicada por nenhum fabricante; três relações dureza–módulo (arquivo 1, §6; arquivo 2, §2) |
| E3 | A bola é homogênea? Bolas compostas (núcleo e envelope) e números vulcanizados mudam a distribuição de massa e o momento de inércia? | Fator de inércia | `inertia_factor`, `inertia`, `pneumatic` | E1 | parcial: maciça declarada, homogeneidade é hipótese (arquivo 1, §6) |
| E4 | Qual é o acabamento da superfície (lisa, fosca, pintada) e o que isso muda no atrito e no arrasto? | Atrito e arrasto | `static_friction_base`, `kinetic_friction_base`, `drag` | — | lacuna: adotada superfície lisa (arquivo 1, §6) |
| E5 | O que procedimentos de sorteio e certificações publicam sobre pesagem, medição, troca e tolerância das bolas? | Alvos e tolerâncias dos testes da F2 | `mass`, `radius` | — | respondida: ±1 g da média do conjunto (arquivo 1, §4) |
| E6 | Existe bola esportiva maciça de borracha com norma publicada (por exemplo, lacrosse) que sirva de amostra comparável com massa, diâmetro e rebote normativos? | Âncora normativa para a restituição | `cor_vs_speed` | — | respondida: NOCSAE ND049-19, lida inteira; sem ensaio de queda (arquivo 1, §5) |
| D1 | No impacto normal de 0 a 6 m/s contra superfície rígida e contra polímero rígido, que coeficiente de restituição as fontes medem para esferas maciças de borracha natural de 40 a 70 mm? | Tabela de restituição por velocidade | `cor_vs_speed` | E2, E6 | parcial: âncoras comparáveis e uma esfera de NBR medida; nada da bola real; parede fina é risco da F5 (arquivo 2, §1) |
| D2 | Que resiliência de rebote (pêndulo, ISO 4662) as fontes publicam para borracha natural por faixa de dureza, e como ela se relaciona com o coeficiente de restituição em baixa velocidade? | Ponte entre material e restituição quando faltar ensaio de bola | `cor_vs_speed` | E2 | respondida: 70,55 a 75,43%, e ≈ √R (arquivo 2, §1) |
| D3 | Que módulo de Young corresponde à dureza Shore A da borracha natural, e que rigidez de contato, deformação máxima e tempo de contato a teoria de Hertz e as medições dão para uma esfera de 50 mm e 66 g de 0,5 a 6 m/s? | Modelo de deformação, tempo de contato e limite visual | `deformation`, `typical_contact_time`, `max_visual_compression` | E1, E2 | parcial: Hertz com dureza hipotética e três relações dureza–módulo; Hertz vale para t_c com perda (arquivo 2, §2) |
| D4 | Que atrito estático e cinético as fontes medem para borracha natural contra policarbonato (e acrílico), seco, em baixa velocidade de deslizamento? | Atrito da bola com o globo | `static_friction_base`, `kinetic_friction_base` | E4 | lacuna: sem medição contra policarbonato; par mais próximo medido, borracha contra vidro liso, 0,90 a 1,40 cinético (arquivo 2, §3) |
| D5 | Que atrito as fontes medem entre duas superfícies de borracha natural, seco? | Dado de material para o contato bola–bola da F3 e F4 | nenhum (registrado para a F3) | E4 | parcial: 1,16 estático, fonte secundária; pressão de contato calculada (arquivo 2, §3) |
| D6 | Em impacto oblíquo de esfera maciça de borracha, que restituição tangencial e que transferência de giro as fontes medem? | Restituição tangencial | `tangential_restitution` | D1 | respondida: +0,1 a +0,3 para bolas que agarram (arquivo 2, §4) |
| D7 | Que resistência ao rolamento e que frenagem de giro em torno do eixo vertical as fontes medem para esfera de borracha em superfície lisa e rígida? | Rolamento, giro no piso e limiar de repouso | `rolling_resistance_base`, `axial_spin_decay_ground`, `sleep_velocity_threshold` | D3 | parcial: só derivados da teoria (arquivo 2, §5) |
| D8 | Que coeficiente de arrasto e de Magnus uma esfera lisa tem entre Re de cerca de 3 mil e 20 mil (50 mm, 1 a 6 m/s), e como o giro decai no ar? | Modelos aerodinâmicos | `drag`, `magnus`, `spin_decay_air`, `low_spin_wake` | E4 | parcial: C_D por correlação; Magnus e decaimento não pesquisados (arquivo 2, §6) |
| D9 | Como a resiliência da borracha natural varia entre 15 e 30 °C? | Sensibilidade à temperatura (não bloqueia) | nenhum (registrado) | D2 | lacuna: só qualitativo (arquivo 2, §7) |

Síntese e veredito: `3. Síntese em uma única bola de sorteio.md`, seções 6 e 7.

## Rodada 2 · NotebookLM, pontos fracos (aberta e integrada em 15/11/2026)

Conduzida pelo mantenedor no NotebookLM, para os pontos que a primeira rodada deixou como lacuna ou hipótese. Cada frente usa uma busca de fontes própria, uma de cada vez. As respostas voltam para os arquivos 1 a 3, com a fonte de cada número; resposta do NotebookLM sem trecho da fonte não conta como fonte direta.

**Fontes para adicionar à mão:** a norma NOCSAE ND049-19 (PDF em nocsae.org), Cross (2002) "Grip-slip behavior of a bouncing ball" (PDF na página do autor na Universidade de Sydney) e Greenwood, Minshall e Tabor (1961), se houver acesso.

**Instrução fixa para as respostas:** responder só com base nas fontes do caderno; para cada número, dar valor e unidade, material e tamanho da amostra, condições (velocidade, carga, temperatura, superfície), método, tipo (medido, teórico, norma ou fabricante) e a fonte com o trecho; não fazer média entre fontes; escrever "não encontrado nas fontes" quando faltar o dado.

**Onde guardar as respostas:** nesta pasta, um arquivo por frente, por exemplo `Resposta - frente A atrito - NotebookLM.md`. Nenhum nome de arquivo com `:`.

### Buscas de fontes

| Frente | Texto da busca (em inglês, para achar literatura internacional) |
|---|---|
| A · Atrito | Experimental measurements of dry sliding friction of natural rubber (vulcanized, Shore A 40 to 70) against polycarbonate and against acrylic (PMMA), and of rubber against rubber. I need measured static and kinetic friction coefficients at low sliding speeds (below 1 m/s) and low contact pressures, with test method (ASTM D1894, inclined plane, pin-on-disk), rubber hardness, surface roughness, normal load and temperature. Prefer peer-reviewed papers, theses and standards, including rubber friction studies on smooth polymer or glass surfaces. |
| B · Quique e rigidez | Experimental studies of impacts of solid rubber spheres (natural rubber or similar elastomers, 30 to 70 mm diameter) on rigid flat surfaces and on polymer plates at low impact speeds (0.2 to 6 m/s): coefficient of restitution versus impact velocity, contact time, maximum deformation, force-displacement curves and comparison with Hertz contact theory. Also data relating Shore A hardness to Young's modulus and rebound resilience of natural rubber compounds (ISO 4662, Lupke, Schob, Tripsometer), and studies of solid rubber lacrosse balls. |
| C · Bolas de sorteio | Technical specifications of rubber lottery draw balls used in gravity drawing machines (manufacturers such as Ryo-Catteau, SmartPlay and Garron): material, Shore hardness, weight and diameter tolerances, construction (solid or composite), surface finish, bounce testing, and certification or inspection procedures for lottery ball sets (World Lottery Association, state lottery drawing procedures). |
| D · Rolamento e giro | Measurements of rolling resistance and of spinning (pivoting) friction of solid rubber balls on smooth hard surfaces such as glass, steel, acrylic or polycarbonate: rolling friction coefficient versus speed and load, viscoelastic hysteresis losses, and spin decay of a ball spinning about the vertical axis on a flat surface. |

### Perguntas

| ID | Frente | Pergunta | Responde a | Estado |
|---|---|---|---|---|
| N1 | A | Que coeficientes de atrito estático e cinético as fontes medem para borracha natural vulcanizada, ou elastômero comparável, deslizando a seco sobre policarbonato? Se só houver dados contra acrílico (PMMA) ou vidro, separe-os e diga isso. | D4 | lacuna: tabelas vêm de relatório gerado pelo próprio caderno, não adotadas |
| N2 | A | Que coeficientes de atrito estático e cinético as fontes medem entre duas superfícies de borracha natural (ou elastômeros comparáveis), a seco? | D5 | lacuna: tabela vem do mesmo relatório gerado; o 1,16 cita a Misumi (secundária) |
| N3 | A | Como o atrito da borracha em superfície lisa varia com a pressão de contato e com a velocidade de deslizamento? O que as fontes dizem para cargas pequenas, de cerca de 0,65 N, e áreas de contato de poucos milímetros? | D4, D5 | parcial: mecanismo conferido (Tuononen 2016), sem número para o par |
| N4 | B | Que coeficiente de restituição as fontes medem para esferas maciças de borracha de 30 a 70 mm em impacto normal entre 0,2 e 6 m/s contra superfície rígida? Dê os valores por velocidade. | D1 | respondida: lacrosse 0,82 constante de 0,8 a 3,6 m/s (Cermik 2017) e NBR de 60 mm (Wang et al. 2025), ambas conferidas |
| N5 | B | A restituição dessas esferas contra uma placa de policarbonato ou de outro polímero rígido é diferente da medida contra superfície rígida? Quanto? | D1 | parcial: só a teoria (Zener); porcentagens sem fonte |
| N6 | B | A restituição de esferas de borracha é constante ou cai com a velocidade de impacto entre 0,2 e 6 m/s? Que modelo as fontes usam para descrever isso? | D1 | respondida: depende do composto; modelos listados |
| N7 | B | Que tempo de contato, deformação máxima e curva força–deformação as fontes medem para esferas de borracha de 30 a 70 mm? As medições seguem Hertz? Que expoente de lei de potência ajusta os dados? | D3 | respondida: Hertz para t_c e área (Gugan); expoente 2,5 em grande deformação (Wang et al.) |
| N8 | B | Que relação as fontes dão entre dureza Shore A, módulo de Young e resiliência de rebote em compostos de borracha natural? | E2, D2 | respondida: três relações conferidas; a atribuída a "Ruess" é de Qi, Joyce e Boyce (2003) |
| N9 | B | Na norma NOCSAE ND049-19, quais são as condições exatas do ensaio de restituição (velocidade, superfície, temperatura, número de impactos) e do ensaio de compressão? A norma tem ensaio de queda? | E6, D1 | respondida: condicionamento e métodos conferidos; sem ensaio de queda; resposta misturou queda e 60 mph |
| N10 | C | Que dureza, construção (maciça ou composta), composição e acabamento de superfície os fabricantes declaram para bolas de borracha de sorteio? | E2, E3, E4 | parcial: fabricantes não publicam dureza; resto vem de relatório gerado pelo caderno |
| N11 | C | Que tolerâncias de peso e de diâmetro e que ensaios de quique fabricantes e loterias exigem para conjuntos de bolas de borracha? | E1, E5 | parcial: confirmou os números já registrados; os novos vêm de relatório gerado pelo caderno |
| N12 | D | Que coeficiente de resistência ao rolamento as fontes medem para bolas de borracha em superfícies lisas e duras, e como ele varia com a velocidade e a carga? | D7 | lacuna: "não encontrado nas fontes" |
| N13 | D | Que torque ou desaceleração de giro as fontes medem para uma esfera de borracha girando em torno do eixo vertical sobre uma superfície plana (atrito de pivô)? | D7 | lacuna: "não encontrado nas fontes" |

### Resultado da rodada 2

As respostas brutas estão em `Resposta - rodada 2 - NotebookLM.md`, nesta pasta. Ao copiar, as citações do NotebookLM se perderam, então nenhum número chegou com o trecho da fonte que a instrução fixa pedia. Por isso, cada afirmação que poderia mudar um valor foi conferida no original, em 15/11/2026, antes de entrar nos arquivos 1 a 3:

| Afirmação do NotebookLM | Conferida? | Onde ficou |
|---|---|---|
| Esfera maciça de NBR, 69 Shore A, 60 mm: restituição de 0,591 a 0,688 entre 0,2 e 1,0 m de queda; deformação de 0,79 a 1,68 mm; força elástica com δ^(5/2) (R² 0,9894 contra 0,9406 com δ^(3/2)) | sim, no artigo (Wang et al. 2025) | arquivo 2, §1 e §2; a deformação medida não entrou na rigidez (incoerente com Hertz por 3 vezes) |
| Hertz acerta tempo de contato e área mesmo com 40% de perda (Gugan 2000) | sim, a referência e a conclusão, por He e Wettlaufer; os números de Gugan, não | arquivo 2, §2 |
| Bola de Gugan é "borracha vulcanizada" | não: é uma bola Jaques com E = 0,13 GPa, cerca de 40 vezes mais rígida | arquivo 2, §1 |
| Fórmula log₁₀ E = 0,0235 · S − 0,6403 de "Ruess" | a fórmula sim; o autor é Qi, Joyce e Boyce (2003) | arquivo 1, §6 |
| NOCSAE: 24 h a 72 ± 4 °F e 50 ± 20% de umidade; compressão pela ASTM F1888; restituição pela ASTM F1887 | sim, nos trechos da ND049-19 e da ND049-15m17 | arquivo 1, §5 |
| NOCSAE: restituição de 0,60 a 0,70 na queda de 72 in | não: a faixa é a 60 mph; a queda de 72 in é regra de fonte secundária e dá 0,77 a 0,84 | arquivo 1, §5 |
| Lacrosse com e ≈ 0,82 constante de 0,8 a 3,6 m/s | sim, na tese de Cermik (2017), cópia integral no caderno | arquivo 2, §1, como medido |
| Lacrosse com 2,5 a 3,0 mm e 6,5 ms a 2 m/s | não: na tese, os 3,1 ms são de uma simulação de bola oca a 20 m/s; a deformação não aparece | arquivo 2, §2, como não usado |
| Atrito de borracha natural contra policarbonato, acrílico e borracha, com desvio padrão, de 40 a 70 Shore A | não: as citações apontam para um relatório gerado pelo próprio caderno ("Dry Sliding Friction Characteristics of Vulcanized Natural Rubber…"), sem medição nas referências | arquivo 2, §3, como não adotado |
| Queda da restituição de 15 a 80% em placas finas | não; só a teoria de Zener | arquivo 2, §1, como risco da F5 |
| Bolas de sorteio: dureza de 65 a 85 Shore A (RMA A1), COR regulamentar de 0,70 a 0,82, aposentadoria a ±0,20 g, raios X anual, quatro pré-testes, ±1 g da Garron | não: vêm de outro relatório gerado pelo caderno ("Technical Specifications, Material Metrology, and Inspection Protocols of Mechanical Lottery Draw Balls"); a regra da RMA A1 é de tolerância dimensional, não de dureza | arquivo 1, §4, como não adotado |
| Fabricantes não publicam a dureza das bolas | coerente com esta pesquisa (afirmação de ausência) | arquivo 1, §6 |
| Rolamento e pivô de esfera de borracha | "não encontrado nas fontes" | D7 continua derivado |

**Saldo:** nenhum valor do perfil mudou. A faixa de rigidez ficou mais honesta e a F5 ganhou um risco, a parede fina. D1 ganhou duas medições de esfera maciça: a lacrosse com 0,82 constante na faixa do globo, que confirma o trecho plano da tabela, e a NBR amortecida. D4, D5 e D7 continuam sem medição.

**Citações conferidas no caderno (15/11/2026):** o mantenedor passou o link do caderno, e as citações foram abertas no Chrome dele. Entre as fontes do caderno há relatórios gerados pela função de pesquisa do próprio caderno. As tabelas de atrito e as afirmações novas sobre bolas de sorteio saíram desses relatórios. O dado da lacrosse saiu da tese de Cermik, que é fonte real e foi conferida no trecho citado. Para a próxima rodada vale a regra nova das Regras de evidência: excluir os relatórios gerados antes de perguntar.

## Rodada 3 · pesquisa na web por outras IAs (15/11/2026)

O mantenedor fez as mesmas perguntas N1 a N13 a outras IAs com busca na web. Colou duas respostas na conversa, sem arquivo; elas não foram copiadas para esta pasta. As duas citam a fonte de cada número com link. Cada afirmação que poderia mudar um valor foi conferida no original:

| Afirmação | Conferida? | Onde ficou |
|---|---|---|
| ND049-19: condicionamento, 12 bolas, pré-carga, 25 ± 0,05% a 1 in/min, 60 mph ± 3%, COR de 0,60 a 0,70, 130 ± 20 lbf | sim, no texto integral (cópia de 2019 sem criptografia) | arquivo 1, §5 |
| ND049-19: compressão "de 100 a 300 lbf" (segunda resposta) | não: a norma diz 130 ± 20 lbf | arquivo 1, §5, como erro |
| Bola de borracha de 42 mm contra policarbonato de 1,5 cm: e² independente da velocidade, E* = 2 MPa, Hertz descreve a deformação | sim, no artigo de Gorin et al. (borracha sintética, placa fixada sobre granito) | arquivo 2, §1 |
| Mesma bola: e² ≈ 0,85, e ≈ 0,92 | não: leitura de gráfico pela outra IA | arquivo 2, §1, como não conferido |
| Borracha de pneu (SBR) contra vidro liso: μ cinético de 0,90 a 1,40 | sim, nas tabelas 1 e 2 do artigo (Xu, Zhou e Persson 2025) | arquivo 2, §3 |
| Borracha macia contra vidro em plano inclinado: estático de 1,2 a 1,3 e cerca de 1,6 (NBS 1942) | só a existência e o escopo do artigo; o PDF escaneado passa de 10 MB | arquivo 2, §3, como não conferido |
| Pierce-Roberts: borracha natural, 2 in, moldagem por transferência, ±¼ g, ±0,001 in | sim, na página do fabricante | arquivo 1, §3 |
| SmartPlay atual: bolas de espuma de célula fechada de 40 e 50 mm | já registrado (arquivo 1, §3) | — |
| Ucar e Basdogan: Gent ajusta melhor a borracha natural de 45 a 75 Shore A | não: artigo não localizado | não usado |
| Grânulos de pneu contra vidro (estático de 0,29 a 0,48) | não comparável: superfície coberta de grânulos | não usado |
| ASTM G194 (rolamento de esfera lançada de rampa) e Farkas et al. 2003 (acoplamento entre deslizamento e giro) | título, resumo e escopo | arquivo 2, §5 |

**Saldo:** nenhum valor do perfil mudou. D4 ganhou o par medido mais próximo (borracha contra vidro liso), que deixa a base de atrito do lado baixo. E1 e E2 ganharam um segundo fabricante de bola de borracha natural de cerca de 50 mm. E6 ficou com a norma lida inteira. D7 continua sem medição.

`category` e `name` são decisões de projeto da F2, não de pesquisa.

## Etapas, para repetir em qualquer IA

### 1. Levantamento de características estáticas

Localize bolas de sorteio reais (loterias, fabricantes de máquinas de sorteio) e borrachas maciças comparáveis, preferencialmente entre 40 e 60 mm. Para cada amostra, registre fabricante ou origem, diâmetro, massa, densidade, composição, construção (maciça ou composta), dureza Shore, acabamento, distribuição de massa e momento de inércia, e as tolerâncias declaradas. Separe dado de fabricante, norma, medição e valor derivado. Responda às perguntas E1 a E6.

### 2. Levantamento de movimento e comportamento físico

Para as amostras e materiais da etapa 1, localize estudos de compressão, impacto, quique, atrito, giro e rolamento. Extraia, quando houver: curva força–deformação, rigidez, deformação máxima, histerese, restituição em função da velocidade, tempo de contato, força máxima, efeito da temperatura, impacto em superfícies diferentes (rígida, polímero, borracha), impacto oblíquo, atrito estático e cinético, geração de giro, resistência ao rolamento e arrasto. Registre velocidade, temperatura e superfície de cada ensaio. Não trate restituição ou rigidez como constantes quando os dados mostrarem dependência da velocidade. Responda às perguntas D1 a D9.

### 3. Síntese em uma única bola de sorteio

Com os dados anteriores, sintetize uma única bola de sorteio representativa para o motor. Não reproduza um produto específico e não faça média de materiais ou tamanhos incompatíveis; quando um valor variar com a velocidade, use uma pequena tabela. Apresente um valor para cada campo de `BallProfile`, com unidade, faixa observada, situação e fonte. Termine com a matriz de suficiência (pergunta, evidência, proposta, confiança, bloqueia a F2?, próxima ação) e o veredito para começar a F2.

### 4. Funções e variáveis para o motor de física

Mostre como cada valor da síntese entra nos modelos que o solver já tem (`ElastomerPowerLaw`, `NonPressurized`, `SpeedLUT`, `ExponentialSaturation` e afins) e nas funções de contato, rolamento e aerodinâmica, e quais testes da suíte headless da F2 os valores alimentam. Priorize o que importa num globo: muitos impactos de baixa velocidade, contatos longos, rolamento e giro.
