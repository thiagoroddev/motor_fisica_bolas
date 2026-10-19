# Sala de Bolas 3D — Motor de Física e Calibrador Experimental (Rust + Bevy)

Ambiente interativo em **Rust + Bevy Engine (0.20)** com solver interno de dupla precisão (`f64` / `DVec3` / `DQuat`) e interpolação visual (`f32`) para calibração física e biomecânica das bolas esportivas.

Atualmente suporta duas modalidades canônicas oficiais completas com alternância dinâmica em tempo real:
- **Bola #1: Futebol de Campo Oficial** (`CANONICAL_FOOTBALL` — FIFA Quality Pro Size 5, $430\text{ g}$, $R=11,0\text{ cm}$)
- **Bola #8: Futsal Oficial** (`CANONICAL_FUTSAL` — FIFA Quality Pro Size 4 / CBFS Adulto, $420\text{ g}$, $R=10,03\text{ cm}$)

---

## 1. Como Rodar o Simulador 3D e os Testes

Na raiz do projeto (`/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas`):

```bash
# Abrir a janela 3D interativa de calibração:
cargo run

# Rodar a suíte de testes automatizados de validação física (Norma FIFA, Túnel de Vento, Slip-to-Roll):
cargo test
```

> **Nota sobre compilação rápida:** O arquivo `.cargo/config.toml` já aponta para `../bevy/target`, reutilizando o cache do Bevy instalado na pasta vizinha. Recompilações após editar parâmetros levam apenas **~1 a 3 segundos**.

---

## 2. Como Testar Quedas de Grande Altura (Fora da Sala / Sem Limite de Altura)

Para comparar com vídeos reais de bolas soltas de prédios, arquibancadas ou guindastes:

1. **Pressione `[6]`** para posicionar a bola automaticamente **fora da sala (`X = +4.5m`) a `15 metros` de altura**, com o **Modo Céu Aberto (`[T]`)** e a **Câmera Seguindo a Bola (`[C]`)** ativados.
2. **Ou pressione `[7]`** para posicionar a bola a **`35 metros` de altura** (~11 andares) fora da sala.
3. **Para escolher qualquer altura e posição lateral livremente:**
   - Pressione **`[T]`** para alternar entre **Sala Fechada** (com teto/paredes) e **Céu Aberto (Sem Teto / Sem Paredes — Altura Ilimitada até 200m)**.
   - Use **`[F]` / `[H]`** para mover a posição inicial da bola lateralmente no eixo **X** (para fora da sala) e **`[V]` / `[N]`** no eixo **Z**. *(Se você mover a bola para fora das paredes ou acima do teto, o simulador ativa o Modo Céu Aberto automaticamente!)*
   - Use **`[E]` / `[Q]`** (segure **`SHIFT`** para subir muito rápido) para ajustar a altura inicial de `0 m` até `200 m`.
   - Pressione **`[C]`** para a câmera acompanhar a bola durante a queda e **`[PageDown]` / `[PageUp]`** para afastar ou aproximar o zoom.
   - Pressione **`[ESPAÇO]`** para soltar!

---

## 3. Qual Variável Alterar se o Quique / Impulso Parecer Estranho? (Diagnóstico Rápido)

Quando uma bola cai de uma altura grande ($10\text{ m}$ a $50\text{ m}$) e o impulso/quique no chão parece estranho em comparação com vídeos reais, a causa física está sempre em **uma destas 3 variáveis** — e você pode ajustá-las **ao vivo no teclado (`F1` a `F6`)** para descobrir qual corrige a sua percepção:

### A) `high_speed_cor_loss_scale` — Teclas `[F3]` (diminui perda) / `[F4]` (aumenta perda)
- **Onde fica no código:** `FOOTBALL_COR_LUT` em `src/physics/profile.rs` e `compute_effective_cor` em `src/physics/solver.rs`.
- **O que faz:** Toda bola pressurizada sofre **perda viscoelástica dependente da velocidade de impacto ($v_n$)**. Em uma queda de $2\text{ m}$ ($v_{\text{imp}} = 6,26\text{ m/s}$), o COR é Alto ($0,832$). Mas ao cair de $25\text{ m}$ ($v_{\text{imp}} \approx 20\text{ m/s}$), a bola deforma muito e o COR cai para $0,760$ (ou menos).
  - **Sintoma 1 ("A bola parece morta/pesada ao cair de muito alto, quica pouco"):** A tabela `FOOTBALL_COR_LUT` está derrubando demais o COR em altas velocidades. **Aperte `[F3]`** para reduzir `high_speed_cor_loss` (aproximando de `0.0x`) e veja a bola ganhar muito mais impulso vertical no impacto rápido!
  - **Sintoma 2 ("A bola quica alto demais feito uma bola de borracha/basquete quando cai do alto"):** **Aperte `[F4]`** para aumentar `high_speed_cor_loss` (ex: `1.4x` ou `1.8x`), aumentando a dissipação de energia em impactos violentos.

### B) `cor_scale` e Pressão Interna (`gauge_pressure_bar`) — Teclas `[F1]` / `[F2]` e `[` / `]`
- **Onde fica no código:** `FOOTBALL_COR_LUT` e `PneumaticModel::Pressurized` em `src/physics/profile.rs`.
- **O que faz:** Altera o Coeficiente de Restituição (COR) e o impulso normal $|\vec{J}_n| = m (1 + e) v_{\text{imp}}$ em **todas** as velocidades (tanto de $2\text{ m}$ quanto de $30\text{ m}$).
  - **Teste padrão FIFA (`[1]`):** Soltando de $2,00\text{ m}$ no concreto, a altura do 1º rebote deve ficar entre **$135\text{ cm}$ e $155\text{ cm}$** (linhas verdes na régua 3D).

### C) `drag_scale` (Arrasto Aerodinâmico na Queda) — Teclas `[F5]` (menos ar) / `[F6]` (mais ar)
- **Onde fica no código:** `FOOTBALL_CD_LUT` em `src/physics/profile.rs`.
- **O que faz:** Quando você solta uma bola de futebol de muito alto ($> 15\text{ m}$), ela entra na **crise de arrasto** ($v \approx 12\text{ m/s}$, onde $C_D$ cai de $0,47$ para $0,16$).
  - **Sintoma ("A bola parece demorar para cair / flutuar" ou "cai rápido demais feito chumbo"):** **Aperte `[F5]` / `[F6]`** para escalar o arrasto do ar `drag_scale` e observe no HUD a velocidade de impacto `v_impacto` ao tocar o chão. (Se zerar `drag_scale = 0.0`, a bola cai em queda livre de vácuo pura $v = \sqrt{2gh}$).

---

## 4. Mapa Completo de Teclas na Janela 3D

