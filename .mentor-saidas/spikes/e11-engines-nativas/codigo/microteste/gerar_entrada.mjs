// Laboratório do E11 · F1 (TASK-SPIKE-011): gera a entrada fixa do microteste de linguagem.
//
// O microteste é o passo de contato entre bolas do núcleo, simplificado e igual em todas as linguagens:
// 60 bolas caem numa caixa aberta; cada par em contato leva a lei normal do núcleo (Hertz n = 1,5 com o
// amassamento 1 + 1,6 s + 4,5 s², ball_contact::PairSpring), amortecimento Hunt-Crossley e atrito
// tangencial de Coulomb regularizado; as paredes usam a mesma lei; Euler semi-implícito.
//
// Formato de entrada.json (cada linguagem lê os números em ordem, sem biblioteca de JSON):
//   parametros: [n, passos, dt, raio, massa, k_par, a_amassamento, alfa, mu, c_t, g, k_parede, meia]
//   bolas: n × [x, y, z, vx, vy, vz]
// Os números saem na forma mais curta que volta ao mesmo f64 (JSON.stringify), e Rust, C++ e C# leem
// com arredondamento correto: a entrada é bit a bit a mesma. O GDScript lê entrada.f64 (ver abaixo).
//
// node gerar_entrada.mjs
import { writeFileSync } from 'node:fs';

const N = 60;
const PARAMETROS = {
  n: N,
  passos: 100000,
  dt: 2e-5, // s
  raio: 0.0225, // m
  massa: 0.0045, // kg
  k_par: 2e7, // N/m^1,5 (duas bolas iguais: k da bola / 2^1,5)
  a_amassamento: 1 / 0.045, // 1/m (fração² / R somada nas duas bolas iguais)
  alfa: 0.4, // s/m, Hunt-Crossley
  mu: 0.3,
  c_t: 5, // N·s/m, regularização do atrito
  g: 9.81, // m/s²
  k_parede: 5.6e7, // N/m^1,5
  meia: 0.12, // m, meia largura da caixa (o chão é y = 0)
};

// Gerador congruente fixo: a entrada não depende do Math.random.
let estado = 20261213n;
function aleatorio() {
  estado = (estado * 6364136223846793005n + 1442695040888963407n) & 0xffffffffffffffffn;
  return Number(estado >> 11n) / 2 ** 53;
}

const bolas = [];
const passo = 0.048;
for (let i = 0; i < N; i++) {
  const camada = Math.floor(i / 25);
  const k = i % 25;
  const x = -0.096 + (k % 5) * passo + (aleatorio() - 0.5) * 0.002;
  const z = -0.096 + Math.floor(k / 5) * passo + (aleatorio() - 0.5) * 0.002;
  const y = 0.03 + camada * 0.06 + aleatorio() * 0.01;
  const v = () => (aleatorio() - 0.5) * 1.0;
  bolas.push([x, y, z, v(), v(), v()]);
}

const linhas = [
  '{',
  `  "parametros": ${JSON.stringify(Object.values(PARAMETROS))},`,
  '  "bolas": [',
  bolas.map((b) => `    ${JSON.stringify(b)}`).join(',\n'),
  '  ]',
  '}',
];
writeFileSync(new URL('./entrada.json', import.meta.url), linhas.join('\n') + '\n');
// Os mesmos números em f64 little-endian, na mesma ordem, para o GDScript (F2a): o String.to_float da
// Godot 4.8 não arredonda certo (erra até ~90 ulps em números longos), então o porte em GDScript lê os
// bits prontos em vez do texto.
const todos = [...Object.values(PARAMETROS), ...bolas.flat()];
writeFileSync(new URL('./entrada.f64', import.meta.url), new Uint8Array(new Float64Array(todos).buffer));
console.log(`entrada.json e entrada.f64: ${N} bolas, ${PARAMETROS.passos} passos de ${PARAMETROS.dt} s`);
