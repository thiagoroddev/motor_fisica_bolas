// Laboratório do E2 · F3b (TASK-SPIKE-007): bolas por código no Babylon.js (contrato de bola v1).
//
// Um plugin do PBRMaterial calcula a cor da bola no começo do fragment (fluxo uniforme, para o
// fwidth) e troca o albedo da superfície antes das luzes. A posição local do fragmento vem do
// vertex (positionUpdated, no referencial que o quaternion da física gira).
//
// - WebGPU (WGSL): o bola.wgsl da F2, lido do servidor, sem mudar uma linha.
// - WebGL2 (GLSL): porte linha a linha do bola.wgsl, conferido pela folha do oráculo. As constantes
//   são as do bola.wgsl gerado pela F2 (que as tira do bola.json).
//
// Sem textura por bola: os glifos SDF (12 KB) e um uniforme (cor sRGB, número) por material.

import { MaterialPluginBase } from '@babylonjs/core/Materials/materialPluginBase.js';
import { PBRMaterial } from '@babylonjs/core/Materials/PBR/pbrMaterial.js';
import { Texture } from '@babylonjs/core/Materials/Textures/texture.js';
import { Vector4, Vector3, Quaternion } from '@babylonjs/core/Maths/math.vector.js';
import { Color3, Color4 } from '@babylonjs/core/Maths/math.color.js';
import { CreateSphere } from '@babylonjs/core/Meshes/Builders/sphereBuilder.js';
import { FreeCamera } from '@babylonjs/core/Cameras/freeCamera.js';
import { Camera } from '@babylonjs/core/Cameras/camera.js';

const WGSL = 1;

/** Maior número desenhado (o oráculo vai até 100). */
export const MAIOR_NUMERO = 100;

const GLSL_BOLA = /* glsl */ `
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
const vec4 LEIAUTE_1 = vec4(0.0, 12.2, 16.0, 5.5);
const vec4 LEIAUTE_2 = vec4(28.0, 12.2, 16.0, 5.5);
const vec4 LEIAUTE_3 = vec4(22.4, 9.76, 12.8, 5.5);
const vec3 FACES_N[6] = vec3[6](vec3(1.0, 0.0, 0.0), vec3(-1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(0.0, -1.0, 0.0), vec3(0.0, 0.0, 1.0), vec3(0.0, 0.0, -1.0));
const vec3 FACES_U[6] = vec3[6](vec3(0.0, 1.0, 0.0), vec3(0.0, -1.0, 0.0), vec3(-1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0));
const vec3 FACES_V[6] = vec3[6](vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, -1.0), vec3(0.0, 0.0, -1.0), vec3(0.0, -1.0, 0.0), vec3(0.0, 1.0, 0.0));

uint quantidade_de_digitos(uint numero) {
  return numero >= 100u ? 3u : 2u;
}

uint digito_de(uint numero, uint quantidade, uint k) {
  uint divisor = 1u;
  for (uint i = k + 1u; i < quantidade; i++) {
    divisor *= 10u;
  }
  return (numero / divisor) % 10u;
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
  float dist = textureLod(glifosSampler, coord, 0.0).r * DIST_MAX;
  return dentro ? dist : DIST_MAX;
}

vec3 cor_da_bola_srgb(vec3 p_local, uint numero, vec3 cor_srgb) {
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

  uint q = quantidade_de_digitos(numero);
  vec4 l = leiaute(q);
  float vy = (dxy.y + l.w) / l.z;
  float meio = (float(q) - 1.0) / 2.0;
  float dist_tinta = dist_segmento(dxy, TRACO.xy, TRACO.zw) + TRACO_FOLGA;
  for (uint k = 0u; k < q; k++) {
    float centro = (float(k) - meio) * l.x;
    vec2 uv = vec2((dxy.x - centro) / l.y, vy);
    dist_tinta = min(dist_tinta, amostrar_glifo(digito_de(numero, q, k), uv) * l.y);
  }
  float aa_tinta = max(TINTA_LARGURA, fwidth(dist_tinta));
  float alfa_tinta = clamp((TINTA_LIMIAR - dist_tinta) / aa_tinta + 0.5, 0.0, 1.0) * alfa_disco;

  vec3 cor = clamp(cor_srgb, vec3(0.0), vec3(1.0));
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
`;

