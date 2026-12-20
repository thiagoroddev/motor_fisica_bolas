using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Text;
using System.Threading.Tasks;
using GLTFast;
using Newtonsoft.Json.Linq;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.EnhancedTouch;
using UnityEngine.Networking;
using UnityEngine.Rendering;
using UnityEngine.Rendering.Universal;
using UnityEngine.UIElements;
using Debug = UnityEngine.Debug;
using Touch = UnityEngine.InputSystem.EnhancedTouch.Touch;

namespace E11Benchmark
{
    public sealed class GloboInstancia
    {
        public int Slot;
        public GameObject Raiz;
        public ulong Semente;
        public string SementeStr;
        public Dictionary<string, Transform> Pecas = new();
        public Dictionary<string, PoseLocal> Originais = new();
        public List<GameObject> NeonNos = new();
        public List<MeshRenderer> TvTelas = new();
        public Tv2dRenderer Tv2d;
        public double[] Quadro;
        public int QuadroLen;
        public double QuadroAplicadoT = -1.0;
        public int SorteadoAnt;
        public int EstadoAnt = -1;
        public bool Capturando;
        public float CaudaS;
    }

    public sealed class ReproducaoInfo
    {
        public bool Ativo;
        public string Arquivo = "";
        public string Localidade = "Sorteio de referência (ISA), --";
        public double AltitudeM = 0.0;
        public double TemperaturaC = 20.0;
        public double PressaoHpa = 1013.2;
        public double UmidadePct = 50.0;
        public string OrigemClima = "padrão";
        public string ModoFisica = "padrão (ISA)";
        public List<ulong> Sementes = new();
    }

    /// <summary>
    /// Orquestrador principal do benchmark Unity 6.7 URP (TASK-SPIKE-025).
    /// Paridade completa com Bevy / Godot / Babylon (PARIDADE_ENGINES.md).
    /// </summary>
    public sealed class PrincipalSorteio : MonoBehaviour
    {
        public const int MaxGlobos = 7;
        public const float EspacamentoGlobosM = 1.02f;
        public const double BlocoInicialS = 0.25;

        // Referências injetadas pela cena criada por E11BuildTool (garante preservação de shaders/variantes/UI no build)
        public Volume VolumeGlobalRef;
        public Shader BolaShaderRef;
        public Material BolaMatTemplate;
        public Shader AcrilicoShaderRef;
        public Shader SkyboxPanoramicShaderRef;
        public Material UrpLitOpacoTemplate;
        public UIDocument UiDocumentRef;

        // Estado público lido por EfeitosURP / MedidaBenchmark / PainelController
        public string Plataforma { get; private set; } = "desktop";
        public bool UiMobile { get; private set; }
        public JObject CenaJson { get; private set; }
        public JObject BolaJson { get; private set; }
        public JObject PainelJson { get; private set; }
        public JObject GloboCfgJson { get; private set; }
        public FisicaNativa Fisica { get; private set; }
        public MedidaBenchmark Medida { get; private set; }
        public PainelController Painel { get; private set; }

        public Dictionary<string, object> Estado { get; } = new();
        public Dictionary<string, object> EfeitosEfetivos { get; private set; } = new();
        public string PresetOrigem { get; private set; } = "alta";
        public bool Personalizado { get; private set; }

        public GameObject EstudioRaiz { get; private set; }
        public GameObject PisoSimples { get; private set; }
        public Camera CamPrincipal { get; private set; }
        public Camera Cam2 { get; private set; }
        public RenderTexture Cam2Rt { get; private set; }
        public Volume VolumeGlobal { get; private set; }
        public Material SkyboxIblMat { get; private set; }
        public ReflectionProbe SondaIbl { get; private set; }

        public Dictionary<string, Light> LuzesEstudio { get; } = new();
        public Dictionary<string, float> LuzesBaseIntensidade { get; } = new();
        public HashSet<string> LuzesComSombra { get; } = new();
        public List<Light> LuzesAntes { get; } = new();
        public List<GameObject> NosNeonGlobo { get; } = new();
        public Dictionary<string, List<Material>> MateriaisPorPapel { get; } = new();

        public int NGlobos { get; private set; } = 1;
        public int GloboFocado { get; private set; }
        public bool GrupoGeral { get; private set; } = true;
        public string VistaNome { get; private set; } = "geral_3_4";
        public bool Pausado { get; private set; }
        public float EscalaTempo { get; private set; } = 1f;
        public bool MusicaAtiva { get; private set; } = true;
        public float VolumeLinear { get; private set; } = 0.7f;
        public bool Cam2PreviewManual { get; set; }
        public bool Cam2CapturaAtiva { get; private set; }
        public bool Cam2Ativa { get; private set; }
        public bool ModoReproduzir { get; private set; }
        public ReproducaoInfo Reproducao { get; } = new();
        public string UrlServidor { get; set; } = "http://127.0.0.1:8093";

        public double PassoHz { get; private set; } = 240.0;
        public int Subpassos { get; private set; } = 4;
        public float RpmRoda { get; private set; } = 57f;
        public float RpmRodaLento { get; private set; } = 27f;
        public float RpmAgitador { get; private set; } = 57f;
        public float RpmAgitadorLento { get; private set; } = 27f;

        public long MarcaEngineProntaMs { get; private set; }
        public long MarcaModelosMs { get; private set; }
        public long MarcaFisicaProntaMs { get; private set; }
        public long MarcaPrimeiroQuadroMs { get; private set; }

        public List<GloboInstancia> GlobosCena { get; } = new();

        // Instancing das bolas (1 draw call para 60..420 bolas!)
        private Mesh _esferaMesh;
        private Material _bolaMat;
        private Texture2D _glifosTex;
        private readonly Matrix4x4[] _bolaMatrizes = new Matrix4x4[MaxGlobos * CenaDados.BolasPorGlobo];
        private readonly Vector4[] _bolaDados = new Vector4[MaxGlobos * CenaDados.BolasPorGlobo];
        private readonly Color[] _paletaBolas = new Color[10];
        private MaterialPropertyBlock _bolaMpb;
        private int _totalBolasVisiveis;
        private float _raioBolaM = 0.025f;

        // Modelo-molde do globo + materiais compartilhados
        private GameObject _globoMolde;
        private readonly Dictionary<string, Material> _materiaisGloboCompartilhados = new();
        private Material _matTvAoVivo;
        private Material _matTvDesligada;

        // Câmera orbital + panorâmica móvel
        private static readonly string[] GrupoGeralCams = { "geral_3_4", "geral_frente", "geral_movel" };
        private static readonly string[] GrupoGloboCams = { "globo_frontal", "globo_catraca", "globo_3_4" };
        private int _indiceNoGrupo;
        private Vector3 _camAlvoRH = new(0f, 0.90f, 0f);
        private float _camYaw;
        private float _camPitch = 0.14f;
        private float _camDistancia = 3.0f;
        private float _camFov = 45f;
        private float _camMovelT = -1f;

        // CAM 2 PiP (coordenadas idênticas ao Bevy/Godot)
        private static readonly Vector3 PivoCameraMesaRH = new(0f, 0.9367f, 0.2782f);
        private static readonly Vector3 AlvoCatracaPipRH = new(0.001f, 0.905f, 0.055f);
        private static readonly Vector3 AlvoPadraoPipRH = new(0.001f, 0.736f, 0.300f);
        private const float AvancoLentePipM = 0.050f;
        private Vector3 _cam2AlvoSuaveRH = AlvoCatracaPipRH;
        private float _cam2CaudaS;
        private bool _cam2RenderPendente;

        // Áudio
        private AudioSource _srcMusica;
        private AudioSource _srcSfx;
        private AudioClip _clipInicio, _clipCaptura, _clipConclusao;

        // Relógio, carregamento, CLI
        private Stopwatch _relogioApp;
        private bool _pronto;
        private bool _tocando;
        private bool _esperandoBloco;
        private bool _tocarInicioPendente;
        private bool _conclusaoTocada;
        private double _tempoSimS;
        private long _inicioMedidaTick;
        private int _quadrosDesenhados;
        private ulong _sementeCli;
        private string _capturaPath = "";
        private double _capturaEmS = 3.0;
        private bool _medirAoIniciar;
        private bool _iniciarAoAbrir;
        private bool _semPainelCli;
        private bool _abrirInfoCli;
        private bool _abrirAtalhosCli;
        private bool _mobileUiCli;
        private float _pinchDistAnt = -1f;
        private Vector2 _panMedioAnt;
        private string _presetCli = "";
        private string _temaCli = "";
        private string _efeitosCli = "";
        private string _cameraCli = "";
        private int? _vsyncCli;
        private string _chaveAmbienteAnt = "";
        private bool _autotesteRodando;
        private int _autotesteFeitos, _autotesteIguais, _autotesteTotal;
        private string _autotesteDiverg = "";

        public string NomeRenderizador()
        {
            if (Plataforma == "web")
            {
                return SystemInfo.graphicsDeviceType == GraphicsDeviceType.WebGPU ? "webgpu" : "webgl2";
            }
            if (Plataforma == "android")
            {
                return SystemInfo.graphicsDeviceType == GraphicsDeviceType.Vulkan ? "urp_vulkan" : "urp_gles3";
            }
            return "urp_forward_plus";
        }

        public string NomeRenderizadorCurto()
        {
            if (Plataforma == "web")
            {
                return SystemInfo.graphicsDeviceType == GraphicsDeviceType.WebGPU ? "WebGPU" : "WebGL2";
            }
            if (Plataforma == "android")
            {
                return SystemInfo.graphicsDeviceType == GraphicsDeviceType.Vulkan ? "Vulkan" : "OpenGLES3";
            }
            return SystemInfo.graphicsDeviceType.ToString();
        }

        private static string UrlStreaming(string relativo)
        {
            string rel = relativo.TrimStart('/');
            string sa = Application.streamingAssetsPath;
            if (sa.Contains("://", StringComparison.Ordinal))
                return sa.TrimEnd('/') + "/" + rel;
            return new Uri(Path.Combine(sa, rel)).AbsoluteUri;
        }

        private static async Task<byte[]> LerBytesStreamingAsync(string relativo)
        {
#if (UNITY_WEBGL || UNITY_ANDROID) && !UNITY_EDITOR
            string url = UrlStreaming(relativo);
            using var req = UnityWebRequest.Get(url);
            var op = req.SendWebRequest();
            while (!op.isDone) await Task.Yield();
            if (req.result != UnityWebRequest.Result.Success)
            {
                Debug.LogWarning($"[E11] Falha ao baixar {url}: {req.error}");
                return null;
            }
            return req.downloadHandler.data;
#else
            string p = Path.Combine(Application.streamingAssetsPath, relativo);
            await Task.CompletedTask;
            return File.Exists(p) ? File.ReadAllBytes(p) : null;
#endif
        }

        private static async Task<string> LerTextoStreamingAsync(string relativo)
        {
            byte[] b = await LerBytesStreamingAsync(relativo);
            return b != null ? Encoding.UTF8.GetString(b) : null;
        }

