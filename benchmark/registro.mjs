#!/usr/bin/env node
// Registro das rodadas de benchmark (TASK-SPIKE-012): valida contra esquema/registro.schema.json, decide
// onde cada rodada mora e gera o resultados/indice.json. Usado pelo servidor das medidas e pela linha de
// comando:
//
//   node registro.mjs validar <arquivo.json>...   valida rodadas já gravadas
//   node registro.mjs gravar <arquivo.json>       valida, grava em resultados/ e regenera o índice; é o
//                                                 POST /medida do servidor sem servidor (o Bevy, TASK-SPIKE-022)
//   node registro.mjs indice                      regenera resultados/indice.json
//
// Uma rodada só entra aqui quando o mantenedor aperta Medir: nada é gravado automaticamente.
//
// O digest_esperado de cada globo vem da build da engine; o validar o confere contra os casos do núcleo atual
// (contrato/referencia.json, gerado do referencia.rs), e o índice calcula digest_ok contra esses casos. Assim uma
// build desatualizada não grava "digest ok" medindo outra física (TASK-BG-015, RG-003-A02).

import Ajv from 'ajv/dist/2020.js';
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const AQUI = dirname(fileURLToPath(import.meta.url));
// BENCHMARK_RESULTADOS: outra pasta, só para testar o caminho sem tocar nos resultados de verdade.
export const RESULTADOS = process.env.BENCHMARK_RESULTADOS ?? join(AQUI, 'resultados');
const LEGADO = 'legado-e2';
const ESQUEMA = JSON.parse(readFileSync(join(AQUI, 'esquema', 'registro.schema.json'), 'utf8'));
const validarEsquema = new Ajv({ allErrors: true, strict: true }).compile(ESQUEMA);
// O globo k roda o caso k da referência do núcleo.
const CASOS = JSON.parse(readFileSync(join(AQUI, 'contrato', 'referencia.json'), 'utf8')).casos;

// null que não precisa de motivo: é o valor normal do campo naquele caso.
function nullNatural(caminho, registro) {
  if (caminho === 'identificacao.navegador') return registro.identificacao?.plataforma !== 'web';
  if (caminho === 'aparelho.termico') return !String(registro.identificacao?.plataforma).startsWith('android');
  return /^fisica\.globos\.\d+\.rpm$/.test(caminho);
}

function nulosSemMotivo(valor, caminho, registro, achados) {
  if (valor === null) {
    if (!nullNatural(caminho, registro) && !(caminho in (registro.ausentes ?? {}))) achados.push(caminho);
    return;
  }
  if (typeof valor !== 'object') return;
  for (const [chave, filho] of Object.entries(valor)) {
    const aqui = caminho ? `${caminho}.${chave}` : chave;
    if (['ausentes', 'extra', 'configuracao.efeitos_pedidos', 'configuracao.efeitos_efetivos'].includes(aqui)) continue;
    nulosSemMotivo(filho, aqui, registro, achados);
  }
}

/** Devolve a lista de erros da rodada; vazia quando ela cumpre o esquema e todo null tem motivo. */
export function validar(registro) {
  const erros = validarEsquema(registro)
    ? []
    : validarEsquema.errors.map((e) => `${e.instancePath || '/'} ${e.message}`);
  if (erros.length === 0) {
    const sem = [];
    nulosSemMotivo(registro, '', registro, sem);
    for (const c of sem) erros.push(`${c} é null sem motivo em "ausentes"`);
    erros.push(...foraDaReferencia(registro));
  }
  return erros;
}

/** Globos cuja semente ou digest_esperado não é o do caso do núcleo: a engine rodou outra física. */
function foraDaReferencia(registro) {
  const recompile = 'build desatualizada: recompile a engine (contrato/referencia.json é o núcleo atual)';
  return registro.fisica.globos.flatMap((g, k) => {
    const caso = CASOS[k];
    const onde = `fisica.globos.${k} (globo ${k + 1})`;
    if (!caso) return [`${onde}: o núcleo tem ${CASOS.length} casos de referência`];
    if (g.semente !== caso.semente) return [`${onde}: semente ${g.semente}, mas o caso ${k} da referência é a semente ${caso.semente}`];
    if (g.digest_esperado !== null && g.digest_esperado !== caso.digest) {
      return [`${onde}: digest_esperado ${g.digest_esperado} difere do caso ${k} do núcleo (${caso.digest}); ${recompile}`];
    }
    return [];
  });
}

/** Caminho relativo a resultados/: <engine>/<plataforma>/<início>--<preset>[-personalizado][-gN].json */
export function caminhoDaRodada(registro) {
  const { engine, plataforma, inicio } = registro.identificacao;
  const { preset, personalizado, carga } = registro.configuracao;
  const nome = `${inicio.replace(/[:.]/g, '-')}--${preset}${personalizado ? '-personalizado' : ''}${carga.globos > 1 ? `-g${carga.globos}` : ''}.json`;
  return join(engine, plataforma, nome);
}

