# Matriz Auditada de Capacidades Gráficas por Engine (`E11`)

> **Regra de ouro (Protocolo Doc-First & Anti-Equivalência Forçada):**
> 1. **Antes de codar ou editar `benchmark/contrato/painel.json` para qualquer engine**, audite a documentação oficial da versão instalada **e** inspecione as classes/shaders reais no disco para preencher a seção desta engine aqui.
> 2. **Presets comuns (`Mínima`, `Média`, `Alta`)** só ativam o que todas as engines compartilham de forma justa (regra travada por `benchmark/registro.test.mjs`).
> 3. **Modo `Personalizado`** expõe **100% dos recursos gráficos nativos reais** daquela engine (sem esconder nada) e **0% de gambiarras** (proibido improvisar/simular com cones geométricos, sprites procedurais, ou reaproveitar um rótulo de outra engine quando o mecanismo nativo não é o mesmo).
> 4. **Dupla prova obrigatória para todo item exclusivo:** (a) classe/API oficial declarada em `painel.json -> api_nativa.<engine>` (travado por `registro.test.mjs`) e (b) verificação visual **A/B (`OFF` vs `ON`)** na mesma câmera provando efeito real e qualidade limpa.

---

## 1. Visão comparativa dos recursos exclusivos (`grupo: "exclusivo"` em `painel.json`)

| Chave (`painel.json`) | Bevy `0.20` (auditado na `0.18`) | Godot `4.8` | Babylon `9.39` | Unity `6.7` (`URP 17.7`) | Unreal `5.9` |
|---|---|---|---|---|---|
| `sdfgi` | — | **Sim** (Forward+: `Environment.sdfgi_enabled`) | — | — | — (o equivalente é o Lumen GI, chave própria) |
| `ssil` | — | **Sim** (Forward+: `Environment.ssil_enabled`) | — | — | — |
| `escalonador` | — | **Sim** (`FSR2` Forward+ apenas; fora no Mobile/WebGL2) | — *(existe `FSR1RenderingPipeline`, não ligado)* | **Sim** (`UpscalingFilterSelection.STP` / `FSR`) | **Sim** (`TSR`: `r.AntiAliasingMethod 4`, 67% ou 50% do `r.ScreenPercentage`) |
| `brilho` | — | **Sim** (`Environment.adjustment_brightness`) | — | — | — (o Unreal tem Ganho e Gama, chaves próprias) |
| `gi_surface_cache` | — | — | — | **Sim** (`SurfaceCacheGIRendererFeature`) | — (o mecanismo é outro: Lumen GI, chave própria) |
| `ssr_alta_qualidade` | — | — | **Não** (proibido: sem filtro temporal) | **Sim** (`ScreenSpaceReflections` temporal + high steps) | **Sim** (`ScreenSpaceReflectionQuality` 100 + `r.SSR.Temporal`) |
| `lens_flare` | — | — | **Não** (proibido: sem `ScreenSpaceLensFlare` pós-proc.) | **Sim** (`ScreenSpaceLensFlare` VolumeComponent) | **Sim** (`LensFlareIntensity`; sai do bloom) |
| `film_grain` | — | — | **Sim** (`DefaultRenderingPipeline.grainEnabled` / `FrameGraphGrainTask`) | **Sim** (`FilmGrain` VolumeComponent) | **Sim** (`FilmGrainIntensity`) |
| `sombras_virtuais`, `ssgi`, `lumen_gi`, `lumen_reflexos`, `bloom_convolucao`, `exposicao_local`, `exposicao_auto`, `nitidez`, `ganho`, `gama`, `temperatura`, `limite_fps` | — | — | — | — | **Sim** (só do Unreal; ver 2.5) |

---

## 2. Auditoria por engine (verificada na versão instalada no disco)

