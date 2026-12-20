---
name: unity-6-7-urp-benchmark
description: Guia técnico do Unity 6.7 (6000.7 LTS / URP 17.7.0) para o benchmark E11 (TASK-SPIKE-013): APIs reais verificadas na 6000.7.0f1 (Render Graph obrigatório, SSR nativo, SSAO/GTAO, Surface Cache GI, AgX, nova lista de prioridade de upscalers STP/FSR), mapeamento do contrato v4, ponte P/Invoke multi-globo com nucleo_nativo, conversão de eixos glTF/Bevy → Unity, instancing de 420 bolas SDF e fluxo Unity CLI / UI Toolkit.
---

# Habilidade · Unity 6.7 (`6000.7` / `URP 17.7.0`) no Benchmark `E11`

Ative esta habilidade (em conjunto com `paridade-benchmark-engines` e `using-unity`) sempre que criar, editar, calibrar ou depurar o projeto Unity em `benchmark/engines/unity/`.

> **Regra anti-alucinação & Doc-First:** todas as classes e enums abaixo foram verificados diretamente no código do pacote `com.unity.render-pipelines.universal@17.7.0` instalado em `~/Unity/Hub/Editor/6000.7.0f1`. Sempre confirme novas APIs na instalação local ou via `unity-cli`, atualize `benchmark/CAPACIDADES_ENGINES.md`, declare `api_nativa.unity` em `painel.json` para exclusivos e valide com captura A/B (`OFF` vs `ON`) — nunca improvise recursos que o URP não possui (ex.: `RectAreaLight` em tempo real ou `Contact Shadows`).

---

## 1. Ambiente local e pacotes da `6000.7.0f1`

- **Editor:** `~/Unity/Hub/Editor/6000.7.0f1`
- **Módulos instalados na `6000.7.0f1`:** `LinuxStandaloneSupport`, `AndroidPlayer`, `WebGLSupport` (instalado via `unity install-modules --editor-version 6000.7.0f1 -m webgl`).
- **Unity CLI:** `unity` (`~/.local/bin/unity`) — usar `unity command` / `unity build` / `unity status` em vez de editar `.unity`/`.asset` manualmente quando o Editor estiver aberto.
- **Pacotes embutidos relevantes (`6000.7.0f1`):**
  - `com.unity.render-pipelines.universal` `17.7.0`
  - `com.unity.render-pipelines.core` `17.7.0`
  - `com.unity.shadergraph` `17.7.0`
  - `com.unity.inputsystem` `6.7.0`
  - `com.unity.ui` (UI Toolkit) `2.0.0` e `com.unity.ugui` `2.7.0`
- **Pacote adicional recomendado:** `com.unity.cloud.gltfast` (importação/carga fiel de `.glb` canônicos de `assets/sorteio/`).

---

## 2. Mudanças críticas da Unity 6.7 (`URP 17.7.0`) — evitar APIs obsoletas

1. **Render Graph obrigatório:** `RenderGraphSettings.enableRenderCompatibilityMode` é fixo em `false`. Não escrever `ScriptableRenderPass.Execute` legado — qualquer pass customizado deve usar `RecordRenderGraph`.
2. **Built-in Render Pipeline removido na 6.7:** sempre usar template URP 3D (`--template 3d`).
3. **SSR nativo embutido no URP 17.7.0:**
   - Renderer Feature: `ScreenSpaceReflectionRendererFeature`
   - Volume Override: `ScreenSpaceReflectionVolumeSettings` (`reflectionStrength`, `minimumSmoothness`, `smoothnessFadeStart`, `reflectSky`, `marchingMethod` `Linear`/`Hierarchical`, `maxRaySteps`, `objectThickness`, `temporalFiltering`).
4. **SSAO e GTAO por Volume Override:**
   - Renderer Feature: `ScreenSpaceAmbientOcclusion`
   - Volume Override: `ScreenSpaceAmbientOcclusionVolumeOverride` com `ScreenSpaceAmbientOcclusionMode.SSAO` (Alchemy) e `ScreenSpaceAmbientOcclusionMode.GTAO` (Ground Truth AO, com opção de compute shader e filtro temporal).
