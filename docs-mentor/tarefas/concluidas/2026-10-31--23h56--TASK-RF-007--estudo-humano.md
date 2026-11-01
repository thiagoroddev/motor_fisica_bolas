# TASK-RF-007 · Cinemática do chute e interface de preparação da falta

Plano de referencia: docs-mentor/rascunhos/planejamentos/cobranca-de-falta-chuteira/README.md
<!-- mentor:plano:inicio sha256="a953ba855ee2159453fbb864b21c0d09f998932f1a6416ad30f00f04cd54844f" -->

# Épico · Cobrança de falta com chuteira anatômica e impacto em câmera lenta

## Objetivo

Entregar um modo jogável de cobrança de falta (`cargo run -- --falta`) em que o jogador posiciona e configura livremente a aproximação e os ângulos de uma chuteira realista em relação à bola (ponto de impacto na casca, velocidade, ângulos 3D do tornozelo, rigidez articular), disparando um chute onde o impacto contínuo é apreciado em super câmera lenta, com deformação viscoelástica na GPU, transferência emergente de momento e rotação excêntrica (efeito/curva), e trajetória balística/aerodinâmica completa em direção ao gol com barreira.

## Problema

O motor já simula com fidelidade o contato contínuo viscoelástico de duas massas e a aerodinâmica da bola (demonstrados na bancada do carrinho RC da `TASK-RF-001` e nos testes normativos), bem como avaliou a perna física em laboratório no `TASK-SPIKE-001`. No entanto, a interação de chute no simulador principal ainda opera por um golpe instantâneo aproximado (`apply_articulated_strike`) com formas genéricas, sem uma representação anatômica fiel de um pé calçado com chuteira nem um modo de jogo focado em cobrança de bola parada onde a física de deformação, atrito e transferência de torque fora do centro possam ser examinadas em câmera lenta pelo jogador.

## Hipótese do épico

A modelagem de uma chuteira como colisor anatômico composto (peito do pé, chapa, trivela, bico e sola com travas), integrada ao solver contínuo de corpos rígidos a 240 Hz com massa efetiva biomecânica e desaceleração temporal adaptativa no contato ($\times 0,02$), produzirá trajetórias balísticas realistas (curvas de efeito Magnus, cavadinhas e chutes secos) emergentes puramente da geometria de impacto e do atrito, sem scripts artificiais de trajetória, permitindo ao usuário aprender intuitivamente a física do futebol.

## Sinal de desvio

Rever a direção se, na primeira fatia, o colisor composto da chuteira apresentar instabilidade numérica no solver de micro-passos a 240 Hz, gerar oscilações de penetração que deformem a malha visual de forma errática, ou se o custo computacional do contato composto impedir a execução a ~120 FPS no Bevy. Nesse caso, a geometria composta deve ser simplificada antes de avançar para a interface de jogo.

## Decisões aprovadas e diretrizes de stack

1. **Onde vive:** integrado nativamente ao produto como um novo modo de jogo (`cargo run -- --falta`), acessível via argumento CLI ou atalho no simulador principal, reaproveitando os módulos de física (`src/physics/`) e os shaders procedurais WGSL.
2. **Geometria de contato (Colisor Composto):** desacoplamento estrito entre a malha gráfica 3D e a física de colisão. A chuteira não utilizará malha poligonal bruta no contato; será decomposta em 4 a 5 primitivas `RoundedBox` orientadas no espaço local do pé (conforme `docs-mentor/padroes-de-stack/bevy-articulated-mechanics.md`).
3. **Biomecânica da transferência:** parametrização por massa efetiva do membro ($M_{\text{ef}} \approx 2,0\text{--}3,5\text{ kg}$), velocidade de aproximação ($15\text{--}35\text{ m/s}$), rigidez do tornozelo ($k_{\text{tornozelo}}$) e cálculo do torque por excentricidade $\vec{\tau} = \vec{b} \times (\vec{F}_n + \vec{F}_t)$.
4. **Câmera lenta dinâmica:** escala temporal contínua que reduz para super câmera lenta cirúrgica ($\times 0,02$) durante a janela de contato de $\approx 8\text{--}12\text{ ms}$, retomando velocidade dinâmica de voo com controle manual por teclas (`C`, `-`, `+`, `P`).
5. **Cenário:** campo aberto com gramado natural (`SURFACE_NATURAL_TURF`), marca da falta a 22 m, traves oficiais (7,32 × 2,44 m) e barreira com bonecos a 9,15 m.

## Contrato entre fatias

