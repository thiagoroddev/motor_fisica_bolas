# Caderno NotebookLM — roteiro completo de pesquisa

Este roteiro substitui o plano anterior: traz **buscas de fontes para a primeira fase** e **pedidos de pesquisa já redigidos para a segunda fase**. O inventário foi montado a partir de `docs/base-de-dados-pesquisados/01_fisica/01` a `11`, `pendencias_pesquisa.md`, `08_catalogo_bolas.md`, `docs/base-de-dados-pesquisados/02_sintese/01` a `03` e `05_auditoria_validacao.md`.

O escopo principal são as bolas e a física que o simulador precisa: propriedades, ensaios, contato, pressão, voo, atrito e colisões. Os módulos de lançamento e geometria visual também aparecem em seções próprias, porque têm parâmetros no repositório. Constantes definidas por convenção e decisões de implementação do solver não precisam de pesquisa experimental.

O texto anexado com alegações e citações é uma **lista de tópicos a verificar**, não uma fonte de evidência. A pesquisa deve recomeçar pelos documentos originais; não copie valores daquele texto para o caderno como se estivessem confirmados.

## Configuração personalizada das conversas

Se ainda não estiver configurado no NotebookLM, cole este texto em **Configurar as conversas → Personalizado**:

> Atue como assistente de pesquisa técnica para validar propriedades e modelos físicos de bolas esportivas. Responda à pergunta feita usando somente as fontes deste notebook. Vá direto ao ponto e cubra o pedido atual sem introduções genéricas nem revisão de assuntos que não foram perguntados.
>
> Para cada dado numérico, indique a fonte e sua localização (página, seção, tabela ou figura). Informe a bola/modelo, o valor e a unidade, além das condições disponíveis — velocidade ou altura, pressão, temperatura, superfície e umidade. Classifique o dado como requisito de norma, medição experimental, valor derivado ou parâmetro de modelo.
>
> Seja conciso em perguntas pontuais. Para curvas, séries de medições, comparações ou propriedades multicamada, use tabelas com uma linha por medição ou condição. Ao apresentar fórmulas, confira a fonte original, defina as variáveis e informe as hipóteses e limites de validade publicados.
>
> Preserve divergências em separado, com as condições de cada resultado; não tire média nem apresente um valor como universal. Compare somente casos compatíveis. Não invente nem extrapole. Se algo não estiver nas fontes carregadas, diga “não encontrado nas fontes deste notebook”.

Use **Tamanho da resposta: Padrão**. Os pedidos abaixo especificam quando precisam de uma extração extensa em tabela ou de um conjunto de equações.

## Fase 1 — encontrar e adicionar fontes

Execute uma busca por vez. Nesta fase, os pedidos servem somente para localizar documentos a adicionar. Não peça respostas de física, valores, cálculos ou sínteses.

Para cada sugestão, registre título, autores/organização, ano ou versão, tipo de documento e link direto. A busca deve indicar documentos a abrir/adicionar, não entregar conclusões sobre os dados.

### S1 — Regulamentos e métodos oficiais

> Localize as edições oficiais vigentes de regulamentos, manuais de ensaio e normas para bolas de futebol e futsal (FIFA), basquete (FIBA), tênis (ITF), tênis de mesa (ITTF), vôlei indoor e de praia (FIVB), golfe (USGA/R&A), beisebol (MLB/ASTM) e softbol (WBSC/ASTM). Encontre os documentos completos, os anexos de equipamentos e as versões/anos de vigência.

### S2 — Impacto normal, contato e pressão

> Localize estudos experimentais originais sobre impacto normal de bolas esportivas contra superfícies rígidas: tempo de contato, coeficiente de restituição, força, deformação, pressão interna, velocidade e temperatura. Procure também estudos sobre flambagem de bolas ocas, em especial tênis de mesa, e comportamento de bolas pressurizadas cheias e vazias. Priorize artigos completos e relatórios de laboratório com método descrito.

### S3 — Materiais e construção

> Localize medições primárias da construção e dos materiais de bolas esportivas: camadas, espessuras, massas, densidades, módulos elásticos, razão de Poisson e perdas viscoelásticas. Pesquise separadamente bolas ocas pressurizadas, tênis, tênis de mesa, bolas multicamada de golfe/beisebol/softbol e superballs. Inclua patentes para identificar composições históricas, sem tratá-las como medições mecânicas.

### S4 — Aerodinâmica

> Localize medições de túnel de vento, balística ou CFD validado de arrasto, sustentação/Magnus, crise do arrasto, Magnus reverso e decaimento de spin em bolas de futebol, basquete, vôlei, tênis, tênis de mesa, golfe, beisebol, softbol e superball. Procure curvas e dados originais, identificando o modelo físico da bola e as condições do ar.

### S5 — Atrito, pisos e colisões entre bolas

