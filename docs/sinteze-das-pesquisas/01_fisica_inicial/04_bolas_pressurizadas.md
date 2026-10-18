# 04 — Bolas pressurizadas: cheia ↔ murcha

> **Estado após pesquisa 2:** a expressão de grande indentação atribuída a Pogorelov e a junção automática Reissner→Pogorelov não estão confirmadas na fonte primária disponível; não tratá-las como validadas. Para os resultados localizados de indentação, usar as sínteses condicionadas de [P30](../../segunda-pesquisa-bolas/temas-pesquisa/P30.md) e [P32](../../segunda-pesquisa-bolas/temas-pesquisa/P32.md), e a lista de status em [02_formulas.md](../02_sintese/02_formulas.md). Esses trabalhos não validam, por si, impacto dinâmico de bola esportiva.

Bolas de ar (futebol, basquete, vôlei, tênis) e o pingue-pongue (ar à pressão ambiente) **não** seguem Hertz. Sua rigidez vem de duas fontes em paralelo:

```
F_n = F_pressão(δ; p) + F_casca(δ; E, t, ν) + F_dissipação
```
Quando a bola está cheia, domina a pressão; quando está murcha, domina a casca. O pingue-pongue fica só com a casca.

## 1. Força de pressão: a bola achata, e o ar empurra
Ao encostar num plano, a casca (quase inextensível) se dobra e forma um **disco plano de contato**. A força que o chão recebe é a pressão manométrica vezes a área desse disco (Cross 1999):

```
raio do disco      a² = 2Rδ − δ²           (geometria da calota)
área de contato    A_c = π(2Rδ − δ²) ≈ 2πRδ     (δ ≪ R)
F_pressão          = p_man(δ) · A_c
```
Com `p_man` constante, **`F ≈ 2πR·p_man·δ`**: uma mola **linear** de rigidez
```
k_p = 2π·R·p_man
```
Daí sai o comportamento cheia ↔ murcha: a rigidez é proporcional à pressão.

### Contas de sanidade
| Bola | R (m) | p_man | k_p (kN/m) | m (kg) | `t_c ≈ π√(m/k)` | t_c medido |
|---|---|---|---|---|---|---|
| futebol | 0,110 | 0,8 bar | 55,2 | 0,43 | **8,8 ms** | ~8–10 ms (Cross; Russell) |
| basquete | 0,121 | 0,55 bar | 41,8 | 0,60 | **11,9 ms** | ~10–12 ms ⚠ confirmar |
| vôlei | 0,105 | 0,30 bar | 20,2 | 0,27 | **11,5 ms** | ⚠ sem dado |
| tênis | 0,0335 | ~0,83 bar ⚠ | 17,5 (só ar) | 0,0577 | 5,7 ms | ~4–5 ms (a casca soma rigidez; ver §3) |

**Mesma bola de futebol, murchando** (mantida a casca; só a parte do ar):

| p_man | k_p | t_c | δ_max a 10 m/s |
|---|---|---|---|
| 1,1 bar | 75,9 kN/m | 7,5 ms | 2,4 cm |
| 0,8 bar | 55,2 kN/m | 8,8 ms | 2,8 cm |
| 0,4 bar | 27,6 kN/m | 12,4 ms | 3,9 cm |
| 0,1 bar | 6,9 kN/m | 24,8 ms | 7,9 cm (aqui a casca já domina) |

### Tempos de contato medidos (◐ pesquisa 3)
| Bola | Condição | t_c medido | Modelo deste projeto |
|---|---|---|---|
| Basquete | 0,55 bar, 6,34 m/s, piso rígido | 10,0–13,5 ms | 11,9 ms ✔ |
| Basquete | **0 bar** (vazia) | ~15 ms | a casca domina (o modelo só de ar daria ∞) |
| Vôlei | 20–60 kPa, 3,8–5,4 m/s, aço | 8,5–14,0 ms | 11,5 ms a 30 kPa ✔ |
| Futebol | 0,8 bar, 6,26 m/s, aço | 8,0–11,0 ms | 8,8 ms ✔ |
| Futebol | gramado sintético | 18–25 ms | — (o gramado é a mola) |
| Tênis | 2,95 m/s, latão (Cross 1999) | 5,75 ms | 4,8–5,7 ms ✔ |
| Tênis | ~30 m/s, rígido | ~4,0 ms | a rigidez cresce com a deformação (gás + casca) ✔ qualitativo |

