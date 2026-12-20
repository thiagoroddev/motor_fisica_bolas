---
name: unreal-5-9-benchmark
description: Guia técnico do Unreal Engine 5.9.0 (build de código-fonte, Linux, Vulkan SM6, renderizador deferred de desktop) para o benchmark E11 (TASK-SPIKE-028/029): matriz do contrato v4 conferida no código da instalação (FPostProcessSettings, cvars e passes do Renderer), armadilhas reais (SMAA existe e MSAA não no deferred, Lens Flare depende do Bloom, pontilhado sem desligamento nativo, Scalability sobrescreve cvars, Lumen exige campos de distância ou RT por hardware), fluxo headless (Build.sh, importação glTF por PythonScriptPlugin, BuildCookRun) e exclusivos candidatos com chave própria.
---

# Habilidade · Unreal Engine `5.9.0` no Benchmark `E11`

Ative junto com `paridade-benchmark-engines` sempre que criar, editar, calibrar ou depurar o projeto em
`benchmark/engines/unreal/`.

> **Doc-first no código:** a instalação é de código-fonte. Tudo abaixo foi conferido em
> `Engine/Source/Runtime/**` e `Engine/Shaders/Private/**` da `5.9.0` (build `61469031`) em 18/12/2026.
> Antes de usar uma classe, propriedade ou cvar que não está aqui, ache a definição no disco
> (`grep -rn 'TEXT("r.Nome")' Engine/Source/Runtime`). Nome de cvar lembrado de versão antiga costuma não
> existir mais: o contrato v4 citava `r.Tonemapper.GrainQuantization`, que **não existe** na 5.9.

---

## 1. Ambiente

- **Engine:** `/run/media/thiagorod/HD-Ubuntu/repo-outros-ubuntu/Engines/UnrealEngine_5.9.0` (código-fonte
  compilado, toolchain próprio). Projeto: `benchmark/engines/unreal/projeto/E11Unreal.uproject`.
- **Máquina:** i5-10400F, RX 6600, 14 GB de RAM. Use sempre `-MaxParallelActions=4`; com isso nenhum passo
  passou de 3,8 GB (onda 0).
- **Comandos medidos na onda 0:**

| Passo | Comando | Tempo | Pico |
|---|---|---|---|
| C++ do editor | `Engine/Build/BatchFiles/Linux/Build.sh E11UnrealEditor Linux Development -Project=<uproject> -MaxParallelActions=4` | 1 min 55 s | 2,1 GB |
| Importar GLB sem abrir o editor | `Engine/Binaries/Linux/UnrealEditor-Cmd <uproject> -run=pythonscript -script="ferramentas/importar.py <pasta>"` | 1 min 03 s | 2,75 GB |
| Executável | `Engine/Build/BatchFiles/RunUAT.sh BuildCookRun -project=<uproject> -platform=Linux -clientconfig=Shipping -build -cook -stage -pak -archive -archivedirectory=<exportado> -UbtArgs=-MaxParallelActions=4` | 6 min 44 s | 3,8 GB |

- **Janela:** rode com `SDL_VIDEODRIVER=x11`. O Shipping não grava log: para confirmar o RHI (Vulkan SM6),
  use um build Development ou grave o RHI no registro da rodada (`GDynamicRHI->GetName()`).
- O `.uasset` gerado pela importação fica fora do git (`projeto/Content/` no `.gitignore` local).

## 2. Padrões do projeto que evitam surpresa

O `DefaultEngine.ini` do projeto é mínimo de propósito. Com ele valem os padrões das cvars, conferidos no
código:

