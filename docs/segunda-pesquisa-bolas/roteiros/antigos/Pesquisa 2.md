# Plano revisado — NotebookLM para bolas e física

## Objetivo e limite do caderno

**Nome sugerido:** Calibração Física — Bolas, Contato e Voo

O caderno deve reunir fontes para validar propriedades e modelos físicos de bolas esportivas, com atenção às condições de ensaio. Geometria visual de costuras e covinhas fica fora deste caderno; se ainda for necessária, pesquisar em um caderno separado.

## O que foi simplificado

O material inicial repetia instruções de rigor em cada bloco, misturava busca de fontes com pedidos de análise, juntava muitos assuntos numa pergunta e criava uma auditoria bibliográfica que voltava a procurar referências já pedidas nas partes temáticas. O novo fluxo separa as duas tarefas do NotebookLM:

1. **Descobrir e adicionar fontes.** As instruções dizem apenas o que pesquisar e que tipo de documento encontrar. Não pedem respostas científicas, cálculos nem sínteses.
2. **Perguntar com as fontes carregadas.** Fazer uma pergunta específica por grandeza ou afirmação. Usar uma solicitação maior somente quando o resultado desejado for uma tabela de dados, uma curva ou um conjunto de equações.

As regras de citação e tratamento de divergências ficam num protocolo comum, em vez de serem copiadas em todas as etapas.

---

## Fase 1 — Encontrar fontes

### Instrução geral para a pesquisa de fontes

Use este texto uma vez como orientação do caderno. Depois, pesquise cada pacote temático separadamente, usando o respectivo pedido curto.

> Encontre documentos e fontes para o tema indicado na consulta. Nesta etapa, apenas localize e sugira fontes para adicionar ao notebook. Não responda às questões de física, não extraia nem compare valores, não faça cálculos, não sintetize resultados e não tente resolver divergências entre estudos. Priorize regulamentos e manuais oficiais, normas de ensaio, artigos científicos originais e relatórios técnicos com método experimental descrito. Para cada sugestão, mostre título, autores ou organização, ano/versão, tipo de documento e link direto. Não sugira resumos gerados por IA como evidência.

### Pacotes de pesquisa

Execute um pacote por vez. Os textos abaixo são buscas de fontes, não perguntas para responder.

**1. Regulamentos e métodos oficiais das bolas**

> Encontre regulamentos vigentes, manuais de ensaio e normas oficiais que especifiquem as bolas e seus testes: FIFA/futsal, FIBA/basquete, ITF/tênis, ITTF/tênis de mesa, FIVB/vôlei, USGA/R&A/golfe, MLB ou normas ASTM para beisebol e WBSC ou normas ASTM para softbol. Priorize o documento oficial completo e suas versões mais recentes.

**2. Impacto normal, contato e restituição**

> Encontre estudos experimentais e relatórios de laboratório sobre impacto normal de bolas esportivas contra placas ou pisos, duração do contato, força/deformação, histerese e coeficiente de restituição em função da velocidade, pressão ou temperatura. Inclua estudos sobre flambagem ou amassamento da casca de bolas de tênis de mesa. Procure trabalhos primários de Rod Cross e estudos experimentais equivalentes.

**3. Materiais, construção e cascas**

> Encontre fontes primárias com propriedades medidas de materiais e camadas de bolas esportivas: composição, densidade, módulo elástico, espessura e resposta de compressão. Inclua estudos de cascas pressurizadas, indentação e flambagem; procure os trabalhos de Vella et al., a formulação original de Pogorelov e Sun & Paulose. Inclua patentes somente para identificar a composição histórica de superballs, não como substituto de medições mecânicas.

**4. Aerodinâmica e rotação em voo**

> Encontre estudos experimentais, de túnel de vento ou CFD validado que meçam o arrasto e o efeito Magnus de bolas de futebol, basquete, vôlei, tênis, tênis de mesa, golfe e beisebol. Inclua curvas em função do número de Reynolds e do parâmetro de rotação, crise do arrasto, Magnus reverso e decaimento do spin. Procure trabalhos de Asai et al., Robinson & Robinson, Goff & Carré e Mehta, verificando se cada referência trata de fato da grandeza procurada.

