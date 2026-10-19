# bevy-procedural-shaders

Papel no projeto: Shaders procedurais em WGSL, ExtendedMaterial e deformação de vértice · Versao: 1.0

## Decidido

- Renderize o padrão das bolas no espaço do objeto (`Object Space`) usando `normalize(in.local_position)`
- Use `ExtendedMaterial` sobre o `StandardMaterial` nativo do Bevy para herdar iluminação física PBR
- Aplique achatamento de impacto (`squash & stretch`) no Vertex Shader baseado nos planos de contato ativos
- Construa a régua e grid da sala no espaço de mundo (`World Space`) com antialiasing analítico via `fwidth()`

## Por quê

- Evita costuras polares e estiramento de mapeamento UV tradicional em esferas, com zero sobrecarga de VRAM para texturas rasterizadas.

## Não usamos

- Texturas gigantes de alta resolução na VRAM para representar gomos geométricos.
- Deformação de malha via recriação de buffers de vértice na CPU.

## Exemplo curto

```wgsl
let p = normalize(in.local_position);
let face_dist = dot(p, pentagon_normal);
let is_patch = step(0.85, face_dist);
```

## Revisar quando

- Na introdução de materiais PBR avançados com micro-relevo por Parallax Occlusion Mapping.
