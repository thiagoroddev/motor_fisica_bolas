---
name: babylon-9-webgpu-benchmark
description: Guia técnico do Babylon.js 9.39 (WebGPU e WebGL2) para o benchmark E11: documentação oficial de luzes, reflexos, materiais PBR metálicos, Frame Graph v1.0, Volumetric Lighting (WebGPU Compute Shaders), PrePassRenderer/GeometryBufferRenderer e catálogo completo de bugs reais do @babylonjs/core@9.39.0 (tela preta em SSR/MotionBlur WebGPU e ao ligar SSR com o jogo rodando, sumiço de InstancedMesh em WebGL2, metal preto, winding right-handed) com soluções validadas e checklist mínimo sem bug.
---

# Habilidade · Babylon.js 9 (`9.39.0` · WebGPU / WebGL2) no Benchmark `E11`

Ative esta habilidade (em conjunto com `paridade-benchmark-engines`) sempre que criar, corrigir, otimizar ou depurar o projeto Babylon.js em `benchmark/engines/babylon/`.

> **Regra anti-alucinação:** todas as classes, assinaturas, shaders WGSL/GLSL e bugs abaixo foram verificados diretamente na documentação oficial (`doc.babylonjs.com`) **e** no código-fonte real de `@babylonjs/core@9.39.0` instalado em `.mentor-saidas/spikes/e2-plataforma-web/codigo/babylon/node_modules/@babylonjs/core`. Sempre valide alterações nos **dois** backends (`WebGPU` real e `?webgl2`) antes de entregar.

---

## 1. Arquitetura do ambiente local (`9.39.0`, esbuild ESM, Right-Handed)

- **Pacote instalado:** `@babylonjs/core@9.39.0` + `@babylonjs/loaders@9.39.0`.
- **Empacotador:** `node benchmark/engines/babylon/preparar.mjs` (esbuild ESM com `splitting: true` e tree-shaking agressivo — módulos `.pure.js` **não** registram side-effects automaticamente; sempre importar os side-effects exigidos!).
- **Sistema de coordenadas:** `cena.useRightHandedSystem = true` (mesmo referencial do glTF/Bevy/Godot, sem conversão de posições ou quaternions — porém exige atenção especial em `HDRCubeTexture.rotationY` e no winding de `LightingVolume`).
- **Backends:** `WebGPUEngine` como primário (`navigator.gpu`), com fallback automático para `Engine` (`WebGL2`) ou forçado via `?webgl2`.
- **Assets 100% offline (zero CDN):** `Tools.CDNBaseUrl = new URL('vendor', location.href).href`, servindo localmente `vendor/meshopt_decoder.js` e `vendor/areaLights/areaLightsLTC.bin`.

---

## 2. Iluminação e Luzes (`doc.babylonjs.com/features/featuresDeepDive/lights/`)

### 2.1 Tipos de luz e unidades físicas em `PBRMaterial`
- **`SpotLight` / `PointLight`:** definir `l.intensityMode = Light.INTENSITYMODE_LUMINOUSINTENSITY` (candelas = `lumens / 4π`, multiplicado por `fator_linear` da exposição). `SpotLight` no Babylon tem raio infinitesimal (`light_size = 0`): para metais polidos não perderem volume visual, o IBL pré-filtrado e as luzes de área são essenciais.
- **`DirectionalLight` (`Estúdio: OFF` / `Mínima`):** com `PBRMaterial` e `Light.INTENSITYMODE_ILLUMINANCE`, o shader PBR divide a iluminância por `π`. Compensar (`lux * fator * ~2.2`) para casar a claridade de `Mínima` com Bevy e Godot.
- **`HemisphericLight` — EVITAR ativa junto com `clearCoat`:**
  - Com `HemisphericLight` ativa no `Mínima` (`Estúdio: OFF`), o `clearCoat` PBR do acrílico e materiais lisos fica branco chapado/lavado e consome 1 slot de `maxSimultaneousLights`.
  - **Padrão correto:** manter `HemisphericLight` desabilitada e usar `cena.ambientColor` + `mat.ambientColor = Color3.White()` (espelho do `GlobalAmbientLight` do Bevy) combinado com o cubemap plano 1×1 quando `IBL = OFF` (ver §3.3).
