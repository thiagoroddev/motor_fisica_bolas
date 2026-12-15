# TASK-SPIKE-022 · E11 Bevy A2 · modo de benchmark do app (--benchmark-engines): Medir e R, roteiro de câmeras de 70 s, registro no esquema enviado ao servir.mjs (sem servidor, arquivo local) e o globo k rodando o sorteio de referência k com o digest conferido

## Plano aprovado no Portão 1 (14/12/2026)

<!-- mentor:plano:inicio -->
### O que o código mostrou

- **O digest do app pode bater com a referência.** Com `congelar_carga_ate_o_inicio = true`, o Espaço dá o mesmo sorteio da largada automática, bit a bit (teste `inicio_tardio_igual_ao_automatico`). Sem clima, `Some(AmbienteLocal::default())` com `PadraoIsa` é igual a `None` (doc do `globe.rs`). Falta um detalhe: o app roda 4 subpassos por tick e passa do fim do sorteio. O digest tem de ser tirado no subpasso exato em que o ciclo termina, como faz o `referencia::rodar`.
- **Duração:** o sorteio da semente 1 termina em 67,5 s simulados (rodadas da Godot), dentro do roteiro de 70 s.
- **Clima e registro mudariam os globos.** No app normal, a cidade sorteada e o Open-Meteo (`sincronizar_ambiente_local`) remontam os globos parados com outra semente, e o gravador escreve em `telemetry/sorteios/`. No benchmark os dois ficam desligados.
- **GPU:** o `RenderDiagnosticsPlugin` do Bevy 0.20 dá `render/<passo>/elapsed_gpu` por passo de render; o Bevy pede todas as features do adaptador, então o timestamp da RX 6600 vem junto. O plugin entra só nesse modo.
- **O mapa id → valor do contrato** (`valor_do_bevy`) já existe, mas só dentro dos testes de `graficos_ui.rs`.

### O que muda, arquivo por arquivo

| Arquivo | Mudança |
|---|---|
| `src/main.rs` | `--benchmark-engines` abre o sorteio no modo de benchmark; linha no `--help`. O `--benchmark` exige igualdade exata, então os dois não colidem. |
| `src/sorteio/benchmark.rs` (novo) | Rodada (Pronto → Medindo → Esperando a física → Gravando → Feito); série de quadros por `Time<Real>`, estatística total e por câmera (as funções do `medida.gd` portadas), física (ticks, custo, r, passos por quadro) e render (média e pico de CPU e GPU por quadro); aparelho pelo `/proc` e pelo adaptador; monta o JSON do esquema e grava; cartão com estado, progresso, câmera, resultado, linha de teclas e os botões Medir e Reiniciar. |
| `src/sorteio/mod.rs` | No benchmark, o globo k é montado com o caso de referência k (semente, ambiente e modo), sem cidade aleatória, sem clima e sem gravador; `InstanciaGlobo` guarda o digest no subpasso em que o sorteio termina; `teclas()` separa os dois modos; a escolha de câmera F1 a F4 vira uma função que o roteiro também usa; registro dos sistemas novos. |
| `src/sorteio/graficos_ui.rs` | `valor_do_bevy` sai do teste para `ConfigGrafica::valores_do_contrato()`; o teste dos presets passa a usá-la. |
| `benchmark/registro.mjs` | Subcomando `gravar <arquivo>`: valida, grava em `resultados/bevy/desktop/<nome>` e regenera o índice, reusando `validar`/`gravar`. |
| `benchmark/registro.test.mjs` | Teste do `gravar` numa pasta temporária (`BENCHMARK_RESULTADOS`). |
| `benchmark/contrato/painel.json` | Nota em `medida`: "o globo k roda o caso de referência k". Informativa; o contrato continua na versão 3. |
| Docs | Ficha `10 - Bola de Sorteio/Modos/Benchmark de engines.md` com as teclas, linha no `README.md` e no `0_Indice.md`, e `node mentor.mjs ref nova`. |

### Comportamento

- **Teclas, só no modo `--benchmark-engines`:** Espaço mede (remonta os globos 1 a k com os casos 1 a k, solta todos no tick 0, tira a pausa e a câmera lenta e começa o roteiro); R descarta a rodada e volta ao estado inicial; 1, 2 e 3 aplicam Mínima, Média e Alta; F1 a F4 trocam a câmera fora da rodada; T troca o tema; G e F abrem os painéis; Q/E somam e tiram globos fora da rodada (1 a 7). Ficam desligadas 4 a 7, P, C e L. No app normal, nada muda.
- **Roteiro:** 70 s com as câmeras `int(t/10) % 4` (1, 2, 3, 4, 1, 2, 3). Durante a rodada, mouse e teclas não mexem na câmera.
- **Fim da rodada:** a medida de quadros para em 70 s; o registro espera todos os globos terminarem, com limite de 60 s. Globo que não terminou fica com o digest null e o motivo em `ausentes`.
- **Abertura:** o modo abre no preset Alta (`preset_inicial.desktop`), a menos que se passe `--preset`.
- **Registro:** `versao_contrato` 3, `carga.globos` = k; por globo, o digest e o `digest_esperado` de `CASOS[k-1]`; `ponte.tipo` "nenhuma"; null com motivo em `draw_calls`, `triangulos`, `video_mb`, `js_heap_mb` e `ponte.chamadas/us_*`; `esperas` = 0 com a explicação em `extra` (no Bevy a física é síncrona); sem timestamp na GPU, `gpu_ms` vai null com motivo.

