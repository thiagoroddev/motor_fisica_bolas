# Relatório SPIKE · Controle focado em prática

**Estado em 25/10/2026:** o módulo comum `codigo/controle_comum.rs` se perdeu, foi reconstruído no padrão do protótipo normal e agora está versionado. O FPS baixo dos spikes vinha do build `debug` sem otimização. Desde a TASK-CHORE-005, o perfil dev otimiza as dependências (`opt-level = 3`, `debug = "line-tables-only"`) e mantém o nosso código em `opt-level = 1`: em debug, Avian e Rapier rodam a ~120 FPS (limite do vsync), como em release e como o protótipo. Validação visual: R0, R1, R3 e R4 aprovados; R2 corrigido e aguardando reteste. Nenhuma engine escolhida. Detalhes nas seções “Debug otimizado” e “Reconstrução e debug × release”.

## Conclusão e recomendação · 25/10/2026

**Resposta ao spike:** Avian 0.8.0 e Rapier 0.37.0 compilam com o Bevy 0.20.0 estável e sustentam o que esta fatia pediu: a perna direita articulada com comandos independentes de quadril, abertura e joelho, e o contato pé–bola com a bola sob autoridade única do solver próprio, a 240 Hz e 4 subpassos, a ~120 FPS em build otimizado. O mantenedor aprovou R0–R5 nas duas engines. O “sem sucesso” de 23/10 veio do build debug sem otimização, não das engines.

**Diferenças observadas:**
- Custo por passo em release: Avian 0,24 ms e Rapier 0,31 ms nesta montagem; os dois ficam abaixo de 8% do tempo real.
- Juntas: o Rapier aceita limites por eixo, que seguraram a torção do quadril (e esconderam um erro de sinal da mola passiva); no Avian, o limite estreito de torção travou o recuo em 22/10, e a torção depende só da mola passiva.
- Comportamento e números de contato do diagnóstico ficaram praticamente iguais nas duas.

**O que não foi demonstrado:** corpo inteiro com equilíbrio, reação do corpo além da base fixa, solver articulado próprio (só a linha de base de impulso), massa efetiva além do pé, CCD geral, naturalidade do chute e orientação do tornozelo.

**Recomendação:** desempenho deixa de ser critério de escolha. Nenhuma engine foi descartada. A escolha deve ficar para a fatia do personagem, pelos critérios que esta fatia não cobriu: corpo inteiro e equilíbrio, API de limites de junta e integração com o ECS. Nos dados atuais há leve vantagem para o Avian (custo ~20% menor e componentes nativos do Bevy), com o Rapier como alternativa viável. Isso é indício, não decisão.

## Debug otimizado (TASK-CHORE-005) · 25/10/2026

A partir do commit `08640af`, `cargo run` sem `--release` usa o perfil dev otimizado, declarado em `.cargo/config.toml`. O debug sem otimização das tabelas abaixo deixou de ser o padrão; os números dele ficam como histórico da causa.

| Medição | Debug sem otimização | Debug otimizado | Release |
|---|---:|---:|---:|
| Custo por passo, Avian (4 subpassos) | 2,90–2,96 ms | 0,29 ms | 0,24 ms |
| Custo por passo, Rapier | 4,28–4,48 ms | 0,38 ms | 0,31 ms |
| Janela, Avian | 43,7 FPS | 119,8 FPS | 119,8 FPS |
| Janela, Rapier | 27,5 FPS (mínimo 3,7) | 119,7 FPS (mínimo 119,0) | 119,8 FPS |
| Janela, protótipo normal | 35,7 FPS | 119,7 FPS | 119,9 FPS |

Custos são medianas de três execuções do `--diagnostico`; janelas em 1480×920 com vsync, ~13 s, com o mantenedor interagindo. O diagnóstico aprova os mesmos comportamentos nos três perfis. O mantenedor confirmou o debug otimizado sem lag no produto e nos spikes. Recompilar o spike Avian depois de mudar `controle_comum.rs` leva 2–13 s. Na primeira tentativa, com depuração completa nas dependências, o linker passou de 7,7 GB e a máquina de 14 GiB travou; com `line-tables-only` fica em ~3 GB. Detalhes em `docs-mentor/tarefas/concluidas/2026-10-25--16h21--TASK-CHORE-005--estudo-humano.md`.

## Reconstrução e debug × release · 25/10/2026

### Por que reconstruir

