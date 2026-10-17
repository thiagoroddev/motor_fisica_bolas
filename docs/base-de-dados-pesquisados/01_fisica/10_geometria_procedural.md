# 10 — Geometria e padrões procedurais

A matemática para **desenhar bolas e sala só com código**, sem modelos 3D nem imagens, e para **deformar** a bola na medida exata que a física calcula.

## 0. Ideia central: pintar em coordenadas 3D do objeto, não em UV
Texturas tradicionais "embrulham" uma imagem 2D na esfera (coordenadas UV) e sempre sofrem com costura e distorção nos polos. Aqui, o shader recebe o **ponto 3D da superfície da bola no espaço do objeto**, `p` (vetor unitário, girando junto com a bola), e decide a cor por uma fórmula `cor = f(p)`.
- Não há distorção nem costura de UV.
- A resolução é infinita: a nitidez se mantém de perto.
- Cor, tamanho e número de gomos viram parâmetros.
- No Bevy: `ExtendedMaterial<StandardMaterial, MaterialBola>`. O shader do usuário calcula cor, rugosidade e normal; luz, sombras e reflexos ficam com o PBR do Bevy.
  - Exemplos do repositório do Bevy: `examples/shader/extended_material.rs` e `examples/shader/animated_material.rs`.

## 1. A malha: icosfera
- Começa com um icosaedro (12 vértices, 20 triângulos), subdivide cada triângulo e projeta os novos vértices na esfera (`p/|p|`). O resultado são triângulos quase iguais, sem polos, o que é bom para deformar.
- Pronta no Bevy: `Sphere::new(r).mesh().ico(n)` (`crates/bevy_mesh/src/primitives/dim3/sphere.rs`).
- **Resolução**: a aresta angular é ≈ 63,4°/(n+1). O disco de contato tem semiângulo `θ_c ≈ √(2δ/R)` rad e precisa ter várias arestas:
  - futebol com δ = 2,8 cm: θ_c ≈ 41°, então n ≈ 8 basta;
  - pingue-pongue com δ = 0,6 mm: θ_c ≈ 14°, então n ≈ 16–20.
- Regra: escolher n tal que a aresta fique ≤ θ_c/4 na deformação típica.

## 2. Vértices do icosaedro e do dodecaedro (base dos padrões)
```
φ = (1 + √5)/2 ≈ 1,618 (número de ouro)

Icosaedro (12 vértices):     permutações cíclicas de (0, ±1, ±φ)
Dodecaedro (20 vértices):    (±1, ±1, ±1) e permutações cíclicas de (0, ±φ, ±1/φ)
```
Os 20 vértices do dodecaedro apontam para os **centros das faces** do icosaedro. Conferência: a face {(0,1,φ), (0,−1,φ), (φ,0,1)} tem centro ∝ (φ, 0, φ³) ∝ (1/φ, 0, φ). Normalizar todos para vetores unitários.
**Recomendação de código**: gerar essas listas **a partir das faces** da icosfera de nível 0, em vez de digitá-las. Evita erro de sinal e de permutação.

## 3. Bola de futebol clássica (icosaedro truncado: 12 pentágonos + 20 hexágonos)
Cada face `i` do poliedro é um plano `n̂ᵢ·x = dᵢ`:
- pentágonos: n̂ = vértices do icosaedro, distância d_p;
- hexágonos: n̂ = vértices do dodecaedro, distância d_h.

Com aresta 1, o icosaedro truncado tem `d_p = 2,3274` e `d_h = 2,2673`, logo **d_p/d_h = 1,0266**.

**Regra exata** (projeção central do poliedro na esfera): o raio do centro na direção `p` toca primeiro o plano com menor `tᵢ = dᵢ/(n̂ᵢ·p)`. Portanto
```
face(p) = argmaxᵢ  (n̂ᵢ·p) / dᵢ
```
- Cor: preto se a face for pentágono, branco se for hexágono.
- **Costura**: seja `s₁ ≥ s₂` o maior e o segundo maior valor de `(n̂ᵢ·p)/dᵢ`. Perto de uma aresta, `s₁ − s₂ → 0`. Desenhar a linha onde `s₁ − s₂ < largura` e afundar a normal ali (sulco).
- Custo: 32 produtos escalares por pixel. Trivial.
- Variantes modernas (Telstar, Brazuca): outras partições da esfera, com o mesmo princípio de "face mais próxima por plano ou ponto".