| Cvar | Padrão no código | Efeito para o benchmark |
|---|---|---|
| `r.DynamicGlobalIlluminationMethod` | `0` (nenhum) | Lumen GI desligado: bom, é exclusivo |
| `r.ReflectionMethod` | `2` (SSR) | o `ssr` comum funciona sem Lumen |
| `r.Shadow.Virtual.Enable` | `0` | sombras clássicas (shadow maps); VSM é exclusivo |
| `r.GenerateMeshDistanceFields` | `0` | sem campos de distância (Lumen por software não roda) |
| `r.AntiAliasingMethod` | `4` (**TSR**) | **o preset tem de fixar o AA**, senão roda TSR |
| `r.DefaultFeature.AutoExposure` | `False` (no nosso ini) | exposição manual, como as outras engines |

Um projeto criado por template liga Lumen, VSM e campos de distância. Não copie `DefaultEngine.ini` de
template.

### Scalability sobrescreve cvars

As cvars com `ECVF_Scalability` (`r.SSR.Quality`, `r.ShadowQuality`, `r.VolumetricFog`,
`r.LensFlareQuality`, `r.AmbientOcclusionLevels`, `r.Tonemapper.Sharpen`, `r.MotionBlurQuality`,
`r.DepthOfFieldQuality`, `r.BloomQuality`) são reescritas quando um grupo `sg.*` muda
(`Engine/Config/BaseScalability.ini`). Na largada, fixe todos os grupos num nível (Epic = 3) e **depois**
aplique o preset. Não chame `SetQualityLevels` depois do preset.

## 3. Matriz do contrato v4 conferida no código

Tudo por `FPostProcessSettings` (`Engine/Classes/Engine/Scene.h`) num `APostProcessVolume` sem limite
(`bUnbound`) ou na câmera, com o `bOverride_*` de cada campo, salvo onde a linha diz outra coisa.

### Comuns

| Chave | Mecanismo na 5.9 | Observação |
|---|---|---|
| `estudio`, `tvs_mesa`, `camera_mesa`, `neon` | atores e materiais da cena | — |
| `vsync` | `r.VSync` | — |
| `luz_area` / `area_forca` | `URectLightComponent` (`SourceWidth`, `SourceHeight`, `BarnDoorAngle`) | tempo real, com sombra |
| `holofotes_forca` | `USpotLightComponent::Intensity` | — |
| `feixes_volumetricos` | `UExponentialHeightFogComponent::bEnableVolumetricFog` + `ULightComponentBase::VolumetricScatteringIntensity` e `bCastVolumetricShadow` + `r.VolumetricFog=1` | `r.VolumetricFog` é de Scalability |
| `sombras` | `CastShadows` da luz + `r.ShadowQuality` | shadow maps, não VSM |
| `filtro_sombras` | `r.ShadowQuality` 1 (sem filtro) a 5 (máximo, padrão) | `r.Shadow.FilterMethod=1` (PCSS) é **experimental** |
| `sombras_contato` | `ULightComponent::ContactShadowLength` (+ `ContactShadowLengthInWS`), `r.ContactShadows` | — |
| `ibl` / `ibl_forca` | `USkyLightComponent` com `SourceType=SLS_SpecifiedCubemap` + `Cubemap` (HDR importado como `UTextureCube`), `Intensity` | — |
| `rugosidade_piso` | parâmetro do material do piso | — |
| `ssr` | `ReflectionMethod=ScreenSpace`, `ScreenSpaceReflectionIntensity`, `ScreenSpaceReflectionQuality` | `r.SSR.Quality` 0 a 4 |
| `ssao` | `AmbientOcclusionIntensity`, `AmbientOcclusionRadius`; `r.AmbientOcclusion.Method` 0 = SSAO, 1 = GTAO | com Lumen ligado, o AO vem do Lumen |
| `aa` | `r.AntiAliasingMethod` | ver §4 |
| `tonemapping` | `TonemappingMethod` (`ETonemappingMethod::Filmic` ou `StandardACES`) | ver §4 |
| `bloom` / `bloom_forca` | `BloomMethod=BM_SOG`, `BloomIntensity` | — |
| `dof` | `DepthOfFieldFstop`, `DepthOfFieldFocalDistance` (DOF cinemático, `r.DepthOfFieldQuality`) | — |
| `motion_blur` | `MotionBlurAmount`, `MotionBlurMax` | — |
| `vinheta` | `VignetteIntensity` | — |
| `aberracao` | `SceneFringeIntensity` | — |
| `deband` | **fora do painel**: o pontilhado do tonemapper é sempre ligado | ver §4 |
| `exposicao` | `AutoExposureMethod=AEM_Manual` + `AutoExposureBias` (EV) | — |
| `saturacao` / `contraste` | `ColorSaturation` / `ColorContrast` (`FVector4`, W = global) | — |
| `escala` | `r.ScreenPercentage` | — |

