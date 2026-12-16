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

const CAMERAS_V4 := ["geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel"]
const GRUPO_GERAL := ["geral_3_4", "geral_frente", "geral_movel"]
const GRUPO_GLOBO1 := ["globo1_frontal", "globo1_catraca", "geral_3_4"]

var ambiente: Environment
var atributos: CameraAttributesPractical
var camera: Camera3D
var camera_atual := 0
var grupo_geral := true
var indice_no_grupo := 0
var cam_alvo := Vector3(0.0, 0.98, 0.05)
var cam_yaw := -0.35
var cam_pitch := 0.10
var cam_distancia := 2.15
var cam_movel_t := -1.0
var estudio: Node3D
var globo: Node3D
var piso_simples: MeshInstance3D
var luzes := {}  # nome -> Light3D
var luzes_base := {}  # nome -> lumens base
var luzes_antes: Array[DirectionalLight3D] = []
var luzes_sombra: Array[Light3D] = []
var materiais_neon := {}  # StandardMaterial3D -> energia
var materiais_por_papel := {}  # papel -> Array[BaseMaterial3D]
var nos_neon_globo: Array[Node3D] = []
var ibl_base := 1.0
var bloom_base := 0.08
var neblina: FogVolume
var bolas: Array[MeshInstance3D] = []
var pecas := {}
var originais := {}

var fisica: Fisica
var tocando := false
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
var oraculo_vp: SubViewport
var captura_em := 3.0
var quadros_desenhados := 0


func _ready() -> void:
	marcas_ms["engine_pronta"] = Time.get_ticks_msec()
	plataforma = "android" if OS.has_feature("android") else ("web" if OS.has_feature("web") else "desktop")
	renderizador = RenderingServer.get_current_rendering_method()
	cena = _ler_json("res://cena/cena.json")
	bola = _ler_json("res://cena/bola/bola.json")
	painel_json = _ler_json("res://painel.json")
	var simulacao: Dictionary = _ler_json("res://cena/globo_stresa.json")["simulacao"]
	passo_hz = simulacao["hz"]
	subpassos = simulacao["subpassos"]
	fator = cena["exposicao"]["fator_linear"]
	var args := _argumentos()

	if args.has("janela"):
		# Diagnóstico do leiaute: janela de tamanho fixo (ex.: 432x936, o retrato do celular).
		var t := String(args["janela"]).split("x")
		get_window().mode = Window.MODE_WINDOWED
		get_window().size = Vector2i(int(t[0]), int(t[1]))
	escala_ui = float(args.get("escala-ui", 0.0))
	captura = args.get("captura", "")
	captura_em = float(args.get("em", 3.0))
	if args.has("oraculo"):
		_montar_oraculo()
		return

	_montar_ambiente()
	if args.has("exposicao"):
		atributos.exposure_sensitivity *= float(args["exposicao"])
	if args.has("branco"):
		ambiente.tonemap_white = float(args["branco"])
	ganho_emissivo = float(args.get("emissivo", GANHO_EMISSIVO))
	_montar_modelos()
	marcas_ms["modelos_carregados"] = Time.get_ticks_msec()
	_montar_luzes()
	_montar_neblina()
	_montar_camera()
	if args.has("camera"):
		definir_camera(int(args["camera"]))
	_montar_bolas()

	fisica = Fisica.new()
	fisica.iniciar(cena_semente(), 0.0)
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
	if args.has("medir"):
		medida.sair_ao_fim = true
		medir()


func cena_semente() -> int:
	return int(painel_json["medida"]["semente"])


func _argumentos() -> Dictionary:
	var a := {}
	for s in OS.get_cmdline_user_args() + OS.get_cmdline_args():
		if not s.begins_with("--"):
			continue
		var kv := s.substr(2).split("=", true, 1)
		a[kv[0]] = kv[1] if kv.size() > 1 else true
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


