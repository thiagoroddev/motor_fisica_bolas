
# Bola de Futebol de Campo (`Futebol de campo` — Tamanho 5)

## 1.1. Fontes Normativas vs. Certificação vs. Construção Real

### A. Regras Oficiais (IFAB — *Laws of the Game 2026/27*, Law 2)
Define apenas os limites legais mínimos para uma bola entrar em campo (não define materiais, painéis, camadas nem MOI):
- **Formato:** Esférico.
- **Circunferência:** $68,0\text{ a }70,0\text{ cm}$ (Raio médio $\approx 0,1082\text{ a }0,1114\text{ m}$).
- **Massa inicial:** $410\text{ a }450\text{ g}$.
- **Pressão:** $0,6\text{ a }1,1\text{ atm}$ ($600\text{ a }1100\text{ g/cm}^2 \approx 0,61\text{ a }1,11\text{ bar}$ manométricos) ao nível do mar.

### B. Certificação de Desempenho (FIFA Quality Programme — *Testing Manual 2026*, 13/03/2026)
Três níveis de certificação: *FIFA Basic*, *FIFA Quality* e **FIFA Quality Pro**. Para o nível topo de linha (**FIFA Quality Pro**, Tamanho 5):

| Parâmetro de Ensaio | Requisito FIFA Quality Pro (2026) | Classificação |
| :--- | :--- | :--- |
| **Circunferência** | $68,5\text{ – }69,5\text{ cm}$ | `CERTIFICATION_STANDARD` |
| **Massa** | $420\text{ – }445\text{ g}$ | `CERTIFICATION_STANDARD` |
| **Esfericidade** | Máx. $1,5\%$ | `CERTIFICATION_STANDARD` |
| **Quique (Rebound) a $20\ ^\circ\text{C}$** | $135\text{ – }155\text{ cm}$ (queda de $2,0\text{ m}$ sobre placa de aço) | `CERTIFICATION_STANDARD` |
| **Quique (Rebound) a $5\ ^\circ\text{C}$** | $\ge 125\text{ cm}$ | `CERTIFICATION_STANDARD` |
| **Absorção de Água** | $\le 10\%$ de ganho de massa | `CERTIFICATION_STANDARD` |
| **Perda de Pressão** | $\le 15\%$ após intervalo padrão | `CERTIFICATION_STANDARD` |
| **Fadiga (Alteração de Circunferência)** | $\le 1,5\text{ cm}$ | `CERTIFICATION_STANDARD` |
| **Fadiga (Variação de Pressão Residual)** | Limite de $0,1\text{ bar}$ | `CERTIFICATION_STANDARD` |

---

## 1.2. Catálogo de Amostras Reais Identificadas (Estática e Estrutura)

Cruzamento rigoroso das melhores amostras comerciais identificadas por fabricante, modelo e ano nos estudos primários:

### A. Comparativo de Massa, Momento de Inércia (MOI) e Anisotropia (England et al., 2025)
Medições diretas em exemplares comerciais das bolas oficiais da Copa 2022 (**adidas Al Rihla Pro**, 20 painéis termocolados Speedshell PU + núcleo CTR-Core) e da Euro 2020 (**adidas Uniforia Pro**, painéis de espuma laminada termocolados, carcaça de poliéster impregnada com látex, câmara de borracha com contrapeso):

| Propriedade Medida | Al Rihla Pro ($0,6\text{ bar}$) | Al Rihla Pro ($1,0\text{ bar}$) | Uniforia Pro ($0,6\text{ bar}$) | Uniforia Pro ($1,0\text{ bar}$) |
| :--- | :---: | :---: | :---: | :---: |
| **Massa ($m$)** | $0,431\text{ kg}$ | $0,433\text{ kg}$ | $0,435\text{ kg}$ | $0,437\text{ kg}$ |
| **Diâmetro — Eixo da Válvula** | $216,0\text{ mm}$ | $216,4\text{ mm}$ | $217,0\text{ mm}$ | $217,6\text{ mm}$ |
| **Diâmetro — Eixo Independente/Ortogonal** | $218,2\text{ mm}$ | $218,3\text{ mm}$ | $216,7\text{ mm}$ | $217,5\text{ mm}$ |
| **MOI — Eixo da Válvula ($I_{\text{valve}}$)** | $31,57\text{ kg}\cdot\text{cm}^2$ ($0,003157\text{ kg}\cdot\text{m}^2$) | $31,74\text{ kg}\cdot\text{cm}^2$ ($0,003174\text{ kg}\cdot\text{m}^2$) | $32,04\text{ kg}\cdot\text{cm}^2$ ($0,003204\text{ kg}\cdot\text{m}^2$) | $32,34\text{ kg}\cdot\text{cm}^2$ ($0,003234\text{ kg}\cdot\text{m}^2$) |
| **MOI — Eixo Ortogonal ($I_{\text{ortho}}$)** | $32,53\text{ kg}\cdot\text{cm}^2$ ($0,003253\text{ kg}\cdot\text{m}^2$) | $32,80\text{ kg}\cdot\text{cm}^2$ ($0,003280\text{ kg}\cdot\text{m}^2$) | $32,87\text{ kg}\cdot\text{cm}^2$ ($0,003287\text{ kg}\cdot\text{m}^2$) | $33,18\text{ kg}\cdot\text{cm}^2$ ($0,003318\text{ kg}\cdot\text{m}^2$) |
| **Rigidez Quase-Estática — Válvula** | $29,9 \pm 0,22\text{ N/mm}$ | $38,3 \pm 0,03\text{ N/mm}$ | $28,8 \pm 0,49\text{ N/mm}$ | $38,9 \pm 0,49\text{ N/mm}$ |
| **Rigidez Quase-Estática — Ortogonal** | $28,0 \pm 0,54\text{ N/mm}$ | $36,3 \pm 0,52\text{ N/mm}$ | $27,0 \pm 0,29\text{ N/mm}$ | $37,3 \pm 0,11\text{ N/mm}$ |
| **COR — Impacto sobre a Válvula** | $0,776$ | $0,811$ | $0,781$ | $0,818$ |
| **COR — Lado Oposto à Válvula** | $0,794$ | $0,823$ | $0,800$ | $0,825$ |
| **COR — Eixo Independente** | $0,783$ | $0,818$ | $0,791$ | $0,818$ |

