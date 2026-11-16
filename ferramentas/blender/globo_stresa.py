"""Gera o modelo 3D do globo de sorteio (TASK-RF-029) a partir de assets/sorteio/globo_stresa.json.

Uso, sem janela (Blender 5.2):
    blender --background --factory-startup --python ferramentas/blender/globo_stresa.py -- \
        [--saida assets/sorteio/globo_stresa.glb] [--render caminho.png]

O JSON é a fonte única: a física (src/physics/globe.rs) lê os mesmos números. Referencial do JSON:
y para cima, eixo de giro ao longo de +z (a frente). O exportador glTF converte o z-para-cima do
Blender para y-para-cima; por isso cada ponto (x, y, z) do JSON vira (x, -z, y) no Blender.

Nós exportados (o modo --sorteio gira os dois primeiros em torno do eixo do globo, pelo centro):
- "calota": calota de trás e as 4 pás curvas (giram juntas);
- "agitador": cubo, eixo e 3 hastes (giram no sentido oposto);
- "camara_frente": faixa fixa da frente e a janela;
- "aro", "base", "colunas", "acionamento", "tubos": estrutura fixa.
"""

import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Vector

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


def argumentos():
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    saida = os.path.join(RAIZ, "assets", "sorteio", "globo_stresa.glb")
    render = None
    i = 0
    while i < len(args):
        if args[i] == "--saida":
            saida = os.path.abspath(args[i + 1])
            i += 2
        elif args[i] == "--render":
            render = os.path.abspath(args[i + 1])
            i += 2
        else:
            raise SystemExit(f"argumento desconhecido: {args[i]}")
    return saida, render


def B(x, y, z):
    """Ponto do referencial do JSON para o Blender."""
    return Vector((x, -z, y))


def material(nome, cor, alfa=1.0, metalico=0.0, rugosidade=0.5):
    m = bpy.data.materials.new(nome)
    m.use_nodes = True
    p = m.node_tree.nodes.get("Principled BSDF")
    p.inputs["Base Color"].default_value = (*cor, 1.0)
    p.inputs["Metallic"].default_value = metalico
    p.inputs["Roughness"].default_value = rugosidade
    p.inputs["Alpha"].default_value = alfa
    if alfa < 1.0:
        if hasattr(m, "surface_render_method"):
            m.surface_render_method = "BLENDED"
        if hasattr(m, "blend_method"):
            m.blend_method = "BLEND"
        m.use_backface_culling = False
    return m


def objeto(nome, bm, mat, origem):
    """Cria o objeto a partir do bmesh (em coordenadas do Blender) com a origem em `origem`."""
    malha = bpy.data.meshes.new(nome)
    bm.to_mesh(malha)
    bm.free()
    malha.transform(Matrix.Translation(-origem))
    obj = bpy.data.objects.new(nome, malha)
    obj.location = origem
    obj.data.materials.append(mat)
    for poligono in malha.polygons:
        poligono.use_smooth = True
    bpy.context.collection.objects.link(obj)
    return obj


def juntar(nome, partes, origem):
    """Junta objetos num só nó, com a origem dada."""
    bpy.ops.object.select_all(action="DESELECT")
    for p in partes:
        p.select_set(True)
    bpy.context.view_layer.objects.active = partes[0]
    bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = nome
    obj.data.name = nome
    deslocamento = obj.location - origem
    obj.data.transform(Matrix.Translation(deslocamento))
    obj.location = origem
    return obj


def esfera(raio, segmentos=96, aneis=48):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=segmentos, v_segments=aneis, radius=raio)
    return bm


def cortar(bm, ponto, normal, manter_lado_positivo):
    """Corta o bmesh por um plano; mantém o lado para onde a normal aponta (ou o oposto)."""
    geom = bm.verts[:] + bm.edges[:] + bm.faces[:]
    bmesh.ops.bisect_plane(
        bm,
        geom=geom,
        plane_co=ponto,
        plane_no=normal,
        clear_inner=manter_lado_positivo,
        clear_outer=not manter_lado_positivo,
    )


def casca(bm, espessura):
    """Dá espessura à superfície, para fora."""
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    faces = bm.faces[:]
    ret = bmesh.ops.solidify(bm, geom=faces, thickness=espessura)
    return bm, ret


def cilindro(raio, p0, p1, segmentos=32):
    """Cilindro do ponto p0 ao p1 (coordenadas do Blender)."""
    eixo = p1 - p0
    comprimento = eixo.length
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm, cap_ends=True, cap_tris=False, segments=segmentos, radius1=raio, radius2=raio, depth=comprimento
    )
    rot = Vector((0, 0, 1)).rotation_difference(eixo.normalized()).to_matrix().to_4x4()
    bm.transform(Matrix.Translation((p0 + p1) * 0.5) @ rot)
    return bm


def caixa(centro, tamanho):
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bm.transform(Matrix.Translation(centro) @ Matrix.Diagonal((*tamanho, 1.0)))
    return bm