- **Bola:** preserva integralmente os perfis normativos e o solver contínuo especializado (`step_ball_with_bodies`), sem criar segunda autoridade de física.
- **Chuteira / Pé:** objeto com referencial local próprio, orientado por translação e rotação em torno do tornozelo (pitch, roll, yaw), com colisor composto e propriedades de superfície independentes por região.
- **Visual:** malha 3D estilizada acompanhando perfeitamente a pose física do colisor, com vértice de deformação na GPU ativado no impacto.
- **Telemetria:** cálculo e exibição dos parâmetros de saída (velocidade em km/h, rotação em RPM e eixos, ângulo de lançamento, tempo de contato, força máxima e desfecho).
- **Sem dependências externas pesadas:** construído sobre a fundação existente de Bevy 0.20 e Rust estável sem novas crates no produto.

## Fatias — planejamento em ondas

1. **Fatia 1 · Colisor anatômico composto da chuteira e física de impacto.**
   Implementação das primitivas `RoundedBox` compondo as regiões funcionais da chuteira (peito do pé, chapa, trivela, bico e sola) acopladas a `src/physics/body_contact.rs`, com malha visual correspondente, calibração de materiais de contato e testes determinísticos de impacto excêntrico no solver contínuo a 240 Hz (conservação de energia e geração de spin emergente).
2. **Fatia 2 · Cinemática do chute e interface de preparação da falta.**
   Módulo de controle da abordagem da chuteira: controle interativo dos graus de liberdade (ponto de impacto na casca, ângulo de ataque, rotação tridimensional do tornozelo, velocidade e rigidez articular) com indicador visual de mira 3D na bola e cálculo da trajetória pré-impacto.
3. **Fatia 3 · Arena de falta em campo aberto com barreira e gol oficial.**
   Cenário de campo oficial em grande escala (`--falta`): gramado com piso turf, meta de 7,32 × 2,44 m com traves e travessão físicos (`CollisionPlane` / `RoundedBox`), barreira de defensores a 9,15 m e sistema de câmeras inteligentes (preparação, contato e acompanhamento do voo balístico).
4. **Fatia 4 · Super câmera lenta dinâmica, deformação na GPU e telemetria.**
   Transição temporal automática durante o intervalo de choque ($\sim 10\text{ ms}$ a $\times 0,02$), acoplamento do ponto de impacto à deformação viscoelástica na GPU (`ExtendedMaterial`), retorno suave ao tempo real para o voo aerodinâmico e HUD completo de telemetria com detecção de gol, trave e barreira.

Ordem: 1 → 2 → 3 → 4. As fatias 2 a 4 são resultados futuros, não autorizações de execução: cada uma receberá plano individual, arquivo por arquivo, antes de entrar no ciclo.

## Alternativas profissionais consideradas

| Tema | Prática | Situação |
|---|---|---|
| Colisão do Pé | Colisor composto analítico (`RoundedBox` / cilindros arredondados) | **Recomendada:** estável a 240 Hz, contínua e sem custo excessivo de substepping |
| Colisão do Pé | Malha triangular arbitrária direta com CCD | **Descartada:** alto risco de tunelamento e instabilidade no solver contínuo de micro-passos |
| Visual | Malha procedural combinada / GLTF otimizado no Bevy ECS | **Recomendada:** leve, sem VRAM excessiva e alinhada às primitivas físicas |
| Cinemática | Aproximação paramétrica desacoplada do tornozelo/perna | **Recomendada para o modo falta:** precisão milimétrica no ajuste do impacto sem ragdoll caótico |
| Cinemática | Ragdoll / IK dinâmico completo de atleta | **Descartada nesta fase:** alta complexidade de equilíbrio para o objetivo de controle focado da falta |
| Escala Temporal | Modulação contínua de `time_scale` acoplada ao evento de contato | **Recomendada:** permite câmera lenta cirúrgica no choque sem alterar o passo fixo de 240 Hz |

**Problema canônico:** impacto viscoelástico excêntrico com colisor composto rígido-complacente; cinemática direta de calçado esportivo e aerodinâmica de projétil em meio fluido turbulento.

## Relação com outros épicos

Este épico especializa e concretiza o objetivo de contato físico de `TASK-CHORE-001` no modo de bola parada (cobrança de falta), aproveitando o solver contínuo de corpos rígidos amadurecido em `TASK-RF-001`.

## Destino

Rascunho de planejamento registrado sob `docs-mentor/rascunhos/planejamentos/cobranca-de-falta-chuteira/README.md`.
Aguardando aprovação explícita do mantenedor para formalizar o requisito e o cadastro do épico e fatias via Mentor CLI.

