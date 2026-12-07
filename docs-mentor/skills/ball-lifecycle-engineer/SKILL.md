---
name: ball-lifecycle-engineer
description: Roteiro canônico passo a passo para criar ou editar modalidades de bola no motor físico Bevy, incluindo documentação tripartite, constantes de perfil, calibração dinâmica contínua, testes unitários, materiais visuais e relatórios de IA.
---

# Ciclo de Vida de Bolas Esportivas (`ball-lifecycle-engineer`)

Esta habilidade estabelece o protocolo de engenharia obrigatório para **adicionar uma nova modalidade de bola** ou **recalibrar/editar uma bola existente** no motor de física e no simulador 3D Bevy.

Qualquer alteração ou adição de bola deve manter a integridade física em dupla precisão (`f64`), testes de regressão com 100% de aprovação, calibração headless por IA com score $\ge 90\%$ e documentação tripartite detalhada.

---

## 1. Fluxo de Trabalho Cronológico Obrigatório (O Ciclo da Bola)

Toda vez que uma nova modalidade de bola for solicitada ou editada, o trabalho segue **estritamente esta ordem cronológica de 3 passos**:

```
[1. LER DOCS DA BOLA] ➔ [2. APLICAR NO CÓDIGO & CALIBRAR] ➔ [3. CRIAR FICHA TÉCNICA (POR ÚLTIMO)]
```

### Passo 1 — Consultar os Documentos da Bola (Pesquisa e Metrologia)
Antes de escrever qualquer linha de código, consulte quantos documentos forem necessários sobre a bola alvo, seguindo a **hierarquia de fontes**:
1. **Nível 1 (Sínteses Canônicas Concluídas):** `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/` (para ver como as bolas anteriores foram modeladas).
2. **Nível 2 (Motor e Arquitetura do Projeto):** `docs/DOC IMPLEMENTADO - SINTEZE/` (`1 - Principios...` e `4 - Sinteze motor e formulas/`).
3. **Nível 3 (Fontes Primárias e Pesquisas Estruturadas):**
   - `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/` (**cada bola possui 4 arquivos exaustivos de ensaios e normas**).
   - `docs/Pesquisas/pesquisas-estruturadas/01_fisica_inicial/`
   - `docs/Pesquisas/pesquisas-estruturadas/02_sintese_inicial/`
*Objetivo deste passo:* Coletar massa ($m$), raio ($R$), pressão ($P_0$), momento de inércia ($I$ ou $\alpha$), duração do impacto ($t_c$), rigidez, pontos de COR para a LUT, pontos de $C_D$ no túnel de vento e atritos com pisos.

### Passo 2 — Aplicar no Código Rust, Testar e Calibrar
Implemente e refine a física diretamente no motor:
1. Declarar a bola em `crates/nucleo_bolas/src/profile.rs` (`CANONICAL_*`, LUTs e enum).
2. Estender a suíte headless em `src/physics/ai_calibration.rs`.
3. Adicionar teste unitário de norma em `src/physics/mod.rs`.
4. Registrar visuais, materiais e telemetria em `src/main.rs`.
5. Executar `cargo test` e `cargo run -- --benchmark --<nome>` até atingir score $\ge 90\%$ e status `CALIBRATED_FIFA_PASS`.

### Passo 3 — Criar a Ficha Técnica e Documentação (Por Último!)
> [!IMPORTANT]
> **A ficha técnica deve ser criada por último!** A função dela não é planejar nem especular: é **auditar e espelhar fielmente o que foi aplicado e validado no código**. 
> Ela documenta com exatidão as 9 a 10 fórmulas (todas as comuns e as peculiares da bola), valores numéricos reais extraídos do código e o guia rápido de ajuste.

