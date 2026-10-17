# 01 — Constantes

Tudo em SI. A coluna "Nome sugerido" é o identificador que a constante terá no código.

## 1. Constantes físicas fixas (não mudam)
| Grandeza | Valor | Unidade | Nome sugerido | Fonte / observação |
|---|---|---|---|---|
| Gravidade padrão | **9,80665** | m/s² | `G_PADRAO` | ✔ valor convencional exato (CGPM 1901). A gravidade real varia de 9,78 (equador) a 9,83 (polos). Ver §3 |
| Pressão atmosférica padrão | **101 325** | Pa | `P_ATM` | ✔ exato por definição |
| Constante do ar seco | **287,05** | J/(kg·K) | `R_AR` | ✔ (R universal / massa molar do ar) |
| Razão de calores específicos do ar | **1,4** | — | `GAMMA_AR` | ✔ (gás diatômico) |
| Zero absoluto | 273,15 | K | `KELVIN_0C` | ✔ exato |
| π | 3,14159265358979 | — | `std::f64::consts::PI` | já existe no Rust |
| Número de ouro φ | 1,6180339887 | — | `PHI` | usado na geometria do icosaedro |

## 2. Ar da sala (padrão: 20 °C, 1 atm, seco)
| Grandeza | Valor | Unidade | Nome sugerido | Observação |
|---|---|---|---|---|
| Temperatura | 293,15 | K | `T_AR_PADRAO` | ajustável (slider de temperatura) |
| Densidade do ar | **1,204** | kg/m³ | `RHO_AR_PADRAO` | ar seco ideal a 20 °C e 101 325 Pa, calculada por `p/(R·T)`. P64 também cita 1,21 kg/m³ a 20 °C (aproximação de fonte) e 1,225 kg/m³ a 15 °C; condições não são intercambiáveis. Recalcular se T, p ou umidade mudarem. |
| Viscosidade dinâmica | **1,81·10⁻⁵** | Pa·s | `MU_AR` | ✔ a 20 °C |
| Viscosidade cinemática | 1,50·10⁻⁵ | m²/s | derivada | ✔ μ/ρ |

## 3. Opções de gravidade (diversão e didática)
| Lugar | g (m/s²) | Observação |
|---|---|---|
| Padrão | 9,80665 | default |
| Equador / polos | 9,780 / 9,832 | ✔ |
| Lua | 1,62 | ✔ (sem ar) |
| Marte | 3,72 | ✔ (ar com ~1 % da densidade terrestre) |

## 4. Geometria da sala
| Grandeza | Valor | Unidade | Nome sugerido |
|---|---|---|---|
| Aresta da sala | 3,0 | m | `SALA_L` |
| Origem | centro do piso | — | — |
| Eixo vertical | +Y (como no Bevy) | — | — |
| Planos (normal para dentro, d) | piso (0,1,0), 0 · teto (0,−1,0), −3 · paredes ±x e ±z, −1,5 | — | `PLANOS_SALA` |

## 5. Constantes numéricas do simulador
| Grandeza | Valor | Nome sugerido | Por quê |
|---|---|---|---|
| Passo físico base | 0,001 s (1 kHz) | `DT_BASE` | voo preciso ([02_formulas](02_formulas.md) F61) |
| Passos por contato (mínimo) | 20 | `PASSOS_POR_CONTATO` | precisão do e numérico |
| Menor passo permitido | 1·10⁻⁵ s | `DT_MIN` | trava de segurança (a bola-pula e o golfe pedem ~30 µs) |
| Contatos simultâneos por bola | 4 | `MAX_CONTATOS` | canto da sala = 3 planos + 1 bola |
| Tipo numérico do estado físico | `f64` (`DVec3`, `DQuat`) | — | evita deriva; converte para `f32` só no desenho |
| Tolerância de energia (teste e = 1) | 0,1 % em 60 s | `TOL_ENERGIA` | teste do integrador |
| Câmera lenta mínima | 0,001× | `VEL_TEMPO_MIN` | um impacto de 9 ms vira 9 s |

## 6. Conversões (para a interface)
| De | Para SI |
|---|---|
| 1 bar | 100 000 Pa |
| 1 atm | 101 325 Pa |
| 1 psi | 6 894,76 Pa |
| 1 kgf/cm² | 98 066,5 Pa |
| 1 rpm | 0,104720 rad/s |
| 1 mph | 0,44704 m/s |
| 1 km/h | 0,277778 m/s |
| 1 polegada | 0,0254 m |
| 1 onça (oz) | 0,0283495 kg |
| 1 ft/s | 0,3048 m/s |
| °C → K | + 273,15 |
