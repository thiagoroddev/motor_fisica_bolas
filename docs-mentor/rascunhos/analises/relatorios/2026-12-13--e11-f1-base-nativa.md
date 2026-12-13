# Relatório SPIKE · E11 F1 · Base nativa

- **Data:** 2026-12-13
- **Tarefa:** `TASK-SPIKE-011` (F1 do épico `TASK-SPIKE-010`, plano
  `docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`)
- **Código do experimento:** `.mentor-saidas/spikes/e11-engines-nativas/codigo/` (laboratório; o núcleo, o
  app e os assets não mudaram)
- **Saídas brutas:** `.mentor-saidas/spikes/e11-engines-nativas/saida/` (fora do git): `conferir-linux.txt`
  e `microteste-*.json`
- **Máquina:** desktop Intel Core i5-10400F (6 núcleos, 12 threads), 14 GB, Linux; rustc 1.99.1, g++ 15.2,
  .NET 10.0.116

---

## 1. Pergunta

Antes de abrir qualquer engine, a base comum das três funciona?

1. O núcleo Rust, chamado por uma **ABI C** com o reprodutor numa thread, dá o **mesmo resultado** da
   referência e acompanha o tempo real?
2. O **microteste** do passo de contato dá a **mesma soma** em Rust, C++ e C#, e quanto cada linguagem
   custa?
3. O contrato do **painel** (presets, ações, registro) e a página de **links** estão prontos para a F2?
4. A biblioteca compila para o **Android**?

## 2. Resposta curta

1. **Sim.** Os 10 casos da referência saíram iguais pela ABI (34 s, em paralelo).
   - **Tempo real:** a semente 1, tocada contra o relógio como uma engine faria, dá r = 0,342, o mesmo 0,34
     nativo do E2.
   - **Pedidos de quadro:** custam no pior caso 58 µs.
   - **Reinício:** depois do `nn_reiniciar`, o sorteio termina com o mesmo digest da referência.
2. **Sim, bit a bit:** a soma sai `4004ca5c7444f08f` nas três linguagens, com 8.299.539 contatos.
   - **C++:** empata com o Rust (0,97×).
   - **C# no .NET 10:** fica 1,56× mais lento.
3. **Sim.**
   - **`painel.json`:** traz as 22 chaves, os três presets, o preset inicial por plataforma, as 7 ações e o
     formato do registro.
   - **`nativo.html`:** abre sem erro no tamanho de celular e no desktop, sem rolagem horizontal.
   - **`servir.mjs`:** grava as medidas por POST com o nome `engine-plataforma-preset`.
4. **Ainda não:** o alvo do Rust e o NDK não estão instalados. O `construir.mjs --android` diz o que falta
   e dá o roteiro (seção 6). O Linux está pronto: `.so` de 909 KiB e `.a` de 26,8 MB.

## 3. `nucleo_nativo`: o núcleo por ABI C

**O que é:** o papel do Web Worker do E2 (`fisica_web` + `fisica.worker.js`) dentro de uma biblioteca
nativa.
- **A thread:** calcula o sorteio inteiro o mais rápido que pode e grava um quadro a cada 1/60 s simulado,
  em blocos de 15.
- **A engine:** pede o quadro do instante que vai desenhar (`nn_quadro_em(t)`) e recebe a interpolação dos
  dois vizinhos:
  - posições e ângulos por interpolação linear, com os ângulos pelo caminho curto;
  - rotações das bolas por nlerp;
  - estado e sorteadas vêm do quadro anterior.
- **O que fica fora do núcleo:** a thread, a gravação e a interpolação vivem na biblioteca, e o núcleo não
  mudou (DIR-ADR-008-01). O digest sai do estado do núcleo, nunca do quadro interpolado.

**Contrato** (`include/nucleo_nativo.h`, 12 funções):

| Função | O que faz |
|---|---|
| `nn_iniciar(semente, rpm)` | começa a sessão; rpm ≤ 0 é o padrão do globo (sorteio oficial e reprodução sem variável livre) |
| `nn_reiniciar()` | tecla R: a mesma semente e o mesmo rpm, do início |
| `nn_encerrar()` | para a thread |
| `nn_quadro_len()`, `nn_quadro_em(t)` | o quadro de estado v1 do E2 (434 `f64` com 60 bolas), interpolado em `t` |
| `nn_estado()` | 0 sem sessão, 1 calculando, 2 calculado inteiro |
| `nn_metricas(destino, n)` | calculado_s, custo_s, r, quadros, esperas, fim, bolas, quadro_len |
| `nn_digest_final()` | digest do fim do sorteio da sessão |
| `nn_referencia_*`, `nn_digest_referencia(i)` | os casos de referência do núcleo, para o autoteste em cada plataforma |

