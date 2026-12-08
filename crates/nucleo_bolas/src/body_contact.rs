//! Corpos rígidos que a bola toca (TASK-RF-003): o carrinho com a placa à frente e as traves.
//!
//! Uma primitiva só, a caixa arredondada: caixa orientada no corpo, encolhida em `half_extents` e
//! varrida por uma esfera de raio `rounding`. Com dois semieixos zerados ela é a cápsula da trave.
//! Uma forma pode ter movimento próprio em relação ao corpo (as peças dos implementos, TASK-RF-004):
//! esse movimento entra na velocidade do ponto de contato e o atuador que o impõe registra trabalho.
//! Os corpos andam no plano do piso (x, z e guinada), como o carrinho, e a parte vertical da
//! reação vai para o piso. Referencial do corpo igual ao do carrinho: x para a frente, y para cima
//! e z para a direita; a guinada gira em torno de y como `Quat::from_rotation_y`.
//!
//! O contato em si (mola, retorno, atrito e reação) vive no laço de micro-passos de
//! `solver::step_ball_with_bodies`; aqui ficam a forma, o estado e a geometria.

use super::math::{det, DQuat, DVec3};
use super::solver::SurfaceMaterial;

/// Folga do teste de alcance: abaixo disso o corpo já entra na janela de micro-passos (m).
const REACH_MARGIN_M: f64 = 1e-4;

// Coeficientes bola–objeto sem medição publicada (pesquisa 5.1, base compartilhada do futebol de
// campo): hipóteses a calibrar, como os parâmetros do carrinho. Os materiais rígidos devolvem
// quase toda a energia da própria bola; a borracha absorve parte e prende mais.

pub const SURFACE_ABS_PLASTIC: SurfaceMaterial = SurfaceMaterial {
    name: "ABS",
    cor_retention: 0.95,
    mu_static: 0.45,
    mu_kinetic: 0.35,
    tangential_retention: 0.90,
    rolling_resistance_mult: 1.00,
};

pub const SURFACE_RUBBER: SurfaceMaterial = SurfaceMaterial {
    name: "borracha",
    cor_retention: 0.80,
    mu_static: 1.00,
    mu_kinetic: 0.85,
    tangential_retention: 0.70,
    rolling_resistance_mult: 1.00,
};

pub const SURFACE_WOOD: SurfaceMaterial = SurfaceMaterial {
    name: "madeira",
    cor_retention: 0.92,
    mu_static: 0.55,
    mu_kinetic: 0.42,
    tangential_retention: 0.85,
    rolling_resistance_mult: 1.00,
};

pub const SURFACE_STEEL: SurfaceMaterial = SurfaceMaterial {
    name: "aco",
    cor_retention: 1.00,
    mu_static: 0.35,
    mu_kinetic: 0.25,
    tangential_retention: 1.00,
    rolling_resistance_mult: 1.00,
};

/// Trave de alumínio pintado.
pub const SURFACE_GOAL_POST: SurfaceMaterial = SurfaceMaterial {
    name: "trave",
    cor_retention: 1.00,
    mu_static: 0.40,
    mu_kinetic: 0.30,
    tangential_retention: 1.00,
    rolling_resistance_mult: 1.00,
};

/// Materiais da placa, na ordem da tecla N do modo carrinho.
pub const PLATE_MATERIALS: [SurfaceMaterial; 4] =
    [SURFACE_ABS_PLASTIC, SURFACE_RUBBER, SURFACE_WOOD, SURFACE_STEEL];

/// Caixa arredondada no referencial do corpo.
#[derive(Debug, Clone, Copy)]
pub struct RoundedBox {
    /// Nome para o HUD ("placa", "chassi", "trave", "travessao")
    pub name: &'static str,
    /// Centro em relação à origem do corpo (m)
    pub center: DVec3,
    /// Orientação dos eixos da caixa no referencial do corpo
    pub rotation: DQuat,
    /// Semieixos da caixa interna, antes do arredondamento (m)
    pub half_extents: DVec3,
    /// Raio da esfera que varre a caixa (m)
    pub rounding: f64,
    pub material: SurfaceMaterial,
}

