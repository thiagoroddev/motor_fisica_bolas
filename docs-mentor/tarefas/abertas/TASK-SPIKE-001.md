# TASK-SPIKE-001 · Validar acoplamento físico de corpo articulado e contato do pé com a bola

<!-- mentor:plano:inicio -->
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
<!-- mentor:plano:fim -->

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


## A resposta (provisória; validação pendente)
Avian é o candidato mais promissor para o próximo harness articulado: com `xpbd_joints` habilitado, entrada e ausência de entrada geraram movimentos distintos e o contato mudou a velocidade da bola. Rapier também moveu as juntas, mas a trajetória e o contato continuam sem calibração suficiente. O solver próprio existente serve como autoridade de impacto na bola, não como simulador de perna. A compatibilidade com Bevy 0.20.0-dev e a autoridade única do contato impedem decisão de integração.

## O que foi descartado (provisório)
Não se fixa a hipótese de quatro comandos nem se adota animação gravada como autoridade do movimento. Não se descarta Rapier por incapacidade: apenas o perfil testado deixou de alcançar a bola. O solver próprio não é alternativa pronta para corpo articulado; construir essa capacidade exigiria trabalho além do solver de bola atual. Dois solvers não devem aplicar o mesmo impacto.

## A tarefa que isto destrava
Uma próxima fatia deve resolver o vínculo semver do fork Bevy real, criar harness visível com perna de apoio e definir um contrato de contato que preserve uma única autoridade. A recomendação atual é avaliar Avian nesse harness antes de qualquer alteração no produto.

## Desfecho e Validacao Real
Pendente: o roteiro manual foi preparado, mas ainda não foi revisado/confirmado pelo mantenedor. O harness headless não valida equilíbrio, inteligibilidade visual em câmera lenta ou sensação de controle. Não fechar a tarefa até a revisão humana e a autorização do Portão 2.