## 4. Basquete (8 gomos)
Aproximação (⚙ ajustar visualmente com as figuras de P. Bourke, "Geometry of sports balls"):
- 2 círculos máximos perpendiculares: `|p·ê₁| < w` e `|p·ê₂| < w`.
- 2 curvas laterais em forma de ")(": círculos menores centrados em ±ê₃, com raio angular θ₀ ≈ 50–60° ⚙. Linha onde `|acos(|p·ê₃|) − θ₀| < w`.
- Linhas pretas (sulcos): cor escura e normal afundada. ◐ Largura ≤ 6,35 mm (regra FIBA); profundidade citada de 2,0 mm ⚠.
- Pele granulada: ruído de Worley (§7) como relevo, com "bolinhas" de ~1–2 mm. Cor laranja com variação leve de fBm.

## 5. Costura de tênis e de beisebol: curva paramétrica na esfera
Curva clássica (notas de Cálculo, Univ. de Pádua):
```
x(t) = a·cos t + b·cos 3t
y(t) = a·sin t − b·sin 3t
z(t) = c·sin 2t                   t ∈ [0, 2π)
```
**Prova de que está numa esfera** (feita aqui):
```
x² + y² = a² + b² + 2ab·(cos t·cos 3t − sin t·sin 3t) = a² + b² + 2ab·cos 4t
z²      = c²·sin² 2t = (c²/2)·(1 − cos 4t)
soma    = a² + b² + c²/2 + (2ab − c²/2)·cos 4t
```
A soma é constante se e só se **`c = 2√(ab)`**, e então o raio é **`a + b`**. Basta escolher a razão `b/a` (forma da costura) e dividir por `(a+b)`.
- Exemplo da fonte: a = 2, b = 1, c = 2√2. ✔ Satisfaz a condição.
- Tênis: `b/a` ≈ 0,3–0,5 ⚙ visual. Costura com **5,0 mm de largura e 1,2 mm de profundidade** (◐ tipo 2).
- Beisebol: outra razão ⚙, com **108 pontos duplos** vermelhos em "V" ao longo da curva, costura **elevada de 0,8 a 1,2 mm** e **7,0 mm de largura** (◐).
- Alternativa esférica (Bourke): curva dada em ângulos, com parâmetro A ≈ 0,44.

**No shader**: distância angular de `p` à curva.
- Opção 1: a curva amostrada em ~256 pontos num buffer, com mínimo da distância. Barato para poucas bolas na tela.
- Opção 2 (melhor): no início do programa, **gerar por código** uma pequena textura de distância (cubemap 6 × 128²) a partir da curva e amostrá-la no shader. Continua 100 % procedural, sem arquivo.
- Felpa do tênis: fBm de alta frequência na cor e na normal, rugosidade alta. Opcionalmente, um leve brilho de borda (fresnel) para imitar fibras.

## 6. Golfe: covinhas
- **Medidas reais** (◐ planilha do acervo): **388 covinhas**, raio da borda 1,75–2,0 mm, profundidade 0,15–0,20 mm, rugosidade relativa 1,25·10⁻².
- **Pontos uniformes na esfera** pela espiral de Fibonacci (N = 388):
  ```
  zₖ = 1 − (2k + 1)/N
  θₖ = k·π·(3 − √5)                  (ângulo de ouro)
  pₖ = ( √(1 − zₖ²)·cos θₖ, √(1 − zₖ²)·sin θₖ, zₖ )
  ```
- Covinha mais próxima de `p`:
  - força bruta (N produtos escalares), ou
  - O(1) com o **mapeamento inverso de Fibonacci esférico** (Keinert et al. 2015).
- Perfil da covinha (calota rasa, raio angular θ_d, profundidade h₀): `h(r) = h₀·(1 − (r/θ_d)²)` para `r < θ_d`. A normal perturbada sai do gradiente de h e inclina para o centro da covinha.