### Passo 4 — Modo de Jogo Nascido da Bola (Ficha em `Modos/`)
Todo modo com flag própria que usa a bola (`--falta`, `--sorteio`…) ganha uma ficha em `<N> - Bola de <Nome>/Modos/<Modo>.md`, escrita a partir do código, e uma linha na tabela "Modos e comandos" do `README.md` e no `0_Indice.md`. Modo que usa várias bolas (como a sala principal) fica em `2 — Sinteze Detalhada por Modalidade/Modos/`. As teclas do modo vivem só na ficha, nunca no `README.md`, que é visão geral (ADR-009, `docs-mentor/decisoes/2026-12-07--ADR-009--organizacao-da-documentacao-do-projeto.md`). A ficha guarda só o que poupa leitura de código:
- cabeçalho com a bola de origem (`CANONICAL_*`), as pastas do código e as tarefas;
- **Como rodar** (comando exato, conferido no `--help`) e pré-requisitos;
- **O que é**, em poucas linhas;
- **Controles**. Se o modo já tem catálogo de teclas testado no código (ex.: `src/sorteio/atalhos.rs`), aponte para ele em vez de copiar a lista;
- **Regras que não podem quebrar** e hipóteses sem medição publicada;
- **Onde aprofundar**: ficha técnica da bola, dossiê em `pesquisa-modos/`, ADRs.

Parâmetros da bola não são copiados para a ficha do modo; ela aponta para a ficha técnica (ADR de organização das pesquisas por modo de jogo).

---

## 2. Inventário Exaustivo de Onde Mexer


Toda adição ou edição de bola envolve **obrigatoriamente** este conjunto fechado de arquivos:

| # | Arquivo | O que fazer / Alterações necessárias |
|---|---|---|
| **1** | `crates/nucleo_bolas/src/profile.rs` | 1. Adicionar variante no enum `BallCategory`<br>2. Definir tabela de restituição `*_COR_LUT`<br>3. Definir tabela de arrasto `*_CD_LUT`<br>4. Criar a constante canônica `CANONICAL_*`<br>5. Registrar no array global `ALL_BALL_PROFILES` |
| **2** | `src/physics/ai_calibration.rs` | Estender os 5 testes da suíte headless no `match profile.category`: <br>• Teste 1: Queda padrão 2m (`target_nominal`, limites mín/máx de rebote, tempo de contato e compressão)<br>• Teste 2: Câmara fria 5°C<br>• Teste 3: Queda alta 10m e pico de aceleração (Gs)<br>• Teste 4: Desvio lateral por curva Magnus<br>• Teste 5: Distância de rolamento no piso |
| **3** | `src/physics/mod.rs` | Adicionar teste unitário automatizado `test_*_normative_drop_and_ai_suite` validando normas da federação (FIFA, FIBA, ITF, etc.) e exigindo score de IA $\ge 85\%$ |
| **4** | `src/main.rs` | 1. Importar `CANONICAL_*`<br>2. Adicionar slug em `safe_slug` e flags CLI (`--<nome>`)<br>3. Adicionar handles em `BallVisualMaterials`<br>4. Instanciar materiais PBR (cor e rugosidade) em `setup_scene`<br>5. Adicionar braço no `match new_profile.category` em `handle_calibration_inputs` (`[B]`/`[0]`)<br>6. Adicionar limites em `step_physics_fixed` (telemetria de ápice)<br>7. Adicionar faixa na régua de queda em `draw_room_and_trajectory_gizmos` |
| **5** | `docs/DOC IMPLEMENTADO - SINTEZE/.../<N> - Bola de <Nome>/` | Criar pasta oficial contendo a **estrutura tripartite obrigatória**:<br>• `<N> - Bola de <Nome>.md` (pesquisa e síntese de laboratório)<br>• `Ficha técnica e auditoria no código - <Nome>.md` (fórmulas e valores no Rust)<br>• `Alteraçoes feitas.md` (resumo executivo, checklist e métricas) |
| **6** | `README.md` | 1. Atualizar introdução com a nova modalidade<br>2. Adicionar comandos CLI no passo 1<br>3. Atualizar tabela de teclas (`[B]`/`[0]`)<br>4. Adicionar linha na tabela comparativa canônica da Seção 5 |
| **7** | `<N> - Bola de <Nome>/Modos/<Modo>.md`, tabela "Modos e comandos" do `README.md` e `0_Indice.md` | Só quando a bola ganha um modo com flag própria: ficha do modo (Passo 4), linha na tabela de modos e no índice, e entrada no mapa `docs-mentor/referencias.json` (`mentor ref nova`) |

---

## 2. Guia Matemático e Calibração Física

### A. Dimensão, Inércia e Geometria
- **Massa ($m$):** Sempre em quilogramas ($\text{kg}$), usar o valor central da norma oficial da modalidade.
- **Raio ($R$):** Deduzido da circunferência regulamentar ($C$):
  $$R = \frac{C}{2\pi}$$
