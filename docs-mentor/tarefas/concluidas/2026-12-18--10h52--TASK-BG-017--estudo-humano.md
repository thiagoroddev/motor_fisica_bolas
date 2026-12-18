# TASK-BG-017 · ABI do nucleo_nativo aceita os 10 slots que o contrato, o cabeçalho e a Unity prometem

Origem: achado `RG-003-A04` (`docs-mentor/arquitetura/revisoes-gerais/RG-003.md`).

## Plano técnico

**Problema.** O cabeçalho C dizia "slots 0..9", `nn_encerrar_todos` dizia "até 10 globos" e a Unity
(`FisicaNativa.cs`) aceita `slot < 10`, mas `MAX_SLOTS = 7`: os slots 7 a 9 devolviam 0 em silêncio. O cabeçalho
e a doc do módulo também abriam com "Uma sessão por processo", anterior aos slots.

**Levantamento antes de decidir.**

| Onde | Máximo |
|---|---|
| `benchmark/contrato/painel.json` (`globos`) | 1..10 (contrato v2: o teste de globos da Mínima soma até o FPS cair abaixo de 30) |
| `benchmark/esquema/registro.schema.json` (`carga.globos`) | 10 |
| Cabeçalho C e Unity (`FisicaNativa.cs`, 10 buffers) | 10 |
| `nucleo_nativo` (`MAX_SLOTS`) | 7 |
| Bevy (`multi_globo::MAX_GLOBOS`), Godot, Babylon, Unity (`MaxGlobos`) | 7 |
| Rodadas medidas | até 7 |

**Decisão.** Subir `MAX_SLOTS` para 10, alinhando a ABI ao contrato, em vez de baixar o contrato para 7. O
mantenedor decidiu (14/12, TASK-RF-060) que o benchmark não fica preso ao que cabe no estúdio: hoje são 7 globos
no estúdio, e passar disso é a TASK-RF-061. Baixar para 7 obrigaria a mexer no contrato, no esquema, nos testes
do registro e a reexportar a Unity, para depois subir de novo.

**Mudança por arquivo.**

- `[MODIFY] benchmark/nucleo_nativo/src/lib.rs`: `MAX_SLOTS = 10` com doc que aponta o contrato; doc do módulo
  "uma sessão por slot"; `nn_encerrar_todos` sem o "até 10"; teste `slots_vao_de_0_a_9`.
- `[MODIFY] benchmark/nucleo_nativo/include/nucleo_nativo.h`: abertura descreve uma sessão por slot (0..9), as
  funções sem `_slot` no slot 0 e uma thread por slot.
- `[MODIFY] benchmark/engines/godot/extensao/src/lib.rs`: só o comentário da classe `Fisica`.

## Decisoes tomadas

- **10, não 7** (acima). As engines continuam parando em 7; nada muda no que elas fazem hoje.
- **O teste olha só o retorno de `nn_iniciar_slot`:** os testes do crate rodam em paralelo e compartilham o vetor
  global de sessões; o teste antigo chama `encerrar_todos` no fim. Conferir métricas do slot 9 depois de iniciá-lo
  seria frágil.

## O que nao foi feito, e por que

- Contrato, esquema e engines não mudam: já dizem 10 ou param em 7 por decisão própria.
- A Unity não foi reexportada: o código C# não mudou.
- A05 (o `join` com a trava global ao reiniciar) é outro achado.

## Testes de descoberta

- Nenhuma.

## Aprendizados

- Os três lugares que falavam em 10 (cabeçalho, `nn_encerrar_todos`, Unity) vinham do contrato v2 (TASK-SPIKE-019);
  o `MAX_SLOTS = 7` veio depois, com a carga de 1 a 7 globos (TASK-SPIKE-021). A constante é que ficou para trás.

## Roteiro Sugerido de Validacao Manual (Usuario)

Nada muda na tela: as engines param em 7 globos. Não há o que validar manualmente.

## Desfecho e Validacao Real

**Comportamento observado.**

- Antes: `cargo test -p nucleo_nativo slots_vao` falhou (`MAX_SLOTS` 7, esperado 10; o slot 9 devolvia 0).
- Depois: os 5 testes do `nucleo_nativo` passam; o slot 9 começa o sorteio com 60 bolas e o 10 devolve 0.
- Comentários conferidos por leitura: cabeçalho (0..9), `MAX_SLOTS` (10), `painel.json` (`globos.max` 10) e
  `FisicaNativa.cs` (`slot < 10`, 10 buffers) dizem a mesma coisa.

**Armadilhas de ambiente.** `tipos` e `lint` em menos de 1 s pelo cache; o log do `lint` mostra
`Checking nucleo_nativo`.

**Gates.** `tipos`, `lint` e `testes` APROVADOS pela `task gate` (111 + 5 + 183 testes, 0 falhas). `determinismo`
e `build` não rodados: núcleo e app não mudaram. A extensão da Godot (fora do workspace) só mudou um comentário.
