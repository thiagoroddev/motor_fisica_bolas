# Relatório SPIKE · Física Ambiental na Bola de Sorteio (`66 g` / `Ø 50 mm`)

- **Data:** 2026-12-03
- **Tarefa:** `TASK-SPIKE-002` (Fatia 1 de `PLAN-2026-12-03--ambiente-real-loca`)
- **Código do experimento:** `src/physics/spike_ambiente.rs` (`#[cfg(test)]`, zero bytes no binário de produção)
- **Amostra total executada:** **200 sorteios completos de 6 bolas** (`1.200` bolas capturadas) em `--release` (`632,6 s` de relógio paralelo em CPU) + **6 contraprovas exatas** de cruzamento do `pino_trava` (`22,9 s`), sobre as 10 sementes canônicas `2026..=2035`.

---

## 1. Pergunta Respondida pelo SPIKE

> *Aplicar gravidade local `g(φ, h)` (WGS84), densidade e viscosidade do ar úmido `ρ(T, P, RH)` / `μ_ar(T)` (Magnus-Tetens + Sutherland), variação térmica viscoelástica de restituição `e(T)` na borracha natural e variação limitada de atrito `μ(RH, poeira)` em cidades extremas preserva `100%` dos invariantes do globo Stresa e gera divergência caótica real para a mesma semente?*

### Resposta curta (veredito empírico)

- **Modo A · Estúdio Climatizado (`g(φ, h)` + `ρ(21 °C, P_sup, 50% RH)` + `μ_ar` — somente leis físicas exatas): APROVADO COM `100%` (`50/50` sorteios perfeitos).**
  - Zero regressão mecânica (`0` pulos de pino, `0` capturas vazias, `0` duplas, `0` bolas fora, `0,35 s` nos 10 tubos em todos os 50 sorteios);
  - **`50/50` (`100%`) de divergência caótica real** frente ao padrão ISA (mesmo São Paulo vs ISA muda `10/10` sorteios);
  - Determinismo bit-a-bit `100%` preservado ao repetir `(semente, cidade)`.
- **Modo B1 · Temperatura externa no COR da borracha `e(T)`: NÃO RECOMENDADO COMO PADRÃO (e só opcional se desejado).**
  - Gera **efeito macroscópico mensurável** na mistura: frio (`Oslo 2 °C`, `e × 0,937`) eleva a fração acima do centro (`11,2% → 12,8%`), enquanto calor (`Cairo 38 °C`, `e × 1,060`) reduz (`11,2% → 10,2%`) e causou **`1` captura vazia (`Vz = 1`)** em Cairo. Além disso, contradiz o fato real de estúdios de TV serem climatizados (`~21 °C`).
- **Modo B2 / Modo B · Umidade e Poeira no atrito `μ(RH, poeira)`: REPROVADO PARA PRODUÇÃO (descartar da física, manter apenas na semente).**
  - Reduzir o atrito da borracha contra a calha/acrílico (`μ_mul < 1,0`) faz a bola chegar mais rápido ao `pino_trava` (`Ø 4,34 mm × 17,24 mm`) e **provocou passagem real por cima/lado do pino ainda levantado**, confirmada subpasso-a-subpasso no plano `z = z_pino_m`: `1/10` em La Paz (Modo B), `1/10` em Oslo (Modo B2) e **`3/10` em Oslo no Estresse Exagerado (`μ_mul = 0,952`)**.

---

## 2. Tabelas Completas Medidas (`--release`, 10 sementes `2026..=2035`)

Legenda das colunas:
- `6/6`: sorteios concluídos com 6 dezenas únicas e 6 bolas na bandeja
- `Tubos`: pior tempo entre as 10 sementes para esvaziar os 10 tubos após abrir travas (limite `< 1,00 s`)
- `KE_mix`: energia cinética média durante `Mixing` (`J`)
- `Acima`: fração média de bolas acima do eixo na mistura (`%`)
- `Fo`: bolas fora da câmara · `Du`: capturas duplas · `Vz`: capturas vazias · `Pl`: cruzamentos do `pino_trava` com o pino levantado
- `PenM`: maior penetração na parede (`mm`) · `Div`: sementes (de 10) cujo resultado de 6 dezenas diferiu do Padrão ISA

