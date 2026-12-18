using System;
using UnityEngine;

namespace E11Benchmark
{
    /// <summary>
    /// Desenha a tela 2D estática da TV de cada mesa (AGUARDANDO / bola sorteada com dígitos SDF)
    /// em uma Texture2D 256×160 somente quando o número muda (0 ms por quadro no restante do tempo).
    /// </summary>
    public sealed class Tv2dRenderer : IDisposable
    {
        private const int W = 256;
        private const int H = 160;
        private readonly Texture2D _tex;
        private readonly Color32[] _buf = new Color32[W * H];
        private readonly Material _mat;
        private readonly Color32[] _glifosPixels;
        private readonly int _gw;
        private readonly int _gh;
        private int _numeroAtual = -1;

        public Material Material => _mat;

        public Tv2dRenderer(Texture2D glifosTex)
        {
            _tex = new Texture2D(W, H, TextureFormat.RGBA32, false);
            _tex.wrapMode = TextureWrapMode.Clamp;
            _tex.filterMode = FilterMode.Bilinear;
            if (glifosTex != null && glifosTex.isReadable)
            {
                _glifosPixels = glifosTex.GetPixels32();
                _gw = glifosTex.width;
                _gh = glifosTex.height;
            }
            var sh = Shader.Find("Universal Render Pipeline/Unlit") ?? Shader.Find("Unlit/Texture");
            _mat = new Material(sh);
            if (_mat.HasProperty("_BaseMap")) _mat.SetTexture("_BaseMap", _tex);
            else _mat.mainTexture = _tex;
            if (_mat.HasProperty("_BaseColor")) _mat.SetColor("_BaseColor", Color.white);
            Atualizar(0, Color.white);
        }

        public void Atualizar(int numero, Color corBolaSrgb)
        {
            if (numero == _numeroAtual) return;
            _numeroAtual = numero;

            var bg = new Color32(10, 18, 38, 255);
            var ouro = new Color32(238, 200, 118, 255);
            var barra = new Color32(20, 36, 72, 255);

            for (int i = 0; i < _buf.Length; i++) _buf[i] = bg;

            // Faixa dourada superior e inferior + moldura sutil
            for (int x = 0; x < W; x++)
            {
                for (int y = H - 5; y < H; y++) _buf[y * W + x] = ouro;
                for (int y = 0; y < 3; y++) _buf[y * W + x] = barra;
            }

            if (numero <= 0)
            {
                // Estado AGUARDANDO: emblema central discreto com anel dourado
                DesenharCirculo(W * 0.5f, H * 0.5f, 38f, new Color32(22, 40, 78, 255), ouro, 2.5f);
                DesenharCirculo(W * 0.5f, H * 0.5f, 22f, new Color32(14, 26, 54, 255), new Color32(120, 165, 220, 255), 1.5f);
            }
            else
            {
                bool clara = corBolaSrgb.r > 0.85f && corBolaSrgb.g > 0.85f && corBolaSrgb.b > 0.80f;
                Color32 corExt = (Color32)corBolaSrgb;
                Color32 corDisco = clara ? new Color32(32, 32, 36, 255) : new Color32(246, 242, 228, 255);
                Color32 corTinta = clara ? new Color32(246, 242, 228, 255) : new Color32(20, 22, 26, 255);

                float cx = W * 0.5f;
                float cy = H * 0.50f;
                DesenharCirculo(cx, cy, 56f, corExt, new Color32(245, 248, 255, 255), 3f);
                DesenharDiscoComNumeroSdf(cx, cy, 36f, numero, corDisco, corTinta);
            }

            _tex.SetPixels32(_buf);
            _tex.Apply(false, false);
        }

