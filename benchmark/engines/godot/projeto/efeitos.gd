# Benchmark de engines (E11): cada configuração do contrato v4 (benchmark/contrato/painel.json) ligada ao
# recurso da Godot. TASK-SPIKE-012 criou; TASK-SPIKE-019 passou ao contrato v2; TASK-SPIKE-017 atualiza
# para o contrato v4 com tema, ajustes de valor e calibração.
extends RefCounted

const IMPLEMENTADAS := [
	"estudio", "vsync", "tema", "tvs_mesa", "camera_mesa", "luz_area", "area_forca", "holofotes_forca",
	"feixes_volumetricos", "sombras", "filtro_sombras", "sombras_contato", "neon", "neon_forca",
	"cor_led_principal", "cor_led_secundaria", "ibl", "ibl_forca", "rugosidade_piso", "ssr", "ssao",
	"aa", "tonemapping", "bloom", "bloom_forca", "dof", "deband", "exposicao", "saturacao", "contraste",
	"escala", "sdfgi", "ssil", "escalonador", "brilho",
]
const CORES_LED := {
	"ciano": Color(0.06, 0.80, 1.0),
	"ouro": Color(1.0, 0.56, 0.12),
	"magenta": Color(1.0, 0.12, 0.54),
	"esmeralda": Color(0.06, 0.92, 0.46),
	"azul_royal": Color(0.12, 0.36, 1.0),
	"vermelho": Color(1.0, 0.14, 0.12),
	"branco": Color(0.95, 0.97, 1.0),
}
const SO_FORWARD := "o renderizador Mobile não tem"
const TONEMAPPERS := {
	"nenhum": Environment.TONE_MAPPER_LINEAR,
	"aces": Environment.TONE_MAPPER_ACES,
	"agx": Environment.TONE_MAPPER_AGX,
	"reinhard": Environment.TONE_MAPPER_REINHARDT,
	"filmic": Environment.TONE_MAPPER_FILMIC,
}


## Configuração (ou id:opção) -> motivo, pelo renderizador. Vai para o registro da rodada.
static func indisponiveis(renderizador: String) -> Dictionary:
	var d := {}
	if renderizador != "forward_plus":
		var msg := "o renderizador Compatibility (WebGL2) não tem" if renderizador == "gl_compatibility" else SO_FORWARD
		for c in ["feixes_volumetricos", "ssr", "sdfgi", "ssil"]:
			d[c] = msg
		d["aa:taa"] = msg + " (TAA)"
		d["escalonador:qualidade"] = msg + " (FSR2 exclusivo de Forward+)"
		d["escalonador:desempenho"] = msg + " (FSR2 exclusivo de Forward+)"
		if renderizador == "gl_compatibility":
			# No Godot 4.8, SSAO e sombras de contato funcionam nativamente no gl_compatibility;
			# apenas DoF e Screen-Space AA (FXAA/SMAA) são exclusivos de Forward+/Mobile.
			d["dof"] = msg + " (profundidade de campo)"
			d["aa:fxaa"] = msg + " (FXAA)"
			d["aa:smaa"] = msg + " (SMAA)"
		else:
			d["ssao"] = SO_FORWARD
	if OS.has_feature("android") or OS.has_feature("web"):
		d["vsync"] = "a taxa segue a tela; o VSync só se escolhe no desktop"
	return d


