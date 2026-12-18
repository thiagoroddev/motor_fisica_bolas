---
name: godot-4-8-benchmark
description: Guia técnico do Godot 4.8.stable (Forward+ Desktop Vulkan, Mobile Android Vulkan e Compatibility WebGL2) para o benchmark E11: matriz real verificada no binário e em prova A/B por renderizador (SSAO e Sombras Contato disponíveis no Compatibility 4.8; SSR/SDFGI/SSIL/Volumetric Fog/TAA/FSR exclusivos de Forward+; DoF/FXAA/SMAA em Forward+ e Mobile), calibração de exposição/IBL/sombras em WebGL2, CAM 2, GDExtension multi-globo e validação A/B.
---

# Habilidade · Godot `4.8.stable` (`Forward+` / `Mobile` / `Compatibility`) no Benchmark `E11`

Ative esta habilidade (em conjunto com `paridade-benchmark-engines`) sempre que criar, corrigir, exportar ou auditar o projeto Godot em `benchmark/engines/godot/`.

> **Regra anti-alucinação & Doc-First:** toda a matriz de suporte abaixo foi verificada diretamente no binário instalado (`Godot Engine v4.8.stable.official.6b1d9928d`), via `godot --doctool`, mensagens de runtime do renderizador `gl_compatibility` e prova empírica A/B (`OFF` vs `ON`). **Nunca assuma limitações antigas do Godot 4.0–4.4** (ex.: no `4.8`, `SSAO` e `Sombras Contato` funcionam no `gl_compatibility`, enquanto `FSR` é exclusivo do `forward_plus`).

---

## 1. Matriz exata de suporte por renderizador (`Godot 4.8.stable`)

| Recurso (`painel.json`) | API Godot `4.8` | `forward_plus` (Desktop) | `mobile` (Android) | `gl_compatibility` (WebGL2) | Observação verificada no binário `4.8` |
|---|---|:---:|:---:|:---:|---|
| **`ssao`** | `Environment.ssao_enabled` | **Sim** | Não | **Sim** | *"SSAO is only available when using the Forward+ or Compatibility renderers."* (confirmado em prova A/B) |
| **`sombras_contato`** | `Light3D.shadow_contact_shadows_allow` | **Sim** | **Sim** | **Sim** | Suportado nos 3 renderizadores no Godot 4.8 (confirmado em prova A/B) |
| **`ssr`** | `Environment.ssr_enabled` | **Sim** | Não | Não | *"SSR is only available when using the Forward+ renderer."* |
| **`feixes_volumetricos`** | `Environment.volumetric_fog_enabled` + `FogVolume` | **Sim** | Não | Não | *"Volumetric fog is only available when using the Forward+ renderer."* |
| **`sdfgi`** | `Environment.sdfgi_enabled` | **Sim** | Não | Não | *"SDFGI is only available when using the Forward+ renderer."* |
| **`ssil`** | `Environment.ssil_enabled` | **Sim** | Não | Não | *"SSIL is only available when using the Forward+ renderer."* |
| **`dof`** | `CameraAttributesPractical.dof_blur_*` | **Sim** | **Sim** | Não | *"Depth of field blur is only available when using the Forward+ or Mobile renderer."* |
| **`bloom`** | `Environment.glow_enabled` (`GlowShaderGLES3`) | **Sim** | **Sim** | **Sim** | Suportado nos 3 renderizadores |
| **`deband`** | `Viewport.use_debanding` (`USE_DEBANDING`) | **Sim** | **Sim** | **Sim** | Suportado nos 3 renderizadores |
| **`tonemapping`** | `Environment.tonemap_mode` (`Linear/ACES/AgX/Reinhard/Filmic`) | **Sim** | **Sim** | **Sim** | Em `aces`, usar `tonemap_white = 16.0` (equivalente ao ACES fitted) |
| **`aa`** | `msaa_3d` / `screen_space_aa` / `use_taa` | `Off`, `MSAA 4×`, `FXAA`, `SMAA`, `TAA` | `Off`, `MSAA 4×`, `FXAA`, `SMAA` | `Off`, `MSAA 4×` | *"Screen-space AA is only available when using the Forward+ or Mobile renderer."* / *"TAA is only available when using the Forward+ renderer."* |
| **`escalonador`** | `Viewport.scaling_3d_mode` (`FSR2`) | **Sim** (`FSR2`) | Não | Não | *"FSR1/FSR2 3D scaling is only available when using the Forward+ renderer."* |
| **`luz_area`** | `AreaLight3D` | **Sim** | **Sim** *(2 FPS em GPU mobile fraca)* | **Sim** *(sem sombras na área)* | *"AreaLights don't support shadows in the Compatibility renderer."* |
| **`brilho`/`saturacao`/`contraste`** | `Environment.adjustment_*` (`USE_BCS`) | **Sim** | **Sim** | **Sim** | Sempre manter `adjustment_enabled = true` |
| **`vsync`** | `DisplayServer.window_set_vsync_mode` | **Sim** | Não (SO) | Não (navegador) | Ocultar quando `OS.has_feature("android") or OS.has_feature("web")` |

