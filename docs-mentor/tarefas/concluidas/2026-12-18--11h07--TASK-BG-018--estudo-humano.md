# TASK-BG-018 · Reiniciar ou encerrar um globo no nucleo_nativo não trava os outros durante o join da thread

Origem: achado `RG-003-A05` (`docs-mentor/arquitetura/revisoes-gerais/RG-003.md`).

## Plano técnico

**Problema.** No `benchmark/nucleo_nativo/src/lib.rs`, `iniciar_slot` (o reinício de um globo), `encerrar_slot` e
`encerrar_todos` chamavam `Sessao::encerrar`, que faz `join` da thread do slot, com a trava global `SESSOES`
presa. A thread só confere `parar` entre blocos de 15 quadros × 16 subpassos; até lá, todo `nn_quadro_em_slot`
dos outros globos esperava. Efeito: engasgo no desenho ao apertar `R` com vários globos, fora do roteiro de 70 s.

**Mudança.** Reduzir a seção crítica: a sessão sai do vetor com a trava, e o `join` acontece depois.

- `encerrar_slot`: `let antiga = travar(&SESSOES)[slot].take();` e o `encerrar` fora. No código antigo, o
  `if let ... = travar(...)[slot].take()` mantinha o guarda vivo dentro do bloco (o temporário do `if let` vive até
  o fim do bloco `then`).
- `iniciar_slot`: `Option::replace` com a trava; a antiga é encerrada sem ela.
- `encerrar_todos`: tira todas com a trava; sem ela, liga `parar` em todas e só então espera cada uma (as threads
  param juntas, em vez de uma depois da outra).
- Teste `join_ao_encerrar_nao_segura_a_trava_global`.

## Decisoes tomadas

- **Seção crítica menor, não trava por slot nem thread destacada.** Trava por slot mudaria todas as funções da
  ABI para resolver só o `join`; destacar a thread deixaria sorteios inteiros calculando em segundo plano durante a
  medida.
- **Teste determinístico de concorrência.** O slot 8 recebe uma `Sessao` montada no teste, cuja thread só sai
  quando o teste manda por um canal. Outra thread executa a ação (encerrar, reiniciar ou encerrar todos); o teste
  espera o `parar` ligar (o `join` vem logo em seguida e fica preso) e tenta pegar a trava. Como outros testes do
  crate usam a mesma trava por instantes, basta conseguir uma vez em até 2 s. No código antigo, a trava fica presa
  o tempo todo até o teste liberar a thread.

## O que nao foi feito, e por que

- O próprio chamador de `nn_reiniciar_slot` continua esperando a thread antiga terminar o bloco corrente; só os
  outros globos deixam de esperar. Tornar o reinício assíncrono mudaria a API.
- A engine não foi medida antes e depois: o engasgo é fora do roteiro de 70 s e não aparece nas rodadas.

## Testes de descoberta

- Nenhuma borda nova; o teste confirmou os três caminhos do achado.

## Aprendizados

- Em `if let Some(x) = trava.lock()[i].take() { lento(x) }`, o guarda da trava vive até o fim do bloco, mesmo na
  edição 2024 (a mudança da 2024 só solta o temporário antes do `else`). Para soltar antes, a retirada vai num
  `let` próprio.

## Roteiro Sugerido de Validacao Manual (Usuario)

Opcional: na Godot ou na Unity com 7 globos, apertar `R` durante o sorteio; os globos não devem congelar por um
instante ao reiniciar.

## Desfecho e Validacao Real

**Comportamento observado.**

- Antes: o teste falhou em `encerrar_slot` ("a trava global ficou presa durante o join"), depois de 2 s.
- Mutação parcial: com só o `encerrar_slot` corrigido, o teste passou do primeiro caso e falhou no
  "reiniciar (iniciar_slot)". O teste discrimina cada caminho.
- Depois: os 6 testes do `nucleo_nativo` passam; repetido 8 vezes seguidas, sem falha (0,09 a 0,10 s).

**Armadilhas de ambiente.** Os testes do crate rodam em paralelo e compartilham `SESSOES`: o teste novo usa o
slot 8, que nenhum outro teste usa, e não depende de a trava estar livre num instante exato.

**Gates.** `tipos`, `lint` e `testes` APROVADOS pela `task gate` (111 + 6 + 183 testes, 0 falhas); o log do `lint`
mostra `Checking nucleo_nativo`. `determinismo` e `build` não rodados: núcleo e app não mudaram.
