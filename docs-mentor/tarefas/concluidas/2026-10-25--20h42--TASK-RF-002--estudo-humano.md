# TASK-RF-002 · Arena de quadra com gols, carrinho RC dirigível e câmera em 3ª pessoa

<!-- mentor:plano:inicio -->
## Plano aprovado (Portão 1 · 25/10/2026)

**Pedido original:** “Puxe a TASK-RF-002 para o ciclo e apresente o plano detalhado dela (arena, carrinho RC e câmera em 3ª pessoa) para aprovação.” Aprovação: “Aprovo o plano da TASK-RF-002 como apresentado.” Decisões do épico `TASK-RF-001`: modo `--carrinho` no produto, física própria do carrinho, escala 1:10.

**Problema:** antes de medir o contato da bola com o carrinho (fatia 2), validar três coisas em que só o mantenedor dá a palavra final: a escala da quadra, a sensação de dirigir o carrinho e a câmera.

**Como fica para o mantenedor:** `cargo run -- --carrinho` abre o modo novo; `cargo run` continua abrindo o protótipo de sempre, sem mudança.

### Arena
- Quadra de futsal com 40×20 m de linhas, dentro de uma sala de 44×24 m e 8 m de altura; a margem de 2 m deixa espaço para as redes atrás da linha de gol.
- Marcações: contorno, linha do meio, círculo central de 3 m e áreas.
- Dois gols de 3×2 m, com 1 m de profundidade e traves de 8 cm.
- Gol: a bola cruzando a linha inteira entre as traves e abaixo do travessão soma no placar do HUD.
- Limites desta fatia: a bola ainda atravessa as traves, a rede e o carrinho (fatia 2), e o HUD avisa; o produto não tem material de piso de madeira, então a quadra usa o “rígido” existente.

### Carrinho RC (padrão 1:10)
- Cerca de 0,45×0,20×0,12 m, 1,5 kg, entre-eixos de 0,26 m, rodas de 66 mm.
- Velocidade máxima de ~10 m/s (36 km/h), aceleração de ~6 m/s², direção até ~26°.
- Física própria em f64: corpo rígido no plano com modelo de bicicleta (aderência linear dos pneus até o limite de atrito, μ≈0,9), motor, freio, ré, arrasto e resistência ao rolamento. Abaixo de ~0,5 m/s usa o modelo cinemático, para evitar a singularidade do ângulo de deriva com o carrinho parado.
- O carrinho bate nas paredes e é devolvido com amortecimento.
- Visual: carroceria e rodas que giram com a velocidade; as dianteiras viram com a direção.
- Os números são hipóteses iniciais, ajustadas pela sensação do mantenedor.

### Câmera em 3ª pessoa (própria)
- Atrás e um pouco acima do carrinho (~1,6 m de distância, 0,55 m de altura).
- Mira um pouco à frente da direção de movimento, segue com mola amortecida e não atravessa paredes nem o piso.
- Botão direito do mouse arrastado gira a câmera; a roda ajusta o zoom de 0,8 a 8 m; depois de 2 s sem mexer o mouse, volta para trás do carrinho.
- O carrinho é desenhado com interpolação entre passos, como a bola do protótipo, para a câmera não tremer.

### Controles
`W`/`↑` acelera; `S`/`↓` freia e depois dá ré; `A`/`D` ou `←`/`→` viram; `Espaço` é freio de mão. `K` lança a bola do centro para um gol, para testar bola e gol enquanto não há contato. `B` troca a bola (padrão: futsal). `R` reinicia carrinho e bola; `P` pausa; `C`, `-` e `+` controlam a velocidade, como no protótipo. HUD: FPS, velocidade em km/h, escala de tempo, placar, bola e controles.

