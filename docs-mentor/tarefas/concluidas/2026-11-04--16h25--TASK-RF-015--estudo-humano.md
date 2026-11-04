# TASK-RF-015 · Interface completa mint/dark, preparação de pose e modos assistido e manual

## Plano de Engenharia e Arquitetura

### 1. Motivação e Contexto
Após configurar a infraestrutura de runtime MuJoCo (Fatia 1 · `TASK-RF-013`) e a representação cinemática do esqueleto MyoSim no Bevy ECS com os 7 controles de perna (Fatia 2 · `TASK-RF-014`), esta **Fatia 3/5** implementa a interface gráfica interativa (HUD) com identidade visual mint/dark (`#0a1518`, `#52f0ba`, `#e6f2f5`).

A interface expõe visualmente o estado da simulação, os 7 controles anatômicos da perna em sliders interativos por cursor e leitura contínua em graus, botões para alternar modo assistido/manual, exibição dos músculos e presets de câmera, e o painel de telemetria física em tempo real.

### 2. Painéis do HUD e Componentes
1. **Cabeçalho (Superior Esquerdo):**
   - Título canônico: `BIOMECÂNICA  /  LAB 01` em menta claro.
   - Subtítulo: `O chute, sob seu controle.`
   - Descrição anatômica: `Perna direita · anatomia MyoSim · contato físico MuJoCo`
2. **Painel de Articulações e Sliders (Lateral Esquerdo):**
   - Identificador `01 ARTICULAÇÕES`, atalho `1-7 selecionam | setas ajustam`.
   - Dica de pose: `Pose em tempo real, sem cronômetro.` na preparação.
   - 7 sliders de articulação com preenchimento em menta e leitura instantânea:
     - 1. Flexão do quadril
     - 2. Abdução/adução do quadril
     - 3. Rotação do quadril
     - 4. Flexão do joelho
     - 5. Flexão do tornozelo
     - 6. Junta subtalar
     - 7. Junta MTP dos dedos
   - Sliders de simulação:
     - Câmera lenta (`0.02×` a `1.0×`)
     - Velocidade da perna (`0.25×` a `3.0×`)
     - Taxa de ajuste dos eixos (`10°/s` a `180°/s`)
   - Botões de ação rápida:
     - `Liberar movimento [Espaço]` / `Pausar [Espaço]`
     - `Reiniciar chute [Backspace]`
     - `Trajetória assistida [Tab]` / `Controle manual [Tab]`
3. **Painel de Telemetria e Leitura (Lateral Direito):**
   - Identificador `03 LEITURA DO CHUTE`.
   - Status do movimento (`Prepare sua posição`, `Preparando o impacto`, `Contato registrado`, `Fim do movimento`).
   - Telemetria dinâmica: tempo simulado, velocidade do pé (m/s), velocidade da bola (m/s e km/h), rotação (rad/s), força máxima de contato (N) e porcentagem do movimento.
   - Botões de exibição de músculos (`M`) e alternância de câmera (`C`).
4. **Barra de Dicas e Atalhos (Inferior):**
   - Resumo consolidado dos atalhos de mouse e teclado.

### 3. Modificações nos Arquivos
- `src/biomecanica/ui.rs`: Novo módulo com os tipos `Slider`, `Fill`, `Action`, `Readout`, sistemas `setup_ui`, `update_ui`, `buttons`, `sliders`, `set_ui_font`.
- `src/biomecanica/mod.rs`: Inclusão do módulo `pub mod ui;` e registro dos sistemas no pipeline Bevy.
- `src/biomecanica/camera.rs`: Garantia de não interferência entre clique em UI e rotação de câmera.
- `docs-mentor/tarefas/abertas/TASK-RF-015.json` e `.md`: Especificação e desfecho da tarefa.

---

## Decisões tomadas
- **Bevy UI Nativo com Picking e RelativeCursorPosition:** Os sliders utilizam o componente oficial `RelativeCursorPosition`, mapeando `p.x.clamp(0., 1.)` para a faixa física da articulação no `KickRig`. Isso garante zero dependências externas adicionadas ao projeto e resposta a 120+ FPS.
- **Hierarquia de Cores Mint/Dark:** Respeita rigorosamente a paleta do projeto de referência:
  - Fundo dos painéis: `Color::srgba(0.025, 0.052, 0.067, 0.97)`
  - Destaque menta: `Color::srgb(0.32, 0.94, 0.73)`
  - Texto principal: `Color::srgb(0.90, 0.95, 0.96)`
  - Texto secundário/muted: `Color::srgb(0.52, 0.65, 0.69)`
