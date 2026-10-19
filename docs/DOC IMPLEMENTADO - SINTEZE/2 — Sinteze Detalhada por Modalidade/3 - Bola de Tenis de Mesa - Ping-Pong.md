# 3. Bola de Tênis de Mesa / Ping-Pong (`ping-pong` — 40+ Plástica Moderna + Celuloide Legado)

## 3.1. Envelopes Regulamentares e Aprovação Técnica (ITTF Statutes 2026 & Technical Leaflet T3)

### A. Regra Oficial de Jogo (ITTF Statutes 2026, §2.3, p. 40)
- **Formato e Aparência:** Esférica, cor branca ou laranja, fosca (*matt*).
- **Diâmetro nominal:** **$40\text{ mm}$** ($0,040\text{ m} \implies R = 0,020\text{ m}$).
- **Massa nominal:** **$2,7\text{ g}$** ($0,00270\text{ kg}$).
- **Material:** Celuloide ou material plástico similar (nas competições atuais ITTF, bolas plásticas não-celuloide **"40+"** substituíram o celuloide inflamável **"40"** desde 2014).
- **Requisito Regulamentar da Mesa (Quique Padrão):** Uma bola padrão largada de $30\text{ cm}$ ($300\text{ mm}$) deve rebater a aproximadamente **$23\text{ cm}$** ($230\text{ mm}$) na mesa regulamentar ($\text{COR}_{\text{aparente,mesa}} \approx \sqrt{23/30} \approx 0,876$).

### B. Tolerâncias de Homologação Laboratorial (ITTF Technical Leaflet T3 — *The Ball*)
Os limites de aprovação laboratorial devem ficar estritamente separados das medições de lotes individuais:
- **Diâmetro (Bolas Não-Celuloide 40+):** Mínimo individual $\ge 40,00\text{ mm}$, máximo individual $\le 40,60\text{ mm}$; média amostral do diâmetro médio entre **$40,00\text{ e }40,50\text{ mm}$**.
- **Massa (T3 2015):** Individual entre **$2,67\text{ e }2,77\text{ g}$**, com média amostral entre **$2,69\text{ e }2,76\text{ g}$**.
- **Quique de Homologação em Aço:** Queda de **$305\text{ mm}$** (parte inferior da bola até a superfície de aço) com rebote exigido de **$240\text{ a }265\text{ mm}$** ($\text{COR}_{\text{aparente,aço}} \approx \sqrt{H_r / 305} \approx 0,887\text{–}0,932$).
- **Espessura de Parede e Dureza:** O protocolo T3 mede espessura por ultrassom em **6 posições** da esfera e testa *hardness* no polo e na costura (*seam*), mas **não publica uma espessura de parede obrigatória universal**, avaliando apenas a consistência interna do lote.
- **Pressão Interna:** **Não Aplicável (`internalPressure = None`)** — casca esférica polimérica fina e oca à pressão ambiente, sem câmara inflável.

---

## 3.2. Catálogo de Amostras Comerciais e Caracterização Estática/Estrutural

### A. Comparativo de 9 Bolas Comerciais Aprovadas pela ITTF (Lu et al., *PLOS ONE* 2024)
Estudo comparativo de 9 modelos comerciais ($n=9$ bolas por modelo, verificadas sob normas ITTF e GB/T), submetidas a **compressão quase-estática** (máquina JSV-1000, haste cilíndrica de $d=20\text{ mm}$, velocidade de deslocamento $10\text{ mm/min}$, aquisição a cada $0,01\text{ mm}$ até $F > 50\text{ N}$ ou $\delta > 1\text{ mm}$; avaliada em 2 polos e no equador nas bolas *seamed*) e **ensaio de rebote padronizado** ($H_0 = 305\text{ mm}$ sobre bloco de aço de $60\times 60\times 5\text{ cm}$, câmera Phantom V411 a $2000\text{ fps}$, $25\ ^\circ\text{C}$, 36% UR):

