# 08 · Ambiente real, entropia em tempo real e impacto físico na bola de sorteio

- **Data:** 2026-12-03
- **Escopo:** Modo Sorteio (`src/sorteio/`, `src/physics/globe.rs`, `src/physics/solver.rs`, `src/physics/profile.rs`)
- **Perguntas cobertas no roteiro (`00 - Roteiro de pesquisa do modo Sorteio.md`):** `S8`, `S9`, `S10` e `S11`
- **Fronteira com o dossiê da bola:** As propriedades nominais da bola de borracha natural maciça (`66 g`, `Ø 50 mm`, `COR`, `C_D`, rigidez de Hertz e atrito base) permanecem em `pesquisa-bolas/bola-de-sorteio/` e em `CANONICAL_LOTTERY_DRAW` (`src/physics/profile.rs`). Este documento investiga exclusivamente **(1) como variáveis reais da natureza e da localidade influenciam a aleatoriedade (semente)** e **(2) qual é o impacto físico quantitativo real dessas mesmas variáveis sobre a bola de 66 g dentro do globo Stresa**, distinguindo leis físicas exatas de hipóteses empíricas e apontando o que exige validação por SPIKE antes de entrar no solver.

---

## 1. Objetivo e perguntas focadas

O mantenedor propôs tornar a semente do sorteio ainda mais aleatória usando dados reais em tempo real de uma localidade selecionável (País → Estado → Cidade, com busca por nome e abertura aleatória em uma cidade brasileira), e pediu pesquisa rigorosa de fórmulas, fontes e impactos antes de decidir se esses dados devem entrar **apenas na geração da semente** ou **também nos cálculos físicos da bola**.

| ID | Pergunta focada | Decisão que sustenta |
|---|---|---|
| **S8** | Como construir um misturador criptográfico de semente que combine entropia local do SO, dados ambientais da localidade escolhida e fontes físicas globais em tempo real sem perder determinismo reproduzível nem depender de internet? | Arquitetura do gerador de semente e transparência de auditoria do sorteio |
| **S9** | Quais APIs públicas gratuitas, estáveis e sem chave de API cobrem (a) seleção hierárquica de País → Estado → Cidade + busca global por nome + lista oficial de municípios brasileiros e (b) clima, altitude, qualidade do ar/poeira e fenômenos físicos em tempo real? | Seleção de integrações HTTP, cache e estratégia offline-first |
| **S10** | Quais equações físicas relacionam latitude, altitude, pressão, temperatura, umidade e poeira à dinâmica da bola de borracha natural maciça de `66 g` e `Ø 50 mm` no globo Stresa (`0–3,6 m/s`), e qual é a magnitude real de cada força? | Decisão informada sobre o que vale a pena acoplar ao solver físico vs manter só na semente |
| **S11** | Quais riscos concretos o acoplamento físico (em especial temperatura no COR e umidade/poeira no atrito) traz para a calibração atual do globo (mistura, esvaziamento dos 10 tubos e retenção no `pino_trava` de `17,24 mm`), e que ensaios headless são necessários antes de ativar? | Desenho do SPIKE de validação física e critérios de aprovação |

---

## 2. S8 · Aleatoriedade real vs determinismo reproduzível da semente

### 2.1 Como o sorteio funciona hoje no código

No código atual (`src/physics/globe.rs` e `src/sorteio/mod.rs`), a física do globo é **100% determinística em `f64`** para uma dada semente `u64`:
- `posicoes_nos_tubos` (`src/physics/globe.rs:1279`) usa a semente em um PRNG `Gerador` (Xorshift64*) para deslocar cada uma das 60 bolas em até `±1,5 mm` dentro da folga dos 10 tubos superiores (`R_tubo = 28,5 mm`, `R_bola = 25,0 mm`, folga radial de `3,5 mm`).
- A partir da liberação das travas, o sistema de 60 esferas em tambor rotativo com contra-rotação comporta-se como **sistema caótico determinístico**: uma diferença de `1` na semente (`2026` vs `2027`) produz trajetórias e dezenas completamente distintas (`sorteio_determinismo_bit_a_bit_por_semente` em `src/physics/globe.rs:2425`).
- O ponto fraco atual não está no caos da física, mas na **origem da semente inicial**: hoje a semente vem do JSON (`2026`) ou de incremento aritmético (`proxima_semente.wrapping_add(1009)` em `src/sorteio/mod.rs:418`), sendo previsível se o operador não alterá-la.

