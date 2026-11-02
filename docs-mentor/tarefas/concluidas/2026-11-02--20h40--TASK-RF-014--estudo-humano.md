# TASK-RF-014 · Esqueleto MyoSim, cinemática no Bevy e controle dos 7 eixos articulados

## Plano de Engenharia e Arquitetura

### 1. Motivação e Contexto
Após disponibilizar o runtime do MuJoCo, o modelo `free_kick.xml` e as malhas anatômicas na Fatia 1 (`TASK-RF-013`), esta **Fatia 2/5** traz a representação cinemática e visual do esqueleto no Bevy Engine através do modo dedicado `--biomecanica`.

O esqueleto completo do MyoSim (tronco, pelve, perna de apoio esquerda e perna de chute direita) será renderizado em 3D com shaders PBR e acoplado ao ECS do Bevy, permitindo editar a pose de preparação livremente através dos 7 controles articulados antes de liberar a simulação.

### 2. Os 7 Eixos Articulares
1. **Quadril · Flexão / Extensão (`hip_flexion_r`):** Teclas `W` / `S`
2. **Quadril · Abertura / Adução / Abdução (`hip_adduction_r`):** Teclas `D` / `A`
3. **Quadril · Rotação interna / externa (`hip_rotation_r`):** Teclas `E` / `Q`
4. **Joelho · Flexão / Extensão (`knee_angle_r`):** Teclas `R` / `F` (com acoplamento polinomial não-linear da patela e translações da tíbia)
5. **Tornozelo · Flexão dorsal / plantar (`ankle_angle_r`):** Teclas `T` / `G`
6. **Pé · Inclinação lateral / Junta Subtalar (`subtalar_angle_r`):** Teclas `Y` / `H`
7. **Antepé · Flexão MTP (`mtp_angle_r`):** Teclas `U` / `J`

Controles de suporte:
- `Shift esquerdo`: Ajuste fino a 20% da velocidade.
- `1` a `7` seguido de `←` / `→`: Seleciona o eixo e ajusta o ângulo.
- `Espaço`: Libera o movimento a partir da pose preparada (ou pausa/continua).
- `Backspace`: Reinicia a pose, o relógio e a bola.
- `Tab`: Alterna entre trajetória assistida e controle manual de alvos absolutos.
- `M`: Oculta / exibe os 40 trajetos musculares.
- `C`: Cicla entre os 3 presets de câmera (Visão Geral, Detalhe do Pé, Campo).
- Botão direito do mouse + arrastar: Órbita livre da câmera; scroll do mouse: Zoom.

### 3. Modificações nos Arquivos
- `src/main.rs`: Adição do branch CLI `--biomecanica`.
- `src/biomecanica/mod.rs`: Setup do app Bevy, iluminação, piso quadriculado e registro de plugins.
- `src/biomecanica/rig.rs`: O recurso `KickRig` encapsulando `MjData<Arc<MjModel>>`, resolução das equações polinomiais de igualdade do joelho e cálculo de alvos.
- `src/biomecanica/visual.rs`: Conversão procedural das malhas STL em `bevy::render::mesh::Mesh`, componentes `SimGeom` e sincronização de posição/rotação 3D a cada frame.
- `src/biomecanica/camera.rs`: Câmera orbital e presets de visualização.
- `src/biomecanica/input.rs`: Leitura dos atalhos de teclado e mouse, aplicando os deltas à pose no `KickRig`.

---

## Decisoes tomadas
- **Conversão de coordenadas MuJoCo $\rightarrow$ Bevy:** O MuJoCo opera em Z-up e Bevy em Y-up. A conversão canônica adotada mapeia $(x, y, z)_{\text{mujoco}} \mapsto (x, z, -y)_{\text{bevy}}$, preservando a orientação anatômica exata do modelo sem distorções.
- **Acoplamento polinomial contínuo do joelho:** As restrições de igualdade do MyoSim (`model.eq_data()`) são avaliadas diretamente na pose de preparação a cada alteração do ângulo do joelho, garantindo que a patela e a tíbia acompanhem a flexão sem descolamento ósseo.
- **Fase de Preparação sem avanço do tempo:** Antes do primeiro acionamento de `[Espaço]`, o relógio da física permanece estritamente congelado em $t=0$, permitindo que o usuário experimente e examine livremente a pose da perna sob qualquer ângulo de câmera.

