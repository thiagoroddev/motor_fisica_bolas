// Laboratório do E2: o perfil mínimo (?minimo), neutro de engine, comum à F3b (Babylon.js) e à F3c
// (Three.js). Definido com o mantenedor na F3b (13/12/2026) e padrão do celular: só a geometria, os
// materiais (cor, rugosidade, metálico 0 com cores fixas por grupo) e uma luz base (ambiente vezes o
// brilho e o preenchimento, mais uma direcional na direção do key vezes o brilho). Sem luzes de área,
// spots, sombra, reflexo do .hdr, verniz, emissivo, bloom nem pós em textura. Cada página traduz estas
// regras para os materiais da sua engine; os números e os grupos ficam só aqui.

// Ganho da luz base do mínimo sobre a luz ambiente do tema mais o key: sem as outras luzes e sem o IBL
// a cena fica escura. Escolhido a olho no plano aberto contra o enxuto (13/12/2026): 1 fica escuro, 8 estoura.
export const BRILHO_MINIMO = 3;
// A ambiente faz também o papel do IBL, que é quase toda a luz de preenchimento do enxuto: sem isso o
// lado das peças de costas para a direcional fica preto.
export const PREENCHIMENTO_MINIMO = 4;
// LEDs e neon no mínimo: sem luz própria nem bloom, a cor base deles sob a luz forte do mínimo ia ao
// branco. Ficam sem iluminação (unlit), na cor base vezes este fator: azul e laranja, como antes.
export const LED_MINIMO = 0.5;
// Cores dos metais no mínimo (sRGB), definidas com o mantenedor em 13/12/2026. O aro da boca usa a cor
// do material "estrutura" do globo.glb (o suporte cinza). Os outros metais (do estúdio, a mola) ficam com
// a cor deles, limitada a LIMITE_METAL_MINIMO (linear) para não estourar.
export const CORES_MINIMO = {
  ferro_fosco: [0.3, 0.31, 0.33], // aço
  aluminio: [0.68, 0.7, 0.73],
  parafuso: [0.56, 0.58, 0.61], // eixo da catraca e parafusos: mais claro que o suporte, sem chegar ao branco
};
export const LIMITE_METAL_MINIMO = 0.4;
// Acrílico no mínimo: sem verniz e sem reflexo do ambiente, a câmara (opacidade 0,06) sumia na tela do
// celular (mantenedor, 13/12/2026). Os acrílicos ganham pelo menos esta opacidade; os que já passam dela
// (a calha, 0,34) ficam como estão. Não custa FPS: é o mesmo desenho transparente.
export const OPACIDADE_ACRILICO_MINIMO = 0.18;
const PECAS_DO_ARO = /^(estrutura_aro_boca_globo|borda_flange_\d+)$/;
const PECAS_PARAFUSO = /^(bolt|nut_|parafuso|eixo_catraca$|porca_de_mao_eixo_catraca$)/i;

/** Intensidade da luz ambiente do mínimo sobre a do tema (14 × fator da exposição). */
export function ganhoAmbienteMinimo(brilho, coresMetal) {
  return brilho * (coresMetal ? PREENCHIMENTO_MINIMO : 1);
}

/** O material é de LED ou neon (o tema dá emissivo e cor base): fica unlit em cor_base × LED_MINIMO. */
export function ehLed(def) {
  return Boolean(def?.emissivo_linear && def.cor_base?.linear);
}

/**
 * Grupo de cor fixa do mínimo, ou null quando o material fica com a cor dele (só perde o metálico).
 * A porca de mão do eixo da catraca não é metálica no .glb (é quase preta): entra no grupo dos
 * parafusos pelo nome, como o eixo.
 * @param {object} o
 * @param {string} o.nomeMalha nome da malha (ou do nó dela)
 * @param {string} o.nomeMaterial nome do material no .glb
 * @param {number} o.metalicoOriginal metálico do material antes do mínimo
 * @returns {'parafuso' | 'aro' | 'ferro_fosco' | 'aluminio' | 'outro' | null}
 */
export function grupoMinimo({ nomeMalha, nomeMaterial, metalicoOriginal }) {
  if (PECAS_PARAFUSO.test(nomeMalha)) return 'parafuso';
  if (!(metalicoOriginal > 0.5)) return null;
  if (PECAS_DO_ARO.test(nomeMalha)) return 'aro';
  if (nomeMaterial === 'aco') return 'ferro_fosco';
  if (nomeMaterial === 'aluminio') return 'aluminio';
  return 'outro';
}

/** Fator que leva a cor linear de um metal do grupo "outro" ao teto LIMITE_METAL_MINIMO. */
export function escalaMetalOutro(linear) {
  return Math.min(1, LIMITE_METAL_MINIMO / Math.max(linear[0], linear[1], linear[2], 1e-6));
}

/** Opacidade de um material no mínimo: os acrílicos sobem a OPACIDADE_ACRILICO_MINIMO. */
export function opacidadeMinimo(nomeMaterial, opacidade) {
  return /^acrilico/.test(nomeMaterial) ? Math.max(opacidade, OPACIDADE_ACRILICO_MINIMO) : opacidade;
}

/** sRGB (0..1) para linear, por canal. */
export function srgbParaLinear(c) {
  return c.map((x) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
}
