// Benchmark de engines (E11 · TASK-SPIKE-018): medição de 70 s por câmera e envio no esquema v1
// (benchmark/esquema/registro.schema.json) para POST /medida no servir.mjs.

const LIMIAR_16 = 1000 / 60;
const LIMIAR_33 = 1000 / 30;

const arred = (v, mult) => Math.round(v * mult) / mult;

function mediaPico(arr, mult) {
  if (!arr.length) return null;
  let soma = 0;
  let pico = 0;
  for (const x of arr) {
    soma += x;
    if (x > pico) pico = x;
  }
  return { medio: arred(soma / arr.length, mult), pico: arred(pico, mult) };
}

function fpsBaixo(ordenados, fracao) {
  const n = Math.max(1, Math.ceil(ordenados.length * fracao));
  let soma = 0;
  for (let i = 0; i < n; i++) soma += ordenados[ordenados.length - 1 - i];
  return arred(1000 / Math.max(0.001, soma / n), 10);
}

function minimo5s(v) {
  let soma = 0;
  for (const x of v) soma += x;
  if (soma < 5000) return arred(v.length / Math.max(0.001, soma / 1000), 10);
  let minimo = Infinity;
  let ini = 0;
  let janela = 0;
  for (let fim = 0; fim < v.length; fim++) {
    janela += v[fim];
    while (janela - v[ini] >= 5000) {
      janela -= v[ini];
      ini += 1;
    }
    if (janela >= 5000) {
      minimo = Math.min(minimo, (fim - ini + 1) / (janela / 1000));
    }
  }
  return arred(minimo, 10);
}

function estatisticas(v) {
  if (!v.length) {
    return {
      quadros: 0, segundos: 0, fps_medio: 0, mediana_ms: 0,
      fps_1pct_baixo: 0, fps_01pct_baixo: 0, pior_quadro_ms: 0,
      fps_minimo_5s: 0, engasgos_16ms: 0, engasgos_33ms: 0,
    };
  }
  let soma = 0;
  let e16 = 0;
  let e33 = 0;
  for (const x of v) {
    soma += x;
    if (x > LIMIAR_16) e16 += 1;
    if (x > LIMIAR_33) e33 += 1;
  }
  const ord = [...v].sort((a, b) => a - b);
  return {
    quadros: v.length,
    segundos: arred(soma / 1000, 100),
    fps_medio: arred(v.length / Math.max(0.001, soma / 1000), 10),
    mediana_ms: arred(ord[Math.floor(ord.length / 2)], 100),
    fps_1pct_baixo: fpsBaixo(ord, 0.01),
    fps_01pct_baixo: fpsBaixo(ord, 0.001),
    pior_quadro_ms: arred(ord[ord.length - 1], 100),
    fps_minimo_5s: minimo5s(v),
    engasgos_16ms: e16,
    engasgos_33ms: e33,
  };
}

function pacoteBytesNavegador() {
  let total = 0;
  const nav = performance.getEntriesByType('navigation')[0];
  if (nav) total += nav.transferSize || nav.encodedBodySize || 0;
  for (const r of performance.getEntriesByType('resource')) {
    total += r.encodedBodySize || r.transferSize || 0;
  }
  return total > 0 ? Math.round(total) : null;
}

export class Medida {
  constructor() {
    this.preparada = false;
    this.rodando = false;
    this.tarefa = 'TASK-SPIKE-018';
    this.roteiroS = 70;
    this.inicioIso = '';
    this.resultado = '';
    this.progresso = 0;
    this._ultimoMs = 0;
    this._ultimoT = -1;
    this._intervalos = [];
    this._porCamera = {};
    this._ffiUs = [];
    this._passosQuadro = [];
    this._drawCalls = [];
    this._triangulos = [];
    this._frameStats = { drawCalls: 0, triangulos: 0 };
  }

  descartar() {
    this.preparada = false;
    this.rodando = false;
    this._intervalos = [];
    this._porCamera = {};
    this._ffiUs = [];
    this._passosQuadro = [];
    this._drawCalls = [];
    this._triangulos = [];
    this.progresso = 0;
  }

  preparar(ctx) {
    this.descartar();
    this.preparada = true;
    this.roteiroS = Number(ctx.painelJson?.medida?.roteiro_s ?? 70);
    this.resultado = 'medida: esperando o primeiro bloco da física…';
  }

  comecar(ctx) {
    this.preparada = false;
    this.rodando = true;
    this.inicioIso = new Date().toISOString().replace(/\.\d+Z$/, 'Z');
    this._ultimoMs = 0;
    this._ultimoT = -1;
    ctx.definirCamera(0);
  }

  registrarPonteUs(us) {
    if (this.rodando) this._ffiUs.push(us);
  }

