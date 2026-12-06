//! Acoplamento e integração contínua do voo aerodinâmico da bola a 240 Hz (TASK-RF-017).
//!
//! Conecta o impacto articular multi-corpo do pé/chuteira no MuJoCo ao solver físico contínuo
//! de alta precisão do Bevy (`crates/nucleo_bolas/src/solver.rs`), aplicando:
//! - Crise de arrasto de Reynolds (Goff/Asai) com transição de camada limite
//! - Efeito Magnus com saturação de Robinson e curvatura tridimensional realista
//! - Decaimento exponencial de spin por fricção com o ar
//! - Contato e amortecimento no gramado turf FIFA (`SURFACE_NATURAL_TURF`)

use bevy::prelude::*;
use std::f64::consts::PI;

use super::rig::KickRig;
use crate::physics::{
    math::DVec3,
    profile::{BallProfile, CANONICAL_FOOTBALL},
    solver::{
        step_single_ball, BallCondition, BallGpuDeformation, BallKinematics, CollisionPlane,
        FluidEnvironment, SURFACE_NATURAL_TURF,
    },
};

pub const FIXED_HZ: f64 = 240.0;
pub const FIXED_DT: f64 = 1.0 / FIXED_HZ;
pub const SUBSTEPS: usize = 4;

pub const GOAL_LINE_Z: f64 = 18.0;
pub const GOAL_HALF_WIDTH: f64 = 3.66;
pub const GOAL_HEIGHT: f64 = 2.44;
pub const GOAL_POST_RADIUS: f64 = 0.04;

/// Desfecho espacial do chute no plano do gol oficial FIFA (`z = 18.0 m`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GoalOutcome {
    /// Bola ainda em preparação ou em voo rumo à linha de fundo (`z < 18.0 m`).
    Pending,
    /// Bola cruzou integralmente por dentro da boca da baliza (`|x| <= 3.55 m`, `0.11 <= y <= 2.33 m`).
    Scored {
        cross_x: f64,
        cross_y: f64,
        entry_speed: f64,
        lateral_curve_m: f64,
    },
    /// Bola atingiu as traves laterais ou o travessão superior.
    HitWoodwork { cross_x: f64, cross_y: f64 },
    /// Bola saiu pela linha de fundo fora do gol ou parou antes da linha.
    Missed { cross_x: f64, cross_y: f64 },
}

impl GoalOutcome {
    pub fn is_scored(&self) -> bool {
        matches!(self, Self::Scored { .. })
    }

    pub fn label(&self) -> String {
        match *self {
            Self::Pending => "Em andamento...".into(),
            Self::Scored {
                cross_x,
                cross_y,
                entry_speed,
                lateral_curve_m,
            } => format!(
                "GOL! ({:+.2}m, {:.2}m) · {:.0} km/h · curva {:+.2}m",
                cross_x,
                cross_y,
                entry_speed * 3.6,
                lateral_curve_m
            ),
            Self::HitWoodwork { cross_x, cross_y } => {
                format!("NA TRAVE! ({:+.2}m, {:.2}m)", cross_x, cross_y)
            }
            Self::Missed { cross_x, cross_y } => {
                format!("PARA FORA ({:+.2}m, {:.2}m)", cross_x, cross_y)
            }
        }
    }
}

/// Converte um vetor do sistema de coordenadas do MuJoCo para o Bevy.
///
/// MuJoCo: +X lateral direita, +Y para trás/profundidade, +Z para cima.
/// Bevy:   +X lateral direita, +Y vertical cima, +Z para a frente (-Y do MuJoCo).
#[inline]
pub fn mujoco_to_bevy(v: [f64; 3]) -> DVec3 {
    DVec3::new(v[0], v[2], -v[1])
}

/// Converte um vetor do sistema de coordenadas do Bevy para o MuJoCo.
#[inline]
pub fn bevy_to_mujoco(v: DVec3) -> [f64; 3] {
    [v.x, -v.z, v.y]
}

/// Regime de escoamento e camada limite aerodinâmica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AerodynamicRegime {
    /// Velocidades baixas (<= 15 m/s): arrasto laminar / subcrítico com Cd elevado (~0.48).
    Subcritical,
    /// Transição de Reynolds (15 a 20 m/s): camada limite tornando-se turbulenta.
    Transition,
    /// Velocidades altas (> 20 m/s): crise de arrasto com Cd reduzido (~0.16 a 0.22).
    Supercritical,
}