- **Área Transversal ($A$):** $A = \pi R^2$.
- **Fator de Inércia ($\alpha$):**
  - Casca matemática infinitamente fina: $\alpha = 0,6667$.
  - Bola real com carcaça espumada, forro e bexiga: $\alpha \approx 0,615\text{ a }0,635$.
  - Inércia final: $I = \alpha \cdot m R^2$.

---

### B. Contato Viscoelástico e Rigidez de Membrana (`PneumaticMembrane`)
No solver contínuo, a força normal de compressão segue a lei de potência:
$$F_n(\delta) = k_{\text{membrane}} \cdot \delta^{\text{exponent}}$$

> [!WARNING]
> **Armadilha Crítica de Rigidez:** A rigidez dinâmica secante linear ($k_{\text{linear}}$ dada em $\text{N/m}$, ex: $45\,000\text{ N/m}$) **NUNCA** deve ser inserida diretamente em `k_membrane` se o expoente for diferente de $1,0$.
> Como $\delta$ está em metros ($\approx 0,015\text{ m}$), elevar um valor decimal a $1,30$ gera um número muito pequeno ($\sim 0,004$), tornando a bola excessivamente mole se o valor linear for usado puro!

**Como calcular o valor correto de `k_membrane`:**
1. A partir do tempo de contato medido experimentalmente ($t_c \sim 10\text{--}12\text{ ms}$):
   $$\omega_n \approx \frac{\pi}{t_c} \implies k_{\text{linear, secante}} \approx m \omega_n^2$$
2. Estimar a deformação máxima $\delta_{\text{ref}}$ para queda de 2m ($v_n \approx 6,26\text{ m/s}$), tipicamente $1,5\text{ a }2,0\text{ cm}$ ($0,015\text{--}0,020\text{ m}$).
3. Igualar as forças na deformação de referência:
   $$k_{\text{linear}} \cdot \delta_{\text{ref}} = k_{\text{membrane}} \cdot \delta_{\text{ref}}^{\text{exponent}} \implies k_{\text{membrane}} = k_{\text{linear}} \cdot \delta_{\text{ref}}^{1 - \text{exponent}}$$
4. Exemplos calibrados:
   - Campo ($m=0,430\text{ kg}$, $t_c \approx 9,5\text{ ms}$): $k_{\text{membrane}} = 195\,000$, $\text{exponent} = 1,38$.
   - Futsal ($m=0,420\text{ kg}$, $t_c \approx 10,6\text{ ms}$): $k_{\text{membrane}} = 245\,000$, $\text{exponent} = 1,34$.
   - Basquete ($m=0,600\text{ kg}$, $t_c \approx 11,5\text{ ms}$): $k_{\text{membrane}} = 185\,000$, $\text{exponent} = 1,30$.

---

### C. Tabela de Restituição Normal (`COR_LUT`)
A tabela mapeia velocidade de impacto $v_n$ para Coeficiente de Restituição ($e$):
- Em queda livre de altura $h_0$ atingindo rebote $h_1$:
  $$v_n = \sqrt{2 g h_0}, \quad e = \sqrt{\frac{h_1}{h_0}}$$
- A curva deve ser suave e estritamente decrescente em velocidades altas (histerese e dissipação viscoelástica):
  - $0\text{ m/s}$: Limite quase-estático (maior COR).
  - $2\text{--}3\text{ m/s}$: Toques leves / controle.
  - $6,0\text{--}6,3\text{ m/s}$: Ensaio oficial de drop test (2.0m ou 1.8m).
  - $10\text{ m/s}$: Queda alta / impacto intermediário.
  - $20\text{--}30\text{ m/s}$: Chute ou arremesso violento.

---

### D. Tabela de Arrasto Aerodinâmico (`CD_LUT`)
- Regimes aerodinâmicos mapeados a partir de dados de túnel de vento:
  - **Subcrítico:** Velocidades baixas ($\le 4\text{ a }8\text{ m/s}$), $C_D \approx 0,45\text{ a }0,52$.
  - **Crise de arrasto:** Transição onde a camada limite torna-se turbulenta devido a costuras ou relevos (*pebbles*), com queda abrupta de $C_D$.
  - **Pós-crítico / Supercrítico:** Estabilização em velocidades altas ($20\text{ a }40\text{ m/s}$), $C_D \approx 0,20\text{ a }0,36$.

