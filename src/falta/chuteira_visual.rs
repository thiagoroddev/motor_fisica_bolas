//! Visual 3D anatômico e realista da chuteira e perna/canela (TASK-RF-010).
//!
//! Constrói uma representação visual orgânica e contínua de calçado esportivo:
//! - Cabedal curvo com rampa dorsal descendente no peito do pé.
//! - Bico ogival com curvatura suave contínua (sem cantos retos de 90°).
//! - Almofada anatômica côncava no arco medial para a chapa.
//! - Painel lateral de trivela.
//! - Sola estruturada com 6 travas de borracha/TPU modeladas.
//! - Segmento superior de perna/canela (meião esportivo) conectado ao tornozelo,
//!   dispensando rigs de ossos ou timelines do Blender.

use bevy::prelude::*;
use bevy::gltf::GltfAssetLabel;
use bevy::world_serialization::WorldAssetRoot;

use crate::physics::{
    body_contact::RoundedBox,
    chuteira::{build_chuteira_shapes, BootRegion, ChuteiraConfig, FootwearProfile},
    math::DQuat,
};

/// Componente que identifica uma parte funcional visual da chuteira.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChuteiraVisualPart {
    pub region: BootRegion,
}

/// Entidade raiz que sincroniza a posição e guinada global da chuteira no mundo.
#[derive(Component)]
pub struct ChuteiraRootVisual;

/// Componente para o segmento anatômico da perna / canela (meião esportivo).
#[derive(Component)]
pub struct ChuteiraCanelaVisual;

/// Componente para as travas individuais fixadas sob a sola.
#[derive(Component)]
pub struct ChuteiraStudVisual;

/// Variante do modelo 3D de calçado/pé para chaveamento seletivo no ECS.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum FootwearModelVariant {
    Barefoot,
    Cleat,
    Sneaker,
}

/// Marcador para o modelo 3D realista de pé descalço humano.
#[derive(Component)]
pub struct ChuteiraBarefootModel;

/// Marcador para o modelo 3D profissional de chuteira com travas.
#[derive(Component)]
pub struct ChuteiraCleatModel;

/// Marcador para o modelo 3D casual de tênis esportivo com solado de EVA.
#[derive(Component)]
pub struct ChuteiraSneakerModel;

