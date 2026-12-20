// Benchmark de engines (E11 · TASK-SPIKE-018): aplica o contrato v4 (benchmark/contrato/painel.json)
// no Babylon.js 9.39 (WebGPU e WebGL2), alinhado ao efeitos.gd / src/sorteio/graficos_ui.rs.

import { Color3, Color4 } from '@babylonjs/core/Maths/math.color.js';
import { Vector3 } from '@babylonjs/core/Maths/math.vector.js';
import { ShadowGenerator } from '@babylonjs/core/Lights/Shadows/shadowGenerator.js';
import { PBRMaterial } from '@babylonjs/core/Materials/PBR/pbrMaterial.js';
import { ImageProcessingConfiguration } from '@babylonjs/core/Materials/imageProcessingConfiguration.js';
import { DefaultRenderingPipeline } from '@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/defaultRenderingPipeline.js';
import { DepthOfFieldEffectBlurLevel } from '@babylonjs/core/PostProcesses/depthOfFieldEffect.js';

export const IMPLEMENTADAS = [
  'estudio', 'tema', 'tvs_mesa', 'camera_mesa', 'luz_area', 'area_forca', 'holofotes_forca',
  'feixes_volumetricos', 'sombras', 'filtro_sombras', 'neon', 'neon_forca', 'cor_led_principal', 'cor_led_secundaria',
  'ibl', 'ibl_forca', 'rugosidade_piso', 'ssr', 'ssao', 'aa', 'nitidez_cas', 'tonemapping',
  'bloom', 'bloom_forca', 'dof', 'motion_blur', 'vinheta', 'aberracao', 'deband',
  'exposicao', 'saturacao', 'contraste', 'escala',
  'film_grain',
];

export const CORES_LED = {
  ciano: [0.06, 0.80, 1.0],
  ouro: [1.0, 0.56, 0.12],
  magenta: [1.0, 0.12, 0.54],
  esmeralda: [0.06, 0.92, 0.46],
  azul_royal: [0.12, 0.36, 1.0],
  vermelho: [1.0, 0.14, 0.12],
  branco: [0.95, 0.97, 1.0],
};

const MEIO_FLOAT = 2; // Constants.TEXTURETYPE_HALF_FLOAT

const TONEMAPPERS = {
  nenhum: null,
  aces: ImageProcessingConfiguration.TONEMAPPING_ACES,
  filmic: ImageProcessingConfiguration.TONEMAPPING_STANDARD,
};

export function indisponiveis(caminho) {
  const d = {
    vsync: 'no navegador a taxa segue a tela',
    sombras_contato: 'o Babylon não tem sombras de contato em tela',
    'aa:smaa': 'o Babylon usa Off / MSAA 4× / FXAA / TAA',
    'tonemapping:agx': 'o Babylon não tem AgX nativo',
    'tonemapping:reinhard': 'o Babylon não tem Reinhard nativo',
    'tonemapping:tony_mcmapface': 'exclusivo do Bevy',
    'tonemapping:blender_filmic': 'exclusivo do Bevy',
  };
  if (caminho === 'webgl2') {
    d['aa:taa'] = 'TAA exige WebGPU (PrePass estável no caminho WebGPU)';
  }
  return d;
}

export function melhorAA(painelJson, caminho) {
  const m = painelJson?.aa_melhor?.babylon;
  if (m && typeof m === 'object') return m[caminho] ?? 'msaa';
  return typeof m === 'string' && m !== 'a_confirmar' ? m : (caminho === 'webgpu' ? 'taa' : 'msaa');
}

function corLinear(arr) {
  return Color3.FromArray(arr);
}

/** Calcula fStop e distância de foco em milímetros apontando para o globo focado. */
export function focarDof(ctx) {
  const pos = ctx.posPipeline?.pos;
  if (!pos?.depthOfFieldEnabled || !ctx.camera) return;
  const off = ctx.globosCena?.[ctx.globoFocado]?.raiz?.position ?? Vector3.Zero();
  const centroGlobo = new Vector3(off.x, 1.05, off.z);
  const dist = Math.max(0.4, ctx.camera.position.subtract(centroGlobo).length());
  pos.depthOfField.focusDistance = dist * 1000;
  pos.depthOfField.fStop = 2.0;
  pos.depthOfField.focalLength = 60;
}

