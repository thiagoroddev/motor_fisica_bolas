// Benchmark de engines (E11 · TASK-SPIKE-018): cena completa em Babylon.js 9.39 (WebGPU/WebGL2),
// alinhada ao Bevy (src/sorteio/), Godot (TASK-SPIKE-021/016) e guia PARIDADE_ENGINES.md.

import { Engine } from '@babylonjs/core/Engines/engine.js';
import { WebGPUEngine } from '@babylonjs/core/Engines/webgpuEngine.js';
import { Scene } from '@babylonjs/core/scene.js';
import { Tools } from '@babylonjs/core/Misc/tools.js';
import { Vector3, Quaternion } from '@babylonjs/core/Maths/math.vector.js';
import { Color3, Color4 } from '@babylonjs/core/Maths/math.color.js';
import { Viewport } from '@babylonjs/core/Maths/math.viewport.js';
import { FreeCamera } from '@babylonjs/core/Cameras/freeCamera.js';
import { SpotLight } from '@babylonjs/core/Lights/spotLight.js';
import { PointLight } from '@babylonjs/core/Lights/pointLight.js';
import { HemisphericLight } from '@babylonjs/core/Lights/hemisphericLight.js';
import { DirectionalLight } from '@babylonjs/core/Lights/directionalLight.js';
import { RectAreaLight } from '@babylonjs/core/Lights/rectAreaLight.js';
import { Light } from '@babylonjs/core/Lights/light.js';
import { ShadowGenerator } from '@babylonjs/core/Lights/Shadows/shadowGenerator.js';
import { TransformNode } from '@babylonjs/core/Meshes/transformNode.js';
import { CreateGround } from '@babylonjs/core/Meshes/Builders/groundBuilder.js';
import { HDRCubeTexture } from '@babylonjs/core/Materials/Textures/hdrCubeTexture.js';
import { RawCubeTexture } from '@babylonjs/core/Materials/Textures/rawCubeTexture.js';
import { DynamicTexture } from '@babylonjs/core/Materials/Textures/dynamicTexture.js';
import { RenderTargetTexture } from '@babylonjs/core/Materials/Textures/renderTargetTexture.js';
import { Texture } from '@babylonjs/core/Materials/Textures/texture.pure.js';
import { Layer } from '@babylonjs/core/Layers/layer.js';
import { PBRMaterial } from '@babylonjs/core/Materials/PBR/pbrMaterial.js';
import { StandardMaterial } from '@babylonjs/core/Materials/standardMaterial.js';
import { AppendSceneAsync, LoadAssetContainerAsync } from '@babylonjs/core/Loading/sceneLoader.js';
import { SceneLoaderFlags } from '@babylonjs/core/Loading/sceneLoaderFlags.js';
import { registerBuiltInLoaders } from '@babylonjs/loaders/dynamic.js';

import { escolherCaminho } from './_e2/caminho.js';
import { papelDaMalha, poseDasPecas, NOS_ANIMADOS, QUADRO_BOLAS, BOLAS } from './_e2/cena.js';
import { prepararBolas, montarOraculo } from './_e2/bola.js';
import { BolasInstanciadas } from './bola_instanciada.js';
import { carregarInfoReferencia, PoolFisica } from './reprodutor.js';
import { IMPLEMENTADAS, aplicarEfeitos, carregarModulosPos, focarDof, indisponiveis, melhorAA } from './efeitos.js';
import { PainelUI } from './painel.js';
import { Medida } from './medida.js';

const MAX_GLOBOS = 7;
const ESPACAMENTO_GLOBOS_M = 1.02;
const BLOCO_INICIAL_S = 0.25;
const PIVO_CAMERA_MESA = new Vector3(0.0, 0.9367, 0.2782);
const AVANCO_LENTE_PIP_M = 0.050;
const ALVO_CATRACA_PIP = new Vector3(0.001, 0.905, 0.055);
const ALVO_PADRAO_PIP = new Vector3(0.001, 0.736, 0.300);

const CAMERAS_V4 = ['geral_3_4', 'globo1_catraca', 'globo1_frontal', 'geral_frente', 'geral_movel'];
const GRUPO_GERAL = ['geral_3_4', 'geral_frente', 'geral_movel'];
const GRUPO_GLOBO = ['globo_frontal', 'globo_catraca', 'globo_3_4'];

function lerArgsUrl() {
  const map = new Map();
  const q = new URLSearchParams(location.search);
  const h = new URLSearchParams(location.hash.slice(1));
  for (const [k, v] of [...q.entries(), ...h.entries()]) {
    map.set(k, v === '' ? true : v);
  }
  return map;
}

const args = lerArgsUrl();
const oraculo = args.has('oraculo');

Tools.CDNBaseUrl = new URL('vendor', location.href).href;
registerBuiltInLoaders();
SceneLoaderFlags.ShowLoadingScreen = false;

const canvas = document.getElementById('tela');
const escolha = await escolherCaminho({ forcarWebgl2: args.has('webgl2') });
let caminho = escolha.caminho;
let adapterInfo = null;

if (navigator.gpu && caminho === 'webgpu') {
  try {
    const ad = await navigator.gpu.requestAdapter();
    if (ad?.info) adapterInfo = ad.info;
  } catch { /* ignorado */ }
}

let engine;
if (caminho === 'webgpu') {
  try {
    engine = new WebGPUEngine(canvas, { antialias: true, adaptToDeviceRatio: true, setMaximumLimits: true });
    await engine.initAsync();
  } catch (erro) {
    console.warn('WebGPU falhou, recuando para WebGL2:', erro);
    engine?.dispose();
    engine = null;
    caminho = 'webgl2';
    escolha.motivo = `initAsync falhou: ${erro}`;
  }
}
engine ??= new Engine(canvas, true, { adaptToDeviceRatio: true, preserveDrawingBuffer: true, stencil: true });
const nivelDeEscalaBase = engine.getHardwareScalingLevel();
addEventListener('resize', () => {
  engine.resize();
  if (ctx.volumetriaAtiva && ctx.volumetriaFG?.fg) {
    ctx.volumetriaFG.fg.buildAsync().catch(() => {});
  }
});

const fetchJson = (url) => fetch(url).then((r) => r.json());
const fetchText = (url) => fetch(url).then((r) => r.text());

const [cenaJson, bolaJson, bolaWgsl, painelJson, globoCfg, infoRef, modulosPos] = await Promise.all([
  fetchJson('cena/cena.json'),
  fetchJson('cena/bola/bola.json'),
  fetchText('cena/bola/bola.wgsl'),
  fetchJson('painel.json'),
  fetchJson('cena/globo_stresa.json'),
  oraculo ? Promise.resolve({ sementes: ['1'], esperados: [''] }) : carregarInfoReferencia('fisica.worker.js'),
  oraculo ? Promise.resolve(null) : carregarModulosPos(caminho),
]);

const cena = new Scene(engine);
cena.useRightHandedSystem = true;
cena.skipPointerMovePicking = true;
cena.defaultMaterial = new PBRMaterial('padrao', cena);