### 2.2 Por que dados climáticos sozinhos NÃO bastam como semente segura

- **Baixa taxa de atualização:** medições meteorológicas de superfície (temperatura, pressão, umidade, poeira) atualizam a cada **15 a 60 minutos**. Dois sorteios seguidos na mesma cidade receberiam o mesmo pacote meteorológico.
- **Informação pública:** qualquer pessoa que consulte a mesma cidade no mesmo horário obtém os mesmos números climáticos.
- **Diretriz de escopo definida pelo mantenedor (03/12/2026):** entrarão **somente fenômenos que realmente afetam a bola dentro do globo** — **fora de escopo:** vento externo (`wind_speed_10m`), vento solar (`NOAA`) e sismos globais (`USGS`). A única vibração física pertinente é a **vibração estrutural do próprio globo/pedestal** causada pela rotação do motor e pelos impactos das bolas na carcaça (observável nos vídeos reais dos sorteios).
- **Conclusão técnica (prática padrão NIST SP 800-90A / extrator de entropia):** os dados físicos da localidade enriquecem a semente, misturados por uma **função hash criptográfica** (`BLAKE3` ou `SHA-256`) junto com:
  1. **CSPRNG local do sistema operacional** (`getrandom` / `/dev/urandom`, 256 bits — garante imprevisibilidade real entre sorteios consecutivos e mesmo completamente offline);
  2. **Timestamp monotônico / relógio de parede em nanossegundos** + contador de sorteio e índice do globo;
  3. **Snapshot ambiental interno-relevante da localidade escolhida** (latitude, longitude, altitude, gravidade `g(φ,h)`, temperatura, pressão de superfície, umidade relativa, particulados `PM2.5`/`PM10`/`dust`, timestamp da estação).

### 2.3 Fórmula do misturador de semente (preservando replay exato)

```text
hash_256 = BLAKE3_ou_SHA256(
    dominio_fixo          // "motor_fisica_bolas::sorteio::v1"
    || os_csprng_32bytes  // 256 bits do SO (sempre presente, mesmo offline)
    || timestamp_ns       // u128 do instante exato do disparo
    || globo_idx          // u32 (permite 1..3 globos independentes sem +1009)
    || localidade_canon   // codigo_pais, estado, cidade, lat, lon, elev_m
    || ambiente_local     // temp_c, pressao_sup_hpa, umidade_pct, pm25, pm10, dust
)
semente_u64 = u64::from_le_bytes(hash_256[0..8])   // != 0 garantido
```

**Propriedade fundamental preservada:** uma vez calculada, a `semente_u64` resultante (e, se o acoplamento físico estiver ativo, o snapshot compacto `AmbienteFisicoSnapshot`) é exibida e congelada para aquele sorteio. Assim, **reproduzir o mesmo sorteio bit-a-bit continua 100% possível** bastando reutilizar a `semente_u64` (e o mesmo snapshot ambiental).

---

## 3. S9 · Fontes públicas em tempo real (sem chave de API) e estratégia de localidade

Todas as APIs listadas abaixo são **públicas, gratuitas para uso não-comercial/desenvolvimento, sem necessidade de criar conta nem embutir API key no binário** (situação: **verificado na documentação oficial**, sujeito a política de rate-limit e disponibilidade de rede).

### 3.1 Seleção hierárquica de localidade (`País → Estado → Cidade` + Busca + Cidade Brasileira Aleatória)