> Localize medições primárias de atrito estático e cinético bola–superfície, restituição tangencial, grip-slip, resistência ao rolamento, comportamento vertical de pisos esportivos e colisões entre duas bolas. Procure os artigos originais e normas de ensaio de pisos; não use tabelas genéricas sem rastreio até a medição.

### S6 — Lançamentos, geometria e referências

> Localize fontes para parâmetros de lançadores de duas rodas e entradas de lançamento, impactos bola–pé/raquete/taco, geometria real de painéis e costuras de bolas e covinhas de golfe. Localize também registros editoriais ou páginas dos editores para verificar título, autoria, ano, volume, páginas e DOI dos trabalhos citados no projeto.

Depois de cada busca, adicione os documentos originais pertinentes. Não carregue resultados de busca como se fossem os artigos, nem relatórios de IA como fontes primárias. Registre a versão e evite duplicatas.

## Fase 2 — pedidos de pesquisa prontos

Envie cada bloco separadamente, depois que as fontes correspondentes estiverem no caderno. Cada ID abaixo deve gerar um relatório próprio. Os pedidos de tabelas são deliberadamente mais longos porque o objetivo é recuperar dados por condição, sem fundir ensaios diferentes.

### A. Especificações e ensaios oficiais

#### P01 — Futebol de campo FIFA

> No manual oficial FIFA vigente para bolas de futebol de campo, levante em tabela: dimensões, massa, pressão e esfericidade; método e condições dos ensaios de quique em temperatura normal e baixa; selos/categorias e faixas de aprovação; altura inicial e de retorno e se ambas são medidas até a base ou o topo; placa/superfície; número de quedas e tolerâncias entre quiques. Transcreva também o método acústico e sua fórmula, se ainda fizer parte do manual. Separe o teste de certificação da bola de qualquer teste de gramado. Confirme no procedimento se a pressão é reajustada antes ou depois do condicionamento a frio.

#### P02 — Futsal FIFA

> No regulamento e manual FIFA vigentes para futsal, extraia em uma tabela os tamanhos e requisitos da bola de jogo: circunferência, massa, pressão, construção indicada e método de quique. Inclua altura de soltura/retorno, superfície, temperatura, pressão de ensaio e tolerâncias. Diferencie os valores da bola de futsal dos ensaios de futebol de campo e de gramado.

#### P03 — Basquete FIBA

> Nos documentos oficiais FIBA vigentes, extraia em tabela os requisitos e o método de ensaio das bolas tamanho 7, 6 e 5: circunferência/diâmetro, massa, material/sulcos, pressão indicada ou exigida, altura de queda e retorno, superfície, ponto de referência da altura (base ou topo), número de medições e tolerâncias. Identifique a edição e a data de vigência. Se houve alteração de regra, registre os limites anteriores em linha separada e indique a edição correspondente.

#### P04 — Tênis ITF

> No Apêndice I e nos métodos oficiais ITF vigentes, faça uma tabela separada para bolas Tipo 1, Tipo 2, Tipo 3 e High Altitude: massa, diâmetro, quique, deformação para a frente e de retorno, faixa de carga e pré-carga, preparação/pré-compressão, tipo pressurizado ou sem pressão e condições de temperatura e umidade. Diga qual leitura é da base da bola. Para o Tipo 1, copie exatamente a linha atual da tabela oficial e resolva a divergência entre versões, citando cada edição. Não infira limites a partir do comportamento esperado da bola.

#### P05 — Tênis de mesa ITTF

> Nos regulamentos e métodos ITTF vigentes para a bola, extraia diâmetro, massa, tolerâncias/esfericidade, material permitido, altura de queda e faixa de quique, bloco/superfície e método de medição. Diga se existe requisito oficial de espessura da parede; se não existir, separe isso das medições experimentais ou de fabricantes. Mencione a antiga bola de 38 mm somente como contexto histórico, com a edição e data da mudança.

#### P06 — Vôlei indoor e de praia FIVB

> Nos documentos FIVB vigentes, compare em uma tabela as bolas indoor e de praia: circunferência, massa, pressão, construção/painéis, esfericidade e condições de laboratório. Extraia método de impacto, força máxima, tempo de contato, altura e retorno quando especificados, fadiga e perda de pressão. Confirme expressamente se há ou não ensaio oficial de quique vertical para cada tipo; não deduza um teste a partir de um requisito de homologação diferente.

#### P07 — Golfe USGA/R&A

> Nas regras oficiais de equipamento USGA/R&A vigentes, extraia os limites da bola e os métodos de diâmetro, massa, velocidade inicial, distância total e simetria: equipamento, velocidade de impacto, temperatura/condicionamento, tolerâncias e amostragem. Se houver bola de calibração e fórmula para ajustar o lançador, transcreva a fórmula e defina cada termo. Separe o COR permitido para a face do taco de qualquer propriedade da bola. Confirme se existe um ensaio oficial de COR da bola contra uma placa rígida e descreva-o somente se estiver no documento normativo.

