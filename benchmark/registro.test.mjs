// Teste de contrato do benchmark de engines (TASK-SPIKE-019; contrato v3 na TASK-SPIKE-020): o que toda engine lê e grava.
// Roda com: node --test benchmark/
//
// Prende duas fronteiras: o esquema das rodadas (versão 1, alargado para até 10 globos e valores
// numéricos) e as regras do contrato do painel v3 (presets que fixam tudo e só ligam o que as cinco têm).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RESULTADOS, caminhoDaRodada, validar } from './registro.mjs';

const AQUI = dirname(fileURLToPath(import.meta.url));
const ler = (caminho) => JSON.parse(readFileSync(caminho, 'utf8'));

function rodadasGravadas(pasta) {
  const lista = [];
  for (const e of readdirSync(pasta, { withFileTypes: true })) {
    const caminho = join(pasta, e.name);
    if (e.isDirectory() && e.name !== 'legado-e2') lista.push(...rodadasGravadas(caminho));
    else if (e.isFile() && e.name.endsWith('.json') && e.name !== 'indice.json') lista.push(caminho);
  }
  return lista;
}

test('validar (rodadas existentes e rodada de 10 globos)', () => {
  const rodadas = rodadasGravadas(RESULTADOS);
  assert.ok(rodadas.length > 0, 'nenhuma rodada gravada para conferir');
  for (const caminho of rodadas) assert.deepEqual(validar(ler(caminho)), [], caminho);

  const base = ler(rodadas[0]);
  const dez = structuredClone(base);
  dez.configuracao.carga.globos = 10;
  dez.configuracao.efeitos_pedidos = { ibl_forca: 160, bloom: false, aa: 'fxaa' };
  dez.configuracao.efeitos_efetivos = { ...dez.configuracao.efeitos_pedidos };
  assert.deepEqual(validar(dez), []);

  const onze = structuredClone(dez);
  onze.configuracao.carga.globos = 11;
  assert.ok(validar(onze).some((e) => e.includes('/configuracao/carga/globos')), 'aceitou 11 globos');
});

const painel = ler(join(AQUI, 'contrato/painel.json'));
const config = Object.fromEntries(painel.configuracoes.map((c) => [c.id, c]));
const todas = (tem) => painel.engines.every((e) => tem?.[e] === true);

test('rodada com versao_contrato e sem ela (v2) passam; versão 1 não existe', () => {
  const base = ler(rodadasGravadas(RESULTADOS)[0]);
  const v3 = structuredClone(base);
  v3.configuracao.versao_contrato = painel.versao;
  assert.deepEqual(validar(v3), []);
  const v1 = structuredClone(base);
  v1.configuracao.versao_contrato = 1;
  assert.ok(validar(v1).length > 0, 'aceitou versao_contrato 1');
});

test('todo preset fixa todas as configurações do contrato v3', () => {
  assert.equal(painel.versao, 4);
  const ids = painel.configuracoes.map((c) => c.id);
  for (const [id, preset] of Object.entries(painel.presets)) {
    assert.deepEqual(Object.keys(preset.valores).sort(), [...ids].sort(), `${id}: não fixa tudo`);
  }
});

test('presets só ligam o que as cinco engines têm', () => {
  for (const [id, preset] of Object.entries(painel.presets)) {
    for (const [chave, valor] of Object.entries(preset.valores)) {
      const c = config[chave];
      // Desligar o que nem todas têm é permitido (quem não tem já está sem); o VSync segue a tela
      // onde não se escolhe; a escala de 100% é o natural de todas.
      if (valor === false || chave === 'vsync' || (chave === 'escala' && valor === '1')) continue;
      if (!todas(c.tem) && valor === true && preset.excecoes?.[chave]) continue;
      if (!todas(c.tem)) {
        // Quem nem todas têm: só o neutro (a primeira opção, "nativo") ou o padrão da engine, salvo exceção
        // escrita no preset (excecoes: id -> motivo). Escolha com padrao declarado (a escalabilidade do Unreal,
        // no Épico) vai como 'padrao', igual às de valor.
        const neutro = c.tipo === 'escolha' && !('padrao' in c) ? Object.keys(c.opcoes)[0] : 'padrao';
        assert.equal(valor, neutro, `${id}: ${chave} = ${valor}, mas nem todas as engines têm`);
        continue;
      }
      if (c.tipo === 'valor') assert.equal(valor, 'padrao', `${id}: ${chave} fora do padrão comum`);
      if (c.tipo === 'escolha' && valor !== 'padrao' && valor !== 'melhor') {
        const opcoes = c.opcoes ?? {};
        assert.ok(valor in opcoes, `${id}: ${chave} = ${valor} não é opção`);
        if (c.opcoes_tem?.[valor]) assert.ok(todas(c.opcoes_tem[valor]), `${id}: ${chave} = ${valor}, opção que nem todas têm`);
      }
      if (valor === 'padrao' && c.tipo === 'escolha') assert.ok(c.opcoes_por_engine, `${id}: ${chave} = padrao sem opções por engine`);
      if (valor === 'melhor') assert.equal(chave, 'aa', `${id}: 'melhor' só vale no AA`);
    }
  }
  assert.deepEqual([painel.globos.min, painel.globos.max], [1, 10]);
});

