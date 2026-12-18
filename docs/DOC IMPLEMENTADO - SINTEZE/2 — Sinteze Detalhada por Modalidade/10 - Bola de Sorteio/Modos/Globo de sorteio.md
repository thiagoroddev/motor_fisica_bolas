# Modo globo de sorteio (`--sorteio`)

> **Bola de origem:** bola de sorteio (`CANONICAL_LOTTERY_DRAW`) · **Código:** `src/sorteio/`,
> `crates/nucleo_bolas/src/globe.rs`, `crates/nucleo_bolas/src/sorteio.rs` ·
> **Épico:** TASK-RF-023 (fatias TASK-RF-029, TASK-RF-031, TASK-RF-039 a TASK-RF-054)

## Como rodar

```bash
cargo run --release -- --sorteio

# Medir a CPU do globo: 60 bolas, rotores girando, 30 s no passo real do modo
cargo run --release -- --benchmark-globo

# Medir a CPU do contato entre bolas: 60 bolas de sorteio numa caixa agitada, 10 s simulados
cargo run --release -- --benchmark-contato

# Rodar o sorteio completo sem janela: carga pelos tubos, mistura e capturas
cargo run --release -- --benchmark-sorteio

# Preparar o modelo 3D do globo a partir do .blend do mantenedor (Blender 5.3, sem janela)
blender --background --factory-startup --python ferramentas/blender/preparar_globo_th.py
```

Os benchmarks gravam `telemetry/benchmark_globo.json`, `telemetry/benchmark_contato.json` e
`telemetry/benchmark_sorteio.json`.

As flags do modo (globos e arranjo, câmeras, preset, som, painéis, semente, reprodução) estão no
`cargo run -- --help`. Ele é gerado de `src/ajuda.rs`, e um teste confere que toda flag lida no código
está lá; por isso a lista não é copiada aqui.

## O que é

Globo inspirado na Stresa da Ryo-Catteau, num palco de TV. Uma roda de quatro pás e o cubo com três
hastes giram em sentidos opostos; as 60 bolas começam nos tubos e o operador inicia o ciclo de
carga, mistura, captura na catraca e canaleta. Dá para pôr de 1 a 7 globos lado a lado (o limite do modo: mais que isso, os resultados não
cabem na tela), e o local
do estúdio (clima e qualidade do ar reais, Open-Meteo, com reserva offline) entra na entropia.

- Modelo do globo: `assets/sorteio/globo_stresa_th.glb`, gerado pelo script do Blender a partir do
  `.blend` de `ENTRADA_PADRAO` em `ferramentas/blender/preparar_globo_th.py` (ou de `--entrada`). Os
  `.blend` ficam fora do git, em `HD-Ubuntu/Documentos-ubuntu/` (o atual é o `…-2.8.1-atual.blend`);
  a seção "Modelo 3D do globo" do `README.md` explica o que vem do `.blend` e o que o script gera.
- Palco: `assets/sorteio/estudio_tv.glb`, gerado por `ferramentas/blender/gerar_estudio_tv.py`. O chão é
  um nível só, rente às mesas, com o palco e as fitas de LED embutidos no piso, sem degraus.
  Parâmetros físicos: `assets/sorteio/globo_stresa.json`.

## Controles

A tecla **`K`** abre no jogo o painel com todos os atalhos. A fonte é `src/sorteio/atalhos.rs`, e um
teste garante que toda tecla tratada no código aparece ali uma vez só; por isso a lista não é
copiada aqui. Os mais usados: `Espaço` inicia, `R` reinicia, `P` pausa, `C` câmera lenta, `Q`/`E`
põem e tiram globos, `F1` a `F7` vão para as câmeras do globo 1 a 7, `0` para a visão geral, `X`/`Shift+X` trocam a câmera só do grupo em uso, `L` escolhe o local.

Algumas flags de conferência sem operador (lista parcial; todas são lidas em `run()` de `src/sorteio/mod.rs`): `--captura <arquivo.png>
[segundos]` salva uma tela e fecha, `--foco <1|2|3> [distância]` escolhe o enquadramento,
`--iniciar` dispara o sorteio sozinho, esperando o clima como o `Espaço` (até 5 s, depois o
clima salvo da cidade), `--colisores` liga os wireframes dos colisores,
`--globos <n>` fixa a quantidade de globos (1 a 7), `--arranjo anel|arco` põe os globos em anel ou
em arco, com a câmera contornando (opção de teste, guardada para o estúdio dinâmico da TASK-RF-061;
a pose de cada globo só muda o desenho, ADR-011), e `--semente <n>` fixa a sequência de sementes, só para
depuração: não repete o sorteio, porque cidade e clima continuam variando.

Cada sorteio grava um registro em `telemetry/sorteios/` (e o último em `ultimo.json`), com todas
as entradas e o resultado. `--reproduzir [arquivo]` refaz o sorteio de um registro (sem arquivo,
o último): mesma cidade, mesmo clima, mesmas sementes, sem consulta ao clima e com globos e local
travados. Os rotores giram sempre na rpm padrão do `globo_stresa.json` (57 rpm, 27 na fase lenta),
sem tecla para mudá-la, em qualquer modo; mudar a rpm fica para o modo sandbox, que ainda não
existe. O selo do topo mostra `Reproduzindo · <selo original>`, e no fim o terminal e o
`[I]` dizem se a reprodução confere. Depois de 1 s, o globo espera parado nos tubos até o
`Espaço`, então o instante do Espaço não muda o sorteio (`congelar_carga_ate_o_inicio` no
`ciclo` do `globo_stresa.json`). Detalhes na seção 6 de `Como funciona o sorteio e a aleatoriedade.md`.

## Regras que não podem quebrar

- As bolas ficam no passo de cena (`crates/nucleo_bolas/src/scene.rs`), com as fronteiras
  cinemáticas do globo; passo fixo de 240 Hz com 4 subpassos.
- Câmera lenta reduz a frequência de exibição, nunca o passo: o resultado do sorteio não pode
  depender dela (TASK-BG-005).
- O núcleo físico não depende do Bevy e precisa dar o mesmo resultado nos alvos suportados (ADR-008).

## Onde aprofundar

- Aleatoriedade: `../Como funciona o sorteio e a aleatoriedade.md`
- Bola: `../Ficha técnica e auditoria no código - Bola de Sorteio.md`
- Pesquisa do modo: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/`
- Decisões: `docs-mentor/decisoes/2026-11-16--globo-com-fronteiras-cinematicas.md`,
  `docs-mentor/decisoes/2026-11-15--contato-entre-bolas-no-passo-de-cena.md`,
  `docs-mentor/decisoes/2026-12-06--ADR-008--nucleo-independente-e-determinismo-entre-alvos.md`
