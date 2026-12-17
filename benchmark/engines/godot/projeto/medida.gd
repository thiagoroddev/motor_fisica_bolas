# Benchmark de engines (E11 · F2a, TASK-SPIKE-012; em benchmark/ desde a TASK-SPIKE-019): a medida de uma rodada, no registro comum de toda engine
# (benchmark/esquema/registro.schema.json, versão 1). Só roda quando o mantenedor aperta Medir (Espaço).
#
# - quadros: intervalos entre os _process durante o roteiro (o laço da Godot desenha um quadro por _process)
# - física: o nucleo_nativo calcula numa thread própria, em blocos; daqui saem o custo acumulado, o r e o
#   avanço do tempo simulado a cada quadro (passos por quadro)
# - ponte: o custo do Fisica.quadro_em (extensão → nucleo_nativo), medido em volta da chamada
# - render: monitores da Godot a cada quadro (tempo de CPU e GPU do desenho do viewport, draw calls, primitivas)
# - memória: o pico do processo (VmHWM do /proc, Linux e Android) e a memória de vídeo
# - envio: POST /medida no servir.mjs, que valida e grava em benchmark/resultados/; sem rede, fica em
#   user://medidas/
extends RefCounted

const LIMIAR_16 := 1000.0 / 60.0
const LIMIAR_33 := 1000.0 / 30.0

var preparada := false
var rodando := false
var tarefa := "TASK-SPIKE-016"
## --medir (diagnóstico): fecha o app quando o envio da rodada termina.
var sair_ao_fim := false
var roteiro_s := 70.0
var inicio_iso := ""
var _ultimo_us := 0
var _ultimo_t := -1.0
var _intervalos := PackedFloat64Array()
var _por_camera := {}
var _ffi := PackedFloat64Array()
var _passos_quadro := PackedFloat64Array()
var _cpu_ms := PackedFloat64Array()
var _gpu_ms := PackedFloat64Array()
var _draw_calls := PackedFloat64Array()
var _primitivas := PackedFloat64Array()
var _temperatura_inicio = null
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
	_ultimo_t = -1.0
	_temperatura_inicio = _temperatura_c()
	RenderingServer.viewport_set_measure_render_time(p.get_viewport().get_viewport_rid(), true)
	p.definir_camera(0)


func descartar() -> void:
	preparada = false
	rodando = false
	for v in [_intervalos, _ffi, _passos_quadro, _cpu_ms, _gpu_ms, _draw_calls, _primitivas]:
		v.clear()
	_por_camera.clear()
	progresso = 0.0


func ffi(us: float) -> void:
	if rodando:
		_ffi.append(us)


func quadro(p: Node3D, t: float) -> void:
	var agora := Time.get_ticks_usec()
	if _ultimo_us > 0:
		var ms := (agora - _ultimo_us) / 1000.0
		_intervalos.append(ms)
		var nome: String = p.nome_camera_atual()
		if not _por_camera.has(nome):
			_por_camera[nome] = PackedFloat64Array()
		_por_camera[nome].append(ms)
		_passos_quadro.append((t - _ultimo_t) * p.passo_hz * p.subpassos)
		var vp := p.get_viewport().get_viewport_rid()
		_cpu_ms.append(RenderingServer.viewport_get_measured_render_time_cpu(vp))
		_gpu_ms.append(RenderingServer.viewport_get_measured_render_time_gpu(vp))
		_draw_calls.append(Performance.get_monitor(Performance.RENDER_TOTAL_DRAW_CALLS_IN_FRAME))
		_primitivas.append(Performance.get_monitor(Performance.RENDER_TOTAL_PRIMITIVES_IN_FRAME))
	_ultimo_us = agora
	_ultimo_t = t
	progresso = t / roteiro_s
	if t >= roteiro_s:
		rodando = false
		_terminar(p)


static func _media_pico(v: PackedFloat64Array, casas: float):
	if v.is_empty():
		return null
	var soma := 0.0
	var pico := 0.0
	for x in v:
		soma += x
		pico = maxf(pico, x)
	return {"medio": snappedf(soma / v.size(), casas), "pico": snappedf(pico, casas)}


