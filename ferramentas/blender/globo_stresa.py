"""Gera o modelo 3D do globo de sorteio (TASK-RF-029 e TASK-RF-031) a partir de
assets/sorteio/globo_stresa.json.

Uso, sem janela (Blender 5.2):
    blender --background --factory-startup --python ferramentas/blender/globo_stresa.py -- \
        [--saida assets/sorteio/globo_stresa.glb] [--render caminho.png]

O JSON é a fonte única: a física (src/physics/globe.rs) lê os mesmos números, e as pás, as asas,
as rampas e a gaveta daqui usam as mesmas contas de lá. Referencial do JSON: origem no centro da
meia esfera de trás, y para cima, eixo de giro ao longo de +z (a frente). O exportador glTF
converte o z-para-cima do Blender para y-para-cima; por isso cada ponto (x, y, z) do JSON vira
(x, -z, y) no Blender.

Nós que o modo --sorteio move (os outros são fixos):
- "roda_de_pas": disco do fundo e as 4 pás; gira em torno do eixo do globo;
- "agitador": cubo, 3 hastes e a asa de cada uma; gira no sentido oposto;
- "gaveta": gaveta da captura, com o bolso; desliza em z;
- "travas": régua das travas dos tubos; recua quando abre;
- "comporta": comporta do pé do canal; recua quando abre.
"""

import json
import math
import os
import sys

import bmesh
import bpy
from mathutils import Matrix, Quaternion, Vector

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
X, Y, Z = Vector((1, 0, 0)), Vector((0, 1, 0)), Vector((0, 0, 1))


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


def Bv(v):
    return B(v.x, v.y, v.z)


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


def objeto(nome, bm, mat, origem, liso=True):
    """Cria o objeto a partir do bmesh (em coordenadas do Blender) com a origem em `origem`."""
    malha = bpy.data.meshes.new(nome)
    bm.to_mesh(malha)
    bm.free()
    malha.transform(Matrix.Translation(-origem))
    obj = bpy.data.objects.new(nome, malha)
    obj.location = origem
    obj.data.materials.append(mat)
    for poligono in malha.polygons:
        # Tampas n-gon permanecem planas: suavizá-las produz falsos domos nos motores/cubos.
        poligono.use_smooth = liso and len(poligono.vertices) <= 4
    if liso:
        malha.set_sharp_from_angle(angle=math.radians(35))
    bpy.context.collection.objects.link(obj)
    return obj


def juntar(nome, partes, origem):
    """Junta objetos num só nó, com a origem dada (cada parte mantém o material dela)."""
    bpy.ops.object.select_all(action="DESELECT")
    for p in partes:
        p.select_set(True)
    bpy.context.view_layer.objects.active = partes[0]
    if len(partes) > 1:
        bpy.ops.object.join()
    obj = bpy.context.view_layer.objects.active
    obj.name = nome
    obj.data.name = nome
    deslocamento = obj.location - origem
    obj.data.transform(Matrix.Translation(deslocamento))
    obj.location = origem
    return obj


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


def cilindro(raio, p0, p1, segmentos=32, tampas=True):
    """Cilindro do ponto p0 ao p1 (coordenadas do Blender)."""
    eixo = p1 - p0
    bm = bmesh.new()
    bmesh.ops.create_cone(
        bm, cap_ends=tampas, cap_tris=False, segments=segmentos, radius1=raio, radius2=raio, depth=eixo.length
    )
    rot = Vector((0, 0, 1)).rotation_difference(eixo.normalized()).to_matrix().to_4x4()
    bm.transform(Matrix.Translation((p0 + p1) * 0.5) @ rot)
    return bm


def caixa(centro, tamanho):
    """Caixa alinhada aos eixos do Blender."""
    bm = bmesh.new()
    bmesh.ops.create_cube(bm, size=1.0)
    bm.transform(Matrix.Translation(centro) @ Matrix.Diagonal((*tamanho, 1.0)))
    return bm


def caixa_json(p_min, p_max):
    """Caixa alinhada aos eixos do JSON, pelos cantos opostos (x, y, z)."""
    c = B(0.5 * (p_min[0] + p_max[0]), 0.5 * (p_min[1] + p_max[1]), 0.5 * (p_min[2] + p_max[2]))
    return caixa(c, (abs(p_max[0] - p_min[0]), abs(p_max[2] - p_min[2]), abs(p_max[1] - p_min[1])))


