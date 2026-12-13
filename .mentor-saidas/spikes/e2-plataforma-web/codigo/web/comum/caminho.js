// Laboratório do E2 (TASK-SPIKE-007): escolha do caminho de desenho, comum à F3b e à F3c.
//
// Regra do cena.json → renderizacao: WebGPU quando navigator.gpu existir e requestAdapter()
// devolver um adaptador; senão WebGL2. A F3a mostrou que o requestAdapter() pode levar segundos
// para responder (até 13,9 s no Galaxy M35) e esse tempo entra no primeiro quadro; aqui ele corre
// contra um limite de tempo. Quem passar do limite vai para o WebGL2.

/**
 * @param {object} o
 * @param {boolean} [o.forcarWebgl2] o parâmetro ?webgl2 da página
 * @param {number} [o.limiteMs] tempo máximo de espera pelo adaptador
 * @returns {Promise<{caminho: 'webgpu' | 'webgl2', motivo: string, adaptadorMs: number | null}>}
 */
export async function escolherCaminho({ forcarWebgl2 = false, limiteMs = 500 } = {}) {
  if (forcarWebgl2) return { caminho: 'webgl2', motivo: 'forcado', adaptadorMs: null };
  if (!navigator.gpu) return { caminho: 'webgl2', motivo: 'sem navigator.gpu', adaptadorMs: null };
  const inicio = performance.now();
  let limite;
  const estourou = new Promise((ok) => {
    limite = setTimeout(() => ok('limite'), limiteMs);
  });
  let resposta;
  try {
    resposta = await Promise.race([navigator.gpu.requestAdapter(), estourou]);
  } catch {
    resposta = null;
  } finally {
    clearTimeout(limite);
  }
  const adaptadorMs = Math.round(performance.now() - inicio);
  if (resposta === 'limite') return { caminho: 'webgl2', motivo: `requestAdapter passou de ${limiteMs} ms`, adaptadorMs };
  if (!resposta) return { caminho: 'webgl2', motivo: 'sem adaptador', adaptadorMs };
  return { caminho: 'webgpu', motivo: 'adaptador', adaptadorMs };
}