func _montar_modelos() -> void:
	globo = (load("res://cena/globo.glb") as PackedScene).instantiate()
	estudio = (load("res://cena/estudio.glb") as PackedScene).instantiate()
	add_child(globo)
	add_child(estudio)
	var materiais: Dictionary = cena["tema"]["materiais"]
	var copias := {}
	for raiz in [globo, estudio]:
		for no in raiz.find_children("*", "MeshInstance3D", true, false):
			var malha := no as MeshInstance3D
			var papel := Cena.papel_da_malha(cena, malha.name, malha.get_parent().name)
			if papel.begins_with("neon_globo"):
				nos_neon_globo.append(malha)
			for s in malha.mesh.get_surface_count():
				var m := malha.get_active_material(s) as BaseMaterial3D
				if m == null:
					continue
				if papel != "":
					var chave := "%d·%s" % [m.get_instance_id(), papel]
					if not copias.has(chave):
						copias[chave] = _aplicar_material(m.duplicate(), materiais[papel])
						if papel.begins_with("neon_globo"):
							materiais_neon[copias[chave]] = copias[chave].emission_energy_multiplier
						if not materiais_por_papel.has(papel):
							materiais_por_papel[papel] = []
						materiais_por_papel[papel].append(copias[chave])
					m = copias[chave]
					malha.set_surface_override_material(s, m)
				# O acrílico transparente não projeta sombra (acrilico_sem_sombra no app).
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
	for nome in Cena.NOS_ANIMADOS:
		var no := globo.find_child(nome, true, false) as Node3D
		if no == null:
			push_warning("peça animada ausente: " + nome)
			continue
		pecas[nome] = no
		originais[nome] = {"posicao": no.position, "rotacao": no.quaternion, "escala": no.scale}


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
		if l.get("sombra", false):
			luzes_sombra.append(luz)
		luzes[l["nome"]] = luz
	# Luzes direcionais do modo Só Chão (Mínima), espelho do LuzDirecionalAntes do Bevy.
	for cfg in [[true, Vector3(4.0, 9.0, 5.0), 9000.0], [false, Vector3(-5.0, 6.0, -4.0), 4000.0]]:
		var d := DirectionalLight3D.new()
		d.light_energy = cfg[2] / 1000.0
		d.light_intensity_lux = cfg[2]
		d.position = cfg[1]
		d.shadow_enabled = false
		d.visible = false
		add_child(d)
		d.look_at(Vector3.ZERO, Vector3.UP)
		luzes_antes.append(d)


func _montar_neblina() -> void:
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
	var dir := Vector3(sin(cam_yaw) * cos(cam_pitch), sin(cam_pitch), cos(cam_yaw) * cos(cam_pitch))
	camera.position = cam_alvo + dir * cam_distancia
	camera.look_at(cam_alvo, Vector3.UP)
	Efeitos.focar_dof(self)


func nome_camera_atual() -> String:
	return CAMERAS_V4[camera_atual]


func definir_camera(i: int) -> void:
	camera_atual = posmod(i, CAMERAS_V4.size())
	var nome: String = CAMERAS_V4[camera_atual]
	camera.fov = 40.0
	cam_movel_t = -1.0
	match nome:
		"geral_3_4":
			_aplicar_orbita(Vector3(0.0, 0.98, 0.05), -0.35, 0.10, 2.15)
		"globo1_catraca":
			_aplicar_orbita(Vector3(0.0, 0.80, 0.14), 1.40, 0.06, 0.72)
		"globo1_frontal":
			_aplicar_orbita(Vector3(0.0, 1.05, 0.05), 0.0, 0.04, 2.10)
		"geral_frente":
			_aplicar_orbita(Vector3(0.0, 1.12, -0.30), -0.26, 0.10, 3.85)
		"geral_movel":
			cam_movel_t = 0.0
			_atualizar_camera_movel(0.0)


