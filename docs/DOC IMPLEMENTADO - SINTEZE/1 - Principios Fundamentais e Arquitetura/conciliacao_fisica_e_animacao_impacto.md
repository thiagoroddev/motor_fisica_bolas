# Conciliação entre Física e Animação Visual no Impacto Pé-Bola

Este documento explica a arquitetura implementada em `src/biomecanica/rig.rs`, `src/biomecanica/flight.rs` e `src/biomecanica/visual.rs` para conciliar **cálculos físicos rigorosos de lançamento e voo** com **realismo visual de deformação e contato em super câmera lenta (`0.02×`)**.

---

## 1. Por Que Física e Visual Entravam em Conflito Quando Acoplados Diretamente

Em um chute de futebol real observado em câmeras de alta velocidade (`1.000–5.000 fps`), ocorrem simultaneamente dois fenômenos de naturezas distintas:

1. **Fenômeno Físico Global (Transferência de Momento Linear e Angular):**
   - O pé transfere impulso total $\mathbf{J} = \int_0^{t_c} \mathbf{F}(t)\,dt$ ao centro de massa da bola ao longo de uma janela de residência (*dwell time*) $t_c \approx 12\text{ a }15\text{ ms}$, acelerando a bola de $0\text{ m/s}$ até $\sim 25\text{–}30\text{ m/s}$ com rotação $\boldsymbol{\omega}$ determinada pela alavanca excêntrica do ponto de impacto.
2. **Fenômeno Geométrico Local na Casca Pressurizada (Deformação Unilateral):**
   - A bola **não é um elipsoide rígido que encolhe por inteiro**. Apenas a calota traseira onde a chuteira pressiona afunda localmente ($\sim 2,8\text{ a }3,5\text{ cm}$), formando uma cavidade côncava moldada ao peito do pé cercada por um colarinho de expansão radial, enquanto **o hemisfério frontal da bola (voltado para o gol) permanece 100% redondo e esférico**.

Quando se tenta resolver os dois fenômenos alterando diretamente o `Transform` global da esfera ou misturando offsets visuais na posição física da bola, surgem três anomalias clássicas em câmera lenta:

- **Efeito "Parede Invisível":** aplicar `Transform::scale = Vec3(bulge, ratio, bulge)` achata os dois lados da esfera simetricamente; a frente da bola (que está livre no ar) se achata como se estivesse batendo contra uma parede invisível.
- **Salto e Recuo na Captura de Impulso:** se o solver rígido do MuJoCo move a bola nos primeiros `1–2 ms` e em seguida uma rotina de condução reposiciona a bola a partir do ponto inicial ou subtrai `- normal * compressao`, a bola avança e depois **volta para trás**.
- **Descontinuidade na Saída do Pé (`u = 1.0`):** se a posição durante o contato segue o deslocamento do pé e, no instante de separação, é sobrescrita por uma posição analítica fixa (`release_pos`), ocorre um segundo salto para trás no momento de entrar em voo livre.

---

## 2. Arquitetura de Conciliação em Duas Camadas Desacopladas

A solução implementada separa estritamente a **Camada 1 (Cálculo Físico Monotônico do Centro de Massa)** da **Camada 2 (Animação Visual Procedural Unilateral da Malha 3D)**.

```mermaid
flowchart TD
    A["MuJoCo 1 kHz (Solver Elíptico 6D)"] -->|"Buffer isolado mujoco_capture_qpos/qvel"| B["Captura de Impulso 3D (v_target, omega_target, normal)"]
    B --> C["Camada 1: Física Monotônica (KickRig::step)"]
    B --> D["Estado de Animação (BallContactDeformation)"]
    C -->|"ΔP(u) > 0 em todos os passos"| E["Hand-off Contínuo C¹ (u = 1.0) -> AerodynamicFlight 240 Hz"]
    C -->|"Posição 1:1 (sem offsets)"| F["Transform::translation & rotation (visual.rs)"]
    D -->|"Apenas vértices locais (μ > -0.04)"| G["Camada 2: Deformação Unilateral + Moldagem ao Pé + Oscilação Pós-Saída"]
```