5. **Surface Cache GI (SCGI) nativo:**
   - `SurfaceCacheGIRendererFeature` + `SurfaceCacheGIVolumeOverride` (GI dinâmica em tempo real; candidata ao grupo exclusivo da engine no painel, como `SDFGI`/`SSIL` na Godot).
6. **Tonemapping `AgX` nativo:**
   - `TonemappingMode`: `None`, `Neutral`, `ACES`, `AgX`.
7. **Upscalers reformulados na `6000.7`:**
   - `UniversalRenderPipelineAsset.upscalingFilter` (`[Obsolete]` desde `6000.3`) e `upscalerName` (`[Obsolete]` na `6000.7`) foram substituídos pela **lista de prioridade de upscalers** (`m_UpscalerPriority` / `UpscalerPriorityEntry` + `upscalerOptions`), cobrindo **STP** (Spatial-Temporal Post-Processing) e **FSR**.
   - `fsrOverrideSharpness` e `fsrSharpness` seguem disponíveis no `UniversalRenderPipelineAsset`.
8. **Volume Framework — armadilhas clássicas:**
   - Usar `UnityEngine.Rendering` (`Volume`, `VolumeProfile`) + `UnityEngine.Rendering.Universal` (`Bloom`, `Tonemapping`, `ColorAdjustments`, `ExposureVolume`, `DepthOfField`, `MotionBlur`, `Vignette`, `ChromaticAberration`).
   - Sempre marcar `param.overrideState = true` ao alterar qualquer `VolumeParameter`.
   - Em runtime, editar `volume.profile` (clona instância) — nunca mutar `volume.sharedProfile` (suja o asset em disco).
   - Garantir `urpAsset.supportsHDR = true`, `camData.renderPostProcessing = true`, e layer do `Volume` incluída em `camData.volumeLayerMask`.

---

## 3. Mapeamento oficial do contrato v4 (`benchmark/contrato/painel.json`) no URP 17.7.0

| Chave | Suporte URP 17.7.0 | API exata |
| --- | :---: | --- |
| `estudio`, `tema`, `tvs_mesa`, `camera_mesa` | Sim | Ativação de hierarquia, materiais de tema, `RenderTexture` 2D/3D |
| `vsync` | Sim (desktop) | `QualitySettings.vSyncCount = ligado ? 1 : 0` |
| `luz_area` | **Não (`false`)** | `LightType.Rectangle` é forçado para `LightMode.Baked` em `UniversalRenderPipelineCore.cs:1712`. Registrar em `indisponiveis` (exceção já aprovada no contrato v4) |
| `sombras` | Sim | `Light.shadows = ligado ? (hard ? LightShadows.Hard : LightShadows.Soft) : LightShadows.None` (apenas luzes ativas com sombra, ex.: `key` no estúdio ou direcional no `Só Chão`) |
| `filtro_sombras` | Sim | `Hard` (`LightShadows.Hard`) + `SoftShadowQuality` (`Low` 4-PCF, `Medium` 5×5 tent padrão, `High`) via `UniversalAdditionalLightData.softShadowQuality` / URP Asset |
| `sombras_contato` | **Não (`false`)** | Ausente no URP 17.7.0 (`ScreenSpaceShadows` é apenas sombra direcional em screen-space). Registrar em `indisponiveis` |
| `feixes_volumetricos` | **Não (`false`)** | Não embutido no URP 17.7.0. Registrar em `indisponiveis` |
| `neon`, `neon_forca`, `cor_led_*`, `rugosidade_piso` | Sim | Materiais PBR URP/Lit compartilhados (`_EmissionColor`, `_Smoothness = 1 - roughness`, `_ClearCoatMask`) |
| `ibl`, `ibl_forca` | Sim | `RenderSettings.skybox` (HDRI `estudio_tv_ibl.hdr` panorâmico) + `RenderSettings.ambientMode` / `reflectionIntensity` |
| `ssr` | Sim | `ScreenSpaceReflectionRendererFeature` + `ScreenSpaceReflectionVolumeSettings` |
| `ssao` | Sim | `ScreenSpaceAmbientOcclusion` + `ScreenSpaceAmbientOcclusionVolumeOverride` |
| `aa` (`aa_melhor = "taa"`) | Sim | `UniversalAdditionalCameraData.antialiasing` (`None`, `FXAA`, `SMAA`, `TAA`) + `urpAsset.msaaSampleCount = 4` para `msaa` (**nunca** ativar MSAA e TAA simultaneamente) |
| `nitidez_cas` | Acoplado ao FSR | `urpAsset.fsrOverrideSharpness` / `fsrSharpness` (desligado quando não em FSR, igual Godot) |
| `tonemapping` | Sim | `Tonemapping.mode` (`None`, `Neutral`, `ACES`, `AgX`) |
| `bloom`, `bloom_forca`, `dof`, `motion_blur`, `vinheta`, `aberracao` | Sim | Volume Overrides URP nativos |
| `deband` | Sim | `UniversalAdditionalCameraData.dithering` |
| `exposicao`, `saturacao`, `contraste`, `brilho` | Sim | `ColorAdjustments` (`postExposure`, `saturation`, `contrast`) / `ExposureVolume` |
| `escala`, `escalonador` | Sim | `urpAsset.renderScale` + prioridade de upscalers 6.7 (`nativo`, `stp`, `fsr`) |

