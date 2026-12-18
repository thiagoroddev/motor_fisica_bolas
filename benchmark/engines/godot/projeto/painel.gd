# Benchmark de engines (E11 · F2c, TASK-SPIKE-017/021): UI adaptada diretamente do Bevy
# (src/sorteio/mod.rs, graficos_ui.rs, atalhos.rs, benchmark.rs, placar_tv.rs, multi_globo.rs):
# - Topo centralizado: SORTEIO · STRESA | Atalhos [K] | Gráficos [G] | Info [I] | Música [M] | Local/Semente
# - Centro-topo: cartão BENCHMARK DE ENGINES [N] e modal ATALHOS [K]
# - Esquerda: gaveta de gráficos [G] e cartão INFO TÉCNICA [I] ao lado
# - Direita: cartão Desempenho [F/F9], monitor CAM 2 [V] e coluna de placares multi-globo (2..7 globos) [B]
# - Rodapé centralizado: barra de controle (globos [Q]/[E], Iniciar, Pausar [P], Lenta [C], Placar [B], CAM 2 [V])
#   e placar lower-third (1 globo) [B]
extends CanvasLayer

const TECLAS := {
	"Espaço": KEY_SPACE, "R": KEY_R, "G": KEY_G, "F": KEY_F, "1": KEY_1, "2": KEY_2, "3": KEY_3,
	"F1": KEY_F1, "F2": KEY_F2, "F3": KEY_F3, "F4": KEY_F4, "F5": KEY_F5, "F6": KEY_F6, "F7": KEY_F7,
	"0": KEY_0, "X": KEY_X, "T": KEY_T, "Q": KEY_Q, "E": KEY_E,
}
const ACOES_IMPLEMENTADAS := ["medir", "reiniciar", "painel", "desempenho", "preset_minima", "preset_media", "preset_alta", "camera"]
const ALTURA_BOTAO := 30

# Paleta do Bevy (graficos_ui.rs, placar_tv.rs, mod.rs)
const FUNDO_PAINEL := Color(0.055, 0.070, 0.098, 0.90)
const BORDA_PAINEL := Color(0.28, 0.36, 0.48, 0.55)
const FUNDO_BARRA := Color(0.04, 0.06, 0.11, 0.88)
const FUNDO_CARD := Color(0.035, 0.072, 0.155, 0.92)
const COR_CHAMPANHE := Color(0.92, 0.78, 0.48)
const COR_SECAO := Color(0.95, 0.64, 0.24)
const COR_CIANO := Color(0.42, 0.84, 1.0)
const COR_ESPERA := Color(0.98, 0.76, 0.28)
const COR_VIVO := Color(0.22, 0.92, 0.56)
const COR_FIM := Color(0.42, 0.84, 1.0)
const BOTAO_ON := Color(0.92, 0.46, 0.12)
const BOTAO_OFF := Color(0.16, 0.20, 0.27)
const BOTAO_AZUL := Color(0.16, 0.52, 0.86)
const BOTAO_MINI := Color(0.18, 0.23, 0.31)
const BOTAO_HOVER := Color(0.24, 0.30, 0.40)
const COR_ROXO_PERS := Color(0.44, 0.21, 0.78)

var p: Node3D
var json: Dictionary
var raiz: Control
var ocultar_toda_ui := false

# Barra superior pública (igual ao Bevy BarraSuperiorPublica)
var barra_topo_card: PanelContainer
var btn_atalhos_topo: Button
var btn_graficos_topo: Button
var btn_info_topo: Button
var btn_musica_topo: Button
var local_topo_lbl: Label
var selo_origem_lbl: Label

# Cartões flutuantes ([N], [K], [I], [F], [V])
var bench_card: PanelContainer
var bench_texto_lbl: Label
var bench_visivel := true
var atalhos_card: PanelContainer
var info_card: PanelContainer
var info_texto_lbl: Label

var topo: Label
var desempenho_card: PanelContainer
var cam2_card: PanelContainer
var cam2_tex_rect: TextureRect
var cam2_titulo: Label
var estado_txt: Label
var gaveta: PanelContainer
var barra_mobile_card: PanelContainer
var deck_card: PanelContainer
var lbl_qtd_globos: Label
var btn_pausar: Button
var btn_lenta: Button
var placar_1g_card: PanelContainer
var placar_1g_ponto: Panel
var placar_1g_titulo: Label
var placar_1g_sub: Label
var placar_1g_destaque: PanelContainer
var placar_1g_destaque_slot: Dictionary = {}
var placar_1g_slots: Array[Dictionary] = []
var coluna_multi: VBoxContainer
var cards_multi: Array[Dictionary] = []  # {card, btn_foco, status_lbl, destaque_box, destaque_sep, destaque_slot, slots}
var _anim_globos: Array[Dictionary] = []
var placar_visivel := true
var controles := {}  # id -> Button(toggle) | OptionButton | Label
var botoes_preset := {}
var botoes_preset_mobile := {}
var preset_pilula_card: PanelContainer
var preset_pilula_lbl: Label
var campo_servidor: LineEdit
var _frames_1s: Array[Dictionary] = []
var _frames_5s: Array[Dictionary] = []
var _idx_1s := 0
var _idx_5s := 0
var _ultimo_us := 0
var _ultimo_texto_ms := 0
var _pausado_ant := -1
var _lenta_ant := -1


func _estilo(bg: Color, borda: Color, raio: int = 10, margem_h: int = 10, margem_v: int = 8) -> StyleBoxFlat:
	var s := StyleBoxFlat.new()
	s.bg_color = bg
	s.border_color = borda
	s.set_border_width_all(1)
	s.set_corner_radius_all(raio)
	s.content_margin_left = margem_h
	s.content_margin_right = margem_h
	s.content_margin_top = margem_v
	s.content_margin_bottom = margem_v
	return s


func _aplicar_cor_botao(b: Button, fundo: Color, borda: Color = Color(0.95, 0.82, 0.56, 0.28), raio: int = 6, mh: int = 10, mv: int = 4) -> void:
	b.add_theme_stylebox_override("normal", _estilo(fundo, borda, raio, mh, mv))
	b.add_theme_stylebox_override("hover", _estilo(fundo.lightened(0.10), borda, raio, mh, mv))
	b.add_theme_stylebox_override("pressed", _estilo(fundo.darkened(0.10), borda, raio, mh, mv))
	b.add_theme_color_override("font_color", Color(0.98, 0.99, 1.0))
	b.add_theme_color_override("font_hover_color", Color(1.0, 1.0, 1.0))
	b.add_theme_color_override("font_pressed_color", Color(1.0, 1.0, 1.0))


