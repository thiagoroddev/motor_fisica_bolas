#!/usr/bin/env node
// Laboratório do E2 · F3a (TASK-SPIKE-006): constrói o candidato Bevy web.
//
// Uso: node bevy/construir.mjs [webgpu|webgl2|ambos] [--rapido]
//   --rapido  perfil `rapido` (sem LTO e sem wasm-opt) para iterar; as medidas usam o padrão (release)
//
// 1. Gera web/bevy/bola.wesl: imports e fragment de bevy/bola_bevy.wesl + o bola.wgsl da F2 sem mudança.
// 2. Compila um .wasm por caminho (no Bevy o backend web se escolhe na compilação), em
//    target/lab-e2 (ADR-007).
// 3. wasm-bindgen 0.2.129 (target/lab-e2/ferramentas, a versão do lock) → web/bevy/pkg-<caminho>/
// 4. wasm-opt -Os (binaryen por npx, versão fixa) no release.
// 5. Tamanho bruto, gzip e brotli do código e dos assets que a página baixa → web/bevy/tamanhos-<caminho>.json

import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';

const AQUI = dirname(fileURLToPath(import.meta.url));
const CODIGO = join(AQUI, '..');
const WEB = join(CODIGO, 'web');
const RAIZ = join(CODIGO, '..', '..', '..', '..');
const ALVO = 'wasm32-unknown-unknown';
const PASTA_ALVO = join(RAIZ, 'target', 'lab-e2');
const WASM_BINDGEN = join(PASTA_ALVO, 'ferramentas', 'bin', 'wasm-bindgen');
const BINARYEN = 'binaryen@125.0.0';
// Recursos do wasm que o Rust 1.97 liga por padrão no wasm32; o wasm-opt precisa saber deles.
const RECURSOS_WASM = ['--enable-bulk-memory', '--enable-nontrapping-float-to-int', '--enable-sign-ext', '--enable-mutable-globals', '--enable-reference-types', '--enable-multivalue'];
// O que a página do Bevy baixa além do código (caminhos relativos a web/).
const ASSETS = ['cena/cena.json', 'cena/bola/bola.json', 'cena/estudio_tv_ibl.hdr', 'cena/universal/globo.glb', 'cena/universal/estudio.glb', 'cena/bola/glifos_sdf.png', 'bevy/bola.wesl'];

const args = process.argv.slice(2);
const rapido = args.includes('--rapido');
const pedido = args.find((a) => !a.startsWith('--')) ?? 'ambos';
const caminhos = pedido === 'ambos' ? ['webgpu', 'webgl2'] : [pedido];
const perfil = rapido ? 'rapido' : 'release';

function rodar(cmd, argumentos, opcoes = {}) {
  console.log(`$ ${cmd} ${argumentos.join(' ')}`);
  const r = spawnSync(cmd, argumentos, { stdio: 'inherit', ...opcoes });
  if (r.status !== 0) process.exit(r.status ?? 1);
}

// 1. Shader da bola.
const casca = readFileSync(join(AQUI, 'bola_bevy.wesl'), 'utf8');
const MARCA = '// ---- bola.wgsl ----';
if (!casca.includes(MARCA)) throw new Error(`bola_bevy.wesl sem o marcador "${MARCA}"`);
const referencia = readFileSync(join(WEB, 'cena', 'bola', 'bola.wgsl'), 'utf8');
writeFileSync(
  join(WEB, 'bevy', 'bola.wesl'),
  casca.replace(MARCA, `// ---- início do bola.wgsl da F2 (web/cena/bola/bola.wgsl), sem mudança ----\n${referencia}\n// ---- fim do bola.wgsl ----`),
);
console.log('web/bevy/bola.wesl gerado');

const kib = (n) => +(n / 1024).toFixed(1);
const medir = (bytes) => ({
  bruto_kib: kib(bytes.length),
  gzip_kib: kib(gzipSync(bytes, { level: 9 }).length),
  brotli_kib: kib(brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length } }).length),
});

const assets = {};
for (const a of ASSETS) assets[a] = medir(readFileSync(join(WEB, a)));

for (const caminho of caminhos) {
  // 2. Compilação.
  rodar('cargo', ['build', '--profile', perfil, '--target', ALVO, '--features', caminho, '--manifest-path', join(AQUI, 'Cargo.toml'), '--target-dir', PASTA_ALVO]);
  const saidaCargo = join(PASTA_ALVO, ALVO, perfil, 'candidato_bevy.wasm');

  // 3. wasm-bindgen.
  if (!existsSync(WASM_BINDGEN)) {
    console.error(`falta o wasm-bindgen 0.2.129: cargo install wasm-bindgen-cli --version 0.2.129 --locked --root ${join(PASTA_ALVO, 'ferramentas')}`);
    process.exit(1);
  }
  const pkg = join(WEB, 'bevy', `pkg-${caminho}`);
  rodar(WASM_BINDGEN, ['--target', 'web', '--no-typescript', '--out-dir', pkg, saidaCargo]);
  const wasm = join(pkg, 'candidato_bevy_bg.wasm');

  // 4. wasm-opt.
  const antesOpt = readFileSync(wasm).length;
  if (!rapido) {
    const temp = `${wasm}.opt`;
    rodar('npx', ['-y', '-p', BINARYEN, 'wasm-opt', '-Os', ...RECURSOS_WASM, wasm, '-o', temp]);
    renameSync(temp, wasm);
  }

  // 5. Tamanhos.
  const codigo = {
    'candidato_bevy_bg.wasm': medir(readFileSync(wasm)),
    'candidato_bevy.js': medir(readFileSync(join(pkg, 'candidato_bevy.js'))),
  };
  for (const a of ['bevy/principal.js', 'comum/reprodutor.js', 'comum/medidas.js', 'comum/minimo.js', 'fisica.worker.js', 'fisica_web.wasm']) codigo[a] = medir(readFileSync(join(WEB, a)));
  const soma = (o) => +Object.values(o).reduce((s, m) => s + m.brotli_kib, 0).toFixed(1);
  const relatorio = {
    candidato: 'bevy',
    caminho,
    perfil,
    wasm_antes_do_wasm_opt_kib: kib(antesOpt),
    codigo,
    assets,
    brotli_kib: { codigo: soma(codigo), assets: soma(assets), total: +(soma(codigo) + soma(assets)).toFixed(1) },
  };
  writeFileSync(join(WEB, 'bevy', `tamanhos-${caminho}.json`), JSON.stringify(relatorio, null, 1));
  console.log(`${caminho}: wasm ${codigo['candidato_bevy_bg.wasm'].bruto_kib} KiB bruto (antes do wasm-opt ${kib(antesOpt)}) · brotli ${codigo['candidato_bevy_bg.wasm'].brotli_kib} KiB · download total ${relatorio.brotli_kib.total} KiB brotli (código ${relatorio.brotli_kib.codigo} + assets ${relatorio.brotli_kib.assets})`);
}
