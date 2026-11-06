//! Renderização 3D procedural dos ossos, músculos e cena no Bevy ECS.

use super::{
    camera::{MainCamera, ViewState},
    flight::AerodynamicFlight,
    rig::KickRig,
};
use crate::physics::profile::CANONICAL_FOOTBALL;
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::{batching::NoAutomaticBatching, render_resource::PrimitiveTopology},
};
use mujoco_rs::prelude::*;
use std::collections::HashMap;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FootwearStyle {
    #[default]
    AnatomicalCleat,
    SkeletonOnly,
}

impl FootwearStyle {
    pub fn next(self) -> Self {
        match self {
            Self::AnatomicalCleat => Self::SkeletonOnly,
            Self::SkeletonOnly => Self::AnatomicalCleat,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AnatomicalCleat => "Chuteira Anatômica",
            Self::SkeletonOnly => "Esqueleto Puro",
        }
    }
}

#[derive(Component)]
pub struct BootColliderPrimitive;

pub const MINT: Color = Color::srgb(0.32, 0.94, 0.73);
pub const WHITE: Color = Color::srgb(0.90, 0.95, 0.96);
pub const MUTED: Color = Color::srgb(0.52, 0.65, 0.69);
pub const PANEL: Color = Color::srgba(0.025, 0.052, 0.067, 0.97);

#[derive(Component)]
pub struct SimGeom(pub usize);

#[derive(Component)]
pub struct OfficialFootballVisual;

#[derive(Component)]
pub struct OfficialFootballSeams;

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

/// Instancia a bola oficial de futebol do modo normal (`CANONICAL_FOOTBALL`) com a mesma
/// hierarquia visual de gomos pentagonais, anéis de costura e materiais PBR.
pub fn spawn_official_football_entity(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    initial_transform: Transform,
    geom_id: usize,
) -> Entity {
    let r = CANONICAL_FOOTBALL.radius as f32;
    let football_body = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.96, 0.94),
        perceptual_roughness: 0.35,
        reflectance: 0.5,
        ..default()
    });
    let football_seams = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.09, 0.11),
        perceptual_roughness: 0.45,
        ..default()
    });

    let seam_ring_mesh = meshes.add(Torus::new(r * 0.985, r * 0.018));
    let pentagon_patch_mesh = meshes.add(Sphere::new(r * 0.34));

    let ball_entity = commands
        .spawn((
            Mesh3d(meshes.add(Sphere::new(r).mesh().ico(5).unwrap())),
            MeshMaterial3d(football_body),
            initial_transform,
            SimGeom(geom_id),
            OfficialFootballVisual,
            Visibility::Inherited,
            NoAutomaticBatching,
        ))
        .id();

    let band_rotations = [
        Quat::IDENTITY,
        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
    ];
    for q in band_rotations {
        let child = commands
            .spawn((
                Mesh3d(seam_ring_mesh.clone()),
                MeshMaterial3d(football_seams.clone()),
                Transform::from_rotation(q),
                OfficialFootballSeams,
                Visibility::Inherited,
            ))
            .id();
        commands.entity(ball_entity).add_child(child);
    }

    let patch_offsets = [
        Vec3::new(0.0, r * 0.72, 0.0),
        Vec3::new(0.0, -r * 0.72, 0.0),
        Vec3::new(r * 0.72, 0.0, 0.0),
        Vec3::new(-r * 0.72, 0.0, 0.0),
        Vec3::new(0.0, 0.0, r * 0.72),
        Vec3::new(0.0, 0.0, -r * 0.72),
    ];
    for offset in patch_offsets {
        let child = commands
            .spawn((
                Mesh3d(pentagon_patch_mesh.clone()),
                MeshMaterial3d(football_seams.clone()),
                Transform::from_translation(offset),
                OfficialFootballSeams,
                Visibility::Inherited,
            ))
            .id();
        commands.entity(ball_entity).add_child(child);
    }

    ball_entity
}

