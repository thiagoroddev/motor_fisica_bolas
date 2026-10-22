# TASK-CHORE-002 · Migrar o projeto para Bevy 0.20.0 estável e reparar incompatibilidades

Plano de referencia: docs-mentor/rascunhos/planejamentos/futebol-controle-focado/2026-10-21--bevy-0-20-estavel.md
<!-- mentor:plano:inicio sha256="92a8570f817524a1795e20d148340a0e19542099abbecfd260a5c9d6b6e6f0e5" -->

# Planejamento · Migrar o produto para Bevy 0.20.0 estável

**Tarefa:** TASK-CHORE-002 · filha de TASK-CHORE-001
**Estado:** Portão 1 original e replanejamento do MSRV aprovados; limpeza do lint separada na TASK-CHORE-003 por decisão do mantenedor. A TASK-CHORE-002 mantém o critério de lint verde e só fecha depois que a tarefa separada for integrada e os gates forem repetidos.
**Cerimônia:** Strict · decisão de dependência e APIs do motor.

## 1. Pedido e problema

O pedido é atualizar o projeto para a versão estável do Bevy, corrigir o que deixar de compilar ou funcionar e preservar o estado atual para restauração. A solicitação de backup foi cumprida antes deste planejamento: o commit 90c37b3 e os commits anteriores foram enviados a origin/main, e o estado anterior à migração pode ser restaurado por esse histórico.

O problema técnico é a identidade de origem e a divergência de API de uma dependência de motor. O Cargo.toml do produto aponta para ../bevy, cujo manifesto declara Bevy 0.20.0-dev. Esse caminho resolve o checkout local, não o pacote estável publicado. O clone tem o remoto oficial github.com/bevyengine/bevy; portanto, “fork” é uma descrição imprecisa. A linha local main e o tag v0.20.0 divergem: desde o ancestral comum há 174 commits exclusivos da linha local e 45 exclusivos do tag. Esses números pertencem ao repositório Bevy, não ao histórico de sala_bolas.