static func _baixo(ordenados: PackedFloat64Array, fracao: float) -> float:
	var n := maxi(1, int(ceil(ordenados.size() * fracao)))
	var soma := 0.0
	for i in n:
		soma += ordenados[ordenados.size() - 1 - i]
	return snappedf(1000.0 / (soma / n), 0.1)


static func _minimo_5s(v: PackedFloat64Array) -> float:
	# Menor FPS médio numa janela deslizante de 5 s de quadros consecutivos.
	var soma := 0.0
	for x in v:
		soma += x
	if soma < 5000.0:
		return snappedf(v.size() / (soma / 1000.0), 0.1)
	var minimo := INF
	var ini := 0
	var janela := 0.0
	for fim in v.size():
		janela += v[fim]
		while janela - v[ini] >= 5000.0:
			janela -= v[ini]
			ini += 1
		if janela >= 5000.0:
			minimo = minf(minimo, (fim - ini + 1) / (janela / 1000.0))
	return snappedf(minimo, 0.1)


static func _estatisticas(v: PackedFloat64Array) -> Dictionary:
	var soma := 0.0
	var e16 := 0
	var e33 := 0
	for x in v:
		soma += x
		e16 += int(x > LIMIAR_16)
		e33 += int(x > LIMIAR_33)
	var ordenados := v.duplicate()
	ordenados.sort()
	return {
		"quadros": v.size(),
		"segundos": snappedf(soma / 1000.0, 0.01),
		"fps_medio": snappedf(v.size() / (soma / 1000.0), 0.1),
		"mediana_ms": snappedf(ordenados[ordenados.size() / 2], 0.01),
		"fps_1pct_baixo": _baixo(ordenados, 0.01),
		"fps_01pct_baixo": _baixo(ordenados, 0.001),
		"pior_quadro_ms": snappedf(ordenados[ordenados.size() - 1], 0.01),
		"fps_minimo_5s": _minimo_5s(v),
		"engasgos_16ms": e16,
		"engasgos_33ms": e33,
	}


## O texto de um arquivo do sistema (/proc, /sys), ou null. No Android o FileAccess da Godot 4.8 passa
## pelo Java e recusa caminhos fora das pastas do app (TASK-SPIKE-012: /proc e /sys deram null); ali a
## leitura vai direto ao Java, pelo JavaClassWrapper (java.nio.file.Files.readAllBytes, API 26+).
static func _ler_texto(caminho: String):
	if OS.has_feature("android"):
		# Cada passo pode dar null (classe ausente, exceção do Java): conferir todos, porque um método
		# chamado sobre null interromperia o fim da rodada e a perderia.
		var sistemas = JavaClassWrapper.wrap("java.nio.file.FileSystems")
		var arquivos = JavaClassWrapper.wrap("java.nio.file.Files")
		if sistemas == null or arquivos == null:
			return null
		var sistema = sistemas.getDefault()
		if sistema == null:
			return null
		var caminho_java = sistema.getPath(caminho, PackedStringArray())
		if caminho_java == null:
			return null
		var bytes = arquivos.readAllBytes(caminho_java)
		return bytes.get_string_from_utf8() if bytes is PackedByteArray else null
	var f := FileAccess.open(caminho, FileAccess.READ)
	if f == null:
		return null
	# O /proc informa tamanho 0: lê linha a linha até o fim.
	var linhas := PackedStringArray()
	while not f.eof_reached():
		linhas.append(f.get_line())
	return "\n".join(linhas)


## O número da linha "<chave>: <número> ..." de um arquivo do /proc, ou null.
static func _campo_proc(caminho: String, chave: String):
	var texto = _ler_texto(caminho)
	if texto == null:
		return null
	for linha in String(texto).split("\n"):
		if linha.begins_with(chave + ":"):
			return float(linha.split(":")[1].strip_edges().split(" ")[0])
	return null


static func _vm_hwm_mb():
	var kb = _campo_proc("/proc/self/status", "VmHWM")
	return snappedf(kb / 1024.0, 0.1) if kb != null else null


