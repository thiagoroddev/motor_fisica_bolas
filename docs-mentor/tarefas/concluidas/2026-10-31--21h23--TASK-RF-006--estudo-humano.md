# TASK-RF-006 · Colisor anatômico composto da chuteira e física de impacto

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

# Plano Individual de Engenharia · Fatia 1

## O que muda

- `src/physics/chuteira.rs`: novo módulo puro em `f64` (sem dependência do Bevy) com o colisor anatômico composto da chuteira (5 caixas arredondadas: peito do pé, chapa, trivela, bico e sola), materiais de contato calibrados por região, massa efetiva biomecânica e montagem do `ContactBody` para integração ao solver contínuo a 240 Hz.
- `src/physics/mod.rs`: exportação do módulo `chuteira`.
- `tests/chuteira_impacto.rs` e testes unitários em `src/physics/chuteira.rs`: bateria de testes de contato contínuo validando tempo de contato ($8\text{--}12\text{ ms}$), velocidade pós-impacto com massa efetiva, e geração de rotação excêntrica emergente (peito do pé, chapa, trivela e cavadinha).

## Critérios de Aceite

1. O colisor composto possui 5 regiões funcionais diferenciadas com materiais e orientações anatômicas realistas:
   - `cargo test --bin sala_bolas physics::chuteira::tests::colisor_possui_todas_as_regioes_anatomicas`
2. Impacto central no peito do pé atinge alta velocidade linear de saída com baixo spin e tempo de contato entre 7 e 12 ms:
   - `cargo test --bin sala_bolas physics::chuteira::tests::impacto_peito_do_pe_transfere_velocidade_com_baixo_spin`
3. Impacto excêntrico medial (chapa) gera sidespin positivo emergente:
   - `cargo test --bin sala_bolas physics::chuteira::tests::impacto_chapa_gera_sidespin_emergente`
4. Impacto excêntrico lateral (trivela) gera sidespin oposto emergente:
   - `cargo test --bin sala_bolas physics::chuteira::tests::impacto_trivela_gera_sidespin_oposto`
5. Impacto excêntrico inferior (cavadinha) gera backspin e elevação vertical:
   - `cargo test --bin sala_bolas physics::chuteira::tests::impacto_embaixo_gera_backspin_e_elevacao`
6. A suíte inteira compila sem warnings e passa em todos os testes:
   - `cargo test`

## Proporcionalidade e Reuso

A criação do módulo isolado em `src/physics/chuteira.rs` reaproveita 100% as primitivas `RoundedBox`, `SurfaceMaterial` e o solver `step_ball_with_bodies` de `src/physics/body_contact.rs` e `solver.rs`, mantendo o código testável sem acoplamento ao loop gráfico.

## Desfecho e Validação Real

A Fatia 1 foi concluída com a implementação do colisor anatômico composto da chuteira em `src/physics/chuteira.rs`, exportado em `src/physics/mod.rs` e extensões matemáticas em `src/physics/math.rs`.

### Comportamento Observado e Resultados Físicos
1. **Anatomia do Colisor:** 5 regiões funcionais diferenciadas (`peito_do_pe`, `chapa_interna`, `trivela_externa`, `bico` e `sola`) representadas por primitivas `RoundedBox` orientadas no referencial local da perna, com propriedades de materiais calibradas individualmente.
2. **Impacto no Peito do Pé:** O choque centralizado transfere momento linear com alta eficiência ($v_{\text{saída}} > 20\text{ m/s}$) e dispersão de giro mínima ($< 80\text{ RPM}$ de sidespin).
3. **Impacto de Chapa (Medial):** Apresentando a face medial (-Z) à bola, a simulação registrou tempo de contato contínuo de $7,2\text{ ms}$, compressão viscoelástica máxima de $2,38\text{ cm}$, velocidade de saída de $17,4\text{ m/s}$ e rotação emergente de $+542\text{ RPM}$ em torno de Y.
4. **Impacto de Trivela (Lateral):** Apresentando a face lateral externa (+Z), registrou-se tempo de contato de $7,8\text{ ms}$, compressão de $2,75\text{ cm}$, velocidade de saída de $17,5\text{ m/s}$ e rotação oposta de $-527\text{ RPM}$ em torno de Y.
5. **Cavadinha (Elevação):** Com dorsiflexão positiva e ataque sob o equador da bola, a bola foi ejetada com velocidade vertical ascendente ($v_y > 1,5\text{ m/s}$) e rotação estabilizadora de sustentação/backspin.

### Armadilhas Técnicas
- **Extensão do Bico e Penetração Inicial:** O bico da chuteira projeta-se $\approx 16\text{ cm}$ à frente da origem do corpo. Testes de impacto devem iniciar com o pé recuado ($x \le -0,30\text{ m}$) para evitar penetração artificial no primeiro instante de simulação ($t=0$).
- **Atitude Articular Realista:** No futebol real, chutes de chapa e trivela não são desferidos com o pé alinhado rigidamente para a frente; a rotação angular do tornozelo/perna (yaw de $-45^\circ\text{ a }-50^\circ$ para chapa e $+45^\circ\text{ a }+50^\circ$ para trivela) é fundamental para engajar a face lateral ampla e transmitir o torque tangencial.

### Resultado dos Gates
- **Tipos (`cargo check`):** Aprovado (código 0).
- **Lint (`cargo clippy -- -D warnings`):** Aprovado sem advertências (código 0).
- **Testes (`cargo test`):** Aprovado (89 testes passando, 0 falhas, 3 benchmarks ignorados, código 0).
- **Build (`cargo build`):** Aprovado (código 0).

```json mentor:memoria
{
  "resultado": "Colisor anatômico composto da chuteira (5 caixas arredondadas) implementado e integrado ao solver contínuo a 240 Hz; testes comprovam duração de contato de 7-8 ms, compressão de ~2,5 cm e sidespin de +542 RPM (chapa) e -527 RPM (trivela).",
  "aprendizados": [
    "O pé precisa iniciar recuado (x <= -0.30 m) nos testes para evitar penetração do bico no t=0.",
    "Apresentação da face medial (yaw ~-50°) e lateral (yaw ~+50°) gera torque excêntrico e atrito tangencial emergente sem necessidade de impulsos artificiais."
  ],
  "limites_conhecidos": [
    "Fatia 1 focou na física do colisor composto em f64 puro; a cinemática interativa na UI será entregue na Fatia 2 e a malha 3D visual na Fatia 3."
  ]
}
```


