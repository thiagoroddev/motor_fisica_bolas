# Relatório SPIKE · E2 F1 · Física do sorteio no navegador

- **Data:** 2026-12-12
- **Tarefa:** `TASK-SPIKE-004` (F1 do épico `TASK-SPIKE-003`, plano `docs-mentor/rascunhos/planejamentos/2026-12-12--e2-teste-da-plataforma-web.md`)
- **Código do experimento:** `.mentor-saidas/spikes/e2-plataforma-web/codigo/` (laboratório; o núcleo, o app e os assets não mudaram)
- **Medidas brutas:** `.mentor-saidas/spikes/e2-plataforma-web/saida/medidas/*.json` (fora do git)
- **Máquina principal:** desktop Intel Core i5-10400F (6 núcleos, 12 threads), 14 GB, Radeon RX 6600, Linux

---

## 1. Pergunta

A física do sorteio (núcleo `nucleo_bolas`, 960 Hz efetivos, 60 bolas) roda num Web Worker do navegador:

1. com o **mesmo resultado bit a bit** da referência do núcleo?
2. **mais rápido que o tempo real**?
3. sem atrapalhar a thread que desenha?

Qual estratégia de exibição serve ao E6?

## 2. Resposta curta

1. **Mesmo resultado:** sim, no V8 e no SpiderMonkey. O digest final e os 6 números da semente 1 bateram com a referência no Node, em três Chrome/Chromium do desktop, no Firefox do desktop e no Chrome e no Firefox do Galaxy M35 (ARM64). O autoteste (casos 1 e 8, este com clima) deu 2/2 iguais nos três Chrome do desktop, no Firefox do desktop e no Firefox do celular.
2. **Mais rápido que o tempo real:** sim. No desktop, `r` ≈ 0,41 no Chrome (o mesmo do wasm no Node) e 0,46 no Firefox, com o pior segundo em até 0,81. No celular, `r` = 0,65–0,71 em média, com trechos curtos até 1,2.
3. **Thread de desenho:** livre. O Chrome e o Firefox do desktop seguraram 120 Hz o sorteio inteiro (máximo de 16,7 e 20 ms, nenhum quadro acima de 25 ms); o celular segurou 60 Hz com até 0,6% de quadros atrasados.

**Estratégia:** tempo real com o Worker adiantado e uma folga inicial de 2 s (seção 6).

## 3. Como foi medido

- **`fisica_web.wasm`:** `cdylib` de laboratório com exportações C, sem `wasm-bindgen`, no padrão do crate `determinismo`.
  - Exporta `criar(semente)`, `avancar(subpassos)`, o quadro de estado v1 (`quadro_ptr`/`quadro_len`, 434 `f64` com 60 bolas), `digest_atual` e os casos de `referencia::CASOS`.
  - `avancar` para no fim do sorteio, como `referencia::rodar`. Assim o digest final da semente 1 tem de ser o do caso 0 (`34fd7be2d5a90bd0`).
- **`fisica.worker.js`:**
  - calcula o sorteio o mais rápido possível, em blocos de 240 subpassos (0,25 s simulado);
  - mede cada bloco com `performance.now()`;
  - manda 15 quadros por bloco (60 quadros por segundo simulado), com o buffer transferido.
- **`medir.html` e `medir.js`:**
  - guardam os quadros e os exibem em tempo real depois de 1 s de folga, como faria uma engine, desenhando as bolas de frente num canvas 2D;
  - contam os quadros que faltaram na exibição;
  - medem o intervalo entre `requestAnimationFrame` e o `r` por fase;
  - fazem o autoteste (casos 1 e 8 da referência: semente 2 sem clima e La Paz com clima, em dois Workers).
  
  O modo `?auto` roda tudo sem clique e envia a medida ao servidor.
- **`r`** = custo de CPU ÷ tempo simulado. O sorteio da semente 1 dura **67,47 s** simulados.
- **Réguas:**
  - **piso:** `r = 1` (o tempo real);
  - **padrão:** 0,42 (wasm no Node, TASK-TEST-002);
  - **teto:** 0,34 (nativo `--release`).

## 4. Tamanho

| Arquivo | Bruto | gzip | brotli |
|---|---|---|---|
| `fisica_web.wasm` (núcleo + autoteste) | 389,9 KiB | 142,2 KiB | 116,3 KiB |

A física custa ~116 KiB no download. Não pesa diante dos 15 MB do critério eliminatório do épico.

## 5. Resultados

### 5.1 Determinismo