| Marca / Modelo Comercial | Construção | Polímero / Evidência Química (`EvidenceLevel`) | Dureza / Rigidez Quase-Estática ($K = F/\delta$) e Uniformidade | Altura de Rebote Médio ($H_0 = 305\text{ mm}$) |
| :--- | :---: | :--- | :--- | :---: |
| **DHS Celluloid 40+** | *Seamed* (2 hemisferas) | **Celuloide** (`MeasuredExactModel` — controle histórico) | Menor rigidez global de todas as 9 bolas; boa uniformidade polo/equador | $\approx \mathbf{251,3\text{ mm}}$ ($\text{COR}_{\text{app}} \approx 0,908$) — menor rebote |
| **DHS D40+ (3-Star)** | *Seamed* | **ABS** atribuído pela literatura (Tian et al. 2024; sem FTIR do lote) | Alta rigidez (grupo rígido superior); uniforme entre polo e equador | Superior ao celuloide; inferior às *seamless* |
| **DHS DJ40+ (3-Star)** | *Seamed* | "New plastic" / material polimérico moderno (não confirmado quimicamente) | Apresentou diferença estatística de rigidez entre polos e equador | Rebote intermediário-alto entre as *seamed* |
| **Nittaku Premium 40+** | *Seamed* | Plástico moderno (ABS atribuído à família Nittaku 40+ em Tian 2024) | Entre as mais rígidas do estudo; excelente uniformidade polo/equador | Alto rebote entre as *seamed* |
| **Butterfly A40+ (3-Star)** | *Seamed* | Plástico moderno ("Made in China"; ABS não declarado para A40+, apenas para S40+) | Entre as bolas *seamed* mais duras; boa uniformidade polo/equador | Rebote intermediário-alto |
| **Double Fish V40+ Volant** | *Seamed* | **ABS** confirmado pelo fabricante (`ManufacturerSpec`: *"ABS seamed ball"*) | Dureza inferior a Butterfly/Nittaku/DHS D40+, porém superior ao celuloide | Rebote moderado |
| **Yinhe S40+** | *Seamless* (casca integral) | Plástico moderno (`CertificationStandard`: lista ITTF *"Plastic seamless"*) | Menos rígida que o topo *seamed* e que a 729; isotrópica (sem costura) | $\approx \mathbf{260,8\text{ mm}}$ ($\text{COR}_{\text{app}} \approx 0,925$) — **maior rebote** |
| **729 40+** | *Seamless* | Plástico moderno | **Mais rígida das três *seamless*** ensaiadas | $\approx \mathbf{259,6\text{ mm}}$ ($\text{COR}_{\text{app}} \approx 0,923$) |
| **Joola Flash 40+** | *Seamless* | Plástico moderno (ITTF-146-B-06/15; não confundir com *Joola Super ABS*) | Rigidez similar à Yinhe S40+; isotrópica | $\approx \mathbf{259,7\text{ mm}}$ ($\text{COR}_{\text{app}} \approx 0,923$) |
| *(Ref. Externa)* **Xushaofa 40+ 3-Star** | *Seamless* | *"Poly plastic"* declarado pelo fabricante (`ManufacturerSpec`) | Sem ensaio mecânico primário equivalente (`Unknown` / `NR`) | `NR` (não copiar de Yinhe/729/Joola) |

> [!NOTE]
> **Conclusão Estrutural de Lu et al. (2024):** Em baixa velocidade ($H_0 = 305\text{ mm} \implies v_i \approx 2,45\text{ m/s}$), **todas as bolas plásticas 40+ são mais rígidas e quicam mais alto que a bola de celuloide**, e o grupo **seamless** apresenta rebote médio ligeiramente superior ao grupo **seamed**, embora várias bolas *seamed* (Butterfly A40+, Nittaku Premium, DHS D40+) tenham maior rigidez estática.

### B. Metrologia Direta de Lote, Espessura de Parede e Propriedades da Casca
1. **Nittaku 3-Star Premium Plástico vs. Celuloide (Inaba/Ozaki et al., *PMC5304273*, $n=5$ por material):**
   - **Nittaku 3-Star Premium Plastic (*seamed*):** Massa medida = **$2,726 \pm 0,008\text{ g}$**; Diâmetro medido = **$40,0 \pm 0,2\text{ mm}$** ($R = 0,0200\text{ m}$) $\implies$ Inércia idealizada de casca fina $I_{\text{ideal}} = \frac{2}{3}mR^2 \approx \mathbf{7,27 \times 10^{-7}\text{ kg}\cdot\text{m}^2}$ (`Derived`).
   - **Nittaku 3-Star Premium Celluloid (*seamed*):** Massa medida = **$2,742 \pm 0,007\text{ g}$**; Diâmetro medido = **$39,6 \pm 0,0\text{ mm}$** ($R = 0,0198\text{ m}$) $\implies$ Inércia idealizada $I_{\text{ideal}} \approx \mathbf{7,17 \times 10^{-7}\text{ kg}\cdot\text{m}^2}$ (`Derived`).
2. **Nittaku 3-Star Plástico vs. Celuloide — Amostra de Voo/Mesa (Lee, Ozaki & Goh, $n=25$ por material):**
   - **Plástico:** Massa = **$2,754 \pm 0,02\text{ g}$**, Diâmetro = **$40,40 \pm 0,06\text{ mm}$**.
   - **Celuloide:** Massa = **$2,743 \pm 0,01\text{ g}$**, Diâmetro = **$39,80 \pm 0,06\text{ mm}$**.
3. **Bola Comercial de Celuloide Genérica — Única Medição Direta Completa de Parede e Tração Dog-Bone (Ruan / Zhang et al., *Int. J. Mech. Sci.* 2006 & *Int. J. Impact Eng.* 2008):**
   - Duas hemisferas de celuloide (nitrocelulose + cânfora) unidas com sobreposição equatorial:
     - **Diâmetro meridional:** $39,70 \pm 0,05\text{ mm}$ (`MeasuredGenericBall`)
     - **Diâmetro no equador/costura:** $39,60 \pm 0,05\text{ mm}$ (`MeasuredGenericBall`)
     - **Espessura direta da parede ($t$):** **$0,38 \pm 0,02\text{ mm}$** (`MeasuredGenericBall` — **não transferir como dado medido de ABS moderno**)
     - **Módulo de Young ($E$) medido em corpos de prova *dog-bone* cortados da própria bola:** **$2,4\text{ GPa}$** (`MeasuredGenericBall`)
     - **Tensão de escoamento ($\sigma_Y$) medida:** **$47\text{ MPa}$** (`MeasuredGenericBall`, comportamento elástico-linear seguido de plástico quase perfeito).
   - *(Em outro estudo com micro-CT em bola genérica de ping-pong para impacto oblíquo, a espessura medida foi $t \approx 0,39\text{ mm}$, $D = 39,9\text{ mm}$).*