        private async void Start()
        {
            _relogioApp = Stopwatch.StartNew();
            Application.runInBackground = true;
            Plataforma = Application.platform == RuntimePlatform.Android ? "android"
                : (Application.platform == RuntimePlatform.WebGLPlayer ? "web" : "desktop");
            if (Plataforma == "android")
            {
                Screen.sleepTimeout = SleepTimeout.NeverSleep;
                // No Android o Unity limita a 30 FPS por padrão com vSyncCount=0; libera para a taxa nativa da tela (60/90/120 Hz).
                double hz = Screen.currentResolution.refreshRateRatio.value;
                Application.targetFrameRate = Mathf.Max(120, Mathf.CeilToInt((float)hz));
            }
            EnhancedTouchSupport.Enable();
            MarcaEngineProntaMs = _relogioApp.ElapsedMilliseconds;

            LerArgumentosCli();
            UiMobile = Plataforma == "android" || _mobileUiCli;
            await CarregarJsonsAsync();
            CarregarPaletaBolas();

            Fisica = new FisicaNativa();
            Medida = new MedidaBenchmark();
            var tarefaFisicaInfo = Fisica.AguardarProntoAsync();

            MontarCameraPrincipalEVolume();
            await MontarIblESkyboxAsync();
            MontarPisoSimples();
            MontarLuzes();
            MontarCam2();
            MontarAudioFontes();
            await PrepararEsferaBolasAsync();

            await CarregarModelosGltfAsync();
            MarcaModelosMs = _relogioApp.ElapsedMilliseconds;

            await tarefaFisicaInfo;

            // Monta 1..N globos
            SincronizarQuantidadeGlobos(NGlobos, forcarIniciar: true);

            // Monta UI Toolkit
            MontarPainelUi();

            // Aplica preset inicial (contrato v4: web -> media, desktop -> alta)
            string padraoPlataforma = (string)PainelJson?["preset_inicial"]?[Plataforma] ?? (Plataforma == "web" ? "media" : "alta");
            string presetIni = !string.IsNullOrEmpty(_presetCli) ? _presetCli : padraoPlataforma;
            AplicarPreset(presetIni);
            if (!string.IsNullOrEmpty(_temaCli)) MudarChave("tema", _temaCli);
            if (!string.IsNullOrEmpty(_efeitosCli)) AplicarEfeitosCli(_efeitosCli);
            if (_vsyncCli.HasValue) MudarChave("vsync", _vsyncCli.Value != 0);

            if (!string.IsNullOrEmpty(_cameraCli)) DefinirCameraPorNome(_cameraCli);
            else DefinirCameraPorNome("geral_3_4");

            if (_semPainelCli) Painel?.OcultarTudo();
            if (_abrirInfoCli) Painel?.AlternarInfo();
            if (_abrirAtalhosCli) Painel?.AlternarAtalhos();

            StartCoroutine(CarregarAudiosCoroutine());
            StartCoroutine(LoopCam2PosQuadroCoroutine());

            _pronto = true;
            Painel?.AtualizarGlobos();
            AtualizarTvsECam2();
#if UNITY_WEBGL && !UNITY_EDITOR
            FisicaNativa.e11_web_marcar_pronto(NomeRenderizador());
#endif

            if (_medirAoIniciar)
            {
                Medida.SairAoFim = Plataforma != "web" && string.IsNullOrEmpty(_capturaPath);
                Medir();
            }
            else if (_iniciarAoAbrir)
            {
                IniciarSorteio();
            }
        }

        private void LerArgumentosCli()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            string orig = FisicaNativa.e11_web_origin();
            if (!string.IsNullOrEmpty(orig)) UrlServidor = orig.TrimEnd('/');
            string absUrl = Application.absoluteURL;
            if (!string.IsNullOrEmpty(absUrl))
            {
                int qIdx = absUrl.IndexOf('?');
                int hIdx = absUrl.IndexOf('#');
                string query = "";
                if (qIdx >= 0)
                {
                    int fim = hIdx > qIdx ? hIdx : absUrl.Length;
                    query = absUrl.Substring(qIdx + 1, fim - qIdx - 1);
                }
                if (hIdx >= 0 && hIdx + 1 < absUrl.Length)
                {
                    string h = absUrl.Substring(hIdx + 1);
                    query = string.IsNullOrEmpty(query) ? h : query + "&" + h;
                }
                foreach (string parte in query.Split('&', StringSplitOptions.RemoveEmptyEntries))
                {
                    int eq = parte.IndexOf('=');
                    string k = Uri.UnescapeDataString(eq >= 0 ? parte.Substring(0, eq) : parte).Trim().ToLowerInvariant();
                    string v = eq >= 0 ? Uri.UnescapeDataString(parte.Substring(eq + 1)).Trim() : "";
                    AplicarParametro(k, v);
                }
            }
            return;
#else
            string[] argv = Environment.GetCommandLineArgs();
            for (int i = 1; i < argv.Length; i++)
            {
                string a = argv[i];
                if (!a.StartsWith("--", StringComparison.Ordinal)) continue;
                string corpo = a.Substring(2);
                int eq = corpo.IndexOf('=');
                string k = (eq >= 0 ? corpo.Substring(0, eq) : corpo).ToLowerInvariant();
                string v = eq >= 0 ? corpo.Substring(eq + 1) : "";
                AplicarParametro(k, v);
            }
#endif
        }

        private void AplicarParametro(string k, string v)
        {
            switch (k)
            {
                case "preset": _presetCli = v.ToLowerInvariant(); break;
                case "tema": _temaCli = v.ToLowerInvariant(); break;
                case "efeitos": _efeitosCli = v; break;
                case "globos":
                    if (int.TryParse(v, out int ng)) NGlobos = Mathf.Clamp(ng, 1, MaxGlobos);
                    break;
                case "semente":
                    if (ulong.TryParse(v, out ulong sem)) _sementeCli = sem;
                    break;
                case "reproduzir":
                    ModoReproduzir = true;
#if !UNITY_WEBGL || UNITY_EDITOR
                    CarregarReproducao(v);
#endif
                    break;
                case "camera": _cameraCli = v; break;
                case "medir": _medirAoIniciar = string.IsNullOrEmpty(v) || v != "0"; break;
                case "iniciar": _iniciarAoAbrir = string.IsNullOrEmpty(v) || v != "0"; break;
                case "sem-audio": MusicaAtiva = false; break;
                case "sem-painel": _semPainelCli = string.IsNullOrEmpty(v) || v != "0"; break;
                case "info": _abrirInfoCli = string.IsNullOrEmpty(v) || v != "0"; break;
                case "atalhos": _abrirAtalhosCli = string.IsNullOrEmpty(v) || v != "0"; break;
                case "mobile-ui": _mobileUiCli = string.IsNullOrEmpty(v) || v != "0"; break;
                case "captura": _capturaPath = v; break;
                case "em":
                    if (double.TryParse(v, NumberStyles.Float, CultureInfo.InvariantCulture, out double emS))
                        _capturaEmS = emS;
                    break;
                case "vsync":
                    if (int.TryParse(v, out int vs)) _vsyncCli = vs;
                    break;
                case "servidor":
                    if (!string.IsNullOrEmpty(v)) UrlServidor = v.TrimEnd('/');
                    break;
                case "janela":
                    var dims = v.Split('x');
                    if (dims.Length == 2 && int.TryParse(dims[0], out int jw) && int.TryParse(dims[1], out int jh))
                        Screen.SetResolution(jw, jh, FullScreenMode.Windowed);
                    break;
            }
        }

        private void CarregarReproducao(string caminhoArg)
        {
            string caminho = !string.IsNullOrEmpty(caminhoArg) && File.Exists(caminhoArg)
                ? caminhoArg
                : MedidaBenchmark.AcharArquivoRepo(!string.IsNullOrEmpty(caminhoArg) ? caminhoArg : "telemetry/sorteios/ultimo.json");
            if (string.IsNullOrEmpty(caminho) || !File.Exists(caminho)) return;
            try
            {
                var reg = JObject.Parse(File.ReadAllText(caminho));
                Reproducao.Ativo = true;
                Reproducao.Arquivo = caminho;
                if (reg["localidade"] is JObject loc)
                {
                    string cid = (string)loc["cidade"] ?? "Sorteio de referência (ISA)";
                    string uf = (string)loc["uf"];
                    if (string.IsNullOrEmpty(uf)) uf = (string)loc["codigo_pais"] ?? "--";
                    Reproducao.Localidade = $"{cid}, {uf}";
                }
                if (reg["ambiente"] is JObject amb)
                {
                    Reproducao.AltitudeM = ValorF64(amb["altitude_m"], 0.0);
                    Reproducao.TemperaturaC = ValorF64(amb["temperatura_c"], 20.0);
                    Reproducao.PressaoHpa = ValorF64(amb["pressao_sup_hpa"], 1013.2);
                    Reproducao.UmidadePct = ValorF64(amb["umidade_pct"], 50.0);
                }
                if (reg["leitura"] is JObject leit)
                {
                    Reproducao.OrigemClima = $"{(string)leit["origem"] ?? "registro"} {(string)leit["hora"] ?? ""}".Trim();
                }
                string mf = (string)reg["modo_fisica"];
                if (!string.IsNullOrEmpty(mf)) Reproducao.ModoFisica = mf;
                if (reg["globos"] is JArray globs)
                {
                    Reproducao.Sementes.Clear();
                    foreach (JObject g in globs)
                    {
                        string sTxt = (string)g["semente_texto"] ?? g["semente"]?.ToString() ?? "1";
                        if (ulong.TryParse(sTxt, out ulong su)) Reproducao.Sementes.Add(su);
                    }
                    if (Reproducao.Sementes.Count > 0)
                        NGlobos = Mathf.Clamp(Reproducao.Sementes.Count, 1, MaxGlobos);
                }
            }
            catch (Exception ex)
            {
                Debug.LogWarning($"Falha ao ler reprodução {caminho}: {ex.Message}");
            }
        }

        private static double ValorF64(JToken t, double padrao)
        {
            if (t == null) return padrao;
            if (t is JObject o && o["valor"] != null) return (double)o["valor"];
            return t.Type == JTokenType.Float || t.Type == JTokenType.Integer ? (double)t : padrao;
        }

        private async Task CarregarJsonsAsync()
        {
            string cenaTxt = await LerTextoStreamingAsync("cena/cena.json");
            string bolaTxt = await LerTextoStreamingAsync("cena/bola/bola.json");
            string painelTxt = await LerTextoStreamingAsync("painel.json");
            string globoTxt = await LerTextoStreamingAsync("cena/globo_stresa.json");

            CenaJson = JObject.Parse(cenaTxt);
            BolaJson = JObject.Parse(bolaTxt);
            PainelJson = JObject.Parse(painelTxt);
            GloboCfgJson = JObject.Parse(globoTxt);

            if (Plataforma != "web" && UrlServidor == "http://127.0.0.1:8093")
            {
                string lido = await LerTextoStreamingAsync("servidor.txt");
                if (!string.IsNullOrEmpty(lido)) UrlServidor = lido.Trim().TrimEnd('/');
            }

            var sim = GloboCfgJson["simulacao"];
            PassoHz = (double)sim["hz"];
            Subpassos = (int)sim["subpassos"];
            RpmRoda = (float)(GloboCfgJson["roda_de_pas"]?["rpm"] ?? 57f);
            RpmRodaLento = (float)(GloboCfgJson["roda_de_pas"]?["rpm_lento"] ?? 27f);
            RpmAgitador = (float)(GloboCfgJson["agitador"]?["rpm"] ?? 57f);
            RpmAgitadorLento = (float)(GloboCfgJson["agitador"]?["rpm_lento"] ?? 27f);
            _raioBolaM = (float)(BolaJson["raio_m"] ?? BolaJson["esfera"]?["raio_m"] ?? 0.025f);
        }

        private void CarregarPaletaBolas()
        {
            var pal = BolaJson["cores_da_bola"]?["paleta_por_final"] as JObject;
            for (int i = 0; i < 10; i++)
            {
                if (pal?[i.ToString()] is JArray arr)
                    _paletaBolas[i] = new Color((float)arr[0], (float)arr[1], (float)arr[2], 1f);
                else
                    _paletaBolas[i] = Color.white;
            }
        }