### 2.1 Bevy `0.20`, auditado na `0.18` (Referência · Rust / `wgpu`)
- **Fonte verificada:** `src/sorteio/graficos_ui.rs`, `src/sorteio/mod.rs`, `Cargo.toml`.
- **Presets comuns (`Mínima`/`Média`/`Alta`):** 100% implementados (`estudio`, `vsync`, `tema`, `tvs_mesa`, `camera_mesa`, `luz_area` via `RectLight`, `sombras`, `filtro_sombras`, `neon`, `ibl`, `rugosidade_piso`, `ssr`, `ssao`, `aa` com `TAA` na Alta, `tonemapping` ACES, `deband`, `escala`).
- **Disponíveis no `Personalizado` (além dos presets):** `feixes_volumetricos` (`VolumetricFog` + `VolumetricLight`), `sombras_contato`, `nitidez_cas` (`ContrastAdaptiveSharpening`), `bloom` (`Bloom`), `dof` (`DepthOfField`), `motion_blur` (`MotionBlur`), `vinheta`, `aberracao` (`ChromaticAberration`), `tonemapping` extras (`TonyMcMapface`, `BlenderFilmic`, `AgX`, `Reinhard`), `aa` extras (`SMAA`, `MSAA 4×`, `FXAA`).
- **Ausentes nativamente (proibido simular):** `sdfgi`, `ssil`, `gi_surface_cache`, `ssr_alta_qualidade`, `lens_flare`, `film_grain`, `escalonador`, `brilho`.

### 2.2 Godot `4.8.stable` (`forward_plus` Desktop · `mobile` Android · `gl_compatibility` WebGL2)
- **Fonte verificada:** binário `Godot Engine v4.8.stable.official.6b1d9928d`, `godot --doctool`, `benchmark/engines/godot/projeto/efeitos.gd` e prova A/B em `gl_compatibility`.
- **Presets comuns (`Mínima`/`Média`/`Alta`):**
  - **Desktop (`forward_plus`):** 100% dos presets (`TAA` na Alta).
  - **Mobile / Android (`mobile`):** suporta `dof`, `sombras_contato`, `bloom`, `deband`, `aa` (`Off`/`MSAA`/`FXAA`/`SMAA`); sem `ssr`, `ssao`, `feixes_volumetricos`, `sdfgi`, `ssil`, `aa:taa`, `escalonador` (FSR é exclusivo de Forward+ no 4.8).
  - **Web (`gl_compatibility` / WebGL2):** **suporta nativamente `ssao` e `sombras_contato` no Godot `4.8`** (confirmados em prova A/B), além de `bloom`, `deband`, `tonemapping` (todos os 5), `luz_area` (sem sombras na área), `sombras`, `ibl`, `brilho`/`saturacao`/`contraste`/`exposicao`, `aa` (`Off`/`MSAA 4×`). **Não suporta** (avisos reais do motor): `feixes_volumetricos`, `ssr`, `sdfgi`, `ssil`, `dof`, `aa:taa`, `aa:fxaa`, `aa:smaa`, `escalonador` (`FSR`).
- **Exclusivos reais no `Personalizado`:**
  - `sdfgi` → `Environment.sdfgi_enabled` (Forward+ apenas).
  - `ssil` → `Environment.ssil_enabled` (Forward+ apenas).
  - `escalonador` → `Viewport.SCALING_3D_MODE_FSR2` (Forward+ apenas no Godot 4.8).
  - `brilho` → `Environment.adjustment_brightness` (todos os renderizadores).
- **Outros recursos comuns disponíveis no `Personalizado`:** `feixes_volumetricos` (`Environment.volumetric_fog_enabled` no Forward+), `sombras_contato` (todos no 4.8), `bloom` (`Environment.glow_enabled`), `dof` (`CameraAttributesPractical` em Forward+ e Mobile), `tonemapping` (`Linear`, `ACES`, `AgX`, `Reinhard`, `Filmic`).
- **Ausentes nativamente no Godot `4.8` (proibido simular):** `nitidez_cas` (acoplado ao `fsr_sharpness`, não isolado), `motion_blur`, `vinheta`, `aberracao`, `film_grain`, `lens_flare`, `ssr_alta_qualidade`, `gi_surface_cache`.

