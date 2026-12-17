// Benchmark de engines (E11 · TASK-SPIKE-018): Web Worker determinístico por globo usando fisica_web.wasm.
//
// Recebe:
//   { tipo: 'info_referencia' }     -> lista sementes (u64 em texto) e digests esperados da referência
//   { tipo: 'sorteio', semente }    -> calcula o sorteio inteiro (BigInt/texto) e envia blocos de 15 quadros
//   { tipo: 'autoteste', indice }   -> executa o caso `indice` da referência

const SUBPASSOS_POR_QUADRO = 16;
const QUADROS_POR_BLOCO = 15;

const hex = (d) => BigInt.asUintN(64, d).toString(16).padStart(16, '0');
let modulo = null;

async function carregar() {
  if (!modulo) {
    const bytes = await (await fetch('fisica_web.wasm')).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    modulo = instance.exports;
  }
  return modulo;
}

function infoReferencia(w) {
  const n = w.referencia_quantos();
  const sementes = [];
  const esperados = [];
  for (let i = 0; i < n; i++) {
    sementes.push(BigInt.asUintN(64, w.referencia_semente(i)).toString());
    esperados.push(hex(w.referencia_esperado(i)));
  }
  postMessage({ tipo: 'info_referencia', sementes, esperados });
}

function sorteio(w, semente) {
  const bolas = w.criar(BigInt.asUintN(64, BigInt(semente)));
  const len = w.quadro_len();
  postMessage({ tipo: 'pronto', bolas, quadroLen: len, passoS: w.passo_s() });
  let fim = 0;
  let custoTotal = 0;
  while (!fim) {
    const quadros = new Float64Array(QUADROS_POR_BLOCO * len);
    let n = 0;
    const inicio = performance.now();
    while (n < QUADROS_POR_BLOCO && !fim) {
      fim = w.avancar(SUBPASSOS_POR_QUADRO);
      quadros.set(new Float64Array(w.memory.buffer, w.quadro_ptr(), len), n * len);
      n++;
    }
    const custoMs = performance.now() - inicio;
    custoTotal += custoMs;
    const ultimo = quadros.subarray((n - 1) * len, n * len);
    postMessage(
      { tipo: 'bloco', quadros, nQuadros: n, custoMs, tempoS: ultimo[0], estado: ultimo[1], fim },
      [quadros.buffer],
    );
  }
  const q = new Float64Array(w.memory.buffer, w.quadro_ptr(), len);
  postMessage({
    tipo: 'fim',
    digest: hex(w.digest_atual()),
    numeros: Array.from(q.subarray(8, 8 + q[7])),
    custoTotalMs: custoTotal,
    tempoS: q[0],
  });
}

function autoteste(w, indice) {
  const inicio = performance.now();
  const calculado = hex(w.referencia_calcular(indice));
  postMessage({
    tipo: 'autoteste',
    indice,
    semente: BigInt.asUintN(64, w.referencia_semente(indice)).toString(),
    esperado: hex(w.referencia_esperado(indice)),
    calculado,
    custoMs: performance.now() - inicio,
  });
}

onmessage = async (e) => {
  try {
    const w = await carregar();
    if (e.data.tipo === 'info_referencia') infoReferencia(w);
    else if (e.data.tipo === 'sorteio') sorteio(w, e.data.semente);
    else if (e.data.tipo === 'autoteste') autoteste(w, e.data.indice);
  } catch (erro) {
    postMessage({ tipo: 'erro', mensagem: String(erro?.stack ?? erro) });
  }
};