function aplicarFiltroSombras(geradores, filtro) {
  for (const s of geradores) {
    s.usePercentageCloserFiltering = false;
    s.usePoissonSampling = false;
    if (filtro === 'duro') continue;
    if (filtro === 'poisson') {
      s.usePoissonSampling = true;
      continue;
    }
    s.usePercentageCloserFiltering = true;
    s.filteringQuality = filtro === 'pcf_baixo'
      ? ShadowGenerator.QUALITY_LOW
      : filtro === 'pcf_alto'
        ? ShadowGenerator.QUALITY_HIGH
        : ShadowGenerator.QUALITY_MEDIUM;
  }
}

function atualizarMateriaisTema(ctx, ef, escuro, c1, c2, neonForca, areaForca, holofotesForca) {
  const rugPiso = Number(ef.rugosidade_piso ?? (escuro ? 0.08 : 0.18));
  const comSsr = Boolean(ef.ssr);
  const comArea = Boolean(ef.luz_area);
  const comNeon = Boolean(ef.neon ?? true);
  const ganhoEm = Number(ctx.ganhoEmissivo ?? 1.0);
  const c1Col = corLinear(c1);
  const c2Col = corLinear(c2);
  const holoAceso = holofotesForca > 0.01;

  for (const [papel, lista] of ctx.materiaisPorPapel.entries()) {
    for (const m of lista) {
      if (!(m instanceof PBRMaterial)) continue;
      switch (papel) {
        case 'piso':
          m.albedoColor = Color3.FromArray(escuro ? [0.035, 0.045, 0.072] : [0.24, 0.28, 0.35]).toLinearSpace();
          m.roughness = rugPiso;
          m.metallic = escuro ? 0.22 : 0.08;
          m.clearCoat.isEnabled = true;
          m.clearCoat.intensity = 0.92;
          m.clearCoat.roughness = Math.min(0.25, Math.max(0.03, rugPiso * 0.55));
          break;
        case 'podio_topo':
          m.albedoColor = Color3.FromArray(escuro ? [0.075, 0.095, 0.145] : [0.86, 0.88, 0.91]).toLinearSpace();
          m.roughness = escuro ? 0.10 : 0.20;
          m.metallic = escuro ? 0.18 : 0.05;
          m.clearCoat.isEnabled = true;
          m.clearCoat.intensity = 0.88;
          break;
        case 'podio_base':
          m.albedoColor = Color3.FromArray(escuro ? [0.055, 0.072, 0.115] : [0.68, 0.72, 0.78]).toLinearSpace();
          m.roughness = escuro ? 0.16 : 0.24;
          break;
        case 'parede':
          m.albedoColor = Color3.FromArray(escuro ? [0.042, 0.056, 0.092] : [0.54, 0.59, 0.67]).toLinearSpace();
          break;
        case 'teto':
          m.albedoColor = Color3.FromArray(escuro ? [0.032, 0.042, 0.070] : [0.68, 0.72, 0.78]).toLinearSpace();
          break;
        case 'ripado':
          m.albedoColor = Color3.FromArray(escuro ? [0.085, 0.105, 0.155] : [0.78, 0.80, 0.84]).toLinearSpace();
          break;
        case 'arco':
          m.albedoColor = Color3.FromArray(escuro ? [0.16, 0.20, 0.28] : [0.88, 0.90, 0.94]).toLinearSpace();
          m.metallic = escuro ? 0.35 : 0.08;
          m.roughness = escuro ? 0.16 : 0.22;
          break;
        case 'telao_led': {
          const eTelao = escuro ? [0.28, 0.42, 0.68] : [0.72, 0.72, 0.72];
          m.emissiveColor = corLinear(eTelao);
          m.emissiveIntensity = ganhoEm;
          break;
        }
        case 'led_primario': {
          const f1 = escuro ? 1.5 : 1.0;
          m.albedoColor = c1Col.scale(0.25);
          m.emissiveColor = c1Col.clone();
          m.emissiveIntensity = f1 * ganhoEm;
          break;
        }
        case 'led_secundario': {
          const f2 = escuro ? 1.4 : 1.0;
          m.albedoColor = c2Col.scale(0.25);
          m.emissiveColor = c2Col.clone();
          m.emissiveIntensity = f2 * ganhoEm;
          break;
        }
        case 'softbox_luz': {
          const fSb = comArea ? (escuro ? 3.6 : 3.0) * areaForca : 0.3;
          m.emissiveColor = new Color3(1.0, 1.0, 1.03);
          m.emissiveIntensity = fSb * ganhoEm;
          break;
        }
        case 'holofote_lente': {
          const fLente = holoAceso ? (escuro ? 4.2 : 3.0) * holofotesForca : 0;
          m.emissiveColor = holoAceso ? new Color3(1.0, 0.95, 0.84) : Color3.Black();
          m.emissiveIntensity = fLente * ganhoEm;
          break;
        }
        case 'uplight_lente_primario': {
          const fUp = holoAceso ? (escuro ? 2.4 : 1.5) * holofotesForca : 0;
          m.albedoColor = c1Col.scale(0.25);
          m.emissiveColor = holoAceso ? c1Col.clone() : Color3.Black();
          m.emissiveIntensity = fUp * ganhoEm;
          break;
        }
        case 'uplight_lente_secundario': {
          const fUp = holoAceso ? (escuro ? 2.2 : 1.4) * holofotesForca : 0;
          m.albedoColor = c2Col.scale(0.25);
          m.emissiveColor = holoAceso ? c2Col.clone() : Color3.Black();
          m.emissiveIntensity = fUp * ganhoEm;
          break;
        }
        case 'neon_globo_primario': {
          const fn1 = (escuro ? 1.9 : 1.2) * neonForca;
          m.albedoColor = c1Col.scale(0.25);
          m.emissiveColor = comNeon ? c1Col.clone() : Color3.Black();
          m.emissiveIntensity = comNeon ? fn1 * ganhoEm : 0;
          break;
        }
        case 'neon_globo_secundario': {
          const fn2 = (escuro ? 1.6 : 1.1) * neonForca;
          m.albedoColor = c2Col.scale(0.25);
          m.emissiveColor = comNeon ? c2Col.clone() : Color3.Black();
          m.emissiveIntensity = comNeon ? fn2 * ganhoEm : 0;
          break;
        }
        case 'acrilico_camara':
          m.clearCoat.isEnabled = true;
          m.clearCoat.intensity = comSsr ? 0.65 : 0.18;
          m.metallicF0Factor = comSsr ? 0.42 : 0.16;
          break;
      }
    }
  }
}