### 2.1 Linha de Base (Padrão ISA Atual do Motor)

| Cidade | `g` (m/s²) | `ρ_ar` (kg/m³) | `e_mul` | `μ_mul` | `6/6` | `Tubos` | `KE_mix` | `Acima` | `Fo` | `Du` | `Vz` | `Pl` | `PenM` | `Div` |
|---|---:|---:|---:|---:|:---:|---:|---:|---:|---:|---:|---:|---:|---:|:---:|
| **Padrão ISA** | 9,8066 | 1,204 | 1,000 | 1,000 | 10/10 | 0,35 s | 3,77 J | 11,2% | 0 | 0 | 0 | 0 | 7,9 mm | 0/10 |

### 2.2 Modo A · Estúdio Climatizado (`g(φ, h)` + `ρ(21 °C, P_sup, 50% RH)` + `μ_ar`) — **50/50 PERFEITOS**

| Cidade | `g` (m/s²) | `ρ_ar` (kg/m³) | `e_mul` | `μ_mul` | `6/6` | `Tubos` | `KE_mix` | `Acima` | `Fo` | `Du` | `Vz` | `Pl` | `PenM` | `Div` |
|---|---:|---:|---:|---:|:---:|---:|---:|---:|---:|---:|---:|---:|---:|:---:|
| **São Paulo/SP** | 9,7862 | 1,093 | 1,000 | 1,000 | **10/10** | 0,35 s | 3,80 J | 11,4% | 0 | 0 | 0 | **0** | 4,5 mm | **10/10** |
| **Manaus/AM** | 9,7802 | 1,180 | 1,000 | 1,000 | **10/10** | 0,35 s | 3,83 J | 11,6% | 0 | 0 | 0 | **0** | 9,7 mm | **10/10** |
| **La Paz (BO)** | 9,7733 | 0,767 | 1,000 | 1,000 | **10/10** | 0,35 s | 3,83 J | 11,5% | 0 | 0 | 0 | **0** | 3,4 mm | **10/10** |
| **Oslo (NO)** | 9,8190 | 1,197 | 1,000 | 1,000 | **10/10** | 0,35 s | 3,79 J | 11,5% | 0 | 0 | 0 | **0** | 12,4 mm | **10/10** |
| **Cairo (EG)** | 9,7932 | 1,188 | 1,000 | 1,000 | **10/10** | 0,35 s | 3,79 J | 11,4% | 0 | 0 | 0 | **0** | 13,1 mm | **10/10** |

### 2.3 Modo B · Ambiente Aberto Completo (`g + ρ(clima) + e(T) + μ(RH, poeira)`)

| Cidade | `g` (m/s²) | `ρ_ar` (kg/m³) | `e_mul` | `μ_mul` | `6/6` | `Tubos` | `KE_mix` | `Acima` | `Fo` | `Du` | `Vz` | `Pl` | `PenM` | `Div` |
|---|---:|---:|---:|---:|:---:|---:|---:|---:|---:|---:|---:|---:|---:|:---:|
| **São Paulo/SP** | 9,7862 | 1,091 | 1,004 | 0,986 | 10/10 | 0,35 s | 3,77 J | 11,4% | 0 | 0 | 0 | 0 | 9,4 mm | 10/10 |
| **Manaus/AM** | 9,7802 | 1,121 | 1,046 | 0,972 | 10/10 | 0,35 s | 3,82 J | 10,5% | 0 | 0 | 0 | 0 | 8,4 mm | 10/10 |
| **La Paz (BO)** | 9,7733 | 0,800 | 0,965 | 1,003 | 10/10 | 0,35 s | 3,80 J | 12,1% | 0 | 0 | 0 | **1** | 12,6 mm | 10/10 |
| **Oslo (NO)** | 9,8190 | 1,283 | 0,937 | 0,984 | 10/10 | 0,35 s | 3,80 J | 12,9% | 0 | 0 | 0 | 0 | 6,8 mm | 10/10 |
| **Cairo (EG)** | 9,7932 | 1,123 | 1,060 | 0,989 | 10/10 | 0,35 s | 3,83 J | 10,3% | 0 | 0 | 0 | 0 | 3,7 mm | 10/10 |