const ctx = {
  engine,
  canvas,
  cena,
  caminho,
  caminhoMotivo: escolha.motivo,
  adapterInfo,
  versaoEngine: Engine.Version,
  nivelDeEscalaBase,
  cenaJson,
  bolaJson,
  painelJson,
  fator: cenaJson.exposicao.fator_linear,
  ganhoEmissivo: args.has('emissivo') ? Number(args.get('emissivo')) : 1.0,
  exposicaoBase: args.has('exposicao') ? Number(args.get('exposicao')) : 1.0,
  passoHz: Number(globoCfg.simulacao?.hz ?? 240),
  subpassos: Number(globoCfg.simulacao?.subpassos ?? 4),
  rpmRoda: Number(globoCfg.roda_de_pas?.rpm ?? 57),
  rpmRodaLento: Number(globoCfg.roda_de_pas?.rpm_lento ?? 27),
  rpmAgitador: Number(globoCfg.agitador?.rpm ?? 57),
  rpmAgitadorLento: Number(globoCfg.agitador?.rpm_lento ?? 27),
  modulosPos,
  posPipeline: null,
  hdrTexture: null,
  envFlatTexture: null,
  volumetriaFG: null,
  volumetriaAtiva: false,
  volumetriaAssinatura: '',
  maxLuzesAtuais: 5,
  iblBase: cenaJson.ambiente.intensidade * cenaJson.exposicao.fator_linear,
  luzAmbiente: null,
  luzesAntes: [],
  luzesArea: new Map(),
  luzesPrincipais: new Map(),
  luzesShow: new Map(),
  luzesBase: new Map(),
  luzNeon: null,
  geradoresSombra: [],
  estudioMeshes: [],
  pisoSimples: null,
  materiaisPorPapel: new Map(),
  nosNeonGlobo: [],

  camera: null,
  cameraAtual: 0,
  vistaNome: 'geral_3_4',
  grupoGeral: true,
  globoFocado: 0,
  indiceNoGrupo: 0,
  camAlvo: new Vector3(0, 0.98, 0.05),
  camYaw: -0.35,
  camPitch: 0.10,
  camDistancia: 2.15,
  camMovelT: -1,

  cam2: null,
  cam2Rtt: null,
  cam2Layer: null,
  cam2PipViewport: null,
  cam2Ativa: false,
  cam2PreviewManual: false,
  cam2CapturaAtiva: false,
  cam2CaudaS: 0,
  cam2AlvoSuave: ALVO_CATRACA_PIP.clone(),
  matTvAoVivo: null,
  matTvDesligada: null,

  nGlobos: Math.max(1, Math.min(MAX_GLOBOS, Number(args.get('globos') ?? 1) || 1)),
  globosCena: [],
  globoContainer: null,
  recursosBola: null,
  bolasInst: null,
  fisica: new PoolFisica({ urlWorker: 'fisica.worker.js', infoReferencia: infoRef }),

  tocando: false,
  pausado: false,
  escalaTempo: 1.0,
  tempoSimS: 0,
  inicioMedidaMs: 0,
  esperandoBloco: false,
  tocarInicioPendente: false,
  conclusaoTocada: false,

  modoReproduzir: args.has('reproduzir'),
  sementeCliStr: args.has('semente') ? String(args.get('semente')) : '',
  reproducaoInfo: {
    ativo: false,
    localidade: 'Sorteio de referência (ISA), --',
    altitudeM: 0,
    temperaturaC: 20,
    pressaoHpa: 1013.2,
    umidadePct: 50,
    origemClima: 'padrão do motor (sem clima salvo)',
    modoFisica: 'Padrão ISA',
  },

  musicaAtiva: !args.has('sem-audio'),
  volumeLin: 0.32,
  audios: {},
  estado: {},
  efeitosPedidos: {},
  efeitosEfetivos: {},
  presetOrigem: 'media',
  personalizado: false,
  marcasMs: {
    engine_pronta: Math.round(performance.now()),
    modelos_carregados: null,
    fisica_pronta: null,
    primeiro_quadro: null,
  },
  quadrosDesenhados: 0,
  medida: new Medida(),
  painel: null,
};

if (oraculo) {
  const recursosBola = prepararBolas({ cena, bola: bolaJson, wgsl: bolaWgsl, urlGlifos: 'cena/bola/glifos_sdf.png', oraculo: true });
  ctx.recursosBola = recursosBola;
  montarOraculo({ cena, ...recursosBola, raio: bolaJson.raio_m });
  cena.imageProcessingConfiguration.toneMappingEnabled = false;
  cena.imageProcessingConfiguration.exposure = 1;
  document.getElementById('ui').classList.add('oculto');
  engine.runRenderLoop(() => cena.render());
} else {
  ctx.bolasInst = new BolasInstanciadas({ cena, bola: bolaJson, wgsl: bolaWgsl, urlGlifos: 'cena/bola/glifos_sdf.png', maxGlobos: MAX_GLOBOS });
  await inicializarCena();
}

function criarMaterialTv2d(slot) {
  const tex = new DynamicTexture(`tv2d_${slot}`, { width: 480, height: 300 }, cena, false);
  const mat = new StandardMaterial(`mat_tv2d_${slot}`, cena);
  mat.emissiveTexture = tex;
  mat.diffuseColor = Color3.Black();
  mat.specularColor = Color3.Black();
  mat.disableLighting = true;
  return { tex, mat };
}

function desenharTv2d(inst, numero) {
  if (inst.tv2dNumero === numero) return;
  inst.tv2dNumero = numero;
  const dt = inst.tv2d.tex;
  const c2d = dt.getContext();
  c2d.fillStyle = '#091227';
  c2d.fillRect(0, 0, 480, 300);
  c2d.fillStyle = '#ebc77a';
  c2d.fillRect(0, 0, 480, 6);
  c2d.fillStyle = '#5cd4ff';
  c2d.fillRect(0, 294, 480, 6);

  c2d.textAlign = 'center';
  c2d.textBaseline = 'middle';
  if (numero <= 0) {
    c2d.fillStyle = '#f0cc7d';
    c2d.font = 'bold 34px system-ui, sans-serif';
    c2d.fillText('AGUARDANDO', 240, 126);
    c2d.fillStyle = '#f2f7ff';
    c2d.font = '600 26px system-ui, sans-serif';
    c2d.fillText('SORTEIO', 240, 178);
  } else {
    c2d.fillStyle = '#f0cc7d';
    c2d.font = 'bold 30px system-ui, sans-serif';
    c2d.fillText('BOLA SORTEADA', 240, 44);

    const pal = bolaJson.cores_da_bola.paleta_por_final[String(numero % 10)];
    const clara = pal[0] > 0.85 && pal[1] > 0.85 && pal[2] > 0.80;
    const rgb = `rgb(${Math.round(pal[0] * 255)}, ${Math.round(pal[1] * 255)}, ${Math.round(pal[2] * 255)})`;
    c2d.beginPath();
    c2d.arc(240, 145, 62, 0, Math.PI * 2);
    c2d.fillStyle = rgb;
    c2d.fill();
    c2d.lineWidth = 4;
    c2d.strokeStyle = '#f5f7ff';
    c2d.stroke();

    c2d.beginPath();
    c2d.arc(240, 145, 38, 0, Math.PI * 2);
    c2d.fillStyle = clara ? '#1e2126' : '#f7f2e6';
    c2d.fill();

    c2d.fillStyle = clara ? '#f7f2e6' : '#14171c';
    c2d.font = 'bold 40px system-ui, sans-serif';
    c2d.fillText(String(numero).padStart(2, '0'), 240, 147);

    c2d.fillStyle = '#f2f7ff';
    c2d.font = 'bold 26px system-ui, sans-serif';
    c2d.fillText(`BOLA ${String(numero).padStart(2, '0')}`, 240, 250);
  }
  dt.update();
}

function registrarPapelMaterial(mat, papel) {
  if (!papel) return;
  let arr = ctx.materiaisPorPapel.get(papel);
  if (!arr) {
    arr = [];
    ctx.materiaisPorPapel.set(papel, arr);
  }
  if (!arr.includes(mat)) arr.push(mat);
}

function criarInstanciaGlobo(slot) {
  const raiz = new TransformNode(`globo_slot_${slot}`, cena);
  // Usa InstancedMesh para todas as malhas do globo (batching de 1..7 globos em 1 draw call por malha),
  // clonando apenas tv_mesa_tela para permitir material independente (TV 2D vs CAM 2 ao vivo).
  const inst = ctx.globoContainer.instantiateModelsToScene(
    (n) => `${n}_g${slot}`,
    false,
    { doNotInstantiate: (no) => no.name.startsWith('tv_mesa_tela') },
  );
  for (const root of inst.rootNodes) root.parent = raiz;

  const nomesAnimadosSlot = new Set(NOS_ANIMADOS.map((n) => `${n}_g${slot}`));
  const ehDescendenteAnimado = (no) => {
    let cur = no;
    while (cur && cur !== raiz) {
      if (nomesAnimadosSlot.has(cur.name)) return true;
      cur = cur.parent;
    }
    return false;
  };

  const tvTelas = [];
  const neonNos = [];
  const malhasSombra = [];
  const malhasCam2 = [ctx.bolasInst.malha];
  const malhasEstaticas = [];
  const tv2d = criarMaterialTv2d(slot);

  const visitar = (no) => {
    const meshes = [];
    if (no.getChildMeshes) meshes.push(...no.getChildMeshes(false));
    if (no.material) meshes.push(no);
    for (const m of meshes) {
      m.isPickable = false;
      if (!ehDescendenteAnimado(m)) malhasEstaticas.push(m);
      if (m.name.startsWith('tv_mesa_tela')) {
        tvTelas.push(m);
        m.material = tv2d.mat;
        m.receiveShadows = false;
        continue;
      }
      malhasCam2.push(m);
      const baseNome = m.name.replace(/_g\d+$/, '');
      const paiNome = m.parent?.name?.replace(/_g\d+$/, '');
      const papel = papelDaMalha(cenaJson, baseNome, paiNome);
      if (papel?.startsWith('neon_globo')) {
        ctx.nosNeonGlobo.push(m);
        neonNos.push(m);
      }
      if (m.material) registrarPapelMaterial(m.material, papel);
      m.receiveShadows = true;
      if (!(m.material?.needAlphaBlending?.() ?? false)) {
        malhasSombra.push(m);
        for (const sg of ctx.geradoresSombra) sg.addShadowCaster(m, false);
      }
    }
  };
  for (const r of inst.rootNodes) visitar(r);

  const allNodes = [];
  const coletar = (n) => {
    allNodes.push(n);
    for (const ch of n.getChildren?.() ?? []) coletar(ch);
  };
  for (const r of inst.rootNodes) coletar(r);

  const pecas = {};
  const originais = {};
  for (const nome of NOS_ANIMADOS) {
    const alvo = allNodes.find((n) => n.name === `${nome}_g${slot}`);
    if (!alvo) continue;
    alvo.rotationQuaternion ??= Quaternion.FromEulerVector(alvo.rotation);
    pecas[nome] = alvo;
    originais[nome] = {
      posicao: alvo.position.asArray(),
      rotacao: alvo.rotationQuaternion.asArray(),
      escala: alvo.scaling.asArray(),
    };
  }

  const entry = {
    slot,
    raiz,
    inst,
    pecas,
    originais,
    tvTelas,
    tv2d,
    tv2dNumero: -1,
    neonNos,
    malhasSombra,
    malhasCam2,
    malhasEstaticas,
    capturando: false,
    caudaS: 0,
    quadro: null,
    quadroAplicadoT: -1,
    sorteadoAnt: 0,
    estadoAnt: -1,
    sementeStr: '1',
  };
  desenharTv2d(entry, 0);
  return entry;
}

