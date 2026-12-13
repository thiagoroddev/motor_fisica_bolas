# Laboratório do E11 · F2a (TASK-SPIKE-012): a medida de uma rodada (Espaço) no formato do registro do
# painel.json (o medidas.js do E2 com os campos do E11).
#
# - FPS: intervalos entre os _process durante o roteiro (o laço da Godot desenha um quadro por _process)
#   - fps_medio = quadros / segundos; fps_1pct_baixo = 1000 / média do 1% de intervalos mais longos
# - ffi_us: o custo do Fisica.quadro_em (extensão → nucleo_nativo), medido em volta da chamada
# - memória: o pico do processo (VmHWM do /proc, Linux e Android) e o pico estático da Godot
# - envio: POST /medida no servir.mjs; sem rede, grava em user://medidas/
extends RefCounted

var preparada := false
var rodando := false
var tarefa := "TASK-SPIKE-012"
var roteiro_s := 70.0
var inicio_iso := ""
var _ultimo_us := 0
var _intervalos := PackedFloat64Array()
var _por_camera := {}
var _ffi := PackedFloat64Array()
var resultado := ""  # texto do último resultado, para o painel
var progresso := 0.0


func preparar(p: Node3D) -> void:
	descartar()
	preparada = true
	roteiro_s = p.painel_json["medida"]["roteiro_s"]
	resultado = "medida: esperando o primeiro bloco da física…"


func comecar(p: Node3D) -> void:
	preparada = false
	rodando = true
	inicio_iso = Time.get_datetime_string_from_system(true) + "Z"
	_ultimo_us = 0
	p.definir_camera(0)


func descartar() -> void:
	preparada = false
	rodando = false
	_intervalos.clear()
	_por_camera.clear()
	_ffi.clear()
	progresso = 0.0


func ffi(us: float) -> void:
	if rodando:
		_ffi.append(us)


func quadro(p: Node3D, t: float) -> void:
	var agora := Time.get_ticks_usec()
	if _ultimo_us > 0:
		var ms := (agora - _ultimo_us) / 1000.0
		_intervalos.append(ms)
		var nome: String = p.cena["cameras"][p.camera_atual]["nome"]
		if not _por_camera.has(nome):
			_por_camera[nome] = PackedFloat64Array()
		_por_camera[nome].append(ms)
	_ultimo_us = agora
	progresso = t / roteiro_s
	if t >= roteiro_s:
		rodando = false
		_terminar(p)


static func _estatisticas(v: PackedFloat64Array) -> Dictionary:
	if v.is_empty():
		return {}
	var soma := 0.0
	for x in v:
		soma += x
	var ordenados := v.duplicate()
	ordenados.sort()
	var n := maxi(1, int(ceil(ordenados.size() * 0.01)))
	var piores := 0.0
	for i in n:
		piores += ordenados[ordenados.size() - 1 - i]
	return {
		"quadros": v.size(),
		"fps_medio": snappedf(v.size() / (soma / 1000.0), 0.1),
		"fps_1pct_baixo": snappedf(1000.0 / (piores / n), 0.1),
		"pior_quadro_ms": snappedf(ordenados[ordenados.size() - 1], 0.01),
	}


static func _vm_hwm_mb() -> float:
	var f := FileAccess.open("/proc/self/status", FileAccess.READ)
	if f == null:
		return -1.0
	# O /proc informa tamanho 0: lê linha a linha até o fim.
	while not f.eof_reached():
		var linha := f.get_line()
		if linha.begins_with("VmHWM:"):
			return snappedf(float(linha.split(":")[1].strip_edges().split(" ")[0]) / 1024.0, 0.1)
	return -1.0


