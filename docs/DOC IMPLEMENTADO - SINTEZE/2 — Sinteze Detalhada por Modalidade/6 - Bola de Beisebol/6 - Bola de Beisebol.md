# 6. Bola de Beisebol (`beisebol` — MLB / NCAA / NAIA / NFHS / NPB)

## 6.1. Fontes Normativas e Diferenças Regulamentares entre Ligas (`RulebookLimit`)

Uma descoberta essencial do levantamento é que **MLB/WBSC e NCAA/NAIA não compartilham o mesmo limite superior de circunferência**, e apenas as ligas universitárias/escolares explicitam o teto de COR no livro de regras:

| Organização / Liga (Edição) | Massa Oficial ($m$) | Circunferência Oficial ($C$) | Diâmetro Esférico Equivalente $D = C/\pi$ `[D]` | Raio Equivalente $R$ `[D]` | Construção Exigida na Regra | Limite de COR / Certificação | Classificação |
| :--- | :---: | :---: | :---: | :---: | :--- | :---: | :--- |
| **MLB 2026** (*Official Baseball Rules*, Rule 3.01, p. 5) | **$5\text{ – }5\frac{1}{4}\text{ oz}$** ($141,75\text{ – }148,83\text{ g}$) | **$9\text{ – }9\frac{1}{4}\text{ in}$** ($228,60\text{ – }234,95\text{ mm}$) | **$72,77\text{ – }74,79\text{ mm}$** | $36,38\text{ – }37,39\text{ mm}$ | Fios (*yarn*) enrolados sobre pequeno núcleo de cortiça, borracha ou similar; 2 tiras de *horsehide* ou *cowhide* branco costuradas | Não especificado na Rule 3.01 | `RulebookLimit` |
| **WBSC 2025–2026** (Rule 3.1) | **$5\text{ – }5\frac{1}{4}\text{ oz}$** ($141,75\text{ – }148,83\text{ g}$) | **$9\text{ – }9\frac{1}{4}\text{ in}$** ($228,60\text{ – }234,95\text{ mm}$) | **$72,77\text{ – }74,79\text{ mm}$** | $36,38\text{ – }37,39\text{ mm}$ | Núcleo de cortiça/borracha/similar + fios + 2 peças de couro | Não indicado na Rule 3.1 | `RulebookLimit` |
| **NCAA 2027–2028** (Rule 1-11, p. 16) | **$5\text{ – }5\frac{1}{4}\text{ oz}$** ($141,75\text{ – }148,83\text{ g}$) | **$9\text{ – }9\frac{1}{2}\text{ in}$** ($228,60\text{ – }241,30\text{ mm}$) | **$72,77\text{ – }76,81\text{ mm}$** | $36,38\text{ – }38,40\text{ mm}$ | Fios sobre núcleo de borracha, cortiça ou combinação; 2 peças de *horsehide/cowhide* | **$\text{COR} \le 0,555$** | `RulebookLimit` |
| **NAIA 2026–2027** | Remete às regras NCAA ($141,75\text{ – }148,83\text{ g}$) | Envelope NCAA ($9\text{ – }9\frac{1}{2}\text{ in}$) | $72,77\text{ – }76,81\text{ mm}$ | $36,38\text{ – }38,40\text{ mm}$ | Idem NCAA | **$\text{COR} \le 0,555$** | `RulebookLimit` |
| **NFHS** (High School, Rule 1-3-1) | **$5\text{ – }5\frac{1}{4}\text{ oz}$** ($141,75\text{ – }148,83\text{ g}$) | **$9\text{ – }9\frac{1}{4}\text{ in}$** ($228,60\text{ – }234,95\text{ mm}$) | **$72,77\text{ – }74,79\text{ mm}$** | $36,38\text{ – }37,39\text{ mm}$ | Mesma arquitetura geral (núcleo + fios + 2 peças de couro) | **$\text{COR} \le 0,555$** + selo **NOCSAE** obrigatório (desde 2019) | `RulebookLimit` + `CertificationStandard` |

---

## 6.2. Catálogo de Modelos Comerciais, Construção Radial Multicamada e Costuras

> [!CAUTION]
> **Rigor de Identificação (`EvidenceLevel`):**
> 1. **ROMLB vs. ROML:** `Rawlings ROMLB` (`EA-ROMLB`) é a bola oficial de jogo da MLB; `Rawlings ROML` é um produto comercial distinto vendido como *"Major League Specification Baseball"*.
> 2. **Proibição de Transferência Silenciosa entre Categorias:** Enquanto a especificação MLB/ROML declara **~85% de lã natural** nos enrolamentos, as bolas oficiais de ensino médio (`Rawlings R100-H2` e `R100-H3`) declaram explicitamente apenas **15% de lã** (*15% wool windings*) e costuras altas (*raised seams*).
> 3. **Variação entre Lotes/Temporadas da MLB:** Tomografias computadorizadas (Toshiba Aquilion One, Beals et al., *ACS Omega* 2019) em bolas certificadas *game-used* da MLB das coortes `2014/pre-ASG 2015` vs. `2017` revelaram diferença de **$56,7\%$** na radiodensidade (unidades Hounsfield) e porosidade do *pill*. Portanto, a tabela radial histórica de Sherwood & Drane (2007) é mantida como registro próprio (`MLB_spec_Sherwood_Drane_2007` `[HistoricalTechnicalSpec]`).

