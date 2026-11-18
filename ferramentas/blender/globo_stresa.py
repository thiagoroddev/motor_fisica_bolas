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


def placa_da_pa(a, b, altura, fi, sentido, beta, meia, centro):
    """A mesma placa de GlobeConfig::placa_da_pa: beira de fora de `a` a `b` (raio, z), rente à
    parede, entrando `altura` na câmara, inclinada para a beira de fora ir na frente."""
    corda = Vector((b[0] - a[0], 0.0, b[1] - a[1]))
    comprimento = corda.length
    u = corda.normalized()
    psi = math.atan2(u.x, u.z)
    local = Quaternion(u, -sentido * beta) @ Quaternion(Y, psi)
    para_dentro = local @ X
    meio = Vector((0.5 * (a[0] + b[0]), 0.0, 0.5 * (a[1] + b[1])))
    giro = Quaternion(Z, fi)
    return caixa_orientada(centro + giro @ (meio + para_dentro * (0.5 * altura)), giro @ local, (0.5 * altura, meia, 0.5 * comprimento))


def rampa(r, espessura, vao, origem):
    """A mesma rampa de GlobeConfig::rampa: caixa fina com a face de cima pelos dois pontos."""
    (x0, y0), (x1, y1) = sorted(((r["x_inicio_m"], r["y_inicio_m"]), (r["x_fim_m"], r["y_fim_m"])))
    angulo = math.atan2(y1 - y0, x1 - x0)
    comprimento = math.hypot(x1 - x0, y1 - y0)
    normal = Vector((-math.sin(angulo), math.cos(angulo), 0.0))
    centro = origem + Vector((0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0)) - normal * (0.5 * espessura)
    return caixa_orientada(centro, Quaternion(Z, angulo), (0.5 * comprimento, 0.5 * espessura, 0.5 * vao))