        public Color CorBolaSrgb(int numero) => _paletaBolas[Math.Abs(numero) % 10];

        private void MontarCameraPrincipalEVolume()
        {
            CamPrincipal = Camera.main;
            if (CamPrincipal == null)
            {
                var go = new GameObject("Main Camera");
                go.tag = "MainCamera";
                CamPrincipal = go.AddComponent<Camera>();
                go.AddComponent<AudioListener>();
            }
            CamPrincipal.nearClipPlane = 0.05f;
            CamPrincipal.farClipPlane = 80f;
            CamPrincipal.fieldOfView = 45f;
            if (!CamPrincipal.TryGetComponent<UniversalAdditionalCameraData>(out var camData))
                camData = CamPrincipal.gameObject.AddComponent<UniversalAdditionalCameraData>();
            camData.renderPostProcessing = true;
            camData.volumeLayerMask = ~0;

            if (VolumeGlobalRef != null)
            {
                VolumeGlobal = VolumeGlobalRef;
                VolumeGlobal.isGlobal = true;
                VolumeGlobal.priority = 100f;
                // Instancia cópia em memória do asset para não mutar o asset em Editor
                VolumeGlobal.profile = Instantiate(VolumeGlobalRef.sharedProfile);
            }
            else
            {
                var volGo = new GameObject("VolumeGlobalE11");
                VolumeGlobal = volGo.AddComponent<Volume>();
                VolumeGlobal.isGlobal = true;
                VolumeGlobal.priority = 100f;
                var prof = ScriptableObject.CreateInstance<VolumeProfile>();
                prof.Add<ScreenSpaceReflectionVolumeSettings>(true);
                prof.Add<ScreenSpaceAmbientOcclusionVolumeOverride>(true);
                prof.Add<Tonemapping>(true);
                prof.Add<ColorAdjustments>(true);
                prof.Add<Bloom>(true);
                prof.Add<DepthOfField>(true);
                prof.Add<MotionBlur>(true);
                prof.Add<Vignette>(true);
                prof.Add<ChromaticAberration>(true);
                prof.Add<ScreenSpaceLensFlare>(true);
                prof.Add<FilmGrain>(true);
#if VOLUMETRIC_FOG
                prof.Add<FogVolumeComponent>(true);
#endif
#if SURFACE_CACHE_SUPPORTED
                prof.Add<SurfaceCacheGIVolumeOverride>(true);
#endif
                VolumeGlobal.profile = prof;
            }
        }

        private async Task MontarIblESkyboxAsync()
        {
            byte[] hdrBytes = await LerBytesStreamingAsync("cena/estudio_tv_ibl.hdr");
            var hdrTex = HdrLoader.CarregarDeBytes(hdrBytes);
            var skyShader = SkyboxPanoramicShaderRef != null ? SkyboxPanoramicShaderRef : Shader.Find("Skybox/Panoramic");
            if (hdrTex != null && skyShader != null)
            {
                SkyboxIblMat = new Material(skyShader);
                SkyboxIblMat.SetTexture("_MainTex", hdrTex);
                SkyboxIblMat.SetFloat("_Exposure", 1.0f);
                SkyboxIblMat.SetFloat("_Rotation", 0f);
                RenderSettings.skybox = SkyboxIblMat;
            }

            var probeGo = new GameObject("SondaIBL");
            probeGo.transform.position = new Vector3(0f, 1.3f, 0f);
            SondaIbl = probeGo.AddComponent<ReflectionProbe>();
            SondaIbl.mode = ReflectionProbeMode.Realtime;
            SondaIbl.refreshMode = ReflectionProbeRefreshMode.ViaScripting;
            SondaIbl.timeSlicingMode = ReflectionProbeTimeSlicingMode.NoTimeSlicing;
            SondaIbl.size = new Vector3(24f, 12f, 24f);
            SondaIbl.resolution = 256;
            SondaIbl.hdr = true;
            SondaIbl.cullingMask = 0; // Só o Skybox HDRI para IBL limpa e rápida
            SondaIbl.clearFlags = ReflectionProbeClearFlags.Skybox;
        }

        public void AtualizarAmbienteSeMudou(bool comIbl, bool comEstudio, bool escuro)
        {
            string chave = $"{comIbl}_{comEstudio}_{escuro}";
            if (chave == _chaveAmbienteAnt) return;
            _chaveAmbienteAnt = chave;
            DynamicGI.UpdateEnvironment();
            if (comIbl && SondaIbl != null) SondaIbl.RenderProbe();
        }

        private void MontarPisoSimples()
        {
            PisoSimples = GameObject.CreatePrimitive(PrimitiveType.Plane);
            PisoSimples.name = "PisoSimples";
            PisoSimples.transform.position = Vector3.zero;
            PisoSimples.transform.localScale = new Vector3(2.4f, 1f, 2.4f);
            Destroy(PisoSimples.GetComponent<Collider>());
            var mat = new Material(Shader.Find("Universal Render Pipeline/Lit"));
            mat.SetColor("_BaseColor", new Color(0.55f, 0.58f, 0.62f));
            mat.SetFloat("_Smoothness", 0.15f);
            PisoSimples.GetComponent<MeshRenderer>().sharedMaterial = mat;
            PisoSimples.SetActive(false);
        }

        private void MontarLuzes()
        {
            var luzesArr = CenaJson["luzes"] as JArray;
            if (luzesArr != null)
            {
                foreach (JObject l in luzesArr)
                {
                    string tipo = (string)l["tipo"];
                    string nome = (string)l["nome"];
                    if (tipo == "area_retangular") continue; // URP só suporta Area Light Baked

                    var go = new GameObject($"Luz_{nome}");
                    var light = go.AddComponent<Light>();
                    go.AddComponent<UniversalAdditionalLightData>();

                    Vector3 posRh = CenaDados.LerVecRH(l["posicao"]);
                    go.transform.position = CenaDados.ParaUnityPos(posRh);
                    if (l["alvo"] != null)
                    {
                        Vector3 alvoU = CenaDados.ParaUnityPos(CenaDados.LerVecRH(l["alvo"]));
                        go.transform.LookAt(alvoU, Vector3.up);
                    }

                    Color corLin = CenaDados.CorLinear(l["cor"]?["linear"]);
                    light.color = corLin.gamma;
                    float lumens = (float)(l["intensidade"]?["lumens"] ?? 5000f);
                    float fatorLinear = (float)(CenaJson["exposicao"]?["fator_linear"] ?? 0.001002f);

                    if (tipo == "spot")
                    {
                        light.type = LightType.Spot;
                        float angExtDeg = (float)l["angulo_externo_rad"] * Mathf.Rad2Deg * 2f;
                        light.spotAngle = Mathf.Clamp(angExtDeg, 5f, 165f);
                        light.innerSpotAngle = light.spotAngle * 0.65f;
                        light.range = (float)(l["alcance_m"] ?? 14f);
                        // Candela pós-EV100 do Bevy: lumens / (4*pi) * fator_linear (key ~36.7, rim ~44.6)
                        light.intensity = (lumens / (4f * Mathf.PI)) * fatorLinear;
                    }
                    else if (tipo == "ponto")
                    {
                        light.type = LightType.Point;
                        light.range = (float)(l["alcance_m"] ?? 8f);
                        light.intensity = (lumens / (4f * Mathf.PI)) * fatorLinear;
                    }

                    light.shadows = LightShadows.None;
                    light.shadowBias = 0.03f;
                    light.shadowNormalBias = 0.25f;

                    LuzesEstudio[nome] = light;
                    LuzesBaseIntensidade[nome] = light.intensity;
                    if (l["sombra"] != null && (bool)l["sombra"] && (string)l["papel"] != "show")
                        LuzesComSombra.Add(nome);
                }
            }

            // Luzes direcionais do modo Só Chão (Mínima)
            var cfgsAntes = new (Vector3 dirRh, float intensity)[]
            {
                (new Vector3(4f, 9f, 5f), 1.85f),
                (new Vector3(-5f, 6f, -4f), 0.75f),
            };
            for (int i = 0; i < cfgsAntes.Length; i++)
            {
                var go = new GameObject($"LuzAntes_{i}");
                var d = go.AddComponent<Light>();
                go.AddComponent<UniversalAdditionalLightData>();
                d.type = LightType.Directional;
                d.intensity = cfgsAntes[i].intensity;
                d.color = Color.white;
                go.transform.position = CenaDados.ParaUnityPos(cfgsAntes[i].dirRh);
                go.transform.LookAt(Vector3.zero, Vector3.up);
                d.shadows = LightShadows.None;
                d.gameObject.SetActive(false);
                LuzesAntes.Add(d);
            }
        }

        private void MontarCam2()
        {
            Cam2Rt = new RenderTexture(320, 200, 16, RenderTextureFormat.ARGB32)
            {
                antiAliasing = 1,
                useMipMap = false,
                filterMode = FilterMode.Bilinear,
            };
            Cam2Rt.Create();

            var go = new GameObject("CAM2_Mesa");
            Cam2 = go.AddComponent<Camera>();
            Cam2.targetTexture = Cam2Rt;
            Cam2.depth = -10f; // Renderiza antes da câmera principal para ver DrawMeshInstanced das bolas!
            Cam2.fieldOfView = 32f;
            Cam2.nearClipPlane = 0.015f;
            Cam2.farClipPlane = 12f;
            Cam2.clearFlags = CameraClearFlags.SolidColor;
            Cam2.backgroundColor = new Color(0.03f, 0.045f, 0.08f);
            Cam2.enabled = false; // Só renderiza manualmente em 1/2 quadros quando ativa!
            if (Cam2.TryGetComponent<UniversalAdditionalCameraData>(out var cd) || (cd = go.AddComponent<UniversalAdditionalCameraData>()) != null)
            {
                cd.renderPostProcessing = false;
                cd.antialiasing = AntialiasingMode.None;
                cd.renderShadows = false;
            }

            var unlitSh = Shader.Find("Universal Render Pipeline/Unlit") ?? Shader.Find("Unlit/Texture");
            _matTvAoVivo = new Material(unlitSh);
            if (_matTvAoVivo.HasProperty("_BaseMap")) _matTvAoVivo.SetTexture("_BaseMap", Cam2Rt);
            else _matTvAoVivo.mainTexture = Cam2Rt;
            if (_matTvAoVivo.HasProperty("_BaseColor")) _matTvAoVivo.SetColor("_BaseColor", Color.white);

            _matTvDesligada = new Material(Shader.Find("Universal Render Pipeline/Lit"));
            _matTvDesligada.SetColor("_BaseColor", new Color(0.03f, 0.04f, 0.06f));
            _matTvDesligada.SetFloat("_Smoothness", 0.72f);
        }

        private void MontarAudioFontes()
        {
            var go = new GameObject("AudioE11");
            go.transform.SetParent(transform);
            _srcMusica = go.AddComponent<AudioSource>();
            _srcMusica.loop = true;
            _srcMusica.playOnAwake = false;
            _srcMusica.volume = MusicaAtiva ? VolumeLinear * 0.45f : 0f;

            _srcSfx = go.AddComponent<AudioSource>();
            _srcSfx.loop = false;
            _srcSfx.playOnAwake = false;
            _srcSfx.volume = MusicaAtiva ? VolumeLinear : 0f;
        }