### Exclusivos que o contrato já tem

| Chave | Unreal 5.9 | Mecanismo |
|---|---|---|
| `escalonador` | **sim** | TSR: `r.AntiAliasingMethod=4` + `r.ScreenPercentage` < 100 |
| `lens_flare` | **sim** | `LensFlareIntensity`, `LensFlareThreshold`, `LensFlareBokehSize`, `r.LensFlareQuality`. Flare de imagem em pós HDR, mesma classe do `ScreenSpaceLensFlare` do Unity |
| `film_grain` | **sim** | `FilmGrainIntensity` (+ por faixa), `r.FilmGrain=1` |
| `ssr_alta_qualidade` | **sim, a provar no A/B** | `ScreenSpaceReflectionQuality=100` (`r.SSR.Quality=4`) + `r.SSR.Temporal=1`: mais amostras e suavização temporal, o mesmo par do Unity |
| `sdfgi`, `ssil` | não | — |
| `gi_surface_cache` | não | o Lumen também tem um *surface cache*, mas o mecanismo é outro: entra com chave própria |
| `brilho` | não | `ColorGain` age antes do tonemapper; o `adjustment_brightness` da Godot age depois. Entra como chave própria, **Ganho de Cor** |
| `nitidez_cas` | não | `Sharpen` / `r.Tonemapper.Sharpen` é uma máscara de borda no tonemapper, não o CAS da AMD. Entra como chave própria, **Nitidez** |

### Exclusivos candidatos (chave própria, fora dos presets)

| Chave proposta | Mecanismo | Exigência |
|---|---|---|
| `lumen_gi` | `DynamicGlobalIlluminationMethod=Lumen` | `r.GenerateMeshDistanceFields=1` (software) ou `r.RayTracing=1` + `r.Lumen.HardwareRayTracing=1` |
| `lumen_reflexos` | `ReflectionMethod=Lumen` | a mesma |
| `sombras_virtuais` | `r.Shadow.Virtual.Enable=1` | suporte a Nanite no runtime (`DoesRuntimeSupportNanite`) |
| `bloom_convolucao` | `BloomMethod=BM_FFT` | o próprio código avisa: "too expensive for games" |
| `exposicao_local` | `LocalExposureMethod`, `LocalExposureHighlightContrastScale` e `LocalExposureShadowContrastScale` | — |

Fora do painel: **MegaLights** (`r.MegaLights.EnableForProject`, **experimental**, exige RT por hardware) e
**SSGI** (`DynamicGlobalIlluminationMethod=ScreenSpace`, marcado **Deprecated** na 5.9).

## 4. Armadilhas conferidas no código

1. **SMAA existe, MSAA não.** `r.AntiAliasingMethod`: 0 off, 1 FXAA, 2 TAA, 3 MSAA (só no renderizador
   *forward* de desktop), 4 TSR, 5 SMAA. O passe SMAA roda no deferred (`PostProcessing.cpp`,
   `EPass::SMAA`). O contrato v4 diz `smaa: false` para o Unreal e está errado. No desktop deferred,
   `msaa` é que não existe. Ligar `r.ForwardShading` para ter MSAA troca o renderizador inteiro e perde
   recursos do deferred. No Android (Mobile Forward, TASK-SPIKE-029), o MSAA volta.
