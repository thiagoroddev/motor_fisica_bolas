# TASK-RF-023 · Simulador de sorteio de alta fidelidade com globo giratório e bolas de borracha maciça

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md
<!-- mentor:plano:inicio sha256="062f2dfd61f300faab4cc66dd8430a2d9fc63db78f954513147f3903052de1a0" -->

# Simulador de sorteio de alta fidelidade

Rascunho aberto em 15/11/26 06:54.

> Rascunho nao e tarefa: sem gate, sem criterio de aceite, fora da fila.
> Sai daqui de quatro jeitos: requisito · ADR · tarefa · descartado com uma linha.

## Como usar este arquivo

Este arquivo é a fonte única do épico enquanto ele não estiver cadastrado no mentor. Depois do cadastro, cada fatia ganha o próprio plano individual em `docs-mentor/tarefas/`, e este arquivo continua mandando na direção, nas decisões e na ordem.

Qualquer janela ou IA que retomar o trabalho:

1. Lê o `AGENTS.md` (portões e regra de ouro) e este arquivo inteiro antes de agir.
2. Confere o **Estado atual** e começa só pela fatia marcada como próxima.
3. Carrega as habilidades listadas para a fatia (seção Habilidades).
4. Não pula fatia, não começa fatia sem plano individual aprovado no Portão 1 e não muda decisão aprovada sem nova aprovação.
5. Ao encerrar a sessão, atualiza o **Estado atual** e acrescenta uma linha no **Histórico de revisões**: o que mudou, por quê e quem (pessoa ou modelo). Nunca reescreve o passado como se o imprevisto tivesse sido previsto.
6. Separa sempre medição, dado de fabricante, valor derivado e hipótese.
7. Depois de editar este arquivo, atualiza a revisão registrada no mentor, senão o épico aponta para uma versão velha:
   `node mentor.mjs plano registrar --arquivo docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md --titulo "Simulador de sorteio de alta fidelidade"` e
   `node mentor.mjs task vincular-plano TASK-RF-023 PLAN-2026-11-15--simulador-de-sorte`.
   Conferência sem alterar nada: `node mentor.mjs plano status PLAN-2026-11-15--simulador-de-sorte`.

## Estado atual

- **Fase:** épico aprovado e cadastrado em 15/11/2026 (decisões D1 a D5). A F1 (`TASK-RF-024`) foi executada e concluída em 15/11/2026; o registro está em `docs-mentor/tarefas/concluidas/`.
- **Quem conduz a F1:** Claude, uma frente de pesquisa por vez, com fonte direta; o roteiro fica em `processo de pesquisa - bola de sorteio.md`, e qualquer frente pode ser refeita em outra IA a partir dele.
- **Dossiê da F1 pronto em 15/11/2026:** `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/`, com os 22 campos de `BallProfile` na síntese. Veredito: basta para a F2; atrito entre bolas, atrito com policarbonato e restituição medida da bola real bloqueiam a F4 e a F5.
- **Rodada 2 da pesquisa (NotebookLM), integrada em 15/11/2026:**
  - perguntas N1 a N13 e o balanço da conferência em `processo de pesquisa - bola de sorteio.md`; respostas brutas em `Resposta - rodada 2 - NotebookLM.md`;
  - nenhum valor do perfil mudou; as faixas de rigidez cresceram;
  - a restituição ganhou duas medições de esferas maciças: lacrosse com 0,82 constante de 0,8 a 3,6 m/s e NBR amortecida;
  - surgiu um risco para a F5, a parede fina do globo;
  - o atrito continua sem medição: as tabelas do NotebookLM saíram de um relatório gerado pelo próprio caderno.
- **Rodada 3 (outras IAs com busca na web), integrada em 15/11/2026:**
  - a ND049-19 foi lida inteira e confirma 130 ± 20 lbf;
  - entrou um segundo fabricante de bola de borracha natural de cerca de 50 mm (Pierce-Roberts);
  - entrou o par medido mais próximo do atrito com o globo: borracha contra vidro liso, μ cinético de 0,90 a 1,40;
  - nenhum valor do perfil mudou.
- **Validação manual da F1 aprovada em 15/11/2026:** o mantenedor aprovou o arquivo 3 como base da F2.
- **F1 concluída em 15/11/2026 (Portão 2).** O push é um ato separado.
- **F3 (`TASK-RF-026`) concluída em 15/11/2026 (Portão 2).**
- **F2 (`TASK-RF-025`) concluída em 15/11/2026 (Portão 2):**
  - `CANONICAL_LOTTERY_DRAW` no código, com a flag `--bola-sorteio` e a suíte headless em 8/8 a 95,1%;
  - 150 testes passando e os gates check, clippy, test e build aprovados;
  - documentação tripartite em `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/`;
  - validação manual aprovada pelo mantenedor no 3D.
- **F4 (`TASK-RF-027`) concluída em 15/11/2026 (Portão 2, commit `f25789d`, publicado):**
  - passo de cena com ilhas de contato (`src/physics/scene.rs`) e lei do par (`src/physics/ball_contact.rs`), na ADR DIR-ADR-005-01;
  - 13 testes de cena, vistos falhando antes, contra Hertz, Coulomb, restituição, momento, energia, pêndulo de Newton, pilha e determinismo; 163 testes na suíte;
  - a bola sozinha não mudou: o teste compara bit a bit;
  - benchmark de CPU em release, com 60 bolas num leito de 2 a 3 camadas agitado e sem repouso: de 0,306 a 0,346 s de CPU por segundo simulado, contra 0,5. A P2 (tempo real) cabe sem o micro-passo adaptativo.
  - *Achado de 16/11/2026, no plano da F6:* o benchmark usou passo de cena de 1/240 s (micro-passo de ~65 µs). No passo real dos modos (240 Hz × 4 subpassos), micro-passos fixos de ~20 µs custariam cerca de 3,3 vezes mais. A F6a propõe o micro-passo pelo tempo de contato do perfil e mede no passo real.
- **F6 planejada antes da F5 (16/11/2026), por decisão do mantenedor:**
  - o globo roda com parâmetros provisórios, e a F5 calibra depois;
  - a `TASK-RF-029` passou a depender da F4;
  - plano da F6a apresentado no Portão 1: câmara, rotores e mistura no modo `--sorteio`, com modelo 3D por script no Blender;
  - a F6b (captura, canaleta e ciclo do sorteio) vira tarefa nova depois da aprovação.
- **Estrutura da Stresa confirmada pelo mantenedor (16/11/2026)** e medida em 10 fotos:
  - faixa da frente fixa, com o aro e a janela;
  - calota de trás girando, com 4 pás transparentes;
  - cubo no eixo vindo de trás, com 3 hastes inclinadas girando no sentido oposto;
  - esfera de ~0,70 m por fora.
  - Corrige a F3, que punha o cubo na frente e descrevia a esfera inteira parada.