> [!NOTE]
> **Implicação para o Motor (Inércia):** Uma casca esférica matemática fina ($\frac{2}{3}mR^2$) com $m=0,432\text{ kg}$ e $R=0,1095\text{ m}$ teria $I \approx 0,00345\text{ kg}\cdot\text{m}^2$, enquanto uma esfera maciça ($\frac{2}{5}mR^2$) teria $I \approx 0,00207\text{ kg}\cdot\text{m}^2$. O valor real medido ($0,003157\text{ a }0,003318\text{ kg}\cdot\text{m}^2$, centro em **$0,00324\text{ kg}\cdot\text{m}^2$**, fator adimensional $\alpha = \frac{I}{mR^2} \approx 0,625$) reflete a espessura finita da parede ($5,2\text{ mm}$), câmara interna, válvula e contrapeso.

### B. Decomposição Radial de Camadas e Espessuras Totais
1. **Decomposição por Camada — adidas Telstar 18 (Sharma, WSU 2024):**
   - Amostra Tamanho 5, 6 painéis termocolados (*bonded*), massa da amostra $420,7\text{ g}$ (densidade equivalente homogeneizada no modelo FE: $549,70\text{ kg/m}^3$ — classificada como `NUMERICAL_MODEL_PARAMETER`):
     - **Câmara (*Bladder*):** $0,835\text{ mm}$
     - **Tecido interno (*Inner textile*):** $0,515\text{ mm}$
     - **Espuma (*Foam*):** $2,881\text{ mm}$
     - **Tecido externo (*Outer textile*):** $0,296\text{ mm}$
     - **Casca/Revestimento externo (*Outer skin*):** $0,830\text{ mm}$
     - **Soma derivada da parede:** $\approx 5,357\text{ mm}$.
2. **Espessura Total Medida por Microscopia Óptica (Phillips et al., *Sports Engineering* 2025):**
   Medição direta da casca completa incluindo a câmara em diferentes arquiteturas construtivas:
   - **adidas Al Rihla Pro** (termocolada / *thermally bonded*): **$5,21\text{ mm}$**
   - **Nike Flight** (soldada por fusão / *fuse welded*): **$4,62\text{ mm}$**
   - **Mitre Delta Max** (costurada à máquina / *machine stitched*): **$6,38\text{ mm}$**
   - **John Woodbridge leather** (couro costurada): **$3,95\text{ mm}$**
   - **Derbystar Brilliant APS** (costurada à mão / *hand stitched*): **$3,87\text{ mm}$**
   - **Mitre Permawhite Max** (costurada à mão): **$3,55\text{ mm}$**
   - **Mitre Mouldmaster** (moldada / *moulded*): **$1,93\text{ mm}$**
3. **Fichas Comerciais Detalhadas:**
   - **Joma Gioco II (Ref. 400646, FIFA Quality Pro, Catálogo 2021):** 12 painéis híbridos, $420\text{–}445\text{ g}$, $68,5\text{–}69,5\text{ cm}$, pressão recomendada $0,9\text{–}1,1\text{ bar}$; cobertura PU microfibra japonês de **$1,2\text{ mm}$** + espuma EPDM de **$5,0\text{ mm}$** + tecido tratado 100% PES + câmara de butil reforçada com válvula Air-Lock (composição declarada: 20% PU, 40% PU foam, 20% EPDM foam, 20% PES).
   - **Macron VERTEX (2026/27 Swiss Football League Official Match Ball):** FIFA Quality Pro, 16 painéis termocolados, Japanese Microfiber PU 3D microtexturizado, $420\text{–}445\text{ g}$, $68,5\text{–}69,5\text{ cm}$, pressão recomendada $0,8\text{–}1,0\text{ bar}$.

### C. Série Histórica de Geometria Superficial e Costuras (Goff et al., 2026)
Caracterização geométrica comparativa sob a mesma metodologia para as cinco bolas oficiais das Copas do Mundo (2010–2026):

| Modelo Oficial (Copa) | Ano | Massa da Amostra | Nº de Painéis | Comprimento Total de Juntas ($L_s$) | Largura Média ($w_s$) | Profundidade Média ($d_s$) | Notas Superficiais Adicionais |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **adidas Trionda** | 2026 | $431\text{ g}$ | $4$ | $2,50\text{ m}$ | $5,1\text{ mm}$ | $1,3\text{ mm}$ | +3 famílias de sulcos ($9,04\times 1,29$, $6,08\times 0,85$, $3,26\times 0,48\text{ mm}$); IMU $500\text{ Hz}$ na versão conectada |
| **adidas Al Rihla Pro** | 2022 | $428\text{ g}$ | $20$ | $3,52\text{ m}$ | $5,8\text{ mm}$ | $1,6\text{ mm}$ | Revestimento Speedshell PU com micro e macrotextura |
| **adidas Telstar 18** | 2018 | $430\text{ g}$ | $6$ | $4,32\text{ m}$ | $3,3\text{ mm}$ | $1,1\text{ mm}$ | Maior comprimento total de juntas, porém mais estreitas |
| **adidas Brazuca** | 2014 | $430\text{ g}$ | $6$ | $3,32\text{ m}$ | $4,0\text{ mm}$ | $1,4\text{ mm}$ | Alta estabilidade aerodinâmica |
| **adidas Jabulani** | 2010 | $438\text{ g}$ | $8$ | $1,98\text{ m}$ | $2,2\text{ mm}$ | $0,5\text{ mm}$ | Juntas rasas e curtas $\to$ baixa rugosidade efetiva $\to$ crise de arrasto tardia |