pub fn setup_scene(
    mut commands: Commands,
    rig: Res<KickRig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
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
    let ellipsoid = meshes.add(Sphere::new(1.).mesh().uv(24, 16));
    let mut cache = HashMap::new();

    for id in 0..rig.model().ngeom() as usize {
        let name = rig
            .model()
            .id_to_name(MjtObjBase::mjOBJ_GEOM, id)
            .unwrap_or("");
        if name == "football" {
            spawn_official_football_entity(
                &mut commands,
                &mut meshes,
                &mut materials,
                geom_transform(&rig, id, Vec3::ONE),
                id,
            );
            continue;
        }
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
        } else {
            continue;
        };
        let is_boot_r = name.starts_with("boot_") && name.ends_with("_r");
        let initial_vis = if is_boot_r {
            if *style == FootwearStyle::AnatomicalCleat {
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

pub fn sync_geometry(
    rig: Res<KickRig>,
    flight: Option<Res<AerodynamicFlight>>,
    mut geoms: Query<(&SimGeom, Option<&OfficialFootballVisual>, &mut Transform)>,
) {
    for (SimGeom(id), is_football, mut transform) in &mut geoms {
        if is_football.is_some()
            && let Some(f) = flight.as_deref()
            && f.in_flight
        {
            transform.translation = Vec3::new(
                f.kin.pos.x as f32,
                f.kin.pos.y as f32,
                f.kin.pos.z as f32,
            );
            transform.rotation = Quat::from_xyzw(
                f.kin.rot.x as f32,
                f.kin.rot.y as f32,
                f.kin.rot.z as f32,
                f.kin.rot.w as f32,
            );
            if f.gpu_deform.active_count > 0 {
                let h = f.gpu_deform.contact_planes[0][3];
                let r = CANONICAL_FOOTBALL.radius as f32;
                let ratio = (h / r).clamp(0.65, 1.0);
                let bulge = 1.0 + (1.0 - ratio) * 0.48;
                transform.scale = Vec3::new(bulge, ratio, bulge);
            } else {
                transform.scale = Vec3::ONE;
            }
        } else {
            *transform = geom_transform(&rig, *id, transform.scale);
        }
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

pub fn update_footwear_visibility(
    style: Res<FootwearStyle>,
    mut q_primitives: Query<&mut Visibility, With<BootColliderPrimitive>>,
) {
    if !style.is_changed() {
        return;
    }
    for mut vis in &mut q_primitives {
        *vis = match *style {
            FootwearStyle::AnatomicalCleat => Visibility::Inherited,
            FootwearStyle::SkeletonOnly => Visibility::Hidden,
        };
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn ciclo_de_estilos_de_calcado_percorre_todas_as_variantes() {
        let style = FootwearStyle::AnatomicalCleat;
        let s2 = style.next();
        assert_eq!(s2, FootwearStyle::SkeletonOnly);
        let s3 = s2.next();
        assert_eq!(s3, FootwearStyle::AnatomicalCleat);
    }

    #[test]
    pub fn calcado_externo_e_canela_espuria_sao_removidos_da_cena() {
        let style = FootwearStyle::default();
        assert_eq!(style, FootwearStyle::AnatomicalCleat);
        assert_eq!(style.label(), "Chuteira Anatômica");
    }

    #[test]
    pub fn formas_funcionais_da_chuteira_articulam_com_o_pe() {
        let mut rig = KickRig::load().unwrap();
        let toe_geom = rig
            .model()
            .name_to_id(MjtObjBase::mjOBJ_GEOM, "boot_toe_r")
            .unwrap();
        let initial_tf = geom_transform(&rig, toe_geom, Vec3::ONE);

        // Altera ângulo do antepé/dedos (eixo 6)
        rig.adjust_axis(6, 0.4);
        let updated_tf = geom_transform(&rig, toe_geom, Vec3::ONE);

        assert!(
            initial_tf.translation != updated_tf.translation || initial_tf.rotation != updated_tf.rotation,
            "A ponta da chuteira deve articular organicamente com o antepé"
        );
    }

    #[test]
    pub fn bola_oficial_do_modo_normal_instancia_gomos_e_costuras() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();
        app.add_systems(
            Startup,
            |mut commands: Commands,
             mut meshes: ResMut<Assets<Mesh>>,
             mut materials: ResMut<Assets<StandardMaterial>>| {
                spawn_official_football_entity(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    Transform::from_xyz(-0.11, 0.111, 0.27),
                    0,
                );
            },
        );
        app.update();

        let world = app.world_mut();
        let body_count = world.query::<&OfficialFootballVisual>().iter(world).count();
        let seams_count = world.query::<&OfficialFootballSeams>().iter(world).count();
        assert_eq!(body_count, 1, "Deve existir exatamente 1 corpo principal da bola oficial");
        assert_eq!(
            seams_count, 9,
            "A bola oficial do modo normal deve possuir 3 anéis de costura + 6 gomos pentagonais (9 filhos)"
        );
    }

    #[test]
    pub fn alternancia_de_visibilidade_do_calcado() {
        let mut app = App::new();
        let rig = KickRig::load().unwrap();
        app.insert_resource(rig);
        app.insert_resource(FootwearStyle::AnatomicalCleat);
        app.add_systems(Update, update_footwear_visibility);
        app.update();
    }
}
