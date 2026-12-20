# Benchmark de engines (E11 · F2a, TASK-SPIKE-012; contrato v2 desde a TASK-SPIKE-019): a cena da Godot.
#
# Monta a cena do contrato do E2 (cena.json, globo.glb, estudio.glb, bola v1), toca o sorteio que a
# física do núcleo calcula numa thread (extensão fisica_godot → nucleo_nativo) e liga o painel de gráficos
# (benchmark/contrato/painel.json, v2) e a medida (Espaço/R).
#
# Argumentos (depois de --): --preset=minima|media|alta, --efeitos=chave:valor,..., --oraculo,
#   --janela=LxA e --escala-ui=<f> (diagnóstico do leiaute), --vsync=0 (sem o teto da taxa do monitor; o registro diz qual valeu), --camera=0..2, --exposicao=<fator>, --emissivo=<fator>, --branco=<w> (diagnóstico da calibração), --captura=<arquivo.png> --em=<s> (diagnóstico: salva a tela em <s> s de sorteio e sai),
#   --servidor=<url> (troca o servidor de medidas do servidor.txt), --medir (diagnóstico: começa a rodada
#   sozinho e sai ao fim dela; com o servidor no ar, a rodada vai para benchmark/resultados/)
#
# Unidades: as luzes físicas da Godot (lumens, atenuação 2 = inverso do quadrado) e a exposição do
# cena.json (EV100 9,7 do Bevy) pela sensibilidade da CameraAttributesPractical. O emissivo do Bevy não
# sofre a exposição: aqui ele entra dividido pelo fator, para sair igual depois dela.
extends Node3D

const Efeitos := preload("res://efeitos.gd")
const Painel := preload("res://painel.gd")
const Medida := preload("res://medida.gd")

## A normalização de exposição da CameraAttributesPractical é sensibilidade / 3072007 (a da Physical
## padrão em ISO 100); o fator do Bevy é 1 / (1,2 · 2^EV100).
const NORMALIZACAO_ISO := 3072007.0
const FUNDO_SRGB := Color(0.015, 0.022, 0.042)
const BLOCO_INICIAL_S := 0.25
## Calibração contra o Babylon (E2, mesma câmera e mesmos efeitos, 13/12/2026): com o emissivo do
## cena.json dividido só pelo fator, os LEDs saíam ~10× fortes (brancos, sem a cor); com 0,1 voltam ao
## ciano e ao laranja. A exposição da fórmula ficou: brilho médio 144 contra 162 do Babylon.
const GANHO_EMISSIVO := 0.1
## O ACES da Godot divide pelo ACES do branco; o ACES "fitted" do Bevy e do Babylon não. Com o branco
## em 16 a divisão vira ~1 e a curva fica a mesma.
const BRANCO_ACES := 16.0

var cena: Dictionary
var bola: Dictionary
var painel_json: Dictionary
var fator: float
var ganho_emissivo := GANHO_EMISSIVO
var plataforma: String
var renderizador: String

const MAX_GLOBOS := 7
const ESPACAMENTO_GLOBOS_M := 1.02
const PIVO_CAMERA_MESA := Vector3(0.0, 0.9367, 0.2782)
const AVANCO_LENTE_PIP_M := 0.050
const ALVO_CATRACA_PIP := Vector3(0.001, 0.905, 0.055)
const ALVO_PADRAO_PIP := Vector3(0.001, 0.736, 0.300)

const CAMERAS_V4 := ["geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel"]
const GRUPO_GERAL := ["geral_3_4", "geral_frente", "geral_movel"]
const GRUPO_GLOBO := ["globo_frontal", "globo_catraca", "globo_3_4"]

var ambiente: Environment
var atributos: CameraAttributesPractical
var camera: Camera3D
var camera_atual := 0
var vista_nome := "geral_3_4"
var grupo_geral := true
var globo_focado := 0
var indice_no_grupo := 0
var cam_alvo := Vector3(0.0, 0.98, 0.05)
var cam_yaw := -0.35
var cam_pitch := 0.10
var cam_distancia := 2.15
var cam_movel_t := -1.0
var estudio: Node3D
var globo_cena_res: PackedScene
var esfera_mesh: SphereMesh
var bolas_mm: MultiMesh
var bolas_mm_node: MultiMeshInstance3D
var n_globos := 1
var globos_cena: Array[Dictionary] = []  # {raiz, globo, pecas, originais, tv_telas, neon_nos, quadro, quadro_aplicado_t, sorteado_ant, estado_ant}
var piso_simples: MeshInstance3D
var luzes := {}  # nome -> Light3D
var luzes_base := {}  # nome -> lumens base
var luzes_antes: Array[DirectionalLight3D] = []
var luzes_sombra: Array[Light3D] = []
var materiais_neon := {}  # StandardMaterial3D -> energia
var materiais_por_papel := {}  # papel -> Array[BaseMaterial3D]
var materiais_globo_compartilhados := {}  # chave -> BaseMaterial3D (reuso entre 1..7 globos)
var nos_neon_globo: Array[Node3D] = []
var ibl_base := 1.0
var bloom_base := 0.08
var neblina: FogVolume
var pecas := {}
var originais := {}

var cam2_vp: SubViewport
var cam2: Camera3D
var cam2_preview_manual := false
var cam2_ativa := false
var cam2_captura_ativa := false
var cam2_cauda_s := 0.0
var cam2_alvo_suave := ALVO_CATRACA_PIP
var mat_tv_ao_vivo: StandardMaterial3D
var mat_tv_desligada: StandardMaterial3D
var modo_reproduzir := false
var semente_cli := -1
var reproducao_info := {
	"ativo": false,
	"arquivo": "",
	"localidade": "Sorteio de referência (ISA), --",
	"altitude_m": 0.0,
	"temperatura_c": 20.0,
	"pressao_hpa": 1013.2,
	"umidade_pct": 50.0,
	"origem_clima": "padrão do motor (sem clima salvo)",
	"modo_fisica": "Padrão ISA",
	"sementes": [],
}
var rpm_roda := 57.0
var rpm_roda_lento := 27.0
var rpm_agitador := 57.0
var rpm_agitador_lento := 27.0

var audio_musica: AudioStreamPlayer
var audio_sfx_inicio: AudioStreamPlayer
var audio_sfx_captura: AudioStreamPlayer
var audio_sfx_conclusao: AudioStreamPlayer
var musica_ativa := true
var volume_db := -10.0
var _tocar_inicio_pendente := false
var _conclusao_tocada := false

var fisica: Fisica
var tocando := false
var pausado := false
var escala_tempo := 1.0
var tempo_sim_s := 0.0
var inicio_us := 0
var esperando_bloco := false
var quadro_atual: PackedFloat64Array

var estado := {}
var preset_origem := ""
var personalizado := false
var painel: Painel
var medida: Medida
var primeiro_quadro_s := -1.0
# O passo da física (globo_stresa.json → simulacao), o mesmo que o nucleo_nativo embute.
var passo_hz := 240.0
var subpassos := 4
# Marcas do carregamento, em ms desde o início do processo (Time.get_ticks_msec), para o registro.
var marcas_ms := {"engine_pronta": null, "modelos_carregados": null, "fisica_pronta": null, "primeiro_quadro": null}
var captura := ""
var escala_ui := 0.0  # --escala-ui=<f>: diagnóstico da escala do celular no desktop
var ui_mobile := false
var oraculo_vp: SubViewport
var captura_em := 3.0
var quadros_desenhados := 0


func _agora_carga_ms() -> int:
	if OS.has_feature("web") and Engine.has_singleton("JavaScriptBridge"):
		return int(JavaScriptBridge.eval("Math.round(performance.now())"))
	return Time.get_ticks_msec()


