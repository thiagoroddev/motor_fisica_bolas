# TASK-DOC-003 · Pesquisar as interações físicas de tênis de mesa, tênis de campo, beisebol e basquete

<!-- mentor:plano:inicio -->
## Plano original aprovado — Futebol de campo (preservado)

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
## Revisão do plano aprovada — quatro modos

O usuário aprovou a ampliação do escopo para tênis de mesa, tênis de campo, beisebol e basquete, mantendo o estilo do estudo anterior de futebol. A orientação vigente concentra a pesquisa no objetivo físico e nas lacunas do interator; regras esportivas e dados já pesquisados das bolas ficam fora. O plano original acima permanece integral como histórico. O JSON abaixo é o plano vigente para esta revisão.

```json
{
  "muda": [
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Tênis de mesa/01 - Interação física da raquete, braço e bola.md — novo estudo da devolução, do contato com a borracha e da reação no braço.",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Tênis de campo/01 - Interação física da raquete, braço e bola.md — novo estudo de encordoamento, impacto excêntrico, resposta do punho e lacuna da rede como contato ambiental.",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Beisebol/01 - Interação física do taco, mãos e bola.md — novo estudo da rebatida, da inércia do taco, do contato oblíquo e das duas pegadas.",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Basquete/01 - Interação física da mão, braço e bola.md — novo estudo de condução, recepção, passe e arremesso como ciclos de contato diferentes.",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Índice de interações físicas por modo.md — índice curto, lacunas comuns, cadeia de controle e ferramentas de referência.",
    "docs-mentor/tarefas/abertas/TASK-DOC-003.json e TASK-DOC-003.md — atualizar o título e o plano vigente; preservar integralmente o plano original de futebol e o histórico já registrado.",
    "docs-mentor/tarefas/abertas/TASK-DOC-002.json — removido da reserva pelo comando de absorção; docs-mentor/tarefas/concluidas/2026-10-21--13h35--TASK-DOC-002--ABSORVIDA.json — registro arquivado com absorvida_por=TASK-DOC-003.",
    "docs-mentor/tarefas/backlog.md, docs-mentor/tarefas/reserva.md, docs-mentor/tarefas/concluidas/0-indice-2026-10.md, docs-mentor/tarefas/concluidas/0-indice.md e docs-mentor/contexto.json — vistas e contagens regeneradas pelo Mentor após a absorção."
  ],
  "criterios_aceite": [
    {
      "texto": "Existem quatro dossiês, um por modo, seguindo a estrutura do estudo anterior de futebol e o modelo de pesquisa por modo: objetivo físico, ação/ciclo, corpos e contatos, evidência, estado do código, lacunas, técnicas consideradas, cenários de validação e síntese.",
      "teste": "Revisão manual dos quatro dossiês contra docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/01 - Modelo de pesquisa por modo de jogo.md; executar node mentor.mjs verificar.",
      "evidencia": {
        "comando": "Revisão manual dos quatro dossiês e do modelo de pesquisa por modo; node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "Quatro dossiês individuais e índice criados com objetivo, ciclo, entidades, evidência, estado do código, lacunas, alternativas, cenários e síntese; verificador aprovou as cinco famílias documentais.",
        "executado_em": "2026-10-21 16:42:22 UTC",
        "log_ref": null,
        "resumo": "Quatro dossiês individuais e índice criados com objetivo, ciclo, entidades, evidência, estado do código, lacunas, alternativas, cenários e síntese; verificador aprovou as cinco famílias documentais."
      }
    },
    {
      "texto": "Os estudos de contato e movimento usam fontes primárias rastreáveis, registram população, aparelho, condição e unidade quando publicados, e separam medidas, inferências e dados que faltam.",
      "teste": "Abrir as publicações vinculadas e conferir se cada afirmação atribuída é sustentada; não converter resultados de uma amostra ou equipamento em constantes universais.",
      "evidencia": {
        "comando": "Auditoria das fontes primárias consultadas e dos metadados citados; node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "As publicações e os resumos primários consultados sustentam as afirmações atribuídas; diferenças entre experimento, simulação e cinemática estão identificadas, e dados insuficientes foram marcados como lacuna. Verificador aprovado.",
        "executado_em": "2026-10-21 16:42:22 UTC",
        "log_ref": null,
        "resumo": "As publicações e os resumos primários consultados sustentam as afirmações atribuídas; diferenças entre experimento, simulação e cinemática estão identificadas, e dados insuficientes foram marcados como lacuna. Verificador aprovado."
      }
    },
    {
      "texto": "Os quatro dossiês reutilizam os documentos de bola sem duplicar seus parâmetros, não pesquisam regras esportivas e não propõem alteração de código ou adoção de dependência.",
      "teste": "Inspecionar os vínculos das bolas e as seções de escopo; conferir que a pesquisa se mantém na ação, no contato e nas lacunas do interator.",
      "evidencia": {
        "comando": "Revisão manual dos escopos e vínculos de bola; node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "Os quatro documentos remetem às sínteses canônicas das bolas, não repetem tabelas de parâmetros e declaram regras fora do escopo. Verificador aprovou integridade referencial.",
        "executado_em": "2026-10-21 16:42:22 UTC",
        "log_ref": null,
        "resumo": "Os quatro documentos remetem às sínteses canônicas das bolas, não repetem tabelas de parâmetros e declaram regras fora do escopo. Verificador aprovou integridade referencial."
      }
    },
    {
      "texto": "O registro do TASK-DOC-003 preserva o plano anterior de futebol, registra a revisão aprovada para os quatro modos e o TASK-DOC-002 consta como absorvido por TASK-DOC-003.",
      "teste": "Inspecionar o JSON e a narrativa de TASK-DOC-003, o estado de TASK-DOC-002 e a saída de node mentor.mjs verificar.",
      "evidencia": {
        "comando": "Inspeção de TASK-DOC-003, registro arquivado de TASK-DOC-002 e node mentor.mjs verificar",
        "codigo_saida": 0,
        "saida": "Plano antigo de futebol permanece integral no histórico; revisão vigente está no JSON e na narrativa; TASK-DOC-002 consta arquivado com absorvida_por=TASK-DOC-003. Verificador aprovado.",
        "executado_em": "2026-10-21 16:42:22 UTC",
        "log_ref": null,
        "resumo": "Plano antigo de futebol permanece integral no histórico; revisão vigente está no JSON e na narrativa; TASK-DOC-002 consta arquivado com absorvida_por=TASK-DOC-003. Verificador aprovado."
      }
    }
  ],
  "pedido_original": "O usuário pediu que a pesquisa siga o mesmo estilo da pesquisa anterior de futebol de campo, concentrada no objetivo do jogo e no que ainda falta, e esclareceu que não é necessário pesquisar regras esportivas porque a documentação do projeto já contém essa pesquisa. O usuário aprovou o plano de quatro dossiês separados (tênis de mesa, tênis de campo, beisebol e basquete), um índice curto, replanejamento do TASK-DOC-003 e absorção do TASK-DOC-002.",
  "solucao_sugerida": null,
  "alternativas_profissionais": [
    {
      "pratica": "Manter o solver especializado da bola e representar cada interator como corpo rígido com massa, tensor de inércia e resposta bilateral.",
      "pegaria_o_caso": "Preserva o modelo atual de deformação e spin da bola e permite calcular recuo da raquete, taco e mão a partir do contato; o código atual ainda não aplica a reação ao interator.",
      "custo": "Exige explicitar corpos, juntas, pontos de contato, propriedades por modalidade e integração da resposta nos segmentos."
    },
    {
      "pratica": "Rapier com plugin Bevy como infraestrutura de corpos, juntas, contatos e CCD; Rapier é Apache-2.0 e a lista oficial do Bevy identifica o plugin para Bevy 0.20 também sob Apache-2.0.",
      "pegaria_o_caso": "Pode fornecer colisores e corpos articulados reutilizáveis para as bancadas dos quatro modos.",
      "custo": "Não fornece parâmetros de borracha, cordas, taco ou mão e não substitui automaticamente o solver especializado da bola; compatibilidade com o fork local e integração ainda precisam de prova."
    },
    {
      "pratica": "MuJoCo como simulador/referência offline de dinâmica articulada, contatos e atuadores; licença Apache-2.0.",
      "pegaria_o_caso": "Pode servir para comparar uma bancada de braço, mão e implemento antes de escolher como integrar a física no Bevy.",
      "custo": "É biblioteca C/C++ e não uma integração ECS pronta; importar um modelo de demonstração não fornece parâmetros anatômicos ou esportivos validados."
    }
  ],
  "problema_canonico": "Dinâmica de impacto oblíquo e contato com atrito/complacência entre bola e interator móvel, acoplada à dinâmica articulada da mão, do braço ou do implemento. No basquete, também há contato multi-ponto e transições entre empurrar, absorver, guiar e liberar.",
  "discordancia": {
    "o_que_faria_diferente": "Manter quatro dossiês específicos conectados por um índice, mas só extrair uma arquitetura compartilhada depois de comparar as medições e os contratos de contato entre os modos.",
    "o_que_preocupa": "O código usa presets escalares genéricos para raquete/taco e calcula a bola sem atualizar o interator. Fontes de populações, equipamentos e condições distintas podem induzir falsa precisão se forem tratadas como parâmetros finais; a pesquisa também não fecha controle, topologia de jogo ou rede ambiental.",
    "o_que_existe_pronto_80_porcento": "Rapier com plugin Bevy oferece infraestrutura de corpos, juntas, contatos e CCD; MuJoCo oferece simulação multijunta, contato e atuadores. Ambos são referências consolidadas, mas não cobrem os contatos esportivos calibrados nem substituem automaticamente o solver da bola."
  },
  "estado_da_arte": {
    "implementacoes_consolidadas": [
      "Solver especializado do projeto: Rust/Bevy, sem dependência adicional, com resposta de impacto da bola e spin; no código consultado, o interator é prescrito e não recebe a resposta do impulso.",
      "Rapier e plugin Bevy: engine Rust aberta, Apache-2.0; documentação oficial cobre corpos rígidos, juntas e CCD, e o catálogo do Bevy lista integração para Bevy 0.20. Não oferece os modelos de contato esportivo específicos destes dossiês.",
      "MuJoCo: simulador aberto sob Apache-2.0 para estruturas multijunta, contatos e atuadores; serve como referência offline, mas a integração com o ECS e o solver de bola precisa ser construída."
    ],
    "motivo_descarte": "Esta tarefa é documental e não adota um motor. O solver existente não entrega reação bilateral; Rapier introduziria outra autoridade de contato a integrar com a bola especializada; MuJoCo é uma biblioteca C/C++ externa ao Bevy/ECS e adequada aqui apenas como comparador. Nenhuma opção resolve, sem trabalho, borracha, cordas, massas/inércias esportivas e contatos da mão.",
    "o_que_resta_construir": "Em qualquer opção será necessário obter parâmetros por equipamento e população, definir proxies e juntas, converter entrada em atuadores limitados, garantir resposta coerente nos dois lados, modelar os contatos complacentes próprios de cada par e derivar cenários reproduzíveis. A escolha de ferramenta e a integração de código não fazem parte desta tarefa."
  },
  "custo_de_oportunidade": {
    "o_que_existe_pronto": "Rapier/bevy_rapier e MuJoCo cobrem partes substanciais da infraestrutura de corpos rígidos/articulados; o solver do projeto mantém a dinâmica especializada da bola.",
    "custo_estimado": "Sem custo de compra identificado nas opções abertas consultadas; esforço de integração, manutenção e eventual comparação não foi estimado nesta pesquisa documental.",
    "dependencias_ou_infra": "Nenhuma dependência nova. A lista oficial do Bevy mostra bevy_rapier para 0.20, mas isso não comprova integração com o fork local 0.20.0-dev nem convivência com o solver atual.",
    "tempo_substituido": "Não estimável sem uma bancada, contrato de integração e critérios de fidelidade escolhidos."
  },
  "impacto": "Mudança documental em cinco artefatos novos, replanejamento de TASK-DOC-003 e absorção da reserva TASK-DOC-002. Nenhum código, dependência, parâmetro de produção ou gate de produto é alterado. O estudo mantém a organização por modo da ADR e referencia as fontes canônicas de cada bola.",
  "riscos": [
    "Resultados de impacto e biomecânica são condicionados ao equipamento, velocidade, população, aparelho e ponto de contato publicados; copiá-los diretamente como constantes de jogo seria falsa precisão.",
    "O golpeador atual usa valores escalares genéricos e não aplica a reação do impulso ao interator; tratá-lo como personagem/implemento articulado completo contrariaria o código.",
    "Para mão–bola no basquete, as fontes consultadas descrevem coordenação, pressão ou cinemática, mas não entregam um modelo geral de força-tempo e fricção para todos os ciclos.",
    "O estudo principal de taco citado começa com bola estacionária; rebatida contra bola lançada exige uma validação adicional.",
    "docs-mentor/contexto.json ainda declara Bevy 0.15 e src/physics/kinematics.rs, enquanto Cargo.toml aponta para ../bevy, cuja versão local é 0.20.0-dev, e esse arquivo não existe em src/. A divergência é registrada, não corrigida nesta pesquisa."
  ],
  "dependencias_novas": [],
  "proporcionalidade": "Pediram a pesquisa no estilo do primeiro estudo de futebol, para quatro modos cujos interatores e ciclos são diferentes, sem repetir as propriedades já pesquisadas das bolas e sem regras. Proponho quatro dossiês e um índice porque cada modo precisa de evidência, objetivo, interator e lacunas próprias; o índice resume o que o código já compartilha. Cinco documentos são do tamanho do pedido e permitem comparar sem criar uma abstração de motor antecipada.",
  "restricoes_reavaliadas": [],
  "meio_de_validacao": {
    "tipo": "documental",
    "meio": "passos",
    "o_teste_cobre": "Estrutura de cada dossiê conforme o modelo, fidelidade das afirmações às fontes, separação de medida/inferência/lacuna, reuso sem duplicar os dados da bola, ausência de pesquisa de regras e consistência da absorção/replanejamento.",
    "por_que_nao_basta": "A checagem documental não valida a dinâmica de um jogo implementado. Nenhuma alteração de produto ou critério de simulação faz parte desta rodada.",
    "porque_nao_automatizado": "O verificador cobre a estrutura e integridade documental; a classificação da evidência e a leitura crítica das condições experimentais ainda exigem revisão humana.",
    "roteiro": "Executar node mentor.mjs verificar; abrir os quatro dossiês e conferir as referências primárias, unidade, população, aparato e condição atribuídos; confirmar que não há pesquisa de regras nem tabelas duplicadas de bolas; conferir os links de navegação, o replanejamento de TASK-DOC-003 e a absorção de TASK-DOC-002. Nenhum teste de produto será executado.",
    "artefato": "Quatro dossiês de interator, índice compartilhado e registro atualizado da tarefa ativa.",
    "casos": "Tênis de mesa: contato normal/oblíquo, spin recebido e excêntrico; tênis de campo: encordoamento, ponto de impacto, punho e contato ambiental da rede; beisebol: ponto ao longo do taco, impacto oblíquo, duas pegadas e bola lançada; basquete: condução, recepção, passe, arremesso e liberação."
  },
  "composicao": null,
  "versao": 3,
  "reguas_de_medicao": {
    "piso": null,
    "teto": null,
    "padrao": null
  },
  "decisoes_aplicaveis": [
    {
      "adr": "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
      "diretriz": "Manter dossiês por modo, reutilizar a base física da bola e só generalizar o motor após comparar vários modos.",
      "aplicacao": "Criar quatro dossiês por modo e um índice, referenciar cada síntese canônica da bola e comparar os mecanismos compartilhados sem propor uma abstração de motor ou dependência nesta rodada.",
      "excecoes": "Nenhuma."
    }
  ],
  "reuso": {
    "existentes": [
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md e 01 - Modelo de pesquisa por modo de jogo.md — método e estrutura de evidência.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/5.2 - Movimento articulado dos personagens - técnicas, dados e roteiro de pesquisa.md — estilo de pesquisa e separação entre alvo, controle, dinâmica e apresentação.",
      "docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/ping-pong/3. Síntese em uma única bola de ping-pong.md; pesquisa-bolas/tenis de campo/3. Síntese em uma única bola de tênis.md; pesquisa-bolas/beisebol/3. Síntese em uma única bola de baseball - beisebol.md; pesquisa-bolas/Basquete/3-Síntese em uma única bola de basquete.md — fontes de dados das bolas, consultadas sem duplicação.",
      "src/physics/interactor.rs e src/physics/solver.rs — estado real do interator e do cálculo de contato para registrar lacunas de forma verificável.",
      "docs-mentor/skills/bevy-articulated-mechanics/SKILL.md, padrão de stack correspondente e ADR de pesquisa por modo — diretrizes de resposta bilateral, excentricidade, organização e generalização."
    ],
    "novos": [
      {
        "artefato": "Quatro dossiês de pesquisa por modo.",
        "local": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/{Tênis de mesa,Tênis de campo,Beisebol,Basquete}/01 - Interação física ...md",
        "motivo": "Cada interação tem evidência e dados faltantes próprios; um documento único misturaria contatos incompatíveis e diluiria o objetivo de cada modo."
      },
      {
        "artefato": "Índice curto de pesquisas de interação.",
        "local": "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Índice de interações físicas por modo.md",
        "motivo": "Tornar os quatro estudos navegáveis e registrar apenas mecanismos comuns já sustentados, sem criar tarefa ou arquitetura adicional."
      }
    ],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Obrigatória para o replanejamento aprovado, avaliação de alternativas, reuso, risco e validação.",
        "origem": ".mentor/skills/planejamento/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Aplicada para avaliar o contato excêntrico, articulação, resposta bilateral e limites do interator atual.",
        "origem": "docs-mentor/skills/bevy-articulated-mechanics/SKILL.md"
      },
      {
        "nome": "consistencia-do-projeto",
        "motivo": "Aplicada para respeitar a ADR de pesquisas por modo e evitar duplicação dos dados das bolas ou abstração prematura.",
        "origem": "docs-mentor/skills/consistencia-do-projeto/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "alta",
      "dimensao_dominante": "incerteza",
      "justificativa": "As quatro modalidades usam contatos e bases de evidência diferentes; é necessário separar medidas publicadas, hipóteses de modelo e parâmetros do protótipo.",
      "perfil_modelo": "geral",
      "effort": "alto"
    },
    "execucao": {
      "complexidade": "alta",
      "dimensao_dominante": "profundidade_raciocinio",
      "justificativa": "A síntese documental exige comparar quatro ciclos de interação com o código real, checar fontes primárias e preservar o histórico da tarefa replanejada.",
      "perfil_modelo": "geral",
      "effort": "alto"
    }
  },
  "documentos_herdados": [
    ".mentor/nucleo.md",
    ".mentor/processos/tarefa.md",
    ".mentor/processos/planejamento.md",
    ".mentor/processos/analise-de-impacto.md",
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

## Achados relevantes para a revisão atual

A inspeção de src/physics/interactor.rs e src/physics/solver.rs confirmou que o golpeador atual usa massa efetiva para calcular a resposta, mas somente a bola recebe a atualização de velocidade e spin. Não há mão articulada para condução/recepção do basquete, nem corpo dinâmico específico de raquete ou taco.

A documentação de contexto ainda declara Bevy 0.15 e referencia src/physics/kinematics.rs; Cargo.toml aponta para ../bevy na versão 0.20.0-dev e o arquivo de cinemática não existe em src/. A divergência foi registrada para uma tarefa própria e não altera o escopo atual.

As seções de decisões, limites, descoberta e validação abaixo pertencem ao escopo anterior de Futebol e ficam preservadas como histórico; não substituem o plano vigente acima.
<!-- mentor:plano:fim -->

## Decisões do plano original de Futebol — preservadas

- O usuário confirmou que a partida é multiplayer e permite socos e chutes contra outros jogadores. O dossiê os trata como contato entre participantes, separado do chute direcionado à bola.
- Empurrar e puxar continuam no escopo inicial, mas suas regras e resultados também seguem sem decisão.
- Não escolhi multiplayer local ou em rede, autoridade física, sincronização, regras de equipe, dano, queda ou falta; a confirmação não define esses contratos.
- Não selecionei solver, dependência ou parâmetros antropométricos. A tarefa autorizada é de pesquisa documental.

## Limites do plano original de Futebol — preservados

- Não implementei personagem, combate, contatos jogador-jogador nem rede: isso está fora do plano aprovado, que entrega pesquisa e navegação documental.
- Não copiei forças de boxe ou de estudos de marcha para parâmetros do jogo, pois as populações, alvos e condições não são equivalentes.
- Não decidi a interação com companheiros/adversários nem efeitos como dano, atordoamento ou queda; o usuário confirmou que os golpes são permitidos, sem especificar essas regras.

## Descobertas do plano original — preservadas

Nenhum teste automatizado foi criado ou executado: não houve alteração de código. A matriz de cenários para uma futura implementação está em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/02 - Controle livre do corpo inteiro/01 - Pesquisa técnica do controle livre do corpo inteiro.md`.