### D. Efeito de Absorção de Água (`waterMass`) e Parâmetros Constitutivos / FE de Referência
1. **Experimentos de Imersão/Molhamento (Shewchenko et al.):**
   - **Adidas Fevernova Tri-Lance:** Seca $0,444\text{ kg} \to$ Molhada $0,458\text{ kg}$ (**$+3,15\%$** de massa).
   - **Bolas históricas/couro:** Adidas Santiago ($0,445 \to 0,463\text{ kg}$), Adidas World Cup 1974 ($0,439 \to 0,534\text{ kg}$), Mitre White ($0,428 \to 0,603\text{ kg}$, $+40,9\%$).
   - **Suporte no Motor:** Variável opcional `water_mass_kg` somada à massa seca em ambientes chuvosos/campos alagados.
2. **Parâmetros Constitutivos Hiperelásticos e Viscoelásticos (Classificados como `AJUSTE EXPERIMENTAL` / `NUMERICAL_MODEL_PARAMETER`):**
   - **Adidas Fevernova — Tração Uniaxial e Ajuste Polinomial Reduzido (Price 2005 / Taha & Hassan):**
     - *Câmara interna (4ª ordem, $\rho = 1175\text{ kg/m}^3$):* $C_{10} = 1,330\times 10^5$, $C_{20} = 1,727\times 10^5$, $C_{30} = -2,643\times 10^5$, $C_{40} = 1,422\times 10^5$, $D_1 = 3,822\times 10^{-7}$.
     - *Painel externo (5ª ordem, $\rho = 900\text{ kg/m}^3$):* $C_{10} = 1,229\times 10^7$, $C_{20} = -2,443\times 10^7$, $C_{30} = 8,536\times 10^7$, $C_{40} = -1,270\times 10^8$, $C_{50} = 7,149\times 10^7$, $D_1 = 3,756\times 10^{-8}$; amortecimento proporcional à rigidez $\beta = 0,0003$ (calibrado).
   - **Casca Homogeneizada Viscoelástica — Telstar 18 FE (Sharma, WSU 2024):** $\rho = 549,70\text{ kg/m}^3$, módulo volumétrico $K = 7,244\times 10^9\text{ Pa}$, cisalhamento $G_\infty = 9,76\times 10^6\text{ Pa}$, $G_0 = 3,13\times 10^9\text{ Pa}$, $\beta = 1,12\times 10^6$. *(Importante: não usar como densidade física real das camadas individuais).*
   - **Composição Comercial Declarada — Trionda Pro (`JD8021_720`, 2025/2026):** Cobertura 100% PU; interior 67% poliéster reciclado + 33% viscose; espuma 50% EVA + 50% EPDM; câmara de butil *high-grade*.

---

## 1.3. Comportamento Dinâmico Experimental (Impacto, Contato Oblíquo, Atrito e Voo)

### A. Rigidez × Pressão Interna
1. **Al Rihla Pro e Uniforia Pro (England et al., 2025):** Compressão quase-estática entre placas circulares de $150\text{ mm}$ até $\delta = 50\text{ mm}$ a $5\text{ mm/s}$ (Instron 5569, célula de $10\text{ kN}$). Aumentar a pressão de $0,6\text{ bar}$ para $1,0\text{ bar}$ eleva a rigidez em **$+28\%\text{ a }+38\%$** (média de $33\%$ entre modelos, enquanto a diferença entre modelos na mesma pressão é de apenas $\sim 3\%$).
2. **Adidas Fevernova Tri-Lance (Shewchenko et al., $m=0,444\text{ kg}, R=110\text{ mm}$):**
   - $0,4\text{ bar} \to 17,7\text{ kN/m}$ ($17,7\text{ N/mm}$)
   - $0,6\text{ bar} \to 31,1\text{ kN/m}$ ($31,1\text{ N/mm}$)
   - $0,8\text{ bar} \to 33,6\text{ kN/m}$ ($33,6\text{ N/mm}$)
   - $1,1\text{ bar} \to 39,1\text{ kN/m}$ ($39,1\text{ N/mm}$)
   - Demonstra forte queda não-linear abaixo de $0,6\text{ bar}$ e comportamento quase linear na faixa regulamentar ($0,6\text{–}1,1\text{ bar}$).

