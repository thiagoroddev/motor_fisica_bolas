#!/usr/bin/env node
// Laboratório do E2 (TASK-SPIKE-004): compila o núcleo para wasm32 e copia o módulo para web/.
// O build vai para target/lab-e2 na raiz do projeto (ADR-007), fora do workspace do produto.
// Imprime o tamanho bruto, gzip e brotli do .wasm.

import { spawnSync } from 'node:child_process';
import { copyFileSync, readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, gzipSync, constants } from 'node:zlib';

const AQUI = dirname(fileURLToPath(import.meta.url));
const RAIZ = join(AQUI, '..', '..', '..', '..');
const ALVO = 'wasm32-unknown-unknown';
const PASTA_ALVO = join(RAIZ, 'target', 'lab-e2');

const r = spawnSync('cargo', ['build', '--release', '--target', ALVO, '--manifest-path', join(AQUI, 'fisica_web', 'Cargo.toml'), '--target-dir', PASTA_ALVO], { stdio: 'inherit' });
if (r.status !== 0) process.exit(r.status ?? 1);

const origem = join(PASTA_ALVO, ALVO, 'release', 'fisica_web.wasm');
const destino = join(AQUI, 'web', 'fisica_web.wasm');
copyFileSync(origem, destino);

const bytes = readFileSync(destino);
const kib = (n) => `${(n / 1024).toFixed(1)} KiB`;
const gz = gzipSync(bytes, { level: 9 }).length;
const br = brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }).length;
console.log(`fisica_web.wasm: bruto ${kib(bytes.length)} · gzip ${kib(gz)} · brotli ${kib(br)}`);