## Aprendizados do plano original — preservados

- O contexto do projeto ainda descreve uso somente pelo autor e matriz de autorização local; isso expressa o estado atual e não substitui a nova intenção de jogo multiplayer.
- O código de `src/physics/interactor.rs` prepara golpes contra a bola, enquanto o modo solicitado exige estado físico de vários jogadores e resposta recíproca. Não assumir que o interator existente já oferece isso.
- A continuação de implementação precisará de requisito formal, modelo de jogador, resultado desejado dos golpes e, se for jogo em rede, decisão própria de topologia/sincronização.

## Roteiro original de validação manual — preservado

Esta entrega é documental; não há mudança visual ou funcional pronta para testar no aplicativo. Como conferência da pesquisa, abra o escopo e o dossiê, confirme que os golpes contra outros jogadores estão explícitos e separados do chute na bola, e percorra as fontes para verificar contexto, amostra e unidades. A pergunta “multiplayer local ou em rede?” deve continuar aparecendo como aberta.

## Desfecho e validação do escopo original — preservados
O encerramento do escopo original de futebol foi substituído pelo replanejamento para quatro modos e permanece aqui como histórico. O desfecho vigente desta tarefa está registrado ao final da narrativa.

## Desfecho e Validação Real

### Resultado observado

A tarefa entrega quatro dossiês ampliados e um índice comparativo para tênis de mesa, tênis de campo, beisebol e basquete. Cada dossiê descreve o objetivo físico, as etapas da ação, os contatos, evidências de diferentes tipos, o estado do protótipo, famílias de modelos, perguntas abertas e casos para uma bancada futura. A pesquisa permanece aberta a alternativas; não escolhe uma arquitetura nem apresenta parâmetros de literatura como constantes finais.