func _terminar(p: Node3D) -> void:
	var geral := _estatisticas(_intervalos)
	var cameras := {}
	for nome in _por_camera:
		cameras[nome] = _estatisticas(_por_camera[nome])
	var ffi_soma := 0.0
	var ffi_pior := 0.0
	for x in _ffi:
		ffi_soma += x
		ffi_pior = maxf(ffi_pior, x)
	var m: Dictionary = p.fisica.metricas()
	var janela := DisplayServer.window_get_size()
	var r := {
		"tarefa": tarefa,
		"engine": "godot",
		"versao_engine": Engine.get_version_info()["string"],
		"plataforma": p.plataforma,
		"renderizador": p.renderizador,
		"aparelho": {
			"modelo": OS.get_model_name(),
			"so": OS.get_name() + " " + OS.get_version(),
			"cpu": OS.get_processor_name(),
			"nucleos": OS.get_processor_count(),
			"gpu": RenderingServer.get_video_adapter_name(),
			"driver": RenderingServer.get_video_adapter_api_version(),
			"janela": [janela.x, janela.y],
			"densidade_dpi": DisplayServer.screen_get_dpi(),
			"atualizacao_hz": DisplayServer.screen_get_refresh_rate(),
			"vsync": DisplayServer.window_get_vsync_mode() != DisplayServer.VSYNC_DISABLED,
		},
		"preset_origem": p.preset_origem,
		"personalizado": p.personalizado,
		"efeitos": p.get_meta("efeitos_efetivos", {}),
		"efeitos_pedidos": p.estado,
		"indisponiveis": p.indisponiveis(),
		"fps_medio": geral.get("fps_medio"),
		"fps_1pct_baixo": geral.get("fps_1pct_baixo"),
		"pior_quadro_ms": geral.get("pior_quadro_ms"),
		"por_camera": cameras,
		"primeiro_quadro_s": snappedf(p.primeiro_quadro_s, 0.001),
		"quadros": _intervalos,
		"fisica": {
			"calculado_s": m["calculado_s"], "custo_s": m["custo_s"], "r": m["r"], "esperas": m["esperas"],
			"fim": m["fim"], "digest_final": p.fisica.digest_final(), "digest_esperado": p.fisica.digest_esperado(0),
		},
		"ffi_us": {"medio": snappedf(ffi_soma / maxf(1, _ffi.size()), 0.01), "pior": snappedf(ffi_pior, 0.01), "chamadas": _ffi.size()},
		"memoria_mb": {"pico_processo": _vm_hwm_mb(), "pico_estatico_godot": snappedf(OS.get_static_memory_peak_usage() / 1048576.0, 0.1), "video": snappedf(Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1048576.0, 0.1)},
		"orientacao": "retrato" if janela.y > janela.x else "paisagem",
		"inicio": inicio_iso,
	}
	resultado = "%s · %s FPS (1%% baixo %s, pior %s ms) · r %.3f · digest %s" % [
		"personalizado" if p.personalizado else p.preset_origem, r["fps_medio"], r["fps_1pct_baixo"],
		r["pior_quadro_ms"], m["r"], "ok" if r["fisica"]["digest_final"] == r["fisica"]["digest_esperado"] else "DIFERENTE"]
	_enviar(p, r)


func _enviar(p: Node3D, r: Dictionary) -> void:
	var texto := JSON.stringify(r)
	var nome := "%s--godot-%s-%s%s.json" % [inicio_iso.replace(":", "-"), p.plataforma, p.preset_origem, "-personalizado" if p.personalizado else ""]
	DirAccess.make_dir_recursive_absolute("user://medidas")
	var f := FileAccess.open("user://medidas/" + nome, FileAccess.WRITE)
	if f:
		f.store_string(texto)
		f.close()
	var http := HTTPRequest.new()
	http.timeout = 10.0
	p.add_child(http)
	http.request_completed.connect(func(res: int, codigo: int, _h, corpo: PackedByteArray) -> void:
		if res == HTTPRequest.RESULT_SUCCESS and codigo == 200:
			resultado += "\ngravada em " + corpo.get_string_from_utf8()
		else:
			resultado += "\nsem servidor (%d/%d): ficou em %s" % [res, codigo, ProjectSettings.globalize_path("user://medidas/" + nome)]
		http.queue_free())
	var servidor: String = p.painel.servidor()
	http.request(servidor + "/medida", ["Content-Type: application/json"], HTTPClient.METHOD_POST, texto)