---

## 4. Ponte Rust (`nucleo_nativo`), coordenadas e renderização justa

1. **P/Invoke multi-globo (`[DllImport("nucleo_nativo")]`):**
   - Biblioteca nativa em `Assets/Plugins/Linux/x86_64/libnucleo_nativo.so` (e depois `Android/arm64-v8a/libnucleo_nativo.so` e `WebGL/libnucleo_nativo.a`).
   - C# tem `ulong` (`u64`) nativo — zero perda de precisão em sementes grandes de `--reproduzir`.
   - Usar as funções multi-slot (`nn_iniciar_slot`, `nn_reiniciar_slot`, `nn_encerrar_slot`, `nn_encerrar_todos`, `nn_quadro_em_slot`, `nn_metricas_slot`, `nn_digest_final_slot`) para 1..7 globos paralelos; medir `fisica.custo_s` como `max_k(custo_s_slot)` e salvar a soma em `extra.custo_cpu_soma_s`.
2. **Conversão de sistema de coordenadas (Bevy/glTF Right-Handed Y-Up → Unity Left-Handed Y-Up):**
   - Verificar na importação do `glTFast` qual eixo foi invertido (`glTFast` nega X: `(x, y, z) -> (-x, y, z)` e quaternion `(qx, qy, qz, qw) -> (qx, -qy, -qz, qw)` — **validar visualmente sentido de giro da roda/agitador, posição da calha e números das bolas sem espelhamento**).
   - Aplicar a mesma transformação consistente para posições/rotações das peças móveis, das 60..420 bolas e das câmeras (`geral_3_4`, `globo_frontal`, `globo_catraca`, `geral_frente`, `geral_movel`, `CAM 2`).
3. **Bolas (`60..420`) em 1 único draw call:**
   - 1 malha de esfera (tesselação alinhada ao Bevy `Sphere::uv(40, 24)` ≈ 1.760–1.950 tris), 1 shader URP HLSL customizado (`BolaSDF.shader`, compatível com URP Lit/PBR + Shadows + DepthNormals + `UNITY_INSTANCING_ENABLED` / `StructuredBuffer`), desenhado via `Graphics.RenderMeshInstanced` passando matriz + `float4(r, g, b, numero)` por instância.
4. **Globos (`1..7`) e `CAM 2` sem desperdício:**
   - Usar modelos enxutos de `assets/sorteio/globo_stresa_th.glb` (~101k tris) e `assets/sorteio/estudio_tv.glb` (~22k tris).
   - Compartilhar materiais entre todos os globos (SRP Batcher + GPU Instancing); clonar material apenas em `tv_mesa_tela`.
   - `CAM 2`: `RenderTexture` `320×200` (sem MSAA, sem pós-processamento), `cam2.enabled = false` e chamada manual `cam2.Render()` a 1/2 dos quadros **somente** durante captura (`est in [4,5,6]` + cauda `0,65 s`) ou preview `[V]`.
   - TVs 2D ociosas (`AGUARDANDO` / `BOLA SORTEADA XX`): atualizar textura 2D somente quando o número sorteado mudar (`0 ms` em quadros normais).
