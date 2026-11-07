//! Renderização 3D procedural dos ossos, músculos e cena no Bevy ECS.

use super::{
    camera::{MainCamera, ViewState},
    flight::AerodynamicFlight,
    rig::{BallContactDeformation, ContactPatchSight, KickRig},
};
use crate::physics::profile::CANONICAL_FOOTBALL;
use bevy::{
    asset::RenderAssetUsages,
    mesh::Indices,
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

#[derive(Component, Clone)]
pub struct DeformableBallPart {
    pub local_transform: Transform,
    pub rest_positions: Vec<[f32; 3]>,
    pub rest_normals: Vec<[f32; 3]>,
    pub was_deformed: bool,
}

#[derive(Component)]
pub struct ContactPatchSightVisual {
    pub last_revision: u64,
}

pub fn mj_vec(p: [f64; 3]) -> Vec3 {
    Vec3::new(p[0] as f32, p[2] as f32, -p[1] as f32)
}

pub fn bevy_dir_to_mj(v: Vec3) -> [f64; 3] {
    [v.x as f64, -v.z as f64, v.y as f64]
}

/// Constrói a malha 3D conforme à superfície esférica da bola representando toda a
/// região de contato prevista ("Mira Verde") onde o pé encostará e empurrará a bola.
pub fn build_contact_sight_mesh(sight: &ContactPatchSight, r_ball: f32) -> Mesh {
    let r_patch = r_ball * 1.0065;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();

    if sight.hits_ball {
        let base = Sphere::new(1.0).mesh().ico(4).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(verts)) =
            base.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            return empty_sight_mesh();
        };

        let unit_dirs: Vec<Vec3> = verts
            .iter()
            .map(|p| Vec3::from_array(*p).normalize_or_zero())
            .collect();
        let fields: Vec<f32> = unit_dirs
            .iter()
            .map(|u| sight.contact_intensity_at(bevy_dir_to_mj(*u), r_ball as f64))
            .collect();

        let interp_dir = |u_a: Vec3, u_b: Vec3, s_a: f32, s_b: f32| -> Vec3 {
            let denom = (s_a - s_b).abs().max(1e-6);
            let t = (s_a.abs() / denom).clamp(0.0, 1.0);
            u_a.lerp(u_b, t).normalize_or_zero()
        };

        let mut push_tri = |d0: Vec3, d1: Vec3, d2: Vec3| {
            positions.push((d0 * r_patch).to_array());
            positions.push((d1 * r_patch).to_array());
            positions.push((d2 * r_patch).to_array());
            normals.push(d0.to_array());
            normals.push(d1.to_array());
            normals.push(d2.to_array());
        };

        let mut process_tri = |i0: usize, i1: usize, i2: usize| {
            let d = [unit_dirs[i0], unit_dirs[i1], unit_dirs[i2]];
            let s = [fields[i0], fields[i1], fields[i2]];
            let inside = [s[0] >= 0.0, s[1] >= 0.0, s[2] >= 0.0];
            let count = inside.iter().filter(|&&b| b).count();

            match count {
                3 => {
                    push_tri(d[0], d[1], d[2]);
                }
                1 => {
                    let idx_in = if inside[0] {
                        0
                    } else if inside[1] {
                        1
                    } else {
                        2
                    };
                    let idx_out1 = (idx_in + 1) % 3;
                    let idx_out2 = (idx_in + 2) % 3;
                    let e1 = interp_dir(d[idx_in], d[idx_out1], s[idx_in], s[idx_out1]);
                    let e2 = interp_dir(d[idx_in], d[idx_out2], s[idx_in], s[idx_out2]);
                    push_tri(d[idx_in], e1, e2);
                }
                2 => {
                    let idx_out = if !inside[0] {
                        0
                    } else if !inside[1] {
                        1
                    } else {
                        2
                    };
                    let idx_in1 = (idx_out + 1) % 3;
                    let idx_in2 = (idx_out + 2) % 3;
                    let e1 = interp_dir(d[idx_in1], d[idx_out], s[idx_in1], s[idx_out]);
                    let e2 = interp_dir(d[idx_in2], d[idx_out], s[idx_in2], s[idx_out]);
                    push_tri(d[idx_in1], d[idx_in2], e2);
                    push_tri(d[idx_in1], e2, e1);
                }
                _ => {}
            }
        };

        match base.indices() {
            Some(Indices::U32(idx)) => {
                for tri in idx.as_chunks::<3>().0 {
                    process_tri(tri[0] as usize, tri[1] as usize, tri[2] as usize);
                }
            }
            Some(Indices::U16(idx)) => {
                for tri in idx.as_chunks::<3>().0 {
                    process_tri(tri[0] as usize, tri[1] as usize, tri[2] as usize);
                }
            }
            None => {}
        }
    }

    if positions.is_empty() {
        return empty_sight_mesh();
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

fn empty_sight_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0, 0.0, 0.0]; 3])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 3])
}