#### P08 — Beisebol MLB e ASTM

> Compare, sem misturar, os requisitos atuais do Official Baseball Rules da MLB e os métodos ASTM para beisebol. Faça uma tabela de dimensões, massa, construção especificada, ensaio de retorno/COR, velocidade de impacto, superfície-alvo, sensores, condicionamento e edição de cada documento. Esclareça quais números são requisito de jogo e quais pertencem ao método de laboratório ASTM F1887/F1888; não escolha uma condição como substituta da outra.

#### P09 — Softbol WBSC e ASTM

> Nos documentos WBSC vigentes e nas normas ASTM aplicáveis, faça uma tabela por categoria/tamanho de softbol com circunferência/diâmetro, massa, composição, COR, compressão estática e condições de ensaio. Inclua distinções como 0,44/375 e 0,47/300 somente se constarem da fonte primária, e indique método, velocidade, superfície, deflexão, umidade/temperatura e edição da norma.

#### P10 — Comportamento vertical de pisos esportivos

> Na EN 14904 e na norma de ensaio citada para vertical ball behaviour (incluindo BS EN 12235, se for a referência aplicável), informe o limite exato, o método completo, bola usada, altura de queda e retorno, superfície de referência e forma de calcular o percentual. Esclareça se o limite é uma razão de alturas ou uma razão de coeficientes de restituição. Informe a edição vigente e não converta um percentual em outro parâmetro sem identificá-lo como cálculo.

### B. Construção e propriedades dos materiais

#### P11 — Futebol e futsal: camadas da bola

> Para bolas identificadas de futebol de campo e futsal, encontre medições publicadas da construção: massa da câmara/bladder separada da casca, massa e espessura das camadas, materiais (PU/PVC, espuma, tecido, butil/látex), densidade, módulo elástico, razão de Poisson e perdas viscoelásticas. Organize uma tabela por marca/modelo e camada. Diferencie amostra medida, especificação de fabricante e parâmetro efetivo de modelo; não combine densidade de uma amostra com espessura de outra.

#### P12 — Basquete e vôlei: casca e câmara

> Para bolas identificadas de basquete e vôlei indoor/de praia, procure medições de espessura e massa da pele/casca, materiais e camadas, câmara, densidade, módulo elástico, razão de Poisson e perda viscoelástica. Organize por modalidade, tamanho e modelo. Registre método e taxa/frequência de ensaio. Se os documentos só descrevem construção comercial, não apresente essa descrição como propriedade mecânica medida.

#### P13 — Tênis: núcleo e feltro

> Para bolas de tênis identificadas por tipo/modelo, encontre medidas diretas da espessura e massa do núcleo de borracha e do feltro separadamente, raios das camadas, densidade, módulo/rigidez dinâmica, razão de Poisson e amortecimento. Inclua método, temperatura e frequência/taxa do ensaio. Separe dados de fabricante, dados medidos e valores inferidos por massa ou deformação.

#### P14 — Tênis de mesa: casca plástica

> Para bolas atuais de 40 mm identificadas por fabricante/modelo, encontre a espessura da parede medida diretamente (micrômetro, corte ou método equivalente), composição do polímero e ensaios de densidade, módulo de Young e razão de Poisson. Informe método, lote e temperatura. Separe ABS, outros plásticos e celuloide legado; não use espessura calculada a partir da massa como se fosse medição direta.

#### P15 — Golfe, beisebol e softbol: estrutura multicamada

> Para modelos identificados de bola de golfe, beisebol e softbol, levante a estrutura radial: materiais, número de camadas, raio/espessura, massa, densidade, módulo, razão de Poisson e compressibilidade de cada camada quando medidos. Inclua métodos de corte, imagem ou ensaio mecânico. Apresente cada modelo separadamente; não use propriedades de uma bola comercial como universais da modalidade.

#### P16 — Superball maciça

> Para a Super Ball/Zectron e bolinhas maciças comparáveis de 2–5 cm, separe a composição indicada em patente de propriedades realmente medidas. Procure densidade, dureza Shore, módulo de Young, resposta força–deformação, COR versus temperatura (incluindo o estudo de Tamiya, 2010, se for esta a referência correta) e modelo/fabricante. Registre método e amostra; não converta dureza em módulo como se fosse ensaio direto.

#### P17 — Massa radial e momento de inércia das bolas

> Para as bolas do catálogo do projeto — futebol, futsal, basquete, vôlei, tênis, tênis de mesa, golfe, beisebol, softbol e Superball — procure medidas publicadas de massa e momento de inércia. Quando não houver inércia medida, indique quais dados publicados de raios, espessuras, massas e densidades por camada permitem calculá-la. Mantenha separados valor medido, valor derivado por geometria homogênea e valor derivado por camadas; não estime camadas ausentes.

### C. Contato normal, restituição e pressão

#### P18 — Leis de força normal e dissipação

