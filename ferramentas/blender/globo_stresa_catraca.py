"""Gera o terceiro globo: o globo ativo com a catraca rotativa no lugar da poltrona antiga.

Uso, sem janela:
    blender --background --factory-startup --python ferramentas/blender/globo_stresa_catraca.py -- \
        [--render caminho.png] [--blend caminho.blend]

Parte de assets/sorteio/globo_stresa.glb (não o altera), tira o nó "catraca" e, do nó "estrutura",
o berço em Y, os mancais, o eixo e o suporte em U da poltrona antiga. No lugar entram as peças de
assets/sorteio/catraca_globo.glb, gerado pelo projeto 3D/catraca-globo (catraca.py e
blender_montar.py). Grava assets/sorteio/globo_stresa_catraca.glb e, com --blend, a mesma cena
como .blend para editar, com as peças do globo e as da catraca em coleções separadas.

Os dois GLB usam as coordenadas do mundo do jogo. O nó da catraca nova vira "catraca_rotativa",
para o modo --sorteio girá-lo com o ângulo dela (GIRO_CATRACA_ROTATIVA em src/sorteio/mod.rs),
sem mexer na catraca antiga.
"""

import math
import os
import sys

import bmesh
import bpy
from mathutils import Vector

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
SORTEIO = os.path.join(RAIZ, "assets", "sorteio")
CENTRO_Y = 1.295  # y do centro do globo no mundo (globo_stresa.json)

# Peças da poltrona antiga dentro de "estrutura": todas abaixo do centro do globo, perto do
# plano da divisão (z = -58 mm) ou do eixo antigo (z = 42 mm). O motor e a transmissão ficam
# atrás (z < -0,33 m) e as alças em z <= -0,099 m, fora da faixa.
Z_ANTIGAS = (-0.095, 0.075)


def argumentos():
    args = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    caminhos = {"--render": None, "--blend": None}
    for chave, valor in zip(args[::2], args[1::2]):
        if chave not in caminhos:
            raise SystemExit(f"argumento desconhecido: {chave}")
        caminhos[chave] = os.path.abspath(os.path.expanduser(valor))
    return caminhos["--render"], caminhos["--blend"]


def salvar_blend(caminho, globo, novas):
    """Salva a cena montada, com uma coleção para o globo e outra para a catraca, em mm."""
    cena = bpy.context.scene
    for nome, objetos in (("globo", globo.values()), ("catraca_rotativa", novas.values())):
        colecao = bpy.data.collections.new(nome)
        cena.collection.children.link(colecao)
        for o in objetos:
            for c in list(o.users_collection):
                c.objects.unlink(o)
            colecao.objects.link(o)
    cena.unit_settings.system = "METRIC"
    cena.unit_settings.length_unit = "MILLIMETERS"
    bpy.ops.wm.save_as_mainfile(filepath=caminho)
    print(f"[GLOBO 3] cena salva em {caminho}")


def importar(arquivo):
    antes = set(bpy.data.objects)
    bpy.ops.import_scene.gltf(filepath=os.path.join(SORTEIO, arquivo))
    return [o for o in bpy.data.objects if o not in antes]


def tirar_poltrona_antiga(estrutura):
    """Apaga os pedaços de "estrutura" que eram o suporte da poltrona antiga."""
    # Só ela em edição: com outros objetos selecionados, o delete apagaria as faces deles também.
    bpy.ops.object.select_all(action="DESELECT")
    estrutura.select_set(True)
    bpy.context.view_layer.objects.active = estrutura
    bpy.ops.object.mode_set(mode="EDIT")
    bm = bmesh.from_edit_mesh(estrutura.data)
    mundo = estrutura.matrix_world
    # Pedaços ligados por vértices na mesma posição (o glTF separa os vértices das quinas).
    pai = list(range(len(bm.verts)))

    def raiz(i):
        while pai[i] != i:
            pai[i] = pai[pai[i]]
            i = pai[i]
        return i

    por_posicao = {}
    for v in bm.verts:
        chave = tuple(round(c, 6) for c in v.co)
        if chave in por_posicao:
            pai[raiz(v.index)] = raiz(por_posicao[chave])
        else:
            por_posicao[chave] = v.index
    for e in bm.edges:
        a, b = e.verts
        pai[raiz(a.index)] = raiz(b.index)

    pedacos = {}
    for v in bm.verts:
        p = mundo @ v.co
        mn, mx = pedacos.setdefault(raiz(v.index), ([math.inf] * 3, [-math.inf] * 3))
        for k in range(3):
            mn[k], mx[k] = min(mn[k], p[k]), max(mx[k], p[k])
    apagar = set()
    for r, (mn, mx) in pedacos.items():
        x, y_blender, z_blender = ((a + b) / 2 for a, b in zip(mn, mx))
        z_jogo, y_rel = -y_blender, z_blender - CENTRO_Y
        if y_rel < 0 and abs(x) < 0.45 and Z_ANTIGAS[0] <= z_jogo <= Z_ANTIGAS[1]:
            apagar.add(r)
    for f in bm.faces:
        f.select_set(raiz(f.verts[0].index) in apagar)
    bmesh.update_edit_mesh(estrutura.data)
    bpy.ops.mesh.delete(type="FACE")
    bpy.ops.object.mode_set(mode="OBJECT")
    print(f"[GLOBO 3] estrutura: {len(apagar)} de {len(pedacos)} pedaços da poltrona antiga apagados")


def renderizar(caminho):
    cena = bpy.context.scene
    cena.render.engine = "BLENDER_WORKBENCH"
    cena.render.resolution_x, cena.render.resolution_y = 1200, 1200
    sh = cena.display.shading
    sh.light, sh.color_type, sh.show_object_outline = "STUDIO", "MATERIAL", True
    sh.background_type, sh.background_color = "VIEWPORT", (0.86, 0.88, 0.91)
    for m in bpy.data.materials:
        if m.node_tree and (p := m.node_tree.nodes.get("Principled BSDF")):
            cor = p.inputs["Base Color"].default_value
            m.diffuse_color = (cor[0], cor[1], cor[2], max(0.25, p.inputs["Alpha"].default_value))
    dados = bpy.data.cameras.new("camera")
    dados.lens = 45
    cam = bpy.data.objects.new("camera", dados)
    cena.collection.objects.link(cam)
    alvo = Vector((0.0, -0.10, 0.85))
    cam.location = alvo + Vector((0.75, -1.25, 0.30))
    cam.rotation_euler = (alvo - cam.location).to_track_quat("-Z", "Y").to_euler()
    cena.camera = cam
    cena.render.filepath = caminho
    bpy.ops.render.render(write_still=True)
    print(f"[GLOBO 3] render salvo em {caminho}")


def main():
    render, blend = argumentos()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    globo = {o.name: o for o in importar("globo_stresa.glb")}
    bpy.data.objects.remove(globo.pop("catraca"))
    tirar_poltrona_antiga(globo["estrutura"])
    novas = {o.name: o for o in importar("catraca_globo.glb")}
    novas["catraca"].name = "catraca_rotativa"
    saida = os.path.join(SORTEIO, "globo_stresa_catraca.glb")
    bpy.ops.export_scene.gltf(filepath=saida, export_format="GLB", export_yup=True, export_apply=True)
    print(f"[GLOBO 3] modelo exportado em {saida}")
    if blend:
        salvar_blend(blend, globo, novas)
    if render:
        renderizar(render)


main()
