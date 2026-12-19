using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.Universal;

namespace E11Benchmark
{
    /// <summary>
    /// Aplica todas as chaves do contrato v4 (painel.json) sobre o Unity 6.7 URP 17.7.0:
    /// Volume (Tonemapping ACES/AgX, ColorAdjustments, Bloom, DoF, MotionBlur, Vignette, CA,
    /// SSR nativo 6.7, SSAO/GTAO), UniversalAdditionalCameraData (AA, Dithering),
    /// UniversalRenderPipelineAsset (MSAA, RenderScale, STP/FSR), luzes e materiais de tema.
    /// </summary>
    public static class EfeitosURP
    {
        public static readonly HashSet<string> Implementadas = new()
        {
            "estudio", "vsync", "tema", "tvs_mesa", "camera_mesa", "holofotes_forca",
            "feixes_volumetricos", "sombras", "filtro_sombras", "neon", "neon_forca",
            "cor_led_principal", "cor_led_secundaria", "ibl", "ibl_forca", "rugosidade_piso",
            "ssr", "ssao", "aa", "tonemapping", "bloom", "bloom_forca", "dof",
            "motion_blur", "vinheta", "aberracao", "deband", "exposicao",
            "saturacao", "contraste", "escala", "escalonador",
            "gi_surface_cache", "ssr_alta_qualidade", "lens_flare", "film_grain",
        };

        public static readonly Dictionary<string, Color> CoresLedLinear = new()
        {
            ["ciano"] = new Color(0.06f, 0.80f, 1.00f),
            ["ouro"] = new Color(1.00f, 0.56f, 0.12f),
            ["magenta"] = new Color(1.00f, 0.12f, 0.54f),
            ["esmeralda"] = new Color(0.06f, 0.92f, 0.46f),
            ["azul_royal"] = new Color(0.12f, 0.36f, 1.00f),
            ["vermelho"] = new Color(1.00f, 0.14f, 0.12f),
            ["branco"] = new Color(0.95f, 0.97f, 1.00f),
        };

        public static Dictionary<string, string> Indisponiveis(string plataforma, string renderizador = "")
        {
            var d = new Dictionary<string, string>
            {
                ["luz_area"] = "Unity URP 17.7.0 suporta LightType.Rectangle apenas no modo Baked (UniversalRenderPipelineCore.cs:1712)",
                ["sombras_contato"] = "Unity URP 17.7.0 não possui sombras de contato embutidas",
#if !VOLUMETRIC_FOG
                ["feixes_volumetricos"] = "Compilado sem VOLUMETRIC_FOG neste alvo",
#endif
                ["nitidez_cas"] = "Unity URP só oferece nitidez acoplada ao FSR (fsrSharpness), não isolada",
            };
            if (plataforma == "android" || plataforma == "web")
            {
                d["vsync"] = "a taxa segue a tela; o VSync só se escolhe no desktop";
                d["gi_surface_cache"] = "Surface Cache GI exige Ray Tracing de hardware (Vulkan/DX12 desktop)";
            }
            if (plataforma == "web")
            {
                d["feixes_volumetricos"] = "URP 17.7 VolumetricFogRendererFeature exclui webgpu/gles3 (#pragma only_renderers em GenerateMaxZ.compute:4)";
            }
            if (plataforma == "web" && renderizador == "webgl2")
            {
                d["ssr"] = "SSR nativo URP 17.7 exige WebGPU (ScreenSpaceReflectionRendererFeatureEditor.cs)";
                d["ssr_alta_qualidade"] = "SSR temporal URP 17.7 exige WebGPU";
            }
            if (plataforma == "android" && renderizador == "urp_gles3")
            {
                d["ssr"] = "SSR nativo URP 17.7 exige Vulkan (compute shaders indisponíveis em OpenGLES3)";
                d["ssr_alta_qualidade"] = "SSR temporal URP 17.7 exige Vulkan";
            }
            return d;
        }