### O que muda, arquivo por arquivo
1. `src/physics/rc_car.rs` (novo): modelo do carrinho em f64, sem Bevy (parâmetros, estado, entrada, passo, colisão com as paredes), com testes.
2. `src/physics/mod.rs`: `pub mod rc_car;`.
3. `src/carrinho/mod.rs` (novo): monta o app do modo (janela 1480×920, física a 240 Hz, diagnóstico de FPS), entrada, passo fixo do carrinho e da bola (4 subpassos, `step_single_ball`), interpolação e HUD.
4. `src/carrinho/arena.rs` (novo): dimensões, planos da arena, malhas da quadra e dos gols, detecção de gol (função pura testada).
5. `src/carrinho/camera.rs` (novo): a câmera, com a matemática em funções puras testadas.
6. `src/main.rs`: argumento `--carrinho` e texto de ajuda; reaproveita a câmera lenta e os atalhos da `TASK-BG-001`.
7. `README.md`: seção do modo carrinho, com comando e teclas.

Sem dependência nova; `Cargo.toml` e `Cargo.lock` não mudam.

### Critérios de aceite
0. Os gates do produto passam.
1. Testes do carrinho: acelera até a velocidade máxima sem passar dela; freia sem andar de ré sozinho; em baixa velocidade, o raio de curva bate com o geométrico (L/tan δ, tolerância de 10%); para sozinho sem entrada; não sai da arena; sem NaN em 1/16x.
2. Testes da arena e da câmera: gol detectado só dentro da boca; câmera atrás do carrinho e sempre dentro da arena.
3. Regressão: o benchmark sem janela do produto continua com os relatórios idênticos aos commitados.
4. Validação manual: escala da quadra e dos gols, dirigibilidade, câmera suave e sem atravessar paredes, gol com `K`, câmera lenta no modo, ~120 FPS.

### Riscos
A sensação de direção é subjetiva e deve pedir rodadas de ajuste; a câmera pode incomodar se a mola for rígida demais; o `main.rs` já é grande, e o modo novo fica fora dele, que só ganha a escolha do modo.

### Alternativas consideradas
Crates de câmera prontas: `bevy_third_person_camera` 0.4.0 depende de Bevy 0.18 e `smooth-bevy-cameras` 0.14.0 de Bevy 0.16, incompatíveis com o Bevy 0.20 do projeto (verificado nos manifestos em 25/10/2026). Física do carrinho: veículo de engine (Avian), descartado no épico; carrinho cinemático, descartado porque a massa importa.

### Registro do mentor
- **Proporcionalidade:** pediram quadra com gols, carrinho RC e câmera boa; proponho 4 arquivos novos e 3 editados, todos testados e sem dependências. O modelo de pneus é o mínimo para massa e material fazerem sentido na fatia 2.
- **Decisões aplicáveis:** `bevy.md` (física a 240 Hz, interpolação e física pura em `src/physics`), `rust.md` (f64, sem alocação no laço, `clamp`), ADR do Bevy 0.20 (sem dependências), `port-oop-to-bevy-ecs` (componentes e sistemas) e `bevy-ball-physics` (a bola usa o solver como está).
- **Habilidades:** `port-oop-to-bevy-ecs`, `ui-design`, `test-design` e `bevy-ball-physics`. Dinâmica veicular não tem skill; fica documentada no código e nesta tarefa.
- **Avaliação:** tamanho G pela contagem de arquivos (7); complexidade moderada, dominada pela validação; perfil geral de alta capacidade, esforço médio-alto. Esforço registrado da fatia corrigido de M/M para M/G.
- **Varredura obrigatória:** nada novo.
<!-- mentor:plano:fim -->

## Revisão 2 aprovada · o modo carrinho roda os sistemas do principal · 25/10/2026

**Por que:** na validação, o mantenedor apontou que a bola do modo carrinho era outra (uma esfera lisa, sem os anéis e gomos do principal), que ela não era alcançável pelo carrinho e pediu uma tecla para usar, no carrinho, os mesmos comandos de lançamento do principal, com o carrinho parado onde ficou: “Com isso, vc é forçado a usar a mesma fisica do principal, pq não faz sentido recriar diferente.” Apontou também que só a bola de futebol de campo é necessária e que o código existente deve ser aplicado em vez de recriado. A revisão do código tinha achado que a bola rolando atravessa as paredes (no carrinho e, num experimento sem janela, também na sala do principal); o mantenedor pediu que nenhuma correção afete o modo principal. Aprovação: “Aprovo a revisão da RF-002 reutilizando os sistemas do modo principal, com Enter trocando entre carrinho e lançador.”

