# TASK-DOC-003 · Pesquisar o modo futebol de campo com controle livre do corpo inteiro e interações multiplayer

<!-- mentor:plano:inicio -->
## Plano técnico aprovado

A aprovação do plano ocorreu antes da execução; o esclarecimento do usuário fixa como regra de escopo que socos e chutes contra outros jogadores são permitidos na partida. O JSON abaixo preserva integralmente os campos e critérios do plano registrado na tarefa.

```json
{
  "muda": [
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/02 - Controle livre do corpo inteiro/01 - Pesquisa técnica do controle livre do corpo inteiro.md — novo dossiê com evidências, alternativas, limites e cenários de validação para locomoção, equilíbrio e contatos entre jogadores e com a bola.",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/02 - Controle livre do corpo inteiro/00 - Escopo inicial.md — explicitar que a partida multiplayer permite socos, chutes, empurrões e puxões contra outros jogadores, separando-os de chutes na bola; registrar a topologia multiplayer como questão aberta.",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Organização dos modos.md — atualizar o resumo do modo e apontar para o dossiê técnico.",
    "docs-mentor/tarefas/abertas/TASK-DOC-003.json e TASK-DOC-003.md — preservar plano, alternativas, evidências, decisões e desfecho da tarefa.",
    "docs-mentor/tarefas/backlog.md e docs-mentor/contexto.json — registros de fila e contagens gerados pelo Mentor ao abrir/iniciar a tarefa; não editar manualmente."
  ],
  "criterios_aceite": [
    {
      "texto": "O dossiê cobre controle livre, equilíbrio/recuperação, chute na bola e contato jogador-jogador, distinguindo medições, inferências e lacunas.",
      "teste": "Revisão manual das seções do dossiê contra o modelo de pesquisa por modo; verificar que cada afirmação técnica tem fonte direta ou está marcada como inferência/desconhecida.",
      "evidencia": {
        "comando": "Revisão manual do dossiê contra o modelo de pesquisa por modo; node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "Dossiê inclui identificação, sete seções, evidência, cenários, síntese, lacunas e referências; verificador aprovou as cinco famílias documentais.",
        "executado_em": "2026-10-21 15:34:38 UTC",
        "log_ref": null,
        "resumo": "Estrutura e separação entre dados, inferências e lacunas conferidas."
      }
    },
    {
      "texto": "O escopo e a organização registram socos e chutes permitidos entre jogadores na partida multiplayer, sem confundi-los com ações contra a bola; local versus rede permanece não decidido.",
      "teste": "Inspecionar as seções de ações e perguntas abertas nos dois documentos de escopo e índice.",
      "evidencia": {
        "comando": "Revisão manual do escopo e do índice; node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "Os dois documentos dizem que socos/chutes podem atingir outros jogadores e distinguem isso do chute na bola; local versus rede permanece aberto; verificador aprovou as cinco famílias documentais.",
        "executado_em": "2026-10-21 15:34:38 UTC",
        "log_ref": null,
        "resumo": "Regra confirmada e topologia multiplayer não presumida."
      }
    },
    {
      "texto": "As referências primárias abrem e sustentam as afirmações atribuídas; dados de outras populações ou contextos não são tratados como parâmetros finais do jogo.",
      "teste": "Auditoria manual dos links e metadados da bibliografia no dossiê; executar node mentor.mjs verificar para as validações documentais declaradas pelo projeto.",
      "evidencia": {
        "comando": "Auditoria manual das fontes primárias abertas; node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "Metadados, amostras, unidades e condições principais conferidos nas publicações/documentações vinculadas; verificador aprovou marcadores, tetos, integridade referencial, carregamento e diretrizes arquiteturais.",
        "executado_em": "2026-10-21 15:34:38 UTC",
        "log_ref": null,
        "resumo": "Links e alegações conferidos; medidas externas não foram tratadas como constantes finais do jogo."
      }
    }
  ],
  "pedido_original": "Continuação da pesquisa autorizada anteriormente. Palavras disponíveis que definem o escopo: “socos e chutes seriam em multiplayer, partidas com outros jogarores. prossiga” e “a partida de futebol seria permitido chutes e socos, é a iedai”.",
  "solucao_sugerida": null,
  "alternativas_profissionais": [
    {
      "pratica": "Controle por feedback de um bípede fisicamente simulado, exemplificado por SIMBICON: passos e poses de junta respondem ao estado e a perturbações.",
      "pegaria_o_caso": "Sim como base para locomoção orientada pelo jogador e recuperação depois de impactos; o estudo do SIMBICON mostra caminhada, corrida e resposta a empurrões, mas ainda exige adaptação para um humanoide com braços, socos/chutes intencionais e contatos entre jogadores.",
      "custo": "Exige corpos articulados, atuadores/controladores, limites e calibração; o artigo é uma técnica de controle, não um componente Bevy pronto."
    },
    {
      "pratica": "Controle preditivo de corpo inteiro ou de dinâmica centroidal com ajuste de colocação do pé e momento angular.",
      "pegaria_o_caso": "Em princípio pode planejar recuperação e apoio sob perturbações, mas o custo e a complexidade não se justificam sem um critério de estabilidade que o controlador reativo não alcance.",
      "custo": "Otimização por passo, modelo de dinâmica e custo computacional/ajuste maiores; manter previsibilidade de resposta em jogo pode exigir aproximações."
    },
    {
      "pratica": "Animação cinemática ou referência de movimento com proxies físicos para colisão, eventualmente evoluindo para ragdoll parcial.",
      "pegaria_o_caso": "Serve como baseline mais simples de apresentação e leitura das ações; não entrega por si só resposta bilateral convincente de equilíbrio e recuperação quando dois jogadores se atingem.",
      "custo": "Requer conciliar trajetória animada com colisões e evitar que a pose visual se separe do corpo que colidiu; adicionar proxies dinâmicos aumenta integração."
    }
  ],
  "problema_canonico": "Controle dinâmico de locomoção bípede articulada e recuperação do equilíbrio sob perturbações, junto a colisões bilaterais entre múltiplos corpos. Replicação/sincronização de jogo em rede é um problema separado e permanece indefinido.",
  "discordancia": {
    "o_que_faria_diferente": "Separar explicitamente três famílias de contato: jogador-bola, jogador-jogador passivo (choque de corpos) e ação intencional jogador-jogador (soco, chute, empurrão, puxão). Modelar primeiro os invariantes físicos e de controle; tratar sincronização multiplayer apenas depois de confirmar se a partida é local ou em rede.",
    "o_que_preocupa": "O solver atual e as diretrizes existentes cobrem golpes prescritos contra a bola, não um elenco de jogadores articulados em contato recíproco. Misturar os dois contratos pode duplicar impulsos ou deixar o jogador sem reação. Os dados de boxe e ergonomia não podem virar parâmetros universais de jogo.",
    "o_que_existe_pronto_80_porcento": "Rapier com plugin Bevy fornece corpos rígidos, juntas e contatos; MuJoCo fornece dinâmica articulada e modelos de referência. Nenhum resolve sozinho controle de jogador, regras das ações ou topologia multiplayer, e trocar/adicionar um solver precisa ser avaliado contra o solver de bola existente."
  },
  "estado_da_arte": {
    "implementacoes_consolidadas": [
      "SIMBICON (Yin, Loken e van de Panne, SIGGRAPH 2007): controlador de feedback para locomoção física de bípedes, com caminhada em várias direções, corrida e exemplos de resposta a empurrões; é publicação/técnica, não dependência pronta.",
      "Rapier/bevy_rapier: opção Rust/Bevy para corpos rígidos, juntas e contatos; fornece a infraestrutura física, não um controlador humanoide nem a semântica das ações. Licença Apache-2.0; compatibilidade exata com Bevy 0.15 deve ser revalidada antes de qualquer adoção.",
      "MuJoCo: simulador de dinâmica multijunta com contato e modelos humanoides de referência, sob Apache-2.0; bom comparador/prototipador, mas a integração com o ECS e a renderização Bevy não é direta.",
      "Animação por referência com proxies físicos: baseline de produção para leitura visual e colisões simples; insuficiente como solução única quando equilíbrio, reação bilateral e recuperação são objetivos centrais."
    ],
    "motivo_descarte": "Esta tarefa pesquisa o modo e não escolhe nem introduz um motor. SIMBICON precisa ser adaptado ao controle e ao modelo corporal do produto. Rapier e MuJoCo criam custo de integração e de autoridade de contato com o solver de bola atual; não são substituições plug-and-play do modo inteiro. Animação com proxies reduz custo, mas não cumpre sozinha o requisito de reação física entre jogadores.",
    "o_que_resta_construir": "Mesmo usando infraestrutura pronta, ainda seriam necessários o modelo corporal e seus parâmetros, o mapeamento de entrada em atuadores, movimentos de soco/chute, regras/estados dos contatos entre jogadores, recuperação, interação coerente com a bola, apresentação ligada à pose física e validação. Se o multiplayer for em rede, replicação e autoridade exigirão pesquisa própria."
  },
  "custo_de_oportunidade": {
    "o_que_existe_pronto": "SIMBICON e estudos de controle; Rapier/bevy_rapier e MuJoCo como infraestrutura física; nenhum item é uma implementação integrada de partida multiplayer com corpo articulado e ações de contato.",
    "custo_estimado": "Sem custo de compra identificado para as opções de código aberto consultadas; integração e manutenção não foram cotadas nem pertencem a esta tarefa.",
    "dependencias_ou_infra": "Nenhuma dependência nova nesta tarefa. Uma futura adoção de outro solver exigiria avaliar integração com Bevy, com os contatos atuais da bola e com a necessidade de simular múltiplos jogadores.",
    "tempo_substituido": "Não estimável com evidência nesta fase documental; não há implementação nem fronteira de integração decididas para comparar semanas economizadas."
  },
  "impacto": "Mudança documental restrita à pesquisa e navegação do modo Futebol de campo. Registra impactos futuros em modelagem de corpo articulado, controle de equilíbrio, contatos corpo-corpo e, se a partida for em rede, em sincronização. Nenhum código, solver ou dependência é alterado nesta tarefa.",
  "riscos": [
    "Força e massa efetiva medidas em boxe, ergonomia ou futebol variam por pessoa, gesto, alvo, população e aparato; transportá-las diretamente para parâmetros do jogo seria falsa precisão.",
    "A habilidade existente e o interator atual são centrados em contatos do corpo com a bola; tratá-los como prova de suporte a jogadores articulados em contato recíproco seria incorreto.",
    "A palavra multiplayer confirma outros jogadores como alvos e participantes da partida, mas não determina se são locais ou remotos; escolher autoridade, rollback ou replicação agora seria decisão sem requisito.",
    "O contexto atual descreve uso do produto como somente pelo autor e matriz de autorização local; isso documenta o estado atual, mas não deve ser confundido com uma decisão de produto contra multiplayer."
  ],
  "dependencias_novas": [],
  "proporcionalidade": "Pediram a pesquisa de um modo de futebol de controle livre e esclareceram que socos e chutes contra outros jogadores são parte da partida multiplayer. Proponho um único dossiê do modo mais atualizações curtas no escopo e no índice, porque a unidade de pesquisa do projeto é o modo e porque o conteúdo novo precisa ficar navegável sem duplicar a base física da bola. A tarefa não implementa personagens, rede, engine ou dependências.",
  "restricoes_reavaliadas": [],
  "meio_de_validacao": {
    "tipo": "documental",
    "meio": "passos",
    "o_teste_cobre": "Presença das seções do modelo, distinção entre achados medidos/inferências/lacunas, links primários e consistência dos dois documentos de navegação.",
    "por_que_nao_basta": "Validação documental não comprova estabilidade de uma simulação; essa tarefa não altera código e não declara um gate de produto aprovado.",
    "porque_nao_automatizado": "A checagem de links e estrutura pode ser automatizada em parte, mas classificar se uma fonte sustenta uma afirmação e se o contexto experimental foi respeitado exige leitura humana.",
    "roteiro": "Executar node mentor.mjs verificar; abrir o novo dossiê e conferir cada referência, população, unidade e condição experimental; confirmar que a ação entre jogadores e o alvo bola estão descritos separadamente; confirmar que local versus rede continua explicitamente aberto. Nenhum gate de produto será executado para uma mudança só documental.",
    "artefato": "Dossiê técnico de controle livre do corpo inteiro e atualizações do escopo/índice do futebol de campo.",
    "casos": "Controle de locomoção; empurrão recebido em diferentes fases do passo; contato excêntrico; chute na bola; soco/chute contra outro jogador; empurrão/puxão; recuperação; corpo ativo contra corpo ativo; pergunta em aberto de rede."
  },
  "composicao": null,
  "versao": 2,
  "reguas_de_medicao": {
    "piso": null,
    "teto": null,
    "padrao": null
  },
  "decisoes_aplicaveis": [
    {
      "adr": "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
      "diretriz": "Manter dossiês organizados por modo, reaproveitar a base de contatos da bola e só generalizar o motor após comparar vários modos.",
      "aplicacao": "Criar o dossiê dentro do modo Futebol de campo/Controle livre; referenciar o dossiê compartilhado de bola e não duplicar dados físicos da bola; não propor abstração geral nem escolha de solver nesta rodada.",
      "excecoes": "Nenhuma. A ação jogador-jogador é conteúdo próprio deste modo e fica no dossiê específico."
    }
  ],
  "reuso": {
    "existentes": [
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md e 01 - Modelo de pesquisa por modo de jogo.md — estrutura e níveis de evidência.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Base compartilhada/5.1 - Interações da bola com o corpo humano e a trave.md — resultados de contato jogador-bola já reunidos.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa.md — contexto de articulação, sem confundir o modo focado com controle livre.",
      "docs-mentor/skills/bevy-articulated-mechanics/SKILL.md e docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md — convenções atuais para golpes articulados e limites do interator existente.",
      "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md — fronteira por modalidade e regra de generalização após evidência."
    ],
    "novos": [
      {
        "artefato": "Dossiê técnico de pesquisa do controle livre do corpo inteiro.",
        "local": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/02 - Controle livre do corpo inteiro/01 - Pesquisa técnica do controle livre do corpo inteiro.md",
        "motivo": "O modo precisa de evidência própria sobre locomoção, equilíbrio e colisões jogador-jogador; os estudos existentes tratam principalmente do contato com a bola ou do modo focado."
      }
    ],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Exigida para descobrir contexto, mérito técnico, reuso, decisões e critérios antes da execução.",
        "origem": ".mentor/skills/planejamento/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Usada para confrontar o estudo novo com os contratos e limites já documentados para articulações e impactos no projeto; não altera a implementação.",
        "origem": "docs-mentor/skills/bevy-articulated-mechanics/SKILL.md"
      },
      {
        "nome": "consistencia-do-projeto",
        "motivo": "Aplicada para respeitar a organização por modo e evitar generalização prematura do motor.",
        "origem": "docs-mentor/skills/consistencia-do-projeto/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "alta",
      "dimensao_dominante": "incerteza",
      "justificativa": "O domínio combina controle de bípedes, equilíbrio sob perturbação, biomecânica de golpes e contratos multiplayer ainda incompletos; fontes medem populações e objetivos diferentes.",
      "perfil_modelo": "geral",
      "effort": "alto"
    },
    "execucao": {
      "complexidade": "alta",
      "dimensao_dominante": "incerteza",
      "justificativa": "A síntese exige distinguir dado experimental de parâmetro de jogo, integrar a ação jogador-jogador aos documentos já existentes e manter aberta a topologia de rede.",
      "perfil_modelo": "geral",
      "effort": "alto"
    }
  },
  "documentos_herdados": [
    ".mentor/nucleo.md",
    ".mentor/processos/tarefa.md",
    ".mentor/processos/planejamento.md",
    ".mentor/processos/teste.md",
    ".mentor/skills/planejamento/SKILL.md",
    "docs-mentor/skills/consistencia-do-projeto/SKILL.md",
    "docs-mentor/skills/bevy-articulated-mechanics/SKILL.md",
    "docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md",
    "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/01 - Modelo de pesquisa por modo de jogo.md"
  ]
}
```
<!-- mentor:plano:fim -->

