use std::f64::consts::PI;

use super::math::DVec3;
use super::profile::BallProfile;
use super::solver::{
    ArticulatedStriker, BallCondition, BallGpuDeformation, BallKinematics, apply_articulated_strike,
};

// ============================================================================
// 1. ARQUITETURA GERAL DOS INTERATORES FÍSICOS (PESSOAS, PERNAS, MÃOS, TACOS, RAQUETES)
// ============================================================================

/// Perfil de escala antropométrica do agente (Adulto vs. Criança)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AgentAgeGroup {
    /// Adulto (~75 kg, 1.78m): massa efetiva de perna 1.8..3.2 kg, velocidade máxima de chute ~28-32 m/s
    Adult,
    /// Criança (~32 kg, 1.35m): massa efetiva de perna 0.6..1.2 kg, velocidade máxima de chute ~14-18 m/s
    Child,
}

impl AgentAgeGroup {
    pub fn name(self) -> &'static str {
        match self {
            Self::Adult => "Adulto (75 kg)",
            Self::Child => "Crianca (32 kg)",
        }
    }

    /// Multiplicador da massa efetiva do membro em relação ao adulto padrão
    pub fn effective_mass_scale(self) -> f64 {
        match self {
            Self::Adult => 1.0,
            Self::Child => 0.38,
        }
    }
}

/// Tipo de membro ou equipamento que interage com a bola (futuro sistema completo + presets atuais)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InteractorTool {
    /// Soltar em queda livre (velocidade zero, apenas gravidade)
    FreeDrop,
    /// Lançamento direto calibrado (arremesso manual ou máquina de lançamento com direção, força e spin exatos)
    DirectLaunch,
    /// Chute com o peito do pé (Instep Kick - alta transferência de energia)
    FootInstep,
    /// Chute de chapa / parte interna do pé (Side-foot pass / Embaixadinha controlada)
    FootInside,
    /// Chute de trivela / parte externa (Outside-foot swerve)
    FootOutside,
    /// Bico da chuteira (Toe poke - menor estabilidade, menor área)
    FootToe,
    /// Canela (Shin - baixa restituição, amortecido)
    Shin,
    /// Coxa (Thigh - amortecimento macio para domínio/embaixadinha)
    Thigh,
    /// Raquete com cordas ou borracha (Tênis / Ping-Pong - alta restituição tangencial e efeito)
    Racket,
    /// Taco rígido cilíndrico/plano (Beisebol / Softbol / Golfe - altíssima rigidez)
    BatOrClub,
}

impl InteractorTool {
    pub const ALL: [Self; 10] = [
        Self::FreeDrop,
        Self::DirectLaunch,
        Self::FootInstep,
        Self::FootInside,
        Self::FootOutside,
        Self::FootToe,
        Self::Shin,
        Self::Thigh,
        Self::Racket,
        Self::BatOrClub,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::FreeDrop => "1. Soltar (Queda Livre v=0)",
            Self::DirectLaunch => "2. Lancar Direto (Vetor + Spin Exato)",
            Self::FootInstep => "3. Chute Peito do Pe (Potencia)",
            Self::FootInside => "4. Chapa do Pe / Embaixadinha",
            Self::FootOutside => "5. Chute de Trivela (Excentrico)",
            Self::FootToe => "6. Chute de Bico",
            Self::Shin => "7. Canelada (Baixo COR)",
            Self::Thigh => "8. Dominio na Coxa (Amortecido)",
            Self::Racket => "9. Raquete (Alto Grip Tangencial)",
            Self::BatOrClub => "10. Taco / Bastao Rigido",
        }
    }

    /// Parâmetros biomecânicos/materiais de referência:
    /// `(massa_efetiva_base_kg, anatomical_cor_factor, surface_friction, tangential_restitution, default_stiffness)`
    pub fn base_properties(self) -> (f64, f64, f64, f64, f64) {
        match self {
            Self::FreeDrop | Self::DirectLaunch => (0.0, 1.0, 0.0, 0.0, 1.0),
            Self::FootInstep => (2.50, 1.00, 0.68, 0.38, 0.90),
            Self::FootInside => (2.10, 0.88, 0.65, 0.35, 0.80),
            Self::FootOutside => (2.30, 0.94, 0.72, 0.42, 0.88),
            Self::FootToe => (1.70, 0.76, 0.55, 0.25, 0.70),
            Self::Shin => (2.80, 0.48, 0.45, 0.15, 0.50),
            Self::Thigh => (3.50, 0.60, 0.52, 0.20, 0.40),
            Self::Racket => (0.32, 1.08, 0.82, 0.62, 0.95),
            Self::BatOrClub => (0.85, 1.05, 0.38, 0.20, 0.98),
        }
    }
}

