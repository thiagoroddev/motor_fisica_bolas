# Benchmark de engines (E11): cada configuração do contrato v2 (benchmark/contrato/painel.json) ligada ao
# recurso da Godot. TASK-SPIKE-012 criou; TASK-SPIKE-019 passou ao contrato v2.
#
# O painel mostra só o que a Godot tem (tem.godot = true no contrato), o que este arquivo já aplica
# (IMPLEMENTADAS) e o que o renderizador atual consegue (indisponiveis). Os ajustes de valor (forças,
# exposição, saturação, contraste, rugosidade) entram na TASK-SPIKE-017, com a calibração.
extends RefCounted

## O que este arquivo aplica hoje. O resto do contrato que a Godot tem chega na TASK-SPIKE-017.
const IMPLEMENTADAS := [
	"cenario", "vsync", "luz_area", "feixes_volumetricos", "sombras", "sombras_contato", "neon", "ibl",
	"ssr", "ssao", "aa", "tonemapping", "bloom", "dof", "deband", "escala", "sdfgi", "ssil", "escalonador",
]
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
		for c in ["feixes_volumetricos", "ssao", "ssr", "sdfgi", "ssil"]:
			d[c] = SO_FORWARD
		d["aa:taa"] = SO_FORWARD + " (TAA)"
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
	var com_estudio: bool = ef.get("cenario", "estudio_tv") == "estudio_tv"
	p.estudio.visible = com_estudio
	if not ind.has("vsync"):
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_ENABLED if ef.get("vsync", true) else DisplayServer.VSYNC_DISABLED)

	# Iluminação e estúdio.
	for nome in ["softbox_esq", "softbox_dir", "telao"]:
		p.luzes[nome].visible = ef.get("luz_area", false)
	for nome in ["show_esq", "show_dir", "banho_esq", "banho_dir"]:
		p.luzes[nome].visible = com_estudio
	# A pontual do neon é uma luz de show do app: acende com o neon e com o estúdio.
	p.luzes["neon_globo"].visible = ef.get("neon", true) and com_estudio
	for m in p.materiais_neon:
		m.emission_enabled = ef.get("neon", true)
	for l in p.luzes_sombra:
		l.shadow_enabled = ef.get("sombras", false)
		l.shadow_contact_shadows_allow = ef.get("sombras_contato", false)
	var amb: Environment = p.ambiente
	if ef.get("ibl", true):
		amb.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
		amb.reflected_light_source = Environment.REFLECTION_SOURCE_SKY
	else:
		# Sem o IBL fica a luz ambiente constante do tema escuro do app (como no Babylon).
		amb.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
		amb.ambient_light_color = Color(0.55, 0.7, 0.95)
		amb.ambient_light_energy = 14.0 * p.fator
		amb.reflected_light_source = Environment.REFLECTION_SOURCE_DISABLED
	amb.volumetric_fog_enabled = ef.get("feixes_volumetricos", false)
	p.neblina.visible = ef.get("feixes_volumetricos", false)

	# Reflexos e oclusão; exclusivos da Godot.
	amb.ssao_enabled = ef.get("ssao", false)
	amb.ssr_enabled = ef.get("ssr", false)
	amb.sdfgi_enabled = ef.get("sdfgi", false)
	amb.ssil_enabled = ef.get("ssil", false)

	# Pós-processamento.
	var tm: String = ef.get("tonemapping", "aces")
	amb.tonemap_mode = TONEMAPPERS.get(tm, Environment.TONE_MAPPER_ACES)
	# O ACES da Godot divide pelo ACES do branco; com o branco em 16 a curva fica a do ACES fitted.
	amb.tonemap_white = p.BRANCO_ACES if tm == "aces" else 1.0
	amb.glow_enabled = ef.get("bloom", false)
	p.atributos.dof_blur_far_enabled = ef.get("dof", false)
	p.atributos.dof_blur_near_enabled = ef.get("dof", false)
	focar_dof(p)
	var vp: Viewport = p.get_viewport()
	vp.use_debanding = ef.get("deband", false)

	# Antisserrilhado.
	var aa: String = ef.get("aa", "fxaa")
	if ind.has("aa:" + aa):
		aa = "msaa"
	ef["aa"] = aa
	vp.msaa_3d = Viewport.MSAA_4X if aa == "msaa" else Viewport.MSAA_DISABLED
	vp.screen_space_aa = {"fxaa": Viewport.SCREEN_SPACE_AA_FXAA, "smaa": Viewport.SCREEN_SPACE_AA_SMAA}.get(aa, Viewport.SCREEN_SPACE_AA_DISABLED)
	vp.use_taa = aa == "taa" and forward

	# Tela: o escalonador da Godot é o FSR2 (Forward+) ou o FSR 1 (Mobile); a escala multiplica.
	var escala := float(ef.get("escala", "1"))
	match ef.get("escalonador", "nativo"):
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
