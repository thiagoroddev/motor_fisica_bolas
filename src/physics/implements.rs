//! Implementos à frente do carrinho (TASK-RF-004): placa fixa, pistão de soco, lâmina e braço de
//! escavadeira, em f64 e sem Bevy.
//!
//! As juntas são acionadas por atuador cinemático (ADR `2026-10-26--implementos-com-atuadores-
//! cinematicos`): cada uma segue o comando com limite de curso e velocidade máxima e não cede ao
//! impacto. As peças viram formas do corpo de contato do carrinho; o movimento delas entra na
//! velocidade do ponto de contato, a reação vai para o carrinho e o solver registra o trabalho do
//! atuador. Referencial do carrinho: x para a frente, y para cima, z para a direita; giro positivo
//! em torno de y leva a frente para a esquerda, e em torno de z levanta a frente.

use super::body_contact::{RoundedBox, SURFACE_ABS_PLASTIC, ShapeMotion};
use super::math::{DQuat, DVec3};
use super::solver::SurfaceMaterial;

/// Velocidades do pistão na tecla G (m/s).
pub const PUNCH_SPEEDS_M_S: [f64; 4] = [2.0, 4.0, 6.0, 8.0];
/// O pistão volta devagar, para não bater na bola de novo no recuo.
const PUNCH_RETRACT_M_S: f64 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImplementKind {
    Plate,
    Punch,
    Blade,
    Excavator,
}

impl ImplementKind {
    /// Ordem da tecla Tab.
    pub const ALL: [Self; 4] = [Self::Plate, Self::Punch, Self::Blade, Self::Excavator];

    pub fn label(self) -> &'static str {
        match self {
            Self::Plate => "placa fixa",
            Self::Punch => "pistao de soco",
            Self::Blade => "lamina",
            Self::Excavator => "escavadeira",
        }
    }

    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|&k| k == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy)]
enum JointAxis {
    /// Gira em torno do eixo, no referencial do elo pai
    Revolute(DVec3),
    /// Desliza ao longo do eixo, no referencial do elo pai
    Prismatic(DVec3),
}

/// Junta com atuador cinemático. O elo da junta `i` é o elo `i` do implemento.
#[derive(Debug, Clone, Copy)]
pub struct Joint {
    pub name: &'static str,
    axis: JointAxis,
    /// Onde a junta fica no referencial do elo pai (m)
    origin: DVec3,
    /// Elo pai; `None` é o próprio carrinho
    parent: Option<usize>,
    /// Eixo de comando (0 = I/K, 1 = J/L, 2 = U/O, 3 = Y/H); `None` no pistão, que tem gatilho
    command_axis: Option<usize>,
    pub min: f64,
    pub max: f64,
    pub max_speed: f64,
    pub q: f64,
    /// Valor no início do passo e velocidade durante o passo, para o corpo e o visual
    pub q_start: f64,
    pub q_dot: f64,
}

impl Joint {
    pub fn is_prismatic(&self) -> bool {
        matches!(self.axis, JointAxis::Prismatic(_))
    }
}

/// Peça do implemento: forma no referencial do elo (`None` = presa no carrinho).
#[derive(Debug, Clone, Copy)]
pub struct Part {
    pub link: Option<usize>,
    pub shape: RoundedBox,
    /// Face de impacto: recebe o material da tecla N
    pub strikes: bool,
}

/// Comando do motorista para o passo: quatro eixos em [-1, 1] e o gatilho do soco.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImplementCommand {
    pub axes: [f64; 4],
    pub punch: bool,
}

/// Entrada capturada no `Update` e consumida no passo fixo: o passo fixo pode rodar zero ou duas
/// vezes num quadro, e um toque em F tem de virar um soco só (pesquisa 6.2).
#[derive(Debug, Clone, Copy, Default)]
pub struct ImplementInput {
    pub axes: [f64; 4],
    punch_pending: bool,
}

impl ImplementInput {
    pub fn press_punch(&mut self) {
        self.punch_pending = true;
    }

