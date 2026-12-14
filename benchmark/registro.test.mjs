// Teste de contrato do benchmark de engines (TASK-SPIKE-019): o que toda engine lê e grava.
// Roda com: node --test benchmark/
//
// Prende duas fronteiras: o esquema das rodadas (versão 1, alargado para até 10 globos e valores
// numéricos) e a regra dos presets do contrato do painel v2 (só ligam o que as cinco engines têm).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RESULTADOS, validar } from './registro.mjs';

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

test('presets do painel v2 só ligam o que as cinco engines têm', () => {
  const painel = ler(join(AQUI, 'contrato/painel.json'));
  assert.equal(painel.versao, 2);
  const config = Object.fromEntries(painel.configuracoes.map((c) => [c.id, c]));
  const todas = (tem) => painel.engines.every((e) => tem?.[e] === true);
  for (const [id, preset] of Object.entries(painel.presets)) {
    for (const [chave, valor] of Object.entries(preset.valores)) {
      const c = config[chave];
      assert.ok(c, `${id}: ${chave} não está no dicionário`);
      // Desligar o que nem todas têm é permitido (quem não tem já está sem); o VSync segue a tela
      // onde não se escolhe; a escala de 100% é o natural de todas.
      if (valor === false || chave === 'vsync' || (chave === 'escala' && valor === '1')) continue;
      assert.ok(todas(c.tem), `${id}: ${chave} = ${valor}, mas nem todas as engines têm`);
      if (c.tipo === 'escolha' && c.opcoes_tem?.[valor]) {
        assert.ok(todas(c.opcoes_tem[valor]), `${id}: ${chave} = ${valor}, opção que nem todas têm`);
      }
    }
  }
  assert.deepEqual([painel.globos.min, painel.globos.max], [1, 10]);
});
