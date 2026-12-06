"""Prepara o modelo 3D modelado pelo mantenedor (th-2.7.blend) para uso com a física do modo --sorteio.

Uso, sem janela:
    blender --background --factory-startup --python ferramentas/blender/preparar_globo_th.py -- \
        [--entrada caminho.blend] [--saida caminho.glb] [--render pasta_renders]

Mantém o .blend de origem intacto. Aplica no pipeline:
- Remove objetos ocultos pelo olho/render no Blender (Empty, cilindro-inutil,
  cilindro_buraco_saida_bolas_escondido, eixo-novo, parafuso_flange_11) e a bola de referência
  estática (bola_sorteio_50mm).
- Converte modificadores (Geometry Nodes Array e Mirror), aplica escalas/rotações e recalcula
  normais de peças que tinham escala negativa.
- Atribui materiais coerentes às peças sem material, remove slot vazio de camara e corrige
  Roughness fora do intervalo [0, 1].
- Prepara os 5 nós animados com nomes exatos, pivôs nos eixos físicos e rotação/escala identidade:
  - roda_de_pas (de roda_de_pas_traseiras, eixo em (0, 0, 1.295))
  - agitador (união de cone_rotor_interno + hastes_agitador_1 + pa_menor_agitador_1, centrado em
    (0, 0, 1.295), sem inclinação de bamboleio e com folga radial limpa dentro da câmara em 360°)
  - travas (de travas_bola_superior, pivô em (0, -0.049, 1.7))
  - catraca_rotativa (união de cadeira + placa-lateral, pivô no eixo de eixo_catraca,
    repouso 0° = fechada, abertura = -48,6° em X sob o furo)
  - pino_trava (de pino-trava-bola-caixa-coletara-principal)
- Executa auditoria geométrica automatizada antes de exportar o GLB (falha se houver violação).
"""