**O que muda:**
- O modo carrinho passa a ser o mesmo conjunto de sistemas do modo principal, com o `RoomSimulationState` na medida da arena (44×8×24 m) e a bola de futebol de campo, mais o carrinho por cima. Reaproveitados sem cópia: `ActiveBall` e `step_physics_fixed` (física, escala de tempo e pausa), a montagem visual da bola, `interpolate_ball_visuals`, `handle_calibration_inputs` (todos os comandos de lançamento), `handle_character_shortcuts`, `draw_room_and_trajectory_gizmos` (arestas da sala, régua, sombra, trilha, vetores e prévia), `update_hud_text` e `update_orbit_camera`.
- `src/main.rs`, sem mudança de comportamento: o trecho de `setup_scene` que monta a bola vira `spawn_active_ball`, chamada pelo próprio `setup_scene`; campo `autosave_enabled` no `RoomSimulationState`, verdadeiro por padrão, para o carrinho não sobrescrever os arquivos versionados de `telemetry/`.
- `Enter` alterna entre dirigir e lançar; o carrinho fica onde foi deixado. Dirigindo: câmera em 3ª pessoa e HUD do carrinho. No lançador: câmera e HUD do principal.
- Regra da arena depois das teclas do principal: sala na medida da arena, sem céu aberto, e posição de lançamento dentro dela (neutraliza `T`, `9` e os presets de 15 e 35 m).
- `C`, `-`, `+` e `P` usam a mesma escala e a mesma pausa do principal; bola e carrinho desaceleram juntos.
- O placar conta um gol uma vez só até a bola voltar à quadra.
- Saem a esfera lisa, a bola própria, o `K` e a troca de bola própria.
- Fica para a fatia 2 (TASK-RF-003): o carrinho bater nas traves e o contato carrinho–bola.

**Comportamento esperado e não corrigido:** com a física do principal, uma bola que chega rolando à parede a atravessa; quando chega no ar, quica. Se o mantenedor confirmar na arena, vira uma tarefa própria para o solver compartilhado.

**Critérios novos:** a regra da arena desfaz céu aberto, troca de tamanho e posição fora; um lançamento do principal contra o gol conta um único gol; o modo principal não muda (benchmark idêntico e conferência visual pelo mantenedor); no carrinho, `Enter` alterna os modos, o lançador tem os comandos e o HUD do principal e a bola é igual à do principal.

## Decisoes tomadas
- Modelo do carrinho em `src/physics/rc_car.rs`, em f64 e sem Bevy: velocidades no referencial do corpo, pneu linear saturado no limite de atrito por eixo, direção com velocidade de servo e limite que cai com a velocidade (metade a 8 m/s), freio e rolamento aplicados sem inverter o sentido, e piso de 0,5 m/s no denominador do ângulo de deriva para a transição com o carrinho parado.
- `S` freia enquanto o carrinho anda para a frente acima de 0,3 m/s e só depois engata a ré (e `W` o inverso), como num carrinho RC com ESC.
- Câmera própria: as crates `bevy_third_person_camera` 0.4.0 e `smooth-bevy-cameras` 0.14.0 dependem de Bevy 0.18 e 0.16.
- O modo reaproveita `toggle_slow_motion` e `apply_character_shortcuts` da TASK-BG-001 pelo módulo raiz, sem mover código.
- HUD em ASCII, como o do protótipo.
- Revisão 2: a bola, o lançador, a prévia, o HUD e a câmera do lançador são os sistemas do simulador principal, registrados no app do modo carrinho (`crate::step_physics_fixed`, `crate::handle_calibration_inputs` etc.); a montagem visual da bola foi movida para `spawn_active_ball` sem alteração (diff do bloco movido: 202 linhas idênticas).
- Revisão 2, desvio do texto aprovado: o carrinho segue a mesma escala de tempo do principal, mas não a mesma pausa. No principal, `paused` também marca a bola armada à espera do Espaço (início e `R`); se o carrinho seguisse essa pausa, travaria toda vez que uma bola fosse armada. Dirigindo, `P` pausa carrinho e bola; no lançador, `P`, `R` e Espaço são do principal e valem só para a bola.