### B. Impacto Normal Dinâmico em Alta Velocidade
1. **Nike PL Strike a $0,9\text{ bar}$ (Taha & Hassan):** Disparos contra parede rígida a **$11, 13, 15\text{ e }20\text{ m/s}$** filmados a $1500\text{ fps}$ (com descanso térmico de $10\text{ min}$ entre impactos). Demonstra queda monotônica do COR com a velocidade de impacto, redução leve do tempo de contato ($t_c \approx 8\text{–}10\text{ ms}$) e crescimento da deformação longitudinal ($\delta_{\max}$).
2. **12 Bolas FIFA Quality Pro Anônimas a $0,80 \pm 0,01\text{ bar}$ (Mills, Billingham & Goodwill, 2026):** 300 impactos por velocidade a **$5,93 \pm 0,06\text{ m/s}$** e **$19,2 \pm 0,4\text{ m/s}$** em plataforma piezoelétrica + câmera de alta velocidade. Comprova que a rigidez dinâmica e a perda de energia por histerese explicam até **96%** das diferenças de desempenho dinâmico entre bolas.
3. **Impulso de Chute Robotizado a $15, 20, 25\text{ e }30\text{ m/s}$ (Koizumi et al., 2014):**
   - A $25\text{ m/s}$: **Jabulani** = $12,11\text{ N}\cdot\text{s}$ (maior impulso e maior pico de força em todas as velocidades devido à carcaça mais rígida) > **Pelias** = $11,89\text{ N}\cdot\text{s}$ > **Teamgeist 2** = $11,87\text{ N}\cdot\text{s}$ > **Cafusa** = $11,84\text{ N}\cdot\text{s}$.
4. **Impacto de Cabeceio — Al Rihla / Uniforia ($17\text{ m/s}$, $5400\text{ fps}$, England et al. 2025) e Telstar 18 / Réplica Challenge 1966 ($10\text{ psi} \approx 0,69\text{ bar}$, $7\text{–}22\text{ m/s}$, 2023):** Ensaios contra forma de cabeça Hybrid III para validação de transferência de momento em colisões bola–agente.

### C. Impacto Oblíquo, Forças Tangenciais e Inversão de Spin (Rezaei et al., 2011)
Bola tamanho 5 a $P = 1,0\text{ bar}$ lançada contra superfície de concreto rígido coberta por manta de borracha SBR de $7\text{ mm}$ ($\mu_k = 0,78$ medido; alteração no COR vertical $< 2\%$):

| Condição Experimental | Entrada ($v_i, \theta_i, \omega_i$) | Saída Medida ($v_r, \theta_r, \omega_r$) | Forças e Duração ($F_{n,\max}, F_{t,\max}, t_c$) | Fenômeno Físico Crítico |
| :--- | :--- | :--- | :--- | :--- |
| **Caso Topspin** | $v_i = 19,05\text{ m/s}$<br>$\theta_i = 29,60^\circ$<br>$\omega_i = -59,66\text{ rad/s}$ | $v_r = 14,94\text{ m/s}$<br>$\theta_r = 33,60^\circ$<br>$\omega_r = -100,48\text{ rad/s}$ | $F_{n,\max} \approx 1500\text{ N}$ (em $t \approx 4\text{ ms}$)<br>$F_{t,\max} \approx 1000\text{ N}$<br>$t_c \approx 8,5\text{ ms}$ | **Amplificação do Topspin** ($|\omega_r| > |\omega_i|$). Força tangencial inverte de sinal durante o contato. |
| **Caso Backspin** | $v_i = 18,08\text{ m/s}$<br>$\theta_i = 22,90^\circ$<br>$\omega_i = +58,40\text{ rad/s}$ | $v_r = 9,22 \pm 0,47\text{ m/s}$<br>$\theta_r = 46,50^\circ \pm 0,78^\circ$<br>$\omega_r = -77,78\text{ rad/s}$ | $F_{n,\max} \approx 1150\text{ N}$ (em $t \approx 4,2\text{ ms}$)<br>$F_{t,\max} \approx 1000\text{ N}$<br>$t_c \approx 8,0\text{ ms}$ | **Reversão completa de Backspin para Topspin** (+58,4 para -77,8 rad/s) com forte freio horizontal e subida do ângulo de saída. |
| **Deformação Oblíqua ($\theta \approx 25^\circ$)** | $v_i = 19,44\text{ m/s}$ e $25,0\text{ m/s}$ | — | $\delta_{\max} \approx 25\text{ mm}$ ($19,44\text{ m/s}$)<br>$\delta_{\max} \approx 30\text{ mm}$ ($25,0\text{ m/s}$) | Deformação dinâmica de $2,5\text{ a }3,0\text{ cm}$ em impacto oblíquo rápido. |
| **Varredura de Atrito ($\mu = 0,10 \to 0,90$)** | $v_i = 18,08\text{ m/s}, \theta_i = 22,9^\circ, \omega_i = 0$ | De $\mu=0,10 \to 0,60$:<br>$v_{rx}: 15,89 \to 10,53\text{ m/s}$<br>$\theta_r: 24^\circ \to 36^\circ$<br>$\omega_r: 18 \to 100\text{ rad/s}$ | Acima de $\mu \approx 0,60$: transição não-monotônica (`SLIDING -> GRIP -> OVERSPIN -> REVERSE SLIP`) | Mais atrito na superfície **não** significa monotonicamente mais spin após $\mu \approx 0,60$, devido à recuperação elástica tangencial da casca. |

### D. Tribologia (Atrito Superficial e Rolamento em Gramado)
1. **Coeficiente de Atrito (COF) Bola–Couro (Tan et al., MDPI 2020, $F_n = 63,6\text{ N}, v_{\text{slip}} = 15\text{ mm/s}$, 15 repetições):**
   - **Nike Ordem 3:** $0,63 \pm 0,02$
   - **adidas Jabulani:** $0,62 \pm 0,05$
   - **adidas Brazuca:** $0,45 \pm 0,01$
   - **adidas Fracas:** $0,41 \pm 0,01$
   - **adidas Kopanya:** $0,39 \pm 0,01$
   - **adidas Finale 15:** $0,39 \pm 0,06$
   - **adidas Teamgeist:** $0,38 \pm 0,01$
   - **Nike React:** $0,37 \pm 0,01$
   - *(Deve ser armazenado como par `ball <-> leather`, útil para chuteira/luva, e não como atrito universal no gramado).*
