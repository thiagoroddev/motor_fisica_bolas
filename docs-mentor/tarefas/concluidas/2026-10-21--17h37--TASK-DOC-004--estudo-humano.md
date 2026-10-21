# TASK-DOC-004 · Criar habilidade para pesquisa técnica iterativa do jogo

## Resumo da correção
A habilidade `pesquisa-tecnica-de-jogos` agora descreve o ciclo de pesquisa técnica do jogo: inventário e roteiro de perguntas versionados, investigações estreitas e sequenciais, registro rastreável das evidências, sínteses por tema/categoria/modo e geral, adaptação a Rust/Bevy e avaliação explícita das lacunas e da suficiência para o objetivo. Ela aproveita os roteiros e a organização documental existentes, e suas cópias do Codex e Claude foram geradas e sincronizadas.

## Plano técnico aprovado

### Problema e objetivo

As pesquisas necessárias ao jogo cobrem dados físicos, técnicas de jogos, modos e adaptação a Rust/Bevy. O trabalho perde qualidade quando perguntas amplas são enviadas em lote e as descobertas que geram novas perguntas não são conduzidas em etapas. Criar uma habilidade reutilizável que organize o percurso desde o inventário existente e o roteiro de pesquisa até levantamentos focados, sínteses por categoria/modo, síntese geral e avaliação explícita das lacunas e da suficiência para o objetivo de código.

### Alternativas consideradas

1. Ampliar `ball-lifecycle-engineer`: reaproveita uma habilidade existente, mas mistura pesquisa transversal com o ciclo específico de implementar e calibrar bolas; deixa personagens, objetos e modos como casos condicionais dentro de uma habilidade de bolas.
2. Criar `pesquisa-tecnica-de-jogos`: separa a competência transversal, reutiliza os roteiros e modelos já existentes e encaminha a pesquisa de bolas e spikes às habilidades especializadas quando necessário. Esta é a opção aprovada.

### Arquivos

- `[NEW] docs-mentor/skills/pesquisa-tecnica-de-jogos/SKILL.md`: habilidade em pt-BR com o método iterativo, evidência rastreável, sínteses graduais, adaptação a Rust/Bevy e critérios para decidir suficiência.
- `[GENERATED] .agents/skills/pesquisa-tecnica-de-jogos/SKILL.md` e `.agents/skills/.mentor-skills.json`: cópia e registro produzidos por `node mentor.mjs gerar`.
- `[GENERATED] .claude/skills/pesquisa-tecnica-de-jogos/SKILL.md` e `.claude/skills/.mentor-skills.json`: cópia e registro produzidos por `node mentor.mjs gerar`.

Não editar código nem dossiês de pesquisa nesta tarefa. Reutilizar `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/00 - Roteiro geral de pesquisa por modo de jogo.md`, `01 - Modelo de pesquisa por modo de jogo.md`, os dossiês em `pesquisa-bolas/`, `docs-mentor/skills/ball-lifecycle-engineer/SKILL.md` e `docs-mentor/skills/spike-e-investigacao/SKILL.md`.

### Organização do acervo de pesquisa

Antes de pesquisar, inspecionar diretórios, índices e nomes próximos e declarar onde ficam pergunta, resposta/levantamento, síntese por categoria/modo e síntese geral. Seguir a árvore atual: fundamentos em `01_fisica_inicial/`; sínteses gerais vigentes em `02_sintese_inicial/`; estática → movimento → síntese representativa → proposta para o motor em cada `pesquisa-bolas/<categoria>/`; uma pasta e par Pergunta/Resposta para cada tema focado em `pesquisa-fisica-geral/`; pesquisas de contato/controle por modo em `pesquisa-modos/`. Distinguir dados de gameplay observado de documentação técnica pública de jogos e softwares. Tratar `pesquisas-iniciais-racunhos/` como material exploratório até validar e promover achados com fontes. Manter a síntese que fundamenta código futuro em pesquisa estruturada e separada de `DOC IMPLEMENTADO - SINTEZE`, que reflete código existente. Não reorganizar pastas nem editar esses dossiês nesta tarefa.

### Critérios de aceite

1. A habilidade exige que cada decisão ou aspecto importante tenha pergunta explícita antes da pesquisa; o roteiro geral e o inventário de perguntas ficam salvos em arquivo versionado, as investigações são focadas e sequenciais, e perguntas derivadas, levantamentos e sínteses por assunto, categoria/modo e geral permanecem rastreáveis.
2. A habilidade distingue medição, norma, documentação oficial, observação de jogo, derivação, inferência e desconhecido; registra unidades, condições, fontes e limites.
3. A habilidade liga evidência a técnica, adaptação pertinente a Rust/Bevy e cenário de validação, e define quando a pesquisa está pronta, parcial ou bloqueada para o objetivo.
4. A habilidade orienta onde ficam perguntas/respostas, levantamentos por categoria, referências de jogos/softwares e sínteses gerais, seguindo a organização atual e separando pesquisa pré-código da documentação do código implementado.
5. A habilidade reutiliza os documentos e habilidades existentes sem reorganizar o acervo; as cópias geradas ficam sincronizadas.

### Impacto, riscos e proporcionalidade

