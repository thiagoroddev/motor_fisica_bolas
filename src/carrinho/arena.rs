//! Arena do modo carrinho: quadra de futsal 40×20 m dentro de uma sala 44×24×8 m, gols 3×2×1 m.
//!
//! Eixo X ao longo da quadra (gols em x = ±20 m), Z na largura, Y para cima.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::{prelude::*, render::render_resource::Face};

use crate::physics::{
    body_contact::{ContactBody, RoundedBox, SURFACE_GOAL_POST},
    math::{DQuat, DVec3},
    rc_car::{ArenaBounds, RoundObstacle},
};

pub const COURT_LENGTH_M: f64 = 40.0;
pub const COURT_WIDTH_M: f64 = 20.0;
pub const ARENA_LENGTH_M: f64 = 44.0;
pub const ARENA_WIDTH_M: f64 = 24.0;
pub const ARENA_HEIGHT_M: f64 = 8.0;
pub const GOAL_WIDTH_M: f64 = 3.0;
pub const GOAL_HEIGHT_M: f64 = 2.0;
pub const GOAL_DEPTH_M: f64 = 1.0;
/// Diâmetro das traves e do travessão, redondos (a IFAB permite seção redonda).
pub const POST_THICKNESS_M: f64 = 0.08;
const CENTER_CIRCLE_RADIUS_M: f32 = 3.0;
const PENALTY_AREA_RADIUS_M: f32 = 6.0;

pub const ARENA_BOUNDS: ArenaBounds = ArenaBounds {
    half_x: ARENA_LENGTH_M * 0.5,
    half_z: ARENA_WIDTH_M * 0.5,
};

/// Centro das traves no plano do piso, por gol: a face de dentro fica na boca de 3 m.
const fn post_center(side: f64, z_sign: f64) -> (f64, f64) {
    (
        side * (COURT_LENGTH_M * 0.5 + POST_THICKNESS_M * 0.5),
        z_sign * (GOAL_WIDTH_M + POST_THICKNESS_M) * 0.5,
    )
}

/// As quatro traves vistas de cima, para o choque do carrinho.
pub const POST_OBSTACLES: [RoundObstacle; 4] = {
    let centers = [post_center(-1.0, -1.0), post_center(-1.0, 1.0), post_center(1.0, -1.0), post_center(1.0, 1.0)];
    let mut obstacles = [RoundObstacle { x: 0.0, z: 0.0, radius: POST_THICKNESS_M * 0.5 }; 4];
    let mut i = 0;
    while i < 4 {
        obstacles[i].x = centers[i].0;
        obstacles[i].z = centers[i].1;
        i += 1;
    }
    obstacles
};