2. **Rolamento em Gramado (FIFA Turf Testing Manual / ASTM):**
   - Rampa oficial FIFA solta a bola com centro a $1000 \pm 5\text{ mm}$ de altura; distância de parada exigida para *FIFA Quality Pro Turf*: **$4\text{ a }8\text{ m}$**.
   - Desaceleração efetiva de rolamento observada em gramados: **$a_{\text{roll}} \approx 0,45\text{ a }1,5\text{ m/s}^2$** (valor central representativo para gramado seco: **$0,65\text{ m/s}^2 \iff C_{rr} \approx 0,065$**).

### E. Aerodinâmica Experimental: Crise de Arrasto, Desgaste, Magnus e Knuckleball
1. **Crise de Arrasto das 5 Bolas de Copa no Mesmo Túnel de Vento (Goff et al., 2026 — $7 \le v \le 35\text{ m/s}$, $1000\text{ Hz}$ por $1\text{ s}$, sem spin, 2 orientações A e B):**

| Bola (Ano) | Orientação A: $v_c$ ($Re_c$) $\to C_{D,\text{crit}}$ | Orientação B: $v_c$ ($Re_c$) $\to C_{D,\text{crit}}$ | Comportamento em Voo |
| :--- | :--- | :--- | :--- |
| **Trionda (2026)** | $11,9\text{ m/s}$ ($1,79\times 10^5$) $\to \mathbf{0,169}$ | $11,9\text{ m/s}$ ($1,79\times 10^5$) $\to \mathbf{0,172}$ | Crise mais precoce de todas; isotropia excelente entre A e B; a $30\text{ m/s}$, $C_D \approx 0,23$ (vs. $0,20$ Al Rihla, $0,18$ Telstar, $0,19$ Brazuca); PSD ($200\text{ Hz}$ por $5\text{ s}$) mostra espectro de esteira mais amplo. |
| **Al Rihla (2022)** | $15,8\text{ m/s}$ ($2,38\times 10^5$) $\to \mathbf{0,166}$ | $13,9\text{ m/s}$ ($2,07\times 10^5$) $\to \mathbf{0,170}$ | Excelente alcance em chute forte; baixa força lateral em alta velocidade, mas permite *knuckle* perto da transição. |
| **Brazuca (2014)** | $15,8\text{ m/s}$ ($2,37\times 10^5$) $\to \mathbf{0,156}$ | $15,0\text{ m/s}$ ($2,23\times 10^5$) $\to \mathbf{0,148}$ | Muito estável e consistente. |
| **Telstar 18 (2018)** | $16,8\text{ m/s}$ ($2,49\times 10^5$) $\to \mathbf{0,166}$ | $17,9\text{ m/s}$ ($2,69\times 10^5$) $\to \mathbf{0,157}$ | Transição ligeiramente mais alta apesar dos $4,32\text{ m}$ de costuras. |
| **Jabulani (2010)** | $21,9\text{ m/s}$ ($3,30\times 10^5$) $\to \mathbf{0,107}$ | $26,9\text{ m/s}$ ($4,00\times 10^5$) $\to \mathbf{0,124}$ | **Caso extremo:** crise ocorre bem no meio da velocidade de um chute forte ($22\text{–}27\text{ m/s}$) e varia $5\text{ m/s}$ conforme a orientação! |

   - **Bolas Históricas (Asai et al., 2007; Asai & Seo):** Fevernova ($Re_c \approx 2,2\times 10^5$), Roteiro ($Re_c \approx 2,2\times 10^5, C_D \approx 0,12$), Tango 12 ($Re_c \approx 2,4\times 10^5, C_D \approx 0,15$), Teamgeist II ($Re_c \approx 2,8\times 10^5, C_D \approx 0,13$), Teamgeist ($Re_c \approx 3,1\times 10^5$). Valores clássicos genéricos: subcrítico $C_D \approx 0,43 \to$ supercrítico $C_D \approx 0,15$.
   - **Efeito do Desgaste Aerodinâmico — Telstar 18 Nova vs. 1000 Chutes a $30\text{ m/s}$ (MDPI 2021):**
     - Nova: $Re_c \approx 2,5\times 10^5$ ($C_D \approx 0,15$) $\to$ Após 1000 chutes: $Re_c \approx 2,2\times 10^5$ ($C_D \approx 0,14$).
     - Aumento do arrasto em alta velocidade: a $23\text{ m/s}$ ($Re = 3,5\times 10^5$), $C_D$ sobe de $0,20 \to 0,22$; a $33\text{ m/s}$ ($Re = 5,0\times 10^5$), $C_D$ sobe de $0,18 \to 0,21$.
     - Aumento da instabilidade lateral a $20\text{ m/s}$: desvio-padrão das forças laterais/sustentação sobe de $\text{SD}_{\text{side}} = 0,37\text{ N}, \text{SD}_{\text{lift}} = 0,46\text{ N}$ (nova) para $\text{SD}_{\text{side}} = 0,42\text{ N}, \text{SD}_{\text{lift}} = 0,53\text{ N}$ (usada).