### 2.3 Unity `6.7` (`6000.7.0f1` · `URP 17.7.0` · Desktop Vulkan · Android ARM64 Vulkan/GLES3 · Web `WebGPU` + fallback `WebGL2`)
- **Fonte verificada:** `benchmark/engines/unity/projeto/Assets/Scripts/Runtime/EfeitosURP.cs`, `E11BuildTool.cs`, `web/FisicaWebWorker.jslib` e pacotes reais `com.unity.render-pipelines.universal@17.7.0` no disco + prova empírica real em Linux Vulkan, Samsung Galaxy M35 (`SM-M356B` · Mali-G68 Vulkan) e Chrome (WebGPU e WebGL2).
- **Presets comuns (`Mínima`/`Média`/`Alta`):**
  - **Desktop (`urp_forward_plus` Vulkan):** todos implementados, com 1 exceção formal registrada no `painel.json`: `luz_area` (`RectAreaLight` em tempo real não existe no URP; gravado em `indisponiveis`).
  - **Android (`urp_vulkan` com `Mobile_Renderer` Forward+ + fallback `urp_gles3`):** todos os presets comuns (exceto `luz_area`, `vsync` e `feixes_volumetricos`), incluindo **SSR nativo mobile (`afterOpaque = true`, `MarchingMethod.Linear`, `UpscalingMethod.Bilinear`, `RoughReflectionsQuality.Disabled`, `clampReflectedColor = true`)**, **SSAO/GTAO rasterizado (`afterOpaque = true`, `useComputeShader = false`)**, sombras suaves 4 cascatas/2048, `ibl`, `neon`, `aa` (`TAA`/`MSAA`/`SMAA`/`FXAA`/`Off`), `tonemapping` (`ACES`/`AgX`/`None`), `deband`, `escala`, telemetria térmica nativa (`PowerManager.getCurrentThermalStatus` + temperatura de bateria). Em `urp_gles3` (fallback), `ssr` e `ssr_alta_qualidade` ficam em `indisponiveis`.
  - **Web (`webgpu` com `Web_Renderer` Forward+):** todos os presets comuns (exceto `luz_area` e `vsync`), incluindo **SSR real no piso**, **SSAO/GTAO (`afterOpaque = true`)**, `sombras`, `ibl`, `neon`, `aa` (`TAA`/`MSAA`/`SMAA`/`FXAA`/`Off`), `tonemapping` (`ACES`/`AgX`/`None`), `deband`, `escala`.
  - **Web fallback (`webgl2` / OpenGL ES 3.0):** suporta `ssao` (GTAO rasterização `afterOpaque`), `sombras`, `ibl`, `neon`, `bloom`, `dof`, `motion_blur`, `vinheta`, `aberracao`, `lens_flare`, `film_grain`, `aa`, `tonemapping`, `deband`; **não suporta** `ssr` nem `ssr_alta_qualidade` (`ScreenSpaceReflectionRendererFeatureEditor.cs` exige WebGPU).
- **Exclusivos reais no `Personalizado`:**
  - `gi_surface_cache` → `SurfaceCacheGIRendererFeature` (UnifiedRayTracing hardware/compute, novo no Unity 6.7; **Desktop apenas** — indisponível em Android e WebGL).
  - `ssr_alta_qualidade` → `ScreenSpaceReflections` URP 17.7 com mais passos de ray-march (`temporalFiltering` no Desktop + WebGPU; no Android Vulkan aumenta passos lineares sem filtro temporal; indisponível em WebGL2/GLES3).
  - `lens_flare` → `ScreenSpaceLensFlare` (`VolumeComponent` nativo em pós-processamento HDR; Desktop + Android + WebGPU + WebGL2).
  - `film_grain` → `FilmGrain` (`VolumeComponent` nativo; Desktop + Android + WebGPU + WebGL2).
  - `escalonador` → `UpscalingFilterSelection.STP` (Spatial-Temporal Post-Processing — compute shaders suportam Desktop Vulkan, Android Vulkan e `webgpu` em `StpSetup.compute`, fallback `Linear` em WebGL2/GLES3) / `FSR`.
