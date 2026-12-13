// E2 · F2 (TASK-SPIKE-005): prepara os modelos da cena de referencia em duas versoes.
//
//   universal    glTF 2.0 sem extensao de compressao. Canonica: Bevy 0.20 (que nao le meshopt,
//                quantizacao nem KTX2), Unity, Unreal e Godot nativos.
//   web-compacta meshopt + quantizacao (EXT_meshopt_compression, KHR_mesh_quantization), para as
//                engines web que leem essas extensoes (Three.js, Babylon.js).
//
// Os dois passam no validador da Khronos. Os nomes dos nos animados pela fisica e os extras
// (comprimento_repouso_m da mola) sao conferidos depois de cada transformacao.
//
// Uso: node preparar.mjs   (a partir desta pasta; a raiz do repositorio e' achada pelo caminho)

import { readFileSync, writeFileSync, mkdirSync, copyFileSync } from 'node:fs'
import { dirname, join, relative } from 'node:path'
import { fileURLToPath } from 'node:url'
import { gzipSync, brotliCompressSync, constants as zc } from 'node:zlib'
import { NodeIO } from '@gltf-transform/core'
import { ALL_EXTENSIONS } from '@gltf-transform/extensions'
import { dedup, prune, weld, meshopt } from '@gltf-transform/functions'
import { MeshoptDecoder, MeshoptEncoder } from 'meshoptimizer'
import validator from 'gltf-validator'

const AQUI = dirname(fileURLToPath(import.meta.url))
const RAIZ = join(AQUI, '../../../../..')
const ASSETS = join(RAIZ, 'assets/sorteio')
const SAIDA_WEB = join(AQUI, '../web/cena')
const SAIDA_MEDIDAS = join(AQUI, '../../saida/cena')

/** Modelos que a cena do app carrega (src/sorteio/mod.rs: MODELO_GLOBO, MODELO_ESTUDIO). */
const MODELOS = [
  { nome: 'globo', arquivo: 'globo_stresa_th.glb' },
  { nome: 'estudio', arquivo: 'estudio_tv.glb' },
]

/** Nos que a fisica move (src/sorteio/mod.rs: marcar_pecas_do_modelo e marcar_pecas_moveis). */
const NOS_ANIMADOS = [
  'roda_de_pas', 'agitador', 'travas', 'catraca_rotativa', 'pino_trava',
  'pistao_catraca_corpo', 'pistao_catraca_haste', 'pistao_catraca_mola',
]

await MeshoptDecoder.ready
await MeshoptEncoder.ready
const io = new NodeIO()
  .registerExtensions(ALL_EXTENSIONS)
  .registerDependencies({ 'meshopt.decoder': MeshoptDecoder, 'meshopt.encoder': MeshoptEncoder })

const tamanhos = (bytes) => ({
  bruto: bytes.length,
  gzip: gzipSync(bytes, { level: 9 }).length,
  brotli: brotliCompressSync(bytes, {
    params: { [zc.BROTLI_PARAM_QUALITY]: 11, [zc.BROTLI_PARAM_SIZE_HINT]: bytes.length },
  }).length,
})

const conferirNos = (doc, modelo, versao) => {
  const nomes = new Set(doc.getRoot().listNodes().map((n) => n.getName()))
  if (modelo.nome !== 'globo') return []
  const faltam = NOS_ANIMADOS.filter((n) => !nomes.has(n))
  if (faltam.length) throw new Error(`${modelo.arquivo} (${versao}) perdeu nos animados: ${faltam.join(', ')}`)
  const mola = doc.getRoot().listNodes().find((n) => n.getName() === 'pistao_catraca_mola')
  if (!(mola.getExtras()?.comprimento_repouso_m > 0)) {
    throw new Error(`${modelo.arquivo} (${versao}) perdeu o extra comprimento_repouso_m da mola`)
  }
  return NOS_ANIMADOS
}

const validar = async (bytes, nome) => {
  const r = await validator.validateBytes(new Uint8Array(bytes), {
    uri: nome,
    externalResourceFunction: () => Promise.reject(new Error('sem recursos externos')),
  })
  return {
    erros: r.issues.numErrors,
    avisos: r.issues.numWarnings,
    infos: r.issues.numInfos,
    mensagens: r.issues.messages.filter((m) => m.severity <= 1).slice(0, 8).map((m) => `${m.code}: ${m.message}`),
  }
}

/** Conta o que e' desenhado: cada no com malha conta a malha inteira, mesmo quando o dedup a compartilha. */
const contar = (doc) => {
  let triangulos = 0
  let vertices = 0
  for (const no of doc.getRoot().listNodes()) {
    for (const prim of no.getMesh()?.listPrimitives() ?? []) {
      const pos = prim.getAttribute('POSITION')
      vertices += pos.getCount()
      triangulos += (prim.getIndices()?.getCount() ?? pos.getCount()) / 3
    }
  }
  return { nos: doc.getRoot().listNodes().length, malhas: doc.getRoot().listMeshes().length, vertices, triangulos }
}

/** Pose local (translacao, rotacao, escala) de cada no animado, pelo nome. */
const poseDosAnimados = (doc) =>
  Object.fromEntries(
    doc.getRoot().listNodes()
      .filter((n) => NOS_ANIMADOS.includes(n.getName()))
      .map((n) => [n.getName(), [...n.getTranslation(), ...n.getRotation(), ...n.getScale()]]),
  )

