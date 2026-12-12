# TASK-SPIKE-004 · F1 do E2: física do núcleo num Web Worker, autoteste de determinismo por navegador e razão custo/tempo no notebook e no celular

Plano de referencia: `docs-mentor/rascunhos/planejamentos/2026-12-12--e2-teste-da-plataforma-web.md` (épico TASK-SPIKE-003, aprovado no Portão 1 em 12/12/2026). Abaixo, copiados na íntegra: os contratos comuns do épico, o detalhe da F1 e a Revisão 1. A Revisão 1 vale sobre o texto anterior: o "notebook" é o desktop (i5-10400F, RX 6600), o celular (Galaxy M35) é só informativo e o Safari sai.

<!-- mentor:plano:inicio -->

## Contratos comuns do épico

- **O núcleo e o app não mudam.** Todo o código do E2 vive em `.mentor-saidas/spikes/e2-plataforma-web/codigo/**`; os relatórios ficam em `docs-mentor/rascunhos/analises/relatorios/`. A conferência é `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock`, que fica vazio ao fim de cada fatia.
- **Quadro de estado v1** (`f64`, little-endian, layout fixo):
  - `[0]` tempo simulado
  - `[1]` código do `EstadoSorteio`
  - `[2..=6]` ângulo da roda, ângulo do agitador, ângulo da catraca, abertura da gaveta, deslocamento do pino
  - `[7]` quantidade de sorteadas
  - `[8..=13]` números sorteados (0 = vazio)
  - `[14..]` 60 × (`px, py, pz, qx, qy, qz, qw`), em metros e no sistema do núcleo
  
  A F1 congela o layout; as fatias seguintes só leem.
- **Roteiro de medida:** a semente 1, sem clima, do soltar das bolas até a 6ª captura, com as três câmeras, rodado 3 vezes em cada aparelho.
- **Medidas** (iguais para todo candidato):
  - download comprimido (brotli), separado em código e assets;
  - tempo até o primeiro quadro (rede local e 4G simulado no DevTools);
  - FPS médio, 1% low e pior quadro em cada câmera;
  - razão `r` da física;
  - memória do aparelho;
  - WebGPU e o recuo para WebGL2.
- **Aparelhos:** o notebook do mantenedor e um celular intermediário (seção 11, item 2), servidos pela rede local. O roteiro de 70 s roda 3 vezes seguidas para pegar o aquecimento do aparelho.
- **Limite de tempo por candidato** (seção 11, item 4): o mesmo para os três. O que não fica pronto no prazo entra na tabela como "não alcançado", e não ganha prazo a mais.

## Detalhe da F1

**Laboratório.** O `.gitignore` e o `contexto.json` ganham a entrada nova, ao lado da que já existe:
- `.gitignore`: `/.mentor-saidas/spikes/e2-plataforma-web/saida/`;
- `contexto.json`, em `laboratorio.caminhos`: `.mentor-saidas/spikes/e2-plataforma-web/codigo/**`;
- `contexto.json`, em `laboratorio.saidas`: `.mentor-saidas/spikes/e2-plataforma-web/saida/**`.

**Arquivos** (todos novos e todos no laboratório):

- **`codigo/fisica_web/Cargo.toml`:** um `cdylib` fora do workspace (`[workspace]` vazio); dependência só de `nucleo_bolas = { path = "../../../../../crates/nucleo_bolas" }`; perfil `release` com `opt-level = 3` e `lto = true`; build com `--target-dir` no `target/` da raiz (ADR-007).
- **`codigo/fisica_web/src/lib.rs`:** exportações C no padrão de `crates/determinismo/src/lib.rs`:
  - `criar(semente: u64)` monta um `Globe` com `novo_sorteio(config, true)`;
  - `avancar(subpassos: u32) -> u32` devolve 1 quando o ciclo conclui;
  - `quadro_ptr() -> *const f64` e `quadro_len() -> u32` (o quadro v1 é escrito ao fim de `avancar`);
  - `referencia_quantos()` e `referencia_calcular(i) -> u64`, para o autoteste.
  
  Um único globo por instância. Sem `std::time` e sem alocação por chamada.
