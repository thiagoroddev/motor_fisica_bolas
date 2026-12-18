using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;
using UnityEditor.SceneManagement;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.Universal;
using UnityEngine.SceneManagement;
using UnityEngine.UIElements;

namespace E11Benchmark.Editor
{
    /// <summary>
    /// Configura o projeto Unity 6.7 URP (Renderer Features SSR + SSAO/GTAO, HDR, PanelSettings,
    /// cena Principal.unity com referências de shader/UI) e gera o Player Linux Standalone.
    /// </summary>
    public static class E11BuildTool
    {
        private const string CenaPrincipalPath = "Assets/Scenes/Principal.unity";
        private const string VolumeProfilePath = "Assets/Settings/E11VolumeProfile.asset";
        private const string PanelSettingsPath = "Assets/UI/E11PanelSettings.asset";
        private const string UssPath = "Assets/UI/E11Painel.uss";
        private const string PcRendererPath = "Assets/Settings/PC_Renderer.asset";
        private const string PcRpAssetPath = "Assets/Settings/PC_RPAsset.asset";

        [MenuItem("E11/Configurar Projeto e Cena")]
        public static void ConfigurarProjetoECena()
        {
            ConfigurarUrp67();
            ConfigurarPluginLinux();
            var ps = GarantirPanelSettings();
            MontarCenaPrincipal(ps);
            ConfigurarPlayerSettings();
            AssetDatabase.SaveAssets();
            AssetDatabase.Refresh();
            Debug.Log("[E11BuildTool] Projeto Unity 6.7 URP e cena Principal.unity configurados.");
        }

        private static void ConfigurarPluginLinux()
        {
            const string soPath = "Assets/Plugins/Linux/x86_64/libnucleo_nativo.so";
            var imp = AssetImporter.GetAtPath(soPath) as PluginImporter;
            if (imp != null)
            {
                imp.SetCompatibleWithAnyPlatform(false);
                imp.SetCompatibleWithEditor(true);
                imp.SetCompatibleWithPlatform(BuildTarget.StandaloneLinux64, true);
                imp.SetPlatformData(BuildTarget.StandaloneLinux64, "CPU", "x86_64");
                imp.SaveAndReimport();
                Debug.Log("[E11BuildTool] Plugin Linux libnucleo_nativo.so configurado.");
            }
        }

