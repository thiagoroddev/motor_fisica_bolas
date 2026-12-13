// Laboratório do E2 · F3b (TASK-SPIKE-007): página do candidato Babylon.js.
//
// Parâmetros da URL (os mesmos da página do Bevy):
//   ?webgl2        força o recuo (sem isso: WebGPU quando o navegador tiver, ver comum/caminho.js)
//   ?auto          mede o roteiro: o sorteio da semente 1 inteiro, trocando de câmera a cada 10 s
//                  simulados, e grava em saida/medidas/
//   ?rodadas=3     com ?auto, recarrega a página e mede de novo até a 3ª rodada
//   ?camera=0..2   câmera inicial fora do roteiro
//   ?oraculo       as bolas 00 e 1 a 100 de frente, para comparar com cena/bola/oraculo_folha.png
//   ?sem_estudio   diagnóstico do celular: só o globo, a mesa e as luzes (sem o estudio.glb)
//   ?escala=0.5    diagnóstico do celular: fração da resolução nativa em cada eixo (0.5 = um quarto
//                  dos pixels), pelo nível de escala do próprio Babylon
//   ?completo      para a comparação de beleza: liga, além do pós essencial, os efeitos que o app
//                  nativo liga no padrão e que o Babylon tem (SSAO, nitidez no lugar do CAS, vinheta,
//                  saturação e deband). Medidas com ele são informativas; os critérios usam o enxuto
//   ?minimo        diagnóstico do celular: só a geometria, os materiais (cor, rugosidade, metálico) e
//                  uma luz base (hemisférica + uma direcional, sem sombra). Sem luzes de área, spots,
//                  sombra, reflexo do .hdr, verniz, LEDs/emissivo, bloom e pós em textura: o
//                  tonemapping vai no próprio shader e o antisserrilhado é o MSAA do canvas. Os metais
//                  viram dielétricos com cores fixas por grupo (CORES_MINIMO): metal sem reflexo do
//                  ambiente fica preto, e com a cor base dele fica branco
//   ?brilho=1.5    com ?minimo: multiplica a luz base (padrão em BRILHO_MINIMO)
//   ?painel        F4 (TASK-SPIKE-009): painel de efeitos (web/comum/painel.js) para ligar e desligar cada
//                  efeito sem recarregar, com o FPS ao vivo. Parte do normal ou, com ?completo, do completo;
//                  cria também as luzes de show (desligadas) e monta o pós pela função montarPos
//   ?cores_metal=0 com ?minimo, diagnóstico: sem as cores fixas dos metais e sem o preenchimento extra
//                  (o mínimo como estava antes delas), para comparar o FPS em sequência no mesmo aparelho
//
// Sem CDN: o Babylon busca na CDN dele o decodificador do meshopt, a tabela das luzes de área e o
// compilador GLSL do WebGPU. Tools.CDNBaseUrl aponta tudo para vendor/ (o construir.mjs copia o
// que existe; o compilador GLSL não é copiado porque nenhum shader GLSL roda no WebGPU).
//
// Luzes "pré-expostas": o Bevy aplica a exposição (cena.json → exposicao) às luzes e ao IBL, mas
// não ao emissivo nem ao fundo. Aqui a exposição da imagem fica em 1 e as intensidades das luzes e
// do IBL já saem multiplicadas pelo fator da exposição; o emissivo e o fundo entram como estão.

import { Engine } from '@babylonjs/core/Engines/engine.js';
import { WebGPUEngine } from '@babylonjs/core/Engines/webgpuEngine.js';
import { Scene } from '@babylonjs/core/scene.js';
import { Tools } from '@babylonjs/core/Misc/tools.js';
import { Vector3, Quaternion } from '@babylonjs/core/Maths/math.vector.js';
import { Color3, Color4 } from '@babylonjs/core/Maths/math.color.js';
import { FreeCamera } from '@babylonjs/core/Cameras/freeCamera.js';
import { SpotLight } from '@babylonjs/core/Lights/spotLight.js';
import { PointLight } from '@babylonjs/core/Lights/pointLight.js';
import { HemisphericLight } from '@babylonjs/core/Lights/hemisphericLight.js';
import { DirectionalLight } from '@babylonjs/core/Lights/directionalLight.js';
import { RectAreaLight } from '@babylonjs/core/Lights/rectAreaLight.js';
import { Light } from '@babylonjs/core/Lights/light.js';
import { ShadowGenerator } from '@babylonjs/core/Lights/Shadows/shadowGenerator.js';
import { TransformNode } from '@babylonjs/core/Meshes/transformNode.js';
import { HDRCubeTexture } from '@babylonjs/core/Materials/Textures/hdrCubeTexture.js';
import { PBRMaterial } from '@babylonjs/core/Materials/PBR/pbrMaterial.js';
import { ImageProcessingConfiguration } from '@babylonjs/core/Materials/imageProcessingConfiguration.js';
import { DefaultRenderingPipeline } from '@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/defaultRenderingPipeline.js';
import { AppendSceneAsync } from '@babylonjs/core/Loading/sceneLoader.js';
import { SceneLoaderFlags } from '@babylonjs/core/Loading/sceneLoaderFlags.js';
import { registerBuiltInLoaders } from '@babylonjs/loaders/dynamic.js';

