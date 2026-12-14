# Benchmark de engines (E11 · F2a, TASK-SPIKE-012; em benchmark/ desde a TASK-SPIKE-019): leitura do cena.json v1 em GDScript.
# Porte do web/comum/cena.js do E2 (o mesmo que o Bevy, o Babylon e o Three fazem): papel de cada malha
# pelo tema e pose das peças animadas a partir do quadro de estado v1.
#
# Referencial: o do glTF e do quadro v1, que é o da Godot (destro, Y para cima, metros): sem conversão.
class_name Cena
extends RefCounted

## Nós que o quadro v1 move. As travas ficam paradas (travas_abertas não está no quadro v1).
const NOS_ANIMADOS: Array[String] = [
	"roda_de_pas", "agitador", "catraca_rotativa", "pino_trava",
	"pistao_catraca_corpo", "pistao_catraca_haste", "pistao_catraca_mola",
]
## Primeiro índice das bolas no quadro v1; 7 valores por bola (px, py, pz, qx, qy, qz, qw).
const QUADRO_BOLAS := 14
const BOLAS := 60


## Papel de um nó pela primeira regra do tema que casar, descontadas as exceções.
static func papel_do_nome(regras: Array, nome: String) -> String:
	if nome == "":
		return ""
	for r in regras:
		var casa := false
		for s in r.get("igual_a", []):
			casa = casa or nome == s
		for s in r.get("comeca_com", []):
			casa = casa or nome.begins_with(s)
		if not casa:
			continue
		var excluida := false
		for chave in r.keys():
			if not chave.begins_with("exceto_se_"):
				continue
			var resto: String = chave.substr("exceto_se_".length())
			if resto.ends_with("_contem"):
				var prefixo := resto.substr(0, resto.length() - "_contem".length())
				for s in r[chave]:
					excluida = excluida or (nome.begins_with(prefixo) and nome.contains(s))
			elif resto.ends_with("_termina_com"):
				var prefixo := resto.substr(0, resto.length() - "_termina_com".length())
				for s in r[chave]:
					excluida = excluida or (nome.begins_with(prefixo) and nome.ends_with(s))
		if not excluida:
			return r["papel"]
	return ""


## Papel da malha: o do próprio nome ou, se não casar, o do nome do pai.
static func papel_da_malha(cena: Dictionary, nome: String, nome_do_pai: String) -> String:
	var regras: Array = cena["tema"]["regras"]
	var p := papel_do_nome(regras, nome)
	return p if p != "" else papel_do_nome(regras, nome_do_pai)


static func constantes(cena: Dictionary, no: String) -> Dictionary:
	for p in cena["animacao"]["pecas"]:
		var nos: Array = p["no"] if p["no"] is Array else [p["no"]]
		if no in nos:
			return p.get("constantes", {})
	return {}


static func _v(a: Array) -> Vector3:
	return Vector3(a[0], a[1], a[2])


## Pose local de cada peça animada no quadro `q`. `originais`: nome -> {posicao, rotacao, escala} do .glb.
## Devolve só os nós de `originais` que o quadro move.
static func pose_das_pecas(cena: Dictionary, q: PackedFloat64Array, originais: Dictionary) -> Dictionary:
	var pino := constantes(cena, "pino_trava")
	var pistao := constantes(cena, "pistao_catraca_corpo")
	var angulo_catraca: float = q[4]

	# Pistão (src/sorteio/mod.rs, pose_do_pistao).
	var pivo := _v(pistao["pivo"])
	var ancora := _v(pistao["ancora"])
	var pino_fechado := _v(pistao["pino_fechado"])
	var pino_atual := pivo + Quaternion(Vector3.RIGHT, angulo_catraca) * (pino_fechado - pivo)
	var repouso := pino_fechado - ancora
	var atual := pino_atual - ancora
	var eixo := atual.normalized()
	var giro := _arco(repouso.normalized(), eixo)

	var poses := {}
	for nome in originais:
		var o: Dictionary = originais[nome]
		var p := {"posicao": o["posicao"], "rotacao": o["rotacao"], "escala": o["escala"]}
		match nome:
			"roda_de_pas":
				p["rotacao"] = Quaternion(Vector3.BACK, q[2])
			"agitador":
				p["rotacao"] = Quaternion(Vector3.BACK, q[3])
			"catraca_rotativa":
				p["rotacao"] = Quaternion(Vector3.RIGHT, angulo_catraca)
			"pino_trava":
				var curso: float = pino["curso_m"]
				var frac := minf(0.0, maxf(-1.0, q[6] / curso))
				var esc: Vector3 = o["escala"]
				p["escala"] = Vector3(esc.x, pino["escala"], esc.z)
				p["posicao"] = _v(pino["origem"]) + Vector3(0, pino["deslocamento_m"] + frac * curso, 0)
			"pistao_catraca_corpo":
				p["rotacao"] = giro * o["rotacao"]
			"pistao_catraca_haste":
				p["posicao"] = pino_atual
				p["rotacao"] = giro * o["rotacao"]
			"pistao_catraca_mola":
				p["posicao"] = ancora + eixo * (_v(pistao["origem_mola"]) - ancora).length()
				p["rotacao"] = giro * o["rotacao"]
				p["escala"] = Vector3(1, 1 + (atual.length() - repouso.length()) / pistao["repouso_mola_m"], 1)
			_:
				continue
		poses[nome] = p
	return poses


## Menor rotação que leva o vetor unitário `de` ao vetor unitário `para` (Quat::from_rotation_arc).
static func _arco(de: Vector3, para: Vector3) -> Quaternion:
	var c := de.dot(para)
	if c < -0.999999:
		var eixo := (de.cross(Vector3.RIGHT) if absf(de.x) < 0.9 else de.cross(Vector3.UP)).normalized()
		return Quaternion(eixo.x, eixo.y, eixo.z, 0)
	var v := de.cross(para)
	return Quaternion(v.x, v.y, v.z, 1 + c).normalized()
