# TASK-SPIKE-001 · Validar acoplamento físico de corpo articulado e contato do pé com a bola

## Plano anterior aprovado · 21/10/2026 (preservado integralmente)

<!-- mentor:plano-anterior:inicio -->
## Plano aprovado (replanejamento de 21/10/2026)

```json
{
  "versao": 2,
  "muda": [
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md — registrar a revisão histórica e corrigir as alternativas atuais.",
    "docs-mentor/tarefas/abertas/TASK-CHORE-001.json — corrigir a premissa refutada sem decidir antecipadamente o solver.",
    "docs-mentor/tarefas/abertas/TASK-SPIKE-001.json e .md — preservar este plano e registrar evidências, resultados e validação humana.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/avian/** — PoC descartável com Avian 0.8.0 e Bevy local.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/** — PoC descartável com Rapier 0.37.0 e Bevy local.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/solver-proprio/** — linha de base com solver próprio.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md — resultados, limites e recomendação; saída não importável."
  ],
  "criterios_aceite": [
    {
      "texto": "A compilação e a resolução de dependências de Avian 0.8.0 e Rapier 0.37.0 são verificadas contra o fork real Bevy 0.20.0-dev; cada comando, saída e eventual duplicação/falha semver é registrada.",
      "teste": "cargo check --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml e cargo check --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml"
    },
    {
      "texto": "Uma cadeia articulada mínima compara ausência de entrada com extensão independente do quadril e flexão do joelho no mesmo passo de 240 Hz e escala temporal definida; o resultado informa se o movimento deriva do estado físico e não de animação fixa.",
      "teste": "cargo run --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/<candidato>/Cargo.toml -- control"
    },
    {
      "texto": "Uma prova de contato pé–bola registra direção da bola, reação do jogador e se o acoplamento mantém uma única autoridade do solver próprio; relatório compara as três alternativas e recomenda próxima decisão sem importar código ao produto.",
      "teste": "cargo run --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/<candidato>/Cargo.toml -- contact; consultar .mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md"
    }
  ],
  "pedido_original": "Criar tarefa/épico para pesquisar e incorporar ideias de `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado em prática`. O mantenedor esclareceu que quatro comandos é uma hipótese: ações variam conforme fase e movimentos possíveis; o relógio começa provisoriamente em cinco segundos e tudo está em teste; coxa para trás e flexão do joelho/calcanhar rumo aos glúteos devem ter pelo menos dois controles independentes; abertura lateral e inclinação do tronco são candidatas; sem entrada a perna não sobe e o chute é fraco; o jogador se equilibra sobre uma perna; não usar animação fixa, e sim resposta física em câmera lenta; a direção da bola deve vir do contato do pé. A pesquisa será fatiada, começando por SPIKE. Após a primeira aprovação, evidência oficial atualizada revelou Avian e Rapier publicados para Bevy 0.20; o mantenedor aprovou replanejar a comparação no laboratório.",
  "solucao_sugerida": "Comparar Avian 0.8.0, Rapier 0.37.0 e solver articulado próprio em experimento isolado contra o fork local Bevy 0.20.0-dev, com rig mínimo, cadência/escala temporal e prova de contato pé–bola. Entregar relatório, sem alteração do produto.",
  "alternativas_profissionais": [
    {
      "pratica": "Avian 0.8.0: engine ECS de Bevy com corpos, juntas e colisão; pacote publicado declara Bevy ^0.20 (https://docs.rs/crate/avian3d/0.8.0).",
      "pegaria_o_caso": "Pode fornecer corpo/juntas do jogador; falta demonstrar compatibilidade com o fork local e a fronteira do contato com a bola customizada.",
      "custo": "Dependência só no laboratório e integração de schedules/contato; licença será conferida no pacote usado; semanas economizadas ainda dependem do experimento."
    },
    {
      "pratica": "Rapier/bevy_rapier3d 0.37.0: plugin de física Bevy com corpos, juntas e parâmetros de integração; declara Bevy ^0.20 (https://docs.rs/crate/bevy_rapier3d/0.37.0).",
      "pegaria_o_caso": "Pode fornecer dinâmica e juntas do jogador; falta provar compatibilidade local e acoplamento sem dupla autoridade da bola.",
      "custo": "Dependência só no laboratório, integração de schedules e ponte entre solvers; semanas economizadas ainda dependem do experimento."
    },
    {
      "pratica": "Solver articulado próprio integrado ao solver especializado da bola.",
      "pegaria_o_caso": "Permite compartilhar a autoridade física e o passo, mas exige criar/calibrar juntas, equilíbrio, atuadores e colisão.",
      "custo": "Sem dependência externa, porém maior trabalho de engenharia; estimativa inicial de 2–4 semanas para base articulada jogável é hipótese a revisar."
    }
  ],
  "saida_do_laboratorio": {
    "tipo": "relatorio",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "teste_de_contrato": null
  },
  "problema_canonico": "Co-simulação/acoplamento de solvers físicos heterogêneos com contato impulsivo entre corpo articulado e bola.",
  "discordancia": {
    "o_que_faria_diferente": "A primeira comparação usou páginas desatualizadas. Compararei as duas engines publicadas e o solver próprio antes de recomendar uma arquitetura.",
    "o_que_preocupa": "As crates declaram Bevy ^0.20, mas o produto usa fork 0.20.0-dev; Cargo pode rejeitar o prerelease ou resolver uma segunda cópia. Mesmo se compilar, há risco de fronteira de contato não recíproca ou de impulso duplicado.",
    "o_que_existe_pronto_80_porcento": "Avian e Rapier fornecem corpos, juntas e colisões; nenhum resolve o controlador específico de chute nem a ponte física ao solver da bola."
  },
  "estado_da_arte": {
    "implementacoes_consolidadas": [
      "Solver articulado próprio integrado ao solver de bola.",
      "Avian 0.8.0 para Bevy 0.20.",
      "Rapier/bevy_rapier3d 0.37.0 para Bevy 0.20.",
      "Controle cinemático/IK e golpe instantâneo como contraste descartado."
    ],
    "motivo_descarte": "A opção cinemática não demonstra resposta física contínua. Avian e Rapier não são descartados por incompatibilidade publicada: falta provar compatibilidade com o fork local, cadência e fronteira de contato. Solver próprio também permanece hipótese.",
    "o_que_resta_construir": "Rig e proporções, limites/atuadores independentes, equilíbrio, entrada por fase, escala de tempo, ponte de contato e validação visual/manual."
  },
  "custo_de_oportunidade": {
    "o_que_existe_pronto": "Avian e Rapier cobrem corpos/juntas/colisão; o solver atual cobre a física específica da bola, não o jogador.",
    "custo_estimado": "Sem custo monetário previsto; verificar licença dos pacotes exatos no laboratório. Custo principal é compilação e manutenção da integração.",
    "dependencias_ou_infra": "Avian 0.8.0 e Rapier 0.37.0 apenas nos manifestos ignorados do laboratório; fork ../bevy como alvo; nenhuma dependência no produto.",
    "tempo_substituido": "Hipótese: uma engine pode substituir algumas semanas de infraestrutura de corpos/juntas; não substitui controlador nem ponte do contato. Revisar estimativa após o SPIKE."
  },
  "impacto": "Somente registros de planejamento/narrativa e `.mentor-saidas/spikes/futebol-controle-focado/`; não alterar Cargo.toml, Cargo.lock nem código do produto.",
  "riscos": [
    "Semver/prerelease 0.20.0-dev e possível duplicação de Bevy.",
    "Dois solvers podem duplicar impulso ou deixar a resposta não recíproca.",
    "Precisão f32 dos plugins pode divergir do solver de bola f64.",
    "Passo de 240 Hz, substeps e escala temporal podem diferir.",
    "Timebox pode não comportar PoC visual completa; resultado parcial deve ser rotulado sem extrapolação."
  ],
  "dependencias_novas": [
    "avian3d = 0.8.0 apenas em `.mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml`.",
    "bevy_rapier3d = 0.37.0 apenas em `.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml`."
  ],
  "proporcionalidade": "Pedida pesquisa em etapas para mecânica de chute; proponho duas engines publicadas mais solver próprio em SPIKE com rig e contato mínimos. Isso é proporcional porque compatibilidade com o fork 0.20.0-dev e autoridade única do contato mudam materialmente a arquitetura. Código e dependências ficam apenas no laboratório.",
  "restricoes_reavaliadas": [
    "Ações variáveis por fase/pose; não fixar quatro comandos.",
    "Cinco segundos é valor provisório de teste.",
    "Quadril para trás e flexão independente do joelho/calcanhar rumo aos glúteos são controles mínimos.",
    "Abertura lateral para a direita local e inclinação do tronco são candidatas, não decisões do spike.",
    "Sem preparação, a perna não sobe e a velocidade/força do chute é baixa.",
    "Equilíbrio sobre a perna de apoio; corpo e perna respondem fisicamente em câmera lenta, sem animação gravada como autoridade.",
    "A direção/impulso da bola decorre do contato físico do pé; preservar autoridade do solver atual."
  ],
  "meio_de_validacao": {
    "tipo": "prototipo",
    "meio": "harness",
    "o_teste_cobre": "Resolução das dependências, cadeia articulada, comandos independentes versus ausência de entrada, escala temporal e resposta de contato pé–bola.",
    "por_que_nao_basta": "Asserções numéricas não demonstram sozinhas que a resposta visual/câmera lenta é inteligível nem que a descrição do relatório corresponde ao comportamento observado.",
    "porque_nao_automatizado": "A inspeção humana do traçado/saída e da plausibilidade do movimento do rig exige julgamento visual; automação é complementar.",
    "roteiro": ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "casos": ".mentor-saidas/spikes/futebol-controle-focado/saida/casos-validacao.md"
  },
  "composicao": {
    "o_que_esta_fatia_entrega": "Relatório descartável que responde se Avian, Rapier ou solver próprio podem sustentar corpo articulado e contato requerido, incluindo limitações do fork e da ponte com a bola.",
    "a_direcao_se_mantem": true,
    "porque": "A evidência muda as alternativas profissionais, mas mantém o objetivo de controle físico emergente e bola determinada pelo contato. A arquitetura de produto segue não decidida até resultado e aprovação próprios."
  },
  "decisoes_aplicaveis": {
    "motivo_ausencia": "Não existe ADR específico de personagem articulado. O padrão Bevy atual se aplica.",
    "itens": [
      {
        "adr": "docs-mentor/padroes-de-stack/bevy.md — FixedUpdate 240 Hz, escala temporal compartilhada e autoridade única da bola.",
        "aplicacao": "Reproduzir o passo do produto, manter o solver atual como autoridade e não alterar módulos de produção.",
        "excecoes": "PoCs usam APIs candidatas apenas no laboratório; seus resultados não autorizam adoção automática."
      }
    ]
  },
  "reuso": {
    "existentes": [
      "README do épico com contrato do gameplay.",
      "docs-mentor/padroes-de-stack/bevy.md com tempo/cadência/solver.",
      "Cargo.toml e ../bevy/Cargo.toml com versão real do fork.",
      "src/main.rs e src/physics/solver.rs para o passo e solver existentes.",
      "Índice do modo Futebol de campo para continuidade da pesquisa."
    ],
    "novos": [
      {
        "artefato": "PoCs descartáveis de Avian, Rapier e solver próprio.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/codigo/",
        "motivo": "Executar candidatos sem contaminar manifests nem código do produto."
      },
      {
        "artefato": "Relatório e roteiro de validação manual.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/saida/",
        "motivo": "Preservar evidência e permitir revisão humana; saída não importável."
      }
    ],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Planejamento em ondas e reaprovação de mudança material.",
        "origem": ".mentor/skills/planejamento/SKILL.md"
      },
      {
        "nome": "pesquisa-tecnica-de-jogos",
        "motivo": "Evidência por versão e tradução de resultados a Rust/Bevy.",
        "origem": ".mentor/skills/pesquisa-tecnica-de-jogos/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "spike-e-investigacao",
        "motivo": "Hipótese fechada, timebox e código descartável.",
        "origem": ".mentor/skills/spike-e-investigacao/SKILL.md"
      },
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Juntas, controles independentes e resposta de chute.",
        "origem": ".agents/skills/bevy-articulated-mechanics/SKILL.md"
      },
      {
        "nome": "bevy-ball-physics",
        "motivo": "Preservar solver da bola e avaliar a fronteira de contato.",
        "origem": ".agents/skills/bevy-ball-physics/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "Alta",
      "dimensao_dominante": "incerteza",
      "justificativa": "Compatibilidade de dependência e co-simulação com o fork prerelease ainda são desconhecidas.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    },
    "execucao": {
      "complexidade": "Alta",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Três alternativas exigem condições comparáveis; contato entre solvers requer validação numérica e revisão humana.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    }
  },
  "documentos_herdados": [
    "docs-mentor/contexto.json",
    "docs-mentor/padroes-de-stack/bevy.md",
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Organização dos modos.md",
    "src/main.rs",
    "src/physics/solver.rs"
  ]
}
```
<!-- mentor:plano-anterior:fim -->

## Revisão aprovada · 22/10/2026

Após a migração do produto, o alvo da comparação passou a ser Bevy 0.20.0 estável do crates.io. O mantenedor também confirmou que números isolados não bastam para avaliar esta mecânica; os dois candidatos precisam ser controláveis visualmente. A resposta do corpo será simulada pela engine candidata, mas o impulso da bola continuará sob autoridade única do solver próprio. O plano detalhado abaixo foi aprovado antes da retomada.

<!-- mentor:plano-corpo-livre:inicio -->

## Plano aprovado · replanejamento de 22/10/2026

