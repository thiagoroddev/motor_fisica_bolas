# Relatório Técnico · Desempenho, Física Geral e Alinhamento de Colisores (`--sorteio`)

- **Data:** 2026-12-01
- **Tarefa relacionada:** `TASK-RF-031` (`docs-mentor/tarefas/abertas/TASK-RF-031.md`)
- **Ramo:** `feat/terceiro-globo-catraca`
- **Escopo:** Consolidação técnica das investigações, medições, correções de física, auditoria geral do solver e alinhamento 3D dos colisores do globo `th-2.8.1` (`globo_stresa_th.glb`).

## Destino

- **Tarefa:** incorporado ao histórico e às entregas da tarefa `TASK-RF-031` (`docs-mentor/tarefas/abertas/TASK-RF-031.md`).

---

## 1. Resumo Executivo

Este relatório consolida os diagnósticos e evidências coletados durante a evolução do modo `--sorteio`:

1. **Telemetria em tempo real (`[F9]`) e ocultação da HUD (`[X]`/`[F10]`):** instrumentação do loop de física e frame pacing com `Time<Real>` em janelas estáveis de `0,5 s`, `1% low`, `mín 5s`, `pior 5s` e `pico 5s`.
2. **Suavidade de rotação e sincronização da retomada:** velocidade lenta elevada em +50% (`4,5 → 6,75 rpm`), curva em S (`smoothstep`) nas acelerações/frenagens e retomada sincronizada no cruzamento da próxima pá sobre o furo (`270°`).
3. **Otimização exata de pilha densa e frame pacing:** eliminação do colapso de FPS na fase lenta (`25,7 → 70–117 FPS`), redução da razão CPU/tempo simulado no `--benchmark-sorteio` de `0,708` para `< 0,40` (meta `≤ 0,50`), repouso antecipado em `Finishing` (60/60 bolas dormindo) e trava `Time::<Virtual>::set_max_delta(1/30 s)` contra espiral da morte.
4. **Pás `th-2.8.1` simetrizadas (3×120°):** extração da pá editada mais limpa (Setor 0) de `assets/sorteio/globo3-catraca-completo-editato-th-2.8.1-atual.blend` com replicação exata a `0°`, `120°` e `240°` em `assets/sorteio/globo_stresa_th.glb` (sem sobrescrever nenhum `.blend` do mantenedor).
5. **Números grandes sublinhados nas bolas (`src/sorteio/mod.rs`):** textura ampliada de `256×192` para `512×384`, dígitos `0–9` em SDF vetorial anti-aliased com traço preto sublinhado, fiéis à referência da Mega-Sena.
6. **Correção da queda nos 10 tubos de carga (efeito orbital de Routh):** eliminação do travamento/oscilação lateral na boca inferior dos tubos; todas as 10 sementes (`2026..=2035`) agora esvaziam em `0,33–0,53 s`.
7. **Auditoria geral da física e alinhamento 3D exato do colisor do agitador:** identificada e corrigida a causa raiz de bolas atravessadas pela haste visual (`21`, `28`) e retidas sobre uma prateleira invisível (`40`, `44`) na semente `2030`: a haste e o pedestal analíticos estavam no plano `0,00°`, deslocados `24,5 mm` (`5,72°`) em relação à haste visual real de `th-2.8.1`.

---

## 2. Desempenho e Frame Pacing (`20b912a`, `eab923b`, `2d91a90`, `ee09cc8`)

### Diagnóstico inicial (baseline antes da otimização)
- **Mistura rápida (`57,0 rpm`):** `185,7 FPS`, física em `2,52 ms/passo` (pico `3,90 ms`), 37 ilhas ativas, 2 pares em contato.
- **Captura lenta (`4,5 rpm` / `6,75 rpm`):** queda para `25,7–32,0 FPS` (`31–39 ms/frame`), física em `3,74–3,88 ms/passo` com picos de `5,34–5,81 ms` (acima do orçamento de `4,17 ms` para 240 Hz), gerando 6 a 10 passos fixos/frame (espiral da morte).
- **Benchmark completo (`--benchmark-sorteio`):** `0,708` (`48,38 s` decorridos para `68,3 s` simulados), acima da meta `≤ 0,50`.

### Otimizações aplicadas (100% exatas, determinismo bit-a-bit preservado)
- `ZONA_CALHA` (`8`) isolando `ROTOR_ESTRUTURA`, `ROTOR_CALHA` e `ROTOR_PINO` da fase larga das 54 bolas na câmara.
- Pré-cálculo das esferas envolventes (1×/subpasso) e rotações dos 6 rotores (1×/micro-passo) em buffers pré-alocados (zero alocação no loop).
- Reaproveitamento de `Toque` de fronteira (`ContatoFronteira.toque_atual`) e geometria de pares (`geom_pares`) entre a detecção de contatos e a 1ª metade do Velocity-Verlet.
- Descarte por `length_squared` em `formar_ilhas` e `integrar_ilha`, caminho rápido sem `libm::powf` para expoente Hertziano `n = 1,5`, e pulo das 5 rotinas de planos quando `planes.is_empty()`.
- Repouso antecipado em `Finishing` assim que `ROTOR_RODA` e `ROTOR_AGITADOR` atingem `giro == 0.0`, com despertar automático (`scene.wake`) abaixo da câmara quando `ROTOR_PINO.origem.y` se move.
- Proteção `Time::<Virtual>::set_max_delta(1/30 s)` (máximo de 8 passos fixos por frame) e telemetria estável em janela de `0,5 s` via `Time<Real>`.