O usuário pediu que esta etapa fosse uma base de pesquisa mais ampla para fundamentar decisões, com síntese posterior. Os documentos mantêm essa direção. Regras esportivas não foram pesquisadas, e os parâmetros das bolas continuam nas sínteses canônicas de pesquisa-bolas. Nenhum código ou dependência foi alterado, portanto o comportamento do produto não mudou.

### Evidências e limites observados

- No tênis de mesa, estudos sobre camadas da raquete variam incidência e spin; os modelos podem aproximar velocidade de saída e ainda divergir em spin e desvio. Há também análise de massa reduzida da raquete por ponto da face e estudos cinemáticos de atletas.
- No tênis de campo, medições de impacto oblíquo indicam resposta tangencial dependente do ângulo; trabalhos sobre impacto excêntrico separam simulação dinâmica de medições humanas.
- No beisebol, ensaios com taco acionado por máquina e bola parada isolam a colisão oblíqua, enquanto modelos multissegmentares descrevem a geração de velocidade do taco. Esses protocolos não substituem rebatida contra bola em movimento.
- No basquete, há dados humanos de coordenação, pressão e cinemática de liberação, mas eles não constituem uma lei completa de força-tempo para a mão. O drible robótico ajuda a comparar complacência, mas seus valores não representam mão humana.

