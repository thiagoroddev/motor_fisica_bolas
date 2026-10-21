---
name: pesquisa-tecnica-de-jogos
description: Planeja e conduz pesquisas públicas, iterativas e rastreáveis sobre física, movimento e mecânicas de jogos; transforma evidências em sínteses por categoria e modo e em decisões fundamentadas para Rust/Bevy, verificando lacunas e suficiência antes do código.
---

# Habilidade · Pesquisa técnica aplicada ao jogo

Use esta habilidade quando dados físicos, técnicas de desenvolvimento de jogos ou escolhas de implementação em Rust/Bevy ainda precisarem de pesquisa para fundamentar uma mecânica. O objetivo é entregar evidência organizada e uma recomendação de suficiência para o escopo de código definido — não acumular referências nem declarar uma pesquisa concluída porque ficou longa.

## Limites e reuso

- Pesquise o **modo ou interação concreta**: bola, personagem ou objeto controlado, contatos, cenário e resultado esperado. Separe o que é comum do que é específico; não generalize um modo a partir de outro sem comparação.
- Antes de começar, leia os documentos existentes e o estado do código que responde ao escopo. Registre o que já está sustentado, o que é apenas uma pergunta de pesquisa e onde está a fonte canônica. Não duplique dados da bola em dossiês de modo: referencie `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/`.
- Reutilize `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md` e `01 - Modelo de pesquisa por modo de jogo.md` para pesquisas de modo. Adapte-os ao objetivo específico sem criar outro modelo genérico.
- Quando a pesquisa tratar de criar ou recalibrar uma categoria de bola, coordene com `docs-mentor/skills/ball-lifecycle-engineer/SKILL.md`. Para uma dúvida técnica fechada ou diagnóstico experimental, use também `docs-mentor/skills/spike-e-investigacao/SKILL.md` quando esse fluxo se aplicar.
- Esta habilidade organiza pesquisa e síntese. Ela não autoriza implementar código, escolher silenciosamente uma decisão de produto, nem substituir os procedimentos de implementação especializados.

## Fluxo de trabalho

### 1. Definir o objetivo e auditar o que já se sabe

Escreva, em poucas linhas:

1. Qual comportamento ou decisão de implementação a pesquisa deve sustentar.
2. Qual modo, cenário, corpos, objetos e contatos estão dentro do escopo.
3. O que fica fora desta rodada.
4. Quais respostas precisam existir para começar o código e quais podem permanecer abertas.

Inspecione os dossiês existentes e, quando a decisão depender da implementação atual, o código correspondente. Monte um quadro de cobertura com `já sustentado`, `parcial`, `só referência candidata` e `desconhecido`. Uma lista de jogos, artigos ou bibliotecas a consultar é uma pauta, não um resultado.

### 2. Preparar o roteiro e as perguntas

Organize o trabalho em etapas dependentes e em frentes temáticas separáveis, por exemplo: dados físicos; contato e resposta; movimento e controle; animação e sincronização com a colisão; técnica de jogo observável; adaptação ao motor e validação. Inclua somente as frentes relevantes ao objetivo.

Antes de pesquisar, faça um **inventário de cobertura de perguntas**: para cada decisão, interação, dado ou risco importante do escopo, escreva uma pergunta explícita que mostre qual evidência precisa ser encontrada e que decisão ela vai sustentar. Não deixe um aspecto essencial apenas implícito no roteiro. Uma pergunta ausente significa que aquele aspecto provavelmente também ficará sem dados.

Para formular perguntas úteis:

- pergunte sobre um fenômeno, corpo/objeto, interação ou técnica por vez;
- especifique o cenário e as condições que mudam a resposta (por exemplo, velocidade, superfície, postura, articulação ou fase do movimento);
- diga que tipo de resposta conta: medida com método/unidades, limite normativo, comparação de técnicas, comportamento oficialmente documentado ou observação identificável;
- conecte a pergunta a uma decisão do jogo ou à validação que ela habilita;
- divida perguntas que exijam evidências independentes, ainda que todas pertençam ao mesmo modo;
- não embuta a resposta desejada na pergunta: permita que a evidência descarte a técnica inicialmente imaginada.

