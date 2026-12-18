Shader "E11/AcrilicoURP"
{
    Properties
    {
        _BaseColor ("Base Color", Color) = (0.94, 0.98, 1.0, 0.12)
        _Smoothness ("Smoothness", Range(0, 1)) = 0.94
        _ClearCoatMask ("Clearcoat", Range(0, 1)) = 0.5
        _Cull ("Cull", Float) = 2
    }

    SubShader
    {
        Tags
        {
            "RenderType" = "Transparent"
            "Queue" = "Transparent"
            "RenderPipeline" = "UniversalPipeline"
        }

        Pass
        {
            Name "ForwardTransparent"
            Tags { "LightMode" = "UniversalForward" }
            Blend SrcAlpha OneMinusSrcAlpha
            ZWrite Off
            Cull [_Cull]

            HLSLPROGRAM
            #pragma target 4.5
            #pragma vertex Vert
            #pragma fragment Frag
            #pragma multi_compile_instancing

            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Core.hlsl"
            #include "Packages/com.unity.render-pipelines.universal/ShaderLibrary/Lighting.hlsl"

            CBUFFER_START(UnityPerMaterial)
                half4 _BaseColor;
                half _Smoothness;
                half _ClearCoatMask;
            CBUFFER_END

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
                UNITY_VERTEX_INPUT_INSTANCE_ID
                UNITY_VERTEX_OUTPUT_STEREO
            };

            Varyings Vert(Attributes IN)
            {
                Varyings OUT = (Varyings)0;
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_TRANSFER_INSTANCE_ID(IN, OUT);
                UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO(OUT);
                VertexPositionInputs pi = GetVertexPositionInputs(IN.positionOS.xyz);
                VertexNormalInputs ni = GetVertexNormalInputs(IN.normalOS);
                OUT.positionCS = pi.positionCS;
                OUT.positionWS = pi.positionWS;
                OUT.normalWS = ni.normalWS;
                return OUT;
            }

            half4 Frag(Varyings IN) : SV_Target
            {
                UNITY_SETUP_INSTANCE_ID(IN);
                UNITY_SETUP_STEREO_EYE_INDEX_POST_VERTEX(IN);

                float3 N = normalize(IN.normalWS);
                float3 V = GetWorldSpaceNormalizeViewDir(IN.positionWS);
                // Garante normal apontando para a câmera em superfícies double-sided
                if (dot(N, V) < 0.0) N = -N;

                half ndotv = saturate(dot(N, V));
                half fresnel = pow(1.0h - ndotv, 3.0h);

                // Reflexo ambiente / IBL suave + especular da luz principal
                float3 R = reflect(-V, N);
                half3 envRefl = GlossyEnvironmentReflection(R, 1.0h - _Smoothness, 1.0h);

                Light mainLight = GetMainLight();
                float3 H = normalize(mainLight.direction + V);
                half spec = pow(saturate(dot(N, H)), 64.0h) * (0.35h + 0.55h * _ClearCoatMask);

                half3 col = _BaseColor.rgb * 0.55h + envRefl * (0.20h + 0.55h * fresnel) + mainLight.color * spec;
                half alpha = saturate(_BaseColor.a + fresnel * (0.20h + 0.18h * _ClearCoatMask));
                return half4(col, alpha);
            }
            ENDHLSL
        }
    }
}