impl AerodynamicRegime {
    pub fn label(self) -> &'static str {
        match self {
            Self::Subcritical => "Subcrítico (Arrasto alto)",
            Self::Transition => "Transição de Reynolds",
            Self::Supercritical => "Supercrítico (Crise de arrasto)",
        }
    }
}

/// Recurso Bevy que armazena e integra o voo aerodinâmico contínuo da bola.
#[derive(Resource, Debug, Clone)]
pub struct AerodynamicFlight {
    /// Se a bola está atualmente sob integração livre da aerodinâmica.
    pub in_flight: bool,
    /// Cinemática contínua (posição, velocidade linear, rotação, velocidade angular).
    pub kin: BallKinematics,
    /// Estado físico interno da bola (pressão, temperatura, rugosidade).
    pub condition: BallCondition,
    /// Buffer de deformação na GPU para contato viscoelástico.
    pub gpu_deform: BallGpuDeformation,
    /// Planos de colisão do cenário (piso do gramado natural).
    pub planes: Vec<CollisionPlane>,
    /// Ambiente de fluido (ar com densidade e viscosidade padrão ao nível do mar).
    pub env: FluidEnvironment,
    /// Velocidade de saída registrada no instante do hand-off (m/s).
    pub launch_speed: f64,
    /// Rotação de saída registrada no instante do hand-off (rad/s).
    pub launch_spin: f64,
    /// Velocidade máxima atingida ao longo do voo (m/s).
    pub max_speed: f64,
    /// Distância retilínea percorrida desde a posição inicial (m).
    pub distance_traveled: f64,
    /// Posição inicial no momento do impacto (Bevy DVec3).
    pub initial_pos: DVec3,
    /// Velocidade linear inicial no momento do hand-off (Bevy DVec3).
    pub initial_vel: DVec3,
    /// Tempo total acumulado em voo aerodinâmico livre (s).
    pub flight_time: f64,
    /// Desfecho registrado ao cruzar o plano do gol (`z = 18.0 m`).
    pub goal_outcome: GoalOutcome,
    /// Acumulador de tempo para subpassos fixos a 240 Hz.
    accumulator: f64,
    /// Contador de passos para alimentação limpa da trilha 3D.
    trail_step: usize,
    /// Flag indicando se o hand-off inicial pós-impacto já foi executado.
    pub handover_done: bool,
}

impl Default for AerodynamicFlight {
    fn default() -> Self {
        Self::new()
    }
}

impl AerodynamicFlight {
    pub fn new() -> Self {
        let kin = BallKinematics::new(
            DVec3::new(-0.11, 0.111, 0.27),
            DVec3::ZERO,
            DVec3::ZERO,
        );
        let condition = BallCondition::from_profile(&CANONICAL_FOOTBALL, 42);
        let planes = CollisionPlane::flat_ground(SURFACE_NATURAL_TURF).to_vec();

        Self {
            in_flight: false,
            kin,
            condition,
            gpu_deform: BallGpuDeformation::default(),
            planes,
            env: FluidEnvironment::default(),
            launch_speed: 0.0,
            launch_spin: 0.0,
            max_speed: 0.0,
            distance_traveled: 0.0,
            initial_pos: kin.pos,
            initial_vel: DVec3::ZERO,
            flight_time: 0.0,
            goal_outcome: GoalOutcome::Pending,
            accumulator: 0.0,
            trail_step: 0,
            handover_done: false,
        }
    }

    /// Reinicia o estado de voo para a pose estática inicial da bola.
    pub fn reset(&mut self, initial_mj_pos: [f64; 3]) {
        let bevy_pos = mujoco_to_bevy(initial_mj_pos);
        self.in_flight = false;
        self.handover_done = false;
        self.kin = BallKinematics::new(bevy_pos, DVec3::ZERO, DVec3::ZERO);
        self.condition = BallCondition::from_profile(&CANONICAL_FOOTBALL, 42);
        self.gpu_deform = BallGpuDeformation::default();
        self.launch_speed = 0.0;
        self.launch_spin = 0.0;
        self.max_speed = 0.0;
        self.distance_traveled = 0.0;
        self.initial_pos = bevy_pos;
        self.initial_vel = DVec3::ZERO;
        self.flight_time = 0.0;
        self.goal_outcome = GoalOutcome::Pending;
        self.accumulator = 0.0;
        self.trail_step = 0;
    }