import { escolherCaminho } from '../comum/caminho.js';
import { Reprodutor } from '../comum/reprodutor.js';
import { Medidas } from '../comum/medidas.js';
import { papelDaMalha, poseDasPecas, NOS_ANIMADOS, QUADRO_BOLAS, BOLAS } from '../comum/cena.js';
import { BRILHO_MINIMO, LED_MINIMO, CORES_MINIMO, ganhoAmbienteMinimo, ehLed, grupoMinimo, escalaMetalOutro, opacidadeMinimo } from '../comum/minimo.js';
import { prepararBolas, criarBolas, montarOraculo } from './bola.js';
import { PainelEfeitos, lerEstado } from '../comum/painel.js';

const CAMERAS = ['plano_aberto', 'close_catraca', 'frontal'];
const MEIO_FLOAT = 2; // Constants.TEXTURETYPE_HALF_FLOAT
const TROCA_CAMERA_S = 10;
// Números e grupos do perfil mínimo: web/comum/minimo.js (o mesmo da F3c).
// Estado do mínimo: metálico de cada material antes da troca e as cópias por grupo (materialMinimo).
const metalicoOriginal = new Map();
const copiasMinimo = new Map();

const p = new URLSearchParams(location.search);
const auto = p.has('auto');
const rodada = Number(p.get('rodada') ?? 1);
const rodadas = Number(p.get('rodadas') ?? 1);
const oraculo = p.has('oraculo');
const semEstudio = p.has('sem_estudio');
const escalaPedida = Number(p.get('escala'));
const escala = escalaPedida > 0 && escalaPedida < 1 ? escalaPedida : null;
const minimo = p.has('minimo') && !oraculo;
const brilho = Number(p.get('brilho')) > 0 ? Number(p.get('brilho')) : BRILHO_MINIMO;
const coresMetal = !(minimo && p.get('cores_metal') === '0');
const completo = p.has('completo') && !oraculo && !minimo;
const comPainel = p.has('painel') && !oraculo && !minimo;
// O que o completo liga por cima do normal (o mesmo do caminho sem painel, abaixo).
const PERFIL_COMPLETO = { ssao: true, nitidez: true, vinheta: true, saturacao: true, deband: true };
const efeitos = comPainel ? lerEstado(completo ? PERFIL_COMPLETO : {}) : null;
// Rótulo da variante: vai na medida e no nome do arquivo.
const variante = [completo && 'completo', minimo && 'minimo', semEstudio && 'sem-estudio', escala && `escala-${escala}`, minimo && p.has('brilho') && `brilho-${brilho}`, !coresMetal && 'sem-cores-metal', comPainel && 'painel'].filter(Boolean).join('-');
const $ = (id) => document.getElementById(id);

const escolha = await escolherCaminho({ forcarWebgl2: p.has('webgl2') });
let caminho = escolha.caminho;
const medidas = new Medidas({ tarefa: 'TASK-SPIKE-007', candidato: 'babylon', caminho, rodada, variante });
medidas.marcar('caminho_escolhido');

// A física começa junto com o download da engine, igual nos três candidatos.
const rep = oraculo ? null : new Reprodutor({ urlWorker: '../fisica.worker.js' });

Tools.CDNBaseUrl = new URL('vendor', location.href).href;
registerBuiltInLoaders();
// Sem a tela de carregamento do Babylon (a página do Bevy também não tem): o painel mostra o estado.
SceneLoaderFlags.ShowLoadingScreen = false;

const texto = (url) => fetch(url).then((r) => r.text());
const dados = Promise.all([texto('../cena/cena.json').then(JSON.parse), texto('../cena/bola/bola.json').then(JSON.parse), texto('../cena/bola/bola.wgsl')]);

const canvas = $('tela');
let engine;
if (caminho === 'webgpu') {
  try {
    // Com o painel, os limites máximos do adaptador: o SSAO, o SSR e o TAA juntos passam dos 32 bytes por
    // amostra do padrão nos alvos do pré-passe. As medidas sem o painel ficam nos limites padrão.
    engine = new WebGPUEngine(canvas, { antialias: true, adaptToDeviceRatio: true, setMaximumLimits: comPainel });
    await engine.initAsync();
  } catch (erro) {
    console.warn('WebGPU falhou, recuo para WebGL2:', erro);
    engine?.dispose();
    engine = null;
    caminho = 'webgl2';
    medidas.caminho = caminho;
    escolha.motivo = `initAsync falhou: ${erro}`;
  }
}
engine ??= new Engine(canvas, true, { adaptToDeviceRatio: true, preserveDrawingBuffer: false, stencil: true });
if (escala) engine.setHardwareScalingLevel(engine.getHardwareScalingLevel() / escala);
const nivelDeEscalaBase = engine.getHardwareScalingLevel();
addEventListener('resize', () => engine.resize());