Estrutura útil: **“No cenário [X], para [corpo/objeto ou interação Y], que [dado ou técnica Z] as fontes medem/documentam sob [condições], e que decisão de implementação ou validação esse resultado sustenta?”** Ajuste a estrutura para perguntas qualitativas; não force números quando a evidência necessária for sobre controle, animação ou comportamento observável.

Antes de pesquisar, confira cada pergunta: **está claro o que buscar, em qual cenário, sob quais condições, que tipo de fonte pode responder, qual decisão depende da resposta e quando a resposta será suficiente?** Se uma pergunta puder ser dividida em duas buscas independentes, divida-a. Se um item importante do escopo não couber em nenhuma pergunta, acrescente a pergunta que falta.

Depois de cobrir as decisões importantes, formule uma pergunta principal estreita por investigação, sem misturar assuntos independentes. Evite enviar várias perguntas amplas de uma vez. **Conduza uma frente por vez**: quando houver navegador disponível, use uma conversa ou janela própria para cada assunto. Responda à pergunta atual antes de abrir a próxima frente. Se uma fonte ou resultado revelar outra dúvida, acrescente-a à fila de perguntas, explique a dependência e pesquise-a na etapa seguinte.

Salve o roteiro geral e o inventário de perguntas em um **arquivo versionado no diretório da pesquisa**; eles não podem existir somente na conversa, no navegador ou na memória de trabalho. Reutilize e atualize um processo/índice adequado que já exista. Se não houver um, proponha um arquivo de roteiro na pasta da categoria ou modo antes de começar os levantamentos. O roteiro geral registra escopo, decisões a sustentar, todas as perguntas focadas, motivo de cada uma, dependências, destino dos arquivos, estado e links para respostas/sínteses. Atualize esse arquivo conforme a pesquisa muda; não force perguntas que deixaram de ser relevantes.

### 2.1 Organizar pastas e arquivos antes de coletar resultados

Primeiro confira a árvore atual, os índices e os nomes dos documentos vizinhos. Declare no arquivo de roteiro onde ficarão as perguntas, os levantamentos e as sínteses. Preserve a organização que já funciona; só proponha uma nova pasta quando ela representar uma categoria, modo ou linha de pesquisa distinta que ainda não tenha lugar claro. Não mova nem reorganize o acervo histórico como parte de uma pesquisa sem escopo e aprovação próprios.

Use a estrutura existente em `docs/Pesquisas/pesquisas-estruturadas/` como referência de localização e progressão:

```text
pesquisas-estruturadas/
├── 01_fisica_inicial/                 # fundamentos transversais
├── 02_sintese_inicial/                # síntese geral de parâmetros, fórmulas,
│                                      # bibliotecas e validação
├── pesquisa-bolas/<categoria>/        # levantamento estático → movimento →
│                                      # síntese da bola → variáveis/funções
├── pesquisa-fisica-geral/<tema>/      # pergunta e resposta focadas por tema
└── pesquisa-modos/<modalidade>/<modo-ou-interação>/
                                       # contatos, controle e referências do modo
```

Adapte o padrão ao tipo de pesquisa sem forçar o formato de bola sobre personagens ou modos:

- **Pergunta focada:** mantenha cada linha de investigação identificável. Quando houver vários arquivos, siga o padrão existente de uma pasta numerada por assunto com `Pergunta - <assunto>.md` e `Resposta - <assunto>.md`. A pergunta registra escopo, evidência procurada e decisão atendida; a resposta reúne dados extraídos, fontes, condições, limites e perguntas derivadas. O roteiro geral deve apontar para cada par e acompanhar seu estado; nunca deixe a lista de perguntas apenas no chat.
- **Categoria:** mantenha separados levantamento bruto/estático, comportamento dinâmico, síntese representativa da categoria e proposta de funções/variáveis para o motor, como no fluxo de `pesquisa-bolas/`. A síntese preserva a origem de cada valor e não transforma amostras em propriedades universais.
- **Modo e referências de jogos/softwares:** use `pesquisa-modos/` para o cenário, os corpos e as interações. Para cada referência, anote jogo/software e versão identificável, comportamento observado e fonte técnica pública quando houver. Evidência de gameplay observável não prova como o jogo foi implementado.
- **Base geral para o código:** consolide em documentos de pesquisa gerais somente mecanismos realmente compartilhados, referenciando as sínteses de origem. `02_sintese_inicial/` já cumpre esse papel para a física geral das bolas; confira o índice e o escopo antes de estendê-lo ou propor outro destino.
- **Rascunhos e legado:** `pesquisas-iniciais-racunhos/` contém material exploratório e histórico. Use-o como pista ou contexto quando relevante, não como fonte canônica sem conferir fontes e estado. Promova achados aproveitáveis para a pesquisa estruturada com rastreabilidade, sem apagar a origem.
- **Documentação do que foi implementado:** `docs/DOC IMPLEMENTADO - SINTEZE/` registra sínteses e auditorias ligadas ao código existente. Mantenha distinta a síntese que fundamenta código futuro dos documentos que devem espelhar o código já implementado.

Use numeração e nomes coerentes com a pasta e seus índices; prefira nomes que indiquem assunto e etapa, evitando arquivos soltos chamados apenas `resposta`, `dados` ou `pesquisa`. Atualize o índice ou roteiro que dá navegação ao conjunto. Não crie cópias de dados canônicos quando um link relativo resolve.

### 3. Conduzir cada levantamento com evidência rastreável

Pesquise uma afirmação ou conjunto coerente de dados por vez. Priorize, conforme o assunto:

1. estudos experimentais primários e dados publicados com método;
2. normas e documentação oficial de federações, fabricantes, motores e bibliotecas;
3. documentação técnica, artigos de engenharia e palestras dos próprios desenvolvedores de jogos;
4. revisões e fontes secundárias como caminhos para localizar evidência primária.

Use observações de jogos para comparar controles e resultados visíveis. Não afirme qual técnica interna um jogo usa sem publicação que o demonstre. Respostas de modelos e páginas que apenas repetem fontes não substituem a fonte direta.

Para cada achado importante, registre a afirmação, valor e unidade, fonte direta (URL, DOI ou documento), tipo de evidência, método, objeto/amostra, condições relevantes, faixa ou incerteza publicada, limitações e relação com a decisão do jogo. Em física e movimento, condições podem incluir velocidade, giro, pressão, temperatura, superfície, geometria, postura, articulação, força e duração do contato. Se a fonte não informar unidade ou condição necessária para interpretar um número, marque a limitação; não o transforme em parâmetro calibrado.

Classifique cada afirmação como **medida**, **normativa**, **documentada oficialmente**, **observada em jogo**, **derivada**, **inferência/hipótese de projeto** ou **desconhecida**. Mantenha divergências quando os estudos usarem condições diferentes; não faça média de dados incompatíveis. Identifique claramente qualquer conversão, cálculo ou simplificação feita durante o levantamento.

### 4. Sintetizar primeiro por assunto e depois por categoria ou modo

Feche cada frente de pesquisa com uma nota curta: achados sustentados, fontes diretas, interpretação, limites e próximas perguntas. Depois incorpore os achados à síntese da categoria ou do modo, mantendo separados:

- dados próprios de uma bola, personagem, objeto ou contato;
- mecanismos candidatos a compartilhamento;
- decisões de design do jogo;
- hipóteses ainda sem validação.

Não copie uma tabela canônica para vários documentos quando bastar apontar para a fonte. Não transforme técnicas possíveis em recomendações sem comparar evidências, casos atendidos, custo e limites.