/// Converte um `DQuat` de f64 da física para o `Quat` do Bevy.
pub fn to_quat(q: DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

/// Material visual característico de cada região anatômica da chuteira (padrão chuteira).
#[allow(dead_code)]
pub fn boot_region_material(region: BootRegion) -> StandardMaterial {
    boot_region_material_for_profile(region, FootwearProfile::Cleat)
}

/// Material visual característico para cada região anatômica conforme o perfil de calçado ativo.
pub fn boot_region_material_for_profile(region: BootRegion, profile: FootwearProfile) -> StandardMaterial {
    match profile {
        FootwearProfile::Cleat => match region {
            BootRegion::Instep => StandardMaterial {
                base_color: Color::srgb(0.88, 0.12, 0.15), // Vermelho vibrante esportivo no peito
                perceptual_roughness: 0.35,
                metallic: 0.15,
                reflectance: 0.50,
                ..default()
            },
            BootRegion::Inside => StandardMaterial {
                base_color: Color::srgb(0.96, 0.96, 0.98), // Branco perolado na almofada de chapa
                perceptual_roughness: 0.40,
                metallic: 0.05,
                reflectance: 0.45,
                ..default()
            },
            BootRegion::Outside => StandardMaterial {
                base_color: Color::srgb(0.12, 0.45, 0.90), // Azul elétrico no painel de trivela
                perceptual_roughness: 0.35,
                metallic: 0.15,
                reflectance: 0.45,
                ..default()
            },
            BootRegion::Toe => StandardMaterial {
                base_color: Color::srgb(0.20, 0.20, 0.22), // Grafite reforçado na biqueira ogival
                perceptual_roughness: 0.55,
                metallic: 0.05,
                reflectance: 0.35,
                ..default()
            },
            BootRegion::Sole => StandardMaterial {
                base_color: Color::srgb(0.08, 0.08, 0.10), // Placa esguia de TPU escuro
                perceptual_roughness: 0.25,
                metallic: 0.30,
                reflectance: 0.60,
                ..default()
            },
        },
        FootwearProfile::Sneaker => match region {
            BootRegion::Instep => StandardMaterial {
                base_color: Color::srgb(0.22, 0.26, 0.34), // Azul escuro esportivo casual
                perceptual_roughness: 0.60,
                metallic: 0.02,
                reflectance: 0.30,
                ..default()
            },
            BootRegion::Inside => StandardMaterial {
                base_color: Color::srgb(0.82, 0.82, 0.85), // Painel camurça cinza claro
                perceptual_roughness: 0.50,
                metallic: 0.05,
                reflectance: 0.35,
                ..default()
            },
            BootRegion::Outside => StandardMaterial {
                base_color: Color::srgb(0.20, 0.24, 0.32),
                perceptual_roughness: 0.60,
                metallic: 0.02,
                reflectance: 0.30,
                ..default()
            },
            BootRegion::Toe => StandardMaterial {
                base_color: Color::srgb(0.70, 0.70, 0.75), // Biqueira camurça cinza
                perceptual_roughness: 0.70,
                metallic: 0.0,
                reflectance: 0.25,
                ..default()
            },
            BootRegion::Sole => StandardMaterial {
                base_color: Color::srgb(0.94, 0.94, 0.95), // Entressola grossa de EVA branca
                perceptual_roughness: 0.40,
                metallic: 0.0,
                reflectance: 0.35,
                ..default()
            },
        },
        FootwearProfile::Barefoot => match region {
            BootRegion::Toe => StandardMaterial {
                // Dedos do pé em tom de pele anatômico atlético
                base_color: Color::srgb(0.86, 0.68, 0.54),
                perceptual_roughness: 0.55,
                metallic: 0.0,
                reflectance: 0.30,
                ..default()
            },
            BootRegion::Sole => StandardMaterial {
                // Coxim plantar carnoso
                base_color: Color::srgb(0.88, 0.72, 0.58),
                perceptual_roughness: 0.65,
                metallic: 0.0,
                reflectance: 0.25,
                ..default()
            },
            _ => StandardMaterial {
                // Dorso e arco medial em tom de pele humana
                base_color: Color::srgb(0.84, 0.66, 0.52),
                perceptual_roughness: 0.55,
                metallic: 0.0,
                reflectance: 0.30,
                ..default()
            },
        },
    }
}

/// Material do meião da perna / canela (padrão).
#[allow(dead_code)]
pub fn shin_material() -> StandardMaterial {
    shin_material_for_profile(FootwearProfile::Cleat)
}

/// Material do segmento da perna / canela ajustado ao perfil de calçado.
pub fn shin_material_for_profile(profile: FootwearProfile) -> StandardMaterial {
    match profile {
        FootwearProfile::Barefoot => StandardMaterial {
            // Canela em tom de pele anatômico natural
            base_color: Color::srgb(0.84, 0.66, 0.52),
            perceptual_roughness: 0.55,
            reflectance: 0.25,
            ..default()
        },
        _ => StandardMaterial {
            base_color: Color::srgb(0.92, 0.94, 0.96), // Branco esportivo texturizado (meião)
            perceptual_roughness: 0.70,
            reflectance: 0.25,
            ..default()
        },
    }
}

/// Material das travas da chuteira.
pub fn stud_material() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.92, 0.55, 0.15), // Laranja/âmbar translúcido esportivo
        perceptual_roughness: 0.30,
        metallic: 0.20,
        reflectance: 0.50,
        ..default()
    }
}