        private static void ConfigurarUrp67()
        {
            var rpAsset = AssetDatabase.LoadAssetAtPath<UniversalRenderPipelineAsset>(PcRpAssetPath);
            if (rpAsset != null)
            {
                rpAsset.supportsHDR = true;
                rpAsset.shadowDistance = 25f;
                var so = new SerializedObject(rpAsset);
                SetPropBool(so, "m_AdditionalLightsRenderingMode", false); // usa int abaixo
                var addMode = so.FindProperty("m_AdditionalLightsRenderingMode");
                if (addMode != null) addMode.intValue = (int)LightRenderingMode.PerPixel;
                SetPropBool(so, "m_AdditionalLightShadowsSupported", true);
                var addRes = so.FindProperty("m_AdditionalLightsShadowmapResolution");
                if (addRes != null) addRes.intValue = 2048;
                SetPropBool(so, "m_SupportsCameraDepthTexture", true);
                SetPropBool(so, "m_SupportsCameraOpaqueTexture", true);
                so.ApplyModifiedPropertiesWithoutUndo();
                EditorUtility.SetDirty(rpAsset);
                GraphicsSettings.defaultRenderPipeline = rpAsset;
                QualitySettings.renderPipeline = rpAsset;
            }

            var renderer = AssetDatabase.LoadAssetAtPath<UniversalRendererData>(PcRendererPath);
            if (renderer != null)
            {
                bool temSsao = renderer.rendererFeatures.Any(f => f is ScreenSpaceAmbientOcclusion);
                bool temSsr = renderer.rendererFeatures.Any(f => f is ScreenSpaceReflectionRendererFeature);

                if (!temSsao)
                {
                    var ssao = ScriptableObject.CreateInstance<ScreenSpaceAmbientOcclusion>();
                    ssao.name = "ScreenSpaceAmbientOcclusion";
                    AssetDatabase.AddObjectToAsset(ssao, renderer);
                    AdicionarRendererFeature(renderer, ssao);
                    Debug.Log("[E11BuildTool] ScreenSpaceAmbientOcclusion adicionado ao PC_Renderer.");
                }
                if (!temSsr)
                {
                    var ssr = ScriptableObject.CreateInstance<ScreenSpaceReflectionRendererFeature>();
                    ssr.name = "ScreenSpaceReflectionRendererFeature";
                    AssetDatabase.AddObjectToAsset(ssr, renderer);
                    AdicionarRendererFeature(renderer, ssr);
                    Debug.Log("[E11BuildTool] ScreenSpaceReflectionRendererFeature (SSR 6.7) adicionado ao PC_Renderer.");
                }
#if VOLUMETRIC_FOG
                bool temVolFog = renderer.rendererFeatures.Any(f => f is VolumetricFogRendererFeature);
                if (!temVolFog)
                {
                    var vf = ScriptableObject.CreateInstance<VolumetricFogRendererFeature>();
                    vf.name = "VolumetricFogRendererFeature";
                    AssetDatabase.AddObjectToAsset(vf, renderer);
                    AdicionarRendererFeature(renderer, vf);
                    Debug.Log("[E11BuildTool] VolumetricFogRendererFeature (URP 6.7) adicionado ao PC_Renderer.");
                }
#endif
#if SURFACE_CACHE_SUPPORTED
                bool temScgi = renderer.rendererFeatures.Any(f => f is SurfaceCacheGIRendererFeature);
                if (!temScgi)
                {
                    var gi = ScriptableObject.CreateInstance<SurfaceCacheGIRendererFeature>();
                    gi.name = "SurfaceCacheGIRendererFeature";
                    AssetDatabase.AddObjectToAsset(gi, renderer);
                    AdicionarRendererFeature(renderer, gi);
                    Debug.Log("[E11BuildTool] SurfaceCacheGIRendererFeature (RT GI 6.7) adicionado ao PC_Renderer.");
                }
#endif
                EditorUtility.SetDirty(renderer);
            }

            // Impede o URP de remover APENAS variantes de pós-processamento (mantém m_StripUnusedVariants=true para build rápido!)
            var globalSettings = AssetDatabase.LoadAssetAtPath<UnityEngine.Object>("Assets/Settings/UniversalRenderPipelineGlobalSettings.asset");
            if (globalSettings != null)
            {
                var gso = new SerializedObject(globalSettings);
                var it = gso.GetIterator();
                while (it.Next(true))
                {
                    if ((it.name == "m_StripUnusedPostProcessingVariantsAndResources" || it.name == "m_StripUnusedPostProcessingVariants") && it.propertyType == SerializedPropertyType.Boolean)
                        it.boolValue = false;
                    else if (it.name == "m_StripUnusedVariants" && it.propertyType == SerializedPropertyType.Boolean)
                        it.boolValue = true;
                }
                gso.ApplyModifiedPropertiesWithoutUndo();
                EditorUtility.SetDirty(globalSettings);
            }
        }

        private static void AdicionarRendererFeature(UniversalRendererData renderer, ScriptableRendererFeature feat)
        {
            var so = new SerializedObject(renderer);
            var list = so.FindProperty("m_RendererFeatures");
            int idx = list.arraySize;
            list.InsertArrayElementAtIndex(idx);
            list.GetArrayElementAtIndex(idx).objectReferenceValue = feat;
            so.ApplyModifiedPropertiesWithoutUndo();
            renderer.SetDirty();
        }

        private static void SetPropBool(SerializedObject so, string name, bool val)
        {
            var p = so.FindProperty(name);
            if (p != null && p.propertyType == SerializedPropertyType.Boolean) p.boolValue = val;
        }

