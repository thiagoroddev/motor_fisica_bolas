# E11 · importador do Unreal 5.9 (TASK-SPIKE-028).
#
# Roda dentro do editor, sem janela:
#   UnrealEditor-Cmd projeto/E11Unreal.uproject -run=pythonscript -script=ferramentas/importar.py -- <pasta_cena>
#
# Importa os assets canônicos copiados pelo preparar.mjs (GLB e HDR; o áudio entra na onda 3) para /Game/Gerado pelo Interchange.
# Os .uasset gerados ficam fora do git: a fonte é o GLB em assets/sorteio/, refeito pelo gerador do Blender.
import json
import os
import struct
import sys
import time

import unreal

DESTINO = "/Game/Gerado"


def argumentos():
    """Pasta da cena passada depois de '--' na linha de comando do editor."""
    tokens = [t for t in sys.argv[1:] if not t.startswith("-")]
    if not tokens:
        raise SystemExit("uso: importar.py <pasta_cena>")
    return os.path.abspath(tokens[0])


def pipeline_sem_assar():
    """Pipeline padrão do Interchange com bBakeMeshes = false: cada malha fica no espaço local do nó.

    Com o padrão (true), a transformação do nó vai para os vértices e a peça perde o pivô; a roda de pás,
    o agitador e a catraca giram em volta do próprio nó (globo_nos.json, gerado pelo preparar.mjs).

    Sem Nanite (bBuildNanite, padrão true): os materiais do glTF não têm a flag de uso Nanite e o jogo
    trocaria 42 deles pelo material padrão; o acrílico translúcido nem roda em Nanite. Nanite não está no
    conjunto comum das engines, fica como exclusivo candidato.
    """
    pipeline = unreal.InterchangeGenericAssetsPipeline()
    pipeline.get_editor_property("common_meshes_properties").set_editor_property("bake_meshes", False)
    pipeline.get_editor_property("mesh_pipeline").set_editor_property("build_nanite", False)
    # A detecção de mapa de normais pelo conteúdo (bDetectNormalMapTexture) toma o gradiente azul do telão
    # (painel_tv_led_tex) por normal map: TC_NORMALMAP sem sRGB perde o azul e o telão sai verde.
    texturas = pipeline.get_editor_property("material_pipeline").get_editor_property("texture_pipeline")
    texturas.set_editor_property("detect_normal_map_texture", False)
    pilha = unreal.InterchangePipelineStackOverride()
    pilha.add_pipeline(pipeline)
    # A pilha substituta perde o pipeline glTF da pilha padrão; sem ele cada material vira um UMaterial com
    # grafo próprio (um shader por material, sem os parâmetros BaseColorFactor & cia. que o tema da cena usa).
    # Com ele, cada material vira instância da biblioteca glTF do Interchange (MI_Default_*, MI_ClearCoat_*).
    pilha.add_pipeline(unreal.InterchangeGLTFPipeline())
    return pilha


def importar(arquivo, subpasta, opcoes=None):
    tarefa = unreal.AssetImportTask()
    if opcoes is not None:
        tarefa.options = opcoes
    tarefa.filename = arquivo
    tarefa.destination_path = f"{DESTINO}/{subpasta}"
    tarefa.automated = True
    tarefa.replace_existing = True
    tarefa.save = True
    inicio = time.monotonic()
    unreal.AssetToolsHelpers.get_asset_tools().import_asset_tasks([tarefa])
    caminhos = list(tarefa.imported_object_paths)
    print(f"E11 importar: {os.path.basename(arquivo)} -> {len(caminhos)} assets em {time.monotonic() - inicio:.1f} s")
    if not caminhos:
        raise SystemExit(f"falhou: {arquivo}")
    return caminhos


def malhas_do_glb(arquivo):
    """Nomes das malhas do glTF, na ordem do arquivo (lidos do bloco JSON do GLB)."""
    with open(arquivo, "rb") as f:
        _, _, _, tamanho, _ = struct.unpack("<4sII I4s", f.read(20))
        gltf = json.loads(f.read(tamanho))
    return [m.get("name", f"malha_{i}") for i, m in enumerate(gltf.get("meshes", []))]


