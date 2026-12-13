// Fragment da bola no Bevy 0.20 (E2 · F3a). O construir.mjs junta este arquivo ao bola.wgsl da F2,
// sem mudar o bola.wgsl, e grava web/bevy/bola.wesl. O marcador abaixo separa os imports (topo do
// módulo) do resto.
import bevy_pbr::render::{
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::alpha_discard,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
};

@if(PREPASS_PIPELINE)
import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    deferred::functions::deferred_output,
};
@else
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
// ---- bola.wgsl ----

// rgb: cor da paleta em sRGB; w: número da bola. Um vec4: alinhado a 16 bytes também no WebGL2.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> dados_bola: vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var glifos_bola: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var amostrador_bola: sampler;

@fragment
fn fragment(
    in: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    // A cor do disco e dos dígitos vem antes de qualquer desvio: o fwidth fica em controle uniforme.
    // A posição local chega pela cor de vértice (ver bola.rs).
    let numero = u32(round(dados_bola.w));
    let cor = cor_da_bola_srgb(in.color.xyz, numero, dados_bola.rgb, glifos_bola, amostrador_bola);

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = vec4<f32>(srgb_para_linear(cor), 1.0);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );

    var out: FragmentOutput;
@if(PREPASS_PIPELINE) {
    out = deferred_output(in, pbr_input);
} @else {
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u {
        out.color = apply_pbr_lighting(pbr_input);
    } else {
        out.color = pbr_input.material.base_color;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
}
    return out;
}