**5. Atrito, quique oblíquo, rolamento e colisões entre bolas**

> Encontre estudos experimentais ou modelos de contato validados sobre atrito bola–superfície, quique oblíquo, regimes grip-slip, restituição tangencial, rolamento e colisão direta entre duas bolas. Procure estudos de Rod Cross e trabalhos sobre pisos esportivos e ensaios de borracha/elastômeros.

### Seleção das fontes antes de adicioná-las

- Adicione o documento original sempre que estiver disponível; use a página de busca apenas para localizar o original.
- Prefira a versão aplicável ao período do projeto e registre ano/versão. Não carregue várias cópias idênticas.
- Para artigo, confira se o tema e o método do resumo correspondem ao pacote pesquisado. Não adicione um artigo só porque um autor conhecido aparece na consulta.
- Inclua fontes secundárias apenas quando ajudarem a localizar uma fonte primária; marque-as como secundárias.
- Regulamento, medição experimental e parâmetro ajustado por modelo são classes diferentes. Mantenha documentos dos três tipos identificáveis.
- Não importe respostas produzidas por outra IA como se fossem documentos-fonte.

---

## Fase 2 — Perguntar com as fontes carregadas

### Texto para “Configurar as conversas → Personalizado”

Copie este bloco para as instruções personalizadas do NotebookLM:

> Atue como assistente de pesquisa técnica para validar propriedades e modelos físicos de bolas esportivas. Responda à pergunta feita usando somente as fontes deste notebook e vá direto ao ponto, sem introduções genéricas nem revisão de assuntos que não foram perguntados.
>
> Para cada dado importante, indique a fonte e sua localização (página, seção, tabela ou figura). Informe bola/modelo, valor e unidade, além das condições de ensaio disponíveis — como velocidade ou altura, pressão, temperatura e superfície. Identifique se o dado é requisito de norma, medição experimental, valor calculado ou parâmetro de modelo.
>
> Seja conciso em perguntas pontuais. Se eu pedir uma curva, conjunto de medições, comparação de várias condições ou propriedades de camadas, organize os dados em tabela e inclua os detalhes disponíveis. Ao apresentar uma fórmula, transcreva-a da fonte, defina as variáveis e informe as hipóteses ou limites de validade declarados.
>
> Preserve resultados divergentes em separado e mostre as condições de cada um; não tire média nem trate um valor como universal. Compare resultados somente quando bola, método e condições forem compatíveis. Não invente, não complete lacunas por analogia e não extrapole. Se a informação não estiver nas fontes carregadas, diga “não encontrado nas fontes deste notebook”.

Na opção **Tamanho da resposta**, prefira **Padrão**: o bloco pede respostas enxutas para perguntas pontuais e tabelas completas quando a pergunta exigir uma extração maior.

O bloco personalizado acima funciona como protocolo comum. Não precisa repetir essas regras em cada pergunta; use os modelos abaixo apenas para delimitar o dado que quer obter.

### Regra para formular as perguntas

Cada pergunta deve pedir **uma grandeza, uma relação ou uma afirmação** para uma bola e, quando possível, uma fonte/ensaio. Se o NotebookLM responder curto, faça a pergunta seguinte separadamente. Peça uma tabela mais extensa somente quando realmente precisar dos pontos de uma curva, de propriedades de várias camadas ou de uma lista de requisitos de um documento.

Modelo para uma pergunta curta:

> Segundo [fonte ou estudo], qual é [uma grandeza] para [bola/modelo] em [condição]? Informe valor, unidade, método e localização exata no documento. Se não estiver publicado, diga “não encontrado nas fontes carregadas”.

Modelo para extração extensa de dados:

> Extraia todos os valores medidos de [grandeza] apresentados em [fonte/figura/tabela] para [bola/modelo]. Organize em tabela com uma linha por ponto e colunas para valor, unidade, velocidade, pressão, temperatura, superfície e incerteza, quando disponíveis. Não interpole pontos ausentes nem combine ensaios diferentes. Cite a página/figura/tabela de cada conjunto.

### Sequência de perguntas por tema

As perguntas entre parênteses são exemplos independentes: envie uma por vez, adaptando à fonte carregada.