4. **Espessura Inferida vs. Medida — Alerta Metodológico (Jánosi et al., 2004 — Nittaku Celuloide):**
   - A partir de $D = 40\text{ mm}$, $m = 2,7\text{ g}$ e densidade tabulada do celuloide $\rho = 1,54\text{–}1,71\text{ g/cm}^3$ (média $1,625\text{ g/cm}^3 \implies V_{\text{mat}} = 1,66\text{ cm}^3 \implies D_{\text{int}} = 39,33\text{ mm}$), os autores calcularam $t \approx \mathbf{0,33\text{ mm}}$ ($0,335\text{ mm}$). Deve ser estritamente classificado como `Derived` (espessura calculada por densidade), nunca como medição direta.
5. **Momento de Inércia Físico de Casca Finita ($t \approx 0,40\text{ mm}$):**
   - Uma esfera maciça ($\frac{2}{5}mR^2$) com $m = 2,70\text{ g}$ e $R = 20,0\text{ mm}$ daria $I = 4,32 \times 10^{-7}\text{ kg}\cdot\text{m}^2$ (**erro grave de $-40\%$**, que faria a bola ganhar/perder spin rápido demais).
   - Uma casca infinitamente fina ($\frac{2}{3}mR^2$) dá $I = 7,20 \times 10^{-7}\text{ kg}\cdot\text{m}^2$.
   - Descontando a espessura finita de $t \approx 0,40\text{ mm}$ ($R_e = 20,0\text{ mm}, R_i = 19,6\text{ mm}$):
     $$I = \frac{2}{5} m \frac{R_e^5 - R_i^5}{R_e^3 - R_i^3} \approx \mathbf{7,1 \times 10^{-7}\text{ kg}\cdot\text{m}^2} \quad (\alpha \approx 0,657)$$

---

## 3.3. Comportamento Dinâmico Experimental (Impacto Normal, Flambagem, Dano, Contato Oblíquo e Voo)

### A. Mecânica de Flambagem da Casca (*Snap-Through Buckling*) e Escala de Contato
Em compressão/impacto contra placa plana (Ruan et al., 2006/2008; estudo experimental de impacto a $v_i = 3,13\text{ m/s}$ em bola genérica de $40\text{ mm}, 2,49\text{ g}$):
1. **Progressão Estrutural:** `Flexão elástica local -> formação de calota achatada -> flambagem de inversão (snap-through dimple) -> regime pós-flambagem -> colapso plástico irreversível`.
2. **Escala Experimental a $v_i = 3,13\text{ m/s}$:**
   - **Deformação máxima do centro ($\delta_{\max}$):** **$0,68\text{ mm}$** ($0,00068\text{ m}$)
   - **Força máxima de pico ($F_{\max}$):** **$\approx 40\text{ N}$**
   - **Duração do contato ($t_c$):** **$0,66\text{ ms}$** ($0,00066\text{ s}$)
   - **Rigidez efetiva secante derivada:** $k_{\text{eff}} \approx \frac{40\text{ N}}{0,00068\text{ m}} \approx \mathbf{5,9 \times 10^4\text{ N/m}} \approx \mathbf{60\,000\text{ N/m}}$.
   - **Consistência Harmônica Notável:** Com $m = 0,0027\text{ kg}$ e $k = 60\,000\text{ N/m}$, a frequência natural de contato é $\omega_n = \sqrt{k/m} \approx 4714\text{ rad/s}$, cujo meio-período é $t_c \approx \frac{\pi}{\omega_n} \approx \mathbf{0,67\text{ ms}}$, cravando exatamente os $0,66\text{ ms}$ medidos!
   - **Início de Flambagem Dinâmica e Vibrações de Casca:** A partir de $v_i \approx 5,5\text{ m/s}$, a inversão local da calota (*buckling*) excita modos vibracionais da casca que drenam energia translacional, derrubando o COR.

### B. Impacto Normal em Alta Velocidade e Limiar de Dano Permanente (Tian, Wang & Xiao, *Scientific Reports* 2024)
Disparos pneumáticos normais contra mesa oficial em três regimes de velocidade + rampa até destruição para duas bolas 40+ comerciais com emenda (**DHS D40+ 3-Star** e **Nittaku 40+ 3-Star**):

| Modelo Comercial | Regime Baixo ($v_i \to v_r \implies e_{\text{med}}$) | Regime Médio ($v_i \to v_r \implies e_{\text{med}}$) | Regime Alto ($v_i \to v_r \implies e_{\text{med}}$) | Regressão Experimental Publicada ($v_r$ e perda percentual $D_v$) | Limiar Crítico de Dano Permanente e Modo de Falha |
| :--- | :---: | :---: | :---: | :--- | :--- |
| **DHS D40+ 3-Star** | $5,06 \to 4,47\text{ m/s}$<br>(**$e = 0,883$**) | $13,23 \to 10,14\text{ m/s}$<br>(**$e = 0,766$**) | $23,86 \to 12,59\text{ m/s}$<br>(**$e = 0,528$**) | $v_r = 0,43 v_i + 2,48$<br>$D_v(\%) = 1,80 v_i + 1,54$ | **$34,53\text{ – }36,71\text{ m/s}$**<br>Amassamento/concavidade plástica para dentro (*inward groove/dent*) |
| **Nittaku 40+ 3-Star** | $6,29 \to 5,35\text{ m/s}$<br>(**$e = 0,851$**) | $13,06 \to 11,09\text{ m/s}$<br>(**$e = 0,849$**) | $21,42 \to 14,06\text{ m/s}$<br>(**$e = 0,656$**) | $v_r = 0,51 v_i + 3,09$<br>$D_v(\%) = 1,39 v_i + 3,64$ | **$27,57\text{ – }29,30\text{ m/s}$**<br>Deformação severa / fratura mais frágil (*brittle crack/rupture*) |

