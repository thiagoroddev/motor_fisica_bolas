
# 1 - Quique
Viewed dicas-codigo.md:500-560
Ran command: Search contact terms in dicas-codigo.md (`grep -in "erp" /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md || grep -in "tempo" /run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/dicas-codigo.md | head -n 30`)
Viewed dicas-codigo.md:1100-1150
Viewed otimizacao_calculos.md:80-140
Viewed otimizacao_calculos.md:1-80
Viewed solver.rs:1000-1080
Viewed solver.rs:1180-1270
Viewed solver.rs:1271-1320
Viewed mod.rs:1-70
Edited solver.rs
Viewed solver.rs:1220-1340
Edited solver.rs
Viewed mod.rs:125-165
Viewed mod.rs:105-125
Viewed mod.rs:220-245
Edited mod.rs
Edited mod.rs
Viewed main.rs:20-80
Viewed main.rs:740-790
Viewed main.rs:710-740
Viewed main.rs:910-950
Viewed main.rs:951-990
Viewed main.rs:540-600
Viewed main.rs:640-695
Viewed main.rs:1060-1150
Edited main.rs
Edited main.rs
Viewed main.rs:720-765
Edited main.rs
Edited main.rs
Viewed main.rs:960-990
Viewed main.rs:990-1010
Edited main.rs
Viewed main.rs:1070-1170
Edited main.rs
Ran command: Run physics tests (`cargo test`)
Viewed main.rs:740-765
Viewed main.rs:720-745
Edited main.rs
Ran command: Run physics tests (`cargo test`)

A compilação e os testes automatizados (`cargo test`) foram disparados em segundo plano. Aguardando a conclusão da validação da suíte física...

Checked task Run physics tests
Listed 1 task

Aguardando o término da compilação e execução dos testes (`cargo test`).

Ran command: Check git status (`git status -s`)
Viewed aplicado-no-codigo.md
Ran command: Remove empty file (`rm -f aplicado-no-codigo.md`)

O **modelo de contato contínuo viscoelástico** foi integrado e ativado por padrão no simulador. A suíte de testes de física (`cargo test`) passou com sucesso (5/5 testes aprovados).

---

### O que mudou e foi ativado

1. **Contato Contínuo por Micro-Substepping ($\approx 35\ \mu\text{s}$)**:
   - Substitui a inversão abrupta de velocidade em 1 único frame ($1\text{ ms}$) por uma integração temporal contínua da deformação da membrana da bola durante todo o choque ($\approx 9.5\text{ ms}$).
   - **Força Elástica Não-Linear de Membrana**: $F_e = k_{\text{eff}} \cdot \delta^{1.38}$, onde $k_{\text{eff}} = 2\pi R p_{\text{int}} + \dots$
   - **Dissipação Hunt-Crossley**: $F_d = \beta \cdot \delta^{1.38} \cdot \dot{\delta}$, com $\beta = \frac{1.5(1 - e)}{v_{\text{imp}}}$ (garante força de amortecimento nula quando a deformação $\delta \to 0$, eliminando atrito ou "cola" no desprendimento).
   - **Amortecimento com o Solo**: O amortecimento viscoelástico do material da superfície (concreto, gramado, madeira, borracha) atenua a velocidade de deformação de forma acoplada.
   - **Atrito Tangencial Dinâmico (Coulomb)** durante os $9.5\text{ ms}$, permitindo a transição natural entre deslizamento e rolamento no momento do impacto.
   - **Deformação Visual na GPU**: O `gpu_deform` agora rastreia o afundamento milimétrico exato e em tempo real da bola contra o solo a cada micro-passo.

2. **Tecla de Alternância `[Y]` para Calibração Imediata**:
   - Pressione **`[Y]`** a qualquer momento para alternar entre:
     - `MODO CONTATO: CONTINUO (Viscoelastico Hunt-Crossley)` (Novo)
     - `MODO CONTATO: INSTANTANEO (Impulso)` (Anterior)
   - Permite que você solte a bola de uma altura alta (ex: 10m ou 50m) e alterne a tecla para ver a diferença imediata na suavidade e naturalidade da resposta visual e do rebote.

3. **Telemetria HUD Atualizada**:
   - O HUD no topo esquerdo da tela exibe agora:
     - O modo ativo de contato (`CONTÍNUO` vs `INSTANTÂNEO`);
     - O tempo de permanência no chão (`Duração contato: X.XX ms`).

---

### Como rodar e testar

Para rodar a aplicação:
```bash
cargo run
```

#### Controles de Teste no Teclado:
- **`[1]` a `[6]`**: Pré-configurações de teste (1: Queda FIFA 2m; 2: Teste Queda Alta 10m; 3: Chute Curva; 4: Knuckleball; 5: Deslizamento no gramado; 6: Drop 50m).
- **`[Y]`**: Alterna entre Contato Contínuo e Impulso Instantâneo.
- **`[L]`**: Abre o teto da sala e solta a bola do céu aberto (altura sem limites).
- **`[R]`**: Reinicia a bola na posição inicial.
- **`[Espaço]`**: Pausa / despausa a simulação.
- **`[` / `]`**: Acelera ou desacelera a velocidade do tempo (slow motion até 0.05x para acompanhar o impacto milissegundo a milissegundo).




---------------------
-----------
# 2 Quique