    /// Comando de um passo fixo; o soco pendente é entregue uma vez só.
    pub fn take_command(&mut self) -> ImplementCommand {
        let punch = std::mem::take(&mut self.punch_pending);
        ImplementCommand { axes: self.axes, punch }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PunchPhase {
    Idle,
    Extending,
    Retracting,
}

#[derive(Debug, Clone)]
pub struct Implement {
    pub kind: ImplementKind,
    pub joints: Vec<Joint>,
    pub parts: Vec<Part>,
    /// Massa somada à do carrinho (kg)
    pub mass_kg: f64,
    /// Posição em `PUNCH_SPEEDS_M_S` (tecla G)
    pub punch_speed_index: usize,
    punch_phase: PunchPhase,
}

#[expect(clippy::too_many_arguments, reason = "uma junta de rotação é descrita por todos estes valores")]
fn revolute(name: &'static str, axis: DVec3, origin: DVec3, parent: Option<usize>, command_axis: usize, range: (f64, f64), max_speed: f64, rest: f64) -> Joint {
    Joint {
        name,
        axis: JointAxis::Revolute(axis),
        origin,
        parent,
        command_axis: Some(command_axis),
        min: range.0,
        max: range.1,
        max_speed,
        q: rest,
        q_start: rest,
        q_dot: 0.0,
    }
}

fn part(link: Option<usize>, name: &'static str, center: DVec3, half_extents: DVec3, rounding: f64, strikes: bool) -> Part {
    Part {
        link,
        shape: RoundedBox {
            name,
            center,
            rotation: DQuat::IDENTITY,
            half_extents,
            rounding,
            material: SURFACE_ABS_PLASTIC,
        },
        strikes,
    }
}

impl Implement {
    /// Implemento na pose de repouso, montado num carrinho de 45 cm (frente em x = 0,225 m) com o
    /// teto a 12 cm.
    pub fn new(kind: ImplementKind) -> Self {
        let (joints, parts, mass_kg) = match kind {
            // A placa da fatia 2 (TASK-RF-003): 30 × 12 × 1,5 cm, 2 cm à frente da carroceria. A
            // massa dela já está nos 1,5 kg do carrinho.
            ImplementKind::Plate => (
                vec![],
                vec![part(None, "placa", DVec3::new(0.2525, 0.08, 0.0), DVec3::new(0.0, 0.0525, 0.1425), 0.0075, true)],
                0.0,
            ),
            // Pistão de 15 cm de curso na altura do centro da bola: cabeça de 10 × 9 × 9 cm.
            ImplementKind::Punch => (
                vec![Joint {
                    name: "curso",
                    axis: JointAxis::Prismatic(DVec3::X),
                    origin: DVec3::new(0.29, 0.11, 0.0),
                    parent: None,
                    command_axis: None,
                    min: 0.0,
                    max: 0.15,
                    max_speed: PUNCH_SPEEDS_M_S[PUNCH_SPEEDS_M_S.len() - 1],
                    q: 0.0,
                    q_start: 0.0,
                    q_dot: 0.0,
                }],
                vec![
                    part(None, "cilindro", DVec3::new(0.255, 0.11, 0.0), DVec3::new(0.02, 0.02, 0.02), 0.015, false),
                    part(Some(0), "haste", DVec3::new(-0.06, 0.0, 0.0), DVec3::new(0.06, 0.0, 0.0), 0.008, false),
                    part(Some(0), "punho", DVec3::new(0.025, 0.0, 0.0), DVec3::new(0.01, 0.03, 0.03), 0.015, true),
                ],
                0.25,
            ),
            // Lâmina de 34 × 14 × 1,2 cm com articulação no pé, perto do piso: o ângulo gira em
            // torno de y e a inclinação para trás (positiva) a transforma em rampa.
            ImplementKind::Blade => (
                vec![
                    revolute("angulo", DVec3::Y, DVec3::new(0.32, 0.0, 0.0), None, 1, (-0.61, 0.61), 1.0, 0.0),
                    revolute("inclinacao", DVec3::Z, DVec3::new(0.03, 0.015, 0.0), Some(0), 0, (-0.175, 1.047), 1.0, 0.0),
                ],
                vec![part(Some(1), "lamina", DVec3::new(0.006, 0.07, 0.0), DVec3::new(0.0, 0.064, 0.164), 0.006, true)],
                0.30,
            ),
            // Braço de escavadeira sobre o carrinho: giro da base, lança de 26 cm, braço de 20 cm e
            // caçamba de 8 × 6 × 13 cm.
            ImplementKind::Excavator => (
                vec![
                    revolute("giro", DVec3::Y, DVec3::new(0.08, 0.12, 0.0), None, 1, (-1.57, 1.57), 1.0, 0.0),
                    revolute("lanca", DVec3::Z, DVec3::new(0.0, 0.03, 0.0), Some(0), 0, (-0.5, 1.1), 0.8, 0.45),
                    revolute("braco", DVec3::Z, DVec3::new(0.26, 0.0, 0.0), Some(1), 2, (-2.6, -0.3), 1.0, -1.35),
                    revolute("cacamba", DVec3::Z, DVec3::new(0.20, 0.0, 0.0), Some(2), 3, (-2.0, 1.2), 1.5, 0.6),
                ],
                vec![
                    part(Some(0), "base", DVec3::new(0.0, 0.015, 0.0), DVec3::new(0.03, 0.005, 0.04), 0.01, false),
                    part(Some(1), "lanca", DVec3::new(0.13, 0.0, 0.0), DVec3::new(0.115, 0.0, 0.0), 0.015, true),
                    part(Some(2), "braco", DVec3::new(0.10, 0.0, 0.0), DVec3::new(0.088, 0.0, 0.0), 0.012, true),
                    part(Some(3), "cacamba", DVec3::new(0.0, -0.03, 0.0), DVec3::new(0.0, 0.024, 0.059), 0.006, true),
                    part(Some(3), "cacamba", DVec3::new(0.04, -0.06, 0.0), DVec3::new(0.034, 0.0, 0.059), 0.006, true),
                ],
                0.60,
            ),
        };
        Self {
            kind,
            joints,
            parts,
            mass_kg,
            punch_speed_index: 1,
            punch_phase: PunchPhase::Idle,
        }
    }

    /// Avança as juntas `dt` segundos com o comando: cada uma vai na velocidade pedida, até a
    /// máxima, sem passar do curso dentro do passo.
    pub fn step(&mut self, command: &ImplementCommand, dt: f64) {
        if self.kind == ImplementKind::Punch {
            self.update_punch_phase(command.punch);
        }
        let punch_speed = match self.punch_phase {
            PunchPhase::Idle => 0.0,
            PunchPhase::Extending => PUNCH_SPEEDS_M_S[self.punch_speed_index],
            PunchPhase::Retracting => -PUNCH_RETRACT_M_S,
        };
        for joint in &mut self.joints {
            joint.q_start = joint.q;
            let wanted = match joint.command_axis {
                Some(axis) => command.axes[axis].clamp(-1.0, 1.0) * joint.max_speed,
                None => punch_speed,
            };
            joint.q_dot = if dt > 0.0 {
                wanted
                    .clamp(-joint.max_speed, joint.max_speed)
                    .clamp((joint.min - joint.q) / dt, (joint.max - joint.q) / dt)
            } else {
                0.0
            };
            joint.q = (joint.q + joint.q_dot * dt).clamp(joint.min, joint.max);
        }
    }

    /// Ciclo do soco: o gatilho avança o pistão até o fim do curso, que então volta devagar; um
    /// gatilho no meio do ciclo é ignorado.
    fn update_punch_phase(&mut self, trigger: bool) {
        let Some(stroke) = self.joints.first() else {
            return;
        };
        self.punch_phase = match self.punch_phase {
            PunchPhase::Idle if trigger => PunchPhase::Extending,
            PunchPhase::Extending if stroke.q >= stroke.max => PunchPhase::Retracting,
            PunchPhase::Retracting if stroke.q <= stroke.min => PunchPhase::Idle,
            phase => phase,
        };
    }

    /// O pistão está avançando ou voltando.
    pub fn punching(&self) -> bool {
        self.punch_phase != PunchPhase::Idle
    }

    /// Origem e rotação de cada elo no referencial do carrinho, com os valores de junta `q`.
    fn link_poses(&self, q: impl Fn(&Joint) -> f64) -> Vec<(DVec3, DQuat)> {
        let mut poses: Vec<(DVec3, DQuat)> = Vec::with_capacity(self.joints.len());
        for joint in &self.joints {
            let (parent_pos, parent_rot) = joint.parent.map_or((DVec3::ZERO, DQuat::IDENTITY), |p| poses[p]);
            let at = parent_pos + parent_rot.mul_vec3(joint.origin);
            poses.push(match joint.axis {
                JointAxis::Revolute(axis) => (at, parent_rot.mul_quat(DQuat::from_axis_angle(axis, q(joint)))),
                JointAxis::Prismatic(axis) => (at + parent_rot.mul_vec3(axis) * q(joint), parent_rot),
            });
        }
        poses
    }

    /// Movimento de cada elo (no referencial do carrinho) com as velocidades do passo, a partir
    /// das poses do início do passo.
    fn link_motions(&self, poses: &[(DVec3, DQuat)]) -> Vec<ShapeMotion> {
        let mut motions: Vec<ShapeMotion> = Vec::with_capacity(self.joints.len());
        for joint in &self.joints {
            let (parent_rot, parent_motion) = joint
                .parent
                .map_or((DQuat::IDENTITY, ShapeMotion::default()), |p| (poses[p].1, motions[p]));
            motions.push(match joint.axis {
                JointAxis::Revolute(axis) => {
                    // A junta gira em torno do próprio pivô: o ponto p anda ω × (p - pivô).
                    let omega = parent_rot.mul_vec3(axis) * joint.q_dot;
                    let pivot = joint.parent.map_or(DVec3::ZERO, |p| poses[p].0) + parent_rot.mul_vec3(joint.origin);
                    ShapeMotion {
                        linear: parent_motion.linear - omega.cross(pivot),
                        angular: parent_motion.angular + omega,
                    }
                }
                JointAxis::Prismatic(axis) => ShapeMotion {
                    linear: parent_motion.linear + parent_rot.mul_vec3(axis) * joint.q_dot,
                    angular: parent_motion.angular,
                },
            });
        }
        motions
    }

    /// Peças no referencial do carrinho com as juntas em `q_start + alpha · (q - q_start)`:
    /// `alpha = 0` é o início do passo e `alpha = 1` o fim.
    pub fn shapes_at(&self, alpha: f64, strike_material: SurfaceMaterial) -> Vec<RoundedBox> {
        let poses = self.link_poses(|j| j.q_start + (j.q - j.q_start) * alpha);
        self.parts.iter().map(|p| placed(p, &poses, strike_material)).collect()
    }

    /// Peças e o movimento delas no início do passo, para o corpo de contato do carrinho.
    pub fn shapes_at_step_start(&self, strike_material: SurfaceMaterial) -> Vec<(RoundedBox, ShapeMotion)> {
        let poses = self.link_poses(|j| j.q_start);
        let motions = self.link_motions(&poses);
        self.parts
            .iter()
            .map(|p| (placed(p, &poses, strike_material), p.link.map_or(ShapeMotion::default(), |l| motions[l])))
            .collect()
    }

    /// Quanto as peças passam da frente da carroceria em repouso (m), para o choque do carrinho.
    pub fn front_overhang_m(&self, half_length_m: f64) -> f64 {
        self.shapes_at(1.0, SURFACE_ABS_PLASTIC)
            .iter()
            .map(|s| s.center.x + extent_along(s, DVec3::X))
            .fold(half_length_m, f64::max)
            - half_length_m
    }

    /// Centro das peças em repouso no plano (x, z), onde a massa do implemento é somada.
    pub fn mass_center_xz(&self) -> (f64, f64) {
        let shapes = self.shapes_at(1.0, SURFACE_ABS_PLASTIC);
        let n = shapes.len().max(1) as f64;
        let (sx, sz) = shapes.iter().fold((0.0, 0.0), |(x, z), s| (x + s.center.x, z + s.center.z));
        (sx / n, sz / n)
    }
}

/// Quanto a forma se estende do centro na direção unitária `dir` (m).
pub fn extent_along(shape: &RoundedBox, dir: DVec3) -> f64 {
    let h = shape.half_extents;
    [DVec3::new(h.x, 0.0, 0.0), DVec3::new(0.0, h.y, 0.0), DVec3::new(0.0, 0.0, h.z)]
        .iter()
        .map(|&axis| shape.rotation.mul_vec3(axis).dot(dir).abs())
        .sum::<f64>()
        + shape.rounding
}

/// Peça posicionada no carrinho pela pose do elo dela.
fn placed(part: &Part, poses: &[(DVec3, DQuat)], strike_material: SurfaceMaterial) -> RoundedBox {
    let (origin, rotation) = part.link.map_or((DVec3::ZERO, DQuat::IDENTITY), |l| poses[l]);
    RoundedBox {
        center: origin + rotation.mul_vec3(part.shape.center),
        rotation: rotation.mul_quat(part.shape.rotation),
        material: if part.strikes { strike_material } else { part.shape.material },
        ..part.shape
    }
}

#[cfg(test)]
mod tests {
    use super::{ImplementCommand, ImplementInput, ImplementKind, Implement, PUNCH_SPEEDS_M_S, extent_along};
    use crate::physics::body_contact::{ContactBody, SURFACE_ABS_PLASTIC};

    const DT: f64 = 1.0 / 240.0;

    fn comando(axes: [f64; 4]) -> ImplementCommand {
        ImplementCommand { axes, punch: false }
    }

    /// Menor altura das peças no repouso (m).
    fn mais_baixo(implemento: &Implement) -> f64 {
        implemento
            .shapes_at(1.0, SURFACE_ABS_PLASTIC)
            .iter()
            .map(|s| s.center.y - extent_along(s, crate::physics::math::DVec3::Y))
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn repouso_acima_do_piso() {
        for tipo in ImplementKind::ALL {
            let implemento = Implement::new(tipo);
            assert!(mais_baixo(&implemento) > -0.005, "{} entra no piso em repouso: {:.4} m", tipo.label(), mais_baixo(&implemento));
        }
    }

    #[test]
    fn juntas_respeitam_curso_e_velocidade() {
        let mut escavadeira = Implement::new(ImplementKind::Excavator);
        for _ in 0..(6.0 / DT) as usize {
            escavadeira.step(&comando([1.0, -1.0, 1.0, -1.0]), DT);
            for junta in &escavadeira.joints {
                assert!(junta.q >= junta.min - 1e-12 && junta.q <= junta.max + 1e-12, "{} fora do curso: {}", junta.name, junta.q);
                assert!(junta.q_dot.abs() <= junta.max_speed + 1e-12, "{} rápida demais: {}", junta.name, junta.q_dot);
            }
        }
        // Seis segundos bastam para todas chegarem ao fim do curso pedido.
        let [giro, lanca, braco, cacamba] = [0, 1, 2, 3].map(|i| escavadeira.joints[i]);
        assert_eq!((lanca.q, giro.q, braco.q, cacamba.q), (lanca.max, giro.min, braco.max, cacamba.min));
    }

    #[test]
    fn lamina_inclina_e_gira_no_sentido_do_comando() {
        let mut lamina = Implement::new(ImplementKind::Blade);
        lamina.step(&comando([1.0, 1.0, 0.0, 0.0]), 0.2);
        let [angulo, inclinacao] = [lamina.joints[0].q, lamina.joints[1].q];
        assert!((angulo - 0.2).abs() < 1e-12 && (inclinacao - 0.2).abs() < 1e-12);
        let face = lamina.shapes_at(1.0, SURFACE_ABS_PLASTIC)[0];
        let normal = face.rotation.mul_vec3(crate::physics::math::DVec3::X);
        // Inclinada para trás, a face olha para cima; girada para a esquerda, para -z.
        assert!(normal.y > 0.0 && normal.z < 0.0, "normal da lâmina: {normal:?}");
    }

    #[test]
    fn soco_avanca_na_velocidade_escolhida_e_volta() {
        let mut pistao = Implement::new(ImplementKind::Punch);
        pistao.punch_speed_index = 2;
        let v = PUNCH_SPEEDS_M_S[2];
        pistao.step(&ImplementCommand { punch: true, ..Default::default() }, DT);
        assert!((pistao.joints[0].q_dot - v).abs() < 1e-12, "velocidade do soco: {}", pistao.joints[0].q_dot);
        let mut chegou = false;
        for _ in 0..240 {
            pistao.step(&ImplementCommand::default(), DT);
            chegou |= pistao.joints[0].q == pistao.joints[0].max;
        }
        assert!(chegou, "o soco não chegou ao fim do curso");
        for _ in 0..240 {
            pistao.step(&ImplementCommand::default(), DT);
        }
        assert_eq!(pistao.joints[0].q, 0.0);
        assert!(!pistao.punching());
    }

    /// As peças que o solver avança com o movimento do passo chegam onde a cinemática direta as
    /// põe no fim do passo.
    #[test]
    fn formas_avancadas_chegam_na_pose_do_fim_do_passo() {
        let mut escavadeira = Implement::new(ImplementKind::Excavator);
        escavadeira.step(&comando([1.0, 1.0, 1.0, 1.0]), DT);
        let inicio = escavadeira.shapes_at_step_start(SURFACE_ABS_PLASTIC);
        let mut corpo = ContactBody::fixed(0.0, 0.0, 0.0, &inicio.iter().map(|(s, _)| *s).collect::<Vec<_>>());
        for (forma, (_, movimento)) in corpo.shapes.iter_mut().zip(&inicio) {
            forma.motion = *movimento;
        }
        for _ in 0..4 * 52 {
            corpo.advance_shapes(DT / (4.0 * 52.0));
        }
        let fim = escavadeira.shapes_at(1.0, SURFACE_ABS_PLASTIC);
        for (forma, esperada) in corpo.shapes.iter().zip(&fim) {
            let erro = (forma.geometry.center - esperada.center).length();
            assert!(erro < 1e-5, "{} chegou a {erro:e} m da pose da cinemática", esperada.name);
        }
    }

    #[test]
    fn um_toque_um_soco() {
        let mut entrada = ImplementInput::default();
        entrada.press_punch();
        // Quadro sem passo fixo: o toque espera. Quadro seguinte com dois passos: um soco só.
        let socos: usize = (0..2).map(|_| usize::from(entrada.take_command().punch)).sum();
        assert_eq!(socos, 1);
        assert!(!entrada.take_command().punch);
    }
}
