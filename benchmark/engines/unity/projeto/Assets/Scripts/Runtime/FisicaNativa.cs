using System;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using UnityEngine;

namespace E11Benchmark
{
    public struct MetricasSlot
    {
        public double CalculadoS;
        public double CustoS;
        public double R;
        public double Quadros;
        public double Esperas;
        public bool Fim;
        public int Bolas;
        public int QuadroLen;
    }

    /// <summary>
    /// Ponte da física determinística Rust:
    /// - Desktop/Android: P/Invoke direta para libnucleo_nativo (C-ABI multi-globo).
    /// - Web (WebGL/WebGPU): .jslib -> pool de 1..7 Web Workers executando fisica_web.wasm.
    /// Zero alocação por quadro (buffers reutilizáveis por slot).
    /// </summary>
    public sealed class FisicaNativa : IDisposable
    {
#if UNITY_WEBGL && !UNITY_EDITOR
        [DllImport("__Internal")] private static extern void e11_fisica_iniciar_info();
        [DllImport("__Internal")] private static extern int e11_fisica_info_pronta();
        [DllImport("__Internal")] private static extern int e11_fisica_iniciar_slot(int slot, string sementeStr, double rpm);
        [DllImport("__Internal")] private static extern int e11_fisica_reiniciar_slot(int slot);
        [DllImport("__Internal")] private static extern void e11_fisica_encerrar_slot(int slot);
        [DllImport("__Internal")] private static extern void e11_fisica_encerrar_todos();
        [DllImport("__Internal")] private static extern int e11_fisica_quadro_len_slot(int slot);
        [DllImport("__Internal")] private static extern int e11_fisica_quadro_em_slot(int slot, double tS, [Out] double[] destino, int maxLen, int contarEspera);
        [DllImport("__Internal")] private static extern int e11_fisica_metricas_slot(int slot, [Out] double[] destino, int maxLen);
        [DllImport("__Internal")] private static extern string e11_fisica_digest_final_slot(int slot);
        [DllImport("__Internal")] private static extern int e11_fisica_referencia_quantos();
        [DllImport("__Internal")] private static extern string e11_fisica_referencia_semente(int i);
        [DllImport("__Internal")] private static extern string e11_fisica_referencia_esperado(int i);
        [DllImport("__Internal")] private static extern int e11_fisica_autoteste_iniciar();
        [DllImport("__Internal")] private static extern void e11_fisica_autoteste_estado([Out] int[] destino4);
        [DllImport("__Internal")] private static extern string e11_fisica_autoteste_diverg();

        [DllImport("__Internal")] public static extern string e11_web_user_agent();
        [DllImport("__Internal")] public static extern string e11_web_origin();
        [DllImport("__Internal")] public static extern int e11_web_pacote_bytes();
        [DllImport("__Internal")] public static extern double e11_web_js_heap_mb();
        [DllImport("__Internal")] public static extern double e11_web_device_memory_gb();
        [DllImport("__Internal")] public static extern int e11_web_screen_width();
        [DllImport("__Internal")] public static extern int e11_web_screen_height();
        [DllImport("__Internal")] public static extern double e11_web_dpr();
        [DllImport("__Internal")] public static extern void e11_web_marcar_pronto(string renderizador);
        [DllImport("__Internal")] public static extern void e11_audio_iniciar(int musicaAtiva, float volumeLinear);
        [DllImport("__Internal")] public static extern void e11_audio_configurar(int musicaAtiva, float volumeLinear);
        [DllImport("__Internal")] public static extern void e11_audio_tocar_sfx(int tipo);
        [DllImport("__Internal")] public static extern void e11_audio_encerrar();

        private readonly int[] _autoBuf = new int[4];
#else
        private const string Lib = "nucleo_nativo";

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern uint nn_iniciar_slot(uint slot, ulong semente, double rpm);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern uint nn_reiniciar_slot(uint slot);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern void nn_encerrar_slot(uint slot);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern void nn_encerrar_todos();

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern uint nn_quadro_len_slot(uint slot);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern IntPtr nn_quadro_em_slot(uint slot, double tS);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern uint nn_metricas_slot(uint slot, [Out] double[] destino, uint n);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern ulong nn_digest_final_slot(uint slot);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern uint nn_referencia_quantos();

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern ulong nn_referencia_semente(uint i);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern ulong nn_referencia_esperado(uint i);

        [DllImport(Lib, CallingConvention = CallingConvention.Cdecl)]
        private static extern ulong nn_digest_referencia(uint i);
#endif

        private readonly double[][] _buffers = new double[10][];
        private readonly double[] _metricasBuf = new double[8];
        private bool _disposed;

        public async Task AguardarProntoAsync()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            e11_fisica_iniciar_info();
            float limite = Time.realtimeSinceStartup + 15f;
            while (e11_fisica_info_pronta() == 0 && Time.realtimeSinceStartup < limite)
            {
                await Task.Yield();
            }
            if (e11_fisica_info_pronta() != 1)
            {
                Debug.LogError("[E11] Falha ou timeout ao carregar info_referencia do fisica.worker.js");
            }
#else
            await Task.CompletedTask;
#endif
        }

        public int IniciarSlot(int slot, ulong semente, double rpm = 0.0)
        {
            if (slot < 0 || slot >= 10) return 0;
#if UNITY_WEBGL && !UNITY_EDITOR
            int bolas = e11_fisica_iniciar_slot(slot, semente.ToString(CultureInfo.InvariantCulture), rpm);
            if (_buffers[slot] == null || _buffers[slot].Length < 512)
                _buffers[slot] = new double[512];
            return bolas;
#else
            uint bolas = nn_iniciar_slot((uint)slot, semente, rpm);
            uint len = nn_quadro_len_slot((uint)slot);
            if (_buffers[slot] == null || _buffers[slot].Length < len)
            {
                _buffers[slot] = new double[len];
            }
            return (int)bolas;
#endif
        }