// ============================================================================
// 2. CONFIGURAÇÃO DO LANÇADOR / CALIBRADOR INTERATIVO 3D
// ============================================================================

/// Estrutura unificada que controla a posição inicial, altura, direção, velocidade/força,
/// rotação 3D (Topspin/Backspin, Sidespin, Gyrospin) e excentricidade de batida.
#[derive(Debug, Clone)]
pub struct BallLaunchConfig {
    /// Posição X/Z de origem na sala e altura Y (metros, ex: 2.00m para teste FIFA)
    pub spawn_pos: DVec3,
    /// Ângulo horizontal de mira (Yaw em graus: 0° = +Z para o fundo da sala)
    pub yaw_deg: f64,
    /// Ângulo vertical de lançamento (Pitch em graus: 0° = horizontal, +90° = para cima, -90° = para baixo)
    pub pitch_deg: f64,
    /// Velocidade de lançamento ou velocidade do membro golpeador (m/s)
    pub speed_m_s: f64,
    /// Topspin (+) / Backspin (-) em RPM
    pub topspin_rpm: f64,
    /// Sidespin (efeito lateral: + curva para a esquerda/direita) em RPM
    pub sidespin_rpm: f64,
    /// Gyrospin (rotação em torno do eixo da velocidade) em RPM
    pub gyrospin_rpm: f64,
    /// Perfil etário (Adulto vs Criança) quando usando membro/chute biomecânico
    pub agent_age: AgentAgeGroup,
    /// Tipo de interação selecionada (Queda Livre, Lançamento Direto, Chute, Embaixadinha, Raquete, Taco)
    pub tool: InteractorTool,
    /// Rigidez articular do tornozelo/punho (0.0 = frouxo/amortecido, 1.0 = totalmente travado)
    pub joint_stiffness: f64,
    /// Offset horizontal excêntrico na bola (-1.0 a +1.0 do raio R: gera efeito via braço de alavanca b x F_n)
    pub eccentric_horizontal_ratio: f64,
    /// Offset vertical excêntrico na bola (-1.0 a +1.0 do raio R: bate embaixo para levantar ou em cima)
    pub eccentric_vertical_ratio: f64,
}

impl Default for BallLaunchConfig {
    fn default() -> Self {
        Self {
            // Começa no centro da sala a 2.00 m de altura livre da base (y = 2.00 + R = 2.11m)
            spawn_pos: DVec3::new(0.0, 2.11, -1.8),
            yaw_deg: 0.0,
            pitch_deg: 12.0,
            speed_m_s: 16.0,
            topspin_rpm: 0.0,
            sidespin_rpm: 450.0,
            gyrospin_rpm: 0.0,
            agent_age: AgentAgeGroup::Adult,
            tool: InteractorTool::DirectLaunch,
            joint_stiffness: 0.90,
            eccentric_horizontal_ratio: 0.0,
            eccentric_vertical_ratio: 0.0,
        }
    }
}

impl BallLaunchConfig {
    /// Direção unitária 3D da mira a partir de `yaw_deg` e `pitch_deg`
    pub fn aim_direction(&self) -> DVec3 {
        let yaw = self.yaw_deg.to_radians();
        let pitch = self.pitch_deg.to_radians();
        let cos_p = pitch.cos();
        DVec3::new(yaw.sin() * cos_p, pitch.sin(), yaw.cos() * cos_p).normalize_or_zero()
    }

