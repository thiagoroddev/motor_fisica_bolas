using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using Unity.Profiling;
using UnityEngine;
using UnityEngine.Networking;

namespace E11Benchmark
{
    /// <summary>
    /// Medição oficial de 70 s do benchmark (esquema v1, contrato v4):
    /// roteiro fixo das 5 câmeras, métricas via ProfilerRecorder + FrameTimingManager,
    /// resumo total e por câmera, envio POST /medida e fallback local via registro.mjs.
    /// </summary>
    public sealed class MedidaBenchmark : IDisposable
    {
        public bool Preparada;
        public bool Rodando;
        public bool SairAoFim;
        public float RoteiroS = 70f;
        public float TrocaCameraS = 10f;
        public string Resultado = "";

        private readonly List<double> _serieMs = new(16384);
        private readonly Dictionary<string, List<double>> _porCamera = new();
        private readonly List<double> _ponteUs = new(16384);
        private readonly List<double> _drawCalls = new(16384);
        private readonly List<double> _triangulos = new(16384);
        private readonly List<double> _gpuMs = new(16384);
        private readonly List<double> _cpuMs = new(16384);
        private readonly FrameTiming[] _timings = new FrameTiming[1];

        private ProfilerRecorder _recDrawCalls;
        private ProfilerRecorder _recTriangles;
        private ProfilerRecorder _recMemTotal;

        private long _ultimoTick;
        private int _cameraIdx = -1;
        private string _inicioIso = "";
        private string[] _cameras = { "geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel" };
        private double _picoMemMb;

        public MedidaBenchmark()
        {
            _recDrawCalls = ProfilerRecorder.StartNew(ProfilerCategory.Render, "Draw Calls Count");
            _recTriangles = ProfilerRecorder.StartNew(ProfilerCategory.Render, "Triangles Count");
            _recMemTotal = ProfilerRecorder.StartNew(ProfilerCategory.Memory, "System Used Memory");
        }

        public long DrawCallsAtuais => _recDrawCalls.Valid ? _recDrawCalls.LastValue : 0;
        public long TriangulosAtuais => _recTriangles.Valid ? _recTriangles.LastValue : 0;

        public void Preparar(PrincipalSorteio p)
        {
            var med = p.PainelJson?["medida"] as JObject;
            RoteiroS = med?["roteiro_s"] != null ? (float)med["roteiro_s"] : 70f;
            TrocaCameraS = med?["troca_camera_s"] != null ? (float)med["troca_camera_s"] : 10f;
            if (med?["cameras"] is JArray cams && cams.Count > 0)
            {
                _cameras = cams.Select(c => (string)c).ToArray();
            }
            Preparada = true;
            Rodando = false;
            Resultado = "";
        }

        public void Comecar(PrincipalSorteio p)
        {
            Preparada = false;
            Rodando = true;
            _serieMs.Clear();
            _porCamera.Clear();
            _ponteUs.Clear();
            _drawCalls.Clear();
            _triangulos.Clear();
            _gpuMs.Clear();
            _cpuMs.Clear();
            _picoMemMb = 0;
            _cameraIdx = -1;
            _inicioIso = DateTime.UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ");
            _ultimoTick = Stopwatch.GetTimestamp();
            AplicarCamera(p, 0f);
        }

        public void Descartar()
        {
            Preparada = false;
            Rodando = false;
            _serieMs.Clear();
            _porCamera.Clear();
        }