func _ready() -> void:
	marcas_ms["engine_pronta"] = _agora_carga_ms()
	plataforma = "android" if OS.has_feature("android") else ("web" if OS.has_feature("web") else "desktop")
	renderizador = RenderingServer.get_current_rendering_method()
	cena = _ler_json("res://cena/cena.json")
	bola = _ler_json("res://cena/bola/bola.json")
	painel_json = _ler_json("res://painel.json")
	var globo_cfg: Dictionary = _ler_json("res://cena/globo_stresa.json")
	var simulacao: Dictionary = globo_cfg["simulacao"]
	passo_hz = simulacao["hz"]
	subpassos = simulacao["subpassos"]
	rpm_roda = float(globo_cfg.get("roda_de_pas", {}).get("rpm", 57.0))
	rpm_roda_lento = float(globo_cfg.get("roda_de_pas", {}).get("rpm_lento", 27.0))
	rpm_agitador = float(globo_cfg.get("agitador", {}).get("rpm", 57.0))
	rpm_agitador_lento = float(globo_cfg.get("agitador", {}).get("rpm_lento", 27.0))
	fator = cena["exposicao"]["fator_linear"]
	var args := _argumentos()

	if args.has("janela"):
		# Diagnóstico do leiaute: janela de tamanho fixo (ex.: 432x936, o retrato do celular).
		var t := String(args["janela"]).split("x")
		get_window().mode = Window.MODE_WINDOWED
		get_window().size = Vector2i(int(t[0]), int(t[1]))
	escala_ui = float(args.get("escala-ui", 0.0))
	ui_mobile = plataforma == "android" or args.has("mobile-ui")
	captura = args.get("captura", "")
	captura_em = float(args.get("em", 3.0))
	if args.has("oraculo"):
		_montar_oraculo()
		return

	n_globos = clampi(int(args.get("globos", 1)), 1, MAX_GLOBOS)
	modo_reproduzir = args.has("reproduzir")
	if args.has("semente"):
		semente_cli = int(args["semente"])
	_carregar_reproducao(args)
	musica_ativa = not args.has("sem-audio")

	_montar_ambiente()
	if args.has("exposicao"):
		atributos.exposure_sensitivity *= float(args["exposicao"])
	if args.has("branco"):
		ambiente.tonemap_white = float(args["branco"])
	var emissivo_padrao := 0.0002 if renderizador == "gl_compatibility" else GANHO_EMISSIVO
	ganho_emissivo = float(args.get("emissivo", emissivo_padrao))
	_preparar_esfera_mesh()
	_montar_cam2_viewport()
	_montar_audio()
	_montar_modelos()
	marcas_ms["modelos_carregados"] = _agora_carga_ms()
	_montar_luzes()
	_montar_neblina()
	_montar_camera()
	if args.has("camera"):
		var cam_arg := str(args["camera"])
		if cam_arg in ["globo_frontal", "globo1_frontal", "globo_catraca", "globo1_catraca", "globo_3_4", "geral_3_4", "geral_frente", "geral_movel"]:
			definir_camera_por_nome(cam_arg)
		else:
			definir_camera(int(cam_arg))

	fisica = Fisica.new()
	_sincronizar_quantidade_globos(n_globos, true)
	# Inicia manualmente por padrão (fica parado em t=0 aguardando o usuário), exceto --captura/--medir/--iniciar.
	if captura != "" or args.has("iniciar"):
		_comecar_a_tocar()

	medida = Medida.new()
	painel = Painel.new()
	add_child(painel)
	painel.montar(self, painel_json)
	var preset: String = args.get("preset", painel_json["preset_inicial"][plataforma])
	aplicar_preset(preset)
	if args.has("servidor"):
		painel.campo_servidor.text = String(args["servidor"])
	if args.has("vsync"):
		# --vsync=0|1 vence o preset (os presets desligam o VSync).
		mudar_chave("vsync", str(args["vsync"]) != "0")
	if args.has("efeitos"):
		for par in String(args["efeitos"]).split(",", false):
			var kv := par.split(":")
			if kv.size() == 2:
				mudar_chave(kv[0], kv[1] if not kv[1] in ["0", "1", "true", "false"] else kv[1] in ["1", "true"])
	if args.has("sem-painel"):
		painel.ocultar_tudo()
	if args.has("info"):
		painel.alternar_info()
	if args.has("atalhos"):
		painel.alternar_atalhos()
	painel.atualizar_globos()
	atualizar_tvs_e_cam2()
	if args.has("medir"):
		medida.sair_ao_fim = true
		medir()


func cena_semente() -> int:
	if semente_cli > 0:
		return semente_cli
	var sementes: Array = reproducao_info.get("sementes", [])
	if reproducao_info.get("ativo", false) and not sementes.is_empty():
		return int(str(sementes[0]))
	return int(painel_json["medida"]["semente"])


func cena_semente_str(slot: int = 0) -> String:
	var sementes: Array = reproducao_info.get("sementes", [])
	if reproducao_info.get("ativo", false) and slot < sementes.size():
		return str(sementes[slot])
	if slot == 0:
		return str(cena_semente())
	return str(fisica.semente_referencia(slot))


static func _valor_f64(v, padrao: float) -> float:
	if v is Dictionary:
		return float(v.get("valor", padrao))
	if v is float or v is int:
		return float(v)
	return padrao


static func _achar_arquivo_projeto(relativo: String) -> String:
	for base in [ProjectSettings.globalize_path("res://"), OS.get_executable_path().get_base_dir()]:
		var dir: String = base
		for _i in 6:
			var cand := dir.path_join(relativo)
			if FileAccess.file_exists(cand):
				return cand
			var pai := dir.get_base_dir()
			if pai == dir or pai == "":
				break
			dir = pai
	return ""


func _carregar_reproducao(args: Dictionary) -> void:
	if not modo_reproduzir:
		return
	var req = args.get("reproduzir", false)
	var caminho := ""
	if req is String and req != "":
		caminho = req if FileAccess.file_exists(req) else _achar_arquivo_projeto(req)
	elif semente_cli <= 0:
		caminho = _achar_arquivo_projeto("telemetry/sorteios/ultimo.json")
	if caminho == "" or not FileAccess.file_exists(caminho):
		return
	var parsed = JSON.parse_string(FileAccess.get_file_as_string(caminho))
	if not (parsed is Dictionary):
		return
	var reg: Dictionary = parsed
	reproducao_info["ativo"] = true
	reproducao_info["arquivo"] = caminho
	var loc: Dictionary = reg.get("localidade", {})
	if not loc.is_empty():
		var cidade := str(loc.get("cidade", "Sorteio de referência (ISA)"))
		var regiao := str(loc.get("uf", ""))
		if regiao == "":
			regiao = str(loc.get("codigo_pais", "--"))
		reproducao_info["localidade"] = "%s, %s" % [cidade, regiao]
	var amb: Dictionary = reg.get("ambiente", {})
	if not amb.is_empty():
		reproducao_info["altitude_m"] = _valor_f64(amb.get("altitude_m"), 0.0)
		reproducao_info["temperatura_c"] = _valor_f64(amb.get("temperatura_c"), 20.0)
		reproducao_info["pressao_hpa"] = _valor_f64(amb.get("pressao_sup_hpa"), 1013.2)
		reproducao_info["umidade_pct"] = _valor_f64(amb.get("umidade_pct"), 50.0)
	var leit: Dictionary = reg.get("leitura", {})
	if not leit.is_empty():
		reproducao_info["origem_clima"] = "%s %s" % [str(leit.get("origem", "registro")), str(leit.get("hora", ""))]
	var mf := str(reg.get("modo_fisica", ""))
	if mf != "":
		reproducao_info["modo_fisica"] = mf
	var globs: Array = reg.get("globos", [])
	var sems := []
	for g in globs:
		if g is Dictionary and g.has("semente"):
			sems.append(str(g["semente"]))
	if not sems.is_empty():
		reproducao_info["sementes"] = sems
		if not args.has("globos"):
			n_globos = clampi(sems.size(), 1, MAX_GLOBOS)


func local_pilula_texto() -> String:
	return "Local [L]: %s · %.0f°C · %.0f%% · %.0f hPa" % [
		str(reproducao_info["localidade"]),
		float(reproducao_info["temperatura_c"]),
		float(reproducao_info["umidade_pct"]),
		float(reproducao_info["pressao_hpa"]),
	]


func selo_origem_texto() -> String:
	if reproducao_info.get("ativo", false):
		return "Reproduzindo arquivo (sem. %s)" % cena_semente_str(0)
	if modo_reproduzir:
		return "Reproduzindo offline (sem. %s)" % cena_semente_str(0)
	if semente_cli > 0:
		return "Semente %d · offline" % semente_cli
	return "Reproduzindo offline (padrão)"


func modo_topo_texto() -> String:
	return "SORTEIO · STRESA"


func _argumentos() -> Dictionary:
	var a := {}
	for s in OS.get_cmdline_user_args() + OS.get_cmdline_args():
		if not s.begins_with("--"):
			continue
		var kv := s.substr(2).split("=", true, 1)
		a[kv[0]] = kv[1] if kv.size() > 1 else true
	if OS.has_feature("web") and Engine.has_singleton("JavaScriptBridge"):
		var q: String = str(JavaScriptBridge.eval("window.location.search")).trim_prefix("?")
		var h: String = str(JavaScriptBridge.eval("window.location.hash")).trim_prefix("#")
		for bloco: String in [q, h]:
			for par: String in bloco.split("&", false):
				var kv: PackedStringArray = par.split("=", true, 1)
				var k: String = kv[0].uri_decode()
				if k == "":
					continue
				a[k] = kv[1].uri_decode() if kv.size() > 1 else true
	return a


## Pelo load (a Godot importa o .json como recurso JSON; o texto cru não vai na exportação).
func _ler_json(caminho: String) -> Dictionary:
	return (load(caminho) as JSON).data


func _cor_linear(a: Array) -> Color:
	# A Godot recebe a cor de luz e de material em sRGB e converte para linear.
	return Color(a[0], a[1], a[2]).linear_to_srgb()


# ---------------------------------------------------------------------------------------------------
# Montagem
# ---------------------------------------------------------------------------------------------------

