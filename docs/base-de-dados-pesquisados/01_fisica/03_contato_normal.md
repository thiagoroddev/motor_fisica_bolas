# 03 — Contato normal: o quique

Este é o coração da "consistência" de cada bola: quanto ela amassa, por quanto tempo fica encostada e quanta energia devolve.

## 0. Grandezas de contato
- Superfície: plano com normal `n̂` (ver [00](00_indice.md)).
- Compressão `δ = R − (n̂·c − d)`, com contato quando `δ > 0`.
- Taxa `δ̇ = −n̂·v` (positiva enquanto a bola comprime).
- Velocidade normal de chegada: `v⁻ = δ̇` no instante em que o contato começa.
- **Coeficiente de restituição** `e = v⁺ / v⁻` (velocidade normal de saída sobre a de chegada). Vai de 0 (gruda) a 1 (perfeitamente elástica). A fração de energia normal devolvida é `e²`.

## 1. Modelo impulsivo (instantâneo)
A colisão é tratada como instantânea, num único passo:
```
v_n⁺ = −e · v_n⁻
J_n  = (1 + e) · m* · v⁻          (impulso normal; m* = m contra parede rígida)
```
- **Prós**: barato e estável com qualquer passo de tempo. É o que Avian e Rapier fazem.
- **Contras**: não há deformação, tempo de contato nem dependência da força com a pressão. As bolas "murchas" ficam iguais às cheias, exceto pelo número e.
- **Uso no projeto**: modo "rápido" opcional e **referência** para conferir o modelo complacente (os dois têm de dar o mesmo e).

## 2. Modelo complacente (força durante a compressão)
A força normal é função de δ e δ̇ ao longo de todo o contato, integrada com passos pequenos ([07](07_integracao_numerica.md)):
```
F_n = F_elástica(δ) + F_dissipativa(δ, δ̇)        com F_n ≥ 0 (contato só empurra)
```

### 2.1 Hertz (esferas maciças: golfe, bola-pula, beisebol, borracha)
Contato elástico entre dois sólidos curvos (Johnson, *Contact Mechanics*, cap. 4):
```
F = (4/3) · E* · √R* · δ^(3/2)

1/E* = (1 − ν₁²)/E₁ + (1 − ν₂²)/E₂        (parede muito mais rígida ⇒ E* ≈ E₁/(1 − ν₁²))
1/R* = 1/R₁ + 1/R₂                         (plano: R₂ → ∞ ⇒ R* = R)
```
Grandezas derivadas (contato elástico, sem dissipação):
```
δ_max = ( 15·m*·v² / (16·E*·√R*) )^(2/5)
t_c   ≈ 2,87 · ( m*² / (R*·E*²·v) )^(1/5)        (≈ 2,94·δ_max / v)
a     = √(R*·δ)                                 (raio do círculo de contato)
p₀    = (3F)/(2πa²)                             (pressão máxima no centro)
```
- **Assinatura de Hertz**: `t_c ∝ v^(−1/5)`, ou seja, quanto mais forte o impacto, um pouco **mais curto** o contato.
- Conferência (bola de golfe contra parede de concreto a 40 m/s, E_bola ≈ 60 MPa ⚠ valor efetivo a calibrar, ν = 0,49 → E* = 79 MPa): `t_c ≈ 2,87·(0,0459² / (0,0213·(7,9·10⁷)²·40))^(1/5) ≈ 0,6 ms`. A ordem de grandeza bate com os ~0,5 ms medidos no impacto com o taco.

**Verificação com dado medido** (◐ Cross 1999, pesquisa 3): bola de golfe de 45,6 g e 41,5 mm, a 1,47 m/s em bloco rígido, t_c = 0,94 ms.
- Invertendo a fórmula de Hertz: **E* ≈ 135 MPa**, ou seja, E ≈ 100 MPa com ν = 0,49. Esse é o valor calibrado do núcleo da bola de golfe, substituindo o chute de 60 MPa.
- Extrapolando com `t_c ∝ v^(−1/5)` até 45 m/s: t_c ≈ 0,47 ms. A medida com taco dá 0,40–0,50 ms. **A lei de Hertz se confirma** do lento ao rápido.

### 2.2 Dissipação: de onde vem e < 1
Material viscoelástico gasta energia na compressão e devolve menos na expansão (histerese). Modelo de **Hunt–Crossley**, com amortecimento proporcional a δⁿ, de modo que a força começa e termina em zero sem "cola":
```
F = k·δⁿ + χ·δⁿ·δ̇          (n = 3/2 em Hertz; n = 1 em mola linear)
```
Relação entre χ e o e desejado (v⁻ = velocidade de chegada):

