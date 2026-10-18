 Seção 8: Bola de Futsal (`futsal` — Tamanho 4 Adulto FIFA Quality Pro / CBFS e Categorias Menores Sub-13 / Sub-09 / Size 58)

> **Fontes Primárias Analisadas (100% Lidas):**
> - [`Processo de pesquisa - futsal.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/Processo%20de%20pesquisa%20-%20futsal.md)
> - [`1. Levantamento de características estáticas - futsal.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/1.%20Levantamento%20de%20caracter%C3%ADsticas%20est%C3%A1ticas%20-%20futsal.md)
> - [`2. Levantamento de movimento e comportamento físico - futsal.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/2.%20Levantamento%20de%20movimento%20e%20comportamento%20f%C3%ADsico%20-%20futsal.md)
> - [`3. Síntese em uma única bola de futsal.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/3.%20S%C3%ADntese%20em%20uma%20%C3%BAnica%20bola%20de%20futsal.md)
> - [`4. Funções e variáveis para o motor de física -  futsal.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/4.%20Fun%C3%A7%C3%B5es%20e%20vari%C3%A1veis%20para%20o%20motor%20de%20f%C3%ADsica%20-%20%20futsal.md)
> - [`outros/2-futsal.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/outros/2-futsal.md)
> - [`outros/3-futsal (fisica).md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/futsal/outros/3-futsal%20(fisica).md)

---

## 8.1. Envelope Regulamentar (FIFA Futsal Law 2 / CBFS 2026 e FIFA Quality Programme 2026) e Categorias Menores

A bola de futsal **não é uma bola de futebol de campo reduzida**: sua regulamentação exige quase a mesma massa da bola de campo Tamanho 5 ($400\text{–}440\text{ g}$ vs. $410\text{–}450\text{ g}$) concentrada em um volume muito menor ($C = 62\text{–}64\text{ cm}$ vs. $68\text{–}70\text{ cm}$) e com um **rebote vertical deliberadamente amortecido** ($50\text{–}65\text{ cm}$ em queda de $2,0\text{ m}$ vs. $135\text{–}155\text{ cm}$ no futebol de campo).

### A. Regulamento FIFA Futsal Law 2 (Versão Oficial CBFS 2025/2026) vs. Certificação *FIFA Quality Programme Testing Manual 2026* (Seção 4.2, p. 27)

| Parâmetro Normativo / Certificação | Lei 2 FIFA / CBFS (Adulto) `[NOR]` | **FIFA Quality Pro (2026)** `[NOR]` | **FIFA Quality (2026)** `[NOR]` | **FIFA Basic (2026)** `[NOR]` |
| :--- | :---: | :---: | :---: | :---: |
| **Circunferência ($C$)** | **$62,0\text{ – }64,0\text{ cm}$** | **$62,5\text{ – }63,5\text{ cm}$** | $62,0\text{ – }64,0\text{ cm}$ | $62,0\text{ – }64,0\text{ cm}$ |
| **Diâmetro Equivalente ($D_{\text{eq}} = C/\pi$)** `[DER]` | $19,74\text{ – }20,37\text{ cm}$ | **$19,89\text{ – }20,21\text{ cm}$** ($R \approx 99,5\text{–}101,1\text{ mm}$) | $19,74\text{ – }20,37\text{ cm}$ | $19,74\text{ – }20,37\text{ cm}$ |
| **Massa Inicial ($m$)** | **$400\text{ – }440\text{ g}$** | **$410\text{ – }430\text{ g}$** | $400\text{ – }440\text{ g}$ | $400\text{ – }440\text{ g}$ |
| **Pressão Interna ao Nível do Mar ($P$)** | **$0,6\text{ – }0,9\text{ atm}$** | **$0,6\text{ – }0,9\text{ bar}$** *(default de ensaio: **$0,60 \pm 0,01\text{ bar}$**)* | $0,6\text{ – }0,9\text{ bar}$ | $0,6\text{ – }0,9\text{ bar}$ |
| **Primeiro Rebote a $20\ ^\circ\text{C}$ (Queda de $2,00 \pm 0,01\text{ m}$ em placa de aço, 10 quedas/amostra)** | **$50\text{ – }65\text{ cm}$** ($\text{COR} \approx 0,500\text{–}0,570$) | **$55\text{ – }65\text{ cm}$** ($\text{COR} \approx 0,524\text{–}0,570$, centro **$0,55$**) | $50\text{ – }65\text{ cm}$ | $50\text{ – }65\text{ cm}$ |
| **Esfericidade (Desvio máx. em 16 pontos)** | — | **$\le 1,5\%$** | $\le 1,8\%$ | $\le 1,8\%$ |
| **Perda de Pressão (em $72\text{ h}$)** | — | **$\le 15\%$** | $\le 20\%$ | $\le 25\%$ |
| **Teste Exclusivo *Ball Roll* (Média de 3 bolas em rampa de $\sim 5^\circ$)** | — | **Desvio máx. $\le 5,0^\circ$** | $\le 7,5^\circ$ | $\le 7,5^\circ$ |
| **Fadiga ($2\,000$ disparos a $50 \pm 1\text{ km/h}$ contra placa de aço)** | — | $\Delta C \le 1,0\text{ cm}$; Esfericidade $\le 1,5\%$; $\Delta P \le 0,1\text{ bar}$; costuras/válvula intactas | $\Delta C \le 1,0\text{ cm}$; Esfericidade $\le 1,8\%$; $\Delta P \le 0,1\text{ bar}$ | — |

> [!NOTE]
> **Distinção Metodológica do Teste *Ball Roll*:** O ensaio *Ball Roll* é exclusivo de futsal no manual FIFA 2026 e mede o **desvio angular lateral da trajetória** ($\le 5^\circ$ no Quality Pro) após descer uma rampa de $\sim 5^\circ$ para verificar simetria/balanceamento de massa; ele **não mede** momento de inércia ($I$) nem coeficiente de resistência ao rolamento ($C_{rr}$).

### B. Categorias Menores Oficiais no Brasil (CBFS 2026) e Tamanho 58 Europeu

| Categoria / Classe | Massa ($m$) | Circunferência ($C$) | Diâmetro Equivalente ($D_{\text{eq}} = C/\pi$) `[DER]` | Raio Equivalente ($R$) `[DER]` |
| :--- | :---: | :---: | :---: | :---: |
| **CBFS Adulto a Sub-14 (Tamanho 4 / 62)** | **$400\text{ – }440\text{ g}$** | **$62,0\text{ – }64,0\text{ cm}$** | $19,74\text{ – }20,37\text{ cm}$ | $98,7\text{ – }101,9\text{ mm}$ |
| **Variante Comercial Europeia `Size 58` (ex.: Joma Pentaforce 58)** | **$380\text{ – }400\text{ g}$** | **$57,0\text{ – }59,0\text{ cm}$** | $18,14\text{ – }18,78\text{ cm}$ | $90,7\text{ – }93,9\text{ mm}$ |
| **CBFS Sub-13 a Sub-10** | **$350\text{ – }380\text{ g}$** | **$55,0\text{ – }58,0\text{ cm}$** | $17,51\text{ – }18,46\text{ cm}$ | $87,5\text{ – }92,3\text{ mm}$ |
| **CBFS Sub-09 a Sub-07** | **$300\text{ – }330\text{ g}$** | **$52,0\text{ – }55,0\text{ cm}$** | $16,55\text{ – }17,51\text{ cm}$ | $82,8\text{ – }87,5\text{ mm}$ |

---

## 8.2. Catálogo de Bolas Comerciais e Espécimes Experimentais Identificados (Estática e Estrutura)

As fichas técnicas comerciais e os estudos acadêmicos revelam que **cada fabricante atinge o baixo rebote regulamentar ($50\text{–}65\text{ cm}$) por uma arquitetura multicamada diferente**, e nenhum modelo comercial publicado divulga medição direta de momento de inércia ($I$) ou densidade individual de todas as camadas:

| Modelo Comercial / Espécime e Identificador Exato | Tamanho | Massa ($m$) e Circunferência ($C$) | Pressão Declarada ($P$) | Painéis e União | Cobertura, Camadas Internas e Espessuras Publicadas | Câmara (*Bladder*) e Válvula | Nível de Evidência e Observações |
| :--- | :---: | :---: | :---: | :---: | :--- | :--- | :--- |
| **Penalty Max 1000 XXVI Profissional FIFA** (`Ref. 7909342787842`) | Único (Adulto FQP Pro) | $410\text{–}430\text{ g}$<br>$62,5\text{–}63,5\text{ cm}$ | **"8–9 libras"** ($\approx 0,55\text{–}0,62\text{ bar}$ `[DER]`) | **14 painéis** (`TERMOTEC` + dupla colagem, $0\%$ abs. água) | Laminado **PU PRO** + camada amortecedora interna **EVACEL** + reforço **TERMOFIXO** ($3\,000\text{ m}$ de fios sintéticos multiaxiais + tratamento térmico c/ borracha natural) | **Câmara 6D** de borracha butílica (6 discos simétricos) + Cápsula SIS | `[FAB]` / FIFA Quality Pro & CBFS (espessuras/MOI: `NI`) |
| **Kipsta / Decathlon Futsal FIFA Quality Pro** (`Ref. 8756712`) | Size 4 (FQP Pro) | $410\text{–}430\text{ g}$ (nominal $420\text{ g}$)<br>$62,5\text{–}63,5\text{ cm}$ | FQP Pro ($0,6\text{–}0,9\text{ bar}$) | **12 painéis** termocolados sem costura | Casca **60% PU + 40% EVA**; enchimento/forro **100% poliéster** | Câmara $\approx 80\%$ butil: **19,5% borracha sintética + 39% dry rubber + 16,5% bromobutil + 25% negro de fumo** | `[FAB]` + `[FAB-LAB]`: testada com **$5\,000$ impactos a $50\text{ km/h}$** ($13,89\text{ m/s}$) a $2,5\text{ m}$ contra rampa de concreto |
| **Select Futsal Super TB v22 (2022)** (`SKU 1480050603`) | Senior / Size 4 (FQP Pro) | $410\text{–}430\text{ g}$<br>$62,5\text{–}63,5\text{ cm}$ | FQP Pro | **32 painéis** termocolados | PU exclusivo com estrutura **3D diamond** (otimiza atrito bola–calçado) + *"strong foam lining"* | Câmara de **butil especialmente desenvolvida** + válvula *Double-Lock* | `[FAB]` / FIFA Quality Pro |
| **Molten 4800 Series Futsal — AFC Game Ball** | Size 4 | `NI` na página localizada | Seguir pressão impressa | Costurada à mão | Cobertura de **PU premium** + **laminação de 4 camadas** | Câmara de **butil** | `[FAB]`: declarada explicitamente como **"Low bounce ball"** |
| **Joma Pentaforce Profissional Verde (Brasil)** (`Ref. J401494317`) | Adulto (62–64 cm) | $400\text{–}440\text{ g}$<br>$62,0\text{–}64,0\text{ cm}$ | **"6 libras"** ($\approx 0,414\text{ bar}$ `[DER]`, divergência doc.) | **17 gomos** | **PU Advanced Hi-Tech de $1,2\text{ mm}$** + espuma **EPDM Thick & Deep Backing de $5,0\text{ mm}$** + **1 camada de tecido tratado 100% PES** | Câmara **Butil Winding Taiwan + espuma PU Hi-Tech**, válvula *Air Lock* | `[FAB]`: **melhor ficha comercial com espessuras radiais parciais ($1,2\text{ mm PU} + 5,0\text{ mm EPDM}$)** |
| **Joma Pentaforce Catálogo 2025** (`Código 401494` — Size 62 e Size 58) | **Size 62** vs. **Size 58** | *Size 62:* $400\text{–}440\text{ g}$, $62\text{–}64\text{ cm}$<br>*Size 58:* **$380\text{–}400\text{ g}$, $57\text{–}59\text{ cm}$** | **$0,6\text{ bar}$** | **17 painéis** (*Hybrid*) | **65% PU / 35% PES**; cobertura PU de **$1,0\text{ mm}$** (catálogo 2025) / **$1,2\text{ mm}$** (catálogo 2024); *"Distortion 3,0 mm"* (não é espessura!) | *Thread-wound butyl stuffed bladder* | `[FAB/Catálogo]`: demonstra que `Size 62` e `Size 58` jamais devem ser fundidos |
| **Joma Top 5 Oficial RFEF** (`23/24 Ref. 401097AC001A` vs. `2024` vs. `2025/26`) | Size 62 (e T58 em 23/24–24) | *23/24 e 24:* $410\text{–}430\text{ g}$<br>*25/26:* $400\text{–}440\text{ g}$ | FIFA Quality | *23/24 e 2024:* **20 painéis** termosselados<br>*2025/26:* **12 painéis** *embossed* | *23/24:* microfibra PU + **5 camadas internas** (40% PU + 20% EPDM + 20% PES + 20% PU). *2024:* imprime "20% PU + 40% PU Foam + 40% EPDM Foam + 20% PES = 120%" (erro editorial mantido). *25/26:* PU microfibra + camadas absorventes | Câmara interna de retenção de ar/forma | `[FAB]`: comprova mudança estrutural real entre gerações (20 painéis $\to$ 12 painéis) |
| **Nike Futsal Pro** (`Estilo FJ5549-100`) | Oficial Futsal | Números `NI` na página | `NI` | **12 painéis** costurados à máquina | Superfície texturizada; composição global: **60% borracha, 15% PU, 13% poliéster, 12% EVA** | `NI` | `[FAB]`: declara que o design menor e mais pesado reduz o ressalto |
| **Adidas Conext15 Futsal Size 4** (*Peacock et al. 2017*) | Size 4 (FIFA Approved) | **$0,420\text{ kg}$** (`[EXP-exato]`) | **$73,5\text{ kPa}$** ($0,735\text{ bar}$, ponto médio impresso) | `NI` no artigo | `NI` (não transferir da Adidas Beau Jeu size 5 de campo!) | `NI` | **`[EXP-exato]`**: única bola com modelo comercial exato e ensaio mecânico completo de impacto |
| **Adidas FIFA Standard Size 4** (*Dattu et al. 2018* — modelo `NI`) | Size 4 | $D = 200\text{ mm}$ `[EXP]`; modelo FEM usa $m = 0,341\text{ kg}$ `[FEM]` | `NI` | Modelo FEM usa 12 pent. + 20 hex. | Hipótese FEM (`[FEM]`, não medida!): casca oca de **$3,0\text{ mm}$**; simula IIR ($\rho = 920\text{ kg/m}^3, E = 2\text{ MPa}, \nu = 0,48$) vs. NR ($\rho = 940\text{ kg/m}^3, E = 4\text{ MPa}, \nu = 0,48$) | — | `[EXP-gen]` / `[FEM]`: Tabela I imprime $V = 0,355\text{ m}^3, \rho = 0,961\text{ kg/m}^3$ (erro de unidade/escala no artigo; jamais usar como densidade real) |

---

## 8.3. Comportamento Dinâmico Experimental (Chute Mecânico, Queda por Velocidade, Pressão e Rolamento)

### A. Dinâmica de Impacto Pé–Bola e Assimetria Compressão vs. Reformação (`Peacock et al. 2017` — Adidas Conext15 Size 4)
Cinco impactos centrais com membro mecânico de chute (*instep kick*) a **$v_{\text{pé}} = 16,7 \pm 0,02\text{ m/s}$** contra a **Adidas Conext15 Futsal Size 4** ($m = 0,42\text{ kg}$, $P = 73,5\text{ kPa}$, câmera de alta velocidade a **$4\,000\text{ Hz}$**):
- **Coeficiente de Restituição Efetivo no Chute ($\text{COR}_{\text{pé-bola}}$):** **$0,51 \pm 0,01$** `[EXP-exato]` *(nota: específico da interação pé mecânico–bola a $16,7\text{ m/s}$ e $73,5\text{ kPa}$, distinto do ensaio vertical em placa de aço)*.
- **Velocidade de Saída da Bola ($v_{\text{out}}$):** **$19,8 \pm 0,1\text{ m/s}$** ($\approx 71,3\text{ km/h}$) `[EXP-exato]`.
- **Duração do Contato ($t_c$):** **$10,6 \pm 0,1\text{ ms}$** ($0,0106\text{ s}$) `[EXP-exato]`.
- **Deformação Dinâmica Máxima ($\delta_{\max}$):** **$5,2 \pm 0,1\text{ cm}$** ($52\text{ mm} = 0,052\text{ m}$) `[EXP-exato]`.
- **Força Média Global durante o Contato:** **$789 \pm 10\text{ N}$** `[EXP-exato]`.
- **Assimetria Severa entre Deformação e Reformação (Evidência Direta de Amortecimento Interno):**
  - **Fase de Deformação (Compressão):** Força reportada **$F_{\text{def}} = 1\,137 \pm 19\text{ N}$**, produzindo incremento de velocidade **$\Delta v_{\text{def}} = 13,1 \pm 0,2\text{ m/s}$** `[EXP-exato]`;
  - **Fase de Reformação (Restituição):** Força reportada cai para menos da metade, **$F_{\text{ref}} = 488 \pm 27\text{ N}$**, produzindo incremento de velocidade de apenas **$\Delta v_{\text{ref}} = 6,7 \pm 0,3\text{ m/s}$** `[EXP-exato]`.
  - **Rigidez Secante Equivalente Derivada (`[DER]`):**
    $$k_{\text{eff}} \approx \frac{F_{\text{def}}}{\delta_{\max}} = \frac{1\,137\text{ N}}{0,052\text{ m}} \approx 21\,865\text{ N/m} \approx \mathbf{22\,000\text{ N/m}}$$

### B. Queda Acentuada do COR com a Velocidade de Impacto (`Syed Shazali et al. 2021` — Adidas FIFA-Standard Size 4)
Ensaios de queda livre vertical (5 repetições por altura, câmera Sony a $1\,000\text{ fps}$, ImageJ + sensor SparkVue) de uma bola Adidas FIFA-standard Size 4 ($m = 420\text{ g}$, modelo comercial não informado) contra **placa de aço rígida de $1,5\text{ mm}$**:

| Altura de Queda ($h$) | Velocidade Incidente Ideal ($v_n = \sqrt{2gh}$) `[DER]` | Deformação Normal Filmada ($\delta_n$) `[EXP-gen]` | Expansão / Deformação Tangencial `[EXP-gen]` | $\text{COR}$ Medido ($e$) `[EXP-gen]` | Energia Normal Recuperada ($\approx e^2$) `[DER]` | Energia Normal Perdida ($\approx 1 - e^2$) `[DER]` |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **$0,50\text{ m}$** | $\approx \mathbf{3,13\text{ m/s}}$ | **$2,065\text{ mm}$** | $3,278\text{ mm}$ | **$0,5448$** | **$29,7\%$** | **$70,3\%$** |
| **$1,00\text{ m}$** | $\approx \mathbf{4,43\text{ m/s}}$ | **$3,010\text{ mm}$** | $4,026\text{ mm}$ | **$0,4538$** | **$20,6\%$** | **$79,4\%$** |
| **$1,50\text{ m}$** | $\approx \mathbf{5,42\text{ m/s}}$ | **$3,874\text{ mm}$** | $7,142\text{ mm}$ | **$0,3812$** | **$14,5\%$** | **$85,5\%$** |

> **Conclusão Física Decisiva:** Na bola de futsal, $v_{\text{impacto}} \uparrow \implies \delta_{\max} \uparrow \implies e \downarrow$ de forma dramática (dissipando de $70,3\%$ a $85,5\%$ da energia cinética normal!).

### C. Influência da Pressão Interna na Sequência de Rebotes (`Bjelica et al. 2018`) e Chute com Bola Parada vs. Rolando (`Barbieri et al. 2010`)
1. **Pressão Interna × 4 Rebotes Sucessivos (`Bjelica et al. 2018`):**
   - Bola de futsal sênior licenciada ($m = 0,41\text{ kg}$, $R = 0,1025\text{ m}$, $C = 0,644\text{ m}$), largada de **$9,0\text{ m}$** sobre superfície plana sólida em 4 níveis de pressão (reduções sucessivas de $5\%$: $0,6500 \to 0,6175 \to 0,5865 \to 0,5575$, câmera a $50\text{ fps}$):
     - A **$0,6500$**: 1º rebote **$2,52\text{ m}$** $\to$ 2º **$1,26\text{ m}$** $\to$ 3º **$0,80\text{ m}$** $\to$ 4º **$0,55\text{ m}$**;
     - A **$0,6175$**: 1º rebote **$1,34\text{ m}$** $\to$ 2º **$0,38\text{ m}$** $\to$ 3º **$0,21\text{ m}$** $\to$ 4º **$0\text{ m}$**;
     - A **$0,5575$**: 1º rebote **$1,26\text{ m}$** $\to$ 2º **$0,34\text{ m}$** $\to$ 3º **$0,25\text{ m}$** $\to$ 4º **$0,08\text{ m}$**.
   - Apesar de limitações metodológicas na tabela de coeficientes do artigo (e de um outlier de $1,17\text{ m}$ no 3º rebote a $0,5865$), o experimento comprova que **reduzir apenas $5\%\text{ a }14\%$ da pressão interna derruba drasticamente a altura dos rebotes sucessivos**.
2. **Velocidade de Chute com Bola Parada vs. Bola Rolando (`Barbieri et al. 2010` — UNESP):**
   - Dez atletas executando 5 chutes máximos em cada condição atingiram **$24,2 \pm 2,2\text{ m/s}$** ($\approx 87,1\text{ km/h}$) com bola inicialmente parada e **$23,8 \pm 2,7\text{ m/s}$** ($\approx 85,7\text{ km/h}$) com bola inicialmente rolando — estabelecendo o teto realista de velocidade de chute humano no futsal ($\sim 24\text{ m/s}$) e demonstrando que não se deve aplicar bônus artificiais de velocidade no gameplay apenas porque a bola já estava rolando.

---

## 8.4. Síntese Canônica em Uma Única Bola de Futsal (`FutsalBallPhysics`)

### A. Tabela Canônica de Parâmetros (`FutsalBallPhysics` — Tamanho 4 Profissional Representativa)

| Parâmetro no Motor | Valor Recomendado | Unidade | Faixa Observada / Referência | Classificação de Evidência |
| :--- | :---: | :---: | :--- | :--- |
| **Massa (`mass`)** | **$0,420$** | $\text{kg}$ | $0,400\text{–}0,440\text{ kg}$ (FIFA Quality Pro: $0,410\text{–}0,430\text{ kg}$; Conext15: $0,420\text{ kg}$) | `BASEADO EM DADOS` |
| **Raio (`radius`)** | **$0,1003$** | $\text{m}$ | Circunferência central $63,0\text{ cm} \implies R = \frac{0,63}{2\pi} \approx 0,10027\text{ m}$ (Pro: $0,0995\text{–}0,1011\text{ m}$) | `DERIVADO` |
| **Momento de Inércia (`inertia` $I$)** | **$0,00265$** | $\text{kg}\cdot\text{m}^2$ | Limite esfera maciça $0,00169$ a casca fina $0,00282\text{ kg}\cdot\text{m}^2$ ($\alpha = \frac{I}{mR^2} \approx \mathbf{0,627}$) | `APROXIMAÇÃO PARA JOGO` |
| **Pressão Nominal (`nominalPressure` $P_0$)** | **$70\,000$** ($70\text{ kPa} = 0,70\text{ bar}$) | $\text{Pa}$ (gauge) | Faixa FIFA $60\text{–}90\text{ kPa}$; Conext15 medida a $73,5\text{ kPa}$ | `BASEADO EM DADOS` |
| **Rigidez Efetiva de Referência (`stiffness` $k_0$)** | **$22\,000$** | $\text{N/m}$ | $\approx 21\,865\text{ N/m}$ derivado de $1\,137\text{ N} / 0,052\text{ m}$ na Conext15 (Peacock et al. 2017) | `DERIVADO` |
| **Deformação Típica no Piso (`typicalCompression`)** | **$0,025$** ($25\text{ mm}$) | $\text{m}$ | $2\text{–}8\text{ mm}$ toque leve; $15\text{–}30\text{ mm}$ quique normal; $30\text{–}50\text{ mm}$ chute forte | `DERIVADO / APROX.` |
| **Deformação Máxima (`maxCompression`)** | **$0,055$** ($55\text{ mm}$) | $\text{m}$ | Conext15 medida em chute forte: $0,052 \pm 0,001\text{ m}$ ($52\text{ mm}$) | `BASEADO EM DADOS` |
| **COR Nominal (`corNominal`, queda de $2\text{ m} \implies 6,3\text{ m/s}$)** | **$0,55$** | — | Rebote FIFA Quality Pro $55\text{–}65\text{ cm}$ de $2,0\text{ m} \implies e \in [0,524, \; 0,570]$ | `BASEADO + SÍNTESE` |
| **COR por Faixa de Velocidade Normal ($|v_n|$)** | **$0,60 \to 0,55 \to 0,45$** | — | Baixa ($0\text{–}2\text{ m/s}$): $0,59\text{–}0,60$; Média ($4\text{–}6,3\text{ m/s}$): $0,55\text{–}0,57$; Alta ($10\text{–}30+\text{ m/s}$): $0,52\text{–}0,45$ | `BASEADO + SÍNTESE` |
| **Razão de Amortecimento Equivalente (`dampingRatio` $\zeta$)** | **$0,19$** | — | Derivado de $e \approx 0,55$ ($\zeta = \frac{-\ln e}{\sqrt{\pi^2 + (\ln e)^2}}$) | `DERIVADO` |
| **Amortecimento de Contato Equivalente (`damping` $c$)** | **$36,0$** | $\text{N}\cdot\text{s/m}$ | $c = 2\zeta\sqrt{k m} \approx 36\text{ N}\cdot\text{s/m}$ (faixa $31\text{–}47\text{ N}\cdot\text{s/m}$; não duplicar c/ COR!) | `DERIVADO` |
| **Duração de Contato Típica (`nominalContactTime` $t_c$)** | **$0,011$** ($11\text{ ms}$) | $\text{s}$ | Conext15 medida: **$10,6 \pm 0,1\text{ ms}$** (faixa prática $8\text{–}15\text{ ms}$) | `BASEADO EM DADOS` |
| **Atrito Estático Padrão (`staticFriction` $\mu_s$)** | **$0,60$** | — | Baseline em piso de PU esportivo seco ($0,52\text{ a }0,75$ conforme piso) | `APROXIMAÇÃO PARA JOGO` |
| **Atrito Cinético Padrão (`kineticFriction` $\mu_k$)** | **$0,45$** | — | Baseline em piso de PU esportivo seco ($0,38\text{ a }0,58$ conforme piso) | `APROXIMAÇÃO PARA JOGO` |
| **Resistência ao Rolamento (`rollingResistance` $C_{rr}$)** | **$0,035$** | — | Faixa $0,029\text{–}0,050$ conforme piso | `APROXIMAÇÃO PARA JOGO` |
| **Desaceleração de Rolamento (`rollingDeceleration` $a_{\text{roll}}$)** | **$0,35$** ($\approx 0,343$) | $\text{m/s}^2$ | $a_{\text{roll}} = C_{rr} g$ (a $5\text{ m/s}$ para em $\sim 14,3\text{ s}$ / $35,7\text{ m}$ sem obstáculos) | `APROXIMAÇÃO PARA JOGO` |
| **Coeficiente de Arrasto (`referenceCd` $C_D$)** | **$0,30$** (LUT $0,42 \to 0,25$) | — | LUT por velocidade: $0\text{ m/s} \to 0,42$; $5 \to 0,40$; $10 \to 0,34$; $15 \to 0,30$; $25 \to 0,26$; $35 \to 0,25$ | `APROXIMAÇÃO PARA JOGO` |
| **Sustentação Magnus (`maxCl` $C_L(S)$)** | **$C_L(S) = 0,25\tanh(4S)$** | — | Usa spin perpendicular $\vec{\omega}_\perp = \vec{\omega} - (\vec{\omega}\cdot\hat{v})\hat{v}$ e $S = \frac{|\vec{\omega}_\perp|R}{v}$ (satura em $0,25$) | `APROXIMAÇÃO PARA JOGO` |
| **Decaimento de Spin no Ar (`airSpinDecay` $\lambda_{\text{air}}$)** | **$0,10$** (ou $0,04 + 0,004 v$) | $\text{s}^{-1}$ | $\tau = 10\text{ s}$ (perde $\sim 9,5\%$ do spin em $1\text{ s}$ de voo) | `APROXIMAÇÃO PARA JOGO` |
| **Decaimento de Spin Axial no Piso (`axialSpinDecay` $\lambda_{\text{axial}}$)** | **$1,5$** | $\text{s}^{-1}$ | Dissipa apenas o giro "pião" $\vec{\omega}_{\text{axial}} = (\vec{\omega}\cdot\hat{n})\hat{n}$ ($1,2\text{ a }2,0\text{ s}^{-1}$) | `APROXIMAÇÃO PARA JOGO` |

---

## 8.5. Implementação Completa em Rust (14 Sistemas de Movimento, Colisão, Pressão, Rolamento e Matriz de Pisos)

### A. Código Rust Completo do Módulo `futsal_physics.rs`

```rust
use bevy::prelude::*;

/// Categorias e variantes de bola de futsal suportadas pelo motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FutsalBallPreset {
    /// Síntese Canônica Adulto Profissional (FIFA Quality Pro / CBFS Adulto a Sub-14): 420 g, R = 0.1003 m
    AdultProSize4,
    /// Variante Europeia Size 58 (ex.: Joma Pentaforce 401494 Size 58): 390 g, C = 58 cm (R = 0.0923 m)
    YouthSize58,
    /// CBFS Sub-13 a Sub-10: 365 g, C = 56.5 cm (R = 0.0899 m)
    CbfsSub13,
    /// CBFS Sub-09 a Sub-07: 315 g, C = 53.5 cm (R = 0.0851 m)
    CbfsSub09,
}

