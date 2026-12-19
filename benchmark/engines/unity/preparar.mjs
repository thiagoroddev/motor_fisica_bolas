// Benchmark de engines (E11, TASK-SPIKE-025 / TASK-SPIKE-026 / TASK-SPIKE-027): prepara e compila o projeto Unity 6.7 URP.
//
// node preparar.mjs                 compila libnucleo_nativo.so (Linux) e copia assets/JSONs para StreamingAssets
// node preparar.mjs --exportar      também gera o Player Linux Standalone em benchmark/engines/unity/exportado/linux/
// node preparar.mjs --android       cross-compila libnucleo_nativo.so (ARM64) e gera APK em benchmark/servidor/web/apk/e11-unity.apk
// node preparar.mjs --web           compila fisica_web.wasm (wasm32), gera o build Web (WebGPU+WebGL2) em benchmark/servidor/web/unity/
//
// Assets copiados, plugins compilados e exportações ficam no .gitignore: este script os refaz.
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
import { homedir, networkInterfaces } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const bench = resolve(aqui, '../..');
const raiz = resolve(bench, '..');
const alvo = join(raiz, 'target/lab-nativo');
const projeto = join(aqui, 'projeto');
const streaming = join(projeto, 'Assets/StreamingAssets');
const resourcesAudio = join(projeto, 'Assets/Resources/Audio');
const cenaE2Rel = '.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena';
let cenaE2 = join(raiz, cenaE2Rel);
if (!existsSync(join(cenaE2, 'cena.json'))) {
  try {
    const gitCommon = execFileSync('git', ['rev-parse', '--git-common-dir'], { cwd: raiz, encoding: 'utf8' }).trim();
    const raizComum = resolve(raiz, gitCommon, '..');
    const cand = join(raizComum, cenaE2Rel);
    if (existsSync(join(cand, 'cena.json'))) cenaE2 = cand;
  } catch {}
}
const e2Codigo = join(raiz, '.mentor-saidas/spikes/e2-plataforma-web/codigo');
const args = process.argv.slice(2);
const exportar = args.includes('--exportar');
const exportarAndroid = args.includes('--android');
const exportarWeb = args.includes('--web');

const copiar = (de, para) => {
  mkdirSync(dirname(para), { recursive: true });
  copyFileSync(de, para);
};

// 1. Assets canônicos do produto (GLBs enxutos pós TASK-REF-008 e TASK-RF-059) + JSONs do contrato.
if (!existsSync(join(cenaE2, 'cena.json'))) {
  console.error(`falta a cena do E2 em ${cenaE2}`);
  process.exit(2);
}
for (const f of ['cena.json', 'bola/bola.json', 'bola/glifos_sdf.png']) {
  copiar(join(cenaE2, f), join(streaming, 'cena', f));
}
copiar(join(raiz, 'assets/sorteio/globo_stresa_th.glb'), join(streaming, 'cena/globo.glb'));
copiar(join(raiz, 'assets/sorteio/estudio_tv.glb'), join(streaming, 'cena/estudio.glb'));
copiar(join(raiz, 'assets/sorteio/estudio_tv_ibl.hdr'), join(streaming, 'cena/estudio_tv_ibl.hdr'));
for (const audio of ['trilha_sorteio.ogg', 'sfx_inicio.ogg', 'sfx_captura.ogg', 'sfx_conclusao.ogg']) {
  const origemAudio = join(raiz, 'assets/sorteio/audio', audio);
  copiar(origemAudio, join(streaming, 'cena/audio', audio));
}
copiar(join(bench, 'contrato/painel.json'), join(streaming, 'painel.json'));
copiar(join(raiz, 'assets/sorteio/globo_stresa.json'), join(streaming, 'cena/globo_stresa.json'));
const jslibOrigem = join(aqui, 'web/FisicaWebWorker.jslib');
if (existsSync(jslibOrigem)) {
  copiar(jslibOrigem, join(projeto, 'Assets/Plugins/WebGL/FisicaWebWorker.jslib'));
}

const ip = Object.values(networkInterfaces()).flat().find((i) => i && i.family === 'IPv4' && !i.internal)?.address ?? '127.0.0.1';
writeFileSync(join(streaming, 'servidor.txt'), `http://${ip}:8093\n`);
console.log(`assets copiados em StreamingAssets e Resources/Audio; servidor das medidas: http://${ip}:8093`);