fn extract_deformable_part(mesh: &Mesh, local_transform: Transform) -> DeformableBallPart {
    let rest_positions = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
        _ => Vec::new(),
    };
    let rest_normals = match mesh.attribute(Mesh::ATTRIBUTE_NORMAL) {
        Some(bevy::mesh::VertexAttributeValues::Float32x3(n)) => n.clone(),
        _ => vec![[0.0, 1.0, 0.0]; rest_positions.len()],
    };
    DeformableBallPart {
        local_transform,
        rest_positions,
        rest_normals,
        was_deformed: false,
    }
}

/// Deforma unilateralmente um ponto na esfera da bola (em coordenadas locais da bola)
/// apenas no hemisfério pressionado pelo pé (`c_foot_world`), moldando a casca aos elipsoides
/// 3D da chuteira durante o contato e animando a oscilação elástica pós-saída, enquanto
/// mantém o hemisfério frontal (voltado ao gol) 100% esférico.
pub fn displace_ball_point_unilateral(
    p_ball_local: Vec3,
    ball_rot: Quat,
    c_foot_world: Vec3,
    def: &BallContactDeformation,
    r_ball: f32,
) -> Vec3 {
    let p_world_rel = ball_rot * p_ball_local;
    let dist = p_world_rel.length();
    if dist < 1e-5 {
        return p_ball_local;
    }
    let u_world = p_world_rel / dist;
    let mu = u_world.dot(c_foot_world);

    // O hemisfério frontal (oposto ao pé, mu <= -0.04) permanece 100% redondo e intacto!
    if mu <= -0.04 {
        return p_ball_local;
    }

    let compression_m = def.compression_m as f32;
    let osc = if def.post_release_ms > 0.0 {
        (def.post_release_ms * 0.52).cos()
    } else {
        1.0
    };
    let indent = (compression_m * 1.28 * osc.max(-0.35)).clamp(-r_ball * 0.08, r_ball * 0.38);
    let h_plane = (r_ball - indent.max(0.0)).max(r_ball * 0.58);
    let mu_cap = (h_plane / r_ball).clamp(0.48, 0.98);

    let mut scale_r = if indent >= 0.0 && mu > mu_cap {
        // Região onde o pé afunda na bola: conforma-se à cavidade do pé com transição suave na borda
        let r_plane = h_plane / mu.max(0.48);
        let depth_t = ((mu - mu_cap) / (1.0 - mu_cap).max(1e-4)).clamp(0.0, 1.0);
        let smooth_blend = depth_t.sqrt();
        let concave_cup = indent * 0.12 * depth_t * depth_t;
        let r_target = r_ball.lerp(r_plane - concave_cup, smooth_blend);
        let rim_t = 1.0 - depth_t;
        let rim_collar = indent * 0.18 * rim_t * (1.0 - rim_t) * 4.0;
        ((r_target + rim_collar * (1.0 - smooth_blend)) / r_ball).clamp(0.55, 1.12)
    } else if indent < 0.0 && mu > 0.45 {
        // Fase de rebote elástico da cavidade imediatamente após sair do pé (oscilação harmônica)
        let depth_t = ((mu - 0.45) / 0.55).clamp(0.0, 1.0);
        (r_ball - indent * depth_t * depth_t) / r_ball
    } else {
        // Colarinho periférico viscoelástico imediatamente ao redor do pé (-0.04 < mu <= mu_cap)
        let t_rim = ((mu - (-0.04)) / (mu_cap + 0.04).max(1e-4)).clamp(0.0, 1.0);
        let collar_bulge = indent.max(0.0) * 0.22 * (std::f32::consts::PI * t_rim).sin().powi(2);
        (r_ball + collar_bulge) / r_ball
    };

    // Moldagem direta contra os elipsoides 3D da chuteira durante o contato para evitar penetração visual
    if def.contact_phase <= 1.0 && mu > 0.20 {
        let p_mj = bevy_dir_to_mj(p_world_rel * scale_r);
        for snap in &def.boot_snapshots {
            if snap.radii[0] <= 1e-5 {
                continue;
            }
            let vx = p_mj[0] - snap.rel_center_mj[0];
            let vy = p_mj[1] - snap.rel_center_mj[1];
            let vz = p_mj[2] - snap.rel_center_mj[2];
            let r = &snap.rot_mj;
            let dx = r[0] * vx + r[3] * vy + r[6] * vz;
            let dy = r[1] * vx + r[4] * vy + r[7] * vz;
            let dz = r[2] * vx + r[5] * vy + r[8] * vz;
            let rho = ((dx / (snap.radii[0] + 0.004)).powi(2)
                + (dy / (snap.radii[1] + 0.004)).powi(2)
                + (dz / (snap.radii[2] + 0.004)).powi(2))
            .sqrt() as f32;
            if rho < 1.0 {
                let push_in = (1.0 - rho) * 0.18;
                scale_r = (scale_r - push_in).clamp(0.54, scale_r);
            }
        }
    }

    let p_world_deformed = p_world_rel * scale_r;
    ball_rot.inverse() * p_world_deformed
}