func _montar_ambiente() -> void:
	ambiente = Environment.new()
	ambiente.background_mode = Environment.BG_COLOR
	ambiente.background_color = FUNDO_SRGB
	# O fundo do Bevy não sofre a exposição: a intensidade compensa o fator.
	ambiente.background_intensity = 1.0 / fator
	var ceu := Sky.new()
	var panorama := PanoramaSkyMaterial.new()
	panorama.panorama = load("res://cena/estudio_tv_ibl.hdr")
	ibl_base = cena["ambiente"]["intensidade"] * fator
	panorama.energy_multiplier = ibl_base
	ceu.sky_material = panorama
	ambiente.sky = ceu
	# Alinha a face clara do equirretangular estudio_tv_ibl.hdr com a frente do globo (evita faixa preta no aro metálico).
	ambiente.sky_rotation = Vector3(0.0, PI, 0.0)
	ambiente.tonemap_mode = Environment.TONE_MAPPER_ACES
	ambiente.tonemap_white = BRANCO_ACES
	var b: Dictionary = cena["pos"]["essencial"]["bloom"]
	ambiente.glow_hdr_threshold = b["limiar"]
	ambiente.glow_intensity = 1.0
	bloom_base = b["intensidade"]
	ambiente.glow_bloom = bloom_base
	ambiente.glow_blend_mode = Environment.GLOW_BLEND_MODE_SOFTLIGHT
	ambiente.ssao_radius = 0.25
	ambiente.ssao_intensity = 1.0
	ambiente.adjustment_saturation = 1.08
	ambiente.volumetric_fog_density = 0.0
	var n: Dictionary = cena["neblina"]
	ambiente.volumetric_fog_albedo = _cor_linear(n["cor"]["linear"])
	ambiente.volumetric_fog_anisotropy = n["assimetria"]
	var mundo := WorldEnvironment.new()
	mundo.environment = ambiente
	atributos = CameraAttributesPractical.new()
	atributos.exposure_sensitivity = NORMALIZACAO_ISO * fator
	mundo.camera_attributes = atributos
	add_child(mundo)


func _preparar_esfera_mesh() -> void:
	var raio: float = bola["raio_m"]
	esfera_mesh = SphereMesh.new()
	esfera_mesh.radius = raio
	esfera_mesh.height = 2 * raio
	esfera_mesh.radial_segments = 40
	esfera_mesh.rings = 24
	var material := ShaderMaterial.new()
	material.shader = load("res://bola.gdshader")
	material.set_shader_parameter("glifos", load("res://cena/bola/glifos_sdf.png"))
	material.set_shader_parameter("usar_multimesh", true)
	var mb: Dictionary = bola.get("material", {}).get("bevy", {})
	material.set_shader_parameter("rugosidade", mb.get("perceptual_roughness", 0.74))
	material.set_shader_parameter("reflectancia", mb.get("reflectance", 0.5))
	esfera_mesh.material = material

	# 1 único MultiMeshInstance3D para todas as 60..420 bolas (1 draw call no passe principal + 1 na sombra).
	bolas_mm = MultiMesh.new()
	bolas_mm.transform_format = MultiMesh.TRANSFORM_3D
	bolas_mm.use_custom_data = true
	bolas_mm.mesh = esfera_mesh
	var max_total := MAX_GLOBOS * Cena.BOLAS
	bolas_mm.instance_count = max_total
	bolas_mm.visible_instance_count = 0
	var paleta: Dictionary = bola["cores_da_bola"]["paleta_por_final"]
	var fora := Transform3D(Basis.IDENTITY, Vector3(0.0, -10.0, 0.0))
	for g_idx in MAX_GLOBOS:
		for k in Cena.BOLAS:
			var idx := g_idx * Cena.BOLAS + k
			var n := k + 1
			var cor: Array = paleta[str(n % 10)]
			bolas_mm.set_instance_custom_data(idx, Color(float(cor[0]), float(cor[1]), float(cor[2]), float(n)))
			bolas_mm.set_instance_transform(idx, fora)
	bolas_mm_node = MultiMeshInstance3D.new()
	bolas_mm_node.name = "bolas_multimesh"
	bolas_mm_node.multimesh = bolas_mm
	bolas_mm_node.custom_aabb = AABB(Vector3(-5.5, -1.0, -2.0), Vector3(11.0, 5.0, 4.0))
	add_child(bolas_mm_node)


func _montar_cam2_viewport() -> void:
	cam2_vp = SubViewport.new()
	cam2_vp.size = Vector2i(320, 200)
	cam2_vp.msaa_3d = Viewport.MSAA_DISABLED
	cam2_vp.screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED
	cam2_vp.use_taa = false
	# No gl_compatibility (WebGL2), positional_shadow_atlas_size = 0 faz o SubViewport renderizar
	# completamente preto (#000000) quando há SpotLight com shadow_enabled = true.
	cam2_vp.positional_shadow_atlas_size = 256 if renderizador == "gl_compatibility" else 0
	cam2_vp.render_target_update_mode = SubViewport.UPDATE_DISABLED
	add_child(cam2_vp)
	cam2_vp.world_3d = get_viewport().world_3d
	cam2 = Camera3D.new()
	cam2.fov = 32.0
	cam2.near = 0.015
	cam2.far = 14.0
	cam2_vp.add_child(cam2)
	cam2.current = true
	var dir_ini := (ALVO_CATRACA_PIP - PIVO_CAMERA_MESA).normalized()
	cam2.position = PIVO_CAMERA_MESA + dir_ini * AVANCO_LENTE_PIP_M
	cam2.look_at(ALVO_CATRACA_PIP, Vector3.UP)

	mat_tv_ao_vivo = StandardMaterial3D.new()
	mat_tv_ao_vivo.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat_tv_ao_vivo.albedo_texture = cam2_vp.get_texture()

	mat_tv_desligada = StandardMaterial3D.new()
	mat_tv_desligada.albedo_color = Color(0.02, 0.04, 0.08)
	mat_tv_desligada.roughness = 0.25


func _carregar_audio(caminho: String, loop_ativo: bool = false) -> AudioStreamPlayer:
	var player := AudioStreamPlayer.new()
	player.volume_db = volume_db
	if ResourceLoader.exists(caminho):
		var st = load(caminho)
		if st is AudioStreamOggVorbis:
			(st as AudioStreamOggVorbis).loop = loop_ativo
		player.stream = st
	add_child(player)
	return player


func _montar_audio() -> void:
	audio_musica = _carregar_audio("res://cena/audio/trilha_sorteio.ogg", true)
	audio_sfx_inicio = _carregar_audio("res://cena/audio/sfx_inicio.ogg", false)
	audio_sfx_captura = _carregar_audio("res://cena/audio/sfx_captura.ogg", false)
	audio_sfx_conclusao = _carregar_audio("res://cena/audio/sfx_conclusao.ogg", false)
	if musica_ativa and audio_musica.stream != null:
		audio_musica.play()


func alternar_musica() -> void:
	musica_ativa = not musica_ativa
	if audio_musica == null or audio_musica.stream == null:
		return
	if musica_ativa:
		if not audio_musica.playing:
			audio_musica.play()
	else:
		audio_musica.stop()
	if painel:
		painel.atualizar_audio()


func ajustar_volume(delta_db: float) -> void:
	volume_db = clampf(volume_db + delta_db, -36.0, 0.0)
	for pl in [audio_musica, audio_sfx_inicio, audio_sfx_captura, audio_sfx_conclusao]:
		if pl != null:
			pl.volume_db = volume_db
	if painel:
		painel.atualizar_audio()


func alternar_pausar() -> void:
	if medida and medida.rodando:
		return
	pausado = not pausado


func alternar_camera_lenta() -> void:
	if medida and medida.rodando:
		return
	escala_tempo = 0.25 if escala_tempo > 0.5 else 1.0


func _garantir_musica_web() -> void:
	if OS.has_feature("web") and musica_ativa and audio_musica != null and audio_musica.stream != null and not audio_musica.playing:
		audio_musica.play()


func _tocar_sfx(pl: AudioStreamPlayer) -> void:
	if not musica_ativa or pl == null or pl.stream == null:
		return
	_garantir_musica_web()
	pl.play()


func _input(evento: InputEvent) -> void:
	if OS.has_feature("web") and ((evento is InputEventMouseButton and evento.pressed) or (evento is InputEventKey and evento.pressed) or (evento is InputEventScreenTouch and evento.pressed)):
		_garantir_musica_web()


func _montar_modelos() -> void:
	globo_cena_res = load("res://cena/globo.glb") as PackedScene
	estudio = (load("res://cena/estudio.glb") as PackedScene).instantiate()
	add_child(estudio)
	var materiais: Dictionary = cena["tema"]["materiais"]
	var copias := {}
	for no in estudio.find_children("*", "MeshInstance3D", true, false):
		var malha := no as MeshInstance3D
		var papel := Cena.papel_da_malha(cena, malha.name, malha.get_parent().name)
		var nome_ef := malha.name if malha.name != "" else malha.get_parent().name
		if papel == "":
			if nome_ef.begins_with("holofote_lente") or malha.get_parent().name.begins_with("holofote_lente"):
				papel = "holofote_lente"
			elif nome_ef.begins_with("uplight_lente_") or malha.get_parent().name.begins_with("uplight_lente_"):
				var nm_up := nome_ef if nome_ef.begins_with("uplight_lente_") else malha.get_parent().name
				var idx_up := int(nm_up.substr("uplight_lente_".length()))
				papel = "uplight_lente_primario" if idx_up % 2 == 0 else "uplight_lente_secundario"
		for s in malha.mesh.get_surface_count():
			var m := malha.get_active_material(s) as BaseMaterial3D
			if m == null:
				continue
			if papel != "":
				var chave := "%d·%s" % [m.get_instance_id(), papel]
				if not copias.has(chave):
					var dup := m.duplicate()
					copias[chave] = _aplicar_material(dup, materiais[papel]) if materiais.has(papel) else dup
					if not materiais_por_papel.has(papel):
						materiais_por_papel[papel] = []
					materiais_por_papel[papel].append(copias[chave])
				m = copias[chave]
				malha.set_surface_override_material(s, m)
			if m.transparency != BaseMaterial3D.TRANSPARENCY_DISABLED:
				malha.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	# Piso simples (Mínima / Só Chão, espelho do PisoSimplesAntes do Bevy).
	var plano := PlaneMesh.new()
	plano.size = Vector2(24.0, 24.0)
	var mat_piso := StandardMaterial3D.new()
	mat_piso.albedo_color = Color(0.18, 0.20, 0.24)
	mat_piso.roughness = 0.85
	plano.material = mat_piso
	piso_simples = MeshInstance3D.new()
	piso_simples.mesh = plano
	piso_simples.visible = false
	add_child(piso_simples)