$('caminho').textContent = caminho + (oraculo ? ' · oráculo' : '') + (variante ? ` · ${variante}` : '');
// Rótulo fixo para as capturas de comparação (fica visível com o painel escondido).
$('rotulo').textContent = `Babylon.js ${Engine.Version} · ${caminho === 'webgpu' ? 'WebGPU' : 'WebGL2'} · ${completo ? 'completo' : minimo ? 'mínimo' : 'enxuto'}${semEstudio ? ' · sem estúdio' : ''}${escala ? ` · escala ${escala}` : ''}${minimo && p.has('brilho') ? ` · brilho ${brilho}` : ''}${coresMetal ? '' : ' · sem cores de metal'}${comPainel ? ' · painel' : ''}`;
if (oraculo) $('rotulo').hidden = true;
$('rodada').textContent = `${rodada}/${auto ? rodadas : '-'}`;
if (oraculo) {
  $('palco').classList.add('oraculo');
  $('painel').classList.add('escondido');
  engine.resize();
}
medidas.marcar('engine_pronta');

const [cenaJson, bolaJson, bolaWgsl] = await dados;
medidas.marcar('js_carregado');

const cena = new Scene(engine);
cena.useRightHandedSystem = true;
// Material padrão PBR: o da cena seria o StandardMaterial, que esta página não usa nem empacota.
cena.defaultMaterial = new PBRMaterial('padrao', cena);
const recursosBola = prepararBolas({ cena, bola: bolaJson, wgsl: bolaWgsl, urlGlifos: '../cena/bola/glifos_sdf.png', oraculo });

let pronto = false;
let bolas = [];
const pecas = {};
const originais = {};
let cameraAtual = Number(p.get('camera') ?? 0);
let camera;
// Para o painel: as luzes por papel, os materiais do neon e o pós montado (montarPos).
const luzesArea = [];
const luzesShow = [];
let luzNeon = null;
const materiaisNeon = new Map();
let ambienteIbl = 0;
let posPainel = null;
let modulosPainel = null;
let painelEfeitos = null;

if (oraculo) {
  montarOraculo({ cena, ...recursosBola, raio: bolaJson.raio_m });
  cena.imageProcessingConfiguration.toneMappingEnabled = false;
  cena.imageProcessingConfiguration.exposure = 1;
} else {
  const fator = cenaJson.exposicao.fator_linear;
  await montarCena(fator);
}
medidas.marcar('iniciar_retornou');

