# TASK-RF-025 · Bola de sorteio no código, sozinha, com ficha técnica de auditoria

F2 do épico `TASK-RF-023` (simulador de sorteio de alta fidelidade). Plano do épico: `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.

## Plano aprovado no Portão 1 (15/11/2026)

O plano integral está em `plano` no `TASK-RF-025.json`. Resumo do que foi aprovado:

- **Entrega:** a bola de sorteio no código, sozinha, pelo inventário fechado do `ball-lifecycle-engineer`.
  - `src/physics/profile.rs`: `BallCategory::LotteryDraw`, as tabelas de restituição e de arrasto e `CANONICAL_LOTTERY_DRAW` com os valores da F1.
  - `src/physics/ai_calibration.rs`: os ensaios da suíte headless.
  - `src/physics/mod.rs`: o teste da categoria.
  - `src/main.rs`: flags `--bola-sorteio` e `--lottery-ball`, materiais, troca [B]/[0], telemetria e régua.
  - `README.md`.
  - O relatório `telemetry/ai_calibration_report_lottery_draw.json`.
  - A documentação tripartite em `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/`, com a ficha técnica escrita por último (D1).
- **Critérios de aceite:**
  1. teste da categoria;
  2. suíte com CALIBRATED_FIFA_PASS, score de pelo menos 90% e todos os ensaios aprovados;
  3. tripartite com os 22 campos na ficha;
  4. `cargo test` inteiro;
  5. `verificar`;
  6. revisão manual no 3D.
- **Riscos declarados:**
  - match exaustivo do enum novo;
  - ensaios sem norma com alvos derivados e declarados;
  - calibração fora das faixas da F1 vira objeção antes de mudar;
  - campos não lidos pelo solver;
  - relatório genérico sobrescrito;
  - RF-7 no fechamento.
- **Fora:** contato entre bolas (F4), globo e modo `--sorteio` (F6), textura com números e calibração contra acrílico (F5).

## Decisoes tomadas
- **Bônus de catapulta zerado só para a bola de sorteio (aprovado pelo mantenedor durante a execução, opção 1: "cada bola tem sua peculiaridade"):** `BallCondition::from_profile` em `src/physics/solver.rs` aplicava `squash_impulse_boost = 0.48` a todas as bolas. Esse ganho de restituição por amassamento representa a catapulta pneumática de bolas de ar. Na bola de sorteio, macia (amassa 24% do raio em 2 m), ele levava a restituição de 0,800 a 0,843, e os rebotes de 2 m (1,436 m) e de 10 m (6,79 m) estouravam as faixas da F1. Agora o ganho é 0 para `LotteryDraw` e continua 0,48 para as outras bolas. O `solver.rs` entrou no `plano.muda` com essa anotação.
- **Endurecimento progressivo mantido:** o solver multiplica a força de todas as bolas por `1 + 1,6 s + 4,5 s²`, com s = δ/R. Ele ficou porque tem amparo na pesquisa (esferas de borracha endurecem além de Hertz em grande deformação; Wang et al. 2025 ajustam o expoente 5/2) e os resultados ficam dentro das faixas da F1: compressão de 5,9 mm e contato de 3,07 ms em 2 m.
- **Alvos derivados declarados:** a curva por Magnus (0,34 m [0,20 a 0,57]) e a distância de parada (98 m [80 a 120]) não têm medição. Os alvos saem do próprio modelo, com faixa da incerteza física (C_rr de 0,0026 a 0,0035), e estão marcados assim no código e na ficha.
- **Câmara fria igual ao rebote normal:** o motor não aplica temperatura a bola não pressurizada, como na Super Ball.
- **Nomes:** `--bola-sorteio` (alias `--lottery-ball`), porque `--sorteio` fica para o modo do globo (D2). O slug é `lottery_draw`, no padrão em inglês das outras bolas, e o índice 9 na troca [B]/[0].

## O que nao foi feito, e por que
- **Textura com os números nas bolas:** fica para a F6 ou F7. A bola tem cor própria (amarelo-laranja) e uma cor de destaque (tinta escura dos números).
- **Zerar o bônus e o endurecimento para todas as bolas maciças (Super Ball, golfe, beisebol):** mexeria na calibração de três bolas que passam hoje; é escopo de outra tarefa. Fica registrado como achado no épico.
- **Contato bola–bola e bola–acrílico:** são da F4 e da F5.

## Testes de descoberta
- **Bônus de catapulta:** a primeira rodada da suíte mostrou que o rebote dinâmico ficava acima do que a tabela de restituição manda (0,847 contra 0,800 em 2 m). O ensaio da câmara fria, que só aplica a tabela, dava exatamente 1,280 m, e isso apontou para o bônus no solver.
- **Pico na queda de 10 m:** a suspeita de truncamento no limite rígido foi descartada. A força de cerca de 1.930 N vem do endurecimento progressivo, com deformação estimada perto de 10 mm, abaixo do limite de 13 mm.

## Aprendizados
- **Modelos pneumáticos aplicados a todas as bolas:** o solver aplica a todas as bolas dois modelos pensados para bolas de ar, a catapulta por amassamento e o endurecimento progressivo. Em bolas maciças e macias, isso aparece logo; na Super Ball, os alvos já foram calibrados com esses efeitos.
- **Câmara fria como diagnóstico:** o ensaio usa só `compute_effective_cor`, sem o contato contínuo, então isola a tabela de restituição do resto da dinâmica.
- **Heredoc com barras invertidas:** o shell desta máquina engole `\\` em heredocs, e `\\to` virou tabulação no README. Scripts com barras invertidas precisam ir para arquivo (Write) antes de rodar.
- **Fechamento no mentor:**
  - rodou com `core.quotepath=false` só no comando, por causa dos nomes acentuados da documentação;
  - a `composicao` da fatia foi preenchida no fechamento;
  - a revisão leve de task (`task revisar`) registrou dois achados sem bloqueio, os dois como dívida: o ganho por categoria dentro do solver e as faixas de rebote repetidas em quatro lugares;
  - com autorização do mantenedor, o RF-7 voltou para `pendente` depois que o `task finalizar` o marcou como implementado, com o vínculo mantido e as vistas regeneradas.
- **Ambiente:** com o Rust instalado, os quatro gates rodam de verdade (check, clippy, test, build) em menos de um minuto com o cache quente.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Rodar `cargo run -- --bola-sorteio` e conferir, na sala 3D, o tamanho (50 mm), a cor e o quique: soltando de 2 m, deve voltar a cerca de 1,25 m.
2. Trocar de bola com [B] ou [0] até a bola de sorteio e voltar, conferindo que as outras não mudaram.
3. Ler `telemetry/ai_calibration_report_lottery_draw.json` e a ficha técnica em `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/`.

## Desfecho e Validacao Real
**Resultado:** bola de sorteio no motor e no simulador 3D.
- **Suíte headless:** `CALIBRATED_FIFA_PASS`, 8 de 8, score de 95,1%. Rebote de 1,249 m em 2 m, contato de 3,07 ms, compressão de 0,593 cm, rebote de 4,82 m em 10 m, pico de 2.978 g, Magnus de 0,336 m e parada a 98,5 m.
- **Suíte inteira:** 150 testes passam, 3 ignorados, nenhuma regressão.

**Gates:** os critérios 0 a 4 foram evidenciados com o mentor. `tipos` (cargo check), `lint` (cargo clippy -- -D warnings), `testes` (cargo test) e `build` (cargo build) foram aprovados com `node mentor.mjs task gates TASK-RF-025`.

**Validação manual:** aprovada pelo mantenedor em 15/11/2026, depois de abrir o simulador 3D com `--bola-sorteio` e conferir tamanho, cores e quique. Registrada com `node mentor.mjs task validar TASK-RF-025 --aprovado`.

```json mentor:memoria
{
  "resultado": "Bola de sorteio no motor (BallCategory::LotteryDraw, CANONICAL_LOTTERY_DRAW) com valores da F1, suíte headless 8/8 a 95,1%, flag --bola-sorteio e documentação tripartite com ficha técnica por último.",
  "aprendizados": [
    "O solver aplica a todas as bolas a catapulta por amassamento (squash_impulse_boost 0.48) e o endurecimento progressivo; para a bola de sorteio, a catapulta foi zerada.",
    "O ensaio de câmara fria isola a tabela de restituição do contato contínuo e serve de diagnóstico.",
    "Alvos sem medição (Magnus, rolamento) ficam declarados como derivados do modelo."
  ],
  "limites_conhecidos": [
    "Valores dinâmicos continuam hipóteses ancoradas da F1; contato bola–bola e bola–acrílico ficam para F4 e F5.",
    "Super Ball, golfe e beisebol continuam com os modelos pneumáticos aplicados."
  ]
}
```
