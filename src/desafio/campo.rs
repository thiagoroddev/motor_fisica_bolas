//! Arena do desafio da falta (TASK-RF-022): os corpos que a bola toca e o cenário.
//!
//! As medidas vêm de `regras`. Os corpos são fixos e entram no contato contínuo do solver; o
//! cenário desenha as mesmas formas, para a bola bater onde se vê.

use bevy::{
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::physics::{
    body_contact::{ContactBodies, ContactBody, RoundedBox, SURFACE_GOAL_POST, SURFACE_RUBBER},
    math::{DQuat, DVec3},
    solver::{BallKinematics, SurfaceMaterial},
};

use super::{
    efeitos::MateriaisDoAlvo,
    regras::{
        ALVO_ALTURA, ALVO_LARGURA, BARREIRA_ALTURA, BARREIRA_X, BARREIRA_Z_MAX, BARREIRA_Z_MIN,
        BONECOS_DA_BARREIRA, GOL_ALTURA, GOL_CENTRO_Z, GOL_LARGURA, GOL_PROFUNDIDADE, LINHA_DO_GOL_X,
        TRAVE_DE_PERTO_Z, TRAVE_DIAMETRO,
    },
};

/// Índices dos corpos em `Arena::corpos`.
pub const CORPO_GOL: usize = 0;
pub const CORPO_REDE: usize = 1;
pub const CORPO_BARREIRA: usize = 2;
pub const CORPO_TETO_DA_REDE: usize = 3;

/// Meia espessura dos painéis da rede (m).
const REDE_MEIA_ESPESSURA: f64 = 0.02;
/// Quanto o teto da rede passa do fundo e dos lados, para a rede cedida não abrir fresta (m).
const REDE_SOBRA_DO_TETO: f64 = 0.45;
/// Malha que a bola arrasta ao bater: massa, mola e amortecedor que a devolvem ao repouso. Sem
/// medição publicada; hipótese em que a rede cede cerca de 30 cm e solta a bola quase parada.
const REDE_MASSA_KG: f64 = 0.35;
const REDE_RIGIDEZ_N_M: f64 = 30.0;
const REDE_AMORTECIMENTO_N_S_M: f64 = 35.0;

/// Formas do corpo da rede: o fundo, os dois lados e as quatro bordas do bolso.
const FORMA_DO_FUNDO: usize = 0;
const FORMAS_DO_BOLSO: std::ops::Range<usize> = 3..7;
/// Bolso que a malha fecha em volta da bola: um quadro de quatro bordas à frente do fundo (m).
const BOLSO_MEIO_LADO: f64 = 0.15;
const BOLSO_AVANCO: f64 = 0.08;
const BOLSO_RAIO_DA_BORDA: f64 = 0.03;
/// Abaixo disto a rede parou de ceder e a bola parou nela: a malha afrouxa (m/s).
const BOLSO_VELOCIDADE_DE_SOLTURA_M_S: f64 = 0.5;
/// Distância do fundo a partir da qual a bola solta já escapou do bolso (m).
const BOLSO_FUGA_M: f64 = 0.5;
/// Onde as bordas ficam guardadas depois de o bolso se desfazer (m).
const BOLSO_GUARDADO_Y: f64 = -100.0;

pub const BONECO_MEIA_ESPESSURA: f64 = 0.17;
pub const BONECO_ARREDONDAMENTO: f64 = 0.05;

/// Rede do gol. Coeficientes sem medição publicada, como os de `body_contact`: hipótese em que a
/// rede devolve quase nada do impacto.
pub const SUPERFICIE_DA_REDE: SurfaceMaterial = SurfaceMaterial {
    name: "rede",
    cor_retention: 0.05,
    mu_static: 0.35,
    mu_kinetic: 0.25,
    tangential_retention: 0.10,
    rolling_resistance_mult: 1.00,
};

/// O bolso da rede ao longo de uma cobrança.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bolso {
    /// A bola ainda não chegou ao fundo: o quadro acompanha a posição dela.
    Acompanha,
    /// A bola bateu: o quadro anda com a rede e segura a bola.
    Segura,
    /// A rede parou: a malha afrouxou e a bola cai livre.
    Desfeito,
}

