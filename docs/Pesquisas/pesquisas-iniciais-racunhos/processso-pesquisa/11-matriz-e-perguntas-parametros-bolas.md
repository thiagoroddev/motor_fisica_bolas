# Inventário e perguntas para completar os parâmetros publicados das bolas

## O que já existe e o que ainda falta

**Existe uma tabela parcial, não uma tabela completa para todas as bolas.** [02 — Dados normativos](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/02-dados-normativos-confirmados.md) e [07 — Consulta rápida](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/07-consulta-rapida.md) concentram faixas regulamentares e algumas fórmulas/resultados. O [registro P01–P65](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/05-registro-dados-respostas.md) distribui medidas e dados por pergunta. Isso ainda não constitui uma ficha por bola que reúna identidade, massa, dimensões, pressão, camadas/materiais, distribuição de massa, contato normal/oblíquo e aerodinâmica.

O escopo principal identificado nos documentos é: futebol de campo, futsal, basquete, vôlei indoor, vôlei de praia, tênis, tênis de mesa, golfe, beisebol, softbol e superball. As respostas normalmente tratam de amostras/modelos diferentes; “tem dados para a modalidade” não quer dizer que esses dados caracterizem a bola-alvo do simulador.

## Matriz de cobertura atual

“Parcial” significa que há pelo menos um dado publicado em resposta/tema, mas ele não cobre todas as propriedades, velocidades, variantes ou modelos. “Ausente/incompleto” significa que não se encontrou uma ficha rastreável que complete o campo; não é prova de que nenhum estudo no mundo exista.

| Bola / variante | Regra: massa/dimensão/pressão | Construção, materiais e massa radial | Momento de inércia | Contato normal / COR | Contato oblíquo / atrito | Aerodinâmica | Estado |
|---|---|---|---|---|---|---|---|
| Futebol de campo | Coberto em parte pela regra IFAB; critérios FIFA são outro conjunto | Parcial (P11; poucos modelos) | Sem ficha completa (P17) | Parcial por modelo/condição (P19, P27) | Parcial e dependente da superfície (P46–P49) | Parcial por modelo (P34, P39) | Completar por modelo identificável |
| Futsal | Regra e quique normativo registrados | Construção/camadas incompletas | Sem ficha completa | Alguns dados/valores derivados, sem curva comum (P19) | Sem matriz por superfície | Aerodinâmica específica escassa | Completar parâmetros publicados por modelo |
| Basquete tamanho 7 | Regra FIBA 2026 registrada | Parcial; parâmetros ajustados não são universais (P12) | Sem ficha completa (P17) | Parcial, amostras/pressões diferentes (P20) | Sem ficha sistemática | Arrasto parcial; lift de bola oficial não tem curva completa (P35, P42) | Completar construção e dados dinâmicos |
| Vôlei indoor | Regra FIVB registrada | Parcial/limitado (P12) | Sem ficha completa | Parcial por modelo e velocidade (P21) | Sem matriz por par bola-piso | Dados aerodinâmicos publicados, mas incompletos por modelo (P35, P42) | Completar modelo e curvas |
| Vôlei de praia | Regra FIVB registrada | Construção incompleta | Sem ficha completa | Menos dados que indoor | Sem matriz por superfície | Curvas por modelo incompletas | Manter separado do indoor |
| Tênis (tipos ITF) | Regras por tipo registradas | Parcial; incompatibilidade de módulos a conferir (P13) | Sem ficha completa | Curva de impacto publicada para condição/modelo específico (P22) | Estudos grip-slip existentes, sem matriz completa (P47–P49) | Arrasto/Magnus parcial e específico ao feltro/estado (P36, P40) | Não combinar tipos/estado de feltro |
| Tênis de mesa ITTF | Regra registrada; amostras comerciais diferem (P05) | Parede genérica medida; não completa DHS/Nittaku (P14) | Sem ficha completa | Dados DHS/Nittaku por velocidade (P23) | Parcial em estudos de quique oblíquo | Dados de arrasto por condição, não ficha de modelo completa | Identificar polímero e modelo |
| Golfe | Limites USGA/R&A registrados | Modelo FE multicamada disponível (P15), não universal | Sem ficha completa | Conflito entre séries e condições (P24) | Poucos dados por superfície (P46, P49) | Dados de arrasto/lift e padrões específicos (P37, P41, P63) | Separar modelos e tipo de impacto |
| Beisebol | Faixas WBSC registradas | Construção descrita; parâmetros de camadas incompletos (P15) | Sem ficha completa | Dados ASTM/bola-taco em protocolos distintos (P25) | Parcial por orientação/condição (P47) | Dados por orientação de costura e modelo (P38, P41) | Curvas dependem de costura/modelo |
| Softbol fast pitch 12 in | Faixas e COR condicional registrados | Camadas/materiais incompletos | Sem ficha completa | Limites de COR condicionados à categoria; poucos dados de curva | Sem matriz publicada completa | Dados aerodinâmicos pontuais; sem base universal (P38) | Distinguir categoria e costura |
| Superball / bola-pula | Sem especificação universal; a bola de 30 mm do catálogo não está identificada por fabricante | Materiais/densidade apenas para amostras distintas | Sem ficha para o alvo do catálogo | Várias amostras Cross, diâmetros diferentes (P16, P26) | Resultados de algumas amostras (P47) | Dados de voo insuficientes (P42) | Buscar produto/família de 30 mm, sem transferir dados de 43–60 mm |

