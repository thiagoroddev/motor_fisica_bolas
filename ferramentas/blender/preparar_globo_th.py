"""Prepara o modelo 3D modelado pelo mantenedor (o .blend NOME_BLEND_FONTE) para uso com a física do modo --sorteio.

Uso, sem janela:
    blender --background --factory-startup --python-exit-code 1 --python ferramentas/blender/preparar_globo_th.py -- \
        --entrada caminho.blend [--saida caminho.glb] [--render pasta_renders] \
        [--salvar-blend caminho_novo.blend]

Mantém o .blend de origem intacto. Aplica no pipeline:
- Remove objetos ocultos pelo olho/render no Blender (Empty, cilindro-inutil,
  cilindro_buraco_saida_bolas_escondido, eixo-novo, parafuso_flange_11) e a bola de referência
  estática (bola_sorteio_50mm).
- Converte modificadores (Geometry Nodes Array e Mirror), aplica escalas/rotações e recalcula
  normais de peças que tinham escala negativa.
- Troca os parafusos e porcas do addon (`PARAFUSOS_DO_ADDON`, 57% dos triângulos) por sólidos de revolução
  lidos do perfil de cada peça, com a mesma posição, tamanho e material (TASK-REF-008).
- Atribui materiais coerentes às peças sem material, remove slot vazio de camara e corrige
  Roughness fora do intervalo [0, 1]. As laterais do `reservatorio` saem do cinza de `estrutura` para o
  acrílico das peças (TASK-REF-008).
- Prepara os 5 nós animados com nomes exatos, pivôs nos eixos físicos e rotação/escala identidade:
  - roda_de_pas (de roda_de_pas_traseiras, eixo em (0, 0, 1.295))
  - agitador (união de cone_rotor_interno + hastes_agitador_1 + pa_menor_agitador_1, centrado em
    (0, 0, 1.295), sem inclinação de bamboleio e com folga radial limpa dentro da câmara em 360°)
  - travas (de travas_bola_superior, pivô em (0, -0.049, 1.7))
  - catraca_rotativa (união de cadeira + placa-lateral, pivô no eixo de eixo_catraca,
    repouso 0° = fechada, abertura = -48,6° em X sob o furo)
  - pino_trava (de pino-trava-bola-caixa-coletara-principal)
- Executa auditoria geométrica automatizada antes de exportar o GLB (falha se houver violação). Sem
  `--python-exit-code 1` o Blender sai com código 0 mesmo quando a auditoria falha.
"""

import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SORTEIO = os.path.join(RAIZ, "assets", "sorteio")
NOME_BLEND_FONTE = "globo3-catraca-completo-editato-th-2.8.1-atual.blend"  # fora do git, único .blend fonte
SAIDA_PADRAO = os.path.join(SORTEIO, "globo_stresa_th.glb")

CENTRO_GLOBO_BL = Vector((0.0, 0.0, 1.295))
ESCALA_RADIAL_PA = 0.980  # ~7 mm para dentro no raio de 354 mm -> folga limpa > 4 mm da casca
FASE_AGITADOR_GRAUS = 4.0  # alinha o centro angular da pá 0 (+8° -> +12°) ao arco físico (0°..+24°)
GIRO_ABERTURA_CATRACA_GRAUS = -48.6

# Objetos de referência/auxiliares que não fazem parte do ativo exportado.
REMOVER_NOMES = {
    "bola_sorteio_50mm",
    "cilindro-inutil",
    "cilindro_buraco_saida_bolas_escondido",
    "eixo-novo",
    "Empty",
}

MATERIAIS_PADRAO = {
    "cadeira": "acrilico_calha",
    "eixo_catraca": "aco",
    "suporte_catraca": "estrutura",
    "suporte_principal_globo": "estrutura",
    "placa_reforco_suporte_principal": "estrutura",
    "suporte-motor.001": "estrutura",
    "parte_motor": "estrutura",
    "Bolt.001": "aco",
    "Bolt.002": "aco",
    "Bolt.003": "aco",
    "Bolt.004": "aco",
    "Bolt.005": "aco",
}


def argumentos():
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    opts = {"--entrada": None, "--saida": SAIDA_PADRAO, "--render": None, "--salvar-blend": None}
    for chave, valor in zip(args[::2], args[1::2]):
        if chave not in opts:
            raise SystemExit(f"argumento desconhecido: {chave}")
        opts[chave] = os.path.abspath(os.path.expanduser(valor))
    if not opts["--entrada"] or not os.path.isfile(opts["--entrada"]):
        # O .blend fonte fica fora do git; o caminho dele está no README, seção "Modelo 3D do globo".
        raise SystemExit(f"--entrada precisa apontar para {NOME_BLEND_FONTE} (README, \"Modelo 3D do globo\")")
    return opts["--entrada"], opts["--saida"], opts["--render"], opts["--salvar-blend"]


def selecionar_apenas(objs):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    if objs:
        bpy.context.view_layer.objects.active = objs[0]


def remover_objetos_descartaveis():
    removidos = []
    for o in list(bpy.data.objects):
        if (
            o.name in REMOVER_NOMES
            or o.hide_get()
            or o.hide_viewport
            or o.hide_render
            or o.type in {"CAMERA", "LIGHT"}
        ):
            removidos.append(o.name)
            bpy.data.objects.remove(o, do_unlink=True)
    print(f"[TH-2.7] removidos ({len(removidos)}): {sorted(removidos)}")


# Parafusos e porcas do addon (TASK-REF-008): ~131 mil triângulos, 57% do globo, em peças de 6 a 12 mm com
# rosca modelada. Cada peça vira um sólido de revolução lido do perfil dela (raio ao longo do eixo, redondo ou
# sextavado): mesma posição, tamanho e material, com ~1% dos triângulos. Nenhum é colisor nem aparece nos testes.
PARAFUSOS_DO_ADDON = (
    "Bolt_juncao_acrilico_globo",
    "nut_juncao_crilico_globo",
    "Bolt.001",
    "Bolt.002",
    "Bolt.003",
    "Bolt.004",
    "Bolt.005",
)
LADOS_PARAFUSO = 12  # sextavado exato: cantos nos lados pares, meio das faces nos ímpares
PASSO_PERFIL_PARAFUSO_M = 0.00025
TOLERANCIA_PERFIL_PARAFUSO_M = 0.0003
SETORES_SEXTAVADO = 36
FATIAS_MIN_SEXTAVADO = 3  # 0,75 mm
LIMITE_TRIANGULOS_PARAFUSOS = 8_000
LIMITE_TRIANGULOS_GLOBO = 120_000  # o globo se repete até 10 vezes na cena (E11); antes desta tarefa, 228 mil


def _ilhas(bm):
    """Vértices e arestas (pares de coordenadas) de cada parte solta do bmesh."""
    vistos, ilhas = set(), []
    for v in bm.verts:
        if v in vistos:
            continue
        pontos, arestas, pilha = [], set(), [v]
        vistos.add(v)
        while pilha:
            a = pilha.pop()
            pontos.append(a.co.copy())
            for e in a.link_edges:
                arestas.add(e)
                b = e.other_vert(a)
                if b not in vistos:
                    vistos.add(b)
                    pilha.append(b)
        ilhas.append((pontos, [(e.verts[0].co.copy(), e.verts[1].co.copy()) for e in arestas]))
    return ilhas


def _eixo_de_revolucao(pontos):
    """Centro e eixo de uma peça de revolução: o autovetor cujo autovalor destoa dos outros dois.

    Na seção de uma peça girada os dois autovalores do plano são iguais; o do eixo é maior no parafuso
    (comprido) e menor na porca (achatada).
    """
    import numpy as np

    p = np.array([v[:] for v in pontos])
    centro = p.mean(axis=0)
    valores, vetores = np.linalg.eigh(np.cov((p - centro).T))
    i = max(range(3), key=lambda k: abs(valores[k] - (valores.sum() - valores[k]) * 0.5))
    return Vector(centro), Vector(vetores[:, i]).normalized()


def _simplificar_perfil(pontos, tolerancia):
    """Douglas-Peucker em (t, r, sextavado); mantém onde a seção troca de redonda para sextavada."""
    if len(pontos) <= 2:
        return list(pontos)
    (t0, r0, _), (t1, r1, _) = pontos[0], pontos[-1]
    comp = math.hypot(t1 - t0, r1 - r0) or 1e-12

    def distancia(p):
        return abs((t1 - t0) * (r0 - p[1]) - (t0 - p[0]) * (r1 - r0)) / comp

    i_max = max(range(1, len(pontos) - 1), key=lambda i: distancia(pontos[i]))
    if distancia(pontos[i_max]) > tolerancia:
        return _simplificar_perfil(pontos[: i_max + 1], tolerancia)[:-1] + _simplificar_perfil(pontos[i_max:], tolerancia)
    troca = next((i for i in range(1, len(pontos)) if pontos[i][2] != pontos[i - 1][2]), None)
    if troca is None:
        return [pontos[0], pontos[-1]]
    # Os dois lados da troca ficam como anéis próprios, um de cada forma.
    return _simplificar_perfil(pontos[:troca], tolerancia) + _simplificar_perfil(pontos[troca:], tolerancia)


def _peca_de_revolucao(bm_saida, pontos, arestas):
    """Acrescenta ao `bm_saida` a versão simples da peça: anéis de LADOS_PARAFUSO vértices no perfil dela.

    O perfil vem da seção da malha em cada fatia ao longo do eixo (os vértices da fatia e o cruzamento das
    arestas com o meio dela): só os vértices não bastam, porque a parede lisa de uma porca não tem vértice
    no meio e a fatia cairia para o raio do furo.
    """
    centro, eixo = _eixo_de_revolucao(pontos)
    u = eixo.orthogonal().normalized()
    w = eixo.cross(u)

    def local(p):
        d = p - centro
        x, y = d.dot(u), d.dot(w)
        return d.dot(eixo), math.hypot(x, y), math.atan2(y, x)

    t_min = min(local(p)[0] for p in pontos)
    fatias = {}
    for p in pontos:
        t, r, a = local(p)
        fatias.setdefault(int((t - t_min) / PASSO_PERFIL_PARAFUSO_M), []).append((r, a))
    for a, b in arestas:
        ta, tb = (a - centro).dot(eixo), (b - centro).dot(eixo)
        if abs(tb - ta) < 1e-9:
            continue
        lo, hi = min(ta, tb), max(ta, tb)
        for i in range(int((lo - t_min) / PASSO_PERFIL_PARAFUSO_M), int((hi - t_min) / PASSO_PERFIL_PARAFUSO_M) + 1):
            tc = t_min + (i + 0.5) * PASSO_PERFIL_PARAFUSO_M
            if lo <= tc <= hi:
                _, r, ang = local(a.lerp(b, (tc - ta) / (tb - ta)))
                fatias.setdefault(i, []).append((r, ang))

    secoes = []  # (índice da fatia, raio máximo, sextavada, ângulo do canto, quanto o meio da face cai)
    for i in sorted(fatias):
        f = fatias[i]
        r_max, a_max = max(f)
        setores = {}
        for r, a in f:
            s = int((a + math.pi) / math.tau * SETORES_SEXTAVADO) % SETORES_SEXTAVADO
            setores[s] = max(setores.get(s, 0.0), r)
        # Sextavado: no meio das faces o raio cai para cos 30° = 0,87 do canto, e o contorno se repete a cada
        # 60°. A rosca também deixa a seção irregular, mas numa volta só (hélice), e não passa no segundo teste.
        razao = min(setores.values()) / r_max if r_max > 0 else 1.0
        passo_60 = SETORES_SEXTAVADO // 6
        pares = [(r, setores[(k + passo_60) % SETORES_SEXTAVADO]) for k, r in setores.items()
                 if (k + passo_60) % SETORES_SEXTAVADO in setores]
        periodico = bool(pares) and sum(abs(a - b) for a, b in pares) / len(pares) < 0.03 * r_max
        sextavado = len(setores) >= SETORES_SEXTAVADO * 2 // 3 and razao < 0.92 and periodico
        secoes.append([i, r_max, sextavado, a_max, 1.0 - razao])
    # Uma fatia sextavada solta (ponta da rosca) não é cabeça nem porca: vale só sequência de FATIAS_MIN_SEXTAVADO.
    inicio = 0
    while inicio < len(secoes):
        fim = inicio
        while fim + 1 < len(secoes) and secoes[fim + 1][2] == secoes[inicio][2]:
            fim += 1
        if secoes[inicio][2] and fim - inicio + 1 < FATIAS_MIN_SEXTAVADO:
            for k in range(inicio, fim + 1):
                secoes[k][2] = False
        inicio = fim + 1
    sextavadas = [x for x in secoes if x[2]]
    fase = max(sextavadas, key=lambda x: x[4])[3] if sextavadas else 0.0

    perfil = []
    for i, r_max, sextavado, _, _ in secoes:
        t0 = t_min + i * PASSO_PERFIL_PARAFUSO_M
        perfil += [(t0, r_max, sextavado), (t0 + PASSO_PERFIL_PARAFUSO_M, r_max, sextavado)]
    perfil = _simplificar_perfil(perfil, TOLERANCIA_PERFIL_PARAFUSO_M)

    aneis = []
    for t, r, sextavado in perfil:
        anel = []
        for k in range(LADOS_PARAFUSO):
            a = fase + math.tau * k / LADOS_PARAFUSO
            rk = r * math.cos(math.pi / 6.0) if sextavado and k % 2 else r
            anel.append(bm_saida.verts.new(centro + eixo * t + (u * math.cos(a) + w * math.sin(a)) * rk))
        aneis.append(anel)
    for atual, prox in zip(aneis, aneis[1:]):
        for k in range(LADOS_PARAFUSO):
            k1 = (k + 1) % LADOS_PARAFUSO
            bm_saida.faces.new((atual[k], atual[k1], prox[k1], prox[k]))
    bm_saida.faces.new(aneis[0])
    bm_saida.faces.new(list(reversed(aneis[-1])))


def simplificar_parafusos_do_addon():
    """Troca a malha de cada parafuso e porca do addon pela versão de revolução, no mesmo objeto (TASK-REF-008)."""
    depsgraph = bpy.context.evaluated_depsgraph_get()
    antes = depois = 0
    for nome in PARAFUSOS_DO_ADDON:
        o = bpy.data.objects[nome]
        assert len(o.data.materials) == 1, f"{nome}: esperado um material só, há {len(o.data.materials)}"
        antes += sum(len(p.vertices) - 2 for p in o.data.polygons)
        bm = bmesh.new()
        bm.from_object(o, depsgraph)
        bm.transform(o.matrix_world)
        ilhas = _ilhas(bm)
        bm.free()

        novo = bmesh.new()
        for pontos, arestas in ilhas:
            _peca_de_revolucao(novo, pontos, arestas)
        bmesh.ops.recalc_face_normals(novo, faces=novo.faces)
        novo.transform(o.matrix_world.inverted())
        for f in novo.faces:
            f.smooth = True
        malha = bpy.data.meshes.new(nome)
        novo.to_mesh(malha)
        novo.free()
        malha.materials.append(o.data.materials[0])
        malha.set_sharp_from_angle(angle=math.radians(35.0))
        o.data = malha
        tris = sum(len(p.vertices) - 2 for p in malha.polygons)
        depois += tris
        print(f"[TASK-REF-008] {nome}: {len(ilhas)} peças, {tris} triângulos")
    print(f"[TASK-REF-008] parafusos e porcas do addon: {antes} -> {depois} triângulos")


def reservatorio_todo_em_acrilico():
    """As duas laterais do tubo das bolas sorteadas saíam no cinza de `estrutura`; passam ao acrílico das peças."""
    o = bpy.data.objects["reservatorio"]
    nomes = [m.name for m in o.data.materials]
    if "estrutura" not in nomes:
        return
    i_estrutura, i_acrilico = nomes.index("estrutura"), nomes.index("acrilico_das_pecas")
    trocadas = 0
    for p in o.data.polygons:
        if p.material_index == i_estrutura:
            p.material_index = i_acrilico
            trocadas += 1
    o.data.materials.pop(index=i_estrutura)  # o Blender desloca os índices das faces acima do slot tirado
    print(f"[TASK-REF-008] reservatorio: {trocadas} faces de estrutura passaram a acrilico_das_pecas")