> Compare em tabela as formulações originais de Hertz, Hunt–Crossley, Lankarani–Nikravesh, Flores et al. e Kuwabara–Kono para força normal durante impacto. Para cada uma, transcreva a equação da fonte, defina variáveis/unidades, indique como entra o coeficiente de restituição e a velocidade de chegada, as hipóteses e o intervalo de validade publicado. Inclua também a lei de histerese por potências Nathan–Cross para beisebol. Não corrija equações por conta própria; marque qualquer transcrição que não feche dimensionalmente.

#### P18b — Haron e Ismail (2012): o que foi medido

> Consulte o artigo original de Haron & Ismail (2012). Faça uma tabela de cada bola, superfície e altura/velocidade realmente ensaiada, com COR, método de medição, pressão e temperatura se reportadas. Confirme se o artigo variou pressão ou comparou superfícies (aço versus madeira), e esclareça o significado/unidade dos valores numéricos apresentados. Não interprete altura de queda como velocidade de impacto.

#### P19 — Futebol e futsal: impacto normal

> Para futebol de campo e futsal, encontre dados experimentais primários de impacto normal contra placa/piso rígido, por modelo de bola e condição. Extraia em tabela velocidade pré-impacto, pressão, temperatura, superfície, tempo de contato, COR medido, deformação máxima, força máxima e curvas força–tempo/deformação quando publicadas. Cubra velocidades baixas, médias e altas disponíveis; não converta altura de queda em velocidade sem rotular o cálculo e corrigir o arrasto do ar.

#### P20 — Basquete: impacto normal

> Para bolas de basquete identificadas, reúna medições primárias de tempo de contato, COR, deformação e força em função da velocidade e da pressão, inclusive ensaios próxima da pressão nominal e com pressão muito baixa/vazia. Para cada resultado informe marca/modelo, superfície, altura ou velocidade, temperatura e método usado para calcular o COR. Preserve em linhas distintas os dados de queda e os de impacto com velocidade medida.

#### P21 — Vôlei: impacto normal

> Para bolas indoor e de praia identificadas, reúna dados experimentais de tempo de contato, COR, deformação máxima e força em função da velocidade e da pressão, inclusive pressões próximas de zero se publicadas. Registre superfície rígida, temperatura, modelo, método de medição e incerteza. Não use resultados de piso de areia como se fossem propriedades da bola em placa rígida.

#### P22 — Tênis: impacto normal

> Para bolas de tênis identificadas por tipo e modelo, extraia medições de tempo de contato, COR, deformação e força em função da velocidade, em placa rígida. Separe explicitamente ensaios contra placa de ensaios contra cordas de raquete. Inclua pressão/tipo de bola, feltro novo/usado, temperatura, método e incerteza; forneça pontos medidos, sem interpolar curvas.

#### P23 — Tênis de mesa: impacto e flambagem

> Para bolas de tênis de mesa atuais, extraia dados de impacto normal contra bloco rígido/aço: COR e tempo de contato em função da velocidade, força e deformação máxima, além do limiar de flambagem/afundamento da casca. Informe marca/modelo, material, diâmetro, espessura medida, temperatura e se o ensaio foi contra bloco ou raquete. Separe o regime anterior e posterior à flambagem; não use o quique ITTF como COR intrínseco sem considerar o voo com arrasto.

#### P24 — Golfe: impacto normal

> Para bolas de golfe identificadas, reúna medições de COR, tempo de contato, força máxima e deformação em impactos contra bloco rígido em função da velocidade, incluindo dados em baixa e alta velocidade. Separe os resultados contra face de taco. Informe composição/camadas da bola, temperatura, velocidade medida e método; não confunda COR da bola contra parede com COR da face do taco ou velocidade inicial regulamentar.

#### P25 — Beisebol e softbol: impacto normal

> Para beisebol e softbol, extraia resultados de COR e compressibilidade dinâmica em função da velocidade, além de força/deformação/tempo de contato se publicados. Faça linhas separadas para ensaio MLB contra madeira e ASTM contra aço; identifique taxa/velocidade, construção, umidade, temperatura, método e edição. Para a compressão estática, informe a curva força–deflexão e não a trate como equivalente ao COR dinâmico.

#### P26 — Superball: impacto normal

> Para superballs de 2–5 cm identificadas por modelo, encontre medidas de COR, tempo de contato, força e deformação versus velocidade/altura em superfícies rígidas e madeira. Informe densidade/massa/diâmetro, superfície, temperatura e estado da bola. Separe COR normal de restituição tangencial e indique se a fonte mediu o valor ou apenas o citou.

#### P27 — Restituição e contato em função da pressão

> Faça uma matriz dos estudos que medem COR, tempo de contato e deformação de bolas pressurizadas em função da pressão interna: futebol, futsal, basquete, vôlei e tênis quando houver dados. Para cada bola e cada ponto, informe marca/modelo, pressão manométrica ou absoluta, velocidade/altura, superfície, temperatura e método do COR. Mantenha os resultados por fonte e não preencha pressões sem medição; destaque separadamente ensaios próximos de pressão zero.