## Como usar as perguntas

As perguntas abaixo completam as **fichas estruturais e de referência** das bolas: identificação, dimensões, massa, pressão, construção, camadas, materiais, distribuição de massa/inércia e geometria superficial. Elas não substituem as consultas por fenômeno em [09](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/09-perguntas-refeitas-com-fontes.md), que tratam de impacto, atrito, aerodinâmica e implementos. A [fila revisada de pendências](../../base-de-dados-pesquisados/01_fisica/pendencias_pesquisa.md) é o controle de prioridade: os itens já sintetizados (P30, P32, P43 e P52) não precisam ser pesquisados de novo.

Para cada lacuna ainda aberta, use primeiro **Busca de fontes** no campo de pesquisa do NotebookLM, conforme as consultas do arquivo [10](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/10-pesquisas-de-fontes-notebooklm.md). Importe as referências úteis. Em seguida, selecione apenas as fontes novas pertinentes à bola/P-ID e use a pergunta de **Extração** do arquivo [09](Pesquisas/pesquisas-iniciais-racunhos/processso-pesquisa/09-perguntas-refeitas-com-fontes.md). A resposta pode ser uma tabela: uma linha por modelo/amostra e uma por camada quando necessário. Não rode todas as perguntas em bloco se uma linha da matriz já estiver coberta por uma fonte adequada.

Em toda resposta: cite referência completa e localização (página/seção/tabela/figura); preserve unidade, incerteza, variante e ano; classifique como regra, dado declarado por fabricante, medição, valor derivado ou parâmetro calibrado. Use “não consta nesta fonte” quando ausente. Não complete por analogia nem solicite ensaios do usuário. Para inércia derivada, só calcular se a fonte publicar massa e geometria radial suficientes; mostrar fórmula e hipótese.

## Futebol de campo

**Busca de fontes**

> Localize documentação e estudos de bolas de futebol de campo identificadas por fabricante, modelo e ano, com massa, diâmetro/circunferência, tolerâncias, pressão, materiais e camadas, espessura/raio e massa/densidade por camada, câmara, painéis, costuras, textura e momento de inércia. Priorize regras/manuais oficiais, artigos e teses com amostra identificável e ficha técnica do fabricante. Separe regra IFAB, selo FIFA e especificação comercial; liste as fontes e quais campos cada uma cobre.

**Extração**

> Para cada modelo coberto pelas fontes selecionadas, extraia uma ficha estática: identificação/ano; regra e categoria; massa e dimensões com tolerância; pressão; camadas e materiais; espessura/raio/massa/densidade por camada; construção da câmara; número e geometria documentada de painéis/costuras/textura; momento de inércia medido ou dados suficientes para derivá-lo. Cite localização, método, incerteza e classificação de cada campo. Não misture modelos nem limites IFAB com homologação FIFA.