func _criar_instancia_globo(slot: int) -> Dictionary:
	var raiz := Node3D.new()
	add_child(raiz)
	var g := globo_cena_res.instantiate() as Node3D
	raiz.add_child(g)
	var materiais: Dictionary = cena["tema"]["materiais"]
	var tv_telas: Array[MeshInstance3D] = []
	var neon_nos: Array[Node3D] = []
	for no in g.find_children("*", "MeshInstance3D", true, false):
		var malha := no as MeshInstance3D
		if malha.name == "tv_mesa_tela":
			tv_telas.append(malha)
		var papel := Cena.papel_da_malha(cena, malha.name, malha.get_parent().name)
		if papel.begins_with("neon_globo"):
			nos_neon_globo.append(malha)
			neon_nos.append(malha)
		for s in malha.mesh.get_surface_count():
			var m := malha.get_active_material(s) as BaseMaterial3D
			if m == null:
				continue
			if papel != "":
				# Compartilha materiais de tema entre todos os 1..7 globos (preserva batching na GPU).
				var chave := "%d·%s" % [m.get_instance_id(), papel]
				if not materiais_globo_compartilhados.has(chave):
					var mat_novo := _aplicar_material(m.duplicate(), materiais[papel])
					materiais_globo_compartilhados[chave] = mat_novo
					if papel.begins_with("neon_globo"):
						materiais_neon[mat_novo] = mat_novo.emission_energy_multiplier
					if not materiais_por_papel.has(papel):
						materiais_por_papel[papel] = []
					materiais_por_papel[papel].append(mat_novo)
				m = materiais_globo_compartilhados[chave]
				malha.set_surface_override_material(s, m)
			if m.transparency != BaseMaterial3D.TRANSPARENCY_DISABLED:
				malha.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
	var g_pecas := {}
	var g_originais := {}
	for nome in Cena.NOS_ANIMADOS:
		var no := g.find_child(nome, true, false) as Node3D
		if no == null:
			continue
		g_pecas[nome] = no
		g_originais[nome] = {"posicao": no.position, "rotacao": no.quaternion, "escala": no.scale}
	var tv2d := _criar_tv_2d()
	raiz.add_child(tv2d["vp"])
	return {
		"slot": slot,
		"raiz": raiz,
		"globo": g,
		"pecas": g_pecas,
		"originais": g_originais,
		"tv_telas": tv_telas,
		"tv_2d": tv2d,
		"tv_2d_numero": -1,
		"capturando": false,
		"cauda_s": 0.0,
		"neon_nos": neon_nos,
		"quadro": PackedFloat64Array(),
		"quadro_aplicado_t": -1.0,
		"sorteado_ant": 0,
		"estado_ant": -1,
	}


func _criar_tv_2d() -> Dictionary:
	var vp := SubViewport.new()
	vp.disable_3d = true
	vp.size = Vector2i(480, 300)
	vp.render_target_update_mode = SubViewport.UPDATE_ONCE
	var bg := ColorRect.new()
	bg.color = Color(0.035, 0.072, 0.155)
	bg.set_anchors_preset(Control.PRESET_FULL_RECT)
	vp.add_child(bg)
	var top_bar := ColorRect.new()
	top_bar.color = Color(0.92, 0.78, 0.48)
	top_bar.custom_minimum_size = Vector2(480, 6)
	top_bar.size = Vector2(480, 6)
	vp.add_child(top_bar)
	var bot_bar := ColorRect.new()
	bot_bar.color = Color(0.36, 0.83, 1.0)
	bot_bar.position = Vector2(0, 294)
	bot_bar.size = Vector2(480, 6)
	vp.add_child(bot_bar)

	var vbox := VBoxContainer.new()
	vbox.set_anchors_preset(Control.PRESET_FULL_RECT)
	vbox.alignment = BoxContainer.ALIGNMENT_CENTER
	vbox.add_theme_constant_override("separation", 14)
	vp.add_child(vbox)

	var lbl_tit := Label.new()
	lbl_tit.text = "AGUARDANDO"
	lbl_tit.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lbl_tit.add_theme_font_size_override("font_size", 32)
	lbl_tit.add_theme_color_override("font_color", Color(0.94, 0.80, 0.49))
	vbox.add_child(lbl_tit)

	var center := CenterContainer.new()
	vbox.add_child(center)
	var esf_ext := PanelContainer.new()
	esf_ext.custom_minimum_size = Vector2(130, 130)
	var st_ext := StyleBoxFlat.new()
	st_ext.bg_color = Color(0.08, 0.14, 0.26)
	st_ext.border_color = Color(0.58, 0.74, 0.92)
	st_ext.set_border_width_all(3)
	st_ext.set_corner_radius_all(130)
	esf_ext.add_theme_stylebox_override("panel", st_ext)
	center.add_child(esf_ext)
	var c_int := CenterContainer.new()
	esf_ext.add_child(c_int)
	var esf_int := PanelContainer.new()
	esf_int.custom_minimum_size = Vector2(82, 82)
	var st_int := StyleBoxFlat.new()
	st_int.bg_color = Color(0.97, 0.95, 0.90)
	st_int.set_corner_radius_all(82)
	esf_int.add_theme_stylebox_override("panel", st_int)
	c_int.add_child(esf_int)
	var lbl_num := Label.new()
	lbl_num.text = "--"
	lbl_num.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lbl_num.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	lbl_num.add_theme_font_size_override("font_size", 44)
	lbl_num.add_theme_color_override("font_color", Color(0.08, 0.09, 0.11))
	esf_int.add_child(lbl_num)

	var lbl_sub := Label.new()
	lbl_sub.text = "SORTEIO"
	lbl_sub.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lbl_sub.add_theme_font_size_override("font_size", 26)
	lbl_sub.add_theme_color_override("font_color", Color(0.95, 0.97, 1.0))
	vbox.add_child(lbl_sub)

	var mat := StandardMaterial3D.new()
	mat.shading_mode = BaseMaterial3D.SHADING_MODE_UNSHADED
	mat.albedo_texture = vp.get_texture()
	return {
		"vp": vp, "mat": mat, "tit": lbl_tit, "sub": lbl_sub,
		"esf_ext": esf_ext, "st_ext": st_ext, "st_int": st_int, "lbl_num": lbl_num,
	}


func _atualizar_tv_2d_globo(inst: Dictionary, numero: int) -> void:
	if inst["tv_2d_numero"] == numero:
		return
	inst["tv_2d_numero"] = numero
	var d: Dictionary = inst["tv_2d"]
	var st_ext: StyleBoxFlat = d["st_ext"]
	var st_int: StyleBoxFlat = d["st_int"]
	var lbl_num: Label = d["lbl_num"]
	var esf_ext: PanelContainer = d["esf_ext"]
	if numero <= 0:
		(d["tit"] as Label).text = "AGUARDANDO"
		(d["sub"] as Label).text = "SORTEIO"
		esf_ext.visible = false
	else:
		esf_ext.visible = true
		var paleta: Dictionary = bola["cores_da_bola"]["paleta_por_final"]
		var c_arr: Array = paleta[str(numero % 10)]
		var cor := Color(c_arr[0], c_arr[1], c_arr[2])
		var clara := cor.r > 0.85 and cor.g > 0.85 and cor.b > 0.80
		st_ext.bg_color = cor
		st_ext.border_color = Color(0.96, 0.97, 1.0)
		st_int.bg_color = Color(0.12, 0.13, 0.15) if clara else Color(0.97, 0.95, 0.90)
		lbl_num.text = "%02d" % numero
		lbl_num.add_theme_color_override("font_color", Color(0.97, 0.95, 0.90) if clara else Color(0.08, 0.09, 0.11))
		(d["tit"] as Label).text = "BOLA SORTEADA"
		(d["sub"] as Label).text = "BOLA %02d" % numero
	(d["vp"] as SubViewport).render_target_update_mode = SubViewport.UPDATE_ONCE


func _sincronizar_quantidade_globos(novo_n: int, forcar_iniciar: bool = false) -> void:
	novo_n = clampi(novo_n, 1, MAX_GLOBOS)
	var antigo_n := globos_cena.size()
	while globos_cena.size() < novo_n:
		var slot := globos_cena.size()
		var inst := _criar_instancia_globo(slot)
		var sem_str: String = cena_semente_str(slot)
		inst["semente_str"] = sem_str
		inst["semente"] = int(sem_str)
		globos_cena.append(inst)
		fisica.iniciar_slot_str(slot, sem_str, 0.0)
	while globos_cena.size() > novo_n:
		var slot := globos_cena.size() - 1
		var inst: Dictionary = globos_cena.pop_back()
		for no in inst["neon_nos"]:
			nos_neon_globo.erase(no)
		(inst["raiz"] as Node3D).queue_free()
		fisica.encerrar_slot(slot)
	n_globos = novo_n
	if bolas_mm != null:
		bolas_mm.visible_instance_count = n_globos * Cena.BOLAS
	var metade := (n_globos - 1) * 0.5
	for k in n_globos:
		(globos_cena[k]["raiz"] as Node3D).position = Vector3((k - metade) * ESPACAMENTO_GLOBOS_M, 0.0, 0.0)
		globos_cena[k]["quadro_aplicado_t"] = -1.0
	if not globos_cena.is_empty():
		pecas = globos_cena[0]["pecas"]
		originais = globos_cena[0]["originais"]
	globo_focado = mini(globo_focado, n_globos - 1)
	if not forcar_iniciar and antigo_n != n_globos and not estado.is_empty():
		Efeitos.aplicar(self, estado)
		if grupo_geral and vista_nome in ["geral_3_4", "geral_frente"]:
			definir_camera_por_nome(vista_nome)
	if painel:
		painel.atualizar_globos()
	atualizar_tvs_e_cam2()


