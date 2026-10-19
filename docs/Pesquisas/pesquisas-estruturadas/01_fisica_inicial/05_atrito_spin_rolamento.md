# 05 — Atrito, spin e rolamento

> **Estado atualizado pela pesquisa 2:** os intervalos antigos sem fonte primária por par bola–superfície não são valores padrão. Há poucos dados publicados comparáveis; confira a tabela revisada abaixo e [03_tabela_bolas.md](../02_sintese/03_tabela_bolas.md). P49 corrigiu a atribuição de `μ_R≈0,07`: não é um dado confirmado de bola de golfe.

O contato normal ([03](03_contato_normal.md), [04](04_bolas_pressurizadas.md)) decide **quanto** a bola volta. O atrito decide **para onde**: o ângulo de saída, o spin depois do quique, a bola que "volta" para trás e o rolamento no chão.

## 1. Velocidade do ponto de contato
Com o centro em `c`, a normal `n̂` (da superfície para a bola) e o ponto de contato em `c − R·n̂`:
```
v_c = v + ω × (−R·n̂)
u   = v_c − (v_c·n̂)·n̂          (componente tangencial: o deslize)
```
- `u = 0` significa **rolando sem deslizar**.
- `u ≠ 0` significa que a superfície da bola **esfrega** no chão, e o atrito age contra `u`.

## 2. Efeito de um impulso tangencial
Um impulso tangencial `J_t` (perpendicular a n̂), aplicado no ponto de contato, muda v e ω:
```
Δv = J_t / m
Δω = (−R·n̂) × J_t / I
Δu = J_t · (1/m + R²/I) = J_t · (1 + 1/α) / m          (I = α·m·R²)
```
Ou seja, o deslize responde ao impulso como se a bola tivesse a **massa efetiva tangencial** `m_t = m·α/(1+α)`:
- maciça (α = 2/5): `m_t = 2/7·m`;
- casca fina (α = 2/3): `m_t = 2/5·m`.

## 3. Modelo impulsivo de quique com atrito (Coulomb + restituição tangencial)
Durante o quique o impulso normal é `J_n` (de [03](03_contato_normal.md)). O atrito de Coulomb limita o tangencial a `|J_t| ≤ μ·J_n`.

**Passo 1**: impulso necessário para dar ao deslize o valor final desejado `u⁺ = −e_x·u⁻`:
```
J_t,necessário = −m_t · (1 + e_x) · u⁻
```
`e_x` é a **restituição tangencial** (Cross 2002):
- `e_x = 0`: a bola sai rolando (deslize zerado), que é o caso "agarra" clássico.
- `e_x > 0`: o deslize **inverte**, porque a borracha armazena energia elástica tangencial e a devolve. É o efeito *grip-slip*.
- `e_x = 1`: a "bola áspera ultraelástica" de Garwin (1969), idealização da bola-pula.

**Passo 2**: teste de Coulomb.
```
se |J_t,necessário| ≤ μ·J_n:   J_t = J_t,necessário                  (agarrou)
senão:                          J_t = −μ·J_n · û⁻                      (escorregou o tempo todo)
```
**Passo 3**: aplicar `Δv` e `Δω` do §2.

### Fórmulas fechadas em 2D (útil para testes)
Plano vertical, chão horizontal, `v` horizontal e `Rω` com o sinal tal que `u = v − Rω`. Quando agarra:
```
v⁺  = [ (1 − α·e_x)·v⁻ + α(1 + e_x)·Rω⁻ ] / (1 + α)
Rω⁺ = [ (1 + e_x)·v⁻ + (α − e_x)·Rω⁻ ] / (1 + α)
```
- `e_x = 0` (rolamento), maciça: `v⁺ = (5/7)·v⁻ + (2/7)·Rω⁻`, o resultado clássico.
- `e_x = 1`, maciça (bola-pula ideal): `v⁺ = (3v⁻ + 4Rω⁻)/7`, `Rω⁺ = (10v⁻ − 3Rω⁻)/7`.
  - Conferência de energia (v⁻ = 1, ω⁻ = 0): `m·(3/7)² + 0,4·m·(10/7)² = m·(9 + 40)/49 = m`. A energia tangencial **se conserva**, como deve.
- **Empilhamento/choques sequenciais**: pode ser usado como conferência matemática ideal. Só comparar com previsões publicadas com as mesmas massas, restituições e geometria; não usar demonstrações sem parâmetros como medida de atrito ou restituição da bola-alvo.

### Dados de atrito localizados — não extrapolar entre amostras

| Par bola–superfície / regime | Resultado | Interpretação |
|---|---|---|
| Bola de tênis levemente usada–madeira | μ_s = 0,23 ± 0,02 (P46) | amostra e acabamento específicos; P46 não encontrou medida equivalente em concreto |
| Superball Cross, 102,5 g e 60 mm–madeira lisa/rígida | μ_s = 0,52 ± 0,04; e_x = 0,76 no ensaio referido (P16/P47) | não transferir para a bola-pula alvo de 30 mm |
| Quatro bolas de tênis–rolamento | μ_R < 0,05, pressão ≈95 kPa (P49) | coeficiente de resistência ao rolamento, não μ de Coulomb |
| Bola de golfe–rolamento em madeira, μ_R≈0,07 | associação da resposta P49 a artigo de rolamento de rochas; **não é dado de bola de golfe** | descartar para a simulação de bola |
| Outras bolas/superfícies | sem coeficiente comparável confirmado na pesquisa atual | não preencher por analogia; registrar como desconhecido |