## O que nao foi feito, e por que
- Contato da bola com o carrinho, as traves e a rede: é a fatia 2 (TASK-RF-003); o HUD avisa.
- Telemetria JSONL de desempenho no modo: o módulo do protótipo depende do estado da sala; o HUD mostra o FPS do diagnóstico do Bevy.
- Piso de madeira: o produto não tem esse material; a quadra usa o rígido.

## Testes de descoberta
- Dois testes do carrinho falharam na primeira rodada por cenário, não por modelo: a ré de 4 s a partir de x = -20 m chegava à parede de trás (o teste passou a começar no centro), e o rebote na parede era comparado com a velocidade do passo anterior, sem a aceleração do motor no passo do choque (o teste ganhou essa margem).
- Suíte: 41 testes (8 do carrinho, 4 da arena e 3 da câmera novos). Clippy sem avisos. Benchmark headless com os 10 relatórios idênticos aos commitados. O modo abriu e fechou sem erro numa execução curta.
- Revisão leve, depois da primeira validação: reproduzindo o chute de teste sem janela, a bola entrou no gol, atravessou a rede e a parede da sala (x = 22 m) e parou em x = 46 m. Causa no solver: com a bola rolando (`is_grounded`), `step_single_ball` só calcula o rolamento e retorna antes de testar paredes e teto. Experimento sem janela na sala padrão do principal (6×8 m): bola lançada no ar a 8 m/s bate e volta (x máximo 2,92 m com a parede em 3,00 m), mas depois rola até a parede oposta e sai (x final -9,18 m); bola rolando a 3 m/s atravessa e para em x = 5,25 m. O mantenedor, que sempre testa lançando contra a parede, pediu que nenhuma correção afete o modo principal; não corrigido, registrado para uma tarefa própria se ele confirmar na arena. Confirmado pelo mantenedor em 25/10/2026, nos dois modos: “quando a bola está tocando o chão, ela não colide com a parede, ela só colide com a parede se tiver voando […] independente de estar girando ou não”.
- Revisão 2: 45 testes; novos `carrinho::tests` (arena começa com futebol de campo sem autosave nem céu aberto; regra da arena desfaz `T`, `9` e preset de 35 m; trava do placar; lançamento do principal contra o gol conta um único gol). Benchmark idêntico; os dois modos abriram e fecharam sem erro; `telemetry/` versionado intacto.

## Aprendizados
- Antes de criar algo num modo novo, ler por inteiro o que o modo principal já tem: a primeira versão recriou bola, lançamento e HUD de forma simplificada, e o mantenedor apontou; a revisão 2 passou a registrar os próprios sistemas do principal no app do modo carrinho.
- Itens privados da raiz do crate (`fn` em `main.rs`) são visíveis para módulos filhos: dá para reaproveitar sistemas do principal sem torná-los públicos nem movê-los.
- No principal, `paused` também significa “bola armada à espera do Espaço”; quem reaproveita a pausa precisa separar os dois sentidos.
- Bola em contato com o chão atravessa as paredes no solver compartilhado; os testes visuais de lançamento contra a parede (no ar) não pegam esse caso.

## Roteiro Sugerido de Validacao Manual (Usuario)
Revisão 2 (substitui o roteiro anterior nos itens de bola e lançamento):
1. Modo principal: `cargo run`, confira a bola de futebol de campo (anéis e gomos), troque as bolas com `B` e faça um lançamento; tudo igual a antes.
2. `cargo run -- --carrinho`: a bola é a mesma de futebol de campo do principal.
3. `Enter` muda para o lançador: HUD, câmera (`A`/`D`, `PageUp`/`PageDown`, `8`) e comandos do principal; lance contra um gol com `Espaço` e veja o placar contar uma vez; `T` e `9` não tiram as paredes.
4. `Enter` volta ao carrinho, que está onde ficou; dirija com a bola armada à espera do lançamento.
5. Observe se uma bola que chega rolando à parede a atravessa (comportamento do solver compartilhado, não corrigido).