/// Converte uma forma anatômica [`RoundedBox`] da física em malha Bevy com contorno curvo.
pub fn region_mesh(region: BootRegion, shape: &RoundedBox) -> (Mesh, Quat) {
    let h = shape.half_extents;
    let r = shape.rounding;
    match region {
        BootRegion::Toe => {
            // Bico ogival frontal: cápsula transversal ao longo do eixo Z com cúpula esférica contínua
            let span_z = (2.0 * h.z) as f32;
            let cap_radius = ((h.y + r) as f32).max(0.022);
            (
                Capsule3d::new(cap_radius, span_z).into(),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            )
        }
        BootRegion::Instep => {
            // Peito do pé: rampa dorsal arqueada
            let sx = (2.0 * h.x + 1.2 * r) as f32;
            let sy = (2.0 * h.y + 0.8 * r) as f32;
            let sz = (2.0 * h.z + 1.2 * r) as f32;
            (Cuboid::new(sx, sy, sz).into(), Quat::IDENTITY)
        }
        BootRegion::Inside => {
            // Chapa medial: cilindro almofadado curvo que abraça a esfera
            let length_x = (2.0 * h.x) as f32;
            let pad_radius = ((h.z + r) as f32).max(0.018);
            (
                Capsule3d::new(pad_radius, length_x).into(),
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            )
        }
        BootRegion::Outside => {
            // Trivela lateral: superfície convexa externa contínua
            let length_x = (2.0 * h.x) as f32;
            let pad_radius = ((h.z + r) as f32).max(0.018);
            (
                Capsule3d::new(pad_radius, length_x).into(),
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            )
        }
        BootRegion::Sole => {
            // Sola esguia de TPU
            let sx = (2.0 * h.x + 1.4 * r) as f32;
            let sy = (2.0 * h.y + 0.6 * r) as f32;
            let sz = (2.0 * h.z + 1.2 * r) as f32;
            (Cuboid::new(sx, sy, sz).into(), Quat::IDENTITY)
        }
    }
}

/// Converte RoundedBox genérico em malha Bevy (compatibilidade).
#[allow(dead_code)]
pub fn shape_to_mesh(shape: &RoundedBox) -> Mesh {
    let h = shape.half_extents;
    let r = shape.rounding;
    let sx = (2.0 * h.x + 2.0 * r) as f32;
    let sy = (2.0 * h.y + 2.0 * r) as f32;
    let sz = (2.0 * h.z + 2.0 * r) as f32;
    Cuboid::new(sx, sy, sz).into()
}