        private static PanelSettings GarantirPanelSettings()
        {
            Directory.CreateDirectory("Assets/UI");
            var ps = AssetDatabase.LoadAssetAtPath<PanelSettings>(PanelSettingsPath);
            if (ps == null)
            {
                ps = ScriptableObject.CreateInstance<PanelSettings>();
                AssetDatabase.CreateAsset(ps, PanelSettingsPath);
            }
            ps.scaleMode = PanelScaleMode.ScaleWithScreenSize;
            ps.referenceResolution = new Vector2Int(1280, 720);
            ps.screenMatchMode = PanelScreenMatchMode.MatchWidthOrHeight;
            ps.match = 1.0f; // Mantém altura lógica 720 (sem zoom duplo no Android!)
            ps.dynamicAtlasSettings.activeFilters = DynamicAtlasFilters.None;

            if (ps.themeStyleSheet == null)
            {
                string[] guids = AssetDatabase.FindAssets("UnityDefaultRuntimeTheme t:ThemeStyleSheet");
                if (guids.Length > 0)
                    ps.themeStyleSheet = AssetDatabase.LoadAssetAtPath<ThemeStyleSheet>(AssetDatabase.GUIDToAssetPath(guids[0]));
            }
            EditorUtility.SetDirty(ps);
            return ps;
        }

        private static void MontarCenaPrincipal(PanelSettings ps)
        {
            Directory.CreateDirectory("Assets/Scenes");
            var scene = EditorSceneManager.NewScene(NewSceneSetup.EmptyScene, NewSceneMode.Single);

            // Câmera principal
            var camGo = new GameObject("Main Camera");
            camGo.tag = "MainCamera";
            var cam = camGo.AddComponent<Camera>();
            cam.fieldOfView = 45f;
            cam.nearClipPlane = 0.05f;
            cam.farClipPlane = 80f;
            camGo.AddComponent<AudioListener>();
            var camData = camGo.AddComponent<UniversalAdditionalCameraData>();
            camData.renderPostProcessing = true;

            // UI Document (UI Toolkit)
            var uiGo = new GameObject("E11_UI");
            var uiDoc = uiGo.AddComponent<UIDocument>();
            uiDoc.panelSettings = ps;

            // Volume Global serializado na cena (garante inclusão de todos os shaders/recursos de pós-processamento no build!)
            var volProfile = GarantirVolumeProfile();
            var volGo = new GameObject("VolumeGlobalE11");
            var vol = volGo.AddComponent<Volume>();
            vol.isGlobal = true;
            vol.priority = 100f;
            vol.sharedProfile = volProfile;

            // Controlador principal + referências de shaders e templates de variantes URP/Lit (evita stripping no build!)
            var rootGo = new GameObject("E11_Principal");
            var principal = rootGo.AddComponent<PrincipalSorteio>();
            principal.VolumeGlobalRef = vol;
            principal.BolaShaderRef = Shader.Find("E11/BolaSDF");
            principal.BolaMatTemplate = GarantirMaterialBolaTemplate("Assets/Materials/BolaSDFTemplate.mat");
            principal.AcrilicoShaderRef = Shader.Find("E11/AcrilicoURP");
            principal.SkyboxPanoramicShaderRef = Shader.Find("Skybox/Panoramic");
            principal.UrpLitOpacoTemplate = GarantirMaterialTemplate("Assets/Materials/UrpLitOpacoTemplate.mat", transparente: false);
            principal.UiDocumentRef = uiDoc;

            // Anexa a folha USS no PanelSettings via componente auxiliar no UIDocument
            var uss = AssetDatabase.LoadAssetAtPath<StyleSheet>(UssPath);
            if (uss != null)
            {
                var binder = uiGo.AddComponent<E11StyleBinder>();
                binder.EstiloPrincipal = uss;
            }

            EditorSceneManager.SaveScene(scene, CenaPrincipalPath);
            EditorBuildSettings.scenes = new[] { new EditorBuildSettingsScene(CenaPrincipalPath, true) };
        }

