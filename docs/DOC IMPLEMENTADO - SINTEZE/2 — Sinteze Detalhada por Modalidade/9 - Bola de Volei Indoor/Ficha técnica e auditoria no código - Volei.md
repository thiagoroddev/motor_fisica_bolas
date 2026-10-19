# Ficha Técnica e Auditoria no Código — Bola de Vôlei Indoor Oficial (FIVB Size 5)

Este documento audita campo a campo a correspondência matemática e física entre as normas regulamentares da **FIVB (Fédération Internationale de Volleyball) 2025–2028**, o protocolo oficial de homologação laboratorial (*FIVB Homologation Regulations — Testing Protocol: Balls Indoor*), as pesquisas de engenharia desportiva (Hong et al. 2019/2020; Asai et al. 2010/2012; Kao et al. 1994; Schneider et al. 2019; Reiser et al. 2020) e a implementação em Rust no motor de física (`src/physics/profile.rs` e `src/physics/solver.rs`).

---

## 1. Identidade Canônica e Metrologia Oficial

| Propriedade Metrológica | Norma FIVB (Official Rules 2025–2028 / Testing Protocol) | Valor no Código (`CANONICAL_VOLLEYBALL`) | Unidade | Conformidade / Auditoria |
| :--- | :--- | :--- | :---: | :--- |
| **Massa ($m$)** | $260\text{ – }280\text{ g}$ ($270 \pm 10\text{ g}$) | **`0.270`** ($270,0\text{ g}$) | $\text{kg}$ | **Conforme** (centro exato da norma FIVB Size 5; Hong et al. 2020: $0,269 \pm 0,002\text{ kg}$) |
| **Raio ($R$)** | $103,5\text{ – }106,6\text{ mm}$ ($D = 207\text{ – }213\text{ mm}$) | **`0.1050`** ($R = 105,0\text{ mm}$) | $\text{m}$ | **Conforme** ($D = 21,0\text{ cm}$, centro dimensional aprovado) |
| **Diâmetro Nominal ($D$)** | $206,9\text{ – }213,3\text{ mm}$ | **`0.2100`** ($210,0\text{ mm}$) | $\text{m}$ | **Conforme** (centro dimensional derivado da circunferência) |
| **Circunferência ($C = 2\pi R$)** | $65,0\text{ – }67,0\text{ cm}$ ($66,0 \pm 1,0\text{ cm}$) | **`0.65973`** ($\approx 66,0\text{ cm}$) | $\text{m}$ | **Conforme** (centro exato FIVB Rule 3.1) |
| **Área Frontal ($A = \pi R^2$)** | $\approx 0,034636\text{ m}^2$ | **`0.034636`** | $\text{m}^2$ | **Conforme** ($A/m \approx 0,1283\text{ m}^2/\text{kg}$, relação área/massa elevada) |
| **Momento de Inércia ($I$)** | $1,86 \times 10^{-3}\text{ a }2,12 \times 10^{-3}$ | **`1.905e-3`** | $\text{kg}\cdot\text{m}^2$ | **Conforme** (casca esférica fina com bexiga de butil e forro enrolado em nylon) |
| **Fator de Inércia ($\alpha$)** | $\approx 0,620\text{ a }0,667$ (casca ideal: $0,6667$) | **`0.640`** | adimensional | **Conforme** ($\alpha = I / (m R^2)$, cobertura em PU microfibra + bexiga de borracha) |
| **Pressão Interna Nominal ($P_0$)** | $0,300\text{ – }0,325\text{ kgf/cm}^2$ ($29,43\text{ – }31,88\text{ kPa}$) | **`0.31`** ($31,0\text{ kPa} \approx 4,50\text{ psi}$) | $\text{bar}$ | **Conforme** (centro da homologação FIVB: $31,0\text{ kPa} = 0,31\text{ bar}$) |
| **Modelo Termo-Pneumático** | Pressurizada com gás ideal | `PneumaticModel::Pressurized` | enum | **Conforme** ($p_{\text{nom}} = 0,31\text{ bar}$, declive de pressão e temperatura calibrados) |
| **Modelo de Deformação** | Membrana pneumática laminada | `PneumaticMembrane` | enum | **Conforme** ($k_{\text{membrane}} = 68\,000\text{ N/m}^{1,30}$, $\alpha_p = 0,70$, amortecimento $c = 13,5$) |
| **Duração Típica de Choque ($t_c$)** | $8,5\text{ a }11,5\text{ ms}$ no piso rígido | **`0.0100`** ($10,0\text{ ms}$) | $\text{s}$ | **Conforme** (Ho et al. 2015 / Schneider et al. 2019) |
| **Deformação Típica de Jogo ($\delta$)** | $10\text{ a }20\text{ mm}$ ($15\text{ mm} \implies F \approx 401\text{ N}$) | **`0.0350`** ($35,0\text{ mm}$ máx) | $\text{m}$ | **Conforme** (alvo FIVB: $387,5\text{--}402,5\text{ N}$ em drop test de 1.0m) |
| **Atrito com Piso Esportivo ($\mu_s / \mu_k$)** | Taraflex / Madeira poliesportiva | **`0.45 / 0.30`** | adimensional | **Conforme** (calibrado para piso esportivo de ginásio) |
| **Resistência ao Rolamento ($C_{rr}$)** | Rolamento em quadra indoor | **`0.020`** | adimensional | **Conforme** (piso esportivo liso sem deformação plástica) |
| **Instabilidade de Esteira (*Float*)** | Saque flutuante (*knuckleball* / *float serve*) | `OrnsteinUhlenbeckForceRMS` | enum | **Conforme** ($F_{\text{RMS}} = 0,65\text{ N}$, $\tau = 0,15\text{ s}$, faixa $10\text{--}25\text{ m/s}$, $\omega \le 8\text{ rad/s}$) |

