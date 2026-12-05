# TASK-BG-007 · Pino-trava desenhado 10,4 mm acima do colisor: escala e posição calculadas da malha e do colisor (RG-001-A07)

## Origem

Observação RG-001-A07 da revisão geral, confirmada pelo mantenedor com imagens: "o pino está ok, a bola atravessa um pouco só, imperceptível de longe, só melhorar se não for piorar e fazer a bola bater no vento/nada."

## Diagnóstico (medido no `.glb`)

- Nó `pino_trava`: origem em y = 0,69269 m; malha de y = 0,01382 a 0,03106 m no espaço do nó (17,24 mm), raio 2,17 mm, centro em z = 0,3364 m.
- Raio e posição em x e z batem com o colisor. **A origem do nó fica 13,82 mm abaixo da base da malha**, não no centro.
- O código esticava a peça a partir da origem (`scale.y = 25,24/17,24`) e somava +4 mm, supondo origem no centro. Resultado: pino desenhado de 0,7169 a 0,7422 m, colisor de 0,7066 a 0,7318 m. **O desenho ficava 10,4 mm acima do colisor**, e a bola, encostada no topo físico do pino, parecia atravessar os 10 mm desenhados onde fisicamente não há nada.

## Plano aprovado (Portão 1)

- `src/physics/globe.rs`: raio e meia altura do colisor viram constantes públicas, sem mudar valores.
- `src/sorteio/mod.rs`: `transformacao_do_pino` calcula escala e deslocamento a partir da faixa da malha e da altura e topo do colisor; teste que lê o `.glb`.
- Só visual: o colisor e a física não mudam, então a bola não passa a bater "no nada".

**Alternativa descartada:** corrigir a origem no Blender e reexportar (mexe no modelo do mantenedor; fora do pedido).

## Desfecho e Validação Real

### O que foi feito

- Constantes `PINO_TRAVA_RAIO_M` e `PINO_TRAVA_MEIA_ALTURA_M` em `globe.rs`, usadas pelo colisor e pelo desenho.
- `PINO_MALHA_Y_MIN_M` e `PINO_MALHA_ALTURA_M` em `mod.rs`, medidas do `.glb`; o teste `pino_desenhado_coincide_com_o_colisor` lê o arquivo, confere essas medidas e exige que base e topo desenhados coincidam com os do colisor (tolerância 0,1 mm). Se o modelo for reexportado com outra origem, o teste acusa.
- Captura com `--colisores --foco 2`: o pino desenhado fica dentro do contorno vermelho do colisor, com o topo alinhado.

### Evidência TDD

- Vermelho registrado com `--esperando-vermelho`, com a transformação antiga: "base desenhada 0.71691895 x colisor 0.70656" (os mesmos 10,4 mm medidos).
- Verde: 241 passaram, 7 ignorados.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-BG-007-tipos-1796499928835.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-BG-007-lint-1796499931221.log` |
| testes | APROVADO (vermelho registrado antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-BG-007-testes-1796499964030.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-BG-007-build-1796500053346.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026 conferiu o pino com F2 e F8: a bola encosta no topo sem atravessar o desenho |

### Roteiro de validação manual

1. `cargo run --release -- --sorteio`, `Espaço`, `F2` (câmera da catraca).
2. Quando a bola parar no pino: ela encosta no topo do pino sem atravessar o desenho.
3. Com `F8`, o contorno do colisor e o pino desenhado têm o mesmo topo.

### Varredura §6

Nada encontrado nas cinco classes.