O Bevy 0.20.0 foi publicado no crates.io em 8 de outubro de 2026 e tem anúncio e guia oficial de migração. Fontes primárias: [anúncio Bevy 0.20](https://bevy.org/news/bevy-0-20/) e [pacote Bevy 0.20.0](https://docs.rs/crate/bevy/0.20.0).

## 2. Direção recomendada

Trocar a dependência direta em Cargo.toml para o pacote oficial estável, com requisito semver 0.20.0, e resolver Cargo.lock para a versão publicada. O lockfile fornece a resolução reproduzível do projeto; a restrição do manifesto não precisa ser exata (=0.20.0) para impedir uma atualização silenciosa de minor, pois 0.20.0 aceita somente a linha 0.20.x.

Depois da troca, compilar o produto e reparar incompatibilidades que a saída real demonstrar. A inspeção encontrou importação direta de Bevy em src/main.rs; este é o primeiro alvo esperado de correção. Se os erros exigirem alterações fora desse arquivo, uma mudança de comportamento ou redesenho, interromper a execução e apresentar a diferença para novo planejamento.

Preservar o solver físico da bola, seus parâmetros e o passo de 240 Hz. Manter .cargo/config.toml, que usa ../bevy/target no SSD. Não copiar cache para /tmp, editar o clone ../bevy ou migrar os harnesses experimentais de Avian e Rapier nesta tarefa.

## 3. Alternativas profissionais

| Opção | Adequação ao pedido | Custo e motivo |
|---|---|---|
| Pacote oficial Bevy 0.20.0 do crates.io — recomendada | Usa a versão estável publicada, permite a resolução usual do Cargo e alinha a identidade de dependência com plugins publicados para Bevy 0.20. | A diferença de APIs entre o tag e o main deve ser resolvida no código do produto; o primeiro build pode recompilar o motor. |
| Tag oficial v0.20.0 via Git | Usa o mesmo código de release e permite apontar para uma revisão Git identificável. | Não há vantagem prática sobre o pacote publicado. Plugins que dependem das crates Bevy do registry podem resolver crates com outra origem e criar identidades duplicadas; unificar todas as crates exigiria patching adicional. |
| Manter ../bevy na linha main 0.20.0-dev | Preserva imediatamente o código que já compila com o checkout local. | Não satisfaz o pedido de usar a versão estável e mantém dependência de um clone externo cuja linha divergiu do tag. |

O Bevy oficial publica sob MIT OR Apache-2.0; a troca da origem não introduz outra licença. Não proponho substituir o motor por outra engine: o problema é escolher a distribuição estável do motor que o projeto já usa.

## 4. Plano de implementação, arquivo por arquivo

1. Cargo.toml — substituir bevy = { path = "../bevy" } por dependência de versão estável 0.20.0 do registry. Não alterar features sem evidência de que a resolução publicada exige isso.
2. Cargo.lock — deixar o Cargo resolver e gravar a árvore para a versão estável; não editar o lockfile manualmente.
3. src/main.rs — corrigir somente erros reproduzidos pela compilação após a troca. Preservar controles, estado de simulação, solver e parâmetros físicos. Se a correção exigir mudança de arquitetura ou atravessar outros módulos, voltar ao planejamento.
4. docs-mentor/contexto.json — atualizar a versão da ferramenta Bevy por mentor stack bevy --versao 0.20.0; não digitar campos gerados.
5. docs-mentor/contexto.md — regenerar com node mentor.mjs gerar; não editar a cópia gerada à mão.
6. docs-mentor/padroes-de-stack/bevy.md — registrar a origem estável do Bevy e substituir a instrução de revisão ligada ao fork por uma regra de atualização compatível com releases e plugins. Preservar as decisões atuais de FixedUpdate a 240 Hz, interpolação visual, ECS e autoridade do solver da bola.
7. docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md — registrar a decisão Strict: fonte crates.io, versões e lockfile, alternativas, consequências, plano de reversão e limites. O nome usa a data gerada pelo sistema.
8. docs-mentor/rascunhos/planejamentos/futebol-controle-focado/README.md — adicionar uma revisão datada informando que a migração estável é uma fatia separada, que as medições existentes do SPIKE foram feitas contra o checkout local e que qualquer retomada da decisão de integração requer revisão própria do SPIKE.
9. docs-mentor/skills/consistencia-do-projeto/SKILL.md — regenerar a habilidade derivada de ADRs pelo Mentor.
10. .agents/skills/consistencia-do-projeto/SKILL.md e .claude/skills/consistencia-do-projeto/SKILL.md — sincronizar as cópias geradas da habilidade.
11. .agents/skills/.mentor-skills.json e .claude/skills/.mentor-skills.json — sincronizar os manifestos de hash gerados.
12. docs-mentor/planos.json — manter o registro do plano e seu hash sincronizados pelo Mentor.
13. docs-mentor/rascunhos/planejamentos/futebol-controle-focado/2026-10-21--bevy-0-20-estavel.md e .json — atualizar este plano e seu contrato quando o escopo de artefatos gerados for detalhado.
14. docs-mentor/tarefas/abertas/TASK-CHORE-002.json e .md — registrar o plano aprovado, execução, gates e roteiro humano por meio do Mentor. Os arquivos derivados de fila e contexto são atualizados pelos comandos do Mentor, não manualmente.
15. telemetry/impacts_latest.csv, telemetry/latest_run.json e telemetry/session_history.jsonl — preservar os registros produzidos pela sessão de validação manual em commit separado, conforme pedido explícito do mantenedor; são saídas auxiliares e não substituem a confirmação visual.

## 5. Limites da tarefa

- Não tocar no solver da bola, perfis, aerodinâmica, colisão, valores físicos nem controles do futuro personagem.
- Não adicionar Avian, Rapier ou outra dependência ao produto.
- Não mudar .cargo/config.toml: o diretório de build continua no SSD em ../bevy/target.
- Não modificar o checkout irmão ../bevy.
- Não reescrever resultados anteriores de pesquisa como se tivessem sido produzidos depois da migração; manter essas páginas como fotografias históricas.
- Não alterar os manifestos, códigos ou logs do laboratório ignorado. Eles continuam evidência de testes contra 0.20.0-dev; não demonstram, por si, compatibilidade do produto com o release.
- TASK-SPIKE-001 permanece aberto e incompleto. Seu plano original se refere ao checkout local e sua validação interativa continua pendente. Antes de retomar ou usar seus resultados para escolher uma integração de produto, será necessário replanejar o SPIKE e obter seu próprio Portão 1.

## 6. Sequência de execução proposta

1. Após aprovação deste plano, liberar a única vaga de execução do Mentor pausando temporariamente TASK-SPIKE-001, preservando seu trabalho e registrando que a migração estável tem prioridade. Não marcar o SPIKE como concluído.
2. Puxar e iniciar TASK-CHORE-002 conforme o fluxo do Mentor.
3. Alterar o manifesto para o pacote estável e deixar Cargo atualizar o lockfile.
4. Usar o primeiro diagnóstico de compilação para reparar incompatibilidades localizadas em src/main.rs. Reavaliar o plano antes de sair do escopo descrito.
5. Atualizar padrão, contexto e ADR; regenerar as vistas do Mentor.
6. Rodar os gates automáticos declarados pelo projeto por node mentor.mjs task gates TASK-CHORE-002 e a consistência documental por node mentor.mjs verificar.
7. Preparar a validação visual interativa descrita abaixo. Não considerar logs ou números de simulação como substitutos do olhar do operador.
8. Apresentar o resultado e aguardar a autorização de finalização. Commit e push das mudanças desta tarefa continuam sendo portões separados; o backup anterior já está publicado.

## 7. Critérios de aceite e evidências esperadas

1. O manifesto do produto declara Bevy 0.20.0 estável e Cargo.lock resolve a crate oficial do registry nessa versão, sem resolução direta pelo caminho ../bevy. Evidência: cargo tree --locked -i bevy, cargo tree --locked -d e inspeção da origem e versão em Cargo.lock.
2. O projeto compila, passa lint, suíte de testes existente e build com os comandos declarados pelo projeto. Evidência: node mentor.mjs task gates TASK-CHORE-002, que grava cada execução.
3. A mudança preserva o comportamento do solver e os controles existentes; nenhuma alteração de solver ou calibração entra no diff. Evidência: revisão do diff, node mentor.mjs verificar e roteiro manual aprovado pelo operador.
4. O contexto e o padrão do Bevy indicam a origem/versionamento estáveis e conservam as decisões de física existentes; a ADR documenta alternativas e consequências. Evidência: node mentor.mjs verificar e leitura do padrão/ADR.
5. A validação manual confirma que a aplicação abre e continua utilizável na janela 3D:
   1. Execute cargo run no projeto e confirme que a sala e o HUD aparecem sem erro visual ou travamento.
   2. Pressione B ou 0 para alternar as bolas; confirme visualmente a mudança de bola, material e identificação no HUD.
   3. Pressione 1 para selecionar o lançamento padrão de futebol e Espaço para soltar a bola; observe na janela a queda, contato com o piso e quique/rolamento.
   4. Pressione R para reiniciar e repita a alternância para confirmar que a interação continua respondendo.

   Esta etapa depende da observação humana da janela, não de números copiados do terminal. O usuário registra se aprovou ou descreve o defeito observado.

## 8. Impacto, reversibilidade e riscos

**Alcance:** muda a origem e resolução da dependência central do motor, possivelmente APIs chamadas em src/main.rs, o lockfile e registros técnicos. O cache compilado continua no SSD no caminho configurado. O teste visual é necessário porque compilação não detecta diferenças de renderização, entrada ou execução.

**Reversibilidade:** alta. A versão anterior está salva no commit 90c37b3 enviado a origin/main. Restaurar manifest, lockfile, eventuais correções e documentação desse estado retorna ao checkout local; o clone irmão e os artefatos do SPIKE não precisam ser reescritos.

**Riscos mitigáveis:** APIs presentes apenas nos 174 commits exclusivos do main; alterações de comportamento visual entre o checkout e o release; resolução duplicada de crates Bevy vindas de fontes diferentes; recompilação que aumente temporariamente o cache. Mitigação: usar o pacote oficial, inspecionar a árvore de dependências, reparar apenas falhas comprovadas e validar visualmente no próprio SSD.

**Riscos residuais:** incompatibilidade específica da GPU/driver local pode impedir a inspeção visual mesmo com a compilação correta; nesse caso, registrar como bloqueio ambiental e não declarar a validação manual aprovada.

**Achados da varredura obrigatória:** neste escopo de planejamento não foi identificado requisito ausente ou contradito, dado pessoal exposto, gargalo de usuário ou gate declarado que não execute uma verificação. Nenhuma dependência nova será introduzida.

## 9. Mérito, proporcionalidade e avaliação

**Proporcionalidade:** foi pedido migrar para stable e corrigir o que quebrar. A proposta muda a origem da dependência central, permite apenas reparos demonstrados pelo compilador, atualiza lockfile, padrão, contexto e ADR por ser decisão estrutural. O escopo não altera solver ou gameplay, não adiciona dependências e preserva o cache no SSD.

**Estado da arte:** a comparação é entre formas oficiais de consumir o mesmo Bevy, não entre motores diferentes: publicação crates.io, tag oficial no Git e clone local de main. O pacote publicado atende ao caso e elimina dependência do clone externo; o código de engine não será construído pelo projeto.

**Custo de oportunidade:** não há uma engine alternativa a implementar nem semanas de desenvolvimento de física a substituir. O custo mensurável desta tarefa é o ciclo de compilação, correções localizadas e validação manual; não vou inventar uma estimativa em semanas poupadas sem um projeto de reimplementação para comparar.

**Complexidade:** planejamento alta por divergência de 219 commits únicos entre as pontas comparadas e pelo desconhecimento de diferenças de API/runtime; execução alta, dominante em validação discriminatória, pois os gates automáticos precisam de uma inspeção visual do app.

## 10. Decisões para o Portão 1

1. Recomendo migrar para o pacote oficial Bevy 0.20.0 do crates.io, mantendo semver 0.20.0 e lockfile versionado.
2. Recomendo pausar TASK-SPIKE-001 enquanto esta migração ocupa a única vaga de execução. Os artefatos e o estado inacabado ficam preservados; o SPIKE só retoma após planejamento próprio sobre o novo alvo estável.
3. Manter o cache de build em ../bevy/target no SSD e deixar o clone oficial local intacto.

### Replanejamento — mínimo de Rust exigido pelo Bevy

O manifesto publicado do [Bevy 0.20.0](https://docs.rs/crate/bevy/0.20.0/source/Cargo.toml) declara `rust-version = "1.97.1"`. O contexto e o padrão Rust do projeto registram `1.85`; o compilador instalado é `rustc 1.99.0`, que passou no gate de tipos. O build local, portanto, não comprova suporte ao mínimo declarado de 1.85.

**Recomendação:** declarar `rust-version = "1.97.1"` no `Cargo.toml` do produto, alinhar `docs-mentor/contexto.json` e `docs-mentor/padroes-de-stack/rust.md` a esse piso, resolver o `Cargo.lock` sob o MSRV e registrar a consequência na ADR. Usuários com Rust 1.85 precisarão atualizar o toolchain.

| Opção | Adequação | Custo e motivo |
|---|---|---|
| Declarar `rust-version = "1.97.1"` e alinhar contexto/padrão — recomendada | Explicita o mínimo já imposto pelo Bevy e orienta a resolução do lockfile sob esse piso. | Deixa de prometer suporte a Rust 1.85; dependências transitivas podem mudar ao resolver para o MSRV. |
| Deixar o piso implícito pela dependência Bevy | O Cargo ainda rejeita toolchains abaixo do mínimo do Bevy. | Mantém incorretos os registros do pacote e não declara o MSRV do projeto para a resolução do lockfile. |

**Escopo adicional por arquivo:** `Cargo.toml` declara o piso 1.97.1; `Cargo.lock` é resolvido novamente; `docs-mentor/contexto.json` e `docs-mentor/padroes-de-stack/rust.md` passam a indicar 1.97.1; `docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md` registra o MSRV e a perda do suporte declarado a 1.85; o README do épico informa essa compatibilidade. As vistas e cópias de skills do Mentor são regeneradas conforme o plano original.

**Critério adicional:** o mínimo Rust no manifesto, contexto e padrão é 1.97.1, alinhado ao manifesto do Bevy; `cargo metadata --locked` confirma a metadata e a compilação/gates rodam no Rust local 1.99.0. Não afirmaremos ter executado os gates no Rust 1.97.1.

**Impacto e risco:** projetos que ainda usam Rust 1.85 não compilarão com Bevy 0.20.0. A atualização é reversível junto com a dependência do Bevy; o ambiente atual já usa Rust 1.99.0.

**Decisão do novo Portão 1:** o mantenedor aprovou declarar Rust 1.97.1 como mínimo do produto e alinhar o contexto, o padrão Rust e a resolução do lockfile. A execução deste escopo adicional está autorizada; os gates ainda precisam ser executados e a validação visual continua pendente.

O Portão 1 original aprovou a migração Bevy e a pausa do SPIKE. O replanejamento aprovado adiciona o MSRV 1.97.1. Nenhuma finalização, commit ou publicação desta tarefa está autorizada por este registro.

### Replanejamento — limpeza de lint em tarefa separada

A bateria `node mentor.mjs task gates TASK-CHORE-002` passou em tipos, testes e build, mas falhou em lint (`cargo clippy -- -D warnings`). As seis ocorrências estavam em `src/physics/solver.rs` (três `too_many_arguments` e um `collapsible_if`) e `src/main.rs` (`manual_range_contains` e `unnecessary_map_or`). Esses arquivos não integravam o diff de migração quando o gate foi executado; são avisos preexistentes observados com Rust/Clippy 1.99.0.

O mantenedor decidiu manter a reversibilidade por tarefa: a limpeza será executada em `TASK-CHORE-003`, com plano, evidência e commit próprios. A mudança permitida é exclusivamente lint-only: três reescritas equivalentes e três expectativas Clippy estreitas para as assinaturas explícitas do solver. Nenhum algoritmo, fórmula, parâmetro, constante, controle ou saída da física deve mudar.

A `TASK-CHORE-002` continua exigindo os gates declarados verdes. Depois de concluir a tarefa separada e integrar o commit, os gates desta migração serão repetidos no estado integrado antes de seu fechamento. Assim, a migração não absorve o diff do solver, e a limpeza não deixa um gate obrigatório vermelho.

**Decisão do mantenedor:** aprovada a separação dos avisos em `TASK-CHORE-003`, com commit independente. A execução e o fechamento da tarefa atual ficam ordenados após esse trabalho e a repetição dos gates. Os demais limites, critérios e decisões do plano de migração permanecem válidos.

<!-- mentor:plano:fim -->

## Achado de execução — MSRV do Bevy 0.20.0

O manifesto publicado do Bevy 0.20.0 declara `rust-version = "1.97.1"` ([Cargo.toml do pacote](https://docs.rs/crate/bevy/0.20.0/source/Cargo.toml)). O contexto e o padrão Rust deste projeto registravam 1.85. O compilador instalado é Rust 1.99.0 e o gate de tipos passou, mas isso não comprova suporte ao mínimo documentado. O achado foi tratado no replanejamento aprovado: o pacote declara 1.97.1 e o contexto e padrão serão alinhados.


## Desfecho

- **Resultado:** o produto resolve Bevy 0.20.0 pelo registry oficial, sem dependência direta de `../bevy`. `Cargo.toml`, `Cargo.lock`, o contexto e os padrões declaram Rust 1.97.1; o metadata confirmou o piso do pacote Bevy e do produto. Os gates rodaram no Rust local 1.99.0; não foram executados no Rust mínimo 1.97.1.
- **Código do produto:** a migração compilou sem exigir adaptações em `src/main.rs` ou no solver. O commit `4fe6bd8` das pequenas correções Clippy é da TASK-CHORE-003, revisada e commitada separadamente, preservando a unidade de reversão solicitada.
- **Gates:** `cargo check`, `cargo clippy -- -D warnings`, `cargo test` (14 testes existentes) e `cargo build` passaram em 22/10/26 no HEAD `6bb153c`; saídas e comandos ficaram nos logs do Mentor sob `docs-mentor/.evidencias/logs/TASK-CHORE-002-*`.
- **TDD e mutação:** como o produto já compilava antes da tarefa, a dispensa do vermelho foi comprovada temporariamente: trocar `App::new()` por `App::not_available_for_mutation()` fez `cargo test` falhar com E0599; restaurei `src/main.rs` byte a byte e o gate passou no código restaurado. O Mentor registrou a prova de mutação.
- **Revisão e consistência:** a revisão da TASK-CHORE-002 foi registrada sem achados; `node mentor.mjs verificar` passou. A comparação separou o commit Clippy da migração e confirmou que solver, perfis, constantes físicas e controles não foram alterados pela migração.
- **Validação interativa:** o operador confirmou que sala/HUD, alternância com B ou 0, lançamento com 1 + Espaço, observação do contato/queda e reinício com R funcionam no estado integrado. A confirmação visual é a evidência de funcionamento; a telemetria não substitui essa inspeção.
- **Registros da execução:** `telemetry/impacts_latest.csv`, `telemetry/latest_run.json` e `telemetry/session_history.jsonl` foram guardados em commit próprio `6bb153c`, conforme pedido, como saída da sessão manual.
- **Ambiente e limitações:** o cache de build permaneceu em `../bevy/target` no SSD. A árvore não duplica crates Bevy entre fontes/versões; `cargo tree -d` ainda lista duplicações de algumas dependências transitivas não-Bevy. A revisão informou que `contexto.revisao_de_task.lint_json` não está declarado, então não houve uma camada mecânica adicional linha-a-linha; o gate Clippy do crate passou.
- **Varredura obrigatória:** não foram identificados riscos de segurança, dados pessoais expostos, problemas de desempenho com impacto de usuário, requisitos ausentes/contraditos ou gates declarados sem verificação.


```json mentor:memoria
{
  "resultado": "Bevy 0.20.0 estável foi migrado para o registry oficial com MSRV 1.97.1; gates automáticos e validação interativa passaram no estado integrado.",
  "aprendizados": [
    "O manifesto do Bevy 0.20.0 exige Rust 1.97.1; o toolchain local 1.99.0 valida a execução, mas não substitui teste no MSRV mínimo.",
    "O comando cargo test compila o binário e detecta chamadas de API inexistentes; a prova temporária App::not_available_for_mutation() falhou com E0599 e o arquivo foi restaurado sem diff.",
    "A limpeza dos seis avisos Clippy ficou em TASK-CHORE-003 e em commits próprios; os artefatos de telemetria da validação também foram preservados separadamente."
  ],
  "limites_conhecidos": [
    "Os gates foram executados em Rust 1.99.0, não no mínimo declarado 1.97.1.",
    "A revisão mecânica por linha não está configurada em contexto.revisao_de_task.lint_json; o gate Clippy do projeto passou.",
    "Os registros numéricos de telemetria não substituem a validação visual confirmada pelo operador."
  ]
}
```