2. **TAA e TSR são métodos diferentes.** `aa: taa` deve ser `AAM_TemporalAA` (2), e é o `aa_melhor` da Alta (decisão de 19/12/2026). O TSR (4) fica no
   `escalonador`. Quando o escalonador usa TSR, o AA da rodada passa a ser o TSR; grave isso no registro.
3. **Lens Flare depende do Bloom.** `bLensFlareEnabled = bBloomEnabled && IsLensFlaresEnabled(View)`, e a
   intensidade final é `LensFlareIntensity * BloomIntensity`. O bloom está desligado em todos os presets,
   então ligar `lens_flare` exige ligar o `bloom`. A prova A/B é com bloom ligado nos dois lados.
4. **O pontilhado não tem desligamento nativo.** `PostProcessTonemap.usf` sempre soma
   `FinalGrain * BackbufferQuantizationDithering` (1/255 num backbuffer de 8 bits). **Decisão do mantenedor
   (19/12/2026):** fica o padrão da engine, e o `deband` não aparece no painel do Unreal
   (`tem.unreal = false`). Não use `r.BackbufferQuantizationDitheringOverride` para simular o OFF.
5. **Tonemapper.** Os dois métodos nativos são `Filmic` (curva do Unreal, com Slope/Toe/Shoulder) e
   `StandardACES` (ACES 2.0 por padrão; `r.HDR.Aces.Version=1` volta ao ACES 1.3). A 5.9 não tem AgX,
   Reinhard nem "sem tonemapper": o `ShowFlag.Tonemapper` desliga o passe inteiro, junto com a
   gradação, a vinheta e o grão.
6. **Lumen e campos de distância mudam o custo de tudo.** `r.GenerateMeshDistanceFields=1` reconstrói as
   malhas e liga o DFAO do SkyLight móvel. Isso pesa também nos presets comuns. Antes de ligar no
   projeto, meça a Mínima com e sem a flag. Se mudar, o Lumen só entra por RT por hardware ou fica fora.
7. **Scalability** (§2): aplicar o preset depois de fixar os grupos.

8. **Importação glTF sem perder o pivô.** O padrão do Interchange assa o nó na malha (`bBakeMeshes = true`). Passe
   um `InterchangeGenericAssetsPipeline` com `common_meshes_properties.bake_meshes = False` por
   `InterchangePipelineStackOverride.add_pipeline`. Com isso:
   - o asset ganha o nome da **malha** (`.` vira `_`), não o do nó;
   - quando colide com um material, ganha sufixo (`pedestal1`);
   - o `ferramentas/importar.py` grava o mapa malha → asset em `Content/E11Dados/*_malhas.json`.
9. **Eixos glTF → Unreal** (`GLTFCore/Private/GLTF/ConversionUtilities.h`): posição `(x, z, y)` × 100 (cm);
   quaternion `(-qx, -qz, -qy, qw)`.
10. **`.so` do Rust sem soname.** Sem `-Wl,-soname`, o UBT grava o caminho absoluto no `DT_NEEDED`. O
    `preparar.mjs` compila com `cargo rustc ... -C link-arg=-Wl,-soname,libnucleo_nativo.so`.
11. **O `UnrealEditor-Cmd` sai com 1 se qualquer erro foi logado**, inclusive o `MF_ClearCoat_Body` do glTF. Confira
    o resultado por um marcador do script, não pelo código de saída. Só o `print()` do Python vai para o log do
    commandlet.