def pa_curva(cfg, raio_camara, fi, espessura):
    """Pá da calota: placa no plano meridiano de ângulo fi, do raio interno até perto da parede,
    curvada em torno do eixo (curvatura_graus ao longo do raio)."""
    pas = cfg["calota"]["pas"]
    r_in = pas["raio_interno_m"]
    z0, z1 = pas["z_tras_m"], pas["z_frente_m"]
    curva = math.radians(pas["curvatura_graus"])
    nu, nv = 16, 10
    bm = bmesh.new()
    grade = []
    for j in range(nv + 1):
        z = z0 + (z1 - z0) * j / nv
        r_parede = math.sqrt(max(raio_camara**2 - z**2, 0.0)) - 0.004
        linha = []
        for i in range(nu + 1):
            u = i / nu
            r = r_in + (r_parede - r_in) * u
            ang = fi + curva * u
            linha.append(bm.verts.new(B(r * math.cos(ang), r * math.sin(ang), z)))
        grade.append(linha)
    for j in range(nv):
        for i in range(nu):
            bm.faces.new((grade[j][i], grade[j][i + 1], grade[j + 1][i + 1], grade[j + 1][i]))
    bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=espessura)
    return bm


def montar(cfg):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    cx, cy, cz = cfg["centro_m"]
    centro = B(cx, cy, cz)
    cam = cfg["camara"]
    r = cam["raio_interno_m"]
    esp = cam["espessura_parede_m"]
    janela = cam["janela_z_m"]
    emenda = cam["emenda_z_m"]
    eixo_b = B(0, 0, 1)  # direção da frente no Blender

    acrilico = material("acrilico", (0.92, 0.96, 1.0), alfa=0.16, rugosidade=0.04)
    aluminio = material("aluminio", (0.78, 0.79, 0.80), metalico=1.0, rugosidade=0.32)
    branco = material("estrutura", (0.92, 0.92, 0.92), rugosidade=0.45)
    tubo = material("tubo", (0.95, 0.97, 1.0), alfa=0.22, rugosidade=0.05)

    # Calota de trás (gira): atrás da emenda.
    bm = esfera(r)
    bm.transform(Matrix.Translation(centro))
    cortar(bm, centro + eixo_b * emenda, eixo_b, manter_lado_positivo=False)
    casca(bm, esp)
    calota = objeto("calota_casca", bm, acrilico, centro)
    pas = cfg["calota"]["pas"]
    partes_calota = [calota]
    for k in range(pas["quantidade"]):
        fi = 2 * math.pi * k / pas["quantidade"]
        bm = pa_curva(cfg, r, fi, pas["espessura_m"])
        bm.transform(Matrix.Translation(centro))
        partes_calota.append(objeto(f"pa_{k}", bm, acrilico, centro))
    juntar("calota", partes_calota, centro)

    # Faixa fixa da frente e a janela.
    bm = esfera(r)
    bm.transform(Matrix.Translation(centro))
    cortar(bm, centro + eixo_b * emenda, eixo_b, manter_lado_positivo=True)
    cortar(bm, centro + eixo_b * janela, eixo_b, manter_lado_positivo=False)
    casca(bm, esp)
    faixa = objeto("faixa", bm, acrilico, centro)
    raio_janela = math.sqrt(r * r - janela * janela)
    bm = bmesh.new()
    bmesh.ops.create_circle(bm, cap_ends=True, segments=96, radius=raio_janela)
    bm.transform(Matrix.Translation(B(cx, cy, cz + janela)) @ Matrix.Rotation(math.radians(90), 4, "X"))
    bmesh.ops.solidify(bm, geom=bm.faces[:], thickness=esp)
    janela_obj = objeto("janela", bm, acrilico, centro)
    juntar("camara_frente", [faixa, janela_obj], centro)

    # Aro de alumínio na frente.
    aro = cfg["aro"]
    bpy.ops.mesh.primitive_torus_add(
        major_radius=0.5 * (aro["raio_interno_m"] + aro["raio_externo_m"]),
        minor_radius=0.5 * (aro["raio_externo_m"] - aro["raio_interno_m"]),
        major_segments=96,
        minor_segments=16,
        location=B(cx, cy, cz + janela),
        rotation=(math.radians(90), 0, 0),
    )
    obj = bpy.context.active_object
    obj.name = "aro"
    obj.scale = (1.0, 1.0, aro["profundidade_m"] / (aro["raio_externo_m"] - aro["raio_interno_m"]))
    obj.data.materials.append(aluminio)

    # Agitador (gira ao contrário): cubo, eixo e 3 hastes.
    ag = cfg["agitador"]
    cubo = ag["cubo"]
    partes = []
    bm = cilindro(cubo["raio_m"], B(cx, cy, cz + cubo["z_m"] - 0.5 * cubo["espessura_m"]), B(cx, cy, cz + cubo["z_m"] + 0.5 * cubo["espessura_m"]), 64)
    partes.append(objeto("cubo", bm, aluminio, centro))
    bm = cilindro(ag["eixo"]["raio_m"], B(cx, cy, cz - r - 0.10), B(cx, cy, cz + cubo["z_m"]))
    partes.append(objeto("eixo", bm, aluminio, centro))
    h = ag["hastes"]
    for k in range(h["quantidade"]):
        fi = 2 * math.pi * k / h["quantidade"]
        base = B(cx + h["base_raio_m"] * math.cos(fi), cy + h["base_raio_m"] * math.sin(fi), cz + h["base_z_m"])
        ponta = B(cx + h["ponta_raio_m"] * math.cos(fi), cy + h["ponta_raio_m"] * math.sin(fi), cz + h["ponta_z_m"])
        partes.append(objeto(f"haste_{k}", cilindro(h["raio_m"], base, ponta, 12), aluminio, centro))
    juntar("agitador", partes, centro)

    # Estrutura fixa: base, colunas, acionamento atrás e tubos no alto.
    vis = cfg["visual"]
    base = vis["base"]
    topo_base = cy - r - 0.125
    bm = caixa(B(cx, topo_base - 0.5 * base["altura_m"], cz), (base["largura_m"], base["profundidade_m"], base["altura_m"]))
    objeto("base", bm, branco, B(cx, topo_base - 0.5 * base["altura_m"], cz))
    col = vis["colunas"]
    partes = []
    for lado in (-1, 1):
        x = cx + lado * col["afastamento_x_m"]
        bm = cilindro(col["raio_m"], B(x, topo_base, cz), B(x, cy - math.sqrt(max(r * r - col["afastamento_x_m"] ** 2, 0.0)) + 0.01, cz))
        partes.append(objeto(f"coluna_{lado}", bm, branco, centro))
    juntar("colunas", partes, centro)
    ac = vis["acionamento"]
    bm = caixa(B(cx, cy, cz - r - 0.10 - 0.5 * ac["profundidade_m"]), (ac["largura_m"], ac["profundidade_m"], ac["altura_m"]))
    objeto("acionamento", bm, branco, B(cx, cy, cz - r - 0.10 - 0.5 * ac["profundidade_m"]))
    tb = vis["tubos"]
    partes = []
    n = tb["quantidade"]
    passo = 2.2 * tb["raio_m"]
    y0 = cy + r + tb["folga_acima_m"]
    for k in range(n):
        x = cx + (k - 0.5 * (n - 1)) * passo
        partes.append(objeto(f"tubo_{k}", cilindro(tb["raio_m"], B(x, y0, cz), B(x, y0 + tb["altura_m"], cz), 24), tubo, centro))
    juntar("tubos", partes, centro)
    # Régua que segura os tubos e o gargalo que leva as bolas ao alto da esfera.
    largura = n * passo + 0.04
    bm = caixa(B(cx, y0 - 0.015, cz), (largura, 0.09, 0.03))
    objeto("regua_dos_tubos", bm, branco, B(cx, y0 - 0.015, cz))
    bm = cilindro(0.045, B(cx, cy + r - 0.01, cz), B(cx, y0 - 0.03, cz), 32)
    objeto("gargalo", bm, tubo, B(cx, cy + r, cz))


