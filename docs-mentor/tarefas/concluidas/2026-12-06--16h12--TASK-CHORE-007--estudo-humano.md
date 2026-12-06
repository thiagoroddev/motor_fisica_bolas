# TASK-CHORE-007 · Atualizar mentor-agent para v0.18.0

## Plano aprovado (Portao 1)

Pedido original: "preciso que atualize o mentor agente para a v 18".

Estado de partida: projeto em mentor-agent v0.17.0 (`package.json`, `.mentor/manifesto.json`,
`docs-mentor/contexto.json`), tag `v0.18.0` publicada em 02/12/2026 (commit `678aed7`). Diff da
tag contra o `.mentor/` local: 8 arquivos, todos da propria versao, nenhum patch local em risco.

O que a v0.18.0 traz (CHANGELOG do pacote, so correcoes de campo):
- mencao negada ("sem persistencia") deixa de classificar a tarefa para validacao manual;
- dossie mostra a evidencia do criterio "nao se aplica" com comando gravado;
- `meio_de_validacao.casos` invalido vira impedimento nomeando o campo;
- planilhas (`.xlsx`, `.xls`, `.csv`, `.ods`) saem da trava de working tree do pre-push;
- finalizar e revisao medem a tarefa desde o merge-base com o ramo principal;
- nucleo: sugestao de validacao manual em prototipo pede o comando com `--prefix` do worktree.

Passos:
1. Ramo `chore/atualizar-mentor-v0.18.0` a partir do HEAD atual (igual a `main`).
2. Tarefa CHORE criada, puxada e iniciada; plano registrado.
3. `npm i -D github:thiagoroddev/mentor-agent#v0.18.0` e `instalar --forcar` (sobrescreve os 8
   arquivos de `.mentor/`, regenera o bloco do nucleo no `AGENTS.md`).
4. Conferir com `diff -rq` contra clone da tag, `node mentor.mjs verificar` e `doctor`. Gates do
   produto (cargo) nao se aplicam: nenhum codigo do produto muda (§2, melhoria do mentor).
5. Desfecho na narrativa e parada antes do Portao 2: sem finalizar, commit ou push.

Arquivos que mudam:
- `package.json` - devDependency mentor-agent de `#v0.17.0` para `#v0.18.0`
- `package-lock.json` - resolucao para o commit da tag v0.18.0
- `.mentor/nucleo.md` - linha da sugestao de validacao manual em prototipo
- `.mentor/manifesto.json` - versao 0.18.0 e hashes
- `.mentor/scripts/cmd-auditar.ts`, `cmd-hooks.ts`, `cmd-revisar.ts`, `cmd-tarefa.ts`,
  `cobertura-incremental.ts`, `sensivel.ts` - correcoes da 0.18.0
- `AGENTS.md` - bloco do nucleo regenerado
- `docs-mentor/contexto.json` - `versao_do_pacote` 0.18.0 e contagens geradas
- `docs-mentor/tarefas/backlog.md` - vista regenerada

Criterios de aceite: `.mentor/` identico ao da tag v0.18.0 com manifesto em 0.18.0; `verificar` e
`doctor` sem erro novo depois da troca.

Proporcionalidade: pediram atualizar o mentor para a v0.18; proponho so a tarefa CHORE que o
roteiro do pacote exige, sem artefato novo alem do registro.

Riscos: patch local perdido pelo `--forcar` (mitigado pelo diff previo); `npm i` mexer em outras
dependencias do lock (conferido: so o mentor-agent e o campo `name`).

## Decisoes tomadas
- `instalar --forcar` rodado por `npx mentor` (binario em `node_modules`), nao pelo `mentor.mjs`
  da raiz: o da raiz copia do proprio `.mentor/` e falha com "src and dest cannot be the same".
- Mudancas nao commitadas de `telemetry/`, `assets/data/biomecanica_arsenal.json` e os `.blend`
  nao rastreados ficam fora desta tarefa.

## O que nao foi feito, e por que
Finalizacao, commit e push: aguardam o Portao 2 e o Portao 3.

## Testes de descoberta
Nenhuma.

## Aprendizados
- O roteiro de `processos/inicializacao.md` diz `node mentor.mjs instalar --forcar`, mas num
  projeto ja instalado esse comando falha; o certo e `npx mentor instalar --forcar`. Vale levar
  ao repositorio do pacote como relatorio de campo.
- O `npm i` reescreveu `name` no `package-lock.json` de `sala_bolas` para `motor_fisica_bolas`
  (npm usa o nome da pasta quando o `package.json` nao declara `name`). Inofensivo.

## Roteiro Sugerido de Validacao Manual (Usuario)
Mudanca so do mentor, nada no app. Para conferir: `node mentor.mjs doctor` deve rodar sem erro, e
`head -3 .mentor/manifesto.json` deve mostrar `"versao": "0.18.0"`.

## Desfecho e Validacao Real
- `npm i -D github:thiagoroddev/mentor-agent#v0.18.0`: 1 pacote, 0 vulnerabilidades; lock aponta
  para `678aed716c1f591c8fbcc8811ba9bd0ee3dde692`.
- `npx mentor instalar --forcar`: avisou troca de lei em `.mentor/nucleo.md` (+1 -1), lida e
  conferida (so a linha do `--prefix`); nucleo atualizado no `AGENTS.md`.
- `diff -rq` do `.mentor/` e do `mentor.mjs` contra o clone da tag v0.18.0: nenhuma diferenca.
- `node mentor.mjs gerar`: vistas regeneradas.
- `node mentor.mjs verificar`: APROVADO nas cinco familias (marcadores, tetos, integridade
  referencial, carregamento, ADRs).
- `node mentor.mjs doctor`: sem erro; avisa a validacao manual pendente desta propria tarefa
  (mudanca so do mentor, §2, a dispensar com motivo na finalizacao) e mantem o aviso anterior de saida de laboratorio
  rastreada em `.mentor-saidas/spikes/futebol-controle-focado/saida/**`, fora do escopo.
- Gates do produto: nao se aplicam (nenhum arquivo em `crates/` ou `src/` mudou).