/// Toque de uma bola numa caixa arredondada, tudo no referencial do corpo que carrega a forma:
/// `ball_local` é o centro da bola nesse referencial. Devolve a normal da forma para a bola, a
/// penetração (positiva em contato) e o ponto da superfície sob a bola. Geometria pura, usada pelo
/// corpo plano do carrinho e pelos rotores 3D do globo (TASK-RF-029).
pub fn rounded_box_hit(shape: &RoundedBox, ball_local: DVec3, ball_radius: f64) -> (DVec3, f64, DVec3) {
    let local = shape.rotation.conjugate().mul_vec3(ball_local - shape.center);
    let h = shape.half_extents;
    let closest = DVec3::new(
        local.x.clamp(-h.x, h.x),
        local.y.clamp(-h.y, h.y),
        local.z.clamp(-h.z, h.z),
    );
    let offset = local - closest;
    let dist = offset.length();
    let (normal_local, surface_dist) = if dist > 1e-12 {
        (offset * (1.0 / dist), dist)
    } else {
        // Centro da bola dentro da caixa interna: sai pela face mais próxima.
        let gaps = [h.x - local.x.abs(), h.y - local.y.abs(), h.z - local.z.abs()];
        let axis = (0..3).min_by(|&a, &b| gaps[a].total_cmp(&gaps[b])).unwrap_or(0);
        let side = |c: f64| if c < 0.0 { -1.0 } else { 1.0 };
        let normal = match axis {
            0 => DVec3::new(side(local.x), 0.0, 0.0),
            1 => DVec3::new(0.0, side(local.y), 0.0),
            _ => DVec3::new(0.0, 0.0, side(local.z)),
        };
        (normal, -gaps[axis])
    };
    (
        shape.rotation.mul_vec3(normal_local),
        ball_radius + shape.rounding - surface_dist,
        shape.center + shape.rotation.mul_vec3(closest + normal_local * shape.rounding),
    )
}

/// Onde a bola encosta numa forma.
#[derive(Debug, Clone, Copy)]
pub struct ShapeHit {
    /// Normal da superfície do corpo, apontando para a bola
    pub normal: DVec3,
    /// Penetração da bola na forma (m); positiva em contato
    pub depth: f64,
    /// Ponto da superfície do corpo sob a bola, no mundo
    pub point: DVec3,
}

/// Movimento de uma forma em relação ao corpo, no referencial dele: o ponto `p` da forma anda a
/// `linear + angular × p`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ShapeMotion {
    pub linear: DVec3,
    pub angular: DVec3,
}

/// Estado do contato contínuo da bola com uma forma.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShapeContact {
    /// Cronômetro acumulado deste contato (segundos)
    pub timer: f64,
    /// Velocidade normal relativa de entrada (m/s)
    pub approach_speed: f64,
    /// Amassamento máximo atingido neste contato (m)
    pub max_delta: f64,
    /// Pico de aceleração de retorno (em múltiplos de G)
    pub peak_accel_g: f64,
    /// Atrito do primeiro meio micro-passo, reaproveitado no segundo (Velocity-Verlet)
    pub f_tangent: DVec3,
    /// Impulso que o corpo recebeu neste contato (N·s)
    pub impulse_on_body: DVec3,
    /// Trabalho do atuador que move a forma, neste contato (J)
    pub actuator_work: f64,
    /// Velocidade relativa (bola menos corpo) e normal no primeiro micro-passo, para a telemetria
    pub relative_velocity_in: DVec3,
    pub normal_in: DVec3,
}

/// Uma forma do corpo e o contato da bola com ela.
#[derive(Debug, Clone, Copy)]
pub struct BodyShape {
    pub geometry: RoundedBox,
    pub motion: ShapeMotion,
    pub contact: Option<ShapeContact>,
}