function destruirInstanciaGlobo(inst) {
  for (const sg of ctx.geradoresSombra) {
    for (const m of inst.malhasSombra) sg.removeShadowCaster(m, false);
  }
  for (const no of inst.neonNos) {
    const idx = ctx.nosNeonGlobo.indexOf(no);
    if (idx >= 0) ctx.nosNeonGlobo.splice(idx, 1);
  }
  inst.tv2d.tex.dispose();
  inst.tv2d.mat.dispose();
  inst.inst.dispose();
  inst.raiz.dispose();
}

function aplicarMaxLuzesMateriais(limite = 5) {
  const blocos = engine.getCaps().maxUniformBuffersPerShaderStage;
  const maxL = Math.min(limite, blocos ? Math.max(4, blocos - 4) : limite);
  ctx.maxLuzesAtuais = maxL;
  const mats = new Set([...cena.materials, ...(ctx.globoContainer?.materials ?? [])]);
  for (const m of mats) {
    if ('maxSimultaneousLights' in m && m.maxSimultaneousLights !== maxL) m.maxSimultaneousLights = maxL;
    if (m instanceof PBRMaterial) m.ambientColor = Color3.White();
  }
}

function criarEnvFlatTexture() {
  // Cubemap 1x1 por face (cinza-azulado neutro suave) usado quando IBL = OFF (Mínima / Estúdio OFF),
  // garantindo que metais (metallic ~0.98) reflitam a luz ambiente uniforme em vez de #000000 absoluto.
  const px = new Uint8Array([178, 188, 202, 255]);
  const faces = [px, px, px, px, px, px];
  const tex = new RawCubeTexture(cena, faces, 1, 5, 0, false, false, Texture.BILINEAR_SAMPLINGMODE);
  tex.gammaSpace = true;
  return tex;
}

async function sincronizarVolumetriaFG(ativo, ef, escuro, c1, c2, holofotesForca) {
  if (!ativo) {
    ctx.volumetriaAtiva = false;
    ctx.volumetriaAssinatura = '';
    ctx.volumetriaFG?.desativar();
    return;
  }
  const assinatura = `${ctx.nGlobos}|${Boolean(ef.sombras)}|${Boolean(ef.bloom)}|${Boolean(ef.aberracao)}|${Boolean(ef.film_grain)}|${Boolean(ef.nitidez_cas)}|${ef.aa}`;
  if (ctx.volumetriaAtiva && ctx.volumetriaFG?.fg && ctx.volumetriaAssinatura === assinatura) {
    ctx.volumetriaFG.atualizarParametros(ef, escuro, c1, c2, holofotesForca);
    return;
  }
  ctx.volumetriaAtiva = true;
  ctx.volumetriaAssinatura = assinatura;
  try {
    if (!ctx.volumetriaFG) {
      const { GerenciadorVolumetriaFG } = await import('./volumetria_fg.js');
      ctx.volumetriaFG = new GerenciadorVolumetriaFG(ctx);
    }
    if (!ctx.volumetriaAtiva) return;
    await ctx.volumetriaFG.ativar(ef, escuro, c1, c2, holofotesForca);
  } catch (erro) {
    console.warn('FrameGraph Volumetric Lighting falhou:', erro);
    ctx.volumetriaAtiva = false;
    ctx.volumetriaAssinatura = '';
    ctx.volumetriaFG?.desativar();
  }
}

