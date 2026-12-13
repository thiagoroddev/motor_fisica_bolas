//! Microteste de linguagem do E11 (TASK-SPIKE-011), referência em Rust. Algoritmo: ../ALGORITMO.md.

use std::time::Instant;

fn numeros(texto: &str) -> Vec<f64> {
    texto
        .split(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E')))
        .filter(|t| t.starts_with(|c: char| c.is_ascii_digit() || c == '-'))
        .filter_map(|t| t.parse().ok())
        .collect()
}

fn parede(raio: f64, k_parede: f64, hc: f64, d: f64, vn: f64) -> f64 {
    let pen = raio - d;
    if pen > 0.0 {
        let f = k_parede * pen.sqrt() * pen * (1.0 - hc * vn);
        if f < 0.0 { 0.0 } else { f }
    } else {
        0.0
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let v = numeros(&std::fs::read_to_string(&args[1]).expect("entrada.json"));
    let n = v[0] as usize;
    let passos = args.get(2).map_or(v[1] as usize, |p| p.parse().expect("passos"));
    let (dt, raio, massa, k_par, a_am, alfa, mu, c_t, g, k_parede, meia) =
        (v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12]);
    let b = &v[13..];
    let (mut x, mut y, mut z) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let (mut vx, mut vy, mut vz) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    for i in 0..n {
        (x[i], y[i], z[i]) = (b[6 * i], b[6 * i + 1], b[6 * i + 2]);
        (vx[i], vy[i], vz[i]) = (b[6 * i + 3], b[6 * i + 4], b[6 * i + 5]);
    }
    let (mut fx, mut fy, mut fz) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let diam = 2.0 * raio;
    let diam2 = diam * diam;
    let hc = 1.5 * alfa;
    let peso = -(massa * g);
    let mut contatos: u64 = 0;

    let inicio = Instant::now();
    for _ in 0..passos {
        for i in 0..n {
            fx[i] = 0.0;
            fy[i] = peso;
            fz[i] = 0.0;
        }
        for i in 0..n {
            for j in i + 1..n {
                let dx = x[j] - x[i];
                let dy = y[j] - y[i];
                let dz = z[j] - z[i];
                let d2 = dx * dx + dy * dy + dz * dz;
                if d2 < diam2 {
                    contatos += 1;
                    let dist = d2.sqrt();
                    let (nx, ny, nz) = (dx / dist, dy / dist, dz / dist);
                    let delta = diam - dist;
                    let s = (a_am * delta).min(0.65);
                    let p = 1.0 + 1.6 * s + 4.5 * s * s;
                    let fel = k_par * delta.sqrt() * delta * p;
                    let rx = vx[j] - vx[i];
                    let ry = vy[j] - vy[i];
                    let rz = vz[j] - vz[i];
                    let vn = rx * nx + ry * ny + rz * nz;
                    let mut fn_ = fel * (1.0 - hc * vn);
                    if fn_ < 0.0 {
                        fn_ = 0.0;
                    }
                    let tx = rx - nx * vn;
                    let ty = ry - ny * vn;
                    let tz = rz - nz * vn;
                    let vt = (tx * tx + ty * ty + tz * tz).sqrt();
                    let (mut ftx, mut fty, mut ftz) = (0.0, 0.0, 0.0);
                    if vt > 1e-12 {
                        let e = (mu * fn_).min(c_t * vt) / vt;
                        ftx = tx * e;
                        fty = ty * e;
                        ftz = tz * e;
                    }
                    let gx = ftx - nx * fn_;
                    let gy = fty - ny * fn_;
                    let gz = ftz - nz * fn_;
                    fx[i] += gx;
                    fy[i] += gy;
                    fz[i] += gz;
                    fx[j] -= gx;
                    fy[j] -= gy;
                    fz[j] -= gz;
                }
            }
        }
        for i in 0..n {
            fy[i] += parede(raio, k_parede, hc, y[i], vy[i]);
            fx[i] += parede(raio, k_parede, hc, x[i] + meia, vx[i]);
            fx[i] -= parede(raio, k_parede, hc, meia - x[i], -vx[i]);
            fz[i] += parede(raio, k_parede, hc, z[i] + meia, vz[i]);
            fz[i] -= parede(raio, k_parede, hc, meia - z[i], -vz[i]);
        }
        for i in 0..n {
            vx[i] = vx[i] + fx[i] / massa * dt;
            vy[i] = vy[i] + fy[i] / massa * dt;
            vz[i] = vz[i] + fz[i] / massa * dt;
            x[i] = x[i] + vx[i] * dt;
            y[i] = y[i] + vy[i] * dt;
            z[i] = z[i] + vz[i] * dt;
        }
    }
    let tempo = inicio.elapsed().as_secs_f64();

    let mut soma = 0.0;
    for i in 0..n {
        soma += x[i];
        soma += y[i];
        soma += z[i];
        soma += vx[i];
        soma += vy[i];
        soma += vz[i];
    }
    let pares = (passos * n * (n - 1) / 2) as f64;
    println!(
        "linguagem=rust passos={passos} bits={:016x} soma={soma:e} contatos={contatos} tempo_s={tempo:.6} ns_por_par={:.3}",
        soma.to_bits(),
        tempo * 1e9 / pares
    );
}
