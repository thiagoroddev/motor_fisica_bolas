# TASK-BG-016 · ABI do nucleo_nativo devolve 0 em vez de abortar a engine com índice de referência fora do intervalo

Origem: achado `RG-003-A03` (`docs-mentor/arquitetura/revisoes-gerais/RG-003.md`).

## Plano técnico

**Problema.** `nn_referencia_semente`, `nn_referencia_esperado` e `nn_digest_referencia` indexavam
`CASOS[i as usize]` sem conferir o limite. Pânico dentro de `extern "C"` não desenrola: o processo aborta
(`SIGABRT`). Na Unity ou na Godot, a engine fecha sem mensagem. Os chamadores atuais passam índices válidos, mas
`FisicaNativa.RodarDigestReferencia` (Unity) e `Fisica.digest_esperado` (Godot, que converte `i64` negativo com
`as u32`) não protegem. `iniciar_sessao` também usava `.expect("thread da física")`, que abortaria se o sistema
recusasse a thread.

**Mudança por arquivo.**

- `[MODIFY] benchmark/nucleo_nativo/src/lib.rs`
  - `caso(i)`: `CASOS.get(i)`; as três funções devolvem 0 com `None`, a mesma convenção das funções de slot;
  - `iniciar_sessao` devolve `Option<Sessao>` (`.spawn(...).ok()?`); `iniciar_slot` devolve 0 bolas e não mexe no
    slot quando é `None`;
  - teste `referencia_fora_do_intervalo_devolve_zero`: índices `n`, `n + 1` e `u32::MAX` dão 0 nas três funções;
    os índices válidos dão a semente e o digest do caso.
- `[MODIFY] benchmark/nucleo_nativo/include/nucleo_nativo.h`: o comentário das funções de referência diz que
  devolvem 0 fora do intervalo; `nn_iniciar` e `nn_iniciar_slot` dizem que devolvem 0 quando a sessão não começa.

**Alternativa descartada.** `catch_unwind` em cada função C: não funciona com `panic = "abort"`, que é o perfil
de release do `benchmark/construir.mjs` (o binário que as engines usam), e espalharia boilerplate em ~25 funções.

## Decisoes tomadas

- **0 como sentinela**, igual às funções de slot. Nenhum caso tem semente 0, e um digest de 64 bits igual a 0 não
  ocorre na prática; o cabeçalho registra isso para um caso futuro.
- **Falha de spawn não troca a sessão:** `iniciar_slot` retorna antes de tocar no slot, então a sessão antiga, se
  havia, continua. É o comportamento menos surpreendente para a engine, que recebe 0 bolas e não desenha.

## O que nao foi feito, e por que

- Sem teste para a falha de criação de thread: não se provoca de forma determinística. Conferido por leitura: o
  único caminho é `.ok()?` → `None` → `return 0` antes de travar `SESSOES`.
- A04 (cabeçalho dizendo 10 slots, `MAX_SLOTS = 7`) e A05 (`join` com a trava global) são outros achados; não
  entraram.
- A extensão da Godot (fora do workspace) não foi recompilada: a API em Rust que ela usa não mudou de assinatura.

## Testes de descoberta

- Nenhuma borda nova: o teste confirmou o caso do achado.

## Aprendizados

- O vermelho deste teste não é uma falha de asserção: o processo de teste inteiro morre com
  `thread caused non-unwinding panic. aborting.` e `SIGABRT`. É exatamente o que a engine sofreria, e é por isso
  que um teste de pânico com `#[should_panic]` não serviria aqui.

## Roteiro Sugerido de Validacao Manual (Usuario)

Nada a validar na tela: as engines não mudam de comportamento com índices válidos, que são os únicos que elas
passam hoje. Se quiser conferir a ABI de ponta a ponta: `cargo run --release -p nucleo_nativo --example conferir`.

## Desfecho e Validacao Real

**Comportamento observado.**

- Antes: `cargo test -p nucleo_nativo referencia_fora` abortou o processo de teste (`thread caused non-unwinding
  panic. aborting.`, `signal: 6, SIGABRT`) na primeira chamada com índice fora.
- Depois: os 4 testes do `nucleo_nativo` passam; o teste novo cobre os três índices fora e os dez válidos.

**Armadilhas de ambiente.** Os gates `tipos` e `lint` levaram menos de 1 s pelo cache; conferido no log do `lint`
que o clippy reexaminou o `nucleo_nativo` (`Checking nucleo_nativo`).

**Gates.** `tipos`, `lint` e `testes` APROVADOS pela `task gate` (111 + 4 + 183 testes, 0 falhas). `determinismo`
e `build` não rodados: o núcleo e o app não mudaram.
