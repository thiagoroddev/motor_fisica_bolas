# Laboratório do E11 · F2a (TASK-SPIKE-012): cada chave do painel.json ligada ao recurso da Godot.
#
# O que a Godot não tem embutido fica desligado no painel com o motivo (regra do plano do E11: escrever
# o efeito à mão mediria o código da fatia, não a engine).
extends RefCounted

const SEM_NO_MOTOR := "a Godot não tem embutido (só por efeito de compositor escrito à mão)"
const SO_FORWARD := "o renderizador Mobile não tem"


## Chave (ou chave:escolha) -> motivo, pelo renderizador.
static func indisponiveis(renderizador: String) -> Dictionary:
	var d := {
		"nitidez": "a Godot só tem nitidez junto do FSR (fsr_sharpness), não sozinha",
		"movimento": SEM_NO_MOTOR,
		"vinheta": SEM_NO_MOTOR,
		"aberracao": SEM_NO_MOTOR,
	}
	if renderizador != "forward_plus":
		for c in ["neblina", "ssao", "ssr", "gi"]:
			d[c] = SO_FORWARD
		d["aa:temporal"] = SO_FORWARD + " (TAA e FSR2)"
		d["escalonador:qualidade"] = SO_FORWARD + " FSR2; usa o FSR 1"
		d["escalonador:desempenho"] = SO_FORWARD + " FSR2; usa o FSR 1"
	return d


## Aplica o estado inteiro. Devolve o estado efetivo (o que a engine pôde ligar).
static func aplicar(p: Node3D, e: Dictionary) -> Dictionary:
	var ind := indisponiveis(p.renderizador)
	var ef := {}
	for chave in e:
		var v = e[chave]
		if ind.has(chave) and v is bool:
			v = false
		ef[chave] = v
	var forward: bool = p.renderizador == "forward_plus"

	# Cena e luzes.
	p.estudio.visible = ef["estudio"]
	for nome in ["softbox_esq", "softbox_dir", "telao"]:
		p.luzes[nome].visible = ef["luzes_area"]
	for nome in ["show_esq", "show_dir", "banho_esq", "banho_dir"]:
		p.luzes[nome].visible = ef["luzes_show"]
	# A pontual do neon é uma luz de show do app: acende com o neon e com as luzes de show.
	p.luzes["neon_globo"].visible = ef["neon"] and ef["luzes_show"]
	for m in p.materiais_neon:
		m.emission_enabled = ef["neon"]
	for l in p.luzes_sombra:
		l.shadow_enabled = ef["sombras"]
		l.shadow_contact_shadows_allow = ef["sombras_contato"]
	var amb: Environment = p.ambiente
	if ef["ibl"]:
		amb.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
		amb.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	else:
		# Sem o IBL fica a luz ambiente constante do tema escuro do app (como no Babylon).
		amb.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		amb.ambient_light_color = Color(0.55, 0.7, 0.95)
		amb.ambient_light_energy = 14.0 * p.fator
		amb.reflected_light_source = Environment.REFLECTION_SOURCE_DISABLED

	# Atmosfera.
	amb.volumetric_fog_enabled = ef["neblina"]
	p.neblina.visible = ef["neblina"]
	amb.ssao_enabled = ef["ssao"]
	amb.ssr_enabled = ef["ssr"]
	amb.sdfgi_enabled = ef["gi"]
	amb.ssil_enabled = ef["gi"]

	# Imagem.
	amb.glow_enabled = ef["bloom"]
	amb.adjustment_enabled = ef["saturacao"]
	p.atributos.dof_blur_far_enabled = ef["dof"]
	p.atributos.dof_blur_near_enabled = ef["dof"]
	focar_dof(p)
	var vp: Viewport = p.get_viewport()
	vp.use_debanding = ef["deband"]
	var aa: String = ef["aa"]
	if ind.has("aa:" + aa):
		aa = "msaa"
	ef["aa"] = aa
	vp.msaa_3d = Viewport.MSAA_4X if aa in ["msaa", "msaa_fxaa"] else Viewport.MSAA_DISABLED
	vp.screen_space_aa = {"fxaa": Viewport.SCREEN_SPACE_AA_FXAA, "msaa_fxaa": Viewport.SCREEN_SPACE_AA_FXAA, "smaa": Viewport.SCREEN_SPACE_AA_SMAA}.get(aa, Viewport.SCREEN_SPACE_AA_DISABLED)
	vp.use_taa = aa == "temporal" and forward

	# Engine e tela: o escalonador da Godot é o FSR2 (Forward+) ou o FSR 1 (Mobile); a escala multiplica.
	var escala := float(ef["escala"])
	match ef["escalonador"]:
		"qualidade", "desempenho":
			vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_FSR2 if forward else Viewport.SCALING_3D_MODE_FSR
			vp.scaling_3d_scale = escala * (0.67 if ef["escalonador"] == "qualidade" else 0.5)
		_:
			vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_BILINEAR
			vp.scaling_3d_scale = escala
	p.set_meta("efeitos_efetivos", ef)
	return ef


## Profundidade de campo: foco no alvo da câmera atual.
static func focar_dof(p: Node3D) -> void:
	if p.atributos == null:
		return
	var c: Dictionary = p.cena["cameras"][p.camera_atual]
	var distancia := Cena._v(c["posicao"]).distance_to(Cena._v(c["alvo"]))
	p.atributos.dof_blur_far_distance = distancia + 0.6
	p.atributos.dof_blur_far_transition = 2.0
	p.atributos.dof_blur_near_distance = maxf(distancia - 0.8, 0.1)
	p.atributos.dof_blur_near_transition = 0.5
	p.atributos.dof_blur_amount = 0.03