`controle_comum.rs` ficava sob `.mentor-saidas/`, ignorado pelo Git, e nunca foi commitado; a cópia do repositório recriada em 25/10/2026 veio sem ele, e os dois harnesses deixaram de compilar. A busca no disco, no HD externo (parcial) e nos históricos de editores e agentes não o encontrou. O módulo novo implementa a mesma interface que `avian/src/main.rs` e `rapier/src/main.rs` chamam, com geometria, ganhos e limiares próprios: **não é o código medido em 22/10**. Os números antigos ficam como referência; a comparação válida é debug × release do mesmo código e spike × protótipo nas mesmas condições.

### Padrão do protótipo normal aplicado

- Passo fixo a 240 Hz; a bola usa `step_single_ball` do produto com 4 subpassos por passo fixo e interpolação visual por `overstep_fraction_f64()`.
- Avian passou de 8 para 4 subpassos, igual ao Rapier e ao produto (decisão do mantenedor).
- Janela 1480×920, present mode padrão (FIFO/vsync), build em `../bevy/target` pelo `.cargo/config.toml`. Até a TASK-CHORE-005 não havia perfil Cargo customizado; as medições desta seção são desse período.
- Telemetria JSONL no contrato de `src/performance_telemetry.rs`, com engine, versão, subpassos e contatos pé–bola.
- Código sem alocação por passo; HUD reescrito só quando o conteúdo muda.
- Câmera lenta e pausa agem em `Time<Virtual>`, que alimenta o `FixedUpdate`: engine e bola mudam de ritmo juntas, com o mesmo passo de 1/240 s. O protótipo normal escala o `dt` da bola; essa forma não serve às engines, cujo passo é fixo.

### Diagnóstico sem janela

`--diagnostico` roda a mesma montagem com teclas simuladas e uma atualização por passo fixo. Passou nas duas engines, em debug e em release:

| Verificação | Avian (release) | Rapier (debug) |
|---|---|---|
| Sem entrada, pelve parada, pé sem preparar, bola sem impulso | ok | ok |
| `Q` recua a coxa | -0,996 rad | -0,999 rad |
| `W` dobra o joelho (alvo -1,7; relatório antigo ~-1,68) | -1,947 rad | -1,993 rad |
| `A` abre e `D` retorna (após a correção da torção) | 39°; pé z 0,180 → 0,559 → 0,211 m | 37°; pé z 0,180 → 0,552 → 0,178 m |
| Torção da coxa contida ao abrir e retornar | 0,098 rad | 0,048 rad |
| `E`+`S` da cena restaurada: contato e saída | 1 contato; pé 4,30 m/s; bola (3,95; 0,96; 0,08) m/s | 1 contato; pé 4,30 m/s; bola (3,98; 0,98; 0,00) m/s |
| `C` ¼, `P` pausa, `R` mantém ¼, mais de 5 s | ok | ok |

Na primeira rodada, o Avian não trouxe a perna de volta com `D` (z parou em 0,27 m). Atribuí ao tornozelo rígido e reduzi rigidez do tornozelo 8 → 3 N·m/rad, alvo de abertura 0,45 → 0,32 rad, alvo do joelho -2,1 → -1,7 rad e amortecimento da abertura 10 → 14; o diagnóstico passou, mas com um limiar frouxo. O mantenedor reprovou R2 (“não abre a perna lateralmente, apenas alguns graus”, nas duas engines). Um rastreamento mostrou a causa real: a mola passiva de torção do quadril tinha o sinal invertido e aumentava a torção. No Avian, sem limite de torção na junta, a coxa girava até 1,2 rad (~70°); no Rapier, o limite de ±0,05 rad da junta escondia o erro. Com o sinal corrigido e o alvo de abertura em 0,60 rad, a perna abre 37–39° e volta; o diagnóstico agora exige abertura acima de 0,45 rad e torção abaixo de 0,15 rad. Os demais ajustes foram mantidos. O chute sem preparação sai a ~4 m/s, mais forte que os ~0,7 m/s do diagnóstico antigo, porque os ganhos são outros.

### Custo da física por passo fixo (sem janela)

Medianas de três execuções; tempo de `App::update` com exatamente um passo fixo (atuadores, engine, contato e agendador, sem renderização). Orçamento do passo a 240 Hz: 4,17 ms.