- **`RectAreaLight` (softboxes e telão):**
  - Exige `vendor/areaLights/areaLightsLTC.bin` local.
  - **Bug conhecido no Babylon 9.39 (`computeAreaSpecularLighting`):** `vLightSpecular` entra em `(1.0 - specularColor)`, gerando canais negativos (tom avermelhado no pódio/piso) e estouro quadrático quando `intensity * specular > 1`.
  - **Solução obrigatória:** limitar o especular da área: `const ganhoSpec = inten > 0.90 ? 0.90 / inten : 1.0; l.specular = cor.scale(ganhoSpec);`.
- **`ClusteredLightContainer` (novo no Babylon 9.0):** disponível para cenas com dezenas/centenas de luzes pontuais/spot; na cena do sorteio (`≤ 9` luzes) não é necessário, mantendo `maxSimultaneousLights = 5` nos presets e `9` quando `feixes_volumetricos = true` (ativando `show_esq`/`show_dir`/`banho_esq`/`banho_dir`/`neon_globo`).
- **Sombras (`ShadowGenerator`):**
  - **Nunca** criar `ShadowGenerator` para luzes permanentemente apagadas nos presets.
  - Quando `sombras = false`, pausar `sg.getShadowMap().refreshRate = 0` (além de `light.shadowEnabled = false`) para eliminar o render pass da sombra.
  - Filtros suportados: `duro` (nenhum), `poisson` (`usePoissonSampling = true`), `pcf_baixo` / `pcf_medio` / `pcf_alto` (`usePercentageCloserFiltering = true` + `QUALITY_LOW/MEDIUM/HIGH`).
- **Luminárias do teto e softboxes emissivas (`estudio.glb`):**
  - Classificar `holofote_lente_0..9` (papel `holofote_lente`), `uplight_lente_0..5` (clonar material em `uplight_lente_primario`/`secundario` para não afetar outros LEDs) e `softbox_luz_0..3` com emissão HDR proporcional a `holofotes_forca` / `area_forca`. Quando `holofotes_forca <= 0.01`, apagar a emissão das lentes (`Color3.Black()`).

---

## 3. Reflexos, IBL e Materiais Refletivos (`doc.babylonjs.com/features/featuresDeepDive/materials/using/reflectionTexture/`)

### 3.1 Por que metais PBR (`metallic >= 0.88`) ficam pretos se o IBL falhar
Em `PBRMaterial`, a componente difusa é `albedo * (1 - metallic)`. No `globo_stresa_th.glb`, `aco` (`estrutura_aro_boca_globo`) tem `metallic = 0.98, roughness = 0.11` e `aluminio` tem `metallic = 0.90, roughness = 0.24`. Logo, **90% a 98% da aparência visível vem da reflexão do ambiente (`environmentTexture` / `reflectionTexture`)** — `scene.ambientColor` quase não afeta metal!

### 3.2 Prefiltragem obrigatória (`HDRCubeTexture` vs `.env`)
- A documentação oficial recomenda `.env` pré-compilado (`CubeTexture.CreateFromPrefilteredData`) ou `HDRCubeTexture(..., prefilterOnLoad = true)`. Sem mipmaps GGX pré-filtrados, `roughness` não funciona corretamente e reflexos em metais ficam errados.
- **Armadilha #1 (`prefilterOnLoad = true` é assíncrono em `envCubeTexture.pure.js` + `hdrFiltering.js`):**
  - `HDRFiltering.prefilter(texture)` troca `texture._texture` e marca `texture._prefiltered = true` **depois** que os materiais PBR já compilaram no 1º frame, e **não** chama `scene.markAllMaterialsAsDirty(1)`.
  - **Solução obrigatória:** passar callback `onLoad` no construtor de `HDRCubeTexture` chamando `cena.markAllMaterialsAsDirty(1)` e reatribuindo `ssr.environmentTexture = ctx.hdrTexture` se o SSR já estiver ativo.
- **Armadilha #2 (orientação equirretangular em `useRightHandedSystem = true`):**
  - No `estudio_tv_ibl.hdr`, o quadrante claro (`Q2`, luminância média `1.565`) é ~5,5× mais brilhante que o oposto (`Q1`, `0.284`). Em cena right-handed, sem ajuste de `hdrTexture.rotationY = Math.PI`, a face escura fica voltada para a frente do aro metálico.