/// Último impacto da bola com um corpo, para o HUD do modo carrinho.
#[derive(Debug, Clone, Copy)]
pub struct BodyImpact {
    pub shape: &'static str,
    /// Ângulo entre a normal e a velocidade com que bola e corpo se aproximaram (0 = de frente);
    /// com a bola parada, é o ângulo da velocidade do objeto
    pub incidence_deg: f64,
    pub relative_speed: f64,
    pub approach_speed: f64,
    pub duration_s: f64,
    pub max_compression_m: f64,
    pub ball_exit_speed: f64,
    pub ball_exit_spin_rpm: f64,
    /// Impulso que o corpo recebeu (N·s)
    pub impulse_on_body: DVec3,
    /// Variação de velocidade do corpo no plano (m/s); zero num corpo fixo
    pub body_delta_v: f64,
    /// Trabalho do atuador da forma durante o contato (J); zero numa forma parada no corpo
    pub actuator_work_j: f64,
}

/// Corpo rígido no plano do piso. `inv_mass` e `inv_yaw_inertia` zerados fazem um corpo fixo.
#[derive(Debug, Clone)]
pub struct ContactBody {
    pub shapes: Vec<BodyShape>,
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    /// Velocidade do centro de massa; `y` fica sempre zero
    pub vel: DVec3,
    pub yaw_rate: f64,
    pub inv_mass: f64,
    pub inv_yaw_inertia: f64,
    /// A bola tocou o corpo desde o último `begin_step`
    pub touched: bool,
}

