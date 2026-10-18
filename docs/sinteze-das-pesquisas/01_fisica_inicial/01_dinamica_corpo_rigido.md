# 01 — Dinâmica de corpo rígido

Em voo (sem contato), uma bola é um corpo rígido esférico. Sua evolução é dada pelas **equações de Newton–Euler**.

## 1. Translação

```
m · dv/dt = ΣF = m·g⃗ + F_arrasto + F_Magnus + F_empuxo        (+ F_contato, quando houver)
dx/dt     = v
```
- `g⃗ = (0, −g, 0)`.
- As forças aerodinâmicas estão em [02](02_aerodinamica.md); as de contato, em [03](03_contato_normal.md) a [06](06_bola_contra_bola.md).

## 2. Rotação

Para um corpo genérico vale `I·dω/dt + ω × (I·ω) = Στ`. Na esfera homogênea, ou em qualquer casca esfericamente simétrica, o tensor de inércia é **isotrópico** (`I` é um escalar vezes a identidade). O termo giroscópico `ω × Iω` some, e fica:

```
I · dω/dt = Στ = τ_ar + τ_contato
```
A **orientação** (para desenhar os gomos girando) é um quatérnio `q`, que evolui com `dq/dt = ½ · (0, ω) ⊗ q`. Depois de integrar, `q` é renormalizado.

> Observação: a bola real não é perfeitamente simétrica (válvula, gomos, costura). Esse desbalanceamento é desprezível para a dinâmica, e as costuras importam só na aerodinâmica, via C_d e C_L.

## 3. Momento de inércia `I = α·m·R²`

| Construção | α | Exemplo |
|---|---|---|
| Esfera maciça homogênea | 2/5 = 0,400 | bola-pula, golfe (≈), bola de gude |
| Casca infinitamente fina | 2/3 ≈ 0,667 | pingue-pongue, futebol, vôlei, basquete (≈) |
| Casca grossa (raio interno r) | `(2/5)·(1 − k⁵)/(1 − k³)`, com `k = r/R` | tênis (borracha de ~3 mm) |
| Duas camadas (núcleo + capa) | soma das contribuições (abaixo) | golfe e beisebol (refinamento) |

**Casca grossa** (dedução): `I = (2/5)·M·(R⁵ − r⁵)/(R³ − r³)`.
- Tênis, só a casca de borracha (R = 33,5 mm, t ≈ 3,2 mm): k = 0,904 → α ≈ 0,607.
- **Tênis real** (◐ pesquisa 4: núcleo de borracha de 42,7 g e ρ = 1254 kg/m³, mais ~15 g de feltro por fora): com o núcleo de raio externo ~31 mm, a parede sai com **~3,1 mm** (bate com a estimativa). O feltro é uma casca fina em R ≈ 32 mm. Resultado: **α ≈ 0,54**. A felpa pesa 1/4 da bola e muda α; por isso o modelo de camadas importa.
- O ar interno soma massa, mas quase nada de inércia, porque não gira junto de forma rígida (ver nota 4).

**Camadas**: com densidade ρᵢ e raios rᵢ₋₁ < r < rᵢ,
```
m = Σ ρᵢ·(4/3)π(rᵢ³ − rᵢ₋₁³)
I = Σ ρᵢ·(8/15)π(rᵢ⁵ − rᵢ₋₁⁵)          →  α = I/(m·R²)
```

## 4. Massa: derivada da construção, não digitada

Isto vale para todas as bolas. Ver [08](08_catalogo_bolas.md).

- **Maciça**: `m = ρ_mat · (4/3)πR³`.
  - Exemplo de uma amostra de golfe: 45,9 g e 42,67 mm dão ρ≈1130 kg/m³. **Não transferir essa densidade para uma superball ou bola-pula**; para o produto-alvo faltam massa e composição publicadas.
- **Casca + ar**: `m = ρ_casca · (4/3)π(R³ − (R − t)³) + m_ar`.
- **Massa do ar interno** (gás ideal):
  ```
  m_ar = p_abs · V_int / (R_esp · T)
  ```
  - Futebol: R = 0,11 m, V = 5,5 L, p_man = 0,8 bar, p_abs = 181 kPa → m_ar = 181 325·0,005545/(287,05·293,15) ≈ **12 g**, ~3 % da massa.
  - Basquete (0,55 bar, 7,4 L): ≈ 14 g.
  - **Consequência**: esvaziar uma bola de futebol de 0,8 bar para 0,2 bar tira cerca de 4 g, menos de 1 %. É desprezível para a dinâmica, mas sai de graça no modelo.
  - O ar interno quase não contribui para `I`: na rotação ele tende a ficar parado. Modelar o ar só como massa.

## 5. Energia (controle de qualidade e HUD)

```
E_cin  = ½·m·|v|²
E_rot  = ½·I·|ω|²
E_pot  = m·g·y
E_tot  = E_cin + E_rot + E_pot
```
Sem ar e com contatos perfeitamente elásticos (e = 1, μ = 0), `E_tot` precisa ficar constante. Esse é o primeiro teste do integrador ([07](07_integracao_numerica.md), [09](09_validacao.md)). Com ar e contatos reais, a energia perdida em cada mecanismo (arrasto, histerese, atrito) pode ser **contabilizada separadamente** e mostrada no HUD.

## 6. Contas de referência (sem ar)

Queda livre de uma altura h:
```
v_impacto = √(2gh)            → 3 m: v = √(2·9,80665·3) = 7,67 m/s
t_queda   = √(2h/g)           → 3 m: t = 0,782 s
```
Quiques sucessivos com restituição e constante (sem ar):
```
v_{n+1} = e·v_n
h_{n+1} = e²·h_n
Δt_{n+1} = e·Δt_n                    (tempo de voo entre quiques: Δt = 2v/g)
→ e = √(h_{n+1}/h_n) = Δt_{n+1}/Δt_n
tempo total até parar = Δt_1/(1 − e)  (série geométrica)
```
A relação `e = Δt_{n+1}/Δt_n` permite **medir e com o microfone do celular** ([09](09_validacao.md)).

## Quando isso deixa de valer
- Bolas não esféricas (rugby, futebol americano): o tensor de inércia não é isotrópico e o termo `ω × Iω` volta (precessão). Fora do escopo inicial.
- Durante o contato a bola deforma e `I` muda um pouco. Isso é desprezível para a dinâmica: a deformação entra só na força de contato e no visual.
