// Laboratório do E2 (TASK-SPIKE-004): página de medida da física no navegador, sem engine.
//
// O Worker calcula o sorteio o mais rápido que o aparelho consegue e manda blocos de 0,25 s
// simulados. A página guarda os quadros e os exibe em tempo real a partir de 1 s de folga, como faria
// uma engine. Mede: r por bloco e por fase, o pior segundo, quadros que faltaram na exibição, o tempo
// do quadro da thread principal e o digest final (semente 1 = caso 0 da referência do núcleo).

'use strict';

const SEMENTE = 1;
const DIGEST_CASO_0 = '34fd7be2d5a90bd0';
const CASOS_AUTOTESTE = [1, 8]; // semente 2 sem clima e La Paz com clima
const QUADROS_POR_S = 60;
const FOLGA_INICIAL_S = 1.0;
const ROTULOS_FASE = [
  'Carga', 'Soltando bolas', 'Mistura', 'Esperando alinhar', 'Desacelerando',
  'Capturando', 'Voltando à rotação', 'Finalizando', 'Concluído',
];

const $ = (id) => document.getElementById(id);
const medida = {
  tarefa: 'TASK-SPIKE-004',
  pagina: 'medir.html',
  criada_em: new Date().toISOString(),
  aparelho: null,
  wasm_bytes: null,
  rodadas: [],
  autoteste: [],
};

// ------------------------------------------------------------------ aparelho

async function lerAparelho() {
  const nav = navigator;
  let wasmBytes = null;
  try {
    wasmBytes = (await (await fetch('fisica_web.wasm', { cache: 'no-store' })).arrayBuffer()).byteLength;
  } catch { /* sem rede: fica nulo */ }
  medida.wasm_bytes = wasmBytes;
  medida.aparelho = {
    userAgent: nav.userAgent,
    plataforma: nav.userAgentData?.platform ?? nav.platform ?? null,
    movel: nav.userAgentData?.mobile ?? /Android|iPhone|iPad/i.test(nav.userAgent),
    nucleos: nav.hardwareConcurrency ?? null,
    memoria_gb: nav.deviceMemory ?? null,
    tela: `${screen.width}×${screen.height} @${devicePixelRatio}`,
    isolamento_cross_origin: self.crossOriginIsolated ?? false,
  };
  const a = medida.aparelho;
  tabela($('tabAparelho'), null, [
    ['Navegador', a.userAgent],
    ['Plataforma', `${a.plataforma}${a.movel ? ' (móvel)' : ''}`],
    ['Núcleos lógicos', a.nucleos ?? '—'],
    ['Memória (GB, aprox.)', a.memoria_gb ?? '—'],
    ['Tela', a.tela],
    ['fisica_web.wasm', wasmBytes ? `${(wasmBytes / 1024).toFixed(1)} KiB (sem compressão)` : '—'],
    ['Timer de alta resolução', a.isolamento_cross_origin ? 'sim (isolado)' : 'não (resolução reduzida)'],
  ]);
}

// ------------------------------------------------------------------ sorteio

let rodada = null;
let aoFimDaRodada = null; // usado pelo modo ?auto
let aoFimDoAutoteste = null;
// Sem interface o navegador pode não ter compositor, e o requestAnimationFrame não dispara. No modo
// ?auto a exibição avança por temporizador; o tempo do quadro de tela não vale ali.
const MODO_AUTO = new URLSearchParams(location.search).has('auto');
const agendarQuadro = MODO_AUTO
  ? (f) => setTimeout(() => f(performance.now()), 1000 / 60)
  : (f) => requestAnimationFrame(f);

function rodarSorteio() {
  const worker = new Worker('fisica.worker.js');
  rodada = {
    numero: medida.rodadas.length + 1,
    inicio: performance.now(),
    quadroLen: 0,
    bolas: 0,
    quadros: [],          // Float64Array por quadro, em ordem
    blocos: [],           // { custoMs, tempoS, estado }
    tempoFinal: null,
    exibicaoInicio: null, // performance.now() em que a exibição começou
    faltas: 0,            // quadros de tela em que o quadro simulado ainda não tinha chegado
    deltas: [],           // intervalo entre requestAnimationFrame (ms)
    ultimoRaf: null,
    terminouCalculo: false,
    terminouExibicao: false,
    vezesOculta: document.visibilityState === 'hidden' ? 1 : 0,
    resultado: null,
    limites: { xmin: Infinity, xmax: -Infinity, ymin: Infinity, ymax: -Infinity },
    worker,
  };
  setEstado(`rodada ${rodada.numero}: calculando…`);
  $('btSorteio').disabled = true;
  worker.onmessage = (e) => receber(rodada, e.data);
  worker.postMessage({ tipo: 'sorteio', semente: SEMENTE });
  agendarQuadro(quadroDeTela);
}

