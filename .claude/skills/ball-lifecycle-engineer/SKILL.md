---
name: ball-lifecycle-engineer
description: Roteiro canônico passo a passo para criar ou editar modalidades de bola no motor físico Bevy, incluindo documentação tripartite, constantes de perfil, calibração dinâmica contínua, testes unitários, materiais visuais e relatórios de IA.
---

# Ciclo de Vida de Bolas Esportivas (`ball-lifecycle-engineer`)

Esta habilidade estabelece o protocolo de engenharia obrigatório para **adicionar uma nova modalidade de bola** ou **recalibrar/editar uma bola existente** no motor de física e no simulador 3D Bevy.

Qualquer alteração ou adição de bola deve manter a integridade física em dupla precisão (`f64`), testes de regressão com 100% de aprovação, calibração headless por IA com score $\ge 90\%$ e documentação tripartite detalhada.

---

## 1. Inventário Exaustivo de Onde Mexer

Toda adição ou edição de bola envolve **obrigatoriamente** este conjunto fechado de arquivos:

| # | Arquivo | O que fazer / Alterações necessárias |
|---|---|---|
| **1** | `src/physics/profile.rs` | 1. Adicionar variante no enum `BallCategory`<br>2. Definir tabela de restituição `*_COR_LUT`<br>3. Definir tabela de arrasto `*_CD_LUT`<br>4. Criar a constante canônica `CANONICAL_*`<br>5. Registrar no array global `ALL_BALL_PROFILES` |
| **2** | `src/physics/ai_calibration.rs` | Estender os 5 testes da suíte headless no `match profile.category`: <br>• Teste 1: Queda padrão 2m (`target_nominal`, limites mín/máx de rebote, tempo de contato e compressão)<br>• Teste 2: Câmara fria 5°C<br>• Teste 3: Queda alta 10m e pico de aceleração (Gs)<br>• Teste 4: Desvio lateral por curva Magnus<br>• Teste 5: Distância de rolamento no piso |
| **3** | `src/physics/mod.rs` | Adicionar teste unitário automatizado `test_*_normative_drop_and_ai_suite` validando normas da federação (FIFA, FIBA, ITF, etc.) e exigindo score de IA $\ge 85\%$ |
| **4** | `src/main.rs` | 1. Importar `CANONICAL_*`<br>2. Adicionar slug em `safe_slug` e flags CLI (`--<nome>`)<br>3. Adicionar handles em `BallVisualMaterials`<br>4. Instanciar materiais PBR (cor e rugosidade) em `setup_scene`<br>5. Adicionar braço no `match new_profile.category` em `handle_calibration_inputs` (`[B]`/`[0]`)<br>6. Adicionar limites em `step_physics_fixed` (telemetria de ápice)<br>7. Adicionar faixa na régua de queda em `draw_room_and_trajectory_gizmos` |
| **5** | `docs/DOC IMPLEMENTADO - SINTEZE/.../<N> - Bola de <Nome>/` | Criar pasta oficial contendo a **estrutura tripartite obrigatória**:<br>• `<N> - Bola de <Nome>.md` (pesquisa e síntese de laboratório)<br>• `Ficha técnica e auditoria no código - <Nome>.md` (fórmulas e valores no Rust)<br>• `Alteraçoes feitas.md` (resumo executivo, checklist e métricas) |
| **6** | `README.md` | 1. Atualizar introdução com a nova modalidade<br>2. Adicionar comandos CLI no passo 1<br>3. Atualizar tabela de teclas (`[B]`/`[0]`)<br>4. Adicionar linha na tabela comparativa canônica da Seção 5 |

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

Ao criar a pasta `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/<N> - Bola de <Nome>/`, produza impreterivelmente estes 3 documentos:

### 1. `<N> - Bola de <Nome>.md` (Síntese Canônica de Pesquisa)
- Envelopes regulamentares das federações oficiais (dimensões, massa, pressão, ensaios de rebote).
- Catálogo de modelos comerciais de referência (Wilson, Molten, Adidas, Penalty, etc.).
- Comportamento dinâmico experimental (rigidez modal, dados de placa de força, ensaios de túnel de vento).
- Matriz de materiais de contato (coeficientes de atrito $\mu_s, \mu_k$, resistência ao rolamento $C_{rr}$ em diferentes pisos).

### 2. `Ficha técnica e auditoria no código - <Nome>.md` (Auditoria e Fórmulas no Rust)
- Tabela com os valores exatos de todos os campos injetados em `CANONICAL_*` no Rust.
- Tabelas detalhadas das LUTs de COR e $C_D$ com seus contextos práticos.
- Seção de equações físicas resolvidas no código, demonstrando o cálculo numérico para:
  1. Força gravitacional ($\vec{F}_g = m \vec{g}$)
  2. Força de arrasto com aumento por rotação ($\vec{F}_{\text{drag}}$)
  3. Força de sustentação Magnus com saturação ($\vec{F}_{\text{Magnus}}$)
  4. Contato viscoelástico normal contínuo e tempo de choque
  5. Decaimento rotacional no ar e frenagem no piso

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
1. Modifique a constante em `src/physics/profile.rs`.
2. Rode `cargo test`. Se os testes da categoria quebrarem, avalie se a alteração foi intencional e ajuste os limiares em `src/physics/ai_calibration.rs` mantendo-os fiéis à norma regulamentar.
3. Atualize a `Ficha técnica e auditoria no código - <Nome>.md` com os novos valores.
4. Documente a razão do tuning na seção `Alteraçoes feitas.md`.
5. Valide que nenhuma outra bola sofreu regressão.
