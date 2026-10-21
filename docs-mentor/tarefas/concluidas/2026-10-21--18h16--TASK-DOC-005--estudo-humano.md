# TASK-DOC-005 · Pesquisar em etapas o controle focado do futebol de campo

## Decisões tomadas

- Mantive a pesquisa como uma tarefa coesa, executada em etapas, porque as frentes dependem umas das outras e couberam no escopo documental aprovado. O roteiro, as respostas e a síntese ficaram em arquivos distintos para manter perguntas, evidências e consequências rastreáveis.
- A contagem de quatro comandos é uma hipótese revisável. Primeiro se identificam os movimentos possíveis e controláveis no estado atual; daí se deriva o conjunto de ações semânticas disponíveis. A quantidade de ações não determina a quantidade de teclas, botões ou eixos físicos.
- A pesquisa sustenta uma prova de controle variável por estado, mas deixa explícitas as decisões de gameplay que continuam a cargo do mantenedor, como o significado do temporizador e quais movimentos serão automáticos.
- Usei o diretório existente `01 - Controle focado`; o caminho mencionado inicialmente com “em prática” não existe com esse nome no acervo.

## O que não foi feito, e por que

Não implementei o modo, não escolhi o mapa final de ações, o rig, os limites articulares, a semântica do temporizador, a distância de transição, a escala de câmera lenta nem parâmetros de contato do personagem. As fontes não determinam essas escolhas do produto, e o personagem articulado com contato persistente ainda não existe no código. Também não alterei as divergências já encontradas entre a versão Bevy declarada no contexto e a do checkout, nem a referência documental a um arquivo de cinemática ausente; esses pontos excedem esta pesquisa.

## Testes de descoberta

Nenhum teste de código: não houve alteração executável. A verificação documental final `node mentor.mjs verificar` foi executada após completar esta narrativa e retornou `APROVADO`, cobrindo marcadores, tetos, integridade referencial, carregamento e diretrizes arquiteturais.

## Aprendizados

- Separar ação semântica de entrada física permite que a quantidade de ações acompanhe os movimentos disponíveis em cada fase, sem transformar quatro botões em requisito.
- A biomecânica publicada sustenta relações e cenários de validação, mas não fornece valores universais para calibrar este avatar.
- A captura de comandos discretos precisa respeitar os limites entre quadros renderizados e passos fixos; o relógio da janela de reação exige uma decisão de gameplay explícita.
- Antes de uma implementação integrada, será necessário escolher o rig e seus limites, definir o que fica automático e reconciliar as referências de versão/arquivos já documentadas.

## Roteiro Sugerido de Validacao Manual (Usuario)

O que está pronto para revisão é o conjunto documental; esta tarefa não adiciona comportamento novo ao aplicativo. Abra `00 - Jogabilidade e fases.md`, `6.0 - Roteiro da pesquisa técnica.md`, `6.1 - Pesquisa técnica do controle focado.md` e `6.2 - Síntese técnica para implementação.md`. Percorra cada fase e confira se a ação proposta corresponde a um movimento que ainda pode ser executado; confirme que quatro comandos continua revisável e que ação semântica não foi confundida com tecla ou botão. Abra as fontes citadas para conferir as condições e os limites descritos e veja na síntese quais escolhas permanecem para a implementação. Como não houve mudança de UI ou gameplay, não há teste manual de produto a executar nesta rodada.

## Desfecho e Validação Real

### Resultado observado

A rodada produziu o roteiro de perguntas, a pesquisa focada e a síntese para uma prova de controle por ações disponíveis no estado. O documento de jogabilidade registra a quantidade de comandos como hipótese revisável. Os estudos consultados descrevem chutes de atletas em protocolos específicos; a documentação oficial do Bevy fundamenta a separação dos relógios e a captura de entrada entre passos fixos. A síntese indica o que a pesquisa já permite testar e o que depende de decisão de produto ou integração futura. Não houve mudança de código, dependências ou comportamento observável no aplicativo.

### Armadilhas técnicas e de ambiente

- O nome real do diretório é `01 - Controle focado`, conforme a árvore existente.
- O número de passos de física pode diferir do número de quadros renderizados; uma entrada discreta lida apenas no passo físico pode se perder. O modo também não deve combinar duas autoridades de escala temporal sem especificar o efeito composto.
- A pesquisa não resolve qual relógio deve medir a contagem regressiva, nem os valores de câmera lenta ou transição.
- Foram encontrados registros preexistentes inconsistentes sobre a versão do Bevy e um caminho de arquivo ausente. Eles foram documentados como achados fora do escopo, sem alterar configuração ou código.
- A primeira verificação durante a pesquisa parou nos marcadores desta narrativa ainda em aberto. Depois de preenchê-la integralmente, `node mentor.mjs verificar` retornou `APROVADO`.

