//! E2 · F2 (TASK-SPIKE-005): bola por codigo.
//!
//! Gera, em `web/cena/bola/`:
//! - `glifos_sdf.png`: os digitos 0..=9 como campo de distancia (grade 4x3), a partir do
//!   `dist_digito` do app;
//! - `bola.json`: contrato de bola v1 (disco, faces, tinta, leiautes de 1 a 3 digitos, paleta, raio,
//!   material);
//! - `bola.wgsl`: shader de referencia, com as constantes deste contrato, validado pelo naga;
//! - `oraculo_folha.png`: as bolas 00 e 1..=100 desenhadas pelo metodo novo, para conferir os portes.
//!
//! E confere o metodo novo contra a `textura_bola` do app nas 60 bolas, em dois niveis:
//! 1. algoritmo generalizado com a distancia exata: tem de reproduzir o app;
//! 2. algoritmo com os glifos amostrados (o que o shader faz): diferenca medida e limitada.
//!
//! Uso: `cargo run --release` nesta pasta (com `--target-dir` no target/ da raiz, ADR-007).

use std::{fs, path::PathBuf};

use glam::Vec3;
use nucleo_bolas::globe::{Globe, carregar_config};
use serde_json::json;

/// As funcoes do app, recortadas de `src/sorteio/mod.rs` pelo build.rs, com os tipos do Bevy
/// trocados por equivalentes minimos.
#[allow(dead_code, clippy::all)]
mod app {
    use glam::Vec3;

    pub struct Extent3d {
        pub width: u32,
        pub height: u32,
        pub depth_or_array_layers: u32,
    }
    pub enum TextureDimension {
        D2,
    }
    pub enum TextureFormat {
        Rgba8UnormSrgb,
    }
    pub struct RenderAssetUsages;
    impl RenderAssetUsages {
        pub const RENDER_WORLD: Self = RenderAssetUsages;
    }
    pub struct Image {
        pub largura: u32,
        pub altura: u32,
        pub dados: Vec<u8>,
    }
    impl Image {
        pub fn new(e: Extent3d, _: TextureDimension, dados: Vec<u8>, _: TextureFormat, _: RenderAssetUsages) -> Self {
            Image { largura: e.width, altura: e.height, dados }
        }
    }

    include!(concat!(env!("OUT_DIR"), "/app_bola.rs"));

    pub fn textura(numero: usize, cor: [f32; 3]) -> Image {
        textura_bola(numero, cor)
    }
    pub fn digito(d: usize, u: f32, v: f32) -> f32 {
        dist_digito(d, u, v)
    }
    pub fn segmento(x: f32, y: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
        dist_seg(x, y, ax, ay, bx, by)
    }
}

// ---------------------------------------------------------------- contrato de bola v1

/// Textura equirretangular do app (so para a comparacao; o metodo novo nao usa textura por bola).
const LARGURA: u32 = 512;
const ALTURA: u32 = 256;

/// Disco: raio angular e suavizacao angular (valores de `textura_bola`).
const ALPHA_DISCO: f32 = 0.54;
const AA_ANG: f32 = 0.014;

/// Unidades da face: o disco tem raio `UNIDADES_DISCO` (a projecao do app multiplica por 44).
const UNIDADES_DISCO: f32 = 44.0;

/// Tinta: limiar e largura da suavizacao (`((2.9 - d) / 1.3 + 0.5)`).
const TINTA_LIMIAR: f32 = 2.9;
const TINTA_LARGURA: f32 = 1.3;

/// Traco sob os digitos: segmento e folga (`dist_seg(dx, dy, -22.5, 20, 22.5, 20) + 0.6`).
const TRACO: [f32; 4] = [-22.5, 20.0, 22.5, 20.0];
const TRACO_FOLGA: f32 = 0.6;

