# TASK-SPIKE-002 · SPIKE headless de física ambiental na bola de sorteio (66 g)

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-12-03--ambiente-real-localidade-e-entropia-sorteio.md
<!-- mentor:plano:inicio sha256="e04c390c3f8f4cfa624a06524f82a87e12e11414238d0aad7354d4153820daed" -->

# Épico · Ambiente Real, Localidade do Estúdio e Vibração Estrutural do Globo (`--sorteio`)

- **Data:** 2026-12-03
- **Status:** Épico estruturado em ondas (Nível 1); decisões de escopo do mantenedor registradas em 03/12/2026; **Fatia 1 (SPIKE headless da física)** escolhida como primeira entrega
- **Pesquisa técnica base:** `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/08 - Ambiente real, entropia em tempo real e impacto fisico na bola de sorteio.md`
- **Documentação atual de referência:** `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Como funciona o sorteio e a aleatoriedade.md`

---

## 1. Pedido e Diretrizes do Mantenedor

> "agora quero implementar coisas que tornem a semente ainda mais aleatória. Eu pensei em obter dados da realidade, assim como é na realidade, que pressão, umidade, temperatura, poeira, gravidade pela altura em relação ao nível do mar, influenciam. (...) minha ideia era apenas tornar a semente aleatória, vc sugeriu incluir nos cálculos físicos também, isso precisa de pesquisa de fórmulas e testes. vamos testar. preciso de planejamento antes que diga como isso afetaria a bola. Escolher local por país, estado, cidade dentro dos disponíveis, pode ter busca por nome. sempre abre o jogo em uma brasileira por sorteio via código."

**Decisões fechadas pelo mantenedor (03/12/2026):**
1. **Recorte físico rigoroso:** entra **somente o que fisicamente atua sobre a bola dentro do globo** — **excluídos** vento externo (`wind_speed_10m`), vento solar (`NOAA`) e sismos (`USGS`).
2. **Nova frente incluída no épico:** **vibração estrutural do próprio globo** causada pela rotação do motor/rotores e pelos impactos das bolas na carcaça (observável nos vídeos reais dos sorteios).
3. **Ordem de execução:** começar pelo **SPIKE headless da física ambiental** para medir com números reais o impacto na bola antes de integrar na produção.
4. **Enquadramento:** tratado formalmente como **Épico** em ondas sucessivas (*Rolling Wave Planning*).

---

## 2. Problema Real e Comparação de Alternativas Profissionais

### Problema que queremos resolver
Hoje (`src/sorteio/mod.rs` e `src/physics/globe.rs`), a física do sorteio é caótica e sensível à semente, mas a **origem da semente** é fixa/sequencial (`2026`, depois `+1009` a cada novo globo ou reinício). O mantenedor quer que cada sorteio nasça de entropia real ligada ao local onde o "estúdio" está operando — e quer avaliar com dados, fórmulas e testes se também faz sentido refletir o ambiente físico daquela cidade na bola de borracha de `66 g`.

### Alternativas profissionais comparadas

