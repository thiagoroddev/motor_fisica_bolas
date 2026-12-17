// Benchmark de engines (E11 · TASK-SPIKE-018): 1..7 globos (60..420 bolas) em 1 único draw call
// via ThinInstance + atributo por instância `dadosBola` (r, g, b, número), preservando o mesmo
// shader SDF `bola.wgsl` / `bola_glsl.js` e material PBR do contrato de bola v1.

import '@babylonjs/core/Meshes/thinInstanceMesh.js';
import { MaterialPluginBase } from '@babylonjs/core/Materials/materialPluginBase.js';
import { PBRMaterial } from '@babylonjs/core/Materials/PBR/pbrMaterial.js';
import { Texture } from '@babylonjs/core/Materials/Textures/texture.js';
import { Vector3, Quaternion, Matrix } from '@babylonjs/core/Maths/math.vector.js';
import { Color3 } from '@babylonjs/core/Maths/math.color.js';
import { CreateSphere } from '@babylonjs/core/Meshes/Builders/sphereBuilder.js';

import { GLSL_BOLA } from './_e2/bola_glsl.js';

const WGSL = 1;
const BOLAS_POR_GLOBO = 60;

class PluginBolaInstanciada extends MaterialPluginBase {
  constructor(material, { wgsl, glifos }) {
    super(material, 'BolaInstanciadaE11', 200, { BOLA_INST_E11: false }, true, true);
    this._wgsl = wgsl;
    this._glifos = glifos;
  }

  isCompatible() {
    return true;
  }

  prepareDefines(defines) {
    defines.BOLA_INST_E11 = true;
  }

  getClassName() {
    return 'PluginBolaInstanciadaE11';
  }

  getAttributes(attributes) {
    attributes.push('dadosBola');
  }

  getSamplers(samplers) {
    samplers.push('glifosSampler');
  }

  bindForSubMesh(ubo) {
    ubo.setTexture('glifosSampler', this._glifos);
  }

  getCustomCode(tipo, linguagem) {
    const wgsl = linguagem === WGSL;
    if (tipo === 'vertex') {
      return wgsl
        ? {
            CUSTOM_VERTEX_DEFINITIONS: `attribute dadosBola: vec4f;
varying vPosLocalBola: vec3f;
varying vDadosBola: vec4f;`,
            CUSTOM_VERTEX_MAIN_END: `vertexOutputs.vPosLocalBola = positionUpdated;
vertexOutputs.vDadosBola = vertexInputs.dadosBola;`,
          }
        : {
            CUSTOM_VERTEX_DEFINITIONS: `attribute vec4 dadosBola;
varying vec3 vPosLocalBola;
varying vec4 vDadosBola;`,
            CUSTOM_VERTEX_MAIN_END: `vPosLocalBola = positionUpdated;
vDadosBola = dadosBola;`,
          };
    }
    if (tipo !== 'fragment') return null;
    return wgsl
      ? {
          CUSTOM_FRAGMENT_DEFINITIONS: `varying vPosLocalBola: vec3f;
varying vDadosBola: vec4f;
var glifosSamplerSampler: sampler;
var glifosSampler: texture_2d<f32>;
${this._wgsl}`,
          CUSTOM_FRAGMENT_MAIN_BEGIN:
            'let corBolaSrgb = cor_da_bola_srgb(fragmentInputs.vPosLocalBola, u32(round(fragmentInputs.vDadosBola.w)), fragmentInputs.vDadosBola.rgb, glifosSampler, glifosSamplerSampler);',
          CUSTOM_FRAGMENT_BEFORE_LIGHTS: 'surfaceAlbedo = srgb_para_linear(corBolaSrgb);',
        }
      : {
          CUSTOM_FRAGMENT_DEFINITIONS: `varying vec3 vPosLocalBola;
varying vec4 vDadosBola;
uniform sampler2D glifosSampler;
${GLSL_BOLA}`,
          CUSTOM_FRAGMENT_MAIN_BEGIN:
            'vec3 corBolaSrgb = cor_da_bola_srgb(vPosLocalBola, uint(round(vDadosBola.w)), vDadosBola.rgb);',
          CUSTOM_FRAGMENT_BEFORE_LIGHTS: 'surfaceAlbedo = srgb_para_linear(corBolaSrgb);',
        };
  }
}