- **Resultado da pesquisa da F3 (15/11/2026, validação manual aprovada):**
  - **Contato entre bolas (Pesquisa 12):** Hertz com grandezas do par, mola tangencial com histórico e limite de Coulomb, rolamento e pivô, e regra de combinação por par, dentro da D3. Os testes de Chung e Ooi (1, 7, 8 e 9) são a validação da F4.
  - **Globo (modo Sorteio):** a Stresa tem esfera transparente parada, de 700 mm, em pé, com duas peças coaxiais de barras radiais girando em sentidos opostos num eixo horizontal (patente US6145836A da Ryo-Catteau). A captura é por gravidade: alçapão no fundo, tubo e rampa. As máquinas das transmissões da Caixa têm esse desenho.
  - **Velocidades:** as bolas formam uma camada de cerca de 8 cm no fundo, e os impactos ficam abaixo de cerca de 3,6 m/s.
  - **Parede:** provavelmente de acrílico (PMMA), não de policarbonato.
- **Decisão pendente do mantenedor:** fazer ou não o ensaio caseiro antes da F5 (queda filmada, plano inclinado e rolamento).
- **F6a (`TASK-RF-029`) concluída em 16/11/2026 (Portão 2), com a validação manual aprovada pelo mantenedor:**
  - modo `--sorteio`, com o globo no 3D (modelo gerado por script no Blender a partir de `assets/sorteio/globo_stresa.json`);
  - fronteiras cinemáticas na cena (DIR-ADR-006-01);
  - 8 testes do globo, vistos falhando antes; 171 testes na suíte;
  - benchmark no passo real do modo: 0,309 a 0,313 s de CPU por segundo simulado, nenhuma bola fora.
  - Ficam para a F5: só 6% das bolas acima do centro (o vídeo mostra mais) e bolas prensadas entre a ponta da haste e a parede (folga de ~3,5 cm medida nas fotos).
- **Portão 1 da F6a aprovado (16/11/2026):**
  - divisão da F6 (F6b = `TASK-RF-031`);
  - ordem F6a → F6b → F5 → F7;
  - P4 respondida (sem escoamento do ar);
  - micro-passo pelo tempo de contato.
- **Avaliação do mantenedor depois da F6a (16/11/2026):** a F6a foi aprovada como começo, mas ainda não serve ao objetivo por inteiro.
  - As bolas devem começar nos tubos e cair no globo ao iniciar.
  - A estrutura do globo, das hastes e das pás seguiu as fotos só como orientação, e por isso as bolas sobem pouco.
  - Falta o principal: o buraco e o mecanismo de saída, como na ficha.
  - O objetivo e os dados de vídeo estão na ficha do mantenedor: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/03 - Ficha do globo para o modelo 3D funcional.md`.
- **F6b (`TASK-RF-031`) concluída em 01/12/2026 (Portão 2, commit `5420f2a`, publicado):**
  - modelo 3D único `assets/sorteio/globo_stresa_th.glb` exportado de `globo3-catraca-completo-editato-th-2.8.1-atual.blend` com pás dianteiras simetrizadas em 3×120° (`ferramentas/blender/preparar_globo_th.py`);
  - 10 tubos de carga com correção do efeito orbital giroscópico de Routh (queda limpa em `0,33–0,53 s` em 10/10 sementes `2026..=2035`), física analítica completa da catraca rotativa, calha frontal em V, pino-trava retrátil e zigue-zague;
  - alinhamento 3D exato da haste, pedestal e pás do agitador ao `th-2.8.1` (eliminando desvio de `24,5 mm` / `5,72°`), números grandes sublinhados em SDF (`512×384`), rampas suaves (`smoothstep`) a `6,75 rpm` sincronizadas no cruzamento da pá em `270°`, overlay `[F9]`, otimização exata de pilha densa com benchmark em **`0,358`** (meta `≤ 0,50`), repouso antecipado em `Finishing` (`60/60` bolas dormindo a `120 FPS` pós-sorteio) e trava `max_delta = 1/30 s`;
  - 192 testes verdes, gates formais aprovados, relatório consolidado em `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md` e estudo humano em `docs-mentor/tarefas/concluidas/2026-12-01--19h00--TASK-RF-031--estudo-humano.md`.
- **Nova fase planejada (01/12/2026):** acabamentos realistas (materiais PBR, iluminação de estúdio, cenário de TV inspirado na referência, placar de tela grande e música de fundo) com arquitetura *Asset-First* portátil para testes futuros em múltiplas engines — planejamento prévio em `docs-mentor/rascunhos/planejamentos/2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md`.
- **Em aberto:**
  - aprovação da Etapa 1 dos acabamentos (materiais PBR e iluminação de estúdio);
  - calibração experimental (F5) e demonstrações (F7).

| Fatia | Tarefa | Situação |
|---|---|---|
| Épico | `TASK-RF-023` | aberto, na reserva |
| F1 · Dossiê de pesquisa da bola de sorteio | `TASK-RF-024` | concluída em 15/11/2026 |
| F2 · Bola de sorteio no código | `TASK-RF-025` | concluída em 15/11/2026 |
| F3 · Inventário e pesquisa de contato entre bolas | `TASK-RF-026` | concluída em 15/11/2026 |
| F4 · Contato bola–bola geral no solver | `TASK-RF-027` | concluída em 15/11/2026 |
| F5 · Calibração do contato da bola de sorteio | `TASK-RF-028` | depois da F6 (ordem revista em 16/11/2026) |
| F6a · Globo, rotores e mistura no modo `--sorteio` | `TASK-RF-029` | concluída em 16/11/2026 |
| F6b · Globo fiel às fotos, carga, captura, canaleta e ciclo do sorteio | `TASK-RF-031` | concluída em 01/12/2026 (`5420f2a`) |
| F7 · Demonstrações | `TASK-RF-030` | aguardando F5 |

## Pedido original

> "primeiro quero criar um simulador alta fidelidade nesse projeto de bolas, do sorteio. Tem que criar um ficha da bola do sorteio, igual as outras tem, em markdown primeiro, com os dados necessários. Depois pode-se criar a bola no codigo, só depois desenvover a fisica de contato entre bolas geral e especifico dessa, pesquisando antes se o que tem não for suficiente."

> "crie um arquivo de planejamento do epico, em markdown, que vai mante a consistencia disso mesmo entra janelas e IAs diferentes."

> "isso não é do projeto da mega sena, vai ajudar, mas é do projeto de fisica de bolas."

## Objetivo

Um modo do motor que simula, em alta fidelidade física, um sorteio por globo giratório com 60 bolas numeradas de borracha maciça: as bolas se misturam, batem umas nas outras e no globo, e uma é capturada por vez. É demonstração, não réplica. O resultado de um sorteio real não pode ser reproduzido, porque o sistema é caótico, mas o mecanismo físico pode.

**Problema canônico:** escoamento granular em tambor rotativo (*rotating drum*), simulado pelo método dos elementos discretos (DEM, Cundall e Strack, 1979), com contato esfera–esfera viscoelástico (Hertz com amortecimento Hunt–Crossley), atrito tangencial com giro e sensibilidade às condições iniciais.

**Fora do escopo deste épico:**
- o projeto de análise de loterias e qualquer estatística de resultados reais. Ele pode usar o simulador no futuro, mas nenhuma decisão daqui depende dele;
- versão para navegador (WASM), modelo simplificado para milhares de sorteios em lote e gravação de trajetórias para outros programas;
- identidade visual da Caixa ou de qualquer loteria real;
- extração do núcleo `src/physics/` para um crate separado (decisão própria, se um dia for necessária).

## Hipótese do épico

Estender o solver próprio com contato contínuo esfera–esfera entre várias bolas e com uma casca esférica giratória permitirá simular 60 bolas de 66 g e 50 mm se misturando num globo. A simulação deve conservar o momento, não ganhar energia além da tolerância declarada, repetir-se exatamente com a mesma semente e ter custo medido que permita assisti-la.

## Sinal de desvio

Rever a direção antes de seguir para a F5 se, na F4:
- uma pilha de bolas em repouso não ficar estável (tremor ou ganho de energia) com o passo de 240 Hz × 4 subpassos e os micro-passos de contato;
- o custo medido para 60 bolas ficar tão alto que nem a câmera lenta torne o modo assistível (o alvo de desempenho é a pergunta P2);
- algum modo existente mudar de comportamento (qualquer teste atual quebrar).

## Decisões

| ID | Decisão | Estado |
|---|---|---|
| D1 | Ordem dos documentos da bola | aprovada em 15/11/2026 |
| D2 | Onde o simulador vive | aprovada em 15/11/2026 |
| D3 | Contato bola–bola no solver próprio, por penalidade viscoelástica | aprovada em 15/11/2026; vira ADR na F4 |
| D4 | Contato geral para qualquer par de perfis; calibração específica para a bola de sorteio | aprovada em 15/11/2026 |
| D5 | Determinismo por semente na mesma plataforma e no mesmo binário | aprovada em 15/11/2026 |

**D1 · Ordem dos documentos da bola.** O pedido é uma ficha em markdown primeiro, com os dados necessários. O roteiro do projeto (`ball-lifecycle-engineer`) manda criar a *Ficha técnica e auditoria no código* por último, porque a função dela é espelhar o que foi validado no código. As duas coisas se conciliam assim:
- **Primeiro (F1):** o dossiê de pesquisa em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/`, nos quatro arquivos padrão das outras bolas. O arquivo 3 (*Síntese em uma única bola*) é a ficha de dados antes do código: cada campo do perfil com valor, faixa, situação e fonte.
- **Depois do código (F2):** a estrutura tripartite em `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/<N> - Bola de Sorteio/`, com a ficha técnica de auditoria por último. `<N>` é o próximo número livre na hora da F2 (hoje seria 10).
- **Descartado:** escrever a ficha de auditoria antes e reescrevê-la no fim. Ela documentaria valores não validados como se estivessem no código, contra o roteiro.

