// Laboratório do E2 · F3c (TASK-SPIKE-008): página do candidato Three.js.
//
// Parâmetros da URL (os mesmos das páginas do Bevy e do Babylon):
//   ?webgl2        força o recuo (sem isso: WebGPU quando o navegador tiver, ver comum/caminho.js)
//   ?auto          mede o roteiro: o sorteio da semente 1 inteiro, trocando de câmera a cada 10 s
//                  simulados, e grava em saida/medidas/
//   ?rodadas=3     com ?auto, recarrega a página e mede de novo até a 3ª rodada
//   ?camera=0..2   câmera inicial fora do roteiro
//   ?oraculo       as bolas 00 e 1 a 100 de frente, para comparar com cena/bola/oraculo_folha.png
//   ?sem_estudio   diagnóstico do celular: só o globo, a mesa e as luzes (sem o estudio.glb)
//   ?escala=0.5    diagnóstico do celular: fração da resolução nativa em cada eixo
//   ?minimo        o padrão do celular, igual ao do Babylon (web/comum/minimo.js): só a geometria,
//                  os materiais e a luz base, sem pós em textura (ACES no shader, MSAA do canvas)
//   ?brilho=1.5    com ?minimo: multiplica a luz base (padrão em BRILHO_MINIMO)
//   ?cores_metal=0 com ?minimo, diagnóstico: sem as cores fixas dos metais e sem o preenchimento extra
//   ?completo      a versão mais bonita do Three.js: o máximo que ele tem (decisão do Portão 1 da F3c),
//                  mesmo que difira das outras engines. Medidas com ele são informativas
//   ?painel        F4 (TASK-SPIKE-009): painel de efeitos (web/comum/painel.js) para ligar e desligar cada
//                  efeito sem recarregar, com o FPS ao vivo. Parte do normal ou, com ?completo, do completo;
//                  cria também as luzes de show (escondidas) e a caixa da neblina, e monta o pós pela
//                  função montarPosPainel
//
// O normal (sem parâmetro) é o meio-termo igual nas engines: a cena do contrato com as luzes
// essenciais e de área, o reflexo do .hdr, a sombra do key, bloom, ACES e MSAA 4×.
//
// Sem CDN: o Three.js não busca nada fora. A tabela das luzes de área vem embutida
// (RectAreaLightTexturesLib) e o decodificador do meshopt (o mesmo 1.2.0 que comprimiu os modelos)
// vai no pacote.
//
// Luzes "pré-expostas", como no Babylon: o Bevy aplica a exposição (cena.json → exposicao) às luzes e
// ao IBL, mas não ao emissivo nem ao fundo. Aqui a exposição da imagem fica neutra (0,6, que desfaz o
// ganho próprio do ACES do Three) e as intensidades das
// luzes e do IBL já saem multiplicadas pelo fator; o emissivo e o fundo entram como estão. As unidades
// do Three são as do contrato: candela no spot e no ponto, nits na luz de área, lux na direcional.

import * as THREE from 'three/webgpu';
import { pass, mrt, output, normalView, builtinAOContext, renderOutput, saturation, screenUV, vec2, vec4, float, uniform, interleavedGradientNoise, screenCoordinate, metalness, roughness, velocity, blendColor } from 'three/tsl';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { HDRLoader } from 'three/addons/loaders/HDRLoader.js';
import { RectAreaLightTexturesLib } from 'three/addons/lights/RectAreaLightTexturesLib.js';
import { bloom } from 'three/addons/tsl/display/BloomNode.js';
import { MeshoptDecoder } from '../../cena/node_modules/meshoptimizer/meshopt_decoder.mjs';

import { escolherCaminho } from '../comum/caminho.js';
import { Reprodutor } from '../comum/reprodutor.js';
import { Medidas } from '../comum/medidas.js';
import { papelDaMalha, poseDasPecas, NOS_ANIMADOS, QUADRO_BOLAS, BOLAS } from '../comum/cena.js';
import { BRILHO_MINIMO, LED_MINIMO, CORES_MINIMO, ganhoAmbienteMinimo, ehLed, grupoMinimo, escalaMetalOutro, srgbParaLinear, opacidadeMinimo } from '../comum/minimo.js';
import { prepararBolas, criarBolas, montarOraculo } from './bola.js';
import { PainelEfeitos, lerEstado } from '../comum/painel.js';

const CAMERAS = ['plano_aberto', 'close_catraca', 'frontal'];
const TROCA_CAMERA_S = 10;
// Estado do mínimo: metálico de cada material antes da troca e as cópias por grupo (materialMinimo).
const metalicoOriginal = new Map();
const copiasMinimo = new Map();
const materiaisPorNome = new Map();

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
const PERFIL_COMPLETO = { luzes_show: true, neblina: true, ssao: true, nitidez: true, vinheta: true, saturacao: true, deband: true };
const efeitos = comPainel ? lerEstado(completo ? PERFIL_COMPLETO : {}) : null;
// Rótulo da variante: vai na medida e no nome do arquivo.
const variante = [completo && 'completo', minimo && 'minimo', semEstudio && 'sem-estudio', escala && `escala-${escala}`, minimo && p.has('brilho') && `brilho-${brilho}`, !coresMetal && 'sem-cores-metal', comPainel && 'painel'].filter(Boolean).join('-');
const $ = (id) => document.getElementById(id);