        public void Quadro(PrincipalSorteio p, double tSimS, double ponteUs)
        {
            if (!Rodando) return;
            long agora = Stopwatch.GetTimestamp();
            double dtMs = (agora - _ultimoTick) * 1000.0 / Stopwatch.Frequency;
            _ultimoTick = agora;

            string camNome = p.NomeCameraAtual();
            _serieMs.Add(Math.Round(dtMs, 2));
            if (!_porCamera.TryGetValue(camNome, out var listaCam))
            {
                listaCam = new List<double>(2048);
                _porCamera[camNome] = listaCam;
            }
            listaCam.Add(Math.Round(dtMs, 2));
            _ponteUs.Add(ponteUs);

            if (_recDrawCalls.Valid) _drawCalls.Add(_recDrawCalls.LastValue);
            if (_recTriangles.Valid) _triangulos.Add(_recTriangles.LastValue);
            if (_recMemTotal.Valid) _picoMemMb = Math.Max(_picoMemMb, _recMemTotal.LastValue / (1024.0 * 1024.0));

            FrameTimingManager.CaptureFrameTimings();
            if (FrameTimingManager.GetLatestTimings(1, _timings) > 0)
            {
                if (_timings[0].gpuFrameTime > 0) _gpuMs.Add(_timings[0].gpuFrameTime);
                if (_timings[0].cpuRenderThreadFrameTime > 0) _cpuMs.Add(_timings[0].cpuRenderThreadFrameTime);
            }

            if (tSimS >= RoteiroS)
            {
                Finalizar(p);
                return;
            }
            AplicarCamera(p, (float)tSimS);
        }

        private void AplicarCamera(PrincipalSorteio p, float tSimS)
        {
            int idx = Mathf.FloorToInt(tSimS / Mathf.Max(1f, TrocaCameraS)) % _cameras.Length;
            if (idx != _cameraIdx)
            {
                _cameraIdx = idx;
                p.DefinirCameraPorNome(_cameras[idx]);
            }
        }

        private void Finalizar(PrincipalSorteio p)
        {
            Rodando = false;
            var reg = MontarRegistro(p);
            string json = reg.ToString(Formatting.Indented);

            var tot = (JObject)reg["quadros"]["total"];
            double fps = (double)tot["fps_medio"];
            double low1 = (double)tot["fps_1pct_baixo"];
            double pior = (double)tot["pior_quadro_ms"];
            double rFis = (double)reg["fisica"]["r"];
            bool digOk = TodosDigestsOk(reg);
            string presetNome = p.Personalizado ? "Personalizado" : p.PresetOrigem.ToUpperInvariant();
            Resultado = $"{presetNome} · {fps:F1} FPS (1% baixo {low1:F1}, pior {pior:F2} ms) · r {rFis:F3} · {(digOk ? "digest ok" : "digest pendente")}";

            p.EnviarOuGravarMedida(json, p.PresetOrigem, p.NGlobos);
        }

        private static bool TodosDigestsOk(JObject reg)
        {
            var globs = reg["fisica"]?["globos"] as JArray;
            if (globs == null || globs.Count == 0) return false;
            foreach (JObject g in globs)
            {
                string d = (string)g["digest"];
                string esp = (string)g["digest_esperado"];
                if (string.IsNullOrEmpty(d) || d != esp) return false;
            }
            return true;
        }

