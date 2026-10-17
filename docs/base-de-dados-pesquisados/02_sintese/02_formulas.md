# 02 — Fórmulas

Cada fórmula tem um código (F01, F02…) para ser citado no código Rust (`// F22 Hertz`).

**Status:**
- **USAR**: entra no núcleo da simulação;
- **OPÇÃO**: modelo alternativo selecionável;
- **TESTE**: só nos testes automáticos e na calibração;
- **NÃO USAR**: descartada (o motivo está na última seção).

Notação: `v`, `ω` são vetores; `·` é produto escalar; `×` é produto vetorial; `|v|` é o módulo. Detalhes e deduções estão em `docs/base-de-dados-pesquisados/01_fisica/` (a coluna "Doc" aponta o arquivo). Sínteses específicas da pesquisa 2 estão em `docs/segunda-pesquisa-bolas/temas-pesquisa/`.

## A. Dinâmica do corpo (módulo `corpo`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F01 | `m·dv/dt = ΣF` ; `dx/dt = v` | translação | USAR | 01 |
| F02 | `I·dω/dt = Στ` (esfera: I escalar) | rotação | USAR | 01 |
| F03 | `q ← normalize(q + ½·(0,ω)⊗q·dt)` | orientação (para girar os gomos) | USAR | 01 |
| F04a | maciça `α = 2/5` | inércia `I = α·m·R²` | USAR | 01 |
| F04b | casca grossa `α = 0,4·(1−k⁵)/(1−k³)`, `k = (R−t)/R` | inércia de bola oca | USAR | 01 |
| F04c | camadas `m = Σρᵢ(4/3)π(rᵢ³−rᵢ₋₁³)`, `I = Σρᵢ(8/15)π(rᵢ⁵−rᵢ₋₁⁵)` | tênis com feltro, golfe, beisebol | USAR | 01 |
| F05 | maciça `m = ρ·(4/3)πR³`; casca `m = ρ_c·(4/3)π(R³−(R−t)³) + m_ar` | massa derivada do material | USAR | 01 |
| F06 | `m_ar = p_abs·V_int/(R_AR·T)` | massa do ar interno | USAR | 01 |
| F07 | `E = ½mv² + ½Iω² + m·g·y` | HUD e teste de energia | USAR | 01 |

## B. Ar (módulo `aero`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F10 | `Re = ρ·|v|·D/μ` | regime do escoamento | USAR | 02 |
| F11 | `F_d = −½·ρ·C_d·A·|v|·v`, `A = πR²` | arrasto | USAR | 02 |
| F12a | `C_d(Re)`: tabela interpolada por bola | arrasto genérico | USAR | 02 |
| F12b | `C_d(v) = (a−b_min)/(1+e^((v−v_c)/v_s)) + b_min + (v−v_min)/(1+e^(−(v−v_min)/v_s))·(b_max−b_min)/(v_max−v_min)` | bolas de futebol de Copa (Kiratidis & Leinweber) | USAR (futebol) | 02 |
| F13 | `F_M = ½·ρ·A·C_L·|v|²·(ω̂ × v̂)` | efeito Magnus | USAR | 02 |
| F14a | `S = R·|ω|/|v|` | parâmetro de spin | USAR | 02 |
| F14b | futebol `C_L = 1,15·S^0,83` | Magnus no futebol | USAR | 02 |
| F14c | beisebol: `C_L = 1,5·S` (`S ≤ 0,1`); `0,09 + 0,6·S` (`S > 0,1`) | parametrização bilinear publicada para beisebol; não satura no segundo ramo | OPÇÃO (basebol; conferir domínio) | 02; [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md) |
| F14d | `C_L = 1/(2 + 1/S) = S/(1+2S)` | origem primária não localizada; não atribuir a Robinson, Watts–Ferrer ou Sawicki | NÃO USAR | [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md) |
| F14f | Robinson & Robinson Eq. (10): `C_L(ω)=0,319·[1−exp(−2,48·10⁻³·ω)]`, `ω` em rad/s | ajuste empírico baseado em dados de golfe/beisebol; não é lei universal em `S` | OPÇÃO (modelo/fonte específico) | 02; [P43](../../segunda-pesquisa-bolas/temas-pesquisa/P43.md) |
| F14e | Magnus invertido: C_L < 0 na janela da crise do arrasto, com pouco spin | efeito raro | OPÇÃO (v2) | 02 |
| F15a | `ω(t) = ω₀·e^(−t/τ_spin)` (aplicado por passo: `ω ← ω·e^(−dt/τ_spin)`) | perda de spin no ar | USAR | 02 |
| F15b | `τ_ar = −C_τ·ρ·R⁵·|ω|·ω` | perda de spin, forma física | OPÇÃO | 02 |
| F16 | `F_b = ρ·V·g` (para cima) | empuxo | USAR | 02 |
| F17 | `m_ad = ½·ρ·V` | massa adicionada | OPÇÃO (desligada) | 02 |
| F18 | `ρ_ar = p/(R_AR·T)` | ar em outra temperatura ou pressão | USAR | 01_const |

