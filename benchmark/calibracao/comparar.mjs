#!/usr/bin/env node
// Calibração por imagem entre Bevy (referência) e engines do E11 (TASK-SPIKE-023).
// Uso: node benchmark/calibracao/comparar.mjs <bevy.png> <engine.png> [--grade 3x3] [--tolerancia 5] [--json]

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { deflateSync, inflateSync } from 'node:zlib';

const ASSINATURA_PNG = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

const CANAIS_POR_TIPO = {
  0: 1, // Grayscale
  2: 3, // RGB
  4: 2, // Grayscale + Alpha
  6: 4, // RGBA
};

function paeth(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}

/**
 * Decodifica um buffer PNG (8 bits, não entrelaçado) em `{ largura, altura, rgba }`.
 */
export function decodificarPng(buf) {
  if (!Buffer.isBuffer(buf) || buf.length < 8 || !buf.subarray(0, 8).equals(ASSINATURA_PNG)) {
    throw new Error('Arquivo não é um PNG válido.');
  }
  let pos = 8;
  let largura = 0;
  let altura = 0;
  let bits = 0;
  let tipoCor = 0;
  let entrelacado = 0;
  const idats = [];

  while (pos + 8 <= buf.length) {
    const tamanho = buf.readUInt32BE(pos);
    const tipo = buf.toString('ascii', pos + 4, pos + 8);
    const dados = buf.subarray(pos + 8, pos + 8 + tamanho);
    pos += 12 + tamanho;

    if (tipo === 'IHDR') {
      largura = dados.readUInt32BE(0);
      altura = dados.readUInt32BE(4);
      bits = dados[8];
      tipoCor = dados[9];
      entrelacado = dados[12];
    } else if (tipo === 'IDAT') {
      idats.push(dados);
    } else if (tipo === 'IEND') {
      break;
    }
  }

  if (largura === 0 || altura === 0) throw new Error('PNG sem cabeçalho IHDR válido.');
  if (bits !== 8) throw new Error(`Profundidade ${bits} bits não suportada (use PNG 8 bits).`);
  if (entrelacado !== 0) throw new Error('PNG entrelaçado não suportado.');
  const canais = CANAIS_POR_TIPO[tipoCor];
  if (!canais) throw new Error(`Tipo de cor PNG ${tipoCor} não suportado (use RGB, RGBA ou escala de cinza).`);

  const bruto = inflateSync(Buffer.concat(idats));
  const stride = largura * canais;
  const pixels = new Uint8Array(altura * stride);

  for (let y = 0; y < altura; y++) {
    const linhaIn = y * (stride + 1);
    const filtro = bruto[linhaIn];
    const linhaOut = y * stride;
    const linhaAnt = (y - 1) * stride;

    for (let x = 0; x < stride; x++) {
      const val = bruto[linhaIn + 1 + x];
      const a = x >= canais ? pixels[linhaOut + x - canais] : 0;
      const b = y > 0 ? pixels[linhaAnt + x] : 0;
      const c = y > 0 && x >= canais ? pixels[linhaAnt + x - canais] : 0;

      let recon;
      if (filtro === 0) recon = val;
      else if (filtro === 1) recon = val + a;
      else if (filtro === 2) recon = val + b;
      else if (filtro === 3) recon = val + ((a + b) >> 1);
      else if (filtro === 4) recon = val + paeth(a, b, c);
      else throw new Error(`Filtro PNG desconhecido: ${filtro}`);

      pixels[linhaOut + x] = recon & 0xff;
    }
  }

  const rgba = new Uint8Array(largura * altura * 4);
  for (let i = 0, p = 0; i < pixels.length; i += canais, p += 4) {
    if (canais === 1) {
      rgba[p] = rgba[p + 1] = rgba[p + 2] = pixels[i];
      rgba[p + 3] = 255;
    } else if (canais === 2) {
      rgba[p] = rgba[p + 1] = rgba[p + 2] = pixels[i];
      rgba[p + 3] = pixels[i + 1];
    } else if (canais === 3) {
      rgba[p] = pixels[i];
      rgba[p + 1] = pixels[i + 1];
      rgba[p + 2] = pixels[i + 2];
      rgba[p + 3] = 255;
    } else {
      rgba[p] = pixels[i];
      rgba[p + 1] = pixels[i + 1];
      rgba[p + 2] = pixels[i + 2];
      rgba[p + 3] = pixels[i + 3];
    }
  }

  return { largura, altura, rgba };
}

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function chunkPng(tipo, dados) {
  const cab = Buffer.alloc(8);
  cab.writeUInt32BE(dados.length, 0);
  cab.write(tipo, 4, 4, 'ascii');
  const corpo = Buffer.concat([cab.subarray(4), dados]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(corpo), 0);
  return Buffer.concat([cab, dados, crc]);
}