| Navegador (motor) | Semente 1, 3 rodadas (= caso 0) | Caso 1 (semente 2) | Caso 8 (La Paz, com clima) |
|---|---|---|---|
| Node 26 (V8), `conferir_node.mjs` | igual | — | — |
| Chromium 156 do painel do app (V8), manual | igual nas 3 | igual (28,9 s) | igual (29,0 s) |
| Chrome 158 sem interface (V8), `?auto` | igual nas 3 | igual (28,0 s) | igual (28,4 s) |
| Firefox 154 (SpiderMonkey), em primeiro plano | igual (1 rodada) | igual (30,8 s) | igual (30,9 s) |
| Chrome 158 do mantenedor (V8), em primeiro plano | igual (1 rodada) | igual (27,3 s) | igual (27,7 s) |
| Chrome 159 do Galaxy M35 (V8, ARM64), informativo | igual (1 rodada) | não rodado | não rodado |
| Firefox 162 do Galaxy M35 (SpiderMonkey, ARM64), informativo | igual (1 rodada) | igual (43,5 s) | igual (43,9 s) |

Os 6 números da semente 1 saíram iguais em todas as rodadas, nos dois motores (V8 e SpiderMonkey) e no ARM do celular: **20 7 23 4 14 2**. O celular chegou a mandar a mesma medida duas vezes (dois arquivos idênticos); conta como uma rodada.

### 5.2 Custo (`r`)

| Navegador | Rodada | `r` | Pior segundo | Pior bloco (0,25 s) | Quadros que faltaram |
|---|---|---|---|---|---|
| Node 26 (V8) | 1 | 0,419 | — | 0,740 | — |
| Chromium 156 do app | 1 / 2 / 3 | 0,428 / 0,413 / 0,416 | 0,765 / 0,726 / 0,726 | 0,817 / 0,743 / 0,742 | 0 / 0 / 0 |
| Chrome 158 sem interface | 1 / 2 / 3 | 0,409 / 0,410 / 0,411 | 0,711 / 0,723 / 0,731 | 0,728 / 0,796 / 0,742 | 0 / 0 / 0 |
| Firefox 154, em primeiro plano | 1 | 0,461 | 0,805 | 0,820 | 0 |
| Chrome 158 do mantenedor, em primeiro plano | 1 | 0,413 | 0,713 | 0,734 | 0 |
| Chrome 159 do Galaxy M35 (informativo) | 1 | 0,710 | 1,186 | 1,201 | 0 |
| Firefox 162 do Galaxy M35 (informativo) | 1 | 0,646 | 1,124 | 1,152 | 0 |

No desktop, `r` ≈ **0,41–0,43** no V8, igual ao padrão do Node (0,42) e ~1,2× o nativo (0,34). No SpiderMonkey, `r` = **0,46**, uns 12% acima. O pior segundo fica em **0,71–0,81** nos dois motores, então até o trecho mais pesado do sorteio cabe no tempo real, com folga de ~20%. Nenhum quadro faltou na exibição com 1 s de folga inicial.

No Galaxy M35, `r` = **0,71** no Chrome e **0,65** no Firefox, que lá foi o mais rápido dos dois. No Chrome, o pior caso, o celular calcula o sorteio em 48 s para 67,5 s de exibição, uns 1,7× o custo do desktop. Na média ainda sobra folga, mas a mistura (pior bloco 1,17) e o fim (1,20) têm trechos **acima do tempo real**. Mesmo assim nenhum quadro faltou: a folga inicial de 1 s cobriu esses trechos, porque nos outros o Worker volta a se adiantar.

**`r` por fase** (Chromium do app, rodada 3; as outras rodadas seguem o mesmo desenho):

| Fase | Simulado (s) | `r` médio | `r` pior bloco |
|---|---|---|---|
| Carga | 0,75 | 0,527 | 0,585 |
| Soltando bolas | 2,00 | 0,466 | 0,703 |
| Mistura | 27,25 | 0,414 | 0,732 |
| Esperando alinhar | 0,25 | 0,411 | 0,411 |
| Desacelerando | 8,75 | 0,404 | 0,442 |
| Capturando | 13,50 | 0,461 | 0,496 |
| Voltando à rotação | 7,50 | 0,441 | 0,495 |
| Finalizando | 7,25 | 0,313 | 0,742 |
| Concluído | 0,25 | 0,041 | 0,041 |

Os picos (0,70–0,82) aparecem na soltura das bolas, na mistura e no fim, quando os rotores param e a pilha assenta. Nenhum bloco passou de 1.

### 5.3 Thread principal

| Navegador | Quadros medidos | Mediana | p99 | Máximo | Quadros > 25 ms |
|---|---|---|---|---|---|
| Chrome 158 do mantenedor, em primeiro plano (monitor de 120 Hz) | 8159 | 8,3 ms | 8,4 ms | 16,7 ms | 0 |
| Chrome 159 do Galaxy M35 (60 Hz) | 4084 | 16,7 ms | 16,8 ms | 66,7 ms | 23 |
| Firefox 154, em primeiro plano (monitor de 120 Hz) | 8162 | 8 ms | 9 ms | 20 ms | 0 |
| Firefox 162 do Galaxy M35 (60 Hz) | 4089 | 16,7 ms | 16,7 ms | 150 ms | 11 |