func alterar_quantidade_globos(delta: int) -> void:
	if medida and medida.rodando:
		return
	_sincronizar_quantidade_globos(n_globos + delta)


func posicao_globo(k: int) -> Vector3:
	if k < 0 or k >= globos_cena.size():
		return Vector3.ZERO
	return (globos_cena[k]["raiz"] as Node3D).position


## Cores e parâmetros de um papel do tema (cena.json → tema.materiais).
func _aplicar_material(m: BaseMaterial3D, d: Dictionary) -> BaseMaterial3D:
	if d.has("cor_base"):
		m.albedo_color = _cor_linear(d["cor_base"]["linear"])
	if d.has("rugosidade"):
		m.roughness = d["rugosidade"]
	if d.has("metalico"):
		m.metallic = d["metalico"]
	if d.has("clearcoat"):
		m.clearcoat_enabled = true
		m.clearcoat = d["clearcoat"]
		if d.has("clearcoat_rugosidade"):
			m.clearcoat_roughness = d["clearcoat_rugosidade"]
	# Reflectância do Bevy: F0 = 0,16 r², a mesma fórmula do specular da Godot.
	if d.has("reflectancia_bevy"):
		m.metallic_specular = d["reflectancia_bevy"]
	if d.has("emissivo_linear"):
		var e: Array = d["emissivo_linear"]
		var maior := maxf(e[0], maxf(e[1], e[2]))
		m.emission_enabled = true
		m.emission = _cor_linear([e[0] / maior, e[1] / maior, e[2] / maior])
		m.emission_energy_multiplier = maior
		# O emissivo do Bevy já está depois da exposição; a Godot expõe o emissivo (em nits).
		m.emission_intensity = ganho_emissivo / fator
	return m


func _montar_luzes() -> void:
	for l in cena["luzes"]:
		var luz: Light3D
		match l["tipo"]:
			"spot":
				var s := SpotLight3D.new()
				# O Bevy dá o meio-ângulo do cone, como a Godot. O ângulo interno não tem par: a Godot
				# usa uma curva (spot_angle_attenuation).
				s.spot_angle = rad_to_deg(l["angulo_externo_rad"])
				s.spot_range = l["alcance_m"]
				s.spot_attenuation = 2.0
				luz = s
			"ponto":
				var o := OmniLight3D.new()
				o.omni_range = l["alcance_m"]
				o.omni_attenuation = 2.0
				luz = o
			"area_retangular":
				var a := AreaLight3D.new()
				a.area_size = Vector2(l["largura_m"], l["altura_m"])
				a.area_range = l["alcance_m"]
				a.area_attenuation = 2.0
				luz = a
			_:
				continue
		luz.name = l["nome"]
		# A Godot não concentra os lúmens no cone do spot (como o Bevy): os lúmens do cena.json servem.
		luz.light_intensity_lumens = l["intensidade"]["lumens"]
		luzes_base[l["nome"]] = l["intensidade"]["lumens"]
		luz.light_color = _cor_linear(l["cor"]["linear"])
		luz.light_size = l.get("raio_fonte_m", 0.0)
		add_child(luz)
		luz.position = Cena._v(l["posicao"])
		if l.has("alvo"):
			var alvo := Cena._v(l["alvo"])
			var cima := Vector3.UP if absf((alvo - luz.position).normalized().y) < 0.99 else Vector3.BACK
			luz.look_at(alvo, cima)
		# Neblina: no app só as luzes de show espalham nela (os feixes); na Godot toda luz espalha por padrão.
		luz.light_volumetric_fog_energy = 1.0 if l["papel"] == "show" else 0.0
		if l.get("sombra", false) and (l["papel"] != "show" or renderizador == "forward_plus"):
			luz.shadow_bias = 0.08 if renderizador == "gl_compatibility" else 0.04
			luz.shadow_normal_bias = 2.5 if renderizador == "gl_compatibility" else 1.5
			luzes_sombra.append(luz)
		luzes[l["nome"]] = luz
	# Luzes direcionais do modo Só Chão (Mínima), espelho do LuzDirecionalAntes do Bevy.
	for cfg in [[true, Vector3(4.0, 9.0, 5.0), 9000.0], [false, Vector3(-5.0, 6.0, -4.0), 4000.0]]:
		var d := DirectionalLight3D.new()
		# No gl_compatibility (WebGL2) CameraAttributesPractical não atenua light_energy: compensa para não estourar o branco.
		d.light_energy = (cfg[2] / 1000.0) * (0.28 if renderizador == "gl_compatibility" else 1.0)
		d.light_intensity_lux = cfg[2]
		d.shadow_bias = 0.08 if renderizador == "gl_compatibility" else 0.04
		d.shadow_normal_bias = 2.5 if renderizador == "gl_compatibility" else 1.5
		d.position = cfg[1]
		d.shadow_enabled = false
		d.visible = false
		add_child(d)
		d.look_at(Vector3.ZERO, Vector3.UP)
		luzes_antes.append(d)


func _montar_neblina() -> void:
	if renderizador != "forward_plus":
		return
	var n: Dictionary = cena["neblina"]
	neblina = FogVolume.new()
	neblina.shape = RenderingServer.FOG_VOLUME_SHAPE_BOX
	neblina.size = Cena._v(n["caixa"]["tamanho"])
	neblina.position = Cena._v(n["caixa"]["centro"])
	var m := FogMaterial.new()
	m.density = n["densidade"]
	m.albedo = _cor_linear(n["cor"]["linear"])
	neblina.material = m
	add_child(neblina)


func _montar_camera() -> void:
	camera = Camera3D.new()
	var c0: Dictionary = cena["cameras"][0]
	camera.near = c0["perto_m"]
	camera.far = c0["longe_m"]
	add_child(camera)
	definir_camera(0)


func _aplicar_orbita(alvo: Vector3, yaw: float, pitch: float, dist: float) -> void:
	cam_alvo = alvo
	cam_yaw = yaw
	cam_pitch = pitch
	cam_distancia = dist
	_sincronizar_transform_camera()


func _sincronizar_transform_camera() -> void:
	if camera == null:
		return
	var com_est: bool = bool(estado.get("estudio", true))
	var max_dist := 5.65 if com_est else 12.0
	cam_distancia = clampf(cam_distancia, 0.40, max_dist)
	var dir := Vector3(sin(cam_yaw) * cos(cam_pitch), sin(cam_pitch), cos(cam_yaw) * cos(cam_pitch))
	var pos := cam_alvo + dir * cam_distancia
	if com_est:
		var raio_xz := Vector2(pos.x, pos.z).length()
		if raio_xz > 5.65:
			var esc := 5.65 / raio_xz
			pos.x *= esc
			pos.z *= esc
		pos.y = clampf(pos.y, 0.08, 3.65)
	else:
		pos.y = maxf(0.08, pos.y)
	camera.position = pos
	camera.look_at(cam_alvo, Vector3.UP)
	Efeitos.focar_dof(self)


func _fov_para_globos(n: int) -> float:
	match clampi(n, 1, MAX_GLOBOS):
		1, 2, 3, 4:
			return 45.0
		5:
			return 51.0
		6:
			return 55.0
		_:
			return 58.0


func _enquadramento_frente(n: int) -> Array:
	match clampi(n, 1, MAX_GLOBOS):
		1:
			return [Vector3(0.0, 1.12, -0.30), -0.26, 0.10, 3.85]
		2:
			return [Vector3(0.28, 1.02, 0.0), 0.0, 0.07, 3.05]
		3:
			return [Vector3(0.36, 1.02, 0.0), 0.0, 0.07, 3.90]
		4:
			return [Vector3(0.46, 1.02, 0.0), 0.0, 0.06, 4.70]
		5:
			return [Vector3(0.56, 1.02, 0.0), 0.0, 0.06, 5.25]
		6:
			return [Vector3(0.68, 1.02, 0.0), 0.0, 0.06, 5.56]
		_:
			return [Vector3(0.90, 1.02, 0.0), 0.0, 0.04, 5.50]


func _enquadramento_3_4(n: int) -> Array:
	if n <= 1:
		return [Vector3(0.0, 0.98, 0.05), -0.35, 0.10, 2.15]
	var meia := (n - 1) * 0.5 * ESPACAMENTO_GLOBOS_M
	return [Vector3(0.28 * n * 0.25, 1.0, 0.0), -0.45, 0.12, clampf(2.15 + meia * 1.35, 2.6, 5.55)]


func nome_camera_atual() -> String:
	return vista_nome


func definir_camera(i: int) -> void:
	camera_atual = posmod(i, CAMERAS_V4.size())
	definir_camera_por_nome(CAMERAS_V4[camera_atual])