const escolha = await escolherCaminho({ forcarWebgl2: p.has('webgl2') });
let caminho = escolha.caminho;
const medidas = new Medidas({ tarefa: 'TASK-SPIKE-008', candidato: 'three', caminho, rodada, variante });
medidas.marcar('caminho_escolhido');

// A física começa junto com o download da engine, igual nos três candidatos.
const rep = oraculo ? null : new Reprodutor({ urlWorker: '../fisica.worker.js' });

const texto = (url) => fetch(url).then((r) => r.text());
const dados = Promise.all([texto('../cena/cena.json').then(JSON.parse), texto('../cena/bola/bola.json').then(JSON.parse), texto('../cena/bola/bola.wgsl')]);

if (oraculo) {
  $('palco').classList.add('oraculo');
  $('painel').classList.add('escondido');
}

// Um renderizador só para os dois caminhos: o WebGPURenderer, com o backend WebGL2 quando o
// caminho.js escolhe o recuo (ou quando o WebGPU falha ao iniciar, o que o Three faz sozinho).
const canvas = $('tela');
const renderer = new THREE.WebGPURenderer({ canvas, antialias: true, forceWebGL: caminho === 'webgl2' });
await renderer.init();
const webgpu = renderer.backend.isWebGPUBackend === true;
if (caminho === 'webgpu' && !webgpu) {
  caminho = 'webgl2';
  medidas.caminho = caminho;
  escolha.motivo = 'o WebGPURenderer caiu no backend WebGL2 ao iniciar';
}
const razaoDePixel = () => devicePixelRatio * (escala ?? 1) * (efeitos?.escala ?? 1);
// Declarada antes do ouvinte de resize: no Android a barra de endereço some durante o carregamento e
// dispara resize antes de a cena existir.
let camera;
function redimensionar() {
  renderer.setPixelRatio(razaoDePixel());
  renderer.setSize(canvas.clientWidth, canvas.clientHeight, false);
  if (camera?.isPerspectiveCamera) {
    camera.aspect = canvas.clientWidth / canvas.clientHeight;
    camera.updateProjectionMatrix();
  }
}
addEventListener('resize', redimensionar);
renderer.toneMapping = oraculo ? THREE.NoToneMapping : THREE.ACESFilmicToneMapping;
// O ACES do Three multiplica a cor por 1/0,6 antes da curva ("ambiente de visão mais claro", nas
// palavras do código dele); o ACES fitted do Bevy e o do Babylon, não. A exposição 0,6 desfaz isso.
renderer.toneMappingExposure = 0.6;
renderer.shadowMap.enabled = !minimo && !oraculo;
renderer.shadowMap.type = THREE.PCFShadowMap;
THREE.RectAreaLightNode.setLTC(RectAreaLightTexturesLib.init());

$('caminho').textContent = caminho + (oraculo ? ' · oráculo' : '') + (variante ? ` · ${variante}` : '');
// Rótulo fixo para as capturas de comparação (fica visível com o painel escondido).
$('rotulo').textContent = `Three.js r${THREE.REVISION} · ${caminho === 'webgpu' ? 'WebGPU' : 'WebGL2'} · ${completo ? 'completo' : minimo ? 'mínimo' : 'enxuto'}${semEstudio ? ' · sem estúdio' : ''}${escala ? ` · escala ${escala}` : ''}${minimo && p.has('brilho') ? ` · brilho ${brilho}` : ''}${coresMetal ? '' : ' · sem cores de metal'}${comPainel ? ' · painel' : ''}`;
if (oraculo) $('rotulo').hidden = true;
$('rodada').textContent = `${rodada}/${auto ? rodadas : '-'}`;
medidas.marcar('engine_pronta');

const [cenaJson, bolaJson, bolaWgsl] = await dados;
medidas.marcar('js_carregado');

const cena = new THREE.Scene();
const recursosBola = await prepararBolas({ webgpu, bola: bolaJson, wgsl: bolaWgsl, urlGlifos: '../cena/bola/glifos_sdf.png', oraculo });

let pronto = false;
let bolas = [];
const pecas = {};
const originais = {};
let cameraAtual = Number(p.get('camera') ?? 0);
let pos = null;
const luzesDeShow = [];
// Para o painel: as luzes de área, a do neon, os materiais do neon, a neblina e o pós montado.
const luzesArea = [];
let luzNeon = null;
const materiaisNeon = new Map();
let ambienteIbl = 0;
let modulosPainel = null;
let caixaNeblina = null;
let efeitosMontados = [];
let painelEfeitos = null;
const focoDof = uniform(3);
// Camada só da caixa da neblina e dos spots de show que fazem os feixes.
const CAMADA_VOLUME = 10;

