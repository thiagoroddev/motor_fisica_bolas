# TASK-BG-014 · Servidor das medidas do benchmark não cai com URL malformada

Origem: achado `RG-003-A01` (`docs-mentor/arquitetura/revisoes-gerais/RG-003.md`).

## Plano técnico

**Problema.** `benchmark/servidor/servir.mjs` chamava `decodeURIComponent(new URL(req.url, ...).pathname)` dentro de
`arquivoPedido`, fora de qualquer `try`. Um pedido com escape `%` malformado (`/%E0%A4%A`, `/%`) lançava
`URIError`, e o processo do servidor saía com código 1. O servidor escuta em `0.0.0.0` sem autenticação, para o
celular: qualquer aparelho da rede, um link digitado errado ou um varredor de portas encerrava a bateria de medidas.
O `new URL` sobre `req.url` também lança com caminho como `//[` (host inválido), pelo mesmo caminho.

**Mudança por arquivo.**

- `[MODIFY] benchmark/servidor/servir.mjs`
  - nova `caminhoDoPedido(url)`: o único ponto que interpreta a URL (`new URL` + `decodeURIComponent`); lança com
    URL que não se interpreta;
  - o handler chama `caminhoDoPedido` dentro de `try` e responde `400 pedido malformado` quando ela lança;
  - `arquivoPedido` passa a receber o caminho já decodificado; a contenção em `web/` (`normalize` +
    `startsWith(WEB + sep)`) não muda;
  - as rotas JSON (`/disponivel.json`, `/medidas.json`) passam a comparar o caminho decodificado, o mesmo valor
    para esses nomes, que não têm escape.
- `[NEW] benchmark/servidor/servir.test.mjs`
  - sobe o `servir.mjs` de verdade, como processo, numa porta livre (o servidor não exporta o handler, e a forma de
    iniciar não mudou);
  - caso 1: `/` responde 200; `/%E0%A4%A`, `/%`, `/painel%2.json` e `//[` (este enviado cru por `node:http`, porque o
    `fetch` normalizaria) respondem 400; o processo continua vivo e `/` volta a responder 200;
  - caso 2: `/%2e%2e/registro.mjs` e `/%2e%2e%2fregistro.mjs` continuam com 404 (contenção em `web/`).

**Fora do escopo (opcionais da RG-003-A01):** `server.on('clientError')` e teto para `servidor/saida/recusadas/`.
Nenhum dos dois derruba o servidor hoje: o Node já responde 400 a pedido HTTP inválido sem `clientError`, e o
acúmulo de recusadas exige alguém mandando `POST /medida` fora do esquema repetidamente.

**Verificação.** `node --test benchmark/servidor/servir.test.mjs` vermelho no código antigo e verde com a correção;
`node --test benchmark/` inteiro verde; rotas reais conferidas com o servidor rodando.

## Decisoes tomadas

- **400 na fronteira, não rede de segurança global.** Um `process.on('uncaughtException')` ou `try` em volta do
  handler inteiro também evitaria a queda, mas engoliria qualquer outro erro de programação e deixaria o pedido sem
  resposta clara. Interpretar a URL num ponto só e responder 400 é o que servidores estáticos consolidados fazem
  (`send`/`serve-static` tratam `URIError` como 400).
- **O teste sobe o processo real.** Testar `arquivoPedido` isolado provaria a função, não que o servidor continua no
  ar, que é o defeito. Para isso o teste precisa do processo; exportar o handler mudaria a forma de iniciar o
  servidor, o que o pedido não pedia.

## O que nao foi feito, e por que

- `clientError` e teto de `saida/recusadas/`: opcionais do achado, sem risco de queda hoje (ver Plano técnico).
- Autenticação: o servidor continua aberto na rede de casa, por decisão já registrada no cabeçalho do arquivo
  ("Só para a rede de casa: sem autenticação"). A tarefa fecha a queda, não o acesso.
- Gate declarado para os testes JS: os gates do projeto (`contexto.json → gates`) são do Cargo e não rodam
  `node --test benchmark/`. Fica como limitação já anotada na RG-003; não ampliei o escopo.

## Testes de descoberta

- `//[` derruba o `new URL` antes mesmo do `decodeURIComponent`: o achado da RG-003 só falava do escape `%`. Virou
  caso do teste, enviado por `node:http` porque o `fetch` reescreve o caminho.

## Aprendizados

- Para provar "o processo não cai", o teste tem de olhar o processo: `processo.exitCode === null` depois dos pedidos
  ruins e um pedido bom em seguida. Só conferir o status do pedido ruim não basta, porque a queda aparece como erro
  de socket, não como status.
- Porta livre: abrir um `net.Server` na porta 0, ler a porta e fechar antes de subir o `servir.mjs`. Evita conflito
  com um servidor de medidas que esteja rodando na 8093.

## Roteiro Sugerido de Validacao Manual (Usuario)

Opcional (a validação automatizada cobre o caso):

1. `node benchmark/servidor/servir.mjs`
2. Em outro terminal: `curl -i 'http://127.0.0.1:8093/%E0%A4%A'` → `400 pedido malformado`.
3. `curl -I http://127.0.0.1:8093/` → `200`; o servidor continua no primeiro terminal, sem `URIError`.
4. Uma medida normal pelo celular ou pela página de links continua gravando como antes.

## Desfecho e Validacao Real

**Comportamento observado.**

- Antes da correção: `node --test benchmark/servidor/servir.test.mjs` falhou com `fetch failed` / `other side closed`
  no primeiro pedido malformado. O servidor morria, igual à prova da RG-003 (`URIError: URI malformed`).
- Mutação: com o `servir.mjs` do `HEAD` restaurado sobre o teste final, o caso 1 volta a falhar e o caso 2 passa.
  O teste discrimina a correção.
- Com a correção: os 2 casos passam; `node --test benchmark/` dá 15 de 15.
- Servidor rodando na porta 18932, pedidos reais: `/` 200 (html), `/painel.json` 200, `/disponivel.json` 200,
  `/medidas.json` 200, `/babylon/index.html` 200, `/nao-existe` 404, `/%` 400 (text/plain).

**Armadilhas de ambiente.** O `fetch` do Node normaliza o caminho (`//[` não chega cru); para pedidos crus, usar
`node:http`. A porta 8093 pode estar ocupada pelo servidor de medidas do mantenedor: o teste usa porta livre.

**Gates.** A mudança é só JS do laboratório do benchmark; nenhum dos gates declarados (Cargo: `tipos`, `lint`,
`testes`, `build`; `determinismo`) exercita `benchmark/servidor/`. A evidência é a dos critérios
(`node --test`), gravada por `task criterio`.