    /// Rotação atual em rotações por minuto (RPM).
    pub fn rpm(&self) -> f64 {
        self.kin.omega.length() * 60.0 / (2.0 * PI)
    }

    /// Identifica o regime aerodinâmico atual baseado na velocidade linear.
    pub fn regime(&self) -> AerodynamicRegime {
        let speed = self.kin.vel.length();
        if speed > 20.0 {
            AerodynamicRegime::Supercritical
        } else if speed > 15.0 {
            AerodynamicRegime::Transition
        } else {
            AerodynamicRegime::Subcritical
        }
    }

    /// Avança a integração física contínua por um intervalo de tempo em segundos,
    /// utilizando exatamente a física oficial (`step_single_ball` a 240 Hz com 4 substeps) do modo normal.
    pub fn advance(&mut self, dt: f64, profile: &BallProfile) {
        if !self.in_flight {
            return;
        }

        let sub_dt = FIXED_DT / (SUBSTEPS as f64);
        self.accumulator += dt.clamp(0.0, 0.2);
        while self.accumulator + 1e-12 >= FIXED_DT {
            let prev_pos = self.kin.pos;
            for _ in 0..SUBSTEPS {
                step_single_ball(
                    profile,
                    &mut self.kin,
                    &mut self.condition,
                    &mut self.gpu_deform,
                    &self.planes,
                    &self.env,
                    sub_dt,
                    true,
                );
            }
            self.flight_time += FIXED_DT;
            self.accumulator -= FIXED_DT;

            if matches!(self.goal_outcome, GoalOutcome::Pending) {
                if prev_pos.z < GOAL_LINE_Z && self.kin.pos.z >= GOAL_LINE_Z {
                    let dz = (self.kin.pos.z - prev_pos.z).max(1e-9);
                    let alpha = ((GOAL_LINE_Z - prev_pos.z) / dz).clamp(0.0, 1.0);
                    let cross_x = prev_pos.x + alpha * (self.kin.pos.x - prev_pos.x);
                    let cross_y = prev_pos.y + alpha * (self.kin.pos.y - prev_pos.y);
                    let entry_speed = self.kin.vel.length();
                    let straight_x = if self.initial_vel.z.abs() > 1e-3 {
                        self.initial_pos.x
                            + (GOAL_LINE_Z - self.initial_pos.z)
                                * (self.initial_vel.x / self.initial_vel.z)
                    } else {
                        self.initial_pos.x
                    };
                    let lateral_curve_m = cross_x - straight_x;
                    let r_ball = profile.radius;
                    let inner_half_w = GOAL_HALF_WIDTH - r_ball;
                    let inner_max_y = GOAL_HEIGHT - r_ball;
                    let outer_half_w = GOAL_HALF_WIDTH + GOAL_POST_RADIUS + r_ball;
                    let outer_max_y = GOAL_HEIGHT + GOAL_POST_RADIUS + r_ball;

                    if cross_x.abs() <= inner_half_w
                        && cross_y >= r_ball
                        && cross_y <= inner_max_y
                    {
                        self.goal_outcome = GoalOutcome::Scored {
                            cross_x,
                            cross_y,
                            entry_speed,
                            lateral_curve_m,
                        };
                    } else if cross_x.abs() <= outer_half_w
                        && cross_y >= 0.0
                        && cross_y <= outer_max_y
                    {
                        self.goal_outcome = GoalOutcome::HitWoodwork { cross_x, cross_y };
                    } else {
                        self.goal_outcome = GoalOutcome::Missed { cross_x, cross_y };
                    }
                } else if self.flight_time > 0.6 && self.kin.vel.z <= 0.2 {
                    self.goal_outcome = GoalOutcome::Missed {
                        cross_x: self.kin.pos.x,
                        cross_y: self.kin.pos.y,
                    };
                }
            }
        }

        let speed = self.kin.vel.length();
        self.max_speed = self.max_speed.max(speed);
        self.distance_traveled = (self.kin.pos - self.initial_pos).length();
    }
}