## Futsal

**Busca de fontes**

> Localize regulamentos, fichas técnicas e estudos de bolas de futsal identificadas por marca/modelo e tamanho. Busque massa, diâmetro/circunferência, tolerâncias, pressão, estrutura de baixa restituição declarada, materiais/camadas, espessura, câmara, densidade e momento de inércia. Informe exatamente quais variantes cada fonte descreve; não transfira construção de bola de campo.

**Extração**

> Para cada modelo/tamanho de futsal nas fontes, liste em tabela identificação; massa/dimensão/tolerância; pressão e requisito normativo aplicável; construção, materiais, camadas/espessuras e câmara; propriedades físicas publicadas e método; inércia medida ou derivável apenas com dados radiais publicados. Marque a origem do valor e cite página/tabela/ficha técnica. Não trate um quique normativo como propriedade universal do material.

## Basquete

**Busca de fontes**

> Localize documentação de bolas de basquete identificadas, priorizando tamanho 7 e separando tamanhos 6/5. Busque massa, circunferência/diâmetro, pressão, tolerâncias, material da cobertura/carcaça/câmara, número e perfil de canais, profundidade/largura se publicados, espessuras/densidades, massa radial e momento de inércia. Inclua regras FIBA e fichas/modelos de fabricante; identifique bolas de brinquedo separadamente.

**Extração**

> Por modelo e tamanho de basquete, extraia identificação; massa, dimensões/tolerâncias e pressão; materiais e estrutura de cobertura/carcaça/câmara; espessuras/densidades/camadas publicadas; geometria dos canais e textura documentada; momento de inércia medido ou derivável com dados publicados. Indique se cada valor é regra, ficha do fabricante, medição, cálculo ou modelo. Não una tamanhos nem use parâmetro de brinquedo como tamanho oficial.

## Vôlei indoor

**Busca de fontes**

> Localize regras FIVB, fichas e estudos de bolas indoor identificadas por modelo (por exemplo V200W, MVA200, V5M5000 quando realmente presentes na fonte). Busque massa/dimensões/tolerâncias, pressão, materiais e construção de painéis, camadas, espessuras, câmara, massa radial e inércia. Não inclua bolas de praia como se fossem indoor.

**Extração**

> Para cada modelo indoor, liste em tabela fabricante/modelo/ano; massa, circunferência/diâmetro e tolerância; pressão permitida/declarada; painelamento, costuras/textura; materiais, camadas, espessuras e dados de massa/densidade radial; inércia medida ou calculável a partir de dados publicados. Cite fonte e localização e mantenha separadas regra FIVB, declaração de fabricante e medição.

## Vôlei de praia

**Busca de fontes**

> Localize fontes específicas de bolas de vôlei de praia identificadas por marca/modelo, com regra FIVB, massa, circunferência/diâmetro, pressão, materiais, construção de painéis, espessuras, câmara, densidade e momento de inércia. Não substitua por dados de vôlei indoor; se os estudos não informarem camadas ou inércia, registre essa lacuna.

**Extração**

> Por modelo de vôlei de praia, extraia identificação, massa/dimensão/tolerância, pressão regulamentar e declarada, painelamento/costuras/textura documentada, materiais/camadas/espessuras e quaisquer dados publicados de densidade/massa radial e inércia. Separe declarações comerciais de medições e não use informação do modelo indoor como equivalente.

## Tênis de campo

**Busca de fontes**

> Localize documentos ITF e fontes de bolas de tênis identificadas por tipo, marca/modelo e estado do feltro. Busque massa/diâmetro/tolerâncias, classificação pressurizada ou pressureless, pressão se publicada, núcleo de borracha, espessura/massa do feltro, materiais, densidades, distribuição de massa e momento de inércia. Separe tipos ITF e estado novo/usado.

**Extração**

> Para cada tipo/modelo e estado do feltro, informe massa/dimensão/tolerância e requisito ITF; pressão/condição de fabricação se publicada; composição, massa e espessura de núcleo e feltro; propriedades mecânicas e método; distribuição radial de massa e inércia medida ou derivável com dados publicados. Identifique amostra, temperatura e método, quando constarem; não combine tipos ou feltros diferentes.