### Comparativo medido (`--release`, i5-10400F + RX 6600)

| Cenário / Métrica | Antes | Depois | Ganho |
|---|---:|---:|---|
| `--benchmark-sorteio` (razão, meta `≤ 0,50`) | `0,708` | **`0,358–0,366`** | **~1,95× mais rápido** |
| Mistura rápida (`57,0 rpm`) — física / passo | `2,52 ms` (pico `3,90`) | **`1,41 ms` (pico `3,01`)** | **1,79× mais leve** |
| Captura lenta (`6,75 rpm`, 66–83 pares) — FPS | `25,7 FPS` | **`69,9–117,4 FPS`** | **2,7× a 4,5× mais FPS** |
| Captura lenta — física / passo | `3,88 ms` (pico `5,34`) | **`2,23 ms` (pico `3,30`)** | Pico sempre `< 4,17 ms` |
| Pós-sorteio (`Finished`, 10 s simulados) | `2,40 s` | **`0,34 s` (`0,11 ms/passo`, 60/60 dormindo)** | **7× mais rápido** |

---

## 3. Correção da Queda nos Tubos de Carga (`af52b75`)

### Causa raiz
- Nos 10 tubos verticais estreitos (`R_tubo = 28,5 mm`, folga radial de `3,5 mm` para bola de `25 mm`), uma pequena perturbação tangencial (`~0,25 m/s`, observada na bola 52 da semente `2028`) acoplava a bola no **efeito giroscópico/centrífugo de Routh**: a força centrífuga contra a parede côncava chegava a `~1,8 g`, que combinada com `μ = 0,90` e resistência ao rolamento plana de `0,003` sustentava uma órbita helicoidal lenta por `1,58 s`.
- Além disso, em `Tambor::toque_parede`, a janela circular de abertura na casca testava apenas a projeção radial da esfera, podendo recolocar contato lateral nos tubos das extremidades inclinadas antes da saída completa.

### Solução e evidência
1. `Tambor::toque_parede` (`src/physics/kinematic.rs`): cala a parede do tambor também enquanto o centro da bola está dentro da projeção cilíndrica vertical `(d.x - f.x, d.z - f.z) < f.raio` de cada furo dos tubos.
2. Tubos verticais de carga (`src/physics/globe.rs`): aplicado material conformal côncavo (`rolling_resistance_mult: 12.0`, acrílico polido `mu_static: 0.45 / mu_kinetic: 0.35`) restrito exclusivamente aos 10 tubos de carga (sem alterar câmara, pás, catraca ou rampas).
3. Teste de regressão multi-semente `sorteio_bolas_caem_dos_tubos_sem_se_debater` (10 sementes `2026..=2035`): todas esvaziam de forma limpa em **`0,33 s` a `0,53 s`** após a abertura das travas (semente `2028` caiu de `1,58 s` para `0,53 s`; semente `2030` em `0,48 s`).

---

## 4. Auditoria Geral da Física (Todos os Modos) e Colisor 3D do Agitador

Motivação: nos testes manuais na semente `2030`, bolas pararam aparentemente sem apoio sobre a pá lateral (`40`, `44`) e bolas (`21`, `28`) apareceram atravessadas pela haste metálica visual.

### 4.1 Auditoria do solver geral (`solver.rs`, `ball_contact.rs`, `scene.rs`, `kinematic.rs`)
- **Integrador Velocity-Verlet contínuo, contato Hertz/Hunt-Crossley, atrito tangencial Mindlin-Deresiewicz e resistência ao rolamento/pivô:** íntegros em todos os modos (solo, bancada, biomecânica e sorteio).
- **Sistema de repouso por ilhas (`atualizar_repouso` em `scene.rs`):** usa `LIMIAR_DE_REPOUSO = 0,01 m/s` e `TEMPO_PARA_DORMIR = 0,5 s` e só coloca uma ilha em repouso quando todas as bolas da ilha ficam abaixo do limiar durante meio segundo contínuo. Uma bola livre numa rampa de `1°` acelera `~0,12 m/s²` e nunca dorme no ar.
- **Observação registrada sobre `support_force` (`src/physics/solver.rs:1639`):** a normal de atrito soma `(-g · n).max(0) * m` sempre que `delta > 0` para evitar afundamento estático em repouso. Em toques rasos inclinados, isso reforça levemente o atrito inicial, mas não é capaz de deter uma esfera rolando livremente sem batente geométrico.
- **Demais colisores do globo (`roda_de_pas`, `camara`, `catraca`, `calha`, `pino`, `zig-zag`):** auditados contra `globo_stresa_th.glb` no Blender; a roda traseira de 4 pás está simétrica em todos os 4 setores (`0,0°..+17,6°`, `z = -300..+17 mm`) e aderente ao JSON.

