// E2 · F2 (TASK-SPIKE-005): monta o contrato de cena v1 (web/cena/cena.json).
//
// O app desenha a cena com valores espalhados pelo codigo Bevy e por um painel grafico que recolore
// luzes e materiais em tempo de execucao. Aqui eles viram dados neutros de engine:
// - os valores transcritos levam a linha de origem (`fonte`) e sao os EFETIVOS na configuracao
//   padrao do app (tema escuro, feixes volumetricos e luzes de area ligados, SSR desligado);
// - os derivados sao calculados: posicao das cameras pela orbita do app, direcao das luzes pelo
//   looking_at, origem dos feixes, conversoes de unidade, geometria do pino e do pistao lida do .glb.
//
// Uso: node montar_cena.mjs   (depois do preparar.mjs; le os modelos de assets/sorteio)

import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { NodeIO } from '@gltf-transform/core'
import { ALL_EXTENSIONS } from '@gltf-transform/extensions'

const AQUI = dirname(fileURLToPath(import.meta.url))
const RAIZ = join(AQUI, '../../../../..')
const ler = (rel) => readFileSync(join(RAIZ, rel), 'utf8')

// ------------------------------------------------------------------ utilidades de vetor

const sub = (a, b) => a.map((v, i) => v - b[i])
const add = (a, b) => a.map((v, i) => v + b[i])
const mul = (a, s) => a.map((v) => v * s)
const dot = (a, b) => a.reduce((s, v, i) => s + v * b[i], 0)
const len = (a) => Math.hypot(...a)
const norm = (a) => mul(a, 1 / len(a))
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
const r6 = (x) => Math.round(x * 1e6) / 1e6
const v6 = (a) => a.map(r6)