/**
 * Codifica um buffer RGBA em PNG 8 bits (útil para testes e geração de artefatos).
 */
export function codificarPngRgba(largura, altura, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(largura, 0);
  ihdr.writeUInt32BE(altura, 4);
  ihdr[8] = 8; // 8 bits
  ihdr[9] = 6; // RGBA

  const stride = largura * 4;
  const linhas = Buffer.alloc(altura * (stride + 1));
  for (let y = 0; y < altura; y++) {
    const out = y * (stride + 1);
    linhas[out] = 0; // filtro None
    Buffer.from(rgba.buffer, rgba.byteOffset + y * stride, stride).copy(linhas, out + 1);
  }
  const idat = deflateSync(linhas);
  return Buffer.concat([ASSINATURA_PNG, chunkPng('IHDR', ihdr), chunkPng('IDAT', idat), chunkPng('IEND', Buffer.alloc(0))]);
}

function srgbParaLinear(u8) {
  const s = u8 / 255;
  return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
}

function calcularEstatisticas(valores) {
  if (valores.length === 0) return { media: 0, contraste: 0, p99: 0 };
  let soma = 0;
  for (const v of valores) soma += v;
  const media = soma / valores.length;

  let varSoma = 0;
  for (const v of valores) {
    const d = v - media;
    varSoma += d * d;
  }
  const contraste = Math.sqrt(varSoma / valores.length);
  const ordenados = Float64Array.from(valores).sort();
  const idx99 = Math.min(ordenados.length - 1, Math.floor(ordenados.length * 0.99));
  return { media, contraste, p99: ordenados[idx99] };
}

function extrairMetricasGrade(img, cols, rows) {
  const { largura, altura, rgba } = img;
  const regioes = Array.from({ length: cols * rows }, () => []);
  const global = [];

  for (let y = 0; y < altura; y++) {
    const gy = Math.min(rows - 1, Math.floor((y * rows) / altura));
    for (let x = 0; x < largura; x++) {
      const gx = Math.min(cols - 1, Math.floor((x * cols) / largura));
      const p = (y * largura + x) * 4;
      const lum =
        0.2126 * srgbParaLinear(rgba[p]) +
        0.7152 * srgbParaLinear(rgba[p + 1]) +
        0.0722 * srgbParaLinear(rgba[p + 2]);
      global.push(lum);
      regioes[gy * cols + gx].push(lum);
    }
  }

  return {
    global: calcularEstatisticas(global),
    regioes: regioes.map((vals, i) => ({
      regiao: `L${Math.floor(i / cols) + 1}C${(i % cols) + 1}`,
      ...calcularEstatisticas(vals),
    })),
  };
}

function arred(v, casas = 4) {
  const f = 10 ** casas;
  return Math.round(v * f) / f;
}

/**
 * Compara captura PNG da engine candidata contra a referência (Bevy).
 */
