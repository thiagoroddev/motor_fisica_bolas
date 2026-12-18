# TASK-BG-015 · digest_ok do benchmark confere a build de cada engine contra os casos do núcleo atual

Origem: achado `RG-003-A02` (`docs-mentor/arquitetura/revisoes-gerais/RG-003.md`).

## Plano técnico

**Problema.** O `digest_ok` do `benchmark/resultados/indice.json` compara `digest` com `digest_esperado`, e os dois
vêm da build da própria engine: o Babylon lê `referencia_esperado` do `fisica_web.wasm`, a Godot e a Unity de
`nn_referencia_esperado` do `nucleo_nativo` que compilaram, o Bevy de `referencia::CASOS`. Nada confere o
`digest_esperado` contra o núcleo atual. Uma engine com build antiga (o `preparar.mjs` do Babylon copia o wasm do
E2 sem recompilar) mede outra física e grava `digest_ok: true`. Hoje está coerente: as 65 rodadas gravadas usam a
semente k+1 e o `digest_esperado` do caso k no globo k.

**Decisões propostas.**

- **Recusar, não marcar.** Rodada de build desatualizada não mede a mesma física; não entra no índice. Fica em
  `benchmark/servidor/saida/recusadas/` com o erro, como as outras recusas, e o `registro.mjs gravar` sai com 1.
- **Babylon: conferir e parar, não recompilar sempre.** O `preparar.mjs` do Babylon não compila nada hoje;
  recompilar o wasm do E2 a cada empacotamento gastaria ~1 min sem necessidade. Ele confere e, se divergir,
  para com o comando de recompilar.
- **Fonte para o JS: arquivo gerado e preso por teste** (golden file), em vez de ler o `referencia.rs` por
  expressão regular (frágil) ou compilar o núcleo a cada gravação (lento, exige Rust no caminho do celular).

**Mudança por arquivo.**

- `[NEW, gerado] benchmark/contrato/referencia.json`: `{ "_gerado_por", "casos": [{ "indice", "nome", "semente",
  "digest" }] }`, digest em 16 dígitos hex minúsculos, como no registro.
- `[NEW] benchmark/nucleo_nativo/examples/referencia_json.rs`: imprime o JSON de `referencia::CASOS`.
  Uso: `cargo run -q -p nucleo_nativo --example referencia_json > benchmark/contrato/referencia.json`.
- `[MODIFY] benchmark/nucleo_nativo/src/lib.rs`: o texto do JSON sai de uma função pública (usada pelo exemplo e
  pelo teste); teste `referencia_json_igual_aos_casos_do_nucleo` compara com `include_str!` do arquivo e falha com
  o comando de regenerar. Roda no gate `testes` (`cargo test --workspace`; o `nucleo_nativo` é membro).
- `[MODIFY] benchmark/registro.mjs`:
  - lê `contrato/referencia.json`;
  - `validar`: para cada globo k, recusa se não há caso k, se `semente` difere do caso k, ou se `digest_esperado`
    (quando não é null) difere do caso k, com a mensagem "build desatualizada: recompile a engine";
  - `resumo`: `digest_ok` compara `digest` com o digest do caso k do núcleo, não com o que a engine declarou.
- `[MODIFY] benchmark/registro.test.mjs`: casos novos com uma rodada gravada adulterada (digest_esperado trocado;
  semente trocada) recusada e nomeando o globo; as rodadas gravadas continuam passando no teste existente.
- `[MODIFY] benchmark/engines/babylon/preparar.mjs`: depois de copiar o `fisica_web.wasm`, instancia o módulo no
  Node, compara `referencia_quantos`, `referencia_semente` e `referencia_esperado` com o `referencia.json` e, se
  divergir, para com `node .mentor-saidas/spikes/e2-plataforma-web/codigo/construir.mjs`.

**Fora do escopo.** A tela de cada engine continua mostrando o digest contra a própria build; só a gravação é
recusada. A Godot e a Unity já recompilam o `nucleo_nativo` no `preparar.mjs`; não ganham conferência própria
além da do registro.

**Verificação.** `node --test benchmark/` (casos novos vermelhos antes, verdes depois); gates `tipos`, `lint` e
`testes` (teste do JSON); `node benchmark/registro.mjs indice` sem mudar o índice; `preparar.mjs` do Babylon com o
wasm atual (segue) e contra um `referencia.json` alterado numa cópia (para).

## Decisoes tomadas

- **Recusar, não marcar** (aprovado no plano): `validar` acrescenta um erro por globo fora da referência, e o
  servidor já trata qualquer erro do `validar` como 422 com a rodada guardada em `servidor/saida/recusadas/`.
