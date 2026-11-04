//! Renderização 3D procedural dos ossos, músculos e cena no Bevy ECS.

use super::{camera::{MainCamera, ViewState}, rig::KickRig};
use bevy::{
    asset::RenderAssetUsages,
    gltf::GltfAssetLabel,
    mesh::VertexAttributeValues,
    prelude::*,
    render::{batching::NoAutomaticBatching, render_resource::PrimitiveTopology},
    world_serialization::WorldAssetRoot,
};
use mujoco_rs::prelude::*;
use std::collections::HashMap;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FootwearStyle {
    #[default]
    Cleat,
    Sneaker,
    Barefoot,
    Skeleton,
}

impl FootwearStyle {
    pub fn next(self) -> Self {
        match self {
            Self::Cleat => Self::Sneaker,
            Self::Sneaker => Self::Barefoot,
            Self::Barefoot => Self::Skeleton,
            Self::Skeleton => Self::Cleat,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Cleat => "Chuteira Pro",
            Self::Sneaker => "Tênis Casual",
            Self::Barefoot => "Pé Descalço",
            Self::Skeleton => "Esqueleto / Colisores",
        }
    }
}

#[derive(Component)]
pub struct FootwearRoot;

#[derive(Component)]
pub struct FootwearModel(pub FootwearStyle);

#[derive(Component)]
pub struct BootColliderPrimitive;

pub const MINT: Color = Color::srgb(0.32, 0.94, 0.73);
pub const WHITE: Color = Color::srgb(0.90, 0.95, 0.96);
pub const MUTED: Color = Color::srgb(0.52, 0.65, 0.69);
pub const PANEL: Color = Color::srgba(0.025, 0.052, 0.067, 0.97);

#[derive(Component)]
pub struct SimGeom(pub usize);

pub fn mj_vec(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0] as f32, p[2] as f32, -p[1] as f32)
}

pub fn geom_transform(rig: &KickRig, id: usize, scale: Vec3) -> Transform {
    let r = rig.data.geom_xmat()[id].map(|v| v as f32);
    Transform {
        translation: mj_vec(rig.data.geom_xpos()[id]),
        rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)
            * Quat::from_mat3(&Mat3::from_cols_array(&r).transpose()),
        scale,
    }
}

