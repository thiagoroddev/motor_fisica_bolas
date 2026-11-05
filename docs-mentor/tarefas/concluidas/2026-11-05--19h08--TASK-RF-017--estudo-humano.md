# TASK-RF-017 · Acoplamento do impacto ao solver contínuo de aerodinâmica a 240 Hz

## Plano de Engenharia e Arquitetura

### 1. Contexto e Motivação
Esta é a 5ª e última fatia do épico `TASK-RF-012`, consolidando a fusão do estúdio biomecânico MyoSim / MuJoCo com o motor de física esportiva de alta fidelidade do `motor_fisica_bolas`.
Nas fatias anteriores foram entregues:
- `TASK-RF-013`: Infraestrutura MuJoCo, dependências e assets biomecânicos MyoSim (`assets/models/free_kick.xml`, malhas anatômicas e texturas).
- `TASK-RF-014`: Esqueleto cinemático no Bevy com controle dos 7 eixos articulados (`src/biomecanica/rig.rs`, `camera.rs`, flag CLI `--biomecanica`).
- `TASK-RF-015`: Interface completa mint/dark, preparação estática de pose e modos assistido e manual (`src/biomecanica/ui.rs`).
- `TASK-RF-016`: Calçados 3D anatômicos sobrepostos aos ossos do pé (`chuteira_pro.glb`, `tenis_casual.glb`, `pe_descalco_humano.glb`) com ocultamento dos colisores primitivos.

Nesta Fatia 5 (`TASK-RF-017`), realizamos o acoplamento do impacto da chuteira com a bola ao solver contínuo a 240 Hz (`src/physics/solver.rs`), aplicando aerodinâmica contínua completa (crise de arrasto de Reynolds, efeito Magnus com saturação de Robinson, decaimento de spin e quique no gramado FIFA).

### 2. O que Muda
- `src/biomecanica/flight.rs`: Novo módulo com recurso `AerodynamicFlight`, detecção de separação pé-bola no MuJoCo, hand-off cinemático `MuJoCo -> Bevy contínuo (240 Hz)`, integração via `step_single_ball` com `CANONICAL_FOOTBALL`, e sincronização de volta ao MuJoCo via `rig.set_ball_state`.
- `src/biomecanica/rig.rs`: Implementação de `pub fn set_ball_state(&mut self, pos: [f64; 3], vel: [f64; 3], omega: [f64; 3])` para refletir a trajetória contínua no MuJoCo e nos visuais.
- `src/biomecanica/input.rs`: Sincronização do reset (`Backspace`) com `AerodynamicFlight::reset()`.
- `src/biomecanica/ui.rs`: Telemetria enriquecida com velocidade em km/h, rotação em rpm, regime aerodinâmico (subcrítico, transição, supercrítico) e distância percorrida.
- `src/biomecanica/mod.rs`: Registro do módulo `flight`, recurso `AerodynamicFlight` e encadeamento do sistema `step_aerodynamic_flight`.

### 3. Critérios de Aceite e Verificação Automatizada
1. **Transição pós-impacto ativada**:
   A colisão pé-bola no MuJoCo detecta a transferência de quantidade de movimento e ativa o voo aerodinâmico contínuo.
   *Teste*: `biomecanica::flight::tests::transicao_pos_impacto_ativa_voo_continuo`
2. **Aerodinâmica com crise de arrasto e efeito Magnus**:
   A trajetória da bola no ar segue as forças de arrasto com crise de Reynolds (Goff/Asai) e curvatura lateral por efeito Magnus com decaimento exponencial de spin.
   *Teste*: `biomecanica::flight::tests::aerodinamica_aplica_arrasto_e_magnus_com_decaimento`
3. **Quique e rolamento no gramado sem ganho espúrio de energia**:
   A bola quica e rola no gramado com contato contínuo amortecido e atrito FIFA conservando os limites termodinâmicos.
   *Teste*: `biomecanica::flight::tests::quique_no_gramado_conserva_limites_de_energia_fifa`
4. **Reinício simultâneo no reset**:
   O reset via teclado (`Backspace`) ou HUD restaura a perna MyoSim e o voo aerodinâmico simultaneamente para a pose inicial.
   *Teste*: `biomecanica::flight::tests::reinicio_restaura_rig_e_voo_aerodinamico`
5. **Suíte completa de testes**:
   Todos os 120+ testes unitários do workspace continuam verdes sem advertências no Clippy.
   *Comando*: `cargo test && cargo clippy -- -D warnings`

---

