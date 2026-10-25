# TASK-CHORE-004 · Adicionar telemetria de desempenho ao protótipo normal para comparação com os spikes

<!-- mentor:plano:inicio -->
## Plano de Implementação Aprovado (Portão 1)

### Problema, pedido e solução

- **Pedido original:** “faça o prototipo normal medir o fps tb para incluir no log dele tambep as coisas que tem no log desse spike (sem remover o que já tem) para vc poder comparar.”
- **Problema:** comparar o desempenho da aplicação interativa normal com os dois candidatos do SPIKE em condições equivalentes, sem perder a telemetria de trajetória existente.
- **Solução aprovada:** acrescentar um módulo de observabilidade Bevy que escreva um JSONL exclusivo por execução no protótipo normal, com amostras em janelas de relógio real e os campos de FPS/física/ambiente usados pelo SPIKE.
- **Problema canônico:** telemetria de desempenho de aplicação em tempo real: distribuição de frame time e custo observado de uma etapa fixa de simulação, com séries temporais comparáveis.

### Arquivos e saídas

1. `src/performance_telemetry.rs`: recurso e sistemas Bevy para iniciar o arquivo, registrar contexto, acumular amostras, calcular métricas, serializar JSONL e continuar o jogo se a escrita falhar. Um arquivo único por execução em `telemetry/performance/`; imprimir seu caminho no terminal.
2. `src/main.rs`: instalar a telemetria somente na execução interativa, capturar o tempo do bloco de física fixa e coletar métricas da janela, estado e bola. O caminho headless e os cálculos do solver não mudam.
3. `telemetry/performance/*.jsonl`: saída de runtime preservada por execução; não substituir `telemetry/latest_run.json`, `telemetry/session_history.jsonl` ou `telemetry/impacts_latest.csv`.
4. `docs-mentor/tarefas/abertas/TASK-CHORE-004.json`, `TASK-CHORE-004.md` e `docs-mentor/tarefas/backlog.md`: contrato/narrativa e vistas geradas pelo Mentor. Sem nova dependência Cargo.

### Contrato de cada sessão e amostra

- Registrar versão/schema, versão do produto/Bevy, perfil debug/release, SO/arquitetura, threads lógicas, largura/altura da janela, present mode e adaptador/drivers quando disponíveis.
- Amostrar aproximadamente uma vez por segundo de relógio real, independente de pause/time scale; registrar a duração efetiva de cada janela e não inventar janelas de catch-up após travamentos.
- Incluir FPS, número de quadros, frame time médio/p95/máximo, atualizações fixas, subpassos físicos, média/máximo/total do tempo de física, fração do segundo consumida pelo bloco e resto estimado por quadro, contagem de entidades, estado pause/time scale e velocidade da bola.
- Usar um rótulo de contato que identifique registros de quique/impacto da bola no piso no protótipo. O contador do pé com a bola no SPIKE mede evento diferente; os dois não serão tratados como a mesma métrica.
- Capturar o adaptador por recurso compartilhado entre o sub-app de render e a aplicação principal, como no SPIKE; se ainda estiver indisponível, registrar `null`. Erro de arquivo gera aviso único e não interrompe a simulação.

### Alternativas profissionais avaliadas

1. **Bevy `FrameTimeDiagnosticsPlugin`**: fornece FPS, frame time e frame count, mas não inclui o tempo do bloco físico, subpassos, p95 por janela alinhada, estado de jogo nem metadados necessários no JSONL. Exportar os valores ainda exigiria instrumentação própria e as médias suavizadas não são diretamente equivalentes à janela do SPIKE.
2. **Módulo de agregação JSONL próprio — escolhido**: oferece o mesmo contrato, janelas alinhadas, percentis e metadados de comparação sem nova dependência. O custo é manter as funções pequenas de agregação/serialização e seus testes.
3. **Profiler externo, como Tracy**: pode detalhar CPU/GPU por trace, mas demanda integração e análise próprias, grava arquivos maiores e não entrega diretamente os campos/contexto do relatório. Fica fora do tamanho deste pedido.

### Reuso, decisões e habilidades

