# TASK-RF-019 · Descoberta e calibração por IA de poses e configurações biomecânicas de chute para gol realista

## Plano Técnico Integral (Portão 1)

### 1. Diagnóstico Físico e Biomecânico (Causa Raiz)
Ao analisar o acoplamento completo entre `assets/models/free_kick.xml`, `src/biomecanica/rig.rs` e `src/biomecanica/flight.rs` frente à trave oficial posicionada em `z_bevy = 18.0 m` (`x ∈ [-3.66, +3.66] m`, `y ∈ [0.0, 2.44] m` em `src/biomecanica/visual.rs`), identificamos três gargalos físicos que impediam os chutes de chegarem ao gol com potência e trajetória realistas:

1. **Frenagem viscosa nos atuadores de posição do MuJoCo (`free_kick.xml`):**
   - No MuJoCo, um atuador `<position joint="..." kp="..." kv="..." forcerange="..."/>` aplica o torque $\tau = \text{clamp}(k_p (q_{\text{target}} - q) - k_v \dot{q}, \tau_{\min}, \tau_{\max})$.
   - Como o termo derivativo multiplica $-\dot{q}$ (velocidade angular absoluta da junta, e não o erro de velocidade), valores altos de `kv` (`kv = 48` no quadril e `kv = 28` no joelho) combinados com um avanço lento de fase (`0.55 s` em `KickRig::step`) atuavam como um freio viscoso severo, limitando a velocidade linear do pé no impacto a `~4–6 m/s` (quando um chute humano real atinge `18–26 m/s` num intervalo balístico de `0.15–0.22 s`).
2. **Restituição viscoelástica excessivamente amortecida no impacto pé-bola (`solref`):**
   - Os elipsoides da chuteira (`boot_*_r` com `solref="0.006 0.8"`) e a bola (`football` com `solref="0.008 0.6"`) estavam configurados com razão de amortecimento próxima do regime criticamente amortecido, dissipando grande parte da energia cinética na colisão.
3. **Interferência MuJoCo vs. `AerodynamicFlight` pós-impacto:**
   - Em `src/biomecanica/mod.rs`, após `flight.in_flight` tornar-se `true`, o sistema `simulate` continuava avançando `rig.step()` (que chama `data.step()` no MuJoCo) a cada quadro antes de `step_aerodynamic_flight` sobrescrever a posição da bola, poluindo o rastro (`rig.trail`) e gerando colisões intermediárias redundantes no MuJoCo.

### 2. Arquitetura da Solução e Calibração por IA
1. **Calibração Biomecânica do Chicote Proximal-Distal e Impacto (`assets/models/free_kick.xml` e `src/biomecanica/rig.rs`):**
   - Ajustar os atuadores da perna direita em `assets/models/free_kick.xml` e a curva cinemática `base_targets()` / duração de fase em `src/biomecanica/rig.rs` para reproduzir a sequência proximal-distal clássica (Putnam, 1993; Lees et al., 2010): aceleração inicial do quadril seguida de extensão explosiva do joelho e travamento firme do tornozelo, atingindo velocidades de saída da bola entre `22 m/s e 29 m/s` (`80 a 105 km/h`).
   - Calibrar `solref` do contato pé-bola para restituição elástica realista da FIFA ($e \approx 0.68$).
2. **Sincronização Limpa do Voo Livre e Detector de Gol (`src/biomecanica/flight.rs`):**
   - Criar a estrutura `GoalOutcome` em `AerodynamicFlight` que monitora a travessia do plano frontal do gol (`z_bevy = 18.0 m`) considerando o raio da bola (`R = 0.11 m`) em relação às traves (`|x| <= 3.66 - 0.11 = 3.55 m`) e ao travessão (`0.11 <= y <= 2.44 - 0.11 = 2.33 m`), registrando:
     - Se foi **GOL** (`Scored`), **NA TRAVE** (`HitPost`) ou **PARA FORA** (`Missed`),
     - Posição exata `(x, y)` ao cruzar a linha do gol, velocidade de entrada (`m/s` e `km/h`) e deflexão lateral Magnus acumulada.
   - Criar função pura de simulação acoplada (`simulate_kick_to_goal(rig, flight, max_seconds)`) que executa o ciclo completo MuJoCo $\rightarrow$ Hand-off $\rightarrow$ `AerodynamicFlight` (240 Hz) e mantém `rig.trail` sincronizado com a trajetória aerodinâmica real.
3. **Descoberta e Calibração dos 4 Presets de Chute (`src/biomecanica/rig.rs`):**
   - Calibrar por busca/otimização numérica os parâmetros `(body_offset, body_lean, ready_pose, follow_pose)` dos 4 presets de chute para que **todos convertam gols realistas em `z = 18.0 m`**, cada um com sua assinatura física distinta:
     - `InstepDrive` (**Peito do Pé · Potência**): chute potente em regime supercrítico de Reynolds (`launch_speed > 23 m/s`), entrando firme no gol.
     - `InsideCurve` (**Chapa Colocada · Curva**): contato excêntrico medial com rotação externa do pé, gerando *sidespin* e curva lateral Magnus entrando no canto.
     - `OutsideCurl` (**Trivela · Três Dedos**): contato lateral externo com rotação interna do pé, gerando *sidespin* invertido (curva de três dedos) até o gol.
     - `ChipLoft` (**Cavadinha · Elevação**): impacto inferior com arco elevado que encobre a barreira/goleiro e cai sob o travessão (`y < 2.33 m`) dentro do gol.
