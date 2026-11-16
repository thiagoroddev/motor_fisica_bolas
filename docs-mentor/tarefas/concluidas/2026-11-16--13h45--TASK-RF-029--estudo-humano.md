# TASK-RF-029 · F6a · Globo da Stresa no solver e no 3D: câmara, rotores e mistura no modo --sorteio

F6 do épico `TASK-RF-023` (simulador de sorteio de alta fidelidade), aprovada como F6a. Plano do épico: `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.

## Plano aprovado no Portão 1 (16/11/2026, cerimônia Strict)

O plano integral está em `plano` no `TASK-RF-029.json`. Resumo:

- **Ordem nova:** o mantenedor escolheu fazer o globo antes da calibração. A F6 passou a depender da F4, e não mais da F5. O globo roda com parâmetros provisórios, e a F5 ajusta os números depois, sem mudar o código.
- **Divisão:** esta tarefa é a F6a. A F6b, com a captura e tudo o que vem depois dela, é a `TASK-RF-031`, criada na aprovação.
- **Estrutura da Stresa**, confirmada pelo mantenedor e medida em 10 fotos:
  - esfera de 0,69 m por dentro;
  - faixa da frente fixa, com o aro e a janela;
  - calota de trás girando, com 4 pás transparentes;
  - cubo no eixo vindo de trás, com 3 hastes inclinadas girando no sentido oposto.
- **Entrega:**
  - ADR DIR-ADR-006-01, para as fronteiras cinemáticas 3D no passo de cena;
  - `src/physics/kinematic.rs`, com o corpo cinemático 3D e a casca côncava com zonas;
  - `src/physics/globe.rs`, com a montagem, a telemetria, o benchmark e os testes;
  - `src/sorteio/`, o modo no Bevy;
  - `assets/sorteio/globo_stresa.json`, como fonte única da geometria;
  - o script do Blender e o modelo em glTF;
  - o arquivo de pesquisa 02, com as medidas.
- **Micro-passo:** sai do tempo de contato do perfil, e não fica fixo em ~20 µs. No passo real dos modos (240 Hz × 4 subpassos), o valor fixo custaria cerca de 3,3 vezes o benchmark da F4, que mediu com passo de 1/240 s.
- **Critérios de aceite:**
  1. testes do globo: toque na casca, arrasto da casca girando, golpe da haste a (1 + e) vezes a velocidade da ponta, rebote igual ao do passo de uma bola a menos de 2%, contenção de 60 bolas por 60 s, energia e determinismo;
  2. `cargo test` inteiro;
  3. benchmark em release no passo real do modo, com no máximo 0,5 s de CPU por segundo simulado e nenhuma bola fora;
  4. ADR com DIR-ADR-006-01;
  5. `verificar`;
  6. revisão manual no 3D.
- **Respostas do Portão 1 ("Aprovo", 16/11/2026):**
  - divisão da F6 aceita;
  - P4 sem escoamento do ar (só o arrasto de cada bola, com o ar parado);
  - micro-passo pelo tempo de contato no contrato entre fatias.
- **Fora:** a captura e tudo depois dela (F6b), a calibração (F5), mais de 100 bolas e o escoamento do ar.

## Decisoes tomadas

- **Uma fonte de geometria:** `assets/sorteio/globo_stresa.json`, lido pela física (`include_str!` em `globe.rs`) e pelo script do Blender. Um número muda num lugar só.
- **Fronteiras analíticas** (`kinematic.rs`):
  - casca esférica com a zona de trás girando;
  - janela plana;
  - rotor com pose em quatérnion e formas de caixa arredondada. O toque da caixa foi extraído do `body_contact` sem mudar a aritmética do carrinho.
  - A pose dentro do subpasso é função do tempo, para todas as ilhas verem o mesmo instante.
- **Contato com a fronteira:** é a lei do plano, com a velocidade da superfície. Inclui o suporte do peso, a mola de duas fases, o atrito com histórico e o freio de rolamento com o giro relativo. A fronteira não recebe reação (DIR-ADR-004-01).
- **Ilhas:** a bola perto de uma fronteira vira uma ilha, mesmo sozinha. A bola longe de tudo segue o passo de uma bola. O alcance cresce em 2 vezes a maior velocidade de superfície, porque uma peça pode lançar a bola a cerca do dobro da velocidade dela. Bolas perto de peças que se movem acordam.
- **Micro-passo pelo tempo de contato:** 50 por contato, o que dá 15 micro-passos de ~70 µs por subpasso de 1/960 s na bola de sorteio.
- **Geometria ajustada para não cruzar peças:** as pás ficam atrás do cubo (z de −0,33 a −0,14 m), porque cubo e pás giram em sentidos opostos e não podem se tocar.
- **`parede_gira` = verdadeiro**, a leitura do mantenedor, fica como parâmetro: a patente descreve a esfera parada.
- **Visual:**
  - modelo gerado no Blender com nós "calota" e "agitador", girados pelos ângulos da física com interpolação;
  - o acrílico não projeta sombra, porque escurecia as bolas;
  - HUD na Noto Sans do projeto, porque a fonte padrão não tem acentos;
  - opção `--captura` para conferir a tela sem operador.

## O que nao foi feito, e por que

- **Captura e o que vem depois dela:** saída, comporta, canaleta, bandeja, tubos de carga, ciclo do sorteio e bolas numeradas são a F6b (`TASK-RF-031`).
- **Calibração da mistura** (F5, `TASK-RF-028`):
  - só 6% das bolas ficam acima do centro, e o vídeo mostra mais no alto;
  - a rotação da calota não foi medida;
  - entram também o material acrílico e o par bola–bola.
- **Folga entre a ponta da haste e a parede:** a medida nas fotos (~3,5 cm) é menor que a bola. Bolas prensadas chegam a 7,7 mm de penetração na parede no benchmark, sem escapar nem desequilibrar a energia. A F5 confere a folga em vídeo.
- **Pás curvas na física:** viram placas planas; no modelo continuam curvas.

## Testes de descoberta

- **Vermelho registrado antes da implementação:** 7 de 8 testes do globo falhavam com as bolas atravessando a casca e as peças. Só o de geometria passava.
- **Primeira rodada verde parcial (6/8):** as duas falhas eram de expectativa, não de física.
  - **Casca girando:** com rolamento sem escorregar, uma parede curva girando a velocidade constante não empurra a bola para um lado. A bola oscila no fundo e passa a girar com a parede. O teste agora confere o giro: 43 rad/s, contra 41 de rolar com a parede, e escorregamento nulo. Também confere que a casca parada não faz a bola girar.
  - **Bola no fundo:** ela assentava (0,01 mm de penetração), mas rolava em vaivém por mais de 3 s com a resistência ao rolamento baixa da borracha. O teste foi para 8 s.
- **Resultados finais** (`cargo test globo`):

| Teste | Resultado |
|---|---|
| Rebote numa ilha contra o passo de uma bola | 1,2733 m contra 1,2732 m |
| Golpe da haste | 0,914 m/s, contra 0,925 de (1 + e)·v |
| 60 bolas por 60 s | nenhuma saiu; energia cinética em patamar (1,369 J e 1,385 J) |
| Rotores parados | a energia só cai (maior subida entre amostras: 5·10⁻⁵ J) |
| Determinismo | bit a bit |

- **Suíte inteira:** 171 testes (eram 163).
- **Benchmark em release no passo real do modo:** 0,309 a 0,313 s de CPU por segundo simulado em duas rodadas, nenhuma bola fora e 59 bolas em ilhas em média.

## Aprendizados

- **Benchmark no passo real:** o benchmark da F4 usou passo de 1/240 s; os modos rodam 4 subpassos. Medir no passo real mostrou que o micro-passo fixo de 20 µs não caberia.
- **Física antes de mexer no código:** quando um teste falha, vale conferir se a expectativa está certa. Uma parede girando arrasta a superfície da bola, e não a bola para o lado.
- **Disco novo:** com o repositório no F:, o primeiro build do zero levou 13 min no debug e cerca de 9 min no release.
- **Conferência visual:** a captura de tela automática permitiu achar os acentos ausentes e a sombra do acrílico antes da validação manual.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Rodar `cargo run --release -- --sorteio` e olhar o globo de frente e de lado (botão direito arrastado ou `A`/`D`; roda do mouse para o zoom).
2. Conferir:
   - a calota de trás com as 4 pás e o cubo com as 3 hastes girando em sentidos opostos;
   - as bolas misturando no fundo.
3. Ligar a câmera lenta (`C`), pausar (`P`), mudar o rpm da calota (`1`/`2`) e das hastes (`3`/`4`) e reiniciar (`R`).
4. Comparar com o close da Caixa. Nesta fase, as bolas sobem menos que no vídeo; a calibração é a F5.
5. Ler `telemetry/benchmark_globo.json`, ou rodar `cargo run --release -- --benchmark-globo`. A razão deve ficar perto de 0,3.
6. Conferir que os outros modos seguem iguais, por exemplo `cargo run` e `cargo run -- --carrinho`.

## Desfecho e Validacao Real

- **Critérios automáticos:**
  - 0 (`cargo test globo`), 1 (`cargo test`), 2 (benchmark do globo em release), 3 (ADR) e 4 (`verificar`) evidenciados no mentor;
  - gates tipos, lint, testes e build aprovados.
- **Revisão leve:** registrada com 4 achados.
  - Para a F5 (`TASK-RF-028`): a folga entre a ponta da haste e a parede, e a mistura que sobe menos que no vídeo.
  - Como dívida: a fase larga das fronteiras forma por forma, e as pás planas na física.
- **Conferência visual antes da validação:** por captura de tela automática (`--captura`). Ela pegou os acentos ausentes no HUD e a sombra do acrílico escurecendo as bolas; os dois foram corrigidos.
- **Validação manual (critério 5):** aprovada pelo mantenedor em 16/11/2026. Perguntado se o globo no modo `--sorteio` passou na conferência do roteiro acima, ele respondeu "Aprovo a F6a".
