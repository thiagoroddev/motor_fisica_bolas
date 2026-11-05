# TASK-RF-012 · Estúdio biomecânico MyoSim com perna multi-articulada de 7 eixos, calçado 3D e física aerodinâmica

## Objetivo do Épico
Portar o projeto paralelo de biomecânica (`/run/media/thiagorod/HD NOVO/dev/biomecanica-bolas`) para o `motor_fisica_bolas` como modo dedicado (`--biomecanica`), preservando integralmente o esqueleto humano MyoSim, os 7 eixos articulados de controle da perna direita, a interface gráfica completa mint/dark, sobrepondo calçados 3D anatômicos sobre os ossos do pé e acoplando o impacto articular ao solver físico contínuo de alta precisão a 240 Hz com aerodinâmica FIFA completa (crise de arrasto, efeito Magnus e quiques no gramado).

O épico foi decomposto em 5 fatias sequenciais, entregues sem atalhos:
1. `TASK-RF-013`: Infraestrutura MuJoCo, dependências e assets biomecânicos MyoSim (`assets/models/free_kick.xml`, malhas anatômicas e texturas).
2. `TASK-RF-014`: Esqueleto MyoSim, cinemática no Bevy e controle dos 7 eixos articulados (`src/biomecanica/rig.rs`, `camera.rs`, flag CLI `--biomecanica`).
3. `TASK-RF-015`: Interface completa mint/dark, preparação de pose e modos assistido e manual (`src/biomecanica/ui.rs`).
4. `TASK-RF-016`: Calçado 3D anatômico sobreposto aos ossos do pé (`chuteira_pro.glb`, `tenis_casual.glb`, `pe_descalco_humano.glb`, tecla `P` e HUD).
5. `TASK-RF-017`: Acoplamento do impacto ao solver contínuo de aerodinâmica a 240 Hz (`src/biomecanica/flight.rs`, handover pós-impacto e sincronização retroativa).

## Desfecho e Composição do Épico
Todas as 5 fatias do épico foram concluídas e aprovadas com 100% de conformidade:
- **TASK-RF-013 (concluída)**: integrou o binário nativo do MuJoCo ao pipeline de build do Rust/Bevy, importando com sucesso os assets do MyoSim leg e garantindo estabilidade numérica da simulação.
- **TASK-RF-014 (concluída)**: estabeleceu a hierarquia cinemática no Bevy ECS, mapeando as matrizes de junta e as restrições polinomiais anatômicas do joelho e patela para os 7 eixos de controle.
- **TASK-RF-015 (concluída)**: implementou a interface visual mint/dark com sliders interativos, botões de ação e painel de telemetria em tempo real, suportando preparação estática e chute em câmera lenta.
- **TASK-RF-016 (concluída)**: introduziu os modelos 3D realistas de calçado (`Chuteira Pro`, `Tênis Casual`, `Pé Descalço`) alinhados dinamicamente ao osso do calcâneo, ocultando os primitivos rígidos geométricos enquanto preservou os colisores físicos.
- **TASK-RF-017 (concluída)**: implementou o desacoplamento pós-impacto (hand-off MuJoCo -> Bevy ECS contínuo a 240 Hz) com aerodinâmica esportiva canônica (crise de arrasto de Reynolds, efeito Magnus com saturação de Robinson, decaimento de spin e contato viscoelástico com gramado natural FIFA).

Com a conclusão de todas as fatias, o requisito `RF-5` está integralmente implementado e validado por 122 testes automatizados verdes e todos os 4 gates de qualidade do produto aprovados.