```json
{
  "versao": 2,
  "muda": [
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md — preservar as revisões históricas e registrar o alvo Bevy estável e a validação interativa aprovada.",
    "docs-mentor/tarefas/abertas/TASK-CHORE-001.json — corrigir a premissa de compatibilidade que ainda aponta para o fork 0.20.0-dev.",
    "docs-mentor/tarefas/abertas/TASK-SPIKE-001.json e .md — tornar este o plano vigente, preservar integralmente o plano anterior e registrar evidências e validação humana.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml e Cargo.lock — resolver Avian 0.8.0 e Bevy 0.20.0 estável do crates.io, removendo os patches para ../bevy e declarando Rust mínimo 1.97.1.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/avian/src/main.rs — cena graybox 3D interativa de controle articular e apoio, com contato encaminhado ao solver próprio da bola.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml e Cargo.lock — resolver Rapier 0.37.0 e Bevy 0.20.0 estável do crates.io, removendo os patches para ../bevy e declarando Rust mínimo 1.97.1.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/src/main.rs — mesma cena, controles e contato graybox, usando Rapier para o corpo articulado.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md — substituir a conclusão provisória por comparação executada contra Bevy estável e limites da validação.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md e casos-validacao.md — instruções de execução visual e espaço para registrar a validação interativa do mantenedor.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/*-stable-* — evidências dos novos comandos, separadas dos logs históricos do fork."
  ],
  "criterios_aceite": [
    {
      "texto": "Avian 0.8.0 e Rapier 0.37.0 resolvem e compilam contra Bevy 0.20.0 estável do crates.io, sem patch para o checkout ../bevy nem identidades duplicadas de bevy_app; registrar cada comando, saída e árvore resolvida.",
      "teste": "cargo check --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml; cargo tree --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -i bevy_app; repetir para codigo/rapier/Cargo.toml"
    },
    {
      "texto": "Os dois candidatos abrem uma cena graybox visível e interativa com controles equivalentes para quadril e joelho independentes, abertura lateral experimental, tronco e perna de apoio reativos, cadência de 240 Hz e câmera lenta de teste; sem entrada, a perna não prepara o chute. O movimento deriva do estado físico, sem animação gravada.",
      "teste": "cargo run --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- --interactive; repetir para codigo/rapier/Cargo.toml e seguir saida/roteiro-validacao-manual.md"
    },
    {
      "texto": "No contato visível pé–bola, o solver próprio calcula o impulso da bola uma única vez e a resposta oposta é aplicada ao corpo articulado; Rapier/Avian não simulam uma segunda bola. Registrar condições, limites de massa efetiva e observações visuais em ambos os candidatos.",
      "teste": "cargo run --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact; repetir para codigo/rapier/Cargo.toml e consultar saida/relatorio.md"
    },
    {
      "texto": "O mantenedor consegue avaliar os dois candidatos interativamente no roteiro, incluindo preparação sem entrada, controles separados, apoio, contato e resposta visual em câmera lenta. A evidência numérica é complementar e não substitui a validação humana.",
      "teste": "Executar os dois harnesses gráficos e registrar a confirmação com node mentor.mjs task validar TASK-SPIKE-001 --aprovado"
    }
  ],
  "pedido_original": "Criar tarefa/épico para pesquisar e incorporar ideias de `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado em prática`. O mantenedor esclareceu que quatro comandos é uma hipótese: ações variam conforme fase e movimentos possíveis; o relógio começa provisoriamente em cinco segundos e tudo está em teste; coxa para trás e flexão do joelho/calcanhar rumo aos glúteos devem ter pelo menos dois controles independentes; abertura lateral e inclinação do tronco são candidatas; sem entrada a perna não sobe e o chute é fraco; o jogador se equilibra sobre uma perna; não usar animação fixa, e sim resposta física em câmera lenta; a direção da bola deve vir do contato do pé. A pesquisa será fatiada, começando por SPIKE. Após a primeira aprovação, evidência oficial atualizada revelou Avian e Rapier publicados para Bevy 0.20; o mantenedor aprovou replanejar a comparação no laboratório.",
  "solucao_sugerida": "Comparar Avian 0.8.0, Rapier 0.37.0 e o solver articulado próprio em dois harnesses interativos equivalentes, construídos somente no laboratório e resolvidos contra Bevy 0.20.0 estável. Cada engine simula o corpo; o solver próprio permanece autoridade única da bola. Entregar relatório e roteiro manual, sem alteração do produto.",
  "alternativas_profissionais": [
    {
      "pratica": "Avian 0.8.0: engine ECS de Bevy com corpos, juntas e colisão, publicada para Bevy 0.20 (https://docs.rs/crate/avian3d/0.8.0/source/README.md).",
      "pegaria_o_caso": "Simula o corpo articulado e permite construir a cena e os controles em ECS; falta verificar a resolução real via crates.io, a resposta do apoio e o contato com a bola sob autoridade do solver próprio.",
      "custo": "Dependência e cena apenas no laboratório; a integração de impulso recíproco exige uma ponte descartável e não será promovida ao produto por esta SPIKE."
    },
    {
      "pratica": "Rapier/bevy_rapier3d 0.37.0: plugin de física para Bevy, com release escolhido conforme a versão do Bevy (https://docs.rs/bevy_rapier3d/0.37.0 e https://www.rapier.rs/docs/user_guides/bevy_plugin/getting_started_bevy/).",
      "pegaria_o_caso": "Simula corpos e juntas e permite a mesma experiência interativa; falta verificar a identidade única das crates, o apoio e a transferência de reação ao solver próprio.",
      "custo": "Dependência e cena apenas no laboratório; calibração de motores/substeps e a ponte com o solver de bola devem ser comparadas em condições equivalentes."
    },
    {
      "pratica": "Solver articulado próprio integrado ao solver especializado da bola.",
      "pegaria_o_caso": "Preserva uma autoridade de contato e o passo do projeto; a linha de base existente resolve apenas o impacto para velocidade de pé fornecida e não simula articulações ou equilíbrio.",
      "custo": "Maior trabalho futuro para rig, juntas, equilíbrio e atuadores; a prova atual é referência de impacto, não um terceiro harness interativo."
    }
  ],
  "saida_do_laboratorio": {
    "tipo": "relatorio",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "teste_de_contrato": null
  },
  "problema_canonico": "Co-simulação/acoplamento de solvers físicos heterogêneos com contato impulsivo entre corpo articulado e bola.",
  "discordancia": {
    "o_que_faria_diferente": "A compatibilidade com Bevy estável agora está definida. Vou comparar Avian e Rapier como motores do corpo e manter o solver próprio como autoridade única do contato da bola, com cenas interativas equivalentes antes de recomendar integração.",
    "o_que_preocupa": "Os registros e harnesses ainda apontam para o fork em alguns trechos históricos. A cena graybox também usa massa efetiva aproximada na ponte entre simulações f32 e f64; a comparação visual não prova equivalência biomecânica nem conservação perfeita de energia.",
    "o_que_existe_pronto_80_porcento": "Avian e Rapier fornecem corpos e juntas; o solver próprio fornece o impacto articulado da bola. Nenhum dos dois motores fornece este controlador de chute, equilíbrio e ponte de contato já calibrados."
  },
  "estado_da_arte": {
    "implementacoes_consolidadas": [
      "Solver de bola próprio com impacto articulado one-way em src/physics/solver.rs.",
      "Avian 0.8.0 para Bevy 0.20, conforme tabela de versões do projeto oficial.",
      "Rapier/bevy_rapier3d 0.37.0 com Bevy da versão correspondente, conforme documentação oficial.",
      "Controle cinemático/IK e animação gravada como contraste que não valida resposta física emergente."
    ],
    "motivo_descarte": "Controle cinemático/animação gravada não demonstra resposta física contínua e já foi recusado como autoridade da mecânica. A incompatibilidade com o fork não é mais critério do produto após a migração estável; os logs do fork e da cópia diagnóstica ficam como histórico e não demonstram o release atual. Avian e Rapier seguem candidatos até a comparação estável e interativa. O solver próprio existente não simula o corpo.",
    "o_que_resta_construir": "Nesta rodada: duas cenas graybox com corpo e perna de apoio, entrada interativa equivalente, uma ponte de contato para o solver próprio e validação humana. Fora desta rodada: personagem final, colisores biomecânicos, controle de equilíbrio calibrado, gameplay completo, otimizações e adoção de engine no produto."
  },
  "custo_de_oportunidade": {
    "o_que_existe_pronto": "O Bevy 0.20.0 estável já é a dependência do produto; Avian e Rapier fornecem corpos/juntas; src/physics/solver.rs fornece o solver especializado da bola e apply_articulated_strike.",
    "custo_estimado": "Nenhum custo monetário previsto. O custo é compilar duas cenas visuais e manter a ponte experimental; limite de quatro horas para esta rodada da SPIKE.",
    "dependencias_ou_infra": "Bevy 0.20.0, Avian 0.8.0 e bevy_rapier3d 0.37.0 apenas nos manifestos e lockfiles dos harnesses do laboratório. Nenhuma dependência ou patch no produto.",
    "tempo_substituido": "Hipótese: Avian ou Rapier substitui semanas de infraestrutura inicial de corpos e juntas, mas não substitui controle específico, equilíbrio, integração temporal nem o contato personalizado da bola. A rodada decide somente qual merece a próxima prova."
  },
  "impacto": "Alterações em registros do épico e da SPIKE, dois manifestos/lockfiles e dois executáveis descartáveis dentro de .mentor-saidas/spikes/futebol-controle-focado/. Nenhum arquivo do produto, dependência de produção ou interface final é alterado.",
  "riscos": [
    "A cena renderizada aumenta os requisitos de GPU/display e pode expor limitação do ambiente de execução; o roteiro deve distinguir falha do ambiente de resultado da engine.",
    "Avian e Rapier podem exigir parâmetros diferentes; geometria, input, cadência e tempo de jogo devem ser equivalentes e diferenças de solver explicitadas.",
    "A ponte mistura corpos f32 com o solver da bola f64; o mesmo impulso precisa ser transferido uma vez, e a massa efetiva aproximada pode limitar a conservação de energia.",
    "O equilíbrio em graybox não representa biomecânica humana nem garante estabilidade; não extrapolar para personagem final.",
    "O limite de quatro horas pode impedir concluir as duas cenas; nesse caso parar com comparação parcial explicitamente inconclusiva."
  ],
  "dependencias_novas": [
    "Bevy 0.20.0 estável do crates.io somente nos manifestos de laboratorio/codigo/avian e laboratorio/codigo/rapier, com lockfiles próprios.",
    "avian3d = 0.8.0 somente no manifesto do harness Avian.",
    "bevy_rapier3d = 0.37.0 somente no manifesto do harness Rapier."
  ],
  "proporcionalidade": "Foi pedida pesquisa por etapas para um chute controlado fisicamente. Comparar duas engines em cenas interativas graybox é maior que ler logs, mas é necessário porque o mantenedor disse que números não permitem julgar esta mecânica. Reutilizamos os dois harnesses e o solver existente, limitamos geometria, controles e janela de jogo à prova de conceito e excluímos personagem final e código do produto. A execução fica no tamanho G e tem timebox de quatro horas.",
  "restricoes_reavaliadas": [
    "A compatibilidade é com o Bevy 0.20.0 estável do crates.io usado no produto, não com ../bevy 0.20.0-dev.",
    "Os resultados e logs anteriores continuam históricos; não contam como teste da árvore estável.",
    "As ações expostas dependem dos graus de liberdade e da fase; este harness mostra no mínimo quadril e joelho independentes e testa abertura lateral como ação candidata, sem fixar quatro comandos de jogo.",
    "Cinco segundos é uma janela provisória de teste; o protótipo pode exibir a contagem sem transformar o valor em regra final.",
    "Sem entrada de preparação, a perna não ganha movimento por um alvo automático; o resultado esperado é velocidade menor no contato.",
    "O tronco e a perna de apoio participam da resposta física, mas a geometria graybox não comprova equilíbrio humano calibrado.",
    "A pose visível vem da simulação e da interpolação; animação gravada não é autoridade do movimento.",
    "O contato do pé determina o impulso e direção da bola pelo solver próprio; a engine do corpo não mantém nem resolve outra bola.",
    "A validação decisória exige uso interativo dos dois candidatos; logs são evidência auxiliar."
  ],
  "meio_de_validacao": {
    "tipo": "prototipo",
    "meio": "harness",
    "o_teste_cobre": "Compatibilidade real das dependências com Bevy 0.20.0, movimento de juntas sem e com input, execução gráfica com controles equivalentes, resposta do apoio, janela em câmera lenta e contato com reação única no corpo e na bola.",
    "por_que_nao_basta": "Asserções e logs não mostram se o jogador entende os controles, percebe a diferença entre candidatos ou considera legível o movimento físico em câmera lenta.",
    "porque_nao_automatizado": "A avaliação final pedida pelo mantenedor é visual e interativa; interação com os controles e leitura da resposta do corpo não podem ser decididas por números do terminal.",
    "roteiro": ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "casos": ".mentor-saidas/spikes/futebol-controle-focado/saida/casos-validacao.md"
  },
  "composicao": {
    "o_que_esta_fatia_entrega": "Resposta experimental sobre compatibilidade estável e viabilidade interativa de Avian/Rapier para corpo graybox, com limites explícitos da ponte de contato e validação humana.",
    "a_direcao_se_mantem": true,
    "porque": "A pesquisa continua decidindo como simular o jogador sem substituir a física da bola; Bevy estável e validação interativa atualizam as premissas sem ampliar para o produto."
  },
  "decisoes_aplicaveis": {
    "motivo_ausencia": "Não há ADR específica para personagem articulado. Aplicam-se a decisão de Bevy estável e o padrão de cadência/autoridade da bola.",
    "itens": [
      {
        "adr": "docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md",
        "aplicacao": "Resolver Bevy 0.20.0 somente pelo crates.io e fixar a árvore em Cargo.lock independente em cada harness.",
        "excecoes": "Os manifests dos candidatos são laboratoriais e não serão copiados ao Cargo.toml do produto."
      },
      {
        "adr": "docs-mentor/padroes-de-stack/bevy.md — FixedUpdate 240 Hz, escala temporal compartilhada e autoridade única da bola.",
        "aplicacao": "Executar ambos os candidatos no mesmo FixedUpdate e escala de teste, mantendo o solver próprio como único aplicador de impulso à bola.",
        "excecoes": "As engines resolvem apenas o corpo graybox; a resposta da ponte é experimental e não autoriza integração ao produto."
      },
      {
        "adr": "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
        "aplicacao": "Manter o estudo em Futebol de campo/Controle focado e não duplicar dados canônicos da bola.",
        "excecoes": "A saída da SPIKE é relatório técnico do harness, não síntese geral de modo nem implementação."
      }
    ]
  },
  "reuso": {
    "existentes": [
      "Os harnesses Avian/Rapier existentes: reutilizar motores, juntas, dimensões e linha de base de controles.",
      "src/physics/solver.rs e src/physics/interactor.rs: autoridade e contrato de impacto usados pelo harness descartável.",
      "docs-mentor/padroes-de-stack/bevy.md e ADR de Bevy estável: cadência, dependência do produto e autoridade.",
      "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md e TASK-CHORE-001.json: restrições de gameplay e decisão por ondas.",
      "Documentação oficial de Avian 0.8.0 e Rapier 0.37.0 já registrada no plano e no README do épico."
    ],
    "novos": [
      {
        "artefato": "Visualização interativa graybox equivalente para Avian e Rapier com controles de teclado e HUD mínimo.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/codigo/{avian,rapier}/src/main.rs",
        "motivo": "O mantenedor precisa observar e controlar o movimento para comparar candidatos; os logs numéricos não atendem à validação."
      },
      {
        "artefato": "Ponte descartável para resolver o impacto no solver próprio e transferir a reação ao pé.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/codigo/{avian,rapier}/src/main.rs",
        "motivo": "A bola deve permanecer sob autoridade única do solver do produto, sem tornar Avian/Rapier um segundo solver da bola."
      }
    ],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Replanejamento aprovado, ondas e limites de escopo por task.",
        "origem": ".agents/skills/planejamento/SKILL.md"
      },
      {
        "nome": "pesquisa-tecnica-de-jogos",
        "motivo": "Rastrear compatibilidade por versão e avaliar interação concreta do chute.",
        "origem": ".agents/skills/pesquisa-tecnica-de-jogos/SKILL.md"
      },
      {
        "nome": "consistencia-do-projeto",
        "motivo": "Aplicar ADR de Bevy estável e padrão de autoridade física.",
        "origem": ".agents/skills/consistencia-do-projeto/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "spike-e-investigacao",
        "motivo": "Experimento descartável, hipótese e limite temporal.",
        "origem": ".agents/skills/spike-e-investigacao/SKILL.md"
      },
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Juntas, comandos separados, apoio e impacto do pé.",
        "origem": ".agents/skills/bevy-articulated-mechanics/SKILL.md"
      },
      {
        "nome": "bevy-ball-physics",
        "motivo": "Preservar o solver da bola como autoridade e avaliar o acoplamento.",
        "origem": ".agents/skills/bevy-ball-physics/SKILL.md"
      },
      {
        "nome": "ui-design",
        "motivo": "HUD mínimo com instruções e estado visível para validar o harness; não criar tela de produto nem design system.",
        "origem": ".agents/skills/ui-design/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "alta",
      "dimensao_dominante": "incerteza",
      "justificativa": "A compatibilidade anterior era contra o fork; a árvore estável ainda será provada, e o contato precisa de reação coerente entre solvers.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    },
    "execucao": {
      "complexidade": "alta",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Duas implementações físicas precisam oferecer uma interação visual comparável e um contato de autoridade única, seguido de avaliação humana.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    }
  },
  "documentos_herdados": [
    "docs-mentor/contexto.json",
    "docs-mentor/padroes-de-stack/bevy.md",
    "docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md",
    "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Organização dos modos.md",
    "src/main.rs",
    "src/physics/solver.rs",
    "src/physics/interactor.rs"
  ]
}
```

