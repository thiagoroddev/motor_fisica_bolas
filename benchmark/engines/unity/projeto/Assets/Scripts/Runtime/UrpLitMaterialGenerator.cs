using GLTFast;
using GLTFast.Logging;
using GLTFast.Materials;
using GLTFast.Schema;
using UnityEngine;
using UnityEngine.Rendering;

namespace E11Benchmark
{
    /// <summary>
    /// Gerador de materiais customizado para glTFast 6.22 que cria diretamente materiais nativos
    /// Universal Render Pipeline/Lit com GPU Instancing, preservando cores PBR, metalicidade,
    /// rugosidade, emissivo e transparência do .glb sem depender de Shader Graphs do glTFast.
    /// </summary>
    public sealed class UrpLitMaterialGenerator : IMaterialGenerator
    {
        private readonly UnityEngine.Material _tplOpaco;
        private readonly Shader _acrilicoShader;
        private UnityEngine.Material _padrao;

        public UrpLitMaterialGenerator(UnityEngine.Material tplOpaco, Shader acrilicoShader)
        {
            var litShader = Shader.Find("Universal Render Pipeline/Lit");
            _tplOpaco = tplOpaco != null ? tplOpaco : new UnityEngine.Material(litShader);
            _acrilicoShader = acrilicoShader != null ? acrilicoShader : Shader.Find("E11/AcrilicoURP");
        }

        public void SetLogger(ICodeLogger logger) { }

        public UnityEngine.Material GetDefaultMaterial(bool pointsSupport = false)
        {
            if (_padrao == null)
            {
                _padrao = new UnityEngine.Material(_tplOpaco) { name = "glTF_Default_URP", enableInstancing = true };
                _padrao.SetColor("_BaseColor", new Color(0.8f, 0.8f, 0.8f, 1f));
                _padrao.SetFloat("_Smoothness", 0.5f);
            }
            return _padrao;
        }

        public UnityEngine.Material GenerateMaterial(MaterialBase gltfMaterial, IGltfReadable gltf, bool pointsSupport = false)
        {
            Color baseCol = Color.white;
            float metallic = 0f;
            float smoothness = 0.5f;
            UnityEngine.Texture baseMap = null;

            var pbr = gltfMaterial?.PbrMetallicRoughness;
            if (pbr != null)
            {
                Color lin = pbr.BaseColor;
                baseCol = new Color(
                    Mathf.LinearToGammaSpace(Mathf.Clamp01(lin.r)),
                    Mathf.LinearToGammaSpace(Mathf.Clamp01(lin.g)),
                    Mathf.LinearToGammaSpace(Mathf.Clamp01(lin.b)),
                    Mathf.Clamp01(lin.a));
                metallic = Mathf.Clamp01(pbr.metallicFactor);
                smoothness = Mathf.Clamp01(1f - Mathf.Clamp01(pbr.roughnessFactor));

                if (pbr.BaseColorTexture != null && pbr.BaseColorTexture.index >= 0)
                    baseMap = gltf?.GetTexture(pbr.BaseColorTexture.index);
            }

            var alphaMode = gltfMaterial != null ? gltfMaterial.GetAlphaMode() : MaterialBase.AlphaMode.Opaque;
            bool transparente = alphaMode == MaterialBase.AlphaMode.Blend || baseCol.a < 0.98f;

            if (transparente && _acrilicoShader != null)
            {
                var mt = new UnityEngine.Material(_acrilicoShader)
                {
                    name = string.IsNullOrEmpty(gltfMaterial?.name) ? "glTF_Acrilico" : gltfMaterial.name,
                    enableInstancing = true,
                };
                mt.SetColor("_BaseColor", baseCol);
                mt.SetFloat("_Smoothness", Mathf.Max(0.85f, smoothness));
                mt.SetFloat("_ClearCoatMask", 0.45f);
                mt.SetFloat("_Cull", gltfMaterial != null && gltfMaterial.doubleSided ? 0f : 2f);
                mt.renderQueue = (int)RenderQueue.Transparent;
                return mt;
            }

            var m = new UnityEngine.Material(_tplOpaco)
            {
                name = string.IsNullOrEmpty(gltfMaterial?.name) ? "glTF_URP" : gltfMaterial.name,
                enableInstancing = true,
            };

            m.SetColor("_BaseColor", baseCol);
            if (baseMap != null) m.SetTexture("_BaseMap", baseMap);
            m.SetFloat("_Metallic", metallic);
            m.SetFloat("_Smoothness", smoothness);

            if (gltfMaterial != null)
            {
                Color em = gltfMaterial.Emissive;
                if (em.maxColorComponent > 0.001f)
                {
                    m.EnableKeyword("_EMISSION");
                    m.SetColor("_EmissionColor", em);
                }
                else
                {
                    m.DisableKeyword("_EMISSION");
                    m.SetColor("_EmissionColor", Color.black);
                }

                if (gltfMaterial.doubleSided) m.SetFloat("_Cull", 0f);

                if (alphaMode == MaterialBase.AlphaMode.Mask)
                {
                    m.SetFloat("_AlphaClip", 1f);
                    m.SetFloat("_Cutoff", gltfMaterial.alphaCutoff);
                    m.EnableKeyword("_ALPHATEST_ON");
                }
            }
            return m;
        }

        public static void ConfigurarTransparente(UnityEngine.Material m, float alpha)
        {
            Color c = m.HasProperty("_BaseColor") ? m.GetColor("_BaseColor") : Color.white;
            c.a = Mathf.Clamp(alpha, 0.04f, 0.95f);
            if (m.HasProperty("_BaseColor")) m.SetColor("_BaseColor", c);
            m.renderQueue = (int)RenderQueue.Transparent;
        }
    }
}