/// Parâmetros físicos permanentes da bola de futsal (`FutsalBallPhysics`).
#[derive(Resource, Debug, Clone)]
pub struct FutsalBallPhysics {
    pub preset: FutsalBallPreset,
    pub mass: f32,                 // 0.420 kg
    pub radius: f32,               // 0.1003 m
    pub inertia: f32,              // 0.00265 kg*m^2 (alpha ~ 0.627)
    pub nominal_pressure: f32,     // 70_000.0 Pa gauge (70 kPa = 0.70 bar)
    pub pressure: f32,             // 70_000.0 Pa gauge
    pub stiffness: f32,            // 22_000.0 N/m
    pub damping: f32,              // 36.0 N*s/m
    pub damping_ratio: f32,        // 0.19
    pub typical_compression: f32,  // 0.025 m (25 mm)
    pub max_compression: f32,      // 0.055 m (55 mm)
    pub nominal_contact_time: f32, // 0.011 s (11 ms)
    pub static_friction: f32,      // 0.60
    pub kinetic_friction: f32,     // 0.45
    pub rolling_resistance: f32,   // 0.035
    pub rolling_deceleration: f32, // 0.35 m/s^2
    pub reference_cd: f32,         // 0.30
    pub max_cl: f32,               // 0.25
    pub air_spin_decay: f32,       // 0.10 s^-1
    pub gravity: f32,              // 9.81 m/s^2
}