| Engine | Subpassos | debug | release | release / debug |
|---|---:|---:|---:|---:|
| Avian 0.8.0 | 8 | 3,55 ms (p95 3,80) | 0,25 ms (p95 0,29) | 1/14 |
| Avian 0.8.0 | 4 | 2,96 ms (p95 3,35) | 0,24 ms (p95 0,27) | 1/12 |
| Rapier 0.37.0 | 4 | 4,48 ms (p95 5,55) | 0,31 ms (p95 0,35) | 1/14 |

Em debug, a 1x, o Avian gasta ~71% do tempo real só com física e o Rapier passa de 100%: o passo fixo não acompanha o relógio e o FPS desaba. Em release, os dois usam 6–8%. Reduzir os subpassos do Avian ajudou pouco (17% em debug, desprezível em release); o fator dominante é a otimização do build.

### Janela interativa curta (~12 s cada, com o mantenedor mexendo a perna)

Execuções automáticas em 1480×920, FIFO, AMD Radeon RX 6600 (RADV/Vulkan), mediana das amostras após 3 s:

| Execução | FPS | p95 do quadro | Bloco físico medido |
|---|---:|---:|---:|
| Avian release | 119,8 | 8,54 ms | 0,171 ms/passo (4,1%) |
| Rapier release | 119,8 | 8,54 ms | 0,264 ms/passo (6,3%) |
| Avian debug | 43,7 | 29,13 ms | 2,210 ms/passo (53,0%) |
| Rapier debug | 27,5 | 57,33 ms | 2,689 ms/passo (63,6%) |
| Protótipo normal release (mantenedor, 25/10) | 119,9 | 8,67 ms | 0,0087 ms/passo (0,2%) |
| Protótipo normal debug (TASK-CHORE-004) | 35,7 | 32,15 ms | 0,066 ms/passo (1,6%) |

Os JSONL estão em `saida/telemetria-performance/avian-1792945028325-208233.jsonl`, `rapier-1792945041166-208308.jsonl`, `avian-1792945054454-208390.jsonl` e `rapier-1792945067848-208481.jsonl`. O mantenedor mexeu a perna e chutou a bola nas quatro janelas (um contato registrado em cada) e relatou: as duas de release sem lag, as duas de debug com lag. FPS mínimo após 3 s: Avian release 119,6; Rapier release 118,9; Avian debug 36,1; Rapier debug 3,7. O log não registra teclas, então a carga de cada janela não é idêntica. O protótipo normal em release foi lido do JSONL do mantenedor antes de ele pedir sua exclusão. Essas janelas comprovam que o caminho interativo abre e grava telemetria; não avaliam HUD, legibilidade nem naturalidade.

### Limites desta rodada

- A reconstrução não reproduz o código de 22/10; os ganhos e os números de contato são outros.
- As peças da perna não são interpoladas entre passos fixos (só a bola), como antes.
- O diagnóstico mede física sem renderização; o FPS da janela depende do vsync (120 Hz neste monitor).
- O `cargo` desta máquina está em `~/.cargo/bin` (instalado em 25/10/2026); o terminal precisa tê-lo no `PATH`.

**Estado em 22/10/2026:** o mantenedor executou ambos os candidatos e conseguiu chutar a bola graybox. A coleta instrumentada encontrou FPS mediano de 9,51 no Avian e 13,66 no Rapier, com quedas fortes no Rapier. O bloco medido de atuadores, física e contato responde por cerca de 73–75% do tempo real nas janelas típicas. As execuções foram em build `debug`; os logs não usam timestamps de GPU e não permitem atribuir o restante a renderização, driver ou espera de apresentação. N6 está evidenciado; a tarefa segue aberta, sem engine escolhida.

## Divisão de responsabilidades

| Parte | Jogo proposto | Nesta rodada do laboratório |
|---|---|---|
| Tronco, pelve e perna esquerda | Apresentação por animação natural; modelo, rig e clipes serão definidos na fatia do personagem | Pose fixa de referência; pelve estática ancora a perna direita |
| Perna direita | Movimento integrado pela física, sob forças/torques dos comandos | Coxa, canela e pé dinâmicos, com juntas e limites; sem clipe, IK ou escrita de pose por tecla |
| Bola | Solver especializado do projeto | Solver próprio e contato geométrico com o pé, com reação aplicada de volta ao membro |