## 7. Ruídos (concreto, madeira, felpa, granulado)
Todos avaliados em coordenadas 3D (objeto ou mundo), então sem costuras:
| Ruído | Fórmula/ideia | Uso |
|---|---|---|
| Gradiente (Perlin/simplex) | interpolação suave de gradientes pseudoaleatórios numa grade | base de tudo |
| fBm | `Σᵢ gainⁱ·noise(lacunarityⁱ·x)`, gain ≈ 0,5, lacunarity ≈ 2 | manchas de concreto, variação de cor |
| Worley (celular) | distância ao ponto-semente mais próximo numa grade aleatória | granulado do basquete, poros do concreto |
| Domain warping | `noise(x + k·noise(x))` | veios de madeira, mármore |

**Antisserrilhamento das linhas**: `máscara = 1 − smoothstep(w − fw, w + fw, dist)`, com `fw = fwidth(dist)`. A linha fica nítida de perto e não "cintila" de longe.

## 8. A sala
- **Grade métrica** nas paredes: linhas onde `fract(pos/0,1)` ou `fract(pos/1,0)` está perto de 0, com espessuras diferentes para cada 10 cm e cada 1 m. É o instrumento de medida de altura do quique.
- **Concreto**: fBm de cor e rugosidade + poros de Worley.
- **Piso de madeira**: tábuas em `índice = floor(x/largura)` com deslocamento por fileira (hash do índice); veios por domain warping ao longo da tábua; frestas como linhas finas.
- **Vidro** (uma parede): transmissão especular do `StandardMaterial`.

## 9. Deformação da bola pela física
Para cada contato ativo, o solver entrega a normal `n̂` (da superfície para a bola) e a compressão δ. O plano de contato fica à distância `h = R − δ` do centro, no lado `−n̂`.

### 9.1 Bola de ar (casca inextensível): achatamento
Para cada vértice `x` (relativo ao centro):
```
s = x·(−n̂)                       (quanto o vértice avança em direção ao plano)
se s > h:   x' = x − (s − h)·(−n̂)   (projeta no plano)
            normal' = −n̂
senão:      x' = x
```
- O resto da bola mantém o raio R. O volume perdido é `V_cap = πδ²(3R − δ)/3`, a mesma fórmula que eleva a pressão em [04](04_bolas_pressurizadas.md).
- Disco de contato: raio `a = √(2Rδ − δ²)`.
- A área da casca não se conserva exatamente: a calota tem `2πRδ`, o disco tem `π(2Rδ − δ²)`. A diferença é de 2ª ordem; refinamento opcional é enrugar ou estufar levemente a borda.

### 9.2 Bola maciça de borracha (incompressível): achatamento + estufamento
O volume da calota "removida" precisa reaparecer. Aproximação uniforme: expandir o resto da bola para o raio R':
```
(4/3)π(R'³ − R³) = V_cap(R, δ)
⇒ R' ≈ R·(1 + δ²/(4R²))          (para δ ≪ R; usar a forma exata se δ for grande)
```
Mais realista é estufar **um anel** perto do disco de contato, onde a borracha realmente escoa: deslocamento radial `Δr(θ) ∝ exp(−((θ − θ_c)/σ)²)`, normalizado para dar o volume V_cap. ⚙ visual.

### 9.3 Vários contatos (canto da sala, bola entre bola e parede)
Aplicar as projeções em sequência, uma por contato, até 4 por bola. No shader: um pequeno array uniforme `[(n̂, h); 4]` por bola.

### 9.4 Onde fazer a deformação
1. **CPU** (1ª versão, mais fácil de depurar): só as bolas em contato ganham uma cópia própria da malha, com os vértices deformados a cada quadro. A icosfera tem ~2–10 mil vértices, um custo desprezível para poucas bolas.
2. **GPU** (vertex shader): todos compartilham a malha, e a deformação vem dos uniformes. Escala para centenas de bolas. Ver `examples/shader_advanced/custom_vertex_attribute.rs` no repositório do Bevy.

### 9.5 Exagero didático (opcional)
Um botão "exagerar deformação ×10" deixa visível o achatamento do pingue-pongue (0,6 mm), sem mudar a física, só o visual.

## 10. Alternativa futura: raymarching de SDF
A bola pode ser desenhada sem malha, como função de distância `f(x) = |x − c| − R`. O achatamento vira `max(f_esfera, plano)`, exato e suave. Integra pior com sombras e PBR do Bevy. Referência: `examples/shader_advanced/deferred_raymarch.rs` e os artigos de Inigo Quilez. Fica para experimento.
