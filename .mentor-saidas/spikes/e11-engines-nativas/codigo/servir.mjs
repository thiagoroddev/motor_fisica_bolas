#!/usr/bin/env node
// Laboratório do E11 (TASK-SPIKE-011): servidor da pasta web/ na rede local, para o desktop e o celular.
//
// - GET /                 nativo.html, a página de links por engine, plataforma e preset
// - GET /painel.json      o contrato do painel (codigo/painel.json)
// - GET /disponivel.json  o que cada engine já exportou (os caminhos de web/engines.json que existem)
// - GET /medidas.json     a lista das medidas gravadas
// - POST /medida          grava o JSON de uma rodada em ../saida/medidas/ (fora do git)
// Cabeçalhos COOP/COEP em tudo: a web das engines precisa do SharedArrayBuffer para a física em thread.
// Uso: node servir.mjs [porta]   (padrão: PORT ou 8093). Só para a rede de casa: sem autenticação.

import { createServer } from 'node:http';
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { networkInterfaces } from 'node:os';
import { dirname, extname, join, normalize, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const AQUI = dirname(fileURLToPath(import.meta.url));
const WEB = join(AQUI, 'web');
const MEDIDAS = join(AQUI, '..', 'saida', 'medidas');
const PORTA = Number(process.argv[2] ?? process.env.PORT ?? 8093);
const LIMITE_POST = 4 << 20;
const TIPOS = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json',
  '.png': 'image/png',
  '.svg': 'image/svg+xml',
  '.pck': 'application/octet-stream',
  '.data': 'application/octet-stream',
  '.apk': 'application/vnd.android.package-archive',
};

function arquivoPedido(url) {
  const caminho = decodeURIComponent(new URL(url, 'http://x').pathname);
  if (caminho === '/painel.json') return join(AQUI, 'painel.json');
  const relativo = normalize(caminho === '/' ? '/nativo.html' : caminho).replace(/^[/\\]+/, '');
  const completo = join(WEB, relativo);
  // Recusa qualquer caminho que saia de web/.
  return completo === WEB || completo.startsWith(WEB + sep) ? completo : null;
}

function disponivel() {
  const { engines } = JSON.parse(readFileSync(join(WEB, 'engines.json'), 'utf8'));
  return Object.fromEntries(engines.map((e) => [e.id, Object.fromEntries(
    ['desktop', 'android', 'web'].map((p) => [p, Boolean(e[p]) && existsSync(join(AQUI, e[p]))]),
  )]));
}

function listaDeMedidas() {
  if (!existsSync(MEDIDAS)) return [];
  return readdirSync(MEDIDAS).filter((n) => n.endsWith('.json')).sort().reverse();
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
    try {
      const medida = JSON.parse(Buffer.concat(partes).toString('utf8'));
      const limpo = (v) => String(v ?? '').replace(/[^a-z0-9.-]/gi, '');
      const rotulo = [medida.engine, medida.plataforma, medida.preset_origem, medida.personalizado ? 'personalizado' : '']
        .map(limpo).filter(Boolean).join('-') || 'desconhecido';
      mkdirSync(MEDIDAS, { recursive: true });
      const nome = `${new Date().toISOString().replace(/[:.]/g, '-')}--${rotulo}.json`;
      writeFileSync(join(MEDIDAS, nome), JSON.stringify(medida, null, 1));
      console.log(`medida gravada: saida/medidas/${nome}`);
      res.writeHead(200, { 'Content-Type': 'text/plain; charset=utf-8' }).end(`saida/medidas/${nome}`);
    } catch (erro) {
      res.writeHead(400).end(`JSON inválido: ${erro.message}`);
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
  const caminho = new URL(req.url, 'http://x').pathname;
  const json = { '/disponivel.json': disponivel, '/medidas.json': listaDeMedidas }[caminho];
  if (json) return res.writeHead(200, { ...CABECALHOS, 'Content-Type': TIPOS['.json'] }).end(JSON.stringify(json()));
  const arquivo = arquivoPedido(req.url);
  try {
    if (!arquivo || !statSync(arquivo).isFile()) throw new Error('não existe');
    res.writeHead(200, { ...CABECALHOS, 'Content-Type': TIPOS[extname(arquivo)] ?? 'application/octet-stream' });
    res.end(req.method === 'HEAD' ? undefined : readFileSync(arquivo));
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