func montar(principal: Node3D, painel_json: Dictionary) -> void:
	p = principal
	json = painel_json
	_registrar_acoes()
	if p.escala_ui > 0:
		get_window().content_scale_factor = p.escala_ui
	# Nota: project.godot já usa stretch/mode="canvas_items" + aspect="expand" (altura base 720),
	# que no Android (ex. 2340x1080) já escala 1,5x para 1560x720 lógicos. Não multiplicar DPI
	# em cima do canvas_items, senão a UI dobra de tamanho e corta nas bordas.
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
	coluna.add_theme_constant_override("separation", 6)
	margem.add_child(coluna)

	# 1. Barra superior pública centralizada (igual ao Bevy BarraSuperiorPublica)
	var topo_wrap := CenterContainer.new()
	topo_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	barra_topo_card = _montar_barra_superior()
	topo_wrap.add_child(barra_topo_card)
	coluna.add_child(topo_wrap)

	# 2. Área central: esquerda = [G], miolo = [I] + espaço, direita = [F] + [V] + placares multi-globo
	var meio := HBoxContainer.new()
	meio.size_flags_vertical = Control.SIZE_EXPAND_FILL
	meio.mouse_filter = Control.MOUSE_FILTER_IGNORE
	meio.add_theme_constant_override("separation", 8)
	coluna.add_child(meio)

	gaveta = _montar_gaveta()
	meio.add_child(gaveta)

	var vazio := Control.new()
	vazio.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	vazio.size_flags_vertical = Control.SIZE_EXPAND_FILL
	vazio.mouse_filter = Control.MOUSE_FILTER_IGNORE
	meio.add_child(vazio)

	# Info Técnica [I] no canto superior esquerdo do espaço central (sempre ao lado de [G])
	info_card = _montar_info_card()
	info_card.visible = false
	vazio.add_child(info_card)

	var col_dir := VBoxContainer.new()
	col_dir.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col_dir.size_flags_horizontal = Control.SIZE_SHRINK_END
	col_dir.size_flags_vertical = Control.SIZE_EXPAND_FILL
	col_dir.clip_contents = true
	col_dir.add_theme_constant_override("separation", 6)
	meio.add_child(col_dir)

	desempenho_card = PanelContainer.new()
	desempenho_card.size_flags_horizontal = Control.SIZE_FILL
	desempenho_card.add_theme_stylebox_override("panel", _estilo(FUNDO_PAINEL, BORDA_PAINEL, 12, 12, 8))
	topo = Label.new()
	topo.autowrap_mode = TextServer.AUTOWRAP_OFF
	topo.add_theme_font_size_override("font_size", 12)
	desempenho_card.add_child(topo)
	col_dir.add_child(desempenho_card)

	cam2_card = _montar_cam2_card()
	cam2_card.size_flags_horizontal = Control.SIZE_FILL
	col_dir.add_child(cam2_card)

	coluna_multi = _montar_coluna_multi_globo()
	coluna_multi.size_flags_horizontal = Control.SIZE_FILL
	col_dir.add_child(coluna_multi)

	# 3. Rodapé centralizado: deck controles + placar lower-third (1 globo) + barra de toque no Android
	var rodape := VBoxContainer.new()
	rodape.mouse_filter = Control.MOUSE_FILTER_IGNORE
	rodape.alignment = BoxContainer.ALIGNMENT_END
	rodape.add_theme_constant_override("separation", 6)
	coluna.add_child(rodape)

	deck_card = _montar_deck_controle()
	var deck_wrap := CenterContainer.new()
	deck_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	deck_wrap.add_child(deck_card)
	rodape.add_child(deck_wrap)

	placar_1g_card = _montar_placar_1_globo()
	var placar_wrap := CenterContainer.new()
	placar_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	placar_wrap.add_child(placar_1g_card)
	rodape.add_child(placar_wrap)

	barra_mobile_card = _montar_barra_mobile()
	barra_mobile_card.visible = p.ui_mobile
	var mob_wrap := CenterContainer.new()
	mob_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	mob_wrap.add_child(barra_mobile_card)
	rodape.add_child(mob_wrap)

	# 4. Camada flutuante ancorada no topo (logo abaixo da barra superior): [N] Benchmark e [K] Atalhos
	var overlay_topo := MarginContainer.new()
	overlay_topo.set_anchors_preset(Control.PRESET_TOP_WIDE)
	overlay_topo.mouse_filter = Control.MOUSE_FILTER_IGNORE
	overlay_topo.add_theme_constant_override("margin_top", 46)
	margem.add_child(overlay_topo)

	var topo_float_col := VBoxContainer.new()
	topo_float_col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	topo_float_col.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	topo_float_col.add_theme_constant_override("separation", 6)
	overlay_topo.add_child(topo_float_col)

	var bench_wrap := HBoxContainer.new()
	bench_wrap.alignment = BoxContainer.ALIGNMENT_CENTER
	bench_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	bench_card = _montar_benchmark_card()
	bench_wrap.add_child(bench_card)
	topo_float_col.add_child(bench_wrap)

	var atalhos_wrap := HBoxContainer.new()
	atalhos_wrap.alignment = BoxContainer.ALIGNMENT_CENTER
	atalhos_wrap.mouse_filter = Control.MOUSE_FILTER_IGNORE
	atalhos_card = _montar_atalhos_card()
	atalhos_card.visible = false
	atalhos_wrap.add_child(atalhos_card)
	topo_float_col.add_child(atalhos_wrap)

	gaveta.visible = p.plataforma == "desktop" and not p.ui_mobile
	atualizar_globos()
	atualizar_audio()
	atualizar_cam2()
	atualizar_benchmark()
	_atualizar_botoes_topo()


func _montar_barra_superior() -> PanelContainer:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _estilo(FUNDO_BARRA, Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.42), 10, 14, 5))
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 8)
	card.add_child(h)

	var titulo := Label.new()
	titulo.text = "SORTEIO · STRESA"
	titulo.add_theme_font_size_override("font_size", 12)
	titulo.add_theme_color_override("font_color", Color(0.94, 0.96, 1.0))
	h.add_child(titulo)

	btn_atalhos_topo = Button.new()
	btn_atalhos_topo.text = "Atalhos [K]"
	btn_atalhos_topo.focus_mode = Control.FOCUS_NONE
	btn_atalhos_topo.add_theme_font_size_override("font_size", 11)
	btn_atalhos_topo.pressed.connect(func() -> void: alternar_atalhos())
	h.add_child(btn_atalhos_topo)

	btn_graficos_topo = Button.new()
	btn_graficos_topo.text = "Gráficos [G]"
	btn_graficos_topo.focus_mode = Control.FOCUS_NONE
	btn_graficos_topo.add_theme_font_size_override("font_size", 11)
	btn_graficos_topo.pressed.connect(func() -> void: alternar())
	h.add_child(btn_graficos_topo)

	btn_info_topo = Button.new()
	btn_info_topo.text = "Info [I]"
	btn_info_topo.focus_mode = Control.FOCUS_NONE
	btn_info_topo.add_theme_font_size_override("font_size", 11)
	btn_info_topo.pressed.connect(func() -> void: alternar_info())
	h.add_child(btn_info_topo)

	var sep1 := ColorRect.new()
	sep1.color = Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.40)
	sep1.custom_minimum_size = Vector2(1, 18)
	sep1.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	h.add_child(sep1)

	btn_musica_topo = Button.new()
	btn_musica_topo.text = "Música [M]: ON"
	btn_musica_topo.focus_mode = Control.FOCUS_NONE
	btn_musica_topo.add_theme_font_size_override("font_size", 11)
	btn_musica_topo.pressed.connect(func() -> void: p.alternar_musica())
	h.add_child(btn_musica_topo)

	var sep2 := ColorRect.new()
	sep2.color = Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.40)
	sep2.custom_minimum_size = Vector2(1, 14)
	sep2.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	h.add_child(sep2)

	var loc_pill := PanelContainer.new()
	loc_pill.add_theme_stylebox_override("panel", _estilo(Color(0.14, 0.28, 0.44), Color(0.55, 0.80, 0.98, 0.45), 6, 10, 3))
	var loc_row := HBoxContainer.new()
	loc_row.add_theme_constant_override("separation", 6)
	loc_pill.add_child(loc_row)

	local_topo_lbl = Label.new()
	local_topo_lbl.text = p.local_pilula_texto()
	local_topo_lbl.add_theme_font_size_override("font_size", 11)
	local_topo_lbl.add_theme_color_override("font_color", Color(0.96, 0.98, 1.0))
	loc_row.add_child(local_topo_lbl)

	var selo_card := PanelContainer.new()
	selo_card.add_theme_stylebox_override("panel", _estilo(Color(0.32, 0.20, 0.56), Color(0.62, 0.48, 0.92, 0.65), 4, 6, 1))
	selo_origem_lbl = Label.new()
	selo_origem_lbl.text = p.selo_origem_texto()
	selo_origem_lbl.add_theme_font_size_override("font_size", 10)
	selo_origem_lbl.add_theme_color_override("font_color", Color(0.98, 0.99, 1.0))
	selo_card.add_child(selo_origem_lbl)
	loc_row.add_child(selo_card)

	h.add_child(loc_pill)
	return card


func _montar_benchmark_card() -> PanelContainer:
	var card := PanelContainer.new()
	var larg_card := 460 if p.ui_mobile else 560
	card.custom_minimum_size = Vector2(larg_card, 0)
	card.add_theme_stylebox_override("panel", _estilo(FUNDO_PAINEL, BORDA_PAINEL, 8, 12, 8 if p.ui_mobile else 10))
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 5 if p.ui_mobile else 6)
	card.add_child(v)

	var tit := Label.new()
	tit.text = "BENCHMARK DE ENGINES"
	tit.add_theme_font_size_override("font_size", 12 if p.ui_mobile else 13)
	tit.add_theme_color_override("font_color", COR_SECAO)
	v.add_child(tit)

	bench_texto_lbl = Label.new()
	bench_texto_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	bench_texto_lbl.custom_minimum_size = Vector2(larg_card - 24, 0)
	bench_texto_lbl.add_theme_font_size_override("font_size", 11 if p.ui_mobile else 12)
	bench_texto_lbl.add_theme_color_override("font_color", Color(0.94, 0.96, 1.0))
	v.add_child(bench_texto_lbl)

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 8)
	var b_medir := Button.new()
	b_medir.text = "Medir [Espaço]"
	b_medir.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_medir, BOTAO_MINI, Color(0, 0, 0, 0), 6, 12, 5)
	b_medir.pressed.connect(func() -> void: p.medir())
	row.add_child(b_medir)

	var b_rein := Button.new()
	b_rein.text = "Reiniciar [R]"
	b_rein.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_rein, BOTAO_MINI, Color(0, 0, 0, 0), 6, 12, 5)
	b_rein.pressed.connect(func() -> void: p.reiniciar())
	row.add_child(b_rein)

	var b_ocult := Button.new()
	b_ocult.text = "Ocultar [N]"
	b_ocult.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_ocult, BOTAO_MINI, Color(0, 0, 0, 0), 6, 10, 5)
	b_ocult.pressed.connect(func() -> void: alternar_benchmark())
	row.add_child(b_ocult)
	v.add_child(row)
	return card