O basquete vazio dura só ~15 ms (e não "infinito") e ainda devolve e ≈ 0,41. Isso prova que a **casca** sustenta a bola murcha, como previsto no §2.

### Correção 1: o ar é comprimido durante o impacto
A calota perdida reduz o volume interno, e a pressão sobe adiabaticamente (o impacto é rápido demais para trocar calor):
```
V_cap(δ) = π·δ²·(3R − δ) / 3
p_abs(δ) = p_abs,0 · ( V₀ / (V₀ − V_cap(δ)) )^γ          γ = 1,4
p_man(δ) = p_abs(δ) − p_atm
```
- Futebol a 0,8 bar com δ = 2,8 cm: `V_cap = 0,247 L` = 4,5 % de V₀, então p_abs sobe 6,6 % (181 → 193 kPa) e **p_man vai de 80 a 92 kPa (+15 %)**.
- O efeito é um **endurecimento progressivo**: a mola fica mais dura quanto mais amassa. Isso também encurta t_c. Entra no modelo.
- Para bola murcha, o efeito relativo é ainda maior, porque p_man₀ é pequeno e o mesmo ΔV representa uma fração maior.

### Correção 2: a temperatura muda a pressão (opcional)
A volume constante, `p_abs ∝ T`. Uma bola calibrada a 0,8 bar a 20 °C, levada a 0 °C, fica com p_abs = 181 325·273,15/293,15 = 169 kPa, isto é, **0,68 bar** de pressão manométrica. Bola gelada quica menos. Bom para uma "experiência" futura.

## 2. Casca: o que segura a bola murcha (e o pingue-pongue)
A casca resiste a ser dobrada. Há dois regimes (Vella et al. 2012):

### 2.1 Pequena deformação: Reissner (linear)
```
k_s = 4·E·t² / ( R · √(3(1 − ν²)) )         válido para δ ≲ t
```
- **Espessura da parede pelo peso** (não há valor publicado): uma casca de 2,7 g e R = 20 mm tem **t ≈ 0,51 mm** em ABS (ρ ≈ 1050 kg/m³) e ≈ 0,39 mm em celuloide (ρ ≈ 1375 kg/m³).
- **Módulo pelo tempo de contato medido**: com t = 0,51 mm, ν = 0,37 e t_c = 0,66–0,87 ms, Reissner dá **E ≈ 1,1–1,9 GPa**, compatível com ABS. Os 294 MPa da pesquisa 4 **não** batem (provavelmente vêm de microcápsulas poliméricas, outro material).
- Pingue-pongue (plástico ABS ou celuloide: E ≈ 2,2 GPa ⚠, ν ≈ 0,38, t ≈ 0,4 mm ⚠, R = 20 mm): **k_s ≈ 44 kN/m**, logo `t_c = π√(0,0027/44 000) ≈ 0,8 ms`.
  - ◐ **Medido**: 0,66–0,87 ms em base rígida, numa queda de 50 cm (3,13 m/s), e 1,3–1,8 ms numa raquete com borracha e esponja (relatório em [08](08_catalogo_bolas.md) §5). A previsão bate.
- A 2,4 m/s (queda do teste ITTF), `δ_max ≈ v·√(m/k) ≈ 0,6 mm`, da ordem de t: a bola está **no limite** do regime linear.
- **Limiar de flambagem**: a força máxima linear é `F = k·v·√(m/k) = v·√(k·m)`. A 5,5 m/s isso dá ≈ 60 N. ◐ Medido: a flambagem da calota começa perto de **5,5 m/s, com 40–60 N**. Bate também.
  - Acima disso a calota se inverte (Pogorelov, §2.2), a casca vibra em ~11 kHz e e passa a cair com v de forma não linear.

