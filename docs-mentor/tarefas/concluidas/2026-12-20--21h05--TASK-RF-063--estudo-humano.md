# TASK-RF-063 · Bevy --benchmark-engines --medir: mede sozinho depois de carregar e aquecer, grava pelo registro.mjs e fecha, como Godot, Unity e Unreal

## Plano

Pedido: o mantenedor perguntou se a IA consegue fazer as medições do benchmark rodando cada engine com
janela, e o que falta. Conferido no código: Godot e Unity têm `--medir`, o Unreal `-medir` e o Babylon
`?medir`, que começam a rodada sozinhos (Godot, Unity e Unreal fecham no fim no desktop); o Bevy só
media pelo Espaço ou pelo botão. A regra de 13/12 ("só o Medir do mantenedor grava") foi trocada pelo
mantenedor em 20/12: "Sim, liberar" à pergunta "Libera a IA para medir pela linha de comando, com o
Bevy ganhando --medir?".

O que muda:
- `src/sorteio/benchmark.rs`:
  - `Benchmark` ganha `medir_e_sair` e `quadro_carregado` (quadro em que os modelos carregaram).
  - Sistema `medir_ao_abrir`: começa a rodada com a mesma ação do Espaço quando
    `deve_comecar_sozinho` (função pura) diz que sim: flag ligada, fase Pronta, modelos carregados e
    `AQUECIMENTO_QUADROS` (120) quadros depois disso, o mesmo critério de quadros do Unreal.
  - Se os modelos não carregarem em `LIMITE_DE_CARGA_S` (120 s), fecha com erro.
  - `gravar_rodada`: a thread do `registro.mjs` devolve `(gravou, texto)`; com `--medir`, o app
    fecha nessa resposta, `AppExit::Success` se gravou e `AppExit::error()` se não; erro ao escrever o
    arquivo também fecha com erro.
- `src/sorteio/mod.rs`: lê `--medir`, avisa se vier sem `--benchmark-engines`, passa a flag a
  `benchmark::instalar` e propaga o `AppExit::Error` como código de saída do processo.
- `src/ajuda.rs`: `--medir` no catálogo (o teste do catálogo exige toda flag lida).
- Ficha do Benchmark de engines e `README.md` (passo 1): o comando e a regra.

Alternativas: injetar o Espaço de fora (xdotool/ydotool) não serve, porque a sessão é Wayland, sem
essas ferramentas, e dependeria do foco da janela. A flag é o que as outras engines do E11 já fazem.

Proporcionalidade: pediram o `--medir` do Bevy; a tarefa é uma flag, um sistema, a saída no fim e o
limite de carga. O limite entrou porque o teste mostrou o `--medir` parado para sempre fora da raiz
sem `BEVY_ASSET_ROOT`. Sem script de orquestração: as rodadas se disparam pelos comandos existentes.

## Decisoes tomadas
- O aquecimento conta quadros depois de os modelos carregarem (120, como o Unreal), não tempo:
  aparelho lento aquece pelo mesmo número de quadros desenhados.
- O código de saída vale para o processo inteiro (`run()` do sorteio): antes o `AppExit` era
  descartado, e o `--medir` sem gravar saía com 0.
- A mensagem de "gravada em" é a do `registro.mjs`; com `BENCHMARK_RESULTADOS` ela ainda cita
  `benchmark/resultados/`, mas o arquivo vai para a pasta da variável (o caminho mostrado é cosmético).

## O que nao foi feito, e por que
- Orquestrador que rode todas as engines em sequência: as rodadas se disparam uma a uma pelos comandos
  documentados, quando o mantenedor pedir.
- Android pela IA: sem `adb` nesta máquina e sem os APKs lerem a ordem de medir do `adb`.

## Testes de descoberta
- `sorteio::benchmark::tests::medir_ao_abrir_espera_carregar_e_aquecer`: só com a flag, só na fase
  Pronta, só com modelos carregados e depois do aquecimento.
- A primeira execução real (binário fora do `cargo run`, sem `BEVY_ASSET_ROOT`) ficou 300 s parada:
  virou o limite de 120 s e o critério 2.

## Aprendizados
- O binário de `target/release/` lê os assets de perto do executável quando `BEVY_ASSET_ROOT` não está
  definido; o `cargo run` define o caminho pelo `CARGO_MANIFEST_DIR`. Para a IA medir rodando o binário,
  `BEVY_ASSET_ROOT=<raiz>` ou rodar pelo `cargo run --release`.
- `app.run()` devolve o `AppExit`; ignorado, todo erro vira código 0.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. `cargo run --release -- --benchmark-engines --sem-vsync --medir --preset minima` na raiz do worktree
   da tarefa: a janela abre, o cartão mostra "Medindo" sem tecla nenhuma depois de um ou dois
   segundos, a rodada roda 70 s com as câmeras do roteiro, grava e a janela fecha sozinha.
2. Sem `--medir`: nada começa sozinho; Espaço continua medindo como antes.

## Desfecho e Validacao Real
- Caminho feliz (binário release, `BEVY_ASSET_ROOT` na raiz, `BENCHMARK_RESULTADOS` numa pasta de
  rascunho para não tocar em `benchmark/resultados/`): exit 0 em 73 s, "rodada começando (120 quadros
  depois de carregar)" e "gravada em …--media.json"; antes, a mesma coisa em Mínima: preset minima,
  personalizado false, vsync false, 301,1 FPS, 21 075 quadros.
- Sem assets (fora da raiz, sem `BEVY_ASSET_ROOT`): exit 1 em 121 s com "--medir desistiu: os modelos
  não carregaram em 120 s". Antes do limite, ficava parado até o timeout de 300 s; antes de propagar o
  `AppExit`, saía com 0.
- Gates pelo `task gates`: tipos, lint, testes (suíte inteira), build e determinismo APROVADOS.