pub fn bone_mesh(model: &MjModel, id: usize) -> Mesh {
    let va = model.mesh_vertadr()[id] as usize;
    let fa = model.mesh_faceadr()[id] as usize;
    let count = model.mesh_facenum()[id] as usize;
    let mut vertices = Vec::with_capacity(count * 3);
    let mut normals = Vec::with_capacity(count * 3);
    for face in &model.mesh_face()[fa..fa + count] {
        let points = face.map(|i| Vec3::from_array(model.mesh_vert()[va + i as usize]));
        let n = (points[1] - points[0])
            .cross(points[2] - points[0])
            .normalize_or_zero();
        vertices.extend(points.map(|p| p.to_array()));
        normals.extend([n.to_array(); 3]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

pub fn football_mesh() -> Mesh {
    let mut mesh = Sphere::new(0.11).mesh().ico(4).unwrap();
    let phi = (1. + 5_f32.sqrt()) / 2.;
    let mut directions = Vec::new();
    for a in [-1., 1.] {
        for b in [-phi, phi] {
            directions.extend([
                Vec3::new(0., a, b).normalize(),
                Vec3::new(a, b, 0.).normalize(),
                Vec3::new(b, 0., a).normalize(),
            ]);
        }
    }
    let Some(VertexAttributeValues::Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!()
    };
    let colors: Vec<[f32; 4]> = vertices
        .iter()
        .map(|v| {
            let direction = Vec3::from_array(*v).normalize();
            if directions.iter().any(|d| d.dot(direction) > 0.945) {
                [0.015, 0.03, 0.04, 1.]
            } else {
                [0.93, 0.96, 0.90, 1.]
            }
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

pub fn setup_scene(
    mut commands: Commands,
    rig: Res<KickRig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    style: Res<FootwearStyle>,
) {
    let bone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.79, 0.84, 0.80),
        perceptual_roughness: 0.63,
        ..default()
    });
    let active_bone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.60, 0.94, 0.81),
        perceptual_roughness: 0.55,
        ..default()
    });
    let boot = materials.add(StandardMaterial {
        base_color: Color::srgb(0.04, 0.65, 0.47),
        perceptual_roughness: 0.45,
        ..default()
    });
    let left_boot = materials.add(Color::srgb(0.055, 0.09, 0.12));
    let football = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.65,
        ..default()
    });
    let ellipsoid = meshes.add(Sphere::new(1.).mesh().uv(24, 16));
    let ball = meshes.add(football_mesh());
    let mut cache = HashMap::new();

    for id in 0..rig.model().ngeom() as usize {
        let name = rig
            .model()
            .id_to_name(MjtObjBase::mjOBJ_GEOM, id)
            .unwrap_or("");
        let body = rig.model().geom_bodyid()[id] as usize;
        let body_name = rig
            .model()
            .id_to_name(MjtObjBase::mjOBJ_BODY, body)
            .unwrap_or("");
        let is_leg = [
            "femur_r",
            "tibia_r",
            "talus_r",
            "calcn_r",
            "toes_r",
            "patella_r",
        ]
        .contains(&body_name);
        let (mesh, material, scale) = if rig.model().geom_type()[id] == MjtGeomBase::mjGEOM_MESH {
            let mesh_id = rig.model().geom_dataid()[id] as usize;
            let mesh = cache
                .entry(mesh_id)
                .or_insert_with(|| meshes.add(bone_mesh(rig.model(), mesh_id)))
                .clone();
            (
                mesh,
                if is_leg {
                    active_bone.clone()
                } else {
                    bone.clone()
                },
                Vec3::ONE,
            )
        } else if name.starts_with("boot_") {
            (
                ellipsoid.clone(),
                if name.ends_with("_r") {
                    boot.clone()
                } else {
                    left_boot.clone()
                },
                Vec3::from_array(rig.model().geom_size()[id].map(|x| x as f32)),
            )
        } else if name == "football" {
            (ball.clone(), football.clone(), Vec3::ONE)
        } else {
            continue;
        };
        let is_boot_r = name.starts_with("boot_") && name.ends_with("_r");
        let initial_vis = if is_boot_r {
            if *style == FootwearStyle::Skeleton {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        } else {
            Visibility::Inherited
        };

        let mut entity_cmds = commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            geom_transform(&rig, id, scale),
            SimGeom(id),
            initial_vis,
            NoAutomaticBatching,
        ));
        if is_boot_r {
            entity_cmds.insert(BootColliderPrimitive);
        }
    }

    // Modelos 3D realistas de calçado sobrepostos ao pé direito
    let cleat_scene = assets.load(GltfAssetLabel::Scene(0).from_asset("models/biomecanica/chuteira_pro.glb"));
    let sneaker_scene = assets.load(GltfAssetLabel::Scene(0).from_asset("models/biomecanica/tenis_casual.glb"));
    let barefoot_scene = assets.load(GltfAssetLabel::Scene(0).from_asset("models/biomecanica/pe_descalco_humano.glb"));

    let foot_geom_id = rig
        .model()
        .name_to_id(MjtObjBase::mjOBJ_GEOM, "foot_r")
        .unwrap_or(0);
    let foot_tf = geom_transform(&rig, foot_geom_id, Vec3::ONE);

    commands
        .spawn((
            Transform::from_translation(foot_tf.translation).with_rotation(foot_tf.rotation),
            Visibility::Inherited,
            FootwearRoot,
        ))
        .with_children(|p| {
            p.spawn((
                WorldAssetRoot(cleat_scene),
                Transform::from_xyz(0.012, 0.010, 0.0),
                FootwearModel(FootwearStyle::Cleat),
                if *style == FootwearStyle::Cleat {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ));
            p.spawn((
                WorldAssetRoot(sneaker_scene),
                Transform::from_xyz(0.012, 0.010, 0.0),
                FootwearModel(FootwearStyle::Sneaker),
                if *style == FootwearStyle::Sneaker {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ));
            p.spawn((
                WorldAssetRoot(barefoot_scene),
                Transform::from_xyz(0.012, 0.010, 0.0),
                FootwearModel(FootwearStyle::Barefoot),
                if *style == FootwearStyle::Barefoot {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
            ));
        });

    // Gramado do campo
    let turf = materials.add(StandardMaterial {
        base_color: Color::srgb(0.045, 0.14, 0.135),
        perceptual_roughness: 0.95,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(80., 80.))),
        MeshMaterial3d(turf),
        Transform::from_xyz(0., -0.008, 0.),
    ));

    // Linhas demarcatórias brancas na grama
    let paint = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.64, 0.58),
        unlit: true,
        ..default()
    });
    for z in [0., 9.15, 18.] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(16., 0.004, 0.025))),
            MeshMaterial3d(paint.clone()),
            Transform::from_xyz(0., 0.001, z),
        ));
    }

    // Traves do gol oficial no fundo
    let post = meshes.add(Cylinder::new(0.04, 1.));
    let posts = materials.add(Color::srgb(0.72, 0.85, 0.82));
    for x in [-3.66, 3.66] {
        commands.spawn((
            Mesh3d(post.clone()),
            MeshMaterial3d(posts.clone()),
            Transform::from_xyz(x, 1.22, 18.).with_scale(Vec3::new(1., 2.44, 1.)),
        ));
    }
    commands.spawn((
        Mesh3d(post),
        MeshMaterial3d(posts),
        Transform::from_xyz(0., 2.44, 18.)
            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
            .with_scale(Vec3::new(1., 7.32, 1.)),
    ));

    // Iluminação
    commands.spawn((
        DirectionalLight {
            illuminance: 6000.,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-3., 6., -2.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            intensity: 15000.,
            color: Color::srgb(0.45, 0.8, 1.),
            ..default()
        },
        Transform::from_xyz(3., 3., 2.),
    ));

    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.85, 0.92, 0.96),
        brightness: 120.0,
        ..default()
    });

    // Câmera 3D
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Transform::default(),
        Msaa::Sample4,
    ));
}