| Alternativa | Descrição técnica | Prós | Contras / Custos ocultos |
|---|---|---|---|
| **A · Só CSPRNG local do SO (`getrandom`)** | Substituir `2026` / `+1009` por 64 bits de `/dev/urandom` (Linux/Windows CSPRNG) a cada novo sorteio. | Zero latência, 100% offline, criptograficamente imprevisível, zero dependência HTTP, zero UI nova. | Não atende à experiência desejada pelo mantenedor de escolher a localidade real do estúdio nem de incorporar dados vivos da localidade (pressão, temperatura, umidade, altitude, poeira). |
| **B · Semente com Entropia Real + Localidade (sem mexer na física)** *(núcleo original do pedido)* | Seletor `País → Estado → Cidade` + busca por nome + cidade brasileira aleatória na abertura + fetch assíncrono de clima/poeira/altitude (Open-Meteo + IBGE), misturado com CSPRNG do SO via `BLAKE3`/`SHA-256` para gerar `semente_u64`. Física permanece no padrão ISA validado. | **Risco zero** de regressão nos 201+ testes nem na calibração do globo/`pino_trava`; replay 100% idêntico só com `semente_u64`; atende integralmente à ideia original; funciona offline com fallback suave. | A cidade escolhida muda a semente e a narrativa/telemetria do estúdio, mas a física da bola em La Paz e em Oslo continua sob `g = 9,80665` e `ρ = 1,204`. |
| **C · Abordagem em Duas Camadas: B + SPIKE de Física Ambiental Graduada** *(recomendada para decisão informada)* | Entregar **Camada 1 (Localidade + Semente Criptográfica)** de forma limpa e estável; em seguida rodar um **SPIKE headless** (`cargo test`) medindo o impacto real de `g(φ,h)`, `ρ(T,P,RH)`, `e(T)` e `μ(RH,dust)` em cidades extremas antes de decidir quais modificadores físicos (se algum) entram no modo Sorteio como padrão ou opção desligável. | Separa o que já tem certeza (semente + localidade) do que exige prova empírica (física de borracha/atrito); permite aprovar apenas o que passar nos testes sem quebrar calibração; mantém `src/physics/` 100% puro e determinístico. | Adiciona uma fatia dedicada de SPIKE/benchmark antes de qualquer alteração no solver. |

**Recomendação de engenharia:** **Alternativa C** — entregar primeiro a **Localidade + Semente Criptográfica** (baixo risco, alto valor imediato) e validar a **Física Ambiental** em um **SPIKE headless** separado para que o mantenedor decida com gráficos e números reais o que vale a pena manter ligado.

---

## 3. Impacto Quantitativo na Bola: O Que Vale a Pena Entrar vs O Que Evitar

Resumo direto dos cálculos verificados para `CANONICAL_LOTTERY_DRAW` (`66 g`, `Ø 50 mm`, `v = 0–3,6 m/s`) na pesquisa `08 - Ambiente real, entropia em tempo real e impacto fisico na bola de sorteio.md`:

| Variável real | Entra na Semente? | Entra na Física da Bola? | Efeito real na bola de `66 g` | Risco à calibração do globo | Veredito técnico |
|---|---|---|---|---|---|
| **CSPRNG do SO + Timestamp ns** | **SIM (obrigatório)** | Não | Garante imprevisibilidade real mesmo offline e entre sorteios seguidos | Nenhum | **Entra obrigatório (Camada 1)** |
| **Gravidade local $g(\phi, h)$ (WGS84)** | **SIM** | **SIM (candidata forte)** | Varia `0,47%` (La Paz `9,773` vs Oslo `9,819 m/s²`), muda queda no globo em `0,85 ms` → **gera divergência caótica real em ~1–2 s** sem distorcer o peso aparente | **Praticamente zero** (`FluidEnvironment.gravity` já existe) | **Vale muito a pena** testar no SPIKE e ativar (fórmula exata, zero chute) |
| **Densidade do ar úmido $\rho(T, P, RH)$ e $\mu_{\text{ar}}(T)$** | **SIM** | **SIM (candidata forte)** | $\rho$ varia `60%` (La Paz `0,800` vs Oslo `1,283 kg/m³`), mas o arrasto total é só `0,19%–0,93%` do peso (`1,3–6,0 mN`). Efeito visual nulo, porém perturbação caótica física real | **Zero** (`FluidEnvironment.air_density` e `dynamic_viscosity` já existem) | **Vale a pena** junto com $g(\phi, h)$ (fórmula exata, custo zero) |
| **Empuxo aerostático $F_b = \rho V g$** | (derivado) | **Opcional** | `0,08%–0,13%` do peso (`Δ = 0,05%` entre extremos) | Zero | Desprezível sozinho; trivial incluir em `g_efetivo` se desejado |
| **Temperatura $T$ no COR da borracha $e(T)$** | **SIM** | **SÓ APÓS SPIKE (e como opção)** | **Maior impacto físico real:** borracha natural fria (`5–10 °C`) quica menos e quente (`35–40 °C`) quica mais (`Δe²` de ~`15%–25%` entre extremos) | **ALTO:** pode fazer bola quente **pular o `pino_trava` (`17,24 mm`)** ou bola fria misturar pior; além disso, **estúdio de TV real é climatizado (`~21 °C`)** | **Só entra se passar no SPIKE** e preferencialmente como modo opcional *"Ambiente Aberto (física térmica)"* vs *"Estúdio Climatizado"* |
| **Umidade $RH$ + Poeira (`PM2.5`/`PM10`/`dust`) no atrito $\mu$** | **SIM (excelente entropia)** | **NÃO por padrão (no máximo experimento travado em `±5%`)** | Direção qualitativa real (ar seco aumenta estática/atrito; umidade e poeira reduzem adesão), mas **não existe fórmula universal** para borracha–PMMA indoor e estação externa ≠ interior fechado do globo | **MÉDIO-ALTO:** elevar $\mu$ pode trazer de volta o **efeito de Routh nos 10 tubos**; reduzir demais faz bolas escorregarem nas 4 pás | **Excelente na semente; na física NÃO recomendado por padrão** (só experimento limitado no SPIKE para curiosidade) |
| **Vento externo, vento solar (`NOAA`) e sismos (`USGS`)** | **DESCARTADO** | **DESCARTADO** | Não exercem ação física real relevante sobre a bola dentro de um globo fechado em estúdio | Ruído fora do modelo físico | **Fora do escopo (decisão 03/12/2026)** |
| **Vibração estrutural do próprio globo (motor + impactos das bolas)** | Indireto (caos físico) | **Fatia dedicada (`S12`)** | Excitação do motor/rotores + recuo elástico dos impactos das 60 bolas na carcaça/pedestal (visível nos vídeos reais de sorteio) | Exige modelagem massa-mola-amortecedor própria sem instabilizar contatos | **Entra como Onda/Fatia 5 do Épico** |

---

## 4. Desenho da Experiência de Localidade (`País → Estado → Cidade` + Busca + Abertura BR)

### 4.1 Regras definidas pelo mantenedor
1. **Abertura do jogo:** sempre escolhe **automaticamente uma cidade brasileira aleatória por código** (usando entropia do SO, em `0 ms`, sem travar esperando internet).
2. **Seleção hierárquica:** permitir escolher `País → Estado → Cidade` dentro dos disponíveis.
3. **Busca por nome:** campo de busca textual para encontrar rapidamente qualquer cidade (no catálogo local e, com internet, em qualquer cidade do mundo via Open-Meteo Geocoding).

### 4.2 Estratégia de dados híbrida (0 ms no startup + cobertura global completa)
- **Catálogo embutido compacto (`assets/sorteio/localidades_base.json`):**
  - **Brasil completo por UF:** todas as **27 UFs** com suas capitais + cidades representativas de altitudes/climas distintos (ex.: 60–100 cidades brasileiras já com `lat`, `lon`, `altitude_m` embutidas para sorteio instantâneo no startup, mesmo offline);
  - **Quando o usuário navega Brasil → Estado → Cidade online:** consulta a **API oficial do IBGE** (`/api/v1/localidades/estados/{UF}/municipios`) com cache em memória para listar **todos os 5.570 municípios do Brasil**; ao selecionar um município que não esteja no JSON base, resolve `lat/lon/altitude` via Open-Meteo Geocoding (`countryCode=BR`).
  - **Países internacionais no seletor `País → Estado → Cidade`:** ~15–25 países curados com estados/regiões e cidades icônicas/extremas (ex.: Bolívia/La Paz, Noruega/Oslo, Egito/Cairo, Japão/Tóquio, EUA, Portugal, Argentina, Chile, Suíça, Nepal, Islândia, Austrália, etc.) para navegação imediata sem depender de baixar bancos gigantes.
