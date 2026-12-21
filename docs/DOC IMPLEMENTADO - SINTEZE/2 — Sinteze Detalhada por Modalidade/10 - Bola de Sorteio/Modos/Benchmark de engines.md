# Modo benchmark de engines (`--benchmark-engines`)

> **Bola de origem:** bola de sorteio (`CANONICAL_LOTTERY_DRAW`) · **Código:** `src/sorteio/benchmark.rs`,
> com o app do [Globo de sorteio](<Globo de sorteio.md>) · **Épico:** E11, TASK-SPIKE-010 (fatia TASK-SPIKE-022)

## Como rodar

```bash
cargo run --release -- --benchmark-engines --sem-vsync
cargo run --release -- --benchmark-engines --sem-vsync --globos 7 --preset minima
cargo run --release -- --benchmark-engines --sem-vsync --preset alta --tema claro
cargo run --release -- --benchmark-engines --sem-vsync --preset alta --medir
```

Sem `--preset`, o modo abre na Alta (o `preset_inicial.desktop` do contrato). O som começa ligado, como nos
outros modos e nas outras engines; `--sem-audio` abre mudo, e `M` liga e desliga a música.
`--tema claro` abre no tema claro, junto com o preset que vier na linha de comando ou com a Alta: o tema
claro muda só a luz, e os materiais são os do escuro. Sem ele, abre no escuro; `T` alterna com o app aberto.
`--sem-vsync` desliga o VSync, como nas outras engines medidas sem trava de FPS; sem ele, o FPS fica preso à
taxa do monitor. O VSync entra no registro da rodada (`configuracao.vsync`), então compare rodadas com o mesmo valor.

## O que é

O app do sorteio com a carga fixa do benchmark de engines do E11, a mesma que a Godot e as outras
engines medem:

- o globo k roda o sorteio de referência k (`crates/nucleo_bolas/src/referencia.rs`), de 1 a 7
  globos. Não há cidade sorteada, consulta de clima nem registro de sorteios;
- **Medir** solta todos os globos juntos e segue o roteiro do contrato
  (`benchmark/contrato/painel.json`, `medida`): 70 s, uma câmera a cada 10 s, pelos nomes de `medida.cameras`: geral 3/4, catraca e frontal do
  globo 1, frente da linha e a câmera móvel, que passa em frente aos globos indo e voltando.
  Durante o roteiro, a câmera é só a do roteiro;
- no fim, o registro espera os sorteios terminarem (até 60 s) e confere o digest de cada globo
  com o esperado do caso.

**A rodada no esquema comum** (`benchmark/esquema/registro.schema.json`):
- é escrita em `benchmark/servidor/saida/bevy/`, fora do git;
- é gravada pelo `node benchmark/registro.mjs gravar`, o mesmo validador do servidor das medidas, em
  `benchmark/resultados/bevy/desktop/`, com o `indice.json` atualizado. Não precisa de servidor;
- sem o Node, o arquivo fica na pasta de saída, e o cartão mostra o comando.

Grava o botão Medir (ou o Espaço) e o `--medir`. Com `--medir`, a rodada começa sozinha depois que os
modelos carregam e mais 120 quadros de aquecimento, grava como o Medir e o app fecha quando o
`registro.mjs` responde: código 0 se gravou, 1 se não gravou ou se os modelos não carregaram em 120 s
(o binário de `target/release/` fora da raiz precisa de `BEVY_ASSET_ROOT=<raiz do repositório>`). É o
mesmo papel do `--medir` de Godot e Unity e do `-medir` do Unreal; serve para a medida rodada pela IA,
uma engine por vez e com a máquina sem outro uso.

## Controles

| Tecla | Ação |
| :--- | :--- |
| `Espaço` (ou botão Medir) | começa a rodada |
| `R` (ou botão Reiniciar) | descarta a rodada e volta ao início |
| `1` / `2` / `3` | presets Mínima, Média e Alta (fora da medida) |
| `F1` a `F7` | câmeras do globo 1 a 7: frontal, catraca e 3/4 (fora da medida) |
| `0` | visão geral: 3/4 com todos, frente da linha e câmera móvel (fora da medida) |
| `X` / `Shift+X` | próxima / anterior câmera, só do grupo em uso (fora da medida) |
| `T` | tema escuro e claro (fora da medida) |
| `Q` / `E` | um globo a mais ou a menos (fora da rodada) |
| `N` | mostra e esconde o cartão do benchmark |
| `G`, `F`, `H`, `M` | gráficos, desempenho, interface e música, como no app |

`4` a `7`, `P` (pausa), `C` (câmera lenta) e `L` (local) ficam desligadas: a carga tem de ser a mesma
de rodada a rodada.

## O que o registro tem e o que não tem

- **Quadros:** a série de 70 s, a estatística total e a de cada câmera, com as mesmas contas do
  `medida.gd` da Godot.
- **Física:** ticks do passo fixo (240 Hz, 4 subpassos), custo, `r` e passos por quadro.
- **Esperas:** vão 0, porque a física do Bevy é síncrona.
- **Render:** CPU e GPU por quadro, pelo `RenderDiagnosticsPlugin`, somando todos os passos de cada quadro (inclusive os repetidos
  por câmera, como a da TV).
- **Vão null, com o motivo em `ausentes`:** draw calls, triângulos, memória de vídeo, DPI e a ponte
  (`tipo` "nenhuma").
- **Câmeras:** o roteiro do contrato v4 cita as câmeras pelo nome. Uma engine sem alguma delas não
  se compara naquela câmera.