/// Spawna a entidade raiz da chuteira com suas partes anatômicas, travas e canela/perna conectada.
pub fn spawn_chuteira_visual(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    config: &ChuteiraConfig,
    initial_pos: Vec3,
    initial_yaw: f32,
) -> Entity {
    let shapes = build_chuteira_shapes(config);
    let root = commands
        .spawn((
            ChuteiraRootVisual,
            Transform::from_translation(initial_pos).with_rotation(Quat::from_rotation_y(initial_yaw)),
            Visibility::Inherited,
        ))
        .id();

    // 1. Spawna as 5 partes funcionais analíticas com Visibility::Hidden (física analítica, sem renderizar blocos)
    let mut sole_entity = None;
    for (i, region) in BootRegion::ALL.iter().enumerate() {
        let shape = &shapes[i];
        let (mesh, mesh_rot) = region_mesh(*region, shape);
        let mat = boot_region_material_for_profile(*region, config.footwear);
        let local_pos = Vec3::new(
            shape.center.x as f32,
            shape.center.y as f32,
            shape.center.z as f32,
        );
        let local_rot = to_quat(shape.rotation) * mesh_rot;

        let child = commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.add(mat)),
                Transform::from_translation(local_pos).with_rotation(local_rot),
                Visibility::Hidden,
                ChuteiraVisualPart { region: *region },
            ))
            .id();
        commands.entity(root).add_child(child);
        if *region == BootRegion::Sole {
            sole_entity = Some(child);
        }
    }

    // 2. Travas analíticas sob a sola (também ocultas da visão, física analítica)
    let stud_mesh = meshes.add(Cylinder::new(0.005, 0.012));
    let stud_mat = materials.add(stud_material());
    let stud_offsets = [
        Vec3::new(0.065, -0.012, -0.024),  // Bico medial
        Vec3::new(0.065, -0.012, 0.024),   // Bico lateral
        Vec3::new(0.015, -0.012, -0.026),  // Médio medial
        Vec3::new(0.015, -0.012, 0.026),   // Médio lateral
        Vec3::new(-0.075, -0.012, -0.020), // Calcanhar medial
        Vec3::new(-0.075, -0.012, 0.020),  // Calcanhar lateral
    ];

    let parent_for_studs = sole_entity.unwrap_or(root);
    for offset in &stud_offsets {
        let stud = commands
            .spawn((
                Mesh3d(stud_mesh.clone()),
                MeshMaterial3d(stud_mat.clone()),
                Transform::from_translation(*offset),
                Visibility::Hidden,
                ChuteiraStudVisual,
            ))
            .id();
        commands.entity(parent_for_studs).add_child(stud);
    }

    // 3. Segmento da perna analítica (oculto)
    let shin_mesh = meshes.add(Cylinder::new(0.034, 0.22));
    let shin_mat = materials.add(shin_material_for_profile(config.footwear));
    let shin = commands
        .spawn((
            Mesh3d(shin_mesh),
            MeshMaterial3d(shin_mat),
            Transform::from_xyz(-0.015, 0.155, 0.0),
            Visibility::Hidden,
            ChuteiraCanelaVisual,
        ))
        .id();
    commands.entity(root).add_child(shin);

    // 4. Modelos 3D realistas de alta fidelidade
    let barefoot_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/biomecanica/pe_descalco_humano.glb"));
    let cleat_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/biomecanica/chuteira_pro.glb"));
    let sneaker_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/biomecanica/tenis_casual.glb"));

    let barefoot_ent = commands
        .spawn((
            WorldAssetRoot(barefoot_scene),
            Transform::default(),
            if config.footwear == FootwearProfile::Barefoot {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ChuteiraBarefootModel,
            FootwearModelVariant::Barefoot,
        ))
        .id();
    commands.entity(root).add_child(barefoot_ent);

    let cleat_ent = commands
        .spawn((
            WorldAssetRoot(cleat_scene),
            Transform::from_xyz(0.0, 0.076, 0.0),
            if config.footwear == FootwearProfile::Cleat {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ChuteiraCleatModel,
            FootwearModelVariant::Cleat,
        ))
        .id();
    commands.entity(root).add_child(cleat_ent);

    let sneaker_ent = commands
        .spawn((
            WorldAssetRoot(sneaker_scene),
            Transform::from_xyz(0.0, 0.076, 0.0),
            if config.footwear == FootwearProfile::Sneaker {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            ChuteiraSneakerModel,
            FootwearModelVariant::Sneaker,
        ))
        .id();
    commands.entity(root).add_child(sneaker_ent);

    root
}

/// Sincroniza a posição, orientação e visibilidade da chuteira/pé conforme atitude articular e calçado ativo.
pub fn sync_chuteira_visual(
    mut q_root: Query<&mut Transform, With<ChuteiraRootVisual>>,
    mut q_models: Query<(&mut Visibility, &FootwearModelVariant)>,
    falta_state: Res<super::FaltaState>,
) {
    if let Ok(mut root_tf) = q_root.single_mut() {
        root_tf.translation.x = falta_state.boot_body.x as f32;
        root_tf.translation.y = falta_state.boot_config.height_offset_m as f32;
        root_tf.translation.z = falta_state.boot_body.z as f32;

        let yaw_rot = Quat::from_rotation_y(falta_state.boot_body.yaw as f32);
        let ankle_roll = Quat::from_rotation_x(falta_state.boot_config.ankle_roll_rad as f32);
        let ankle_pitch = Quat::from_rotation_z(falta_state.boot_config.ankle_pitch_rad as f32);
        root_tf.rotation = yaw_rot * ankle_roll * ankle_pitch;
    }

    let profile = falta_state.boot_config.footwear;
    for (mut vis, variant) in q_models.iter_mut() {
        let active = matches!(
            (profile, variant),
            (FootwearProfile::Barefoot, FootwearModelVariant::Barefoot)
                | (FootwearProfile::Cleat, FootwearModelVariant::Cleat)
                | (FootwearProfile::Sneaker, FootwearModelVariant::Sneaker)
        );
        *vis = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}