async function montarCena(fator) {
  const c = cenaJson;
  // Fundo e luz ambiente constante do tema escuro do app (lacuna do cena.json v1, como na F3a).
  const fundo = Color3.FromArray([0.015, 0.022, 0.042]).toLinearSpace();
  cena.clearColor = new Color4(fundo.r, fundo.g, fundo.b, 1);
  const ambiente = new HemisphericLight('ambiente', new Vector3(0, 1, 0), cena);
  const corAmbiente = Color3.FromArray([0.55, 0.7, 0.95]).toLinearSpace();
  ambiente.diffuse = corAmbiente;
  ambiente.groundColor = corAmbiente;
  ambiente.specular = Color3.Black();
  // No mínimo a ambiente faz também o papel do IBL, que é quase toda a luz de preenchimento do enxuto:
  // sem isso o lado das peças de costas para a direcional fica preto.
  ambiente.intensity = 14 * fator * (minimo ? ganhoAmbienteMinimo(brilho, coresMetal) : 1);

  // Modelos: a versão web compacta (meshopt + quantização), lida pelo loader glTF do Babylon.
  const modelos = c.modelos.web_compacta.filter((m) => !(semEstudio && m.includes('estudio')));
  await Promise.all(modelos.map((m) => AppendSceneAsync(new URL(`../cena/${m}`, location.href).href, cena)));
  medidas.marcar('modelos_carregados');

  // Tema escuro por nome do nó (papel da malha ou do pai).
  const sombraDe = [];
  for (const malha of cena.meshes) {
    if (!malha.material || malha.name.startsWith('bola')) continue;
    const papel = papelDaMalha(c, malha.name, malha.parent?.name);
    if (papel) aplicarMaterial(malha.material, c.tema.materiais[papel]);
    if (papel?.startsWith('neon_globo')) materiaisNeon.set(malha.material, null);
    if (minimo) malha.material = materialMinimo(malha, papel ? c.tema.materiais[papel] : null);
    malha.receiveShadows = true;
    // O acrílico transparente não projeta sombra (o app faz o mesmo em acrilico_sem_sombra).
    if (!(malha.material.needAlphaBlending?.() ?? false)) sombraDe.push(malha);
  }

  // Peças animadas: a pose do .glb é a referência da regra do cena.json.
  for (const nome of NOS_ANIMADOS) {
    const no = cena.getTransformNodeByName(nome) ?? cena.getMeshByName(nome);
    if (!no) continue;
    no.rotationQuaternion ??= Quaternion.FromEulerVector(no.rotation);
    pecas[nome] = no;
    originais[nome] = { posicao: no.position.asArray(), rotacao: no.rotationQuaternion.asArray(), escala: no.scaling.asArray() };
  }

  // Mínimo: a luz base é a ambiente acima mais uma direcional na direção da luz principal (key),
  // sem sombra, com a mesma intensidade aproximada em lux que o key entrega no centro do globo.
  if (minimo) {
    const key = c.luzes.find((l) => l.nome === 'key');
    const base = new DirectionalLight('base', Vector3.FromArray(key.direcao), cena);
    base.diffuse = Color3.FromArray(key.cor.linear);
    base.specular = base.diffuse;
    base.intensity = (key.intensidade.candela / Vector3.FromArray(key.posicao).lengthSquared()) * fator * brilho;
  }

  // Luzes essenciais e de área do cena.json (as de show são só do Bevy). Intensidades pré-expostas.
  for (const luz of minimo ? [] : c.luzes) {
    // Com o painel elas nascem e ficam desligadas até a chave (aplicarLuzes).
    if (luz.papel === 'show' && !comPainel) continue;
    const cor = Color3.FromArray(luz.cor.linear);
    const pos = Vector3.FromArray(luz.posicao);
    let l;
    if (luz.tipo === 'spot') {
      // O Bevy dá o meio-ângulo do cone; o Babylon, o ângulo inteiro.
      l = new SpotLight(luz.nome, pos, Vector3.FromArray(luz.direcao), 2 * luz.angulo_externo_rad, 1, cena);
      l.innerAngle = 2 * luz.angulo_interno_rad;
      l.intensityMode = Light.INTENSITYMODE_LUMINOUSINTENSITY;
      l.intensity = luz.intensidade.candela * fator;
    } else if (luz.tipo === 'ponto') {
      l = new PointLight(luz.nome, pos, cena);
      l.intensityMode = Light.INTENSITYMODE_LUMINOUSINTENSITY;
      l.intensity = luz.intensidade.candela * fator;
    } else if (luz.tipo === 'area_retangular') {
      const no = new TransformNode(`${luz.nome}_no`, cena);
      no.position = pos;
      no.rotationQuaternion = Quaternion.FromArray(luz.rotacao_xyzw);
      l = new RectAreaLight(luz.nome, Vector3.Zero(), luz.largura_m, luz.altura_m, cena);
      l.parent = no;
      l.intensity = luz.intensidade.nits_lambertiana_um_lado * fator;
    } else {
      continue;
    }
    l.diffuse = cor;
    l.specular = cor;
    if (luz.alcance_m) l.range = luz.alcance_m;
    if (luz.nome === 'neon_globo') luzNeon = l;
    else if (luz.papel === 'show') luzesShow.push(l);
    else if (luz.papel === 'area') luzesArea.push(l);
    if (luz.sombra && l instanceof SpotLight) {
      const s = new ShadowGenerator(2048, l);
      s.usePercentageCloserFiltering = true;
      s.filteringQuality = ShadowGenerator.QUALITY_MEDIUM;
      s.bias = 0.0005;
      for (const m of sombraDe) s.addShadowCaster(m, false);
      l.metadata = { sombra: s };
    }
  }

  // O Babylon aceita 4 luzes por material no padrão; a cena tem 6 e todas precisam chegar a todos.
  // Com as luzes de show (?painel) são 11: no WebGPU o Babylon usa um bloco de uniformes por luz e mais
  // 4 por material, até o limite do aparelho por estágio (12 no padrão: 8 luzes). Acima disso ignora as
  // últimas da lista; os spots de show vêm antes das pontuais de banho e do neon.
  const blocos = engine.getCaps().maxUniformBuffersPerShaderStage;
  const totalDeLuzes = Math.min(cena.lights.length, blocos ? blocos - 4 : cena.lights.length);
  if (totalDeLuzes < cena.lights.length) console.warn(`luzes por material: ${totalDeLuzes} de ${cena.lights.length} (limite de ${blocos} blocos de uniformes)`);
  for (const m of cena.materials) m.maxSimultaneousLights = Math.max(m.maxSimultaneousLights ?? 4, totalDeLuzes);

  // Luz ambiente do .hdr (IBL pré-filtrado; funciona também no WebGL2). O mínimo fica sem ela.
  if (!minimo) {
  const hdr = new HDRCubeTexture('../cena/estudio_tv_ibl.hdr', cena, 256, false, true, false, true);
  cena.environmentTexture = hdr;
  cena.environmentIntensity = c.ambiente.intensidade * fator;
  ambienteIbl = cena.environmentIntensity;
  }

  // Câmera: as 3 do cena.json, trocadas pela posição e pelo alvo.
  camera = new FreeCamera('camera', Vector3.Zero(), cena);
  camera.minZ = c.cameras[0].perto_m;
  camera.maxZ = c.cameras[0].longe_m;
  definirCamera(cameraAtual);
  cena.activeCamera = camera;

  if (comPainel) {
    await montarPainel();
    return;
  }

  // SSAO do modo completo (o app usa o do Bevy, qualidade média sem TAA). Antes do pós padrão.
  // Os módulos do modo completo só baixam com ?completo: o download do enxuto não paga por eles.
  const extras = completo
    ? await Promise.all([
        import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/ssao2RenderingPipeline.js'),
        import('@babylonjs/core/Materials/colorCurves.js'),
        // O SSAO usa render target múltiplo; no WebGPU a extensão da engine é um módulo à parte.
        caminho === 'webgpu' ? import('@babylonjs/core/Engines/WebGPU/Extensions/engine.multiRender.js') : null,
      ])
    : null;
  if (completo) {
    const { SSAO2RenderingPipeline } = extras[0];
    // Meio-float: o SSAO roda antes do tonemapping, sobre a imagem HDR; em 8 bits ele corta o brilho.
    const ssao = new SSAO2RenderingPipeline('ssao', cena, { ssaoRatio: 0.5, blurRatio: 1 }, [camera], false, MEIO_FLOAT);
    ssao.radius = 0.25;
    ssao.totalStrength = 1.0;
    ssao.samples = 16;
    ssao.maxZ = 20;
    ssao.expensiveBlur = true;
    // Com o SSAO a cena é desenhada no alvo do pré-passe dele, que nasce sem MSAA: sem esta linha o
    // MSAA 4x do pós padrão fica sem efeito e a imagem serrilha.
    ssao.textureSamples = 4;
  }

  // Mínimo: sem pós em textura. ACES e exposição no próprio shader dos materiais; MSAA do canvas.
  if (minimo) {
    cena.imageProcessingConfiguration.toneMappingEnabled = true;
    cena.imageProcessingConfiguration.toneMappingType = ImageProcessingConfiguration.TONEMAPPING_ACES;
    cena.imageProcessingConfiguration.exposure = 1;
    bolas = criarBolas(recursosBola, BOLAS);
    return;
  }

  // Pós: HDR, ACES, bloom do pós essencial e MSAA 4x (o antisserrilhado padrão nos três candidatos).
  const b = c.pos.essencial.bloom;
  const pos = new DefaultRenderingPipeline('pos', true, cena, [camera]);
  pos.samples = 4;
  pos.bloomEnabled = true;
  pos.bloomThreshold = b.limiar;
  pos.bloomWeight = b.intensidade;
  pos.bloomKernel = 64;
  pos.bloomScale = 0.5;
  pos.imageProcessingEnabled = true;
  pos.imageProcessing.toneMappingEnabled = true;
  pos.imageProcessing.toneMappingType = ImageProcessingConfiguration.TONEMAPPING_ACES;
  pos.imageProcessing.exposure = 1;
  if (completo) {
    // Nitidez no lugar do CAS do app (força 0,45).
    pos.sharpenEnabled = true;
    pos.sharpen.edgeAmount = 0.45;
    pos.sharpen.colorAmount = 1;
    // Vinheta do tema escuro do app (intensidade 0,34): aproximada pelo peso da vinheta do Babylon.
    pos.imageProcessing.vignetteEnabled = true;
    pos.imageProcessing.vignetteWeight = 1.2;
    pos.imageProcessing.vignetteStretch = 0.2;
    // Saturação 1,08 do app: +8 na escala de -100 a +100 do Babylon.
    const curvas = new extras[1].ColorCurves();
    curvas.globalSaturation = 8;
    pos.imageProcessing.colorCurvesEnabled = true;
    pos.imageProcessing.colorCurves = curvas;
    // Deband do app.
    pos.imageProcessing.ditheringEnabled = true;
  }

  bolas = criarBolas(recursosBola, BOLAS);
  for (const bola of bolas) {
    for (const l of cena.lights) l.metadata?.sombra?.addShadowCaster(bola, false);
    bola.receiveShadows = true;
  }
}

