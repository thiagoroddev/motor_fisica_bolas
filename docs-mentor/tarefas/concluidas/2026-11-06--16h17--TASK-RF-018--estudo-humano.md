# TASK-RF-018 · Posicionamento inicial controlável do esqueleto e presets de poses de chute com inclinação corporal no modo biomecânica

## Plano Técnico Integral (Portão 1)

### 1. Diagnóstico e Causa Raiz
No estado anterior de `assets/models/free_kick.xml` e `src/biomecanica/rig.rs`:
1. **Distância excessiva e fixa até a bola:** O corpo raiz `Full Body` estava fixado em `pos="-0.025 0.10 1.00"` enquanto a bola estava em `pos="-0.11 -0.27 0.111"` (distância longitudinal de `37 cm` atrás da bola), fazendo com que o pé atingisse a bola apenas no final do arco ascendente e sem possibilidade de aproximar ou afastar o batedor.
2. **Ausência de inclinação característica de chute:** O quaternion da raiz `Full Body` era a identidade `[1, 0, 0, 0]`, deixando a coluna, a pelve e a perna de apoio estritamente verticais (`0°` de inclinação coronal/sagital). Na biomecânica real do chute no futebol (Lees et al., 2010), o batedor inclina o tronco e a pelve lateralmente sobre a perna de apoio esquerda (`10° a 18°` de *roll*) e ajusta a inclinação anteroposterior do tronco (*pitch*) para abrir o espaço articular do quadril direito e alinhar o dorso ou a chapa do pé com o centro de massa da bola.
3. **Pose inicial estática sem presets:** Os vetores `READY` e `FOLLOW` em `src/biomecanica/rig.rs` eram constantes fixas com rotação de quadril, flexão plantar do tornozelo, inversão/eversão subtalar e antepé zerados (`0.0`).

### 2. Arquitetura da Solução
1. **Mutação Segura da Raiz `Full Body` (`src/biomecanica/rig.rs`):**
   - Substituir `MjData<Arc<MjModel>>` por `MjData<Box<MjModel>>` combinado com um modelo espelho `model_swap: Option<Box<MjModel>>` e `data.swap_model()`, permitindo atualizar `body_pos_mut` e `body_quat_mut` do corpo raiz `"Full Body"` de forma 100% segura (zero `unsafe`) e sem alocações em tempo de execução.
   - Compensar o braço de alavanca vertical (`dz = BASE_BODY_POS[2] - 0.111`) em `apply_body_transform()` para que a inclinação lateral (`roll`) e anteroposterior (`pitch`) pivotem em torno da altura da bola/tornozelo (`z = 0.111` m) em vez de deslocar os pés horizontalmente para longe da bola.
   - Definir os 5 parâmetros contínuos de **Posição & Postura Corporal (`stance`)**:
     - `stance[0]` (**Avanço à Bola Y**): `[-0.35, +0.15]` m relativos a `BASE_BODY_POS[1]` (valores negativos aproximam o esqueleto da bola).
     - `stance[1]` (**Passada Lateral X**): `[-0.30, +0.30]` m relativos a `BASE_BODY_POS[0]`.
     - `stance[2]` (**Altura do Quadril Z**): `[-0.18, +0.12]` m relativos a `BASE_BODY_POS[2]`.
     - `stance[3]` (**Inclinação Lateral · Roll**): `[-0.35, +0.52]` rad (`-20° a +30°`, valores positivos inclinam o corpo sobre a perna de apoio esquerda `+X`).
     - `stance[4]` (**Inclinação do Tronco · Pitch**): `[-0.35, +0.35]` rad (`-20° a +20°`).
2. **Presets de Poses de Chute (`KickPreset` em `src/biomecanica/rig.rs`):**
   - Criar o enum `KickPreset` com 5 modalidades que configuram `body_offset`, `body_lean`, `ready_pose: [f64; 7]` e `follow_pose: [f64; 7]`:
     - `InstepDrive` (**Peito do Pé · Potência** — novo padrão): mais próximo da bola (`y = -8 cm`), inclinação lateral de `+10.3°` sobre a perna de apoio, tronco `-3.4°`, quadril armado em `-0.42` rad com abdução (`-0.14` rad), joelho fletido em `1.15` rad e tornozelo travado em flexão plantar (`-0.25` rad).
     - `InsideCurve` (**Chapa Colocada · Curva**): passada lateral ajustada, inclinação lateral de `+12.6°`, abdução (`-0.18` rad), rotação externa do quadril (`-0.35` rad) e eversão subtalar (`+0.18` rad) para contato de chapa.
     - `OutsideCurl` (**Trivela · Três Dedos**): alinhamento mais central (`x = +1 cm, y = -8 cm`), inclinação lateral `+8.0°`, rotação interna do quadril (`+0.28` rad), flexão plantar (`-0.28` rad) e inversão subtalar (`-0.20` rad).
     - `ChipLoft` (**Cavadinha · Elevação**): próximo da bola (`y = -10 cm`), inclinação lateral `+9.2°` e tronco inclinado atrás (`-6.9°`), pé em cunha/dorsiflexão (`+0.16` rad) e antepé levantado (`+0.20` rad).
     - `NeutralOriginal` (**Neutra Anatômica**): posição e pose verticais originais sem inclinação para referência.
3. **Controles no HUD e Teclado (`src/biomecanica/ui.rs` e `src/biomecanica/input.rs`):**
   - Adicionar botão `Action::Preset` (`Readout::Preset`) no painel esquerdo e atalho `[V]` para alternar entre os 5 presets.
   - Adicionar seção `"00   POSIÇÃO & POSTURA"` com 5 sliders `Slider::Stance(0..5)` e `Readout::Stance(0..5)` no painel lateral esquerdo, além de atalhos de teclado (`I`/`K` para avançar/afastar da bola e `O`/`L` para ajuste lateral).
   - Preservar o preset, o posicionamento e a inclinação ativos ao acionar `reset()` (`Backspace`).

