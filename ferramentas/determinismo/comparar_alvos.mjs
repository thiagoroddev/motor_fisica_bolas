#!/usr/bin/env node
// Gate `determinismo` (ADR-008, TASK-TEST-002): os sorteios de referência do núcleo
// (`crates/nucleo_bolas/src/referencia.rs`) dão o mesmo digest no nativo e no wasm32 rodando no
// Node, que usa o V8, o mesmo motor da web.
//
// 1. `cargo run -p determinismo --bin determinismo_nativo --release`: digests nativos, um caso por thread.
// 2. `cargo build -p determinismo --lib --release --target wasm32-unknown-unknown`.
// 3. Cada caso roda no wasm32 num worker; a tabela compara referência, nativo e wasm32.
//
// Sai com 1 se alguma coluna divergir ou se um passo falhar.
// Pré-requisitos: `rustup target add wasm32-unknown-unknown` e Node 18 ou mais novo.

import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';

const ESTE_ARQUIVO = fileURLToPath(import.meta.url);
const RAIZ = join(dirname(ESTE_ARQUIVO), '..', '..');
const ALVO_WASM = 'wasm32-unknown-unknown';

if (isMainThread) {
  process.exitCode = await principal();
} else {
  // Worker: roda um caso no wasm32 e devolve o digest.
  const { exports } = await WebAssembly.instantiate(workerData.modulo, {});
  parentPort.postMessage(BigInt.asUintN(64, exports.digest_calculado(workerData.indice)));
}

async function principal() {
  const inicio = performance.now();
  try {
    console.log('determinismo: digests no nativo...');
    const nativos = cargo(['run', '-q', '-p', 'determinismo', '--bin', 'determinismo_nativo', '--release']).trim().split('\n').map((linha) => {
      const [indice, nome, semente, esperado, calculado] = linha.split('\t');
      return { indice: Number(indice), nome, semente, esperado, nativo: calculado };
    });

    console.log(`determinismo: compilando para ${ALVO_WASM}...`);
    cargo(['build', '-q', '-p', 'determinismo', '--lib', '--release', '--target', ALVO_WASM]);
    // Como o cargo, que roda na raiz: um CARGO_TARGET_DIR relativo parte dela.
    const pastaAlvo = resolve(RAIZ, process.env.CARGO_TARGET_DIR ?? 'target');
    const modulo = await WebAssembly.compile(readFileSync(join(pastaAlvo, ALVO_WASM, 'release', 'determinismo.wasm')));
    const { exports } = await WebAssembly.instantiate(modulo, {});
    if (exports.quantos_casos() !== nativos.length) {
      throw new Error(`o wasm32 tem ${exports.quantos_casos()} casos e o nativo ${nativos.length}`);
    }

    const paralelo = Math.min(nativos.length, Math.max(1, Math.floor(availableParallelism() / 2)));
    console.log(`determinismo: ${nativos.length} sorteios no wasm32, ${paralelo} por vez (cerca de 30 s cada)...\n`);
    const wasm = await emParalelo(nativos.map((c) => c.indice), paralelo, (i) => rodarNoWasm(modulo, i));

    const hex = (d) => d.toString(16).padStart(16, '0');
    const linhas = nativos.map((c, k) => {
      const referencia = hex(BigInt.asUintN(64, exports.digest_esperado(c.indice)));
      const noWasm = hex(wasm[k]);
      const igual = c.esperado === referencia && c.nativo === referencia && noWasm === referencia;
      return { ...c, referencia, wasm: noWasm, igual };
    });

    console.log(['caso', 'nome      ', 'semente', 'referência      ', 'nativo          ', 'wasm32          ', ''].join('  '));
    for (const l of linhas) {
      const marca = (v) => (v === l.referencia ? v : `${v}*`);
      console.log([
        String(l.indice).padEnd(4), l.nome.padEnd(10), l.semente.padEnd(7), l.referencia,
        marca(l.nativo).padEnd(16), marca(l.wasm).padEnd(16), l.igual ? 'ok' : 'DIVERGE',
      ].join('  '));
    }

    const divergentes = linhas.filter((l) => !l.igual).length;
    const segundos = ((performance.now() - inicio) / 1000).toFixed(0);
    if (divergentes > 0) {
      console.error(`\ndeterminismo: ${divergentes} de ${linhas.length} caso(s) divergem (* marca o alvo diferente da referência) [${segundos} s]`);
      return 1;
    }
    console.log(`\ndeterminismo: ${linhas.length} casos iguais na referência, no nativo e no wasm32 [${segundos} s]`);
    return 0;
  } catch (erro) {
    console.error(`determinismo: ${erro.message}`);
    return 1;
  }
}

/** Roda um comando do cargo na raiz do projeto; o stderr vai direto para o terminal. */
function cargo(args) {
  const r = spawnSync('cargo', args, { cwd: RAIZ, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] });
  if (r.error) throw r.error;
  if (r.status !== 0) throw new Error(`cargo ${args.join(' ')} saiu com ${r.status}`);
  return r.stdout;
}

/** Aplica `tarefa` a cada item, no máximo `limite` ao mesmo tempo, mantendo a ordem dos resultados. */
async function emParalelo(itens, limite, tarefa) {
  const resultados = new Array(itens.length);
  let proximo = 0;
  const trabalhador = async () => {
    while (proximo < itens.length) {
      const k = proximo++;
      resultados[k] = await tarefa(itens[k]);
    }
  };
  await Promise.all(Array.from({ length: limite }, trabalhador));
  return resultados;
}

/** Roda o caso `indice` num worker próprio, com o módulo já compilado. */
function rodarNoWasm(modulo, indice) {
  return new Promise((resolve, reject) => {
    const worker = new Worker(ESTE_ARQUIVO, { workerData: { modulo, indice } });
    worker.once('message', resolve);
    worker.once('error', reject);
    worker.once('exit', (codigo) => {
      if (codigo !== 0) reject(new Error(`o worker do caso ${indice} saiu com ${codigo}`));
    });
  });
}