func definir_camera_por_nome(nome: String) -> void:
	vista_nome = nome
	camera.fov = _fov_para_globos(n_globos)
	cam_movel_t = -1.0
	var off := posicao_globo(globo_focado)
	match nome:
		"geral_3_4":
			var p34 := _enquadramento_3_4(n_globos)
			_aplicar_orbita(p34[0], p34[1], p34[2], p34[3])
		"globo1_catraca", "globo_catraca":
			camera.fov = 40.0
			_aplicar_orbita(off + Vector3(0.0, 0.80, 0.14), 1.40, 0.06, 0.72)
		"globo1_frontal", "globo_frontal":
			camera.fov = 45.0
			_aplicar_orbita(off + Vector3(0.0, 0.84, 0.05), 0.0, 0.04, 2.40)
		"globo_3_4":
			camera.fov = 42.0
			_aplicar_orbita(off + Vector3(0.0, 0.96, 0.05), -0.35, 0.10, 2.35)
		"geral_frente":
			var pf := _enquadramento_frente(n_globos)
			_aplicar_orbita(pf[0], pf[1], pf[2], pf[3])
		"geral_movel":
			camera.fov = 45.0
			cam_movel_t = 0.0
			_atualizar_camera_movel(0.0)


func _atualizar_camera_movel(t: float) -> void:
	camera.fov = 45.0
	var meia_linha := maxf(0.6, (n_globos - 1) * 0.5 * ESPACAMENTO_GLOBOS_M)
	var fase := t / 20.0 * TAU
	var x := -meia_linha * cos(fase)
	var yaw := -0.25 * sin(fase)
	_aplicar_orbita(Vector3(x, 0.84, 0.0), yaw, 0.04, 2.40)


func focar_globo(k: int) -> void:
	if k < 0 or k >= n_globos or (medida and medida.rodando):
		return
	globo_focado = k
	grupo_geral = false
	indice_no_grupo = 0
	definir_camera_por_nome(GRUPO_GLOBO[0])
	if painel:
		painel.atualizar_globos()


func proxima_camera(delta: int = 1) -> void:
	if medida.rodando:
		return
	var grupo := GRUPO_GERAL if grupo_geral else GRUPO_GLOBO
	indice_no_grupo = posmod(indice_no_grupo + delta, grupo.size())
	definir_camera_por_nome(grupo[indice_no_grupo])


## As bolas 00 e 1 a 100 de frente, sem luz, no leiaute de oraculo_folha.png (11 colunas, a bola
## ocupa 92% da célula), com câmera ortográfica e sem pós.
func _montar_oraculo() -> void:
	var raio: float = bola["raio_m"]
	var colunas := 11
	var numeros := [0]
	for i in range(1, 101):
		numeros.append(i)
	var linhas := ceili(numeros.size() / float(colunas))
	# Num SubViewport do tamanho da folha (112 px por célula): a janela pode não caber na tela.
	oraculo_vp = SubViewport.new()
	oraculo_vp.size = Vector2i(colunas * 112, linhas * 112)
	oraculo_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(oraculo_vp)
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(40 / 255.0, 40 / 255.0, 40 / 255.0)
	# Com as unidades físicas o fundo vale 30 000 nits por padrão; a exposição aqui é 1.
	env.background_intensity = 1.0
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	var mundo := WorldEnvironment.new()
	mundo.environment = env
	var at := CameraAttributesPractical.new()
	at.exposure_sensitivity = NORMALIZACAO_ISO
	mundo.camera_attributes = at
	oraculo_vp.add_child(mundo)
	var esfera := SphereMesh.new()
	esfera.radius = raio
	esfera.height = 2 * raio
	esfera.radial_segments = 40
	esfera.rings = 24
	var material := ShaderMaterial.new()
	material.shader = load("res://bola.gdshader")
	material.set_shader_parameter("glifos", load("res://cena/bola/glifos_sdf.png"))
	material.set_shader_parameter("sem_luz", true)
	esfera.material = material
	var paleta: Dictionary = bola["cores_da_bola"]["paleta_por_final"]
	var celula := raio * 2 / 0.92
	for i in numeros.size():
		var b := MeshInstance3D.new()
		b.mesh = esfera
		var cor: Array = paleta[str(numeros[i] % 10)]
		b.set_instance_shader_parameter("cor_srgb", Vector3(cor[0], cor[1], cor[2]))
		b.set_instance_shader_parameter("numero", numeros[i])
		b.position = Vector3((i % colunas - (colunas - 1) / 2.0) * celula, -((i / colunas) - (linhas - 1) / 2.0) * celula, 0)
		oraculo_vp.add_child(b)
	var cam := Camera3D.new()
	cam.projection = Camera3D.PROJECTION_ORTHOGONAL
	cam.size = linhas * celula
	cam.keep_aspect = Camera3D.KEEP_HEIGHT
	cam.near = 0.01
	cam.far = 2
	cam.position = Vector3(0, 0, 1)
	oraculo_vp.add_child(cam)
	# Na janela, a folha inteira.
	var tela := TextureRect.new()
	tela.texture = oraculo_vp.get_texture()
	tela.set_anchors_preset(Control.PRESET_FULL_RECT)
	tela.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	tela.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	var camada := CanvasLayer.new()
	camada.add_child(tela)
	add_child(camada)


# ---------------------------------------------------------------------------------------------------
# Painel
# ---------------------------------------------------------------------------------------------------

func indisponiveis() -> Dictionary:
	return Efeitos.indisponiveis(renderizador)


## As configurações do contrato que aparecem no painel da Godot: a Godot tem, este projeto já aplica e o
## renderizador atual consegue. O resto não aparece (contrato v2: só o que a engine tem).
func configuracoes_visiveis() -> Array:
	var ind := indisponiveis()
	var lista := []
	for c in painel_json["configuracoes"]:
		if c["tem"].get("godot") == true and c["id"] in Efeitos.IMPLEMENTADAS and not ind.has(c["id"]):
			lista.append(c)
	return lista


## Opções de uma configuração de escolha que a Godot tem, na ordem do contrato: id -> rótulo.
func opcoes_da_godot(c: Dictionary) -> Dictionary:
	var ind := indisponiveis()
	var todas: Dictionary = c.get("opcoes_por_engine", {}).get("godot", c.get("opcoes", {}))
	var tem: Dictionary = c.get("opcoes_tem", {})
	var d := {}
	for op in todas:
		if tem.has(op) and tem[op].get("godot") != true:
			continue
		if ind.has("%s:%s" % [c["id"], op]):
			continue
		d[op] = todas[op]
	return d


func aplicar_preset(id: String) -> void:
	var valores: Dictionary = painel_json["presets"][id]["valores"]
	var tema: String = str(valores.get("tema", estado.get("tema", "escuro")))
	if tema == "padrao":
		tema = "escuro"
	for c in configuracoes_visiveis():
		var cid: String = c["id"]
		if valores.has(cid) and str(valores[cid]) == "melhor":
			estado[cid] = melhor_aa()
		elif valores.has(cid) and str(valores[cid]) == "padrao":
			var pad = padrao_no_tema(c, tema)
			estado[cid] = pad if pad != null else (1.0 if c["tipo"] == "valor" else (opcoes_da_godot(c).keys()[0] if c["tipo"] == "escolha" else false))
		elif valores.has(cid):
			estado[cid] = valores[cid]
		elif not estado.has(cid):
			if c["tipo"] == "valor":
				var pad = c.get("padrao_por_tema", {}).get(tema, c.get("padrao", 1.0))
				estado[cid] = pad if pad != null else 1.0
			else:
				estado[cid] = false if c["tipo"] == "liga" else opcoes_da_godot(c).keys()[0]
	preset_origem = id
	personalizado = false
	Efeitos.aplicar(self, estado)
	painel.atualizar()
	_sincronizar_transform_camera()


## O padrão de uma configuração num tema: o ajuste da Godot (calibracao.godot.<tema>.ajuste), senão o
## padrao_por_tema do contrato, senão o padrao. null quando o contrato não dá nenhum.
func padrao_no_tema(c: Dictionary, tema: String):
	var cal_tema = painel_json.get("calibracao", {}).get("godot", {}).get(tema, {})
	var ajuste: Dictionary = cal_tema.get("ajuste", {}) if cal_tema is Dictionary else {}
	return ajuste.get(c["id"], c.get("padrao_por_tema", {}).get(tema, c.get("padrao")))


## Trocar o tema volta ao padrão do tema novo tudo o que o contrato dá por tema (exposição e rugosidade
## do piso), como o ConfigGrafica::alternar_tema do Bevy.
func _voltar_ao_padrao_do_tema(tema: String) -> void:
	for c in configuracoes_visiveis():
		if c.has("padrao_por_tema"):
			var pad = padrao_no_tema(c, tema)
			if pad != null:
				estado[c["id"]] = pad


func ativar_personalizado() -> void:
	if personalizado:
		return
	personalizado = true
	painel.atualizar()


## O "melhor" AA da Alta (contrato v3, aa_melhor): o da Godot no renderizador atual.
func melhor_aa() -> String:
	var m = painel_json["aa_melhor"]["godot"]
	return m.get(renderizador, "msaa") if m is Dictionary else str(m)


func mudar_chave(id: String, valor) -> void:
	if not estado.has(id) or estado[id] == valor:
		return
	estado[id] = valor
	if id == "tema":
		_voltar_ao_padrao_do_tema(str(valor))
	personalizado = true
	Efeitos.aplicar(self, estado)
	painel.atualizar()
	if id == "estudio":
		_sincronizar_transform_camera()