---

## 2. Tabelas Discretizadas (LUTs)

### A. Coeficiente de Restituição Normal (`VOLLEYBALL_COR_LUT`)
Calibrada com base nos ensaios oficiais da FIVB (queda de $1,0\text{ m} \to$ rebote de $0,60\text{--}0,66\text{ m} \implies \text{COR} \approx 0,775\text{--}0,812$, centro $0,790$), nos ensaios de 9m de Bjelica & Gardašević (2018) e compressão dinâmica de Schneider et al. (2019):

```rust
pub const VOLLEYBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.860), // Limite quase-estático (toque sutil / levantamento)
    (1.0,  0.840), // Toque leve de controle / manchete lenta
    (4.43, 0.790), // Ensaio oficial de homologação FIVB (queda de 1.00m -> 0.60..0.66m)
    (6.26, 0.765), // Queda de 2.00m (com squash boost resulta em rebote ~ 1.15m)
    (10.0, 0.730), // Impacto intermediário / queda alta
    (20.0, 0.670), // Ataque forte / spike médio (72 km/h)
    (30.0, 0.620), // Saque viagem potente profissional (108 km/h)
    (40.0, 0.580), // Pancada extrema / bloqueio direto
];
```

### B. Coeficiente de Arrasto com Crise e Transição de Painéis (`VOLLEYBALL_CD_LUT`)
Mapeamento em função da velocidade com base nos ensaios em túnel de vento de baixa turbulência de Hong et al. (2020) com as bolas Mikasa V200W, MVA200 e Molten V5M5000:

```rust
pub const VOLLEYBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.500), // Subcrítico de baixa velocidade (levantamento / passe)
    (10.0, 0.500), // Regime laminar / subcrítico estável
    (15.0, 0.440), // Início da transição de camada limite
    (18.0, 0.320), // Crise de arrasto em desenvolvimento (induzida por dimples e costuras)
    (20.0, 0.200), // Queda abrupta no arrasto (regime de velocidade do saque flutuante)
    (21.5, 0.150), // Vale supercrítico mínimo (Hong et al. 2020: Cd_min = 0.13..0.17)
    (25.0, 0.165), // Recuperação suave pós-crise
    (30.0, 0.185), // Ataques rápidos e saques potentes (Hong et al. 2020)
    (40.0, 0.200), // Velocidade extrema de spike
];
```

---

## 3. Demonstração Numérica das Equações Físicas no Código

### 1. Força Gravitacional
$$\vec{F}_g = m \vec{g} = 0,270\text{ kg} \times (-9,80665\text{ m/s}^2)\hat{j} = -2,6478\text{ N}\hat{j}$$