### A. Modelos Comerciais Identificados por Liga e SKU (`ManufacturerSpec`)

| Modelo / SKU Comercial | Liga / Uso Oficial | Núcleo Declarado | Enrolamentos (*Windings*) e Tecnologias | Capa Externa (*Cover*) | Tipo e Altura de Costura (*Seam*) | Classificação |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **Rawlings ROMLB** (`EA-ROMLB`, corrente 2026) | **MLB Official Game Ball** | *Cushioned Cork* | Montada, pesada, medida e inspecionada individualmente | *Full-grain cowhide* (2 peças *figure-eight*) | **Flat / Major League seam** (108 pontos duplos / 216 passagens individuais; média medida em 2019: **$0,798 \pm 0,097\text{ mm}$**) | `ManufacturerSpec` + `MeasuredSameFamily` |
| **Rawlings ROML** (Catálogo 2023–2026) | *Major League Specification* (comercial) | *Cushioned Cork* | **85% wool windings** | *Premium full-grain leather* | **Flat / Major League seam** | `ManufacturerSpec` |
| **Rawlings FSR1NCAA** (2015–atual, contrato até 31/08/2027) e variante **EA-FSR1NCAA-CWS** (2021) | **NCAA Championship Official Baseball** | *Cushioned Cork* (confirmado na CWS) | **3-part wool binding** + **EIT** (*Extra Innings Technology*, na CWS) | *Full-grain leather* | **Flat / Low seam** (adotada em Fev/2015; altura nominal de catálogo **$0,031\text{ in} = 0,7874\text{ mm}$** vs. $0,048\text{ in} = 1,2192\text{ mm}$ na *raised seam*) | `ManufacturerSpec` |
| **Rawlings FSR100NAIA** (e variante `R100NAIA`, 2015–atual) | **NAIA Official Game Ball** | *Cushioned Cork* | Tecnologia **EIT** | *Full-grain leather* | **Flat seam** (**$0,031\text{ in} = 0,7874\text{ mm}$** nominal) | `ManufacturerSpec` |
| **Rawlings R100-H2** (corrente 2026) | **NFHS / High School** (NOCSAE) | *Cushioned Cork* | **15% wool windings** + *Core Bond adhesive* + **EIT** | *Full-grain leather* | **Raised seam** | `ManufacturerSpec` |
| **Rawlings R100-H3** (lançada em **2021**) | **NFHS / High School** (NOCSAE) | *Cushioned Cork* | **15% wool windings** + *Core Bond adhesive* (sem EIT listado) | *Full-grain leather* | **Raised seam** | `ManufacturerSpec` |
| **Diamond D1-CL LS** | **WCBL Official Ball** (2024–2025) | *Cushioned Cork* | *White virgin wool winding* | *Ultra-premium full-grain leather* | **Low seam** | `ManufacturerSpec` |
| **Diamond D1-PRO LS** / **D1-PRO DS** | **NABF Official Ball** (2025–2026 para LS) | *Cushioned Cork* | *Finest-grade grey wool winding* | *Ultra-premium full-grain leather* | **Low seam** (`LS`) / **Raised seam** (`DS`) | `ManufacturerSpec` |
| **Mizuno NPB `1BJBH55000`** | **NPB (Japão)** | — | — | Couro medido: **$t = 1,39 \pm 0,08\text{ mm}$** (vs. **$1,24 \pm 0,08\text{ mm}$** na Rawlings MLB, Yamaguchi et al. 2022) | Costura mais aderente (+15% a +25% de atrito digital que a MLB) | `MeasuredExactModel` |

### B. Decomposição Radial e Massas Cumulativas/Incrementais por Camada (`MLB_spec_Sherwood_Drane_2007` + Patentes)
A tabela técnica de Sherwood & Drane (*Materials in Sports Equipment*, Vol. 2, 2007, Table 6.1, p. 165) e a patente `US5788591A` / `US2278649` fornecem a única decomposição radial completa etapa por etapa da construção tradicional MLB:

| Etapa / Camada Concêntrica | Material e Fios Tradicionais (Smithsonian / Sherwood & Drane) | Massa Cumulativa Publicada | Massa Incremental Nominal `[D]` | Geometria Publicada ($D$ ou $C$) | Raio Externo Equivalente $R_{\text{eq}}$ `[D]` | Espessura Radial da Camada $\Delta r$ `[D]` |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| **0a. Núcleo Interno de Cortiça** (`US5788591A`) | Esfera central de cortiça/composição | — | — | $D \approx 0,875\text{ in}$ ($22,23\text{ mm}$) | $\approx 11,11\text{ mm}$ | $11,11\text{ mm}$ |
| **0b. *Pill* Completo (*Cushioned Cork*)** | Cortiça + 2 camadas de borracha vulcanizada (preta + vermelha; $r \approx 16,67\text{ mm}$ na patente) | **$0,80\text{ – }0,90\text{ oz}$** ($22,68\text{ – }25,51\text{ g}$) | **$\approx 24,10\text{ g}$** | $D = 1,365\text{ – }1,385\text{ in}$ ($34,67\text{ – }35,18\text{ mm}$) | **$17,34\text{ – }17,59\text{ mm}$** (média $17,46\text{ mm}$) | $\approx 6,35\text{ mm}$ de borracha |
| **1. Após 1º Enrolamento (*1st Winding*)** | Fio cinza grosso *4-ply* (~85% lã natural / 15% sintético; $\sim 121\text{ yd}$) | **$2,812\text{ – }2,938\text{ oz}$** ($79,72\text{ – }83,29\text{ g}$) | **$\approx 57,41\text{ g}$** (maior fração da massa!) | $C = 7,365\text{ – }7,563\text{ in}$ ($187,07\text{ – }192,10\text{ mm}$) | **$29,77\text{ – }30,57\text{ mm}$** (média $30,17\text{ mm}$) | $\approx 12,71\text{ mm}$ |
| **2. Após 2º Enrolamento (*2nd Winding*)** | Fio branco *3-ply* (~85% lã natural; $\sim 45\text{ yd}$) | **$3,312\text{ – }3,438\text{ oz}$** ($93,89\text{ – }97,47\text{ g}$) | **$\approx 14,17\text{ g}$** | $C = 7,937\text{ – }8,063\text{ in}$ ($201,60\text{ – }204,80\text{ mm}$) | **$32,09\text{ – }32,60\text{ mm}$** (média $32,34\text{ mm}$) | $\approx 2,17\text{ mm}$ |
| **3. Após 3º Enrolamento (*3rd Winding*)** | Fio cinza fino *3-ply* (~85% lã natural; $\sim 53\text{ yd}$) | **$4,062\text{ – }4,188\text{ oz}$** ($115,16\text{ – }118,73\text{ g}$) | **$\approx 21,26\text{ g}$** | $C = 8,687\text{ – }8,813\text{ in}$ ($220,65\text{ – }223,85\text{ mm}$) | **$35,12\text{ – }35,63\text{ mm}$** (média $35,38\text{ mm}$) | $\approx 3,04\text{ mm}$ |
| **4. Após 4º Enrolamento (*Finishing Yarn*)** | Fio branco fino de algodão ou *poly-wool blend* ($\sim 150\text{ yd}$) | **$4,375\text{ – }4,438\text{ oz}$** ($124,03\text{ – }125,82\text{ g}$) | **$\approx 7,98\text{ g}$** | $C = 8,750\text{ – }8,813\text{ in}$ ($222,25\text{ – }223,85\text{ mm}$) | **$35,37\text{ – }35,63\text{ mm}$** (média $35,50\text{ mm}$) | $\approx 0,12\text{ mm}$ |
| **5. Camada de Cimento (*Cement Coating*)** | Adesivo elastomérico superficial | **$4,437\text{ – }4,500\text{ oz}$** ($125,79\text{ – }127,57\text{ g}$) | **$\approx 1,76\text{ g}$** | $C = 8,750\text{ – }8,813\text{ in}$ | **$35,37\text{ – }35,63\text{ mm}$** | Filme fino |
| **6. Capa de Couro + Costura (*Cover*)** | 2 tiras *figure-eight* de *cowhide* + **108 pontos duplos** ($216$ passagens em fio de algodão vermelho encerado 10/5, roladas *"Even"*) | Bola pronta: **$5,000\text{ – }5,250\text{ oz}$** ($141,75\text{ – }148,83\text{ g}$) | **$\approx 17,72\text{ g}$** ($\approx 0,625\text{ oz}$) | Espessura da capa $t = 0,046\text{ – }0,056\text{ in}$ (**$1,168\text{ – }1,422\text{ mm}$**); $C = 9,00\text{ – }9,25\text{ in}$ | **$36,38\text{ – }37,39\text{ mm}$** (média $36,89\text{ mm}$) | **$1,17\text{ – }1,42\text{ mm}$** ($1,24\text{ mm}$ medido na MLB por Yamaguchi 2022) |

### C. Momento de Inércia ($I$)
Não existe medição experimental direta publicada do MOI da bola de beisebol (a norma ASTM F2398 mede o MOI de *tacos*). Usando a aproximação de esfera maciça homogênea ($\alpha = \frac{2}{5} = 0,400$) com a amostra MLB de Nathan ($m = 0,145\text{ kg}$, $R = 0,0364\text{ m}$):
$$\boxed{I = \frac{2}{5} m R^2 = 0,4 \times 0,145 \times (0,0364)^2 \approx \mathbf{7,68 \times 10^{-5}\text{ kg}\cdot\text{m}^2}} \quad (\approx 7,7 \times 10^{-5}\text{ kg}\cdot\text{m}^2,\; \text{Classificação: }\texttt{Derived / GameApproximation})$$