| Necessidade | Fonte / Estratégia | Endpoint / Mecanismo | Observação técnica |
|---|---|---|---|
| **Abertura sempre em uma cidade brasileira sorteada por código** | **Catálogo brasileiro embutido no app** (mínimo: 27 capitais + dezenas de cidades de todas as UFs, ou lista compacta dos municípios do IBGE com lat/lon/altitude) + **atualização/expansão sob demanda pela API do IBGE** | Sorteio local via CSPRNG na inicialização (`0 ms`, funciona 100% offline). Coordenadas/altitude imediatas; clima consultado em background. | Evita qualquer tela travada esperando rede no startup e garante funcionamento offline imediato. |
| **Navegação Brasil: Estado → Cidade** | **IBGE — API de Localidades (oficial, gratuita, sem chave)** | `GET https://servicodados.ibge.gov.br/api/v1/localidades/estados?orderBy=nome`<br>`GET https://servicodados.ibge.gov.br/api/v1/localidades/estados/{UF}/municipios?orderBy=nome` | Retorna todas as 27 UFs e todos os **5.570 municípios brasileiros** oficiais. Para obter `lat/lon/elevation` de um município escolhido que não esteja no índice embutido, faz-se 1 consulta no Open-Meteo Geocoding filtrada por `countryCode=BR` + UF (`admin1`). |
| **Navegação Internacional: País → Estado → Cidade** | **Catálogo curado embutido** (principais países, estados/regiões e cidades de perfis climáticos/altitudinais variados: Bolívia/La Paz, Noruega/Oslo, Egito/Cairo, Japão/Tóquio, EUA, Portugal, Argentina, Chile, Suíça, etc.) **+ busca global livre por nome** | Catálogo local instantâneo para dropdowns `País → Estado → Cidade` (sem depender de baixar 150 mil cidades do mundo) | Garante UX fluida nos 3 seletores (`País → Estado → Cidade`) sem inchamento do binário. |
| **Busca livre por nome (qualquer cidade do mundo)** | **Open-Meteo Geocoding API** (base GeoNames, gratuita, sem chave, suporte a `language=pt`) | `GET https://geocoding-api.open-meteo.com/v1/search?name={consulta}&count=10&language=pt&format=json` | Retorna diretamente `name`, `admin1` (estado/província), `country`, `country_code`, `latitude`, `longitude`, `elevation` (m) e `timezone`. |

### 3.2 Dados ambientais em tempo real (sem chave de API — somente o que afeta a bola dentro do globo)

| Categoria | API | Endpoint principal | Variáveis obtidas | Cadência |
|---|---|---|---|---|
| **Clima local (pressão, temp, umidade, altitude)** | **Open-Meteo Weather Forecast** | `https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,relative_humidity_2m,surface_pressure` | `temperature_2m` (°C), `relative_humidity_2m` (%), `surface_pressure` (hPa, já na altitude local), `elevation` (m) | ~15–60 min |
| **Poeira e particulados locais** | **Open-Meteo Air Quality** | `https://air-quality-api.open-meteo.com/v1/air-quality?latitude={lat}&longitude={lon}&current=pm2_5,pm10,dust` | `pm2_5` (µg/m³), `pm10` (µg/m³), `dust` (µg/m³, poeira mineral) | ~1 hora |

> **Descartados por decisão de escopo (03/12/2026):** vento meteorológico externo (`wind_speed_10m`), vento solar (`NOAA SWPC`) e sismicidade global (`USGS`) foram excluídos porque não exercem ação física real relevante sobre a bola dentro de um globo fechado em estúdio.

### 3.3 Frente complementar identificada pelo mantenedor: vibração estrutural do próprio globo (`S12`)

Nos vídeos reais de sorteios com o globo Stresa, observa-se uma **micro-vibração visível do conjunto acrílico + colunas + pedestal** originada internamente por duas fontes mecânicas acopladas:
1. **Excitação harmônica do motor e dos rotores** (desbalanceamento residual da roda de pás a `57 rpm` ≈ `0,95 Hz` e do agitador, mais harmônicos do redutor/motor);
2. **Recuo elástico por impactos das 60 bolas de `66 g`** contra a parede de acrílico e contra as pás (impulsos somados $\sum \mathbf{J}_i$ transmitidos à estrutura de massa finita sobre base elástica, modelável como oscilador massa-mola-amortecedor 2–3 DOF do conjunto globo+pedestal).

Essa frente será tratada como **etapa dedicada do épico (`S12`)**, separada das variáveis climáticas externas, após o SPIKE ambiental.

**Decisão de resiliência:** toda chamada HTTP deve rodar em **thread separada fora do loop de renderização/física** (com timeout curto de `2–4 s` e cache em memória de `10–15 min` por cidade para clima/ar). Se a rede falhar, o simulador nunca trava: sinaliza `Offline (fallback local)` e usa o CSPRNG do SO + valores físicos ISA padrão (ou da última leitura em cache).

---

## 4. S10 · Equações físicas e impacto quantitativo REAL na bola de `66 g`

### 4.1 Parâmetros nominais da bola no código (`CANONICAL_LOTTERY_DRAW`)