- **Busca livre por nome (global):**
  - Digitar ≥ 2–3 caracteres filtra primeiro o catálogo embutido instantaneamente e, com debounce (~350 ms) quando online, consulta `geocoding-api.open-meteo.com/v1/search?name=...&count=10&language=pt`, exibindo `Cidade — Estado, País (alt m)`.

### 4.3 Posicionamento na UI do modo Sorteio (preservando tela limpa e 120+ FPS)
- Na **barra superior pública** (ao lado de `Música [M]`): um botão/pílula discreto com a cidade atual e status (ex.: `Local [L]: Curitiba, PR · 21°C` ou `Local [L]: Manaus, AM (offline)`).
- Clicar na pílula ou apertar `[L]` abre um **painel/modal compacto** (fechado por padrão, sem custo de layout quando fechado) contendo:
  1. **Botão "Sortear cidade brasileira"** (novo sorteio aleatório local);
  2. **Busca por nome** (campo de digitação nativo/captura de teclado no Bevy UI quando focado, pausando atalhos globais como `[M]`, `[G]`, `[R]` enquanto o usuário digita!);
  3. **Seletores `País → Estado → Cidade`** (listas roláveis limpas no padrão visual do painel `[G]`, evitando sobrecarregar a barra superior);
  4. **Resumo ao vivo da localidade e entropia:** coordenadas, altitude, $g(\phi, h)$, temperatura, pressão, umidade, poeira (`PM10`/`dust`), origem da semente atual (hash curto + `semente_u64`) e — se aprovado após o SPIKE — o interruptor `Física do ambiente: OFF / Ar+Gravidade / Completa`.

> **Atenção de UX no Bevy:** enquanto o campo de busca de cidade estiver com foco de texto, o sistema de teclado do `src/sorteio/mod.rs` precisa **suprimir os atalhos de tecla única** (`M`, `G`, `L`, `R`, `Espaço`, `1..3`) para que digitar `"Manaus"` não mute a música nem mude a câmera!

---

## 5. Arquitetura, Dependências e Reuso

### 5.1 Separação estrita de fronteiras (aderente às ADRs do projeto)
- **`src/physics/` (100% Rust puro, sem HTTP, sem Bevy, sem relógio):**
  - Recebe apenas dados puros (`AmbienteLocal`, `FluidEnvironment`, `semente: u64`).
  - Mantém portabilidade multi-engine intacta (`2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md`).
- **`src/sorteio/` (camada Bevy + rede assíncrona):**
  - Thread de rede dedicada (`std::thread::spawn` + `mpsc::channel`) para nunca travar `Update` nem `FixedUpdate` (orçamento de frame `≤ 8,3 ms` a `120 FPS` intacto).
  - Cache em memória por `(lat_arredondada, lon_arredondada)` com TTL de `10 min` para clima/ar, respeitando limites de uso gentil das APIs públicas.

### 5.2 Dependências candidatas (`Cargo.toml`)

Hoje `Cargo.toml` possui apenas `bevy`, `mujoco-rs`, `serde`, `serde_json`. Para implementar a Camada 1 com segurança e leveza, avaliamos:

| Necessidade | Crate recomendada | Alternativa descartada | Por quê |
|---|---|---|---|
| **Cliente HTTP síncrono (em thread dedicada)** | `ureq` (com TLS nativo/rustls, leve, zero runtime async) | `reqwest` + `tokio` | Bevy já tem seu próprio executor; puxar `tokio` inteiro para 3 requisições JSON por minuto aumenta muito o tempo de compilação e tamanho do binário. `ureq` é mínimo, bloqueante na thread dedicada e tem timeouts nativos. |
| **Hash criptográfico para misturar a semente** | `blake3` (ou `sha2`) | Hash caseiro (FNV/SplitMix) | Hash não criptográfico não tem resistência de mistura nem boa difusão sobre entradas estruturadas/baixa entropia; `blake3` (ou `sha2`) é padrão de indústria, minúsculo e sem `unsafe` desnecessário. |
| **Entropia CSPRNG do SO** | `getrandom` | Apenas `SystemTime::now()` | `SystemTime` tem baixa entropia e pode ser previsto; `getrandom` lê diretamente a fonte criptográfica do SO (e já costuma existir no grafo transitivo de dependências do Bevy). |

*(Nenhuma crate será adicionada antes da aprovação explícita no Portão 1 da respectiva tarefa.)*

---

## 6. Plano em Ondas / Fatias Independentes do Épico

| Ordem / Fatia | Escopo | Complexidade / Risco | Critério de validação |
|---|---|---|---|
| **Fatia 1 *(IMEDIATA)* · SPIKE Headless de Física Ambiental na Bola (`66 g`)** | Experimento isolado em `#[cfg(test)]` (zero mudança no runtime de produção nem em `Cargo.toml`): testar `g(φ, h)` (WGS84), `ρ(T, P, RH)` + `μ_ar(T)` (Sutherland), `e(T)` viscoelástico e `μ(RH, dust)` limitado em **5 cidades extremas** (Padrão ISA, São Paulo, Manaus, La Paz, Oslo, Cairo) × **10 sementes** (`2026..=2035`), medindo tubos, mistura, retenção no `pino_trava`, bandeja e divergência caótica. | Moderada / Baixo (código de teste isolado, descartável) | Relatório quantitativo salvo em `docs-mentor/rascunhos/analises/relatorios/` provando com números o que passa sem regressão e o que quebra calibração. **Define o que entra na Fatia 4.** |
| **Fatia 2 · Núcleo de Entropia + Catálogo + Abertura BR Aleatória (sem UI complexa ainda)** | Módulo `src/sorteio/localidade.rs` + `src/sorteio/entropia.rs` + `assets/sorteio/localidades_base.json`: sorteio de cidade brasileira aleatória na abertura via `getrandom`, worker assíncrono Open-Meteo (Weather: pressão, temp, umidade, altitude + Air Quality: `PM2.5`/`PM10`/`dust`), misturador criptográfico (`BLAKE3`/`SHA-256`) gerando `semente_u64`, fallback 100% offline e resumo na barra/telemetria. | Moderada / Baixo (não toca em `src/physics/`) | `cargo test` verde, abertura sempre em cidade BR diferente, sementes distintas mesmo offline, zero queda de FPS, replay exato por `semente_u64`. |
| **Fatia 3 · Seletor UI `País → Estado → Cidade` + Busca Global (IBGE + Open-Meteo Geocoding)** | Painel `[L]` com pílula na barra superior, navegação `País → Estado → Cidade` (Brasil completo via API IBGE com 5.570 municípios + cache; países curados no catálogo), campo de busca livre por nome (local + Open-Meteo Geocoding), bloqueio de atalhos enquanto digita e painel de telemetria ambiental/entropia. | Moderada / Baixo-Médio (UX/input Bevy) | Validação visual/manual em `--release`: buscar cidades por nome, navegar País→Estado→Cidade, sortear cidade BR, confirmar FPS estável e atalhos isolados durante digitação. |
| **Fatia 4 *(condicional à Fatia 1)* · Integração da Física Ambiental Aprovada no Modo Sorteio** | Criar `src/physics/ambiente.rs` (100% Rust puro) e ligar no `Globe` apenas os modificadores físicos aprovados pelo mantenedor a partir dos resultados do SPIKE (Fatia 1), congelando o snapshot ambiental junto com a `semente_u64` para replay bit-a-bit. | Baixa-Média / Baixo (já provado na Fatia 1) | Todos os testes verdes (`cargo test`), replay bit-a-bit garantido e validação manual em cidades contrastantes. |
| **Fatia 5 · Pesquisa (`S12`) e Modelagem da Vibração Estrutural do Próprio Globo** | Pesquisar e modelar a micro-vibração real observada em vídeos dos sorteios (excitação harmônica do motor/rotores + recuo elástico dos impactos das 60 bolas de `66 g` na carcaça/pedestal via oscilador amortecido), avaliando separadamente efeito visual (carcaça/pedestal) e eventual acoplamento de micro-perturbação nas bolas sem comprometer a estabilidade do solver. | Alta / Moderado (acoplamento estrutural + visual) | Pesquisa salva em `docs/Pesquisas/.../Sorteio/` + benchmark de estabilidade e validação visual comparada aos vídeos reais. |