<!-- mentor:plano-corpo-livre:fim -->

## Revisão autorizada pelo mantenedor · perna direita isolada · 22/10/2026

Após a reprovação visual, o mantenedor definiu que o teste deve se limitar à perna direita física e ao contato com a bola; mandou remover o temporizador e permitir ligar/desligar câmera lenta. Essa instrução implementa e ajusta o replanejamento proposto, sem exigir nova confirmação dos mesmos pontos. A pose corporal fixa é apenas a referência deste laboratório. A fronteira de animação do jogo completo será definida em fatias futuras.

<!-- mentor:plano:inicio -->

```json
{
  "versao": 3,
  "muda": [
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs — compartilhar geometria, controles, cena de referência, HUD, contato real com o solver existente e diagnóstico sem janela entre os dois candidatos.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/avian/src/main.rs — manter a pelve estática e apenas a perna direita dinâmica; corrigir dimensões/ancoragens, limites e agendamento; adaptar reinício e reação física do contato.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/src/main.rs — implementar a mesma geometria/fronteira física e controles com o adaptador Rapier.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md e casos-validacao.md — orientar os controles contínuos, alternância da câmera lenta e contato; preservar a reprovação histórica.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md — registrar a divisão animação/física, evidências novas e limites, sem declarar aprovação visual.",
    "docs-mentor/tarefas/abertas/TASK-SPIKE-001.json e .md — preservar integralmente planos anteriores, registrar a instrução atual, o plano detalhado e resultados.",
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md — registrar a fronteira atual de responsabilidades e que os testes não têm temporizador."
  ],
  "criterios_aceite": [
    {
      "texto": "Avian 0.8.0 e Rapier 0.37.0 resolvem e compilam contra Bevy 0.20.0 estável do crates.io, sem patch para o checkout ../bevy nem identidades duplicadas de bevy_app; registrar cada comando, saída e árvore resolvida.",
      "teste": "cargo check --locked e cargo build --locked nos manifestos codigo/avian/Cargo.toml e codigo/rapier/Cargo.toml, com CARGO_TARGET_DIR no SSD; manifestos/lockfiles permanecem os já resolvidos.",
      "evidencia": {
        "comando": "env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo check --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo clippy --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- -D warnings && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo build --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo check --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo clippy --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- -D warnings && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo build --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml",
        "codigo_saida": 0,
        "saida": "Checking futebol-spike-avian v0.1.0 (/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.18s\n    Checking futebol-spike-avian v0.1.0 (/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian)\n... [6 linhas omitidas] ...\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.85s\n   Compiling futebol-spike-rapier v0.1.0 (/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier)\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 17.04s",
        "log_ref": "docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792695553223.log",
        "executado_em": "22/10/26 15:59"
      }
    },
    {
      "texto": "A pose de tronco/pelve/perna esquerda permanece fixa e somente a perna direita recebe dinâmica e controle por quadril, abertura lateral e joelho, com ancoragens coincidentes e limites; o pé recebe a reação do contato. Um diagnóstico usando o mesmo rig verifica movimento sob entrada e contato sem depender de janela.",
      "teste": "cargo run --locked --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/<candidato>/Cargo.toml -- --diagnostico; avaliação visual complementar no roteiro.",
      "evidencia": {
        "comando": "env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo run --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- --diagnostico && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo run --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- --diagnostico",
        "codigo_saida": 101,
        "saida": "sem entrada: base fixa, pe=Vec3(0.09774091, 0.04998839, 0.17980322), contatos=0\nQ: coxa=Vec3(-0.115699604, 0.8583796, 0.18006647)\nW: flexao relativa=-1.677 rad\n... [11 linhas omitidas] ...\nthread 'main' (35) panicked at src/../../controle_comum.rs:610:5:\nA nao abriu a perna: z=0.23820777\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace",
        "log_ref": "docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-1-1792695605511.log",
        "executado_em": "22/10/26 16:00"
      }
    },
    {
      "texto": "A cena interativa não termina nem pausa automaticamente após cinco segundos. C alterna 1x e 0,25x para perna e bola conjuntamente; P pausa/continua, R restaura a pose e a bola preservando a velocidade escolhida. HUD informa esses estados e os comandos ativos.",
      "teste": "Diagnóstico de pausa/alternância/reinício e execução além de cinco segundos nos dois candidatos; confirmar visualmente no roteiro sem contagem regressiva."
    },
    {
      "texto": "A bola inicia perto do pé direito sem sobreposição; os argumentos contact/--contact continuam aceitos. O impulso depende da geometria real do contato e da velocidade linear e angular do pé no ponto de impacto; não há trajetória animada nem impulso programado. O solver próprio atua uma vez e a reação oposta retorna ao pé.",
      "teste": "Diagnóstico com entrada de avanço/extensão partindo da mesma cena e contador de contatos maior que zero; no roteiro humano, preparar com Q/W e avançar/estender com E/S, observando bola e reação."
    },
    {
      "texto": "O mantenedor consegue avaliar visualmente a perna direita sem queda do corpo de referência, distinguir coxa/joelho e ligar/desligar câmera lenta. A validação anterior permanece registrada como reprovada e a nova execução não é aprovada apenas por números.",
      "teste": "Seguir saida/roteiro-validacao-manual.md para ambos os candidatos e registrar a resposta humana em saida/casos-validacao.md."
    }
  ],
  "pedido_original": "Criar tarefa/épico para pesquisar e incorporar ideias de `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado em prática`. O mantenedor esclareceu que quatro comandos é uma hipótese: ações variam conforme fase e movimentos possíveis; o relógio começa provisoriamente em cinco segundos e tudo está em teste; coxa para trás e flexão do joelho/calcanhar rumo aos glúteos devem ter pelo menos dois controles independentes; abertura lateral e inclinação do tronco são candidatas; sem entrada a perna não sobe e o chute é fraco; o jogador se equilibra sobre uma perna; não usar animação fixa, e sim resposta física em câmera lenta; a direção da bola deve vir do contato do pé. A pesquisa será fatiada, começando por SPIKE. Após a primeira aprovação, evidência oficial atualizada revelou Avian e Rapier publicados para Bevy 0.20; o mantenedor aprovou replanejar a comparação no laboratório. Em 22/10/2026, após reprovar visualmente o corpo que cai e a falta de contato, o mantenedor definiu: somente a perna direita será física neste experimento, junto do contato com a bola; remover o temporizador e permitir ligar/desligar câmera lenta. Esta instrução autoriza executar o replanejamento desses pontos.",
  "solucao_sugerida": "Manter tronco, pelve e perna esquerda em pose fixa de referência, com a perna direita simulada por massas, juntas limitadas e motores físicos acionados pelo teclado. A bola continua com o solver próprio. Os dois harnesses rodam sem prazo, com C alternando 1x/0,25x, P pausa e R reinicia mantendo a velocidade escolhida. A montagem usa quadril esférico sem corpo intermediário, joelho em dobradiça e tornozelo esférico passivo. Um atuador PD limitado aplica torques diretamente e reações opostas entre segmentos; o tornozelo é passivo e não tem comando próprio.",
  "alternativas_profissionais": [
    {
      "pratica": "Cadeia física de base fixa em Avian/Rapier (licenças MIT/Apache-2.0 conforme pacotes existentes).",
      "pegaria_o_caso": "Isola o controle físico da perna e o contato da bola sem exigir um controlador de equilíbrio.",
      "custo": "Reutilizar as duas dependências existentes e corrigir o rig; nenhuma dependência nova."
    },
    {
      "pratica": "Animação esquelética autorada em Blender e reproduzida pelo Bevy, com possível IK.",
      "pegaria_o_caso": "Serve para os movimentos corporais naturais do jogo futuro; pode coexistir com um membro físico.",
      "custo": "Exige modelo/rig/clipes e blend de animação. Não é necessária para uma pose de referência fixa e não deve comandar a perna direita neste teste."
    },
    {
      "pratica": "Ragdoll ativo com controlador global de equilíbrio.",
      "pegaria_o_caso": "Manteria o corpo inteiro físico e em pé, mas amplia o problema para controle de equilíbrio.",
      "custo": "Pesquisa e calibração adicionais, sem benefício para a pergunta restrita aprovada nesta rodada."
    }
  ],
  "saida_do_laboratorio": {
    "tipo": "relatorio",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "teste_de_contrato": null
  },
  "problema_canonico": "Dinâmica de cadeia articulada com base fixa e controle por atuadores; acoplamento impulsivo pé–bola entre dois solvers.",
  "discordancia": {
    "o_que_faria_diferente": "Isolar a perna direita com uma base fixa antes de tentar equilíbrio ativo do corpo inteiro. Corrigir a geometria e o cenário de contato e validar o mesmo rig sem janela antes de pedir nova rodada visual.",
    "o_que_preocupa": "Motores de juntas são modelos simplificados de atuação, não músculos biomecânicos completos. A aparência natural do restante do corpo exige animação/modelo/rig em futura fatia; pose fixa só fornece referência neste teste. O contato usa massa efetiva aproximada.",
    "o_que_existe_pronto_80_porcento": "Avian/Rapier fornecem corpos e juntas, e o solver existente resolve o impacto da bola. Blender/Bevy Animation/IK cobrem autoria/reprodução de movimento corporal, porém não serão adicionados para testar apenas a perna física."
  },
  "estado_da_arte": {
    "implementacoes_consolidadas": [
      "Base fixa e juntas atuadas em Avian 0.8.0/Rapier 0.37.0 já disponíveis localmente.",
      "Animação esquelética com Blender/Bevy Animation e IK como alternativa futura para o corpo.",
      "Ragdoll ativo com controle de equilíbrio como alternativa de maior escopo."
    ],
    "motivo_descarte": "Animação gravada não comandará a perna direita; equilíbrio global não está na pergunta atual. Não há nova escolha de tecnologia nesta revisão.",
    "o_que_resta_construir": "Corrigir o rig de base fixa e o cenário de contato, manter controles equivalentes e validar o comportamento manual. Animação corporal natural e arte final são trabalho futuro."
  },
  "custo_de_oportunidade": {
    "o_que_existe_pronto": "Dois harnesses, motores físicos, solver de bola e HUD.",
    "custo_estimado": "Revisão local de tamanho G (um módulo comum, dois adaptadores e registros), sem custos monetários ou dependências novas.",
    "dependencias_ou_infra": "Reutiliza Bevy 0.20.0, Avian 0.8.0 e Rapier 0.37.0 com os lockfiles existentes; cache e temporários no SSD.",
    "tempo_substituido": "Reutilizar os motores evita escrever um solver articulado. Modelagem/rig/animações naturais e equilíbrio global são excluídos desta rodada, sem estimar uma economia já comprovada."
  },
  "impacto": "Somente laboratório e registros da SPIKE/épico. A base fixa define uma condição de teste, não a arquitetura final do personagem. Não modifica solver, dependências ou código do produto.",
  "riscos": [
    "Base fixa absorve a reação transmitida ao quadril, então não demonstra recuo/equilíbrio do corpo inteiro.",
    "Motores e massas são aproximações ajustadas para o teste; movimentos ainda exigem julgamento visual humano.",
    "Os dois motores possuem parâmetros internos diferentes; compartilhar geometria e entrada não garante equivalência numérica.",
    "O advisory RustSec previamente registrado segue pendente; esta mudança não altera dependências.",
    "Diagnóstico sem janela prova invariantes/contato, mas não prova naturalidade nem sensação de controle.",
    "O quadril Avian limita balanço por cone, enquanto Rapier limita eixos angulares; não afirmar equivalência numérica desses limites.",
    "Apenas a perna colide com o piso; colisão entre segmentos ou bola e resto do corpo não é escopo deste harness.",
    "O limite estreito de twist no quadril Avian restringiu o eixo pretendido no diagnóstico; foi removido desse candidato, mantendo balanço limitado e torque passivo de torção.",
    "O tornozelo tem liberdade passiva em três eixos para que a coxa possa recuar/abrir sem prender a borda do pé no piso. Não representa todos os ligamentos ou músculos humanos."
  ],
  "dependencias_novas": [],
  "proporcionalidade": "Foi pedido testar somente a perna direita física e seu contato, retirar temporizador e alternar câmera lenta. A revisão isola essa cadeia e reutiliza os dois motores existentes; um único módulo comum evita divergências de dimensões, controles e ponte da bola. O diagnóstico usa a mesma montagem física para detectar queda/ausência de contato antes da avaliação humana. Não cria ferramenta de animação, modelo final nem controlador de equilíbrio.",
  "restricoes_reavaliadas": [
    "Apenas a perna direita e a bola são dinâmicas neste teste; tronco/pelve/perna esquerda ficam em pose fixa de referência.",
    "A perna direita não recebe clipe, IK nem escrita de transform por entrada: somente juntas, limites e atuação física.",
    "O teste não tem temporizador; P/R/C continuam disponíveis sem prazo.",
    "C controla a mesma escala de tempo para ambos os solvers; R preserva essa escolha.",
    "Coxa e joelho têm comandos independentes; a abertura lateral continua ação de perna, sem controles do tronco.",
    "A bola usa apenas o solver próprio e o impulso decorre de contato e velocidade do pé.",
    "A validação numérica auxilia, sem aprovar legibilidade/naturalidade visual."
  ],
  "meio_de_validacao": {
    "tipo": "prototipo",
    "meio": "harness",
    "o_teste_cobre": "Rig com base fixa, comandos de perna, contato e resposta da bola; sem prazo, câmera lenta opcional, pausa e reinício.",
    "por_que_nao_basta": "O diagnóstico cobre estabilidade do cenário e contato, mas não naturalidade ou legibilidade do movimento.",
    "porque_nao_automatizado": "A avaliação final pedida pelo mantenedor é visual e interativa; interação com os controles e leitura da resposta do corpo não podem ser decididas por números do terminal.",
    "roteiro": ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "casos": ".mentor-saidas/spikes/futebol-controle-focado/saida/casos-validacao.md"
  },
  "composicao": {
    "o_que_esta_fatia_entrega": "Experimento de perna direita física em base fixa, com contato verificável, sem temporizador e câmera lenta opcional.",
    "a_direcao_se_mantem": true,
    "porque": "O mantenedor explicitou a divisão de responsabilidades após a reprovação; a pergunta central continua controle da perna/contato, e equilíbrio corporal/animação completa ficam para futuras fatias."
  },
  "decisoes_aplicaveis": {
    "motivo_ausencia": "Não há ADR específica para personagem articulado. Aplicam-se a decisão de Bevy estável e o padrão de cadência/autoridade da bola.",
    "itens": [
      {
        "adr": "docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md",
        "aplicacao": "Resolver Bevy 0.20.0 somente pelo crates.io e fixar a árvore em Cargo.lock independente em cada harness.",
        "excecoes": "Os manifests dos candidatos são laboratoriais e não serão copiados ao Cargo.toml do produto."
      },
      {
        "adr": "docs-mentor/padroes-de-stack/bevy.md — FixedUpdate 240 Hz, escala temporal compartilhada e autoridade única da bola.",
        "aplicacao": "Executar ambos os candidatos no mesmo FixedUpdate e escala de teste, mantendo o solver próprio como único aplicador de impulso à bola.",
        "excecoes": "As engines resolvem apenas o corpo graybox; a resposta da ponte é experimental e não autoriza integração ao produto."
      },
      {
        "adr": "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
        "aplicacao": "Manter o estudo em Futebol de campo/Controle focado e não duplicar dados canônicos da bola.",
        "excecoes": "A saída da SPIKE é relatório técnico do harness, não síntese geral de modo nem implementação."
      },
      {
        "adr": "docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md",
        "aplicacao": "Somente a perna direita tem movimento emergente da física; a referência corporal fixa não altera a trajetória do membro.",
        "excecoes": "Equilíbrio e animação natural do corpo inteiro não são testados nesta fatia."
      }
    ]
  },
  "reuso": {
    "existentes": [
      "Os harnesses Avian/Rapier existentes: reutilizar motores, juntas, dimensões e linha de base de controles.",
      "src/physics/solver.rs e src/physics/interactor.rs: autoridade e contrato de impacto usados pelo harness descartável.",
      "docs-mentor/padroes-de-stack/bevy.md e ADR de Bevy estável: cadência, dependência do produto e autoridade.",
      "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md e TASK-CHORE-001.json: restrições de gameplay e decisão por ondas.",
      "Documentação oficial de Avian 0.8.0 e Rapier 0.37.0 já registrada no plano e no README do épico.",
      "Fontes locais dos pacotes Avian/Rapier para construtores, limites e agendamento; fontes do Bevy para tempo/input.",
      "docs-mentor/padroes-de-stack/port-oop-to-bevy-ecs.md — dados e sistemas separados; .mentor/processos/teste.md — prova focada do risco real no laboratório."
    ],
    "novos": [
      {
        "artefato": "Módulo compartilhado de geometria, controles e contato.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs",
        "motivo": "Manter a mesma cena e ponte física nos dois candidatos e permitir diagnóstico da montagem real sem renderização."
      }
    ],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Replanejamento aprovado, ondas e limites de escopo por task.",
        "origem": ".agents/skills/planejamento/SKILL.md"
      },
      {
        "nome": "pesquisa-tecnica-de-jogos",
        "motivo": "Rastrear compatibilidade por versão e avaliar interação concreta do chute.",
        "origem": ".agents/skills/pesquisa-tecnica-de-jogos/SKILL.md"
      },
      {
        "nome": "consistencia-do-projeto",
        "motivo": "Aplicar ADR de Bevy estável e padrão de autoridade física.",
        "origem": ".agents/skills/consistencia-do-projeto/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "spike-e-investigacao",
        "motivo": "Experimento descartável, hipótese e limite temporal.",
        "origem": ".agents/skills/spike-e-investigacao/SKILL.md"
      },
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Juntas, comandos separados, apoio e impacto do pé.",
        "origem": ".agents/skills/bevy-articulated-mechanics/SKILL.md"
      },
      {
        "nome": "bevy-ball-physics",
        "motivo": "Preservar o solver da bola como autoridade e avaliar o acoplamento.",
        "origem": ".agents/skills/bevy-ball-physics/SKILL.md"
      },
      {
        "nome": "ui-design",
        "motivo": "HUD mínimo com instruções e estado visível para validar o harness; não criar tela de produto nem design system.",
        "origem": ".agents/skills/ui-design/SKILL.md"
      },
      {
        "nome": "port-oop-to-bevy-ecs",
        "motivo": "Componentes, Resources e consultas disjuntas nos dois adaptadores físicos.",
        "origem": ".agents/skills/port-oop-to-bevy-ecs/SKILL.md"
      },
      {
        "nome": "test-design",
        "motivo": "Diagnóstico determinístico da montagem real com ausência de entrada, atuação, contato, pausa, reinício e escala de tempo.",
        "origem": ".agents/skills/test-design/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "alta",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Distinguir movimento físico do rig e contato real de apenas compilação, mantendo dois adaptadores equivalentes. Dimensões: incerteza moderada; raciocínio alto no contato/agendamento; acoplamento moderado; validação alta. Tamanho G.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    },
    "execucao": {
      "complexidade": "alta",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Distinguir movimento físico do rig e contato real de apenas compilação, mantendo dois adaptadores equivalentes. Dimensões: incerteza moderada; raciocínio alto no contato/agendamento; acoplamento moderado; validação alta. Tamanho G.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    }
  },
  "documentos_herdados": [
    "docs-mentor/contexto.json",
    "docs-mentor/padroes-de-stack/bevy.md",
    "docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md",
    "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Organização dos modos.md",
    "src/main.rs",
    "src/physics/solver.rs",
    "src/physics/interactor.rs"
  ]
}
```