        private JObject MontarRegistro(PrincipalSorteio p)
        {
            var ind = EfeitosURP.Indisponiveis(p.Plataforma);
            var pedidos = new JObject();
            var efetivos = new JObject();
            foreach (var kv in p.Estado) pedidos[kv.Key] = JToken.FromObject(kv.Value);
            foreach (var kv in p.EfeitosEfetivos) efetivos[kv.Key] = JToken.FromObject(kv.Value);
            var indObj = new JObject();
            foreach (var kv in ind) indObj[kv.Key] = kv.Value;

            // Física multi-globo: tempo de parede paralelo (max_k) + soma CPU em extra
            double maxCustoS = 0, somaCustoS = 0, minCalcS = double.MaxValue, totalEsperas = 0;
            var globosArr = new JArray();
            for (int k = 0; k < p.NGlobos; k++)
            {
                var mk = p.Fisica.ObterMetricasSlot(k);
                maxCustoS = Math.Max(maxCustoS, mk.CustoS);
                somaCustoS += mk.CustoS;
                minCalcS = Math.Min(minCalcS, mk.CalculadoS);
                totalEsperas += mk.Esperas;
                string dig = p.Fisica.DigestFinalHex(k);
                string esp = p.Fisica.DigestEsperadoHex(k);
                var nums = new JArray();
                foreach (var n in p.SorteadosGlobo(k)) nums.Add(n);
                globosArr.Add(new JObject
                {
                    ["semente"] = p.SementeSlot(k),
                    ["digest"] = string.IsNullOrEmpty(dig) ? null : dig,
                    ["digest_esperado"] = esp,
                    ["numeros"] = nums,
                    ["rpm"] = null,
                });
            }
            if (minCalcS == double.MaxValue) minCalcS = 0;
            double rParalelo = minCalcS > 0 ? maxCustoS / minCalcS : 0;
            int passos = (int)Math.Round(minCalcS * p.PassoHz);
            double msPorPasso = passos > 0 ? (maxCustoS * 1000.0) / passos : 0;

            var porCamObj = new JObject();
            foreach (var kv in _porCamera)
            {
                if (kv.Value.Count > 0) porCamObj[kv.Key] = ResumirSerie(kv.Value);
            }

            var ausentes = new JObject
            {
                ["aparelho.termico.estado"] = "Unity Linux não expõe estado térmico do sistema",
                ["aparelho.termico.temperatura_inicio_c"] = "Unity Linux não expõe temperatura do sistema",
                ["aparelho.termico.temperatura_fim_c"] = "Unity Linux não expõe temperatura do sistema",
                ["carregamento.pacote_bytes"] = "Player nativo solto em pasta",
                ["fisica.ms_por_passo.pico"] = "nucleo_nativo soma o custo na thread própria sem pico por passo",
                ["memoria.js_heap_mb"] = "só existe na web",
            };
            if (_gpuMs.Count == 0) ausentes["render.gpu_ms"] = "FrameTimingManager.gpuFrameTime retornou 0 neste driver";
            if (_cpuMs.Count == 0) ausentes["render.cpu_ms"] = "FrameTimingManager.cpuRenderThreadFrameTime retornou 0";

            double hz = Screen.currentResolution.refreshRateRatio.value;
            int drawW = Screen.width;
            int drawH = Screen.height;
            float rScale = UnityEngine.Rendering.Universal.UniversalRenderPipeline.asset != null
                ? UnityEngine.Rendering.Universal.UniversalRenderPipeline.asset.renderScale
                : 1f;

            return new JObject
            {
                ["versao_esquema"] = 1,
                ["identificacao"] = new JObject
                {
                    ["engine"] = "unity",
                    ["versao_engine"] = Application.unityVersion,
                    ["plataforma"] = p.Plataforma,
                    ["renderizador"] = "urp_forward_plus",
                    ["linguagem"] = "C#",
                    ["navegador"] = null,
                    ["inicio"] = _inicioIso,
                    ["tarefa"] = "TASK-SPIKE-025",
                },
                ["aparelho"] = new JObject
                {
                    ["modelo"] = SystemInfo.deviceModel,
                    ["so"] = SystemInfo.operatingSystem,
                    ["cpu"] = SystemInfo.processorType,
                    ["nucleos"] = SystemInfo.processorCount,
                    ["ram_gb"] = Math.Round(SystemInfo.systemMemorySize / 1024.0, 1),
                    ["gpu"] = SystemInfo.graphicsDeviceName,
                    ["driver"] = SystemInfo.graphicsDeviceVersion,
                    ["tela"] = new JArray(Display.main.systemWidth, Display.main.systemHeight),
                    ["resolucao_desenho"] = new JArray((int)Math.Round(drawW * rScale), (int)Math.Round(drawH * rScale)),
                    ["atualizacao_hz"] = Math.Round(hz, 1),
                    ["densidade_dpi"] = Screen.dpi > 0 ? Math.Round(Screen.dpi, 1) : 96,
                    ["orientacao"] = drawW >= drawH ? "paisagem" : "retrato",
                    ["termico"] = new JObject
                    {
                        ["estado"] = null,
                        ["temperatura_inicio_c"] = null,
                        ["temperatura_fim_c"] = null,
                    },
                },
                ["configuracao"] = new JObject
                {
                    ["versao_contrato"] = 4,
                    ["preset"] = p.PresetOrigem,
                    ["personalizado"] = p.Personalizado,
                    ["vsync"] = QualitySettings.vSyncCount > 0,
                    ["escala_resolucao"] = Math.Round(rScale, 3),
                    ["efeitos_pedidos"] = pedidos,
                    ["efeitos_efetivos"] = efetivos,
                    ["indisponiveis"] = indObj,
                    ["carga"] = new JObject
                    {
                        ["globos"] = p.NGlobos,
                        ["tvs"] = p.TemTvAtiva(),
                        ["placar"] = true,
                        ["som"] = p.MusicaAtiva,
                    },
                },
                ["carregamento"] = new JObject
                {
                    ["pacote_bytes"] = null,
                    ["marcas_ms"] = new JObject
                    {
                        ["engine_pronta"] = p.MarcaEngineProntaMs,
                        ["modelos_carregados"] = p.MarcaModelosMs,
                        ["fisica_pronta"] = p.MarcaFisicaProntaMs,
                        ["primeiro_quadro"] = p.MarcaPrimeiroQuadroMs,
                    },
                },
                ["quadros"] = new JObject
                {
                    ["roteiro_s"] = RoteiroS,
                    ["total"] = ResumirSerie(_serieMs),
                    ["por_camera"] = porCamObj,
                    ["serie_ms"] = new JArray(_serieMs),
                },
                ["fisica"] = new JObject
                {
                    ["passo_hz"] = p.PassoHz,
                    ["subpassos"] = p.Subpassos,
                    ["passos"] = passos,
                    ["subpassos_total"] = passos * p.Subpassos,
                    ["calculado_s"] = Math.Round(minCalcS, 3),
                    ["custo_s"] = Math.Round(maxCustoS, 3),
                    ["r"] = Math.Round(rParalelo, 4),
                    ["esperas"] = (int)totalEsperas,
                    ["ms_por_passo"] = new JObject
                    {
                        ["medio"] = Math.Round(msPorPasso, 4),
                        ["pico"] = null,
                    },
                    ["passos_por_quadro"] = new JObject
                    {
                        ["medio"] = _serieMs.Count > 0 ? Math.Round((double)passos / _serieMs.Count, 2) : 0,
                        ["pico"] = _serieMs.Count > 0 ? Math.Round(_serieMs.Max() * p.PassoHz / 1000.0, 2) : 0,
                    },
                    ["globos"] = globosArr,
                },
                ["ponte"] = new JObject
                {
                    ["tipo"] = "ffi",
                    ["chamadas"] = _ponteUs.Count,
                    ["us_medio"] = _ponteUs.Count > 0 ? Math.Round(_ponteUs.Average(), 2) : 0,
                    ["us_pior"] = _ponteUs.Count > 0 ? Math.Round(_ponteUs.Max(), 2) : 0,
                },
                ["render"] = new JObject
                {
                    ["draw_calls"] = MediaPico(_drawCalls, 1),
                    ["triangulos"] = MediaPico(_triangulos, 0),
                    ["gpu_ms"] = _gpuMs.Count > 0 ? MediaPico(_gpuMs, 2) : null,
                    ["cpu_ms"] = _cpuMs.Count > 0 ? MediaPico(_cpuMs, 2) : null,
                },
                ["memoria"] = new JObject
                {
                    ["pico_processo_mb"] = _picoMemMb > 0 ? Math.Round(_picoMemMb, 1) : Math.Round(GC.GetTotalMemory(false) / (1024.0 * 1024.0), 1),
                    ["video_mb"] = Math.Round((double)SystemInfo.graphicsMemorySize, 1),
                    ["js_heap_mb"] = null,
                },
                ["ausentes"] = ausentes,
                ["extra"] = new JObject
                {
                    ["custo_cpu_soma_s"] = Math.Round(somaCustoS, 3),
                    ["urp_versao"] = "17.7.0",
                },
            };
        }