- **Sincronização Bidirecional:** Os sliders mostram tanto a pose alvo (`targets`) quanto o valor real medido das articulações em graus, permitindo ao usuário observar atrasos inerciais caso a perna esteja sob carga dinâmica.

## O que nao foi feito, e por que
- Calçado 3D anatômico acoplado ao pé: escopo da Fatia 4 (`TASK-RF-016`).
- Acoplamento do solver contínuo de voo e aerodinâmica FIFA: escopo da Fatia 5 (`TASK-RF-017`).

## Testes de descoberta
- `biomecanica::ui::tests::painel_de_hud_instancia_todos_os_readouts`: verifica que todos os componentes de leitura do HUD estão presentes na árvore de nós.
- `biomecanica::ui::tests::sliders_de_articulacao_convertem_escala_linear_para_limites_angulares`: garante que a interpolação normalizada dos sliders respeita exatamente os limites anatômicos da articulação.
- `biomecanica::ui::tests::alternancia_de_modo_assistido_e_manual_reflete_no_readout`: valida que o toggle de modo atualiza o texto de botão e o cálculo da perna.
- `biomecanica::ui::tests::formatacao_de_telemetria_calcula_metricas_com_seguranca`: assegura que a telemetria não entra em pânico com valores nulos de impacto nem produz divisões por zero.

## Desfecho e Validação Real

### Comportamento Observado e Entregas
- **Interface Completa Mint/Dark:** O HUD é renderizado em `src/biomecanica/ui.rs` com cabeçalho de marca `BIOMECÂNICA / LAB 01`, painel lateral esquerdo de articulações e controles de tempo, painel lateral direito de leitura/telemetria e barra inferior de atalhos.
- **Sliders Interativos:**
  - 7 sliders para os graus de liberdade da perna direita (flexão/abdução/rotação do quadril, joelho, tornozelo, subtalar e antepé MTP) sincronizados bidirecionalmente com o `KickRig`.
  - 3 sliders de simulação (câmera lenta de 0.02× a 1.0×, velocidade do movimento de 0.25× a 3.0× e taxa de controle de 10°/s a 180°/s).
  - Preenchimento visual proporcional em menta e leitura instantânea dos ângulos atuais e alvos em graus.
- **Botões e Modos de Operação:**
  - Botão de Play/Pausa que se adapta ao estado (`Liberar movimento [Espaço]`, `Pausar [Espaço]`, `Iniciar / continuar [Espaço]`).
  - Botão de alternância de modo (`Trajetória assistida [Tab]` vs `Controle manual [Tab]`).
  - Botão de reinício rápido (`Reiniciar chute [Backspace]`).
  - Botões de visibilidade dos músculos (`M`) e presets de câmera (`C`).
- **Telemetria Física em Tempo Real:**
  - Exibição de tempo simulado com 3 casas decimais, velocidade do pé e da bola em m/s e km/h, spin angular em rad/s, pico de força de contato em Newtons e percentual de avanço da trajetória.
- **Compatibilidade de Fontes:** A fonte canônica `NotoSans-Regular.ttf` é aplicada a todos os nós de texto com carregamento em cache via `set_ui_font`.

### Armadilhas Técnicas e Resoluções
- **Mapeamento de FontSource no Bevy 0.20:** A estrutura `TextFont` requer `FontSource::Handle(Handle<Font>)` ou conversão `.into()`, tratada defensivamente na atribuição da fonte.
- **Desacoplamento de Input:** A câmera orbital opera no botão direito do mouse, enquanto os sliders e botões interagem exclusivamente no botão esquerdo com `RelativeCursorPosition`, eliminando qualquer interferência durante a manipulação da pose.

### Resultado dos Gates
- `tipos`: Aprovado (código 0, 0.7s)
- `lint`: Aprovado (código 0, 0.3s)
- `testes`: Aprovado (código 0, 1.6s — 113 testes verdes na suíte)
- `build`: Aprovado (código 0, 8.8s)
- Revisão leve de tarefa registrada com 0 apontamentos.