## C. Contato normal (módulo `contato`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F20 | plano `n̂·x = d`: `δ = R − (n̂·c − d)`; `δ̇ = −n̂·v`; contato se δ > 0 | detectar e medir compressão | USAR | 03 |
| F21 | `v_n' = −e·v_n` ; `J_n = (1+e)·m*·v_n` | contato instantâneo | OPÇÃO ("modo rápido") e TESTE | 03 |
| F22 | `F = (4/3)·E*·√R*·δ^1,5`, com `1/E* = Σ(1−ν²)/E`, `1/R* = 1/R₁ + 1/R₂` | maciças (Hertz) | USAR | 03 |
| F23 | `t_c ≈ 2,87·(m*²/(R*·E*²·v))^0,2` ; `δ_max = (15m*v²/(16E*√R*))^0,4` | calibrar E e conferir | TESTE | 03 |
| F24a | `F = k·δⁿ + χ·δⁿ·δ̇`, Flores: `χ = 8k(1−e)/(5·e·v⁻)` | dissipação (padrão) | USAR | 03 |
| F24b | Hunt–Crossley `χ = 3k(1−e)/(2v⁻)` ; Lankarani–Nikravesh `χ = 3k(1−e²)/(4v⁻)` | dissipação para e alto | OPÇÃO | 03 |
| F25 | mola linear: `ζ = −ln e/√(π² + ln² e)` ; `t_c = π/(ω_n√(1−ζ²))` ; sempre `F ≥ 0` | bolas de ar, fecho analítico | OPÇÃO e TESTE | 03 |
| F26 | histerese por potências: compressão `F = k·u^α`; expansão `F = F_max·(u/u_max)^β`, `β = (1+α)/e² − 1` | e exato sem "cola" | OPÇÃO | 03 |
| F27 | `e(v)` tabelado por bola, χ recalculado no início de cada contato | e que cai com a velocidade | USAR | 03, 09 |
| F28 | piso de quadra: `e_par = e_bola·f_e` | superfície menos rígida | USAR | 08 |

## D. Bola de ar: pressão e casca (módulo `contato::pressao`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F30 | `F_p = p_man(δ)·π·(2Rδ − δ²)` (≈ `2πR·p·δ`) | força do ar contra a parede | USAR | 04 |
| F31 | `V_cap = π·δ²·(3R − δ)/3` | volume perdido no achatamento | USAR | 04 |
| F32 | `p_abs(δ) = p_abs,0·(V₀/(V₀ − V_cap))^γ` | endurecimento adiabático | USAR | 04 |
| F33 | `p_abs ∝ T` (volume fixo) | bola fria ou quente | USAR | 04 |
| F34 | Reissner `k_s = 4·E·t²/(R·√(3(1−ν²)))` (δ ≲ t) | rigidez da casca, pequena deformação | USAR | 04 |
| F35 | Fórmula de Pogorelov transcrita na pesquisa 1 | expressão e atribuição não confirmadas pelas respostas/fontes da pesquisa 2; não assumir continuidade com Reissner | NÃO USAR até localizar e conferir a fonte primária | 04; pendência P31 |
| F36 | `F_n = F_p + F_casca + (χ_gás + χ_casca)·δ·δ̇`, com F_n ≥ 0 | modelo completo da bola de ar | USAR | 04 |
| F37 | `τ = p·R²/(4√(κY))`, `κ = E·t³/(12(1−ν²))`, `Y = E·t` | qual mecanismo domina (pressão ou casca) | TESTE | 04 |
| F38 | Vella et al. (2012): `k₁=(4πB/ℓ_b²)·√(τ²−1)/atanh(√(1−τ⁻²))` (`τ>1`); ramo real para `0<τ<1`: `k₁=(4πB/ℓ_b²)·√(1−τ²)/atan(√(τ⁻²−1))` | rigidez inicial de indentação quase-estática localizada em casca esférica pressurizada; não é lei universal de compressão de bola entre placas | TESTE (somente dentro das hipóteses) | 04; [P30](../../segunda-pesquisa-bolas/temas-pesquisa/P30.md) |
| F39 | Couturier et al. Eq. (29): `F=ε·Y·h·k₁·w₀`, `K_local=ε·Y·h·k₁` | contato pequeno e quase-estático de casca com indentador esférico; plano é limite `R_o→∞`; `w₀` é deslocamento local por contato | TESTE (modelo local, não impacto) | [P32](../../segunda-pesquisa-bolas/temas-pesquisa/P32.md) |