### 3.3 `IBL = OFF` (`Mínima`) sem metal `#000000`
- Atribuir `cena.environmentTexture = null` zera o especular indireto e deixa `aco` (`metallic = 0.98`) totalmente preto (`#000000`).
- **Solução honesta (zero HDRI, 24 bytes de VRAM):** criar um `RawCubeTexture` 1×1 por face (6 faces RGBA constantes com cinza neutro suave, `gammaSpace = true`) e aplicá-lo quando `ef.ibl === false`, com `environmentIntensity` suave proporcional a `iblForca`. Isso reproduz exatamente o `AmbientMode.Flat` da Unity e evita metal preto sem simular reflexos do estúdio.

### 3.4 Reflexos dinâmicos no Babylon 9
- **`SSRRenderingPipeline`** (reflexos em espaço de tela — contrato v4):
  - Usar `MEIO_FLOAT` (`Constants.TEXTURETYPE_HALF_FLOAT`), `inputTextureColorIsInGammaSpace = false`, `generateOutputInGammaSpace = false`, `useFresnel = true`, `attenuateFacingCamera = true`, `environmentTexture = ef.ibl ? ctx.hdrTexture : ctx.envFlatTexture`.
  - **NUNCA** ligar `r.attenuateBackfaceReflection = true` no 9.39.0 (ver **Bug #1** na §5!).
  - Calibrar `strength` (`~0.42`) e `reflectivityThreshold` (`~0.16`) para refletir forte no piso polido (`clearCoat = 0.92`, `roughness = 0.08`) sem apagar a iluminação especular direta de metais com `strength` excessivo.
  - **O Babylon NÃO tem SSR Temporal:** `SSRRenderingPipeline` não possui filtro temporal (e a própria doc avisa que `enableSmoothReflections` não tem efeito com `step = 1`, além de `enableAutomaticThicknessComputation` poder gerar artefatos em malhas abertas). Portanto, **`ssr_alta_qualidade.tem.babylon` DEVE permanecer `false`** — não reaproveitar a chave de SSR Temporal da Unity!
- **O Babylon NÃO tem `ScreenSpaceLensFlare` em pós-processamento:**
  - `DefaultRenderingPipeline` não tem lens flare em espaço de tela. `LensFlareSystem` é um sistema 2D legado de sprites/billboards manuais que exige texturas artísticas PNG (improvisar anéis em `<canvas>` gera rosquinhas soltas feias na tela). Portanto, **`lens_flare.tem.babylon` DEVE permanecer `false`** — não forçar `LensFlareSystem` na chave da Unity!
- **Recursos nativos exclusivos do Babylon 9.39 (ver `benchmark/CAPACIDADES_ENGINES.md`):**
  - **No painel (`Personalizado`):** `feixes_volumetricos` (`FrameGraphVolumetricLightingTask` + `LightingVolume` Compute Shaders WGSL) e `film_grain` (`DefaultRenderingPipeline.grainEnabled` / `FrameGraphGrainTask`).
  - **Outros recursos nativos existentes no pacote `9.39.0` (só adicionar se forem pedidos com chave própria e prova A/B):** `MirrorTexture` (reflexo planar real no piso), `ReflectionProbe` (cubemap dinâmico), `GlowLayer` e `FSR1RenderingPipeline`. Jamais substituir `SSR` por `MirrorTexture` nos presets oficiais `Mínima`/`Média`/`Alta`.
- **`clearCoat` PBR:** suportado nativamente em `PBRMaterial` (`m.clearCoat.isEnabled = true`, `intensity`, `roughness`). Atenção a `acrilico_camara`: aumentar `clearCoat.intensity` e `metallicF0Factor` quando `ssr = true`.

---

## 4. Volumetric Lighting & Frame Graph v1.0 (`doc.babylonjs.com/features/featuresDeepDive/lights/volumetricLightScattering/`)

- **Nunca usar cilindros/cones geométricos fake (`CreateCylinder` + `FresnelParameters`)** — mostram borda geométrica visível e não projetam sombras volumétricas.
- **API oficial do Babylon.js 9.0+:** `FrameGraph` + `FrameGraphShadowGeneratorTask` + `FrameGraphLightingVolumeTask` + `FrameGraphVolumetricLightingTask` (técnica *GPU Zen 1 — Participating media using extruded light volumes*, Henyey-Greenstein + leitura real de `Depth32Float`).
- **Em WebGPU:** `LightingVolume` executa **Compute Shaders WGSL (`ShadersWGSL/lightingVolume.compute.js`)** todo quadro (`frequency = 1`, `tesselation = 256` ou `512`). Em WebGL2 faz readback CPU (`frequency = 4`, `tesselation = 128`).
- **Regras obrigatórias verificadas no 9.39.0:**
  1. **Imports de side-effect obrigatórios (tree-shaking esbuild):**
     ```js
     import '@babylonjs/core/Engines/WebGPU/Extensions/engine.computeShader.js';
     import '@babylonjs/core/Engines/WebGPU/Extensions/engine.readTexture.js';
     import '@babylonjs/core/Engines/Extensions/engine.readTexture.js';
     import '@babylonjs/core/ShadersWGSL/lightingVolume.compute.js';
     ```
     Sem `engine.computeShader.js`, WebGPU lança `TypeError: engine.createComputeContext is not a function`.
  2. **Apenas `DirectionalLight`:** `LightingVolume` lança exceção se receber `SpotLight`. Criar `DirectionalLight` dedicada com `intensity = 0` (não altera PBR, só gera o shadow map do volume), `autoCalcShadowZBounds = false`, `autoUpdateExtends = false`, frustum `orthoLeft/Right/Top/Bottom` estreito na direção da luminária, **mais um gobo circular invisível na cena principal** (presente só no shadow map do volume) para o feixe sair redondo da luminária em vez de quadrado.
  3. **Winding invertido em `useRightHandedSystem = true`:** o `LightingVolume` assume cena left-handed; em right-handed, `gl_FrontFacing` inverte o sinal de `fSign` em `volumetricLightingRenderVolume.fragment.js:26` e o feixe **subtrai** luz (ficando roxo/preto!). **Inverter os índices da malha (`swap i+1, i+2`) obrigatoriamente DEPOIS de `await fg.buildAsync()`**, pois `_createGeometry()` só cria os índices durante `lvTask.record()`.
  4. **Modo aditivo (`enableExtinction = false`):** para feixes de estúdio sem escurecer o telão/fundo; calibrar `lightPower` considerando a espessura real (~1 m) e `phaseG` (`~0.22–0.25`) na integral Henyey-Greenstein.
  5. **Exclusão de forro/paredes externas nos oclusores do volume:** manter piso, pódio, arcos, globos e bolas na `objectList` do `FrameGraphShadowGeneratorTask` volumétrico (para recortar *light shafts* reais) e excluir `forro_*` / `parede_*` / `painel_led*` / `ripa_*` para o teto não bloquear a saída do feixe.
  6. **Ciclo de vida e câmera:** quando `cena.frameGraph = fg` está ativo, fazer `dispose()` dos pipelines legados (`DefaultRenderingPipeline`/`SSAO2`/`SSR`/`TAA`); ao desativar (`cena.frameGraph = null`), **restaurar obrigatoriamente `cena.activeCamera = ctx.camera; cena.activeCameras = [ctx.camera];`** (senão `Uncaught Error: No camera defined`). No `resize`, chamar `fg.buildAsync()`.
  7. **Sob demanda:** manter o código do `FrameGraph` em módulo separado (`volumetria_fg.js`) carregado via dynamic `import()` só quando `feixes_volumetricos = true` no Personalizado — custo zero de bundle e FPS nos presets `Mínima`/`Média`/`Alta`.

---

## 5. Catálogo de Bugs Reais do `@babylonjs/core@9.39.0` (WebGPU vs WebGL2) e Soluções

| # | Sintoma observado | Causa raiz verificada no código-fonte `9.39.0` | Correção obrigatória |
|---|---|---|---|
| **1** | **Tela completamente preta** ao ligar `SSR` (ou `Bloom` sobre `Alta`) em **WebGPU** | Bug em `ShadersWGSL/screenSpaceReflection2.fragment.js:25,36`: função `computeAttenuationForIntersection` declara parâmetro `ihitPixel`, mas sob `#ifdef SSR_ATTENUATE_BACKFACE_REFLECTION` usa `hitPixel` → `GPUValidationError: unresolved value 'hitPixel'`, invalidando o `RenderPipeline`. | Manter sempre **`r.attenuateBackfaceReflection = false`** (nunca `true` no 9.39.0). |
| **2** | **`Motion Blur` deixa tela preta em WebGPU** e faz **parte do globo (`InstancedMesh`) sumir em WebGL2** | 3 causas combinadas no modo padrão `isObjectBased = true` (`PREPASS_VELOCITY`): (a) `ShadersWGSL/motionBlur.fragment.js:15` faz `normalize(velocity)` sem guarda contra `vec2f(0.0)` → `NaN` em cena parada em WebGPU; (b) `pbrBlockPrePass.js:22-28` usa **`#if defined(PREPASS_VELOCITY) ... #elif defined(PREPASS_VELOCITY_LINEAR)`** — mutuamente exclusivo com `TAARenderingPipeline`!; (c) em WebGL2 com `MSAA 4×` + `PrePassRenderer` `VELOCITY`, `InstancedMesh` (especialmente com `freezeWorldMatrix()`) falha/some no passe de velocidade enquanto `ThinInstance` e malhas clonadas permanecem. | Construir `MotionBlurPostProcess` com `textureType = MEIO_FLOAT` e `blockCompilation = true`, aplicar **`m.isObjectBased = false` (`SCREEN_BASED`)**, definir `cena.prePassRenderer.samples = amostras` e chamar **`cena.prePassRenderer.markAsDirty()`** (pois o setter de `isObjectBased` não chama `markAsDirty`). |
| **3** | **Falsos exclusivos / equivalência forçada (`SSR Temporal`, `Lens Flare Tela`)** | Babylon 9.39 não tem SSR Temporal (`enableSmoothReflections` não faz nada com `step = 1`) nem `ScreenSpaceLensFlare` pós-processado (`LensFlareSystem` usa sprites 2D e exige `import '@babylonjs/core/Culling/ray.js'`, gerando anéis artificiais se desenhado em `<canvas>`). | Manter `ssr_alta_qualidade.tem.babylon = false` e `lens_flare.tem.babylon = false` em `painel.json`. Só expor recursos realmente nativos documentados em `benchmark/CAPACIDADES_ENGINES.md` com prova A/B (`OFF` vs `ON`). |
| **4** | **Aro metálico (`aco`) e metais escuros/pretos** em `Média`/`Alta` e `Mínima` | (a) `HDRCubeTexture(..., prefilterOnLoad = true)` não dispara `markAllMaterialsAsDirty(1)` ao concluir o prefilter; (b) `rotationY` desalinhado em `useRightHandedSystem = true`; (c) em `Mínima` (`IBL = OFF`), `environmentTexture = null` zera o especular indireto de `metallic = 0.98`. | Callback `onLoad` com `cena.markAllMaterialsAsDirty(1)` + `hdrTexture.rotationY = Math.PI` + `RawCubeTexture` 1×1 plano quando `IBL = OFF`. |
| **5** | **Feixes volumétricos roxos/pretos (subtrativos)** no `FrameGraph` | `LightingVolume` gera winding left-handed; em `useRightHandedSystem = true`, `gl_FrontFacing` inverte `fSign` em `volumetricLightingRenderVolume.fragment.js:26`. | Inverter índices da malha do `LightingVolume` **após** `await fg.buildAsync()`. |
| **6** | **`TypeError: createComputeContext is not a function`** ao ligar Volumetric em WebGPU | `ComputeShader` exige side-effect da extensão WebGPU não importado pelo `.pure.js`. | Importar `@babylonjs/core/Engines/WebGPU/Extensions/engine.computeShader.js` + `ShadersWGSL/lightingVolume.compute.js`. |
| **7** | **`Uncaught Error: No camera defined`** ao desligar `FrameGraph` | `cena.frameGraph = null` + `fg.dispose()` deixa `cena.activeCamera` inconsistente. | Restaurar `cena.activeCamera = ctx.camera; cena.activeCameras = [ctx.camera];` dentro de `desativar()`. |
| **8** | **Estouro avermelhado no piso/pódio** com `RectAreaLight` | `computeAreaSpecularLighting` do 9.39 subtrai `vLightSpecular` de `1.0` quando `intensity * specular > 1`. | Limitar `l.specular = cor.scale(inten > 0.90 ? 0.90 / inten : 1.0)`. |
| **9** | **Cena branca chapada no `Mínima`** | `HemisphericLight` ativa interfere no `clearCoat` PBR. | Desabilitar `HemisphericLight` e usar `scene.ambientColor` + `mat.ambientColor = Color3.White()`. |
| **10** | **`TAA` instável em WebGL2** | `TAARenderingPipeline` exige PrePass + `VELOCITY_LINEAR` estável no WebGPU. | Restringir `aa:taa` a WebGPU (`aa_melhor.babylon.webgl2 = "msaa"`). |
| **11** | **Tela preta em WebGPU ao ligar `SSR` com o jogo rodando** (trocar `Média` → `Alta` ou ligar só `Reflexos SSR`; abrir já em `?preset=alta` funciona). Console: `GPUValidationError: Color target has no corresponding fragment stage output but writeMask ... targets[3]` no passe `sceneprePassRT` | O globo vem de `AssetContainer.instantiateModelsToScene(..., false)`: as `InstancedMesh` desenham pelas malhas-fonte, que ficam no container, **fora de `scene.meshes`**. O SSR leva o PrePass de 3 para 4 ou 5 alvos, e o `PrePassRenderer._update` marca os materiais, mas `Material._markAllSubMeshesAsDirty` (`Materials/material.pure.js:1590`) percorre só `scene.meshes`. As fontes ficam com o PBR `SCENE_MRT_COUNT 3` num MRT maior, o pipeline fica inválido e o passe inteiro cai. `scene.markAllMaterialsAsDirty(...)` **não** resolve, pelo mesmo motivo. No WebGL2 não há erro, mas os alvos extras ficam indefinidos. | No fim de `montarPos`, chamar **`resetDrawCache()` em cada `ctx.globoContainer.meshes`** (`recompilarFontesDoGlobo`). É seguro entre quadros porque `scene.render` chama `prePassRenderer.update()` antes de desenhar qualquer malha. Vale para toda malha-fonte que fica fora da cena. |

---

## 6. Otimização justa e checklist mínimo sem bug (antes de entregar)

### Otimização justa (sem trapacear presets)
- Modelos enxutos de `assets/sorteio/` convertidos em `meshopt` (`preparar.mjs`).
- `InstancedMesh` para `1..7` globos (clonando apenas `tv_mesa_tela`); `ThinInstance` para `60..420` bolas em **1 draw call**.
- `CAM 2` (`RenderTargetTexture` `320×200`) removida de `cena.customRenderTargets` quando inativa; meia taxa (`REFRESHRATE_RENDER_ONEVERYTWOFRAMES`) só durante captura ou `[V]`.
- `freezeWorldMatrix()` e `doNotSyncBoundingInfo = true` apenas em malhas estáticas; `cena.skipPointerMovePicking = true`.
- Ao trocar efeitos de pós-processamento (`montarPos`), dar `dispose()` na ordem inversa, chamar `cena.disablePrePassRenderer()` e `cena.disableGeometryBufferRenderer()`, e nunca manter `FrameGraph` e `DefaultRenderingPipeline` ativos juntos.
- Depois de recriar os pipelines, dar `resetDrawCache()` nas malhas-fonte que ficam fora de `scene.meshes` (as do `AssetContainer` do globo). O Babylon não as recompila quando o PrePass muda de alvos (**Bug #11**).

### Checklist obrigatório de validação (WebGPU real + WebGL2)
Nunca validar só em WebGL2 headless! Sempre testar em **Chrome com WebGPU real** (`--enable-unsafe-webgpu --enable-features=Vulkan --use-angle=vulkan`) **e** em **`?webgl2`**:
1. **`Mínima`, `Média`, `Alta`** (1 globo e 7 globos): 0 erros de console, 0 `GPUValidationError` WGSL, aro metálico visível/prateado, todos os globos e bolas presentes.
   - **Trocar de preset com o jogo rodando**, nos dois sentidos (`Média` → `Alta` → `Mínima` → `Alta` → `Média`), além de abrir direto em cada preset. Abrir já em `?preset=alta` não pega o **Bug #11**.
2. **`Personalizado` — prova A/B (`OFF` vs `ON`) na mesma câmera para CADA efeito real sobre `Alta`:**
   - `Bloom` + `SSR` (0 tela preta em WebGPU)
   - `Motion Blur` (`SCREEN_BASED`) sobre `Alta` (0 tela preta em WebGPU, 0 sumiço de `InstancedMesh` em WebGL2)
   - `Foco (DOF Bokeh)` (foco dinâmico no globo ativo)
   - `Vinheta`, `Aberração Crom.`, `Deband Dither`, `Nitidez CAS`, `Granulação (Film Grain)`
   - `Feixes Volumétr.` (ligar **e** desligar voltando para `SSR`/`TAA` sem `No camera defined`, feixes aditivos com sombras reais nos arcos/globo)
3. **Câmera, UI e contrato:** FOV `45°` (1..4 globos), trava dentro do estúdio (`5,65 m`, `y ∈ [0,08, 3,65] m`), pílula `Preset` + botão `Person.`, cartão `[N]` com `Ocultar [N]`, `node --test benchmark/registro.test.mjs` 100% verde e `node mentor.mjs verificar` APROVADO.
