using System;
using System.Runtime.InteropServices;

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
    /// Ponte P/Invoke direta para libnucleo_nativo (C-ABI multi-globo: 1..10 slots em paralelo).
    /// Zero alocação por quadro (usa buffers reutilizáveis por slot).
    /// </summary>
    public sealed class FisicaNativa : IDisposable
    {
#if UNITY_WEBGL && !UNITY_EDITOR
        private const string Lib = "__Internal";
#else
        private const string Lib = "nucleo_nativo";
#endif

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

        private readonly double[][] _buffers = new double[10][];
        private readonly double[] _metricasBuf = new double[8];
        private bool _disposed;

        public int IniciarSlot(int slot, ulong semente, double rpm = 0.0)
        {
            if (slot < 0 || slot >= 10) return 0;
            uint bolas = nn_iniciar_slot((uint)slot, semente, rpm);
            uint len = nn_quadro_len_slot((uint)slot);
            if (_buffers[slot] == null || _buffers[slot].Length < len)
            {
                _buffers[slot] = new double[len];
            }
            return (int)bolas;
        }

        public bool ReiniciarSlot(int slot) => slot >= 0 && slot < 10 && nn_reiniciar_slot((uint)slot) != 0;

        public void EncerrarSlot(int slot)
        {
            if (slot >= 0 && slot < 10) nn_encerrar_slot((uint)slot);
        }

        public void EncerrarTodos() => nn_encerrar_todos();

        public double[] QuadroEmSlot(int slot, double tS, out int len)
        {
            len = 0;
            if (slot < 0 || slot >= 10) return null;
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
        }

        public MetricasSlot ObterMetricasSlot(int slot)
        {
            if (slot < 0 || slot >= 10) return default;
            uint k = nn_metricas_slot((uint)slot, _metricasBuf, 8);
            if (k < 8) return default;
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
            ulong d = nn_digest_final_slot((uint)slot);
            return d == 0 ? "" : d.ToString("x16");
        }

        public int ReferenciaQuantos() => (int)nn_referencia_quantos();
        public ulong ReferenciaSemente(int i) => nn_referencia_semente((uint)Math.Clamp(i, 0, Math.Max(0, ReferenciaQuantos() - 1)));
        public string DigestEsperadoHex(int i) => nn_referencia_esperado((uint)Math.Clamp(i, 0, Math.Max(0, ReferenciaQuantos() - 1))).ToString("x16");
        public ulong RodarDigestReferencia(int i) => nn_digest_referencia((uint)i);

        public void Dispose()
        {
            if (_disposed) return;
            _disposed = true;
            try { nn_encerrar_todos(); } catch { }
        }
    }
}