impl Default for FutsalBallPhysics {
    fn default() -> Self {
        Self::from_preset(FutsalBallPreset::AdultProSize4)
    }
}

impl FutsalBallPhysics {
    pub fn from_preset(preset: FutsalBallPreset) -> Self {
        let mut cfg = Self {
            preset,
            mass: 0.420,
            radius: 0.1003,
            inertia: 0.00265,
            nominal_pressure: 70_000.0,
            pressure: 70_000.0,
            stiffness: 22_000.0,
            damping: 36.0,
            damping_ratio: 0.19,
            typical_compression: 0.025,
            max_compression: 0.055,
            nominal_contact_time: 0.011,
            static_friction: 0.60,
            kinetic_friction: 0.45,
            rolling_resistance: 0.035,
            rolling_deceleration: 0.35,
            reference_cd: 0.30,
            max_cl: 0.25,
            air_spin_decay: 0.10,
            gravity: 9.81,
        };

        match preset {
            FutsalBallPreset::AdultProSize4 => {}
            FutsalBallPreset::YouthSize58 => {
                cfg.mass = 0.390;
                cfg.radius = 0.0923;
                cfg.pressure = 60_000.0;
                cfg.inertia = 0.627 * cfg.mass * cfg.radius * cfg.radius;
            }
            FutsalBallPreset::CbfsSub13 => {
                cfg.mass = 0.365;
                cfg.radius = 0.0899;
                cfg.inertia = 0.627 * cfg.mass * cfg.radius * cfg.radius;
            }
            FutsalBallPreset::CbfsSub09 => {
                cfg.mass = 0.315;
                cfg.radius = 0.0851;
                cfg.inertia = 0.627 * cfg.mass * cfg.radius * cfg.radius;
            }
        }
        cfg
    }
}