test('degraus da Mínima à Alta: estúdio, TVs e câmera da mesa', () => {
  const v = (p) => painel.presets[p].valores;
  assert.deepEqual(['minima', 'media', 'alta'].map((p) => [v(p).estudio, v(p).tvs_mesa, v(p).camera_mesa]),
    [[false, false, false], [true, true, false], [true, true, true]]);
  for (const p of ['minima', 'media']) assert.equal(v(p).aa, 'fxaa', `${p}: FXAA`);
  assert.equal(v('alta').aa, 'melhor');
  assert.deepEqual([v('minima').neon, v('minima').ibl], [false, false]);
  assert.deepEqual(['minima', 'media', 'alta'].map((p) => v(p).luz_area), [false, false, true]);
  // Toda exceção do preset tem motivo e liga algo que nem todas as engines têm.
  for (const [id, preset] of Object.entries(painel.presets)) {
    for (const [chave, motivo] of Object.entries(preset.excecoes ?? {})) {
      assert.ok(motivo.length > 20, `${id}: exceção ${chave} sem motivo`);
      assert.ok(!todas(config[chave].tem), `${id}: ${chave} não precisa de exceção`);
    }
  }
});

test("o 'melhor' AA resolve para cada engine numa opção que ela tem", () => {
  const aa = config.aa;
  for (const e of painel.engines) {
    const m = painel.aa_melhor[e];
    assert.ok(m !== undefined, `${e} sem aa_melhor`);
    for (const op of typeof m === 'string' ? [m] : Object.values(m)) {
      if (op === 'a_confirmar') continue;
      assert.ok(op in aa.opcoes, `${e}: ${op} não é opção de AA`);
      assert.notEqual(aa.opcoes_tem?.[op]?.[e], false, `${e}: ${op} que a engine não tem`);
    }
  }
});

test('valores comuns: toda configuração de valor tem faixa e padrão; forças são multiplicador', () => {
  for (const c of painel.configuracoes.filter((x) => x.tipo === 'valor')) {
    assert.ok(c.faixa && c.faixa.min < c.faixa.max && c.faixa.passo > 0, `${c.id}: faixa`);
    const padroes = c.padrao_por_tema ? Object.values(c.padrao_por_tema) : [c.padrao];
    for (const x of padroes) assert.ok(x >= c.faixa.min && x <= c.faixa.max, `${c.id}: padrão ${x} fora da faixa`);
    if (c.id.endsWith('_forca')) assert.deepEqual([c.padrao, c.faixa.min, c.faixa.max], [1, 0, 3], `${c.id}`);
  }
  for (const [e, temas] of Object.entries(painel.calibracao).filter(([k]) => k !== '_leia')) {
    for (const [tema, cal] of Object.entries(temas)) {
      if (cal === null) continue;
      for (const id of Object.keys(cal.base)) assert.ok(id.endsWith('_forca'), `${e}/${tema}: base de ${id}`);
      for (const id of Object.keys(cal.ajuste)) assert.equal(config[id]?.tipo, 'valor', `${e}/${tema}: ajuste de ${id}`);
    }
  }
});

test('recursos exclusivos exigem api_nativa declarada para cada engine marcada como tem=true', () => {
  for (const c of painel.configuracoes.filter((x) => x.grupo === 'exclusivo')) {
    assert.ok(c.api_nativa && typeof c.api_nativa === 'object', `${c.id}: exclusivo sem api_nativa`);
    for (const e of painel.engines) {
      if (c.tem?.[e] === true) {
        const api = c.api_nativa[e];
        assert.equal(typeof api, 'string', `${c.id}: ${e} marcado tem=true sem api_nativa.${e}`);
        assert.ok(api.trim().length >= 6, `${c.id}: api_nativa.${e} muito curta ("${api}")`);
      } else {
        assert.equal(c.api_nativa[e], undefined, `${c.id}: api_nativa.${e} declarada mas tem.${e} != true`);
      }
    }
  }
});

test('ações: teclas iguais em todas as engines, sem repetir', () => {
  const vistas = new Set();
  for (const a of painel.acoes) {
    assert.ok(Array.isArray(a.teclas) && a.teclas.length > 0, `${a.id}: sem teclas`);
    for (const t of a.teclas) {
      assert.match(t, /^(Espaço|[A-Z]|[0-9]|F[0-9]{1,2})$/, `${a.id}: tecla ${t}`);
      assert.ok(!vistas.has(t), `tecla ${t} repetida`);
      vistas.add(t);
    }
  }
  assert.ok(!vistas.has('C'), 'C é a câmera lenta do Bevy');
});