export async function carregarModulosPos(caminho) {
  const [ssao2, curvas, ssr, taa, movimento, multi] = await Promise.all([
    import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/ssao2RenderingPipeline.js'),
    import('@babylonjs/core/Materials/colorCurves.js'),
    import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/ssrRenderingPipeline.js'),
    import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/taaRenderingPipeline.js'),
    import('@babylonjs/core/PostProcesses/motionBlurPostProcess.js'),
    caminho === 'webgpu' ? import('@babylonjs/core/Engines/WebGPU/Extensions/engine.multiRender.js') : null,
  ]);
  return { ssao2, curvas, ssr, taa, movimento, multi };
}

function montarPos(ctx, ef) {
  const { cena, camera, modulosPos, cenaJson, painelJson } = ctx;
  const { ssao2, curvas, ssr, taa, movimento } = modulosPos;
  for (const desfazer of ctx.posPipeline?.desfazer ?? []) desfazer();
  cena.disablePrePassRenderer?.();
  cena.disableGeometryBufferRenderer?.();
  const desfazer = [];

  const amostras = ef.aa === 'msaa' ? 4 : 1;

  if (ef.ssao) {
    try {
      const s = new ssao2.SSAO2RenderingPipeline('ssao', cena, { ssaoRatio: 0.5, blurRatio: 1 }, [camera], false, MEIO_FLOAT);
      s.radius = 0.25;
      s.totalStrength = 1.0;
      s.samples = 16;
      s.maxZ = 20;
      s.expensiveBlur = true;
      s.textureSamples = amostras;
      desfazer.push(() => s.dispose());
    } catch (erro) {
      console.warn('SSAO indisponível neste dispositivo:', erro);
    }
  }

  let ssrPipe = null;
  if (ef.ssr) {
    try {
      const r = new ssr.SSRRenderingPipeline('ssr', cena, [camera], false, MEIO_FLOAT);
      r.thickness = 0.12;
      r.maxDistance = 10;
      r.step = 2;
      r.maxSteps = 64;
      r.strength = 0.42;
      r.reflectivityThreshold = 0.16;
      r.selfCollisionNumSkip = 3;
      r.samples = amostras;
      r.inputTextureColorIsInGammaSpace = false;
      r.generateOutputInGammaSpace = false;
      r.blurDispersionStrength = 0;
      r.roughnessFactor = 0.2;
      r.useFresnel = true;
      r.attenuateFacingCamera = true;
      // Nota: NÃO ativar r.attenuateBackfaceReflection = true no Babylon 9.39.0!
      // Há um bug no ShadersWGSL/screenSpaceReflection2.fragment.js:36 (`hitPixel` vs `ihitPixel`)
      // que invalida o shader WGSL em WebGPU e deixa a tela completamente preta.
      r.attenuateBackfaceReflection = false;
      const envSsr = ef.ibl ? ctx.hdrTexture : ctx.envFlatTexture;
      if (envSsr) r.environmentTexture = envSsr;
      ssrPipe = r;
      desfazer.push(() => r.dispose());
    } catch (erro) {
      console.warn('SSR indisponível neste dispositivo:', erro);
    }
  }

  if (ef.aa === 'taa' && ctx.caminho === 'webgpu') {
    try {
      const t = new taa.TAARenderingPipeline('taa', cena, [camera], MEIO_FLOAT);
      t.reprojectHistory = true;
      t.clampHistory = true;
      desfazer.push(() => t.dispose());
    } catch (erro) {
      console.warn('TAA indisponível neste dispositivo:', erro);
    }
  }

  const tema = String(ef.tema ?? 'escuro');
  const calBase = painelJson?.calibracao?.babylon?.[tema]?.base ?? {};
  const bloomBase = typeof calBase.bloom_forca === 'number' ? calBase.bloom_forca : cenaJson.pos.essencial.bloom.intensidade;
  const bloomForca = Number(ef.bloom_forca ?? 1.0);

  const pos = new DefaultRenderingPipeline('pos', true, cena, [camera]);
  pos.samples = amostras;
  pos.fxaaEnabled = ef.aa === 'fxaa';
  pos.bloomEnabled = Boolean(ef.bloom);
  pos.bloomThreshold = 0.72;
  pos.bloomWeight = bloomBase * bloomForca * 1.8;
  pos.bloomKernel = 64;
  pos.bloomScale = 0.5;

  pos.imageProcessingEnabled = true;
  const tm = TONEMAPPERS[ef.tonemapping];
  pos.imageProcessing.toneMappingEnabled = tm !== null && tm !== undefined;
  if (pos.imageProcessing.toneMappingEnabled) {
    pos.imageProcessing.toneMappingType = tm;
  }
  const exp = Number(ef.exposicao ?? 0.5);
  const expBase = Number(ctx.exposicaoBase ?? 1.0);
  pos.imageProcessing.exposure = expBase * Math.pow(2, exp - 0.5);
  pos.imageProcessing.contrast = Number(ef.contraste ?? 1.0);

  const sat = Number(ef.saturacao ?? 1.08);
  if (Math.abs(sat - 1.0) > 0.005) {
    const cc = new curvas.ColorCurves();
    cc.globalSaturation = (sat - 1.0) * 100;
    pos.imageProcessing.colorCurvesEnabled = true;
    pos.imageProcessing.colorCurves = cc;
  } else {
    pos.imageProcessing.colorCurvesEnabled = false;
  }

  pos.sharpenEnabled = Boolean(ef.nitidez_cas);
  pos.sharpen.edgeAmount = 0.45;
  pos.sharpen.colorAmount = 1.0;

  pos.imageProcessing.vignetteEnabled = Boolean(ef.vinheta);
  pos.imageProcessing.vignetteWeight = 1.2;
  pos.imageProcessing.vignetteStretch = 0.2;

  pos.imageProcessing.ditheringEnabled = Boolean(ef.deband);
  pos.chromaticAberrationEnabled = Boolean(ef.aberracao);
  if (ef.aberracao) pos.chromaticAberration.aberrationAmount = 22;

  pos.grainEnabled = Boolean(ef.film_grain);
  if (ef.film_grain) {
    pos.grain.intensity = 22;
    pos.grain.animated = true;
  }

  pos.depthOfFieldEnabled = Boolean(ef.dof);
  pos.depthOfFieldBlurLevel = DepthOfFieldEffectBlurLevel.Medium;
  desfazer.push(() => pos.dispose());

  if (ef.motion_blur) {
    // Usa modo SCREEN_BASED (`isObjectBased = false`): no Babylon 9.39.0 o modo OBJECT_BASED
    // causa tela preta em WebGPU (`normalize(vec2f(0))` -> NaN em ShadersWGSL/motionBlur.fragment.js:15),
    // conflita com TAA (`#if PREPASS_VELOCITY` vs `#elif PREPASS_VELOCITY_LINEAR`) e faz malhas
    // InstancedMesh sumirem no passe de velocidade em WebGL2 com MSAA 4×.
    const m = new movimento.MotionBlurPostProcess(
      'movimento', cena, 1.0, camera, undefined, undefined, false, MEIO_FLOAT, true, false,
    );
    m.isObjectBased = false;
    m.motionStrength = 1.0;
    m.motionBlurSamples = 32;
    if (cena.prePassRenderer) {
      cena.prePassRenderer.samples = amostras;
      cena.prePassRenderer.markAsDirty();
    }
    desfazer.push(() => m.dispose(camera));
  }

  ctx.posPipeline = { pos, ssr: ssrPipe, desfazer: desfazer.reverse() };
  recompilarFontesDoGlobo(ctx);
  focarDof(ctx);
}