#### P28 — Temperatura, pressão e resposta da bola

> Reúna dados medidos de COR e tempo de contato versus temperatura para bolas de tênis e futebol, além de variação da pressão da bola com a temperatura. Informe se a bola foi mantida em volume fixo, recalibrada já fria/quente ou testada logo após o condicionamento; registre duração, temperatura da bola e do ar, pressão e superfície. Separe efeito do gás de efeito viscoelástico somente quando a fonte os medir ou modelar separadamente.

#### P29 — Compressão rápida do gás interno

> Encontre fontes experimentais ou técnicas que validem a relação pressão–volume–temperatura do gás em bolas pressurizadas durante impactos de milissegundos. Informe se o processo observado é isotérmico, adiabático ou politrópico, o expoente medido/usado, a faixa de deformação e o método. Separe pressão absoluta de manométrica e indique limitações de aplicar gás ideal à câmara real.

### D. Cascas pressurizadas e teoria de contato

#### P30 — Vella et al. (2012): indentação de cascas pressurizadas

> Consulte o artigo original de Vella, Ajdari, Vaziri e Boudaoud (2012) e transcreva exatamente as equações 3.5, 3.6, 3.7, 4.8 e 5.1. Defina κ, Y, comprimento elástico, pressão crítica, τ e k₁(τ), com as convenções e unidades do artigo. Esclareça se o carregamento é pontual ou por placa plana. Confira as equações no PDF original, inclusive imagens; se uma expressão não puder ser lida com segurança, diga qual e não a reconstrua de memória.

#### P31 — Reissner e Pogorelov: casca sem/baixa pressão

> A partir das fontes originais de Reissner e Pogorelov e dos refinamentos publicados, extraia as leis de força–indentação para pequena e grande deformação de cascas esféricas, constantes numéricas, definições de E, ν, t e R, e limites dos regimes. Informe a geometria de indentação e se cada resultado vale para carga pontual ou placas. Compare constantes somente quando as normalizações forem idênticas.

#### P32 — Placas planas e modelos compactos de casca

> Nos trabalhos originais de Couturier, Vella e Boudaoud (2022) e Sun & Paulose (arXiv:2103.06307), extraia as fórmulas de força/rigidez relevantes para uma esfera pressurizada entre placas planas e as expressões compactas em função da pressão. Defina deslocamento total versus deslocamento por contato, raio, pressão e rigidez. Separe resultados de esfera, elipsoide e cilindro; indique hipótese e equação exata de cada fonte.

#### P33 — Georgallas e Landry (2016): modelo de bola pressurizada

> Consulte o artigo original de Georgallas e Landry (2016). Transcreva a equação final do COR exatamente como publicada, defina cada símbolo e unidade e explique todas as colunas da tabela de parâmetros, em especial “B·G”. Liste hipóteses, dados de ajuste, alturas/velocidades e modelos de bola. Confira a equação contra o PDF original; não a inverta nem a corrija se houver erro aparente — descreva a inconsistência e a evidência.

### E. Aerodinâmica

#### P34 — Arrasto de bolas de futebol

> Para bolas de futebol de campo e futsal de modelos diferentes — incluindo Tango 12, Teamgeist, Jabulani, Brazuca e outros modelos medidos — extraia curvas experimentais de Cd versus velocidade ou Reynolds. Faça uma tabela de pontos publicados por modelo com diâmetro, painéis/costuras, velocidade, Re, Cd, ar e método. Para ajustes empíricos, transcreva os parâmetros publicados (como a, vc, vs, bmin, bmax, vmin e vmax) e diga quais são medidos e quais são ajustados. Não una as curvas de bolas diferentes.

#### P35 — Arrasto de basquete e vôlei

> Encontre medições de túnel de vento de Cd(Re) ou Cd(v) de bolas de basquete e vôlei indoor/de praia, priorizando 3–20 m/s. Apresente os pontos experimentais em tabela, com modelo, diâmetro, Re, velocidade, Cd, rotação, ar, superfície da bola e incerteza. Informe se a crise do arrasto foi observada e a faixa de Re. Não complete a curva com valores de outras modalidades.

#### P36 — Arrasto de tênis e tênis de mesa

> Encontre curvas ou pontos medidos de Cd(Re) para bolas de tênis e tênis de mesa. Informe modelo, tipo/feltro e condição de uso no tênis, diâmetro, velocidade/Re, Cd, túnel ou método de trajetória, propriedades do ar e incerteza. Separe o efeito de feltro novo/usado e registre se a faixa de velocidades da sala alcança alguma crise do arrasto.

#### P37 — Arrasto de golfe

