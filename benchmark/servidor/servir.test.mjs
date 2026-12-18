// Servidor das medidas (TASK-BG-014, achado RG-003-A01): um pedido ruim recebe erro e o servidor segue no ar.
// Roda com: node --test benchmark/
//
// Sobe o servir.mjs de verdade, como processo, numa porta livre: é ele que o celular e as engines usam.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { request } from 'node:http';
import { createServer } from 'node:net';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const SERVIR = join(dirname(fileURLToPath(import.meta.url)), 'servir.mjs');

async function portaLivre() {
  const s = createServer().listen(0, '127.0.0.1');
  await once(s, 'listening');
  const { port } = s.address();
  s.close();
  await once(s, 'close');
  return port;
}

/** Status de um GET com o caminho exatamente como escrito. */
function statusBruto(url, caminho) {
  return new Promise((pronto, falhou) => {
    request(`${url}`, { path: caminho }, (r) => { r.resume(); pronto(r.statusCode); }).on('error', falhou).end();
  });
}

async function subirServidor() {
  const porta = await portaLivre();
  const processo = spawn(process.execPath, [SERVIR, String(porta)], { stdio: ['ignore', 'pipe', 'pipe'] });
  let saida = '';
  processo.stderr.on('data', (d) => { saida += d; });
  // Pronto quando escreve a linha dos links.
  await new Promise((pronto, falhou) => {
    processo.stdout.on('data', (d) => { if (String(d).includes('links:')) pronto(); });
    processo.once('exit', (codigo) => falhou(new Error(`servir.mjs saiu antes de ouvir (código ${codigo}): ${saida}`)));
  });
  return { url: `http://127.0.0.1:${porta}`, processo, erros: () => saida };
}

test('URL com escape malformado recebe 400, e o servidor continua respondendo', async (t) => {
  const { url, processo, erros } = await subirServidor();
  t.after(() => processo.kill());

  assert.equal((await fetch(`${url}/`)).status, 200, 'a página de links responde antes');
  for (const caminho of ['/%E0%A4%A', '/%', '/painel%2.json']) {
    const resposta = await fetch(`${url}${caminho}`);
    assert.equal(resposta.status, 400, `${caminho}: pedido malformado`);
  }
  // Sem passar pelo fetch, que normalizaria: `//[` vira host inválido para o `new URL` do servidor.
  assert.equal(await statusBruto(url, '//['), 400, '//[: pedido malformado');
  assert.equal(processo.exitCode, null, `o servidor caiu: ${erros()}`);
  assert.equal((await fetch(`${url}/`)).status, 200, 'a página de links responde depois');
});

test('caminho que sai de web/ continua recusado', async (t) => {
  const { url, processo } = await subirServidor();
  t.after(() => processo.kill());

  // %2e%2e chega ao servidor como ".." (o fetch não normaliza o escape).
  assert.equal((await fetch(`${url}/%2e%2e/registro.mjs`)).status, 404);
  assert.equal((await fetch(`${url}/%2e%2e%2fregistro.mjs`)).status, 404);
});