/**
 * TASK-SPIKE-007: a quantizacao das posicoes (meshopt) grava a transformacao que desfaz a
 * quantizacao no no' da malha. Num no' sem filhos ela vai para o proprio no', e a pose dele deixa de
 * ser a do contrato de cena (cena.json -> animacao: "posicoes de no' sao locais ao pai, como no .glb");
 * num no' com filhos a glTF-Transform ja' poe a malha num filho. Aqui todo no' animado passa a malha
 * para um filho <nome>_malha sem transformacao, e a quantizacao so' mexe no filho.
 */
const separarMalhasAnimadas = (doc) => {
  for (const no of doc.getRoot().listNodes()) {
    const malha = no.getMesh()
    if (!malha || !NOS_ANIMADOS.includes(no.getName())) continue
    const filho = doc.createNode(`${no.getName()}_malha`).setMesh(malha)
    no.setMesh(null).addChild(filho)
  }
}

/** A pose dos nos animados nao pode mudar na versao compacta (tolerancia de float32). */
const conferirPoses = (doc, antes) => {
  const depois = poseDosAnimados(doc)
  for (const [nome, pose] of Object.entries(antes)) {
    const dif = Math.max(...pose.map((v, i) => Math.abs(v - depois[nome][i])))
    if (!(dif < 1e-6)) throw new Error(`a versao compacta mudou a pose do no' animado ${nome} (diferenca ${dif})`)
  }
}

// A universal e' o arquivo original, so validado: regravado pela glTF-Transform (dedup/prune), o .glb
// ficava menor bruto mas maior em gzip/brotli, porque os atributos saem intercalados por vertice e
// comprimem pior que os blocos separados que o Blender exporta (medido: globo 1262 -> 1526 KiB brotli).
const VERSOES = {
  universal: null,
  'web-compacta': async (doc) => {
    const poses = poseDosAnimados(doc)
    separarMalhasAnimadas(doc)
    await doc.transform(
      dedup(),
      prune({ keepLeaves: true, keepAttributes: true }),
      weld(),
      meshopt({ encoder: MeshoptEncoder, level: 'medium' }),
    )
    conferirPoses(doc, poses)
  },
}

mkdirSync(SAIDA_MEDIDAS, { recursive: true })
const relatorio = { gerado_em: new Date().toISOString(), modelos: [] }

for (const modelo of MODELOS) {
  const caminho = join(ASSETS, modelo.arquivo)
  const original = readFileSync(caminho)
  const docOriginal = await io.read(caminho)
  const linha = {
    modelo: modelo.nome,
    origem: relative(RAIZ, caminho),
    original: { ...tamanhos(original), ...contar(docOriginal), extensoes: docOriginal.getRoot().listExtensionsUsed().map((e) => e.extensionName) },
    versoes: {},
  }
  for (const [versao, aplicar] of Object.entries(VERSOES)) {
    const doc = await io.read(caminho)
    if (aplicar) await aplicar(doc)
    const nosConferidos = conferirNos(doc, modelo, versao)
    const bytes = aplicar ? Buffer.from(await io.writeBinary(doc)) : original
    const destino = join(SAIDA_WEB, versao, `${modelo.nome}.glb`)
    mkdirSync(dirname(destino), { recursive: true })
    writeFileSync(destino, bytes)
    const releitura = await io.readBinary(new Uint8Array(bytes))
    linha.versoes[versao] = {
      arquivo: relative(join(AQUI, '..'), destino),
      ...tamanhos(bytes),
      ...contar(releitura),
      extensoes: releitura.getRoot().listExtensionsUsed().map((e) => e.extensionName),
      nos_animados_conferidos: nosConferidos.length,
      validador: await validar(bytes, `${versao}/${modelo.nome}.glb`),
    }
  }
  relatorio.modelos.push(linha)
}

// A luz ambiente vai como esta: equirretangular RGBE 512x256 (Radiance .hdr), lida pelas tres engines web.
const hdr = join(ASSETS, 'estudio_tv_ibl.hdr')
copyFileSync(hdr, join(SAIDA_WEB, 'estudio_tv_ibl.hdr'))
relatorio.ibl = { origem: relative(RAIZ, hdr), ...tamanhos(readFileSync(hdr)) }

writeFileSync(join(SAIDA_MEDIDAS, 'modelos.json'), JSON.stringify(relatorio, null, 2) + '\n')

const kib = (n) => (n / 1024).toFixed(1).replace('.', ',')
console.log('modelo   versao         bruto KiB   gzip KiB  brotli KiB   triang.   valid.(err/av)')
for (const m of relatorio.modelos) {
  const fila = [['original', m.original], ...Object.entries(m.versoes)]
  for (const [v, d] of fila) {
    const val = d.validador ? `${d.validador.erros}/${d.validador.avisos}` : '-'
    console.log(`${m.modelo.padEnd(8)} ${v.padEnd(13)} ${kib(d.bruto).padStart(10)} ${kib(d.gzip).padStart(10)} ${kib(d.brotli).padStart(11)} ${String(Math.round(d.triangulos)).padStart(9)}   ${val}`)
  }
}
for (const m of relatorio.modelos) {
  for (const [v, d] of Object.entries(m.versoes)) {
    for (const msg of d.validador.mensagens) console.log(`  ${m.modelo}/${v}: ${msg}`)
  }
}
console.log(`\nIBL ${kib(relatorio.ibl.bruto)} KiB bruto, ${kib(relatorio.ibl.brotli)} KiB brotli`)
console.log(`medidas: ${relative(RAIZ, join(SAIDA_MEDIDAS, 'modelos.json'))}`)
