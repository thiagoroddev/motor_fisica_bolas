using System;
using System.IO;
using System.Text;
using UnityEngine;

namespace E11Benchmark
{
    /// <summary>
    /// Decodificador mínimo de arquivo Radiance RGBE (.hdr, com ou sem RLE novo) para Texture2D RGBAHalf
    /// em tempo de execução, sem precisar versionar .hdr importado dentro de Assets/.
    /// </summary>
    public static class HdrLoader
    {
        public static Texture2D Carregar(string caminho)
        {
            if (!File.Exists(caminho)) return null;
            return CarregarDeBytes(File.ReadAllBytes(caminho));
        }

        public static Texture2D CarregarDeBytes(byte[] dados)
        {
            if (dados == null || dados.Length < 16) return null;
            int pos = 0;

            // 1. Cabeçalho texto até linha vazia.
            while (pos < dados.Length)
            {
                string linha = LerLinha(dados, ref pos);
                if (linha.Length == 0) break;
            }
            if (pos >= dados.Length) return null;

            // 2. Resolução: ex. "-Y 512 +X 1024"
            string res = LerLinha(dados, ref pos);
            string[] tok = res.Split(' ', StringSplitOptions.RemoveEmptyEntries);
            if (tok.Length < 4) return null;
            int altura = int.Parse(tok[1]);
            int largura = int.Parse(tok[3]);
            bool flipY = tok[0].StartsWith("-");

            Color[] pixels = new Color[largura * altura];
            byte[] scan = new byte[largura * 4];

            for (int y = 0; y < altura; y++)
            {
                if (pos + 4 > dados.Length) break;
                int b0 = dados[pos], b1 = dados[pos + 1], b2 = dados[pos + 2], b3 = dados[pos + 3];
                bool rleNovo = b0 == 2 && b1 == 2 && (b2 & 0x80) == 0 && (((b2 << 8) | b3) == largura);
                if (rleNovo)
                {
                    pos += 4;
                    for (int ch = 0; ch < 4; ch++)
                    {
                        int x = 0;
                        while (x < largura && pos < dados.Length)
                        {
                            int count = dados[pos++];
                            if (count > 128)
                            {
                                count -= 128;
                                byte val = dados[pos++];
                                for (int k = 0; k < count && x < largura; k++)
                                    scan[x++ * 4 + ch] = val;
                            }
                            else
                            {
                                for (int k = 0; k < count && x < largura && pos < dados.Length; k++)
                                    scan[x++ * 4 + ch] = dados[pos++];
                            }
                        }
                    }
                }
                else
                {
                    int bytesLinha = Math.Min(largura * 4, dados.Length - pos);
                    Buffer.BlockCopy(dados, pos, scan, 0, bytesLinha);
                    pos += bytesLinha;
                }

                // Na Unity Texture2D y=0 fica embaixo; no .hdr "-Y" começa pelo topo.
                int destY = flipY ? (altura - 1 - y) : y;
                int rowOff = destY * largura;
                for (int x = 0; x < largura; x++)
                {
                    int o = x * 4;
                    int e = scan[o + 3];
                    if (e == 0)
                    {
                        pixels[rowOff + x] = Color.black;
                    }
                    else
                    {
                        float f = Mathf.Pow(2f, e - 136); // ldexp(1, e - 128) / 256
                        pixels[rowOff + x] = new Color(scan[o] * f, scan[o + 1] * f, scan[o + 2] * f, 1f);
                    }
                }
            }

            var tex = new Texture2D(largura, altura, TextureFormat.RGBAHalf, false, true);
            tex.wrapModeU = TextureWrapMode.Repeat;
            tex.wrapModeV = TextureWrapMode.Clamp;
            tex.filterMode = FilterMode.Bilinear;
            tex.SetPixels(pixels);
            tex.Apply(false, true);
            return tex;
        }

        private static string LerLinha(byte[] d, ref int pos)
        {
            int ini = pos;
            while (pos < d.Length && d[pos] != (byte)'\n') pos++;
            int fim = pos;
            if (fim > ini && d[fim - 1] == (byte)'\r') fim--;
            if (pos < d.Length && d[pos] == (byte)'\n') pos++;
            return Encoding.ASCII.GetString(d, ini, fim - ini);
        }
    }
}