### 2.2 Grande deformação: Pogorelov (casca "afunda" e forma um anel)
Quando δ passa de algumas espessuras, a calota se inverte (flamba) e a força cresce só com √δ:
```
F ≈ C_P · E · t^(5/2) · δ^(1/2) / R          C_P = 3π·0,19 ≈ 1,79 (Pogorelov 1988)
(refinamentos: ≈ 1,85 com ν = 0,3 na normalização com (1−ν²); 1,744 em Gomez, Moulton & Vella 2016) ◐
```
- **Consequência física**: a rigidez **amolece** quando a deformação é grande. Uma cortada forte no pingue-pongue deforma muito mais do que uma mola linear preveria e perde mais energia; é por isso que e cai em impactos fortes.
- No modelo, a transição Reissner → Pogorelov acontece em `δ ≈ δ_*` (algumas espessuras), escolhida de forma que a força seja contínua.

### 2.3 Pressão + casca juntas (Vella et al. 2012)
Vella et al. analisam uma casca pressurizada sob **carga pontual**, isto é, um indentador pequeno. Atenção: isso **não** é o nosso caso, porque uma parede é uma **placa plana**. Grandezas da casca:
```
κ   = E·t³ / (12(1 − ν²))              rigidez de flexão (N·m)
Y   = E·t                               rigidez de estiramento (N/m)
p_c = 4√(κY)/R² = 2E/√(3(1−ν²))·(t/R)²  pressão crítica de flambagem clássica
τ   = p·R² / (4√(κY)) = p / p_c         pressão adimensional
σ₀  = p·R / (2t)                        pré-tensão de membrana (Laplace)
```
Resultados confirmados no texto do artigo:
- **Pequena indentação com τ ≪ 1**: `k₁ ≈ 8√(κY)/R`, idêntico a Reissner do §2.1. (O artigo escreve `8B/ℓ_b²`, com `ℓ_b = (κR²/Y)^(1/4)`, que dá o mesmo valor.)
- **Grande indentação com pressão dominante**: `F ≈ π·p·R·w₀`, com rigidez que só depende de p e R, não do material.
- **Curva completa** `k₁(τ)` (◐ pesquisa 4, revisada aqui). A pesquisa trouxe três definições de τ que **não concordam entre si** (uma tem erro de dimensão, outra um fator 2), e a forma "√(1+τ²)", que **não** reproduz o limite de alta pressão que ela mesma cita. A forma consistente com os dois limites do artigo é:
  - τ = p·R² / (4·√(κ·Y)) (igual a p/p_c);
  - para τ < 1: k₁ = (4π·κ/ℓ_b²)·√(1 − τ²)/arccos(τ);
  - para τ > 1: k₁ = (4π·κ/ℓ_b²)·√(τ² − 1)/arccosh(τ);
  - com τ = 0 isso dá 8√(κY)/R (Reissner) ✔; com τ ≫ 1 dá π·p·R/ln(2τ) ✔ (a forma citada na pesquisa como eq. 9).
  - ⚠ É uma reconstrução que satisfaz os dois limites. Confirmar no artigo.
- **Placa plana** (◐ Couturier, Vella & Boudaoud 2022, EPJ Plus): na compressão pequena, a rigidez é a mesma da ponta. Na compressão grande **entre duas placas** (deslocamento total w₀), F ≈ π·R·p·w₀.
  - Como entre duas placas cada contato comprime w₀/2, isso equivale a **2π·R·p por contato**, exatamente o modelo de área de contato do §1. ✔ Os dois resultados se reconciliam.