Fonte primária: `src/physics/profile.rs:921-984` e `assets/sorteio/globo_stresa.json:224-243`.

- **Massa:** $m = 0{,}066\text{ kg}$ (`66 g`)
- **Raio / Diâmetro:** $R = 0{,}025\text{ m}$ ($D = 50\text{ mm}$)
- **Área frontal:** $A = \pi R^2 = 1{,}9635\times 10^{-3}\text{ m}^2$
- **Volume / Densidade da bola:** $V = \frac{4}{3}\pi R^3 = 6{,}5450\times 10^{-5}\text{ m}^3 \implies \rho_{\text{bola}} = 1008{,}4\text{ kg/m}^3$
- **Regime no globo Stresa (`01 - Globo Stresa, mistura e captura.md`, §4):** diâmetro livre interno $\approx 690\text{ mm}$; velocidades típicas das bolas de `0` a `3,6 m/s`; `LOTTERY_DRAW_CD_LUT` em `1–3 m/s` vale $C_D \in [0{,}39;\, 0{,}41]$; `LOTTERY_DRAW_COR_LUT` em `0–3 m/s` vale $e \in [0{,}835;\, 0{,}850]$.
- **Ambiente padrão atual do motor (`FluidEnvironment::default()` em `src/physics/solver.rs:281-291`):**
  - `gravity = (0.0, -9.80665, 0.0) m/s²`
  - `air_density = 1.204 kg/m³`
  - `dynamic_viscosity = 1.81e-5 Pa·s`

---

### 4.2 Equações físicas por variável

#### A. Gravidade local por latitude e altitude — $g(\phi, h)$
**Situação da fórmula:** **Normativo / Geodésia exata (WGS84 Somigliana + correção de ar livre)**.

$$g_0(\phi) = 9{,}7803253359 \cdot \frac{1 + 0{,}00193185265241\,\sin^2\phi}{\sqrt{1 - 0{,}00669437999014\,\sin^2\phi}} \quad [\text{m/s}^2]$$

$$g(\phi, h) = g_0(\phi) - 3{,}086\times 10^{-6}\cdot h \quad [\text{m/s}^2]$$

onde $\phi$ é a latitude em radianos e $h$ é a altitude acima do nível do mar em metros.
- Precisão típica: `< 0,0005 m/s²` (erros locais de anomalia gravimétrica/Bouguer são ~10–100× menores que a diferença entre cidades).
- **Acoplamento no código:** já existe nativamente em `FluidEnvironment.gravity` (`src/physics/solver.rs:275`).

#### B. Densidade do ar úmido — $\rho(T, P, RH)$ e viscosidade $\mu_{\text{ar}}(T)$
**Situação da fórmula:** **Derivado / Termodinâmica clássica exata (gás ideal úmido + pressão de vapor de Magnus-Tetens + lei de Sutherland)**.

1. Pressão de saturação do vapor d'água (Magnus-Tetens, erro `< 0,1%` entre `0 °C` e `50 °C`):
   $$e_s(T) = 6{,}1094 \cdot \exp\!\left(\frac{17{,}625 \cdot T}{T + 243{,}04}\right) \quad [\text{hPa}]$$
2. Pressão parcial de vapor $p_v = \frac{RH}{100}\cdot e_s(T)\cdot 100\text{ Pa}$ e pressão do ar seco $p_d = P_{\text{sup}}\cdot 100 - p_v$.
3. Densidade do ar úmido (com $R_d = 287{,}058\text{ J/(kg·K)}$ e $R_v = 461{,}495\text{ J/(kg·K)}$):
   $$\rho = \frac{p_d}{R_d (T + 273{,}15)} + \frac{p_v}{R_v (T + 273{,}15)} \quad [\text{kg/m}^3]$$
   *(Nota física contra-intuitiva: ar úmido é **menos denso** que ar seco à mesma $T$ e $P$, pois a massa molar da água `18 g/mol` é menor que a do ar seco `29 g/mol`.)*
4. Viscosidade dinâmica do ar (Sutherland, $T_K = T + 273{,}15$, $T_0 = 291{,}15\text{ K}$, $\mu_0 = 1{,}827\times 10^{-5}\text{ Pa·s}$, $C = 120\text{ K}$):
   $$\mu_{\text{ar}}(T) = \mu_0 \cdot \frac{T_0 + C}{T_K + C}\cdot \left(\frac{T_K}{T_0}\right)^{3/2} \quad [\text{Pa·s}]$$
