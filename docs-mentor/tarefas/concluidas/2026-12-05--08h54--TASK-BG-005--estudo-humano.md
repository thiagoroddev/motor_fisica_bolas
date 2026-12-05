# TASK-BG-005 · Câmera lenta do sorteio altera o resultado: manter passo fixo e reduzir só a frequência de passos

## Problema

A câmera lenta (`[C]`) multiplicava o dt da física por `0,25` em `passo_fixo` (`src/sorteio/mod.rs`). Passos menores dão uma integração numericamente diferente; o caos do globo amplifica a diferença e o sorteio termina com outras bolas. A mesma semente precisa dar o mesmo sorteio em qualquer velocidade de exibição, principalmente se o jogo for para a web, onde quem assiste não pode influenciar o resultado.

**Problema canônico:** passo fixo desacoplado da escala de tempo ("Fix Your Timestep!", Glenn Fiedler). Determinismo exige dt constante; a escala de tempo muda só **quantos** passos rodam por segundo, nunca o **tamanho** de cada um.

## Plano aprovado (Portão 1)

### O que muda (só `src/sorteio/mod.rs`)

1. **`passo_fixo`:** o dt deixa de multiplicar por `escala_tempo`; o passo é sempre `1/240 s` em 4 subpassos.
2. **Tecla `[C]`:** passa a desacelerar o relógio virtual do Bevy (`Time<Virtual>::set_relative_speed_f64`). Em câmera lenta rodam 60 passos fixos por segundo em vez de 240, todos do mesmo tamanho. A interpolação visual existente (`overstep_fraction`) mantém a animação suave. Isso fica numa função pequena, `alternar_camera_lenta`, chamada por `teclas` e pelo teste. O campo `escala_tempo` continua existindo só para o texto "câmera lenta 0,25×".
3. **`orbitar_camera` e `capturar_e_sair`:** passam a usar o relógio real (`Time<Real>`), para a câmera não andar 4× mais devagar na câmera lenta. Áudio, placar e métricas já usam o relógio real.

### Critérios de aceite

| # | Critério | Prova |
|---|---|---|
| 1 | Mesma semente, com e sem câmera lenta ligada no meio da mistura, dá as 60 bolas em posições idênticas bit a bit após o mesmo número de passos | `src/sorteio/mod.rs > camera_lenta_nao_altera_a_trajetoria`, visto vermelho antes da correção |
| 2 | A câmera lenta continua deixando a simulação 4× mais lenta | Mesmo teste (passos por quadro em `0,25×`) e validação manual |
| 3 | A câmera move na velocidade normal durante a câmera lenta | Validação manual |
| 4 | Testes, lint, tipos e build verdes | `task gates TASK-BG-005` |

### Validação manual (recomendada, não bloqueia por ser protótipo)

1. `cargo run --release -- --sorteio --semente 123`, `Espaço`, anotar as 6 bolas.
2. Reabrir com a mesma semente, apertar `C` algumas vezes durante a mistura: as 6 bolas têm que ser as mesmas.

### Alternativas consideradas

- **Relógio virtual do Bevy (escolhida):** mecanismo nativo do motor, poucas linhas.
- **Acumulador próprio de passos:** refaria à mão o que o `FixedUpdate` já faz.
- **Gravar a trajetória e reproduzir em câmera lenta:** resolve, mas exige buffer de replay; grande demais para o problema.

**Proporcionalidade:** pediram corrigir a câmera lenta do sorteio; proponho 1 arquivo, cerca de 20 linhas e 1 teste.

**Avaliação:** esforço P/P, complexidade baixa; dimensão dominante é a validação discriminatória (provar igualdade bit a bit).

**Decisões aplicáveis:** `DIR-ADR-005-01` e `DIR-ADR-006-01` (passo de cena e micro-passos do solver próprio) não mudam: o solver continua recebendo o mesmo dt de sempre.

### Fora do escopo

O mesmo padrão (dt multiplicado pela escala de tempo) existe no modo interativo (`src/main.rs:1353`, onde `-`/`+` também **aumentam** o dt), no carrinho (`src/carrinho/mod.rs:505`) e na biomecânica (`src/biomecanica/flight.rs:405`, que integra com o tempo do quadro, sem passo fixo). Impacto menor, porque não há sorteio a reproduzir; candidato a tarefa própria.

## Desfecho e Validação Real

### O que foi feito

- `alternar_camera_lenta` alterna `escala_tempo` e chama `Time<Virtual>::set_relative_speed_f64`; `teclas` ganhou o parâmetro `ResMut<Time<Virtual>>`.
- `passo_fixo` usa `time.delta_secs_f64()` do `Time<Fixed>` puro (`1/240 s`).
- `orbitar_camera` lê `Res<Time<Real>>`.
- Teste `camera_lenta_nao_altera_a_trajetoria`: app mínimo (`MinimalPlugins`, `TimeUpdateStrategy::ManualDuration(1/60 s)`, `Time<Fixed>` a 240 Hz, 1 globo com `--semente 7` já disparado) roda até o passo 480 e fotografa os bits de `pos` das 60 bolas. Uma segunda execução liga a câmera lenta no passo 120 e roda até o mesmo passo 480. Também mede os passos em 40 quadros a `0,25×`.

### Desvio do plano

- **`capturar_e_sair` ficou no relógio virtual.** Ao abrir o código, `captura.segundos` marca um momento da **simulação** (a captura automática tira a foto em `t` segundos de física), e a captura automática não usa câmera lenta. Trocar para o relógio real mudaria o momento da foto em máquinas lentas, por causa do limite de `1/30 s` por quadro no relógio virtual.

### Evidência TDD

- Refactor neutro primeiro (`alternar_camera_lenta` só alternando `escala_tempo`), para o teste compilar.
- **Vermelho** (`task gate TASK-BG-005 testes`, 220 passaram e 1 falhou): `a câmera lenta mudou a posição das bolas no passo 480`. Numa execução isolada anterior, a medição de passos mostrou `160` passos em 40 quadros, onde deveriam ser cerca de 40: a câmera lenta antiga rodava os 240 passos por segundo, só que menores.
- **Verde** depois da correção: as fotos são idênticas bit a bit e a contagem fica na faixa de 38 a 42.

### Armadilhas e aprendizados

- A comparação precisa ser no **mesmo passo**, não no mesmo quadro: em velocidade normal cada quadro de `1/60 s` roda 4 passos, então parar "depois de N quadros" pode passar do ponto. A foto é tirada dentro do `FixedUpdate`, por um sistema ordenado depois de `passo_fixo`.
- Sistemas em `Update` que leem `Res<Time>` recebem o relógio **virtual** e desaceleram junto com a câmera lenta. Por isso a câmera orbital migrou para `Time<Real>`.
- O limite `set_max_delta(1/30 s)` do relógio virtual continua valendo e não interfere: em `0,25×` o delta virtual por quadro é menor.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-BG-005-tipos-1796470831206.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-BG-005-lint-1796470835526.log` |
| testes | APROVADO (vermelho visto antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-BG-005-testes-1796470867519.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-BG-005-build-1796470891099.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026: com `--semente 123`, as mesmas 6 bolas com e sem câmera lenta, e a câmera move na velocidade normal |

### Varredura §6

Nada encontrado nas cinco classes. O padrão repetido nos outros modos não é segurança, dado pessoal, performance, requisito contradito nem gate vazio; está registrado em "Fora do escopo" como candidato a tarefa.
