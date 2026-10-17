# Otimização de Texturas e Shaders no Bevy

Este documento sintetiza as técnicas mais leves e eficientes para renderizar a sala de experimentos e as bolas no **Bevy Engine**, priorizando deixar a GPU livre de gargalos para focar os recursos do sistema na simulação física.

---

## 1. Visão Geral: O que é "Leve" na GPU?

Em computação gráfica, existem dois gargalos principais que afetam o desempenho:
1. **Gargalo de Banda de Memória / VRAM (Memory Bandwidth):** Causado por transferências contínuas de texturas grandes (PNGs/JPGs pesados), leituras de texturas sem mipmaps gerando *cache misses*, e recriação de malhas na CPU a cada quadro.
2. **Gargalo de Operações Aritméticas (ALU Bound):** Causado por fragment shaders executando laços longos (`for`), funções transcendentais complexas (`sin`, `cos`, `acos`) ou múltiplos produtos escalares por pixel em altas resoluções (1440p, 4K).

**A estratégia ideal é híbrida:** Usar matemática analítica simples onde ela custa quase zero de ALU, e pré-computar (fazer *bake*) texturas mínimas quando a fórmula matemática for muito complexa para ser avaliada em tempo real.

---

## 2. A Sala de Experimentos: Procedural em Espaço de Mundo (0 MB de VRAM)

Para uma sala cúbica de testes ($3 \times 3 \times 3\text{ m}$) com marcações métricas para acompanhar o quique das bolas:

### A. Por que NÃO usar imagens convencionais
* Cobrir paredes de 3 metros com texturas normais exigiria imagens de 4K ou 8K para evitar borrões quando a câmera se aproxima.
* Isso consumiria dezenas de megabytes de VRAM e largura de banda sem necessidade.

### B. A Técnica: Shader Analítico em *World Space*
* A cor da parede e as linhas da grade são obtidas diretamente da coordenada global do fragmento (`world_position`):
  * **Grade de 10 cm:** `fract(world_position.y * 10.0)`
  * **Grade de 1 m:** `fract(world_position.y * 1.0)`
* **Antialiasing Analítico de Linhas:**
  Para evitar que as linhas da régua fiquem pixeladas ou cintilem à distância, use derivadas parciais de tela:
  ```wgsl
  let dist = abs(fract(world_position.y * 10.0) - 0.5);
  let fw = fwidth(world_position.y * 10.0);
  let linha = 1.0 - smoothstep(espessura - fw, espessura + fw, dist);
  ```
* **Custo:** Menos de 10 instruções de ALU por pixel, **zero bytes de textura na VRAM** e **resolução infinita** (perfeitamente nítido em qualquer nível de zoom).

---

## 3. As Bolas: O Problema do Mapeamento UV vs Espaço de Objeto

Em esferas, o mapeamento UV tradicional por imagens 2D apresenta dois problemas crônicos:
1. **Distorção Polar e Costuras (*Pinching & Seams*):** Os polos norte e sul sofrem forte estiramento e deformação dos texels.
2. **Visualização de *Spin* (Velocidade Angular $\vec{\omega}$):** A física calcula a rotação contínua da bola no espaço 3D. Se a textura for procedural no espaço de objeto, ela gira automaticamente com o `Transform` da bola sem custo adicional.

### A Solução: Coordenadas de Objeto Normalizadas
* No Vertex/Fragment Shader, utilize o vetor unitário local:
  ```wgsl
  let p = normalize(in.local_position);
  ```
* O vetor `p` representa o ponto na casca da esfera. A cor, sulcos e rugosidade são calculados diretamente em função de `p`, sem coordenadas UV e sem costuras.

---

## 4. Estratégia Híbrida: Procedural Direto vs Bake no Arranque

