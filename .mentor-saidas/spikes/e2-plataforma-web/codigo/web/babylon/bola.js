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

import { GLSL_BOLA } from '../comum/bola_glsl.js';

const WGSL = 1;

/** Maior número desenhado (o oráculo vai até 100). */
export const MAIOR_NUMERO = 100;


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
