# Microteste de linguagem (E11 · F1, TASK-SPIKE-011)

O mesmo algoritmo, operação por operação, em cada linguagem. A ordem das somas e dos produtos é a
escrita aqui (da esquerda para a direita), sem FMA e só com `sqrt` (arredondamento correto em toda
linguagem). Com isso a soma de controle sai **bit a bit igual**; tolerância declarada: 0.

```
diam = 2*raio ; diam2 = diam*diam ; hc = 1.5*alfa
para cada passo:
  para i: fx[i] = 0 ; fy[i] = -(massa*g) ; fz[i] = 0
  para i em 0..n, j em i+1..n:
    dx = x[j]-x[i] ; dy = y[j]-y[i] ; dz = z[j]-z[i]
    d2 = dx*dx + dy*dy + dz*dz
    se d2 < diam2:
      contatos += 1
      dist = sqrt(d2) ; nx = dx/dist ; ny = dy/dist ; nz = dz/dist
      delta = diam - dist
      s = min(a_amassamento*delta, 0.65)
      p = 1 + 1.6*s + 4.5*s*s
      fel = k_par*sqrt(delta)*delta*p
      rx = vx[j]-vx[i] ; ry = vy[j]-vy[i] ; rz = vz[j]-vz[i]
      vn = rx*nx + ry*ny + rz*nz
      fn = fel*(1 - hc*vn) ; se fn < 0: fn = 0
      tx = rx - nx*vn ; ty = ry - ny*vn ; tz = rz - nz*vn
      vt = sqrt(tx*tx + ty*ty + tz*tz)
      ftx = fty = ftz = 0
      se vt > 1e-12: e = min(mu*fn, c_t*vt)/vt ; ftx = tx*e ; fty = ty*e ; ftz = tz*e
      gx = ftx - nx*fn ; gy = fty - ny*fn ; gz = ftz - nz*fn
      fx[i] += gx ; fy[i] += gy ; fz[i] += gz ; fx[j] -= gx ; fy[j] -= gy ; fz[j] -= gz
  para i, nas paredes nesta ordem, com parede(d, vn) = (pen = raio - d ;
      se pen > 0: f = k_parede*sqrt(pen)*pen*(1 - hc*vn), 0 se negativa ; senão 0):
    fy[i] += parede(y[i], vy[i])           (chão)
    fx[i] += parede(x[i] + meia, vx[i])    (x = -meia)
    fx[i] -= parede(meia - x[i], -vx[i])   (x = +meia)
    fz[i] += parede(z[i] + meia, vz[i])    (z = -meia)
    fz[i] -= parede(meia - z[i], -vz[i])   (z = +meia)
  para i: vx[i] = vx[i] + fx[i]/massa*dt ; (idem y, z) ; x[i] = x[i] + vx[i]*dt ; (idem y, z)
soma = 0 ; para i: soma += x[i] ; soma += y[i] ; soma += z[i] ; soma += vx[i] ; soma += vy[i] ; soma += vz[i]
```

**Saída** (uma linha, igual em toda linguagem):
`linguagem=<nome> passos=<p> bits=<hex do f64 da soma> soma=<soma> contatos=<c> tempo_s=<t> ns_por_par=<ns>`

`ns_por_par` = tempo do laço / (passos × n(n−1)/2). A leitura da entrada fica fora do tempo.

**Uso:** `<programa> entrada.json [passos]`. Com `passos` menor (GDScript), a soma muda e é
comparada com a do Rust rodado com o mesmo `passos`.

**Entrada binária (F2a):** o `gerar_entrada.mjs` grava também a `entrada.f64`: os mesmos números, na
mesma ordem, em f64 little-endian. Ela existe porque o `String.to_float` da Godot 4.8 não arredonda
certo e erra até ~90 ulps nos números longos, o que mudava a soma do GDScript. Linguagem cuja leitura
de texto não arredonda certo lê a `entrada.f64`.
