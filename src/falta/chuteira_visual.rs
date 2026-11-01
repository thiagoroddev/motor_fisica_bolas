//! Visual 3D das partes anatômicas da chuteira e sincronização com a física (TASK-RF-007).
//!
//! Instancia as malhas 3D correspondentes às 5 regiões funcionais da chuteira
//! (peito do pé, chapa interna, trivela lateral, bico e sola) com materiais e cores
//! específicos para cada zona biomecânica.
//! A raiz visual acompanha o `ContactBody` no passo a 240 Hz e cada parte segue a rotação do tornozelo.

use bevy::prelude::*;

use crate::physics::{
    body_contact::RoundedBox,
    chuteira::{build_chuteira_shapes, BootRegion, ChuteiraConfig},
    math::DQuat,
};

/// Componente que identifica uma parte funcional visual da chuteira.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChuteiraVisualPart {
    pub region: BootRegion,
}

/// Entidade raiz que sincroniza a posição e guinada global da chuteira.
#[derive(Component)]
pub struct ChuteiraRootVisual;

/// Converte um `DQuat` de f64 da física para o `Quat` do Bevy.
pub fn to_quat(q: DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

/// Material visual característico de cada região anatômica da chuteira.
pub fn boot_region_material(region: BootRegion) -> StandardMaterial {
    match region {
        BootRegion::Instep => StandardMaterial {
            base_color: Color::srgb(0.85, 0.15, 0.15), // Vermelho vivo esportivo no peito
            perceptual_roughness: 0.35,
            metallic: 0.10,
            reflectance: 0.50,
            ..default()
        },
        BootRegion::Inside => StandardMaterial {
            base_color: Color::srgb(0.95, 0.95, 0.95), // Branco texturizado na chapa
            perceptual_roughness: 0.45,
            metallic: 0.05,
            reflectance: 0.40,
            ..default()
        },
        BootRegion::Outside => StandardMaterial {
            base_color: Color::srgb(0.15, 0.45, 0.85), // Azul elétrico nas aletas de trivela
            perceptual_roughness: 0.40,
            metallic: 0.10,
            reflectance: 0.45,
            ..default()
        },
        BootRegion::Toe => StandardMaterial {
            base_color: Color::srgb(0.20, 0.20, 0.22), // Preto / grafite reforçado na biqueira
            perceptual_roughness: 0.65,
            metallic: 0.05,
            reflectance: 0.30,
            ..default()
        },
        BootRegion::Sole => StandardMaterial {
            base_color: Color::srgb(0.08, 0.08, 0.10), // Placa rígida com travas escuras
            perceptual_roughness: 0.30,
            metallic: 0.25,
            reflectance: 0.60,
            ..default()
        },
    }
}

/// Converte uma forma [`RoundedBox`] da física em malha Bevy [`Cuboid`].
pub fn shape_to_mesh(shape: &RoundedBox) -> Mesh {
    let h = shape.half_extents;
    let r = shape.rounding;
    let sx = (2.0 * h.x + 2.0 * r) as f32;
    let sy = (2.0 * h.y + 2.0 * r) as f32;
    let sz = (2.0 * h.z + 2.0 * r) as f32;
    Cuboid::new(sx, sy, sz).into()
}

/// Spawna a entidade raiz da chuteira com suas 5 partes funcionais filhas.
pub fn spawn_chuteira_visual(
    commands: &mut Commands,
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
            Visibility::default(),
        ))
        .id();

    for (i, region) in BootRegion::ALL.iter().enumerate() {
        let shape = &shapes[i];
        let mesh = shape_to_mesh(shape);
        let mat = boot_region_material(*region);
        let local_pos = Vec3::new(
            shape.center.x as f32,
            shape.center.y as f32,
            shape.center.z as f32,
        );
        let local_rot = to_quat(shape.rotation);

        let child = commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.add(mat)),
                Transform::from_translation(local_pos).with_rotation(local_rot),
                ChuteiraVisualPart { region: *region },
            ))
            .id();
        commands.entity(root).add_child(child);
    }

    root
}

/// Sincroniza a posição e orientação da raiz da chuteira e as formas locais das partes filhas.
pub fn sync_chuteira_visual(
    mut q_root: Query<&mut Transform, With<ChuteiraRootVisual>>,
    mut q_parts: Query<(&ChuteiraVisualPart, &mut Transform), Without<ChuteiraRootVisual>>,
    falta_state: Res<super::FaltaState>,
) {
    if let Ok(mut root_tf) = q_root.single_mut() {
        root_tf.translation.x = falta_state.boot_body.x as f32;
        root_tf.translation.y = falta_state.boot_config.height_offset_m as f32;
        root_tf.translation.z = falta_state.boot_body.z as f32;
        root_tf.rotation = Quat::from_rotation_y(falta_state.boot_body.yaw as f32);
    }

    let shapes = build_chuteira_shapes(&falta_state.boot_config);
    for (part, mut tf) in q_parts.iter_mut() {
        let idx = match part.region {
            BootRegion::Instep => 0,
            BootRegion::Inside => 1,
            BootRegion::Outside => 2,
            BootRegion::Toe => 3,
            BootRegion::Sole => 4,
        };
        let shape = &shapes[idx];
        tf.translation = Vec3::new(
            shape.center.x as f32,
            shape.center.y as f32,
            shape.center.z as f32,
        );
        tf.rotation = to_quat(shape.rotation);
    }
}