class PluginBola extends MaterialPluginBase {
  /**
   * @param {PBRMaterial} material
   * @param {{ wgsl: string, glifos: Texture, cor: number[], numero: number }} o
   */
  constructor(material, { wgsl, glifos, cor, numero }) {
    super(material, 'BolaE2', 200, { BOLA_E2: false }, true, true);
    this._wgsl = wgsl;
    this._glifos = glifos;
    this._dados = new Vector4(cor[0], cor[1], cor[2], numero);
  }

  isCompatible() {
    return true;
  }

  prepareDefines(defines) {
    defines.BOLA_E2 = true;
  }

  getClassName() {
    return 'PluginBolaE2';
  }

  getUniforms() {
    return { ubo: [{ name: 'dadosBola', size: 4, type: 'vec4' }] };
  }

  getSamplers(samplers) {
    samplers.push('glifosSampler');
  }

  bindForSubMesh(ubo) {
    ubo.updateVector4('dadosBola', this._dados);
    ubo.setTexture('glifosSampler', this._glifos);
  }

  getCustomCode(tipo, linguagem) {
    const wgsl = linguagem === WGSL;
    if (tipo === 'vertex') {
      return wgsl
        ? {
            CUSTOM_VERTEX_DEFINITIONS: 'varying vPosLocalBola: vec3f;',
            CUSTOM_VERTEX_MAIN_END: 'vertexOutputs.vPosLocalBola = positionUpdated;',
          }
        : {
            CUSTOM_VERTEX_DEFINITIONS: 'varying vec3 vPosLocalBola;',
            CUSTOM_VERTEX_MAIN_END: 'vPosLocalBola = positionUpdated;',
          };
    }
    if (tipo !== 'fragment') return null;
    // A cor sai no começo do main, antes de qualquer desvio: o fwidth fica em fluxo uniforme.
    return wgsl
      ? {
          CUSTOM_FRAGMENT_DEFINITIONS: `varying vPosLocalBola: vec3f;
var glifosSamplerSampler: sampler;
var glifosSampler: texture_2d<f32>;
${this._wgsl}`,
          CUSTOM_FRAGMENT_MAIN_BEGIN:
            'let corBolaSrgb = cor_da_bola_srgb(fragmentInputs.vPosLocalBola, u32(round(uniforms.dadosBola.w)), uniforms.dadosBola.rgb, glifosSampler, glifosSamplerSampler);',
          CUSTOM_FRAGMENT_BEFORE_LIGHTS: 'surfaceAlbedo = srgb_para_linear(corBolaSrgb);',
        }
      : {
          CUSTOM_FRAGMENT_DEFINITIONS: `varying vec3 vPosLocalBola;
uniform sampler2D glifosSampler;
${GLSL_BOLA}`,
          CUSTOM_FRAGMENT_MAIN_BEGIN: 'vec3 corBolaSrgb = cor_da_bola_srgb(vPosLocalBola, uint(round(dadosBola.w)), dadosBola.rgb);',
          CUSTOM_FRAGMENT_BEFORE_LIGHTS: 'surfaceAlbedo = srgb_para_linear(corBolaSrgb);',
        };
  }
}

/**
 * A esfera e os 101 materiais (números 0 a 100), como na F3a.
 * @param {object} o
 * @param {import('@babylonjs/core/scene.js').Scene} o.cena
 * @param {object} o.bola o bola.json
 * @param {string} o.wgsl o bola.wgsl da F2
 * @param {string} o.urlGlifos
 * @param {boolean} o.oraculo cor sem luz, para comparar com a folha
 */