        private IEnumerator CarregarAudiosCoroutine()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            FisicaNativa.e11_audio_iniciar(MusicaAtiva ? 1 : 0, VolumeLinear);
            yield break;
#elif UNITY_ANDROID && !UNITY_EDITOR
            yield return CarregarClipUrl(UrlStreaming("cena/audio/trilha_sorteio.ogg"), c =>
            {
                _srcMusica.clip = c;
                if (MusicaAtiva && c != null) _srcMusica.Play();
            });
            yield return CarregarClipUrl(UrlStreaming("cena/audio/sfx_inicio.ogg"), c => _clipInicio = c);
            yield return CarregarClipUrl(UrlStreaming("cena/audio/sfx_captura.ogg"), c => _clipCaptura = c);
            yield return CarregarClipUrl(UrlStreaming("cena/audio/sfx_conclusao.ogg"), c => _clipConclusao = c);
#else
            string baseDir = Path.Combine(Application.streamingAssetsPath, "cena/audio");
            yield return CarregarClip(Path.Combine(baseDir, "trilha_sorteio.ogg"), c =>
            {
                _srcMusica.clip = c;
                if (MusicaAtiva && c != null) _srcMusica.Play();
            });
            yield return CarregarClip(Path.Combine(baseDir, "sfx_inicio.ogg"), c => _clipInicio = c);
            yield return CarregarClip(Path.Combine(baseDir, "sfx_captura.ogg"), c => _clipCaptura = c);
            yield return CarregarClip(Path.Combine(baseDir, "sfx_conclusao.ogg"), c => _clipConclusao = c);
#endif
        }

        private static IEnumerator CarregarClipUrl(string url, Action<AudioClip> onDone)
        {
            using var req = UnityWebRequestMultimedia.GetAudioClip(url, AudioType.OGGVORBIS);
            yield return req.SendWebRequest();
            if (req.result == UnityWebRequest.Result.Success)
                onDone(DownloadHandlerAudioClip.GetContent(req));
            else
                Debug.LogWarning($"[E11] Falha ao carregar áudio {url}: {req.error}");
        }

        private static IEnumerator CarregarClip(string path, Action<AudioClip> onDone)
        {
            if (!File.Exists(path)) yield break;
            using var req = UnityWebRequestMultimedia.GetAudioClip(new Uri(path).AbsoluteUri, AudioType.OGGVORBIS);
            yield return req.SendWebRequest();
            if (req.result == UnityWebRequest.Result.Success)
                onDone(DownloadHandlerAudioClip.GetContent(req));
        }

        private async Task PrepararEsferaBolasAsync()
        {
            _esferaMesh = CriarEsferaUv(_raioBolaM, 40, 24);
            byte[] glifosBytes = await LerBytesStreamingAsync("cena/bola/glifos_sdf.png");
            if (glifosBytes != null && glifosBytes.Length > 0)
            {
                _glifosTex = new Texture2D(2, 2, TextureFormat.RGBA32, false, true);
                _glifosTex.LoadImage(glifosBytes, false);
                _glifosTex.wrapMode = TextureWrapMode.Clamp;
                _glifosTex.filterMode = FilterMode.Bilinear;
            }
            var sh = BolaShaderRef != null ? BolaShaderRef : Shader.Find("E11/BolaSDF");
            _bolaMat = BolaMatTemplate != null ? new Material(BolaMatTemplate) : new Material(sh);
            _bolaMat.enableInstancing = true;
            if (_glifosTex != null) _bolaMat.SetTexture("_Glifos", _glifosTex);
            _bolaMat.SetFloat("_Rugosidade", (float)(BolaJson["material"]?["rugosidade"] ?? 0.74f));
            _bolaMat.SetFloat("_Reflectancia", (float)(BolaJson["material"]?["reflectancia_bevy"] ?? 0.5f));
            _bolaMpb = new MaterialPropertyBlock();

            // Preenche dados imutáveis (cor + número 1..60) para todos os 7 slots
            for (int slot = 0; slot < MaxGlobos; slot++)
            {
                int baseIdx = slot * CenaDados.BolasPorGlobo;
                for (int k = 0; k < CenaDados.BolasPorGlobo; k++)
                {
                    int num = k + 1;
                    Color c = CorBolaSrgb(num);
                    _bolaDados[baseIdx + k] = new Vector4(c.r, c.g, c.b, num);
                    _bolaMatrizes[baseIdx + k] = Matrix4x4.identity;
                }
            }
        }

        private static Mesh CriarEsferaUv(float raio, int setores, int pilhas)
        {
            var verts = new List<Vector3>((pilhas + 1) * (setores + 1));
            var norms = new List<Vector3>((pilhas + 1) * (setores + 1));
            var tris = new List<int>(pilhas * setores * 6);
            for (int i = 0; i <= pilhas; i++)
            {
                float v = (float)i / pilhas;
                float phi = v * Mathf.PI;
                float sinPhi = Mathf.Sin(phi);
                float cosPhi = Mathf.Cos(phi);
                for (int j = 0; j <= setores; j++)
                {
                    float u = (float)j / setores;
                    float theta = u * Mathf.PI * 2f;
                    var n = new Vector3(sinPhi * Mathf.Cos(theta), cosPhi, sinPhi * Mathf.Sin(theta));
                    norms.Add(n);
                    verts.Add(n * raio);
                }
            }
            int stride = setores + 1;
            for (int i = 0; i < pilhas; i++)
            {
                for (int j = 0; j < setores; j++)
                {
                    int a = i * stride + j;
                    int b = a + stride;
                    tris.Add(a); tris.Add(a + 1); tris.Add(b);
                    tris.Add(b); tris.Add(a + 1); tris.Add(b + 1);
                }
            }
            var m = new Mesh { name = "EsferaBolaUV40x24" };
            m.SetVertices(verts);
            m.SetNormals(norms);
            m.SetTriangles(tris, 0);
            m.RecalculateBounds();
            return m;
        }

        private async Task CarregarModelosGltfAsync()
        {
            // 1. Estúdio
            EstudioRaiz = new GameObject("Estudio");
            await CarregarGlbAsync(UrlStreaming("cena/estudio.glb"), EstudioRaiz.transform);
            AplicarMateriaisTemaEmHierarquia(EstudioRaiz.transform, compartilhadoGlobo: false);

            // 2. Molde do globo (desativado; clonado para 1..7 globos compartilhando malhas e materiais)
            _globoMolde = new GameObject("GloboMolde");
            _globoMolde.SetActive(false);
            await CarregarGlbAsync(UrlStreaming("cena/globo.glb"), _globoMolde.transform);
            AplicarMateriaisTemaEmHierarquia(_globoMolde.transform, compartilhadoGlobo: true);
        }

        private async Task CarregarGlbAsync(string url, Transform pai)
        {
            var matGen = new UrpLitMaterialGenerator(UrpLitOpacoTemplate, AcrilicoShaderRef);
            var gltf = new GltfImport(materialGenerator: matGen);
            bool ok = await gltf.Load(url);
            if (!ok)
            {
                Debug.LogError($"glTFast falhou ao carregar {url}");
                return;
            }
            await gltf.InstantiateMainSceneAsync(pai);
        }

        private void AplicarMateriaisTemaEmHierarquia(Transform raiz, bool compartilhadoGlobo)
        {
            var temaMats = CenaJson["tema"]?["materiais"] as JObject;
            var renderers = raiz.GetComponentsInChildren<MeshRenderer>(true);
            foreach (var mr in renderers)
            {
                string nome = mr.gameObject.name;
                string pai = mr.transform.parent != null ? mr.transform.parent.name : "";
                string papel = CenaDados.PapelDaMalha(CenaJson, nome, pai);
                if (string.IsNullOrEmpty(papel) && (nome.StartsWith("holofote_lente", StringComparison.Ordinal) || nome.StartsWith("uplight_lente", StringComparison.Ordinal)))
                {
                    papel = "holofote_lente";
                }
                var matDef = !string.IsNullOrEmpty(papel) ? temaMats?[papel] as JObject : null;
                if (matDef == null && papel != "holofote_lente") continue;

                var origMats = mr.sharedMaterials;
                var novos = new Material[origMats.Length];
                for (int i = 0; i < origMats.Length; i++)
                {
                    if (compartilhadoGlobo && _materiaisGloboCompartilhados.TryGetValue(papel, out var existente))
                    {
                        novos[i] = existente;
                    }
                    else
                    {
                        Material m = origMats[i] != null ? new Material(origMats[i]) : new Material(Shader.Find("Universal Render Pipeline/Lit"));
                        m.name = $"Mat_{papel}";
                        m.enableInstancing = true;
                        if (matDef != null) AplicarParametrosMaterialTema(m, matDef, nome, papel);
                        if (compartilhadoGlobo) _materiaisGloboCompartilhados[papel] = m;
                        if (!MateriaisPorPapel.TryGetValue(papel, out var lista))
                        {
                            lista = new List<Material>();
                            MateriaisPorPapel[papel] = lista;
                        }
                        lista.Add(m);
                        novos[i] = m;
                    }
                }
                mr.sharedMaterials = novos;
            }
        }

        private static void AplicarParametrosMaterialTema(Material m, JObject d, string nomeNo, string papel)
        {
            if (d["cor_base"]?["linear"] is JArray arr && arr.Count >= 3 && m.HasProperty("_BaseColor"))
            {
                Color c = CenaDados.CorLinear(arr).gamma;
                float a = arr.Count >= 4 ? (float)arr[3] : m.GetColor("_BaseColor").a;
                c.a = a;
                m.SetColor("_BaseColor", c);
                if (a < 0.98f || papel.Contains("acrilico")) UrpLitMaterialGenerator.ConfigurarTransparente(m, a < 0.98f ? a : 0.16f);
            }
            if (d["rugosidade"] != null && m.HasProperty("_Smoothness"))
                m.SetFloat("_Smoothness", Mathf.Clamp01(1f - (float)d["rugosidade"]));
            if (d["metalico"] != null && m.HasProperty("_Metallic"))
                m.SetFloat("_Metallic", (float)d["metalico"]);
            if (d["clearcoat"] != null && m.HasProperty("_ClearCoatMask"))
            {
                m.EnableKeyword("_CLEARCOAT");
                m.SetFloat("_ClearCoatMask", (float)d["clearcoat"]);
                if (d["clearcoat_rugosidade"] != null && m.HasProperty("_ClearCoatSmoothness"))
                    m.SetFloat("_ClearCoatSmoothness", Mathf.Clamp01(1f - (float)d["clearcoat_rugosidade"]));
            }
            if (d["emissivo_linear"] is JArray em && em.Count >= 3 && m.HasProperty("_EmissionColor"))
            {
                m.EnableKeyword("_EMISSION");
                m.SetColor("_EmissionColor", new Color((float)em[0], (float)em[1], (float)em[2], 1f));
            }
        }

        private GloboInstancia CriarInstanciaGlobo(int slot)
        {
            var go = Instantiate(_globoMolde);
            go.name = $"Globo_{slot + 1}";
            go.SetActive(true);

            var inst = new GloboInstancia
            {
                Slot = slot,
                Raiz = go,
                Semente = SementeSlot(slot),
                SementeStr = SementeSlot(slot).ToString(CultureInfo.InvariantCulture),
                Tv2d = new Tv2dRenderer(_glifosTex),
            };

            foreach (var tr in go.GetComponentsInChildren<Transform>(true))
            {
                string n = tr.gameObject.name;
                if (Array.IndexOf(CenaDados.NosAnimados, n) >= 0)
                {
                    inst.Pecas[n] = tr;
                    inst.Originais[n] = new PoseLocal
                    {
                        Posicao = tr.localPosition,
                        Rotacao = tr.localRotation,
                        Escala = tr.localScale,
                    };
                }
                if (n.StartsWith("neon_", StringComparison.Ordinal))
                {
                    inst.NeonNos.Add(tr.gameObject);
                    NosNeonGlobo.Add(tr.gameObject);
                }
                if (n == "tv_mesa_tela" && tr.TryGetComponent<MeshRenderer>(out var mr))
                {
                    inst.TvTelas.Add(mr);
                }
            }
            return inst;
        }

        public ulong SementeSlot(int slot)
        {
            if (slot == 0 && _sementeCli > 0) return _sementeCli;
            if (Reproducao.Ativo && slot < Reproducao.Sementes.Count) return Reproducao.Sementes[slot];
            if (slot == 0) return (ulong)(PainelJson?["medida"]?["semente"] ?? 1);
            return Fisica != null ? Fisica.ReferenciaSemente(slot) : (ulong)(slot + 1);
        }

        public void SincronizarQuantidadeGlobos(int novoN, bool forcarIniciar = false)
        {
            novoN = Mathf.Clamp(novoN, 1, MaxGlobos);
            int antigoN = GlobosCena.Count;
            while (GlobosCena.Count < novoN)
            {
                int slot = GlobosCena.Count;
                var inst = CriarInstanciaGlobo(slot);
                GlobosCena.Add(inst);
                Fisica.IniciarSlot(slot, inst.Semente, 0.0);
            }
            while (GlobosCena.Count > novoN)
            {
                int slot = GlobosCena.Count - 1;
                var inst = GlobosCena[slot];
                GlobosCena.RemoveAt(slot);
                foreach (var no in inst.NeonNos) NosNeonGlobo.Remove(no);
                inst.Tv2d?.Dispose();
                Destroy(inst.Raiz);
                Fisica.EncerrarSlot(slot);
            }
            NGlobos = novoN;
            _totalBolasVisiveis = NGlobos * CenaDados.BolasPorGlobo;

            float metade = (NGlobos - 1) * 0.5f;
            for (int k = 0; k < NGlobos; k++)
            {
                // Espaçamento em X no espaço RH -> -X em Unity
                float xRh = (k - metade) * EspacamentoGlobosM;
                GlobosCena[k].Raiz.transform.position = CenaDados.ParaUnityPos(xRh, 0f, 0f);
                GlobosCena[k].QuadroAplicadoT = -1.0;
            }

            GloboFocado = Mathf.Min(GloboFocado, NGlobos - 1);
            if (!forcarIniciar && antigoN != NGlobos && Estado.Count > 0)
            {
                EfeitosEfetivos = EfeitosURP.Aplicar(this, Estado);
                if (GrupoGeral && (VistaNome == "geral_3_4" || VistaNome == "geral_frente"))
                    DefinirCameraPorNome(VistaNome);
            }
            Painel?.AtualizarGlobos();
            AtualizarTvsECam2();
        }

        public void AlterarQuantidadeGlobos(int delta)
        {
            if (Medida != null && Medida.Rodando) return;
            SincronizarQuantidadeGlobos(NGlobos + delta);
        }

        public Vector3 PosicaoGloboRH(int k)
        {
            float metade = (NGlobos - 1) * 0.5f;
            return new Vector3((k - metade) * EspacamentoGlobosM, 0f, 0f);
        }

        // -----------------------------------------------------------------------------------------
        // Presets e chaves do contrato v4
        // -----------------------------------------------------------------------------------------

        public List<JObject> ConfiguracoesVisiveis()
        {
            var res = new List<JObject>();
            var cfgs = PainelJson?["configuracoes"] as JArray;
            if (cfgs == null) return res;
            foreach (JObject c in cfgs)
            {
                var tem = c["tem"]?["unity"];
                if (tem != null && tem.Type == JTokenType.Boolean && (bool)tem)
                    res.Add(c);
            }
            return res;
        }

        public Dictionary<string, string> OpcoesDaUnity(JObject cfg)
        {
            var res = new Dictionary<string, string>();
            if (cfg["opcoes_por_engine"]?["unity"] is JObject pe)
            {
                foreach (var pr in pe.Properties()) res[pr.Name] = (string)pr.Value;
                return res;
            }
            if (cfg["opcoes"] is JObject op)
            {
                var opTem = cfg["opcoes_tem"] as JObject;
                foreach (var pr in op.Properties())
                {
                    var t = opTem?[pr.Name]?["unity"];
                    if (t == null || (t.Type == JTokenType.Boolean && (bool)t))
                        res[pr.Name] = (string)pr.Value;
                }
            }
            return res;
        }

        public void AplicarPreset(string id)
        {
            if (PainelJson?["presets"]?[id]?["valores"] is not JObject valores) return;
            string tema = (string)valores["tema"] ?? (Estado.TryGetValue("tema", out var ta) ? ta.ToString() : "escuro");
            if (tema == "padrao") tema = "escuro";

            foreach (var c in ConfiguracoesVisiveis())
            {
                string cid = (string)c["id"];
                string tipo = (string)c["tipo"];
                JToken v = valores[cid];

                if (v != null && v.ToString() == "melhor")
                {
                    Estado[cid] = (string)PainelJson?["aa_melhor"]?["unity"] ?? "taa";
                }
                else if (v != null && v.ToString() == "padrao")
                {
                    JToken pad = PadraoNoTema(c, tema);
                    if (pad != null)
                        Estado[cid] = ConverterToken(pad, tipo);
                    else if (tipo == "valor")
                        Estado[cid] = 1.0f;
                    else if (tipo == "escolha")
                    {
                        var ops = OpcoesDaUnity(c);
                        foreach (var k in ops.Keys) { Estado[cid] = k; break; }
                    }
                    else
                        Estado[cid] = false;
                }
                else if (v != null)
                {
                    Estado[cid] = ConverterToken(v, tipo);
                }
                else if (!Estado.ContainsKey(cid))
                {
                    if (tipo == "valor") Estado[cid] = (float)(c["padrao"] ?? 1f);
                    else if (tipo == "escolha")
                    {
                        var ops = OpcoesDaUnity(c);
                        foreach (var k in ops.Keys) { Estado[cid] = k; break; }
                    }
                    else Estado[cid] = false;
                }
            }

            PresetOrigem = id;
            Personalizado = false;
            EfeitosEfetivos = EfeitosURP.Aplicar(this, Estado);
            Painel?.AtualizarControles();
        }

        /// <summary>
        /// O padrão de uma configuração num tema: o ajuste da Unity (calibracao.unity.&lt;tema&gt;.ajuste), senão o
        /// padrao_por_tema do contrato, senão o padrao. null quando o contrato não dá nenhum.
        /// </summary>
        private JToken PadraoNoTema(JToken c, string tema)
        {
            var ajuste = PainelJson?["calibracao"]?["unity"]?[tema]?["ajuste"] as JObject;
            return ajuste?[(string)c["id"]] ?? c["padrao_por_tema"]?[tema] ?? c["padrao"];
        }

        /// <summary>
        /// Trocar o tema volta ao padrão do tema novo tudo o que o contrato dá por tema (exposição e rugosidade
        /// do piso), como o ConfigGrafica::alternar_tema do Bevy.
        /// </summary>
        private void VoltarAoPadraoDoTema(string tema)
        {
            foreach (var c in ConfiguracoesVisiveis())
            {
                if (c["padrao_por_tema"] == null) continue;
                JToken pad = PadraoNoTema(c, tema);
                if (pad != null) Estado[(string)c["id"]] = ConverterToken(pad, (string)c["tipo"]);
            }
        }

        private static object ConverterToken(JToken t, string tipo)
        {
            if (tipo == "liga") return t.Type == JTokenType.Boolean && (bool)t;
            if (tipo == "valor") return (float)t;
            return t.ToString();
        }

        private void AplicarEfeitosCli(string lista)
        {
            foreach (string par in lista.Split(',', StringSplitOptions.RemoveEmptyEntries))
            {
                int sep = par.IndexOf(':');
                if (sep <= 0) continue;
                string k = par.Substring(0, sep).Trim();
                string v = par.Substring(sep + 1).Trim();
                if (v == "1" || v.Equals("true", StringComparison.OrdinalIgnoreCase) || v.Equals("on", StringComparison.OrdinalIgnoreCase))
                    MudarChave(k, true);
                else if (v == "0" || v.Equals("false", StringComparison.OrdinalIgnoreCase) || v.Equals("off", StringComparison.OrdinalIgnoreCase))
                    MudarChave(k, false);
                else if (float.TryParse(v, NumberStyles.Float, CultureInfo.InvariantCulture, out float fv) && Estado.TryGetValue(k, out var ex) && ex is float)
                    MudarChave(k, fv);
                else
                    MudarChave(k, v);
            }
        }

        public void AtivarPersonalizado()
        {
            Personalizado = true;
            Painel?.AtualizarControles();
        }

        public void MudarChave(string id, object valor)
        {
            if (Estado.TryGetValue(id, out var atual) && Equals(atual, valor)) return;
            Estado[id] = valor;
            if (id == "tema") VoltarAoPadraoDoTema(valor?.ToString() ?? "escuro");
            Personalizado = true;
            EfeitosEfetivos = EfeitosURP.Aplicar(this, Estado);
            Painel?.AtualizarControles();
        }

        // -----------------------------------------------------------------------------------------
        // Câmeras (contrato v4: enquadramento fechado em globo_frontal e geral_movel)
        // -----------------------------------------------------------------------------------------

        public string NomeCameraAtual() => VistaNome;

        private static float FovParaGlobos(int n) => Mathf.Clamp(n, 1, MaxGlobos) switch
        {
            1 or 2 or 3 or 4 => 45f,
            5 => 51f,
            6 => 55f,
            _ => 58f,
        };

        public void DefinirCameraPorNome(string nome)
        {
            VistaNome = nome;
            _camMovelT = -1f;
            float meia = (NGlobos - 1) * 0.5f * EspacamentoGlobosM;
            Vector3 gPos = PosicaoGloboRH(GloboFocado);
            _camFov = FovParaGlobos(NGlobos);

            switch (nome)
            {
                case "geral_3_4":
                    GrupoGeral = true; _indiceNoGrupo = 0;
                    if (NGlobos <= 1)
                    {
                        _camAlvoRH = new Vector3(0f, 0.98f, 0.05f);
                        _camYaw = -0.35f; _camPitch = 0.10f; _camDistancia = 2.15f;
                    }
                    else
                    {
                        _camAlvoRH = new Vector3(0.28f * NGlobos * 0.25f, 1.00f, 0f);
                        _camYaw = -0.45f; _camPitch = 0.12f;
                        _camDistancia = Mathf.Clamp(2.15f + meia * 1.35f, 2.6f, 5.55f);
                    }
                    break;
                case "geral_frente":
                    GrupoGeral = true; _indiceNoGrupo = 1;
                    switch (Mathf.Clamp(NGlobos, 1, MaxGlobos))
                    {
                        case 1: _camAlvoRH = new Vector3(0f, 1.12f, -0.30f); _camYaw = -0.26f; _camPitch = 0.10f; _camDistancia = 3.85f; break;
                        case 2: _camAlvoRH = new Vector3(0.28f, 1.02f, 0f); _camYaw = 0f; _camPitch = 0.07f; _camDistancia = 3.05f; break;
                        case 3: _camAlvoRH = new Vector3(0.36f, 1.02f, 0f); _camYaw = 0f; _camPitch = 0.07f; _camDistancia = 3.90f; break;
                        case 4: _camAlvoRH = new Vector3(0.46f, 1.02f, 0f); _camYaw = 0f; _camPitch = 0.06f; _camDistancia = 4.70f; break;
                        case 5: _camAlvoRH = new Vector3(0.56f, 1.02f, 0f); _camYaw = 0f; _camPitch = 0.06f; _camDistancia = 5.25f; break;
                        case 6: _camAlvoRH = new Vector3(0.68f, 1.02f, 0f); _camYaw = 0f; _camPitch = 0.06f; _camDistancia = 5.56f; break;
                        default: _camAlvoRH = new Vector3(0.90f, 1.02f, 0f); _camYaw = 0f; _camPitch = 0.04f; _camDistancia = 5.50f; break;
                    }
                    break;
                case "geral_movel":
                    GrupoGeral = true; _indiceNoGrupo = 2;
                    _camMovelT = 0f;
                    _camFov = 45f;
                    AtualizarCameraMovel(0f);
                    Painel?.AtualizarBenchmark();
                    return;
                case "globo1_frontal":
                case "globo_frontal":
                    GrupoGeral = false; _indiceNoGrupo = 0;
                    if (nome == "globo1_frontal") GloboFocado = 0;
                    gPos = PosicaoGloboRH(GloboFocado);
                    _camAlvoRH = new Vector3(gPos.x, 0.84f, 0.05f);
                    _camYaw = 0f; _camPitch = 0.04f; _camDistancia = 2.40f; _camFov = 45f;
                    break;
                case "globo1_catraca":
                case "globo_catraca":
                    GrupoGeral = false; _indiceNoGrupo = 1;
                    if (nome == "globo1_catraca") GloboFocado = 0;
                    gPos = PosicaoGloboRH(GloboFocado);
                    _camAlvoRH = new Vector3(gPos.x, 0.80f, 0.14f);
                    _camYaw = 1.40f; _camPitch = 0.06f; _camDistancia = 0.72f; _camFov = 40f;
                    break;
                case "globo_3_4":
                    GrupoGeral = false; _indiceNoGrupo = 2;
                    gPos = PosicaoGloboRH(GloboFocado);
                    _camAlvoRH = new Vector3(gPos.x, 0.96f, 0.05f);
                    _camYaw = -0.35f; _camPitch = 0.10f; _camDistancia = 2.35f; _camFov = 42f;
                    break;
                default:
                    DefinirCameraPorNome("geral_3_4");
                    return;
            }
            SincronizarTransformCamera();
            Painel?.AtualizarGlobos();
        }

        public void FocarGlobo(int k)
        {
            if (k < 0 || k >= NGlobos) return;
            GloboFocado = k;
            GrupoGeral = false;
            _indiceNoGrupo = 0;
            DefinirCameraPorNome("globo_frontal");
        }

        public void ProximaCamera(int dir)
        {
            var lista = GrupoGeral ? GrupoGeralCams : GrupoGloboCams;
            _indiceNoGrupo = (_indiceNoGrupo + dir + lista.Length) % lista.Length;
            DefinirCameraPorNome(lista[_indiceNoGrupo]);
        }

        private void AtualizarCameraMovel(float dt)
        {
            _camMovelT += dt;
            float meiaLinha = Mathf.Max(0.6f, (NGlobos - 1) * 0.5f * EspacamentoGlobosM);
            float fase = (_camMovelT / 20f) * (Mathf.PI * 2f);
            float xRh = -meiaLinha * Mathf.Cos(fase);
            _camAlvoRH = new Vector3(xRh, 0.84f, 0f);
            _camYaw = -0.25f * Mathf.Sin(fase);
            _camPitch = 0.04f;
            _camDistancia = 2.40f;
            _camFov = 45f;
            SincronizarTransformCamera();
        }

        public float DistanciaFocoGloboAtivo()
        {
            if (CamPrincipal == null) return 2.5f;
            Vector3 alvoGloboU = CenaDados.ParaUnityPos(PosicaoGloboRH(GloboFocado) + new Vector3(0f, 1.05f, 0f));
            return Mathf.Max(0.4f, Vector3.Distance(CamPrincipal.transform.position, alvoGloboU));
        }

        private void SincronizarTransformCamera()
        {
            if (CamPrincipal == null) return;
            float cp = Mathf.Cos(_camPitch);
            Vector3 offsetRh = new(
                Mathf.Sin(_camYaw) * cp * _camDistancia,
                Mathf.Sin(_camPitch) * _camDistancia,
                Mathf.Cos(_camYaw) * cp * _camDistancia);
            Vector3 posRh = _camAlvoRH + offsetRh;
            bool comEstudio = EfeitosURP.Bool(Estado, "estudio", true);
            if (comEstudio)
            {
                float raioXz = Mathf.Sqrt(posRh.x * posRh.x + posRh.z * posRh.z);
                if (raioXz > 5.65f)
                {
                    float esc = 5.65f / raioXz;
                    posRh.x *= esc;
                    posRh.z *= esc;
                }
                posRh.y = Mathf.Clamp(posRh.y, 0.08f, 3.65f);
            }
            else
            {
                posRh.y = Mathf.Max(posRh.y, 0.08f);
            }
            CamPrincipal.transform.position = CenaDados.ParaUnityPos(posRh);
            CamPrincipal.transform.LookAt(CenaDados.ParaUnityPos(_camAlvoRH), Vector3.up);
            CamPrincipal.fieldOfView = _camFov;
            if (VolumeGlobal != null && VolumeGlobal.profile != null && VolumeGlobal.profile.TryGet<DepthOfField>(out var dof) && dof.mode.value == DepthOfFieldMode.Bokeh)
            {
                dof.focusDistance.Override(DistanciaFocoGloboAtivo());
            }
        }

        // -----------------------------------------------------------------------------------------
        // Controle do sorteio, medida, áudio e TVs/CAM 2
        // -----------------------------------------------------------------------------------------

        private void ComecarATocar()
        {
            _tocando = false;
            _esperandoBloco = true;
            _tocarInicioPendente = true;
            _conclusaoTocada = false;
            foreach (var g in GlobosCena)
            {
                g.SorteadoAnt = 0;
                g.EstadoAnt = -1;
            }
        }

        public void IniciarSorteio()
        {
            if (_tocando || _esperandoBloco) return;
            ComecarATocar();
        }

        public void Reiniciar()
        {
            Medida.Descartar();
            _tocando = false;
            Pausado = false;
            EscalaTempo = 1f;
            _tempoSimS = 0.0;
            _esperandoBloco = false;
            _tocarInicioPendente = false;
            _conclusaoTocada = false;
            Cam2CapturaAtiva = false;
            _cam2CaudaS = 0f;

            for (int k = 0; k < NGlobos; k++)
            {
                Fisica.ReiniciarSlot(k);
                var g = GlobosCena[k];
                g.SorteadoAnt = 0;
                g.EstadoAnt = -1;
                g.QuadroAplicadoT = -1.0;
                g.Capturando = false;
                g.CaudaS = 0f;
                g.Tv2d?.Atualizar(0, Color.white);
            }
            Painel?.AtualizarCam2();
            Painel?.AtualizarBenchmark();
            AtualizarTvsECam2();
        }

        public void Medir()
        {
            if (Reproducao.Ativo || _sementeCli > 0)
            {
                Reproducao.Ativo = false;
                _sementeCli = 0;
                for (int k = 0; k < NGlobos; k++)
                {
                    ulong sem = SementeSlot(k);
                    GlobosCena[k].Semente = sem;
                    GlobosCena[k].SementeStr = sem.ToString(CultureInfo.InvariantCulture);
                    Fisica.IniciarSlot(k, sem, 0.0);
                }
                Painel?.AtualizarGlobos();
            }
            Reiniciar();
            EscalaTempo = 1f;
            Pausado = false;
            ComecarATocar();
            Medida.Preparar(this);
            Painel?.AtualizarBenchmark();
        }

        public void AlternarPausar()
        {
            if (Medida.Rodando || !_tocando) return;
            Pausado = !Pausado;
        }

        public void AlternarCameraLenta()
        {
            if (Medida.Rodando) return;
            EscalaTempo = EscalaTempo < 0.5f ? 1f : 0.25f;
        }

        public void AlternarMusica()
        {
            MusicaAtiva = !MusicaAtiva;
#if UNITY_WEBGL && !UNITY_EDITOR
            FisicaNativa.e11_audio_configurar(MusicaAtiva ? 1 : 0, VolumeLinear);
#else
            if (_srcMusica != null)
            {
                _srcMusica.volume = MusicaAtiva ? VolumeLinear * 0.45f : 0f;
                if (MusicaAtiva && _srcMusica.clip != null && !_srcMusica.isPlaying) _srcMusica.Play();
            }
            if (_srcSfx != null) _srcSfx.volume = MusicaAtiva ? VolumeLinear : 0f;
#endif
            Painel?.AtualizarAudio();
        }

        public void AjustarVolume(float delta)
        {
            VolumeLinear = Mathf.Clamp(VolumeLinear + delta, 0f, 1f);
#if UNITY_WEBGL && !UNITY_EDITOR
            FisicaNativa.e11_audio_configurar(MusicaAtiva ? 1 : 0, VolumeLinear);
#else
            if (_srcMusica != null && MusicaAtiva) _srcMusica.volume = VolumeLinear * 0.45f;
            if (_srcSfx != null && MusicaAtiva) _srcSfx.volume = VolumeLinear;
#endif
        }

        private void TocarSfx(AudioClip clip)
        {
#if !UNITY_WEBGL || UNITY_EDITOR
            if (MusicaAtiva && _srcSfx != null && clip != null) _srcSfx.PlayOneShot(clip);
#endif
        }

        private void TocarSfxTipo(int tipo, AudioClip clipDesktop)
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            if (MusicaAtiva) FisicaNativa.e11_audio_tocar_sfx(tipo);
#else
            TocarSfx(clipDesktop);