> [!WARNING]
> **Cuidado com Extrapolação Linear até Zero:** As regressões lineares $v_r = a v_i + b$ de Tian et al. são válidas apenas dentro da janela experimental ($5\text{ a }25\text{ m/s}$); dividi-las por $v_i$ ($e = a + b/v_i$) produziria $e > 1$ para $v_i < 4\text{ m/s}$. Por isso, no motor usa-se **interpolação por tabela (LUT) com clamp** ou a lei linear decrescente calibrada em robótica de tênis de mesa (*Nature* 2026):
> $$e_{\text{mesa}}(v_n) = \text{clamp}\big(0,98 - 0,02 |v_n|,\; 0,45,\; 0,92\big), \qquad \mu_{\text{mesa}} = 0,25$$

### C. Comparativo Direto COR, Atrito com a Mesa e Trajetória Pós-Quique: Plástico vs. Celuloide
1. **Regressões de COR Vertical e Coeficiente de Atrito na Mesa (Inaba/Ozaki et al., *PMC5304273* — Nittaku 3-Star Premium, $15\text{ a }115\text{ km/h}$ com backspin):**
   - **COR Vertical vs. $|v_{z,\text{in}}|$:**
     - **Plástico 40+:** $e_{\text{plastic}} = 1,0418 - 0,0096 |v_{z,\text{in}}|$ (mais alto que celuloide em velocidades normais moderadas, cruzando em alta velocidade).
     - **Celuloide 40:** $e_{\text{celluloid}} = 1,0020 - 0,0058 |v_{z,\text{in}}|$.
   - **Coeficiente de Atrito Efetivo Bola–Mesa vs. Velocidade do Ponto de Contato $v_{cp} = |v_h + r\omega|$ ($\text{m/s}$):**
     - **Plástico 40+:** $\mu_{\text{plastic}}(v_{cp}) = \mathbf{0,2526 + 0,0011 v_{cp}}$ (ex.: $0,253$ em $0\text{ m/s} \to 0,275$ em $20\text{ m/s}$).
     - **Celuloide 40:** $\mu_{\text{celluloid}}(v_{cp}) = \mathbf{0,1635 + 0,0017 v_{cp}}$.
     - **Implicação Física:** A bola plástica 40+ tem **atrito significativamente maior com a mesa** ($\sim 0,25\text{–}0,28$ vs. $\sim 0,16\text{–}0,20$ do celuloide), sofrendo maior perda de velocidade horizontal e maior queda de rotação ao quicar com *backspin*:
       - *Exemplo derivado no estudo (Saque com Backspin: $v_x = 21,0\text{ km/h}, v_z = -8,0\text{ km/h}, \omega = 60\text{ rps}$):*
         - **Pós-quique Celuloide:** $v_x' = 17,2\text{ km/h}, v_z' = 7,7\text{ km/h}, \omega' = 47\text{ rps}$.
         - **Pós-quique Plástico:** $v_x' = 16,3\text{ km/h}, v_z' = 7,7\text{ km/h}, \omega' = 44\text{ rps}$.
2. **Rastreamento Completo de Voo + Quique com Topspin (Lee, Ozaki & Goh — 25 Nittaku 3-Star Plástico):**
   - **Lançamento inicial:** $v_0 = 7,56\text{ m/s}$, topspin $\omega_0 = 60,67\text{ rps}$ ($\approx 381\text{ rad/s}$).
   - **Imediatamente antes de tocar a mesa (efeito do arrasto e Magnus no ar):** $v_{\text{in}} = 5,53\text{ m/s}$ ($\Delta v = -2,03\text{ m/s}$, perda de **$26,9\%$** de velocidade linear no ar!), $\omega_{\text{in}} = 57,25\text{ rps}$ ($\Delta \omega = -3,42\text{ rps}$, perda de apenas **$5,6\%$** de spin).
   - **Imediatamente após o quique na mesa (conversão de topspin em avanço linear):** $v_{\text{out}} = \mathbf{6,27\text{ m/s}}$ (ganho de $+0,74\text{ m/s}$!), $\omega_{\text{out}} = \mathbf{46,30\text{ rps}}$ (queda de $-10,95\text{ rps}$ convertidos em impulso tangencial para frente), altura máxima do arco pós-quique = **$24,9\text{ cm}$**.

### D. Contato Oblíquo com Revestimentos Elastômeros / Raquete e Golpes Reais
1. **Impacto Oblíquo em Espuma/Revestimento de Raquete (Rinaldi et al., *Applied Sciences / MDPI* 2019):**
   - Bola de $39,9\text{ mm}, t = 0,39\text{ mm}$ lançada a $v = 14\text{ m/s}$ sob ângulos de incidência $\alpha \in \{0^\circ, 30^\circ, 60^\circ\}$ e rotações iniciais $\omega \in \{0, -33, -66\text{ rps}\}$.
   - Demonstra que o contato não pode ser modelado como aderência pura (*no-slip* rígido): ocorre transição `SLIP -> STICK -> (possível SLIP reverso)` com armazenamento e devolução elástica tangencial do revestimento (restituição tangencial $e_t$), capaz de inverter completamente o sentido do spin.