---

## 3. Estrutura Tripartite Obrigatória de Documentação

> [!IMPORTANT]
> **Regra de Ouro do Fluxo da Bola: Código Primeiro, Ficha por Último.**
> A documentação e especialmente a `Ficha técnica e auditoria no código - <Nome>.md` **devem ser preenchidas por último**. Primeiro implementa-se no código (`crates/nucleo_bolas/src/profile.rs`, `crates/nucleo_bolas/src/solver.rs`, shaders, materiais e testes), calibra-se e valida-se no motor; em seguida, a ficha técnica é gerada para **espelhar fielmente o que foi efetivamente aplicado no código**. Essa é a função primordial da ficha técnica: auditar o código real.

### Hierarquia de Fontes de Dados e Pesquisa (Em caso de dúvida)
Quando houver qualquer dúvida métrica, física ou regulamentar sobre uma modalidade de bola, consulte as fontes na seguinte ordem de precedência:
1. **Nível 1 (Sínteses Canônicas Concluídas):**
   `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/` (fichas e estudos das modalidades já validadas).
2. **Nível 2 (Documentos Vizinhos do Motor e Arquitetura):**
   `docs/DOC IMPLEMENTADO - SINTEZE/` (especialmente `1 - Principios Fundamentais e Arquitetura/` e `4 - Sinteze motor e formulas/`).
3. **Nível 3 (Fontes Primárias e Pesquisas Estruturadas Originais):**
   - `docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/` (cada bola possui 4 arquivos exaustivos de pesquisa científica e laboratorial).
   - `docs/Pesquisas/pesquisas-estruturadas/01_fisica_inicial/`
   - `docs/Pesquisas/pesquisas-estruturadas/02_sintese_inicial/`

---

Ao criar a pasta `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/<N> - Bola de <Nome>/`, produza impreterivelmente estes 3 documentos:

### 1. `<N> - Bola de <Nome>.md` (Síntese Canônica de Pesquisa)
- Envelopes regulamentares das federações oficiais (dimensões, massa, pressão, ensaios de rebote).
- Catálogo de modelos comerciais de referência (Wilson, Molten, Adidas, Penalty, etc.).
- Comportamento dinâmico experimental (rigidez modal, dados de placa de força, ensaios de túnel de vento).
- Matriz de materiais de contato (coeficientes de atrito $\mu_s, \mu_k$, resistência ao rolamento $C_{rr}$ em diferentes pisos).