| Tecla | Ação |
| :--- | :--- |
| **`B`** ou **`0`** | **Alternar Bola (Campo vs Futsal):** Troca física, massa, raio ($11\text{cm} \to 10\text{cm}$), cores e materiais visuais dinamicamente |
| **`9`** | Alternar **Tamanho da Sala** ($3\times 3\text{ m}$ vs $6\times 8\text{ m}$) |
| **`ESPAÇO`** | **Soltar / Lançar** a bola (ou relançar imediatamente) |
| **`R`** | **Resetar** a bola na posição de mira (pausa e exibe a linha tracejada ciano de previsão) |
| **`P`** | **Pausar / Continuar** a física no instante atual |
| **`T`** | Alternar entre **Sala Fechada (com teto/paredes)** e **Céu Aberto (Sem Limite de Altura!)** |
| **`C`** | Alternar **Câmera Seguir a Bola** (ideal para quedas de 15m a 100m) |
| **`1` a `7`** | **Presets:** `1` Queda FIFA 2m · `2` Falta Curva · `3` Knuckleball · `4` Trivela · `5` Embaixadinha · `6` **Queda 15m (Fora)** · `7` **Queda 35m (Prédio)** |
| **`E` / `Q`** | **Subir / Descer Altura Inicial (`Y`)** — segure **`SHIFT`** para subir/descer muito rápido (até 200m) |
| **`F` / `H`** | Mover posição inicial **Lateral `X`** (Esquerda / Direita — permite tirar a bola da sala) |
| **`V` / `N`** | Mover posição inicial **Profundidade `Z`** (Trás / Frente — permite tirar a bola da sala) |
| **`Setas`** | Direção horizontal da mira (`Yaw`) e ângulo vertical de lançamento (`Pitch`) |
| **`W` / `S`** | Aumentar / Diminuir a **Força / Velocidade** de lançamento (`0` a `50 m/s`) |
| **`I` / `K`** | Aumentar / Diminuir **Topspin (+)** / **Backspin (-)** em RPM |
| **`J` / `L`** | Aumentar / Diminuir **Sidespin** (efeito lateral esquerda/direita) em RPM |
| **`U` / `O`** | Aumentar / Diminuir **Gyrospin** em RPM (`Z` zera todos os spins) |
| **`TAB`** | Alternar **Modo de Interação** (*Soltar*, *Lançar Direto*, *Peito do Pé*, *Chapa*, *Trivela*, *Raquete*, *Taco*) |
| **`M`** | Alternar agente entre **Adulto (75 kg)** e **Criança (32 kg)** |
| **`G`** | Alternar piso entre **Concreto Rígido** e **Grama Natural FIFA** |
| **`X`** ou **`F10`** | **Ocultar / Exibir HUD** (Limpa todo o texto da tela para ver o 3D sem distrações) |
| **`F11`** | **Executar Calibração por IA** (Gera relatório e salva em `telemetry/ai_calibration_report.json`) |
| **`F12`** | **Exportar Telemetria da Sessão** (Salva `latest_run.json`, `impacts_latest.csv` e `session_history.jsonl`) |
| **`Y`** | Alternar **Modo de Contato:** Contínuo Viscoelástico (~9.5ms) vs Impulso Instantâneo |
| **`F7` / `F8`** | Diminuir / Aumentar **`squash_boost`** (Ganho de aceleração e impulso na volta por amassamento) |
| **`F1` / `F2`** | Diminuir / Aumentar **`cor_scale`** (Impulso / Elasticidade geral do rebote) |
| **`F3` / `F4`** | Diminuir / Aumentar **`high_speed_cor_loss`** (Perda de impulso específica em quedas altas / chutes fortes) |
| **`F5` / `F6`** | Diminuir / Aumentar **`drag_scale`** (Arrasto do ar / Velocidade terminal na queda) |
| **`[` / `]`** | Diminuir / Aumentar **Pressão Interna** da bola (`0.20` a `1.50 bar`) |
| **`-` / `=`** | **Câmera Lenta** (`0.06x`, `0.12x`, `0.25x`, `0.5x`, `1.0x`, `2.0x`) |
| **`A` / `D`** | Orbitar câmera ao redor da bola/sala |
| **`PgUp` / `PgDn`** | Aproximar / Afastar zoom da câmera (`1.5m` até `45m`) |

---

## 5. Comparativo Físico Canônico: Futebol de Campo vs Futsal Oficial

| Propriedade Física | Futebol de Campo Oficial (Size 5) | Futsal Oficial (Size 4 / CBFS) | Efeito Observável no Simulador |
| :--- | :---: | :---: | :--- |
| **Massa ($m$)** | $430\text{ g}$ ($0,430\text{ kg}$) | $420\text{ g}$ ($0,420\text{ kg}$) | Massa quase idêntica em volumes muito distintos |
| **Raio ($R$) e Circunferência** | $11,0\text{ cm}$ ($C = 69,1\text{ cm}$) | $10,03\text{ cm}$ ($C = 63,0\text{ cm}$) | Esfera de Futsal é visualmente $9,1\%$ menor |
| **Rebote FIFA 2m ($h_{\text{rebote}}$)** | **$1,35\text{--}1,55\text{ m}$** ($e \approx 0,832$) | **$0,55\text{--}0,65\text{ m}$** ($e \approx 0,520$) | Futsal amortece drasticamente o quique vertical |
| **Duração do Choque ($t_c$)** | $\approx 9,5\text{ ms}$ | $\approx 10,6\text{--}12,1\text{ ms}$ | Contato mais demorado com dissipação por espuma interna |
| **Rigidez de Membrana ($k$)** | $42.000\text{ N/m}^{1,38}$ | $245.000\text{ N/m}^{1,34}$ | Deformação mais rígida e contida no impacto |
| **Pressão Nominal ($P$)** | $0,90\text{ bar}$ | $0,70\text{ bar}$ | Faixa operacional normatizada |
| **Coeficiente de Rolamento ($C_{rr}$)** | $0,008$ (liso) / $0,050$ (grama) | $0,032$ (quadra indoor) | Bola de futsal freia em $\approx 35\text{ m}$ em passe de $10\text{ m/s}$ |
| **Cores e Visual 3D** | Branco c/ gomos pretos | Amarelo vibrante c/ gomos azul marinho | Identificação imediata na janela |