Capturas/gravações significam registrar a tela do experimento para avaliação. São diferentes de clipes de animação autorados no Blender ou obtidos por captura de movimento. Código também pode gerar animação procedural; naturalidade exige referência e avaliação visual. Este laboratório não implementa animação final do restante do corpo.

## Implementação atual

O módulo `codigo/controle_comum.rs` compartilha geometria, entrada, pose de referência, contato e diagnóstico. Cada `codigo/<candidato>/src/main.rs` só adapta corpos, juntas, forças e reinício à engine. Os manifestos e lockfiles desta rodada preservam Bevy 0.20.0, Rust mínimo 1.97.1, Avian 0.8.0 e Rapier 0.37.0; não houve nova dependência nesta revisão. As evidências de resolução e identidade única do Bevy da rodada estável anterior continuam históricas e válidas para esses mesmos manifests/lockfiles.

Apenas coxa, canela e pé direitos são dinâmicos. O quadril usa junta esférica de base fixa, o joelho é uma dobradiça e o tornozelo é esférico passivo. O atuador PD compartilhado calcula torques limitados em N·m; a reação do joelho e do tornozelo tem sinal oposto no segmento pai. A rigidez lateral/de torção do quadril e a rigidez do tornozelo mantêm referências passivas sem disparar preparação. Não há corpo intermediário de massa pequena no quadril nem necessidade de controlar equilíbrio do tronco.

As pernas estão separadas no eixo lateral e as ancoragens começam coincidentes. Malhas e colisores usam as mesmas dimensões, respeitando que Avian recebe dimensões totais de cuboide e Rapier recebe meias dimensões. Os corpos da perna colidem com o piso; não há colisão entre membros ou entre bola e restante do corpo nesta prova.

O teste **não possui temporizador**. Começa em 1x; `C` alterna 1x/0,25x para ambos os solvers, `P` pausa/continua e `R` restaura a perna/bola e zera contatos, preservando a velocidade escolhida. `Q/E` recuam/avançam a coxa, `W/S` dobram/estendem o joelho e `A/D` abrem/retornam a perna. O HUD identifica coxa laranja, canela azul e comando ativo. Não há mais comando de tronco pelas setas.

O mantenedor informou que não há orientação controlável do tornozelo para trivela/chapado nem para mudar a inclinação do pé em direção a peito/cavadinha. A junta é passiva. O pedido desta revisão foi registrar essa lacuna, sem acrescentar movimentos ou comandos.

A bola começa em `(0,45; 0,11; 0,18) m`, à frente do pé direito e sem sobreposição. `contact`, `--contact` e `--interactive` abrem essa mesma montagem. O contato esfera–caixa orientada fornece a normal geométrica; a velocidade do pé no ponto é `v + ω × r`. O solver próprio calcula o impulso uma vez e o adaptador devolve a reação linear/angular ao pé. Nenhuma tecla aplica impulso diretamente à bola.

## Evidências automatizadas desta revisão

A evidência atualizada de check, Clippy, build e árvore de `bevy_app` após adicionar a telemetria está registrada no critério 0 em `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792709570213.log`. A execução gráfica e análise dos JSONL de N6 foram registradas no critério 5 da tarefa.

- Critério 0: check, clippy com `-D warnings`, build, árvore inversa de `bevy_app` e busca de duplicatas passaram para os dois candidatos. Comando/saída integral atual em `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-0-1792709570213.log`.
- Critério 1: os dois comandos `cargo run --locked --offline ... -- --diagnostico` passaram com a mesma montagem e sistemas físicos do modo interativo. Comando/saída integral em `docs-mentor/.evidencias/logs/TASK-SPIKE-001-criterio-1-1792695786645.log`.
- Sem entrada: base permaneceu fixa, pé não se preparou e não houve impulso na bola.
- `Q`: a coxa recuou; `W`: o joelho flexionou aproximadamente `1,68 rad` em relação à coxa nos dois candidatos.
- `A/D`: o pé abriu lateralmente e retornou. No Avian, `z` foi de cerca de `0,470` para `0,187 m`; no Rapier, de `0,465` para `0,183 m`.
- `E/S`, a partir da cena restaurada: um contato válido em cada candidato, com a bola saindo principalmente em `+X`. A velocidade observada depois do intervalo foi cerca de `0,684 m/s` em Avian e `0,683 m/s` em Rapier. É evidência de contato neste cenário, não de qualidade/força de um chute humano.
- O diagnóstico continuou além de cinco segundos, verificou a redução do avanço do tempo físico para ¼, pausa sem movimento e reinício preservando a velocidade escolhida.