func _montar_info_card() -> PanelContainer:
	var card := PanelContainer.new()
	card.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	card.offset_left = 4
	card.offset_right = 336
	card.offset_top = 0
	card.offset_bottom = -4
	card.add_theme_stylebox_override("panel", _estilo(FUNDO_PAINEL, BORDA_PAINEL, 12, 12, 8))
	var sc := ScrollContainer.new()
	sc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	card.add_child(sc)
	info_texto_lbl = Label.new()
	info_texto_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	info_texto_lbl.custom_minimum_size = Vector2(300, 0)
	info_texto_lbl.add_theme_font_size_override("font_size", 11)
	info_texto_lbl.add_theme_color_override("font_color", Color(0.92, 0.95, 1.0))
	sc.add_child(info_texto_lbl)
	return card


func _montar_atalhos_card() -> PanelContainer:
	var card := PanelContainer.new()
	card.custom_minimum_size = Vector2(640, 0)
	card.add_theme_stylebox_override("panel", _estilo(Color(0.055, 0.070, 0.098, 0.97), BORDA_PAINEL, 12, 0, 0))
	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	card.add_child(outer)

	var header := PanelContainer.new()
	header.add_theme_stylebox_override("panel", _estilo(Color(0.09, 0.12, 0.18, 0.96), Color(0, 0, 0, 0), 10, 12, 5))
	var hbox := HBoxContainer.new()
	header.add_child(hbox)
	var h_tit := Label.new()
	h_tit.text = "ATALHOS [K]"
	h_tit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	h_tit.add_theme_font_size_override("font_size", 12)
	hbox.add_child(h_tit)
	var b_fechar := Button.new()
	b_fechar.text = "Fechar [Esc]"
	b_fechar.focus_mode = Control.FOCUS_NONE
	b_fechar.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(b_fechar, BOTAO_MINI, Color(0, 0, 0, 0), 5, 8, 2)
	b_fechar.pressed.connect(func() -> void: alternar_atalhos())
	hbox.add_child(b_fechar)
	outer.add_child(header)

	var marg := MarginContainer.new()
	marg.add_theme_constant_override("margin_left", 12)
	marg.add_theme_constant_override("margin_right", 12)
	marg.add_theme_constant_override("margin_top", 10)
	marg.add_theme_constant_override("margin_bottom", 12)
	outer.add_child(marg)

	var grade := GridContainer.new()
	grade.columns = 3
	grade.add_theme_constant_override("h_separation", 14)
	grade.add_theme_constant_override("v_separation", 12)
	marg.add_child(grade)

	var cats := [
		["SORTEIO", [["Espaço", "Medir benchmark (70 s)"], ["1 / 2 / 3", "Presets Mínima / Média / Alta"], ["R", "Reiniciar"], ["P", "Pausar / continuar"], ["C", "Câmera lenta (0,25×)"]]],
		["GLOBOS", [["Q", "Mais um globo (até 7)"], ["E", "Menos um globo"]]],
		["CÂMERA", [["F1 a F7", "Câmeras do globo 1 a 7"], ["0", "Visão geral (todos os globos)"], ["X / Shift+X", "Próxima / anterior câmera"], ["V", "Prévia da CAM 2"], ["A / D", "Orbitar (ou botão direito)"], ["Setas", "Mover (ou botão do meio)"], ["Roda", "Zoom"]]],
		["PAINÉIS", [["K", "Atalhos (este painel)"], ["G", "Gráficos"], ["I", "Info técnica"], ["F / F9", "Desempenho (FPS)"], ["B", "Placar"], ["N", "Cartão do benchmark"], ["T", "Tema claro / escuro"], ["H / F10", "Ocultar toda a interface"], ["Esc", "Fechar painel aberto"]]],
		["LOCAL E MODO", [["--reproduzir", "Reproduz último sorteio"], ["--semente=N", "Semente inicial do globo 1"]]],
		["ÁUDIO", [["M", "Música liga / desliga"], ["- / +", "Volume"]]],
	]
	for cat in cats:
		var col := VBoxContainer.new()
		col.custom_minimum_size = Vector2(192, 0)
		col.add_theme_constant_override("separation", 4)
		var ct := Label.new()
		ct.text = cat[0]
		ct.add_theme_font_size_override("font_size", 11)
		ct.add_theme_color_override("font_color", COR_SECAO)
		col.add_child(ct)
		for item in cat[1]:
			var linha := HBoxContainer.new()
			linha.add_theme_constant_override("separation", 6)
			var kp := PanelContainer.new()
			kp.custom_minimum_size = Vector2(62, 18)
			kp.add_theme_stylebox_override("panel", _estilo(BOTAO_MINI, Color(0, 0, 0, 0), 4, 4, 1))
			var kl := Label.new()
			kl.text = item[0]
			kl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			kl.add_theme_font_size_override("font_size", 10)
			kp.add_child(kl)
			linha.add_child(kp)
			var dl := Label.new()
			dl.text = item[1]
			dl.add_theme_font_size_override("font_size", 10)
			dl.add_theme_color_override("font_color", Color(0.76, 0.82, 0.90))
			linha.add_child(dl)
			col.add_child(linha)
		grade.add_child(col)
	return card


func _montar_cam2_card() -> PanelContainer:
	var c := PanelContainer.new()
	c.add_theme_stylebox_override("panel", _estilo(FUNDO_CARD, Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.45), 10, 8, 6))
	var v := VBoxContainer.new()
	v.add_theme_constant_override("separation", 4)
	c.add_child(v)
	cam2_titulo = Label.new()
	cam2_titulo.text = "CAM 2 · CLOSE-UP [V]"
	cam2_titulo.add_theme_color_override("font_color", COR_CHAMPANHE)
	cam2_titulo.add_theme_font_size_override("font_size", 11)
	v.add_child(cam2_titulo)
	cam2_tex_rect = TextureRect.new()
	cam2_tex_rect.texture = p.cam2_vp.get_texture() if p.cam2_vp else null
	cam2_tex_rect.custom_minimum_size = Vector2(288, 180)
	cam2_tex_rect.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	cam2_tex_rect.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	v.add_child(cam2_tex_rect)
	return c


func _criar_esfera_slot(indice_1_a_6: int, tamanho: int) -> Dictionary:
	var fundo := PanelContainer.new()
	fundo.custom_minimum_size = Vector2(tamanho, tamanho)
	var st_ext := StyleBoxFlat.new()
	st_ext.bg_color = Color(0.08, 0.14, 0.26, 0.55)
	st_ext.border_color = Color(0.58, 0.74, 0.92, 0.6)
	st_ext.set_border_width_all(2)
	st_ext.set_corner_radius_all(tamanho)
	fundo.add_theme_stylebox_override("panel", st_ext)

	var disco := PanelContainer.new()
	var d_tam := int(tamanho * 0.62)
	disco.custom_minimum_size = Vector2(d_tam, d_tam)
	var st_int := StyleBoxFlat.new()
	st_int.bg_color = Color(0, 0, 0, 0)
	st_int.set_corner_radius_all(d_tam)
	disco.add_theme_stylebox_override("panel", st_int)
	var center := CenterContainer.new()
	center.add_child(disco)
	fundo.add_child(center)

	var lbl := Label.new()
	lbl.text = str(indice_1_a_6)
	lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	lbl.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	lbl.add_theme_font_size_override("font_size", int(tamanho * 0.38))
	lbl.add_theme_color_override("font_color", Color(0.78, 0.84, 0.94, 0.65))
	disco.add_child(lbl)

	return {"root": fundo, "st_ext": st_ext, "st_int": st_int, "lbl": lbl, "tamanho": tamanho, "num": -1}


func _atualizar_esfera_slot(slot: Dictionary, indice_1_a_6: int, numero: int) -> void:
	if slot.get("num", -1) == numero:
		return
	slot["num"] = numero
	var st_ext: StyleBoxFlat = slot["st_ext"]
	var st_int: StyleBoxFlat = slot["st_int"]
	var lbl: Label = slot["lbl"]
	if numero <= 0:
		st_ext.bg_color = Color(0.08, 0.14, 0.26, 0.55)
		st_ext.border_color = Color(0.58, 0.74, 0.92, 0.6)
		st_int.bg_color = Color(0, 0, 0, 0)
		lbl.text = str(indice_1_a_6)
		lbl.add_theme_color_override("font_color", Color(0.78, 0.84, 0.94, 0.65))
		return
	var paleta: Dictionary = p.bola["cores_da_bola"]["paleta_por_final"]
	var c_arr: Array = paleta[str(numero % 10)]
	var cor := Color(c_arr[0], c_arr[1], c_arr[2])
	var clara := cor.r > 0.85 and cor.g > 0.85 and cor.b > 0.80
	st_ext.bg_color = cor
	st_ext.border_color = Color(0.96, 0.97, 1.0, 0.65)
	st_int.bg_color = Color(0.12, 0.13, 0.15) if clara else Color(0.97, 0.95, 0.90)
	lbl.text = "%02d" % numero
	lbl.add_theme_color_override("font_color", Color(0.97, 0.95, 0.90) if clara else Color(0.08, 0.09, 0.11))


