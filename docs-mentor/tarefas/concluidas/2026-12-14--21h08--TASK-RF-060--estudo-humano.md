# TASK-RF-060 · Bevy com 1 a 7 globos em linha reta no modo de simulação de sorteio (limite no app, no registro e nos placares, tecla 7), com a pose (posição e giro) de cada globo só no desenho (ADR-011); anel e arco medidos e guardados como opção de teste --arranjo para a TASK-RF-061

## Plano aprovado (Portão 1, 14/12/2026)

### Origem

No Portão 1 da TASK-RF-059 o mantenedor pediu medir primeiro quanto espaço ocupam 10 mesas de globo,
para saber o caminho da câmera: ele sugeriu um círculo contornando por fora, mas poderia ser um arco.
A 060 passou a vir antes da 059, que é dimensionada pelas medidas desta tarefa.

### O que o código mostrou

- Os globos só se deslocam em X: `InstanciaGlobo` tem `deslocamento_x`. A física roda nas coordenadas
  do globo e o desenho soma `Vec3::X * deslocamento_x` às bolas, à raiz do globo, às peças, aos
  colisores e à câmera da mesa (PiP), em 12 lugares de `mod.rs` e `placar_tv.rs`. Anel ou arco
  exigem também o giro: trocar por uma pose (posição + giro) aplicada só no desenho. A física e o
  digest não mudam; o registro não guarda posição.
- `MAX_GLOBOS = 6` é o tamanho dos vetores de placar e TVs, o limite do `registro.rs` e do
  `--globos`; as teclas 1 a 6 iniciam cada globo e o Q diz "até 6".
- Os cards de placar ficam numa coluna à direita (top 182 px): 10 não cabem numa coluna.
- Já existem `--sem-estudio`, `--globos N` e `--captura arquivo.png`: dá para testar as 10 mesas com
  o estúdio desligado e capturar sem operador.
- Mesa com globo, medida no `globo_stresa_th.glb` com a hierarquia de nós: 0,82 m × 1,10 m no chão
  (TV e câmera da mesa dentro) e 2,07 m de altura.

### Onda 1 · medir antes de decidir

1. Pose por globo: `deslocamento_x` vira `Transform` (posição + giro) nos 12 lugares; a linha de 1 a
   6 não muda.
2. `MAX_GLOBOS = 10`: vetores de placar e TV, `registro.rs`, `--globos`.
3. Dois arranjos para 7 a 10, escolhidos por `--arranjo anel|arco`:
   - anel: globos num círculo virados para fora, câmera dando a volta por fora em círculo;
   - arco: globos num arco virados para o centro (anfiteatro), câmera indo e voltando num arco na
     frente.
   Raio, altura e velocidade da câmera ajustáveis por linha de comando para o teste.
4. Câmera do arranjo: F4 com 7+ globos segue o caminho.
5. Testes que medem: mesas não se encostam (folga mínima); os 10 globos inteiros no quadro em 72
   pontos do caminho da câmera, fora da coluna de placares (projeção das caixas na câmera, sem
   janela); área ocupada e raio livre que a câmera precisa calculados pelos testes.
6. Capturas para o mantenedor: anel e arco com 10 globos, estúdio desligado, câmera em 4 pontos do
   caminho, e a tabela de medidas de cada arranjo.

Ponto de decisão: o mantenedor escolhe anel ou arco pelas capturas; isso fecha a onda 1. Se a escolha
mudar o que vem depois, volta a planejar.

### Onda 2 · depois da escolha

- O arranjo escolhido vira o padrão de 7 a 10 (o outro e a opção `--arranjo` saem ou ficam, como o
  mantenedor quiser).
- Placares em duas colunas a partir de 7 (`multi_globo.rs`, cards).
- Teclas 7, 8, 9 e 0 iniciam os globos 7 a 10; Q "até 10" (`atalhos.rs`, `mod.rs`).
- Medidas para a 059: achado na ficha da 059 com o arranjo, o raio, a área ocupada, o caminho e a
  altura da câmera e o raio livre necessário.
- Documentação: ficha do modo (`Globo de sorteio.md`, `Sala de bolas.md`) e a linha do README.

### Arquivos