> Compare Cd(Re) medido para bolas de golfe com covinhas e esferas lisas equivalentes. Extraia pontos de curva, velocidade, Re crítico, diâmetro, número/profundidade/distribuição das covinhas e condições do ar. Separe túnel de vento e trajetória de voo, e não trate uma bola comercial como representante de todos os padrões de covinhas.

#### P38 — Arrasto de beisebol, softbol e superball

> Localize dados medidos de Cd(Re) ou Cd(v) para beisebol, softbol e superballs. Faça linhas separadas por tipo/modelo e método, com diâmetro, velocidade, Reynolds, Cd, costuras/rugosidade, rotação e propriedades do ar. Se uma modalidade não tiver curva primária nas fontes, marque “não encontrado”; não transfira o Cd de uma esfera lisa sem identificá-lo como aproximação teórica.

#### P39 — Efeito Magnus em bolas de futebol

> Para modelos de futebol medidos em túnel de vento ou trajetória, extraia a curva de CL versus parâmetro de spin S, com modelo de bola, Re, velocidade, rotação/eixo, painel/costura e incerteza. Inclua a tabela de Kiratidis & Leinweber (2018), se disponível, e confira diretamente o valor correspondente a S = 0,31. Separe pontos medidos de fórmulas ajustadas e não avalie um ponto somente substituindo numa fórmula sem citar a fonte.

#### P40 — Efeito Magnus em tênis e tênis de mesa

> Encontre curvas e pontos medidos de CL(S) para bolas de tênis e tênis de mesa. Informe tipo/modelo, feltro/raquete quando relevante, Re, velocidade, spin, eixo e método. Faça uma tabela por modalidade e distinga força aerodinâmica no voo de spin criado durante o impacto.

#### P41 — Efeito Magnus em golfe e beisebol

> Extraia curvas ou pontos publicados de CL(S) para bolas de golfe e beisebol, incluindo os modelos Sawicki–Hubbard–Stronge e medições de Nathan quando pertinentes. Informe modalidade, bola, Re, velocidade, spin, orientação das costuras/covinhas e incerteza. Separe relações lineares por faixa de ajustes extrapolados.

#### P42 — Efeito Magnus em basquete e vôlei

> Procure medições de CL(S) para bolas de basquete, vôlei e Superball. Apresente os pontos experimentais e condições em tabela por modelo, com Re, velocidade, spin e eixo. Se não houver medição primária, diga isso explicitamente e não atribua a essas bolas uma curva genérica de outra esfera.

#### P43 — Saturação do coeficiente de sustentação

> No trabalho original de Robinson & Robinson sobre lift saturation, transcreva a relação publicada de CL com S e seus limites, faixa experimental, tipo de esfera, Reynolds, rotação e condições. Esclareça se a fórmula saturante usada no projeto aparece no artigo ou é uma aproximação posterior. Não atribua autoria a um modelo sem confirmar o texto original.

#### P44 — Magnus reverso

> Em estudos primários sobre inverse Magnus, identifique as condições em que CL fica negativo: faixa de Reynolds, rugosidade/costura, parâmetro de spin, direção de rotação e método de observação. Separe esferas lisas de bolas esportivas. Informe se há dados diretamente aplicáveis a futebol ou vôlei e não extrapole a janela experimental.

#### P45 — Decaimento do spin no voo

> Reúna medições do decaimento de rotação no ar para futebol, beisebol, tênis, tênis de mesa e golfe. Faça uma tabela por estudo/modelo com spin inicial, velocidade, distância/tempo, rotação final e método. Se a fonte publicar τ, percentual por segundo ou percentual por metro, mantenha a grandeza original e indique a conversão apenas em coluna separada. Investigue especificamente se os valores publicados para tênis e tênis de mesa são compatíveis nas mesmas condições.

### F. Atrito, pisos e rolamento

#### P46 — Matriz de atrito bola–superfície

> Monte uma matriz apenas com medições primárias de atrito entre as bolas do catálogo (futebol, basquete, vôlei, tênis, tênis de mesa, golfe e Superball) e concreto, madeira de quadra, vidro e aço. Separe coeficiente estático, cinético/deslizante e razão tangencial/normal durante impacto. Para cada célula, indique modelo da bola, acabamento/estado seco ou úmido, rugosidade, carga, velocidade, método e fonte. Célula sem medição rastreável deve ficar “não encontrado”; não use faixas típicas de compilados.

#### P47 — Restituição tangencial e grip-slip

> Nos trabalhos originais de Rod Cross sobre grip-slip e quique de bolas com spin, extraia os valores medidos de restituição tangencial ex, atrito/razão tangencial-normal e mudança de velocidade angular para Superball, tênis e outras bolas efetivamente ensaiadas. Inclua ângulo, velocidade normal/tangencial, spin incidente, superfície e estado de grip/slip. Para o estudo de incidência quase normal, transcreva a inclinação do gráfico e as variáveis dos eixos.

#### P48 — Rigidez tangencial de Mindlin