### Decisões do Portão 1 (aprovadas com as recomendações)

1. **Gravar sem servidor (A):** o app escreve a rodada em `benchmark/servidor/saida/bevy/` (ignorada no git) e chama `node benchmark/registro.mjs gravar`. Validador, caminho e índice num lugar só, o mesmo do `servir.mjs`. Sem Node, o arquivo fica lá, com o comando impresso. Descartada a B: refazer caminho e índice em Rust, que duplica o `gerarIndice` e fica sem validar o esquema ou pede o crate `jsonschema`.
2. **Som desligado no benchmark** (`carga.som = false`, como na Godot); TVs e placar seguem o preset.
3. **Ficha própria do modo**, como pede a skill `ball-lifecycle-engineer` para modo com flag própria.
4. **Triângulos null:** as estatísticas de pipeline do Vulkan dariam uma contagem diferente da da Godot (somariam os passos de sombra); fica anotado nos achados.

### Critérios de aceite

- Teste `globos_do_benchmark_dao_o_digest_da_referencia`: o caminho do app (Espaço no tick 0, ticks de 4 subpassos, digest no fim) para os casos 1 a 7, em threads, confere cada `CASOS[k].digest`.
- Estatística de quadros numa série conhecida (FPS médio, 1% e 0,1% low, mínimo em 5 s, engasgos, mediana).
- Roteiro: a câmera troca a cada 10 s e cicla pelas 4.
- Registro sintético do Bevy passa por `node benchmark/registro.mjs validar` (o teste pula, com aviso, sem Node).
- `node mentor.mjs task gates TASK-SPIKE-022` e `node --test benchmark/` verdes.
- App normal: Espaço e 1 a 7 seguem iniciando globos; testes de atalhos e presets passam.
- Validação manual pelo roteiro, com o comando exato. Quem mede é o mantenedor.

### Impacto, riscos e avaliação

- **Impacto:** o app de sorteio, só no modo novo; o `registro.mjs`, só um subcomando novo. Esquema e Godot sem mudança.
- **Riscos:** o `RenderDiagnosticsPlugin` custa um pouco de GPU nesse modo (escrito em `extra`); a soma dos passos de nível 1 pode subestimar a GPU; com 7 globos na Alta a física pode passar dos 70 s (espera de até 60 s); o teste dos 7 sorteios em debug custa dezenas de segundos.
- **Dependências novas:** nenhuma.
- **Proporcionalidade:** pediram o modo de benchmark; proponho um módulo novo, um subcomando de ~20 linhas e a ficha. É do tamanho do pedido porque o registro tem ~60 campos e reusa a validação e o índice existentes.
- **Decisões aplicáveis:** ADR-008 (digest e casos de referência, sem tocar no núcleo), ADR-011 (pose só no desenho), ADR-009 (onde mora a ficha), ADR-007 (build na pasta do projeto).
- **Reuso:** `referencia::{CASOS, digest}`; `MetricasPerf`; `aplicar_preset`, `rotulo_preset`, `valores_do_contrato`; `registro.mjs`; `medida.gd` da Godot como referência dos campos.
- **Habilidades:** `physics-test-validator`, `port-oop-to-bevy-ecs`, `ball-lifecycle-engineer`, `observabilidade-logs`.
- **Avaliação:** execução G, complexidade Alta, dominante acoplamento, perfil avançado, effort alto; planejamento M.
- **§6:** nada encontrado. O registro não guarda hostname nem usuário; o modelo da máquina vem do DMI e não é dado pessoal.
<!-- mentor:plano:fim -->

## Pendências do mantenedor (pausa em 14/12/2026, primeira olhada no modo)

Situação no fechamento (15/12/2026): os quatro itens foram resolvidos, os dois últimos dentro da TASK-RF-062.

1. **Feito: tecla para o cartão (`N`).** O cartão do benchmark precisa de uma tecla para mostrar e esconder,
   como os outros painéis. Hoje ele só some com a interface inteira. Pôr a tecla no
   `src/sorteio/atalhos.rs` e na ficha do modo.