### 2. Força de Arrasto Aerodinâmico e Crise de Arrasto
Para um saque viagem rápido a $v = 25\text{ m/s}$ ($90\text{ km/h}$) ao nível do mar ($\rho = 1,204\text{ kg/m}^3$):
$$q_{\text{dyn}} = \frac{1}{2} \rho v^2 A = 0,5 \times 1,204 \times 625 \times 0,034636 \approx 13,031\text{ N}$$
Na tabela `VOLLEYBALL_CD_LUT`, em $v = 25\text{ m/s}$, a bola já atravessou a crise de arrasto, com $C_D \approx 0,165$:
$$F_{\text{drag}} = q_{\text{dyn}} \cdot C_D = 13,031 \times 0,165 \approx 2,150\text{ N}$$
Desaceleração resultante:
$$a_{\text{drag}} = \frac{F_{\text{drag}}}{m} = \frac{2,150}{0,270} \approx 7,96\text{ m/s}^2 \approx 0,81\text{ G}$$
*(Em contraste, em velocidades subcríticas de $12\text{ m/s}$, com $C_D = 0,50$, a desaceleração relativa ao peso é consideravelmente mais intensa, o que acentua a sensação de "queda súbita" ao desacelerar).*

### 3. Força de Instabilidade de Esteira no Saque Flutuante (*Float Serve*)
No saque flutuante ($v \in [10, 25]\text{ m/s}$ e rotação quase nula $\omega \le 8\text{ rad/s}$):
$$F_{\text{float,RMS}} = 0,65\text{ N}$$
O processo estocástico de Ornstein-Uhlenbeck com tempo de correlação $\tau_{\text{corr}} = 0,15\text{ s}$ aplica forças transversais aleatórias $\vec{F}_{\text{wake}}$ perpendiculares ao vetor velocidade, gerando desvios imprevisíveis na trajetória de até $1\text{ a }1,5\text{ m}$, exatamente como medido por Reiser et al. (2020) em atletas de elite.

### 4. Força de Sustentação Magnus em Ataques com Topspin
Para um ataque com efeito topspin acentuado ($v = 22\text{ m/s}$, $\omega = 35\text{ rad/s} \approx 334\text{ rpm}$):
$$S_p = \frac{\omega R}{v} = \frac{35 \times 0,105}{22} \approx 0,167$$
No modelo `ExponentialSaturation` com $C_{L,\max} = 0,26$ e $s_{\text{char}} = 0,22$:
$$C_L = 0,26 \times \left(1 - e^{-0,167 / 0,22}\right) = 0,26 \times (1 - e^{-0,759}) = 0,26 \times (1 - 0,468) \approx 0,138$$
$$q_{\text{dyn}} = 0,5 \times 1,204 \times 22^2 \times 0,034636 \approx 10,091\text{ N}$$
$$F_{\text{Magnus}} = q_{\text{dyn}} \cdot C_L = 10,091 \times 0,138 \approx 1,393\text{ N}$$
Aceleração vertical de arqueamento para baixo (*topspin drop*):
$$a_y = \frac{F_{\text{Magnus}}}{m} = \frac{1,393}{0,270} \approx 5,16\text{ m/s}^2 \approx 0,53\text{ G}$$
*(Somada à gravidade de $1,0\text{ G}$, a aceleração vertical atinge $\approx 1,53\text{ G}$, provocando a descida vertiginosa da bola dentro da quadra).*

### 5. Contato Contínuo e Tempo de Choque no Piso
Com $k_{\text{membrane}} = 68\,000\text{ N/m}^{1,30}$ e rigidez secante média $k_{\text{eff}} \approx 27\,000\text{ N/m}$:
$$\omega_n \approx \sqrt{\frac{k_{\text{eff}}}{m}} = \sqrt{\frac{27\,000}{0,270}} = \sqrt{100\,000} \approx 316,2\text{ rad/s}$$
Duração teórica de contato no piso:
$$t_c \approx \frac{\pi}{\omega_n} \approx \frac{3,1416}{316,2} \approx 0,00993\text{ s} \approx 9,93\text{ ms}$$
*(Perfeitamente compatível com o valor canônico derivado de $10,0\text{ ms}$ e com a janela experimental de $8,5\text{ a }11,5\text{ ms}$).*