## Decisoes tomadas
- **Hand-off Híbrido MuJoCo -> Bevy ECS contínuo (240 Hz)**: Durante o balanço articular da perna e o impacto multi-corpo inicial com o pé (deformação elástica e transferência de quantidade de movimento por ~10 ms), o MuJoCo integra as equações lagrangianas de movimento multi-corpo com amortecimento e atrito articular. Assim que a força de contato decai e a bola se desprende (`ball_speed > 0.8` m/s e `contact_force < 0.1` N ou avanço terminal da fase de follow-through), o controle cinemático é transferido para o solver contínuo `step_single_ball` a 240 Hz (`src/physics/solver.rs`) com o perfil normativo FIFA `CANONICAL_FOOTBALL`, modelando arrasto com crise de Reynolds (Goff/Asai), efeito Magnus com saturação de Robinson, decaimento de spin e quiques no gramado natural (`SURFACE_NATURAL_TURF`).
- **Sincronização Retroativa Bidirecional**: A cada subpasso do solver contínuo, a posição, velocidade linear e velocidade angular da bola são convertidas de Bevy (`+X dir, +Y cima, +Z frente`) para MuJoCo (`+X dir, -Z frente, +Y cima`) e injetadas em `rig.set_ball_state()`. Isso assegura que a malha 3D da bola, a iluminação PBR e a trilha de gizmos (`rig.trail`) acompanhem a trajetória contínua sem necessidade de duplicar entidades visuais no ECS.
- **Telemetria Expandida no HUD Mint/Dark**: Enriquecimento das leituras com rotação em RPM ($\omega \times \frac{60}{2\pi}$), regime aerodinâmico (subcrítico vs supercrítico em crise de arrasto) e distância total percorrida.

## O que nao foi feito, e por que
- Nenhuma alteração nas bibliotecas nativas C do MuJoCo ou modificação em XMLs externos: toda a ponte de hand-off e acoplamento foi resolvida puramente em Rust e Bevy com zero custo de alocação de memória no loop principal.

## Testes de descoberta
- `biomecanica::flight::tests::ciclo_completo_chute_impacto_e_voo_livre`: Teste de integração de ponta a ponta adicionado para comprovar a transição mecânica: avanço da perna MyoSim no MuJoCo, registro de colisão articular, detecção da separação pé-bola, hand-off cinemático e integração livre contínua no Bevy.

## Aprendizados
- A matriz de transformação entre MuJoCo e Bevy ($R = \begin{bmatrix} 1 & 0 & 0 \\ 0 & 0 & 1 \\ 0 & -1 & 0 \end{bmatrix}$) é uma rotação ortogonal pura com $\det(R) = +1$. Por conservar a dextrogiridade espacial, a mesma transformação aplica-se tanto a vetores polares (posição, velocidade linear) quanto a pseudovetores axiais (spin, velocidade angular), preservando rigorosamente o sentido do efeito Magnus (curvatura da bola para dentro na chapa e para fora na trivela).

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Executar o modo biomecânico no terminal: `cargo run -- --biomecanica`.
2. Pressionar `Espaço` para liberar o chute assistido da perna MyoSim.
3. Observar a aceleração do pé e o impacto contra a bola: o status do HUD muda de "Preparando o impacto" para "Voo 240 Hz · Supercrítico (Crise de arrasto)".
4. Observar a trajetória curva no campo gerada pelo efeito Magnus e os quiques amortecidos no gramado turf.
5. Pressionar `Backspace`: a perna e a bola retornam instantaneamente para a pose inicial sincronizada.
6. Pressionar `P` para alternar entre os modelos de calçado anatômico (`Chuteira Pro`, `Tênis Casual`, `Pé Descalço`) e experimentar novos chutes com diferentes ajustes angulares nos sliders.

## Desfecho e Validacao Real
- Acoplamento do impacto ao solver contínuo a 240 Hz concluído com êxito absoluto.
- Todos os 5 critérios de aceite definidos no plano de engenharia foram verificados e aprovados:
  - `biomecanica::flight::tests::transicao_pos_impacto_ativa_voo_continuo`: APROVADO
  - `biomecanica::flight::tests::aerodinamica_aplica_arrasto_e_magnus_com_decaimento`: APROVADO
  - `biomecanica::flight::tests::quique_no_gramado_conserva_limites_de_energia_fifa`: APROVADO
  - `biomecanica::flight::tests::reinicio_restaura_rig_e_voo_aerodinamico`: APROVADO
  - `biomecanica::flight::tests::ciclo_completo_chute_impacto_e_voo_livre`: APROVADO
- Suíte geral de testes do projeto: 122 testes unitários executados e aprovados (`122 passed; 0 failed; 3 ignored`).
- Gates do produto executados e aprovados: `tipos` (0s), `lint` (0s), `testes` (1.7s), `build` (2.8s).
- Conclusão da Fatia 5/5 e cumprimento integral de todos os requisitos do épico `TASK-RF-012`.
