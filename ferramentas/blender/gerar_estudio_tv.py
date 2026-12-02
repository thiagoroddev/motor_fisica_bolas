"""Gera a sala compacta de estúdio/palco de TV em glTF 2.0 PBR portátil (`assets/sorteio/estudio_tv.glb`).

Uso, sem janela:
    blender --background --factory-startup --python ferramentas/blender/gerar_estudio_tv.py -- \
        [--saida assets/sorteio/estudio_tv.glb]

Convenção de coordenadas:
- No jogo (glTF Y-up): Y = altura (topo do pódio central em Y = 0,000 m, exatamente sob a base do
  pedestal de `globo_stresa_th.glb`, que ocupa X ∈ [-0,39, 0,39] e Z ∈ [-0,70, 0,33]), +Z = frente
  (câmera), -Z = fundo do palco atrás do globo.
- No Blender (Z-up antes do export_yup=True): (x_bl, y_bl, z_bl) = (x_jogo, -z_jogo, y_jogo).

Arquitetura do palco de entretenimento de TV (sala compacta ~12,2 m de diâmetro, 100% fechada 360°):
- Pódio circular central em 2 degraus sob o globo com anéis de LED embutidos (quente + ciano TV).
- Piso claro-médio polido acetinado com frisos metálicos concêntricos e radiais.
- Grande fundo curvo de show de TV (painel luminoso com textura procedural suave embutida no GLB,
  3 arcos esculturais luminosos, 8 colunas champanhe com tubos lineares de LED e painéis ripados).
- Forro curvo de estúdio com sanca iluminada, treliça circular (box truss) de alumínio, 10 holofotes
  (moving heads / fresnels) apontados para o globo e 4 painéis softbox de teto.
"""

import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SAIDA_PADRAO = os.path.join(RAIZ, "assets", "sorteio", "estudio_tv.glb")

# Centro do pedestal do globo no referencial do jogo: X = 0, Z ≈ -0.184, base em Y = 0.000.
CENTRO_PALCO_Z_JOGO = -0.185
Y_PODIO_TOPO = 0.0
Y_DEGRAU_MEIO = -0.09
Y_PISO = -0.20
RAIO_SALA = 6.10
ALTURA_TETO = 4.10


def jogo_para_bl(x: float, y: float, z: float) -> tuple[float, float, float]:
    """Converte ponto (X, Y_altura, Z_frente) do jogo para (X, Y_fundo, Z_altura) do Blender."""
    return (x, -z, y)


def argumentos() -> str:
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    if "--saida" in args:
        return os.path.abspath(os.path.expanduser(args[args.index("--saida") + 1]))
    return SAIDA_PADRAO


def limpar_cena() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def criar_material(
    nome: str,
    cor: tuple[float, float, float],
    metallic: float = 0.0,
    roughness: float = 0.4,
    coat: float = 0.0,
    coat_roughness: float = 0.1,
    emissive: tuple[float, float, float] | None = None,
    emission_strength: float = 0.0,
) -> bpy.types.Material:
    mat = bpy.data.materials.new(name=nome)
    mat.use_nodes = True
    bsdf = mat.node_tree.nodes["Principled BSDF"]
    bsdf.inputs["Base Color"].default_value = (*cor, 1.0)
    bsdf.inputs["Metallic"].default_value = metallic
    bsdf.inputs["Roughness"].default_value = roughness
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = coat
        bsdf.inputs["Coat Roughness"].default_value = coat_roughness
    if emissive is not None and emission_strength > 0.0:
        bsdf.inputs["Emission Color"].default_value = (*emissive, 1.0)
        bsdf.inputs["Emission Strength"].default_value = emission_strength
    return mat