if (oraculo) {
  camera = montarOraculo({ cena, ...recursosBola, raio: bolaJson.raio_m });
} else {
  await montarCena(cenaJson.exposicao.fator_linear);
}
redimensionar();
medidas.marcar('iniciar_retornou');

async function montarCena(fator) {
  const c = cenaJson;
  // Fundo e luz ambiente constante do tema escuro do app (lacuna do cena.json v1, como na F3a e na F3b).
  cena.background = new THREE.Color().setRGB(0.015, 0.022, 0.042, THREE.SRGBColorSpace);
  const corAmbiente = new THREE.Color().setRGB(0.55, 0.7, 0.95, THREE.SRGBColorSpace);
  // O Three divide a luz ambiente por π (Lambert); a do Bevy e a hemisférica do Babylon, não.
  const ambiente = new THREE.HemisphereLight(corAmbiente, corAmbiente, 14 * fator * Math.PI * (minimo ? ganhoAmbienteMinimo(brilho, coresMetal) : 1));
  cena.add(ambiente);

  // Modelos: a versão web compacta (meshopt + quantização), lida pelo GLTFLoader.
  const carregador = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
  const modelos = c.modelos.web_compacta.filter((m) => !(semEstudio && m.includes('estudio')));
  const cenas = await Promise.all(modelos.map((m) => carregador.loadAsync(`../cena/${m}`)));
  for (const g of cenas) cena.add(g.scene);
  medidas.marcar('modelos_carregados');

  // Tema escuro por nome do nó (papel da malha ou do pai).
  const malhas = [];
  cena.traverse((o) => {
    if (o.isMesh) malhas.push(o);
  });
  for (const malha of malhas) {
    const papel = papelDaMalha(c, malha.name, malha.parent?.name);
    const def = papel ? c.tema.materiais[papel] : null;
    if (def) malha.material = aplicarMaterial(malha.material, def);
    materiaisPorNome.set(malha.material.name, malha.material);
    if (papel?.startsWith('neon_globo')) materiaisNeon.set(malha.material, malha.material.emissive.clone());
  }
  if (minimo) for (const malha of malhas) malha.material = materialMinimo(malha, papelDaMalha(c, malha.name, malha.parent?.name));
  for (const malha of malhas) {
    malha.receiveShadow = !minimo;
    // O acrílico transparente não projeta sombra (o app faz o mesmo em acrilico_sem_sombra).
    malha.castShadow = !minimo && !malha.material.transparent;
  }

  // Peças animadas: a pose do .glb é a referência da regra do cena.json.
  for (const nome of NOS_ANIMADOS) {
    const no = cena.getObjectByName(nome);
    if (!no) continue;
    pecas[nome] = no;
    originais[nome] = { posicao: no.position.toArray(), rotacao: no.quaternion.toArray(), escala: no.scale.toArray() };
  }

  // Mínimo: a luz base é a ambiente acima mais uma direcional na direção da luz principal (key),
  // sem sombra, com a mesma intensidade aproximada em lux que o key entrega no centro do globo.
  if (minimo) {
    const key = c.luzes.find((l) => l.nome === 'key');
    const d = new THREE.Vector3().fromArray(key.direcao);
    const base = new THREE.DirectionalLight(new THREE.Color().fromArray(key.cor.linear), (key.intensidade.candela / new THREE.Vector3().fromArray(key.posicao).lengthSq()) * fator * brilho);
    base.position.copy(d).multiplyScalar(-10);
    cena.add(base, base.target);
  }

  // Luzes do cena.json: as essenciais e as de área no normal; no completo, também as de show (o máximo
  // do Three). Intensidades pré-expostas.
  for (const luz of minimo ? [] : c.luzes) {
    if (luz.papel === 'show' && !completo && !comPainel) continue;
    const cor = new THREE.Color().fromArray(luz.cor.linear);
    const posicao = new THREE.Vector3().fromArray(luz.posicao);
    let l;
    if (luz.tipo === 'spot') {
      // O Three e o Bevy dão o meio-ângulo do cone; a penumbra do Three é a fração do cone que esmaece.
      l = new THREE.SpotLight(cor, luz.intensidade.candela * fator, luz.alcance_m ?? 0, luz.angulo_externo_rad, 1 - luz.angulo_interno_rad / luz.angulo_externo_rad, 2);
      l.position.copy(posicao);
      l.target.position.copy(posicao).add(new THREE.Vector3().fromArray(luz.direcao));
      cena.add(l.target);
    } else if (luz.tipo === 'ponto') {
      l = new THREE.PointLight(cor, luz.intensidade.candela * fator, luz.alcance_m ?? 0, 2);
      l.position.copy(posicao);
    } else if (luz.tipo === 'area_retangular') {
      // A luz de área do Three emite no -Z local, o mesmo eixo da rotação do cena.json.
      l = new THREE.RectAreaLight(cor, luz.intensidade.nits_lambertiana_um_lado * fator, luz.largura_m, luz.altura_m);
      l.position.copy(posicao);
      l.quaternion.fromArray(luz.rotacao_xyzw);
    } else {
      continue;
    }
    l.name = luz.nome;
    if (luz.sombra && l.isSpotLight) {
      l.castShadow = true;
      l.shadow.mapSize.set(2048, 2048);
      l.shadow.bias = -0.0002;
      l.shadow.normalBias = 0.01;
      l.shadow.camera.near = 0.2;
      l.shadow.camera.far = luz.alcance_m ?? 20;
    }
    if (luz.papel === 'show') luzesDeShow.push(l);
    if (luz.nome === 'neon_globo') luzNeon = l;
    else if (luz.papel === 'area') luzesArea.push(l);
    cena.add(l);
  }

  // Luz ambiente do .hdr (o Three faz o PMREM). O mínimo fica sem ela.
  if (!minimo) {
    const hdr = await new HDRLoader().loadAsync(`../cena/${c.ambiente.ibl}`);
    hdr.mapping = THREE.EquirectangularReflectionMapping;
    cena.environment = hdr;
    cena.environmentIntensity = c.ambiente.intensidade * fator;
    ambienteIbl = cena.environmentIntensity;
  }

  // Câmera: as 3 do cena.json, trocadas pela posição e pelo alvo.
  const cam0 = c.cameras[0];
  camera = new THREE.PerspectiveCamera(cam0.fov_vertical_graus, 1, cam0.perto_m, cam0.longe_m);
  definirCamera(cameraAtual);

  bolas = criarBolas(recursosBola, BOLAS, cena, !minimo);

  // Mínimo: sem pós em textura. ACES no próprio shader dos materiais; MSAA do canvas.
  if (minimo) {
    tonemappingNosMateriais();
    return;
  }

  // Pós do normal: HDR, MSAA 4× no passe da cena, bloom do pós essencial, ACES e sRGB na saída.
  const b = c.pos.essencial.bloom;
  if (comPainel) {
    await montarPainel();
    return;
  }
  const passe = pass(cena, camera, { samples: 4 });
  pos = new THREE.RenderPipeline(renderer);
  if (!completo) {
    const corCena = passe.getTextureNode('output');
    pos.outputNode = corCena.add(bloom(corCena, b.intensidade, 0.5, b.limiar));
    return;
  }

  // Completo: o máximo do Three.js. Os módulos só baixam com ?completo: o download do normal não paga.
  const [{ ao }, { sharpen }, { gaussianBlur }] = await Promise.all([
    import('three/addons/tsl/display/GTAONode.js'),
    import('three/addons/tsl/display/SharpenNode.js'),
    import('three/addons/tsl/display/GaussianBlurNode.js'),
  ]);
  // GTAO (o SSAO do app): um pré-passe com as normais e a profundidade, e a oclusão aplicada só à luz
  // indireta (ambiente e IBL), como o SSAO do Bevy, pelo contexto de AO embutido do Three.
  const prePasse = pass(cena, camera);
  prePasse.setMRT(mrt({ output: normalView }));
  const oclusao = ao(prePasse.getTextureNode('depth'), prePasse.getTextureNode(), camera);
  oclusao.resolutionScale = 0.5;
  oclusao.radius.value = 0.25;
  passe.contextNode = builtinAOContext(oclusao.getTextureNode().sample(screenUV).r);
  const comOclusao = passe.getTextureNode('output');
  // Neblina volumétrica com os feixes das luzes de show (o FogVolume do app, cena.json → neblina): uma
  // caixa com VolumeNodeMaterial, iluminada só pelas luzes de show (camada própria), desenhada num passe
  // a meia resolução, borrada e somada à imagem HDR. A profundidade da cena corta os raios.
  const nb = c.neblina;
  const volume = new THREE.VolumeNodeMaterial({ steps: 16 });
  volume.offsetNode = interleavedGradientNoise(screenCoordinate.xy);
  // Densidade × espalhamento × intensidade da luz do app, sobre o 0,01 interno do Three e a fase
  // isotrópica (1/4π); a cor da neblina tinge os feixes. GANHO_NEBLINA: calibrado a olho no plano aberto
  // (13/12/2026), porque o modelo do Three não é o do FogVolume do Bevy: com 1 os feixes não aparecem,
  // com 40 a sala inteira fica branca.
  const GANHO_NEBLINA = 15;
  const espalhamento = uniform(new THREE.Color().fromArray(nb.cor.linear).multiplyScalar((GANHO_NEBLINA * nb.densidade * nb.espalhamento * nb.intensidade_luz * 100) / (4 * Math.PI)));
  volume.scatteringNode = () => espalhamento;
  volume.depthNode = passe.getTextureNode('depth').sample(screenUV).r;
  const caixa = new THREE.Mesh(new THREE.BoxGeometry(...nb.caixa.tamanho), volume);
  caixa.position.fromArray(nb.caixa.centro);
  caixa.receiveShadow = true;
  caixa.layers.set(CAMADA_VOLUME);
  caixa.name = 'neblina';
  caixa.userData.espalhamento = espalhamento;
  cena.add(caixa);
  // Só os spots de show fazem feixe: as pontuais de show (banho e neon) encheriam a caixa de névoa por igual.
  for (const l of luzesDeShow) if (l.isSpotLight) l.layers.enable(CAMADA_VOLUME);
  const camadas = new THREE.Layers();
  camadas.set(CAMADA_VOLUME);
  const passeVolume = pass(cena, camera, { depthBuffer: false });
  passeVolume.setLayers(camadas);
  passeVolume.setResolutionScale(0.5);
  const feixes = gaussianBlur(passeVolume.getTextureNode(), 1, 1);
  const comFeixes = comOclusao.add(feixes);
  const hdrFinal = comFeixes.add(bloom(comFeixes, b.intensidade, 0.5, b.limiar));
  // Saída: ACES e sRGB aqui, e o resto em LDR (saturação 1,08, vinheta 0,34, nitidez no lugar do CAS
  // e deband do app).
  pos.outputColorTransform = false;
  let ldr = renderOutput(hdrFinal);
  ldr = saturation(ldr, float(c.pos.efeitos.saturacao ?? 1.08));
  const vinheta = float(1).sub(screenUV.sub(0.5).length().mul(1.25).pow(2.5).mul(0.34)).clamp(0, 1);
  ldr = vec4(ldr.rgb.mul(vinheta), ldr.a);
  ldr = sharpen(ldr, uniform(0.6));
  const ruido = interleavedGradientNoise(screenCoordinate.xy).sub(0.5).div(255);
  pos.outputNode = vec4(ldr.rgb.add(ruido), 1);
}