# Perfis PBR portáteis (glTF 2.0 + KHR_materials_clearcoat + KHR_materials_ior)
# calibrados pelas fotos reais da Stresa e do estúdio claro da Caixa (TASK-RF-032).
PERFIS_PBR_ESTUDIO = {
    "aco": {
        "Base Color": (0.84, 0.87, 0.91, 1.0),
        "Metallic": 0.98,
        "Roughness": 0.11,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.0,
        "Coat Roughness": 0.04,
    },
    "aluminio": {
        "Base Color": (0.78, 0.81, 0.84, 1.0),
        "Metallic": 0.90,
        "Roughness": 0.24,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.0,
        "Coat Roughness": 0.08,
    },
    # Tinta cinza média com leve verniz (TASK-RF-052): 0,50 linear virava quase branco no sRGB da tela.
    "estrutura": {
        "Base Color": (0.155, 0.165, 0.178, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.56,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.18,
        "Coat Roughness": 0.38,
    },
    # Plástico cinza fosco: foi o da cadeira da catraca até a TASK-RF-056, que a devolveu ao acrílico.
    "plastico_cinza": {
        "Base Color": (0.22, 0.23, 0.245, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.42,
        "Alpha": 1.0,
        "IOR": 1.46,
        "Coat Weight": 0.10,
        "Coat Roughness": 0.30,
    },
    "acrilico": {
        "Base Color": (0.94, 0.98, 1.0, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.025,
        "Alpha": 0.06,
        "IOR": 1.49,
        "Coat Weight": 1.0,
        "Coat Roughness": 0.015,
    },
    "acrilico_das_pas": {
        "Base Color": (0.90, 0.96, 1.0, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.045,
        "Alpha": 0.11,
        "IOR": 1.49,
        "Coat Weight": 1.0,
        "Coat Roughness": 0.025,
    },
    "acrilico_das_pecas": {
        "Base Color": (0.85, 0.94, 1.0, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.065,
        "Alpha": 0.24,
        "IOR": 1.49,
        "Coat Weight": 1.0,
        "Coat Roughness": 0.03,
    },
    "acrilico_calha": {
        "Base Color": (0.78, 0.91, 1.0, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.08,
        "Alpha": 0.34,
        "IOR": 1.49,
        "Coat Weight": 0.90,
        "Coat Roughness": 0.03,
    },
    "acrilico_denso": {
        "Base Color": (0.72, 0.83, 0.94, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.22,
        "Alpha": 0.62,
        "IOR": 1.49,
        "Coat Weight": 0.55,
        "Coat Roughness": 0.06,
    },
    "bordas_do_acrilico": {
        "Base Color": (0.86, 0.95, 1.0, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.16,
        "Alpha": 0.74,
        "IOR": 1.49,
        "Coat Weight": 0.80,
        "Coat Roughness": 0.05,
    },
    # Corpo da mesa em azul-marinho laqueado (TASK-RF-052), com tampo grafite e aro cromado.
    "pedestal": {
        "Base Color": (0.010, 0.034, 0.105, 1.0),
        "Metallic": 0.22,
        "Roughness": 0.28,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.85,
        "Coat Roughness": 0.06,
    },
    # Tampo da mesa em plástico cinza quase preto (TASK-RF-058): o branco perolado da TASK-RF-056 apagava
    # a calha de acrílico nas câmeras ampla e frontal. Mais escuro que o grafite metálico de antes (que se
    # confundia com o suporte cinza médio) e não metálico; o verniz brilhante reflete os LEDs.
    "tampo_mesa": {
        "Base Color": (0.012, 0.013, 0.015, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.32,
        "Alpha": 1.0,
        "IOR": 1.46,
        "Coat Weight": 0.60,
        "Coat Roughness": 0.08,
    },
    "Material.001": {
        "Base Color": (0.035, 0.038, 0.044, 1.0),
        "Metallic": 0.0,
        "Roughness": 0.45,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.10,
        "Coat Roughness": 0.25,
    },
}


def corrigir_materiais():
    # Garante a existência do material dedicado `acrilico_calha` (leitura geométrica nítida na calha/catraca,
    # preservando a transparência cristalina de `acrilico` na cúpula do globo) e `tampo_mesa` (base superior
    # escura da mesa para alto contraste com os acrílicos).
    for nome_novo in ("acrilico_calha", "acrilico_denso", "tampo_mesa", "plastico_cinza"):
        if nome_novo not in bpy.data.materials:
            mat_novo = bpy.data.materials.new(name=nome_novo)
            mat_novo.use_nodes = True

    # Aplica perfis PBR calibrados de estúdio claro e garante Roughness válido em [0, 1].
    for m in bpy.data.materials:
        if m.node_tree and (p := m.node_tree.nodes.get("Principled BSDF")):
            perfil = PERFIS_PBR_ESTUDIO.get(m.name)
            if perfil:
                for entrada, valor in perfil.items():
                    if entrada in p.inputs:
                        p.inputs[entrada].default_value = valor
            r = p.inputs["Roughness"].default_value
            if r < 0.0 or r > 1.0:
                novo = min(max(r, 0.0), 1.0)
                p.inputs["Roughness"].default_value = novo
                print(f"[TH-2.7] material {m.name!r}: Roughness {r:.2f} -> {novo:.2f}")
            if (m.name.startswith("acrilico") or m.name == "bordas_do_acrilico") and hasattr(m, "blend_method"):
                m.blend_method = "BLEND"
    print(f"[TH-2.8.1] perfis PBR de estúdio aplicados ({len(PERFIS_PBR_ESTUDIO)} materiais)")

    # Normaliza geometria e aplica `acrilico_calha` + realce real de bordas cortadas (`bordas_do_acrilico`)
    # na calha, nas placas laterais e no miolo central da catraca (`cadeira`). A cadeira voltou ao acrílico
    # na TASK-RF-056: no plástico cinza ela se confundia com o suporte de ferro pintado.
    # Antes, `min(arestas) < 9 mm` classificava triângulos finos nas faces planas como borda fosca,
    # criando riscos diagonais atravessando o acrílico; agora dissolvemos coplanares, limpamos faces
    # degeneradas, separamos arestas vivas (> 30°) e classificamos por orientação e largura efetiva.
    mat_calha = bpy.data.materials["acrilico_calha"]
    mat_borda = bpy.data.materials["bordas_do_acrilico"]
    for nome_peca in ("caixa-coletara-principal", "placa-lateral", "cadeira"):
        obj = bpy.data.objects.get(nome_peca)
        if not obj or obj.type != "MESH":
            continue
        obj.data.materials.clear()
        obj.data.materials.append(mat_calha)
        obj.data.materials.append(mat_borda)

        bm = bmesh.new()
        bm.from_mesh(obj.data)
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-5)
        bmesh.ops.dissolve_degenerate(bm, dist=1e-5, edges=bm.edges)
        degs = [f for f in bm.faces if f.calc_area() < 1e-8]
        if degs:
            bmesh.ops.delete(bm, geom=degs, context="FACES")
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bmesh.ops.dissolve_limit(
            bm,
            angle_limit=math.radians(1.0),
            use_dissolve_boundaries=False,
            verts=bm.verts,
            edges=bm.edges,
        )
        degs2 = [f for f in bm.faces if f.calc_area() < 1e-8]
        if degs2:
            bmesh.ops.delete(bm, geom=degs2, context="FACES")
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)

        mw = obj.matrix_world
        rot = mw.to_3x3().normalized()
        qtd_bordas = 0
        for f in bm.faces:
            n = (rot @ f.normal).normalized()
            vw = [mw @ v.co for v in f.verts]
            xs = [p.x for p in vw]
            dx = max(xs) - min(xs)
            arestas = [(vw[i] - vw[(i + 1) % len(vw)]).length for i in range(len(vw))]
            max_e = max(arestas) if arestas else 0.0
            area = f.calc_area()
            largura_efetiva = (area / max_e) if max_e > 1e-6 else 0.0

            if nome_peca == "placa-lateral":
                # Chapas planas no plano YZ (|nx| > 0.75) ficam 100% em acrílico limpo;
                # apenas a espessura de corte ao redor da chapa (|nx| <= 0.75) recebe borda lapidada.
                eh_borda = abs(n.x) <= 0.75
                f.smooth = not (abs(n.x) > 0.75)
            elif nome_peca == "cadeira":
                # Faces planas laterais (|nx| > 0.75) e o berço curvo largo (dx > 12 mm) ficam em acrílico limpo;
                # apenas cortes estreitos de chapa (<= 12 mm) recebem borda lapidada.
                eh_borda = abs(n.x) <= 0.75 and dx <= 0.012
                f.smooth = abs(n.x) <= 0.75 and dx > 0.012
            else:
                # Calha/caixa coletora: grandes faces de chapa (área >= 3.5 cm² ou largura >= 10 mm)
                # ficam em acrílico limpo; somente tiras estreitas de corte recebem borda lapidada.
                eh_borda = area < 0.00035 and largura_efetiva < 0.010
                f.smooth = False

            if eh_borda:
                f.material_index = 1
                qtd_bordas += 1
            else:
                f.material_index = 0

        # Separa arestas vivas (> 30°) e fronteiras de material para que normais de 90° nunca
        # contaminem o sombreamento plano das chapas translúcidas.
        bm.edges.ensure_lookup_table()
        arestas_vivas = [
            e
            for e in bm.edges
            if len(e.link_faces) == 2
            and (
                e.calc_face_angle(0.0) > math.radians(30.0)
                or e.link_faces[0].material_index != e.link_faces[1].material_index
            )
        ]
        if arestas_vivas:
            bmesh.ops.split_edges(bm, edges=arestas_vivas)

        bmesh.ops.triangulate(bm, faces=bm.faces, quad_method="BEAUTY", ngon_method="BEAUTY")
        degs3 = [f for f in bm.faces if f.calc_area() < 1e-8]
        if degs3:
            bmesh.ops.delete(bm, geom=degs3, context="FACES")

        # Força orientação exata para fora + flat shading em 100% dos triângulos das faces planas YZ
        # de `placa-lateral` e `cadeira` (elimina qualquer normal invertida por arestas não-manifold).
        bm.normal_update()
        corrigidas = 0
        if nome_peca == "placa-lateral":
            for f in bm.faces:
                n = (rot @ f.normal).normalized()
                if abs(n.x) > 0.75:
                    f.smooth = False
                    f.material_index = 0
                    cx = (mw @ f.calc_center_median()).x
                    sinal_desejado = -1.0 if (cx < -0.033 or (0.0 <= cx < 0.035)) else 1.0
                    if n.x * sinal_desejado < 0.0:
                        f.normal_flip()
                        corrigidas += 1
        elif nome_peca == "cadeira":
            for f in bm.faces:
                n = (rot @ f.normal).normalized()
                if abs(n.x) > 0.75:
                    f.smooth = False
                    f.material_index = 0
                    cx = (mw @ f.calc_center_median()).x
                    sinal_desejado = -1.0 if cx < 0.0 else 1.0
                    if n.x * sinal_desejado < 0.0:
                        f.normal_flip()
                        corrigidas += 1

        bm.to_mesh(obj.data)
        obj.data.update()
        qtd_total = len(obj.data.polygons)
        bm.free()
        print(
            f"[TASK-RF-043] {nome_peca}: malha normalizada ({qtd_total} tris limpos, "
            f"{qtd_bordas} regiões de borda lapidada, {corrigidas} normais planas corrigidas, 0 degeneradas)"
        )

    # O material do tampo da `mesa` é definido em `refazer_mesa()`, que troca a peça inteira.

    # Limpa slot vazio (None) em camara
    cam = bpy.data.objects["camara"]
    if any(m is None for m in cam.data.materials):
        acrilico = bpy.data.materials["acrilico"]
        for poly in cam.data.polygons:
            if poly.material_index >= len(cam.data.materials) or cam.data.materials[poly.material_index] is None:
                poly.material_index = 0
        while len(cam.data.materials) > 1:
            cam.data.materials.pop()
        cam.data.materials[0] = acrilico
        print("[TH-2.7] camara: slot de material vazio removido")

    # Atribui materiais faltantes
    for nome_obj, nome_mat in MATERIAIS_PADRAO.items():
        o = bpy.data.objects.get(nome_obj)
        if o and o.type == "MESH" and len(o.data.materials) == 0:
            o.data.materials.append(bpy.data.materials[nome_mat])

    # Garante que nenhum mesh fique sem material
    fallback = bpy.data.materials["estrutura"]
    for o in bpy.data.objects:
        if o.type == "MESH" and (len(o.data.materials) == 0 or any(m is None for m in o.data.materials)):
            o.data.materials.clear()
            o.data.materials.append(fallback)
            print(f"[TH-2.7] fallback material aplicado em {o.name!r}")


def aplicar_modificadores():
    convertidos = []
    for o in list(bpy.data.objects):
        if o.type == "MESH" and o.modifiers and not (o.hide_get() or o.hide_viewport or o.hide_render):
            selecionar_apenas([o])
            # convert(target="MESH") avalia Geometry Nodes (Array) e Mirror de uma vez só.
            bpy.ops.object.convert(target="MESH")
            convertidos.append(o.name)
    print(f"[TH-2.7] modificadores aplicados ({len(convertidos)}): {sorted(convertidos)}")


def recalcular_normais(o):
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()


def aplicar_rot_escala(o):
    negativo = o.matrix_world.determinant() < 0.0
    selecionar_apenas([o])
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    o.rotation_mode = "XYZ"
    o.rotation_euler = (0.0, 0.0, 0.0)
    if negativo:
        recalcular_normais(o)
        print(f"[TH-2.7] escala negativa corrigida + normais recalculadas: {o.name!r}")


def definir_origem_mundo(o, ponto_mundo):
    """Move a origem do objeto para `ponto_mundo` sem deslocar os vértices no mundo."""
    delta = ponto_mundo - o.matrix_world.translation
    if delta.length < 1e-9:
        o.location = ponto_mundo
        return
    # Requer rotação/escala já aplicadas (identidade).
    o.data.transform(Matrix.Translation(-delta))
    o.location = ponto_mundo
    o.data.update()


def simetrizar_pas_agitador(pas):
    """Mantém a pá do setor 0 ([-30°, +90°] no plano XZ local) e replica em 120° e 240°
    em torno do eixo Y (eixo do globo), garantindo as 3 pás perfeitamente idênticas."""
    bm = bmesh.new()
    bm.from_mesh(pas.data)
    bm.faces.ensure_lookup_table()

    remover_faces = []
    for f in bm.faces:
        c = f.calc_center_median()
        ang = math.degrees(math.atan2(c.z, c.x)) % 360.0
        if ((ang + 30.0) % 360.0) >= 120.0:
            remover_faces.append(f)
    if remover_faces:
        bmesh.ops.delete(bm, geom=remover_faces, context="FACES")

    # Remove vértices isolados que restaram dos outros dois setores.
    soltos = [v for v in bm.verts if not v.link_faces]
    if soltos:
        bmesh.ops.delete(bm, geom=soltos, context="VERTS")

    # Remove apenas a aba dobrada do lado do buraco (-Z no jogo = y > -0.086 no Blender local),
    # mantendo a borda plana fechada e preservando 100% a aba do lado da boca (+Z).
    geom_corte = list(bm.verts) + list(bm.edges) + list(bm.faces)
    res_corte = bmesh.ops.bisect_plane(
        bm,
        geom=geom_corte,
        plane_co=(0.0, -0.086, 0.0),
        plane_no=(0.0, 1.0, 0.0),
        clear_outer=True,
    )
    arestas_corte = [g for g in res_corte.get("geom_cut", []) if isinstance(g, bmesh.types.BMEdge)]
    if arestas_corte:
        bmesh.ops.edgenet_fill(bm, edges=arestas_corte)

    base_geom = list(bm.verts) + list(bm.edges) + list(bm.faces)
    for k in (1, 2):
        res = bmesh.ops.duplicate(bm, geom=base_geom)
        verts_dup = [g for g in res["geom"] if isinstance(g, bmesh.types.BMVert)]
        rot = Matrix.Rotation(math.radians(120.0 * k), 4, "Y")
        bmesh.ops.transform(bm, matrix=rot, verts=verts_dup)

    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(pas.data)
    bm.free()
    pas.data.update()
    print(f"[TH-2.8.1] pás simetrizadas (3× setor 0): {len(pas.data.vertices)} verts, {len(pas.data.polygons)} faces")


def _bocas_dos_tubos(bm, acrilico):
    """(cx, cy, raio do furo, lados, ângulo do 1º vértice) da boca de cada tubo, num bmesh em coordenadas
    de mundo: anéis de faces de acrílico em z=2,060, uma parte conectada por tubo."""
    livres = {f for f in bm.faces if f.material_index in acrilico and abs(f.calc_center_median().z - 2.060) < 5e-4}
    bocas = []
    while livres:
        pilha, parte = [livres.pop()], []
        while pilha:
            f = pilha.pop()
            parte.append(f)
            for e in f.edges:
                for g in e.link_faces:
                    if g in livres:
                        livres.remove(g)
                        pilha.append(g)
        vs = {v for f in parte for v in f.verts}
        cx = (min(v.co.x for v in vs) + max(v.co.x for v in vs)) * 0.5
        cy = (min(v.co.y for v in vs) + max(v.co.y for v in vs)) * 0.5
        raio = min(math.hypot(v.co.x - cx, v.co.y - cy) for v in vs)
        internos = [v for v in vs if math.hypot(v.co.x - cx, v.co.y - cy) < raio + 1e-4]
        ang0 = min(math.atan2(v.co.y - cy, v.co.x - cx) % math.tau for v in internos)
        bocas.append((cx, cy, raio, len(internos), ang0))
    return sorted(bocas)


def furar_placa_dos_tubos():
    """A placa de 6 mm no topo do `reservatorio` passa a ter um furo sobre cada tubo (TASK-RF-056).

    Ela tampava a boca dos 10 tubos. Fica como borda superior, que pode receber uma extensão, com a boca
    de cada tubo livre: o furo repete o polígono da parede interna do tubo. A física (`TuboVertical`) já
    não tem tampa em cima. A placa antiga são as faces de `bordas_do_acrilico` acima de z=2,0598 e com
    mais de 8 cm de lado; as bordas lapidadas da boca de cada tubo, logo abaixo, ficam.
    """
    o = bpy.data.objects["reservatorio"]
    mw = o.matrix_world
    materiais = [m.name for m in o.data.materials]
    borda = materiais.index("bordas_do_acrilico")
    acrilico = {i for i, n in enumerate(materiais) if n == "acrilico"}
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bm.transform(mw)
    placa = []
    for f in bm.faces:
        if f.material_index != borda:
            continue
        pts = [v.co for v in f.verts]
        lado = max(max(p.x for p in pts) - min(p.x for p in pts), max(p.y for p in pts) - min(p.y for p in pts))
        if min(p.z for p in pts) >= 2.0598 and lado >= 0.08:
            placa.append(f)
    assert len(placa) >= 6, f"placa dos tubos não encontrada no reservatorio ({len(placa)} faces)"
    pts = [v.co.copy() for f in placa for v in f.verts]
    x0, x1 = min(p.x for p in pts), max(p.x for p in pts)
    y0, y1 = min(p.y for p in pts), max(p.y for p in pts)
    z0, z1 = min(p.z for p in pts), max(p.z for p in pts)
    bmesh.ops.delete(bm, geom=placa, context="FACES")
    bocas = _bocas_dos_tubos(bm, acrilico)
    assert len(bocas) == 10, f"esperadas 10 bocas de tubo, achadas {len(bocas)}"

    def contornos(z):
        retangulo = [bm.verts.new((x, y, z)) for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
        furos = [
            [bm.verts.new((cx + r * math.cos(a0 + math.tau * k / n), cy + r * math.sin(a0 + math.tau * k / n), z))
             for k in range(n)]
            for cx, cy, r, n, a0 in bocas
        ]
        return retangulo, furos

    def laco(vs):
        return [bm.edges.new((vs[k], vs[(k + 1) % len(vs)])) for k in range(len(vs))]

    novas = set()
    camadas = {}
    for z, para_cima in ((z1, True), (z0, False)):
        retangulo, furos = contornos(z)
        camadas[z] = (retangulo, furos)
        arestas = laco(retangulo) + [e for furo in furos for e in laco(furo)]
        cheio = bmesh.ops.triangle_fill(bm, use_beauty=True, use_dissolve=False, edges=arestas)
        for f in cheio["geom"]:
            if isinstance(f, bmesh.types.BMFace):
                f.normal_update()
                if (f.normal.z > 0) != para_cima:
                    f.normal_flip()
                novas.add(f)
    # Laterais da placa e parede de cada furo.
    (ret_c, furos_c), (ret_b, furos_b) = camadas[z1], camadas[z0]
    for cima, baixo in [(ret_c, ret_b)] + list(zip(furos_c, furos_b)):
        for k in range(len(cima)):
            novas.add(bm.faces.new((baixo[k], baixo[(k + 1) % len(baixo)], cima[(k + 1) % len(cima)], cima[k])))
    area_furos = sum(0.5 * n * r * r * math.sin(math.tau / n) for _, _, r, n, _ in bocas)
    area_topo = sum(f.calc_area() for f in novas if f.normal.z > 0.99)
    esperado = (x1 - x0) * (y1 - y0) - area_furos
    assert abs(area_topo - esperado) < 1e-6, f"topo da placa com área {area_topo:.6f}, esperado {esperado:.6f}"
    bmesh.ops.recalc_face_normals(bm, faces=list(novas))
    for f in novas:
        f.material_index = borda
        f.smooth = False
    bm.transform(mw.inverted())
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()
    print(f"[TASK-RF-056] reservatorio: placa do topo refeita com {len(bocas)} furos de {bocas[0][2] * 1000:.1f} mm de raio")


def preparar_agitador():
    cone = bpy.data.objects["cone_rotor_interno"]
    hastes = bpy.data.objects["hastes_agitador_1"]
    pas = bpy.data.objects["pa_menor_agitador_1"]

    ja_preparado = (
        (pas.scale - Vector((1.0, 1.0, 1.0))).length < 1e-4
        and (pas.location - CENTRO_GLOBO_BL).length < 1e-4
    )

    if not ja_preparado:
        # Centraliza hastes e pás no eixo real do globo (0, 0, 1.295) e zera inclinação X/Z (bamboleio).
        for o in (hastes, pas):
            o.rotation_mode = "XYZ"
            o.location = CENTRO_GLOBO_BL.copy()
            o.rotation_euler = (0.0, o.rotation_euler.y, 0.0)
        bpy.context.view_layer.update()

    # Aplica rotação e escala em todas as 3 peças e posiciona a origem de cada uma em CENTRO_GLOBO_BL.
    for o in (cone, hastes, pas):
        aplicar_rot_escala(o)
        definir_origem_mundo(o, CENTRO_GLOBO_BL)

    if not ja_preparado:
        # Aplica escala radial leve em hastes + pás (em torno do eixo Y do Blender = eixo Z do jogo)
        # para folga limpa de > 4 mm dentro da parede da câmara em 360°, e alinha a fase angular
        # das pás ao arco físico de globo_stresa.json (em Blender, -Y corresponde a +Z no jogo).
        escala_radial = Matrix.Diagonal((ESCALA_RADIAL_PA, 1.0, ESCALA_RADIAL_PA, 1.0))
        giro_fase = Matrix.Rotation(math.radians(-FASE_AGITADOR_GRAUS), 4, "Y")
        ajuste_pa = giro_fase @ escala_radial
        for o in (hastes, pas):
            o.data.transform(ajuste_pa)
            o.data.update()

    # Garante simetria rotacional exata de 120° entre as 3 pás editadas.
    simetrizar_pas_agitador(pas)

    # Une tudo no nó canônico "agitador"
    selecionar_apenas([cone, hastes, pas])
    bpy.ops.object.join()
    agitador = bpy.context.view_layer.objects.active
    agitador.name = "agitador"
    agitador.location = CENTRO_GLOBO_BL.copy()
    agitador.rotation_mode = "XYZ"
    agitador.rotation_euler = (0.0, 0.0, 0.0)
    agitador.scale = (1.0, 1.0, 1.0)
    print(f"[TH-2.7] agitador montado: {len(agitador.data.vertices)} verts, {len(agitador.data.polygons)} faces")
    return agitador


def unificar_eixo_catraca(eixo):
    """Remove as duas tampas internas da fenda central de `eixo_catraca` (metade espelhada)
    e une os dois anéis cilíndricos em um único eixo contínuo sem divisão aparente."""
    bm = bmesh.new()
    bm.from_mesh(eixo.data)
    mw = eixo.matrix_world
    xs_neg = [(mw @ v.co).x for v in bm.verts if (mw @ v.co).x < 0.0]
    xs_pos = [(mw @ v.co).x for v in bm.verts if (mw @ v.co).x > 0.0]
    if not xs_neg or not xs_pos:
        bm.free()
        return
    neg_max = max(xs_neg)
    pos_min = min(xs_pos)
    fenda = pos_min - neg_max
    if fenda <= 0.0005:
        bm.free()
        return

    tampas = [
        f
        for f in bm.faces
        if all(abs((mw @ v.co).x - neg_max) < 0.0005 for v in f.verts)
        or all(abs((mw @ v.co).x - pos_min) < 0.0005 for v in f.verts)
    ]
    if len(tampas) != 2:
        bm.free()
        return

    bmesh.ops.delete(bm, geom=tampas, context="FACES_ONLY")
    bm.edges.ensure_lookup_table()
    bordas = [e for e in bm.edges if e.is_boundary]
    if len(bordas) >= 6:
        res = bmesh.ops.bridge_loops(bm, edges=bordas)
        for f in res.get("faces", []):
            f.smooth = True
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(eixo.data)
        eixo.data.update()
        print(
            f"[TH-2.7] eixo_catraca unificado: fenda central de {fenda * 1000.0:.2f} mm fechada "
            f"com {len(res.get('faces', []))} faces contínuas"
        )
    bm.free()


def preparar_catraca():
    eixo = bpy.data.objects["eixo_catraca"]
    unificar_eixo_catraca(eixo)
    eixo_pts = [eixo.matrix_world @ v.co for v in eixo.data.vertices]
    eixo_ctr = Vector(
        (
            0.0,  # eixo X centralizado no plano de simetria do globo
            0.5 * (min(p.y for p in eixo_pts) + max(p.y for p in eixo_pts)),
            0.5 * (min(p.z for p in eixo_pts) + max(p.z for p in eixo_pts)),
        )
    )

    cadeira = bpy.data.objects["cadeira"]
    placa = bpy.data.objects["placa-lateral"]
    for o in (cadeira, placa):
        aplicar_rot_escala(o)
        definir_origem_mundo(o, eixo_ctr)

    selecionar_apenas([cadeira, placa])
    bpy.ops.object.join()
    catraca = bpy.context.view_layer.objects.active
    catraca.name = "catraca_rotativa"
    catraca.location = eixo_ctr.copy()
    catraca.rotation_mode = "XYZ"
    catraca.rotation_euler = (0.0, 0.0, 0.0)
    catraca.scale = (1.0, 1.0, 1.0)
    print(
        f"[TH-2.7] catraca_rotativa montada no pivô mundo (jogo): "
        f"x={eixo_ctr.x:.5f} y={eixo_ctr.z:.5f} z={-eixo_ctr.y:.5f}"
    )
    return catraca


# Cubo traseiro (TASK-RF-052): o cone gira com a roda de pás, sobre um prato onde se prende a raiz de cada
# pá, rente ao fundo do globo (as pás continuam raspando por baixo das bolas); as hastes do agitador ficam
# num tampo no topo do cone, girando ao contrário. Antes, a base das pás (anel e blocos) encostava na flange
# fixa do motor, e o cone girava com as hastes.
CONE_Y_TOPO, CONE_R_TOPO = 0.250, 0.045
CONE_Y_BASE, CONE_R_BASE = 0.300, 0.096
ANGULOS_PAS_RODA = (9.0, 99.0, 189.0, 279.0)  # meio da raiz de cada pá, em graus a partir de +X para +Z
RAIZ_PA_AVANCO_M = 0.015  # só o bastante para a ponta da raiz entrar no prato, longe da flange fixa
RAIZ_PA_FIM_DA_CURVA_M = 0.130  # a partir deste raio a pá segue exatamente como foi modelada
PRATO_Y = (0.298, 0.314)  # prato do cubo da roda: na frente da flange fixa (y=0,327)
PRATO_RAIO_M = 0.105  # perto do cubo físico da roda (raio de 0,10 m em globo_stresa.json)


def _juntar_em(destino, *origens):
    selecionar_apenas([destino, *origens])
    bpy.context.view_layer.objects.active = destino
    bpy.ops.object.join()


def refazer_montagem_do_cubo():
    """Prende cada parte do cubo traseiro só no que gira com ela, longe da flange fixa do motor."""
    cx, cz = CENTRO_GLOBO_BL.x, CENTRO_GLOBO_BL.z
    roda = bpy.data.objects["roda_de_pas"]
    agitador = bpy.data.objects["agitador"]

    def raio(co):
        return math.hypot(co.x - cx, co.z - cz)

    # 1. Roda de pás: tira o anel e os blocos da base (encostavam na flange fixa) e traz a ponta da raiz
    #    de cada pá 1,5 cm para dentro do prato, só perto do cubo (r < 0,13 m).
    bm = bmesh.new()
    bm.from_mesh(roda.data)
    mw = roda.matrix_world
    mw_inv = mw.inverted()
    nomes = [m.name if m else "" for m in roda.data.materials]
    # Anéis da base (estrutura e alumínio) e blocos de raiz até r=0,11 m; as pás em si ficam.
    base_das_pas = [
        f for f in bm.faces
        if nomes[f.material_index] != "acrilico_das_pas"
        and all(raio(mw @ v.co) <= 0.110 and (mw @ v.co).y >= 0.294 for v in f.verts)
    ]
    bmesh.ops.delete(bm, geom=base_das_pas, context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    # O que sobra perto do cubo são as pás e as presilhas delas: tudo acompanha a curva da raiz.
    for v in bm.verts:
        co = mw @ v.co
        r = raio(co)
        if r >= RAIZ_PA_FIM_DA_CURVA_M or co.y < 0.20:
            continue
        t = min(1.0, max(0.0, (RAIZ_PA_FIM_DA_CURVA_M - r) / (RAIZ_PA_FIM_DA_CURVA_M - 0.085)))
        peso = t * t * (3.0 - 2.0 * t)
        v.co = mw_inv @ (co + Vector((0.0, -RAIZ_PA_AVANCO_M * peso, 0.0)))
    bm.to_mesh(roda.data)
    bm.free()
    roda.data.update()

    # 2. O tronco do cone sai do agitador e passa para a roda de pás; o tampo e os encaixes das hastes ficam.
    bm = bmesh.new()
    bm.from_mesh(agitador.data)
    mw = agitador.matrix_world
    nomes = [m.name if m else "" for m in agitador.data.materials]
    tronco = [
        f for f in bm.faces
        if nomes[f.material_index] == "estrutura"
        and all(raio(mw @ v.co) >= CONE_R_TOPO - 0.0005
                and CONE_Y_TOPO - 0.0005 <= (mw @ v.co).y <= CONE_Y_BASE + 0.0005 for v in f.verts)
    ]
    copia = bmesh.new()
    mapa = {}
    for f in tronco:
        vs = []
        for v in f.verts:
            if v not in mapa:
                mapa[v] = copia.verts.new(mw @ v.co)
            vs.append(mapa[v])
        nova = copia.faces.new(vs)
        nova.smooth = f.smooth
    bmesh.ops.delete(bm, geom=tronco, context="FACES")
    bm.to_mesh(agitador.data)
    bm.free()
    agitador.data.update()
    malha_cone = bpy.data.meshes.new("cone_da_roda")
    copia.to_mesh(malha_cone)
    copia.free()
    malha_cone.materials.append(bpy.data.materials["estrutura"])
    obj_cone = bpy.data.objects.new("cone_da_roda", malha_cone)
    roda.users_collection[0].objects.link(obj_cone)

    # 3. Prato do cubo da roda, atrás do cone: a raiz das pás entra nele; parafusos entre as pás.
    mats = ("estrutura", "aluminio", "aco", "motor_borracha")
    _material_detalhe_motor("motor_borracha", (0.025, 0.027, 0.03), 0.0, 0.62)
    prato = _MalhaDetalhe(mats)
    prato.cilindro_y("aluminio", PRATO_RAIO_M, PRATO_Y[0], PRATO_Y[1], cx, cz, segmentos=64)
    prato.anel_y("aluminio", PRATO_RAIO_M - 0.0015, 0.004, PRATO_Y[0] - 0.0012, PRATO_Y[0], cx, cz, segmentos=64)
    for graus in ANGULOS_PAS_RODA:
        for desvio in (-22.0, 22.0):
            a = math.radians(graus + 45.0 + desvio)
            prato.parafuso_y("aco", cx + 0.0995 * math.cos(a), cz + 0.0995 * math.sin(a), PRATO_Y[0] - 0.0012, -1,
                             raio=0.0028, altura=0.0025)
    obj_prato = prato.criar_objeto("prato_da_roda", roda.users_collection[0])
    _juntar_em(roda, obj_cone, obj_prato)

    # 4. Tampo das hastes: frisa escura separando do cone (giram ao contrário) e três parafusos na frente.
    tampo = _MalhaDetalhe(mats)
    tampo.anel_y("motor_borracha", 0.0445, 0.0026, CONE_Y_TOPO - 0.0008, CONE_Y_TOPO + 0.0012, cx, cz, segmentos=48)
    for graus in (60.0, 180.0, 300.0):
        a = math.radians(graus)
        tampo.parafuso_y("aco", cx + 0.033 * math.cos(a), cz + 0.033 * math.sin(a), 0.246, -1, raio=0.0026, altura=0.0025)
    obj_tampo = tampo.criar_objeto("tampo_das_hastes", agitador.users_collection[0])
    _juntar_em(agitador, obj_tampo)
    print("[TASK-RF-052] cubo traseiro: cone e prato com a roda de pás, tampo das hastes")


# Travas dos tubos de carga (TASK-RF-052): no lugar da placa que andava sozinha, um perfil de alumínio fixo
# na borda de trás da base, com uma cabeça por tubo e um bico preto de onde sai um pino de alumínio que
# entra pelo furo lateral do tubo, apontado para a boca do globo. Só os pinos andam (nó `travas`): recolhem
# para dentro das cabeças, para trás, ao abrir.
TUBOS_CARGA = 10
PASSO_TUBOS_M = 0.062
Y_TUBOS = -0.049  # eixo dos tubos (z = 0,049 m no jogo); a boca do globo fica em -Y
RAIO_EXTERNO_TUBO_M = 0.0315
Z_TOPO_BASE_TUBOS = 1.6915  # topo da placa fixa sob os tubos
Z_PINO_TRAVA = 1.6965  # topo do pino em 1,700 m: a mesma altura da placa de física da trava
RAIO_PINO_TRAVA_M = 0.0035
PINO_PASSA_DO_EIXO_M = 0.007  # a ponta do pino fechado passa do meio do tubo
COMPRIMENTO_PINO_M = 0.040
CURSO_PINOS_TRAVA_M = 0.038  # mesmo valor em src/sorteio/mod.rs; a ponta para dentro do bico


def trocar_travas():
    """Perfil fixo atrás dos tubos, com cabeças, bicos e pinos no lugar da placa `travas` (TASK-RF-052).

    As medidas são dadas a partir da parede de trás do tubo (`atras`, crescendo para trás, +Y).
    """
    antiga = bpy.data.objects["travas"]
    colecao = antiga.users_collection[0]
    malha_antiga = antiga.data
    bpy.data.objects.remove(antiga, do_unlink=True)
    bpy.data.meshes.remove(malha_antiga)
    _material_detalhe_motor("motor_borracha", (0.025, 0.027, 0.03), 0.0, 0.62)
    mats = ("aluminio", "aco", "motor_borracha", "bordas_do_acrilico")
    y_tras_tubo = Y_TUBOS + RAIO_EXTERNO_TUBO_M
    z_base = Z_TOPO_BASE_TUBOS

    def atras(distancia):
        return y_tras_tubo + distancia

    fixo = _MalhaDetalhe(mats)
    largura = TUBOS_CARGA * PASSO_TUBOS_M + 0.012
    # Perfil apoiado na borda de trás da placa (y=-0,0055), avançando o bastante para as cabeças
    fixo.caixa("aluminio", (0.0, atras(0.02625), z_base + 0.00425), (largura, 0.0335, 0.0085), chanfro=0.0008)
    for k in range(TUBOS_CARGA):
        x = (k - 0.5 * (TUBOS_CARGA - 1)) * PASSO_TUBOS_M
        # Cabeça retangular sobre o perfil (o pino recolhido cabe dentro dela), com dois parafusos atrás
        fixo.caixa("aluminio", (x, atras(0.025), z_base + 0.0125), (0.023, 0.036, 0.025), chanfro=0.0012, segmentos_chanfro=2)
        for dz in (0.0060, 0.0190):
            fixo.cilindro("aco", 0.0018, (x + 0.0070, atras(0.0430), z_base + dz), (x + 0.0070, atras(0.0440), z_base + dz), segmentos=6)
        # Bico preto que guia o pino até o furo lateral do tubo, com o anel do furo no tubo
        fixo.cilindro("motor_borracha", 0.0045, (x, atras(0.0070), Z_PINO_TRAVA), (x, atras(0.0005), Z_PINO_TRAVA), segmentos=16)
        fixo.anel_y("bordas_do_acrilico", RAIO_PINO_TRAVA_M + 0.0012, 0.0016, atras(-0.0012), atras(0.0008),
                    x, Z_PINO_TRAVA, segmentos=16)
    fixo.criar_objeto("travas_perfil", colecao)

    pinos = _MalhaDetalhe(mats)
    origem = Vector((0.0, Y_TUBOS, Z_PINO_TRAVA))
    y_ponta = Y_TUBOS - PINO_PASSA_DO_EIXO_M
    y_cauda = y_ponta + COMPRIMENTO_PINO_M
    for k in range(TUBOS_CARGA):
        x = (k - 0.5 * (TUBOS_CARGA - 1)) * PASSO_TUBOS_M
        pinos.cilindro("aluminio", RAIO_PINO_TRAVA_M, (x, y_cauda - origem.y, 0.0), (x, y_ponta - origem.y, 0.0), segmentos=12)
    obj = pinos.criar_objeto("travas", colecao)
    obj.location = origem
    print(f"[TASK-RF-052] travas: perfil fixo atrás dos tubos com {TUBOS_CARGA} cabeças e pinos (curso {CURSO_PINOS_TRAVA_M} m)")


def preparar_demais_nos():
    roda = bpy.data.objects["roda_de_pas_traseiras"]
    roda.name = "roda_de_pas"
    aplicar_rot_escala(roda)
    definir_origem_mundo(roda, CENTRO_GLOBO_BL)

    travas = bpy.data.objects["travas_bola_superior"]
    travas.name = "travas"
    aplicar_rot_escala(travas)

    pino = bpy.data.objects["pino-trava-bola-caixa-coletara-principal"]
    pino.name = "pino_trava"
    aplicar_rot_escala(pino)

    # Aplica rotação e escala (e recalcula normais se negativo) em todas as peças estáticas restantes
    animados = {"roda_de_pas", "agitador", "travas", "catraca_rotativa", "pino_trava"}
    for o in sorted(bpy.data.objects, key=lambda x: x.name):
        if o.type == "MESH" and o.name not in animados:
            aplicar_rot_escala(o)


def sanear_malhas_zfighting():
    """Remove faces coplanares duplicadas/ocultas que causam z-fighting no motor e na mesa (TASK-RF-037).

    1. `motor_externo`: o cilindro interno do motor inferior (r = 0,047 m) possui tampas circulares
       em y = +0,3300 m (frente) e y = +0,5500 m (trás) exatamente coplanares com os flanges
       externos (r = 0,053 m), além de faces inferiores em z = 0,6930 m encostadas no tampo da mesa.
    2. `mesa` × `pedestal`: o topo do `pedestal` (z = 0,6780 m) é coplanar com a face inferior da
       `mesa` (z = 0,6780 m), ambos com `use_backface_culling = False`; além disso ambos possuem
       divisórias internas em y ≈ 0,45 m e o pedestal sobressai 10 mm atrás da mesa (y = 0,699 m).
    3. `coletor-zig-zag-caixa`: o topo da caixa (z = 0,6930 m) é coplanar com o tampo da `mesa`;
       recuamos 1,0 mm (z = 0,6920 m) para eliminar qualquer disputa de Z-buffer no tampo.
    """
    # 1. `motor_externo`: remove tampas internas r=0,047 m coplanares em y=0,330 e y=0,550 e bases z=0,693
    motor = bpy.data.objects.get("motor_externo")
    if motor and motor.type == "MESH":
        bm = bmesh.new()
        bm.from_mesh(motor.data)
        mw = motor.matrix_world
        m3 = mw.to_3x3()
        bm.faces.ensure_lookup_table()
        # Agrupa ilhas conectadas para identificar os discos internos de r ≈ 0,047 m (área ≈ 0,0069 m²)
        visitadas = set()
        remover = []
        for f in bm.faces:
            if f.index in visitadas:
                continue
            pilha = [f]
            ilha = []
            while pilha:
                atual = pilha.pop()
                if atual.index in visitadas:
                    continue
                visitadas.add(atual.index)
                ilha.append(atual)
                for e in atual.edges:
                    for lf in e.link_faces:
                        if lf.index not in visitadas:
                            pilha.append(lf)
            # Verifica se a ilha inteira é uma tampa plana circular do motor inferior em y=0,330 ou y=0,550
            ys = [(mw @ v.co).y for ff in ilha for v in ff.verts]
            zs = [(mw @ v.co).z for ff in ilha for v in ff.verts]
            if (max(ys) - min(ys)) < 1e-4 and max(zs) < 0.86:
                y_plano = 0.5 * (min(ys) + max(ys))
                if abs(y_plano - 0.3300) < 5e-4 or abs(y_plano - 0.5500) < 5e-4:
                    rmax = max(
                        math.hypot((mw @ v.co).x, (mw @ v.co).z - 0.773)
                        for ff in ilha
                        for v in ff.verts
                    )
                    if rmax < 0.050:
                        remover.extend(ilha)
        # Remove também faces inferiores ocultas da base do motor encostadas exatamente em z=0,6930
        for f in bm.faces:
            if f in remover:
                continue
            ws = [mw @ v.co for v in f.verts]
            n = (m3 @ f.normal).normalized()
            if n.z < -0.95 and max(v.z for v in ws) <= 0.6935 and min(v.z for v in ws) >= 0.6925:
                remover.append(f)
        qtd_motor = len(remover)
        if remover:
            bmesh.ops.delete(bm, geom=remover, context="FACES")
            bm.to_mesh(motor.data)
            motor.data.update()
        bm.free()
        print(f"[TASK-RF-037] motor_externo: {qtd_motor} faces coplanares/ocultas removidas")

    # 2. `pedestal`: recua fundo traseiro y=0,699 -> 0,685 (sob o tampo da mesa), remove tampa superior
    #    coplanar z=0,6780 e divisória interna y=0,450
    pedestal = bpy.data.objects.get("pedestal")
    if pedestal and pedestal.type == "MESH":
        bm = bmesh.new()
        bm.from_mesh(pedestal.data)
        mw = pedestal.matrix_world
        m3 = mw.to_3x3()
        mw_inv = mw.inverted()
        for v in bm.verts:
            p = mw @ v.co
            if p.y > 0.686:
                p.y = 0.685
                v.co = mw_inv @ p
        remover = []
        for f in bm.faces:
            ws = [mw @ v.co for v in f.verts]
            n = (m3 @ f.normal).normalized()
            # Tampa superior oculta encostada exatamente na face inferior da mesa (z=0,678)
            if abs(n.z) > 0.95 and abs(sum(v.z for v in ws) / len(ws) - 0.678) < 5e-4:
                remover.append(f)
            # Parede interna vertical em y=0,450 criada na extrusão traseira
            elif abs(n.y) > 0.95 and abs(sum(v.y for v in ws) / len(ws) - 0.450) < 2e-3:
                remover.append(f)
        qtd_ped = len(remover)
        if remover:
            bmesh.ops.delete(bm, geom=remover, context="FACES")
        bm.to_mesh(pedestal.data)
        pedestal.data.update()
        bm.free()
        print(f"[TASK-RF-037] pedestal: {qtd_ped} faces coplanares/internas removidas e fundo alinhado sob a mesa")

    # 3. `mesa`: remove divisória interna vertical em y=0,451 (sobra de extrusão) e mescla vértices duplicados
    mesa = bpy.data.objects.get("mesa")
    if mesa and mesa.type == "MESH":
        bm = bmesh.new()
        bm.from_mesh(mesa.data)
        mw = mesa.matrix_world
        m3 = mw.to_3x3()
        remover = []
        for f in bm.faces:
            ws = [mw @ v.co for v in f.verts]
            n = (m3 @ f.normal).normalized()
            if abs(n.y) > 0.95 and abs(sum(v.y for v in ws) / len(ws) - 0.451) < 2e-3:
                remover.append(f)
        qtd_mesa = len(remover)
        if remover:
            bmesh.ops.delete(bm, geom=remover, context="FACES")
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(mesa.data)
        mesa.data.update()
        bm.free()
        print(f"[TASK-RF-037] mesa: {qtd_mesa} faces internas removidas e normais recalculadas")

    # 4. `coletor-zig-zag-caixa`: recua topo z=0,6930 -> 0,6920 para nunca disputar o tampo da mesa
    coletor = bpy.data.objects.get("coletor-zig-zag-caixa")
    if coletor and coletor.type == "MESH":
        bm = bmesh.new()
        bm.from_mesh(coletor.data)
        mw = coletor.matrix_world
        mw_inv = mw.inverted()
        ajustados = 0
        for v in bm.verts:
            p = mw @ v.co
            if abs(p.z - 0.6930) < 5e-4:
                p.z = 0.6920
                v.co = mw_inv @ p
                ajustados += 1
        bm.to_mesh(coletor.data)
        coletor.data.update()
        bm.free()
        print(f"[TASK-RF-037] coletor-zig-zag-caixa: {ajustados} vértices superiores recuados 1 mm sob o tampo")


# Detalhes mecânicos do motor (TASK-RF-050): só visual, sem colisor. Coordenadas Z-up do Blender,
# eixos dos dois conjuntos paralelos a Y (para trás do globo).
EIXO_MOTOR_SUPERIOR = (0.0, 1.295)  # (x, z) da caixa de rolamentos no eixo do globo
EIXO_MOTOR_INFERIOR = (0.0, 0.773)  # (x, z) do motor elétrico sobre a mesa
LIMITE_TRIANGULOS_DETALHE_MOTOR = 10_000
PREFIXO_DETALHE_MOTOR = "motor_det_"


class _MalhaDetalhe:
    """Acumula primitivas num único bmesh com um slot de material por nome."""

    def __init__(self, materiais):
        self.bm = bmesh.new()
        self.materiais = list(materiais)

    def _marcar(self, antes, material, suave):
        indice = self.materiais.index(material)
        for f in set(self.bm.faces) - antes:
            f.material_index = indice
            f.smooth = suave

    def cilindro_y(self, material, raio, y0, y1, x, z, segmentos=32, raio_final=None, rot_graus=0.0):
        antes = set(self.bm.faces)
        m = (
            Matrix.Translation(((x, (y0 + y1) * 0.5, z)))
            @ Matrix.Rotation(math.radians(-90.0), 4, "X")
            @ Matrix.Rotation(math.radians(rot_graus), 4, "Z")
        )
        bmesh.ops.create_cone(
            self.bm, cap_ends=True, segments=segmentos, radius1=raio,
            radius2=raio if raio_final is None else raio_final, depth=y1 - y0, matrix=m,
        )
        self._marcar(antes, material, segmentos > 8)

    def cilindro(self, material, raio, inicio, fim, segmentos=12):
        """Cilindro entre dois pontos quaisquer (prensa-cabo, haste do olhal, bico de graxa)."""
        antes = set(self.bm.faces)
        a, b = Vector(inicio), Vector(fim)
        rot = (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4()
        m = Matrix.Translation((a + b) * 0.5) @ rot
        bmesh.ops.create_cone(self.bm, cap_ends=True, segments=segmentos, radius1=raio, radius2=raio,
                              depth=(b - a).length, matrix=m)
        self._marcar(antes, material, segmentos > 8)

    def caixa(self, material, centro, dimensoes, rot_y_graus=0.0, chanfro=0.0, segmentos_chanfro=1):
        antes = set(self.bm.faces)
        m = (
            Matrix.Translation(centro)
            @ Matrix.Rotation(math.radians(rot_y_graus), 4, "Y")
            @ Matrix.Diagonal((*dimensoes, 1.0))
        )
        geo = bmesh.ops.create_cube(self.bm, size=1.0, matrix=m)
        if chanfro > 0.0:
            arestas = list({e for v in geo["verts"] for e in v.link_edges})
            bmesh.ops.bevel(self.bm, geom=arestas, offset=chanfro, segments=segmentos_chanfro, profile=0.5,
                            affect="EDGES", clamp_overlap=True)
        self._marcar(antes, material, segmentos_chanfro > 1)

    def anel_y(self, material, raio, largura_radial, y0, y1, x, z, segmentos=32):
        """Anel de seção retangular em torno de um eixo paralelo a Y (grade, colarinhos, flanges)."""
        antes = set(self.bm.faces)
        r_in, r_out = raio - largura_radial * 0.5, raio + largura_radial * 0.5
        perfil = [(r_in, y0), (r_out, y0), (r_out, y1), (r_in, y1)]
        aneis = []
        for i in range(segmentos):
            a = 2.0 * math.pi * i / segmentos
            c, s = math.cos(a), math.sin(a)
            aneis.append([self.bm.verts.new((x + r * c, y, z + r * s)) for r, y in perfil])
        for i in range(segmentos):
            atual, prox = aneis[i], aneis[(i + 1) % segmentos]
            for k in range(4):
                self.bm.faces.new((atual[k], atual[(k + 1) % 4], prox[(k + 1) % 4], prox[k]))
        self._marcar(antes, material, True)

    def anel_vertical(self, material, centro, raio, espessura, segmentos=16):
        """Olhal de içamento: anel no plano YZ."""
        antes = set(self.bm.faces)
        cx, cy, cz = centro
        aneis = []
        for i in range(segmentos):
            a = 2.0 * math.pi * i / segmentos
            dy, dz = math.cos(a), math.sin(a)
            perfil = []
            for k in range(4):
                b = 2.0 * math.pi * k / 4 + math.pi / 4
                r = raio + espessura * 0.5 * math.cos(b)
                perfil.append(self.bm.verts.new((cx + espessura * 0.5 * math.sin(b), cy + r * dy, cz + r * dz)))
            aneis.append(perfil)
        for i in range(segmentos):
            atual, prox = aneis[i], aneis[(i + 1) % segmentos]
            for k in range(4):
                self.bm.faces.new((atual[k], atual[(k + 1) % 4], prox[(k + 1) % 4], prox[k]))
        self._marcar(antes, material, True)

    def parafuso_y(self, material, x, z, y_base, sentido, raio=0.0035, altura=0.003):
        """Cabeça sextavada com arruela, saindo da face `y_base` no sentido +1 ou -1 de Y."""
        y_arruela = y_base + sentido * 0.0008
        self.cilindro_y(material, raio * 1.4, min(y_base, y_arruela), max(y_base, y_arruela), x, z, segmentos=12)
        y_topo = y_arruela + sentido * altura
        self.cilindro_y(material, raio, min(y_arruela, y_topo), max(y_arruela, y_topo), x, z, segmentos=6, rot_graus=30.0)

    def parafuso_z(self, material, x, y, z_base, raio=0.0035, altura=0.003):
        self.cilindro(material, raio * 1.4, (x, y, z_base), (x, y, z_base + 0.0008), segmentos=12)
        self.cilindro(material, raio, (x, y, z_base + 0.0008), (x, y, z_base + 0.0008 + altura), segmentos=6)

    def criar_objeto(self, nome, colecao):
        malha = bpy.data.meshes.new(nome)
        self.bm.to_mesh(malha)
        self.bm.free()
        for nome_mat in self.materiais:
            malha.materials.append(bpy.data.materials[nome_mat])
        malha.set_sharp_from_angle(angle=math.radians(35.0))
        obj = bpy.data.objects.new(nome, malha)
        colecao.objects.link(obj)
        return obj


def _material_detalhe_motor(nome, cor_rgb, metallic, roughness):
    if (mat := bpy.data.materials.get(nome)) is not None:
        return mat
    mat = bpy.data.materials.new(name=nome)
    mat.use_nodes = True
    bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    bsdf.inputs["Base Color"].default_value = (*cor_rgb, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    return mat


def _cabo_detalhe_motor(nome, pontos, raio, material, colecao, horizontais=()):
    """Cabo por curva de Bézier. Nos pontos de `horizontais` as alças ficam no plano: o trecho deitado
    entre eles fica reto, sem a barriga que a alça automática faz ao descer (TASK-RF-056)."""
    curva = bpy.data.curves.new(nome, "CURVE")
    curva.dimensions = "3D"
    curva.bevel_depth = raio
    curva.bevel_resolution = 1
    curva.resolution_u = 6
    spline = curva.splines.new("BEZIER")
    spline.bezier_points.add(len(pontos) - 1)
    for bp, p in zip(spline.bezier_points, pontos):
        bp.co = p
        bp.handle_left_type = bp.handle_right_type = "AUTO"
    for i in horizontais:
        bp = spline.bezier_points[i]
        anterior, seguinte = Vector(pontos[i - 1]), Vector(pontos[i + 1])
        direcao = (seguinte - anterior).to_2d().normalized().to_3d()
        bp.handle_left_type = bp.handle_right_type = "ALIGNED"
        bp.handle_left = bp.co - direcao * (bp.co - anterior).length / 3.0
        bp.handle_right = bp.co + direcao * (seguinte - bp.co).length / 3.0
    temp = bpy.data.objects.new(nome + "_curva", curva)
    colecao.objects.link(temp)
    avaliado = temp.evaluated_get(bpy.context.evaluated_depsgraph_get())
    malha = bpy.data.meshes.new_from_object(avaliado)
    bpy.data.objects.remove(temp, do_unlink=True)
    bpy.data.curves.remove(curva)
    malha.name = nome
    malha.materials.clear()
    malha.materials.append(material)
    for p in malha.polygons:
        p.use_smooth = True
    obj = bpy.data.objects.new(nome, malha)
    colecao.objects.link(obj)
    return obj


# Braços do suporte do motor (TASK-RF-052): os tubos curvos entravam na carcaça superior. Eles passam
# a terminar na face de uma cinta de fixação em volta da carcaça.
RAIO_CARCACA_SUPERIOR = 0.058
RAIO_CINTA_BRACOS = 0.0645
Y_CINTA_BRACOS = (0.366, 0.452)  # os tubos chegam entre y=0,378 e 0,440


def assentar_bracos_na_carcaca():
    """Corta os braços do suporte (`suporte-motor.001`) na face externa da cinta da carcaça."""
    braco = bpy.data.objects["suporte-motor.001"]
    xs, zs = EIXO_MOTOR_SUPERIOR
    bpy.ops.mesh.primitive_cylinder_add(vertices=64, radius=RAIO_CINTA_BRACOS, depth=0.30,
                                        location=(xs, 0.40, zs), rotation=(math.pi * 0.5, 0.0, 0.0))
    cortador = bpy.context.active_object
    # As faces novas da ponta cortada herdam o material do braço, não um slot vazio.
    cortador.data.materials.append(braco.data.materials[0])
    corte = braco.modifiers.new("corte_na_cinta", "BOOLEAN")
    corte.operation = "DIFFERENCE"
    corte.solver = "EXACT"
    corte.material_mode = "TRANSFER"
    corte.object = cortador
    selecionar_apenas([braco])
    bpy.ops.object.modifier_apply(modifier=corte.name)
    malha = cortador.data
    bpy.data.objects.remove(cortador, do_unlink=True)
    bpy.data.meshes.remove(malha)


def remover_coluna_central():
    """Tira de `motor_externo` a coluna quadrada que subia da mesa atravessando o motor (TASK-RF-054).

    A carcaça superior fica nos dois braços curvos; a coluna era redundante e cortava o motor elétrico.
    """
    motor = bpy.data.objects["motor_externo"]
    mw = motor.matrix_world
    nomes = [m.name if m else "" for m in motor.data.materials]
    bm = bmesh.new()
    bm.from_mesh(motor.data)

    def na_coluna(v):
        co = mw @ v.co
        return abs(co.x) <= 0.0265 and 0.4195 <= co.y <= 0.4605 and 0.692 <= co.z <= 1.266

    coluna = [f for f in bm.faces if nomes[f.material_index] == "estrutura" and all(na_coluna(v) for v in f.verts)]
    bmesh.ops.delete(bm, geom=coluna, context="FACES")
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    bm.to_mesh(motor.data)
    bm.free()
    motor.data.update()
    print(f"[TASK-RF-054] coluna central removida ({len(coluna)} faces)")


# Correia em V (TASK-RF-052): substitui as duas tiras retas do modelo por um laço fechado.
RAIO_POLIA_SUPERIOR = 0.042
RAIO_POLIA_INFERIOR = 0.032
Y_CORREIA = 0.566  # meio da largura das polias (y=0,560 a 0,572)
CORREIA_LARGURA_EXTERNA_M = 0.0100
CORREIA_LARGURA_INTERNA_M = 0.0060
CORREIA_ESPESSURA_M = 0.0055
CORREIA_ASSENTO_M = 0.0015  # quanto a correia entra no canal da polia


def _caminho_correia(c1, r1, c2, r2, pontos_arco_1, pontos_arco_2):
    """Laço de uma correia aberta no plano XZ: (posição, normal para fora) ao longo do contato.

    Nas tangentes externas, a normal n é a mesma nos dois círculos e cumpre n·u = (r1 - r2) / d,
    com u de c1 para c2. A polia 1 abraça 180° + 2β pelo lado de longe (-u); a polia 2, 180° - 2β.
    """
    u = (c2 - c1).normalized()
    perp = Vector((-u.z, 0.0, u.x))
    beta = math.asin((r1 - r2) / (c2 - c1).length)
    n_a = u * math.sin(beta) + perp * math.cos(beta)
    n_b = u * math.sin(beta) - perp * math.cos(beta)
    tau = 2.0 * math.pi

    def angulo(v):
        return math.atan2(v.z, v.x)

    def arco(centro, raio, de, ate, passando_por, n):
        a0 = angulo(de)
        delta = (angulo(ate) - a0) % tau
        if (angulo(passando_por) - a0) % tau > delta:
            delta -= tau
        pontos = []
        for i in range(n + 1):
            a = a0 + delta * i / n
            normal = Vector((math.cos(a), 0.0, math.sin(a)))
            pontos.append((centro + normal * raio, normal))
        return pontos

    # Arco na polia 1 de n_a a n_b por trás; reta até a polia 2; arco de n_b a n_a; reta de volta.
    return arco(c1, r1, n_a, n_b, -u, pontos_arco_1) + arco(c2, r2, n_b, n_a, u, pontos_arco_2)


def trocar_correias(colecao):
    """Correia em V fechada nas duas polias do motor (TASK-RF-052).

    Remove da malha `motor_externo` as duas tiras retas (faces de material `pedestal`) e cria
    `motor_det_correia`: seção trapezoidal varrida pelas tangentes e pelos arcos das polias,
    assentada 1,5 mm no canal, em borracha preta.
    """
    motor = bpy.data.objects["motor_externo"]
    nomes = [m.name if m else "" for m in motor.data.materials]
    if "pedestal" in nomes:
        indice = nomes.index("pedestal")
        bm = bmesh.new()
        bm.from_mesh(motor.data)
        tiras = [f for f in bm.faces if f.material_index == indice]
        bmesh.ops.delete(bm, geom=tiras, context="FACES")
        bm.to_mesh(motor.data)
        bm.free()
        motor.data.update()

    c1 = Vector((EIXO_MOTOR_SUPERIOR[0], Y_CORREIA, EIXO_MOTOR_SUPERIOR[1]))
    c2 = Vector((EIXO_MOTOR_INFERIOR[0], Y_CORREIA, EIXO_MOTOR_INFERIOR[1]))
    r1 = RAIO_POLIA_SUPERIOR - CORREIA_ASSENTO_M
    r2 = RAIO_POLIA_INFERIOR - CORREIA_ASSENTO_M
    caminho = _caminho_correia(c1, r1, c2, r2, 40, 32)

    bm = bmesh.new()
    perfil = (  # (deslocamento para fora, meia largura em Y): base estreita no canal, topo largo
        (0.0, CORREIA_LARGURA_INTERNA_M * 0.5),
        (CORREIA_ESPESSURA_M, CORREIA_LARGURA_EXTERNA_M * 0.5),
        (CORREIA_ESPESSURA_M, -CORREIA_LARGURA_EXTERNA_M * 0.5),
        (0.0, -CORREIA_LARGURA_INTERNA_M * 0.5),
    )
    aneis = []
    for ponto, normal in caminho:
        aneis.append([bm.verts.new(ponto + normal * fora + Vector((0.0, lado, 0.0))) for fora, lado in perfil])
    for i in range(len(aneis)):
        atual, prox = aneis[i], aneis[(i + 1) % len(aneis)]
        for k in range(4):
            bm.faces.new((atual[k], prox[k], prox[(k + 1) % 4], atual[(k + 1) % 4]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    for f in bm.faces:
        f.smooth = True
    malha = bpy.data.meshes.new(PREFIXO_DETALHE_MOTOR + "correia")
    bm.to_mesh(malha)
    bm.free()
    malha.materials.append(bpy.data.materials["motor_borracha"])
    malha.set_sharp_from_angle(angle=math.radians(35.0))
    colecao.objects.link(bpy.data.objects.new(PREFIXO_DETALHE_MOTOR + "correia", malha))


def detalhar_motor():
    """Dá cara de motor ao conjunto de tração (TASK-RF-050), sem tocar nas malhas do mantenedor.

    - Caixa de rolamentos superior (no eixo do globo): nervuras e colarinhos, parafusos da flange,
      tampa do rolamento com parafusos, bico de graxa, sensor de rotação com cabo e flanges da polia.
    - Motor elétrico inferior: aletas de refrigeração, tampa do ventilador com grade na ponta,
      caixa de ligação com prensa-cabo e cabo, pés parafusados, plaqueta, olhal e flanges da polia.
    Idempotente: remove os `motor_det_*` anteriores antes de recriar.
    """
    for o in [o for o in bpy.data.objects if o.name.startswith(PREFIXO_DETALHE_MOTOR)]:
        bpy.data.objects.remove(o, do_unlink=True)
    colecao = bpy.data.objects["motor_externo"].users_collection[0]
    assentar_bracos_na_carcaca()
    remover_coluna_central()
    _material_detalhe_motor("motor_borracha", (0.025, 0.027, 0.03), 0.0, 0.62)
    _material_detalhe_motor("motor_plaqueta", (0.08, 0.10, 0.16), 0.55, 0.35)
    mats = ("estrutura", "aluminio", "aco", "motor_borracha", "motor_plaqueta")

    # --- Caixa de rolamentos superior: carcaça r=58 mm de y=0,330 a 0,465; flange r=78 mm até y=0,343
    sup = _MalhaDetalhe(mats)
    xs, zs = EIXO_MOTOR_SUPERIOR
    # Cinta de fixação onde chegam os braços do suporte (os tubos são cortados na face dela),
    # com duas fileiras de parafusos fora das laterais, que é onde os tubos encostam.
    sup.anel_y("estrutura", (RAIO_CARCACA_SUPERIOR + RAIO_CINTA_BRACOS) * 0.5,
               RAIO_CINTA_BRACOS - RAIO_CARCACA_SUPERIOR, Y_CINTA_BRACOS[0], Y_CINTA_BRACOS[1], xs, zs, segmentos=48)
    for y_fileira in (Y_CINTA_BRACOS[0] + 0.006, Y_CINTA_BRACOS[1] - 0.006):
        for graus in (60.0, 120.0, 240.0, 300.0):
            a = math.radians(graus)
            radial = Vector((math.cos(a), 0.0, math.sin(a)))
            base = Vector((xs, y_fileira, zs)) + radial * RAIO_CINTA_BRACOS
            sup.cilindro("aco", 0.0040, base, base + radial * 0.0008, segmentos=12)
            sup.cilindro("aco", 0.0028, base + radial * 0.0008, base + radial * 0.0038, segmentos=6)
    sup.anel_y("aluminio", 0.0605, 0.006, 0.343, 0.350, xs, zs)
    sup.anel_y("aluminio", 0.0605, 0.006, 0.455, 0.465, xs, zs)
    for k in range(8):
        a = math.radians(45.0 * k)
        sup.parafuso_y("aco", xs + 0.069 * math.cos(a), zs + 0.069 * math.sin(a), 0.343, +1, raio=0.0042, altura=0.0035)
    # Tampa do rolamento entre a carcaça e o colar traseiro (parte_motor, r=54 mm a partir de y=0,482)
    sup.cilindro_y("aluminio", 0.040, 0.465, 0.482, xs, zs)
    for k in range(6):
        a = math.radians(30.0 + 60.0 * k)
        sup.parafuso_y("aco", xs + 0.047 * math.cos(a), zs + 0.047 * math.sin(a), 0.482, -1, raio=0.003)
    # Colar traseiro (parte_motor): frisos e parafusos na face da polia
    sup.anel_y("aluminio", 0.0555, 0.003, 0.490, 0.494, xs, zs)
    sup.anel_y("aluminio", 0.0555, 0.003, 0.544, 0.548, xs, zs)
    for k in range(6):
        a = math.radians(60.0 * k)
        sup.parafuso_y("aco", xs + 0.050 * math.cos(a), zs + 0.050 * math.sin(a), 0.556, +1, raio=0.0025)
    # Bico de graxa no topo da carcaça, entre a flange e a cinta
    z_carcaca = zs + RAIO_CARCACA_SUPERIOR
    y_graxa = 0.358
    sup.cilindro("aco", 0.0040, (xs, y_graxa, z_carcaca - 0.001), (xs, y_graxa, z_carcaca + 0.003), segmentos=6)
    sup.cilindro("aco", 0.0018, (xs, y_graxa, z_carcaca + 0.003), (xs, y_graxa, z_carcaca + 0.008), segmentos=10)
    sup.cilindro("aco", 0.0026, (xs, y_graxa, z_carcaca + 0.008), (xs, y_graxa, z_carcaca + 0.0105), segmentos=10)
    # Sensor de rotação no topo da cinta (os braços do suporte chegam pelas laterais), prensa-cabo atrás
    z_topo = zs + RAIO_CINTA_BRACOS
    sup.caixa("motor_borracha", (xs, 0.425, z_topo + 0.007), (0.020, 0.030, 0.014), chanfro=0.0012)
    sup.caixa("aluminio", (xs, 0.425, z_topo + 0.0145), (0.014, 0.022, 0.0012))
    sup.cilindro("aco", 0.0035, (xs, 0.440, z_topo + 0.007), (xs, 0.446, z_topo + 0.007), segmentos=6)
    # Flanges da polia (r=42 mm de y=0,560 a 0,572), mais altas que a correia em V
    sup.cilindro_y("aluminio", 0.0490, 0.5585, 0.5600, xs, zs)
    sup.cilindro_y("aluminio", 0.0490, 0.5720, 0.5735, xs, zs)
    sup.criar_objeto(PREFIXO_DETALHE_MOTOR + "superior", colecao)

    # --- Motor elétrico inferior: carcaça r=47 mm de y=0,330 a 0,550, anéis r=53 mm nas pontas
    inf = _MalhaDetalhe(mats)
    xi, zi = EIXO_MOTOR_INFERIOR
    for k in range(24):
        graus = 15.0 * k
        if abs(graus - 270.0) <= 50.0 or graus == 0.0:  # pés embaixo, plaqueta em +X
            continue
        a = math.radians(graus)
        r = 0.0508
        trechos = [(0.341, 0.539)]
        for y0, y1 in trechos:
            inf.caixa("aluminio", (xi + r * math.cos(a), (y0 + y1) * 0.5, zi + r * math.sin(a)),
                      (0.0076, y1 - y0, 0.0022), rot_y_graus=-graus)
    # Tampa do ventilador na ponta da frente, com grade de anéis e raios
    inf.cilindro_y("estrutura", 0.051, 0.306, 0.330, xi, zi)
    inf.cilindro_y("estrutura", 0.046, 0.300, 0.306, xi, zi, raio_final=0.051)
    inf.cilindro_y("motor_borracha", 0.0445, 0.2992, 0.3000, xi, zi)
    for r in (0.016, 0.027, 0.038):
        inf.anel_y("estrutura", r, 0.0035, 0.2975, 0.3000, xi, zi)
    for k in range(8):
        a = math.radians(22.5 + 45.0 * k)
        inf.caixa("estrutura", (xi + 0.026 * math.cos(a), 0.29875, zi + 0.026 * math.sin(a)), (0.040, 0.0025, 0.0028),
                  rot_y_graus=-math.degrees(a))
    inf.cilindro_y("aluminio", 0.010, 0.2965, 0.3000, xi, zi)
    # Caixa de ligação no topo, à frente da coluna, com tampa parafusada e prensa-cabo em +X
    z_base_cx = zi + 0.0535
    inf.caixa("estrutura", (xi, 0.380, z_base_cx + 0.003), (0.040, 0.048, 0.006))
    inf.caixa("estrutura", (xi, 0.380, z_base_cx + 0.016), (0.036, 0.044, 0.020), chanfro=0.0015)
    inf.caixa("aluminio", (xi, 0.380, z_base_cx + 0.028), (0.039, 0.047, 0.004), chanfro=0.0010)
    for dx in (-0.0155, 0.0155):
        for dy in (-0.0195, 0.0195):
            inf.parafuso_z("aco", xi + dx, 0.380 + dy, z_base_cx + 0.030, raio=0.0018, altura=0.0015)
    # Prensa-cabo em -X: o lado +X fica livre para a plaqueta
    inf.cilindro("motor_borracha", 0.0048, (xi - 0.018, 0.380, z_base_cx + 0.016), (xi - 0.025, 0.380, z_base_cx + 0.016))
    inf.cilindro("aco", 0.0062, (xi - 0.018, 0.380, z_base_cx + 0.016), (xi - 0.021, 0.380, z_base_cx + 0.016), segmentos=6)
    # Pés parafusados na base (topo da base em z=0,718)
    for lado in (-1.0, 1.0):
        for yp in (0.370, 0.510):
            inf.caixa("estrutura", (xi + lado * 0.040, yp, 0.7315), (0.036, 0.034, 0.027), chanfro=0.0010)
            inf.parafuso_z("aco", xi + lado * 0.050, yp, 0.745, raio=0.0034)
    # Plaqueta de identificação em +X, com rebites
    inf.caixa("aluminio", (xi + 0.0496, 0.415, zi), (0.0012, 0.046, 0.021), chanfro=0.0003)
    inf.caixa("motor_plaqueta", (xi + 0.0503, 0.415, zi + 0.002), (0.0004, 0.036, 0.011))
    for dy in (-0.0195, 0.0195):
        inf.cilindro("aco", 0.0012, (xi + 0.0500, 0.415 + dy, zi), (xi + 0.0510, 0.415 + dy, zi), segmentos=8)
    # Olhal de içamento no topo, atrás da caixa de ligação
    inf.cilindro("aco", 0.0030, (xi, 0.500, zi + 0.050), (xi, 0.500, zi + 0.062), segmentos=10)
    inf.anel_vertical("aco", (xi, 0.500, zi + 0.0705), 0.0075, 0.0030)
    # Flanges da polia (r=32 mm de y=0,560 a 0,572), mais altas que a correia em V
    inf.cilindro_y("aluminio", 0.0390, 0.5585, 0.5600, xi, zi)
    inf.cilindro_y("aluminio", 0.0390, 0.5720, 0.5735, xi, zi)
    inf.criar_objeto(PREFIXO_DETALHE_MOTOR + "inferior", colecao)

    # --- Cabos: caixa de ligação até a mesa; sensor de rotação descendo pela coluna até o motor
    borracha = bpy.data.materials["motor_borracha"]
    z_cabo = z_base_cx + 0.016
    _cabo_detalhe_motor(PREFIXO_DETALHE_MOTOR + "cabo_motor", [
        (xi - 0.025, 0.380, z_cabo), (xi - 0.042, 0.380, z_cabo - 0.004),
        (xi - 0.060, 0.372, 0.760), (xi - 0.062, 0.360, 0.721),
    ], 0.0028, borracha, colecao)
    # Sem a coluna central (TASK-RF-054), o cabo do sensor desce pelas costas do braço direito até a mesa.
    _cabo_detalhe_motor(PREFIXO_DETALHE_MOTOR + "cabo_sensor", [
        (xs, 0.446, z_topo + 0.007), (xs + 0.030, 0.452, zs + 0.050), (xs + 0.066, 0.446, zs),
        (0.100, 0.442, 1.200), (0.165, 0.442, 1.100), (0.196, 0.442, 1.000), (0.196, 0.442, 0.800),
        (0.205, 0.452, 0.715), (0.240, 0.470, 0.6955),
    ], 0.0020, borracha, colecao)

    trocar_correias(colecao)

    tris = sum(
        sum(len(p.vertices) - 2 for p in o.data.polygons)
        for o in bpy.data.objects if o.name.startswith(PREFIXO_DETALHE_MOTOR)
    )
    print(f"[TASK-RF-050] motor detalhado: {tris} triângulos (limite {LIMITE_TRIANGULOS_DETALHE_MOTOR})")
    return tris


# Pistão com mola que move a catraca (TASK-RF-051). Fica sob a placa esquerda (-X): o centro de baixo
# da catraca é oco. Puxa ~26 mm para abrir (-48,6°) e a mola de retorno fecha. O Rust aponta corpo,
# haste e mola para o pino da orelha a cada quadro, a partir das origens destes nós.
X_PISTAO = -0.033
PINO_ORELHA_FECHADA = Vector((X_PISTAO, 0.012, 0.866))
ANCORA_PISTAO = Vector((X_PISTAO, 0.075, 0.712))
ASSENTO_MOLA_NO_CORPO_M = 0.080  # topo do corpo, a partir do pino da mesa
ASSENTO_MOLA_NA_HASTE_M = 0.021  # colar da haste, a partir do pino da orelha
LIMITE_TRIANGULOS_PISTAO = 5_000
PREFIXO_PISTAO = "pistao_catraca_"


def _pino_x(malha, x_centro, y, z, meia_largura, raio=0.0025):
    """Parafuso-pino ao longo de X: haste, cabeça sextavada com arruela em -X e porca em +X."""
    x0, x1 = x_centro - meia_largura, x_centro + meia_largura
    malha.cilindro("aco", raio, (x0, y, z), (x1, y, z), segmentos=10)
    malha.cilindro("aco", raio * 2.2, (x0 - 0.0008, y, z), (x0, y, z), segmentos=12)
    malha.cilindro("aco", raio * 1.8, (x0 - 0.0038, y, z), (x0 - 0.0008, y, z), segmentos=6)
    malha.cilindro("aco", raio * 2.2, (x1, y, z), (x1 + 0.0008, y, z), segmentos=12)
    malha.cilindro("aco", raio * 1.8, (x1 + 0.0008, y, z), (x1 + 0.0038, y, z), segmentos=6)


def _no_ao_longo_do_eixo(malha, nome, colecao, origem, direcao):
    """Malha modelada ao longo de +Z local vira um nó com origem e rotação próprias (eixo do pistão)."""
    obj = malha.criar_objeto(nome, colecao)
    obj.location = origem
    obj.rotation_mode = "QUATERNION"
    obj.rotation_quaternion = direcao.to_track_quat("Z", "Y")
    return obj


def _anexar_mantendo_posicao(filho, pai):
    filho.parent = pai
    filho.matrix_parent_inverse = pai.matrix_world.inverted()


def _mola_helicoidal(nome, comprimento, raio, raio_fio, espiras, material, colecao):
    """Mola de compressão ao longo de +Z local, com as pontas fechadas (espira de passo zero)."""
    curva = bpy.data.curves.new(nome, "CURVE")
    curva.dimensions = "3D"
    curva.bevel_depth = raio_fio
    curva.bevel_resolution = 1
    spline = curva.splines.new("POLY")
    pontos_por_espira = 16
    total = espiras * pontos_por_espira
    altura_ponta = raio_fio * 2.0
    spline.points.add(total)
    for i in range(total + 1):
        t = i / total
        a = 2.0 * math.pi * espiras * t
        # Primeira e última espira quase planas; o passo útil fica no meio.
        espira = t * espiras
        if espira < 1.0:
            z = altura_ponta * espira
        elif espira > espiras - 1.0:
            z = comprimento - altura_ponta * (espiras - espira)
        else:
            z = altura_ponta + (comprimento - 2.0 * altura_ponta) * (espira - 1.0) / (espiras - 2.0)
        spline.points[i].co = (raio * math.cos(a), raio * math.sin(a), z, 1.0)
    temp = bpy.data.objects.new(nome + "_curva", curva)
    colecao.objects.link(temp)
    malha = bpy.data.meshes.new_from_object(temp.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    bpy.data.objects.remove(temp, do_unlink=True)
    bpy.data.curves.remove(curva)
    malha.name = nome
    malha.materials.clear()
    malha.materials.append(material)
    for p in malha.polygons:
        p.use_smooth = True
    obj = bpy.data.objects.new(nome, malha)
    colecao.objects.link(obj)
    return obj


def adicionar_pistao_catraca():
    """Atuador da catraca (TASK-RF-051): orelha na placa esquerda, pistão com mola e cabo.

    Juntas giratórias nas duas pontas, com parafuso-pino ao longo de X (eixo da catraca):
    - orelha com olhal (filha de `catraca_rotativa`, gira com ela) entre os dois garfos da haste;
    - suporte em garfo parafusado na mesa, com o olhal do corpo entre as orelhas.
    Nós móveis animados pelo Rust: `pistao_catraca_corpo` (origem no pino da mesa),
    `pistao_catraca_haste` (origem no pino da orelha) e `pistao_catraca_mola` (origem no assento do
    corpo, com `comprimento_repouso_m` nos extras do glTF). Todos têm o eixo do pistão em +Z local.
    Idempotente: remove os `pistao_catraca_*` anteriores antes de recriar.
    """
    for o in [o for o in bpy.data.objects if o.name.startswith(PREFIXO_PISTAO)]:
        bpy.data.objects.remove(o, do_unlink=True)
    catraca = bpy.data.objects["catraca_rotativa"]
    colecao = catraca.users_collection[0]
    _material_detalhe_motor("motor_borracha", (0.025, 0.027, 0.03), 0.0, 0.62)
    mola_mat = _material_detalhe_motor("pistao_mola", (0.10, 0.11, 0.12), 0.9, 0.30)
    mats = ("estrutura", "aluminio", "aco", "motor_borracha")

    eixo = PINO_ORELHA_FECHADA - ANCORA_PISTAO
    comprimento = eixo.length
    direcao = eixo.normalized()
    xp = X_PISTAO

    # --- Orelha na placa esquerda (placa de x=-0,039 a -0,027), com olhal no pino
    orelha = _MalhaDetalhe(mats)
    p = PINO_ORELHA_FECHADA
    orelha.caixa("aluminio", (xp, p.y + 0.002, p.z + 0.013), (0.006, 0.020, 0.026), chanfro=0.0008)
    orelha.cilindro("aluminio", 0.0080, (xp - 0.003, p.y, p.z), (xp + 0.003, p.y, p.z), segmentos=20)
    obj_orelha = orelha.criar_objeto(PREFIXO_PISTAO + "orelha", colecao)
    _anexar_mantendo_posicao(obj_orelha, catraca)

    # --- Suporte em garfo na mesa (topo da mesa em z=0,693), com parafuso-pino e 4 parafusos
    suporte = _MalhaDetalhe(mats)
    a = ANCORA_PISTAO
    suporte.caixa("estrutura", (xp, a.y, 0.6955), (0.044, 0.036, 0.005), chanfro=0.0008)
    for lado in (-1.0, 1.0):
        x_orelha = xp + lado * 0.0050
        suporte.caixa("estrutura", (x_orelha, a.y, (0.698 + a.z) * 0.5), (0.003, 0.018, a.z - 0.698))
        suporte.cilindro("estrutura", 0.009, (x_orelha - 0.0015, a.y, a.z), (x_orelha + 0.0015, a.y, a.z), segmentos=20)
    _pino_x(suporte, xp, a.y, a.z, 0.0065)
    for dx in (-0.017, 0.017):
        for dy in (-0.013, 0.013):
            suporte.parafuso_z("aco", xp + dx, a.y + dy, 0.698, raio=0.0022, altura=0.002)
    suporte.criar_objeto(PREFIXO_PISTAO + "suporte", colecao)

    # --- Corpo (origem no pino da mesa, eixo +Z): olhal, tampas quadradas, tubo, tirantes e conector
    corpo = _MalhaDetalhe(mats)
    corpo.cilindro("aluminio", 0.0075, (-0.0030, 0.0, 0.0), (0.0030, 0.0, 0.0), segmentos=20)
    corpo.caixa("aluminio", (0.0, 0.0, 0.010), (0.006, 0.010, 0.010))
    corpo.caixa("aluminio", (0.0, 0.0, 0.016), (0.026, 0.026, 0.008), chanfro=0.0010)
    corpo.cilindro("estrutura", 0.0105, (0.0, 0.0, 0.020), (0.0, 0.0, 0.072), segmentos=28)
    corpo.caixa("aluminio", (0.0, 0.0, 0.076), (0.026, 0.026, 0.008), chanfro=0.0010)
    corpo.cilindro("aco", 0.0060, (0.0, 0.0, 0.080), (0.0, 0.0, 0.084), segmentos=16)
    for sx in (-0.0105, 0.0105):
        for sy in (-0.0105, 0.0105):
            corpo.cilindro("aco", 0.0012, (sx, sy, 0.012), (sx, sy, 0.081), segmentos=6)
            corpo.cilindro("aco", 0.0020, (sx, sy, 0.080), (sx, sy, 0.082), segmentos=6)
    corpo.cilindro("aco", 0.0035, (0.013, 0.0, 0.016), (0.016, 0.0, 0.016), segmentos=6)
    corpo.cilindro("motor_borracha", 0.0030, (0.016, 0.0, 0.016), (0.020, 0.0, 0.016), segmentos=10)
    obj_corpo = _no_ao_longo_do_eixo(corpo, PREFIXO_PISTAO + "corpo", colecao, a, direcao)

    # --- Haste (origem no pino da orelha, eixo +Z apontando para longe da mesa): garfo, pino, colar
    haste = _MalhaDetalhe(mats)
    for lado in (-1.0, 1.0):
        haste.caixa("aluminio", (lado * 0.0050, 0.0, -0.006), (0.003, 0.015, 0.012))
        haste.cilindro("aluminio", 0.0075, (lado * 0.0050 - 0.0015, 0.0, 0.0), (lado * 0.0050 + 0.0015, 0.0, 0.0),
                       segmentos=20)
    haste.caixa("aluminio", (0.0, 0.0, -0.016), (0.013, 0.015, 0.008), chanfro=0.0008)
    _pino_x(haste, 0.0, 0.0, 0.0, 0.0065)
    haste.cilindro("aco", 0.0065, (0.0, 0.0, -0.024), (0.0, 0.0, -0.020), segmentos=6)
    haste.cilindro("aluminio", 0.0120, (0.0, 0.0, -ASSENTO_MOLA_NA_HASTE_M), (0.0, 0.0, -0.018), segmentos=24)
    haste.cilindro("aco", 0.0050, (0.0, 0.0, -0.105), (0.0, 0.0, -0.020), segmentos=16)
    _no_ao_longo_do_eixo(haste, PREFIXO_PISTAO + "haste", colecao, PINO_ORELHA_FECHADA, direcao)

    # --- Mola de retorno entre o topo do corpo e o colar da haste
    repouso = comprimento - ASSENTO_MOLA_NO_CORPO_M - ASSENTO_MOLA_NA_HASTE_M
    mola = _mola_helicoidal(PREFIXO_PISTAO + "mola", repouso, 0.0090, 0.0011, 7, mola_mat, colecao)
    mola.location = a + direcao * ASSENTO_MOLA_NO_CORPO_M
    mola.rotation_mode = "QUATERNION"
    mola.rotation_quaternion = direcao.to_track_quat("Z", "Y")
    mola["comprimento_repouso_m"] = repouso

    # --- Cabo: trecho curto preso ao corpo até o eixo do pino da mesa (onde o corpo não se desloca),
    # depois deitado na mesa até a face frontal da base do motor. Antes ele subia por dentro da base
    # (TASK-RF-056); agora termina encostado na face, achada por um raio ao longo da mesa.
    borracha = bpy.data.materials["motor_borracha"]
    saida_conector = a + direcao.to_track_quat("Z", "Y") @ Vector((0.020, 0.0, 0.016))
    no_eixo = Vector((xp + 0.026, a.y, a.z))
    curto = _cabo_detalhe_motor(PREFIXO_PISTAO + "cabo_corpo", [
        saida_conector, saida_conector + Vector((0.006, 0.0, -0.004)), no_eixo,
    ], 0.0022, borracha, colecao)
    _anexar_mantendo_posicao(curto, obj_corpo)
    raio_cabo = 0.0022
    z_deitado = Z_TAMPO[1] + raio_cabo + 0.0006
    z_entrada = 0.704
    cena = bpy.context.scene
    achou, face_motor, _, _, obj_face, _ = cena.ray_cast(
        bpy.context.evaluated_depsgraph_get(), Vector((-0.050, 0.200, z_entrada)), Vector((0.0, 1.0, 0.0))
    )
    assert achou and obj_face.name == "motor_externo", "face frontal da base do motor não encontrada"
    y_fim = face_motor.y - 0.0003
    _cabo_detalhe_motor(PREFIXO_PISTAO + "cabo_mesa", [
        no_eixo, Vector((xp + 0.031, a.y + 0.012, 0.700)), Vector((xp + 0.031, 0.130, z_deitado)),
        Vector((-0.047, y_fim - 0.055, z_deitado)), Vector((-0.050, y_fim - 0.024, z_deitado)),
        Vector((-0.050, y_fim - 0.009, z_entrada - 0.0012)), Vector((-0.050, y_fim, z_entrada)),
    ], raio_cabo, borracha, colecao, horizontais=(2, 3, 4))

    tris = sum(
        sum(len(p.vertices) - 2 for p in o.data.polygons)
        for o in bpy.data.objects if o.name.startswith(PREFIXO_PISTAO)
    )
    print(f"[TASK-RF-051] pistão da catraca: {tris} triângulos (limite {LIMITE_TRIANGULOS_PISTAO}), "
          f"curso de repouso {comprimento:.4f} m, mola {repouso:.4f} m")
    return tris


def auditar_geometria():
    animados = ("roda_de_pas", "agitador", "travas", "catraca_rotativa", "pino_trava")
    for nome in animados:
        o = bpy.data.objects.get(nome)
        assert o is not None, f"nó animado ausente: {nome}"
        for c in o.rotation_euler:
            assert abs(c) < 1e-5, f"{nome} com rotação não zerada: {o.rotation_euler}"
        for c in o.scale:
            assert abs(c - 1.0) < 1e-5, f"{nome} com escala não unitária: {o.scale}"

    total_faces = 0
    for o in bpy.data.objects:
        if o.type != "MESH":
            continue
        total_faces += len(o.data.polygons)
        assert o.matrix_world.determinant() > 0.0, f"escala negativa restante em {o.name}"
        assert len(o.modifiers) == 0, f"modificador não aplicado em {o.name}"
        assert len(o.data.materials) > 0 and all(m is not None for m in o.data.materials), (
            f"material faltante em {o.name}"
        )

    # Orçamento do globo inteiro e dos parafusos do addon (TASK-REF-008): o globo se repete a cada globo da cena
    def triangulos(o):
        return sum(len(p.vertices) - 2 for p in o.data.polygons)

    malhas = [o for o in bpy.data.objects if o.type == "MESH"]
    tris_globo = sum(triangulos(o) for o in malhas)
    tris_parafusos = sum(triangulos(bpy.data.objects[n]) for n in PARAFUSOS_DO_ADDON)
    assert tris_globo <= LIMITE_TRIANGULOS_GLOBO, f"globo com {tris_globo} triângulos (limite {LIMITE_TRIANGULOS_GLOBO})"
    assert 0 < tris_parafusos <= LIMITE_TRIANGULOS_PARAFUSOS, (
        f"parafusos do addon com {tris_parafusos} triângulos (limite {LIMITE_TRIANGULOS_PARAFUSOS})"
    )
    res = bpy.data.objects["reservatorio"]
    assert all(m.name != "estrutura" for m in res.data.materials), "reservatorio ainda tem faces de estrutura"
    assert all(p.material_index < len(res.data.materials) for p in res.data.polygons), "reservatorio com slot inválido"
    print(f"[AUDITORIA] globo com {tris_globo} triângulos, {tris_parafusos} nos parafusos do addon")

    # Orçamento do detalhe do motor (TASK-RF-050): o modelo se repete a cada globo da cena
    tris_motor = sum(
        sum(len(p.vertices) - 2 for p in o.data.polygons)
        for o in bpy.data.objects if o.type == "MESH" and o.name.startswith(PREFIXO_DETALHE_MOTOR)
    )
    assert 0 < tris_motor <= LIMITE_TRIANGULOS_DETALHE_MOTOR, (
        f"detalhe do motor com {tris_motor} triângulos (limite {LIMITE_TRIANGULOS_DETALHE_MOTOR})"
    )
    tris_pistao = sum(
        sum(len(p.vertices) - 2 for p in o.data.polygons)
        for o in bpy.data.objects if o.type == "MESH" and o.name.startswith(PREFIXO_PISTAO)
    )
    assert 0 < tris_pistao <= LIMITE_TRIANGULOS_PISTAO, (
        f"pistão da catraca com {tris_pistao} triângulos (limite {LIMITE_TRIANGULOS_PISTAO})"
    )
    assert bpy.data.objects[PREFIXO_PISTAO + "orelha"].parent.name == "catraca_rotativa", (
        "a orelha do pistão precisa girar com a catraca"
    )

    # Auditoria de folga 360° das pás do agitador dentro da malha de camara
    cam = bpy.data.objects["camara"]
    cam_bins = {}
    for v in cam.data.vertices:
        p = cam.matrix_world @ v.co
        zg = -p.y
        r = math.hypot(p.x, p.z - 1.295)
        if r < 0.25:
            continue
        b = round(zg, 2)
        cam_bins[b] = min(cam_bins.get(b, 9.0), r)

    ag = bpy.data.objects["agitador"]
    min_folga_mm = 1e9
    pior_z = 0.0
    verts_fora = 0
    for v in ag.data.vertices:
        p = ag.matrix_world @ v.co
        zg = -p.y
        r = math.hypot(p.x, p.z - 1.295)
        if r < 0.15:
            continue
        b = round(zg, 2)
        if b in cam_bins:
            folga_mm = (cam_bins[b] - r) * 1000.0
            if folga_mm < min_folga_mm:
                min_folga_mm = folga_mm
                pior_z = zg
            if folga_mm <= 0.0:
                verts_fora += 1

    print(
        f"[AUDITORIA] OK: {len(bpy.data.objects)} objetos, {total_faces} faces | "
        f"agitador folga mínima vs camara = {min_folga_mm:+.2f} mm (em z={pior_z:+.3f} m), verts fora = {verts_fora}"
    )
    assert verts_fora == 0 and min_folga_mm >= 3.0, (
        f"folga insuficiente do agitador: {min_folga_mm:.2f} mm ({verts_fora} verts fora)"
    )

    # Auditoria anti-z-fighting (TASK-RF-037): garante ausência de faces coplanares no motor e na mesa/pedestal
    motor = bpy.data.objects["motor_externo"]
    for y_alvo in (0.3300, 0.5500):
        area_tampa = 0.0
        for p in motor.data.polygons:
            ws = [motor.matrix_world @ motor.data.vertices[vi].co for vi in p.vertices]
            n = (motor.matrix_world.to_3x3() @ p.normal).normalized()
            c = sum(ws, Vector()) / len(ws)
            if c.z < 0.86 and abs(n.y) > 0.95 and abs(c.y - y_alvo) < 5e-4:
                area_tampa += p.area
        assert area_tampa < 0.010, (
            f"motor_externo ainda tem tampas sobrepostas em y={y_alvo:.3f} (area={area_tampa:.5f} m²)"
        )

    pedestal = bpy.data.objects["pedestal"]
    faces_topo_ped = [
        p
        for p in pedestal.data.polygons
        if abs((pedestal.matrix_world.to_3x3() @ p.normal).normalized().z) > 0.95
        and abs(
            sum((pedestal.matrix_world @ pedestal.data.vertices[vi].co).z for vi in p.vertices)
            / len(p.vertices)
            - 0.678
        )
        < 5e-4
    ]
    assert len(faces_topo_ped) == 0, f"pedestal ainda possui {len(faces_topo_ped)} faces coplanares em z=0,678"
    assert bpy.data.objects.get("cam_mesa_cabeca") is not None, "nó articulado cam_mesa_cabeca ausente no globo"
    assert bpy.data.objects.get("cam_mesa_garfo") is not None, "garfo do gimbal cam_mesa_garfo ausente no globo"
    tela_tv = bpy.data.objects.get("tv_mesa_tela")
    assert tela_tv is not None and tela_tv.type == "MESH" and len(tela_tv.data.uv_layers) > 0, (
        "tela da TV frontal (`tv_mesa_tela`) ausente ou sem mapa UV"
    )
    print("[AUDITORIA] Anti-z-fighting + mini câmera PTZ + TV frontal UV OK")
    auditar_neon_e_cabos()


# Contatos esperados entre cabos e peças: a ponta de um cabo entra na outra (TASK-RF-056).
CONTATOS_PERMITIDOS_CABOS = {
    frozenset((PREFIXO_PISTAO + "cabo_corpo", PREFIXO_PISTAO + "corpo")),
    frozenset((PREFIXO_PISTAO + "cabo_corpo", PREFIXO_PISTAO + "cabo_mesa")),
}


def auditar_neon_e_cabos():
    """LED anelar encostado na peça que o segura, sem cruzar nada; cabo do pistão sem cruzar nada."""
    malhas = [o for o in bpy.data.objects if o.type == "MESH"]
    arvores = {o.name: _arvore(o) for o in malhas}
    aneis = [o for o in malhas if "neon_suporte" in o]
    assert len(aneis) == 2, f"esperados 2 anéis neon assentados, achados {[o.name for o in aneis]}"
    for anel in aneis:
        cruzados = [n for n, t in arvores.items() if n != anel.name and arvores[anel.name].overlap(t)]
        assert not cruzados, f"{anel.name} atravessa {cruzados}"
        suporte = arvores[anel["neon_suporte"]]
        dist = min(suporte.find_nearest(anel.matrix_world @ v.co)[3] for v in anel.data.vertices)
        assert dist <= DIST_MAX_NEON_ASSENTADO_M, (
            f"{anel.name} flutua {dist * 1000:.2f} mm longe de {anel['neon_suporte']}"
        )
        print(f"[AUDITORIA] {anel.name}: encostado em {anel['neon_suporte']} ({dist * 1000:.2f} mm), sem cruzar peças")
    for cabo in [o for o in malhas if o.name.startswith(PREFIXO_PISTAO + "cabo")]:
        cruzados = [
            n for n, t in arvores.items()
            if n != cabo.name
            and frozenset((cabo.name, n)) not in CONTATOS_PERMITIDOS_CABOS
            and arvores[cabo.name].overlap(t)
        ]
        assert not cruzados, f"{cabo.name} atravessa {cruzados}"
    print("[AUDITORIA] cabos do pistão sem atravessar peças")
    auditar_mesa_e_tubos(arvores)


def auditar_mesa_e_tubos(arvores):
    """Boca dos tubos livre; rodízios no chão e sob o corpo; LED de baixo colado no corpo (TASK-RF-056)."""
    cena = bpy.context.scene
    grafo = bpy.context.evaluated_depsgraph_get()
    # Boca de cada tubo livre e a placa do topo presente entre os furos.
    res = bpy.data.objects["reservatorio"]
    bm = bmesh.new()
    bm.from_mesh(res.data)
    bm.transform(res.matrix_world)
    bocas = _bocas_dos_tubos(bm, {i for i, m in enumerate(res.data.materials) if m.name == "acrilico"})
    bm.free()
    assert len(bocas) == 10, f"esperadas 10 bocas de tubo, achadas {len(bocas)}"
    for (xa, ya, ra, _, _), (xb, _, _, _, _) in zip(bocas, bocas[1:]):
        achou, ponto, _, _, obj, _ = cena.ray_cast(grafo, Vector(((xa + xb) * 0.5, ya, 2.40)), Vector((0.0, 0.0, -1.0)))
        assert achou and obj.name == "reservatorio" and abs(ponto.z - 2.066) < 5e-4, (
            f"placa do topo ausente entre os tubos em x={(xa + xb) * 0.5:+.3f}"
        )
    bocas = [(x, y) for x, y, _, _, _ in bocas]
    for x, y in bocas:
        achou, ponto, _, _, obj, _ = cena.ray_cast(grafo, Vector((x, y, 2.40)), Vector((0.0, 0.0, -1.0)))
        assert not achou or ponto.z < 2.0, f"boca do tubo em x={x:+.3f} tampada por {obj.name} em z={ponto.z:.4f}"

    pecas_rodizio = {n for n in arvores if n.startswith("rodizio_") or n == "mesa_rodizios_base"}
    for nome in sorted(pecas_rodizio):
        cruzados = [n for n, t in arvores.items() if n not in pecas_rodizio and arvores[nome].overlap(t)]
        assert not cruzados, f"{nome} atravessa {cruzados}"
    for nome in [n for n in pecas_rodizio if n.endswith("_roda")]:
        o = bpy.data.objects[nome]
        z_min = min((o.matrix_world @ v.co).z for v in o.data.vertices)
        assert -1e-4 <= z_min <= 0.001, f"{nome} não encosta no chão (z mínimo {z_min:.4f})"
    pedestal = arvores["pedestal"]
    for nome in ("mesa_rodizios_base", "globo_neon_mesa_rodape"):
        o = bpy.data.objects[nome]
        dist = min(pedestal.find_nearest(o.matrix_world @ v.co)[3] for v in o.data.vertices)
        assert dist <= 0.001, f"{nome} solto {dist * 1000:.2f} mm do corpo da mesa"
    led = "globo_neon_mesa_rodape"
    cruzados = [n for n, t in arvores.items() if n != led and arvores[led].overlap(t)]
    assert not cruzados, f"{led} atravessa {cruzados}"
    print("[AUDITORIA] placa do topo com a boca dos 10 tubos livre; 4 rodízios no chão e sob o corpo; LED de baixo colado no corpo")


def renderizar_conferencia(pasta):
    os.makedirs(pasta, exist_ok=True)
    cena = bpy.context.scene
    cena.render.engine = "BLENDER_WORKBENCH"
    cena.render.resolution_x, cena.render.resolution_y = 900, 900
    sh = cena.display.shading
    sh.light, sh.color_type, sh.show_object_outline = "STUDIO", "MATERIAL", True
    sh.background_type, sh.background_color = "VIEWPORT", (0.86, 0.88, 0.91)
    for m in bpy.data.materials:
        if m.node_tree and (p := m.node_tree.nodes.get("Principled BSDF")):
            cor = p.inputs["Base Color"].default_value
            m.diffuse_color = (cor[0], cor[1], cor[2], max(0.20, p.inputs["Alpha"].default_value))

    dados = bpy.data.cameras.new("cam_conf")
    dados.lens = 45
    cam = bpy.data.objects.new("cam_conf", dados)
    cena.collection.objects.link(cam)
    cena.camera = cam

    def foto(nome, alvo, pos):
        alvo_v, pos_v = Vector(alvo), Vector(pos)
        cam.location = pos_v
        cam.rotation_euler = (alvo_v - pos_v).to_track_quat("-Z", "Y").to_euler()
        cena.render.filepath = os.path.join(pasta, nome)
        bpy.ops.render.render(write_still=True)

    # 1. Vista geral limpa
    foto("01_geral_iso.png", (0.0, -0.05, 1.05), (1.15, -1.65, 1.45))

    # 2. Catraca fechada (0°) com bola de teste de 50 mm na entrada do furo e outra na calha
    bpy.ops.mesh.primitive_uv_sphere_add(radius=0.025, location=(0.0, -0.0547, 0.968))
    bola_furo = bpy.context.active_object
    bola_furo.name = "_teste_bola_furo"
    bola_furo.data.materials.append(bpy.data.materials["pedestal"])
    foto("02_catraca_fechada_0deg.png", (0.0, -0.10, 0.84), (0.55, -0.10, 0.84))

    # 3. Catraca aberta (-48.6°) com bola de teste assentada dentro do berço
    catraca = bpy.data.objects["catraca_rotativa"]
    catraca.rotation_euler = (math.radians(GIRO_ABERTURA_CATRACA_GRAUS), 0.0, 0.0)
    bola_furo.location = (0.0, -0.052, 0.922)
    foto("03_catraca_aberta_m48_6deg.png", (0.0, -0.10, 0.84), (0.55, -0.10, 0.84))

    # 4. Catraca voltando para fechada (0°) despejando bola na calha frontal (e pino travando bola)
    catraca.rotation_euler = (0.0, 0.0, 0.0)
    bola_furo.location = (0.0, -0.310, 0.733)
    foto("04_calha_pino_trava.png", (0.0, -0.22, 0.75), (0.55, -0.22, 0.78))

    # 5. Frente do globo com agitador rotacionado +60° para conferir folga 360°
    bpy.data.objects["agitador"].rotation_euler = (0.0, math.radians(60.0), 0.0)
    bpy.data.objects.remove(bola_furo, do_unlink=True)
    foto("05_frente_agitador_60deg.png", (0.0, 0.0, 1.295), (0.0, -1.25, 1.295))
    print(f"[TH-2.7] renders salvos em {pasta}")


def adicionar_leds_neon_acrilico():
    """Adiciona frisos/anéis LED neon portáteis nas bordas do acrílico e da mesa do globo.

    Os objetos recebem nomes canônicos (`globo_neon_*`) para permitir ligar/desligar e trocar a
    paleta neon em tempo real no painel gráfico `[G]`, mantendo o `.glb` 100% portátil.
    """
    def criar_mat_neon(nome, cor_rgb, forca):
        mat = bpy.data.materials.new(name=nome)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes["Principled BSDF"]
        bsdf.inputs["Base Color"].default_value = (*cor_rgb, 1.0)
        bsdf.inputs["Roughness"].default_value = 0.14
        bsdf.inputs["Emission Color"].default_value = (*cor_rgb, 1.0)
        bsdf.inputs["Emission Strength"].default_value = forca
        return mat

    mat_ciano = criar_mat_neon("globo_neon_primario", (0.14, 0.86, 1.0), 6.5)
    criar_mat_neon("globo_neon_secundario", (1.0, 0.72, 0.28), 5.2)  # quinas da mesa

    def anel_neon(nome, suporte, esp, mat):
        # Torus no plano XZ do Blender (perpendicular ao eixo Y_bl / Z_jogo do globo), assentado na borda
        # externa da peça `suporte` (TASK-RF-056): antes o anel da boca flutuava 5 mm fora do aro e o da
        # emenda atravessava os flanges. A folga em volta de presilhas e parafusos vem de `abrir_folgas_neon()`.
        y_bl, raio_borda = _borda_externa(suporte)
        raio = raio_borda + esp + FOLGA_NEON_M
        bpy.ops.mesh.primitive_torus_add(
            major_radius=raio,
            minor_radius=esp,
            major_segments=SEGMENTOS_NEON,
            minor_segments=14,
            location=(0.0, y_bl, CENTRO_GLOBO_BL.z),
            rotation=(math.pi * 0.5, 0.0, 0.0),
        )
        o = bpy.context.active_object
        o.name = nome
        o.data.materials.clear()
        o.data.materials.append(mat)
        for p in o.data.polygons:
            p.use_smooth = True
        o["neon_suporte"] = suporte
        print(f"[TASK-RF-056] {nome}: assentado na borda de {suporte} (y={y_bl:+.4f}, raio={raio:.4f} m)")

    def barra_neon(nome, loc_bl, dim_bl, mat):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc_bl)
        o = bpy.context.active_object
        o.name = nome
        o.scale = dim_bl
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        o.data.materials.clear()
        o.data.materials.append(mat)

    # 1. Anel neon ciano abraçando a borda externa do aro da boca
    anel_neon("globo_neon_boca", "estrutura_aro_boca_globo", 0.0036, mat_ciano)
    # 2. Anel neon abraçando a borda externa do flange da emenda central da cúpula
    anel_neon("globo_neon_emenda", "flange_juncao_globo_acrilico", 0.0032, mat_ciano)
    # 3. O filete dourado sob a placa do topo saiu (TASK-RF-056): ele atravessava a parede dos 10 tubos.
    # 4. Os LEDs da mesa nascem com a mesa arredondada, em `refazer_mesa()` (TASK-RF-052).
    # 5. Filete neon na base inferior da vitrine acrílica do coletor zig-zag (z_jogo = +0,398 m)
    barra_neon("globo_neon_vitrine_base", (0.0, -0.400, 0.396), (0.548, 0.006, 0.007), mat_ciano)
    print("[TH-2.7] 3 frisos LED neon adicionados ao acrílico do globo")


# LEDs anelares (TASK-RF-056): folga entre o tubo e a borda que o segura (invisível na tela, evita z-fighting)
# e margem de arco deixada em volta de cada peça que cruza o anel (presilha da mini câmera, parafuso).
FOLGA_NEON_M = 0.0004
MARGEM_FOLGA_NEON_M = 0.004
DIST_MAX_NEON_ASSENTADO_M = 0.001
SEGMENTOS_NEON = 256  # passo de 8 mm no anel: a folga em volta de presilhas fica justa


def _borda_externa(nome_suporte):
    """(y, raio) da faixa mais externa da peça em volta do eixo do globo, no referencial do Blender."""
    o = bpy.data.objects[nome_suporte]
    pontos = [o.matrix_world @ v.co for v in o.data.vertices]
    raios = [math.hypot(p.x - CENTRO_GLOBO_BL.x, p.z - CENTRO_GLOBO_BL.z) for p in pontos]
    r_max = max(raios)
    ys = [p.y for p, r in zip(pontos, raios) if r >= r_max - 0.0003]
    return (min(ys) + max(ys)) * 0.5, r_max


def _arvore(obj):
    bm = bmesh.new()
    bm.from_object(obj, bpy.context.evaluated_depsgraph_get())
    bm.transform(obj.matrix_world)
    arvore = BVHTree.FromBMesh(bm)
    bm.free()
    return arvore


def abrir_folgas_neon():
    """Corta cada anel neon onde ele cruzaria outra peça e tampa as pontas (TASK-RF-056).

    Roda depois de todas as peças existirem: a presilha da mini câmera nasce depois dos LEDs. O corte
    se repete até não sobrar cruzamento, porque a peça pode passar da margem em volta das faces achadas.
    """
    for anel in [o for o in bpy.data.objects if "neon_suporte" in o]:
        malha = anel.data
        raio = max(math.hypot(v.co.x, v.co.y) for v in malha.vertices)
        # Um passo a mais que a margem: senão a tampa da ponta seria recortada e refeita no mesmo lugar.
        margem_rad = MARGEM_FOLGA_NEON_M / raio + math.tau / SEGMENTOS_NEON
        mw = anel.matrix_world
        cortadas, obstaculos = 0, set()
        for rodada in range(5):
            bm = bmesh.new()
            bm.from_mesh(malha)
            bm.faces.ensure_lookup_table()
            bm_mundo = bm.copy()
            bm_mundo.transform(mw)
            arvore_anel = BVHTree.FromBMesh(bm_mundo)  # da malha já cortada: a árvore do depsgraph fica velha
            bm_mundo.free()
            angulos_cruzados = []
            for outro in bpy.data.objects:
                if outro.type != "MESH" or outro is anel:
                    continue
                pares = arvore_anel.overlap(_arvore(outro))
                if pares:
                    obstaculos.add(outro.name)
                for i, _ in pares:
                    c = mw @ bm.faces[i].calc_center_median()
                    angulos_cruzados.append(math.atan2(c.z - CENTRO_GLOBO_BL.z, c.x - CENTRO_GLOBO_BL.x))
            if not angulos_cruzados:
                bm.free()
                break
            assert rodada < 4, f"{anel.name}: folga não fechou em 5 rodadas"

            def perto_de_obstaculo(face):
                c = mw @ face.calc_center_median()
                a = math.atan2(c.z - CENTRO_GLOBO_BL.z, c.x - CENTRO_GLOBO_BL.x)
                return any(abs(math.remainder(a - b, math.tau)) <= margem_rad for b in angulos_cruzados)

            cortar = [f for f in bm.faces if perto_de_obstaculo(f)]
            cortadas += len(cortar)
            bmesh.ops.delete(bm, geom=cortar, context="FACES")
            bmesh.ops.holes_fill(bm, edges=[e for e in bm.edges if e.is_boundary], sides=0)
            bm.to_mesh(malha)
            bm.free()
            malha.update()
        print(f"[TASK-RF-056] {anel.name}: {cortadas} faces cortadas em volta de {sorted(obstaculos) or 'nada'}")


# Mesa (TASK-RF-052): cantos arredondados, corpo laqueado sobre um rodapé recuado (parece flutuar), tampo
# grafite com aro cromado e três LEDs: contorno sob o tampo, luz no rodapé e filetes verticais nas quinas.
# Mantém a altura do tampo (0,678 a 0,693 m) e a frente em y=-0,330, onde encostam a vitrine e a TV.
MESA_TAMPO = (-0.405, 0.405, -0.345, 0.700, 0.075)  # x0, x1, y0, y1, raio do canto
MESA_CORPO = (-0.385, 0.385, -0.330, 0.684, 0.060)
# Rodízios (TASK-RF-056) no vão de 55 mm sob o corpo, onde ficava o rodapé: a mesa e o globo não mudam de
# altura. Cada rodízio é garfo (gira no eixo vertical) e roda (gira no eixo dela), com pivôs próprios
# para o modo sandbox animá-los; a placa de fixação é estática.
RODIZIO_DO_CANTO_M = 0.065  # centro da placa a partir das laterais do corpo
RODIZIO_PLACA = (0.050, 0.004)  # lado, espessura
RODIZIO_RAIO_RODA = 0.018  # roda de 36 mm: 2,8 mm de folga sob a chapa do garfo
RODIZIO_LARGURA_RODA = 0.018
RODIZIO_AVANCO_M = 0.012  # deslocamento do eixo da roda em relação ao eixo de giro (rodízio "segue")
Z_TAMPO = (0.678, 0.693)
Z_CORPO = (0.055, 0.672)


def _contorno_arredondado(x0, x1, y0, y1, raio, segmentos=10, folga=0.0):
    """Retângulo de cantos redondos no plano XY, anti-horário: [(x, y, normal_x, normal_y)]."""
    x0, x1, y0, y1, raio = x0 - folga, x1 + folga, y0 - folga, y1 + folga, raio + folga
    cantos = ((x1 - raio, y0 + raio, -90.0), (x1 - raio, y1 - raio, 0.0), (x0 + raio, y1 - raio, 90.0), (x0 + raio, y0 + raio, 180.0))
    pontos = []
    for cx, cy, a0 in cantos:
        for i in range(segmentos + 1):
            a = math.radians(a0 + 90.0 * i / segmentos)
            pontos.append((cx + raio * math.cos(a), cy + raio * math.sin(a), math.cos(a), math.sin(a)))
    return pontos


def _prisma(bm, contorno, z0, z1, mat_lados, mat_topo, mat_fundo, chanfro_topo=0.0, mat_chanfro=None):
    """Extrusão vertical de um contorno, com chanfro opcional na aresta de cima."""
    def anel(z, recuo):
        return [bm.verts.new((x - nx * recuo, y - ny * recuo, z)) for x, y, nx, ny in contorno]
    baixo = anel(z0, 0.0)
    meio = anel(z1 - chanfro_topo, 0.0)
    cima = anel(z1, chanfro_topo) if chanfro_topo > 0.0 else meio
    n = len(contorno)
    for i in range(n):
        j = (i + 1) % n
        f = bm.faces.new((baixo[i], baixo[j], meio[j], meio[i]))
        f.material_index, f.smooth = mat_lados, True
        if chanfro_topo > 0.0:
            f = bm.faces.new((meio[i], meio[j], cima[j], cima[i]))
            f.material_index, f.smooth = (mat_lados if mat_chanfro is None else mat_chanfro), True
    topo = bm.faces.new(cima)
    topo.material_index = mat_topo
    fundo = bm.faces.new(list(reversed(baixo)))
    fundo.material_index = mat_fundo


def _laco_led(nome, contorno, z, altura, espessura, material, colecao):
    """Fita de LED fechada acompanhando um contorno, um pouco para fora dele."""
    bm = bmesh.new()
    perfil = ((0.0, 0.0), (espessura, 0.0), (espessura, altura), (0.0, altura))
    aneis = [[bm.verts.new((x + nx * fora, y + ny * fora, z + cima)) for fora, cima in perfil] for x, y, nx, ny in contorno]
    for i in range(len(aneis)):
        a, b = aneis[i], aneis[(i + 1) % len(aneis)]
        for k in range(4):
            bm.faces.new((a[k], b[k], b[(k + 1) % 4], a[(k + 1) % 4]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    malha = bpy.data.meshes.new(nome)
    bm.to_mesh(malha)
    bm.free()
    malha.materials.append(material)
    colecao.objects.link(bpy.data.objects.new(nome, malha))


def refazer_mesa():
    """Troca `pedestal` e `mesa` pela mesa de cantos redondos com LEDs (TASK-RF-052)."""
    colecao = bpy.data.objects["pedestal"].users_collection[0]
    for nome in ("pedestal", "mesa"):
        antigo = bpy.data.objects[nome]
        malha = antigo.data
        bpy.data.objects.remove(antigo, do_unlink=True)
        bpy.data.meshes.remove(malha)

    def objeto(nome, materiais, construir):
        bm = bmesh.new()
        construir(bm)
        malha = bpy.data.meshes.new(nome)
        bm.to_mesh(malha)
        bm.free()
        for m in materiais:
            malha.materials.append(bpy.data.materials[m])
        malha.set_sharp_from_angle(angle=math.radians(35.0))
        obj = bpy.data.objects.new(nome, malha)
        colecao.objects.link(obj)
        return obj

    corpo = _contorno_arredondado(*MESA_CORPO, segmentos=12)
    tampo = _contorno_arredondado(*MESA_TAMPO, segmentos=14)

    def pedestal(bm):  # corpo laqueado (o topo fica sob o tampo, sem encostar); o rodapé deu lugar aos rodízios
        _prisma(bm, corpo, Z_CORPO[0], Z_CORPO[1], 0, 0, 0)

    def mesa(bm):  # 0 tampo plástico quase preto, 1 aro cromado
        _prisma(bm, tampo, Z_TAMPO[0], Z_TAMPO[1], 1, 0, 1, chanfro_topo=0.0035, mat_chanfro=1)

    objeto("pedestal", ("pedestal",), pedestal)
    objeto("mesa", ("tampo_mesa", "aluminio"), mesa)

    primario = bpy.data.materials["globo_neon_primario"]
    secundario = bpy.data.materials["globo_neon_secundario"]
    _laco_led("globo_neon_mesa_contorno", _contorno_arredondado(*MESA_CORPO, segmentos=12, folga=0.004),
              Z_CORPO[1] - 0.010, 0.006, 0.004, primario, colecao)
    # Luz por baixo do corpo, colada na face de baixo, 12 mm para dentro da borda (TASK-RF-056).
    _laco_led("globo_neon_mesa_rodape", _contorno_arredondado(*MESA_CORPO, segmentos=12, folga=-0.016),
              Z_CORPO[0] - 0.0052, 0.005, 0.004, primario, colecao)
    quinas = _MalhaDetalhe(("globo_neon_secundario",))
    x0, x1, y0, y1, r = MESA_CORPO
    for cx, cy, sx, sy in ((x1 - r, y0 + r, 1, -1), (x1 - r, y1 - r, 1, 1), (x0 + r, y1 - r, -1, 1), (x0 + r, y0 + r, -1, -1)):
        d = (r + 0.0015) / math.sqrt(2.0)
        quinas.cilindro("globo_neon_secundario", 0.0028, (cx + sx * d, cy + sy * d, 0.10), (cx + sx * d, cy + sy * d, 0.62), segmentos=10)
    quinas.criar_objeto("globo_neon_mesa_quinas", colecao)
    adicionar_rodizios(colecao)
    print("[TASK-RF-052] mesa de cantos redondos com tampo quase preto (TASK-RF-058), rodízios e 3 LEDs (TASK-RF-056)")


def adicionar_rodizios(colecao):
    """Quatro rodízios giratórios com trava sob o corpo da mesa (TASK-RF-056).

    Nós: `mesa_rodizios_base` (placas e rolamentos, estáticos) e, por canto, `rodizio_<canto>_garfo`
    (origem no eixo de giro) com o filho `rodizio_<canto>_roda` (origem no eixo da roda).
    """
    x0, x1, y0, y1, _ = MESA_CORPO
    z_teto = Z_CORPO[0] - 0.0002  # face de baixo do corpo, com folga contra z-fighting
    lado, esp_placa = RODIZIO_PLACA
    z_giro = z_teto - esp_placa - 0.006  # rolamento de 6 mm sob a placa
    z_eixo = RODIZIO_RAIO_RODA
    base = _MalhaDetalhe(("aco",))
    cantos = {
        "fe": (x0 + RODIZIO_DO_CANTO_M, y0 + RODIZIO_DO_CANTO_M, 1.0),
        "fd": (x1 - RODIZIO_DO_CANTO_M, y0 + RODIZIO_DO_CANTO_M, 1.0),
        "te": (x0 + RODIZIO_DO_CANTO_M, y1 - RODIZIO_DO_CANTO_M, -1.0),
        "td": (x1 - RODIZIO_DO_CANTO_M, y1 - RODIZIO_DO_CANTO_M, -1.0),
    }
    meia = RODIZIO_LARGURA_RODA * 0.5
    for canto, (cx, cy, para_dentro) in cantos.items():
        base.caixa("aco", (cx, cy, z_teto - esp_placa * 0.5), (lado, lado, esp_placa), chanfro=0.0015)
        base.cilindro("aco", 0.019, (cx, cy, z_giro), (cx, cy, z_teto - esp_placa), segmentos=24)

        # Garfo: chapa de cima e duas pernas até o eixo, recuado para dentro da mesa; pedal da trava atrás.
        ye = cy + para_dentro * RODIZIO_AVANCO_M
        garfo = _MalhaDetalhe(("aco", "motor_borracha"))
        garfo.cilindro("aco", 0.016, (cx, cy, z_giro - 0.003), (cx, cy, z_giro), segmentos=24)
        garfo.caixa("aco", (cx, (cy + ye) * 0.5, z_giro - 0.0045), (RODIZIO_LARGURA_RODA + 0.010, 0.036, 0.003))
        for sx in (-1.0, 1.0):
            xl = cx + sx * (meia + 0.0035)
            garfo.caixa("aco", (xl, ye, (z_giro - 0.006 + z_eixo - 0.004) * 0.5),
                        (0.003, 0.016, z_giro - 0.006 - z_eixo + 0.004))
        garfo.caixa("motor_borracha", (cx, cy - para_dentro * 0.012, z_giro - 0.008), (0.014, 0.014, 0.004), chanfro=0.001)
        obj_garfo = garfo.criar_objeto(f"rodizio_{canto}_garfo", colecao)
        definir_origem_mundo(obj_garfo, Vector((cx, cy, z_giro)))

        # Roda: banda de borracha, cubo de alumínio e o pino do eixo, que passa pelas pernas do garfo.
        roda = _MalhaDetalhe(("motor_borracha", "aluminio", "aco"))
        roda.cilindro("motor_borracha", RODIZIO_RAIO_RODA, (cx - meia, ye, z_eixo), (cx + meia, ye, z_eixo), segmentos=32)
        roda.cilindro("aluminio", 0.009, (cx - meia - 0.0004, ye, z_eixo), (cx + meia + 0.0004, ye, z_eixo), segmentos=20)
        roda.cilindro("aco", 0.0025, (cx - meia - 0.0050, ye, z_eixo), (cx + meia + 0.0050, ye, z_eixo), segmentos=10)
        obj_roda = roda.criar_objeto(f"rodizio_{canto}_roda", colecao)
        definir_origem_mundo(obj_roda, Vector((cx, ye, z_eixo)))
        bpy.context.view_layer.update()  # matrix_world do garfo e da roda ainda refletem a origem antiga
        _anexar_mantendo_posicao(obj_roda, obj_garfo)
    base.criar_objeto("mesa_rodizios_base", colecao)
    print(f"[TASK-RF-056] 4 rodízios: placa sob o corpo em z={z_teto:.4f}, eixo da roda em z={z_eixo:.3f}")


def adicionar_mini_camera_mesa():
    """Mini câmera moderna num gimbal de dois eixos presa no aro da boca do globo (`cam_mesa_*`).

    Vive dentro de `globo_stresa_th.glb` para que cada instância no modo multi-globo (1..6) tenha a sua.
    Partes (TASK-RF-052; TASK-RF-054 tirou a câmera da mesa e a prendeu no aro, fixa, apontada para a catraca):
    - suporte fixo: abraçadeira no aro, cantoneira, plataforma e motor de giro;
    - `cam_mesa_garfo`: garfo em U, girado só em torno da vertical na direção da catraca;
    - `cam_mesa_cabeca`: corpo arredondado com lente, pivô no eixo de inclinação, apontado para a catraca.
    A câmera de vídeo do jogo usa o mesmo pivô e o mesmo alvo (`PIVO_CAMERA_MESA`, `ALVO_CATRACA_PIP`).
    """
    def criar_mat(nome, cor_rgb, metallic=0.0, roughness=0.35, coat=0.0, coat_roughness=0.1, emissive=None, emission_strength=0.0):
        mat = bpy.data.materials.new(name=nome)
        mat.use_nodes = True
        bsdf = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        bsdf.inputs["Base Color"].default_value = (*cor_rgb, 1.0)
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
        if "Coat Weight" in bsdf.inputs:
            bsdf.inputs["Coat Weight"].default_value = coat
            bsdf.inputs["Coat Roughness"].default_value = coat_roughness
        if emissive is not None and "Emission Color" in bsdf.inputs:
            bsdf.inputs["Emission Color"].default_value = (*emissive, 1.0)
            bsdf.inputs["Emission Strength"].default_value = emission_strength
        return mat

    criar_mat("cam_mesa_metal", (0.72, 0.75, 0.80), metallic=0.92, roughness=0.22)
    criar_mat("cam_mesa_corpo_mat", (0.04, 0.042, 0.048), metallic=0.65, roughness=0.32, coat=0.6, coat_roughness=0.2)
    criar_mat("cam_mesa_carcaca", (0.13, 0.135, 0.145), metallic=0.55, roughness=0.30, coat=0.8, coat_roughness=0.15)
    criar_mat("cam_mesa_vidro", (0.04, 0.06, 0.11), metallic=0.15, roughness=0.06, coat=1.0, coat_roughness=0.03)
    criar_mat("cam_mesa_tally_led", (1.0, 0.12, 0.10), roughness=0.15, emissive=(1.0, 0.10, 0.08), emission_strength=4.0)
    criar_mat("cam_mesa_borracha", (0.02, 0.02, 0.022), roughness=0.7)
    mats = ("cam_mesa_metal", "cam_mesa_corpo_mat", "cam_mesa_vidro", "cam_mesa_tally_led", "cam_mesa_borracha",
            "cam_mesa_carcaca")
    colecao = bpy.context.scene.collection

    # Coordenadas em Z-up do Blender (X_bl = X_jogo, Y_bl = -Z_jogo, Z_bl = Y_jogo)
    # Câmera pendurada embaixo do aro da boca (r=0,289 a 0,314 m, y=-0,286 a -0,270), de cabeça para baixo, sem
    # nada apoiando por baixo, olhando para trás e para baixo, para a catraca. Menor que a da mesa (70%).
    escala = 0.70
    alvo_catraca_bl = Vector((0.001, -0.055, 0.905))  # `ALVO_CATRACA_PIP` = (0,001; 0,905; 0,055) no jogo
    r_aro, y_aro = 0.3017, -0.2782
    z_abracadeira = CENTRO_GLOBO_BL.z - r_aro
    z_haste = z_abracadeira - 0.017  # base da abraçadeira
    z_giro = z_haste - 0.012 - 0.008 - 0.0014  # haste, motor de giro invertido e tampa: origem do garfo
    h = 0.026  # comprimento dos braços do garfo, em medida de modelo (antes da escala)
    cam_x, cam_y_bl, cam_z_bl = 0.0, y_aro, z_giro - h * escala  # `PIVO_CAMERA_MESA` no Rust
    pos_cam_bl = Vector((cam_x, cam_y_bl, cam_z_bl))
    dir_cam = (alvo_catraca_bl - pos_cam_bl).normalized()
    dir_horizontal = Vector((dir_cam.x, dir_cam.y, 0.0)).normalized()

    # --- Suporte fixo: abraçadeira no ponto mais baixo do aro, haste curta e motor de giro pendurado
    suporte = _MalhaDetalhe(mats)
    suporte.caixa("cam_mesa_metal", (cam_x, y_aro, z_abracadeira), (0.022, 0.026, 0.034), chanfro=0.0015, segmentos_chanfro=2)
    for dx in (-0.006, 0.006):
        suporte.cilindro("cam_mesa_metal", 0.0022, (cam_x + dx, y_aro - 0.013, z_abracadeira + 0.008),
                         (cam_x + dx, y_aro - 0.0155, z_abracadeira + 0.008), segmentos=6)
    suporte.cilindro("cam_mesa_metal", 0.0045, (cam_x, y_aro, z_haste), (cam_x, y_aro, z_haste - 0.012), segmentos=16)
    suporte.cilindro("cam_mesa_corpo_mat", 0.0116, (cam_x, y_aro, z_haste - 0.012), (cam_x, y_aro, z_haste - 0.020), segmentos=28)
    suporte.cilindro("cam_mesa_metal", 0.0118, (cam_x, y_aro, z_haste - 0.020), (cam_x, y_aro, z_giro), segmentos=28)
    suporte.criar_objeto("cam_mesa_base", colecao)

    # --- Garfo: placa e dois braços até o eixo de inclinação; pendurado, fica de cabeça para baixo
    garfo = _MalhaDetalhe(mats)
    garfo.caixa("cam_mesa_corpo_mat", (0.0, 0.0, 0.0035), (0.058, 0.022, 0.007), chanfro=0.002, segmentos_chanfro=2)
    for lado in (-1.0, 1.0):
        garfo.caixa("cam_mesa_corpo_mat", (lado * 0.0260, 0.0, h * 0.5), (0.005, 0.018, h), chanfro=0.0015, segmentos_chanfro=2)
        garfo.cilindro("cam_mesa_corpo_mat", 0.0095, (lado * 0.0235, 0.0, h), (lado * 0.0285, 0.0, h), segmentos=28)
    # Motor de inclinação no braço direito, com tampa metálica
    garfo.cilindro("cam_mesa_corpo_mat", 0.0115, (0.0285, 0.0, h), (0.0355, 0.0, h), segmentos=28)
    garfo.cilindro("cam_mesa_metal", 0.0095, (0.0355, 0.0, h), (0.0365, 0.0, h), segmentos=28)
    obj_garfo = garfo.criar_objeto("cam_mesa_garfo", colecao)
    obj_garfo.location = (cam_x, cam_y_bl, z_giro)
    obj_garfo.rotation_mode = "QUATERNION"
    obj_garfo.rotation_quaternion = dir_horizontal.to_track_quat("Y", "Z") @ Quaternion((0.0, 1.0, 0.0), math.pi)
    obj_garfo.scale = (escala, escala, escala)

    # --- Cabeça (aponta para o alvo): corpo arredondado, lente com anel de foco, vidro, tally e respiros
    cabeca = _MalhaDetalhe(mats)
    cabeca.caixa("cam_mesa_carcaca", (0.0, -0.004, 0.0), (0.036, 0.050, 0.032), chanfro=0.0105, segmentos_chanfro=4)
    cabeca.cilindro("cam_mesa_corpo_mat", 0.0135, (0.0, 0.020, 0.0), (0.0, 0.034, 0.0), segmentos=32)
    cabeca.cilindro("cam_mesa_metal", 0.0145, (0.0, 0.026, 0.0), (0.0, 0.031, 0.0), segmentos=32)
    cabeca.cilindro("cam_mesa_corpo_mat", 0.0140, (0.0, 0.034, 0.0), (0.0, 0.041, 0.0), segmentos=32)
    cabeca.cilindro("cam_mesa_metal", 0.0120, (0.0, 0.0410, 0.0), (0.0, 0.0415, 0.0), segmentos=32)
    cabeca.cilindro("cam_mesa_vidro", 0.0105, (0.0, 0.0405, 0.0), (0.0, 0.0420, 0.0), segmentos=32)
    cabeca.cilindro("cam_mesa_tally_led", 0.0025, (0.0, 0.014, 0.0158), (0.0, 0.014, 0.0172), segmentos=12)
    for dz in (-0.004, 0.0, 0.004):  # respiros na face plana de trás
        cabeca.caixa("cam_mesa_borracha", (0.0, -0.0291, dz), (0.012, 0.0012, 0.0020))
    for lado in (-1.0, 1.0):  # cubos do eixo de inclinação, encaixados nos braços do garfo
        cabeca.cilindro("cam_mesa_metal", 0.0070, (lado * 0.0175, 0.0, 0.0), (lado * 0.0232, 0.0, 0.0), segmentos=20)
    obj_cabeca = cabeca.criar_objeto("cam_mesa_cabeca", colecao)
    obj_cabeca.location = pos_cam_bl
    obj_cabeca.rotation_mode = "QUATERNION"
    obj_cabeca.rotation_quaternion = dir_cam.to_track_quat("Y", "Z")
    obj_cabeca.scale = (escala, escala, escala)
    print(f"[TASK-RF-054] mini câmera pendurada no aro da boca, pivô em {tuple(round(c, 4) for c in pos_cam_bl)}")


def adicionar_tv_frontal_mesa():
    """Modela um monitor/TV broadcast em relevo na face frontal azul do pedestal, logo abaixo
    da caixa coletora zig-zag, com tela 16:10 UV-mapeada (`tv_mesa_tela`) para o RenderTarget da câmera.
    """
    def criar_mat(nome, cor_rgb, metallic=0.0, roughness=0.35, coat=0.0, coat_roughness=0.1):
        mat = bpy.data.materials.new(name=nome)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes["Principled BSDF"]
        bsdf.inputs["Base Color"].default_value = (*cor_rgb, 1.0)
        bsdf.inputs["Metallic"].default_value = metallic
        bsdf.inputs["Roughness"].default_value = roughness
        if "Coat Weight" in bsdf.inputs:
            bsdf.inputs["Coat Weight"].default_value = coat
            bsdf.inputs["Coat Roughness"].default_value = coat_roughness
        return mat

    m_suporte = criar_mat("tv_mesa_suporte_mat", (0.03, 0.035, 0.05), metallic=0.82, roughness=0.36)
    m_moldura = criar_mat("tv_mesa_moldura_mat", (0.045, 0.055, 0.08), metallic=0.78, roughness=0.22, coat=0.55, coat_roughness=0.08)
    m_friso = criar_mat("tv_mesa_friso_mat", (0.84, 0.74, 0.52), metallic=0.92, roughness=0.18)
    m_tela_padrao = criar_mat("tv_mesa_tela_mat", (0.03, 0.05, 0.10), metallic=0.0, roughness=0.12)
    m_led = bpy.data.materials.get("globo_neon_primario") or m_friso

    # Face frontal do pedestal está em Y_bl = -0.330; caixa zig-zag termina em Z_bl = 0.393.
    # TV fica centralizada em X = 0.0, Z_bl = 0.205 (altura 0.338 m -> Z ∈ [0.036, 0.374]).
    z_centro = 0.205
    larg_ext = 0.556
    alt_ext = 0.338
    y_pedestal = -0.330

    # 1. Suporte/pescoço traseiro encaixado na frente do pedestal (dá volume/sombra de TV montada)
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, y_pedestal - 0.011, z_centro))
    suporte = bpy.context.active_object
    suporte.name = "tv_mesa_suporte"
    suporte.scale = (0.470, 0.022, 0.258)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    suporte.data.materials.append(m_suporte)

    # 2. Carcaça principal da TV em relevo (protuberância até Y_bl = -0.379) com chanfro sutil nas bordas
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, y_pedestal - 0.035, z_centro))
    moldura = bpy.context.active_object
    moldura.name = "tv_mesa_moldura"
    moldura.scale = (larg_ext, 0.028, alt_ext)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    bm = bmesh.new()
    bm.from_mesh(moldura.data)
    bmesh.ops.bevel(bm, geom=list(bm.edges), offset=0.0045, segments=2, affect="EDGES", clamp_overlap=True)
    bm.to_mesh(moldura.data)
    bm.free()
    moldura.data.update()
    moldura.data.materials.append(m_moldura)

    # 3. Frisos metálicos finos superior e inferior + filete LED neon na base da moldura
    y_friso = y_pedestal - 0.049
    for nome_f, dz, esp_z, mat_f in (
        ("tv_mesa_friso_topo", alt_ext * 0.5 - 0.003, 0.005, m_friso),
        ("tv_mesa_friso_base", -alt_ext * 0.5 + 0.003, 0.005, m_friso),
        ("tv_mesa_led_base", -alt_ext * 0.5 - 0.002, 0.0045, m_led),
    ):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, y_friso, z_centro + dz))
        f_obj = bpy.context.active_object
        f_obj.name = nome_f
        f_obj.scale = (larg_ext - 0.016, 0.006, esp_z)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        f_obj.data.materials.append(mat_f)

    # 4. Tela plana 16:10 (`0.512 × 0.320 m`) com UVs exatos voltados para -Y_bl (+Z_bevy = frente)
    tela_w = 0.512
    tela_h = 0.320
    y_tela = y_pedestal - 0.0505  # 1,5 mm à frente da carcaça (-0.379) para zero z-fighting
    mesh_tela = bpy.data.meshes.new("tv_mesa_tela_mesh")
    bm = bmesh.new()
    v_bl = bm.verts.new((-tela_w * 0.5, y_tela, z_centro - tela_h * 0.5))
    v_br = bm.verts.new((tela_w * 0.5, y_tela, z_centro - tela_h * 0.5))
    v_tr = bm.verts.new((tela_w * 0.5, y_tela, z_centro + tela_h * 0.5))
    v_tl = bm.verts.new((-tela_w * 0.5, y_tela, z_centro + tela_h * 0.5))
    face = bm.faces.new((v_bl, v_br, v_tr, v_tl))
    uv_layer = bm.loops.layers.uv.new("UVMap")
    uvs = ((0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0))
    for loop, uv in zip(face.loops, uvs):
        loop[uv_layer].uv = uv
    bm.normal_update()
    bm.to_mesh(mesh_tela)
    bm.free()
    tela = bpy.data.objects.new("tv_mesa_tela", mesh_tela)
    bpy.context.collection.objects.link(tela)
    tela.data.materials.append(m_tela_padrao)
    print(f"[TASK-RF-039] TV broadcast frontal modelada (tela {tela_w:.3f}×{tela_h:.3f} m em Y_bl={y_tela:.4f})")


def main():
    entrada, saida, render_dir, blend_final = argumentos()
    bpy.ops.wm.open_mainfile(filepath=entrada)
    # Aplica modificadores ANTES de remover objetos auxiliares (ex.: Mirror/Array podem referenciar Empty).
    aplicar_modificadores()
    remover_objetos_descartaveis()
    simplificar_parafusos_do_addon()
    corrigir_materiais()
    reservatorio_todo_em_acrilico()
    furar_placa_dos_tubos()
    preparar_agitador()
    preparar_catraca()
    preparar_demais_nos()
    refazer_montagem_do_cubo()
    trocar_travas()
    sanear_malhas_zfighting()
    adicionar_leds_neon_acrilico()
    refazer_mesa()
    adicionar_mini_camera_mesa()
    adicionar_tv_frontal_mesa()
    detalhar_motor()
    adicionar_pistao_catraca()
    abrir_folgas_neon()
    auditar_geometria()

    bpy.ops.export_scene.gltf(
        filepath=saida,
        export_format="GLB",
        export_yup=True,
        export_apply=True,
        export_extras=True,  # comprimento de repouso da mola do pistão (TASK-RF-051)
    )
    tam_mb = os.path.getsize(saida) / (1024 * 1024)
    print(f"[TH-2.7] GLB exportado em {saida} ({tam_mb:.2f} MB)")

    if blend_final:
        # Cópia da cena pronta (com as peças geradas) para ver e guardar no Blender; a origem não muda.
        if os.path.exists(blend_final):
            raise SystemExit(f"--salvar-blend não sobrescreve versões: {blend_final} já existe")
        bpy.ops.wm.save_as_mainfile(filepath=blend_final, copy=True)
        print(f"[TASK-RF-052] cena pronta salva em {blend_final}")

    if render_dir:
        renderizar_conferencia(render_dir)


if __name__ == "__main__":
    main()