async function inicializarCena() {
  const fator = ctx.fator;
  ctx.luzAmbiente = new HemisphericLight('ambiente', new Vector3(0, 1, 0), cena);
  const corAmb = Color3.FromArray([0.55, 0.70, 0.95]).toLinearSpace();
  ctx.luzAmbiente.diffuse = corAmb;
  ctx.luzAmbiente.groundColor = corAmb;
  ctx.luzAmbiente.specular = Color3.Black();
  ctx.luzAmbiente.intensity = 0;

  // Estúdio + globo container carregados em paralelo.
  const [, globoContainer] = await Promise.all([
    AppendSceneAsync(new URL('cena/web-compacta/estudio.glb', location.href).href, cena),
    LoadAssetContainerAsync(new URL('cena/web-compacta/globo.glb', location.href).href, cena),
  ]);
  ctx.globoContainer = globoContainer;
  for (const m of globoContainer.meshes) {
    m.isPickable = false;
    m.receiveShadows = !m.name?.startsWith('tv_mesa_tela');
    if (m.name?.startsWith('tv_mesa_tela')) {
      const uv = m.getVerticesData('uv');
      if (uv) {
        const novo = new Float32Array(uv.length);
        for (let i = 0; i < uv.length; i += 2) {
          novo[i] = uv[i];
          novo[i + 1] = 1 - uv[i + 1];
        }
        m.setVerticesData('uv', novo, false);
      }
    }
  }
  ctx.marcasMs.modelos_carregados = Math.round(performance.now());

  const sombraEstudio = [];
  let matUplightPri = null;
  let matUplightSec = null;
  for (const m of cena.meshes) {
    if (m === ctx.bolasInst.malha || !m.material) continue;
    m.isPickable = false;
    ctx.estudioMeshes.push(m);
    let papel = papelDaMalha(cenaJson, m.name, m.parent?.name);
    if (!papel && m.name.startsWith('holofote_lente')) {
      papel = 'holofote_lente';
    } else if (!papel && m.name.startsWith('uplight_lente_')) {
      const idxUp = Number(m.name.slice('uplight_lente_'.length)) || 0;
      const ehPri = idxUp % 2 === 0;
      papel = ehPri ? 'uplight_lente_primario' : 'uplight_lente_secundario';
      if (ehPri) {
        matUplightPri ??= m.material.clone('mat_uplight_lente_pri');
        m.material = matUplightPri;
      } else {
        matUplightSec ??= m.material.clone('mat_uplight_lente_sec');
        m.material = matUplightSec;
      }
    }
    registrarPapelMaterial(m.material, papel);
    m.receiveShadows = true;
    m.computeWorldMatrix(true);
    m.freezeWorldMatrix();
    m.doNotSyncBoundingInfo = true;
    if (!(m.material.needAlphaBlending?.() ?? false)) sombraEstudio.push(m);
  }

  // Piso simples do modo Só Chão (Estúdio OFF).
  const piso = CreateGround('piso_simples', { width: 24, height: 24 }, cena);
  const matPiso = new PBRMaterial('mat_piso_simples', cena);
  matPiso.albedoColor = Color3.FromArray([0.18, 0.20, 0.24]).toLinearSpace();
  matPiso.roughness = 0.85;
  matPiso.metallic = 0;
  piso.material = matPiso;
  piso.isPickable = false;
  piso.receiveShadows = true;
  piso.computeWorldMatrix(true);
  piso.freezeWorldMatrix();
  piso.setEnabled(false);
  ctx.pisoSimples = piso;

  // Luzes direcionais do modo Só Chão (espelho do Bevy/Godot).
  for (const [comSombra, pos, lux] of [[true, [4, 9, 5], 9000], [false, [-5, 6, -4], 4000]]) {
    const dir = new Vector3(-pos[0], -pos[1], -pos[2]).normalize();
    const d = new DirectionalLight(`antes_${comSombra ? 'key' : 'fill'}`, dir, cena);
    d.position = Vector3.FromArray(pos);
    d.intensityMode = Light.INTENSITYMODE_ILLUMINANCE;
    // No PBRMaterial, INTENSITYMODE_ILLUMINANCE divide por pi; compensa para igualar luminância do Bevy/Godot.
    d.intensity = lux * fator * 2.2;
    d.diffuse = Color3.White();
    d.specular = Color3.White();
    d.setEnabled(false);
    if (comSombra) {
      const sg = new ShadowGenerator(2048, d);
      sg.bias = 0.0005;
      for (const m of sombraEstudio) sg.addShadowCaster(m, false);
      d.metadata = { sombra: sg };
      ctx.geradoresSombra.push(sg);
    }
    ctx.luzesAntes.push(d);
  }

  // Luzes do cena.json (pré-expostas pelo fator).
  for (const luz of cenaJson.luzes) {
    const cor = Color3.FromArray(luz.cor.linear);
    const pos = Vector3.FromArray(luz.posicao);
    let l;
    let baseInt;
    if (luz.tipo === 'spot') {
      l = new SpotLight(luz.nome, pos, Vector3.FromArray(luz.direcao), 2 * luz.angulo_externo_rad, 1, cena);
      l.innerAngle = 2 * luz.angulo_interno_rad;
      l.intensityMode = Light.INTENSITYMODE_LUMINOUSINTENSITY;
      baseInt = luz.intensidade.candela * fator;
    } else if (luz.tipo === 'ponto') {
      l = new PointLight(luz.nome, pos, cena);
      l.intensityMode = Light.INTENSITYMODE_LUMINOUSINTENSITY;
      baseInt = luz.intensidade.candela * fator;
    } else if (luz.tipo === 'area_retangular') {
      const no = new TransformNode(`${luz.nome}_no`, cena);
      no.position = pos;
      no.rotationQuaternion = Quaternion.FromArray(luz.rotacao_xyzw);
      l = new RectAreaLight(luz.nome, Vector3.Zero(), luz.largura_m, luz.altura_m, cena);
      l.parent = no;
      baseInt = luz.intensidade.nits_lambertiana_um_lado * fator;
    } else continue;

    l.intensity = baseInt;
    l.diffuse = cor;
    l.specular = cor;
    if (luz.alcance_m) l.range = luz.alcance_m;
    ctx.luzesBase.set(luz.nome, baseInt);

    if (luz.nome === 'neon_globo') ctx.luzNeon = l;
    else if (luz.papel === 'show') ctx.luzesShow.set(luz.nome, l);
    else if (luz.papel === 'area') ctx.luzesArea.set(luz.nome, l);
    else ctx.luzesPrincipais.set(luz.nome, l);

    // Não cria ShadowGenerator para luzes de show (permanentemente apagadas sem neblina volumétrica).
    if (luz.sombra && luz.papel !== 'show' && l instanceof SpotLight) {
      const sg = new ShadowGenerator(2048, l);
      sg.bias = 0.0005;
      for (const m of sombraEstudio) sg.addShadowCaster(m, false);
      l.metadata = { sombra: sg };
      ctx.geradoresSombra.push(sg);
    }
  }
  for (const sg of ctx.geradoresSombra) sg.addShadowCaster(ctx.bolasInst.malha, false);

  // HDRI (IBL) + ambiente flat 1x1 para IBL OFF.
  // onLoad dispara após HDRFiltering.prefilter() terminar: marca todos os materiais como dirty para
  // recompilar PBR com _prefiltered = true e atualiza o SSR (evita metais escuros/pretos!).
  ctx.envFlatTexture = criarEnvFlatTexture();
  ctx.hdrTexture = new HDRCubeTexture('cena/estudio_tv_ibl.hdr', cena, 256, false, true, false, true, () => {
    ctx.hdrTexture.rotationY = Math.PI;
    cena.markAllMaterialsAsDirty(1);
    if (ctx.posPipeline?.ssr && ctx.efeitosEfetivos?.ibl) {
      ctx.posPipeline.ssr.environmentTexture = ctx.hdrTexture;
    }
  });
  ctx.hdrTexture.rotationY = Math.PI;
  cena.environmentTexture = ctx.hdrTexture;
  cena.environmentIntensity = ctx.iblBase;

  // Câmera principal e CAM 2.
  ctx.camera = new FreeCamera('camera', Vector3.Zero(), cena);
  ctx.camera.minZ = cenaJson.cameras[0].perto_m;
  ctx.camera.maxZ = cenaJson.cameras[0].longe_m;
  ctx.camera.viewport = new Viewport(0, 0, 1, 1);
  cena.activeCamera = ctx.camera;
  cena.activeCameras = [ctx.camera];

  ctx.cam2 = new FreeCamera('cam2', PIVO_CAMERA_MESA.clone(), cena);
  ctx.cam2.fov = (32 * Math.PI) / 180;
  ctx.cam2.minZ = 0.015;
  ctx.cam2.maxZ = 14.0;
  ctx.cam2.viewport = new Viewport(0, 0, 1, 1);
  ctx.cam2.setTarget(ALVO_CATRACA_PIP);

  ctx.cam2Rtt = new RenderTargetTexture('cam2_rtt', { width: 320, height: 200 }, cena, {
    generateMipMaps: false,
    doNotChangeAspectRatio: true,
    samplingMode: Texture.BILINEAR_SAMPLINGMODE,
    type: 0,
    generateDepthBuffer: true,
    gammaSpace: false,
  });
  ctx.cam2Rtt.activeCamera = ctx.cam2;
  ctx.cam2Rtt.useCameraPostProcesses = false;
  ctx.cam2Rtt.clearColor = new Color4(0.03, 0.06, 0.14, 1);
  ctx.cam2Rtt.renderList = [];
  ctx.cam2Rtt.refreshRate = RenderTargetTexture.REFRESHRATE_RENDER_ONCE;

  ctx.cam2Layer = new Layer('cam2_pip', null, cena, false);
  ctx.cam2Layer.applyPostProcess = false;
  ctx.cam2Layer.texture = ctx.cam2Rtt;
  ctx.cam2Layer.isEnabled = false;
  ctx.cam2Layer.onBeforeRenderObservable.add(() => {
    if (ctx.cam2PipViewport) engine.setViewport(ctx.cam2PipViewport);
  });
  ctx.cam2Layer.onAfterRenderObservable.add(() => {
    engine.setViewport(ctx.camera.viewport);
  });
  ctx.matTvAoVivo = new StandardMaterial('mat_tv_ao_vivo', cena);
  ctx.matTvAoVivo.emissiveTexture = ctx.cam2Rtt;
  ctx.matTvAoVivo.diffuseColor = Color3.Black();
  ctx.matTvAoVivo.specularColor = Color3.Black();
  ctx.matTvAoVivo.disableLighting = true;

  ctx.matTvDesligada = new StandardMaterial('mat_tv_desligada', cena);
  ctx.matTvDesligada.albedoColor = new Color3(0.02, 0.04, 0.08);
  ctx.matTvDesligada.emissiveColor = Color3.Black();
  ctx.matTvDesligada.disableLighting = true;

  // Áudio (ativo por padrão em todos os modos, desbloqueado no 1º gesto do usuário).
  for (const [chave, arq, loop] of [
    ['musica', 'cena/audio/trilha_sorteio.ogg', true],
    ['inicio', 'cena/audio/sfx_inicio.ogg', false],
    ['captura', 'cena/audio/sfx_captura.ogg', false],
    ['conclusao', 'cena/audio/sfx_conclusao.ogg', false],
  ]) {
    const a = new Audio(arq);
    a.loop = loop;
    a.preload = 'auto';
    a.volume = ctx.volumeLin;
    ctx.audios[chave] = a;
  }
  if (ctx.musicaAtiva) ctx.audios.musica.play().catch(() => {});

  // Métodos ligados ao ctx para efeitos/painel/medida.
  ctx.indisponiveis = () => indisponiveis(ctx.caminho);
  ctx.configuracoesVisiveis = () => {
    const ind = ctx.indisponiveis();
    return painelJson.configuracoes.filter((c) => c.tem.babylon === true && IMPLEMENTADAS.includes(c.id) && !ind[c.id]);
  };
  ctx.opcoesDaEngine = (c) => {
    const ind = ctx.indisponiveis();
    const todas = c.opcoes_por_engine?.babylon ?? c.opcoes ?? {};
    const tem = c.opcoes_tem ?? {};
    const out = {};
    for (const [k, rot] of Object.entries(todas)) {
      if (tem[k] && tem[k].babylon !== true) continue;
      if (ind[`${c.id}:${k}`]) continue;
      out[k] = rot;
    }
    return out;
  };
  ctx.cenaSementeStr = (slot = 0) => {
    if (slot === 0 && ctx.sementeCliStr) return ctx.sementeCliStr;
    return ctx.fisica.sementeReferencia(slot);
  };
  ctx.nomeCameraAtual = () => ctx.vistaNome;
  ctx.definirCamera = definirCamera;
  ctx.definirCameraPorNome = definirCameraPorNome;
  ctx.proximaCamera = proximaCamera;
  ctx.focarGlobo = focarGlobo;
  ctx.alterarQuantidadeGlobos = alterarQuantidadeGlobos;
  ctx.iniciarSorteio = iniciarSorteio;
  ctx.reiniciar = reiniciar;
  ctx.medir = medir;
  ctx.alternarPausar = alternarPausar;
  ctx.alternarCameraLenta = alternarCameraLenta;
  ctx.alternarMusica = alternarMusica;
  ctx.aplicarPreset = aplicarPreset;
  ctx.ativarPersonalizado = ativarPersonalizado;
  ctx.mudarChave = mudarChave;
  ctx.sincronizarVolumetriaFG = sincronizarVolumetriaFG;
  ctx.atualizarMaxLuzes = (limite) => {
    if (limite !== ctx.maxLuzesAtuais) aplicarMaxLuzesMateriais(limite);
  };
  ctx.temAudioAtivo = () => ctx.musicaAtiva;
  ctx.temTvAtiva = () => Boolean(ctx.estado.tvs_mesa) && Boolean(ctx.estado.camera_mesa);
  ctx.localPilulaTexto = () => {
    const r = ctx.reproducaoInfo;
    return `Local [L]: ${r.localidade} · ${r.temperaturaC.toFixed(0)}°C · ${r.umidadePct.toFixed(0)}% · ${r.pressaoHpa.toFixed(0)} hPa`;
  };
  ctx.seloOrigemTexto = () => {
    if (ctx.modoReproduzir) return `Reproduzindo offline (sem. ${ctx.cenaSementeStr(0)})`;
    if (ctx.sementeCliStr) return `Semente ${ctx.sementeCliStr} · offline`;
    return 'Reproduzindo offline (padrão)';
  };
  ctx.sorteadosGlobo = (k) => {
    const q = ctx.globosCena[k]?.quadro;
    if (!q || q.length < 14) return [];
    const n = Math.max(0, Math.min(6, Math.trunc(q[7])));
    return Array.from({ length: n }, (_, i) => Math.trunc(q[8 + i]));
  };
  ctx.bolasPlacarGlobo = (k) => {
    const confirmadas = [];
    let emExibicao = 0;
    const q = ctx.globosCena[k]?.quadro;
    if (!q || q.length < QUADRO_BOLAS + BOLAS * 7) return { confirmadas, emExibicao };
    const n = Math.max(0, Math.min(6, Math.trunc(q[7])));
    for (let i = 0; i < n; i++) {
      const num = Math.trunc(q[8 + i]);
      if (num <= 0 || num > BOLAS) continue;
      const yBola = q[QUADRO_BOLAS + (num - 1) * 7 + 1];
      if (yBola < 0.689) confirmadas.push(num);
      else emExibicao = num;
    }
    return { confirmadas, emExibicao };
  };
  ctx.estadoGlobo = (k) => {
    const q = ctx.globosCena[k]?.quadro;
    return q && q.length >= 2 ? Math.trunc(q[1]) : 0;
  };
  ctx.atualizarTvsECam2 = atualizarTvsECam2;

  // Monta UI, globos e aplica preset + URL.
  ctx.painel = new PainelUI(ctx);
  ctx.painel.montar();
  sincronizarQuantidadeGlobos(ctx.nGlobos, true);
  aplicarMaxLuzesMateriais();

  const presetInicial = String(args.get('preset') ?? painelJson.preset_inicial.web ?? 'media');
  aplicarPreset(presetInicial in painelJson.presets ? presetInicial : 'media');

  if (args.has('efeitos')) {
    for (const par of String(args.get('efeitos')).split(',')) {
      const [k, v] = par.split(':');
      if (!k || !(k in ctx.estado)) continue;
      const parsed = v === '0' || v === 'false' ? false : v === '1' || v === 'true' ? true : v;
      mudarChave(k, parsed);
    }
  }
  if (args.has('camera')) {
    const camArg = String(args.get('camera'));
    if (['globo_frontal', 'globo1_frontal', 'globo_catraca', 'globo1_catraca', 'globo_3_4', 'geral_3_4', 'geral_frente', 'geral_movel'].includes(camArg)) {
      definirCameraPorNome(camArg);
    } else {
      definirCamera(Number(camArg) || 0);
    }
  } else {
    definirCamera(0);
  }
  if (args.has('sem-painel')) ctx.painel.alternarOcultarTodaUI();
  if (args.has('info')) ctx.painel.alternarInfo();
  if (args.has('atalhos')) ctx.painel.alternarAtalhos();

  if (args.has('iniciar') || args.has('medir')) {
    if (args.has('medir')) medir();
    else comecarATocar();
  }

  ligarEntradaUsuario();
  iniciarRenderLoop();
}