**D2 · Onde vive.** Modo novo no produto, `cargo run -- --sorteio`, num módulo próprio (`src/sorteio/`) que reaproveita `src/physics/`, como `--carrinho`, `--falta` e `--desafio`.
- Descartado: laboratório descartável (o simulador é para continuar usando) e binário ou crate separado (exigiria reorganizar o crate, fora do escopo).

**D3 · Contato bola–bola no solver próprio.** Mesma família do contato com planos e corpos: força por penalidade viscoelástica (lei de potência ou Hertz, com amortecimento Hunt–Crossley), atrito de Coulomb regularizado com giro, e reação igual e oposta nas duas bolas nos mesmos micro-passos. É uma mudança de arquitetura, porque o passo deixa de ser por bola e passa a ser da cena inteira. Por isso vira ADR em cerimônia Strict, estendendo a DIR-ADR-003-01.

| Prática | Situação |
|---|---|
| Penalidade viscoelástica contínua (DEM "macio") | Recomendada: tempo de contato emergente, igual ao resto do motor |
| Impulsos sequenciais (estilo Box2D e Bullet) | Descartada: fixa o tempo de contato, que é o diferencial do projeto |
| Contato rígido com problema de complementaridade (LCP) | Descartada: custo alto e perde a deformação |
| Rapier ou Avian | Descartada pela DIR-ADR-003-01: duas autoridades sobre a bola |
| Códigos DEM prontos (LIGGGHTS, Yade, MercuryDPM) | Fora do motor; servem só como referência de validação, se precisar |

**D4 · Geral e específico.** O contato bola–bola funciona para qualquer par de perfis, combinando os materiais como a Pesquisa 6 faz para bola e superfície. A F5 calibra o caso específico: bola de sorteio contra bola de sorteio e contra o globo.

**D5 · Determinismo.** A mesma semente, na mesma plataforma e no mesmo binário, dá o mesmo sorteio bit a bit, provado por teste. Toda aleatoriedade vem de uma semente registrada; o padrão já existe no Xorshift64* de `BallCondition::rng_state`. Igualdade entre plataformas diferentes não é exigida: a compatibilidade declarada do projeto é Linux Ubuntu x86_64.

## Contrato entre fatias

- **Unidades e precisão:** SI, física em `f64`, `f32` só na interpolação visual; nenhum `Vec` alocado no laço de subpassos (decisões irreversíveis do contexto).
- **Passo:** 240 Hz com 4 subpassos, como os outros modos. Micro-passos de contato escolhidos pelo tempo de contato do perfil, com pelo menos 50 por contato. *Até 16/11/2026 eram ~20 µs fixos, como em `integrate_contacts`; a mudança foi aprovada no Portão 1 da F6a.*
- **Bola:** perfil canônico no padrão `CANONICAL_*`, com variante em `BallCategory`; o nome é definido no plano da F2.
- **Globo (mudado em 15/11/2026 pela resposta à P3, aprovado no Portão 1 da F3):** o modelo de referência é a Stresa da Ryo-Catteau, com esfera de 700 mm, sistema de mistura de rotação reversa dupla e até 100 bolas. Ela recebe as 60 bolas de 66 g e 50 mm da Caixa, combinação que é decisão de projeto. O mecanismo exato sai da F3. Diâmetro, rotações, tempo de mistura e captura são parâmetros, não constantes escondidas. Antes da mudança, o contrato previa uma casca esférica de policarbonato girando num eixo horizontal só.
- **Física só no solver próprio** (DIR-ADR-003-01). Nenhuma dependência nova sem aprovação própria.
- **Telemetria mínima:** energia total, momento linear e angular, contatos por passo, tempo de CPU por segundo simulado e bolas capturadas.
- **Modos existentes intactos:** todo teste atual continua passando em todas as fatias.
- **Nomes de arquivo sem `:`**, que o Windows não aceita (ver o commit `2822e30`).

## Dados já levantados sobre a bola

