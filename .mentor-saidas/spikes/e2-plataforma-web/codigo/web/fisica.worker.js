// Laboratório do E2 (TASK-SPIKE-004): o núcleo do sorteio num Web Worker.
//
// Mensagens recebidas:
//   { tipo: 'sorteio', semente }  roda o sorteio inteiro o mais rápido possível, em blocos de 240
//                                 subpassos (0,25 s simulado), e manda cada bloco com 15 quadros
//                                 (1 a cada 16 subpassos = 60 quadros por segundo simulado)
//   { tipo: 'autoteste', indice } roda o caso `indice` da referência do núcleo e manda o digest
//
// Mensagens enviadas:
//   { tipo: 'pronto', bolas, quadroLen, passoS }
//   { tipo: 'bloco', quadros (Float64Array transferido), nQuadros, custoMs, tempoS, estado, fim }
//   { tipo: 'fim', digest, numeros, custoTotalMs, tempoS }
//   { tipo: 'autoteste', indice, semente, esperado, calculado, custoMs }
// Os digests vão como texto hexadecimal (u64 não cabe num número do JavaScript).

const SUBPASSOS_POR_QUADRO = 16;
const QUADROS_POR_BLOCO = 15;

const hex = (d) => BigInt.asUintN(64, d).toString(16).padStart(16, '0');
let modulo = null;

async function carregar() {
  if (!modulo) {
    // Sem instantiateStreaming: ele exige o tipo application/wasm, e o arrayBuffer serve a todo servidor.
    const bytes = await (await fetch('fisica_web.wasm')).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    modulo = instance.exports;
  }
  return modulo;
}

function sorteio(w, semente) {
  const bolas = w.criar(BigInt(semente));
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
      // A memória do wasm pode crescer: a vista é refeita a cada leitura.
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
    semente: Number(w.referencia_semente(indice)),
    esperado: hex(w.referencia_esperado(indice)),
    calculado,
    custoMs: performance.now() - inicio,
  });
}

onmessage = async (e) => {
  try {
    const w = await carregar();
    if (e.data.tipo === 'sorteio') sorteio(w, e.data.semente);
    else if (e.data.tipo === 'autoteste') autoteste(w, e.data.indice);
  } catch (erro) {
    postMessage({ tipo: 'erro', mensagem: String(erro && erro.stack || erro) });
  }
};