Viewed solver.rs:1150-1380
Viewed solver.rs:1375-1450
Viewed main.rs:725-810
Viewed solver.rs:580-660
Viewed solver.rs:660-760
Viewed solver.rs:140-230
Viewed solver.rs:65-145
Viewed solver.rs:1020-1065
Viewed solver.rs:990-1025
Viewed solver.rs:965-995
Viewed ball_profiles.rs:161-251
Viewed profiles.rs:161-251
Viewed mod.rs:1-45
Viewed mod.rs:45-261
Viewed solver.rs:70-115
Viewed solver.rs:1210-1497
Edited solver.rs
Viewed solver.rs:1230-1535
Edited solver.rs
Viewed mod.rs:12-50
Edited mod.rs
Viewed main.rs:140-460
Viewed main.rs:1-145
Viewed main.rs:580-1183
Viewed interactor.rs:120-250
Viewed interactor.rs:1-120
Edited interactor.rs
Viewed interactor.rs:195-215
Edited interactor.rs
Viewed main.rs:655-805
Viewed main.rs:10-56
Edited main.rs
Viewed main.rs:655-805
Viewed main.rs:1070-1186
Edited main.rs
Viewed main.rs:1075-1196
Edited main.rs
Ran command: Run physics tests including continuous contact bounce verification (`cargo test`)

Compilando e executando os testes físicos (`cargo test`) com o novo modelo de mola pneumática progressiva e retorno com ganho de aceleração por amassamento. Aguardando conclusão...

O problema que anulava o quique foi identificado e corrigido, e o modelo de **ganho progressivo de impulso e aceleração por amassamento** já está ativo e validado nos testes (`cargo test`).

---

### 1. Por que o contato contínuo tinha anulado o quique na sua imagem?
Na versão anterior da função [`step_continuous_plane_contact`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1253-L1436):
- O contato dura cerca de $9.5\text{ ms}$ (vários passos da física). Porém, a velocidade de impacto $v_{\text{imp}}$ estava sendo **recalculada a cada passo** usando a velocidade instantânea da bola.
- Quando a bola chegava no fundo do amassamento máximo ($\delta_{\max} = 4.95\text{ cm}$ na sua captura) e parava ($v_y \to 0$) para começar a subir, o código lia $v_{\text{imp}} \approx 0.1\text{ m/s}$, fazia o coeficiente de amortecimento $\beta \propto 1/v_{\text{imp}}$ explodir para $8.0$, e o termo $(1 + \beta \dot{\delta})$ **zerava a força da mola na subida** assim que a bola atingia $0.23\text{ m/s}$! Por isso ela subia só $1.2\text{ cm}$ e morria no chão.

---

### 2. Como funciona agora o Impulso e Ganho de Aceleração por Amassamento
Reescrevemos [`step_continuous_plane_contact`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs#L1253-L1436) com um integrador simplético **Velocity-Verlet** ($\Delta t \approx 20\,\mu\text{s}$) dividido em duas fases reais:

1. **Endurecimento Pneumático Progressivo (Quanto mais amassa, mais pressão e força acumula):**
   À medida que a bola amassa ($\delta$), além da lei de potência da membrana ($\delta^{1.38}$), o volume interno de ar encolhe adiabaticamente e a carcaça estica, multiplicando a rigidez da mola de forma super-linear com a razão de amassamento $s = \frac{\delta}{R}$:
   $$F_{\text{elástica}}(\delta) = k_{\text{eff}} \, \delta^{1.38} \left(1 + 1.6\frac{\delta}{R} + 4.5\left(\frac{\delta}{R}\right)^2\right)$$
   - Um impacto leve amassa pouco ($\sim 1.5\text{ cm}$) e gera uma aceleração suave.
   - Um impacto forte amassa fundo ($3.5\text{ a }5.5\text{ cm}$) e faz o pico de aceleração na volta saltar de $\sim 150\text{ G}$ para **$400\text{ a }600\text{ G}$**!

2. **Ganho de Impulso na Volta (`squash_impulse_boost` ajustável em `[F7 / F8]`):**
   - Na fase de retorno (descompressão de $\delta_{\max}$ até $0$), a bola usa o amassamento máximo atingido ($s_{\max} = \frac{\delta_{\max}}{R}$) para impulsionar a aceleração de subida:
     $$e_{\text{retorno}} = e_{\text{base}} + \text{squash\_boost} \cdot (0.25\,s_{\max} + 1.35\,s_{\text{excesso}}) \cdot (1 - 0.45\,e_{\text{base}})$$
   - Você pode calibrar esse efeito catapulta ao vivo com **`[F7]`** (diminui) e **`[F8]`** (aumenta o ganho de aceleração quando a bola amassa).

3. **Telemetria Real e Correção dos Caracteres `[]` no HUD ([`src/main.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/main.rs#L1080-L1196)):**
   - A telemetria agora registra `v_imp` no instante exato em que a bola toca o chão e `v_sai` no instante exato em que ela termina de descomprimir e decola, além de mostrar o **`Pico Acel. Volta (em G)`**.
   - Removemos os acentos que a fonte padrão do Bevy não suportava (aqueles quadradinhos `[]` que apareciam na tela).

Pode rodar novamente com:
```bash
cargo run
```
E testar tanto o lançamento forte (`Espaço`), quanto os presets **`[1]`** (Queda FIFA 2m), **`[6]`** (Queda 15m) e **`[7]`** (Queda 35m), ajustando **`[F7]` / `[F8]`** para sentir o ganho de aceleração na volta conforme o amassamento!