2. **Tribologia de Borrachas de Raquete com Bola 40+ Plástica (IJTTS / SAS Sports Science 2015):**
   - Coeficientes de atrito tribológicos medidos:
     - **Borracha lisa / *Pimples-in (Inverted)*:** $\text{COF} = \mathbf{1,669}$
     - **Pinos curtos sem tratamento (*Raw pimples-out*):** $\text{COF} = \mathbf{0,722}$
     - **Pinos curtos (*Pimples-out / Short pips*):** $\text{COF} = \mathbf{0,547}$
     - **Pinos longos (*Long pips*):** $\text{COF} = \mathbf{0,499}$
3. **Golpes Reais de Jogadores de Elite (Tian et al., 2024 — 18 atletas National Grade 1, câmera a $4500\text{ fps}$):**
   - No golpe de *backhand backspin*, a **DHS D40+ 3-Star** produziu velocidade de saída significativamente maior ($p = 0,041$) e rotação significativamente maior ($p = 0,022$) que a **Nittaku 40+ 3-Star**, enquanto no *forehand topspin* não houve diferença estatisticamente significativa ($p > 0,05$).

### E. Aerodinâmica de Voo: Arrasto, Efeito Magnus, *Lift Crisis* e Decaimento de Spin
Medições em voo livre e túnel de vento sobre **Nittaku 3-Star Premium Celluloid** ($D = 39,8\text{ mm}, m = 2,74\text{ g}$, $3\times 10^4 < Re < 9\times 10^4$, $0 < S_p < 1$, *J-STAGE / Eur. J. Phys.* 2016):
1. **Coeficiente de Arrasto ($C_D(Re, S_p)$):**
   - Em $Re = 4\times 10^4$ ($v \approx 15\text{ m/s}$), sem spin ($S_p = 0$): **$C_D = 0,421$**; com spin alto ($S_p = 1$): **$C_D = 0,419$** (fraca dependência do spin em Reynolds moderado).
   - Em velocidades muito altas ($Re = 9\times 10^4 \implies v \approx 34\text{ m/s}$, $S_p \approx 0,48$): $C_D$ cai para **$0,354\text{–}0,358$** (redução de $0,46 \to 0,35$ ao longo de $Re \in [10^4, 9\times 10^4]$).
2. **Coeficiente de Sustentação / Magnus ($C_L(Re, S_p)$) e *Lift Crisis*:**
   - Para spins baixos e moderados ($S_p \le 0,3$): crescimento linear **$C_L \approx 0,8 S_p$** (atingindo $C_L \approx 0,24$ em $S_p = 0,3$).
   - Para spins elevados em $Re = 4\times 10^4$: satura gradualmente até **$C_L = 0,322$** em $S_p = 1,0$ (teto prático $0,33\text{–}0,34$).
   - **Fenômeno de *Lift Crisis* (Modo Simulação Avançada):** Em altíssimo Reynolds ($Re \approx 9\times 10^4, v > 28\text{ m/s}$) e faixa estreita de spin ($S_p \approx 0,5$), foi medido **$C_L = -0,005 \approx 0$** (desaparecimento abrupto da sustentação Magnus por transição assimétrica da camada limite). No motor base, fica desativado por padrão (`enable_lift_crisis = false`) para manter previsibilidade de gameplay, podendo ser ativado no nível `Simulation`.
3. **Decaimento de Spin no Ar (*Spin Decay*):**
   - Durante cada trajetória medida, a velocidade linear caiu $\sim 25\%$, mas a velocidade angular variou **menos de $2\%$**.
   - Modelado no motor com constante de tempo longa **$\tau_\omega = 12,0\text{ s}$** (ou $8,0\text{–}12,0\text{ s}$, gerando perda de $\sim 4\%$ em $0,5\text{ s}$ de voo: $\vec{\omega}(t+\Delta t) = \vec{\omega}(t) e^{-\Delta t / \tau_\omega}$).

---

## 3.4. Síntese Oficial para o Motor: Perfil `PingPongBallPhysics` + Presets de Marca

### A. Tabela Consolidada da Bola 40+ Competitiva Representativa (`PingPongBallPhysics`)

