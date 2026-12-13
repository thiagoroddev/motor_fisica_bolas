// Laboratório do E2 · F3c (TASK-SPIKE-008): empacota o candidato Three.js e mede o download.
//
//   node three/construir.mjs
//
// 1. esbuild: web/three/principal.js (e as peças de web/comum) num pacote ESM minificado em
//    web/three/pacote/, com os módulos do ?completo em partes separadas. Um pacote só para os dois
//    caminhos: o WebGPURenderer escolhe o backend WebGPU ou WebGL2 ao abrir a página. O
//    decodificador do meshoptimizer (o mesmo 1.2.0 que a F2 usou para comprimir) e a tabela das luzes
//    de área vão dentro do pacote: nada vem de CDN.
// 2. Tamanhos bruto, gzip e brotli do código e dos assets, como os do Bevy e do Babylon, em
//    web/three/tamanhos.json.

import { build } from 'esbuild';
import { readFileSync, writeFileSync, rmSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync, brotliCompressSync, constants } from 'node:zlib';

const AQUI = dirname(fileURLToPath(import.meta.url));
const CODIGO = join(AQUI, '..');
const WEB = join(CODIGO, 'web');
const PAGINA = join(WEB, 'three');
const PACOTE = join(PAGINA, 'pacote');

const ASSETS = [
  'cena/cena.json',
  'cena/bola/bola.json',
  'cena/bola/bola.wgsl',
  'cena/estudio_tv_ibl.hdr',
  'cena/web-compacta/globo.glb',
  'cena/web-compacta/estudio.glb',
  'cena/bola/glifos_sdf.png',
];

// 1. Pacote.
rmSync(PACOTE, { recursive: true, force: true });
const resultado = await build({
  entryPoints: [join(PAGINA, 'principal.js')],
  bundle: true,
  splitting: true,
  format: 'esm',
  minify: true,
  target: 'es2022',
  outdir: PACOTE,
  chunkNames: 'partes/[name]-[hash]',
  legalComments: 'none',
  nodePaths: [join(AQUI, 'node_modules')],
  metafile: true,
  logLevel: 'warning',
});
writeFileSync(join(AQUI, 'metafile.json'), JSON.stringify(resultado.metafile));

// 2. Tamanhos.
const kib = (n) => +(n / 1024).toFixed(1);
const medir = (bytes) => ({
  bruto_kib: kib(bytes.length),
  gzip_kib: kib(gzipSync(bytes, { level: 9 }).length),
  brotli_kib: kib(brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length } }).length),
});
const arquivos = (pasta) => readdirSync(pasta).flatMap((n) => (statSync(join(pasta, n)).isDirectory() ? arquivos(join(pasta, n)) : [join(pasta, n)]));

const codigo = {};
for (const f of [...arquivos(PACOTE), join(PAGINA, 'index.html'), join(WEB, 'fisica.worker.js'), join(WEB, 'fisica_web.wasm')]) {
  codigo[relative(WEB, f)] = medir(readFileSync(f));
}
const assets = {};
for (const a of ASSETS) assets[a] = medir(readFileSync(join(WEB, a)));

const soma = (o) => +Object.values(o).reduce((s, m) => s + m.brotli_kib, 0).toFixed(1);
// O pacote inteiro conta, mas as partes do ?completo só baixam com ele. A medida da página (recursos)
// diz o que baixou de fato.
const relatorio = {
  candidato: 'three',
  versao_three: JSON.parse(readFileSync(join(AQUI, 'node_modules', 'three', 'package.json'), 'utf8')).version,
  codigo,
  assets,
  brotli_kib: { codigo_inteiro: soma(codigo), assets: soma(assets), total_se_baixasse_tudo: +(soma(codigo) + soma(assets)).toFixed(1) },
};
writeFileSync(join(PAGINA, 'tamanhos.json'), JSON.stringify(relatorio, null, 1));
const principal = codigo['three/pacote/principal.js'];
console.log(
  `three ${relatorio.versao_three}: principal.js ${principal.bruto_kib} KiB bruto · brotli ${principal.brotli_kib} KiB · ${Object.keys(codigo).length} arquivos de código, ${relatorio.brotli_kib.codigo_inteiro} KiB brotli no total · assets ${relatorio.brotli_kib.assets} KiB brotli`,
);