<!-- mentor:plano:fim -->

---

# Plano Individual de Engenharia · Fatia 2

## O que muda

- `src/falta/mod.rs` (novo módulo):
  - Inicialização do modo jogável de cobrança de falta via Bevy App (`falta::run()`), ativado por `cargo run -- --falta`.
  - Máquina de estados:
    - `FaltaPhase::Preparacao`: jogador ajusta a mira na bola e a atitude do pé; a chuteira permanece na posição de aproximação pronta para o strike.
    - `FaltaPhase::Execucao`: ao apertar `Espaço` ou `Enter`, o pé é impulsionado na cinemática de ataque em direção à bola com a velocidade e orientação configuradas.
    - `FaltaPhase::Voo`: após o contato com a bola, a bola segue seu voo livre aerodinâmico (com arrasto e sustentação Magnus); o impacto é registrado e exibido no HUD.
  - Presets de chute no teclado:
    - Tecla `1`: Peito do Pé (forte, reto, centralizado).
    - Tecla `2`: Chapa Colocada (ângulo de chapa, curva interna com sidespin positivo).
    - Tecla `3`: Trivela (ângulo de trivela, curva externa com sidespin negativo).
    - Tecla `4`: Cavadinha (dorsiflexão, ataque sob a bola, elevação ascendente e backspin).
    - Tecla `5`: Bico (impacto frontal pontual de alta velocidade).
  - Controles de mira fina e reinício:
    - `Setas` / `AD` / `WS`: ajuste do ponto de mira na casca da bola.
    - `Q` / `E`: rotação de yaw (guinada do pé).
    - `Z` / `C`: ajuste fino de velocidade.
    - `R`: reinício imediato do lance (recoloca a bola parada na marca e o pé na pose configurada).
    - `Espaço`: dispara o chute!
- `src/falta/chuteira_visual.rs` (novo módulo):
  - Renderiza as 5 regiões funcionais da chuteira em 3D no Bevy ECS com malhas estilizadas e cores distintas (couro, travas de borracha, etc.), sincronizadas 1:1 com a cinemática física.
- `src/falta/camera.rs` (novo módulo):
  - Câmera orbital focada na bola e na chuteira com rotação pelo mouse.
- `src/main.rs`:
  - Declarar `mod falta;` e suportar o argumento `--falta` no CLI e no `--help`.
- Testes automatizados em `src/falta/mod.rs`:
  - Testes cobrindo presets, disparo, reinício e cálculo de mira.

## Critérios de Aceite

1. Presets rápidos de chute configuram a cinemática e ângulos corretos:
   - `cargo test --bin sala_bolas falta::tests::presets_configuram_cinematica_correta`
2. Disparo da chuteira avança o membro e atinge a bola no solver a 240 Hz:
   - `cargo test --bin sala_bolas falta::tests::disparo_avanca_pe_e_atinge_bola`
3. Tecla R restaura a bola e o pé sem vazamento de estado:
   - `cargo test --bin sala_bolas falta::tests::reinicio_restaura_bola_e_chuteira`
4. Ajuste interativo de mira e atitude altera os offsets e pose espacial:
   - `cargo test --bin sala_bolas falta::tests::modulacao_de_mira_ajusta_offsets_3d`
5. Partes visuais da chuteira são instanciadas e acompanham o colisor físico:
   - `cargo test --bin sala_bolas falta::tests::visual_da_chuteira_possui_todas_as_partes`
6. A suíte inteira compila sem warnings e passa em todos os testes:
   - `cargo test`

## Proporcionalidade e Reuso

A criação do submódulo `src/falta/` isola os sistemas do Bevy ECS específicos da cobrança de falta (câmera, HUD, máquina de estados e visuais), reaproveitando 100% a física pura desenvolvida na Fatia 1 em `src/physics/chuteira.rs`.

## Desfecho e Validação Real

### 1. Comportamento Observado e Implementação