/// Estado dinâmico instantâneo da bola de futsal (`FutsalBallState`).
#[derive(Component, Debug, Clone)]
pub struct FutsalBallState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub orientation: Quat,
    pub angular_velocity: Vec3,
    pub pressure: f32,
    pub compression: f32,
    pub grounded: bool,
    pub rolling: bool,
    pub slipping: bool,
    pub rolling_stable_ticks: u32,
    pub contact_normal: Option<Vec3>,
    pub contact_surface: Option<FutsalSurfacePhysics>,
}

/// Propriedades tribológicas e de amortecimento de cada piso de quadra (`SurfacePhysics`).
#[derive(Debug, Clone, Copy)]
pub struct FutsalSurfacePhysics {
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub rolling_resistance: f32,
    pub rolling_deceleration: f32,
    pub restitution_scale: f32,
    pub axial_spin_decay: f32,
}

/// LUT de restituição normal dependente da velocidade (`COR_BY_SPEED`).
pub const FUTSAL_COR_BY_SPEED_LUT: [(f32, f32); 7] = [
    (0.0, 0.60),
    (2.0, 0.59),
    (4.0, 0.57),
    (6.3, 0.55), // Queda regulamentar de 2.0 m -> v_n = 6.26 m/s -> COR = 0.55 (rebote ~60 cm)
    (10.0, 0.52),
    (20.0, 0.48),
    (30.0, 0.45),
];