<!-- mentor:plano:fim -->

## Plano adicional autorizado · telemetria de desempenho · 22/10/2026

O mantenedor observou ambos os candidatos em aproximadamente 15 FPS, percebeu as cenas como equivalentes e confirmou que é possível chutar a bola graybox. Também registrou que o tornozelo não possui orientação controlável (trivela/chapado ou orientação vertical); não pediu novos movimentos. O pedido explícito desta revisão é medir o desempenho e preservar a causa no relatório.

<!-- mentor:plano-desempenho:inicio -->

```json
{
  "versao": 4,
  "muda": [
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs — manter geometria, controles e contato compartilhados; registrar telemetria JSONL por segundo com FPS/tempo de quadro, passos físicos, tempo da física, entidades, estado da simulação, resolução e metadados do hardware/perfil.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/avian/src/main.rs — manter a pelve estática e apenas a perna direita dinâmica; corrigir dimensões/ancoragens, limites e agendamento; adaptar reinício e reação física do contato. Instrumentar a duração do bloco física+contato para comparação com o tempo total de quadro.",
    ".mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/src/main.rs — implementar a mesma geometria/fronteira física e controles com o adaptador Rapier. Instrumentar a duração do bloco física+contato para comparação com o tempo total de quadro.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md e casos-validacao.md — orientar os controles contínuos, alternância da câmera lenta e contato; preservar a reprovação histórica.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md — registrar a divisão animação/física, evidências novas e limites, sem declarar aprovação visual. Acrescentar observações humanas sobre desempenho, equivalência percebida e a bola graybox; documentar que controles de rotação do tornozelo não foram pedidos nesta rodada.",
    "docs-mentor/tarefas/abertas/TASK-SPIKE-001.json e .md — preservar integralmente planos anteriores, registrar a instrução atual, o plano detalhado e resultados.",
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md — registrar a fronteira atual de responsabilidades e que os testes não têm temporizador.",
    ".mentor-saidas/spikes/futebol-controle-focado/saida/telemetria-performance/ — criar um arquivo JSONL exclusivo por execução interativa dos candidatos, sem sobrescrever telemetry/ do protótipo nem logs anteriores."
  ],
  "criterios_aceite": [
    {
      "texto": "Avian 0.8.0 e Rapier 0.37.0 resolvem e compilam contra Bevy 0.20.0 estável do crates.io, sem patch para o checkout ../bevy nem identidades duplicadas de bevy_app; registrar cada comando, saída e árvore resolvida.",
      "teste": "cargo check --locked e cargo build --locked nos manifestos codigo/avian/Cargo.toml e codigo/rapier/Cargo.toml, com CARGO_TARGET_DIR no SSD; manifestos/lockfiles permanecem os já resolvidos.",
      "evidencia": {
        "comando": "env CARGO_TARGET_DIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian\" TMPDIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp\" cargo check --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml && env CARGO_TARGET_DIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian\" TMPDIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp\" cargo clippy --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- -D warnings && env CARGO_TARGET_DIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian\" TMPDIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp\" cargo build --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml && cargo tree --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -i bevy_app && cargo tree --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -d && env CARGO_TARGET_DIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian\" TMPDIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp\" cargo check --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml && env CARGO_TARGET_DIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian\" TMPDIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp\" cargo clippy --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- -D warnings && env CARGO_TARGET_DIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian\" TMPDIR=\"$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp\" cargo build --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml && cargo tree --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -i bevy_app && cargo tree --locked --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -d",
        "codigo_saida": 0,
        "saida": "bevy_app v0.20.0\n├── bevy_a11y v0.20.0\n│   ├── bevy_internal v0.20.0\n... [2964 linhas omitidas] ...\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.27s\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s",
        "log_ref": "docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792709570213.log",
        "executado_em": "22/10/26 19:52"
      }
    },
    {
      "texto": "A pose de tronco/pelve/perna esquerda permanece fixa e somente a perna direita recebe dinâmica e controle por quadril, abertura lateral e joelho, com ancoragens coincidentes e limites; o pé recebe a reação do contato. Um diagnóstico usando o mesmo rig verifica movimento sob entrada e contato sem depender de janela.",
      "teste": "cargo run --locked --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/<candidato>/Cargo.toml -- --diagnostico; avaliação visual complementar no roteiro.",
      "evidencia": {
        "comando": "env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo run --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- --diagnostico && env CARGO_TARGET_DIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian TMPDIR=/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/tmp cargo run --locked --offline --manifest-path /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/.mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- --diagnostico",
        "codigo_saida": 0,
        "saida": "sem entrada: base fixa, pe=Vec3(0.09806097, 0.049998894, 0.17623416), contatos=0\nQ: coxa=Vec3(-0.11625047, 0.85866547, 0.17978342)\nW: flexao relativa=-1.680 rad\n... [10 linhas omitidas] ...\n     Running `.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/debug/futebol-spike-avian --diagnostico`\n    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.29s\n     Running `.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian/debug/futebol-spike-rapier --diagnostico`",
        "log_ref": "docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-1-1792695786645.log",
        "executado_em": "22/10/26 16:03"
      }
    },
    {
      "texto": "A cena interativa não termina nem pausa automaticamente após cinco segundos. C alterna 1x e 0,25x para perna e bola conjuntamente; P pausa/continua, R restaura a pose e a bola preservando a velocidade escolhida. HUD informa esses estados e os comandos ativos.",
      "teste": "Diagnóstico de pausa/alternância/reinício e execução além de cinco segundos nos dois candidatos; confirmar visualmente no roteiro sem contagem regressiva."
    },
    {
      "texto": "A bola inicia perto do pé direito sem sobreposição; os argumentos contact/--contact continuam aceitos. O impulso depende da geometria real do contato e da velocidade linear e angular do pé no ponto de impacto; não há trajetória animada nem impulso programado. O solver próprio atua uma vez e a reação oposta retorna ao pé.",
      "teste": "Diagnóstico com entrada de avanço/extensão partindo da mesma cena e contador de contatos maior que zero; no roteiro humano, preparar com Q/W e avançar/estender com E/S, observando bola e reação."
    },
    {
      "texto": "O mantenedor consegue avaliar visualmente a perna direita sem queda do corpo de referência, distinguir coxa/joelho e ligar/desligar câmera lenta. A validação anterior permanece registrada como reprovada e a nova execução não é aprovada apenas por números.",
      "teste": "Seguir saida/roteiro-validacao-manual.md para ambos os candidatos e registrar a resposta humana em saida/casos-validacao.md."
    },
    {
      "texto": "Cada execução interativa registra uma amostra JSONL por segundo com FPS e tempos de quadro, número de atualizações/subpassos, duração média/máxima da física e do contato, entidades, estado da escala de tempo, perfil de compilação, resolução e adaptador gráfico. O relatório separa tempo medido da física do restante do quadro e explicita que o restante também inclui renderização, driver e espera de apresentação.",
      "teste": "Executar cada candidato interativamente por pelo menos 10 segundos, confirmar que o caminho de telemetria aparece no terminal e que o JSONL contém cabeçalho e várias amostras. Comparar tempo de física com tempo de quadro; manter a causa não conclusiva se os dados não distinguirem renderização, driver ou espera."
    }
  ],
  "pedido_original": "Criar tarefa/épico para pesquisar e incorporar ideias de `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado em prática`. O mantenedor esclareceu que quatro comandos é uma hipótese: ações variam conforme fase e movimentos possíveis; o relógio começa provisoriamente em cinco segundos e tudo está em teste; coxa para trás e flexão do joelho/calcanhar rumo aos glúteos devem ter pelo menos dois controles independentes; abertura lateral e inclinação do tronco são candidatas; sem entrada a perna não sobe e o chute é fraco; o jogador se equilibra sobre uma perna; não usar animação fixa, e sim resposta física em câmera lenta; a direção da bola deve vir do contato do pé. A pesquisa será fatiada, começando por SPIKE. Após a primeira aprovação, evidência oficial atualizada revelou Avian e Rapier publicados para Bevy 0.20; o mantenedor aprovou replanejar a comparação no laboratório. Em 22/10/2026, após reprovar visualmente o corpo que cai e a falta de contato, o mantenedor definiu: somente a perna direita será física neste experimento, junto do contato com a bola; remover o temporizador e permitir ligar/desligar câmera lenta. Esta instrução autoriza executar o replanejamento desses pontos. Em 22/10/2026, o mantenedor informou que Avian e Rapier parecem iguais, ambos chegam a cerca de 15 FPS, foi possível chutar uma bola graybox diferente das bolas visuais anteriores, e não há controles para rotação do tornozelo (trivela/chapado e orientação vertical). Não pediu novos movimentos; pediu telemetria equivalente em propósito à do protótipo para explicar o baixo desempenho e completar o relatório.",
  "solucao_sugerida": "Manter tronco, pelve e perna esquerda em pose fixa de referência, com a perna direita simulada por massas, juntas limitadas e motores físicos acionados pelo teclado. A bola continua com o solver próprio. Os dois harnesses rodam sem prazo, com C alternando 1x/0,25x, P pausa e R reinicia mantendo a velocidade escolhida. A montagem usa quadril esférico sem corpo intermediário, joelho em dobradiça e tornozelo esférico passivo. Um atuador PD limitado aplica torques diretamente e reações opostas entre segmentos; o tornozelo é passivo e não tem comando próprio. Para investigar a lentidão sem alterar comandos ou mecânica, registrar em JSONL, uma vez por segundo, os tempos de quadro e do bloco física+contato, atualizações/subpassos, resolução, perfil de compilação e adaptador gráfico selecionado.",
  "alternativas_profissionais": [
    {
      "pratica": "Cadeia física de base fixa em Avian/Rapier (licenças MIT/Apache-2.0 conforme pacotes existentes).",
      "pegaria_o_caso": "Isola o controle físico da perna e o contato da bola sem exigir um controlador de equilíbrio.",
      "custo": "Reutilizar as duas dependências existentes e corrigir o rig; nenhuma dependência nova."
    },
    {
      "pratica": "Animação esquelética autorada em Blender e reproduzida pelo Bevy, com possível IK.",
      "pegaria_o_caso": "Serve para os movimentos corporais naturais do jogo futuro; pode coexistir com um membro físico.",
      "custo": "Exige modelo/rig/clipes e blend de animação. Não é necessária para uma pose de referência fixa e não deve comandar a perna direita neste teste."
    },
    {
      "pratica": "Ragdoll ativo com controlador global de equilíbrio.",
      "pegaria_o_caso": "Manteria o corpo inteiro físico e em pé, mas amplia o problema para controle de equilíbrio.",
      "custo": "Pesquisa e calibração adicionais, sem benefício para a pergunta restrita aprovada nesta rodada."
    }
  ],
  "saida_do_laboratorio": {
    "tipo": "relatorio",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md",
    "teste_de_contrato": null
  },
  "problema_canonico": "Dinâmica de cadeia articulada com base fixa e controle por atuadores; acoplamento impulsivo pé–bola entre dois solvers.",
  "discordancia": {
    "o_que_faria_diferente": "Medir primeiro o custo do quadro e da física nos dois candidatos no mesmo computador antes de recomendar otimizações. Preservar a lista atual de comandos e não ampliar os graus de liberdade nesta rodada.",
    "o_que_preocupa": "Motores de juntas são modelos simplificados de atuação, não músculos biomecânicos completos. A aparência natural do restante do corpo exige animação/modelo/rig em futura fatia; pose fixa só fornece referência neste teste. O contato usa massa efetiva aproximada. A medição da física pode isolar seu custo, mas o restante do quadro inclui renderização, driver, compositor e espera de apresentação; FPS baixo sozinho não identifica GPU saturada.",
    "o_que_existe_pronto_80_porcento": "Avian/Rapier fornecem corpos e juntas, e o solver existente resolve o impacto da bola. Blender/Bevy Animation/IK cobrem autoria/reprodução de movimento corporal, porém não serão adicionados para testar apenas a perna física."
  },
  "estado_da_arte": {
    "implementacoes_consolidadas": [
      "Base fixa e juntas atuadas em Avian 0.8.0/Rapier 0.37.0 já disponíveis localmente.",
      "Animação esquelética com Blender/Bevy Animation e IK como alternativa futura para o corpo.",
      "Ragdoll ativo com controle de equilíbrio como alternativa de maior escopo."
    ],
    "motivo_descarte": "Animação gravada não comandará a perna direita; equilíbrio global não está na pergunta atual. Não há nova escolha de tecnologia nesta revisão.",
    "o_que_resta_construir": "Corrigir o rig de base fixa e o cenário de contato, manter controles equivalentes e validar o comportamento manual. Animação corporal natural e arte final são trabalho futuro. A instrumentação registra FPS/tempo de quadro, duração de física e metadados do renderer/hardware para investigar a lentidão relatada; qualquer otimização depende de analisar essas amostras."
  },
  "custo_de_oportunidade": {
    "o_que_existe_pronto": "Dois harnesses, motores físicos, solver de bola e HUD. Bevy 0.20 já fornece tempo real e acesso às informações do adaptador gráfico; a telemetria de impacto da bola no protótipo não mede desempenho.",
    "custo_estimado": "Extensão local pequena: medidores leves nos dois adaptadores, agregação por segundo e escrita de uma linha JSONL por segundo. Sem dependência nova, mudança no produto ou novos movimentos.",
    "dependencias_ou_infra": "Reutiliza Bevy 0.20.0, Avian 0.8.0 e Rapier 0.37.0 com os lockfiles existentes; cache e temporários no SSD.",
    "tempo_substituido": "Reutilizar os motores evita escrever um solver articulado. Modelagem/rig/animações naturais e equilíbrio global são excluídos desta rodada, sem estimar uma economia já comprovada."
  },
  "impacto": "Somente laboratório e registros da SPIKE/épico. A base fixa define uma condição de teste, não a arquitetura final do personagem. Não modifica solver, dependências ou código do produto. A coleta acrescenta leitura/agregação em memória por quadro, escrita de uma linha por segundo e registro do adaptador gráfico no laboratório. Não altera a física, o HUD decisório ou o produto.",
  "riscos": [
    "Base fixa absorve a reação transmitida ao quadril, então não demonstra recuo/equilíbrio do corpo inteiro.",
    "Motores e massas são aproximações ajustadas para o teste; movimentos ainda exigem julgamento visual humano.",
    "Os dois motores possuem parâmetros internos diferentes; compartilhar geometria e entrada não garante equivalência numérica.",
    "O advisory RustSec previamente registrado segue pendente; esta mudança não altera dependências.",
    "Diagnóstico sem janela prova invariantes/contato, mas não prova naturalidade nem sensação de controle.",
    "O quadril Avian limita balanço por cone, enquanto Rapier limita eixos angulares; não afirmar equivalência numérica desses limites.",
    "Apenas a perna colide com o piso; colisão entre segmentos ou bola e resto do corpo não é escopo deste harness.",
    "O limite estreito de twist no quadril Avian restringiu o eixo pretendido no diagnóstico; foi removido desse candidato, mantendo balanço limitado e torque passivo de torção.",
    "O tornozelo tem liberdade passiva em três eixos para que a coxa possa recuar/abrir sem prender a borda do pé no piso. Não representa todos os ligamentos ou músculos humanos.",
    "A telemetria não usa timestamps internos de GPU; se o tempo física for baixo, a parcela restante pode incluir renderização, driver, compositor, limitador de quadros e espera de apresentação. O adaptador e a resolução contextualizam sem provar qual desses é a causa.",
    "A medição adiciona pequeno custo ao harness; não usar os próprios números como benchmark de produção. Cada arquivo é novo e separado para evitar sobrescrever telemetry/ do protótipo e logs anteriores."
  ],
  "dependencias_novas": [],
  "proporcionalidade": "Foi pedido testar somente a perna direita física e seu contato, retirar temporizador e alternar câmera lenta. A revisão isola essa cadeia e reutiliza os dois motores existentes; um único módulo comum evita divergências de dimensões, controles e ponte da bola. O diagnóstico usa a mesma montagem física para detectar queda/ausência de contato antes da avaliação humana. Não cria ferramenta de animação, modelo final nem controlador de equilíbrio. O usuário pediu especificamente um registro do motivo dos ~15 FPS; limitar a extensão a um JSONL leve por segundo, com tempo total e tempo da física e contexto de renderer/hardware, é proporcional para separar as maiores categorias de custo sem criar profiler, dependência ou mais movimentos.",
  "restricoes_reavaliadas": [
    "Apenas a perna direita e a bola são dinâmicas neste teste; tronco/pelve/perna esquerda ficam em pose fixa de referência.",
    "A perna direita não recebe clipe, IK nem escrita de transform por entrada: somente juntas, limites e atuação física.",
    "O teste não tem temporizador; P/R/C continuam disponíveis sem prazo.",
    "C controla a mesma escala de tempo para ambos os solvers; R preserva essa escolha.",
    "Coxa e joelho têm comandos independentes; a abertura lateral continua ação de perna, sem controles do tronco.",
    "A bola usa apenas o solver próprio e o impulso decorre de contato e velocidade do pé.",
    "A validação numérica auxilia, sem aprovar legibilidade/naturalidade visual.",
    "Não adicionar controles nem graus de liberdade do tornozelo nesta revisão; registrar a ausência de orientação controlável do pé como observação/limite.",
    "A telemetria escreve em diretório exclusivo dentro da saída da SPIKE; não altera nem sobrescreve telemetry/ do protótipo."
  ],
  "meio_de_validacao": {
    "tipo": "prototipo",
    "meio": "harness",
    "o_teste_cobre": "Rig com base fixa, comandos de perna, contato e resposta da bola; sem prazo, câmera lenta opcional, pausa e reinício. Execuções interativas também registram FPS, tempo de quadro, quantidade e custo dos passos físicos e contexto de compilação/renderização para investigar a lentidão relatada.",
    "por_que_nao_basta": "O diagnóstico cobre estabilidade do cenário e contato, mas não naturalidade ou legibilidade do movimento. Um log que mostra tempo de física pequeno deixa a causa no restante do quadro, sem timestamps de GPU para separar renderização, driver e espera de apresentação.",
    "porque_nao_automatizado": "A avaliação final pedida pelo mantenedor é visual e interativa; interação com os controles e leitura da resposta do corpo não podem ser decididas por números do terminal.",
    "roteiro": ".mentor-saidas/spikes/futebol-controle-focado/saida/roteiro-validacao-manual.md",
    "artefato": ".mentor-saidas/spikes/futebol-controle-focado/saida/relatorio.md e arquivos JSONL em .mentor-saidas/spikes/futebol-controle-focado/saida/telemetria-performance/",
    "casos": ".mentor-saidas/spikes/futebol-controle-focado/saida/casos-validacao.md"
  },
  "composicao": {
    "o_que_esta_fatia_entrega": "Experimento de perna direita física em base fixa, com contato verificável, sem temporizador e câmera lenta opcional.",
    "a_direcao_se_mantem": true,
    "porque": "O mantenedor explicitou a divisão de responsabilidades após a reprovação; a pergunta central continua controle da perna/contato, e equilíbrio corporal/animação completa ficam para futuras fatias."
  },
  "decisoes_aplicaveis": {
    "motivo_ausencia": "Não há ADR específica para personagem articulado. Aplicam-se a decisão de Bevy estável e o padrão de cadência/autoridade da bola.",
    "itens": [
      {
        "adr": "docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md",
        "aplicacao": "Resolver Bevy 0.20.0 somente pelo crates.io e fixar a árvore em Cargo.lock independente em cada harness.",
        "excecoes": "Os manifests dos candidatos são laboratoriais e não serão copiados ao Cargo.toml do produto."
      },
      {
        "adr": "docs-mentor/padroes-de-stack/bevy.md — FixedUpdate 240 Hz, escala temporal compartilhada e autoridade única da bola.",
        "aplicacao": "Executar ambos os candidatos no mesmo FixedUpdate e escala de teste, mantendo o solver próprio como único aplicador de impulso à bola.",
        "excecoes": "As engines resolvem apenas o corpo graybox; a resposta da ponte é experimental e não autoriza integração ao produto."
      },
      {
        "adr": "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
        "aplicacao": "Manter o estudo em Futebol de campo/Controle focado e não duplicar dados canônicos da bola.",
        "excecoes": "A saída da SPIKE é relatório técnico do harness, não síntese geral de modo nem implementação."
      },
      {
        "adr": "docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md",
        "aplicacao": "Somente a perna direita tem movimento emergente da física; a referência corporal fixa não altera a trajetória do membro.",
        "excecoes": "Equilíbrio e animação natural do corpo inteiro não são testados nesta fatia."
      }
    ]
  },
  "reuso": {
    "existentes": [
      "Os harnesses Avian/Rapier existentes: reutilizar motores, juntas, dimensões e linha de base de controles.",
      "src/physics/solver.rs e src/physics/interactor.rs: autoridade e contrato de impacto usados pelo harness descartável.",
      "docs-mentor/padroes-de-stack/bevy.md e ADR de Bevy estável: cadência, dependência do produto e autoridade.",
      "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md e TASK-CHORE-001.json: restrições de gameplay e decisão por ondas.",
      "Documentação oficial de Avian 0.8.0 e Rapier 0.37.0 já registrada no plano e no README do épico.",
      "Fontes locais dos pacotes Avian/Rapier para construtores, limites e agendamento; fontes do Bevy para tempo/input.",
      "docs-mentor/padroes-de-stack/port-oop-to-bevy-ecs.md — dados e sistemas separados; .mentor/processos/teste.md — prova focada do risco real no laboratório.",
      "Bevy Time<Real>/Fixed, agendamento FixedUpdate de Avian/Rapier e RenderAdapterInfo do Bevy para contextualizar a coleta sem adicionar dependências."
    ],
    "novos": [
      {
        "artefato": "Módulo compartilhado de geometria, controles e contato.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs",
        "motivo": "Manter a mesma cena e ponte física nos dois candidatos e permitir diagnóstico da montagem real sem renderização."
      },
      {
        "artefato": "Telemetria de desempenho leve em JSONL por execução interativa.",
        "local": ".mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs e codigo/{avian,rapier}/src/main.rs; arquivos em saida/telemetria-performance/",
        "motivo": "Separar custo do bloco física+contato do tempo total de quadro e preservar contexto para explicar o baixo FPS relatado."
      }
    ],
    "motivo_sem_reuso": null
  },
  "habilidades": {
    "planejamento": [
      {
        "nome": "planejamento",
        "motivo": "Replanejamento aprovado, ondas e limites de escopo por task.",
        "origem": ".agents/skills/planejamento/SKILL.md"
      },
      {
        "nome": "pesquisa-tecnica-de-jogos",
        "motivo": "Rastrear compatibilidade por versão e avaliar interação concreta do chute.",
        "origem": ".agents/skills/pesquisa-tecnica-de-jogos/SKILL.md"
      },
      {
        "nome": "consistencia-do-projeto",
        "motivo": "Aplicar ADR de Bevy estável e padrão de autoridade física.",
        "origem": ".agents/skills/consistencia-do-projeto/SKILL.md"
      }
    ],
    "execucao": [
      {
        "nome": "spike-e-investigacao",
        "motivo": "Experimento descartável, hipótese e limite temporal.",
        "origem": ".agents/skills/spike-e-investigacao/SKILL.md"
      },
      {
        "nome": "bevy-articulated-mechanics",
        "motivo": "Juntas, comandos separados, apoio e impacto do pé.",
        "origem": ".agents/skills/bevy-articulated-mechanics/SKILL.md"
      },
      {
        "nome": "bevy-ball-physics",
        "motivo": "Preservar o solver da bola como autoridade e avaliar o acoplamento.",
        "origem": ".agents/skills/bevy-ball-physics/SKILL.md"
      },
      {
        "nome": "ui-design",
        "motivo": "HUD mínimo com instruções e estado visível para validar o harness; não criar tela de produto nem design system.",
        "origem": ".agents/skills/ui-design/SKILL.md"
      },
      {
        "nome": "port-oop-to-bevy-ecs",
        "motivo": "Componentes, Resources e consultas disjuntas nos dois adaptadores físicos.",
        "origem": ".agents/skills/port-oop-to-bevy-ecs/SKILL.md"
      },
      {
        "nome": "test-design",
        "motivo": "Diagnóstico determinístico da montagem real com ausência de entrada, atuação, contato, pausa, reinício e escala de tempo.",
        "origem": ".agents/skills/test-design/SKILL.md"
      }
    ]
  },
  "avaliacao": {
    "planejamento": {
      "complexidade": "alta",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Distinguir movimento físico do rig e contato real de apenas compilação, mantendo dois adaptadores equivalentes. Dimensões: incerteza moderada; raciocínio alto no contato/agendamento; acoplamento moderado; validação alta. Tamanho G. A extensão de telemetria é pequena e focada em atribuição de custo, sem nova engine, dependência ou controle.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    },
    "execucao": {
      "complexidade": "alta",
      "dimensao_dominante": "validacao_discriminatoria",
      "justificativa": "Distinguir movimento físico do rig e contato real de apenas compilação, mantendo dois adaptadores equivalentes. Dimensões: incerteza moderada; raciocínio alto no contato/agendamento; acoplamento moderado; validação alta. Tamanho G. A extensão de telemetria é pequena e focada em atribuição de custo, sem nova engine, dependência ou controle.",
      "perfil_modelo": "avancado",
      "effort": "alto"
    }
  },
  "documentos_herdados": [
    "docs-mentor/contexto.json",
    "docs-mentor/padroes-de-stack/bevy.md",
    "docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md",
    "docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md",
    "docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md",
    "docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/00 - Organização dos modos.md",
    "src/main.rs",
    "src/physics/solver.rs",
    "src/physics/interactor.rs"
  ]
}
```

