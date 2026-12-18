// Volumetric Lighting oficial do Babylon.js 9.0+ via Frame Graph:
// FrameGraphLightingVolumeTask (WebGPU Compute Shaders) + FrameGraphVolumetricLightingTask
// (GPU Zen 1 — "Participating media using extruded light volumes", Henyey-Greenstein + extinction).
// Carregado sob demanda apenas quando `feixes_volumetricos = true` no modo Personalizado.

import { Constants } from '@babylonjs/core/Engines/constants.js';
import '@babylonjs/core/Engines/WebGPU/Extensions/engine.computeShader.js';
import '@babylonjs/core/Engines/WebGPU/Extensions/engine.readTexture.js';
import '@babylonjs/core/Engines/Extensions/engine.readTexture.js';
import '@babylonjs/core/ShadersWGSL/lightingVolume.compute.js';
import { Color3, Color4 } from '@babylonjs/core/Maths/math.color.js';
import { Vector3, Quaternion } from '@babylonjs/core/Maths/math.vector.js';
import { Mesh } from '@babylonjs/core/Meshes/mesh.js';
import { VertexData } from '@babylonjs/core/Meshes/mesh.vertexData.js';
import { DirectionalLight } from '@babylonjs/core/Lights/directionalLight.js';
import { FrameGraph } from '@babylonjs/core/FrameGraph/frameGraph.js';
import { FrameGraphClearTextureTask } from '@babylonjs/core/FrameGraph/Tasks/Texture/clearTextureTask.js';
import { FrameGraphCopyToBackbufferColorTask } from '@babylonjs/core/FrameGraph/Tasks/Texture/copyToBackbufferColorTask.js';
import { FrameGraphShadowGeneratorTask } from '@babylonjs/core/FrameGraph/Tasks/Rendering/shadowGeneratorTask.js';
import { FrameGraphObjectRendererTask } from '@babylonjs/core/FrameGraph/Tasks/Rendering/objectRendererTask.js';
import { FrameGraphLightingVolumeTask } from '@babylonjs/core/FrameGraph/Tasks/Misc/lightingVolumeTask.js';
import { FrameGraphVolumetricLightingTask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/volumetricLightingTask.js';
import { FrameGraphBloomTask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/bloomTask.js';
import { FrameGraphChromaticAberrationTask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/chromaticAberrationTask.js';
import { FrameGraphGrainTask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/grainTask.js';
import { FrameGraphSharpenTask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/sharpenTask.js';
import { FrameGraphFXAATask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/fxaaTask.js';
import { FrameGraphImageProcessingTask } from '@babylonjs/core/FrameGraph/Tasks/PostProcesses/imageProcessingTask.js';
import { ImageProcessingConfiguration } from '@babylonjs/core/Materials/imageProcessingConfiguration.js';

const TONEMAPPERS = {
  nenhum: null,
  aces: ImageProcessingConfiguration.TONEMAPPING_ACES,
  filmic: ImageProcessingConfiguration.TONEMAPPING_STANDARD,
};

function criarLuzVolumetrica(cena, nome, luzJson) {
  const dir = Vector3.FromArray(luzJson.direcao).normalize();
  const l = new DirectionalLight(nome, dir, cena);
  l.position = Vector3.FromArray(luzJson.posicao);
  // Intensidade zero no PBR: ilumina apenas o volume atmosférico via shadow map + LightingVolume.
  // A iluminação direta colorida dos objetos e piso continua vindo dos SpotLights show_esq/show_dir.
  l.intensity = 0.0;
  l.diffuse = Color3.Black();
  l.specular = Color3.Black();
  l.autoCalcShadowZBounds = false;
  l.autoUpdateExtends = false;
  // Feixe focal saindo da luminária do teto e cruzando o globo/arcos.
  l.orthoLeft = -0.58;
  l.orthoRight = 0.58;
  l.orthoBottom = -0.58;
  l.orthoTop = 0.58;
  l.shadowMinZ = 0.10;
  l.shadowMaxZ = 5.4;
  l.shadowEnabled = true;
  l.setEnabled(true);
  return l;
}

/**
 * Cria um "gobo" circular (anel plano com abertura redonda) invisível na cena principal,
 * usado somente no shadow map da DirectionalLight volumétrica para dar perfil circular
 * realista ao feixe saindo da luminária (sem arestas quadradas do frustum ortográfico).
 */
function criarGoboCircular(cena, nome, luzJson, raioFuro = 0.34, raioExt = 1.15) {
  const segs = 40;
  const pos = [];
  const idx = [];
  for (let i = 0; i <= segs; i++) {
    const a = (i / segs) * Math.PI * 2;
    const c = Math.cos(a);
    const s = Math.sin(a);
    pos.push(c * raioFuro, s * raioFuro, 0);
    pos.push(c * raioExt, s * raioExt, 0);
  }
  for (let i = 0; i < segs; i++) {
    const a = i * 2;
    const b = a + 1;
    const c = a + 2;
    const d = a + 3;
    // Dupla face para garantir oclusão no shadow map independente do winding.
    idx.push(a, b, c, b, d, c);
    idx.push(a, c, b, b, c, d);
  }
  const mesh = new Mesh(nome, cena);
  const vd = new VertexData();
  vd.positions = pos;
  vd.indices = idx;
  vd.applyToMesh(mesh);
  // Remove da lista principal de malhas da cena para nunca ser desenhado na câmera (só no shadow map do volume).
  const mi = cena.meshes.indexOf(mesh);
  if (mi >= 0) cena.meshes.splice(mi, 1);

  const orig = Vector3.FromArray(luzJson.posicao);
  const dir = Vector3.FromArray(luzJson.direcao).normalize();
  mesh.position = orig.add(dir.scale(0.18));
  const eixoZ = new Vector3(0, 0, 1);
  const dot = Vector3.Dot(eixoZ, dir);
  mesh.rotationQuaternion = Math.abs(dot) > 0.999
    ? (dot < 0 ? Quaternion.RotationAxis(Vector3.Up(), Math.PI) : Quaternion.Identity())
    : Quaternion.RotationAxis(Vector3.Cross(eixoZ, dir).normalize(), Math.acos(Math.max(-1, Math.min(1, dot))));
  mesh.isPickable = false;
  mesh.computeWorldMatrix(true);
  return mesh;
}

/**
 * Em cenas right-handed (`scene.useRightHandedSystem = true`), o `LightingVolume` do Babylon 9.39
 * gera triângulos com winding invertido para `gl_FrontFacing`, fazendo `volumetricLightingRenderVolume`
 * subtrair luz em vez de somar. Inverter os índices corrige `frontFacing` fisicamente.
 */
function corrigirWindingVolumeRightHanded(mesh) {
  const ind = mesh.getIndices();
  if (!ind || ind.length < 3) return;
  const novo = new Uint32Array(ind.length);
  for (let i = 0; i < ind.length; i += 3) {
    novo[i] = ind[i];
    novo[i + 1] = ind[i + 2];
    novo[i + 2] = ind[i + 1];
  }
  mesh.setIndices(novo);
}

function coletarOclusoresVolumetricos(ctx) {
  const meshes = [];
  for (const m of ctx.cena.meshes) {
    if (!m.isEnabled() || !m.isVisible) continue;
    const nm = m.name || '';
    // Exclui o forro/parede/telão externos para não bloquear o volume saindo das luminárias do teto;
    // mantém piso, pódio, arcos, globos e bolas para recortar sombras volumétricas reais (light shafts).
    if (nm.startsWith('forro_') || nm.startsWith('parede_') || nm.startsWith('painel_led') || nm.startsWith('ripa_')) continue;
    if (m.material?.needAlphaBlending?.()) continue;
    meshes.push(m);
  }
  return meshes;
}

function coletarMeshesCena(ctx) {
  const meshes = [];
  for (const m of ctx.cena.meshes) {
    if (!m.isEnabled()) continue;
    meshes.push(m);
  }
  return meshes;
}

export class GerenciadorVolumetriaFG {
  constructor(ctx) {
    this.ctx = ctx;
    this.fg = null;
    this.luzesVol = [];
    this.gobos = [];
    this.vlTasks = [];
    this.clearTask = null;
    this.ipTask = null;
    this.bloomTask = null;
    this._versao = 0;
  }

  atualizarParametros(ef, escuro, c1, c2, holofotesForca) {
    if (!this.fg) return;
    const f = Math.max(0, Number(holofotesForca ?? 1.0));
    const esc = escuro ? 1.0 : 0.45;
    const corEsq = escuro ? Color3.FromArray(c1) : new Color3(0.85, 0.94, 1.0);
    const corDir = escuro ? Color3.FromArray(c2) : new Color3(1.0, 0.94, 0.85);
    // Potência calibrada para a integral Henyey-Greenstein aditiva (espalhamento atmosférico suave).
    const ganho = 3.2 * esc * f;
    for (const item of this.vlTasks) {
      const base = item.lado === 'esq' ? corEsq : corDir;
      item.task.lightPower = base.scale(ganho);
      item.task.phaseG = 0.24;
    }
    if (this.clearTask) {
      this.clearTask.color = this.ctx.cena.clearColor.clone();
    }
    if (this.ipTask) {
      const pp = this.ipTask.postProcess;
      const tm = TONEMAPPERS[ef.tonemapping];
      pp.toneMappingEnabled = tm !== null && tm !== undefined;
      if (pp.toneMappingEnabled) pp.toneMappingType = tm;
      const exp = Number(ef.exposicao ?? 0.5);
      const expBase = Number(this.ctx.exposicaoBase ?? 1.0);
      pp.exposure = expBase * Math.pow(2, exp - 0.5);
      pp.contrast = Number(ef.contraste ?? 1.0);
      pp.vignetteEnabled = Boolean(ef.vinheta);
      pp.vignetteWeight = 1.2;
      pp.vignetteStretch = 0.2;
      pp.ditheringEnabled = Boolean(ef.deband);
      const sat = Number(ef.saturacao ?? 1.08);
      if (Math.abs(sat - 1.0) > 0.005 && this.ctx.modulosPos?.curvas) {
        const cc = new this.ctx.modulosPos.curvas.ColorCurves();
        cc.globalSaturation = (sat - 1.0) * 100;
        pp.colorCurvesEnabled = true;
        pp.colorCurves = cc;
      } else {
        pp.colorCurvesEnabled = false;
      }
    }
    if (this.bloomTask) {
      const tema = String(ef.tema ?? 'escuro');
      const calBase = this.ctx.painelJson?.calibracao?.babylon?.[tema]?.base ?? {};
      const bloomBase = typeof calBase.bloom_forca === 'number' ? calBase.bloom_forca : this.ctx.cenaJson.pos.essencial.bloom.intensidade;
      this.bloomTask.bloom.weight = bloomBase * Number(ef.bloom_forca ?? 1.0) * 1.8;
    }
  }

  async ativar(ef, escuro, c1, c2, holofotesForca) {
    const ver = ++this._versao;
    this.desativar(false);
    const { cena, engine, camera, cenaJson } = this.ctx;
    const isWebGPU = Boolean(engine.isWebGPU);
    // Espalhamento atmosférico aditivo puro (sem escurecer o fundo do estúdio por extinção opaca).
    const enableExtinction = false;

    const fg = new FrameGraph(cena);
    fg.name = 'E11 Volumetric FrameGraph';

    const corOpts = {
      size: { width: 100, height: 100 },
      sizeIsPercentage: true,
      options: {
        createMipMaps: false,
        samples: 1,
        types: [Constants.TEXTURETYPE_HALF_FLOAT],
        formats: [Constants.TEXTUREFORMAT_RGBA],
        useSRGBBuffers: [false],
        labels: ['MainColor'],
      },
    };
    const depthOpts = {
      size: { width: 100, height: 100 },
      sizeIsPercentage: true,
      options: {
        createMipMaps: false,
        samples: 1,
        types: [Constants.TEXTURETYPE_FLOAT],
        formats: [Constants.TEXTUREFORMAT_DEPTH32_FLOAT],
        useSRGBBuffers: [false],
        labels: ['MainDepth'],
      },
    };

    const mainColor = fg.textureManager.createRenderTargetTexture('mainColor', corOpts);
    const mainDepth = fg.textureManager.createRenderTargetTexture('mainDepth', depthOpts);

    const clearTask = new FrameGraphClearTextureTask('clear', fg);
    clearTask.targetTexture = mainColor;
    clearTask.depthTexture = mainDepth;
    clearTask.clearColor = true;
    clearTask.clearDepth = true;
    clearTask.color = cena.clearColor ? cena.clearColor.clone() : new Color4(0.015, 0.022, 0.042, 1);
    fg.addTask(clearTask);

    const oclusoresBase = coletarOclusoresVolumetricos(this.ctx);
    const luzesVol = [];
    const gobos = [];
    const lvInfos = [];

    for (const [nomeLuz, lado] of [['show_esq', 'esq'], ['show_dir', 'dir']]) {
      const lj = cenaJson.luzes.find((l) => l.nome === nomeLuz);
      if (!lj) continue;
      const dLight = criarLuzVolumetrica(cena, `vol_${lado}`, lj);
      const gobo = criarGoboCircular(cena, `gobo_vol_${lado}`, lj, 0.36, 1.2);
      luzesVol.push(dLight);
      gobos.push(gobo);

      const sgTask = new FrameGraphShadowGeneratorTask(`sg_vol_${lado}`, fg);
      sgTask.light = dLight;
      sgTask.camera = camera;
      sgTask.objectList = { meshes: [...oclusoresBase, gobo], particleSystems: [] };
      sgTask.mapSize = isWebGPU ? 1024 : 512;
      sgTask.useRedTextureFormat = true;
      sgTask.useFloat32TextureType = false;
      fg.addTask(sgTask);

      const lvTask = new FrameGraphLightingVolumeTask(`lv_${lado}`, fg);
      lvTask.shadowGenerator = sgTask;
      lvTask.lightingVolume.frequency = isWebGPU ? 1 : 4;
      lvTask.lightingVolume.tesselation = isWebGPU ? 256 : 128;
      fg.addTask(lvTask);

      lvInfos.push({ lado, light: dLight, lvTask });
    }

    // Sombra principal do holofote `key` quando Sombras = ON.
    const sgMainList = [];
    const keyLight = this.ctx.luzesPrincipais.get('key');
    if (ef.sombras && keyLight) {
      const sgKey = new FrameGraphShadowGeneratorTask('sg_key', fg);
      sgKey.light = keyLight;
      sgKey.camera = camera;
      sgKey.objectList = { meshes: coletarOclusoresVolumetricos(this.ctx), particleSystems: [] };
      sgKey.mapSize = 2048;
      sgKey.bias = 0.0005;
      fg.addTask(sgKey);
      sgMainList.push(sgKey);
    }

    const mainRender = new FrameGraphObjectRendererTask('mainRender', fg, cena);
    mainRender.targetTexture = clearTask.outputTexture;
    mainRender.depthTexture = clearTask.outputDepthTexture;
    mainRender.camera = camera;
    mainRender.objectList = { meshes: coletarMeshesCena(this.ctx), particleSystems: [] };
    mainRender.shadowGenerators = sgMainList;
    mainRender.isMainObjectRenderer = true;
    mainRender.disableImageProcessing = true;
    fg.addTask(mainRender);

    let texAtual = mainRender.outputTexture;
    const vlTasks = [];
    for (const info of lvInfos) {
      const vlTask = new FrameGraphVolumetricLightingTask(`volumetric_${info.lado}`, fg, enableExtinction);
      vlTask.targetTexture = texAtual;
      vlTask.depthTexture = mainRender.outputDepthTexture;
      vlTask.camera = camera;
      vlTask.lightingVolumeMesh = info.lvTask.outputMeshLightingVolume;
      vlTask.light = info.light;
      vlTask.phaseG = 0.58;
      fg.addTask(vlTask);
      texAtual = vlTask.outputTexture;
      vlTasks.push({ lado: info.lado, task: vlTask, enableExtinction });
    }

    let bloomTask = null;
    if (ef.bloom) {
      const tema = String(ef.tema ?? 'escuro');
      const calBase = this.ctx.painelJson?.calibracao?.babylon?.[tema]?.base ?? {};
      const bloomBase = typeof calBase.bloom_forca === 'number' ? calBase.bloom_forca : cenaJson.pos.essencial.bloom.intensidade;
      bloomTask = new FrameGraphBloomTask('fg_bloom', fg, bloomBase * Number(ef.bloom_forca ?? 1.0) * 1.8, 64, 0.72, true, 0.5);
      bloomTask.sourceTexture = texAtual;
      fg.addTask(bloomTask);
      texAtual = bloomTask.outputTexture;
    }

    if (ef.aberracao) {
      const caTask = new FrameGraphChromaticAberrationTask('fg_ca', fg);
      caTask.sourceTexture = texAtual;
      caTask.postProcess.aberrationAmount = 22;
      fg.addTask(caTask);
      texAtual = caTask.outputTexture;
    }

    const ipTask = new FrameGraphImageProcessingTask('fg_imageProcessing', fg);
    ipTask.sourceTexture = texAtual;
    fg.addTask(ipTask);
    texAtual = ipTask.outputTexture;

    if (ef.nitidez_cas) {
      const sharpTask = new FrameGraphSharpenTask('fg_sharpen', fg);
      sharpTask.sourceTexture = texAtual;
      sharpTask.postProcess.edgeAmount = 0.45;
      sharpTask.postProcess.colorAmount = 1.0;
      fg.addTask(sharpTask);
      texAtual = sharpTask.outputTexture;
    }

    if (ef.film_grain) {
      const grainTask = new FrameGraphGrainTask('fg_grain', fg);
      grainTask.sourceTexture = texAtual;
      grainTask.postProcess.intensity = 22;
      grainTask.postProcess.animated = true;
      fg.addTask(grainTask);
      texAtual = grainTask.outputTexture;
    }

    if (ef.aa === 'fxaa') {
      const fxaaTask = new FrameGraphFXAATask('fg_fxaa', fg);
      fxaaTask.sourceTexture = texAtual;
      fg.addTask(fxaaTask);
      texAtual = fxaaTask.outputTexture;
    }

    const copyTask = new FrameGraphCopyToBackbufferColorTask('fg_present', fg);
    copyTask.sourceTexture = texAtual;
    fg.addTask(copyTask);

    this.fg = fg;
    this.luzesVol = luzesVol;
    this.gobos = gobos;
    this.vlTasks = vlTasks;
    this.clearTask = clearTask;
    this.ipTask = ipTask;
    this.bloomTask = bloomTask;
    this.atualizarParametros(ef, escuro, c1, c2, holofotesForca);

    await fg.buildAsync();
    if (ver !== this._versao) {
      fg.dispose();
      for (const l of luzesVol) l.dispose();
      for (const g of gobos) g.dispose();
      return;
    }
    // Só após buildAsync() o LightingVolume criou os índices em _createGeometry():
    // inverte o winding agora para corrigir gl_FrontFacing em cenas right-handed.
    if (cena.useRightHandedSystem) {
      for (const info of lvInfos) {
        corrigirWindingVolumeRightHanded(info.lvTask.lightingVolume.mesh);
      }
    }
    cena.frameGraph = fg;
  }

  desativar(invalidarVersao = true) {
    if (invalidarVersao) this._versao += 1;
    if (this.ctx.cena.frameGraph === this.fg) {
      this.ctx.cena.frameGraph = null;
    }
    if (this.fg) {
      try { this.fg.dispose(); } catch { /* ignorado */ }
      this.fg = null;
    }
    for (const l of this.luzesVol) {
      try { l.dispose(); } catch { /* ignorado */ }
    }
    for (const g of this.gobos) {
      try { g.dispose(); } catch { /* ignorado */ }
    }
    this.luzesVol = [];
    this.gobos = [];
    this.vlTasks = [];
    this.clearTask = null;
    this.ipTask = null;
    this.bloomTask = null;
    if (this.ctx.camera) {
      this.ctx.cena.activeCamera = this.ctx.camera;
      this.ctx.cena.activeCameras = [this.ctx.camera];
    }
  }
}