Levantados em 15/11/2026, em notícias e notas da Caixa sobre o globo da Mega-Sena, adotado como referência física. Nenhum destes valores foi medido pelo projeto.

| Dado | Valor | Situação | Fonte |
|---|---|---|---|
| Material | borracha maciça | declarado pela Caixa | Times Brasil; Itatiaia; Gazeta SP |
| Massa | 66 g | declarado, sem tolerância | idem |
| Diâmetro | 50 mm (R = 25 mm) | declarado, sem tolerância | idem |
| Densidade | cerca de 1,01 g/cm³ | derivado de massa e diâmetro | cálculo |
| Área frontal | 1,963 × 10⁻³ m² | derivado | cálculo |
| Inércia | 1,65 × 10⁻⁵ kg·m² (α = 0,4) | derivado, supondo esfera homogênea | cálculo |
| Quantidade | 60 bolas, de 01 a 60, num globo único | declarado | globo único desde o concurso 1.140 (31/12/2009); antes, duas esferas |
| Cores | 10 cores pelo algarismo final, 6 bolas por cor | imprensa, incompleto: finais 2, 3 e 4 sem cor confirmada | NSC Total |
| Globo | policarbonato | imprensa, a confirmar | Olhar Digital (texto com imagens geradas por IA) |
| Aferição | periódica, por instituto de metrologia contratado | declarado pela Caixa | Times Brasil |

**Fabricante de referência (Ryo-Catteau, França), enviado pelo mantenedor em 15/11/2026:**

| Dado | Valor | Situação | Fonte |
|---|---|---|---|
| Bolas maciças | borracha natural maciça, com números ou símbolos vulcanizados | fabricante | Ryo-Catteau, página de bolas |
| Bolas compostas | envelope externo de borracha natural maciça, com números vulcanizados | fabricante | idem |
| Diâmetros oferecidos | 33, 40, 50, 70 e 83 mm; a tabela marca 50 mm como "Multi" e 70 e 83 mm como "Mono", sem definir os termos | fabricante | idem |
| Certificação | logotipos de Bureau Veritas, World Lottery Association, CIBELA e The European Lotteries, sem norma ou ensaio detalhado | fabricante | idem |
| Máquina Stresa | esfera de 700 mm, mistura por "rotação reversa dupla", até 100 bolas | fabricante | Ryo-Catteau, página da Stresa |

A página não informa massa, tolerâncias, dureza nem densidade das bolas, nem o mecanismo de captura, a velocidade de rotação ou o tempo de mistura da Stresa. Não há confirmação de que a Caixa use bolas ou máquinas da Ryo-Catteau; a bola maciça de borracha natural de 50 mm é compatível com o que a Caixa declara.

**Desconhecido, a levantar na F1 e na F3:**
- restituição em função da velocidade, rigidez e tempo de contato;
- dureza Shore A e composição exata da borracha (o fabricante de referência diz só borracha natural);
- atrito borracha–borracha e borracha–policarbonato, resistência ao rolamento e frenagem de giro;
- tolerâncias de fabricação;
- diâmetro do globo, velocidade e sentido de rotação, tempo de mistura, pás ou relevos internos e mecanismo de captura. Há vídeos de sorteios gravados no canal oficial da Caixa no YouTube.

Fontes:
- Times Brasil: https://timesbrasil.com.br/brasil/mega-da-virada-caixa-esclarece-o-mito-da-bolinha-mais-leve/
- Itatiaia: https://www.itatiaia.com.br/brasil/mega-da-virada-bolinhas-do-sorteio-tem-pesos-diferentes-caixa-se-posiciona-sobre-polemica/
- Gazeta SP: https://www.gazetasp.com.br/cotidiano/mega-da-virada-se-aproxima-e-caixa-alerta-para-fake-news-sobre-loteria/
- NSC Total: https://www.nsctotal.com.br/?p=7349148
- Olhar Digital: https://olhardigital.com.br/2026/03/26/curiosidades/a-tecnologia-de-seguranca-que-protege-o-sorteio-da-mega-sena-contra-qualquer-tipo-de-fraude/
- Método de duas esferas até 2009: https://core.ac.uk/download/230338319.pdf
- Ryo-Catteau, bolas: https://www.ryo-catteau.com/pt/bolas.htm
- Ryo-Catteau, máquina Stresa: https://www.ryo-catteau.com/pt/stresa.htm

## Evidência do motor

Avaliação de 15/11/2026, no commit `2822e30`.

- **Núcleo independente do Bevy:** `src/physics/` usa só a biblioteca padrão e a matemática própria em `f64` de `math.rs`. O MuJoCo aparece só em `physics/biomecanica.rs`.
- **Uma bola por vez:** `step_single_ball` e `step_ball_with_bodies` recebem uma bola, sem acesso às outras. Todos os modos têm uma bola.
- **Peças sem uso:** `analytical_toi_sphere_sphere` e `SpatialHashGrid` existem em `solver.rs`, mas nada os chama.
- **Superfícies:** planos infinitos (`CollisionPlane`) e caixas arredondadas convexas (`RoundedBox`). Os corpos só se movem no plano do piso (x, z e guinada). `ShapeMotion` já soma o movimento da superfície no contato.
- **Contatos por bola:** no máximo 4 com planos (`MAX_PLANE_CONTACTS`).
- **Micro-passos:** `n_sub = ceil(dt / 20 µs)`, limitado entre 8 e 64, em `integrate_contacts`.
- **Modelo mais próximo da bola de sorteio:** o perfil `CANONICAL_SUPERBALL` (esfera maciça, `NonPressurized`, `ElastomerPowerLaw`).
- **Testes:** cerca de 70 no núcleo, incluindo varreduras que provam que nenhuma colisão cria energia.
- **Desempenho não medido:** o Rust não está instalado no Windows nem no WSL da máquina usada nesta avaliação. Estimativa grosseira: com as bolas quase sempre em contato, 60 bolas × cerca de 50 mil micro-passos por segundo dão perto de 3 milhões de passos de bola por segundo simulado, mais os pares.

## Fatias, planejamento em ondas

A ordem segue o pedido do mantenedor: dados da bola, depois a bola no código, depois o contato entre bolas. Só a F1 está detalhada. As outras são resultados esperados e recebem plano individual, arquivo por arquivo, antes de entrar no ciclo.

Ordem: F1 → (F2 e F3) → F4 → F5 → F6 → F7. *Revista em 16/11/2026 pelo mantenedor: a F6 vem antes da F5. Proposta no Portão 1 da F6a: F6a → F6b → F5 → F7.* F2 e F3 podem correr em paralelo, uma em código e a outra só em pesquisa, seguindo `.mentor/processos/trabalho-paralelo.md`.

### F1 · Dossiê de pesquisa da bola de sorteio

Sem código. Cria a pasta `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/` no mesmo padrão da `superball/`:

| Arquivo | Conteúdo |
|---|---|
| `processo de pesquisa - bola de sorteio.md` | As perguntas de cada etapa, adaptadas do processo da Super Ball, para fazer a qualquer IA ou fonte |
| `1. Levantamento de características estáticas - bola de sorteio.md` | Bolas de sorteio reais (Caixa e fabricantes como a Ryo-Catteau) e borrachas maciças comparáveis: massa, diâmetro, densidade, composição, dureza Shore A, homogeneidade e inércia |
| `2. Levantamento de movimento e comportamento físico - bola de sorteio.md` | Ensaios com esferas maciças de borracha de 40 a 60 mm: restituição por velocidade, tempo de contato, rigidez, atrito com borracha e com policarbonato, rolamento e giro |
| `3. Síntese em uma única bola de sorteio.md` | A ficha de dados antes do código: cada campo de `BallProfile` com valor, faixa, situação e fonte |
| `4. Funções e variáveis para o motor de física - bola de sorteio.md` | Como cada valor entra nas funções do motor, no formato do arquivo 4 da Super Ball |

**Critérios de aceite:**
1. Todo campo de `BallProfile` tem valor no arquivo 3, com situação (medido, fabricante, derivado ou hipótese a calibrar) e fonte.
2. Valores de fabricantes ou tamanhos diferentes não são misturados nem transferidos sem aviso.
3. As lacunas ficam listadas como perguntas em aberto.
4. `git diff --stat -- src` vazio.

**Esforço preliminar H/IA:** M/M.

### F2 · Bola de sorteio no código

Segue o inventário do `ball-lifecycle-engineer`: perfil em `profile.rs`, suíte headless em `ai_calibration.rs`, teste em `physics/mod.rs`, material, flag e telemetria em `main.rs`, e o `README.md`. Só a bola sozinha: queda, quique, rolamento e paredes. Como não há norma de federação para bola de sorteio, os alvos dos testes vêm da F1 e são declarados como tal. Termina com a estrutura tripartite, com a ficha técnica de auditoria por último.

**Esforço preliminar H/IA:** M/M.

### F3 · Inventário e pesquisa de contato entre bolas

Primeiro confere o que já existe; só pesquisa o que faltar.
- **Já existe:** Pesquisa 3 (Hertz esfera–esfera e Hunt–Crossley), P51 e P52 (duas bolas alinhadas: Cross 2007; Berdeni, Champneys e Szalai 2015), Pesquisa 6 (combinação de materiais), Pesquisa 10 (CCD) e Pesquisa 11 (passo e estabilidade).
  - *Correção feita no inventário da F3 (15/11/2026):* a P51 e a P52 estão em `pesquisas-iniciais-racunhos/temas-pesquisa/`. Elas tratam de Kajiyama (2019), teoria com e = 1, e da falta de dados reais de bolas empilhadas. As referências Cross 2007 e Berdeni et al. não aparecem nelas.
  - A Pesquisa 10 tem só a pergunta; a resposta está vazia.
  - A mola tangencial de Mindlin com limite de Coulomb está em `01_fisica_inicial/05_atrito_spin_rolamento.md`.
- **Lacunas prováveis:** atrito tangencial entre duas esferas que giram; vários contatos simultâneos e pilhas em repouso; parâmetros borracha–borracha; regimes do tambor rotativo pelo número de Froude (rolamento, cascata, catarata, centrifugação); mistura e captura.
- **Com a Stresa (P3):** a F3 também levanta o mecanismo de rotação reversa dupla, a geometria, as rotações, a captura e a compatibilidade com bolas de 50 mm, em patentes, vídeos e documentação.
- **Onde vai:** a física geral em `pesquisa-fisica-geral/`, como a próxima pesquisa numerada; o globo e a captura em `pesquisa-modos/Sorteio/`, conforme a decisão de 21/10/2026 sobre pesquisas por modo de jogo.
- **Saída:** a lei de contato escolhida e os casos de validação com dados experimentais para a F4.

**Esforço preliminar H/IA:** M/M.

### F4 · Contato bola–bola geral no solver

Passo de cena para N bolas; contato contínuo esfera–esfera com atrito, giro e reação nas duas bolas; vários contatos por bola; a ADR da D3. Até cerca de 100 bolas, testar todos os pares basta (1.770 pares para 60 bolas); `SpatialHashGrid` fica para N maior. O caminho de uma bola sozinha não muda.

**Testes esperados:** conservação de momento; varredura sem ganho de energia; duas bolas alinhadas contra os dados da P51; pilha em repouso estável; determinismo bit a bit; custo de CPU medido com 60 bolas.

**Esforço preliminar H/IA:** G/G.

### F5 · Calibração do contato da bola de sorteio

Bola de sorteio contra bola de sorteio e contra policarbonato, com os dados da F1 e da F3, e atualização da ficha técnica e do registro de alterações da bola. *Achado da F3 (15/11/2026): a parede da Stresa é provavelmente de acrílico (PMMA), como a da Myosotis do mesmo fabricante; a F5 calibra contra acrílico, salvo dado em contrário.*

**Esforço preliminar H/IA:** M/M.

### F6 · Globo giratório e modo `--sorteio`

Casca esférica interna (forma côncava nova) e o mecanismo de rotação reversa dupla da Stresa, conforme a F3 (corpos cinemáticos em 3D, além dos corpos planos de hoje), mecanismo de captura, modelo 3D do globo (Blender por script, exportado em glTF), câmera, HUD e telemetria. Pode precisar ser dividida em duas tarefas. *Até 15/11/2026, a descrição previa giro em torno de um eixo horizontal só; mudou com a P3.*

*16/11/2026: o plano da `TASK-RF-029` propõe dividir a fatia:*
- *F6a, nesta tarefa: câmara, rotores, mistura e o modo `--sorteio` com o modelo 3D;*
- *F6b, tarefa nova: saída, comporta, suporte, canal, bandeja, carga pelos tubos, ciclo do sorteio e bolas numeradas.*

*Objetivo da F6b e dados de vídeo: a ficha do mantenedor (`docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/03 - Ficha do globo para o modelo 3D funcional.md`). Na avaliação dele (16/11/2026), a geometria das hastes e das pás da F6a precisa seguir as fotos com rigor, por sobreposição, e não só como orientação.*

**Esforço preliminar H/IA:** G/G.

### F7 · Demonstrações

Efeito borboleta (dois globos com uma bola deslocada 1 nm), repetição exata por semente, bola com massa alterada e tempo de mistura até a uniformidade.

**Esforço preliminar H/IA:** M/M.

## Riscos