- **Outros recursos comuns disponíveis no `Personalizado`:** `feixes_volumetricos` (`VolumetricFogRendererFeature` + `FogVolumeComponent` **apenas Desktop** — na Web, `GenerateMaxZ.compute:4` exclui `webgpu` e `gles3` via `#pragma only_renderers`; no Android fica desativado sem `VOLUMETRIC_FOG`, gravado em `indisponiveis`), `bloom`, `dof`, `motion_blur`, `vinheta`, `aberracao`, `aa` (`Off`, `MSAA`, `FXAA`, `SMAA`, `TAA`), `tonemapping` (`None`, `ACES`, `AgX`).
- **Ausentes nativamente no Unity 6.7 URP (proibido simular):** `luz_area` / `area_forca` em tempo real (baked-only no URP), `sombras_contato` (HDRP apenas), `nitidez_cas` isolado, `sdfgi`, `ssil`, `brilho`, `tonemapping:reinhard`, `tonemapping:filmic`.

### 2.4 Babylon.js `9.39.0` (`WebGPUEngine` + fallback `WebGL2`)
- **Fonte verificada:** `benchmark/engines/babylon/src/{efeitos.js,principal.js,volumetria_fg.js}` e `@babylonjs/core@9.39.0` no disco + `doc.babylonjs.com`.
- **Presets comuns (`Mínima`/`Média`/`Alta`):** 100% dos presets web (`TAA` em WebGPU, `MSAA 4×` em WebGL2; `RectAreaLight` via `areaLightsLTC.bin`, `SSRRenderingPipeline`, `SSAO2RenderingPipeline`, `ShadowGenerator`, `HDRCubeTexture` + `RawCubeTexture` 1×1 plano com `IBL: OFF`).
- **Exclusivos reais no `Personalizado`:**
  - `film_grain` → `DefaultRenderingPipeline.grainEnabled` / `FrameGraphGrainTask`.
- **Outros recursos comuns disponíveis no `Personalizado`:**
  - `feixes_volumetricos` → **Volumetric Lighting oficial do Babylon 9.0** (`FrameGraph` + `FrameGraphShadowGeneratorTask` + `FrameGraphLightingVolumeTask` com Compute Shaders WGSL + `FrameGraphVolumetricLightingTask`).
  - `bloom` (`DefaultRenderingPipeline.bloomEnabled` / `FrameGraphBloomTask`), `dof` (`DepthOfFieldEffect` com foco dinâmico), `motion_blur` (`MotionBlurPostProcess` em modo `SCREEN_BASED`), `vinheta`, `aberracao`, `nitidez_cas` (`DefaultRenderingPipeline.sharpenEnabled` / `FrameGraphSharpenTask`), `deband`, `tonemapping` (`Linear`, `ACES`, `Standard Filmic`).
- **Recursos nativos extras documentados (disponíveis no pacote `9.39.0`, fora do painel atual salvo pedido do mantenedor):**
  - `MirrorTexture` (reflexo planar real no piso), `ReflectionProbe` (cubemap dinâmico), `GlowLayer`, `FSR1RenderingPipeline`. Só devem entrar no `painel.json` com **chave própria** e prova A/B (`OFF` vs `ON`), jamais disfarçados sob chaves de outra engine.