        public bool ReiniciarSlot(int slot)
        {
            if (slot < 0 || slot >= 10) return false;
#if UNITY_WEBGL && !UNITY_EDITOR
            return e11_fisica_reiniciar_slot(slot) != 0;
#else
            return nn_reiniciar_slot((uint)slot) != 0;
#endif
        }

        public void EncerrarSlot(int slot)
        {
            if (slot < 0 || slot >= 10) return;
#if UNITY_WEBGL && !UNITY_EDITOR
            e11_fisica_encerrar_slot(slot);
#else
            nn_encerrar_slot((uint)slot);
#endif
        }

        public void EncerrarTodos()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            e11_fisica_encerrar_todos();
#else
            nn_encerrar_todos();
#endif
        }

        public double[] QuadroEmSlot(int slot, double tS, out int len, bool contarEspera = false)
        {
            len = 0;
            if (slot < 0 || slot >= 10) return null;
#if UNITY_WEBGL && !UNITY_EDITOR
            int qlen = e11_fisica_quadro_len_slot(slot);
            if (qlen <= 0) return null;
            if (_buffers[slot] == null || _buffers[slot].Length < qlen)
                _buffers[slot] = new double[qlen];
            int lido = e11_fisica_quadro_em_slot(slot, tS, _buffers[slot], _buffers[slot].Length, contarEspera ? 1 : 0);
            if (lido <= 0) return null;
            len = lido;
            return _buffers[slot];
#else
            uint qlen = nn_quadro_len_slot((uint)slot);
            if (qlen == 0) return null;
            IntPtr ptr = nn_quadro_em_slot((uint)slot, tS);
            if (ptr == IntPtr.Zero) return null;
            if (_buffers[slot] == null || _buffers[slot].Length < qlen)
            {
                _buffers[slot] = new double[qlen];
            }
            Marshal.Copy(ptr, _buffers[slot], 0, (int)qlen);
            len = (int)qlen;
            return _buffers[slot];
#endif
        }

        public MetricasSlot ObterMetricasSlot(int slot)
        {
            if (slot < 0 || slot >= 10) return default;
#if UNITY_WEBGL && !UNITY_EDITOR
            int k = e11_fisica_metricas_slot(slot, _metricasBuf, 8);
            if (k < 8) return default;
#else
            uint k = nn_metricas_slot((uint)slot, _metricasBuf, 8);
            if (k < 8) return default;
#endif
            return new MetricasSlot
            {
                CalculadoS = _metricasBuf[0],
                CustoS = _metricasBuf[1],
                R = _metricasBuf[2],
                Quadros = _metricasBuf[3],
                Esperas = _metricasBuf[4],
                Fim = _metricasBuf[5] > 0.5,
                Bolas = (int)_metricasBuf[6],
                QuadroLen = (int)_metricasBuf[7],
            };
        }

        public string DigestFinalHex(int slot)
        {
            if (slot < 0 || slot >= 10) return "";
#if UNITY_WEBGL && !UNITY_EDITOR
            return e11_fisica_digest_final_slot(slot) ?? "";
#else
            ulong d = nn_digest_final_slot((uint)slot);
            return d == 0 ? "" : d.ToString("x16");
#endif
        }

        public int ReferenciaQuantos()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            return e11_fisica_referencia_quantos();
#else
            return (int)nn_referencia_quantos();
#endif
        }

        public ulong ReferenciaSemente(int i)
        {
            int n = ReferenciaQuantos();
            if (n <= 0) return (ulong)(i + 1);
            int idx = Math.Clamp(i, 0, n - 1);
#if UNITY_WEBGL && !UNITY_EDITOR
            string s = e11_fisica_referencia_semente(idx);
            return ulong.TryParse(s, NumberStyles.Integer, CultureInfo.InvariantCulture, out ulong v) ? v : (ulong)(idx + 1);
#else
            return nn_referencia_semente((uint)idx);
#endif
        }

        public string DigestEsperadoHex(int i)
        {
            int n = ReferenciaQuantos();
            if (n <= 0) return "";
            int idx = Math.Clamp(i, 0, n - 1);
#if UNITY_WEBGL && !UNITY_EDITOR
            return e11_fisica_referencia_esperado(idx) ?? "";
#else
            return nn_referencia_esperado((uint)idx).ToString("x16");
#endif
        }

        public ulong RodarDigestReferencia(int i)
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            return 0;
#else
            return nn_digest_referencia((uint)i);
#endif
        }

        public bool IniciarAutotesteWeb()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            return e11_fisica_autoteste_iniciar() != 0;
#else
            return false;
#endif
        }

        public (bool Rodando, int Feitos, int Iguais, int Total, string Divergentes) EstadoAutotesteWeb()
        {
#if UNITY_WEBGL && !UNITY_EDITOR
            e11_fisica_autoteste_estado(_autoBuf);
            string div = e11_fisica_autoteste_diverg() ?? "";
            return (_autoBuf[0] != 0, _autoBuf[1], _autoBuf[2], _autoBuf[3], div);
#else
            return (false, 0, 0, 0, "");
#endif
        }

        public void Dispose()
        {
            if (_disposed) return;
            _disposed = true;
            try { EncerrarTodos(); } catch { }
        }
    }
}