| Arquivo | O que muda |
|---|---|
| `src/sorteio/multi_globo.rs` | limite 10, arranjos, enquadramento, cards em 2 colunas, testes de encaixe e quadro |
| `src/sorteio/mod.rs` | pose nos 12 lugares, `--arranjo`, câmera do arranjo no F4, teclas 7 a 0 |
| `src/sorteio/placar_tv.rs` | câmera da mesa com a pose, vetores de 10 |
| `src/sorteio/registro.rs` | limite 10 |
| `src/sorteio/atalhos.rs` | teclas novas |
| `docs-mentor/decisoes/…ADR-011…` | novo: física nas coordenadas do globo, pose só no desenho; as engines da 021 copiam |

Proporcionalidade: a tarefa é Strict (vários módulos) e pede ADR; a ADR tem uma página. Dependências
novas: nenhuma.

### Riscos

- FPS: 10 globos × 60 bolas a 240 Hz pesam na CPU, e até 10 câmeras de mesa podem abrir juntas. O
  mantenedor mede pelo botão Medir; se pesar, limitar os PiPs abertos é decisão dele.
- TASK-SPIKE-022 ainda não começou; se começar em paralelo, mexe no mesmo `mod.rs`.
- Teclas 1/2/3 trocam o preset no modo de benchmark da 022; 7 a 0 não conflitam.

### Avaliação

M humano / G IA, complexidade alta (acoplamento física local ↔ desenho ↔ câmeras ↔ placares; "todos
no quadro" é geometria de câmera). Modelo de maior capacidade, effort alto. ADR-008 (física e
determinismo intactos), ADR-009 (documentação). Habilidades: `port-oop-to-bevy-ecs`,
`physics-test-validator`.

## Decisoes tomadas
- **Pose como `Transform`** em `InstanciaGlobo::pose` (ADR-011): a raiz da cena, as bolas, os
  colisores e a câmera da mesa passam por `pose.transform_point` e `pose.rotation`. Peças móveis e
  giratórias são filhas da raiz e herdam a pose sozinhas.
- **Geometria calculada uma vez por mudança** (`geometria_do_arranjo`, guardada no estado): o raio do
  anel, o passo e o raio do arco saem por bisseção, e a distância da câmera por busca de 5 em 5 cm,
  conferindo os 72 pontos do caminho. Recalcular a cada quadro custaria caro.
- **Janela útil da tela** (`JANELA_UTIL_NDC`): x de −0,97 a 0,58 (à direita fica a coluna de
  placares, ~300 px; na onda 1 era 0,40, para duas colunas, que saíram com o limite de 7), y de −0,78
  a 0,85 (barras de cima e de baixo). A câmera do arranjo desvia o
  alvo para a direita para os globos ficarem no meio dessa janela.
- **Sem estúdio, sem parede:** o limite fixo de 5,65 m da câmera só vale com o estúdio ligado; sem
  ele, a câmera do arranjo vai até onde precisa. A RF-059 troca o limite pelo tamanho do estúdio novo.
- **Mexer na câmera tira a câmera do caminho** (mouse, A/D, setas, roda, F1–F3); F4 volta ao caminho.
- **Arco com abertura máxima de 150°** para o máximo de globos (mais que isso, as pontas ficam de lado
  para a câmera) e o mesmo raio para qualquer quantidade; a câmera do arco vai e vem ±20°.
- **Replanejamento de 14/12/2026, depois das capturas da onda 1** (o mantenedor): o modo de
  simulação de sorteio é o foco, e o limite é **7 globos em linha reta**, com a interface de cada
  globo; mais que isso, os resultados não cabem na tela. A linha de 7 cabe no estúdio de hoje (o
  palco foi feito para 7 mesas). O estúdio nunca limita as opções: acima de 7, sem estúdio, em anel
  ou arco, quando existir o estúdio dinâmico (TASK-RF-061, futuro). "Mantenha o código, eu quero
  simplificar pra ter o mínimo decente sem trabalho": anel e arco ficam no código, fora da
  interface, só por `--arranjo anel|arco` (de 3 a 7 globos; com 1 ou 2 é sempre linha).