- **Ausentes nativamente no Babylon 9.39 (proibido simular ou reaproveitar chave de outra engine):**
  - **`ssr_alta_qualidade` (SSR Temporal):** `SSRRenderingPipeline` não possui filtro temporal; `enableSmoothReflections` não tem efeito com `step = 1`.
  - **`lens_flare` (`ScreenSpaceLensFlare`):** `DefaultRenderingPipeline` não tem lens flare em pós-processamento HDR; `LensFlareSystem` é um sistema 2D de sprites/billboards dependentes de texturas artísticas e **não deve ser forçado** com anéis procedurais no botão de Lens Flare em tela.
  - `vsync` (controlado pelo navegador), `sombras_contato`, `sdfgi`, `ssil`, `gi_surface_cache`, `aa:smaa`, `aa:taa` em WebGL2, `tonemapping:agx`, `tonemapping:reinhard`.

### 2.5 Unreal Engine `5.9` (Desktop Linux · Vulkan SM6 · renderizador diferido · Shipping)
- **Fonte verificada (TASK-SPIKE-028, 18 a 20/12/2026):** o código da 5.9 instalada (`FPostProcessSettings` em `Engine/Classes/Engine/Scene.h`, enums de `EngineTypes.h`, definição de cada cvar no `Renderer`/`RenderCore`) e `benchmark/engines/unreal/projeto/Source/E11Unreal/`. Classe, cvar e arquivo de cada chave na skill `docs-mentor/skills/unreal-5-9-benchmark/SKILL.md`; prova A/B de cada chave na narrativa da TASK-SPIKE-028.
- **Presets comuns (`Mínima`/`Média`/`Alta`):** todos implementados. Duas diferenças escritas no `painel.json`:
  - `deband`: sem chave (`tem.unreal = false`). O tonemapper pontilha sempre (padrão da engine; `r.Tonemapper.GrainQuantization` não existe na 5.9). A Média e a Alta levam a exceção nomeada; na Mínima o Unreal roda com o pontilhado e as outras sem.
  - `aa`: o "melhor" da Alta é o TAA (`AAM_TemporalAA`); o TSR fica no `escalonador`. MSAA só existe no renderizador forward, e o projeto é diferido; SMAA não existe.
- **Opções próprias:** `tonemapping` só ACES (`StandardACES` com `r.HDR.Aces.Version=1`, ACES 1.3) e Filmic; não há "sem tonemapping". `filtro_sombras`: Suave, Médio e Duro = 8, 4 e 0 raios do SMRT nas sombras virtuais e `r.ShadowQuality` 5, 3 e 1 nos mapas de sombra.
- **Exclusivos do contrato no `Personalizado`:** `ssr_alta_qualidade`, `lens_flare` (multiplicado pelo `BloomIntensity`: só aparece com o bloom ligado), `film_grain`, `escalonador` (TSR).
- **Chaves só do Unreal** (grupo Exclusivo, desligadas nos presets): `sombras_virtuais` (`r.Shadow.Virtual.Enable`), `ssgi` (*Deprecated* na 5.9, mas funciona), `lumen_gi` e `lumen_reflexos` (por software; os reflexos só existem com o GI ligado, `ShouldRenderLumenReflections`), `bloom_convolucao` (`BM_FFT`), `exposicao_local`, `exposicao_auto` (histograma), `nitidez` (`Sharpen`, máscara de borda, não CAS), `ganho`, `gama`, `temperatura` e `limite_fps` (`t.MaxFPS`).
- **Grupo Qualidade (escalabilidade):** os nove `sg.*` do menu de vídeo do Unreal, de Baixo a Cinemático, Épico nos presets. Aplicados antes das outras chaves, porque reescrevem cvars que elas ajustam.
- **Sempre ligado no projeto:** `r.GenerateMeshDistanceFields` (campos de distância do Lumen por software; decisão do mantenedor de 19/12/2026, custo dentro dos três presets) e o cache de PSO empacotado.
- **Ausentes na 5.9 (proibido simular):** `nitidez_cas`, `sdfgi`, `ssil`, `gi_surface_cache`, `brilho`, `aa:smaa`, `aa:msaa` no diferido, `tonemapping:agx`, `tonemapping:reinhard`, `tonemapping:nenhum`. Fora do painel: MegaLights (experimental, exige ray tracing por hardware).
