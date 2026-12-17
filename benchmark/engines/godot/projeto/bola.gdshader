// Laboratório do E11 · F2a (TASK-SPIKE-012): a bola do contrato v1 na linguagem de shader da Godot.
// Porte linha a linha do bola.wgsl do E2 (cena/bola, gerado do bola.json), conferido pela folha do
// oráculo. Constantes iguais às do bola.wgsl.
//
// Uma ShaderMaterial para as 60 bolas: o número e a cor de cada uma são uniformes de instância.
shader_type spatial;
render_mode cull_back;

const float ALPHA_DISCO = 0.54;
const float AA_ANG = 0.014;
const float UNIDADES_DISCO = 44.0;
const float TINTA_LIMIAR = 2.9;
const float TINTA_LARGURA = 1.3;
const float TRACO_FOLGA = 0.6;
const float DOMINIO = 1.4;
const float DIST_MAX = 0.4;
const vec4 TRACO = vec4(-22.5, 20.0, 22.5, 20.0);
const float CELULA_PX = 64.0;
const vec2 GRADE = vec2(4.0, 3.0);
const vec3 DISCO_ESCURO = vec3(0.1254902, 0.1254902, 0.13725491);
const vec3 DISCO_CLARO = vec3(0.95686275, 0.9372549, 0.8784314);
const vec3 TINTA_ESCURA = vec3(0.078431375, 0.078431375, 0.08627451);
const vec3 LIMIAR_CLARA = vec3(0.85, 0.85, 0.8);
// Leiautes por quantidade de dígitos: (espaçamento, escala_x, escala_y, deslocamento_y).
const vec4 LEIAUTE_1 = vec4(0.0, 12.2, 16.0, 5.5);
const vec4 LEIAUTE_2 = vec4(28.0, 12.2, 16.0, 5.5);
const vec4 LEIAUTE_3 = vec4(22.4, 9.76, 12.8, 5.5);
// Faces do dado: normal, eixo horizontal e eixo vertical (para baixo) do dígito.
const vec3 FACES_N[6] = { vec3(1.0, 0.0, 0.0), vec3(-1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(0.0, -1.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, 0.0, -1.0) };
const vec3 FACES_U[6] = { vec3(0.0, 1.0, 0.0), vec3(0.0, -1.0, 0.0), vec3(-1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0) };
const vec3 FACES_V[6] = { vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, -1.0), vec3(0.0, -1.0, 0.0), vec3(0.0, 1.0, 0.0) };

// Glifos SDF: dado linear (sem source_color), bilinear, sem mipmap, sem repetir.
uniform sampler2D glifos : filter_linear, repeat_disable;
uniform float rugosidade = 0.74;
uniform float reflectancia = 0.5;
// sem_luz: o oráculo (cor sem luz, para comparar com a folha).
uniform bool sem_luz = false;
uniform bool usar_multimesh = false;
instance uniform vec3 cor_srgb = vec3(1.0);
instance uniform int numero = 0;

varying vec3 pos_local;
varying vec4 dados_inst;

void vertex() {
	pos_local = VERTEX;
	dados_inst = usar_multimesh ? INSTANCE_CUSTOM : vec4(cor_srgb, float(numero));
}

uint quantidade_de_digitos(uint n) {
	return n >= 100u ? 3u : 2u;
}

uint digito_de(uint n, uint quantidade, uint k) {
	uint divisor = 1u;
	for (uint i = k + 1u; i < quantidade; i++) {
		divisor *= 10u;
	}
	return (n / divisor) % 10u;
}

vec4 leiaute(uint quantidade) {
	if (quantidade == 1u) return LEIAUTE_1;
	if (quantidade == 3u) return LEIAUTE_3;
	return LEIAUTE_2;
}

float dist_segmento(vec2 p, vec2 a, vec2 b) {
	vec2 v = b - a;
	float t = clamp(dot(p - a, v) / max(dot(v, v), 1e-9), 0.0, 1.0);
	return length(p - (a + t * v));
}