---

## 6.3. Comportamento Dinâmico Experimental (Impacto, Costura vs. Couro, Taco, Atrito e Aerodinâmica)

### A. Compressão Quase-Estática vs. Rigidez Dinâmica e Queda do COR com a Velocidade
1. **19 Modelos de Beisebol até $40,2\text{ m/s}$ (Hendee, Greenwald & Crisco, 1998; Rod Cross, 2011):**
   - **Rigidez quase-estática ($11$ bolas tradicionais):** **$1939\text{ a }3307\text{ N/cm} = 1,94 \times 10^5\text{ a }3,31 \times 10^5\text{ N/m}$** (centro nominal **$2,6 \times 10^5\text{ N/m}$**) `[MeasuredGenericBall]`.
   - **Desacoplamento Estático–Dinâmico:** A rigidez estática ajuda a prever o pico de força dinâmica, mas **a histerese quase-estática não prevê o COR dinâmico**.
   - **Endurecimento Dinâmico Severo (*Rate-Hardening*):** Em impacto a $90\text{ mph}$ ($40,2\text{ m/s}$) contra placa rígida de alumínio, a rigidez dinâmica efetiva sobe quase uma ordem de grandeza para **$\approx 12\,000\text{ lb/in} \approx 2,1 \times 10^6\text{ N/m}$** ($2,1\text{ MN/m}$), gerando força máxima **$F_{\max} \in [21,\; 31]\text{ kN}$** (média **$27\text{ kN}$**), compressão máxima estimada **$\delta_{\max} \approx 0,5\text{ in} = 12,7\text{ mm}$** ($10\text{–}13\text{ mm}$) e tempo de contato **$t_c \approx 1,0\text{–}1,5\text{ ms}$** (nominal **$1,1\text{ ms}$**) `[MeasuredGenericBall / Derived]`.
   - **COR vs. Velocidade Normal:**
     - A **$60\text{ mph}$ ($26,8\text{ m/s}$):** $e \in [0,546,\; 0,577]$, média **$e \approx 0,56$** ($v_{\text{rebote}} \approx 15,0\text{ m/s}$, perda de energia normal $1 - e^2 \approx 68,6\%$).
     - A **$90\text{ mph}$ ($40,2\text{ m/s}$):** média **$e \approx 0,50$** ($v_{\text{rebote}} \approx 20,1\text{ m/s}$, perda de energia normal $75,0\%$).
2. **Impactos de Alta Velocidade ($30\text{ a }80\text{ m/s}$) e Anisotropia Couro vs. Costura (Takashima et al., 2015 — Bola Equivalente NPB):**
   - Bolas novas condicionadas por $\ge 48\text{ h}$ a $22 \pm 0,1\ ^\circ\text{C}$ e $60 \pm 1\%\text{ RH}$ (**1 único impacto por bola**), disparadas sem giro contra placa de aço de $30\text{ mm}$ (e placa instrumentada SUS303 a $28\text{ m/s}$, além de compressão Instron 5500R a $25,4\text{ mm/min}$):
     - **Alvo regulamentar NPB em altíssima velocidade ($v_i = 75\text{ m/s}$):** **$\text{COR}_{\text{target}} = 0,4134$** (devolve apenas $17,1\%$ da energia cinética normal; **perde $82,9\%$**!).
     - **Impacto no Couro vs. Impacto na Costura:** A região da costura é localmente menos rígida (**$k_{\text{seam}} < k_{\text{leather}}$**), apresentando no impacto a $28\text{ m/s}$ **menor pico de força, maior deformação ($\sim 10\text{–}12\text{ mm}$) e tempo de contato ligeiramente maior** (na escala de $\sim 1\text{ ms}$), embora o impulso total integrado $J = \int F(t)\,dt$ seja praticamente igual e a diferença de COR entre costura e couro diminua em velocidades muito altas.
3. **Efeito de Temperatura e Umidade Relativa (Smith & Faber, 2011 — Bolas MLB e NCAA):**
   - O aumento da umidade relativa reduz tanto a rigidez quanto o COR cilíndrico (CCOR): **$\frac{d\text{COR}}{d\text{RH}} \approx -3,3 \times 10^{-4}\text{ a }-5,4 \times 10^{-4}\text{ por }\%\text{ RH}$**. O aumento da temperatura reduz a rigidez e eleva o CCOR (com forte sensibilidade térmica nas bolas MLB).

### B. Impacto Oblíquo Taco–Bola e Tribologia do Couro
1. **Aderência e Deformação Transversal no Taco (Kensrud, Nathan & Smith, 2017):**
   - Bola estacionária atingida obliquamente por taco em movimento a **$63\text{–}88\text{ mph}$** ($28,2\text{–}39,3\text{ m/s}$), gerando ângulos de saída de $0^\circ\text{ a }30^\circ$ e rotações de **$0\text{ a }3500\text{ rpm}$**.
   - Devido à aderência temporária e à deformação transversal da bola contra o taco, o spin gerado é até **$\sim 40\%$ maior** do que o previsto para o rolamento puro de uma esfera rígida $\implies$ motiva o parâmetro `spinGripMultiplier` ($1,2\text{–}1,4$ para tacos de beisebol).