def mapa_de_malhas(arquivo, subpasta, caminhos):
    """Malha do glTF -> StaticMesh importada.

    O Interchange dá ao asset o nome da malha com '.' trocado por '_' e, quando o nome já existe na pasta
    (um material com o mesmo nome, por exemplo), acrescenta um sufixo numérico. Em vez de o C++ adivinhar,
    o mapa é conferido aqui contra o que foi de fato importado.
    """
    estaticas = {}
    for caminho in caminhos:
        asset = unreal.load_asset(caminho)
        if isinstance(asset, unreal.StaticMesh):
            estaticas[asset.get_name()] = asset.get_path_name()
    mapa, faltam = {}, []
    for nome in malhas_do_glb(arquivo):
        base = nome.replace(".", "_")
        achado = next((estaticas[c] for c in [base] + [f"{base}{i}" for i in range(1, 10)] if c in estaticas), None)
        if achado is None:
            faltam.append(nome)
        else:
            mapa[nome] = achado
    if faltam:
        raise SystemExit(f"{subpasta}: malhas sem asset: {faltam}")
    return mapa


def importar_glifos(arquivo):
    """Atlas SDF dos números: dado linear (sem sRGB), sem compressão, sem mipmap, bilinear e preso na borda."""
    textura = unreal.load_asset(importar(arquivo, "Bola")[0])
    textura.set_editor_property("srgb", False)
    textura.set_editor_property("compression_settings", unreal.TextureCompressionSettings.TC_VECTOR_DISPLACEMENTMAP)
    textura.set_editor_property("mip_gen_settings", unreal.TextureMipGenSettings.TMGS_NO_MIPMAPS)
    textura.set_editor_property("filter", unreal.TextureFilter.TF_BILINEAR)
    textura.set_editor_property("address_x", unreal.TextureAddress.TA_CLAMP)
    textura.set_editor_property("address_y", unreal.TextureAddress.TA_CLAMP)
    unreal.EditorAssetLibrary.save_loaded_asset(textura)
    return textura


def criar_material_bola(glifos):
    """M_BolaSDF: a cor da bola vem do BolaSDF.ush (nó Custom); cor e número de cada bola vêm do
    PerInstanceCustomData do UInstancedStaticMeshComponent (0..2 = r, g, b sRGB; 3 = número)."""
    caminho = "/Game/Gerado/Bola/M_BolaSDF"
    if unreal.EditorAssetLibrary.does_asset_exist(caminho):
        unreal.EditorAssetLibrary.delete_asset(caminho)
    ferramentas = unreal.AssetToolsHelpers.get_asset_tools()
    mat = ferramentas.create_asset("M_BolaSDF", "/Game/Gerado/Bola", unreal.Material, unreal.MaterialFactoryNew())
    mat.set_editor_property("used_with_instanced_static_meshes", True)
    mel = unreal.MaterialEditingLibrary
    no = lambda classe, x, y: mel.create_material_expression(mat, classe, x, y)

    custom = no(unreal.MaterialExpressionCustom, -300, 0)
    custom.set_editor_property("description", "E11CorDaBola")
    custom.set_editor_property("code", "return E11CorDaBola(PosLocal, Dado, Glifos, GlifosSampler);")
    custom.set_editor_property("output_type", unreal.CustomMaterialOutputType.CMOT_FLOAT3)
    custom.set_editor_property("include_file_paths", ["/E11/BolaSDF.ush"])
    entradas = []
    for nome in ("PosLocal", "Dado", "Glifos"):
        e = unreal.CustomInput()
        e.set_editor_property("input_name", nome)
        entradas.append(e)
    custom.set_editor_property("inputs", entradas)

    pos = no(unreal.MaterialExpressionLocalPosition, -700, -100)
    rgb = no(unreal.MaterialExpressionPerInstanceCustomData3Vector, -900, 0)
    rgb.set_editor_property("data_index", 0)
    numero = no(unreal.MaterialExpressionPerInstanceCustomData, -900, 120)
    numero.set_editor_property("data_index", 3)
    dado = no(unreal.MaterialExpressionAppendVector, -700, 40)
    mel.connect_material_expressions(rgb, "", dado, "A")
    mel.connect_material_expressions(numero, "", dado, "B")
    atlas = no(unreal.MaterialExpressionTextureObject, -700, 200)
    atlas.set_editor_property("texture", glifos)
    mel.connect_material_expressions(pos, "", custom, "PosLocal")
    mel.connect_material_expressions(dado, "", custom, "Dado")
    mel.connect_material_expressions(atlas, "", custom, "Glifos")
    mel.connect_material_property(custom, "", unreal.MaterialProperty.MP_BASE_COLOR)

    # bola.json -> material.bevy: rugosidade 0,74; reflectância 0,22 -> F0 = 0,16 * 0,22^2 = 0,0077.
    # No Unreal, F0 = 0,08 * Specular, então Specular = 0,0968.
    for valor, propriedade, y in ((0.74, unreal.MaterialProperty.MP_ROUGHNESS, 300),
                                  (0.0968, unreal.MaterialProperty.MP_SPECULAR, 380),
                                  (0.0, unreal.MaterialProperty.MP_METALLIC, 460)):
        c = no(unreal.MaterialExpressionConstant, -300, y)
        c.set_editor_property("r", valor)
        mel.connect_material_property(c, "", propriedade)
    mel.recompile_material(mat)
    unreal.EditorAssetLibrary.save_loaded_asset(mat)
    return mat