Essas provas são específicas do harness. Não aprovam os gates da suíte do produto e não substituem a inspeção visual.

## Validação humana e desempenho observados

O mantenedor relatou que os dois candidatos parecem iguais visualmente, ambos chegam a aproximadamente 15 FPS no máximo e foi possível chutar a bola. A esfera visível é uma malha branca simples de graybox, diferente das bolas visuais existentes no protótipo. A física ainda usa `CANONICAL_FOOTBALL` e o solver próprio; isso não significa que o harness renderize um dos modelos anteriores.

Os arquivos analisados são `saida/telemetria-performance/avian-1792709705786-473952.jsonl` (75,1 s; 71 amostras) e `saida/telemetria-performance/rapier-1792709793013-490103.jsonl` (39,9 s; 37 amostras). Em todas as amostras, ambos ficaram em 1x, sem pausa. Os dois executáveis eram `debug`, em 1280×800, modo FIFO, com AMD Radeon RX 6600/RADV/Vulkan e 12 threads lógicas. Abaixo, as medianas consideram janelas após os cinco segundos iniciais.

| Candidato | FPS mediano (faixa) | Quadro médio mediano | Bloco atuadores+física+contato por segundo real | Parcela do tempo real | Custo mediano por passo fixo | Restante estimado por quadro |
|---|---:|---:|---:|---:|---:|---:|
| Avian 0.8.0 | 9,51 (6,51–10,56) | 105,2 ms | 786,9 ms/s | 74,74% | 3,113 ms | 26,29 ms |
| Rapier 0.37.0 | 13,66 (3,49–19,84) | 73,22 ms | 758,7 ms/s | 72,90% | 3,035 ms | 17,40 ms |

A coleta encontrou carga alta no bloco medido de atuadores, física e contato: cerca de três quartos do tempo real. Esse percentual é calculado com tempo decorrido por `Instant` dentro do trecho instrumentado; não é uma medida de utilização total da CPU nem da GPU. Como atuadores, solver da engine e contato customizado são cronometrados em conjunto, o log não atribui esse custo a cada componente separadamente. Cada passo fixo roda a 240 Hz, cujo orçamento é 4,17 ms; a mediana medida do bloco foi aproximadamente 3,0–3,1 ms por passo. Avian configura oito subpassos e Rapier quatro. Assim, a física/contato é a maior parcela identificada nesta instrumentação e contribui diretamente para o baixo FPS. O restante estimado do quadro não é uma medição isolada da GPU: inclui todos os outros sistemas e pode incluir renderização, driver, compositor e espera FIFO. A telemetria não tem timestamps internos de GPU.

Os números não reproduzem a impressão de desempenho igual: nesta coleta o Avian ficou perto de 9,5 FPS após o início, enquanto o Rapier teve mediana de 13,66 FPS e variou de 3,49 a 19,84, com quedas acentuadas no fim. As execuções foram sequenciais e o logger não registra as teclas pressionadas; isso impede atribuir toda a diferença somente à engine. Ambas registraram um contato com a bola; a velocidade observada chegou a 2,08 m/s no Avian e 2,399 m/s no Rapier. Os resultados são de builds `debug` e não representam ainda o desempenho de release; uma comparação de release sob condições controladas é o próximo passo para decidir otimização. Cada execução grava um JSONL exclusivo; os arquivos do protótipo em `telemetry/` não são alterados.

## Validação humana e armadilhas encontradas

A rodada anterior foi reprovada pelo mantenedor: os dois corpos caíam, o movimento era curto/confuso e nenhum contato aparecia, mesmo em `contact`; no Rapier o tronco parecia flutuar. O código deixava o corpo todo dinâmico sem controlador global de equilíbrio, e a flag apenas aproximava a bola. Esse desenho foi substituído pela base fixa conforme a instrução do mantenedor.

A exploração desta revisão encontrou obstáculos reais: tornozelo rígido prendia o pé contra o piso em recuo/abertura; a peça intermediária do quadril e motores iniciais não produziram atuação útil; atuadores explícitos com ganhos altos causaram movimento fora do plano. A montagem final usa forças compartilhadas e amortecimento passivo mais baixo. Um limite estreito de twist no quadril Avian bloqueava o recuo pretendido na montagem observada; foi retirado desse candidato, mantendo balanço limitado e torque passivo de torção. As APIs dos limites de quadril não são matematicamente equivalentes entre as engines. Não se conclui defeito geral ou incapacidade de uma engine a partir desse caso.