/**
 * Painel de efeitos (?painel): baixa os módulos de todos os efeitos, cria a caixa da neblina, liga as
 * luzes e monta o pós pelo estado. As luzes trocam na hora (a troca de luzes ou de sombra recompila os
 * materiais); o pós por nós é remontado inteiro a cada troca.
 */
async function montarPainel() {
  const nomes = ['GTAONode', 'SharpenNode', 'GaussianBlurNode', 'SSRNode', 'TRAANode', 'FXAANode', 'SMAANode', 'DepthOfFieldNode', 'ChromaticAberrationNode', 'MotionBlur'];
  const mods = await Promise.all([
    import('three/addons/tsl/display/GTAONode.js'),
    import('three/addons/tsl/display/SharpenNode.js'),
    import('three/addons/tsl/display/GaussianBlurNode.js'),
    import('three/addons/tsl/display/SSRNode.js'),
    import('three/addons/tsl/display/TRAANode.js'),
    import('three/addons/tsl/display/FXAANode.js'),
    import('three/addons/tsl/display/SMAANode.js'),
    import('three/addons/tsl/display/DepthOfFieldNode.js'),
    import('three/addons/tsl/display/ChromaticAberrationNode.js'),
    import('three/addons/tsl/display/MotionBlur.js'),
  ]);
  modulosPainel = Object.fromEntries(nomes.map((n, i) => [n, mods[i]]));

  // Neblina: a mesma caixa do completo (ver montarCena), criada sempre e escondida pela chave.
  const nb = cenaJson.neblina;
  const volume = new THREE.VolumeNodeMaterial({ steps: 16 });
  volume.offsetNode = interleavedGradientNoise(screenCoordinate.xy);
  const GANHO_NEBLINA = 15;
  const espalhamento = uniform(new THREE.Color().fromArray(nb.cor.linear).multiplyScalar((GANHO_NEBLINA * nb.densidade * nb.espalhamento * nb.intensidade_luz * 100) / (4 * Math.PI)));
  volume.scatteringNode = () => espalhamento;
  caixaNeblina = new THREE.Mesh(new THREE.BoxGeometry(...nb.caixa.tamanho), volume);
  caixaNeblina.position.fromArray(nb.caixa.centro);
  caixaNeblina.receiveShadow = true;
  caixaNeblina.layers.set(CAMADA_VOLUME);
  caixaNeblina.name = 'neblina';
  cena.add(caixaNeblina);
  for (const l of luzesDeShow) if (l.isSpotLight) l.layers.enable(CAMADA_VOLUME);

  pos = new THREE.RenderPipeline(renderer);
  painelEfeitos = new PainelEfeitos({
    engine: `Three.js r${THREE.REVISION}`,
    estado: efeitos,
    opcoesAA: ['nenhum', 'msaa', 'msaa_fxaa', 'smaa', 'taa'],
    indisponivel: { sombras_contato: 'o Three não tem sombras de contato prontas' },
    aoMudar: (id, _valor, e) => {
      if (['luzes_area', 'luzes_show', 'sombras', 'neon', 'ibl'].includes(id)) aplicarLuzes(e);
      else if (id === 'escala') redimensionar();
      else montarPosPainel(e);
    },
  });
  // Depois do painel: ele corrige o estado lido do endereço (antisserrilhado que a engine não tem).
  aplicarLuzes(efeitos);
  montarPosPainel(efeitos);
}