- **Custo de CPU:** contato quase permanente com micro-passos de 20 µs. Medir na F4 antes de investir no globo.
- **Pilhas instáveis:** tremor e ganho de energia são o defeito clássico do contato por penalidade; os testes da F4 prendem isso.
- **Dados da bola:** quase nada é medido; muitos parâmetros vão nascer como hipótese a calibrar.
- **Parede fina do globo (achado da F1, rodada 2):** contra uma parede fina de policarbonato, parte da energia do impacto vira vibração da parede (teoria de Zener). A restituição contra o globo pode então ser menor que contra plano rígido. A F5 decide se modela isso ou se mede. *A F3 indica parede de acrílico com espessura desconhecida; o risco continua aberto.*
- **Corpos girando em 3D (achado da F3):** as barras da Stresa giram num eixo horizontal, e o motor hoje só move corpos no plano do piso. A F6 precisa de corpos cinemáticos que giram em 3D e de contato esfera–cápsula; é parte do motivo pelo qual a F6 pode ser dividida.
- **Regressão:** a F4 mexe em `solver.rs` (3.219 linhas), que serve a todos os modos. O caminho de uma bola fica intacto e a suíte inteira roda.
- **Ambiente:** sem Rust na máquina Windows usada em 15/11/2026; as fatias com código rodam onde o projeto compila. *Atualização de 15/11/2026:* Rust 1.100 (MSVC), Build Tools 2022 e MuJoCo 3.17.0 para Windows foram instalados nessa máquina. O projeto compila, 149 testes passam (3 ignorados) e a janela 3D roda. O `-Wl,-rpath` de Linux do `.cargo/config.toml` só gera o aviso LNK4044.

## Achados fora do escopo (AGENTS.md §6)

- **Requisito contradito pelo código:** o contexto declara a meta de portabilidade "Rust puro com Bevy sem bindings nativos externos em C/C++", mas `mujoco-rs` é um binding de C. A decidir fora deste épico.
- **`target/` versionado:** 141 arquivos de saída de compilação estão no Git.
- **Mentor e nomes de arquivo acentuados (achado da F1, 15/11/2026):** o `task finalizar` compara a saída do Git com o `plano.muda`. Com `core.quotepath` ligado (padrão do Git), nomes com acento saem escapados em octal, o mentor troca as barras invertidas, e os arquivos declarados aparecem como "fora do plano.muda". Contorno usado: `core.quotepath=false` só no comando, por variável de ambiente. Correção a fazer em `.mentor/` (ler o Git com `-z` ou com `core.quotepath=false`).
- **Modelos pneumáticos aplicados a todas as bolas (achado da F2, 15/11/2026):**
  - o solver aplica a todas as bolas a catapulta por amassamento (`squash_impulse_boost` 0,48, em `BallCondition::from_profile`) e o endurecimento progressivo (`1 + 1,6 s + 4,5 s²`), os dois pensados para bolas de ar;
  - na F2, a catapulta foi zerada só para a bola de sorteio, com aprovação do mantenedor;
  - Super Ball, golfe e beisebol, maciças, continuam com os dois efeitos e com os alvos calibrados assim;
  - revisar isso é escopo de outra tarefa.
- **Mentor marca o requisito como implementado ao fechar uma fatia (achado da F1, 15/11/2026):** em `.mentor/scripts/cmd-tarefa.ts`, o fechamento de qualquer tarefa do tipo RF, RN ou RNF põe o requisito vinculado em `implementado`, mesmo quando ela é fatia de um épico aberto. Ao fechar a TASK-RF-024 (só a pesquisa), o RF-7 ficou como implementado. Correção a fazer em `.mentor/`: só marcar quando a tarefa não for fatia, ou quando o épico fechar.

## Decisões aplicáveis

- **DIR-ADR-003-01** (contato no solver próprio): cumprida, e estendida pela ADR da D3.
- **Pesquisas por modo de jogo** (21/10/2026): o dossiê da bola fica em `pesquisa-bolas/`; o globo e a captura, em `pesquisa-modos/Sorteio/`.
- **Bevy 0.20 estável:** sem crates novas.
- **Decisões irreversíveis do contexto:** física em `f64`; nenhum `Vec` alocado no laço de subpassos.

## Reuso

- **Existentes:** `step_ball_with_bodies`, `integrate_contacts`, `ShapeMotion`, `RoundedBox`, `ContactBody`, `analytical_toi_sphere_sphere`, `SpatialHashGrid`, o modelo `ElastomerPowerLaw` do `CANONICAL_SUPERBALL`, a suíte de `ai_calibration.rs`, as varreduras de energia de `solver.rs`, o padrão dos modos `--carrinho`, `--falta` e `--desafio`, e o processo de pesquisa da `superball/`.
- **Novos:** a pasta de pesquisa da bola (F1), o perfil (F2), a pesquisa de contato e a de modo (F3), a ADR e o passo de cena (F4) e o módulo `src/sorteio/` (F6).

## Habilidades

| Fatia | Habilidades |
|---|---|
| F1, F3 | `pesquisa-tecnica-de-jogos` |
| F2, F5 | `ball-lifecycle-engineer`, `bevy-ball-physics`, `physics-test-validator` |
| F4 | `bevy-ball-physics`, `physics-test-validator`, `test-design` |
| F6 | `port-oop-to-bevy-ecs`, `bevy-ball-physics`, `ui-design` |
| Planejamento de cada fatia | `planejamento` |

## Avaliação do épico

| | Tamanho | Complexidade | Dimensão dominante | Perfil | Effort |
|---|---|---|---|---|---|
| Planejamento | G | Alta | incerteza (dados da bola e do globo) | avançado | alto |
| Execução | XG, dividido em 7 fatias | Muito alta | profundidade de raciocínio (contato multi-corpo estável) | avançado | alto |

**Proporcionalidade:** pediram a ficha da bola, a bola no código, o contato entre bolas e um arquivo de planejamento. Proponho este rascunho e um épico de 7 fatias, das quais só a F1 está detalhada. É do tamanho do pedido porque o objetivo declarado é o simulador completo; F6 e F7 aparecem só como resultado esperado, sem autorização de execução.

## Discordância

- **O que eu faria diferente:** a ordem "ficha primeiro", ajustada na D1; e medir o custo do contato com 60 bolas logo no início da F4, antes de qualquer trabalho visual.
- **O que me preocupa:** a troca do passo por bola pelo passo de cena em `solver.rs`, e a falta de dados medidos da bola de sorteio.
- **O que existe pronto que faz 80% disso:** códigos DEM como LIGGGHTS, Yade e MercuryDPM simulam tambores rotativos com milhares de esferas. Não servem aqui porque ficam fora do motor e do contato viscoelástico calibrado, que é o objetivo do projeto.

## Perguntas em aberto para o mantenedor

1. **P1:** respondida em 15/11/2026: D1 a D5 aprovadas.
2. **P2:** respondida em 15/11/2026: **assistir em tempo real é requisito**, com a opção de ativar câmera lenta, como nos outros modos. A F4 mede o custo de CPU com 60 bolas e otimiza o contato até caber no tempo real. Se não couber com fidelidade total, a decisão volta ao mantenedor antes de reduzir fidelidade ou adotar pré-cálculo.
3. **P3:** respondida em 15/11/2026: o globo de referência é a **Stresa da Ryo-Catteau** (esfera de 700 mm, rotação reversa dupla, até 100 bolas). Isso muda o contrato do globo, que previa um eixo horizontal só; a mudança está proposta no plano da F3 (`TASK-RF-026`) e só entra no contrato depois do Portão 1.
4. **P4:** respondida em 16/11/2026, no Portão 1 da F6a: **não modelar o escoamento do ar dentro do globo**. Cada bola mantém o arrasto do motor com o ar parado; o vento que as pás e as hastes fazem fica de fora.

