Shader "E11/BolaSDF"
{
    Properties
    {
        _Glifos ("Glifos SDF", 2D) = "white" {}
        _Rugosidade ("Rugosidade", Range(0, 1)) = 0.74
        _Reflectancia ("Reflectancia", Range(0, 1)) = 0.5
        _SemLuz ("Sem Luz (Oraculo)", Float) = 0
        _BolaDado ("Cor sRGB + Numero", Vector) = (1, 1, 1, 1)
    }

    SubShader
    {
        Tags
        {
            "RenderType" = "Opaque"
            "RenderPipeline" = "UniversalPipeline"
            "Queue" = "Geometry"
        }

        Pass
        {
            Name "ForwardLit"
            Tags { "LightMode" = "UniversalForward" }
            Cull Back
            ZWrite On

            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Frag
            #pragma multi_compile_instancing
            #pragma multi_compile _ _MAIN_LIGHT_SHADOWS _MAIN_LIGHT_SHADOWS_CASCADE _MAIN_LIGHT_SHADOWS_SCREEN
            #pragma multi_compile _ _ADDITIONAL_LIGHTS_VERTEX _ADDITIONAL_LIGHTS
            #pragma multi_compile_fragment _ _ADDITIONAL_LIGHT_SHADOWS
            #pragma multi_compile_fragment _ _REFLECTION_PROBE_BLENDING
            #pragma multi_compile_fragment _ _REFLECTION_PROBE_BOX_PROJECTION
            #pragma multi_compile_fragment _ _SHADOWS_SOFT _SHADOWS_SOFT_LOW _SHADOWS_SOFT_MEDIUM _SHADOWS_SOFT_HIGH
            #pragma multi_compile_fragment _ _SCREEN_SPACE_OCCLUSION
            #pragma multi_compile _ _CLUSTER_LIGHT_LOOP

            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Lighting.hlsl"

            TEXTURE2D(_Glifos);
            SAMPLER(sampler_Glifos);

            float _Rugosidade;
            float _Reflectancia;
            float _SemLuz;

            UNITY_INSTANCING_BUFFER_START(Props)
                UNITY_DEFINE_INSTANCED_PROP(float4, _BolaDado)
            UNITY_INSTANCING_BUFFER_END(Props)

            struct Attributes
            {
                float4 positionOS : POSITION;
                float3 normalOS   : NORMAL;
                UNITY_VERTEX_INPUT_INSTANCE_ID
            };

            struct Varyings
            {
                float4 positionCS : SV_POSITION;
                float3 positionWS : TEXCOORD0;
                float3 normalWS   : TEXCOORD1;
                float3 posLocal   : TEXCOORD2;
                float4 bolaDado   : TEXCOORD3;
                UNITY_VERTEX_INPUT_INSTANCE_ID
                UNITY_VERTEX_OUTPUT_STEREO
            };

            static const float ALPHA_DISCO = 0.54;
            static const float AA_ANG = 0.014;
            static const float UNIDADES_DISCO = 44.0;
            static const float TINTA_LIMIAR = 2.9;
            static const float TINTA_LARGURA = 1.3;
            static const float TRACO_FOLGA = 0.6;
            static const float DOMINIO = 1.4;
            static const float DIST_MAX = 0.4;
            static const float4 TRACO = float4(-22.5, 20.0, 22.5, 20.0);
            static const float CELULA_PX = 64.0;
            static const float2 GRADE = float2(4.0, 3.0);
            static const float3 DISCO_ESCURO = float3(0.1254902, 0.1254902, 0.13725491);
            static const float3 DISCO_CLARO = float3(0.95686275, 0.9372549, 0.8784314);
            static const float3 TINTA_ESCURA = float3(0.078431375, 0.078431375, 0.08627451);
            static const float3 LIMIAR_CLARA = float3(0.85, 0.85, 0.8);
            static const float4 LEIAUTE_1 = float4(0.0, 12.2, 16.0, 5.5);
            static const float4 LEIAUTE_2 = float4(28.0, 12.2, 16.0, 5.5);
            static const float4 LEIAUTE_3 = float4(22.4, 9.76, 12.8, 5.5);

            static const float3 FACES_N[6] = {
                float3(1.0, 0.0, 0.0), float3(-1.0, 0.0, 0.0),
                float3(0.0, 1.0, 0.0), float3(0.0, -1.0, 0.0),
                float3(0.0, 0.0, 1.0), float3(0.0, 0.0, -1.0)
            };
            static const float3 FACES_U[6] = {
                float3(0.0, 1.0, 0.0), float3(0.0, -1.0, 0.0),
                float3(-1.0, 0.0, 0.0), float3(1.0, 0.0, 0.0),
                float3(1.0, 0.0, 0.0), float3(1.0, 0.0, 0.0)
            };
            static const float3 FACES_V[6] = {
                float3(0.0, 0.0, -1.0), float3(0.0, 0.0, -1.0),
                float3(0.0, 0.0, -1.0), float3(0.0, 0.0, -1.0),
                float3(0.0, -1.0, 0.0), float3(0.0, 1.0, 0.0)
            };

            uint QuantidadeDigitos(uint n)
            {
                return n >= 100u ? 3u : 2u;
            }

            uint DigitoDe(uint n, uint quantidade, uint k)
            {
                uint divisor = 1u;
                [unroll(3)]
                for (uint i = 0u; i < 3u; i++)
                {
                    if (i > k && i < quantidade) divisor *= 10u;
                }
                return (n / divisor) % 10u;
            }

            float4 Leiaute(uint q)
            {
                if (q == 1u) return LEIAUTE_1;
                if (q == 3u) return LEIAUTE_3;
                return LEIAUTE_2;
            }

            float DistSegmento(float2 p, float2 a, float2 b)
            {
                float2 v = b - a;
                float t = saturate(dot(p - a, v) / max(dot(v, v), 1e-9));
                return length(p - (a + t * v));
            }

            float AmostrarGlifo(uint d, float2 uv)
            {
                bool dentro = abs(uv.x) <= DOMINIO && abs(uv.y) <= DOMINIO;
                float2 celula = float2((float)(d % 4u), (float)(d / 4u));
                float2 localPx = clamp((uv + DOMINIO) / (2.0 * DOMINIO) * CELULA_PX, float2(0.5, 0.5), float2(CELULA_PX - 0.5, CELULA_PX - 0.5));
                float2 coord = (celula * CELULA_PX + localPx) / (GRADE * CELULA_PX);
                // Texture2D.LoadImage na Unity coloca y=0 no fundo da imagem; o atlas glifos_sdf.png tem y=0 no topo.
                coord.y = 1.0 - coord.y;
                float dist = SAMPLE_TEXTURE2D_LOD(_Glifos, sampler_Glifos, coord, 0.0).r * DIST_MAX;
                return dentro ? dist : DIST_MAX;
            }

            float3 CorDaBolaSRGB(float3 pLocal, uint n, float3 corIn)
            {
                // Converte de volta de Unity LH (-x, y, z) para referencial RH do glTF/Bevy.
                float3 p = normalize(float3(-pLocal.x, pLocal.y, pLocal.z));
                float melhor = -2.0;
                int face = 0;
                [unroll]
                for (int i = 0; i < 6; i++)
                {
                    float d = dot(p, FACES_N[i]);
                    if (d > melhor)
                    {
                        melhor = d;
                        face = i;
                    }
                }
                float alpha = acos(clamp(melhor, -1.0, 1.0));
                float aaDisco = max(AA_ANG, fwidth(alpha));
                float alfaDisco = saturate((ALPHA_DISCO - alpha) / aaDisco + 0.5);

                float raioSin = sin(ALPHA_DISCO);
                float2 dxy = float2(dot(p, FACES_U[face]), dot(p, FACES_V[face])) / raioSin * UNIDADES_DISCO;

                uint q = QuantidadeDigitos(n);
                float4 l = Leiaute(q);
                float vy = (dxy.y + l.w) / l.z;
                float meio = ((float)q - 1.0) * 0.5;
                float distTinta = DistSegmento(dxy, TRACO.xy, TRACO.zw) + TRACO_FOLGA;
                [unroll(3)]
                for (uint k = 0u; k < 3u; k++)
                {
                    if (k < q)
                    {
                        float centro = ((float)k - meio) * l.x;
                        float2 uv = float2((dxy.x - centro) / l.y, vy);
                        distTinta = min(distTinta, AmostrarGlifo(DigitoDe(n, q, k), uv) * l.y);
                    }
                }
                float aaTinta = max(TINTA_LARGURA, fwidth(distTinta));
                float alfaTinta = saturate((TINTA_LIMIAR - distTinta) / aaTinta + 0.5) * alfaDisco;

                float3 cor = saturate(corIn);
                bool clara = cor.r > LIMIAR_CLARA.r && cor.g > LIMIAR_CLARA.g && cor.b > LIMIAR_CLARA.b;
                float3 corDisco = clara ? DISCO_ESCURO : DISCO_CLARO;
                float3 corTinta = clara ? DISCO_CLARO : TINTA_ESCURA;

                float3 comDisco = lerp(cor, corDisco, alfaDisco);
                return lerp(comDisco, corTinta, alfaTinta);
            }

            float3 SRGBParaLinear(float3 c)
            {
                float3 baixo = c / 12.92;
                float3 alto = pow(max((c + 0.055) / 1.055, 0.0), 2.4);
                return lerp(alto, baixo, step(c, 0.04045));
            }

            Varyings Vert(Attributes IN)
            {
                Varyings OUT = (Varyings)0;
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_TRANSFER_INSTANCE_ID(IN, OUT);
                UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO(OUT);

                VertexPositionInputs posInputs = GetVertexPositionInputs(IN.positionOS.xyz);
                VertexNormalInputs normInputs = GetVertexNormalInputs(IN.normalOS);
                OUT.positionCS = posInputs.positionCS;
                OUT.positionWS = posInputs.positionWS;
                OUT.normalWS = normInputs.normalWS;
                OUT.posLocal = IN.positionOS.xyz;
                OUT.bolaDado = UNITY_ACCESS_INSTANCED_PROP(Props, _BolaDado);
                return OUT;
            }

            half4 Frag(Varyings IN) : SV_Target
            {
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_SETUP_STEREO_EYE_INDEX_POST_VERTEX(IN);

                uint num = (uint)round(max(IN.bolaDado.w, 0.0));
                float3 albedoLinear = SRGBParaLinear(CorDaBolaSRGB(IN.posLocal, num, IN.bolaDado.rgb));

                if (_SemLuz > 0.5)
                {
                    return half4((half3)albedoLinear, 1.0h);
                }

                InputData inputData = (InputData)0;
                inputData.positionWS = IN.positionWS;
                inputData.normalWS = NormalizeNormalPerPixel(IN.normalWS);
                inputData.viewDirectionWS = GetWorldSpaceNormalizeViewDir(IN.positionWS);
                inputData.shadowCoord = TransformWorldToShadowCoord(IN.positionWS);
                inputData.normalizedScreenSpaceUV = GetNormalizedScreenSpaceUV(IN.positionCS);
                inputData.bakedGI = SampleSH(inputData.normalWS);

                SurfaceData surfaceData = (SurfaceData)0;
                surfaceData.albedo = (half3)albedoLinear;
                surfaceData.metallic = 0.0h;
                surfaceData.specular = half3(0.5h, 0.5h, 0.5h);
                surfaceData.smoothness = (half)(1.0 - saturate(_Rugosidade));
                surfaceData.normalTS = half3(0.0h, 0.0h, 1.0h);
                surfaceData.occlusion = 1.0h;
                surfaceData.emission = half3(0.0h, 0.0h, 0.0h);
                surfaceData.alpha = 1.0h;

                return UniversalFragmentPBR(inputData, surfaceData);
            }
            ENDHLSL
        }

        Pass
        {
            Name "ShadowCaster"
            Tags { "LightMode" = "ShadowCaster" }
            ZWrite On
            ZTest LEqual
            ColorMask 0
            Cull Back

            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex ShadowVert
            #pragma fragment ShadowFrag
            #pragma multi_compile_instancing
            #pragma multi_compile_vertex _ _CASTING_PUNCTUAL_LIGHT_SHADOW

            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Shadows.hlsl"

            float3 _LightDirection;
            float3 _LightPosition;

            struct Attributes
            {
                float4 positionOS : POSITION;
                float3 normalOS   : NORMAL;
                UNITY_VERTEX_INPUT_INSTANCE_ID
            };

            struct Varyings
            {
                float4 positionCS : SV_POSITION;
                UNITY_VERTEX_INPUT_INSTANCE_ID
            };

            Varyings ShadowVert(Attributes IN)
            {
                Varyings OUT;
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_TRANSFER_INSTANCE_ID(IN, OUT);
                float3 posWS = TransformObjectToWorld(IN.positionOS.xyz);
                float3 normWS = TransformObjectToWorldNormal(IN.normalOS);
                #if _CASTING_PUNCTUAL_LIGHT_SHADOW
                    float3 lightDir = normalize(_LightPosition - posWS);
                #else
                    float3 lightDir = _LightDirection;
                #endif
                OUT.positionCS = TransformWorldToHClip(ApplyShadowBias(posWS, normWS, lightDir));
                #if UNITY_REVERSED_Z
                    OUT.positionCS.z = min(OUT.positionCS.z, UNITY_NEAR_CLIP_VALUE);
                #else
                    OUT.positionCS.z = max(OUT.positionCS.z, UNITY_NEAR_CLIP_VALUE);
                #endif
                return OUT;
            }

            half4 ShadowFrag(Varyings IN) : SV_Target
            {
                return 0;
            }
            ENDHLSL
        }

        Pass
        {
            Name "DepthOnly"
            Tags { "LightMode" = "DepthOnly" }
            ZWrite On
            ColorMask R
            Cull Back

            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex DepthVert
            #pragma fragment DepthFrag
            #pragma multi_compile_instancing
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"

            struct Attributes { float4 positionOS : POSITION; UNITY_VERTEX_INPUT_INSTANCE_ID };
            struct Varyings { float4 positionCS : SV_POSITION; UNITY_VERTEX_INPUT_INSTANCE_ID };

            Varyings DepthVert(Attributes IN)
            {
                Varyings OUT;
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_TRANSFER_INSTANCE_ID(IN, OUT);
                OUT.positionCS = TransformObjectToHClip(IN.positionOS.xyz);
                return OUT;
            }
            half4 DepthFrag(Varyings IN) : SV_Target { return 0; }
            ENDHLSL
        }

        Pass
        {
            Name "DepthNormals"
            Tags { "LightMode" = "DepthNormals" }
            ZWrite On
            Cull Back

            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex DNVert
            #pragma fragment DNFrag
            #pragma multi_compile_instancing
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"

            struct Attributes
            {
                float4 positionOS : POSITION;
                float3 normalOS   : NORMAL;
                UNITY_VERTEX_INPUT_INSTANCE_ID
            };
            struct Varyings
            {
                float4 positionCS : SV_POSITION;
                float3 normalWS   : TEXCOORD0;
                UNITY_VERTEX_INPUT_INSTANCE_ID
            };

            Varyings DNVert(Attributes IN)
            {
                Varyings OUT;
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_TRANSFER_INSTANCE_ID(IN, OUT);
                OUT.positionCS = TransformObjectToHClip(IN.positionOS.xyz);
                OUT.normalWS = TransformObjectToWorldNormal(IN.normalOS);
                return OUT;
            }

            half4 DNFrag(Varyings IN) : SV_Target
            {
                float3 n = NormalizeNormalPerPixel(IN.normalWS);
                return half4(n, 0.0h);
            }
            ENDHLSL
        }
    }
}