Só escreva uma síntese geral após comparar as sínteses necessárias para o objetivo. Declare quais categorias/modos foram comparados e quais ainda não foram pesquisados. Uma semelhança aparente é hipótese até que os contratos físicos e de controle tenham sido comparados.

### 5. Traduzir resultados para uma proposta Rust/Bevy

Consulte `docs-mentor/contexto.json`, os padrões vigentes em `docs-mentor/padroes-de-stack/` e o código atual. Confirme a versão de Rust, Bevy ou biblioteca em questão; use documentação oficial compatível com essa versão e sinalize quando a evidência se refere a outra.

Para cada decisão técnica relevante, conecte explicitamente:

| Evidência e fenômeno | Técnica/modelo candidato | Consequência para Rust/Bevy | Verificação necessária |
|---|---|---|---|
| O que a fonte demonstra e em quais condições | Equação, algoritmo, controle ou representação considerada | Estado, grandezas/unidades, responsabilidades ECS e ponto de integração pertinentes ao código atual | Cenário reproduzível e resultado esperado, com referência ou limite conhecido |

Compare alternativas quando houver trade-off real, como controle por força/torque ou alvo de movimento, representação de articulações, resolução e detecção de contatos, sincronização entre pose física e visual, tempo de simulação e câmera lenta. Não prescreva todos esses elementos quando não forem necessários ao escopo. Não atribua comportamento a uma API, crate ou versão do Bevy sem fonte oficial ou verificação no projeto.

Se uma decisão depender de dado ausente, incompatibilidade de versão, nova dependência ou escolha arquitetural, deixe isso visível e explique o impacto. Não converta uma inferência de pesquisa em fato do código: o código existente é a fonte primária do comportamento implementado.

### 6. Avaliar se há base suficiente para o objetivo

Antes de recomendar o encerramento da pesquisa, confronte cada pergunta necessária ao código com uma matriz como esta:

| Pergunta/decisão | Evidência e condições | Proposta para o jogo | Confiança/limite | Bloqueia o escopo? | Próxima ação |
|---|---|---|---|---|---|

Uma pesquisa está **pronta para fundamentar o código** quando as decisões indispensáveis ao escopo têm evidência rastreável ou hipótese de projeto explicitamente assumida; os dados numéricos críticos têm unidade e condição interpretáveis; a técnica escolhida atende ao cenário; a adaptação à versão atual de Rust/Bevy está descrita; e há cenários de verificação derivados das fontes ou identificados como qualitativos.

Não exija conhecimento universal nem um número arbitrário de fontes. Marque como `lacunas abertas` se faltar informação que possa mudar materialmente o modelo, o controle, o contato ou a validação. Classifique cada lacuna como **bloqueadora** ou **não bloqueadora**, justifique a classificação e escreva a próxima pergunta focada. Se estiver pronta, diga exatamente para qual objetivo e escopo — não declare que a categoria ou o modo inteiro está resolvido além do que foi pesquisado.

### 7. Entregar uma síntese que possa orientar implementação

O pacote final da pesquisa deve permitir que outra sessão continue sem depender da conversa original. Inclua, no nível de detalhe adequado ao escopo:

- objetivo, modo/categoria, cenários cobertos e exclusões;
- achados com fontes diretas e classificação da evidência;
- decisões candidatas e alternativas avaliadas;
- dados, equações e unidades aplicáveis, com condições e incertezas;
- relação entre evidência, modelo, responsabilidades de implementação Rust/Bevy e validação;
- hipóteses, conflitos entre fontes e lacunas, com bloqueio e próxima pergunta;
- veredito de suficiência para começar o código e os limites desse veredito.

Mantenha os levantamentos exploratórios separados da síntese por categoria/modo e da síntese geral que embasa o código. Preserve perguntas novas como trabalho futuro; não as use para diluir o resultado já concluído.