### 2.4 Isolamento de Causa (Modo B1: Só `e(T)` vs Modo B2: Só `μ` vs Estresse Exagerado)

| Experimento / Cidade | `e_mul` | `μ_mul` | `6/6` | `Tubos` | `KE_mix` | `Acima` | `Vz` | `Pl` | `Div` |
|---|---:|---:|:---:|---:|---:|---:|---:|---:|:---:|
| **B1 (Só `e(T)`) · La Paz** | 0,965 | 1,000 | 10/10 | 0,35 s | 3,82 J | 12,2% | 0 | 0 | 10/10 |
| **B1 (Só `e(T)`) · Oslo** | 0,937 | 1,000 | 10/10 | 0,35 s | 3,82 J | 12,8% | 0 | 0 | 10/10 |
| **B1 (Só `e(T)`) · Cairo** | 1,060 | 1,000 | 10/10 | 0,35 s | 3,85 J | 10,2% | **1** | 0 | 10/10 |
| **B2 (Só `μ`) · La Paz** | 1,000 | 1,003 | 10/10 | 0,35 s | 3,81 J | 11,4% | 0 | 0 | 10/10 |
| **B2 (Só `μ`) · Oslo** | 1,000 | 0,984 | 10/10 | 0,35 s | 3,76 J | 11,2% | 0 | **1** | 10/10 |
| **B2 (Só `μ`) · Cairo** | 1,000 | 0,989 | 10/10 | 0,35 s | 3,80 J | 11,5% | 0 | 0 | 10/10 |
| **Estresse · La Paz** | 0,935 | 1,008 | 10/10 | 0,35 s | 3,81 J | 12,6% | 0 | 0 | 10/10 |
| **Estresse · Oslo** | 0,883 | 0,952 | 10/10 | 0,35 s | 3,81 J | 13,6% | 0 | **3** | 10/10 |
| **Estresse · Cairo** | 1,117 | 0,968 | 10/10 | 0,40 s | 3,99 J | 9,5% | 0 | 0 | 10/10 |

### 2.5 Contraprova Exata Subpasso-a-Subpasso no Plano `z = z_pino_m` (`spike_verificar_casos_pino_trava`)

Para descartar qualquer artefato de amostragem de `50 ms`, re-executamos os 5 casos sinalizados verificando **a cada subpasso físico (`1/960 s`)** o cruzamento geométrico exato `z_anterior <= z_pino_m && z_atual > z_pino_m` com `ROTOR_PINO.origem.y > -0,002` (pino totalmente erguido):

- `La Paz (Modo B, sem=2027)` → **`pulou_pino_exato = 1`** (confirmado real)
- `Oslo (Modo B2, sem=2035)` → **`pulou_pino_exato = 1`** (confirmado real)
- `Oslo (Estresse, sem=2026)` → **`pulou_pino_exato = 1`** (confirmado real)
- `Oslo (Estresse, sem=2027)` → **`pulou_pino_exato = 1`** (confirmado real)
- `Oslo (Estresse, sem=2033)` → **`pulou_pino_exato = 1`** (confirmado real)
- `Cairo (Estresse, sem=2026)` → `pulou_pino_exato = 0`

**Achado colateral útil para o projeto:** a margem geométrica do `pino_trava` atual (`Ø 4,34 mm × 17,24 mm`, ajustado na `TASK-RF-043`) é estável em `100%` do Modo A (`50/50`) e do Padrão ISA (`10/10`), mas é sensível à redução do atrito na calha (`μ_mul < 1,0`). Qualquer redução futura de atrito da calha exige revalidar retenção no `pino_trava`.