    /// Base ortonormal da mira: `(forward, right, up)`
    pub fn aim_basis(&self) -> (DVec3, DVec3, DVec3) {
        let forward = self.aim_direction();
        let yaw = self.yaw_deg.to_radians();
        let right = DVec3::new(yaw.cos(), 0.0, -yaw.sin()).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        (forward, right, up)
    }

    /// Vetor de velocidade angular inicial `omega` (rad/s) no espaço do mundo a partir dos RPMs configurados
    pub fn configured_omega_rad_s(&self) -> DVec3 {
        let (forward, right, up) = self.aim_basis();
        let rpm_to_rad = 2.0 * PI / 60.0;
        // Topspin: gira em torno de +right (para que omega x forward aponte para baixo -up)
        // Sidespin: gira em torno de +up (para que omega x forward aponte para a lateral)
        // Gyrospin: gira em torno de +forward
        right * (self.topspin_rpm * rpm_to_rad)
            + up * (self.sidespin_rpm * rpm_to_rad)
            + forward * (self.gyrospin_rpm * rpm_to_rad)
    }

    /// Executa o disparo/soltura na bola aplicando o modo selecionado (`FreeDrop`, `DirectLaunch` ou Golpe Biomecânico)
    pub fn execute_on_ball(
        &self,
        profile: &BallProfile,
        kin: &mut BallKinematics,
        cond: &mut BallCondition,
        gpu_deform: &mut BallGpuDeformation,
    ) {
        *kin = BallKinematics::new(self.spawn_pos, DVec3::ZERO, DVec3::ZERO);
        *gpu_deform = BallGpuDeformation::default();
        cond.in_continuous_contact = false;
        cond.contact_timer = 0.0;
        cond.contact_approach_speed = 0.0;
        cond.contact_max_delta = 0.0;
        cond.contact_peak_accel_g = 0.0;
        cond.last_contact_duration = profile.typical_contact_time;
        cond.last_impact_speed = 0.0;
        cond.last_rebound_speed = 0.0;
        cond.last_effective_cor = 0.0;
        cond.last_max_compression = 0.0;
        cond.last_peak_accel_g = 0.0;
        cond.completed_bounce_count = 0;

        match self.tool {
            InteractorTool::FreeDrop => {
                // Apenas solta a bola do repouso absoluto na altura escolhida (mas permite testar spin inicial se desejado)
                kin.vel = DVec3::ZERO;
                kin.omega = self.configured_omega_rad_s();
            }
            InteractorTool::DirectLaunch => {
                // Define velocidade e rotação iniciais diretamente
                kin.vel = self.aim_direction() * self.speed_m_s;
                kin.omega = self.configured_omega_rad_s();
            }
            _ => {
                // Constrói o golpeador biomecânico (Adulto/Criança + Membro/Equipamento + Excentricidade)
                let (base_mass, cor_factor, friction, e_tan, _) = self.tool.base_properties();
                let m_eff = base_mass * self.agent_age.effective_mass_scale();
                let (forward, right, up) = self.aim_basis();

                let h_off = self.eccentric_horizontal_ratio.clamp(-0.85, 0.85) * profile.radius;
                let v_off = self.eccentric_vertical_ratio.clamp(-0.85, 0.85) * profile.radius;
                let radial_sq =
                    (profile.radius * profile.radius - h_off * h_off - v_off * v_off).max(0.0004);
                let back_dist = radial_sq.sqrt();

                // Ponto de impacto na casca traseira da bola deslocado por (h_off, v_off)
                let contact_point =
                    kin.pos - forward * back_dist + right * h_off + up * v_off;

                let striker = ArticulatedStriker {
                    contact_point_world: contact_point,
                    striker_normal_world: forward,
                    striker_velocity: forward * self.speed_m_s,
                    effective_mass_kg: m_eff,
                    joint_stiffness: self.joint_stiffness,
                    anatomical_cor_factor: cor_factor,
                    surface_friction: friction,
                    tangential_restitution: e_tan,
                };

                apply_articulated_strike(profile, kin, cond, gpu_deform, &striker);
                // Soma também qualquer spin manual adicional configurado no painel
                kin.omega += self.configured_omega_rad_s();
            }
        }
    }
}