**Para a parede plana vale o modelo de área de contato do §1** (Cross): `F = p·π(2Rδ − δ²) ≈ 2πpRδ`. O resultado pontual de Vella (πpR) é da mesma ordem, metade do da placa, o que é coerente: a placa achata uma região maior.

**Para que serve τ no projeto**: dizer qual mecanismo domina.
- Futebol a 0,8 bar, com o laminado medido (◐ pesquisa 4: t = 5,5 mm, E ≈ 25 MPa, ν ≈ 0,45): τ ≈ **1,0**. A casca sozinha tem k ≈ 18 kN/m, contra 55 kN/m da pressão: cerca de 1/3. Pressão e casca têm peso **comparável**, e por isso a soma `F_pressão + F_casca` importa.
- A 0,2 bar, τ ≈ 0,4: domina a casca.
- Pingue-pongue: τ = 0 (só casca).

**Decisão da síntese atual:** a soma `F_pressão + F_casca` e a transição para Pogorelov são hipóteses antigas do projeto, não uma lei confirmada pelos estudos P30/P32. Para simulação, mantê-las desativadas ou explicitamente como modelo exploratório até obter fonte e validação compatíveis; não chamar a curva de Vella de validação de impacto.

## 3. Calibração da casca pelo ensaio de deformação (exemplo: tênis)
A ITF mede a **deformação para a frente** sob +80,07 N, aplicados depois de uma pré-carga de 15,57 N, entre duas placas: 0,56–0,74 cm (tipos 1–3, conforme a edição e o método). A leitura de retorno é obtida após um ciclo de carga definido; a diferença entre as leituras **não é uma medida direta de energia dissipada**. A energia perdida exige a curva força–deslocamento e a área do ciclo. Consulte o protocolo ITF e a auditoria em [09](09_validacao.md) antes de usar esses limites.
- Com duas placas há **dois contatos em série**, e a rigidez de um contato é o dobro: `k₁ ≈ 2·80,07/0,0065 ≈ 24,6 kN/m`.
- Desse valor, a pressão (70–90 kPa ◐) explica cerca de 17,5 kN/m, e **a casca de borracha soma cerca de 7 kN/m**.
- Previsão: `t_c ≈ π√(0,0577/24 600) ≈ 4,8 ms`, que **bate** com os ~4–5 ms medidos.

Esse cálculo cruzado é uma estimativa baseada nos dados publicados do ensaio ITF; não identifica sozinho os parâmetros do material. Rotule as hipóteses e não trate uma estimativa como propriedade confirmada da bola.

## 4. Restituição em função da pressão `e(p)`
Por que a bola murcha quica menos:
- A energia armazenada **no gás** volta quase toda (o gás é muito elástico; a perda por calor numa compressão de milissegundos é pequena).
- A energia armazenada **na casca** (dobra da borracha ou do couro) é dissipada em boa parte por histerese, além de virar vibração da casca.
- Com menos pressão, a parcela de energia que vai para a casca **cresce**, e e cai.

Modelo de partição de energia (inspirado em Georgallas & Landry 2016 ⚠ conferir formulação exata):
```
E_armazenada = E_gás + E_casca
E_perdida    ≈ η_gás·E_gás + η_casca·E_casca           (η_gás ≪ η_casca)
e²           ≈ 1 − E_perdida / E_armazenada
```
- Com o modelo de forças acima, `E_gás = ∫F_pressão dδ` e `E_casca = ∫F_casca dδ`, ambos até δ_max.
- Os valores de η vêm de calibração: o drop test oficial na pressão nominal dá um ponto de e(p) por bola, e dados de e versus p (Haron & Ismail 2012) dão a curva.
- **Implementação**: amortecimento separado por mecanismo, `F_dissip = χ_gás·δ·δ̇ + χ_casca·δ·δ̇` (Hunt–Crossley com n = 1 sobre cada parcela). Assim e(p) e t_c(p) **emergem** da física, sem tabela.

Tendências que o modelo precisa reproduzir:
1. e cai monotonicamente com p.
2. t_c sobe com p menor (aproximadamente `∝ 1/√p` enquanto a pressão domina).
3. δ_max sobe com p menor.