Roteiro original:
1. Na raiz, `cargo run -- --carrinho`.
2. Escala: a quadra e os gols parecem do tamanho certo para um carrinho de ~45 cm? O carrinho parece um RC 1:10?
3. Direção: `W` acelera até ~36 km/h, `S` freia e depois dá ré, `A`/`D` viram, `Espaço` trava. As curvas e a velocidade parecem as de um carrinho RC?
4. Câmera: segue atrás e um pouco acima sem tremer, não atravessa as paredes ao encostar nelas; botão direito arrastado gira, a roda aproxima e afasta, e depois de 2 s ela volta para trás.
5. Gol: `K` lança a bola para um gol; o placar soma e aparece “GOL”. `K` de novo lança para o outro lado.
6. `C`, `-` e `+` mudam a velocidade da simulação; `B` troca a bola; `R` reinicia; `P` pausa.
7. FPS no HUD perto de 120.

## Desfecho e Validacao Real
O modo `cargo run -- --carrinho` abre uma quadra de futsal de 40×20 m numa sala de 44×24×8 m, com gols de 3×2 m, um carrinho RC 1:10 de plástico (1,5 kg) com física própria em f64 e câmera em 3ª pessoa. A bola de futebol de campo roda com os sistemas do simulador principal (física, visual, lançador, prévia, HUD e câmera do lançador); `Enter` alterna entre dirigir e lançar, com o carrinho parado onde ficou. Uma regra da arena mantém a sala e a posição de lançamento dentro da quadra; o placar conta um gol uma vez; o modo não grava em `telemetry/`.

Validação do mantenedor: na primeira rodada, escala, direção, câmera, gol, câmera lenta e FPS aprovados; na revisão 2, modo principal igual, `Enter` alternando, lançador com comandos e HUD do principal, mesma bola e gol contando uma vez. O mantenedor confirmou nos dois modos que a bola em contato com o chão atravessa as paredes (defeito do solver compartilhado, fora desta fatia, para tarefa própria).

Armadilhas: dois testes do carrinho falharam por cenário (ré até a parede, margem do motor no choque); a bola própria da primeira versão escondia o defeito das paredes porque saía pelo fundo do gol, fora do enquadramento; a pausa do principal tem dois sentidos; a máquina não tem o `cargo` no `PATH` dos shells não interativos.

Desvio registrado: o carrinho segue a escala de tempo do principal, mas tem pausa própria (dirigindo, `P` pausa tudo; no lançador, `P`, `R` e Espaço valem só para a bola).

Gates: tipos, lint, testes (45) e build aprovados por `node mentor.mjs task gates TASK-RF-002`. Benchmark headless com os 10 relatórios idênticos aos commitados. Critérios 0–7 evidenciados; revisão leve com 3 observações (traves e contato na fatia 2, cópia de estilo do HUD, defeito das paredes para tarefa própria).

Varredura obrigatória: segurança, nada novo (`RUSTSEC-2026-0344` segue sem decisão); dados pessoais, nada; performance, ~120 FPS no modo; requisitos, o RF-3 avança com a arena, o carrinho e a câmera, e o defeito das paredes contradiz o que o épico previa para esta fatia (registrado para tarefa própria); gates, executaram de fato.

```json mentor:memoria
{
  "resultado": "Modo --carrinho: quadra 40x20 com gols, carrinho RC 1:10 com física própria e câmera em 3ª pessoa, e a bola de futebol de campo com os sistemas do principal; Enter alterna dirigir e lançar.",
  "aprendizados": [
    "Reaproveitar os sistemas do principal registrando-os no app do modo novo, em vez de recriar bola, lançador e HUD.",
    "A pausa do principal também marca a bola armada; o carrinho precisa de pausa própria.",
    "Bola em contato com o chão atravessa as paredes no solver compartilhado (confirmado pelo mantenedor nos dois modos)."
  ],
  "limites_conhecidos": [
    "O carrinho atravessa a bola e as traves até a TASK-RF-003.",
    "Piso usa o material rígido existente; não há madeira.",
    "Parâmetros do carrinho são hipóteses iniciais, aprovadas na sensação do mantenedor."
  ]
}
```