/// LUT de coeficiente de arrasto aerodinâmico (`dragCoefficient(speed)`).
pub const FUTSAL_CD_BY_SPEED_LUT: [(f32, f32); 6] = [
    (0.0, 0.42),
    (5.0, 0.40),
    (10.0, 0.34),
    (15.0, 0.30),
    (25.0, 0.26),
    (35.0, 0.25),
];

#[inline]
pub fn lookup_futsal_lut<const N: usize>(lut: &[(f32, f32); N], x: f32) -> f32 {
    if x <= lut[0].0 {
        return lut[0].1;
    }
    if x >= lut[N - 1].0 {
        return lut[N - 1].1;
    }
    for w in lut.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x >= x0 && x <= x1 {
            let t = (x - x0) / (x1 - x0).max(1e-6);
            return y0 + t * (y1 - y0);
        }
    }
    lut[N - 1].1
}

/// 1. COR dependente da velocidade normal (`restitutionBySpeed`).
#[inline]
pub fn restitution_by_speed(normal_speed: f32) -> f32 {
    lookup_futsal_lut(&FUTSAL_COR_BY_SPEED_LUT, normal_speed.abs())
}

/// 2. Rigidez dependente da pressão interna (`stiffnessByPressure`): k(P) = 22000 * (P / 70000)^0.65.
#[inline]
pub fn stiffness_by_pressure(cfg: &FutsalBallPhysics, pressure_pa: f32) -> f32 {
    let q = (pressure_pa / cfg.nominal_pressure).max(0.1);
    cfg.stiffness * q.powf(0.65)
}