5. Empuxo aerostático (opcional via gravidade efetiva):
   $$F_b = \rho V g \implies g_{\text{efetivo}} = g\left(1 - \frac{\rho}{\rho_{\text{bola}}}\right)$$
- **Acoplamento no código:** `air_density` e `dynamic_viscosity` **já existem** em `FluidEnvironment` (`src/physics/solver.rs:273-274`).

#### C. Temperatura na restituição da borracha natural — $e(T)$
**Situação da fórmula:** **Hipótese ancorada em literatura de elastômeros (viscoelasticidade / histerese de borracha natural acima de $T_g \approx -65^\circ\text{C}$)**.

- **Mecanismo físico real:** diferente de bolas pressurizadas (futebol/basquete), onde a lei dos gases muda a pressão interna, na bola de sorteio **maciça** (`PneumaticModel::NonPressurized`) o efeito térmico ocorre na **histerese viscoelástica da matriz de borracha natural**. Em temperaturas mais baixas, as cadeias poliméricas relaxam mais devagar durante os `~3,5 ms` de contato, aumentando a perda de energia ($\tan\delta$) e **reduzindo o COR**; em temperaturas mais altas, a borracha fica mais resiliente e **o COR sobe**.
- **Ordem de grandeza experimental publicada (borracha natural / esferas elastoméricas sólidas):**
  - Referência nominal: $T_{\text{ref}} = 20^\circ\text{C}$ ($f_{\text{COR}} = 1{,}000$, `COR = 0,850` em baixa velocidade).
  - Taxa típica na faixa `5–40 °C`: $\frac{\Delta e}{\Delta T} \approx +0{,}003 \text{ a } +0{,}005 / ^\circ\text{C}$ (equivalente a ~`+0,35%` a `+0,55%` por °C no COR, ou **~`+0,7%` a `+1,1%` por °C na energia de rebote $e^2$**).
  - **Modelo candidato conservador para teste (SPIKE):**
    $$f_{\text{COR}}(T) = \text{clamp}\!\big(1 + \alpha_T \cdot (T_{\text{bola}} - 20{,}0),\; 0{,}92,\; 1{,}06\big), \quad \alpha_T \approx 0{,}0035\ ^\circ\text{C}^{-1}$$
    com restrição obrigatória $e_{\text{efetivo}} \le 0{,}90$ e cuidado com **estúdio climatizado vs ar livre** (ver §4.4).
- **Estado atual no código:** o solver já possui `BallCondition.cor_scale` (`src/physics/solver.rs:73`), mas `set_temperature` (`src/physics/solver.rs:176-185`) **não altera nada em bolas `NonPressurized`** (fato já registrado em `pesquisa-bolas/bola-de-sorteio/3. Síntese em uma única bola de sorteio.md`, linha 95).

#### D. Umidade relativa ($RH$), eletrostática e poeira (`PM2.5` / `PM10` / `dust`) no atrito borracha–acrílico ($\mu$)
**Situação da fórmula:** **Tendência qualitativa real / Lacuna quantitativa para borracha–PMMA em globo indoor (qualquer coeficiente numérico é modelo simplificado/hipótese)**.

- **Tendência física real:**
  - **Ar muito seco (`RH < 30%`):** borracha natural (negativa na série triboelétrica) rolando contra acrílico PMMA (positivo) acumula carga eletrostática; a atração eletrostática de curto alcance e a ausência de filme de água elevam ligeiramente a aderência aparente ($\mu$ ligeiramente maior).
  - **Ar úmido (`RH > 70%`):** filme nanoscópico de umidade adsorvida no acrílico dissipa carga eletrostática e reduz adesão interfacial ($\mu$ ligeiramente menor).
  - **Poeira mineral (`PM10` / `dust` elevado, ex.: `> 50–100 µg/m³`):** partículas sólidas atuam como terceiro corpo entre a borracha e o acrílico liso, reduzindo o contato adesivo real ($\mu$ ligeiramente menor).
