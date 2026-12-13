// Laboratório do E2 · F3a (TASK-SPIKE-006): página do candidato Bevy web.
//
// Parâmetros da URL:
//   ?webgl2        força o recuo (sem isso: WebGPU quando o navegador tiver)
//   ?auto          mede o roteiro: o sorteio da semente 1 inteiro, trocando de câmera a cada 10 s
//                  simulados, e grava em saida/medidas/
//   ?rodadas=3     com ?auto, recarrega a página e mede de novo até a 3ª rodada
//   ?camera=0..2   câmera inicial fora do roteiro
//   ?show          luzes de show e neblina volumétrica (só no Bevy; fora das medidas)
//   ?oraculo       as bolas 00 e 1 a 100 de frente, para comparar com cena/bola/oraculo_folha.png
//   ?sem_estudio   diagnóstico do celular: só o globo, a mesa e as luzes (sem o estudio.glb)
//   ?escala=0.5    diagnóstico do celular: fração da resolução nativa em cada eixo (0.5 = um quarto dos
//                  pixels). Feito na página: o winit dimensiona o canvas pelo elemento pai, então o pai
//                  encolhe e o canvas é ampliado por CSS
//   ?minimo        o padrão do celular (F4, TASK-SPIKE-009), igual ao do Babylon e do Three: as regras e os
//                  números de web/comum/minimo.js, nos dois caminhos
//   ?brilho=1.5    com ?minimo: multiplica a luz base (padrão em BRILHO_MINIMO)
//   ?cores_metal=0 com ?minimo, diagnóstico: sem as cores fixas dos metais e sem o preenchimento extra

import { Reprodutor } from '../comum/reprodutor.js';
import { Medidas } from '../comum/medidas.js';
import { BRILHO_MINIMO, LED_MINIMO, CORES_MINIMO, LIMITE_METAL_MINIMO, OPACIDADE_ACRILICO_MINIMO, ganhoAmbienteMinimo } from '../comum/minimo.js';

const CAMERAS = ['plano_aberto', 'close_catraca', 'frontal'];
const TROCA_CAMERA_S = 10;

const p = new URLSearchParams(location.search);
const auto = p.has('auto');
const rodada = Number(p.get('rodada') ?? 1);
const rodadas = Number(p.get('rodadas') ?? 1);
const oraculo = p.has('oraculo');
const show = p.has('show');
const semEstudio = p.has('sem_estudio');
const minimo = p.has('minimo') && !oraculo;
const brilho = Number(p.get('brilho')) > 0 ? Number(p.get('brilho')) : BRILHO_MINIMO;
const coresMetal = !(minimo && p.get('cores_metal') === '0');
// Os números do mínimo vão ao Bevy: o Rust (bevy/src/minimo.rs) só tem a lógica dos grupos.
const numerosMinimo = {
  brilho,
  ganho_ambiente: ganhoAmbienteMinimo(brilho, coresMetal),
  led: LED_MINIMO,
  ferro_fosco: CORES_MINIMO.ferro_fosco,
  aluminio: CORES_MINIMO.aluminio,
  parafuso: CORES_MINIMO.parafuso,
  limite_metal: LIMITE_METAL_MINIMO,
  opacidade_acrilico: OPACIDADE_ACRILICO_MINIMO,
  cores_metal: coresMetal,
};
const escalaPedida = Number(p.get('escala'));
const escala = escalaPedida > 0 && escalaPedida < 1 ? escalaPedida : null;
if (escala) {
  Object.assign(document.getElementById('palco').style, {
    right: 'auto', bottom: 'auto', width: `${100 * escala}vw`, height: `${100 * escala}vh`,
    transform: `scale(${1 / escala})`, transformOrigin: '0 0',
  });
}
// Rótulo da variante de diagnóstico: vai na medida e no nome do arquivo.
const variante = [minimo && 'minimo', semEstudio && 'sem-estudio', escala && `escala-${escala}`, minimo && p.has('brilho') && `brilho-${brilho}`, !coresMetal && 'sem-cores-metal'].filter(Boolean).join('-');
const $ = (id) => document.getElementById(id);

async function escolherCaminho() {
  if (p.has('webgl2')) return 'webgl2';
  if (navigator.gpu) {
    try {
      if (await navigator.gpu.requestAdapter()) return 'webgpu';
    } catch {
      // sem adaptador: recuo
    }
  }
  return 'webgl2';
}