/**
 * Painel de efeitos (?painel): baixa os módulos de todos os efeitos, cria as bolas, liga as luzes e
 * monta o pós pelo estado. As luzes trocam na hora; o pós é remontado inteiro a cada troca, porque a
 * ordem dos passes importa (SSAO, SSR e TAA antes do pós padrão, que faz o bloom e o ACES).
 */
async function montarPainel() {
  const [ssao2, curvas, ssr, taa, movimento, multi] = await Promise.all([
    import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/ssao2RenderingPipeline.js'),
    import('@babylonjs/core/Materials/colorCurves.js'),
    import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/ssrRenderingPipeline.js'),
    import('@babylonjs/core/PostProcesses/RenderPipeline/Pipelines/taaRenderingPipeline.js'),
    import('@babylonjs/core/PostProcesses/motionBlurPostProcess.js'),
    caminho === 'webgpu' ? import('@babylonjs/core/Engines/WebGPU/Extensions/engine.multiRender.js') : null,
  ]);
  modulosPainel = { ssao2, curvas, ssr, taa, movimento, multi };
  for (const m of materiaisNeon.keys()) materiaisNeon.set(m, m.emissiveColor.clone());
  bolas = criarBolas(recursosBola, BOLAS);
  for (const bola of bolas) bola.receiveShadows = true;
  for (const l of cena.lights) {
    for (const bola of bolas) l.metadata?.sombra?.addShadowCaster(bola, false);
  }
  painelEfeitos = new PainelEfeitos({
    engine: `Babylon.js ${Engine.Version}`,
    estado: efeitos,
    opcoesAA: ['nenhum', 'msaa', 'msaa_fxaa', 'taa'],
    indisponivel: {
      sombras_contato: 'o Babylon não tem sombras de contato prontas',
      neblina: 'o Babylon não tem neblina volumétrica pronta (só neblina de distância e raios de luz)',
    },
    aoMudar: (id, _valor, e) => {
      if (['luzes_area', 'luzes_show', 'sombras', 'neon', 'ibl'].includes(id)) aplicarLuzes(e);
      else if (id === 'escala') engine.setHardwareScalingLevel(nivelDeEscalaBase / e.escala);
      else montarPos(e);
    },
  });
  // Depois do painel: ele corrige o estado lido do endereço (antisserrilhado que a engine não tem).
  aplicarLuzes(efeitos);
  engine.setHardwareScalingLevel(nivelDeEscalaBase / efeitos.escala);
  montarPos(efeitos);
}