def superficie_da_pa(trechos, fi, sentido, beta, espessura, centro):
    """Costura as seções da pá numa superfície única; evita caixas com juntas aparentes.

    As seções médias são as placas de contato. Nos encontros interpolamos as bordas;
    a aproximação de contato permanece segmentada, com resolução declarada no JSON.
    """
    secoes = []
    giro = Quaternion(Z, fi)
    for a, b, altura in trechos:
        u = Vector((b[0] - a[0], 0.0, b[1] - a[1])).normalized()
        local = Quaternion(u, -sentido * beta) @ Quaternion(Y, math.atan2(u.x, u.z))
        normal = local @ Y * (espessura / 2)
        dentro = local @ X * altura
        pares = []
        for r, z in (a, b):
            fora = Vector((r, 0, z))
            pares.append([fora - normal, fora + dentro - normal, fora + dentro + normal, fora + normal])
        secoes.append(pares)
    linhas = [secoes[0][0]]
    for anterior, seguinte in zip(secoes, secoes[1:]):
        linhas.append([(a + b) / 2 for a, b in zip(anterior[1], seguinte[0])])
    linhas.append(secoes[-1][1])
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
    def raio_em(z):
        a, b = (perfil[0], perfil[1]) if z <= perfil[1][0] else (perfil[1], perfil[2])
        t = max(0.0, min(1.0, (z - a[0]) / (b[0] - a[0])))
        return a[1] + t * (b[1] - a[1])
    def inclinacao_em(z):
        a, b = (perfil[0], perfil[1]) if z <= perfil[1][0] else (perfil[1], perfil[2])
        return (b[1] - a[1]) / (b[0] - a[0])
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
    acrilico_pa = material("acrilico_das_pas", (0.87, 0.96, 1.0), alfa=0.12, rugosidade=0.06)
    acrilico_peca = material("acrilico_das_pecas", (0.89, 0.97, 1.0), alfa=0.16, rugosidade=0.08)
    borda_acrilico = material("bordas_do_acrilico", (0.80, 0.94, 0.98), alfa=0.40, rugosidade=0.12)
    aluminio = material("aluminio", (0.70, 0.73, 0.76), metalico=0.75, rugosidade=0.27)
    branco = material("estrutura", (0.78, 0.80, 0.82), metalico=0.35, rugosidade=0.30)
    escuro = material("pedestal", (0.015, 0.10, 0.33), rugosidade=0.45)
    aco = material("aco", (0.46, 0.50, 0.54), metalico=0.85, rugosidade=0.22)

    # Câmara fixa: meia esfera atrás, perfil abaulado e a janela da frente.
    partes = []
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=96, v_segments=48, radius=r + 0.5 * esp)
    bm.transform(Matrix.Translation(centro))
    cortar(bm, centro, B(0, 0, 1), manter_lado_positivo=False)
    partes.append(objeto("calota", bm, acrilico, centro))
    bm = bmesh.new()
    aneis = []
    for z, raio in perfil:
        aneis.append([bm.verts.new(Bv(c + Vector(((raio + 0.5 * esp) * math.cos(k * 2 * math.pi / 96), (raio + 0.5 * esp) * math.sin(k * 2 * math.pi / 96), z)))) for k in range(96)])
    for a, b in zip(aneis, aneis[1:]):
        for k in range(96):
            j = (k + 1) % 96
            bm.faces.new((a[k], a[j], b[j], b[k]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    partes.append(objeto("faixa", bm, acrilico, centro))
    bm = bmesh.new()
    bmesh.ops.create_circle(bm, cap_ends=True, segments=96, radius=raio_em(faixa))
    bm.transform(Matrix.Translation(Bv(c + Z * faixa)) @ Matrix.Rotation(math.radians(90), 4, "X"))
    partes.append(objeto("janela", bm, acrilico, centro))
    juntar("camara", partes, centro)

    # Aro da frente, com as orelhas dos parafusos, e a flange da emenda.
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
    objeto("flange", anel(r + esp, r + esp + 0.014, -0.006, 0.006, c), acrilico_peca, centro, liso=False)
    objeto("borda_flange", anel(r + esp + 0.012, r + esp + 0.014, -0.006, 0.006, c), borda_acrilico, centro)
    for k in range(12):
        a = 2 * math.pi * k / 12
        p = c + Vector(((r + esp + 0.007) * math.cos(a), (r + esp + 0.007) * math.sin(a), 0.0))
        objeto(f"parafuso_flange_{k}", cilindro(0.0035, Bv(p - Z * 0.009), Bv(p + Z * 0.010), 8), aco, centro, liso=False)

    # Roda de pás: disco do fundo, com as 4 linguetas, e as pás (as mesmas placas da física).
    roda = cfg["roda_de_pas"]
    pas = roda["pas"]
    beta = math.pi / 2 - math.radians(pas["inclinacao_graus"])
    r_pa = r - pas["folga_parede_m"]
    z_disco = roda["cubo"]["z_m"]
    partes = [objeto("disco_da_roda", cilindro(roda["cubo"]["raio_m"] + 0.015, Bv(c + Z * (z_disco - 0.012)), Bv(c + Z * z_disco), 64), aluminio, centro)]
    for k in range(pas["quantidade"]):
        fi = 2 * math.pi * k / pas["quantidade"]
        trechos = [((r_pa, pas["faixa"]["z_frente_m"]), (r_pa, 0.0), pas["faixa"]["altura_m"])]
        for t in pas["trechos_da_calota"]:
            a, b = math.radians(t["de_graus"]), math.radians(t["ate_graus"])
            trechos.append(((r_pa * math.cos(a), -r_pa * math.sin(a)), (r_pa * math.cos(b), -r_pa * math.sin(b)), t["altura_m"]))
        bm = superficie_da_pa(trechos, fi, roda["sentido"], beta, pas["espessura_m"], c)
        partes.append(objeto(f"pa_{k}", bm, acrilico_pa, centro))
    juntar("roda_de_pas", partes, centro)

    # Agitador: cubo, 3 hastes e a asa de cada uma (placa e duas abas viradas para o eixo).
    ag = cfg["agitador"]
    cubo, h, asa = ag["cubo"], ag["hastes"], ag["asa"]
    bm = bmesh.new()
    profundidade = cubo["z_frente_m"] - cubo["z_tras_m"]
    bmesh.ops.create_cone(bm, cap_ends=True, cap_tris=False, segments=64,
                          radius1=roda["cubo"]["raio_m"], radius2=cubo["raio_m"], depth=profundidade)
    bm.transform(Matrix.Translation(Bv(c + Z * (0.5 * (cubo["z_tras_m"] + cubo["z_frente_m"])))) @ Matrix.Rotation(math.pi / 2, 4, "X"))
    partes = [objeto("cubo", bm, aluminio, centro)]
    z_meio = h["ponta_z_m"] + 0.5 * asa["comprimento_m"]
    meia_asa = 0.5 * asa["espessura_m"]
    def acompanhar_perfil(bm):
        folga = raio_em(h["ponta_z_m"]) - asa["raio_m"]
        for v in bm.verts:
            p = Vector((v.co.x, v.co.z, -v.co.y)) - c
            escala = (raio_em(p.z) - folga) / asa["raio_m"]
            v.co = Bv(c + Vector((p.x * escala, p.y * escala, p.z)))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        return bm
    for k in range(h["quantidade"]):
        giro = Quaternion(Z, 2 * math.pi * k / h["quantidade"])
        ponta = Vector((h["ponta_raio_m"], 0.0, h["ponta_z_m"]))
        meia_corda = math.asin(0.5 * asa["comprimento_m"] / asa["raio_m"])
        giro_pa = Quaternion(Z, ag["sentido"] * meia_corda) @ Quaternion(X, -ag["sentido"] * math.pi / 2)
        def orientar_ponto(p):
            return c + giro @ (ponta + giro_pa @ (p - ponta))
        orientacao_pa = giro @ giro_pa
        b0 = c + giro @ Vector((h["base_raio_m"], 0.0, h["base_z_m"]))
        p0 = c + giro @ Vector((h["ponta_raio_m"], 0.0, h["ponta_z_m"]))
        partes.append(objeto(f"haste_{k}", cilindro(h["raio_m"], Bv(b0), Bv(p0), 12), aluminio, centro))
        for lado in (-1, 1):
            bm = caixa_orientada(orientar_ponto(Vector((asa["raio_m"], lado * 0.25 * asa["largura_m"], z_meio))), orientacao_pa, (meia_asa, 0.25 * asa["largura_m"], 0.5 * asa["comprimento_m"]))
            partes.append(objeto(f"asa_{k}_{lado}", acompanhar_perfil(bm), acrilico_pa, centro, liso=False))
        for lado in (-1, 1):
            abertura = math.radians(asa["abas_abertura_graus"])
            meia_altura = 0.5 * asa["abas_altura_m"]
            z_painel = h["ponta_z_m"] - ag["sentido"] * lado * 0.25 * asa["largura_m"]
            inclinacao = inclinacao_em(z_painel)
            rot_painel = giro @ Quaternion(Z, ag["sentido"] * meia_corda) @ Quaternion(Y, math.atan(inclinacao)) @ Quaternion(X, -ag["sentido"] * math.pi / 2)
            p = orientar_ponto(Vector((asa["raio_m"], lado * 0.25 * asa["largura_m"], z_meio))) - c
            folga = raio_em(h["ponta_z_m"]) - asa["raio_m"]
            escala = (raio_em(p.z) - folga) / asa["raio_m"]
            centro_painel = c + Vector((p.x * escala, p.y * escala, p.z))
            fixacao = centro_painel + rot_painel @ Y * (lado * 0.25 * asa["largura_m"] * math.sqrt(1 + inclinacao * inclinacao))
            rotacao_aba = rot_painel @ Quaternion(Z, -lado * abertura)
            bm = caixa_orientada(fixacao - rotacao_aba @ X * meia_altura, rotacao_aba, (meia_altura, meia_asa, 0.5 * asa["comprimento_m"]))
            partes.append(objeto(f"aba_{k}_{lado}", bm, acrilico_pa, centro, liso=False))
        # Suporte que prende a asa na ponta da haste.
        bm = caixa_orientada(orientar_ponto(Vector((asa["raio_m"] - 0.008, 0.0, h["ponta_z_m"] + 0.012))), orientacao_pa, (0.008, 0.018, 0.012))
        partes.append(objeto(f"suporte_da_asa_{k}", acompanhar_perfil(bm), branco, centro, liso=False))
    juntar("agitador", partes, centro)

    # Reservatório: 10 tubos cortados rente à faixa, a moldura e a régua das travas.
    n = res["tubos"]
    meio = 0.5 * n * res["passo_m"] + 0.012
    raio_tubo = res["raio_interno_m"] + 0.003
    partes = []
    for k in range(n):
        x = c.x + (k - 0.5 * (n - 1)) * res["passo_m"]
        rt = raio_em(res["z_m"])
        y_parede = c.y + math.sqrt(max(rt * rt - (x - c.x) ** 2, 0.0))
        partes.append(objeto(f"tubo_{k}", cilindro(raio_tubo, B(x, y_parede, z_tubos), B(x, y_topo, z_tubos), 24, tampas=False), acrilico, centro))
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
    juntar("reservatorio", partes, centro)
    origem_travas = B(c.x, y_trava, z_tubos)
    bm = caixa_json((c.x - meio + 0.01, y_trava - 0.005, z_tubos - raio_tubo), (c.x + meio - 0.01, y_trava, z_tubos + raio_tubo))
    objeto("travas", bm, aco, origem_travas, liso=False)

    # Captura: bloco transparente sob o aro, canal vertical, gaveta com o bolso e comporta.
    partes = [
        objeto("bloco", caixa_json((c.x - 0.05, y_piso - 0.012, z_furo - 0.05), (c.x + 0.05, y_fundo - 0.004, z_canal + 0.05)), acrilico, centro, liso=False),
        objeto("canal", cilindro(cap["canal"]["raio_m"] + 0.004, B(c.x, y_mesa, z_canal), B(c.x, y_piso - 0.012, z_canal), 32, tampas=False), acrilico_peca, centro),
    ]
    for lado in (-1, 1):
        x = c.x + lado * 0.072
        partes.append(objeto(f"alavanca_{lado}", caixa_json((x - 0.012, y_piso - 0.03, z_furo - 0.015), (x + 0.012, y_fundo - 0.05, z_furo + 0.02)), branco, centro, liso=False))
        partes.append(objeto(f"pino_{lado}", cilindro(0.016, B(x - lado * 0.012, y_piso + 0.01, z_furo), B(x + lado * 0.016, y_piso + 0.01, z_furo), 20), branco, centro))
    juntar("captura", partes, centro)
    origem_gaveta = B(c.x, y_piso, z_canal)
    bolso = cap["gaveta"]["raio_bolso_m"]
    partes = [
        objeto("bolso", cilindro(bolso + 0.004, B(c.x, y_piso, z_canal), B(c.x, y_gaveta, z_canal), 32, tampas=False), acrilico_peca, origem_gaveta),
        objeto("tampa_da_gaveta", caixa_json((c.x - 0.04, y_gaveta - 0.006, z_canal - cap["gaveta"]["curso_m"] - 0.04), (c.x + 0.04, y_gaveta, z_canal - bolso)), acrilico_peca, origem_gaveta, liso=False),
        objeto("eixo_da_gaveta", cilindro(0.007, B(c.x - 0.085, y_piso + 0.01, z_canal - cap["gaveta"]["curso_m"]), B(c.x + 0.085, y_piso + 0.01, z_canal - cap["gaveta"]["curso_m"]), 12), aco, origem_gaveta),
    ]
    juntar("gaveta", partes, origem_gaveta)
    alcance = cap["canal"]["raio_m"] + 0.006
    origem_comporta = B(c.x, y_mesa, z_canal)
    objeto("comporta", caixa_json((c.x - alcance, y_mesa - 0.004, z_canal - alcance), (c.x + alcance, y_mesa, z_canal + alcance)), acrilico_peca, origem_comporta, liso=False)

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

    # Mesa, pedestal, pernas e acionamento.
    vis = cfg["visual"]
    ped = vis["pedestal"]
    z_tras = c.z + faixa + 0.06 - ped["profundidade_m"]
    z_frente_do_pedestal = z_canal - 0.5 * vao - e
    partes = [
        objeto("pedestal_de_tras", caixa_json((c.x - 0.5 * ped["largura_m"], 0.0, z_tras), (c.x + 0.5 * ped["largura_m"], y_mesa - 0.012, z_frente_do_pedestal)), escuro, centro, liso=False),
        objeto("pedestal_de_baixo", caixa_json((c.x - 0.5 * ped["largura_m"], 0.0, z_frente_do_pedestal), (c.x + 0.5 * ped["largura_m"], y_mesa - altura, z_canal + 0.5 * vao + e)), escuro, centro, liso=False),
    ]
    juntar("pedestal", partes, centro)
    objeto("mesa", caixa_json((c.x - 0.5 * ped["largura_m"], y_mesa - 0.012, z_tras), (c.x + 0.5 * ped["largura_m"], y_mesa, z_frente_do_pedestal)), aluminio, centro, liso=False)
    col = vis["colunas"]
    partes = []
    for lado in (-1, 1):
        # Colunas verticais sob a flange fixa, não escoras dianteiras em V.
        x = c.x + lado * col["afastamento_x_m"]
        y_apoio = c.y - math.sqrt((r + esp) ** 2 - col["afastamento_x_m"] ** 2)
        meia = 0.5 * col["largura_m"]
        partes.append(objeto(f"coluna_{lado}", caixa_json((x - meia, y_mesa, c.z - 0.019), (x + meia, y_apoio, c.z + 0.019)), branco, centro, liso=False))
        partes.append(objeto(f"sapata_{lado}", caixa_json((x - 0.035, y_mesa, c.z - 0.034), (x + 0.035, y_mesa + 0.006, c.z + 0.034)), aluminio, centro, liso=False))
        partes.append(objeto(f"bracadeira_{lado}", cilindro(0.020, B(x, y_apoio, c.z - 0.024), B(x, y_apoio, c.z + 0.024), 32), aluminio, centro))
        for dx in (-0.025, 0.025):
            partes.append(objeto(f"parafuso_sapata_{lado}_{dx}", cilindro(0.004, B(x + dx, y_mesa + 0.006, c.z), B(x + dx, y_mesa + 0.010, c.z), 6), aco, centro, liso=False))
    ac = vis["acionamento"]
    z_motor = c.z - r - 0.02
    partes.append(objeto("mancal", cilindro(0.058, B(c.x, c.y, z_motor - 0.10), B(c.x, c.y, z_motor + 0.02), 48), aluminio, centro))
    partes.append(objeto("eixo_concentrico", cilindro(0.027, B(c.x, c.y, z_motor), B(c.x, c.y, c.z - 0.29), 32), aco, centro))
    partes.append(objeto("coluna_de_tras", caixa_json((c.x - 0.024, y_mesa, z_motor - 0.10), (c.x + 0.024, c.y - 0.04, z_motor - 0.06)), branco, centro, liso=False))
    frente_motor = z_motor + 0.035
    tras_motor = frente_motor - ac["profundidade_m"]
    ym = y_mesa + 0.075
    partes.append(objeto("motor", cilindro(0.047, B(c.x, ym, tras_motor), B(c.x, ym, frente_motor), 48), aluminio, centro))
    for z in (tras_motor, frente_motor - 0.008):
        partes.append(objeto("tampa_motor", cilindro(0.053, B(c.x, ym, z), B(c.x, ym, z + 0.008), 48), branco, centro))
    for k in range(16):
        a = 2 * math.pi * k / 16
        p = Vector((c.x + 0.048 * math.cos(a), ym + 0.048 * math.sin(a), 0.5 * (tras_motor + frente_motor)))
        partes.append(objeto(f"aleta_motor_{k}", caixa_orientada(p, Quaternion(Z, a), (0.004, 0.0015, 0.5 * ac["profundidade_m"] - 0.014)), aluminio, centro, liso=False))
    partes.append(objeto("pe_motor", caixa_json((c.x - 0.065, y_mesa, tras_motor + 0.015), (c.x + 0.065, y_mesa + 0.027, frente_motor - 0.015)), branco, centro, liso=False))
    # Proteção estreita da transmissão traseira; detalhe externo, sem contato com bolas.
    partes.append(objeto("protecao_transmissao", caixa_json((c.x - 0.065, ym - 0.025, tras_motor - 0.018), (c.x + 0.065, c.y + 0.065, tras_motor - 0.006)), acrilico_peca, centro, liso=False))
    juntar("estrutura", partes, centro)


def exportar(saida):
    os.makedirs(os.path.dirname(saida), exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=saida, export_format="GLB", export_yup=True, export_apply=True)
    print(f"[GLOBO] modelo exportado em {saida}")


def renderizar(caminho, cfg):
    cx, cy, cz = cfg["centro_m"]
    cena = bpy.context.scene
    cena.render.engine = "BLENDER_EEVEE_NEXT" if "BLENDER_EEVEE_NEXT" in {e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items} else "BLENDER_EEVEE"
    cena.render.resolution_x, cena.render.resolution_y = 900, 1300
    mundo = bpy.data.worlds.new("mundo")
    mundo.use_nodes = True
    mundo.node_tree.nodes["Background"].inputs["Color"].default_value = (0.20, 0.42, 0.30, 1.0)
    cena.world = mundo
    alvo = B(cx, cy - 0.22, cz + 0.1)
    cam_dados = bpy.data.cameras.new("camera")
    cam = bpy.data.objects.new("camera", cam_dados)
    cam.location = B(cx - 1.5, cy + 0.25, cz + 2.6)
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


if __name__ == "__main__":
    main()