/** Grava a rodada já validada no lugar dela e regenera o índice. Não sobrescreve rodada existente. */
export function gravar(registro) {
  const relativo = caminhoDaRodada(registro);
  const destino = join(RESULTADOS, relativo);
  if (existsSync(destino)) throw new Error(`já existe: ${relativo}`);
  mkdirSync(dirname(destino), { recursive: true });
  // 'wx': duas rodadas no mesmo segundo não se sobrescrevem nem entre a checagem e a escrita.
  writeFileSync(destino, JSON.stringify(registro, null, 1) + '\n', { flag: 'wx' });
  gerarIndice();
  return relativo.split(sep).join('/');
}

function arquivosJson(pasta) {
  if (!existsSync(pasta)) return [];
  return readdirSync(pasta).flatMap((nome) => {
    const caminho = join(pasta, nome);
    if (statSync(caminho).isDirectory()) return arquivosJson(caminho);
    return nome.endsWith('.json') && nome !== 'indice.json' ? [caminho] : [];
  });
}

function resumo(caminho) {
  const r = JSON.parse(readFileSync(caminho, 'utf8'));
  const arquivo = relative(RESULTADOS, caminho).split(sep).join('/');
  if (arquivo.startsWith(`${LEGADO}/`)) {
    const total = r.fps?.total ?? {};
    // F1 do E2 (TASK-SPIKE-004): só a física em wasm no navegador, sem desenho.
    if (Array.isArray(r.rodadas)) {
      return {
        arquivo, legado: true, engine: 'fisica-wasm', plataforma: 'web', tarefa: r.tarefa, inicio: r.criada_em,
        rodadas: r.rodadas.length, r_medio: r.rodadas.reduce((s, x) => s + x.r, 0) / Math.max(1, r.rodadas.length),
      };
    }
    return {
      arquivo, legado: true, engine: r.candidato, plataforma: 'web', tarefa: r.tarefa, caminho: r.caminho,
      variante: r.variante ?? null, inicio: r.quando, fps_medio: total.fps_medio ?? null,
      fps_1pct_baixo: total.fps_1pct_low ?? null, digest: r.fisica?.digest ?? null,
    };
  }
  const q = r.quadros.total;
  return {
    arquivo, legado: false, engine: r.identificacao.engine, plataforma: r.identificacao.plataforma,
    renderizador: r.identificacao.renderizador, aparelho: r.aparelho.modelo, inicio: r.identificacao.inicio,
    versao_contrato: r.configuracao.versao_contrato ?? 2,
    preset: r.configuracao.preset, personalizado: r.configuracao.personalizado, globos: r.configuracao.carga.globos,
    fps_medio: q.fps_medio, fps_1pct_baixo: q.fps_1pct_baixo, pior_quadro_ms: q.pior_quadro_ms,
    digest_ok: r.fisica.globos.every((g, k) => g.digest !== null && g.digest === CASOS[k]?.digest),
  };
}

/** resultados/indice.json: uma linha por rodada, a mais nova primeiro. Gerado, nunca escrito à mão. */
export function gerarIndice() {
  const rodadas = arquivosJson(RESULTADOS).map(resumo)
    .sort((a, b) => String(b.inicio).localeCompare(String(a.inicio)));
  const indice = {
    _gerado_por: 'benchmark/registro.mjs (não editar à mão)',
    versao_esquema: ESQUEMA.properties.versao_esquema.const,
    rodadas,
  };
  mkdirSync(RESULTADOS, { recursive: true });
  writeFileSync(join(RESULTADOS, 'indice.json'), JSON.stringify(indice, null, 1) + '\n');
  return rodadas.length;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [comando, ...arquivos] = process.argv.slice(2);
  if (comando === 'indice') {
    console.log(`indice.json: ${gerarIndice()} rodada(s)`);
  } else if (comando === 'gravar' && arquivos.length === 1) {
    // Saída: o caminho gravado (relativo a benchmark/), ou os erros com código 1.
    try {
      const medida = JSON.parse(readFileSync(arquivos[0], 'utf8'));
      const erros = validar(medida);
      if (erros.length) {
        console.error(`fora do esquema:\n  ${erros.join('\n  ')}`);
        process.exitCode = 1;
      } else {
        console.log(`benchmark/resultados/${gravar(medida)}`);
      }
    } catch (erro) {
      console.error(`não gravada: ${erro.message}`);
      process.exitCode = 1;
    }
  } else if (comando === 'validar' && arquivos.length > 0) {
    let falhas = 0;
    for (const a of arquivos) {
      const erros = validar(JSON.parse(readFileSync(a, 'utf8')));
      if (erros.length) falhas++;
      console.log(erros.length ? `RECUSADA ${a}\n  ${erros.join('\n  ')}` : `ok ${a}`);
    }
    process.exitCode = falhas ? 1 : 0;
  } else {
    console.error('Uso: node registro.mjs validar <arquivo.json>... | node registro.mjs gravar <arquivo.json> | node registro.mjs indice');
    process.exitCode = 2;
  }
}