        private static JObject MediaPico(List<double> v, int casas)
        {
            if (v.Count == 0) return new JObject { ["medio"] = null, ["pico"] = null };
            return new JObject
            {
                ["medio"] = Math.Round(v.Average(), casas),
                ["pico"] = Math.Round(v.Max(), casas),
            };
        }

        private static JObject ResumirSerie(List<double> ms)
        {
            int n = ms.Count;
            if (n == 0)
            {
                return new JObject
                {
                    ["quadros"] = 0, ["segundos"] = 0, ["fps_medio"] = 0, ["mediana_ms"] = 0,
                    ["fps_1pct_baixo"] = 0, ["fps_01pct_baixo"] = 0, ["fps_minimo_5s"] = 0,
                    ["pior_quadro_ms"] = 0, ["engasgos_16ms"] = 0, ["engasgos_33ms"] = 0,
                };
            }
            double somaMs = ms.Sum();
            double seg = somaMs / 1000.0;
            var ord = ms.OrderBy(x => x).ToList();
            double mediana = ord[n / 2];
            double pior = ord[n - 1];
            double p99 = ord[Math.Min(n - 1, (int)Math.Floor(n * 0.99))];
            double p999 = ord[Math.Min(n - 1, (int)Math.Floor(n * 0.999))];
            int eng16 = ms.Count(x => x > 16.67);
            int eng33 = ms.Count(x => x > 33.33);

            // Janela deslizante de 5 s para fps_minimo_5s
            double minFps5s = seg > 0 ? n / seg : 0;
            double acc = 0;
            int ini = 0;
            for (int fim = 0; fim < n; fim++)
            {
                acc += ms[fim];
                while (acc >= 5000.0 && ini <= fim)
                {
                    double fpsJan = (fim - ini + 1) / (acc / 1000.0);
                    if (fpsJan < minFps5s) minFps5s = fpsJan;
                    acc -= ms[ini++];
                }
            }

            return new JObject
            {
                ["quadros"] = n,
                ["segundos"] = Math.Round(seg, 2),
                ["fps_medio"] = seg > 0 ? Math.Round(n / seg, 1) : 0,
                ["mediana_ms"] = Math.Round(mediana, 2),
                ["fps_1pct_baixo"] = p99 > 0 ? Math.Round(1000.0 / p99, 1) : 0,
                ["fps_01pct_baixo"] = p999 > 0 ? Math.Round(1000.0 / p999, 1) : 0,
                ["fps_minimo_5s"] = Math.Round(minFps5s, 1),
                ["pior_quadro_ms"] = Math.Round(pior, 2),
                ["engasgos_16ms"] = eng16,
                ["engasgos_33ms"] = eng33,
            };
        }