- Reusar os conceitos de medição por `Time<Real>`, `Instant`, p95, escape JSON e captura tardia do adaptador já provados em `.mentor-saidas/spikes/futebol-controle-focado/codigo/controle_comum.rs`; adaptar ao app normal, sem importar código de laboratório.
- Reusar `src/physics/telemetry.rs` apenas como fonte de contexto já existente; não alterar seu contrato nem introduzir Bevy em `src/physics/`.
- Reusar o passo fixo de 240 Hz, os quatro subpassos, o estado da sala, velocidade da bola, janela primária e API Render do Bevy já presentes.
- Nenhuma ADR trata especificamente de telemetria. Aplicam-se `docs-mentor/padroes-de-stack/bevy.md` (física headless independente) e a ADR `docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md` (Bevy 0.20.0 estável/travado).
- Habilidades: `planejamento`, `observabilidade-logs`, `consistencia-do-projeto` e `test-design`.
- Sem retrabalho de engine/profiler: avaliação de planejamento e execução M, complexidade média, perfil geral/effort médio; dificuldade dominante é validação discriminatória da medição integrada.

### Critérios de aceite e validação

1. JSONL único por execução interativa, caminho impresso; nenhum logger no caminho headless.
2. JSON válido e agregação unitariamente testada, com FPS, frames, percentis, atualizações/subpassos, custo de física e duração real da janela.
3. Contexto suficiente para comparar build, hardware/renderização, resolução, estado do jogo e velocidade da bola; contato explicitamente rotulado.
4. Esquemas/arquivos atuais de telemetria de trajetória inalterados; Cargo sem dependências novas e física pura/headless independente de Bevy.
5. Validação visual em 1280×800/1x com ao menos três amostras, mais amostras em pause e escala temporal alterada; comparação com o SPIKE na mesma resolução/build.

**Riscos e limites:** a escrita/medição adiciona pequeno custo; o tempo do bloco é tempo de parede do código medido, não uso total de CPU/GPU; o resto por quadro inclui renderização/driver/present e é estimativa. O adaptador pode chegar depois do primeiro frame. O autosave legado ao repousar a bola pode alterar logs de trajetória; guardar/verificar esses arquivos antes da validação interativa.

**Proporcionalidade:** pediram FPS e os campos do SPIKE no protótipo sem apagar o que já existe. Um módulo, um ponto de integração e uma saída lateral por execução cobrem a comparação com baixo impacto. Plugin de profiling, dependência externa, mudança no solver ou alteração dos logs de trajetória seriam maiores que a necessidade.
<!-- mentor:plano:fim -->


## Decisoes tomadas
Aprovado usar um módulo Bevy fora de `src/physics/`, com JSONL lateral por execução e janelas de relógio real. Isso mantém intactos os registros da trajetória e permite comparar as métricas com os spikes. Decisões de implementação ainda serão registradas conforme a execução.

## O que não será feito
Não haverá mudanças nos movimentos, na física do chute, nos esquemas atuais de telemetria, nem integração de profiler externo ou dependência nova; essas mudanças não são necessárias para comparar o desempenho.

## Testes de descoberta
A inspeção do código confirmou que `RunTelemetrySession.impacts` registra os impactos/quiques da bola no piso. A amostra usa o rótulo `ball_floor_bounce_records`; não compara esse evento como se fosse o contato pé-bola contado no SPIKE. O teste unitário fixa esse rótulo.

## Aprendizados
O relógio fixo continua executando enquanto o estado do jogo está pausado, mas `step_physics_fixed` retorna antes dos subpassos. Por isso o log separa atualizações fixas de subpassos realmente executados. `Time<Real>` permite manter amostras em pausa e em escala alterada.

## Roteiro Sugerido de Validação Manual (Usuário)
Execute `cargo run` na raiz. A janela abre pausada; o terminal imprime o caminho JSONL. Pressione Espaço para iniciar, mantenha 1x por cerca de 2–3 segundos e pressione P antes de a bola dormir. Aguarde amostras pausadas, pressione `-` para reduzir a escala temporal e confirme que o registro continua saindo por tempo real. Feche e abra o JSONL indicado; confira os campos e rótulos. A mesma comparação precisa usar build e resolução semelhantes aos spikes. Se a bola dormir enquanto está ativa, o autosave atual pode sobrescrever `telemetry/latest_run.json`, `telemetry/session_history.jsonl` e `telemetry/impacts_latest.csv`.


## Varredura Obrigatória do Núcleo

