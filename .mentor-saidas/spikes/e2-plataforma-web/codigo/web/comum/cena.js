// Laboratório do E2 (TASK-SPIKE-007): leitura do cena.json v1 neutra de engine, comum à F3b
// (Babylon.js) e à F3c (Three.js). É o mesmo que o candidato Bevy da F3a faz em Rust
// (bevy/src/lib.rs: papel_do_nome e aplicar_quadro), para as duas páginas JS lerem o contrato igual.
//
// Referencial: o do glTF e do quadro v1 (destro, Y para cima, metros). Quaternions em [x, y, z, w].
// Posições de nó são locais ao pai, como no .glb.

// ---------------------------------------------------------------------------------------------
// Tema (cena.json → tema)
// ---------------------------------------------------------------------------------------------

/**
 * Papel de um nó pela primeira regra do tema que casar (`igual_a`, `comeca_com`), descontadas as
 * exceções `exceto_se_<prefixo>_contem` e `exceto_se_<prefixo>_termina_com`.
 * @returns {string | null}
 */
export function papelDoNome(regras, nome) {
  if (!nome) return null;
  for (const r of regras ?? []) {
    const casa = (r.igual_a ?? []).some((s) => nome === s) || (r.comeca_com ?? []).some((s) => nome.startsWith(s));
    if (!casa) continue;
    let excluida = false;
    for (const [chave, valores] of Object.entries(r)) {
      if (!chave.startsWith('exceto_se_')) continue;
      const resto = chave.slice('exceto_se_'.length);
      if (resto.endsWith('_contem')) {
        const prefixo = resto.slice(0, -'_contem'.length);
        excluida ||= nome.startsWith(prefixo) && valores.some((s) => nome.includes(s));
      } else if (resto.endsWith('_termina_com')) {
        const prefixo = resto.slice(0, -'_termina_com'.length);
        excluida ||= nome.startsWith(prefixo) && valores.some((s) => nome.endsWith(s));
      }
    }
    if (!excluida) return r.papel;
  }
  return null;
}

/** Papel da malha: o do próprio nome ou, se não casar, o do nome do pai (como na F3a). */
export function papelDaMalha(cena, nome, nomeDoPai) {
  const regras = cena.tema?.regras;
  return papelDoNome(regras, nome) ?? papelDoNome(regras, nomeDoPai);
}

// ---------------------------------------------------------------------------------------------
// Animação (cena.json → animacao) a partir do quadro de estado v1
// ---------------------------------------------------------------------------------------------

/** Nós que o quadro v1 move. As travas ficam paradas: travas_abertas não está no quadro v1. */
export const NOS_ANIMADOS = [
  'roda_de_pas',
  'agitador',
  'catraca_rotativa',
  'pino_trava',
  'pistao_catraca_corpo',
  'pistao_catraca_haste',
  'pistao_catraca_mola',
];

/** Primeiro índice das bolas no quadro v1; 7 valores por bola (px, py, pz, qx, qy, qz, qw). */
export const QUADRO_BOLAS = 14;
export const BOLAS = 60;

/** Constantes de uma peça (animacao.pecas[*].constantes), pelo nome do nó. */
export function constantes(cena, no) {
  for (const p of cena.animacao?.pecas ?? []) {
    const nos = Array.isArray(p.no) ? p.no : [p.no];
    if (nos.includes(no)) return p.constantes ?? {};
  }
  return {};
}

/**
 * Pose local de cada peça animada no quadro `q`.
 * @param {object} cena o cena.json
 * @param {ArrayLike<number>} q o quadro v1
 * @param {Record<string, {posicao: number[], rotacao: number[], escala: number[]}>} originais a
 *   pose de cada nó como veio do .glb
 * @returns {Record<string, {posicao: number[], rotacao: number[], escala: number[]}>} só os nós de
 *   `originais` que o quadro move
 */