## O que nao foi feito, e por que
- Painéis UI escuros com sliders de tela: escopo da Fatia 3 (`TASK-RF-015`).
- Calçado 3D PBR sobreposto aos elipsoides: escopo da Fatia 4 (`TASK-RF-016`).
- Transferência de impacto para o solver contínuo a 240 Hz: escopo da Fatia 5 (`TASK-RF-017`).

## Testes de descoberta
- `biomecanica::rig::tests::preparacao_ajusta_os_7_eixos_sem_avancar_tempo_fisico`: assegura que a edição dos alvos atualiza o vetor `qpos` no MuJoCo sem disparar integração física nem movimentar a bola.
- `biomecanica::rig::tests::acoplamento_polinomial_do_joelho_mantem_patela_alinhada`: verifica se a orientação da patela muda monotonicamente com a flexão do joelho respeitando os coeficientes polinomiais.
- `biomecanica::rig::tests::liberacao_e_reset_da_pose`: assegura que `Espaço` inicia a reprodução e `Backspace` retorna para a preparação exata.

## Desfecho e Validação Real

### Comportamento Observado e Entregas
- **Cena 3D Biomecânica:** Implementada em `src/biomecanica/` e exposta via CLI com `--biomecanica`. O aplicativo inicializa uma janela de 1440x900 renderizando o gramado escuro PBR com linhas brancas oficiais, as traves do gol com cilindros e dimensões oficiais (7,32 m x 2,44 m a 18 m de distância) e a iluminação direcional suave com sombras e luz ambiente global.
- **Esqueleto Anatômico MyoSim:** Extraído proceduralmente da estrutura do MuJoCo (`MjModel`) em componentes Bevy ECS (`SimGeom`), renderizando os ~68 ossos brancos e destacando a perna de chute em tom de verde menta claro.
- **7 Eixos Articulares Funcionais:** A perna direita responde dinamicamente aos controles anatômicos:
  1. Flexão do quadril (`W`/`S`)
  2. Abertura do quadril (`D`/`A`)
  3. Rotação do quadril (`E`/`Q`)
  4. Flexão do joelho (`R`/`F`) com acoplamento polinomial não-linear da patela
  5. Flexão do tornozelo (`T`/`G`)
  6. Inclinação subtalar (`Y`/`H`)
  7. Flexão do antepé MTP (`U`/`J`)
- **Visualização Auxiliar:** Gizmos procedurais em tempo real desenham a grade milimétrica do piso, a seta tridimensional indicando o eixo articular selecionado e as 40 linhas musculares (`M`).
- **Câmera Orbital:** 3 presets configurados via tecla `C` (Visão Geral, Detalhe do Pé, Visão de Campo), permitindo orbitar com botão direito do mouse e aplicar zoom contínuo com scroll.

### Armadilhas Técnicas e Resoluções
- **Nomenclatura das Juntas Polinomiais:** Na definição original do `free_kick.xml`, os graus de liberdade acoplados do joelho utilizam sufixo `_r` (`knee_angle_translation2_r` e `knee_angle_beta_translation1_r` para a patela). O teste unitário foi corrigido para inspecionar exatamente o identificador MuJoCo correspondente, garantindo cobertura total de acoplamento.
- **Arquitetura de Eventos Bevy 0.20:** A emissão de `AppExit` migrou de `EventWriter<AppExit>` para `MessageWriter<AppExit>` com `.write(AppExit::Success)`.
- **Scroll do Mouse no Bevy 0.20:** O recurso `AccumulatedMouseScroll` armazena o deslocamento em `.delta.y` ao invés de `.unit.y`.

### Resultado dos Gates
- `tipos`: Aprovado (código 0, 0.5s)
- `lint`: Aprovado (código 0, 0.3s)
- `testes`: Aprovado (código 0, 1.5s — 109 testes verdes na suíte)
- `build`: Aprovado (código 0, 7.7s)
- Revisão leve de tarefa registrada com 0 achados.