/// 3. Correção do COR pela pressão interna (`corByPressure`): clamp(cor + 0.20 * (q - 1), 0.35, 0.65).
#[inline]
pub fn cor_by_pressure(base_cor: f32, pressure_pa: f32, nominal_pressure_pa: f32) -> f32 {
    let q = pressure_pa / nominal_pressure_pa.max(1.0);
    (base_cor + 0.20 * (q - 1.0)).clamp(0.35, 0.65)
}

/// 4. Estimativa analítica de compressão máxima (`estimateCompression`): x = |vn| * sqrt(m_eff / k).
#[inline]
pub fn estimate_futsal_compression(
    normal_speed: f32,
    effective_mass: f32,
    stiffness: f32,
    max_compression: f32,
) -> f32 {
    let x = normal_speed.abs() * (effective_mass / stiffness.max(1.0)).sqrt();
    x.min(max_compression)
}

/// 5. Aplicação universal de impulso em ponto arbitrário (`applyImpulseAtPoint`):
/// Resolve chutes centralizados/efeito, cabeçadas, máquinas e colisões com objetos.
#[inline]
pub fn apply_impulse_at_point(
    ball: &mut FutsalBallState,
    physics: &FutsalBallPhysics,
    impulse: Vec3,
    point_from_center: Vec3,
) {
    ball.velocity += impulse / physics.mass;
    let angular_impulse = point_from_center.cross(impulse);
    ball.angular_velocity += angular_impulse / physics.inertia;
}