function aplicarLuzes(e) {
  for (const l of luzesArea) l.setEnabled(e.luzes_area);
  for (const l of luzesShow) l.setEnabled(e.luzes_show);
  // A pontual do neon é uma luz de show do app: acende com o neon e com as luzes de show.
  luzNeon?.setEnabled(e.neon && e.luzes_show);
  for (const [m, cor] of materiaisNeon) m.emissiveColor = e.neon ? cor : Color3.Black();
  for (const l of cena.lights) if (l.metadata?.sombra) l.shadowEnabled = e.sombras;
  cena.environmentIntensity = e.ibl ? ambienteIbl : 0;
}

/** Desfaz o pós anterior e monta o do estado, na ordem SSAO → SSR → TAA → pós padrão → desfoque. */
function montarPos(e) {
  const { ssao2, curvas, ssr, taa, movimento } = modulosPainel;
  for (const desfazer of posPainel?.desfazer ?? []) desfazer();
  cena.disablePrePassRenderer?.();
  cena.disableGeometryBufferRenderer?.();
  const desfazer = [];
  const amostras = e.aa === 'msaa' || e.aa === 'msaa_fxaa' ? 4 : 1;
  if (e.ssao) {
    const s = new ssao2.SSAO2RenderingPipeline('ssao', cena, { ssaoRatio: 0.5, blurRatio: 1 }, [camera], false, MEIO_FLOAT);
    s.radius = 0.25;
    s.totalStrength = 1.0;
    s.samples = 16;
    s.maxZ = 20;
    s.expensiveBlur = true;
    s.textureSamples = amostras;
    desfazer.push(() => s.dispose());
  }
  if (e.ssr) {
    const r = new ssr.SSRRenderingPipeline('ssr', cena, [camera], false, MEIO_FLOAT);
    r.thickness = 0.1;
    r.maxDistance = 10;
    r.step = 1;
    r.strength = 1;
    r.reflectivityThreshold = 0.04;
    r.samples = amostras;
    // Sem estas linhas o metal vira espelho (achado do veredito, 13/12/2026):
    // - a imagem chega aqui em HDR linear (antes do ACES do pós padrão), mas o SSR do Babylon supõe
    //   entrada e saída em gama, e o pós padrão espera a saída linear;
    // - sem borrão pela rugosidade, o aço escovado reflete nítido como cromo;
    // - sem Fresnel, a reflexão tem a mesma força em qualquer ângulo.
    r.inputTextureColorIsInGammaSpace = false;
    r.generateOutputInGammaSpace = false;
    r.blurDispersionStrength = 0.03;
    r.roughnessFactor = 0.2;
    r.useFresnel = true;
    r.attenuateFacingCamera = true;
    // attenuateBackfaceReflection fica desligado: no WebGPU o shader WGSL do SSR do Babylon 9.39 não
    // compila com ele ("unresolved value 'hitPixel'") e a tela fica preta.
    desfazer.push(() => r.dispose());
  }
  if (e.aa === 'taa') {
    const t = new taa.TAARenderingPipeline('taa', cena, [camera], MEIO_FLOAT);
    // Reprojeção pela velocidade: sem ela as bolas em movimento deixam rastro.
    t.reprojectHistory = true;
    t.clampHistory = true;
    desfazer.push(() => t.dispose());
  }
  const b = cenaJson.pos.essencial.bloom;
  const pos = new DefaultRenderingPipeline('pos', true, cena, [camera]);
  pos.samples = amostras;
  pos.fxaaEnabled = e.aa === 'msaa_fxaa';
  pos.bloomEnabled = e.bloom;
  pos.bloomThreshold = b.limiar;
  pos.bloomWeight = b.intensidade;
  pos.bloomKernel = 64;
  pos.bloomScale = 0.5;
  pos.imageProcessingEnabled = true;
  pos.imageProcessing.toneMappingEnabled = true;
  pos.imageProcessing.toneMappingType = ImageProcessingConfiguration.TONEMAPPING_ACES;
  pos.imageProcessing.exposure = 1;
  pos.sharpenEnabled = e.nitidez;
  pos.sharpen.edgeAmount = 0.45;
  pos.sharpen.colorAmount = 1;
  pos.imageProcessing.vignetteEnabled = e.vinheta;
  pos.imageProcessing.vignetteWeight = 1.2;
  pos.imageProcessing.vignetteStretch = 0.2;
  if (e.saturacao) {
    const cc = new curvas.ColorCurves();
    cc.globalSaturation = 8;
    pos.imageProcessing.colorCurvesEnabled = true;
    pos.imageProcessing.colorCurves = cc;
  }
  pos.imageProcessing.ditheringEnabled = e.deband;
  pos.chromaticAberrationEnabled = e.aberracao;
  pos.depthOfFieldEnabled = e.dof;
  desfazer.push(() => pos.dispose());
  if (e.movimento) {
    const m = new movimento.MotionBlurPostProcess('movimento', cena, 1.0, camera);
    m.motionStrength = 1;
    m.motionBlurSamples = 32;
    desfazer.push(() => m.dispose(camera));
  }
  posPainel = { pos, desfazer: desfazer.reverse() };
  focarDof();
}