| Parâmetro do Motor | Símbolo / Campo | Valor Recomendado | Unidade (SI) | Faixa Observada / Experimental | Classificação (`EvidenceLevel`) |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **Massa** | `mass` | **$0,00270$** | $\text{kg}$ | $0,002726\text{ – }0,002754\text{ kg}$ medidos; $2,7\text{ g}$ ITTF | `BASEADO EM DADOS` (`RulebookLimit` / `MeasuredExactModel`) |
| **Raio externo** | `radius` | **$0,0200$** | $\text{m}$ | $0,0198\text{ – }0,0202\text{ m}$ ($D = 40,0\text{ mm}$) | `BASEADO EM DADOS` (`RulebookLimit` / `MeasuredExactModel`) |
| **Espessura de parede (visual/escala)** | `wall_thickness` | **$0,00040$** ($0,40\text{ mm}$) | $\text{m}$ | $0,38 \pm 0,02\text{ mm}$ (celuloide Ruan 2006); $0,39\text{ mm}$ (micro-CT) | `APROXIMAÇÃO PARA JOGO` (`MeasuredGenericBall`) |
| **Momento de Inércia** | `inertia` | **$7,1 \times 10^{-7}$** | $\text{kg}\cdot\text{m}^2$ | $7,0\text{ – }7,27 \times 10^{-7}\text{ kg}\cdot\text{m}^2$ (casca oca $\alpha \approx 0,657$) | `DERIVADO` (`Derived`) |
| **Pressão Interna** | `internal_pressure` | **`None`** | — | Casca oca não pressurizada | `BASEADO EM DADOS` |
| **Rigidez Efetiva de Contato** | `effective_stiffness` | **$60\,000$** | $\text{N/m}$ | $\approx 5,9 \times 10^4\text{ N/m}$ ($40\text{ N} / 0,68\text{ mm}$ a $3,13\text{ m/s}$) | `DERIVADO / APROX.` (`MeasuredGenericBall`) |
| **Deformação Típica (Impacto Moderado)** | `typical_deformation` | **$0,00070$** ($0,7\text{ mm}$) | $\text{m}$ | $0,5\text{ – }1,0\text{ mm}$ (cap visual em $2,0\text{ mm}$) | `BASEADO EM DADOS` |
| **Duração Típica do Contato** | `contact_duration` | **$0,00067$** ($0,67\text{ ms}$) | $\text{s}$ | $0,66\text{ ms}$ medido ($\pi\sqrt{m/k} \approx 0,67\text{ ms}$) | `BASEADO EM DADOS / DERIVADO` |
| **COR Baixa Velocidade ($\le 5\text{ m/s}$)** | `cor_low` | **$0,88\text{ – }0,92$** | adim. | $0,851\text{ – }0,925$ (aço/mesa) | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **COR Média Velocidade ($\sim 10\text{–}15\text{ m/s}$)** | `cor_medium` | **$0,77$** ($0,72\text{–}0,80$) | adim. | $0,766$ (DHS D40+) a $0,849$ (Nittaku 40+) em $13\text{ m/s}$ | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **COR Alta Velocidade ($\sim 20\text{–}25\text{ m/s}$)** | `cor_high` | **$0,60$** ($0,56\text{–}0,62$) | adim. | $0,528$ (DHS a $23,9\text{ m/s}$) a $0,656$ (Nittaku a $21,4\text{ m/s}$) | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **Razão de Amortecimento ($\zeta$)** | `damping_ratio` | **$0,034 \to 0,083 \to 0,160$** | adim. | Cresce com $v_n$ devido à flambagem local da casca | `DERIVADO` |
| **Amortecimento Viscoso Equiv. ($c$)** | `contact_damping` | **$0,85 \to 2,10 \to 4,10$** | $\text{N}\cdot\text{s/m}$ | Baixa ($<7\text{ m/s}$) $\to$ Média ($7\text{–}17$) $\to$ Alta ($>17\text{ m/s}$) | `DERIVADO` |
| **Atrito Estático Bola–Mesa** | `table_static_friction` | **$0,30$** | adim. | $0,28\text{ – }0,35$ | `APROXIMAÇÃO PARA JOGO` |
| **Atrito Cinético Bola–Mesa** | `table_kinetic_friction` | **$0,25 + 0,001 u_t$** (cap $0,30$) | adim. | $0,2526 + 0,0011 v_{cp}$ (Nittaku 40+); $0,25$ (*Nature* 2026) | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **Atrito / Grip Padrão Bola–Borracha** | `default_rubber_grip` | **$1,00$** | adim. | $0,50$ (*long pips*) a $1,67$ (*inverted*) | `APROXIMAÇÃO PARA JOGO` |
| **Coeficiente de Arrasto ($C_D$)** | `drag_lut` | **$0,42$** (LUT $0,46 \to 0,35$) | adim. | $0,421$ ($Re=4\times 10^4$) a $0,354$ ($Re=9\times 10^4$) | `BASEADO EM DADOS / APROX.` |
| **Sustentação Magnus ($C_L(S_p)$)** | `lift_lut` | **$0,8 S_p \to \text{sat } 0,33$** | adim. | $0,0\text{ – }0,33$ (medido em Nittaku 3-Star) | `BASEADO EM DADOS / APROX.` |
| **Tempo de Decaimento de Spin ($\tau_\omega$)** | `spin_decay_time` | **$12,0$** | $\text{s}$ | Perda $<2\text{ a }5\%$ em $0,5\text{ s}$ de voo | `APROXIMAÇÃO PARA JOGO` |
| **Efeito da Costura (*Seam*)** | `seam_effect_enabled` | **`false`** ($\pm 1\%$ opcional) | — | Efeito inconsistente entre marcas e invisível em gameplay | `APROXIMAÇÃO PARA JOGO` |
| **Velocidade de Início de Dano** | `damage_impact_speed` | **$32,0$** (severo $38,0$) | $\text{m/s}$ | $27,6\text{–}29,3\text{ m/s}$ (Nittaku) a $34,5\text{–}36,7\text{ m/s}$ (DHS) | `APROXIMAÇÃO BASEADA EM DADOS` |