/// Gira `v` em torno de y pela guinada, do referencial do corpo para o do mundo.
fn rotate_y(v: DVec3, yaw: f64) -> DVec3 {
    let (s, c) = det::sin_cos(yaw);
    DVec3::new(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
}

impl ContactBody {
    pub fn fixed(x: f64, z: f64, yaw: f64, shapes: &[RoundedBox]) -> Self {
        Self {
            shapes: shapes
                .iter()
                .map(|&geometry| BodyShape { geometry, motion: ShapeMotion::default(), contact: None })
                .collect(),
            x,
            z,
            yaw,
            vel: DVec3::ZERO,
            yaw_rate: 0.0,
            inv_mass: 0.0,
            inv_yaw_inertia: 0.0,
            touched: false,
        }
    }

    pub fn dynamic(x: f64, z: f64, yaw: f64, mass: f64, yaw_inertia: f64, shapes: &[RoundedBox]) -> Self {
        Self {
            inv_mass: 1.0 / mass,
            inv_yaw_inertia: 1.0 / yaw_inertia,
            ..Self::fixed(x, z, yaw, shapes)
        }
    }

    pub fn origin(&self) -> DVec3 {
        DVec3::new(self.x, 0.0, self.z)
    }

    pub fn to_world(&self, local: DVec3) -> DVec3 {
        self.origin() + rotate_y(local, self.yaw)
    }

    pub fn to_local(&self, world: DVec3) -> DVec3 {
        rotate_y(world - self.origin(), -self.yaw)
    }

    /// Velocidade de um ponto do corpo, no mundo.
    pub fn point_velocity(&self, world_point: DVec3) -> DVec3 {
        let r = world_point - self.origin();
        self.vel + DVec3::new(self.yaw_rate * r.z, 0.0, -self.yaw_rate * r.x)
    }

    /// Velocidade, no mundo, que o atuador da forma imprime ao ponto dela em relação ao corpo.
    pub fn actuated_velocity(&self, shape: &BodyShape, world_point: DVec3) -> DVec3 {
        let p = self.to_local(world_point);
        rotate_y(shape.motion.linear + shape.motion.angular.cross(p), self.yaw)
    }

    /// Velocidade de um ponto da forma no mundo: o corpo mais o movimento próprio da forma.
    pub fn shape_point_velocity(&self, shape: &BodyShape, world_point: DVec3) -> DVec3 {
        self.point_velocity(world_point) + self.actuated_velocity(shape, world_point)
    }

    /// Massa inversa que o corpo opõe a um impulso na direção `dir` aplicado em `world_point`.
    pub fn inverse_mass_along(&self, dir: DVec3, world_point: DVec3) -> f64 {
        let r = world_point - self.origin();
        let torque_arm = r.z * dir.x - r.x * dir.z;
        self.inv_mass * (dir.x * dir.x + dir.z * dir.z) + self.inv_yaw_inertia * torque_arm * torque_arm
    }

    /// Aplica um impulso em `world_point`: só a parte no plano mexe no corpo.
    pub fn apply_impulse(&mut self, impulse: DVec3, world_point: DVec3) {
        let r = world_point - self.origin();
        self.vel.x += impulse.x * self.inv_mass;
        self.vel.z += impulse.z * self.inv_mass;
        self.yaw_rate += (r.z * impulse.x - r.x * impulse.z) * self.inv_yaw_inertia;
    }

    /// Onde uma bola de centro `ball_center` e raio `ball_radius` encosta na forma.
    pub fn hit(&self, shape: &RoundedBox, ball_center: DVec3, ball_radius: f64) -> ShapeHit {
        let (normal, depth, point) = rounded_box_hit(shape, self.to_local(ball_center), ball_radius);
        ShapeHit {
            normal: rotate_y(normal, self.yaw),
            depth,
            point: self.to_world(point),
        }
    }

    /// Maior distância, no plano, de um ponto do corpo até a origem (m).
    fn reach_radius(&self) -> f64 {
        self.shapes
            .iter()
            .map(|s| {
                let g = &s.geometry;
                det::hypot(g.center.x, g.center.z) + det::hypot(g.half_extents.x, g.half_extents.z) + g.rounding
            })
            .fold(0.0, f64::max)
    }

    /// Maior velocidade que o movimento próprio dá a um ponto das formas (m/s).
    fn max_actuated_speed(&self) -> f64 {
        self.shapes
            .iter()
            .map(|s| {
                let g = &s.geometry;
                let reach = g.half_extents.length() + g.rounding;
                (s.motion.linear + s.motion.angular.cross(g.center)).length() + s.motion.angular.length() * reach
            })
            .fold(0.0, f64::max)
    }

    pub fn in_contact(&self) -> bool {
        self.shapes.iter().any(|s| s.contact.is_some())
    }

    /// As formas com movimento próprio andam `dt` em relação ao corpo.
    pub fn advance_shapes(&mut self, dt: f64) {
        for shape in &mut self.shapes {
            let ShapeMotion { linear, angular } = shape.motion;
            if linear == DVec3::ZERO && angular == DVec3::ZERO {
                continue;
            }
            let g = &mut shape.geometry;
            g.center += (linear + angular.cross(g.center)) * dt;
            g.rotation = g.rotation.integrate_angular_velocity(angular, dt);
        }
    }

    /// Movimento livre por `dt`, sem forças.
    pub fn advance_free(&mut self, dt: f64) {
        self.x += self.vel.x * dt;
        self.z += self.vel.z * dt;
        self.yaw += self.yaw_rate * dt;
        self.advance_shapes(dt);
    }
}

/// Os corpos de uma cena e o último impacto da bola com eles.
#[derive(Debug, Clone, Default)]
pub struct ContactBodies {
    pub bodies: Vec<ContactBody>,
    pub last_impact: Option<BodyImpact>,
    /// Trabalho acumulado dos atuadores sobre a bola em todos os contatos (J)
    pub actuator_work_j: f64,
}

impl ContactBodies {
    pub fn any_contact(&self) -> bool {
        self.bodies.iter().any(ContactBody::in_contact)
    }

    /// Algum corpo pode encostar na bola dentro de `dt`, somando o que os dois andam no passo
    /// (`accel_bound` limita a aceleração da bola, m/s²).
    pub fn within_reach(&self, ball_pos: DVec3, ball_vel: DVec3, ball_radius: f64, dt: f64, accel_bound: f64) -> bool {
        self.bodies.iter().any(|body| {
            let travel = (ball_vel.length()
                + body.vel.length()
                + body.yaw_rate.abs() * body.reach_radius()
                + body.max_actuated_speed())
                * dt
                + 0.5 * accel_bound * dt * dt
                + REACH_MARGIN_M;
            body.shapes
                .iter()
                .any(|s| body.hit(&s.geometry, ball_pos, ball_radius).depth > -travel)
        })
    }

    pub fn advance_free(&mut self, dt: f64) {
        for body in &mut self.bodies {
            body.advance_free(dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ContactBodies, ContactBody, RoundedBox, SURFACE_ABS_PLASTIC};
    use crate::math::{DQuat, DVec3};

    const R: f64 = 0.11;

    /// Placa de 1,5 cm virada para +x, como a do carrinho.
    fn placa() -> RoundedBox {
        RoundedBox {
            name: "placa",
            center: DVec3::new(0.0, 0.08, 0.0),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.0, 0.0525, 0.1425),
            rounding: 0.0075,
            material: SURFACE_ABS_PLASTIC,
        }
    }

    fn quase(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn bola_de_frente_para_a_placa_tem_normal_da_face() {
        let corpo = ContactBody::fixed(0.0, 0.0, 0.0, &[placa()]);
        let toque = corpo.hit(&corpo.shapes[0].geometry, DVec3::new(0.1, 0.08, 0.0), R);
        assert!(quase(toque.normal.x, 1.0) && quase(toque.normal.y, 0.0) && quase(toque.normal.z, 0.0));
        assert!(quase(toque.depth, R + 0.0075 - 0.1));
        assert!(quase(toque.point.x, 0.0075));
    }

    #[test]
    fn guinada_gira_a_normal_e_o_ponto_junto_com_o_corpo() {
        // Guinada de 90°: a frente do corpo aponta para -z.
        let corpo = ContactBody::fixed(1.0, 2.0, std::f64::consts::FRAC_PI_2, &[placa()]);
        let frente = corpo.to_world(DVec3::new(0.2, 0.08, 0.0));
        assert!(quase(frente.x, 1.0) && quase(frente.z, 1.8));
        let toque = corpo.hit(&corpo.shapes[0].geometry, frente, R);
        assert!(quase(toque.normal.z, -1.0) && toque.normal.x.abs() < 1e-12);
    }

    #[test]
    fn capsula_vertical_da_normal_radial() {
        let trave = RoundedBox {
            name: "trave",
            center: DVec3::new(0.0, 1.04, 0.0),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.0, 1.0, 0.0),
            rounding: 0.04,
            material: SURFACE_ABS_PLASTIC,
        };
        let corpo = ContactBody::fixed(0.0, 0.0, 0.0, &[trave]);
        let toque = corpo.hit(&trave, DVec3::new(0.3, 0.5, 0.4), R);
        assert!(quase(toque.normal.x, 0.6) && quase(toque.normal.z, 0.8) && quase(toque.normal.y, 0.0));
        assert!(quase(toque.depth, R + 0.04 - 0.5));
    }

    #[test]
    fn impulso_fora_do_centro_gira_o_corpo_e_conserva_o_momento_no_plano() {
        let mut corpo = ContactBody::dynamic(0.0, 0.0, 0.0, 2.0, 0.05, &[placa()]);
        corpo.apply_impulse(DVec3::new(-1.0, 3.0, 0.0), DVec3::new(0.2, 0.1, 0.1));
        assert!(quase(corpo.vel.x, -0.5) && corpo.vel.y == 0.0 && corpo.vel.z == 0.0);
        // Torque em y de r × J: r_z J_x - r_x J_z = 0.1 · (-1) = -0.1 N·m·s.
        assert!(quase(corpo.yaw_rate, -0.1 / 0.05));
        assert!(quase(corpo.point_velocity(DVec3::new(0.0, 0.0, 1.0)).x, -0.5 + corpo.yaw_rate));
    }

    #[test]
    fn alcance_soma_o_que_bola_e_corpo_andam_no_passo() {
        let mut cena = ContactBodies {
            bodies: vec![ContactBody::dynamic(0.0, 0.0, 0.0, 1.5, 0.03, &[placa()])],
            last_impact: None,
            actuator_work_j: 0.0,
        };
        let bola = DVec3::new(0.0075 + R + 0.05, 0.08, 0.0);
        assert!(!cena.within_reach(bola, DVec3::ZERO, R, 1e-3, 0.0));
        cena.bodies[0].vel = DVec3::new(60.0, 0.0, 0.0);
        assert!(cena.within_reach(bola, DVec3::ZERO, R, 1e-3, 0.0));
        cena.bodies[0].vel = DVec3::ZERO;
        assert!(cena.within_reach(bola, DVec3::new(-60.0, 0.0, 0.0), R, 1e-3, 0.0));
    }
}