### 2. `Ficha técnica e auditoria no código - <Nome>.md` (Auditoria e Fórmulas no Rust)
Este documento deve espelhar com exatidão matemática o código Rust implementado, contendo:
- **Seção 1:** Tabela com os valores exatos de todos os campos injetados em `CANONICAL_*` no Rust.
- **Seção 2:** Tabelas detalhadas das LUTs de COR e $C_D$ com seus contextos práticos.
- **Seção 3:** Demonstração exaustiva de **todas as fórmulas que incidem sobre a bola**, divididas em comuns e peculiares:
  
  **A. Fórmulas Comuns (Presentes em Todas as Bolas):**
  1. *Força Gravitacional:* $\vec{F}_g = m \vec{g}$ e relação área/massa ($A/m$).
  2. *Força de Arrasto com Aumento por Giro (Spin Drag):* $C_D = \text{LUT} + \text{spin\_drag\_slope} \cdot S_p$ e $\vec{F}_{\text{drag}}$.
  3. *Força de Sustentação Magnus:* $\vec{F}_{\text{Magnus}}$ com o modelo de saturação específico (`ExponentialSaturation`, etc.).
  4. *Decaimento de Giro no Ar e Frenagem no Solo:* $\frac{d\vec{\omega}}{dt}$ aéreo ($\tau_{\text{sec}}$, arrasto quadrático ou acoplado à velocidade) e frenagem de pião axial no piso (`axial_spin_decay_ground`).
  5. *Contato Normal, Rigidez e Deformação Estrutural:* Lei de força normal ($F_n$), tempo analítico de choque ($t_c \approx \pi\sqrt{m/k}$) e comparação com medições experimentais.
  6. *Deformação Visual Máxima e Squash na GPU:* Limite de compressão $\delta_{\max}$ transmitido aos shaders.
  7. *Impacto Oblíquo e Atrito com Superfícies:* Decomposição em impulso normal ($\vec{J}_n$), tangencial ($\vec{J}_t$) com atrito de Coulomb e transferência de torque angular ($\Delta\vec{\omega} = \vec{b} \times \vec{J} / I$).
  8. *Transição Deslizamento-para-Rolamento (Slip-to-Roll) e Rolamento:* $\Delta v_{\text{slip-to-roll}} = \frac{v_{\text{slip}}}{1 + 1/\alpha}$, desaceleração $a = C_{rr} g$ e distância de parada.
  9. *Detecção Contínua de Colisão (CCD Analítico):* Fórmula do avanço de sub-passo ($t^*$) para prevenir tunelamento numérico.

  **B. Fórmulas Peculiares / Específicas da Categoria (Conforme a Construção da Bola):**
  - *Modelo Termo-Pneumático e Modulação do COR (Gay-Lussac):* Para bolas pressurizadas (futebol, basquete, vôlei, tênis, futsal), demonstrar $\Delta P(T)$ e a sensibilidade do COR à pressão e temperatura.
  - *Instabilidade de Esteira / Flutuação Estocástica (Float Serve / Knuckleball):* Processo de Ornstein-Uhlenbeck em bolas suscetíveis a desprendimento assimétrico de vórtices em baixo giro (vôlei, futebol).
  - *Transição e Crise de Arrasto Específica:* Efeito de rugosidade superficial granular (*pebbles* no basquete), covinhas (*dimples* no golfe) ou feltro fibroso Melton (tênis).
  - *Flambagem de Casca Fina Oca (`ThinShellBuckling`):* Para bolas ocas não-pressurizadas (tênis de mesa), registrar o limiar de colapso/fratura permanente.
  - *Impacto Hertziano de Alta Rigidez de Núcleo Sólido (`SolidViscoelasticCore`):* Para esferas sólidas multicamada (golfe), registrar a compressão hertziana sub-milissegundo.

- **Seção 4:** **Guia Rápido de Auditoria** ("O que Mudar para Ajustar o Comportamento?"), contendo tabela prática relacionando sintomas de simulação às variáveis e arquivos exatos para ajuste fino.

### 3. `Alteraçoes feitas.md` (Registro Executivo da Entrega)
- Resumo executivo das alterações arquiteturais.
- Tabela de arquivos criados e modificados.
- Resultados numéricos da suíte de calibração por IA (scores, rebotes, acelerações em Gs).
- Comandos CLI úteis para validação rápida.

---

## 4. Checklist de Execução e Verificação de Entrega

Antes de solicitar aprovação de fechamento (Portão 2), execute e confira:

```bash
# 1. Compilar e rodar a suíte completa de testes unitários (todos devem passar)
cargo test

# 2. Executar o benchmark headless individual da nova bola
cargo run -- --benchmark --<nome>

# 3. Conferir o relatório gerado em telemetry/ai_calibration_report_<nome>.json:
#    - Status deve ser "CALIBRATED_FIFA_PASS"
#    - Score deve ser >= 90.0%
#    - 8 de 8 métricas devem ser [PASS]

# 4. Validar integridade referencial e regras do Mentor
node mentor.mjs verificar

# 5. Conferir diagnóstico de saúde
node mentor.mjs doctor
```

---

## 5. Procedimento para Edição ou Recalibração de Bola Existente

Ao ajustar parâmetros de uma bola já existente (ex.: endurecer quique, alterar amortecimento ou peso):
1. Modifique a constante em `crates/nucleo_bolas/src/profile.rs`.
2. Rode `cargo test`. Se os testes da categoria quebrarem, avalie se a alteração foi intencional e ajuste os limiares em `src/physics/ai_calibration.rs` mantendo-os fiéis à norma regulamentar.
3. Atualize a `Ficha técnica e auditoria no código - <Nome>.md` com os novos valores.
4. Documente a razão do tuning na seção `Alteraçoes feitas.md`.
5. Valide que nenhuma outra bola sofreu regressão.