### Dados medidos de e(p): basquete (◐ Allen & Allen, arXiv 2202.03034, queda de 2,05 m em superfície rígida)
| p manométrica | e |
|---|---|
| 0 psi (0 kPa) | 0,407 ± 0,009 |
| 3 psi (21 kPa) | 0,718 ± 0,015 |
| 8 psi (55 kPa, regulamentar) | 0,824 ± 0,017 |
| 13 psi (90 kPa) | 0,869 ± 0,018 |

É a curva-alvo da calibração `e(p)`: sobe rápido nas pressões baixas e satura nas altas, exatamente o formato que a partição de energia gás/casca prevê.
- ⚠ **Atenção**: e = 0,824 daria rebote de 1,22 m numa queda de 1,80 m, acima da faixa FIBA (1,035–1,085 m, e ≈ 0,76–0,78). Ou a bola ou superfície do estudo é mais viva, ou a pressão FIBA real é menor. Conferir o modelo de bola e a superfície no artigo.

### Modelo de Georgallas & Landry (2016): status
Hipóteses aproveitáveis (◐):
- gás ideal com compressão de pequeno volume;
- dissipação por uma **força de atrito interno de módulo constante** F_D durante o impacto;
- a espessura e o módulo de cisalhamento da casca entram como um termo constante somado ao termo de pressão.

A equação transcrita na pesquisa **não pode estar certa como escrita**: o lado esquerdo nunca passa de 1, enquanto o lado direito, com os parâmetros da tabela, dá ~13. A forma provável é a **inversa** (com e = 0,82 ela dá ~15,6, da ordem certa).
- Além disso, F_D ajustado muda com a altura de queda (basquete: 56 N a 0,75 m, 92 N a 1,5 m). Logo não é constante do material.
- **Decisão**: usar só a ideia (perda de energia por força de atrito interno mais a parcela da casca) até ver a equação original. ⚠

### Temperatura (◐ Allen & Allen; Rose, Coe & Haake 2000)
Bola de tênis, queda de 2,05 m:
| Temperatura | e |
|---|---|
| −22 °C | 0,447 |
| +1 °C | 0,621 |
| +5 °C | 0,629 |
| +20 °C | 0,704 |
| +50 °C | 0,766 |
| +80 °C | 0,813 |

Dois efeitos somados: a pressão sobe com T (gás), e a borracha quente perde menos energia (histerese menor).
- Para o futebol, sem recalibrar a bola, 20 → 5 °C faz a pressão cair de 0,80 para **0,71 bar** (−0,09 bar, ~12 % da manométrica; a pesquisa disse 0,05 bar, o que não confere).
- O ensaio frio da FIFA diz "0,80 bar (ajustado)". Se a bola é recalibrada no frio, a queda de quique medida lá é **só** do material. ⚠ Conferir.

## 5. Volume e forma durante o contato (liga com o visual)
- **Bola de ar**: a casca não estica, então a região fora do disco **continua com raio R**. O volume diminui (`V₀ − V_cap`), e é isso que eleva a pressão (§1). No vertex shader basta projetar no plano os vértices que passam dele ([10](10_geometria_procedural.md)).
- **Bola maciça de borracha** (ν ≈ 0,5): o volume se conserva e a bola **estufa** em volta do contato. Ver o fator de estufamento em [10](10_geometria_procedural.md).

## Resumo para o código
```
F_n(δ, δ̇; p, R, E_c, t, ν, η) =
      p_man(δ)·π(2Rδ − δ²)                       // pressão, com compressão adiabática
    + F_casca(δ)                                  // Reissner → Pogorelov
    + (χ_gás·δ + χ_casca·δ)·δ̇                     // dissipação por mecanismo
    , com F_n ≥ 0
```
O slider de pressão do usuário altera `p_abs,0` (e `m_ar`). Todo o resto decorre dele.