function sincronizarQuantidadeGlobos(novoN, inicial = false) {
  novoN = Math.max(1, Math.min(MAX_GLOBOS, novoN));
  const antigoN = ctx.globosCena.length;
  while (ctx.globosCena.length < novoN) {
    const slot = ctx.globosCena.length;
    const inst = criarInstanciaGlobo(slot);
    const sem = ctx.cenaSementeStr(slot);
    inst.sementeStr = sem;
    ctx.globosCena.push(inst);
    ctx.fisica.iniciarSlot(slot, sem);
  }
  while (ctx.globosCena.length > novoN) {
    const slot = ctx.globosCena.length - 1;
    const inst = ctx.globosCena.pop();
    destruirInstanciaGlobo(inst);
    ctx.fisica.encerrarSlot(slot);
  }
  ctx.nGlobos = novoN;
  ctx.bolasInst.definirQuantidadeGlobos(novoN);
  const metade = (novoN - 1) * 0.5;
  for (let k = 0; k < novoN; k++) {
    const g = ctx.globosCena[k];
    g.raiz.position.set((k - metade) * ESPACAMENTO_GLOBOS_M, 0, 0);
    g.raiz.computeWorldMatrix(true);
    for (const m of g.malhasEstaticas) {
      m.unfreezeWorldMatrix();
      m.computeWorldMatrix(true);
      m.freezeWorldMatrix();
    }
    g.quadroAplicadoT = -1;
  }
  ctx.globoFocado = Math.min(ctx.globoFocado, novoN - 1);
  if (!inicial && antigoN !== novoN && Object.keys(ctx.estado).length) {
    aplicarMaxLuzesMateriais(ctx.maxLuzesAtuais);
    ctx.efeitosEfetivos = aplicarEfeitos(ctx, ctx.estado, true);
    if (ctx.grupoGeral && ['geral_3_4', 'geral_frente'].includes(ctx.vistaNome)) {
      definirCameraPorNome(ctx.vistaNome);
    }
  }
  ctx.painel?.atualizarGlobos();
  atualizarTvsECam2();
}

function alterarQuantidadeGlobos(delta) {
  if (ctx.medida.rodando) return;
  sincronizarQuantidadeGlobos(ctx.nGlobos + delta);
}

function aplicarPreset(id) {
  const valores = painelJson.presets[id].valores;
  let tema = String(valores.tema ?? ctx.estado.tema ?? 'escuro');
  if (tema === 'padrao') tema = 'escuro';
  for (const c of ctx.configuracoesVisiveis()) {
    const cid = c.id;
    const val = valores[cid];
    if (val === 'melhor') ctx.estado[cid] = melhorAA(painelJson, ctx.caminho);
    else if (val === 'padrao') {
      const pad = padraoNoTema(c, tema);
      if (pad !== undefined && pad !== null) ctx.estado[cid] = pad;
      else ctx.estado[cid] = c.tipo === 'valor' ? 1.0 : c.tipo === 'escolha' ? Object.keys(ctx.opcoesDaEngine(c))[0] : false;
    } else if (val !== undefined) {
      ctx.estado[cid] = val;
    } else if (!(cid in ctx.estado)) {
      ctx.estado[cid] = c.tipo === 'valor' ? (c.padrao ?? 1.0) : c.tipo === 'escolha' ? Object.keys(ctx.opcoesDaEngine(c))[0] : false;
    }
  }
  ctx.presetOrigem = id;
  ctx.personalizado = false;
  ctx.efeitosPedidos = { ...ctx.estado };
  ctx.efeitosEfetivos = aplicarEfeitos(ctx, ctx.estado);
  ctx.painel.atualizar();
  sincronizarTransformCamera();
}

// O padrão de uma configuração num tema: o ajuste do Babylon (calibracao.babylon.<tema>.ajuste), senão o
// padrao_por_tema do contrato, senão o padrao. undefined quando o contrato não dá nenhum.
function padraoNoTema(c, tema) {
  const ajuste = painelJson.calibracao?.babylon?.[tema]?.ajuste ?? {};
  return ajuste[c.id] ?? c.padrao_por_tema?.[tema] ?? c.padrao;
}

// Trocar o tema volta ao padrão do tema novo tudo o que o contrato dá por tema (exposição e rugosidade do
// piso), como o ConfigGrafica::alternar_tema do Bevy.
function voltarAoPadraoDoTema(tema) {
  for (const c of ctx.configuracoesVisiveis()) {
    if (!c.padrao_por_tema) continue;
    const pad = padraoNoTema(c, tema);
    if (pad !== undefined && pad !== null) ctx.estado[c.id] = pad;
  }
}

