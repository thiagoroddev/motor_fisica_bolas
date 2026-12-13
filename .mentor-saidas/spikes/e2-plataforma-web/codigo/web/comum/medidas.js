// Laboratório do E2 (TASK-SPIKE-006): medidas do contrato, iguais para os três candidatos.
//
// - primeiro quadro: ms desde o início da navegação até o candidato avisar que desenhou a cena
//   com as bolas (marca `primeiro_quadro`); as outras marcas contam o caminho até lá
// - FPS por câmera: intervalos entre os requestAnimationFrame da página durante o roteiro. O laço
//   de desenho de toda engine web roda no mesmo rAF e na mesma thread, então um quadro lento da
//   engine atrasa o próximo rAF da página
//   - fps_medio = quadros / segundos
//   - fps_1pct_low = 1000 / média do 1% de intervalos mais longos
//   - pior_quadro_ms = o maior intervalo
// - memória: performance.measureUserAgentSpecificMemory (Chrome com isolamento entre origens),
//   performance.memory (Chrome) e a memória do wasm que o candidato informar
// - download: performance.getEntriesByType('resource'), bytes decodificados de cada arquivo. O
//   tamanho em brotli de cada um vem do construir.mjs de cada candidato (o servidor do laboratório
//   não comprime)
//
// O resultado vai para POST /medida (servir.mjs grava em saida/medidas/).

export class Medidas {
  /**
   * @param {object} o
   * @param {string} o.tarefa ID da fatia que mede (ex.: "TASK-SPIKE-006")
   * @param {string} o.candidato "bevy", "babylon" ou "three"
   * @param {string} o.caminho "webgpu" ou "webgl2"
   * @param {string} [o.variante] rótulo de uma variante de diagnóstico (ex.: "sem-estudio")
   * @param {number} [o.rodada]
   */
  constructor({ tarefa, candidato, caminho, rodada = 1, variante = '' }) {
    this.tarefa = tarefa;
    this.variante = variante;
    this.candidato = candidato;
    this.caminho = caminho;
    this.rodada = rodada;
    this.marcas = {};
    this.porCamera = {};
    this.camera = null;
    this._ultimo = null;
    this._rodando = false;
    this.extra = {};
  }

  /** Marca um instante (ms desde o início da navegação). */
  marcar(nome) {
    if (!(nome in this.marcas)) this.marcas[nome] = performance.now();
  }

  /** Câmera ativa: os intervalos seguintes contam para ela. */
  definirCamera(nome) {
    this.camera = nome;
    if (!this.porCamera[nome]) this.porCamera[nome] = [];
    // O primeiro quadro depois da troca inclui o custo da troca; conta normalmente.
  }

  /** Começa a registrar os intervalos entre quadros (chamar dentro do laço de rAF da página). */
  iniciarRoteiro() {
    this._rodando = true;
    this._ultimo = null;
    this.marcar('roteiro_inicio');
  }

  /** Registra um quadro; `agora` é o tempo que o rAF entregou. */
  quadro(agora) {
    if (!this._rodando) return;
    if (this._ultimo !== null && this.camera !== null) this.porCamera[this.camera].push(agora - this._ultimo);
    this._ultimo = agora;
  }

  pararRoteiro() {
    this._rodando = false;
    this.marcar('roteiro_fim');
  }

  /** Resumo de FPS por câmera e no total. */
  resumoFps() {
    const resumo = {};
    const todos = [];
    for (const [nome, ds] of Object.entries(this.porCamera)) {
      resumo[nome] = estatisticas(ds);
      todos.push(...ds);
    }
    resumo.total = estatisticas(todos);
    return resumo;
  }