        private static VolumeProfile GarantirVolumeProfile()
        {
            Directory.CreateDirectory("Assets/Settings");
            var prof = AssetDatabase.LoadAssetAtPath<VolumeProfile>(VolumeProfilePath);
            if (prof == null)
            {
                prof = ScriptableObject.CreateInstance<VolumeProfile>();
                AssetDatabase.CreateAsset(prof, VolumeProfilePath);
            }
            GarantirOverride<ScreenSpaceReflectionVolumeSettings>(prof);
            GarantirOverride<ScreenSpaceAmbientOcclusionVolumeOverride>(prof);
            GarantirOverride<Tonemapping>(prof);
            GarantirOverride<ColorAdjustments>(prof);
            GarantirOverride<Bloom>(prof);
            GarantirOverride<DepthOfField>(prof);
            GarantirOverride<MotionBlur>(prof);
            GarantirOverride<Vignette>(prof);
            GarantirOverride<ChromaticAberration>(prof);
            GarantirOverride<ScreenSpaceLensFlare>(prof);
            GarantirOverride<FilmGrain>(prof);
#if VOLUMETRIC_FOG
            GarantirOverride<FogVolumeComponent>(prof);
#endif
#if SURFACE_CACHE_SUPPORTED
            GarantirOverride<SurfaceCacheGIVolumeOverride>(prof);
#endif
            EditorUtility.SetDirty(prof);
            return prof;
        }

        private static void GarantirOverride<T>(VolumeProfile prof) where T : VolumeComponent
        {
            if (!prof.Has<T>())
            {
                var comp = prof.Add<T>(true);
                comp.active = true;
                AssetDatabase.AddObjectToAsset(comp, prof);
            }
        }

        private static Material GarantirMaterialBolaTemplate(string path)
        {
            Directory.CreateDirectory("Assets/Materials");
            var sh = Shader.Find("E11/BolaSDF");
            var mat = AssetDatabase.LoadAssetAtPath<Material>(path);
            if (mat == null)
            {
                mat = new Material(sh);
                AssetDatabase.CreateAsset(mat, path);
            }
            else
            {
                mat.shader = sh;
            }
            mat.enableInstancing = true;
            EditorUtility.SetDirty(mat);
            return mat;
        }

        private static Material GarantirMaterialTemplate(string path, bool transparente)
        {
            Directory.CreateDirectory("Assets/Materials");
            var lit = Shader.Find("Universal Render Pipeline/Lit");
            var mat = AssetDatabase.LoadAssetAtPath<Material>(path);
            if (mat == null)
            {
                mat = new Material(lit);
                AssetDatabase.CreateAsset(mat, path);
            }
            else
            {
                mat.shader = lit;
            }
            mat.enableInstancing = true;
            mat.EnableKeyword("_EMISSION");
            mat.EnableKeyword("_CLEARCOAT");
            mat.SetFloat("_ClearCoatMask", 0.5f);
            mat.SetColor("_EmissionColor", Color.black);
            if (transparente)
            {
                UrpLitMaterialGenerator.ConfigurarTransparente(mat, 0.12f);
            }
            else
            {
                mat.SetFloat("_Surface", 0f);
                mat.SetInt("_SrcBlend", (int)BlendMode.One);
                mat.SetInt("_DstBlend", (int)BlendMode.Zero);
                mat.SetInt("_ZWrite", 1);
                mat.DisableKeyword("_SURFACE_TYPE_TRANSPARENT");
                mat.SetOverrideTag("RenderType", "Opaque");
                mat.renderQueue = (int)RenderQueue.Geometry;
            }
            EditorUtility.SetDirty(mat);
            return mat;
        }