/** Quaternion (x, y, z, w) de uma base ortonormal (colunas x, y, z). */
function quatDaBase(x, y, z) {
  const [m00, m10, m20] = x
  const [m01, m11, m21] = y
  const [m02, m12, m22] = z
  const tr = m00 + m11 + m22
  let q
  if (tr > 0) {
    const s = Math.sqrt(tr + 1) * 2
    q = [(m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s]
  } else if (m00 > m11 && m00 > m22) {
    const s = Math.sqrt(1 + m00 - m11 - m22) * 2
    q = [0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s]
  } else if (m11 > m22) {
    const s = Math.sqrt(1 + m11 - m00 - m22) * 2
    q = [(m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s]
  } else {
    const s = Math.sqrt(1 + m22 - m00 - m11) * 2
    q = [(m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s]
  }
  return v6(q)
}

/** `Transform::looking_at(alvo, Y)` do Bevy: o -Z local aponta para o alvo (convencao do glTF). */
function olhandoPara(pos, alvo) {
  const frente = norm(sub(alvo, pos))
  const z = mul(frente, -1)
  const x = norm(cross([0, 1, 0], z))
  const y = cross(z, x)
  return { posicao: v6(pos), alvo: v6(alvo), direcao: v6(frente), rotacao_xyzw: quatDaBase(x, y, z) }
}

const srgbParaLinear = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)
const corSrgb = (rgb) => ({ srgb: rgb, linear: v6(rgb.map(srgbParaLinear)) })
const corLinear = (rgb) => ({ linear: v6(rgb) })

// ------------------------------------------------------------------ fontes do app

/** Le um `const NOME: tipo = valor;` de um arquivo Rust (falha se sumir). */
function constRust(rel, nome) {
  const m = ler(rel).match(new RegExp(`const ${nome}: f(?:32|64) = ([-0-9.e_]+);`))
  if (!m) throw new Error(`${nome} sumiu de ${rel}`)
  return Number(m[1].replaceAll('_', ''))
}

/** Linha (1-based) onde um trecho aparece num arquivo, para a referencia `fonte`. */
function linha(rel, trecho) {
  const i = ler(rel).indexOf(trecho)
  if (i < 0) throw new Error(`trecho sumiu de ${rel}: ${trecho}`)
  return `${rel}:${ler(rel).slice(0, i).split('\n').length}`
}

const GUI = 'src/sorteio/graficos_ui.rs'
const MOD = 'src/sorteio/mod.rs'
const config = JSON.parse(ler('assets/sorteio/globo_stresa.json'))
const centro = config.centro_m
const focoLuz = [0, centro[1], centro[2]]

// Cores dos LEDs padrao (CorLed::Ciano e CorLed::Ouro, ja lineares).
const NEON_1 = [0.06, 0.8, 1.0]
const NEON_2 = [1.0, 0.56, 0.12]
const fonteNeon = linha(GUI, 'Self::Ciano => [0.06, 0.80, 1.0]')

// ------------------------------------------------------------------ cameras

const FOV_VERTICAL_GRAUS = 45
function cameraDaOrbita(nome, alvo, yaw, pitch, distancia, fonte) {
  const dir = [Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch)]
  const pos = add(alvo, mul(dir, distancia))
  const rxz = Math.hypot(pos[0], pos[2])
  if (rxz > 5.65) {
    pos[0] *= 5.65 / rxz
    pos[2] *= 5.65 / rxz
  }
  pos[1] = Math.min(Math.max(pos[1], 0.08), 3.65)
  return {
    nome,
    ...olhandoPara(pos, alvo),
    fov_vertical_graus: FOV_VERTICAL_GRAUS,
    perto_m: 0.1,
    longe_m: 1000,
    orbita: { alvo, yaw, pitch, distancia },
    fonte,
  }
}

const cameras = [
  cameraDaOrbita('plano_aberto', [0, 0.98, 0.05], -0.35, 0.1, 2.15, linha(MOD, 'None => (Vec3::new(0.0, 0.98, 0.05), -0.35, 0.10, 2.15)')),
  cameraDaOrbita('close_catraca', [0, 0.8, 0.14], 1.48, 0.06, 0.72, linha(MOD, 'Some(FocoInicial { preset: 2, distancia })')),
  cameraDaOrbita('frontal', [0, 1.05, 0.05], 0, 0.04, 2.1, linha(MOD, 'Some(FocoInicial { preset: 3, distancia })')),
]

// ------------------------------------------------------------------ luzes

const LM_POR_CD = 4 * Math.PI
const ALVO_ESQ = [0.85, 0.15, -1.05]
const ALVO_DIR = [-0.85, 0.15, -1.05]
function origemDoFeixe(indice, alvo) {
  const raio = constRust(GUI, 'RAIO_TRELICA_HOLOFOTES_M')
  const altura = constRust(GUI, 'ALTURA_HOLOFOTES_M')
  const centroZ = constRust(GUI, 'CENTRO_PALCO_Z_M')
  const avanco = constRust(GUI, 'AVANCO_FEIXE_NA_LENTE_M')
  const ang = ((indice * 36 + 18) * Math.PI) / 180
  const corpo = [raio * Math.sin(ang), altura, centroZ - raio * Math.cos(ang)]
  return add(corpo, mul(norm(sub(alvo, corpo)), avanco))
}

const pontual = (lm) => ({ lumens: lm, candela: r6(lm / LM_POR_CD) })
function spot(nome, papel, cor, lm, alcance, raio, interno, externo, sombra, pos, alvo, fonte) {
  return { nome, tipo: 'spot', papel, cor, intensidade: pontual(lm), alcance_m: alcance, raio_fonte_m: raio, angulo_interno_rad: interno, angulo_externo_rad: externo, sombra, ...olhandoPara(pos, alvo), fonte }
}
function ponto(nome, papel, cor, lm, alcance, raio, pos, fonte) {
  return { nome, tipo: 'ponto', papel, cor, intensidade: pontual(lm), alcance_m: alcance, raio_fonte_m: raio, sombra: false, posicao: v6(pos), fonte }
}
function area(nome, cor, lm, alcance, largura, altura, pos, alvo, fonte) {
  return {
    nome,
    tipo: 'area_retangular',
    papel: 'area',
    cor,
    intensidade: { lumens: lm, nits_lambertiana_um_lado: r6(lm / (Math.PI * largura * altura)) },
    alcance_m: alcance,
    largura_m: largura,
    altura_m: altura,
    ...olhandoPara(pos, alvo),
    fonte,
  }
}

const luzes = [
  spot('key', 'essencial', corSrgb([1.0, 0.97, 0.94]), 460000, 14, 0.16, 0.36, 0.88, true, [-1.95, 3.22, 2.05], focoLuz, `${linha(GUI, 'PapelLuz::SpotKey,')} (intensidade efetiva em ${linha(GUI, 'spot.intensity = if escuro { 460_000.0 }')})`),
  spot('rim', 'essencial', corSrgb([0.95, 0.98, 1.0]), 560000, 3.9, 0.16, 0.4, 1.0, false, [0.2, 3.24, -2.35], focoLuz, `${linha(GUI, 'PapelLuz::SpotRim,')} (intensidade efetiva em ${linha(GUI, 'spot.intensity = if escuro { 560_000.0 }')})`),
  area('softbox_esq', corSrgb([0.96, 0.92, 0.86]), 150000, 12, 1.5, 0.72, [-1.75, 3.62, 1.45], focoLuz, `${linha(GUI, 'PapelLuz::RectSoftboxEsq,')} (efetiva em ${linha(GUI, 'PapelLuz::RectSoftboxEsq => {')})`),
  area('softbox_dir', corLinear(NEON_1), 150000, 12, 1.5, 0.72, [1.75, 3.62, 1.45], focoLuz, `${linha(GUI, 'PapelLuz::RectSoftboxDir,')} (efetiva em ${linha(GUI, 'PapelLuz::RectSoftboxDir => {')})`),
  area('telao', corLinear(NEON_1), 320000, 13, 4.4, 2.3, [0, 1.75, -4.65], [0, 0.9, 0], `${linha(GUI, 'PapelLuz::RectTelao,')} (efetiva em ${linha(GUI, 'PapelLuz::RectTelao => {')})`),
  spot('show_esq', 'show', corLinear(NEON_1), 680000, 14, 0.14, 0.06, 0.23, true, origemDoFeixe(8, ALVO_ESQ), ALVO_ESQ, `${linha(GUI, 'PapelLuz::SpotShowEsq,')} (efetiva em ${linha(GUI, 'PapelLuz::SpotShowEsq => {')})`),
  spot('show_dir', 'show', corLinear(NEON_2), 640000, 14, 0.14, 0.06, 0.23, true, origemDoFeixe(1, ALVO_DIR), ALVO_DIR, `${linha(GUI, 'PapelLuz::SpotShowDir,')} (efetiva em ${linha(GUI, 'PapelLuz::SpotShowDir => {')})`),
  ponto('banho_esq', 'show', corLinear(NEON_2), 160000, 10.5, 0.08, [-2.45, 1.35, -3.15], `${linha(GUI, 'PapelLuz::PointBanhoEsq,')} (efetiva em ${linha(GUI, 'PapelLuz::PointBanhoEsq => {')})`),
  ponto('banho_dir', 'show', corLinear(NEON_1), 160000, 10.5, 0.08, [2.45, 1.35, -3.15], `${linha(GUI, 'PapelLuz::PointBanhoDir,')} (efetiva em ${linha(GUI, 'PapelLuz::PointBanhoDir => {')})`),
  ponto('neon_globo', 'show', corLinear(NEON_1), 2500, 2.8, 0.04, [0, 0.74, -0.18], `${linha(GUI, 'PapelLuz::PointNeonGlobo,')} (efetiva em ${linha(GUI, 'PapelLuz::PointNeonGlobo => {')})`),
]

// ------------------------------------------------------------------ materiais do tema escuro

const regraTema = [
  { papel: 'piso', comeca_com: ['piso_estudio'] },
  { papel: 'podio_topo', comeca_com: ['podio_superior'] },
  { papel: 'podio_base', comeca_com: ['podio_base', 'painel_led_base', 'painel_led_topo'], exceto_se_podio_base_contem: ['led', 'metal'] },
  { papel: 'parede', comeca_com: ['parede_estudio'] },
  { papel: 'teto', comeca_com: ['forro_estudio'] },
  { papel: 'ripado', comeca_com: ['ripa_'] },
  { papel: 'arco', comeca_com: ['arco_tv_', 'forro_rebaixo'], exceto_se_arco_tv_termina_com: ['_led'] },
  { papel: 'telao_led', comeca_com: ['painel_led_central'] },
  { papel: 'led_primario', comeca_com: ['podio_base_led', 'arco_tv_2_led', 'painel_led_friso_inf', 'coluna_led_'] },
  { papel: 'led_secundario', comeca_com: ['podio_led', 'arco_tv_1_led', 'arco_tv_3_led', 'rodape_led', 'forro_sanca_led', 'painel_led_friso_sup'] },
  { papel: 'softbox_luz', comeca_com: ['softbox_luz'] },
  { papel: 'neon_globo_primario', igual_a: ['globo_neon_boca', 'globo_neon_emenda', 'globo_neon_mesa_contorno', 'globo_neon_mesa_rodape', 'globo_neon_vitrine_base', 'tv_mesa_led_base'] },
  { papel: 'neon_globo_secundario', igual_a: ['globo_neon_tubos_topo', 'globo_neon_mesa_quinas'] },
  { papel: 'acrilico_camara', igual_a: ['camara'] },
  { papel: 'acessorio_tv_cam', comeca_com: ['cam_mesa_', 'tv_mesa_'] },
]
const reflectanciaParaIor = (r) => {
  const f0 = Math.sqrt(0.16 * r * r)
  return r6((1 + f0) / (1 - f0))
}
const rugPiso = 0.08
const materiaisTema = {
  piso: { cor_base: corSrgb([0.035, 0.045, 0.072]), rugosidade: rugPiso, metalico: 0.22, clearcoat: 0.92, clearcoat_rugosidade: r6(Math.min(Math.max(rugPiso * 0.55, 0.03), 0.25)) },
  podio_topo: { cor_base: corSrgb([0.075, 0.095, 0.145]), rugosidade: 0.1, metalico: 0.18, clearcoat: 0.88 },
  podio_base: { cor_base: corSrgb([0.055, 0.072, 0.115]), rugosidade: 0.16 },
  parede: { cor_base: corSrgb([0.042, 0.056, 0.092]) },
  teto: { cor_base: corSrgb([0.032, 0.042, 0.07]) },
  ripado: { cor_base: corSrgb([0.085, 0.105, 0.155]) },
  arco: { cor_base: corSrgb([0.16, 0.2, 0.28]), metalico: 0.35, rugosidade: 0.16 },
  telao_led: { emissivo_linear: [0.28, 0.42, 0.68] },
  led_primario: { cor_base: corLinear(NEON_1), emissivo_linear: v6(mul(NEON_1, 5.2)) },
  led_secundario: { cor_base: corLinear(NEON_2), emissivo_linear: v6(mul(NEON_2, 4.8)) },
  softbox_luz: { emissivo_linear: [3.6, 3.6, r6(3.6 * 1.03)] },
  neon_globo_primario: { cor_base: corLinear(NEON_1), emissivo_linear: v6(mul(NEON_1, 7.2)) },
  neon_globo_secundario: { cor_base: corLinear(NEON_2), emissivo_linear: v6(mul(NEON_2, 6.0)) },
  acrilico_camara: { clearcoat: 0.18, reflectancia_bevy: 0.16, ior_equivalente: reflectanciaParaIor(0.16) },
  acessorio_tv_cam: {},
}

// ------------------------------------------------------------------ mapa de animacao

const io = new NodeIO().registerExtensions(ALL_EXTENSIONS)
const globo = await io.read(join(RAIZ, 'assets/sorteio/globo_stresa_th.glb'))
const no = (nome) => {
  const n = globo.getRoot().listNodes().find((x) => x.getName() === nome)
  if (!n) throw new Error(`no ${nome} sumiu do globo`)
  return n
}
const origem = (nome) => no(nome).getTranslation()

const curso = config.captura.calha.curso_pino_m
const yTopo = config.captura.calha.y_pino_topo_m
const meiaAltura = constRust('crates/nucleo_bolas/src/globe.rs', 'PINO_TRAVA_MEIA_ALTURA_M')
const raioPino = constRust('crates/nucleo_bolas/src/globe.rs', 'PINO_TRAVA_RAIO_M')
const yMinMalha = constRust(MOD, 'PINO_MALHA_Y_MIN_M')
const alturaMalha = constRust(MOD, 'PINO_MALHA_ALTURA_M')
const alturaColisor = 2 * (meiaAltura + raioPino)
const escalaPino = alturaColisor / alturaMalha
const origemPinoY = origem('pino_trava')[1]
const deslocPino = yTopo - alturaColisor - (origemPinoY + escalaPino * yMinMalha)

const ESTADOS = ['Carga', 'Soltando bolas', 'Mistura', 'Esperando alinhar', 'Desacelerando', 'Capturando', 'Voltando à rotação', 'Finalizando', 'Concluído']

const animacao = {
  referencial: 'Os indices sao do quadro de estado v1 (F1). Posicoes de no sao locais ao pai (como o Transform do Bevy); "define" substitui a componente, nao compoe com a do .glb.',
  pecas: [
    { no: 'roda_de_pas', quadro: 2, regra: 'rotacao = giro em torno do Z local pelo angulo_roda (rad)', fonte: linha(MOD, 'transform.rotation = Quat::from_rotation_z(angulo);') },
    { no: 'agitador', quadro: 3, regra: 'rotacao = giro em torno do Z local pelo angulo_agitador (rad)', fonte: linha(MOD, 'transform.rotation = Quat::from_rotation_z(angulo);') },
    { no: 'catraca_rotativa', quadro: 4, regra: 'rotacao = giro em torno do X local pelo angulo_catraca (rad)', fonte: linha(MOD, 'transform.rotation = Quat::from_rotation_x(inst.globo.angulo_catraca() as f32);') },
    {
      no: 'pino_trava',
      quadro: 6,
      regra: 'frac = clamp(quadro[6] / curso_m, -1, 0); escala.y = escala; translacao = origem + Y * (deslocamento + frac * curso_m)',
      constantes: { curso_m: curso, escala: r6(escalaPino), deslocamento_m: r6(deslocPino), origem: v6(origem('pino_trava')) },
      fonte: linha(MOD, 'TipoPecaMovel::PinoTrava => {'),
    },
    {
      no: ['pistao_catraca_corpo', 'pistao_catraca_haste', 'pistao_catraca_mola'],
      quadro: 4,
      regra: 'pino = pivo + giroX(angulo_catraca) * (pino_fechado - pivo); repouso = pino_fechado - ancora; atual = pino - ancora; eixo = normalize(atual); giro = rotacao_minima(normalize(repouso) -> eixo). corpo: rotacao = giro * rotacao_original. haste: translacao = pino; rotacao = giro * rotacao_original. mola: translacao = ancora + eixo * |origem_mola - ancora|; rotacao = giro * rotacao_original; escala = (1, 1 + (|atual| - |repouso|) / repouso_mola_m, 1)',
      constantes: {
        pivo: v6(origem('catraca_rotativa')),
        ancora: v6(origem('pistao_catraca_corpo')),
        pino_fechado: v6(origem('pistao_catraca_haste')),
        origem_mola: v6(origem('pistao_catraca_mola')),
        repouso_mola_m: no('pistao_catraca_mola').getExtras().comprimento_repouso_m,
      },
      fonte: linha(MOD, 'fn pose_do_pistao('),
    },
    {
      no: 'travas',
      quadro: null,
      regra: 'translacao = origem + Z * (-0,038 se travas_abertas, senao 0)',
      lacuna: 'travas_abertas nao esta no quadro de estado v1. Ate um quadro v2, as F3 deixam as travas paradas (curso de 38 mm, atras dos tubos) e registram isso.',
      fonte: linha(MOD, 'TipoPecaMovel::Travas => {'),
    },
  ],
  bolas: {
    quadro: 'a partir do indice 14, 7 valores por bola: px, py, pz (m, mundo) e qx, qy, qz, qw',
    numero_da_bola: 'indice k (0..) -> numero k + 1',
    material: 'contrato de bola v1 (bola/bola.json) com a cor da paleta pelo final do numero',
    fonte: linha(MOD, 'base_color_texture: Some(imagens.add(textura_bola(k + 1, cor))),'),
  },
  estados: Object.fromEntries(ESTADOS.map((n, i) => [i, n])),
  abertura_gaveta: 'quadro[5] nao move nenhuma peca no app atual',
}

// ------------------------------------------------------------------ contrato

const cena = {
  versao: 1,
  origem: 'E2 · F2 (TASK-SPIKE-005), gerado por cena/montar_cena.mjs. Valores efetivos da configuracao padrao do app: tema escuro, LEDs ciano e ouro, feixes volumetricos e luzes de area ligados, SSR desligado.',
  renderizacao: {
    primario: 'webgpu',
    recuo: 'webgl2',
    regra: 'usar WebGPU quando navigator.gpu existir e requestAdapter() devolver um adaptador; senao WebGL2. Registrar qual caminho rodou.',
  },
  unidades_e_eixos: {
    gltf: 'metros; destro; Y para cima; a camera olha para -Z local. O nucleo (quadro v1) usa o mesmo referencial, e o globo e o estudio ficam na origem sem transformacao.',
    godot: 'mesmo referencial do glTF (destro, Y para cima, metros): sem conversao.',
    unity: 'canhoto, Y para cima, metros. Use a MESMA conversao do importador dos modelos (o glTFast inverte X: posicao (-x, y, z), rotacao (x, -y, -z, w)) no quadro da fisica.',
    unreal: 'canhoto, Z para cima, centimetros. Use a MESMA conversao do importador glTF (Interchange) no quadro da fisica.',
    luz: 'intensidade do Bevy em lumens. Pontual e spot: candela = lumens / 4pi (o Bevy nao concentra o spot no cone). Area: nits = lumens / (pi * area), emissor lambertiano de um lado (a conferir na F3).',
    cor: 'cores de luz e de material em linear; quando a origem e sRGB, o JSON traz as duas.',
  },
  modelos: {
    universal: ['universal/globo.glb', 'universal/estudio.glb'],
    web_compacta: ['web-compacta/globo.glb', 'web-compacta/estudio.glb'],
    posicao: 'os dois na origem, sem transformacao',
    fonte: linha(MOD, 'Transform::from_xyz(inst.deslocamento_x, 0.0, 0.0),'),
  },
  cameras,
  luzes,
  ambiente: {
    ibl: 'estudio_tv_ibl.hdr',
    formato: 'Radiance RGBE equirretangular 512x256',
    intensidade: 160,
    unidade: 'multiplicador do Bevy sobre o .hdr (GeneratedEnvironmentMapLight.intensity)',
    mapeamento: 'direcao d -> u = atan2(d.x, d.z) / (2pi) + 0,5; v = 0,5 - asin(d.y) / pi (v = 0 no topo). Confira contra a convencao do equirretangular da engine; pode exigir girar o mapa',
    fonte: `${linha(MOD, 'let az = dir.x.atan2(dir.z);')}; intensidade em ${linha(GUI, 'ibl_intensidade: 160.0,')}`,
  },
  exposicao: {
    ev100: 9.7,
    fator_linear: r6(1 / (1.2 * 2 ** 9.7)),
    regra: 'fator = 1 / (1,2 * 2^ev100), o padrao do Bevy (Exposure::EV100_BLENDER); a exposicao extra do color grading e 0',
    emissivo: 'o emissivo NAO sofre a exposicao no Bevy (emissive_exposure_weight 0): os emissivos abaixo ja estao no espaco pos-exposicao',
  },
  pos: {
    essencial: {
      tonemapping: 'ACES fitted',
      bloom: { intensidade: 0.14, reforco_baixa_frequencia: 0.5, limiar: 1.1, suavidade_do_limiar: 0.4, fonte: linha(MOD, 'intensity: 0.14,') },
    },
    efeitos: {
      saturacao: 1.08,
      vinheta: true,
      antialias: 'SMAA',
      nitidez_cas: true,
      ssao: true,
      deband: true,
      fonte: linha(GUI, 'tonemapping: ModoTonemapping::AcesFitted,'),
    },
  },
  neblina: {
    papel: 'show',
    tipo: 'volume',
    so_bevy: 'FogVolume do Bevy; as engines sem volume equivalente omitem os feixes (luzes de papel show) e registram',
    cor: corSrgb([0.92, 0.96, 1.0]),
    densidade: 0.03,
    absorcao: 0.008,
    espalhamento: 0.42,
    assimetria: 0.35,
    intensidade_luz: 10.5,
    caixa: { centro: [0, 1.9, -1.25], tamanho: [8.8, 3.9, 5.4] },
    fonte: linha(GUI, 'FogVolume {'),
  },
  papeis_de_luz: {
    essencial: 'base do visual; toda engine reproduz',
    area: 'luz retangular; onde a engine nao tiver, troque por spot com o mesmo fluxo e registre',
    show: 'feixes de show com neblina volumetrica; o app apaga todos sem a neblina',
  },
  tema: {
    nome: 'escuro',
    classificacao: 'pelo nome do no da malha ou, se nao casar, do no pai (a primeira regra que casar vale)',
    regras: regraTema,
    materiais: materiaisTema,
    fonte: `${linha(GUI, 'fn classificar_nome_malha(')} e ${linha(GUI, 'PapelMaterialCena::Piso => {')}`,
  },
  neon: { primario: corLinear(NEON_1), secundario: corLinear(NEON_2), fonte: fonteNeon },
  bola: 'bola/bola.json',
  animacao,
}

const destino = join(AQUI, '../web/cena/cena.json')
writeFileSync(destino, JSON.stringify(cena, null, 2) + '\n')
console.log(`cena.json: ${cameras.length} cameras, ${luzes.length} luzes, ${regraTema.length} papeis de material, ${animacao.pecas.length} regras de animacao`)
for (const c of cameras) console.log(`  camera ${c.nome.padEnd(14)} posicao ${c.posicao.join(', ')}`)