### Habilidades de execução previstas por fatia
- **Fatia 1 (SPIKE):** `spike-e-investigacao`, `bevy-ball-physics`, `physics-test-validator`
- **Fatias 2 e 3:** `ui-design`, `contratos-de-api`, `observabilidade-logs`, `test-design`
- **Fatia 4:** `bevy-ball-physics`, `physics-test-validator`, `consistencia-do-projeto`
- **Fatia 5:** `pesquisa-tecnica-de-jogos`, `bevy-ball-physics`, `physics-test-validator`

---

## 7. Destino

- **Épico ativo:** pronto para registrar via `mentor plano registrar` e abrir a **Fatia 1 (`TASK-SPIKE-...`)** sob aprovação no Portão 1.
- Fatias 2 a 5 aguardam refinamento em ondas (*Rolling Wave*) conforme os resultados empíricos da Fatia 1.

<!-- mentor:plano:fim -->

## A resposta

A bateria headless de **200 sorteios completos de 6 bolas** em `--release` (6 cidades × 10 sementes `2026..=2035`) + **6 contraprovas subpasso-a-subpasso no plano `z = z_pino_m`** (relatório completo em `docs-mentor/rascunhos/analises/relatorios/2026-12-03--spike-fisica-ambiental-sorteio.md`) respondeu com precisão:

1. **Modo A · Estúdio Climatizado (`g(φ, h)` WGS84 + `ρ(21 °C, P_sup, 50% RH)` + `μ_ar`) — APROVADO (`50/50` perfeitos):**
   - `100%` de conclusão `6/6` na bandeja, tubos em `0,35 s` (`< 1,0 s`), `0` bolas fora, `0` capturas duplas, `0` capturas vazias e **`0/50` pulos de pino**;
   - **`50/50` (`100%`) de divergência caótica real** frente ao padrão ISA (`10/10` em São Paulo, Manaus, La Paz, Oslo e Cairo) e **determinismo bit-a-bit `100%` preservado** ao repetir `(semente, cidade)`.
2. **Modo B1 · Temperatura externa no COR da borracha `e(T)` — NÃO RECOMENDADO COMO PADRÃO:**
   - Altera visivelmente a mistura (Oslo `2 °C`: fração acima do centro sobe de `11,2%` para `12,8%`; Cairo `38 °C`: cai para `10,2%` e gerou **`1` captura vazia** em Cairo) e não corresponde a um estúdio climatizado (`~21 °C`).
3. **Modo B2 / Modo B · Umidade e Poeira no atrito `μ(RH, poeira)` — REPROVADO PARA A FÍSICA:**
   - Reduzir o atrito na calha (`μ_mul < 1,0`) provocou passagem real da bola pelo `pino_trava` (`Ø 4,34 mm × 17,24 mm`) ainda levantado (`1/10` em La Paz Modo B, `1/10` em Oslo Modo B2 e **`3/10` em Oslo no Estresse Exagerado**), confirmada subpasso-a-subpasso no plano `z_pino_m`. Umidade e poeira entram **apenas na geração da semente**, não no atrito do solver.

