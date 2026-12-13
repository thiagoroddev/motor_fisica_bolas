//! Luz ambiente do estúdio a partir do `.hdr` equirretangular da cena de referência.
//!
//! Cópia de `src/sorteio/mod.rs` (`ler_hdr_equiretangular`, `direcao_face_cubemap`,
//! `carregar_cubemap_estudio_hdr`): o app lê o arquivo com `std::fs`, que não existe no navegador.
//! Aqui os bytes chegam da página.

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension},
};

/// Resolução por face do cubemap (a mesma do app).
const TAMANHO_FACE: u32 = 128;

fn f32_para_f16(v: f32) -> u16 {
    let bits = v.to_bits();
    let sinal = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32 - 127;
    let mant = bits & 0x007f_ffff;
    if exp == 128 {
        return sinal | 0x7c00 | if mant != 0 { 0x0200 } else { 0 };
    }
    if exp > 15 {
        return sinal | 0x7bff; // satura no máximo finito, como o app
    }
    if exp < -14 {
        if exp < -24 {
            return sinal;
        }
        let m = (mant | 0x0080_0000) >> (-14 - exp + 13);
        return sinal | (m as u16);
    }
    sinal | (((exp + 15) as u16) << 10) | ((mant >> 13) as u16)
}

/// Radiance `.hdr` (RGBE sem compressão) em pixels lineares.
pub fn ler_hdr(bytes: &[u8]) -> Option<(usize, usize, Vec<[f32; 3]>)> {
    let mut pos = 0;
    while pos + 1 < bytes.len() {
        if bytes[pos] == b'\n' && bytes[pos + 1] == b'\n' {
            pos += 2;
            break;
        }
        pos += 1;
    }
    let fim = bytes[pos..].iter().position(|&b| b == b'\n')? + pos;
    let tokens: Vec<&str> = std::str::from_utf8(&bytes[pos..fim]).ok()?.split_whitespace().collect();
    if tokens.len() < 4 || tokens[0] != "-Y" || tokens[2] != "+X" {
        return None;
    }
    let (altura, largura): (usize, usize) = (tokens[1].parse().ok()?, tokens[3].parse().ok()?);
    let dados = bytes.get(fim + 1..fim + 1 + largura * altura * 4)?;
    let pixels = dados
        .chunks_exact(4)
        .map(|c| {
            if c[3] == 0 {
                [0.0; 3]
            } else {
                let e = 2.0_f32.powi(c[3] as i32 - 136);
                [(c[0] as f32 + 0.5) * e, (c[1] as f32 + 0.5) * e, (c[2] as f32 + 0.5) * e]
            }
        })
        .collect();
    Some((largura, altura, pixels))
}

/// Média dos pixels, ponderada pelo ângulo sólido de cada linha: a luz ambiente constante do recuo
/// WebGL2, onde o Bevy não gera o mapa de ambiente (exige compute shader).
pub fn media(largura: usize, altura: usize, pixels: &[[f32; 3]]) -> [f32; 3] {
    let mut soma = [0.0_f64; 3];
    let mut peso_total = 0.0_f64;
    for y in 0..altura {
        let peso = (std::f64::consts::PI * (y as f64 + 0.5) / altura as f64).sin();
        for x in 0..largura {
            let p = pixels[y * largura + x];
            for k in 0..3 {
                soma[k] += p[k] as f64 * peso;
            }
            peso_total += peso;
        }
    }
    soma.map(|s| (s / peso_total) as f32)
}

fn direcao_face(face: u32, u: f32, v: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -v, -u),
        1 => Vec3::new(-1.0, -v, u),
        2 => Vec3::new(u, 1.0, v),
        3 => Vec3::new(u, -1.0, -v),
        4 => Vec3::new(u, -v, 1.0),
        _ => Vec3::new(-u, -v, -1.0),
    }
    .normalize()
}

/// Projeta o equirretangular num cubemap `Rgba16Float`, como o app faz para o
/// `GeneratedEnvironmentMapLight`.
pub fn cubemap(largura: usize, altura: usize, pixels: &[[f32; 3]]) -> Image {
    let (w, h, n) = (largura, altura, TAMANHO_FACE);
    let mut raw = Vec::with_capacity((n * n * 6 * 8) as usize);
    for face in 0..6 {
        for y in 0..n {
            let v = 2.0 * ((y as f32 + 0.5) / n as f32) - 1.0;
            for x in 0..n {
                let u = 2.0 * ((x as f32 + 0.5) / n as f32) - 1.0;
                let dir = direcao_face(face, u, v);
                let az = dir.x.atan2(dir.z);
                let el = dir.y.clamp(-1.0, 1.0).asin();
                let fx = (az / std::f32::consts::TAU + 0.5).rem_euclid(1.0) * w as f32 - 0.5;
                let fy = (0.5 - el / std::f32::consts::PI) * h as f32 - 0.5;
                let x0 = fx.floor().rem_euclid(w as f32) as usize;
                let x1 = (x0 + 1) % w;
                let y0 = fy.floor().clamp(0.0, (h - 1) as f32) as usize;
                let y1 = (y0 + 1).min(h - 1);
                let tx = fx - fx.floor();
                let ty = (fy - fy.floor()).clamp(0.0, 1.0);
                let (c00, c10, c01, c11) = (pixels[y0 * w + x0], pixels[y0 * w + x1], pixels[y1 * w + x0], pixels[y1 * w + x1]);
                let mut rgb = [0.0_f32; 3];
                for k in 0..3 {
                    let a = c00[k] + (c10[k] - c00[k]) * tx;
                    let b = c01[k] + (c11[k] - c01[k]) * tx;
                    rgb[k] = a + (b - a) * ty;
                }
                for c in [rgb[0], rgb[1], rgb[2], 1.0] {
                    raw.extend_from_slice(&f32_para_f16(c).to_le_bytes());
                }
            }
        }
    }
    let mut img = Image::new(
        Extent3d { width: n, height: n, depth_or_array_layers: 6 },
        TextureDimension::D2,
        raw,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::all(),
    );
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    img
}
