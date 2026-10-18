# 11 — Formas de lançar

Cada forma de lançar é um **modelo de impacto do implemento**. A entrada é um gesto simples (velocidade, ângulo, ponto de impacto) e a saída é o estado inicial da bola: `v₀` e `ω₀`. Todos os modelos usam as leis de [03](03_contato_normal.md) e [05](05_atrito_spin_rolamento.md), com o implemento no lugar da parede.

## 1. Soltar (drop test)
`v₀ = 0`, `ω₀ = 0` (ou spin escolhido), altura h. A validação deve comparar a simulação com resultados de queda publicados/regulamentares, não pressupõe ensaio feito pelo usuário; critérios e limites em [09](09_validacao.md).

## 2. Lançador / canhão (modo laboratório)
`v₀` e `ω₀` são condições iniciais da simulação: velocidade em m/s, direção, spin em rpm e eixo. A relação abaixo é a cinemática ideal de duas rodas, sem perdas. Não há eficiência universal confirmada; a pesquisa P53 cita lançadores de beisebol em configuração específica.
```
duas rodas de raio r_w com velocidades ω₁, ω₂:
v₀ ≈ r_w·(ω₁ + ω₂)/2
ω₀ ≈ r_w·(ω₁ − ω₂)/(2R)
```
Uma fonte citada em P53 cobre uma configuração de beisebol entre 22,3–49,2 m/s e 1.500–4.500 rpm. Não aplicar esses limites a outras máquinas sem evidência.

## 3. Mão (arremesso)
O arremesso é modelado pela velocidade de soltura e pelo spin inicial. Os dados encontrados não definem categorias universais de força; P54 reporta velocidades de 2,6–16,0 m/s em tarefa/participantes específicos e um caso tabulado `RΩ₀≈0,75 m/s` (`Ω₀≈6,25 rad/s`).

| Gesto | Velocidade de soltura | Spin típico |
|---|---|---|
| Basquete, estudo P54 | 2,6–16,0 m/s | somente o caso tabulado citado acima; não generalizar |
| Outras bolas/gestos | sem faixa geral confirmada | parametrizar como condição simulada, não como dado antropométrico |

Interface: barra de força que carrega enquanto se segura o botão (0 → v_max da bola e do gesto), mira pelo mouse e "efeito" por tecla ou arrasto.

## 4. Chute
Colisão pé → bola. O pé (com a perna) se comporta como uma massa efetiva `M_ef` em movimento:
```
v_bola = (1 + e)·M_ef / (M_ef + m) · v_pé              (bola parada; impacto central)
```
- P55: um estudo reporta pé a 22,7 m/s, bola a 30–38 m/s e contato ≈10 ms. A massa de 4,50 kg citada é massa de segmento inferior, não `M_ef` de impacto. Não confirma `M_ef=1,85 kg` nem um COR pé–bola universal.
- Sem `M_ef` e `e` compatíveis com o mesmo protocolo, a equação acima é apenas o modelo ideal; não fixar esses parâmetros como medidos.
- **Efeito**: chute fora do centro, com o pé deslizando na bola. Aplicar o atrito de [05](05_atrito_spin_rolamento.md) com a velocidade tangencial do pé. Isso gera ω₀ e, depois, curva por Magnus ([02](02_aerodinamica.md)).

## 5. Raquete, taco e bastão
### 5.1 Massa efetiva no ponto de impacto
Um implemento rígido de massa M, com momento de inércia `I_cm` em torno do centro de massa, atingido a uma distância `b` do CM, "parece" ter massa:
```
M_ef = M / (1 + M·b²/I_cm)
```
- No CM (b = 0), M_ef = M; longe do CM, a raquete ou taco **gira** com o impacto e "parece" mais leve.
- Isso explica o **ponto doce**. O verdadeiro ponto doce também envolve vibração e o centro de percussão; ver Brody (1986) e Cross.

