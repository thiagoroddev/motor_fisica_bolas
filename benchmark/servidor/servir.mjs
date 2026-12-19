#!/usr/bin/env node
// Benchmark de engines (E11, TASK-SPIKE-011; em benchmark/servidor/ desde a TASK-SPIKE-019): servidor da
// pasta web/ na rede local, para o desktop e o celular. Os caminhos do engines.json são relativos a benchmark/.
//
// - GET /                 nativo.html, a página de links por engine, plataforma e preset
// - GET /painel.json      o contrato do painel (benchmark/contrato/painel.json)
// - GET /disponivel.json  o que cada engine já exportou (os caminhos de web/engines.json que existem)
// - GET /medidas.json     o benchmark/resultados/indice.json (todas as rodadas registradas)
// - POST /medida          valida a rodada contra benchmark/esquema/registro.schema.json e grava em
//                          benchmark/resultados/<engine>/<plataforma>/ (versionado); fora do esquema, 422
// Cabeçalhos COOP/COEP em tudo: a web das engines precisa do SharedArrayBuffer para a física em thread.
// Uso: node servir.mjs [porta]   (padrão: PORT ou 8093). Só para a rede de casa: sem autenticação.

import { createServer } from 'node:http';
import { existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { networkInterfaces } from 'node:os';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';
import { RESULTADOS, gravar, validar } from '../registro.mjs';

const AQUI = dirname(fileURLToPath(import.meta.url));
const WEB = join(AQUI, 'web');
const BENCH = join(AQUI, '..');
const PORTA = Number(process.argv[2] ?? process.env.PORT ?? 8093);
const LIMITE_POST = 4 << 20;
// Rodada recusada: guardada com os erros fora de benchmark/resultados, para o diagnóstico não depender
// do terminal do servidor. Não é resultado: pode ser apagada.
const RECUSADAS = join(AQUI, 'saida/recusadas');
function guardarRecusada(texto, erros) {
  mkdirSync(RECUSADAS, { recursive: true });
  const arquivo = join(RECUSADAS, `${new Date().toISOString().replace(/[:.]/g, '-')}.json`);
  let medida = texto;
  try { medida = JSON.parse(texto); } catch { /* guarda o texto como veio */ }
  writeFileSync(arquivo, `${JSON.stringify({ erros, medida }, null, 2)}\n`);
  console.log(`rodada recusada (${erros.length} erro(s)), guardada em ${arquivo}:\n  ${erros.join('\n  ')}`);
}
const TIPOS = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json',
  '.txt': 'text/plain; charset=utf-8',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon',
  '.glb': 'model/gltf-binary',
  '.hdr': 'application/octet-stream',
  '.ogg': 'audio/ogg',
  '.mp3': 'audio/mpeg',
  '.wav': 'audio/wav',
  '.pck': 'application/octet-stream',
  '.data': 'application/octet-stream',
  '.unityweb': 'application/octet-stream',
  '.apk': 'application/vnd.android.package-archive',
};

function cabecalhosArquivo(arquivo) {
  let ext = extname(arquivo).toLowerCase();
  let encoding = null;
  if (ext === '.gz') {
    encoding = 'gzip';
    ext = extname(arquivo.slice(0, -3)).toLowerCase();
  } else if (ext === '.br') {
    encoding = 'br';
    ext = extname(arquivo.slice(0, -3)).toLowerCase();
  }
  const h = { ...CABECALHOS, 'Content-Type': TIPOS[ext] ?? 'application/octet-stream' };
  if (encoding) h['Content-Encoding'] = encoding;
  return h;
}

/** O `pathname` do pedido, decodificado. Lança com URL que não se interpreta (escape `%` malformado, host
 * inválido em `//...`): quem chama responde 400, em vez de deixar o erro derrubar o servidor (RG-003-A01). */
function caminhoDoPedido(url) {
  return decodeURIComponent(new URL(url, 'http://x').pathname);
}