## Tênis de mesa

**Busca de fontes**

> Localize fontes de bolas ITTF de 40 mm identificadas por fabricante/modelo/lote e polímero (ABS, outros plásticos; separar celuloide legado). Busque massa, diâmetro, tolerâncias, espessura de parede medida diretamente, material, densidade, emenda, construção e momento de inércia. Priorize estudos com método e amostra; não associe amostra genérica a DHS/Nittaku sem confirmação.

**Extração**

> Para cada bola, extraia marca/modelo/lote, polímero, massa e diâmetro; faixa normativa versus medida do lote; espessura direta da parede com método/incerteza; materiais e propriedades declaradas/medidas; emenda/construção; dados publicados suficientes para inércia. Separe espessura medida de espessura calculada e cite a localização de cada valor.

## Golfe

**Busca de fontes**

> Localize fontes de bolas de golfe comerciais identificadas por fabricante/modelo e número de peças, incluindo a bola de calibração normativa quando pertinente. Busque massa/diâmetro, materiais e dimensões radiais de núcleo/mantas/capa, densidade/massa por camada, momento de inércia, contagem e geometria de covinhas. Separe ficha do fabricante, medição independente, bola de calibração e modelo FE.

**Extração**

> Por cada modelo de golfe, faça ficha com massa/diâmetro e limites USGA/R&A; número e dimensões de camadas, materiais, raio/espessura/massa/densidade por camada; número, perfil e dimensões de covinhas; inércia medida ou derivável dos dados publicados. Marque cada campo como regulamentar, fabricante, medido, derivado ou calibrado em modelo FE. Não trate um padrão de covinhas como universal.

## Beisebol

**Busca de fontes**

> Localize regras e fontes de bolas de beisebol identificadas por liga e modelo (MLB, NCAA e outras). Busque massa/dimensões/tolerâncias, construção de núcleo/fios/capa, materiais e propriedades por camada, altura/forma/número de costuras, massa radial e momento de inércia. Identifique diferenças regulamentares de liga e bola.

**Extração**

> Para cada bola de beisebol identificada, extraia liga/modelo/ano; massa, circunferência/diâmetro e tolerâncias; núcleo, fios, capa e materiais; espessura/densidade/massa radial se publicados; geometria/número/altura das costuras; inércia medida ou derivável apenas com dados publicados. Cite página/tabela/ficha técnica e separe requisitos da liga de medidas da amostra.

## Softbol

**Busca de fontes**

> Localize fontes para bolas de softbol por fast pitch/slow pitch, categoria, liga e tamanho (12 in; pesquisar 11/10 in apenas quando cobertas). Busque regra e certificação, massa/circunferência, materiais/camadas, núcleo, costura, compressão nominal se publicada, densidade e momento de inércia. Não transfira medidas do beisebol.

**Extração**

> Por categoria, tamanho e modelo de softbol, registre massa/dimensão/tolerância, certificação e regra aplicável; construção/camadas/materiais, núcleo/capa, espessuras e densidades; costura e dimensões publicadas; distribuição de massa e inércia medida ou calculável com dados publicados. Mantenha fast pitch, slow pitch e tamanhos em linhas separadas e cite cada fonte.

## Superball / bola-pula

**Busca de fontes**

> Localize fontes de superballs maciças de 2–5 cm, especialmente produtos/amostras próximas de 30 mm. Identifique fabricante/modelo/composição (incluindo Super Ball/Zectron apenas quando a fonte confirmar). Busque massa, diâmetro, densidade, dureza/módulos medidos, construção homogênea ou camadas, momento de inércia e especificação do fabricante. Diferencie patentes/composição declarada de caracterização experimental; não transfira dados de 43–60 mm para 30 mm.

**Extração**

> Para cada superball identificada, registre marca/modelo, diâmetro, massa, densidade, composição, dureza/propriedades mecânicas e método, construção, inércia medida ou derivável e fonte. Separe rigorosamente tamanhos de 30, 43, 46 e 60 mm. Se não houver ficha para o alvo de 30 mm, deixe os campos em aberto e diga que valores de outras amostras não são transferíveis.
