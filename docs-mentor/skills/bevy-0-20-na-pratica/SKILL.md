---
name: bevy-0-20-na-pratica
description: Armadilhas reais da API e do ambiente do Bevy 0.20 (render, luzes, câmeras, UI, input, áudio, assets, diagnósticos, web, tempo fixo, build) vividas neste projeto, com a correção de cada uma. Use ao escrever ou depurar código Bevy 0.20 do produto, antes de supor como uma API funciona.
---

# Habilidade · Bevy 0.20 na prática

Armadilhas que custaram tempo neste repositório com o Bevy 0.20.0 estável. As decisões de arquitetura estão em
`docs-mentor/padroes-de-stack/bevy.md`; física, shaders e mecânica articulada têm skills próprias
(`bevy-ball-physics`, `bevy-procedural-shaders`, `bevy-articulated-mechanics`). Aqui só o "como a API se comporta
de verdade". Confira no código-fonte do crate (`~/.cargo/registry/src/*/bevy_*-0.20.*`) antes de supor.

Formato: **Armadilha** → **Faça**. Entre parênteses, a tarefa de origem.

## 1. Toolchain e build

- O manifesto do 0.20.0 exige Rust 1.97.1; testar num toolchain mais novo não substitui o MSRV. (TASK-CHORE-002)
- `cargo test` compila o binário e pega chamada de API inexistente (E0599) que um teste de lib não pegaria.
  (TASK-CHORE-002)
- Dependências com `opt-level = 3` e `debug = "line-tables-only"` no perfil dev; com depuração completa o link passa
  de 6,7 GB. (TASK-CHORE-005)
- O `cargo` pode não estar no `PATH` de shells não interativos; use o caminho completo (`~/.cargo/bin/cargo`).
  (TASK-SPIKE-001, TASK-RF-002)
- Binário rodado fora do `cargo run` não acha `assets/`: `BEVY_ASSET_ROOT=$PWD`. (TASK-RF-060)

## 2. Tempo e simulação

- `Time::<Fixed>::from_hz(240)` guarda o período arredondado ao nanossegundo; numa simulação que precisa bater com o
  núcleo, o passo vem da configuração da simulação. (TASK-BG-010)
- O passo fixo continua contando com a simulação pausada; separe atualizações fixas de subpassos executados na
  telemetria. (TASK-CHORE-004)
- Câmera lenta = menos passos por quadro, não passos menores. (TASK-BG-005)
- Isolar o carregamento de sessão salva nos testes (`#[cfg(not(test))]`) para testes paralelos não lerem o estado
  do usuário. (TASK-RF-021)

## 3. Luzes, materiais e pós

- `SpotLight`/`PointLight` usam `shadow_maps_enabled`, não `shadows_enabled`. (TASK-RF-033)
- `RectLight` exige a feature `area_light_luts` no `Cargo.toml` (senão aviso em execução e sem LTC). (TASK-RF-036)
- `FogVolume::light_intensity` é auto-emissão da neblina (deixe 0); `light_tint`/`light_intensity` multiplicam o
  in-scattering das `VolumetricLight` (0 apaga os feixes e o custo continua). (TASK-RF-036, TASK-RF-041)
- `Exposure::BLENDER` dá ganho ~0,001: intensidades na casa dos milhares (IBL ~420, key ~5.200). (TASK-RF-032)
- Padrão adotado: ACES fitted, SMAA + CAS sem TAA/SSR (TAA+SSR borra bola girando e custa ~20 FPS). (TASK-RF-038,
  TASK-RF-041)
- Shaders de material são WESL (`import`, `@if`, `constants::MATERIAL_BIND_GROUP`). (TASK-SPIKE-006)

## 4. Malhas, glTF e assets

- `Sphere` UV tem os polos em ±Z; faces laterais do `Cuboid` mapeiam a textura em pé. (TASK-RF-022, TASK-RF-032)
- Malhas do glTF exportado do Blender têm o nome semântico no nó pai (`ChildOf`): ao reestilizar, procure no pai.
  (TASK-RF-036)
- Não lê `EXT_meshopt_compression`, `KHR_mesh_quantization` nem `KHR_texture_basisu`. (TASK-SPIKE-005)
- Luzes/cores do spawn não são as efetivas se o painel gráfico recolore no primeiro quadro. (TASK-SPIKE-005)

## 5. Câmeras

- `RenderTarget::Image` é componente próprio na `Camera3d`; `IsDefaultUiCamera` na principal mantém a UI fora da PiP.
  (TASK-RF-034)
- No Deferred, toda câmera com render target precisa de `DepthPrepass` + `DeferredPrepass`; itere sobre todas, não
  `single()`. (TASK-RF-039)
- Câmera secundária com `is_active` sob demanda, 480×300, `Msaa::Off`. (TASK-RF-034)

## 6. UI, input e áudio

- Atalhos de símbolo por `ButtonInput<Key>` (caractere do layout), não `KeyCode` (posição americana): ABNT2.
  (TASK-BG-001)
- `InputFocus::set` pede `FocusCause` (`FocusCause::Navigated`). (TASK-RF-046)
- A fonte padrão não tem acentos: carregue Noto Sans; ela não tem U+2500 (desenho de caixa). (TASK-RF-022, TASK-RF-038)
- `Display::None` em vez de `Visibility::Hidden` para não deixar espaço no flexbox. (TASK-RF-039)
- Mutação incondicional de `Node`, `Visibility`, `Camera.is_active` ou `ResMut` dispara relayout Taffy e `Changed<T>`
  a cada quadro: compare antes de escrever. (TASK-RF-042)
- `DefaultPlugins` já traz `bevy_audio` com vorbis (`.ogg`). (TASK-RF-035)

## 7. Diagnóstico e captura

- `RenderDiagnosticsPlugin` grava uma medida por câmera no mesmo lote: some o histórico do lote. (TASK-SPIKE-022)
- `PresentMode::AutoVsync` (Fifo) sob Wayland com monitores de taxas mistas quantiza quadros (95,9 FPS falsos); meça
  com `AutoNoVsync`. (TASK-RF-042)
- `Screenshot::primary_window()` + `save_to_disk` funciona para captura temporária, mas rouba o foco da janela do
  usuário. (TASK-RF-022)
- Modo de estresse gráfico que precisa de janela e GPU nenhum gate roda: ele quebrou na main sem ninguém ver.
  Rode-o à mão quando mexer no render. (TASK-SPIKE-020)

## 8. Web

- Backend web escolhido na compilação: dois `.wasm` (WebGPU e WebGL2) e a página escolhe. (TASK-SPIKE-006)
- `scale_factor_override` não reduz o canvas na web. (TASK-SPIKE-006)
- No celular intermediário o Bevy web ficou abaixo de 10 FPS mesmo no perfil mínimo (custo fixo por quadro); por isso
  a web do produto é Babylon.js (ADR-010). (TASK-SPIKE-009)