function aplicarLuzes(e) {
  for (const l of luzesArea) l.visible = e.luzes_area;
  for (const l of luzesDeShow) l.visible = e.luzes_show;
  // A pontual do neon é uma luz de show do app: acende com o neon e com as luzes de show.
  if (luzNeon) luzNeon.visible = e.neon && e.luzes_show;
  for (const [m, cor] of materiaisNeon) m.emissive.copy(e.neon ? cor : new THREE.Color(0, 0, 0));
  renderer.shadowMap.enabled = e.sombras;
  cena.traverse((o) => {
    if (o.isMesh && o.material) o.material.needsUpdate = true;
  });
  cena.environmentIntensity = e.ibl ? ambienteIbl : 0;
}

/**
 * Monta o pós do estado. Ordem: passe da cena (com MSAA, ou com as saídas extras que o SSR, o TAA e o
 * desfoque pedem) → SSAO na luz indireta → SSR → feixes da neblina → TAA → desfoque de movimento →
 * profundidade de campo → bloom → ACES e sRGB → saturação, vinheta, aberração, FXAA ou SMAA, nitidez,
 * deband.
 */
function montarPosPainel(e) {
  const M = modulosPainel;
  for (const n of efeitosMontados) n.dispose?.();
  efeitosMontados = [];
  const guardar = (n) => (efeitosMontados.push(n), n);
  const b = cenaJson.pos.essencial.bloom;
  const usaVelocidade = e.aa === 'taa' || e.movimento;
  const amostras = e.aa === 'msaa' || e.aa === 'msaa_fxaa' ? 4 : 0;
  const passe = guardar(pass(cena, camera, { samples: amostras }));
  const saidas = { output };
  if (e.ssr) {
    // O SSR lê a normal de vista crua (amostra e normaliza): o alvo do passe já é de meia precisão.
    saidas.normal = normalView;
    saidas.metalrough = vec2(metalness, roughness);
  }
  if (usaVelocidade) saidas.velocity = velocity;
  if (Object.keys(saidas).length > 1) passe.setMRT(mrt(saidas));
  if (e.ssao) {
    const prePasse = guardar(pass(cena, camera));
    prePasse.setMRT(mrt({ output: normalView }));
    const oclusao = guardar(M.GTAONode.ao(prePasse.getTextureNode('depth'), prePasse.getTextureNode(), camera));
    oclusao.resolutionScale = 0.5;
    oclusao.radius.value = 0.25;
    passe.contextNode = builtinAOContext(oclusao.getTextureNode().sample(screenUV).r);
  }
  let hdr = passe.getTextureNode('output');
  if (e.ssr) {
    const mr = passe.getTextureNode('metalrough');
    const reflexo = guardar(M.SSRNode.ssr(hdr, passe.getTextureNode('depth'), passe.getTextureNode('normal'), { metalnessNode: mr.r, roughnessNode: mr.g, camera }));
    hdr = blendColor(hdr, reflexo);
  }
  caixaNeblina.visible = e.neblina;
  if (e.neblina) {
    caixaNeblina.material.depthNode = passe.getTextureNode('depth').sample(screenUV).r;
    caixaNeblina.material.needsUpdate = true;
    const camadas = new THREE.Layers();
    camadas.set(CAMADA_VOLUME);
    const passeVolume = guardar(pass(cena, camera, { depthBuffer: false }));
    passeVolume.setLayers(camadas);
    passeVolume.setResolutionScale(0.5);
    hdr = hdr.add(guardar(M.GaussianBlurNode.gaussianBlur(passeVolume.getTextureNode(), 1, 1)));
  }
  if (e.aa === 'taa') hdr = guardar(M.TRAANode.traa(hdr, passe.getTextureNode('depth'), passe.getTextureNode('velocity'), camera));
  if (e.movimento) hdr = M.MotionBlur.motionBlur(hdr, passe.getTextureNode('velocity'));
  if (e.dof) hdr = guardar(M.DepthOfFieldNode.dof(hdr, passe.getViewZNode(), focoDof, 1.5, 1));
  if (e.bloom) hdr = hdr.add(guardar(bloom(hdr, b.intensidade, 0.5, b.limiar)));
  pos.outputColorTransform = false;
  let ldr = renderOutput(hdr);
  if (e.saturacao) ldr = saturation(ldr, float(cenaJson.pos.efeitos.saturacao ?? 1.08));
  if (e.vinheta) {
    const vinheta = float(1).sub(screenUV.sub(0.5).length().mul(1.25).pow(2.5).mul(0.34)).clamp(0, 1);
    ldr = vec4(ldr.rgb.mul(vinheta), ldr.a);
  }
  if (e.aberracao) ldr = guardar(M.ChromaticAberrationNode.chromaticAberration(ldr, 1.0, vec2(0.5, 0.5)));
  if (e.aa === 'msaa_fxaa') ldr = guardar(M.FXAANode.fxaa(ldr));
  if (e.aa === 'smaa') ldr = guardar(M.SMAANode.smaa(ldr));
  if (e.nitidez) ldr = guardar(M.SharpenNode.sharpen(ldr, uniform(0.6)));
  if (e.deband) ldr = vec4(ldr.rgb.add(interleavedGradientNoise(screenCoordinate.xy).sub(0.5).div(255)), 1);
  pos.outputNode = vec4(ldr.rgb, 1);
  pos.needsUpdate = true;
}