<!-- mentor:plano-desempenho:fim -->

## Revisão autorizada · reconstrução do módulo comum · 25/10/2026

O mantenedor aprovou este plano em 25/10/2026, com o Avian alinhado a 4 subpassos. Os planos anteriores continuam válidos no que não foi alterado aqui.

<!-- mentor:plano-reconstrucao:inicio -->
### Plano aprovado (revisão 3 · reconstrução do `controle_comum.rs`)

**Pedido original:** “Não tenho a cópia. Planeje a reconstrução do controle_comum.rs a partir dos main.rs e do relatório, para eu rodar os dois spikes em debug e release.” Complemento durante o planejamento: “aproveite e tente fazer com otimização, mantendo o padrão do prototipo normal”; “o protipo normal tem regras de quantos frames por segundo fazer e outras configs”.

**Problema:** os dois spikes chamam um módulo compartilhado (`codigo/controle_comum.rs`) que se perdeu: ficava sob `.mentor-saidas/`, ignorado pelo Git, e nunca foi commitado; a cópia do repositório foi recriada em 25/10/2026. Sem ele nada compila. O objetivo é voltar a rodar Avian e Rapier em debug e release, nas condições do protótipo normal, para separar o efeito da otimização de build do efeito da configuração do harness.

**Recuperação tentada:** busca no disco principal inteiro, busca parcial no HD externo (expirou em 90 s), históricos do VS Code, Antigravity, Codex, Gemini e transcrições do Claude. Nada encontrado.