/// Os corpos que a bola toca e o estado da rede.
///
/// Traves, barreira e teto da rede são fixos. O fundo e os lados da rede são um corpo só, leve e
/// sem giro, que a bola arrasta e uma mola com amortecedor devolve ao repouso: num painel fixo a
/// bola devolve por conta própria uns 30% da velocidade, e a rede de verdade cede em vez de
/// amassar a bola. O bolso é a malha fechando em volta da bola: sem ele a bola rola pelo fundo
/// liso e sai do gol girando, porque atrito num ponto só não para rolamento.
#[derive(Debug, Clone)]
pub struct Arena {
    pub corpos: ContactBodies,
    bolso: Bolso,
}

impl Default for Arena {
    fn default() -> Self {
        Self {
            corpos: ContactBodies {
                bodies: vec![gol(), rede(), barreira(), teto_da_rede()],
                ..Default::default()
            },
            bolso: Bolso::Acompanha,
        }
    }
}

impl Arena {
    /// Encerra os contatos, apaga os toques e devolve a rede ao repouso, sem refazer os corpos.
    pub fn repor(&mut self) {
        for corpo in &mut self.corpos.bodies {
            corpo.touched = false;
            for forma in &mut corpo.shapes {
                forma.contact = None;
            }
        }
        let rede = &mut self.corpos.bodies[CORPO_REDE];
        (rede.x, rede.z, rede.vel) = (LINHA_DO_GOL_X, GOL_CENTRO_Z, DVec3::ZERO);
        self.corpos.last_impact = None;
        self.corpos.actuator_work_j = 0.0;
        self.bolso = Bolso::Acompanha;
    }

    /// Antes de cada subpasso: o bolso acompanha a bola, segura ou se desfaz. Mover as bordas é só
    /// geometria fora de contato; força na bola, só a do contato do solver.
    pub fn antes_do_subpasso(&mut self, bola: &BallKinematics) {
        let rede = &mut self.corpos.bodies[CORPO_REDE];
        match self.bolso {
            Bolso::Acompanha => {
                let no_fundo = rede.shapes[FORMA_DO_FUNDO].contact.is_some()
                    || rede.shapes[FORMAS_DO_BOLSO].iter().any(|forma| forma.contact.is_some());
                if no_fundo {
                    self.bolso = Bolso::Segura;
                } else {
                    let (y, z) = (bola.pos.y, bola.pos.z - rede.z);
                    let centros = [
                        (y, z - BOLSO_MEIO_LADO),
                        (y, z + BOLSO_MEIO_LADO),
                        (y - BOLSO_MEIO_LADO, z),
                        (y + BOLSO_MEIO_LADO, z),
                    ];
                    for (forma, (y, z)) in rede.shapes[FORMAS_DO_BOLSO].iter_mut().zip(centros) {
                        (forma.geometry.center.y, forma.geometry.center.z) = (y, z);
                    }
                }
            }
            Bolso::Segura => {
                let parou = rede.vel.length() < BOLSO_VELOCIDADE_DE_SOLTURA_M_S
                    && (bola.vel - rede.vel).length() < BOLSO_VELOCIDADE_DE_SOLTURA_M_S;
                // Entre um tranco e outro a bola e a rede se soltam por instantes: só conta como
                // fuga a bola que já se afastou do fundo.
                let escapou = !rede.in_contact() && rede.x + GOL_PROFUNDIDADE - bola.pos.x > BOLSO_FUGA_M;
                if parou || escapou {
                    for forma in &mut rede.shapes[FORMAS_DO_BOLSO] {
                        forma.geometry.center.y = BOLSO_GUARDADO_Y;
                    }
                    self.bolso = Bolso::Desfeito;
                }
            }
            Bolso::Desfeito => {}
        }
    }

    /// Depois de cada subpasso: mola e amortecedor que seguram a rede. A posição quem integra é o
    /// solver; aqui só a velocidade muda.
    pub fn depois_do_subpasso(&mut self, dt: f64) {
        let cedida = self.cedimento_da_rede();
        let rede = &mut self.corpos.bodies[CORPO_REDE];
        let amortecida = (-REDE_AMORTECIMENTO_N_S_M / REDE_MASSA_KG * dt).exp();
        rede.vel = (rede.vel - cedida * (REDE_RIGIDEZ_N_M / REDE_MASSA_KG * dt)) * amortecida;
    }

    /// Quanto a rede saiu do repouso (m): x para o fundo, z para os lados.
    pub fn cedimento_da_rede(&self) -> DVec3 {
        let rede = &self.corpos.bodies[CORPO_REDE];
        DVec3::new(rede.x - LINHA_DO_GOL_X, 0.0, rede.z - GOL_CENTRO_Z)
    }