import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SORTEIO = os.path.join(RAIZ, "assets", "sorteio")
ENTRADA_PADRAO = os.path.join(SORTEIO, "globo3-catraca-completo-editato-th-2.8.1-atual.blend")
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
    "cadeira": "acrilico_denso",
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
    opts = {"--entrada": ENTRADA_PADRAO, "--saida": SAIDA_PADRAO, "--render": None}
    for chave, valor in zip(args[::2], args[1::2]):
        if chave not in opts:
            raise SystemExit(f"argumento desconhecido: {chave}")
        opts[chave] = os.path.abspath(os.path.expanduser(valor))
    return opts["--entrada"], opts["--saida"], opts["--render"]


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
    "estrutura": {
        "Base Color": (0.50, 0.53, 0.56, 1.0),
        "Metallic": 0.04,
        "Roughness": 0.64,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.0,
        "Coat Roughness": 0.25,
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
    "pedestal": {
        "Base Color": (0.14, 0.56, 0.90, 1.0),
        "Metallic": 0.16,
        "Roughness": 0.24,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.72,
        "Coat Roughness": 0.08,
    },
    "tampo_mesa": {
        "Base Color": (0.042, 0.052, 0.072, 1.0),
        "Metallic": 0.22,
        "Roughness": 0.44,
        "Alpha": 1.0,
        "IOR": 1.5,
        "Coat Weight": 0.06,
        "Coat Roughness": 0.22,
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
    for nome_novo in ("acrilico_calha", "acrilico_denso", "tampo_mesa"):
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
    # na calha, nas placas laterais e no miolo central da catraca (`cadeira`).
    # Antes, `min(arestas) < 9 mm` classificava triângulos finos nas faces planas como borda fosca,
    # criando riscos diagonais atravessando o acrílico; agora dissolvemos coplanares, limpamos faces
    # degeneradas, separamos arestas vivas (> 30°) e classificamos por orientação e largura efetiva.
    mat_calha = bpy.data.materials["acrilico_calha"]
    mat_denso = bpy.data.materials["acrilico_denso"]
    mat_borda = bpy.data.materials["bordas_do_acrilico"]
    for nome_peca in ("caixa-coletara-principal", "placa-lateral", "cadeira"):
        obj = bpy.data.objects.get(nome_peca)
        if not obj or obj.type != "MESH":
            continue
        mat_base = mat_denso if nome_peca == "cadeira" else mat_calha
        obj.data.materials.clear()
        obj.data.materials.append(mat_base)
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

    # Aplica tampo metálico escuro dedicado à placa superior `mesa` para destacar a calha e a catraca em acrílico.
    obj_mesa = bpy.data.objects.get("mesa")
    if obj_mesa and obj_mesa.type == "MESH":
        obj_mesa.data.materials.clear()
        obj_mesa.data.materials.append(bpy.data.materials["tampo_mesa"])
        print("[TASK-RF-040] mesa: material tampo_mesa (grafite metálico escuro) aplicado")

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

    def caixa(self, material, centro, dimensoes, rot_y_graus=0.0, chanfro=0.0):
        antes = set(self.bm.faces)
        m = (
            Matrix.Translation(centro)
            @ Matrix.Rotation(math.radians(rot_y_graus), 4, "Y")
            @ Matrix.Diagonal((*dimensoes, 1.0))
        )
        geo = bmesh.ops.create_cube(self.bm, size=1.0, matrix=m)
        if chanfro > 0.0:
            arestas = list({e for v in geo["verts"] for e in v.link_edges})
            bmesh.ops.bevel(self.bm, geom=arestas, offset=chanfro, segments=1, affect="EDGES")
        self._marcar(antes, material, False)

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


def _cabo_detalhe_motor(nome, pontos, raio, material, colecao):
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
    _material_detalhe_motor("motor_borracha", (0.025, 0.027, 0.03), 0.0, 0.62)
    _material_detalhe_motor("motor_plaqueta", (0.08, 0.10, 0.16), 0.55, 0.35)
    mats = ("estrutura", "aluminio", "aco", "motor_borracha", "motor_plaqueta")

    # --- Caixa de rolamentos superior: carcaça r=58 mm de y=0,330 a 0,465; flange r=78 mm até y=0,343
    sup = _MalhaDetalhe(mats)
    xs, zs = EIXO_MOTOR_SUPERIOR
    for k in range(12):
        a = math.radians(15.0 + 30.0 * k)
        r = 0.0615
        sup.caixa("estrutura", (xs + r * math.cos(a), 0.4035, zs + r * math.sin(a)), (0.007, 0.115, 0.0035),
                  rot_y_graus=-math.degrees(a))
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
    # Bico de graxa no topo da carcaça, perto da flange
    z_topo = zs + 0.058
    sup.cilindro("aco", 0.0040, (xs, 0.365, z_topo - 0.001), (xs, 0.365, z_topo + 0.003), segmentos=6)
    sup.cilindro("aco", 0.0018, (xs, 0.365, z_topo + 0.003), (xs, 0.365, z_topo + 0.008), segmentos=10)
    sup.cilindro("aco", 0.0026, (xs, 0.365, z_topo + 0.008), (xs, 0.365, z_topo + 0.0105), segmentos=10)
    # Sensor de rotação no topo (os braços do suporte chegam pelas laterais), com prensa-cabo atrás
    sup.caixa("motor_borracha", (xs, 0.425, z_topo + 0.007), (0.020, 0.030, 0.014), chanfro=0.0012)
    sup.caixa("aluminio", (xs, 0.425, z_topo + 0.0145), (0.014, 0.022, 0.0012))
    sup.cilindro("aco", 0.0035, (xs, 0.440, z_topo + 0.007), (xs, 0.446, z_topo + 0.007), segmentos=6)
    # Flanges da polia (r=42 mm de y=0,560 a 0,572)
    sup.cilindro_y("aluminio", 0.0455, 0.5585, 0.5600, xs, zs)
    sup.cilindro_y("aluminio", 0.0455, 0.5720, 0.5735, xs, zs)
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
        # A coluna do suporte atravessa o topo do motor em y=0,42..0,46: as aletas de cima param nela.
        trechos = [(0.341, 0.415), (0.465, 0.539)] if 60.0 <= graus <= 120.0 else [(0.341, 0.539)]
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
    # Olhal de içamento atrás da coluna
    inf.cilindro("aco", 0.0030, (xi, 0.500, zi + 0.050), (xi, 0.500, zi + 0.062), segmentos=10)
    inf.anel_vertical("aco", (xi, 0.500, zi + 0.0705), 0.0075, 0.0030)
    # Flanges da polia (r=32 mm de y=0,560 a 0,572)
    inf.cilindro_y("aluminio", 0.0355, 0.5585, 0.5600, xi, zi)
    inf.cilindro_y("aluminio", 0.0355, 0.5720, 0.5735, xi, zi)
    inf.criar_objeto(PREFIXO_DETALHE_MOTOR + "inferior", colecao)

    # --- Cabos: caixa de ligação até a mesa; sensor de rotação descendo pela coluna até o motor
    borracha = bpy.data.materials["motor_borracha"]
    z_cabo = z_base_cx + 0.016
    _cabo_detalhe_motor(PREFIXO_DETALHE_MOTOR + "cabo_motor", [
        (xi - 0.025, 0.380, z_cabo), (xi - 0.042, 0.380, z_cabo - 0.004),
        (xi - 0.060, 0.372, 0.760), (xi - 0.062, 0.360, 0.721),
    ], 0.0028, borracha, colecao)
    _cabo_detalhe_motor(PREFIXO_DETALHE_MOTOR + "cabo_sensor", [
        (xs, 0.446, z_topo + 0.007), (xs + 0.030, 0.468, zs + 0.050), (xs + 0.047, 0.472, zs),
        (0.035, 0.455, 1.200), (0.029, 0.450, 1.100), (0.029, 0.450, z_base_cx + 0.004),
    ], 0.0020, borracha, colecao)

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
    # depois deitado na mesa até a base do motor, onde chega o cabo dele.
    borracha = bpy.data.materials["motor_borracha"]
    saida_conector = a + direcao.to_track_quat("Z", "Y") @ Vector((0.020, 0.0, 0.016))
    no_eixo = Vector((xp + 0.026, a.y, a.z))
    curto = _cabo_detalhe_motor(PREFIXO_PISTAO + "cabo_corpo", [
        saida_conector, saida_conector + Vector((0.006, 0.0, -0.004)), no_eixo,
    ], 0.0022, borracha, colecao)
    _anexar_mantendo_posicao(curto, obj_corpo)
    _cabo_detalhe_motor(PREFIXO_PISTAO + "cabo_mesa", [
        no_eixo, Vector((xp + 0.031, a.y + 0.012, 0.700)), Vector((xp + 0.031, 0.130, 0.6955)),
        Vector((-0.047, 0.300, 0.6955)), Vector((-0.050, 0.336, 0.701)), Vector((-0.050, 0.352, 0.7205)),
    ], 0.0022, borracha, colecao)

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
    tela_tv = bpy.data.objects.get("tv_mesa_tela")
    assert tela_tv is not None and tela_tv.type == "MESH" and len(tela_tv.data.uv_layers) > 0, (
        "tela da TV frontal (`tv_mesa_tela`) ausente ou sem mapa UV"
    )
    print("[AUDITORIA] Anti-z-fighting + mini câmera PTZ + TV frontal UV OK")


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
    mat_quente = criar_mat_neon("globo_neon_secundario", (1.0, 0.72, 0.28), 5.2)

    def anel_neon(nome, y_bl, raio, esp, mat):
        # Torus no plano XZ do Blender (perpendicular ao eixo Y_bl / Z_jogo do globo)
        bpy.ops.mesh.primitive_torus_add(
            major_radius=raio,
            minor_radius=esp,
            major_segments=96,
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

    def barra_neon(nome, loc_bl, dim_bl, mat):
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=loc_bl)
        o = bpy.context.active_object
        o.name = nome
        o.scale = dim_bl
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        o.data.materials.clear()
        o.data.materials.append(mat)

    # 1. Anel neon ciano na borda frontal do aro/acrílico da boca (z_jogo = +0,268 m)
    anel_neon("globo_neon_boca", -0.268, 0.323, 0.0036, mat_ciano)
    # 2. Anel neon na emenda central da cúpula de acrílico (z_jogo = -0,058 m)
    anel_neon("globo_neon_emenda", 0.058, 0.354, 0.0032, mat_ciano)
    # 3. Filete neon dourado na borda frontal superior do suporte dos 10 tubos de acrílico
    barra_neon("globo_neon_tubos_topo", (0.0, -0.072, 2.048), (0.610, 0.006, 0.007), mat_quente)
    # 4. Filetes neon perimetrais sob o tampo metálico da mesa (Y_jogo = 0,676 m)
    barra_neon("globo_neon_mesa_frente", (0.0, -0.336, 0.676), (0.788, 0.008, 0.008), mat_ciano)
    barra_neon("globo_neon_mesa_esq", (-0.394, 0.180, 0.676), (0.008, 1.028, 0.008), mat_quente)
    barra_neon("globo_neon_mesa_dir", (0.394, 0.180, 0.676), (0.008, 1.028, 0.008), mat_quente)
    # 5. Filete neon na base inferior da vitrine acrílica do coletor zig-zag (z_jogo = +0,398 m)
    barra_neon("globo_neon_vitrine_base", (0.0, -0.400, 0.396), (0.548, 0.006, 0.007), mat_ciano)
    print("[TH-2.7] 7 frisos LED neon adicionados ao acrílico e base do globo")


def adicionar_mini_camera_mesa():
    """Adiciona a mini câmera broadcast PTZ sobre o tampo da mesa (`cam_mesa_*`).

    Vive dentro de `globo_stresa_th.glb` para que cada instância no modo multi-globo (1..6) possua
    sua própria câmera posicionada corretamente e com cabeça articulada (`cam_mesa_cabeca`) girando
    em coordenadas locais daquele globo.
    """
    def criar_mat(nome, cor_rgb, metallic=0.0, roughness=0.35, coat=0.0, coat_roughness=0.1, emissive=None, emission_strength=0.0):
        mat = bpy.data.materials.new(name=nome)
        mat.use_nodes = True
        bsdf = mat.node_tree.nodes["Principled BSDF"]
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

    m_truss = criar_mat("cam_mesa_haste_mat", (0.72, 0.75, 0.80), metallic=0.92, roughness=0.22)
    m_champanhe = criar_mat("cam_mesa_champanhe", (0.86, 0.74, 0.50), metallic=0.90, roughness=0.20)
    m_corpo = criar_mat("cam_mesa_corpo_mat", (0.06, 0.075, 0.11), metallic=0.80, roughness=0.28)
    m_vidro = criar_mat("cam_mesa_vidro", (0.04, 0.06, 0.11), metallic=0.15, roughness=0.06, coat=1.0, coat_roughness=0.03)
    m_tally = criar_mat("cam_mesa_tally_led", (1.0, 0.12, 0.10), roughness=0.15, emissive=(1.0, 0.10, 0.08), emission_strength=4.0)

    def suavizar(obj):
        for p in obj.data.polygons:
            p.use_smooth = True

    # Coordenadas em Z-up do Blender (X_bl = X_jogo, Y_bl = -Z_jogo, Z_bl = Y_jogo)
    z_mesa = 0.6930
    cam_x = 0.235
    cam_y_bl = -0.300
    cam_z_bl = z_mesa + 0.072  # 0.765 m (pivô PTZ da cabeça)
    alvo_calha_bl = Vector((0.001, -0.300, 0.736))
    pos_cam_bl = Vector((cam_x, cam_y_bl, cam_z_bl))
    dir_cam = (alvo_calha_bl - pos_cam_bl).normalized()
    # +Y local no Blender vira -Z no glTF Y-up (convenção exata de Transform::looking_at no Bevy)
    rot_cabeca_padrao = dir_cam.to_track_quat("Y", "Z").to_euler()

    # Base circular rente ao tampo + haste vertical + pivô esférico
    bpy.ops.mesh.primitive_cylinder_add(vertices=28, radius=0.028, depth=0.008, location=(cam_x, cam_y_bl, z_mesa + 0.004))
    base = bpy.context.active_object
    base.name = "cam_mesa_base"
    base.data.materials.append(m_truss)
    suavizar(base)

    bpy.ops.mesh.primitive_cylinder_add(vertices=18, radius=0.007, depth=0.058, location=(cam_x, cam_y_bl, z_mesa + 0.036))
    haste = bpy.context.active_object
    haste.name = "cam_mesa_haste"
    haste.data.materials.append(m_truss)
    suavizar(haste)

    bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=10, radius=0.011, location=(cam_x, cam_y_bl, z_mesa + 0.062))
    junta = bpy.context.active_object
    junta.name = "cam_mesa_pivo"
    junta.data.materials.append(m_champanhe)
    suavizar(junta)

    # Nó articulado pai da cabeça (`cam_mesa_cabeca`)
    cabeca = bpy.data.objects.new("cam_mesa_cabeca", None)
    bpy.context.collection.objects.link(cabeca)
    cabeca.location = pos_cam_bl
    cabeca.rotation_euler = rot_cabeca_padrao

    def anexar(obj):
        obj.parent = cabeca

    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, 0.0, 0.0))
    corpo = bpy.context.active_object
    corpo.name = "cam_mesa_corpo"
    corpo.scale = (0.044, 0.066, 0.042)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    corpo.data.materials.append(m_corpo)
    anexar(corpo)

    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.017, depth=0.026, location=(0.0, 0.044, 0.0), rotation=(math.pi * 0.5, 0.0, 0.0))
    barril = bpy.context.active_object
    barril.name = "cam_mesa_lente_barril"
    barril.data.materials.append(m_corpo)
    suavizar(barril)
    anexar(barril)

    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.0185, depth=0.005, location=(0.0, 0.048, 0.0), rotation=(math.pi * 0.5, 0.0, 0.0))
    anel = bpy.context.active_object
    anel.name = "cam_mesa_anel_foco"
    anel.data.materials.append(m_champanhe)
    suavizar(anel)
    anexar(anel)

    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.014, depth=0.004, location=(0.0, 0.056, 0.0), rotation=(math.pi * 0.5, 0.0, 0.0))
    vidro = bpy.context.active_object
    vidro.name = "cam_mesa_vidro"
    vidro.data.materials.append(m_vidro)
    suavizar(vidro)
    anexar(vidro)

    bpy.ops.mesh.primitive_cylinder_add(vertices=14, radius=0.0045, depth=0.007, location=(0.0, 0.0, 0.0245))
    tally = bpy.context.active_object
    tally.name = "cam_mesa_tally"
    tally.data.materials.append(m_tally)
    suavizar(tally)
    anexar(tally)
    print("[TASK-RF-039] mini câmera PTZ (`cam_mesa_cabeca`) incorporada ao globo")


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
    entrada, saida, render_dir = argumentos()
    bpy.ops.wm.open_mainfile(filepath=entrada)
    # Aplica modificadores ANTES de remover objetos auxiliares (ex.: Mirror/Array podem referenciar Empty).
    aplicar_modificadores()
    remover_objetos_descartaveis()
    corrigir_materiais()
    preparar_agitador()
    preparar_catraca()
    preparar_demais_nos()
    sanear_malhas_zfighting()
    adicionar_leds_neon_acrilico()
    adicionar_mini_camera_mesa()
    adicionar_tv_frontal_mesa()
    detalhar_motor()
    adicionar_pistao_catraca()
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

    if render_dir:
        renderizar_conferencia(render_dir)


if __name__ == "__main__":
    main()
