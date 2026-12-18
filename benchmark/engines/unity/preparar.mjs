// Benchmark de engines (E11, TASK-SPIKE-025): prepara e compila o projeto Unity 6.7 URP.
//
// node preparar.mjs                 compila libnucleo_nativo.so (Linux) e copia assets/JSONs para StreamingAssets
// node preparar.mjs --exportar      também gera o Player Linux Standalone em benchmark/engines/unity/exportado/linux/
//
// Assets copiados, plugins compilados e exportações ficam no .gitignore: este script os refaz.
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, statSync, writeFileSync } from 'node:fs';
import { homedir, networkInterfaces } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const bench = resolve(aqui, '../..');
const raiz = resolve(bench, '..');
const alvo = join(raiz, 'target/lab-nativo');
const projeto = join(aqui, 'projeto');
const streaming = join(projeto, 'Assets/StreamingAssets');
const cenaE2 = join(raiz, '.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena');
const args = process.argv.slice(2);
const exportar = args.includes('--exportar');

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
  copiar(join(raiz, 'assets/sorteio/audio', audio), join(streaming, 'cena/audio', audio));
}
copiar(join(bench, 'contrato/painel.json'), join(streaming, 'painel.json'));
copiar(join(raiz, 'assets/sorteio/globo_stresa.json'), join(streaming, 'cena/globo_stresa.json'));

const ip = Object.values(networkInterfaces()).flat().find((i) => i && i.family === 'IPv4' && !i.internal)?.address ?? '127.0.0.1';
writeFileSync(join(streaming, 'servidor.txt'), `http://${ip}:8093\n`);
console.log(`assets copiados em StreamingAssets; servidor das medidas: http://${ip}:8093`);

// 2. Biblioteca nativa Rust (nucleo_nativo com C-ABI multi-globo).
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

// 3. Build Linux Standalone (opcional com --exportar).
if (exportar) {
  const editorBin = process.env.UNITY_EDITOR_BIN ?? join(homedir(), 'Unity/Hub/Editor/6000.7.0f1/Editor/Unity');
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
  // Garante libnucleo_nativo.so em Plugins/ do Player Linux exportado.
  copiar(
    join(alvo, 'release/libnucleo_nativo.so'),
    join(aqui, 'exportado/linux/e11-unity_Data/Plugins/libnucleo_nativo.so'),
  );
  console.log(`Linux: ${saida} (${(statSync(saida).size / 1048576).toFixed(1)} MiB)`);
}
