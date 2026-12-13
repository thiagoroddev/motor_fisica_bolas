// Laboratório do E2 (TASK-SPIKE-006): reprodução do sorteio a partir do Worker de física da F1.
// Comum aos três candidatos (Bevy, Babylon.js e Three.js): cada engine só desenha o quadro que
// `quadroEm` devolve.
//
// Estratégia de exibição da F1 (r ≈ 0,4 no desktop): tempo real com folga. O Worker calcula o
// sorteio inteiro o mais rápido que puder; a exibição começa quando há `folgaS` segundos simulados
// guardados e segue o relógio da página. Se a exibição alcançar o cálculo, ela espera e a espera
// é contada (`esperas`).
//
// O quadro devolvido é o quadro de estado v1 (cena.json → animacao) interpolado entre os dois
// quadros calculados mais próximos (60 por segundo simulado): posições e ângulos lineares, giros
// das bolas por nlerp, estado e números do quadro seguinte.

const SEMENTE_PADRAO = 1;
const QUADRO_BOLAS = 14;
const ANGULOS = [2, 3, 4];

export class Reprodutor {
  /**
   * @param {object} o
   * @param {string} o.urlWorker endereço do fisica.worker.js
   * @param {number} [o.semente] semente do sorteio (o roteiro de medida usa a 1)
   * @param {number} [o.folgaS] segundos simulados guardados antes de começar
   */
  constructor({ urlWorker, semente = SEMENTE_PADRAO, folgaS = 2 }) {
    this.semente = semente;
    this.folgaS = folgaS;
    this.quadros = [];
    this.tempos = [];
    this.quadroLen = 0;
    this.custoMs = 0;
    this.terminouCalculo = false;
    this.resultado = null;
    this.inicioMs = null;
    this.esperas = 0;
    this.atrasoS = 0;
    this.erro = null;
    this._aoPrimeiroQuadro = [];
    this._aoProntoParaTocar = [];
    this.worker = new Worker(urlWorker);
    this.worker.onmessage = (e) => this._receber(e.data);
    this.worker.postMessage({ tipo: 'sorteio', semente });
  }

  /** Chama `f(quadro)` com o primeiro quadro calculado (as bolas na posição de carga). */
  aoPrimeiroQuadro(f) {
    if (this.quadros.length) f(this.quadros[0]);
    else this._aoPrimeiroQuadro.push(f);
  }

  /** Resolve quando há folga suficiente para começar a tocar em tempo real. */
  prontoParaTocar() {
    return new Promise((ok) => (this._podeTocar() ? ok() : this._aoProntoParaTocar.push(ok)));
  }

  _podeTocar() {
    return this.terminouCalculo || this.calculadoS() - this.tempoInicialS() >= this.folgaS;
  }

  _receber(m) {
    if (m.tipo === 'pronto') {
      this.quadroLen = m.quadroLen;
    } else if (m.tipo === 'bloco') {
      for (let k = 0; k < m.nQuadros; k++) {
        const q = m.quadros.subarray(k * this.quadroLen, (k + 1) * this.quadroLen);
        this.quadros.push(q);
        this.tempos.push(q[0]);
      }
      this.custoMs += m.custoMs;
      if (this.quadros.length === m.nQuadros) this._aoPrimeiroQuadro.splice(0).forEach((f) => f(this.quadros[0]));
      if (m.fim) this.terminouCalculo = true;
    } else if (m.tipo === 'fim') {
      this.terminouCalculo = true;
      this.resultado = m;
      this.worker.terminate();
    } else if (m.tipo === 'erro') {
      this.erro = m.mensagem;
      console.error('Worker de física:', m.mensagem);
    }
    if (this._podeTocar()) this._aoProntoParaTocar.splice(0).forEach((ok) => ok());
  }

  tempoInicialS() {
    return this.tempos.length ? this.tempos[0] : 0;
  }

  calculadoS() {
    return this.tempos.length ? this.tempos[this.tempos.length - 1] : 0;
  }

  /** Duração simulada do sorteio inteiro (conhecida só depois do fim do cálculo). */
  duracaoS() {
    return this.terminouCalculo ? this.calculadoS() : null;
  }

  /** Começa o relógio da exibição no instante `agoraMs` (performance.now ou o tempo do rAF). */
  comecar(agoraMs) {
    this.inicioMs = agoraMs;
  }

  /** Tempo simulado que a exibição mostra em `agoraMs`. */
  tempoEm(agoraMs) {
    if (this.inicioMs === null) return this.tempoInicialS();
    return this.tempoInicialS() + (agoraMs - this.inicioMs) / 1000 - this.atrasoS;
  }

  /** A exibição chegou ao último quadro do sorteio? */
  terminou(agoraMs) {
    return this.terminouCalculo && this.tempoEm(agoraMs) >= this.calculadoS();
  }

  /** Quadro de estado v1 interpolado para o instante `agoraMs` (um Float64Array novo a cada chamada). */
  quadroEm(agoraMs) {
    const n = this.tempos.length;
    if (!n) return null;
    let t = this.tempoEm(agoraMs);
    if (!this.terminouCalculo && t > this.calculadoS()) {
      // A exibição alcançou o cálculo: segura no último quadro e empurra o relógio.
      this.esperas++;
      this.atrasoS += t - this.calculadoS();
      t = this.calculadoS();
    }
    if (t <= this.tempos[0]) return Float64Array.from(this.quadros[0]);
    if (t >= this.tempos[n - 1]) return Float64Array.from(this.quadros[n - 1]);
    let lo = 0;
    let hi = n - 1;
    while (hi - lo > 1) {
      const meio = (lo + hi) >> 1;
      if (this.tempos[meio] <= t) lo = meio;
      else hi = meio;
    }
    return interpolar(this.quadros[lo], this.quadros[hi], (t - this.tempos[lo]) / (this.tempos[hi] - this.tempos[lo]));
  }
}

function interpolar(a, b, s) {
  const q = Float64Array.from(b);
  q[0] = a[0] + (b[0] - a[0]) * s;
  for (const i of [5, 6]) q[i] = a[i] + (b[i] - a[i]) * s;
  for (const i of ANGULOS) {
    // Caminho mais curto, como o interpolar_angulo do app.
    const d = ((((b[i] - a[i] + Math.PI) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI)) - Math.PI;
    q[i] = a[i] + d * s;
  }
  for (let k = QUADRO_BOLAS; k + 7 <= a.length; k += 7) {
    for (let j = 0; j < 3; j++) q[k + j] = a[k + j] + (b[k + j] - a[k + j]) * s;
    const sinal = a[k + 3] * b[k + 3] + a[k + 4] * b[k + 4] + a[k + 5] * b[k + 5] + a[k + 6] * b[k + 6] < 0 ? -1 : 1;
    let norma = 0;
    for (let j = 3; j < 7; j++) {
      q[k + j] = a[k + j] + (sinal * b[k + j] - a[k + j]) * s;
      norma += q[k + j] * q[k + j];
    }
    norma = Math.sqrt(norma) || 1;
    for (let j = 3; j < 7; j++) q[k + j] /= norma;
  }
  return q;
}
