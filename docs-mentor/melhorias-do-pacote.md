# Melhorias do pacote, vistas daqui

> Anotado por `mentor anotar --sobre pacote`. **Nao vira tarefa deste projeto.**
> Entra no relatorio de campo, e o trabalho acontece no repositorio do `mentor-agent`.

- **25/10/26 16:45** · task revisar quebra com ENOENT quando o diff tem caminho com acento: o git devolve o caminho citado com escapes octais (core.quotePath) e o script abre o literal. Contorno usado em 25/10/2026: GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.quotepath GIT_CONFIG_VALUE_0=false. Também: o escopo de task revisar inclui arquivos mudados por outras tarefas durante as pausas, embora o finalizar exclua esses períodos.

- **25/10/26 17:43** · verificar reprova o estudo humano concluído da TASK-SPIKE-001 por teto de texto (122.989 caracteres, 218% de 56.300). O arquivo acumula cinco planos preservados integralmente por exigência do núcleo (Preservação Integral do Plano Técnico, sem resumos); as duas regras conflitam em tarefas com vários replanejamentos. Não alterado: resumir o registro fechado violaria a preservação.

- **05/12/26 11:42** · task revisar --registrar falha com ENOENT quando o diff toca arquivo com caractere nao-ASCII no caminho (ex.: travessao em 'docs/DOC IMPLEMENTADO - SINTEZE/2 — ...'): o git devolve o caminho escapado entre aspas (core.quotepath=true padrao) e o script tenta abrir o texto escapado. Contorno usado em TASK-RF-046: GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.quotepath GIT_CONFIG_VALUE_0=false. Correcao sugerida: chamar git com -c core.quotepath=false (ou -z) nos comandos que listam caminhos.

- **06/12/26 17:34** · A vista docs-mentor/referencias.md monta links Markdown sem tratar espaco nem crase no caminho: um link cujo destino e `../docs/DOC IMPLEMENTADO - .../Catalogo (BALL_PROFILES).md`, com crase em volta de BALL_PROFILES, nao abre no GitHub e a crase quebra o codigo em linha. Usar destino entre <> e escapar crase. Visto na TASK-DOC-006.

- **06/12/26 17:34** · Roteiro de atualizacao (processos/inicializacao.md) manda node mentor.mjs instalar --forcar, mas num projeto ja instalado esse comando copia o .mentor sobre ele mesmo e falha (src and dest cannot be the same); o que funciona e npx mentor instalar --forcar. Visto na TASK-CHORE-007.

- **06/12/26 17:34** · finalizar conta arquivos de trabalho nao rastreados e alheios a tarefa (.blend do Blender) como escopo, e --artefatos-locais so aceita dados de laboratorio (.json, .csv...): para fechar uma tarefa so do mentor foi preciso stash e .git/info/exclude temporario. Visto na TASK-CHORE-007.

- **06/12/26 23:30** · 0.19.0: o verificar le link Markdown dentro de codigo em linha (inclusive com crase dupla) e acusa 'espaco fora de <>' num exemplo citado em texto. Codigo em linha e bloco de codigo deveriam ficar fora do exame de links. Contornado reescrevendo a anotacao de 06/12 sem a sintaxe de link Markdown.

- **06/12/26 23:30** · 0.19.0: o instalar --forcar sem tarefa ativa recomenda abrir tarefa CHORE com puxar/iniciar/finalizar para atualizar a versao, mas o nucleo §5 poe dependencia de desenvolvimento no Light. A atualizacao do pacote deveria ser Light por padrao (instalar, gerar, verificar, commit chore(light)); a tarefa Standard custou 11 min e 4 recusas do finalizar na 0.18.0.

- **20/12/26 18:28** · 0.19.2: o gate de testes procura \b0 tests\b na saida do cargo test e recusa a execucao inteira quando um crate tem doc-tests vazios ('running 0 tests'), mesmo com centenas de testes passando (TASK-REF-002, TASK-SPIKE-019). Contorno usado: doctest = false no crate. Falso negativo em qualquer workspace Rust com mais de um binario de teste; ler o resumo agregado em vez de qualquer linha.

- **20/12/26 18:28** · 0.19.2: finalizar com worktree_por_tarefa remove o worktree e apaga junto tudo o que e ignorado pelo git (exportacoes de engine, Intermediate/, Library/, DerivedDataCache, executaveis), sem aviso (TASK-SPIKE-028). Contorno: mover os artefatos para a pasta principal antes. O finalizar deveria listar os ignorados pesados e pedir confirmacao ou --descartar-ignorados.

- **20/12/26 18:28** · 0.19.2: com fechar_inclui_push=false o finalizar deixa worktree e ramo 'ate o envio', mas nenhum comando os remove depois do push; foi preciso git worktree remove e git branch -d a mao, conferindo merge-base --is-ancestor (TASK-SPIKE-028, TASK-DOC-012). Falta um 'task limpar <ID>' ou a limpeza no proprio fluxo de envio.

- **20/12/26 18:28** · 0.19.2: task nova so roda na pasta principal e task iniciar recusa a arvore de integracao; o caminho exige commit da reserva na main antes do git worktree add, e nenhuma mensagem diz isso de uma vez (TASK-DOC-012). A recusa do iniciar poderia dar o comando completo: commit da reserva, worktree add e iniciar la.

- **20/12/26 18:28** · 0.19.2: quando o registro da revisao (task revisar --registrar) e recusado por formato, o finalizar fecha a tarefa so com aviso, e depois de fechada a revisao nao se registra mais (TASK-RF-056). O finalizar deveria barrar enquanto a revisao feita nao estiver registrada, ou permitir registrar depois.