5. **Métricas de render no Unity:**
   - Usar `Unity.Profiling.ProfilerRecorder` (`SetPass Calls Count`, `Draw Calls Count`, `Triangles Count`, `Main Thread`, `System Used Memory`, `Total Used Memory`) e `FrameTimingManager` (`gpuFrameTime`, `cpuRenderThreadFrameTime`) — já funciona em Player builds de release sem overhead de profiler completo.
6. **UI em UI Toolkit (`com.unity.ui` `2.0.0`):**
   - Preferir **UI Toolkit** (`PanelRenderer` + UXML/USS + `PanelSettings` com `ScaleWithScreenSize` `1280×720` / `MatchHeight = 1.0`, evitando zoom duplo no Android!).
   - Cachear estilos/classes nos 42 slots dos placares para evitar recálculo de layout USS em quadros parados.
   - Seguir o fluxo de `create-ui` + `unity-cli` para inspecionar console (`unity command console status`) e capturar a tela do jogo antes de entregar.

## Achados validados na execução (Unity 6000.7.0f1 / URP 17.7.0 · Linux Vulkan)

- **Volumetric Fog nativo no URP 17.7.0:** já embarcado em `VolumetricFogRendererFeature` + `FogVolumeComponent` (`VolumetricLighting.compute`, `ApplyVolumetricFog.shader`), atrás do define `VOLUMETRIC_FOG` em `ProjectSettings` (`NamedBuildTarget.Standalone`). Ativa `feixes_volumetricos` no Personalizado sem código customizado.
- **GI com Ray Tracing em tempo real (`SurfaceCacheGIRendererFeature`):** já vem habilitado no Desktop (`SURFACE_CACHE_SUPPORTED`, `INCLUDE_UNIFIED_RAYTRACING_HARDWARE_BACKEND` / `COMPUTE_BACKEND`) usando `UnifiedRayTracing`. Exige `Static Batching = OFF` e `GraphicsSettings.m_DefaultMeshBufferTarget = 1` (`Raw`). Quando `SurfaceCacheGIVolumeOverride.enabled = false` (presets `Mínima`/`Média`/`Alta`), não executa trabalho por quadro.
- **Outros exclusivos nativos do URP 17.7.0 para o Personalizado:** `ScreenSpaceLensFlare`, `FilmGrain`, e SSR de alta qualidade (`temporalFiltering`, `maxRaySteps = 64`, `hitRefinementSteps = 8`). `LightType.Rectangle` (Area Light) segue restrito a `Baked` (`UniversalRenderPipelineCore.cs:1712`) e Hardware Ray Tracing de reflexos segue exclusivo do HDRP.
- **Instancing de shader custom (`E11/BolaSDF`):** exige `m_InstancingStripping = 2` (`KeepAll`) em `GraphicsSettings.asset` e um `Material` template salvo na cena com `enableInstancing = true` para o Player não remover a variante `INSTANCING_ON`.
- **Câmera secundária (`CAM 2`) + UI Toolkit no Vulkan RADV:** manter `Cam2.enabled = false`, desenhar as bolas para `Cam2` com `Graphics.DrawMeshInstanced(..., Cam2)` e chamar `Cam2.Render()` em `WaitForEndOfFrame` (após o UI Toolkit desenhar o quadro atual) evita corrupção intermitente de glifos no atlas dinâmico do UI Toolkit.
- **Centralização de números em bolinhas 2D (UI Toolkit):** usar classe dedicada `.e11-esfera-num` com `margin: 0; padding: 0; width: 100%; height: 100%; -unity-text-align: middle-center` e diâmetro par para o disco interno (anulando o margin/padding padrão do `UnityDefaultRuntimeTheme`).
- **Post-processing no build URP:** sempre salvar um `VolumeProfile` real na cena (`E11VolumeProfile.asset`) contendo todos os `VolumeComponent`s e setar apenas `m_StripUnusedPostProcessingVariantsAndResources = false` e `m_StripUnusedPostProcessingVariants = false` em `UniversalRenderPipelineGlobalSettings.asset` — **nunca** desligar `m_StripUnusedVariants` (senão compila >100 mil variantes).
- **Feixes volumétricos focais sem névoa global no URP 17.7.0:** `VolumetricLighting.compute` soma o ambient probe global em todo voxel; usar densidade baixa (`0.0045`), `anisotropy = 0.82`, `affectsVolumetricFog = false` em `key`/`rim` e `volumetricMultiplier = 16` + cone estreito (`24°`) só em `show_esq`/`show_dir`, além de acender `banho_esq`/`banho_dir`/`neon_globo` com `affectsVolumetricFog = false`.
- **Luminárias do teto acesas (`estudio.glb`):** classificar `holofote_lente_0..9` e `uplight_lente_0..5` (papel `holofote_lente`) + `softbox_luz_0..3` com emissão HDR proporcional a `Holofotes Força`, para aparecerem acesas no truss, refletirem no piso (SSR) e dispararem Bloom/Lens Flare.
- **DoF (Bokeh) e limites da câmera livre:** atualizar `dof.focusDistance` dinamicamente na distância do globo ativo em `SincronizarTransformCamera()`; manter FOV vertical `45°` (`1..4` globos) e travar a câmera dentro do estúdio (`dist ∈ [0,40, 5,65] m`, raio XZ `<= 5,65 m`, `y ∈ [0,08, 3,65] m`) quando `Estúdio: ON`.
- **POST local HTTP (`servir.mjs`):** configurar `PlayerSettings.insecureHttpOption = InsecureHttpOption.AlwaysAllowed` em `E11BuildTool.cs` (sem isso, `UnityWebRequest` lança `InvalidOperationException: Insecure connection not allowed` em `http://...:8093/medida`), e proteger `SendWebRequest()` com `try/catch` caindo sempre no fallback `node benchmark/registro.mjs gravar`.