2. **Tribologia Superficial do Couro (Yamaguchi et al., *Communications Materials / Nature* 2022; Estudo *Rubbing Mud* 2024):**
   - O coeficiente de atrito de deslizamento do couro limpo de beisebol contra contra-corpo controlado é **$\mu \approx 0,33 \pm 0,05$** (constante ao longo de 4 ordens de grandeza de velocidade).
   - No contato dedo–couro, a bola japonesa Mizuno NPB (`1BJBH55000`, couro $1,39\text{ mm}$) apresenta atrito **$15\%\text{ a }25\%$ maior** que a Rawlings MLB (`ROMLB`, couro $1,24\text{ mm}$), e a passagem dos dedos sobre a costura amplifica o *grip*.

### C. Aerodinâmica: Arrasto $C_D(v, \text{seam})$, Magnus $C_L(S_\perp)$, *Two-Seam vs. Four-Seam*, *Seam-Shifted Wake* e *Knuckleball*
1. **Experimento de Magnus em Voo Livre (Nathan, 2008):**
   - Amostra: *Official Major League baseball* ($m = 0,145\text{ kg}$, $R = 36,4\text{ mm}$, $A = 0,004162\text{ m}^2$), $22$ lançamentos em orientação *two-seam*, $v \in [50,\; 110]\text{ mph}$ ($22,4\text{–}49,2\text{ m/s}$), $\text{spin} \in [1500,\; 4500]\text{ rpm}$, $Re \in [1,1\times 10^5,\; 2,4\times 10^5]$ ($Re \approx 4927\,v_{\text{m/s}} \approx 2180\,v_{\text{mph}}$), $S \in [0,090,\; 0,595]$.
   - Na faixa principal do beisebol ($0,15 \lesssim S \lesssim 0,25$), $C_L$ independe fortemente de $Re$ e segue a parametrização experimental de Cross/Nathan usando a **rotação perpendicular ao movimento** $\omega_\perp$:
     $$\boxed{S = \frac{R\,|\vec{\omega}_\perp|}{v_{\text{air}}}, \qquad C_L(S) = \min\left(\frac{S}{0,4 + 2,32\,S},\; 0,35\right)}$$
   - **Exemplos de $C_L(S)$ e Deflexões Reais em $55\text{ ft}$ ($16,8\text{ m}$) de Voo:**
     - Valores da função: $S=0 \to 0$; $S=0,05 \to 0,097$; $S=0,10 \to 0,158$; $S=0,15 \to 0,200$; $S=0,20 \to 0,231$ (ex.: $90\text{ mph}, 2000\text{ rpm}$); $S=0,30 \to 0,274$; $S=0,50 \to 0,321$ (em um lançamento medido por Nathan com topspin forte, $C_D = 0,44, C_L = 0,33$, gerando aceleração vertical total de $1,58g$).
     - Deflexões medidas/validadas em $55\text{ ft}$: $75\text{ mph} / 1000\text{ rpm}$ ($S=0,11$) $\to \mathbf{16\text{ in}}$ ($40,6\text{ cm}$); $75\text{ mph} / 1800\text{ rpm}$ ($S=0,20$) $\to \mathbf{21\text{ in}}$ ($53,3\text{ cm}$); $90\text{ mph} / 1000\text{ rpm}$ ($S=0,09$) $\to \mathbf{14\text{ in}}$ ($35,6\text{ cm}$); $90\text{ mph} / 1800\text{ rpm}$ ($S=0,17$) $\to \mathbf{19\text{ in}}$ ($48,3\text{ cm}$).
2. **Efeito da Altura da Costura sobre o Arrasto e o *Carry* (Kensrud et al., 2015; Kensrud & Smith, 2018):**
   - Lançamentos indoor de $102\text{ a }122\text{ m}$ com três grupos de altura de costura:
     - **Low seam:** **$C_D = 0,34 \pm 0,01$** $\implies$ alcance médio **$116,8 \pm 2,62\text{ m}$**.
     - **Medium seam:** **$C_D = 0,39 \pm 0,02$** $\implies$ alcance médio **$110,2 \pm 2,23\text{ m}$**.
     - **High seam:** **$C_D = 0,42 \pm 0,02$** $\implies$ alcance médio **$107,7 \pm 3,43\text{ m}$** (quando $h_s > 0,9\text{ mm}$, $C_D \approx 0,42$ permanece quase constante com a velocidade).