### B. Três Presets Específicos Validados para o Motor
Para permitir diferenças reais de equipamento sem inventar parâmetros para marcas sem dados dinâmicos:
1. **Preset 1 — `DHS_D40_PLUS_3STAR` (ABS Seamed Moderna — Maior velocidade/spin de raquete e alta resistência a impacto):**
   - `mass = 0.00270`, `radius = 0.0200`, `inertia = 7.1e-7`
   - `cor_lut = [(0.0, 0.92), (5.06, 0.883), (13.23, 0.766), (23.86, 0.528), (34.5, 0.42)]`
   - `table_friction(u_t) = clamp(0.25 + 0.001 * u_t, 0.25, 0.30)`
   - `damage_speed = 34.53`, `severe_damage_speed = 36.71` (modo: *inward dent / concavidade*)
2. **Preset 2 — `NITTAKU_40_PLUS_3STAR_PREMIUM` (Plástico 40+ Seamed Japonesa — Maior retenção de COR em média velocidade, mais frágil em impacto extremo):**
   - `mass = 0.002726`, `radius = 0.0200`, `inertia = 7.27e-7`
   - `cor_lut = [(0.0, 0.92), (6.29, 0.851), (13.06, 0.849), (21.42, 0.656), (27.5, 0.52)]`
   - `table_friction(u_t) = clamp(0.2526 + 0.0011 * u_t, 0.25, 0.30)`
   - `damage_speed = 27.57`, `severe_damage_speed = 29.30` (modo: *brittle crack / fratura*)
3. **Preset 3 — `NITTAKU_CELLULOID_3STAR_LEGACY` (Celuloide 40 Clássica — Menor diâmetro, menor atrito na mesa, quique mais raso e rápido em backspin):**
   - `mass = 0.002742`, `radius = 0.0198`, `inertia = 7.17e-7`
   - `cor_vertical(v_n) = clamp(1.002 - 0.0058 * v_n_kmh, 0.50, 0.91)`
   - `table_friction(u_t) = clamp(0.1635 + 0.0017 * u_t, 0.16, 0.22)`
   - `drag_lut` e `lift_lut` idênticos à referência experimental de túnel/voo.

---

## 3.5. Equações, Curvas, LUTs e Funções do Motor (Tênis de Mesa / Ping-Pong)

### A. LUTs e Funções de Restituição, Atrito, Aerodinâmica e Dano em Rust

```rust
/// Curva de Restituição Normal Representativa COR(v_n) para Bola 40+ Competitiva
pub const PING_PONG_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.92),
    (2.0,  0.91),
    (5.0,  0.88),
    (10.0, 0.80),
    (15.0, 0.72),
    (20.0, 0.62),
    (25.0, 0.56),
    (30.0, 0.50),
];

/// Curva de Arrasto Aerodinâmico CD(Re) — Redução suave com número de Reynolds
pub const PING_PONG_DRAG_RE_LUT: &[(f64, f64)] = &[
    (10_000.0, 0.46),
    (20_000.0, 0.45),
    (40_000.0, 0.42),
    (60_000.0, 0.39),
    (90_000.0, 0.35),
];

/// Número de Reynolds para bola de 40 mm no ar padrão (ρ = 1.20 kg/m³, μ = 1.81e-5 Pa·s)
pub fn ping_pong_reynolds(v_air: f64, diameter: f64, air_density: f64) -> f64 {
    (air_density * v_air * diameter) / 1.81e-5
}

/// Coeficiente de Sustentação Magnus CL(S_p, Re) com suporte opcional a Lift Crisis
pub fn ping_pong_lift_coeff(spin_param: f64, reynolds: f64, enable_lift_crisis: bool) -> f64 {
    if spin_param <= 0.0 {
        return 0.0;
    }
    // Modo Simulation opcional: Lift Crisis em Re > 70_000 e 0.4 < S_p < 0.6
    if enable_lift_crisis && reynolds > 70_000.0 && (0.40..=0.60).contains(&spin_param) {
        let crisis_depth = 1.0 - ((spin_param - 0.50).abs() / 0.10);
        return (0.28 * (1.0 - 0.95 * crisis_depth)).max(0.0);
    }
    if spin_param <= 0.30 {
        0.80 * spin_param
    } else if spin_param <= 0.80 {
        let t = (spin_param - 0.30) / 0.50;
        0.24 + t * (0.32 - 0.24)
    } else {
        0.33
    }
}

/// Atrito cinético bola-mesa dependente da velocidade de deslizamento u_t (m/s)
pub fn ping_pong_table_friction(slip_speed: f64) -> f64 {
    (0.25 + 0.001 * slip_speed.abs()).clamp(0.25, 0.30)
}
```

### B. Resolução de Colisão Oblíqua com Mesa vs. Raquete / Superfícies Aderentes (`solveTangentialImpulse`)
1. **Velocidade de Deslizamento no Ponto de Contato ($\vec{r} = -R\hat{n}$):**
   $$\vec{v}_{\text{ball},c} = \vec{v} + \vec{\omega} \times \vec{r}, \qquad \vec{v}_{\text{rel}} = \vec{v}_{\text{ball},c} - \vec{v}_{\text{surface},c}, \qquad \vec{u}_t = \vec{v}_{\text{rel}} - (\vec{v}_{\text{rel}} \cdot \hat{n})\hat{n}$$