- **`codigo/web/fisica.worker.js`:**
  - carrega o `.wasm` e calcula em blocos de 240 subpassos (0,25 s simulado);
  - mede cada bloco com `performance.now()`;
  - guarda os quadros num anel e manda à página o quadro pedido mais as estatísticas (razão por bloco, pior bloco, fase atual).
- **`codigo/web/medir.html` e `codigo/web/medir.js`:** página sem engine, que mostra:
  - aparelho (`navigator.userAgent`, `hardwareConcurrency` e `deviceMemory` quando houver);
  - tamanho do `.wasm`;
  - `r` ao vivo e por fase (soltura, mistura, fase lenta, capturas);
  - os 6 números ao fim;
  - tempo do quadro da thread principal enquanto a física corre;
  
  e tem um botão "autoteste", que roda 2 casos de referência e compara com `CASOS`. A página exporta um JSON de medida para `saida/`.
- **`codigo/construir.mjs`:**
  - `cargo build --release --target wasm32-unknown-unknown`;
  - copia o `.wasm` para `codigo/web/`;
  - imprime os tamanhos bruto, gzip e brotli (`node:zlib`).
- **`codigo/servir.mjs`:** servidor estático com `node:http` em `0.0.0.0`, para o celular abrir pelo IP da rede local, com `Content-Type: application/wasm`. Sem dependência nova.
- **`docs-mentor/rascunhos/analises/relatorios/2026-12-XX--e2-f1-fisica-no-navegador.md`:** relatório com a tabela por aparelho e navegador e a estratégia recomendada. A saída da fatia é do tipo `relatorio`, nunca importável.

**Critérios de aceite da F1:**

1. O autoteste dá o digest igual ao de `referencia::CASOS` em pelo menos 2 casos, no Chrome e no Firefox do notebook e no navegador do celular. A captura da tela vai para o relatório.
2. A semente 1 sorteia na página os mesmos 6 números que `determinismo_nativo` e o `--sorteio` do app dão para ela.
3. O `r` medido (médio e pior bloco de 1 s), por fase, no notebook e no celular, em 3 rodadas seguidas.
4. A thread principal segue fluida enquanto a física corre: o tempo do quadro fica em 16,7 ms ou menos no notebook.
5. Os tamanhos do `.wasm` (bruto, gzip e brotli) estão anotados.
6. `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock` sai vazio.
7. O relatório recomenda uma das três estratégias da seção 3, com os números que a sustentam.

## Revisão 1 do épico · 12/12/2026 (aparelhos e peso do celular)

O mantenedor informou o celular, um **Samsung Galaxy M35**, e decidiu: *rodar no celular é só um teste, não é prioridade*. A máquina de medida principal foi identificada como um **desktop**, não um notebook: Intel Core i5-10400F (6 núcleos, 12 threads), 14 GB de RAM, Radeon RX 6600, Linux. Não há aparelho Apple.

| Item | Plano aprovado | O que mudou | Motivo |
|---|---|---|---|
| Aparelho principal | "notebook do mantenedor" | O desktop acima, com Chrome e Firefox. Todo "notebook" das seções 1 a 11 passa a ser esse desktop | Foi a máquina disponível. Um notebook intermediário não é medido; o relatório da F4 anota esse limite |
| Celular | Medida com peso de decisão; parada antecipada se `r > 1,5` (seção 6) | O Galaxy M35, com Chrome, só como **teste informativo**: uma rodada de autoteste e de `r` na F1 e o FPS de cada candidato no plano aberto. **Sai a parada antecipada** | Decisão do mantenedor: o celular não é prioridade |
| Critérios eliminatórios (seção 11, item 3) | Primeiro quadro em até 10 s e pelo menos 30 FPS no celular | Esses dois deixam de eliminar e ficam só registrados. No desktop, continuam valendo o primeiro quadro em até 5 s, os 60 FPS, o download de até 15 MB brotli e o recuo para WebGL2 | Mesma decisão |
| Safari (critério 1 da F1) | "e no Safari, se houver aparelho" | Fora: não há aparelho Apple. O autoteste fica no Chrome e no Firefox do desktop e no Chrome do celular | Sem aparelho |
| Critério 3 da F1 | `r` no notebook e no celular, em 3 rodadas seguidas | 3 rodadas no desktop e 1 rodada informativa no celular | O celular é teste, não medida de decisão |

