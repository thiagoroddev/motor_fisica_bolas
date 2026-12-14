// Benchmark de engines (E11, TASK-SPIKE-011; em benchmark/ desde a TASK-SPIKE-019): compila o nucleo_nativo.
//
// node construir.mjs            Linux x86_64: libnucleo_nativo.so e .a em target/lab-nativo/release
// node construir.mjs --android  também aarch64-linux-android (precisa do alvo do rustup e do NDK)
//
// Sem o NDK, não falha em silêncio: diz o que falta e o roteiro de instalação.
import { execFileSync } from 'node:child_process';
import { existsSync, readdirSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '..');
const alvo = join(raiz, 'target/lab-nativo');
const manifesto = join(aqui, 'nucleo_nativo/Cargo.toml');
const ANDROID = 'aarch64-linux-android';
const API = 26; // Android 8.0, o mínimo das três engines

const cargo = (args, env = {}) =>
  execFileSync('cargo', ['build', '--release', '--lib', '--manifest-path', manifesto, '--target-dir', alvo,
    // O perfil de um membro do workspace é ignorado: o de release do núcleo nativo vem daqui.
    '--config', 'profile.release.lto=true', '--config', 'profile.release.codegen-units=1', '--config', 'profile.release.panic="abort"', ...args],
    { stdio: 'inherit', env: { ...process.env, ...env } });
const tamanho = (f) => (existsSync(f) ? `${(statSync(f).size / 1024).toFixed(0)} KiB` : 'não gerado');

cargo([]);
for (const f of ['libnucleo_nativo.so', 'libnucleo_nativo.a']) console.log(`linux: ${f} ${tamanho(join(alvo, 'release', f))}`);

if (!process.argv.includes('--android')) process.exit(0);

const alvosInstalados = execFileSync('rustup', ['target', 'list', '--installed'], { encoding: 'utf8' });
const ndk = [process.env.ANDROID_NDK_HOME, process.env.ANDROID_NDK_ROOT,
  ...(() => {
    const pasta = join(process.env.ANDROID_HOME ?? join(homedir(), 'Android/Sdk'), 'ndk');
    return existsSync(pasta) ? readdirSync(pasta).sort().reverse().map((v) => join(pasta, v)) : [];
  })()].find((p) => p && existsSync(p));

const faltam = [];
if (!alvosInstalados.includes(ANDROID)) faltam.push(`o alvo do Rust: rustup target add ${ANDROID}`);
if (!ndk) faltam.push('o NDK do Android (ANDROID_NDK_HOME ou ~/Android/Sdk/ndk/<versão>)');
if (faltam.length) {
  console.log(`\nandroid: não compilado. Falta:\n${faltam.map((f) => `  - ${f}`).join('\n')}`);
  console.log(`
Roteiro de instalação (uma vez, pela conta do mantenedor):
  1. Android Studio (ou só as command-line tools) com o SDK Manager:
       platform-tools, uma plataforma Android 15 (API 35) e o NDK (Side by side).
     O JDK 17 vem com o Android Studio (Godot e Unreal pedem 17).
  2. rustup target add ${ANDROID}
  3. export ANDROID_HOME=~/Android/Sdk  e  export ANDROID_NDK_HOME=~/Android/Sdk/ndk/<versão>
  4. node construir.mjs --android
A Unity instala SDK, NDK e JDK próprios pelo módulo Android do Hub; a versão do NDK que o Unreal pede
é conferida na F4.`);
  process.exit(2);
}

const linker = join(ndk, `toolchains/llvm/prebuilt/linux-x86_64/bin/${ANDROID}${API}-clang`);
cargo(['--target', ANDROID], { CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER: linker });
for (const f of ['libnucleo_nativo.so', 'libnucleo_nativo.a']) console.log(`android: ${f} ${tamanho(join(alvo, ANDROID, 'release', f))}`);
