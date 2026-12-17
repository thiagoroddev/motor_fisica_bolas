// Benchmark de engines (E11, TASK-SPIKE-012; em benchmark/ desde a TASK-SPIKE-019): prepara o projeto da Godot.
//
// node preparar.mjs                 copia os assets do E2 e o painel.json para o projeto, compila a
//                                   extensão para Linux e importa o projeto
// node preparar.mjs --android       também a extensão para Android (alvo do rustup e NDK)
// node preparar.mjs --exportar      exporta Linux (e Android, com --android) nos caminhos do engines.json
//
// Os assets, as bibliotecas e as exportações não são versionados: este script os refaz.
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
// A cena (glb, cena.json, bola) ainda vem do laboratório do E2, que a gera a partir dos assets do produto.
const cenaE2 = join(raiz, '.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena');
const ANDROID = 'aarch64-linux-android';
const API = 26;
const args = process.argv.slice(2);
const comAndroid = args.includes('--android');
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
const cargo = (extra, env = {}) => execFileSync('cargo', ['build', '--release', '--manifest-path', join(aqui, 'extensao/Cargo.toml'), '--target-dir', alvo, ...extra],
  { stdio: 'inherit', env: { ...process.env, ...env } });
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

// 3. Importa (gera .godot/ e os recursos importados).
execFileSync('godot', ['--headless', '--path', projeto, '--import'], { stdio: 'inherit' });

// 4. Exporta.
if (exportar) {
  const exportados = [['Linux', join(aqui, 'exportado/linux/e11-godot.x86_64')]];
  if (comAndroid) exportados.push(['Android', join(bench, 'servidor/web/apk/e11-godot.apk')]);
  // O APK de teste sai em modo depuração, assinado com a chave local godot/chave/debug.keystore
  // (não versionada; criada aqui com o keytool do JDK das configurações da Godot ou do JAVA_HOME).
  const chave = join(aqui, 'chave/debug.keystore');
  const envAndroid = { ...process.env, GODOT_ANDROID_KEYSTORE_DEBUG_PATH: chave,
    GODOT_ANDROID_KEYSTORE_DEBUG_USER: 'androiddebugkey', GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD: 'android' };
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
    const modo = preset === 'Android' ? '--export-debug' : '--export-release';
    execFileSync('godot', ['--headless', '--path', projeto, modo, preset, saida], { stdio: 'inherit', env: envAndroid });
    console.log(`${preset}: ${saida} (${(statSync(saida).size / 1048576).toFixed(1)} MiB)`);
  }
}