function receber(r, m) {
  if (m.tipo === 'pronto') {
    r.quadroLen = m.quadroLen;
    r.bolas = m.bolas;
  } else if (m.tipo === 'bloco') {
    for (let k = 0; k < m.nQuadros; k++) {
      r.quadros.push(m.quadros.subarray(k * r.quadroLen, (k + 1) * r.quadroLen));
    }
    r.blocos.push({ custoMs: m.custoMs, tempoS: m.tempoS, estado: m.estado });
  } else if (m.tipo === 'fim') {
    r.terminouCalculo = true;
    r.tempoFinal = m.tempoS;
    r.resultado = m;
    r.worker.terminate();
  } else if (m.tipo === 'erro') {
    setEstado(`erro no Worker: ${m.mensagem}`);
  }
}

function quadroDeTela(agora) {
  const r = rodada;
  if (!r) return;
  if (r.ultimoRaf !== null) r.deltas.push(agora - r.ultimoRaf);
  r.ultimoRaf = agora;

  const calculadoS = r.quadros.length / QUADROS_POR_S;
  if (r.exibicaoInicio === null && (calculadoS >= FOLGA_INICIAL_S || r.terminouCalculo)) {
    r.exibicaoInicio = agora;
  }
  let exibidoS = 0;
  if (r.exibicaoInicio !== null) {
    exibidoS = (agora - r.exibicaoInicio) / 1000;
    let indice = Math.floor(exibidoS * QUADROS_POR_S);
    if (indice >= r.quadros.length) {
      if (r.terminouCalculo) {
        r.terminouExibicao = true;
      } else {
        r.faltas++;
      }
      indice = r.quadros.length - 1;
    }
    if (indice >= 0) desenhar(r, r.quadros[indice]);
  }
  atualizarAoVivo(r, calculadoS, exibidoS);

  if (r.terminouCalculo && r.terminouExibicao) {
    fecharRodada(r);
  } else {
    agendarQuadro(quadroDeTela);
  }
}

function desenhar(r, q) {
  const tela = $('tela');
  const ctx = tela.getContext('2d');
  const L = r.limites;
  for (let b = 0; b < r.bolas; b++) {
    const o = 14 + b * 7;
    L.xmin = Math.min(L.xmin, q[o]); L.xmax = Math.max(L.xmax, q[o]);
    L.ymin = Math.min(L.ymin, q[o + 1]); L.ymax = Math.max(L.ymax, q[o + 1]);
  }
  const lado = Math.max(L.xmax - L.xmin, L.ymax - L.ymin, 0.2) * 1.1;
  const cx = (L.xmin + L.xmax) / 2;
  const cy = (L.ymin + L.ymax) / 2;
  const escala = tela.width / lado;
  const raio = Math.max(2, 0.0255 * escala);
  ctx.clearRect(0, 0, tela.width, tela.height);
  const sorteadas = new Set(Array.from(q.subarray(8, 8 + q[7])));
  for (let b = 0; b < r.bolas; b++) {
    const o = 14 + b * 7;
    const x = tela.width / 2 + (q[o] - cx) * escala;
    const y = tela.height / 2 - (q[o + 1] - cy) * escala;
    ctx.beginPath();
    ctx.arc(x, y, raio, 0, Math.PI * 2);
    ctx.fillStyle = sorteadas.has(b + 1) ? '#e74c3c' : '#d0d4d8';
    ctx.fill();
  }
}

function atualizarAoVivo(r, calculadoS, exibidoS) {
  const ultimo = r.blocos[r.blocos.length - 1];
  const custo = r.blocos.reduce((s, b) => s + b.custoMs, 0) / 1000;
  const q = r.quadros[Math.min(r.quadros.length - 1, Math.max(0, Math.floor(exibidoS * QUADROS_POR_S)))];
  tabela($('tabAoVivo'), null, [
    ['Fase (cálculo)', ultimo ? ROTULOS_FASE[ultimo.estado] ?? ultimo.estado : '—'],
    ['Calculado / exibido', `${calculadoS.toFixed(1)} s / ${exibidoS.toFixed(1)} s`],
    ['Folga do cálculo', `${(calculadoS - exibidoS).toFixed(1)} s`],
    ['r acumulado', calculadoS > 0 ? (custo / calculadoS).toFixed(3) : '—'],
    ['Quadros que faltaram', r.faltas],
    ['Sorteadas (exibição)', q ? Array.from(q.subarray(8, 8 + q[7])).join(' ') || '—' : '—'],
  ]);
}