- **Ordem das checagens por globo:** primeiro a semente, depois o `digest_esperado`. Com a semente errada o
  digest também difere; um erro só, o da causa, é mais útil que dois.
- **`digest_esperado` null não é recusado por esta regra:** o null já precisa de motivo em `ausentes`, e o
  `digest_ok` do índice sai falso para ele.
- **`digest_ok` do índice compara o `digest` com o caso do núcleo**, não com o `digest_esperado` declarado. Vale
  também para arquivo posto em `resultados/` sem passar pelo `validar`.
- **O texto do JSON sai de uma função do `nucleo_nativo`** (`referencia_json`), usada pelo exemplo que gera o
  arquivo e pelo teste que o confere: o gerador e a conferência não podem divergir entre si.
- **No Babylon, a conferência roda antes de apagar a saída:** um wasm desatualizado para o script sem destruir o
  empacotamento anterior.

## O que nao foi feito, e por que

- A tela de cada engine continua mostrando o digest contra a própria build; só a gravação é recusada (fora do
  escopo aprovado).
- A Godot e a Unity não ganharam conferência no `preparar.mjs`: elas recompilam o `nucleo_nativo` a cada
  empacotamento, e o registro pega qualquer resto.
- O clippy do gate (`cargo clippy --workspace`) não confere exemplos; o `examples/referencia_json.rs` tem três
  linhas e compila no `cargo run` que gera o arquivo.

## Testes de descoberta

- O teste do índice precisou de uma rodada que "concorda consigo mesma" (`digest` igual ao `digest_esperado`, os
  dois fora do núcleo): é exatamente o caso de build antiga que o `digest_ok` antigo aprovava.

## Aprendizados

- **Consequência para as engines:** a Godot, o Babylon e a Unity aceitam `--semente` e `--reproduzir` para o
  globo 1 (`cena_semente` na Godot, `cenaSementeStr` no Babylon, `SementeSlot` na Unity). Uma medida feita assim
  antes era gravada com `digest_ok: false`; agora é recusada na gravação, porque o globo 1 não roda o caso 0. Para
  o comparativo é o certo (o benchmark mede a carga de referência), mas quem medir nesses modos vai ver a recusa.
- Quando a física do núcleo mudar: `referencia.rs` muda (o teste `digests_dos_sorteios_de_referencia` obriga), o
  teste do `nucleo_nativo` pede `cargo run -q -p nucleo_nativo --example referencia_json >
  benchmark/contrato/referencia.json`, e o `preparar.mjs` do Babylon pede para recompilar o wasm do E2.

## Roteiro Sugerido de Validacao Manual (Usuario)

Opcional (a validação automatizada cobre os critérios):

1. `node benchmark/servidor/servir.mjs` e uma medida normal de qualquer engine: grava como antes.
2. `node benchmark/engines/babylon/preparar.mjs`: empacota como antes.
3. Para ver a recusa: copie uma rodada gravada, troque um `digest_esperado` e rode
   `node benchmark/registro.mjs validar <copia.json>` → `RECUSADA ... build desatualizada`.

## Desfecho e Validacao Real

**Comportamento observado.**

- Antes da mudança no `registro.mjs`, os dois testes novos falharam (a rodada adulterada passava no `validar`, e
  o índice dava `digest_ok: true` para a build que concorda consigo mesma). Depois: `node --test benchmark/` 17 de
  17.
- As 65 rodadas gravadas passam no `validar` novo, e `node benchmark/registro.mjs indice` regenerou o índice sem
  diferença nenhuma (177 rodadas, contando as legadas).
- `referencia.json` gerado pelo exemplo; `cargo test -p nucleo_nativo referencia_json` passa, e falha com o
  comando de regenerar quando um dígito do arquivo é trocado (mutação, desfeita).
- `preparar.mjs` do Babylon: com o wasm atual empacota normalmente (612 arquivos); com o `referencia.json`
  alterado, para com código 1, mostra as duas listas de digests e o comando de recompilar, e o
  `fisica_web.wasm` já empacotado fica intacto (mesmo horário antes e depois).

**Armadilhas de ambiente.** O `lint` do gate levou 0,6 s pelo cache; conferido à parte que o clippy reexaminou o
`nucleo_nativo` (`Checking nucleo_nativo`) e ficou limpo. O primeiro `preparar.mjs` reescreve
`benchmark/servidor/web/babylon/` e `src/_e2/`, ambos fora do git.

**Gates.** `tipos`, `lint` e `testes` APROVADOS pela `task gate` (296 + 3 testes, 0 falhas). `determinismo` e
`build` não rodados: o núcleo e o app não mudaram, e a mudança em Rust é um teste e um exemplo no
`nucleo_nativo`, cobertos por `tipos` e `testes`.
