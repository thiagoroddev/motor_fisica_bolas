# Sala de Bolas 3D — Motor de Física e Calibrador Experimental (Rust + Bevy)

Ambiente interativo em **Rust + Bevy Engine (0.20)** com solver interno de dupla precisão (`f64` / `DVec3` / `DQuat`) e interpolação visual (`f32`) para calibração física e biomecânica das bolas esportivas.

Atualmente suporta sete modalidades canônicas oficiais completas com alternância dinâmica em tempo real:
- **Bola #1: Futebol de Campo Oficial** (`CANONICAL_FOOTBALL` — FIFA Quality Pro Size 5, $430\text{ g}$, $R=11,0\text{ cm}$)
- **Bola #2: Basquete Oficial** (`CANONICAL_BASKETBALL` — FIBA Size 7 / NBA 29.5", $600\text{ g}$, $R=12,0\text{ cm}$)
- **Bola #3: Tênis de Mesa / Ping-Pong Oficial** (`CANONICAL_TABLE_TENNIS` — ITTF 40+ Três Estrelas, $2,70\text{ g}$, $R=2,00\text{ cm}$)
- **Bola #4: Tênis de Campo Oficial** (`CANONICAL_TENNIS` — ITF Type 2 Pressurizada, $57,7\text{ g}$, $R=3,35\text{ cm}$)
- **Bola #5: Golfe Oficial Competitivo** (`CANONICAL_GOLF` — USGA / R&A Multi-layer Solid, $45,6\text{ g}$, $R=2,135\text{ cm}$)
- **Bola #8: Futsal Oficial** (`CANONICAL_FUTSAL` — FIFA Quality Pro Size 4 / CBFS Adulto, $420\text{ g}$, $R=10,03\text{ cm}`)
- **Bola #9: Vôlei Indoor Oficial** (`CANONICAL_VOLLEYBALL` — FIVB Size 5, $270\text{ g}$, $R=10,5\text{ cm}$)
- **Bola #10: Bola de Sorteio** (`CANONICAL_LOTTERY_DRAW` — borracha natural maciça do globo da Caixa, $66\text{ g}$, $R=2,5\text{ cm}$; sem norma de federação, alvos sintetizados na pesquisa da `TASK-RF-024`)

---

## 1. Como Rodar o Simulador 3D e os Testes

Na raiz do projeto (`/run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas`):

```bash
# Abrir a janela 3D interativa de calibração:
cargo run

# Rodar a suíte de testes automatizados de validação física (Normas FIFA, FIBA, ITTF, USGA, ITF, FIVB):
cargo test

# Executar a bateria headless de calibração para todas as bolas ou individualmente:
cargo run -- --benchmark
cargo run -- --benchmark --volleyball
cargo run -- --benchmark --tennis
cargo run -- --benchmark --golf
cargo run -- --benchmark --ping-pong
cargo run -- --benchmark --basquete
cargo run -- --benchmark --futsal
cargo run -- --benchmark --campo
cargo run -- --benchmark --bola-sorteio

# Medir a CPU do contato entre bolas (60 bolas de sorteio numa caixa agitada, 10 s simulados):
cargo run --release -- --benchmark-contato

# Abrir o globo de sorteio (Stresa) e medir a CPU dele no passo real do modo:
cargo run --release -- --sorteio
cargo run --release -- --benchmark-globo

# Regenerar o modelo 3D do globo a partir de assets/sorteio/globo_stresa.json (Blender 5.2, sem janela):
blender --background --factory-startup --python ferramentas/blender/globo_stresa.py
```

