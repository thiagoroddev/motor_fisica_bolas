# Benchmark de engines (E11 · F2a, TASK-SPIKE-012; contrato v2 desde a TASK-SPIKE-019): o painel de
# gráficos, montado do painel.json v2 só com o que a Godot tem.
#
# Mobile first: barra de botões embaixo (Medir, Reiniciar, Câmera, os três presets, Painel), que quebra
# linha em tela estreita, e a gaveta das chaves à direita, com rolagem. Toda ação tem tecla e botão.
# Os textos respeitam a área segura do aparelho. A escala da interface vem da densidade da tela
# (DPI / 160, o dp do Android): o botão tem o mesmo tamanho físico no celular e no desktop.
extends CanvasLayer

const TECLAS := {
	"Espaço": KEY_SPACE, "R": KEY_R, "G": KEY_G, "F": KEY_F, "1": KEY_1, "2": KEY_2, "3": KEY_3,
	"F1": KEY_F1, "F2": KEY_F2, "F3": KEY_F3, "F4": KEY_F4, "T": KEY_T, "Q": KEY_Q, "E": KEY_E,
}
## Ações do contrato (v3: teclas do app Bevy, iguais em toda engine) que este projeto já faz. Tema e
## globos chegam na TASK-SPIKE-017 e na TASK-SPIKE-021; até lá não aparecem.
const ACOES_IMPLEMENTADAS := ["medir", "reiniciar", "painel", "desempenho", "preset_minima", "preset_media", "preset_alta", "camera"]
const ALTURA_BOTAO := 44

var p: Node3D
var json: Dictionary
var raiz: Control
var topo: Label
var estado_txt: Label
var gaveta: PanelContainer
var controles := {}  # id -> CheckButton | OptionButton
var botoes_preset := {}
var campo_servidor: LineEdit
var _fps_janela := PackedFloat64Array()
var _ultimo_us := 0
var _fps := 0.0
var _ultimo_texto_ms := 0


func montar(principal: Node3D, painel_json: Dictionary) -> void:
	p = principal
	json = painel_json
	_registrar_acoes()
	if p.escala_ui > 0:
		get_window().content_scale_factor = p.escala_ui
	elif p.plataforma == "android":
		get_window().content_scale_factor = clampf(DisplayServer.screen_get_dpi() / 160.0, 1.0, 4.0)
	raiz = Control.new()
	raiz.set_anchors_preset(Control.PRESET_FULL_RECT)
	raiz.mouse_filter = Control.MOUSE_FILTER_IGNORE
	add_child(raiz)
	var margem := MarginContainer.new()
	margem.set_anchors_preset(Control.PRESET_FULL_RECT)
	margem.mouse_filter = Control.MOUSE_FILTER_IGNORE
	raiz.add_child(margem)
	_aplicar_area_segura(margem)
	get_viewport().size_changed.connect(func() -> void: _aplicar_area_segura(margem))

	var coluna := VBoxContainer.new()
	coluna.mouse_filter = Control.MOUSE_FILTER_IGNORE
	margem.add_child(coluna)
	topo = Label.new()
	topo.add_theme_constant_override("outline_size", 4)
	topo.add_theme_color_override("font_outline_color", Color.BLACK)
	topo.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	coluna.add_child(topo)
	var meio := HBoxContainer.new()
	meio.size_flags_vertical = Control.SIZE_EXPAND_FILL
	meio.mouse_filter = Control.MOUSE_FILTER_IGNORE
	coluna.add_child(meio)
	var vazio := Control.new()
	vazio.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	vazio.mouse_filter = Control.MOUSE_FILTER_IGNORE
	meio.add_child(vazio)
	gaveta = _montar_gaveta()
	meio.add_child(gaveta)
	var barra := HFlowContainer.new()
	barra.alignment = FlowContainer.ALIGNMENT_CENTER
	coluna.add_child(barra)
	for a in _acoes():
		var b := Button.new()
		var teclas: Array = a["teclas"]
		b.text = "%s (%s)" % [a["rotulo"], teclas[0] if teclas.size() == 1 else "%s–%s" % [teclas[0], teclas[-1]]]
		b.custom_minimum_size = Vector2(0, ALTURA_BOTAO)
		b.focus_mode = Control.FOCUS_NONE
		b.pressed.connect(_acao.bind(a["id"]))
		barra.add_child(b)
		if a["id"].begins_with("preset_"):
			botoes_preset[a["id"].substr(7)] = b
	# A gaveta começa aberta no desktop e fechada no celular, para a cena aparecer.
	gaveta.visible = p.plataforma == "desktop"