2. **Feito: enquadramento da câmera principal.** O mantenedor mediu depois da mudança (rodada de 03:04Z). O F1 agora procura o giro e a distância em que as mesas de 2 a 7 globos cabem (`enquadramento_3_4_para_globos`, com teste). Com 7 globos, a vista principal (F1 e o início do
   roteiro) não mostra todos. O enquadramento certo é o do print do mantenedor: os 7 globos em
   diagonal, do primeiro em primeiro plano à esquerda até o último ao fundo à direita, com os tubos
   à vista.
3. **Feito na TASK-RF-062: câmera móvel no roteiro.** É a `geral_movel`, que está em `medida.cameras` no `painel.json` v4. Uma câmera que passa em frente aos globos, indo e voltando, como
   alguém filmando a fileira. Entra no roteiro do `benchmark.rs` (`aplicar_vista` e `VISTAS`).
   A mudança no roteiro precisa ir para o `painel.json`, seção `medida`, para as outras engines
   repetirem.
4. **Feito: fonte do cartão (NotoSans).** O cartão usa a fonte padrão do Bevy, que não tem acentos ("refer?ncia",
   "M?NIMA"). Usar a fonte do resto da interface (`assets/fonts/NotoSans-Regular.ttf`).

## A resposta
O Bevy mede a mesma carga das outras engines sem servidor e sem ponte:

- **Carga fixa.** `--benchmark-engines` abre o app do sorteio com o globo k no caso de referência k
  (`referencia::CASOS`), clima ISA e nenhuma consulta à rede. A largada congelada
  (`congelar_carga_ate_o_inicio`) faz o Medir dar o mesmo sorteio da largada automática, e o digest
  tirado no subpasso em que o sorteio termina é igual ao do núcleo para os 7 casos (teste
  `globos_do_benchmark_dao_o_digest_da_referencia`).
- **Roteiro.** 70 s, uma câmera fixa a cada 10 s, F1 a F4, lidos de `medida` no `painel.json`.
  Durante a medida, câmera, preset, tema e globos ficam travados.
- **Registro.** Mesmo esquema e mesmas contas da Godot (`medida.gd`). A gravação passa pelo
  `node benchmark/registro.mjs gravar`, novo subcomando que usa o mesmo validador, caminho e índice do
  servidor.
- **GPU.** O `RenderDiagnosticsPlugin` do Bevy 0.20 dá `render/<passo>/elapsed_gpu|elapsed_cpu`, sem
  aninhamento. Os passos que rodam em mais de uma câmera (a da TV da mesa) gravam mais de uma medida
  no mesmo lote, então a soma lê o histórico do lote, não só a última medida.
- **Ausentes.** Draw calls, triângulos e memória de vídeo vão null com motivo: o Bevy 0.20 não os
  informa em tempo de execução. A ponte é "nenhuma" e as esperas são 0, porque a física é síncrona.

## O que foi descartado
- **Triângulos pelas estatísticas de pipeline.** Descartado: o `RenderDiagnosticsPlugin` dá
  invocações de vértice por passo, que somam os passos de sombra e de prepass. O número não se compara
  com o da Godot, então vai null com motivo.
- **Servidor HTTP no Bevy.** Descartado: um `POST /medida` exigiria o servidor no ar. O
  `registro.mjs gravar` faz a mesma validação e o mesmo índice direto do arquivo.

Sobrevive o modo inteiro, porque ele é a régua do Bevy no E11: o módulo `src/sorteio/benchmark.rs`, o
subcomando `gravar` e a nota `semente_por_globo` no contrato.

## A tarefa que isto destrava
- **TASK-SPIKE-021.** A Godot com a carga do produto (1 a 7 globos). Agora ela tem a régua do Bevy
  para comparar: o globo k no caso k, o roteiro do contrato e o mesmo registro.
- **TASK-SPIKE-023.** A calibração por imagem. Usa as mesmas câmeras fixas e o mesmo preset do roteiro
  do Bevy.

## Desfecho e Validacao Real
**Resultado.**
- Os gates `tipos`, `lint`, `testes`, `build` e `determinismo` passam (`node mentor.mjs task gates
  TASK-SPIKE-022`), e `node --test benchmark/` passa 9 de 9.
- Os testes do sorteio passam 84 de 84. Entre eles estão o digest dos 7 casos pelo caminho do app,
  as estatísticas contra uma série conhecida, o roteiro, a data UTC e o registro validado pelo
  `registro.mjs` real.
- O app abre por `cargo run --release -- --benchmark-engines --globos 3` e roda 40 s sem erro. Sem o
  Medir, nada é gravado.
- **Medida do mantenedor feita** em 14 e 15/12/2026, 7 globos, em `benchmark/resultados/bevy/desktop/`.
  Os digests dos 7 globos conferem nas 4 rodadas.