/** Profundidade de campo: foco no alvo da câmera atual (o Babylon mede a distância em milímetros). */
function focarDof() {
  const pos = posPainel?.pos;
  if (!pos?.depthOfFieldEnabled) return;
  const cam = cenaJson.cameras[cameraAtual];
  pos.depthOfField.focusDistance = Vector3.Distance(Vector3.FromArray(cam.posicao), Vector3.FromArray(cam.alvo)) * 1000;
  pos.depthOfField.fStop = 2.8;
  pos.depthOfField.focalLength = 50;
}

/** Cores e parâmetros de um papel do tema (cena.json → tema.materiais), como aplicar_material da F3a. */
function aplicarMaterial(m, def) {
  if (!def || !(m instanceof PBRMaterial)) return;
  if (def.cor_base?.linear) m.albedoColor = Color3.FromArray(def.cor_base.linear);
  if (def.rugosidade !== undefined) m.roughness = def.rugosidade;
  if (def.metalico !== undefined) m.metallic = def.metalico;
  if (def.clearcoat !== undefined) {
    m.clearCoat.isEnabled = true;
    m.clearCoat.intensity = def.clearcoat;
    if (def.clearcoat_rugosidade !== undefined) m.clearCoat.roughness = def.clearcoat_rugosidade;
  }
  // Reflectância do Bevy: F0 = 0,16 r²; o F0 padrão do Babylon é 0,04.
  if (def.reflectancia_bevy !== undefined) m.metallicF0Factor = 4 * def.reflectancia_bevy ** 2;
  if (def.emissivo_linear) {
    m.emissiveColor = Color3.FromArray(def.emissivo_linear);
    m.emissiveIntensity = 1;
  }
}

/**
 * Mínimo: tira o verniz e o emissivo dos LEDs. O metal não tem cor difusa: a cor dele vem do reflexo do
 * ambiente, que o mínimo não tem, e ele ficaria preto; com a cor base dele como difusa, fica branco.
 * Aqui ele vira dielétrico com a mesma rugosidade e uma cor fixa do grupo (CORES_MINIMO). Materiais
 * divididos entre grupos (o aço e o alumínio estão no aro, nos parafusos e em outras peças) ganham uma
 * cópia por grupo.
 */
function materialMinimo(malha, def) {
  const m = malha.material;
  // Instâncias usam o material da malha de origem, que já passa por aqui.
  if (!(m instanceof PBRMaterial) || malha.getClassName() === 'InstancedMesh') return m;
  // O tema (aplicarMaterial) roda de novo para cada malha que divide o material e religa verniz,
  // metálico e emissivo: o desligamento vale a cada chamada, não só na primeira.
  if (!metalicoOriginal.has(m)) metalicoOriginal.set(m, m.metallic ?? 0);
  m.clearCoat.isEnabled = false;
  m.metallic = 0;
  m.emissiveColor = Color3.Black();
  m.emissiveTexture = null;
  m.alpha = opacidadeMinimo(m.name, m.alpha);
  if (ehLed(def)) {
    m.unlit = true;
    m.albedoColor = Color3.FromArray(def.cor_base.linear).scale(LED_MINIMO);
    return m;
  }
  if (!coresMetal) return m;
  const grupo = grupoMinimo({ nomeMalha: malha.name, nomeMaterial: m.name, metalicoOriginal: metalicoOriginal.get(m) });
  if (!grupo) return m;
  const chave = `${m.name}·${grupo}`;
  if (!copiasMinimo.has(chave)) {
    const copia = m.clone(`${m.name}_minimo_${grupo}`);
    if (grupo === 'aro') copia.albedoColor = (cena.getMaterialByName('estrutura')?.albedoColor ?? Color3.FromArray(CORES_MINIMO.ferro_fosco).toLinearSpace()).clone();
    else if (grupo === 'outro') copia.albedoColor = m.albedoColor.scale(escalaMetalOutro(m.albedoColor.asArray()));
    else copia.albedoColor = Color3.FromArray(CORES_MINIMO[grupo]).toLinearSpace();
    copiasMinimo.set(chave, copia);
  }
  return copiasMinimo.get(chave);
}

function definirCamera(i) {
  if (!camera) return;
  const cam = cenaJson.cameras[i];
  camera.position = Vector3.FromArray(cam.posicao);
  camera.setTarget(Vector3.FromArray(cam.alvo));
  camera.fov = (cam.fov_vertical_graus * Math.PI) / 180;
  cameraAtual = i;
  focarDof();
}

function aplicarQuadro(q) {
  if (!q || q.length < QUADRO_BOLAS + BOLAS * 7) return;
  const poses = poseDasPecas(cenaJson, q, originais);
  for (const [nome, pose] of Object.entries(poses)) {
    const no = pecas[nome];
    no.position.fromArray(pose.posicao);
    no.rotationQuaternion.fromArray(pose.rotacao);
    no.scaling.fromArray(pose.escala);
  }
  for (let k = 0; k < bolas.length; k++) {
    const i = QUADRO_BOLAS + k * 7;
    bolas[k].position.set(q[i], q[i + 1], q[i + 2]);
    bolas[k].rotationQuaternion.set(q[i + 3], q[i + 4], q[i + 5], q[i + 6]).normalize();
  }
}