### 4.2 Causa raiz exata no agitador frontal (`th-2.8.1`)
Ao sobrepor os colisores analíticos diretamente sobre a malha visual real de `assets/sorteio/globo3-catraca-completo-editato-th-2.8.1-atual.blend` no Blender, constatou-se um **desalinhamento geométrico de `24,5 mm` (`5,72°`)**:

| Elemento (Setor 0) | Malha visual real (`th-2.8.1`) | Colisor antigo (desalinhado) | Colisor corrigido (alinhado) |
|---|---|---|---|
| Base da haste | `(12,3, -0,3, -263,6) mm` (`-1,49°`) | `(26,0, 0,0, -250,0) mm` (`0,00°`) | **`(12,3, -0,3, -263,6) mm` (`-1,49°`)** |
| Ponta da haste | `(245,0, +24,5, +155,3) mm` (`+5,72°`) | `(247,0, 0,0, +155,0) mm` (`0,00°`) | **`(245,0, +24,5, +155,3) mm` (`+5,72°`)** |
| Pedestal da asa | Plano da haste (`+4,9°`), `r = 246 → 309 mm` | Em `0,00°` (24,5 mm abaixo da haste) | **`+4,9°`, partindo exato da ponta da haste** |
| Início da pá (`asa`) | `+2,5°` a `+24,2°` (`z = 171 mm`) | `0,0°` a `+23,8°` (sobrava abaixo da malha) | **`+2,5°` a `+24,2°` (`122 × 162 mm`, concha `10,5°`)** |
| Abas laterais | Rasas e abertas na edição `th-2.8.1` | `22 mm` a `35°` (sobravam além da pá) | **`16 mm` abertas a `42°` (dentro da malha)** |

**Explicação física dos 3 prints do mantenedor:**
- Como `24,5 mm` equivale a praticamente **1 raio inteiro de bola (`25 mm`)**, as bolas `21` e `28` encostavam fisicamente na haste invisível em `0,00°` enquanto a haste visual real em `+5,72°` passava **exatamente pelo centro delas**.
- As bolas `40` e `44` apoiavam-se sobre o **pedestal invisível em `0,00°`** e a sobra retangular inferior do bloco antigo da pá — criando uma prateleira fantasma logo abaixo da silhueta visual da pá onde as bolas realmente pararam e entraram em repouso.

### 4.3 Correção aplicada e validação
- `src/physics/globe.rs`: adicionados campos polares opcionais `base_angulo_graus`, `ponta_angulo_graus` (`HastesConfig`) e `angulo_inicio_graus`, `pedestal_angulo_graus` (`AsaConfig`) para posicionar haste, pedestal, placa e abas diretamente nas coordenadas 3D da malha `th-2.8.1`.
- `assets/sorteio/globo_stresa.json`: preenchidas as cotas medidas diretamente da malha `th-2.8.1` simetrizada.
- Testes atualizados/adicionados em `src/physics/globe.rs`:
  - `globo_geometria_bate_com_o_json`: valida base da haste, ponta da haste e início exato do pedestal em 3D.
  - `sorteio_bolas_nao_atravessam_haste_alinhada_do_agitador`: solta bolas diretamente sobre o trecho real em `+5,72°` da haste parada e garante distância mínima `>= r_bola + r_haste - 2 mm`.
- **Conferência de sobreposição 3D (Raio-X no Blender):** o colisor verde corrigido encaixa-se integralmente dentro da haste, pedestal, pá e abas da malha visual cinza `th-2.8.1`.

---

## 5. Validação Final desta Rodada

- `cargo clippy -- -D warnings`: aprovado sem alertas.
- `cargo test --quiet`: **192 aprovados, 0 falhas, 4 ignorados** (`34,15 s`).
- `cargo run --release --quiet -- --benchmark-sorteio`: 6 números `[13, 58, 41, 3, 5, 27]`, `67,4 s` simulados em `24,11 s` decorridos (**razão `0,358`**, orçamento `≤ 0,50`), `6` na bandeja, `54` na câmara, `0` fora, `0` capturas vazias, `0` múltiplas, `15,2%` acima do centro na mistura (`telemetry/benchmark_sorteio.json`).
- `node mentor.mjs verificar`: **APROVADO** (todas as 5 famílias, incluindo `docs-mentor/rascunhos/analises/relatorios/` sem alertas no `doctor`).
- Conferência visual no Blender (Raio-X dos colisores) e no Bevy (`--release`, `--sorteio --iniciar --foco 3 --captura`): colisor verde alinhado dentro da malha cinza `th-2.8.1` e sorteio completo sem bolas presas nas pás ou atravessadas pela haste.