---

## 3. Camada 1 · Física Monotônica com Conservação de Impulso (`src/biomecanica/rig.rs`)

### 3.1. Captura de Impulso em Buffer Auxiliar Isolado
Nos primeiros `1 a 2 ms` em que os elipsoides da chuteira (`boot_instep_r`, `boot_toe_r`, `boot_heel_r`) tocam a esfera da bola no MuJoCo:
- O solver 6D calcula a resposta natural de colisão com atrito elíptico, determinando a velocidade final de lançamento $\mathbf{v}_{\text{target}}$, o vetor de spin $\boldsymbol{\omega}_{\text{target}}$ e a normal ponderada de impacto $\hat{\mathbf{n}}$.
- Para impedir que o impulso instantâneo do MuJoCo jogue a bola `~5 cm` à frente no primeiro passo e cause recuo depois, esse estado bruto é lido e mantido em buffers isolados (`mujoco_capture_qpos` e `mujoco_capture_qvel`). O `qpos` e `qvel` reais da bola permanecem 100% sob controle da curva viscoelástica desde o `1º ms`.

### 3.2. Curva Viscoelástica Senoidal e Integral Monotônica
Durante a janela de contato $t \in [0, t_c]$ (com $t_c \in [11, 15]\text{ ms}$ e fase normalizada $u = t / t_c \in [0, 1]$):

1. **Força Instantânea de Contato (Conservação Exata de Impulso):**
   $$F(u) = F_{\text{peak}} \sin(\pi u), \qquad F_{\text{peak}} = \frac{\pi}{2} \frac{J_{\text{total}}}{t_c}$$
   onde $\int_0^{t_c} F(t)\,dt = J_{\text{total}}$.

2. **Velocidade Instantânea Estritamente Crescente:**
   $$\mathbf{v}(u) = \mathbf{v}_{\text{target}} \cdot s(u), \qquad s(u) = \frac{1}{2}\bigl(1 - \cos(\pi u)\bigr) \in [0, 1]$$
   Como $s'(u) = \frac{\pi}{2}\sin(\pi u) \ge 0$, a velocidade da bola cresce suavemente de $0$ em $u = 0$ até $\mathbf{v}_{\text{target}}$ em $u = 1$, sem jamais diminuir durante o contato.

3. **Posição Integrada Estritamente para Frente (Invariante de Não-Recuo):**
   A posição do centro da bola avança a cada passo $k$ pelo incremento exato da primitiva analítica de $s(u)$:
   $$P(u) = \int_0^u s(\xi)\,d\xi = \frac{1}{2}\left(u - \frac{\sin(\pi u)}{\pi}\right)$$
   $$\Delta \mathbf{x}_k = \mathbf{v}_{\text{target}} \cdot T_{\text{carry}} \cdot \bigl(P(u_k) - P(u_{k-1})\bigr)$$
   Como $P(u_k) > P(u_{k-1})$ para todo $u_k > u_{k-1}$, vale a invariante matemática:
   $$\Delta \mathbf{x}_k \cdot \hat{\mathbf{u}}_{\text{chute}} > 0 \quad \forall k \in \{1, \dots, N\}$$
   A bola **nunca recua** nem durante a captura, nem durante a compressão, nem na transição para o voo.

4. **Transição Contínua ($C^1$) para o Voo Aerodinâmico (`src/biomecanica/flight.rs`):**
   Quando $u = 1.0$, `is_foot_in_contact_with_ball()` passa a `false`. O solver aerodinâmico de `240 Hz` (`AerodynamicFlight`) assume a bola diretamente na posição integrada $\mathbf{x}(1.0)$ e velocidade $\mathbf{v}_{\text{target}}$, sem nenhum `release_pos` substituto.

---

## 4. Camada 2 · Animação Visual Unilateral Desacoplada (`src/biomecanica/visual.rs`)

