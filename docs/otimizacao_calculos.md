# Otimização de Cálculos e Simulação Física no Bevy

Este documento sintetiza as melhores práticas e técnicas arquiteturais para simulação física de alto desempenho na engine **Bevy** (Rust), com foco em estabilidade numérica, baixo consumo de CPU e escalabilidade.

---

## 1. Desacoplamento Físico-Visual (`FixedUpdate` + Interpolação)

A física **nunca** deve ser atualizada no schedule visual comum (`Update`), pois deltas de tempo variáveis causam instabilidade numérica, tunelamento e não-determinismo.

### A. Passo Fixo via `Time<Fixed>`
* A simulação roda no schedule `FixedUpdate`.
* Escolha uma taxa base estável (ex.: 60 Hz ou 1 kHz dependendo da necessidade geral do sistema).
* O acumulador interno do Bevy garante que se um frame demorar mais para renderizar, múltiplos passos físicos serão executados de forma determinística.

### B. Interpolação de Transformações Gráficas
* Se a física roda a 60 Hz ou 120 Hz e a tela do usuário a 144 Hz ou 240 Hz, **não aumente a taxa global da física** apenas para suavizar o visual.
* **Técnica:** Mantenha no componente da entidade a posição anterior (`pos_anterior`) e a posição atual (`pos_atual`). No `Update` de renderização, interpole o `Transform` visual usando a fração de avanço:
  ```rust
  let alpha = time_fixed.overstep_fraction();
  transform.translation = pos_anterior.lerp(pos_atual, alpha).as_vec3();
  transform.rotation = rot_anterior.slerp(rot_atual, alpha).as_f32();
  ```
* **Resultado:** O movimento fica perfeitamente suave na tela sem dobrar o custo de cálculos da CPU.

---

## 2. Sub-stepping Adaptativo e Localizado

Impactos realistas de corpos rígidos (ex.: bolas com alta restituição como pingue-pongue e golfe) exigem passos de tempo de contato diminutos ($\Delta t \approx 30\text{ a }40\,\mu\text{s}$) para que a mola do impacto não exploda numericamente e mantenha a conservação de energia.

* **O Erro:** Rodar a simulação inteira do mundo a 25.000 Hz.
* **A Técnica:**
  1. O mundo em voo livre avança em um passo macro (ex.: $\Delta t_{\text{base}} = 1\text{ ms}$ / 1 kHz).
  2. Bolas que estão em contato ou que o CCD indicou que entrarão em contato no próximo passo subdividem **apenas o seu próprio tempo** em $N$ sub-passos:
     $$N = \left\lceil \frac{\Delta t_{\text{base}}}{\Delta t_{\text{contato}}} \right\rceil$$
  3. Bolas em colisão mútua compartilham o menor $\Delta t_{\text{contato}}$ entre elas.
* **Resultado:** O custo de dezenas de milhares de avaliações por segundo ocorre apenas durante os breves milissegundos do quique e apenas para os corpos em impacto.

---

## 3. Detecção Contínua de Colisão (CCD) Analítica

Em altas velocidades (ex.: saques de tênis ou tacadas de golfe a 30–50 m/s), uma bola pode percorrer vários centímetros em 1 ms, atravessando paredes (*tunelamento*).

* **Evite:** Raycasts caros com malhas complexas.
* **Técnica:** Para sala cúbica e esferas, use a **solução analítica contínua**:
  * **Esfera–Plano:** Ponto no tempo $t^*$ dentro do intervalo $[0, \Delta t]$ onde a distância ao plano anula o raio $R$:
    $$t^* = \frac{R - (\hat{n} \cdot x - d)}{\hat{n} \cdot v}$$
  * Se $0 \le t^* < \Delta t$ e $\hat{n} \cdot v < 0$, o contato é resolvido antecipadamente no instante exato da colisão.

---

## 4. Aceleração Espacial (Broadphase)

Para evitar checagens de colisão $O(N^2)$ quando houver múltiplas bolas no cenário:

* **Spatial Hash Grid (Grade Regular Uniforme):**
  * Para ambientes fechados (como a sala de $3 \times 3 \times 3\text{ m}$), uma grade 3D regular com tamanho de célula igual ou ligeiramente maior que o diâmetro da maior bola é ótima.
  * Mapeamento direto de célula: `(floor(pos.x / D), floor(pos.y / D), floor(pos.z / D))`.
  * Inserção e consulta de vizinhos em tempo quase $O(1)$.
* **Bítons / Bitmasks:** Para dezenas de bolas, listas compactas de índices evitam alocações de memória a cada frame.

---

## 5. Arquitetura de Dados no Bevy ECS

O ECS do Bevy é baseado em tabelas contíguas na memória (*Archetypes* / *Table Storage*). Estruture seus componentes para favorecer o cache da CPU (L1/L2/L3):

### A. Separação de Dados Quentes e Frios
* **Quentes (acessados todo sub-passo):**
  ```rust
  #[derive(Component)]
  pub struct Kinematics {
      pub pos: DVec3,
      pub vel: DVec3,
      pub rot: DQuat,
      pub ang_vel: DVec3,
  }
  ```
* **Frios (propriedades constantes ou raramente alteradas):**
  ```rust
  #[derive(Component)]
  pub struct BallProperties {
      pub radius: f64,
      pub mass: f64,
      pub restitution: f64,
      pub friction: f64,
      pub inertia: f64,
  }
  ```
* Evita que dados que não mudam ocupem as linhas de cache onde a integração de velocidade e posição é computada.

### B. Iteração Paralela com Rayon (`par_iter_mut`)
* Para etapas em lote (como aerodinâmica, gravidade e integração de voo livre de múltiplos corpos), utilize a paralelização nativa do Bevy:
  ```rust
  query.par_iter_mut().for_each(|(mut kin, props)| {
      // Cálculo de arrasto, Magnus e avanço semi-implícito de Euler
  });
  ```

### C. Zero Alocações no Loop Quente
* Coleções temporárias (como listas de pares de contato) devem viver em um recurso de estado (`Resource`) com buffers reutilizáveis:
  ```rust
  #[derive(Resource, Default)]
  pub struct CollisionWorkspace {
      pub contacts: Vec<ContactPair>,
  }
  // No início do sistema:
  workspace.contacts.clear(); // Reutiliza capacidade alocada sem chamar malloc
  ```

### D. Cuidado com Change Detection Desnecessário
* Obter `mut kin` marca o componente como modificado mesmo se o valor for o mesmo.
* Se outros sistemas dependem de `Changed<Kinematics>`, evite escritas redundantes.

---

## 6. Precisão Numérica e Otimizações de Compilador

* **`f64` no Integrador, `f32` no Render:**
  * No acumulador físico e nas equações de atrito e restituição, use `f64` (`glam::DVec3`). Passos de $30\,\mu\text{s}$ somados milhões de vezes acumulam erros de arredondamento em `f32`.
  * Converta para `f32` apenas ao gravar no `Transform` do Bevy.
* **SIMD Habilitado:**
  * O `glam` utiliza instruções vetoriais SSE/AVX nativamente no Rust.
  * Certifique-se de compilar seus releases com:
    ```toml
    # No .cargo/config.toml
    [build]
    rustflags = ["-C", "target-cpu=native"]
    ```

---

## 7. Diagnóstico e Profiling

* **Tracy Profiler (`bevy/trace_tracy`):**
  * Habilite a feature `trace_tracy` no Bevy.
  * Permite inspecionar a timeline dos sistemas no micro-segundo exato, mostrando se o gargalo está na integração, no broadphase ou na atualização visual.
