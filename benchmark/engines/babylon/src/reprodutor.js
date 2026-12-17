// Benchmark de engines (E11 · TASK-SPIKE-018): pool de 1..7 Web Workers determinísticos com
// fisica_web.wasm, mantendo sementes u64 como texto (BigInt) e interpolação de quadro v1 idêntica ao
// nucleo_nativo/src/lib.rs.

const CABECALHO = 14;
const POR_BOLA = 7;
const ANGULOS = [2, 3, 4];

/** Consulta sementes e digests esperados dos casos de referência diretamente no módulo wasm. */
export function carregarInfoReferencia(urlWorker) {
  return new Promise((ok, err) => {
    const w = new Worker(urlWorker);
    w.onmessage = (e) => {
      if (e.data?.tipo === 'info_referencia') {
        w.terminate();
        ok({ sementes: e.data.sementes, esperados: e.data.esperados });
      } else if (e.data?.tipo === 'erro') {
        w.terminate();
        err(new Error(e.data.mensagem));
      }
    };
    w.onerror = (ev) => {
      w.terminate();
      err(new Error(ev.message || 'falha no worker de referência'));
    };
    w.postMessage({ tipo: 'info_referencia' });
  });
}

function diferencaAngular(a, b) {
  const tau = 2 * Math.PI;
  let d = (b - a) % tau;
  if (d > Math.PI) d -= tau;
  else if (d <= -Math.PI) d += tau;
  return d;
}

function interpolarQuadro(a, b, f, saida) {
  saida.set(a);
  saida[0] = a[0] + (b[0] - a[0]) * f;
  for (const i of ANGULOS) saida[i] = a[i] + diferencaAngular(a[i], b[i]) * f;
  for (let i = 5; i <= 6; i++) saida[i] = a[i] + (b[i] - a[i]) * f;
  for (let o = CABECALHO; o < a.length; o += POR_BOLA) {
    for (let i = o; i < o + 3; i++) saida[i] = a[i] + (b[i] - a[i]) * f;
    let dot = 0;
    for (let k = 0; k < 4; k++) dot += a[o + 3 + k] * b[o + 3 + k];
    const sinal = dot < 0 ? -1 : 1;
    let qx = a[o + 3] + (sinal * b[o + 3] - a[o + 3]) * f;
    let qy = a[o + 4] + (sinal * b[o + 4] - a[o + 4]) * f;
    let qz = a[o + 5] + (sinal * b[o + 5] - a[o + 5]) * f;
    let qw = a[o + 6] + (sinal * b[o + 6] - a[o + 6]) * f;
    const inv = 1 / Math.hypot(qx, qy, qz, qw);
    saida[o + 3] = qx * inv;
    saida[o + 4] = qy * inv;
    saida[o + 5] = qz * inv;
    saida[o + 6] = qw * inv;
  }
  return saida;
}

function criarSlotVazio(sementeStr) {
  return {
    sementeStr: String(sementeStr),
    worker: null,
    quadros: [],
    tempos: [],
    quadroLen: 0,
    bolas: 60,
    custoMs: 0,
    terminouCalculo: false,
    resultado: null,
    esperas: 0,
    erro: null,
    saida: null,
  };
}

export class PoolFisica {
  constructor({ urlWorker, infoReferencia }) {
    this.urlWorker = urlWorker;
    this.info = infoReferencia; // { sementes: string[], esperados: string[] }
    this.slots = new Map();
    this.autoteste = { rodando: false, feitos: 0, iguais: 0, total: infoReferencia.sementes.length, divergentes: [] };
    this._workerAutoteste = null;
  }

  sementeReferencia(slot) {
    return this.info.sementes[slot] ?? '1';
  }

  digestEsperado(slot) {
    return this.info.esperados[slot] ?? '';
  }

  iniciarSlot(slot, sementeStr) {
    this.encerrarSlot(slot);
    const s = criarSlotVazio(sementeStr);
    const w = new Worker(this.urlWorker);
    s.worker = w;
    w.onmessage = (e) => {
      const m = e.data;
      if (m.tipo === 'pronto') {
        s.quadroLen = m.quadroLen;
        s.bolas = m.bolas;
        s.saida = new Float64Array(m.quadroLen);
      } else if (m.tipo === 'bloco') {
        for (let k = 0; k < m.nQuadros; k++) {
          const q = m.quadros.subarray(k * s.quadroLen, (k + 1) * s.quadroLen);
          s.quadros.push(q);
          s.tempos.push(q[0]);
        }
        s.custoMs += m.custoMs;
        if (m.fim) s.terminouCalculo = true;
      } else if (m.tipo === 'fim') {
        s.terminouCalculo = true;
        s.resultado = m;
        w.terminate();
        s.worker = null;
      } else if (m.tipo === 'erro') {
        s.erro = m.mensagem;
        console.error(`Worker globo ${slot + 1}:`, m.mensagem);
      }
    };
    w.onerror = (ev) => {
      s.erro = ev.message || 'erro no worker';
    };
    this.slots.set(slot, s);
    w.postMessage({ tipo: 'sorteio', semente: s.sementeStr });
  }