> Na fonte original de Mindlin e em uma referência técnica de contato DEM, extraia a relação entre rigidez tangencial kt e normal kn, as hipóteses de contato e a dependência da razão de Poisson. Verifique o limite ν → 0,5 e diga se o fator 2/3 se refere à razão de rigidezes, à carga normal ou a outra normalização. Não use documentação de software como única fonte da derivação.

#### P49 — Resistência ao rolamento e pressão

> Encontre medições da resistência ao rolamento e do torque de giro de bolas em piso duro, incluindo bolas infláveis em função da pressão. Extraia μr/Crr e, quando disponível, o coeficiente de resistência ao giro μgiro, além de pressão, velocidade, tipo de piso, inclinação/desaceleração, massa e raio. Verifique se há uma lei de potência μr(p), com expoente e intervalo medido. Separe esses parâmetros de atrito de deslizamento e de restituição tangencial.

#### P50 — Propriedades mecânicas e rugosidade das superfícies

> Para concreto liso, piso de madeira suspenso de quadra, vidro e aço de ensaio, procure fontes sobre módulo/rigidez, amortecimento ou resposta de impacto do sistema, e rugosidade superficial Ra. Separe propriedades do material base (por exemplo, módulo do vidro) da resposta do conjunto instalado (por exemplo, madeira sobre apoios). Informe método, direção de medição e faixa; não atribua a um piso composto o módulo do material de uma camada.

### G. Colisões entre bolas

#### P51 — Impacto direto bola–bola

> Encontre medições ou modelos validados para colisões entre duas bolas, frontal e oblíqua, incluindo pares de materiais/massas diferentes e o caso de basquete com tênis empilhadas. Extraia velocidades antes/depois, spin, COR do par, atrito, deformação e condições. Compare com as fórmulas de massa/raio efetivos e molas em série somente quando a fonte permitir. Não substitua o COR do par pela média dos CORs individuais sem evidência.

#### P52 — Colisão oblíqua de bolas empilhadas (Kajiyama)

> Localize o artigo original de Kajiyama citado no projeto. Confirme título, periódico e ano; transcreva a equação publicada de velocidade/alcance para a colisão oblíqua de bolas empilhadas e descreva a sequência de colisões usada na derivação. Defina massas, ângulo e restituição e verifique se o fator é 2(1+e) ou 4(1+e). Separe a equação publicada de qualquer conferência algébrica externa.

### H. Entradas de lançamento e implementos

#### P53 — Lançador de duas rodas

> Para máquinas lançadoras de duas rodas usadas com tênis e beisebol, encontre equações e medições da velocidade linear e do spin de saída em função do raio, rotação das rodas e diferença de velocidades. Extraia eficiências de transferência e deslizamento por tipo/modelo de bola, com velocidade, spin e método medidos. Separe o modelo cinemático ideal dos fatores empíricos.

#### P54 — Velocidades e spins iniciais de lançamento

> Para as entradas de lançamento previstas no projeto (arremesso leve/casual/forte e arremesso de basquete), encontre faixas medidas de velocidade de soltura e spin da bola. Faça tabela por gesto/modalidade e nível de prática, com amostra, método de captura, tipo/modelo de bola e definição do eixo de spin. Não misture velocidade da mão/corpo com velocidade da bola no instante de soltura.

#### P55 — Chute: transferência pé–bola

> Para chute de futebol, reúna medições de velocidade do pé e da bola imediatamente antes/depois do impacto, razão de velocidades, massa efetiva equivalente, restituição, tempo de contato e spin gerado em impactos fora do centro. Informe massa/tamanho da bola, região do pé, velocidade, ângulo, pressão e método. Separe medições diretas de valores inferidos por modelo.

#### P56 — Raquete de tênis

> Para raquetes de tênis identificadas, encontre massa, comprimento, centro de massa e momentos de inércia com eixos explicitamente definidos. Extraia também massa efetiva no ponto de impacto, coeficiente de restituição bola–cordas, atrito/rotação e duração do contato, com posição de impacto e condições. Não apresente swingweight como momento de inércia sem declarar o eixo e a distância ao ponto de referência.

#### P57 — Raquete de tênis de mesa

> Para raquetes/paddles de tênis de mesa identificadas, encontre massa, dimensões, centro de massa e momentos de inércia, definindo cada eixo em relação à lâmina e ao cabo. Extraia restituição, atrito e transferência de spin bola–borracha/esponja, distinguindo borracha lisa de aderente. Marque “não encontrado” quando a literatura não medir diretamente a grandeza.

#### P58 — Taco de beisebol

> Para tacos de beisebol de madeira e alumínio, encontre massa, comprimento, centro de massa, momento de inércia, centro de percussão/ponto doce e dados de colisão com bola. Transcreva definições e fórmulas de eficiência de colisão q e BPF, com parâmetros e condições medidos. Separe propriedades do taco de COR da bola e efeitos normativos da liga.

#### P59 — Driver de golfe