/// Faces do "dado": normal, eixo horizontal do digito e eixo vertical (para baixo).
const FACES: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
    ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]),
    ([-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
];

/// Cores do disco e da tinta (sRGB 0..1) e o limiar de "bola clara" (final 0).
const DISCO_ESCURO: [f32; 3] = [32.0 / 255.0, 32.0 / 255.0, 35.0 / 255.0];
const DISCO_CLARO: [f32; 3] = [244.0 / 255.0, 239.0 / 255.0, 224.0 / 255.0];
const TINTA_ESCURA: [f32; 3] = [20.0 / 255.0, 20.0 / 255.0, 22.0 / 255.0];
const LIMIAR_CLARA: [f32; 3] = [0.85, 0.85, 0.80];

/// Leiaute dos digitos por quantidade: espacamento entre centros, escala horizontal e vertical do
/// glifo e deslocamento vertical do centro (`vy = (dy + desloc) / escala_y`). O de 2 digitos e' o do
/// app; 1 digito usa o mesmo tamanho centrado; 3 digitos reduzem a 80% para caber no disco.
#[derive(Clone, Copy)]
struct Leiaute {
    espacamento: f32,
    escala_x: f32,
    escala_y: f32,
    deslocamento_y: f32,
}
const LEIAUTES: [Leiaute; 3] = [
    Leiaute { espacamento: 0.0, escala_x: 12.2, escala_y: 16.0, deslocamento_y: 5.5 },
    Leiaute { espacamento: 28.0, escala_x: 12.2, escala_y: 16.0, deslocamento_y: 5.5 },
    Leiaute { espacamento: 22.4, escala_x: 9.76, escala_y: 12.8, deslocamento_y: 5.5 },
];
/// Digitos minimos: 7 vira "07", como no app; 100 tem 3.
const DIGITOS_MINIMOS: usize = 2;

/// Glifos: grade 4x3 de celulas quadradas; cada celula cobre u, v em [-DOMINIO, DOMINIO] e guarda
/// min(dist_digito, DIST_MAX) / DIST_MAX em 8 bits (0 = sobre o traco do digito).
const GRADE: (u32, u32) = (4, 3);
const DOMINIO: f32 = 1.4;
const DIST_MAX: f32 = 0.4;

fn digitos(numero: usize) -> Vec<usize> {
    let texto = format!("{numero:0width$}", width = DIGITOS_MINIMOS);
    assert!(texto.len() <= 3, "o contrato cobre ate 3 digitos: {numero}");
    texto.bytes().map(|b| (b - b'0') as usize).collect()
}

/// Campo de distancia dos glifos (uma celula por digito).
struct Glifos {
    celula: u32,
    largura: u32,
    dados: Vec<u8>,
}

impl Glifos {
    fn gerar(celula: u32) -> Self {
        let (largura, altura) = (GRADE.0 * celula, GRADE.1 * celula);
        let mut dados = vec![255u8; (largura * altura) as usize];
        for d in 0..10u32 {
            let (cx, cy) = (d % GRADE.0, d / GRADE.0);
            for j in 0..celula {
                for i in 0..celula {
                    let u = -DOMINIO + (i as f32 + 0.5) / celula as f32 * 2.0 * DOMINIO;
                    let v = -DOMINIO + (j as f32 + 0.5) / celula as f32 * 2.0 * DOMINIO;
                    let dist = app::digito(d as usize, u, v).min(DIST_MAX) / DIST_MAX;
                    dados[((cy * celula + j) * largura + cx * celula + i) as usize] = (dist * 255.0).round() as u8;
                }
            }
        }
        Glifos { celula, largura, dados }
    }

    /// O que o shader faz: bilinear dentro da celula, sem vazar para a vizinha, em 8 bits.
    fn amostrar(&self, d: usize, u: f32, v: f32) -> f32 {
        if u.abs() > DOMINIO || v.abs() > DOMINIO {
            return DIST_MAX;
        }
        let c = self.celula as f32;
        let x = ((u + DOMINIO) / (2.0 * DOMINIO) * c).clamp(0.5, c - 0.5) - 0.5;
        let y = ((v + DOMINIO) / (2.0 * DOMINIO) * c).clamp(0.5, c - 0.5) - 0.5;
        let (x0, y0) = (x.floor() as u32, y.floor() as u32);
        let (x1, y1) = ((x0 + 1).min(self.celula - 1), (y0 + 1).min(self.celula - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let (ox, oy) = ((d as u32 % GRADE.0) * self.celula, (d as u32 / GRADE.0) * self.celula);
        let t = |i: u32, j: u32| self.dados[((oy + j) * self.largura + ox + i) as usize] as f32 / 255.0;
        let topo = t(x0, y0) * (1.0 - fx) + t(x1, y0) * fx;
        let base = t(x0, y1) * (1.0 - fx) + t(x1, y1) * fx;
        (topo * (1.0 - fy) + base * fy) * DIST_MAX
    }
}

/// Alfa do disco e distancia da tinta (em unidades do disco) num ponto `p` da superficie
/// (unitario, no espaco da bola), pelo contrato v1. Fora do disco a distancia e' infinita.
/// `dist` da a distancia do glifo: exata (`app::digito`) ou amostrada (`Glifos::amostrar`).
fn geometria(p: Vec3, numero: usize, dist: &dyn Fn(usize, f32, f32) -> f32) -> (f32, f32) {
    let (mut melhor, mut face) = (-2.0_f32, 0);
    for (i, (n, _, _)) in FACES.iter().enumerate() {
        let d = p.dot(Vec3::from(*n));
        if d > melhor {
            melhor = d;
            face = i;
        }
    }
    let alpha = melhor.clamp(-1.0, 1.0).acos();
    let alfa_disco = ((ALPHA_DISCO - alpha) / AA_ANG + 0.5).clamp(0.0, 1.0);
    if alfa_disco <= 0.01 {
        return (alfa_disco, f32::INFINITY);
    }
    let (_, t_u, t_v) = FACES[face];
    let raio_sin = ALPHA_DISCO.sin();
    let dx = (p.dot(Vec3::from(t_u)) / raio_sin) * UNIDADES_DISCO;
    let dy = (p.dot(Vec3::from(t_v)) / raio_sin) * UNIDADES_DISCO;
    let ds = digitos(numero);
    let l = LEIAUTES[ds.len() - 1];
    let vy = (dy + l.deslocamento_y) / l.escala_y;
    let meio = (ds.len() as f32 - 1.0) / 2.0;
    let mut dist_tinta = app::segmento(dx, dy, TRACO[0], TRACO[1], TRACO[2], TRACO[3]) + TRACO_FOLGA;
    for (k, &d) in ds.iter().enumerate() {
        let centro = (k as f32 - meio) * l.espacamento;
        dist_tinta = dist_tinta.min(dist(d, (dx - centro) / l.escala_x, vy) * l.escala_x);
    }
    (alfa_disco, dist_tinta)
}

/// Cor (sRGB 0..1) de um ponto da superficie, pelo contrato v1.
fn cor_no_ponto(p: Vec3, numero: usize, cor: [f32; 3], dist: &dyn Fn(usize, f32, f32) -> f32) -> [f32; 3] {
    let cor = cor.map(|c| c.clamp(0.0, 1.0));
    let clara = cor[0] > LIMIAR_CLARA[0] && cor[1] > LIMIAR_CLARA[1] && cor[2] > LIMIAR_CLARA[2];
    let (cor_disco, cor_tinta) = if clara { (DISCO_ESCURO, DISCO_CLARO) } else { (DISCO_CLARO, TINTA_ESCURA) };
    let (alfa_disco, dist_tinta) = geometria(p, numero, dist);
    let mut rgb = [0.0; 3];
    for c in 0..3 {
        rgb[c] = cor[c] + (cor_disco[c] - cor[c]) * alfa_disco;
    }
    if dist_tinta.is_finite() {
        let alfa_tinta = ((TINTA_LIMIAR - dist_tinta) / TINTA_LARGURA + 0.5).clamp(0.0, 1.0) * alfa_disco;
        for c in 0..3 {
            rgb[c] += (cor_tinta[c] - rgb[c]) * alfa_tinta;
        }
    }
    rgb
}

/// Ponto da esfera no texel `(x, y)` da textura do app (`Sphere::uv` do Bevy, polos em +-Z).
fn ponto_do_texel(x: u32, y: u32) -> Vec3 {
    let v = (y as f32 + 0.5) / ALTURA as f32;
    let stack = std::f32::consts::FRAC_PI_2 - v * std::f32::consts::PI;
    let u = (x as f32 + 0.5) / LARGURA as f32;
    let setor = u * std::f32::consts::TAU;
    Vec3::new(stack.cos() * setor.cos(), stack.cos() * setor.sin(), stack.sin())
}

struct Comparacao {
    soma: f64,
    n: u64,
    maximo: u8,
    acima_de_8: u64,
    acima_de_8_fora_da_borda: u64,
    histograma: [u64; 256],
}

impl Comparacao {
    fn nova() -> Self {
        Comparacao { soma: 0.0, n: 0, maximo: 0, acima_de_8: 0, acima_de_8_fora_da_borda: 0, histograma: [0; 256] }
    }
    fn p99(&self) -> u8 {
        let alvo = (self.n as f64 * 0.99).ceil() as u64;
        let mut acc = 0;
        for (i, &h) in self.histograma.iter().enumerate() {
            acc += h;
            if acc >= alvo {
                return i as u8;
            }
        }
        255
    }
    fn json(&self) -> serde_json::Value {
        json!({
            "diferenca_media_por_canal_de_255": self.soma / self.n as f64,
            "p99": self.p99(),
            "maxima": self.maximo,
            "canais_acima_de_8": self.acima_de_8,
            "canais_acima_de_8_fora_da_borda": self.acima_de_8_fora_da_borda,
            "canais": self.n,
        })
    }
}

/// Compara o metodo novo com a textura do app nas bolas 1..=quantidade.
fn comparar(config: &nucleo_bolas::globe::GlobeConfig, quantidade: usize, dist: &dyn Fn(usize, f32, f32) -> f32) -> Comparacao {
    let mut c = Comparacao::nova();
    let exata = |d: usize, u: f32, v: f32| app::digito(d, u, v);
    for numero in 1..=quantidade {
        let cor = config.cor_da_bola(numero);
        let img = app::textura(numero, cor);
        assert_eq!((img.largura, img.altura), (LARGURA, ALTURA));
        for y in 0..ALTURA {
            for x in 0..LARGURA {
                let p = ponto_do_texel(x, y);
                let novo = cor_no_ponto(p, numero, cor, dist);
                // Borda: faixa de suavizacao da tinta (com 1 unidade de folga de cada lado) ou do disco.
                let (alfa_disco, dist_exata) = geometria(p, numero, &exata);
                let borda = (alfa_disco > 0.0 && alfa_disco < 1.0)
                    || (dist_exata - TINTA_LIMIAR).abs() < TINTA_LARGURA / 2.0 + 1.0;
                for k in 0..3 {
                    let a = img.dados[((y * LARGURA + x) * 4 + k as u32) as usize];
                    let b = (novo[k] * 255.0) as u8;
                    let d = a.abs_diff(b);
                    c.soma += d as f64;
                    c.n += 1;
                    c.maximo = c.maximo.max(d);
                    c.histograma[d as usize] += 1;
                    if d > 8 {
                        c.acima_de_8 += 1;
                        if !borda {
                            c.acima_de_8_fora_da_borda += 1;
                        }
                    }
                }
            }
        }
    }
    c
}

fn escrever_png(caminho: &PathBuf, largura: u32, altura: u32, cor: png::ColorType, dados: &[u8]) {
    let arquivo = fs::File::create(caminho).unwrap_or_else(|e| panic!("criando {}: {e}", caminho.display()));
    let mut enc = png::Encoder::new(std::io::BufWriter::new(arquivo), largura, altura);
    enc.set_color(cor);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::High);
    enc.write_header().unwrap().write_image_data(dados).unwrap();
}

/// Folha do oraculo: as bolas 00 e 1..=100 vistas pela face +Z (o "dado" de frente), com sombreamento
/// lambertiano simples, so para conferencia visual dos portes.
fn folha_do_oraculo(config: &nucleo_bolas::globe::GlobeConfig, glifos: &Glifos) -> (u32, u32, Vec<u8>) {
    const LADO: u32 = 112;
    const COLUNAS: u32 = 11;
    let numeros: Vec<usize> = std::iter::once(0).chain(1..=100).collect();
    let linhas = (numeros.len() as u32).div_ceil(COLUNAS);
    let (largura, altura) = (COLUNAS * LADO, linhas * LADO);
    let mut dados = vec![40u8; (largura * altura * 3) as usize];
    let luz = Vec3::new(-0.35, 0.45, 0.82).normalize();
    let amostrada = |d: usize, u: f32, v: f32| glifos.amostrar(d, u, v);
    for (idx, &numero) in numeros.iter().enumerate() {
        let (ox, oy) = ((idx as u32 % COLUNAS) * LADO, (idx as u32 / COLUNAS) * LADO);
        let cor = config.cor_da_bola(numero);
        for j in 0..LADO {
            for i in 0..LADO {
                // tela: x para a direita = +X; y para baixo = -Y; o observador olha de +Z
                let sx = (i as f32 + 0.5) / LADO as f32 * 2.0 - 1.0;
                let sy = (j as f32 + 0.5) / LADO as f32 * 2.0 - 1.0;
                let r2 = (sx * sx + sy * sy) / 0.92f32.powi(2);
                if r2 > 1.0 {
                    continue;
                }
                let p = Vec3::new(sx / 0.92, -sy / 0.92, (1.0 - r2).sqrt());
                let rgb = cor_no_ponto(p, numero, cor, &amostrada);
                let luzf = 0.35 + 0.65 * p.dot(luz).max(0.0);
                let k = (((oy + j) * largura + ox + i) * 3) as usize;
                for c in 0..3 {
                    dados[k + c] = ((rgb[c] * luzf).clamp(0.0, 1.0) * 255.0) as u8;
                }
            }
        }
    }
    (largura, altura, dados)
}

fn gerar_wgsl(celula: u32) -> String {
    let f = |x: f32| {
        let s = format!("{x:?}");
        if s.contains('.') || s.contains('e') { s } else { format!("{s}.0") }
    };
    let v3 = |a: [f32; 3]| format!("vec3<f32>({}, {}, {})", f(a[0]), f(a[1]), f(a[2]));
    let mut s = String::new();
    s.push_str("// Contrato de bola v1 (E2 · F2, TASK-SPIKE-005). GERADO por cena/bola: nao edite a mao.\n");
    s.push_str("// Constantes iguais as do bola.json; o corpo vem de cena/bola/src/bola_corpo.wgsl.\n\n");
    for (nome, valor) in [
        ("ALPHA_DISCO", ALPHA_DISCO),
        ("AA_ANG", AA_ANG),
        ("UNIDADES_DISCO", UNIDADES_DISCO),
        ("TINTA_LIMIAR", TINTA_LIMIAR),
        ("TINTA_LARGURA", TINTA_LARGURA),
        ("TRACO_FOLGA", TRACO_FOLGA),
        ("DOMINIO", DOMINIO),
        ("DIST_MAX", DIST_MAX),
    ] {
        s.push_str(&format!("const {nome}: f32 = {};\n", f(valor)));
    }
    s.push_str(&format!("const TRACO: vec4<f32> = vec4<f32>({}, {}, {}, {});\n", f(TRACO[0]), f(TRACO[1]), f(TRACO[2]), f(TRACO[3])));
    s.push_str(&format!("const CELULA_PX: f32 = {};\n", f(celula as f32)));
    s.push_str(&format!("const GRADE: vec2<f32> = vec2<f32>({}, {});\n", f(GRADE.0 as f32), f(GRADE.1 as f32)));
    s.push_str(&format!("const DISCO_ESCURO: vec3<f32> = {};\n", v3(DISCO_ESCURO)));
    s.push_str(&format!("const DISCO_CLARO: vec3<f32> = {};\n", v3(DISCO_CLARO)));
    s.push_str(&format!("const TINTA_ESCURA: vec3<f32> = {};\n", v3(TINTA_ESCURA)));
    s.push_str(&format!("const LIMIAR_CLARA: vec3<f32> = {};\n", v3(LIMIAR_CLARA)));
    s.push_str("// Leiautes por quantidade de digitos: (espacamento, escala_x, escala_y, deslocamento_y).\n");
    for (i, l) in LEIAUTES.iter().enumerate() {
        s.push_str(&format!(
            "const LEIAUTE_{}: vec4<f32> = vec4<f32>({}, {}, {}, {});\n",
            i + 1,
            f(l.espacamento),
            f(l.escala_x),
            f(l.escala_y),
            f(l.deslocamento_y)
        ));
    }
    s.push_str("// Faces do dado: normal, eixo horizontal e eixo vertical (para baixo) do digito.\n");
    s.push_str("const FACES_N = array<vec3<f32>, 6>(");
    s.push_str(&FACES.iter().map(|x| v3(x.0)).collect::<Vec<_>>().join(", "));
    s.push_str(");\nconst FACES_U = array<vec3<f32>, 6>(");
    s.push_str(&FACES.iter().map(|x| v3(x.1)).collect::<Vec<_>>().join(", "));
    s.push_str(");\nconst FACES_V = array<vec3<f32>, 6>(");
    s.push_str(&FACES.iter().map(|x| v3(x.2)).collect::<Vec<_>>().join(", "));
    s.push_str(");\n\n");
    s.push_str(include_str!("bola_corpo.wgsl"));
    s
}

fn validar_wgsl(fonte: &str) -> Result<(), String> {
    let modulo = naga::front::wgsl::parse_str(fonte).map_err(|e| e.emit_to_string(fonte))?;
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
        .validate(&modulo)
        .map_err(|e| e.emit_to_string(fonte))?;
    Ok(())
}

fn main() {
    let aqui = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let saida = aqui.join("../../web/cena/bola");
    let medidas = aqui.join("../../../saida/cena");
    fs::create_dir_all(&saida).unwrap();
    fs::create_dir_all(&medidas).unwrap();

    let config = carregar_config();
    let globo = Globe::novo_sorteio(config.clone(), true);
    let raio = globo.scene.balls.first().map(|b| b.profile.radius).expect("bola na cena");
    let quantidade = globo.scene.balls.len();

    // Nivel 1: o algoritmo generalizado, com a distancia exata, reproduz o app.
    let exata = |d: usize, u: f32, v: f32| app::digito(d, u, v);
    let nivel1 = comparar(&config, quantidade, &exata);
    println!("nivel 1 (distancia exata) : {}", nivel1.json());
    assert!(nivel1.maximo <= 1, "o algoritmo generalizado nao reproduz a textura_bola do app");

    // Nivel 2: com os glifos amostrados, em duas resolucoes de celula.
    let mut resultados = serde_json::Map::new();
    let mut escolhida = None;
    for celula in [64u32, 128] {
        let glifos = Glifos::gerar(celula);
        let amostrada = |d: usize, u: f32, v: f32| glifos.amostrar(d, u, v);
        let c = comparar(&config, quantidade, &amostrada);
        println!("nivel 2 (glifos {celula} px)  : {}", c.json());
        let passa = c.soma / (c.n as f64) < 2.0 && c.acima_de_8_fora_da_borda == 0;
        resultados.insert(format!("celula_{celula}"), json!({ "passa": passa, "comparacao": c.json() }));
        if passa && escolhida.is_none() {
            escolhida = Some(glifos);
        }
    }
    let glifos = escolhida.unwrap_or_else(|| Glifos::gerar(128));
    let (lg, ag) = (GRADE.0 * glifos.celula, GRADE.1 * glifos.celula);
    escrever_png(&saida.join("glifos_sdf.png"), lg, ag, png::ColorType::Grayscale, &glifos.dados);

    let wgsl = gerar_wgsl(glifos.celula);
    let naga = validar_wgsl(&wgsl);
    if let Err(e) = &naga {
        eprintln!("{e}");
    }
    fs::write(saida.join("bola.wgsl"), &wgsl).unwrap();
    println!("bola.wgsl no naga: {}", if naga.is_ok() { "valido" } else { "INVALIDO" });

    let (lf, af, folha) = folha_do_oraculo(&config, &glifos);
    escrever_png(&saida.join("oraculo_folha.png"), lf, af, png::ColorType::Rgb, &folha);

    let paleta: serde_json::Map<String, serde_json::Value> =
        (0..10).map(|f| (f.to_string(), json!(config.cor_da_bola(f)))).collect();
    let contrato = json!({
        "versao": 1,
        "origem": "E2 · F2 (TASK-SPIKE-005), gerado por cena/bola a partir de src/sorteio/mod.rs (dist_digito, textura_bola) e do nucleo (raio, paleta)",
        "espaco": "Tudo no espaco local da bola: p = normalize(posicao_local). O mesmo referencial que o quaternion da fisica gira (quadro v1). Eixos do glTF (destro, Y para cima).",
        "cores": "sRGB 0..1. As misturas sao feitas em sRGB, como na textura do app; converta para linear so no fim.",
        "raio_m": raio,
        "digitos": {
            "minimos": DIGITOS_MINIMOS,
            "maximos": 3,
            "regra": "numero escrito em decimal com zeros a esquerda ate 'minimos' digitos: 7 -> 07, 100 -> 100",
            "leiautes": LEIAUTES.iter().enumerate().map(|(i, l)| json!({
                "quantidade": i + 1,
                "espacamento": l.espacamento,
                "escala_x": l.escala_x,
                "escala_y": l.escala_y,
                "deslocamento_y": l.deslocamento_y,
                "centro_do_digito_k": "(k - (quantidade - 1) / 2) * espacamento"
            })).collect::<Vec<_>>()
        },
        "disco": {
            "alpha_rad": ALPHA_DISCO,
            "aa_rad": AA_ANG,
            "unidades": UNIDADES_DISCO,
            "faces": FACES.iter().map(|f| json!({ "normal": f.0, "u": f.1, "v_para_baixo": f.2 })).collect::<Vec<_>>(),
            "regra": "face = argmax(p . normal); alpha = acos(p . normal); alfa_disco = clamp((alpha_rad - alpha) / aa_rad + 0.5, 0, 1); (dx, dy) = (p . u, p . v_para_baixo) / sin(alpha_rad) * unidades"
        },
        "tinta": {
            "limiar": TINTA_LIMIAR,
            "largura": TINTA_LARGURA,
            "traco": { "de": [TRACO[0], TRACO[1]], "ate": [TRACO[2], TRACO[3]], "folga": TRACO_FOLGA },
            "regra": "dist = min(dist_segmento(traco) + folga, min_k glifo(d_k, (dx - centro_k) / escala_x, (dy + deslocamento_y) / escala_y) * escala_x); alfa_tinta = clamp((limiar - dist) / largura + 0.5, 0, 1) * alfa_disco"
        },
        "cores_da_bola": {
            "bola_clara_se_todos_acima": LIMIAR_CLARA,
            "bola_clara": { "disco": DISCO_ESCURO, "tinta": DISCO_CLARO },
            "bola_colorida": { "disco": DISCO_CLARO, "tinta": TINTA_ESCURA },
            "paleta_por_final": paleta,
            "fonte_da_paleta": "assets/sorteio/globo_stresa.json -> bolas.cores_por_final (modo inspirado na Mega-Sena; outros modos trazem a sua)"
        },
        "glifos": {
            "arquivo": "glifos_sdf.png",
            "formato": "PNG cinza 8 bits, linear (nao e' cor: carregue sem conversao sRGB)",
            "grade": [GRADE.0, GRADE.1],
            "celula_px": glifos.celula,
            "digito_na_celula": "d -> coluna d % 4, linha d / 4 (linha 0 no topo)",
            "dominio": DOMINIO,
            "dist_max": DIST_MAX,
            "decodificacao": "dist = valor * dist_max; u, v fora de [-dominio, dominio] valem dist_max",
            "amostragem": "bilinear, sem mipmap, coordenada limitada ao centro dos texels da borda da celula (nao vaza para a vizinha)",
            "v": "v = -1 no topo do digito, como no dist_digito do app"
        },
        "material": {
            "bevy": { "perceptual_roughness": 0.74, "reflectance": 0.22 },
            "gltf_equivalente": { "metallicFactor": 0.0, "roughnessFactor": 0.74, "KHR_materials_ior": 1.193, "nota": "reflectance 0,22 -> F0 = 0,16 * 0,22^2 = 0,0077 -> ior ~1,193" },
            "fonte": "src/sorteio/mod.rs, materiais_bolas"
        },
        "shader_de_referencia": "bola.wgsl (gerado, validado pelo naga)",
        "oraculo": "oraculo_folha.png: bolas 00 e 1..=100 pela face +Z; e a comparacao com a textura do app em saida/cena/bola_comparacao.json"
    });
    fs::write(saida.join("bola.json"), serde_json::to_string_pretty(&contrato).unwrap() + "\n").unwrap();
    fs::write(
        medidas.join("bola_comparacao.json"),
        serde_json::to_string_pretty(&json!({
            "bolas": quantidade,
            "nivel_1_distancia_exata": nivel1.json(),
            "nivel_2_glifos": resultados,
            "celula_escolhida_px": glifos.celula,
            "glifos_bytes": fs::metadata(saida.join("glifos_sdf.png")).unwrap().len(),
            "wgsl_valido_no_naga": naga.is_ok(),
        }))
        .unwrap()
            + "\n",
    )
    .unwrap();
    println!("celula escolhida: {} px; saida em web/cena/bola/", glifos.celula);
    if naga.is_err() {
        std::process::exit(1);
    }
}