/** Cores e parâmetros de um papel do tema (cena.json → tema.materiais), como aplicar_material da F3a. */
const fisicos = new Map();
function aplicarMaterial(m, def) {
  if (!m.isMeshStandardMaterial) return m;
  // Verniz e reflectância pedem o material físico do Three; o .glb só traz físico onde já há verniz.
  const precisaFisico = def.clearcoat !== undefined || def.reflectancia_bevy !== undefined;
  if (precisaFisico && !m.isMeshPhysicalMaterial) {
    if (!fisicos.has(m)) fisicos.set(m, paraFisico(m));
    m = fisicos.get(m);
  }
  if (def.cor_base?.linear) m.color.fromArray(def.cor_base.linear);
  if (def.rugosidade !== undefined) m.roughness = def.rugosidade;
  if (def.metalico !== undefined) m.metalness = def.metalico;
  if (def.clearcoat !== undefined) {
    m.clearcoat = def.clearcoat;
    if (def.clearcoat_rugosidade !== undefined) m.clearcoatRoughness = def.clearcoat_rugosidade;
  }
  // Reflectância do Bevy: F0 = 0,16 r²; o F0 padrão do Three é 0,04 (fator 1 em specularIntensity).
  if (def.reflectancia_bevy !== undefined) m.specularIntensity = 4 * def.reflectancia_bevy ** 2;
  if (def.emissivo_linear) {
    m.emissive.fromArray(def.emissivo_linear);
    m.emissiveIntensity = 1;
  }
  return m;
}