> Para drivers de golfe identificados, encontre massa da cabeça, massa efetiva, dimensões, momento de inércia quando publicado, COR/characteristic time da face e velocidades medidas de cabeça e bola. Defina smash factor e informe faixa medida e método. Separe limites oficiais da face de valores típicos de jogadores/equipamentos.

### I. Geometria visual das bolas

#### P60 — Painéis de futebol

> Para os modelos de futebol que aparecem no projeto, encontre diagramas técnicos ou descrições do padrão real de painéis, número/formato, posição das costuras e dimensões relativas. Separe o padrão clássico de 32 painéis de desenhos modernos; forneça fonte de fabricante, patente ou artigo. Não infira a geometria tridimensional apenas de uma fotografia em perspectiva.

#### P61 — Linhas da bola de basquete

> Encontre uma definição geométrica ou construção documentada das linhas de uma bola de basquete de oito gomos: os círculos máximos e as duas curvas laterais. Forneça equações paramétricas ou construção esférica, orientação e proporções/ângulos medidos. Diferencie curva exata publicada de aproximação visual; inclua largura/profundidade de sulco somente com fonte dimensional.

#### P62 — Costuras de tênis e beisebol

> Encontre modelos paramétricos publicados para a costura de tênis e beisebol sobre uma esfera e os parâmetros que reproduzem bolas reais. Para a curva x=a cos t+b cos 3t, y=a sin t−b sin 3t, z=2√(ab) sin 2t ou alternativas, informe razão b/a/A medida ou documentada por modalidade. Acrescente largura e altura/profundidade da costura/pontos com fonte e modelo; não escolha parâmetros só por semelhança visual.

#### P63 — Covinhas de golfe

> Para bolas de golfe comerciais identificadas, encontre número de covinhas, diâmetro, profundidade, perfil e padrão de distribuição. Use modelos atuais representativos, mas registre cada modelo separadamente. Diferencie dados publicados pelo fabricante de medições independentes e não trate uma contagem única como padrão universal.

### J. Ar de referência e auditoria bibliográfica

#### P64 — Propriedades do ar

> Em fontes técnicas primárias/de referência, confirme densidade, viscosidade dinâmica e cinemática do ar seco a 20 °C e 1 atm, além das equações para variar esses valores com temperatura e pressão na faixa de uma sala. Informe composição/umidade assumida, unidades e incerteza. Encontre também a massa adicionada de uma esfera acelerando no ar, seu coeficiente e as condições em que esse modelo é válido. Separe valores convencionais de valores medidos na sala.

#### P65 — Conferência bibliográfica das fontes usadas

> Use a lista de referências do projeto apenas como checklist de candidatos e verifique cada entrada, sem omitir livros, artigos, normas, relatórios, patentes ou sites citados. Para cada uma, organize tabela com citação recebida, título original exato, autores completos, periódico/conferência/editora, ano, volume, fascículo, páginas ou número de artigo, DOI/link do editor e status de confirmação. Inclua também os estudos citados nos relatórios de pesquisa deste caderno. A lista é pista para localizar documentos, não evidência para confirmar uma afirmação. Se a referência for ambígua ou não localizada, informe isso sem completar metadados por inferência.

### P66 — Bolas previstas para versões futuras (opcional)

> Para as bolas marcadas como futuras no catálogo — squash, críquete, lacrosse, handebol, sliotar, rúgbi/futebol americano, futebol de praia e bolas de iniciação ao tênis — encontre especificações oficiais e medições primárias dos mesmos campos do catálogo: diâmetro/circunferência, massa, construção, pressão, restituição/tempo de contato, aerodinâmica e atrito. Faça uma linha por modalidade e registre “não encontrado” para dados sem fonte. Este levantamento é opcional e não deve atrasar a validação das bolas principais.

## Conferência de cobertura do repositório

| O que o simulador usa | Pedidos |
|---|---|
| Normas, dimensões, massa, pressão e ensaios de cada bola | P01–P10 |
| Camadas, materiais, massa radial e inércia | P11–P17 |
| Contato normal, restituição, deformação, pressão e temperatura | P18–P29 |
| Casca, gás e equações de contato pressurizado | P30–P33 |
| `C_d(Re)`, `C_L(S)`, Magnus reverso e decaimento do spin | P34–P45 |
| Atrito, restituição tangencial, piso e rolamento | P46–P50 |
| Colisão bola–bola | P51–P52 |
| Velocidades de lançamento e parâmetros de implementos | P53–P59 |
| Geometria real de painéis, costuras e covinhas | P60–P63 |
| Ar de referência, referências completas e catálogo futuro | P64–P66 |

Gravidade convencional, conversões SI, geometria ideal de esfera, fórmulas de massa/inércia derivadas de camadas conhecidas, integração numérica, CCD e rotinas de shader são convenções, deduções ou decisões de implementação do projeto; não viram pedidos de busca de propriedades experimentais.