function estatisticas(valores) {
  const v = [...valores].sort((a, b) => a - b);
  const p = (x) => v.length ? v[Math.min(v.length - 1, Math.floor(x * v.length))] : null;
  return { n: v.length, p50: p(0.5), p95: p(0.95), p99: p(0.99), max: v.length ? v[v.length - 1] : null };
}

function fecharRodada(r) {
  rodada = null;
  const blocoS = 240 / 960;
  const custoTotalS = r.resultado.custoTotalMs / 1000;
  // Pior segundo: 4 blocos seguidos de 0,25 s.
  let piorSegundo = 0;
  for (let k = 0; k + 4 <= r.blocos.length; k++) {
    const c = r.blocos.slice(k, k + 4).reduce((s, b) => s + b.custoMs, 0) / 1000;
    piorSegundo = Math.max(piorSegundo, c / (4 * blocoS));
  }
  const fases = {};
  for (const b of r.blocos) {
    const f = (fases[b.estado] ??= { blocos: 0, custoMs: 0, piorBlocoR: 0 });
    f.blocos++;
    f.custoMs += b.custoMs;
    f.piorBlocoR = Math.max(f.piorBlocoR, b.custoMs / 1000 / blocoS);
  }
  const porFase = Object.entries(fases).map(([estado, f]) => ({
    estado: Number(estado),
    fase: ROTULOS_FASE[estado] ?? estado,
    simulado_s: f.blocos * blocoS,
    r_medio: f.custoMs / 1000 / (f.blocos * blocoS),
    r_pior_bloco: f.piorBlocoR,
  }));
  const deltas = estatisticas(r.deltas);
  const resultado = {
    rodada: r.numero,
    semente: SEMENTE,
    tempo_simulado_s: r.tempoFinal,
    custo_s: custoTotalS,
    r: custoTotalS / r.tempoFinal,
    r_pior_segundo: piorSegundo,
    r_pior_bloco: Math.max(...r.blocos.map((b) => b.custoMs / 1000 / blocoS)),
    por_fase: porFase,
    numeros: r.resultado.numeros,
    digest: r.resultado.digest,
    digest_igual_ao_caso_0: r.resultado.digest === DIGEST_CASO_0,
    quadros_faltaram: r.faltas,
    folga_inicial_s: FOLGA_INICIAL_S,
    quadro_de_tela_ms: deltas,
    quadros_de_tela_acima_de_25ms: r.deltas.filter((d) => d > 25).length,
    // Com a aba oculta ou o navegador em segundo plano, o requestAnimationFrame é freado e o tempo
    // do quadro de tela não vale como medida (a física no Worker não é afetada).
    tela_valida: !MODO_AUTO && r.vezesOculta === 0 && deltas.p50 !== null && deltas.p50 < 25,
    vezes_oculta: r.vezesOculta,
  };
  medida.rodadas.push(resultado);
  mostrarRodadas();
  mostrarFases(porFase);
  atualizarJson();
  setEstado(`rodada ${r.numero} concluída: r = ${resultado.r.toFixed(3)}, digest ${resultado.digest_igual_ao_caso_0 ? 'igual' : 'DIFERENTE'} da referência`);
  $('btSorteio').disabled = false;
  if (aoFimDaRodada) aoFimDaRodada();
}

function mostrarFases(porFase) {
  tabela($('tabFases'), ['Fase', 'Simulado (s)', 'r médio', 'r pior bloco'], porFase.map((f) => [
    f.fase, f.simulado_s.toFixed(2), f.r_medio.toFixed(3), f.r_pior_bloco.toFixed(3),
  ]), [false, true, true, true]);
}