func _atualizar_camera_movel(t: float) -> void:
	var fase := t / 20.0 * TAU
	var x := -0.6 * cos(fase)
	var yaw := -0.25 * sin(fase)
	_aplicar_orbita(Vector3(x, 1.0, 0.0), yaw, 0.08, 1.9)


func proxima_camera(delta: int = 1) -> void:
	if medida.rodando:
		return
	var grupo := GRUPO_GERAL if grupo_geral else GRUPO_GLOBO1
	indice_no_grupo = posmod(indice_no_grupo + delta, grupo.size())
	definir_camera(CAMERAS_V4.find(grupo[indice_no_grupo]))


func _montar_bolas() -> void:
	var raio: float = bola["raio_m"]
	var esfera := SphereMesh.new()
	esfera.radius = raio
	esfera.height = 2 * raio
	esfera.radial_segments = 40
	esfera.rings = 24
	var material := ShaderMaterial.new()
	material.shader = load("res://bola.gdshader")
	material.set_shader_parameter("glifos", load("res://cena/bola/glifos_sdf.png"))
	var mb: Dictionary = bola.get("material", {}).get("bevy", {})
	material.set_shader_parameter("rugosidade", mb.get("perceptual_roughness", 0.74))
	material.set_shader_parameter("reflectancia", mb.get("reflectance", 0.5))
	esfera.material = material
	var paleta: Dictionary = bola["cores_da_bola"]["paleta_por_final"]
	for k in Cena.BOLAS:
		var b := MeshInstance3D.new()
		b.mesh = esfera
		var n := k + 1
		var cor: Array = paleta[str(n % 10)]
		b.set_instance_shader_parameter("cor_srgb", Vector3(cor[0], cor[1], cor[2]))
		b.set_instance_shader_parameter("numero", n)
		b.position = Vector3(0, -10, 0)
		add_child(b)
		bolas.append(b)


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
	var cal_tema = painel_json.get("calibracao", {}).get("godot", {}).get(tema, {})
	var ajuste: Dictionary = cal_tema.get("ajuste", {}) if cal_tema is Dictionary else {}
	for c in configuracoes_visiveis():
		var cid: String = c["id"]
		if valores.has(cid) and str(valores[cid]) == "melhor":
			estado[cid] = melhor_aa()
		elif valores.has(cid) and str(valores[cid]) == "padrao":
			var pad = ajuste.get(cid, c.get("padrao_por_tema", {}).get(tema, c.get("padrao")))
			estado[cid] = pad if pad != null else (1.0 if c["tipo"] == "valor" else false)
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


## O "melhor" AA da Alta (contrato v3, aa_melhor): o da Godot no renderizador atual.
func melhor_aa() -> String:
	var m = painel_json["aa_melhor"]["godot"]
	return m.get(renderizador, "msaa") if m is Dictionary else str(m)


func mudar_chave(id: String, valor) -> void:
	if not estado.has(id) or estado[id] == valor:
		return
	estado[id] = valor
	personalizado = true
	Efeitos.aplicar(self, estado)
	painel.atualizar()


# ---------------------------------------------------------------------------------------------------
# Sorteio e medida
# ---------------------------------------------------------------------------------------------------

## A física já calcula; o relógio do sorteio começa quando o primeiro bloco de quadros chega (antes
## dele, todo pedido de quadro seria uma espera que só repete o quadro inicial).
func _comecar_a_tocar() -> void:
	tocando = false
	esperando_bloco = true


func reiniciar() -> void:
	medida.descartar()
	fisica.reiniciar()
	_comecar_a_tocar()


func medir() -> void:
	fisica.reiniciar()
	_comecar_a_tocar()
	medida.preparar(self)


func tempo_do_sorteio() -> float:
	return (Time.get_ticks_usec() - inicio_us) / 1e6 if tocando else 0.0


