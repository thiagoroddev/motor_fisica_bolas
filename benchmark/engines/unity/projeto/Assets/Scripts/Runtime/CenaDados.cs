using System;
using System.Collections.Generic;
using Newtonsoft.Json.Linq;
using UnityEngine;

namespace E11Benchmark
{
    public struct PoseLocal
    {
        public Vector3 Posicao;
        public Quaternion Rotacao;
        public Vector3 Escala;
    }

    /// <summary>
    /// Leitura de cena.json (regras de tema, luzes, animação das peças) + conversão consistente
    /// de coordenadas Right-Handed (Bevy/glTF) para Left-Handed (Unity / glTFast: x -> -x).
    /// </summary>
    public static class CenaDados
    {
        public const int QuadroBolas = 14;
        public const int BolasPorGlobo = 60;

        public static readonly string[] NosAnimados =
        {
            "roda_de_pas", "agitador", "catraca_rotativa", "pino_trava",
            "pistao_catraca_corpo", "pistao_catraca_haste", "pistao_catraca_mola",
        };

        /// <summary>Converte posição glTF/Bevy RH para Unity LH (espelho em X, igual ao glTFast).</summary>
        public static Vector3 ParaUnityPos(float x, float y, float z) => new Vector3(-x, y, z);
        public static Vector3 ParaUnityPos(Vector3 rh) => new Vector3(-rh.x, rh.y, rh.z);

        /// <summary>Converte quaternion glTF/Bevy RH para Unity LH (espelho em X).</summary>
        public static Quaternion ParaUnityRot(float qx, float qy, float qz, float qw)
            => new Quaternion(qx, -qy, -qz, qw);

        public static Quaternion ParaUnityRot(Quaternion qRh)
            => new Quaternion(qRh.x, -qRh.y, -qRh.z, qRh.w);

        public static Vector3 LerVecRH(JToken tok)
        {
            if (tok == null) return Vector3.zero;
            return new Vector3((float)tok[0], (float)tok[1], (float)tok[2]);
        }

        public static Color CorLinear(JToken arr)
        {
            if (arr == null) return Color.white;
            return new Color((float)arr[0], (float)arr[1], (float)arr[2], 1f);
        }

        public static string PapelDoNome(JArray regras, string nome)
        {
            if (string.IsNullOrEmpty(nome) || regras == null) return "";
            foreach (JObject r in regras)
            {
                bool casa = false;
                if (r["igual_a"] is JArray ig)
                {
                    foreach (var s in ig)
                        if (nome == (string)s) { casa = true; break; }
                }
                if (!casa && r["comeca_com"] is JArray cc)
                {
                    foreach (var s in cc)
                        if (nome.StartsWith((string)s, StringComparison.Ordinal)) { casa = true; break; }
                }
                if (!casa) continue;

                bool excluida = false;
                foreach (var prop in r.Properties())
                {
                    if (!prop.Name.StartsWith("exceto_se_", StringComparison.Ordinal)) continue;
                    string resto = prop.Name.Substring("exceto_se_".Length);
                    if (resto.EndsWith("_contem", StringComparison.Ordinal))
                    {
                        string pref = resto.Substring(0, resto.Length - "_contem".Length);
                        foreach (var s in (JArray)prop.Value)
                            if (nome.StartsWith(pref, StringComparison.Ordinal) && nome.Contains((string)s))
                                excluida = true;
                    }
                    else if (resto.EndsWith("_termina_com", StringComparison.Ordinal))
                    {
                        string pref = resto.Substring(0, resto.Length - "_termina_com".Length);
                        foreach (var s in (JArray)prop.Value)
                            if (nome.StartsWith(pref, StringComparison.Ordinal) && nome.EndsWith((string)s, StringComparison.Ordinal))
                                excluida = true;
                    }
                }
                if (!excluida) return (string)r["papel"] ?? "";
            }
            return "";
        }

        public static string PapelDaMalha(JObject cena, string nome, string nomePai)
        {
            var regras = cena["tema"]?["regras"] as JArray;
            string p = PapelDoNome(regras, nome);
            return !string.IsNullOrEmpty(p) ? p : PapelDoNome(regras, nomePai);
        }

        public static JObject ConstantesPeca(JObject cena, string no)
        {
            var pecas = cena["animacao"]?["pecas"] as JArray;
            if (pecas == null) return null;
            foreach (JObject p in pecas)
            {
                var n = p["no"];
                if (n is JArray arr)
                {
                    foreach (var item in arr)
                        if ((string)item == no) return p["constantes"] as JObject;
                }
                else if ((string)n == no)
                {
                    return p["constantes"] as JObject;
                }
            }
            return null;
        }