/**
 * Bug #11 (skill babylon-9-webgpu-benchmark): as InstancedMesh do globo desenham pelas malhas-fonte, que ficam
 * no AssetContainer, fora de `scene.meshes`. Quando o PrePass muda de alvos (o SSR acrescenta a refletividade),
 * o Babylon 9.39 marca para recompilar só as submalhas de `scene.meshes` (`Material._markAllSubMeshesAsDirty`).
 * As fontes ficavam com o shader de 3 saídas num MRT de 4 ou 5 alvos: no WebGPU o pipeline do `sceneprePassRT`
 * é inválido e a cena fica preta; no WebGL2 os alvos extras ficam indefinidos. Resetar o cache de desenho
 * delas aqui, entre quadros, basta: o `scene.render` atualiza o PrePass antes de desenhar qualquer malha.
 */
function recompilarFontesDoGlobo(ctx) {
  for (const m of ctx.globoContainer?.meshes ?? []) m.resetDrawCache?.();
}

/** Aplica todo o estado efetivo do contrato v4 e devolve `efeitos_efetivos`. */
export function aplicarEfeitos(ctx, pedido, apenasLuzes = false) {
  const ind = indisponiveis(ctx.caminho);
  const ef = {};
  for (const [k, v] of Object.entries(pedido)) {
    ef[k] = ind[k] && typeof v === 'boolean' ? false : v;
  }
  if (ind[`aa:${ef.aa}`]) ef.aa = melhorAA(ctx.painelJson, ctx.caminho);
  if (ind[`tonemapping:${ef.tonemapping}`]) ef.tonemapping = 'aces';

  const comEstudio = Boolean(ef.estudio ?? true);
  const tema = String(ef.tema ?? 'escuro');
  const escuro = tema !== 'claro';

  for (const m of ctx.estudioMeshes) m.setEnabled(comEstudio);
  ctx.pisoSimples.setEnabled(!comEstudio);

  const fator = ctx.fator;
  const calTema = ctx.painelJson?.calibracao?.babylon?.[tema];
  const calBase = calTema?.base ?? {};
  const areaForca = Number(ef.area_forca ?? 1.0);
  const holofotesForca = Number(ef.holofotes_forca ?? 1.0);
  const neonForca = Number(ef.neon_forca ?? 1.0);
  const iblForca = Number(ef.ibl_forca ?? 1.0);
  const comNeon = Boolean(ef.neon ?? true);
  const comArea = Boolean(ef.luz_area ?? false);
  const comSombras = Boolean(ef.sombras ?? false);
  const c1 = CORES_LED[ef.cor_led_principal] ?? CORES_LED.ciano;
  const c2 = CORES_LED[ef.cor_led_secundaria] ?? CORES_LED.ouro;

  // Luzes do modo Só Chão (Mínima / Estúdio OFF).
  for (let i = 0; i < ctx.luzesAntes.length; i++) {
    const d = ctx.luzesAntes[i];
    d.setEnabled(!comEstudio);
    d.shadowEnabled = !comEstudio && i === 0 && comSombras;
    if (d.metadata?.sombra) {
      d.metadata.sombra.getShadowMap().refreshRate = (!comEstudio && i === 0 && comSombras) ? 1 : 0;
    }
  }

  // Luz ambiente (espelho do AmbientLight do Bevy / AmbientMode.Flat da Unity):
  // quando IBL = OFF, usa um RawCubeTexture 1x1 de cor lisa (sem HDRI) para que metais (metallic = 0.98)
  // não fiquem #000000 absoluto, mantendo 0 custo de cubemap e sem estragar clearCoat.
  ctx.luzAmbiente.setEnabled(false);
  ctx.luzAmbiente.intensity = 0;
  if (ef.ibl) {
    ctx.cena.environmentTexture = ctx.hdrTexture;
    const iblMult = typeof calBase.ibl_forca === 'number'
      ? calBase.ibl_forca
      : ctx.iblBase * (escuro ? 1.0 : 2.5);
    ctx.cena.environmentIntensity = iblMult * iblForca;
    const ambInt = 14 * fator * (escuro ? 0.0 : 0.45);
    ctx.cena.ambientColor = Color3.FromArray([0.55, 0.70, 0.95]).toLinearSpace().scale(ambInt);
  } else {
    ctx.cena.environmentTexture = ctx.envFlatTexture ?? null;
    ctx.cena.environmentIntensity = (comEstudio ? (escuro ? 0.14 : 0.42) : 0.55) * iblForca;
    const ambCor = comEstudio
      ? Color3.FromArray(escuro ? [0.55, 0.70, 0.95] : [0.95, 0.96, 1.0]).toLinearSpace()
      : Color3.White();
    const ambInt = (comEstudio ? (escuro ? 14 : 42) : 80) * fator * iblForca;
    ctx.cena.ambientColor = ambCor.scale(ambInt);
  }
  if (ctx.posPipeline?.ssr) {
    ctx.posPipeline.ssr.environmentTexture = ef.ibl ? ctx.hdrTexture : ctx.envFlatTexture;
  }

  // Fundo da cena conforme tema / Estúdio.
  if (!comEstudio) {
    ctx.cena.clearColor = new Color4(0.22, 0.24, 0.28, 1);
  } else if (escuro) {
    const f = Color3.FromArray([0.015, 0.022, 0.042]).toLinearSpace();
    ctx.cena.clearColor = new Color4(f.r, f.g, f.b, 1);
  } else {
    ctx.cena.clearColor = new Color4(0.46, 0.51, 0.58, 1);
  }

  // Luzes de área (softboxes + telão).
  const areaBaseMult = typeof calBase.area_forca === 'number' ? calBase.area_forca : 1.0;
  for (const [nome, l] of ctx.luzesArea.entries()) {
    l.setEnabled(comEstudio && comArea);
    const inten = (ctx.luzesBase.get(nome) ?? l.intensity) * areaBaseMult * areaForca;
    l.intensity = inten;
    let cor = l.diffuse.clone();
    if (nome === 'softbox_esq') cor = corLinear(escuro ? [0.96, 0.92, 0.86] : [1.0, 0.98, 0.95]).toLinearSpace();
    else if (nome === 'softbox_dir') cor = escuro ? corLinear(c1) : corLinear([0.88, 0.95, 1.0]).toLinearSpace();
    else if (nome === 'telao') cor = escuro ? corLinear(c1) : corLinear([0.65, 0.85, 1.0]).toLinearSpace();
    l.diffuse = cor;
    // Em computeAreaSpecularLighting (Babylon 9.39), vLightSpecular entra em (1 - specularColor),
    // gerando canais negativos (tom avermelhado no pódio/piso) e estouro quadrático se intensity*specular > 1.
    const ganhoSpec = inten > 0.90 ? 0.90 / inten : 1.0;
    l.specular = cor.scale(ganhoSpec);
  }

  // Holofotes principais (key, rim).
  const holoBaseMult = typeof calBase.holofotes_forca === 'number' ? calBase.holofotes_forca : 1.0;
  for (const [nome, l] of ctx.luzesPrincipais.entries()) {
    l.setEnabled(comEstudio);
    const escMult = escuro ? 1.0 : 1.35;
    l.intensity = (ctx.luzesBase.get(nome) ?? l.intensity) * escMult * holoBaseMult * holofotesForca;
    if (l.metadata?.sombra) {
      l.shadowEnabled = comEstudio && comSombras;
      l.metadata.sombra.getShadowMap().refreshRate = (comEstudio && comSombras) ? 1 : 0;
    }
  }

  // Luzes de show + feixes volumétricos focais (desligados nos presets; ativos no Personalizado).
  const comFog = comEstudio && Boolean(ef.feixes_volumetricos);
  ctx.atualizarMaxLuzes?.(comFog ? 9 : 5);
  for (const [nome, l] of ctx.luzesShow.entries()) {
    l.setEnabled(comFog);
    l.intensity = (ctx.luzesBase.get(nome) ?? l.intensity) * (escuro ? 1.0 : 0.65) * holofotesForca;
    if (nome === 'show_esq') {
      const col = escuro ? corLinear(c1) : Color3.FromArray([0.90, 0.96, 1.0]).toLinearSpace();
      l.diffuse = col;
      l.specular = col;
    } else if (nome === 'show_dir') {
      const col = escuro ? corLinear(c2) : Color3.FromArray([1.0, 0.96, 0.90]).toLinearSpace();
      l.diffuse = col;
      l.specular = col;
    } else if (nome === 'banho_esq') {
      const col = corLinear(c2);
      l.diffuse = col;
      l.specular = col;
    } else if (nome === 'banho_dir') {
      const col = corLinear(c1);
      l.diffuse = col;
      l.specular = col;
    }
  }
  if (ctx.luzNeon) {
    ctx.luzNeon.setEnabled(comNeon && comFog);
    ctx.luzNeon.diffuse = corLinear(c1);
    ctx.luzNeon.specular = corLinear(c1);
    ctx.luzNeon.intensity = (ctx.luzesBase.get('neon_globo') ?? ctx.luzNeon.intensity) * (escuro ? 1.0 : 0.5) * neonForca;
  }

  // Volumetric Lighting oficial do Babylon.js 9.0 (FrameGraph + FrameGraphLightingVolumeTask +
  // FrameGraphVolumetricLightingTask com WebGPU Compute Shaders), carregado sob demanda só quando ligado.
  const desligouVol = Boolean(ctx.volumetriaAtiva) && !comFog;
  ctx.sincronizarVolumetriaFG?.(comFog, ef, escuro, c1, c2, holofotesForca);

  // Neons dos globos (liga/desliga no nó + emissivo no material).
  for (const no of ctx.nosNeonGlobo) no.setEnabled(comNeon);

  // Filtro de sombras em todos os ShadowGenerators.
  aplicarFiltroSombras(ctx.geradoresSombra, String(ef.filtro_sombras ?? 'pcf_medio'));

  atualizarMateriaisTema(ctx, ef, escuro, c1, c2, neonForca, areaForca, holofotesForca);

  // Escala de resolução (hardware scaling).
  const esc = Number(ef.escala ?? 1);
  if (esc > 0) ctx.engine.setHardwareScalingLevel(ctx.nivelDeEscalaBase / esc);

  if (!comFog) {
    if (!apenasLuzes || desligouVol) {
      montarPos(ctx, ef);
    }
  } else {
    // Quando o FrameGraph de volumetria está ativo, desativa os pipelines legados para evitar duplo render.
    for (const desfazer of ctx.posPipeline?.desfazer ?? []) desfazer();
    ctx.posPipeline = null;
    ctx.cena.disablePrePassRenderer?.();
    ctx.cena.disableGeometryBufferRenderer?.();
  }

  ctx.atualizarTvsECam2?.();
  return ef;
}