const caminho = await escolherCaminho();
$('caminho').textContent = caminho + (show ? ' · show' : '') + (oraculo ? ' · oráculo' : '') + (variante ? ` · ${variante}` : '');
// Rótulo fixo para as capturas de comparação (fica visível com o painel escondido).
$('rotulo').textContent = `Bevy 0.20 · ${caminho === 'webgpu' ? 'WebGPU' : 'WebGL2'} · ${minimo ? 'mínimo' : show ? 'show' : 'enxuto'}${semEstudio ? ' · sem estúdio' : ''}${escala ? ` · escala ${escala}` : ''}${minimo && p.has('brilho') ? ` · brilho ${brilho}` : ''}${coresMetal ? '' : ' · sem cores de metal'}`;
if (oraculo) $('rotulo').hidden = true;
$('rodada').textContent = `${rodada}/${auto ? rodadas : '-'}`;
if (oraculo) {
  $('palco').classList.add('oraculo');
  $('painel').classList.add('escondido');
}
const medidas = new Medidas({ tarefa: minimo ? 'TASK-SPIKE-009' : 'TASK-SPIKE-006', candidato: 'bevy', caminho, rodada, variante });
medidas.marcar('caminho_escolhido');

// A física começa junto com o download da engine, igual nos três candidatos.
const rep = oraculo ? null : new Reprodutor({ urlWorker: '../fisica.worker.js' });

let pronto = false;
let infoPronto = null;
window.e2_pronto = (info) => {
  medidas.marcar('primeiro_quadro');
  infoPronto = JSON.parse(info);
  pronto = true;
};

const texto = (url) => fetch(url).then((r) => r.text());
const [mod, cenaJson, bolaJson, hdr] = await Promise.all([
  import(`./pkg-${caminho}/candidato_bevy.js`),
  texto('../cena/cena.json'),
  texto('../cena/bola/bola.json'),
  fetch('../cena/estudio_tv_ibl.hdr').then((r) => r.arrayBuffer()),
]);
medidas.marcar('js_carregado');
const wasm = await mod.default();
window.e2_bevy = mod; // diagnóstico pelo console: e2_bevy.diagnostico()
medidas.marcar('wasm_instanciado');

let cameraAtual = Number(p.get('camera') ?? 0);
mod.definir_camera(cameraAtual);
rep?.aoPrimeiroQuadro((q) => mod.definir_quadro(q));
try {
  mod.iniciar(cenaJson, bolaJson, new Uint8Array(hdr), JSON.stringify({ show: show && !minimo, oraculo, sem_estudio: semEstudio, minimo, numeros_minimo: numerosMinimo }));
} catch (erro) {
  // O winit no navegador pode usar uma exceção para sair do iniciar sem bloquear.
  if (!String(erro).includes('Using exceptions for control flow')) throw erro;
}
medidas.marcar('iniciar_retornou');

for (const [i] of CAMERAS.entries()) {
  $(`cam${i}`).onclick = () => {
    cameraAtual = i;
    mod.definir_camera(i);
  };
}
$('btEsconder').onclick = () => $('painel').classList.add('escondido');
addEventListener('keydown', (e) => {
  if (e.key === 'h' || e.key === 'H') $('painel').classList.toggle('escondido');
  if (['1', '2', '3'].includes(e.key) && !auto) {
    cameraAtual = Number(e.key) - 1;
    mod.definir_camera(cameraAtual);
  }
});
$('btRoteiro').onclick = () => {
  const q = new URLSearchParams(location.search);
  q.set('auto', '');
  q.set('rodadas', '3');
  q.set('rodada', '1');
  q.delete('show');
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
    const agora = performance.now();
    rep.comecar(agora);
    tocando = true;
    $('btRoteiro').disabled = auto;
    if (auto) {
      medindo = true;
      cameraAtual = 0;
      mod.definir_camera(0);
      medidas.definirCamera(CAMERAS[0]);
      medidas.iniciarRoteiro();
    }
  });
}

function laco(agora) {
  medidas.quadro(agora);
  if (tocando && !terminado) {
    mod.definir_quadro(rep.quadroEm(agora));
    if (medindo) {
      // O rAF entrega o início do quadro, que pode ser anterior ao instante em que o relógio começou.
      const t = Math.max(0, rep.tempoEm(agora) - rep.tempoInicialS());
      const cam = Math.floor(t / TROCA_CAMERA_S) % CAMERAS.length;
      if (cam !== cameraAtual) {
        cameraAtual = cam;
        mod.definir_camera(cam);
        medidas.definirCamera(CAMERAS[cam]);
      }
    }
    if (rep.terminou(agora)) {
      terminado = true;
      if (medindo) terminarRoteiro();
    }
  }
  if (agora - ultimoPainel > 500) {
    ultimoPainel = agora;
    atualizarPainel(agora);
  }
  requestAnimationFrame(laco);
}
requestAnimationFrame(laco);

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
    wasmBytes: wasm.memory.buffer.byteLength,
    reprodutor: rep,
    canvas: $('tela'),
    extra: { info_candidato: { ...infoPronto, minimo, brilho: minimo ? brilho : null, cores_metal: minimo ? coresMetal : null } },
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
