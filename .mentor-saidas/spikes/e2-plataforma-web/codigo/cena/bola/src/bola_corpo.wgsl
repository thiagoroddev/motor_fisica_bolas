// ---------------------------------------------------------------------------------------------
// Corpo do shader de referencia da bola (contrato de bola v1). Sem bindings nem entry point: cada
// engine chama `cor_da_bola_srgb` do seu fragment shader, passando a posicao LOCAL do fragmento na
// bola (o mesmo referencial que o quaternion da fisica gira), o numero, a cor da paleta e os glifos.
//
// Portes (HLSL do Unity/Unreal, linguagem do Godot, GLSL do WebGL2) traduzem estas funcoes linha a
// linha e conferem o resultado com oraculo_folha.png.
//
// Sem desvio de fluxo dependente de dado antes das derivadas: o fwidth fica em controle uniforme.
// ---------------------------------------------------------------------------------------------

/// Quantidade de digitos desenhados: no minimo 2 (7 -> "07"); 100 em diante, 3.
fn quantidade_de_digitos(numero: u32) -> u32 {
    return select(2u, 3u, numero >= 100u);
}

/// Digito `k` (0 = mais a esquerda) do numero escrito com `quantidade` digitos.
fn digito_de(numero: u32, quantidade: u32, k: u32) -> u32 {
    var divisor = 1u;
    for (var i = k + 1u; i < quantidade; i++) {
        divisor *= 10u;
    }
    return (numero / divisor) % 10u;
}

fn leiaute(quantidade: u32) -> vec4<f32> {
    switch quantidade {
        case 1u: { return LEIAUTE_1; }
        case 3u: { return LEIAUTE_3; }
        default: { return LEIAUTE_2; }
    }
}

fn dist_segmento(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let v = b - a;
    let t = clamp(dot(p - a, v) / max(dot(v, v), 1e-9), 0.0, 1.0);
    return length(p - (a + t * v));
}

/// Distancia do glifo `d` em (u, v) do dist_digito do app, lida da textura (bilinear, nivel 0,
/// sem vazar para a celula vizinha).
fn amostrar_glifo(glifos: texture_2d<f32>, amostrador: sampler, d: u32, uv: vec2<f32>) -> f32 {
    let dentro = all(abs(uv) <= vec2<f32>(DOMINIO));
    let celula = vec2<f32>(f32(d % u32(GRADE.x)), f32(d / u32(GRADE.x)));
    let local = clamp((uv + DOMINIO) / (2.0 * DOMINIO) * CELULA_PX, vec2<f32>(0.5), vec2<f32>(CELULA_PX - 0.5));
    let coord = (celula * CELULA_PX + local) / (GRADE * CELULA_PX);
    let dist = textureSampleLevel(glifos, amostrador, coord, 0.0).r * DIST_MAX;
    return select(DIST_MAX, dist, dentro);
}

/// Cor sRGB (0..1) da bola num ponto. As misturas sao em sRGB, como na textura do app; converta com
/// `srgb_para_linear` antes de entregar ao material PBR da engine.
fn cor_da_bola_srgb(
    p_local: vec3<f32>,
    numero: u32,
    cor_srgb: vec3<f32>,
    glifos: texture_2d<f32>,
    amostrador: sampler,
) -> vec3<f32> {
    let p = normalize(p_local);
    var faces_n = FACES_N;
    var faces_u = FACES_U;
    var faces_v = FACES_V;

    // Face do "dado" mais proxima.
    var melhor = -2.0;
    var face = 0u;
    for (var i = 0u; i < 6u; i++) {
        let d = dot(p, faces_n[i]);
        if d > melhor {
            melhor = d;
            face = i;
        }
    }

    // Disco: suavizacao angular fixa (a do app), alargada ao tamanho do pixel quando a bola e' pequena.
    let alpha = acos(clamp(melhor, -1.0, 1.0));
    let aa_disco = max(AA_ANG, fwidth(alpha));
    let alfa_disco = clamp((ALPHA_DISCO - alpha) / aa_disco + 0.5, 0.0, 1.0);

    // Coordenadas no plano da face, em unidades do disco (raio = UNIDADES_DISCO).
    let raio_sin = sin(ALPHA_DISCO);
    let dxy = vec2<f32>(dot(p, faces_u[face]), dot(p, faces_v[face])) / raio_sin * UNIDADES_DISCO;

    let q = quantidade_de_digitos(numero);
    let l = leiaute(q);
    let vy = (dxy.y + l.w) / l.z;
    let meio = (f32(q) - 1.0) / 2.0;
    var dist_tinta = dist_segmento(dxy, TRACO.xy, TRACO.zw) + TRACO_FOLGA;
    for (var k = 0u; k < q; k++) {
        let centro = (f32(k) - meio) * l.x;
        let uv = vec2<f32>((dxy.x - centro) / l.y, vy);
        dist_tinta = min(dist_tinta, amostrar_glifo(glifos, amostrador, digito_de(numero, q, k), uv) * l.y);
    }
    let aa_tinta = max(TINTA_LARGURA, fwidth(dist_tinta));
    let alfa_tinta = clamp((TINTA_LIMIAR - dist_tinta) / aa_tinta + 0.5, 0.0, 1.0) * alfa_disco;

    // Cores do disco e da tinta: bola clara (final 0) tem disco escuro e tinta clara.
    let cor = clamp(cor_srgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let clara = all(cor > LIMIAR_CLARA);
    let cor_disco = select(DISCO_CLARO, DISCO_ESCURO, clara);
    let cor_tinta = select(TINTA_ESCURA, DISCO_CLARO, clara);

    let com_disco = mix(cor, cor_disco, alfa_disco);
    return mix(com_disco, cor_tinta, alfa_tinta);
}

fn srgb_para_linear(c: vec3<f32>) -> vec3<f32> {
    let baixo = c / 12.92;
    let alto = pow((c + 0.055) / 1.055, vec3<f32>(2.4));
    return select(alto, baixo, c <= vec3<f32>(0.04045));
}
