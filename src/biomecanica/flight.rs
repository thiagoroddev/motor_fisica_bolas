//! Acoplamento e integração contínua do voo aerodinâmico da bola a 240 Hz (TASK-RF-017).
//!
//! Conecta o impacto articular multi-corpo do pé/chuteira no MuJoCo ao solver físico contínuo
//! de alta precisão do Bevy (`src/physics/solver.rs`), aplicando:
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
    /// Tempo total acumulado em voo aerodinâmico livre (s).
    pub flight_time: f64,
    /// Acumulador de tempo para subpassos fixos a 240 Hz.
    accumulator: f64,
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
            flight_time: 0.0,
            accumulator: 0.0,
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
        self.flight_time = 0.0;
        self.accumulator = 0.0;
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

    /// Avança a integração física contínua por um intervalo de tempo em segundos.
    pub fn advance(&mut self, dt: f64, profile: &BallProfile) {
        if !self.in_flight {
            return;
        }

        self.accumulator += dt.clamp(0.0, 0.2);
        while self.accumulator + 1e-12 >= FIXED_DT {
            step_single_ball(
                profile,
                &mut self.kin,
                &mut self.condition,
                &mut self.gpu_deform,
                &self.planes,
                &self.env,
                FIXED_DT,
                true,
            );
            self.flight_time += FIXED_DT;
            self.accumulator -= FIXED_DT;
        }

        let speed = self.kin.vel.length();
        self.max_speed = self.max_speed.max(speed);
        self.distance_traveled = (self.kin.pos - self.initial_pos).length();
    }
}

/// Sistema Bevy que coordena o ciclo de vida do voo aerodinâmico e o hand-off do MuJoCo.
pub fn step_aerodynamic_flight(
    time: Res<Time>,
    mut rig: ResMut<KickRig>,
    mut flight: ResMut<AerodynamicFlight>,
) {
    // Se a simulação do rig estiver resetada ou parada em preparação
    if !rig.playing {
        if rig.preparing && flight.in_flight {
            flight.reset(rig.ball_position());
        }
        return;
    }

    // 1. Detecção da separação pé-bola e realização do hand-off
    if !flight.in_flight {
        let impact_occurred = rig.impact.is_some();
        let contact_force = rig.foot_ball_contact_force();
        let ball_speed = rig.ball_speed();

        // O hand-off ocorre quando o impacto começou, a bola ganhou velocidade
        // e a força de contato com o pé zerou/diminuiu significativamente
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
            flight.flight_time = 0.0;
            flight.accumulator = 0.0;
        }
    }

    // 2. Integração contínua e retro-alimentação ao MuJoCo
    if flight.in_flight {
        let sim_dt = time.delta_secs_f64().clamp(0.0, 0.1) * rig.time_scale;
        flight.advance(sim_dt, &CANONICAL_FOOTBALL);

        // Atualiza a bola no MuJoCo para sincronizar visuais, malha e rastro de gizmos
        let pos_mj = bevy_to_mujoco(flight.kin.pos);
        let vel_mj = bevy_to_mujoco(flight.kin.vel);
        let omega_mj = bevy_to_mujoco(flight.kin.omega);
        rig.set_ball_state(pos_mj, vel_mj, omega_mj);
    }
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
}