A Fatia 2 (`TASK-RF-007`) entrega o modo jogável interativo de cobrança de falta através do comando `cargo run -- --falta`:
- **Máquina de Estados e Ciclo de Jogo (`src/falta/mod.rs`):**
  - Implementada a máquina de estados tripartite com `FaltaPhase::Preparacao`, `FaltaPhase::Execucao` e `FaltaPhase::Voo`.
  - Na `Preparacao`, o jogador modula os parâmetros de mira no teclado (Setas/WASD para offsets de contato Z e Y, Q/E para guinada de tornozelo, Z/C ou colchetes para velocidade de 8 a 38 m/s).
  - Presets rápidos nas teclas `1` a `5` (Peito do pé, Chapa medial, Trivela lateral, Cavadinha, Bico) configuram instantaneamente as atitudes biomecânicas consolidadas.
  - Ao pressionar `Espaço`, a fase transiciona para `Execucao`, avançando o membro em direção à bola.
  - No choque, o solver contínuo a 240 Hz com 4 micro-subpassos integra as forças normais e o atrito excêntrico, acelerando a bola e gerando spin emergente de acordo com a região impactada.
  - Ao decolar e desacoplar do pé, a fase muda para `Voo`, onde a bola percorre a trajetória aerodinâmica realista com sustentação e curvatura pelo efeito Magnus e quica na grama natural (`SURFACE_NATURAL_TURF`).
  - A tecla `R` restaura instantaneamente a bola na marca do pênalti e a chuteira na pose de preparação sem qualquer vazamento de velocidade, spin ou inércia.
- **Visualização 3D Anatômica (`src/falta/chuteira_visual.rs`):**
  - As 5 partes funcionais correspondentes a `BootRegion::ALL` (`Instep`, `Inside`, `Outside`, `Toe`, `Sole`) são instanciadas como malhas 3D distintas com materiais e cores específicos para cada zona biomecânica.
  - O sistema `sync_chuteira_visual` atualiza a pose da entidade raiz com a física do `ContactBody` e recalcula as rotações locais do tornozelo quando os ângulos de pronação/supinação e dorsiflexão são alterados.
- **Câmera Orbital em 3ª Pessoa (`src/falta/camera.rs`):**
  - Foco dinâmico na bola e na chuteira durante a preparação e execução, com suporte a rotação orbital suave pelo botão direito do mouse e zoom pela roda de rolagem.
  - Transição contínua para perseguição suave do voo da bola após a batida.
- **HUD Broadcast de Telemetria e Gizmos:**
  - Exibição em tempo real do status, preset ativo, velocidade de avanço, offsets de mira, ângulos articulares e telemetria completa de saída (velocidade em km/h e m/s, giro total em RPM, decomposição de sidespin e backspin, duração do contato em ms, compressão máxima em cm, alcance e altura máxima).
  - Gizmos 3D exibindo vetor de mira e marcação de impacto na casca da bola.

### 2. Armadilhas Técnicas e de Ambiente Superadas

- **Acoplamento do Loop de Física a 240 Hz:** Ao contrário do loop tradicional de jogo a 60 Hz, o impacto da chuteira requer micro-substepping para capturar a compressão viscoelástica milimétrica de $\sim 7\text{ a }10\text{ ms}$. A chuteira em `ContactBodies` foi sincronizada no `step_falta_physics` de modo que o corpo avance com precisão a cada passo e pare o avanço pós-impacto na transição para `Voo`, evitando perseguição residual da bola.
- **Compatibilidade de Clippy e Lint do Rust:** Ajustado o tratamento de tipos com `Copy` (`BallCondition`), remoção de `mut` desnecessários em testes e eliminação de blocos `if` aninhados colapsáveis para garantir conformidade estrita com `cargo clippy -- -D warnings`.
- **Prevenção de Tunelamento no Avanço:** A pose de preparação a $x = -0.35\text{ m}$ garante distância livre de $\approx 8\text{ cm}$ até a casca da bola, permitindo aceleração e aproximação suave sem risco de penetração geométrica no instante $t=0$.

### 3. Evidências dos Gates e Critérios

- **Critérios de Aceite (6/6 aprovados com código 0):**
  - Critério 0: `cargo test --bin sala_bolas falta::tests::presets_configuram_cinematica_correta` (código 0)
  - Critério 1: `cargo test --bin sala_bolas falta::tests::disparo_avanca_pe_e_atinge_bola` (código 0)
  - Critério 2: `cargo test --bin sala_bolas falta::tests::reinicio_restaura_bola_e_chuteira` (código 0)
  - Critério 3: `cargo test --bin sala_bolas falta::tests::modulacao_de_mira_ajusta_offsets_3d` (código 0)
  - Critério 4: `cargo test --bin sala_bolas falta::tests::visual_da_chuteira_possui_todas_as_partes` (código 0)
  - Critério 5: `cargo test` (94 testes aprovados, código 0)
- **Gates do Mentor CLI:**
  - `tipos`: Aprovado (código 0)
  - `lint`: Aprovado (código 0)
  - `testes`: Aprovado (código 0)
  - `build`: Aprovado (código 0)
- **Revisão Formal:** Registrada sem achados bloqueantes via `mentor task revisar`.