## Decisoes tomadas
1. **Troca segura de modelo (`swap_model`) sem `unsafe`:** Como `MjData::model_mut()` é uma função `unsafe` em `mujoco-rs 7.0.0`, mantivemos uma instância gêmea pré-alocada `model_swap: Option<Box<MjModel>>` dentro de `KickRig` e usamos `self.data.swap_model(swap)` em `apply_body_transform()`. Isso garante zero blocos `unsafe` e zero alocações durante a simulação.
2. **Pivô horizontal compensado na altura da bola (`z = 0.111` m):** Como o corpo raiz `Full Body` fica em `z = 1.00` m (altura da pelve), inclinar `body_quat` sem compensar a posição `X/Y` deslocava os pés no solo em até `20 cm` (fazendo o pé de apoio esquerdo colidir com a bola em `t = 0`). Compensamos `pos[0] += dz * sin(roll) * cos(pitch)` e `pos[1] -= dz * sin(pitch)` para que a inclinação corporal ocorra em torno da base dos pés/bola, mantendo a altura pélvica `Z` intacta para que a ponta do pé em flexão plantar não raspe no chão (`pitch`).

## O que nao foi feito, e por que
A busca e calibração automatizada por IA das poses ótimas para marcar gols no ângulo/trivela/potência foi isolada na tarefa seguinte `TASK-RF-019`, conforme solicitado pelo operador.

## Testes de descoberta
Durante a execução dos testes e validação visual, descobrimos três pontos críticos no modelo `free_kick.xml` e no motor MuJoCo:
1. **Otimização `body_sameframe` do compilador XML do MuJoCo e membros estáticos sem juntas:** No modelo MyoSim original, apenas os 7 graus de liberdade da perna direita possuíam `<joint>`; a perna esquerda de apoio (`femur_l`, `tibia_l`, `talus_l`, `patella_l`) e ambos os braços (`humerus_l`, `ulna_l`, `humerus_r`, `ulna_r`), bem como `Full Body`, eram corpos estáticos sem atributo `quat` no XML (`quat = [1, 0, 0, 0]`). Quando um `<body ...>` é compilado com `quat` identidade sem juntas no MuJoCo, o compilador define `body_sameframe = mjSAMEFRAME_ROOT` (ou `mjSAMEFRAME_BODY`), fazendo `mj_kinematics` ignorar `model.body_quat` em tempo de execução! Adicionamos `quat` não-identidade nesses corpos em `assets/models/free_kick.xml` e aplicamos em `apply_body_transform()` uma postura atlética de chute completa: perna esquerda de apoio com quadril fletido (`+0.34` rad), joelho fletido (`-0.56` rad / `~32°`), patela esquerda alinhada e tornozelo esquerdo compensado para manter a sola plantada no gramado, além de braço esquerdo elevado em abdução/flexão de equilíbrio e braço direito em contrabalanço com cotovelos fletidos.
2. Inclinar o tronco sobre a perna de apoio esquerda exige `roll > 0` em torno de `+Y_world` (valores negativos inclinavam o quadril direito para baixo contra o solo, travando `boot_toe_r` no plano `pitch`).
3. Ao inclinar a pelve com `roll > 0`, a coxa direita precisa de abdução (`hip_adduction_r < 0`, entre `-0.06` e `-0.18` rad) para abrir lateralmente rumo à bola (`x = -0.11`) e não colidir com o calcanhar esquerdo (`boot_heel_l`).
Essas invariantes foram transformadas em asserções explícitas de impacto real nos 5 presets e de flexão do joelho de apoio e rotação de `xquat` dentro de `src/biomecanica/rig.rs`.

## Aprendizados
No referencial do modelo MyoSim (`free_kick.xml`), a direção do gol é `-Y` (`+Z` no Bevy), o lado esquerdo (perna de apoio) é `+X` e o lado direito (perna de chute) é `-X`. Qualquer rotação coronal (`roll > 0`) do corpo raiz deve ser acompanhada de compensação de pivô horizontal `dz * sin(roll)` e abdução do quadril (`hip_adduction_r < 0`) para manter a trajetória do pé alinhada com a bola e livre do pé de apoio.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Executar `cargo run -- --biomecanica`.
2. Observar que o esqueleto já inicia no preset **Peito do Pé · Potência**, posicionado mais perto da bola e com inclinação corporal característica sobre a perna de apoio.
3. Pressionar `V` (ou clicar no botão `Preset` no topo do painel esquerdo) para alternar entre **Peito do Pé · Potência**, **Chapa Colocada · Curva**, **Trivela · Três Dedos**, **Cavadinha · Elevação** e **Neutra Anatômica**.
4. Ajustar os sliders da seção **00 POSIÇÃO & POSTURA** (`Avanço à bola`, `Passada lateral`, `Altura do quadril`, `Inclinação lateral`, `Inclinação tronco`) ou usar `I`/`K` e `O`/`L` para ver o boneco se aproximar/inclinar em tempo real.
5. Pressionar `Espaço` para liberar o chute e `Backspace` para reiniciar, conferindo que o posicionamento e o preset são preservados.

## Desfecho e Validacao Real
Implementação concluída com todos os 4 novos testes automatizados e toda a suíte de 129 testes passando (`cargo check`, `cargo clippy -- -D warnings`, `cargo test` e `cargo build --release`), validando tanto o deslocamento/inclinação em tempo real quanto o impacto físico efetivo nos 5 presets de chute.
