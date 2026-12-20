# TASK-BG-020 · Tema claro no benchmark: --tema vale junto com o preset e o claro muda só a luz, com as cores do escuro

## Plano aprovado (Portão 1, 19/12/26)

### Problema
`sala_bolas --benchmark-engines --tema claro` abria escuro. Em `src/sorteio/mod.rs` o `--tema` era aplicado
antes do preset; `ConfigGrafica::aplicar_preset` (`src/sorteio/graficos_ui.rs`) põe `tema = Escuro`; o
benchmark sempre aplica um preset (o do `--preset` ou a Alta). Os outros ajustes de linha de comando
(`--led`, `--sem-volumetric`, `--so-chao`) já vinham depois do preset; só o `--tema` estava fora da ordem.
A captura "claro" da TASK-SPIKE-028 saiu igual à escura (0,18% dos pixels diferentes).

### O preset deve fixar o tema? Sim (contrato inalterado)
- `benchmark/contrato/painel.json` (v4) tem `"tema": "escuro"` nos três presets, e o teste
  `presets_do_bevy_iguais_ao_contrato` confere isso. As outras engines leem o mesmo contrato.
- Tirar o tema do preset = versão nova do contrato e mudança nas quatro engines: Strict, fora do tamanho
  do conserto.
- Com o tema aplicado depois do preset, a rodada em claro fica marcada `personalizado` (`alternar_tema`
  liga a marca). É honesto: o preset do contrato é escuro. A captura para o `comparar.mjs` não depende dela.
- Em tempo de execução, trocar de preset (painel, teclas 1/2/3 do benchmark) volta ao escuro, como o
  contrato manda ("todo preset fixa todas as configurações"). Fica assim; a tecla T volta ao claro.

### Escopo acrescentado na aprovação
O mantenedor, ao aprovar: "o tema claro é pra mudar só luzes, os objetos não devem mudar de cor, é um erro
precisa ser corrigido, a cor padrão é o do modo escuro." No Bevy o claro trocava cor, metal e rugosidade de
piso, pódio, parede, teto, ripado e arco, a cor do telão e a cor de fundo.

### Mudanças
- [MODIFY] `src/sorteio/graficos_ui.rs` — `ConfigGrafica::inicial(tema, preset)`: aplica o preset e depois
  o tema. Teste `tema_claro_da_linha_de_comando_vale_junto_com_o_preset`: claro + cada preset sai claro,
  com `preset_origem` do preset, Personalizado, rugosidade do claro e o resto do preset intacto; escuro +
  preset igual ao preset puro; sem preset o tema vale.
- [MODIFY] `src/sorteio/graficos_ui.rs` — `aplicar_config_grafica`: cor, metal e rugosidade dos materiais
  do estúdio, emissivo do telão e `ClearColor` com os valores do escuro nos dois temas. Luzes, ambiente,
  névoa, bloom, emissivo dos LEDs e neon (intensidade) seguem variando por tema: isso é luz.
- [MODIFY] `src/sorteio/mod.rs` — lê `--tema` e o preset (Alta no benchmark sem `--preset`) e chama
  `ConfigGrafica::inicial`; sai o bloco antigo do `--tema`.

### Critérios de aceite
1. O teste acima passa.
2. `BEVY_ASSET_ROOT=<repo> target/release/sala_bolas --benchmark-engines --tema claro --captura claro.png 6`
   sai claro; a mesma sem `--tema` sai escura; `comparar.mjs` mostra diferença grande.
3. No claro os materiais têm a cor do escuro (diferença de brilho, sem chão ou pódio claros).
4. Gates tipos, lint, testes e build (`task gates TASK-BG-020`).

### Acréscimo na validação (20/12/26)
O mantenedor: "o modo escuro precisa ter a exposição em -1.0, fora isso está ok". A exposição padrão era um
valor comum do contrato (0,5). Escolha do mantenedor entre contrato por tema e ajuste só do Bevy: **contrato
por tema**. `exposicao` vira `padrao_por_tema {escuro: -1,0, claro: 0,5}` no `painel.json`; no Bevy,
`ConfigGrafica::exposicao_padrao(tema)` substitui `EXPOSICAO_PADRAO` no padrão, no preset e ao alternar o
tema. Godot, Unity e Babylon já leem `padrao_por_tema` ao aplicar o preset e passam a -1,0 no escuro.

### Fora do escopo (registrado)
- A rugosidade do piso por tema está no contrato (`padrao_por_tema` 0,08/0,18) e é propriedade de material.
  Pela regra "cor só do escuro", pode virar um valor só; isso muda o contrato e as engines.