## Cadastro no mentor

Feito em 15/11/2026, depois da aprovação:
- requisito `RF-7` (`node mentor.mjs req nova`);
- épico `TASK-RF-023`, cerimônia Strict (`task nova`);
- fatias `TASK-RF-024` a `TASK-RF-030` (`task nova --fatia-de TASK-RF-023`), com o esforço e as dependências da seção Fatias; F4 e F6 em cerimônia Strict, as demais Standard;
- este arquivo como plano (`node mentor.mjs plano registrar`).

O registro do plano dá versão e revisão SHA-256, e `node mentor.mjs plano status` mostra o andamento sem alterar arquivos. Registrar não autoriza executar: cada fatia passa pelo Portão 1 com o próprio plano.

## Histórico de revisões

| Data | Quem | O que mudou |
|---|---|---|
| 15/11/2026 | Claude Opus 5.5, a pedido do mantenedor | Rascunho criado a partir da conversa e da avaliação do motor |
| 15/11/2026 | mantenedor | Aprovou as decisões D1 a D5 |
| 15/11/2026 | Claude Opus 5.5 | Acrescentou os dados da Ryo-Catteau enviados pelo mantenedor (bolas maciças de borracha natural de 50 mm e máquina Stresa); cadastrou RF-7, o épico TASK-RF-023 e as fatias TASK-RF-024 a TASK-RF-030; registrou o plano |
| 15/11/2026 | mantenedor | Aprovou o plano individual da F1 e pediu que o Claude conduzisse a pesquisa |
| 15/11/2026 | Claude Opus 5.5 | Preencheu o `plano_do_epico` do TASK-RF-023; iniciou a TASK-RF-024 |
| 15/11/2026 | Claude Opus 5.5 | Entregou o dossiê da F1 (processo de pesquisa e arquivos 1 a 4); aguarda a validação manual do mantenedor |
| 15/11/2026 | mantenedor | Abriu a rodada 2 da pesquisa no NotebookLM para os pontos fracos; perguntas N1 a N13 registradas no roteiro |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | O mantenedor trouxe as respostas da rodada 2. O Claude conferiu no original as afirmações que poderiam mudar valores e integrou nos arquivos 1 a 4 só as conferidas. Nenhum valor do perfil mudou; as faixas de rigidez cresceram; entrou o risco da parede fina para a F5. Atrito, rolamento e pivô continuam sem medição |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | O mantenedor passou o link do caderno; o Claude abriu as citações no Chrome dele. As tabelas de atrito e as afirmações novas sobre bolas de sorteio vêm de relatórios gerados pelo próprio caderno, então continuam fora. O dado da lacrosse vem da tese de Cermik (2017), foi conferido e entrou como medição (0,82 constante de 0,8 a 3,6 m/s). Regra nova no roteiro: excluir os relatórios gerados antes de perguntar ao caderno |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Rodada 3: o mantenedor trouxe respostas de outras IAs com busca na web. Entraram, depois de conferidos: a ND049-19 lida inteira (130 ± 20 lbf), a Pierce-Roberts (borracha natural, 2 in, ±0,25 g) e a medição de borracha contra vidro liso (μ cinético de 0,90 a 1,40). Nenhum valor do perfil mudou; o par com policarbonato continua com a F5 |
| 15/11/2026 | mantenedor | Revisou e aprovou o arquivo 3 (síntese) como base da F2; validação manual da TASK-RF-024 registrada no mentor. O ensaio caseiro antes da F5 segue a decidir |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Plano individual da F4 (`TASK-RF-027`, Strict) gravado e apresentado no Portão 1: passo de cena com ilhas de contato, lei do par da Pesquisa 12, ADR DIR-ADR-005-01 e benchmark de CPU com 60 bolas como critério de tempo real |
| 15/11/2026 | mantenedor | P2 respondida: tempo real é requisito, com câmera lenta opcional como nos outros modos |
| 15/11/2026 | Claude Opus 5.5 | F4 executada depois de aprovada no Portão 1. Resultados: testes de cena vistos falhando e depois verdes (13), suíte com 163 testes, bola sozinha bit a bit igual e benchmark de 60 bolas a 0,306–0,346 s de CPU por segundo simulado. Correções no caminho: torque do par em duas metades (momento angular) e mola tangencial com a rigidez do pico (pilha). O benchmark passou a usar o leito denso, porque a caixa larga subestimava os contatos. Os gates de debug rodaram num diretório de build separado, porque um link órfão do gate de testes, que estourou os 300 s, travou o `target/debug` |
| 15/11/2026 | mantenedor | Rodou o benchmark de contato no próprio terminal (razão 0,346, mesmos 40,2 pares em contato), conferiu os modos existentes no 3D e aprovou a F4; validação manual da TASK-RF-027 registrada no mentor |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Portão 2 da F4: TASK-RF-027 concluída (commit `f25789d`, publicado). Revisão leve com quatro achados como dívida; RF-7 de volta para pendente, com autorização |
| 16/11/2026 | mantenedor e Claude Opus 5.5 | O repositório mudou para o disco F:. O mantenedor trouxe a ficha do globo e 10 fotos, e confirmou a estrutura: 3 hastes presas no centro, girando contra as 4 pás transparentes da calota de trás, que gira. O Claude mediu a máquina nas fotos por proporção. O mantenedor escolheu planejar a F6 antes da F5. Plano da F6a gravado e apresentado no Portão 1, com a divisão da F6, a P4 e o micro-passo pelo tempo de contato |
| 16/11/2026 | mantenedor | Aprovou o plano da F6a no Portão 1 ("Aprovo"). Isso incluiu a divisão da F6 (F6b criada como `TASK-RF-031`), a ordem F6a → F6b → F5 → F7, a P4 (sem escoamento do ar) e o micro-passo pelo tempo de contato no contrato entre fatias |
| 16/11/2026 | Claude Opus 5.5 | F6a executada:
- geometria em JSON único e arquivo de pesquisa 02; correção do arquivo 01;
- fronteiras cinemáticas (`kinematic.rs`), contato bola–fronteira e micro-passo pelo tempo de contato na cena;
- montagem do globo, telemetria e benchmark (`globe.rs`); modelo 3D pelo Blender; modo `--sorteio` no Bevy, conferido por captura de tela.
- Resultados: 8 testes do globo (vermelho registrado antes); 171 na suíte; benchmark de 0,309 a 0,313 no passo real.
- Duas expectativas de teste foram corrigidas pela física: a casca girando arrasta a superfície da bola, não a bola para o lado; e a bola rola no fundo por alguns segundos antes de parar. |
| 16/11/2026 | mantenedor | Conferiu o modo `--sorteio` no 3D e aprovou a F6a ("Aprovo a F6a"); validação manual da TASK-RF-029 registrada no mentor |
| 16/11/2026 | mantenedor e Claude Opus 5.5 | Portão 2 da F6a: TASK-RF-029 concluída. Revisão leve com quatro achados (dois para a F5, dois como dívida); RF-7 de volta para pendente, com autorização |
| 16/11/2026 | mantenedor e Claude Opus 5.5 | Avaliação do mantenedor sobre a F6a (bolas nos tubos, estrutura fiel às fotos, buraco e saída como na ficha); ficha salva como arquivo 03 da pesquisa do modo. Plano da F6b (`TASK-RF-031`) escrito e salvo em documento, a pedido do mantenedor, para continuar no Linux; aguarda o Portão 1 |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Portão 2 da F2: TASK-RF-025 concluída. A revisão leve registrou dois achados como dívida (ganho por categoria no solver; faixas de rebote repetidas). Mesmos contornos: `core.quotepath=false` e, com autorização, RF-7 de volta para pendente |
| 15/11/2026 | mantenedor | Aprovou a bola de sorteio no simulador 3D; validação manual da TASK-RF-025 registrada no mentor |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | F2 executada depois de aprovada no Portão 1:
- a primeira rodada da suíte mostrou o bônus de catapulta inflando a restituição da bola macia;
- o mantenedor escolheu zerá-lo só para a bola de sorteio ("cada bola tem sua peculiaridade"), e o `solver.rs` entrou no escopo;
- resultado: suíte 8/8 a 95,1%, 150 testes e gates aprovados, documentação tripartite com a ficha por último;
- aguarda a validação manual |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Push da F3 feito. Plano individual da F2 (`TASK-RF-025`) gravado no JSON da tarefa e apresentado no Portão 1: inventário fechado do `ball-lifecycle-engineer`, flag `--bola-sorteio`, relatório `lottery_draw` e ficha técnica por último |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Portão 2 da F3: TASK-RF-026 concluída no mentor, com os quatro gates de código aprovados de verdade. Mesmos contornos da F1: `core.quotepath=false` e, com autorização do mantenedor, RF-7 de volta para pendente |
| 15/11/2026 | mantenedor | Aprovou a pesquisa da F3 como base da F4 e da F6; validação manual da TASK-RF-026 registrada no mentor |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Pesquisa da F3 entregue: Pesquisa 12 (contato entre bolas) e modo Sorteio (globo Stresa). O mecanismo veio da patente US6145836A e das fotos do fabricante. As máquinas da Caixa foram observadas nos vídeos que o mantenedor enviou: transmissões oficiais de 15/11/2026 e da Mega da Virada 2022, e vídeos de terceiros. Achados: parede provavelmente de acrílico; barras girando em 3D exigem técnica nova na F6. Aguarda a validação manual |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Ambiente Windows preparado a pedido do mantenedor (Rust, Build Tools, MuJoCo para Windows; Blender 5.2 já instalado). O mantenedor aprovou o plano da F3 no Portão 1; a TASK-RF-026 foi iniciada. O contrato do globo e as descrições da F3 e da F6 passaram a refletir a Stresa, e o inventário da F3 foi corrigido (P51, P52 e Pesquisa 10) |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | P3 respondida: globo de referência é a Stresa. Plano individual da F3 (`TASK-RF-026`) gravado no JSON da tarefa e apresentado no Portão 1; ele propõe a mudança do contrato do globo |
| 15/11/2026 | mantenedor e Claude Opus 5.5 | Portão 2 da F1: TASK-RF-024 concluída no mentor. O fechamento esbarrou em dois defeitos do mentor, registrados em Achados: nomes acentuados e requisito marcado como implementado ao fechar uma fatia. Com autorização do mantenedor, o RF-7 voltou para pendente |
| 01/12/2026 | mantenedor e Antigravity | Portão 2 da F6b (`TASK-RF-031` concluída, commit `5420f2a`, publicado): modelo único `globo_stresa_th.glb` (`th-2.8.1` simetrizado em 3×120°), física analítica da catraca/calha/pino-trava/zigue-zague, correção do efeito orbital de Routh nos tubos (`0,33–0,53 s`), alinhamento 3D exato das hastes/pedestal/pás (`5,72° / 24,5 mm`), números grandes sublinhados em SDF, rampas `smoothstep` a `6,75 rpm`, overlay `[F9]`, otimização exata de pilha densa (benchmark `0,358 ≤ 0,50`) e 192 testes verdes. Relatório salvo em `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md`. Abertura do planejamento prévio da fase de acabamentos (materiais PBR, iluminação, estúdio de TV, placar e música) com foco em portabilidade multi-engine (`docs-mentor/rascunhos/planejamentos/2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md`) |