        private static void ConfigurarPlayerSettings()
        {
            PlayerSettings.productName = "E11 Unity";
            PlayerSettings.companyName = "MotorFisicaBolas";
            PlayerSettings.colorSpace = ColorSpace.Linear;
            PlayerSettings.runInBackground = true;
            PlayerSettings.fullScreenMode = FullScreenMode.Windowed;
            PlayerSettings.defaultScreenWidth = 1280;
            PlayerSettings.defaultScreenHeight = 720;
            PlayerSettings.resizableWindow = true;
            PlayerSettings.insecureHttpOption = InsecureHttpOption.AlwaysAllowed; // Permite POST /medida no servidor local http://...:8093
            PlayerSettings.SetGraphicsAPIs(BuildTarget.StandaloneLinux64, new[] { GraphicsDeviceType.Vulkan });
            string definesAtual = PlayerSettings.GetScriptingDefineSymbols(NamedBuildTarget.Standalone);
            if (!definesAtual.Contains("VOLUMETRIC_FOG"))
            {
                string novo = string.IsNullOrEmpty(definesAtual) ? "VOLUMETRIC_FOG" : $"{definesAtual};VOLUMETRIC_FOG";
                PlayerSettings.SetScriptingDefineSymbols(NamedBuildTarget.Standalone, novo);
            }

            // Garante que shaders usados em tempo de execução não sejam removidos
            GarantirAlwaysIncludedShaders(new[]
            {
                "E11/BolaSDF",
                "E11/AcrilicoURP",
                "Skybox/Panoramic",
                "Universal Render Pipeline/Lit",
                "Universal Render Pipeline/Unlit",
            });
        }

        private static void GarantirAlwaysIncludedShaders(string[] nomes)
        {
            var gs = AssetDatabase.LoadAllAssetsAtPath("ProjectSettings/GraphicsSettings.asset").FirstOrDefault();
            if (gs == null) return;
            var so = new SerializedObject(gs);
            var prop = so.FindProperty("m_AlwaysIncludedShaders");
            if (prop == null) return;
            var existentes = new HashSet<Shader>();
            for (int i = 0; i < prop.arraySize; i++)
            {
                var s = prop.GetArrayElementAtIndex(i).objectReferenceValue as Shader;
                if (s != null) existentes.Add(s);
            }
            foreach (var nome in nomes)
            {
                var sh = Shader.Find(nome);
                if (sh != null && !existentes.Contains(sh))
                {
                    int idx = prop.arraySize;
                    prop.InsertArrayElementAtIndex(idx);
                    prop.GetArrayElementAtIndex(idx).objectReferenceValue = sh;
                    existentes.Add(sh);
                }
            }
            // Mantém variantes INSTANCING_ON de todos os shaders (evita stripping do E11/BolaSDF)
            var instProp = so.FindProperty("m_InstancingStripping");
            if (instProp != null) instProp.intValue = 2; // KeepAll
            // Exigido pelo SurfaceCacheGIRendererFeature (acesso Raw aos buffers de malha para Ray Tracing GI)
            var meshTarget = so.FindProperty("m_DefaultMeshBufferTarget");
            if (meshTarget != null) meshTarget.intValue = 1; // Raw
            so.ApplyModifiedPropertiesWithoutUndo();
        }

        public static void BuildLinuxStandalone()
        {
            ConfigurarProjetoECena();
            string saida = Environment.GetEnvironmentVariable("E11_BUILD_OUTPUT");
            if (string.IsNullOrEmpty(saida))
                saida = Path.GetFullPath(Path.Combine(Application.dataPath, "../../exportado/linux/e11-unity.x86_64"));
            Directory.CreateDirectory(Path.GetDirectoryName(saida));

            var opts = new BuildPlayerOptions
            {
                scenes = new[] { CenaPrincipalPath },
                locationPathName = saida,
                target = BuildTarget.StandaloneLinux64,
                options = BuildOptions.None,
            };
            BuildReport report = BuildPipeline.BuildPlayer(opts);
            if (report.summary.result != BuildResult.Succeeded)
            {
                Debug.LogError($"[E11BuildTool] Build Linux falhou: {report.summary.result} (erros: {report.summary.totalErrors})");
                EditorApplication.Exit(1);
                return;
            }
            Debug.Log($"[E11BuildTool] Build Linux OK: {saida} ({report.summary.totalSize / (1024f * 1024f):F1} MiB)");
        }
    }
}