    pub fn tocou(&self, corpo: usize) -> bool {
        self.corpos.bodies[corpo].touched
    }
}

/// Duas traves e o travessão, cápsulas com o eixo no plano da linha do gol.
fn gol() -> ContactBody {
    let r = TRAVE_DIAMETRO * 0.5;
    let altura = GOL_ALTURA + TRAVE_DIAMETRO;
    let trave = |z: f64| RoundedBox {
        name: "trave",
        center: DVec3::new(0.0, altura * 0.5, z),
        rotation: DQuat::IDENTITY,
        half_extents: DVec3::new(0.0, altura * 0.5 - r, 0.0),
        rounding: r,
        material: SURFACE_GOAL_POST,
    };
    let eixo_da_trave = GOL_LARGURA * 0.5 + r;
    let travessao = RoundedBox {
        name: "travessao",
        center: DVec3::new(0.0, GOL_ALTURA + r, 0.0),
        rotation: DQuat::IDENTITY,
        half_extents: DVec3::new(0.0, 0.0, eixo_da_trave),
        rounding: r,
        material: SURFACE_GOAL_POST,
    };
    ContactBody::fixed(
        LINHA_DO_GOL_X,
        GOL_CENTRO_Z,
        0.0,
        &[trave(eixo_da_trave), trave(-eixo_da_trave), travessao],
    )
}

/// Fundo, dois lados e as quatro bordas do bolso, na ordem de `FORMA_DO_FUNDO` e `FORMAS_DO_BOLSO`.
fn rede() -> ContactBody {
    let topo = GOL_ALTURA + TRAVE_DIAMETRO * 0.5;
    let lado = GOL_LARGURA * 0.5 + TRAVE_DIAMETRO * 0.5;
    let lateral = |z: f64| {
        painel_da_rede(
            "rede lateral",
            DVec3::new(GOL_PROFUNDIDADE * 0.5, topo * 0.5, z),
            DVec3::new(GOL_PROFUNDIDADE * 0.5, topo * 0.5, 0.0),
        )
    };
    let fundo = painel_da_rede(
        "fundo da rede",
        DVec3::new(GOL_PROFUNDIDADE, topo * 0.5, 0.0),
        DVec3::new(0.0, topo * 0.5, lado),
    );
    let borda = |half_extents: DVec3| RoundedBox {
        name: "bolso da rede",
        center: DVec3::new(GOL_PROFUNDIDADE - BOLSO_AVANCO, BOLSO_GUARDADO_Y, 0.0),
        rotation: DQuat::IDENTITY,
        half_extents,
        rounding: BOLSO_RAIO_DA_BORDA,
        material: SUPERFICIE_DA_REDE,
    };
    let (em_pe, deitada) = (DVec3::new(0.0, BOLSO_MEIO_LADO, 0.0), DVec3::new(0.0, 0.0, BOLSO_MEIO_LADO));
    ContactBody::dynamic(
        LINHA_DO_GOL_X,
        GOL_CENTRO_Z,
        0.0,
        REDE_MASSA_KG,
        f64::INFINITY,
        &[fundo, lateral(lado), lateral(-lado), borda(em_pe), borda(em_pe), borda(deitada), borda(deitada)],
    )
}

/// O teto da rede não cede: os corpos do solver só andam no plano do piso.
fn teto_da_rede() -> ContactBody {
    let fundo = GOL_PROFUNDIDADE + REDE_SOBRA_DO_TETO;
    let teto = painel_da_rede(
        "teto da rede",
        DVec3::new(fundo * 0.5, GOL_ALTURA + TRAVE_DIAMETRO * 0.5, 0.0),
        DVec3::new(fundo * 0.5, 0.0, GOL_LARGURA * 0.5 + TRAVE_DIAMETRO * 0.5 + REDE_SOBRA_DO_TETO),
    );
    ContactBody::fixed(LINHA_DO_GOL_X, GOL_CENTRO_Z, 0.0, &[teto])
}

fn painel_da_rede(name: &'static str, center: DVec3, half_extents: DVec3) -> RoundedBox {
    RoundedBox {
        name,
        center,
        rotation: DQuat::IDENTITY,
        half_extents,
        rounding: REDE_MEIA_ESPESSURA,
        material: SUPERFICIE_DA_REDE,
    }
}