3. **Orientação *Two-Seam vs. Four-Seam*, *Seam-Shifted Wake* (SSW) e *Knuckleball* (Lyu et al., 2022/2025; Smith & Smith, 2020/2021):**
   - Em **baixo spin**, a orientação *four-seam* produz **$C_L \approx 3\times$ maior** que a *two-seam* (que sofre *reverse Magnus* periódico em baixas rotações); com o aumento do spin, $C_D$ inicialmente cai e depois volta a subir.
   - A $90\text{ mph}$ ($40,2\text{ m/s}$) e $1200\text{ rpm}$, orientações assimétricas das costuras antecipam a separação da camada limite de um lado da bola, gerando força lateral fora do plano de Magnus (*Seam-Shifted Wake*).
   - Abaixo de **$300\text{ rpm}$** (*knuckleball*), a quase-estacionariedade das costuras gera coeficientes laterais variáveis $C_s \in [-0,035,\; +0,035]$ (faixa $0,02\text{–}0,06$).
4. **Decaimento de Spin no Ar:**
   - Muito pequeno durante os $\sim 0,4\text{–}0,6\text{ s}$ de um arremesso ($\omega(t) \approx \omega_0$); para voos longos (*fly balls*), usa-se decaimento lento com constante de tempo **$\tau_\omega = 25\text{ s}$** ($\omega(t) = \omega_0 e^{-t/25}$).

---

## 6.4. Síntese Unificada: A Bola de Beisebol de Referência do Motor (`BaseballPhysics`)

| Parâmetro Físico Canônico | Valor de Síntese (`BaseballPhysics`) | Faixa Realista / Experimental | Classificação e Origem |
| :--- | :---: | :---: | :--- |
| **Massa ($m$)** | **$0,145\text{ kg}$** ($145\text{ g}$) | $0,14175\text{ – }0,14883\text{ kg}$ ($5\text{–}5\frac{1}{4}\text{ oz}$) | `MeasuredGenericBall` (Nathan 2008 MLB ball) + centro da regra MLB/NCAA/WBSC/NFHS |
| **Raio ($R$) / Diâmetro ($D$)** | **$0,0364\text{ m}$** ($D = 72,8\text{ mm}$) | $R \in [0,03638,\; 0,03739]\text{ m}$ (MLB) / até $0,03840\text{ m}$ (NCAA) | `MeasuredGenericBall` (Nathan 2008: $R = 36,4\text{ mm}$) |
| **Área Frontal ($A = \pi R^2$)** | **$0,004162\text{ m}^2$** ($4,162 \times 10^{-3}\text{ m}^2$) | $4,158 \text{ – } 4,632 \times 10^{-3}\text{ m}^2$ | `Derived` ($A/m \approx 0,0287\text{ m}^2/\text{kg}$) |
| **Momento de Inércia ($I$)** | **$7,68 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | $7,5 \times 10^{-5}\text{ – }8,2 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ | `Derived / GameApproximation` ($\frac{2}{5}mR^2$, esfera equivalente) |
| **Pressão Interna (`internalPressure`)** | **`None` (Núcleo Enrolado `WoundCore`)** | — | Cortiça/borracha + 4 enrolamentos de lã/algodão + couro costurado |
| **Rigidez Quase-Estática ($k_{\text{static}}$)** | **$2,6 \times 10^5\text{ N/m}$** | $1,94 \times 10^5\text{ – }3,31 \times 10^5\text{ N/m}$ | `MeasuredGenericBall` (Hendee et al. 1998, 11 bolas tradicionais) |
| **Rigidez Dinâmica Efetiva ($k_{\text{dyn}}(v_n)$)** | **$1,2 \times 10^6\text{ N/m}$** (média) | $3,0 \times 10^5\text{ N/m}$ ($<5\text{ m/s}$) $\to$ **$2,1 \times 10^6\text{ N/m}$** ($>40\text{ m/s}$) | `Derived / GameApproximation` (Cross 2011: $\sim 12\,000\text{ lb/in}$ a $90\text{ mph}$) |
| **COR Normal ($e(v_n)$)** | **$0,60$** ($5\text{ m/s}$) $\to$ **$0,56$** ($27\text{ m/s}$) $\to$ **$0,50$** ($40\text{ m/s}$) $\to$ **$0,415$** ($75\text{ m/s}$) | $0,40\text{ – }0,60$ (perda de energia normal $64\%\text{ a }84\%$) | `MeasuredGenericBall` (Hendee 1998 + Takashima 2015 NPB) |
| **Tempo de Contato ($t_c$)** | **$1,1\text{ ms}$** ($0,0011\text{ s}$) | $1,0\text{ – }1,5\text{ ms}$ | `MeasuredGenericBall` (Takashima 2015 / Cross 2011; exige CCD + solver impulsivo) |
| **Deformação Visual Máxima ($\delta_{\max}(v_n)$)** | **$6\text{ mm}$** a $27\text{ m/s}$ / **$11\text{–}12\text{ mm}$** a $40\text{ m/s}$ | $1\text{ mm}$ ($5\text{ m/s}$) a **$14\text{ mm}$** ($\ge 45\text{ m/s}$) | `GameApproximation` ancorada em Cross ($\sim 12,7\text{ mm}$ a $90\text{ mph}$) e Takashima |
| **Atrito Base ($\mu_s, \mu_k$)** | **$\mu_s = 0,50$**, **$\mu_k = 0,35$** | $\mu_s \in [0,45,\; 0,60]$, $\mu_k \in [0,30,\; 0,45]$ (couro limpo $\mu \approx 0,33$) | `GameApproximation` modulada por `SurfaceMaterial` |
| **Desaceleração de Rolamento ($a_{\text{roll}}$)** | **$0,30\text{ m/s}^2$** (piso duro base) | $0,15\text{ m/s}^2$ (metal) a **$2,50\text{ m/s}^2$** (grama alta) | `GameApproximation` |
| **Arrasto Aerodinâmico ($C_D(v_{\text{air}}, \text{seam})$)** | **$0,50$** ($\le 15\text{ m/s}$) $\to$ **$0,36$** ($30\text{ m/s}$) $\to$ **$0,33$** ($\ge 50\text{ m/s}$) | Multiplicador de costura: `Low: 0.92–0.95`, `Normal: 1.00`, `High: 1.08` | `MeasuredGenericBall` (Nathan 2008; Kensrud et al. 2015) |
| **Sustentação Magnus ($C_L(S_\perp)$)** | **$\min\big(\frac{S_\perp}{0,4 + 2,32 S_\perp},\; 0,35\big)$** | $0,00\text{ – }0,35$ (usando apenas $\vec{\omega}_\perp$ sem *gyrospin*) | `MeasuredGenericBall` (Nathan 2008 / Cross 2011) |
| **Constante de Decaimento de Spin ($\tau_\omega$)** | **$25,0\text{ s}$** ($\omega(t) = \omega_0 e^{-t/25}$) | Desprezível em arremessos de $0,5\text{ s}$ | `GameApproximation` |
| **Força Lateral de Costura / *Knuckleball* ($C_s$)** | **$C_s = 0,035 \cdot (\hat{s}_{\text{seam}} \cdot \hat{v}_{\text{air}})$** para $\text{RPM} < 300$ | $\|C_s\| \in [0,02,\; 0,06]$ quando $v_{\text{air}} \ge 5\text{ m/s}$ | `GameApproximation` baseada em *Seam-Shifted Wake* |
| **Limiares de *Sleep*** | **$v < 0,08\text{ m/s}$** e **$|\omega| < 0,5\text{ rad/s}$** | — | Economia de CPU quando `grounded == true` |