## Aplica o estado inteiro. Devolve o estado efetivo (o que a engine pôde aplicar).
static func aplicar(p: Node3D, e: Dictionary) -> Dictionary:
	var ind := indisponiveis(p.renderizador)
	var ef := {}
	for chave in e:
		var v = e[chave]
		if ind.has(chave) and v is bool:
			v = false
		ef[chave] = v
	var forward: bool = p.renderizador == "forward_plus"

	# Tema: o estúdio e as luzes de show vêm juntos com o cenário (no app Bevy os holofotes são do estúdio).
	var com_estudio: bool = ef.get("estudio", true)
	var tema: String = str(ef.get("tema", "escuro"))
	var escuro := tema != "claro"
	p.estudio.visible = com_estudio
	p.piso_simples.visible = not com_estudio
	if not ind.has("vsync"):
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if ef.get("vsync", true) else DisplayServer.VSYNC_DISABLED)

	var cal_tema: Dictionary = p.painel_json.get("calibracao", {}).get("godot", {}).get(tema, {})
	if cal_tema == null:
		cal_tema = {}
	var cal_base: Dictionary = cal_tema.get("base", {}) if cal_tema is Dictionary else {}
	var area_forca := float(ef.get("area_forca", 1.0))
	var holofotes_forca := float(ef.get("holofotes_forca", 1.0))
	var neon_forca := float(ef.get("neon_forca", 1.0))
	var ibl_forca := float(ef.get("ibl_forca", 1.0))
	var bloom_forca := float(ef.get("bloom_forca", 1.0))
	var com_fog: bool = com_estudio and ef.get("feixes_volumetricos", false)
	var com_neon: bool = ef.get("neon", true)
	var c1: Color = CORES_LED.get(str(ef.get("cor_led_principal", "ciano")), CORES_LED["ciano"])
	var c2: Color = CORES_LED.get(str(ef.get("cor_led_secundaria", "ouro")), CORES_LED["ouro"])

	# Iluminação e estúdio (espelho de aplicar_modo_cenario + aplicar_config_grafica do Bevy).
	for d_idx in p.luzes_antes.size():
		var d: DirectionalLight3D = p.luzes_antes[d_idx]
		d.visible = not com_estudio
		d.shadow_enabled = (not com_estudio) and (d_idx == 0) and ef.get("sombras", false)

	for nome in ["softbox_esq", "softbox_dir", "telao"]:
		p.luzes[nome].visible = com_estudio and ef.get("luz_area", false)
		p.luzes[nome].light_intensity_lumens = p.luzes_base.get(nome, p.luzes[nome].light_intensity_lumens) * area_forca
	p.luzes["softbox_esq"].light_color = Color(0.96, 0.92, 0.86) if escuro else Color(1.0, 0.98, 0.95)
	p.luzes["softbox_dir"].light_color = c1.linear_to_srgb() if escuro else Color(0.88, 0.95, 1.0)
	p.luzes["telao"].light_color = c1.linear_to_srgb() if escuro else Color(0.65, 0.85, 1.0)

	for nome in ["key", "rim"]:
		if p.luzes.has(nome):
			p.luzes[nome].visible = com_estudio
			var esc_mult := 1.0 if escuro else 1.35
			p.luzes[nome].light_intensity_lumens = p.luzes_base.get(nome, p.luzes[nome].light_intensity_lumens) * esc_mult * holofotes_forca
	for nome in ["show_esq", "show_dir", "banho_esq", "banho_dir"]:
		p.luzes[nome].visible = com_estudio and com_fog
		p.luzes[nome].light_intensity_lumens = p.luzes_base.get(nome, p.luzes[nome].light_intensity_lumens) * (1.0 if escuro else 0.65) * holofotes_forca
	p.luzes["show_esq"].light_color = c1.linear_to_srgb() if escuro else Color(0.90, 0.96, 1.0)
	p.luzes["show_dir"].light_color = c2.linear_to_srgb() if escuro else Color(1.0, 0.96, 0.90)
	p.luzes["banho_esq"].light_color = c2.linear_to_srgb()
	p.luzes["banho_dir"].light_color = c1.linear_to_srgb()

	p.luzes["neon_globo"].visible = com_neon and com_estudio and com_fog
	p.luzes["neon_globo"].light_color = c1.linear_to_srgb()
	p.luzes["neon_globo"].light_intensity_lumens = p.luzes_base.get("neon_globo", p.luzes["neon_globo"].light_intensity_lumens) * (1.0 if escuro else 0.5) * neon_forca
	for no in p.nos_neon_globo:
		no.visible = com_neon
	for l in p.luzes_sombra:
		var ativa_sombra: bool = com_estudio and ef.get("sombras", false) and l.visible
		l.shadow_enabled = ativa_sombra
		l.shadow_contact_shadows_allow = ativa_sombra and ef.get("sombras_contato", false)

	var filtro: String = str(ef.get("filtro_sombras", "hard"))
	var q_sombra: RenderingServer.ShadowQuality = {
		"hard": RenderingServer.SHADOW_QUALITY_HARD,
		"muito_baixo": RenderingServer.SHADOW_QUALITY_SOFT_VERY_LOW,
		"baixo": RenderingServer.SHADOW_QUALITY_SOFT_LOW,
		"medio": RenderingServer.SHADOW_QUALITY_SOFT_MEDIUM,
		"alto": RenderingServer.SHADOW_QUALITY_SOFT_HIGH,
		"ultra": RenderingServer.SHADOW_QUALITY_SOFT_ULTRA,
	}.get(filtro, RenderingServer.SHADOW_QUALITY_HARD)
	RenderingServer.positional_soft_shadow_filter_set_quality(q_sombra)
	RenderingServer.directional_soft_shadow_filter_set_quality(q_sombra)

	var amb: Environment = p.ambiente
	if not com_estudio:
		amb.background_color = Color(0.22, 0.24, 0.28)
	elif escuro:
		amb.background_color = p.FUNDO_SRGB
	else:
		amb.background_color = Color(0.46, 0.51, 0.58)
	if ef.get("ibl", true):
		amb.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
		amb.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
		var ibl_base_val = cal_base.get("ibl_forca", null)
		var ibl_mult: float = float(ibl_base_val) if ibl_base_val is float or ibl_base_val is int else (p.ibl_base * (1.0 if escuro else 2.5))
		if amb.sky and amb.sky.sky_material is PanoramaSkyMaterial:
			(amb.sky.sky_material as PanoramaSkyMaterial).energy_multiplier = ibl_mult * ibl_forca
	else:
		amb.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		if not com_estudio:
			amb.ambient_light_color = Color.WHITE
			amb.ambient_light_energy = 80.0 * p.fator * ibl_forca
		else:
			amb.ambient_light_color = Color(0.55, 0.7, 0.95) if escuro else Color(0.95, 0.96, 1.0)
			amb.ambient_light_energy = (14.0 if escuro else 42.0) * p.fator * ibl_forca
		amb.reflected_light_source = Environment.REFLECTION_SOURCE_DISABLED
	amb.volumetric_fog_enabled = com_fog
	if p.neblina != null:
		p.neblina.visible = com_fog
	_atualizar_materiais_tema(p, ef, escuro, c1, c2, neon_forca, area_forca, holofotes_forca)

	# Reflexos e oclusão; exclusivos da Godot.
	amb.ssao_enabled = ef.get("ssao", false)
	amb.ssr_enabled = ef.get("ssr", false)
	amb.sdfgi_enabled = ef.get("sdfgi", false)
	amb.ssil_enabled = ef.get("ssil", false)

	# Pós-processamento e ajustes de cor/exposição.
	var tm: String = ef.get("tonemapping", "aces")
	amb.tonemap_mode = TONEMAPPERS.get(tm, Environment.TONE_MAPPER_ACES)
	# O ACES da Godot divide pelo ACES do branco; com o branco em 16 a curva fica a do ACES fitted.
	amb.tonemap_white = p.BRANCO_ACES if tm == "aces" else 1.0
	amb.glow_enabled = ef.get("bloom", false)
	var bloom_base_val = cal_base.get("bloom_forca", null)
	var bloom_mult: float = float(bloom_base_val) if bloom_base_val is float or bloom_base_val is int else p.bloom_base
	amb.glow_bloom = bloom_mult * bloom_forca
	var exp_ev := float(ef.get("exposicao", 0.5))
	var exp_mult := pow(2.0, exp_ev - 0.5)
	if p.renderizador == "gl_compatibility":
		# No gl_compatibility, CameraAttributesPractical não atenua luzes físicas:
		# calibra exposição base para igualar a claridade do Forward+ sem estourar o pódio/braços.
		amb.tonemap_exposure = exp_mult * (0.58 if com_estudio else 0.90)
	else:
		amb.tonemap_exposure = 1.0
		p.atributos.exposure_sensitivity = p.NORMALIZACAO_ISO * p.fator * 0.5 * exp_mult
	amb.adjustment_enabled = true
	amb.adjustment_saturation = float(ef.get("saturacao", 1.08))
	amb.adjustment_contrast = float(ef.get("contraste", 1.0))
	amb.adjustment_brightness = float(ef.get("brilho", 1.0))
	p.atributos.dof_blur_far_enabled = ef.get("dof", false)
	p.atributos.dof_blur_near_enabled = ef.get("dof", false)
	focar_dof(p)
	var vp: Viewport = p.get_viewport()
	vp.use_debanding = ef.get("deband", false)

	# Antisserrilhado.
	var aa: String = ef.get("aa", "fxaa")
	if ind.has("aa:" + aa):
		aa = "off" if aa in ["fxaa", "smaa"] else p.melhor_aa()
		if ind.has("aa:" + aa):
			aa = "off"
	ef["aa"] = aa
	vp.msaa_3d = Viewport.MSAA_4X if aa == "msaa" else Viewport.MSAA_DISABLED
	vp.screen_space_aa = {"fxaa": Viewport.SCREEN_SPACE_AA_FXAA, "smaa": Viewport.SCREEN_SPACE_AA_SMAA}.get(aa, Viewport.SCREEN_SPACE_AA_DISABLED)
	vp.use_taa = aa == "taa" and forward

	# Tela: o escalonador da Godot é o FSR2 (Forward+) ou o FSR 1 (Mobile); Compatibility só tem bilinear.
	var escala := float(ef.get("escala", "1"))
	var esc_modo := str(ef.get("escalonador", "nativo"))
	if ind.has("escalonador:" + esc_modo):
		esc_modo = "nativo"
	ef["escalonador"] = esc_modo
	match esc_modo:
		"qualidade", "desempenho":
			vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_FSR2 if forward else Viewport.SCALING_3D_MODE_FSR
			vp.scaling_3d_scale = escala * (0.67 if esc_modo == "qualidade" else 0.5)
		_:
			vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_BILINEAR
			vp.scaling_3d_scale = escala
	p.set_meta("efeitos_efetivos", ef)
	p.atualizar_tvs_e_cam2()
	return ef