**Regras do protótipo normal encontradas:** física em `FixedUpdate` a 240 Hz (`docs-mentor/padroes-de-stack/bevy.md`, `src/main.rs`); 4 subpassos por passo fixo (`src/main.rs`, `docs-mentor/contexto.json`); jogador articulado e bola compartilham cadência e fator de tempo, sem segundo impulso na bola (`bevy.md`); visual interpolado com `overstep_fraction_f64()` (`bevy.md`); f64 e zero alocação no laço de subpassos (`docs-mentor/padroes-de-stack/rust.md`); janela 1480×920 com present mode padrão (`src/main.rs`); target compartilhado `../bevy/target` (`.cargo/config.toml` e ADR `docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md`); telemetria JSONL por execução (`src/performance_telemetry.rs`). Não existe meta de FPS de tela: o FPS segue o vsync. Sem `[profile]` próprio: `cargo run` é debug sem otimização e `--release` é otimizado.

**Interpretação de “otimização mantendo o padrão”:** compilação debug e release iguais às do produto, sem perfil customizado; configuração alinhada (240 Hz, 4 subpassos, 1480×920, vsync padrão, `../bevy/target`); código sem alocação por passo, HUD reescrito só quando muda, telemetria gravada uma vez por segundo, malhas criadas uma vez e bola interpolada.

**O que muda, arquivo por arquivo:**
1. Novo `.mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs` (estimativa de 600 a 800 linhas), reconstruindo exatamente a interface que os dois `main.rs` chamam: `preparar_app` e argumentos (`contact`, `--contact`, `--interactive`, `--diagnostico`); geometria e constantes (`HZ`, `COXA`, `CANELA`, `TAMANHO_PE`, `MASSA_PE`, `DIREITA_Z`), `Forma`, `Peca`, `PoseInicial`, `PeDireito`, `Rig`; `montar_referencia` e `segmentos_direitos`; `torques_da_perna` (PD por tecla `Q/E`, `W/S`, `A/D`, limites, rigidez passiva e reação no pai); `passo_bola` e `variacao_angular_pe` (bola no solver do produto via `#[path]`, contato esfera–caixa do pé, `v + ω × r`, impulso uma vez por contato e reação devolvida ao pé); `controles_de_teste` (`C` 1x/¼, `P`, `R`), `montar_visuais`, `atualizar_visuais`, `atualizar_hud`; telemetria no contrato de `src/performance_telemetry.rs` mais engine, versão, subpassos e contatos pé–bola; `executar_diagnostico` sem janela, com teclas simuladas e custo da física por passo.
2. `codigo/avian/src/main.rs`: `SubstepCount(8)` → 4 e argumento da telemetria 8 → 4, alinhando com produto e Rapier (decisão do mantenedor).
3. `codigo/rapier/src/main.rs`: nenhuma mudança prevista.
4. `saida/roteiro-validacao-manual.md`: comandos novos sem `CARGO_TARGET_DIR` e resolução 1480×920.
5. `saida/relatorio.md`: seção “Reconstrução 25/10” com limites de fidelidade e tabela debug × release.
6. Mentor: pausar TASK-CHORE-004 para liberar a vaga e retomar TASK-SPIKE-001; narrativa e JSON recebem este plano e as evidências.

Nada muda no produto, `Cargo.toml` ou `Cargo.lock`; nenhuma dependência nova (Avian e Rapier já estão nos lockfiles dos spikes).

**Comandos depois da reconstrução (raiz do projeto):** `cargo run --locked --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact` e o mesmo com `--release`; idem para `rapier`.

**Critérios de aceite:**
0. Os dois spikes compilam em debug e release, e `clippy -D warnings` passa.
1. O diagnóstico sem janela passa nas duas engines e confere o comportamento do relatório: sem entrada o pé não se prepara e a bola não recebe impulso; `Q` recua a coxa; `W` dobra o joelho (~1,7 rad); `A/D` abre e devolve; `E/S` acerta a bola, que sai em +X; `C` desacelera para ¼, `P` pausa, `R` reinicia mantendo a velocidade, e tudo continua depois de 5 s. Comparação de direção e ordem de grandeza, não igualdade exata.
2. Tabela do custo da física por passo (média e p95) para Avian e Rapier em debug e release, medida sem janela.
3. O mantenedor roda os quatro comandos: janela com HUD e controles, JSONL gravado e FPS comparado com o protótipo normal nas mesmas condições.
4. No commit autorizado, `controle_comum.rs` entra no Git com `git add -f`.

**Riscos:** a reconstrução não é o original (os números de 22/10 são só referência; a comparação válida é debug × release do código novo e spike × protótipo na mesma resolução); a primeira compilação precisa baixar Avian e Rapier e o release leva minutos; o ajuste fino dos ganhos pode repetir armadilhas já registradas (tornozelo rígido prendendo o pé, ganhos altos tirando o movimento do plano, limite de torção do quadril no Avian); com `../bevy/target` não dá para compilar spike e produto ao mesmo tempo; o diagnóstico sem janela mede física, não renderização.

