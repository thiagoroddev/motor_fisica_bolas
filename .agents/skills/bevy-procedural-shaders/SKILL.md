---
name: bevy-procedural-shaders
description: >-
  Implement procedural shaders, custom materials, and vertex deformations in WGSL for Bevy Engine
  without UV seams or texture VRAM overhead.
---

# Bevy Procedural Shaders & Materials (WGSL)

Esta habilidade orienta a criação de shaders procedurais em **WGSL** e materiais customizados via `ExtendedMaterial` no **Bevy Engine**, desenhando bolas esportivas e o cenário com alta nitidez, zero texturas pesadas na VRAM e deformação no Vertex Shader.

---

## 1. Princípios de Renderização

1. **Pintura em Espaço de Objeto (`Object Space`):**
   * Em esferas, nunca utilize mapeamento UV clássico (que sofre com estiramento e costuras polares).
   * No fragment shader, utilize o vetor local normalizado da casca:
     ```wgsl
     let p = normalize(in.local_position);
     ```
   * O padrão decorativo gira automaticamente no espaço 3D acompanhando o `Transform` físico da bola.

2. **Arquitetura `ExtendedMaterial` no Bevy:**
   * Estenda o `StandardMaterial` do Bevy:
     ```rust
     impl MaterialExtension for MaterialBola {
         fn fragment_shader() -> ShaderRef {
             "shaders/bola_procedural.wgsl".into()
         }
         fn vertex_shader() -> ShaderRef {
             "shaders/deformacao_impacto.wgsl".into()
         }
     }
     ```
   * O seu shader calcula a cor base, a rugosidade e perturba a normal; a iluminação física (PBR), sombras e reflexos são resolvidos pelo pipeline nativo do Bevy.

3. **Cenário em Espaço de Mundo (`World Space`):**
   * A sala de testes não deve usar imagens. Gere a grade métrica (10 cm e 1 m) usando `world_position.y`.
   * **Antialiasing analítico:** use derivadas parciais `fwidth()` com `smoothstep()` para linhas nítidas sem aliasing à distância:
     ```wgsl
     let dist = abs(fract(world_pos.y * 10.0) - 0.5);
     let fw = fwidth(world_pos.y * 10.0);
     let linha = 1.0 - smoothstep(largura - fw, largura + fw, dist);
     ```

---

## 2. Padrões Procedurais das Bolas

* **Futebol Clássico (Icosaedro Truncado):**
  * 32 produtos escalares por pixel contra os centros das faces (12 pentágonos + 20 hexágonos). A face com maior $(n_i \cdot p) / d_i$ define a cor branca/preta e o sulco da costura.
* **Basquete:**
  * 2 círculos máximos perpendiculares ($|p \cdot \hat{e}_1| < w$ e $|p \cdot \hat{e}_2| < w$) somados a 2 círculos menores laterais em arco. Ruído celular de Worley no relevo da normal para a pele granulada.
* **Estratégia de Cache para Padrões Densos (Golfe e Tênis):**
  * Não execute laços longos (como 388 covinhas de Fibonacci ou curvas contínuas complexas) no fragment shader por pixel em tempo real.
  * No `App::new`, faça o **bake procedural no arranque** gerando uma textura de distância (SDF / Cubemap $256 \times 256$). O fragment shader faz apenas 1 *texture sample*.

---

## 3. Deformação Visual no Quique (Vertex Shader)

Durante o impacto de alta energia com a parede, chão ou raquete:

* **O que NÃO fazer:** Nunca modifique os vértices da malha (`Mesh::ATTRIBUTE_POSITION`) na CPU a cada quadro.
* **O que fazer:** Passe os dados do contato via *Uniform Buffer* (normal $\hat{n}$ e penetração $\delta$, onde o plano de corte fica em $h = R - \delta$):
  ```wgsl
  let s = dot(in.position, -normal_contato);
  if (s > h) {
      pos_deformada = in.position - (s - h) * (-normal_contato);
  }
  ```
* Todas as bolas compartilham uma única malha de icosfera (`Sphere::new(r).mesh().ico(n)`) na VRAM sem tráfego de buffers pela interface PCIe.

---

## 4. Referências do Projeto
* Geometria e fórmulas dos padrões: `docs/01_fisica/10_geometria_procedural.md`
* Guia de otimização gráfica: `docs/otimizacao_texturas.md`
