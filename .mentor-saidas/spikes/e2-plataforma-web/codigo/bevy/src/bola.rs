//! Bolas por código (contrato de bola v1 da F2): um material estendido do `StandardMaterial` cujo
//! fragment chama `cor_da_bola_srgb` do `bola.wgsl` de referência.
//!
//! A posição local do fragmento chega pela cor de vértice: a malha da esfera leva a própria
//! posição normalizada no atributo de cor, e a interpolação a entrega ao fragment no referencial
//! que o quaternion da física gira. Sem textura por bola: só os glifos SDF (12 KB) e um uniforme
//! `(cor sRGB, número)` por material.

use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    mesh::VertexAttributeValues,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{render_resource::AsBindGroup, view::Tonemapping},
    shader::ShaderRef,
};
use serde_json::Value;

/// Gerado por `construir.mjs`: os imports do Bevy, o `bola.wgsl` da F2 sem mudança e o fragment.
const SHADER: &str = "bevy/bola.wesl";
/// Maior número desenhado (o oráculo vai até 100).
const MAIOR_NUMERO: usize = 100;

pub type MaterialBola = ExtendedMaterial<StandardMaterial, ExtensaoBola>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct ExtensaoBola {
    /// rgb: cor da paleta em sRGB (0..1); w: número da bola.
    #[uniform(100)]
    pub dados: Vec4,
    #[texture(101)]
    #[sampler(102)]
    pub glifos: Handle<Image>,
}

impl MaterialExtension for ExtensaoBola {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }
}

#[derive(Resource)]
pub struct RecursosBola {
    pub malha: Handle<Mesh>,
    /// Índice = número da bola (0 a 100).
    pub materiais: Vec<Handle<MaterialBola>>,
}

#[derive(Component)]
pub struct BolaOraculo;

#[derive(Resource)]
struct ContratoBola(Value);

pub struct PluginBola(pub Value);

impl Plugin for PluginBola {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<MaterialBola>::default())
            .insert_resource(ContratoBola(self.0.clone()))
            .add_systems(PreStartup, preparar);
    }
}

fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

fn preparar(
    mut commands: Commands,
    contrato: Res<ContratoBola>,
    config: Res<super::Config>,
    asset_server: Res<AssetServer>,
    mut malhas: ResMut<Assets<Mesh>>,
    mut materiais: ResMut<Assets<MaterialBola>>,
) {
    let b = &contrato.0;
    let raio = num(&b["raio_m"]);

    // A mesma esfera do app (uv 40 × 24), com a posição local normalizada na cor de vértice.
    let mut malha = Sphere::new(raio).mesh().uv(40, 24);
    let Some(VertexAttributeValues::Float32x3(posicoes)) = malha.attribute(Mesh::ATTRIBUTE_POSITION) else {
        panic!("esfera sem posicoes");
    };
    let locais: Vec<[f32; 4]> = posicoes
        .iter()
        .map(|p| {
            let n = Vec3::from_array(*p).normalize();
            [n.x, n.y, n.z, 1.0]
        })
        .collect();
    malha.insert_attribute(Mesh::ATTRIBUTE_COLOR, locais);

    // Glifos SDF: dado linear, amostragem bilinear sem mipmap (bola.json → glifos).
    let glifos: Handle<Image> = asset_server
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| {
            s.is_srgb = false;
            s.sampler = ImageSampler::linear();
        })
        .load("cena/bola/glifos_sdf.png");

    let paleta = &b["cores_da_bola"]["paleta_por_final"];
    let material = &b["material"]["bevy"];
    let oraculo = config.0.oraculo;
    let materiais_bola = (0..=MAIOR_NUMERO)
        .map(|n| {
            let c = &paleta[(n % 10).to_string()];
            materiais.add(ExtendedMaterial {
                base: StandardMaterial {
                    perceptual_roughness: num(&material["perceptual_roughness"]),
                    reflectance: num(&material["reflectance"]),
                    // No oráculo a cor sai sem luz, para comparar com a folha.
                    unlit: oraculo,
                    ..default()
                },
                extension: ExtensaoBola { dados: Vec4::new(num(&c[0]), num(&c[1]), num(&c[2]), n as f32), glifos: glifos.clone() },
            })
        })
        .collect();
    commands.insert_resource(RecursosBola { malha: malhas.add(malha), materiais: materiais_bola });
}

/// As bolas 00 e 1 a 100 pela face +Z, no leiaute de `oraculo_folha.png` (11 colunas, a bola ocupa
/// 92% da célula), com câmera ortográfica e sem pós-processamento.
pub fn montar_oraculo(commands: &mut Commands, recursos: &RecursosBola, fundo: &mut ClearColor) {
    const COLUNAS: usize = 11;
    let numeros: Vec<usize> = std::iter::once(0).chain(1..=MAIOR_NUMERO).collect();
    let linhas = numeros.len().div_ceil(COLUNAS);
    let celula = 0.025 * 2.0 / 0.92;
    fundo.0 = Color::srgb_u8(40, 40, 40);
    for (i, &n) in numeros.iter().enumerate() {
        let (col, lin) = ((i % COLUNAS) as f32, (i / COLUNAS) as f32);
        let x = (col - (COLUNAS as f32 - 1.0) / 2.0) * celula;
        let y = -(lin - (linhas as f32 - 1.0) / 2.0) * celula;
        commands.spawn((
            Mesh3d(recursos.malha.clone()),
            MeshMaterial3d(recursos.materiais[n].clone()),
            Transform::from_xyz(x, y, 0.0),
            BolaOraculo,
        ));
    }
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::Fixed { width: COLUNAS as f32 * celula, height: linhas as f32 * celula },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0.0, 0.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
        Tonemapping::None,
        Msaa::Sample4,
    ));
}