Os intervalos genéricos de uma planilha antiga sem fonte primária por célula foram retirados como valores de referência. Atrito estático, cinético, resistência ao rolamento e restituição tangencial são parâmetros distintos e dependem do par de materiais, velocidade, pressão, estado superficial e regime de grip/slip. Consulte as [respostas P46–P49](../../segunda-pesquisa-bolas/processso-pesquisa/05-registro-dados-respostas.md).

**Critério de deslizamento durante todo o impacto** (sem spin de chegada, ângulo θ com o chão), conferido aqui:
- a bola escorrega o tempo todo se μ < `[α/(1+α)] · cot θ / (1 + e)`;
- a pesquisa trouxe a versão da esfera maciça (α = 2/5, fator 2/7). Mas o exemplo dela (tênis a 16°, e = 0,75, resultado μ < 0,71) só fecha com **α ≈ 0,55**, o valor do tênis com feltro (com 2/7 daria 0,57). Isso **confirma** o α ≈ 0,54 calculado em [01](01_dinamica_corpo_rigido.md).

**Quique quase vertical com spin** (Cross 2005, ◐): no gráfico de ω depois / ω antes contra v_x/(Rω), a inclinação medida em superfícies rígidas é **0,583**. É um teste para [09](09_validacao.md).

Fontes para ajuste: Cross 2002 (*grip-slip*), Cross 2005 (spin perto da incidência normal) e as medições de quique oblíquo em Brody, Cross & Lindsey.

## 4. Versão complacente (contínua) do atrito
No modelo de [03](03_contato_normal.md) a força normal age durante t_c. O atrito tangencial pode ser contínuo também:
```
F_t = −min( μ·F_n , k_t·|ξ| + c_t·|u| ) · direção          (mola tangencial de Mindlin com limite de Coulomb)
```
- `ξ` é o deslocamento tangencial elástico acumulado desde o início do contato (a "mola" da borracha).
- `k_t/k_n = 2(1−ν)/(2−ν)`, que dá **2/3 para ν = 0,5** ✔ (confirmado na pesquisa 6). É a forma padrão em DEM (Project Chrono, LIGGGHTS).
- Esse modelo **gera e_x naturalmente**: a mola tangencial armazena e devolve energia, e o grip-slip aparece sozinho.
- **Decisão**: 1ª versão com o modelo impulsivo do §3, aplicado no fim de cada contato com `J_n = ∫F_n dt` (simples e calibrável). Versão 2 com Mindlin contínuo, conferida contra o §3.

## 5. Rolamento e giro no chão
Uma bola rolando para porque a deformação é assimétrica (histerese) e a força normal fica levemente à frente do centro.
```
τ_rol = −μ_r · F_n · R · ω̂_t          (ω̂_t: componente do spin paralela ao chão)
F_rol = −μ_r · F_n · v̂_t               (forma equivalente, na translação)
```
- `μ_r` típico: 0,001–0,01 para bola dura em piso duro; maior para bola murcha ou piso macio. A bola murcha **rola pior**.
- ◐ Pesquisa 6: basquete e futebol em piso duro, **μ_r,0 ≈ 0,012–0,018** na pressão nominal. Com a pressão menor, μ_r cresce com (p₀/p)^α, α ≈ 0,35–0,55. Perder 30 % da pressão aumenta μ_r em **13–22 %** (a pesquisa disse 12–18 %, usando a aproximação linear).
- **Atrito de giro** (pião, spin em torno da normal): `τ_giro = −μ_giro·F_n·a·sinal(ω·n̂)·n̂`, com `a` o raio do disco de contato. Cresce com a deformação.
- **Transição deslizar → rolar**: bola lançada rasteira, deslizando. O atrito dinâmico μ·m·g age até que `u = 0`. Isso leva o tempo `t = |u₀|·α / (μ·g·(1 + α))`, e a velocidade final é `v_f = (v₀ + α·R·ω₀)/(1 + α)`. É um teste analítico ([09](09_validacao.md)).

## 6. Contato prolongado (repouso e rolamento)
Uma bola parada no chão está em "contato permanente". O modelo complacente cuida disso: a bola afunda até `F_n = m·g`, com δ_eq ≈ m·g/k, isto é, 0,08 mm no futebol e 0,6 mm no futebol murcho.
- Com o atrito impulsivo do §3 é preciso **detectar o contato sustentado** (δ > 0 por mais de N·t_c) e trocar para atrito contínuo (§4 e §5). Senão, a bola que rola recebe impulsos espúrios.

## Resumo para o código
1. No fim de cada contato (ou continuamente, na versão 2): calcular `u`, aplicar Coulomb com `e_x` e corrigir v e ω.
2. Em contato sustentado: atrito contínuo, rolamento e giro.
3. Por par bola–superfície: μ, e_x, μ_r e μ_giro.