---

## 6. Onde Editar os Valores Definitivos no Código

Depois de encontrar no teclado (`F1..F6`) o comportamento idêntico aos vídeos:
- **[`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):** Contém as constantes e tabelas `CANONICAL_FOOTBALL`, `CANONICAL_FUTSAL`, `FOOTBALL_COR_LUT`, `FUTSAL_COR_LUT`, `FOOTBALL_CD_LUT` e `FUTSAL_CD_LUT`.
- **[`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs):** Contém todas as equações de aerodinâmica (`evaluate_aerodynamics`), colisão oblíqua e impulso (`resolve_oblique_impact`), contato contínuo viscoelástico (`resolve_continuous_contact`) e rolamento (`step_ground_rolling_and_sleep`).
- **[`src/physics/interactor.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/interactor.rs):** Contém as propriedades de interação de Adulto/Criança, partes do pé, raquete e taco.

---

## 7. Telemetria, Logs e Calibração por IA (Headless & Runtime)

Para que agentes de Inteligência Artificial ou scripts externos possam obter dados experimentais precisos, testar hipóteses e calibrar variáveis físicas sem intervenção humana:

### A) Execução Headless Instantânea (Sem Janela Gráfica)
Ideal para IAs rodando no terminal ou em pipelines de CI:

```bash
# Executa a suíte de 8 benchmarks físicos em ~30 ms e grava o relatório estruturado:
cargo run -- --benchmark
# ou: cargo run -- --calibrate / --headless / --ai-eval
```
- **Saída no Terminal:** Tabela resumida com todos os 8 critérios (Status, Medido, Alvo, Tolerância, Erro % e Sugestões de Calibração).
- **Arquivo JSON Gerado:** [`telemetry/ai_calibration_report.json`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/telemetry/ai_calibration_report.json) pronto para consumo de LLMs ou algoritmos de otimização (Nelder-Mead, Algoritmos Genéticos, Gradiente).

### B) Logs Estruturados no Terminal (`stdout`)
Durante a simulação interativa (`cargo run`), o motor emite eventos telemetricos em tempo real com prefixos padronizados para fácil captura via script:
- `[AI_TELEMETRY:LAUNCH]` — Posição, velocidade, rotação (RPM) e ferramenta do lançamento.
- `[AI_TELEMETRY:IMPACT]` — Número do quique, velocidade de chegada e retorno, COR real medido, tempo de contato contínuo em ms, amassamento máximo ($\delta_{max}$) e pico de aceleração em Gs.
- `[AI_TELEMETRY:APEX]` — Altura máxima alcançada no rebote e distância percorrida.
- `[AI_TELEMETRY:SLEEP]` — Distância final e tempo até parada total na grama ou concreto.

### C) Exportação em Tempo Real no Jogo (Teclas de Atalho)
- **`[F11]`**: Executa a suíte de calibração completa e atualiza o relatório JSON em disco.
- **`[F12]`**: Exporta toda a telemetria gravada na sessão atual para a pasta `telemetry/`:
  - `telemetry/latest_run.json` — Objeto estruturado com todos os parâmetros do último lançamento.
  - `telemetry/impacts_latest.csv` — Tabela CSV pronta para plotagem no Python/Pandas com colunas: `bounce_index, t_contact_sec, v_in_ms, v_out_ms, effective_cor, contact_time_ms, max_compression_cm, peak_accel_g, is_continuous`.
  - `telemetry/session_history.jsonl` — Histórico cumulativo em formato JSON Lines (`.jsonl`).
- **`[X]` ou `[F10]`**: Oculta ou exibe o HUD para gravações de tela ou visualização limpa do 3D.