## Achados validados na execução Web (Unity 6000.7.0f1 / URP 17.7.0 · WebGPU + WebGL2 · TASK-SPIKE-027)

- **Nível de qualidade e Renderer dedicados (`Web_RPAsset` + `Web_Renderer`):** o template URP padrão coloca `WebGL` no nível `Mobile` (`Mobile_Renderer` em modo Forward e sem Renderer Features — desativando silenciosamente SSR e SSAO!). E vincular `PC_Renderer` diretamente quebra `URPPreprocessBuild` porque `SurfaceCacheGIRendererFeature` é bloqueado em WebGL. Solução canônica: manter `Web_RPAsset`/`Web_Renderer` (Forward+, `ScreenSpaceReflectionRendererFeature` e `ScreenSpaceAmbientOcclusion`, **sem** `SurfaceCacheGIRendererFeature` nem `VolumetricFogRendererFeature`) atribuído ao nível de qualidade `Web` para `WebGL`, e trocar `GraphicsSettings.defaultRenderPipeline = webRp` temporariamente em `BuildWeb()` (restaurando `pcRp` no `finally`).
- **`VolumetricFogRendererFeature` na Web:** todos os 4 compute shaders (`GenerateMaxZ.compute:4`, `VolumeVoxelization.compute`, `VolumetricLighting.compute`, `VolumetricLightingFiltering.compute`) e `ScreenSpaceMultipleScattering.shader` trazem `#pragma only_renderers d3d11 playstation xboxone xboxseries vulkan metal switch switch2` (excluindo `webgpu` e `gles3`). Deixá-lo no Renderer Web quebra o pipeline inteiro em runtime com `ArgumentException: Kernel 'ComputeMaxZ' not found`. Não definir `VOLUMETRIC_FOG` em `NamedBuildTarget.WebGL` e registrar `feixes_volumetricos` em `indisponiveis` na Web.
- **Armadilha crítica do `ScreenSpaceAmbientOcclusionVolumeOverride` (Desktop + Web):** as propriedades conveniência `ssao.intensity = ...`, `ssao.mode = ...`, `ssao.radius = ...`, `ssao.afterOpaque = ...`, `ssao.useComputeShader = ...` alteram **apenas** `.value` sem ligar `overrideState = true` (`ScreenSpaceAmbientOcclusionVolumeOverride.cs:240-327`). Sem chamar `ssao.SetAllOverridesTo(true)` após configurá-las, o `VolumeManager` ignora todas! Além disso, ativar `ssao.afterOpaque = true` garante composição direta pós-opacos sem depender da variante `_SCREEN_SPACE_OCCLUSION` em materiais carregados via `glTFast`, e `ssao.useComputeShader = false` na Web usa o caminho de rasterização do GTAO (compatível com WebGPU e WebGL2).
- **SSR nativo na Web:** funciona em **WebGPU** com reflexos reais no piso (`Hierarchical` + `temporalFiltering` em `ssr_alta_qualidade`), e é indisponível em **WebGL2** (`ScreenSpaceReflectionRendererFeatureEditor.cs`). Em WebGL2, forçar `ssr.marchingMethod.Override(MarchingMethod.Linear)` (com `reflectionStrength = 0`) evita spam de warning no console.
- **Shaders custom (`#pragma target 3.0`):** manter `#pragma target 3.0` em `BolaSDF.shader` e `AcrilicoURP.shader` garante compilação limpa tanto em WebGPU quanto no fallback WebGL2 (OpenGL ES 3.0), sem fallback magenta.
- **Ponte física Rust na Web (`.jslib` → Web Workers + `fisica_web.wasm`):** reaproveita exatamente o mesmo `fisica.worker.js` + `fisica_web.wasm` do Babylon (`wasm32-unknown-unknown`, 390 KiB) em 1..7 workers paralelos fora da thread principal, passando sementes `u64` como texto (`BigInt` no JS) e copiando o quadro interpolado via `HEAPF64.set(q, destPtr >>> 3)` sem alocação. Nunca usar `Task.Run()` no WebGL (single-thread): rodar o autoteste de 10 sementes também em Web Worker dedicado.
- **Áudio e `StreamingAssets` na Web:** `UnityWebRequestMultimedia.GetAudioClip(..., AudioType.OGGVORBIS)` não é suportado no Unity WebGL, e o `AudioImporter` em batchmode Linux gerava `Sounds 0.0 kb` sem empacotar `Resources/Audio/*.ogg`. Solução robusta e zero-bloat: decodificar os 4 `.ogg` já presentes em `StreamingAssets/cena/audio/` diretamente via **WebAudio API nativa (`AudioContext.decodeAudioData`)** no `.jslib` (`e11_audio_iniciar` / `e11_audio_configurar` / `e11_audio_tocar_sfx`), com `audioContext.resume()` em listeners DOM (`pointerdown` / `keydown` / `touchstart`). `Application.streamingAssetsPath` na Web já é uma URL HTTP — usar `UnityWebRequest.Get` e nunca `File.ReadAllBytes` ou `new Uri(Path.Combine(...))`.
- **Glifos ASCII na UI Toolkit WebGL e `servir.mjs`:** evitar `−` (U+2212) e `–` (U+2013) na UI padrão WebGL (usar `-` ASCII); servir `.gz`/`.br` com `Content-Encoding`, MIME do arquivo interno (`.wasm.gz` → `application/wasm`) e `Content-Length` no `servir.mjs` para zerar avisos de `UnityCache` e habilitar `WebAssembly.instantiateStreaming`.
- **Fallback testável `?webgl2=1`:** no template `Assets/WebGLTemplates/E11Web/index.html`, mascarar `navigator.gpu = undefined` antes de `createUnityInstance` quando `?webgl2=1` estiver na URL permite testar WebGPU e WebGL2 no mesmo build.

