import assert from 'node:assert/strict';
import test from 'node:test';
import { codificarPngRgba, compararImagens, decodificarPng } from './comparar.mjs';

function criarPngUniforme(largura, altura, r, g, b) {
  const rgba = new Uint8Array(largura * altura * 4);
  for (let i = 0; i < rgba.length; i += 4) {
    rgba[i] = r;
    rgba[i + 1] = g;
    rgba[i + 2] = b;
    rgba[i + 3] = 255;
  }
  return codificarPngRgba(largura, altura, rgba);
}

test('decodificarPng e codificarPngRgba preservam dimensões e pixels', () => {
  const png = criarPngUniforme(6, 4, 128, 128, 128);
  const dec = decodificarPng(png);
  assert.equal(dec.largura, 6);
  assert.equal(dec.altura, 4);
  assert.equal(dec.rgba[0], 128);
  assert.equal(dec.rgba[3], 255);
});

test('compara_regioes_e_detecta_diferenca_de_brilho', () => {
  const ref = criarPngUniforme(12, 12, 180, 180, 180);
  const escura = criarPngUniforme(12, 12, 120, 120, 120);

  const res = compararImagens(ref, escura, { cols: 3, rows: 3, toleranciaPct: 5 });
  assert.equal(res.regioes.length, 9);
  assert.equal(res.global.status, 'mais_escura');
  assert.ok(res.global.diferenca_pct < -30);
  assert.ok(res.global.fator_sugerido > 2);
});

test('sugere_fator_ou_mantem_padrao_conforme_tolerancia', () => {
  const ref = criarPngUniforme(9, 9, 150, 150, 150);
  const igual = criarPngUniforme(9, 9, 151, 151, 151);

  const resIgual = compararImagens(ref, igual, { cols: 3, rows: 3, toleranciaPct: 5 });
  assert.equal(resIgual.global.status, 'igual');
  assert.equal(resIgual.global.fator_sugerido, 1);
  assert.match(resIgual.recomendacao, /Manter valor padrão/);

  const estourada = criarPngUniforme(9, 9, 255, 255, 255);
  const resEstouro = compararImagens(ref, estourada, { cols: 3, rows: 3, toleranciaPct: 5 });
  assert.equal(resEstouro.global.status, 'mais_clara');
  assert.equal(resEstouro.global.estouro_altas_luzes, true);
  assert.match(resEstouro.recomendacao, /bloom_forca/);
});