## RAM física em bytes. No Android a Godot 4.8 devolve -1 em get_memory_info: vem do /proc/meminfo.
static func _ram_bytes() -> float:
	var ram := float(OS.get_memory_info().get("physical", -1))
	if ram > 0:
		return ram
	var kb = _campo_proc("/proc/meminfo", "MemTotal")
	return kb * 1024.0 if kb != null else -1.0


static func _temperatura_c():
	# Android: a zona térmica 0 costuma ser a da CPU; em muitos aparelhos o sistema não deixa ler.
	if not OS.has_feature("android"):
		return null
	var texto = _ler_texto("/sys/class/thermal/thermal_zone0/temp")
	if texto == null:
		return null
	var v := String(texto).strip_edges()
	return snappedf(float(v) / 1000.0, 0.1) if v.is_valid_float() else null


## Taxa da tela em Hz. No Android a da Godot 4.8 (screen_get_refresh_rate) deu 20 num aparelho de 120 Hz
## (TASK-SPIKE-012): ali vale a do modo de tela em uso (Display.getMode().getRefreshRate()), pelo Java.
static func _atualizacao_hz():
	if OS.has_feature("web"):
		var r := DisplayServer.screen_get_refresh_rate()
		return snappedf(r, 0.01) if r > 0.0 else null
	if not OS.has_feature("android"):
		return snappedf(DisplayServer.screen_get_refresh_rate(), 0.01)
	if not Engine.has_singleton("AndroidRuntime"):
		return null
	var atividade = Engine.get_singleton("AndroidRuntime").getActivity()
	if atividade == null:
		return null
	var janelas = atividade.getWindowManager()
	if janelas == null:
		return null
	var tela = janelas.getDefaultDisplay()
	if tela == null:
		return null
	var modo = tela.getMode()
	return snappedf(float(modo.getRefreshRate()), 0.01) if modo != null else null


static func _pacote_bytes():
	if OS.has_feature("web"):
		if Engine.has_singleton("JavaScriptBridge"):
			var tot = JavaScriptBridge.eval("((performance.getEntriesByType('navigation')[0]?.transferSize || 0) + performance.getEntriesByType('resource').reduce((a, r) => a + (r.encodedBodySize || r.transferSize || 0), 0))")
			if (tot is int or tot is float) and float(tot) > 0.0:
				return int(tot)
		return null
	# Executável exportado: o binário e o .pck ao lado. Pelo editor não há pacote.
	if not OS.has_feature("template") or OS.has_feature("android"):
		return null
	var exe := OS.get_executable_path()
	var total := 0
	for caminho in [exe, exe.get_basename() + ".pck"]:
		var f := FileAccess.open(caminho, FileAccess.READ)
		if f:
			total += f.get_length()
	return total


func _numeros(p: Node3D) -> Array:
	var q: PackedFloat64Array = p.quadro_atual
	var n := []
	if q.size() > 13:
		for k in int(q[7]):
			n.append(int(q[8 + k]))
	return n