  async memoria(wasmBytes) {
    const m = { wasm_bytes: wasmBytes ?? null };
    if (performance.memory) {
      m.js_heap_usado_bytes = performance.memory.usedJSHeapSize;
      m.js_heap_total_bytes = performance.memory.totalJSHeapSize;
    }
    if (self.crossOriginIsolated && performance.measureUserAgentSpecificMemory) {
      try {
        // Pode levar alguns segundos: o Chrome espera uma coleta de lixo.
        const r = await Promise.race([
          performance.measureUserAgentSpecificMemory(),
          new Promise((ok) => setTimeout(() => ok(null), 15000)),
        ]);
        if (r) m.pagina_bytes = r.bytes;
      } catch (erro) {
        m.pagina_erro = String(erro);
      }
    }
    return m;
  }

  /** Do próprio servidor, só o caminho; de outro host (uma CDN, por exemplo), a URL inteira. */
  recursos() {
    return performance.getEntriesByType('resource').map((r) => ({
      nome: new URL(r.name).origin === location.origin ? new URL(r.name).pathname : r.name,
      bytes: r.decodedBodySize,
      transferidos: r.transferSize,
      ms: Math.round(r.duration),
    }));
  }

  async aparelho() {
    const a = {
      userAgent: navigator.userAgent,
      nucleos: navigator.hardwareConcurrency,
      memoria_gb: navigator.deviceMemory ?? null,
      tela: [screen.width, screen.height],
      devicePixelRatio,
      canvas: null,
    };
    if (navigator.gpu) {
      try {
        const adaptador = await navigator.gpu.requestAdapter();
        if (adaptador?.info) a.gpu = { fabricante: adaptador.info.vendor, arquitetura: adaptador.info.architecture, descricao: adaptador.info.description };
      } catch {
        // sem informação da GPU
      }
    }
    return a;
  }

  /** Junta tudo, grava pelo servidor e devolve o objeto. */
  async enviar({ wasmBytes, reprodutor, canvas, extra } = {}) {
    const medida = {
      versao: 1,
      tarefa: this.tarefa,
      candidato: this.candidato,
      caminho: this.caminho,
      variante: this.variante || undefined,
      rodada: this.rodada,
      quando: new Date().toISOString(),
      url: location.href,
      marcas_ms: Object.fromEntries(Object.entries(this.marcas).map(([k, v]) => [k, Math.round(v)])),
      fps: this.resumoFps(),
      memoria: await this.memoria(wasmBytes),
      recursos: this.recursos(),
      aparelho: await this.aparelho(),
      fisica: reprodutor
        ? {
            semente: reprodutor.semente,
            duracao_s: reprodutor.duracaoS(),
            custo_ms: Math.round(reprodutor.custoMs),
            r: reprodutor.duracaoS() ? reprodutor.custoMs / 1000 / reprodutor.duracaoS() : null,
            esperas: reprodutor.esperas,
            digest: reprodutor.resultado?.digest ?? null,
            numeros: reprodutor.resultado?.numeros ?? null,
          }
        : null,
      ...this.extra,
      ...extra,
    };
    if (canvas) medida.aparelho.canvas = [canvas.width, canvas.height];
    try {
      const resposta = await fetch('/medida', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(medida) });
      medida.gravada_em = await resposta.text();
    } catch (erro) {
      medida.gravada_em = `falhou: ${erro}`;
    }
    return medida;
  }
}

function estatisticas(ds) {
  if (!ds.length) return { quadros: 0 };
  const soma = ds.reduce((a, b) => a + b, 0);
  const ordenados = [...ds].sort((a, b) => b - a);
  const um = ordenados.slice(0, Math.max(1, Math.round(ds.length / 100)));
  const mediaPiores = um.reduce((a, b) => a + b, 0) / um.length;
  return {
    quadros: ds.length,
    segundos: +(soma / 1000).toFixed(2),
    fps_medio: +((ds.length * 1000) / soma).toFixed(1),
    fps_1pct_low: +(1000 / mediaPiores).toFixed(1),
    pior_quadro_ms: +ordenados[0].toFixed(1),
    mediana_ms: +ordenados[Math.floor(ordenados.length / 2)].toFixed(2),
  };
}
