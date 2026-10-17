# 04 — Bibliotecas: o que já existe e o que vale escrever

Levantamento feito em 2026-10-12, com versões do crates.io. **Bevy 0.20.0** saiu em 2026-10-08, e algumas bibliotecas do ecossistema ainda estão acompanhando.

## 1. Rust e bibliotecas em C/C++
- **Rust consegue usar bibliotecas em C e C++.** O mecanismo se chama FFI. Na prática existem os crates `-sys` (ligação crua com a biblioteca C, gerada pelo `bindgen`) e, por cima deles, um crate "seguro" em Rust. Exemplos: `sdl2`, `mujoco-rs` (MuJoCo, em C), `physx` (PhysX, em C++).
- **Mas o ecossistema do Bevy é quase todo Rust puro**: matemática (`glam`), renderização (`wgpu`), shaders (`naga`), física (`rapier`, `avian`). As dependências em C ficam escondidas no nível do sistema operacional: drivers de vídeo (Vulkan/OpenGL), áudio (ALSA no Linux), janelas.
- **Rust não é tão recente**: a versão 1.0 é de 2015. Para matemática, física, otimização e interface o ecossistema já é maduro.
- **Preço de usar C/C++**: precisa de compilador C, a compilação fica mais lenta e frágil, compilar para web (wasm) e para outras plataformas fica bem mais difícil, e erros de memória da biblioteca C escapam das garantias do Rust.
- **Recomendação**: só Rust puro neste projeto. O solver é pequeno (esferas e planos), e nenhuma biblioteca em C faz o que precisamos (bola de ar com pressão, Magnus, e(v)) melhor do que escrever.

## 2. Bibliotecas recomendadas
| Biblioteca | Versão (2026-10) | Para quê | Compatível com Bevy 0.20? | Decisão |
|---|---|---|---|---|
| **bevy** | 0.20.0 | engine: janela, ECS, render, shaders, gizmos, tempo virtual (câmera lenta) | — | **USAR** |
| **glam** (vem com o Bevy) | 0.34 | vetores e quatérnios; `DVec3`/`DQuat` em f64 para o estado físico | sim | **USAR** |
| **serde** + **ron** | ron 0.12 | arquivos de dados de cada bola (`futebol.ron`), editáveis sem recompilar | sim (independe do Bevy) | **USAR** |
| **bevy_egui** + **egui_plot** | 0.43 / 0.37 | painel com sliders (pressão, temperatura, gravidade) e **gráficos ao vivo** (altura × tempo, força × tempo, energia) | sim (0.43 já usa Bevy 0.20) | **USAR** |
| **approx** | 0.5 | comparar números com tolerância nos testes | sim | **USAR** (só nos testes) |
| **argmin** | 0.11 | otimização numérica: ajustar parâmetros ⚙ contra resultados de drop tests publicados e rastreáveis | independe | **USAR** apenas com dados externos identificados |
| **noise** | 0.9 | Perlin, simplex, Worley na CPU | independe | OPÇÃO: os shaders da GPU precisam das funções em WGSL, portadas à mão |
| **uom** | 0.38 | unidades verificadas pelo compilador (impede somar metro com segundo) | independe | OPÇÃO: dá segurança, mas deixa o código verboso. Sugestão: usar só na camada de dados e calibração |
| **physical_constants** | 0.5 (2022) | constantes CODATA | — | **NÃO precisa**: as poucas constantes do projeto ficam em `constantes.rs` ([01_constantes](01_constantes.md)) |

## 3. Motores de física prontos: por que NÃO são o núcleo
| Motor | Linguagem | Situação | Por que não serve como núcleo |
|---|---|---|---|
| **Avian 3D** | Rust (Bevy nativo, XPBD) | 0.7 usa **Bevy 0.19**, ainda não 0.20 | sem arrasto quadrático, Magnus, bola de ar com pressão, e(v), contato complacente com t_c real |
| **Rapier 3D** / bevy_rapier3d | Rust | 0.37 já usa Bevy 0.20 | mesmo motivo; contato impulsivo |
| **MuJoCo** (`mujoco-rs`) | C, com wrapper Rust | ativo | contato complacente bom, mas é C, pesado para isto e sem modelo de pressão |
| **PhysX** (`physx`) | C++ | wrapper parado desde 2023 | C++, desatualizado |
| **Project Chrono**, **LIGGGHTS** | C++ | — | ótimos para **ler** o modelo Hertz–Mindlin; não para embutir |

**Uso possível do Rapier**: um **modo comparação** (a mesma bola, lado a lado, no nosso solver e no Rapier) para mostrar a diferença entre física de jogo e física realista. Opcional.

## 4. O que vamos escrever (pequeno, e é o coração do projeto)
| Módulo | Conteúdo (fórmulas de [02_formulas](02_formulas.md)) | Tamanho estimado |
|---|---|---|
| `constantes.rs` | todas as constantes de [01_constantes](01_constantes.md) | pequeno |
| `dados.rs` | leitura dos `.ron` das bolas, superfícies e implementos ([03_tabela_bolas](03_tabela_bolas.md)) | pequeno |
| `corpo.rs` | F01–F07 | pequeno |
| `aero.rs` | F10–F18 | pequeno |
| `contato.rs` | F20–F28, F30–F36 | médio |
| `atrito.rs` | F40–F46 | médio |
| `colisao.rs` | F50–F52 | pequeno |
| `solver.rs` | F60–F64 (sub-passos, CCD, laço de 1 kHz) | médio |
| `lancamento.rs` | F70–F73 | pequeno |
| `calibracao.rs` | F80–F87 + argmin | pequeno |
| `shaders/*.wgsl` | F90–F97 (bolas e sala procedurais, deformação) | médio |
| `tests/` | todos os itens TESTE + [09_validacao](../01_fisica/09_validacao.md) | médio |

O solver (`corpo`, `aero`, `contato`, `atrito`, `colisao`, `solver`) fica **sem dependência do Bevy**: é Rust puro, testável sem abrir janela. O Bevy só o chama dentro do `FixedUpdate` e desenha o resultado.

## 5. Decisão sobre a versão do Bevy
- **Bevy 0.20** (recomendado): `bevy_egui` e `bevy_rapier3d` já suportam. Avian não, mas não é necessário.
- Antes de começar a Etapa 3, reconferir as versões no crates.io e travá-las no `Cargo.toml` (por exemplo `bevy = "0.20"`).
