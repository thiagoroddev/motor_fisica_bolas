// Benchmark de engines (E11, TASK-SPIKE-012; em benchmark/ desde a TASK-SPIKE-019): prepara o projeto da Godot.
//
// node preparar.mjs                 copia os assets do E2 e o painel.json para o projeto, compila a
//                                   extensão para Linux e importa o projeto
// node preparar.mjs --android       também a extensão para Android (alvo do rustup e NDK)
// node preparar.mjs --web           também a extensão para Web (wasm32-unknown-emscripten + pthreads)
// node preparar.mjs --exportar      exporta Linux (e Android / Web, conforme as flags) nos caminhos do engines.json
//
// Os assets, as bibliotecas e as exportações não são versionados: este script os refaz.
import { execFileSync } from 'node:child_process';
import { copyFileSync, cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { homedir, networkInterfaces } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const bench = resolve(aqui, '../..');
const raiz = resolve(bench, '..');
const alvo = join(raiz, 'target/lab-nativo');
const projeto = join(aqui, 'projeto');
// A cena (glb, cena.json, bola) ainda vem do laboratório do E2, que a gera a partir dos assets do produto.
const cenaE2 = join(raiz, '.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena');
const ANDROID = 'aarch64-linux-android';
const WEB = 'wasm32-unknown-emscripten';
const API = 26;
const args = process.argv.slice(2);
const comAndroid = args.includes('--android');
const comWeb = args.includes('--web');
const exportar = args.includes('--exportar');

const copiar = (de, para) => {
  mkdirSync(dirname(para), { recursive: true });
  copyFileSync(de, para);
};

// 1. Assets do produto (globo_stresa_th.glb enxuto da TASK-REF-008, estudio_tv.glb maior da TASK-RF-059)
//    e metadados da cena/bola do E2 (cena.json, bola.json, glifos_sdf.png).
if (!existsSync(join(cenaE2, 'cena.json'))) {
  console.error(`falta a cena do E2 em ${cenaE2}: rode o preparar.mjs do E2 (cena/) antes`);
  process.exit(2);
}
for (const f of ['cena.json', 'bola/bola.json', 'bola/glifos_sdf.png']) {
  copiar(join(cenaE2, f), join(projeto, 'cena', f));
}
copiar(join(raiz, 'assets/sorteio/globo_stresa_th.glb'), join(projeto, 'cena/globo.glb'));
copiar(join(raiz, 'assets/sorteio/estudio_tv.glb'), join(projeto, 'cena/estudio.glb'));
copiar(join(raiz, 'assets/sorteio/estudio_tv_ibl.hdr'), join(projeto, 'cena/estudio_tv_ibl.hdr'));
for (const audio of ['trilha_sorteio.ogg', 'sfx_inicio.ogg', 'sfx_captura.ogg', 'sfx_conclusao.ogg']) {
  copiar(join(raiz, 'assets/sorteio/audio', audio), join(projeto, 'cena/audio', audio));
}
copiar(join(bench, 'contrato/painel.json'), join(projeto, 'painel.json'));
// A configuração do globo que o nucleo_nativo embute: o registro lê dela o passo (hz e subpassos).
copiar(join(raiz, 'assets/sorteio/globo_stresa.json'), join(projeto, 'cena/globo_stresa.json'));
// Os glifos SDF são dado, não imagem: sem compressão com perda e sem mipmap (bola.json → glifos).
copiar(join(aqui, 'glifos_sdf.png.import'), join(projeto, 'cena/bola/glifos_sdf.png.import'));

// Endereço do servir.mjs para o envio das medidas: o IP desta máquina na rede local (o celular manda
// para ele). Editável no painel.
const ip = Object.values(networkInterfaces()).flat().find((i) => i && i.family === 'IPv4' && !i.internal)?.address ?? '127.0.0.1';
writeFileSync(join(projeto, 'servidor.txt'), `http://${ip}:8093\n`);
console.log(`assets copiados; servidor das medidas: http://${ip}:8093`);

// 2. A extensão.
const extensaoCargo = join(aqui, 'extensao/Cargo.toml');
const cargo = (extra, env = {}, sub = ['build', '--release']) => execFileSync(
  'cargo', [...sub, '--manifest-path', extensaoCargo, '--target-dir', alvo, ...extra],
  { stdio: 'inherit', env: { ...process.env, ...env } },
);
cargo([]);
copiar(join(alvo, 'release/libfisica_godot.so'), join(projeto, 'bin/linux/libfisica_godot.so'));

if (comAndroid) {
  const pasta = join(process.env.ANDROID_HOME ?? join(homedir(), 'Android/Sdk'), 'ndk');
  const ndk = process.env.ANDROID_NDK_HOME ?? (existsSync(pasta) ? readdirSync(pasta).sort().reverse().map((v) => join(pasta, v))[0] : null);
  const instalados = execFileSync('rustup', ['target', 'list', '--installed'], { encoding: 'utf8' });
  if (!ndk || !instalados.includes(ANDROID)) {
    console.error(`android: falta ${!ndk ? 'o NDK (~/Android/Sdk/ndk/<versão>)' : ''}${!ndk && !instalados.includes(ANDROID) ? ' e ' : ''}${!instalados.includes(ANDROID) ? `o alvo: rustup target add ${ANDROID}` : ''}`);
    process.exit(2);
  }
  const bin = join(ndk, 'toolchains/llvm/prebuilt/linux-x86_64/bin');
  cargo(['--target', ANDROID], {
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER: join(bin, `${ANDROID}${API}-clang`),
    // O gdext procura o clang e o ar do NDK pelo cc-rs.
    CC_aarch64_linux_android: join(bin, `${ANDROID}${API}-clang`),
    AR_aarch64_linux_android: join(bin, 'llvm-ar'),
  });
  copiar(join(alvo, ANDROID, 'release/libfisica_godot.so'), join(projeto, 'bin/android/libfisica_godot.so'));
  console.log(`android: extensão com o NDK ${ndk}`);
}

if (comWeb) {
  const emBase = process.env.EMSDK_HOME ?? (() => {
    for (const base of [join(homedir(), 'Programas/Unity/Hub/Editor'), join(homedir(), 'Unity/Hub/Editor')]) {
      if (!existsSync(base)) continue;
      for (const ver of readdirSync(base).sort().reverse()) {
        const cand = join(base, ver, 'Editor/Data/PlaybackEngines/WebGLSupport/BuildTools/Emscripten');
        if (existsSync(join(cand, 'emscripten/emcc'))) return cand;
      }
    }
    return null;
  })();
  const envWeb = { ...process.env };
  if (emBase && !process.env.EM_CONFIG) {
    const cfg = join(alvo, 'emscripten.cfg');
    const emCache = join(alvo, 'emcache');
    mkdirSync(emCache, { recursive: true });
    writeFileSync(cfg, [
      `EMSCRIPTEN_ROOT = '${emBase}/emscripten'`,
      `LLVM_ROOT = '${emBase}/llvm'`,
      `BINARYEN_ROOT = '${emBase}/binaryen'`,
      `NODE_JS = '${emBase}/node/node'`,
      `PYTHON = '/usr/bin/python3'`,
      `FROZEN_CACHE = False`,
      `EM_CACHE = '${emCache}'`,
      '',
    ].join('\n'));
    envWeb.EM_CONFIG = cfg;
    envWeb.EM_CACHE = emCache;
    envWeb.PATH = `${emBase}/emscripten:${emBase}/llvm:${emBase}/node:${envWeb.PATH ?? ''}`;
  }
  const toolchains = execFileSync('rustup', ['toolchain', 'list'], { encoding: 'utf8' });
  if (!toolchains.includes('nightly')) {
    console.error('web: falta toolchain nightly com rust-src: rustup toolchain install nightly --profile minimal --component rust-src --target wasm32-unknown-emscripten');
    process.exit(2);
  }
  const cargoHome = process.env.CARGO_HOME ?? join(homedir(), '.cargo');
  const regSrc = join(cargoHome, 'registry/src');
  const acharGodotCore = () => {
    if (!existsSync(regSrc)) return null;
    for (const idx of readdirSync(regSrc)) {
      const cand = join(regSrc, idx, 'godot-core-0.5.6');
      if (existsSync(join(cand, 'Cargo.toml'))) return cand;
    }
    return null;
  };
  let gcSrc = acharGodotCore();
  if (!gcSrc) {
    execFileSync('cargo', ['fetch', '--manifest-path', extensaoCargo], { stdio: 'inherit', env: envWeb });
    gcSrc = acharGodotCore();
  }
  if (!gcSrc) throw new Error('web: godot-core-0.5.6 não encontrado no cache do Cargo');
  const patchDir = join(alvo, 'patch-godot-core');
  const rvPatch = join(patchDir, 'src/builtin/variant/rust_variant.rs');
  if (!existsSync(rvPatch) || !readFileSync(rvPatch, 'utf8').includes('feature = "variant-ffi-marshal"')) {
    rmSync(patchDir, { recursive: true, force: true });
    cpSync(gcSrc, patchDir, { recursive: true });
    let rv = readFileSync(rvPatch, 'utf8');
    rv = rv.replace('const _: () = {', '#[cfg(not(feature = "variant-ffi-marshal"))]\nconst _: () = {');
    rv = rv.replace(
      '#[repr(C, align(8))]\npub struct RustVariant {',
      '#[cfg_attr(not(feature = "variant-ffi-marshal"), repr(C, align(8)))]\n#[cfg_attr(feature = "variant-ffi-marshal", repr(C))]\npub struct RustVariant {',
    );
    writeFileSync(rvPatch, rv);
  }
  const lockWeb = join(alvo, 'Cargo.lock.web');
  if (!existsSync(lockWeb)) copyFileSync(join(aqui, 'extensao/Cargo.lock'), lockWeb);
  const rustflags = '-C target-feature=+atomics,+bulk-memory,+mutable-globals -C link-args=-pthread -C link-args=-sSIDE_MODULE=2';
  envWeb.RUSTFLAGS = process.env.RUSTFLAGS ? `${process.env.RUSTFLAGS} ${rustflags}` : rustflags;
  cargo([
    '-Z', 'unstable-options',
    '-Z', `lockfile-path=${lockWeb}`,
    '-Zbuild-std=std,panic_abort',
    '--target', WEB,
    '--config', `patch.crates-io.godot-core.path="${patchDir}"`,
  ], envWeb, ['+nightly', 'build', '--release']);
  copiar(join(alvo, WEB, 'release/fisica_godot.wasm'), join(projeto, 'bin/web/libfisica_godot.wasm'));
  console.log(`web: extensão wasm32 (${emBase ? `Emscripten ${emBase}` : 'emcc do ambiente'})`);
}

// 3. Importa (gera .godot/ e os recursos importados).
execFileSync('godot', ['--headless', '--path', projeto, '--import'], { stdio: 'inherit' });

// 4. Exporta.
if (exportar) {
  const exportados = [['Linux', join(aqui, 'exportado/linux/e11-godot.x86_64')]];
  if (comAndroid) exportados.push(['Android', join(bench, 'servidor/web/apk/e11-godot.apk')]);
  if (comWeb) exportados.push(['Web', join(bench, 'servidor/web/godot/index.html')]);
  // O APK sai em modo RELEASE (--export-release, sem overhead do template debug da Godot),
  // assinado localmente com godot/chave/debug.keystore (não versionada; aceita instalação via ADB/sideload).
  const chave = join(aqui, 'chave/debug.keystore');
  const envAndroid = {
    ...process.env,
    GODOT_ANDROID_KEYSTORE_DEBUG_PATH: chave,
    GODOT_ANDROID_KEYSTORE_DEBUG_USER: 'androiddebugkey',
    GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD: 'android',
    GODOT_ANDROID_KEYSTORE_RELEASE_PATH: chave,
    GODOT_ANDROID_KEYSTORE_RELEASE_USER: 'androiddebugkey',
    GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD: 'android',
  };
  if (comAndroid && !existsSync(chave)) {
    const config = join(homedir(), '.config/godot/editor_settings-4.8.tres');
    const java = (existsSync(config) && /java_sdk_path = "([^"]+)"/.exec(readFileSync(config, 'utf8'))?.[1]) || process.env.JAVA_HOME;
    if (!java) throw new Error('android: falta o JDK 17 (export/android/java_sdk_path na Godot ou JAVA_HOME)');
    mkdirSync(dirname(chave), { recursive: true });
    execFileSync(join(java, 'bin/keytool'), ['-genkeypair', '-keystore', chave, '-storepass', 'android', '-keypass', 'android',
      '-alias', 'androiddebugkey', '-dname', 'CN=Android Debug,O=Android,C=US', '-keyalg', 'RSA', '-keysize', '2048', '-validity', '10000'], { stdio: 'inherit' });
  }
  for (const [preset, saida] of exportados) {
    mkdirSync(dirname(saida), { recursive: true });
    execFileSync('godot', ['--headless', '--path', projeto, '--export-release', preset, saida], { stdio: 'inherit', env: envAndroid });
    console.log(`${preset}: ${saida} (${(statSync(saida).size / 1048576).toFixed(1)} MiB)`);
  }
}