# ---------------------------------------------------------------------------------------------------
# Sorteio e medida
# ---------------------------------------------------------------------------------------------------

## A física já calcula; o relógio do sorteio começa quando o primeiro bloco de quadros chega (antes
## dele, todo pedido de quadro seria uma espera que só repete o quadro inicial).
func _comecar_a_tocar() -> void:
	tocando = false
	esperando_bloco = true
	_tocar_inicio_pendente = true
	_conclusao_tocada = false
	for g in globos_cena:
		g["sorteado_ant"] = 0
		g["estado_ant"] = -1


func iniciar_sorteio() -> void:
	_garantir_musica_web()
	if tocando or esperando_bloco:
		return
	_comecar_a_tocar()


func reiniciar() -> void:
	medida.descartar()
	tocando = false
	pausado = false
	tempo_sim_s = 0.0
	esperando_bloco = false
	_tocar_inicio_pendente = false
	_conclusao_tocada = false
	cam2_captura_ativa = false
	cam2_cauda_s = 0.0
	for k in n_globos:
		fisica.reiniciar_slot(k)
		var inst: Dictionary = globos_cena[k]
		inst["sorteado_ant"] = 0
		inst["estado_ant"] = -1
		inst["quadro_aplicado_t"] = -1.0
		_atualizar_tv_2d_globo(inst, 0)
	if painel:
		painel.atualizar_cam2()
		painel.atualizar_benchmark()
	atualizar_tvs_e_cam2()


func medir() -> void:
	_garantir_musica_web()
	if reproducao_info.get("ativo", false) or semente_cli > 0:
		# A medida do benchmark exige os casos de referência 1..N (para bater o digest esperado).
		reproducao_info["ativo"] = false
		semente_cli = -1
		for k in n_globos:
			var ref_sem := str(painel_json["medida"]["semente"]) if k == 0 else str(fisica.semente_referencia(k))
			globos_cena[k]["semente_str"] = ref_sem
			globos_cena[k]["semente"] = int(ref_sem)
			fisica.iniciar_slot_str(k, ref_sem, 0.0)
		if painel:
			painel.atualizar_globos()
	reiniciar()
	escala_tempo = 1.0
	pausado = false
	_comecar_a_tocar()
	medida.preparar(self)
	if painel:
		painel.atualizar_benchmark()


func tempo_do_sorteio() -> float:
	return tempo_sim_s if tocando else 0.0


func _todos_slots_prontos() -> bool:
	for k in n_globos:
		if float(fisica.metricas_slot(k)["calculado_s"]) < BLOCO_INICIAL_S:
			return false
	return n_globos > 0


func _process(delta: float) -> void:
	if captura != "" and quadros_desenhados >= 3 and (tempo_do_sorteio() >= captura_em or (fisica == null and Time.get_ticks_msec() > 3000)):
		var vp: Viewport = oraculo_vp if oraculo_vp else get_viewport()
		vp.get_texture().get_image().save_png(captura)
		print("captura: ", captura)
		captura = ""
		if fisica:
			fisica.encerrar()
		get_tree().quit()
		return
	if fisica == null:
		return
	if marcas_ms["fisica_pronta"] == null and _todos_slots_prontos():
		marcas_ms["fisica_pronta"] = _agora_carga_ms()
	if esperando_bloco and _todos_slots_prontos():
		esperando_bloco = false
		tocando = true
		tempo_sim_s = 0.0
		inicio_us = Time.get_ticks_usec()
		if _tocar_inicio_pendente:
			_tocar_inicio_pendente = false
			_tocar_sfx(audio_sfx_inicio)
		if medida.preparada:
			medida.comecar(self)
	elif tocando:
		if medida.rodando:
			tempo_sim_s = (Time.get_ticks_usec() - inicio_us) / 1e6
		elif not pausado:
			tempo_sim_s += delta * escala_tempo
	var t := tempo_do_sorteio()
	var antes := Time.get_ticks_usec()
	for k in n_globos:
		var inst: Dictionary = globos_cena[k]
		var qk: PackedFloat64Array = fisica.quadro_em_slot(k, t)
		inst["quadro"] = qk
		if k == 0:
			quadro_atual = qk
		if qk.size() > 0 and (tocando or float(inst["quadro_aplicado_t"]) != float(qk[0])):
			_aplicar_quadro_globo(inst, qk)
			inst["quadro_aplicado_t"] = float(qk[0])
	medida.ffi((Time.get_ticks_usec() - antes) / 1.0)
	_atualizar_eventos_sorteio_e_cam2(delta)
	if medida.rodando:
		var cam: int = int(t / painel_json["medida"]["troca_de_camera_s"]) % CAMERAS_V4.size()
		if cam != camera_atual:
			definir_camera(cam)
		if nome_camera_atual() == "geral_movel":
			_atualizar_camera_movel(t)
		medida.quadro(self, t)
	else:
		if cam_movel_t >= 0.0:
			cam_movel_t += delta
			_atualizar_camera_movel(cam_movel_t)
		_processar_camera_livre(delta)
	quadros_desenhados += 1
	if primeiro_quadro_s < 0 and quadros_desenhados == 2:
		primeiro_quadro_s = Time.get_ticks_msec() / 1000.0
		marcas_ms["primeiro_quadro"] = _agora_carga_ms()
	painel.quadro(t, delta)


func _processar_camera_livre(dt: float) -> void:
	var mexeu := false
	if Input.is_key_pressed(KEY_A):
		cam_yaw -= 1.2 * dt
		mexeu = true
	if Input.is_key_pressed(KEY_D):
		cam_yaw += 1.2 * dt
		mexeu = true
	var vel_pan := 0.8 * dt * maxf(0.4, cam_distancia / 2.0)
	if Input.is_key_pressed(KEY_LEFT):
		cam_alvo.x -= vel_pan
		mexeu = true
	if Input.is_key_pressed(KEY_RIGHT):
		cam_alvo.x += vel_pan
		mexeu = true
	if Input.is_key_pressed(KEY_UP):
		cam_alvo.y += vel_pan
		mexeu = true
	if Input.is_key_pressed(KEY_DOWN):
		cam_alvo.y -= vel_pan
		mexeu = true
	if mexeu:
		cam_movel_t = -1.0
		_sincronizar_transform_camera()


func _aplicar_quadro_globo(inst: Dictionary, q: PackedFloat64Array) -> void:
	if q.size() < Cena.QUADRO_BOLAS + Cena.BOLAS * 7:
		return
	var poses := Cena.pose_das_pecas(cena, q, inst["originais"])
	var g_pecas: Dictionary = inst["pecas"]
	for nome in poses:
		var no: Node3D = g_pecas[nome]
		no.position = poses[nome]["posicao"]
		no.quaternion = poses[nome]["rotacao"]
		no.scale = poses[nome]["escala"]
	var base_idx: int = int(inst["slot"]) * Cena.BOLAS
	var off_x: float = (inst["raiz"] as Node3D).position.x
	for k in Cena.BOLAS:
		var i := Cena.QUADRO_BOLAS + k * 7
		var quat := Quaternion(q[i + 3], q[i + 4], q[i + 5], q[i + 6]).normalized()
		bolas_mm.set_instance_transform(base_idx + k, Transform3D(Basis(quat), Vector3(q[i] + off_x, q[i + 1], q[i + 2])))


func _atualizar_eventos_sorteio_e_cam2(dt: float) -> void:
	var houve_captura := false
	var todos_terminaram := n_globos > 0
	var algum_capturando := false
	var globo_capturando := -1
	var mudou_tv_globo := false
	for k in n_globos:
		var inst: Dictionary = globos_cena[k]
		var q: PackedFloat64Array = inst["quadro"]
		if q.size() < 14:
			todos_terminaram = false
			continue
		var est := int(q[1])
		var n_sort := int(q[7])
		if n_sort > inst["sorteado_ant"]:
			houve_captura = true
		if est != 8:
			todos_terminaram = false
		var cap_k := est in [4, 5, 6]
		if cap_k:
			inst["cauda_s"] = 0.65
			algum_capturando = true
			if globo_capturando < 0:
				globo_capturando = k
		else:
			inst["cauda_s"] = maxf(0.0, float(inst["cauda_s"]) - dt)
		var novo_cap_k := float(inst["cauda_s"]) > 0.0
		if novo_cap_k != bool(inst["capturando"]):
			inst["capturando"] = novo_cap_k
			mudou_tv_globo = true
		var ultima := int(q[8 + clampi(n_sort - 1, 0, 5)]) if n_sort > 0 else 0
		_atualizar_tv_2d_globo(inst, ultima)
		inst["sorteado_ant"] = n_sort
		inst["estado_ant"] = est
	if houve_captura:
		_tocar_sfx(audio_sfx_captura)
	if todos_terminaram and tocando and not _conclusao_tocada:
		_conclusao_tocada = true
		_tocar_sfx(audio_sfx_conclusao)

	if algum_capturando:
		cam2_cauda_s = 0.65
	else:
		cam2_cauda_s = maxf(0.0, cam2_cauda_s - dt)
	var nova_captura_ativa := cam2_cauda_s > 0.0
	var cam_mesa_on: bool = bool(estado.get("camera_mesa", true))
	var novo_cam2_ativa := cam_mesa_on and (cam2_preview_manual or nova_captura_ativa)
	var mudou_estado_cam2 := (nova_captura_ativa != cam2_captura_ativa) or (novo_cam2_ativa != cam2_ativa) or mudou_tv_globo
	cam2_captura_ativa = nova_captura_ativa
	cam2_ativa = novo_cam2_ativa
	if mudou_estado_cam2:
		if painel:
			painel.atualizar_cam2()
		atualizar_tvs_e_cam2()

	if cam2_vp != null:
		if cam2_ativa:
			# No WebGL2 (gl_compatibility), alternar UPDATE_ONCE/DISABLED quadro a quadro pode deixar o FBO preto;
			# usa UPDATE_ALWAYS enquanto ativa (só durante captura ou [V]; fora disso fica UPDATE_DISABLED = 0 custo).
			cam2_vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS if renderizador == "gl_compatibility" else (SubViewport.UPDATE_ONCE if (quadros_desenhados % 2 == 0 or mudou_estado_cam2) else SubViewport.UPDATE_DISABLED)
		else:
			cam2_vp.render_target_update_mode = SubViewport.UPDATE_DISABLED
		if cam2_ativa and cam2 != null:
			var g_alvo := globo_capturando if globo_capturando >= 0 else globo_focado
			var off := posicao_globo(g_alvo)
			# Aponta fixa para a catraca (TASK-RF-054: enquadramento da câmera física sob o aro).
			cam2_alvo_suave = cam2_alvo_suave.lerp(ALVO_CATRACA_PIP, clampf(8.0 * dt, 0.0, 1.0))
			var dir := (cam2_alvo_suave - PIVO_CAMERA_MESA).normalized()
			cam2.position = off + PIVO_CAMERA_MESA + dir * AVANCO_LENTE_PIP_M
			cam2.look_at(off + cam2_alvo_suave, Vector3.UP)