// 2. Biblioteca nativa Rust (nucleo_nativo com C-ABI multi-globo) — necessário para Editor/Desktop.
if ((!exportarWeb && !exportarAndroid) || exportar) {
  const cargoManifest = join(bench, 'nucleo_nativo/Cargo.toml');
  execFileSync(
    'cargo',
    ['build', '--release', '--manifest-path', cargoManifest, '--target-dir', alvo],
    { stdio: 'inherit' },
  );
  copiar(
    join(alvo, 'release/libnucleo_nativo.so'),
    join(projeto, 'Assets/Plugins/Linux/x86_64/libnucleo_nativo.so'),
  );
  console.log('linux: Assets/Plugins/Linux/x86_64/libnucleo_nativo.so atualizado');
}

const editorBin = process.env.UNITY_EDITOR_BIN ?? join(homedir(), 'Unity/Hub/Editor/6000.7.0f1/Editor/Unity');

// 3. Build Linux Standalone (opcional com --exportar).
if (exportar) {
  if (!existsSync(editorBin)) {
    console.error(`Editor Unity 6000.7.0f1 não encontrado em ${editorBin}`);
    process.exit(2);
  }
  const saida = join(aqui, 'exportado/linux/e11-unity.x86_64');
  mkdirSync(dirname(saida), { recursive: true });
  const logPath = join(aqui, 'exportado/build-linux.log');
  execFileSync(
    editorBin,
    [
      '-batchmode', '-nographics', '-quit',
      '-projectPath', projeto,
      '-executeMethod', 'E11Benchmark.Editor.E11BuildTool.BuildLinuxStandalone',
      '-logFile', logPath,
    ],
    { stdio: 'inherit', env: { ...process.env, E11_BUILD_OUTPUT: saida } },
  );
  if (!existsSync(saida)) {
    console.error(`Build não gerou ${saida}. Veja ${logPath}`);
    process.exit(1);
  }
  copiar(
    join(alvo, 'release/libnucleo_nativo.so'),
    join(aqui, 'exportado/linux/e11-unity_Data/Plugins/libnucleo_nativo.so'),
  );
  console.log(`Linux: ${saida} (${(statSync(saida).size / 1048576).toFixed(1)} MiB)`);
}

// 4. Build Web (WebGPU + WebGL2) + fisica_web.wasm + fisica.worker.js (--web).
if (exportarWeb) {
  if (!existsSync(editorBin)) {
    console.error(`Editor Unity 6000.7.0f1 não encontrado em ${editorBin}`);
    process.exit(2);
  }
  const alvoWasm = join(raiz, 'target/lab-e2');
  execFileSync(
    'cargo',
    [
      'build', '--release', '--target', 'wasm32-unknown-unknown',
      '--manifest-path', join(e2Codigo, 'fisica_web/Cargo.toml'),
      '--target-dir', alvoWasm,
    ],
    { stdio: 'inherit' },
  );
  const wasmPath = join(alvoWasm, 'wasm32-unknown-unknown/release/fisica_web.wasm');

  // Confere que os casos de referência dentro do fisica_web.wasm batem com benchmark/contrato/referencia.json.
  const { casos } = JSON.parse(readFileSync(join(bench, 'contrato/referencia.json'), 'utf8'));
  const { instance } = await WebAssembly.instantiate(readFileSync(wasmPath), {});
  const w = instance.exports;
  const hex = (d) => BigInt.asUintN(64, d).toString(16).padStart(16, '0');
  const doWasm = Array.from({ length: w.referencia_quantos() }, (_, i) => ({
    semente: Number(BigInt.asUintN(64, w.referencia_semente(i))),
    digest: hex(w.referencia_esperado(i)),
  }));
  const igual = doWasm.length === casos.length && casos.every((c, i) => c.semente === doWasm[i].semente && c.digest === doWasm[i].digest);
  if (!igual) {
    console.error('fisica_web.wasm divergente de benchmark/contrato/referencia.json!');
    process.exit(1);
  }
  console.log(`fisica_web.wasm validado (${doWasm.length} casos de referência, ${(statSync(wasmPath).size / 1024).toFixed(1)} KiB)`);

  const saidaWeb = join(bench, 'servidor/web/unity');
  mkdirSync(saidaWeb, { recursive: true });
  mkdirSync(join(aqui, 'exportado'), { recursive: true });
  const logPath = join(aqui, 'exportado/build-web.log');
  execFileSync(
    editorBin,
    [
      '-batchmode', '-nographics', '-quit',
      '-buildTarget', 'WebGL',
      '-projectPath', projeto,
      '-executeMethod', 'E11Benchmark.Editor.E11BuildTool.BuildWeb',
      '-logFile', logPath,
    ],
    { stdio: 'inherit', env: { ...process.env, E11_BUILD_OUTPUT: saidaWeb } },
  );
  if (!existsSync(join(saidaWeb, 'index.html'))) {
    console.error(`Build Web não gerou ${join(saidaWeb, 'index.html')}. Veja ${logPath}`);
    process.exit(1);
  }

  // Copia worker + wasm determinísticos para a raiz do pacote web da Unity.
  copiar(join(bench, 'engines/babylon/src/fisica.worker.js'), join(saidaWeb, 'fisica.worker.js'));
  copiar(wasmPath, join(saidaWeb, 'fisica_web.wasm'));
  console.log(`Unity Web pronto em ${saidaWeb}`);
}