2. **Massa Tangencial Efetiva da Casca Fina:**
   $$m_{\text{eff},t} = \frac{1}{\frac{1}{m} + \frac{R^2}{I}} \approx 0,401 \, m \quad (\text{para } I = 7,1\times 10^{-7}\text{ kg}\cdot\text{m}^2)$$
3. **Impulso Tangencial Necessário com Restituição Tangencial ($e_t$):**
   - Para a mesa e pisos rígidos, $e_t = 0$. Para borrachas de raquete ou rodas elastômeras aderentes, $e_t \in [-0,20,\; +0,35]$:
     $$\vec{u}_{t,\text{target}} = -e_t \vec{u}_t \implies \vec{J}_t^* = -m_{\text{eff},t} (1 + e_t) \vec{u}_t$$
   - **Teste de Limite Estático / Grip ($\mu_s$):**
     - Se $|\vec{J}_t^*| \le \mu_s |J_n|$ (**Regime `STICK` / Aderência Total**):
       $$\vec{J}_t = \vec{J}_t^*$$
     - Caso contrário (**Regime `SLIP` / Deslizamento**):
       $$\vec{J}_t = -\mu_k(|u_t|) \, |J_n| \, \frac{\vec{u}_t}{|\vec{u}_t|}$$
4. **Atualização de Velocidade Linear e Spin ($\Delta\vec{v}, \Delta\vec{\omega}$):**
   $$\vec{v}' = \vec{v} + \frac{J_n \hat{n} + \vec{J}_t}{m}, \qquad \vec{\omega}' = \vec{\omega} + I^{-1} (\vec{r} \times \vec{J}_t)$$

### C. Sistema de Amassamento, Ovalização e Dano Permanente (`applyDamage`)
Quando $|v_n| > v_{\text{damage}}$:
$$\Delta d = \text{clamp}\left(\frac{|v_n| - v_{\text{damage}}}{v_{\text{severe}} - v_{\text{damage}}},\; 0,0,\; 1,0\right), \qquad \text{damage} = \text{clamp}(\text{damage} + \Delta d,\; 0,0,\; 1,0)$$
O estado `damage` ($0 \dots 1$) modifica continuamente a bola no sandbox:
- **Queda permanente do COR:** $e_{\text{eff}} = e_{\text{base}}(v_n) \cdot \text{lerp}(1,0,\; 0,70,\; \text{damage})$.
- **Aumento do arrasto por perda de esfericidade:** $C_{D,\text{eff}} = C_D(Re) \cdot \text{lerp}(1,0,\; 1,15,\; \text{damage})$.
- **Desvio direcional no quique (`ovalization`):** $\hat{n}_{\text{eff}} = \text{normalize}(\hat{n} + 0,02 \cdot \text{damage} \cdot \hat{\xi}_{\text{local}})$, onde $\hat{\xi}_{\text{local}}$ é fixo na orientação do amassado no corpo da bola.

### D. Matriz de Superfícies e Revestimentos de Raquete para Ping-Pong (`SurfaceMaterial` & `RacketRubber`)

| Superfície / Revestimento | $\mu_s$ (`staticFriction` / `grip`) | $\mu_k$ (`kineticFriction`) | `restitutionMultiplier` | Restituição Tangencial $e_t$ | Aplicação no Motor |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Mesa Oficial de Tênis de Mesa** | **$0,30$** | **$0,25 + 0,001 u_t$** | **$1,00$** | **$0,00$** | Padrão calibrado (Inaba et al. + *Nature* 2026) |
| **Borracha Raquete — *Inverted* Ofensiva** | **$1,20$** | **$1,00$** | **$0,92$** ($e_n \approx 0,82$) | **$+0,25$** ($0,15\text{–}0,35$) | Agarra a bola e devolve deformação tangencial em *loops* |
| **Borracha Raquete — *Inverted* Controle** | **$1,00$** | **$0,85$** | **$0,88$** ($e_n \approx 0,78$) | **$+0,18$** | Menor velocidade normal, alta estabilidade de spin |
| **Borracha Raquete — *Short Pips* (Pinos Curtos)** | **$0,75$** | **$0,65$** | **$0,95$** ($e_n \approx 0,85$) | **$+0,10$** ($0,05\text{–}0,15$) | Batida seca e rápida, menor sensibilidade ao spin adversário |
| **Borracha Raquete — *Long Pips* (Pinos Longos)** | **$0,50$** | **$0,45$** | **$0,82$** ($e_n \approx 0,72\text{–}0,75$) | **$-0,15\text{ a }-0,20$** | Flambagem dos pinos devolve spin invertido/passivo |
| **Madeira Crua (*Blade* / Piso)** | **$0,35$** | **$0,30$** | **$0,90$** | **$0,00$** | Quique em madeira ou borda da raquete |
| **Metal / Aço** | **$0,25$** | **$0,20$** | **$0,95$** | **$0,00$** | Ensaio laboratorial ITTF T3 / estruturas metálicas |
| **Concreto** | **$0,45$** | **$0,38$** | **$0,85$** | **$0,00$** | Piso rígido rugoso |
| **Gelo** | **$0,04$** | **$0,02$** | **$0,95$** | **$0,00$** | Quase zero conversão spin $\leftrightarrow$ translação |
| **Tecido / Rede (*Net*)** | **$0,70$** | **$0,60$** | **$0,30$** | **$0,00$** | Forte amortecimento no toque de rede (*net cord*) |

---