Com a física no Worker, o Chrome do desktop acompanhou o monitor de 120 Hz o sorteio inteiro: nenhum quadro passou de 16,7 ms. O Firefox também ficou nos 120 Hz (p99 de 9 ms), com picos isolados de até 20 ms e nenhum acima de 25 ms; o Firefox arredonda o relógio para 1 ms, daí os valores inteiros. No celular, 23 quadros em 4084 (0,6%) passaram de 25 ms no Chrome (pico de 67 ms) e 11 em 4089 no Firefox (pico de 150 ms, um engasgo isolado); a mediana ficou cravada nos 60 Hz da tela nos dois.

Medidas que não valem para isto, e por quê:
- o painel de navegador do app freia o `requestAnimationFrame` (mediana de 33 ms, picos de 1 s);
- o Chrome sem interface exibe por temporizador, então os 16,7 ms dele só mostram que a thread não travou.

## 6. Estratégia de exibição recomendada

**Tempo real com folga inicial.** O Worker calcula na frente; a tela começa a exibir quando há 2 s simulados guardados e daí segue o relógio.

| Aparelho | `r` médio | Pior segundo | Faixa do plano | Quadros que faltaram com 1 s de folga |
|---|---|---|---|---|
| Desktop (Chrome / Firefox) | 0,41 / 0,46 | 0,77 / 0,81 | tempo real (`r` ≤ 0,7) | 0 |
| Galaxy M35, informativo (Chrome / Firefox) | 0,71 / 0,65 | 1,19 / 1,12 | pré-rolagem no Chrome, tempo real no Firefox: os dois na borda de 0,7 | 0 |

Por que essa e não as outras:
- **Tempo real puro (sem folga) não serve:** mesmo no desktop o primeiro bloco precisa existir antes do primeiro quadro, e no celular a mistura e o fim passam do tempo real por instantes.
- **Pré-rolagem longa ou trajetória pronta não se pagam:** seriam até 48 s de espera no celular (o sorteio inteiro) para cobrir trechos que 1 s já cobriu. A folga cresce sozinha enquanto `r` < 1, então ela só precisa absorver o pior trecho.
- **2 s em vez de 1 s:** 1 s bastou nos dois aparelhos, mas o celular ficou a 0,01 da faixa de pré-rolagem e aparelho mais fraco que ele não foi medido. O custo é 2 s de espera no começo, invisível atrás da cena de carga.

O que o E6 herda disto:
- um indicador de folga (segundos guardados à frente da tela) e uma regra para quando ela acaba: segurar o quadro em vez de pular, para a reprodução nunca divergir;
- o quadro de estado v1 (434 `f64` por quadro, 60 quadros por segundo simulado) como contrato entre o Worker e qualquer renderizador das F3.

## 7. Armadilhas encontradas

- **`.mentor-saidas/` inteiro é ignorado pelo git.** O código do laboratório é versionado com `git add -f`, como no spike de futebol; a saída fica fora. O `.gitignore` não precisou mudar.
- **O painel de navegador do app freia o `requestAnimationFrame`** (mediana de 33 ms, picos de 1 s), mesmo visível. A física no Worker não sofre, mas o tempo de quadro de tela medido ali não vale. A página marca a medida como `tela_valida: false` quando a mediana passa de 25 ms ou a aba fica oculta.
- **Firefox snap sem interface não serve para medir.** Sem compositor ("RenderCompositorSWGL failed mapping default framebuffer"), o `requestAnimationFrame` não dispara, e os Workers nem chegaram a usar CPU. O confinamento do snap também recusou o sinal de encerramento vindo da sessão. O modo `?auto` passou a usar temporizador, e a medida do Firefox fica para a janela normal.
- **Porta 8080 ocupada** por outro processo da máquina: o servidor usa a 8091 (ou a variável `PORT`).
- **Celular por IP na rede local não é contexto seguro:** Worker e WebAssembly funcionam, mas o timer tem resolução reduzida e não há isolamento entre origens. Os blocos de 0,25 s simulados ficam muito acima dessa resolução.

## 8. Limites

- Não há notebook intermediário; a máquina principal é um desktop.
- O celular (Galaxy M35) é informativo por decisão do mantenedor (Revisão 1 do épico).
- Safari e JavaScriptCore não foram conferidos (não há aparelho Apple).
- O canvas 2D da página não tem custo de GPU: o custo de desenhar a cena 3D é medido nas F3.