        /// <summary>
        /// Calcula as poses locais em Unity LH para cada peça animada do globo no quadro q.
        /// Toda a cinemática é resolvida em RH (idêntico a cena.gd/mod.rs) e convertida ao final.
        /// </summary>
        public static void AplicarPosesPecas(
            JObject cena,
            double[] q,
            Dictionary<string, Transform> pecas,
            Dictionary<string, PoseLocal> originaisUnity)
        {
            var pino = ConstantesPeca(cena, "pino_trava");
            var pistao = ConstantesPeca(cena, "pistao_catraca_corpo");
            float angCatraca = (float)q[4];

            // Cinemática do pistão em espaço RH (espelho de cena.gd).
            Vector3 pivo = LerVecRH(pistao["pivo"]);
            Vector3 ancora = LerVecRH(pistao["ancora"]);
            Vector3 pinoFechado = LerVecRH(pistao["pino_fechado"]);
            Quaternion qCatracaRh = QuatEixoAnguloRH(Vector3.right, angCatraca);
            Vector3 pinoAtual = pivo + qCatracaRh * (pinoFechado - pivo);
            Vector3 repouso = pinoFechado - ancora;
            Vector3 atual = pinoAtual - ancora;
            Vector3 eixo = atual.normalized;
            Quaternion giroRh = ArcoRH(repouso.normalized, eixo);
            Quaternion giroUnity = ParaUnityRot(giroRh);

            foreach (var kv in originaisUnity)
            {
                string nome = kv.Key;
                if (!pecas.TryGetValue(nome, out var tr) || tr == null) continue;
                var o = kv.Value;
                Vector3 pos = o.Posicao;
                Quaternion rot = o.Rotacao;
                Vector3 esc = o.Escala;

                switch (nome)
                {
                    case "roda_de_pas":
                        rot = ParaUnityRot(QuatEixoAnguloRH(new Vector3(0f, 0f, 1f), (float)q[2]));
                        break;
                    case "agitador":
                        rot = ParaUnityRot(QuatEixoAnguloRH(new Vector3(0f, 0f, 1f), (float)q[3]));
                        break;
                    case "catraca_rotativa":
                        rot = ParaUnityRot(qCatracaRh);
                        break;
                    case "pino_trava":
                        float curso = (float)pino["curso_m"];
                        float frac = Mathf.Min(0f, Mathf.Max(-1f, (float)q[6] / curso));
                        esc = new Vector3(o.Escala.x, (float)pino["escala"], o.Escala.z);
                        Vector3 posRh = LerVecRH(pino["origem"]) + new Vector3(0f, (float)pino["deslocamento_m"] + frac * curso, 0f);
                        pos = ParaUnityPos(posRh);
                        break;
                    case "pistao_catraca_corpo":
                        rot = giroUnity * o.Rotacao;
                        break;
                    case "pistao_catraca_haste":
                        pos = ParaUnityPos(pinoAtual);
                        rot = giroUnity * o.Rotacao;
                        break;
                    case "pistao_catraca_mola":
                        Vector3 origMola = LerVecRH(pistao["origem_mola"]);
                        Vector3 posMolaRh = ancora + eixo * (origMola - ancora).magnitude;
                        pos = ParaUnityPos(posMolaRh);
                        rot = giroUnity * o.Rotacao;
                        float repMola = (float)pistao["repouso_mola_m"];
                        esc = new Vector3(1f, 1f + (atual.magnitude - repouso.magnitude) / repMola, 1f);
                        break;
                    default:
                        continue;
                }

                tr.localPosition = pos;
                tr.localRotation = rot;
                tr.localScale = esc;
            }
        }

        private static Quaternion QuatEixoAnguloRH(Vector3 eixo, float rad)
        {
            float half = rad * 0.5f;
            float s = Mathf.Sin(half);
            Vector3 n = eixo.normalized;
            return new Quaternion(n.x * s, n.y * s, n.z * s, Mathf.Cos(half));
        }

        private static Quaternion ArcoRH(Vector3 de, Vector3 para)
        {
            float c = Vector3.Dot(de, para);
            if (c < -0.999999f)
            {
                Vector3 eixo = Vector3.Cross(de, Mathf.Abs(de.x) < 0.9f ? Vector3.right : Vector3.up).normalized;
                return new Quaternion(eixo.x, eixo.y, eixo.z, 0f);
            }
            Vector3 v = Vector3.Cross(de, para);
            var q = new Quaternion(v.x, v.y, v.z, 1f + c);
            return Quaternion.Normalize(q);
        }
    }
}