- **Enquadramento da linha de 7 (F4):** achado pela mesma conta do teste de quadro, com a câmera
  dentro da parede de 5,65 m: alvo em x = 0,90, inclinação 0,04, distância 5,50 m e o FOV do 6
  (58°). O FOV agora depende do arranjo (`fov_vertical_para_globos(n, arranjo)`).

## O que nao foi feito, e por que
- **8 a 10 globos, duas colunas de placares, tecla e botão de arranjo:** saíram com o limite de 7
  (decisão do mantenedor). Acima de 7, sem estúdio, fica para a TASK-RF-061.
- **Medidas para a 059:** não precisam mais; a 059 ficou só com o chão nivelado, e o estúdio maior
  foi para a RF-061, com as medidas da onda 1 anotadas na ficha dela.
- **Globo 1 atrás do painel [G]:** o painel de gráficos abre por padrão e cobre a primeira mesa da
  linha de 7 (e já cobria parte da de 6). A janela útil não desconta o painel, porque ele é de
  ajuste e fecha com `G`; caber os 7 com o painel aberto pediria a câmera além da parede.

## Testes de descoberta
- **O enquadramento de 1 e 2 globos não passa na conta de "mesa inteira no quadro":** é mais
  fechado de propósito, no globo. O teste `enquadramento_da_linha_mostra_todos_os_globos` cobre de 3
  a 7 e confere que o enquadramento de 6 não mostra os 7 (a conta discrimina).
- **Anel e arco com 1 ou 2 globos** ficam na linha (`linha_ate_7_globos`).

## Aprendizados
- Medir antes de desenhar o estúdio mudou a decisão: as capturas com 10 mesas mostraram que o
  resultado de tantos globos não cabe na tela, e o limite ficou em 7.
- `cargo test medidas_dos_arranjos -- --ignored --nocapture` imprime a tabela do anel e do arco; é o
  ponto de partida da RF-061.
- Para rodar o binário direto (capturas), `BEVY_ASSET_ROOT=$PWD`, ou ele não acha os assets.

## Roteiro Sugerido de Validacao Manual (Usuario)
Pronto para testar: 7 globos em linha, tecla 7, Q até 7; anel e arco por `--arranjo`.

1. `cargo run --release --manifest-path <worktree>/Cargo.toml -- --sorteio --globos 7`: feche o
   painel com `G`, aperte `F4` e confira os 7 globos inteiros à esquerda da coluna de placares.
2. `Espaço`: os 7 sorteiam; os 7 cards cabem acima da barra de baixo. A tecla `7` reinicia só o 7.
3. Comece com 1 globo e aperte `Q` seis vezes: para em 7/7; `E` volta.
4. `--arranjo anel --globos 7` e `--arranjo arco --globos 7`: os globos em anel e em arco, a câmera
   contornando; mexer no mouse tira a câmera do caminho e `F4` devolve.
5. `--reproduzir`: um sorteio de 7 globos se reproduz igual (o arranjo não entra no registro).

## Desfecho e Validacao Real
- **Onda 1 (até 10 globos, sem estúdio):** capturas do anel e do arco de 7 e de 10 em
  `.mentor-saidas/rf-060-arranjos/`. Anel de 7: raio 1,78 m, câmera a 5,85 m; anel de 10: 2,29 m e
  6,70 m; arco de 150° com 7: câmera a 9,30 m; com 10: ~11,9 m. Vendo as capturas, o mantenedor fixou
  o limite em 7 em linha.
- **Onda 2 (7 em linha, com estúdio):** captura `linha-7-com-estudio.png` (`--globos 7 --semente 1
  --iniciar`, 20 s). Os 7 globos sorteiam, os 7 cards cabem na coluna acima da barra de baixo (7/7),
  FPS 53 com os 7 globos e 420 bolas. O painel [G], aberto por padrão, cobre a mesa 1 (ver "O que não
  foi feito").
- **Armadilha de ambiente:** o binário rodado direto não acha os assets sem `BEVY_ASSET_ROOT=$PWD`.
- **Gates (14/12/2026, `node mentor.mjs task gates TASK-RF-060`):** tipos, lint, testes (175 do
  binário, 2 ignorados de medida), build e determinismo, todos aprovados; logs em
  `docs-mentor/.evidencias/logs/TASK-RF-060-*`.
- **Validação manual pelo mantenedor:** pendente; roteiro acima.