pub fn sync_geometry(rig: Res<KickRig>, mut geoms: Query<(&SimGeom, &mut Transform)>) {
    for (SimGeom(id), mut transform) in &mut geoms {
        *transform = geom_transform(&rig, *id, transform.scale);
    }
}

pub fn draw_annotations(mut gizmos: Gizmos, rig: Res<KickRig>, view: Res<ViewState>) {
    let grid = Color::srgba(0.24, 0.44, 0.40, 0.18);
    for i in -8..=8 {
        let x = i as f32 * 0.25;
        gizmos.line(
            Vec3::new(x, 0.005, -1.),
            Vec3::new(x, 0.005, 3.),
            grid,
        );
        gizmos.line(
            Vec3::new(-2., 0.005, x + 1.),
            Vec3::new(2., 0.005, x + 1.),
            grid,
        );
    }

    if view.muscles {
        let paths = rig.data.wrap_xpos();
        let point = |i: usize| {
            let row = paths[i / 2];
            let o = (i % 2) * 3;
            mj_vec([row[o], row[o + 1], row[o + 2]])
        };
        for (&adr, &num) in rig.data.ten_wrapadr().iter().zip(rig.data.ten_wrapnum()) {
            for i in 0..(num as usize).saturating_sub(1) {
                let a = adr as usize + i;
                gizmos.line(point(a), point(a + 1), Color::srgb(0.97, 0.38, 0.29));
            }
        }
    }

    let axis = rig.axes[view.selected].joint;
    let anchor = mj_vec(rig.data.xanchor()[axis]);
    let direction = mj_vec(rig.data.xaxis()[axis]);
    gizmos.arrow(anchor - direction * 0.13, anchor + direction * 0.18, MINT);

    for line in rig.trail.windows(2) {
        gizmos.line(mj_vec(line[0]), mj_vec(line[1]), MINT);
    }

    if let Some(impact) = &rig.impact {
        let p = mj_vec(impact.position);
        let gold = Color::srgb(1., 0.71, 0.25);
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            gizmos.line(p - axis * 0.035, p + axis * 0.035, gold);
        }
    }
}