func _process(delta: float) -> void:
	if captura != "" and (tempo_do_sorteio() >= captura_em or (fisica == null and Time.get_ticks_msec() > 3000)):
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
	if esperando_bloco and fisica.metricas()["calculado_s"] >= BLOCO_INICIAL_S:
		esperando_bloco = false
		if marcas_ms["fisica_pronta"] == null:
			marcas_ms["fisica_pronta"] = Time.get_ticks_msec()
		tocando = true
		inicio_us = Time.get_ticks_usec()
		if medida.preparada:
			medida.comecar(self)
	var t := tempo_do_sorteio()
	var antes := Time.get_ticks_usec()
	quadro_atual = fisica.quadro_em(t)
	medida.ffi((Time.get_ticks_usec() - antes) / 1.0)
	_aplicar_quadro(quadro_atual)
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
		marcas_ms["primeiro_quadro"] = Time.get_ticks_msec()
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


func _aplicar_quadro(q: PackedFloat64Array) -> void:
	if q.size() < Cena.QUADRO_BOLAS + Cena.BOLAS * 7:
		return
	var poses := Cena.pose_das_pecas(cena, q, originais)
	for nome in poses:
		var no: Node3D = pecas[nome]
		no.position = poses[nome]["posicao"]
		no.quaternion = poses[nome]["rotacao"]
		no.scale = poses[nome]["escala"]
	for k in bolas.size():
		var i := Cena.QUADRO_BOLAS + k * 7
		bolas[k].position = Vector3(q[i], q[i + 1], q[i + 2])
		bolas[k].quaternion = Quaternion(q[i + 3], q[i + 4], q[i + 5], q[i + 6]).normalized()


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
			if mb.button_index == MOUSE_BUTTON_WHEEL_UP:
				cam_movel_t = -1.0
				cam_distancia = clampf(cam_distancia * 0.9, 0.40, 5.65)
				_sincronizar_transform_camera()
				return
			elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN:
				cam_movel_t = -1.0
				cam_distancia = clampf(cam_distancia * 1.1, 0.40, 5.65)
				_sincronizar_transform_camera()
				return
	if evento.is_action_pressed("medir"):
		medir()
	elif evento.is_action_pressed("reiniciar"):
		reiniciar()
	elif evento.is_action_pressed("painel"):
		painel.alternar()
	elif evento.is_action_pressed("desempenho"):
		painel.alternar_desempenho()
	elif evento.is_action_pressed("preset_minima"):
		aplicar_preset("minima")
	elif evento.is_action_pressed("preset_media"):
		aplicar_preset("media")
	elif evento.is_action_pressed("preset_alta"):
		aplicar_preset("alta")
	elif evento is InputEventKey and evento.pressed and not evento.echo and evento.physical_keycode == KEY_T:
		mudar_chave("tema", "claro" if str(estado.get("tema", "escuro")) == "escuro" else "escuro")
	elif evento.is_action_pressed("camera"):
		proxima_camera(-1 if Input.is_key_pressed(KEY_SHIFT) else 1)
	elif evento.is_action_pressed("camera_8") and not medida.rodando:
		# Tecla 0: visão geral (grupo geral)
		grupo_geral = true
		indice_no_grupo = 0
		definir_camera(CAMERAS_V4.find(GRUPO_GERAL[0]))
	elif evento.is_action_pressed("camera_9") and not medida.rodando:
		# Tecla X / Shift+X: próxima / anterior câmera do grupo atual
		proxima_camera(-1 if Input.is_key_pressed(KEY_SHIFT) else 1)
	elif evento.is_action_pressed("camera_1") and not medida.rodando:
		# Tecla F1: câmeras do globo 1
		grupo_geral = false
		indice_no_grupo = 0
		definir_camera(CAMERAS_V4.find(GRUPO_GLOBO1[0]))


func _notification(o: int) -> void:
	if o == NOTIFICATION_WM_CLOSE_REQUEST and fisica != null:
		fisica.encerrar()