function mostrarRodadas() {
  tabela($('tabRodadas'), ['#', 'r', 'pior 1 s', 'faltas', 'tela p99 (ms)', 'números', 'digest'], medida.rodadas.map((r) => [
    r.rodada, r.r.toFixed(3), r.r_pior_segundo.toFixed(3), r.quadros_faltaram,
    r.tela_valida ? r.quadro_de_tela_ms.p99?.toFixed(1) ?? '—' : 'inválido (aba freada)', r.numeros.join(' '),
    `<span class="${r.digest_igual_ao_caso_0 ? 'ok' : 'ruim'}">${r.digest_igual_ao_caso_0 ? 'igual' : 'diverge'}</span>`,
  ]), [false, true, true, true, true, false, false]);
}

// ------------------------------------------------------------------ autoteste

function rodarAutoteste() {
  $('btAutoteste').disabled = true;
  setEstado(`autoteste: ${CASOS_AUTOTESTE.length} casos em paralelo (cerca de 30 s cada no desktop)…`);
  let restantes = CASOS_AUTOTESTE.length;
  for (const indice of CASOS_AUTOTESTE) {
    const w = new Worker('fisica.worker.js');
    w.onmessage = (e) => {
      if (e.data.tipo === 'erro') { setEstado(`erro no autoteste: ${e.data.mensagem}`); return; }
      w.terminate();
      medida.autoteste.push({ ...e.data, igual: e.data.esperado === e.data.calculado });
      mostrarAutoteste();
      atualizarJson();
      if (--restantes === 0) {
        $('btAutoteste').disabled = false;
        const todos = medida.autoteste.every((a) => a.igual);
        setEstado(`autoteste concluído: ${todos ? 'todos iguais à referência' : 'HÁ DIVERGÊNCIA'}`);
        if (aoFimDoAutoteste) aoFimDoAutoteste();
      }
    };
    w.postMessage({ tipo: 'autoteste', indice });
  }
}

function mostrarAutoteste() {
  tabela($('tabAutoteste'), ['Caso', 'Semente', 'Esperado', 'Calculado', 'Tempo (s)', ''], medida.autoteste.map((a) => [
    a.indice, a.semente, a.esperado, a.calculado, (a.custoMs / 1000).toFixed(1),
    `<span class="${a.igual ? 'ok' : 'ruim'}">${a.igual ? 'igual' : 'diverge'}</span>`,
  ]), [true, true, false, false, true, false]);
}

// ------------------------------------------------------------------ saída

function atualizarJson() {
  medida.atualizada_em = new Date().toISOString();
  $('json').textContent = JSON.stringify(medida, null, 1);
  $('btEnviar').disabled = false;
  $('btBaixar').disabled = false;
}

async function enviar() {
  try {
    const resposta = await fetch('medida', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(medida),
    });
    setEstado(resposta.ok ? `medida gravada no servidor: ${await resposta.text()}` : `servidor recusou: ${resposta.status}`);
  } catch (erro) {
    setEstado(`falha ao enviar: ${erro}`);
  }
}

function baixar() {
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([JSON.stringify(medida, null, 1)], { type: 'application/json' }));
  a.download = `medida-f1-${Date.now()}.json`;
  a.click();
}

// ------------------------------------------------------------------ utilidades

function setEstado(texto) { $('estado').textContent = texto; }

function tabela(el, cabecalho, linhas, numericas = []) {
  const th = cabecalho ? `<tr>${cabecalho.map((c, i) => `<th class="${numericas[i] ? 'num' : ''}">${c}</th>`).join('')}</tr>` : '';
  el.innerHTML = th + linhas.map((l) => `<tr>${l.map((c, i) => `<td class="${numericas[i] ? 'num' : ''}">${c}</td>`).join('')}</tr>`).join('');
}

document.addEventListener('visibilitychange', () => {
  if (rodada && document.visibilityState === 'hidden') rodada.vezesOculta++;
});

$('btSorteio').onclick = rodarSorteio;
$('btAutoteste').onclick = rodarAutoteste;
$('btEnviar').onclick = enviar;
$('btBaixar').onclick = baixar;
// Modo ?auto: autoteste, 3 rodadas e envio, sem clique (navegador sem interface ou celular).
// A física e o autoteste valem; o tempo do quadro de tela só vale com a aba em primeiro plano.
async function modoAuto() {
  await lerAparelho();
  medida.modo = 'auto';
  await new Promise((ok) => { aoFimDoAutoteste = ok; rodarAutoteste(); });
  for (let k = 0; k < 3; k++) {
    await new Promise((ok) => { aoFimDaRodada = ok; rodarSorteio(); });
  }
  await enviar();
  document.title = 'E2 F1 · medida enviada';
}

if (MODO_AUTO) modoAuto();
else lerAparelho();