export function compararImagens(refPng, candPng, { cols = 3, rows = 3, toleranciaPct = 5 } = {}) {
  const ref = decodificarPng(refPng);
  const cand = decodificarPng(candPng);

  const mRef = extrairMetricasGrade(ref, cols, rows);
  const mCand = extrairMetricasGrade(cand, cols, rows);

  const avaliar = (r, c) => {
    const denom = Math.max(r.media, 1e-6);
    const diffPct = ((c.media - r.media) / denom) * 100;
    const dentro = Math.abs(diffPct) <= toleranciaPct;
    const fator = dentro ? 1 : r.media / Math.max(c.media, 1e-6);
    const estouroBloom = c.p99 > r.p99 * 1.15 || (c.p99 >= 0.98 && r.p99 < 0.95);

    return {
      luminancia_ref: arred(r.media),
      luminancia_engine: arred(c.media),
      diferenca_pct: arred(diffPct, 2),
      contraste_ref: arred(r.contraste),
      contraste_engine: arred(c.contraste),
      p99_ref: arred(r.p99),
      p99_engine: arred(c.p99),
      status: dentro ? 'igual' : diffPct < 0 ? 'mais_escura' : 'mais_clara',
      fator_sugerido: arred(fator, 2),
      estouro_altas_luzes: estouroBloom,
    };
  };

  const global = avaliar(mRef.global, mCand.global);
  const regioes = mRef.regioes.map((r, i) => ({
    regiao: r.regiao,
    ...avaliar(r, mCand.regioes[i]),
  }));

  const recomendacao =
    global.status === 'igual' && !global.estouro_altas_luzes
      ? 'Manter valor padrão do contrato (sem ajuste fino).'
      : `Multiplicar a base de luz/IBL por ${global.fator_sugerido}× em calibracao.<engine>.<tema>` +
        (global.estouro_altas_luzes ? ' e reduzir bloom_forca (p99 acima da referência).' : '.');

  return {
    resolucao_ref: `${ref.largura}x${ref.altura}`,
    resolucao_engine: `${cand.largura}x${cand.altura}`,
    grade: `${cols}x${rows}`,
    tolerancia_pct: toleranciaPct,
    global,
    regioes,
    recomendacao,
  };
}

function parseArgs(argv) {
  const pos = [];
  let cols = 3;
  let rows = 3;
  let toleranciaPct = 5;
  let json = false;

  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--json') json = true;
    else if (a === '--grade' && argv[i + 1]) {
      const [c, r] = argv[++i].split('x').map(Number);
      if (c > 0 && r > 0) { cols = c; rows = r; }
    } else if (a === '--tolerancia' && argv[i + 1]) {
      toleranciaPct = Number(argv[++i]);
    } else {
      pos.push(a);
    }
  }
  return { pos, cols, rows, toleranciaPct, json };
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const { pos, cols, rows, toleranciaPct, json } = parseArgs(process.argv.slice(2));
  if (pos.length < 2) {
    console.error('Uso: node benchmark/calibracao/comparar.mjs <bevy.png> <engine.png> [--grade 3x3] [--tolerancia 5] [--json]');
    process.exit(1);
  }
  const rel = compararImagens(readFileSync(pos[0]), readFileSync(pos[1]), { cols, rows, toleranciaPct });
  if (json) {
    console.log(JSON.stringify(rel, null, 2));
  } else {
    console.log(`Referência (Bevy): ${rel.resolucao_ref} | Engine: ${rel.resolucao_engine} | Grade: ${rel.grade} | Tolerância: ±${rel.tolerancia_pct}%`);
    console.log(`Global: ref=${rel.global.luminancia_ref} engine=${rel.global.luminancia_engine} diff=${rel.global.diferenca_pct}% (${rel.global.status}) | p99 ref=${rel.global.p99_ref} engine=${rel.global.p99_engine}`);
    for (const r of rel.regioes) {
      console.log(`  ${r.regiao}: ref=${r.luminancia_ref} eng=${r.luminancia_engine} diff=${r.diferenca_pct}% fator=${r.fator_sugerido}x${r.estouro_altas_luzes ? ' [estouro]' : ''}`);
    }
    console.log(`Recomendação: ${rel.recomendacao}`);
  }
}
