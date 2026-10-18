# Arquitetura e Planejamento do Motor de Física de Bolas (`BallPhysicsEngine`)

> [!IMPORTANT]
> **Documento Vivo e Incremental:** Este documento consolida a arquitetura unificada do motor de física de bolas e os perfis paramétricos/funcionais de cada modalidade. Ele está sendo construído **uma bola por vez**, analisando integralmente todos os arquivos de pesquisa estática, dinâmica, síntese e funções de cada bola sem omitir nenhum dado experimental, normativo ou de modelagem.
>
> **Progresso de Análise:**
> - [x] **1. Bola de Futebol de Campo (`Futebol de campo`)** — *Análise completa dos 8 documentos (5 principais + 3 em `Outros/`) integrada.*
> - [x] **2. Futsal (`futsal`)** — *Análise completa dos 7 documentos (5 principais + 2 em `outros/`) integrada.*
> - [x] **3. Basquete (`Basquete`)** — *Análise completa dos 5 documentos integrada.*
> - [x] **4. Vôlei Indoor (`Volei indoor`)** — *Análise completa dos 9 documentos (5 principais + 4 em `outros/`) integrada.*
> - [x] **5. Vôlei de Praia (`Volei de praia`)** — *Síntese canônica e funções (`3.` e `4.`) integradas na Parte III.*
> - [x] **6. Tênis de Campo (`tenis de campo`)** — *Análise completa dos 6 documentos (5 principais + `outros/`) integrada.*
> - [x] **7. Tênis de Mesa / Ping-Pong (`ping-pong`)** — *Análise completa dos 8 documentos (5 principais + 3 em `outros/`) integrada.*
> - [x] **8. Golfe (`golfe`)** — *Análise completa dos 7 documentos (5 principais + 2 em `outros/`) integrada.*
> - [x] **9. Beisebol (`beisebol`)** — *Análise completa dos 8 documentos (5 principais + 3 em `Outros/`) integrada.*
> - [x] **10. Softbol (`sofball`)** — *Síntese canônica e funções (`3.` e `4.`) integradas na Parte III.*
> - [x] **11. Superball (`superball`)** — *Análise completa dos 4 documentos padronizados integrada.*

---

## Parte I — Princípios Fundamentais e Arquitetura Geral do Motor

A análise detalhada das **11 modalidades** (**Futebol de Campo**, **Futsal**, **Basquete**, **Vôlei Indoor**, **Vôlei de Praia**, **Tênis de Campo**, **Tênis de Mesa / Ping-Pong**, **Golfe**, **Beisebol**, **Softbol** e **Superball**) estabelece os pilares arquiteturais obrigatórios que o motor de física deve respeitar para todas as bolas:

### 1. Proibição de "Constantes Universais" para Propriedades Dinâmicas
Nenhuma bola real possui um único valor fixo de `COR`, `stiffness`, `Cd`, `Cl` ou `friction`. No motor:
- **Rigidez efetiva ($k$):** É função da pressão interna ($P$, quando pressurizada), da taxa/velocidade de impacto ($v_n$, ex.: endurecimento dinâmico de $21\text{ kN/m} \to 30\text{ kN/m}$ no tênis de campo, $1,2\text{ MN/m} \to 2,3\text{ MN/m}$ na bola sólida de golfe, $2,6\times 10^5\text{ N/m} \to 2,1\times 10^6\text{ N/m}$ na bola de beisebol enrolada em lã, ou $12\text{ kN/m} \to 23\text{ kN/m}$ na Superball de $26\text{ mm}$), da deformação não-linear ($F \propto \delta^{1,32}$ na Superball), do raio da esfera ($k_d \propto R$ em elastômeros maciços), da temperatura ($T$) e umidade relativa ($\text{RH}$), ou da rigidez flexural/membranar de casca ($E, t, R$) e orientação local do impacto.
- **Coeficiente de Restituição ($e$ / COR):** É função da velocidade normal de impacto ($v_n$, ex.: queda de $0,60 \to 0,40$ entre $5\text{ e }80\text{ m/s}$ no beisebol, ou manutenção de alta resiliência $e_n \approx 0,90 \to 0,75$ na Superball), da temperatura ($T$, ex.: $\Delta e / \Delta T = +0,002\ ^\circ\text{C}^{-1}$ no golfe) e da umidade relativa ($\Delta e / \Delta\text{RH} \approx -3,3\times 10^{-4}\text{ a }-5,4\times 10^{-4}/\%\text{RH}$ no beisebol), da pressão interna ($P$) ou do regime de flambagem/viscoelasticidade da casca, da superfície de contato (`SurfaceMaterial`) e da região de impacto.
- **Coeficiente de Arrasto ($C_D$):** É função do número de Reynolds ($Re$) ou diretamente da velocidade relativa ao ar ($v_{\text{air}}$) via *Lookup Table* (LUT) ou transição suave (`smoothstep`), capturando a **crise de arrasto (*drag crisis*)** (ex.: queda brusca $C_D \approx 0,50 \to 0,21\text{–}0,22$ entre $Re = 5\times 10^4$ e $10^5$ provocada pelas covinhas do golfe; ou queda $C_D \approx 0,50 \to 0,33$ entre $15\text{ e }50\text{ m/s}$ no beisebol modulada pela altura da costura `SeamProfile`) ou a redução gradual com $Re$ (ex.: inclinação dos filamentos de feltro no tênis de campo acima de $Re \approx 1,3\times 10^5$), além do acréscimo induzido por giro ($+\Delta C_D(S_p)$, ex.: $+0,20 S_p$ no golfe), efeitos de subinflação e estado superficial (`FeltState` / `dimpleFactor` / `SeamProfile` / `wear` / `damage`).
- **Coeficiente de Sustentação / Magnus ($C_L$):** É função não-linear do *Spin Parameter* perpendicular ao movimento ($S_p = \frac{R|\vec{\omega}_\perp|}{v_{\text{air}}}$, após remoção do *gyrospin* $\vec{\omega}_\parallel$) e do regime de Reynolds ($Re$), com crescimento linear, racional côncavo (ex.: $C_L(S_p) = \frac{S_p}{0,4 + 2,32 S_p}$ no beisebol) ou quadrático côncavo (ex.: $C_L(S_p) = 1,7 S_p - 2,4 S_p^2$ no golfe), saturação em altos giros, dependência opcional da orientação das costuras em baixo giro (*four-seam* $\approx 3\times$ *two-seam* em baixo spin no beisebol), atenuação suave em baixos números de Reynolds e suporte opcional a **Magnus reverso / *Lift Crisis***.
- **Força Lateral de Baixo Giro (*Knuckleball* / *Seam-Shifted Wake* / $C_S, C_K$):** Ativada na janela crítica de velocidade quando a rotação é muito baixa (ex.: $\text{RPM} < 300$ no beisebol), calculada deterministicamente pela fase de orientação do eixo de costura (`phase = dot(seamAxisWorld, v_air_hat)`) ou por osciladores suaves multi-senoidais/Perlin (nunca `random()` por frame).
- **Atrito ($\mu_s, \mu_k$), Restituição Tangencial ($e_x / e_t$) e Rolamento ($C_{rr}$ / $a_{\text{roll}}$):** Nunca pertencem isoladamente à bola; pertencem ao **par tribológico** `BallSurface <-> ContactSurface`, incluindo o armazenamento e devolução elástica tangencial no próprio elastômero da bola ($e_x \approx 0,55\text{–}0,76$ na Superball contra granito/madeira dura).

### 2. Rastreabilidade e Níveis de Evidência Científica (`EvidenceLevel`)
Nenhuma fonte pública isolada contém 100% dos parâmetros físicos de uma bola comercial. O banco de dados de perfis de bolas do motor deve separar explicitamente a origem de cada parâmetro para evitar fundir dados incompatíveis (ex.: misturar densidade homogeneizada de elementos finitos com espessura medida em microscópio óptico de outra bola, atribuir dados de patente genérica a um SKU comercial moderno, atribuir o COR de uma Pro V1x 2012 diretamente ao SKU Pro V1x 2025, transferir a construção histórica MLB de 85% lã de 2007 para bolas escolares NFHS de 15% lã, ou fundir a Wham-O Superball #72036 de $42,4\text{ mm}$ em Zectron® com as amostras experimentais sem marca de $26\text{ mm}, 43,1\text{ mm}, 46,0\text{ mm}$ e $60,0\text{ mm}$ de Rod Cross):

```rust
pub enum EvidenceLevel {
    MeasuredExactModel,      // Medido experimentalmente no modelo comercial exato (ex: MOI da Al Rihla Pro em England et al. 2025; DHS D40+ e Nittaku 40+ em Tian et al. 2024; couro da Rawlings MLB Official Match Ball e Mizuno NPB 1BJBH55000 em Yamaguchi et al. 2022)
    MeasuredSameFamily,      // Medido em bola da mesma família/geração construtiva (ex: Wilson WTB0935 em Georgallas & Landry 2016; Titleist Pro V1x 2012 em Allen et al. 2012; MLB game-used cohorts 2014/15 e 2017 em Beals et al. 2019; 72 bolas MLB 2019 em Smith 2019)
    MeasuredGenericBall,     // Medido em bola real da modalidade, mas sem SKU comercial rastreável (ex: Rezaei et al. 2011; Biber et al. 2023; Hendee et al. 1998; Nathan 2008; Cross 1999/2002/2007/2014 superballs de 26, 38, 43.1, 46.0, 58 e 60 mm)
    CalibrationReferenceBall,// Bola de referência laboratorial oficial (ex: Bridgestone USGA/R&A Calibration Ball 2-piece, Protocolo ODS Rev. 3.0/4.0)
    GeometricReplicaTunnel,  // Medido em réplica rígida ou réplica histórica (ex: FRP em Asai et al. 2007; réplica couro 1966)
    PatentReference,         // Dado construtivo/experimental extraído de patente (ex: Lisco US5310178A; Wilson US10252118B2; baseball pill US5788591A; Stingley/Wham-O Superball Zectron US3241834A 1966)
    HistoricalTechnicalSpec, // Especificação técnica detalhada de época (ex: Sherwood & Drane 2007 Table 6.1 para construção radial MLB)
    ManufacturerSpec,        // Ficha técnica comercial declarada pelo fabricante (ex: Joma Gioco II, Molten BG5000, Callaway Chrome Soft X, Rawlings ROMLB / FSR1NCAA, Wham-O Superball Original #72036 42.4 mm Zectron)
    CertificationStandard,   // Requisito de homologação de laboratório (ex: FIFA Quality Pro 2026; FIBA Equipment 2026; ITTF Technical Leaflet T3; ITF Technical Booklet 2026; USGA/R&A ODS; NOCSAE baseball)
    RulebookLimit,           // Limite legal da regra do esporte (ex: IFAB Law 2 2026/27; NBA/WNBA Rulebooks; ITTF Statutes 2026 §2.3; USGA/R&A; MLB Rule 3.01; NCAA Rule 1-11; WBSC Rule 3.1; NFHS Rule 1-3-1)
    DigitizedFromFigure,     // Extraído por digitalização de gráfico experimental publicado (ex: curvas de Taha & Hassan; gráficos TWU; curvas Lyu et al. 2018)
    Derived,                 // Calculado analiticamente a partir de outras medições (ex: amortecimento ζ via ln(COR), I de casca fina, k_eff = π²m/t_c², densidade geométrica ρ = m/V de cada amostra de Cross)
    NumericalModelParameter, // Parâmetro calibrado de modelo FE/CFD/numérico (ex: densidade equivalente de Sharma 2024; PNM core de Liu et al.; E = 2.2 MPa, ν = 0.5 genéricos de borracha na literatura)
    GameApproximation,       // Calibração/síntese para gameplay em tempo real
    Unknown,                 // Dado ainda não encontrado na literatura primária (ex: amostra experimental de Superball exatamente com D = 30.0 mm)
}
```

### 3. Separação entre Dissipação Impulsiva e Deformação Visual / Contato Finito
- **Armadilha de Dupla Dissipação:** Se o solver resolve a colisão aplicando um impulso normal baseado em $e(v_n, P)$, ele **não deve** aplicar simultaneamente um amortecedor viscoso primavera-amortecedor que retire energia cinética novamente da mesma colisão.
- **Dois Modos de Operação Compatíveis no Motor:**
  1. **Modo Impulsivo Rápido (Gameplay / Centenas de Bolas):** O impacto translacional e rotacional é resolvido por impulsos ($J_n, \vec{J}_t$) parametrizados por $e(v_n, P, \text{surface})$ e pelo regime tangencial (`STICK` vs `SLIP` / `OVERSPIN`). A rigidez $k(P)$ e as expressões/LUTs de deformação $\delta_{\max}(v_n, P) \approx |v_n|\sqrt{m_{\text{eff}}/k(P)}$ e tempo de contato $t_c(P) \approx \pi\sqrt{m_{\text{eff}}/k(P)}$ alimentam o *shader* de achatamento visual (*squash* com conservação aproximada de volume: $-\delta$ no eixo normal e $+\delta/2$ nos eixos tangenciais), áudio de impacto e partículas. **Obrigatório para bolas de contato na casa de $\le 3\text{ ms}$** (como **ping-pong** com $t_c \approx 0,67\text{ ms}$, **golfe** com $t_c \approx 0,43\text{–}0,62\text{ ms}$, **beisebol** com $t_c \approx 1,0\text{–}1,5\text{ ms}$ e **superball** com $t_c \approx 1,9\text{–}3,4\text{ ms}$, onde toda a colisão ocorre dentro de uma fração de um frame de $60\text{–}120\text{ Hz}$).
  2. **Modo de Sub-stepping Contínuo (Alta Fidelidade / Solver Hertz-Hunt-Crossley / Casca Pressurizada ou Reissner-Pogorelov):** Quando o sub-stepping adaptativo local ($\Delta t_{\text{contato}} = \min(\Delta t_{\text{base}}, t_c / 20)$) está ativo no Bevy (`FixedUpdate`), a força normal integra explicitamente a rigidez $k(P, \delta)$ (incluindo endurecimento não-linear $F = k_1(P)\delta + k_2\delta^2$ em bolas infladas, lei de potência $F \propto \delta^{1,32}$ em elastômeros maciços, *momentum-flux loading* nos primeiros $0,6\text{ ms}$ no tênis, ou amolecimento por flambagem *snap-through* em cascas finas) e a dissipação $\chi$ calibrada para reproduzir exatamente o $e(v_n, P)$ e o $t_c(v_n)$ experimentais.

### 4. Estados de Movimento (`BallMotionState`) e Economia Computacional
Cada bola mantém um estado discreto que governa quais subsistemas rodam no *tick* físico:
- `AIRBORNE`: Gravidade + Vento ($\vec{v}_{\text{air}} = \vec{v} - \vec{v}_{\text{wind}}$) + Arrasto $C_D(v_{\text{air}}, P, \text{wear})$ + Magnus $C_L(S_p)$ + Instabilidade Low-Spin $C_K(S_p, v_{\text{air}}, t)$ + Decaimento de Spin ($\dot{\omega} = -k_{\text{decay}} v_{\text{air}} \omega$ ou $\omega(t) = \omega_0 e^{-\lambda_{\text{air}} t}$).
- `SLIDING`: Contato com solo/superfície onde $|\vec{v}_{\text{contact}}| = |\vec{v}_t + \vec{\omega} \times (-R\hat{n})| \ge v_{\text{slip\_threshold}}$. Aplica atrito cinético e forte torque de transferência de spin.
- `ROLLING`: $|\vec{v}_{\text{contact}}| < v_{\text{slip\_threshold}}$ (ex.: $0,05\text{ m/s}$). Desativa aerodinâmica complexa de voo, aplica desaceleração efetiva de rolamento ($a_{\text{roll}} = C_{rr} g$ ou $a_{\text{roll}} = -\frac{5}{7} \rho_g g$ no *putting* de golfe sobre *green*) e acoplamento suave (*lerp* exponencial) de $\vec{\omega}$ com $\frac{\hat{n} \times \vec{v}_h}{R}$.
- `SLEEPING`: Bola em repouso abaixo dos limiares cinemáticos (ex.: $v < 0,02\text{–}0,08\text{ m/s}$ e $|\omega| < 0,1\text{–}0,5\text{ rad/s}$); custo computacional zero até receber impulso externo.

### 5. Unificação de Interações Externas via `applyImpulseAtPoint` e Referencial de Superfícies Móveis
Chutes, lançamentos, arremessos, cabeçadas, raquetadas, tacadas de golfe (*driver*, *ferros*, *wedges*, *putter*), rebatidas de taco de beisebol, batidas em tabelas/aros/paredes ou colisões com personagens/máquinas estilo *Besiege* (rodas giratórias, esteiras, pistões, martelos) usam exatamente o mesmo operador físico fundamental avaliado no **referencial da superfície em movimento**:
$$\vec{v}_{\text{surface}}(\vec{p}_c) = \vec{v}_{\text{linear,surf}} + \vec{\omega}_{\text{surf}} \times \vec{r}_{\text{surf}}, \qquad \vec{v}_{\text{rel}} = \big(\vec{v}_{\text{ball}} + \vec{\omega}_{\text{ball}} \times \vec{r}_{\text{ball}}\big) - \vec{v}_{\text{surface}}(\vec{p}_c)$$
$$\Delta \vec{v} = \frac{\vec{J}}{m}, \qquad \Delta \vec{\omega} = \mathbf{I}^{-1} (\vec{r}_{\text{ball}} \times \vec{J}), \quad \text{onde } \vec{r}_{\text{ball}} = \vec{p}_c - \vec{p}_{\text{centro}}$$
Assim, a inclinação (*loft*), a curvatura cilíndrica de um taco de beisebol ou a orientação 3D de uma rampa móvel produzem automaticamente *launch angle*, *ball speed*, *backspin*, *topspin*, *slice* e *hook* sem necessidade de funções específicas por esporte (`hitGolfBall()`, `hitBaseball()`).

### 6. Leis de Escala Pneumática e Modificadores Superficiais (`PneumaticModel` & `SurfaceState`)
A comparação entre Futebol de Campo, Basquete, Ping-Pong, Tênis de Campo, Golfe, Beisebol e Superball revela que o motor deve suportar diferentes regimes pneumáticos e estruturais:
- **Parametrização Unificada de Pressão ($P = \text{Some}(p)$ vs. $P = \text{None}$):**
  - *Bolas Pressurizadas:* Suporte a lei linear $k(P) = k_a + k_b P$ / $f_k(q_p) = 0,65 + 0,35 q_p$ (com $q_p = P/P_0$) ou lei de potência $k(P) = k_{\text{ref}} (P / P_{\text{ref}})^{\gamma_k}$ (ex.: $\gamma_k = 0,33$ no basquete), correção de COR linear $f_e(q_p) = 0,87 + 0,13 q_p$ ou $\Delta e_P = \alpha_P (P - P_{\text{ref}})$ ou logarítmica $\Delta e_P = \alpha_P \ln(P / P_{\text{ref}})$, e fator de arrasto de subinflação $f_{D,P}(P, v)$.
  - *Cascas Ocas Não-Pressurizadas (`internalPressure = None`, ex.: Ping-Pong), Cascas Elastoméricas Espessas (`Pressureless` / `Microcell` no Tênis), Esferas Sólidas Multicamada (`SolidMultilayer`, ex.: Golfe), Esferas Enroladas Multicamada (`WoundCore`, ex.: Beisebol) e Elastômeros Maciços Homogêneos (`SolidElastomer`, ex.: Superball):* A rigidez decorre da casca polimérica/elastomérica, do preenchimento microcelular, do núcleo sólido de polibutadieno + mantos ionoméricos, do núcleo de cortiça/borracha (*pill*) envolvido por enrolamentos de lã, ou da esfera monolítica de polibutadieno vulcanizado de alta resiliência Yerzley ($>90\%$).
- **Estado Superficial Dinâmico (`wear`, `moisture`, `waterMass`, `damage`, `ovalization`, `feltState`, `dimpleFactor`, `seamProfile`):**
  - `moisture` (seco vs. úmido/suor/chuva/grama molhada): altera drasticamente o par tribológico conforme o material da cobertura, adiciona `water_mass_kg` quando aplicável, reduz o COR em bolas revestidas por feltro ($\Delta e \approx -0,0025$ por grama de água absorvida no tênis) ou em bolas de lã/couro condicionadas em alta umidade ($\Delta\text{COR} \approx -3,3\times 10^{-4}\text{ a }-5,4\times 10^{-4}/\%\text{RH}$ no beisebol).
  - `wear` / `dimpleFactor` / `seamProfile` (desgaste/envelhecimento por impactos, eficiência das covinhas ou altura das costuras `Low / Normal / High`): desloca o $Re_c$ da crise de arrasto, altera o $C_D$ em $\pm 5\text{–}10\%$ e modifica o grip.

### 7. Cascas Finas Não-Pressurizadas, Colapso/Dano Plástico e Superfícies Elastômeras Aderentes
A inclusão da bola de **Tênis de Mesa (Ping-Pong)** introduz três mecânicas cruciais ao motor geral:
1. **Regime de Flambagem (*Snap-Through Buckling*) e Dano Permanente em Cascas Finas:**
   - Em impactos moderados a severos, uma casca polimérica fina passa por `elástico -> formação de dimple -> flambagem (snap-through) -> pós-flambagem -> deformação plástica permanente / fratura`.
   - Dinamicamente, isso produz uma **queda dramática do COR com a velocidade normal** (ex.: $e \approx 0,92$ em velocidades baixas caindo para $0,50\text{–}0,53$ a $24\text{–}30\text{ m/s}$), sem necessidade de simular elementos finitos de casca em tempo real.
   - Acima do limiar crítico de impacto normal ($v_{\text{damage}} \approx 27,6\text{–}29,3\text{ m/s}$ na Nittaku 40+ e $34,5\text{–}36,7\text{ m/s}$ na DHS D40+), o estado da bola acumula `damage` / `permanentDent` / `ovalization` ($0 \dots 1$), reduzindo permanentemente o COR, aumentando o $C_D$ e introduzindo um pequeno viés direcional estocástico (`normalBias`) na normal de contato (quique "choco"/irregular de bola amassada ou trincada).
2. **Dominância Aerodinâmica por Alta Razão Área/Massa ($A/m$):**
   - Enquanto o futebol ($A/m \approx 0,087\text{ m}^2/\text{kg}$) e o basquete ($A/m \approx 0,075\text{ m}^2/\text{kg}$) sofrem desacelerações moderadas do ar, a bola de ping-pong ($m = 2,7\text{ g}, R = 20\text{ mm} \implies A/m \approx 0,465\text{ m}^2/\text{kg}$, **$>5\times$ maior**) perde ~25% da velocidade linear em um único voo curto de mesa enquanto perde $<2\%$ de seu spin ($\tau_\omega \approx 8\text{–}12\text{ s}$). Portanto, a velocidade relativa ao vento $\vec{v}_{\text{air}} = \vec{v}_{\text{ball}} - \vec{v}_{\text{wind}}(\vec{x})$ governa toda a sensação de "leveza" da bola (jamais deve-se alterar a gravidade $g = 9,81\text{ m/s}^2$).
3. **Contato com Revestimentos Macios/Aderentes (Restituição Tangencial $e_t$ e `spinTransfer`):**
   - Contra superfícies rígidas (mesa, madeira, metal), o modelo de Coulomb com transição `SLIP <-> STICK` ($J_t^* = -m_{\text{eff},t} u_t$, onde para casca fina $I \approx \frac{2}{3}mR^2 \implies m_{\text{eff},t} = \frac{1}{1/m + R^2/I} \approx 0,4m$) descreve perfeitamente a conversão entre translação e rotação.
   - Contra borrachas de raquete (*inverted*, *short pips*, *long pips*) ou rodas/superfícies elastômeras de alto *grip*, o revestimento deforma tangencialmente, armazena energia elástica e a devolve, exigindo suporte a **restituição tangencial ($e_t \in [-0,20,\; +0,35]$)**: a velocidade de deslizamento alvo passa a ser $\vec{u}_{t,\text{out}} = -e_t \vec{u}_{t,\text{in}}$, permitindo geração intensa de spin em batidas de raspão (*loop/brush*) ou inversão passiva de spin em pinos longos (*long pips*).

### 8. Cascas Elastoméricas Espessas Cobertas por Feltro, Evolução Não-Monotônica do Nap e Efeito de Ritmo de Quadra (*Court Pace*)
A análise da bola de **Tênis de Campo** adiciona três fenômenos fundamentais à arquitetura do motor:
1. **Distinção Estrutural entre `Pressurized`, `Pressureless` / `Low-Pressure` e `Microcell`:**
   - Uma bola de tênis *pressureless* (ITF Type 2 com $P \le 7\text{ kPa} = 1\text{ psi}$) ou de baixa pressão estrutural (*Wilson Triniti / ZERO G*) **não pode** ser simulada simplesmente zerando a pressão de uma bola pressurizada (o que reduziria o COR em ~20% e a rigidez em ~35%, como ocorre numa bola pressurizada perfurada ou envelhecida fora da lata por 6 meses). Ela compensa a ausência de gás com uma **parede de borracha mais espessa** ($\sim 4,0\text{–}4,8\text{ mm}$ vs. $3,0\text{–}3,4\text{ mm}$) ou com **microesferas elastoméricas fechadas** ($15\text{–}150\text{ \mu m}$, *Tretorn Micro X*), resultando num fator de inércia intermediário $\alpha = \frac{I}{mR^2} \approx 0,509\text{–}0,535$ (muito acima de esfera sólida $0,400$, porém abaixo de casca fina $0,667$, devido às duas camadas concêntricas de borracha + feltro).
2. **Evolução Não-Monotônica do Feltro (`New -> Fluffed -> Worn -> Bald`) e Alto Decaimento Aerodinâmico de Spin:**
   - O revestimento fibroso de lã/nylon ($\sim 3\text{ mm}$ de espessura) eleva o arrasto subcrítico/transicional para $C_D \approx 0,58\text{–}0,66$ (muito acima de esferas lisas ou com covinhas, pois cada filamento gera arrasto de forma até começar a se inclinar em altas velocidades) e causa um **forte decaimento aerodinâmico de spin** ($\dot{\omega} = -k_s V \omega$ com $k_s \approx 0,0063\text{ m}^{-1} \implies \sim 14\%$ de perda de rotação em $24\text{ m}$, mais de $4\times$ a taxa por metro do futebol).
   - Com o uso em jogo, o feltro **não varia monotonicamente**: nos primeiros ~3 a 6 games ocorre *fluffing* (levantamento das fibras), elevando o arrasto ($f_{\text{felt,CD}} \approx 1,05$); somente após desgaste severo (~9 a 20 games, perdendo $0,34\text{ a }0,94\text{ g}$ de fibras) o feltro fica careca (*worn/bald*), reduzindo o arrasto ($f_{\text{felt,CD}} \approx 0,90\text{–}0,93$) enquanto a rugosidade irregular pode manter ou elevar o torque resistivo de spin (`feltDragFactor` vs. `feltSpinTorqueFactor`).
3. **Endurecimento Dinâmico (*Rate-Stiffening*), Histerese Viscoelástica e Paradoxo da Velocidade de Quadra (*Court Pace*):**
   - Devido ao *momentum-flux loading* da casca nos primeiros $0,6\text{ ms}$ e à viscoelasticidade sob taxas de deformação de $500\text{ a }800\text{ s}^{-1}$, a rigidez efetiva **aumenta** com a velocidade ($21\text{ kN/m} \to 30\text{ kN/m}$) enquanto o COR **cai** drasticamente ($0,78 \to 0,43$ entre $0$ e $50\text{ m/s}$).
   - O acoplamento entre COR normal, atrito tangencial ($\mu$) e spin incidente ($v_{\text{slip}} = v_t - \omega R$) reproduz naturalmente por que uma quadra de **grama** ($\text{COR mult} \approx 0,75, \mu \text{ mult} \approx 0,70$) parece "rápida" apesar de dissipar bastante energia total: a bola quica muito mais baixo ($26,5\text{ in}$ vs. $45,5\text{ in}$ no hard e $50,8\text{ in}$ no saibro verde), sai em ângulo raso e escorrega preservando a componente horizontal, enquanto no **saibro** ($\mu \text{ mult} \approx 1,10$) o forte impulso tangencial converte translação em topspin e eleva o ângulo de saída.

### 9. Esferas Sólidas Multicamada de Alta Rigidez (`MN/m`), Termodependência, Aerodinâmica de Covinhas (*Dimples*), Compliance de Gramado (*Turf*) e CCD Obrigatório
A análise da bola de **Golfe** introduz cinco requisitos arquiteturais indispensáveis para esferas sólidas de alta velocidade:
1. **Escala Extrema de Rigidez ($k_{\text{eff}} \sim 1,2\text{–}2,4\text{ MN/m}$) e Contato Sub-Milissegundo ($t_c \sim 430\text{–}620\text{ \mu s}$):**
   - Enquanto bolas infladas ou cascas de borracha operam em $15\text{–}60\text{ kN/m}$ com $t_c \sim 4,5\text{–}12\text{ ms}$, uma bola sólida multicamada de golfe (núcleo de polibutadieno reticulado + mantos ionoméricos + capa de uretano/Surlyn) possui rigidez efetiva na casa dos **Meganewtons por metro** ($k_{\text{eff}} \approx \frac{\pi^2 m}{t_c^2} \approx 1,8 \times 10^6\text{ N/m}$), suportando forças de pico de $10\text{ a }20\text{ kN}$ em menos de meio milissegundo.
   - No motor de jogo a $60\text{–}120\text{ Hz}$, o rebote rápido **deve** ser resolvido analiticamente via impulso parametrizado por $e(V_n, T)$, usando as curvas de $\delta_{\max}(V_n, T)$ e $t_c(V_n, T)$ para deformação visual e áudio, evitando instabilidade numérica.
2. **Dependência Simultânea de Velocidade Normal ($V_n$) e Temperatura ($T$):**
   - Ensaios experimentais de impacto normal de alta velocidade ($25\text{–}48\text{ m/s}$ a $-0,8\ ^\circ\text{C}$, $22\ ^\circ\text{C}$ e $35,9\ ^\circ\text{C}$, Allen et al. 2012) provam que tanto a velocidade quanto a temperatura alteram significativamente a restituição, o tempo de contato e a deformação máxima:
     $$e(V_n, T) = 0,835 - 0,003 V_n + 0,002 T, \qquad t_c(V_n, T) = 634,15 - 4,872 V_n + 1,569 T\text{ (\mu s)}, \qquad \delta_{\max}(V_n, T) = 2,065 + 0,105 V_n + 0,042 T\text{ (mm)}$$
3. **Crise de Arrasto Antecipada por Covinhas (`dimpleFactor`) e Sensibilidade Extrema do *Carry*:**
   - As $322\text{ a }432$ covinhas (*dimples*) induzem transição turbulenta precoce da camada limite entre $Re = 5\times 10^4$ e $Re = 10^5$, derrubando $C_D$ de $\approx 0,50$ para $\approx 0,21\text{–}0,22$, seguido de leve subida pós-crítica ($0,24\text{–}0,26$) mais arrasto induzido por giro ($+0,20 S$).
   - O parâmetro `dimpleFactor` ($\in [0, 1]$) desloca o Reynolds efetivo ($Re_{\text{eff}} = Re / \text{lerp}(2,2,\; 1,0,\; \text{dimpleFactor})$), permitindo simular desde uma esfera lisa (que perde metade do alcance) até covinhas gastos/sujas ou perfis aerodinâmicos *tour* distintos (que sozinhos alteram o *carry* em até **$18\text{ m}$** para o mesmo lançamento a $71,5\text{ m/s}$).
4. **Compliance e Inversão de Spin em Gramado (*Turf Bounce* vs. Piso Rígido) e *Putting* no *Green*:**
   - Quicar na grama (*green/fairway/tee*) é radicalmente diferente de quicar no concreto: o solo gramado deforma plasticamente/viscoelasticamente, reduzindo a restituição normal efetiva para $r \approx 0,544$ (grama artificial) ou $r \approx 0,260$ (grama natural de *tee*, Biber et al. 2023) e forçando a sequência `slip -> stick/rolling -> reverse-slip` com inversão do sentido de rotação.
   - No rolamento puro (*putting* após a fase inicial de *skid* que dura $\sim 10\text{ a }42\text{ cm}$ dependendo do *backspin/topspin* inicial e do atrito $\mu \approx 0,11\text{–}0,40$), a desaceleração no *green* segue Penner: $a_{\text{roll}} = -\frac{5}{7} \rho_g g \approx -0,84\text{ m/s}^2$ (para $\rho_g \approx 0,12\text{–}0,131$).
5. **Detecção Contínua de Colisão (*Swept-Sphere CCD*) Obrigatória:**
   - Uma bola de golfe tem apenas $D = 42,7\text{ mm}$ e viaja a $70\text{–}90\text{ m/s}$ ($\sim 1,17\text{ a }1,50\text{ m}$ por frame a $60\text{ Hz}$, ou seja, **$>27\text{ a }35$ diâmetros por frame**). O motor deve obrigatoriamente realizar *swept-sphere cast* (CCD) a cada substep quando $|\vec{v}|\Delta t > 0,25 R$.

### 10. Esferas Enroladas Multicamada (`WoundCore`), Decomposição de Gyrospin ($\vec{\omega}_\perp$), Costuras Elevadas (`SeamProfile` / *Seam-Shifted Wake*) e Aderência Transversal Taco–Bola (`spinGripMultiplier`)
A análise da bola de **Beisebol** adiciona quatro mecanismos estruturais e aerodinâmicos ao motor unificado:
1. **Endurecimento de Ordem de Grandeza ($2,6\times 10^5 \to 2,1\times 10^6\text{ N/m}$) e Alta Dissipação Viscoelástica ($64\%\text{ a }83\%$ de Perda de Energia):**
   - Construída com núcleo de cortiça/borracha (*cushioned cork pill*), quatro enrolamentos de fios de lã/algodão e capa de couro costurada com $108$ pontos duplos ($216$ passagens individuais), a bola de beisebol é enganosamente "dura" ao toque ($k_{\text{static}} \approx 1,94\text{–}3,31\times 10^5\text{ N/m}$), mas endurece quase **$10\times$** em impactos rápidos ($k_{\text{dyn}} \approx 2,1\times 10^6\text{ N/m}$ a $40\text{ m/s}$, $F_{\max} \approx 21\text{–}31\text{ kN}$, $t_c \approx 1,0\text{–}1,5\text{ ms}$, $\delta_{\max} \approx 10\text{–}13\text{ mm}$), ao mesmo tempo em que dissipa a maior parte da energia cinética normal: $e(v_n)$ cai de $0,60$ ($5\text{ m/s}$, $64\%$ perda) para $0,56$ ($27\text{ m/s}$, $69\%$ perda), $0,50$ ($40\text{ m/s}$, $75\%$ perda) e $0,4134$ ($75\text{ m/s}$, $82,9\%$ perda!). Além disso, a histerese estática não prevê a perda dinâmica, e bater diretamente sobre a costura é localmente mais macio ($k_{\text{seam}} < k_{\text{leather}}$) que bater no couro liso (Takashima et al. 2015).
2. **Remoção Obrigatória do *Gyrospin* ($\vec{\omega}_\parallel$) no Cálculo do *Spin Parameter* de Magnus:**
   - Em arremessos como *slider*, *gyroball* ou *cutter*, parte significativa do vetor $\vec{\omega}$ é paralela à velocidade relativa ao ar ($\vec{\omega}_\parallel = (\vec{\omega}\cdot\hat{v}_{\text{air}})\hat{v}_{\text{air}}$) e **não gera sustentação de Magnus**. O motor deve projetar exclusivamente a componente perpendicular $\vec{\omega}_\perp = \vec{\omega} - \vec{\omega}_\parallel$ para avaliar $S_\perp = \frac{R|\vec{\omega}_\perp|}{v_{\text{air}}}$ na lei experimental de Nathan/Cross: $C_L(S_\perp) = \min\big(\frac{S_\perp}{0,4 + 2,32 S_\perp},\; 0,35\big)$.
3. **Efeito da Altura e Orientação das Costuras (`SeamProfile`, *Two-Seam vs. Four-Seam* e *Seam-Shifted Wake* / *Knuckleball*):**
   - Diferente de bolas com covinhas simétricas, a costura em formato *figure-eight* (com altura $h_s \approx 0,79\text{ mm}$ nas bolas *flat-seam* MLB/NCAA vs. $1,22\text{ mm}$ nas *raised-seam* NFHS) altera diretamente o coeficiente de arrasto ($C_D = 0,34$ em *low seam* $\to 116,8\text{ m}$ de alcance vs. $C_D = 0,42$ em *high seam* $\to 107,7\text{ m}$ de alcance, Kensrud et al. 2015) e gera forças laterais não-Magnus (*Seam-Shifted Wake*) e desvios determinísticos de *knuckleball* abaixo de $300\text{ rpm}$ baseados na fase do eixo da costura `seamAxisWorld` em relação ao escoamento.
4. **Amplificação de Spin por Deformação Transversal em Impactos Oblíquos (`spinGripMultiplier`):**
   - Em colisões oblíquas de alta velocidade contra tacos cilíndricos ($63\text{–}88\text{ mph}$), a bola adere e deforma transversalmente sobre a madeira/metal, gerando até **$\sim 40\%$ mais spin** ($0\text{–}3500\text{ rpm}$) do que o previsto para rolamento de esfera rígida (Kensrud, Nathan & Smith 2017), suportado no motor pelo multiplicador `spinGripMultiplier` ($1,0\text{–}1,4$) da superfície agressora.

### 11. Elastômeros Maciços de Alta Resiliência (`SolidElastomer`), Rigidez Não-Linear Progressiva ($k(\delta) = 45\,000(\delta/0,004)^{0,32}$), *Overspin* / Inversão de Movimento (*Stick $\to$ Elastic Shear $\to$ Reverse Slip*), Sensibilidade Térmica ($e(T)$) e Colisões Empilhadas Múltiplas
A análise atualizada da **Super Ball** (baseada nos 4 novos arquivos padronizados de levantamento estático, dinâmico, síntese canônica de $47,0\text{ mm} / 49,5\text{ g}$ e funções do motor) consolida cinco mecanismos essenciais:
1. **Síntese Canônica Centrada na Faixa Experimental $46\text{–}48\text{ mm}$ ($m = 0,0495\text{ kg}$, $R = 0,0235\text{ m}$, $\rho = 910\text{ kg/m}^3$, $I = 1,093 \times 10^{-5}\text{ kg}\cdot\text{m}^2$):**
   - Ancorada nas amostras de Cross 2002 ($46,0\text{ mm} / 46,4\text{ g}, \rho = 910\text{ kg/m}^3$), Cross 2014 ($46,0\text{ mm} / 46,2\text{ g}, \rho = 906,5\text{ kg/m}^3$) e Tamiya 2010 ($48\text{ mm} / 52,51\text{ g}$, polibutadieno confirmado, $\rho = 907\text{ kg/m}^3$), mantendo separadas a patente Wham-O/Stingley (`US 3,241,834`, $\text{SG} \approx 1,0\text{–}1,3$, alvo $1,02$, resiliência Yerzley $>90\%$), as variantes históricas Wham-O (`50,8 mm`, `49,21 mm`, `44,45 mm`, `28,58 mm`, `19,81 mm`), as amostras de Cross 2007 (`B3 26 mm / 8,50 g`, `B2 38 mm / 24,8 g`, `B1 58 mm / 101 g`), Cross 1999 (`43,1 mm / 37,4 g`), Cross 2010 (`58 mm / 103 g`), Cross 2002 (`60 mm / 102,5 g`), IYPT (`26 mm / 8,3 g`, $\mu \approx 1,07$), `Happy Ball` (`25,4 mm` neoprene) e linhas comerciais Ding Cheng (`Shore A 55`, $\rho = 1,30\text{ g/cm}^3$) / Yiwu (`45 mm / 50 g`, `60 mm / 110 g`).
2. **Rigidez Não-Linear Progressiva ($F_s \propto \delta^{1,32}$) com *Hardening* de Segurança ($6,0\text{ a }7,5\text{ mm}$) e Sem Dupla Dissipação:**
   - A rigidez efetiva segue $k(\delta) = 45\,000 \left(\frac{\delta}{0,004}\right)^{0,32}\text{ N/m}$ ($28,9\text{ kN/m}$ em $1\text{ mm}$ até $45,0\text{ kN/m}$ em $4\text{ mm}$ e $51,2\text{ kN/m}$ em $6\text{ mm}$), com compressão estimada energeticamente ($\frac{1}{2}m_{\text{eff}}v_n^2 \approx \frac{K}{2,32}\delta^{2,32}$) e trava progressiva entre $6,0\text{ mm}$ e $7,5\text{ mm}$ ($F_{\text{hard}} = 150\,000\,\delta_{\text{exc}} + 2\,000\,000\,\delta_{\text{exc}}^2$). O amortecimento equivalente ($\zeta = 0,041, c \approx 3,8\text{ N}\cdot\text{s/m}$ para $\text{COR} = 0,88$) jamais é aplicado em duplicidade sobre o impulso de restituição.
3. **Restituição Dependente da Velocidade ($e(v_n) \in [0,80,\; 0,92]$), da Temperatura ($e(T)$) e da Complacência da Superfície:**
   - Em temperatura ambiente ($\sim 23\ ^\circ\text{C}$), $e(v_n) = \text{clamp}(0,92 - 0,010\max(v_n - 1, 0), \; 0,80, \; 0,92)$ ($0,91$ em baixa velocidade, $0,88$ padrão com $22,6\%$ de perda de energia, $0,83$ a $10\text{ m/s}$, e corte $e = 0$ para $v_n < 0,15\text{ m/s}$). Além disso, suporta modulação térmica experimental de Tamiya ($e(T) \approx 0,90 - 6000 e^{-0,044 T}$, caindo a $0,56$ a $223\text{ K}$) e modulação estrutural da superfície (Cross 2010: $e_y$ salta de $0,78$ em granito para $0,91$ em cordas tensionadas).
4. **Geração Extrema de Spin, *Overspin* ($R\omega_2 / v_{x2} \approx 2,0\text{–}2,5$) e Reversão Horizontal/Angular (*Stick $\to$ Elastic Shear $\to$ Reverse Slip*):**
   - Com $\alpha = 0,40$, a massa efetiva tangencial é $m_{\text{eff},t} = \frac{m}{3,5}$. O motor jamais força $\omega = v/r$ no impacto: o acoplamento entre alto atrito ($\mu_s = 0,60, \mu_k = 0,45$ combinados por $\mu_{\text{pair}} = \sqrt{\mu_1 \mu_2}$) e restituição tangencial elástica ($e_x \approx 0,49\text{–}0,76$) permite que uma bola sem spin saia a $98,4\text{ rad/s}$ ($940\text{ rpm}$, Cross 2002), atinja *overspin* de $2\times$ a $2,5\times$ a velocidade de rolamento (Cross 2014) ou inverta simultaneamente $v_x$ ($+1,18 \to -0,625\text{ m/s}$) e $\omega$ ($-67 \to +60\text{ rad/s}$) num único quique em madeira!
5. **Fila Iterativa de Múltiplos Contatos (6–10 Iterações), Colisões Bola × Bola Empilhadas ($h_{\text{sup}}/h_0 = 5,11$) e CCD Obrigatório:**
   - Em colisões de Super Balls empilhadas (`B1 101 g` + `B3 8,5 g`, Cross 2007), ocorrem até $\sim 9$ sub-impactos sucessivos que ejetam a bola menor a $5,11\times$ a altura de queda. O motor resolve contatos ordenados por *Time of Impact* (CCD via *sphere cast*) com massa efetiva $m_{\text{eff}} = \frac{m_1 m_2}{m_1 + m_2}$ e fila iterativa de 6 a 10 passadas.

### 12. Bolas Pneumáticas de Baixa Restituição Deliberada (`LowBouncePneumatic` — Futsal Tamanho 4), Assimetria Severa de Compressão/Reformação ($1137\text{ N vs. }488\text{ N}$), Queda de $\text{COR}(v_n)$ e Dinâmica Dominada pelo Piso (`Slip $\to$ Stick $\to$ Rolling` + Amortecimento de Spin Axial no Chão)
A análise da bola de **Futsal** (Tamanho 4 Adulto FIFA Quality Pro / CBFS $62,5\text{–}63,5\text{ cm}$, $410\text{–}430\text{ g}$, rebote regulamentar de $55\text{–}65\text{ cm}$ em queda de $2,0\text{ m}$ vs. $135\text{–}155\text{ cm}$ da bola de campo, além das categorias menores CBFS Sub-13 `55–58 cm` / Sub-09 `52–55 cm` e variantes `Size 58`) demonstra por que **uma bola de futsal jamais pode ser simulada reduzindo o tamanho de uma bola de futebol de campo**:
1. **Assimetria Extrema entre Fase de Deformação e Fase de Reformação (`Peacock et al. 2017` — Adidas Conext15 Futsal Size 4):**
   - No impacto mecânico controlado ($v_{\text{pé}} = 16,7 \pm 0,02\text{ m/s}$, $m = 0,42\text{ kg}$, $P = 73,5\text{ kPa}$, filmagem a $4\,000\text{ Hz}$), a bola de futsal atinge $v_{\text{saída}} = 19,8 \pm 0,1\text{ m/s}$, tempo de contato **$t_c = 10,6 \pm 0,1\text{ ms}$**, deformação máxima **$\delta_{\max} = 5,2 \pm 0,1\text{ cm}$** ($52\text{ mm}$) e **$\text{COR}_{\text{pé-bola}} = 0,51 \pm 0,01$**.
   - Crucialmente, a força média na fase de compressão é de **$1\,137 \pm 19\text{ N}$** ($\Delta v_1 = 13,1 \pm 0,2\text{ m/s}$), mas cai para apenas **$488 \pm 27\text{ N}$** na fase de restituição ($\Delta v_2 = 6,7 \pm 0,3\text{ m/s}$, força média global $789 \pm 10\text{ N}$). Essa razão de rigidez secante efetiva **$k_0 \approx \frac{1137}{0,052} \approx 22\,000\text{ N/m}$** combinada com alto amortecimento ($\zeta \approx 0,19, c \approx 36\text{ N}\cdot\text{s/m}$ para $\text{COR} = 0,55$) decorre de arquiteturas internas específicas (camadas de espuma `EVACEL` / `EPDM 5,0 mm` / enchimento de poliéster / câmaras de butil com negro de fumo ou espuma PU interna).
2. **Queda Acentuada do COR com a Velocidade de Impacto (`Syed Shazali et al. 2021`) e Sensibilidade à Pressão (`Bjelica et al. 2018`):**
   - Em ensaios de queda sobre placa de aço ($0,5\text{ m}, 1,0\text{ m}, 1,5\text{ m}$), o COR da mesma bola Adidas Size 4 cai de **$0,5448$** ($v \approx 3,13\text{ m/s}$, $\delta_n = 2,065\text{ mm}$, perda de energia $70,3\%$) para **$0,4538$** ($v \approx 4,43\text{ m/s}$, $\delta_n = 3,010\text{ mm}$, perda $79,4\%$) e **$0,3812$** ($v \approx 5,42\text{ m/s}$, $\delta_n = 3,874\text{ mm}$, perda **$85,5\%$**!). No motor, a LUT `COR_BY_SPEED` ($0,60$ em baixa vel. $\to 0,55$ em $6,3\text{ m/s}$ da queda de $2\text{ m} \to 0,45$ em $30\text{ m/s}$) acoplada às leis de pressão $k(P) = 22\,000 (P/70\,000)^{0,65}$ e $e(P) = \text{clamp}(e_0 + 0,20(P/70\,000 - 1), \; 0,35, \; 0,65)$ faz com que pancadas fortes "morram" rapidamente na quadra.
3. **Cadeia Cinemática Dominada pelo Piso (`Impacto $\to$ Poucos Rebotes $\to$ Slip/Stick $\to$ Rolamento Dominante`) e Decaimento Separado do Spin Axial ($\lambda_{\text{axial}} = 1,2\text{–}2,0\text{ s}^{-1}$):**
   - Como a bola de futsal perde $70\%\text{ a }85\%$ da energia vertical por quique, ela entra rapidamente em contato contínuo com o piso de quadra (PU esportivo, madeira, PVC, borracha, concreto). O motor separa estritamente a componente de rolamento ($\vec{\omega}_{\text{roll}} \to \frac{\hat{n} \times \vec{v}_{\text{plane}}}{R}$ sincronizada suavemente por `blend = 1 - exp(-20 * dt)` com desaceleração $a_{\text{roll}} = C_{rr} g \approx 0,28\text{–}0,50\text{ m/s}^2$) da **componente axial de giro tipo pião** em torno da normal do piso ($\vec{\omega}_{\text{axial}} = (\vec{\omega}\cdot\hat{n})\hat{n}$), que decai exponencialmente com $\lambda_{\text{axial}} = 1,2\text{ a }2,0\text{ s}^{-1}$ sem frear artificialmente o rolamento!

### 13. Bolas Pneumáticas Leves de Baixa Pressão (`LowPressureLightShell` — Vôlei Indoor Tamanho 5), Anisotropia de Painel/Textura na *Drag Crisis* (`Mikasa V200W` vs. `MVA200` vs. `Molten V5M5000`), Ruído Correlacionado Ornstein-Uhlenbeck no *Float Serve* e Lei de Potência de Magnus ($F_M \propto n^{0,8} V^{2,4}$)
A análise exaustiva da bola de **Vôlei Indoor** (Tamanho 5 FIVB $65\text{–}67\text{ cm}$, massa baixa $260\text{–}280\text{ g}$, pressão manométrica muito baixa $0,30\text{–}0,325\text{ kgf/cm}^2 \approx 29,4\text{–}31,9\text{ kPa}$, força de impacto FIVB de $387,5\text{–}402,5\text{ N}$ e rebote de $60\text{–}66\text{ cm}$ em queda de $1,0\text{ m}$) introduz comportamentos aerodinâmicos e mecânicos únicos ao motor:
1. **Diferenciação Estrutural e Aerodinâmica Entre Arquiteturas Comerciais Reais (`Hong et al. 2020`, `Tamaru et al. 2021`, `Asai et al. 2010/2012`, `Thomas Thesis`):**
   - Mesmo mantendo exatamente a mesma massa ($0,269 \pm 0,002\text{ kg}$), diâmetro ($0,200\text{ m}$ no túnel ou $0,210\text{ m}$ nominal) e pressão ($0,300\text{ kgf/cm}^2$), a arquitetura de painéis e microtextura altera drasticamente o número de Reynolds crítico ($Re_{cr}$), a velocidade da *drag crisis* ($v_c$) e a sensibilidade à orientação espacial da bola (Faces A vs. B):
     - **Mikasa V200W** (18 painéis laminados, microfibra `CLARINO` + PU com `Nano Balloon Silica`, superfície *Double Dimple*): baixa anisotropia de orientação ($Re_{cr} \approx 2,9\times 10^5 \text{ [A]} \text{ vs. } 2,7\times 10^5 \text{ [B]}$, $v_c \approx 21,8\text{ vs. }20,3\text{ m/s}$, $C_{D,\min} \approx 0,17\text{ vs. }0,15$).
     - **Mikasa MVA200** (8 painéis em forma de chama, $\sim 32\,000$ dimples com profundidade medida $0,127\text{ mm}$ e largura $1,499\text{ mm}$, comprimento total de juntas $2,514\text{ m}$): maior dependência de orientação ($Re_{cr} \approx 2,7\times 10^5 \text{ [A]} \text{ vs. } 3,1\times 10^5 \text{ [B]}$, $v_c \approx 20,3\text{ vs. }23,3\text{ m/s}$, $C_{D,\min} \approx 0,14\text{ vs. }0,13$).
     - **Molten V5M5000** (18 painéis termo-soldados / laminados, tecnologia `FLISTATEC` com relevo hexagonal *honeycomb* elevado de altura $0,127\text{ mm}$ e largura $0,864\text{ mm}$): altíssima sensibilidade à orientação ($Re_{cr} \approx 2,2\times 10^5 \text{ [A]} \text{ vs. } 2,8\times 10^5 \text{ [B]}$, $v_c \approx 16,5\text{ vs. }21,0\text{ m/s}$, $C_{D,\min} \approx 0,16\text{ vs. }0,14$) e salto de mais de **$4\times$** no desvio-padrão da força lateral de *float* a $15\text{ m/s}$ apenas girando a orientação dos painéis ($\text{SD}_{\text{side}} = 0,19\text{ N}$ na Face A vs. $0,80\text{ N}$ na Face B!).
2. **Simulação Estocástica Correlacionada de *Float Serve* (`Ornstein-Uhlenbeck` / $\tau_{\text{float}} = 0,15\text{ s}$) Modulando Spin Baixo ($S \le 0,08$), Janela de Crise e Orientação:**
   - A literatura experimental (`Asai`, `Tamaru`, `Reiser et al. 2020` em 92 saques reais a $v_0 = 17,79 \pm 0,99\text{ m/s}$) comprova que **float serve não exige $\omega = 0$ exato**, mas sim rotação baixa ("*almost nil*"). O motor ativa o *float* suavemente pela função peso $W_S(S) = 1 - \text{smoothstep}(0,02, \; 0,08, \; S)$ onde $S = \frac{\omega R}{V}$, janela de velocidade $W_V(V)$ centrada na crise de arrasto ($18\text{ m/s}$) e dois processos estocásticos contínuos de Ornstein-Uhlenbeck independentes (`float_noise_side` e `float_noise_vertical` com tempo de correlação $\tau_{\text{float}} = 0,15\text{ s}$ e amplitude de referência $F_{\text{float,RMS}}(15\text{ m/s}) = 0,65\text{ N}$ na síntese canônica), evitando o erro clássico de ruído branco por frame (`random(-1, 1)`).
3. **Lei Empírica de Magnus para Vôlei Indoor (`Kao et al. 1994`) e Rigidez Cúbica Escalonada por Pressão ($F = s_p(k_1 x + k_3 x^3)$):**
   - Como os ensaios modernos de túnel de vento (V200W/MVA200/V5M5000) medem sustentação/força lateral com a bola **fixa sem rotação** (assimetria de esteira, não efeito Magnus), o motor separa estritamente a sustentação de esteira fixa da força de Magnus rotacional, implementada pela lei experimental de bola olímpica indoor $F_M = 4,1\times 10^{-5}\, n^{0,8}\, V^{2,4}\text{ N}$ ($n = \frac{|\vec{\omega}_\perp|}{2\pi}\text{ rev/s} \in [3, 8]\text{ rps}$, $V \in [15, 35]\text{ m/s}$, $R^2 = 0,946$, equivalente a $C_L \approx 0,00197\, n^{0,8} V^{0,4}$).
   - No impacto, a baixa pressão nominal ($P_0 = 31,0\text{ kPa}$) governa tanto a mola não-linear $F(x, P) = \left(0,4 + 0,6\frac{P}{31,0}\right)(20\,000\,x + 3,0\times 10^7\,x^3)$ — calibrada exatamente para produzir **$401\text{ N}$ em $x = 15\text{ mm}$** (dentro da janela de homologação FIVB de $387,5\text{–}402,5\text{ N}$ com tempo de contato no piso $t_c \approx 10\text{ ms}$ vs. contato mão–bola no *spike* de $t_{\text{hand}} = 16\text{–}27\text{ ms}$ e $F_{\text{hand}} = 416 \pm 99\text{ N}$) — quanto a curva $\text{COR}(v_n, P) = \text{clamp}\big(e_0(v_n)\,[1 + 0,77(P/31,0 - 1)],\; 0,45,\; 0,90\big)$, reproduzindo a queda experimental de rebote com a despressurização (`Bjelica & Gardašević 2018`, `Schneider et al. 2019`).

---

## Parte II — Análise Detalhada por Modalidade

---

# 1. Bola de Futebol de Campo (`Futebol de campo` — Tamanho 5)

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

---

# 2. Bola de Basquete (`Basquete` — Tamanho 7 Principal + Variantes 6, 5 e 3×3)

## 2.1. Envelopes Regulamentares e Certificação (FIBA 2026, NBA e WNBA)

### A. FIBA Official Basketball Rules 2026 — *Basketball Equipment v1.0* (em vigor desde 01/10/2026)

| Classe / Categoria | Circunferência $[R]$ | Massa $[R]$ | Diâmetro Equivalente $D = C/\pi$ $[D]$ | Raio Equivalente $R$ $[D]$ | Notas da Regra FIBA |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **FIBA Size 7** (Masculino) | $750\text{ – }770\text{ mm}$ | $580\text{ – }620\text{ g}$ | $238,7\text{ – }245,1\text{ mm}$ | $0,1194\text{ – }0,1226\text{ m}$ | Até $12$ canais/costuras; largura máx. de canal $6,35\text{ mm}$ |
| **FIBA Size 6** (Feminino) | $715\text{ – }730\text{ mm}$ | $510\text{ – }550\text{ g}$ | $227,6\text{ – }232,4\text{ mm}$ | $0,1138\text{ – }0,1162\text{ m}$ | Mesma exigência de esfericidade e rebote |
| **FIBA Size 5** (Juvenil) | $685\text{ – }700\text{ mm}$ | $465\text{ – }495\text{ g}$ | $218,0\text{ – }222,8\text{ mm}$ | $0,1090\text{ – }0,1114\text{ m}$ | — |
| **FIBA 3×3** (Oficial) | $720\text{ – }740\text{ mm}$ | $580\text{ – }620\text{ g}$ | $229,2\text{ – }235,5\text{ mm}$ | $0,1146\text{ – }0,1178\text{ m}$ | **Híbrida:** Circunferência de Size 6 com massa de Size 7 |

- **Ensaio Oficial de Quique FIBA:** Bola largada com a **parte inferior a $\approx 1,80\text{ m}$** deve retornar com a **parte inferior a $\approx 1,035\text{–}1,085\text{ m}$** ($\text{COR}_{\text{aparente}} \approx \sqrt{1,06 / 1,80} \approx 0,767$).

### B. NBA e WNBA Official Rulebooks
- **NBA (Size 7):** Circunferência nominal $29,5\text{ in}$ ($749,3\text{ mm} \implies D \approx 238,5\text{ mm}$), massa nominal de classe $22\text{ oz}$ ($623,7\text{ g}$), pressão regulamentar **$7,5\text{ a }8,5\text{ psi}$** ($51,7\text{ a }58,6\text{ kPa}$ manométricos).
- **WNBA (2025 Rulebook, Size 6):** Circunferência $28,5\text{–}29,0\text{ in}$ ($723,9\text{–}736,6\text{ mm} \implies D \approx 230,4\text{–}234,5\text{ mm}$), massa $18\text{–}20\text{ oz}$ ($510\text{–}567\text{ g}$), pressão regulamentar **$7,0\text{ psi}$** ($48,3\text{ kPa}$).

---

## 2.2. Catálogo de Modelos Comerciais Identificados e Anatomia Multicamada

### A. Comparativo de Bolas Comerciais Competitivas (Wilson, Molten e Spalding)

| Modelo / SKU | Tam. | Uso | Massa $[F/R]$ | Diâmetro Equiv. $[D]$ | Pressão | Cobertura e Construção Interna | Painéis e Canais / Textura | $I_{\text{casca}} = \frac{2}{3}mR^2$ $[D]$ |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- | :--- | :---: |
| **Wilson NBA Official** (`WZ10025` / `WTB7500ID07`, 2021) | 7 | Indoor | $623,7\text{ g}$ ($22\text{ oz}$ classe) | $238,5\text{ mm}$ ($29,5"$) | $7,5\text{–}8,5\text{ psi}$ $[R]$ | Couro genuíno **Horween** 100% leather (sofre *break-in*: amacia e ganha grip com uso) + carcaça + *inflation-retention lining* + bladder | $8$ painéis; *NBA Pro Seams* | $0,00591\text{ kg}\cdot\text{m}^2$ |
| **Wilson WNBA Official** (`WZ10058` / `WTB5000ID06R`, 2021) | 6 | Indoor | $510\text{–}567\text{ g}$ $[R]$ | $230,4\text{–}234,5\text{ mm}$ | $7,0\text{ psi}$ $[R]$ | *Micro-Touch Composite Leather* (100% composite) + *Extended Range Tech* + *Super Soft Core* (redistribuição deliberada de massa) | Config. liga; *Composite Pebbled Channels* + micro-pebbling duplo | $0,00452\text{–}0,00520\text{ kg}\cdot\text{m}^2$ |
| **Wilson NCAA Evo NXT** (`WZ10033`, 2019) | 7 | Indoor | $623,7\text{ g}$ ($22\text{ oz}$ classe) | $238,5\text{ mm}$ ($29,5"$) | $7,0\text{ psi}$ $[F]$ | 100% PU *Micro-Touch Composite* + *Super Soft Core* + *Extended Range Tech* (redistribuição radial de massa para spin/longa distância) | *Composite Pebbled Channels* | $0,00591\text{ kg}\cdot\text{m}^2$ |
| **Molten BG5000** (`B7G5000`, 2019) | 7 | Indoor (FIBA) | $580\text{–}620\text{ g}$ $[F/R]$ | $238,7\text{–}245,1\text{ mm}$ FIBA* | $6\text{–}8\text{ psi}$ ($0,4\text{–}0,5\text{ bar}$) | **5 camadas:** Couro natural *top-grain* $\to$ *EVA foam backing* ($+35\%$ espuma) $\to$ *nylon winding* $\to$ *high-foamed rubber carcass* $\to$ *butyl bladder* | $12$ painéis (Giugiaro); topo do *pebble* com **$5,33\text{ mm}^2$** (vs. $2,74\text{ mm}^2$ conv., $+95\%$ área) | $0,00551\text{–}0,00621\text{ kg}\cdot\text{m}^2$ |
| **Molten BG5000** (`B6G5000`, 2019) | 6 | Indoor (FIBA) | $\approx 549\text{ g}$ $[F]$ ($510\text{–}550\text{ g}$ $[R]$) | $227,6\text{–}232,4\text{ mm}$ FIBA* | $4,35\text{–}5,80\text{ psi}$ ($0,3\text{–}0,4\text{ bar}$) | Mesma arquitetura de 5 camadas com EVA + borracha espumada + nylon + butil | $12$ painéis; textura flattop $+95\%$ área | $0,00440\text{–}0,00508\text{ kg}\cdot\text{m}^2$ |
| **Spalding Legacy TF-1000** (`SPA0104`, 2014+) | 7 | Indoor | $567\text{–}624\text{ g}$ ($20\text{–}22\text{ oz}$) | $238,5\text{ mm}$ ($29,5"$) | $8,0\text{ psi}$ $[F]$ | Cobertura *wet-grip microfiber composite* + carcaça acolchoada + *nylon winding* + *rotationally balanced butyl bladder* | Canais profundos (*Shooter's Seam*) | $0,00538\text{–}0,00591\text{ kg}\cdot\text{m}^2$ |
| **Wilson FIBA 3×3** (`WZ10018` / `WTB0533XB`) | 3×3 | Indoor / Outdoor | $580\text{–}620\text{ g}$ (Size 7) | $229,2\text{–}235,5\text{ mm}$ (Size 6) | FIBA | *Wave Triple Threat Technology* + *Cushion Core* | Sulcos extras ($4\times$ pontos de grip) + *Pebbled Rubber Channels* | $0,00508\text{–}0,00573\text{ kg}\cdot\text{m}^2$ |

*(\*Nota de Auditoria: O site comercial da Molten Brasil lista circunferências de $749\text{–}790\text{ mm}$ para B7G5000 e $720\text{–}740\text{ mm}$ para B6G5000, conflitando com a norma FIBA vigente. O banco de dados marca `sourceConflict = true` e prioriza o envelope FIBA).*

### B. Anatomia Multicamada, Espessuras e Inércia em Patentes e Amostras Medidas
1. **Momento de Inércia Publicado para Construção Multicamada Size 7 (Patente Wilson US20160107046A1):**
   - Para uma bola Size 7 de $m = 0,600\text{ kg}$ e $R = 0,120\text{ m}$, o momento de inércia reportado é **$I = 54,41\text{ kg}\cdot\text{cm}^2 = 0,005441\text{ kg}\cdot\text{m}^2$** (`PatentReference`).
   - Corresponde a um fator de inércia adimensional **$\alpha = \frac{I}{mR^2} \approx 0,6297$** (abaixo dos $0,6667$ da casca matemática infinitamente fina, refletindo a espessura real da parede e a massa interna do bladder/winding).
2. **Espessura Global Medida (Georgallas & Landry, 2016 — Wilson `WTB0935`):**
   - Massa medida: **$0,5929\text{ kg}$**; raio desinflado: **$0,1175\text{ m}$**; espessura global da parede: **$3,10 \pm 0,09\text{ mm}$** (`MeasuredExactModel`).
3. **Referência Histórica de Camadas (Patente Lisco US5310178A, 1994 — `generic_basketball_construction_reference`):**
   - Câmara (*bladder*): parede $\approx 0,82\text{ mm}$, massa $\approx 140\text{–}150\text{ g}$ (85% borracha butílica sintética + 15% natural).
   - Enrolamento (*winding*): nylon 66 ou nylon/poliéster, espessura $\approx 0,3\text{–}0,7\text{ mm}$ ($\approx 2\,100\text{ m}$ de fio).
   - Carcaça de borracha: $\approx 1,8\text{–}2,0\text{ mm}$.
   - Painel externo de PU: $\approx 1,8\text{ mm}$ (faixa reivindicada $0,1\text{–}2,5\text{ mm}$).
4. **Rebote Comparativo Airless vs. Pressurizada (KCI 2025):**
   - **Wilson Evolution Size 7 a $8,0\text{ psi}$:** Rebote medido a laser de **$1,35\text{ m}$** (contra $1,30\text{ m}$ da bola airless no mesmo protocolo).

---

## 2.3. Comportamento Dinâmico Experimental (Impacto, Atrito, Umidade e Voo)

### A. Parâmetros de Impacto NBA e Dependência com Pressão e Deformação
1. **Identificação Experimental de Bola NBA a $8,0\text{ psi}$ ($55\text{ kPa}$) (Okubo & Hubbard):**
   - $m = 0,591\text{ kg}$, $R = 0,120\text{ m}$, $C_D = 0,54$ (baixa velocidade).
   - **Rigidez dinâmica de impacto:** $k \approx \mathbf{45\,000\text{ N/m}}$ ($45\text{ kN/m}$).
   - **Tempo de contato contra tabela (*backboard*):** $t_c = \mathbf{11\text{ a }12\text{ ms}}$ (coincide exatamente com $\pi\sqrt{m/k} \approx 11,5\text{ ms}$).
   - **Amortecimento viscoso equivalente:** $c = \mathbf{11\text{ a }24\text{ N}\cdot\text{s/m}}$ (valor central **$18\text{ N}\cdot\text{s/m}$**, $\zeta = \frac{c}{2\sqrt{km}} \approx 0,055$).
   - **Queda do COR com a velocidade normal de impacto:**
     - $v_{n,\text{in}} = 1,92\text{ m/s} \to v_{n,\text{out}} = 1,73\text{ m/s} \implies \mathbf{e \approx 0,900}$
     - $v_{n,\text{in}} = 2,30\text{ m/s} \to v_{n,\text{out}} = 1,92\text{ m/s} \implies \mathbf{e \approx 0,835}$
     - $v_{n,\text{in}} = 3,02\text{ m/s} \to v_{n,\text{out}} = 2,40\text{ m/s} \implies \mathbf{e \approx 0,795}$
2. **Compressão Não-Linear em Placa Plana — Wilson NCAA Game Ball (Patente US10252118B2):**
   - A **$7\text{ psi}$**: $\delta = 1\text{ cm} \to F = 18,1\text{–}18,5\text{ lbf}$ ($\approx 80,5\text{–}82,3\text{ N}$); $\delta = 2\text{ cm} \to F = 41,8\text{–}42,2\text{ lbf}$ ($\approx 185,9\text{–}187,7\text{ N}$).
   - A **$8\text{ psi}$**: $\delta = 1\text{ cm} \to F = 18,9\text{–}19,1\text{ lbf}$ ($\approx 84,1\text{–}85,0\text{ N}$); $\delta = 2\text{ cm} \to F = 44,9\text{–}45,3\text{ lbf}$ ($\approx 199,7\text{–}201,5\text{ N}$).
   - Demonstra endurecimento progressivo ($F = k_1(P)\delta + k_2\delta^2$): dobrar a deformação de $1\text{ para }2\text{ cm}$ exige mais que o dobro da força.
   - A mesma patente documenta variação de altura de rebote com a pressão ($6, 7, 8\text{ psi}$) e com a orientação ($47,8", 50,0", 51,5"$ na orientação 1 vs. $44,1", 48,4", 50,2"$ na orientação 2).
3. **COR e Rigidez Modal vs. Pressão (Georgallas & Landry 2016; Winarski et al. 2025; Njock-Libii):**
   - **Georgallas & Landry (Wilson WTB0935):** Quedas de $0,75\text{ m}$ ($\approx 3,8\text{ m/s}$) e $1,50\text{ m}$ ($\approx 5,4\text{ m/s}$) de $0\text{ a }100\text{ kPa}$ manométricos; acima de $25\text{ kPa}$, COR sobe monotonicamente com $P$; em baixas pressões, $\delta_{\max} \approx 2\text{ cm}$.
   - **Winarski et al. (2025, Bola A12N Size 7):** Dobrar a pressão de $34,47\text{ kPa}$ para $68,94\text{ kPa}$ eleva a rigidez modal radial em **$\sim 25\%$** ($16,46\text{–}16,81\text{ kN/m} \to 20,75\text{–}21,03\text{ kN/m}$) e reduz a razão de amortecimento modal de **$4,07\%$ para $2,72\%$**.
   - **Njock-Libii ($1,4\text{ a }13,6\text{ psi}$, quedas de $4, 6\text{ e }8,7\text{ ft}$):** Pressão $\uparrow \implies$ tempo de contato $t_c \downarrow$, energia perdida $\downarrow$, rebote $\uparrow$.

### B. Tribologia Bola–Superfície e o Colapso de Atrito com Suor/Umidade
Estudo experimental comparativo com quatro bolas Size 7 ($29,5"$, $n=5$ repetições por condição) em madeira (*hardwood*), vidro, acrílico e metal:

| Modelo Comercial (Size 7) | Hardwood Seco ($\mu_s$) | Hardwood Úmido / Solução Salina ($\mu_s$) | Vidro Seco ($\mu_s$) | Acrílico Seco ($\mu_s$) | Metal Powder-Coated ($\mu_s$) | Comportamento Tribológico |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Spalding `071339279`** (NBA Synthetic) | **$1,54 \pm 0,084$** | **$0,57$** ($-63\%$) | $1,22$ | $0,96$ | $0,81$ | Cobertura sintética gruda intensamente no seco, mas perde mais da metade do grip quando molhada com suor! |
| **Spalding `64-530E`** (NBA Leather) | **$0,42 \pm 0,087$** | **$0,42$** ($0\%$) | — | — | — | Couro novo (sem *break-in*) tem baixo atrito seco, mas é insensível à película salina. |
| **Wilson `2189029`** (NCAA Game Ball) | **$0,93 \pm 0,019$** | **$0,70$** ($-25\%$) | $1,10$ | $0,64$ | $0,62$ | Equilíbrio intermediário muito consistente. |
| **Spalding Playground** (Borracha) | **$1,01 \pm 0,036$** | **$0,72$** ($-29\%$) | — | — | — | Boa aderência geral. |

### C. Impacto Oblíquo e Conversão Rotação $\to$ Translação (Rocha et al., SciELO)
- Lançamento horizontal de bola de basquete ($m = 0,301\text{ kg}$, altura $1,5\text{ m}$) com rotação prévia contra piso emborrachado rugoso:
- No primeiro impacto, a velocidade horizontal aumentou de **$v_{x,\text{in}} \approx 0,337\text{ m/s}$ para $v_{x,\text{out}} \approx 0,446\text{ m/s}$** ($\beta = v_{x,\text{out}} / v_{x,\text{in}} \approx \mathbf{1,325}$), provando a conversão direta de energia cinética rotacional em translacional quando $R\omega > v_t$, seguida de inversão do sentido do atrito entre quiques sucessivos.

### D. Aerodinâmica Experimental Size 7: Crise de Arrasto, Pressão, Canais e Desgaste (Zhang et al., 2026)
Ensaios em túnel de vento ($2,6\text{ a }17,2\text{ m/s}$, balança ATI de 6 componentes a $1000\text{ Hz}$ por $30\text{ s}$) com bolas Size 7 da **CUBAL** (*pebbled*) e **Li-Ning** (*ribbed/grooved*):
1. **Crise de Arrasto Precoce:**
   - Baixa velocidade ($\le 4,0\text{ m/s}$): **$C_D \approx 0,50\text{ – }0,55$** (consistente com o $0,54$ de Okubo & Hubbard).
   - Transição crítica em **$Re_c \approx 6,9\times 10^4\text{ a }8,9\times 10^4$** (velocidade crítica **$v_c \approx 5,2\text{ m/s}$**, janela de $4,0\text{ a }7,0\text{ m/s}$).
   - Regime pós-crítico ($\ge 7,0\text{ m/s}$): **$C_D \approx 0,30\text{ – }0,40$** (valor central **$0,36$**).
2. **Influência da Pressão Interna no Arrasto ($0,3,\; 0,4,\; 0,5\text{ e }0,6\text{ bar}$):**
   - Abaixo de $10\text{ m/s}$, bolas subinfladas ($0,3\text{ bar}$) apresentam $C_D$ até **$15,4\%$ maior** devido à microdeformação e vibração da casca; acima de $10\text{ m/s}$ as curvas convergem.
3. **Anisotropia Forte dos Canais (Yaw $0^\circ, 45^\circ, 90^\circ$ a $0,5\text{ bar}$):**
   - Yaw $90^\circ$ atingiu **$176,5\%$** do $C_D$ de $0^\circ$ abaixo de $10\text{ m/s}$, e até **$139,3\%$** acima de $10\text{ m/s}$.
4. **Influência do Desgaste (`surfaceWear`):**
   - Bolas usadas apresentaram $C_D$ até **$116,7\%$ maior** que a bola nova em certos regimes de velocidade.

---

## 2.4. Síntese Oficial para o Motor: Perfil `BasketballPhysics` (`Default_v1` — Size 7)

| Parâmetro do Motor | Símbolo / Campo | Valor Recomendado | Unidade (SI) | Faixa Observada / Contexto | Classificação (`EvidenceLevel`) |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **Massa** | `mass` | **$0,600$** | $\text{kg}$ | $0,580\text{ – }0,620\text{ kg}$ (FIBA 7); $0,591\text{–}0,593\text{ kg}$ (ensaios) | `BASEADO EM DADOS` (`MeasuredExactModel`) |
| **Raio externo** | `radius` | **$0,120$** | $\text{m}$ | $0,119\text{ – }0,123\text{ m}$ (Size 7); $A = \pi R^2 \approx 0,04524\text{ m}^2$ | `BASEADO EM DADOS` |
| **Momento de Inércia** | `inertia` | **$0,00544$** | $\text{kg}\cdot\text{m}^2$ | $0,005441\text{ kg}\cdot\text{m}^2$ publicado ($\alpha \approx 0,6297$) | `BASEADO EM DADOS` (`PatentReference`) |
| **Pressão Manométrica Ref.** | `pressure_kpa` | **$55,0$** ($\approx 8,0\text{ psi}$) | $\text{kPa}$ | $34\text{ – }69\text{ kPa}$ (ensaios); até $100\text{ kPa}$ | `BASEADO EM DADOS` |
| **Rigidez Dinâmica ($55\text{ kPa}$)** | `reference_stiffness` | **$45\,000$** | $\text{N/m}$ | $\approx 45\text{ kN/m}$ (impacto); $16,5\text{–}21\text{ kN/m}$ (modal) | `BASEADO EM DADOS` |
| **Expoente Pressão-Rigidez** | `stiffness_pressure_exp` | **$0,33$** | adim. | $k(P) = 45\,000 (P / 55)^{0,33}$ | `DERIVADO` |
| **Deformação Típica ($3\text{ m/s}$)** | `typical_deformation` | **$0,011$** (cap $0,025$) | $\text{m}$ | $7\text{ – }22\text{ mm}$ ($2\text{–}6\text{ m/s}$) | `DERIVADO` |
| **Duração do Contato ($55\text{ kPa}$)** | `contact_duration` | **$0,0115$** ($11,5\text{ ms}$) | $\text{s}$ | $11\text{ – }12\text{ ms}$ medidos contra tabela | `BASEADO EM DADOS` |
| **Amortecimento Viscoso ($c$)** | `damping` | **$18,0$** ($\zeta \approx 0,055$) | $\text{N}\cdot\text{s/m}$ | $11\text{ – }24\text{ N}\cdot\text{s/m}$ | `BASEADO EM DADOS` |
| **COR Nominal ($3\text{ m/s}, 55\text{ kPa}$)** | `cor_base` | **$0,82$** | adim. | $0,72\text{ – }0,90$ conforme $v_n$ e $P$ | `DERIVADO` |
| **COR Curva ($0 \to 10\text{ m/s}$)** | `cor_lut` | **$0,88 \to 0,82 \to 0,72$** | adim. | $\le 2\text{ m/s}: 0,88$; $3\text{ m/s}: 0,82$; $6\text{ m/s}: 0,76$; $\ge 10\text{ m/s}: 0,72$ | `BASEADO EM DADOS / JOGO` |
| **Sensibilidade Log COR-Pressão** | `cor_pressure_log` | **$0,06$** | adim. | $\Delta e_P = 0,06 \ln(P / 55)$, clamp $[0,68,\; 0,91]$ | `APROXIMAÇÃO PARA JOGO` |
| **Atrito Estático (Parquet Seco)** | `static_friction` | **$0,85$** | adim. | $0,42$ (couro novo) a $1,54$ (sintética) em hardwood | `DERIVADO / REPRESENTATIVO` |
| **Atrito Cinético (Parquet Seco)** | `kinetic_friction` | **$0,65$** | adim. | $\mu_k < \mu_s$ calibrado por superfície | `APROXIMAÇÃO PARA JOGO` |
| **Resistência ao Rolamento ($C_{rr}$)** | `rolling_resistance` | **$0,025$** (madeira) | adim. | $0,025$ (parquet) a $0,045$ (concreto) | `APROXIMAÇÃO PARA JOGO` |
| **Arrasto Subcrítico $\to$ Supercrítico** | `cd_low` $\to$ `cd_high` | **$0,52 \to 0,36$** | adim. | Transição `smoothstep` entre $4,0\text{ e }7,0\text{ m/s}$ | `BASEADO EM DADOS` |
| **Coeficiente Magnus ($C_L$)** | `cl_model` | **$\min(0,25,\; 0,60 S_p)$** | adim. | Modelo linear saturado em $0,25$ | `APROXIMAÇÃO PARA JOGO` |
| **Decaimento de Spin Aéreo** | `spin_decay_air` | **$0,03$** | $\text{s}^{-1}$ | $\omega(t) = \omega_0 e^{-0,03 t}$ ($\sim 3\%/\text{s}$ no ar) | `APROXIMAÇÃO PARA JOGO` |

*(Variantes rápidas por tamanho: **Size 6 Feminino/WNBA**: $m = 0,535\text{ kg}, R = 0,115\text{ m}, I = 0,00446\text{ kg}\cdot\text{m}^2, P_{\text{ref}} = 48,3\text{ kPa}$; **FIBA 3×3**: $m = 0,600\text{ kg}, R = 0,116\text{ m}, I = 0,00508\text{ kg}\cdot\text{m}^2$).*

---

## 2.5. Equações, Curvas, LUTs e Tabela de Materiais do Motor (Basquete)

### A. Curvas de Arrasto, COR e Pressão (`BasketballPhysics`)

```rust
/// Curva de Restituição Normal Base COR(v_n) para Basquete Size 7 a P = 55 kPa
pub const BASKETBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.88),
    (2.0,  0.88),
    (3.0,  0.82),
    (4.0,  0.80),
    (6.0,  0.76),
    (10.0, 0.72),
];

/// Rigidez dinâmica dependente da pressão manométrica P (em kPa, ref = 55 kPa)
pub fn basketball_stiffness(pressure_kpa: f64) -> f64 {
    let p = pressure_kpa.max(5.0);
    45_000.0 * (p / 55.0).powf(0.33)
}

/// COR dependente da velocidade normal, pressão (kPa) e escala da superfície
pub fn basketball_cor(vn_abs: f64, pressure_kpa: f64, surface_restitution_scale: f64) -> f64 {
    let e_vel = interpolate_lut(BASKETBALL_COR_LUT, vn_abs);
    let p = pressure_kpa.max(5.0);
    let e_press = (e_vel + 0.06 * (p / 55.0).ln()).clamp(0.68, 0.91);
    (e_press * surface_restitution_scale).clamp(0.0, 0.95)
}

/// Coeficiente de arrasto CD(v_air, P) com crise de arrasto entre 4.0 e 7.0 m/s
pub fn basketball_drag_coeff(speed: f64, pressure_kpa: f64) -> f64 {
    let cd_base = if speed <= 4.0 {
        0.52
    } else if speed >= 7.0 {
        0.36
    } else {
        let t = smoothstep(4.0, 7.0, speed);
        lerp(0.52, 0.36, t)
    };
    // Fator opcional de subinflação em baixas velocidades (< 10 m/s)
    let p_factor = if speed < 10.0 {
        let under = ((55.0 - pressure_kpa) / 25.0).clamp(0.0, 1.0);
        1.0 + 0.08 * under
    } else {
        1.0
    };
    cd_base * p_factor
}
```

### B. Deformação Visual e Tempo de Contato Analíticos
- **Compressão máxima estimada:**
  $$\delta_{\max}(v_n, P) = \text{clamp}\left(|v_n| \sqrt{\frac{m_{\text{eff}}}{k(P)}},\; 0,0,\; 0,025\text{ m}\right)$$
- **Duração do contato:**
  $$t_c(P) = \pi \sqrt{\frac{m_{\text{eff}}}{k(P)}} \quad (\approx 11,5\text{ ms a }55\text{ kPa})$$

### C. Matriz de Materiais de Contato para Basquete (`MaterialPhysics`)
Diferente do futebol (onde a bola interage primordialmente com gramados), a bola de basquete exige pares tribológicos específicos para **quadra de madeira (seca e suada/molhada), tabela de vidro e aro metálico**:

| Superfície / Estrutura | $\mu_s$ (`staticFriction`) | $\mu_k$ (`dynamicFriction`) | $C_{rr}$ (`rollingResistance`) | `restitutionScale` | Contexto Experimental / Jogo |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Parquet / Madeira Seca** | **$0,85$** | **$0,65$** | **$0,025$** | **$1,00$** | Centro representativo entre couro ($0,42$) e sintética ($0,93\text{–}1,54$) |
| **Parquet / Madeira Molhada (Suor)** | **$0,55$** | **$0,40$** | **$0,025$** | **$0,98$** | Captura a queda brusca de aderência medida em solução salina |
| **Vidro / Tabela (*Backboard*)** | **$0,60$** | **$0,45$** | — | **$1,00$** | Baseado nos ensaios de vidro/acrílico e impacto Okubo & Hubbard |
| **Metal / Aro (*Rim*)** | **$0,50$** | **$0,38$** | — | **$0,95$** | Essencial para giros dramáticos da bola na borda do aro |
| **Piso Esportivo Sintético** | **$0,95$** | **$0,72$** | **$0,030$** | **$0,97$** | Quadras indoor modulares / poliuretano |
| **Borracha (*Outdoor Court*)** | **$1,05$** | **$0,78$** | **$0,035$** | **$0,94$** | Alta aderência tangencial (conversão forte spin $\leftrightarrow$ translação) |
| **Concreto Seco (*Streetball*)** | **$0,80$** | **$0,60$** | **$0,045$** | **$0,92$** | Maior desaceleração de rolamento e perda leve de COR |

---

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

# 4. Bola de Tênis de Campo (`tenis de campo` — ITF Type 2 Pressurizada + Variantes Type 1/3/HA, Pressureless, Triniti e Micro X)

## 4.1. Envelopes Regulamentares e Procedimentos de Homologação (ITF Technical Booklet 2026)

### A. Categorias Regulamentares Adultas (ITF Approved Tennis Balls, Classified Surfaces & Recognised Courts 2026)
A ITF reconhece sete categorias (quatro adultas/competitivas e três de transição infantil *Stage 1 Green / Stage 2 Orange / Stage 3 Red*). Para as quatro categorias adultas:

| Categoria ITF (2026) | Massa Oficial | Diâmetro Oficial | Rebote (Queda de $100\text{ in} = 254\text{ cm}$) | Deformação *Forward* (Carga $8,165\text{ kgf}$) | Especificação de Pressão Interna |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Type 1 — Fast** (Quadras lentas) | $56,0\text{ – }59,4\text{ g}$ | $65,4\text{ – }68,6\text{ mm}$ | $138\text{ – }151\text{ cm}$ ($\text{COR}_{\text{app}} \approx 0,737\text{–}0,771$) | $4,9\text{ – }6,0\text{ mm}$ (mais dura) | ITF não fixa valor nominal único |
| **Type 2 — Medium** (Padrão mundial) | $56,0\text{ – }59,4\text{ g}$ | $65,4\text{ – }68,6\text{ mm}$ | $135\text{ – }147\text{ cm}$ ($\text{COR}_{\text{app}} \approx 0,729\text{–}0,761$) | **$5,6\text{ – }7,4\text{ mm}$** (centro $6,5\text{ mm}$) | Pressurizada **ou** *Pressureless* (**$\le 7\text{ kPa} = 1\text{ psi}$**) |
| **Type 3 — Slow** (*Oversize*, $+6\%$ $D$) | $56,0\text{ – }59,4\text{ g}$ | **$70,0\text{ – }73,0\text{ mm}$** | $135\text{ – }147\text{ cm}$ ($\text{COR}_{\text{app}} \approx 0,729\text{–}0,761$) | $5,6\text{ – }7,4\text{ mm}$ | ITF não fixa pressão nominal geral |
| **High Altitude** ($>1219\text{ m}$) | $56,0\text{ – }59,4\text{ g}$ | $65,4\text{ – }68,6\text{ mm}$ | **$122\text{ – }135\text{ cm}$** ($\text{COR}_{\text{app}} \approx 0,693\text{–}0,729$) | $5,6\text{ – }7,4\text{ mm}$ | Explicitamente pressurizada (ou *pressureless* específica) |

### B. Condicionamento Laboratorial, Durabilidade (9 Games) e Classificação de Atrito de Quadra (ITF 2026/2027)
1. **Protocolo de Ensaio (*ITF Ball Approval Tests*):** `Aclimatação (≥24 h a 20 ± 2 °C e 60 ± 5% UR) -> Pré-compressão/condicionamento -> Massa -> Tamanho -> Deformação (Stevens) -> Rebote (2,54 m sobre granito/aço) -> Durabilidade`.
2. **Tolerâncias Máximas de Mudança após Ensaio Oficial de Durabilidade (Simulação de ~9 Games):**
   - **Variação de massa:** $\le \mathbf{0,4\text{ g}}$ (`CertificationStandard`)
   - **Variação de altura de rebote:** $\le \mathbf{4,0\text{ cm}}$ (`CertificationStandard`)
   - **Variação de deformação *forward*:** $\le \mathbf{0,08\text{ cm}}$ ($0,8\text{ mm}$) (`CertificationStandard`)
   - **Variação de deformação *return*:** $\le \mathbf{0,10\text{ cm}}$ ($1,0\text{ mm}$) (`CertificationStandard`)
3. **Classificação ITF de Coeficiente de Atrito Efetivo (COF) Bola–Quadra:**
   - **Baixo (*Low*):** $\le 0,55$
   - **Médio (*Medium*):** $0,56\text{ – }0,70$
   - **Alto (*High*):** $\ge 0,71$

---

## 4.2. Anatomia Interna, Momento de Inércia Experimental e Catálogo de Modelos Comerciais

### A. Núcleo de Borracha (*Core*), Pressão Interna e Cobertura de Feltro (*Cloth / Nap*)
1. **Formulação Típica do Composto do Núcleo Pressurizado (ITF — *Ball Manufacture*):**
   Duas meias-cascas vulcanizadas (*half-shells*) unidas em esfera oca com alta carga mineral para baixa permeabilidade a gás:
   - Borracha natural (*Natural rubber*): **$72\text{ partes}$**; Borracha de butadieno (*Butadiene rubber*): **$28\text{ partes}$**; Argila (*Clay*): **$40\text{ partes}$**; Carbonato de magnésio: **$8\text{ partes}$**; Carbonato de cálcio: **$20\text{ partes}$**; Óxido de zinco: **$2,5\text{ partes}$**; Enxofre: **$3,5\text{ partes}$**.
2. **Espessura da Parede de Borracha e Pressão Interna Conforme Arquitetura:**
   - **Pressurizada Convencional:** Parede de borracha de **$\sim 3,0\text{ a }3,4\text{ mm}$** (Rod Cross, *Sports Engineering* 1999; Patente Wilson US10918913B2 mede **$3,4\text{ mm}$** na *Wilson US Open Extra Duty*). Pressão interna manométrica típica de **$12\text{ a }15\text{ psi}$** ($\approx \mathbf{80\text{ a }103\text{ kPa}}$ manométricos / $\sim 1,8\text{ a }2,0\text{ atm}$ absolutos, conforme Nakajima et al. 2017, ficha técnica *Dunlop FORT* e patentes Wilson com lata a $14,7\text{ psi}$ e bola a $13,0\text{–}13,8\text{ psi}$).
   - **Não-Pressurizada (*Pressureless*) e Baixa Pressão Estrutural (*Triniti / ZERO G*):** Parede de borracha mais espessa, de **$\sim 4,0\text{ a }4,5\text{ mm}$** nas *pressureless* clássicas (Cross, 1999) até **$4,8\text{ mm}$** nos protótipos Wilson *ZERO G* ($3,7\text{ psi}$, Patente EP3616761B1 / US20200070010A1), onde a elasticidade da parede substitui o gás comprimido.
   - **Preenchimento Microcelular (**Tretorn Micro X**, introduzida em 1998):** Preenchida com **$1\text{ a }3\text{ g}$** de microesferas elastoméricas de célula fechada de **$15\text{ a }150\text{ \mu m}$** (tese NTU / Brody 2005).
3. **Estrutura, Espessura e Desgaste do Feltro (*Melton / Woven Felt*):**
   - **Espessura:** $\approx \mathbf{3,0\text{ mm}}$ novo (caindo para $\approx 2,0\text{ mm}$ quando muito gasto; espessura total casca + feltro $\approx 5\text{ a }6\text{ mm}$).
   - **Composição Têxtil (TWU):** Bolas competitivas possuem **50% a 60% de lã (*wool*)** combinada com nylon/algodão (bolas recreativas baratas caem para ~15% lã):
     - *Regular Duty (Saibro / Indoor):* Maior proporção de lã, trama mais fechada e pelo (*nap*) mais curto para resistir ao acúmulo de saibro.
     - *Extra Duty (Hard Court):* Maior proporção de nylon, trama mais aberta, maior resistência à abrasão do piso acrílico e maior tendência inicial a *fluffing*.
     - *Exemplo Comercial Identificado — **Slazenger Wimbledon**:* Núcleo *Tour Core* + feltro tecido de lã *Playnes cloth* (Milliken) + tratamento hidrofóbico *Hydroguard* (`ManufacturerSpec`).
   - **Massa de Fibras Perdida por Abrasão (TWU — 26 modelos de 8 fabricantes, 30 disparos de alta velocidade contra placa de hard court $\approx 20\text{ games}$):** Perda de massa medida entre **$0,34\text{ e }0,94\text{ g}$** (amostra direta de *fuzz* solto recolhido: $0,22\text{ g}$).

### B. Momento de Inércia Medido por Pêndulo de Torção (Brody, *The Physics Teacher* 2005)
Medição experimental direta em 4 construções (todas em condição **usada**), confirmando que o fator adimensional $\alpha = \frac{I}{mR^2}$ fica em **$0,509\text{ a }0,567$** — validando o cálculo teórico de Rod Cross para duas cascas concêntricas de densidades diferentes (borracha + feltro), que prevê $\boxed{\alpha \approx 0,534}$:

| Construção / Modelo Medido | Condição | Massa ($m$) | Raio ($R$) | Momento de Inércia Medido ($I$) | Fator $\alpha = \frac{I}{mR^2}$ | Classificação (`EvidenceLevel`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Pressurized Tennis Ball** (genérica) | Usada | $54,9\text{ g}$ | $33,0\text{ mm}$ | **$3,20 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | **$0,535$** | `MeasuredGenericBall` |
| **Pressureless Tennis Ball** (genérica) | Usada | $58,6\text{ g}$ | $33,0\text{ mm}$ | **$3,25 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | **$0,509$** | `MeasuredGenericBall` |
| **Oversize Tennis Ball** (Type 3) | Usada | $55,6\text{ g}$ | $34,5\text{ mm}$ | **$3,75 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | **$0,567$** | `MeasuredGenericBall` |
| **Tretorn Micro X** (microcelular) | Usada | $57,4\text{ g}$ | $33,0\text{ mm}$ | **$3,21 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | **$0,514$** | `MeasuredExactModel` |
| *(Síntese Competitiva Nova)* | Nova | **$57,7\text{ g}$** | **$33,5\text{ mm}$** | **$3,40 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | **$0,525\text{–}0,535$** | `Derived` (aplicando $\alpha$ de Brody/Cross) |

### C. Metrologia de Modelos Comerciais Identificados (Djamovski et al., 2012 & Revisão de Mehta)
1. **Seis Modelos Comerciais Aprovados pela ITF (Djamovski et al., 2012):**
   - **Slazenger HI VIS:** $D = 65,5\text{ mm}$, largura da costura (*seam*) = $2\text{ mm}$.
   - **Slazenger Ultra VIS:** $D = 65,5\text{ mm}$, largura da costura = $2\text{ mm}$.
   - **Tretorn Plus:** $D = 64,5\text{ mm}$ ($m = 58\text{ g}$ em Mehta), largura da costura = $2\text{ mm}$.
   - **Tretorn Micro-X:** $D = 65,0\text{ mm}$ ($m = 58\text{ g}$ em Mehta), largura da costura = **$3\text{ mm}$**.
   - **Wilson US Open:** $D = 64,5\text{ mm}$ ($m = 58\text{ g}$ na US Open 3), largura da costura = **$3\text{ mm}$**.
   - **Wilson Australian Open:** $D = 64,5\text{ mm}$, largura da costura = $2\text{ mm}$.
2. **Amostras Adicionais Compiladas por Mehta:** Bartlett ($57\text{ g}, 65,0\text{ mm}$), **Wilson Rally 2** *oversized* ($57\text{ g}, 69,0\text{ mm}$), Wilson DC 2 ($59\text{ g}, 64,5\text{ mm}$), Slazenger 1 & 4 ($57\text{ g}, 65,5\text{ mm}$), Dunlop 3 TI ($57\text{ g}, 65,5\text{ mm}$), Dunlop 2 Grand Prix ($57\text{ g}, 65,5\text{ mm}$), Kennex Pro ($57\text{ g}, 64,0\text{ mm}$), Penn Tennis Master Series ($58\text{ g}, 63,5\text{ mm}$).

---

## 4.3. Comportamento Dinâmico Experimental (Envelhecimento, Impacto, Quadras e Aerodinâmica)

### A. Série Longitudinal de Envelhecimento Fora da Lata: Pressão × Deformação × COR × Velocidade (Patente Wilson US10918913B2 — *Wilson US Open Extra Duty*)
Medições em grupos de $n=6$ bolas **Wilson US Open Extra Duty** ao longo de 6 meses após abertura da lata (pressão via agulha/manômetro, deformação Stevens, rebote de $100\text{ in} = 2,54\text{ m}$ sobre granito liso, e COR contra chapa de aço rígida a $60, 90\text{ e }120\text{ ft/s}$):

| Tempo Fora da Lata / Lote | Pressão Interna Manométrica ($P$) | Deformação Stevens ($\text{in} \to \text{mm}$) | Rebote de $100\text{ in}$ ($\text{in} \to \text{cm}$) | COR a $60\text{ ft/s}$ ($18,3\text{ m/s}$) | COR a $90\text{ ft/s}$ ($27,4\text{ m/s}$) | COR a $120\text{ ft/s}$ ($36,6\text{ m/s}$) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Inicial ($t = 0$, Série 1)** | **$13,0\text{ psi}$** ($89,6\text{ kPa}$) | $0,231\text{ in}$ ($5,87\text{ mm}$) | $57,5\text{ in}$ ($146,1\text{ cm}$, $e \approx 0,758$) | **$0,651$** | **$0,556$** | **$0,480$** |
| **2 Meses fora da lata** | **$8,8\text{ psi}$** ($60,7\text{ kPa}$) | $0,254\text{ in}$ ($6,45\text{ mm}$) | $54,3\text{ in}$ ($137,9\text{ cm}$, $e \approx 0,737$) | **$0,640$** | **$0,524$** | **$0,450$** |
| **4 Meses fora da lata** | **$6,5\text{ psi}$** ($44,8\text{ kPa}$) | $0,261\text{ in}$ ($6,63\text{ mm}$) | $54,5\text{ in}$ ($138,4\text{ cm}$, $e \approx 0,738$) | **$0,613$** | **$0,513$** | **$\approx 0,440$** |
| **6 Meses fora da lata** | **$4,1\text{ psi}$** ($28,3\text{ kPa}$) | $0,275\text{ in}$ ($6,99\text{ mm}$) | $52,4\text{ in}$ ($133,1\text{ cm}$, $e \approx 0,724$) | **$0,592$** | **$0,484$** | **$0,408$** |
| **Lote Controle US Open** ($t_{\text{core}} = 3,4\text{ mm}$, feltro 3336, lata $14,7\text{ psi}$) | **$13,8\text{ psi}$** ($95,1\text{ kPa}$) | $0,233\text{ in}$ ($5,92\text{ mm}$) | $57,9\text{ in}$ ($147,1\text{ cm}$, $e \approx 0,761$) | **$0,664$** | **$0,559$** | **$0,486$** |

### B. Compressão Dinâmica Severa, Histerese e Memória de Forma (TWU; Lane et al. 2018; Goodwill & Haake 2004)
1. **Ensaio de Massa Cadente TWU ($m_{\text{drop}} = 4,3\text{ kg}, h = 148\text{–}149\text{ mm}, v_i \approx 1,7\text{ m/s}, E = 6,7\text{ J}$, compressão de $54\text{–}62\%$ do diâmetro):**
   - **Wilson Triniti Extra Duty (ID 13):** Rigidez dinâmica $\approx 76\text{ lb/in}$ ($\approx 13,3\text{ kN/m}$), compressão máx. $\approx 1,55\text{ in}$ ($39,4\text{ mm}$), energia devolvida $\approx 49\%$ ($\text{COR}_{\text{app}} \approx 0,68$).
   - **Wilson US Open Regular Duty (ID 10):** Rigidez $\approx 81\text{ lb/in}$ ($\approx 14,2\text{ kN/m}$), compressão $\approx 1,52\text{ in}$ ($38,6\text{ mm}$), energia devolvida $\approx 57\%$ ($\text{COR}_{\text{app}} \approx 0,75$).
   - **Wilson US Open Extra Duty (ID 9):** Rigidez $\approx 82\text{ lb/in}$ ($\approx 14,4\text{ kN/m}$), compressão $\approx 1,52\text{ in}$ ($38,6\text{ mm}$), energia devolvida $\approx 57\%$ ($\text{COR}_{\text{app}} \approx 0,76$).
   - **Wilson Championship Extra Duty pressurizada (ID 11):** Rigidez $\approx 86\text{ lb/in}$ ($\approx 15,1\text{ kN/m}$), compressão $\approx 1,50\text{ in}$ ($38,1\text{ mm}$), energia devolvida $\approx 55\%$ ($\text{COR}_{\text{app}} \approx 0,75$).
   - **Histerese e Pré-Compressão Direcional:** A descompressão demora mais que a compressão ($R_t = t_{\text{decomp}}/t_{\text{comp}} > 1$); impactos sucessivos no mesmo eixo deixam a bola temporariamente achatada, mais rígida e com maior retorno de energia até ser girada $90^\circ$. *(Nota: o tempo de contato $65\text{–}71\text{ ms}$ desse aparelho deve-se ao peso de $4,3\text{ kg}$; num impacto livre bola–quadra ou bola–raquete, **$t_c \approx 4,5\text{ a }8,0\text{ ms}$**).*
2. **Impacto Extremo de Núcleos até $52,5\text{ m/s}$ com Correlação Digital de Imagem (Lane et al., *MDPI Applied Sciences* 2018):**
   - Comparou 20 núcleos de **Wilson US Open (pressurizada)** e 20 núcleos de **Wilson Championship (pressureless)** sem feltro sob ângulos de $18,9^\circ, 27,6^\circ, 40^\circ\text{ e }90^\circ$ até $52,5\text{ m/s}$: deformações locais atingem $\epsilon \approx +0,40$ (tração) e $\epsilon \approx -0,40$ (compressão) a taxas de $+500\text{ a }-800\text{ s}^{-1}$. *(Importante: separar no banco de dados `Wilson_Championship_Pressureless_Core` de `Wilson_Championship_ExtraDuty_Pressurized`).*
3. **Modelo Não-Linear de Goodwill & Haake (2004) e Efeito de Perfuração / Raquete:**
   - Nos primeiros **$\sim 0,6\text{ ms}$** do contato normal, o carregamento é dominado pelo **fluxo de momento da casca (*momentum-flux loading*)**.
   - Rigidez estrutural base $k_B(0)$ ajustada no modelo: **Pressurizada $\approx 21\text{ kN/m}$**, **Pressureless $\approx 23\text{ kN/m}$**, **Oversize $\approx 21\text{ kN/m}$**, **Perfurada (*punctured*) $\approx 16\text{ kN/m}$**.
   - Perfurar uma bola pressurizada reduz a rigidez dinâmica em **$\sim 35\%$** e derruba o COR em **$\sim 20\%$** nas velocidades de impacto bola–raquete ($23\text{–}31\text{ m/s}$, $\theta \approx 39^\circ$, spin até $420\text{ rad/s}$).

### C. Impacto Oblíquo, Inversão de Spin e Comparativo nas 4 Quadras (Wilson US Open)
1. **Experimento de Topspin e Reversão de Spin (Rod Cross, 2019 — $v = 12\text{–}17\text{ m/s}, \theta = 14^\circ\text{–}65^\circ, \omega = 0\text{–}360\text{ rad/s}$ sobre lixa P800/granito; COF experimental $\mu \approx 0,51\text{ e }0,62$):**
   - A razão de velocidade horizontal pós/pré-quique $\frac{v_{x,\text{out}}}{v_{x,\text{in}}}$ sobe de **$0,50$ para $0,95$** conforme o topspin aumenta, governada por $v_{\text{slip}} = v_t - \omega R$. Bolas incidentes com *underspin* podem sofrer reversão completa para *topspin* e apresentar *reverse slip* na recuperação elástica final.
2. **Estudo Comparativo da Mesma Bola (**Wilson US Open**) em 4 Superfícies de Quadra (Câmera a $250\text{ fps}$, *The Tennis Server*):**

| Condição de Spin Incidente | Parâmetro Medido Pós-Quique | **Green Clay** (Saibro Verde) | **Red Clay** (Saibro Vermelho) | **Hard Court** (Rígida Acrílica) | **Grass** (Grama Natural) |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Flat ($0\text{ rpm}$)** | Altura do Rebote<br>Ângulo ($\theta_{\text{in}} \to \theta_{\text{out}}$) | **$50,8\text{ in}$** ($129,0\text{ cm}$)<br>$26,8^\circ \to 37,5^\circ$ | **$45,3\text{ in}$** ($115,1\text{ cm}$)<br>$26,5^\circ \to 37,5^\circ$ | **$45,5\text{ in}$** ($115,6\text{ cm}$)<br>$23,9^\circ \to 32,9^\circ$ | **$26,5\text{ in}$** ($67,3\text{ cm}$)<br>$24,9^\circ \to 29,4^\circ$ |
| **Heavy Topspin ($\sim 3000\text{ rpm} \approx 314\text{ rad/s}$)** | Altura do Rebote<br>Ângulo ($\theta_{\text{in}} \to \theta_{\text{out}}$)<br>Vel. ($v_{\text{in}} \to v_{\text{out}}$, perda %) | **$61,1\text{ in}$** ($155,2\text{ cm}$)<br>$\sim 28,0^\circ \to 27,7^\circ$<br>$37 \to 31\text{ mph}$ ($-16\%$) | **$49,1\text{ in}$** ($124,7\text{ cm}$)<br>$\sim 24,1^\circ \to 24,5^\circ$<br>$36 \to 30\text{ mph}$ ($-17\%$) | **$52,9\text{ in}$** ($134,4\text{ cm}$)<br>$\sim 25,0^\circ \to 25,0^\circ$<br>$35 \to 31\text{ mph}$ (**$-11\%$**) | **$26,2\text{ in}$** ($66,5\text{ cm}$)<br>Ângulo muito raso<br>$39 \to 28\text{ mph}$ ($-28\%$) |
| **Medium Underspin ($\sim 1500\text{ rpm} \approx -157\text{ rad/s}$)** | Altura do Rebote<br>Vel. ($v_{\text{in}} \to v_{\text{out}}$, perda %) | **$44,3\text{ in}$** ($112,5\text{ cm}$)<br>$32 \to 17\text{ mph}$ ($-47\%$) | **$40,9\text{ in}$** ($103,9\text{ cm}$)<br>$31 \to 17\text{ mph}$ ($-45\%$) | **$38,9\text{ in}$** ($98,8\text{ cm}$)<br>$29 \to 15\text{ mph}$ ($-48\%$) | **$20,5\text{ in}$** ($52,1\text{ cm}$)<br>$36 \to 18\text{ mph}$ ($-50\%$) |

### D. Aerodinâmica: Arrasto do Feltro, Evolução por Games, Magnus e Decaimento de Spin
1. **Coeficiente de Arrasto ($C_D$) em Túnel de Vento vs. Voo Livre:**
   - **Tretorn Micro X nova ($40\text{ a }140\text{ km/h}$, várias orientações de costura):** $40\text{ km/h} \to 0,68$; $60\text{ km/h} \to 0,59$; $80\text{ km/h} \to 0,64$; $100\text{ km/h} \to 0,65$; $120\text{ km/h} \to 0,60$; $140\text{ km/h} \to 0,60$ (média global **$\bar{C}_D \approx 0,62$**).
   - **Wilson US Open / US Open 3 nova (Djamovski et al. 2012; Mehta; Patente Wilson US10549159B2):** Entre $30\text{ e }40\text{ km/h}$ ($Re < 1,5\times 10^5$), $C_D \approx 0,61\text{–}0,75$ (média em túnel $\approx 0,66$, a maior das 6 bolas testadas por Djamovski devido ao feltro). Em voo real monitorado por **TrackMan** ($v = 74,7\text{ mph} \approx 33,4\text{ m/s}$, spin $1842\text{ rpm}$, alcance $65,4\text{ ft}$, altura na rede $4,17\text{ ft}$): **$C_D = 0,615$**.
   - **Ensaios de Voo Livre (Goodwill, Chin & Haake, 2004):** Valor médio em voo livre um pouco menor que em túnel de suporte fixo ($\bar{C}_D \approx 0,507$), estabilizando acima de $Re \approx 1,3\times 10^5$ quando os filamentos do feltro se deitam. A síntese de referência adota **$C_D = 0,63 \to 0,60 \to 0,58$** entre $10\text{ e }30+\text{ m/s}$.
2. **Evolução Não-Monotônica do Feltro por Games Jogados (Mehta; Goodwill et al., 2004 — Wilson US Open):**
   - **Nova ($0\text{–}3\text{ games}$):** Feltro assentado (`felt_cd_mult = 1.00, felt_cl_mult = 1.00`).
   - **Levantado / *Fluffed* ($\sim 6\text{ games}$):** Fibras levantadas aumentam a área frontal efetiva e o arrasto (`felt_cd_mult = 1.05, felt_cl_mult = 1.03`).
   - **Gasto / *Worn* ($\sim 9\text{ games}$):** Remoção das fibras derruba o arrasto (`felt_cd_mult = 0.93, felt_cl_mult = 0.92`).
   - **Muito Gasto / *Bald* ($>15\text{–}20\text{ games}$):** Queda de $0,03\text{ a }0,06$ no $C_D$ (`felt_cd_mult = 0.90, felt_cl_mult = 0.88`).
3. **Sustentação Magnus ($C_L(S_p)$) e Decaimento de Spin ($\dot{\omega}$):**
   - Balança de 6 componentes em túnel ($40\text{–}140\text{ km/h}$, $500\text{–}3000\text{ rpm}$, Goodwill et al. 2004): $C_L$ cresce com $S_p = \frac{R|\omega|}{V}$ até a faixa **$0,20\text{–}0,30$**, bem representado por $C_L(S_p) \approx \min(1,05 S_p,\; 0,28)$ ou LUT dedicada.
   - **Perda de Spin em Voo (James, Haake et al.):** Perda medida de **$\approx 14\%$ da rotação ao cruzar $\approx 24\text{ m}$** (uma quadra) a $28\text{–}32\text{ m/s}$, governada por $\dot{\omega} = -k_s V \omega$ com **$\boxed{k_s = 0,0063\text{ m}^{-1}}$** ($\omega(x) = \omega_0 e^{-0,0063 x}$).

---

## 4.4. Síntese Oficial para o Motor: Perfil `TennisBallPhysics` (ITF Type 2 Pressurizada Competitiva)

| Parâmetro do Motor | Símbolo / Campo | Valor Recomendado | Unidade (SI) | Faixa Observada / Experimental | Classificação (`EvidenceLevel`) |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **Massa seca** | `mass` | **$0,0577$** | $\text{kg}$ | $0,0560\text{ – }0,0594\text{ kg}$ (ITF Type 2) | `DERIVADO` (`CertificationStandard`) |
| **Raio externo** | `radius` | **$0,0335$** | $\text{m}$ | $0,0327\text{ – }0,0343\text{ m}$ ($D = 67,0\text{ mm}$) | `DERIVADO` (`CertificationStandard`) |
| **Momento de Inércia** | `inertia` | **$3,40 \times 10^{-5}$** | $\text{kg}\cdot\text{m}^2$ | $3,20\text{ – }3,75 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ ($\alpha \approx 0,535$) | `DERIVADO` (`MeasuredGenericBall` / Brody) |
| **Pressão Manométrica Nominal** | `pressure_gauge_pa` | **$83\,000$** ($83\text{ kPa} \approx 12\text{ psi}$) | $\text{Pa}$ | $80\text{ – }103\text{ kPa}$ nova ($28\text{ kPa}$ após $6\text{ meses}$) | `DERIVADO` (`PatentReference`) |
| **Rigidez Efetiva Base** | `stiffness_lut` | **$21\,000 \to 30\,000$** | $\text{N/m}$ | $20\text{ kN/m}$ ($0\text{ m/s}$) a $30\text{ kN/m}$ ($\ge 50\text{ m/s}$) | `BASEADO EM DADOS / DERIVADO` |
| **Deformação Estática de Referência** | `reference_deformation` | **$0,0065$** ($6,5\text{ mm}$) | $\text{m}$ | $0,0056\text{ – }0,0074\text{ m}$ (ITF Type 2 Stevens) | `DERIVADO` (`CertificationStandard`) |
| **Deformação Dinâmica Típica / Máx.** | `typical_dynamic_comp` | **$0,025$** (cap $0,035$) | $\text{m}$ | $0,015\text{ – }0,039\text{ m}$ em golpes fortes | `APROXIMAÇÃO PARA JOGO` |
| **COR Baixa / Média / Alta Vel.** | `cor_lut` | **$0,745 \to 0,630 \to 0,500$** | adim. | $7\text{ m/s}$ (ITF) $\to 20\text{ m/s} \to 35\text{ m/s}$ ($0,43$ a $50\text{ m/s}$) | `DERIVADO` (`PatentReference` / ITF) |
| **Amortecimento Viscoso Equiv. ($c$)** | `damping_lut` | **$5,7 \to 10,0 \to 18,0$** | $\text{N}\cdot\text{s/m}$ | $7\text{ m/s} \to 20\text{ m/s} \to 35\text{ m/s}$ | `DERIVADO` |
| **Duração de Contato ($t_c$)** | `contact_time_lut` | **$0,0060 \to 0,0052 \to 0,0045$** | $\text{s}$ | $6,0\text{ ms}$ ($7\text{ m/s}$) a $4,5\text{ ms}$ ($35\text{ m/s}$) | `DERIVADO` |
| **Atrito Estático Base (Hard Court)** | `static_friction` | **$0,65$** | adim. | COF ITF médio $0,56\text{ – }0,70$ | `APROXIMAÇÃO PARA JOGO` |
| **Atrito Cinético Base (Hard Court)** | `kinetic_friction` | **$0,55$** | adim. | $0,45\text{ – }0,65$ conforme quadra | `APROXIMAÇÃO PARA JOGO` |
| **Resistência ao Rolamento Base** | `rolling_resistance` | **$0,035$** | adim. | $0,020\text{ – }0,050$ ($\tau_{rr} = C_{rr} N R$) | `APROXIMAÇÃO PARA JOGO` |
| **Coeficiente de Arrasto ($C_D$)** | `cd_lut` | **$0,65 \to 0,63 \to 0,60 \to 0,58$** | adim. | $0,507$ (voo livre) a $0,67$ (túnel baixa vel.) | `DERIVADO` |
| **Coeficiente Magnus ($C_L(S_p)$)** | `cl_lut` | **$\min(1,05 S_p,\; 0,28)$** | adim. | $0,0\text{ – }0,30$ para $S_p \in [0,\; 0,40+]$ | `DERIVADO` |
| **Decaimento de Spin por Metro ($k_s$)** | `spin_decay_per_meter` | **$0,0063$** | $\text{m}^{-1}$ | $\dot{\omega} = -0,0063 V \omega$ ($\approx 14\%$ em $24\text{ m}$) | `DERIVADO` |
| **Fator Aerodinâmico do Feltro** | `felt_state` | **$1,00$** (`NewDry`) | fator | `Fluffed`: $1,05$; `Worn`: $0,93$; `VeryWorn`: $0,90$ | `BASEADO EM DADOS` |

---

## 4.5. Equações, Curvas, LUTs e Funções do Motor (Tênis de Campo)

### A. Tabelas de Consulta (LUTs) e Modificadores de Pressão e Feltro em Rust

```rust
/// Curva de Restituição Normal Base COR(v_n) para bola Type 2 pressurizada nova (P0 = 83 kPa)
pub const TENNIS_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.780),
    (7.0,  0.745), // Ancorado no teste oficial ITF (queda de 2.54 m -> rebote de 1.41 m)
    (20.0, 0.630),
    (35.0, 0.500),
    (50.0, 0.430),
];

/// Curva de Rigidez Efetiva Dinâmica k_eff(v_n) em N/m (Endurecimento com a velocidade)
pub const TENNIS_STIFFNESS_LUT: &[(f64, f64)] = &[
    (0.0,  20_000.0),
    (5.0,  21_000.0),
    (20.0, 24_000.0),
    (35.0, 28_000.0),
    (50.0, 30_000.0),
];

/// Curva de Tempo de Contato t_c(v_n) em segundos
pub const TENNIS_CONTACT_TIME_LUT: &[(f64, f64)] = &[
    (7.0,  0.0060),
    (20.0, 0.0052),
    (35.0, 0.0045),
];

/// Curva de Arrasto Aerodinâmico Base CD(v_air) para feltro novo e seco
pub const TENNIS_DRAG_LUT: &[(f64, f64)] = &[
    (0.0,  0.65),
    (10.0, 0.63),
    (20.0, 0.60),
    (30.0, 0.58),
    (50.0, 0.58),
    (60.0, 0.58),
];

/// Curva de Sustentação Magnus CL(S_p) onde S_p = R * |ω_perp| / v_air
pub const TENNIS_LIFT_LUT: &[(f64, f64)] = &[
    (0.00, 0.000),
    (0.05, 0.055),
    (0.10, 0.110),
    (0.20, 0.200),
    (0.30, 0.250),
    (0.40, 0.280),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TennisFeltState {
    NewDry,    // 0–3 games
    Fluffed,   // ~4–6 games (fibras levantadas -> maior arrasto)
    Worn,      // ~9 games (início de perda de nap)
    VeryWorn,  // ~15–20+ games (careca/bald)
}

impl TennisFeltState {
    pub fn aero_multipliers(self) -> (f64, f64) {
        match self {
            Self::NewDry   => (1.00, 1.00),
            Self::Fluffed  => (1.05, 1.03),
            Self::Worn     => (0.93, 0.92),
            Self::VeryWorn => (0.90, 0.88),
        }
    }
}
```

### B. Leis de Acoplamento Pneumático, Umidade do Feltro, Deformação e Decaimento de Spin
1. **Razão de Pressão Manométrica ($q_p$) e Correção de COR e Rigidez (Bolas Pressurizadas Convencionais):**
   $$q_p = \text{clamp}\left(\frac{P_{\text{gauge}}}{83\,000\text{ Pa}},\; 0,0,\; 1,2\right)$$
   $$f_{e,P}(q_p) = 0,87 + 0,13 \, q_p, \qquad f_{k,P}(q_p) = 0,65 + 0,35 \, q_p$$
   *(Nota: se uma bola pressurizada perder 100% da sobrepressão ou for perfurada, $q_p = 0 \implies f_{e,P} = 0,87$ e $f_{k,P} = 0,65$, reproduzindo a queda de $\sim 35\%$ na rigidez e $\sim 13\text{–}20\%$ no COR medida por Haake et al. e na patente US10918913B2; já os presets `Pressureless`, `Triniti` e `MicroX` fixam $f_{e,P} = 1,0, f_{k,P} = 1,0$).*
2. **Penalidade de Feltro Molhado (`water_mass_g`):**
   $$m_{\text{eff}} = m_{\text{dry}} + 0,001 \cdot m_{\text{water,g}}, \qquad \Delta e_{\text{wet}} = -0,0025 \cdot m_{\text{water,g}}$$
3. **Compressão Dinâmica Máxima para *Squash* Visual:**
   $$x_{\max}(v_n, P) = \text{clamp}\left(|v_n| \sqrt{\frac{m_{\text{eff}}}{k(v_n) \cdot f_{k,P}(q_p)}},\; 0,0,\; 0,035\text{ m}\right)$$
4. **Decaimento Aerodinâmico de Spin em Voo:**
   $$\vec{\omega}(t + \Delta t) = \vec{\omega}(t) \cdot \exp\big(-0,0063 \cdot |\vec{v}_{\text{air}}| \cdot \Delta t\big)$$

### C. Matriz de Superfícies de Quadra e Estruturas para Tênis de Campo (`SurfacePhysics`)

| Superfície / Material | `restitutionMultiplier` | `staticFrictionMultiplier` ($\mu_s$ efetivo) | `kineticFrictionMultiplier` ($\mu_k$ efetivo) | `rollingResistanceMultiplier` ($C_{rr}$ efetivo) | Comportamento Cinemático Resultante |
| :--- | :---: | :---: | :---: | :---: | :--- |
| **Hard Court / Acrílico (Padrão)** | **$1,00$** | **$1,00$** ($0,65$) | **$1,00$** ($0,55$) | **$1,00$** ($0,035$) | Equilíbrio padrão de altura e velocidade (US Open / AO) |
| **Saibro (*Red / Green Clay*)** | **$0,95$** | **$1,10$** ($0,715$) | **$1,10$** ($0,605$) | **$1,50$** ($0,0525$) | Maior freio horizontal, forte geração/amplificação de topspin e quique alto |
| **Grama Natural (*Grass*)** | **$0,75$** | **$0,70$** ($0,455$) | **$0,70$** ($0,385$) | **$2,00$** ($0,070$) | Quique baixo ($26,5\text{ in}$), saída rasa (*skid*) e rápida para o jogador |
| **Carpete / Sintético Indoor** | **$0,95$** | **$0,85$** ($0,553$) | **$0,85$** ($0,468$) | **$1,00$** ($0,035$) | Menor agarramento tangencial que hard court |
| **Madeira Indoor** | **$1,02$** | **$0,90$** ($0,585$) | **$0,90$** ($0,495$) | **$0,70$** ($0,0245$) | Quique vivo e rolamento longo |
| **Concreto Rígido** | **$1,03$** | **$1,05$** ($0,683$) | **$1,05$** ($0,578$) | **$0,90$** ($0,0315$) | Rebote máximo e forte abrasão do feltro |
| **Encordoamento de Raquete (*Stringbed*)** | **$1,15\text{–}1,25$** (no *sweetspot*) | **$1,25$** | **$1,15$** | — | Deformação conjunta bola+cordas devolve mais energia que parede rígida |
| **Corpo Macio / Personagem / Rede** | **$0,40\text{–}0,70$** | **$1,00$** | **$1,00$** | — | Forte absorção de impacto |

---

# 5. Bola de Golfe (`golfe` — Multicamada Competitiva + Calibration Ball USGA/R&A e Modelos Tour)

## 5.1. Fontes Normativas e Protocolo Oficial de Homologação (USGA / The R&A)

### A. Regras de Equipamento (USGA / R&A — *Equipment Rules*, Parte 4)
Ao contrário de esportes cujas regras fixam faixas bilaterais fechadas para massa e diâmetro, a regra oficial do golfe estabelece **limites unilaterais** para impedir bolas excessivamente pesadas ou pequenas (que atravessariam o ar com menor arrasto e voariam mais longe):

| Parâmetro Normativo | Limite Oficial USGA / R&A | Protocolo de Ensaio Oficial | Classificação |
| :--- | :--- | :--- | :--- |
| **Massa máxima ($m_{\max}$)** | **$\le 45,93\text{ g}$** ($1,620\text{ oz}$) | Amostra de $24$ bolas; no máximo $1$ bola pode exceder $1,620\text{ oz}$ | `RulebookLimit` |
| **Massa mínima ($m_{\min}$)** | **Não existe limite mínimo** | — | `RulebookLimit` |
| **Diâmetro mínimo ($D_{\min}$)** | **$\ge 42,67\text{ mm}$** ($1,680\text{ in}$) | $24$ bolas, $100$ posições aleatórias por bola em anel calibrador (*ring gauge* de $1,680\text{ in}$): bola não pode atravessar sob o próprio peso em $>25$ das $100$ posições (máx. $1$ bola fora em $24$) | `RulebookLimit` |
| **Diâmetro máximo ($D_{\max}$)** | **Não existe limite máximo** | — | `RulebookLimit` |
| **Simetria Esférica** | Obrigatória | Bola não pode ser projetada nem fabricada para ter propriedades direcionais assimétricas de lançamento/voo | `RulebookLimit` |
| **Velocidade Inicial (*Initial Velocity*)** | Limite máximo regulamentar (nominal de referência $\approx 77,4\text{ m/s}$ / $250\text{ ft/s}$ + tolerância $255\text{ ft/s}$) | Máquina padrão a $23,9 \pm 0,6\ ^\circ\text{C}$ ($75 \pm 1\ ^\circ\text{F}$) | `CertificationStandard` |
| **Distância Total (*Overall Distance Standard* — ODS)** | **$\le 317,0\text{ yd}$** ($289,86\text{ m}$) + $3,0\text{ yd}$ tolerância ($320,0\text{ yd} = 292,6\text{ m}$) | Lançamento por *Mechanical Golfer* em *Actual Launch Conditions* (ALC) calibrado a $120\text{ mph}$ ($53,64\text{ m/s}$), $10^\circ$, $2520 \pm 120\text{ rpm}$ | `CertificationStandard` |

### B. Bola de Calibração Oficial USGA/R&A (Bridgestone Calibration Ball — Protocolo ODS Rev. 3.0 & Rev. 4.0, Dez/2025)
A única bola na literatura pública com **geometria interna de 2 camadas + material + dureza + covinhas + impacto de alta velocidade** publicados conjuntamente pelo órgão regulador (*Procedures for Executing the Overall Distance and Symmetry Test*, USGA/R&A):
- **Construção:** 2 peças (*2-piece* sólida, `internalPressure = None`).
- **Massa nominal ($m$):** **$45,2\text{ g}$** ($1,590\text{ oz}$) `[CalibrationReferenceBall]`.
- **Diâmetro externo ($D$):** **$42,72\text{ mm}$** ($1,682\text{ in} \implies R = 21,36\text{ mm}$) `[CalibrationReferenceBall]`.
- **Núcleo interno (*Core*):** Polibutadieno moldado por compressão com peróxido + agente de reticulação (*cross-linking agent*) + carga inorgânica (*filler*); diâmetro do núcleo **$d_c = 38,5\text{ mm}$** ($r_c = 19,25\text{ mm}$) `[CalibrationReferenceBall]`.
- **Cobertura externa (*Cover*):** Ionômero **Surlyn** moldado por injeção; espessura radial **$t_{\text{cover}} = 2,1\text{ mm}$** ($0,083\text{ in}$, fechando $38,5 + 2\times 2,1 = 42,7\text{ mm}$); dureza **$60\text{ Shore D}$** (medida na superfície curva da bola) `[CalibrationReferenceBall]`.
- **Covinhas (*Dimples*):** **$432$ covinhas** circulares em padrão quase-icosaédrico `[CalibrationReferenceBall]`.
- **Velocidade inicial nominal:** **$77,4\text{ m/s}$** no protocolo padrão `[CalibrationReferenceBall]`.
- **Impacto normal contra barreira rígida plana a $143,8\text{ ft/s} = 43,83\text{ m/s}$ e $23,9 \pm 0,6\ ^\circ\text{C}$ ($75 \pm 1\ ^\circ\text{F}$):**
  - **COR nominal:** **$e = 0,778$** `[CalibrationReferenceBall]`.
  - **Faixa histórica das bolas de calibração (2006–2024):** $e \in [0,758,\; 0,792]$; tempo de contato **$t_c \in [450,\; 481\text{ \mu s}]$** ($0,450\text{ a }0,481\text{ ms}$) `[CalibrationReferenceBall]`.
  - **Equação de calibração de velocidade do robô (*Mechanical Golfer* a $120\text{ mph}$, $10^\circ$, $2520 \pm 120\text{ rpm}$):**
    $$V_{\text{ALC}} = 180,13 + 123,712\,e - 0,04309\,t_c \quad (\text{em ft/s}, \text{ com } t_c \text{ em \mu s}) \implies \text{para } e = 0,778 \text{ e } t_c = 465\text{ \mu s},\; V_{\text{ALC}} \approx 256,34\text{ ft/s} = 78,13\text{ m/s}$$

---

## 5.2. Catálogo de Amostras Comerciais Reais e Modelos Numéricos (Estática, Metrologia e Camadas)

> [!CAUTION]
> **Rastreabilidade de Evidência (`EvidenceLevel`):** No golfe, fabricantes publicam o número de camadas, materiais gerais e contagem de covinhas (`ManufacturerSpec`), laboratórios independentes como o *MyGolfSpy Ball Lab* medem massa, diâmetro, ovalização e compressão em lotes de $36$ bolas (`MeasuredExactModel`), mas curvas de impacto dinâmico $e(V_n, T)$ e túneis de vento/voo livre $C_D(Re, S), C_L(Re, S)$ pertencem a gerações específicas (ex.: *Titleist Pro V1x 2012* em Allen et al. 2012) ou conjuntos anônimos de bolas *tour* (ex.: 13 bolas em Lyu et al. 2018). **Nunca** se deve rotular o COR medido em 2012 ou em um modelo genérico como medição direta do SKU *Titleist Pro V1x 2025*.

### A. Amostras Comerciais Multicamada (3, 4 e 5 Peças) e Metrologia Independente (*MyGolfSpy Ball Lab*)

| Modelo Comercial (Ano / Geração) | Nº de Peças / Arquitetura | Geometria Radial das Camadas (Diâmetro / Espessura) | Massa Medida ($m$) | Diâmetro Medido ($D$) | Compressão Medida | Nº e Padrão de Covinhas (*Dimples*) | Classificação |
| :--- | :---: | :--- | :---: | :---: | :---: | :--- | :--- |
| **Bridgestone USGA/R&A Calibration Ball** (2006–2025) | **2 peças** (Core polibutadieno + Surlyn $60\text{ Shore D}$) | Core $\varnothing = 38,5\text{ mm}$ ($r = 19,25\text{ mm}$); Cover $t = 2,1\text{ mm}$ ($R = 21,36\text{ mm}$) | $45,2\text{ g}$ ($1,590\text{ oz}$) | $42,72\text{ mm}$ ($1,682"$) | — ($e = 0,778$ a $43,83\text{ m/s}$) | **432** (quase-icosaédrico) | `CalibrationReferenceBall` |
| **Callaway Chrome Soft X** (2021 / Ball Lab 2022) | **4 peças** (SoftFast Core + Dual Mantle ionomérico/proprietário + capa TPU uretano macia) | Core $\varnothing = 1,470" = 37,338\text{ mm}$ ($r_1 = 18,669\text{ mm}$); Manto interno $t_2 = 0,044" = 1,1176\text{ mm}$ ($r_2 = 19,7866\text{ mm}$); Manto externo $t_3 = 0,037" = 0,9398\text{ mm}$ ($r_3 = 20,7264\text{ mm}$); Capa TPU $t_4 = 0,025" = 0,635\text{ mm}$ ($R = 21,3614\text{ mm}$) | $\le 45,93\text{ g}$ | $42,723\text{ mm}$ ($1,682"$, soma radial) | **$95$** (Ball Lab 2022) | **332** (*HEX Aerodynamics*, 100% de cobertura superficial) | `ManufacturerSpec` + `MeasuredExactModel` |
| **Titleist Pro V1** (2017 vs. 2023 vs. 2025) | **3 peças** (Núcleo sólido *ZG Process / High-Gradient* + *Ionomeric High-Flex Casing* + capa *Cast Thermoset Urethane*) | 3 camadas concêntricas (dimensões radiais proprietárias) | **$45,62\text{ g}$** ($1,6091\text{ oz}$, Ball Lab 2025, $n=36$) | **$42,685\text{ mm}$** ($1,6805"$, Ball Lab 2025) | **$87$** (Ball Lab 2023) | **352** (2017) $\to$ **388** (2023 e 2025, *Spherically-Tiled Tetrahedral*) | `ManufacturerSpec` + `MeasuredExactModel` |
| **Titleist Pro V1x** (2017 vs. 2023 vs. 2025) | **4 peças** (*ZG Process / High-Gradient Dual Core* + *Ionomeric Casing* + capa *Cast Urethane*) | Em 2023: *Inner Core* ampliado de $\varnothing = 1,00" = 25,40\text{ mm}$ para **$\varnothing = 1,13" = 28,702\text{ mm}$** ($r_1 = 14,351\text{ mm}$, $+44\%$ de volume) | **$45,607 \pm 0,071\text{ g}$** ($1,6087 \pm 0,0025\text{ oz}$, faixa $45,44\text{–}45,74\text{ g}$, Ball Lab 2025, $n=36$) | **$42,718\text{ mm}$** ($1,6818"$, desvio de esfericidade $0,0004" \approx 0,0102\text{ mm}$, Ball Lab 2025) | **$101$** (Ball Lab 2025) | **328** (2017) $\to$ **348** (2023 e 2025, *Tetrahedral*) | `ManufacturerSpec` + `MeasuredExactModel` |
| **TaylorMade TP5** (2021 vs. 2024) | **5 peças** (*Tri-Fast Core* / 2024 *Speed Wrapped Core* + 3 mantos progressivos *HFM Speed Layer System* + capa *Cast Urethane*) | 5 camadas com rigidez crescente do centro para a borda (*Dual-Spin Cover*) | $\le 45,93\text{ g}$ | $\ge 42,67\text{ mm}$ | — | **322** (*Seamless Tour Flight Dimple Pattern*: profundidade rasa + paredes mais íngremes) | `ManufacturerSpec` |

### B. Modelos de Elementos Finitos (FE) e Constitutivos da Literatura (Separados dos Dados Comerciais)
1. **Modelo Abaqus/Explicit sobre Geometria da Bola de Calibração USGA (Liu, Quinn & Bergström):**
   - Usa a geometria 2-piece da Bridgestone Calibration Ball ($D = 42,72\text{ mm}$, core $\varnothing = 38,5\text{ mm}$, cover Surlyn $t = 2,1\text{ mm}$); núcleo modelado pelo *Parallel Network Model* (PNM) calibrado em compressão uniaxial monotônica/cíclica até taxas de deformação de **$6000\text{ s}^{-1}$**; avalia o efeito da geometria das covinhas sobre o COR e o tempo de contato `[NumericalModelParameter]`.
2. **Modelo FE 2-Piece com Covinhas (Roh & Lee, 2007):**
   - Bola de $46\text{ g}$, $D = 42,8\text{ mm}$, espessura de capa $1,8\text{ mm}$, impacto oblíquo contra *driver* a $45\text{ m/s}$ com loft de $10,5^\circ$ `[NumericalModelParameter]`.
   - **Alerta de Armadilha Documental:** O valor **$1526\text{ g}\cdot\text{cm}^2$** citado no resumo de Roh & Lee refere-se ao **momento de inércia da cabeça do driver**, e **jamais** ao MOI da bola de golfe ($\approx 0,083\text{ a }0,090\text{ g}\cdot\text{cm}^2\cdot 10^2 = 8,3\text{–}9,0 \times 10^{-6}\text{ kg}\cdot\text{m}^2$).
3. **Modelo COMSOL Multiphysics 3-Piece com 362 Covinhas:**
   - $m = 45,93\text{ g}$, $D = 42,67\text{ mm}$ ($R = 21,335\text{ mm}$); *inner core* $\varnothing = 34,67\text{ mm}$ ($r_1 = 17,335\text{ mm}$); *mantle* $t_2 = 3,0\text{ mm}$ ($r_2 = 20,335\text{ mm}$); *cover* $t_3 = 1,0\text{ mm}$ ($r_3 = 21,335\text{ mm}$).
   - Com densidade uniforme estimada $\rho \approx 1145\text{ kg/m}^3$: volumes $V_{\text{core}} \approx 2,182\times 10^{-5}\text{ m}^3$ ($m_{\text{core}} \approx 24,98\text{ g}$), $V_{\text{mantle}} \approx 1,340\times 10^{-5}\text{ m}^3$ ($m_{\text{mantle}} \approx 15,35\text{ g}$), $V_{\text{cover}} \approx 4,89\times 10^{-6}\text{ m}^3$ ($m_{\text{cover}} \approx 5,60\text{ g}$) `[NumericalModelParameter]`.

### C. Momento de Inércia ($I$) e Fator de Distribuição Radial ($\alpha = \frac{I}{mR^2}$)
Para uma esfera sólida homogênea ($\alpha = 0,400$) com $m = 0,0456\text{ kg}$ e $R = 0,02135\text{ m}$ ($mR^2 \approx 2,0785\times 10^{-5}\text{ kg}\cdot\text{m}^2$):
$$I_{\text{solid}} = \frac{2}{5} m R^2 \approx 8,31 \times 10^{-6}\text{ kg}\cdot\text{m}^2 \quad (83,1\text{ g}\cdot\text{cm}^2)$$
Nas bolas *tour* modernas de 3 a 5 peças (onde os mantos ionoméricos e a capa de uretano possuem densidade ligeiramente superior ao centro do núcleo *high-gradient*), o momento de inércia situa-se em:
$$I \approx \mathbf{8,5 \times 10^{-6}\text{ kg}\cdot\text{m}^2} \quad \left(\text{faixa } 8,3 \times 10^{-6}\text{ a }9,0 \times 10^{-6}\text{ kg}\cdot\text{m}^2,\; \alpha \approx 0,409\right)$$

---

## 5.3. Comportamento Dinâmico Experimental (Impacto em Alta Velocidade, Temperatura, Tacos, Gramado e Aerodinâmica)

### A. Impacto Normal de Alta Velocidade e Dependência Térmica (Allen et al., 2012 — *Titleist Pro V1x*)
Ensaio de **20 bolas Titleist Pro V1x** disparadas contra placa rígida de aço a velocidades de **$25\text{ a }48\text{ m/s}$** em três temperaturas controladas (**$-0,8\ ^\circ\text{C}$, $22\ ^\circ\text{C}$ e $35,9\ ^\circ\text{C}$**), filmadas a **$37\,000\text{ fps}$** (`MeasuredSameFamily`):
- **Faixas experimentais observadas:**
  - Coeficiente de restituição: **$e \in [0,66,\; 0,82]$**
  - Tempo de contato: **$t_c \in [432,\; 621\text{ \mu s}]$** ($0,432\text{ a }0,621\text{ ms}$)
  - Deformação máxima: **$\delta_{\max} \in [5,3,\; 9,5\text{ mm}]$** ($12,4\%\text{ a }22,2\%$ do diâmetro da bola!)
- **Regressões empíricas multivariadas publicadas ($V$ em $\text{m/s}$, $T$ em $^\circ\text{C}$):**
  $$\boxed{e(V, T) = 0,835 - 0,003\,V + 0,002\,T} \quad (R^2 = 0,928)$$
  $$\boxed{t_c(V, T) = 634,15 - 4,872\,V + 1,569\,T \quad (\text{\mu s})} \quad (R^2 = 0,840)$$
  $$\boxed{\delta_{\max}(V, T) = 2,065 + 0,105\,V + 0,042\,T \quad (\text{mm})} \quad (R^2 = 0,785)$$

#### Tabela Avaliada a $T = 22\ ^\circ\text{C}$ (Referência Térmica Padrão)
| Velocidade Normal $V_n$ ($\text{m/s}$) | COR $e(V_n, 22^\circ\text{C})$ (Allen et al. / Síntese) | Tempo de Contato $t_c$ ($\text{\mu s}$) | Deformação Máxima $\delta_{\max}$ ($\text{mm}$) | Rigidez Dinâmica Efetiva $k_{\text{eff}}(V_n)$ ($\text{MN/m}$) |
| :---: | :---: | :---: | :---: | :---: |
| **$5\text{ m/s}$** | $0,864$ (Reg.) / **$0,840$** (LUT) | **$620\text{ \mu s}$** | **$1,2\text{ mm}$** (LUT) | **$1,20\text{ MN/m}$** |
| **$15\text{ m/s}$** | $0,834$ (Reg.) / **$0,825$** (LUT) | **$590\text{ \mu s}$** | **$3,5\text{ mm}$** (LUT) | **$1,20\text{ MN/m}$** |
| **$25\text{ m/s}$** | **$0,804$** ($0,800$ LUT) | **$547\text{ \mu s}$** ($550\text{ \mu s}$ LUT) | **$5,61\text{ mm}$** ($5,6\text{ mm}$ LUT) | **$1,50\text{ MN/m}$** |
| **$35\text{ m/s}$** | **$0,774$** ($0,780$ LUT) | **$498\text{ \mu s}$** ($500\text{ \mu s}$ LUT) | **$6,66\text{ mm}$** ($6,7\text{ mm}$ LUT) | **$1,85\text{ MN/m}$** |
| **$45\text{ m/s}$** | **$0,744$** ($0,760$ LUT; Calib. Ball = $0,778$ a $43,8\text{ m/s}$) | **$450\text{ \mu s}$** ($450\text{ \mu s}$ LUT) | **$7,71\text{ mm}$** ($7,7\text{ mm}$ LUT) | **$2,20\text{ MN/m}$** |
| **$60\text{ m/s}$** | **$0,720$** (LUT extrapolada) | **$430\text{ \mu s}$** (LUT) | **$9,0\text{ mm}$** (LUT) | **$2,30\text{–}2,40\text{ MN/m}$** |

- **Derivação de Rigidez e Amortecimento Equivalentes:**
  Para $m = 0,0456\text{ kg}$ e $t_c \approx 500\text{ \mu s} = 5\times 10^{-4}\text{ s}$:
  $$k_{\text{eff}} \approx \frac{\pi^2 m}{t_c^2} = \frac{9,8696 \times 0,0456}{2,5 \times 10^{-7}} \approx \mathbf{1,80 \times 10^6\text{ N/m}} \quad (1,8\text{ MN/m})$$
  Com $e \approx 0,78$, a razão de amortecimento equivalente é $\zeta \approx \frac{-\ln e}{\sqrt{\pi^2 + \ln^2 e}} \approx \mathbf{0,08}$, resultando em coeficiente de amortecimento $c = 2\zeta\sqrt{k_{\text{eff}} m} \approx \mathbf{45\text{ N}\cdot\text{s/m}}$ (faixa $35\text{–}60\text{ N}\cdot\text{s/m}$).

### B. Impacto Oblíquo com Tacos (*Driver*, *7-Iron*, *Wedge*), *Grooves* e Testes de Robô
1. **Mecanismo Físico de Geração de Spin (Cornish, Otto & Strangwood — *Spin generation in oblique impacts of golf balls*):**
   - O spin de saída **não cresce monotonicamente** com o loft: em lofts baixos a intermediários ($10^\circ\text{ a }40^\circ$), a bola rola/adere ao final do contato (*stick*) e o spin cresce com o loft; em lofts muito altos ($>50^\circ\text{–}60^\circ$), a bola entra em deslizamento grosseiro (*gross slip*) durante todo o impacto e o spin cai.
   - Em impactos secos e limpos, os sulcos da face (*grooves*) têm efeito modesto sobre o spin; sua função primária é **escoar água e fragmentos de grama** em impactos úmidos/*rough* para preservar o contato uretano–metal.
   - **Pro V1x (capa de uretano macia sobre manto rígido — *Dual-Spin / Pinning Effect*):** Em *wedges* de alto loft, a capa fina de uretano é "pinçada" entre o manto ionomérico duro e as bordas dos *grooves*, gerando muito mais *backspin* que capas duras de ionômero/Surlyn sem elevar o spin no *driver* (onde a deformação atinge o núcleo interno).
2. **Testes Comparativos de Robô e *Launch Monitor* em Modelos Comerciais:**
   - **TGW Robot Testing (2021):** Comparação controlada entre *Titleist Pro V1 2021*, *Pro V1x 2021*, *TaylorMade TP5 2021* e *Callaway Chrome Soft X*:
     - *Driver:* Pro V1x lança mais alto e com mais spin que Pro V1; Chrome Soft X atinge velocidade de saída muito alta com trajetória mais penetrante; TP5 equilibra lançamento médio e spin controlado.
     - *Wedge / Greenside:* Todas as 4 bolas *tour* de uretano atingem altíssimo *backspin* ($>6000\text{–}9000\text{ rpm}$ dependendo do golpe), muito acima de bolas 2-piece de ionômero.
   - **Today's Golfer Robot Test (2023/2024 — *Driver* a $85, 100\text{ e }115\text{ mph}$, *7-Iron* e *Wedge*):** Confirma que diferenças de compressão ($87$ na Pro V1 vs. $101$ na Pro V1x vs. $95$ na Chrome Soft X) alteram sistematicamente o *spin* de ferro médio em $300\text{–}600\text{ rpm}$ e o pico de altura em $2\text{–}4\text{ yd}$.

### C. Quique em Gramado (*Turf Bounce* — Biber et al., 2023) e Rolamento no *Green* (*Putting* — Penner)
1. **1023 Quiques Medidos em Grama Artificial e Natural (Biber, Lochmann & Leyendecker, *Sports Engineering* 2023):**
   - Medições de impacto oblíquo de bolas de golfe mostram que o gramado absorve grande parte da energia normal e altera radicalmente a dinâmica tangencial:
     - **Restituição normal efetiva ajustada ($r$):** **$r \approx 0,544$** em grama artificial e **$r \approx 0,260$** em grama natural de *tee* `[MeasuredGenericBall]`.
     - **Regime Tangencial:** A bola passa por `slip -> stick/rolling -> reverse-slip` devido à deformação viscoelástica/plástica do tapete de grama (formação de *pitch mark*), invertendo o spin e invalidando modelos de corpo rígido com $\mu$ constante se não houver redução de restituição e aumento de atrito/compliance da superfície.
2. **Transição Deslizamento $\to$ Rolamento e Desaceleração no *Green* (Penner; Experimentos com Pro V1):**
   - Após o impacto do *putter*, a bola desliza antes de atingir o rolamento puro ($V = \omega R$). Ensaios com **Titleist Pro V1** mostram início do rolamento puro em **$10\text{ cm}$** (quando lançada com leve topspin / alto acoplamento, $\mu \approx 0,40$) contra **$42,6\text{ cm}$** em lançamento com deslizamento prolongado ($\mu \approx 0,11$).
   - Em rolamento puro sobre o *green*, a desaceleração é governada pela resistência ao rolamento $\rho_g \approx 0,131$ (síntese adotada: $\rho_{\text{roll}} = 0,12$):
     $$\boxed{a_{\text{roll}} = -\frac{5}{7}\,\rho_{\text{roll}}\,g \approx -\frac{5}{7}(0,12)(9,81) \approx -0,84\text{ m/s}^2}$$

### D. Aerodinâmica de Voo Livre, Crise de Arrasto das Covinhas e Decaimento de Spin (Lyu et al., 2018; Naruo et al.)
1. **Ensaios de Voo Livre Indoor em 13 Modelos Comerciais (Lyu, Kensrud, Smith & Tosaya, *MDPI Proceedings* 2018):**
   - Disparos de $18\text{ a }91\text{ m/s}$ ($Re \approx 0,5\times 10^5\text{ a }2,6\times 10^5$) e $1500\text{ a }4500\text{ rpm}$ ($S = \frac{\omega R}{V} \in [0,03,\; 0,30]$):
     - **Crise de arrasto sem giro ($S \approx 0$):** Em baixa velocidade ($Re \le 5\times 10^4$), $C_D \approx 0,50$; entre $Re = 5\times 10^4$ e $Re = 1,0\times 10^5$, ocorre a *drag crisis* induzida pelas covinhas, derrubando $C_D$ para **$0,20\text{–}0,22$**; no regime supercrítico ($Re = 1,5\times 10^5\text{ a }2,0\times 10^5$), $C_D$ sobe levemente para **$0,24\text{–}0,26$**.
     - **Arrasto induzido pelo giro:** $C_D$ cresce com o *spin parameter* $S$ ($\Delta C_D \approx +0,20\,S$).
     - **Sustentação de Magnus ($C_L$):** Cresce de forma côncava com $S$, bem descrita por:
       $$\boxed{C_L(S) = \text{clamp}\big(1,7\,S - 2,4\,S^2,\; 0,0,\; 0,30\big)} \quad \text{para } 0 \le S \le 0,30$$
       *(Observação: para bolas com covinhas muito profundas em baixo $Re$ e baixíssimo giro, Lyu et al. também observaram casos de Magnus reverso $C_L < 0$).*
     - **Sensibilidade de *Carry*:** Para a mesma condição inicial de lançamento ($71,5\text{ m/s}$, ângulo de $6^\circ$, $3000\text{ rpm}$), a diferença de *carry* entre os modelos comerciais testados chegou a **$18\text{ m}$** exclusivamente devido às diferenças nas curvas $C_D(Re, S)$ e $C_L(Re, S)$.
2. **Torque Aerodinâmico e Decaimento de Spin (Naruo & Mizota, até $10\,000\text{ rpm}$):**
   - Medição direta em túnel de vento do torque de desaceleração rotacional em bolas reais com covinhas.
   - Na síntese do motor, o decaimento exponencial durante o voo é governado por:
     $$\boxed{\vec{\omega}(t) = \vec{\omega}_0\,e^{-\lambda t}, \qquad \lambda = 0,045\text{ s}^{-1}} \quad \text{(faixa } 0,03\text{–}0,06\text{ s}^{-1}\text{)}$$
     Perde $\sim 4,4\%/\text{s}$ (após $5\text{ s}$ retém $\sim 80\%$ do spin; após $6\text{ s}$ de voo de *driver* retém $\sim 76\%$).

---

## 5.4. Síntese Unificada: A Bola de Golfe de Referência do Motor (`GolfBallPhysics`)

Para evitar fabricar precisão misturando SKUs incompatíveis, o motor adota uma arquitetura de 3 camadas de evidência: **`genericGolfPhysics`** (síntese canônica competitiva abaixo), **`familyEvidence`** (ex.: regressões térmicas da Pro V1x) e **`modelSpecific`** (presets de camadas/covinhas/compressão de cada bola):

| Parâmetro Físico Canônico | Valor de Síntese (`GolfBallPhysics`) | Faixa Realista / Experimental | Origem / Justificativa |
| :--- | :---: | :---: | :--- |
| **Massa ($m$)** | **$0,0456\text{ kg}$** ($45,6\text{ g}$) | $0,0452\text{ – }0,04593\text{ kg}$ | Centro das bolas *tour* medidas no Ball Lab ($45,61\text{–}45,62\text{ g}$) e Calibration Ball ($45,2\text{ g}$), abaixo do teto USGA ($45,93\text{ g}$) |
| **Raio ($R$) / Diâmetro ($D$)** | **$0,02135\text{ m}$** ($D = 42,70\text{ mm}$) | $R \in [0,021335,\; 0,02140]\text{ m}$ | Acima do mínimo USGA ($42,67\text{ mm}$), alinhado à Pro V1/V1x ($42,685\text{–}42,718\text{ mm}$) e Calibration Ball ($42,72\text{ mm}$) |
| **Área Frontal ($A = \pi R^2$)** | **$1,432 \times 10^{-3}\text{ m}^2$** | $1,430 \text{ – } 1,439 \times 10^{-3}\text{ m}^2$ | Geometria esférica ($A/m \approx 0,0314\text{ m}^2/\text{kg}$, alta densidade balística) |
| **Volume ($V_{\text{vol}}$) e Densidade ($\rho_{\text{ball}}$)** | **$4,076 \times 10^{-5}\text{ m}^3$** / **$1119\text{ kg/m}^3$** | $1105\text{ – }1145\text{ kg/m}^3$ | Esfera sólida multicamada (mais densa que a água — afunda em obstáculos hídricos!) |
| **Momento de Inércia ($I$)** | **$8,5 \times 10^{-6}\text{ kg}\cdot\text{m}^2$** | $8,3 \times 10^{-6}\text{ – }9,0 \times 10^{-6}\text{ kg}\cdot\text{m}^2$ | Acima da esfera homogênea ($8,31\times 10^{-6}$) devido aos mantos ionoméricos/capa ($\alpha \approx 0,409$) |
| **Pressão Interna (`internalPressure`)** | **`None` (Sólida Multicamada)** | — | Polibutadieno reticulado + ionômero + uretano/Surlyn |
| **Rigidez Dinâmica Base ($k_{\text{eff}}$)** | **$1,8 \times 10^6\text{ N/m}$** ($1,8\text{ MN/m}$) | $1,2 \times 10^6\text{ – }2,4 \times 10^6\text{ N/m}$ | Derivada de $t_c \approx 450\text{–}620\text{ \mu s}$; dependente da velocidade $k_{\text{eff}}(V_n) = \text{clamp}(625\,000 + 35\,000 V_n,\; 1,2\times 10^6,\; 2,4\times 10^6)$ |
| **Amortecimento ($\zeta$ e $c$)** | **$\zeta = 0,08$** / **$c = 45\text{ N}\cdot\text{s/m}$** | $\zeta \in [0,06,\; 0,11]$, $c \in [35,\; 60]\text{ N}\cdot\text{s/m}$ | Consistente com $e \approx 0,76\text{–}0,82$; usado em contato contínuo/visual (nunca duplicar com impulso de COR) |
| **Atrito Base da Bola ($\mu_s, \mu_k$)** | **$\mu_s = 0,32$**, **$\mu_k = 0,25$** | $\mu \in [0,11,\; 0,45]$ | Combinado via média geométrica $\mu_{\text{eff}} = \sqrt{\mu_{\text{ball}}\,\mu_{\text{surf}}}$ com a superfície |
| **Resistência ao Rolamento no *Green* ($\rho_{\text{roll}}$)** | **$0,12$** ($a_{\text{roll}} \approx -0,84\text{ m/s}^2$) | $0,08\text{ – }0,18$ no *green* | Modelo de Penner $a_{\text{roll}} = -\frac{5}{7}\rho_{\text{roll}}g$ (em piso rígido liso cai para $0,005\text{–}0,020$) |
| **Fator de Covinhas (`dimpleFactor`)** | **$1,0$** (Bola *Tour* 332–388 covinhas) | $0,0$ (lisa) a $1,05$ (covinhas otimizadas) | Desloca o Reynolds efetivo na crise de arrasto: $Re_{\text{eff}} = Re / \text{lerp}(2,2,\; 1,0,\; \text{dimpleFactor})$ |
| **Taxa de Decaimento de Spin ($\lambda$)** | **$0,045\text{ s}^{-1}$** | $0,030\text{ – }0,060\text{ s}^{-1}$ | Decaimento exponencial em voo $\omega(t) = \omega_0 e^{-\lambda t}$ |
| **Limite Numérico Angular ($\omega_{\max}$)** | **$1500\text{ rad/s}$** ($\approx 14\,324\text{ rpm}$) | Spin típico de jogo: $1500\text{ – }10\,500\text{ rpm}$ | Segurança numérica para evitar explosão em colisões extremas |

---

## 5.5. Variáveis, Tabelas (LUTs), Funções e Arquitetura de Código para Golfe

### A. Tabelas de Consulta (LUTs) e Funções Físicas em Rust

```rust
/// Curva de Restituição Normal Base COR(V_n) a T = 22 °C contra barreira rígida (aço)
pub const GOLF_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.840),
    (5.0,  0.840),
    (15.0, 0.825),
    (25.0, 0.800),
    (35.0, 0.780),
    (45.0, 0.760), // Calibration Ball USGA a 43.83 m/s = 0.778; Pro V1x Allen et al. = 0.744
    (60.0, 0.720),
];

/// Curva de Deformação Máxima delta_max(V_n) em metros (para squash visual, som e área de contato)
pub const GOLF_DEFORMATION_LUT: &[(f64, f64)] = &[
    (0.0,  0.0000),
    (5.0,  0.0012),
    (15.0, 0.0035),
    (25.0, 0.0056),
    (35.0, 0.0067),
    (45.0, 0.0077),
    (60.0, 0.0090),
];

/// Curva de Tempo de Contato t_c(V_n) em segundos (sub-milissegundo: 0.43 ms a 0.62 ms)
pub const GOLF_CONTACT_TIME_LUT: &[(f64, f64)] = &[
    (5.0,  0.00062),
    (15.0, 0.00059),
    (25.0, 0.00055),
    (35.0, 0.00050),
    (45.0, 0.00045),
    (60.0, 0.00043),
];

/// Curva de Arrasto Base CD_0(Re_eff) sem giro — Crise de Arrasto das Covinhas (Lyu et al. 2018)
pub const GOLF_CD_RE_LUT: &[(f64, f64)] = &[
    (40_000.0,  0.50),
    (50_000.0,  0.48), // Início da drag crisis
    (70_000.0,  0.38),
    (85_000.0,  0.28),
    (100_000.0, 0.22), // Vale da drag crisis (~35 m/s)
    (150_000.0, 0.24), // Regime supercrítico (~52.5 m/s)
    (200_000.0, 0.26), // Alta velocidade de driver (~70 m/s)
];

/// Perfis específicos de modelos de bola de golfe (ModelSpecific + FamilyEvidence)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GolfBallPreset {
    CompetitiveSynthesis,       // Síntese canônica (45.6 g, D = 42.70 mm, 360 dimples eq.)
    UsgaBridgestoneCalibration, // 2-piece Surlyn 60 Shore D (45.2 g, D = 42.72 mm, 432 dimples, e=0.778 @ 43.8 m/s)
    TitleistProV1_2025,         // 3-piece Cast Urethane (45.62 g, D = 42.685 mm, 388 dimples, comp 87)
    TitleistProV1x_2025,        // 4-piece Dual Core Urethane (45.61 g, D = 42.718 mm, 348 dimples, comp 101)
    CallawayChromeSoftX,        // 4-piece Dual Mantle TPU (45.6 g, D = 42.723 mm, 332 HEX dimples, comp 95)
    TaylorMadeTP5_2024,         // 5-piece Speed Wrapped Core (45.6 g, D = 42.70 mm, 322 Seamless dimples)
}

/// Calcula o COR normal combinando velocidade normal V_n (m/s), temperatura T (°C) e escala da superfície
pub fn golf_effective_cor(v_n: f64, temp_c: f64, surface_restitution_scale: f64) -> f64 {
    let base_cor = interpolate_lut(GOLF_COR_LUT, v_n.abs());
    // Correção térmica experimental de Allen et al. (2012) centrada em T_ref = 22 °C (+0.002 por °C)
    let temp_delta = 0.002 * (temp_c - 22.0);
    ((base_cor + temp_delta) * surface_restitution_scale).clamp(0.10, 0.90)
}

/// Calcula a rigidez dinâmica efetiva k_eff(V_n) em N/m (1.2 MN/m a 2.4 MN/m)
pub fn golf_effective_stiffness(v_n: f64) -> f64 {
    (625_000.0 + 35_000.0 * v_n.abs()).clamp(1.2e6, 2.4e6)
}

/// Calcula o Coeficiente de Arrasto CD(Re, S, dimple_factor)
pub fn golf_drag_coefficient(re: f64, spin_param: f64, dimple_factor: f64) -> f64 {
    // Deslocamento da crise de arrasto pela eficiência das covinhas (1.0 = normal, 0.0 = esfera lisa)
    let crisis_shift = 2.2 + (1.0 - 2.2) * dimple_factor.clamp(0.0, 1.05);
    let re_eff = re / crisis_shift;
    let cd_base = interpolate_lut(GOLF_CD_RE_LUT, re_eff);
    // Acréscimo de arrasto induzido pelo spin (+0.20 * S)
    (cd_base + 0.20 * spin_param).clamp(0.20, 0.55)
}

/// Calcula o Coeficiente de Sustentação Magnus CL(Re, S) com atenuação suave em baixo Reynolds
pub fn golf_lift_coefficient(re: f64, spin_param: f64) -> f64 {
    let s = spin_param.clamp(0.0, 0.30);
    let cl_high_re = (1.7 * s - 2.4 * s * s).clamp(0.0, 0.30);
    // Atenuação smoothstep abaixo de Re = 70_000 para evitar sustentação irreal perto do chão
    let t = ((re - 40_000.0) / (70_000.0 - 40_000.0)).clamp(0.0, 1.0);
    let low_speed_factor = t * t * (3.0 - 2.0 * t);
    cl_high_re * low_speed_factor
}
```

### B. Matriz de Superfícies de Contato para Golfe (`SurfaceMaterial`)

Como demonstrado por Biber et al. (2023) e Penner, a distinção entre superfícies rígidas (aço, concreto, face do taco) e superfícies complacentes de grama (*green*, *fairway*, *rough/tee*) é governada pelos parâmetros de superfície combinados com a bola ($\mu_{\text{eff}} = \sqrt{\mu_{\text{ball}}\,\mu_{\text{surf}}}$):

| Superfície / Objeto | `restitutionScale` | `staticFriction` ($\mu_s$) | `kineticFriction` ($\mu_k$) | `rollingResistance` ($\rho_{\text{roll}}$) | `compliance` | Comportamento Físico Emergent no Motor |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Placa de Aço / Barreira USGA** | **$1,00$** | $0,30$ | $0,22$ | $0,004$ | $0,00$ | Reproduz exatamente o COR laboratorial ($0,76\text{–}0,84$) |
| **Face de Taco — Titânio / Aço (*Driver / Irons / Wedges*)** | **$1,00\text{–}1,06$** (*trampoline effect* até limite CT $257\text{ \mu s}$) | $0,45\text{–}0,65$ (seco) / $0,20$ (molhado sem *grooves*) | $0,38\text{–}0,52$ | — | $0,02$ | Gera *launch angle* e *backspin/sidespin* diretamente da normal inclinada (*loft* + *face angle*) e velocidade da cabeça |
| **Concreto / Asfalto (*Cart Path*)** | **$0,95$** | $0,40$ | $0,32$ | $0,015$ | $0,01$ | Quique altíssimo e vivo, rolamento muito longo |
| **Piso Polido / Madeira Indoor** | **$0,88$** | $0,32$ | $0,25$ | $0,005\text{–}0,020$ | $0,05$ | Quique médio-alto, baixa perda no rolamento |
| **Grama Artificial (*Synthetic Turf*)** | **$0,68$** ($e_{\text{eff}} \approx 0,544$) | $0,55$ | $0,42$ | $0,080$ | $0,40$ | Calibrado com Biber et al. (2023): amortecimento normal + inversão de spin |
| ***Green* de Golfe (Grama Aparada Curta)** | **$0,48\text{–}0,55$** | $0,60$ | $0,40$ | **$0,120$** ($a \approx -0,84\text{ m/s}^2$) | $0,65$ | Recebe *approach* com *backspin* (*bite/check*), transiciona de *skid* para rolamento em $10\text{–}42\text{ cm}$ e desacelera segundo Penner |
| ***Fairway* (Grama Média)** | **$0,40$** | $0,65$ | $0,48$ | **$0,200$** ($a \approx -1,40\text{ m/s}^2$) | $0,75$ | Quique amortecido e parada rápida no rolamento |
| ***Tee* Natural / *Rough* Macio** | **$0,33$** ($e_{\text{eff}} \approx 0,260$) | $0,75$ | $0,58$ | **$0,350$** | $0,90$ | Calibrado com Biber et al. (2023) para grama natural ($r \approx 0,260$): absorve quase toda a energia vertical |

---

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

# Seção 7: Super Ball (`superball` — Elastômero Maciço de Alta Resiliência / Polibutadieno, Síntese Canônica $47,0\text{ mm} / 49,5\text{ g}$ e Classes $20\text{ a }60\text{ mm}$)

> **Fontes Primárias Analisadas (100% Lidas — Novos Arquivos Padronizados Preferidos):**
> - [`1. Levantamento de características estáticas.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/1.%20Levantamento%20de%20caracter%C3%ADsticas%20est%C3%A1ticas.md)
> - [`2. Levantamento de movimento e comportamento físico.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/2.%20Levantamento%20de%20movimento%20e%20comportamento%20f%C3%ADsico.md)
> - [`3. Síntese em uma única Super Ball.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/3.%20S%C3%ADntese%20em%20uma%20%C3%BAnica%20Super%20Ball.md)
> - [`4. Funções e variáveis para o motor de física.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/4.%20Fun%C3%A7%C3%B5es%20e%20vari%C3%A1veis%20para%20o%20motor%20de%20f%C3%ADsica.md)
> - [`processo de pesquisa - superball.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/processo%20de%20pesquisa%20-%20superball.md)

---

## 7.1. Levantamento de Características Estáticas: Amostras Experimentais, Patente Original, Wham-O/Zectron e Produtos Comerciais

Os dados reais de **Super Balls** estão distribuídos entre **estudos experimentais de impacto**, **patentes** e **fichas comerciais industriais**. Para manter rigor científico absoluto, cada valor é classificado segundo sua origem:
- **`[E]` Medido Experimentalmente** (pesado ou cronometrado em artigo científico);
- **`[D]` Derivado por Cálculo** ($\rho = \frac{m}{\frac{4}{3}\pi r^3}$ e, para esfera maciça homogênea condicional, $I = \frac{2}{5} m r^2 = 0,40 m r^2$);
- **`[P]` Patente** (`US 3,241,834` de Stingley / Wham-O, ou patentes correlatas);
- **`[F]` Fabricante / Comercial** (catálogos Wham-O, Fullerton Manufacturing, Ding Cheng, Yiwu, Arbor Scientific);
- **`[M]` Parâmetro de Modelo / Ajuste Numérico** (ex.: módulo $E$ assumido ou rigidez de retorno calibrada para casar o COR).

### A. Catálogo Completo de Amostras Experimentais de Laboratório (Cross 1999, 2002, 2007, 2010, 2014; Tamiya 2010; IYPT)

> [!IMPORTANT]
> **Rastreabilidade de Material e Densidade:** Rod Cross denomina seus espécimes apenas como *superball* (sem declarar fabricante ou formulação química); apenas o estudo de **Tamiya (2010)** identifica explicitamente a amostra de $48\text{ mm} / 52,51\text{ g}$ como **polibutadieno** (*polybutadiene superball*). Notavelmente, as três amostras centrais na faixa de **$43\text{ a }48\text{ mm}$** convergem para uma mesma janela de densidade volumétrica derivada (**$\rho \approx 0,892\text{ a }0,910\text{ g/cm}^3$**), distinta da gravidade específica $\text{SG} \approx 1,0\text{–}1,3$ (alvo $1,02$) da patente original da Wham-O.

| Amostra Científica | Diâmetro ($D$) | Massa ($m$) | Densidade Derivada ($\rho$) `[D]` | Material / Construção | Momento de Inércia ($I = 0,4 m r^2$) `[D]` | Dados Mecânicos e Dinâmicos Principais |
| :--- | :---: | :---: | :---: | :--- | :---: | :--- |
| **Cross 2007 — `B3`** | **$26,0\text{ mm}$** `[E]` | **$8,50 \pm 0,02\text{ g}$** `[E]` | **$0,924\text{ g/cm}^3$** ($924\text{ kg/m}^3$) | Não informado (Shore/E: —) | **$5,75 \times 10^{-7}\text{ kg}\cdot\text{m}^2$** | $k_s = 12\text{ kN/m} \pm 5\%$ `[E]`; $k_d = 23\text{ kN/m}$ `[D/M]`; $t_c = 1,9 \pm 0,1\text{ ms}$ `[E]`; $\text{COR} = 0,90 \pm 0,02$ `[E]` |
| **IYPT — Superball $26\text{ mm}$** | **$26,0\text{ mm}$** `[E]` | **$8,3\text{ g}$** `[E]` | **$0,902\text{ g/cm}^3$** ($902\text{ kg/m}^3$) | Superfície nova *tacky* | **$5,61 \times 10^{-7}\text{ kg}\cdot\text{m}^2$** | Início de deslizamento em canal de alumínio a $47^\circ \implies \mu \approx \tan 47^\circ \approx 1,07$ ($\sim 1,0$ em espuma) `[E]` |
| **Cross 2007 — `B2`** | **$38,0\text{ mm}$** `[E]` | **$24,8\text{ g}$** `[E]` | **$0,863\text{ g/cm}^3$** ($863\text{ kg/m}^3$) | Não informado (Shore/E: —) | **$3,58 \times 10^{-6}\text{ kg}\cdot\text{m}^2$** | $k_s = 13\text{ kN/m}$ `[E]`; $k_d = 36\text{ kN/m}$ `[D/M]`; $t_c = 2,6\text{ ms}$ `[E]`; $\text{COR} = 0,90 \pm 0,02$ `[E]` |
| **Cross 1999** | **$43,1\text{ mm}$** `[E]` | **$37,4\text{ g}$** `[E]` | **$0,892\text{ g/cm}^3$** ($892\text{ kg/m}^3$) | Não informado (amostra c/ microfissuras) | **$6,95 \times 10^{-6}\text{ kg}\cdot\text{m}^2$** | Compressão $F \propto x^{1,32}$ `[E]`; $v_{\text{inc}} = 3,12\text{ m/s}$, $v_{\text{reb}} = 2,33\text{ m/s}$, $\text{COR} \approx 0,747$ `[D]`, $t_c = 3,00\text{ ms}$ `[E]`, $F_{\max} \approx 121,8\text{ N}$ |
| **Cross 2002 ($46\text{ mm}$)** | **$46,0\text{ mm}$** `[E]` | **$46,4\text{ g}$** `[E]` | **$0,910\text{ g/cm}^3$** ($910\text{ kg/m}^3$) | Não informado; $\alpha = 0,40$ adotado no estudo | **$9,82 \times 10^{-6}\text{ kg}\cdot\text{m}^2$** | Impacto oblíquo ($2,69\text{ m/s}, 36^\circ$): $\text{COR}_n = 0,91$ `[E]`; spin salta de $0 \to 98,4\text{ rad/s}$ ($940\text{ rpm}$) `[E]`, $v_{x2}/v_{x1} = 0,59$ |
| **Cross 2014 ($46\text{ mm}$)** | **$46,0\text{ mm}$** `[E]` | **$46,2\text{ g}$** `[E]` | **$0,9065\text{ g/cm}^3$** ($906,5\text{ kg/m}^3$) | *Solid superball*; $\alpha = 0,40$ | **$9,78 \times 10^{-6}\text{ kg}\cdot\text{m}^2$** | Granito polido ($4,0\text{–}6,5\text{ m/s}$): $\mu_k = 0,45 \pm 0,08$ `[E]`; *grip* p/ $\theta > 20^\circ$; sai c/ $R\omega_2 \approx 2 v_{x2}$ (*overspin*) |
| **Tamiya 2010** | **$48 \pm 1\text{ mm}$** `[E]` | **$52,51 \pm 0,01\text{ g}$** `[E]` | **$0,907\text{ g/cm}^3$** ($907\text{ kg/m}^3$) | **Polibutadieno confirmado** `[E]` | **$1,21 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | Queda de $0,860\text{ m}$ ($v \approx 4,11\text{ m/s}$) entre $223\text{ e }341\text{ K}$: $\text{COR} \approx 0,56$ ($223\text{ K}$) $\to \approx 0,90$ ($>300\text{ K}$) `[E]` |
| **Cross 2007 — `B1`** | **$58,0\text{ mm}$** `[E]` | **$101,0\text{ g}$** `[E]` | **$0,989\text{ g/cm}^3$** ($989\text{ kg/m}^3$) | Não informado | **$3,40 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | $k_s = 40\text{ kN/m}$ `[E]`; $k_d = 54\text{ kN/m}$ `[D/M]`; $t_c = 4,3\text{ ms}$ `[E]`; $\text{COR} = 0,78 \pm 0,02$ `[E]` |
| **Cross 2010 ($58\text{ mm}$)** | **$58,0\text{ mm}$** `[E]` | **$103,0\text{ g}$** `[E]` | **$1,008\text{ g/cm}^3$** ($1\,008\text{ kg/m}^3$) | Super Ball® | **$3,46 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | Impacto a $4\text{ m/s}, 25^\circ$: granito ($e_y = 0,78, e_x = 0,49$), disco Super Ball ($e_y = 0,78, e_x = 0,57$), cordas tênis ($e_y = 0,91$) |
| **Cross 2002 ($60\text{ mm}$)** | **$60,0\text{ mm}$** `[E]` | **$102,5\text{ g}$** `[E]` | **$0,906\text{ g/cm}^3$** ($906\text{ kg/m}^3$) | Não informado | **$3,69 \times 10^{-5}\text{ kg}\cdot\text{m}^2$** | Piso liso de madeira ($\mu_s = 0,52 \pm 0,04$ `[E]`): reverte $v_x$ ($+1,18 \to -0,625\text{ m/s}$) e $\omega$ ($-67 \to +60\text{ rad/s}$) num único quique |

### B. A Patente Original (`US 3,241,834`, Norman H. Stingley / Wham-O, 1965/1966) e as Variantes Históricas Wham-O (`Zectron®`)
1. **Patente `US 3,241,834` (*"Highly resilient polybutadiene ball"*):**
   - **Estrutura e Composição `[P]`:** Esfera maciça moldada e vulcanizada (sem câmara nem multicamadas), composta por **$100\text{ partes}$ de polibutadieno**, **$0,5\text{–}15\text{ partes}$ de agente de vulcanização com enxofre** (preferido $\approx 5,25\text{ partes}$) e **$5\text{–}15\text{ partes}$ de carga reforçante inorgânica** — sílica hidratada, negro de carbono ou $\text{Li}_2\text{O}$ (preferido $\approx 7,5\text{ partes}$).
   - **Densidade / Specific Gravity `[P]`:** Faixa de **$1,0\text{ a }1,3$**, com alvo ótimo de maior resiliência em **$\text{SG} \approx 1,02$** ($\rho \approx 1\,020\text{ kg/m}^3$).
   - **Resiliência `[P]`:** **$> 90\%$ na escala Yerzley** (ASTM D945-59). *(Atenção metodológica: resiliência de Yerzley $>90\%$ é obtida por ensaio oscilatório de material e não deve ser copiada cegamente como $\text{COR} = 0,90$ sem validação de impacto).*
   - **Propriedades Não Fixadas na Patente:** Diâmetro, massa, dureza Shore A, módulo de Young $E$ e valor numérico de $\mu$ (apenas descrito qualitativamente como excepcionalmente alto).
2. **Produtos e Tamanhos Históricos Wham-O (`Zectron®`, 1965–1976 e Atual):**
   - Narrativa histórica de 1965 da Wham-O: bola de aproximadamente **$2\text{ in} \approx 50,8\text{ mm}$**, moldada a $320\ ^\circ\text{F}$ e $1\,000\text{ psi}$ em composto proprietário **Zectron®**, com recuperação anunciada de $\sim 90\%$ e altíssimo atrito superficial `[F]`.
   - Registros históricos de produção da fábrica terceirizada **Fullerton Manufacturing** e exemplares sobreviventes `[F]`:
     - **Large "Atom":** $1\frac{15}{16}\text{ in} = \mathbf{49,21\text{ mm}}$;
     - **Versão "Smaller Large" (1976):** $1\frac{3}{4}\text{ in} = \mathbf{44,45\text{ mm}}$;
     - **Medium:** $1\frac{1}{8}\text{ in} = \mathbf{28,58\text{ mm}}$;
     - **Mini:** $0,780\text{ in} = \mathbf{19,81\text{ mm}}$;
     - **Embalagens modernas Wham-O (`#72036` / Reissue):** $1,67\text{ in} = \mathbf{42,4\text{ mm}}$ e $1\frac{13}{16}\text{ in} = \mathbf{46,04\text{ mm}}$ `[F]`.

### C. Linhas Comerciais Maciças (Ding Cheng, Yiwu, Happy Ball) e Parâmetros de Modelagem (Christoforou & Yigit)
1. **Xinxiang City Ding Cheng — Duas Linhas Distintas (Mantidas Separadas):**
   - *Linha 1 — High Bouncing Solid Natural Rubber Ball:* Borracha natural (`NR`) maciça `[F]`, rebote anunciado de **$75\text{–}80\%$** `[F]`, sem massa/densidade/Shore publicados; diâmetros disponíveis: $15, 16, 18, 20, 25, 28, 30, 35, 40, 45, 50\text{ e }60\text{ mm}$.
   - *Linha 2 — 15–80 mm Solid Rubber Ball (Com Shore A e Densidade Publicados):* Dureza **Shore A 55** `[F]`, densidade **$\rho = 1,30\text{ g/cm}^3$** `[F]`, tolerância $\pm 0,5\text{ mm}$, rebote em queda livre de $1\text{ m} > 50\%$ `[F]`. Massas geométricas nominais (`mass_derived` `[D]`) e inércias homogêneas (`[D]`):
     - **$20\text{ mm}$:** $m = 5,45\text{ g}$, $I = 2,18 \times 10^{-7}\text{ kg}\cdot\text{m}^2$;
     - **$25\text{ mm}$:** $m = 10,64\text{ g}$, $I = 6,65 \times 10^{-7}\text{ kg}\cdot\text{m}^2$;
     - **$28\text{ mm}$:** $m = 14,94\text{ g}$, $I = 1,17 \times 10^{-6}\text{ kg}\cdot\text{m}^2$;
     - **$30\text{ mm}$:** $m = 18,38\text{ g}$, $I = 1,65 \times 10^{-6}\text{ kg}\cdot\text{m}^2$;
     - **$35\text{ mm}$:** $m = 29,18\text{ g}$, $I = 3,58 \times 10^{-6}\text{ kg}\cdot\text{m}^2$;
     - **$40\text{ mm}$:** $m = 43,56\text{ g}$, $I = 6,97 \times 10^{-6}\text{ kg}\cdot\text{m}^2$;
     - **$45\text{ mm}$:** $m = 62,03\text{ g}$, $I = 1,26 \times 10^{-5}\text{ kg}\cdot\text{m}^2$;
     - **$50\text{ mm}$:** $m = 85,08\text{ g}$, $I = 2,13 \times 10^{-5}\text{ kg}\cdot\text{m}^2$;
     - **$60\text{ mm}$:** $m = 147,03\text{ g}$, $I = 5,29 \times 10^{-5}\text{ kg}\cdot\text{m}^2$.
2. **Yiwu Fangfang Pet Articles (*Solid Natural Rubber Bouncing Ball*):**
   - **Variante S ($45\text{ mm}$ `[F]` / $50\text{ g}$ `[F]`):** $\rho = \mathbf{1,048\text{ g/cm}^3}$ `[D]`, $I = \mathbf{1,01 \times 10^{-5}\text{ kg}\cdot\text{m}^2}$ `[D]`.
   - **Variante M ($60\text{ mm}$ `[F]` / $110\text{ g}$ `[F]`):** $\rho = \mathbf{0,973\text{ g/cm}^3}$ `[D]`, $I = \mathbf{3,96 \times 10^{-5}\text{ kg}\cdot\text{m}^2}$ `[D]`.
3. **Comparador Elastômero — Happy Ball vs. Unhappy Ball (`Arbor Scientific P6-1000`, Cross 2000):**
   - Diâmetro **$25,4\text{ mm}$** ($1\text{ in}$) `[F]`; material identificado por Cross (2000) como **neoprene** (*Happy Ball*) vs. **Norsorex** (*Unhappy Ball*, $10,3\text{ g}$) `[E]`. Ambas têm massa e rigidez estática semelhantes, mas a *Happy Ball* recupera quase toda a altura de queda enquanto a *Unhappy Ball* é quase totalmente morta — provando que **rigidez estática semelhante não implica COR semelhante** (o diferencial está na histerese dinâmica).
4. **Parâmetros de Modelagem Assumidos vs. Medidos (Christoforou & Yigit sobre a bola de Cross 1999):**
   - Ao modelar a Super Ball de $43,1\text{ mm} / 37,4\text{ g}$ ($\rho = 892\text{ kg/m}^3$ `[D]`), os autores assumem da literatura geral de borrachas **$E = 2,2\text{ MPa}$** `[M]` e **$\nu = 0,5$** `[M]`, e calibram amortecimento $c = 140\text{ kg/s}$ `[M]`, indentação de transição $4\text{ mm}$ `[M]`, rigidez de carga $K_p = 5,45 \times 10^4\text{ N/m}$ `[M]`, rigidez de descarga $K_r = 7,08 \times 10^4\text{ N/m}$ ($\lambda = 1,3$) `[M]` e $\zeta = 0,16$ `[M]`. Esses valores são preservados estritamente como parâmetros de modelo `[M]`, nunca como medições diretas.

---

## 7.2. Comportamento Dinâmico Experimental (Compressão, Impactos Empilhados, *Grip-Slip / Overspin* e Temperatura)

### A. Compressão Não-Linear, Escalas com Velocidade e Endurecimento Dinâmico (`Cross 1999` e `Cross 2007`)
1. **Curva Estática Não-Linear e Relaxação (`Cross 1999`, $43,1\text{ mm} / 37,4\text{ g}$):**
   - Comprimida entre placas paralelas de aço (ciclo de $\sim 1\text{ min}$ carga, $\sim 1\text{ min}$ espera no pico com relaxação de tensão visível, descarga lenta), a bola segue a lei de potência:
     $$F \propto x^{1,32} \quad \text{[E]}$$
   - Enquanto a histerese no ciclo lento é pequena, no impacto rápido ($v_{\text{inc}} = 3,12\text{ m/s} \implies h_{\text{inc}} \approx 0,496\text{ m}$; $v_{\text{reb}} = 2,33\text{ m/s} \implies h_{\text{reb}} \approx 0,277\text{ m}$; $\text{COR} = 0,747$; $t_c = 3,00\text{ ms}$; $F_{\max} \approx 121,8\text{ N}$; $J_n \approx 0,204\text{ N}\cdot\text{s}$; $E_{\text{inc}} = 0,182\text{ J} \to E_{\text{reb}} = 0,102\text{ J}$, perda de **$44,2\%$**) a dissipação dinâmica domina completamente.
   - Em impactos entre $1\text{ e }8\text{ m/s}$, a força máxima e o tempo de contato escalam como:
     $$F_{\max} \propto v^{1,15 \pm 0,05} \quad \text{[E]}, \qquad t_c \propto v^{-0,22 \pm 0,01} \quad \text{[E]}$$
2. **Rigidez Estática ($k_s$) vs. Dinâmica Equivalente ($k_d$, `Cross 2007` a $h = 20\text{ cm} \implies v \approx 1,98\text{ m/s}$):**
   - Inferida de $t_c = \pi \sqrt{m / k_d}$, a rigidez dinâmica supera drasticamente a estática:
     - **`B3` ($26\text{ mm}, 8,50\text{ g}$):** $k_s = 12\text{ kN/m} \to k_d = 23\text{ kN/m}$, $t_c = 1,9\text{ ms}$, $\text{COR} = 0,90 \pm 0,02$ ($v_{\text{reb}} = 1,78\text{ m/s}, h_{\text{reb}} = 16,2\text{ cm}, J = 0,0320\text{ N}\cdot\text{s}$, **energia retida $81\%$ / perdida $19\%$**);
     - **`B2` ($38\text{ mm}, 24,8\text{ g}$):** $k_s = 13\text{ kN/m} \to k_d = 36\text{ kN/m}$, $t_c = 2,6\text{ ms}$, $\text{COR} = 0,90 \pm 0,02$ ($v_{\text{reb}} = 1,78\text{ m/s}, h_{\text{reb}} = 16,2\text{ cm}, J = 0,0933\text{ N}\cdot\text{s}$, **energia retida $81\%$ / perdida $19\%$**);
     - **`B1` ($58\text{ mm}, 101\text{ g}$):** $k_s = 40\text{ kN/m} \to k_d = 54\text{ kN/m}$, $t_c = 4,3\text{ ms}$, $\text{COR} = 0,78 \pm 0,02$ ($v_{\text{reb}} = 1,55\text{ m/s}, h_{\text{reb}} = 12,2\text{ cm}, J = 0,356\text{ N}\cdot\text{s}$, **energia retida $60,8\%$ / perdida $39,2\%$**; histerese modelada com carga linear $F = k_1 x$ e descarga não-linear $F = k_3 x^{2,3}$ `[M]`).
3. **Colisões Empilhadas e Múltiplos Sub-Impactos (`Cross 2007` — Efeito Estilingue):**
   - Duas Super Balls alinhadas verticalmente soltas de $h_0 \approx 20\text{ cm}$ produzem transferência dramática de momento e até **$\sim 9$ eventos sucessivos de contato** piso–bola–bola durante uma única sequência:
     - `B1` ($101\text{ g}$, inferior) + `B2` ($24,8\text{ g}$, superior): $h_{\text{inf}}/h_0 = 0,08$, **$h_{\text{sup}}/h_0 = 3,65$**;
     - `B2` (inferior) + `B1` (superior): $h_{\text{inf}}/h_0 = 0,033$, $h_{\text{sup}}/h_0 = 0,71$;
     - `B1` ($101\text{ g}$, inferior) + `B3` ($8,5\text{ g}$, superior): $h_{\text{inf}}/h_0 = 0,46$, **$h_{\text{sup}}/h_0 = 5,11$** ($\approx 1,02\text{ m}$ de altura!);
     - `B3` (inferior) + `B1` (superior): $h_{\text{inf}}/h_0 = 0,26$, $h_{\text{sup}}/h_0 = 0,49$;
     - `B1` + `B1`: $h_{\text{inf}}/h_0 = 0,58$, $h_{\text{sup}}/h_0 = 0,58$.

### B. Impactos Oblíquos, *Grip-Slip*, *Overspin* ($R\omega_2 / v_{x2} \approx 2,0\text{–}2,5$) e Reversão de Movimento (`Cross 2002, 2010, 2014` e `Garwin 1969`)
1. **Geração Explosiva de Spin a Partir do RepousoRotacional (`Cross 2002`, $46,0\text{ mm} / 46,4\text{ g}$):**
   - Incidindo a $v = 2,69\text{ m/s}$ e $\theta = 36^\circ$ da horizontal ($v_{x1} = 2,176\text{ m/s}, v_{y1} = 1,581\text{ m/s}, \omega_1 \approx 0$) sobre placa lisa instrumentada:
   - $\text{COR}_{\text{normal}} = \mathbf{0,91}$ ($v_{y2} = 1,439\text{ m/s}, J_n \approx 0,140\text{ N}\cdot\text{s}$); razão horizontal $v_{x2}/v_{x1} = \mathbf{0,59}$ ($J_t \approx 0,0408\text{ N}\cdot\text{s}$); e o spin final salta para **$\omega_2 = 98,4\text{ rad/s} \approx 940\text{ rpm}$** ($R\omega_2 = 2,263\text{ m/s} > v_{x2}$, saindo em **overspin**!).
2. **Dependência Angular, Atrito em Granito e *Overspin* de $2\times\text{ a }2,5\times$ (`Cross 2014`, $46,0\text{ mm} / 46,2\text{ g}$):**
   - Em granito polido entre $4,0\text{ e }6,5\text{ m/s}$: abaixo de $\theta \approx 20^\circ$ ocorre deslizamento contínuo (*gross slip*) controlado por **$\mu_k \approx 0,45 \pm 0,08$** (`[E]`, com $v_{x2}/v_{x1} \approx 0,8$); acima de $20^\circ$ a bola entra em fase de *grip* elástico ($v_{x2}/v_{x1}$ cai para $\approx 0,5$ em $\theta \ge 40^\circ$), atingindo geração máxima de rotação perto de **$35^\circ$** e saindo com **$R\omega_2 \approx 2 v_{x2}$** (e até **$R\omega_2 / v_{x2} \approx 2,5$** em impactos a $4,0\text{ m/s}, 39^\circ$, onde marcas de giz comprovam escorregamento reverso no final do contato!).
3. **Reversão Simultânea de Translação e Spin em Piso de Madeira (`Cross 2002`, $60,0\text{ mm} / 102,5\text{ g}$):**
   - Lançada com *backspin* a $15,9^\circ$ da vertical contra madeira dura lisa ($\mu_s = 0,52 \pm 0,04$ `[E]`):
     - **Antes:** $v_y = -4,13\text{ m/s}$, $v_x = +1,18\text{ m/s}$, $\omega = -67\text{ rad/s}$ ($v_{\text{tot}} \approx 4,30\text{ m/s}$);
     - **Depois:** $v_y = +3,57\text{ m/s}$ ($e_y = 0,864$), **$v_x = -0,625\text{ m/s}$**, **$\omega = +60\text{ rad/s}$** ($v_{\text{tot}} \approx 3,62\text{ m/s}$).
   - Um único quique inverteu tanto o sentido horizontal ($+ \to -$) quanto o sentido do giro ($- \to +$), validando também o efeito clássico de Richard Garwin (1969) da Wham-O Super-Ball® quicando no chão e sob uma mesa para retornar à mão do lançador.
4. **Interação com a Complacência da Superfície (`Cross 2010`, $58\text{ mm} / 103\text{ g}$ a $4\text{ m/s}, 25^\circ$):**
   - Granito polido: $e_y = 0,78, e_x = 0,49, S = 14,9$; Folha de borracha $3\text{ mm}$: $e_y = 0,78, e_x = 0,41, S = 14,5$; Disco de Super Ball $8\text{ mm}$: $e_y = 0,78, e_x = 0,57, S = 18,2$; **Cordas de tênis tensionadas: $e_y = 0,91, e_x = -0,10, S = 9,0$** (a superfície elástica armazena e devolve energia normal, elevando o COR de $0,78$ para $0,91$).

### C. Dependência Térmica do COR (`Tamiya 2010`, Polibutadieno $48\text{ mm} / 52,51\text{ g}$)
Largada de $h = 0,860 \pm 0,003\text{ m}$ ($v \approx 4,11\text{ m/s}$) sobre concreto coberto com linóleo após banho térmico de $10\text{ min}$ entre **$223\text{ K}$ ($-50\ ^\circ\text{C}$) e $341\text{ K}$ ($+68\ ^\circ\text{C}$)**:
- A $223\text{ K}$ ($-50\ ^\circ\text{C}$): **$\text{COR} \approx 0,56$** ($h_{\text{reb}} \approx 27,0\text{ cm}$, retém apenas **$31\%$** da energia cinética normal);
- Acima de $300\text{ K}$ ($> 27\ ^\circ\text{C}$): **$\text{COR} \to 0,90$** ($h_{\text{reb}} \approx 69,7\text{ cm}$, retém **$81\%$** da energia cinética normal);
- Ajuste empírico experimental na faixa $223\text{–}341\text{ K}$:
  $$e(T) \approx 0,90 - 6000 \, e^{-0,044 T} \quad (T \text{ em Kelvin}) \quad \text{[E/M]}$$

---

## 7.3. Síntese Canônica em Uma Única Super Ball (`SuperBallPhysics` — Preferida)

Conforme definido em [`3. Síntese em uma única Super Ball.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/3.%20S%C3%ADntese%20em%20uma%20%C3%BAnica%20Super%20Ball.md) e [`4. Funções e variáveis para o motor de física.md`](file:///run/media/th/SSD-Sandisk/ubuntu/mecanicas/sala_bolas/docs/segunda-pesquisa-bolas/pesquisa-bolas/superball/4.%20Fun%C3%A7%C3%B5es%20e%20vari%C3%A1veis%20para%20o%20motor%20de%20f%C3%ADsica.md), em vez de tirar uma média cega de todos os diâmetros, a **`SuperBallPhysics` canônica** adota como núcleo as amostras mais completas de **$46\text{–}48\text{ mm}$** (Cross 2002, Cross 2014 e Tamiya 2010), preservando as amostras de $26\text{ mm}$, $38\text{ mm}$ e $58\text{–}60\text{ mm}$ como presets secundários opcionais.

### A. Tabela Canônica de Parâmetros (`SuperBallPhysics`)

| Parâmetro no Motor | Valor Canônico Recomendado | Unidade | Faixa Observada / Base | Classificação de Evidência |
| :--- | :---: | :---: | :--- | :--- |
| **Massa (`mass`)** | **$0,0495$** | $\text{kg}$ | $0,0462\text{–}0,0525\text{ kg}$ nas amostras centrais ($46\text{–}48\text{ mm}$) | `DERIVADO` |
| **Raio (`radius`)** | **$0,0235$** | $\text{m}$ | $0,023\text{–}0,024\text{ m}$ ($23,5\text{ mm}$) | `DERIVADO` |
| **Diâmetro (`diameter`)** | **$0,0470$** | $\text{m}$ | $46\text{–}48\text{ mm}$ ($47,0\text{ mm}$) | `DERIVADO` |
| **Densidade (`density`)** | **$910$** | $\text{kg/m}^3$ | $\approx 892\text{–}910\text{ kg/m}^3$ ($\frac{0,0495}{\frac{4}{3}\pi(0,0235)^3} \approx 910,3\text{ kg/m}^3$) | `BASEADO EM DADOS` |
| **Fator de Inércia (`inertiaFactor` $\alpha$)** | **$0,40$** | — | Esfera maciça homogênea ($\frac{2}{5}mR^2$, Cross 2002/2014) | `BASEADO EM DADOS` |
| **Momento de Inércia (`inertia` $I$)** | **$1,093 \times 10^{-5}$** | $\text{kg}\cdot\text{m}^2$ | $\approx 9,78 \times 10^{-6}\text{ a }1,21 \times 10^{-5}\text{ kg}\cdot\text{m}^2$ | `DERIVADO` |
| **Rigidez de Referência (`stiffnessRef`)** | **$45\,000$** | $\text{N/m}$ | Rigidez dinâmica $36\,000\text{–}54\,000\text{ N/m}$ (avaliada em $\delta_{\text{ref}} = 4\text{ mm}$) | `DERIVADO` |
| **Expoente de Rigidez (`stiffnessExponent`)** | **$0,32$** | — | $F_s = k(\delta)\delta \propto \delta^{1,32}$ (Cross 1999) | `BASEADO EM DADOS` |
| **Deformação de Referência (`deformationRef`)** | **$0,0040$** | $\text{m}$ | $4,0\text{ mm}$ | `DERIVADO` |
| **Deformação Típica (`typicalCompression`)** | **$0,0035$** | $\text{m}$ | $3,0\text{–}4,0\text{ mm}$ ($2,5\text{–}4\text{ mm}$ inferidos/modelados) | `DERIVADO` |
| **Deformação Máxima Segura (`maxCompression`)** | **$0,0060$** | $\text{m}$ | $6,0\text{ mm}$ (início do *hardening* progressivo) | `APROXIMAÇÃO PARA JOGO` |
| **Limite Rígido (`hardCompressionLimit`)** | **$0,0075$** | $\text{m}$ | $7,5\text{ mm}$ (trava numérica anti-penetração) | `APROXIMAÇÃO PARA JOGO` |
| **COR Padrão (`corMedium`, $5\text{ m/s}$)** | **$0,88$** | — | Faixa $0,78\text{–}0,91$ (retém $77,4\%$, dissipa $\approx 22,6\% \approx 23\%$) | `DERIVADO` |
| **COR Baixa Velocidade (`corLow`, $0,5\text{–}2\text{ m/s}$)** | **$0,91$** | — | $\approx 0,90\text{–}0,91$ (retém $82,8\%$, dissipa $\approx 17\%$) | `BASEADO EM DADOS` |
| **COR Alta Velocidade (`corHigh`, $10\text{ m/s}$)** | **$0,83$** | — | Tendência $0,80\text{–}0,85$ (dissipa $\approx 31\text{–}33\%$) | `DERIVADO` |
| **Limites de COR (`corMin`, `corMax`)** | **$0,80\text{ / }0,92$** | — | $\ge 13\text{ m/s} \to 0,80$; $\le 1\text{ m/s} \to 0,92$ | `DERIVADO` |
| **Limiar de Corte (`restitutionThreshold`)** | **$0,15$** | $\text{m/s}$ | Abaixo de $0,15\text{ m/s} \implies \text{COR} = 0,0$ (evita micro-quiques eternos) | `APROXIMAÇÃO PARA JOGO` |
| **Razão de Amortecimento Equivalente ($\zeta$)** | **$0,041$** | — | Faixa $0,030\text{–}0,071$ ($\zeta = \frac{-\ln e}{\sqrt{\pi^2 + (\ln e)^2}}$ p/ $e = 0,88$) | `DERIVADO` |
| **Coeficiente de Amortecimento ($c$)** | **$3,8$** ($3,84$) | $\text{N}\cdot\text{s/m}$ | Faixa $2,83\text{–}6,69\text{ N}\cdot\text{s/m}$ ($c = 2\zeta\sqrt{k m_{\text{eff}}}$) | `DERIVADO` |
| **Duração de Contato Típica (`contactTimeRef`)** | **$0,0033$** ($3,3\text{ ms}$) | $\text{s}$ | Faixa experimental $1,9\text{–}4,3\text{ ms}$ (limites $2,3\text{ a }4,3\text{ ms}$) | `DERIVADO` |
| **Atrito Estático Base (`staticFriction` $\mu_s$)** | **$0,60$** | — | Madeira $\approx 0,52$ até $>1,0$ em superfícies *tacky* | `APROXIMAÇÃO PARA JOGO` |
| **Atrito Cinético Base (`kineticFriction` $\mu_k$)** | **$0,45$** | — | $0,45 \pm 0,08$ em granito polido (Cross 2014) | `BASEADO EM DADOS` |
| **Resistência ao Rolamento (`rollingResistance` $C_{rr}$)** | **$0,012$** | — | Faixa $0,005\text{–}0,020$ ($a_{rr} = C_{rr}g \approx 0,118\text{ m/s}^2$) | `APROXIMAÇÃO PARA JOGO` |
| **Decaimento de Spin no Ar (`spinDecayAir` $\lambda_\omega$)** | **$0,05$** | $\text{s}^{-1}$ | $\omega(t) = \omega_0 e^{-0,05 t}$ ($t_{1/2} \approx 13,9\text{ s}$; retém $95\%$ em $1\text{ s}$) | `APROXIMAÇÃO PARA JOGO` |
| **Coeficiente de Arrasto (`dragCoefficient` $C_D$)** | **$0,47$** | — | Esfera lisa subcrítica ($0,44\text{–}0,50$); ativo p/ $v \ge 5\text{ m/s}$ | `APROXIMAÇÃO PARA JOGO` |
| **Área de Seção Transversal (`area` $A$)** | **$0,001735$** | $\text{m}^2$ | $A = \pi (0,0235)^2 \approx 1,7349 \times 10^{-3}\text{ m}^2$ | `DERIVADO` |
| **Temperatura de Referência (`referenceTemperature`)** | **$296,15$** | $\text{K}$ | $\approx 23\ ^\circ\text{C}$ (ambiente seco padrão) | `DERIVADO` |

### B. Fórmulas e Tabelas de Calibração do Motor (`SuperBallPhysics`)
1. **Rigidez Não-Linear Progressiva e *Hardening* de Segurança:**
   $$k(\delta) = 45\,000 \left(\frac{\max(\delta, 10^{-4})}{0,004}\right)^{0,32} \quad [\text{N/m}], \qquad F_s(\delta) = k(\delta)\,\delta$$
   - **Tabela de Rigidez Efetiva:** $1\text{ mm} \to 28,9\text{ kN/m}$; $2\text{ mm} \to 36,0\text{ kN/m}$; $3\text{ mm} \to 41,2\text{ kN/m}$; **$4\text{ mm} \to 45,0\text{ kN/m}$**; $5\text{ mm} \to 48,3\text{ kN/m}$; $6\text{ mm} \to 51,2\text{ kN/m}$.
   - **Estimativa Energética de Compressão no Impacto ($\frac{1}{2}m_{\text{eff}}v_n^2 \approx U(\delta) = \frac{K}{2,32}\delta^{2,32}$):**
     $$K = \frac{45\,000}{(0,004)^{0,32}} \approx 2,684 \times 10^5\text{ N/m}^{1,32} \implies \delta_{\text{est}}(v_n) = \left(\frac{2,32 \cdot \frac{1}{2} m_{\text{eff}} v_n^2}{K}\right)^{\frac{1}{2,32}}$$
     *(Produz $\approx 1,3\text{ mm}$ a $1\text{ m/s}$; $2,4\text{ mm}$ a $2\text{ m/s}$; **$3,5\text{ mm}$ a $3\text{ m/s}$**; **$5,4\text{ mm}$ a $5\text{ m/s}$**; acima de $6,0\text{ mm}$ atua o limite seguro).*
   - **Segundo Estágio de *Hardening* ($6,0\text{ mm} < \delta \le 7,5\text{ mm}$):**
     $$F_{\text{hard}}(\delta) = 150\,000(\delta - 0,006) + 2\,000\,000(\delta - 0,006)^2, \qquad \delta_{\max} = \min(\delta, \; 0,0075\text{ m})$$
   - **Recuperação Rápida da Forma Pós-Contato:** $\delta(t + \Delta t) = \delta(t) \cdot e^{-\Delta t / 0,003}$.
2. **Curva Compacta e LUT de Restituição Normal (`getCOR`):**
   - **Equação analítica compacta:** $e(v_n) = \text{clamp}\big(0,92 - 0,010\max(v_n - 1, \; 0), \; 0,80, \; 0,92\big)$ (para $v_n \ge 0,15\text{ m/s}$; $0,0$ abaixo de $0,15\text{ m/s}$).
   - **Tabela / LUT por trechos (`getCOR`):**
     | $|v_n|$ ($\text{m/s}$) | $< 0,15$ | $0,5$ | $1,0$ | $2,0$ | $3,0$ | $5,0$ | $8,0$ | $10,0$ | $\ge 13,0$ |
     | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
     | **$\text{COR}$** | **$0,00$** *(cutoff)* | **$0,92$** | **$0,92$** | **$0,91$** | **$0,90$** | **$0,88$** | **$0,85$** | **$0,83$** | **$0,80$** |
     | **$\zeta$ equiv.** | — | $0,026$ | $0,026$ | $0,030$ | $0,034$ | **$0,041$** | $0,052$ | $0,059$ | $0,071$ |
     | **$c$ equiv. ($\text{N}\cdot\text{s/m}$)** | — | $2,49$ | $2,49$ | $2,83$ | $3,16$ | **$3,84$** | $4,86$ | $5,59$ | $6,69$ |
3. **Duração do Contato Dependente da Velocidade (`contactTime`):**
   $$t_c(v_n) = \text{clamp}\left(0,0033 \left(\frac{\max(v_n, 0,1)}{3,0}\right)^{-0,20}, \; 0,0023\text{ s}, \; 0,0043\text{ s}\right)$$
   *($1\text{ m/s} \to 4,1\text{ ms}$; $2\text{ m/s} \to 3,6\text{ ms}$; **$3\text{ m/s} \to 3,3\text{ ms}$**; $5\text{ m/s} \to 3,0\text{ ms}$; $8\text{ m/s} \to 2,7\text{ ms}$).*
4. **Impulso Tangencial, Massa Tangencial Efetiva ($m / 3,5$), *Stick/Slip* e *Overspin*:**
   - No ponto de contato $\vec{r}_c = -r\hat{n}$, $\vec{v}_c = \vec{v} + \vec{\omega} \times \vec{r}_c$, $v_n = \vec{v}_c \cdot \hat{n}$ e $\vec{v}_t = \vec{v}_c - v_n \hat{n}$.
   - Como $I = 0,4 m r^2 \implies \frac{1}{m} + \frac{r^2}{I} = \frac{1}{m} + \frac{2,5}{m} = \frac{3,5}{m}$, a massa efetiva tangencial contra superfície fixa é:
     $$m_{\text{eff},t} = \frac{m}{3,5}$$
   - Com restituição tangencial elástica opcional $e_x \in [0,0, \; 0,76]$ ($e_x = 0$ para *stick* simples de Coulomb; $e_x \approx 0,49\text{–}0,76$ para *elastic shear / reverse slip* de Cross 2002/2010/2014):
     $$\vec{J}_t^* = -(1 + e_x) \, m_{\text{eff},t} \, \vec{v}_t = -(1 + e_x) \frac{m}{3,5} \vec{v}_t$$
   - Combinação de atrito por par bola–superfície:
     $$\mu_s = \sqrt{\mu_{s,\text{ball}} \cdot \mu_{s,\text{surf}}}, \qquad \mu_k = \sqrt{\mu_{k,\text{ball}} \cdot \mu_{k,\text{surf}}}$$
   - Teste de aderência (*Stick* vs. *Slip*):
     $$\vec{J}_t = \begin{cases} \vec{J}_t^*, & \text{se } |\vec{J}_t^*| \le \mu_s J_n \quad (\text{Stick / Grip}) \\ -\mu_k J_n \hat{v}_t, & \text{se } |\vec{J}_t^*| > \mu_s J_n \quad (\text{Slip}) \end{cases}$$
   - Atualização sem jamais forçar $\omega = v/r$ no impacto (preservando o *overspin* natural $r\omega > v_t$):
     $$\Delta \vec{v} = \frac{\vec{J}_t}{m}, \qquad \Delta \vec{\omega} = \frac{\vec{r}_c \times \vec{J}_t}{I}$$

---

## 7.4. Implementação Completa em Rust (Estado, Perfil Canônico, Funções Físicas, Fila de Múltiplos Contatos e Matriz de Superfícies)

### A. Código Rust Completo do Módulo `superball_physics.rs` (Padrão das 18 Funções Mínimas do Motor)

```rust
use bevy::prelude::*;

/// Presets da Super Ball: inclui a Síntese Canônica preferida (47.0 mm / 49.5 g)
/// e as amostras experimentais históricas de Cross e Tamiya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuperBallPreset {
    /// SÍNTESE CANÔNICA PREFERIDA (Seção 3 e 4): D = 47.0 mm (R = 23.5 mm), m = 49.5 g, rho = 910 kg/m^3
    CanonicalSynthesis47mm,
    /// Cross (2007) B3: D = 26.0 mm, m = 8.50 g, ks = 12 kN/m, kd = 23 kN/m, COR = 0.90, tc = 1.9 ms
    Cross2007B3_26mm,
    /// Cross (2007) B2: D = 38.0 mm, m = 24.8 g, ks = 13 kN/m, kd = 36 kN/m, COR = 0.90, tc = 2.6 ms
    Cross2007B2_38mm,
    /// Cross (1999): D = 43.1 mm, m = 37.4 g, F ~ x^1.32, COR = 0.747, tc = 3.00 ms
    Cross1999_43mm,
    /// Cross (2002 / 2014): D = 46.0 mm, m = 46.4 g (2002) / 46.2 g (2014)
    Cross2002_46mm,
    /// Tamiya (2010) Polibutadieno confirmado: D = 48.0 mm, m = 52.51 g, COR(T) de 223 K a 341 K
    Tamiya2010Polybutadiene48mm,
    /// Cross (2007 B1 / 2010): D = 58.0 mm, m = 101.0 g (2007) / 103.0 g (2010), COR = 0.78
    Cross2007B1_58mm,
    /// Cross (2002) Madeira: D = 60.0 mm, m = 102.5 g, reversão simultânea de vx e spin
    Cross2002_60mm,
}

/// Estado dinâmico mínimo por frame da Super Ball (Seção 1 e 27 de `4. Funções e variáveis`).
#[derive(Component, Debug, Clone)]
pub struct SuperBallState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub orientation: Quat,
    pub angular_velocity: Vec3,
    pub mass: f32,
    pub radius: f32,
    pub inertia: f32,
    pub compression: f32,
    pub compression_rate: f32,
    pub grounded: bool,
    pub sleeping: bool,
    pub temperature_kelvin: f32,
}

/// Perfil físico constante da Super Ball (`SuperBallPhysics`).
#[derive(Resource, Debug, Clone)]
pub struct SuperBallPhysics {
    pub preset: SuperBallPreset,
    // Geometria e Inércia
    pub mass: f32,                  // 0.0495 kg
    pub radius: f32,                // 0.0235 m
    pub density: f32,               // 910.0 kg/m^3
    pub inertia_factor: f32,        // 0.40
    pub inertia: f32,               // 1.093e-5 kg*m^2
    // Contato Elástico e Deformação
    pub stiffness_ref: f32,         // 45_000.0 N/m em 4 mm
    pub stiffness_exponent: f32,    // 0.32 (F ~ delta^1.32)
    pub deformation_ref: f32,       // 0.004 m (4 mm)
    pub typical_compression: f32,   // 0.0035 m (3.5 mm)
    pub max_compression: f32,       // 0.006 m (6.0 mm)
    pub hard_compression_limit: f32,// 0.0075 m (7.5 mm)
    // Restituição Normal
    pub cor_low: f32,               // 0.91
    pub cor_medium: f32,            // 0.88
    pub cor_high: f32,              // 0.83
    pub cor_min: f32,               // 0.80
    pub cor_max: f32,               // 0.92
    pub restitution_threshold: f32, // 0.15 m/s
    // Amortecimento Equivalente (para diagnóstico/força interna; não duplicar com COR!)
    pub damping_ratio: f32,         // 0.041
    pub damping_coefficient: f32,   // 3.84 N*s/m
    // Tempo de Contato
    pub contact_time_ref: f32,      // 0.0033 s (3.3 ms)
    pub min_contact_time: f32,      // 0.0023 s (2.3 ms)
    pub max_contact_time: f32,      // 0.0043 s (4.3 ms)
    // Atrito Base da Bola
    pub static_friction: f32,       // 0.60
    pub kinetic_friction: f32,      // 0.45
    // Rolamento e Rotação
    pub rolling_resistance: f32,    // 0.012
    pub spin_decay_air: f32,        // 0.05 s^-1
    // Aerodinâmica
    pub drag_coefficient: f32,      // 0.47
    pub area: f32,                  // 0.001735 m^2
    pub reference_temperature: f32, // 296.15 K (~23 °C)
}

impl Default for SuperBallPhysics {
    /// Retorna a Síntese Canônica Preferida (`CanonicalSynthesis47mm`).
    fn default() -> Self {
        Self::from_preset(SuperBallPreset::CanonicalSynthesis47mm)
    }
}

impl SuperBallPhysics {
    pub fn from_preset(preset: SuperBallPreset) -> Self {
        let mut cfg = Self {
            preset,
            mass: 0.0495,
            radius: 0.0235,
            density: 910.0,
            inertia_factor: 0.40,
            inertia: 1.093e-5,
            stiffness_ref: 45_000.0,
            stiffness_exponent: 0.32,
            deformation_ref: 0.004,
            typical_compression: 0.0035,
            max_compression: 0.006,
            hard_compression_limit: 0.0075,
            cor_low: 0.91,
            cor_medium: 0.88,
            cor_high: 0.83,
            cor_min: 0.80,
            cor_max: 0.92,
            restitution_threshold: 0.15,
            damping_ratio: 0.041,
            damping_coefficient: 3.84,
            contact_time_ref: 0.0033,
            min_contact_time: 0.0023,
            max_contact_time: 0.0043,
            static_friction: 0.60,
            kinetic_friction: 0.45,
            rolling_resistance: 0.012,
            spin_decay_air: 0.05,
            drag_coefficient: 0.47,
            area: 0.001735,
            reference_temperature: 296.15,
        };

        match preset {
            SuperBallPreset::CanonicalSynthesis47mm => {}
            SuperBallPreset::Cross2007B3_26mm => {
                cfg.mass = 0.00850;
                cfg.radius = 0.0130;
                cfg.density = 924.0;
                cfg.stiffness_ref = 23_000.0;
                cfg.contact_time_ref = 0.0019;
                cfg.cor_medium = 0.90;
            }
            SuperBallPreset::Cross2007B2_38mm => {
                cfg.mass = 0.0248;
                cfg.radius = 0.0190;
                cfg.density = 863.0;
                cfg.stiffness_ref = 36_000.0;
                cfg.contact_time_ref = 0.0026;
                cfg.cor_medium = 0.90;
            }
            SuperBallPreset::Cross1999_43mm => {
                cfg.mass = 0.0374;
                cfg.radius = 0.02155;
                cfg.density = 892.0;
                cfg.stiffness_ref = 41_000.0;
                cfg.contact_time_ref = 0.0030;
                cfg.cor_medium = 0.747;
            }
            SuperBallPreset::Cross2002_46mm => {
                cfg.mass = 0.0464;
                cfg.radius = 0.0230;
                cfg.density = 910.0;
                cfg.stiffness_ref = 43_000.0;
                cfg.contact_time_ref = 0.0033;
                cfg.cor_medium = 0.91;
            }
            SuperBallPreset::Tamiya2010Polybutadiene48mm => {
                cfg.mass = 0.05251;
                cfg.radius = 0.0240;
                cfg.density = 907.0;
                cfg.stiffness_ref = 46_000.0;
                cfg.contact_time_ref = 0.0034;
                cfg.cor_medium = 0.90;
            }
            SuperBallPreset::Cross2007B1_58mm => {
                cfg.mass = 0.1010;
                cfg.radius = 0.0290;
                cfg.density = 989.0;
                cfg.stiffness_ref = 54_000.0;
                cfg.contact_time_ref = 0.0043;
                cfg.cor_medium = 0.78;
            }
            SuperBallPreset::Cross2002_60mm => {
                cfg.mass = 0.1025;
                cfg.radius = 0.0300;
                cfg.density = 906.0;
                cfg.stiffness_ref = 55_000.0;
                cfg.contact_time_ref = 0.0043;
                cfg.cor_medium = 0.864;
            }
        }
        if preset != SuperBallPreset::CanonicalSynthesis47mm {
            cfg.inertia = cfg.inertia_factor * cfg.mass * cfg.radius * cfg.radius;
            cfg.area = std::f32::consts::PI * cfg.radius * cfg.radius;
        }
        cfg
    }
}

/// Propriedades físicas da superfície de contato (`SurfacePhysics`).
#[derive(Debug, Clone, Copy)]
pub struct SuperBallSurfacePhysics {
    pub restitution_scale: f32,
    pub static_friction: f32,
    pub kinetic_friction: f32,
    pub rolling_resistance: f32,
    pub hardness: f32,
    /// Restituição tangencial elástica opcional ex (0.0 = stick puro; 0.49–0.76 = elastic shear/spin reversal)
    pub tangential_restitution_ex: f32,
}

/// Estrutura temporária de contato (Seção 27 de `4. Funções e variáveis`).
#[derive(Debug, Clone)]
pub struct SuperBallContact {
    pub normal: Vec3,
    pub point: Vec3,
    pub normal_velocity: f32,
    pub tangential_velocity: Vec3,
    pub cor: f32,
    pub normal_impulse: f32,
    pub tangent_impulse: Vec3,
    pub compression: f32,
    pub other_inv_mass: f32, // 0.0 para parede/piso estático; 1.0 / m2 para outra bola/objeto móvel
    pub material: SuperBallSurfacePhysics,
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// 1. Curva de COR dependente da velocidade normal (`getCOR` — Seção 6 de `4. Funções e variáveis`),
/// com suporte opcional à correção térmica de Tamiya (2010).
#[inline]
pub fn get_cor(cfg: &SuperBallPhysics, speed: f32, temp_kelvin: f32) -> f32 {
    if speed < cfg.restitution_threshold {
        return 0.0; // Regra de estabilização: evita micro-quiques eternos abaixo de 0.15 m/s
    }

    let base_cor = if speed <= 1.0 {
        0.92
    } else if speed <= 2.0 {
        lerp(0.92, 0.91, speed - 1.0)
    } else if speed <= 5.0 {
        lerp(0.91, 0.88, (speed - 2.0) / 3.0)
    } else if speed <= 8.0 {
        lerp(0.88, 0.85, (speed - 5.0) / 3.0)
    } else if speed <= 10.0 {
        lerp(0.85, 0.83, (speed - 8.0) / 2.0)
    } else if speed <= 13.0 {
        lerp(0.83, 0.80, (speed - 10.0) / 3.0)
    } else {
        0.80
    };

    // Modulação térmica experimental de Tamiya (2010) se fora da temperatura ambiente (~296 K)
    if (temp_kelvin - cfg.reference_temperature).abs() > 5.0 {
        let t_clamped = temp_kelvin.clamp(223.0, 341.0);
        let e_tamiya = (0.90 - 6000.0 * (-0.044 * t_clamped).exp()).clamp(0.50, 0.90);
        let thermal_ratio = e_tamiya / 0.887; // Normalizado em relação a 296.15 K
        (base_cor * thermal_ratio).clamp(0.50, cfg.cor_max)
    } else {
        base_cor
    }
}

/// 2. Rigidez não-linear progressiva `getContactStiffness(delta)` (Seção 8 de `4. Funções e variáveis`):
/// k(delta) = 45000 * (delta / 0.004)^0.32
#[inline]
pub fn get_contact_stiffness(cfg: &SuperBallPhysics, delta: f32) -> f32 {
    let d = delta.max(0.0001);
    cfg.stiffness_ref * (d / cfg.deformation_ref).powf(cfg.stiffness_exponent)
}

/// 3. Força elástica + segundo estágio de hardening entre 6.0 e 7.5 mm (`limitCompression`).
#[inline]
pub fn superball_spring_force(cfg: &SuperBallPhysics, compression: f32) -> f32 {
    let delta_clamped = compression.min(cfg.max_compression);
    let base_force = get_contact_stiffness(cfg, delta_clamped) * delta_clamped;

    if compression > cfg.max_compression {
        let excess = (compression - cfg.max_compression)
            .min(cfg.hard_compression_limit - cfg.max_compression);
        let hardening_force = 150_000.0 * excess + 2_000_000.0 * excess * excess;
        base_force + hardening_force
    } else {
        base_force
    }
}

/// 4. Estimativa analítica da compressão máxima a partir da energia cinética normal (`estimateCompression`):
/// 0.5 * m_eff * vn^2 = (K / 2.32) * delta^2.32
#[inline]
pub fn estimate_compression(cfg: &SuperBallPhysics, effective_mass: f32, normal_speed: f32) -> f32 {
    if normal_speed <= 1e-5 {
        return 0.0;
    }
    let exp_plus_one = 1.0 + cfg.stiffness_exponent; // 1.32
    let energy_exp = exp_plus_one + 1.0; // 2.32
    let k_const = cfg.stiffness_ref / cfg.deformation_ref.powf(cfg.stiffness_exponent);
    let kinetic_energy = 0.5 * effective_mass * normal_speed * normal_speed;
    let delta = ((energy_exp * kinetic_energy) / k_const).powf(1.0 / energy_exp);
    delta.min(cfg.hard_compression_limit)
}

/// 5. Tempo de contato dependente da velocidade normal (`getContactTime` — Seção 13):
/// tc(vn) = clamp(3.3 * (vn / 3)^-0.20, 2.3 ms, 4.3 ms)
#[inline]
pub fn get_contact_time(cfg: &SuperBallPhysics, vn: f32) -> f32 {
    let raw = cfg.contact_time_ref * (vn.max(0.1) / 3.0).powf(-0.20);
    raw.clamp(cfg.min_contact_time, cfg.max_contact_time)
}

/// 6. Amortecimento equivalente a partir do COR (Seção 11 — apenas para cálculo de força/diagnóstico).
#[inline]
pub fn equivalent_damping_from_cor(cor: f32, stiffness: f32, effective_mass: f32) -> (f32, f32) {
    let e = cor.clamp(0.05, 0.999);
    let ln_e = e.ln();
    let zeta = -ln_e / (std::f32::consts::PI * std::f32::consts::PI + ln_e * ln_e).sqrt();
    let c = 2.0 * zeta * (stiffness * effective_mass).sqrt();
    (zeta, c)
}

/// 7. Combinação de propriedades bola–superfície (`combineSurfaceProperties` — Seção 22).
#[inline]
pub fn combine_friction(ball_mu: f32, surface_mu: f32) -> f32 {
    (ball_mu * surface_mu).max(0.0).sqrt()
}

/// 8. Velocidade no ponto de contato (`computeContactVelocity` — Seção 5 e 14).
#[inline]
pub fn compute_contact_velocity(
    velocity: Vec3,
    angular_velocity: Vec3,
    radius: f32,
    normal: Vec3,
) -> (Vec3, f32, Vec3) {
    let r_c = -normal * radius;
    let v_c = velocity + angular_velocity.cross(r_c);
    let v_n = v_c.dot(normal);
    let v_t = v_c - normal * v_n;
    (v_c, v_n, v_t)
}

/// 9. Resolução de impacto normal e tangencial com geração de spin / overspin (`solveNormalImpulse` +
/// `solveTangentialImpulse` + `applySpinImpulse` — Seções 7, 15, 16, 17 e 23).
pub fn solve_superball_contact(
    ball: &mut SuperBallState,
    cfg: &SuperBallPhysics,
    contact: &mut SuperBallContact,
) {
    let (_, v_n, v_t) = compute_contact_velocity(
        ball.velocity,
        ball.angular_velocity,
        ball.radius,
        contact.normal,
    );
    contact.normal_velocity = v_n;
    contact.tangential_velocity = v_t;

    // Só aplica impulso se a bola estiver se aproximando da superfície (vn < 0)
    if v_n >= 0.0 {
        return;
    }

    // Massa efetiva normal (suporta parede fixa other_inv_mass = 0 ou colisão bola x bola)
    let inv_m1 = 1.0 / ball.mass;
    let m_eff_n = 1.0 / (inv_m1 + contact.other_inv_mass);

    // COR(vn, T) escalonado pela superfície
    let base_cor = get_cor(cfg, v_n.abs(), ball.temperature_kelvin);
    let e = (base_cor * contact.material.restitution_scale).clamp(0.0, 0.95);
    contact.cor = e;

    // Estimativa de compressão física e limitada
    let est_comp = estimate_compression(cfg, m_eff_n, v_n.abs());
    contact.compression = est_comp.min(cfg.max_compression);
    ball.compression = ball.compression.max(contact.compression);

    // Impulso normal Jn = -(1 + e) * m_eff * vn
    let j_n = -(1.0 + e) * m_eff_n * v_n;
    contact.normal_impulse = j_n;
    ball.velocity += contact.normal * (j_n * inv_m1);

    // Impulso tangencial e transferência de spin (Massa efetiva tangencial m / 3.5 para esfera maciça)
    let vt_speed = v_t.length();
    if vt_speed <= 1e-6 {
        return;
    }

    let r_c = -contact.normal * ball.radius;
    let inv_m_eff_t = inv_m1 + contact.other_inv_mass + (ball.radius * ball.radius) / ball.inertia;
    let tangent_mass = 1.0 / inv_m_eff_t; // = mass / 3.5 contra parede imóvel

    // Suporta tanto aderência clássica (ex = 0 -> vt_out = 0) quanto cisalhamento elástico (ex > 0)
    let e_x = contact.material.tangential_restitution_ex.clamp(0.0, 0.80);
    let desired_jt = -v_t * ((1.0 + e_x) * tangent_mass);

    let mu_s = combine_friction(cfg.static_friction, contact.material.static_friction);
    let mu_k = combine_friction(cfg.kinetic_friction, contact.material.kinetic_friction);

    let j_t = if desired_jt.length() <= mu_s * j_n {
        // Regime Stick / Grip (com deformação tangencial elástica se ex > 0)
        desired_jt
    } else {
        // Regime Slip (limitado pelo atrito cinético)
        -(v_t / vt_speed) * (mu_k * j_n)
    };
    contact.tangent_impulse = j_t;

    // Atualização de velocidade linear e velocidade angular (NUNCA forçar omega = v/r aqui!)
    ball.velocity += j_t * inv_m1;
    ball.angular_velocity += r_c.cross(j_t) / ball.inertia;
}

/// 10. Solver iterativo para múltiplos contatos sucessivos (Seção 18 de `4. Funções e variáveis`).
pub fn solve_multiple_contacts(
    ball: &mut SuperBallState,
    cfg: &SuperBallPhysics,
    contacts: &mut [SuperBallContact],
    iterations: usize,
) {
    let iters = iterations.clamp(6, 10);
    for _ in 0..iters {
        for contact in contacts.iter_mut() {
            solve_superball_contact(ball, cfg, contact);
        }
    }
}

/// 11. Arrasto aerodinâmico no ar (`applyDrag` — Seção 24: ativo apenas para v >= 5 m/s).
#[inline]
pub fn compute_drag_force(cfg: &SuperBallPhysics, velocity: Vec3) -> Vec3 {
    let speed = velocity.length();
    if speed < 5.0 {
        return Vec3::ZERO;
    }
    let rho_air = 1.225_f32;
    let force_mag = 0.5 * rho_air * cfg.drag_coefficient * cfg.area * speed * speed;
    -(velocity / speed) * force_mag
}

/// 12. Passo completo de atualização física (`fixedUpdate` — Seção 25 de `4. Funções e variáveis`).
pub fn step_superball_physics(
    ball: &mut SuperBallState,
    cfg: &SuperBallPhysics,
    surface_opt: Option<&SuperBallSurfacePhysics>,
    dt: f32,
) {
    if ball.sleeping {
        return;
    }

    // 1–2. Gravidade + Drag (se speed >= 5 m/s)
    let gravity = Vec3::new(0.0, -9.81, 0.0);
    let f_drag = compute_drag_force(cfg, ball.velocity);
    ball.acceleration = gravity + f_drag / ball.mass;

    // Integração Semi-Implicit Euler
    ball.velocity += ball.acceleration * dt;
    ball.position += ball.velocity * dt;

    // 3. Spin decay no ar (conserva ~95% do spin em 1 s)
    if !ball.grounded {
        ball.angular_velocity *= (-cfg.spin_decay_air * dt).exp();
    }

    // 11. Recuperação rápida da deformação visual (tau = 3 ms)
    ball.compression *= (-dt / 0.003).exp();

    // 14–15. Resistência ao rolamento quando apoiada e sem escorregamento tangencial relevante
    if let (true, Some(surf)) = (ball.grounded, surface_opt) {
        let up = Vec3::Y;
        let (_, _, v_t) =
            compute_contact_velocity(ball.velocity, ball.angular_velocity, ball.radius, up);
        if v_t.length() < 0.05 {
            let c_rr = surf.rolling_resistance.max(0.002);
            let decel = c_rr * 9.81;
            let horiz = Vec3::new(ball.velocity.x, 0.0, ball.velocity.z);
            let speed = horiz.length();
            if speed > 1e-5 {
                let new_speed = (speed - decel * dt).max(0.0);
                let dir = horiz / speed;
                ball.velocity.x = dir.x * new_speed;
                ball.velocity.z = dir.z * new_speed;
                // No rolamento puro consolidado (pós-deslizamento), a rotação acompanha v/r
                let roll_axis = up.cross(dir);
                ball.angular_velocity = roll_axis * (new_speed / ball.radius);
            }
        }
    }

    // 16. Atualização de orientação por quaternion
    let omega_len = ball.angular_velocity.length();
    if omega_len > 1e-6 {
        let delta_q = Quat::from_axis_angle(ball.angular_velocity / omega_len, omega_len * dt);
        ball.orientation = (delta_q * ball.orientation).normalize();
    }
}
```

### B. Matriz de Superfícies de Contato para a Super Ball (`SuperBallSurfacePhysics`)

| Superfície / Objeto | `restitution_scale` | `static_friction` ($\mu_{s,\text{surf}}$) | `kinetic_friction` ($\mu_{k,\text{surf}}$) | `rolling_resistance` ($C_{rr}$) | `tangential_restitution_ex` ($e_x$) | Comportamento Físico Resultante (Combinado c/ $\mu_{s,\text{ball}}=0,60, \mu_{k,\text{ball}}=0,45$) |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Concreto Rígido / Linóleo / Piso Padrão** | **$1,00$** | **$0,60$** | **$0,45$** | **$0,012$** ($a_{rr} \approx 0,118\text{ m/s}^2$) | **$0,55$** | Referência canônica ($e = 0,91$ baixa vel., $0,88$ média, $0,83$ alta; Tamiya 2010) |
| **Granito Polido / Mármore Liso** | **$1,00$** | **$0,55$** | **$0,45$** | **$0,008$** ($a_{rr} \approx 0,078\text{ m/s}^2$) | **$0,49\text{–}0,55$** | Referência exata de Cross (2010, 2014): $\mu_k = 0,45 \pm 0,08$, deslizamento $<20^\circ$, *grip* $>20^\circ$ e *overspin* $R\omega_2 \approx 2 v_{x2}$ |
| **Madeira Dura Lisa (*Hardwood Floor / Table*)** | **$0,98$** | **$0,45$** ($\mu_{\text{pair}} \approx 0,52$) | **$0,42$** | **$0,010$** ($a_{rr} \approx 0,098\text{ m/s}^2$) | **$0,76$** | Referência exata de Cross (2002): $\mu_s = 0,52 \pm 0,04$, reversão simultânea de $v_x$ e $\omega$ num único quique |
| **Alumínio Limpo / Superfície *Tacky* (Bola Nova)** | **$1,00$** | **$1,90$** ($\mu_{\text{pair}} \approx 1,07$) | **$1,40$** | **$0,015$** | **$0,65$** | Reproduz o atrito extremo $\mu \approx \tan 47^\circ \approx 1,07$ medido em Superballs novas (IYPT) |
| **Disco / Parede de Super Ball (Borracha Alta Resiliência)** | **$0,98$** | **$0,85$** | **$0,65$** | **$0,018$** | **$0,57$** | Referência de Cross (2010): $e_x = 0,57$ e fator de spin máximo $S = 18,2$ |
| **Cordas de Tênis Tensionadas / Trampolim Elástico** | **$1,05$** | **$0,50$** | **$0,38$** | **$0,025$** | **$-0,10\text{ / }0,00$** | Referência de Cross (2010): a complacência elástica das cordas eleva o COR normal de $0,78$ para **$0,91$** |
| **Espuma de Embalagem / Tapete Macio** | **$0,70$** | **$1,65$** ($\mu_{\text{pair}} \approx 1,00$) | **$1,10$** | **$0,025$** | **$0,35$** | Alto atrito superficial ($\mu \approx 1,0$, IYPT) mas com maior amortecimento normal da superfície |

---

# Seção 8: Bola de Futsal (`futsal` — Tamanho 4 Adulto FIFA Quality Pro / CBFS e Categorias Menores Sub-13 / Sub-09 / Size 58)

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

# 9. Bola de Vôlei Indoor (`Volei indoor` — Tamanho 5 FIVB + Presets Comerciais `Mikasa V200W`, `Mikasa MVA200` e `Molten V5M5000`)

## 9.1. Regulamento FIVB (2025–2028) vs. Protocolo de Homologação Laboratorial (FIVB Testing Protocol – Balls Indoor)

### A. Regra de Jogo Oficial (`FIVB Official Volleyball Rules 2025–2028`, Regra 3.1 — *Standards*, p. 16 impressa)
Aprovada pelo 39º Congresso Mundial da FIVB, a Regra 3.1 define os limites regulamentares da categoria **Vôlei Indoor** (estritamente separada de *Beach Volleyball*, que possui regra e protocolo próprios):
- **Formato e Construção Geral:** Esférica, feita de cobertura flexível de couro ou couro sintético com uma câmara interna (*bladder*) de borracha ou material semelhante.
- **Circunferência ($C$):** **$65\text{ – }67\text{ cm}$** (`RulebookLimit`) $\implies$ Diâmetro esférico equivalente $D = C/\pi = \mathbf{20,69\text{ – }21,33\text{ cm}}$ ($206,90\text{ – }213,27\text{ mm}$, centro nominal **$21,01 \pm 0,32\text{ cm}$** / $210,08 \pm 3,18\text{ mm}$, Raio equivalente $R = \mathbf{0,1035\text{ – }0,1066\text{ m}}$, centro **$0,1050\text{ m}$** — `Derived`).
- **Massa ($m$):** **$260\text{ – }280\text{ g}$** ($0,260\text{ – }0,280\text{ kg}$ — `RulebookLimit`).
- **Pressão Interna ($P$):** **$0,30\text{ – }0,325\text{ kg/cm}^2$** (`0,300–0,325 kgf/cm²`), equivalente no próprio documento FIVB a **$4,26\text{ – }4,61\text{ psi}$** ou **$294,3\text{ – }318,82\text{ hPa}$** (**$29,43\text{ – }31,88\text{ kPa}$** manométricos — `RulebookLimit`).
- **Lista Vigente de Homologação FIVB Indoor:** Inclui atualmente **Mikasa V200W** (*Official Supplier*), **Mikasa V300W**, **Molten V5M5000**, **Gala BV5595S** e **Star VB225-34**. A **Mikasa MVA200** foi a bola oficial olímpica entre Pequim 2008 e Rio 2016, mas não consta mais na lista vigente após ser substituída pela V200W em 2019.

### B. Protocolo Técnico de Homologação FIVB (`FIVB Homologation Regulations 2022 — Testing Protocol: Balls (Indoor)`, §2(a–i), p. 13)
Fornece os ensaios mecânicos laboratoriais de impacto, rebote, durabilidade e retenção de ar que toda bola Tamanho 5 aprovada precisa cumprir (máquina dimensional `CSM1` e placa de força piezoelétrica `Kistler`):

| Parâmetro de Homologação FIVB Indoor (Tamanho 5) | Requisito Oficial FIVB | Implicação Física Direta / Derivação para o Motor | Classificação |
| :--- | :--- | :--- | :--- |
| **Material da Cobertura** | Couro sintético: **Non-woven fabric + PU** | Microfibra não-tecida impregnada/revestida com poliuretano (ex.: `CLARINO` Kuraray) | `CertificationStandard` |
| **Número de Painéis** | **$8\text{ a }18\text{ painéis}$** | Cobre tanto o design de 8 painéis (MVA200) quanto o de 18 painéis (V200W, V300W, V5M5000) | `CertificationStandard` |
| **Massa** | **$270 \pm 10\text{ g}$** ($0,260\text{ – }0,280\text{ kg}$) | Massa canônica central exata: **$m = 0,270\text{ kg}$** | `CertificationStandard` |
| **Circunferência** | **$66,0 \pm 1,0\text{ cm}$** ($65,0\text{ – }67,0\text{ cm}$) | Raio canônico central exato: **$R = 0,1050\text{ m}$** ($D = 0,210\text{ m}$, $A = \pi R^2 = 0,034636\text{ m}^2$) | `CertificationStandard` |
| **Esfericidade** | **$\le 1,5\%$** | Desvio radial máximo muito baixo em repouso | `CertificationStandard` |
| **Pressão Interna de Ensaio** | **$0,300\text{ – }0,325\text{ kgf/cm}^2$** ($29,43\text{ – }31,88\text{ kPa}$) | Pressão nominal canônica do motor: **$P_0 = 31,0\text{ kPa}$** | `CertificationStandard` |
| **Temperatura de Laboratório** | **$20\text{ – }25\ ^\circ\text{C}$** | Condição térmica padrão de referência | `CertificationStandard` |
| **Força de Impacto (Queda de $1,0\text{ m}$)** | **$387,5\text{ – }402,5\text{ N}$** (centro **$395,0\text{ N}$**) | Âncora direta para calibrar a curva força–deformação $F(x, P_0) \approx 401\text{ N}$ em $x = 15\text{ mm}$ | `CertificationStandard` |
| **Altura de Rebote (Queda de $1,0\text{ m}$)** | **$60\text{ – }66\text{ cm}$** ($0,60\text{ – }0,66\text{ m}$) | Velocidade de impacto $v_i = \sqrt{2 g (1,0)} \approx \mathbf{4,43\text{ m/s}}$, rebote $v_r \approx \mathbf{3,43\text{ – }3,60\text{ m/s}}$ $\implies$ **$\text{COR} = \sqrt{h_r/h_0} = \mathbf{0,775\text{ – }0,812}$** (centro **$0,79$**); impulso normal $J_n = m(v_i + v_r) \approx \mathbf{2,12\text{ – }2,17\text{ N}\cdot\text{s}}$ e tempo de contato derivado $t_c \approx \mathbf{8,5\text{ – }11,0\text{ ms}}$ (centro **$10,0\text{ ms}$**) | `CertificationStandard` / `Derived` |
| **Durabilidade (*Endurance Test*)** | **$\ge 10\,000\text{ impactos}$ a $50 \pm 2\text{ km/h}$** ($\approx 13,89\text{ m/s}$) | Integridade estrutural da carcaça enrolada em nylon e painéis colados/termo-soldados | `CertificationStandard` |
| **Perda de Pressão** | **$\le 10\%\text{ em }72\text{ h}$** | Taxa limite de vazamento $\lambda_{\text{leak}} = -\frac{\ln(0,90)}{72 \times 3600} \approx \mathbf{4,06\times 10^{-7}\text{ s}^{-1}}$ ($\approx 0,146\%/\text{h}$) | `CertificationStandard` / `Derived` |
| **Requisitos Químicos** | Controle de corantes azo, pentaclorofenol (PCP) e tetraclorofenol (TeCP) | — | `CertificationStandard` |

---

## 9.2. Catálogo de Modelos Comerciais Reais Identificados e Geometria Superficial Medida

### A. Matriz Comparativa dos 4 Principais Modelos Comerciais (`Mikasa V200W`, `Mikasa MVA200`, `Molten V5M5000`, `Mikasa V300W`)

| Fabricante / Modelo / Época | Status FIVB | Massa e Dimensões (`[FIVB]` / `[FAB]` / `[MED]`) | Pressão (`[FIVB]` / `[FAB]` / `[MED]`) | Painéis, Juntas e Microtextura Superficial | Arquitetura Interna Documentada (Exterior $\to$ Interior) | Dados Radiais Internos e Momento de Inércia ($I$) |
| :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| **Mikasa V200W** *(Anunciada em 16/11/2018; adotada na Copa do Mundo 2019 e Jogos de Tóquio 2020)* | **Approved / Official Match Ball** | `[FIVB/FAB]` Tam. 5, $65\text{–}67\text{ cm}$, $260\text{–}280\text{ g}$. `[MED]` **Hong et al. 2020** (conjunto experimental): **$D = 0,200\text{ m}$**, **$m = 0,269 \pm 0,002\text{ kg}$** | `[FIVB]` $0,30\text{–}0,325\text{ kgf/cm}^2$. `[FAB]` JP: $0,300\text{ kgf/cm}^2$; BR: $4,27\text{–}4,62\text{ psi}$. `[MED]` **$0,300\text{ kgf/cm}^2$** | `[FAB]` **18 painéis** aerodinâmicos balanceados (*laminated* / colados, sem costura cosida); superfície **Double Dimple** + tratamento antissuor **Nano Balloon Silica** | `[FAB]` (Catálogo Mikasa 2021 + Kuraray 2018): 1. Cobertura **Super Composite Cover** em microfibra não-tecida **CLARINO** + **PU**; 2. **Rubber Layer** (borracha natural revestida); 3. **Nylon Winding Layer** (fio de nylon flexível enrolado); 4. **Butyl Rubber Bladder** | Espessuras individuais ($t_i$), massas ($m_i$) e densidades ($\rho_i$) por camada **não publicadas**. $I$ medido **não localizado**; casca fina teórica $I = \frac{2}{3}mR^2 = \mathbf{0,00179\text{ kg}\cdot\text{m}^2}$ ($R=0,10\text{ m}$) a **$\mathbf{0,00199\text{ kg}\cdot\text{m}^2}$** ($R=0,105\text{ m}$) |
| **Mikasa MVA200** *(Lançada em 2008; bola oficial Pequim 2008, Londres 2012 e Rio 2016; variante MVA200CEV)* | Histórica *(substituída pela V200W)* | `[FAB]` Tam. 5, $650\text{–}670\text{ mm}$ ($65\text{–}67\text{ cm}$), $260\text{–}280\text{ g}$. `[MED]` **Hong et al. 2020**: **$D = 0,200\text{ m}$**, **$m = 0,269 \pm 0,002\text{ kg}$**; **Ho et al. 2015**: $270 \pm 10\text{ g}$; **Hong et al. 2019** (MVA200CEV): $D \approx 21\text{ cm}$ | `[FIVB]` $0,30\text{–}0,325\text{ kgf/cm}^2$. `[MED]` **$0,300\text{ kgf/cm}^2$** | `[FAB]` **8 painéis** em formato de chama (*flame-shaped*, laminados); $\sim\mathbf{32\,000\text{ dimples}}$ (*embossed and dimpled*, redução de $\sim 30\%$ no comprimento de juntas). `[MED]` **Thomas (Table 2, p. 15)**: profundidade do dimple **$0,005\text{ in} = 0,127\text{ mm}$**, largura **$0,059\text{ in} = 1,499\text{ mm}$** (*aspect ratio* $11,83$, área de dimples $20,73\text{ in}^2$), comprimento total de juntas **$L_s = 98,98\text{ in} = 2,514\text{ m}$** | `[FAB]` (Mikasa USA Catalog 2018 p. 9 + Kuraray 2008): 1. Cobertura macia **CLARINO** (PU espumado + base de microfibra não-tecida anti-escorregamento por suor); 2. **Rubber Layer** (borracha natural revestida); 3. **Nylon Winding Layer** (*nylon-wound center*); 4. **Butyl Bladder** | Espessura estrutural das camadas **não publicada** ($0,127\text{ mm}$ é apenas a profundidade da cavidade superficial). $I$ medido **não localizado** |
| **Molten V5M5000** *(Introduzida em ~2008–2010; FIVB Approved 2009–2026)* | **Approved** | `[FIVB/FAB]` Tam. 5, $650\text{–}670\text{ mm}$, $260\text{–}280\text{ g}$. `[MED]` **Hong et al. 2020**: **$D = 0,200\text{ m}$**, **$m = 0,269 \pm 0,002\text{ kg}$**; **Hong et al. 2019**: $D \approx 21\text{ cm}$ | `[FIVB]` $0,30\text{–}0,325\text{ kgf/cm}^2$. `[FAB]` Molten BR: $4,26\text{–}4,63\text{ psi}$. `[MED]` **$0,300\text{ kgf/cm}^2$** | `[FAB]` **18 painéis** (*18-Panel Thermo-Welded* no Catálogo 2026 p. 26 / *laminated* em catálogos anteriores; nota: o artigo de 2019 chama erroneamente de *six-panel* por agrupamento visual das faixas); textura **FLISTATEC** em relevo hexagonal elevado (**Raised Honeycomb**). `[MED]` **Thomas (Table 2, p. 15)**: altura/profundidade hexagonal **$0,005\text{ in} = 0,127\text{ mm}$**, largura do hexágono **$0,034\text{ in} = 0,864\text{ mm}$** | `[FAB]` (Catálogo Molten 2026 p. 26 + Catálogo 2024/25): 1. *Surface layer* **FLISTATEC Microfibre Synthetic Leather**; 2. *Super-soft composite leather / micro-soft layer*; 3. **Rubber Layer**; 4. **Nylon Wound**; 5. **Dual-layer laminated butyl bladder** | Espessuras e densidades por camada **não publicadas**. $I$ medido **não localizado** |
| **Mikasa V300W** *(Geração ~2019)* | **Approved** | `[FIVB/FAB]` Tam. 5, $65\text{–}67\text{ cm}$, $260\text{–}280\text{ g}$ | `[FAB]` JP: **$0,300\text{ kgf/cm}^2$** recomendado; `[FIVB]` $0,30\text{–}0,325\text{ kgf/cm}^2$ | `[FAB]` **18 painéis** colados/laminados; superfície **Single Dimple** (diferente do *Double Dimple* da V200W — não copiar coeficientes aerodinâmicos da V200W sem ressalva) | `[FAB]` (Mikasa DE): 1. Couro sintético de microfibra; 2. Construção laminada/colada; 3. **Double-layer "No-Leak" butyl rubber bladder** | Dados radiais e $I$ **não localizados** |

> [!WARNING]
> **Rigor sobre Momento de Inércia ($I$) e Modelos Secundários (`Gala BV5595S`, `Star VB225-34`):**
> - Não existe na literatura pública medição experimental direta (pêndulo bifilar/trifilar/torsional) do momento de inércia $I$ de nenhuma das bolas indoor, nem decomposição radial $\{m_i, r_{i,\text{in}}, r_{i,\text{out}}, \rho_i\}$ das camadas internas.
> - Para $m = 0,269\text{ kg}$ e $R = 0,100\text{ m}$ (condição Hong et al. 2020), a casca fina ideal fornece $I_{\text{shell}} = \frac{2}{3}mR^2 \approx 1,79\times 10^{-3}\text{ kg}\cdot\text{m}^2$ e a esfera maciça fornece $I_{\text{solid}} = \frac{2}{5}mR^2 \approx 1,08\times 10^{-3}\text{ kg}\cdot\text{m}^2$. Para a bola nominal FIVB ($m = 0,270\text{ kg}$, $R = 0,1050\text{ m}$), a aproximação de casca fina fornece **$I = \frac{2}{3}mR^2 = 0,0019845 \approx 0,00199\text{ kg}\cdot\text{m}^2$**, que deve ser classificada estritamente como `Derived` / `GameApproximation` (modelo idealizado de casca fina).

---

## 9.3. Comportamento Físico Experimental: Impacto, Pressão, Contato Mão–Bola e Aerodinâmica

### A. Mecânica de Impacto Normal, Rigidez, COR × Velocidade e COR × Pressão
1. **Mikasa MVA200 — Impacto Instrumentado em Placa de Força (`Ho et al. 2015`, *Proc. IMechE Part P: J. Sports Eng. Tech.*):**
   - Ensaiou **Mikasa MVA200** ($270 \pm 10\text{ g}$) contra **Prototype A** ($270 \pm 10\text{ g}$) e **Prototype B** ($340 \pm 10\text{ g}$), disparadas verticalmente para baixo de $3,0\text{ m}$ contra placa de força com radar de velocidade, medindo velocidade, duração de contato ($t_c$), força média, força máxima ($F_{\max}$), impulso total ($J$), momento inicial, impulso incidente e momento perdido.
   - Repetibilidade experimental altíssima para a MVA200 (**$\text{ICC} = 0,998$**). Demonstrou que **bolas com exatamente a mesma massa, tamanho e pressão interna apresentam respostas mecânicas de impacto significativamente diferentes** devido à construção da carcaça e dos painéis.
2. **Mikasa MVP200 (Antiga) vs. Mikasa MVA200 (Nova) — Redução de COR por Mudança de Geração (`Chen et al. 2012`):**
   - Comparou exemplares sob mesma massa, circunferência, pressão e velocidade de voo: o **COR da MVA200 foi significativamente menor que o da antiga MVP200 ($p < 0,05$)** devido ao novo painelamento de 8 painéis e cobertura com dimples.
3. **Mikasa V200W — Rigidez, Deformação, Impulso e vGRF (`Estudos de 2022 e 2024` em Placa de Força Bertec / $1000\text{ Hz}$):**
   - Comparou **Mikasa V200W** ($260\text{–}270\text{ g}$, $66\text{ cm}$) com bolas **FOX**, **BETA** e novo protótipo: identificou diferenças estatisticamente significativas em rigidez ($p < 0,001$), força vertical de reação vGRF ($p < 0,001$) e impulso ($p = 0,012$), posicionando a **V200W no grupo de menor rigidez, menor vGRF de pico e menor impulso** em comparação às bolas FOX/BETA.
4. **Dependência Conjunta de $\text{COR}(v_n, P, \text{modelo})$ e Compressão até $50\text{ mm}$ (`Schneider et al. 2019`, *Proc. IMechE Part P*):**
   - Combinou *drop tests* (detecção acústica a **$44,1\text{ kHz}$**) e compressão quasi-estática/dinâmica em máquina universal até **$\delta = 50\text{ mm}$** (aquisição a **$12,5\text{ kHz}$**) em múltiplas pressões manométricas e velocidades de impacto.
   - Comprovou estatisticamente que **$e = e(v_n, P, \text{modelo})$** e **$k = k(P, \delta, \dot{\delta}, \text{modelo})$** (rigidez e histerese variam significativamente com pressão e velocidade).
5. **Sensibilidade Quantitativa do Quique à Pressão Interna (`Bjelica & Gardašević 2018`):**
   - Bola indoor padrão ($m = 0,270\text{ kg}$, $R = 0,105\text{ m}$, $C = 0,66\text{ m}$) solta de **$h_0 = 9,0\text{ m}$** sobre base rígida (câmera JVC GY-HM750E a $50\text{ fps}$) em 4 níveis decrescentes de pressão:

| Pressão Interna Reportada ($\text{kgf/cm}^2$) | Pressão Equivalente Aprox. ($\text{kPa}$) | Altura do 1º Rebote ($h_1$) | Altura do 2º Rebote ($h_2$) | Altura do 3º Rebote ($h_3$) | Altura do 4º Rebote ($h_4$) | Coeficiente Médio de Repulsão Reportado | Fator Normalizado Relativo a $0,320\text{ kgf/cm}^2$ |
| :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **$0,320\text{ kgf/cm}^2$** | $31,4\text{ kPa}$ | $2,52\text{ m}$ | $1,26\text{ m}$ | $0,80\text{ m}$ | $0,55\text{ m}$ | **$0,72$** | $1,000$ |
| **$0,304\text{ kgf/cm}^2$** | $29,8\text{ kPa}$ | $2,60\text{ m}$ | $1,22\text{ m}$ | $0,71\text{ m}$ | $0,42\text{ m}$ | **$0,69$** | $0,958$ |
| **$0,289\text{ kgf/cm}^2$** | $28,3\text{ kPa}$ | $2,52\text{ m}$ | $1,13\text{ m}$ | $0,71\text{ m}$ | $0,42\text{ m}$ | **$0,67$** | $0,931$ |
| **$0,275\text{ kgf/cm}^2$** | $27,0\text{ kPa}$ | $2,14\text{ m}$ | $0,92\text{ m}$ | $0,50\text{ m}$ | $0,34\text{ m}$ | **$0,64$** | $0,889$ |

   - **Derivação do Fator Linear de Pressão para o Motor:** Uma queda de $\sim 14\%$ na pressão ($0,320 \to 0,275\text{ kgf/cm}^2$) reduz o coeficiente médio em $\sim 11,1\%$ ($0,72 \to 0,64$), originando a relação linearizada de sensibilidade à pressão:
     $$f_p(P) = 1 + 0,77 \left(\frac{P}{31,0} - 1\right)$$

### B. Dinâmica do Contato Mão–Bola no Ataque (*Spike*) e Envelope de Velocidades Humanas Reais
1. **Biomecânica do Contato Mão–Bola no *Spike* (`Generic Indoor Volleyball`, PMC10499142):**
   - **Velocidade de saída pós-contato:** **$v_{\text{out}} = 13,4 \pm 2,4\text{ m/s}$**
   - **Duração do contato mão–bola ($t_{\text{hand}}$):** **$16\text{ – }27\text{ ms}$** (valor central canônico **$20\text{ ms}$** — o dobro da duração de impacto contra o piso rígido $t_{\text{floor}} \approx 10\text{ ms}$)
   - **Força estimada de translação aplicada pela mão:** **$416 \pm 99\text{ N}$** (faixa observada **$242\text{ – }681\text{ N}$**)
   - **Componente de força excêntrica associada à geração de rotação (*topspin*):** **$8\text{ – }82\text{ N}$**
2. **Velocidades Reais de Elite com a `Molten V5M5000` (`PLOS ONE 2021`, $N = 22$ atletas masculinos de elite, radar Stalker ATS II a $46,9\text{ Hz}$ em quadra de madeira):**
   - **Ataque parado (*standing spike*):** **$79\text{ – }82\text{ km/h}$** ($\approx \mathbf{21,9\text{ – }22,8\text{ m/s}}$)
   - **Ataque com corrida (*running spike*):** **$81\text{ – }85\text{ km/h}$** ($\approx \mathbf{22,5\text{ – }23,6\text{ m/s}}$)
   - **Saque em suspensão (*jump serve*):** **$86\text{ – }88\text{ km/h}$** ($\approx \mathbf{23,9\text{ – }24,4\text{ m/s}}$), com $\text{CV} \le 2,4\%$ e $\text{ICC} \ge 0,99$.
   - **Envelope de Gameplay Completo:** Toque/levantamento (*set*) **$3\text{ – }10\text{ m/s}$**; Manchete (*forearm pass*) **$5\text{ – }15\text{ m/s}$**; Saque *float* **$15\text{ – }20\text{ m/s}$**; Ataque/saque *topspin* forte **$20\text{ – }30\text{ m/s}$**.

### C. Aerodinâmica de Túnel de Vento: *Drag Crisis* e Anisotropia de Orientação (`Hong et al. 2020`, `Asai et al. 2012`)
No estudo comparativo direto de **Hong et al. (2020, *Applied Sciences* 10(9), 3256)**, exemplares das três bolas (**Mikasa V200W**, **Mikasa MVA200** e **Molten V5M5000**) foram condicionados uniformemente com **$D = 0,200\text{ m}$**, **$m = 0,269 \pm 0,002\text{ kg}$**, **$P = 0,300\text{ kgf/cm}^2$** e ensaiados em túnel de vento fechado de baixa turbulência ($\le 0,1\%$, $\rho = 1,20\text{ kg/m}^3$, aquisição a **$1000\text{ Hz}$ por $10\text{ s}$**) de **$7\text{ a }35\text{ m/s}$** (passo de $1\text{ m/s}$) em duas orientações de painel (**Face A** e **Face B**):

| Modelo Comercial | Orientação dos Painéis | Número de Reynolds Crítico $Re_{cr}$ (`[MED]` Seção Results*) | Coeficiente de Arrasto Mínimo $C_{D,\min}$ na Transição (`[MED]`) | Velocidade Crítica Equivalente $v_c$ (`[DER]` p/ $D=0,20\text{ m}, \nu=1,5\times 10^{-5}\text{ m}^2/\text{s}$) | Força Lateral a $15\text{ m/s}$ (Média $\pm$ SD em $10\text{ s}$) (`[MED]`) | Força Vertical / *Lift* Fixo a $15\text{ m/s}$ (Média $\pm$ SD em $10\text{ s}$) (`[MED]`) | Comportamento Aerodinâmico Global |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :--- |
| **Mikasa V200W** (18 painéis, *Double Dimple*) | **Face A** | **$\approx 2,9\times 10^5$** | **$\approx 0,17$** | **$\approx 21,8\text{ m/s}$** | $-0,06 \pm \mathbf{0,81\text{ N}}$ | $-0,66 \pm \mathbf{0,92\text{ N}}$ | **Menor sensibilidade à orientação** entre Faces A e B ($\Delta v_c \approx 1,5\text{ m/s}$); flutuações intensas e consistentes de *float* ($\text{SD} \approx 0,73\text{–}0,92\text{ N}$) |
| **Mikasa V200W** (18 painéis, *Double Dimple*) | **Face B** | **$\approx 2,7\times 10^5$** | **$\approx 0,15$** | **$\approx 20,3\text{ m/s}$** | $+0,27 \pm \mathbf{0,88\text{ N}}$ | $-0,46 \pm \mathbf{0,73\text{ N}}$ | Transição ligeiramente mais precoce na Face B |
| **Mikasa MVA200** (8 painéis, *Dimpled*) | **Face A** | **$\approx 2,7\times 10^5$** | **$\approx 0,14$** | **$\approx 20,3\text{ m/s}$** | $-0,38 \pm \mathbf{0,73\text{ N}}$ | $-0,77 \pm \mathbf{0,70\text{ N}}$ | Menor $C_{D,\min}$ absoluto ($0,13\text{–}0,14$); maior diferença de velocidade crítica entre orientações ($\Delta v_c \approx 3,0\text{ m/s}$) |
| **Mikasa MVA200** (8 painéis, *Dimpled*) | **Face B** | **$\approx 3,1\times 10^5$** | **$\approx 0,13$** | **$\approx 23,3\text{ m/s}$** | $+0,21 \pm \mathbf{0,84\text{ N}}$ | $-0,20 \pm \mathbf{0,86\text{ N}}$ | Crise de arrasto mais tardia na Face B |
| **Molten V5M5000** (18 painéis, *FLISTATEC Honeycomb*) | **Face A** | **$\approx 2,2\times 10^5$** | **$\approx 0,16$** | **$\approx 16,5\text{ m/s}$** | $-0,48 \pm \mathbf{0,19\text{ N}}$ | $-0,61 \pm \mathbf{0,26\text{ N}}$ | Crise de arrasto muito precoce na Face A (coincidente com **Asai et al. 2012**: $Re_{cr} \approx 2,2\times 10^5, C_D \approx 0,17$) e baixíssimo desvio-padrão ($\text{SD} = 0,19\text{ N}$) |
| **Molten V5M5000** (18 painéis, *FLISTATEC Honeycomb*) | **Face B** | **$\approx 2,8\times 10^5$** | **$\approx 0,14$** | **$\approx 21,0\text{ m/s}$** | $+0,35 \pm \mathbf{0,80\text{ N}}$ | $+0,33 \pm \mathbf{0,66\text{ N}}$ | **Salto de $4,2\times$ no SD lateral ($0,19\text{ N} \to 0,80\text{ N}$)** e deslocamento de $+4,5\text{ m/s}$ na velocidade crítica apenas girando a bola! |

*\*Nota de rastreabilidade:* O *Abstract* de Hong et al. (2020) traz números ligeiramente divergentes para a V5M5000 ($\sim 3,4\times 10^5$ e $\sim 2,7\times 10^5$); seguindo a diretriz metodológica da pesquisa, os valores da seção *Results* e gráficos do corpo do artigo são adotados como referência principal, mantendo a divergência documentada. Em todos os modelos, o regime subcrítico situa-se em **$C_{D,\text{sub}} \approx 0,48\text{ – }0,52$** (centro **$0,50$**) e, após o vale supercrítico ($0,13\text{ – }0,17$), recupera-se gradualmente para **$C_D \approx 0,18\text{ – }0,21$** em $30\text{ – }35\text{ m/s}$.

### D. Trajetórias Reais de *Float Serve* (Baixo Giro) vs. Efeito Magnus (Alto Giro / *Topspin*)
1. **Dispersão de Ponto de Queda em Lançador Mecânico (`Asai et al. 2010`, *Aerodynamics of a New Volleyball*):**
   - Lançamentos indoor a **$v_0 \approx 15\text{ m/s}$** ($Re \approx 217\,000$), rotação descrita como **"*almost nil*"** (quase nula, mas não zero), 3 orientações de painel/válvula, 10 disparos por orientação:
     - **Molten V5M5000:** Dispersão de alcance longitudinal **$\approx 0,91\text{ m}$** e dispersão lateral **$\approx 0,53\text{ m}$**.
     - **Mikasa MVA200:** Dispersão de alcance longitudinal **$\approx 1,14\text{ m}$** e dispersão lateral **$\approx 0,71\text{ m}$**.
2. **Efeito de 24 Orientações, Válvula e Logotipo no Alcance (`Tamaru et al. 2021`, *Applied Sciences* 11(19), 9269):**
   - Túnel de vento ($4\text{ – }30\text{ m/s}$) + lançador mecânico a **$h_0 = 3,0\text{ m}$**, **$v_0 = 60 \pm 1,5\text{ km/h}$ ($\approx 16,67\text{ m/s}$)**, ângulo de saída **$5,5^\circ$**, 5 disparos por configuração (24 orientações na V200W):
     - **Distância média de queda:** **Mikasa MVA200 = $6,8\text{ m}$**; **Mikasa V200W = $7,0\text{ m}$**; **Molten FLISTATEC = $7,5\text{ m}$**.
     - Apenas alterar a posição/orientação da válvula na Molten FLISTATEC gerou **diferenças de $2\text{ a }3\text{ m}$ na distância de queda**.
3. **Trajetórias 3D de *Float Serves* de Atletas de Elite (`Reiser et al. 2020`, *Frontiers in Sports and Active Living*):**
   - $92$ *float serves* indoor válidos com a **Mikasa MVA200** rastreados por 5 câmeras Basler a **$100\text{ Hz}$**:
     - **Condições iniciais médias:** **$v_0 = 17,79 \pm 0,99\text{ m/s}$**, ângulo de lançamento **$\theta_0 = 9,87 \pm 2,25^\circ$**, altura de golpe **$h_0 = 2,56 \pm 0,07\text{ m}$** (spin baixo não quantificado numericamente).
     - **Desvios de trajetória (*float*):** Erros/desvios imprevisíveis em relação à parábola suave chegando a **$\approx 1,5\text{ m}$ na vertical** e **$\approx 1,0\text{ m}$ na horizontal**.
4. **Força de Magnus Empírica em Ataques com *Topspin* (`Kao et al. 1994`, Bola Oficial Olímpica Indoor):**
   - Mediu velocidades e rotações reais de *spikes* de atletas qualificados ($V = 15\text{ – }35\text{ m/s}$, média **$19,85 \pm 1,89\text{ m/s}$**; rotação $n = 3\text{ – }8\text{ rev/s}$, média **$5,79 \pm 1,08\text{ rev/s}$** $\approx 36,4\text{ rad/s}$) e ajustou em túnel de vento ($R^2 = 0,946$) a lei de potência direta:
     $$F_M = 4,1\times 10^{-5}\, n^{0,8}\, V^{2,4} \quad [\text{N}]$$
     onde $n = \frac{|\vec{\omega}_\perp|}{2\pi}\text{ [rev/s]}$ e $V = |\vec{v}_{\text{air}}|\text{ [m/s]}$.
   - **Coeficiente de Sustentação Equivalente ($C_L$):** Como $F_M = \frac{1}{2}\rho A C_L V^2$, para $\rho = 1,20\text{ kg/m}^3$ e $R = 0,1050\text{ m}$ ($\frac{1}{2}\rho A \approx 0,02078\text{ kg/m}$):
     $$C_L(n, V) \approx 0,00197\, n^{0,8}\, V^{0,4}$$
     *(Ex.: a $V = 20\text{ m/s}$ e $n = 5\text{ rps}$ [$S_p \approx 0,165$], $C_L \approx 0,024$; a $V = 20\text{ m/s}$ e $n = 8\text{ rps}$ [$S_p \approx 0,264$], $C_L \approx 0,034$).*

---

## 9.4. Síntese Canônica: `IndoorVolleyballPhysics` (Bola Representativa + Presets Comerciais)

Seguindo integralmente os documentos `3. Síntese em uma única bola de vôlei indoor.md` e `4. Funções e variáveis para o motor de física - Volei indoor.md`, consolidamos o perfil canônico unificado da bola de vôlei indoor:

| Parâmetro Canônico | Símbolo / Campo | Valor Recomendado | Unidade | Faixa Observada / Âncora Experimental | Classificação (`EvidenceLevel`) |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **Massa** | `mass` ($m$) | **$0,270$** | $\text{kg}$ | $0,260\text{ – }0,280\text{ kg}$ (FIVB Rule 3.1 / Protocolo $270 \pm 10\text{ g}$; Hong et al. $0,269 \pm 0,002\text{ kg}$) | `CertificationStandard` / `MeasuredExactModel` |
| **Raio** | `radius` ($R$) | **$0,1050$** | $\text{m}$ | $0,1035\text{ – }0,1066\text{ m}$ ($C = 65\text{ – }67\text{ cm}$, $D = 0,207\text{ – }0,213\text{ m}$) | `Derived` |
| **Área Frontal** | `area` ($A$) | **$0,034636$** | $\text{m}^2$ | $\pi R^2$ | `Derived` |
| **Momento de Inércia** | `inertia` ($I$) | **$0,00199$** | $\text{kg}\cdot\text{m}^2$ | $0,00186\text{ – }0,00212\text{ kg}\cdot\text{m}^2$ (casca esférica fina $\frac{2}{3}mR^2$, $\alpha = 0,667$) | `Derived` / `GameApproximation` |
| **Pressão Interna Nominal** | `pressure_nominal_kpa` ($P_0$) | **$31,0$** | $\text{kPa}$ | FIVB $29,4\text{ – }31,9\text{ kPa}$ ($0,300\text{ – }0,325\text{ kgf/cm}^2$); sandbox $15\text{ – }45\text{ kPa}$ | `CertificationStandard` |
| **Rigidez Linear Base** | `stiffness_linear` ($k_1$) | **$20\,000$** | $\text{N/m}$ | Termo linear de $F(x, P) = s_p(k_1 x + k_3 x^3)$ | `GameApproximation` |
| **Rigidez Cúbica (Endurecimento)** | `stiffness_cubic` ($k_3$) | **$3,0\times 10^7$** | $\text{N/m}^3$ | Calibrado para $F(15\text{ mm}, 31\text{ kPa}) = 401,25\text{ N}$ (alvo FIVB $387,5\text{ – }402,5\text{ N}$) | `GameApproximation` |
| **Rigidez Efetiva Moderada** | `effective_stiffness` ($k_{\text{eff}}$) | **$30\,000$** | $\text{N/m}$ | $k_{\text{sec}}(10\text{ mm}) = 23\text{ kN/m}$, $k_{\text{sec}}(15\text{ mm}) = 26,75\text{ kN/m}$, $k_{\text{tan}}(15\text{ mm}) = 40,25\text{ kN/m}$ | `GameApproximation` |
| **Deformação Típica de Jogo** | `typical_compression` ($x_{\text{typ}}$) | **$0,015$** ($15\text{ mm}$) | $\text{m}$ | $10\text{ – }20\text{ mm}$ em impactos moderados; até $40\text{ – }50\text{ mm}$ em extremos (Schneider 2019) | `GameApproximation` |
| **Amortecimento Efetivo** | `damping_curve` ($c(v_n)$) | **$13,5\text{ N}\cdot\text{s/m}$ @ $4,4\text{ m/s}$** | $\text{N}\cdot\text{s/m}$ | $10,0$ ($1\text{ m/s}$) $\to 13,5$ ($4,4\text{ m/s}$) $\to 17,0$ ($10\text{ m/s}$) $\to 22,0$ ($20\text{ m/s}$) $\to 25,0$ ($30\text{ m/s}$) | `Derived` / `GameApproximation` |
| **COR em Baixa Velocidade** | `cor_low` ($v_n \le 1\text{ m/s}$) | **$0,86\text{ (@ }0\text{ m/s}) / 0,84\text{ (@ }1\text{ m/s})$** | — | Extrapolação suave para toques leves | `GameApproximation` |
| **COR em Velocidade de Homologação** | `cor_mid` ($v_n = 4,43\text{ m/s}$) | **$0,79$** | — | **$0,775\text{ – }0,812$** derivado do rebote FIVB de $60\text{ – }66\text{ cm}$ em queda de $1,0\text{ m}$ | `Derived` (de `CertificationStandard`) |
| **COR em Alta Velocidade** | `cor_high` ($10\text{ – }40\text{ m/s}$) | **$0,74\text{ (@ }10) \to 0,68\text{ (@ }20) \to 0,64\text{ (@ }30) \to 0,61\text{ (@ }40)$** | — | Queda com velocidade demonstrada por Schneider et al. (2019) | `GameApproximation` |
| **Tempo de Contato Bola–Piso** | `contact_time_floor` ($t_{c,\text{floor}}$) | **$0,010$** ($10\text{ ms}$) | $\text{s}$ | $8,5\text{ – }11,0\text{ ms}$ derivado de $J_n \approx 2,15\text{ N}\cdot\text{s}$ e $F_{\max} \approx 395\text{ N}$ | `Derived` |
| **Tempo de Contato Mão–Bola (*Spike*)** | `contact_time_hand` ($t_{c,\text{hand}}$) | **$0,020$** ($20\text{ ms}$) | $\text{s}$ | **$16\text{ – }27\text{ ms}$** medido em *spike* real ($F_{\text{hand}} = 416 \pm 99\text{ N}$) | `MeasuredGenericBall` |
| **Atrito Mão Seca / Úmida** | $\mu_s / \mu_k$ (Mão) | **Seca: $0,60 / 0,45$ — Úmida: $0,40 / 0,30$** | — | Calibração de gameplay (sustentada qualitativamente por Nano Balloon Silica / FLISTATEC) | `GameApproximation` |
| **Atrito Piso Esportivo / Madeira / Concreto** | $\mu_s / \mu_k$ (Pisos) | **Piso Esp.: $0,45 / 0,30$ — Madeira: $0,35 / 0,25$ — Concreto: $0,55 / 0,40$** | — | Parâmetros tribológicos calibráveis por superfície | `GameApproximation` |
| **Resistência ao Rolamento** | `rolling_resistance` ($C_{rr}$) | **$0,020$** | — | $0,015$ (madeira) a $0,020\text{–}0,025$ (piso esportivo) e $0,030$ (concreto) | `GameApproximation` |
| **Arrasto Subcrítico** | `cd_subcritical` ($C_{D,\text{sub}}$) | **$0,50$** | — | $0,48\text{ – }0,52$ medido em túnel de vento ($v \le 10\text{ m/s}$) | `MeasuredExactModel` |
| **Velocidade da *Drag Crisis*** | `v_crisis` ($v_c$) | **$20,5$** (transição $17\text{ – }22\text{ m/s}$) | $\text{m/s}$ | Faixa medida $16,5\text{ – }23,3\text{ m/s}$ entre V200W, MVA200 e V5M5000 (Faces A e B) | `MeasuredExactModel` (síntese) |
| **Arrasto Mínimo Supercrítico** | `cd_minimum` ($C_{D,\min}$) | **$0,15$** (@ $21\text{ m/s}$) | — | Faixa medida $0,13\text{ – }0,17$ em Hong et al. (2020) | `MeasuredExactModel` |
| **Arrasto em Alta Velocidade** | `cd_high_speed` ($C_{D,\text{high}}$) | **$0,18\text{ (@ }30\text{ m/s}) \to 0,20\text{ (@ }35\text{ m/s})$** | — | Recuperação pós-crise entre $25\text{ e }35\text{ m/s}$ | `MeasuredExactModel` |
| **Parâmetros de Magnus** | $k_M, a_n, b_V$ | **$4,1\times 10^{-5} \cdot n^{0,8} \cdot V^{2,4}$** | $\text{N}$ | Validado em $n \in [3, 8]\text{ rps}$ e $V \in [15, 35]\text{ m/s}$ ($R^2 = 0,946$, Kao et al. 1994) | `MeasuredGenericBall` |
| **Tempo Característico de *Spin Decay*** | `spin_decay_time` ($\tau_{\text{spin}}$) | **$12,0$** | $\text{s}$ | Faixa recomendada $10\text{ – }15\text{ s}$ ($\omega(t) = \omega_0 e^{-t/\tau_{\text{spin}}}$) | `GameApproximation` |
| **Força RMS de *Float Serve* a $15\text{ m/s}$** | `float_force_rms_15` ($F_{\text{float,RMS}}$) | **$0,65$** | $\text{N}$ | Faixa medida $0,19\text{ – }0,92\text{ N}$ em Hong et al. (2020) | `MeasuredExactModel` (síntese) |
| **Janela de Spin do *Float Serve*** | $[S_{\text{full}}, S_{\text{zero}}]$ | **$[0,02,\; 0,08]$** | — | $100\%$ float para $S \le 0,02$, $\sim 50\%$ em $S = 0,05$, $0\%$ para $S \ge 0,08$ | `GameApproximation` |
| **Tempo de Correlação do Ruído *Float*** | `float_correlation_time` ($\tau_{\text{float}}$) | **$0,15$** | $\text{s}$ | Processo de Ornstein-Uhlenbeck ($0,10\text{ – }0,25\text{ s}$) para forças lateral e vertical | `GameApproximation` |
| **Modulação por Orientação dos Painéis** | `orientation_variation` | **$\pm 5\%$ no $C_D$ / $\pm 25\%$ em $v_c$ e Float** | — | Ou interpolação direta entre perfis Face A e Face B de cada modelo comercial | `MeasuredExactModel` / `GameApproximation` |

---

## 9.5. Implementação Completa no Motor de Física (Rust / Bevy ECS)

### A. Estruturas de Dados, LUTs Canônicas, Presets Comerciais (`V200W`, `MVA200`, `V5M5000`) e Funções Físicas

```rust
use bevy::prelude::*;

/// Perfil de anisotropia aerodinâmica de painel (Face A vs Face B) baseado em Hong et al. (2020)
#[derive(Clone, Copy, Debug)]
pub struct VolleyballAeroPreset {
    pub name: &'static str,
    pub v_crisis_a: f32,      // Velocidade crítica na Face A (m/s)
    pub v_crisis_b: f32,      // Velocidade crítica na Face B (m/s)
    pub cd_min_a: f32,        // Cd mínimo na Face A
    pub cd_min_b: f32,        // Cd mínimo na Face B
    pub float_rms_a: f32,     // Força RMS de float a 15 m/s na Face A (N)
    pub float_rms_b: f32,     // Força RMS de float a 15 m/s na Face B (N)
}

pub const PRESET_SYNTHESIS_INDOOR: VolleyballAeroPreset = VolleyballAeroPreset {
    name: "Canonical Indoor Volleyball",
    v_crisis_a: 20.5,
    v_crisis_b: 20.5,
    cd_min_a: 0.15,
    cd_min_b: 0.15,
    float_rms_a: 0.65,
    float_rms_b: 0.65,
};

pub const PRESET_MIKASA_V200W: VolleyballAeroPreset = VolleyballAeroPreset {
    name: "Mikasa V200W (18-Panel Double Dimple)",
    v_crisis_a: 21.8,
    v_crisis_b: 20.3,
    cd_min_a: 0.17,
    cd_min_b: 0.15,
    float_rms_a: 0.81,
    float_rms_b: 0.88,
};

pub const PRESET_MIKASA_MVA200: VolleyballAeroPreset = VolleyballAeroPreset {
    name: "Mikasa MVA200 (8-Panel Dimpled)",
    v_crisis_a: 20.3,
    v_crisis_b: 23.3,
    cd_min_a: 0.14,
    cd_min_b: 0.13,
    float_rms_a: 0.73,
    float_rms_b: 0.84,
};

pub const PRESET_MOLTEN_V5M5000: VolleyballAeroPreset = VolleyballAeroPreset {
    name: "Molten V5M5000 (18-Panel FLISTATEC Honeycomb)",
    v_crisis_a: 16.5,
    v_crisis_b: 21.0,
    cd_min_a: 0.16,
    cd_min_b: 0.14,
    float_rms_a: 0.19,
    float_rms_b: 0.80,
};

/// Curva canônica COR(v_n) a P_0 = 31.0 kPa: pares (v_n em m/s, COR base)
pub const VOLLEYBALL_COR_BY_SPEED_LUT: [(f32, f32); 7] = [
    (0.0,  0.86),
    (1.0,  0.84),
    (4.4,  0.79), // Âncora FIVB: queda de 1.0 m -> rebote 0.60-0.66 m (COR 0.775-0.812)
    (10.0, 0.74),
    (20.0, 0.68),
    (30.0, 0.64),
    (40.0, 0.61),
];

/// Curva canônica de amortecimento equivalente c(v_n) em N*s/m
pub const VOLLEYBALL_DAMPING_BY_SPEED_LUT: [(f32, f32); 5] = [
    (1.0,  10.0),
    (4.4,  13.5),
    (10.0, 17.0),
    (20.0, 22.0),
    (30.0, 25.0),
];

/// Curva canônica de Cd(v) sintética (m/s, Cd)
pub const VOLLEYBALL_CD_SYNTHESIS_LUT: [(f32, f32); 9] = [
    (0.0,  0.50),
    (10.0, 0.50),
    (15.0, 0.45),
    (18.0, 0.32),
    (20.0, 0.20),
    (21.0, 0.15),
    (25.0, 0.16),
    (30.0, 0.18),
    (35.0, 0.20),
];

/// Parâmetros físicos imutáveis do perfil `IndoorVolleyballPhysics`
#[derive(Clone, Debug)]
pub struct IndoorVolleyballPhysics {
    pub mass: f32,                       // 0.270 kg
    pub radius: f32,                     // 0.1050 m
    pub inertia: f32,                    // 0.00199 kg*m^2
    pub area: f32,                       // pi * R^2 = 0.034636 m^2
    pub pressure_nominal_kpa: f32,       // 31.0 kPa (faixa FIVB 29.4 - 31.9 kPa)
    pub pressure_min_fivb_kpa: f32,      // 29.4 kPa
    pub pressure_max_fivb_kpa: f32,      // 31.9 kPa
    pub stiffness_linear: f32,           // 20_000.0 N/m
    pub stiffness_cubic: f32,            // 30_000_000.0 N/m^3
    pub nominal_effective_stiffness: f32,// 30_000.0 N/m
    pub typical_compression: f32,        // 0.015 m (15 mm -> ~401 N)
    pub contact_time_floor: f32,         // 0.010 s (10 ms)
    pub contact_time_hand: f32,          // 0.020 s (20 ms, faixa 16-27 ms)
    pub rolling_resistance: f32,         // 0.020
    pub air_density_ref: f32,            // 1.20 kg/m^3
    pub magnus_coeff: f32,               // 4.1e-5
    pub magnus_spin_exp: f32,            // 0.8
    pub magnus_speed_exp: f32,           // 2.4
    pub magnus_scale: f32,               // 1.0
    pub spin_decay_time: f32,            // 12.0 s
    pub float_ref_speed: f32,            // 15.0 m/s
    pub float_spin_full: f32,            // 0.02
    pub float_spin_zero: f32,            // 0.08
    pub float_correlation_time: f32,     // 0.15 s
    pub aero_preset: VolleyballAeroPreset,
    pub use_model_specific_aero: bool,
}

impl Default for IndoorVolleyballPhysics {
    fn default() -> Self {
        let radius = 0.1050;
        Self {
            mass: 0.270,
            radius,
            inertia: 0.00199,
            area: std::f32::consts::PI * radius * radius,
            pressure_nominal_kpa: 31.0,
            pressure_min_fivb_kpa: 29.4,
            pressure_max_fivb_kpa: 31.9,
            stiffness_linear: 20_000.0,
            stiffness_cubic: 30_000_000.0,
            nominal_effective_stiffness: 30_000.0,
            typical_compression: 0.015,
            contact_time_floor: 0.010,
            contact_time_hand: 0.020,
            rolling_resistance: 0.020,
            air_density_ref: 1.20,
            magnus_coeff: 4.1e-5,
            magnus_spin_exp: 0.8,
            magnus_speed_exp: 2.4,
            magnus_scale: 1.0,
            spin_decay_time: 12.0,
            float_ref_speed: 15.0,
            float_spin_full: 0.02,
            float_spin_zero: 0.08,
            float_correlation_time: 0.15,
            aero_preset: PRESET_SYNTHESIS_INDOOR,
            use_model_specific_aero: false,
        }
    }
}

/// Estado dinâmico por instância de bola de vôlei indoor
#[derive(Clone, Debug)]
pub struct IndoorVolleyballState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub orientation: Quat,
    pub angular_velocity: Vec3,
    pub pressure_kpa: f32,               // Padrão: 31.0 kPa (sandbox: 15.0 a 45.0 kPa)
    pub grounded: bool,
    pub contact_normal: Vec3,
    pub float_noise_side: f32,           // Estado Ornstein-Uhlenbeck lateral
    pub float_noise_vertical: f32,       // Estado Ornstein-Uhlenbeck vertical
    pub visual_compression: f32,         // Compressão virtual p/ squash visual e áudio (m)
}

#[derive(Clone, Copy, Debug)]
pub struct VolleyballSurfaceMaterial {
    pub static_friction: f32,
    pub dynamic_friction: f32,
    pub rolling_resistance: f32,
    pub restitution_scale: f32,
}

#[inline]
pub fn smoothstep_f32(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn sample_lut(lut: &[(f32, f32)], x: f32) -> f32 {
    if x <= lut[0].0 {
        return lut[0].1;
    }
    for w in lut.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        if x <= x1 {
            let t = (x - x0) / (x1 - x0);
            return y0 + t * (y1 - y0);
        }
    }
    lut[lut.len() - 1].1
}

/// 1. Fator de orientação dos painéis q in [0, 1] entre Face A e Face B
#[inline]
pub fn panel_orientation_factor(orientation: Quat, v_rel_dir: Vec3) -> f32 {
    let local_aero_axis = Vec3::Z;
    let world_aero_axis = orientation * local_aero_axis;
    world_aero_axis.dot(v_rel_dir).abs().clamp(0.0, 1.0)
}

/// 2. Coeficiente de arrasto Cd(v, orientation) com Drag Crisis
pub fn get_volleyball_cd(
    speed: f32,
    orientation: Quat,
    v_rel_dir: Vec3,
    physics: &IndoorVolleyballPhysics,
) -> f32 {
    let q = panel_orientation_factor(orientation, v_rel_dir);
    if !physics.use_model_specific_aero {
        // Curva sintética analítica barata + pequena modulação de orientação (±5%)
        let cd_sub = 0.50;
        let cd_min = 0.15;
        let crisis = smoothstep_f32(17.0, 22.0, speed);
        let mut cd = cd_sub + (cd_min - cd_sub) * crisis;
        cd += 0.05 * smoothstep_f32(25.0, 35.0, speed);
        let orient_signed = 2.0 * q - 1.0; // [-1, 1]
        return cd * (1.0 + 0.05 * orient_signed);
    }

    // Perfil específico do modelo comercial (V200W, MVA200 ou V5M5000) interpolando Faces A e B
    let preset = &physics.aero_preset;
    let v_c = preset.v_crisis_a + (preset.v_crisis_b - preset.v_crisis_a) * q;
    let cd_min = preset.cd_min_a + (preset.cd_min_b - preset.cd_min_a) * q;
    let t_crisis = smoothstep_f32(v_c - 3.0, v_c + 2.0, speed);
    let mut cd = 0.50 + (cd_min - 0.50) * t_crisis;
    cd += 0.03 * smoothstep_f32(27.0, 35.0, speed);
    cd
}

/// 3. Força de Arrasto Aerodinâmico (F_D)
pub fn compute_volleyball_drag(
    ball: &IndoorVolleyballState,
    physics: &IndoorVolleyballPhysics,
    air_velocity: Vec3,
) -> Vec3 {
    let v_rel = ball.velocity - air_velocity;
    let speed = v_rel.length();
    if speed < 0.01 {
        return Vec3::ZERO;
    }
    let v_rel_dir = v_rel / speed;
    let cd = get_volleyball_cd(speed, ball.orientation, v_rel_dir, physics);
    let mag = 0.5 * physics.air_density_ref * physics.area * cd * speed * speed;
    -v_rel_dir * mag
}

/// 4. Força de Magnus (F_M = 4.1e-5 * n^0.8 * V^2.4, Kao et al. 1994)
pub fn compute_volleyball_magnus(
    ball: &IndoorVolleyballState,
    physics: &IndoorVolleyballPhysics,
    air_velocity: Vec3,
) -> Vec3 {
    let v_rel = ball.velocity - air_velocity;
    let speed = v_rel.length();
    let omega = ball.angular_velocity.length();
    if speed < 1.0 || omega < 0.1 {
        return Vec3::ZERO;
    }
    let cross_dir = ball.angular_velocity.cross(v_rel);
    if cross_dir.length_squared() < 1e-8 {
        return Vec3::ZERO;
    }
    let n_rps = omega / (2.0 * std::f32::consts::PI);
    let fm_mag = physics.magnus_coeff
        * n_rps.powf(physics.magnus_spin_exp)
        * speed.powf(physics.magnus_speed_exp)
        * physics.magnus_scale;
    cross_dir.normalize() * fm_mag
}

/// 5. Parâmetro adimensional de spin S = (omega * R) / V e fator de ativação do Float
#[inline]
pub fn spin_parameter(ball: &IndoorVolleyballState, physics: &IndoorVolleyballPhysics, v_rel_speed: f32) -> f32 {
    if v_rel_speed < 0.1 {
        return 0.0;
    }
    (ball.angular_velocity.length() * physics.radius) / v_rel_speed
}

#[inline]
pub fn float_spin_factor(s: f32, physics: &IndoorVolleyballPhysics) -> f32 {
    1.0 - smoothstep_f32(physics.float_spin_full, physics.float_spin_zero, s)
}

#[inline]
pub fn float_speed_window(speed: f32) -> f32 {
    if speed <= 5.0 || speed >= 35.0 {
        return 0.0;
    }
    if speed < 18.0 {
        smoothstep_f32(5.0, 18.0, speed)
    } else {
        1.0 - smoothstep_f32(18.0, 35.0, speed)
    }
}

/// Atualização de processo estocástico correlacionado (Ornstein-Uhlenbeck / relaxação exponencial)
#[inline]
pub fn update_float_ou_noise(current: f32, dt: f32, correlation_time: f32, gaussian_sample: f32) -> f32 {
    let alpha = 1.0 - (-dt / correlation_time).exp();
    current + (gaussian_sample - current) * alpha
}

/// 6. Força instável de Float Serve (baixa rotação + janela de drag crisis + orientação dos painéis)
pub fn compute_volleyball_float_force(
    ball: &mut IndoorVolleyballState,
    physics: &IndoorVolleyballPhysics,
    air_velocity: Vec3,
    gaussian_side: f32,
    gaussian_vert: f32,
    dt: f32,
) -> Vec3 {
    let v_rel = ball.velocity - air_velocity;
    let speed = v_rel.length();
    if speed < 5.0 {
        return Vec3::ZERO;
    }
    let s = spin_parameter(ball, physics, speed);
    let w_spin = float_spin_factor(s, physics);
    if w_spin <= 0.0 {
        return Vec3::ZERO;
    }

    ball.float_noise_side = update_float_ou_noise(
        ball.float_noise_side,
        dt,
        physics.float_correlation_time,
        gaussian_side,
    );
    ball.float_noise_vertical = update_float_ou_noise(
        ball.float_noise_vertical,
        dt,
        physics.float_correlation_time,
        gaussian_vert,
    );

    let v_rel_dir = v_rel / speed;
    let q = panel_orientation_factor(ball.orientation, v_rel_dir);
    let base_rms = if physics.use_model_specific_aero {
        physics.aero_preset.float_rms_a
            + (physics.aero_preset.float_rms_b - physics.aero_preset.float_rms_a) * q
    } else {
        let orient_signed = 2.0 * q - 1.0;
        physics.aero_preset.float_rms_a * (1.0 + 0.25 * orient_signed)
    };

    let amplitude = base_rms
        * (speed / physics.float_ref_speed).powi(2)
        * float_speed_window(speed)
        * w_spin;

    let mut side_dir = v_rel_dir.cross(Vec3::Y);
    if side_dir.length_squared() < 1e-6 {
        side_dir = Vec3::X;
    } else {
        side_dir = side_dir.normalize();
    }
    let up_dir = side_dir.cross(v_rel_dir).normalize();

    side_dir * (amplitude * ball.float_noise_side) + up_dir * (amplitude * ball.float_noise_vertical)
}

/// 7. Decaimento de spin no ar (tau = 12 s)
#[inline]
pub fn apply_volleyball_spin_decay(ball: &mut IndoorVolleyballState, physics: &IndoorVolleyballPhysics, dt: f32) {
    ball.angular_velocity *= (-dt / physics.spin_decay_time).exp();
}

/// 8. Rigidez não-linear F(x, P) = s_p * (k_1 * x + k_3 * x^3) e COR(v_n, P)
#[inline]
pub fn pressure_stiffness_scale(pressure_kpa: f32, nominal_kpa: f32) -> f32 {
    0.4 + 0.6 * (pressure_kpa / nominal_kpa)
}

#[inline]
pub fn volleyball_compression_force(compression_m: f32, pressure_kpa: f32, physics: &IndoorVolleyballPhysics) -> f32 {
    let sp = pressure_stiffness_scale(pressure_kpa, physics.pressure_nominal_kpa);
    sp * (physics.stiffness_linear * compression_m + physics.stiffness_cubic * compression_m.powi(3))
}

#[inline]
pub fn volleyball_restitution(normal_speed: f32, pressure_kpa: f32, physics: &IndoorVolleyballPhysics) -> f32 {
    let e_base = sample_lut(&VOLLEYBALL_COR_BY_SPEED_LUT, normal_speed.abs());
    let fp = (1.0 + 0.77 * (pressure_kpa / physics.pressure_nominal_kpa - 1.0)).clamp(0.70, 1.10);
    (e_base * fp).clamp(0.45, 0.90)
}

/// 9. Resolução completa de impacto normal e oblíquo (Coulomb Stick/Slip + Transferência de Spin)
pub fn resolve_volleyball_contact(
    ball: &mut IndoorVolleyballState,
    physics: &IndoorVolleyballPhysics,
    contact_point: Vec3,
    contact_normal: Vec3,
    object_velocity_at_point: Vec3,
    surface: &VolleyballSurfaceMaterial,
) {
    let r = contact_point - ball.position;
    let v_ball_point = ball.velocity + ball.angular_velocity.cross(r);
    let v_rel = v_ball_point - object_velocity_at_point;
    let v_n = v_rel.dot(contact_normal);

    if v_n >= 0.0 {
        return;
    }

    // 9a. Impulso normal com COR(v_n, P)
    let e = (volleyball_restitution(v_n, ball.pressure_kpa, physics) * surface.restitution_scale)
        .clamp(0.40, 0.90);
    let j_n = -physics.mass * (1.0 + e) * v_n;
    let normal_impulse = contact_normal * j_n;

    ball.velocity += normal_impulse / physics.mass;

    // 9b. Impulso tangencial de Coulomb (Stick vs Slip) e geração física de spin
    let v_t = v_rel - contact_normal * v_n;
    let v_t_speed = v_t.length();
    if v_t_speed > 1e-5 {
        let t_dir = v_t / v_t_speed;
        // Massa efetiva tangencial de esfera: 1 / (1/m + R^2/I)
        let inv_m_eff_t = (1.0 / physics.mass) + (physics.radius * physics.radius / physics.inertia);
        let j_t_stick = v_t_speed / inv_m_eff_t;

        let j_t_mag = if j_t_stick <= surface.static_friction * j_n {
            j_t_stick // Regime STICK (aderência completa)
        } else {
            surface.dynamic_friction * j_n // Regime SLIP (escorregamento dinâmico)
        };

        let tangent_impulse = -t_dir * j_t_mag;
        ball.velocity += tangent_impulse / physics.mass;
        ball.angular_velocity += r.cross(tangent_impulse) / physics.inertia;
    }

    // 9c. Estimativa de compressão virtual para squash visual, som e feedback
    let ke_normal = 0.5 * physics.mass * v_n * v_n;
    let sp = pressure_stiffness_scale(ball.pressure_kpa, physics.pressure_nominal_kpa);
    let k_eff = (physics.nominal_effective_stiffness * sp).max(5_000.0);
    ball.visual_compression = ((2.0 * ke_normal / k_eff).sqrt()).clamp(0.0, 0.045);
}
```

### B. Matriz de Superfícies e Contatos para Vôlei Indoor (`VolleyballSurfaceMaterial`)

| Superfície / Par de Contato | `static_friction` ($\mu_s$) | `dynamic_friction` ($\mu_k$) | `rolling_resistance` ($C_{rr}$) | `restitution_scale` | Duração Típica ($t_c$) | Comportamento Físico e Perceptual no Motor |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Piso Esportivo Indoor (*Taraflex / PU / PVC* — Padrão)** | **$0,45$** | **$0,30$** | **$0,020\text{ – }0,025$** | **$1,00$** | $\sim 10\text{ ms}$ | Quique oficial FIVB ($\text{COR} = 0,79$ a $4,43\text{ m/s}$), aderência equilibrada e desaceleração de rolamento $a_{\text{roll}} \approx 0,20\text{ – }0,25\text{ m/s}^2$ |
| **Madeira (*Hardwood Indoor Court*)** | **$0,35$** | **$0,25$** | **$0,015$** | **$1,00$** | $\sim 10\text{ ms}$ | Piso mais rápido e liso: bola escorrega ligeiramente mais em ângulos rasos e rola por mais tempo ($a_{\text{roll}} \approx 0,15\text{ m/s}^2$) |
| **Concreto / Cimento Áspero** | **$0,55$** | **$0,40$** | **$0,030$** | **$0,90$** | $\sim 9\text{ – }10\text{ ms}$ | Maior travamento tangencial (*stick* mais frequente), forte geração de *topspin* no quique e maior resistência ao rolamento ($a_{\text{roll}} \approx 0,29\text{ m/s}^2$) |
| **Parede Rígida Lisa** | **$0,25$** | **$0,18$** | — | **$0,95$** | $\sim 10\text{ ms}$ | Baixa conversão de spin em ricochetes oblíquos |
| **Mão / Braço Humano Seco (*Spike / Set / Forearm*)** | **$0,60$** | **$0,45$** | — | **$0,75$** | **$16\text{ – }27\text{ ms}$** ($20\text{ ms}$) | Alta tração tangencial para gerar $3\text{ a }8\text{ rps}$ de *topspin* no ataque ou amortecer no toque |
| **Mão / Braço Humano Úmido (Suor)** | **$0,40$** | **$0,30$** | — | **$0,75$** | **$16\text{ – }27\text{ ms}$** | Redução de $\sim 33\%$ no limite de Coulomb $|J_t| \le \mu J_n$, facilitando escapadas ("bola mascada") em golpes descentralizados |

### C. Requisitos de Timestep e Detecção Contínua de Colisão (CCD)
- Como o tempo de contato contra o piso rígido é de apenas **$t_c \approx 10\text{ ms}$** e um ataque/saque a $25\text{ m/s}$ percorre **$0,417\text{ m}$** (o dobro do diâmetro da bola de $0,21\text{ m}$!) em um único frame de $60\text{ Hz}$ ($16,67\text{ ms}$), o uso de **CCD (*Continuous Collision Detection* / *Sphere Cast*)** e sub-stepping ($120\text{ – }240\text{ Hz}$ mínimo, ou o passo padrão de $1000\text{ Hz}$ do `FixedUpdate` no motor Bevy ECS) é obrigatório para impedir *tunneling* através de pisos, bloqueios, redes e mecanismos.

---

## Parte III — Síntese Unificada do Motor em Código Rust (`BallProfile` + `BallState` + Catálogo das 11 Bolas Canônicas)

Abaixo está a síntese unificada em Rust que separa o que é **universal a todas as 11 bolas** (`mass`, `radius`, `area`, `inertia_factor`, `inertia`, curva `cor_vs_speed`, `typical_contact_time`, `static_friction_base`, `kinetic_friction_base`, `tangential_restitution`, `rolling_resistance_base`, `axial_spin_decay_ground`) daquilo que é **peculiar a cada família física** através de *enums* modulares sem ramificações ad-hoc por esporte (`PneumaticModel`, `DeformationModel`, `DragModel`, `MagnusModel`, `SpinDecayModel` e `LowSpinWakeModel`).

### 3.1. Arquitetura de Tipos Unificada (`BallProfile` e `BallState`)

```rust
use bevy::prelude::*;

/// As 11 categorias de bolas do motor
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BallCategory {
    Football,          // 1. Bola de Futebol de Campo (Tamanho 5)
    Futsal,            // 2. Bola de Futsal (Tamanho 4 Baixo Rebote)
    Basketball,        // 3. Bola de Basquete (Tamanho 7 FIBA/NBA)
    VolleyballIndoor,  // 4. Bola de Vôlei Indoor (Tamanho 5 FIVB)
    VolleyballBeach,   // 5. Bola de Vôlei de Praia (Tamanho 5 Beach FIVB)
    Tennis,            // 6. Bola de Tênis de Campo (ITF Type 2 Pressurizada)
    PingPong,          // 7. Bola de Tênis de Mesa / Ping-Pong (ITTF 40+ ABS)
    Golf,              // 8. Bola de Golfe (USGA/R&A Tour Multicamada)
    Baseball,          // 9. Bola de Beisebol (MLB/NCAA 108 Costuras)
    Softball,          // 10. Bola de Softbol (Fastpitch 12")
    Superball,         // 11. Super Ball / Bola-Pula (Elastômero Maciço Polibutadieno/Zectron)
}

/// 1. Modelo Pneumático (Bolas Infladas vs. Não-Pressurizadas / Maciças / Casca Rígida)
#[derive(Clone, Copy, Debug)]
pub enum PneumaticModel {
    /// Bolas maciças (Golfe, Beisebol, Softbol, Superball) ou casca em pressão ambiente (Ping-Pong)
    NonPressurized,

    /// Bolas pressurizadas onde a pressão manométrica (kPa) afeta COR e Rigidez
    Pressurized {
        nominal_kpa: f32,          // Pressão padrão de jogo (kPa manométrico)
        min_regulation_kpa: f32,   // Mínimo regulamentar (kPa)
        max_regulation_kpa: f32,   // Máximo regulamentar (kPa)
        min_sandbox_kpa: f32,      // Mínimo permitido no slider do sandbox (kPa)
        max_sandbox_kpa: f32,      // Máximo permitido no slider do sandbox (kPa)
        cor_pressure_coeff: f32,   // Sensibilidade do COR à pressão
        cor_pressure_is_multiplicative: bool, // true: e * (1 + c*(P/P0 - 1)); false: e + c*(P - P0)/P_scale
        cor_clamp_min: f32,
        cor_clamp_max: f32,
        leak_rate_per_sec: f32,    // Taxa de perda de pressão opcional (s^-1)
    },
}

/// 2. Modelo Estrutural de Deformação e Rigidez Efetiva F(delta, v_n, P)
#[derive(Clone, Copy, Debug)]
pub enum DeformationModel {
    /// Polinomial escalonado por pressão: F(x, P) = s_p(P) * (k1*x + k2*x^2 + k3*x^3)
    /// Usado em Futebol, Futsal, Basquete, Vôlei Indoor e Vôlei de Praia
    PneumaticPolynomial {
        k1_linear: f32,            // N/m
        k2_quadratic: f32,         // N/m^2
        k3_cubic: f32,             // N/m^3
        nominal_effective_k: f32,  // Rigidez secante de referência (N/m)
        sp_base: f32,              // Fator fixo da carcaça sem pressão: s_p = sp_base + (1 - sp_base)*(P/P0)^sp_exp
        sp_exponent: f32,          // Expoente de pressão (1.0 linear ou 0.65 potência no Futsal)
        damping_ratio_ref: f32,    // Razão de amortecimento equivalente (zeta)
    },

    /// Rigidez dependente da velocidade normal via Lookup Table k(|v_n|) (+ fluxo de momento opcional no Tênis)
    /// Usado em Tênis de Campo, Golfe, Beisebol e Softbol
    VelocityDependentLUT {
        stiffness_vs_speed: &'static [(f32, f32)], // (|v_n| m/s, k_eff N/m)
        damping_ratio_ref: f32,                    // zeta equivalente
        momentum_flux_coeff: f32,                  // > 0 apenas no Tênis (pico inicial nos primeiros 0.6 ms)
    },

    /// Lei de potência de elastômero maciço F(delta) = K * delta^p com trava progressiva (Hardening)
    /// Usado na Superball (p = 1.32, k_ref = 45_000 N/m em delta_ref = 4 mm)
    ElastomerPowerLaw {
        k_ref: f32,                // 45_000.0 N/m
        delta_ref: f32,            // 0.004 m (4 mm)
        exponent: f32,             // 1.32 (k(delta) = k_ref * (delta / delta_ref)^(exponent - 1))
        soft_limit_m: f32,         // 0.0060 m (6.0 mm: início do hardening)
        hard_limit_m: f32,         // 0.0075 m (7.5 mm: trava geométrica 0.35 * R)
        damping_ratio_ref: f32,    // 0.041
    },

    /// Casca fina polimérica com flambagem reversível (Reissner -> Snap-Through -> Pogorelov)
    /// Usado no Ping-Pong (ABS 40+)
    ThinShellBuckling {
        k_pre_buckling: f32,       // 16_500.0 N/m (regime esférico de Reissner)
        k_post_buckling: f32,      // 4_200.0 N/m (inversão de calota de Pogorelov)
        buckling_delta_m: f32,     // 0.00068 m (0.68 mm -> F_b ~ 11.2 N)
        plastic_dent_delta_m: f32, // 0.0035 m (3.5 mm -> limite de amassado permanente)
        damping_ratio_ref: f32,    // 0.036
    },
}

/// 3. Modelo de Coeficiente de Arrasto Aerodinâmico Cd(v_air, Re, S_p)
#[derive(Clone, Copy, Debug)]
pub enum DragModel {
    /// Lookup Table direta por velocidade relativa ao ar (m/s, Cd) + arrasto induzido por spin
    SpeedLUT {
        lut: &'static [(f32, f32)],
        spin_drag_slope: f32,      // Delta Cd = spin_drag_slope * S_p
    },

    /// Lookup Table por Número de Reynolds (Re, Cd) + arrasto induzido por spin
    /// Usado em Vôlei de Praia e Golfe
    ReynoldsLUT {
        lut: &'static [(f32, f32)],
        spin_drag_slope: f32,
    },
}

/// 4. Modelo de Sustentação Rotacional de Magnus (CL ou Força Direta)
#[derive(Clone, Copy, Debug)]
pub enum MagnusModel {
    /// Saturação exponencial: CL(S_p) = cl_max * (1 - exp(-alpha * S_p))
    /// Usado em Futebol e Basquete
    ExponentialSaturation {
        cl_max: f32,
        alpha: f32,
    },

    /// Saturação por tangente hiperbólica: CL(S_p) = cl_max * tanh(gain * S_p)
    /// Usado em Futsal e Vôlei de Praia
    TanhSaturation {
        cl_max: f32,
        gain: f32,
    },

    /// Linear com teto: CL(S_p) = clamp(slope * S_p, 0.0, cl_max)
    /// Usado em Tênis de Campo, Ping-Pong, Softbol e Superball
    LinearClamped {
        slope: f32,
        cl_max: f32,
    },

    /// Polinomial quadrático côncavo: CL(S_p) = a1*S_p - a2*S_p^2 até s_cap (teto cl_cap)
    /// Usado no Golfe (1.7*S_p - 2.4*S_p^2, teto 0.30 em S_p >= 0.30)
    ConcaveQuadratic {
        a1: f32,
        a2: f32,
        s_cap: f32,
        cl_cap: f32,
    },

    /// Racional de Cross/Nathan: CL(S_p) = min(S_p / (k1 + k2 * S_p), cl_max)
    /// Usado no Beisebol (S_p / (0.4 + 2.32 * S_p), teto 0.38)
    RationalCross {
        k1: f32,
        k2: f32,
        cl_max: f32,
    },

    /// Lei de potência empírica direta em Newtons: F_M = coeff * n_rps^spin_exp * V^speed_exp
    /// Usado no Vôlei Indoor (Kao et al. 1994: 4.1e-5 * n^0.8 * V^2.4)
    EmpiricalPowerLawForce {
        coeff: f32,
        spin_exp: f32,
        speed_exp: f32,
    },
}

/// 5. Modelo de Decaimento de Spin no Ar (Spin Decay)
#[derive(Clone, Copy, Debug)]
pub enum SpinDecayModel {
    /// Constante de tempo fixa: omega(t + dt) = omega(t) * exp(-dt / tau_sec)
    /// Usado em Basquete, Vôlei Indoor, Tênis, Golfe, Beisebol, Softbol e Superball
    ExponentialTimeConstant {
        tau_sec: f32,
    },

    /// Taxa proporcional à velocidade do ar: omega(t + dt) = omega(t) * exp(-k_v * v_air * dt)
    /// Usado no Futebol de Campo (k_v = 0.0015 m^-1) e Futsal
    VelocityProportional {
        k_v_per_meter: f32,
    },

    /// Constante de tempo dependente da velocidade: tau(v) = clamp(tau_0 - slope * v_air, tau_min, tau_max)
    /// Usado no Vôlei de Praia (tau = clamp(18.0 - 0.4 * v, 8.0, 18.0))
    SpeedDependentTau {
        tau_zero: f32,
        slope: f32,
        tau_min: f32,
        tau_max: f32,
    },

    /// Torque resistivo viscoso + quadrático no ar: d(omega)/dt = -(c1*omega + c2*|omega|*omega) / I
    /// Usado no Ping-Pong (casca ultraleve de 2.7 g onde rotações de 900 rad/s decaem de forma não-linear)
    QuadraticAerodynamicTorque {
        linear_damping_rate: f32,  // s^-1
        quad_damping_coeff: f32,   // adimensional
    },
}

/// 6. Modelo de Instabilidade de Baixo Giro (Float Serve / Knuckleball / Seam-Shifted Wake)
#[derive(Clone, Copy, Debug)]
pub enum LowSpinWakeModel {
    /// Sem instabilidade de baixo giro perceptível (Futsal, Ping-Pong, Golfe, Superball, Tênis padrão)
    None,

    /// Coeficiente adimensional C_K modulado por janela de spin S_p e banda de velocidade (Futebol e Basquete)
    BandpassCoefficient {
        ck_max: f32,
        s_full: f32,
        s_zero: f32,
        v_enter_start: f32,
        v_enter_full: f32,
        v_exit_start: f32,
        v_exit_zero: f32,
        noise_freq_hz: f32,
    },

    /// Processo Ornstein-Uhlenbeck de força RMS medida a 15 m/s (Vôlei Indoor)
    OrnsteinUhlenbeckForceRMS {
        ref_speed: f32,            // 15.0 m/s
        force_rms_at_ref: f32,     // 0.65 N
        s_full: f32,               // 0.02
        s_zero: f32,               // 0.08
        correlation_time_sec: f32, // 0.15 s
        panel_orientation_mod: f32,// 0.25 (±25%)
    },

    /// Gaussiana dupla em Número de Reynolds e Spin Ratio (Vôlei de Praia)
    GaussianReynoldsFloat {
        c_float_max: f32,          // 0.035
        re_center: f32,            // 180_000.0
        re_width: f32,             // 55_000.0
        spin_width: f32,           // 0.06
        noise_freq_hz: f32,        // 4.0 Hz
    },

    /// Assimetria determinística de costura (Knuckleball / Seam-Shifted Wake em Beisebol e Softbol)
    DeterministicSeamWake {
        seam_cd_amp: f32,          // ±0.03 no Softbol
        seam_side_cl_amp: f32,     // 0.12 no Beisebol (sin(4*phi)), 0.02 no Softbol
        spin_fade_omega: f32,      // ~31.4 rad/s (300 rpm) no Beisebol, 80.0 rad/s no Softbol
        lobe_multiplier: f32,      // 4.0 (4 lóbulos de costura no Beisebol) ou 2.0 (Softbol)
    },
}

/// ============================================================================
/// PERFIL FÍSICO UNIFICADO DE UMA BOLA CANÔNICA (`BallProfile`)
/// ============================================================================
#[derive(Clone, Copy, Debug)]
pub struct BallProfile {
    pub category: BallCategory,
    pub display_name: &'static str,

    // --- 1. Variáveis Comuns de Massa, Geometria e Inércia ---
    pub mass: f32,                       // Massa nominal (kg)
    pub radius: f32,                     // Raio externo nominal (m)
    pub area: f32,                       // Área de seção transversal pi * R^2 (m^2)
    pub inertia_factor: f32,             // Fator adimensional alpha = I / (m * R^2)
    pub inertia: f32,                    // Momento de inércia axial I (kg * m^2)

    // --- 2. Variáveis Comuns de Impacto Normal ---
    pub cor_vs_speed: &'static [(f32, f32)], // Curva base (|v_n| m/s, COR)
    pub sleep_velocity_threshold: f32,   // Corte para repouso vertical sem micro-quiques (m/s)
    pub typical_contact_time: f32,       // Tempo de contato de referência no piso rígido (s)
    pub max_visual_compression: f32,     // Deformação máxima visual / física (m)

    // --- 3. Variáveis Comuns de Impacto Oblíquo, Atrito e Rolamento ---
    pub static_friction_base: f32,       // Coeficiente estático de referência mu_s
    pub kinetic_friction_base: f32,      // Coeficiente cinético de referência mu_k
    pub tangential_restitution: f32,     // Restituição elástica tangencial e_x / e_t (0.0 a 0.76)
    pub rolling_resistance_base: f32,    // Coeficiente base de resistência ao rolamento C_rr
    pub axial_spin_decay_ground: f32,    // Decaimento de spin axial tipo pião no chão (s^-1)

    // --- 4. Módulos Polimórficos das Peculiaridades ---
    pub pneumatic: PneumaticModel,
    pub deformation: DeformationModel,
    pub drag: DragModel,
    pub magnus: MagnusModel,
    pub spin_decay_air: SpinDecayModel,
    pub low_spin_wake: LowSpinWakeModel,
}

/// ============================================================================
/// ESTADO DINÂMICO EM TEMPO DE EXECUÇÃO (`BallState` — Componente ECS por Bola)
/// ============================================================================
#[derive(Component, Clone, Debug)]
pub struct BallState {
    pub category: BallCategory,
    pub position: Vec3,                  // m
    pub velocity: Vec3,                  // m/s
    pub orientation: Quat,               // Orientação 3D (costuras / painéis / renderização)
    pub angular_velocity: Vec3,          // rad/s
    pub pressure_kpa: f32,               // Pressão manométrica atual (kPa; 0.0 se NonPressurized)
    pub temperature_celsius: f32,        // Temperatura atual da bola (°C; padrão 20.0 - 23.0 °C)
    pub wetness: f32,                    // Umidade superficial (0.0 seca a 1.0 encharcada)
    pub water_mass_kg: f32,              // Massa extra de água absorvida (kg)
    pub wear: f32,                       // Desgaste superficial / feltro (0.0 nova a 1.0 gasta)
    pub plastic_dent_m: f32,             // Amassado plástico acumulado (m, relevante no Ping-Pong)
    pub is_grounded: bool,
    pub is_sleeping: bool,
    pub contact_normal: Vec3,
    pub visual_compression_m: f32,       // Achatamento instantâneo para o shader (m)
    pub float_noise_side: f32,           // Estado contínuo do processo estocástico lateral
    pub float_noise_vertical: f32,       // Estado contínuo do processo estocástico vertical
}
```

---

### 3.2. Catálogo Canônico das 11 Bolas em Rust (`BALL_PROFILES`)

Cada constante abaixo consolida em **uma única bola representativa por categoria** todos os valores dos documentos `3. Síntese...`:

```rust
use std::f32::consts::PI;

// ============================================================================
// LUTs ESTÁTICAS DAS 11 BOLAS CANÔNICAS
// ============================================================================

// 1. Futebol de Campo (Tamanho 5)
pub const FOOTBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.85), (2.0, 0.84), (6.26, 0.83), (10.0, 0.80), (15.0, 0.76), (20.0, 0.72), (30.0, 0.68),
];
pub const FOOTBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.47), (8.0, 0.45), (10.0, 0.35), (12.0, 0.22), (14.5, 0.16), (20.0, 0.18), (30.0, 0.20), (40.0, 0.21),
];

// 2. Futsal (Tamanho 4 Baixo Rebote)
pub const FUTSAL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.60), (2.0, 0.60), (4.0, 0.58), (6.26, 0.55), (10.0, 0.52), (15.0, 0.49), (20.0, 0.47), (30.0, 0.45),
];
pub const FUTSAL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.47), (6.0, 0.47), (10.0, 0.38), (14.0, 0.25), (18.0, 0.20), (25.0, 0.21), (35.0, 0.22),
];

// 3. Basquete (Tamanho 7 FIBA/NBA)
pub const BASKETBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.84), (2.0, 0.82), (5.94, 0.78), (10.0, 0.73), (15.0, 0.68), (20.0, 0.64),
];
pub const BASKETBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (6.0, 0.48), (9.0, 0.34), (12.0, 0.21), (16.0, 0.18), (25.0, 0.20),
];

// 4. Vôlei Indoor (Tamanho 5 FIVB)
pub const VOLLEY_INDOOR_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.86), (1.0, 0.84), (4.43, 0.79), (10.0, 0.74), (20.0, 0.68), (30.0, 0.64), (40.0, 0.61),
];
pub const VOLLEY_INDOOR_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (10.0, 0.50), (15.0, 0.45), (18.0, 0.32), (20.0, 0.20), (21.0, 0.15), (25.0, 0.16), (30.0, 0.18), (35.0, 0.20),
];

// 5. Vôlei de Praia (Tamanho 5 Beach FIVB)
pub const VOLLEY_BEACH_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.80), (2.0, 0.78), (4.43, 0.755), (6.0, 0.74), (10.0, 0.71), (15.0, 0.68), (25.0, 0.67),
];
pub const VOLLEY_BEACH_CD_RE_LUT: &[(f32, f32)] = &[
    (100_000.0, 0.46), (130_000.0, 0.45), (150_000.0, 0.39), (170_000.0, 0.30),
    (200_000.0, 0.20), (250_000.0, 0.17), (350_000.0, 0.19), (400_000.0, 0.20),
];

// 6. Tênis de Campo (ITF Type 2 Pressurizada)
pub const TENNIS_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.81), (3.0, 0.79), (7.0, 0.75), (15.0, 0.66), (25.0, 0.57), (35.0, 0.52), (45.0, 0.49),
];
pub const TENNIS_STIFFNESS_LUT: &[(f32, f32)] = &[
    (0.0, 21_000.0), (5.0, 22_000.0), (15.0, 25_000.0), (30.0, 28_500.0), (45.0, 30_000.0),
];
pub const TENNIS_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.65), (10.0, 0.63), (20.0, 0.60), (30.0, 0.57), (45.0, 0.55), (65.0, 0.54),
];

// 7. Tênis de Mesa / Ping-Pong (ITTF 40+ ABS)
pub const PINGPONG_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.90), (2.45, 0.895), (5.0, 0.87), (10.0, 0.82), (13.0, 0.78), (20.0, 0.64), (25.0, 0.55),
];
pub const PINGPONG_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (2.0, 0.47), (5.0, 0.44), (10.0, 0.415), (20.0, 0.405), (35.0, 0.40),
];

// 8. Golfe (USGA/R&A Tour Multicamada)
pub const GOLF_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.89), (2.0, 0.88), (10.0, 0.85), (20.0, 0.82), (35.0, 0.795), (45.0, 0.775), (60.0, 0.74), (75.0, 0.71),
];
pub const GOLF_STIFFNESS_LUT: &[(f32, f32)] = &[
    (0.0, 1_200_000.0), (10.0, 1_350_000.0), (25.0, 1_650_000.0), (45.0, 2_000_000.0), (70.0, 2_300_000.0),
];
pub const GOLF_CD_RE_LUT: &[(f32, f32)] = &[
    (30_000.0, 0.50), (50_000.0, 0.48), (65_000.0, 0.34), (80_000.0, 0.22),
    (110_000.0, 0.215), (160_000.0, 0.23), (220_000.0, 0.24),
];

// 9. Beisebol (MLB/NCAA 108 Costuras)
pub const BASEBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.60), (5.0, 0.58), (15.0, 0.55), (26.8, 0.546), (40.0, 0.50), (50.0, 0.47), (65.0, 0.43), (80.0, 0.40),
];
pub const BASEBALL_STIFFNESS_LUT: &[(f32, f32)] = &[
    (0.0, 260_000.0), (5.0, 350_000.0), (15.0, 750_000.0), (26.8, 1_300_000.0), (45.0, 1_850_000.0), (60.0, 2_100_000.0),
];
pub const BASEBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (10.0, 0.48), (20.0, 0.40), (30.0, 0.35), (40.0, 0.335), (50.0, 0.33),
];

// 10. Softbol (Fastpitch 12")
pub const SOFTBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.53), (5.0, 0.53), (10.0, 0.52), (20.0, 0.50), (30.0, 0.46), (40.0, 0.42), (55.0, 0.38), (70.0, 0.36),
];
pub const SOFTBALL_STIFFNESS_LUT: &[(f32, f32)] = &[
    (5.0, 1_000_000.0), (15.0, 1_100_000.0), (21.0, 1_180_000.0), (30.0, 1_330_000.0), (40.0, 1_380_000.0),
];
pub const SOFTBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.42), (5.0, 0.42), (10.0, 0.41), (20.0, 0.38), (30.0, 0.34), (40.0, 0.35), (50.0, 0.36),
];

// 11. Super Ball / Bola-Pula (43 mm Zectron / Polibutadieno)
pub const SUPERBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.92), (1.0, 0.91), (3.8, 0.88), (6.0, 0.86), (10.0, 0.83), (15.0, 0.80), (25.0, 0.80),
];
pub const SUPERBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.47), (15.0, 0.47), (25.0, 0.44), (40.0, 0.38),
];

// ============================================================================
// DEFINIÇÃO DAS 11 BOLAS CANÔNICAS
// ============================================================================

/// 1. Bola de Futebol de Campo Canônica (Tamanho 5)
pub const CANONICAL_FOOTBALL: BallProfile = BallProfile {
    category: BallCategory::Football,
    display_name: "Futebol de Campo (Tam. 5)",
    mass: 0.432,
    radius: 0.1095,
    area: PI * 0.1095 * 0.1095,
    inertia_factor: 0.625,
    inertia: 0.00324,
    cor_vs_speed: FOOTBALL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0090,
    max_visual_compression: 0.045,
    static_friction_base: 0.55,
    kinetic_friction_base: 0.42,
    tangential_restitution: 0.15,
    rolling_resistance_base: 0.065, // Grama padrão (reduzido p/ 0.010 em concreto/madeira via SurfaceMaterial)
    axial_spin_decay_ground: 1.2,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 80.0,
        min_regulation_kpa: 60.0,
        max_regulation_kpa: 110.0,
        min_sandbox_kpa: 20.0,
        max_sandbox_kpa: 140.0,
        cor_pressure_coeff: 0.00078, // +0.078 por bar (100 kPa)
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.30,
        cor_clamp_max: 0.88,
        leak_rate_per_sec: 1.5e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 33_100.0,
        k2_quadratic: 250_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 33_100.0,
        sp_base: 0.438, // 14.5 / 33.1
        sp_exponent: 1.0,
        damping_ratio_ref: 0.059,
    },
    drag: DragModel::SpeedLUT {
        lut: FOOTBALL_CD_LUT,
        spin_drag_slope: 0.05,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.34,
        alpha: 4.0,
    },
    spin_decay_air: SpinDecayModel::VelocityProportional {
        k_v_per_meter: 0.0015,
    },
    low_spin_wake: LowSpinWakeModel::BandpassCoefficient {
        ck_max: 0.10,
        s_full: 0.03,
        s_zero: 0.10,
        v_enter_start: 12.0,
        v_enter_full: 17.0,
        v_exit_start: 30.0,
        v_exit_zero: 35.0,
        noise_freq_hz: 0.8,
    },
};

/// 2. Bola de Futsal Canônica (Tamanho 4 Baixo Rebote)
pub const CANONICAL_FUTSAL: BallProfile = BallProfile {
    category: BallCategory::Futsal,
    display_name: "Futsal (Tam. 4 Low-Bounce)",
    mass: 0.420,
    radius: 0.1003,
    area: PI * 0.1003 * 0.1003,
    inertia_factor: 0.631,
    inertia: 0.00267,
    cor_vs_speed: FUTSAL_COR_LUT,
    sleep_velocity_threshold: 0.18,
    typical_contact_time: 0.0105,
    max_visual_compression: 0.052,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.05,
    rolling_resistance_base: 0.035,
    axial_spin_decay_ground: 1.5,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 70.0,
        min_regulation_kpa: 60.0,
        max_regulation_kpa: 90.0,
        min_sandbox_kpa: 30.0,
        max_sandbox_kpa: 110.0,
        cor_pressure_coeff: 0.00286, // +0.20 * (P/70 - 1)
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.35,
        cor_clamp_max: 0.65,
        leak_rate_per_sec: 1.5e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 22_000.0,
        k2_quadratic: 180_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 22_000.0,
        sp_base: 0.0,
        sp_exponent: 0.65,
        damping_ratio_ref: 0.19,
    },
    drag: DragModel::SpeedLUT {
        lut: FUTSAL_CD_LUT,
        spin_drag_slope: 0.03,
    },
    magnus: MagnusModel::TanhSaturation {
        cl_max: 0.28,
        gain: 4.0,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.5, // lambda = 0.08 s^-1
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 3. Bola de Basquete Canônica (Tamanho 7 FIBA/NBA)
pub const CANONICAL_BASKETBALL: BallProfile = BallProfile {
    category: BallCategory::Basketball,
    display_name: "Basquete (Tam. 7 Oficial)",
    mass: 0.600,
    radius: 0.1205,
    area: PI * 0.1205 * 0.1205,
    inertia_factor: 0.633,
    inertia: 0.00551,
    cor_vs_speed: BASKETBALL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0110,
    max_visual_compression: 0.040,
    static_friction_base: 0.72,
    kinetic_friction_base: 0.55,
    tangential_restitution: 0.35,
    rolling_resistance_base: 0.012,
    axial_spin_decay_ground: 1.4,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 55.0,
        min_regulation_kpa: 51.7,
        max_regulation_kpa: 58.6,
        min_sandbox_kpa: 15.0,
        max_sandbox_kpa: 95.0,
        cor_pressure_coeff: 0.0022,
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.40,
        cor_clamp_max: 0.88,
        leak_rate_per_sec: 1.0e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 28_000.0,
        k2_quadratic: 450_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 45_000.0,
        sp_base: 0.35,
        sp_exponent: 1.0,
        damping_ratio_ref: 0.079,
    },
    drag: DragModel::SpeedLUT {
        lut: BASKETBALL_CD_LUT,
        spin_drag_slope: 0.04,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.22,
        alpha: 3.5,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 11.0,
    },
    low_spin_wake: LowSpinWakeModel::BandpassCoefficient {
        ck_max: 0.04,
        s_full: 0.03,
        s_zero: 0.09,
        v_enter_start: 8.0,
        v_enter_full: 11.0,
        v_exit_start: 16.0,
        v_exit_zero: 20.0,
        noise_freq_hz: 1.2,
    },
};

/// 4. Bola de Vôlei Indoor Canônica (Tamanho 5 FIVB)
pub const CANONICAL_VOLLEYBALL_INDOOR: BallProfile = BallProfile {
    category: BallCategory::VolleyballIndoor,
    display_name: "Vôlei Indoor (Tam. 5 FIVB)",
    mass: 0.270,
    radius: 0.1050,
    area: PI * 0.1050 * 0.1050,
    inertia_factor: 0.6667,
    inertia: 0.00199,
    cor_vs_speed: VOLLEY_INDOOR_COR_LUT,
    sleep_velocity_threshold: 0.14,
    typical_contact_time: 0.0100,
    max_visual_compression: 0.045,
    static_friction_base: 0.45,
    kinetic_friction_base: 0.30,
    tangential_restitution: 0.10,
    rolling_resistance_base: 0.020,
    axial_spin_decay_ground: 1.1,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 31.0,
        min_regulation_kpa: 29.4,
        max_regulation_kpa: 31.9,
        min_sandbox_kpa: 15.0,
        max_sandbox_kpa: 45.0,
        cor_pressure_coeff: 0.77, // Multiplicativo: e * (1 + 0.77 * (P/31 - 1))
        cor_pressure_is_multiplicative: true,
        cor_clamp_min: 0.45,
        cor_clamp_max: 0.90,
        leak_rate_per_sec: 4.06e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 20_000.0,
        k2_quadratic: 0.0,
        k3_cubic: 30_000_000.0,
        nominal_effective_k: 30_000.0,
        sp_base: 0.40, // s_p = 0.40 + 0.60 * (P / 31.0)
        sp_exponent: 1.0,
        damping_ratio_ref: 0.075,
    },
    drag: DragModel::SpeedLUT {
        lut: VOLLEY_INDOOR_CD_LUT,
        spin_drag_slope: 0.02,
    },
    magnus: MagnusModel::EmpiricalPowerLawForce {
        coeff: 4.1e-5,
        spin_exp: 0.8,
        speed_exp: 2.4,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.0,
    },
    low_spin_wake: LowSpinWakeModel::OrnsteinUhlenbeckForceRMS {
        ref_speed: 15.0,
        force_rms_at_ref: 0.65,
        s_full: 0.02,
        s_zero: 0.08,
        correlation_time_sec: 0.15,
        panel_orientation_mod: 0.25,
    },
};

/// 5. Bola de Vôlei de Praia Canônica (Tamanho 5 Beach FIVB)
pub const CANONICAL_VOLLEYBALL_BEACH: BallProfile = BallProfile {
    category: BallCategory::VolleyballBeach,
    display_name: "Vôlei de Praia (Tam. 5 Beach FIVB)",
    mass: 0.270,
    radius: 0.10663,
    area: PI * 0.10663 * 0.10663,
    inertia_factor: 0.6667,
    inertia: 0.00205,
    cor_vs_speed: VOLLEY_BEACH_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0110,
    max_visual_compression: 0.050,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.08,
    rolling_resistance_base: 0.100, // Referência em areia firme (reduz em piso rígido via SurfaceMaterial)
    axial_spin_decay_ground: 2.2,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 20.0,
        min_regulation_kpa: 17.1,
        max_regulation_kpa: 22.1,
        min_sandbox_kpa: 10.0,
        max_sandbox_kpa: 35.0,
        cor_pressure_coeff: 0.005, // Aditivo: e_0(v) + 0.005 * (P_kPa - 20.0)
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.65,
        cor_clamp_max: 0.81,
        leak_rate_per_sec: 4.0e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 16_000.0,
        k2_quadratic: 400_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 22_000.0,
        sp_base: 0.3636, // 8000 / 22000; s_p = (8000 + 14000*(P/20)) / 22000
        sp_exponent: 1.0,
        damping_ratio_ref: 0.090,
    },
    drag: DragModel::ReynoldsLUT {
        lut: VOLLEY_BEACH_CD_RE_LUT,
        spin_drag_slope: 0.02,
    },
    magnus: MagnusModel::TanhSaturation {
        cl_max: 0.22,
        gain: 3.5,
    },
    spin_decay_air: SpinDecayModel::SpeedDependentTau {
        tau_zero: 18.0,
        slope: 0.4,
        tau_min: 8.0,
        tau_max: 18.0,
    },
    low_spin_wake: LowSpinWakeModel::GaussianReynoldsFloat {
        c_float_max: 0.035,
        re_center: 180_000.0,
        re_width: 55_000.0,
        spin_width: 0.06,
        noise_freq_hz: 4.0,
    },
};

/// 6. Bola de Tênis de Campo Canônica (ITF Type 2 Pressurizada)
pub const CANONICAL_TENNIS: BallProfile = BallProfile {
    category: BallCategory::Tennis,
    display_name: "Tênis de Campo (ITF Type 2)",
    mass: 0.0577,
    radius: 0.0335,
    area: PI * 0.0335 * 0.0335,
    inertia_factor: 0.550,
    inertia: 3.56e-5,
    cor_vs_speed: TENNIS_COR_LUT,
    sleep_velocity_threshold: 0.12,
    typical_contact_time: 0.0045,
    max_visual_compression: 0.018,
    static_friction_base: 0.62,
    kinetic_friction_base: 0.46,
    tangential_restitution: 0.22,
    rolling_resistance_base: 0.025,
    axial_spin_decay_ground: 1.8,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 90.0,
        min_regulation_kpa: 80.0,
        max_regulation_kpa: 105.0,
        min_sandbox_kpa: 0.0, // 0 kPa representa bola pressureless / despressurizada
        max_sandbox_kpa: 130.0,
        cor_pressure_coeff: 0.0008,
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.42,
        cor_clamp_max: 0.83,
        leak_rate_per_sec: 2.0e-7,
    },
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: TENNIS_STIFFNESS_LUT,
        damping_ratio_ref: 0.11,
        momentum_flux_coeff: 1.0,
    },
    drag: DragModel::SpeedLUT {
        lut: TENNIS_CD_LUT,
        spin_drag_slope: 0.15,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.55,
        cl_max: 0.32,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 15.0,
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 7. Bola de Tênis de Mesa / Ping-Pong Canônica (ITTF 40+ ABS)
pub const CANONICAL_PINGPONG: BallProfile = BallProfile {
    category: BallCategory::PingPong,
    display_name: "Tênis de Mesa / Ping-Pong (ITTF 40+ ABS)",
    mass: 0.00270,
    radius: 0.01998,
    area: PI * 0.01998 * 0.01998,
    inertia_factor: 0.653,
    inertia: 7.03e-7,
    cor_vs_speed: PINGPONG_COR_LUT,
    sleep_velocity_threshold: 0.08,
    typical_contact_time: 0.00067, // 0.67 ms!
    max_visual_compression: 0.0035,
    static_friction_base: 0.32,    // Par ABS <-> Mesa MDF pintada ITTF (sobe p/ 0.85 contra borracha de raquete)
    kinetic_friction_base: 0.22,
    tangential_restitution: 0.12,
    rolling_resistance_base: 0.006,
    axial_spin_decay_ground: 0.9,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::ThinShellBuckling {
        k_pre_buckling: 16_500.0,
        k_post_buckling: 4_200.0,
        buckling_delta_m: 0.00068,
        plastic_dent_delta_m: 0.0035,
        damping_ratio_ref: 0.036,
    },
    drag: DragModel::SpeedLUT {
        lut: PINGPONG_CD_LUT,
        spin_drag_slope: 0.08,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.62,
        cl_max: 0.55,
    },
    spin_decay_air: SpinDecayModel::QuadraticAerodynamicTorque {
        linear_damping_rate: 0.06,
        quad_damping_coeff: 0.00025,
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 8. Bola de Golfe Canônica (USGA/R&A Tour Multicamada)
pub const CANONICAL_GOLF: BallProfile = BallProfile {
    category: BallCategory::Golf,
    display_name: "Golfe (USGA/R&A Tour 336 Dimples)",
    mass: 0.0456,
    radius: 0.02135,
    area: PI * 0.02135 * 0.02135,
    inertia_factor: 0.390,
    inertia: 8.11e-6,
    cor_vs_speed: GOLF_COR_LUT,
    sleep_velocity_threshold: 0.10,
    typical_contact_time: 0.00050, // 0.50 ms!
    max_visual_compression: 0.0045,
    static_friction_base: 0.45,
    kinetic_friction_base: 0.32,
    tangential_restitution: 0.18,
    rolling_resistance_base: 0.080, // Putting green / fairway (reduz p/ 0.012 em concreto/madeira)
    axial_spin_decay_ground: 1.5,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: GOLF_STIFFNESS_LUT,
        damping_ratio_ref: 0.072,
        momentum_flux_coeff: 0.0,
    },
    drag: DragModel::ReynoldsLUT {
        lut: GOLF_CD_RE_LUT,
        spin_drag_slope: 0.20, // Forte arrasto induzido por giro (+0.20 * S_p)
    },
    magnus: MagnusModel::ConcaveQuadratic {
        a1: 1.70,
        a2: 2.40,
        s_cap: 0.30,
        cl_cap: 0.30,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 25.0, // lambda = 0.04 s^-1 (~20% de perda em 5.5 s de voo)
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 9. Bola de Beisebol Canônica (MLB/NCAA 108 Costuras)
pub const CANONICAL_BASEBALL: BallProfile = BallProfile {
    category: BallCategory::Baseball,
    display_name: "Beisebol (Oficial 108 Costuras)",
    mass: 0.145,
    radius: 0.0368,
    area: PI * 0.0368 * 0.0368,
    inertia_factor: 0.413,
    inertia: 8.10e-5,
    cor_vs_speed: BASEBALL_COR_LUT,
    sleep_velocity_threshold: 0.12,
    typical_contact_time: 0.0013, // 1.3 ms!
    max_visual_compression: 0.0090,
    static_friction_base: 0.52,
    kinetic_friction_base: 0.38,
    tangential_restitution: 0.10,
    rolling_resistance_base: 0.025,
    axial_spin_decay_ground: 1.4,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: BASEBALL_STIFFNESS_LUT,
        damping_ratio_ref: 0.188,
        momentum_flux_coeff: 0.0,
    },
    drag: DragModel::SpeedLUT {
        lut: BASEBALL_CD_LUT,
        spin_drag_slope: 0.06,
    },
    magnus: MagnusModel::RationalCross {
        k1: 0.40,
        k2: 2.32,
        cl_max: 0.38,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 20.0, // lambda = 0.05 s^-1
    },
    low_spin_wake: LowSpinWakeModel::DeterministicSeamWake {
        seam_cd_amp: 0.025,
        seam_side_cl_amp: 0.12,
        spin_fade_omega: 31.4, // ~300 RPM
        lobe_multiplier: 4.0,
    },
};

/// 10. Bola de Softbol Canônica (Fastpitch 12")
pub const CANONICAL_SOFTBALL: BallProfile = BallProfile {
    category: BallCategory::Softball,
    display_name: "Softbol (Fastpitch 12\")",
    mass: 0.195,
    radius: 0.0487,
    area: PI * 0.0487 * 0.0487,
    inertia_factor: 0.443,
    inertia: 2.05e-4,
    cor_vs_speed: SOFTBALL_COR_LUT,
    sleep_velocity_threshold: 0.14,
    typical_contact_time: 0.0014, // 1.4 ms!
    max_visual_compression: 0.020,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.36,
    tangential_restitution: 0.08,
    rolling_resistance_base: 0.020,
    axial_spin_decay_ground: 1.5,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: SOFTBALL_STIFFNESS_LUT,
        damping_ratio_ref: 0.24,
        momentum_flux_coeff: 0.0,
    },
    drag: DragModel::SpeedLUT {
        lut: SOFTBALL_CD_LUT,
        spin_drag_slope: 0.04,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.55,
        cl_max: 0.35,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.5, // lambda = 0.08 s^-1
    },
    low_spin_wake: LowSpinWakeModel::DeterministicSeamWake {
        seam_cd_amp: 0.03,
        seam_side_cl_amp: 0.02,
        spin_fade_omega: 80.0,
        lobe_multiplier: 2.0,
    },
};

/// 11. Super Ball / Bola-Pula Canônica (43 mm Zectron / Polibutadieno Maciça)
pub const CANONICAL_SUPERBALL: BallProfile = BallProfile {
    category: BallCategory::Superball,
    display_name: "Super Ball (Bola-Pula 43 mm Zectron)",
    mass: 0.046,
    radius: 0.0215,
    area: PI * 0.0215 * 0.0215,
    inertia_factor: 0.400,
    inertia: 8.51e-6,
    cor_vs_speed: SUPERBALL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0025, // 2.5 ms!
    max_visual_compression: 0.0075,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.60, // Elasticidade tangencial altíssima (Overspin e reversão de giro!)
    rolling_resistance_base: 0.006,
    axial_spin_decay_ground: 0.8,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::ElastomerPowerLaw {
        k_ref: 45_000.0,
        delta_ref: 0.0040,
        exponent: 1.32,
        soft_limit_m: 0.0060,
        hard_limit_m: 0.0075,
        damping_ratio_ref: 0.041,
    },
    drag: DragModel::SpeedLUT {
        lut: SUPERBALL_CD_LUT,
        spin_drag_slope: 0.02,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.40,
        cl_max: 0.25,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 33.3, // lambda = 0.03 s^-1
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// Array global com todas as 11 bolas canônicas indexável ou iterável no motor
pub const ALL_CANONICAL_BALLS: [BallProfile; 11] = [
    CANONICAL_FOOTBALL,
    CANONICAL_FUTSAL,
    CANONICAL_BASKETBALL,
    CANONICAL_VOLLEYBALL_INDOOR,
    CANONICAL_VOLLEYBALL_BEACH,
    CANONICAL_TENNIS,
    CANONICAL_PINGPONG,
    CANONICAL_GOLF,
    CANONICAL_BASEBALL,
    CANONICAL_SOFTBALL,
    CANONICAL_SUPERBALL,
];
```

---

# Parte IV — Motor de Física Unificado (`BallPhysicsEngine`): Arquitetura Bevy ECS, Solvers, Otimizações e Shaders em Rust

Integrando as diretrizes dos quatro documentos arquiteturais da raiz do projeto (`docs/otimizacao_calculos.md`, `docs/otimizacao_texturas.md`, `docs/mecanicas_impacto_e_ambiente.md` e `docs/guia_referencias_algoritmos.md`) com as **11 bolas canônicas** definidas na Parte III, abaixo está o **código Rust completo e unificado do Motor de Física**.

## 1. Síntese das Diretrizes de Otimização e Arquitetura Incorporadas

1. **Precisão Dupla (`f64` / `DVec3` / `DQuat`) na Física vs. Precisão Simples (`f32` / `Vec3` / `Quat`) na GPU (`docs/otimizacao_calculos.md`):**
   - Sub-passos de alta frequência ($\Delta t \sim 30\,\mu\text{s}$ a $1\text{ ms}$) acumulam erro numérico severo em `f32`. Toda a cinemática interna (`BallKinematics`) roda em `f64` (`DVec3`, `DQuat`).
   - A física roda exclusivamente no schedule `FixedUpdate` do Bevy, guardando `prev_pos` e `prev_rot`. No schedule visual `Update`, o `Transform` (`f32`) é interpolado suavemente via `time_fixed.overstep_fraction()`, eliminando *micro-stuttering* em monitores de $60\text{ Hz}$, $144\text{ Hz}$ ou $240\text{ Hz}$.
2. **Separação *Hot vs. Cold Components* e Zero Alocação no *Hot Loop* (`docs/otimizacao_calculos.md`):**
   - **Hot Component (`BallKinematics`):** Posição, velocidade linear, orientação, velocidade angular e histórico do passo anterior ($112\text{ bytes}$ alinhados para a *cache line* L1/L2 da CPU, permitindo `par_iter_mut()` massivo em voo livre).
   - **Cold Component (`BallProfileHandle` + `BallCondition`):** Referência estática ao `BallProfile` canônico e variáveis de estado lento (pressão interna, temperatura, umidade, amassado plástico e gerador OU de esteira).
   - **Buffers Reutilizáveis (`PhysicsWorkspace`):** `Vec`s pré-alocados no `Resource` com `.clear()` a cada frame (zero chamadas ao alocador do SO durante o jogo).
3. **CCD Analítico (*Time of Impact* Exato $t^*$) + *Spatial Hash Grid* $O(1)$ (`docs/otimizacao_calculos.md`):**
   - Bolas em voo livre integram em passo macro ($\Delta t_{\text{base}} = 1\text{ ms}$).
   - Antes de mover a bola, o solver calcula analiticamente o instante exato de impacto $t^* \in [0, \Delta t]$ contra os planos da sala ($3 \times 3 \times 3\text{ m}$) e contra outras bolas na vizinhança de $3 \times 3 \times 3$ células do *Spatial Hash Grid* (tamanho de célula $0,25\text{ m} \ge D_{\max}$ da bola de basquete).
   - Se uma colisão ocorre em $t^*$, a bola avança exatamente até $t^*$, resolve o impulso normal/tangencial/excêntrico e integra o tempo restante $\Delta t - t^*$ sem jamais atravessar paredes ou pisos (*zero tunneling*, mesmo para Golfe a $90\text{ m/s}$ ou Ping-Pong a $35\text{ m/s}$).
4. **Deformação Visual via *Vertex Shader* e Texturas Procedurais Sem Costura UV (`docs/otimizacao_texturas.md`):**
   - A malha 3D na CPU **nunca é mutada**. O solver físico calcula a compressão máxima $\delta$ (via `DeformationModel`) e exporta até **4 planos de contato simultâneos** `[Vec4; 4]` por bola no formato `(nx, ny, nz, h = R - delta)` para o *Vertex Shader* (`BallGpuDeformation`), mantendo *instancing* de 100% das bolas com uma única *Icosphere* compartilhada.
   - No *Fragment Shader*, os gomos/costuras/dimples são avaliados a partir do vetor unitário no espaço do objeto (`let p = normalize(in.local_position)`), garantindo que a rotação física (`Transform.rotation`) gire visualmente os gomos da bola com **zero distorção polar de UV**.
5. **Biomecânica de Chute/Golpe Articulado e Torque Excêntrico $\vec{b} \times \vec{F}_n$ (`docs/mecanicas_impacto_e_ambiente.md`):**
   - O solver de impacto unifica colisões com superfícies estáticas, colisões bola-bola e golpes de membros articulados (`ArticulatedStriker`: peito do pé, bico, calcanhar, canela, coxa, mão/raquete/taco).
   - Implementa a **massa efetiva reduzida** $m_{\text{eff}} = \frac{M_{\text{striker}} m_{\text{bola}}}{M_{\text{striker}} + m_{\text{bola}}}$, a modulação do COR pela **rigidez do tornozelo** ($k_{\text{ankle}} \in [0, 1]$) e o **braço de alavanca excêntrico** $\vec{b} = \vec{p}_{\text{contato}} - \vec{c}_{\text{bola}}$, gerando tanto o torque tangencial de "escovada" ($\vec{b} \times \vec{J}_t$) quanto o torque normal de batida fora de centro ($\vec{b} \times \vec{J}_n$, essencial para *trivelas* e batidas *off-center*).

---

## 2. Código Rust Completo do Motor de Física Unificado (`engine_solver.rs`)

```rust
use std::f64::consts::PI;
// Em um projeto Bevy real:
// use bevy::prelude::*;
// use bevy::math::{DVec3, DQuat, Vec3, Quat, Vec4};

// ============================================================================
// 1. TIPOS MATEMÁTICOS DE DUPLA PRECISÃO (FÍSICA: f64) E SIMPLES (GPU: f32)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DVec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl DVec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    #[inline]
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }
    #[inline]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }
    #[inline]
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }
    #[inline]
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }
    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        let len = self.length();
        if len > 1e-12 {
            self * (1.0 / len)
        } else {
            Self::ZERO
        }
    }
    #[inline]
    pub fn lerp(self, rhs: Self, s: f64) -> Self {
        self + (rhs - self) * s
    }
}

impl std::ops::Add for DVec3 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}
impl std::ops::AddAssign for DVec3 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}
impl std::ops::Sub for DVec3 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}
impl std::ops::SubAssign for DVec3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}
impl std::ops::Mul<f64> for DVec3 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f64) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}
impl std::ops::Neg for DVec3 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DQuat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Default for DQuat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl DQuat {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    #[inline]
    pub fn from_axis_angle(axis: DVec3, angle: f64) -> Self {
        let half = angle * 0.5;
        let (s, c) = half.sin_cos();
        let a = axis.normalize_or_zero();
        Self { x: a.x * s, y: a.y * s, z: a.z * s, w: c }
    }

    #[inline]
    pub fn mul_quat(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let mag = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if mag > 1e-12 {
            Self {
                x: self.x / mag,
                y: self.y / mag,
                z: self.z / mag,
                w: self.w / mag,
            }
        } else {
            Self::IDENTITY
        }
    }

    /// Rotaciona um vetor 3D pelo quatérnion unitário: q * v * q^-1
    #[inline]
    pub fn mul_vec3(self, v: DVec3) -> DVec3 {
        let u = DVec3::new(self.x, self.y, self.z);
        let s = self.w;
        u * (2.0 * u.dot(v)) + v * (s * s - u.dot(u)) + u.cross(v) * (2.0 * s)
    }

    /// Integra velocidade angular 3D no passo dt
    #[inline]
    pub fn integrate_angular_velocity(self, omega: DVec3, dt: f64) -> Self {
        let w_mag = omega.length();
        if w_mag < 1e-12 {
            return self;
        }
        let dq = Self::from_axis_angle(omega * (1.0 / w_mag), w_mag * dt);
        dq.mul_quat(self).normalize()
    }
}

// ============================================================================
// 2. COMPONENTES BEVY ECS: SEPARAÇÃO HOT vs. COLD + BUFFER GPU DE DEFORMAÇÃO
// ============================================================================

/// HOT COMPONENT (f64): Acessado a cada sub-passo da física.
/// Alinhado e enxuto para caber na cache L1/L2 durante `par_iter_mut()`.
#[derive(Debug, Clone, Copy)]
pub struct BallKinematics {
    pub pos: DVec3,
    pub vel: DVec3,
    pub rot: DQuat,
    pub omega: DVec3,
    /// Estado no início do FixedUpdate para interpolação visual suave no Update
    pub prev_pos: DVec3,
    pub prev_rot: DQuat,
    /// Eixo de simetria/costura principal no espaço local da bola (padrão: Y)
    pub local_seam_axis: DVec3,
    pub is_sleeping: bool,
    pub is_grounded: bool,
    pub ground_normal: DVec3,
}

impl BallKinematics {
    pub fn new(pos: DVec3, vel: DVec3, omega: DVec3) -> Self {
        Self {
            pos,
            vel,
            rot: DQuat::IDENTITY,
            omega,
            prev_pos: pos,
            prev_rot: DQuat::IDENTITY,
            local_seam_axis: DVec3::Y,
            is_sleeping: false,
            is_grounded: false,
            ground_normal: DVec3::Y,
        }
    }

    #[inline]
    pub fn save_previous_step(&mut self) {
        self.prev_pos = self.pos;
        self.prev_rot = self.rot;
    }

    /// Eixo principal de costura no espaço do mundo (para drag anisotrópico e wake determinístico)
    #[inline]
    pub fn world_seam_axis(&self) -> DVec3 {
        self.rot.mul_vec3(self.local_seam_axis).normalize_or_zero()
    }
}

/// COLD COMPONENT: Estado físico de variação lenta, termodinâmica e ruído de esteira.
#[derive(Debug, Clone, Copy)]
pub struct BallCondition {
    /// Índice no catálogo `ALL_CANONICAL_BALLS` (0..11)
    pub profile_index: usize,
    /// Pressão manométrica atual (bar)
    pub gauge_pressure_bar: f64,
    /// Temperatura interna/material (°C)
    pub temperature_c: f64,
    /// Umidade absorvida na capa (0.0 = seca, 1.0 = encharcada)
    pub moisture_ratio: f64,
    /// Estado de amassado plástico (exclusivo para casca fina como Ping-Pong)
    pub is_dented: bool,
    /// Estado vetorial do processo Ornstein-Uhlenbeck para knuckleball (vôlei/beisebol)
    pub ou_wake_state: DVec3,
    /// Semente pseudo-aleatória determinística por bola (Xorshift64*)
    pub rng_state: u64,
}

impl BallCondition {
    pub fn from_profile(profile_index: usize, seed: u64) -> Self {
        let profile = &ALL_CANONICAL_BALLS[profile_index];
        let gauge_pressure_bar = match profile.pneumatic {
            PneumaticModel::Pressurized { p_nominal_bar, .. } => p_nominal_bar,
            PneumaticModel::NonPressurized => 0.0,
        };
        Self {
            profile_index,
            gauge_pressure_bar,
            temperature_c: 20.0,
            moisture_ratio: 0.0,
            is_dented: false,
            ou_wake_state: DVec3::ZERO,
            rng_state: seed.max(1),
        }
    }

    /// Gerador Gaussiano determinístico rápido (Box-Muller via Xorshift64*) sem alocação
    #[inline]
    pub fn next_gaussian(&mut self) -> f64 {
        fn next_u64(state: &mut u64) -> u64 {
            let mut x = *state;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            *state = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }
        let u1 = ((next_u64(&mut self.rng_state) >> 11) as f64 + 0.5) * (1.0 / 9007199254740992.0);
        let u2 = ((next_u64(&mut self.rng_state) >> 11) as f64 + 0.5) * (1.0 / 9007199254740992.0);
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }
}

/// GPU COMPONENT (f32): Enviado ao Vertex Shader via Uniform/Storage Buffer para amassamento visual.
/// Conforme `docs/otimizacao_texturas.md`, suporta até 4 planos simultâneos:
/// Cada plano é `[nx, ny, nz, h]`, onde `h = R - delta_atual`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BallGpuDeformation {
    pub contact_planes: [[f32; 4]; 4],
    pub active_count: usize,
    /// Tempo restante de relaxação visual elástica (para impactos de 0.45ms serem visíveis em 60Hz)
    pub visual_hold_timer: [f32; 4],
}

impl BallGpuDeformation {
    pub fn register_contact(&mut self, normal_world: DVec3, radius: f64, delta: f64) {
        if delta <= 1e-5 {
            return;
        }
        let h = (radius - delta).max(radius * 0.55) as f32;
        let plane = [
            normal_world.x as f32,
            normal_world.y as f32,
            normal_world.z as f32,
            h,
        ];
        let idx = if self.active_count < 4 {
            let i = self.active_count;
            self.active_count += 1;
            i
        } else {
            0
        };
        self.contact_planes[idx] = plane;
        // Mantém a deformação visível por pelo menos 1 frame de 120Hz (~8.3ms) com decaimento suave
        self.visual_hold_timer[idx] = 0.012;
    }

    pub fn decay(&mut self, radius: f32, dt: f32) {
        let mut write = 0;
        for i in 0..self.active_count {
            self.visual_hold_timer[i] -= dt;
            if self.visual_hold_timer[i] > 0.0 {
                // Relaxa h suavemente de volta para R
                let h = self.contact_planes[i][3];
                self.contact_planes[i][3] = h + (radius - h) * (dt * 120.0).min(1.0);
                self.contact_planes[write] = self.contact_planes[i];
                self.visual_hold_timer[write] = self.visual_hold_timer[i];
                write += 1;
            }
        }
        for i in write..4 {
            self.contact_planes[i] = [0.0, 1.0, 0.0, radius];
            self.visual_hold_timer[i] = 0.0;
        }
        self.active_count = write;
    }
}

// ============================================================================
// 3. AMBIENTE ATMOSFÉRICO, VENTO E CATÁLOGO DE SUPERFÍCIES
// ============================================================================

/// Recurso global de atmosfera e vento (`docs/mecanicas_impacto_e_ambiente.md`)
#[derive(Debug, Clone, Copy)]
pub struct FluidEnvironment {
    /// Densidade do ar (kg/m³) - padrão nível do mar 20°C = 1.204 kg/m³
    pub air_density: f64,
    /// Viscosidade dinâmica do ar (Pa·s) - padrão 20°C = 1.81e-5 Pa·s
    pub dynamic_viscosity: f64,
    /// Aceleração gravitacional (m/s²)
    pub gravity: DVec3,
    /// Velocidade do vento no topo da camada de referência (m/s)
    pub wind_top_velocity: DVec3,
    /// Altura de referência para gradiente de vento (m) - ex: 10.0m (campo) ou 0.0 (sala fechada)
    pub wind_ref_height: f64,
    /// Expoente da camada limite atmosférica (padrão: 0.20)
    pub wind_gradient_exponent: f64,
}

impl Default for FluidEnvironment {
    fn default() -> Self {
        Self {
            air_density: 1.204,
            dynamic_viscosity: 1.81e-5,
            gravity: DVec3::new(0.0, -9.80665, 0.0),
            wind_top_velocity: DVec3::ZERO,
            wind_ref_height: 10.0,
            wind_gradient_exponent: 0.20,
        }
    }
}

impl FluidEnvironment {
    /// Calcula a velocidade do vento na altura `y` da bola:
    /// v_vento(y) = v_topo * min(1.0, max(0.0, y / h_ref))^alpha
    #[inline]
    pub fn wind_at_height(&self, y: f64) -> DVec3 {
        if self.wind_top_velocity.length_squared() < 1e-12 || self.wind_ref_height <= 1e-6 {
            return self.wind_top_velocity;
        }
        let ratio = (y / self.wind_ref_height).clamp(0.05, 1.0);
        self.wind_top_velocity * ratio.powf(self.wind_gradient_exponent)
    }
}

/// Propriedades físicas de uma superfície estática (piso, parede, grama, saibro, madeira, concreto)
#[derive(Debug, Clone, Copy)]
pub struct SurfaceMaterial {
    pub name: &'static str,
    /// Fator multiplicador sobre o COR normal da bola (1.0 = aço/concreto rígido; 0.58 = grama macia; 0.30 = areia)
    pub cor_retention: f64,
    /// Coeficiente de atrito estático de referência da superfície
    pub mu_static: f64,
    /// Coeficiente de atrito cinético de referência da superfície
    pub mu_kinetic: f64,
    /// Multiplicador da restituição tangencial (1.0 = superfície dura; 0.3 = areia/grama solta)
    pub tangential_retention: f64,
    /// Multiplicador da resistência ao rolamento (1.0 = quadra lisa; 5.0 = grama alta; 12.0 = areia)
    pub rolling_resistance_mult: f64,
}

pub const SURFACE_RIGID_CONCRETE: SurfaceMaterial = SurfaceMaterial {
    name: "Concreto Polido / Aço Rígido (Sala 3x3x3m)",
    cor_retention: 1.00,
    mu_static: 0.75,
    mu_kinetic: 0.58,
    tangential_retention: 1.00,
    rolling_resistance_mult: 1.00,
};

pub const SURFACE_HARDWOOD_COURT: SurfaceMaterial = SurfaceMaterial {
    name: "Tacão de Madeira / Quadra Indoor (Futsal/Basquete/Vôlei)",
    cor_retention: 0.98,
    mu_static: 0.65,
    mu_kinetic: 0.50,
    tangential_retention: 0.95,
    rolling_resistance_mult: 1.05,
};

pub const SURFACE_ACRILIC_HARDCOURT: SurfaceMaterial = SurfaceMaterial {
    name: "Quadra Rápida Acrílica (Tênis Hard Court)",
    cor_retention: 0.99,
    mu_static: 0.72,
    mu_kinetic: 0.56,
    tangential_retention: 0.98,
    rolling_resistance_mult: 1.10,
};

pub const SURFACE_CLAY_COURT: SurfaceMaterial = SurfaceMaterial {
    name: "Saibro (Tênis Clay Court)",
    cor_retention: 0.94,
    mu_static: 0.85,
    mu_kinetic: 0.68,
    tangential_retention: 0.70,
    rolling_resistance_mult: 2.20,
};

pub const SURFACE_NATURAL_TURF: SurfaceMaterial = SurfaceMaterial {
    name: "Gramado Natural (Futebol/Golfe Fairway)",
    cor_retention: 0.72,
    mu_static: 0.68,
    mu_kinetic: 0.52,
    tangential_retention: 0.65,
    rolling_resistance_mult: 4.50,
};

pub const SURFACE_BEACH_SAND: SurfaceMaterial = SurfaceMaterial {
    name: "Areia Fofa (Vôlei de Praia / Bunker de Golfe)",
    cor_retention: 0.28,
    mu_static: 0.90,
    mu_kinetic: 0.75,
    tangential_retention: 0.15,
    rolling_resistance_mult: 18.0,
};

pub const SURFACE_PINGPONG_TABLE: SurfaceMaterial = SurfaceMaterial {
    name: "Mesa Oficial MDF ITTF (Ping-Pong)",
    cor_retention: 0.99,
    mu_static: 0.28,
    mu_kinetic: 0.21,
    tangential_retention: 0.85,
    rolling_resistance_mult: 0.90,
};

/// Plano geométrico infinito ou parede da sala 3x3x3m: `normal.dot(x) = offset`
#[derive(Debug, Clone, Copy)]
pub struct CollisionPlane {
    pub normal: DVec3,
    pub offset: f64,
    pub material: SurfaceMaterial,
}

impl CollisionPlane {
    /// Cria as 6 paredes de uma sala cúbica centrada em X/Z `[-half_w, half_w]` e piso em `y = 0..height`
    pub fn room_box(width: f64, height: f64, depth: f64, material: SurfaceMaterial) -> [Self; 6] {
        let hw = width * 0.5;
        let hd = depth * 0.5;
        [
            // Piso (y = 0, normal +Y)
            Self { normal: DVec3::new(0.0, 1.0, 0.0), offset: 0.0, material },
            // Teto (y = height, normal -Y)
            Self { normal: DVec3::new(0.0, -1.0, 0.0), offset: -height, material },
            // Parede Esquerda (x = -hw, normal +X)
            Self { normal: DVec3::new(1.0, 0.0, 0.0), offset: -hw, material },
            // Parede Direita (x = +hw, normal -X)
            Self { normal: DVec3::new(-1.0, 0.0, 0.0), offset: -hw, material },
            // Parede Traseira (z = -hd, normal +Z)
            Self { normal: DVec3::new(0.0, 0.0, 1.0), offset: -hd, material },
            // Parede Frontal (z = +hd, normal -Z)
            Self { normal: DVec3::new(0.0, 0.0, -1.0), offset: -hd, material },
        ]
    }
}

// ============================================================================
// 4. INTERPOLAÇÃO LINEAR POR PARTES (LUT SOLVER)
// ============================================================================

/// Avalia qualquer tabela `(x, y)` linear por partes com *clamping* nas bordas.
#[inline]
pub fn sample_lut(lut: &[(f64, f64)], x: f64) -> f64 {
    if lut.is_empty() {
        return 0.0;
    }
    if x <= lut[0].0 {
        return lut[0].1;
    }
    let last = lut.len() - 1;
    if x >= lut[last].0 {
        return lut[last].1;
    }
    for window in lut.windows(2) {
        let (x0, y0) = window[0];
        let (x1, y1) = window[1];
        if x >= x0 && x <= x1 {
            let t = if (x1 - x0).abs() > 1e-12 {
                (x - x0) / (x1 - x0)
            } else {
                0.0
            };
            return y0 + t * (y1 - y0);
        }
    }
    lut[last].1
}

// ============================================================================
// 5. SOLVER AERODINÂMICO UNIFICADO (DRAG, MAGNUS, WAKE/KNUCKLE & SPIN DECAY)
// ============================================================================

/// Saída instantânea do solver aerodinâmico para uma bola
#[derive(Debug, Clone, Copy)]
pub struct AeroForces {
    pub drag_force: DVec3,
    pub magnus_force: DVec3,
    pub wake_force: DVec3,
    pub spin_decay_torque: DVec3,
    pub reynolds: f64,
    pub spin_ratio: f64,
    pub cd: f64,
    pub cl: f64,
}

/// Calcula o coeficiente de arrasto `Cd` unificado para qualquer `DragModel`
pub fn compute_drag_coefficient(
    profile: &BallProfile,
    condition: &BallCondition,
    v_rel_mag: f64,
    reynolds: f64,
    spin_ratio: f64,
    v_rel_dir: DVec3,
    seam_axis_world: DVec3,
) -> f64 {
    let base_cd = match profile.drag {
        DragModel::SpeedLUT { lut, spin_drag_slope } => {
            sample_lut(lut, v_rel_mag) + spin_drag_slope * spin_ratio
        }
        DragModel::ReynoldsLUT {
            lut,
            spin_drag_slope,
            seam_anisotropy_delta_cd,
        } => {
            let cd_re = sample_lut(lut, reynolds);
            // Anisotropia de costura (ex: Beisebol 2-seam vs 4-seam ou orientação dos gomos)
            // cos^2(theta) entre o eixo de costura e a direção do fluxo
            let cos_seam = v_rel_dir.dot(seam_axis_world).abs();
            let seam_mod = seam_anisotropy_delta_cd * (0.5 - cos_seam * cos_seam);
            cd_re + spin_drag_slope * spin_ratio + seam_mod
        }
    };

    // Penalidade se a bola de casca fina (Ping-Pong) estiver amassada ou se o feltro estiver úmido
    let dent_mult = if condition.is_dented { 1.28 } else { 1.0 };
    let moisture_mult = 1.0 + 0.04 * condition.moisture_ratio;

    (base_cd * dent_mult * moisture_mult).max(0.05)
}

/// Calcula o coeficiente de sustentação Magnus `Cl` unificado para todos os 6 `MagnusModel`.
/// Nota física importante: `spin_ratio_perp` usa APENAS a componente de rotação perpendicular
/// à velocidade relativa (`omega_perp`), pois o giro paralelo (`gyrospin`) não gera Magnus!
pub fn compute_magnus_coefficient(
    profile: &BallProfile,
    reynolds: f64,
    spin_ratio_perp: f64,
) -> f64 {
    if spin_ratio_perp <= 1e-8 {
        return 0.0;
    }
    match profile.magnus {
        MagnusModel::LinearClamped { slope, cl_max } => {
            (slope * spin_ratio_perp).min(cl_max)
        }
        MagnusModel::ExponentialSaturation { cl_max, s_char } => {
            cl_max * (1.0 - (-spin_ratio_perp / s_char.max(1e-6)).exp())
        }
        MagnusModel::PowerLaw { coeff, exponent, cl_max } => {
            (coeff * spin_ratio_perp.powf(exponent)).min(cl_max)
        }
        MagnusModel::RationalSaturation { gain_a, damping_b } => {
            (gain_a * spin_ratio_perp) / (1.0 + damping_b * spin_ratio_perp)
        }
        MagnusModel::BiLinear {
            s_split,
            cl_at_split,
            slope_high,
            cl_max,
        } => {
            if spin_ratio_perp <= s_split {
                (cl_at_split / s_split.max(1e-6)) * spin_ratio_perp
            } else {
                (cl_at_split + slope_high * (spin_ratio_perp - s_split)).min(cl_max)
            }
        }
        MagnusModel::ReverseAndMain {
            re_reverse_min,
            re_reverse_max,
            s_reverse_max,
            cl_reverse_peak,
            slope,
            cl_max,
        } => {
            // Efeito Reverse Magnus quando Re está na janela crítica e o giro é baixo/moderado:
            // o lado que gira a favor do fluxo transiciona para turbulento antes, invertendo a força!
            if reynolds >= re_reverse_min
                && reynolds <= re_reverse_max
                && spin_ratio_perp < s_reverse_max
            {
                let phase = PI * (spin_ratio_perp / s_reverse_max);
                return cl_reverse_peak * phase.sin(); // Valor negativo!
            }
            (slope * spin_ratio_perp).min(cl_max)
        }
    }
}

/// Calcula a força transversal de esteira instável (*Knuckleball / Float*) para todos os 5 modelos.
pub fn compute_low_spin_wake_force(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    env: &FluidEnvironment,
    v_rel: DVec3,
    v_rel_mag: f64,
    reynolds: f64,
    spin_ratio: f64,
    dt: f64,
) -> DVec3 {
    if v_rel_mag < 2.0 {
        return DVec3::ZERO;
    }

    // Constrói base ortonormal transversal (u1, u2) perpendicular a v_rel
    let v_hat = v_rel * (1.0 / v_rel_mag);
    let up_ref = if v_hat.y.abs() < 0.9 {
        DVec3::Y
    } else {
        DVec3::new(1.0, 0.0, 0.0)
    };
    let u1 = v_hat.cross(up_ref).normalize_or_zero();
    let u2 = v_hat.cross(u1).normalize_or_zero();

    let q_dyn_area = 0.5 * env.air_density * v_rel_mag * v_rel_mag * profile.area;

    match profile.low_spin_wake {
        LowSpinWakeModel::None => DVec3::ZERO,

        LowSpinWakeModel::BandpassCoefficient {
            cf_max,
            v_min,
            v_max,
            s_cutoff,
            strouhal,
        } => {
            if v_rel_mag < v_min || v_rel_mag > v_max || spin_ratio > s_cutoff {
                return DVec3::ZERO;
            }
            // Janela suave de velocidade + supressão por giro
            let v_mid = 0.5 * (v_min + v_max);
            let v_half = 0.5 * (v_max - v_min);
            let v_window = (1.0 - ((v_rel_mag - v_mid) / v_half).powi(2)).max(0.0);
            let s_window = (1.0 - (spin_ratio / s_cutoff).powi(2)).max(0.0);
            let cf = cf_max * v_window * s_window;

            // Frequência de desprendimento de vórtices: f = St * V / D
            let freq = strouhal * v_rel_mag / (2.0 * profile.radius);
            // Evolui estado Ornstein-Uhlenbeck suave acoplado à frequência de Strouhal
            let tau = (1.0 / freq.max(0.5)).max(0.05);
            let decay = (-dt / tau).exp();
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x = condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y = condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_mag = q_dyn_area * cf;
            u1 * (f_mag * condition.ou_wake_state.x) + u2 * (f_mag * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::OrnsteinUhlenbeckForceRMS {
            f_rms_newtons,
            tau_corr_sec,
            v_min,
            v_max,
            omega_cutoff_rad_s,
        } => {
            let omega_mag = kin.omega.length();
            if v_rel_mag < v_min || v_rel_mag > v_max || omega_mag > omega_cutoff_rad_s {
                return DVec3::ZERO;
            }
            let spin_suppression = (1.0 - (omega_mag / omega_cutoff_rad_s).powi(2)).max(0.0);
            let decay = (-dt / tau_corr_sec.max(0.01)).exp();
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x = condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y = condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_amp = f_rms_newtons * spin_suppression;
            u1 * (f_amp * condition.ou_wake_state.x) + u2 * (f_amp * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::GaussianReynoldsFloat {
            cf_peak,
            re_center,
            re_width,
            s_char,
            strouhal,
        } => {
            let re_factor = (-((reynolds - re_center) / re_width.max(1.0)).powi(2)).exp();
            let spin_factor = (-(spin_ratio / s_char.max(1e-4)).powi(2)).exp();
            let cf = cf_peak * re_factor * spin_factor;
            if cf < 1e-4 {
                return DVec3::ZERO;
            }
            let freq = strouhal * v_rel_mag / (2.0 * profile.radius);
            let tau = (1.0 / freq.max(0.5)).max(0.05);
            let decay = (-dt / tau).exp();
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x = condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y = condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_mag = q_dyn_area * cf;
            u1 * (f_mag * condition.ou_wake_state.x) + u2 * (f_mag * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::DeterministicSeamWake {
            cl_seam_amp,
            lobe_Order,
            omega_cutoff_rad_s,
        } => {
            let omega_mag = kin.omega.length();
            if omega_mag > omega_cutoff_rad_s {
                return DVec3::ZERO;
            }
            let spin_suppression = (1.0 - (omega_mag / omega_cutoff_rad_s).powi(2)).max(0.0);
            // Ângulo instantâneo da costura em relação ao fluxo
            let seam_world = kin.world_seam_axis();
            let angle_1 = seam_world.dot(u1).atan2(seam_world.dot(v_hat));
            let angle_2 = seam_world.dot(u2).atan2(seam_world.dot(v_hat));
            let n = lobe_Order as f64;
            let cl_y = cl_seam_amp * spin_suppression * (n * angle_1).sin();
            let cl_z = cl_seam_amp * spin_suppression * (n * angle_2).cos();
            u1 * (q_dyn_area * cl_y) + u2 * (q_dyn_area * cl_z)
        }
    }
}

/// Calcula a taxa de decaimento de spin no ar `d(omega)/dt` para os 4 modelos de `SpinDecayModel`
pub fn compute_air_spin_decay_rate(
    profile: &BallProfile,
    env: &FluidEnvironment,
    v_rel_mag: f64,
    omega: DVec3,
) -> DVec3 {
    let omega_mag = omega.length();
    if omega_mag < 1e-8 {
        return DVec3::ZERO;
    }
    match profile.spin_decay_air {
        SpinDecayModel::ExponentialTimeConstant { tau_sec } => {
            omega * (-1.0 / tau_sec.max(0.1))
        }
        SpinDecayModel::QuadraticDrag { c_omega } => {
            omega * (-c_omega * omega_mag)
        }
        SpinDecayModel::VelocityCoupled { c_spin } => {
            // d(omega)/dt = -(c_spin * rho * A * R^2 / I) * |v_rel| * omega
            let coeff = (c_spin * env.air_density * profile.area * profile.radius * profile.radius)
                / profile.inertia.max(1e-12);
            omega * (-coeff * v_rel_mag)
        }
        SpinDecayModel::LinearPlusQuadratic {
            alpha_lin,
            beta_quad,
        } => {
            omega * (-(alpha_lin + beta_quad * omega_mag))
        }
    }
}

/// Avalia todas as forças e torques aerodinâmicos de uma bola no passo `dt`
pub fn evaluate_aerodynamics(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    env: &FluidEnvironment,
    dt: f64,
) -> AeroForces {
    let wind = env.wind_at_height(kin.pos.y);
    let v_rel = kin.vel - wind;
    let v_rel_mag = v_rel.length();

    if v_rel_mag < 1e-5 {
        return AeroForces {
            drag_force: DVec3::ZERO,
            magnus_force: DVec3::ZERO,
            wake_force: DVec3::ZERO,
            spin_decay_torque: compute_air_spin_decay_rate(profile, env, 0.0, kin.omega) * profile.inertia,
            reynolds: 0.0,
            spin_ratio: 0.0,
            cd: 0.0,
            cl: 0.0,
        };
    }

    let v_rel_dir = v_rel * (1.0 / v_rel_mag);
    let diameter = 2.0 * profile.radius;
    let reynolds = (env.air_density * v_rel_mag * diameter) / env.dynamic_viscosity;

    // Decomposição crucial do spin:
    // omega_parallel = (omega . v_hat) * v_hat (Gyrospin / rifle spin -> NÃO gera Magnus)
    // omega_perp = omega - omega_parallel      (Sidespin / Topspin / Backspin -> GERA Magnus)
    let omega_parallel = v_rel_dir * kin.omega.dot(v_rel_dir);
    let omega_perp = kin.omega - omega_parallel;

    let omega_mag = kin.omega.length();
    let omega_perp_mag = omega_perp.length();

    let spin_ratio_total = (omega_mag * profile.radius) / v_rel_mag;
    let spin_ratio_perp = (omega_perp_mag * profile.radius) / v_rel_mag;

    let seam_world = kin.world_seam_axis();

    // 1. Arrasto (Drag)
    let cd = compute_drag_coefficient(
        profile,
        condition,
        v_rel_mag,
        reynolds,
        spin_ratio_total,
        v_rel_dir,
        seam_world,
    );
    let q_dyn_area = 0.5 * env.air_density * v_rel_mag * v_rel_mag * profile.area;
    let drag_force = -v_rel_dir * (q_dyn_area * cd);

    // 2. Sustentação Magnus (F_M na direção de omega_perp x v_rel)
    let cl = compute_magnus_coefficient(profile, reynolds, spin_ratio_perp);
    let magnus_dir = omega_perp.cross(v_rel).normalize_or_zero();
    let magnus_force = magnus_dir * (q_dyn_area * cl);

    // 3. Esteira Instável de Baixo Giro (Knuckleball / Float)
    let wake_force = compute_low_spin_wake_force(
        profile,
        kin,
        condition,
        env,
        v_rel,
        v_rel_mag,
        reynolds,
        spin_ratio_total,
        dt,
    );

    // 4. Decaimento de Spin no Ar
    let d_omega_dt = compute_air_spin_decay_rate(profile, env, v_rel_mag, kin.omega);
    let spin_decay_torque = d_omega_dt * profile.inertia;

    AeroForces {
        drag_force,
        magnus_force,
        wake_force,
        spin_decay_torque,
        reynolds,
        spin_ratio: spin_ratio_total,
        cd,
        cl,
    }
}

// ============================================================================
// 6. MODELO ESTRUTURAL DE COMPRESSÃO MÁXIMA E COR EFETIVO (TERMO-PNEUMÁTICO)
// ============================================================================

/// Calcula o COR normal efetivo `e_n` combinando:
/// 1. LUT `cor_vs_speed` da bola na velocidade de impacto normal `v_n_impact`
/// 2. Correção barométrica e térmica (`PneumaticModel`)
/// 3. Umidade e integridade estrutural (`is_dented`)
/// 4. Retenção energética da superfície (`SurfaceMaterial::cor_retention`)
pub fn compute_effective_cor(
    profile: &BallProfile,
    condition: &BallCondition,
    surface: &SurfaceMaterial,
    v_n_impact: f64,
) -> f64 {
    if condition.is_dented {
        // Bola de celuloide/ABS com flambagem plástica perde quase toda a restituição
        return 0.18;
    }

    let base_cor = sample_lut(profile.cor_vs_speed, v_n_impact);

    let (pressure_delta, temp_delta) = match profile.pneumatic {
        PneumaticModel::Pressurized {
            p_nominal_bar,
            cor_pressure_slope,
            temp_cor_slope,
            ..
        } => {
            let dp = (condition.gauge_pressure_bar - p_nominal_bar) * cor_pressure_slope;
            let dt = (condition.temperature_c - 20.0) * temp_cor_slope;
            (dp, dt)
        }
        PneumaticModel::NonPressurized => (0.0, 0.0),
    };

    let moisture_penalty = -0.03 * condition.moisture_ratio;
    let ball_cor = (base_cor + pressure_delta + temp_delta + moisture_penalty).clamp(0.10, 0.96);

    (ball_cor * surface.cor_retention).clamp(0.05, 0.96)
}

/// Estima a deformação estrutural máxima `delta_max` (m) e o pico de força normal `f_peak` (N)
/// durante um impacto normal com energia cinética efetiva `e_kin_normal = 0.5 * m_eff * v_n^2`.
/// Além de fornecer dados físicos exatos (ex: checagem de flambagem da bola de Ping-Pong),
/// alimenta diretamente o Vertex Shader (`BallGpuDeformation`) com `(n, h = R - delta_max)`!
pub fn evaluate_structural_deformation(
    profile: &BallProfile,
    condition: &mut BallCondition,
    m_eff_normal: f64,
    v_n_impact: f64,
) -> (f64, f64) {
    let e_kin = 0.5 * m_eff_normal * v_n_impact * v_n_impact;
    if e_kin <= 1e-9 {
        return (0.0, 0.0);
    }

    match profile.deformation {
        DeformationModel::PneumaticMembrane {
            k_membrane,
            alpha_p,
            exponent,
            ..
        } => {
            // Rigidez efetiva combinando carcaça + pressão manométrica
            let p_ratio = match profile.pneumatic {
                PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                    (condition.gauge_pressure_bar / p_nominal_bar).max(0.2)
                }
                _ => 1.0,
            };
            let k_eff = k_membrane * (1.0 + alpha_p * (p_ratio - 1.0)).max(0.3);
            // Integral de F = k_eff * delta^n -> E = k_eff * delta^(n+1) / (n+1)
            let n_plus_1 = exponent + 1.0;
            let delta = ((n_plus_1 * e_kin) / k_eff).powf(1.0 / n_plus_1);
            let f_peak = k_eff * delta.powf(exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::SolidViscoelasticCore {
            k_hertz,
            exponent,
            ..
        } => {
            let n_plus_1 = exponent + 1.0;
            let delta = ((n_plus_1 * e_kin) / k_hertz).powf(1.0 / n_plus_1);
            let f_peak = k_hertz * delta.powf(exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::ThinShellBuckling {
            k_linear,
            k_cubic,
            buckling_threshold_m,
            ..
        } => {
            // Aproximação analítica de E = 0.5 * k1 * delta^2 + 0.25 * k3 * delta^4
            let delta_lin = (2.0 * e_kin / k_linear).sqrt();
            let f_peak = k_linear * delta_lin + k_cubic * delta_lin.powi(3);
            if delta_lin > buckling_threshold_m {
                // Amassado plástico permanente na casca fina (Ping-Pong)!
                condition.is_dented = true;
            }
            (delta_lin.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::ElastomerPowerLaw {
            k_ref,
            delta_ref,
            exponent,
            hard_limit_m,
            ..
        } => {
            let k_power = k_ref / delta_ref.powf(exponent - 1.0);
            let n_plus_1 = exponent + 1.0;
            let delta = ((n_plus_1 * e_kin) / k_power)
                .powf(1.0 / n_plus_1)
                .min(hard_limit_m);
            let f_peak = k_power * delta.powf(exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }
    }
}

// ============================================================================
// 7. SOLVER UNIFICADO DE IMPACTO OBLÍQUO, BIOMECÂNICA DE CHUTE E TORQUE EXCÊNTRICO
// ============================================================================

/// Representa um golpeador articulado (pé, canela, coxa, mão, raquete ou taco)
/// conforme `docs/mecanicas_impacto_e_ambiente.md`.
#[derive(Debug, Clone, Copy)]
pub struct ArticulatedStriker {
    /// Ponto exato de impacto na superfície da bola no espaço do mundo (`p`)
    pub contact_point_world: DVec3,
    /// Normal da face do golpeador (`n_pe`). IMPORTANTE: Em chutes de efeito/trivela,
    /// `n_pe` NÃO precisa ser colinear com `(c_bola - p)`, gerando torque normal `b x J_n`!
    pub striker_normal_world: DVec3,
    /// Velocidade linear instantânea do ponto de impacto do membro/raquete (m/s)
    pub striker_velocity: DVec3,
    /// Massa efetiva do membro no golpe (`M_ef`, ex: 0.6 kg criança, 1.8 kg perna solta, 3.2 kg perna travada)
    pub effective_mass_kg: f64,
    /// Rigidez articular do tornozelo/punho (`0.0` = frouxo/amortecido, `1.0` = totalmente travado)
    pub joint_stiffness: f64,
    /// Fator anatômico da zona de contato (ex: Peito do pé = 1.0, Dedão = 0.85, Canela = 0.55)
    pub anatomical_cor_factor: f64,
    /// Coeficiente de atrito da chuteira/borracha de raquete
    pub surface_friction: f64,
    /// Restituição tangencial da cobertura do golpeador (ex: borracha de raquete ITTF = 0.65)
    pub tangential_restitution: f64,
}

/// Resolve um impacto oblíquo geral com:
/// - Superfície estática (`m_other = Infinity`, braço radial `b = -R * n`)
/// - Outra bola (`m_other = m2`, braço radial `b = -R * n`)
/// - Membro/Golpeador articulado (`m_other = M_ef`, braço excêntrico arbitrário `b = p - c`)
///
/// Retorna `(J_normal_vec, J_tangential_vec, delta_max)`.
pub fn resolve_oblique_impact(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    contact_normal: DVec3,        // Unitário apontando PARA DENTRO da bola (empurrando a bola)
    lever_arm_b: DVec3,           // Vetor do centro da bola até o ponto de contato: b = p - c
    collider_point_vel: DVec3,    // Velocidade do ponto de contato no obstáculo/golpeador
    other_inv_mass: f64,          // 0.0 para parede/piso infinito, 1/M_ef para pé/outra bola
    effective_cor_n: f64,         // COR normal já combinado
    mu_s: f64,                    // Atrito estático combinado
    mu_k: f64,                    // Atrito cinético combinado
    e_tangential: f64,            // Restituição elástica tangencial combinada (e_x)
) -> (DVec3, DVec3, f64) {
    let n = contact_normal.normalize_or_zero();

    // Velocidade do ponto periférico da bola: v_p = v_cm + omega x b
    let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
    // Velocidade relativa de impacto no ponto de contato
    let v_rel = v_ball_contact - collider_point_vel;

    // Componente normal de aproximação (negativa quando se aproximam contra a normal `n`)
    let v_rel_n = v_rel.dot(n);
    if v_rel_n >= -1e-6 {
        return (DVec3::ZERO, DVec3::ZERO, 0.0);
    }
    let v_n_approach = -v_rel_n;

    let inv_m_ball = 1.0 / profile.mass;
    let inv_i_ball = 1.0 / profile.inertia;

    // Termo de acoplamento rotacional normal para impacto excêntrico:
    // [(b x n) . (b x n)] / I
    let b_cross_n = lever_arm_b.cross(n);
    let rot_coupling_n = b_cross_n.length_squared() * inv_i_ball;
    let inv_m_eff_n = inv_m_ball + other_inv_mass + rot_coupling_n;
    let m_eff_n = 1.0 / inv_m_eff_n;

    // 1. Impulso Normal (J_n): inclui o braço de alavanca excêntrico!
    let j_n_mag = (1.0 + effective_cor_n) * v_n_approach * m_eff_n;
    let j_n_vec = n * j_n_mag;

    // 2. Deformação estrutural e registro no buffer do Vertex Shader
    let (delta_max, _f_peak) =
        evaluate_structural_deformation(profile, condition, m_eff_n, v_n_approach);
    let radial_dir = (-lever_arm_b).normalize_or_zero();
    let deform_normal = if radial_dir.length_squared() > 0.5 { radial_dir } else { n };
    gpu_deform.register_contact(deform_normal, profile.radius, delta_max);

    // 3. Velocidade relativa tangencial no plano de contato
    let v_rel_t = v_rel - n * v_rel_n;
    let v_t_mag = v_rel_t.length();

    let j_t_vec = if v_t_mag > 1e-7 {
        let t_hat = v_rel_t * (1.0 / v_t_mag);

        // Massa efetiva tangencial: 1 / (1/m_ball + 1/m_other + |(b x t)|^2 / I)
        // Para esfera homogênea com |b| = R perpendicular a t:
        // 1/m + R^2 / (alpha * m * R^2) = (1 + 1/alpha) / m
        // (ex: esfera sólida alpha = 0.4 -> 3.5/m -> m_eff_t = 2/7 m; casca fina alpha = 2/3 -> 2.5/m)
        let b_cross_t = lever_arm_b.cross(t_hat);
        let inv_m_eff_t = inv_m_ball + other_inv_mass + b_cross_t.length_squared() * inv_i_ball;
        let m_eff_t = 1.0 / inv_m_eff_t;

        // Impulso necessário para aderência completa + restituição elástica tangencial (Grip / Reversão de Spin)
        let j_t_stick = (1.0 + e_tangential) * v_t_mag * m_eff_t;
        let j_t_coulomb_max = mu_s * j_n_mag;

        let j_t_mag = if j_t_stick <= j_t_coulomb_max {
            // Regime de ADERÊNCIA / GRIP (bite elástico tangencial: essencial para Superball, Basquete e Tênis)
            j_t_stick
        } else {
            // Regime de DESLIZAMENTO BRUTO (Coulomb cinético limitado para nunca inverter além do físico)
            (mu_k * j_n_mag).min(j_t_stick)
        };

        -t_hat * j_t_mag
    } else {
        DVec3::ZERO
    };

    // 4. Aplicação dos Impulsos Linear e Angular (incluindo Torque Normal Excêntrico b x J_n!)
    let total_impulse = j_n_vec + j_t_vec;
    kin.vel += total_impulse * inv_m_ball;

    // tau * dt = b x (J_n + J_t)
    let angular_impulse = lever_arm_b.cross(total_impulse);
    kin.omega += angular_impulse * inv_i_ball;

    kin.is_sleeping = false;
    (j_n_vec, j_t_vec, delta_max)
}

/// Função especializada de alto nível para aplicar um chute/golpe biomecânico (`ArticulatedStriker`)
pub fn apply_articulated_strike(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    striker: &ArticulatedStriker,
) -> (DVec3, DVec3, f64) {
    let lever_arm_b = striker.contact_point_world - kin.pos;
    let n = striker.striker_normal_world.normalize_or_zero();
    let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
    let v_n_impact = -(v_ball_contact - striker.striker_velocity).dot(n);
    if v_n_impact <= 0.0 {
        return (DVec3::ZERO, DVec3::ZERO, 0.0);
    }

    // Rigidez do tornozelo/articulação modula a retenção elástica entre 0.35 (frouxo) e 0.96 (travado)
    let stiffness_retention = 0.35 + 0.61 * striker.joint_stiffness.clamp(0.0, 1.0);
    let temp_surface = SurfaceMaterial {
        name: "ArticulatedStriker",
        cor_retention: stiffness_retention * striker.anatomical_cor_factor,
        mu_static: striker.surface_friction,
        mu_kinetic: striker.surface_friction * 0.82,
        tangential_retention: 1.0,
        rolling_resistance_mult: 1.0,
    };

    let e_n = compute_effective_cor(profile, condition, &temp_surface, v_n_impact);
    let mu_s = 0.5 * (profile.static_friction_base + striker.surface_friction);
    let mu_k = 0.5 * (profile.kinetic_friction_base + striker.surface_friction * 0.82);
    let e_t = 0.5 * (profile.tangential_restitution + striker.tangential_restitution);
    let other_inv_mass = if striker.effective_mass_kg > 1e-4 {
        1.0 / striker.effective_mass_kg
    } else {
        0.0
    };

    resolve_oblique_impact(
        profile,
        kin,
        condition,
        gpu_deform,
        n,
        lever_arm_b,
        striker.striker_velocity,
        other_inv_mass,
        e_n,
        mu_s,
        mu_k,
        e_t,
    )
}

// ============================================================================
// 8. CCD ANALÍTICO (TIME OF IMPACT EXATO) E SPATIAL HASH GRID O(1)
// ============================================================================

/// Calcula o Time of Impact (TOI) analítico `t* in [0, dt]` entre uma esfera em movimento e um plano.
/// Equação exata de `docs/otimizacao_calculos.md`:
/// `t* = (R - (n . x - d)) / (n . v)`
#[inline]
pub fn analytical_toi_sphere_plane(
    pos: DVec3,
    vel: DVec3,
    radius: f64,
    plane: &CollisionPlane,
    dt: f64,
) -> Option<f64> {
    let v_n = plane.normal.dot(vel);
    // Só colide se estiver se movendo contra a normal do plano
    if v_n >= -1e-9 {
        return None;
    }
    let dist_center = plane.normal.dot(pos) - plane.offset;
    let gap = dist_center - radius;

    if gap <= 0.0 {
        // Já está em contato/penetração no início do passo
        return Some(0.0);
    }

    let t_star = -gap / v_n;
    if t_star >= 0.0 && t_star <= dt {
        Some(t_star)
    } else {
        None
    }
}

/// Calcula o Time of Impact (TOI) analítico `t* in [0, dt]` entre duas esferas em movimento:
/// `|(x1 - x2) + (v1 - v2) * t|^2 = (R1 + R2)^2`
#[inline]
pub fn analytical_toi_sphere_sphere(
    p1: DVec3,
    v1: DVec3,
    r1: f64,
    p2: DVec3,
    v2: DVec3,
    r2: f64,
    dt: f64,
) -> Option<f64> {
    let dp = p1 - p2;
    let dv = v1 - v2;
    let r_sum = r1 + r2;

    let b = dp.dot(dv);
    // Se b >= 0, as esferas estão se afastando
    if b >= -1e-9 {
        return None;
    }

    let c = dp.length_squared() - r_sum * r_sum;
    if c <= 0.0 {
        return Some(0.0);
    }

    let a = dv.length_squared();
    if a < 1e-12 {
        return None;
    }

    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }

    let t_star = (-b - disc.sqrt()) / a;
    if t_star >= 0.0 && t_star <= dt {
        Some(t_star)
    } else {
        None
    }
}

/// Spatial Hash Grid 3D uniforme com zero alocação por frame (`docs/otimizacao_calculos.md`).
/// Tamanho de célula padrão `0.25m >= D_max` (Basquete = 0.2426m).
pub struct SpatialHashGrid {
    pub inv_cell_size: f64,
    pub buckets: Vec<Vec<usize>>,
    pub num_buckets: usize,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f64, num_buckets: usize) -> Self {
        let mut buckets = Vec::with_capacity(num_buckets);
        for _ in 0..num_buckets {
            buckets.push(Vec::with_capacity(8));
        }
        Self {
            inv_cell_size: 1.0 / cell_size.max(0.05),
            buckets,
            num_buckets,
        }
    }

    #[inline]
    fn hash_coords(&self, ix: i32, iy: i32, iz: i32) -> usize {
        // Primos clássicos de spatial hashing (Teschner et al.)
        let h = (ix as usize).wrapping_mul(73856093)
            ^ (iy as usize).wrapping_mul(19349663)
            ^ (iz as usize).wrapping_mul(83492791);
        h % self.num_buckets
    }

    #[inline]
    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
    }

    #[inline]
    pub fn insert(&mut self, index: usize, pos: DVec3) {
        let ix = (pos.x * self.inv_cell_size).floor() as i32;
        let iy = (pos.y * self.inv_cell_size).floor() as i32;
        let iz = (pos.z * self.inv_cell_size).floor() as i32;
        let bucket = self.hash_coords(ix, iy, iz);
        self.buckets[bucket].push(index);
    }

    /// Coleta candidatos na vizinhança de 3x3x3 células sem alocar memória na heap
    pub fn query_neighbors(&self, pos: DVec3, out_candidates: &mut Vec<usize>) {
        out_candidates.clear();
        let cx = (pos.x * self.inv_cell_size).floor() as i32;
        let cy = (pos.y * self.inv_cell_size).floor() as i32;
        let cz = (pos.z * self.inv_cell_size).floor() as i32;

        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let bucket = self.hash_coords(cx + dx, cy + dy, cz + dz);
                    for &cand in &self.buckets[bucket] {
                        if !out_candidates.contains(&cand) {
                            out_candidates.push(cand);
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// 9. TRANSIÇÃO SLIP-TO-ROLL, ROLAMENTO CONTÍNUO E SLEEPING
// ============================================================================

/// Atualiza a dinâmica de contato contínuo no solo (Slip -> Roll, resistência ao rolamento C_rr,
/// decaimento de spin axial "pião" e repouso/sleeping).
pub fn step_ground_rolling_and_sleep(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &BallCondition,
    surface: &SurfaceMaterial,
    env: &FluidEnvironment,
    dt: f64,
) {
    if !kin.is_grounded {
        return;
    }

    let n = kin.ground_normal;
    // Remove qualquer resíduo de velocidade normal contra o solo
    let v_n = kin.vel.dot(n);
    if v_n < 0.0 {
        kin.vel -= n * v_n;
    }

    let v_tangent = kin.vel - n * kin.vel.dot(n);
    let r_vec = -n * profile.radius;
    // Velocidade de escorregamento no ponto de contato: v_slip = v_t + omega x (-R n)
    let v_slip = v_tangent + kin.omega.cross(r_vec);
    let v_slip_mag = v_slip.length();

    let g_normal = (-env.gravity.dot(n)).max(0.0);
    let normal_load = profile.mass * g_normal;

    let mut in_pure_roll = v_slip_mag <= 1e-5;

    // 1. Sincronização de Escorregamento para Rolamento Puro (Slip -> Roll)
    if v_slip_mag > 1e-5 {
        let slip_dir = v_slip * (1.0 / v_slip_mag);
        let mu_k = 0.5 * (profile.kinetic_friction_base + surface.mu_kinetic);
        // Aceleração no ponto de contato causada pelo atrito cinético: (1 + 1/alpha) * mu_k * g
        let slip_decel = (1.0 + 1.0 / profile.inertia_factor) * mu_k * g_normal;
        let max_dv_slip = slip_decel * dt;

        if v_slip_mag <= max_dv_slip {
            // Atingiu rolamento puro dentro deste passo dt!
            // Fração de perda translacional para uma esfera: 1 / (1 + 1/alpha) = alpha / (1 + alpha)
            // (ex: esfera sólida alpha=0.4 -> perde 0.4/1.4 = 2/7 da velocidade inicial ao entrar em rolamento)
            let linear_correction = v_slip * (1.0 / (1.0 + 1.0 / profile.inertia_factor));
            kin.vel -= linear_correction;
            let v_t_new = kin.vel - n * kin.vel.dot(n);
            // Preserva o spin axial em torno da normal e trava o spin transversal em omega_roll = (n x v) / R
            let omega_axial = n * kin.omega.dot(n);
            let omega_roll = n.cross(v_t_new) * (1.0 / profile.radius);
            kin.omega = omega_roll + omega_axial;
            in_pure_roll = true;
        } else {
            // Ainda escorregando rumo ao rolamento puro
            let f_friction = -slip_dir * (mu_k * normal_load);
            kin.vel += f_friction * (dt / profile.mass);
            let torque = r_vec.cross(f_friction);
            kin.omega += torque * (dt / profile.inertia);
        }
    }

    // 2. Resistência ao Rolamento Contínua (F_rr = C_rr_eff * N)
    let v_t_curr = kin.vel - n * kin.vel.dot(n);
    let speed_t = v_t_curr.length();
    if speed_t > 1e-6 {
        // Bolas pressurizadas com menor pressão têm maior histerese de rolamento
        let pressure_rr_mult = match profile.pneumatic {
            PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                (p_nominal_bar / condition.gauge_pressure_bar.max(0.15)).powf(0.35)
            }
            _ => 1.0,
        };
        let c_rr = profile.rolling_resistance_base * surface.rolling_resistance_mult * pressure_rr_mult;
        let decel_rr = c_rr * g_normal;
        let aero_drag_decel =
            (0.5 * env.air_density * speed_t * speed_t * profile.area * 0.35) / profile.mass;
        let new_speed = (speed_t - (decel_rr + aero_drag_decel) * dt).max(0.0);
        kin.vel = v_t_curr * (new_speed / speed_t);

        // Se já estava em rolamento puro, mantém omega sincronizado com a desaceleração
        if in_pure_roll {
            let omega_axial = n * kin.omega.dot(n);
            let omega_roll = n.cross(kin.vel) * (1.0 / profile.radius);
            kin.omega = omega_roll + omega_axial;
        }
    }

    // 3. Decaimento de Spin Axial ("Pião" no solo: omega_z)
    let omega_axial_val = kin.omega.dot(n);
    if omega_axial_val.abs() > 1e-5 {
        let sign = omega_axial_val.signum();
        let decayed = (omega_axial_val.abs()
            - profile.axial_spin_decay_ground * surface.mu_kinetic * dt)
            .max(0.0);
        let omega_perp = kin.omega - n * omega_axial_val;
        kin.omega = omega_perp + n * (sign * decayed);
    }

    // 4. Integra posição e rotação no plano de rolamento
    kin.pos += kin.vel * dt;
    kin.rot = kin.rot.integrate_angular_velocity(kin.omega, dt);

    // 5. Critério de Repouso (Sleep Threshold)
    let v_sq = kin.vel.length_squared();
    let w_tangential_sq = (kin.omega.length() * profile.radius).powi(2);
    let thresh_sq = profile.sleep_velocity_threshold * profile.sleep_velocity_threshold * 0.04;
    if v_sq < thresh_sq && w_tangential_sq < thresh_sq {
        kin.vel = DVec3::ZERO;
        kin.omega = DVec3::ZERO;
        kin.is_sleeping = true;
    }
}

// ============================================================================
// 10. LOOP PRINCIPAL DO MOTOR (FIXEDUPDATE + CCD + INTERPOLAÇÃO UPDATE)
// ============================================================================

/// Integra uma única bola em `dt` com CCD analítico contra os planos da sala
pub fn step_single_ball(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    env: &FluidEnvironment,
    dt: f64,
) {
    gpu_deform.decay(profile.radius as f32, dt as f32);

    if kin.is_sleeping {
        return;
    }

    let mut remaining_dt = dt;
    let mut sub_iterations = 0;

    while remaining_dt > 1e-7 && sub_iterations < 6 {
        sub_iterations += 1;

        // 1. Avalia aceleração total (Gravidade + Aerodinâmica completa)
        let aero = evaluate_aerodynamics(profile, kin, condition, env, remaining_dt);
        let total_force = env.gravity * profile.mass
            + aero.drag_force
            + aero.magnus_force
            + aero.wake_force;
        let accel = total_force * (1.0 / profile.mass);
        let alpha = aero.spin_decay_torque * (1.0 / profile.inertia);

        // Previsão de velocidade semi-implícita (Symplectic Euler)
        let vel_pred = kin.vel + accel * remaining_dt;

        // 2. Busca o menor Time of Impact (TOI) analítico contra todos os planos
        let mut earliest_toi = remaining_dt;
        let mut hit_plane_idx: Option<usize> = None;

        for (idx, plane) in planes.iter().enumerate() {
            if let Some(toi) =
                analytical_toi_sphere_plane(kin.pos, vel_pred, profile.radius, plane, remaining_dt)
            {
                if toi < earliest_toi {
                    earliest_toi = toi;
                    hit_plane_idx = Some(idx);
                }
            }
        }

        // 3. Avança a bola até o instante do impacto `earliest_toi` (ou fim do passo)
        kin.vel += accel * earliest_toi;
        kin.omega += alpha * earliest_toi;
        kin.pos += kin.vel * earliest_toi;
        kin.rot = kin.rot.integrate_angular_velocity(kin.omega, earliest_toi);

        // 4. Se houve impacto com parede/piso, resolve colisão oblíqua
        if let Some(p_idx) = hit_plane_idx {
            let plane = &planes[p_idx];
            let n = plane.normal;

            // Corrige penetração numérica residual mantendo centro a >= R do plano
            let dist = n.dot(kin.pos) - plane.offset;
            if dist < profile.radius {
                kin.pos += n * (profile.radius - dist + 1e-6);
            }

            let v_n_approach = (-kin.vel.dot(n)).max(0.0);

            // Transição para contato contínuo no solo quando a velocidade normal é inferior ao limiar de repouso
            if v_n_approach <= profile.sleep_velocity_threshold && n.y > 0.5 {
                kin.vel -= n * kin.vel.dot(n);
                kin.is_grounded = true;
                kin.ground_normal = n;
                step_ground_rolling_and_sleep(
                    profile,
                    kin,
                    condition,
                    &plane.material,
                    env,
                    remaining_dt - earliest_toi,
                );
                break;
            } else {
                kin.is_grounded = false;
                let e_n = compute_effective_cor(profile, condition, &plane.material, v_n_approach);
                let mu_s = 0.5 * (profile.static_friction_base + plane.material.mu_static);
                let mu_k = 0.5 * (profile.kinetic_friction_base + plane.material.mu_kinetic);
                let e_t = profile.tangential_restitution * plane.material.tangential_retention;
                let lever_arm_b = -n * profile.radius;

                resolve_oblique_impact(
                    profile,
                    kin,
                    condition,
                    gpu_deform,
                    n,
                    lever_arm_b,
                    DVec3::ZERO,
                    0.0,
                    e_n,
                    mu_s,
                    mu_k,
                    e_t,
                );
            }
        } else if kin.is_grounded {
            // Se já estava no solo, verifica se permanece apoiada e integra rolamento
            let floor_mat = planes.first().map(|p| &p.material).unwrap_or(&SURFACE_RIGID_CONCRETE);
            step_ground_rolling_and_sleep(profile, kin, condition, floor_mat, env, earliest_toi);
        }

        remaining_dt -= earliest_toi;
    }
}

/// Resolve colisão elástica/oblíqua entre duas bolas `i` e `j` no mundo
pub fn resolve_ball_ball_collision(
    prof_a: &BallProfile,
    kin_a: &mut BallKinematics,
    cond_a: &mut BallCondition,
    gpu_a: &mut BallGpuDeformation,
    prof_b: &BallProfile,
    kin_b: &mut BallKinematics,
    cond_b: &mut BallCondition,
    gpu_b: &mut BallGpuDeformation,
) {
    let dp = kin_a.pos - kin_b.pos;
    let dist = dp.length();
    let r_sum = prof_a.radius + prof_b.radius;
    if dist > r_sum || dist < 1e-9 {
        return;
    }

    let n = dp * (1.0 / dist); // Aponta de B para A
    let overlap = r_sum - dist;

    // Separação posicional proporcional ao inverso da massa
    let inv_ma = 1.0 / prof_a.mass;
    let inv_mb = 1.0 / prof_b.mass;
    let inv_m_sum = inv_ma + inv_mb;
    kin_a.pos += n * (overlap * (inv_ma / inv_m_sum));
    kin_b.pos -= n * (overlap * (inv_mb / inv_m_sum));

    let b_a = -n * prof_a.radius;
    let b_b = n * prof_b.radius;
    let vp_a = kin_a.vel + kin_a.omega.cross(b_a);
    let vp_b = kin_b.vel + kin_b.omega.cross(b_b);
    let v_rel = vp_a - vp_b;
    let v_rel_n = v_rel.dot(n);
    if v_rel_n >= 0.0 {
        return;
    }

    let v_n_impact = -v_rel_n;
    let dummy_surface = SURFACE_RIGID_CONCRETE;
    let ea = compute_effective_cor(prof_a, cond_a, &dummy_surface, v_n_impact);
    let eb = compute_effective_cor(prof_b, cond_b, &dummy_surface, v_n_impact);
    let e_comb = 0.5 * (ea + eb);

    let mu_k = 0.5 * (prof_a.kinetic_friction_base + prof_b.kinetic_friction_base);
    let m_eff_n = 1.0 / inv_m_sum;
    let j_n_mag = (1.0 + e_comb) * v_n_impact * m_eff_n;
    let j_n_vec = n * j_n_mag;

    let v_rel_t = v_rel - n * v_rel_n;
    let j_t_vec = if v_rel_t.length() > 1e-6 {
        -v_rel_t.normalize_or_zero() * (mu_k * j_n_mag)
    } else {
        DVec3::ZERO
    };

    let j_total = j_n_vec + j_t_vec;
    kin_a.vel += j_total * inv_ma;
    kin_b.vel -= j_total * inv_mb;
    kin_a.omega += b_a.cross(j_total) * (1.0 / prof_a.inertia);
    kin_b.omega -= b_b.cross(j_total) * (1.0 / prof_b.inertia);
    kin_a.is_sleeping = false;
    kin_b.is_sleeping = false;

    let (da, _) = evaluate_structural_deformation(prof_a, cond_a, m_eff_n, v_n_impact);
    let (db, _) = evaluate_structural_deformation(prof_b, cond_b, m_eff_n, v_n_impact);
    gpu_a.register_contact(n, prof_a.radius, da);
    gpu_b.register_contact(-n, prof_b.radius, db);
}

/// Interpola a posição e orientação de `f64` (`FixedUpdate`) para `f32` (`Update` / Render)
/// usando `overstep_fraction` (`alpha in [0.0, 1.0]`), conforme `docs/otimizacao_calculos.md`.
#[inline]
pub fn interpolate_render_transform(
    kin: &BallKinematics,
    overstep_alpha: f64,
) -> ([f32; 3], [f32; 4]) {
    let p = kin.prev_pos.lerp(kin.pos, overstep_alpha);
    // Interpolação linear normalizada de quatérnions (NLERP: exata para pequenos ângulos entre ticks)
    let dot = kin.prev_rot.x * kin.rot.x
        + kin.prev_rot.y * kin.rot.y
        + kin.prev_rot.z * kin.rot.z
        + kin.prev_rot.w * kin.rot.w;
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let q = DQuat {
        x: kin.prev_rot.x + (kin.rot.x * sign - kin.prev_rot.x) * overstep_alpha,
        y: kin.prev_rot.y + (kin.rot.y * sign - kin.prev_rot.y) * overstep_alpha,
        z: kin.prev_rot.z + (kin.rot.z * sign - kin.prev_rot.z) * overstep_alpha,
        w: kin.prev_rot.w + (kin.rot.w * sign - kin.prev_rot.w) * overstep_alpha,
    }
    .normalize();

    (
        [p.x as f32, p.y as f32, p.z as f32],
        [q.x as f32, q.y as f32, q.z as f32, q.w as f32],
    )
}
```

---

## 3. Shader WGSL Unificado de Deformação nos Vértices e Texturas Procedurais Sem UV (`ball_shader.wgsl`)

Seguindo exatamente `docs/otimizacao_texturas.md`, o shader abaixo consome os `contact_planes` gerados por `BallGpuDeformation` para achatar a bola em até 4 direções simultâneas no **Vertex Shader** (mantendo 100% de *GPU Instancing*) e desenha os padrões no **Fragment Shader** usando apenas o vetor unitário local $\hat{p} = \text{normalize}(P_{\text{local}})$:

```wgsl
// ============================================================================
// UNIFORMS POR INSTÂNCIA / BOLA (Alinhado com BallGpuDeformation)
// ============================================================================
struct BallShaderUniforms {
    // Até 4 planos de contato no espaço do mundo: xyz = normal, w = h = R - delta
    contact_planes: array<vec4<f32>, 4>,
    // x = radius (R), y = category_id (0..10), z = bulge_factor (nu ~ 0.35), w = is_dented
    ball_params: vec4<f32>,
    base_color: vec4<f32>,
    seam_color: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> ball: BallShaderUniforms;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) local_unit_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
};

// ============================================================================
// 1. VERTEX SHADER: DEFORMAÇÃO MULTIDIRECIONAL (SQUASH + BULGE POISSON)
// ============================================================================
fn deform_ball_vertex(world_offset_from_center: vec3<f32>) -> vec3<f32> {
    var v = world_offset_from_center;
    let r = ball.ball_params.x;
    let bulge_nu = ball.ball_params.z;

    for (var i = 0u; i < 4u; i = i + 1u) {
        let plane = ball.contact_planes[i];
        let n = plane.xyz;
        let h = plane.w; // h = R - delta

        if (h < r - 0.0001) {
            // Distância projetada na direção da superfície de contato (-n)
            let d = dot(v, -n);
            if (d > h) {
                let penet = d - h;
                // Achata o vértice exatamente no plano de contato
                v = v + n * penet;
                // Expansão lateral (efeito Poisson / Bulge) preservando volume aparente
                let tangent_vec = v - (-n) * dot(v, -n);
                let t_len = length(tangent_vec);
                if (t_len > 0.0001) {
                    v = v + (tangent_vec / t_len) * (penet * bulge_nu);
                }
            }
        }
    }
    return v;
}

// ============================================================================
// 2. FRAGMENT SHADER: TEXTURAS PROCEDURAIS 3D SEM COSTURA UV
// ============================================================================
fn basketball_8_panels_sdf(p: vec3<f32>) -> f32 {
    // 2 planos meridianos ortogonais + curva oval característica do basquete
    let d_equator = abs(p.y);
    let d_meridian = abs(p.x);
    let oval = abs(abs(p.z) - 0.42 - 0.35 * p.x * p.x);
    let d_seam = min(min(d_equator, d_meridian), oval);
    return smoothstep(0.012, 0.020, d_seam);
}

fn tennis_baseball_seam_sdf(p: vec3<f32>, width: f32) -> f32 {
    // Curva paramétrica de esfera em sela (equação implícita: x^2 - y^2 = k * z)
    let curve = abs(p.x * p.x - p.y * p.y - 0.85 * p.z);
    return smoothstep(width, width + 0.015, curve);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // Vetor unitário cravado na superfície da esfera no espaço do objeto (Gira com Transform.rotation!)
    let p = normalize(in.local_unit_pos);
    let category_id = u32(ball.ball_params.y + 0.5);

    var mask = 1.0;
    if (category_id == 2u) {
        // Basquete: 8 gomos + canais pretos
        mask = basketball_8_panels_sdf(p);
    } else if (category_id == 5u || category_id == 8u || category_id == 9u) {
        // Tênis, Beisebol ou Softbol: costura em sela
        mask = tennis_baseball_seam_sdf(p, 0.035);
    }

    let color = mix(ball.seam_color.rgb, ball.base_color.rgb, mask);
    return vec4<f32>(color, 1.0);
}
```

---

## 4. Suíte de Testes de Validação e Calibração Física (`#[cfg(test)]`)

Abaixo estão os testes automatizados prontos para rodar com `cargo test`, validando os 4 benchmarks obrigatórios (Queda Vertical / COR, Impacto Oblíquo com Reversão de Spin da Superball, Voo Aerodinâmico Magnus/Reverse-Magnus/Flambagem de Ping-Pong e Chute Excêntrico com Braço de Alavanca $\vec{b}$) sobre as **11 bolas canônicas**:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    /// TESTE 1: Queda livre vertical de 2.54m (100 polegadas) ou 1.80m para todas as 11 bolas canônicas
    #[test]
    fn test_all_11_balls_vertical_drop_rebound() {
        let env = FluidEnvironment {
            air_density: 0.0, // Vácuo para isolar puramente o COR mecânico de impacto
            ..Default::default()
        };
        let drop_height = 1.80; // 1.80 m
        let impact_speed = (2.0 * 9.80665 * drop_height).sqrt(); // ~5.94 m/s

        for (idx, profile) in ALL_CANONICAL_BALLS.iter().enumerate() {
            let mut kin = BallKinematics::new(
                DVec3::new(0.0, profile.radius, 0.0),
                DVec3::new(0.0, -impact_speed, 0.0),
                DVec3::ZERO,
            );
            let mut cond = BallCondition::from_profile(idx, 42);
            let mut gpu = BallGpuDeformation::default();

            let e_n = compute_effective_cor(profile, &cond, &SURFACE_RIGID_CONCRETE, impact_speed);
            resolve_oblique_impact(
                profile,
                &mut kin,
                &mut cond,
                &mut gpu,
                DVec3::Y,
                DVec3::new(0.0, -profile.radius, 0.0),
                DVec3::ZERO,
                0.0,
                e_n,
                profile.static_friction_base,
                profile.kinetic_friction_base,
                profile.tangential_restitution,
            );

            let rebound_height = (kin.vel.y * kin.vel.y) / (2.0 * env.gravity.y.abs());
            let expected_height = drop_height * e_n * e_n;
            assert!(
                (rebound_height - expected_height).abs() < 1e-4,
                "Falha na bola {}: altura obtida = {:.4}m, esperada = {:.4}m",
                profile.name,
                rebound_height,
                expected_height
            );
            // Verifica que o Futsal (espuma PU) quica substancialmente menos que o Futebol de Campo e a Superball
            if profile.category == BallCategory::Futsal {
                assert!(rebound_height >= 0.50 && rebound_height <= 0.72);
            }
            if profile.category == BallCategory::SuperBall {
                assert!(rebound_height >= 1.35);
            }
        }
    }

    /// TESTE 2: Impacto oblíquo da Superball (Reversão de Spin por alta restituição tangencial e_x = 0.60)
    #[test]
    fn test_superball_tangential_grip_and_spin_reversal() {
        let profile = &CANONICAL_SUPERBALL;
        let mut kin = BallKinematics::new(
            DVec3::new(0.0, profile.radius, 0.0),
            DVec3::new(4.0, -6.0, 0.0),
            DVec3::new(0.0, 0.0, 120.0), // Backspin forte entrando no piso
        );
        let mut cond = BallCondition::from_profile(10, 7);
        let mut gpu = BallGpuDeformation::default();

        let e_n = compute_effective_cor(profile, &cond, &SURFACE_RIGID_CONCRETE, 6.0);
        resolve_oblique_impact(
            profile,
            &mut kin,
            &mut cond,
            &mut gpu,
            DVec3::Y,
            DVec3::new(0.0, -profile.radius, 0.0),
            DVec3::ZERO,
            0.0,
            e_n,
            profile.static_friction_base,
            profile.kinetic_friction_base,
            profile.tangential_restitution,
        );

        // O sinal de omega.z deve inverter após o quique devido ao bite elástico tangencial!
        assert!(
            kin.omega.z < 0.0,
            "Superball deveria inverter o sentido do spin no quique, mas omega.z = {}",
            kin.omega.z
        );
    }

    /// TESTE 3: Chute Excêntrico (Trivela) - Força Normal fora de centro gera Spin lateral mesmo sem atrito!
    #[test]
    fn test_eccentric_kick_lever_arm_normal_torque() {
        let profile = &CANONICAL_FOOTBALL;
        let mut kin = BallKinematics::new(DVec3::new(0.0, 0.11, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond = BallCondition::from_profile(0, 99);
        let mut gpu = BallGpuDeformation::default();

        // Ponto de contato deslocado 5 cm para a direita (+X), mas o pé bate para a frente (+Z)
        // com uma normal inclinada que NÃO passa pelo centro da bola!
        let striker = ArticulatedStriker {
            contact_point_world: DVec3::new(0.05, 0.11, -0.098),
            striker_normal_world: DVec3::new(0.0, 0.15, 0.988).normalize_or_zero(),
            striker_velocity: DVec3::new(0.0, 3.0, 26.0),
            effective_mass_kg: 2.4, // Perna adulta firme
            joint_stiffness: 0.90,  // Tornozelo travado
            anatomical_cor_factor: 1.0,
            surface_friction: 0.0,  // Zero atrito para provar que b x J_n sozinho gera spin!
            tangential_restitution: 0.0,
        };

        apply_articulated_strike(profile, &mut kin, &mut cond, &mut gpu, &striker);

        assert!(kin.vel.z > 20.0, "Velocidade de lançamento insuficiente: {}", kin.vel.z);
        assert!(
            kin.omega.y.abs() > 15.0,
            "Torque normal excêntrico (b x J_n) deveria gerar forte sidespin mesmo com mu = 0, mas omega.y = {}",
            kin.omega.y
        );
    }

    /// TESTE 4: Flambagem Plástica (Amassado) da Bola de Ping-Pong em Impacto Violento
    #[test]
    fn test_pingpong_shell_buckling_dent() {
        let profile = &CANONICAL_PINGPONG;
        let mut kin = BallKinematics::new(
            DVec3::new(0.0, profile.radius, 0.0),
            DVec3::new(0.0, -28.0, 0.0), // Smash violento direto contra parede rígida
            DVec3::ZERO,
        );
        let mut cond = BallCondition::from_profile(6, 123);
        let mut gpu = BallGpuDeformation::default();

        let e_n = compute_effective_cor(profile, &cond, &SURFACE_RIGID_CONCRETE, 28.0);
        resolve_oblique_impact(
            profile,
            &mut kin,
            &mut cond,
            &mut gpu,
            DVec3::Y,
            DVec3::new(0.0, -profile.radius, 0.0),
            DVec3::ZERO,
            0.0,
            e_n,
            profile.static_friction_base,
            profile.kinetic_friction_base,
            profile.tangential_restitution,
        );

        assert!(
            cond.is_dented,
            "Bola de Ping-Pong deveria sofrer flambagem (is_dented = true) após impacto de 28 m/s contra concreto!"
        );
    }
}
```