float amostrar_glifo(uint d, vec2 uv) {
	bool dentro = all(lessThanEqual(abs(uv), vec2(DOMINIO)));
	vec2 celula = vec2(float(d % uint(GRADE.x)), float(d / uint(GRADE.x)));
	vec2 local = clamp((uv + DOMINIO) / (2.0 * DOMINIO) * CELULA_PX, vec2(0.5), vec2(CELULA_PX - 0.5));
	vec2 coord = (celula * CELULA_PX + local) / (GRADE * CELULA_PX);
	float dist = textureLod(glifos, coord, 0.0).r * DIST_MAX;
	return dentro ? dist : DIST_MAX;
}

vec3 cor_da_bola_srgb(vec3 p_local, uint n, vec3 cor_in) {
	vec3 p = normalize(p_local);
	float melhor = -2.0;
	int face = 0;
	for (int i = 0; i < 6; i++) {
		float d = dot(p, FACES_N[i]);
		if (d > melhor) {
			melhor = d;
			face = i;
		}
	}
	float alpha = acos(clamp(melhor, -1.0, 1.0));
	float aa_disco = max(AA_ANG, fwidth(alpha));
	float alfa_disco = clamp((ALPHA_DISCO - alpha) / aa_disco + 0.5, 0.0, 1.0);

	float raio_sin = sin(ALPHA_DISCO);
	vec2 dxy = vec2(dot(p, FACES_U[face]), dot(p, FACES_V[face])) / raio_sin * UNIDADES_DISCO;

	uint q = quantidade_de_digitos(n);
	vec4 l = leiaute(q);
	float vy = (dxy.y + l.w) / l.z;
	float meio = (float(q) - 1.0) / 2.0;
	float dist_tinta = dist_segmento(dxy, TRACO.xy, TRACO.zw) + TRACO_FOLGA;
	for (uint k = 0u; k < q; k++) {
		float centro = (float(k) - meio) * l.x;
		vec2 uv = vec2((dxy.x - centro) / l.y, vy);
		dist_tinta = min(dist_tinta, amostrar_glifo(digito_de(n, q, k), uv) * l.y);
	}
	float aa_tinta = max(TINTA_LARGURA, fwidth(dist_tinta));
	float alfa_tinta = clamp((TINTA_LIMIAR - dist_tinta) / aa_tinta + 0.5, 0.0, 1.0) * alfa_disco;

	vec3 cor = clamp(cor_in, vec3(0.0), vec3(1.0));
	bool clara = all(greaterThan(cor, LIMIAR_CLARA));
	vec3 cor_disco = clara ? DISCO_ESCURO : DISCO_CLARO;
	vec3 cor_tinta = clara ? DISCO_CLARO : TINTA_ESCURA;

	vec3 com_disco = mix(cor, cor_disco, alfa_disco);
	return mix(com_disco, cor_tinta, alfa_tinta);
}

vec3 srgb_para_linear(vec3 c) {
	vec3 baixo = c / 12.92;
	vec3 alto = pow((c + 0.055) / 1.055, vec3(2.4));
	return mix(alto, baixo, vec3(lessThanEqual(c, vec3(0.04045))));
}

void fragment() {
	// A cor sai antes de qualquer desvio: o fwidth fica em fluxo uniforme.
	vec3 linear = srgb_para_linear(cor_da_bola_srgb(pos_local, uint(round(dados_inst.w)), dados_inst.rgb));
	if (sem_luz) {
		ALBEDO = vec3(0.0);
		EMISSION = linear;
		ROUGHNESS = 1.0;
		SPECULAR = 0.0;
	} else {
		ALBEDO = linear;
		ROUGHNESS = rugosidade;
		SPECULAR = reflectancia;
		METALLIC = 0.0;
	}
}