**A. Regulamentos e ensaios oficiais**

- Uma pergunta por entidade, bola e requisito. Ex.: “Qual faixa de massa a edição [ano] do regulamento FIBA estabelece para a bola tamanho 7?”
- Em outra pergunta, peça o método de quique desse mesmo documento: altura de queda, superfície e como a altura do retorno é medida (base ou topo).
- Pergunte separadamente sobre pressão ou temperatura de ensaio, se o documento especificar.
- Não peça todos os dados de FIFA, FIBA, ITF, ITTF, FIVB e golfe em uma única resposta. Uma tabela é apropriada se for uma extração completa de uma única norma/documento.

**B. Impacto normal e restituição**

- Faça perguntas separadas para tempo de contato, coeficiente de restituição, força máxima e deformação; são grandezas diferentes.
- Separe dependências: uma pergunta para restituição versus velocidade; outra para pressão; outra para temperatura, se houver dados.
- Para uma curva publicada, use o modelo de extração extensa e peça os pontos medidos. Não solicite uma comparação genérica entre todas as bolas.
- Mantenha ensaios contra placa rígida e piso deformável separados; descarte ensaios com implementos.

**C. Materiais e cascas**

- Pergunte separadamente por material/camada e propriedade: por exemplo, espessura da casca de ABS; módulo medido do material; composição das camadas de uma bola específica.
- Peça tabela quando um único estudo caracterizar várias camadas da mesma bola. Não misture propriedades medidas de produtos diferentes.
- Para equações teóricas, peça uma equação por pergunta ou peça explicitamente um conjunto numerado de equações do mesmo artigo, incluindo definições e hipóteses. Isso evita juntar fórmulas de regimes diferentes.

**D. Aerodinâmica**

- Separe arrasto (`C_d`), sustentação/Magnus (`C_L`) e decaimento de spin em perguntas diferentes.
- Para `C_d(Re)` ou `C_L(S)`, peça uma tabela dos pontos publicados e a identificação exata do modelo da bola. Não aceite valores de uma bola como representativos de toda a modalidade.
- Pergunte sobre Magnus reverso separadamente, especificando estudo, faixa de velocidade/rotação e condições de superfície.

**E. Atrito, impacto oblíquo e rolamento**

- Faça uma pergunta por par bola–superfície e por tipo de atrito (estático, cinético ou durante o impacto).
- Pergunte separadamente por coeficiente de restituição tangencial, regime grip-slip e resistência ao rolamento.
- Para colisão entre bolas, uma pergunta por par de modelos e pelo regime de impacto estudado.
- Não preencher lacunas com valores genéricos de borracha ou por analogia a outra bola.

### Bibliografia e controle das divergências

- A bibliografia é uma conferência das fontes realmente usadas, não uma nova busca temática duplicada. Para cada documento selecionado, confirme título, autoria, ano, periódico/norma e DOI ou URL na própria fonte ou em registro editorial oficial.
- Mantenha fora das respostas uma planilha/registro de evidências com `SourceID`, `ClaimID`, dado, unidade, condição, tipo de evidência e localização. Isso evita depender da memória do chat e ajuda a rastrear a tabela final do projeto.
- Uma divergência não é necessariamente erro: compare primeiro bola e modelo, edição do regulamento, método, velocidade, pressão, temperatura e superfície. Registre cada resultado sob sua condição. Só classifique como inconsistência depois de confirmar que as condições são comparáveis.
- Não transformar limites de norma em medições universais nem valores derivados em resultados declarados pelo artigo. A síntese para o simulador vem depois da extração e da auditoria.

---

## Fluxo operacional resumido

1. Criar o caderno limpo com o escopo acima.
2. Pesquisar um pacote temático por vez usando apenas as instruções de descoberta da Fase 1.
3. Selecionar e adicionar documentos originais pertinentes, descartando duplicatas e resultados fora do escopo.
4. Aplicar o protocolo comum e fazer perguntas curtas, uma grandeza por vez.
5. Usar extração em tabela para curvas, séries de pontos e propriedades multicamada.
6. Registrar respostas e conflitos no ledger de evidências; só então atualizar constantes, fórmulas e valores do simulador.