// 5. Build Android ARM64 (libnucleo_nativo.so + APK release IL2CPP) (--android).
if (exportarAndroid) {
  if (!existsSync(editorBin)) {
    console.error(`Editor Unity 6000.7.0f1 não encontrado em ${editorBin}`);
    process.exit(2);
  }
  const ANDROID = 'aarch64-linux-android';
  const API = 26;
  const unityNdk = join(dirname(editorBin), 'Data/PlaybackEngines/AndroidPlayer/NDK');
  const sdkNdkBase = join(process.env.ANDROID_HOME ?? join(homedir(), 'Android/Sdk'), 'ndk');
  const ndk = process.env.ANDROID_NDK_HOME
    ?? (existsSync(unityNdk) ? unityNdk : null)
    ?? (existsSync(sdkNdkBase) ? readdirSync(sdkNdkBase).sort().reverse().map((v) => join(sdkNdkBase, v))[0] : null);
  const instalados = execFileSync('rustup', ['target', 'list', '--installed'], { encoding: 'utf8' });
  if (!ndk || !instalados.includes(ANDROID)) {
    console.error(`android: falta ${!ndk ? 'o NDK' : ''}${!ndk && !instalados.includes(ANDROID) ? ' e ' : ''}${!instalados.includes(ANDROID) ? `rustup target add ${ANDROID}` : ''}`);
    process.exit(2);
  }
  const binNdk = join(ndk, 'toolchains/llvm/prebuilt/linux-x86_64/bin');
  const clang = join(binNdk, `${ANDROID}${API}-clang`);
  const cargoManifest = join(bench, 'nucleo_nativo/Cargo.toml');
  execFileSync(
    'cargo',
    ['build', '--release', '--target', ANDROID, '--manifest-path', cargoManifest, '--target-dir', alvo],
    {
      stdio: 'inherit',
      env: {
        ...process.env,
        CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER: clang,
        CC_aarch64_linux_android: clang,
        AR_aarch64_linux_android: join(binNdk, 'llvm-ar'),
      },
    },
  );
  const soAndroid = join(alvo, ANDROID, 'release/libnucleo_nativo.so');
  copiar(soAndroid, join(projeto, 'Assets/Plugins/Android/arm64-v8a/libnucleo_nativo.so'));
  console.log(`android: Assets/Plugins/Android/arm64-v8a/libnucleo_nativo.so compilado (${(statSync(soAndroid).size / 1024).toFixed(1)} KiB, NDK ${ndk})`);

  const saidaApk = join(bench, 'servidor/web/apk/e11-unity.apk');
  mkdirSync(dirname(saidaApk), { recursive: true });
  mkdirSync(join(aqui, 'exportado'), { recursive: true });
  const logPath = join(aqui, 'exportado/build-android.log');
  execFileSync(
    editorBin,
    [
      '-batchmode', '-nographics', '-quit',
      '-buildTarget', 'Android',
      '-projectPath', projeto,
      '-executeMethod', 'E11Benchmark.Editor.E11BuildTool.BuildAndroid',
      '-logFile', logPath,
    ],
    { stdio: 'inherit', env: { ...process.env, E11_BUILD_OUTPUT: saidaApk } },
  );
  if (!existsSync(saidaApk)) {
    console.error(`Build Android não gerou ${saidaApk}. Veja ${logPath}`);
    process.exit(1);
  }
  console.log(`Android APK pronto: ${saidaApk} (${(statSync(saidaApk).size / 1048576).toFixed(1)} MiB)`);
}