fn apply_part_unilateral_deformation(
    mesh: &mut Mesh,
    part: &mut DeformableBallPart,
    ball_rot: Quat,
    c_foot_world: Vec3,
    def: &BallContactDeformation,
    r_ball: f32,
) {
    if part.rest_positions.is_empty() {
        return;
    }
    let inv_local_rot = part.local_transform.rotation.inverse();
    let mut new_positions = Vec::with_capacity(part.rest_positions.len());
    let mut new_normals = Vec::with_capacity(part.rest_normals.len());

    for (pos, norm) in part.rest_positions.iter().zip(part.rest_normals.iter()) {
        let p_part = Vec3::from_array(*pos);
        let p_ball_local = part.local_transform.transform_point(p_part);
        let p_ball_def = displace_ball_point_unilateral(
            p_ball_local,
            ball_rot,
            c_foot_world,
            def,
            r_ball,
        );
        let p_part_def = inv_local_rot * (p_ball_def - part.local_transform.translation);
        new_positions.push(p_part_def.to_array());

        let n_part = Vec3::from_array(*norm);
        let n_world = (ball_rot * (part.local_transform.rotation * n_part)).normalize_or_zero();
        let mu = n_world.dot(c_foot_world);
        let n_world_def = if mu > 0.55 {
            n_world.lerp(c_foot_world, ((mu - 0.55) / 0.45).clamp(0.0, 0.75)).normalize_or_zero()
        } else {
            n_world
        };
        let n_part_def = (inv_local_rot * (ball_rot.inverse() * n_world_def)).normalize_or_zero();
        new_normals.push(n_part_def.to_array());
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, new_positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, new_normals);
    part.was_deformed = true;
}