def criar_material_tela_tv():
    """M_TelaTV: a tela da TV da mesa, sem luz (o unlit do Bevy). A textura (a tela 2D ou a CAM 2) e o ganho
    entram por material dinâmico no C++; o ganho já desconta a exposição física da cena."""
    caminho = "/Game/Gerado/Globo/M_TelaTV"
    if unreal.EditorAssetLibrary.does_asset_exist(caminho):
        unreal.EditorAssetLibrary.delete_asset(caminho)
    ferramentas = unreal.AssetToolsHelpers.get_asset_tools()
    mat = ferramentas.create_asset("M_TelaTV", "/Game/Gerado/Globo", unreal.Material, unreal.MaterialFactoryNew())
    mat.set_editor_property("shading_model", unreal.MaterialShadingModel.MSM_UNLIT)
    mel = unreal.MaterialEditingLibrary
    tela = mel.create_material_expression(mat, unreal.MaterialExpressionTextureSampleParameter2D, -600, 0)
    tela.set_editor_property("parameter_name", "Tela")
    tela.set_editor_property("texture", unreal.EditorAssetLibrary.load_asset("/Engine/EngineResources/Black.Black"))
    ganho = mel.create_material_expression(mat, unreal.MaterialExpressionScalarParameter, -600, 250)
    ganho.set_editor_property("parameter_name", "Ganho")
    ganho.set_editor_property("default_value", 1.0)
    vezes = mel.create_material_expression(mat, unreal.MaterialExpressionMultiply, -250, 100)
    mel.connect_material_expressions(tela, "RGB", vezes, "A")
    mel.connect_material_expressions(ganho, "", vezes, "B")
    mel.connect_material_property(vezes, "", unreal.MaterialProperty.MP_EMISSIVE_COLOR)
    mel.recompile_material(mat)
    unreal.EditorAssetLibrary.save_loaded_asset(mat)
    return mat


def main():
    cena = argumentos()
    dados = os.path.join(unreal.Paths.convert_relative_path_to_full(unreal.Paths.project_content_dir()), "E11Dados")
    os.makedirs(dados, exist_ok=True)
    contagem = {}
    for glb, subpasta, saida in (("globo.glb", "Globo", "globo_malhas.json"), ("estudio.glb", "Estudio", "estudio_malhas.json")):
        caminhos = importar(os.path.join(cena, glb), subpasta, pipeline_sem_assar())
        mapa = mapa_de_malhas(os.path.join(cena, glb), subpasta, caminhos)
        with open(os.path.join(dados, saida), "w", encoding="utf-8") as f:
            json.dump(mapa, f, ensure_ascii=False, indent=0)
        contagem[subpasta.lower()] = len(caminhos)
        contagem[f"{subpasta.lower()}_malhas"] = len(mapa)
    # HDR equirretangular: o Unreal importa .hdr como UTextureCube, a fonte do SkyLight (chave ibl).
    contagem["ibl"] = len(importar(os.path.join(cena, "estudio_tv_ibl.hdr"), "Ibl"))
    # A esfera da bola (UV 40 × 24, a mesma da Unity), o atlas dos números e o material instanciado.
    contagem["esfera"] = len(importar(os.path.join(cena, "esfera_bola.obj"), "Bola", pipeline_sem_assar()))
    criar_material_bola(importar_glifos(os.path.join(cena, "glifos_sdf.png")))
    criar_material_tela_tv()
    # Trilha e efeitos do sorteio (assets/sorteio/audio): o SoundFactory do 5.9 lê OGG direto.
    contagem["audio"] = sum(len(importar(os.path.join(cena, "audio", f), "Audio"))
                            for f in ("trilha_sorteio.ogg", "sfx_inicio.ogg", "sfx_captura.ogg", "sfx_conclusao.ogg"))
    # O UnrealEditor-Cmd sai com 1 quando algum erro foi logado, inclusive os avisos do próprio glTF do
    # Interchange (MF_ClearCoat_Body sem AlphaMode). O preparar.mjs confere este marcador, não o código de saída.
    with open(os.path.join(cena, "importado.json"), "w", encoding="utf-8") as f:
        json.dump({"quando": time.time(), "assets": contagem}, f)
    print(f"E11 importar: concluído {contagem}")


main()
