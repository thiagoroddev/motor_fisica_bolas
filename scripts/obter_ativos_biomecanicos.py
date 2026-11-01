#!/usr/bin/env python3
"""
Script de download e conversão de ativos biomecânicos abertos do ecossistema MuJoCo/OpenSim.
Baixa as malhas de ossos anatômicos reais (Tíbia, Fíbula, Tálus, Pé/Calcâneo e Dedos/MTP)
do repositório oficial MyoHub/myo_sim (Apache 2.0) e as converte em arquivos .glb otimizados
para o Bevy Engine utilizando o Blender 5.2 instalado no sistema.
"""

import os
import sys
import urllib.request
import subprocess
import tempfile

BASE_URL = "https://raw.githubusercontent.com/MyoHub/myo_sim/main/myo_sim/models/meshes"
MESH_FILES = [
    ("r_tibia.stl", "tibia.glb"),
    ("r_fibula.stl", "fibula.glb"),
    ("r_talus.stl", "talus.glb"),
    ("r_foot.stl", "foot.glb"),
    ("r_bofoot.stl", "toes.glb"),
]

TARGET_DIR = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "assets", "models", "biomecanica"))

def download_file(url, dest_path):
    print(f"Baixando: {url} -> {dest_path}")
    req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
    with urllib.request.urlopen(req, timeout=15) as resp:
        data = resp.read()
        with open(dest_path, "wb") as f:
            f.write(data)
    print(f"Concluído: {os.path.getsize(dest_path)} bytes.")

def convert_stl_to_glb(stl_path, glb_path):
    blender_script = f"""
import bpy

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.wm.stl_import(filepath=r'{stl_path}')

# Adiciona material PBR ósseo
mat = bpy.data.materials.new(name="OssoAnatomico")
mat.use_nodes = True
bsdf = mat.node_tree.nodes.get("Principled BSDF")
if bsdf:
    # Marfim anatômico
    bsdf.inputs['Base Color'].default_value = (0.88, 0.85, 0.78, 1.0)
    bsdf.inputs['Roughness'].default_value = 0.45

for obj in bpy.context.selected_objects:
    if obj.type == 'MESH':
        obj.data.materials.append(mat)

bpy.ops.export_scene.gltf(
    filepath=r'{glb_path}',
    export_format='GLB',
    use_selection=True,
    export_apply=True
)
print("GLB exportado com sucesso:", r'{glb_path}')
"""
    with tempfile.NamedTemporaryFile("w", suffix=".py", delete=False) as f:
        f.write(blender_script)
        script_file = f.name

    try:
        res = subprocess.run(
            ["/snap/bin/blender", "-b", "-P", script_file],
            capture_output=True,
            text=True,
            check=True
        )
    except subprocess.CalledProcessError as e:
        print(f"Erro ao converter {stl_path}: {e.stderr}")
        raise
    finally:
        if os.path.exists(script_file):
            os.unlink(script_file)

def main():
    os.makedirs(TARGET_DIR, exist_ok=True)
    temp_dir = tempfile.mkdtemp()
    
    print(f"Diretório de destino: {TARGET_DIR}")
    for stl_name, glb_name in MESH_FILES:
        url = f"{BASE_URL}/{stl_name}"
        stl_path = os.path.join(temp_dir, stl_name)
        glb_path = os.path.join(TARGET_DIR, glb_name)
        
        download_file(url, stl_path)
        print(f"Convertendo {stl_name} para {glb_name} via Blender headless...")
        convert_stl_to_glb(stl_path, glb_path)
        print(f"✓ Pronto: {glb_path} ({os.path.getsize(glb_path)} bytes)")

    print("\nTodos os ativos biomecânicos MuJoCo foram obtidos e convertidos com sucesso!")

if __name__ == "__main__":
    main()