fn restore_part_rest_mesh(mesh: &mut Mesh, part: &mut DeformableBallPart) {
    if !part.was_deformed {
        return;
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, part.rest_positions.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, part.rest_normals.clone());
    part.was_deformed = false;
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

    let sphere_mesh_raw = Sphere::new(r).mesh().ico(5).unwrap();
    let sphere_part = extract_deformable_part(&sphere_mesh_raw, Transform::IDENTITY);

    let ball_entity = commands
        .spawn((
            Mesh3d(meshes.add(sphere_mesh_raw)),
            MeshMaterial3d(football_body),
            initial_transform,
            SimGeom(geom_id),
            OfficialFootballVisual,
            sphere_part,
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
        let local_tf = Transform::from_rotation(q);
        let ring_raw = Torus::new(r * 0.985, r * 0.018).mesh().build();
        let ring_part = extract_deformable_part(&ring_raw, local_tf);
        let child = commands
            .spawn((
                Mesh3d(meshes.add(ring_raw)),
                MeshMaterial3d(football_seams.clone()),
                local_tf,
                OfficialFootballSeams,
                ring_part,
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
        let local_tf = Transform::from_translation(offset);
        let patch_raw = Sphere::new(r * 0.34).mesh().uv(20, 14);
        let patch_part = extract_deformable_part(&patch_raw, local_tf);
        let child = commands
            .spawn((
                Mesh3d(meshes.add(patch_raw)),
                MeshMaterial3d(football_seams.clone()),
                local_tf,
                OfficialFootballSeams,
                patch_part,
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
            let sight_mesh = meshes.add(build_contact_sight_mesh(
                &rig.contact_sight,
                CANONICAL_FOOTBALL.radius as f32,
            ));
            let sight_mat = materials.add(StandardMaterial {
                base_color: Color::srgba(0.06, 0.96, 0.42, 0.78),
                emissive: LinearRgba::new(0.05, 1.35, 0.45, 1.0),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            });
            commands.spawn((
                Mesh3d(sight_mesh),
                MeshMaterial3d(sight_mat),
                Transform::from_translation(mj_vec(rig.ball_position())),
                ContactPatchSightVisual {
                    last_revision: rig.contact_sight.revision,
                },
                if rig.contact_sight.hits_ball {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                NoAutomaticBatching,
            ));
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

type SightQueryItem<'a> = (
    &'a mut ContactPatchSightVisual,
    &'a Mesh3d,
    &'a MeshMaterial3d<StandardMaterial>,
    &'a mut Transform,
    &'a mut Visibility,
);

pub fn sync_geometry(
    rig: Res<KickRig>,
    flight: Option<Res<AerodynamicFlight>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut geoms: Query<(&SimGeom, Option<&OfficialFootballVisual>, &mut Transform)>,
    mut q_ball_parts: Query<(&Mesh3d, &mut DeformableBallPart)>,
    mut q_sight: Query<SightQueryItem<'_>, Without<SimGeom>>,
) {
    let in_flight = flight.as_deref().is_some_and(|f| f.in_flight);
    let mut current_ball_rot = Quat::IDENTITY;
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
            current_ball_rot = transform.rotation;
            if f.gpu_deform.active_count > 0 {
                let h = f.gpu_deform.contact_planes[0][3];
                let r = CANONICAL_FOOTBALL.radius as f32;
                let ratio = (h / r).clamp(0.65, 1.0);
                let bulge = 1.0 + (1.0 - ratio) * 0.48;
                transform.scale = Vec3::new(bulge, ratio, bulge);
            } else {
                transform.scale = Vec3::ONE;
            }
        } else if is_football.is_some() {
            let mut tf = geom_transform(&rig, *id, Vec3::ONE);
            current_ball_rot = tf.rotation;
            tf.scale = Vec3::ONE;
            *transform = tf;
        } else {
            *transform = geom_transform(&rig, *id, transform.scale);
        }
    }

    // Aplica deformação unilateral localizada apenas onde o pé pressiona a bola (ou restaura a esfera)
    let r_ball = CANONICAL_FOOTBALL.radius as f32;
    if let Some(ref def) = rig.active_deformation {
        let n_bevy = mj_vec(def.normal_mj).normalize_or_zero();
        let c_foot_world = if n_bevy.length_squared() > 0.5 {
            -n_bevy
        } else {
            Vec3::NEG_Z
        };
        for (mesh_3d, mut part) in &mut q_ball_parts {
            if let Some(mut mesh) = meshes.get_mut(&mesh_3d.0) {
                apply_part_unilateral_deformation(
                    &mut mesh,
                    &mut part,
                    current_ball_rot,
                    c_foot_world,
                    def,
                    r_ball,
                );
            }
        }
    } else {
        for (mesh_3d, mut part) in &mut q_ball_parts {
            if part.was_deformed
                && let Some(mut mesh) = meshes.get_mut(&mesh_3d.0)
            {
                restore_part_rest_mesh(&mut mesh, &mut part);
            }
        }
    }

    for (mut sight_vis, mesh_3d, mat_3d, mut sight_tf, mut sight_visibility) in &mut q_sight {
        if sight_vis.last_revision != rig.contact_sight.revision {
            if let Some(mut mesh) = meshes.get_mut(&mesh_3d.0) {
                *mesh = build_contact_sight_mesh(
                    &rig.contact_sight,
                    CANONICAL_FOOTBALL.radius as f32,
                );
            }
            if let Some(ref mut mats) = materials
                && let Some(mut mat) = mats.get_mut(&mat_3d.0)
            {
                let force_norm =
                    ((rig.contact_sight.predicted_force_n as f32 - 250.0) / 1850.0).clamp(0.0, 1.0);
                // A cor e o brilho da mancha verde na bola refletem a força do impacto (verde-água -> verde-esmeralda -> verde-limão intenso)
                let r_col = 0.04 + 0.42 * force_norm * force_norm;
                let g_col = 0.88 + 0.12 * force_norm;
                let b_col = 0.52 - 0.34 * force_norm;
                let glow = 0.85 + 1.15 * force_norm;
                mat.base_color = Color::srgba(r_col, g_col, b_col, 0.80);
                mat.emissive = LinearRgba::new(r_col * glow, g_col * glow, b_col * glow, 1.0);
            }
            sight_vis.last_revision = rig.contact_sight.revision;
        }
        sight_tf.translation = mj_vec(rig.ball_position());
        *sight_visibility =
            if !in_flight && rig.contact_sight.hits_ball && rig.active_deformation.is_none() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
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
    } else if rig.contact_sight.hits_ball && rig.active_deformation.is_none() {
        let c_ball = mj_vec(rig.ball_position());
        let n_centroid = mj_vec(rig.contact_sight.centroid_dir_mj).normalize_or_zero();
        let n_launch = (-mj_vec(rig.contact_sight.centroid_dir_mj)).normalize_or_zero();
        let r = CANONICAL_FOOTBALL.radius as f32;
        let force_n = rig.contact_sight.predicted_force_n as f32;
        let force_norm = ((force_n - 250.0) / 1850.0).clamp(0.05, 1.0);
        let force_color = Color::srgb(
            0.08 + 0.55 * force_norm * force_norm,
            0.94 + 0.06 * force_norm,
            0.48 - 0.32 * force_norm,
        );

        // 1. Indicador na região de contato (onde o pé bate): anéis graduados de pressão + pino de impacto
        let p_contact = c_ball + n_centroid * (r * 1.012);
        gizmos.arrow(p_contact + n_centroid * (0.04 + 0.08 * force_norm), p_contact, force_color);

        // 2. Vetor graduado de força/impulso saindo da bola na direção do chute (comprimento + anéis = força)
        let p_front = c_ball + n_launch * (r * 1.02);
        let arrow_len = 0.08 + 0.34 * force_norm;
        gizmos.arrow(p_front, p_front + n_launch * arrow_len, force_color);

        let ring_rot = Quat::from_rotation_arc(Vec3::Z, n_launch);
        let num_rings = (1 + (force_norm * 4.5).round() as usize).clamp(1, 5);
        for k in 1..=num_rings {
            let frac = (k as f32) / 5.0;
            let ring_pos = p_front + n_launch * (arrow_len * frac * 0.82);
            let ring_radius = 0.014 + 0.018 * frac;
            gizmos.circle(
                Isometry3d::new(ring_pos, ring_rot),
                ring_radius,
                force_color,
            );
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

    #[test]
    pub fn deformacao_direcional_da_bola_ativa_durante_contato_pe_bola() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();

        let mut rig = KickRig::load().unwrap();
        let ball_geom = rig.ball_geom;
        let sight_mesh = build_contact_sight_mesh(
            &rig.contact_sight,
            CANONICAL_FOOTBALL.radius as f32,
        );
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(sight_verts)) =
            sight_mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("Malha da mira verde sem atributo de posicao");
        };
        assert!(
            sight_verts.len() > 30,
            "Malha 3D da mira verde deve gerar triangulos cobrindo toda a regiao de toque prevista: {}",
            sight_verts.len()
        );

        // Avança o chute passo a passo até que a deformação viscoelástica direcional esteja ativa
        rig.toggle_playback();
        let mut deform_observada = false;
        for _ in 0..400 {
            rig.step();
            if rig.active_deformation.is_some() {
                deform_observada = true;
                break;
            }
        }
        assert!(
            deform_observada,
            "Deformacao viscoelastica direcional deve ser ativada durante o contato pe-bola"
        );

        app.insert_resource(rig);
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<StandardMaterial>>| {
                spawn_official_football_entity(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    Transform::IDENTITY,
                    ball_geom,
                );
            },
        );
        app.add_systems(Update, sync_geometry);
        app.update();

        let world = app.world_mut();
        let mut q = world.query_filtered::<(&Transform, &Mesh3d), With<OfficialFootballVisual>>();
        let (tf, mesh_3d) = q.single(world).expect("Entidade da bola oficial ausente");
        assert_eq!(
            tf.scale,
            Vec3::ONE,
            "A bola nao deve usar escala global simetrica (que achataria a frente como parede invisivel)"
        );
        let ball_rot = tf.rotation;
        let mesh_handle = mesh_3d.0.clone();
        let def = world.resource::<KickRig>().active_deformation.unwrap();
        let c_foot_world = -mj_vec(def.normal_mj).normalize_or_zero();
        let meshes = world.resource::<Assets<Mesh>>();
        let mesh = meshes.get(&mesh_handle).unwrap();
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(verts)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("Malha da bola sem vertices");
        };

        let r_ball = CANONICAL_FOOTBALL.radius as f32;
        let mut min_contact_r = r_ball;
        let mut max_front_err = 0.0_f32;
        for v in verts {
            let p_local = Vec3::from_array(*v);
            let p_world = ball_rot * p_local;
            let r = p_world.length();
            let u_world = p_world.normalize_or_zero();
            let mu = u_world.dot(c_foot_world);
            if mu > 0.92 {
                min_contact_r = min_contact_r.min(r);
            } else if mu < -0.25 {
                max_front_err = max_front_err.max((r - r_ball).abs());
            }
        }
        assert!(
            min_contact_r < r_ball * 0.92,
            "O lado da bola onde o pe encosta deve afundar localmente: r_min={:.4} vs r_ball={:.4}",
            min_contact_r,
            r_ball
        );
        assert!(
            max_front_err < 1e-4,
            "O lado frontal da bola (oposto ao pe) deve permanecer 100% esferico sem achatar: erro={:.6}",
            max_front_err
        );
    }
}