**Tipos de saída:** `cdylib` (Unity por P/Invoke, Unreal), `staticlib` (a web por Emscripten) e `rlib` (a
GDExtension da Godot, que chama a API em Rust sem passar pelo C).

**Conferência** (`examples/conferir.rs`, saída em `saida/conferir-linux.txt`):

| Medida | Valor |
|---|---|
| Casos da referência pela ABI | **10/10 iguais** (sementes 1 a 10, um com clima) |
| Semente 1 tocada a 60 Hz contra o relógio | 67,5 s simulados, r **0,342** (rodada 1) e 0,344 (rodada 2) |
| Pior pedido de quadro | 58 µs e 30 µs |
| Esperas (pedido além do calculado) | 5 por rodada, todas no começo |
| Sorteados | 20, 7, 23, 4, 14, 2 nas duas rodadas |
| Digest final | `34fd7be2d5a90bd0` nas duas rodadas, igual ao caso 0 |

- **As 5 esperas:** o primeiro bloco de 15 quadros (0,25 s simulado) custa cerca de 85 ms, e o relógio
  pede quadros antes dele. A engine deve começar o relógio do sorteio quando `nn_metricas` mostrar o
  primeiro bloco, ou aceitar essas esperas, que só repetem o quadro inicial.
- **Conferência pelo cabeçalho:** um programa C++ ligado à `.so` (o caminho do Unreal):
  - inicia a sessão e lê o quadro em t = 1,5 s;
  - lê as métricas: depois de 2 s de relógio, a thread já tinha calculado 4,75 s;
  - depois de `nn_encerrar`, recebe ponteiro nulo.

## 4. Microteste de linguagem

**O algoritmo:** `microteste/ALGORITMO.md` descreve, operação por operação, o passo de contato do núcleo
simplificado:
- 60 bolas caindo numa caixa aberta;
- a lei normal do par de `ball_contact::PairSpring` (Hertz n = 1,5 com o amassamento 1 + 1,6 s + 4,5 s²);
- amortecimento Hunt-Crossley e atrito de Coulomb regularizado;
- paredes com a mesma lei e Euler semi-implícito;
- 100 mil passos de 20 µs, com todos os pares testados (1.770 por passo).

**Por que os bits batem:** a ordem das operações é a mesma, sem FMA (`-ffp-contract=off` no C++), e
toda função usada tem arredondamento correto (só `sqrt`). A entrada é lida das mesmas strings
(`entrada.json`, gerada por `gerar_entrada.mjs` com gerador fixo).

**Resultado** (`node microteste/comparar.mjs`, 3 rodadas, a melhor):

| Linguagem | Bits da soma | Contatos | Melhor (s) | ns por par | × Rust |
|---|---|---|---|---|---|
| Rust 1.99.1 (`-O3`) | `4004ca5c7444f08f` | 8.299.539 | 0,520 | 2,94 | 1,00 |
| C++ g++ 15.2 (`-O2`) | `4004ca5c7444f08f` | 8.299.539 | 0,506 | 2,86 | 0,97 |
| C# .NET 10 (JIT) | `4004ca5c7444f08f` | 8.299.539 | 0,813 | 4,59 | 1,56 |