export function poseDasPecas(cena, q, originais) {
  const pino = constantes(cena, 'pino_trava');
  const pistao = constantes(cena, 'pistao_catraca_corpo');
  const anguloCatraca = q[4];

  // Pistão (src/sorteio/mod.rs, pose_do_pistao).
  const pivo = pistao.pivo;
  const ancora = pistao.ancora;
  const pinoFechado = pistao.pino_fechado;
  const pinoAtual = soma(pivo, girar(quatEixoAngulo([1, 0, 0], anguloCatraca), sub(pinoFechado, pivo)));
  const repouso = sub(pinoFechado, ancora);
  const atual = sub(pinoAtual, ancora);
  const eixo = normalizar(atual);
  const giro = quatDoArco(normalizar(repouso), eixo);

  const poses = {};
  for (const [nome, o] of Object.entries(originais)) {
    const p = { posicao: [...o.posicao], rotacao: [...o.rotacao], escala: [...o.escala] };
    switch (nome) {
      case 'roda_de_pas':
        p.rotacao = quatEixoAngulo([0, 0, 1], q[2]);
        break;
      case 'agitador':
        p.rotacao = quatEixoAngulo([0, 0, 1], q[3]);
        break;
      case 'catraca_rotativa':
        p.rotacao = quatEixoAngulo([1, 0, 0], anguloCatraca);
        break;
      case 'pino_trava': {
        const frac = Math.min(0, Math.max(-1, q[6] / pino.curso_m));
        p.escala[1] = pino.escala;
        p.posicao = soma(pino.origem, [0, pino.deslocamento_m + frac * pino.curso_m, 0]);
        break;
      }
      case 'pistao_catraca_corpo':
        p.rotacao = quatMul(giro, o.rotacao);
        break;
      case 'pistao_catraca_haste':
        p.posicao = pinoAtual;
        p.rotacao = quatMul(giro, o.rotacao);
        break;
      case 'pistao_catraca_mola':
        p.posicao = soma(ancora, escalar(eixo, comprimento(sub(pistao.origem_mola, ancora))));
        p.rotacao = quatMul(giro, o.rotacao);
        p.escala = [1, 1 + (comprimento(atual) - comprimento(repouso)) / pistao.repouso_mola_m, 1];
        break;
      default:
        continue;
    }
    poses[nome] = p;
  }
  return poses;
}

// ---------------------------------------------------------------------------------------------
// Vetores e quaternions mínimos (sem dependência de engine)
// ---------------------------------------------------------------------------------------------

const soma = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const escalar = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
const ponto = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const vetorial = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const comprimento = (a) => Math.hypot(a[0], a[1], a[2]);
const normalizar = (a) => escalar(a, 1 / (comprimento(a) || 1));

export function quatEixoAngulo(eixo, angulo) {
  const s = Math.sin(angulo / 2);
  return [eixo[0] * s, eixo[1] * s, eixo[2] * s, Math.cos(angulo / 2)];
}

export function quatMul(a, b) {
  const [ax, ay, az, aw] = a;
  const [bx, by, bz, bw] = b;
  return [
    aw * bx + ax * bw + ay * bz - az * by,
    aw * by - ax * bz + ay * bw + az * bx,
    aw * bz + ax * by - ay * bx + az * bw,
    aw * bw - ax * bx - ay * by - az * bz,
  ];
}

function girar(q, v) {
  const u = [q[0], q[1], q[2]];
  const t = escalar(vetorial(u, v), 2);
  return soma(soma(v, escalar(t, q[3])), vetorial(u, t));
}

/** Menor rotação que leva o vetor unitário `de` ao vetor unitário `para` (Quat::from_rotation_arc). */
function quatDoArco(de, para) {
  const c = ponto(de, para);
  if (c < -0.999999) {
    // Opostos: meia-volta em torno de qualquer eixo perpendicular.
    const eixo = normalizar(Math.abs(de[0]) < 0.9 ? vetorial(de, [1, 0, 0]) : vetorial(de, [0, 1, 0]));
    return [eixo[0], eixo[1], eixo[2], 0];
  }
  const v = vetorial(de, para);
  const q = [v[0], v[1], v[2], 1 + c];
  const n = Math.hypot(...q);
  return q.map((x) => x / n);
}