def criar_textura_painel_tv() -> bpy.types.Image:
    """Cria textura procedural HD (1024×512) de telão LED curvo de palco de entretenimento de TV."""
    w, h = 1024, 512
    img = bpy.data.images.new("painel_tv_led_tex", width=w, height=h, alpha=False)
    pixels = [0.0] * (w * h * 4)
    for y in range(h):
        v = y / (h - 1)  # 0 = base, 1 = topo
        # Micro-linhas horizontais ultrafinas de painel LED broadcast (sem quadriculado grosso)
        scan = 0.975 + 0.025 * math.cos(y * math.pi)
        for x in range(w):
            u = x / (w - 1)
            dx = (u - 0.5) * 2.0
            dy = (v - 0.52) * 2.0
            r_centro = math.hypot(dx * 0.80, dy * 1.15)
            # Halo luminoso central atrás do globo (estúdio claro de TV)
            halo = math.exp(-r_centro * r_centro * 1.35)

            # Faixas luminosas diagonais suaves estilo grafismo de palco de show / sorteio na TV
            f1 = math.exp(-((v - (0.50 + 0.16 * math.sin((u - 0.5) * math.pi * 2.2))) / 0.11) ** 2)
            f2 = math.exp(-((v - (0.36 - 0.12 * math.cos((u - 0.5) * math.pi * 3.0))) / 0.08) ** 2)
            # Feixes verticais sutis de palco ("light curtains") nas laterais do telão
            cortina = (0.5 + 0.5 * math.cos(dx * math.pi * 6.0)) * math.exp(-((abs(dx) - 0.62) / 0.32) ** 2)
            # Vinheta elegante nas extremidades para realçar a profundidade dos arcos
            vinheta = 0.72 + 0.28 * math.exp(-dx * dx * 0.9)

            # Base azul-celeste / safira luminosa + centro pérola claro + toques dourado-champanhe e ciano
            r = (0.20 + 0.44 * halo + 0.14 * f2 + 0.06 * cortina + 0.05 * f1) * vinheta * scan
            g = (0.38 + 0.40 * halo + 0.13 * f1 + 0.10 * f2 + 0.08 * cortina) * vinheta * scan
            b = (0.64 + 0.30 * halo + 0.14 * f1 + 0.05 * f2 + 0.10 * cortina) * vinheta * scan

            idx = (y * w + x) * 4
            pixels[idx] = min(1.0, max(0.0, r))
            pixels[idx + 1] = min(1.0, max(0.0, g))
            pixels[idx + 2] = min(1.0, max(0.0, b))
            pixels[idx + 3] = 1.0
    img.pixels.foreach_set(pixels)
    img.pack()
    return img


def criar_material_painel_tv() -> bpy.types.Material:
    mat = bpy.data.materials.new(name="painel_led_tv")
    mat.use_nodes = True
    nt = mat.node_tree
    bsdf = nt.nodes["Principled BSDF"]
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = criar_textura_painel_tv()
    bsdf.inputs["Metallic"].default_value = 0.05
    bsdf.inputs["Roughness"].default_value = 0.28
    if "Coat Weight" in bsdf.inputs:
        bsdf.inputs["Coat Weight"].default_value = 0.35
        bsdf.inputs["Coat Roughness"].default_value = 0.12
    # Emissão moderada (0.75) para parecer painel LED de TV calibrado sem estourar o acrílico.
    bsdf.inputs["Emission Strength"].default_value = 0.72
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Base Color"])
    nt.links.new(tex.outputs["Color"], bsdf.inputs["Emission Color"])
    return mat


def atribuir_mat(obj: bpy.types.Object, mat: bpy.types.Material) -> None:
    obj.data.materials.clear()
    obj.data.materials.append(mat)


def suavizar(obj: bpy.types.Object, dividir_arestas_graus: float | None = 35.0) -> None:
    for p in obj.data.polygons:
        p.use_smooth = True
    if dividir_arestas_graus is not None:
        mod = obj.modifiers.new(name="EdgeSplit", type="EDGE_SPLIT")
        mod.use_edge_angle = True
        mod.split_angle = math.radians(dividir_arestas_graus)


def recalcular_normais(mesh: bpy.types.Mesh, soldar_costura: bool = False) -> None:
    bm = bmesh.new()
    bm.from_mesh(mesh)
    if soldar_costura:
        bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-4)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()


def cilindro(
    nome: str,
    pos_jogo: tuple[float, float, float],
    raio: float,
    altura: float,
    mat: bpy.types.Material,
    vertices: int = 64,
    rot_bl: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=vertices,
        radius=raio,
        depth=altura,
        location=jogo_para_bl(*pos_jogo),
        rotation=rot_bl,
    )
    o = bpy.context.active_object
    o.name = nome
    atribuir_mat(o, mat)
    suavizar(o, dividir_arestas_graus=35.0)
    return o