const _escalaUm = Vector3.One();
const _posTmp = new Vector3();
const _quatTmp = new Quaternion();
const _matTmp = new Matrix();

export class BolasInstanciadas {
  constructor({ cena, bola, wgsl, urlGlifos, maxGlobos = 7 }) {
    this.cena = cena;
    this.maxGlobos = maxGlobos;
    this.nGlobos = 0;
    this.paleta = bola.cores_da_bola.paleta_por_final;

    const raio = bola.raio_m;
    // segments: 20 → 22×44 (~1.936 triângulos/bola), alinhado ao Bevy Sphere::uv(40, 24) (~1.760).
    this.malha = CreateSphere('bolas_instanciadas', { diameter: 2 * raio, segments: 20 }, cena);
    this.malha.isPickable = false;
    this.malha.thinInstanceEnablePicking = false;
    this.malha.alwaysSelectAsActiveMesh = true;
    this.malha.receiveShadows = true;
    this.malha.doNotSyncBoundingInfo = true;
    this.malha.freezeWorldMatrix();

    this.glifos = new Texture(urlGlifos, cena, {
      noMipmap: true,
      invertY: false,
      samplingMode: Texture.BILINEAR_SAMPLINGMODE,
      gammaSpace: false,
    });
    this.glifos.wrapU = Texture.CLAMP_ADDRESSMODE;
    this.glifos.wrapV = Texture.CLAMP_ADDRESSMODE;

    const matCfg = bola.material?.bevy ?? {};
    this.material = new PBRMaterial('mat_bolas_instanciadas', cena);
    this.material.albedoColor = Color3.White();
    this.material.metallic = 0;
    this.material.roughness = matCfg.perceptual_roughness ?? 0.74;
    this.material.metallicF0Factor = 4 * (matCfg.reflectance ?? 0.5) ** 2;
    new PluginBolaInstanciada(this.material, { wgsl, glifos: this.glifos });
    this.malha.material = this.material;

    const maxTotal = maxGlobos * BOLAS_POR_GLOBO;
    this._matrizes = new Float32Array(maxTotal * 16);
    this._dados = new Float32Array(maxTotal * 4);
    for (let g = 0; g < maxGlobos; g++) {
      for (let k = 0; k < BOLAS_POR_GLOBO; k++) {
        const idx = g * BOLAS_POR_GLOBO + k;
        const num = k + 1;
        const cor = this.paleta[String(num % 10)];
        this._dados[idx * 4] = cor[0];
        this._dados[idx * 4 + 1] = cor[1];
        this._dados[idx * 4 + 2] = cor[2];
        this._dados[idx * 4 + 3] = num;
        _posTmp.set(0, -10, 0);
        _quatTmp.set(0, 0, 0, 1);
        Matrix.ComposeToRef(_escalaUm, _quatTmp, _posTmp, _matTmp);
        _matTmp.copyToArray(this._matrizes, idx * 16);
      }
    }

    this.malha.thinInstanceSetBuffer('matrix', this._matrizes, 16, false);
    this.malha.thinInstanceSetBuffer('dadosBola', this._dados, 4, true);
    this.malha.thinInstanceCount = 0;
    this._sujo = false;
  }

  definirQuantidadeGlobos(n) {
    this.nGlobos = Math.max(0, Math.min(this.maxGlobos, n));
    this.malha.thinInstanceCount = this.nGlobos * BOLAS_POR_GLOBO;
  }

  atualizarGlobo(slot, offsetX, q, quadroBolasOffset) {
    const baseIdx = slot * BOLAS_POR_GLOBO;
    for (let k = 0; k < BOLAS_POR_GLOBO; k++) {
      const i = quadroBolasOffset + k * 7;
      _posTmp.set(q[i] + offsetX, q[i + 1], q[i + 2]);
      _quatTmp.set(q[i + 3], q[i + 4], q[i + 5], q[i + 6]).normalize();
      Matrix.ComposeToRef(_escalaUm, _quatTmp, _posTmp, _matTmp);
      _matTmp.copyToArray(this._matrizes, (baseIdx + k) * 16);
    }
    this._sujo = true;
  }

  enviarParaGpuSeSujo() {
    if (!this._sujo) return;
    this._sujo = false;
    this.malha.thinInstanceBufferUpdated('matrix');
  }
}
