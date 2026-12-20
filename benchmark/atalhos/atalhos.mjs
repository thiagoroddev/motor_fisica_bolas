// Benchmark de engines (E11, TASK-SPIKE-011; em benchmark/atalhos/ desde a TASK-SPIKE-019): um atalho .desktop por engine e por preset, para abrir com um
// clique no gerenciador de arquivos. Só cria os das engines que já exportaram para o desktop.
// node atalhos.mjs   ->  atalhos/e11-<engine>-<preset>.desktop
import { chmodSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const { engines } = JSON.parse(readFileSync(join(aqui, '../servidor/web/engines.json'), 'utf8'));
const { presets } = JSON.parse(readFileSync(join(aqui, '../contrato/painel.json'), 'utf8'));
const pasta = aqui;
mkdirSync(pasta, { recursive: true });

let criados = 0;
for (const e of engines) {
  // Engine só web (o Babylon): desktop é null no engines.json.
  if (!e.desktop) {
    console.log(`${e.id}: sem executável de desktop`);
    continue;
  }
  const exe = join(aqui, '..', e.desktop);
  if (!existsSync(exe)) {
    console.log(`${e.id}: ainda não exportado (${e.desktop})`);
    continue;
  }
  for (const [id, p] of Object.entries(presets)) {
    const arquivo = join(pasta, `e11-${e.id}-${id}.desktop`);
    writeFileSync(arquivo, [
      '[Desktop Entry]',
      'Type=Application',
      `Name=E11 · ${e.nome} · ${p.rotulo}`,
      `Exec="${exe}" --preset=${id}`,
      `Path=${dirname(exe)}`,
      'Terminal=false',
      '',
    ].join('\n'));
    chmodSync(arquivo, 0o755);
    criados++;
  }
}
console.log(`${criados} atalho(s) em ${pasta}`);