| Rodada | Contrato | FPS médio | 1% baixo | GPU (ms) | r |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Alta, 02:22Z | 3 | 50,5 | 23,5 | 18,2 | 0,72 |
| Média, 02:24Z | 3 | 72,3 | 25,5 | 12,2 | 0,70 |
| Mínima, 02:26Z | 3 | 107,9 | 29,8 | 5,2 | 0,65 |
| Alta, 03:04Z | 4 | 49,1 | 21,8 | 15,4 | 0,73 |

  As rodadas do contrato 3 e do 4 têm roteiros diferentes, então a comparação entre elas não é exata.

**Armadilhas.**
- **Digest no fim.** Ele tem de ser tirado no subpasso exato em que o sorteio termina, porque o
  `rodar` da referência para ali. Tirado no fim do tick, o estado anda até 3 subpassos a mais e o
  digest muda.
- **Espaço igual à largada automática.** A carga congelada (`congelar_carga_ate_o_inicio`) faz os
  dois darem o mesmo sorteio, bit a bit. Sem ela, o Espaço largaria num estado diferente do caso de
  referência.
- **GPU por passo.** O diagnóstico de render grava uma medida por câmera no mesmo lote: a da TV da
  mesa repete passos. Ler só a última medida de cada passo subestimaria a GPU, por isso a soma lê o
  histórico do lote.
- **Binário direto.** Rodado sem o `cargo run`, o executável procura os assets em `target/release/`
  e não acha os modelos. O roteiro usa o `cargo run`.
- **Script que grava o arquivo errado.** Um script desta sessão gravou a ficha por cima do
  `benchmark.rs`, que ainda não estava no git. O módulo foi restaurado do histórico da sessão e
  testado de novo. Arquivo novo sem commit não tem rede de segurança.

**Achados para reportar (§6).**
- **Gate que não checa tudo.** `cargo clippy --workspace --all-targets -- -D warnings` reprova por
  transcendentais da std em testes do núcleo (`chuteira.rs`, `globe.rs`). O gate de lint declarado
  não usa `--all-targets` e não vê os testes. Isso já existia antes desta tarefa.
- **Painel K.** No modo benchmark, ele ainda lista as teclas do app normal (4 a 7, P, C, L), que ali
  ficam desligadas. A ficha do modo traz a lista certa.

**Roteiro de validação manual (o mantenedor mede).**
1. `cargo run --release --manifest-path <worktree>/Cargo.toml -- --benchmark-engines --globos 7`.
   O cartão no topo deve mostrar "7 globo(s), casos de referência 1 a 7 · Alta".
2. Fora da medida, 1/2/3 trocam o preset, F1 a F4 a câmera, T o tema e Q/E os globos. 4 a 7, P, C e
   L não fazem nada.
3. Clique em **Medir** (ou Espaço). A câmera troca sozinha a cada 10 s (F1, F2, F3, F4, F1, F2, F3),
   e F1 a F4, mouse, preset e tema não mexem nela.
4. Depois de 70 s, o cartão espera os sorteios e mostra o FPS, o `r` e "digest ok", e então a linha
   "gravada em benchmark/resultados/bevy/desktop/...". O `indice.json` ganha a rodada.
5. Na mesma janela, aperte 1 (Mínima) ou 2 (Média) e meça de novo: cada rodada grava com o preset em
   uso. R durante a medida descarta a rodada sem gravar.

```json mentor:memoria
{
  "resultado": "Modo --benchmark-engines no Bevy: globo k no caso de referência k com digest conferido, roteiro de 70 s com câmeras fixas, estatísticas da Godot e registro no esquema comum gravado pelo registro.mjs gravar, sem servidor.",
  "aprendizados": [
    "O digest só bate com o da referência se for tirado no subpasso em que o sorteio termina, não no fim do tick.",
    "A carga congelada até o início faz o Espaço dar o mesmo sorteio da largada automática.",
    "O RenderDiagnosticsPlugin do Bevy 0.20 grava uma medida por câmera no mesmo lote; somar o histórico do lote, não a última medida.",
    "Arquivo novo fora do git não tem rede: um script que grava no caminho errado apaga o trabalho."
  ],
  "limites_conhecidos": [
    "Draw calls, triângulos e memória de vídeo vão null: o Bevy 0.20 não os informa em tempo de execução.",
    "O Bevy tem 4 câmeras no roteiro e a Godot 3; as estatísticas por câmera não se comparam uma a uma.",
    "O painel K no modo benchmark ainda lista as teclas do app normal.",
    "As 3 primeiras rodadas são do roteiro do contrato 3; só a Alta de 03:04Z usa o do contrato 4."
  ]
}
```