  registrarRenderQuadro(drawCalls, triangulos) {
    this._frameStats.drawCalls = drawCalls;
    this._frameStats.triangulos = triangulos;
    if (this.rodando) {
      this._drawCalls.push(drawCalls);
      this._triangulos.push(triangulos);
    }
  }

  quadro(ctx, tSim, agoraMs) {
    if (this._ultimoMs > 0) {
      const ms = agoraMs - this._ultimoMs;
      this._intervalos.push(ms);
      const nome = ctx.nomeCameraAtual();
      (this._porCamera[nome] ??= []).push(ms);
      this._passosQuadro.push((tSim - this._ultimoT) * ctx.passoHz * ctx.subpassos);
    }
    this._ultimoMs = agoraMs;
    this._ultimoT = tSim;
    this.progresso = tSim / this.roteiroS;
    if (tSim >= this.roteiroS) {
      this.rodando = false;
      this._terminar(ctx);
    }
  }

  async _terminar(ctx) {
    const porCamera = {};
    for (const [nome, ds] of Object.entries(this._porCamera)) {
      porCamera[nome] = estatisticas(ds);
    }
    const m0 = ctx.fisica.metricasSlot(0);
    let custoParedeS = 0;
    let custoCpuTotalS = 0;
    let esperasTotal = 0;
    for (let k = 0; k < ctx.nGlobos; k++) {
      const mk = ctx.fisica.metricasSlot(k);
      custoParedeS = Math.max(custoParedeS, mk.custo_s);
      custoCpuTotalS += mk.custo_s;
      esperasTotal += mk.esperas;
    }

    const ausentes = {
      'aparelho.modelo': 'o navegador não expõe o modelo físico do aparelho',
      'aparelho.cpu': 'o navegador não expõe o modelo da CPU',
      'aparelho.atualizacao_hz': 'o navegador não expõe a taxa de atualização do monitor',
      'fisica.ms_por_passo.pico': 'a física roda em Web Workers em blocos de 15 quadros e soma só o custo total do bloco',
      'render.cpu_ms': 'o navegador não isola o tempo de CPU só do passe de desenho',
      'render.gpu_ms': 'o navegador não expõe o tempo de GPU em WebGPU/WebGL2 por quadro',
      'memoria.pico_processo_mb': 'o navegador não expõe VmHWM de processo do sistema',
      'memoria.video_mb': 'o navegador não expõe uso exato de VRAM',
    };

    const passos = Math.round(m0.calculado_s * ctx.passoHz);
    const msPorPasso = passos > 0 ? { medio: arred((custoParedeS * 1000) / passos, 10000), pico: null } : null;
    if (!msPorPasso) ausentes['fisica.ms_por_passo'] = 'nenhum passo calculado';

    const ramGb = typeof navigator.deviceMemory === 'number' && navigator.deviceMemory > 0 ? navigator.deviceMemory : null;
    if (ramGb === null) ausentes['aparelho.ram_gb'] = 'o navegador não expõe navigator.deviceMemory';

    let jsHeapMb = null;
    if (performance.memory?.usedJSHeapSize) {
      jsHeapMb = arred(performance.memory.usedJSHeapSize / 1048576, 10);
    } else {
      ausentes['memoria.js_heap_mb'] = 'o navegador não expõe performance.memory.usedJSHeapSize';
    }

    const pacoteBytes = pacoteBytesNavegador();
    if (pacoteBytes === null) {
      ausentes['carregamento.pacote_bytes'] = 'o navegador não informou transferSize/encodedBodySize dos recursos';
    }

    let gpu = null;
    let driver = null;
    if (ctx.caminho === 'webgl2' && ctx.engine.getGlInfo) {
      const gl = ctx.engine.getGlInfo();
      gpu = gl.renderer || null;
      driver = gl.version || null;
    } else if (ctx.adapterInfo) {
      gpu = [ctx.adapterInfo.vendor, ctx.adapterInfo.architecture, ctx.adapterInfo.description].filter(Boolean).join(' · ') || null;
      driver = 'WebGPU';
    }
    if (!gpu) ausentes['aparelho.gpu'] = 'adaptador/renderizador WebGPU/WebGL2 sem descrição pública';
    if (!driver) ausentes['aparelho.driver'] = 'navegador não informou versão do driver gráfico';

    const globosReg = [];
    let todosDigestsOk = true;
    for (let k = 0; k < ctx.nGlobos; k++) {
      const dk = ctx.fisica.digestFinalSlot(k);
      const espk = ctx.fisica.digestEsperado(k);
      const semStr = k === 0 ? ctx.cenaSementeStr(0) : ctx.fisica.sementeReferencia(k);
      if (!dk) ausentes[`fisica.globos.${k}.digest`] = 'o worker ainda não tinha terminado o sorteio ao fim do roteiro';
      else if (dk !== espk) todosDigestsOk = false;
      globosReg.push({
        semente: Number(semStr),
        rpm: null,
        digest: dk || null,
        digest_esperado: espk || null,
        numeros: ctx.sorteadosGlobo(k),
      });
    }

    const marcas = {};
    for (const k of ['engine_pronta', 'modelos_carregados', 'fisica_pronta', 'primeiro_quadro']) {
      marcas[k] = ctx.marcasMs[k] ?? null;
      if (marcas[k] === null) ausentes[`carregamento.marcas_ms.${k}`] = 'a marca não foi registrada nesta sessão';
    }

    const escalaRes = Number(ctx.estado.escala ?? 1);
    const total = estatisticas(this._intervalos);
    const registro = {
      versao_esquema: 1,
      identificacao: {
        engine: 'babylon',
        versao_engine: ctx.versaoEngine,
        linguagem: 'JavaScript',
        renderizador: ctx.caminho,
        plataforma: 'web',
        navegador: navigator.userAgent,
        tarefa: this.tarefa,
        inicio: this.inicioIso,
      },
      aparelho: {
        modelo: null,
        so: navigator.userAgentData?.platform || navigator.platform || null,
        cpu: null,
        nucleos: Math.max(1, navigator.hardwareConcurrency || 1),
        ram_gb: ramGb,
        gpu,
        driver,
        tela: [screen.width, screen.height],
        densidade_dpi: Math.round(96 * (window.devicePixelRatio || 1)),
        atualizacao_hz: null,
        orientacao: window.innerHeight > window.innerWidth ? 'retrato' : 'paisagem',
        resolucao_desenho: [Math.max(1, ctx.canvas.width), Math.max(1, ctx.canvas.height)],
        termico: null,
      },
      configuracao: {
        versao_contrato: Number(ctx.painelJson.versao),
        preset: ctx.presetOrigem,
        personalizado: ctx.personalizado,
        efeitos_pedidos: ctx.efeitosPedidos ?? ctx.estado,
        efeitos_efetivos: ctx.efeitosEfetivos ?? ctx.estado,
        indisponiveis: ctx.indisponiveis(),
        escala_resolucao: escalaRes,
        vsync: true,
        carga: {
          globos: ctx.nGlobos,
          tvs: ctx.temTvAtiva(),
          placar: ctx.painel.placarVisivel,
          som: ctx.temAudioAtivo(),
        },
      },
      carregamento: { marcas_ms: marcas, pacote_bytes: pacoteBytes },
      quadros: {
        roteiro_s: this.roteiroS,
        total,
        por_camera: porCamera,
        serie_ms: this._intervalos.map((x) => arred(x, 100)),
      },
      fisica: {
        passo_hz: ctx.passoHz,
        subpassos: ctx.subpassos,
        globos: globosReg,
        passos,
        subpassos_total: passos * ctx.subpassos,
        ms_por_passo: msPorPasso,
        passos_por_quadro: mediaPico(this._passosQuadro, 100),
        calculado_s: arred(m0.calculado_s, 1000),
        custo_s: arred(custoParedeS, 1000),
        r: arred(custoParedeS / Math.max(0.001, m0.calculado_s), 10000),
        esperas: esperasTotal,
      },
      ponte: {
        tipo: 'worker',
        chamadas: this._ffiUs.length,
        us_medio: this._ffiUs.length ? mediaPico(this._ffiUs, 100).medio : null,
        us_pior: this._ffiUs.length ? mediaPico(this._ffiUs, 100).pico : null,
      },
      render: {
        cpu_ms: null,
        gpu_ms: null,
        draw_calls: mediaPico(this._drawCalls, 10),
        triangulos: mediaPico(this._triangulos, 1),
      },
      memoria: {
        pico_processo_mb: null,
        video_mb: null,
        js_heap_mb: jsHeapMb,
      },
      ausentes,
      extra: {
        custo_cpu_soma_s: arred(custoCpuTotalS, 1000),
        caminho_motivo: ctx.caminhoMotivo,
      },
    };

    const digestOk = globosReg[0].digest && todosDigestsOk;
    this.resultado = `${(ctx.personalizado ? 'personalizado' : ctx.presetOrigem).toUpperCase()} · ${total.fps_medio} FPS (1% baixo ${total.fps_1pct_baixo}, pior ${total.pior_quadro_ms} ms) · r ${registro.fisica.r.toFixed(3)} · digest ${digestOk ? 'ok' : 'DIFERENTE'}`;
    ctx.painel.atualizarBenchmark();

    try {
      const servidor = ctx.painel.servidor();
      const resp = await fetch(`${servidor}/medida`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(registro),
      });
      const txt = await resp.text();
      if (resp.ok) this.resultado += `\ngravada em ${txt}`;
      else this.resultado += `\nrecusada (${resp.status}): ${txt.slice(0, 260)}`;
    } catch (erro) {
      this.resultado += `\nsem servidor: ${erro.message}`;
    }
    ctx.painel.atualizarBenchmark();
  }
}
