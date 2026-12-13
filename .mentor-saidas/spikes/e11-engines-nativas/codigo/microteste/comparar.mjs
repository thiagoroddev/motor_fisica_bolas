// Laboratório do E11 · F1 (TASK-SPIKE-011): compila e roda o microteste em Rust, C++ e C#, compara as
// somas bit a bit e os ns por par. Cada linguagem roda 3 vezes; o tempo é o da melhor rodada.
//
// node comparar.mjs [passos]     (sem passos: o da entrada.json)
// Saída: tabela no terminal e ../../saida/microteste-<data>.json
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';
import { cpus } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const raiz = resolve(aqui, '../../../../..');
const alvo = join(raiz, 'target/lab-nativo');
const entrada = join(aqui, 'entrada.json');
const passos = process.argv[2] ? [process.argv[2]] : [];
const RODADAS = 3;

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

const pasta = join(aqui, '../../saida');
mkdirSync(pasta, { recursive: true });
const arquivo = join(pasta, `microteste-${new Date().toISOString().replace(/[:.]/g, '-')}.json`);
writeFileSync(arquivo, JSON.stringify({ tarefa: 'TASK-SPIKE-011', cpu: cpus()[0].model, rodadas: RODADAS, resultados }, null, 2));
console.log(`\n${todosIguais ? 'Somas iguais bit a bit.' : 'SOMAS DIFERENTES.'} Gravado em ${arquivo}`);
process.exit(todosIguais ? 0 : 1);