        private void DesenharDiscoComNumeroSdf(float cx, float cy, float raioDisco, int numero, Color32 corDisco, Color32 corTinta)
        {
            // Usa exatamente as proporções do contrato bola.json (unidades = 44, leiaute 2 dígitos, traço inferior)
            // para manter a bola 2D da TV 100% centralizada e fiel à bola 3D.
            int d0 = (numero / 10) % 10;
            int d1 = numero % 10;
            int x0 = Math.Max(0, (int)Mathf.Floor(cx - raioDisco - 2f));
            int x1 = Math.Min(W - 1, (int)Mathf.Ceil(cx + raioDisco + 2f));
            int y0 = Math.Max(0, (int)Mathf.Floor(cy - raioDisco - 2f));
            int y1 = Math.Min(H - 1, (int)Mathf.Ceil(cy + raioDisco + 2f));

            const float unidades = 44.0f;
            const float esp = 28.0f;
            const float escX = 12.2f;
            const float escY = 16.0f;
            const float offY = 5.5f;
            const float limiar = 2.9f;
            const float largura = 1.3f;

            for (int y = y0; y <= y1; y++)
            {
                // No canvas da Texture2D y cresce pra cima; no bola.json dy cresce pra baixo.
                float dyPx = (cy - (y + 0.5f));
                for (int x = x0; x <= x1; x++)
                {
                    float dxPx = ((x + 0.5f) - cx);
                    float r = Mathf.Sqrt(dxPx * dxPx + dyPx * dyPx);
                    if (r > raioDisco) continue;

                    float dx = (dxPx / raioDisco) * unidades;
                    float dy = (dyPx / raioDisco) * unidades;
                    float vy = (dy + offY) / escY;

                    float distTinta = DistSegmento(dx, dy, -22.5f, 20.0f, 22.5f, 20.0f) + 0.6f;
                    float u0 = (dx + esp * 0.5f) / escX;
                    float u1 = (dx - esp * 0.5f) / escX;
                    distTinta = Mathf.Min(distTinta, AmostrarGlifoBilinear(d0, u0, vy) * escX);
                    distTinta = Mathf.Min(distTinta, AmostrarGlifoBilinear(d1, u1, vy) * escX);

                    float alfa = Mathf.Clamp01((limiar - distTinta) / largura + 0.5f);
                    _buf[y * W + x] = Color32.Lerp(corDisco, corTinta, alfa);
                }
            }
        }

        private static float DistSegmento(float px, float py, float ax, float ay, float bx, float by)
        {
            float vx = bx - ax;
            float vy = by - ay;
            float t = Mathf.Clamp01(((px - ax) * vx + (py - ay) * vy) / Mathf.Max(vx * vx + vy * vy, 1e-6f));
            float dx = px - (ax + t * vx);
            float dy = py - (ay + t * vy);
            return Mathf.Sqrt(dx * dx + dy * dy);
        }

        private float AmostrarGlifoBilinear(int digito, float u, float v)
        {
            const float dominio = 1.4f;
            const float distMax = 0.4f;
            if (_glifosPixels == null || _gw == 0 || _gh == 0 || Mathf.Abs(u) > dominio || Mathf.Abs(v) > dominio)
                return distMax;

            int col = digito % 4;
            int row = digito / 4;
            float celW = _gw / 4f;
            float celH = _gh / 3f;

            float lx = Mathf.Clamp((u + dominio) / (2f * dominio) * celW, 0.5f, celW - 0.5f);
            float ly = Mathf.Clamp((v + dominio) / (2f * dominio) * celH, 0.5f, celH - 0.5f);
            float fx = col * celW + lx - 0.5f;
            // Texture2D.GetPixels32 tem y=0 embaixo; glifos_sdf.png tem linha 0 no topo.
            float fy = (_gh - 1f) - (row * celH + ly - 0.5f);

            int ix0 = Mathf.Clamp((int)Mathf.Floor(fx), 0, _gw - 1);
            int iy0 = Mathf.Clamp((int)Mathf.Floor(fy), 0, _gh - 1);
            int ix1 = Math.Min(ix0 + 1, _gw - 1);
            int iy1 = Math.Min(iy0 + 1, _gh - 1);
            float tx = fx - ix0;
            float ty = fy - iy0;

            float c00 = _glifosPixels[iy0 * _gw + ix0].r / 255f;
            float c10 = _glifosPixels[iy0 * _gw + ix1].r / 255f;
            float c01 = _glifosPixels[iy1 * _gw + ix0].r / 255f;
            float c11 = _glifosPixels[iy1 * _gw + ix1].r / 255f;
            float m0 = c00 + (c10 - c00) * tx;
            float m1 = c01 + (c11 - c01) * tx;
            return (m0 + (m1 - m0) * ty) * distMax;
        }

        private void DesenharCirculo(float cx, float cy, float raio, Color32 preench, Color32 borda, float espBorda)
        {
            int x0 = Math.Max(0, (int)(cx - raio - 2));
            int x1 = Math.Min(W - 1, (int)(cx + raio + 2));
            int y0 = Math.Max(0, (int)(cy - raio - 2));
            int y1 = Math.Min(H - 1, (int)(cy + raio + 2));
            for (int y = y0; y <= y1; y++)
            {
                float dy = (y + 0.5f) - cy;
                for (int x = x0; x <= x1; x++)
                {
                    float dx = (x + 0.5f) - cx;
                    float dist = Mathf.Sqrt(dx * dx + dy * dy);
                    if (dist <= raio)
                    {
                        _buf[y * W + x] = (espBorda > 0f && dist >= raio - espBorda) ? borda : preench;
                    }
                }
            }
        }

        public void Dispose()
        {
            if (_tex != null) UnityEngine.Object.Destroy(_tex);
            if (_mat != null) UnityEngine.Object.Destroy(_mat);
        }
    }
}