**Alternativas profissionais:** recuperar o original (tentado, sem sucesso); reescrever os spikes com outro desenho (fora do pedido; perde a pergunta sobre Avian/Rapier em release); benchmark mínimo das engines (mais barato, mas não mede o setup real de controle das juntas, contato e solver, e o mantenedor quer rodar os spikes com o boneco).

**Proporcionalidade:** pediram rodar os dois spikes em debug e release, otimizados e no padrão do protótipo. Proponho reconstruir só o módulo perdido, com a interface que os `main.rs` já esperam, mais uma linha no Avian. O diagnóstico sem janela não é crescimento: os dois `main.rs` já o chamam, e é a forma de verificar a reconstrução e medir debug × release sem ver a tela.

**Decisões aplicáveis:** `bevy.md` (240 Hz, cadência compartilhada, autoridade única da bola, interpolação); `rust.md` (sem alocação no laço, `clamp`); ADR do Bevy 0.20 (lockfile e `../bevy/target`); `.mentor/processos/laboratorio.md` (código só nos caminhos do laboratório, saída fora do Git). Exceção consciente: corpos das engines em f32, restritos ao laboratório; a bola segue em f64.

**Reuso:** `codigo/avian/src/main.rs` e `codigo/rapier/src/main.rs` (contrato); `src/physics/{interactor,math,profile,solver}.rs` via `#[path]`, como `codigo/solver-proprio`; `src/performance_telemetry.rs` (contrato JSONL e agregação, adaptado sem importar tipos do produto); `saida/relatorio.md`, `saida/roteiro-validacao-manual.md` e logs antigos (geometria, controles, cores, posição da bola, armadilhas).

**Habilidades:** planejamento: `planejamento`. Execução: `spike-e-investigacao`, `bevy-articulated-mechanics`, `bevy-ball-physics` (fronteira do contato), `observabilidade-logs`, `consistencia-do-projeto`.

**Avaliação:** planejamento com complexidade moderada, dominada pela incerteza, perfil geral, esforço médio. Execução com complexidade alta, dominada pela validação discriminatória (sem visão da janela e fidelidade da reconstrução); tamanho M; esforço humano M e IA G; perfil avançado, esforço alto.

**Varredura obrigatória:** nada novo. `RUSTSEC-2026-0344` no `ruzstd` dos lockfiles dos spikes já registrado e sem decisão; a telemetria só grava metadados técnicos da máquina.

**Validação manual:** obrigatória por ser SPIKE; roteiro em `saida/roteiro-validacao-manual.md`.
<!-- mentor:plano-reconstrucao:fim -->

## Registro de andamento · 21/10/2026

- A execução inicial do critério `contact` em Avian compilou e falhou na inicialização do sistema `drive_motors` com `error[B0001]: System parameter access conflict`.
- Causa: duas queries mutáveis do mesmo `RevoluteJoint` não demonstravam filtros mutuamente exclusivos. A PoC agora usa uma query combinada com `Option<&HipMotor>` e `Option<&KneeMotor>`, mantendo os motores independentes.
- Reexecução: `cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact` concluiu as 1.200 etapas e registrou seis amostras em `.mentor-saidas/spikes/futebol-controle-focado/saida/avian-contact.log`, sem o panic.
- Observação limitada: as amostras mostram o rig assentando/colapsando sobre o piso; após contato, a bola ganha velocidade em `+X` de aproximadamente `0,128 m/s`. Isso comprova execução e contato no harness, mas não valida equilíbrio nem qualidade do chute.
- O spike permanece em execução; os demais critérios, a comparação entre candidatos, o relatório e a validação manual seguem pendentes.
- Varredura obrigatória do núcleo: nada encontrado nesta correção quanto a segurança, dados pessoais, performance com impacto de usuário, requisito contradito ou gate sem verificação.

### Evidência comparativa complementar · 21/10/2026

- O harness Avian não resolvia juntas porque o manifesto desativava os recursos padrão sem habilitar `xpbd_joints`. Ativado o recurso no manifesto descartável; o grafo passou a conter três juntas e o rig articulado ficou estável com o tronco de referência fixo.
- Para isolar atuação, os modos `control`/`no-input` não têm piso e mantêm a bola estática. O modo `contact` tem piso e bola dinâmica. O tronco é fixo: equilíbrio, perna de apoio, inclinação corporal, câmera e entrada interativa continuam fora desta fatia.
- As dimensões do pé, tronco e piso foram normalizadas entre candidatos: `avian3d::Collider::cuboid` usa dimensões totais; Rapier usa meias dimensões. Logs anteriores foram preservados, mas não são comparáveis.
- Avian: em `t=3.4`, o pé em `control` chegou a `(0.733, 0.322)` contra `(0.176, 0.041)` em `no-input`. No contato, a bola atingiu aproximadamente `(+1.306, 0, +0.045) m/s` e continuou no piso largo até `t=5`. Evidências: `.mentor-saidas/spikes/futebol-controle-focado/saida/avian-control-isolated.log`, `avian-no-input-isolated.log` e `avian-contact-final.log`.
- Rapier: as juntas respondem aos motores, mas o perfil inicial não alcançou a bola. Uma calibração única para torque `300`, rigidez `800`, amortecimento `40` ampliou o movimento sem piso; com piso, a perna não alcançou a bola no intervalo. Não se conclui incapacidade do Rapier. Evidências: `rapier-control-final.log`, `rapier-control-tuned.log`, `rapier-no-input-final.log`, `rapier-contact-final.log` e `rapier-contact-tuned.log`.
- Linha de base própria executa o `apply_articulated_strike` real do produto: sem velocidade do pé, impulso zero; com `1.3 m/s` em `+X` e parâmetros do peito do pé, bola chega a `1.967 m/s` em `+X`. Esse solver aplica o impacto na bola, mas não simula nem recebe reação da perna. Evidência: `solver-proprio-contact.log`.
- Fork real: `../bevy/Cargo.toml` declara `0.20.0-dev`, enquanto as engines declaram `0.20`. A verificação direta anterior encontrou identidades de Bevy duplicadas; os logs de movimento usam `uma cópia diagnóstica do Bevy com metadados normalizados para 0.20.0`, então não demonstram compatibilidade com o fork real.
- Reprodução registrada: `cargo check --offline` em `codigo/avian-fork-check/Cargo.toml` e `codigo/rapier-fork-check/Cargo.toml` falha em `App::add_plugins`, porque o plugin usa a identidade estável de `bevy_app` e o aplicativo usa `bevy_app 0.20.0-dev`. Saídas completas em `saida/avian-fork-compat.log` e `saida/rapier-fork-compat.log`. O critério de compatibilidade foi verificado como bloqueado e registrado, não aprovado para integração.
- Criados `saida/relatorio.md`, `saida/casos-validacao.md` e `saida/roteiro-validacao-manual.md`. A execução está headless; a validação visual/manual e a decisão da fronteira única do contato continuam pendentes.
- Varredura obrigatória: sem achados de segurança, dados pessoais ou performance de usuário nesta fatia. Requisito pendente: equilíbrio/apoio e resposta visual ainda não foram simulados. O `doctor` continua sem execução no ambiente do mantenedor por ausência de `node`, conforme informado.

## Registro de andamento · 22/10/2026

- Recompilação após o ajuste de contato: `cargo check --locked` e `cargo build --locked` passaram para Avian e Rapier. Evidências em `.mentor-saidas/spikes/futebol-controle-focado/saida/avian-stable-check-refined.log`, `rapier-stable-check-refined.log`, `avian-stable-build-refined.log` e `rapier-stable-build-refined.log`.
- O critério 0 foi registrado via `node mentor.mjs task criterio TASK-SPIKE-001 0 --comando ...`, repetindo check, build, árvore de `bevy_app` e detecção de duplicatas Bevy; log integral em `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792691592208.log`.
- Auditoria automatizada com `cargo-audit 0.22.2` encontrou `RUSTSEC-2026-0344` em `ruzstd 0.8.3` nos dois lockfiles, CVSS 7.5, com correção a partir de `0.9.1`. O Bevy Image 0.20.0 declara a faixa `^0.8.0`; o harness não carrega imagens próprias, mas essa dependência está habilitada. Também há aviso `unmaintained` para `ttf-parser 0.25.1`. Saídas em `saida/avian-stable-security-audit.log` e `rapier-stable-security-audit.log`.
- Não encontrei release Bevy 0.20.1 publicada na consulta de 22/10/2026. Alterar a seleção de recursos de Bevy pode remover KTX2/Zstd e mudar recursos de renderização; nenhuma mitigação foi aplicada. Perguntei ao mantenedor se prefere registrar e seguir com o harness, remover KTX2/Zstd ou esperar correção upstream. Risco ainda não foi aceito.
- Execução automatizada do modo `contact` nesta sessão falhou antes da simulação porque não há compositor Wayland (`NoCompositor`). As duas compilações passaram. O roteiro orienta executar no terminal gráfico do VS Code; contato e movimentos continuam sem confirmação humana.
- Varredura obrigatória: risco de segurança acima em dependência transitiva; nenhum dado pessoal adicionado; impacto de performance restrito ao tempo de compilação local; requisito de controle visual permanece pendente; `cargo check` e `cargo build` passaram, mas auditoria e validação gráfica seguem pendentes.
- `node mentor.mjs verificar` passou. O `doctor` mantém a tarefa em execução e avisa que `saida/**` contém arquivos rastreados pelo Git, com possibilidade geral de dados reais; preservei os registros existentes e não encontrei dado pessoal adicionado nesta rodada.
- Os logs completos em `.mentor-saidas/**` e `docs-mentor/.evidencias/logs/**` estão ignorados pelo Git. Os resumos e referências estão nos registros da tarefa, mas as saídas completas ainda existem apenas localmente; não forcei inclusão nem fiz commit/push.

### Validação visual do mantenedor · 22/10/2026

- O mantenedor abriu Avian e Rapier. As capturas mostram os dois HUDs e rigs em execução; a abertura da janela passou.
- Resultado visual reprovado: ambos os corpos caem; a perna recua, mas o movimento é curto demais para identificar com clareza qual articulação está agindo; os controles ficaram confusos. No Rapier, o tronco aparenta flutuar.
- Resultado de contato reprovado: no modo `contact`/`--contact`, não houve contato visível; os HUDs dos dois candidatos mostram `contatos válidos: 0`.
- Causa compatível encontrada no código: pelve, tronco e perna de apoio são corpos dinâmicos; os motores controlam ângulos relativos, sem controlador global de equilíbrio, e o pé de apoio não é ancorado. O modo `contact` apenas aproxima a bola para `x=0,50 m`; pela geometria inicial, a superfície ainda fica cerca de `0,31 m` além da ponta do pé e depende de um movimento comandado. Isso não prova que equilíbrio físico seja impossível; mostra que este harness não o implementou.
- O mantenedor esclareceu que o experimento relevante deve mostrar o corpo em pé, com somente a perna direita controlável. Registrei a reprovação em `saida/casos-validacao.md` e atualizei `saida/relatorio.md`. Não marquei os critérios visuais como aprovados nem fechei a tarefa.
- Varredura obrigatória: o risco RustSec `RUSTSEC-2026-0344` segue sem decisão; nenhum dado pessoal novo; sem impacto de performance de usuário por se tratar de harness local; o requisito central de apresentação/contato não foi atendido; check/build existem como evidência, mas não cobrem os critérios visuais reprovados.


### Telemetria de desempenho e validação parcial · 22/10/2026

- O mantenedor relatou que Avian e Rapier parecem iguais, ambos chegam a cerca de 15 FPS no máximo, foi possível chutar a bola graybox e não há controle de orientação do tornozelo/pé para trivela/chapado ou peito/cavadinha. O mantenedor disse para não adicionar outros movimentos; nenhum controle novo foi implementado.
- A esfera visível continua sendo uma malha branca simples do graybox. O código usa o perfil `CANONICAL_FOOTBALL` e o solver próprio para a simulação, mas não renderiza as variantes visuais já existentes no protótipo.
- Planejamento da extensão registrado na versão 4 do plano: JSONL por execução, amostra a cada segundo, tempo de quadro/FPS, contagem de atualizações/subpassos, duração do bloco física+contato, entidades, tempo/estado de pausa, resolução, modo de apresentação, perfil de build e adaptador gráfico. Os dados vão para `saida/telemetria-performance/`, sem sobrescrever `telemetry/`.
- O intervalo fora do bloco medido de física também inclui renderização, driver, compositor e espera de apresentação. A instrumentação não usa timestamps internos da GPU; a causa permanece desconhecida até analisar os arquivos reais.
- `cargo check`, `cargo clippy -- -D warnings` e `cargo build` passaram nos dois candidatos depois da mudança. Evidência registrada por `node mentor.mjs task criterio TASK-SPIKE-001 0 --comando ...` em `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792709570213.log`. A evidência consolidada atual também inclui a árvore de `bevy_app`; os logs anteriores permanecem como histórico. O diagnóstico físico continua em `TASK-SPIKE-001-criterio-1-1792695786645.log`.
- O critério de execução do JSONL ainda está sem evidência, pois requer abrir cada janela gráfica por pelo menos 10 segundos. As sessões de FPS relatadas pelo mantenedor não foram gravadas por esta nova instrumentação.
- Varredura obrigatória: nenhum dado pessoal ou segredo foi adicionado; sem dependências novas ou alterações no produto; o advisory `RUSTSEC-2026-0344` segue registrado e sem decisão; medição de performance do harness está pendente; gates de build/lint/compilação do harness foram evidenciados, enquanto a coleta manual do JSONL não foi executada.

## Registro de andamento · 25/10/2026