---

## 6.5. Variáveis, Tabelas (LUTs), Funções e Arquitetura de Código para Beisebol

### A. Tabelas de Consulta (LUTs) e Funções Físicas em Rust

```rust
/// Curva de Restituição Normal Base COR(v_n) para Beisebol contra parede rígida (Hendee 1998 + Takashima 2015)
pub const BASEBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.600),
    (5.0,  0.600),
    (10.0, 0.590),
    (20.0, 0.570),
    (27.0, 0.560), // Hendee et al. @ 60 mph (26.8 m/s): 0.546 a 0.577
    (30.0, 0.540),
    (35.0, 0.520),
    (40.0, 0.500), // Hendee et al. @ 90 mph (40.2 m/s): ~0.50 (F_max ~ 27 kN)
    (50.0, 0.470),
    (60.0, 0.450),
    (75.0, 0.415), // Takashima et al. NPB target @ 75 m/s: 0.4134
    (80.0, 0.400),
];

/// Curva de Rigidez Dinâmica Efetiva k_dyn(v_n) em N/m (Endurecimento de 0.3 MN/m a 2.0 MN/m)
pub const BASEBALL_STIFFNESS_LUT: &[(f64, f64)] = &[
    (0.0,  260_000.0),
    (5.0,  300_000.0),
    (10.0, 400_000.0),
    (20.0, 700_000.0),
    (30.0, 1_000_000.0),
    (40.0, 1_500_000.0),
    (50.0, 2_000_000.0),
];

/// Curva de Compressão Visual delta_max(v_n) em metros (para squash do mesh, sem alterar o collider)
pub const BASEBALL_COMPRESSION_LUT: &[(f64, f64)] = &[
    (0.0,  0.000),
    (5.0,  0.001),
    (15.0, 0.003),
    (27.0, 0.006),
    (35.0, 0.008),
    (40.0, 0.011), // Cross: ~12.7 mm @ 90 mph
    (45.0, 0.014),
];

/// Curva de Arrasto Aerodinâmico Base CD(v_air) em m/s para costura padrão
pub const BASEBALL_CD_SPEED_LUT: &[(f64, f64)] = &[
    (0.0,  0.50),
    (15.0, 0.50),
    (20.0, 0.47),
    (25.0, 0.41),
    (30.0, 0.36),
    (40.0, 0.34),
    (50.0, 0.33),
];

/// Perfil de altura de costura da bola de beisebol (Kensrud et al. 2015)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BaseballSeamProfile {
    LowFlatSeam,    // MLB ROMLB / NCAA FSR1NCAA / NAIA (~0.79 mm -> menor arrasto, maior carry)
    NormalSeam,     // Síntese padrão
    HighRaisedSeam, // NFHS High School R100-H2/H3 (>0.9–1.22 mm -> maior arrasto, menor carry)
}

impl BaseballSeamProfile {
    pub fn drag_multiplier(self) -> f64 {
        match self {
            Self::LowFlatSeam    => 0.95,
            Self::NormalSeam     => 1.00,
            Self::HighRaisedSeam => 1.08,
        }
    }
}

/// Remove a componente de gyrospin (paralela à velocidade relativa ao ar) e retorna apenas omega_perp
pub fn baseball_perpendicular_spin(omega: Vec3, v_air: Vec3) -> Vec3 {
    let speed = v_air.length();
    if speed < 1e-4 {
        return Vec3::ZERO;
    }
    let v_hat = v_air / speed;
    let omega_parallel = v_hat * omega.dot(v_hat);
    omega - omega_parallel
}

/// Coeficiente de Sustentação Magnus CL(S_perp) segundo Nathan (2008) e Cross (2011)
pub fn baseball_lift_coefficient(omega: Vec3, v_air: Vec3, radius: f64) -> f64 {
    let speed = v_air.length();
    if speed < 0.1 {
        return 0.0;
    }
    let omega_perp = baseball_perpendicular_spin(omega, v_air).length();
    if omega_perp < 0.01 {
        return 0.0;
    }
    let s = (radius * omega_perp) / speed;
    (s / (0.4 + 2.32 * s)).clamp(0.0, 0.35)
}

/// Força Lateral Determinística de Costura / Knuckleball (ativa quando RPM < 300 e v_air >= 5 m/s)
pub fn baseball_seam_knuckle_force(
    omega: Vec3,
    v_air: Vec3,
    orientation: Quat,
    seam_axis_local: Vec3,
    air_density: f64,
    area: f64,
    seam_strength: f64, // padrão: 0.035
) -> Vec3 {
    let rpm = omega.length() * 60.0 / std::f64::consts::TAU;
    let speed = v_air.length();
    if rpm > 300.0 || speed < 5.0 {
        return Vec3::ZERO;
    }
    let v_hat = v_air / speed;
    let seam_axis_world = orientation * seam_axis_local;
    let side = v_hat.cross(seam_axis_world);
    if side.length_squared() < 1e-6 {
        return Vec3::ZERO;
    }
    let side_hat = side.normalize();
    let phase = seam_axis_world.dot(v_hat); // varia suavemente em [-1, 1] conforme a orientação da costura
    let cs = seam_strength * phase;
    side_hat * (0.5 * air_density * area * cs * speed * speed)
}
```