### 5.2 Restituição aparente (a fórmula da rebatida)
```
e_A = (e·M_ef − m) / (M_ef + m)
v_saída = e_A·v_entrada + (1 + e_A)·v_implemento
```
(sinais: v_entrada é a velocidade da bola chegando, positiva em direção ao implemento; v_saída é positiva no sentido do swing)
- No beisebol, `e_A` é a "eficiência de colisão" `q ≈ 0,2` (Nathan 2000). Um arremesso de 40 m/s rebatido a 30 m/s sai a 0,2·40 + 1,2·30 = **44 m/s**.
- No golfe, com bola parada e e = 0,83 (limite USGA para o taco): `v_bola = (1+e)·M/(M+m)·v_cabeça`. Com cabeça de 0,2 kg e bola de 0,0459 kg, **v_bola ≈ 1,49·v_cabeça**, o famoso "smash factor" ≈ 1,5. ✔ Bate com o número conhecido.

### 5.3 Impacto oblíquo e spin
O implemento inclinado (face aberta, raquete "escovando" a bola) gera spin pelo atrito de [05](05_atrito_spin_rolamento.md), com a velocidade tangencial relativa entre face e bola. É o topspin do tênis e do pingue-pongue e o backspin do golfe.

### 5.4 Valores típicos (⚙ catalogar)
| Implemento | M | Comprimento | I_cm aprox. | e com a bola | Observação |
|---|---|---|---|---|---|
| Raquete Wilson Graphite Composite (1990) | 0,370 kg | 0,685 m | `I_CM=0,0170 kg·m²`; massa efetiva na ponta ≈0,143 kg | e com bola não determinado universalmente | modelo identificado, P56 |
| Raquete de tênis genérica | parâmetros antigos sem modelo identificado | — | — | — | não tratar como ficha confirmada |
| Raquete de pingue-pongue | sem ficha de modelo/inércia confirmada | — | — | — | P57 não encontrou propriedades universais |
| Taco Louisville Slugger R161, freixo | ≈0,885 kg | 34 in | `I_CM≈0,0465 kg·m²` | `e_A≈0,20` no sweet spot; ≈0,05 perto da ponta | modelo identificado, P58; eficiência de impacto varia com a posição |
| Taco de golfe (driver) | cabeça 0,19–0,21 kg | 1,1 m | — | ≤ 0,830 (limite da face) | smash 1,488 (medido em profissionais: 1,48–1,50) ✔ |
| Pé + perna | sem `M_ef` publicado confirmável para aplicação universal | — | — | sem COR universal confirmado | P55: condições específicas resumidas acima |

## 6. Evolução: implemento visível
**Versão 1**: implemento "virtual". O gesto é desenhado por um gizmo (seta com o swing) e a fórmula dá v₀ e ω₀ no instante do impacto.

**Versão 2**: implemento como objeto visível e **animado** (raquete, taco), tratado como corpo cinemático: o movimento é dado pelo usuário, e a massa efetiva vem de M e I_cm.
- O contato raquete–bola usa **o mesmo solver complacente**. A face da raquete é um plano móvel (ou uma caixa fina); o taco é uma cápsula.
- **Teste**: o resultado do solver precisa bater com as fórmulas do §5. Se bater, o solver está certo.
- Com isso aparece de graça o tempo de contato real com a raquete (~4–5 ms no tênis), a deformação da bola contra a raquete e o efeito do ponto de impacto.

## 7. Entradas do usuário (resumo)
| Modo | Controles |
|---|---|
| Soltar | posição e altura (clique na sala) |
| Lançador | direção (mouse), velocidade (slider), spin rpm e eixo |
| Mão | segurar para carregar força, mirar, tecla de efeito |
| Chute | segurar para carregar, mirar, ponto de contato no pé (gera efeito) |
| Raquete/taco | implemento, swing (carregar), ângulo da face, ponto de impacto, bola lançada antes por um "jogador" ou pelo lançador |