/// Os dois gols como corpos fixos que a bola toca: duas traves e o travessão, cápsulas de 8 cm.
pub fn goal_bodies() -> [ContactBody; 2] {
    let r = POST_THICKNESS_M * 0.5;
    let post_height = GOAL_HEIGHT_M + POST_THICKNESS_M;
    let post = |z: f64| RoundedBox {
        name: "trave",
        center: DVec3::new(0.0, post_height * 0.5, z),
        rotation: DQuat::IDENTITY,
        half_extents: DVec3::new(0.0, post_height * 0.5 - r, 0.0),
        rounding: r,
        material: SURFACE_GOAL_POST,
    };
    let crossbar = RoundedBox {
        name: "travessao",
        center: DVec3::new(0.0, GOAL_HEIGHT_M + r, 0.0),
        rotation: DQuat::IDENTITY,
        half_extents: DVec3::new(0.0, 0.0, GOAL_WIDTH_M * 0.5 + POST_THICKNESS_M - r),
        rounding: r,
        material: SURFACE_GOAL_POST,
    };
    [-1.0, 1.0].map(|side| {
        let (x, z) = post_center(side, 1.0);
        ContactBody::fixed(x, 0.0, 0.0, &[post(-z), post(z), crossbar])
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalSide {
    /// Gol em x = -20 m.
    West,
    /// Gol em x = +20 m.
    East,
}

impl GoalSide {
    pub fn label(self) -> &'static str {
        match self {
            GoalSide::West => "OESTE",
            GoalSide::East => "LESTE",
        }
    }
}

/// Gol: a bola inteira passou da linha de gol, entre as traves, abaixo do travessão e antes do
/// fundo da rede.
pub fn goal_scored(ball_center: DVec3, ball_radius: f64) -> Option<GoalSide> {
    let goal_line = COURT_LENGTH_M * 0.5;
    let beyond_line = ball_center.x.abs() - ball_radius >= goal_line;
    let inside_depth = ball_center.x.abs() <= goal_line + GOAL_DEPTH_M;
    let between_posts = ball_center.z.abs() + ball_radius <= GOAL_WIDTH_M * 0.5;
    let under_crossbar = ball_center.y + ball_radius <= GOAL_HEIGHT_M;
    if !(beyond_line && inside_depth && between_posts && under_crossbar) {
        return None;
    }
    Some(if ball_center.x > 0.0 { GoalSide::East } else { GoalSide::West })
}

/// Segmentos das linhas da quadra, calculados uma vez e desenhados por gizmos.
#[derive(Resource)]
pub struct CourtLines(Vec<[Vec3; 2]>);

fn arc(center: Vec3, radius: f32, from: f32, to: f32, segments: usize, out: &mut Vec<[Vec3; 2]>) {
    let point = |a: f32| center + Vec3::new(a.cos() * radius, 0.0, a.sin() * radius);
    for i in 0..segments {
        let a0 = from + (to - from) * i as f32 / segments as f32;
        let a1 = from + (to - from) * (i + 1) as f32 / segments as f32;
        out.push([point(a0), point(a1)]);
    }
}

fn court_lines() -> Vec<[Vec3; 2]> {
    let y = 0.004;
    let (hl, hw) = ((COURT_LENGTH_M * 0.5) as f32, (COURT_WIDTH_M * 0.5) as f32);
    let corners = [
        Vec3::new(-hl, y, -hw),
        Vec3::new(hl, y, -hw),
        Vec3::new(hl, y, hw),
        Vec3::new(-hl, y, hw),
    ];
    let mut lines: Vec<[Vec3; 2]> = (0..4).map(|i| [corners[i], corners[(i + 1) % 4]]).collect();
    lines.push([Vec3::new(0.0, y, -hw), Vec3::new(0.0, y, hw)]);
    arc(Vec3::new(0.0, y, 0.0), CENTER_CIRCLE_RADIUS_M, 0.0, 2.0 * PI, 48, &mut lines);

    // Área de pênalti do futsal: quartos de círculo de 6 m centrados nas traves, unidos por uma
    // reta paralela à linha de gol.
    let post_z = (GOAL_WIDTH_M * 0.5) as f32;
    let r = PENALTY_AREA_RADIUS_M;
    for side in [-1.0_f32, 1.0] {
        let goal_x = side * hl;
        let inward = -side;
        let (near, far) = (Vec3::new(goal_x, y, post_z), Vec3::new(goal_x, y, -post_z));
        // Ângulo 0 aponta para +X; o arco vai da linha de gol até a frente da trave.
        let (start, end) = if side > 0.0 { (FRAC_PI_2, PI) } else { (FRAC_PI_2, 0.0) };
        arc(near, r, start, end, 16, &mut lines);
        arc(far, r, -start, -end, 16, &mut lines);
        let front_x = goal_x + inward * r;
        lines.push([Vec3::new(front_x, y, post_z), Vec3::new(front_x, y, -post_z)]);
    }
    lines
}

pub fn draw_court_lines(mut gizmos: Gizmos, lines: Res<CourtLines>) {
    let white = Color::srgba(0.95, 0.95, 0.95, 0.9);
    // As arestas da sala vêm de `draw_room_and_trajectory_gizmos`, do simulador principal.
    for [a, b] in &lines.0 {
        gizmos.line(*a, *b, white);
    }
}

/// Piso, quadra e gols. Traves e travessão têm a forma dos colisores de `goal_bodies`; a rede é só
/// visual.
pub fn spawn_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(CourtLines(court_lines()));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(ARENA_LENGTH_M as f32, ARENA_WIDTH_M as f32))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.22, 0.16),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::default(),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(COURT_LENGTH_M as f32, COURT_WIDTH_M as f32))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.43, 0.26),
            perceptual_roughness: 0.55,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.002, 0.0),
    ));

    let frame = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.96, 0.96),
        perceptual_roughness: 0.4,
        ..default()
    });
    let net = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.95, 0.95, 0.22),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None::<Face>,
        perceptual_roughness: 1.0,
        ..default()
    });
    let (t, w, h, d) = (
        POST_THICKNESS_M as f32,
        GOAL_WIDTH_M as f32,
        GOAL_HEIGHT_M as f32,
        GOAL_DEPTH_M as f32,
    );
    let post = meshes.add(Cylinder::new(t * 0.5, h + t));
    let crossbar = meshes.add(Cylinder::new(t * 0.5, w + 2.0 * t));
    let back_net = meshes.add(Rectangle::new(w, h));
    let side_net = meshes.add(Rectangle::new(d, h));
    let top_net = meshes.add(Rectangle::new(d, w));
    for side in [-1.0_f32, 1.0] {
        let line_x = side * (COURT_LENGTH_M * 0.5) as f32 + side * t * 0.5;
        for z in [-(w + t) * 0.5, (w + t) * 0.5] {
            commands.spawn((
                Mesh3d(post.clone()),
                MeshMaterial3d(frame.clone()),
                Transform::from_xyz(line_x, (h + t) * 0.5, z),
            ));
        }
        commands.spawn((
            Mesh3d(crossbar.clone()),
            MeshMaterial3d(frame.clone()),
            Transform::from_xyz(line_x, h + t * 0.5, 0.0).with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
        ));
        let back_x = side * ((COURT_LENGTH_M * 0.5) as f32 + d);
        commands.spawn((
            Mesh3d(back_net.clone()),
            MeshMaterial3d(net.clone()),
            Transform::from_xyz(back_x, h * 0.5, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        ));
        let mid_x = side * ((COURT_LENGTH_M * 0.5) as f32 + d * 0.5);
        for z in [-w * 0.5, w * 0.5] {
            commands.spawn((
                Mesh3d(side_net.clone()),
                MeshMaterial3d(net.clone()),
                Transform::from_xyz(mid_x, h * 0.5, z),
            ));
        }
        commands.spawn((
            Mesh3d(top_net.clone()),
            MeshMaterial3d(net.clone()),
            Transform::from_xyz(mid_x, h, 0.0).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::{
        GOAL_DEPTH_M, GOAL_HEIGHT_M, GOAL_WIDTH_M, GoalSide, POST_OBSTACLES, POST_THICKNESS_M, goal_bodies,
        goal_scored,
    };
    use crate::physics::math::DVec3;

    const R: f64 = 0.1;

    #[test]
    fn bola_inteira_dentro_da_boca_e_gol_do_lado_certo() {
        assert_eq!(goal_scored(DVec3::new(20.3, 0.5, 0.0), R), Some(GoalSide::East));
        assert_eq!(goal_scored(DVec3::new(-20.3, 0.5, 0.0), R), Some(GoalSide::West));
    }

    #[test]
    fn bola_sobre_a_linha_ainda_nao_e_gol() {
        assert_eq!(goal_scored(DVec3::new(20.05, 0.5, 0.0), R), None);
    }

    #[test]
    fn fora_das_traves_acima_do_travessao_ou_atras_da_rede_nao_e_gol() {
        let z_fora = GOAL_WIDTH_M * 0.5 - R + 0.01;
        assert_eq!(goal_scored(DVec3::new(20.3, 0.5, z_fora), R), None);
        assert_eq!(goal_scored(DVec3::new(20.3, GOAL_HEIGHT_M - R + 0.01, 0.0), R), None);
        assert_eq!(goal_scored(DVec3::new(20.0 + GOAL_DEPTH_M + 0.01, 0.5, 0.0), R), None);
    }

    #[test]
    fn bola_no_meio_da_quadra_nao_e_gol() {
        assert_eq!(goal_scored(DVec3::new(0.0, R, 0.0), R), None);
    }

    /// Colisores e obstáculos no mesmo lugar do visual: face de dentro das traves na boca de 3 m,
    /// face de baixo do travessão a 2 m.
    #[test]
    fn colisores_da_baliza_batem_com_a_boca_do_gol() {
        let [oeste, leste] = goal_bodies();
        for gol in [&oeste, &leste] {
            let trave = &gol.shapes[1].geometry;
            let dentro = gol.hit(trave, DVec3::new(gol.x, 1.0, 0.0), 0.0);
            assert!((dentro.point.z - GOAL_WIDTH_M * 0.5).abs() < 1e-12, "face de dentro em z = {}", dentro.point.z);
            let travessao = &gol.shapes[2].geometry;
            let baixo = gol.hit(travessao, DVec3::new(gol.x, 1.0, 0.0), 0.0);
            assert!((baixo.point.y - GOAL_HEIGHT_M).abs() < 1e-12, "face de baixo em y = {}", baixo.point.y);
        }
        for obstaculo in POST_OBSTACLES {
            assert!((obstaculo.z.abs() - (GOAL_WIDTH_M + POST_THICKNESS_M) * 0.5).abs() < 1e-12);
            assert!((obstaculo.x.abs() - 20.0 - POST_THICKNESS_M * 0.5).abs() < 1e-12);
        }
    }
}