4. **Exibição do Resultado no HUD (`src/biomecanica/ui.rs`):**
   - Adicionar `Readout::GoalStatus` no card `"04   VOO AERODINÂMICO (240 HZ)"` exibindo em tempo real o status (`Aguardando chute`, `Em voo rumo ao gol...`, `GOL! (x, y · km/h)` ou `Para fora`).


## Desfecho e Validacao Real

### 1. Unificação da Bola Oficial do Modo Normal (Visual e Física)
- **Visual Oficial (`src/biomecanica/visual.rs`):** Removida a malha truncada legada da referência (`football_mesh`) e implementada `spawn_official_football_entity`, que instancia exatamente a hierarquia oficial da bola de futebol do modo normal (`src/main.rs`): esfera icosaédrica subdividida `Sphere::new(CANONICAL_FOOTBALL.radius).mesh().ico(5)` com material PBR `Color::srgb(0.96, 0.96, 0.94)` (`perceptual_roughness: 0.34`, `reflectance: 0.56`), `3` anéis ortogonais `Torus` de costura e `6` gomos pentagonais `Sphere` em `Color::srgb(0.08, 0.09, 0.11)`.
- **Rotação 3D e Deformação Viscoelástica:** Durante o voo aerodinâmico (`flight.in_flight`), `sync_geometry` aplica a orientação quaternária integrada (`flight.kin.rot`) e a deformação elástica `flight.gpu_deform` (squash axial e bulge radial em impactos com o gramado).
- **Física Oficial (`src/biomecanica/flight.rs` e `assets/models/free_kick.xml`):**
  - `AerodynamicFlight::advance` integra `CANONICAL_FOOTBALL` a `240 Hz` com `SUBSTEPS = 4` (`dt = 1/960 s`), `BallCondition::from_profile(&CANONICAL_FOOTBALL, 42)` e `SURFACE_NATURAL_TURF`, idêntico a `step_physics_fixed` do modo normal.
  - Em `assets/models/free_kick.xml`, `<body name="ball">` recebeu `<inertial pos="0 0 0" mass="0.43" diaginertia="0.00317383 0.00317383 0.00317383" />`, correspondente ao fator de casca oca pressurizada `I = 0.61 * m * R^2` de `CANONICAL_FOOTBALL`.

### 2. Calibração Biomecânica do Chicote Proximal-Distal e Presets de Gol (`z = 18.0 m`)
- **Impedância Articular e Colisão (`assets/models/free_kick.xml` e `src/biomecanica/rig.rs`):**
  - Reduzido o amortecimento derivativo `kv` e elevado o ganho proporcional `kp` e `forcerange` dos 7 atuadores da perna direita, combinado com janela balística de `0.22 s` e atraso proximal-distal do joelho (`knee_alpha = alpha^1.35`), eliminando a frenagem artificial que limitava o pé a `~5 m/s`.
  - Isoladas as máscaras de colisão (`pitch` com `contype="1" conaffinity="1"`, `boot_*_r` com `contype="2" conaffinity="2"`, `football` com `contype="3" conaffinity="3"`) para impedir raspagem espúria da chuteira no plano do solo em chutes com flexão plantar ou cavadinha, e calibrado `solref="0.004 0.18"` para restituição elástica FIFA.
  - Adicionada a flag `ball_in_external_flight` em `KickRig` para que `KickRig::step()` preserve o estado da bola durante o voo aerodinâmico externo sem dupla integração nem poluição de `rig.trail`.
- **Resultados Comprovados dos 4 Presets na Trave Oficial (`z = 18.0 m`, `|x| <= 3.55 m`, `0.11 <= y <= 2.33 m`, `0` quiques antes da linha do gol):**
  1. `InstepDrive` (**Peito do Pé · Potência**): `launch_speed = 27.70 m/s` (`99.7 km/h`, regime `Supercritical`), cruza o gol em `(x = +0.03 m, y = 2.03 m)` a `20.7 m/s` (`74.4 km/h`), sem quiques prévios.
  2. `InsideCurve` (**Chapa Colocada · Curva**): `launch_speed = 21.09 m/s` (`75.9 km/h`), `omega.y = +16.7 rad/s`, deflexão lateral Magnus `lateral_curve_m = +1.01 m`, cruza o gol em `(x = +1.32 m, y = 1.33 m)` a `16.3 m/s` (`58.8 km/h`), sem quiques prévios.
  3. `OutsideCurl` (**Trivela · Três Dedos**): `launch_speed = 27.30 m/s` (`98.3 km/h`), `omega.y = -16.5 rad/s`, deflexão lateral Magnus `lateral_curve_m = -0.56 m`, cruza o gol em `(x = -1.91 m, y = 0.96 m)` a `20.4 m/s` (`73.4 km/h`), sem quiques prévios.
  4. `ChipLoft` (**Cavadinha · Elevação**): `launch_speed = 22.31 m/s` (`80.3 km/h`), `initial_vel.y = +9.56 m/s`, arco elevado que cai sob o travessão em `(x = -0.07 m, y = 1.87 m)` a `17.0 m/s` (`61.1 km/h`), sem quiques prévios.

### 3. Verificação e Gates
- Executados os 25 testes do módulo `biomecanica` (`todos_os_presets_de_chute_convertem_gol_realista`, `presets_produzem_assinaturas_aerodinamicas_distintas_no_gol`, `bola_oficial_do_modo_normal_instancia_gomos_e_costuras`, etc.) e os gates formais do projeto via `node mentor.mjs task gates TASK-RF-019`.