**Risco que continua de pé:** a maior parte do tráfego da web pública costuma vir de celulares. Se o M35 der `r > 1`, o sandbox no celular do E6 precisa de outra estratégia (seção 3). O E2 não para por isso, mas o relatório da F4 registra o número, para a decisão do E6 ser informada.

<!-- mentor:plano:fim -->


## A resposta
**Sim: a física do sorteio roda num Web Worker, com o mesmo resultado e mais rápida que o tempo real.**

- **Determinismo:** o digest final da semente 1 (`34fd7be2d5a90bd0`) e os números **20 7 23 4 14 2** bateram em todos os navegadores medidos, nos dois motores: no V8 (Node, Chromium 156 do app, Chrome 158 sem interface, Chrome 158 do mantenedor, Chrome 159 do Galaxy M35) e no SpiderMonkey (Firefox 154 do desktop, Firefox 162 do Galaxy M35). O autoteste (casos 1 e 8, este com clima) deu 2/2 iguais nos três Chrome do desktop, no Firefox do desktop e no Firefox do celular.
- **Custo:** no desktop, `r` ≈ 0,41 no Chrome e 0,46 no Firefox (pior segundo até 0,81). No celular, `r` = 0,71 no Chrome e 0,65 no Firefox, com trechos curtos até 1,2 na mistura e no fim.
- **Tela:** o Chrome e o Firefox do desktop seguraram 120 Hz o sorteio inteiro (máximo de 16,7 e 20 ms, nenhum quadro acima de 25 ms). O celular segurou 60 Hz, com até 0,6% dos quadros acima de 25 ms.
- **Tamanho:** 116 KiB em brotli.
- **Estratégia recomendada:** tempo real com o Worker adiantado e 2 s de folga inicial. Com 1 s, nenhum quadro faltou nos dois aparelhos.

O relatório completo está em `docs-mentor/rascunhos/analises/relatorios/2026-12-12--e2-f1-fisica-no-navegador.md`.

## O que foi descartado
O spike é descartável e nada dele entra no produto:
- `fisica_web.wasm` e o crate `fisica_web`;
- a página `medir.html`, o `medir.js` e os scripts `construir.mjs`, `servir.mjs` e `conferir_node.mjs`.

Ficam no laboratório (`.mentor-saidas/spikes/e2-plataforma-web/codigo/`), versionados com `git add -f`, porque as F3 (TASK-SPIKE-006, 007 e 008) usam o Worker deles.

Sobrevivem, como conhecimento:
- o **contrato do quadro de estado v1** (documentado em `fisica_web/src/lib.rs` e no relatório);
- o padrão de Worker que calcula à frente e exibe com folga;
- os números de `r` por fase.

O produto web do E6 refaz a fronteira com testes próprios.

**Desvios do plano:**
- o `.gitignore` não mudou: `.mentor-saidas/` já é ignorado inteiro, e o código entra com `git add -f`, como no spike de futebol;
- o servidor usa a porta 8091, porque a 8080 estava ocupada na máquina;
- entrou o `conferir_node.mjs`, que roda a semente 1 no V8 sem navegador, e o modo `?auto` da página, que mede o Chrome e o Firefox sem interface;
- o `.claude/launch.json` foi criado para o painel de navegador do app e não entra no commit da tarefa.

## A tarefa que isto destrava
`TASK-SPIKE-006`, `TASK-SPIKE-007` e `TASK-SPIKE-008` (F3a, F3b e F3c): os três candidatos desenham a cena com este Worker e o quadro de estado v1. Cada uma também depende da `TASK-SPIKE-005` (F2, a cena de referência), que não depende desta.