        public static string GravarFallbackCli(string json, string preset, int nGlobos)
        {
            string tmp = Path.Combine(Path.GetTempPath(), $"e11-unity-{preset}-g{nGlobos}-{DateTime.UtcNow:yyyyMMddHHmmss}.json");
            File.WriteAllText(tmp, json, Encoding.UTF8);

            // Procura benchmark/registro.mjs subindo até 7 níveis.
            string regScript = AcharArquivoRepo("benchmark/registro.mjs");
            if (!string.IsNullOrEmpty(regScript))
            {
                try
                {
                    var psi = new ProcessStartInfo("node", $"\"{regScript}\" gravar \"{tmp}\"")
                    {
                        UseShellExecute = false,
                        RedirectStandardOutput = true,
                        RedirectStandardError = true,
                        CreateNoWindow = true,
                    };
                    using var proc = Process.Start(psi);
                    string stdout = proc.StandardOutput.ReadToEnd().Trim();
                    proc.WaitForExit(10000);
                    if (proc.ExitCode == 0 && !string.IsNullOrEmpty(stdout))
                    {
                        try { File.Delete(tmp); } catch { }
                        return $"gravada em {stdout}";
                    }
                }
                catch { }
            }
            return $"sem servidor: ficou em {tmp}";
        }

        public static string AcharArquivoRepo(string relativo)
        {
            var bases = new[] { Application.dataPath, AppContext.BaseDirectory, Directory.GetCurrentDirectory() };
            foreach (var b in bases)
            {
                if (string.IsNullOrEmpty(b)) continue;
                var dir = new DirectoryInfo(b);
                for (int i = 0; i < 8 && dir != null; i++, dir = dir.Parent)
                {
                    string cand = Path.Combine(dir.FullName, relativo);
                    if (File.Exists(cand)) return cand;
                }
            }
            return "";
        }

        public void Dispose()
        {
            if (_recDrawCalls.Valid) _recDrawCalls.Dispose();
            if (_recTriangles.Valid) _recTriangles.Dispose();
            if (_recMemTotal.Valid) _recMemTotal.Dispose();
        }
    }
}