        public static Dictionary<string, object> Aplicar(PrincipalSorteio p, Dictionary<string, object> pedido)
        {
            var ind = Indisponiveis(p.Plataforma, p.NomeRenderizador());
            var ef = new Dictionary<string, object>();
            foreach (var kv in pedido)
            {
                object v = kv.Value;
                if (ind.ContainsKey(kv.Key) && v is bool) v = false;
                ef[kv.Key] = v;
            }

            bool comEstudio = Bool(ef, "estudio", true);
            string tema = Str(ef, "tema", "escuro");
            bool escuro = tema != "claro";

            if (p.EstudioRaiz != null) p.EstudioRaiz.SetActive(comEstudio);
            if (p.PisoSimples != null) p.PisoSimples.SetActive(!comEstudio);

            if (!ind.ContainsKey("vsync"))
            {
                QualitySettings.vSyncCount = Bool(ef, "vsync", false) ? 1 : 0;
            }

            var calTema = p.PainelJson?["calibracao"]?["unity"]?[tema] as JObject;
            var calBase = calTema?["base"] as JObject;
            float holofotesForca = Float(ef, "holofotes_forca", 1f);
            float neonForca = Float(ef, "neon_forca", 1f);
            float iblForca = Float(ef, "ibl_forca", 1f);
            float bloomForca = Float(ef, "bloom_forca", 1f);
            bool comNeon = Bool(ef, "neon", true);
            bool comSombras = Bool(ef, "sombras", false);
            string filtroSombra = Str(ef, "filtro_sombras", "medio");

            Color c1Lin = CoresLedLinear.TryGetValue(Str(ef, "cor_led_principal", "ciano"), out var cc1) ? cc1 : CoresLedLinear["ciano"];
            Color c2Lin = CoresLedLinear.TryGetValue(Str(ef, "cor_led_secundaria", "ouro"), out var cc2) ? cc2 : CoresLedLinear["ouro"];
            Color c1Srgb = c1Lin.gamma;
            Color c2Srgb = c2Lin.gamma;

            // Filtro de sombras URP 17.7.0
            bool sombraDura = filtroSombra == "duro" || filtroSombra == "hard";
            SoftShadowQuality softQ = filtroSombra switch
            {
                "baixo" => SoftShadowQuality.Low,
                "alto" => SoftShadowQuality.High,
                _ => SoftShadowQuality.Medium,
            };

            // Luzes direcionais do modo Só Chão (Mínima)
            for (int i = 0; i < p.LuzesAntes.Count; i++)
            {
                var d = p.LuzesAntes[i];
                if (d == null) continue;
                d.gameObject.SetActive(!comEstudio);
                bool ativaS = !comEstudio && i == 0 && comSombras;
                d.shadows = ativaS ? (sombraDura ? LightShadows.Hard : LightShadows.Soft) : LightShadows.None;
                if (d.TryGetComponent<UniversalAdditionalLightData>(out var ld))
                    ld.softShadowQuality = softQ;
            }

            // Luzes essenciais do estúdio (key, rim)
            float baseLuzCal = LerCalFloat(calBase, "holofotes_forca", 1.0f);
            foreach (var nome in new[] { "key", "rim" })
            {
                if (!p.LuzesEstudio.TryGetValue(nome, out var l) || l == null) continue;
                l.gameObject.SetActive(comEstudio);
                float baseInt = p.LuzesBaseIntensidade.TryGetValue(nome, out var bi) ? bi : l.intensity;
                l.intensity = baseInt * holofotesForca * baseLuzCal;
                bool lSombra = comEstudio && comSombras && p.LuzesComSombra.Contains(nome);
                l.shadows = lSombra ? (sombraDura ? LightShadows.Hard : LightShadows.Soft) : LightShadows.None;
                if (l.TryGetComponent<UniversalAdditionalLightData>(out var ld))
                {
                    ld.softShadowQuality = softQ;
#if VOLUMETRIC_FOG
                    // Luzes principais (key/rim) iluminam os objetos sem criar névoa global no estúdio
                    ld.affectsVolumetricFog = false;
                    ld.volumetricMultiplier = 0f;
#endif
                }
            }

            // Feixes volumétricos focais vindo apenas das luminárias de show do teto (show_esq / show_dir)
            bool comVolum = comEstudio && Bool(ef, "feixes_volumetricos", false);
            foreach (var nome in new[] { "show_esq", "show_dir" })
            {
                if (p.LuzesEstudio.TryGetValue(nome, out var l) && l != null)
                {
                    l.gameObject.SetActive(comVolum);
                    float baseInt = p.LuzesBaseIntensidade.TryGetValue(nome, out var bi) ? bi : l.intensity;
                    l.intensity = baseInt * 3.2f * holofotesForca * baseLuzCal;
                    l.spotAngle = 24f;
                    l.innerSpotAngle = 6f;
                    l.color = nome == "show_esq" ? c1Srgb : c2Srgb;
                    l.shadows = (comVolum && comSombras) ? LightShadows.Soft : LightShadows.None;
#if VOLUMETRIC_FOG
                    if (l.TryGetComponent<UniversalAdditionalLightData>(out var ldShow))
                    {
                        ldShow.softShadowQuality = softQ;
                        ldShow.affectsVolumetricFog = comVolum;
                        ldShow.volumetricMultiplier = comVolum ? 16.0f : 0f;
                        ldShow.volumetricShadowDimmer = 0.85f;
                    }
#endif
                }
            }
            foreach (var nome in new[] { "banho_esq", "banho_dir", "neon_globo" })
            {
                if (p.LuzesEstudio.TryGetValue(nome, out var l) && l != null)
                {
                    bool ativaPt = comVolum && (nome != "neon_globo" || comNeon);
                    l.gameObject.SetActive(ativaPt);
                    float baseInt = p.LuzesBaseIntensidade.TryGetValue(nome, out var bi) ? bi : l.intensity;
                    l.intensity = baseInt * holofotesForca * baseLuzCal;
                    l.color = nome == "banho_esq" ? c2Srgb : c1Srgb;
                    l.shadows = LightShadows.None;
#if VOLUMETRIC_FOG
                    if (l.TryGetComponent<UniversalAdditionalLightData>(out var ldPt))
                    {
                        ldPt.affectsVolumetricFog = false;
                        ldPt.volumetricMultiplier = 0f;
                    }
#endif
                }
            }

            foreach (var no in p.NosNeonGlobo)
            {
                if (no != null) no.SetActive(comNeon);
            }

            // Ambiente & IBL
            Color corFundo = !comEstudio
                ? new Color(0.22f, 0.24f, 0.28f)
                : (escuro ? new Color(0.03f, 0.045f, 0.08f) : new Color(0.46f, 0.51f, 0.58f));
            if (p.CamPrincipal != null)
            {
                p.CamPrincipal.clearFlags = CameraClearFlags.SolidColor;
                p.CamPrincipal.backgroundColor = corFundo;
            }

            bool comIbl = Bool(ef, "ibl", true);
            float iblBase = LerCalFloat(calBase, "ibl_forca", escuro ? 1.0f : 0.65f);

            if (comIbl && p.SkyboxIblMat != null)
            {
                RenderSettings.skybox = p.SkyboxIblMat;
                RenderSettings.ambientMode = AmbientMode.Skybox;
                RenderSettings.ambientIntensity = Mathf.Clamp(iblBase * iblForca, 0f, 8f);
                RenderSettings.reflectionIntensity = Mathf.Clamp(iblBase * iblForca, 0f, 2f);
                p.SkyboxIblMat.SetFloat("_Exposure", Mathf.Clamp(iblBase * iblForca, 0.05f, 8f));
                if (p.SondaIbl != null)
                {
                    p.SondaIbl.enabled = true;
                    p.SondaIbl.intensity = Mathf.Clamp(iblBase * iblForca, 0f, 3f);
                }
            }
            else
            {
                RenderSettings.skybox = null;
                RenderSettings.ambientMode = AmbientMode.Flat;
                if (!comEstudio)
                {
                    RenderSettings.ambientLight = Color.white * (0.42f * iblForca);
                }
                else
                {
                    Color cAmb = escuro ? new Color(0.22f, 0.28f, 0.38f) : new Color(0.75f, 0.78f, 0.84f);
                    RenderSettings.ambientLight = cAmb * iblForca;
                }
                RenderSettings.reflectionIntensity = 0f;
                if (p.SondaIbl != null) p.SondaIbl.enabled = false;
            }
            p.AtualizarAmbienteSeMudou(comIbl, comEstudio, escuro);

            AtualizarMateriaisTema(p, ef, escuro, c1Srgb, c2Srgb, neonForca);

            // Volume Overrides (URP 17.7.0)
            var prof = p.VolumeGlobal != null ? p.VolumeGlobal.profile : null;
            if (prof != null)
            {
                // SSR nativo 6.7 (mantém active=true e desliga via mode=Disabled quando OFF para não executar
                // o render pass de SSR/DepthNormals/MotionVectors em Mínima e Média!)
                bool comSsr = Bool(ef, "ssr", false);
                bool ssrAlta = Bool(ef, "ssr_alta_qualidade", false);
                bool ehAndroid = p.Plataforma == "android";
                if (prof.TryGet<ScreenSpaceReflectionVolumeSettings>(out var ssr))
                {
                    ssr.active = true;
                    ssr.mode.Override(comSsr
                        ? ScreenSpaceReflectionVolumeSettings.ReflectionMode.OpaquesOnly
                        : ScreenSpaceReflectionVolumeSettings.ReflectionMode.Disabled);
                    bool usarHiZ = !ehAndroid && SystemInfo.supportsComputeShaders;
                    ssr.marchingMethod.Override(usarHiZ
                        ? ScreenSpaceReflectionVolumeSettings.MarchingMethod.Hierarchical
                        : ScreenSpaceReflectionVolumeSettings.MarchingMethod.Linear);
                    ssr.resolution.Override(ScreenSpaceReflectionVolumeSettings.Resolution.Half);
                    ssr.upscalingMethod.Override(ehAndroid
                        ? ScreenSpaceReflectionVolumeSettings.UpscalingMethod.Bilinear
                        : ScreenSpaceReflectionVolumeSettings.UpscalingMethod.Bilateral);
                    ssr.roughnessFilter.Override(ehAndroid
                        ? ScreenSpaceReflectionVolumeSettings.RoughReflectionsQuality.Disabled
                        : ScreenSpaceReflectionVolumeSettings.RoughReflectionsQuality.GaussianBlur);
                    ssr.clampReflectedColor.Override(true);
                    ssr.maxColorValue.Override(ehAndroid ? 4.0f : 8.0f);
                    ssr.reflectionStrength.Override(comSsr ? (ehAndroid ? 0.55f : 0.85f) : 0f);
                    ssr.minimumSmoothness.Override(0.45f);
                    ssr.smoothnessFadeStart.Override(0.55f);
                    ssr.reflectSky.Override(comIbl);
                    ssr.temporalFiltering.Override(comSsr && ssrAlta && !ehAndroid && SystemInfo.supportsComputeShaders);
                    ssr.maxRaySteps.Override(ehAndroid ? (ssrAlta ? 32 : 16) : (ssrAlta ? 64 : 24));
                    ssr.hitRefinementSteps.Override(ehAndroid ? (ssrAlta ? 4 : 2) : (ssrAlta ? 8 : 3));
                    ssr.maxRayLength.Override(ehAndroid ? (ssrAlta ? 10f : 6f) : (ssrAlta ? 12f : 6f));
                }

                // SSAO / GTAO nativo 6.7 (na web usa rasterização compatível com WebGPU e WebGL2;
                // SetAllOverridesTo(true) é obrigatório porque as propriedades float de
                // ScreenSpaceAmbientOcclusionVolumeOverride só alteram .value sem ligar overrideState!)
                bool comSsao = Bool(ef, "ssao", false);
                if (prof.TryGet<ScreenSpaceAmbientOcclusionVolumeOverride>(out var ssao))
                {
                    ssao.active = true;
                    ssao.mode = ScreenSpaceAmbientOcclusionMode.GTAO;
                    ssao.afterOpaque = true;
                    ssao.useComputeShader = p.Plataforma == "desktop" && SystemInfo.supportsComputeShaders;
                    ssao.intensity = comSsao ? 0.85f : 0f;
                    ssao.radius = 0.35f;
                    ssao.directLightingStrength = 0.35f;
                    ssao.SetAllOverridesTo(true);
                }

                // Tonemapping (None / ACES / AgX)
                string tm = Str(ef, "tonemapping", "aces");
                if (prof.TryGet<Tonemapping>(out var tone))
                {
                    tone.active = true;
                    tone.mode.Override(tm switch
                    {
                        "nenhum" => TonemappingMode.None,
                        "agx" => TonemappingMode.AgX,
                        _ => TonemappingMode.ACES,
                    });
                }

                // Bloom (mantém active=true com intensity=0 quando OFF para não herdar DefaultVolumeProfile)
                bool comBloom = Bool(ef, "bloom", false);
                float bloomBase = LerCalFloat(calBase, "bloom_forca", 0.55f);
                if (prof.TryGet<Bloom>(out var bloom))
                {
                    bloom.active = true;
                    bloom.threshold.Override(0.85f);
                    bloom.intensity.Override(comBloom ? bloomBase * 1.6f * bloomForca : 0f);
                    bloom.scatter.Override(0.70f);
                    bloom.clamp.Override(16f);
                }

                // ColorAdjustments (exposição, saturação, contraste)
                float expo = Float(ef, "exposicao", 0.5f);
                const float expoBase = -0.5f;
                float sat = Float(ef, "saturacao", 1.08f);
                float cont = Float(ef, "contraste", 1.0f);
                if (prof.TryGet<ColorAdjustments>(out var ca))
                {
                    ca.active = true;
                    ca.postExposure.Override(expo + expoBase);
                    ca.saturation.Override(Mathf.Clamp((sat - 1f) * 100f, -100f, 100f));
                    ca.contrast.Override(Mathf.Clamp((cont - 1f) * 100f, -100f, 100f));
                }

                // DoF (Bokeh com foco dinâmico no globo ativo; atualizado também ao mover a câmera)
                bool comDof = Bool(ef, "dof", false);
                if (prof.TryGet<DepthOfField>(out var dof))
                {
                    dof.active = true;
                    dof.mode.Override(comDof ? DepthOfFieldMode.Bokeh : DepthOfFieldMode.Off);
                    dof.focusDistance.Override(p.DistanciaFocoGloboAtivo());
                    dof.aperture.Override(2.8f);
                    dof.focalLength.Override(68f);
                }

                // Motion Blur (visível ao orbitar a câmera ou na câmera móvel)
                bool comMb = Bool(ef, "motion_blur", false);
                if (prof.TryGet<MotionBlur>(out var mb))
                {
                    mb.active = true;
                    mb.quality.Override(MotionBlurQuality.High);
                    mb.intensity.Override(comMb ? 0.65f : 0f);
                }

                // Vinheta
                bool comVin = Bool(ef, "vinheta", false);
                if (prof.TryGet<Vignette>(out var vin))
                {
                    vin.active = true;
                    vin.intensity.Override(comVin ? 0.35f : 0f);
                    vin.smoothness.Override(0.45f);
                }

                // Aberração Cromática
                bool comAb = Bool(ef, "aberracao", false);
                if (prof.TryGet<ChromaticAberration>(out var ab))
                {
                    ab.active = true;
                    ab.intensity.Override(comAb ? 0.45f : 0f);
                }

                // Exclusivos Unity 6.7 URP (desligados nos presets; livres no Personalizado)
                bool comFlare = Bool(ef, "lens_flare", false);
                if (prof.TryGet<ScreenSpaceLensFlare>(out var flare))
                {
                    flare.active = true;
                    flare.intensity.Override(comFlare ? 1.25f : 0f);
                    flare.streaksIntensity.Override(comFlare ? 0.65f : 0f);
                    flare.streaksThreshold.Override(0.8f);
                }

                bool comGrain = Bool(ef, "film_grain", false);
                if (prof.TryGet<FilmGrain>(out var grain))
                {
                    grain.active = true;
                    grain.type.Override(FilmGrainLookup.Medium3);
                    grain.intensity.Override(comGrain ? 0.55f : 0f);
                }

#if VOLUMETRIC_FOG
                if (prof.TryGet<FogVolumeComponent>(out var fog))
                {
                    fog.active = true;
                    fog.analyticFogEnabled.Override(false);
                    fog.volumetricFogEnabled.Override(comVolum);
                    // Densidade baixa (0.0045) evita névoa atmosférica cinzenta no estúdio;
                    // anisotropy alta (0.82) + volumetricMultiplier 16 nos spots de show concentra o feixe focal do teto!
                    fog.volumetricFogDensity.Override(comVolum ? 0.0045f : 0f);
                    fog.anisotropy.Override(0.82f);
                    fog.cutoffDistance.Override(16f);
                    fog.volumetricFogAlbedo.Override(Color.white);
                    fog.lightFilter.Override(VolumetricFogLightFilter.AllLights);
                }
#endif

#if SURFACE_CACHE_SUPPORTED
                bool comGiRt = Bool(ef, "gi_surface_cache", false);
                if (prof.TryGet<SurfaceCacheGIVolumeOverride>(out var scgi))
                {
                    scgi.active = true;
                    scgi.enabled.Override(comGiRt);
                    scgi.intensity.Override(comGiRt ? 2.4f : 0f);
                    scgi.lightTransportMultiBounce.Override(true);
                    scgi.lightTransportBouncePatchAllocation.Override(true);
                }
#endif
            }

            // Anti-aliasing, Dithering, Render Scale e Upscaler (URP 17.7.0)
            string aa = Str(ef, "aa", "fxaa");
            if (aa == "melhor") aa = "taa";
            ef["aa"] = aa;

            var urpAsset = UniversalRenderPipeline.asset;
            if (urpAsset != null)
            {
                urpAsset.supportsHDR = true;
                // MSAA e TAA são mutuamente exclusivos no URP.
                urpAsset.msaaSampleCount = aa == "msaa" ? 4 : 1;

                float escala = float.TryParse(Str(ef, "escala", "1"), System.Globalization.NumberStyles.Float,
                    System.Globalization.CultureInfo.InvariantCulture, out var escVal) ? escVal : 1f;
                string escModo = Str(ef, "escalonador", "nativo");
                float fatorEsc = escModo switch
                {
                    "qualidade" => 0.67f,
                    "desempenho" => 0.50f,
                    _ => 1.0f,
                };
                urpAsset.renderScale = Mathf.Clamp(escala * fatorEsc, 0.25f, 2.0f);
#pragma warning disable CS0618
                bool podeStp = SystemInfo.supportsComputeShaders;
                urpAsset.upscalingFilter = (escModo == "nativo" || !podeStp)
                    ? UpscalingFilterSelection.Linear
                    : UpscalingFilterSelection.STP;
#pragma warning restore CS0618
                urpAsset.fsrOverrideSharpness = false;
            }

            if (p.CamPrincipal != null && p.CamPrincipal.TryGetComponent<UniversalAdditionalCameraData>(out var camData))
            {
                camData.renderPostProcessing = true;
                camData.dithering = Bool(ef, "deband", false);
                camData.antialiasing = aa switch
                {
                    "fxaa" => AntialiasingMode.FastApproximateAntialiasing,
                    "smaa" => AntialiasingMode.SubpixelMorphologicalAntiAliasing,
                    "taa" => AntialiasingMode.TemporalAntiAliasing,
                    _ => AntialiasingMode.None,
                };
                camData.antialiasingQuality = AntialiasingQuality.High;
            }

            p.AtualizarTvsECam2();
            return ef;
        }