#endif
        }

        public double TempoDoSorteio() => _tocando ? _tempoSimS : 0.0;
        public bool TemTvAtiva() => EfeitosURP.Bool(Estado, "tvs_mesa", true) && EfeitosURP.Bool(Estado, "camera_mesa", true);

        public string LocalPilulaTexto()
            => $"Local [L]: {Reproducao.Localidade} · {Reproducao.TemperaturaC:F0}°C · {Reproducao.UmidadePct:F0}% · {Reproducao.PressaoHpa:F0} hPa";

        public string SeloOrigemTexto()
            => Reproducao.Ativo ? $"Reproduzindo {Path.GetFileName(Reproducao.Arquivo)}" : (ModoReproduzir ? "Reproduzindo offline (padrão)" : $"Benchmark · Semente {SementeSlot(0)}");

        public (List<int> Confirmadas, int EmExibicao) BolasPlacarGlobo(int k)
        {
            var conf = new List<int>(6);
            int ex = 0;
            if (k < 0 || k >= GlobosCena.Count) return (conf, ex);
            var q = GlobosCena[k].Quadro;
            int qlen = GlobosCena[k].QuadroLen;
            if (q == null || qlen < CenaDados.QuadroBolas + CenaDados.BolasPorGlobo * 7) return (conf, ex);
            int nSort = Mathf.Clamp((int)q[7], 0, 6);
            for (int i = 0; i < nSort; i++)
            {
                int num = (int)q[8 + i];
                if (num <= 0 || num > CenaDados.BolasPorGlobo) continue;
                double yBola = q[CenaDados.QuadroBolas + (num - 1) * 7 + 1];
                if (yBola < 0.689) conf.Add(num);
                else ex = num;
            }
            return (conf, ex);
        }

        public List<int> SorteadosGlobo(int k)
        {
            var res = new List<int>(6);
            if (k < 0 || k >= GlobosCena.Count) return res;
            var q = GlobosCena[k].Quadro;
            if (q == null || GlobosCena[k].QuadroLen < 14) return res;
            int nSort = Mathf.Clamp((int)q[7], 0, 6);
            for (int i = 0; i < nSort; i++) res.Add((int)q[8 + i]);
            return res;
        }

        public int EstadoGlobo(int k)
        {
            if (k < 0 || k >= GlobosCena.Count || GlobosCena[k].Quadro == null || GlobosCena[k].QuadroLen < 2) return 0;
            return (int)GlobosCena[k].Quadro[1];
        }

        public void AtualizarTvsECam2()
        {
            if (_matTvAoVivo == null || _matTvDesligada == null) return;
            bool tvsOn = EfeitosURP.Bool(Estado, "tvs_mesa", true) && EfeitosURP.Bool(Estado, "estudio", true);
            bool camMesaOn = EfeitosURP.Bool(Estado, "camera_mesa", true);
            for (int k = 0; k < GlobosCena.Count; k++)
            {
                var inst = GlobosCena[k];
                Material mat = !tvsOn
                    ? _matTvDesligada
                    : (camMesaOn && (inst.Capturando || (Cam2PreviewManual && k == GloboFocado)) ? _matTvAoVivo : inst.Tv2d.Material);
                foreach (var mr in inst.TvTelas)
                    if (mr != null) mr.sharedMaterial = mat;
            }
        }

        public void IniciarAutoteste()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            Fisica.IniciarAutotesteWeb();
            return;