/// Centro lateral de cada boneco da barreira (m).
pub fn centros_dos_bonecos() -> [f64; BONECOS_DA_BARREIRA] {
    let largura = largura_do_boneco();
    std::array::from_fn(|i| BARREIRA_Z_MIN + largura * (i as f64 + 0.5))
}

pub fn largura_do_boneco() -> f64 {
    (BARREIRA_Z_MAX - BARREIRA_Z_MIN) / BONECOS_DA_BARREIRA as f64
}

/// Bonecos de treino lado a lado, de borracha, a 9,15 m da bola.
fn barreira() -> ContactBody {
    let meia_largura = largura_do_boneco() * 0.5;
    let bonecos = centros_dos_bonecos().map(|z| RoundedBox {
        name: "barreira",
        center: DVec3::new(0.0, BARREIRA_ALTURA * 0.5, z),
        rotation: DQuat::IDENTITY,
        half_extents: DVec3::new(
            BONECO_MEIA_ESPESSURA - BONECO_ARREDONDAMENTO,
            BARREIRA_ALTURA * 0.5 - BONECO_ARREDONDAMENTO,
            meia_largura - BONECO_ARREDONDAMENTO,
        ),
        rounding: BONECO_ARREDONDAMENTO,
        material: SURFACE_RUBBER,
    });
    ContactBody::fixed(BARREIRA_X, 0.0, 0.0, &bonecos)
}

// ============================================================================
// Cenário
// ============================================================================

/// Céu de tarde clara: azul no alto, claro no horizonte. A neblina tem a cor do horizonte.
const CEU_NO_ALTO: [f32; 3] = [38.0, 104.0, 198.0];
const CEU_NO_HORIZONTE: [f32; 3] = [188.0, 214.0, 238.0];
pub const COR_DO_CEU: Color = Color::srgb(0.74, 0.84, 0.93);
const COR_DA_NEBLINA: Color = COR_DO_CEU;
/// Cerca viva em volta do campo e árvores atrás dela: fundo escuro e liso, para a bola, a rede e o
/// alvo se destacarem.
const CERCA_VIVA_ALTURA_M: f32 = 3.4;
const CERCA_VIVA_RECUO_M: f32 = 9.0;
const VAO_ENTRE_ARVORES_M: f32 = 4.5;

/// Gramado: faixas de corte de 5,5 m, alinhadas com a linha do gol e a da grande área.
const FAIXA_DE_CORTE_M: f32 = 5.5;
const GRAMADO_X: (f32, f32) =
    (LINHA_DO_GOL_X as f32 - 14.0 * FAIXA_DE_CORTE_M, LINHA_DO_GOL_X as f32 + 2.0 * FAIXA_DE_CORTE_M);
const GRAMADO_Z: (f32, f32) = (GOL_CENTRO_Z as f32 - 48.0, GOL_CENTRO_Z as f32 + 48.0);
const GRAMADO_PIXELS_POR_METRO: f32 = 8.0;
/// Laterais do campo, a 34 m do centro do gol (m).
const MEIA_LARGURA_DO_CAMPO: f32 = 34.0;
const LARGURA_DA_LINHA_M: f32 = 0.12;
/// Raio do arco da grande área e distância da marca do pênalti à linha do gol (m).
const RAIO_DA_MEIA_LUA_M: f32 = 9.15;
const MARCA_DO_PENALTI_M: f32 = 11.0;

/// Neblina de distância da câmera: funde as árvores do fundo com o horizonte.
pub fn neblina() -> DistanceFog {
    DistanceFog {
        color: COR_DA_NEBLINA,
        falloff: FogFalloff::Linear { start: 45.0, end: 260.0 },
        ..default()
    }
}

/// Número pseudoaleatório em [0, 1) para um par de inteiros.
fn acaso(x: u32, y: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65_536.0
}

/// Ruído suave: valores ao acaso numa grade de `celula` pixels, interpolados.
fn ruido_suave(x: u32, y: u32, celula: u32) -> f32 {
    let (cx, cy) = (x / celula, y / celula);
    let (fx, fy) = ((x % celula) as f32 / celula as f32, (y % celula) as f32 / celula as f32);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let topo = acaso(cx, cy) * (1.0 - sx) + acaso(cx + 1, cy) * sx;
    let base = acaso(cx, cy + 1) * (1.0 - sx) + acaso(cx + 1, cy + 1) * sx;
    topo * (1.0 - sy) + base * sy
}