        private static void AtualizarMateriaisTema(
            PrincipalSorteio p,
            Dictionary<string, object> ef,
            bool escuro,
            Color c1Srgb,
            Color c2Srgb,
            float neonForca)
        {
            float rugPiso = Float(ef, "rugosidade_piso", escuro ? 0.08f : 0.18f);
            bool comSsr = Bool(ef, "ssr", false);
            bool comNeon = Bool(ef, "neon", true);

            foreach (var kv in p.MateriaisPorPapel)
            {
                string papel = kv.Key;
                foreach (var mat in kv.Value)
                {
                    if (mat == null) continue;
                    switch (papel)
                    {
                        case "piso":
                            SetLit(mat, escuro ? new Color(0.035f, 0.045f, 0.072f) : new Color(0.24f, 0.28f, 0.35f),
                                escuro ? 0.22f : 0.08f, rugPiso, true, 0.92f, Mathf.Clamp(rugPiso * 0.55f, 0.03f, 0.25f));
                            break;
                        case "podio_topo":
                            SetLit(mat, escuro ? new Color(0.075f, 0.095f, 0.145f) : new Color(0.86f, 0.88f, 0.91f),
                                escuro ? 0.18f : 0.05f, escuro ? 0.10f : 0.20f, true, 0.88f, 0.10f);
                            break;
                        case "podio_base":
                            SetLit(mat, escuro ? new Color(0.055f, 0.072f, 0.115f) : new Color(0.68f, 0.72f, 0.78f),
                                0.08f, escuro ? 0.16f : 0.24f, false, 0f, 0.2f);
                            break;
                        case "parede":
                            SetLit(mat, escuro ? new Color(0.042f, 0.056f, 0.092f) : new Color(0.54f, 0.59f, 0.67f),
                                0.04f, 0.55f, false, 0f, 0.5f);
                            break;
                        case "teto":
                            SetLit(mat, escuro ? new Color(0.032f, 0.042f, 0.070f) : new Color(0.68f, 0.72f, 0.78f),
                                0.04f, 0.65f, false, 0f, 0.5f);
                            break;
                        case "ripado":
                            SetLit(mat, escuro ? new Color(0.085f, 0.105f, 0.155f) : new Color(0.78f, 0.80f, 0.84f),
                                0.12f, 0.35f, false, 0f, 0.4f);
                            break;
                        case "arco":
                            SetLit(mat, escuro ? new Color(0.16f, 0.20f, 0.28f) : new Color(0.88f, 0.90f, 0.94f),
                                escuro ? 0.35f : 0.08f, escuro ? 0.16f : 0.22f, false, 0f, 0.2f);
                            break;
                        case "telao_led":
                            SetEmission(mat, escuro ? new Color(0.28f, 0.42f, 0.68f) : new Color(0.72f, 0.72f, 0.72f), true, escuro ? 1.8f : 1.2f);
                            break;
                        case "led_primario":
                            SetEmission(mat, c1Srgb, true, escuro ? 3.2f : 1.8f);
                            break;
                        case "led_secundario":
                            SetEmission(mat, c2Srgb, true, escuro ? 2.8f : 1.8f);
                            break;
                        case "softbox_luz":
                            SetEmission(mat, new Color(0.98f, 0.99f, 1.0f), Float(ef, "holofotes_forca", 1f) > 0.01f, (escuro ? 2.6f : 1.6f) * Float(ef, "holofotes_forca", 1f));
                            break;
                        case "holofote_lente":
                            SetEmission(mat, new Color(1.0f, 0.96f, 0.88f), Float(ef, "holofotes_forca", 1f) > 0.01f, (escuro ? 6.5f : 3.2f) * Float(ef, "holofotes_forca", 1f));
                            break;
                        case "neon_globo_primario":
                            SetEmission(mat, c1Srgb, comNeon, (escuro ? 3.8f : 2.0f) * neonForca);
                            break;
                        case "neon_globo_secundario":
                            SetEmission(mat, c2Srgb, comNeon, (escuro ? 3.2f : 1.8f) * neonForca);
                            break;
                        case "acrilico_camara":
                            if (mat.HasProperty("_ClearCoatMask"))
                            {
                                mat.EnableKeyword("_CLEARCOAT");
                                mat.SetFloat("_ClearCoatMask", comSsr ? 0.65f : 0.18f);
                            }
                            break;
                    }
                }
            }
        }