2. **Efeito Magnus e Saturação ($C_L(Re, S_p)$):**
   - Governado pelo *Spin Parameter* $S_p = \frac{R|\omega|}{v_{\text{air}}}$.
   - Cresce com $S_p$ e satura perto de $C_{L,\max} \approx 0,34\text{–}0,35$ para $S_p \to 1$ (Goff & Carré, 2010; Kray et al., 2014).
   - **Nota sobre Magnus Negativo (Hong et al., 2014):** Observado experimentalmente em faixa estreita de transição ($Re \approx 2,0\text{–}2,2\times 10^5$, $S_p \approx 0,13\text{–}0,14$) com $C_L \approx -0,005\text{ a }-0,007$ (efeito muito sutil no futebol de campo, opcional no motor).
3. **Supressão do Knuckleball pelo Spin e Forças Laterais ($C_S, C_K$):**
   - Abaixo de $S_p \approx 0,05$ (e desaparecendo até $S_p \approx 0,10$, equivalente a $\sim 2\text{ Hz} = 120\text{ rpm}$ a $30\text{ m/s}$), o desprendimento assimétrico da camada limite gera oscilações laterais e verticais com amplitude $C_S \approx 0,10\text{–}0,15$ e frequência característica $f \approx 0,77\text{ Hz}$ (período $\sim 1,3\text{ s}$, janela de $0,6\text{–}1,1\text{ Hz}$), capaz de alterar o alcance/desvio lateral em **10% a 20%** em lançamentos a $15\text{–}35\text{ m/s}$ ($\theta_0 = 25^\circ$).
4. **Decaimento de Spin no Ar (*Spin Decay*):**
   - Medições de voo real mostram perda translacional rápida ($18,8 \to 14,7\text{ m/s}$ em $0,8\text{ s}$), mas perda rotacional muito baixa ($5,8 \to 5,7\text{ rev/s}$ em $0,8\text{ s}$, apenas **$\sim 2\%$** de perda).
   - Taxa proporcional a $v_{\text{air}} \cdot \omega$: $\frac{d\omega}{dt} = -k_{\text{decay}} v_{\text{air}} \omega$, com $k_{\text{decay}} = 0,0015\text{ m}^{-1}$ ($\approx 2,7\%/\text{s}$ a $18\text{ m/s}$, $\tau \approx 37\text{ s}$).

---

## 1.4. Síntese Oficial para o Motor: Perfil `FootballPhysics` (Tamanho 5 Representativa)

| Parâmetro do Motor | Símbolo / Campo | Valor Recomendado | Unidade (SI) | Faixa Observada / Experimental | Classificação (`EvidenceLevel`) |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **Massa seca** | `mass` | **$0,432$** | $\text{kg}$ | $0,428\text{ – }0,438\text{ kg}$ (modernas) | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **Raio externo** | `radius` | **$0,1095$** | $\text{m}$ | $0,1080\text{ – }0,1110\text{ m}$ ($C \approx 68,8\text{ cm}$) | `DERIVADO` |
| **Momento de Inércia** | `inertia` | **$0,00324$** | $\text{kg}\cdot\text{m}^2$ | $0,003157\text{ – }0,003318\text{ kg}\cdot\text{m}^2$ ($\alpha \approx 0,625$) | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **Pressão Manométrica Padrão** | `pressure_bar` | **$0,80$** ($80\text{ kPa}$) | $\text{bar}$ | $0,60\text{ – }1,10\text{ bar}$ ($181\text{ kPa}$ abs.) | `APROXIMAÇÃO PARA JOGO` |
| **Rigidez de Referência ($0,8\text{ bar}$)** | `reference_stiffness` | **$33\,000$** | $\text{N/m}$ | $27\,000\text{ – }39\,000\text{ N/m}$ ($0,6\text{–}1,0\text{ bar}$) | `DERIVADO` (`MeasuredExactModel`) |
| **Deformação Típica ($15\text{ m/s}$)** | `typical_deformation` | **$0,040$** (cap $0,060$) | $\text{m}$ | $0,015\text{ – }0,060\text{ m}$ | `DERIVADO` |
| **COR Base ($15\text{ m/s}, 0,8\text{ bar}$)** | `cor_base` | **$0,79$** | adim. | $0,74\text{ – }0,83$ | `DERIVADO` |
| **COR Baixa / Média / Alta Vel.** | `cor_lut` | **$0,81 \to 0,79 \to 0,76$** | adim. | $5\text{ m/s} \to 15\text{ m/s} \to 25\text{ m/s}$ | `APROXIMAÇÃO PARA JOGO` |
| **Sensibilidade do COR à Pressão** | `cor_pressure_slope` | **$+0,078$** | $\text{bar}^{-1}$ | $\Delta e \approx +0,031$ de $0,6 \to 1,0\text{ bar}$ | `DERIVADO` (`MeasuredExactModel`) |
| **Duração de Contato ($15\text{ m/s}$)** | `contact_duration` | **$0,0085$** ($8,5\text{ ms}$) | $\text{s}$ | $7,5\text{ – }10,0\text{ ms}$ | `BASEADO EM DADOS` |
| **Razão de Amortecimento ($\zeta$)** | `damping_ratio` | **$0,075$** | adim. | $0,063\text{ – }0,087$ | `DERIVADO` |
| **Amortecimento Viscoso Equiv. ($c$)** | `equivalent_damping` | **$18,0$** | $\text{N}\cdot\text{s/m}$ | $16,0\text{ – }21,0\text{ N}\cdot\text{s/m}$ | `DERIVADO` |
| **Atrito Estático Base** | `static_friction` | **$0,55$** | adim. | $0,45\text{ – }0,75$ (conforme par superficial) | `APROXIMAÇÃO PARA JOGO` |
| **Atrito Cinético Base** | `kinetic_friction` | **$0,42$** | adim. | $0,37\text{ – }0,63$ (couro) / $0,78$ (SBR) | `APROXIMAÇÃO PARA JOGO` |
| **Resistência ao Rolamento Efetiva** | `rolling_resistance` | **$0,065$** ($a_{\text{roll}} \approx 0,64\text{ m/s}^2$) | adim. | $0,04\text{ – }0,15$ | `APROXIMAÇÃO PARA JOGO` |
| **Coeficiente de Arrasto ($C_D$)** | `drag_lut` | **LUT ($0,46 \to 0,17 \to 0,20$)** | adim. | $0,11\text{ – }0,46$ ($v_{\text{crisis}} \approx 16\text{ m/s}$) | `DERIVADO / JOGO` (`MeasuredExactModel`) |
| **Coeficiente Magnus Máximo** | `cl_max` | **$0,34$** (taxa $\beta = 4,0$) | adim. | $0,0\text{ – }0,35$ | `APROXIMAÇÃO BASEADA EM DADOS` |
| **Decaimento de Spin por Metro** | `spin_decay_per_meter` | **$0,0015$** | $\text{m}^{-1}$ | $\dot{\omega} = -0,0015 v_{\text{air}} \omega$ ($\sim 2\text{–}3\%/\text{s}$) | `DERIVADO` |
| **Instabilidade Low-Spin (Knuckle)** | `knuckle_max_coeff` | **$0,10$** ($f \approx 0,8\text{ Hz}$) | adim. | $0,10\text{ – }0,15$ para $S_p < 0,05\text{–}0,10$ | `APROXIMAÇÃO BASEADA EM DADOS` |