## E. Atrito, spin e rolamento (módulo `atrito`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F40 | `v_c = v + ω × (−R·n̂)` ; `u` = parte tangencial | deslize no contato | USAR | 05 |
| F41 | `m_t = m·α/(1+α)` | massa efetiva tangencial | USAR | 05 |
| F42 | `J_t = −m_t·(1+e_x)·u`, limitado a `μ·J_n` (Coulomb) | quique com atrito e spin (v1) | USAR | 05 |
| F43 | 2D: `v⁺ = [(1−αe_x)v + α(1+e_x)Rω]/(1+α)` ; `Rω⁺ = [(1+e_x)v + (α−e_x)Rω]/(1+α)` | conferência analítica | TESTE | 05 |
| F44 | Mindlin: `F_t = −min(μF_n, k_t·|ξ| + c_t·|u|)`, `k_t/k_n = 2(1−ν)/(2−ν)` (= 2/3) | atrito contínuo (v2) | OPÇÃO | 05 |
| F45 | `F_rol = −μ_r·F_n·v̂_t` ; `μ_r(p) = μ_r,0·(p₀/p)^α_r` | rolamento; bola murcha rola pior | USAR | 05 |
| F46 | `τ_giro = −μ_giro·F_n·a·sinal(ω·n̂)·n̂`, `a = √(2Rδ − δ²)` | pião no chão | USAR | 05 |
| F47 | deslizar → rolar: `t = |u₀|·α/(μg(1+α))`, `v_f = (v₀ + αRω₀)/(1+α)` | conferência | TESTE | 05 |
| F48 | desliza o impacto todo se `μ < [α/(1+α)]·cot θ/(1+e)` | conferência | TESTE | 05 |

## F. Bola contra bola (módulo `colisao`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F50 | `n̂ = (c₂−c₁)/|c₂−c₁|` ; `δ = R₁+R₂−d` ; `m* = m₁m₂/(m₁+m₂)` ; `R* = R₁R₂/(R₁+R₂)` | geometria do par | USAR | 06 |
| F51 | bolas de ar em série: `k = k₁k₂/(k₁+k₂)`, `δ₁ = δ·k₂/(k₁+k₂)` | divisão da deformação | USAR | 06 |
| F52 | `1/m_t = 1/m₁ + 1/m₂ + R₁²/I₁ + R₂²/I₂` | atrito no par | USAR | 06 |
| F53 | caso vertical, colisões sequenciais ideais: para o caso publicado de restituição unitária, `v_cima=(3−μ)/(1+μ)·v₀`, `μ=m/M`; no limite `μ→0`, `v_cima→3v₀` | comparação teórica; bolas reais exigem contatos/deformações e coeficientes específicos | TESTE | 06; [P52](../../segunda-pesquisa-bolas/temas-pesquisa/P52.md) |
| F54 | Kajiyama Eqs. (7)–(10), `e=1`: `v_x=4v₀ sinθ cosθ/(1+μ)`, `v_y=4v₀ sin²θ/(1+μ)−v₀`; bola inferior: `V_x=−4μv₀ sinθ cosθ/(1+μ)`, `V_y=v₀−4μv₀ sin²θ/(1+μ)` | colisão oblíqua ideal; máximo `θ≈63,2°`, `|v|≈2,72v₀`, alcance adimensional 7,04 no limite `μ→0`; generalização para `e≠1` é derivada, não publicada por Kajiyama | TESTE (modelo ideal publicado) | [P52](../../segunda-pesquisa-bolas/temas-pesquisa/P52.md) |

## G. Integração e detecção (módulo `solver`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F60 | Euler semi-implícito: `v += a·dt` e só depois `x += v·dt` | integrador padrão | USAR | 07 |
| F61 | `dt_contato = min(DT_BASE, t_c/20)`, com `t_c ≈ π√(m/k)` estimado | sub-passos adaptativos | USAR | 07 |
| F62 | esfera–plano: `t* = (R − (n̂·x − d))/(n̂·v)` se `n̂·v < 0` | não atravessar parede | USAR | 07 |
| F63 | esfera–esfera: `a t² + 2b t + c = 0`, com `a = Δv·Δv`, `b = Δx·Δv`, `c = |Δx|² − (R₁+R₂)²` | não atravessar bola | USAR | 07 |
| F64 | desenho: `x_desenho = lerp(x_anterior, x_atual, fração)` | sem tremedeira | USAR | 07 |
| F65 | Velocity Verlet / RK4 | comparação de precisão | TESTE | 07 |