function ativarPersonalizado() {
  if (ctx.personalizado) return;
  ctx.personalizado = true;
  ctx.painel.atualizar();
}

function mudarChave(id, valor) {
  if (!(id in ctx.estado) || ctx.estado[id] === valor) return;
  ctx.estado[id] = valor;
  if (id === 'tema') voltarAoPadraoDoTema(String(valor));
  ctx.personalizado = true;
  ctx.efeitosPedidos = { ...ctx.estado };
  // O tema não é só luz: ele volta a exposição ao padrão do tema, que vive no pós (montarPos).
  const apenasLuzes = ['estudio', 'tvs_mesa', 'camera_mesa', 'luz_area', 'area_forca', 'holofotes_forca', 'sombras', 'filtro_sombras', 'neon', 'neon_forca', 'cor_led_principal', 'cor_led_secundaria', 'ibl', 'ibl_forca', 'rugosidade_piso', 'escala'].includes(id);
  ctx.efeitosEfetivos = aplicarEfeitos(ctx, ctx.estado, apenasLuzes);
  ctx.painel.atualizar();
  if (id === 'estudio') sincronizarTransformCamera();
}

function sincronizarTransformCamera() {
  if (!ctx.camera) return;
  const comEstudio = Boolean(ctx.estado.estudio ?? true);
  const maxDist = comEstudio ? 5.65 : 12.0;
  ctx.camDistancia = Math.max(0.40, Math.min(maxDist, ctx.camDistancia));
  const dir = new Vector3(
    Math.sin(ctx.camYaw) * Math.cos(ctx.camPitch),
    Math.sin(ctx.camPitch),
    Math.cos(ctx.camYaw) * Math.cos(ctx.camPitch),
  );
  const pos = ctx.camAlvo.add(dir.scale(ctx.camDistancia));
  if (comEstudio) {
    const raioXZ = Math.hypot(pos.x, pos.z);
    if (raioXZ > 5.65) {
      const esc = 5.65 / raioXZ;
      pos.x *= esc;
      pos.z *= esc;
    }
    pos.y = Math.max(0.08, Math.min(3.65, pos.y));
  } else {
    pos.y = Math.max(0.08, pos.y);
  }
  ctx.camera.position.copyFrom(pos);
  ctx.camera.setTarget(ctx.camAlvo);
  focarDof(ctx);
}

function aplicarOrbita(alvo, yaw, pitch, dist) {
  ctx.camAlvo.copyFrom(alvo);
  ctx.camYaw = yaw;
  ctx.camPitch = pitch;
  ctx.camDistancia = dist;
  sincronizarTransformCamera();
}

function fovParaGlobos(n) {
  if (n <= 4) return 45;
  if (n === 5) return 51;
  if (n === 6) return 55;
  return 58;
}

function enquadramentoFrente(n) {
  switch (Math.max(1, Math.min(MAX_GLOBOS, n))) {
    case 1: return [new Vector3(0.0, 1.12, -0.30), -0.26, 0.10, 3.85];
    case 2: return [new Vector3(0.28, 1.02, 0.0), 0.0, 0.07, 3.05];
    case 3: return [new Vector3(0.36, 1.02, 0.0), 0.0, 0.07, 3.90];
    case 4: return [new Vector3(0.46, 1.02, 0.0), 0.0, 0.06, 4.70];
    case 5: return [new Vector3(0.56, 1.02, 0.0), 0.0, 0.06, 5.25];
    case 6: return [new Vector3(0.68, 1.02, 0.0), 0.0, 0.06, 5.56];
    default: return [new Vector3(0.90, 1.02, 0.0), 0.0, 0.04, 5.50];
  }
}

function enquadramento34(n) {
  if (n <= 1) return [new Vector3(0.0, 0.98, 0.05), -0.35, 0.10, 2.15];
  const meia = (n - 1) * 0.5 * ESPACAMENTO_GLOBOS_M;
  return [new Vector3(0.28 * n * 0.25, 1.0, 0.0), -0.45, 0.12, Math.max(2.6, Math.min(5.55, 2.15 + meia * 1.35))];
}

function atualizarCameraMovel(t) {
  ctx.camera.fov = (45 * Math.PI) / 180;
  const meiaLinha = Math.max(0.6, (ctx.nGlobos - 1) * 0.5 * ESPACAMENTO_GLOBOS_M);
  const fase = (t / 20) * Math.PI * 2;
  const x = -meiaLinha * Math.cos(fase);
  const yaw = -0.25 * Math.sin(fase);
  aplicarOrbita(new Vector3(x, 0.84, 0.0), yaw, 0.04, 2.40);
}

function definirCamera(i) {
  ctx.cameraAtual = ((i % CAMERAS_V4.length) + CAMERAS_V4.length) % CAMERAS_V4.length;
  definirCameraPorNome(CAMERAS_V4[ctx.cameraAtual]);
}

function definirCameraPorNome(nome) {
  ctx.vistaNome = nome;
  const fovDeg = fovParaGlobos(ctx.nGlobos);
  ctx.camera.fov = (fovDeg * Math.PI) / 180;
  ctx.camMovelT = -1;
  const off = ctx.globosCena[ctx.globoFocado]?.raiz?.position ?? Vector3.Zero();

  if (nome === 'geral_3_4') {
    const [alvo, yaw, pitch, dist] = enquadramento34(ctx.nGlobos);
    aplicarOrbita(alvo, yaw, pitch, dist);
  } else if (nome === 'globo1_catraca' || nome === 'globo_catraca') {
    ctx.camera.fov = (40 * Math.PI) / 180;
    aplicarOrbita(off.add(new Vector3(0, 0.80, 0.14)), 1.40, 0.06, 0.72);
  } else if (nome === 'globo1_frontal' || nome === 'globo_frontal') {
    ctx.camera.fov = (45 * Math.PI) / 180;
    aplicarOrbita(off.add(new Vector3(0, 0.84, 0.05)), 0.0, 0.04, 2.40);
  } else if (nome === 'globo_3_4') {
    ctx.camera.fov = (42 * Math.PI) / 180;
    aplicarOrbita(off.add(new Vector3(0, 0.96, 0.05)), -0.35, 0.10, 2.35);
  } else if (nome === 'geral_frente') {
    const [alvo, yaw, pitch, dist] = enquadramentoFrente(ctx.nGlobos);
    aplicarOrbita(alvo, yaw, pitch, dist);
  } else if (nome === 'geral_movel') {
    ctx.camMovelT = 0;
    atualizarCameraMovel(0);
  }
}

function focarGlobo(k) {
  if (k < 0 || k >= ctx.nGlobos || ctx.medida.rodando) return;
  ctx.globoFocado = k;
  ctx.grupoGeral = false;
  ctx.indiceNoGrupo = 0;
  definirCameraPorNome(GRUPO_GLOBO[0]);
  ctx.painel?.atualizarGlobos();
}

function proximaCamera(delta = 1) {
  if (ctx.medida.rodando) return;
  const grupo = ctx.grupoGeral ? GRUPO_GERAL : GRUPO_GLOBO;
  ctx.indiceNoGrupo = ((ctx.indiceNoGrupo + delta) % grupo.length + grupo.length) % grupo.length;
  definirCameraPorNome(grupo[ctx.indiceNoGrupo]);
}

function garantirMusicaWeb() {
  if (ctx.musicaAtiva && ctx.audios.musica && ctx.audios.musica.paused) {
    ctx.audios.musica.play().catch(() => {});
  }
}

function tocarSfx(nome) {
  if (!ctx.musicaAtiva) return;
  garantirMusicaWeb();
  const a = ctx.audios[nome];
  if (!a) return;
  a.currentTime = 0;
  a.play().catch(() => {});
}

function alternarMusica() {
  ctx.musicaAtiva = !ctx.musicaAtiva;
  const a = ctx.audios.musica;
  if (a) {
    if (ctx.musicaAtiva) a.play().catch(() => {});
    else a.pause();
  }
  ctx.painel?.atualizarAudio();
}

function ajustarVolume(delta) {
  ctx.volumeLin = Math.max(0, Math.min(1, ctx.volumeLin + delta));
  for (const a of Object.values(ctx.audios)) a.volume = ctx.volumeLin;
}

function alternarPausar() {
  if (ctx.medida.rodando) return;
  ctx.pausado = !ctx.pausado;
}

function alternarCameraLenta() {
  if (ctx.medida.rodando) return;
  ctx.escalaTempo = ctx.escalaTempo > 0.5 ? 0.25 : 1.0;
}