12. **O Interchange liga o Nanite em toda malha importada** (`bBuildNanite`, padrão true). Os materiais do glTF
    não têm a flag de uso Nanite, e no jogo 42 deles viraram o `WorldGridMaterial` cinza ("missing usage flag
    Nanite! Default Material will be used"). O acrílico translúcido nem é suportado em Nanite. Desligue em
    `mesh_pipeline.build_nanite`, inclusive na esfera da bola (OBJ). Sem Nanite a importação caiu de 520 s para 86 s.
13. **Uma pilha substituta (`InterchangePipelineStackOverride`) perde o `InterchangeGLTFPipeline` da pilha padrão.**
    Sem ele, cada material do glTF vira um `UMaterial` com grafo próprio: um shader por material e nenhum dos
    parâmetros `BaseColorFactor`, `EmissiveStrength` e afins (`InterchangeGLTFMaterial.h`). Com ele, viram
    instâncias da biblioteca `/Interchange/gltf/` (`M_ClearCoat`, `M_Default`). Ponha os dois na pilha.
14. **A detecção de mapa de normais pelo conteúdo** (`texture_pipeline.detect_normal_map_texture`, padrão true)
    tomou o gradiente azul do telão por normal map. A textura saiu `TC_NORMALMAP` sem sRGB, perdeu o azul e o telão
    ficou verde. Desligue; o glTF já diz o uso de cada textura.
15. **Na primeira execução depois de importar, os shaders dos materiais novos compilam enquanto o jogo roda**, e até
    lá o material aparece como o xadrez cinza padrão. Uma captura nesse intervalo engana. Rode uma vez para
    aquecer o cache antes de capturar ou medir no editor; o pacote cozido não sofre disso.
16. **Exposição manual:** sem câmera física, o ponto branco é 1 e a luminância sai multiplicada por `2^bias`
    (`PostProcessEyeAdaptation.cpp`, `CalculateManualAutoExposure`). `bias = log2(fator_linear)` reproduz o
    `1 / (1,2 · 2^EV100)` do Bevy; `-EV100` sozinho fica 1,2× mais claro.
17. **Na 5.9, as chaves do `FJsonObject::Values` são `UE::TSharedString`**, sem os métodos do `FString`: converta
    com `FString(*Chave)`.
18. **`TryGetBoolField` aceita campo de texto** e devolve `true` com o valor convertido (`"ciano"` vira `false`).
    Para ler um preset com campos mistos, veja o tipo do valor (`TryGetField(...)->Type == EJson::Boolean`).
19. **`FScreenshotRequest::RequestScreenshot(arquivo, bShowUI, ...)`:** com `bShowUI = false` a captura sai
    sem o Slate e o UMG da viewport. Para conferir o painel, passe `true`.
20. **Feixe volumétrico:** toda luz e o SkyLight nascem com `VolumetricScatteringIntensity = 1` e espalham na
    neblina; o ar vira névoa clara e o feixe some. Zere em todas menos nos holofotes de feixe (o app só põe
    `VolumetricLight` neles) e no céu (`USkyLightComponent::SetVolumetricScatteringIntensity(0)`).
21. **`FogDensity` é por 1000 cm** (`SceneCore.cpp`: `Density = FogDensity / 1000`, por cm). Extinção do Bevy por
    metro × 10 = `FogDensity`; a do `FogVolume` é densidade × (absorção + espalhamento). `SetFogHeightFalloff(0)`
    deixa a densidade uniforme, como a caixa do app.
22. **`FParse::Value(Linha, "x=", FString&)` para na vírgula** (`bShouldStopOnSeparator = true` por padrão): passe
    `false` para listas como `-luzes=a,b`.
23. **Instâncias com `bTeleport = true` não têm vetor de movimento:** `BatchUpdateInstancesTransforms(..., false)`
    no quadro a quadro, senão o motion blur não age e o TAA borra as bolas.
24. **Captura sem janela:** `-RenderOffscreen` sai igual à janela. Com janela, o jogo prende o mouse e um clique
    fora pede para fechar ("Closing by request"), e a captura se perde.
25. **Opções que não existem no 5.9:** tonemapping só `Filmic` e `StandardACES`; MSAA só no forward (o projeto é
    diferido); SMAA não existe.
26. **Exposição automática travada:** `r.DefaultFeature.AutoExposure=False` põe `AutoExposureMinBrightness` e
    `MaxBrightness` em 1 antes das sobreposições (`SceneView.cpp`, `StartFinalPostprocessSettings`). Trocar só o
    `AutoExposureMethod` para histograma não muda nada: sobrepor também a faixa (EV100 −10 a 20). E o fator de
    câmera da exposição manual não serve na automática (estoura): a base da automática se acha no olho.
27. **Lens flare depende do bloom:** `LensFlareInputs.Intensity = LensFlareIntensity × BloomIntensity`
    (`PostProcessLensFlares.cpp`). Com o bloom em 0 o flare some, e o limiar padrão 8 quase não pega nada numa
    cena escura.
28. **Escalabilidade reescreve cvars:** os grupos `sg.*` mexem em sombra, AA, neblina e reflexos. Aplicar os
    `sg.*` antes das cvars das outras chaves.
29. **Malhas com campo de distância** (`r.GenerateMeshDistanceFields`, exigido pelo Lumen em software) é só
    leitura em execução e refaz todas as malhas: não dá para ligar por chave.
30. **Tempos de thread logo depois da carga:** `GGameThreadTime` e `GRenderThreadTime` (`RenderTimer.h`) dos
    primeiros quadros trazem segundos do trabalho de carga sem o quadro durar isso (2,2 s de pico com quadros de
    35 ms). Medida automática começa depois de uns 120 quadros.
31. **`/sys` e `/proc` com `LoadFileToString`:** o tamanho informado (0 ou 4096) não é o do conteúdo e a leitura
    falha. Ler com `fopen`/`fgets`.
32. **`FString::ToUpper` não sobe acento** ("Média" vira "MéDIA"): usar `FText::ToUpper`.
33. **Duas direcionais:** o Unreal avisa na tela que disputam o sombreamento forward e o sol da atmosfera.
    `SetForwardShadingPriority` e `SetAtmosphereSunLight` só na principal.
34. **PSO na primeira vista:** cada câmera nova engasga de 0,1 a 0,5 s na primeira vez (compilação de PSO). É da
    engine e entra na medida; não esconder.
35. **`r.GenerateMeshDistanceFields=True` liga junto DFAO e sombras por campo** (padrão do renderizador): mudam a
    imagem e o custo de todos os presets. Para o Lumen bastam os campos: `r.DistanceFieldAO=0` e
    `r.DistanceFieldShadowing=0` no `DefaultEngine.ini`. Os campos sozinhos custam ~2 a 3% de GPU na Mínima.
36. **Lumen Reflexos por software exige Lumen GI** (`ShouldRenderLumenReflections`): `ReflectionMethod=Lumen` sem
    o GI não desenha reflexo nenhum (perde até o SSR). Só aplicar com o GI ligado.
37. **Reimportar por cima no Interchange colide nomes** (material e malha `estrutura`): apagar `/Game/Gerado` antes.
38. **TV com render target:** `BeginDrawCanvasToRenderTarget` + `K2_DrawPolygon` desenham a tela 2D só quando muda;
    a `SceneCaptureComponent2D` com `FinalColorLDR` já sai tonemapeada e, usada como emissivo, passa no tonemapper
    de novo (perde contraste): ganho menor no ao vivo.
39. **Assets carregados só por caminho não são cozidos:** sem `+DirectoriesToAlwaysCook=(Path="/Game/Gerado")` no
    `DefaultGame.ini` o Shipping sai com a cena preta (só a interface Slate).
40. **Tamanho do pacote:** somar pela `IPlatformFile::GetPlatformPhysical()`; o `IFileManager` passa pelo `.pak` e
    lista de novo os arquivos de dentro dele.
41. **Caminho de dados no Shipping:** o `ProjectDir` do exportado é outra pasta; achar `benchmark/registro.mjs`
    subindo as pastas, não por caminho relativo fixo. O `Saved` do Shipping vai para `~/.config/Epic/<projeto>`.
42. **Cache de PSO no Vulkan:** com `r.PSOPrecaching` (padrão) o cache em arquivo vem desligado
    (`VulkanRHI.cpp:465`) e `-logPSO` não grava nada; ligar `r.Vulkan.EnablePSOFileCacheWhenPrecachingActive=1`.
    O salvamento automático vem desligado: salvar com `FShaderPipelineCache::SavePipelineFileCache(BoundPSOsOnly)`
    antes de sair. Desligar `r.ShaderPipelineCache.SaveUserCache` (ligado no Shipping) para a medida não depender
    das rodadas anteriores. Regravar:
    1. `node preparar.mjs --sem-importar --exportar` (gera os `.shk` em `Saved/Cooked/Linux/E11Unreal/Metadata/PipelineCaches`);
    2. `rm -rf ~/.config/Epic/E11Unreal/Saved/CollectedPSOs` e, para cada preset e 1g/7g,
       `exportado/Linux/E11Unreal.sh -RenderOffscreen -nosound -logPSO -medir -preset=<p> -globos=<g> -medida_resultados=<rascunho>`;
    3. `UnrealEditor-Cmd projeto/E11Unreal.uproject -run=ShaderPipelineCacheTools expand "<CollectedPSOs>/*.rec.upipelinecache" "<Metadata/PipelineCaches>/*.shk" projeto/Build/Linux/PipelineCaches/PSO_E11Unreal_SF_VULKAN_SM6.spc`;
    4. exportar de novo (o cozimento roda o `build` e empacota `E11Unreal_SF_VULKAN_SM6.stable.upipelinecache`).
43. **Série de quadros começa na largada**, não no clique de Medir: o reinício de 7 globos e a espera pelo
    primeiro bloco da física caem no primeiro intervalo (0,2 a 0,7 s) e parecem engasgo de PSO. Ler a série
    (`quadros.serie_ms`) antes de culpar o renderizador.
44. **Shipping não escreve log no terminal**: diagnosticar pelo registro (série, marcas) ou por um build Development.
45. **Tudo do painel vem do contrato:** chaves (só as com `tem.unreal = true`), opções (`opcoes` ou
    `opcoes_por_engine.unreal`, menos as que `opcoes_tem` tira), padrões, `aa_melhor.unreal` e a calibração por
    tema (`calibracao.unreal`: `base`, `ajuste` e `cena`). Mudar luz ou chave do Unreal é mudar o `painel.json` e
    reexportar (o `preparar.mjs` o copia para `Content/E11Dados`). Nada de definir chave no C++.
46. **O painel salvo sobrevive entre aberturas** (`~/.config/Epic/E11Unreal/Saved/E11Painel.json`): quem abre
    depois de mexer cai no Personalizado. Medida oficial: apertar 1, 2 ou 3 antes do Espaço.

## 5. Paridade e registro

- Tudo da `paridade-benchmark-engines` vale aqui: largada manual (Espaço), câmeras do roteiro de 70 s,
  instancing de 1 a 7 globos e 420 bolas, `registro.schema.json` v1, medida só no botão Medir.
- Exclusivos e candidatos só entram no `painel.json` com `api_nativa.unreal` e prova A/B (`OFF` vs `ON`) na
  mesma câmera.
- Arquivos compartilhados (`painel.json`, `CAPACIDADES_ENGINES.md`, `PARIDADE_ENGINES.md`, `README.md`,
  `.gitignore` da raiz, `resultados/indice.json`, `registro.test.mjs`) só mudam na onda final da fatia,
  depois de `git merge main`, uma integração por vez.

## 6. Achado fora do escopo

A 5.9 traz uma plataforma **Wasm/WebGPU em prévia**: `Engine/Platforms/Wasm/Docs/SupportMatrix.md`. Isso
contradiz a decisão 11 do épico E11 ("Unreal sem web"), tomada quando a exportação web não existia. Fica
registrado para o mantenedor decidir se vira uma fatia nova (F4c). Não faz parte da 028.
