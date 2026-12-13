// Laboratório do E2 · F3c (TASK-SPIKE-008): bolas por código no Three.js (contrato de bola v1).
//
// Material por nós (MeshStandardNodeMaterial): o colorNode chama uma função nativa que devolve a cor
// linear da bola no ponto, a partir da posição LOCAL do fragmento (positionLocal, no referencial que o
// quaternion da física gira). A cor entra antes das luzes, como o albedo no Babylon.
//
// - WebGPU (WGSL): o bola.wgsl da F2, lido do servidor, sem mudar uma linha, incluído pelo wgslFn. A
//   textura e o amostrador vão como parâmetros, como o contrato pede.
// - WebGL2 (GLSL): o porte de web/comum/bola_glsl.js (o mesmo do Babylon), incluído pelo glslFn. O
//   porte lê a textura pelo nome global `glifosSampler`: o nó da textura recebe esse nome e entra
//   como parâmetro da função de entrada, o que obriga o Three a declarar o uniforme.
//
// Sem textura por bola: os glifos SDF (12 KB) e dois uniformes (cor sRGB, número) por material.

import {
  MeshStandardNodeMaterial,
  MeshPhysicalNodeMaterial,
  MeshBasicNodeMaterial,
  SphereGeometry,
  Mesh,
  OrthographicCamera,
  TextureLoader,
  LinearFilter,
  ClampToEdgeWrapping,
  NoColorSpace,
  Color,
  Vector3,
} from 'three/webgpu';
import { wgslFn, glslFn, wgsl, glsl, texture, sampler, uniform, positionLocal, vec2 } from 'three/tsl';

import { GLSL_BOLA } from '../comum/bola_glsl.js';

/** Maior número desenhado (o oráculo vai até 100). */
export const MAIOR_NUMERO = 100;

/** Função de cor da bola, nativa do backend (o renderizador já está iniciado). */
function funcaoDaBola(webgpu, wgslBola) {
  if (webgpu) {
    return wgslFn(
      `fn cor_da_bola_linear(p_local: vec3<f32>, numero: f32, cor_srgb: vec3<f32>, glifos: texture_2d<f32>, amostrador: sampler) -> vec3<f32> {
  return srgb_para_linear(cor_da_bola_srgb(p_local, u32(round(numero)), cor_srgb, glifos, amostrador));
}`,
      [wgsl(wgslBola)],
    );
  }
  return glslFn(
    `vec3 cor_da_bola_linear(vec3 p_local, float numero, vec3 cor_srgb, vec4 ancora_glifos) {
  return srgb_para_linear(cor_da_bola_srgb(p_local, uint(round(numero)), cor_srgb));
}`,
    [glsl(GLSL_BOLA)],
  );
}

/**
 * A esfera e os 101 materiais (números 0 a 100), como no Babylon.
 * @param {object} o
 * @param {boolean} o.webgpu backend do renderizador
 * @param {object} o.bola o bola.json
 * @param {string} o.wgsl o bola.wgsl da F2
 * @param {string} o.urlGlifos
 * @param {boolean} o.oraculo cor sem luz, para comparar com a folha
 */
export async function prepararBolas({ webgpu, bola, wgsl: wgslBola, urlGlifos, oraculo }) {
  const raio = bola.raio_m;
  // A mesma esfera do app (uv 40 × 24).
  const geometria = new SphereGeometry(raio, 40, 24);
  // Glifos SDF: dado linear, bilinear, sem mipmap (bola.json → glifos), lidos com a origem no canto de
  // cima, como no WGSL (sem inverter o V).
  const glifos = await new TextureLoader().loadAsync(urlGlifos);
  glifos.flipY = false;
  glifos.colorSpace = NoColorSpace;
  glifos.generateMipmaps = false;
  glifos.minFilter = LinearFilter;
  glifos.magFilter = LinearFilter;
  glifos.wrapS = ClampToEdgeWrapping;
  glifos.wrapT = ClampToEdgeWrapping;

  const fn = funcaoDaBola(webgpu, wgslBola);
  const noGlifos = texture(glifos);
  const paleta = bola.cores_da_bola.paleta_por_final;
  const mat = bola.material?.bevy ?? {};
  // Reflectância do Bevy: F0 = 0,16 r²; o F0 padrão do Three é 0,04 (fator 1 em specularIntensity).
  const fatorF0 = 4 * (mat.reflectance ?? 0.5) ** 2;
  const materiais = [];
  for (let n = 0; n <= MAIOR_NUMERO; n++) {
    const cor = paleta[String(n % 10)];
    const args = webgpu
      ? { p_local: positionLocal, numero: uniform(n), cor_srgb: uniform(new Vector3(...cor)), glifos: noGlifos, amostrador: sampler(noGlifos) }
      : { p_local: positionLocal, numero: uniform(n), cor_srgb: uniform(new Vector3(...cor)), ancora_glifos: texture(glifos, vec2(0.5, 0.5)).setName('glifosSampler') };
    let m;
    if (oraculo) m = new MeshBasicNodeMaterial();
    else if (Math.abs(fatorF0 - 1) > 1e-3) {
      m = new MeshPhysicalNodeMaterial();
      m.specularIntensity = fatorF0;
    } else m = new MeshStandardNodeMaterial();
    m.name = `bola_${n}`;
    m.colorNode = fn(args);
    if (!oraculo) {
      m.metalness = 0;
      m.roughness = mat.perceptual_roughness ?? 0.74;
    }
    materiais.push(m);
  }
  return { geometria, materiais, glifos };
}

/** As 60 bolas da física: a bola k tem o número k + 1. */
export function criarBolas({ geometria, materiais }, quantidade, cena, sombras) {
  const bolas = [];
  for (let k = 0; k < quantidade; k++) {
    const b = new Mesh(geometria, materiais[k + 1]);
    b.name = `bola_${k + 1}`;
    b.position.set(0, -10, 0);
    b.castShadow = sombras;
    b.receiveShadow = sombras;
    b.matrixAutoUpdate = true;
    cena.add(b);
    bolas.push(b);
  }
  return bolas;
}

/**
 * As bolas 00 e 1 a 100 pela face +Z, no leiaute de oraculo_folha.png (11 colunas, a bola ocupa 92%
 * da célula), com câmera ortográfica e sem pós (como na F3a e na F3b).
 */
export function montarOraculo({ cena, geometria, materiais, raio }) {
  const COLUNAS = 11;
  const numeros = [0, ...Array.from({ length: MAIOR_NUMERO }, (_, i) => i + 1)];
  const linhas = Math.ceil(numeros.length / COLUNAS);
  const celula = (raio * 2) / 0.92;
  cena.background = new Color().setRGB(40 / 255, 40 / 255, 40 / 255, 'srgb');
  numeros.forEach((n, i) => {
    const col = i % COLUNAS;
    const lin = Math.floor(i / COLUNAS);
    const b = new Mesh(geometria, materiais[n]);
    b.position.set((col - (COLUNAS - 1) / 2) * celula, -(lin - (linhas - 1) / 2) * celula, 0);
    cena.add(b);
  });
  const cam = new OrthographicCamera((-COLUNAS * celula) / 2, (COLUNAS * celula) / 2, (linhas * celula) / 2, (-linhas * celula) / 2, 0.01, 2);
  cam.position.set(0, 0, 1);
  cam.lookAt(0, 0, 0);
  return cam;
}