function paraFisico(m) {
  const f = new THREE.MeshPhysicalMaterial();
  for (const k of ['name', 'color', 'roughness', 'metalness', 'map', 'roughnessMap', 'metalnessMap', 'normalMap', 'normalScale', 'aoMap', 'aoMapIntensity', 'emissive', 'emissiveMap', 'emissiveIntensity', 'alphaMap', 'transparent', 'opacity', 'side', 'depthWrite', 'alphaTest', 'vertexColors', 'flatShading']) {
    const v = m[k];
    f[k] = v?.clone && !v.isTexture ? v.clone() : v;
  }
  return f;
}

/**
 * Mínimo: as mesmas regras do Babylon (web/comum/minimo.js). Sem verniz, sem emissivo, metálico 0;
 * LEDs e neon sem iluminação em cor_base × LED_MINIMO; metais com a cor fixa do grupo, numa cópia por
 * material e grupo.
 */
function materialMinimo(malha, papel) {
  const m = malha.material;
  if (!m.isMeshStandardMaterial) return m;
  const def = papel ? cenaJson.tema.materiais[papel] : null;
  if (!metalicoOriginal.has(m)) metalicoOriginal.set(m, m.metalness ?? 0);
  if (m.isMeshPhysicalMaterial) m.clearcoat = 0;
  m.metalness = 0;
  m.emissive.setRGB(0, 0, 0);
  m.emissiveMap = null;
  m.opacity = opacidadeMinimo(m.name, m.opacity);
  if (ehLed(def)) {
    const chave = `${m.name}·led`;
    if (!copiasMinimo.has(chave)) copiasMinimo.set(chave, new THREE.MeshBasicMaterial({ name: `${m.name}_minimo_led`, color: new THREE.Color().fromArray(def.cor_base.linear).multiplyScalar(LED_MINIMO), transparent: m.transparent, opacity: m.opacity, side: m.side }));
    return copiasMinimo.get(chave);
  }
  if (!coresMetal) return m;
  const grupo = grupoMinimo({ nomeMalha: malha.name, nomeMaterial: m.name, metalicoOriginal: metalicoOriginal.get(m) });
  if (!grupo) return m;
  const chave = `${m.name}·${grupo}`;
  if (!copiasMinimo.has(chave)) {
    const copia = m.clone();
    copia.name = `${m.name}_minimo_${grupo}`;
    if (grupo === 'aro') copia.color.copy(materiaisPorNome.get('estrutura')?.color ?? new THREE.Color().fromArray(srgbParaLinear(CORES_MINIMO.ferro_fosco)));
    else if (grupo === 'outro') copia.color.multiplyScalar(escalaMetalOutro(m.color.toArray()));
    else copia.color.fromArray(srgbParaLinear(CORES_MINIMO[grupo]));
    copiasMinimo.set(chave, copia);
  }
  return copiasMinimo.get(chave);
}