func _terminar(p: Node3D) -> void:
	var cameras := {}
	for nome in _por_camera:
		cameras[nome] = _estatisticas(_por_camera[nome])
	var m: Dictionary = p.fisica.metricas_slot(0)
	var custo_parede_s := 0.0
	var custo_cpu_total_s := 0.0
	var esperas_total := 0
	for k in p.n_globos:
		var mk: Dictionary = p.fisica.metricas_slot(k)
		var ck := float(mk["custo_s"])
		custo_parede_s = maxf(custo_parede_s, ck)
		custo_cpu_total_s += ck
		esperas_total += int(mk["esperas"])
	var janela := DisplayServer.window_get_size()
	var escala := float(p.estado.get("escala", "1"))
	var passos := int(round(m["calculado_s"] * p.passo_hz))
	var android := OS.has_feature("android")
	var web := OS.has_feature("web")
	var ausentes := {
		"fisica.ms_por_passo.pico": "a física roda numa thread própria, em blocos de 15 quadros, e o nucleo_nativo só soma o custo: sai a média sem pico",
	}
	var js_heap_mb = null
	if web:
		if Engine.has_singleton("JavaScriptBridge"):
			var hb = JavaScriptBridge.eval("(window.performance && performance.memory) ? (performance.memory.usedJSHeapSize / 1048576) : null")
			if hb is float or hb is int:
				js_heap_mb = snappedf(float(hb), 0.1)
		if js_heap_mb == null:
			ausentes["memoria.js_heap_mb"] = "o navegador não expõe performance.memory.usedJSHeapSize"
	else:
		ausentes["memoria.js_heap_mb"] = "só existe na web"
	var ms_passo = null
	if passos > 0:
		ms_passo = {"medio": snappedf(custo_parede_s * 1000.0 / passos, 0.0001), "pico": null}
	else:
		ausentes["fisica.ms_por_passo"] = "nenhum passo calculado"
	var temp_fim = _temperatura_c()
	var termico = null
	if android:
		termico = {"temperatura_inicio_c": _temperatura_inicio, "temperatura_fim_c": temp_fim, "estado": null}
		ausentes["aparelho.termico.estado"] = "a Godot 4.8 não expõe o estado térmico do Android"
		if _temperatura_inicio == null:
			ausentes["aparelho.termico.temperatura_inicio_c"] = "o sistema não deixou ler /sys/class/thermal (nem pelo Java)"
		if temp_fim == null:
			ausentes["aparelho.termico.temperatura_fim_c"] = "o sistema não deixou ler /sys/class/thermal (nem pelo Java)"
	var pacote = _pacote_bytes()
	if pacote == null:
		if web:
			ausentes["carregamento.pacote_bytes"] = "o navegador não informou transferSize/encodedBodySize dos recursos"
		else:
			ausentes["carregamento.pacote_bytes"] = "a Godot não informa o caminho do APK" if android else "rodando pelo editor, sem pacote exportado"
	var pico_processo = null if web else _vm_hwm_mb()
	if pico_processo == null:
		if web:
			ausentes["memoria.pico_processo_mb"] = "o navegador não expõe /proc/self/status (VmHWM)"
		else:
			ausentes["memoria.pico_processo_mb"] = "o sistema não deixou ler o VmHWM de /proc/self/status" + (" (nem pelo Java)" if android else "")
	var gpu = _media_pico(_gpu_ms, 0.01)
	var gpu_tem := false
	for x in _gpu_ms:
		gpu_tem = gpu_tem or x > 0.0
	if not gpu_tem:
		gpu = null
		ausentes["render.gpu_ms"] = "o renderizador não mediu o tempo de GPU (viewport_get_measured_render_time_gpu = 0)"
	var ram := _ram_bytes()
	if ram <= 0 and web and Engine.has_singleton("JavaScriptBridge"):
		var dm = JavaScriptBridge.eval("navigator.deviceMemory || -1")
		if (dm is float or dm is int) and float(dm) > 0.0:
			ram = float(dm) * 1073741824.0
	if ram <= 0:
		if web:
			ausentes["aparelho.ram_gb"] = "o navegador não expõe navigator.deviceMemory nem memória física"
		else:
			ausentes["aparelho.ram_gb"] = "nem a Godot (get_memory_info) nem o /proc/meminfo%s informaram a RAM" % (" lido pelo Java" if android else "")
	var hz = _atualizacao_hz()
	if hz == null:
		ausentes["aparelho.atualizacao_hz"] = "o navegador não expõe a taxa de atualização da tela" if web else "o Java não informou o modo da tela (Display.getMode)"
	var tela := DisplayServer.screen_get_size()
	var marcas: Dictionary = p.marcas_ms.duplicate()
	for k in marcas:
		if marcas[k] == null:
			ausentes["carregamento.marcas_ms." + k] = "a marca não foi registrada nesta sessão"
	var globos_reg := []
	var todos_digests_ok := true
	for k in p.n_globos:
		var d_k: String = p.fisica.digest_final_slot(k)
		var esp_k: String = p.fisica.digest_esperado(k)
		var sem_k: int = p.cena_semente() if k == 0 else p.fisica.semente_referencia(k)
		if d_k == "":
			ausentes["fisica.globos.%d.digest" % k] = "a física ainda não tinha terminado o sorteio ao fim do roteiro"
		elif d_k != esp_k:
			todos_digests_ok = false
		globos_reg.append({
			"semente": sem_k,
			"rpm": null,
			"digest": d_k if d_k != "" else null,
			"digest_esperado": esp_k,
			"numeros": p.sorteados_globo(k),
		})
	var digest: String = str(globos_reg[0]["digest"]) if globos_reg[0]["digest"] != null else ""
	var serie := []
	for x in _intervalos:
		serie.append(snappedf(x, 0.01))

	var navegador = str(JavaScriptBridge.eval("navigator.userAgent")) if (web and Engine.has_singleton("JavaScriptBridge")) else null
	if web and (navegador == null or str(navegador) == ""):
		navegador = null
		ausentes["identificacao.navegador"] = "JavaScriptBridge indisponível para ler navigator.userAgent"
	var nucleos := maxi(1, OS.get_processor_count())
	var r := {
		"versao_esquema": 1,
		"identificacao": {
			"engine": "godot",
			"versao_engine": Engine.get_version_info()["string"],
			"linguagem": "GDScript",
			"renderizador": p.renderizador,
			"plataforma": p.plataforma,
			"navegador": navegador,
			"tarefa": tarefa,
			"inicio": inicio_iso,
		},
		"aparelho": {
			"modelo": OS.get_model_name(),
			"so": OS.get_name() + " " + OS.get_version(),
			"cpu": OS.get_processor_name(),
			"nucleos": nucleos,
			"ram_gb": snappedf(ram / 1073741824.0, 0.1) if ram > 0 else null,
			"gpu": RenderingServer.get_video_adapter_name(),
			"driver": RenderingServer.get_video_adapter_api_version(),
			"tela": [tela.x, tela.y],
			"densidade_dpi": DisplayServer.screen_get_dpi(),
			"atualizacao_hz": hz,
			"orientacao": "retrato" if janela.y > janela.x else "paisagem",
			"resolucao_desenho": [maxi(1, int(janela.x * escala)), maxi(1, int(janela.y * escala))],
			"termico": termico,
		},
		"configuracao": {
			"versao_contrato": int(p.painel_json["versao"]),
			"preset": p.preset_origem,
			"personalizado": p.personalizado,
			"efeitos_pedidos": p.estado,
			"efeitos_efetivos": p.get_meta("efeitos_efetivos", {}),
			"indisponiveis": p.indisponiveis(),
			"escala_resolucao": escala,
			"vsync": DisplayServer.window_get_vsync_mode() != DisplayServer.VSYNC_DISABLED,
			"carga": {"globos": p.n_globos, "tvs": p.tem_tv_ativa(), "placar": p.painel.placar_visivel, "som": p.tem_audio_ativo()},
		},
		"carregamento": {"marcas_ms": marcas, "pacote_bytes": pacote},
		"quadros": {
			"roteiro_s": roteiro_s,
			"total": _estatisticas(_intervalos),
			"por_camera": cameras,
			"serie_ms": serie,
		},
		"fisica": {
			"passo_hz": p.passo_hz,
			"subpassos": p.subpassos,
			"globos": globos_reg,
			"passos": passos,
			"subpassos_total": passos * p.subpassos,
			"ms_por_passo": ms_passo,
			"passos_por_quadro": _media_pico(_passos_quadro, 0.01),
			"calculado_s": snappedf(m["calculado_s"], 0.001),
			"custo_s": snappedf(custo_parede_s, 0.001),
			"r": snappedf(custo_parede_s / maxf(0.001, m["calculado_s"]), 0.0001),
			"esperas": esperas_total,
		},
		"ponte": {
			"tipo": "ffi",
			"chamadas": _ffi.size(),
			"us_medio": _media_pico(_ffi, 0.01)["medio"] if not _ffi.is_empty() else null,
			"us_pior": _media_pico(_ffi, 0.01)["pico"] if not _ffi.is_empty() else null,
		},
		"render": {
			"cpu_ms": _media_pico(_cpu_ms, 0.01),
			"gpu_ms": gpu,
			"draw_calls": _media_pico(_draw_calls, 0.1),
			"triangulos": _media_pico(_primitivas, 1.0),
		},
		"memoria": {
			"pico_processo_mb": pico_processo,
			"video_mb": snappedf(Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED) / 1048576.0, 0.1),
			"js_heap_mb": js_heap_mb,
		},
		"ausentes": ausentes,
		"extra": {
			"pico_estatico_godot_mb": snappedf(OS.get_static_memory_peak_usage() / 1048576.0, 0.1),
			"custo_cpu_soma_s": snappedf(custo_cpu_total_s, 0.001),
			"cpu_ms_e": "viewport_get_measured_render_time_cpu: só a CPU do desenho, sem scripts nem física",
			"triangulos_e": "RENDER_TOTAL_PRIMITIVES_IN_FRAME",
		},
	}
	var t: Dictionary = r["quadros"]["total"]
	resultado = "%s · %s FPS (1%% baixo %s, pior %s ms) · r %.3f · digest %s" % [
		("personalizado" if p.personalizado else p.preset_origem).to_upper(), t["fps_medio"], t["fps_1pct_baixo"],
		t["pior_quadro_ms"], r["fisica"]["r"], "ok" if (digest != "" and todos_digests_ok) else "DIFERENTE"]
	_enviar(p, r)