/// 6. Resolução da colisão normal (`solveNormalCollision`).
pub fn solve_normal_collision(
    ball: &mut FutsalBallState,
    physics: &FutsalBallPhysics,
    normal: Vec3,
    surface: &FutsalSurfacePhysics,
) -> f32 {
    let vn = ball.velocity.dot(normal);
    if vn >= 0.0 {
        return 0.0;
    }

    // Evita micro-quiques quando a velocidade normal é desprezível
    let mut e = if vn.abs() < 0.12 {
        0.0
    } else {
        let base_e = restitution_by_speed(vn);
        let p_e = cor_by_pressure(base_e, ball.pressure, physics.nominal_pressure);
        (p_e * surface.restitution_scale).clamp(0.0, 0.70)
    };

    // Atualiza deformação visual sem aplicar dupla dissipação na velocidade
    let k_eff = stiffness_by_pressure(physics, ball.pressure);
    let comp = estimate_futsal_compression(vn, physics.mass, k_eff, physics.max_compression);
    ball.compression = ball.compression.max(comp);

    let normal_impulse = -(1.0 + e) * physics.mass * vn;
    ball.velocity += normal * (normal_impulse / physics.mass);
    normal_impulse
}

/// 7. Resolução do contato oblíquo, transição Slip -> Stick e transferência de spin (`solveTangentialContact`).
pub fn solve_tangential_contact(
    ball: &mut FutsalBallState,
    physics: &FutsalBallPhysics,
    surface: &FutsalSurfacePhysics,
    normal: Vec3,
    normal_impulse: f32,
) {
    if normal_impulse <= 0.0 {
        return;
    }

    let r = -normal * physics.radius;
    let vc = ball.velocity + ball.angular_velocity.cross(r);
    let vn = normal * vc.dot(normal);
    let vt = vc - vn;
    let slip_speed = vt.length();

    if slip_speed < 0.001 {
        ball.slipping = false;
        return;
    }

    let denom = (1.0 / physics.mass) + (physics.radius * physics.radius) / physics.inertia;
    let j_stick = -vt / denom;

    let j_t = if j_stick.length() <= surface.static_friction * normal_impulse {
        // Stick: elimina escorregamento e acopla rotação
        ball.slipping = false;
        j_stick
    } else {
        // Slip: limitado pelo atrito cinético de Coulomb
        ball.slipping = true;
        -(vt / slip_speed) * (surface.kinetic_friction * normal_impulse)
    };

    ball.velocity += j_t / physics.mass;
    let angular_impulse = r.cross(j_t);
    ball.angular_velocity += angular_impulse / physics.inertia;
}