func _acoes() -> Array:
	return json["acoes"].filter(func(a): return a["id"] in ACOES_IMPLEMENTADAS)


## Uma ação por tecla quando a ação tem várias (camera: F1 a F4 -> camera_1 a camera_4); o botão na tela
## usa a ação com o id do contrato (a câmera passa para a próxima).
func _registrar_acoes() -> void:
	for a in _acoes():
		var id: String = a["id"]
		var teclas: Array = a["teclas"]
		if not InputMap.has_action(id):
			InputMap.add_action(id)
		for i in teclas.size():
			var acao := id if teclas.size() == 1 else "%s_%d" % [id, i + 1]
			if not InputMap.has_action(acao):
				InputMap.add_action(acao)
			var ev := InputEventKey.new()
			ev.physical_keycode = TECLAS[teclas[i]]
			InputMap.action_add_event(acao, ev)


func _acao(id: String) -> void:
	var ev := InputEventAction.new()
	ev.action = id
	ev.pressed = true
	p._unhandled_input(ev)


func _aplicar_area_segura(margem: MarginContainer) -> void:
	var segura := DisplayServer.get_display_safe_area()
	var tela := DisplayServer.screen_get_size()
	var escala := get_viewport().get_visible_rect().size.x / maxf(1.0, get_viewport().get_window().size.x)
	var folga := 8
	margem.add_theme_constant_override("margin_left", folga + int(segura.position.x * escala) if p.plataforma == "android" else folga)
	margem.add_theme_constant_override("margin_top", folga + int(segura.position.y * escala) if p.plataforma == "android" else folga)
	margem.add_theme_constant_override("margin_right", folga + int((tela.x - segura.end.x) * escala) if p.plataforma == "android" else folga)
	margem.add_theme_constant_override("margin_bottom", folga + int((tela.y - segura.end.y) * escala) if p.plataforma == "android" else folga)


func _montar_gaveta() -> PanelContainer:
	var g := PanelContainer.new()
	g.custom_minimum_size = Vector2(minf(320, get_viewport().get_visible_rect().size.x - 24), 0)
	var estilo := StyleBoxFlat.new()
	estilo.bg_color = Color(0.05, 0.06, 0.09, 0.88)
	estilo.set_content_margin_all(10)
	estilo.set_corner_radius_all(6)
	g.add_theme_stylebox_override("panel", estilo)
	var rolagem := ScrollContainer.new()
	rolagem.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	g.add_child(rolagem)
	var lista := VBoxContainer.new()
	lista.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	rolagem.add_child(lista)
	estado_txt = Label.new()
	estado_txt.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	estado_txt.custom_minimum_size = Vector2(minf(290, get_viewport().get_visible_rect().size.x - 60), 0)
	lista.add_child(estado_txt)
	var visiveis: Array = p.configuracoes_visiveis()
	for grupo in json["grupos"]:
		var do_grupo := visiveis.filter(func(c: Dictionary) -> bool: return c["grupo"] == grupo["id"])
		if do_grupo.is_empty():
			continue
		var t := Label.new()
		t.text = grupo["rotulo"]
		t.add_theme_color_override("font_color", Color(0.45, 0.8, 1.0))
		lista.add_child(t)
		for c in do_grupo:
			var id: String = c["id"]
			if c["tipo"] == "escolha":
				var linha := HBoxContainer.new()
				var r := Label.new()
				r.text = c["rotulo"]
				r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				r.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
				linha.add_child(r)
				var o := OptionButton.new()
				# Sem esticar até o item mais longo: em tela de celular a linha passaria da borda.
				o.fit_to_longest_item = false
				o.clip_text = true
				o.custom_minimum_size = Vector2(130, ALTURA_BOTAO)
				o.focus_mode = Control.FOCUS_NONE
				var opcoes: Dictionary = p.opcoes_da_godot(c)
				var i := 0
				for valor in opcoes:
					o.add_item(opcoes[valor], i)
					o.set_item_metadata(i, valor)
					i += 1
				o.item_selected.connect(func(i: int) -> void: p.mudar_chave(id, o.get_item_metadata(i)))
				linha.add_child(o)
				lista.add_child(linha)
				controles[id] = o
			else:
				var b := CheckButton.new()
				b.text = c["rotulo"]
				# Rótulo longo quebra linha em vez de alargar a gaveta além da tela.
				b.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
				b.custom_minimum_size = Vector2(0, ALTURA_BOTAO)
				b.focus_mode = Control.FOCUS_NONE
				b.toggled.connect(func(v: bool) -> void: p.mudar_chave(id, v))
				lista.add_child(b)
				controles[id] = b
	var t2 := Label.new()
	t2.text = "Medidas"
	t2.add_theme_color_override("font_color", Color(0.45, 0.8, 1.0))
	lista.add_child(t2)
	campo_servidor = LineEdit.new()
	campo_servidor.text = FileAccess.get_file_as_string("res://servidor.txt").strip_edges() if FileAccess.file_exists("res://servidor.txt") else "http://127.0.0.1:8093"
	campo_servidor.custom_minimum_size = Vector2(0, ALTURA_BOTAO)
	lista.add_child(campo_servidor)
	var auto := Button.new()
	auto.text = "Autoteste da física (10 sorteios)"
	auto.custom_minimum_size = Vector2(0, ALTURA_BOTAO)
	auto.focus_mode = Control.FOCUS_NONE
	auto.pressed.connect(func() -> void: p.fisica.autoteste_iniciar())
	lista.add_child(auto)
	return g