## Destino

Virou épico com sete fatias no mentor em 15/11/2026, ligado ao requisito `RF-7`:

| Tarefa | Papel | Esforço H/IA | Cerimônia | Depende de |
|---|---|---|---|---|
| `TASK-RF-023` | Épico (não se executa) | G/G | Strict | — |
| `TASK-RF-024` | F1 · Dossiê de pesquisa da bola de sorteio | M/M | Standard | — |
| `TASK-RF-025` | F2 · Bola de sorteio no código, sozinha, com ficha técnica de auditoria | M/M | Standard | `TASK-RF-024` |
| `TASK-RF-026` | F3 · Inventário e pesquisa de contato entre bolas e do globo de sorteio | M/M | Standard | `TASK-RF-024` |
| `TASK-RF-027` | F4 · Contato bola–bola geral no solver, com passo de cena para várias bolas | G/G | Strict | `TASK-RF-025`, `TASK-RF-026` |
| `TASK-RF-028` | F5 · Calibração do contato da bola de sorteio com outras bolas e com o globo | M/M | Standard | `TASK-RF-031` (era `TASK-RF-027`) |
| `TASK-RF-029` | F6a · Globo da Stresa no solver e no 3D: câmara, rotores e mistura no modo `--sorteio` | G/G | Strict | `TASK-RF-027` (era `TASK-RF-028`) |
| `TASK-RF-031` | F6b · Globo fiel às fotos, carga pelos tubos, captura, canaleta e ciclo do sorteio no modo `--sorteio` | G/G | Strict | `TASK-RF-029` |
| `TASK-RF-030` | F7 · Demonstrações do sorteio: efeito borboleta, repetição por semente e bola alterada | M/M | Standard | `TASK-RF-028` (era `TASK-RF-029`) |

Ordem revista no Portão 1 da F6a (16/11/2026): F6a → F6b → F5 → F7. A F6 foi dividida, e a `TASK-RF-031` foi criada para a F6b.

Próximo passo: plano individual da `TASK-RF-024`, apresentado no Portão 1 antes de executar.

<!-- mentor:plano:fim -->