---

## 1.5. Equações, Curvas, LUTs e Funções do Motor (Futebol de Campo)

### A. Tabelas de Consulta Rápida (LUTs) com Interpolação Linear por Trechos

```rust
/// Coeficiente de Arrasto CD(v_air) — Crise de arrasto representativa em ~16 m/s
pub const FOOTBALL_DRAG_LUT: &[(f64, f64)] = &[
    (0.0,  0.46),
    (5.0,  0.46),
    (8.0,  0.44),
    (10.0, 0.40),
    (12.0, 0.32),
    (14.0, 0.24),
    (16.0, 0.17), // Vale da crise de arrasto (Al Rihla / Brazuca / Telstar modernas)
    (20.0, 0.18),
    (25.0, 0.19),
    (30.0, 0.20),
    (35.0, 0.20),
];

/// Coeficiente de Restituição Normal Base COR(v_n) a P = 0.80 bar em superfície rígida
pub const FOOTBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.810),
    (5.0,  0.810),
    (10.0, 0.800),
    (15.0, 0.790),
    (20.0, 0.775),
    (25.0, 0.760),
    (30.0, 0.750),
    (35.0, 0.740),
];

/// Deformação Longitudinal Máxima δ_max(v_n) a P = 0.80 bar (m)
pub const FOOTBALL_DEFORMATION_LUT: &[(f64, f64)] = &[
    (0.0,  0.000),
    (5.0,  0.015),
    (10.0, 0.028),
    (15.0, 0.040),
    (20.0, 0.052),
    (25.0, 0.060),
];

/// Tempo de Contato t_c(v_n) em impactos normais (s)
pub const FOOTBALL_CONTACT_TIME_LUT: &[(f64, f64)] = &[
    (5.0,  0.0100),
    (10.0, 0.0092),
    (15.0, 0.0085),
    (20.0, 0.0080),
    (25.0, 0.0077),
];
```

*(Perfis variantes opcionais de bola de futebol podem substituir apenas a LUT aerodinâmica, ex.: preset **Jabulani** com $v_c \approx 22\text{–}27\text{ m/s}, C_{D,\text{crit}} \approx 0,11\text{–}0,12, C_K \approx 0,15$ ou preset **Trionda** com $v_c = 11,9\text{ m/s}, C_{D,\text{crit}} = 0,17$).*

### B. Funções Pneumáticas e de Impacto Normal
1. **Rigidez Dependente da Pressão ($P$ em bar manométrico):**
   $$k(P) = 1000 \cdot (14,5 + 23,2 P) \quad [\text{N/m}]$$
   *(Retorna $28,4\text{ kN/m}$ a $0,6\text{ bar}$, $33,1\text{ kN/m}$ a $0,8\text{ bar}$ e $37,7\text{ kN/m}$ a $1,0\text{ bar}$).*
2. **COR Combinado (Velocidade + Pressão + Superfície):**
   $$e(v_n, P, \text{surf}) = \text{clamp}\Big(\big[\text{LUT}_{\text{COR}}(|v_n|) + 0,078(P - 0,80)\big] \cdot M_{e,\text{surf}},\; 0,30,\; 0,88\Big)$$
3. **Deformação Escalonada por Pressão:**
   $$\delta_{\max}(v_n, P) = \min\left(\delta_{\text{cap}},\; \text{LUT}_{\delta}(|v_n|) \cdot \frac{k(0,80)}{k(P)}\right)$$
4. **Impulso Normal ($v_n = \vec{v}_{\text{rel}} \cdot \hat{n} < 0$):**
   $$J_n = -\frac{(1 + e) v_n}{m_{\text{eff},n}^{-1}}, \quad \text{onde } m_{\text{eff},n}^{-1} = \frac{1}{m_{\text{ball}}} + \frac{1}{m_{\text{other}}} \text{ (ou } \frac{1}{m} \text{ para piso estático)}$$