## O que foi descartado

- **Descartado da física do produto:** modificador empírico de atrito `μ(RH, poeira)` (quebrou retenção do `pino_trava` quando `μ < 1,0`) e aplicação padrão de temperatura externa extrema no COR `e(T)` (captura vazia em calor extremo e incompatível com estúdio climatizado).
- **O que sobrevive:** o módulo `src/physics/spike_ambiente.rs` fica isolado em `#[cfg(test)]` (zero bytes no binário de produção) como referência reproduzível do experimento; as fórmulas exatas provadas (`gravidade_wgs84`, `densidade_ar_umido`, `viscosidade_sutherland`) serão promovidas para `src/physics/ambiente.rs` na Fatia 4 do épico.

## A tarefa que isto destrava

Destrava com segurança as próximas fatias do épico `PLAN-2026-12-03--ambiente-real-loca`:
- **Fatia 2:** Núcleo de entropia (`BLAKE3`/`SHA-256` + `getrandom`) + abertura em cidade brasileira aleatória + APIs Open-Meteo (pressão, temperatura, umidade, altitude, poeira);
- **Fatia 3:** Seletor UI `País → Estado → Cidade` + busca global (IBGE + Open-Meteo Geocoding);
- **Fatia 4 (escopo já fechado pelo SPIKE):** acoplar no `Globe` exclusivamente o **Modo A (Estúdio Climatizado: `g(φ, h)` + `ρ` + `μ_ar`)**.

## Desfecho e Validacao Real

Executados 200 sorteios completos em `--release` (`632,6 s`) + 6 contraprovas geométricas exatas (`22,9 s`) + suíte de gates automatizados (`cargo check`, `cargo clippy`, `cargo test`, `cargo build`). Armadilha detectada e confirmada: na primeira rodada o detector de `pino_trava` em amostras de `50 ms` disparou 5 alertas; em vez de assumir artefato de amostragem, reescrevemos o detector para verificar o cruzamento exato do plano `z = z_pino_m` a cada subpasso (`1/960 s`) com `ROTOR_PINO.origem.y > -0,002` e confirmamos que os 5 casos eram **reais** (exclusivamente quando `μ` era reduzido). O Modo A (`g + ρ_indoor`) passou `50/50` sem nenhum alerta e gerou `100%` de divergência caótica real.

```json mentor:memoria
{
  "resultado": "SPIKE concluido com 200 sorteios em --release + 6 contraprovas exatas de pino_trava. Modo A (Estudio Climatizado: g WGS84 + rho_ar + viscosidade Sutherland) aprovou 50/50 com 100% de divergencia caotica real e 0 regressao; e(T) gerou 1 captura vazia em calor extremo e mu(RH, poeira) causou passagens reais pelo pino_trava (1/10 a 3/10).",
  "aprendizados": [
    "Gravidade local WGS84 + densidade do ar umido sao suficientes para produzir 100% de divergencia caotica (50/50 sementes) sem alterar nenhum parametro de material do globo.",
    "Reduzir o atrito na calha frontal (mu_mul < 1.0) reduz a margem do pino_trava (17.24 mm) e permite que a bola ultrapasse o pino ainda erguido; validacao subpasso-a-subpasso em z_pino_m provou que os 5 casos eram fisicamente reais.",
    "Variacoes termicas de COR da borracha natural deslocam a fracao de bolas acima do centro (12.8% no frio vs 10.2% no calor) e provocam captura vazia em calor extremo (38 C)."
  ],
  "limites_conhecidos": [
    "O SPIKE avaliou o ambiente atmosferico/gravimetrico (S10/S11); a frente S12 de vibracao estrutural do proprio globo (motor + impactos) permanece separada para a Fatia 5.",
    "Codigo do SPIKE reside exclusivamente em #[cfg(test)] (src/physics/spike_ambiente.rs) e nao altera o binario de producao."
  ]
}
```