A principal armadilha foi misturar evidência de materiais, atletas, equipamento, simulação e robótica como se fossem uma mesma população ou um mesmo fenômeno. Os dossiês explicitam população, aparato e limites quando publicados, distinguem medidas de modelos e deixam visíveis as lacunas diretas de força e reação no corpo.

### Estado do protótipo e discrepâncias registradas

A leitura do código confirma que o interator atual fornece velocidade e massa efetiva para o cálculo do impacto, mas o solver aplica a resposta à bola. O protótipo ainda não tem uma mão dinâmica para os ciclos de condução/recepção, nem corpos articulados de raquete/taco que recebam o impulso. Essa observação delimita o que os presets atuais podem sustentar; não foi transformada em alteração de código nesta tarefa.

Permanece registrada a divergência entre o contexto, que declara Bevy 0.15 e referencia src/physics/kinematics.rs, e o manifesto local, que aponta para ../bevy na versão 0.20.0-dev, sem esse arquivo em src/. Também permanece no histórico a diferença entre a intenção anterior de partida multiplayer e o contexto que descreve uso somente pelo autor/local. Esta tarefa documental não reconcilia essas informações nem decide a topologia multiplayer.

### Validação e gates

- node mentor.mjs verificar: **APROVADO**. O verificador confirmou marcadores, tetos de texto, integridade de ponteiros/links e inventário de regras, além das diretrizes carregadas.
- git diff --check: **APROVADO**, sem erros de espaço em branco no diff.
- Validação manual de produto: **não se aplica**, registrada pelo Mentor. É uma tarefa DOC sem impacto executável no produto.
- Gates de tipos, lint, testes e build: **NÃO EXECUTADOS**. Não houve alteração de código; esses resultados não são apresentados como aprovados.