// Pronto: a cena inteira com os shaders compilados e o primeiro quadro da física aplicado; o aviso
// sai dois quadros depois, como na F3a.
let quadroInicial = null;
rep?.aoPrimeiroQuadro((q) => {
  quadroInicial = q;
});
const esperarFisica = () => new Promise((ok) => {
  const ver = () => (oraculo || quadroInicial ? ok() : setTimeout(ver, 10));
  ver();
});
Promise.all([cena.whenReadyAsync(), esperarFisica()]).then(() => {
  if (quadroInicial) aplicarQuadro(quadroInicial);
  let depois = 0;
  const obs = cena.onAfterRenderObservable.add(() => {
    if (++depois < 2) return;
    cena.onAfterRenderObservable.remove(obs);
    medidas.marcar('primeiro_quadro');
    pronto = true;
  });
});

for (const [i] of CAMERAS.entries()) {
  $(`cam${i}`).onclick = () => definirCamera(i);
}
$('btEsconder').onclick = () => $('painel').classList.add('escondido');
addEventListener('keydown', (e) => {
  if (e.key === 'h' || e.key === 'H') $('painel').classList.toggle('escondido');
  if (['1', '2', '3'].includes(e.key) && !auto) definirCamera(Number(e.key) - 1);
});
$('btRoteiro').onclick = () => {
  const q = new URLSearchParams(location.search);
  q.set('auto', '');
  q.set('rodadas', '3');
  q.set('rodada', '1');
  location.search = q.toString();
};

let tocando = false;
let medindo = false;
let terminado = false;
let ultimoPainel = 0;

if (rep) {
  const esperarPronto = () => new Promise((ok) => {
    const ver = () => (pronto ? ok() : requestAnimationFrame(ver));
    ver();
  });
  Promise.all([esperarPronto(), rep.prontoParaTocar()]).then(() => {
    rep.comecar(performance.now());
    tocando = true;
    $('btRoteiro').disabled = auto;
    if (auto) {
      medindo = true;
      definirCamera(0);
      medidas.definirCamera(CAMERAS[0]);
      medidas.iniciarRoteiro();
    }
  });
}

// Um laço só: medida, quadro da física e desenho no mesmo callback do rAF do Babylon.
engine.runRenderLoop(() => {
  const agora = performance.now();
  medidas.quadro(agora);
  painelEfeitos?.quadro(agora);
  if (tocando && !terminado) {
    aplicarQuadro(rep.quadroEm(agora));
    if (medindo) {
      const t = Math.max(0, rep.tempoEm(agora) - rep.tempoInicialS());
      const cam = Math.floor(t / TROCA_CAMERA_S) % CAMERAS.length;
      if (cam !== cameraAtual) {
        definirCamera(cam);
        medidas.definirCamera(CAMERAS[cam]);
      }
    }
    if (rep.terminou(agora)) {
      terminado = true;
      if (medindo) terminarRoteiro();
    }
  }
  cena.render();
  if (agora - ultimoPainel > 500) {
    ultimoPainel = agora;
    atualizarPainel(agora);
  }
});

function atualizarPainel(agora) {
  if (oraculo) return;
  const linhas = [];
  if (!pronto) linhas.push('carregando a cena…');
  else linhas.push(`primeiro quadro: ${Math.round(medidas.marcas.primeiro_quadro)} ms`);
  if (rep) {
    const t = rep.tempoEm(agora) - rep.tempoInicialS();
    linhas.push(`física: ${rep.calculadoS().toFixed(1)} s calculados${rep.terminouCalculo ? ' (fim)' : ''} · tela em ${tocando ? t.toFixed(1) : '-'} s`);
    if (rep.erro) linhas.push(`erro na física: ${rep.erro}`);
  }
  linhas.push(`câmera: ${CAMERAS[cameraAtual]}${medindo ? ' · medindo' : ''}${terminado ? ' · fim' : ''}`);
  $('estado').textContent = linhas.join('\n');
}

async function terminarRoteiro() {
  medidas.pararRoteiro();
  $('estado').textContent = 'gravando a medida…';
  const m = await medidas.enviar({
    reprodutor: rep,
    canvas,
    extra: { info_candidato: { caminho, motivo_do_caminho: escolha.motivo, adaptador_ms: escolha.adaptadorMs, babylon: Engine.Version, completo, minimo, brilho: minimo ? brilho : null, cores_metal: minimo ? coresMetal : null, luzes_por_material: cena.materials[0]?.maxSimultaneousLights } },
  });
  const f = m.fps;
  $('saida').textContent = [
    `primeiro quadro: ${m.marcas_ms.primeiro_quadro} ms`,
    ...CAMERAS.map((c) => `${c}: ${f[c]?.fps_medio} FPS · 1% low ${f[c]?.fps_1pct_low} · pior ${f[c]?.pior_quadro_ms} ms`),
    `física: r = ${m.fisica.r?.toFixed(3)} · esperas ${m.fisica.esperas}`,
    `gravada em ${m.gravada_em}`,
  ].join('\n');
  if (rodada < rodadas) {
    const q = new URLSearchParams(location.search);
    q.set('rodada', String(rodada + 1));
    setTimeout(() => (location.search = q.toString()), 3000);
  }
}

// Diagnóstico pelo console.
window.e2_babylon = { engine, cena, medidas, caminho, escolha };