static func _achar_registro_mjs() -> String:
	for base in [ProjectSettings.globalize_path("res://"), OS.get_executable_path().get_base_dir()]:
		var dir: String = base
		for _i in 6:
			var cand := dir.path_join("benchmark/registro.mjs")
			if FileAccess.file_exists(cand):
				return cand
			var pai := dir.get_base_dir()
			if pai == dir or pai == "":
				break
			dir = pai
	return ""


static func _gravar_pelo_registro(arquivo_local: String) -> String:
	if OS.has_feature("android") or OS.has_feature("web"):
		return ""
	var reg := _achar_registro_mjs()
	if reg == "":
		return ""
	var saida := []
	var code := OS.execute("node", [reg, "gravar", arquivo_local], saida, true)
	if code == 0 and saida.size() > 0:
		var txt := String(saida[0]).strip_edges()
		if txt != "":
			return txt
	return ""


func _enviar(p: Node3D, r: Dictionary) -> void:
	var texto := JSON.stringify(r)
	var nome := "%s--godot-%s-%s%s.json" % [inicio_iso.replace(":", "-"), p.plataforma, p.preset_origem, "-personalizado" if p.personalizado else ""]
	DirAccess.make_dir_recursive_absolute("user://medidas")
	var caminho_local := ProjectSettings.globalize_path("user://medidas/" + nome)
	var f := FileAccess.open("user://medidas/" + nome, FileAccess.WRITE)
	if f:
		f.store_string(texto)
		f.close()
	var http := HTTPRequest.new()
	http.timeout = 2.0
	p.add_child(http)
	http.request_completed.connect(func(res: int, codigo: int, _h, corpo: PackedByteArray) -> void:
		if res == HTTPRequest.RESULT_SUCCESS and codigo == 200:
			resultado += "\ngravada em " + corpo.get_string_from_utf8()
		else:
			var gravado := _gravar_pelo_registro(caminho_local)
			if gravado != "":
				resultado += "\ngravada em " + gravado
			elif res == HTTPRequest.RESULT_SUCCESS:
				resultado += "\nrecusada pelo servidor (%d): %s\nficou em %s" % [codigo, corpo.get_string_from_utf8().left(300), caminho_local]
			else:
				resultado += "\nsem servidor (%d): ficou em %s" % [res, caminho_local]
		http.queue_free()
		if p.painel:
			p.painel.atualizar_benchmark()
		if sair_ao_fim:
			print(resultado)
			p.fisica.encerrar()
			p.get_tree().quit())
	var servidor: String = p.painel.servidor()
	http.request(servidor + "/medida", ["Content-Type: application/json"], HTTPClient.METHOD_POST, texto)