### C. Colisão Oblíqua, Atrito e Transferência de Spin
1. **Velocidade Relativa no Ponto de Contato ($\vec{r} = -R\hat{n}$):**
   $$\vec{v}_c = \vec{v} + \vec{\omega} \times \vec{r} - \vec{v}_{\text{surf}}, \qquad \vec{v}_t = \vec{v}_c - (\vec{v}_c \cdot \hat{n})\hat{n}$$
2. **Massa Efetiva Tangencial e Impulso de Aderência (*Grip* vs *Sliding*):**
   $$m_{\text{eff},t}^{-1} = \frac{1}{m} + \frac{R^2}{I}, \qquad J_{t,\text{desired}} = -\frac{|\vec{v}_t|}{m_{\text{eff},t}^{-1}}$$
   - Se $|J_{t,\text{desired}}| \le \mu_s J_n$ (**Regime Estático / Grip**):
     $$\vec{J}_t = J_{t,\text{desired}} \hat{v}_t$$
     *(Opcionalmente com restituição tangencial elástica $e_x \in [0, 0.25]$ para capturar o overspin observado por Rezaei et al. quando $\mu > 0,60$: $J_{t,\text{desired}} = -\frac{(1 + e_x)|\vec{v}_t|}{m_{\text{eff},t}^{-1}}$).*
   - Caso contrário (**Regime Cinético / Sliding**):
     $$\vec{J}_t = -\mu_k J_n \hat{v}_t$$
3. **Atualização Linear e Angular pós-Impacto Tangencial:**
   $$\Delta \vec{v}_t = \frac{\vec{J}_t}{m}, \qquad \Delta \vec{\omega} = \frac{\vec{r} \times \vec{J}_t}{I}$$

### D. Aerodinâmica Contínua em Voo (`AIRBORNE`)
Com velocidade relativa ao vento $\vec{v}_{\text{air}} = \vec{v} - \vec{v}_{\text{wind}}$ e $v_{\text{air}} = |\vec{v}_{\text{air}}|$:
1. **Arrasto ($F_D$):**
   $$\vec{F}_D = -\frac{1}{2} \rho A C_D(v_{\text{air}}) v_{\text{air}} \vec{v}_{\text{air}}, \quad A = \pi R^2$$
2. **Efeito Magnus ($F_M$):**
   $$S_p = \frac{R |\vec{\omega}|}{v_{\text{air}}}, \qquad C_L(S_p) = 0,34 \left(1 - e^{-4,0 S_p}\right)$$
   $$\vec{F}_M = \frac{1}{2} \rho A C_L(S_p) v_{\text{air}}^2 \left(\frac{\vec{\omega} \times \vec{v}_{\text{air}}}{|\vec{\omega} \times \vec{v}_{\text{air}}|}\right)$$
3. **Instabilidade de Baixo Spin (*Knuckleball* — $F_K$):**
   $$f_{\text{spin}}(S_p) = 1 - \text{smoothstep}(0,03,\; 0,10,\; S_p), \qquad f_{\text{speed}}(v_{\text{air}}) = \text{smoothBand}(12,\; 17,\; 30,\; 35,\; v_{\text{air}})$$
   $$C_K = 0,10 \cdot f_{\text{spin}}(S_p) \cdot f_{\text{speed}}(v_{\text{air}})$$
   $$\vec{F}_K = \frac{1}{2} \rho A C_K v_{\text{air}}^2 \,\hat{d}_{\perp}\big(\text{noise}(0,8\cdot t),\; \text{noise}(0,8\cdot t + 123)\big)$$
4. **Decaimento de Spin Independente de FPS:**
   $$\vec{\omega}(t + \Delta t) = \vec{\omega}(t) \cdot \exp\big(-0,0015 \cdot v_{\text{air}} \cdot \Delta t\big)$$

### E. Multiplicadores de Superfície (`SurfaceMaterial`) Calibrados para Futebol
| Superfície | `restitutionMultiplier` | `staticFrictionMultiplier` | `kineticFrictionMultiplier` | `rollingResistanceMultiplier` |
| :--- | :---: | :---: | :---: | :---: |
| **Grama Seca (Padrão)** | $0,90$ | $1,00$ | $1,00$ | $1,00$ ($C_{rr} = 0,065$) |
| **Grama Molhada** | $0,88$ | $0,70$ | $0,70$ | $0,85$ |
| **Turf Sintético** | $0,95$ | $1,05$ | $1,05$ | $0,70$ |
| **Concreto** | $1,00$ | $0,90$ | $0,90$ | $0,15$ |
| **Madeira / Futsal** | $0,97$ | $0,85$ | $0,85$ | $0,10$ |
| **Borracha / SBR** | $0,80$ | $1,30$ | $1,30$ | $0,30$ |

### F. Requisitos de Timestep e Detecção de Colisão
- Como $t_c \approx 7,7\text{ a }10,0\text{ ms}$, um passo de $60\text{ Hz}$ ($16,67\text{ ms}$) atravessaria o evento inteiro de contato.
- **Mínimo para modo impulsivo com CCD:** $120\text{ Hz}$ ($\Delta t \approx 8,33\text{ ms}$) com *Continuous Collision Detection* (CCD analítico esfera–plano/malha).
- **No motor Bevy ECS do projeto (`FixedUpdate`):** Passo base de $1000\text{ Hz}$ ($1\text{ ms}$) com sub-stepping adaptativo local durante o contato quando usado o solver contínuo.