function arquivoPedido(caminho) {
  if (caminho === '/painel.json') return join(BENCH, 'contrato/painel.json');
  const relativo = normalize(caminho === '/' ? '/nativo.html' : caminho).replace(/^[/\\]+/, '');
  const completo = join(WEB, relativo);
  // Recusa qualquer caminho que saia de web/.
  return completo === WEB || completo.startsWith(WEB + sep) ? completo : null;
}

function disponivel() {
  const { engines } = JSON.parse(readFileSync(join(WEB, 'engines.json'), 'utf8'));
  return Object.fromEntries(engines.map((e) => [e.id, Object.fromEntries(
    ['desktop', 'android', 'web'].map((p) => [p, Boolean(e[p]) && existsSync(join(BENCH, e[p]))]),
  )]));
}

function listaDeMedidas() {
  const indice = join(RESULTADOS, 'indice.json');
  return existsSync(indice) ? JSON.parse(readFileSync(indice, 'utf8')) : { rodadas: [] };
}

function gravarMedida(req, res) {
  let tamanho = 0;
  const partes = [];
  req.on('data', (parte) => {
    tamanho += parte.length;
    if (tamanho > LIMITE_POST) { res.writeHead(413).end('grande demais'); req.destroy(); return; }
    partes.push(parte);
  });
  req.on('end', () => {
    const texto = Buffer.concat(partes).toString('utf8');
    try {
      const medida = JSON.parse(texto);
      const erros = validar(medida);
      if (erros.length) {
        guardarRecusada(texto, erros);
        res.writeHead(422, { 'Content-Type': 'text/plain; charset=utf-8' }).end(`fora do esquema:\n${erros.join('\n')}`);
        return;
      }
      const caminho = gravar(medida);
      console.log(`rodada gravada: benchmark/resultados/${caminho}`);
      res.writeHead(200, { 'Content-Type': 'text/plain; charset=utf-8' }).end(`benchmark/resultados/${caminho}`);
    } catch (erro) {
      guardarRecusada(texto, [`não gravada: ${erro.message}`]);
      res.writeHead(400, { 'Content-Type': 'text/plain; charset=utf-8' }).end(`não gravada: ${erro.message}`);
    }
  });
}

const CABECALHOS = {
  'Cache-Control': 'no-store',
  'Cross-Origin-Opener-Policy': 'same-origin',
  'Cross-Origin-Embedder-Policy': 'require-corp',
};

const servidor = createServer((req, res) => {
  if (req.method === 'POST' && req.url === '/medida') return gravarMedida(req, res);
  if (req.method !== 'GET' && req.method !== 'HEAD') return res.writeHead(405).end();
  let caminho;
  try {
    caminho = caminhoDoPedido(req.url);
  } catch {
    return res.writeHead(400, { 'Content-Type': 'text/plain; charset=utf-8' }).end('pedido malformado');
  }
  const json = { '/disponivel.json': disponivel, '/medidas.json': listaDeMedidas }[caminho];
  if (json) return res.writeHead(200, { ...CABECALHOS, 'Content-Type': TIPOS['.json'] }).end(JSON.stringify(json()));
  const arquivo = arquivoPedido(caminho);
  try {
    if (!arquivo || !statSync(arquivo).isFile()) throw new Error('não existe');
    const corpo = readFileSync(arquivo);
    res.writeHead(200, { ...cabecalhosArquivo(arquivo), 'Content-Length': corpo.length });
    res.end(req.method === 'HEAD' ? undefined : corpo);
  } catch {
    res.writeHead(404).end('não encontrado');
  }
});

servidor.listen(PORTA, '0.0.0.0', () => {
  console.log(`E11 · links: http://localhost:${PORTA}/`);
  for (const lista of Object.values(networkInterfaces())) {
    for (const i of lista ?? []) {
      if (i.family === 'IPv4' && !i.internal) console.log(`  na rede local: http://${i.address}:${PORTA}/`);
    }
  }
});