func servidor() -> String:
	return campo_servidor.text.strip_edges().trim_suffix("/")


func alternar() -> void:
	gaveta.visible = not gaveta.visible


## O painel de desempenho (tecla F). Por ora é a linha do topo; os campos do contrato chegam na TASK-SPIKE-017.
func alternar_desempenho() -> void:
	topo.visible = not topo.visible


## Põe os controles no estado do principal, sem disparar os sinais.
func atualizar() -> void:
	for id in controles:
		var c = controles[id]
		if c is CheckButton:
			c.set_pressed_no_signal(p.estado[id])
		else:
			for i in c.item_count:
				if c.get_item_metadata(i) == p.estado[id]:
					c.select(i)
	for id in botoes_preset:
		botoes_preset[id].modulate = Color(0.5, 1, 0.6) if id == p.preset_origem and not p.personalizado else Color.WHITE


func quadro(t: float) -> void:
	var agora := Time.get_ticks_usec()
	if _ultimo_us > 0:
		_fps_janela.append((agora - _ultimo_us) / 1e6)
	_ultimo_us = agora
	var soma := 0.0
	for x in _fps_janela:
		soma += x
	if soma >= 1.0:
		_fps = _fps_janela.size() / soma
		_fps_janela.clear()
	if agora / 1000 - _ultimo_texto_ms < 250:
		return
	_ultimo_texto_ms = agora / 1000
	var m: Dictionary = p.fisica.metricas()
	var preset: String = "Personalizado (de %s)" % json["presets"][p.preset_origem]["rotulo"] if p.personalizado else json["presets"][p.preset_origem]["rotulo"]
	topo.text = "Godot %s · %s · %s · %.0f FPS" % [Engine.get_version_info()["string"], p.renderizador, preset, _fps]
	var linhas := [
		"física: %.1f s calculados%s · r %.3f · tela em %.1f s" % [m["calculado_s"], " (fim)" if m["fim"] else "", m["r"], t],
		"câmera: %s%s" % [p.cena["cameras"][p.camera_atual]["nome"], " · medindo %d%%" % int(p.medida.progresso * 100) if p.medida.rodando else ""],
	]
	if m["fim"]:
		var d: String = p.fisica.digest_final()
		linhas.append("digest %s %s" % [d, "= referência" if d == p.fisica.digest_esperado(0) else "≠ referência"])
	var a: Dictionary = p.fisica.autoteste_estado()
	if a["rodando"] or a["feitos"] > 0:
		linhas.append("autoteste: %d/%d iguais de %d%s" % [a["iguais"], a["feitos"], a["total"], (" · divergentes: " + a["divergentes"]) if a["divergentes"] != "" else ""])
	if p.medida.resultado != "":
		linhas.append(p.medida.resultado)
	estado_txt.text = "\n".join(linhas)