/// Realiza o avanço acoplado entre `KickRig` e `AerodynamicFlight` por um intervalo `sim_dt` (s).
pub fn step_coupled_kick_and_flight(
    rig: &mut KickRig,
    flight: &mut AerodynamicFlight,
    sim_dt: f64,
) {
    if !rig.playing {
        if rig.preparing && flight.in_flight {
            flight.reset(rig.ball_position());
        }
        return;
    }

    // 1. Detecção da separação pé-bola e realização do hand-off para a física oficial a 240 Hz
    if !flight.in_flight {
        let impact_occurred = rig.impact.is_some();
        let ball_speed = rig.ball_speed();

        if impact_occurred
            && ball_speed > 0.8
            && (!rig.is_foot_in_contact_with_ball() || rig.phase >= 0.85)
        {
            let mut pos_bevy = mujoco_to_bevy(rig.ball_position());
            let vel_bevy = mujoco_to_bevy(rig.ball_velocity());
            let omega_bevy = mujoco_to_bevy(rig.ball_angular_velocity());

            if vel_bevy.y > 0.2 && pos_bevy.y < CANONICAL_FOOTBALL.radius + 2e-4 {
                pos_bevy.y = CANONICAL_FOOTBALL.radius + 2e-4;
            }

            flight.in_flight = true;
            flight.handover_done = true;
            rig.ball_in_external_flight = true;
            flight.kin = BallKinematics::new(pos_bevy, vel_bevy, omega_bevy);
            flight.launch_speed = vel_bevy.length();
            flight.launch_spin = omega_bevy.length();
            flight.max_speed = flight.launch_speed;
            flight.initial_pos = pos_bevy;
            flight.initial_vel = vel_bevy;
            flight.flight_time = 0.0;
            flight.goal_outcome = GoalOutcome::Pending;
            flight.accumulator = 0.0;
            flight.trail_step = 0;
        }
    }

    // 2. Integração contínua a 240 Hz (4 substeps de 1/960 s) e retro-alimentação ao MuJoCo
    if flight.in_flight {
        flight.advance(sim_dt, &CANONICAL_FOOTBALL);

        let pos_mj = bevy_to_mujoco(flight.kin.pos);
        let vel_mj = bevy_to_mujoco(flight.kin.vel);
        let omega_mj = bevy_to_mujoco(flight.kin.omega);
        rig.set_ball_state(pos_mj, vel_mj, omega_mj);

        flight.trail_step += 1;
        if rig.trail.len() < 4000
            && rig
                .trail
                .last()
                .is_none_or(|last| {
                    let dx = pos_mj[0] - last[0];
                    let dy = pos_mj[1] - last[1];
                    let dz = pos_mj[2] - last[2];
                    dx * dx + dy * dy + dz * dz > 0.0025
                })
        {
            rig.trail.push(pos_mj);
        }
    }
}

/// Simula um chute completo desde a liberação até cruzar a linha do gol (`z = 18.0 m`) ou parar.
pub fn simulate_kick_to_goal(rig: &mut KickRig, flight: &mut AerodynamicFlight) -> GoalOutcome {
    rig.time_scale = 1.0;
    if rig.preparing {
        rig.toggle_playback();
    }
    let dt = FIXED_DT;
    let max_steps = (3.2 * FIXED_HZ) as usize;
    for _ in 0..max_steps {
        rig.advance(dt);
        step_coupled_kick_and_flight(rig, flight, dt);
        if !matches!(flight.goal_outcome, GoalOutcome::Pending) {
            break;
        }
    }
    flight.goal_outcome
}