function comecarATocar() {
  garantirMusicaWeb();
  ctx.tocando = false;
  ctx.esperandoBloco = true;
  ctx.tocarInicioPendente = true;
  ctx.conclusaoTocada = false;
  for (const g of ctx.globosCena) {
    g.sorteadoAnt = 0;
    g.estadoAnt = -1;
  }
}

function iniciarSorteio() {
  garantirMusicaWeb();
  if (ctx.tocando || ctx.esperandoBloco) return;
  comecarATocar();
}

function reiniciar() {
  ctx.medida.descartar();
  ctx.tocando = false;
  ctx.pausado = false;
  ctx.tempoSimS = 0;
  ctx.esperandoBloco = false;
  ctx.tocarInicioPendente = false;
  ctx.conclusaoTocada = false;
  ctx.cam2CapturaAtiva = false;
  ctx.cam2CaudaS = 0;
  for (let k = 0; k < ctx.nGlobos; k++) {
    ctx.fisica.reiniciarSlot(k);
    const inst = ctx.globosCena[k];
    inst.sorteadoAnt = 0;
    inst.estadoAnt = -1;
    inst.quadro = null;
    inst.quadroAplicadoT = -1;
    desenharTv2d(inst, 0);
  }
  ctx.painel?.atualizarCam2();
  ctx.painel?.atualizarBenchmark();
  atualizarTvsECam2();
}

function medir() {
  garantirMusicaWeb();
  ctx.globoFocado = 0;
  ctx.grupoGeral = true;
  ctx.indiceNoGrupo = 0;
  if (ctx.modoReproduzir || ctx.sementeCliStr) {
    ctx.modoReproduzir = false;
    ctx.sementeCliStr = '';
    for (let k = 0; k < ctx.nGlobos; k++) {
      const sem = ctx.fisica.sementeReferencia(k);
      ctx.globosCena[k].sementeStr = sem;
      ctx.fisica.iniciarSlot(k, sem);
    }
    ctx.painel?.atualizarGlobos();
  }
  reiniciar();
  ctx.escalaTempo = 1.0;
  ctx.pausado = false;
  comecarATocar();
  ctx.medida.preparar(ctx);
  ctx.painel?.atualizarBenchmark();
}

ctx.tempoDoSorteio = () => (ctx.tocando ? ctx.tempoSimS : 0);

function aplicarQuadroGlobo(inst, q) {
  if (!q || q.length < QUADRO_BOLAS + BOLAS * 7) return;
  const poses = poseDasPecas(cenaJson, q, inst.originais);
  for (const [nome, p] of Object.entries(poses)) {
    const no = inst.pecas[nome];
    if (!no) continue;
    no.position.fromArray(p.posicao);
    no.rotationQuaternion.fromArray(p.rotacao);
    no.scaling.fromArray(p.escala);
  }
  ctx.bolasInst.atualizarGlobo(inst.slot, inst.raiz.position.x, q, QUADRO_BOLAS);
}

function atualizarTvsECam2() {
  if (!ctx.matTvAoVivo || !ctx.matTvDesligada) return;
  const tvsOn = Boolean(ctx.estado.tvs_mesa) && Boolean(ctx.estado.estudio);
  const camMesaOn = Boolean(ctx.estado.camera_mesa);
  for (let k = 0; k < ctx.globosCena.length; k++) {
    const inst = ctx.globosCena[k];
    let mat;
    if (!tvsOn) mat = ctx.matTvDesligada;
    else if (camMesaOn && (inst.capturando || (ctx.cam2PreviewManual && k === ctx.globoFocado))) mat = ctx.matTvAoVivo;
    else mat = inst.tv2d.mat;
    for (const tela of inst.tvTelas) tela.material = mat;
  }
}

function atualizarEventosECam2(dt) {
  let houveCaptura = false;
  let todosTerminaram = ctx.nGlobos > 0;
  let algumCapturando = false;
  let globoCapturando = -1;
  let mudouTv = false;

  for (let k = 0; k < ctx.nGlobos; k++) {
    const inst = ctx.globosCena[k];
    const q = inst.quadro;
    if (!q || q.length < 14) {
      todosTerminaram = false;
      continue;
    }
    const est = Math.trunc(q[1]);
    const nSort = Math.trunc(q[7]);
    if (nSort > inst.sorteadoAnt) houveCaptura = true;
    if (est !== 8) todosTerminaram = false;
    const capK = est === 4 || est === 5 || est === 6;
    if (capK) {
      inst.caudaS = 0.65;
      algumCapturando = true;
      if (globoCapturando < 0) globoCapturando = k;
    } else {
      inst.caudaS = Math.max(0, inst.caudaS - dt);
    }
    const novoCapK = inst.caudaS > 0;
    if (novoCapK !== inst.capturando) {
      inst.capturando = novoCapK;
      mudouTv = true;
    }
    const ultima = nSort > 0 ? Math.trunc(q[8 + Math.min(5, nSort - 1)]) : 0;
    desenharTv2d(inst, ultima);
    inst.sorteadoAnt = nSort;
    inst.estadoAnt = est;
  }

  if (houveCaptura) tocarSfx('captura');
  if (todosTerminaram && ctx.tocando && !ctx.conclusaoTocada) {
    ctx.conclusaoTocada = true;
    tocarSfx('conclusao');
  }

  if (algumCapturando) ctx.cam2CaudaS = 0.65;
  else ctx.cam2CaudaS = Math.max(0, ctx.cam2CaudaS - dt);

  const novaCapAtiva = ctx.cam2CaudaS > 0;
  const camMesaOn = Boolean(ctx.estado.camera_mesa);
  const novoCam2Ativa = camMesaOn && (ctx.cam2PreviewManual || novaCapAtiva);
  const mudouEstado = novaCapAtiva !== ctx.cam2CapturaAtiva || novoCam2Ativa !== ctx.cam2Ativa || mudouTv;
  ctx.cam2CapturaAtiva = novaCapAtiva;
  ctx.cam2Ativa = novoCam2Ativa;

  if (mudouEstado) {
    ctx.painel?.atualizarCam2();
    atualizarTvsECam2();
  }

  // Atualiza render target da CAM 2 (TVs 3D) e Layer do PiP (apenas 1 globo).
  const mostrarPip = ctx.nGlobos === 1 && ctx.cam2Ativa && !document.getElementById('cam2-card').hidden;
  const precisaRtt = ctx.cam2Ativa && (mostrarPip || (Boolean(ctx.estado.tvs_mesa) && Boolean(ctx.estado.estudio)));
  const rttIdx = cena.customRenderTargets.indexOf(ctx.cam2Rtt);
  if (precisaRtt) {
    if (rttIdx < 0) cena.customRenderTargets.push(ctx.cam2Rtt);
    ctx.cam2Rtt.refreshRate = RenderTargetTexture.REFRESHRATE_RENDER_ONEVERYTWOFRAMES;
  } else {
    if (rttIdx >= 0) cena.customRenderTargets.splice(rttIdx, 1);
    ctx.cam2Rtt.refreshRate = RenderTargetTexture.REFRESHRATE_RENDER_ONCE;
  }

  if (ctx.cam2Ativa) {
    const gAlvo = globoCapturando >= 0 ? globoCapturando : ctx.globoFocado;
    const instAlvo = ctx.globosCena[gAlvo];
    if (instAlvo && ctx.cam2Rtt.renderList !== instAlvo.malhasCam2) {
      ctx.cam2Rtt.renderList = instAlvo.malhasCam2;
    }
    const off = instAlvo?.raiz?.position ?? Vector3.Zero();
    // Aponta fixa para a catraca (TASK-RF-054: enquadramento da câmera física sob o aro).
    ctx.cam2AlvoSuave = Vector3.Lerp(ctx.cam2AlvoSuave, ALVO_CATRACA_PIP, Math.min(1, 8 * dt));
    const dir = ctx.cam2AlvoSuave.subtract(PIVO_CAMERA_MESA).normalize();
    ctx.cam2.position.copyFrom(off.add(PIVO_CAMERA_MESA).add(dir.scale(AVANCO_LENTE_PIP_M)));
    ctx.cam2.setTarget(off.add(ctx.cam2AlvoSuave));
  }

  if (mostrarPip) {
    const r = document.getElementById('cam2-canvas').getBoundingClientRect();
    const w = window.innerWidth || 1;
    const h = window.innerHeight || 1;
    if (r.width > 4 && r.height > 4) {
      ctx.cam2PipViewport = new Viewport(r.left / w, 1 - r.bottom / h, r.width / w, r.height / h);
      ctx.cam2Layer.isEnabled = true;
    } else {
      ctx.cam2Layer.isEnabled = false;
    }
  } else {
    ctx.cam2Layer.isEnabled = false;
  }
}

const teclasPressionadas = new Set();