/**
 * Mínimo: o ACES e o sRGB no próprio shader de cada material, como no Babylon. Com tonemapping ou
 * espaço de cor de saída no renderizador, o WebGPURenderer desenha a cena num alvo intermediário de
 * meia precisão com MSAA na resolução nativa e copia para a tela num passe a mais: um custo fixo por
 * pixel que, no M35, segurava o mínimo em ~36 FPS com ou sem o estúdio. Aqui o renderizador fica sem
 * tonemapping e com saída linear (desenha direto no canvas, com o MSAA dele) e cada material termina
 * no renderOutput (ACES, exposição do renderizador e sRGB).
 */
function tonemappingNosMateriais() {
  renderer.toneMapping = THREE.NoToneMapping;
  renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
  const saida = renderOutput(output, THREE.ACESFilmicToneMapping, THREE.SRGBColorSpace);
  const convertidos = new Map();
  cena.traverse((o) => {
    if (!o.isMesh) return;
    const m = o.material;
    if (!convertidos.has(m)) {
      const n = m.isNodeMaterial ? m : renderer.library.fromMaterial(m);
      n.outputNode = saida;
      convertidos.set(m, n);
    }
    o.material = convertidos.get(m);
  });
  // As cópias do mínimo expostas no console passam a ser as convertidas, as que estão na cena.
  for (const [chave, m] of copiasMinimo) if (convertidos.has(m)) copiasMinimo.set(chave, convertidos.get(m));
  // O fundo vai cru para o canvas linear: em sRGB, como o clearColor do Babylon.
  cena.background = new THREE.Color(0.015, 0.022, 0.042);
}

function definirCamera(i) {
  if (!camera?.isPerspectiveCamera) return;
  const cam = cenaJson.cameras[i];
  camera.position.fromArray(cam.posicao);
  camera.lookAt(new THREE.Vector3().fromArray(cam.alvo));
  camera.fov = cam.fov_vertical_graus;
  camera.updateProjectionMatrix();
  cameraAtual = i;
  // Profundidade de campo do painel: foco no alvo da câmera.
  focoDof.value = camera.position.distanceTo(new THREE.Vector3().fromArray(cam.alvo));
}

function aplicarQuadro(q) {
  if (!q || q.length < QUADRO_BOLAS + BOLAS * 7) return;
  const poses = poseDasPecas(cenaJson, q, originais);
  for (const [nome, pose] of Object.entries(poses)) {
    const no = pecas[nome];
    no.position.fromArray(pose.posicao);
    no.quaternion.fromArray(pose.rotacao);
    no.scale.fromArray(pose.escala);
  }
  for (let k = 0; k < bolas.length; k++) {
    const i = QUADRO_BOLAS + k * 7;
    bolas[k].position.set(q[i], q[i + 1], q[i + 2]);
    bolas[k].quaternion.set(q[i + 3], q[i + 4], q[i + 5], q[i + 6]).normalize();
  }
}

const desenhar = () => (pos ? pos.render() : renderer.render(cena, camera));

// Pronto: os shaders compilados e o primeiro quadro da física aplicado; o aviso sai dois quadros
// depois, como na F3a e na F3b.
let quadroInicial = null;
rep?.aoPrimeiroQuadro((q) => {
  quadroInicial = q;
});
const esperarFisica = () => new Promise((ok) => {
  const ver = () => (oraculo || quadroInicial ? ok() : setTimeout(ver, 10));
  ver();
});
let depois = -1;
Promise.all([renderer.compileAsync(cena, camera), esperarFisica()]).then(() => {
  if (quadroInicial) aplicarQuadro(quadroInicial);
  depois = 0;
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

// Um laço só: medida, quadro da física e desenho no mesmo callback do rAF do Three.
renderer.setAnimationLoop(() => {
  const agora = performance.now();
  medidas.quadro(agora);
  if (pronto) painelEfeitos?.quadro(agora);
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
  if (depois < 0) return;
  desenhar();
  if (!pronto && ++depois >= 2) {
    medidas.marcar('primeiro_quadro');
    pronto = true;
  }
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
    extra: { info_candidato: { caminho, motivo_do_caminho: escolha.motivo, adaptador_ms: escolha.adaptadorMs, three: THREE.REVISION, completo, minimo, brilho: minimo ? brilho : null, cores_metal: minimo ? coresMetal : null, luzes_de_show: luzesDeShow.length } },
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
window.e2_three = { renderer, cena, medidas, caminho, escolha, THREE, copiasMinimo };