## Decisoes tomadas

- O usuário confirmou que a partida é multiplayer e permite socos e chutes contra outros jogadores. O dossiê os trata como contato entre participantes, separado do chute direcionado à bola.
- Empurrar e puxar continuam no escopo inicial, mas suas regras e resultados também seguem sem decisão.
- Não escolhi multiplayer local ou em rede, autoridade física, sincronização, regras de equipe, dano, queda ou falta; a confirmação não define esses contratos.
- Não selecionei solver, dependência ou parâmetros antropométricos. A tarefa autorizada é de pesquisa documental.

## O que nao foi feito, e por que

- Não implementei personagem, combate, contatos jogador-jogador nem rede: isso está fora do plano aprovado, que entrega pesquisa e navegação documental.
- Não copiei forças de boxe ou de estudos de marcha para parâmetros do jogo, pois as populações, alvos e condições não são equivalentes.
- Não decidi a interação com companheiros/adversários nem efeitos como dano, atordoamento ou queda; o usuário confirmou que os golpes são permitidos, sem especificar essas regras.

## Testes de descoberta

Nenhum teste automatizado foi criado ou executado: não houve alteração de código. A matriz de cenários para uma futura implementação está em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/02 - Controle livre do corpo inteiro/01 - Pesquisa técnica do controle livre do corpo inteiro.md`.

## Aprendizados

- O contexto do projeto ainda descreve uso somente pelo autor e matriz de autorização local; isso expressa o estado atual e não substitui a nova intenção de jogo multiplayer.
- O código de `src/physics/interactor.rs` prepara golpes contra a bola, enquanto o modo solicitado exige estado físico de vários jogadores e resposta recíproca. Não assumir que o interator existente já oferece isso.
- A continuação de implementação precisará de requisito formal, modelo de jogador, resultado desejado dos golpes e, se for jogo em rede, decisão própria de topologia/sincronização.

## Roteiro Sugerido de Validacao Manual (Usuario)

Esta entrega é documental; não há mudança visual ou funcional pronta para testar no aplicativo. Como conferência da pesquisa, abra o escopo e o dossiê, confirme que os golpes contra outros jogadores estão explícitos e separados do chute na bola, e percorra as fontes para verificar contexto, amostra e unidades. A pergunta “multiplayer local ou em rede?” deve continuar aparecendo como aberta.

## Desfecho e Validacao Real
Pendente de autorização de finalização (Portão 2). A seção será registrada antes de fechar a tarefa.
