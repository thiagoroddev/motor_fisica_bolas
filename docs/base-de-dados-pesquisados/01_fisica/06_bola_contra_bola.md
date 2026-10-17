# 06 — Bola contra bola

As mesmas leis de [03](03_contato_normal.md) a [05](05_atrito_spin_rolamento.md), agora com os **dois** corpos se movendo e se deformando.

## 1. Geometria do contato
Bolas 1 e 2, com centros `c₁` e `c₂`:
```
d   = |c₂ − c₁|
n̂   = (c₂ − c₁)/d              (de 1 para 2)
δ   = R₁ + R₂ − d               (contato se δ > 0)
δ̇   = −n̂ · (v₂ − v₁)
```
Ponto de contato (aproximado): `c₁ + (R₁ − δ/2)·n̂`.

## 2. Grandezas efetivas
```
m*  = m₁·m₂ / (m₁ + m₂)
R*  = R₁·R₂ / (R₁ + R₂)
1/E* = (1 − ν₁²)/E₁ + (1 − ν₂²)/E₂
```
- **Hertz** (duas maciças): `F = (4/3)·E*·√R*·δ^(3/2)`, igual a [03](03_contato_normal.md) mas com R* e m* efetivos.
- **Duas de ar**: cada uma é uma mola (`k₁ = 2πR₁·p₁`, `k₂ = 2πR₂·p₂`), em série:
  ```
  k = k₁·k₂ / (k₁ + k₂)
  ```
  A compressão se divide na proporção inversa da rigidez, `δ₁ = δ·k₂/(k₁+k₂)`, `δ₂ = δ·k₁/(k₁+k₂)`. Essas são as deformações **visuais** de cada uma (o disco plano fica mais perto da bola mais dura).
  - Exemplo: futebol (55 kN/m) contra basquete (42 kN/m) dá k = 23,8 kN/m e m* = 0,251 kg, logo t_c = π√(0,251/23 800) ≈ **10,2 ms**.
- **Mista** (maciça contra de ar, por exemplo golfe contra futebol): a de ar é muito mais macia, então quase toda a deformação fica nela. Molas em série com a rigidez **local** de cada uma (Hertz linearizado na maciça).
  - Geometria do disco: a de ar "abraça" a maciça, de modo que o contato deixa de ser um plano e vira uma calota. Na 1ª versão, aproximar pelo plano médio.

## 3. Restituição e atrito do par
Não existe uma regra física universal para combinar e₁ e e₂. Opções:
1. **Pela física** (preferida): com o modelo complacente, cada bola dissipa a energia armazenada **nela**. A energia elástica divide-se como `E₁/E₂ = k₂/k₁` (molas em série) e
   ```
   E_perdida = η₁·E₁ + η₂·E₂
   ```
   O e do par **emerge**, sem precisar de regra.
2. Regras de motor de jogo (para o modo impulsivo): média, mínimo ou produto. Rapier e Avian oferecem essas. Documentadas só para comparação.

Para μ: usar a média geométrica `μ = √(μ₁·μ₂)` (convenção comum) ou uma tabela por par. Ambos ⚠ calibráveis.

## 4. Troca de spin
Mesmo procedimento de [05](05_atrito_spin_rolamento.md), com a velocidade relativa do ponto de contato:
```
v_c,rel = (v₂ + ω₂ × (−R₂·n̂)) − (v₁ + ω₁ × (R₁·n̂))
u       = v_c,rel − (v_c,rel·n̂)·n̂
```
e com a massa efetiva tangencial do par:
```
1/m_t = 1/m₁ + 1/m₂ + R₁²/I₁ + R₂²/I₂
```
O impulso `J_t` é aplicado com sinais opostos nas duas bolas, e cada uma recebe seu Δω.

## 5. Detecção eficiente
- Para até ~100 bolas, testar todos os pares (n²/2 ≈ 5000 testes) é trivial.
- Com mais bolas: grade uniforme de células com tamanho ≈ 2·R_max (hash espacial).
- **Contato rápido** (tunelamento): ver CCD esfera–esfera em [07](07_integracao_numerica.md).

## 6. Casos para validar
- **Pêndulo de Newton** (choque frontal de bolas iguais, e ≈ 1): a velocidade se transfere integralmente.
- **Empilhamento vertical ideal**: no limite de colisões sequenciais perfeitamente elásticas (`e=1`) e massa da bola inferior muito maior que a superior, a bola de cima pode sair a até `3v₀` no modelo ideal. Isso é uma previsão teórica, não um resultado experimental incorporado como parâmetro real. A resposta de colisão depende das massas e da restituição; dados específicos de contato basquete–tênis não foram localizados (P51).
- **Choque oblíquo (Kajiyama 2019)**: as Eqs. (7)–(10) publicadas assumem colisão perfeitamente elástica (`e=1`). Para a bola superior A, `v_x=4v₀ sinθ cosθ/(1+μ)` e `v_y=4v₀ sin²θ/(1+μ)−v₀`, `μ=m/M`. O máximo `θ≈63,2°` e `|v|≈2,72v₀` ocorre no limite `μ→0`. A extensão para `e≠1` é uma derivação separada, não equação publicada por Kajiyama. Há inconsistências de convenção angular/transcrição no artigo; detalhes em [P52](../../segunda-pesquisa-bolas/temas-pesquisa/P52.md).
- **Bilhar** (choque oblíquo de massas iguais, μ = 0, e = 1): saídas a 90°.