### B. Matriz de Superfícies de Contato e Tacos para Beisebol (`SurfacePhysics`)

| Superfície / Objeto | `restitutionMultiplier` | `staticFriction` ($\mu_s$) | `kineticFriction` ($\mu_k$) | `rollingDeceleration` ($a_{\text{roll}}$ em $\text{m/s}^2$) | `spinDamping` ($\text{s}^{-1}$) | `spinGripMultiplier` ($G_{\text{bat}}$) | Comportamento Cinemático Resultante |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **Placa de Aço / Alumínio / Metal Liso** | **$1,00$** | $0,45$ | $0,30$ | **$0,15\text{ m/s}^2$** | $0,10\text{–}0,15$ | $1,00$ | Referência de ensaio laboratorial ($e = 0,56$ a $27\text{ m/s}$, $e = 0,50$ a $40\text{ m/s}$) |
| **Taco de Beisebol (*Wood / BBCOR Bat*)** | **$0,95\text{–}1,05$** | $0,55$ | $0,40$ | — | — | **$1,20\text{ – }1,40$** | Reproduz o ganho de até $+40\%$ de spin por deformação transversal (Kensrud et al. 2017) |
| **Concreto Rígido** | **$0,95$** | $0,60$ | $0,45$ | **$0,35\text{ m/s}^2$** | $0,30\text{–}0,35$ | $1,00$ | Quique firme ($e \approx 0,53$ a $27\text{ m/s}$) e forte aderência tangencial |
| **Madeira / Piso Indoor** | **$0,92$** | $0,50$ | $0,35$ | **$0,20\text{ m/s}^2$** | $0,20\text{–}0,25$ | $1,10$ | Quique ligeiramente amortecido ($e \approx 0,52$ a $27\text{ m/s}$) e rolamento longo |
| **Terra Compactada (*Infield Dirt / Clay*)** | **$0,55$** | $0,55$ | $0,40$ | **$0,80\text{ m/s}^2$** | $0,60\text{–}0,65$ | $1,00$ | Quique baixo típico de *groundball* ($e \approx 0,31$ a $27\text{ m/s}$) |
| **Grama Curta (*Outfield / Infield Grass*)** | **$0,35$** | $0,45$ | $0,35$ | **$1,50\text{ m/s}^2$** | $0,90\text{–}1,00$ | $1,00$ | Forte absorção vertical ($e \approx 0,20$ a $27\text{ m/s}$) e frenagem rápida |
| **Grama Alta (*Rough / Tall Grass*)** | **$0,25$** | $0,50$ | $0,40$ | **$2,50\text{ m/s}^2$** | $1,50$ | $1,00$ | Quique quase morto e parada muito curta |

---
