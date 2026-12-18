// Benchmark de engines (E11 · TASK-SPIKE-018): empacota o Babylon.js Web para
// benchmark/servidor/web/babylon/, reaproveitando pacotes, shaders de bola e fisica_web.wasm do E2.
//
// Uso: node benchmark/engines/babylon/preparar.mjs
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { brotliCompressSync, constants, gzipSync } from 'node:zlib';

const aqui = dirname(fileURLToPath(import.meta.url));
const bench = resolve(aqui, '../..');
const raiz = resolve(bench, '..');
const e2Codigo = join(raiz, '.mentor-saidas/spikes/e2-plataforma-web/codigo');
const e2Web = join(e2Codigo, 'web');
const e2Babylon = join(e2Codigo, 'babylon');

const nodeModulesLocal = join(aqui, 'node_modules');
const nodeModulesE2 = join(e2Babylon, 'node_modules');
const nodePaths = [existsSync(nodeModulesLocal) ? nodeModulesLocal : nodeModulesE2];
const esbuildPkg = existsSync(join(nodeModulesLocal, 'esbuild/lib/main.js'))
  ? join(nodeModulesLocal, 'esbuild/lib/main.js')
  : join(nodeModulesE2, 'esbuild/lib/main.js');
const { build } = await import(pathToFileURL(esbuildPkg).href);

const decodificador = join(e2Codigo, 'cena/node_modules/meshoptimizer/meshopt_decoder.mjs');
const src = join(aqui, 'src');
const saida = join(bench, 'servidor/web/babylon');
const pacote = join(saida, 'pacote');
const vendor = join(saida, 'vendor');

const copiar = (de, para) => {
  mkdirSync(dirname(para), { recursive: true });
  copyFileSync(de, para);
};

// Reaproveita módulos neutros e shader de bola já validados no E2, mantendo fonte única sem duplicar código.
const modComum = join(src, '_e2');
mkdirSync(modComum, { recursive: true });
for (const [origem, nome] of [
  [join(e2Web, 'comum/caminho.js'), 'caminho.js'],
  [join(e2Web, 'comum/cena.js'), 'cena.js'],
  [join(e2Web, 'comum/bola_glsl.js'), 'bola_glsl.js'],
  [join(e2Web, 'comum/minimo.js'), 'minimo.js'],
  [join(e2Web, 'babylon/bola.js'), 'bola.js'],
]) {
  let txt = readFileSync(origem, 'utf8');
  if (nome === 'bola.js') {
    txt = txt.replace("'../comum/bola_glsl.js'", "'./bola_glsl.js'");
  }
  writeFileSync(join(modComum, nome), txt);
}

// 0. O fisica_web.wasm vem compilado do E2, e este script não o recompila. Antes de empacotar, confere que os
// casos de referência dentro dele são os do núcleo atual (contrato/referencia.json): wasm de outro núcleo
// rodaria outra física e confirmaria o próprio digest (TASK-BG-015, RG-003-A02). Para antes de apagar a saída.
async function conferirWasm(caminho) {
  const { casos } = JSON.parse(readFileSync(join(bench, 'contrato/referencia.json'), 'utf8'));
  const { instance } = await WebAssembly.instantiate(readFileSync(caminho), {});
  const w = instance.exports;
  const hex = (d) => BigInt.asUintN(64, d).toString(16).padStart(16, '0');
  const doWasm = Array.from({ length: w.referencia_quantos() }, (_, i) => ({
    semente: Number(BigInt.asUintN(64, w.referencia_semente(i))),
    digest: hex(w.referencia_esperado(i)),
  }));
  const igual = doWasm.length === casos.length && casos.every((c, i) => c.semente === doWasm[i].semente && c.digest === doWasm[i].digest);
  if (!igual) {
    console.error(`fisica_web.wasm desatualizado: os casos de referência dele não são os do núcleo (benchmark/contrato/referencia.json).
  wasm:   ${doWasm.map((c) => c.digest).join(' ')}
  núcleo: ${casos.map((c) => c.digest).join(' ')}
Recompile e rode de novo: node .mentor-saidas/spikes/e2-plataforma-web/codigo/construir.mjs`);
    process.exit(1);
  }
}
await conferirWasm(join(e2Web, 'fisica_web.wasm'));

rmSync(saida, { recursive: true, force: true });
mkdirSync(saida, { recursive: true });

// 1. Pacote ESM do Babylon.js com code splitting para WebGPU/WebGL2 sob demanda.
const resultado = await build({
  entryPoints: [join(src, 'principal.js')],
  bundle: true,
  splitting: true,
  format: 'esm',
  minify: true,
  target: 'es2022',
  outdir: pacote,
  chunkNames: 'partes/[name]-[hash]',
  legalComments: 'none',
  nodePaths,
  metafile: true,
  logLevel: 'warning',
});
writeFileSync(join(aqui, 'metafile.json'), JSON.stringify(resultado.metafile));

// 2. Vendor local (sem CDN): meshopt_decoder + LUT de RectAreaLight.
mkdirSync(join(vendor, 'areaLights'), { recursive: true });
await build({
  stdin: {
    contents: `import { MeshoptDecoder } from ${JSON.stringify(decodificador)};\nglobalThis.MeshoptDecoder = MeshoptDecoder;\n`,
    resolveDir: aqui,
  },
  bundle: true,
  format: 'iife',
  minify: true,
  outfile: join(vendor, 'meshopt_decoder.js'),
  logLevel: 'warning',
});
copiar(join(e2Babylon, 'vendor/areaLightsLTC.bin'), join(vendor, 'areaLights/areaLightsLTC.bin'));