- O claro fica mais escuro que antes; a calibração de luz do claro vem depois (UE como referência visual).

## Resumo da correcao
- Causa: o `--tema` era aplicado antes do preset, e `aplicar_preset` fixa o escuro do contrato. No benchmark
  sempre há preset, então o claro nunca chegava à tela.
- Correção: `ConfigGrafica::inicial(tema, preset)` aplica o preset e depois o tema; `run()` lê `--tema` e o
  preset (Alta no benchmark sem `--preset`) e chama essa função. Ordem de precedência: padrão < preset <
  linha de comando, a mesma dos outros ajustes (`--led`, `--so-chao`).
- Escopo pedido na aprovação: no claro, piso, pódio (topo e base), parede, teto, ripado, arco, telão e fundo
  (`ClearColor`) usam os valores do escuro (cor, metal, rugosidade). Seguem variando por tema só luz:
  ambiente, spots, rect lights, pontos, névoa, bloom, intensidade do emissivo de LEDs, neon e softbox.
- Exposição por tema: escuro −1,0 EV, claro 0,5 (contrato e Bevy).
- A rodada em claro sai Personalizado (ALTA): o preset do contrato é escuro. Trocar de preset em tempo de
  execução volta ao escuro, como manda o contrato.

## Aprendizados ou armadilhas
- O `target/release/sala_bolas` da pasta principal estava desatualizado: o escuro dele diferia 8,8% do
  escuro do ramo. Construído do zero, o commit base deu escuro igual ao do ramo (−0,01%). Para comparar
  antes e depois, construir os dois do mesmo jeito, nunca usar binário de origem desconhecida.
- O filtro de teste com caminho de módulo errado (`testes` em vez de `tests`) sai com código 0 rodando
  0 testes. Conferir "1 passed" na saída da evidência.
- `task nova` só roda na pasta principal: a tarefa foi criada lá e os arquivos levados para este ramo,
  deixando a pasta principal limpa. Até o merge, outra `task nova` de BG na main geraria o mesmo ID.

## Roteiro Sugerido de Validacao Manual (Usuario)
Build release do ramo e, na raiz do worktree:
`BEVY_ASSET_ROOT=<worktree> <worktree>/target/release/sala_bolas --benchmark-engines --tema claro`
1. O painel [G] mostra Modo Estúdio CLARO (TV) e Preset PERSONALIZ. (ALTA).
2. Piso, pódio e paredes ficam azul-marinho como no escuro, só mais iluminados; nada branco ou cinza claro.
3. T alterna para o escuro e volta: só a luz muda.
4. Teclas 1/2/3 aplicam o preset e voltam ao escuro (contrato).
5. Sem `--tema` o app abre escuro e o preset aparece como ALTA (sem Personalizado).

## Desfecho e Validacao Real
- Validação do mantenedor (20/12/26): tudo ok, com o pedido de exposição −1,0 no escuro, feito.
- Com a exposição por tema: escuro × claro 0,123 → 0,3082 (+150%); o escuro ficou 50,2% mais escuro
  (≈ −1,5 EV) e o claro não mudou (0%). O escuro segue em ALTA, sem Personalizado.
- Primeira rodada, antes da exposição: capturas (`--benchmark-engines --captura <png> 6`, build release do ramo): `comparar.mjs` escuro × claro
  deu Global 0,247 → 0,3081 (+24,77%, mais clara), +18% a +32% em quase toda a grade. No commit base
  construído do zero, escuro × claro deu 0,01%: o defeito reproduzido. Escuro do ramo × escuro da base:
  −0,01%, a mudança não mexe no escuro.
- Inspeção das capturas: no claro, piso, pódio, paredes e fundo têm a cor do escuro, mais iluminados.
- O claro ficou bem menos claro que o antigo (que pintava o estúdio de cinza claro). Calibrar a luz do
  claro fica para depois, com o UE como referência visual.
- Gates (`task gates TASK-BG-020`), rodados de novo depois da exposição: tipos, lint, testes, build e
  determinismo aprovados. `benchmark/registro.test.mjs`: 12/12 (o worktree não tem `benchmark/node_modules`;
  rodou com um link temporário para o da pasta principal, já removido).
- Paridade a conferir nas outras engines: ao alternar o tema, Godot, Unity e Babylon não voltam a exposição
  ao padrão do tema (só o Bevy volta); a exposição do tema só entra pelo preset.
- Revisão de task registrada: 3 observações, nenhuma bloqueante (rugosidade do piso por tema no contrato
  fica como possível tarefa nova).
- Validação manual humana: feita pelo mantenedor em 20/12/26.