        private static void SetLit(Material m, Color cor, float metallic, float roughness, bool cc, float ccMask, float ccRough)
        {
            if (m.HasProperty("_BaseColor")) m.SetColor("_BaseColor", cor);
            if (m.HasProperty("_Metallic")) m.SetFloat("_Metallic", metallic);
            if (m.HasProperty("_Smoothness")) m.SetFloat("_Smoothness", Mathf.Clamp01(1f - roughness));
            if (m.HasProperty("_ClearCoatMask"))
            {
                if (cc) m.EnableKeyword("_CLEARCOAT");
                else m.DisableKeyword("_CLEARCOAT");
                m.SetFloat("_ClearCoatMask", cc ? ccMask : 0f);
                if (m.HasProperty("_ClearCoatSmoothness"))
                    m.SetFloat("_ClearCoatSmoothness", Mathf.Clamp01(1f - ccRough));
            }
        }

        private static void SetEmission(Material m, Color corSrgb, bool ligado, float intensidade)
        {
            if (m.HasProperty("_BaseColor")) m.SetColor("_BaseColor", corSrgb);
            if (m.HasProperty("_EmissionColor"))
            {
                if (ligado)
                {
                    m.EnableKeyword("_EMISSION");
                    m.SetColor("_EmissionColor", corSrgb.linear * intensidade);
                }
                else
                {
                    m.DisableKeyword("_EMISSION");
                    m.SetColor("_EmissionColor", Color.black);
                }
            }
        }

        private static float LerCalFloat(JObject calBase, string chave, float padrao)
        {
            if (calBase == null) return padrao;
            var t = calBase[chave];
            if (t == null) return padrao;
            return (t.Type == JTokenType.Float || t.Type == JTokenType.Integer) ? (float)t : padrao;
        }

        public static bool Bool(Dictionary<string, object> d, string k, bool padrao)
            => d.TryGetValue(k, out var v) && v is bool b ? b : padrao;

        public static string Str(Dictionary<string, object> d, string k, string padrao)
            => d.TryGetValue(k, out var v) && v != null ? v.ToString() : padrao;

        public static float Float(Dictionary<string, object> d, string k, float padrao)
        {
            if (!d.TryGetValue(k, out var v) || v == null) return padrao;
            if (v is float f) return f;
            if (v is double db) return (float)db;
            if (v is int i) return i;
            if (v is long l) return l;
            return float.TryParse(v.ToString(), System.Globalization.NumberStyles.Float,
                System.Globalization.CultureInfo.InvariantCulture, out var parsed) ? parsed : padrao;
        }
    }
}