## Profundidade de campo: foco no centro do globo focado a partir da câmera atual.
static func focar_dof(p: Node3D) -> void:
	if p.atributos == null or p.camera == null:
		return
	var cam: Camera3D = p.camera
	var centro_globo: Vector3 = p.posicao_globo(p.globo_focado) + Vector3(0.0, 1.05, 0.0)
	var distancia: float = cam.position.distance_to(centro_globo)
	p.atributos.dof_blur_far_distance = distancia + 0.6
	p.atributos.dof_blur_far_transition = 2.0
	p.atributos.dof_blur_near_distance = maxf(distancia - 0.8, 0.1)
	p.atributos.dof_blur_near_transition = 0.5
	p.atributos.dof_blur_amount = 0.04


static func _atualizar_materiais_tema(p: Node3D, ef: Dictionary, escuro: bool, c1: Color, c2: Color, neon_forca: float, area_forca: float, holofotes_forca: float) -> void:
	var rug_piso := float(ef.get("rugosidade_piso", 0.08 if escuro else 0.18))
	var com_ssr: bool = ef.get("ssr", false)
	var com_area: bool = ef.get("luz_area", false)
	var com_neon: bool = ef.get("neon", true)
	var holo_aceso := holofotes_forca > 0.01
	var c1_srgb := c1.linear_to_srgb()
	var c2_srgb := c2.linear_to_srgb()
	var ganho: float = p.ganho_emissivo / p.fator

	for papel in p.materiais_por_papel:
		for m in p.materiais_por_papel[papel]:
			if not (m is StandardMaterial3D):
				continue
			var mat := m as StandardMaterial3D
			match papel:
				"piso":
					mat.albedo_color = Color(0.035, 0.045, 0.072) if escuro else Color(0.24, 0.28, 0.35)
					mat.roughness = rug_piso
					mat.metallic = 0.22 if escuro else 0.08
					mat.clearcoat_enabled = true
					mat.clearcoat = 0.92
					mat.clearcoat_roughness = clampf(rug_piso * 0.55, 0.03, 0.25)
				"podio_topo":
					mat.albedo_color = Color(0.075, 0.095, 0.145) if escuro else Color(0.86, 0.88, 0.91)
					mat.roughness = 0.10 if escuro else 0.20
					mat.metallic = 0.18 if escuro else 0.05
					mat.clearcoat_enabled = true
					mat.clearcoat = 0.88
				"podio_base":
					mat.albedo_color = Color(0.055, 0.072, 0.115) if escuro else Color(0.68, 0.72, 0.78)
					mat.roughness = 0.16 if escuro else 0.24
				"parede":
					mat.albedo_color = Color(0.042, 0.056, 0.092) if escuro else Color(0.54, 0.59, 0.67)
				"teto":
					mat.albedo_color = Color(0.032, 0.042, 0.070) if escuro else Color(0.68, 0.72, 0.78)
				"ripado":
					mat.albedo_color = Color(0.085, 0.105, 0.155) if escuro else Color(0.78, 0.80, 0.84)
				"arco":
					mat.albedo_color = Color(0.16, 0.20, 0.28) if escuro else Color(0.88, 0.90, 0.94)
					mat.metallic = 0.35 if escuro else 0.08
					mat.roughness = 0.16 if escuro else 0.22
				"telao_led":
					var e_telao := Color(0.28, 0.42, 0.68) if escuro else Color(0.72, 0.72, 0.72)
					var maior := maxf(e_telao.r, maxf(e_telao.g, e_telao.b))
					mat.emission_enabled = true
					mat.emission = Color(e_telao.r / maior, e_telao.g / maior, e_telao.b / maior).linear_to_srgb()
					mat.emission_energy_multiplier = maior
					mat.emission_intensity = ganho
				"led_primario":
					var f1 := 5.2 if escuro else 2.8
					mat.albedo_color = c1_srgb
					mat.emission_enabled = true
					mat.emission = c1_srgb
					mat.emission_energy_multiplier = f1
					mat.emission_intensity = ganho
				"led_secundario":
					var f2 := 4.8 if escuro else 2.8
					mat.albedo_color = c2_srgb
					mat.emission_enabled = true
					mat.emission = c2_srgb
					mat.emission_energy_multiplier = f2
					mat.emission_intensity = ganho
				"softbox_luz":
					var f_sb := ((3.6 if escuro else 3.0) * area_forca) if com_area else 0.3
					mat.emission_enabled = true
					mat.emission = Color(1.0, 1.0, 1.03).linear_to_srgb()
					mat.emission_energy_multiplier = f_sb
					mat.emission_intensity = ganho
				"holofote_lente":
					var f_hl := ((4.2 if escuro else 3.0) * holofotes_forca) if holo_aceso else 0.0
					mat.emission_enabled = holo_aceso
					mat.emission = Color(1.0, 0.95, 0.84).linear_to_srgb()
					mat.emission_energy_multiplier = f_hl
					mat.emission_intensity = ganho
				"uplight_lente_primario":
					var f_u1 := ((3.4 if escuro else 2.0) * holofotes_forca) if holo_aceso else 0.0
					mat.albedo_color = c1_srgb
					mat.emission_enabled = holo_aceso
					mat.emission = c1_srgb
					mat.emission_energy_multiplier = f_u1
					mat.emission_intensity = ganho
				"uplight_lente_secundario":
					var f_u2 := ((3.0 if escuro else 1.8) * holofotes_forca) if holo_aceso else 0.0
					mat.albedo_color = c2_srgb
					mat.emission_enabled = holo_aceso
					mat.emission = c2_srgb
					mat.emission_energy_multiplier = f_u2
					mat.emission_intensity = ganho
				"neon_globo_primario":
					var fn1 := (7.2 if escuro else 3.6) * neon_forca
					mat.albedo_color = c1_srgb
					mat.emission_enabled = com_neon
					mat.emission = c1_srgb
					mat.emission_energy_multiplier = fn1
					mat.emission_intensity = ganho
				"neon_globo_secundario":
					var fn2 := (6.0 if escuro else 3.2) * neon_forca
					mat.albedo_color = c2_srgb
					mat.emission_enabled = com_neon
					mat.emission = c2_srgb
					mat.emission_energy_multiplier = fn2
					mat.emission_intensity = ganho
				"acrilico_camara":
					mat.clearcoat_enabled = true
					mat.clearcoat = 0.65 if com_ssr else 0.18
					mat.metallic_specular = 0.42 if com_ssr else 0.16