A validação visual da rodada atual permanece parcial em `casos-validacao.md`: o mantenedor percebeu cenas iguais e conseguiu chutar, mas não avaliou separadamente todos os comandos, câmera lenta e legibilidade da cadeia. A telemetria N6 está coletada; ela aponta custo alto no bloco físico medido, mas não conclui desempenho de release nem separa a origem do restante do quadro. Os dados não determinam naturalidade, diferença de controle ou qualidade do chute. Não selecionar uma engine nem declarar a mecânica aprovada com estes dados parciais.

## Limites conhecidos

- Base fixa absorve o que for transmitido ao quadril; não prova equilíbrio ou reação do corpo inteiro.
- Massas, limites e rigidez são parâmetros de laboratório; não constituem modelo completo de músculos ou biomecânica humana.
- O pé é uma caixa; a massa efetiva do impacto é aproximada pela massa de `0,6 kg` do pé, não pela cadeia articulada inteira. A ponte não é um solver iterativo acoplado nem demonstra conservação exata de energia.
- O contato é amostrado no passo de 240 Hz; não é prova geral de CCD pé–bola em qualquer velocidade.
- A animação do corpo/apoio no jogo completo e a combinação com a base física ainda precisam de uma fatia própria.

## Varredura obrigatória

- Segurança e vulnerabilidades conhecidas: `cargo-audit 0.22.2` consultou o banco RustSec e encontrou `RUSTSEC-2026-0344` em `ruzstd 0.8.3` nos dois lockfiles (CVSS 7.5, OOM por entrada Zstandard crafted; corrigido em `>=0.9.1`). Bevy Image 0.20.0 declara `ruzstd ^0.8.0`, então o lockfile não pode receber 0.9.1 sem uma mudança upstream ou da seleção de recursos do Bevy. O harness não carrega imagens fornecidas pelo usuário, mas o decoder está presente no grafo. Também apareceu aviso de manutenção para `ttf-parser 0.25.1`, sem versão de correção indicada. A mitigação está aguardando decisão do mantenedor; não alterei recursos do Bevy nem declarei o risco aceito. Relatórios em `avian-stable-security-audit.log` e `rapier-stable-security-audit.log`.
- Dados pessoais: nenhum dado pessoal novo nos códigos ou registros.
- Performance: nenhum arquivo do produto foi alterado. Os logs confirmam custo alto no bloco atuadores+física+contato (medianas de 72,90–74,74% do tempo real) e FPS mediano de 9,51 no Avian e 13,66 no Rapier, em debug. Não há timestamps de GPU; o tempo restante não distingue renderer, driver, compositor ou espera FIFO. A comparação em release segue recomendada.
- Requisitos: temporizador removido e câmera lenta opcional implementada; só a perna direita e a bola são físicas na revisão. Naturalidade/legibilidade visual aguardam o mantenedor.
- Gates: check, clippy, build e diagnóstico dos dois harnesses passaram nas evidências acima. A tarefa não declara gates automáticos próprios e a suíte do produto não foi rodada para essa mudança exclusiva de laboratório. Validação manual nova pendente.
- Segurança/privacidade da telemetria: apenas metadados técnicos da máquina (sistema/arquitetura, contagem de threads, adaptador/driver, resolução e perfil) e medidas de execução são gravados; nenhum dado pessoal, segredo ou entrada digitada é coletado. O JSONL fica na pasta ignorada da SPIKE e não substitui nem sobrescreve os arquivos de telemetria da bola.

## Artefatos e preservação

Fontes em `codigo/controle_comum.rs` e `codigo/{avian,rapier}/src/main.rs`; instruções e observações em `saida/`. O módulo novo cai no `.gitignore` geral do laboratório e precisa ser incluído explicitamente no futuro commit autorizado. Tentei apenas tornar sua inclusão visível com `git add -N -f`; a escrita de `.git/index.lock` foi impedida porque o mount de `.git` está somente leitura nesta sessão. O arquivo existe no SSD e os dois executáveis foram compilados a partir dele. Nenhum commit/push ou fechamento foi realizado. Logs integrais continuam em caminhos ignorados; os resumos e referências acima preservam seu significado.