## H. Lançamento (módulo `lancamento`)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F70 | duas rodas ideal: `v₀ ≈ (V₁+V₂)/2` ; `ω₀ ≈ (V₁−V₂)/(2R)` | cinemática sem perdas; eficiências precisam de dado publicado específico do lançador | OPÇÃO (ideal) | 11 |
| F71 | chute: `v_bola = (1+e)·M_ef/(M_ef+m)·v_pé` | chute | USAR | 11 |
| F72 | `M_ef = M/(1 + M·b²/I_cm)` | massa efetiva da raquete ou taco | USAR | 11 |
| F73 | `e_A = (e·M_ef − m)/(M_ef + m)` ; `v_saída = e_A·v_entrada + (1+e_A)·v_impl` | rebatida | USAR | 11 |
| F74 | `smash = (1+e)/(1 + m/M)` | conferência do golfe (1,488) | TESTE | 11 |

## I. Medição e calibração (módulo `calibracao` e testes)
| ID | Fórmula | Para quê | Status |
|---|---|---|---|
| F80 | `v = √(2gh)` ; `t = √(2h/g)` | queda livre | TESTE |
| F81 | `e = √(h₂/h₁) = Δt₂/Δt₁` | e a partir de altura ou de som | TESTE |
| F82 | `v(t) = v_t·tanh(gt/v_t)` ; `v(h) = v_t·√(1 − e^(−2gh/v_t²))` | queda com arrasto | TESTE |
| F83 | `v_t = √(2mg/(ρ·C_d·A))` | velocidade terminal | TESTE |
| F84 | `h = g·T²/8` ; FIFA: `H(cm) = 1,23·(T − 0,025)²·100` | quique pelo tempo entre impactos | TESTE |
| F85 | `k = π²·m/t_c²` | rigidez a partir do t_c medido | TESTE |
| F86 | Gent: `E(MPa) = 0,0981·(56 + 7,62336·S)/(0,137505·(254 − 2,54·S))` (S = Shore A) | E a partir da dureza | TESTE |
| F87 | `t = m/(ρ·4πR²)` | espessura de casca fina a partir da massa | TESTE |

## J. Visual (shaders e malha)
| ID | Fórmula | Para quê | Status | Doc |
|---|---|---|---|---|
| F90 | icosaedro: permutações cíclicas de (0, ±1, ±φ); dodecaedro: (±1,±1,±1) e (0, ±φ, ±1/φ) | base dos padrões | USAR | 10 |
| F91 | futebol clássico: face = `argmax (n̂ᵢ·p)/dᵢ`, `d_p/d_h = 1,0266` | gomos pentágono/hexágono | USAR | 10 |
| F92 | costura: `x = a cos t + b cos 3t`, `y = a sen t − b sen 3t`, `z = 2√(ab)·sen 2t`, raio `a+b` | tênis e beisebol | USAR | 10 |
| F93 | Fibonacci: `z_k = 1 − (2k+1)/N`, `θ_k = k·π(3 − √5)` | covinhas do golfe (N = 388) | USAR | 10 |
| F94 | achatamento: se `s = x·(−n̂) > R − δ`, projetar no plano | deformação visual | USAR | 10 |
| F95 | estufamento da maciça: `R' ≈ R·(1 + δ²/(4R²))` | conservar volume | USAR | 10 |
| F96 | fBm: `Σ gainⁱ·ruído(2ⁱ·x)` ; Worley | texturas procedurais | USAR | 10 |
| F97 | linha: `1 − smoothstep(w − fw, w + fw, dist)`, `fw = fwidth(dist)` | linhas sem serrilhado | USAR | 10 |

## K. NÃO USAR (e por quê)
| O quê | Motivo |
|---|---|
| Euler explícito (`x += v·dt` antes de atualizar v) | ganha energia e explode |
| Reissner "sem o 1/R" (pesquisa 2) | erro de unidade |
| `k₁ = 8√(κY)·√(1+τ²)` (pesquisas 2 e 4) | não reproduz o limite de alta pressão |
| Equação final de Georgallas & Landry como foi transcrita | impossível (lado esquerdo ≤ 1, direito ~13) |
| Fórmula do "foguete" basquete + tênis da pesquisa 6 | dá 2·v₀ no limite, não 3·v₀ |
| Kajiyama com `4(1+e)` | velocidade de saída impossível (> 6·v₀) |
| `C_L=1/(2+1/S)` como lei universal ou atribuída aos autores citados em P43 | fonte primária não localizada; não usar como lei confirmada |
| Qualquer e > 1 em quique normal | viola a energia |
| Mola linear sem `F ≥ 0` | cria força de "cola" na separação |