Impacto documental local no modo como pesquisas futuras são preparadas e entregues. Sem impacto em código, arquitetura do motor, dados de jogo ou dependências. O risco principal é duplicar roteiros existentes ou dar certeza indevida a evidência incompleta; a habilidade deverá apontar para os roteiros atuais e exigir classificação de evidência, contexto e lacunas.

O pedido é por uma habilidade reutilizável, então uma fonte `SKILL.md` e as duas cópias geradas pelo mecanismo já existente são proporcionais. Não acrescentar templates, scripts ou dependências porque os roteiros e dossiês atuais já fornecem a estrutura de pesquisa.

### Validação

- Executar o validador `quick_validate.py` do `skill-creator` sobre a habilidade-fonte.
- Executar `node mentor.mjs gerar` e `node mentor.mjs verificar` para confirmar sincronismo e integridade.
- Não executar gates Rust nem criar testes de produto: não há alteração de código ou comportamento do motor.

## Aprendizados ou armadilhas
Perguntas focadas precisam ser planejadas e guardadas junto da pesquisa: sem um inventário persistente, decisões importantes ficam sem pergunta, e perguntas derivadas de uma resposta podem se perder entre sessões. A organização existente já separa fundamentos, levantamentos, sínteses por categoria/modo e documentação do que está implementado; a habilidade deve orientar essa estrutura, sem criar uma segunda árvore concorrente.

## Roteiro Sugerido de Validacao Manual (Usuario)
Leitura da habilidade gerada, com atenção à separação entre fontes e inferências e à avaliação de suficiência para o escopo.

## Desfecho e Validacao Real

### Resultado observado

A habilidade foi criada em `docs-mentor/skills/pesquisa-tecnica-de-jogos/SKILL.md`. O fluxo exige que o roteiro e o inventário de perguntas importantes sejam arquivos versionados, registra por que cada pergunta importa e onde suas respostas e sínteses serão guardadas, conduz cada frente de pesquisa com foco e acompanha perguntas derivadas. Também orienta a classificar evidências, separar observação de jogos de documentação técnica pública, sintetizar progressivamente e declarar se o material é suficiente para o objetivo de implementação.

As instruções usam a organização já existente em `docs/Pesquisas/pesquisas-estruturadas/`, incluindo os dossiês de bolas, física geral e modos. Elas distinguem pesquisa pré-código de `DOC IMPLEMENTADO - SINTEZE`, que deve continuar refletindo o código existente. Foram geradas as cópias para `.agents/` e `.claude/`. Nenhum dossiê de modalidade, código do produto ou dependência foi alterado nesta tarefa.

### Armadilhas de ambiente

O sandbox impediu gravações iniciais em `.git` e nos espelhos gerados em `.agents/`; a operação autorizada de geração e o início formal da tarefa foram concluídos com a permissão de execução necessária. As gravações foram conferidas depois. Havia alterações locais preexistentes em arquivos de pesquisa de futebol e no workspace do Obsidian; elas permaneceram fora do escopo e não serão incluídas no commit desta tarefa.

### Validação e gates

- `quick_validate.py` sobre a habilidade-fonte: **APROVADO**.
- `node mentor.mjs verificar`: **APROVADO**.
- Comparação da habilidade-fonte com os espelhos `.agents/` e `.claude/`: **APROVADO**, conteúdo sincronizado.
- `git diff --check`: **APROVADO**, sem erros de whitespace.
- Validação manual de produto: **não se aplica**; a entrega é documental e não altera UI ou comportamento executável.
- Gates Rust de tipos, lint, testes e build: **NÃO EXECUTADOS**; não houve mudança de código e eles não são apresentados como aprovados.

### Varredura dos achados obrigatórios

- Segurança: nenhum achado novo; não houve mudança de código ou dependências.
- Dados pessoais: nenhum dado pessoal foi acrescentado.
- Performance: sem mudança executável ou impacto de desempenho.
- Requisitos ausentes ou contraditos: nenhum requisito do produto foi alterado; a habilidade registra a necessidade de explicitar lacunas da pesquisa antes de fundamentar código.
- Gates sem verificação: nenhum gate documental obrigatório ficou sem evidência; os gates do produto não se aplicam a esta entrega DOC.

### Conclusão

Os critérios documentais foram atendidos, a validação da habilidade e a integridade dos espelhos passaram, e o escopo da tarefa está pronto para encerramento. As alterações preexistentes em documentos de pesquisa e no workspace do Obsidian ficam preservadas fora do commit.

```json mentor:memoria
{
  "resultado": "Habilidade de pesquisa técnica criada com roteiro e inventário de perguntas persistentes, condução iterativa focada, rastreabilidade de evidências, síntese progressiva, orientação de organização do acervo e avaliação de suficiência para implementação em Rust/Bevy.",
  "aprendizados": [
    "Perguntas focadas e perguntas derivadas precisam permanecer em arquivos versionados para orientar pesquisas entre sessões.",
    "Reutilizar a árvore existente mantém perguntas, dados, sínteses por categoria/modo e documentos do código implementado em seus papéis próprios."
  ],
  "limites_conhecidos": [
    "A habilidade define o processo de pesquisa; não realizou pesquisa nova para um modo específico nem implementou código do produto.",
    "A suficiência futura depende do objetivo concreto, da qualidade das fontes encontradas e das lacunas explicitadas em cada pesquisa."
  ]
}
```