> **Globo de sorteio (TASK-RF-031, em desenvolvimento):** `--sorteio` abre o globo inspirado na Stresa da Ryo-Catteau.
> - **Peças:** uma roda com 4 pás e o cubo com 3 hastes inclinadas giram em sentidos opostos. O movimento da parede traseira permanece uma hipótese configurável.
> - **Física:** as 60 bolas ficam no passo de cena, com as fronteiras cinemáticas de `src/physics/kinematic.rs` (DIR-ADR-006-01).
> - **Geometria:** a fonte única é `assets/sorteio/globo_stresa.json`, lido pela física (`src/physics/globe.rs`) e pelo script do Blender que gera `assets/sorteio/globo_stresa.glb`. As medidas vêm de fotos e estão em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/02 - Geometria da Stresa medida em fotos.md`.
> - **Globos lado a lado:** três máquinas desenham a mesma simulação, como na fileira da Caixa (lista `GLOBOS` em `src/sorteio/mod.rs`): o ativo (`globo_stresa.glb`, x = −0,40 m), o backup congelado (`globo_stresa_backup.glb`, x = 0,40 m) e o da catraca rotativa (`globo_stresa_catraca.glb`, x = 1,20 m). O terceiro é o ativo com a catraca do projeto `3D/catraca-globo`; para refazê-lo: `blender --background --factory-startup --python ferramentas/blender/globo_stresa_catraca.py`.
> - **Teclas:** `Espaço` inicia a carga e o sorteio; `P` pausa, `C` câmera lenta, `R` reinicia, `1`/`2` e `3`/`4` ajustam o rpm nominal da roda e das hastes, `A`/`D` ou o botão direito giram a câmera; `F1`, `F2` e `F4` focam cada globo e `F3` mostra a fileira.
> - **Conferência sem operador:** `--captura arquivo.png [segundos]` salva uma tela e fecha; `--foco <n> [distância]` escolhe onde a câmera começa (0 = fileira, 1 em diante = globo).
> - **Estado:** a F6b integra o ciclo de carga, captura e canaleta; a fidelidade visual e o funcionamento completo ainda precisam de validação.

> **Contato entre bolas (TASK-RF-027):** o passo de cena (`src/physics/scene.rs`) junta em ilhas as bolas em contato ou ao alcance no subpasso e integra cada ilha em micro-passos, com a lei do par de `src/physics/ball_contact.rs` (Hertz composto, atrito com histórico, freio de rolamento e de pivô). A bola isolada segue o passo de uma bola, sem mudança. O benchmark grava `telemetry/benchmark_contato.json`; a decisão está na ADR `docs-mentor/decisoes/2026-11-15--contato-entre-bolas-no-passo-de-cena.md` (DIR-ADR-005-01).

> **Nota sobre compilação rápida:** O arquivo `.cargo/config.toml` aponta para `../../repo-outros-ubuntu/Engines/bevy/target`, reutilizando o cache do Bevy, e grava no binário o caminho do `libmujoco` do `vendor/`. Os dois caminhos precisam ser atualizados ao mover as pastas. Recompilações após editar parâmetros levam apenas **~1 a 3 segundos**.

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
- **Onde fica no código:** `FOOTBALL_COR_LUT` / `BASKETBALL_COR_LUT` / `FUTSAL_COR_LUT` em `src/physics/profile.rs` e `compute_effective_cor` em `src/physics/solver.rs`.
- **O que faz:** Toda bola pressurizada sofre **perda viscoelástica dependente da velocidade de impacto ($v_n$)**. Em uma queda de $2\text{ m}$ ($v_{\text{imp}} = 6,26\text{ m/s}$), o COR é Alto. Mas ao cair de $25\text{ m}$ ($v_{\text{imp}} \approx 20\text{ m/s}$), a bola deforma muito e o COR cai progressivamente.
  - **Sintoma 1 ("A bola parece morta/pesada ao cair de muito alto, quica pouco"):** Aperte **`[F3]`** para reduzir `high_speed_cor_loss`.
  - **Sintoma 2 ("A bola quica alto demais quando cai do alto"):** Aperte **`[F4]`** para aumentar `high_speed_cor_loss`.

### B) `cor_scale` e Pressão Interna (`gauge_pressure_bar`) — Teclas `[F1]` / `[F2]` e `[` / `]`
- **Onde fica no código:** Tabelas de COR e `PneumaticModel::Pressurized` em `src/physics/profile.rs`.
- **O que faz:** Altera o Coeficiente de Restituição (COR) e o impulso normal $|\vec{J}_n| = m (1 + e) v_{\text{imp}}$ em todas as velocidades.
  - **Teste padrão FIFA/FIBA (`[1]`):** Soltando de $2,00\text{ m}$ no piso rígido, a régua milimétrica exibe a faixa verde normatizada adaptada para cada bola.

### C) `drag_scale` (Arrasto Aerodinâmico na Queda) — Teclas `[F5]` (menos ar) / `[F6]` (mais ar)
- **Onde fica no código:** `FOOTBALL_CD_LUT`, `BASKETBALL_CD_LUT`, `FUTSAL_CD_LUT` em `src/physics/profile.rs`.

---

## 4. Mapa Completo de Teclas na Janela 3D

| Tecla | Ação |
| :--- | :--- |
| **`B`** ou **`0`** | **Alternar Bola (Campo $\to$ Futsal $\to$ Basquete $\to$ Ping-Pong $\to$ Golfe $\to$ Tênis $\to$ Vôlei $\to$ Beisebol $\to$ SuperBall $\to$ Sorteio):** Troca física, massa, raio ($11\text{cm} \to 10\text{cm} \to 12\text{cm} \to 2\text{cm} \to 2,135\text{cm} \to 3,35\text{cm} \to 10,5\text{cm} \to 3,64\text{cm} \to 2,35\text{cm} \to 2,5\text{cm}$), cores e materiais visuais dinamicamente |
| **`9`** | Alternar **Tamanho da Sala** ($3\times 3\text{ m}$ vs $6\times 8\text{ m}$) |
| **`ESPAÇO`** | **Soltar / Lançar** a bola (ou relançar imediatamente) |
| **`R`** | **Resetar** a bola na posição de mira (pausa e exibe a linha tracejada ciano de previsão) |
| **`P`** | **Pausar / Continuar** a física no instante atual |
| **`T`** | Alternar entre **Sala Fechada (com teto/paredes)** e **Céu Aberto (Sem Limite de Altura!)** |
| **`C`** | Alternar **Câmera Lenta**: velocidade normal `1x` ↔ `0.25x` (igual aos spikes) |
| **`8`** | Alternar **Câmera Seguir a Bola** (ideal para quedas de 15m a 100m) |
| **`1` a `7`** | **Presets:** `1` Queda Padrão 2m · `2` Falta Curva · `3` Knuckleball · `4` Trivela · `5` Embaixadinha · `6` **Queda 15m (Fora)** · `7` **Queda 35m (Prédio)** |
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
| **`Y`** | Alternar **Modo de Contato:** Contínuo Viscoelástico (~9.5--11.5ms) vs Impulso Instantâneo |
| **`F7` / `F8`** | Diminuir / Aumentar **`squash_boost`** (Ganho de aceleração e impulso na volta por amassamento) |
| **`F1` / `F2`** | Diminuir / Aumentar **`cor_scale`** (Impulso / Elasticidade geral do rebote) |
| **`F3` / `F4`** | Diminuir / Aumentar **`high_speed_cor_loss`** (Perda de impulso específica em quedas altas / chutes fortes) |
| **`F5` / `F6`** | Diminuir / Aumentar **`drag_scale`** (Arrasto do ar / Velocidade terminal na queda) |
| **`[` / `]`** | Diminuir / Aumentar **Pressão Interna** da bola |
| **`-` / `+`** (ou `=`) | Diminuir / Aumentar a **velocidade da simulação** em passos (`0.06x`, `0.12x`, `0.25x`, `0.5x`, `1.0x`, `2.0x`); a velocidade aparece na segunda linha do HUD |

`[`, `]`, `-`, `+` e `=` são lidos pelo **caractere** que a tecla produz, e não pela posição física: funcionam em qualquer layout (inclusive ABNT2) e no teclado numérico. As letras, números e teclas de função seguem a posição física.
| **`A` / `D`** | Orbitar câmera ao redor da bola/sala |
| **`PgUp` / `PgDn`** | Aproximar / Afastar zoom da câmera (`1.5m` até `45m`) |

---

## 4.1. Modo Bancada de Impacto com Carrinho RC

```bash
cargo run -- --carrinho
```

Quadra de futsal (40 × 20 m) dentro de uma sala de 44 × 24 × 8 m, com gols de 3 × 2 m nos dois lados, e um carrinho RC 1:10 de plástico ABS (~0,45 m, 1,5 kg) com física própria (`src/physics/rc_car.rs`, modelo de bicicleta em f64). A bola é a de futebol de campo e roda **com os mesmos sistemas do simulador principal**: física, visual, comandos de lançamento, prévia, régua, trilha, HUD e câmera. O modo fica em `src/carrinho/`.

**`Enter`** alterna entre os dois modos. O carrinho fica onde foi deixado.

**Modo carrinho**

| Tecla | Ação |
| :--- | :--- |
| **`W` / `↑`** | Acelerar (com o carrinho em ré, freia) |
| **`S` / `↓`** | Frear; parado, engata a ré |
| **`A` / `D`** ou **`←` / `→`** | Virar para a esquerda / direita |
| **`ESPAÇO`** | Freio de mão |
| **`R`** | Voltar o carrinho ao início |
| **`M`** | Trocar a massa do carrinho: 0,75 / 1,5 / 3 / 6 kg (mais a do implemento) |
| **`N`** | Trocar o material das faces de impacto do implemento: ABS, borracha, madeira, aço |
| **`Tab`** | Trocar o implemento: placa fixa → pistão de soco → lâmina → escavadeira |
| **`F`** / **`G`** | Pistão: socar / trocar a velocidade do soco (2, 4, 6, 8 m/s) |
| **`I/K`**, **`J/L`** | Lâmina: inclinar (para trás vira rampa) / girar o ângulo |
| **`J/L`**, **`I/K`**, **`U/O`**, **`Y/H`** | Escavadeira: giro da base, lança, braço e caçamba |
| **`P`** | Pausar / continuar tudo (carrinho e bola) |
| **`C`**, **`-` / `+`** | Câmera lenta, a mesma escala de tempo do simulador principal |
| **Botão direito do mouse** | Arrastar para girar a câmera (volta para trás do carrinho depois de 2 s) |
| **Roda do mouse** | Aproximar / afastar a câmera |

**Modo lançador:** as teclas da seção 4, com o HUD e a câmera do simulador principal. Diferenças na arena: a sala fica sempre na medida da quadra, sem céu aberto (`T` e `9` não mudam a sala), e a posição de lançamento fica dentro dela (os presets de 15 m e 35 m ficam abaixo do teto de 8 m). O `P`, o `R` e o `ESPAÇO` do lançador valem só para a bola: o carrinho continua andando enquanto a bola espera o lançamento. O placar conta um gol uma vez até a bola voltar à quadra, e o modo não salva a telemetria em `telemetry/`.

**Contato com a bola e as traves (TASK-RF-003).** A bola bate no carrinho (no chassi e na placa fixa de 30 × 12 × 1,5 cm à frente dele) e nas traves e travessões, redondos de 8 cm. O contato é o mesmo contato contínuo do quique: o tempo de contato, a direção e o giro de saída saem da mola da bola, e o carrinho recebe a força oposta, perdendo velocidade e girando conforme o ponto do impacto. O carrinho também bate nas traves. As redes continuam só visuais.

O rodapé mostra o último impacto: em que peça foi, o ângulo entre a normal e a velocidade relativa (0° é de frente), a velocidade relativa e a normal, a duração do contato, a compressão máxima da bola, a velocidade e o giro com que ela sai, e a reação no corpo (variação de velocidade e impulso).

**Implementos (TASK-RF-004).** Quatro objetos à frente do carrinho, trocados com `Tab`: a placa fixa da fatia 2 (padrão), um pistão de soco de 15 cm de curso na altura do centro da bola (avança na velocidade escolhida e volta devagar), uma lâmina de 34 × 14 cm com inclinação e ângulo (inclinada para trás, vira rampa) e um braço de escavadeira com giro, lança, braço e caçamba. As juntas têm atuador cinemático: seguem o comando com limite de curso e velocidade e não cedem ao impacto; a reação vai para o carrinho e o rodapé mostra o trabalho do atuador no último impacto, que fecha o balanço de energia. Cada implemento soma a sua massa à do carrinho (pistão 0,25 kg, lâmina 0,3 kg, escavadeira 0,6 kg). As peças em movimento podem entrar nas paredes e nas traves, porque o choque do carrinho usa só a carroceria e a parte da frente em repouso. A decisão está em `docs-mentor/decisoes/2026-10-26--implementos-com-atuadores-cinematicos.md`.

Os coeficientes bola–objeto (restituição e atrito do ABS, da borracha, da madeira, do aço e da trave) **não têm medição publicada** e são hipóteses a calibrar (pesquisa 5.1 da base compartilhada do futebol de campo). O carrinho é plano: a parte vertical da reação vai para o piso, sem arfagem nem capotagem. A decisão está em `docs-mentor/decisoes/2026-10-26--contato-da-bola-com-corpos-rigidos.md`.

## 4.2. Modo Desafio da Falta

```bash
cargo run -- --desafio
```

Um desafio só: cobrar a falta **por fora da barreira e acertar o ângulo**, com a bola de futebol de campo e a física do solver. A bola fica a 20 m do gol oficial (7,32 × 2,44 m), encostada na meia-lua; a barreira são quatro bonecos de treino a 9,15 m, cobrindo a trave de perto; o alvo é o quadro aceso de 1,0 × 0,9 m no ângulo dessa trave. Sem efeito não há solução: quem passa pela ponta da barreira sem curva sai longe do ângulo. O modo fica em `src/desafio/`.

| Tecla | Ação |
| :--- | :--- |
| **`←` / `→`** | Direção da cobrança (até 25° para cada lado) |
| **`↑` / `↓`** | Altura (2° a 35°) |
| **`W` / `S`** | Força (65 a 115 km/h) |
| **`A` / `D`** | Efeito: curva para a esquerda / direita (até 800 rpm) |
| **`Shift`** | Ajuste fino; o toque curto já anda devagar e a tecla segurada acelera |
| **`ESPAÇO`** | Chutar; depois do chute, voltar à mira |
| **`R`** | Repetir a cobrança sem esperar o resultado |
| **`C`** | Trocar a câmera: atrás da bola / atrás do gol |
| **`P`** | Pausar / continuar o voo |

**Como se joga.** A linha amarela mostra só os primeiros 6 m do voo e some antes da barreira; o resto se aprende chutando. Cada cobrança deixa um rastro (as três últimas ficam na tela, com a marca de onde a bola cruzou a barreira e a linha do gol) e a faixa de resultado diz o desfecho, o erro em metros em relação ao ângulo e os números do chute: saída, giro, curva lateral, folga na barreira e velocidade na linha. Desfechos: no ângulo por fora (o objetivo), no ângulo por cima da barreira, gol fora do ângulo, trave, barreira e fora. Estrelas pelo número de cobranças até cumprir o objetivo: 3 até a terceira, 2 até a sexta, 1 depois. Nada é gravado em disco.

**Física.** A cobrança é um lançamento direto (`BallLaunchConfig` em `DirectLaunch`): direção, altura, velocidade e giro lateral iniciais; daí em diante o voo é o do solver, com arrasto, Magnus e esteira. Traves, travessão e bonecos são corpos fixos no contato contínuo (`step_ball_with_bodies`). A rede é um corpo leve que a bola arrasta, segurado por mola e amortecedor, com um bolso que fecha em volta da bola: num painel fixo a bola devolveria cerca de 30% da velocidade por conta própria. Massa, rigidez e amortecimento da rede e o material dela **não têm medição publicada** e são hipóteses a calibrar (`src/desafio/campo.rs`). A regra, a prévia e os testes usam o mesmo passo fixo de 1/240 s (`src/desafio/regras.rs`), por isso a prévia coincide com o voo.

## 5. Comparativo Físico Canônico: Campo vs Futsal vs Basquete vs Ping-Pong vs Golfe vs Tênis vs Vôlei vs Beisebol vs Super Ball vs Bola de Sorteio

| Propriedade Física | Futebol de Campo (Size 5) | Futsal Oficial (Size 4) | Basquete Oficial (Size 7) | Tênis de Mesa / Ping-Pong (ITTF 40+) | Golfe Oficial (USGA / R&A) | Tênis de Campo (ITF Type 2) | Vôlei Indoor Oficial (FIVB Size 5) | Beisebol Oficial (MLB / NCAA / WBSC) | Super Ball Oficial (Zectron® / Polibutadieno) | Bola de Sorteio (borracha natural maciça) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Massa ($m$)** | $430\text{ g}$ ($0,430\text{ kg}$) | $420\text{ g}$ ($0,420\text{ kg}$) | $600\text{ g}$ ($0,600\text{ kg}$) | $2,70\text{ g}$ ($0,0027\text{ kg}$) | $45,6\text{ g}$ ($0,0456\text{ kg}$) | $57,7\text{ g}$ ($0,0577\text{ kg}$) | $270\text{ g}$ ($0,270\text{ kg}$) | $145\text{ g}$ ($0,145\text{ kg}$) | $49,5\text{ g}$ ($0,0495\text{ kg}$) | $66\text{ g}$ ($0,066\text{ kg}$) |
| **Raio ($R$) e Circunferência** | $11,0\text{ cm}$ ($C = 69,1\text{ cm}$) | $10,03\text{ cm}$ ($C = 63,0\text{ cm}$) | $12,0\text{ cm}$ ($C = 75,4\text{ cm}$) | $2,00\text{ cm}$ ($C = 12,57\text{ cm}$) | $2,135\text{ cm}$ ($C = 13,41\text{ cm}$) | $3,35\text{ cm}$ ($C = 21,05\text{ cm}$) | $10,5\text{ cm}$ ($C = 66,0\text{ cm}$) | $3,64\text{ cm}$ ($C = 22,87\text{ cm}$) | $2,35\text{ cm}$ ($C = 14,77\text{ cm}$) | $2,5\text{ cm}$ ($D = 50\text{ mm}$) |
| **Rebote Queda 2m (c/ Ar)** | **$1,35\text{--}1,55\text{ m}$** | **$0,55\text{--}0,65\text{ m}$** | **$1,05\text{--}1,25\text{ m}$** | **$0,95\text{--}1,20\text{ m}$** ($1,04\text{ m}$) | **$1,30\text{--}1,45\text{ m}$** ($1,37\text{ m}$) | **$1,00\text{--}1,20\text{ m}$** ($1,15\text{ m}$) | **$1,00\text{--}1,25\text{ m}$** ($1,15\text{ m}$) | **$0,62\text{--}0,80\text{ m}$** ($0,70\text{ m}$) | **$1,40\text{--}1,65\text{ m}$** ($1,57\text{ m}$) | **$1,25\text{ m}$** (alvo sintetizado $1,19\text{--}1,42\text{ m}$) |
| **Duração do Choque ($t_c$)** | $\approx 9,5\text{ ms}$ | $\approx 10,6\text{--}12,1\text{ ms}$ | $\approx 10,5\text{--}11,5\text{ ms}$ | $\approx 0,67\text{--}0,70\text{ ms}$ | $\approx 0,45\text{--}0,55\text{ ms}$ ($0,50\text{ ms}$) | $\approx 5,0\text{--}6,0\text{ ms}$ ($5,39\text{ ms}$) | $\approx 8,5\text{--}12,0\text{ ms}$ ($10,99\text{ ms}$) | $\approx 1,0\text{--}1,5\text{ ms}$ ($1,40\text{ ms}$) | $\approx 2,2\text{--}4,5\text{ ms}$ ($2,75\text{ ms}$) | $\approx 3,1\text{ ms}$ |
| **Rigidez / Deformação ($k$)** | $195.000\text{ N/m}^{1,38}$ | $245.000\text{ N/m}^{1,34}$ | $185.000\text{ N/m}^{1,30}$ | $60.000\text{ N/m}$ (Casca oca) | $1.850.000\text{ N/m}$ (Núcleo sólido) | $62.000\text{ N/m}^{1,30}$ (Membrana borracha) | $68.000\text{ N/m}^{1,30}$ (Membrana laminada) | $1.200.000\text{ N/m}$ (Núcleo enrolado) | $45.000\text{ N/m}^{1,32}$ (Elastômero maciço) | $52.700\text{ N/m}$ em $4\text{ mm}$, expoente $1,5$ (Hertz) |
| **Pressão Nominal ($P$)** | $0,90\text{ bar}$ ($13,1\text{ psi}$) | $0,70\text{ bar}$ ($10,1\text{ psi}$) | $0,55\text{ bar}$ ($8,0\text{ psi}$) | Não pressurizada | Não pressurizada | $0,83\text{ bar}$ ($12,0\text{ psi}$) | $0,31\text{ bar}$ ($4,50\text{ psi}$) | Não pressurizada | Não pressurizada | Não pressurizada (maciça) |
| **Coeficiente de Rolamento ($C_{rr}$)** | $0,008$ (liso) / $0,050$ (grama) | $0,032$ (quadra indoor) | $0,025$ (parquet de madeira) | $0,005$ (mesa ITTF) | $0,005$ (liso) / $0,120$ (green) | $0,028$ (hard court) / $0,055$ (saibro) | $0,020$ (taraflex/piso poliesportivo) | $0,026$ (infield/concreto) | $0,012$ (concreto rígido) | $0,003$ (histerese) |
| **Cores e Visual 3D** | Branco c/ gomos pretos | Amarelo vibrante c/ azul | Laranja/terracota c/ canais pretos | Branco opaco fosco ITTF | Branco pérola PBR c/ covinhas | Amarelo fluorescente c/ costura | Azul royal c/ amarelo Mikasa V200W | Couro branco c/ costuras vermelhas | Magenta vibrante glossy Wham-O | Amarelo-laranja c/ números escuros |

---

## 6. Onde Editar os Valores Definitivos no Código

Depois de encontrar no teclado (`F1..F6`) o comportamento idêntico aos vídeos:
- **[`src/physics/profile.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/profile.rs):** Contém as constantes e tabelas `CANONICAL_FOOTBALL`, `CANONICAL_FUTSAL`, `CANONICAL_BASKETBALL`, `CANONICAL_TABLE_TENNIS`, `CANONICAL_GOLF`, `CANONICAL_TENNIS`, `CANONICAL_VOLLEYBALL`, `CANONICAL_BASEBALL`, `CANONICAL_SUPERBALL`, `CANONICAL_LOTTERY_DRAW`, e as respectivas LUTs de COR e arrasto.
- **[`src/physics/solver.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/solver.rs):** Contém todas as equações de aerodinâmica (`evaluate_aerodynamics`), colisão oblíqua e impulso (`resolve_oblique_impact`), contato contínuo viscoelástico (`resolve_continuous_contact`) e rolamento (`step_ground_rolling_and_sleep`).
- **[`src/physics/interactor.rs`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/src/physics/interactor.rs):** Contém as propriedades de interação de Adulto/Criança, partes do pé, raquete e taco.
- **`src/physics/ball_contact.rs` e `src/physics/scene.rs`:** Contêm a lei de contato entre bolas (`PairSpring`, `tangential_spring_force`, `rolling_and_pivot_torque`) e o passo de cena com ilhas e repouso por grupo (`BallScene`). As constantes da mola tangencial ficam no topo de `ball_contact.rs`.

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

