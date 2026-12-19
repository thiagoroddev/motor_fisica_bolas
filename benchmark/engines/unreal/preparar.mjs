// Benchmark de engines (E11, TASK-SPIKE-028): prepara e compila o projeto Unreal 5.9.
//
// node preparar.mjs                   compila o nucleo_nativo, copia dados e fontes, compila o editor e importa os GLBs
// node preparar.mjs --sem-importar    idem, sem rodar o importador (os .uasset de /Game/Gerado já existem)
// node preparar.mjs --exportar        também gera o executável Linux Shipping em exportado/
//
// Tudo o que este script gera fica no .gitignore local (benchmark/engines/unreal/.gitignore): ele refaz.
// UE_RAIZ aponta a instalação da engine; o padrão é a do mantenedor.
import { execFileSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const aqui = dirname(fileURLToPath(import.meta.url));
const bench = resolve(aqui, '../..');
const raiz = resolve(bench, '..');
const alvo = join(raiz, 'target/lab-nativo');
const projeto = join(aqui, 'projeto');
const uproject = join(projeto, 'E11Unreal.uproject');
const dados = join(projeto, 'Content/E11Dados');
const fontes = join(projeto, 'Saved/E11Fontes');
const ue = process.env.UE_RAIZ ?? '/run/media/thiagorod/HD-Ubuntu/repo-outros-ubuntu/Engines/UnrealEngine_5.9.0';
const args = process.argv.slice(2);
const exportar = args.includes('--exportar');
const semImportar = args.includes('--sem-importar');
// 4 ações em paralelo: com 14 GB de RAM nenhum passo passou de 3,8 GB (onda 0).
const paralelo = '-MaxParallelActions=4';

const copiar = (de, para) => {
  mkdirSync(dirname(para), { recursive: true });
  copyFileSync(de, para);
};
const rodar = (bin, argumentos, extraEnv = {}) =>
  execFileSync(bin, argumentos, { stdio: 'inherit', env: { ...process.env, ...extraEnv } });

// A cena do E2 (cena.json, bola.json, glifos) é saída de laboratório fora do git. Num worktree ela só existe
// na pasta principal do repositório, então procura lá também.
function acharCenaE2() {
  const relativo = '.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena';
  const candidatos = [join(raiz, relativo)];
  try {
    const comum = execFileSync('git', ['-C', raiz, 'rev-parse', '--path-format=absolute', '--git-common-dir'])
      .toString().trim();
    candidatos.push(join(dirname(comum), relativo));
  } catch { /* fora de um repositório git: fica só a raiz */ }
  return candidatos.find((c) => existsSync(join(c, 'cena.json')));
}

if (!existsSync(join(ue, 'Engine/Build/BatchFiles/RunUAT.sh'))) {
  console.error(`Unreal 5.9 não encontrado em ${ue} (defina UE_RAIZ)`);
  process.exit(2);
}
const cenaE2 = acharCenaE2();
if (!cenaE2) {
  console.error('falta a cena do E2 (.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena)');
  process.exit(2);
}

// 1. Dados lidos em tempo de execução (fora do .pak: DirectoriesToAlwaysStageAsNonUFS em DefaultGame.ini).
for (const f of ['cena.json', 'bola/bola.json', 'bola/glifos_sdf.png']) copiar(join(cenaE2, f), join(dados, f));
copiar(join(bench, 'contrato/painel.json'), join(dados, 'painel.json'));
copiar(join(raiz, 'assets/sorteio/globo_stresa.json'), join(dados, 'globo_stresa.json'));
console.log(`dados copiados em ${dados}`);

// A hierarquia dos nós do GLB (nome, malha, pai, TRS em eixos glTF). O importador traz cada malha no espaço
// local dela (bBakeMeshes = false); o C++ monta os atores com estas transformações e anima as peças em volta
// do pivô de cada nó, como a Unity e a Godot fazem com a árvore do glTF.
function nosDoGlb(arquivo) {
  const glb = readFileSync(arquivo);
  if (glb.readUInt32LE(0) !== 0x46546c67) throw new Error(`${arquivo} não é GLB`);
  const tamanhoJson = glb.readUInt32LE(12);
  const gltf = JSON.parse(glb.subarray(20, 20 + tamanhoJson).toString('utf8'));
  const pai = new Map();
  (gltf.nodes ?? []).forEach((n, i) => (n.children ?? []).forEach((f) => pai.set(f, i)));
  const nome = (i) => gltf.nodes[i].name ?? `no_${i}`;
  return (gltf.nodes ?? []).map((n, i) => ({
    nome: nome(i),
    malha: n.mesh === undefined ? null : (gltf.meshes[n.mesh].name ?? `malha_${n.mesh}`),
    pai: pai.has(i) ? nome(pai.get(i)) : null,
    t: n.translation ?? [0, 0, 0],
    r: n.rotation ?? [0, 0, 0, 1],
    s: n.scale ?? [1, 1, 1],
    ...(n.matrix ? { matriz: n.matrix } : {}),
  }));
}
for (const [glb, saida] of [['globo_stresa_th.glb', 'globo_nos.json'], ['estudio_tv.glb', 'estudio_nos.json']]) {
  const nos = nosDoGlb(join(raiz, 'assets/sorteio', glb));
  mkdirSync(dados, { recursive: true });
  writeFileSync(join(dados, saida), JSON.stringify(nos));
  console.log(`${saida}: ${nos.length} nós (${nos.filter((n) => n.matriz).length} com matriz)`);
}

// 2. Fontes do importador: GLBs enxutos, HDR do IBL e áudio.
copiar(join(raiz, 'assets/sorteio/globo_stresa_th.glb'), join(fontes, 'globo.glb'));
copiar(join(raiz, 'assets/sorteio/estudio_tv.glb'), join(fontes, 'estudio.glb'));
copiar(join(raiz, 'assets/sorteio/estudio_tv_ibl.hdr'), join(fontes, 'estudio_tv_ibl.hdr'));
for (const audio of ['trilha_sorteio.ogg', 'sfx_inicio.ogg', 'sfx_captura.ogg', 'sfx_conclusao.ogg']) {
  copiar(join(raiz, 'assets/sorteio/audio', audio), join(fontes, 'audio', audio));
}

// A esfera da bola: UV de 40 setores × 24 pilhas e raio de bola.json (2,5 cm), a mesma malha da Unity
// (CriarEsferaUv), para a carga de vértices ser igual. Em OBJ, porque o Interchange o importa sem plugin.
function esferaObj(raioM, setores = 40, pilhas = 24) {
  // O importador de OBJ do Unreal exige UV em toda face (ensure em InterchangeOBJTranslator.cpp): vt = (u, v).
  const v = [];
  const n = [];
  const t = [];
  for (let i = 0; i <= pilhas; i++) {
    const phi = (i / pilhas) * Math.PI;
    for (let j = 0; j <= setores; j++) {
      const theta = (j / setores) * Math.PI * 2;
      const d = [Math.sin(phi) * Math.cos(theta), Math.cos(phi), Math.sin(phi) * Math.sin(theta)];
      n.push(`vn ${d.map((c) => c.toFixed(6)).join(' ')}`);
      v.push(`v ${d.map((c) => (c * raioM).toFixed(7)).join(' ')}`);
      t.push(`vt ${(j / setores).toFixed(6)} ${(1 - i / pilhas).toFixed(6)}`);
    }
  }
  const f = [];
  const largura = setores + 1;
  const vtx = (k) => `${k}/${k}/${k}`;
  for (let i = 0; i < pilhas; i++) {
    for (let j = 0; j < setores; j++) {
      const a = i * largura + j + 1;
      const b = a + largura;
      f.push(`f ${vtx(a)} ${vtx(b)} ${vtx(a + 1)}`, `f ${vtx(b)} ${vtx(b + 1)} ${vtx(a + 1)}`);
    }
  }
  return ['# E11 · esfera da bola (gerada pelo preparar.mjs)', 'o esfera_bola', ...v, ...t, ...n, ...f, ''].join('\n');
}
const raioBola = JSON.parse(readFileSync(join(cenaE2, 'bola/bola.json'), 'utf8')).raio_m;
writeFileSync(join(fontes, 'esfera_bola.obj'), esferaObj(raioBola));
copiar(join(cenaE2, 'bola/glifos_sdf.png'), join(fontes, 'glifos_sdf.png'));

// 3. Física: nucleo_nativo (ABI C multi-globo) como biblioteca ThirdParty do módulo E11Unreal.
// O cdylib do Rust sai sem DT_SONAME; sem ele, o linker do UBT grava o caminho absoluto da .so no executável
// e o pacote só abre nesta máquina. O soname faz o DT_NEEDED ser só o nome, achado pelo rpath ${ORIGIN}.
rodar('cargo', ['rustc', '--release', '--lib', '--manifest-path', join(bench, 'nucleo_nativo/Cargo.toml'),
  '--target-dir', alvo, '--', '-C', 'link-arg=-Wl,-soname,libnucleo_nativo.so']);
copiar(join(alvo, 'release/libnucleo_nativo.so'), join(projeto, 'ThirdParty/NucleoNativo/Linux/libnucleo_nativo.so'));
console.log('linux: ThirdParty/NucleoNativo/Linux/libnucleo_nativo.so atualizado');

// 4. Módulo C++ do editor (o importador e os commandlets rodam nele).
const build = join(ue, 'Engine/Build/BatchFiles/Linux/Build.sh');
rodar(build, ['E11UnrealEditor', 'Linux', 'Development', `-Project=${uproject}`, paralelo]);

// 5. Importação headless dos GLBs, do HDR e do áudio para /Game/Gerado.
const editorCmd = join(ue, 'Engine/Binaries/Linux/UnrealEditor-Cmd');
if (!semImportar) {
  // /Game/Gerado sai inteiro do importador: reimportar por cima dá colisão de nome no Interchange (o material
  // 'estrutura' da importação anterior barra a malha 'estrutura'). Apagar e refazer é o mesmo que um clone limpo.
  rmSync(join(projeto, 'Content/Gerado'), { recursive: true, force: true });
  const marcador = join(fontes, 'importado.json');
  const inicio = Date.now() / 1000;
  try {
    rodar(editorCmd, [uproject, '-run=pythonscript', `-script=${join(aqui, 'ferramentas/importar.py')} ${fontes}`,
      // Com renderizador: o importador compila o M_BolaSDF (e o nó Custom com o BolaSDF.ush) na hora.
      '-unattended', '-nosplash', '-AllowCommandletRendering']);
  } catch {
    // O editor sai com 1 se algum erro foi logado, mesmo com a importação completa (ver importar.py).
  }
  const feito = existsSync(marcador) ? JSON.parse(readFileSync(marcador, 'utf8')) : null;
  if (!feito || feito.quando < inicio) {
    console.error('a importação não terminou: veja o log do UnrealEditor-Cmd acima');
    process.exit(1);
  }
  console.log(`importação: ${JSON.stringify(feito.assets)}`);
}

// 6. Executável Linux Shipping (opcional).
if (exportar) {
  const saida = join(aqui, 'exportado');
  rodar(join(ue, 'Engine/Build/BatchFiles/RunUAT.sh'), [
    'BuildCookRun', `-project=${uproject}`, '-platform=Linux', '-clientconfig=Shipping',
    '-build', '-cook', '-stage', '-pak', '-archive', `-archivedirectory=${saida}`,
    `-UbtArgs=${paralelo}`, '-unattended', '-utf8output',
  ]);
  const sh = join(saida, 'Linux/E11Unreal.sh');
  if (!existsSync(sh)) {
    console.error(`o BuildCookRun não gerou ${sh}`);
    process.exit(1);
  }
  const tamanho = (pasta) => readdirSync(pasta, { withFileTypes: true }).reduce((soma, e) => {
    const p = join(pasta, e.name);
    return soma + (e.isDirectory() ? tamanho(p) : statSync(p).size);
  }, 0);
  console.log(`linux: ${sh} (${(tamanho(join(saida, 'Linux')) / 1048576).toFixed(0)} MiB)`);
}