## Desfecho e Validacao Real
**Validação manual:** o mantenedor rodou `medir.html` em primeiro plano no desktop, no Chrome 158 (autoteste 2/2 e 1 rodada) e no Firefox 154 (autoteste 2/2 e 1 rodada), e no Galaxy M35, no Chrome 159 (1 rodada) e no Firefox 162 (autoteste 2/2 e 1 rodada). As medidas estão em `.mentor-saidas/spikes/e2-plataforma-web/saida/medidas/`.

**Critérios de aceite:**
1. Autoteste igual em 2 casos no Chrome e no Firefox do desktop. No celular, igual em 2 casos no Firefox; no Chrome, só a semente 1, igual ao caso 0.
2. Semente 1 dá 20 7 23 4 14 2 em todas as rodadas, os mesmos números do núcleo nativo.
3. `r` médio, pior segundo e por fase: 3 rodadas no Chromium do app, 3 no Chrome sem interface, 1 no Chrome e 1 no Firefox em primeiro plano. Mais 1 rodada informativa em cada navegador do celular.
4. Tela do desktop a 120 Hz: no Chrome, máximo de 16,7 ms (mediana 8,3 ms); no Firefox, p99 de 9 ms com picos isolados de 20 ms e nenhum quadro acima de 25 ms. O critério pedia ≤ 16,7 ms: o Chrome cumpre à risca, e o Firefox cumpre no p99, com picos isolados acima.
5. Tamanhos anotados: 389,9 KiB bruto, 142,2 gzip, 116,3 brotli.
6. `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock` vazio.
7. Estratégia recomendada no relatório (seção 6), com a tabela de `r` que a sustenta.

**Armadilhas:** o painel do app freia o rAF; o Firefox snap sem interface não desenha; a porta 8080 estava ocupada; IP de rede local não é contexto seguro no celular. Detalhes na seção 7 do relatório.

**Gates:** os gates do produto (tipos, lint, testes, build, determinismo) não foram rodados nesta tarefa: o diff em `crates/`, `src/`, `assets/`, `Cargo.toml` e `Cargo.lock` está vazio (critério 6), então nada do que eles checam mudou. O determinismo do wasm no V8 foi conferido à parte pelo `conferir_node.mjs`.

```json mentor:memoria
{
  "resultado": "Fisica do sorteio num Web Worker (wasm32, exportacoes C) com o quadro de estado v1. Deterministico no V8 e no SpiderMonkey, no desktop e no ARM do Galaxy M35 (semente 1 = caso 0; autoteste 2/2 no Chrome e no Firefox). r = 0,41 no Chrome e 0,46 no Firefox do desktop (pior segundo ate 0,81); 0,65 a 0,71 no M35 (picos ate 1,2). Tela a 120 Hz no desktop, nenhum quadro acima de 25 ms. Estrategia: tempo real com Worker adiantado e 2 s de folga.",
  "aprendizados": [
    "O painel de navegador do app freia o requestAnimationFrame (mediana 33 ms); tempo de quadro so vale em navegador do mantenedor em primeiro plano.",
    "Firefox snap sem interface nao tem compositor: rAF nao dispara e o snap recusa o sinal de encerramento vindo da sessao.",
    "No celular, r medio abaixo de 1 nao basta: a mistura e o fim passam do tempo real por instantes, e a folga inicial e o que absorve.",
    ".mentor-saidas/ e ignorado inteiro; codigo de laboratorio entra com git add -f."
  ],
  "limites_conhecidos": [
    "Firefox do desktop teve picos isolados de quadro de 20 ms (criterio pedia ate 16,7 ms; p99 de 9 ms).",
    "Celular informativo, 1 rodada por navegador; Safari e JavaScriptCore nao conferidos.",
    "Canvas 2D sem custo de GPU: o custo de desenhar a cena 3D fica para as F3."
  ]
}
```