A validação documental não comprova fidelidade física em uma implementação futura. Ela confirma a estrutura e os vínculos dos documentos; a leitura crítica das evidências permanece registrada no conteúdo.

### Varredura dos achados obrigatórios

- Segurança: nenhum novo risco encontrado nos documentos desta tarefa; não foram alterados código nem dependências.
- Dados pessoais: nenhum dado pessoal foi acrescentado; as referências apontam para fontes públicas.
- Performance: sem mudança executável, não há impacto de desempenho nesta entrega.
- Requisitos ausentes ou contraditos: as divergências multiplayer/contexto e Bevy/caminho de código acima permanecem registradas como questões pendentes de reconciliação; não foram resolvidas nesta rodada.
- Gates sem verificação: não foi identificado gate vazio. O verificador do Mentor valida integridade documental, mas não pretende validar a verdade biomecânica das fontes; essa leitura foi feita separadamente e seus limites estão descritos.

Nenhum achado novo de classe 1–5 surgiu nesta rodada e nenhuma tarefa adicional foi criada. O estado pré-existente modificado de docs/.obsidian/workspace.json permanece fora da entrega e foi preservado, sem inclusão no commit desta tarefa.

### Aprendizados

A comparação entre modos é útil para revelar perguntas comuns — massa efetiva, resposta tangencial e reação bilateral — mas não prova que as mesmas geometrias, parâmetros ou estados de controle sirvam para cada contato. A síntese posterior deve partir da evidência por modo e explicitar o que ainda precisa ser medido antes de converter alternativas em decisões.

```json mentor:memoria
{
  "resultado": "Quatro dossiês de pesquisa ampliada e um índice comparativo foram produzidos para tênis de mesa, tênis de campo, beisebol e basquete, mantendo alternativas e decisões em aberto.",
  "aprendizados": [
    "Evidências de bancada, atletas, modelos e robôs precisam permanecer separadas por aparato, população e limites de transferência.",
    "A comparação entre modos revela perguntas comuns, mas não valida uma geometria, parâmetro ou controlador universal."
  ],
  "limites_conhecidos": [
    "Os dossiês organizam evidência e lacunas; não demonstram fidelidade de uma implementação física.",
    "A resposta dinâmica dos interatores e a divergência de versão/caminho no contexto do projeto permanecem pendentes fora desta tarefa."
  ]
}
```