func atualizar_tvs_e_cam2() -> void:
	if mat_tv_ao_vivo == null or mat_tv_desligada == null:
		return
	var tvs_on: bool = bool(estado.get("tvs_mesa", true)) and bool(estado.get("estudio", true))
	var cam_mesa_on: bool = bool(estado.get("camera_mesa", true))
	for k in globos_cena.size():
		var inst: Dictionary = globos_cena[k]
		var mat: StandardMaterial3D
		if not tvs_on:
			mat = mat_tv_desligada
		elif cam_mesa_on and (bool(inst["capturando"]) or (cam2_preview_manual and k == globo_focado)):
			mat = mat_tv_ao_vivo
		else:
			mat = inst["tv_2d"]["mat"]
		for tela in inst["tv_telas"]:
			(tela as MeshInstance3D).set_surface_override_material(0, mat)


func sorteados_globo(k: int) -> Array[int]:
	var res: Array[int] = []
	if k < 0 or k >= globos_cena.size():
		return res
	var q: PackedFloat64Array = globos_cena[k]["quadro"]
	if q.size() >= 14:
		for i in clampi(int(q[7]), 0, 6):
			res.append(int(q[8 + i]))
	return res


## Separa as bolas já confirmadas dentro da caixa coletora (y < 0.689) da bola atualmente em
## exibição na catraca/calha em V sobre a mesa, igual ao Bevy (placar_tv.rs).
func bolas_placar_globo(k: int) -> Dictionary:
	var confirmadas: Array[int] = []
	var em_exibicao := 0
	if k < 0 or k >= globos_cena.size():
		return {"confirmadas": confirmadas, "em_exibicao": em_exibicao}
	var q: PackedFloat64Array = globos_cena[k]["quadro"]
	if q.size() < Cena.QUADRO_BOLAS + Cena.BOLAS * 7:
		return {"confirmadas": confirmadas, "em_exibicao": em_exibicao}
	for i in clampi(int(q[7]), 0, 6):
		var num := int(q[8 + i])
		if num <= 0 or num > Cena.BOLAS:
			continue
		var y_bola := float(q[Cena.QUADRO_BOLAS + (num - 1) * 7 + 1])
		if y_bola < 0.689:
			confirmadas.append(num)
		else:
			em_exibicao = num
	return {"confirmadas": confirmadas, "em_exibicao": em_exibicao}


func estado_globo(k: int) -> int:
	if k < 0 or k >= globos_cena.size():
		return 0
	var q: PackedFloat64Array = globos_cena[k]["quadro"]
	return int(q[1]) if q.size() >= 2 else 0


func tem_audio_ativo() -> bool:
	return musica_ativa


func tem_tv_ativa() -> bool:
	return bool(estado.get("tvs_mesa", true)) and bool(estado.get("camera_mesa", true))


func _unhandled_input(evento: InputEvent) -> void:
	if painel == null:
		return
	if not medida.rodando:
		if evento is InputEventMouseMotion:
			var mm := evento as InputEventMouseMotion
			if Input.is_mouse_button_pressed(MOUSE_BUTTON_RIGHT):
				cam_movel_t = -1.0
				cam_yaw -= mm.relative.x * 0.005
				cam_pitch = clampf(cam_pitch + mm.relative.y * 0.004, -0.6, 1.3)
				_sincronizar_transform_camera()
				return
			elif Input.is_mouse_button_pressed(MOUSE_BUTTON_MIDDLE):
				cam_movel_t = -1.0
				var fator_pan := 0.0015 * cam_distancia
				cam_alvo.x -= mm.relative.x * fator_pan
				cam_alvo.y += mm.relative.y * fator_pan
				_sincronizar_transform_camera()
				return
		elif evento is InputEventMouseButton and evento.pressed and not painel.mouse_sobre_gaveta():
			var mb := evento as InputEventMouseButton
			var max_dist := 5.65 if bool(estado.get("estudio", true)) else 12.0
			if mb.button_index == MOUSE_BUTTON_WHEEL_UP:
				cam_movel_t = -1.0
				cam_distancia = clampf(cam_distancia * 0.9, 0.40, max_dist)
				_sincronizar_transform_camera()
				return
			elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
				cam_movel_t = -1.0
				cam_distancia = clampf(cam_distancia * 1.1, 0.40, max_dist)
				_sincronizar_transform_camera()
				return
	if evento.is_action_pressed("medir"):
		if modo_reproduzir and not medida.rodando:
			iniciar_sorteio()
		else:
			medir()
	elif evento.is_action_pressed("reiniciar"):
		reiniciar()
	elif evento.is_action_pressed("painel"):
		painel.alternar()
	elif evento.is_action_pressed("desempenho"):
		painel.alternar_desempenho()
	elif evento.is_action_pressed("preset_minima") and not medida.rodando:
		aplicar_preset("minima")
	elif evento.is_action_pressed("preset_media") and not medida.rodando:
		aplicar_preset("media")
	elif evento.is_action_pressed("preset_alta") and not medida.rodando:
		aplicar_preset("alta")
	elif evento is InputEventKey and evento.pressed and not evento.echo:
		var kc: Key = (evento as InputEventKey).physical_keycode
		if kc == KEY_T and not medida.rodando:
			mudar_chave("tema", "claro" if str(estado.get("tema", "escuro")) == "escuro" else "escuro")
			return
		elif kc == KEY_Q:
			alterar_quantidade_globos(1)
			return
		elif kc == KEY_E:
			alterar_quantidade_globos(-1)
			return
		elif kc == KEY_B:
			painel.alternar_placar()
			return
		elif kc == KEY_V:
			cam2_preview_manual = not cam2_preview_manual
			painel.atualizar_cam2()
			atualizar_tvs_e_cam2()
			return
		elif kc == KEY_M:
			alternar_musica()
			return
		elif kc == KEY_MINUS or kc == KEY_KP_SUBTRACT:
			ajustar_volume(-3.0)
			return
		elif kc == KEY_EQUAL or kc == KEY_KP_ADD:
			ajustar_volume(3.0)
			return
		elif kc == KEY_K:
			painel.alternar_atalhos()
			return
		elif kc == KEY_I:
			painel.alternar_info()
			return
		elif kc == KEY_N:
			painel.alternar_benchmark()
			return
		elif kc == KEY_F9:
			painel.alternar_desempenho()
			return
		elif kc == KEY_H or kc == KEY_F10:
			painel.alternar_ocultar_toda_ui()
			return
		elif kc == KEY_P:
			alternar_pausar()
			return
		elif kc == KEY_C:
			alternar_camera_lenta()
			return
		elif kc == KEY_ESCAPE:
			painel.fechar_painel_aberto()
			return
	if evento.is_action_pressed("camera"):
		proxima_camera(-1 if Input.is_key_pressed(KEY_SHIFT) else 1)
	elif evento.is_action_pressed("camera_8") and not medida.rodando:
		# Tecla 0: visão geral (grupo geral)
		grupo_geral = true
		indice_no_grupo = 0
		definir_camera_por_nome(GRUPO_GERAL[0])
	elif evento.is_action_pressed("camera_9") and not medida.rodando:
		# Tecla X / Shift+X: próxima / anterior câmera do grupo atual
		proxima_camera(-1 if Input.is_key_pressed(KEY_SHIFT) else 1)
	else:
		for k in MAX_GLOBOS:
			if InputMap.has_action("camera_%d" % (k + 1)) and evento.is_action_pressed("camera_%d" % (k + 1)) and not medida.rodando:
				focar_globo(k)
				return


func _notification(o: int) -> void:
	if o == NOTIFICATION_WM_CLOSE_REQUEST and fisica != null:
		fisica.encerrar()