- A cópia do repositório foi recriada; `codigo/controle_comum.rs`, `target-avian` e os JSONL de 22/10 não vieram, porque estavam ignorados pelo Git. Busca no disco, no HD externo (parcial) e nos históricos de editores e agentes sem resultado. Plano de reconstrução aprovado (revisão 3, acima).
- Mentor: TASK-CHORE-004 pausada para liberar a vaga, depois de o mantenedor pedir a exclusão do JSONL não commitado de 25/10 (protótipo em release, ~120 FPS), que bloqueava a pausa; os números foram lidos antes e estão no relatório. TASK-SPIKE-001 retomada.
- Ambiente: o `cargo` desta máquina está em `~/.cargo/bin` (rustup instalado em 25/10/2026, Rust 1.99.1) e não estava no `PATH` do shell da sessão; os comandos foram rodados com o `PATH` ajustado.
- `controle_comum.rs` reconstruído com 1.305 linhas, acima da estimativa de 600–800 do plano, sem mudar o escopo: diagnóstico, telemetria e HUD são as partes maiores.
- Primeira compilação: sistemas públicos usavam tipos privados (erro `private type`); tipos tornados públicos com campos privados.
- Primeiro diagnóstico: Rapier passou; Avian não trouxe a perna de volta com `D` (z 0,27 m). Tornozelo rígido prendendo o pé no piso, armadilha já registrada em 22/10. Ajustes comuns às duas engines: rigidez do tornozelo 8 → 3, abertura 0,45 → 0,32 rad, joelho -2,1 → -1,7 rad, amortecimento da abertura 10 → 14. Depois disso, passou nas duas, em debug e release.
- Medição extra, sem mudar arquivos do plano: Avian medido com 8 subpassos antes da troca para 4, para separar subpassos de otimização de build.
- Critérios 0, 1, 2, 3 e 6 evidenciados por `node mentor.mjs task criterio` (logs `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-{0,1,2,3,6}-1792944*.log`). Critérios 4, 5 (nova coleta com teclas) e 7 (versionar o módulo no commit autorizado) pendentes.
- Janelas curtas (~12 s) abertas automaticamente nas quatro combinações gravaram JSONL; o mantenedor mexeu a perna e chutou em cada uma (um contato por janela) e relatou release sem lag e debug com lag. Medianas: release ~119,8 FPS nas duas engines (limite do vsync); debug 43,7 (Avian) e 27,5 (Rapier, mínimo 3,7).
- Validação do mantenedor (vale para as duas engines): R0, R1, R3 e R4 aprovados; R2 reprovado, porque a perna abria só alguns graus.
- Causa do R2: a mola passiva de torção do quadril tinha o sinal invertido e aumentava a torção. No Avian, sem limite de torção, a coxa girava até ~70°; no Rapier, o limite de ±0,05 rad da junta escondia o erro. A primeira falha do `D` no Avian, atribuída ao tornozelo, provavelmente tinha a mesma causa. Corrigido o sinal, alvo de abertura 0,32 → 0,60 rad e diagnóstico endurecido (abertura > 0,45 rad e torção < 0,15 rad). Diagnóstico passa nas duas engines em debug e release; critérios 0–3 regravados. R2 aguarda novo teste do mantenedor.
- Varredura obrigatória: nada novo. `RUSTSEC-2026-0344` segue sem decisão; nenhum dado pessoal novo; a performance do harness foi o objeto da rodada; nenhum requisito contradito; os gates do produto não se aplicam ao laboratório.

### Retomada depois da TASK-CHORE-005 · 25/10/2026

- TASK-SPIKE-001 pausada no commit WIP `e42a3df` (com `controle_comum.rs` versionado por `git add -f`) para a TASK-CHORE-005, que otimizou o perfil dev; os três commits foram enviados a `origin/main` com autorização do mantenedor. Tarefa retomada.
- Critério 7 evidenciado: `controle_comum.rs` está no Git e no remoto.
- Diagnóstico com o debug otimizado: mesmos comportamentos (abertura 39° no Avian e 37° no Rapier) e custo por passo próximo do release. Relatório, roteiro e R5 atualizados: em debug os spikes rodam a ~120 FPS, confirmado pelo mantenedor.
- Reteste do R2 aprovado pelo mantenedor nas duas engines; validação manual registrada (R0–R5) e critérios 4 e 5 evidenciados. Relatório ganhou a seção “Conclusão e recomendação”.

## Resultado atual
Em 25/10/2026 o módulo comum foi reconstruído e o FPS baixo dos spikes foi explicado pelo build `debug`: em release a física de Avian e Rapier custa 0,24 e 0,31 ms por passo (6–8% do tempo real) e as janelas chegam a ~120 FPS, como o protótipo normal; em debug custa 2,96 e 4,48 ms, perto ou acima do orçamento de 4,17 ms. Reduzir os subpassos do Avian de 8 para 4 pesou pouco. Com a TASK-CHORE-005, o debug otimizado também roda a ~120 FPS. O mantenedor aprovou R0–R5 nas duas engines (R2 depois da correção da torção). Nenhuma engine escolhida; o relatório recomenda decidir na fatia do personagem, com leve vantagem do Avian nos dados atuais.

Histórico de 22/10: a montagem anterior foi reprovada visualmente. A montagem com base fixa passou no diagnóstico físico dos dois candidatos. O mantenedor relatou que conseguiu chutar a bola e que os candidatos parecem iguais; os JSONL depois mediram FPS mediano de 9,51 no Avian e 13,66 no Rapier, com cerca de 73–75% do tempo real no bloco de atuadores, física e contato. A coleta foi em debug e as quedas do Rapier foram grandes. Os movimentos do tornozelo não foram acrescentados conforme a orientação desta rodada. Não há engine selecionada nem aprovação da naturalidade do chute.

## O que foi descartado nesta fatia
O corpo inteiro livre e o controlador de equilíbrio foram retirados deste experimento. Clipes ou IK não comandam a perna direita. Corpo e apoio terão apresentação por animação na proposta completa; nesta rodada são pose fixa de referência. O solver próprio continua autoridade da bola. A comparação não escolheu Avian ou Rapier.

## Próximo passo recomendado
Em 25/10/2026, depois da retomada: o mantenedor reteste `A`/`D` (R2) nas duas engines com o comando sem `--release`. Com R2 aprovado, registrar a validação, o desfecho e pedir o Portão 2. A escolha de engine continua para uma fatia posterior.

Antes da retomada: o mantenedor roda os quatro comandos do roteiro (Avian e Rapier, debug e release), avalia R0–R5 em `saida/casos-validacao.md` e envia os quatro caminhos JSONL. Depois, com autorização, commit com `git add -f` do `controle_comum.rs` (critério 7).

Histórico de 22/10: executar cada harness por pelo menos 10 segundos seguindo o roteiro atualizado e enviar os dois caminhos JSONL que aparecem no terminal. Analisar tempo de quadro versus física/contato e o adaptador gráfico antes de sugerir qualquer otimização. Não adicionar movimentos nesta rodada. Modelagem/rig/clipes do restante do corpo e adoção de uma engine continuam sendo decisões de fatias posteriores.

## Desfecho e Validação Real

Em 22/10/2026, o mantenedor delimitou o teste à perna direita física e seu contato com a bola, pediu remoção do temporizador e alternância da câmera lenta. Atualizei o plano preservando os dois planos anteriores integralmente. A revisão implementa base fixa, três segmentos direitos dinâmicos, quadril/tornozelo esféricos e joelho em dobradiça, atuação por torques limitados e reações opostas, geometria lateral/ancoragens corrigidas e contato real com o solver da bola.

As falhas intermediárias do diagnóstico foram tratadas como falhas reais, não como aprovação: tornozelo rígido impedia movimento no piso; montagem intermediária e ganhos iniciais não deram recuo legível; o limite estreito de twist do quadril Avian restringiu o recuo. O tornozelo passou a ser passivo em três eixos, os torques usam um controlador compartilhado e limites/rigidez foram ajustados conforme o comportamento observado. A normal do impacto vem da geometria e a velocidade considera a rotação do pé. Permanecem massa efetiva aproximada, ausência de CCD geral e falta de calibração biomecânica.

Check, lint com `-D warnings` e build passaram para ambos; evidência `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792695755154.log`. O diagnóstico físico passou para ambos, incluindo ausência de preparação sem entrada, recuo, flexão, abertura/retorno lateral, um contato válido, execução maior que cinco segundos, tempo físico em ¼, pausa e reinício preservando velocidade; evidência `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-1-1792695786645.log`. Isso não aprova a aparência/naturalidade; N0–N5 em `saida/casos-validacao.md` continuam aguardando nova avaliação humana. A reprovação visual anterior está preservada e não foi apagada por esses números.

Varredura obrigatória: advisory `RUSTSEC-2026-0344` de dependência transitiva segue registrado e sem decisão; nenhum dado pessoal adicionado; produto/solver/dependências não foram alterados nesta revisão; a telemetria mediu carga alta no bloco físico, sem timestamps de GPU e ainda sem comparação de release; requisitos de tempo/câmera foram implementados, mas legibilidade e naturalidade exigem observação. O novo módulo compartilhado existe no SSD e foi compilado pelos dois candidatos, porém é ignorado pelo Git; sua futura inclusão requer adição explícita. A tentativa de `git add -N -f` foi impedida pelo `.git` somente leitura desta sessão. A tarefa continua aberta, sem fechamento, commit ou push.


### Complemento ao desfecho em aberto · coleta de performance

O mantenedor executou os dois candidatos com o logger JSONL. Avian registrou 75,1 segundos e 71 amostras; Rapier, 39,9 segundos e 37 amostras. Ambas ficaram em 1x, sem pausa, em build debug, 1280×800 e modo FIFO, com AMD Radeon RX 6600/RADV/Vulkan e 12 threads lógicas. As medianas após os cinco segundos iniciais foram 9,51 FPS no Avian e 13,66 no Rapier; Rapier oscilou de 3,49 a 19,84 FPS. A impressão anterior de desempenho igual não se confirmou nesta coleta.

O bloco cronometrado de atuadores, física e contato consumiu mediana de 786,9 ms por segundo real no Avian (74,74%) e 758,7 ms/s no Rapier (72,90%). Custou aproximadamente 3,0–3,1 ms por passo fixo de 240 Hz, cujo orçamento é 4,17 ms. Essa cadeia é a maior parcela medida e explica parte relevante dos quadros lentos. O percentual é de tempo decorrido por `Instant` dentro do trecho instrumentado, não de utilização total da CPU nem da GPU. Atuadores, solver da engine e contato customizado são cronometrados juntos, então o log não atribui o custo a cada componente. O restante estimado foi 26,29 ms/quadro no Avian e 17,40 ms/quadro no Rapier, mas inclui sistemas restantes, renderização, driver, compositor e espera FIFO; não é medida de GPU. Não há timestamps de GPU. Ambas as sessões registraram contato com a bola, que chegou a 2,08 m/s no Avian e 2,399 m/s no Rapier. Como as sessões foram sequenciais e as teclas não são registradas, a variação não prova superioridade geral de uma engine.

A evidência do critério 5 registra os arquivos `saida/telemetria-performance/avian-1792709705786-473952.jsonl` e `saida/telemetria-performance/rapier-1792709793013-490103.jsonl`. A comparação ainda foi feita em debug; recomenda-se repetir em release sob condições controladas antes de atribuir diferenças à engine ou otimizar. N0–N4 permanecem pendentes de avaliação visual. A tarefa continua aberta, sem fechamento, commit ou push.


### Desfecho da revisão 3 · reconstrução · 25/10/2026

O `controle_comum.rs`, perdido por nunca ter sido versionado, foi reconstruído com a interface dos dois `main.rs`, no padrão do protótipo normal (240 Hz, 4 subpassos, interpolação da bola, janela 1480×920, telemetria no contrato do produto), e agora está no Git e no remoto. O Avian foi alinhado a 4 subpassos. O diagnóstico sem janela passa nas duas engines em debug e release; o mantenedor aprovou R0–R5 nas duas.

O FPS baixo de 22–23/10 vinha do build debug sem otimização: a física custava 2,9–4,5 ms por passo, perto ou acima do orçamento de 4,17 ms, contra 0,24–0,31 ms em release. A TASK-CHORE-005 otimizou as dependências no perfil dev, e o debug passou a ~120 FPS, confirmado pelo mantenedor.

Armadilhas: a mola passiva de torção do quadril tinha o sinal invertido, escondida no Rapier pelo limite da junta e visível no Avian como uma coxa girando ~70°; a primeira atribuição ao tornozelo estava errada, e o diagnóstico tinha limiar frouxo, que agora exige abertura acima de 0,45 rad e torção abaixo de 0,15 rad. O `cargo` não estava no `PATH` dos shells não interativos. A máquina de 14 GiB travou duas vezes no link com depuração completa das dependências, resolvido na TASK-CHORE-005.

Gates: os gates do produto não se aplicam ao laboratório; check, clippy com `-D warnings`, build debug e release e unicidade do `bevy_app` passaram nas duas engines (critério 0). Critérios 0–7 evidenciados.

Varredura obrigatória: segurança, `RUSTSEC-2026-0344` segue sem decisão nos lockfiles; dados pessoais, nada novo; performance, explicada e resolvida pela otimização de build; requisitos, nada contradito; gates, executaram de fato.

```json mentor:memoria
{
  "resultado": "Avian 0.8 e Rapier 0.37 sustentam a perna direita articulada com contato pé–bola sob autoridade do solver próprio a 240 Hz e ~120 FPS em build otimizado; R0–R5 aprovados nas duas; nenhuma engine escolhida, leve vantagem do Avian nos dados atuais.",
  "aprendizados": [
    "O FPS baixo dos spikes era o build debug sem otimização das engines, não a física ou a complexidade do rig.",
    "Código de laboratório sob pasta ignorada pelo Git se perde numa nova clonagem; versionar com git add -f no commit autorizado.",
    "Limite de junta da engine pode esconder erro de sinal de mola passiva; o diagnóstico deve medir a grandeza que a mola controla (torção), não só o efeito final."
  ],
  "limites_conhecidos": [
    "Base fixa: sem equilíbrio nem reação do corpo inteiro.",
    "O código reconstruído não reproduz os números de 22/10; ganhos e contato são outros.",
    "Massa efetiva aproximada pela do pé; sem CCD geral; tornozelo passivo sem comando."
  ]
}
```