function ligarEntradaUsuario() {
  let arrastoBotao = -1;
  let ultX = 0;
  let ultY = 0;

  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  addEventListener('pointerdown', (e) => {
    garantirMusicaWeb();
    if (ctx.medida.rodando || e.target !== canvas) return;
    if (e.button === 2 || e.button === 1) {
      arrastoBotao = e.button;
      ultX = e.clientX;
      ultY = e.clientY;
    }
  });
  addEventListener('pointerup', () => { arrastoBotao = -1; });
  addEventListener('pointermove', (e) => {
    if (arrastoBotao < 0 || ctx.medida.rodando) return;
    const dx = e.clientX - ultX;
    const dy = e.clientY - ultY;
    ultX = e.clientX;
    ultY = e.clientY;
    ctx.camMovelT = -1;
    if (arrastoBotao === 2) {
      ctx.camYaw -= dx * 0.005;
      ctx.camPitch = Math.max(-0.6, Math.min(1.3, ctx.camPitch + dy * 0.004));
      sincronizarTransformCamera();
    } else if (arrastoBotao === 1) {
      const fat = 0.0015 * ctx.camDistancia;
      ctx.camAlvo.x -= dx * fat;
      ctx.camAlvo.y += dy * fat;
      sincronizarTransformCamera();
    }
  });
  canvas.addEventListener('wheel', (e) => {
    if (ctx.medida.rodando || ctx.painel.mouseSobreGaveta(e.clientX, e.clientY)) return;
    e.preventDefault();
    ctx.camMovelT = -1;
    const maxDist = Boolean(ctx.estado.estudio ?? true) ? 5.65 : 12.0;
    ctx.camDistancia = Math.max(0.40, Math.min(maxDist, ctx.camDistancia * (e.deltaY < 0 ? 0.9 : 1.1)));
    sincronizarTransformCamera();
  }, { passive: false });

  addEventListener('keydown', (e) => {
    garantirMusicaWeb();
    if (document.activeElement?.id === 'campo-servidor') return;
    teclasPressionadas.add(e.code);
    if (e.repeat) return;

    const k = e.key.toLowerCase();
    if (e.code === 'Space') {
      e.preventDefault();
      if (ctx.modoReproduzir && !ctx.medida.rodando) iniciarSorteio();
      else medir();
    } else if (k === 'r') reiniciar();
    else if (k === 'g') ctx.painel.alternarGaveta();
    else if (k === 'f' || e.code === 'F9') ctx.painel.alternarDesempenho();
    else if (k === '1' && !ctx.medida.rodando) aplicarPreset('minima');
    else if (k === '2' && !ctx.medida.rodando) aplicarPreset('media');
    else if (k === '3' && !ctx.medida.rodando) aplicarPreset('alta');
    else if (k === 't' && !ctx.medida.rodando) mudarChave('tema', ctx.estado.tema === 'escuro' ? 'claro' : 'escuro');
    else if (k === 'q') alterarQuantidadeGlobos(1);
    else if (k === 'e') alterarQuantidadeGlobos(-1);
    else if (k === 'b') ctx.painel.alternarPlacar();
    else if (k === 'v') {
      ctx.cam2PreviewManual = !ctx.cam2PreviewManual;
      ctx.painel.atualizarCam2();
      atualizarTvsECam2();
    } else if (k === 'm') alternarMusica();
    else if (e.key === '-' || e.code === 'NumpadSubtract') ajustarVolume(-0.1);
    else if (e.key === '=' || e.key === '+' || e.code === 'NumpadAdd') ajustarVolume(0.1);
    else if (k === 'k') ctx.painel.alternarAtalhos();
    else if (k === 'i') ctx.painel.alternarInfo();
    else if (k === 'n') ctx.painel.alternarBenchmark();
    else if (k === 'h' || e.code === 'F10') ctx.painel.alternarOcultarTodaUI();
    else if (k === 'p') alternarPausar();
    else if (k === 'c') alternarCameraLenta();
    else if (e.code === 'Escape') ctx.painel.fecharPainelAberto();
    else if (k === 'x' && !ctx.medida.rodando) proximaCamera(e.shiftKey ? -1 : 1);
    else if (k === '0' && !ctx.medida.rodando) {
      ctx.grupoGeral = true;
      ctx.indiceNoGrupo = 0;
      definirCameraPorNome(GRUPO_GERAL[0]);
    } else if (/^F[1-7]$/.test(e.code) && !ctx.medida.rodando) {
      e.preventDefault();
      focarGlobo(Number(e.code.slice(1)) - 1);
    }
  });
  addEventListener('keyup', (e) => teclasPressionadas.delete(e.code));
}

function processarCameraLivre(dt) {
  let mexeu = false;
  if (teclasPressionadas.has('KeyA')) { ctx.camYaw -= 1.2 * dt; mexeu = true; }
  if (teclasPressionadas.has('KeyD')) { ctx.camYaw += 1.2 * dt; mexeu = true; }
  const velPan = 0.8 * dt * Math.max(0.4, ctx.camDistancia / 2.0);
  if (teclasPressionadas.has('ArrowLeft')) { ctx.camAlvo.x -= velPan; mexeu = true; }
  if (teclasPressionadas.has('ArrowRight')) { ctx.camAlvo.x += velPan; mexeu = true; }
  if (teclasPressionadas.has('ArrowUp')) { ctx.camAlvo.y += velPan; mexeu = true; }
  if (teclasPressionadas.has('ArrowDown')) { ctx.camAlvo.y -= velPan; mexeu = true; }
  if (mexeu) {
    ctx.camMovelT = -1;
    sincronizarTransformCamera();
  }
}

function iniciarRenderLoop() {
  let ultimoFrameMs = performance.now();
  engine.runRenderLoop(() => {
    const agoraMs = performance.now();
    const dt = Math.min(0.1, Math.max(0.0001, (agoraMs - ultimoFrameMs) / 1000));
    ultimoFrameMs = agoraMs;

    const calcS0 = ctx.fisica.metricasSlot(0).calculado_s;
    if (ctx.marcasMs.fisica_pronta === null && calcS0 >= BLOCO_INICIAL_S) {
      ctx.marcasMs.fisica_pronta = Math.round(agoraMs);
    }
    if (ctx.esperandoBloco) {
      let todosProntos = ctx.nGlobos > 0;
      for (let k = 0; k < ctx.nGlobos; k++) {
        if (ctx.fisica.metricasSlot(k).calculado_s < BLOCO_INICIAL_S) {
          todosProntos = false;
          break;
        }
      }
      if (todosProntos) {
        ctx.esperandoBloco = false;
        ctx.tocando = true;
        ctx.tempoSimS = 0;
        ctx.inicioMedidaMs = agoraMs;
        if (ctx.tocarInicioPendente) {
          ctx.tocarInicioPendente = false;
          tocarSfx('inicio');
        }
        if (ctx.medida.preparada) ctx.medida.comecar(ctx);
      }
    } else if (ctx.tocando) {
      if (ctx.medida.rodando) ctx.tempoSimS = (agoraMs - ctx.inicioMedidaMs) / 1000;
      else if (!ctx.pausado) ctx.tempoSimS += dt * ctx.escalaTempo;
    }

    const t = ctx.tempoDoSorteio();
    const antesUs = performance.now();
    for (let k = 0; k < ctx.nGlobos; k++) {
      const inst = ctx.globosCena[k];
      const qk = ctx.fisica.quadroEmSlot(k, t, ctx.tocando);
      inst.quadro = qk;
      if (qk && (ctx.tocando || inst.quadroAplicadoT !== qk[0])) {
        aplicarQuadroGlobo(inst, qk);
        inst.quadroAplicadoT = qk[0];
      }
    }
    ctx.bolasInst.enviarParaGpuSeSujo();
    ctx.medida.registrarPonteUs((performance.now() - antesUs) * 1000);

    atualizarEventosECam2(dt);

    if (ctx.medida.rodando) {
      const trocas = Number(painelJson.medida.troca_de_camera_s ?? 10);
      const cam = Math.floor(t / trocas) % CAMERAS_V4.length;
      if (cam !== ctx.cameraAtual) definirCamera(cam);
      if (ctx.nomeCameraAtual() === 'geral_movel') atualizarCameraMovel(t);
      ctx.medida.quadro(ctx, t, agoraMs);
    } else {
      if (ctx.camMovelT >= 0) {
        ctx.camMovelT += dt;
        atualizarCameraMovel(ctx.camMovelT);
      }
      processarCameraLivre(dt);
    }

    engine._drawCalls?.fetchNewFrame?.();
    cena.render();
    const dc = engine._drawCalls?.current ?? 0;
    ctx.medida.registrarRenderQuadro(dc, Math.round(cena.getActiveIndices() / 3));

    ctx.quadrosDesenhados += 1;
    if (ctx.marcasMs.primeiro_quadro === null && ctx.quadrosDesenhados >= 2) {
      ctx.marcasMs.primeiro_quadro = Math.round(performance.now());
    }
    ctx.painel.quadro(t, agoraMs);
  });
}