def anel_torus(
    nome: str,
    pos_jogo: tuple[float, float, float],
    raio_maior: float,
    raio_menor: float,
    mat: bpy.types.Material,
    seg_maior: int = 72,
    seg_menor: int = 16,
    rot_bl: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_torus_add(
        major_radius=raio_maior,
        minor_radius=raio_menor,
        major_segments=seg_maior,
        minor_segments=seg_menor,
        location=jogo_para_bl(*pos_jogo),
        rotation=rot_bl,
    )
    o = bpy.context.active_object
    o.name = nome
    atribuir_mat(o, mat)
    suavizar(o, dividir_arestas_graus=None)
    return o


def caixa(
    nome: str,
    pos_jogo: tuple[float, float, float],
    dim_jogo: tuple[float, float, float],
    mat: bpy.types.Material,
    rot_bl: tuple[float, float, float] = (0.0, 0.0, 0.0),
) -> bpy.types.Object:
    bpy.ops.mesh.primitive_cube_add(
        size=1.0,
        location=jogo_para_bl(*pos_jogo),
        rotation=rot_bl,
    )
    o = bpy.context.active_object
    o.name = nome
    # Dimensões no Blender: X = dx, Y = dz, Z = dy
    o.scale = (dim_jogo[0], dim_jogo[2], dim_jogo[1])
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    atribuir_mat(o, mat)
    return o


def criar_arco_vertical(
    nome: str,
    centro_z_jogo: float,
    y_base: float,
    raio_x: float,
    raio_y: float,
    largura: float,
    espessura: float,
    mat: bpy.types.Material,
    passos: int = 40,
) -> bpy.types.Object:
    """Cria um arco cenográfico semicircular vertical de palco de TV (em plano XY, centrado em X=0)."""
    mesh = bpy.data.meshes.new(nome)
    obj = bpy.data.objects.new(nome, mesh)
    bpy.context.collection.objects.link(obj)

    verts = []
    faces = []
    meia_e = 0.5 * espessura
    for i in range(passos + 1):
        ang = math.pi * (i / passos)  # 0 (+X) -> π (-X) passando pelo topo (+Y)
        ca, sa = math.cos(ang), math.sin(ang)
        r_in_x, r_out_x = raio_x - 0.5 * largura, raio_x + 0.5 * largura
        r_in_y, r_out_y = raio_y - 0.5 * largura, raio_y + 0.5 * largura
        pts = [
            jogo_para_bl(r_in_x * ca, y_base + r_in_y * sa, centro_z_jogo - meia_e),
            jogo_para_bl(r_out_x * ca, y_base + r_out_y * sa, centro_z_jogo - meia_e),
            jogo_para_bl(r_out_x * ca, y_base + r_out_y * sa, centro_z_jogo + meia_e),
            jogo_para_bl(r_in_x * ca, y_base + r_in_y * sa, centro_z_jogo + meia_e),
        ]
        verts.extend(pts)
        if i > 0:
            b0 = (i - 1) * 4
            b1 = i * 4
            for k in range(4):
                kn = (k + 1) % 4
                faces.append((b0 + k, b0 + kn, b1 + kn, b1 + k))
    # Tampas nas extremidades
    faces.append((0, 3, 2, 1))
    last = passos * 4
    faces.append((last, last + 1, last + 2, last + 3))

    mesh.from_pydata(verts, [], faces)
    recalcular_normais(mesh)
    mesh.update()
    atribuir_mat(obj, mat)
    suavizar(obj, dividir_arestas_graus=35.0)
    return obj


def criar_painel_curvo_tv(
    nome: str,
    raio: float,
    ang_inicio_graus: float,
    ang_fim_graus: float,
    y_min: float,
    y_max: float,
    espessura: float,
    mat: bpy.types.Material,
    passos: int = 48,
) -> bpy.types.Object:
    """Cria painel curvo cilíndrico voltado para dentro da sala (em torno do fundo -Z), com UV [0,1]²."""
    mesh = bpy.data.meshes.new(nome)
    obj = bpy.data.objects.new(nome, mesh)
    bpy.context.collection.objects.link(obj)

    verts = []
    faces = []
    # Face frontal voltada para o centro da sala (raio interno `raio`) + costas (`raio + espessura`).
    for i in range(passos + 1):
        t = i / passos
        ang = math.radians(ang_inicio_graus + (ang_fim_graus - ang_inicio_graus) * t)
        # ang = 0 -> fundo exato (-Z); ang > 0 -> +X; ang < 0 -> -X
        sx, sz = math.sin(ang), -math.cos(ang)
        verts.extend([
            jogo_para_bl(raio * sx, y_min, raio * sz),
            jogo_para_bl(raio * sx, y_max, raio * sz),
            jogo_para_bl((raio + espessura) * sx, y_max, (raio + espessura) * sz),
            jogo_para_bl((raio + espessura) * sx, y_min, (raio + espessura) * sz),
        ])
        if i > 0:
            b0 = (i - 1) * 4
            b1 = i * 4
            # Face interna visível da câmera (b0+0 -> b1+0 -> b1+1 -> b0+1)
            faces.append((b0 + 0, b1 + 0, b1 + 1, b0 + 1))
            # Topo, costas e base
            faces.append((b0 + 1, b1 + 1, b1 + 2, b0 + 2))
            faces.append((b0 + 2, b1 + 2, b1 + 3, b0 + 3))
            faces.append((b0 + 3, b1 + 3, b1 + 0, b0 + 0))

    # Tampas laterais para painéis abertos (< 360°)
    fechado_360 = abs(ang_fim_graus - ang_inicio_graus) >= 359.5
    if not fechado_360:
        faces.append((0, 1, 2, 3))
        last = passos * 4
        faces.append((last, last + 3, last + 2, last + 1))

    mesh.from_pydata(verts, [], faces)
    recalcular_normais(mesh, soldar_costura=fechado_360)
    uv_layer = mesh.uv_layers.new(name="UVMap")
    for poly in mesh.polygons:
        for li in poly.loop_indices:
            vi = mesh.loops[li].vertex_index
            seg = vi // 4
            corner = vi % 4
            u = seg / passos
            v = 1.0 if corner in (1, 2) else 0.0
            uv_layer.data[li].uv = (u, v)
    mesh.update()
    atribuir_mat(obj, mat)
    suavizar(obj, dividir_arestas_graus=35.0)
    return obj


def montar_estudio() -> None:
    # Materiais PBR de estúdio claro de TV (padrão glTF 2.0 + KHR_materials_clearcoat + emissive)
    m_podio_topo = criar_material("podio_resina_clara", (0.86, 0.88, 0.91), metallic=0.05, roughness=0.20, coat=0.80, coat_roughness=0.09)
    m_podio_degrau = criar_material("podio_degrau_claro", (0.68, 0.72, 0.78), metallic=0.10, roughness=0.24, coat=0.65, coat_roughness=0.12)
    m_piso = criar_material("piso_estudio_polido", (0.24, 0.28, 0.35), metallic=0.08, roughness=0.18, coat=0.88, coat_roughness=0.09)
    m_parede = criar_material("parede_estudio_clara", (0.54, 0.59, 0.67), metallic=0.0, roughness=0.58)
    m_ripado = criar_material("painel_ripado_claro", (0.78, 0.80, 0.84), metallic=0.06, roughness=0.38)
    m_teto = criar_material("forro_estudio_claro", (0.68, 0.72, 0.78), metallic=0.0, roughness=0.55)
    m_champanhe = criar_material("metal_champanhe", (0.88, 0.76, 0.52), metallic=0.92, roughness=0.20)
    m_truss = criar_material("aluminio_truss", (0.74, 0.78, 0.83), metallic=0.88, roughness=0.24)
    m_spot_corpo = criar_material("holofote_corpo", (0.09, 0.10, 0.13), metallic=0.52, roughness=0.32)
    m_arco_branco = criar_material("arco_cenografico", (0.88, 0.90, 0.94), metallic=0.08, roughness=0.22, coat=0.65, coat_roughness=0.10)

    # Emissivos calibrados para Bloom sutil no ACES (brilham como estúdio de TV sem estourar)
    m_led_quente = criar_material("led_quente_tv", (1.0, 0.84, 0.54), roughness=0.18, emissive=(1.0, 0.80, 0.44), emission_strength=3.2)
    m_led_ciano = criar_material("led_ciano_tv", (0.36, 0.82, 1.0), roughness=0.18, emissive=(0.24, 0.74, 1.0), emission_strength=3.0)
    m_led_branco = criar_material("led_branco_softbox", (0.98, 0.99, 1.0), roughness=0.15, emissive=(0.98, 0.99, 1.0), emission_strength=3.0)
    m_spot_lente = criar_material("holofote_lente", (1.0, 0.96, 0.88), roughness=0.1, emissive=(1.0, 0.95, 0.84), emission_strength=5.2)
    m_painel_tv = criar_material_painel_tv()

    # 1. PÓDIO CENTRAL EM 2 DEGRAUS (topo exato em Y = 0.000 m sob o pedestal do globo!)
    # Degrau superior: altura 9 cm -> centro em Y = -0.045, topo em Y = 0.000
    cilindro("podio_superior", (0.0, -0.045, CENTRO_PALCO_Z_JOGO), 1.16, 0.09, m_podio_topo, vertices=72)
    anel_torus("podio_friso_metal", (0.0, -0.005, CENTRO_PALCO_Z_JOGO), 1.158, 0.011, m_champanhe)
    anel_torus("podio_led_topo", (0.0, -0.002, CENTRO_PALCO_Z_JOGO), 1.06, 0.009, m_led_quente)
    anel_torus("podio_led_quente", (0.0, -0.072, CENTRO_PALCO_Z_JOGO), 1.168, 0.016, m_led_quente)

    # Degrau intermediário: Y = -0.20 .. -0.09 (altura 11 cm, centro Y = -0.145)
    cilindro("podio_base", (0.0, -0.145, CENTRO_PALCO_Z_JOGO), 1.92, 0.11, m_podio_degrau, vertices=80)
    anel_torus("podio_base_metal", (0.0, -0.093, CENTRO_PALCO_Z_JOGO), 1.918, 0.012, m_champanhe)
    anel_torus("podio_base_led_topo", (0.0, -0.091, CENTRO_PALCO_Z_JOGO), 1.83, 0.010, m_led_ciano)
    anel_torus("podio_base_led_ciano", (0.0, -0.184, CENTRO_PALCO_Z_JOGO), 1.930, 0.017, m_led_ciano)

    # 2. PISO COMPACTO POLIDO DA SALA (~12,2 m de diâmetro) + FRISOS ARQUITETURAIS
    cilindro("piso_estudio", (0.0, Y_PISO - 0.05, 0.0), RAIO_SALA + 0.15, 0.10, m_piso, vertices=96)
    for r_anel in (3.10, 4.55, 5.85):
        anel_torus(f"piso_anel_{r_anel:.2f}", (0.0, Y_PISO + 0.003, 0.0), r_anel, 0.008, m_champanhe, seg_maior=96, seg_menor=10)
    # 8 raios metálicos sutis ligando o pódio às colunas da sala
    for i in range(8):
        ang = math.radians(i * 45.0 + 22.5)
        r_mid = 3.95
        comp = 3.80
        caixa(
            f"piso_raio_{i}",
            (r_mid * math.sin(ang), Y_PISO + 0.002, -r_mid * math.cos(ang)),
            (0.022, 0.004, comp),
            m_truss,
            rot_bl=(0.0, 0.0, -ang),
        )

    # 3. PAREDE FECHADA 360° DA SALA + RODAPÉ LUMINOSO
    criar_painel_curvo_tv(
        "parede_estudio_360",
        raio=RAIO_SALA,
        ang_inicio_graus=-180.0,
        ang_fim_graus=180.0,
        y_min=Y_PISO,
        y_max=ALTURA_TETO + 0.15,
        espessura=0.18,
        mat=m_parede,
        passos=96,
    )
    anel_torus("rodape_led_sala", (0.0, Y_PISO + 0.025, 0.0), RAIO_SALA - 0.04, 0.016, m_led_quente, seg_maior=96, seg_menor=12)

    # 4. PALCO DE SHOW / PAINEL CURVO DE TV ATRÁS DO GLOBO (SEM CIDADE!)
    # Grande painel LED curvo central (-62° a +62°, altura Y = 0.05 .. 3.45 m)
    criar_painel_curvo_tv(
        "painel_led_central",
        raio=5.15,
        ang_inicio_graus=-60.0,
        ang_fim_graus=60.0,
        y_min=0.08,
        y_max=3.42,
        espessura=0.14,
        mat=m_painel_tv,
        passos=48,
    )
    # Moldura superior e inferior do painel LED curvo (acabamento de broadcast TV)
    criar_painel_curvo_tv(
        "painel_led_base",
        raio=5.08,
        ang_inicio_graus=-62.0,
        ang_fim_graus=62.0,
        y_min=Y_PISO,
        y_max=0.08,
        espessura=0.28,
        mat=m_podio_degrau,
        passos=48,
    )
    criar_painel_curvo_tv(
        "painel_led_topo",
        raio=5.08,
        ang_inicio_graus=-62.0,
        ang_fim_graus=62.0,
        y_min=3.42,
        y_max=3.62,
        espessura=0.28,
        mat=m_podio_degrau,
        passos=48,
    )
    # Filetes luminosos emoldurando o painel central
    criar_painel_curvo_tv("painel_led_friso_inf", 5.05, -61.0, 61.0, 0.055, 0.085, 0.04, m_led_ciano, passos=48)
    criar_painel_curvo_tv("painel_led_friso_sup", 5.05, -61.0, 61.0, 3.40, 3.43, 0.04, m_led_quente, passos=48)

    # 3 Arcos cenográficos concêntricos emoldurando o palco de TV (todos 100% à frente do telão R=5.08 m!)
    # Verificação de corda: hypot(rx, z) <= 4.92 < 5.05 m em todos os três arcos (zero penetração).
    criar_arco_vertical("arco_tv_1", -2.75, Y_PISO, 2.40, 3.00, 0.13, 0.12, m_arco_branco)
    criar_arco_vertical("arco_tv_1_led", -2.68, Y_PISO, 2.32, 2.92, 0.030, 0.030, m_led_quente)
    criar_arco_vertical("arco_tv_2", -3.22, Y_PISO, 2.95, 3.42, 0.15, 0.13, m_arco_branco)
    criar_arco_vertical("arco_tv_2_led", -3.15, Y_PISO, 2.86, 3.33, 0.032, 0.032, m_led_ciano)
    criar_arco_vertical("arco_tv_3", -3.55, Y_PISO, 3.42, 3.78, 0.16, 0.14, m_arco_branco)
    criar_arco_vertical("arco_tv_3_led", -3.48, Y_PISO, 3.33, 3.69, 0.032, 0.032, m_led_quente)

    # 6 Barras de LED de piso (uplights de palco) inclinadas para o telão e arcos
    for i, ang_deg in enumerate([-48, -28, -10, 10, 28, 48]):
        ang = math.radians(ang_deg)
        r_up = 4.82
        ux, uz = r_up * math.sin(ang), -r_up * math.cos(ang)
        caixa(
            f"uplight_piso_{i}",
            (ux, Y_PISO + 0.045, uz),
            (0.32, 0.075, 0.12),
            m_spot_corpo,
            rot_bl=(-0.22, 0.0, -ang),
        )
        caixa(
            f"uplight_lente_{i}",
            (ux, Y_PISO + 0.088, uz),
            (0.27, 0.016, 0.075),
            m_led_ciano if i % 2 == 0 else m_led_quente,
            rot_bl=(-0.22, 0.0, -ang),
        )

    # 8 Colunas metálicas champanhe + tubos lineares verticais de LED distribuídas na sala
    for i, ang_deg in enumerate([-150, -110, -74, -40, 40, 74, 110, 150]):
        ang = math.radians(ang_deg)
        r_col = 5.45
        cx, cz = r_col * math.sin(ang), -r_col * math.cos(ang)
        h_col = ALTURA_TETO - Y_PISO
        y_mid = 0.5 * (ALTURA_TETO + Y_PISO)
        cilindro(f"coluna_studio_{i}", (cx, y_mid, cz), 0.10, h_col, m_champanhe, vertices=28)
        # Base e capitel metálico da coluna
        cilindro(f"coluna_base_{i}", (cx, Y_PISO + 0.06, cz), 0.16, 0.12, m_truss, vertices=28)
        cilindro(f"coluna_topo_{i}", (cx, ALTURA_TETO - 0.06, cz), 0.16, 0.12, m_truss, vertices=28)
        # Tubo linear de LED na face interna da coluna voltada para o palco
        r_led = r_col - 0.115
        mat_tubo = m_led_ciano if abs(ang_deg) < 90 else m_led_quente
        cilindro(
            f"coluna_led_{i}",
            (r_led * math.sin(ang), y_mid, -r_led * math.cos(ang)),
            0.018,
            h_col - 0.45,
            mat_tubo,
            vertices=14,
        )

    # Painéis ripados acústicos claros nas laterais (-104°..-80° e +80°..+104°)
    for lado_nome, ang_ini, ang_fim in (("esq", -104, -80), ("dir", 80, 104)):
        for k, ang_deg in enumerate(range(ang_ini, ang_fim + 1, 4)):
            ang = math.radians(ang_deg)
            r_rip = 5.75
            caixa(
                f"ripa_{lado_nome}_{k}",
                (r_rip * math.sin(ang), 1.80, -r_rip * math.cos(ang)),
                (0.09, 3.55, 0.14),
                m_ripado,
                rot_bl=(0.0, 0.0, -ang),
            )

    # 5. FORRO DE ESTÚDIO, SANCA ILUMINADA, TRELIÇA CIRCULAR E HOLOFOTES DE TV
    cilindro("forro_estudio", (0.0, ALTURA_TETO + 0.08, 0.0), RAIO_SALA + 0.15, 0.16, m_teto, vertices=96)
    # Anel de rebaixo arquitetural no forro + sanca luminosa quente
    anel_torus("forro_rebaixo_anel", (0.0, ALTURA_TETO - 0.08, 0.0), 3.65, 0.16, m_arco_branco, seg_maior=72, seg_menor=18)
    anel_torus("forro_sanca_led", (0.0, ALTURA_TETO - 0.17, 0.0), 3.55, 0.025, m_led_quente, seg_maior=72, seg_menor=12)
    anel_torus("forro_sanca_ext", (0.0, ALTURA_TETO - 0.06, 0.0), 5.20, 0.024, m_led_branco, seg_maior=84, seg_menor=12)

    # Treliça circular de iluminação de TV (box truss de alumínio em Y = 3.32 m, raio 2.85 m)
    y_truss = 3.32
    r_truss = 2.85
    anel_torus("truss_anel_sup", (0.0, y_truss + 0.12, CENTRO_PALCO_Z_JOGO), r_truss, 0.026, m_truss, seg_maior=72, seg_menor=12)
    anel_torus("truss_anel_inf", (0.0, y_truss - 0.12, CENTRO_PALCO_Z_JOGO), r_truss, 0.026, m_truss, seg_maior=72, seg_menor=12)
    anel_torus("truss_anel_ext", (0.0, y_truss, CENTRO_PALCO_Z_JOGO), r_truss + 0.13, 0.022, m_truss, seg_maior=72, seg_menor=12)
    # Montantes verticais da box truss (aspecto real de treliça de palco de TV)
    for i in range(24):
        ang = math.radians(i * 15.0)
        mx = r_truss * math.sin(ang)
        mz = CENTRO_PALCO_Z_JOGO - r_truss * math.cos(ang)
        cilindro(f"truss_montante_{i}", (mx, y_truss, mz), 0.012, 0.24, m_truss, vertices=8)
    # Tirantes prendendo a treliça ao teto
    for i in range(6):
        ang = math.radians(i * 60.0 + 30.0)
        hx = r_truss * math.sin(ang)
        hz = CENTRO_PALCO_Z_JOGO - r_truss * math.cos(ang)
        cilindro(f"truss_tirante_{i}", (hx, 0.5 * (y_truss + ALTURA_TETO), hz), 0.018, ALTURA_TETO - y_truss, m_truss, vertices=12)

    # 10 Holofotes (Fresnels / Moving Heads de estúdio) montados na treliça apontando para o globo
    alvo_bl = Vector(jogo_para_bl(0.0, 1.25, 0.0))
    for i in range(10):
        ang = math.radians(i * 36.0 + 18.0)
        sx = r_truss * math.sin(ang)
        sz = CENTRO_PALCO_Z_JOGO - r_truss * math.cos(ang)
        sy = y_truss - 0.24
        pos_bl = Vector(jogo_para_bl(sx, sy, sz))
        direcao = (alvo_bl - pos_bl).normalized()
        rot_q = direcao.to_track_quat("Z", "Y")
        rot_e = rot_q.to_euler()
        # Corpo cilíndrico do holofote
        cilindro(f"holofote_corpo_{i}", (sx, sy, sz), 0.085, 0.22, m_spot_corpo, vertices=18, rot_bl=tuple(rot_e))
        # Lente emissiva na ponta voltada ao globo
        lente_pos = pos_bl + direcao * 0.115
        bpy.ops.mesh.primitive_cylinder_add(
            vertices=18,
            radius=0.068,
            depth=0.02,
            location=lente_pos,
            rotation=tuple(rot_e),
        )
        lente = bpy.context.active_object
        lente.name = f"holofote_lente_{i}"
        atribuir_mat(lente, m_spot_lente)

    # 4 Softboxes retangulares de estúdio penduradas no teto ao redor do globo
    for i, (px, pz) in enumerate([(-1.75, 1.45), (1.75, 1.45), (-1.85, -1.55), (1.85, -1.55)]):
        sy = ALTURA_TETO - 0.30
        pos_bl = Vector(jogo_para_bl(px, sy, pz))
        direcao = (alvo_bl - pos_bl).normalized()
        rot_e = direcao.to_track_quat("-Z", "Y").to_euler()
        caixa(f"softbox_caixa_{i}", (px, sy, pz), (1.10, 0.08, 0.58), m_spot_corpo, rot_bl=tuple(rot_e))
        # Face difusora emissiva voltada para o palco
        face_pos = pos_bl + direcao * 0.045
        bpy.ops.mesh.primitive_cube_add(size=1.0, location=face_pos, rotation=tuple(rot_e))
        dif = bpy.context.active_object
        dif.name = f"softbox_luz_{i}"
        dif.scale = (1.02, 0.50, 0.015)
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        atribuir_mat(dif, m_led_branco)

    # 6. MINI CÂMERA BROADCAST PTZ SOBRE O TAMPO DA MESA (Y_mesa = 0.6930 m), MIRANDO A CALHA/CATRACA
    # A cabeça (`cam_mesa_cabeca`) é um nó articulado com frente local em +Y_bl (-Z_bevy = looking_at)
    # para girar fisicamente no Bevy em sincronia exata com o rastreio ao vivo da CAM 2!
    m_cam_lente = criar_material("cam_mesa_vidro", (0.04, 0.06, 0.11), metallic=0.15, roughness=0.06, coat=1.0, coat_roughness=0.03)
    m_cam_tally = criar_material("cam_mesa_tally_led", (1.0, 0.12, 0.10), roughness=0.15, emissive=(1.0, 0.10, 0.08), emission_strength=4.0)

    y_mesa = 0.6930
    cam_x, cam_z = 0.235, 0.300
    cam_y = y_mesa + 0.072  # 0.765 m (pivô PTZ da cabeça da mini câmera)
    alvo_calha_bl = Vector(jogo_para_bl(0.001, 0.736, 0.300))
    pos_cam_bl = Vector(jogo_para_bl(cam_x, cam_y, cam_z))
    dir_cam = (alvo_calha_bl - pos_cam_bl).normalized()
    # +Y local no Blender vira -Z no glTF Y-up (exata convenção de `Transform::looking_at` no Bevy)
    rot_cabeca_padrao = dir_cam.to_track_quat("Y", "Z").to_euler()

    # Base fixa circular rente ao tampo + haste vertical + junta esférica PTZ
    cilindro("cam_mesa_base", (cam_x, y_mesa + 0.004, cam_z), 0.028, 0.008, m_truss, vertices=28)
    cilindro("cam_mesa_haste", (cam_x, y_mesa + 0.036, cam_z), 0.007, 0.058, m_truss, vertices=18)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=16, ring_count=10, radius=0.011, location=jogo_para_bl(cam_x, y_mesa + 0.062, cam_z))
    junta = bpy.context.active_object
    junta.name = "cam_mesa_pivo"
    atribuir_mat(junta, m_champanhe)
    suavizar(junta, dividir_arestas_graus=None)

    # Nó articulado pai da cabeça da mini câmera (`cam_mesa_cabeca`)
    cabeca = bpy.data.objects.new("cam_mesa_cabeca", None)
    bpy.context.collection.objects.link(cabeca)
    cabeca.location = pos_cam_bl
    cabeca.rotation_euler = rot_cabeca_padrao

    def anexar_a_cabeca(obj: bpy.types.Object) -> None:
        obj.parent = cabeca

    # Corpo compacto da mini câmera (frente em +Y_local, topo em +Z_local)
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=(0.0, 0.0, 0.0))
    corpo_cam = bpy.context.active_object
    corpo_cam.name = "cam_mesa_corpo"
    corpo_cam.scale = (0.044, 0.066, 0.042)
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    atribuir_mat(corpo_cam, m_spot_corpo)
    anexar_a_cabeca(corpo_cam)

    # Barril da objetiva + anel champanhe de foco + vidro frontal (eixo ao longo de +Y_local)
    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.017, depth=0.026, location=(0.0, 0.044, 0.0), rotation=(math.pi * 0.5, 0.0, 0.0))
    barril = bpy.context.active_object
    barril.name = "cam_mesa_lente_barril"
    atribuir_mat(barril, m_spot_corpo)
    suavizar(barril, dividir_arestas_graus=35.0)
    anexar_a_cabeca(barril)

    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.0185, depth=0.005, location=(0.0, 0.048, 0.0), rotation=(math.pi * 0.5, 0.0, 0.0))
    anel_foco = bpy.context.active_object
    anel_foco.name = "cam_mesa_anel_foco"
    atribuir_mat(anel_foco, m_champanhe)
    suavizar(anel_foco, dividir_arestas_graus=35.0)
    anexar_a_cabeca(anel_foco)

    bpy.ops.mesh.primitive_cylinder_add(vertices=24, radius=0.014, depth=0.004, location=(0.0, 0.056, 0.0), rotation=(math.pi * 0.5, 0.0, 0.0))
    vidro = bpy.context.active_object
    vidro.name = "cam_mesa_vidro"
    atribuir_mat(vidro, m_cam_lente)
    suavizar(vidro, dividir_arestas_graus=35.0)
    anexar_a_cabeca(vidro)

    # LED vermelho "ON AIR" (tally light) no topo da cabeça da mini câmera (+Z_local)
    bpy.ops.mesh.primitive_cylinder_add(vertices=14, radius=0.0045, depth=0.007, location=(0.0, 0.0, 0.0245))
    tally = bpy.context.active_object
    tally.name = "cam_mesa_tally"
    atribuir_mat(tally, m_cam_tally)
    suavizar(tally, dividir_arestas_graus=35.0)
    anexar_a_cabeca(tally)


def main() -> None:
    saida = argumentos()
    limpar_cena()
    montar_estudio()

    total_objs = len(bpy.data.objects)
    total_faces = sum(len(o.data.polygons) for o in bpy.data.objects if o.type == "MESH")
    os.makedirs(os.path.dirname(saida), exist_ok=True)
    bpy.ops.export_scene.gltf(
        filepath=saida,
        export_format="GLB",
        export_yup=True,
        export_apply=True,
    )
    tam_kb = os.path.getsize(saida) / 1024.0
    print(f"[ESTUDIO] Exportado {saida} ({total_objs} objetos, {total_faces} faces, {tam_kb:.1f} KB)")


if __name__ == "__main__":
    main()