- **Segurança:** `Cargo.lock` contém `ruzstd 0.8.3`; a auditoria registrada na tarefa SPIKE encontrou `RUSTSEC-2026-0344` nessa versão e o aviso de dependência sem manutenção para `ttf-parser 0.25.1`. Esta tarefa não altera dependências nem reaplica o audit ao produto; o risco conhecido permanece sem decisão.
- **Dados pessoais:** o JSONL registra SO, arquitetura, contagem lógica de threads e descrição do adaptador/gráfico. Não registra conta, nome de usuário ou caminho absoluto; os logs ficam localmente em `telemetry/performance/`.
- **Desempenho:** `Instant` mede cada FixedUpdate e há uma escrita/flush por janela de aproximadamente um segundo. Isso adiciona custo e pode influenciar ligeiramente os valores medidos; a duração efetiva da janela e o build ficam no log.
- **Requisito:** a saída deixa explícito que o protótipo conta registros de quique da bola no piso, e o SPIKE conta contato pé-bola; não há comparação direta desses contadores.
- **Gates:** tipos, lint, testes e build foram executados pelos comandos declarados em `node mentor.mjs task gates TASK-CHORE-004`; todos passaram na última execução.

## Desfecho e Validação Real
### Execução interativa e leitura do JSONL

O mantenedor confirmou que concluiu a execução interativa. O arquivo `telemetry/performance/sala-bolas-1792712000090-912999.jsonl` contém 67 amostras ao longo de 67,85 s, mais as linhas de início e do adaptador gráfico. O logger foi iniciado em `debug`, Bevy 0.20.0, Linux x86_64, AMD Radeon RX 6600/RADV/Vulkan, janela FIFO de 1480×920 e 457 entidades. Não há alterações no status do Git para `telemetry/latest_run.json`, `telemetry/session_history.jsonl` ou `telemetry/impacts_latest.csv`.

Há 7 amostras cujo estado ao fim da janela é pausado e 60 em execução. Todas registram `time_scale = 1.0`; portanto, a captura confirma amostragem durante a pausa e execução, mas não comprova a alteração sustentada de câmera lenta. Uma alteração menor que a janela de amostragem poderia não aparecer, pois `paused` e `time_scale` são valores do momento da amostra, não contadores de transições.

### Comparação diagnóstica com os spikes

Para aproximar as condições, comparei as janelas ativas entre 5 e 15 s, após o início da sessão. O sistema, driver, Bevy e perfil `debug` coincidem. A resolução do protótipo normal foi 1480×920, enquanto os dois spikes foram 1280×800; a contagem de entidades e o trabalho físico também diferem. Os números servem para localizar diferenças, não para declarar uma vitória controlada de desempenho.

| Execução | Amostras | FPS mediano (faixa) | p95 de frame mediano | Fração do tempo real no bloco físico medido | Custo mediano por passo fixo | Restante estimado por frame |
|---|---:|---:|---:|---:|---:|---:|
| Protótipo normal, 1480×920 | 9 | 35,73 (28,70–36,67) | 32,15 ms | 1,59% | 0,0664 ms | 27,54 ms |
| Avian, 1280×800 | 9 | 8,70 (6,51–9,11) | 126,56 ms | 74,98% | 3,127 ms | 27,85 ms |
| Rapier, 1280×800 | 10 | 10,33 (3,80–16,03) | 143,89 ms | 75,75% | 3,151 ms | 18,69 ms |

O sinal principal é que, nesta sessão, a etapa física medida do protótipo normal responde por cerca de 1,6% do tempo real; ela não explica os ~28 ms de frame. Nos harnesses do SPIKE, o trecho medido de atuadores, engine e contato responde por aproximadamente 75%. Isso indica que o custo dos harnesses se concentra naquele trecho instrumentado, enquanto a origem do restante do frame do protótipo normal continua sem diagnóstico. `estimated_other_frame_ms` inclui todos os sistemas fora do bloco cronometrado, renderização, driver e apresentação; não identifica qual deles é o gargalo nem mede utilização total de CPU/GPU. Um profiler ou instrumentação adicional seria necessário para atribuir esse custo.

O mantenedor esclareceu que o FPS baixo dos spikes é constante desde o início, inclusive sem contato com a bola enquanto move somente as pernas. Os registros sustentam que a colisão com a bola não é necessária para o custo alto: no Avian, as nove amostras entre 5,7 s e 14,2 s registram zero contatos pé-bola, mediana de 8,70 FPS e 74,98% do tempo real no bloco medido; nos três primeiros samples do Rapier, sem contato, o FPS ficou entre 2,10 e 3,06, embora esse trecho inclua inicialização. O log não registra teclas, então a associação dessas janelas com movimento das pernas vem da observação manual do mantenedor. A medição agrupa atuadores, engine, juntas, contatos com o piso e contato com a bola; logo, ela exclui o contato com a bola como requisito para a lentidão, mas não isola qual parte da simulação articulada custa mais.