- **Variação:** pequena entre as rodadas (Rust 0,520 a 0,524; C++ 0,506 a 0,518; C# 0,813 a 0,823).
- **Segunda execução:** depois de deixar a leitura dos números igualmente rigorosa em C++ e C#, os
  bits foram os mesmos (`4004ca5c7444f08f`), com C++ a 0,99× e C# a 1,58× (Rust 0,509 s). A razão
  entre as linguagens oscila uns 2% entre execuções.
- **GDScript (F2) e IL2CPP (F3):** entram com o mesmo `entrada.json`. O GDScript pode usar um número
  menor de passos (`microteste <entrada> <passos>`), comparado com o Rust rodado com o mesmo número.

## 5. Painel, links e servidor

- **`painel.json`, o contrato que as três engines leem:**
  - grupos e chaves, as mesmas do `painel.js` do E2, mais:
    - **Estúdio**;
    - **Iluminação global**;
    - **Escalonador**;
    - o antisserrilhado **temporal**, que cada engine liga ao dela (TAA, TSR ou FSR2);
  - os três presets:
    - **Mínima:** luzes de área, neon, IBL e FXAA;
    - **Média:** tudo, menos sombras, sombras de contato e SSR, com MSAA;
    - **Alta:** tudo, com o antisserrilhado temporal;
  - o preset inicial por plataforma: Mínima no Android, Média na web e Alta no desktop;
  - as 7 ações, cada uma com tecla e botão na tela;
  - os argumentos `--preset` e `--efeitos`;
  - a medida: roteiro de 70 s, semente 1, rpm padrão;
  - os campos do registro de cada rodada.
- **`web/engines.json`:** onde cada engine exporta. É o único lugar que a página e os atalhos consultam.
- **`web/nativo.html`, mobile first:**
  - uma coluna no celular e três no desktop;
  - botões de pelo menos 48 px e área segura;
  - por engine:
    - **Android:** o link do APK;
    - **Web:** um link por preset, e "sem web" no Unreal;
    - **Desktop:** o comando de cada preset, com botão de copiar.
  - mostra também a tabela dos presets e as medidas gravadas.
  - **Conferência:** com exportações falsas temporárias, os links e os comandos apareceram e a página
    coube nos 375 px.
- **`atalhos.mjs`:** um `.desktop` por engine e preset, para as engines já exportadas. Funcionou com a
  exportação falsa (3 atalhos).
- **`servir.mjs`** (porta 8093):
  - a página e o `painel.json`;
  - `/disponivel.json` e `/medidas.json`;
  - POST `/medida`, que grava em `saida/medidas/<data>--<engine>-<plataforma>-<preset>[-personalizado].json`;
  - COOP/COEP em tudo, porque a web das engines precisa do `SharedArrayBuffer`.

  A medida de teste do POST foi movida para `saida/testes/`, longe das medidas reais.

## 6. Android: o que falta

- **Estado:** o `construir.mjs --android` encontra o problema e não compila. Faltam:
  - o alvo do Rust `aarch64-linux-android`;
  - o NDK.

  Sem o NDK, não há ligador para a `.so` do Android.
- **O roteiro**, impresso pelo próprio script:
  1. Instalar o Android Studio, ou só as command-line tools, e pelo SDK Manager:
     - platform-tools;
     - a plataforma Android 15 (API 35);
     - o NDK (Side by side).

     O JDK 17 vem junto.
  2. `rustup target add aarch64-linux-android`.
  3. `ANDROID_HOME` e `ANDROID_NDK_HOME` no ambiente.
  4. `node construir.mjs --android`, que liga com o clang do NDK na API 26.
- **Unity:** traz SDK, NDK e JDK próprios pelo módulo Android do Hub.
- **Unreal:** a versão do NDK que ele pede é conferida na F4.

## 7. O que a F2 (Godot) recebe

- O `nucleo_nativo` como `rlib`. A GDExtension em Rust (`gdext`) chama `iniciar`, `quadro_em` e
  `metricas` direto.
- O `painel.json` para montar o painel e os presets em GDScript.
- O `ALGORITMO.md` e o `entrada.json` para o microteste em GDScript.
- O `nativo.html` e o `servir.mjs`, que passam a mostrar a Godot assim que ela exportar nos caminhos do
  `engines.json`.
- O Android depende do roteiro da seção 6.
- **Na web:** a GDExtension precisa do Rust nightly com `wasm32-unknown-emscripten` e do Emscripten da
  versão do modelo de exportação.

## 8. Limites

- **Uma máquina só:** desktop x86_64. A igualdade de bits do microteste fora do x86_64 não foi medida. No
  Android, o clang contrai em FMA por padrão, e cada fatia precisa passar `-ffp-contract=off` ou o
  equivalente. O IL2CPP também precisa ser conferido.
- **Memória do `nucleo_nativo`:** a gravação de todos os quadros custa cerca de 3,5 KB por quadro (cerca de
  14 MB num sorteio de 67 s). Serve ao laboratório. O produto pode guardar só uma janela.
- **Escopo do microteste:** mede a linguagem num laço numérico quente, não a engine inteira. O custo da
  ponte FFI de cada engine é medido nas F2 a F4 (`ffi_us` no registro).
