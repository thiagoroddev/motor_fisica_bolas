# Microteste de linguagem do E11 (TASK-SPIKE-012), porte em GDScript. Algoritmo: ../ALGORITMO.md.
#
# godot --headless --script microteste.gd -- <entrada.f64> [passos]
#
# Lê a entrada.f64 (os números da entrada.json em f64 little-endian), e não o texto: o String.to_float
# da Godot 4.8 não arredonda certo e a entrada sairia diferente da das outras linguagens.
#
# GDScript tipado: float é f64 e as operações saem uma a uma (sem contração em FMA), na mesma ordem do
# Rust. Lento por ser interpretado: o comparar.mjs roda o GDScript com menos passos e compara com o
# Rust no mesmo número de passos.
extends SceneTree


func _numeros(caminho: String) -> PackedFloat64Array:
	return FileAccess.get_file_as_bytes(caminho).to_float64_array()


func _parede(raio: float, k_parede: float, hc: float, d: float, vn: float) -> float:
	var pen: float = raio - d
	if pen > 0.0:
		var f: float = k_parede * sqrt(pen) * pen * (1.0 - hc * vn)
		return 0.0 if f < 0.0 else f
	return 0.0


func _bits(x: float) -> String:
	var b := PackedFloat64Array([x]).to_byte_array()
	var s := ""
	for i in range(7, -1, -1):
		s += "%02x" % b[i]
	return s


func _init() -> void:
	var args := OS.get_cmdline_user_args()
	var v := _numeros(args[0])
	var n: int = int(v[0])
	var passos: int = int(args[1]) if args.size() > 1 else int(v[1])
	var dt: float = v[2]
	var raio: float = v[3]
	var massa: float = v[4]
	var k_par: float = v[5]
	var a_am: float = v[6]
	var alfa: float = v[7]
	var mu: float = v[8]
	var c_t: float = v[9]
	var g: float = v[10]
	var k_parede: float = v[11]
	var meia: float = v[12]
	var x := PackedFloat64Array(); x.resize(n)
	var y := PackedFloat64Array(); y.resize(n)
	var z := PackedFloat64Array(); z.resize(n)
	var vx := PackedFloat64Array(); vx.resize(n)
	var vy := PackedFloat64Array(); vy.resize(n)
	var vz := PackedFloat64Array(); vz.resize(n)
	for i in n:
		x[i] = v[13 + 6 * i]
		y[i] = v[13 + 6 * i + 1]
		z[i] = v[13 + 6 * i + 2]
		vx[i] = v[13 + 6 * i + 3]
		vy[i] = v[13 + 6 * i + 4]
		vz[i] = v[13 + 6 * i + 5]
	var fx := PackedFloat64Array(); fx.resize(n)
	var fy := PackedFloat64Array(); fy.resize(n)
	var fz := PackedFloat64Array(); fz.resize(n)
	var diam: float = 2.0 * raio
	var diam2: float = diam * diam
	var hc: float = 1.5 * alfa
	var peso: float = -(massa * g)
	var contatos: int = 0

	var inicio := Time.get_ticks_usec()
	for _p in passos:
		for i in n:
			fx[i] = 0.0
			fy[i] = peso
			fz[i] = 0.0
		for i in n:
			for j in range(i + 1, n):
				var dx: float = x[j] - x[i]
				var dy: float = y[j] - y[i]
				var dz: float = z[j] - z[i]
				var d2: float = dx * dx + dy * dy + dz * dz
				if d2 < diam2:
					contatos += 1
					var dist: float = sqrt(d2)
					var nx: float = dx / dist
					var ny: float = dy / dist
					var nz: float = dz / dist
					var delta: float = diam - dist
					var s: float = minf(a_am * delta, 0.65)
					var p: float = 1.0 + 1.6 * s + 4.5 * s * s
					var fel: float = k_par * sqrt(delta) * delta * p
					var rx: float = vx[j] - vx[i]
					var ry: float = vy[j] - vy[i]
					var rz: float = vz[j] - vz[i]
					var vn: float = rx * nx + ry * ny + rz * nz
					var fn_: float = fel * (1.0 - hc * vn)
					if fn_ < 0.0:
						fn_ = 0.0
					var tx: float = rx - nx * vn
					var ty: float = ry - ny * vn
					var tz: float = rz - nz * vn
					var vt: float = sqrt(tx * tx + ty * ty + tz * tz)
					var ftx: float = 0.0
					var fty: float = 0.0
					var ftz: float = 0.0
					if vt > 1e-12:
						var e: float = minf(mu * fn_, c_t * vt) / vt
						ftx = tx * e
						fty = ty * e
						ftz = tz * e
					var gx: float = ftx - nx * fn_
					var gy: float = fty - ny * fn_
					var gz: float = ftz - nz * fn_
					fx[i] += gx
					fy[i] += gy
					fz[i] += gz
					fx[j] -= gx
					fy[j] -= gy
					fz[j] -= gz
		for i in n:
			fy[i] += _parede(raio, k_parede, hc, y[i], vy[i])
			fx[i] += _parede(raio, k_parede, hc, x[i] + meia, vx[i])
			fx[i] -= _parede(raio, k_parede, hc, meia - x[i], -vx[i])
			fz[i] += _parede(raio, k_parede, hc, z[i] + meia, vz[i])
			fz[i] -= _parede(raio, k_parede, hc, meia - z[i], -vz[i])
		for i in n:
			vx[i] = vx[i] + fx[i] / massa * dt
			vy[i] = vy[i] + fy[i] / massa * dt
			vz[i] = vz[i] + fz[i] / massa * dt
			x[i] = x[i] + vx[i] * dt
			y[i] = y[i] + vy[i] * dt
			z[i] = z[i] + vz[i] * dt
	var tempo: float = (Time.get_ticks_usec() - inicio) / 1e6

	var soma: float = 0.0
	for i in n:
		soma += x[i]
		soma += y[i]
		soma += z[i]
		soma += vx[i]
		soma += vy[i]
		soma += vz[i]
	var pares: float = float(passos * n * (n - 1) / 2)
	print("linguagem=gdscript passos=%d bits=%s soma=%s contatos=%d tempo_s=%.6f ns_por_par=%.3f" % [
		passos, _bits(soma), str(soma), contatos, tempo, tempo * 1e9 / pares])
	quit()
