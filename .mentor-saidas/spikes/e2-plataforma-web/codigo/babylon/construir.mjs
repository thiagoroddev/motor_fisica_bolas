// Laboratório do E2 · F3b (TASK-SPIKE-007): empacota o candidato Babylon.js e mede o download.
//
//   node babylon/construir.mjs
//
// 1. esbuild: web/babylon/principal.js (e as peças de web/comum) num pacote ESM minificado em
//    web/babylon/pacote/, com os shaders que o Babylon carrega sob demanda em partes separadas.
//    Um pacote só para os dois caminhos: o Babylon escolhe WebGPU ou WebGL2 ao abrir a página.
// 2. vendor/: o que o Babylon buscaria na CDN dele, servido pelo laboratório:
//    - meshopt_decoder.js: o decodificador do meshoptimizer (o mesmo 1.2.0 que a F2 usou para
//      comprimir), publicado no global MeshoptDecoder, que é o que o Babylon espera;
//    - areaLights/areaLightsLTC.bin: a tabela das luzes de área (babylon/vendor/, baixada uma vez).
// 3. Tamanhos bruto, gzip e brotli do código e dos assets, como o construir.mjs do Bevy, em
//    web/babylon/tamanhos.json.

import { build } from 'esbuild';
import { mkdirSync, readFileSync, writeFileSync, copyFileSync, rmSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync, brotliCompressSync, constants } from 'node:zlib';

const AQUI = dirname(fileURLToPath(import.meta.url));
const CODIGO = join(AQUI, '..');
const WEB = join(CODIGO, 'web');
const PAGINA = join(WEB, 'babylon');
const PACOTE = join(PAGINA, 'pacote');
const VENDOR = join(PAGINA, 'vendor');
const DECODIFICADOR = join(CODIGO, 'cena', 'node_modules', 'meshoptimizer', 'meshopt_decoder.mjs');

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

// 2. vendor/.
rmSync(VENDOR, { recursive: true, force: true });
mkdirSync(join(VENDOR, 'areaLights'), { recursive: true });
await build({
  stdin: { contents: `import { MeshoptDecoder } from ${JSON.stringify(DECODIFICADOR)};\nglobalThis.MeshoptDecoder = MeshoptDecoder;\n`, resolveDir: AQUI },
  bundle: true,
  format: 'iife',
  minify: true,
  outfile: join(VENDOR, 'meshopt_decoder.js'),
  logLevel: 'warning',
});
copyFileSync(join(AQUI, 'vendor', 'areaLightsLTC.bin'), join(VENDOR, 'areaLights', 'areaLightsLTC.bin'));

// 3. Tamanhos.
const kib = (n) => +(n / 1024).toFixed(1);
const medir = (bytes) => ({
  bruto_kib: kib(bytes.length),
  gzip_kib: kib(gzipSync(bytes, { level: 9 }).length),
  brotli_kib: kib(brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length } }).length),
});
const arquivos = (pasta) => readdirSync(pasta).flatMap((n) => (statSync(join(pasta, n)).isDirectory() ? arquivos(join(pasta, n)) : [join(pasta, n)]));

const codigo = {};
for (const f of [...arquivos(PACOTE), ...arquivos(VENDOR), join(PAGINA, 'index.html'), join(WEB, 'fisica.worker.js'), join(WEB, 'fisica_web.wasm')]) {
  codigo[relative(WEB, f)] = medir(readFileSync(f));
}
const assets = {};
for (const a of ASSETS) assets[a] = medir(readFileSync(join(WEB, a)));

const soma = (o) => +Object.values(o).reduce((s, m) => s + m.brotli_kib, 0).toFixed(1);
// O pacote inteiro conta, mas só parte dele baixa em cada caminho: os shaders WGSL só no WebGPU e
// os GLSL só no WebGL2. A medida da página (recursos) diz o que baixou de fato.
const relatorio = {
  candidato: 'babylon',
  versao_babylon: JSON.parse(readFileSync(join(AQUI, 'node_modules', '@babylonjs', 'core', 'package.json'), 'utf8')).version,
  codigo,
  assets,
  brotli_kib: { codigo_inteiro: soma(codigo), assets: soma(assets), total_se_baixasse_tudo: +(soma(codigo) + soma(assets)).toFixed(1) },
};
writeFileSync(join(PAGINA, 'tamanhos.json'), JSON.stringify(relatorio, null, 1));
const principal = codigo['babylon/pacote/principal.js'];
console.log(
  `babylon ${relatorio.versao_babylon}: principal.js ${principal.bruto_kib} KiB bruto · brotli ${principal.brotli_kib} KiB · ${Object.keys(codigo).length} arquivos de código, ${relatorio.brotli_kib.codigo_inteiro} KiB brotli no total · assets ${relatorio.brotli_kib.assets} KiB brotli`,
);