| Modelo | χ | Bom para |
|---|---|---|
| Hunt & Crossley (1975) | `3·k·(1 − e) / (2·v⁻)` | e > ~0,9 |
| Lankarani & Nikravesh (1990) | `3·k·(1 − e²) / (4·v⁻)` | e > ~0,8 |
| Flores et al. (2011) | `8·k·(1 − e) / (5·e·v⁻)` | toda a faixa (bolas "mortas") |

- **Decisão**: usar Flores como padrão e testar os três contra o modelo impulsivo ([09](09_validacao.md)).
- Como χ depende de v⁻, o valor de v⁻ é **guardado no início de cada contato**.

### 2.2b Histerese por leis de potência (Nathan & Cross 2000)
Alternativa simples e muito usada para bolas reais. A curva de compressão e a de expansão são diferentes, cada uma uma potência da deformação:
- **compressão**: força cresce com a deformação elevada a um expoente α;
- **expansão**: força cai com a deformação elevada a um expoente β maior, partindo do mesmo ponto máximo;
- a energia devolvida sobre a armazenada é `(1+α)/(1+β)`, que deve ser igual a e². Escolhido e, β sai daí.
- Beisebol (◐): α = 1,84, k = 6,53·10⁷ N/m^1,84, e₀ = 0,53, logo β ≈ 9,1. Em impactos muito fortes a força zera antes de a bola recuperar a forma (deformação residual).
- **Vantagens**: não gera força de "cola", reproduz e exatamente, e com α ajustável cobre de Hertz (1,5) a mola linear (1). **Decisão**: entra como terceira opção de modelo, ao lado de Hunt–Crossley e Flores.

### 2.3 Mola–amortecedor linear (Kelvin–Voigt): fecho analítico
Útil para bolas de ar, que são quase molas lineares ([04](04_bolas_pressurizadas.md)):
```
F = k·δ + c·δ̇
ω_n = √(k/m)
ζ   = c / (2√(k·m))
e   = exp(−ζπ / √(1 − ζ²))
⇔ ζ = −ln(e) / √(π² + ln²(e))
t_c = π / (ω_n·√(1 − ζ²))
δ_max ≈ v⁻ / ω_n                (para ζ pequeno)
```
- Aqui **e não depende de v**, porque o modelo é linear. As bolas reais têm e caindo levemente com v; ver §3.
- **Defeito conhecido**: no fim do contato, `c·δ̇ < 0` pode puxar a bola (força de "cola"). A correção é impor `F = max(0, F)`, e a separação acontece quando F chega a zero, não quando δ chega a zero.
  - Consequência: o e real fica um pouco diferente da fórmula. Ou se recalibra numericamente, ou se usa Hunt–Crossley com n = 1.
- Conferência (futebol: k = 55 kN/m, m = 0,43 kg, e = 0,85): ζ = 0,1625/√(9,8696 + 0,0264) = 0,0517; ω_n = 358 rad/s → **t_c = 8,8 ms**; a 10 m/s, δ_max ≈ 2,8 cm.

## 3. e depende da velocidade
Medidas mostram e caindo com a velocidade de impacto (Cross 1999; Haron & Ismail 2012). Opções:
1. Usar Hunt–Crossley com χ **fixo** (sem renormalizar por v⁻). A dependência e(v) aparece naturalmente: `1 − e ∝ v` para e próximo de 1.
2. Tabelar `e(v)` por bola a partir de dados e recalcular χ no início de cada contato.

Decisão: começar pela 2 (controle total, calibrável) e conferir a 1 como "modelo físico".

## 4. Parede não é rígida? (refinamento)
- Concreto (E ≈ 30 GPa), madeira (~10 GPa ao longo da fibra, ~0,5–1 GPa através) e vidro (~70 GPa) são muito mais rígidos que qualquer bola (borracha: MPa). Em E* a parede some.
- O que muda de verdade entre pisos é a **dissipação** (piso de madeira flexível sobre vigas, quadra) e o **atrito**. Por isso cada superfície ganha um fator `f_e` (o e efetivo do par é `e_bola · f_e`) e um μ próprio. Concreto e vidro ficam com f_e = 1; madeira suspensa, com f_e ≈ 0,9–0,97 ⚠ calibrar.

## 5. Contato com várias superfícies ao mesmo tempo
No canto da sala a bola pode tocar 2 ou 3 planos de uma vez. Em contato complacente as forças **simplesmente se somam**, uma por plano: é uma vantagem enorme sobre o modelo impulsivo, que precisa de um solver para contatos simultâneos.

## Resumo para o código
Por par bola–superfície: `F_n(δ, δ̇; parâmetros)`, com:
- Hertz + Flores para maciças;
- mola de pressão + casca + dissipação para as de ar ([04](04_bolas_pressurizadas.md));
- `F_n ≥ 0` sempre;
- v⁻ registrado no início do contato;
- registro de `F(t)` e `δ(t)` para o gráfico "força × tempo" do HUD.