// 3. HTML, Worker e física wasm32-unknown-unknown do E2.
copiar(join(src, 'index.html'), join(saida, 'index.html'));
copiar(join(src, 'fisica.worker.js'), join(saida, 'fisica.worker.js'));
copiar(join(e2Web, 'fisica_web.wasm'), join(saida, 'fisica_web.wasm'));

// 4. Assets da cena (globo enxuto + estúdio atual de assets/sorteio em meshopt, bola, IBL, contrato v4, áudio).
for (const f of [
  'cena.json',
  'estudio_tv_ibl.hdr',
  'bola/bola.json',
  'bola/bola.wgsl',
  'bola/glifos_sdf.png',
  'bola/oraculo_folha.png',
]) {
  copiar(join(e2Web, 'cena', f), join(saida, 'cena', f));
}

// Gera web-compacta/{globo,estudio}.glb a partir de assets/sorteio/{globo_stresa_th,estudio_tv}.glb
// (alinhado ao modelo enxuto do Bevy pós-TASK-REF-008: ~102k triângulos/globo em vez dos ~217k antigos do E2).
const NOS_ANIMADOS_GLB = [
  'roda_de_pas', 'agitador', 'travas', 'catraca_rotativa', 'pino_trava',
  'pistao_catraca_corpo', 'pistao_catraca_haste', 'pistao_catraca_mola',
];
const cenaNodeModules = join(e2Codigo, 'cena/node_modules');
const gltfCorePath = join(cenaNodeModules, '@gltf-transform/core/dist/index.js');
mkdirSync(join(saida, 'cena/web-compacta'), { recursive: true });
if (existsSync(gltfCorePath)) {
  const [{ NodeIO }, { ALL_EXTENSIONS }, { dedup, prune, weld, meshopt }, { MeshoptDecoder, MeshoptEncoder }] = await Promise.all([
    import(pathToFileURL(gltfCorePath).href),
    import(pathToFileURL(join(cenaNodeModules, '@gltf-transform/extensions/dist/index.js')).href),
    import(pathToFileURL(join(cenaNodeModules, '@gltf-transform/functions/dist/index.js')).href),
    import(pathToFileURL(join(cenaNodeModules, 'meshoptimizer/index.js')).href),
  ]);
  await MeshoptDecoder.ready;
  await MeshoptEncoder.ready;
  const io = new NodeIO()
    .registerExtensions(ALL_EXTENSIONS)
    .registerDependencies({ 'meshopt.decoder': MeshoptDecoder, 'meshopt.encoder': MeshoptEncoder });

  for (const [origemNome, destNome] of [['globo_stresa_th.glb', 'globo.glb'], ['estudio_tv.glb', 'estudio.glb']]) {
    const doc = await io.read(join(raiz, 'assets/sorteio', origemNome));
    if (destNome === 'globo.glb') {
      for (const no of doc.getRoot().listNodes()) {
        const malha = no.getMesh();
        if (!malha || !NOS_ANIMADOS_GLB.includes(no.getName())) continue;
        const filho = doc.createNode(`${no.getName()}_malha`).setMesh(malha);
        no.setMesh(null).addChild(filho);
      }
    }
    await doc.transform(
      dedup(),
      prune({ keepLeaves: true, keepAttributes: true }),
      weld(),
      meshopt({ encoder: MeshoptEncoder, level: 'medium' }),
    );
    const bytes = Buffer.from(await io.writeBinary(doc));
    writeFileSync(join(saida, 'cena/web-compacta', destNome), bytes);
  }
} else {
  copiar(join(raiz, 'assets/sorteio/globo_stresa_th.glb'), join(saida, 'cena/web-compacta/globo.glb'));
  copiar(join(raiz, 'assets/sorteio/estudio_tv.glb'), join(saida, 'cena/web-compacta/estudio.glb'));
}
copiar(join(bench, 'contrato/painel.json'), join(saida, 'painel.json'));
copiar(join(raiz, 'assets/sorteio/globo_stresa.json'), join(saida, 'cena/globo_stresa.json'));
for (const audio of ['trilha_sorteio.ogg', 'sfx_inicio.ogg', 'sfx_captura.ogg', 'sfx_conclusao.ogg']) {
  copiar(join(raiz, 'assets/sorteio/audio', audio), join(saida, 'cena/audio', audio));
}

// 5. Registro de tamanhos para inspeção e pacote_bytes.
const kib = (n) => +(n / 1024).toFixed(1);
const medir = (bytes) => ({
  bruto_kib: kib(bytes.length),
  gzip_kib: kib(gzipSync(bytes, { level: 9 }).length),
  brotli_kib: kib(brotliCompressSync(bytes, { params: { [constants.BROTLI_PARAM_QUALITY]: 11, [constants.BROTLI_PARAM_SIZE_HINT]: bytes.length } }).length),
});
const arquivos = (pasta) => readdirSync(pasta).flatMap((n) => (statSync(join(pasta, n)).isDirectory() ? arquivos(join(pasta, n)) : [join(pasta, n)]));
const codigo = {};
for (const f of [...arquivos(pacote), ...arquivos(vendor), join(saida, 'index.html'), join(saida, 'fisica.worker.js'), join(saida, 'fisica_web.wasm')]) {
  codigo[relative(saida, f)] = medir(readFileSync(f));
}
const babylonVer = JSON.parse(readFileSync(join(nodePaths[0], '@babylonjs/core/package.json'), 'utf8')).version;
writeFileSync(join(saida, 'tamanhos.json'), JSON.stringify({ engine: 'babylon', versao_babylon: babylonVer, codigo }, null, 1));
const principal = codigo['pacote/principal.js'];
console.log(`babylon ${babylonVer}: principal.js ${principal.bruto_kib} KiB (brotli ${principal.brotli_kib} KiB) · ${Object.keys(codigo).length} arquivos em benchmark/servidor/web/babylon/`);