## Achados validados na execução Android (Unity 6000.7.0f1 / URP 17.7.0 · ARM64 Vulkan · Galaxy M35 / Mali-G68 · TASK-SPIKE-026)

- **Corte em meia tela no Android Vulkan em paisagem (`vulkanEnablePreTransform` + `GameActivity`):** no Unity 6 + URP RenderGraph em GPUs Mali, `vulkanEnablePreTransform = true` com `GameActivity` recorta o viewport na largura de retrato (`1080/2340 ≈ 46%`). Solução obrigatória em `E11BuildTool.ConfigurarPlayerSettings()`: `PlayerSettings.vulkanEnablePreTransform = false;` e `PlayerSettings.Android.applicationEntry = AndroidApplicationEntry.Activity;` (também elimina a geração do cache CMake `.utmp/`).
- **Trava oculta de 30 FPS no Android:** o Unity limita `Application.targetFrameRate` a `30` por padrão no Android quando `vSyncCount == 0`. Liberar explicitamente em `Start()` (`Application.targetFrameRate = Mathf.Max(120, Mathf.CeilToInt((float)hz));`) para alcançar a taxa nativa da tela (120 Hz no Galaxy M35).
- **Armadilha crítica do `ScreenSpaceReflectionVolumeSettings.mode` (todas as plataformas, crítico no Android):** o padrão de `mode` é `ReflectionMode.OpaquesOnly`, e `ScreenSpaceReflectionPass.Setup()` **não** pula o pass quando apenas `reflectionStrength = 0`! Sempre chamar `ssr.mode.Override(comSsr ? ReflectionMode.OpaquesOnly : ReflectionMode.Disabled);` (e inicializar `Disabled` no `E11VolumeProfile.asset`). Sem isso, SSR + DepthNormals + MotionVectors + Color/Depth History + Hi-Z compute pyramid rodavam até em `Mínima` e `Média` (derrubando `Mínima` de **73,3 FPS** para `26,5 FPS` e gerando `NaN`/estouro branco na Mali-G68!).
- **Caminho mobile seguro para SSR na `Alta` Android Vulkan (Mali-G68):** no `Mobile_Renderer`, ativar `ssr.afterOpaque = true` (elimina MotionVectors e `BeforeTransparentsColorHistory`), e em `EfeitosURP.cs` para `android` usar `MarchingMethod.Linear`, `Resolution.Half`, `UpscalingMethod.Bilinear`, `RoughReflectionsQuality.Disabled` (evita compute mip pyramids Hi-Z/Gaussian na Mali-G68), `clampReflectedColor = true (4.0)` e `Bloom.clamp = 16`.
- **`Mobile_RPAsset` sem cópias redundantes em `Mínima`/`Média`:** os nomes serializados reais no URP 17.7 são `m_RequireDepthTexture` e `m_RequireOpaqueTexture` (propriedades `supportsCameraDepthTexture` / `supportsCameraOpaqueTexture`). Manter ambos `false` no `Mobile_RPAsset` poupa `CopyDepth`/`CopyColor` em `Mínima` e `Média` (SSR/SSAO pedem `DepthNormals` sob demanda só na `Alta`); manter `m_SoftShadowsSupported = true`, `m_RenderScale = 1`, `m_ScalingMode = 0`, `m_UseFastSRGBLinearConversion = false`, 4 cascatas / shadowmap 2048.
- **HTTP LAN (`AndroidManifest.xml` API 28+):** `PlayerSettings.insecureHttpOption = AlwaysAllowed` sozinho não injeta `android:usesCleartextTraffic="true"` no Gradle do Unity 6.7; usar `IPostGenerateGradleAndroidProject` (`E11AndroidCleartextPostProcessor`) para injetar o atributo no `AndroidManifest.xml` (conferir via `aapt2 dump xmltree`).
- **Esquema `ausentes` para 7 globos no Android (`r > 1,0`):** em SoCs big.LITTLE (ex.: Exynos 1380 4×A78 + 4×A55), 5..7 globos paralelos saturam os núcleos pequenos (`r ≈ 1,49`, com saltos de bloco de `0,25 s` do `nucleo_nativo`), deixando `digest = null` ao fim dos 70 s; sempre registrar `ausentes[$"fisica.globos.{k}.digest"]` em `MedidaBenchmark.cs` para o `registro.mjs` aceitar a rodada.
- **Telemetria térmica nativa Android:** ler `PowerManager.getCurrentThermalStatus()` (`nenhum`/`leve`/`moderado`/`severo`/`critico`/`emergencia`) e temperatura da bateria (`Intent.ACTION_BATTERY_CHANGED` extra `"temperature" / 10.0`) via `AndroidJavaObject` no início e fim dos 70 s.
- **Cross-compilação ARM64 de `libnucleo_nativo.so`:** usar o NDK embutido em `~/Unity/Hub/Editor/6000.7.0f1/Editor/Data/PlaybackEngines/AndroidPlayer/NDK` (`aarch64-linux-android26-clang`) via `node benchmark/engines/unity/preparar.mjs --android`, empacotando em `Assets/Plugins/Android/arm64-v8a/libnucleo_nativo.so`.