/// 8. Resistência ao rolamento (`applyRollingResistance`), sincronização suave v <-> omega
/// (`enforceRollingConstraint`) e decaimento separado do spin axial no chão (`decayGroundAxialSpin`).
pub fn update_futsal_ground_rolling(
    ball: &mut FutsalBallState,
    physics: &FutsalBallPhysics,
    surface: &FutsalSurfacePhysics,
    normal: Vec3,
    dt: f32,
) {
    let r = -normal * physics.radius;
    let vc = ball.velocity + ball.angular_velocity.cross(r);
    let vn_scalar = vc.dot(normal);
    let vt = vc - normal * vn_scalar;

    // Histerese de alguns ticks para entrar em rolamento estável sem oscilações
    if vt.length() < 0.05 && vn_scalar.abs() < 0.15 {
        ball.rolling_stable_ticks = ball.rolling_stable_ticks.saturating_add(1);
    } else {
        ball.rolling_stable_ticks = 0;
    }
    ball.rolling = ball.rolling_stable_ticks >= 3;

    if !ball.rolling {
        return;
    }

    // 8a. Desaceleração de rolamento no plano do piso
    let ground_vel = ball.velocity - normal * ball.velocity.dot(normal);
    let speed = ground_vel.length();
    if speed < 0.05 {
        ball.velocity -= ground_vel;
    } else {
        let decel = surface.rolling_deceleration.max(surface.rolling_resistance * physics.gravity);
        let dv = speed.min(decel * dt);
        ball.velocity -= (ground_vel / speed) * dv;
    }

    // 8b. Sincronização suave da rotação de rolamento preservando o spin axial em torno da normal
    let v_plane = ball.velocity - normal * ball.velocity.dot(normal);
    let target_omega = normal.cross(v_plane) / physics.radius;
    let axial_spin = normal * ball.angular_velocity.dot(normal);
    let rolling_omega = ball.angular_velocity - axial_spin;
    let blend = 1.0 - (-20.0 * dt).exp();
    let synced_rolling_omega = rolling_omega.lerp(target_omega, blend);

    // 8c. Decaimento rápido apenas do giro tipo pião (spin axial em torno da normal da quadra)
    let decayed_axial = axial_spin * (-surface.axial_spin_decay * dt).exp();
    ball.angular_velocity = synced_rolling_omega + decayed_axial;
}

/// 9. Arrasto aerodinâmico (`dragForce`) e Sustentação de Magnus com remoção de gyrospin (`magnusForce`).
pub fn compute_futsal_aerodynamics(
    ball: &FutsalBallState,
    physics: &FutsalBallPhysics,
    air_density: f32,
    wind_velocity: Vec3,
) -> Vec3 {
    let vr = ball.velocity - wind_velocity;
    let speed = vr.length();
    if speed < 0.05 {
        return Vec3::ZERO;
    }

    let area = std::f32::consts::PI * physics.radius * physics.radius;
    let cd = lookup_futsal_lut(&FUTSAL_CD_BY_SPEED_LUT, speed);
    let f_drag = -vr * (0.5 * air_density * cd * area * speed);

    let spin_mag = ball.angular_velocity.length();
    if speed < 0.5 || spin_mag < 0.1 {
        return f_drag;
    }

    // Remove a componente de spin paralela à velocidade relativa do ar (gyrospin)
    let v_dir = vr / speed;
    let omega_parallel = v_dir * ball.angular_velocity.dot(v_dir);
    let omega_perp = ball.angular_velocity - omega_parallel;
    let s_perp = (omega_perp.length() * physics.radius) / speed;
    let cl = physics.max_cl * (4.0 * s_perp).tanh();

    let cross_val = ball.angular_velocity.cross(vr);
    let f_magnus = if cross_val.length_squared() > 1e-12 {
        cross_val.normalize() * (0.5 * air_density * cl * area * speed * speed)
    } else {
        Vec3::ZERO
    };

    f_drag + f_magnus
}
```

### B. Matriz de Pisos de Quadra para Futsal (`FutsalSurfacePhysics`)

| Piso / Superfície | `restitution_scale` | `static_friction` ($\mu_s$) | `kinetic_friction` ($\mu_k$) | `rolling_resistance` ($C_{rr}$) | `rolling_deceleration` ($a_{\text{roll}}$ em $\text{m/s}^2$) | `axial_spin_decay` ($\lambda_{\text{axial}}$ em $\text{s}^{-1}$) | Comportamento Tático e Físico na Quadra |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **PU Esportivo (*Polyurethane Indoor Court* — Padrão)** | **$1,00$** | **$0,60$** | **$0,45$** | **$0,035$** | **$0,35\text{ m/s}^2$** | **$1,5\text{ s}^{-1}$** | Quadra oficial moderna: quique controlado ($\text{COR} = 0,55$ a $6,3\text{ m/s}$), ótimo *grip* de passe e parada em $\sim 35,7\text{ m}$ a partir de $5\text{ m/s}$ |
| **Madeira Lisa / Taco Envernizado (*Hardwood*)** | **$0,98$** | **$0,55$** | **$0,40$** | **$0,029$** | **$0,28\text{ m/s}^2$** | **$1,2\text{ s}^{-1}$** | Piso clássico rápido: bola desliza um pouco mais no primeiro toque e conserva velocidade nos passes rasteiros longos |
| **PVC Esportivo Modular / Vinílico** | **$0,97$** | **$0,52$** | **$0,38$** | **$0,031$** | **$0,30\text{ m/s}^2$** | **$1,3\text{ s}^{-1}$** | Leve absorção vertical e transição rápida *slip $\to$ roll* |
| **Borracha (*Rubber Tartan / Ginásio Escolar*)** | **$0,85$** | **$0,75$** | **$0,58$** | **$0,050$** | **$0,50\text{ m/s}^2$** | **$2,0\text{ s}^{-1}$** | Quadra "presa" e amortecida: quique ainda mais baixo, forte conversão de spin no quique e frenagem rápida no rolamento |
| **Concreto / Cimento Alisado (*Outdoor / Street Futsal*)** | **$1,02$** | **$0,65$** | **$0,50$** | **$0,043$** | **$0,42\text{ m/s}^2$** | **$1,7\text{ s}^{-1}$** | Quique ligeiramente mais vivo e atrito elevado (compatível com ensaio Kipsta de $5\,000$ impactos em rampa de concreto) |
| **Quadra Molhada / Úmida** | **$0,95$** | **$0,30$** | **$0,22$** | **$0,022$** | **$0,22\text{ m/s}^2$** | **$0,8\text{ s}^{-1}$** | Forte perda de tração tangencial: passes rasteiros "espirram" mantendo *slip* prolongado sem converter em rolamento |

---
