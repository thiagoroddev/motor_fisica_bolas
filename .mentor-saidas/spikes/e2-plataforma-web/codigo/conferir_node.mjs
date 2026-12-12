#!/usr/bin/env node
// Laboratório do E2 (TASK-SPIKE-004): roda a semente 1 no fisica_web.wasm pelo Node (V8), em blocos
// de 240 subpassos como o Worker, e confere o digest final com o caso 0 da referência do núcleo.
// Uso: node conferir_node.mjs (depois de node construir.mjs)

import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const AQUI = dirname(fileURLToPath(import.meta.url));
const { instance } = await WebAssembly.instantiate(readFileSync(join(AQUI, 'web', 'fisica_web.wasm')), {});
const w = instance.exports;

const hex = (d) => BigInt.asUintN(64, d).toString(16).padStart(16, '0');
const n = w.criar(BigInt(w.referencia_semente(0)));
const len = w.quadro_len();
let fim = 0, piorBloco = 0, blocos = 0;
const t0 = performance.now();
while (!fim) {
  const a = performance.now();
  fim = w.avancar(240);
  piorBloco = Math.max(piorBloco, performance.now() - a);
  blocos++;
}
const custo = (performance.now() - t0) / 1000;
const q = new Float64Array(w.memory.buffer, w.quadro_ptr(), len);
const tempo = q[0];
const numeros = Array.from(q.subarray(8, 8 + q[7]));
const calculado = hex(w.digest_atual());
const esperado = hex(w.referencia_esperado(0));
console.log(`bolas ${n} · quadro ${len} f64 · ${blocos} blocos`);
console.log(`simulado ${tempo.toFixed(2)} s · custo ${custo.toFixed(2)} s · r ${(custo / tempo).toFixed(3)} · pior bloco ${piorBloco.toFixed(1)} ms (de 250 ms simulados)`);
console.log(`numeros ${numeros.join(' ')}`);
console.log(`digest ${calculado} · referencia ${esperado} · ${calculado === esperado ? 'IGUAL' : 'DIVERGE'}`);
process.exitCode = calculado === esperado ? 0 : 1;
