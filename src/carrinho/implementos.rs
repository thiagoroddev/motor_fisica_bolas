//! Visual dos implementos (TASK-RF-004): as peças são filhas do carrinho e seguem a cinemática
//! direta com as juntas interpoladas entre os dois últimos passos fixos. Só o implemento escolhido
//! aparece; as faces de impacto têm a cor do material da tecla N.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use super::{CartMode, CartVisual};
use crate::physics::{
    body_contact::RoundedBox,
    implements::{Implement, ImplementKind},
    math::DQuat,
};

#[derive(Component)]
pub struct ImplementPartVisual {
    kind: ImplementKind,
    part: usize,
    strikes: bool,
    /// Gira a malha do Bevy (cápsula em y) para o eixo da forma
    mesh_rotation: Quat,
}

/// Cor e brilho das faces de impacto por material, na ordem de `PLATE_MATERIALS`.
pub fn strike_look(material_index: usize) -> StandardMaterial {
    let (color, metallic, roughness) = match material_index {
        0 => (Color::srgb(0.86, 0.86, 0.80), 0.0, 0.45),
        1 => (Color::srgb(0.07, 0.07, 0.07), 0.0, 0.95),
        2 => (Color::srgb(0.55, 0.36, 0.18), 0.0, 0.75),
        _ => (Color::srgb(0.72, 0.74, 0.77), 0.9, 0.30),
    };
    StandardMaterial {
        base_color: color,
        metallic,
        perceptual_roughness: roughness,
        ..default()
    }
}

/// Peças de estrutura (cilindro, haste, base): amarelo de máquina.
fn frame_look() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.93, 0.70, 0.10),
        perceptual_roughness: 0.5,
        ..default()
    }
}

/// Malha de uma caixa arredondada: cápsula quando só um semieixo não é zero (lança, braço, haste),
/// esfera quando nenhum é, e caixa nos demais casos.
fn part_mesh(shape: &RoundedBox) -> (Mesh, Quat) {
    let h = shape.half_extents;
    let r = shape.rounding as f32;
    let axes = [h.x, h.y, h.z].iter().filter(|v| **v > 0.0).count();
    match axes {
        0 => (Sphere::new(r).into(), Quat::IDENTITY),
        1 => {
            let (half, rotation) = if h.x > 0.0 {
                (h.x, Quat::from_rotation_z(FRAC_PI_2))
            } else if h.y > 0.0 {
                (h.y, Quat::IDENTITY)
            } else {
                (h.z, Quat::from_rotation_x(FRAC_PI_2))
            };
            (Capsule3d::new(r, 2.0 * half as f32).into(), rotation)
        }
        _ => (
            Cuboid::new(2.0 * h.x as f32 + 2.0 * r, 2.0 * h.y as f32 + 2.0 * r, 2.0 * h.z as f32 + 2.0 * r).into(),
            Quat::IDENTITY,
        ),
    }
}

fn to_quat(q: DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

/// Cria as peças dos quatro implementos como filhas do carrinho, escondidas.
pub fn spawn_visuals(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mode: Res<CartMode>,
    car: Query<Entity, With<CartVisual>>,
) {
    let Ok(car) = car.single() else {
        return;
    };
    for kind in ImplementKind::ALL {
        for (part, piece) in Implement::new(kind).parts.iter().enumerate() {
            let (mesh, mesh_rotation) = part_mesh(&piece.shape);
            let look = if piece.strikes { strike_look(mode.material_index) } else { frame_look() };
            commands.spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(materials.add(look)),
                Transform::default(),
                Visibility::Hidden,
                ImplementPartVisual {
                    kind,
                    part,
                    strikes: piece.strikes,
                    mesh_rotation,
                },
                ChildOf(car),
            ));
        }
    }
}

/// Mostra só o implemento escolhido, na pose interpolada, com a cor do material das faces.
pub fn update_visuals(
    time: Res<Time<Fixed>>,
    mode: Res<CartMode>,
    mut shown_material: Local<Option<usize>>,
    mut parts: Query<(&ImplementPartVisual, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let shapes = mode.implement.shapes_at(time.overstep_fraction_f64(), mode.strike_material());
    let recolor = *shown_material != Some(mode.material_index);
    *shown_material = Some(mode.material_index);
    for (part, mut transform, mut visibility, material) in &mut parts {
        let active = part.kind == mode.implement.kind;
        visibility.set_if_neq(if active { Visibility::Inherited } else { Visibility::Hidden });
        if let (true, Some(shape)) = (active, shapes.get(part.part)) {
            transform.translation = Vec3::new(shape.center.x as f32, shape.center.y as f32, shape.center.z as f32);
            transform.rotation = to_quat(shape.rotation) * part.mesh_rotation;
        }
        if recolor
            && part.strikes
            && let Some(mut look) = materials.get_mut(&material.0)
        {
            *look = strike_look(mode.material_index);
        }
    }
}