export function prepararBolas({ cena, bola, wgsl, urlGlifos, oraculo }) {
  const raio = bola.raio_m;
  // A mesma esfera do app (uv 40 × 24).
  const malha = CreateSphere('bola', { diameter: 2 * raio, segments: 24 }, cena);
  malha.isVisible = false;
  // Glifos SDF: dado linear, bilinear, sem mipmap (bola.json → glifos). Sem inverter o V: o atlas
  // é lido com a origem no canto de cima, como no WGSL.
  const glifos = new Texture(urlGlifos, cena, { noMipmap: true, invertY: false, samplingMode: Texture.BILINEAR_SAMPLINGMODE, gammaSpace: false });
  glifos.wrapU = Texture.CLAMP_ADDRESSMODE;
  glifos.wrapV = Texture.CLAMP_ADDRESSMODE;

  const paleta = bola.cores_da_bola.paleta_por_final;
  const mat = bola.material?.bevy ?? {};
  const materiais = [];
  for (let n = 0; n <= MAIOR_NUMERO; n++) {
    const m = new PBRMaterial(`bola_${n}`, cena);
    m.albedoColor = Color3.White();
    m.metallic = 0;
    m.roughness = mat.perceptual_roughness ?? 0.74;
    // Reflectância do Bevy: F0 = 0,16 r²; o F0 padrão do Babylon é 0,04.
    m.metallicF0Factor = 4 * (mat.reflectance ?? 0.5) ** 2;
    m.unlit = oraculo;
    new PluginBola(m, { wgsl, glifos, cor: paleta[String(n % 10)], numero: n });
    materiais.push(m);
  }
  return { malha, materiais, glifos };
}

/** As 60 bolas da física: a bola k tem o número k + 1. */
export function criarBolas({ malha, materiais }, quantidade) {
  const bolas = [];
  for (let k = 0; k < quantidade; k++) {
    const b = malha.clone(`bola_${k + 1}`);
    b.isVisible = true;
    b.material = materiais[k + 1];
    b.rotationQuaternion = new Quaternion();
    b.position.set(0, -10, 0);
    bolas.push(b);
  }
  return bolas;
}

/**
 * As bolas 00 e 1 a 100 pela face +Z, no leiaute de oraculo_folha.png (11 colunas, a bola ocupa 92%
 * da célula), com câmera ortográfica e sem pós (como na F3a).
 */
export function montarOraculo({ cena, malha, materiais, raio }) {
  const COLUNAS = 11;
  const numeros = [0, ...Array.from({ length: MAIOR_NUMERO }, (_, i) => i + 1)];
  const linhas = Math.ceil(numeros.length / COLUNAS);
  const celula = (raio * 2) / 0.92;
  cena.clearColor = new Color4(40 / 255, 40 / 255, 40 / 255, 1);
  numeros.forEach((n, i) => {
    const col = i % COLUNAS;
    const lin = Math.floor(i / COLUNAS);
    const b = malha.clone(`oraculo_${n}`);
    b.isVisible = true;
    b.material = materiais[n];
    b.position.set((col - (COLUNAS - 1) / 2) * celula, -(lin - (linhas - 1) / 2) * celula, 0);
  });
  const cam = new FreeCamera('oraculo', new Vector3(0, 0, 1), cena);
  cam.setTarget(Vector3.Zero());
  cam.mode = Camera.ORTHOGRAPHIC_CAMERA;
  // O corte perto padrão do Babylon é 1 m: a câmera está a 1 m das bolas.
  cam.minZ = 0.01;
  cam.maxZ = 2;
  cam.orthoLeft = (-COLUNAS * celula) / 2;
  cam.orthoRight = (COLUNAS * celula) / 2;
  cam.orthoTop = (linhas * celula) / 2;
  cam.orthoBottom = (-linhas * celula) / 2;
  cena.activeCamera = cam;
  return cam;
}