  reiniciarSlot(slot) {
    const atual = this.slots.get(slot);
    const sem = atual ? atual.sementeStr : this.sementeReferencia(slot);
    this.iniciarSlot(slot, sem);
  }

  encerrarSlot(slot) {
    const s = this.slots.get(slot);
    if (!s) return;
    if (s.worker) {
      s.worker.terminate();
      s.worker = null;
    }
    this.slots.delete(slot);
  }

  encerrarTodos() {
    for (const k of [...this.slots.keys()]) this.encerrarSlot(k);
    if (this._workerAutoteste) {
      this._workerAutoteste.terminate();
      this._workerAutoteste = null;
    }
  }

  calculadoS(slot = 0) {
    const s = this.slots.get(slot);
    if (!s || !s.tempos.length) return 0;
    return s.tempos[s.tempos.length - 1];
  }

  metricasSlot(slot = 0) {
    const s = this.slots.get(slot);
    if (!s) return { calculado_s: 0, custo_s: 0, r: 0, quadros: 0, esperas: 0, fim: false, bolas: 0, quadro_len: 0 };
    const calc = this.calculadoS(slot);
    const custoS = s.custoMs / 1000;
    return {
      calculado_s: calc,
      custo_s: custoS,
      r: calc > 0 ? custoS / calc : 0,
      quadros: s.quadros.length,
      esperas: s.esperas,
      fim: s.terminouCalculo,
      bolas: s.bolas,
      quadro_len: s.quadroLen,
    };
  }

  digestFinalSlot(slot = 0) {
    return this.slots.get(slot)?.resultado?.digest ?? '';
  }

  quadroEmSlot(slot, tSim, contarEspera = false) {
    const s = this.slots.get(slot);
    if (!s || !s.tempos.length || !s.saida) return null;
    const tempos = s.tempos;
    const n = tempos.length;
    if (tSim <= tempos[0]) {
      s.saida.set(s.quadros[0]);
      return s.saida;
    }
    const ultimoT = tempos[n - 1];
    if (tSim >= ultimoT) {
      if (contarEspera && !s.terminouCalculo) s.esperas += 1;
      s.saida.set(s.quadros[n - 1]);
      return s.saida;
    }
    // Busca binária pelo intervalo [i, i+1].
    let lo = 0;
    let hi = n - 1;
    while (hi - lo > 1) {
      const mid = (lo + hi) >> 1;
      if (tempos[mid] <= tSim) lo = mid;
      else hi = mid;
    }
    const dt = tempos[hi] - tempos[lo];
    const f = dt > 0 ? (tSim - tempos[lo]) / dt : 0;
    return interpolarQuadro(s.quadros[lo], s.quadros[hi], f, s.saida);
  }

  autotesteIniciar() {
    if (this.autoteste.rodando) return false;
    const total = this.info.sementes.length;
    this.autoteste = { rodando: true, feitos: 0, iguais: 0, total, divergentes: [] };
    const w = new Worker(this.urlWorker);
    this._workerAutoteste = w;
    let idx = 0;
    w.onmessage = (e) => {
      const m = e.data;
      if (m.tipo !== 'autoteste') return;
      this.autoteste.feitos += 1;
      if (m.calculado === m.esperado) this.autoteste.iguais += 1;
      else this.autoteste.divergentes.push(`semente ${m.semente}`);
      idx += 1;
      if (idx < total) {
        w.postMessage({ tipo: 'autoteste', indice: idx });
      } else {
        this.autoteste.rodando = false;
        w.terminate();
        this._workerAutoteste = null;
      }
    };
    w.onerror = () => {
      this.autoteste.rodando = false;
      w.terminate();
      this._workerAutoteste = null;
    };
    w.postMessage({ tipo: 'autoteste', indice: 0 });
    return true;
  }
}
