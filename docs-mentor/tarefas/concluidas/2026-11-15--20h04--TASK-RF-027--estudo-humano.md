# TASK-RF-027 · Contato bola–bola geral no solver, com passo de cena para várias bolas

F4 do épico `TASK-RF-023` (simulador de sorteio de alta fidelidade). Plano do épico: `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.

## Plano aprovado no Portão 1 (15/11/2026, cerimônia Strict)

O plano integral está em `plano` no `TASK-RF-027.json`. Resumo do que foi aprovado:

- **Arquitetura: ilhas de contato.**
  - Uma bola isolada segue o `step_single_ball` de hoje, sem mudança.
  - Bolas em contato, ou ao alcance no subpasso, formam uma ilha integrada em micro-passos de cerca de 20 µs, com a força de cada par igual e oposta nas duas bolas.
  - É o padrão da DIR-ADR-003-01 (contato com corpos rígidos) estendido às bolas.
- **Entrega:**
  - a ADR `docs-mentor/decisoes/2026-11-15--contato-entre-bolas-no-passo-de-cena.md` (DIR-ADR-005-01);
  - `src/physics/ball_contact.rs` (lei do par da Pesquisa 12);
  - `src/physics/scene.rs` (cena de até 100 bolas, pares, ilhas, repouso por grupo, telemetria e benchmark);
  - extração da força de plano em `solver.rs`, sem mudar uma bola sozinha;
  - registro e testes em `mod.rs`;
  - flag `--benchmark-contato` em `main.rs`, com o relatório `telemetry/benchmark_contato.json`;
  - README e catálogo de fórmulas.
- **Critérios de aceite:**
  1. testes de cena: Hertz a menos de 5%, restituição a menos de 0,02, oblíquo simétrico, tamanhos diferentes, momento, energia, pêndulo de Newton, pilha de 60 s sem deriva acima de 1 mm e determinismo;
  2. `cargo test` inteiro;
  3. benchmark em release com 60 bolas gastando no máximo 0,5 s de CPU por segundo simulado;
  4. a ADR com DIR-ADR-005-01;
  5. `verificar`;
  6. revisão manual.
- **Método:**
  - TDD, com os testes de cena vistos falhando antes da implementação;
  - CPU medida cedo, com uma versão só de força normal;
  - micro-passo adaptativo para ilhas lentas se a medição pedir;
  - se ainda não couber no tempo real, parar e trazer as opções (P2).
- **Riscos declarados:**
  - extração do solver;
  - custo de CPU;
  - pilha tremendo ou escorregando;
  - determinismo;
  - memória por par;
  - restituição de perfis diferentes como hipótese;
  - RF-7 no fechamento.
- **Fora:** globo, barras e modo `--sorteio` (F6, com a câmera lenta); calibração do par de borracha (F5); mais de 100 bolas.

## Decisoes tomadas

- **Passo de cena com ilhas** (`src/physics/scene.rs`), conforme a ADR DIR-ADR-005-01:
  - fase larga de todos os pares, em ordem fixa;
  - a velocidade de alcance sobe até a maior da ilha, em até 4 passadas;
  - a bola isolada segue o `step_single_ball` de sempre;
  - a ilha roda em micro-passos Velocity-Verlet com planos e pares.
- **Composição de Hertz no par** (`src/physics/ball_contact.rs`):
  - cada bola deforma na proporção da flexibilidade `cᵢ = Rᵢ^(nᵢ−1)/kᵢ`, e `K = R*^(n−1)/(c₁+c₂)`;
  - duas bolas iguais dão exatamente Hertz (`E*/2`, `R/2`);
  - o primeiro rascunho dividia δ entre as bolas como molas em série com a rigidez de cada uma contra plano. Isso erra para tamanhos diferentes: em Hertz, a indentação depende do material, não do raio. Ele foi trocado antes do primeiro teste.
- **Restituição do par:** cada bola usa a própria regra do contato com plano (`return_restitution`, extraída de `ContactSpring::force` sem mudar a aritmética), ponderada pela deformação.
- **Mola tangencial com a rigidez do pico do contato:**
  - o escalonamento de Thornton na descarga fazia a pilha escorregar 1,16 mm em 10 s, porque a vibração mínima da força normal tirava força da mola a cada micro-passo;
  - com a rigidez que não desce, a deriva caiu para 0,0066 mm.
- **Torque do par em duas metades** (Velocity-Verlet também no giro): o erro do momento angular caiu de 3·10⁻⁴ para 3,5·10⁻⁸ na varredura aleatória.
- **Planos dentro da ilha com atrito com histórico** (`plane_scene_friction`): o atrito por velocidade da bola sozinha não segura carga lateral parada. A bola sozinha passa `false` e não muda: o teste compara bit a bit e a suíte inteira passa.
- **Benchmark no pior caso:**
  - 60 bolas em 2 a 3 camadas (caixa de 0,25 m), chutes de 1 a 3,6 m/s, sem repouso por grupo;
  - a primeira versão, com caixa de 0,40 m, deixava as bolas numa camada só (7 pares em contato) e subestimava o custo.

## O que nao foi feito, e por que

- **CPU medida primeiro só com a força normal:** não foi feito. A lei completa saiu de uma vez, e a CPU foi medida com ela, que é o caso mais caro. O resultado (0,306 a 0,346) já coube no orçamento.
- **Micro-passo adaptativo para ilhas lentas:** desnecessário. A medição ficou entre 0,306 e 0,346 s de CPU por segundo simulado em quatro rodadas (uma delas do mantenedor), contra 0,5. A simulação é a mesma em todas; só o tempo varia com a carga da máquina.
- **Grade espacial na fase larga:** fora do escopo (até 100 bolas, como no plano).
- **Calibração do par de borracha** (μ, c_rr, restituição bola–bola medida): é a F5. Os valores atuais são a média dos perfis e as constantes da Pesquisa 12.

## Testes de descoberta

- **Vermelho registrado antes da implementação** (`task gate testes --esperando-vermelho`): 12 dos 13 testes de cena falhavam com as bolas se atravessando. Só o da bola isolada passava.
- **Primeira rodada verde parcial (10/13):**
  - o momento angular errava 3·10⁻⁴ (torque do par só na primeira metade);
  - a pilha sem repouso derivava 1,16 mm em 10 s (catraca da mola tangencial);
  - as duas causas foram corrigidas e explicadas em comentário no código.
- **Resultados finais** (`cargo test scene -- --nocapture`):
  - Hertz, duas bolas iguais a 0,3 m/s: δmax 0,688 mm contra 0,692 mm, contato 6,84 ms contra 6,93 ms, velocidade de saída igual a e·v;
  - tamanhos diferentes (R e 2R, massa 8×): a constante do par é a de Hertz a 10⁻⁹; δmax e contato a 0,9% e 1,1%;
  - restituição: 0,5004, 0,7002 e 0,8501 para os alvos 0,50, 0,70 e 0,85;
  - giros opostos: velocidade tangencial final 0; giros iguais: v_t = 0,8366 m/s, contra 0,8330 de Coulomb;
  - parceiro 1000× mais pesado: volta relativa 0,8500 (e = 0,85);
  - pêndulo de Newton com folga de 2 mm: a terceira bola sai a 0,9605 v;
  - 40 impactos aleatórios: momento linear com erro de 1,8·10⁻¹⁵ e angular de 3,5·10⁻⁸, e a energia nunca cresce;
  - pilha de 4 bolas: 60 s com repouso sem deriva (dorme); 10 s sem repouso com deriva de 0,0066 mm;
  - determinismo bit a bit em 12 bolas agitadas; bola isolada bit a bit igual ao `step_single_ball`.
- **Suíte inteira:** 163 testes passando, 3 ignorados (eram 150).

## Aprendizados

- **Contato por penalidade:** a vibração mínima de uma pilha em repouso basta para uma regra de "escalar na descarga" virar catraca. Teste de pilha longa sem repouso é o que pega isso, e o de energia de impactos isolados não pega.
- **Momento angular:** o torque precisa do mesmo esquema da força (duas metades). A diferença é de quatro ordens de grandeza.
- **Benchmark:** o cenário tem que reproduzir a densidade de contato do caso real. A caixa larga media um quinto dos pares em contato.
- **Build:** o gate de testes do mentor tem limite de 300 s, que inclui a compilação. Depois de mudar o código, rodar `cargo test --no-run` antes do gate.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Ler a ADR `docs-mentor/decisoes/2026-11-15--contato-entre-bolas-no-passo-de-cena.md` (DIR-ADR-005-01) e conferir se a decisão e as hipóteses para a F5 fazem sentido.
2. Rodar `cargo run --release -- --benchmark-contato` e ler `telemetry/benchmark_contato.json`. A razão deve ficar perto de 0,3, com `bolas_fora_da_caixa` 0. O tempo varia um pouco com a máquina.
3. Opcional: rodar `cargo test scene -- --nocapture` para ver os números contra Hertz, Coulomb e a pilha.
4. Rodar `cargo run` e conferir que os modos existentes seguem iguais no 3D:
   - trocar as bolas;
   - soltar a bola de sorteio e outras duas ou três;
   - ver quique, rolamento e repouso como antes.
   - A F4 não tem visual de várias bolas; isso vem na F6.

## Desfecho e Validacao Real

- **Critérios automáticos:**
  - 0 (`cargo test scene`), 1 (`cargo test`), 2 (benchmark em release), 3 (ADR) e 4 (`verificar`) evidenciados no mentor;
  - gates tipos, lint, testes e build aprovados.
- **Revisão leve:** registrada com 4 achados, todos como dívida (fase larga acima de 100 bolas, micro-passo único na ilha grande, expoentes diferentes no par e atrito do plano diferente dentro e fora da ilha).
- **Validação manual (critério 5), aprovada pelo mantenedor em 15/11/2026:**
  - ele rodou `cargo run --release -- --benchmark-contato` no próprio terminal;
  - obteve razão 0,346, com os mesmos 40,2 pares em contato das rodadas anteriores;
  - conferiu os modos existentes no 3D e respondeu "Aprovo a F4".
- **Ambiente:** o terminal dele tinha sido aberto antes da instalação do Rust e não achava o `cargo`. Recarregar o PATH resolveu; a instalação estava certa.