def caixa_orientada(centro, rot, meias):
    """Caixa com centro, orientação (quatérnio) e semieixos dados no referencial do JSON."""
    bm = bmesh.new()
    verts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                p = centro + rot @ Vector((sx * meias[0], sy * meias[1], sz * meias[2]))
                verts.append(bm.verts.new(Bv(p)))
    for a, b, c, d in ((0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)):
        bm.faces.new((verts[a], verts[b], verts[c], verts[d]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return bm


def sapata_em_rampa(centro_base, rot):
    """Suporte menor e mais baixo que prende a haste na pá, em formato de cunha/rampa nos 4 lados
    (com descida longa e suave na parte que toca as bolas primeiro, +Z e -Y locais) para que as
    bolas apenas deslizem por cima sem ficar presas.
    """
    bm = bmesh.new()
    # Base rente à face interna da pá (dx = +0.0004) e topo baixo (dx = -0.0038, apenas 3,8 mm de altura).
    # Em +Z (sentido de avanço da pá, onde toca as bolas primeiro) e em -Y/+Y (bordas laterais),
    # a superfície desce em rampa contínua até a superfície da pá.
    base_pts = [
        Vector((0.0004, -0.0145, -0.0085)),
        Vector((0.0004, 0.0145, -0.0085)),
        Vector((0.0004, 0.0145, 0.0195)),
        Vector((0.0004, -0.0145, 0.0195)),
    ]
    meio_pts = [
        Vector((-0.0020, -0.0110, -0.0060)),
        Vector((-0.0020, 0.0110, -0.0060)),
        Vector((-0.0020, 0.0110, 0.0110)),
        Vector((-0.0020, -0.0110, 0.0110)),
    ]
    topo_pts = [
        Vector((-0.0038, -0.0075, -0.0038)),
        Vector((-0.0038, 0.0075, -0.0038)),
        Vector((-0.0038, 0.0075, 0.0035)),
        Vector((-0.0038, -0.0075, 0.0035)),
    ]
    v_base = [bm.verts.new(Bv(centro_base + rot @ p)) for p in base_pts]
    v_meio = [bm.verts.new(Bv(centro_base + rot @ p)) for p in meio_pts]
    v_topo = [bm.verts.new(Bv(centro_base + rot @ p)) for p in topo_pts]
    for i in range(4):
        j = (i + 1) % 4
        bm.faces.new((v_base[i], v_base[j], v_meio[j], v_meio[i]))
        bm.faces.new((v_meio[i], v_meio[j], v_topo[j], v_topo[i]))
    bm.faces.new(tuple(reversed(v_base)))
    bm.faces.new(tuple(v_topo))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return bm


def anel(raio_interno, raio_externo, z0, z1, centro, segmentos=96):
    """Anel de seção retangular em torno do eixo z do JSON, entre z0 e z1 (a partir do centro)."""
    bm = bmesh.new()
    cantos = ((raio_interno, z0), (raio_externo, z0), (raio_externo, z1), (raio_interno, z1))
    aneis = []
    for k in range(segmentos):
        a = 2 * math.pi * k / segmentos
        aneis.append([bm.verts.new(Bv(centro + Vector((r * math.cos(a), r * math.sin(a), z)))) for r, z in cantos])
    for k in range(segmentos):
        p, q = aneis[k], aneis[(k + 1) % segmentos]
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new((p[i], q[i], q[j], p[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return bm


def bucha_contornada_no_globo(x_centro, z_centro, r_int, r_ext, h_abaixo, h_acima, fn_y_casca, c, segmentos=32):
    bm = bmesh.new()
    aneis = []
    for k in range(segmentos):
        a = 2 * math.pi * k / segmentos
        ca, sa = math.cos(a), math.sin(a)
        xi, zi = x_centro + r_int * ca, z_centro + r_int * sa
        xe, ze = x_centro + r_ext * ca, z_centro + r_ext * sa
        yi = fn_y_casca(xi, zi)
        ye = fn_y_casca(xe, ze)
        verts = [
            bm.verts.new(B(xi, yi - h_abaixo, zi)),
            bm.verts.new(B(xe, ye - h_abaixo, ze)),
            bm.verts.new(B(xe, ye + h_acima, ze)),
            bm.verts.new(B(xi, yi + h_acima, zi)),
        ]
        aneis.append(verts)
    for k in range(segmentos):
        p, q = aneis[k], aneis[(k + 1) % segmentos]
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new((p[i], q[i], q[j], p[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return bm


def tubo_contornado_no_globo(x_centro, z_centro, r_int, r_ext, y_topo, fn_y_casca, segmentos=28):
    """Tubo vertical com espessura real cuja base acompanha ponto a ponto a curvatura 3D da taça."""
    bm = bmesh.new()
    aneis = []
    for k in range(segmentos):
        a = 2 * math.pi * k / segmentos
        ca, sa = math.cos(a), math.sin(a)
        xi, zi = x_centro + r_int * ca, z_centro + r_int * sa
        xe, ze = x_centro + r_ext * ca, z_centro + r_ext * sa
        yi = fn_y_casca(xi, zi) - 0.001
        ye = fn_y_casca(xe, ze) - 0.001
        verts = [
            bm.verts.new(B(xi, yi, zi)),
            bm.verts.new(B(xe, ye, ze)),
            bm.verts.new(B(xe, y_topo, ze)),
            bm.verts.new(B(xi, y_topo, zi)),
        ]
        aneis.append(verts)
    for k in range(segmentos):
        p, q = aneis[k], aneis[(k + 1) % segmentos]
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new((p[i], q[i], q[j], p[j]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return bm


def rampa(r, espessura, vao, origem):
    """A mesma rampa de GlobeConfig::rampa: caixa fina com a face de cima pelos dois pontos."""
    (x0, y0), (x1, y1) = sorted(((r["x_inicio_m"], r["y_inicio_m"]), (r["x_fim_m"], r["y_fim_m"])))
    angulo = math.atan2(y1 - y0, x1 - x0)
    comprimento = math.hypot(x1 - x0, y1 - y0)
    normal = Vector((-math.sin(angulo), math.cos(angulo), 0.0))
    centro = origem + Vector((0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0)) - normal * (0.5 * espessura)
    return caixa_orientada(centro, Quaternion(Z, angulo), (0.5 * comprimento, 0.5 * espessura, 0.5 * vao))


def superficie_da_pa(trechos, fi, sentido, beta, espessura, centro, raio_cone_em=None):
    """Costura as seções da pá numa superfície única e suave; subdividida para eliminar quinas
    entre os trechos de 8 graus da física. Na região traseira, estende a borda interna até o
    tronco de cone do rotor para conexão mecânica real.
    """
    pontos_medios = []
    for i, (a, b, altura) in enumerate(trechos):
        if i == 0:
            pontos_medios.append((a[0], a[1], altura))
        pontos_medios.append((0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1]), altura))
        if i == len(trechos) - 1:
            pontos_medios.append((b[0], b[1], altura))

    # Interpolação suave (Chaikin / subdivisão) ao longo da borda da pá
    curva = pontos_medios
    for _ in range(2):
        nova = [curva[0]]
        for p0, p1 in zip(curva, curva[1:]):
            nova.append((0.75 * p0[0] + 0.25 * p1[0], 0.75 * p0[1] + 0.25 * p1[1], 0.75 * p0[2] + 0.25 * p1[2]))
            nova.append((0.25 * p0[0] + 0.75 * p1[0], 0.25 * p0[1] + 0.75 * p1[1], 0.25 * p0[2] + 0.75 * p1[2]))
        nova.append(curva[-1])
        curva = nova

    giro = Quaternion(Z, fi)
    linhas = []
    for i, (r_pt, z_pt, altura) in enumerate(curva):
        p_ant = curva[max(0, i - 1)]
        p_prox = curva[min(len(curva) - 1, i + 1)]
        u = Vector((p_prox[0] - p_ant[0], 0.0, p_prox[1] - p_ant[1])).normalized()
        local = Quaternion(u, -sentido * beta) @ Quaternion(Y, math.atan2(u.x, u.z))
        normal = local @ Y * (espessura / 2.0)
        dentro = local @ X * altura
        fora = Vector((r_pt, 0.0, z_pt))
        p_int = fora + dentro
        # Na raiz traseira (z < -0.22 m), puxa suavemente a borda interna radialmente até abraçar o tronco de cone central
        if raio_cone_em is not None and z_pt < -0.22:
            t_cone = max(0.0, min(1.0, (-0.22 - z_pt) / 0.085))
            t_cone = t_cone * t_cone * (3.0 - 2.0 * t_cone)
            r_alvo_cone = raio_cone_em(z_pt)
            p_cone = Vector((r_alvo_cone, p_int.y * (1.0 - 0.65 * t_cone), max(z_pt, -0.308)))
            p_int = p_int.lerp(p_cone, t_cone)
        linhas.append([fora - normal, p_int - normal, p_int + normal, fora + normal])

    bm = bmesh.new()
    vertices = [[bm.verts.new(Bv(centro + giro @ p)) for p in linha] for linha in linhas]
    for a, b in zip(vertices, vertices[1:]):
        for i in range(4):
            j = (i + 1) % 4
            bm.faces.new((a[i], b[i], b[j], a[j]))
    bm.faces.new(tuple(reversed(vertices[0])))
    bm.faces.new(tuple(vertices[-1]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    return bm


def montar(cfg):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    c = Vector(cfg["centro_m"])
    centro = Bv(c)
    cam = cfg["camara"]
    r = cam["raio_interno_m"]
    esp = cam["espessura_parede_m"]
    faixa = cam["comprimento_faixa_m"]
    res, cap, base = cfg["reservatorio"], cfg["captura"], cfg["base"]
    perfil = cam["perfil_frontal"]["pontos"]
    (z0, r0), (zp, rp), (zb, rb) = perfil[0], perfil[1], perfil[2]
    def raio_em(z):
        if z < 0.0:
            return math.sqrt(max(0.0, r * r - z * z))
        if z <= zp:
            dz = max(1e-9, zp - z0)
            u = max(0.0, min(1.0, (z - z0) / dz))
            return rp - (rp - r0) * (1.0 - u) ** 2
        dz = max(1e-9, zb - zp)
        v = max(0.0, min(1.0, (z - zp) / dz))
        return rp - (rp - rb) * v ** 2
    def inclinacao_em(z):
        if z <= zp:
            dz = max(1e-9, zp - z0)
            u = max(0.0, min(1.0, (z - z0) / dz))
            return 2.0 * (rp - r0) * (1.0 - u) / dz
        dz = max(1e-9, zb - zp)
        v = max(0.0, min(1.0, (z - zp) / dz))
        return -2.0 * (rp - rb) * v / dz
    def raio_visual_taca(z):
        """Meridiana contínua C1 sem ponto de inflexão desde o polo traseiro até a boca."""
        if z <= zp:
            az = max(1e-9, zp + r0)
            u = max(0.0, min(1.0, (zp - z) / az))
            return rp * math.sqrt(max(0.0, 1.0 - u * u))
        return raio_em(z)
    y_fundo = c.y - raio_em(cap["furo"]["z_m"])
    y_gaveta = y_fundo - cap["furo"]["altura_m"]
    y_piso = y_gaveta - cap["gaveta"]["altura_m"]
    y_mesa = y_fundo - base["mesa_abaixo_do_fundo_m"]
    z_furo = c.z + cap["furo"]["z_m"]
    z_canal = z_furo + cap["gaveta"]["curso_m"]
    y_trava = c.y + res["trava_acima_do_centro_m"]
    y_topo = y_trava + res["altura_m"]
    z_tubos = c.z + res["z_m"]

    acrilico = material("acrilico", (0.94, 0.98, 1.0), alfa=0.055, rugosidade=0.04)
    acrilico_pa = material("acrilico_das_pas", (0.87, 0.96, 1.0), alfa=0.14, rugosidade=0.06)
    acrilico_peca = material("acrilico_das_pecas", (0.89, 0.97, 1.0), alfa=0.18, rugosidade=0.08)
    borda_acrilico = material("bordas_do_acrilico", (0.80, 0.94, 0.98), alfa=0.42, rugosidade=0.12)
    aluminio = material("aluminio", (0.70, 0.73, 0.76), metalico=0.75, rugosidade=0.27)
    branco = material("estrutura", (0.78, 0.80, 0.82), metalico=0.35, rugosidade=0.30)
    escuro = material("pedestal", (0.015, 0.10, 0.33), rugosidade=0.45)
    aco = material("aco", (0.46, 0.50, 0.54), metalico=0.85, rugosidade=0.22)

    # Câmara fixa: superfície de revolução única e contínua em formato de taça (sem vincos) e janela frontal.
    partes = []
    bm = bmesh.new()
    n_seg = 96
    n_tras = 40
    n_frente = 44
    zs_taca = []
    # Do encaixe do mancal traseiro (-r0 * cos(16°)) até o bojo central zp, parametrizado por ângulo para densidade uniforme no polo
    ang_min = math.radians(14.0)
    for i in range(n_tras):
        ang = ang_min + (0.5 * math.pi - ang_min) * (i / n_tras)
        z_val = zp - (zp + r0) * math.cos(ang)
        zs_taca.append(z_val)
    for i in range(n_frente + 1):
        z_val = zp + (faixa - zp) * (i / n_frente)
        zs_taca.append(z_val)
    aneis = []
    for z_val in zs_taca:
        r_anel = raio_visual_taca(z_val) + 0.5 * esp
        aneis.append([
            bm.verts.new(Bv(c + Vector((r_anel * math.cos(k * 2 * math.pi / n_seg), r_anel * math.sin(k * 2 * math.pi / n_seg), z_val))))
            for k in range(n_seg)
        ])
    for a, b in zip(aneis, aneis[1:]):
        for k in range(n_seg):
            j = (k + 1) % n_seg
            bm.faces.new((a[k], a[j], b[j], b[k]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    casca_obj = objeto("casca_taca", bm, acrilico, centro, liso=True)
    for pol in casca_obj.data.polygons:
        pol.use_smooth = True
    partes.append(casca_obj)
    bm = bmesh.new()
    bmesh.ops.create_circle(bm, cap_ends=True, segments=n_seg, radius=raio_em(faixa))
    bm.transform(Matrix.Translation(Bv(c + Z * faixa)) @ Matrix.Rotation(math.radians(90), 4, "X"))
    partes.append(objeto("janela", bm, acrilico, centro))
    juntar("camara", partes, centro)

    # Aro da frente, com as orelhas dos parafusos, e a flange da emenda central ajustada ao raio da taça.
    aro = cfg["aro"]
    partes = [objeto("aro_anel", anel(aro["raio_interno_m"], aro["raio_externo_m"], faixa - 0.004, faixa + aro["profundidade_m"], c), branco, centro, liso=False)]
    partes.append(objeto("borda_janela", anel(aro["raio_interno_m"] - 0.003, aro["raio_interno_m"], faixa + 0.001, faixa + 0.004, c), borda_acrilico, centro))
    for k in range(6):
        a = math.radians(90 + 60 * k)
        p = c + Vector(((aro["raio_externo_m"] - 0.003) * math.cos(a), (aro["raio_externo_m"] - 0.003) * math.sin(a), faixa))
        partes.append(objeto(f"orelha_{k}", cilindro(0.014, Bv(p - Z * 0.004), Bv(p + Z * aro["profundidade_m"]), 24), branco, centro))
        partes.append(objeto(f"arruela_{k}", cilindro(0.008, Bv(p + Z * aro["profundidade_m"]), Bv(p + Z * (aro["profundidade_m"] + 0.002)), 24), aluminio, centro))
        partes.append(objeto(f"parafuso_{k}", cilindro(0.005, Bv(p + Z * (aro["profundidade_m"] + 0.002)), Bv(p + Z * (aro["profundidade_m"] + 0.007)), 6), aco, centro, liso=False))
    juntar("aro", partes, centro)
    z_divisao = cam.get("z_divisao_m", -0.055)
    r_flange_int = raio_visual_taca(z_divisao) + 0.5 * esp - 0.001
    r_flange_ext = r_flange_int + 0.017
    # Divisão do globo (junção das duas partes): dois anéis metálicos colados um no outro em z_divisao,
    # atrás das saídas dos tubos superiores e com as 4 pás traseiras passando por cima e sobrando à frente.
    for idx_f, (zf0, zf1) in enumerate(((z_divisao - 0.0085, z_divisao - 0.0003), (z_divisao + 0.0003, z_divisao + 0.0085))):
        objeto(f"flange_{idx_f}", anel(r_flange_int, r_flange_ext, zf0, zf1, c), branco, centro, liso=False)
        objeto(f"borda_flange_{idx_f}", anel(r_flange_ext - 0.0018, r_flange_ext, zf0, zf1, c), aluminio, centro, liso=False)
    objeto("junta_divisao", anel(r_flange_int, r_flange_ext - 0.0012, z_divisao - 0.0003, z_divisao + 0.0003, c), aco, centro, liso=False)
    for k in range(12):
        a = 2 * math.pi * k / 12
        if abs(math.cos(a)) < 0.15:
            continue
        p = c + Vector(((r_flange_int + 0.0085) * math.cos(a), (r_flange_int + 0.0085) * math.sin(a), z_divisao))
        objeto(f"parafuso_flange_{k}", cilindro(0.0032, Bv(p - Z * 0.0105), Bv(p + Z * 0.0105), 8), aco, centro, liso=False)

    # Roda de pás: cubo traseiro tronco-cônico onde as 4 hélices convergem (z=-0.325 a -0.295), 4 luvas de encaixe na raiz e as 4 hélices contínuas.
    roda = cfg["roda_de_pas"]
    ag = cfg["agitador"]
    cubo, h, asa = ag["cubo"], ag["hastes"], ag["asa"]
    pas = roda["pas"]
    beta = math.pi / 2 - math.radians(pas["inclinacao_graus"])
    r_pa = r - pas["folga_parede_m"]
    z_disco = roda["cubo"]["z_m"]
    # Corpo do rotor traseiro acompanhando a calota onde as 4 hélices se encontram (de z=-0.326 com r=0.088 até z=-0.296 com r=0.106)
    bm_anel_roda = bmesh.new()
    bmesh.ops.create_cone(bm_anel_roda, cap_ends=True, cap_tris=False, segments=64, radius1=0.088, radius2=roda["cubo"]["raio_m"] + 0.006, depth=0.030)
    bm_anel_roda.transform(Matrix.Translation(Bv(c + Z * (z_disco - 0.011))) @ Matrix.Rotation(math.pi / 2, 4, "X"))
    partes = [
        objeto("disco_da_roda", bm_anel_roda, aluminio, centro),
        objeto("colar_da_roda", anel(0.082, roda["cubo"]["raio_m"] + 0.008, z_disco - 0.018, z_disco + 0.002, c, 64), branco, centro),
    ]
    for k in range(pas["quantidade"]):
        fi = 2 * math.pi * k / pas["quantidade"]
        trechos = []
        if pas["faixa"]["altura_m"] > 0.0 and pas["faixa"]["z_frente_m"] > 0.0:
            trechos.append(((r_pa, pas["faixa"]["z_frente_m"]), (r_pa, 0.0), pas["faixa"]["altura_m"]))
        for t in pas["trechos_da_calota"]:
            a, b = math.radians(t["de_graus"]), math.radians(t["ate_graus"])
            trechos.append(((r_pa * math.cos(a), -r_pa * math.sin(a)), (r_pa * math.cos(b), -r_pa * math.sin(b)), t["altura_m"]))
        # Prolonga a raiz da hélice até 76° (r=0.081 m, z=-0.325 m) para penetrar solidamente no colar do rotor traseiro
        a_raiz, b_raiz = math.radians(72.0), math.radians(76.5)
        trechos.append(((r_pa * math.cos(a_raiz), -r_pa * math.sin(a_raiz)), (r_pa * math.cos(b_raiz), -r_pa * math.sin(b_raiz)), 0.022))
        bm = superficie_da_pa(trechos, fi, roda["sentido"], beta, pas["espessura_m"], c)
        partes.append(objeto(f"pa_{k}", bm, acrilico_pa, centro))
        # Luva/sapata de encaixe da raiz (65° a 76.5°) envolvendo a hélice exatamente na entrada do cubo do rotor traseiro
        trechos_lingueta = []
        for g0, g1, alt_l in ((65.0, 71.0, 0.026), (71.0, 76.5, 0.024)):
            a_l, b_l = math.radians(g0), math.radians(g1)
            trechos_lingueta.append(((r_pa * math.cos(a_l) - 0.002, -r_pa * math.sin(a_l)), (r_pa * math.cos(b_l) - 0.002, -r_pa * math.sin(b_l)), alt_l))
        bm_ling = superficie_da_pa(trechos_lingueta, fi, roda["sentido"], beta, pas["espessura_m"] + 0.006, c)
        partes.append(objeto(f"lingueta_pa_{k}", bm_ling, branco, centro, liso=False))
    juntar("roda_de_pas", partes, centro)

    # Agitador: cubo cônico com buchas de saída das 3 hastes, hastes e pás inteiriças com braçadeira real na ponta.
    bm = bmesh.new()
    profundidade = cubo["z_frente_m"] - cubo["z_tras_m"]
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=64,
                          radius1=roda["cubo"]["raio_m"] - 0.004, radius2=cubo["raio_m"], depth=profundidade)
    bm.transform(Matrix.Translation(Bv(c + Z * (0.5 * (cubo["z_tras_m"] + cubo["z_frente_m"])))) @ Matrix.Rotation(math.pi / 2, 4, "X"))
    partes = [
        objeto("cubo", bm, branco, centro),
        objeto("tampa_cubo", cilindro(cubo["raio_m"] - 0.002, Bv(c + Z * (cubo["z_frente_m"] - 0.003)), Bv(c + Z * (cubo["z_frente_m"] + 0.004)), 48), aluminio, centro),
    ]
    for k in range(h["quantidade"]):
        ang_p = 2 * math.pi * k / h["quantidade"] + math.pi / 3
        p_par = c + Vector((0.014 * math.cos(ang_p), 0.014 * math.sin(ang_p), cubo["z_frente_m"] + 0.004))
        partes.append(objeto(f"parafuso_cubo_{k}", cilindro(0.003, Bv(p_par - Z * 0.002), Bv(p_par + Z * 0.003), 6), aco, centro, liso=False))

    z_meio = h["ponta_z_m"] + 0.5 * asa["comprimento_m"]
    meia_asa = 0.5 * asa["espessura_m"]
    folga_asa = raio_em(h["ponta_z_m"]) - asa["raio_m"]

    def construir_pa_inteirica(giro, ponta, giro_pa):
        """Gera a pá dianteira e suas duas abas dobradas como uma malha única subdividida que
        acompanha continuamente a curvatura interna da taça, sem frestas entre placa e abas.
        """
        abertura = math.radians(asa["abas_abertura_graus"])
        alt_aba = asa["abas_altura_m"]
        meia_larg = 0.5 * asa["largura_m"]
        meio_comp = 0.5 * asa["comprimento_m"]
        # Perfis transversais no referencial local da pá: (dx_radial, dy_largura)
        # Aba esquerda (-meia_larg), placa central (-meia_larg a +meia_larg), aba direita (+meia_larg)
        n_y = 8
        n_z = 12
        perfil_secao = [
            (-alt_aba * math.cos(abertura), -meia_larg - alt_aba * math.sin(abertura)),
            (-0.5 * alt_aba * math.cos(abertura), -meia_larg - 0.5 * alt_aba * math.sin(abertura)),
        ]
        for iy in range(n_y + 1):
            ty = -1.0 + 2.0 * iy / n_y
            perfil_secao.append((0.0, ty * meia_larg))
        perfil_secao.extend([
            (-0.5 * alt_aba * math.cos(abertura), meia_larg + 0.5 * alt_aba * math.sin(abertura)),
            (-alt_aba * math.cos(abertura), meia_larg + alt_aba * math.sin(abertura)),
        ])

        def mapear(dx, dy, dz):
            p_local = ponta + giro_pa @ Vector((asa["raio_m"] + dx - ponta.x, dy, z_meio + dz - ponta.z))
            r_base = math.hypot(p_local.x, p_local.y)
            r_alvo = raio_em(p_local.z) - folga_asa + dx
            escala = r_alvo / max(1e-6, r_base)
            return Bv(c + giro @ Vector((p_local.x * escala, p_local.y * escala, p_local.z)))

        bm_pa = bmesh.new()
        grade_ext = []
        grade_int = []
        for iz in range(n_z + 1):
            tz = -1.0 + 2.0 * iz / n_z
            dz = tz * meio_comp
            linha_ext = []
            linha_int = []
            for dx, dy in perfil_secao:
                linha_ext.append(bm_pa.verts.new(mapear(dx + meia_asa, dy, dz)))
                linha_int.append(bm_pa.verts.new(mapear(dx - meia_asa, dy, dz)))
            grade_ext.append(linha_ext)
            grade_int.append(linha_int)

        m_sec = len(perfil_secao) - 1
        for iz in range(n_z):
            for iy in range(m_sec):
                bm_pa.faces.new((grade_ext[iz][iy], grade_ext[iz + 1][iy], grade_ext[iz + 1][iy + 1], grade_ext[iz][iy + 1]))
                bm_pa.faces.new((grade_int[iz][iy], grade_int[iz][iy + 1], grade_int[iz + 1][iy + 1], grade_int[iz + 1][iy]))
        # Fechamento das bordas perimetrais da pá
        for iz in range(n_z):
            bm_pa.faces.new((grade_int[iz][0], grade_int[iz + 1][0], grade_ext[iz + 1][0], grade_ext[iz][0]))
            bm_pa.faces.new((grade_ext[iz][m_sec], grade_ext[iz + 1][m_sec], grade_int[iz + 1][m_sec], grade_int[iz][m_sec]))
        for iy in range(m_sec):
            bm_pa.faces.new((grade_ext[0][iy], grade_ext[0][iy + 1], grade_int[0][iy + 1], grade_int[0][iy]))
            bm_pa.faces.new((grade_int[n_z][iy], grade_int[n_z][iy + 1], grade_ext[n_z][iy + 1], grade_ext[n_z][iy]))
        bmesh.ops.recalc_face_normals(bm_pa, faces=bm_pa.faces[:])
        return bm_pa

    for k in range(h["quantidade"]):
        giro = Quaternion(Z, 2 * math.pi * k / h["quantidade"])
        ponta = Vector((h["ponta_raio_m"], 0.0, h["ponta_z_m"]))
        meia_corda = math.asin(0.5 * asa["comprimento_m"] / asa["raio_m"])
        giro_pa = Quaternion(Z, ag["sentido"] * meia_corda) @ Quaternion(X, -ag["sentido"] * math.pi / 2)
        b0 = c + giro @ Vector((h["base_raio_m"], 0.0, h["base_z_m"]))
        # A ponta da haste entra na sapata em rampa na face interna da pá
        p_fixacao_local = Vector((raio_em(h["ponta_z_m"]) - folga_asa - meia_asa - 0.002, 0.0, h["ponta_z_m"]))
        p0 = c + giro @ p_fixacao_local
        dir_haste = (p0 - b0).normalized()
        partes.append(objeto(f"haste_{k}", cilindro(h["raio_m"], Bv(b0 - dir_haste * 0.015), Bv(p0 + dir_haste * 0.002), 16), aluminio, centro))
        # Bucha/mancal de saída da haste no cubo central
        partes.append(objeto(f"bucha_cubo_{k}", cilindro(h["raio_m"] + 0.0045, Bv(b0 - dir_haste * 0.010), Bv(b0 + dir_haste * 0.016), 20), branco, centro))
        # Pá inteiriça curvada (placa + abas costuradas)
        bm_pa = construir_pa_inteirica(giro, ponta, giro_pa)
        partes.append(objeto(f"asa_{k}", bm_pa, acrilico_pa, centro, liso=True))
        # Suporte/sapata menor, mais baixo e com descida em rampa na face que toca as bolas primeiro
        partes.append(objeto(f"luva_haste_{k}", cilindro(h["raio_m"] + 0.0016, Bv(p0 - dir_haste * 0.011), Bv(p0 + dir_haste * 0.002), 20), branco, centro))
        inc_ponta = inclinacao_em(h["ponta_z_m"])
        orientacao_sapata = giro @ Quaternion(Z, ag["sentido"] * meia_corda) @ Quaternion(Y, math.atan(inc_ponta)) @ Quaternion(X, -ag["sentido"] * math.pi / 2)
        p_sap_local = ponta + giro_pa @ Vector((-meia_asa, 0.0, 0.007))
        r_sap_base = math.hypot(p_sap_local.x, p_sap_local.y)
        escala_sap = (raio_em(p_sap_local.z) - folga_asa - meia_asa) / max(1e-6, r_sap_base)
        centro_sapata = c + giro @ Vector((p_sap_local.x * escala_sap, p_sap_local.y * escala_sap, p_sap_local.z))
        partes.append(objeto(f"suporte_da_asa_{k}", sapata_em_rampa(centro_sapata, orientacao_sapata), branco, centro, liso=False))
        for dy_par in (-0.0065, 0.0065):
            p_par = centro_sapata + orientacao_sapata @ Vector((-0.0022, dy_par, 0.0005))
            eixo_par = orientacao_sapata @ Vector((0.0024, 0.0, 0.0))
            partes.append(objeto(f"parafuso_asa_{k}_{dy_par}", cilindro(0.0018, Bv(p_par - eixo_par), Bv(p_par + eixo_par), 8), aco, centro, liso=False))
    juntar("agitador", partes, centro)

    # Reservatório: 10 tubos contornados ponto a ponto na parede curva do bojo, buchas 3D e régua das travas.
    n = res["tubos"]
    meio = 0.5 * n * res["passo_m"] + 0.012
    raio_tubo = res["raio_interno_m"] + 0.003
    partes = []
    def y_casca_superior(xv, zv):
        r_ext_z = raio_visual_taca(zv - c.z) + 0.5 * esp
        return c.y + math.sqrt(max(0.002, r_ext_z * r_ext_z - (xv - c.x) ** 2))
    for k in range(n):
        x = c.x + (k - 0.5 * (n - 1)) * res["passo_m"]
        bm_tubo = tubo_contornado_no_globo(x, z_tubos, res["raio_interno_m"], raio_tubo, y_topo, y_casca_superior, 28)
        partes.append(objeto(f"tubo_{k}", bm_tubo, acrilico, centro))
        # Colarinho/bucha 3D contornado na superfície curva da taça (sem degrau horizontal nos tubos das pontas)
        bm_bucha = bucha_contornada_no_globo(x, z_tubos, raio_tubo - 0.0005, raio_tubo + 0.004, 0.002, 0.009, y_casca_superior, c, 28)
        partes.append(objeto(f"bucha_tubo_{k}", bm_bucha, acrilico_peca, centro))
        # Lábios do tubo dão leitura à transparência sem tornar toda a parede leitosa.
        for y in (y_topo - 0.002, y_trava - 0.004):
            bm = anel(raio_tubo - 0.001, raio_tubo + 0.001, -0.001, 0.001, Vector((0, 0, 0)), 32)
            bm.transform(Matrix.Translation(B(x, y, z_tubos)) @ Matrix.Rotation(math.pi / 2, 4, "X"))
            partes.append(objeto(f"labio_tubo_{k}", bm, borda_acrilico, centro))
        p = Vector((x, y_trava - 0.014, z_tubos + raio_tubo + 0.014))
        partes.append(objeto(f"fixador_tubo_{k}", cilindro(0.004, Bv(p), Bv(p + Z * 0.006), 8), aco, centro, liso=False))
    for nome, y, altura, mat in (("moldura_de_baixo", y_trava - 0.025, 0.016, acrilico_peca), ("moldura_de_cima", y_topo, 0.006, borda_acrilico)):
        bm = caixa_json((c.x - meio, y, z_tubos - raio_tubo - 0.012), (c.x + meio, y + altura, z_tubos + raio_tubo + 0.012))
        partes.append(objeto(nome, bm, mat, centro, liso=False))
    # Divisórias verticais da régua de travas entre os 10 tubos (como nas vistas frontal e diagonal)
    for k in range(n + 1):
        x_div = c.x + (k - 0.5 * n) * res["passo_m"]
        bm_div = caixa_json((x_div - 0.002, y_trava - 0.025, z_tubos - raio_tubo - 0.013), (x_div + 0.002, y_trava + 0.022, z_tubos + raio_tubo + 0.013))
        partes.append(objeto(f"divisoria_trava_{k}", bm_div, borda_acrilico, centro, liso=False))
    # Hastes laterais do rack dos tubos, ligando a moldura inferior à moldura superior
    for lado in (-1, 1):
        x_sup = c.x + lado * (meio - 0.005)
        partes.append(objeto(f"coluna_rack_{lado}", caixa_json((x_sup - 0.004, y_trava - 0.025, z_tubos - 0.012), (x_sup + 0.004, y_topo + 0.006, z_tubos + 0.012)), branco, centro, liso=False))
    juntar("reservatorio", partes, centro)
    origem_travas = B(c.x, y_trava, z_tubos)
    bm = caixa_json((c.x - meio + 0.01, y_trava - 0.005, z_tubos - raio_tubo), (c.x + meio - 0.01, y_trava, z_tubos + raio_tubo))
    objeto("travas", bm, aco, origem_travas, liso=False)

    # Captura: furo de saída recuado para a zona livre (z_furo) entre as 4 pás traseiras e as 3 pás das hastes.
    # O furo no fundo do globo é nivelado e limpo (sem sobressalências ou canos para fora).
    # A gaveta e a comporta do modelo antigo foram removidas; a poltrona rotativa é a válvula única.
    obj_cap = bpy.data.objects.new("captura", None)
    obj_cap.location = centro
    bpy.context.collection.objects.link(obj_cap)

    # Base: caixa transparente com as duas rampas e a bandeja, sob a mesa.
    e = base["espessura_m"]
    largura, vao, altura = base["largura_m"], base["vao_m"], base["altura_m"]
    origem_base = Vector((c.x, y_mesa, z_canal))
    partes = []
    for nome in ("rampa_de_cima", "rampa_de_baixo", "bandeja"):
        partes.append(objeto(nome, rampa(base[nome], e, vao, origem_base), acrilico_peca, centro, liso=False))
    for lado in (-1, 1):
        z = z_canal + lado * (0.5 * vao + 0.5 * e)
        partes.append(objeto(f"vidro_{lado}", caixa_json((c.x - 0.5 * largura - e, y_mesa - altura, z - 0.5 * e), (c.x + 0.5 * largura + e, y_mesa, z + 0.5 * e)), acrilico, centro, liso=False))
        x = c.x + lado * (0.5 * largura + 0.5 * e)
        partes.append(objeto(f"lateral_{lado}", caixa_json((x - 0.5 * e, y_mesa - altura, z_canal - 0.5 * vao), (x + 0.5 * e, y_mesa, z_canal + 0.5 * vao)), acrilico_peca, centro, liso=False))
    juntar("base", partes, centro)

    # Mesa e pedestal como placa base plana e gabinete limpo sob a mesa (conforme blueprint VISTA FRONTAL, largura 590 mm)
    vis = cfg["visual"]
    ped = vis["pedestal"]
    z_tras = c.z + faixa + 0.08 - ped["profundidade_m"]
    z_caixa_tras = z_canal - 0.5 * vao - e
    z_caixa_frente = z_canal + 0.5 * vao + e
    z_frente_mesa = max(z_caixa_frente + 0.14, c.z + faixa + 0.06)
    largura_base_mesa = 0.590
    partes = [
        objeto("pedestal_corpo", caixa_json((c.x - 0.5 * largura_base_mesa, 0.0, z_tras), (c.x + 0.5 * largura_base_mesa, y_mesa - 0.015, z_frente_mesa)), escuro, centro, liso=False),
    ]
    juntar("pedestal", partes, centro)
    partes_mesa = [
        objeto("placa_mesa", caixa_json((c.x - 0.5 * largura_base_mesa - 0.010, y_mesa - 0.015, z_tras - 0.010), (c.x + 0.5 * largura_base_mesa + 0.010, y_mesa, z_frente_mesa + 0.010)), aluminio, centro, liso=False),
    ]
    juntar("mesa", partes_mesa, centro)
    # Suporte em cálice / berço curvo (braços em Y) que abraça o anel inferior da divisão do globo,
    # as colunas verticais até a mesa, sapatas de ancoragem e os mancais do mecanismo da poltrona móvel.
    # Proporções ajustadas conforme o blueprint CAD e a foto real:
    # - Pés do suporte mais próximos (x_col_ext = 0.130 m, x_col_int = 0.085 m);
    # - Braços do mecanismo de dispensa afastados (x_mancal = 0.068 m), quase na linha interna dos pés.
    partes = []
    z_col = c.z + z_divisao
    r_int_berco = r_flange_ext + 0.002
    esp_braco = 0.024

    ang_min = math.radians(18.0)
    ang_max = math.radians(82.0)
    n_arcos = 24

    x_col_ext = 0.130
    x_col_int = 0.096
    z_frente_col = z_col + 0.022
    z_tras_col = z_col - 0.022

    bm_berco = bmesh.new()
    for lado in (-1, 1):
        pts_in = []
        pts_out = []
        for i in range(n_arcos + 1):
            t = i / n_arcos
            ang = ang_min + (ang_max - ang_min) * t
            xi = c.x + lado * r_int_berco * math.sin(ang)
            yi = c.y - r_int_berco * math.cos(ang)
            pts_in.append((xi, yi))

            if t < 0.38:
                # Transição tangencial côncava suave para a perna vertical
                s = t / 0.38
                s_curva = math.sin(0.5 * math.pi * s)
                x_arco = (r_int_berco + esp_braco + 0.010) * math.sin(ang)
                xe = c.x + lado * (x_col_ext + (x_arco - x_col_ext) * s_curva)
                ye = c.y - (r_int_berco + esp_braco) * math.cos(ang)
            else:
                largura_topo = esp_braco + 0.006 * (1.0 - t)
                xe = c.x + lado * (r_int_berco + largura_topo) * math.sin(ang)
                ye = c.y - (r_int_berco + largura_topo) * math.cos(ang)
            pts_out.append((xe, ye))

        # Perna vertical descendo até a mesa
        y_topo_p = pts_in[0][1]
        n_p = 6
        for k in range(1, n_p + 1):
            s = k / n_p
            yk = y_topo_p + (y_mesa - y_topo_p) * s
            pts_in.insert(0, (c.x + lado * x_col_int, yk))
            pts_out.insert(0, (c.x + lado * x_col_ext, yk))

        m_pts = len(pts_in)
        v_fr = []
        v_tr = []
        for j in range(m_pts):
            xi, yi = pts_in[j]
            xe, ye = pts_out[j]
            v_fr.append((bm_berco.verts.new(B(xi, yi, z_frente_col)), bm_berco.verts.new(B(xe, ye, z_frente_col))))
            v_tr.append((bm_berco.verts.new(B(xi, yi, z_tras_col)), bm_berco.verts.new(B(xe, ye, z_tras_col))))

        for j in range(m_pts - 1):
            vfi0, vfe0 = v_fr[j]
            vfi1, vfe1 = v_fr[j + 1]
            vti0, vte0 = v_tr[j]
            vti1, vte1 = v_tr[j + 1]
            if lado == 1:
                bm_berco.faces.new([vfi0, vfe0, vfe1, vfi1])
                bm_berco.faces.new([vti1, vte1, vte0, vti0])
                bm_berco.faces.new([vfi1, vti1, vti0, vfi0])
                bm_berco.faces.new([vfe0, vte0, vte1, vfe1])
            else:
                bm_berco.faces.new([vfe0, vfi0, vfi1, vfe1])
                bm_berco.faces.new([vte1, vti1, vti0, vte0])
                bm_berco.faces.new([vfi0, vti0, vti1, vfi1])
                bm_berco.faces.new([vfe1, vte1, vte0, vfe0])

        # Tampas inferior e superior
        bm_berco.faces.new([v_fr[0][0], v_tr[0][0], v_tr[0][1], v_fr[0][1]])
        bm_berco.faces.new([v_fr[-1][1], v_tr[-1][1], v_tr[-1][0], v_fr[-1][0]])

    bmesh.ops.recalc_face_normals(bm_berco, faces=bm_berco.faces)
    partes.append(objeto("berco_calice", bm_berco, branco, centro, liso=False))

    # Orelhas e parafusos no anel do flange (em 5 alturas conforme blueprint) e sapatas na mesa
    for lado in (-1, 1):
        for ang_deg in (26.0, 38.0, 50.0, 64.0, 78.0):
            ang = math.radians(ang_deg)
            xp = c.x + lado * (r_flange_ext + 0.007) * math.sin(ang)
            yp = c.y - (r_flange_ext + 0.007) * math.cos(ang)
            p_centro = Vector((xp, yp, z_col))
            partes.append(objeto(f"orelha_flange_{lado}_{int(ang_deg)}", caixa(Bv(p_centro), (0.015, 0.044, 0.015)), branco, centro, liso=False))
            partes.append(objeto(f"parafuso_orelha_{lado}_{int(ang_deg)}", cilindro(0.0035, B(xp, yp, z_col - 0.024), B(xp, yp, z_col + 0.024), 8), aco, centro, liso=False))

        # Sapata na mesa para o pé mais próximo
        x_col = c.x + lado * 0.5 * (x_col_int + x_col_ext)
        partes.append(objeto(f"sapata_{lado}", caixa_json((x_col - 0.030, y_mesa, z_col - 0.034), (x_col + 0.030, y_mesa + 0.009, z_col + 0.034)), aluminio, centro, liso=False))
        for dx in (-0.020, 0.020):
            for dz in (-0.022, 0.022):
                partes.append(objeto(f"parafuso_sapata_{lado}_{dx}_{dz}", cilindro(0.0035, B(x_col + dx, y_mesa + 0.009, z_col + dz), B(x_col + dx, y_mesa + 0.014, z_col + dz), 6), aco, centro, liso=False))

    # Eixo horizontal e mancais do mecanismo de dispensa calibrados pelo CAD da vista frontal:
    # - Distância fundo do aro ao eixo: 0.307 * R = 0.108 m
    # - Distância eixo à mesa: 0.395 * R = 0.142 m
    y_eixo = y_fundo - 0.108
    z_eixo = z_furo - 0.010
    w_mancal = 0.012
    x_mancal = 0.066

    # Travessa estrutural entre as duas colunas
    y_travessa = y_eixo - 0.035
    partes.append(objeto("travessa_suporte", caixa_json((c.x - x_col_int + 0.002, y_travessa - 0.012, z_col - 0.018), (c.x + x_col_int - 0.002, y_travessa + 0.012, z_col + 0.008)), branco, centro, liso=False))

    # Placa central com furos de montagem sob o eixo (conforme blueprint CAD)
    partes.append(objeto("placa_central_suporte", caixa_json((c.x - 0.040, y_eixo - 0.095, z_col - 0.005), (c.x + 0.040, y_eixo - 0.020, z_col + 0.005)), branco, centro, liso=False))

    for lado in (-1, 1):
        xm = c.x + lado * x_mancal
        # Braço vertical de sustentação do mecanismo
        partes.append(objeto(f"mancal_catraca_{lado}", caixa_json((xm - 0.5 * w_mancal, y_travessa, z_col - 0.006), (xm + 0.5 * w_mancal, y_eixo + 0.020, z_eixo + 0.016)), branco, centro, liso=False))
        partes.append(objeto(f"bucha_eixo_{lado}", cilindro(0.015, B(xm - lado * 0.003, y_eixo, z_eixo), B(xm + lado * 0.008, y_eixo, z_eixo), 24), aluminio, centro))

    # Eixo horizontal da catraca (comprimento total ~174 mm, atravessando ambos os mancais)
    x_ponta_eixo = x_mancal + 0.016
    partes.append(objeto("eixo_catraca_fixo", cilindro(0.008, B(c.x - x_ponta_eixo, y_eixo, z_eixo), B(c.x + x_ponta_eixo, y_eixo, z_eixo), 24), aco, centro))
    for lado in (-1, 1):
        xp = c.x + lado * x_ponta_eixo
        partes.append(objeto(f"parafuso_eixo_{lado}", cilindro(0.012, B(xp, y_eixo, z_eixo), B(xp + lado * 0.008, y_eixo, z_eixo), 6), aco, centro, liso=False))

    # Suporte inferior tipo U (conforme o blueprint CAD da vista frontal)
    y_sub_u = y_eixo - 0.055
    partes.append(objeto("suporte_u_fundo", caixa_json((c.x - 0.038, y_sub_u - 0.008, z_eixo - 0.006), (c.x + 0.038, y_sub_u, z_eixo + 0.016)), branco, centro, liso=False))
    for lado in (-1, 1):
        partes.append(objeto(f"suporte_u_lat_{lado}", caixa_json((c.x + lado * 0.038 - 0.005, y_sub_u, z_eixo - 0.006), (c.x + lado * 0.038 + 0.005, y_eixo, z_eixo + 0.016)), branco, centro, liso=False))
    ac = vis["acionamento"]
    z_motor = c.z - r - 0.02
    partes.append(objeto("mancal", cilindro(0.058, B(c.x, c.y, z_motor - 0.10), B(c.x, c.y, z_motor + 0.035), 48), aluminio, centro))
    partes.append(objeto("flange_mancal", cilindro(0.078, B(c.x, c.y, z_motor + 0.022), B(c.x, c.y, z_motor + 0.038), 48), branco, centro))
    partes.append(objeto("eixo_concentrico", cilindro(0.027, B(c.x, c.y, z_motor - 0.115), B(c.x, c.y, c.z - 0.28), 32), aco, centro))
    partes.append(objeto("coluna_de_tras", caixa_json((c.x - 0.026, y_mesa, z_motor - 0.095), (c.x + 0.026, c.y - 0.03, z_motor - 0.055)), branco, centro, liso=False))
    partes.append(objeto("sapata_coluna_tras", caixa_json((c.x - 0.045, y_mesa, z_motor - 0.110), (c.x + 0.045, y_mesa + 0.008, z_motor - 0.040)), aluminio, centro, liso=False))
    frente_motor = z_motor + 0.035
    tras_motor = frente_motor - ac["profundidade_m"]
    ym = y_mesa + 0.080
    partes.append(objeto("motor", cilindro(0.047, B(c.x, ym, tras_motor), B(c.x, ym, frente_motor), 48), aluminio, centro))
    for z in (tras_motor, frente_motor - 0.008):
        partes.append(objeto("tampa_motor", cilindro(0.053, B(c.x, ym, z), B(c.x, ym, z + 0.008), 48), branco, centro))
    for k in range(16):
        a = 2 * math.pi * k / 16
        p = Vector((c.x + 0.048 * math.cos(a), ym + 0.048 * math.sin(a), 0.5 * (tras_motor + frente_motor)))
        partes.append(objeto(f"aleta_motor_{k}", caixa_orientada(p, Quaternion(Z, a), (0.004, 0.0015, 0.5 * ac["profundidade_m"] - 0.014)), aluminio, centro, liso=False))
    partes.append(objeto("pe_motor", caixa_json((c.x - 0.065, y_mesa, tras_motor + 0.015), (c.x + 0.065, y_mesa + 0.025, frente_motor - 0.015)), branco, centro, liso=False))
    # Transmissão traseira conectada: polias superior e inferior, correia vertical e carenagem fechada apoiada na mesa.
    z_polia = tras_motor - 0.014
    partes.append(objeto("eixo_motor_tras", cilindro(0.014, B(c.x, ym, z_polia - 0.010), B(c.x, ym, tras_motor + 0.005), 24), aco, centro))
    partes.append(objeto("polia_inferior", cilindro(0.032, B(c.x, ym, z_polia - 0.008), B(c.x, ym, z_polia + 0.004), 32), aluminio, centro))
    partes.append(objeto("polia_superior", cilindro(0.042, B(c.x, c.y, z_polia - 0.008), B(c.x, c.y, z_polia + 0.004), 32), aluminio, centro))
    for lado in (-1, 1):
        partes.append(objeto(f"correia_{lado}", caixa_json((c.x + lado * 0.034 - 0.003, ym, z_polia - 0.007), (c.x + lado * 0.034 + 0.003, c.y, z_polia + 0.003)), escuro, centro, liso=False))
    # Carenagem transparente envolvendo a transmissão e ligada ao mancal, motor e mesa
    partes.append(objeto("protecao_transmissao_tras", caixa_json((c.x - 0.065, y_mesa, z_polia - 0.018), (c.x + 0.065, c.y + 0.065, z_polia - 0.012)), acrilico_peca, centro, liso=False))
    partes.append(objeto("protecao_transmissao_topo", caixa_json((c.x - 0.065, c.y + 0.059, z_polia - 0.018), (c.x + 0.065, c.y + 0.065, z_motor - 0.08)), acrilico_peca, centro, liso=False))
    for lado in (-1, 1):
        x_lat = c.x + lado * 0.062
        partes.append(objeto(f"protecao_transmissao_lat_{lado}", caixa_json((x_lat - 0.003, y_mesa, z_polia - 0.018), (x_lat + 0.003, c.y + 0.065, z_motor - 0.08)), acrilico_peca, centro, liso=False))
    # Alças tubulares em arco (tubos cromados em U invertido atrás dos pés, visíveis nas fotos da TV e blueprint)
    r_tubo_alca = 0.009
    y_topo_alca = y_eixo + 0.015
    for lado in (-1, 1):
        x_alca = c.x + lado * 0.115
        z_alca_fr = z_col - 0.050
        z_alca_tr = z_col - 0.120
        partes.append(objeto(f"alca_haste_fr_{lado}", cilindro(r_tubo_alca, B(x_alca, y_mesa, z_alca_fr), B(x_alca, y_topo_alca - 0.020, z_alca_fr), 20), aco, centro))
        partes.append(objeto(f"alca_haste_tr_{lado}", cilindro(r_tubo_alca, B(x_alca, y_mesa, z_alca_tr), B(x_alca, y_topo_alca - 0.020, z_alca_tr), 20), aco, centro))
        partes.append(objeto(f"alca_topo_{lado}", cilindro(r_tubo_alca, B(x_alca, y_topo_alca, z_alca_fr - 0.015), B(x_alca, y_topo_alca, z_alca_tr + 0.015), 20), aco, centro))
        for z_flange in (z_alca_fr, z_alca_tr):
            partes.append(objeto(f"flange_alca_{lado}_{int(z_flange*1000)}", cilindro(0.016, B(x_alca, y_mesa, z_flange), B(x_alca, y_mesa + 0.008, z_flange), 20), aluminio, centro))

    juntar("estrutura", partes, centro)

    # Poltrona móvel basculante ("catraca") montada no eixo horizontal sob o furo de saída
    # (conforme o esboço à mão e o CAD Momento 1: Recepção Inicial).
    construir_poltrona_catraca(c, y_eixo, z_eixo, y_fundo, z_furo, acrilico_peca, aluminio, aco)


def construir_poltrona_catraca(c, y_eixo, z_eixo, y_fundo, z_furo, mat_acrilico, mat_aluminio, mat_aco):
    """Gera a poltrona basculante da catraca como um sanduíche de 3 placas transparentes:
    - Duas placas laterais (espessura 4.5 mm) com fendas curvas periféricas e mancais cilíndricos de 45 mm;
    - Uma terceira placa central grossa (54 mm, diâmetro da bola de 50 mm + folga) com recorte interno
      em formato de poltrona/cadeira (assento côncavo, encosto de apoio e saída frontal inclinada);
    - Em repouso (fechada), a crista convexa superior (raio 106 mm) veda o furo inferior do globo e
      a saída da poltrona direciona a bola para a rampa/chute;
    - Ao abrir (recuo angular), o buraco da poltrona alinha-se ao furo do globo para capturar exatamente uma bola.
    """
    origem = B(c.x, y_eixo, z_eixo)

    # Perfil externo do came/disco compartilhado pelas placas
    pts_outer = []
    # Crista superior de vedação sob a casca do globo (raio 0.106 m do eixo)
    for deg in range(65, 116, 5):
        rad = math.radians(deg)
        pts_outer.append((round(0.106 * math.cos(rad), 4), round(0.106 * math.sin(rad), 4)))

    pts_outer.append((0.055, 0.080))
    pts_outer.append((0.062, 0.060))

    # Perímetro circular do disco (raio 0.065 m) em torno do eixo
    for deg in range(25, -155, -10):
        rad = math.radians(deg)
        pts_outer.append((round(0.065 * math.cos(rad), 4), round(0.065 * math.sin(rad), 4)))

    pts_outer.append((-0.062, 0.045))
    pts_outer.append((-0.058, 0.070))
    pts_outer.append((-0.050, 0.088))

    # Recorte da cavidade da poltrona na placa grossa central (espaço livre sem pinos no meio)
    pts_pocket = [
        # Boca superior alinhada ao furo na abertura
        (0.014, 0.100),
        # Encosto traseiro descendo até o assento
        (0.012, 0.080),
        (0.014, 0.060),
        # Assento côncavo onde a bola de 50 mm se acomoda
        (0.020, 0.042),
        (0.030, 0.032),
        (0.042, 0.030),
        (0.054, 0.036),
        # Saída frontal inclinada (por onde a bola rola para a frente na posição fechada)
        (0.062, 0.050),
        (0.058, 0.070),
        (0.045, 0.088),
    ]

    def make_slot(r, a0, a1, w):
        pts = []
        step = 5 if a1 > a0 else -5
        for a in range(a0, a1 + step, step):
            rad = math.radians(a)
            pts.append((round((r + 0.5 * w) * math.cos(rad), 4), round((r + 0.5 * w) * math.sin(rad), 4)))
        for a in range(a1, a0 - step, -step):
            rad = math.radians(a)
            pts.append((round((r - 0.5 * w) * math.cos(rad), 4), round((r - 0.5 * w) * math.sin(rad), 4)))
        return pts

    slots = [
        make_slot(0.054, -30, 20, 0.005),
        make_slot(0.054, -135, -85, 0.005),
        make_slot(0.054, 135, 175, 0.005),
    ]

    M_rot = Matrix((
        (0, 0, 1, 0),
        (-1, 0, 0, 0),
        (0, 1, 0, 0),
        (0, 0, 0, 1)
    ))

    partes = []

    def criar_placa(nome, espessura, tem_bolso, tem_slots, mat):
        curve = bpy.data.curves.new(nome, type='CURVE')
        curve.dimensions = '2D'
        curve.fill_mode = 'BOTH'
        curve.extrude = 0.5 * espessura

        s_out = curve.splines.new('POLY')
        s_out.points.add(len(pts_outer) - 1)
        for i, p in enumerate(pts_outer):
            s_out.points[i].co = (p[0], p[1], 0, 1)
        s_out.use_cyclic_u = True

        s_axle = curve.splines.new('POLY')
        n_a = 24
        s_axle.points.add(n_a - 1)
        for i in range(n_a):
            ang = 2 * math.pi * i / n_a
            s_axle.points[i].co = (0.009 * math.cos(ang), 0.009 * math.sin(ang), 0, 1)
        s_axle.use_cyclic_u = True

        if tem_bolso:
            s_p = curve.splines.new('POLY')
            s_p.points.add(len(pts_pocket) - 1)
            for i, p in enumerate(pts_pocket):
                s_p.points[i].co = (p[0], p[1], 0, 1)
            s_p.use_cyclic_u = True

        if tem_slots:
            for sl in slots:
                s_s = curve.splines.new('POLY')
                s_s.points.add(len(sl) - 1)
                for i, p in enumerate(sl):
                    s_s.points[i].co = (p[0], p[1], 0, 1)
                s_s.use_cyclic_u = True

        obj = bpy.data.objects.new(nome, curve)
        bpy.context.collection.objects.link(obj)
        obj.select_set(True)
        bpy.context.view_layer.objects.active = obj
        bpy.ops.object.convert(target='MESH')
        obj.data.transform(M_rot)
        obj.location = origem
        obj.data.materials.append(mat)
        return obj

    larg_meio = 0.054
    esp_lat = 0.0045

    # 1. Placa central grossa com a cavidade da poltrona (54 mm de vão interno, acomoda perfeitamente a bola)
    obj_meio = criar_placa("poltrona_meio", larg_meio, tem_bolso=True, tem_slots=False, mat=mat_acrilico)
    partes.append(obj_meio)

    # 2. Placas laterais em acrílico com ranhuras curvas e furo do eixo
    for lado in (-1, 1):
        x_pos = lado * (0.5 * larg_meio + 0.5 * esp_lat)
        obj_lat = criar_placa(f"placa_catraca_{lado}", esp_lat, tem_bolso=False, tem_slots=True, mat=mat_acrilico)
        obj_lat.data.transform(Matrix.Translation(Vector((x_pos, 0, 0))))
        partes.append(obj_lat)

        # Mancal/bucha cilíndrica de 45 mm nas faces externas (conforme cota Ø 45 do CAD)
        x_bucha_in = lado * (0.5 * larg_meio + esp_lat)
        x_bucha_out = x_bucha_in + lado * 0.010
        p_in = origem + Vector((x_bucha_in, 0, 0))
        p_out = origem + Vector((x_bucha_out, 0, 0))
        partes.append(objeto(f"mancal_disco_{lado}", cilindro(0.0225, p_in, p_out, 32), mat_aluminio, origem))

    # Pino de engate do acionamento na lateral da placa direita (para futura biela/mola do atuador)
    x_engate = 0.5 * larg_meio + esp_lat + 0.012
    p_engate_0 = origem + Vector((x_engate - 0.003, 0.025, 0.015))
    p_engate_1 = origem + Vector((x_engate + 0.008, 0.025, 0.015))
    partes.append(objeto("pino_engate_pistao", cilindro(0.004, p_engate_0, p_engate_1, 12), mat_aco, origem))

    juntar("catraca", partes, origem)


def exportar(saida):
    os.makedirs(os.path.dirname(saida), exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=saida, export_format="GLB", export_yup=True, export_apply=True)
    print(f"[GLOBO] modelo exportado em {saida}")


def renderizar(caminho, cfg):
    cx, cy, cz = cfg["centro_m"]
    cena = bpy.context.scene
    cena.render.engine = "BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in {e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items} else "BLENDER_EEVEE"
    cena.render.resolution_x, cena.render.resolution_y = 960, 1280
    mundo = bpy.data.worlds.new("mundo")
    mundo.use_nodes = True
    mundo.node_tree.nodes["Background"].inputs["Color"].default_value = (0.14, 0.17, 0.22, 1.0)
    cena.world = mundo
    alvo = B(cx, cy - 0.10, cz + 0.04)
    cam_dados = bpy.data.cameras.new("camera")
    cam = bpy.data.objects.new("camera", cam_dados)
    bpy.context.collection.objects.link(cam)
    cena.camera = cam
    sol = bpy.data.objects.new("sol", bpy.data.lights.new("sol", "SUN"))
    sol.data.energy = 4.0
    sol.rotation_euler = (math.radians(48), math.radians(15), math.radians(-35))
    bpy.context.collection.objects.link(sol)
    contra = bpy.data.objects.new("contra", bpy.data.lights.new("contra", "SUN"))
    contra.data.energy = 2.0
    contra.rotation_euler = (math.radians(65), math.radians(-20), math.radians(145))
    bpy.context.collection.objects.link(contra)

    base_nome, ext = os.path.splitext(caminho)
    vistas = [
        (caminho, "PERSP", B(cx - 1.45, cy + 0.28, cz + 2.45), alvo, None),
        (f"{base_nome}_lateral{ext}", "ORTHO", B(cx - 2.6, cy + 0.05, cz - 0.02), B(cx, cy + 0.05, cz - 0.02), 1.65),
        (f"{base_nome}_frontal{ext}", "ORTHO", B(cx, cy + 0.05, cz + 2.6), B(cx, cy + 0.05, cz), 1.65),
    ]
    for arq, tipo, pos, alvo_v, escala_ortho in vistas:
        cam_dados.type = tipo
        if escala_ortho:
            cam_dados.ortho_scale = escala_ortho
        cam.location = pos
        direcao = alvo_v - cam.location
        cam.rotation_euler = direcao.to_track_quat("-Z", "Y").to_euler()
        cena.render.filepath = arq
        bpy.ops.render.render(write_still=True)
        print(f"[GLOBO] render salvo em {arq}")


def main():
    saida, render = argumentos()
    with open(os.path.join(RAIZ, "assets", "sorteio", "globo_stresa.json"), encoding="utf-8") as f:
        cfg = json.load(f)
    montar(cfg)
    exportar(saida)
    if render:
        renderizar(render, cfg)


if __name__ == "__main__":
    main()