---

## 3. Recomendação Objetiva para o Épico (`PLAN-2026-12-03--ambiente-real-loca`)

| Variável | Vai para a **Semente** (Fatia 2)? | Vai para a **Física** (Fatia 4)? | Justificativa empírica |
|---|:---:|:---:|---|
| **Gravidade local `g(φ, h)` (WGS84)** | **SIM** | **SIM (padrão)** | Fórmula exata, `50/50` perfeito no Modo A, `100%` de divergência caótica real e determinismo bit-a-bit intacto. |
| **Densidade/viscosidade do ar úmido `ρ(T, P, RH)` / `μ_ar(T)`** | **SIM** | **SIM (padrão)** | Fórmula exata, custo zero (`FluidEnvironment` já usa), `50/50` perfeito no Modo A. |
| **Temperatura externa no COR `e(T)`** | **SIM** | **NÃO por padrão** *(no máximo opcional desligado)* | Em estúdio climatizado a temperatura da bola não é `2 °C` nem `38 °C`; além disso gerou `1` captura vazia em Cairo (`38 °C`). |
| **Umidade e poeira no atrito `μ(RH, poeira)`** | **SIM** | **DESCARTADO da física** | Sem lei universal indoor e causou passagens reais sobre o `pino_trava` (`1/10` em B/B2 e `3/10` no estresse). |

---

## 4. Revisão posterior · `TASK-BG-004` (03/12/2026)

**A recomendação da seção 3 para `e(T)` e `μ(RH, poeira)` foi superada.** O mantenedor questionou o resultado: na máquina real, umidade não faria a bola passar pelo pino. O rastreamento 3D dos 5 casos mostrou a bola subindo devagar (8 a 23 cm/s) sobre um pino cujo topo ficava 10,5 mm abaixo do equador dela, embalada pela rampa interna da torre a 23,3°.

Correção geométrica (`TASK-BG-004`): rampa interna a 7,83° em trilho V contínuo e pino 8 mm mais alto (topo 22,5 mm acima da base da bola). Reteste (`spike_reteste_pino_completo`, `--release`): **110 de 110** sorteios perfeitos nos modos B, B2 e Estresse Exagerado, sem pulo de pino, captura vazia ou bola fora.

Com isso, `e(T)` e `μ(RH, poeira)` entraram no modo padrão `Ambiente Real` da `TASK-RF-045`. A captura vazia de Cairo no modo B1 (seção 2.4) não se repetiu no reteste do modo B (que inclui `e(T)`), mas o modo B1 isolado não foi reexecutado.

---

## 5. Reteste pelo caminho de produção · `TASK-TEST-001` (05/12/2026)

A revisão geral `RG-001` (achado `RG-001-A02`) mostrou que este SPIKE tinha cópias próprias das fórmulas e da montagem do globo, diferentes da produção: atrito pela poeira em vez do maior entre poeira e PM10, sem limites de entrada, ordem de montagem diferente. O reteste da seção 4 validou essa cópia.

Na `TASK-TEST-001` o SPIKE passou a usar `ambiente.rs` e `Globe::novo_sorteio_com_parametros` (a mesma montagem do jogo), e o reteste ganhou asserção. Resultado em `--release` (380 s):

| Modo | Sorteios | Resultado |
|---|---|---|
| B · Ambiente Real (5 cidades) | 50 | 50/50, 0 pulos de pino, 0 vazias, 0 fora |
| B2 · só atrito (3 extremos) | 30 | 30/30 |
| Estresse exagerado (3 extremos) | 30 | 30/30 |

A suíte normal ganhou `sorteio_completo_no_ambiente_real_segura_o_pino` (Cairo, modo padrão do jogo). Mutação de controle: com o pino 16 mm mais baixo, esse teste acusa 6 pulos de pino.