/// Sistema Bevy que coordena o ciclo de vida do voo aerodinâmico e o hand-off do MuJoCo.
pub fn step_aerodynamic_flight(
    time: Res<Time>,
    mut rig: ResMut<KickRig>,
    mut flight: ResMut<AerodynamicFlight>,
) {
    let sim_dt = time.delta_secs_f64().clamp(0.0, 0.1) * rig.time_scale;
    step_coupled_kick_and_flight(&mut rig, &mut flight, sim_dt);
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn transicao_pos_impacto_ativa_voo_continuo() {
        let mut flight = AerodynamicFlight::new();
        assert!(!flight.in_flight);
        assert!(!flight.handover_done);

        // Simula hand-off após colisão com o pé a 22 m/s e rotação de 30 rad/s
        let pos_mj = [-0.10, -0.45, 0.25];
        let vel_mj = [0.5, -22.0, 4.0];
        let omega_mj = [0.0, 5.0, 30.0];

        let pos_bevy = mujoco_to_bevy(pos_mj);
        let vel_bevy = mujoco_to_bevy(vel_mj);
        let omega_bevy = mujoco_to_bevy(omega_mj);

        flight.in_flight = true;
        flight.handover_done = true;
        flight.kin = BallKinematics::new(pos_bevy, vel_bevy, omega_bevy);
        flight.launch_speed = vel_bevy.length();
        flight.launch_spin = omega_bevy.length();
        flight.initial_pos = pos_bevy;

        assert!(flight.in_flight);
        assert!(flight.launch_speed > 20.0);
        assert_eq!(flight.regime(), AerodynamicRegime::Supercritical);

        // Avança 0.1s de voo aerodinâmico
        flight.advance(0.10, &CANONICAL_FOOTBALL);
        assert!(flight.flight_time > 0.0);
        assert!(flight.distance_traveled > 1.5);
    }

    #[test]
    pub fn aerodinamica_aplica_arrasto_e_magnus_com_decaimento() {
        let mut flight = AerodynamicFlight::new();

        // Lança a bola para frente (+Z no Bevy) a 28 m/s com sidespin positivo (+Y no Bevy)
        // Isso deve produzir curvatura Magnus lateral para a esquerda/direita
        let pos = DVec3::new(0.0, 1.0, 0.0);
        let vel = DVec3::new(0.0, 2.0, 28.0);
        let initial_spin = 45.0; // rad/s
        let omega = DVec3::new(0.0, initial_spin, 0.0);

        flight.in_flight = true;
        flight.kin = BallKinematics::new(pos, vel, omega);
        flight.initial_pos = pos;

        let initial_speed = flight.kin.vel.length();

        // Integra 0.5s de voo
        for _ in 0..50 {
            flight.advance(0.01, &CANONICAL_FOOTBALL);
        }

        // 1. O arrasto aerodinâmico deve reduzir a velocidade ao longo do tempo
        assert!(
            flight.kin.vel.length() < initial_speed,
            "Velocidade após 0.5s ({:.2}) deveria ser menor que inicial ({:.2}) devido ao arrasto",
            flight.kin.vel.length(),
            initial_speed
        );

        // 2. O efeito Magnus deve gerar deflexão no eixo X lateral
        assert!(
            flight.kin.pos.x.abs() > 0.05,
            "Efeito Magnus deveria curvar a trajetória lateralmente (x = {:.4})",
            flight.kin.pos.x
        );

        // 3. O spin deve decair gradualmente por arrasto rotacional
        assert!(
            flight.kin.omega.length() < initial_spin,
            "Spin após voo ({:.2}) deveria decair em relação ao inicial ({:.2})",
            flight.kin.omega.length(),
            initial_spin
        );
    }

    #[test]
    pub fn quique_no_gramado_conserva_limites_de_energia_fifa() {
        let mut flight = AerodynamicFlight::new();

        // Bola caindo verticalmente contra o gramado de 2 metros de altura
        let pos = DVec3::new(0.0, 2.0, 0.0);
        let vel = DVec3::new(0.0, -10.0, 0.0); // Queda a 10 m/s
        flight.in_flight = true;
        flight.kin = BallKinematics::new(pos, vel, DVec3::ZERO);

        let mass = CANONICAL_FOOTBALL.mass;
        let g = 9.80665;
        let initial_mech_energy = mass * (0.5 * vel.length_squared() + g * pos.y);

        // Avança até quicar no solo e retornar para cima
        for _ in 0..60 {
            flight.advance(0.01, &CANONICAL_FOOTBALL);
        }

        let final_mech_energy = mass * (0.5 * flight.kin.vel.length_squared() + g * flight.kin.pos.y.max(0.0));

        // A colisão com a grama e o arrasto devem dissipar energia, nunca gerar energia fantasma
        assert!(
            final_mech_energy < initial_mech_energy,
            "Energia final ({:.2} J) não pode superar a inicial ({:.2} J)",
            final_mech_energy,
            initial_mech_energy
        );
    }

    #[test]
    pub fn reinicio_restaura_rig_e_voo_aerodinamico() {
        let mut flight = AerodynamicFlight::new();
        flight.in_flight = true;
        flight.kin.vel = DVec3::new(10.0, 5.0, 20.0);
        flight.distance_traveled = 15.0;

        let initial_mj = [-0.11, -0.27, 0.111];
        flight.reset(initial_mj);

        assert!(!flight.in_flight);
        assert!(!flight.handover_done);
        assert_eq!(flight.distance_traveled, 0.0);
        assert_eq!(flight.kin.vel, DVec3::ZERO);
        assert_eq!(flight.kin.pos, mujoco_to_bevy(initial_mj));
    }

    #[test]
    pub fn ciclo_completo_chute_impacto_e_voo_livre() {
        let mut rig = KickRig::load().unwrap();
        let mut flight = AerodynamicFlight::new();
        rig.time_scale = 1.0; // Executa em tempo real 1.0x para teste rápido

        // Dispara o movimento da perna
        rig.toggle_playback();
        assert!(rig.playing);

        // Avança o rig até o impacto ocorrer e a perna atingir a bola
        let dt = 0.005;
        let mut reached_flight = false;

        for _ in 0..200 {
            rig.advance(dt);

            // Simula a lógica de step_aerodynamic_flight
            if !flight.in_flight {
                let impact_occurred = rig.impact.is_some();
                let contact_force = rig.foot_ball_contact_force();
                let ball_speed = rig.ball_speed();

                if impact_occurred && ball_speed > 0.8 && (contact_force < 0.1 || rig.phase >= 0.85) {
                    let pos_bevy = mujoco_to_bevy(rig.ball_position());
                    let vel_bevy = mujoco_to_bevy(rig.ball_velocity());
                    let omega_bevy = mujoco_to_bevy(rig.ball_angular_velocity());

                    flight.in_flight = true;
                    flight.handover_done = true;
                    flight.kin = BallKinematics::new(pos_bevy, vel_bevy, omega_bevy);
                    flight.launch_speed = vel_bevy.length();
                    flight.launch_spin = omega_bevy.length();
                    flight.max_speed = flight.launch_speed;
                    flight.initial_pos = pos_bevy;
                }
            } else {
                flight.advance(dt * rig.time_scale, &CANONICAL_FOOTBALL);
                let pos_mj = bevy_to_mujoco(flight.kin.pos);
                let vel_mj = bevy_to_mujoco(flight.kin.vel);
                let omega_mj = bevy_to_mujoco(flight.kin.omega);
                rig.set_ball_state(pos_mj, vel_mj, omega_mj);
                reached_flight = true;
                break;
            }
        }

        assert!(rig.impact.is_some(), "Impacto deveria ser registrado durante o chute");
        assert!(reached_flight, "Deveria alcançar a transição para voo aerodinâmico livre");
        assert!(flight.in_flight);
        assert!(flight.launch_speed > 0.0);
    }

    #[test]
    pub fn todos_os_presets_de_chute_convertem_gol_realista() {
        use crate::biomecanica::rig::KickPreset;

        let mut rig = KickRig::load().unwrap();
        let mut flight = AerodynamicFlight::new();

        for preset in [
            KickPreset::InstepDrive,
            KickPreset::InsideCurve,
            KickPreset::OutsideCurl,
            KickPreset::ChipLoft,
        ] {
            rig.apply_preset(preset);
            rig.reset();
            flight.reset(rig.ball_position());

            let outcome = simulate_kick_to_goal(&mut rig, &mut flight);
            assert!(
                outcome.is_scored(),
                "Preset {:?} deveria converter gol realista em z = 18.0 m, mas obteve {:?}",
                preset,
                outcome
            );

            let GoalOutcome::Scored {
                cross_x,
                cross_y,
                entry_speed,
                ..
            } = outcome
            else {
                unreachable!()
            };

            let r_ball = CANONICAL_FOOTBALL.radius;
            assert!(
                cross_x.abs() <= GOAL_HALF_WIDTH - r_ball,
                "Preset {:?} cruzou fora da largura útil do gol: x = {:.3} m",
                preset,
                cross_x
            );
            assert!(
                cross_y >= r_ball && cross_y <= GOAL_HEIGHT - r_ball,
                "Preset {:?} cruzou fora da altura útil do gol: y = {:.3} m",
                preset,
                cross_y
            );
            assert!(
                flight.launch_speed >= 20.0 && flight.launch_speed <= 32.0,
                "Preset {:?} deve ter velocidade de lançamento realista (20-32 m/s), obteve {:.2} m/s",
                preset,
                flight.launch_speed
            );
            assert!(
                entry_speed >= 14.0,
                "Preset {:?} deve entrar no gol com velocidade firme (>= 14 m/s), obteve {:.2} m/s",
                preset,
                entry_speed
            );
            assert_eq!(
                flight.condition.completed_bounce_count, 0,
                "Preset {:?} deve entrar diretamente na baliza em voo aéreo limpo (0 quiques antes da linha)",
                preset
            );
        }
    }

    #[test]
    pub fn presets_produzem_assinaturas_aerodinamicas_distintas_no_gol() {
        use crate::biomecanica::rig::KickPreset;

        let mut rig = KickRig::load().unwrap();
        let mut flight = AerodynamicFlight::new();

        let mut run_preset = |preset: KickPreset| -> (AerodynamicFlight, GoalOutcome) {
            rig.apply_preset(preset);
            rig.reset();
            flight.reset(rig.ball_position());
            let outcome = simulate_kick_to_goal(&mut rig, &mut flight);
            (flight.clone(), outcome)
        };

        let (f_instep, out_instep) = run_preset(KickPreset::InstepDrive);
        let (f_inside, out_inside) = run_preset(KickPreset::InsideCurve);
        let (f_outside, out_outside) = run_preset(KickPreset::OutsideCurl);
        let (f_chip, out_chip) = run_preset(KickPreset::ChipLoft);

        let GoalOutcome::Scored {
            cross_x: x_instep,
            entry_speed: v_instep,
            ..
        } = out_instep
        else {
            panic!("InstepDrive falhou: {:?}", out_instep);
        };
        let GoalOutcome::Scored {
            cross_x: x_inside,
            lateral_curve_m: curve_inside,
            ..
        } = out_inside
        else {
            panic!("InsideCurve falhou: {:?}", out_inside);
        };
        let GoalOutcome::Scored {
            cross_x: x_outside,
            lateral_curve_m: curve_outside,
            ..
        } = out_outside
        else {
            panic!("OutsideCurl falhou: {:?}", out_outside);
        };
        let GoalOutcome::Scored {
            cross_y: y_chip, ..
        } = out_chip
        else {
            panic!("ChipLoft falhou: {:?}", out_chip);
        };

        // 1. InstepDrive: regime supercrítico de alta potência (> 26 m/s) e tiro centralizado
        assert!(
            f_instep.launch_speed > 26.0,
            "InstepDrive deve atingir alta potência (> 26 m/s), obteve {:.2} m/s",
            f_instep.launch_speed
        );
        assert_eq!(f_instep.regime(), AerodynamicRegime::Supercritical);
        assert!(
            v_instep > 19.5 && x_instep.abs() < 0.5,
            "InstepDrive deve entrar rápido ({:.1} m/s) e próximo ao centro (x={:.2} m)",
            v_instep,
            x_instep
        );

        // 2. InsideCurve (Chapa) vs OutsideCurl (Trivela): sidespins e curvas Magnus opostas
        assert!(
            f_inside.kin.omega.y > 10.0 && curve_inside > 0.50,
            "InsideCurve deve ter sidespin positivo ({:.1} rad/s) e curva Magnus positiva ({:+.2} m)",
            f_inside.kin.omega.y,
            curve_inside
        );
        assert!(
            f_outside.kin.omega.y < -10.0 && curve_outside < -0.40,
            "OutsideCurl deve ter sidespin negativo ({:.1} rad/s) e curva Magnus negativa ({:+.2} m)",
            f_outside.kin.omega.y,
            curve_outside
        );
        assert!(
            x_inside > 0.8 && x_outside < -1.0,
            "InsideCurve (x={:+.2} m) e OutsideCurl (x={:+.2} m) devem finalizar em lados opostos do gol",
            x_inside,
            x_outside
        );

        // 3. ChipLoft (Cavadinha): maior velocidade vertical inicial e entrada alta sob o travessão
        assert!(
            f_chip.initial_vel.y > 8.5
                && f_chip.initial_vel.y > f_inside.initial_vel.y
                && f_chip.initial_vel.y > f_outside.initial_vel.y,
            "ChipLoft deve ter a maior componente vertical de lançamento (vy0 = {:.2} m/s)",
            f_chip.initial_vel.y
        );
        assert!(
            y_chip > 1.50,
            "ChipLoft deve cruzar em arco elevado sob o travessão (y = {:.2} m)",
            y_chip
        );
    }
}