test('gravar pela linha de comando (o Bevy grava sem servidor): caminho, índice e recusa', () => {
  const pasta = mkdtempSync(join(tmpdir(), 'bench-gravar-'));
  try {
    const rodada = ler(rodadasGravadas(RESULTADOS)[0]);
    rodada.identificacao.engine = 'bevy';
    rodada.identificacao.plataforma = 'desktop';
    rodada.identificacao.inicio = '2026-12-14T12:00:00Z';
    rodada.aparelho.termico = null;
    for (const c of Object.keys(rodada.ausentes)) if (c.startsWith('aparelho.termico')) delete rodada.ausentes[c];
    const entrada = join(pasta, 'rodada.json');
    writeFileSync(entrada, JSON.stringify(rodada));
    const env = { ...process.env, BENCHMARK_RESULTADOS: join(pasta, 'resultados') };
    const cli = (arquivo) => spawnSync(process.execPath, [join(AQUI, 'registro.mjs'), 'gravar', arquivo], { env, encoding: 'utf8' });

    const ok = cli(entrada);
    assert.equal(ok.status, 0, ok.stderr);
    const { preset, personalizado, carga } = rodada.configuracao;
    const sufixo = `${personalizado ? '-personalizado' : ''}${carga.globos > 1 ? `-g${carga.globos}` : ''}`;
    const relativo = `bevy/desktop/2026-12-14T12-00-00Z--${preset}${sufixo}.json`;
    assert.equal(ok.stdout.trim(), `benchmark/resultados/${relativo}`);
    assert.deepEqual(ler(join(pasta, 'resultados', relativo)), rodada);
    const indice = ler(join(pasta, 'resultados', 'indice.json'));
    assert.deepEqual(indice.rodadas.map((r) => r.arquivo), [relativo]);

    assert.equal(cli(entrada).status, 1, 'regravou a mesma rodada');
    rodada.identificacao.engine = 'outra';
    writeFileSync(entrada, JSON.stringify(rodada));
    const recusada = cli(entrada);
    assert.equal(recusada.status, 1);
    assert.match(recusada.stderr, /fora do esquema/);
  } finally {
    rmSync(pasta, { recursive: true, force: true });
  }
});

// TASK-BG-015 (RG-003-A02): o digest_esperado de cada globo vem da build da engine; o registro o confere contra os
// casos do núcleo atual (contrato/referencia.json), para uma build desatualizada não gravar "digest ok".
const multiGlobo = () => {
  const caminho = rodadasGravadas(RESULTADOS).find((c) => ler(c).fisica.globos.length >= 2);
  assert.ok(caminho, 'nenhuma rodada gravada com 2 globos ou mais');
  return ler(caminho);
};

test('recusa rodada de build desatualizada (digest_esperado ou semente fora do caso do núcleo)', () => {
  const base = multiGlobo();
  assert.deepEqual(validar(base), []);

  const digest = structuredClone(base);
  digest.fisica.globos[1].digest_esperado = '0123456789abcdef';
  digest.fisica.globos[1].digest = '0123456789abcdef';
  const errosDigest = validar(digest);
  assert.equal(errosDigest.length, 1, errosDigest.join('\n'));
  assert.match(errosDigest[0], /globo 2/);
  assert.match(errosDigest[0], /0123456789abcdef/);
  assert.match(errosDigest[0], /build desatualizada/);

  const semente = structuredClone(base);
  semente.fisica.globos[0].semente = 42;
  const errosSemente = validar(semente);
  assert.equal(errosSemente.length, 1, errosSemente.join('\n'));
  assert.match(errosSemente[0], /globo 1/);
  assert.match(errosSemente[0], /semente 42/);
});

test('o índice calcula digest_ok contra o caso do núcleo, não contra o que a engine declarou', () => {
  const pasta = mkdtempSync(join(tmpdir(), 'bench-indice-'));
  try {
    const rodada = multiGlobo();
    // Uma build antiga que concorda consigo mesma: digest igual ao esperado, os dois fora do núcleo.
    rodada.fisica.globos[1].digest = rodada.fisica.globos[1].digest_esperado = '0123456789abcdef';
    const destino = join(pasta, 'resultados', caminhoDaRodada(rodada));
    mkdirSync(dirname(destino), { recursive: true });
    writeFileSync(destino, JSON.stringify(rodada));
    const env = { ...process.env, BENCHMARK_RESULTADOS: join(pasta, 'resultados') };
    const r = spawnSync(process.execPath, [join(AQUI, 'registro.mjs'), 'indice'], { env, encoding: 'utf8' });
    assert.equal(r.status, 0, r.stderr);
    const [linha] = ler(join(pasta, 'resultados', 'indice.json')).rodadas;
    assert.equal(linha.digest_ok, false);
  } finally {
    rmSync(pasta, { recursive: true, force: true });
  }
});
