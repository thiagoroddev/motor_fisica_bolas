# 07 — Integração numérica

As fórmulas de 01 a 06 descrevem **taxas de variação**: forças e torques. O computador avança o estado em passos discretos `dt`. A escolha do método e do passo decide se a simulação é estável, realista e se a bola atravessa a parede ou não.

## 1. Estado de cada bola
```
x  (posição, 3 números)       v  (velocidade, 3)
q  (orientação, quatérnio)    ω  (velocidade angular, 3)
+ estado de contato: para cada superfície/bola em contato → v⁻ inicial, ξ tangencial, ∫F dt
```
**Precisão**: usar `f64` (`DVec3` do glam, que vem com o Bevy) **no estado físico**. Converter para `f32` só ao escrever o `Transform` de desenho. A soma de milhões de passos pequenos em f32 gera deriva visível.

## 2. Métodos de integração
| Método | Ordem | Energia em longo prazo | Custo | Uso |
|---|---|---|---|---|
| Euler explícito | 1 | **ganha** energia: explode | 1 avaliação | nunca |
| **Euler semi-implícito (simplético)** | 1 | oscila e não deriva | 1 avaliação | **padrão no voo e no contato** |
| Velocity Verlet | 2 | ótimo, simplético | 1 avaliação (reaproveita) | alternativa melhor |
| RK4 | 4 | deriva lentamente (não é simplético) | 4 avaliações | conferência, testes de precisão |

Euler semi-implícito:
```
v ← v + (F(x, v)/m)·dt
x ← x + v·dt                     (usa o v JÁ atualizado: é isso que o torna estável)
ω ← ω + (τ/I)·dt
q ← normalize(q + ½·(0, ω)⊗q·dt)
```
**Teste obrigatório**: com e = 1, μ = 0 e sem ar, uma bola quicando por 60 s precisa manter a energia em ±0,1 % ([09](09_validacao.md)). Com Euler explícito o teste falha (é a prova de que o teste funciona).

## 3. O passo de tempo é ditado pelo contato
Em voo as forças variam devagar, e 1 ms já é muito preciso. Mas o contato é uma mola rígida, e para resolver bem a oscilação durante o quique:
```
dt_contato ≤ t_c / 20        (≥ 20 passos por quique)
```
Estabilidade do Euler simplético numa mola: `dt < 2/ω_n = (2/π)·t_c`. O critério de 1/20 é por **precisão**, porque o e numérico precisa bater com o e físico.

| Bola | t_c | dt_contato | passos/s durante o contato |
|---|---|---|---|
| pingue-pongue | ~0,8 ms | 40 µs | 25 000 |
| golfe (a 40 m/s) | ~0,6 ms | 30 µs | 33 000 |
| tênis | ~4,8 ms | 240 µs | 4 200 |
| futebol | ~8,8 ms | 440 µs | 2 300 |
| basquete | ~12 ms | 600 µs | 1 700 |

**Estratégia: sub-passos adaptativos por bola.**
1. Passo físico fixo **dt_base = 1 ms** (1 kHz) para todas as bolas em voo.
2. Bola em contato, ou que vai entrar em contato dentro deste passo (CCD, §4): o passo dela se subdivide em `N = ceil(dt_base / dt_contato)` sub-passos, só para ela.
3. Bolas em contato **umas com as outras** dividem o mesmo sub-passo: usa-se o menor dos dois e ambas são integradas juntas.

Custo: uma bola em contato custa no máximo 40 avaliações por ms, e só durante os poucos ms do quique. Mesmo com 50 bolas, é desprezível para a CPU.

## 4. Tunelamento e detecção contínua de colisão (CCD)
A 30 m/s, com dt = 1 ms, a bola anda 3 cm por passo, mais que o raio do pingue-pongue (2 cm). Um teste "há sobreposição agora?" pode **pular a parede**. A geometria aqui é simples, e o instante exato do toque tem solução analítica:

**Esfera–plano** (velocidade quase constante dentro do passo):
```
s(t) = n̂·(x + v·t) − d − R = 0   ⇒   t* = (R − (n̂·x − d)) / (n̂·v)      só se n̂·v < 0
contato no passo se 0 ≤ t* < dt
```
**Esfera–esfera**:
```
Δx = x₂ − x₁,  Δv = v₂ − v₁,  r = R₁ + R₂
|Δx + Δv·t|² = r²   ⇒   a t² + 2b t + c = 0
a = Δv·Δv,  b = Δx·Δv,  c = Δx·Δx − r²
t* = (−b − √(b² − a·c)) / a            (só se b < 0 e b² − a·c ≥ 0)
```
Procedimento: integrar o voo até `t*`, trocar para sub-passos de contato e seguir.

## 5. Desacoplar física de render (Fix Your Timestep)
O monitor roda a 60/120/144 Hz e a física a 1 kHz. O padrão é:
1. Acumular o tempo real decorrido (`Time<Virtual>` do Bevy, que permite **câmera lenta**).
2. Executar quantos passos físicos fixos couberem.
3. Para desenhar, **interpolar** entre o estado anterior e o atual com a fração restante, para não haver tremedeira.

No Bevy: `FixedUpdate` com `Time<Fixed>` (ver `examples/movement/physics_in_fixed_timestep.rs` no repositório do Bevy, que mostra o acúmulo e a interpolação).
- Para ir a 1 kHz, há dois caminhos: configurar `Time::<Fixed>::from_hz(1000.0)` ou, mais simples e eficiente, rodar o `FixedUpdate` a 60 Hz executando ~16 passos de 1 ms em laço próprio.
- **Decisão**: laço próprio dentro de um único sistema (menos overhead do ECS por passo).

**Câmera lenta**: `Time<Virtual>::set_relative_speed(0.001)` faz 1 s real valer 1 ms simulado, e um quique de futebol (9 ms) dura 9 s na tela. A física continua com o mesmo dt, então o resultado é **idêntico** ao da velocidade normal (determinismo).

## 6. Ordem das operações em um passo físico
```
para cada bola:
    F, τ ← gravidade + empuxo + arrasto + Magnus + decaimento de spin          (02)
para cada par em contato (bola–parede, bola–bola):
    F_n ← modelo normal (03/04), F_t ← atrito contínuo se aplicável (05)
    acumular em F, τ das bolas envolvidas
integrar v, x, ω, q (Euler simplético)                                         (§2)
eventos:
    início de contato  → registrar v⁻ (para χ), zerar ξ e ∫F dt
    fim de contato     → aplicar impulso tangencial (modelo impulsivo de 05)
                         registrar e medido, t_c medido e F_max (HUD/gráfico)
CCD para o próximo passo → decidir sub-passos                                  (§3, §4)
```

## 7. Determinismo e testes
- Mesmo estado inicial e mesmo dt dão **o mesmo resultado**, bit a bit (sem paralelismo não determinístico no solver). Isso permite testes automatizados exatos e repetir um lance.
- Os testes de [09](09_validacao.md) rodam **sem janela** (só o solver, como biblioteca Rust pura). Por isso o solver fica num módulo sem dependência do Bevy, e o Bevy só o chama.