### Gates e conclusão

A checagem mecânica de escopo interpretou o trecho `01 -` do nome de pasta como separador de comentário e o Git escapou caracteres acentuados na saída. Para manter os mesmos quatro artefatos sob rastreio compatível com o extrator do Mentor, a declaração operacional do campo `plano.muda` foi ajustada para globs específicos pelos nomes dos arquivos e pela pasta de Controle; os quatro caminhos completos permanecem no plano aprovado copiado integralmente abaixo. O log de recusa da primeira finalização também foi preservado no registro do Mentor.

Esta é uma entrega documental: validação manual de UI/produto não se aplica; não alterei cálculo, persistência ou código do produto. Gates Rust de tipos, lint, testes e build não foram executados e não são apresentados como aprovados. A revisão documental cobriu os quatro critérios de aceite. `node mentor.mjs verificar`: `APROVADO` (exit 0), sem achados nas cinco famílias verificadas. A validação manual de produto não se aplica à mudança documental.

```json mentor:memoria
{
  "resultado": "Pesquisa técnica do controle focado registrada em roteiro, pesquisa focada e síntese de implementação; a contagem de comandos permaneceu revisável e derivada dos movimentos possíveis em cada estado.",
  "aprendizados": [
    "A quantidade de ações semânticas depende dos movimentos controláveis no estado e não equivale à quantidade de entradas físicas.",
    "Estudos biomecânicos orientam relações e cenários de validação, mas não fornecem calibração universal para o avatar.",
    "Entrada discreta precisa atravessar corretamente os limites entre quadros renderizados e passos fixos; a autoridade temporal precisa ser escolhida explicitamente."
  ],
  "limites_conhecidos": [
    "A tarefa não implementou personagem articulado, contato persistente, mapa final de ações, valores de câmera lenta ou semântica do temporizador.",
    "Permanecem fora do escopo a reconciliação da versão Bevy no contexto e da referência documental ao arquivo de cinemática ausente."
  ]
}
```

## Plano técnico aprovado (cópia integral)

Abaixo está a cópia integral do objeto `plano` aprovado e registrado em `TASK-DOC-005.json`, sem resumir campos ou alternativas:

```json
{
  "versao": 2,
  "muda": [
    "[NOVO] docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.0 - Roteiro da pesquisa técnica.md — inventário de perguntas, evidência existente, dependências, ordem e estado.",
    "[NOVO] docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.1 - Pesquisa técnica do controle focado.md — respostas focadas sobre aproximação, movimento articulado, comandos por fase, temporização e contato.",
    "[NOVO] docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.2 - Síntese técnica para implementação.md — alternativas, mapeamento para Rust/Bevy, validação e lacunas.",
    "[ALTERAR] docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/00 - Jogabilidade e fases.md — marcar a contagem de quatro botões como hipótese inicial revisável, derivar quantidade e mapeamento dos movimentos disponíveis em cada fase, e ligar roteiro e síntese sem alterar as demais regras de jogabilidade."
  ],
  "criterios_aceite": [
    {
      "texto": "O roteiro cobre as fases e decisões técnicas do controle focado, separa o que já está sustentado do que falta pesquisar e registra perguntas explícitas com objetivo, tipo de evidência, dependência, estado e destino. A quantidade e o mapeamento de comandos são tratados como variáveis derivadas dos movimentos disponíveis em cada fase, não como requisito fixo de quatro botões.",
      "teste": "Revisão de cobertura do roteiro contra as fases e questões técnicas de 00 - Jogabilidade e fases.md.",
      "evidencia": null
    },
    {
      "texto": "A pesquisa conduz cada frente sequencialmente e registra fontes diretas, tipo de evidência, condições, unidades quando aplicáveis, limites e perguntas derivadas. Distingue medição, norma, documentação oficial, observação de jogo, derivação, inferência e desconhecido; reutiliza resultados de 5.1 e 5.2 sem duplicá-los nem atribuir técnicas internas a jogos sem fonte publicada.",
      "teste": "Revisão das respostas e verificação das referências e links no documento de pesquisa.",
      "evidencia": null
    },
    {
      "texto": "A síntese liga evidências a opções de implementação em Rust/Bevy e cenários de validação, identifica decisões que dependem de escolha do mantenedor e classifica lacunas como bloqueadoras ou não bloqueadoras para o escopo de controle focado.",
      "teste": "Revisão da matriz evidência, alternativa, consequência de implementação, validação e suficiência.",
      "evidencia": null
    },
    {
      "texto": "00 - Jogabilidade e fases.md preserva as decisões não relacionadas, classifica a contagem de comandos como hipótese revisável conforme a orientação do mantenedor e aponta para o roteiro e a síntese; não há alteração de código ou dependências.",
      "teste": "Revisão do diff documental e execução de node mentor.mjs verificar.",
      "evidencia": null
    }
  ],
  "pedido_original": "Cria uma tarefa para fazer uma pesquisa para podermos botar as ideias dos arquivos de docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado em uma pesquisa implementável, por etapas se necessário. O mantenedor esclareceu que quatro comandos é apenas uma ideia revisável: a quantidade depende dos movimentos possíveis em cada momento e fase da gameplay.",
  "solucao_sugerida": "Registrar uma tarefa documental de pesquisa iterativa, inicialmente única e coesa, com roteiro, respostas por pergunta e síntese; reavaliar como épico apenas se a auditoria inicial provar que o escopo excede esta tarefa.",
  "alternativas_profissionais": [
    {
      "pratica": "Pesquisar todas as perguntas em uma única consulta ampla e produzir uma resposta agregada.",
      "pegaria_o_caso": "Reduz o custo inicial e pode formar um panorama, mas mistura evidências de corrida, controle articular, entrada, relógio e contato, dificultando rastrear qual decisão cada fonte sustenta.",
      "custo": "Menos arquivos no início, com maior risco de lacunas ocultas, fontes indiretas e retrabalho de decomposição."
    },
    {
      "pratica": "Prototipar imediatamente o controle usando as ideias atuais e ajustar por tentativa.",
      "pegaria_o_caso": "Forneceria feedback visual cedo, mas codificaria premissas ainda abertas sobre os comandos e a transferência de energia antes de estabelecer evidência e cenários de validação.",
      "custo": "Anteciparia mudanças em física e apresentação, acionando revisão e validação de produto antes de responder à pergunta do mantenedor."
    },
    {
      "pratica": "Manter um roteiro versionado e conduzir perguntas focadas em sequência, com síntese após cada frente.",
      "pegaria_o_caso": "Preserva dependências entre questões, permite derivar os comandos das ações disponíveis em cada fase e deixa a suficiência e as lacunas verificáveis.",
      "custo": "Exige atualizar o roteiro durante a pesquisa, mas reutiliza o dossiê 5.2, a base 5.1 e a habilidade de pesquisa existente."
    }
  ],
  "problema_canonico": "Pesquisa técnica iterativa de mecânicas de jogo e controle articulado; sem nome canônico único.",
  "discordancia": {
    "o_que_faria_diferente": "Manteria a pesquisa em uma tarefa coesa com etapas e perguntas rastreáveis, sem criar um épico antes de saber quantas frentes realmente permanecem abertas.",
    "o_que_preocupa": "O documento de jogabilidade registra quatro botões como decisão; isso precisa passar a hipótese revisável indicada pelo mantenedor. Também é preciso evitar duplicar no controle focado os contatos compartilhados que já têm base em 5.1 e pesquisa parcial em 5.2.",
    "o_que_existe_pronto_80_porcento": "O roteiro geral por modo, o modelo existente, a pesquisa 5.2, a base compartilhada 5.1 e a habilidade pesquisa-tecnica-de-jogos já cobrem a estrutura e parte da física. Faltam evidências e síntese específicas para as fases do controle focado."
  },
  "estado_da_arte": null,
  "custo_de_oportunidade": null,
  "impacto": "Documentação de pesquisa versionada que orientará uma decisão e eventual implementação futura. Não altera o comportamento do protótipo, código, arquitetura do motor ou dependências.",
  "riscos": [
    "Repetir resultados já existentes sobre a bola e contatos compartilhados; mitigar com inventário de cobertura e referências a 5.1 e 5.2.",
    "Tratar a quantidade atual de botões ou qualquer mapeamento como regra fixa; mitigar derivando controles das ações possíveis em cada fase e separando evidência técnica de decisão de UX.",
    "Não encontrar medidas biomecânicas compatíveis com o cenário; registrar desconhecido ou hipótese calibrável em vez de inventar parâmetro.",
    "A pesquisa 5.2 contém temas compartilhados de corpo e trave dentro da pasta Controle focado; referenciar a base 5.1 e registrar a fronteira sem reorganizar documentos nesta tarefa."
  ],
  "dependencias_novas": [],
  "proporcionalidade": "O pedido é uma pesquisa única para um modo específico, feita em etapas. Proponho três documentos novos — roteiro, pesquisa focada e síntese — e uma atualização pequena do documento de jogabilidade para registrar a contagem de comandos como hipótese e ligar os resultados. Quatro arquivos mantidos cabem em esforço M e bastam para rastrear as perguntas sem criar modelos, scripts, pastas ou dependências. Se o inventário mostrar frentes independentes além deste escopo, replanejar como épico antes de expandir.",
  "restricoes_reavaliadas": [],
  "meio_de_validacao": {
    "tipo": "analise_documental",
    "meio": "passos",
    "o_teste_cobre": "Rastreabilidade das fontes, cobertura das perguntas por fase e coerência entre as opções de implementação e as evidências.",
    "por_que_nao_basta": "Uma checagem automática de links não verifica se a fonte sustenta a afirmação ou se a recomendação respeita as fases de gameplay.",
    "porque_nao_automatizado": "A adequação de evidência, a interpretação biomecânica e a relação entre ações do jogador e movimentos disponíveis exigem leitura contextual das fontes.",
    "roteiro": "Conferir cada pergunta, abrir as fontes diretas, comparar condições e limites, verificar a classificação da evidência e percorrer a matriz final de implementação e validação. Executar node mentor.mjs verificar para a integridade documental.",
    "artefato": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.2 - Síntese técnica para implementação.md",
    "casos": null
  },
  "composicao": null,
  "decisoes_aplicaveis": [
    {
      "adr": "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
      "diretriz": "Pesquisar por modo, manter dados próprios da bola na pesquisa-bolas e referenciar resultados compartilhados.",
      "aplicacao": "Conservar o dossiê em Controle focado, referenciar a base física compartilhada e não duplicar parâmetros da bola nem generalizar o resultado para Controle livre do corpo inteiro.",
      "excecoes": "Nenhuma reorganização de pastas ou extração de arquitetura geral nesta tarefa."
    }
  ],
  "reuso": {
    "existentes": [
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/00 - Jogabilidade e fases.md — sequência e comportamento atual do modo.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa.md — evidência e perguntas já levantadas para articulação, chute e contato.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave.md — fonte compartilhada para contatos.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md e 01 - Modelo de pesquisa por modo de jogo.md.",
      "docs-mentor/skills/pesquisa-tecnica-de-jogos/SKILL.md, docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md e docs-mentor/padroes-de-stack/bevy-ball-physics.md."
    ],
    "novos": [
      {
        "artefato": "Roteiro e inventário de perguntas",
        "local": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.0 - Roteiro da pesquisa técnica.md",
        "motivo": "Guardar fora da conversa as perguntas, sua ordem, cobertura e estado."
      },
      {
        "artefato": "Pesquisa técnica focada",
        "local": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.1 - Pesquisa técnica do controle focado.md",
        "motivo": "Manter respostas e evidências por pergunta sem alterar as decisões de gameplay durante a pesquisa."
      },
      {
        "artefato": "Síntese técnica para implementação",
        "local": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/6.2 - Síntese técnica para implementação.md",
        "motivo": "Conectar achados, opções de Rust/Bevy, validação, lacunas e suficiência para o escopo."
      }
    ]
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Definir escopo, reuso, etapas, arquivos, critérios e proporcionalidade.",
        "origem": ".mentor/skills/planejamento/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "pesquisa-tecnica-de-jogos",
        "motivo": "Conduzir perguntas focadas, registrar evidência rastreável e avaliar suficiência antes do código.",
        "origem": "docs-mentor/skills/pesquisa-tecnica-de-jogos/SKILL.md"
      },
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Consultar os contratos de articulação e impacto ao traduzir evidência para possibilidades em Rust/Bevy, sem implementar.",
        "origem": "docs-mentor/skills/bevy-articulated-mechanics/SKILL.md e docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "media",
      "dimensao_dominante": "incerteza",
      "justificativa": "O escopo e os documentos já existem; o trabalho de planejamento é delimitar perguntas e reusar as pesquisas vigentes.",
      "perfil_modelo": "geral",
      "effort": "medio"
    },
    "execucao": {
      "complexidade": "alta",
      "dimensao_dominante": "incerteza",
      "justificativa": "Há incerteza nas medidas biomecânicas e na coordenação entre controle articular, relógio de simulação e contato; o escopo documental permanece limitado a quatro arquivos.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    }
  },
  "documentos_herdados": []
}
```