- **Por que NÃO existe fórmula universal exata:**
  1. Os coeficientes dependem da formulação exata do composto de borracha (enxofre, carga de sílica/negro de fumo), do polimento do acrílico e da limpeza do globo;
  2. **Lacuna indoor vs outdoor:** a API retorna `RH` e `dust` da **estação meteorológica externa**, enquanto um globo de sorteio fica num **estúdio fechado com filtragem e climatização** — poeira externa de uma tempestade no Cairo não entra na mesma proporção dentro de um acrílico fechado.
  3. Se modelado em um experimento/SPIKE, o modificador deve ser **estritamente limitado** (ex.: faixa máxima `±5%` a `±8%` sobre `mu_static`/`mu_kinetic`) e nunca imposto sem validação de mistura e tubos.

---

### 4.3 Tabela quantitativa verificada: impacto real na bola de `66 g` (`Ø 50 mm`) em 7 cidades

Valores calculados em dupla precisão (`f64`) para `CANONICAL_LOTTERY_DRAW` (`m = 0,066 kg`, `R = 0,025 m`, `A = 1,9635e-3 m²`, `V = 6,5450e-5 m³`, `C_D(2 m/s) = 0,40`, `C_D(3,5 m/s) = 0,39`), comparando com o padrão atual do motor (`ISA 20 °C`):

| Localidade (cenário típico) | Lat / Alt | $T$ / $P_{\text{sup}}$ / $RH$ | $g$ (m/s²) | Peso $W$ (mN) | $\rho_{\text{ar}}$ (kg/m³) | $\mu_{\text{ar}}$ ($10^{-5}$ Pa·s) | Arrasto $F_d$ a `2,0 m/s` (mN) | Arrasto $F_d$ a `3,5 m/s` (mN) | Empuxo $F_b$ (mN) | Queda `0,65 m` (ms) |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **Padrão do Motor (ISA)** | 45,0° / 0 m | 20 °C / 1013 hPa / 0% | 9,80620 | 647,21 | 1,204 | 1,837 | 1,891 *(0,29% W)* | 5,648 *(0,87% W)* | 0,773 *(0,12% W)* | 364,10 |
| **Santos/SP (BR)** | -23,96° / 10 m | 26 °C / 1013 hPa / 82% | 9,78882 | 646,06 | 1,168 | 1,866 | 1,834 *(0,28% W)* | 5,476 *(0,85% W)* | 0,748 *(0,12% W)* | 364,42 |
| **São Paulo/SP (BR)** | -23,55° / 760 m | 21 °C / 928 hPa / 68% | 9,78623 | 645,89 | 1,091 | 1,842 | 1,714 *(0,27% W)* | 5,119 *(0,79% W)* | 0,699 *(0,11% W)* | 364,47 |
| **Manaus/AM (BR)** | -3,12° / 92 m | 33 °C / 1001 hPa / 85% | 9,78019 | 645,49 | 1,121 | 1,901 | 1,760 *(0,27% W)* | 5,256 *(0,81% W)* | 0,717 *(0,11% W)* | 364,58 |
| **Campos do Jordão/SP (BR)** | -22,74° / 1628 m | 8 °C / 839 hPa / 75% | 9,78302 | 645,68 | 1,036 | 1,777 | 1,627 *(0,25% W)* | 4,858 *(0,75% W)* | 0,663 *(0,10% W)* | 364,53 |
| **La Paz (BO)** | -16,50° / 3640 m | 10 °C / 652 hPa / 45% | 9,77326 | 645,04 | 0,800 | 1,787 | 1,256 *(0,19% W)* | 3,750 *(0,58% W)* | 0,511 *(0,08% W)* | 364,71 |
| **Oslo (NO)** | +59,91° / 23 m | 2 °C / 1015 hPa / 70% | 9,81904 | 648,06 | 1,283 | 1,746 | 2,015 *(0,31% W)* | 6,016 *(0,93% W)* | 0,824 *(0,13% W)* | 363,86 |
| **Cairo (EG)** | +30,04° / 23 m | 38 °C / 1008 hPa / 20% | 9,79321 | 646,35 | 1,123 | 1,925 | 1,764 *(0,27% W)* | 5,267 *(0,81% W)* | 0,720 *(0,11% W)* | 364,34 |

### 4.4 Leitura crítica dos números — o que realmente muda a bola