func _montar_deck_controle() -> PanelContainer:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _estilo(FUNDO_BARRA, Color(0.26, 0.36, 0.54, 0.65), 10, 10, 4))
	var h := HBoxContainer.new()
	h.add_theme_constant_override("separation", 6)
	card.add_child(h)

	var tit := Label.new()
	tit.text = "Quantidade de Globos"
	tit.add_theme_color_override("font_color", COR_CHAMPANHE)
	tit.add_theme_font_size_override("font_size", 12)
	h.add_child(tit)

	var b_mais := Button.new()
	b_mais.text = "Aumentar [Q]"
	b_mais.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_mais, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_mais.pressed.connect(func() -> void: p.alterar_quantidade_globos(1))
	h.add_child(b_mais)

	var b_menos := Button.new()
	b_menos.text = "Diminuir [E]"
	b_menos.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_menos, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_menos.pressed.connect(func() -> void: p.alterar_quantidade_globos(-1))
	h.add_child(b_menos)

	lbl_qtd_globos = Label.new()
	lbl_qtd_globos.text = "1 / 7"
	lbl_qtd_globos.add_theme_font_size_override("font_size", 12)
	h.add_child(lbl_qtd_globos)

	var b_iniciar := Button.new()
	b_iniciar.text = "Iniciar"
	b_iniciar.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_iniciar, Color(0.14, 0.56, 0.30), Color(0.42, 0.92, 0.56, 0.5), 5, 10, 3)
	b_iniciar.pressed.connect(func() -> void: p.iniciar_sorteio())
	h.add_child(b_iniciar)

	btn_pausar = Button.new()
	btn_pausar.text = "Pausar [P]"
	btn_pausar.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(btn_pausar, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	btn_pausar.pressed.connect(func() -> void: p.alternar_pausar())
	h.add_child(btn_pausar)

	btn_lenta = Button.new()
	btn_lenta.text = "Lenta [C]"
	btn_lenta.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(btn_lenta, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	btn_lenta.pressed.connect(func() -> void: p.alternar_camera_lenta())
	h.add_child(btn_lenta)

	var b_placar := Button.new()
	b_placar.text = "Placar [B]"
	b_placar.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_placar, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_placar.pressed.connect(func() -> void: alternar_placar())
	h.add_child(b_placar)

	var b_cam2 := Button.new()
	b_cam2.text = "CAM 2 [V]"
	b_cam2.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_cam2, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_cam2.pressed.connect(func() -> void:
		p.cam2_preview_manual = not p.cam2_preview_manual
		atualizar_cam2()
		p.atualizar_tvs_e_cam2()
	)
	h.add_child(b_cam2)

	var b_cam := Button.new()
	b_cam.text = "Câmera [X/F1–F7]"
	b_cam.focus_mode = Control.FOCUS_NONE
	_aplicar_cor_botao(b_cam, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_cam.pressed.connect(func() -> void: _acao("camera"))
	h.add_child(b_cam)

	return card


func _montar_barra_mobile() -> PanelContainer:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _estilo(FUNDO_BARRA, Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.35), 10, 8, 4))
	var barra := HBoxContainer.new()
	barra.alignment = BoxContainer.ALIGNMENT_CENTER
	barra.add_theme_constant_override("separation", 6)
	card.add_child(barra)

	var b_med := Button.new()
	b_med.text = "Medir 70s"
	b_med.focus_mode = Control.FOCUS_NONE
	b_med.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(b_med, BOTAO_AZUL, Color(0.55, 0.80, 0.98, 0.45), 5, 10, 3)
	b_med.pressed.connect(func() -> void: p.medir())
	barra.add_child(b_med)

	var b_rei := Button.new()
	b_rei.text = "Reiniciar"
	b_rei.focus_mode = Control.FOCUS_NONE
	b_rei.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(b_rei, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_rei.pressed.connect(func() -> void: p.reiniciar())
	barra.add_child(b_rei)

	for pair in [["minima", "Mínima"], ["media", "Média"], ["alta", "Alta"]]:
		var bp := Button.new()
		bp.text = pair[1]
		bp.focus_mode = Control.FOCUS_NONE
		bp.add_theme_font_size_override("font_size", 11)
		_aplicar_cor_botao(bp, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 9, 3)
		bp.pressed.connect(func() -> void:
			if not p.medida.rodando:
				p.aplicar_preset(pair[0])
		)
		barra.add_child(bp)
		botoes_preset_mobile[pair[0]] = bp

	var b_fps := Button.new()
	b_fps.text = "FPS"
	b_fps.focus_mode = Control.FOCUS_NONE
	b_fps.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(b_fps, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_fps.pressed.connect(func() -> void: alternar_desempenho())
	barra.add_child(b_fps)

	var b_card := Button.new()
	b_card.text = "Cartão"
	b_card.focus_mode = Control.FOCUS_NONE
	b_card.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(b_card, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_card.pressed.connect(func() -> void: alternar_benchmark())
	barra.add_child(b_card)

	var b_tema := Button.new()
	b_tema.text = "Tema"
	b_tema.focus_mode = Control.FOCUS_NONE
	b_tema.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(b_tema, BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	b_tema.pressed.connect(func() -> void:
		if not p.medida.rodando:
			p.mudar_chave("tema", "claro" if str(p.estado.get("tema", "escuro")) == "escuro" else "escuro")
	)
	barra.add_child(b_tema)
	return card


func _montar_placar_1_globo() -> PanelContainer:
	var card := PanelContainer.new()
	card.add_theme_stylebox_override("panel", _estilo(FUNDO_BARRA, Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.45), 14, 0, 0))
	var outer := VBoxContainer.new()
	outer.add_theme_constant_override("separation", 0)
	card.add_child(outer)

	var faixa := Panel.new()
	faixa.custom_minimum_size = Vector2(0, 3)
	var st_fx := StyleBoxFlat.new()
	st_fx.bg_color = COR_CHAMPANHE
	faixa.add_theme_stylebox_override("panel", st_fx)
	outer.add_child(faixa)

	var marg := MarginContainer.new()
	marg.add_theme_constant_override("margin_left", 12 if p.ui_mobile else 16)
	marg.add_theme_constant_override("margin_right", 12 if p.ui_mobile else 16)
	marg.add_theme_constant_override("margin_top", 5 if p.ui_mobile else 8)
	marg.add_theme_constant_override("margin_bottom", 5 if p.ui_mobile else 8)
	outer.add_child(marg)

	var linha := HBoxContainer.new()
	linha.add_theme_constant_override("separation", 10 if p.ui_mobile else 14)
	marg.add_child(linha)

	var info := VBoxContainer.new()
	info.custom_minimum_size = Vector2(145 if p.ui_mobile else 175, 0)
	linha.add_child(info)
	var cab := HBoxContainer.new()
	cab.add_theme_constant_override("separation", 6)
	info.add_child(cab)
	placar_1g_ponto = Panel.new()
	placar_1g_ponto.custom_minimum_size = Vector2(9, 9)
	placar_1g_ponto.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var st_p := StyleBoxFlat.new()
	st_p.bg_color = COR_ESPERA
	st_p.set_corner_radius_all(9)
	placar_1g_ponto.add_theme_stylebox_override("panel", st_p)
	cab.add_child(placar_1g_ponto)
	placar_1g_titulo = Label.new()
	placar_1g_titulo.text = "AGUARDANDO INÍCIO"
	placar_1g_titulo.add_theme_font_size_override("font_size", 13)
	cab.add_child(placar_1g_titulo)
	placar_1g_sub = Label.new()
	placar_1g_sub.text = "0 / 6 · Semente 1"
	placar_1g_sub.add_theme_font_size_override("font_size", 11)
	placar_1g_sub.add_theme_color_override("font_color", Color(0.76, 0.84, 0.94))
	info.add_child(placar_1g_sub)

	placar_1g_destaque = PanelContainer.new()
	placar_1g_destaque.visible = false
	placar_1g_destaque.custom_minimum_size = Vector2(64, 64)
	placar_1g_destaque.clip_contents = true
	var st_dest := _estilo(Color(0.08, 0.17, 0.32, 0.94), Color(0.96, 0.80, 0.44, 0.94), 10, 4, 4)
	st_dest.set_border_width_all(2)
	placar_1g_destaque.add_theme_stylebox_override("panel", st_dest)
	var dest_center := CenterContainer.new()
	placar_1g_destaque_slot = _criar_esfera_slot(1, 52)
	dest_center.add_child(placar_1g_destaque_slot["root"])
	placar_1g_destaque.add_child(dest_center)
	linha.add_child(placar_1g_destaque)

	var sep := Panel.new()
	sep.custom_minimum_size = Vector2(2, 42)
	var st_sep := StyleBoxFlat.new()
	st_sep.bg_color = Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.36)
	sep.add_theme_stylebox_override("panel", st_sep)
	linha.add_child(sep)

	var slots_box := HBoxContainer.new()
	slots_box.add_theme_constant_override("separation", 8)
	linha.add_child(slots_box)
	var tam_slot := 40 if p.ui_mobile else 50
	for i in 6:
		var sl := _criar_esfera_slot(i + 1, tam_slot)
		slots_box.add_child(sl["root"])
		placar_1g_slots.append(sl)

	return card


func _montar_coluna_multi_globo() -> VBoxContainer:
	var col := VBoxContainer.new()
	col.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col.add_theme_constant_override("separation", 4)
	for k in 7:
		_anim_globos.append({
			"progresso_destaque": 0.0,
			"numero_destaque": 0,
			"progresso_slots": [1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
			"numeros_slots": [0, 0, 0, 0, 0, 0],
		})
		var card := PanelContainer.new()
		card.size_flags_horizontal = Control.SIZE_FILL
		card.custom_minimum_size = Vector2(246, 0)
		card.add_theme_stylebox_override("panel", _estilo(FUNDO_CARD, Color(0.28, 0.42, 0.65, 0.5), 8, 8, 4))
		var v_card := VBoxContainer.new()
		v_card.add_theme_constant_override("separation", 3)
		card.add_child(v_card)

		var cab := HBoxContainer.new()
		cab.add_theme_constant_override("separation", 6)
		v_card.add_child(cab)
		var btn_foco := Button.new()
		btn_foco.text = "G%d [%d]" % [k + 1, k + 1]
		btn_foco.custom_minimum_size = Vector2(54, 20)
		btn_foco.focus_mode = Control.FOCUS_NONE
		btn_foco.add_theme_font_size_override("font_size", 10)
		btn_foco.pressed.connect(func() -> void: p.focar_globo(k))
		cab.add_child(btn_foco)
		var st_lbl := Label.new()
		st_lbl.text = "Pronto · 0/6"
		st_lbl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		st_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		st_lbl.add_theme_font_size_override("font_size", 10)
		st_lbl.add_theme_color_override("font_color", Color(0.76, 0.84, 0.94))
		cab.add_child(st_lbl)

		var row := HBoxContainer.new()
		row.alignment = BoxContainer.ALIGNMENT_END
		row.add_theme_constant_override("separation", 4)
		v_card.add_child(row)

		# Quadrado arredondado de destaque (animado quando há bola na catraca/calha)
		var dest_box := PanelContainer.new()
		dest_box.visible = false
		dest_box.custom_minimum_size = Vector2(34, 34)
		dest_box.clip_contents = true
		var st_d := _estilo(Color(0.08, 0.17, 0.32, 0.94), Color(0.96, 0.80, 0.44, 0.92), 7, 2, 2)
		st_d.set_border_width_all(2)
		dest_box.add_theme_stylebox_override("panel", st_d)
		var d_center := CenterContainer.new()
		var d_slot := _criar_esfera_slot(1, 28)
		d_center.add_child(d_slot["root"])
		dest_box.add_child(d_center)
		row.add_child(dest_box)

		var dest_sep := Panel.new()
		dest_sep.visible = false
		dest_sep.custom_minimum_size = Vector2(2, 26)
		dest_sep.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		var st_ds := StyleBoxFlat.new()
		st_ds.bg_color = Color(COR_CHAMPANHE.r, COR_CHAMPANHE.g, COR_CHAMPANHE.b, 0.44)
		dest_sep.add_theme_stylebox_override("panel", st_ds)
		row.add_child(dest_sep)

		var slots: Array[Dictionary] = []
		for i in 6:
			var sl := _criar_esfera_slot(i + 1, 28)
			row.add_child(sl["root"])
			slots.append(sl)
		col.add_child(card)
		cards_multi.append({
			"card": card, "btn_foco": btn_foco, "status_lbl": st_lbl,
			"destaque_box": dest_box, "destaque_sep": dest_sep, "destaque_slot": d_slot, "slots": slots,
		})
	return col


func _acoes() -> Array:
	return json["acoes"].filter(func(a): return a["id"] in ACOES_IMPLEMENTADAS)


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
	g.custom_minimum_size = Vector2(minf(300, get_viewport().get_visible_rect().size.x - 24), 0)
	g.add_theme_stylebox_override("panel", _estilo(FUNDO_PAINEL, BORDA_PAINEL, 12, 10, 10))
	var rolagem := ScrollContainer.new()
	rolagem.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	g.add_child(rolagem)
	var lista := VBoxContainer.new()
	lista.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	lista.add_theme_constant_override("separation", 5)
	rolagem.add_child(lista)

	var cab := HBoxContainer.new()
	var g_tit := Label.new()
	g_tit.text = "GRÁFICOS · GODOT 4.8"
	g_tit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	g_tit.add_theme_font_size_override("font_size", 12)
	cab.add_child(g_tit)
	var g_k := Label.new()
	g_k.text = "[G]"
	g_k.add_theme_font_size_override("font_size", 11)
	g_k.add_theme_color_override("font_color", Color(0.76, 0.82, 0.90))
	cab.add_child(g_k)
	lista.add_child(cab)

	# Status do preset atual (MÍNIMA / MÉDIA / ALTA / PERSONALIZADO) + linha de 4 botões
	var st_row := HBoxContainer.new()
	var st_tit := Label.new()
	st_tit.text = "Preset"
	st_tit.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	st_tit.add_theme_font_size_override("font_size", 11)
	st_row.add_child(st_tit)
	preset_pilula_card = PanelContainer.new()
	preset_pilula_card.add_theme_stylebox_override("panel", _estilo(BOTAO_ON, Color(1.0, 0.88, 0.65, 0.45), 5, 8, 2))
	preset_pilula_lbl = Label.new()
	preset_pilula_lbl.text = "MÉDIA"
	preset_pilula_lbl.add_theme_font_size_override("font_size", 10)
	preset_pilula_lbl.add_theme_color_override("font_color", Color(1.0, 1.0, 1.0))
	preset_pilula_card.add_child(preset_pilula_lbl)
	st_row.add_child(preset_pilula_card)
	lista.add_child(st_row)

	var pre_row := HBoxContainer.new()
	pre_row.add_theme_constant_override("separation", 4)
	for pair in [["minima", "Mínima"], ["media", "Média"], ["alta", "Alta"], ["personalizado", "Person."]]:
		var bp := Button.new()
		bp.text = pair[1]
		bp.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		bp.custom_minimum_size = Vector2(0, 26)
		bp.focus_mode = Control.FOCUS_NONE
		bp.add_theme_font_size_override("font_size", 10)
		bp.pressed.connect(func() -> void:
			if p.medida.rodando:
				return
			if pair[0] == "personalizado":
				p.ativar_personalizado()
			else:
				p.aplicar_preset(pair[0])
		)
		pre_row.add_child(bp)
		botoes_preset[pair[0]] = bp
	lista.add_child(pre_row)

	var visiveis: Array = p.configuracoes_visiveis()
	for grupo in json["grupos"]:
		var do_grupo := visiveis.filter(func(c: Dictionary) -> bool: return c["grupo"] == grupo["id"])
		if do_grupo.is_empty():
			continue
		var t := Label.new()
		t.text = grupo["rotulo"]
		t.add_theme_font_size_override("font_size", 11)
		t.add_theme_color_override("font_color", COR_SECAO)
		lista.add_child(t)
		for c in do_grupo:
			var id: String = c["id"]
			if c["tipo"] == "escolha":
				var linha := HBoxContainer.new()
				var r := Label.new()
				r.text = c["rotulo"]
				r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				r.add_theme_font_size_override("font_size", 11)
				linha.add_child(r)
				var o := OptionButton.new()
				o.fit_to_longest_item = false
				o.clip_text = true
				o.custom_minimum_size = Vector2(126, 26)
				o.focus_mode = Control.FOCUS_NONE
				o.add_theme_font_size_override("font_size", 11)
				_aplicar_cor_botao(o, BOTAO_AZUL, Color(0, 0, 0, 0), 5, 6, 2)
				var opcoes: Dictionary = p.opcoes_da_godot(c)
				var i := 0
				for valor in opcoes:
					o.add_item(opcoes[valor], i)
					o.set_item_metadata(i, valor)
					i += 1
				o.item_selected.connect(func(idx: int) -> void: p.mudar_chave(id, o.get_item_metadata(idx)))
				linha.add_child(o)
				lista.add_child(linha)
				controles[id] = o
			elif c["tipo"] == "valor":
				var faixa: Dictionary = c["faixa"]
				var v_min := float(faixa["min"])
				var v_max := float(faixa["max"])
				var passo := float(faixa["passo"])
				var linha := HBoxContainer.new()
				var r := Label.new()
				r.text = c["rotulo"]
				r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				r.add_theme_font_size_override("font_size", 11)
				linha.add_child(r)
				var b_menos := Button.new()
				b_menos.text = "−"
				b_menos.custom_minimum_size = Vector2(28, 24)
				b_menos.focus_mode = Control.FOCUS_NONE
				_aplicar_cor_botao(b_menos, BOTAO_MINI, Color(0, 0, 0, 0), 4, 4, 1)
				var lbl_val := Label.new()
				lbl_val.custom_minimum_size = Vector2(44, 0)
				lbl_val.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
				lbl_val.add_theme_font_size_override("font_size", 11)
				var b_mais := Button.new()
				b_mais.text = "+"
				b_mais.custom_minimum_size = Vector2(28, 24)
				b_mais.focus_mode = Control.FOCUS_NONE
				_aplicar_cor_botao(b_mais, BOTAO_MINI, Color(0, 0, 0, 0), 4, 4, 1)
				b_menos.pressed.connect(func() -> void: p.mudar_chave(id, clampf(snappedf(float(p.estado[id]) - passo, passo), v_min, v_max)))
				b_mais.pressed.connect(func() -> void: p.mudar_chave(id, clampf(snappedf(float(p.estado[id]) + passo, passo), v_min, v_max)))
				linha.add_child(b_menos)
				linha.add_child(lbl_val)
				linha.add_child(b_mais)
				lista.add_child(linha)
				controles[id] = lbl_val
			else:
				var linha := HBoxContainer.new()
				var r := Label.new()
				r.text = c["rotulo"]
				r.size_flags_horizontal = Control.SIZE_EXPAND_FILL
				r.add_theme_font_size_override("font_size", 11)
				linha.add_child(r)
				var b := Button.new()
				b.toggle_mode = true
				b.text = "OFF"
				b.custom_minimum_size = Vector2(92, 24)
				b.focus_mode = Control.FOCUS_NONE
				b.add_theme_font_size_override("font_size", 11)
				b.toggled.connect(func(v: bool) -> void: p.mudar_chave(id, v))
				linha.add_child(b)
				lista.add_child(linha)
				controles[id] = b

	var t2 := Label.new()
	t2.text = "SERVIDOR E AUTOTESTE"
	t2.add_theme_font_size_override("font_size", 11)
	t2.add_theme_color_override("font_color", COR_SECAO)
	lista.add_child(t2)
	campo_servidor = LineEdit.new()
	if OS.has_feature("web") and Engine.has_singleton("JavaScriptBridge"):
		campo_servidor.text = str(JavaScriptBridge.eval("window.location.origin"))
	else:
		campo_servidor.text = FileAccess.get_file_as_string("res://servidor.txt").strip_edges() if FileAccess.file_exists("res://servidor.txt") else "http://127.0.0.1:8093"
	campo_servidor.custom_minimum_size = Vector2(0, 28)
	campo_servidor.add_theme_font_size_override("font_size", 11)
	lista.add_child(campo_servidor)
	var auto := Button.new()
	auto.text = "Autoteste da física (10 sorteios)"
	auto.custom_minimum_size = Vector2(0, 28)
	auto.focus_mode = Control.FOCUS_NONE
	auto.add_theme_font_size_override("font_size", 11)
	_aplicar_cor_botao(auto, BOTAO_MINI, Color(0, 0, 0, 0), 5, 8, 2)
	auto.pressed.connect(func() -> void: p.fisica.autoteste_iniciar())
	lista.add_child(auto)
	estado_txt = Label.new()
	estado_txt.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	estado_txt.custom_minimum_size = Vector2(268, 0)
	estado_txt.add_theme_font_size_override("font_size", 10)
	estado_txt.add_theme_color_override("font_color", Color(0.76, 0.82, 0.90))
	lista.add_child(estado_txt)
	return g


func servidor() -> String:
	return campo_servidor.text.strip_edges().trim_suffix("/")


func _atualizar_botoes_topo() -> void:
	if btn_atalhos_topo:
		var a_on := atalhos_card != null and atalhos_card.visible
		_aplicar_cor_botao(btn_atalhos_topo, BOTAO_ON if a_on else BOTAO_MINI, Color(0.95, 0.82, 0.56, 0.30))
	if btn_graficos_topo:
		var g_on := gaveta != null and gaveta.visible
		_aplicar_cor_botao(btn_graficos_topo, BOTAO_ON if g_on else BOTAO_MINI, Color(0.95, 0.82, 0.56, 0.30))
	if btn_info_topo:
		var i_on := info_card != null and info_card.visible
		_aplicar_cor_botao(btn_info_topo, BOTAO_ON if i_on else BOTAO_MINI, Color(0.95, 0.82, 0.56, 0.30))


func _animar_visibilidade(no: Control, mostrar: bool) -> void:
	var tw := create_tween()
	if mostrar:
		no.modulate.a = 0.0
		no.visible = true
		tw.tween_property(no, "modulate:a", 1.0, 0.14)
	else:
		tw.tween_property(no, "modulate:a", 0.0, 0.12)
		tw.finished.connect(func() -> void:
			no.visible = false
			_atualizar_botoes_topo()
		)
	_atualizar_botoes_topo()


func alternar() -> void:
	_animar_visibilidade(gaveta, not gaveta.visible)


func _atualizar_visibilidade_benchmark() -> void:
	if bench_card:
		var supress := (atalhos_card != null and atalhos_card.visible) or (info_card != null and info_card.visible)
		bench_card.visible = bench_visivel and not supress


func alternar_atalhos() -> void:
	atalhos_card.visible = not atalhos_card.visible
	_atualizar_visibilidade_benchmark()
	_atualizar_botoes_topo()


func alternar_info() -> void:
	info_card.visible = not info_card.visible
	_atualizar_visibilidade_benchmark()
	_atualizar_botoes_topo()


func alternar_benchmark() -> void:
	bench_visivel = not bench_visivel
	_atualizar_visibilidade_benchmark()


func alternar_ocultar_toda_ui() -> void:
	ocultar_toda_ui = not ocultar_toda_ui
	raiz.visible = not ocultar_toda_ui


func fechar_painel_aberto() -> void:
	if atalhos_card and atalhos_card.visible:
		atalhos_card.visible = false
		_atualizar_visibilidade_benchmark()
		_atualizar_botoes_topo()
	elif info_card and info_card.visible:
		info_card.visible = false
		_atualizar_visibilidade_benchmark()
		_atualizar_botoes_topo()


func alternar_desempenho() -> void:
	_animar_visibilidade(desempenho_card, not desempenho_card.visible)


func alternar_placar() -> void:
	placar_visivel = not placar_visivel
	atualizar_globos()


func atualizar_globos() -> void:
	if lbl_qtd_globos == null:
		return
	lbl_qtd_globos.text = "%d / 7" % p.n_globos
	if local_topo_lbl:
		local_topo_lbl.text = p.local_pilula_texto()
	if selo_origem_lbl:
		selo_origem_lbl.text = p.selo_origem_texto()
	placar_1g_card.visible = placar_visivel and p.n_globos == 1
	coluna_multi.visible = placar_visivel and p.n_globos > 1
	for k in cards_multi.size():
		var card: PanelContainer = cards_multi[k]["card"]
		card.visible = k < p.n_globos
		var btn: Button = cards_multi[k]["btn_foco"]
		var foco_cor := BOTAO_AZUL if (k == p.globo_focado and not p.grupo_geral) else BOTAO_MINI
		_aplicar_cor_botao(btn, foco_cor, Color(0, 0, 0, 0), 5, 4, 2)
	atualizar_cam2()
	atualizar_benchmark()


func atualizar_audio() -> void:
	if btn_musica_topo:
		btn_musica_topo.text = "Música [M]: %s" % ("ON" if p.musica_ativa else "OFF")
		_aplicar_cor_botao(btn_musica_topo, BOTAO_ON if p.musica_ativa else BOTAO_MINI, Color(0.95, 0.82, 0.56, 0.45))


func atualizar_cam2() -> void:
	if cam2_card:
		cam2_card.visible = (p.n_globos == 1) and bool(p.estado.get("camera_mesa", true)) and (p.cam2_captura_ativa or p.cam2_preview_manual)


func atualizar_benchmark() -> void:
	if bench_texto_lbl == null or p.painel_json.is_empty():
		return
	var base_rot := String(json["presets"].get(p.preset_origem, {}).get("rotulo", p.preset_origem)).to_upper()
	var preset_rot := ("PERSONALIZADO (%s)" % base_rot) if p.personalizado else base_rot
	var carga := "%d globo(s), casos de referência 1 a %d · %s" % [p.n_globos, p.n_globos, preset_rot]
	if p.medida.rodando:
		var t_s: float = p.tempo_do_sorteio()
		var tot_s: float = p.medida.roteiro_s
		bench_texto_lbl.text = "%s\nMedindo %.1f / %.0f s · câmera %s" % [carga, t_s, tot_s, p.nome_camera_atual()]
	elif p.medida.preparada:
		bench_texto_lbl.text = "%s\nPreparando física inicial…" % carga
	else:
		var base := "%s\nEspaço mede 70 s · R reinicia · N oculta o cartão · 1/2/3 Mínima/Média/Alta · F1–F7 globo · 0 geral · X câmera · T tema · Q/E globos" % carga
		if p.medida.resultado != "":
			base += "\n" + p.medida.resultado
		bench_texto_lbl.text = base


func ocultar_tudo() -> void:
	ocultar_toda_ui = true
	raiz.visible = false


func mouse_sobre_gaveta() -> bool:
	if not gaveta or not gaveta.visible:
		return false
	return gaveta.get_global_rect().has_point(get_viewport().get_mouse_position())


func atualizar() -> void:
	for id in controles:
		var c = controles[id]
		if c is OptionButton:
			for i in c.item_count:
				if str(c.get_item_metadata(i)) == str(p.estado[id]):
					c.select(i)
		elif c is Button:
			var ligado := bool(p.estado[id])
			c.set_pressed_no_signal(ligado)
			c.text = "ON" if ligado else "OFF"
			_aplicar_cor_botao(c, BOTAO_ON if ligado else BOTAO_OFF, Color(0, 0, 0, 0), 5, 8, 2)
		elif c is Label:
			c.text = "%.2f" % float(p.estado[id])
	for id in botoes_preset:
		var ativo: bool = p.personalizado if str(id) == "personalizado" else (str(id) == p.preset_origem and not p.personalizado)
		_aplicar_cor_botao(botoes_preset[id], BOTAO_ON if ativo else BOTAO_OFF, Color(0, 0, 0, 0), 5, 4, 3)
	if preset_pilula_lbl and preset_pilula_card:
		var base_rot := String(json["presets"].get(p.preset_origem, {}).get("rotulo", p.preset_origem)).to_upper()
		preset_pilula_lbl.text = ("PERSONALIZADO (%s)" % base_rot) if p.personalizado else base_rot
		var bg_pil := COR_ROXO_PERS if p.personalizado else BOTAO_ON
		var bd_pil := Color(0.77, 0.61, 1.0, 0.70) if p.personalizado else Color(1.0, 0.88, 0.65, 0.45)
		preset_pilula_card.add_theme_stylebox_override("panel", _estilo(bg_pil, bd_pil, 5, 8, 2))
	for id in botoes_preset_mobile:
		var ativo_m: bool = (str(id) == p.preset_origem and not p.personalizado)
		_aplicar_cor_botao(botoes_preset_mobile[id], BOTAO_ON if ativo_m else BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 9, 3)
	atualizar_cam2()
	atualizar_benchmark()


func _rotulo_estado_sorteio(cod: int) -> String:
	match cod:
		0: return "AGUARDANDO"
		8: return "CONCLUÍDO"
		_: return "AO VIVO"


func _rotulo_estado_tecnico(cod: int) -> String:
	match cod:
		0: return "bolas nos tubos"
		1: return "soltando bolas"
		2: return "misturando"
		3: return "alinhando catraca"
		4: return "desacelerando"
		5: return "capturando"
		6: return "acelerando"
		7: return "finalizando"
		8: return "concluído"
		_: return "aguardando"


static func _escala_pop_slot(progresso: float, tem_numero: bool) -> float:
	if not tem_numero or progresso >= 1.0:
		return 1.0
	var u := clampf(progresso, 0.0, 1.0) - 1.0
	var s_ov := 1.25
	var back := 1.0 + (s_ov + 1.0) * u * u * u + s_ov * u * u
	return lerpf(0.28, 1.0, back)


func _atualizar_animacoes_placares(dt: float) -> void:
	if _anim_globos.size() < 7:
		return
	for k in p.n_globos:
		var anim: Dictionary = _anim_globos[k]
		var pl: Dictionary = p.bolas_placar_globo(k)
		var confirmadas: Array = pl["confirmadas"]
		var em_exibicao: int = int(pl["em_exibicao"])
		if em_exibicao > 0:
			anim["numero_destaque"] = em_exibicao
			anim["progresso_destaque"] = minf(1.0, float(anim["progresso_destaque"]) + dt / 0.28)
		else:
			anim["progresso_destaque"] = maxf(0.0, float(anim["progresso_destaque"]) - dt / 0.26)
			if float(anim["progresso_destaque"]) <= 0.001:
				anim["numero_destaque"] = 0
		var num_slots: Array = anim["numeros_slots"]
		var prog_slots: Array = anim["progresso_slots"]
		for s in 6:
			var atual := int(confirmadas[s]) if s < confirmadas.size() else 0
			if atual != int(num_slots[s]):
				num_slots[s] = atual
				prog_slots[s] = 0.0 if atual > 0 else 1.0
			elif atual > 0 and float(prog_slots[s]) < 1.0:
				prog_slots[s] = minf(1.0, float(prog_slots[s]) + dt / 0.34)

	if p.n_globos == 1:
		var anim0: Dictionary = _anim_globos[0]
		var f_dest := 1.0 - pow(1.0 - clampf(float(anim0["progresso_destaque"]), 0.0, 1.0), 3.0)
		if placar_1g_destaque:
			if f_dest <= 0.005 or int(anim0["numero_destaque"]) <= 0:
				if placar_1g_destaque.visible:
					placar_1g_destaque.visible = false
					placar_1g_destaque.custom_minimum_size = Vector2(0, 64)
			else:
				if not placar_1g_destaque.visible:
					placar_1g_destaque.visible = true
				var nova_larg := snappedf(64.0 * f_dest, 0.5)
				if absf(placar_1g_destaque.custom_minimum_size.x - nova_larg) > 0.1:
					placar_1g_destaque.custom_minimum_size = Vector2(nova_larg, 64.0)
				if absf(placar_1g_destaque.modulate.a - f_dest) > 0.005:
					placar_1g_destaque.modulate.a = f_dest
				_atualizar_esfera_slot(placar_1g_destaque_slot, 1, int(anim0["numero_destaque"]))
				var r_dest: PanelContainer = placar_1g_destaque_slot["root"]
				if absf(r_dest.scale.x - f_dest) > 0.003:
					r_dest.pivot_offset = r_dest.size * 0.5
					r_dest.scale = Vector2(f_dest, f_dest)
		for i in 6:
			var atual_i := int(anim0["numeros_slots"][i])
			_atualizar_esfera_slot(placar_1g_slots[i], i + 1, atual_i)
			var esc := _escala_pop_slot(float(anim0["progresso_slots"][i]), atual_i > 0)
			var root_i: PanelContainer = placar_1g_slots[i]["root"]
			if absf(root_i.scale.x - esc) > 0.003:
				root_i.pivot_offset = root_i.size * 0.5
				root_i.scale = Vector2(esc, esc)
	else:
		for k in p.n_globos:
			var anim_k: Dictionary = _anim_globos[k]
			var card_d: Dictionary = cards_multi[k]
			var f_k := 1.0 - pow(1.0 - clampf(float(anim_k["progresso_destaque"]), 0.0, 1.0), 3.0)
			var dest_box: PanelContainer = card_d["destaque_box"]
			var dest_sep: Panel = card_d["destaque_sep"]
			if f_k <= 0.005 or int(anim_k["numero_destaque"]) <= 0:
				if dest_box.visible:
					dest_box.visible = false
					dest_sep.visible = false
					dest_box.custom_minimum_size = Vector2(0, 34)
			else:
				if not dest_box.visible:
					dest_box.visible = true
					dest_sep.visible = true
				var nova_lk := snappedf(34.0 * f_k, 0.5)
				if absf(dest_box.custom_minimum_size.x - nova_lk) > 0.1:
					dest_box.custom_minimum_size = Vector2(nova_lk, 34.0)
				if absf(dest_box.modulate.a - f_k) > 0.005:
					dest_box.modulate.a = f_k
					dest_sep.modulate.a = f_k
				_atualizar_esfera_slot(card_d["destaque_slot"], 1, int(anim_k["numero_destaque"]))
				var rk_dest: PanelContainer = card_d["destaque_slot"]["root"]
				if absf(rk_dest.scale.x - f_k) > 0.003:
					rk_dest.pivot_offset = rk_dest.size * 0.5
					rk_dest.scale = Vector2(f_k, f_k)
			var slots_k: Array = card_d["slots"]
			for i in 6:
				var atual_ki := int(anim_k["numeros_slots"][i])
				_atualizar_esfera_slot(slots_k[i], i + 1, atual_ki)
				var esc_k := _escala_pop_slot(float(anim_k["progresso_slots"][i]), atual_ki > 0)
				var root_ki: PanelContainer = slots_k[i]["root"]
				if absf(root_ki.scale.x - esc_k) > 0.003:
					root_ki.pivot_offset = root_ki.size * 0.5
					root_ki.scale = Vector2(esc_k, esc_k)


func quadro(t: float, delta: float = 0.0) -> void:
	_atualizar_animacoes_placares(maxf(delta, 1.0 / 120.0))
	var agora := Time.get_ticks_usec()
	var agora_ms := agora / 1000
	if _ultimo_us > 0:
		var dt_ms := (agora - _ultimo_us) / 1000.0
		_frames_1s.append({"t_ms": agora_ms, "dt_ms": dt_ms})
		_frames_5s.append({"t_ms": agora_ms, "dt_ms": dt_ms})
		while _idx_1s < _frames_1s.size() and agora_ms - _frames_1s[_idx_1s]["t_ms"] > 1000:
			_idx_1s += 1
		if _idx_1s > 256 and _idx_1s * 2 >= _frames_1s.size():
			_frames_1s = _frames_1s.slice(_idx_1s)
			_idx_1s = 0
		while _idx_5s < _frames_5s.size() and agora_ms - _frames_5s[_idx_5s]["t_ms"] > 5000:
			_idx_5s += 1
		if _idx_5s > 512 and _idx_5s * 2 >= _frames_5s.size():
			_frames_5s = _frames_5s.slice(_idx_5s)
			_idx_5s = 0
	_ultimo_us = agora
	if agora_ms - _ultimo_texto_ms < 200:
		return
	_ultimo_texto_ms = agora_ms
	var m: Dictionary = p.fisica.metricas_slot(0)
	var max_r := float(m["r"])
	for k in p.n_globos:
		max_r = maxf(max_r, float(p.fisica.metricas_slot(k)["r"]))
	var preset: String = "Personalizado (de %s)" % json["presets"][p.preset_origem]["rotulo"] if p.personalizado else json["presets"][p.preset_origem]["rotulo"]

	var soma_1s := 0.0
	var n_1s := _frames_1s.size() - _idx_1s
	var dts_1s := PackedFloat64Array()
	dts_1s.resize(maxi(0, n_1s))
	for i in range(_idx_1s, _frames_1s.size()):
		var dt_i: float = _frames_1s[i]["dt_ms"]
		soma_1s += dt_i
		dts_1s[i - _idx_1s] = dt_i
	var fps_med := (n_1s / (soma_1s / 1000.0)) if soma_1s > 0.0 else 0.0
	var frame_ms := (soma_1s / n_1s) if n_1s > 0 else 0.0
	var fps_1pct := fps_med
	if not dts_1s.is_empty():
		dts_1s.sort()
		var n1 := maxi(1, int(ceil(dts_1s.size() * 0.01)))
		var soma_pior := 0.0
		for i in n1:
			soma_pior += dts_1s[dts_1s.size() - 1 - i]
		fps_1pct = 1000.0 / maxf(0.01, soma_pior / n1)
	var pior_5s := 0.0
	for i in range(_idx_5s, _frames_5s.size()):
		pior_5s = maxf(pior_5s, _frames_5s[i]["dt_ms"])
	var fps_min_5s := (1000.0 / pior_5s) if pior_5s > 0.0 else 0.0
	var passo_ms: float = 1000.0 / float(p.passo_hz)
	var fisica_ms: float = passo_ms * max_r
	topo.text = "\n".join([
		"DESEMPENHO [F] (%d× globo · %d bolas)" % [p.n_globos, p.n_globos * 60],
		"Godot 4.8 · %s" % preset,
		"FPS: %.1f | 1%% low: %.1f | mín 5s: %.1f" % [fps_med, fps_1pct, fps_min_5s],
		"Frame: %.2f ms (pior 5s: %.2f ms)" % [frame_ms, pior_5s],
		"Física: %.2f / %.2f ms (%.0f Hz × %d sub)" % [fisica_ms, passo_ms, p.passo_hz, p.subpassos],
	])

	var pausado_int := 1 if p.pausado else 0
	if btn_pausar and _pausado_ant != pausado_int:
		_pausado_ant = pausado_int
		_aplicar_cor_botao(btn_pausar, BOTAO_ON if p.pausado else BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)
	var lenta_int := 1 if p.escala_tempo < 0.5 else 0
	if btn_lenta and _lenta_ant != lenta_int:
		_lenta_ant = lenta_int
		_aplicar_cor_botao(btn_lenta, BOTAO_ON if p.escala_tempo < 0.5 else BOTAO_OFF, Color(0.55, 0.70, 0.90, 0.25), 5, 8, 3)

	if p.medida.rodando or p.medida.preparada:
		atualizar_benchmark()

	if info_card and info_card.visible and info_texto_lbl:
		var vel := "pausado" if p.pausado else ("câmera lenta %.2f×" % p.escala_tempo if p.escala_tempo < 0.99 else "tempo real")
		var d0: String = p.fisica.digest_final_slot(0)
		var d0_esp: String = p.fisica.digest_esperado(0)
		var d_info := d0 if d0 != "" else "%s (esperado)" % d0_esp
		var audio_st := "Volume %.0f dB" % p.volume_db if p.musica_ativa else "MUDO"
		var rep: Dictionary = p.reproducao_info
		var inf := [
			"INFO TÉCNICA [I]",
			"",
			"SORTEIO",
			"Globos: %d de 7 (%d bolas)" % [p.n_globos, p.n_globos * 60],
			"Globo 1: %s" % _rotulo_estado_tecnico(p.estado_globo(0)),
			"Tempo: %s (%.1f s)" % [vel, t],
			"Semente do globo 1: %s" % p.cena_semente_str(0),
			"Digest: %s" % d_info,
			"",
			"LOCAL E CLIMA",
			"Local: %s" % str(rep["localidade"]),
			"Altitude: %.0f m" % float(rep["altitude_m"]),
			"Física ambiental: %s" % str(rep["modo_fisica"]),
			"Clima: %s" % str(rep["origem_clima"]),
			"Temperatura: %.1f °C" % float(rep["temperatura_c"]),
			"Pressão: %.1f hPa" % float(rep["pressao_hpa"]),
			"Umidade: %.0f%%" % float(rep["umidade_pct"]),
			"",
			"FÍSICA LOCAL",
			"Gravidade: 9.8066 m/s²",
			"Densidade do ar: 1.204 kg/m³",
			"Restituição: ×1.000",
			"Atrito: ×1.000",
			"",
			"GLOBO 1",
			"Roda de pás: %.0f rpm (%.0f na fase lenta)" % [p.rpm_roda, p.rpm_roda_lento],
			"Hastes: %.0f rpm (%.0f na fase lenta)" % [p.rpm_agitador, p.rpm_agitador_lento],
			"",
			"DESEMPENHO",
			"Física: %.2f ms por passo de %.2f ms" % [fisica_ms, passo_ms],
			"Áudio: %s" % audio_st,
		]
		if rep.get("ativo", false):
			inf.append_array(["", "REPRODUÇÃO", "Arquivo: %s" % str(rep["arquivo"]).get_file()])
		info_texto_lbl.text = "\n".join(inf)

	# Atualiza textos dos placares (1 globo ou multi-globo)
	if p.n_globos == 1:
		var pl0: Dictionary = p.bolas_placar_globo(0)
		var conf0: Array = pl0["confirmadas"]
		var ex0: int = int(pl0["em_exibicao"])
		var est_cod: int = p.estado_globo(0)
		placar_1g_titulo.text = _rotulo_estado_sorteio(est_cod)
		if ex0 > 0:
			placar_1g_sub.text = "Exibindo bola %02d · %d / 6" % [ex0, conf0.size()]
		else:
			placar_1g_sub.text = "%d / 6 · Semente %s" % [conf0.size(), p.cena_semente_str(0)]
		var st_ponto := placar_1g_ponto.get_theme_stylebox("panel") as StyleBoxFlat
		st_ponto.bg_color = COR_FIM if est_cod == 8 else (COR_VIVO if est_cod > 0 else COR_ESPERA)
	else:
		for k in p.n_globos:
			var pl_k: Dictionary = p.bolas_placar_globo(k)
			var conf_k: Array = pl_k["confirmadas"]
			var ex_k: int = int(pl_k["em_exibicao"])
			var est_k: int = p.estado_globo(k)
			var card_d: Dictionary = cards_multi[k]
			var lbl_k: Label = card_d["status_lbl"]
			if ex_k > 0:
				lbl_k.text = "Exibindo %02d · %d/6" % [ex_k, conf_k.size()]
			else:
				var fase_k := "Fim" if est_k == 8 else ("Ativo" if est_k > 0 else "Pronto")
				var sem_s := str(p.globos_cena[k].get("semente_str", "?"))
				var sem_curto := sem_s if sem_s.length() <= 6 else sem_s.substr(0, 6) + "…"
				lbl_k.text = "%s · %d/6 · s%s" % [fase_k, conf_k.size(), sem_curto]

	if cam2_card and cam2_card.visible:
		cam2_titulo.text = "CAM 2 · G%d CLOSE-UP [V]" % (p.globo_focado + 1)

	var linhas := [
		"física: %.1f s calculados%s · r %.3f" % [m["calculado_s"], " (fim)" if m["fim"] else "", max_r],
	]
	if m["fim"]:
		var d: String = p.fisica.digest_final_slot(0)
		linhas.append("digest %s %s" % [d, "= referência" if d == p.fisica.digest_esperado(0) else "≠ referência"])
	var a: Dictionary = p.fisica.autoteste_estado()
	if a["rodando"] or a["feitos"] > 0:
		linhas.append("autoteste: %d/%d iguais de %d%s" % [a["iguais"], a["feitos"], a["total"], (" · divergentes: " + a["divergentes"]) if a["divergentes"] != "" else ""])
	estado_txt.text = "\n".join(linhas)