| Tipo de Padrão | Técnica Recomendada | Custo de GPU | VRAM |
|---|---|---|---|
| **Basquete** (8 gomos, faixas pretas) | Procedural direto no Fragment Shader | Desprezível (< 20 instruções) | 0 MB |
| **Futebol Clássico** (32 gomos) | Procedural direto (32 produtos escalares) | Muito baixo | 0 MB |
| **Pingue-pongue / Bicolor** | Procedural direto (cor pura ou divisão de calotas) | Quase zero | 0 MB |
| **Golfe** (388 covinhas Fibonacci) | **Bake no arranque** (Cubemap/SDF minúsculo) | 1 leitura de textura (*fetch*) | < 1 MB |
| **Tênis / Beisebol** (curva da costura) | **Bake no arranque** (Textura de distância à curva) | 1 leitura de textura (*fetch*) | < 1 MB |

### Como funciona o Bake Procedural no Arranque:
1. Ao iniciar o jogo no Bevy (`App::new`), uma rotina em Rust calcula as 388 covinhas de golfe ou a curva matemática 3D da costura do tênis.
2. O resultado é gravado em um pequeno `Image` (ex.: Cubemap $6 \times 256^2$ ou textura 2D $512 \times 512$ com formato R8 ou RG8).
3. Essa imagem armazena apenas a **distância com sinal (*SDF*)** ou a normal perturbada.
4. O Fragment Shader simplesmente faz:
   ```wgsl
   let dist = textureSample(seam_lut, seam_sampler, p).r;
   ```
* **Vantagem:** Mantém o projeto 100% livre de assets externos (código gera tudo), com custo de renderização de **1 único texture sample** em vez de centenas de loops pesados por pixel.

---

## 5. Deformação Visual no Quique: Vertex Shader vs CPU

Durante o impacto de alta energia, a bola achata contra o chão ou a parede.

* **O que NÃO fazer:**
  * Modificar o buffer de vértices da malha (`Mesh::ATTRIBUTE_POSITION`) na CPU a cada quadro do impacto. Isso causa upload contínuo de buffers pela interface PCIe e impede que várias bolas compartilhem a mesma malha.
* **O que fazer (Deformação no Vertex Shader):**
  * Passe até 4 pares de contato $(\hat{n}, h)$ por bola via *Uniform Buffer*, onde $\hat{n}$ é a normal de contato e $h = R - \delta$ é a altura do plano de corte.
  * No Vertex Shader da bola:
    ```wgsl
    let s = dot(in.position, -normal_contato);
    if (s > h) {
        pos_deformada = in.position - (s - h) * (-normal_contato);
    }
    ```
  * Todas as bolas podem compartilhar uma única instância da icosfera (`Sphere::new(r).mesh().ico(n)`) na VRAM.

---

## 6. Formatos de Imagem e Compressão (Caso utilize imagens)

Se em algum momento modelos ou texturas prontas forem integrados:
* **Formato obrigatório:** **KTX2 com Basis Universal (BC7 no PC, ASTC no Mobile)** via `bevy/basis-universal`. Reduz o tamanho da textura na VRAM em até 75% comparado a PNGs.
* **Mipmaps habilitados:** Sem mipmapping, objetos pequenos ou distantes forçam a GPU a saltar texels no espaço de memória, destruindo a eficiência do cache de texturas L1/L2.

---

## 7. Implementação Recomendada no Bevy

* **Materiais:** Utilize `ExtendedMaterial<StandardMaterial, ShaderCustom>`:
  * O seu shader calcula apenas a cor difusa, relevo (normal) e rugosidade via coordenadas de objeto.
  * A iluminação física (PBR), sombras e reflexos continuam sendo resolvidos pelo pipeline altamente otimizado do Bevy.
* **Batching e Instanciamento:**
  * Bolas do mesmo tipo devem compartilhar o mesmo `Handle<Mesh>` e `Handle<ExtendedMaterial>`.
  * O Bevy agrupa automaticamente entidades com a mesma malha e material em uma única chamada de desenho (*Instanced Draw Call*).