#else
            if (_autotesteRodando) return;
            _autotesteRodando = true;
            _autotesteFeitos = 0;
            _autotesteIguais = 0;
            _autotesteTotal = Fisica.ReferenciaQuantos();
            _autotesteDiverg = "";
            Task.Run(() =>
            {
                var div = new List<string>();
                for (int i = 0; i < _autotesteTotal; i++)
                {
                    ulong got = Fisica.RodarDigestReferencia(i);
                    string esp = Fisica.DigestEsperadoHex(i);
                    _autotesteFeitos = i + 1;
                    if (got.ToString("x16") == esp) _autotesteIguais++;
                    else div.Add($"#{i + 1}");
                }
                _autotesteDiverg = string.Join(", ", div);
                _autotesteRodando = false;
            });
#endif
        }

        public (bool Rodando, int Feitos, int Iguais, int Total, string Divergentes) EstadoAutoteste()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            return Fisica != null ? Fisica.EstadoAutotesteWeb() : (false, 0, 0, 0, "");
#else
            return (_autotesteRodando, _autotesteFeitos, _autotesteIguais, _autotesteTotal, _autotesteDiverg);
#endif
        }

        public void EnviarOuGravarMedida(string json, string preset, int nGlobos)
        {
            StartCoroutine(EnviarMedidaCoroutine(json, preset, nGlobos));
        }

        private IEnumerator EnviarMedidaCoroutine(string json, string preset, int nGlobos)
        {
            string url = $"{UrlServidor.TrimEnd('/')}/medida";
            bool enviouOk = false;
            string respTxt = "";
            string erroHttp = "";

            using (var req = new UnityWebRequest(url, "POST"))
            {
                byte[] body = Encoding.UTF8.GetBytes(json);
                req.uploadHandler = new UploadHandlerRaw(body);
                req.downloadHandler = new DownloadHandlerBuffer();
                req.SetRequestHeader("Content-Type", "application/json");
                req.timeout = 5;

                UnityWebRequestAsyncOperation op = null;
                try
                {
                    op = req.SendWebRequest();
                }
                catch (Exception ex)
                {
                    erroHttp = ex.Message;
                    Debug.LogWarning($"[E11] Falha ao iniciar POST {url}: {ex.Message}");
                }

                if (op != null)
                {
                    yield return op;
                    if (req.result == UnityWebRequest.Result.Success)
                    {
                        enviouOk = true;
                        respTxt = req.downloadHandler != null ? req.downloadHandler.text.Trim() : "";
                    }
                    else
                    {
                        string corpoErro = req.downloadHandler != null ? req.downloadHandler.text.Trim() : "";
                        erroHttp = $"{req.error} ({req.responseCode}) {corpoErro}".Trim();
                        Debug.LogWarning($"[E11] POST {url} falhou: {erroHttp}");
                    }
                }
            }

            if (enviouOk)
            {
                try
                {
                    var jo = JObject.Parse(respTxt);
                    string cam = (string)jo["caminho"] ?? respTxt;
                    Medida.Resultado += $"\ngravada em {cam}";
                }
                catch
                {
                    Medida.Resultado += $"\ngravada ({respTxt})";
                }
            }
            else
            {
                string msg = MedidaBenchmark.GravarFallbackCli(json, preset, nGlobos);
                Medida.Resultado += "\n" + msg;
                if (!string.IsNullOrEmpty(erroHttp))
                {
                    Medida.Resultado += $" ({erroHttp})";
                    Debug.LogWarning($"[E11] Fallback local usado: {msg} | motivo HTTP: {erroHttp}");
                }
            }
            Painel?.AtualizarBenchmark();
            if (Medida.SairAoFim) Application.Quit(0);
        }

        // -----------------------------------------------------------------------------------------
        // Loop principal (física, bolas 1 draw call, CAM 2, câmera, input, captura)
        // -----------------------------------------------------------------------------------------

        private bool TodosSlotsProntos()
        {
            for (int k = 0; k < NGlobos; k++)
                if (Fisica.ObterMetricasSlot(k).CalculadoS < BlocoInicialS)
                    return false;
            return NGlobos > 0;
        }

        private void Update()
        {
            if (!_pronto) return;

            ProcessarAtalhosECameraLivre(Time.unscaledDeltaTime);

            if (MarcaFisicaProntaMs == 0 && TodosSlotsProntos())
                MarcaFisicaProntaMs = _relogioApp.ElapsedMilliseconds;

            if (_esperandoBloco && TodosSlotsProntos())
            {
                _esperandoBloco = false;
                _tocando = true;
                _tempoSimS = 0.0;
                _inicioMedidaTick = Stopwatch.GetTimestamp();
                if (_tocarInicioPendente)
                {
                    _tocarInicioPendente = false;
                    TocarSfxTipo(0, _clipInicio);
                }
                if (Medida.Preparada) Medida.Comecar(this);
            }
            else if (_tocando)
            {
                if (Medida.Rodando)
                    _tempoSimS = (Stopwatch.GetTimestamp() - _inicioMedidaTick) / (double)Stopwatch.Frequency;
                else if (!Pausado)
                    _tempoSimS += Time.unscaledDeltaTime * EscalaTempo;
            }

            if (_camMovelT >= 0f) AtualizarCameraMovel(Time.unscaledDeltaTime);

            double t = TempoDoSorteio();
            long antesPonte = Stopwatch.GetTimestamp();
            for (int k = 0; k < NGlobos; k++)
            {
                var inst = GlobosCena[k];
                inst.Quadro = Fisica.QuadroEmSlot(k, t, out int qlen, _tocando);
                inst.QuadroLen = qlen;
                if (inst.Quadro != null && qlen >= CenaDados.QuadroBolas + CenaDados.BolasPorGlobo * 7 &&
                    (_tocando || Math.Abs(inst.QuadroAplicadoT - inst.Quadro[0]) > 1e-9))
                {
                    AplicarQuadroGlobo(inst, inst.Quadro);
                    inst.QuadroAplicadoT = inst.Quadro[0];
                }
            }
            double ponteUs = (Stopwatch.GetTimestamp() - antesPonte) * 1e6 / Stopwatch.Frequency;

            // Desenha todas as 60..420 bolas em 1 único draw call (Graphics.DrawMeshInstanced)
            if (_esferaMesh != null && _bolaMat != null && _totalBolasVisiveis > 0)
            {
                _bolaMpb.SetVectorArray("_BolaDado", _bolaDados);
                var castShadows = EfeitosURP.Bool(Estado, "sombras", false) ? ShadowCastingMode.On : ShadowCastingMode.Off;
                Graphics.DrawMeshInstanced(_esferaMesh, 0, _bolaMat, _bolaMatrizes, _totalBolasVisiveis, _bolaMpb, castShadows, true, 0, null);
            }

            AtualizarEventosSorteioECam2(Time.unscaledDeltaTime);

            _quadrosDesenhados++;
            if (MarcaPrimeiroQuadroMs == 0) MarcaPrimeiroQuadroMs = _relogioApp.ElapsedMilliseconds;

            Medida.Quadro(this, t, ponteUs);
            Painel?.Quadro(t, Time.unscaledDeltaTime);

            if (!string.IsNullOrEmpty(_capturaPath) && _quadrosDesenhados >= 40 && Time.realtimeSinceStartup >= 1.0f && TempoDoSorteio() >= _capturaEmS)
            {
                string destino = _capturaPath;
                _capturaPath = "";
                StartCoroutine(CapturarESairCoroutine(destino));
            }
        }

        private IEnumerator CapturarESairCoroutine(string destino)
        {
            yield return new WaitForEndOfFrame();
            string dir = Path.GetDirectoryName(destino);
            if (!string.IsNullOrEmpty(dir)) Directory.CreateDirectory(dir);
            ScreenCapture.CaptureScreenshot(destino);
            yield return new WaitForEndOfFrame();
            yield return new WaitForSecondsRealtime(0.15f);
            Debug.Log($"captura: {destino}");
            Application.Quit(0);
        }

        private void AplicarQuadroGlobo(GloboInstancia inst, double[] q)
        {
            CenaDados.AplicarPosesPecas(CenaJson, q, inst.Pecas, inst.Originais);
            int baseIdx = inst.Slot * CenaDados.BolasPorGlobo;
            Vector3 offRh = PosicaoGloboRH(inst.Slot);
            for (int k = 0; k < CenaDados.BolasPorGlobo; k++)
            {
                int i = CenaDados.QuadroBolas + k * 7;
                Vector3 posU = CenaDados.ParaUnityPos((float)q[i] + offRh.x, (float)q[i + 1], (float)q[i + 2]);
                Quaternion rotU = CenaDados.ParaUnityRot((float)q[i + 3], (float)q[i + 4], (float)q[i + 5], (float)q[i + 6]).normalized;
                _bolaMatrizes[baseIdx + k] = Matrix4x4.TRS(posU, rotU, Vector3.one);
            }
        }

        private void AtualizarEventosSorteioECam2(float dt)
        {
            bool houveCaptura = false;
            bool todosTerminaram = NGlobos > 0;
            bool algumCapturando = false;
            int globoCapturando = -1;
            bool mudouTvGlobo = false;

            for (int k = 0; k < NGlobos; k++)
            {
                var inst = GlobosCena[k];
                var q = inst.Quadro;
                if (q == null || inst.QuadroLen < 14)
                {
                    todosTerminaram = false;
                    continue;
                }
                int est = (int)q[1];
                int nSort = (int)q[7];
                if (nSort > inst.SorteadoAnt) houveCaptura = true;
                if (est != 8) todosTerminaram = false;
                bool capK = est == 4 || est == 5 || est == 6;
                if (capK)
                {
                    inst.CaudaS = 0.65f;
                    algumCapturando = true;
                    if (globoCapturando < 0) globoCapturando = k;
                }
                else
                {
                    inst.CaudaS = Mathf.Max(0f, inst.CaudaS - dt);
                }
                bool novoCapK = inst.CaudaS > 0f;
                if (novoCapK != inst.Capturando)
                {
                    inst.Capturando = novoCapK;
                    mudouTvGlobo = true;
                }
                int ultima = nSort > 0 ? (int)q[8 + Mathf.Clamp(nSort - 1, 0, 5)] : 0;
                inst.Tv2d?.Atualizar(ultima, ultima > 0 ? CorBolaSrgb(ultima) : Color.white);
                inst.SorteadoAnt = nSort;
                inst.EstadoAnt = est;
            }

            if (houveCaptura) TocarSfxTipo(1, _clipCaptura);
            if (todosTerminaram && _tocando && !_conclusaoTocada)
            {
                _conclusaoTocada = true;
                TocarSfxTipo(2, _clipConclusao);
            }

            if (algumCapturando) _cam2CaudaS = 0.65f;
            else _cam2CaudaS = Mathf.Max(0f, _cam2CaudaS - dt);

            bool novaCapAtiva = _cam2CaudaS > 0f;
            bool camMesaOn = EfeitosURP.Bool(Estado, "camera_mesa", true);
            bool novoCam2Ativa = camMesaOn && (Cam2PreviewManual || novaCapAtiva);
            bool mudouEstado = (novaCapAtiva != Cam2CapturaAtiva) || (novoCam2Ativa != Cam2Ativa) || mudouTvGlobo;

            Cam2CapturaAtiva = novaCapAtiva;
            Cam2Ativa = novoCam2Ativa;
            if (mudouEstado)
            {
                Painel?.AtualizarCam2();
                AtualizarTvsECam2();
            }

            bool renderizarCam2 = Cam2Ativa && Cam2 != null && (_quadrosDesenhados % 2 == 0 || mudouEstado);
            if (renderizarCam2)
            {
                int gAlvo = globoCapturando >= 0 ? globoCapturando : GloboFocado;
                Vector3 offRh = PosicaoGloboRH(gAlvo);
                Vector3 alvoDesRh = AlvoCatracaPipRH;
                _cam2AlvoSuaveRH = Vector3.Lerp(_cam2AlvoSuaveRH, alvoDesRh, Mathf.Clamp01(8f * dt));
                Vector3 dirRh = (_cam2AlvoSuaveRH - PivoCameraMesaRH).normalized;
                Vector3 posCam2Rh = offRh + PivoCameraMesaRH + dirRh * AvancoLentePipM;
                Cam2.transform.position = CenaDados.ParaUnityPos(posCam2Rh);
                Cam2.transform.LookAt(CenaDados.ParaUnityPos(offRh + _cam2AlvoSuaveRH), Vector3.up);
                _cam2RenderPendente = true;
            }
        }

        private IEnumerator LoopCam2PosQuadroCoroutine()
        {
            var fimQuadro = new WaitForEndOfFrame();
            while (true)
            {
                yield return fimQuadro;
                if (_cam2RenderPendente && Cam2 != null && _pronto)
                {
                    _cam2RenderPendente = false;
                    if (_esferaMesh != null && _bolaMat != null && _totalBolasVisiveis > 0)
                    {
                        Graphics.DrawMeshInstanced(_esferaMesh, 0, _bolaMat, _bolaMatrizes, _totalBolasVisiveis, _bolaMpb, ShadowCastingMode.Off, true, 0, Cam2);
                    }
                    Cam2.Render();
                }
            }
        }

        private void ProcessarToqueCameraLivre(bool travado)
        {
            if (travado || !EnhancedTouchSupport.enabled) { _pinchDistAnt = -1f; return; }
            var toques = Touch.activeTouches;
            if (toques.Count == 0 || (Painel != null && Painel.ToqueSobreUi()))
            {
                _pinchDistAnt = -1f;
                return;
            }
            bool mexeu = false;
            if (toques.Count == 1)
            {
                _pinchDistAnt = -1f;
                var t0 = toques[0];
                if (t0.phase == UnityEngine.InputSystem.TouchPhase.Moved && t0.delta.sqrMagnitude > 0.1f)
                {
                    _camYaw -= t0.delta.x * 0.0045f;
                    _camPitch = Mathf.Clamp(_camPitch + t0.delta.y * 0.0038f, -0.6f, 1.3f);
                    mexeu = true;
                }
            }
            else if (toques.Count >= 2)
            {
                Vector2 p0 = toques[0].screenPosition;
                Vector2 p1 = toques[1].screenPosition;
                float dist = Vector2.Distance(p0, p1);
                Vector2 medio = (p0 + p1) * 0.5f;
                if (_pinchDistAnt > 10f && dist > 10f)
                {
                    float razao = _pinchDistAnt / dist;
                    float maxDist = EfeitosURP.Bool(Estado, "estudio", true) ? 5.65f : 12.0f;
                    _camDistancia = Mathf.Clamp(_camDistancia * razao, 0.40f, maxDist);
                    Vector2 dPan = medio - _panMedioAnt;
                    float fp = 0.0012f * _camDistancia;
                    _camAlvoRH.x -= dPan.x * fp;
                    _camAlvoRH.y -= dPan.y * fp;
                    mexeu = true;
                }
                _pinchDistAnt = dist;
                _panMedioAnt = medio;
            }
            if (mexeu)
            {
                _camMovelT = -1f;
                SincronizarTransformCamera();
            }
        }

        private void ProcessarAtalhosECameraLivre(float dt)
        {
            bool travado = Medida != null && Medida.Rodando;
            ProcessarToqueCameraLivre(travado);

            var kb = Keyboard.current;
            var mouse = Mouse.current;
            if (kb == null) return;

            bool shift = kb.leftShiftKey.isPressed || kb.rightShiftKey.isPressed;

            if (kb.spaceKey.wasPressedThisFrame)
            {
                if (ModoReproduzir && !travado) IniciarSorteio();
                else Medir();
            }
            if (kb.rKey.wasPressedThisFrame) Reiniciar();
            if (kb.gKey.wasPressedThisFrame) Painel?.AlternarGaveta();
            if (kb.fKey.wasPressedThisFrame || kb.f9Key.wasPressedThisFrame) Painel?.AlternarDesempenho();
            if (kb.kKey.wasPressedThisFrame) Painel?.AlternarAtalhos();
            if (kb.iKey.wasPressedThisFrame) Painel?.AlternarInfo();
            if (kb.bKey.wasPressedThisFrame) Painel?.AlternarPlacar();
            if (kb.nKey.wasPressedThisFrame) Painel?.AlternarBenchmark();
            if (kb.hKey.wasPressedThisFrame || kb.f10Key.wasPressedThisFrame) Painel?.AlternarOcultarTodaUi();
            if (kb.escapeKey.wasPressedThisFrame) Painel?.FecharPainelAberto();
            if (kb.mKey.wasPressedThisFrame) AlternarMusica();
            if (kb.minusKey.wasPressedThisFrame || kb.numpadMinusKey.wasPressedThisFrame) AjustarVolume(-0.1f);
            if (kb.equalsKey.wasPressedThisFrame || kb.numpadPlusKey.wasPressedThisFrame) AjustarVolume(0.1f);
            if (kb.vKey.wasPressedThisFrame)
            {
                Cam2PreviewManual = !Cam2PreviewManual;
                Painel?.AtualizarCam2();
                AtualizarTvsECam2();
            }

            if (!travado)
            {
                if (kb.digit1Key.wasPressedThisFrame) AplicarPreset("minima");
                if (kb.digit2Key.wasPressedThisFrame) AplicarPreset("media");
                if (kb.digit3Key.wasPressedThisFrame) AplicarPreset("alta");
                if (kb.pKey.wasPressedThisFrame) AlternarPausar();
                if (kb.cKey.wasPressedThisFrame) AlternarCameraLenta();
                if (kb.qKey.wasPressedThisFrame) AlterarQuantidadeGlobos(1);
                if (kb.eKey.wasPressedThisFrame) AlterarQuantidadeGlobos(-1);
                if (kb.tKey.wasPressedThisFrame)
                    MudarChave("tema", EfeitosURP.Str(Estado, "tema", "escuro") == "escuro" ? "claro" : "escuro");
                if (kb.digit0Key.wasPressedThisFrame)
                {
                    GrupoGeral = true;
                    _indiceNoGrupo = 0;
                    DefinirCameraPorNome(GrupoGeralCams[0]);
                }
                if (kb.xKey.wasPressedThisFrame) ProximaCamera(shift ? -1 : 1);
                if (kb.f1Key.wasPressedThisFrame) FocarGlobo(0);
                if (kb.f2Key.wasPressedThisFrame) FocarGlobo(1);
                if (kb.f3Key.wasPressedThisFrame) FocarGlobo(2);
                if (kb.f4Key.wasPressedThisFrame) FocarGlobo(3);
                if (kb.f5Key.wasPressedThisFrame) FocarGlobo(4);
                if (kb.f6Key.wasPressedThisFrame) FocarGlobo(5);
                if (kb.f7Key.wasPressedThisFrame) FocarGlobo(6);

                // Câmera livre (A/D, setas, mouse direito/meio/roda) — bloqueada sobre a gaveta [G]
                bool mexeu = false;
                if (kb.aKey.isPressed) { _camYaw -= 1.2f * dt; mexeu = true; }
                if (kb.dKey.isPressed) { _camYaw += 1.2f * dt; mexeu = true; }
                float panVel = 0.9f * _camDistancia * dt;
                if (kb.leftArrowKey.isPressed) { _camAlvoRH.x -= panVel; mexeu = true; }
                if (kb.rightArrowKey.isPressed) { _camAlvoRH.x += panVel; mexeu = true; }
                if (kb.upArrowKey.isPressed) { _camAlvoRH.y += panVel; mexeu = true; }
                if (kb.downArrowKey.isPressed) { _camAlvoRH.y -= panVel; mexeu = true; }

                if (mouse != null && (Painel == null || !Painel.MouseSobreGaveta()))
                {
                    Vector2 delta = mouse.delta.ReadValue();
                    if (mouse.rightButton.isPressed && delta.sqrMagnitude > 0f)
                    {
                        _camYaw -= delta.x * 0.005f;
                        _camPitch = Mathf.Clamp(_camPitch + delta.y * 0.004f, -0.6f, 1.3f);
                        mexeu = true;
                    }
                    else if (mouse.middleButton.isPressed && delta.sqrMagnitude > 0f)
                    {
                        float fp = 0.0015f * _camDistancia;
                        _camAlvoRH.x -= delta.x * fp;
                        _camAlvoRH.y -= delta.y * fp;
                        mexeu = true;
                    }
                    float scroll = mouse.scroll.ReadValue().y;
                    if (Mathf.Abs(scroll) > 0.01f)
                    {
                        float maxDist = EfeitosURP.Bool(Estado, "estudio", true) ? 5.65f : 12.0f;
                        _camDistancia = Mathf.Clamp(_camDistancia * (scroll > 0 ? 0.9f : 1.1f), 0.40f, maxDist);
                        mexeu = true;
                    }
                }
                if (mexeu)
                {
                    _camMovelT = -1f;
                    SincronizarTransformCamera();
                }
            }
        }

        private void MontarPainelUi()
        {
            if (UiDocumentRef == null) UiDocumentRef = FindFirstObjectByType<UIDocument>();
            if (UiDocumentRef == null) return;
            Painel = gameObject.AddComponent<PainelController>();
            Painel.Montar(this, UiDocumentRef);
        }

        private void OnDestroy()
        {
            foreach (var g in GlobosCena) g.Tv2d?.Dispose();
            if (Cam2Rt != null) { Cam2Rt.Release(); Destroy(Cam2Rt); }
            Medida?.Dispose();
            Fisica?.Dispose();
        }
    }
}