A camada visual não altera nenhuma variável física do `KickRig` nem do `AerodynamicFlight`. Ela lê o descritor `BallContactDeformation` e atua apenas sobre os vértices locais da malha da bola (`OfficialFootballVisual`) e de seus 9 filhos (`OfficialFootballSeams`: 3 anéis de costura e 6 gomos pentagonais) através do componente `DeformableBallPart`.

### 4.1. Posição e Escala Globais Intactas
- `transform.translation` recebe diretamente a posição física monotônica da bola (sem somar nem subtrair offsets de compressão).
- `transform.rotation` mantém a rotação física contínua da bola (sem giros abruptos `from_rotation_arc` que fariam os gomos pretos saltarem de lugar).
- `transform.scale` permanece fixo em `Vec3::ONE` durante todo o chute.

### 4.2. Deformação Unilateral por Hemisfério (`displace_ball_point_unilateral`)
Para cada vértice da bola e das costuras/gomos, calcula-se sua direção unitária no espaço de mundo $\mathbf{u}_{\text{world}}$ em relação ao centro da bola e o cosseno diretor em relação ao lado do pé $\mathbf{c}_{\text{pé}} = -\hat{\mathbf{n}}_{\text{impacto}}$:
$$\mu = \mathbf{u}_{\text{world}} \cdot \mathbf{c}_{\text{pé}} \in [-1, 1]$$

A malha é dividida em três zonas físicas:

| Zona Angular | Condição em $\mu$ | Comportamento Visual dos Vértices |
|---|---|---|
| **1. Hemisfério Frontal (Oposto ao Pé)** | $\mu \le -0,04$ | **Deslocamento zero ($r = r_{\text{bola}}$).** A metade da frente da bola voltada para o gol permanece 100% redonda e esférica. |
| **2. Colarinho Viscoelástico Periférico** | $-0,04 < \mu \le \mu_{\text{cap}}$ | Expansão radial suave ao redor da chuteira ($\Delta r = +0,22\,\delta_{\text{indent}}\sin^2(\pi t_{\text{rim}})$), representando o deslocamento lateral do ar pressurizado. |
| **3. Cavidade Direta do Pé** | $\mu > \mu_{\text{cap}}$ | Afundamento unilateral até o plano/copo de compressão $h_{\text{plane}} = r_{\text{bola}} - \delta_{\text{indent}}$ combinado à moldagem direta contra os 3 elipsoides 3D da chuteira (`boot_snapshots`), garantindo que o pé empurre a casca sem atravessá-la. |

### 4.3. Oscilação Elástica Pós-Saída (`post_release_ms > 0`)
Nos primeiros milissegundos após a bola desgrudar do pé (`contact_phase > 1.0`), a profundidade de indentação decai exponencialmente modulada por $\cos(\omega_{\text{casca}} t)$, reproduzindo a recuperação elástica e a vibração natural da casca pressurizada observadas em câmera lenta, enquanto o centro de massa já viaja livremente pelo solver aerodinâmico.

---

## 5. Verificação Automatizada

As invariantes desta conciliação são protegidas por três testes unitários executados nos gates do projeto:

1. `src/biomecanica/rig.rs > tests::bola_avanca_monotonicamente_sem_recuo_durante_todo_o_contato_e_transicao`: avança de `1 ms` em `1 ms` nos 4 presets cobrindo a aproximação, os `14 ms` de contato e a transição para o voo livre, verificando $\Delta z \ge 0$ e velocidade monotônica em 100% dos passos.
2. `src/biomecanica/visual.rs > tests::deformacao_direcional_da_bola_ativa_durante_contato_pe_bola`: comprova que `transform.scale == Vec3::ONE`, que os vértices no lado do pé ($\mu > 0,92$) afundam significativamente ($r < 0,92\,r_{\text{bola}}$) e que os vértices no hemisfério frontal ($\mu < -0,25$) permanecem 100% esféricos ($\text{erro} < 10^{-4}\text{ m}$).
3. `src/biomecanica/rig.rs > tests::contato_viscoelastico_tem_duracao_e_compressao_realistas`: valida duração de contato (`13–14 ms`), compressão máxima (`2,88–3,39 cm`), força máxima (`1.113–1.534 N`) e conversão de gol nos 4 presets.
