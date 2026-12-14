// Benchmark de engines (E11 · F1, TASK-SPIKE-011; em benchmark/microteste/ desde a TASK-SPIKE-019): compila e roda o microteste em Rust, C++ e C#, compara as
// somas bit a bit e os ns por par. Cada linguagem roda 3 vezes; o tempo é o da melhor rodada.
// F2a (TASK-SPIKE-012): o GDScript entra com PASSOS_GDSCRIPT passos (é interpretado: os 100 mil passos
// levariam minutos), comparado com o Rust rodado no mesmo número de passos.
//
// node comparar.mjs [passos]     (sem passos: o da entrada.json)
// Saída: tabela no terminal e ../../saida/microteste-<data>.json
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { cpus } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '../..');
const alvo = join(raiz, 'target/lab-nativo');
const entrada = join(aqui, 'entrada.json');
const passos = process.argv[2] ? [process.argv[2]] : [];
const RODADAS = 3;
const PASSOS_GDSCRIPT = '5000';
const entradaF64 = join(aqui, 'entrada.f64');

const rodar = (cmd, args, opcoes = {}) => execFileSync(cmd, args, { encoding: 'utf8', ...opcoes });
mkdirSync(alvo, { recursive: true });

console.log('compilando...');
rodar('cargo', ['build', '--release', '-q', '--manifest-path', join(aqui, 'rust/Cargo.toml'), '--target-dir', alvo]);
const cpp = join(alvo, 'microteste_cpp');
rodar('g++', ['-O2', '-std=c++17', '-ffp-contract=off', join(aqui, 'cpp/microteste.cpp'), '-o', cpp]);
const saidaCs = join(alvo, 'microteste_cs');
rodar('dotnet', ['build', join(aqui, 'csharp/Microteste.csproj'), '-c', 'Release', '-o', saidaCs, '-v', 'q', '-nologo',
  `-p:BaseIntermediateOutputPath=${join(alvo, 'microteste_cs_obj')}/`]);

const versoes = {
  rust: rodar('rustc', ['--version']).trim(),
  cpp: rodar('g++', ['--version']).split('\n')[0],
  csharp: `.NET ${rodar('dotnet', ['--version']).trim()}`,
  gdscript: `Godot ${rodar('godot', ['--version']).trim().split('\n').pop()}`,
};
const programas = {
  rust: [join(alvo, 'release/microteste'), []],
  cpp: [cpp, []],
  csharp: ['dotnet', [join(saidaCs, 'Microteste.dll')]],
};

const ler = (linha) => Object.fromEntries(linha.trim().split(' ').map((par) => par.split('=')));
const resultados = {};
for (const [nome, [cmd, pre]] of Object.entries(programas)) {
  const rodadas = [];
  for (let r = 0; r < RODADAS; r++) rodadas.push(ler(rodar(cmd, [...pre, entrada, ...passos])));
  const melhor = rodadas.reduce((a, b) => (Number(b.tempo_s) < Number(a.tempo_s) ? b : a));
  resultados[nome] = { ...melhor, versao: versoes[nome], tempos_s: rodadas.map((x) => Number(x.tempo_s)) };
}

// GDScript: o mesmo número de passos no Rust e no GDScript (a soma depende dos passos).
const melhorDe = (cmd, args) => {
  const rodadas = [];
  for (let r = 0; r < RODADAS; r++) {
    const linha = rodar(cmd, args, { stdio: ['ignore', 'pipe', 'ignore'] }).split('\n').find((l) => l.startsWith('linguagem='));
    rodadas.push(ler(linha));
  }
  const melhor = rodadas.reduce((a, b) => (Number(b.tempo_s) < Number(a.tempo_s) ? b : a));
  return { ...melhor, tempos_s: rodadas.map((x) => Number(x.tempo_s)) };
};
const rustCurto = { ...melhorDe(join(alvo, 'release/microteste'), [entrada, PASSOS_GDSCRIPT]), versao: versoes.rust };
const gd = { ...melhorDe('godot', ['--headless', '--script', join(aqui, 'gdscript/microteste.gd'), '--', entradaF64, PASSOS_GDSCRIPT]), versao: versoes.gdscript };
gd.razao_rust = Number(gd.tempo_s) / Number(rustCurto.tempo_s);
gd.igual_ao_rust = gd.bits === rustCurto.bits && gd.contatos === rustCurto.contatos;

const ref = resultados.rust;
console.log(`\n${'linguagem'.padEnd(10)}${'bits da soma'.padEnd(20)}${'contatos'.padEnd(11)}${'melhor (s)'.padEnd(12)}${'ns/par'.padEnd(9)}x Rust  igual`);
let todosIguais = true;
for (const [nome, r] of Object.entries(resultados)) {
  const igual = r.bits === ref.bits && r.contatos === ref.contatos;
  todosIguais &&= igual;
  r.razao_rust = Number(r.tempo_s) / Number(ref.tempo_s);
  r.igual_ao_rust = igual;
  console.log(`${nome.padEnd(10)}${r.bits.padEnd(20)}${r.contatos.padEnd(11)}${r.tempo_s.padEnd(12)}${r.ns_por_par.padEnd(9)}${r.razao_rust.toFixed(2).padEnd(7)}${igual ? 'sim' : 'NÃO'}`);
}

console.log(`\nGDScript com ${PASSOS_GDSCRIPT} passos (Rust no mesmo número de passos):`);
console.log(`rust      ${rustCurto.bits.padEnd(20)}${rustCurto.contatos.padEnd(11)}${rustCurto.tempo_s.padEnd(12)}${rustCurto.ns_por_par.padEnd(9)}1.00`);
console.log(`gdscript  ${gd.bits.padEnd(20)}${gd.contatos.padEnd(11)}${gd.tempo_s.padEnd(12)}${gd.ns_por_par.padEnd(9)}${gd.razao_rust.toFixed(1).padEnd(7)}${gd.igual_ao_rust ? 'sim' : 'NÃO'}`);
todosIguais &&= gd.igual_ao_rust;
resultados.gdscript = { ...gd, rust_mesmos_passos: rustCurto };

const pasta = join(aqui, 'saida');
mkdirSync(pasta, { recursive: true });
const arquivo = join(pasta, `microteste-${new Date().toISOString().replace(/[:.]/g, '-')}.json`);
writeFileSync(arquivo, JSON.stringify({ tarefa: 'TASK-SPIKE-012', cpu: cpus()[0].model, rodadas: RODADAS, resultados }, null, 2));
console.log(`\n${todosIguais ? 'Somas iguais bit a bit.' : 'SOMAS DIFERENTES.'} Gravado em ${arquivo}`);
process.exit(todosIguais ? 0 : 1);