O FPS desta sessão, depois do início, ficou perto de 36 e é superior à estimativa visual anterior de aproximadamente 15 FPS relatada durante a comparação dos spikes. Como as medições anteriores eram visuais e a resolução mudou, não são diretamente equivalentes. O JSONL registra `ball_floor_bounce_records`, que conta registros de quiques no piso; não deve ser interpretado como contato pé-bola dos spikes.

### Gates e estado

Tipos (`cargo check`), lint (`cargo clippy -- -D warnings`), testes (`cargo test`) e build (`cargo build`) passaram nos gates declarados antes da execução interativa. A validação manual foi registrada como evidência parcial no critério 4: a sessão, o JSONL, a pausa e a continuidade das amostras foram confirmados; a escala temporal diferente de 1× e a resolução equivalente a 1280×800 não foram demonstradas nesta captura. A tarefa continua em execução para resolver essa lacuna de comparação. Não foi finalizada nem commitada.

### Fechamento · 25/10/2026

A tarefa ficou pausada de 22 a 25/10/2026 para liberar a vaga à TASK-SPIKE-001 e à TASK-CHORE-005. O código desta tarefa (`src/performance_telemetry.rs` e a integração em `src/main.rs`) já estava no `main` desde o commit `2e3f6fa` de 23/10/2026, feito pelo mantenedor sem a marca da tarefa; este fechamento só registra evidências e desfecho.

As duas lacunas da validação parcial:

- **Resolução equivalente:** resolvida. Os spikes reconstruídos abrem em 1480×920, como o protótipo. Em debug sem otimização: protótipo 35,7 FPS, Avian 43,7, Rapier 27,5; em release e no debug otimizado da TASK-CHORE-005, ~120 FPS nos três (limite do vsync), com o bloco físico do protótipo em 0,2% do tempo real. A comparação mostrou que o lag dos spikes vinha do build debug das engines.
- **Escala de tempo diferente de 1x:** dispensada pelo mantenedor (“não precisa de câmera lenta agora, só quando colocar objeto tendo contato com ela”). O mantenedor entendia que o modo principal não tinha câmera lenta; o código tem `-`/`=` para a escala de tempo, exibida no HUD como “Escala de Tempo [-/=]”, e a telemetria registra `time_scale` por amostra, mas o caso não foi demonstrado. Se as teclas não respondem no teclado do mantenedor, isso é um defeito a investigar à parte.

Revisão leve: o número de subpassos (4) está repetido em `src/performance_telemetry.rs:23` e `src/main.rs:1129`; se mudar só no passo físico, o cabeçalho do JSONL fica errado. Registrado como dívida, sem alterar o código já validado.

Gates de 25/10/2026: tipos, lint, testes (20) e build aprovados. Critérios 0–3 evidenciados por comandos (JSONL interativo com caminho impresso e nenhum JSONL no benchmark headless; linhas JSON válidas com os campos do contrato; contexto de build, sistema, janela e adaptador; telemetria de trajetória intacta, Cargo só com Bevy e `src/physics` sem Bevy). Critério 4 com a evidência de 22/10 e o complemento acima.

Varredura obrigatória: segurança, `RUSTSEC-2026-0344` (`ruzstd 0.8.3` no `Cargo.lock`) segue sem decisão; dados pessoais, o JSONL guarda SO, arquitetura, threads e adaptador, sem conta, nome ou caminho absoluto; performance, a escrita de uma linha por segundo tem custo desprezível; requisitos, nada contradito; gates, executaram de fato.

```json mentor:memoria
{
  "resultado": "O protótipo grava um JSONL por execução interativa com FPS, tempos de quadro, custo do bloco físico e contexto de hardware; a comparação na mesma resolução mostrou que o lag dos spikes vinha do build debug das engines.",
  "aprendizados": [
    "O passo fixo continua contando com a simulação pausada; separar atualizações fixas de subpassos executados evita interpretar a pausa como física barata.",
    "O autosave de trajetória sobrescreve arquivos versionados em telemetry/ quando a bola para; pausar antes de fechar a janela evita sujar o Git em sessões de medição.",
    "O benchmark headless grava relatórios em telemetry/ relativo à pasta atual; medir de uma pasta temporária."
  ],
  "limites_conhecidos": [
    "Amostra com escala de tempo diferente de 1x não demonstrada (dispensada pelo mantenedor).",
    "Sem timestamps de GPU: o restante do quadro inclui renderização, driver e espera do vsync.",
    "O contador de contato do protótipo mede quiques no piso, não contato pé–bola."
  ]
}
```