1. **Gravidade $g(\phi, h)$:** varia `0,47%` entre La Paz (`9,773`) e Oslo (`9,819`), alterando o tempo de queda livre através do globo (`0,65 m`) em `0,85 ms` (`~2` micro-passos físicos). **Invisível ao olho humano numa única queda, porém suficiente para gerar divergência caótica completa das 60 bolas em poucos segundos** — exatamente como na natureza — com **zero risco** de quebrar a calibração mecânica do globo.
2. **Densidade do ar $\rho(T, P, RH)$ e viscosidade $\mu_{\text{ar}}(T)$:** embora $\rho$ mude `60%` de La Paz (`0,800`) para Oslo (`1,283`), como a bola de sorteio é densa (`66 g`, $\rho_{\text{bola}} = 1008\text{ kg/m}^3$) e lenta no globo (`0–3,6 m/s`), o arrasto aerodinâmico total representa apenas **`0,19%` a `0,93%` do peso da bola**. Portanto, $\Delta F_d$ entre extremos planetários é de apenas `0,76` a `2,27 mN` (`0,12%` a `0,35%` do peso). Conclusão: **física exata, custo computacional zero (o solver já usa `FluidEnvironment.air_density`), zero risco de regressão mecânica, mas efeito macroscópico sutil (atua mais como perturbação caótica física real do que mudança visual)**.
3. **Empuxo $F_b = \rho V g$:** vale apenas `0,08%` a `0,13%` do peso (`Δ = 0,05%` entre extremos). Desprezível visualmente, mas trivial de incluir como `g * (1 - rho / rho_bola)` se desejar rigor total.
4. **Temperatura $T$ no COR da borracha natural $e(T)$:** é **de longe a variável com maior impacto macroscópico e visual** sobre a bola! Entre Oslo (`2 °C`, se não climatizado) e Cairo (`38 °C`), a variação de energia de rebote ($e^2$) pode chegar a **15%–25%**. **Porém, há dois alertas críticos:**
   - **Realismo de estúdio:** um estúdio de TV fechado é climatizado (`~20–23 °C`), então aplicar temperatura externa extrema direto na bola representa um modo *"ambiente aberto / ao ar livre"*, não um estúdio com ar-condicionado;
   - **Risco mecânico (S11):** pode alterar a altura do rebote na calha frontal sobre o `pino_trava` (`17,24 mm`) ou a energia de mistura na câmara.
5. **Umidade $RH$ e poeira (`PM2.5`/`PM10`/`dust`) no atrito $\mu$:** efeito qualitativo verdadeiro na natureza, **mas sem lei quantitativa universal para borracha–PMMA indoor** e com **alto risco de descalibrar** os 10 tubos (efeito de Routh já corrigido na `TASK-RF-031`) ou o arraste das pás. **Valor altíssimo na entropia da semente; na física, só como hipótese opcional estritamente limitada (`±5%`) e provada em SPIKE.**
6. **Vento externo (`wind_speed_10m`), vento solar (`NOAA`) e sismos (`USGS`):** **descartados** (decisão do mantenedor em 03/12/2026) — o globo Stresa é fechado em estúdio; apenas forças/fenômenos com atuação real dentro do globo (incluindo futura frente `S12` de vibração estrutural do motor + impactos das bolas) entram no projeto.

---

## 5. S11 · Riscos à calibração atual e protocolo de SPIKE antes de ativar física ambiental

Antes de habilitar qualquer modificador físico além do padrão ISA (especialmente $e(T)$ e $\mu(RH, \text{dust})$), o motor precisa rodar um **SPIKE headless determinístico** (`cargo test --release`) cobrindo **4 perfis extremos** (Padrão ISA, La Paz fria/alta, Manaus quente/úmida, Oslo fria/alta gravidade, Cairo quente/seca/empoeirada) × **10 sementes** (`2026..=2035`), verificando obrigatoriamente:

| Invariante já conquistado | Limite que NÃO pode regredir | Por que o ambiente pode afetar |
|---|---|---|
| Esvaziamento dos 10 tubos (sem travamento de Routh) | `100%` das bolas fora dos tubos em `< 1,0 s` após abertura das travas | Aumento de $\mu$ em ar muito seco pode reintroduzir aprisionamento orbital |
| Energia cinética de mistura na câmara | Faixa saudável sem pilha travada nem ejeção violenta pela boca frontal | Queda excessiva de $e(T)$ no frio amortece mistura; aumento de $e(T)$ no calor pode jogar bola fora |
| Captura e retenção no `pino_trava` (`17,24 mm`) | `6/6` bolas capturadas e retidas corretamente em `100%` dos ensaios (zero bola pulando o pino) | COR muito alto no calor aumenta o primeiro quique na calha frontal |
| Descida nas rampas zigue-zague e bandeja | Todas as 6 bolas chegam à bandeja e dormem ao final | Atrito muito alto ou COR muito baixo pode travar bola nas rampas |
| Divergência caótica verificada | Mesma semente `u64` em duas cidades distintas produz resultado diferente quando física ambiental está ligada, e **idêntico bit-a-bit** quando a mesma `(semente, snapshot)` é repetida | Garante que o acoplamento físico realmente atua e preserva replay auditável |

---

## 6. Mapeamento direto para Rust / Bevy (`src/physics/` vs `src/sorteio/`)

Para respeitar a diretriz arquitetural do projeto (**`src/physics/` permanece 100% Rust puro, sem HTTP, sem Bevy e 100% determinístico**):

- **`src/physics/ambiente.rs` *(ou extensão em `solver.rs` / `globe.rs`)* — núcleo puro e determinístico:**
  - `AmbienteLocal`: struct pura com `latitude_deg`, `longitude_deg`, `altitude_m`, `temperatura_c`, `pressao_hpa`, `umidade_pct`, `poeira_ug_m3`.
  - Funções puras testáveis em unidade: `gravidade_wgs84(lat, alt) -> f64`, `densidade_ar_umido(t_c, p_hpa, rh_pct) -> f64`, `viscosidade_sutherland(t_c) -> f64`.
  - Construtor `FluidEnvironment::de_ambiente(&AmbienteLocal) -> FluidEnvironment` e `Globe::novo_sorteio_com_ambiente(config, automatico, env, ajustes_materiais)`.
- **`src/sorteio/localidade.rs` e `src/sorteio/entropia.rs` — camada de aplicação (rede assíncrona + catálogo + UI):**
  - Catálogo brasileiro embutido (abertura instantânea em cidade brasileira aleatória via SO) + busca hierárquica `País → Estado → Cidade` + busca livre Open-Meteo Geocoding + client IBGE sob demanda.
  - Worker HTTP em thread dedicada com canais (`std::sync::mpsc`) alimentando um `Resource` Bevy sem jamais bloquear o `Update` ou o `FixedUpdate`.
  - Misturador criptográfico `SHA-256` / `BLAKE3` produzindo `semente_u64` + `ResumoEntropia` para exibição opcional no HUD/telemetria.

---

## 7. Veredito de suficiência da pesquisa

| Frente | Estado | Suficiente para avançar? | Próximo passo recomendado |
|---|---|---|---|
| **S8 · Entropia e semente criptográfica** | **Respondida** | **Sim** — arquitetura clara, segura offline e 100% reproduzível | Planejamento e implementação da Camada 1 |
| **S9 · APIs sem chave e seletor País → Estado → Cidade + BR aleatória** | **Respondida** | **Sim** — IBGE + Open-Meteo (Geocoding/Weather/Air Quality) + catálogo local | Planejamento e implementação da Fatia 2 e 3 |
| **S10 · Física de $g(\phi, h)$, $\rho(T, P, RH)$ e $\mu_{\text{ar}}(T)$** | **Respondida** | **Sim** — equações exatas, baixo risco, já suportadas por `FluidEnvironment` | Validar em SPIKE rápido (divergência caótica + zero regressão) |
| **S10/S11 · Física de $e(T)$ na borracha e $\mu(RH, \text{dust})$** | **Respondida após SPIKE e correção geométrica** | **Sim** — entram limitadas (`0,92..1,06` e `±5%`) | Ver nota abaixo |

> **Atualização (03/12/2026):** o SPIKE (`TASK-SPIKE-002`) revelou pulos do `pino_trava`, cuja causa era a geometria da calha, não as variáveis ambientais. Corrigida na `TASK-BG-004`, o reteste deu 110 de 110 sorteios perfeitos, e as duas variáveis entraram no modo padrão `Ambiente Real` (`TASK-RF-045`, `src/physics/ambiente.rs`). Relatório: `docs-mentor/rascunhos/analises/relatorios/2026-12-03--spike-fisica-ambiental-sorteio.md`.