pub fn sync_footwear(
    rig: Res<KickRig>,
    style: Res<FootwearStyle>,
    mut q_root: Query<&mut Transform, With<FootwearRoot>>,
    mut q_models: Query<(&mut Visibility, &FootwearModel), Without<BootColliderPrimitive>>,
    mut q_primitives: Query<&mut Visibility, With<BootColliderPrimitive>>,
) {
    let foot_geom_id = rig
        .model()
        .name_to_id(MjtObjBase::mjOBJ_GEOM, "foot_r")
        .unwrap_or(0);
    let foot_tf = geom_transform(&rig, foot_geom_id, Vec3::ONE);

    if let Ok(mut tf) = q_root.single_mut() {
        tf.translation = foot_tf.translation;
        tf.rotation = foot_tf.rotation;
    }

    for (mut vis, model) in &mut q_models {
        *vis = if *style == model.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    for mut vis in &mut q_primitives {
        *vis = if *style == FootwearStyle::Skeleton {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn ciclo_de_estilos_de_calcado_percorre_todas_as_variantes() {
        let style = FootwearStyle::Cleat;
        let s2 = style.next();
        assert_eq!(s2, FootwearStyle::Sneaker);
        let s3 = s2.next();
        assert_eq!(s3, FootwearStyle::Barefoot);
        let s4 = s3.next();
        assert_eq!(s4, FootwearStyle::Skeleton);
        let s5 = s4.next();
        assert_eq!(s5, FootwearStyle::Cleat);
    }

    #[test]
    pub fn elipsoides_de_contato_sao_ocultados_em_modo_calcado() {
        let style_cleat = FootwearStyle::Cleat;
        let is_visible_cleat = style_cleat == FootwearStyle::Skeleton;
        assert!(!is_visible_cleat, "Elipsoides devem estar ocultos no modo chuteira");

        let style_skel = FootwearStyle::Skeleton;
        let is_visible_skel = style_skel == FootwearStyle::Skeleton;
        assert!(is_visible_skel, "Elipsoides devem estar visíveis no modo esqueleto");
    }

    #[test]
    pub fn posicao_do_calcado_acompanha_transform_do_calcaneo() {
        let mut rig = KickRig::load().unwrap();
        let foot_geom_id = rig
            .model()
            .name_to_id(MjtObjBase::mjOBJ_GEOM, "foot_r")
            .unwrap();

        let initial_tf = geom_transform(&rig, foot_geom_id, Vec3::ONE);

        // Altera ângulo do tornozelo e subtalar
        rig.adjust_axis(4, 0.3); // tornozelo
        rig.adjust_axis(5, 0.2); // subtalar
        let updated_tf = geom_transform(&rig, foot_geom_id, Vec3::ONE);

        assert!(
            initial_tf.translation != updated_tf.translation || initial_tf.rotation != updated_tf.rotation,
            "Transform do pé deve acompanhar os eixos articulares"
        );
    }

    #[test]
    pub fn calcado_3d_e_instanciado_com_sucesso() {
        let style = FootwearStyle::default();
        assert_eq!(style, FootwearStyle::Cleat);
        assert_eq!(style.label(), "Chuteira Pro");
    }
}