**Recursos ausentes nativamente no Godot `4.8` (proibido simular ou forçar em `painel.json`):**
- `nitidez_cas` isolado (só existe `fsr_sharpness` acoplado ao FSR), `motion_blur`, `vinheta`, `aberracao`, `film_grain`, `lens_flare`, `ssr_alta_qualidade`, `gi_surface_cache`.

---

## 2. Armadilhas críticas verificadas no `Godot 4.8` e soluções obrigatórias

1. **Fallback de `aa` em `efeitos.gd` deve usar `"off"`, nunca `"nenhum"`:**
   - Em `painel.json`, a chave da opção desligada de `aa` é `"off"` (não `"nenhum"`). Se `ind.has("aa:" + aa)` cair em `"nenhum"`, o dropdown de `Modo AA` no WebGL2 perde a seleção no `Mínima`/`Média`.
2. **Exposição, brilho e `SubViewport` da `CAM 2` no `gl_compatibility` (WebGL2):**
   - `CameraAttributesPractical.exposure_sensitivity` **não atenua** a cena em `gl_compatibility`.
   - **Solução obrigatória:** usar `amb.tonemap_exposure = pow(2.0, exp_ev - 0.5) * (0.58 if com_estudio else 0.90)` no `gl_compatibility`, usar `emissivo_padrao = 0.0002`, e compensar `luzes_antes` (`d.light_energy = (lux / 1000.0) * 0.28`) para nem `Alta` nem `Mínima` estourarem o branco.
   - Para `cam2_vp` (`SubViewport`) em `gl_compatibility`, **nunca** definir `positional_shadow_atlas_size = 0` (no Godot 4.8 GLES3/WebGL2, um `SubViewport` com atlas de sombra `0` renderiza `#000000` preto quando existe `SpotLight3D` com `shadow_enabled = true` — usar `256`); atribuir também `cam2_vp.world_3d = get_viewport().world_3d`, `cam2.current = true` e `UPDATE_ALWAYS` enquanto `cam2_ativa`.
3. **Orientação do HDRI e acne de sombra no `gl_compatibility` (WebGL2):**
   - Definir `ambiente.sky_rotation = Vector3(0.0, PI, 0.0)` em `gl_compatibility` para alinhar o quadrante claro do `estudio_tv_ibl.hdr` com o aro metálico (`aco`, sem aro preto).
   - Usar `shadow_bias = 0.08` e `shadow_normal_bias = 2.5` em `gl_compatibility` (`0.04` / `1.5` no `forward_plus`) para eliminar listras diagonais de *shadow acne* no telão LED azul.
4. **Enquadramento da `CAM 2` em prévia manual (`[V]`):**
   - Em `principal.gd`, mirar `ALVO_CATRACA_PIP` (`Vector3(0.001, 0.905, 0.055)`) tanto na captura quanto no `[V]` (espelho do Bevy `TASK-RF-054`), evitando que `[V]` aponte para baixo na calha vazia.
5. **Luminárias do teto acesas + feixes volumétricos focais (`Forward+`):**
   - `holofote_lente_*`, `uplight_lente_*` e `softbox_luz_*` com emissão proporcional a `holofotes_forca` / `area_forca`.
   - `light_volumetric_fog_energy = 1.0` **somente** nas luzes `papel == "show"`, e `0.0` em `key`/`rim`/área — mantendo feixes focais das luminárias de show sem névoa cinza global.
6. **Câmera, FOV e trava do estúdio:**
   - FOV `45°` para `1..4` globos (`51°`/`55°`/`58°` para `5/6/7`), `globo_frontal` e `geral_movel` fechados (`alvo.y = 0.84, pitch = 0.04, dist = 2.40`), trava no estúdio (`dist <= 5.65`, `raio_xz <= 5.65`, `y ∈ [0.08, 3.65]`) e `Efeitos.focar_dof(self)` dinâmico.
7. **Exportação e validação:**
   - Desktop Linux: `godot --headless --path benchmark/engines/godot/projeto --export-release "Linux" ../exportado/linux/e11-godot.x86_64`
   - Web (WebGL2): `godot --headless --path benchmark/engines/godot/projeto --export-release "Web" ../../../servidor/web/godot/index.html`
   - Sempre validar **ambos** (Desktop `forward_plus` e Web `gl_compatibility` no navegador) com prova A/B (`OFF` vs `ON`), 0 erros/warnings indevidos, `node --test benchmark/registro.test.mjs` e `node mentor.mjs verificar`.