def exportar(saida):
    os.makedirs(os.path.dirname(saida), exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=saida, export_format="GLB", export_yup=True, export_apply=True)
    print(f"[GLOBO] modelo exportado em {saida}")


def renderizar(caminho, cfg):
    cx, cy, cz = cfg["centro_m"]
    cena = bpy.context.scene
    cena.render.engine = "BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in {e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items} else "BLENDER_EEVEE"
    cena.render.resolution_x, cena.render.resolution_y = 900, 1100
    mundo = bpy.data.worlds.new("mundo")
    mundo.use_nodes = True
    mundo.node_tree.nodes["Background"].inputs["Color"].default_value = (0.55, 0.62, 0.72, 1.0)
    cena.world = mundo
    alvo = B(cx, cy - 0.05, cz)
    cam_dados = bpy.data.cameras.new("camera")
    cam = bpy.data.objects.new("camera", cam_dados)
    cam.location = B(cx - 1.4, cy + 0.35, cz + 1.9)
    direcao = alvo - cam.location
    cam.rotation_euler = direcao.to_track_quat("-Z", "Y").to_euler()
    bpy.context.collection.objects.link(cam)
    cena.camera = cam
    sol = bpy.data.objects.new("sol", bpy.data.lights.new("sol", "SUN"))
    sol.data.energy = 3.5
    sol.rotation_euler = (math.radians(50), math.radians(10), math.radians(-30))
    bpy.context.collection.objects.link(sol)
    cena.render.filepath = caminho
    bpy.ops.render.render(write_still=True)
    print(f"[GLOBO] render salvo em {caminho}")


def main():
    saida, render = argumentos()
    with open(os.path.join(RAIZ, "assets", "sorteio", "globo_stresa.json"), encoding="utf-8") as f:
        cfg = json.load(f)
    montar(cfg)
    exportar(saida)
    if render:
        renderizar(render, cfg)


main()