fn imagem(largura: u32, altura: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Image {
    let dados =
        (0..altura).flat_map(|y| (0..largura).map(move |x| (x, y))).flat_map(|(x, y)| pixel(x, y)).collect();
    Image::new(
        Extent3d { width: largura, height: altura, depth_or_array_layers: 1 },
        TextureDimension::D2,
        dados,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// Gramado listrado: duas alturas de corte alternadas, manchas largas e um grão fino.
fn textura_do_gramado() -> Image {
    let largura = ((GRAMADO_X.1 - GRAMADO_X.0) * GRAMADO_PIXELS_POR_METRO) as u32;
    let altura = ((GRAMADO_Z.1 - GRAMADO_Z.0) * GRAMADO_PIXELS_POR_METRO) as u32;
    let faixa = (FAIXA_DE_CORTE_M * GRAMADO_PIXELS_POR_METRO) as u32;
    imagem(largura, altura, |x, y| {
        let cor = if (x / faixa).is_multiple_of(2) { [44.0, 118.0, 46.0] } else { [58.0, 138.0, 54.0] };
        let luz = 0.90 + 0.16 * ruido_suave(x, y, 56) + 0.05 * acaso(x, y);
        [cor[0] * luz, cor[1] * luz, cor[2] * luz, 255.0].map(|c| c.clamp(0.0, 255.0) as u8)
    })
}

/// Céu em degradê para a cúpula: a linha 0 é o zênite e a do meio é o horizonte.
fn textura_do_ceu() -> Image {
    const LINHAS: u32 = 64;
    imagem(1, LINHAS, |_, y| {
        let altura = (1.0 - 2.0 * y as f32 / (LINHAS - 1) as f32).clamp(0.0, 1.0).powf(0.55);
        let cor: [f32; 3] =
            std::array::from_fn(|c| CEU_NO_HORIZONTE[c] + (CEU_NO_ALTO[c] - CEU_NO_HORIZONTE[c]) * altura);
        [cor[0] as u8, cor[1] as u8, cor[2] as u8, 255]
    })
}

/// Estrela de cinco pontas, branca sobre transparente, para o HUD tingir.
pub fn imagem_da_estrela() -> Image {
    const LADO: u32 = 64;
    let pontas: [Vec2; 10] = std::array::from_fn(|i| {
        let angulo = std::f32::consts::TAU * i as f32 / 10.0;
        Vec2::new(angulo.sin(), -angulo.cos()) * if i % 2 == 0 { 0.96 } else { 0.40 }
    });
    let dentro = |p: Vec2| {
        (0..10)
            .filter(|&i| {
                let (a, b) = (pontas[i], pontas[(i + 1) % 10]);
                (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x)
            })
            .count()
            % 2
            == 1
    };
    imagem(LADO, LADO, |x, y| {
        // Quatro amostras por lado em cada pixel, para a borda sair suave.
        let cobertura = (0..16)
            .filter(|s| {
                let amostra = Vec2::new(x as f32 + (s % 4) as f32 / 4.0, y as f32 + (s / 4) as f32 / 4.0);
                dentro(amostra / LADO as f32 * 2.0 - Vec2::ONE)
            })
            .count();
        [255, 255, 255, (cobertura * 255 / 16) as u8]
    })
}

/// Segmentos das linhas do campo no chão, como pares de pontos (x, z).
fn linhas_do_campo() -> Vec<[Vec2; 2]> {
    let (linha, meio) = (LINHA_DO_GOL_X as f32, GOL_CENTRO_Z as f32);
    let mut linhas = vec![[
        Vec2::new(linha, meio - MEIA_LARGURA_DO_CAMPO),
        Vec2::new(linha, meio + MEIA_LARGURA_DO_CAMPO),
    ]];
    for lado in [-1.0, 1.0] {
        let lateral = meio + lado * MEIA_LARGURA_DO_CAMPO;
        linhas.push([Vec2::new(GRAMADO_X.0, lateral), Vec2::new(linha, lateral)]);
    }
    // Grande área (16,5 m) e pequena área (5,5 m), medidas a partir das traves.
    for avanco in [16.5, 5.5] {
        let (frente, meia) = (linha - avanco, GOL_LARGURA as f32 * 0.5 + avanco);
        linhas.push([Vec2::new(frente, meio - meia), Vec2::new(frente, meio + meia)]);
        for z in [meio - meia, meio + meia] {
            linhas.push([Vec2::new(frente, z), Vec2::new(linha, z)]);
        }
    }
    // Meia-lua: o arco de 9,15 m em volta da marca do pênalti, fora da grande área. A bola da
    // falta fica encostada nele.
    let marca = Vec2::new(linha - MARCA_DO_PENALTI_M, meio);
    let abertura = ((16.5 - MARCA_DO_PENALTI_M) / RAIO_DA_MEIA_LUA_M).acos();
    let no_arco = |angulo: f32| marca + Vec2::new(-angulo.cos(), angulo.sin()) * RAIO_DA_MEIA_LUA_M;
    const TRECHOS: usize = 28;
    linhas.extend((0..TRECHOS).map(|i| {
        let angulo = |k: usize| abertura * (2.0 * k as f32 / TRECHOS as f32 - 1.0);
        [no_arco(angulo(i)), no_arco(angulo(i + 1))]
    }));
    linhas
}

/// Monta o campo de treino: luz, gramado, linhas, gol, barreira, alvo, céu, cerca viva e árvores.
pub fn montar_cenario(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (linha, meio) = (LINHA_DO_GOL_X as f32, GOL_CENTRO_Z as f32);

    // Sol de fim de tarde por trás do batedor, com sombras nítidas até o gol.
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.86, 0.92, 1.0),
        brightness: 520.0,
        ..default()
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 13_500.0,
            shadow_maps_enabled: true,
            color: Color::srgb(1.0, 0.96, 0.88),
            ..default()
        },
        CascadeShadowConfigBuilder { maximum_distance: 70.0, first_cascade_far_bound: 12.0, ..default() }
            .build(),
        Transform::from_xyz(-14.0, 24.0, -16.0).looking_at(Vec3::new(10.0, 0.0, 0.0), Vec3::Y),
    ));

    // Gramado.
    let gramado = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(textura_do_gramado())),
        perceptual_roughness: 0.95,
        reflectance: 0.12,
        ..default()
    });
    commands.spawn((
        Mesh3d(
            meshes.add(Plane3d::default().mesh().size(GRAMADO_X.1 - GRAMADO_X.0, GRAMADO_Z.1 - GRAMADO_Z.0)),
        ),
        MeshMaterial3d(gramado),
        Transform::from_xyz((GRAMADO_X.0 + GRAMADO_X.1) * 0.5, 0.0, (GRAMADO_Z.0 + GRAMADO_Z.1) * 0.5),
    ));

    // Linhas, marca do pênalti, círculo da bola e risco de espuma da barreira.
    let cal = materials.add(StandardMaterial {
        base_color: Color::srgb(0.93, 0.95, 0.92),
        perceptual_roughness: 0.9,
        ..default()
    });
    let mut faixa = |commands: &mut Commands, de: Vec2, ate: Vec2, largura: f32| {
        let (centro, ao_longo) = ((de + ate) * 0.5, ate - de);
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(ao_longo.length() + largura, 0.004, largura))),
            MeshMaterial3d(cal.clone()),
            Transform::from_xyz(centro.x, 0.004, centro.y)
                .with_rotation(Quat::from_rotation_y(-ao_longo.y.atan2(ao_longo.x))),
        ));
    };
    for [de, ate] in linhas_do_campo() {
        faixa(&mut commands, de, ate, LARGURA_DA_LINHA_M);
    }
    let espuma = BARREIRA_X as f32 - BONECO_MEIA_ESPESSURA as f32 - 0.12;
    faixa(
        &mut commands,
        Vec2::new(espuma, BARREIRA_Z_MIN as f32 - 0.1),
        Vec2::new(espuma, BARREIRA_Z_MAX as f32 + 0.1),
        0.07,
    );
    let no_chao = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    commands.spawn((
        Mesh3d(meshes.add(Circle::new(0.11))),
        MeshMaterial3d(cal.clone()),
        Transform::from_xyz(linha - MARCA_DO_PENALTI_M, 0.005, meio).with_rotation(no_chao),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Annulus::new(0.30, 0.36))),
        MeshMaterial3d(cal.clone()),
        Transform::from_xyz(0.0, 0.005, 0.0).with_rotation(no_chao),
    ));

    // Gol: traves e travessão brancos, e a armação escura que segura a rede.
    let trave = TRAVE_DIAMETRO as f32 * 0.5;
    let altura = GOL_ALTURA as f32 + TRAVE_DIAMETRO as f32;
    let eixo = GOL_LARGURA as f32 * 0.5 + trave;
    let fundo = linha + GOL_PROFUNDIDADE as f32;
    let deitado = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    let ao_fundo = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let branco = materials.add(StandardMaterial {
        base_color: Color::srgb(0.97, 0.97, 0.96),
        perceptual_roughness: 0.35,
        ..default()
    });
    let ferro = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.22, 0.25),
        perceptual_roughness: 0.6,
        ..default()
    });
    let mut barra = |commands: &mut Commands,
                     material: &Handle<StandardMaterial>,
                     raio: f32,
                     comprimento: f32,
                     centro: Vec3,
                     giro: Quat| {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(raio, comprimento))),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(centro).with_rotation(giro),
        ));
    };
    for z in [meio - eixo, meio + eixo] {
        barra(&mut commands, &branco, trave, altura, Vec3::new(linha, altura * 0.5, z), Quat::IDENTITY);
        barra(
            &mut commands,
            &ferro,
            0.025,
            altura - trave,
            Vec3::new(fundo, (altura - trave) * 0.5, z),
            Quat::IDENTITY,
        );
        barra(
            &mut commands,
            &ferro,
            0.025,
            fundo - linha,
            Vec3::new((linha + fundo) * 0.5, altura - trave, z),
            ao_fundo,
        );
    }
    barra(
        &mut commands,
        &branco,
        trave,
        2.0 * eixo + 2.0 * trave,
        Vec3::new(linha, altura - trave, meio),
        deitado,
    );
    barra(&mut commands, &ferro, 0.025, 2.0 * eixo, Vec3::new(fundo, altura - trave, meio), deitado);

    // Barreira: bonecos de treino do tamanho exato dos corpos de contato, com cabeça pintada.
    let boneco = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.78, 0.10),
        perceptual_roughness: 0.55,
        ..default()
    });
    let pintura = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.12, 0.26),
        perceptual_roughness: 0.6,
        ..default()
    });
    let (espessura, largura) = (2.0 * BONECO_MEIA_ESPESSURA as f32, largura_do_boneco() as f32);
    for z in centros_dos_bonecos() {
        let (x, z, alto) = (BARREIRA_X as f32, z as f32, BARREIRA_ALTURA as f32);
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(espessura, alto, largura - 0.02))),
            MeshMaterial3d(boneco.clone()),
            Transform::from_xyz(x, alto * 0.5, z),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.13, espessura + 0.02))),
            MeshMaterial3d(pintura.clone()),
            Transform::from_xyz(x, alto - 0.22, z).with_rotation(ao_fundo),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(espessura + 0.02, 0.62, largura * 0.62))),
            MeshMaterial3d(pintura.clone()),
            Transform::from_xyz(x, alto - 0.78, z),
        ));
    }

    // Alvo: o ângulo da trave de perto, aceso. `efeitos::pulsar_alvo` anima o brilho.
    let aceso = |alfa: f32| StandardMaterial {
        base_color: Color::srgba(1.0, 0.75, 0.15, alfa),
        emissive: LinearRgba::rgb(1.0, 0.62, 0.10),
        alpha_mode: if alfa < 1.0 { AlphaMode::Blend } else { AlphaMode::Opaque },
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let alvo =
        MateriaisDoAlvo { preenchimento: materials.add(aceso(0.34)), moldura: materials.add(aceso(1.0)) };
    let (largo, alto) = (ALVO_LARGURA as f32, ALVO_ALTURA as f32);
    let centro = Vec3::new(
        linha - trave - 0.02,
        GOL_ALTURA as f32 - alto * 0.5,
        TRAVE_DE_PERTO_Z as f32 - largo * 0.5,
    );
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(largo, alto))),
        MeshMaterial3d(alvo.preenchimento.clone()),
        Transform::from_translation(centro)
            .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
    ));
    // Só os dois lados abertos do quadro: os outros dois são a trave e o travessão.
    for (tamanho, desvio) in [
        (Vec3::new(0.045, 0.045, largo), Vec3::new(0.0, -alto * 0.5, 0.0)),
        (Vec3::new(0.045, alto, 0.045), Vec3::new(0.0, 0.0, -largo * 0.5)),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(tamanho))),
            MeshMaterial3d(alvo.moldura.clone()),
            Transform::from_translation(centro + desvio),
        ));
    }
    commands.insert_resource(alvo);

    // Céu, chão além do gramado, cerca viva e árvores.
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(480.0).mesh().uv(24, 16))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(images.add(textura_do_ceu())),
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        })),
        // A esfera UV do Bevy tem os polos no eixo Z: deitada, o zênite da textura vai para cima.
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        NotShadowCaster,
    ));
    let fosco = |cor: Color| StandardMaterial {
        base_color: cor,
        perceptual_roughness: 1.0,
        reflectance: 0.05,
        ..default()
    };
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(900.0, 900.0))),
        MeshMaterial3d(materials.add(fosco(Color::srgb(0.13, 0.30, 0.13)))),
        Transform::from_xyz(0.0, -0.03, 0.0),
    ));

    // O retângulo da cerca viva: atrás do gol, atrás do batedor e nas duas laterais.
    let (x0, x1) = (GRAMADO_X.0 - 2.0, linha + CERCA_VIVA_RECUO_M);
    let (z0, z1) = (
        meio - MEIA_LARGURA_DO_CAMPO - CERCA_VIVA_RECUO_M,
        meio + MEIA_LARGURA_DO_CAMPO + CERCA_VIVA_RECUO_M,
    );
    let lados = [
        (Vec2::new(x1, z0), Vec2::new(x1, z1)),
        (Vec2::new(x0, z0), Vec2::new(x0, z1)),
        (Vec2::new(x0, z0), Vec2::new(x1, z0)),
        (Vec2::new(x0, z1), Vec2::new(x1, z1)),
    ];
    let cerca_viva = materials.add(fosco(Color::srgb(0.05, 0.17, 0.08)));
    let tronco = materials.add(fosco(Color::srgb(0.20, 0.14, 0.10)));
    let copas = [Color::srgb(0.08, 0.26, 0.11), Color::srgb(0.11, 0.32, 0.12), Color::srgb(0.07, 0.21, 0.12)]
        .map(|cor| materials.add(fosco(cor)));
    let copa = meshes.add(Sphere::new(1.0).mesh().uv(20, 12));
    let fuste = meshes.add(Cylinder::new(0.28, 1.0));
    let centro_do_campo = Vec2::new((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    for (lado, (de, ate)) in lados.into_iter().enumerate() {
        let (meio_do_lado, ao_longo) = ((de + ate) * 0.5, ate - de);
        let comprimento = ao_longo.length();
        let caixa = if ao_longo.x.abs() > ao_longo.y.abs() {
            Vec3::new(comprimento + 1.6, CERCA_VIVA_ALTURA_M, 1.6)
        } else {
            Vec3::new(1.6, CERCA_VIVA_ALTURA_M, comprimento + 1.6)
        };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(caixa))),
            MeshMaterial3d(cerca_viva.clone()),
            Transform::from_xyz(meio_do_lado.x, CERCA_VIVA_ALTURA_M * 0.5, meio_do_lado.y),
        ));
        // Árvores atrás da cerca, com posição, altura e copa variadas por um acaso fixo.
        let para_fora = (meio_do_lado - centro_do_campo).normalize();
        for i in 0..(comprimento / VAO_ENTRE_ARVORES_M) as u32 {
            let sorte = |k: u32| acaso(i * 7 + k, lado as u32 * 31 + k);
            let base = de
                + ao_longo * ((i as f32 + 0.2 + 0.6 * sorte(1)) * VAO_ENTRE_ARVORES_M / comprimento)
                + para_fora * (4.0 + 14.0 * sorte(2));
            let altura = 5.0 + 3.5 * sorte(3);
            commands.spawn((
                Mesh3d(fuste.clone()),
                MeshMaterial3d(tronco.clone()),
                Transform::from_xyz(base.x, altura * 0.5, base.y).with_scale(Vec3::new(1.0, altura, 1.0)),
            ));
            for folhagem in 0..3 {
                let raio = 1.9 + 1.3 * sorte(4 + folhagem);
                let desvio = Vec3::new(sorte(8 + folhagem) - 0.5, 0.0, sorte(12 + folhagem) - 0.5) * 2.6;
                commands.spawn((
                    Mesh3d(copa.clone()),
                    MeshMaterial3d(copas[((sorte(16 + folhagem) * 3.0) as usize).min(2)].clone()),
                    Transform::from_translation(
                        Vec3::new(base.x, altura - 0.6 * folhagem as f32, base.y) + desvio,
                    )
                    .with_scale(Vec3::new(raio, raio * 0.82, raio)),
                ));
            }
        }
    }
}
