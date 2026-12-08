use std::f64::consts::PI;

use super::body_contact::{BodyImpact, BodyShape, ContactBodies, ContactBody, ShapeContact, ShapeHit};
use super::math::{det, DQuat, DVec3};
use super::profile::*;

// ============================================================================
// 1. COMPONENTES BEVY ECS: SEPARAÇÃO HOT vs. COLD + BUFFER GPU DE DEFORMAÇÃO
// ============================================================================

/// HOT COMPONENT (`f64`): Acessado a cada sub-passo da física (`FixedUpdate`).
/// Alinhado e enxuto para caber na cache L1/L2 durante `par_iter_mut()`.
#[derive(Debug, Clone, Copy)]
pub struct BallKinematics {
    pub pos: DVec3,
    pub vel: DVec3,
    pub rot: DQuat,
    pub omega: DVec3,
    /// Estado no início do `FixedUpdate` para interpolação visual suave no `Update`
    pub prev_pos: DVec3,
    pub prev_rot: DQuat,
    /// Eixo de simetria/costura principal no espaço local da bola (padrão: +Y)
    pub local_seam_axis: DVec3,
    pub is_sleeping: bool,
    pub is_grounded: bool,
    pub ground_normal: DVec3,
}

impl BallKinematics {
    pub fn new(pos: DVec3, vel: DVec3, omega: DVec3) -> Self {
        Self {
            pos,
            vel,
            rot: DQuat::IDENTITY,
            omega,
            prev_pos: pos,
            prev_rot: DQuat::IDENTITY,
            local_seam_axis: DVec3::Y,
            is_sleeping: false,
            is_grounded: false,
            ground_normal: DVec3::Y,
        }
    }

    #[inline]
    pub fn save_previous_step(&mut self) {
        self.prev_pos = self.pos;
        self.prev_rot = self.rot;
    }

    #[inline]
    pub fn world_seam_axis(&self) -> DVec3 {
        self.rot.mul_vec3(self.local_seam_axis).normalize_or_zero()
    }
}

/// COLD COMPONENT: Estado físico de variação lenta, termodinâmica, ruído de esteira e multiplicadores de calibração ao vivo.
#[derive(Debug, Clone, Copy)]
pub struct BallCondition {
    /// Pressão manométrica atual (bar)
    pub gauge_pressure_bar: f64,
    /// Temperatura interna/material (°C)
    pub temperature_c: f64,
    /// Umidade absorvida na capa (0.0 = seca, 1.0 = encharcada)
    pub moisture_ratio: f64,
    /// Estado de amassado plástico (para cascas finas)
    pub is_dented: bool,
    /// Estado vetorial do processo Ornstein-Uhlenbeck para knuckleball ("folha seca")
    pub ou_wake_state: DVec3,
    /// Semente pseudo-aleatória determinística por bola (Xorshift64*)
    pub rng_state: u64,
    /// Multiplicador ao vivo sobre o COR base (1.00 = nominal)
    pub cor_scale: f64,
    /// Multiplicador ao vivo sobre a perda de COR em alta velocidade (1.00 = curva nominal; >1.0 amortece mais quedas altas; <1.0 quica mais em quedas altas)
    pub high_speed_cor_loss_scale: f64,
    /// Multiplicador ao vivo sobre o Arrasto Aerodinâmico Cd (1.00 = nominal)
    pub drag_scale: f64,
    /// Ganho de impulso e aceleração na volta proporcional ao amassamento (delta_max / R).
    /// Quanto mais a bola amassa no impacto, maior o efeito catapulta da pressão pneumática + membrana.
    pub squash_impulse_boost: f64,
    /// Contatos contínuos viscoelásticos em andamento, na ordem em que começaram; só os
    /// `contact_count` primeiros valem
    pub contacts: [PlaneContact; MAX_PLANE_CONTACTS],
    pub contact_count: usize,
    /// Maior velocidade de entrada entre os contatos já encerrados do encadeamento atual (contatos
    /// que se sucedem sem a bola soltar de todos os planos): só o maior vira o último quique
    pub chain_peak_approach_speed: f64,
    /// Duração total do último contato registrado (segundos, nominal ~0.0095 s = 9.5 ms)
    pub last_contact_duration: f64,
    /// Velocidade normal de entrada do último quique concluído (m/s)
    pub last_impact_speed: f64,
    /// Velocidade normal de saída após descompressão completa do último quique (m/s)
    pub last_rebound_speed: f64,
    /// COR efetivo real (v_sai / v_imp) do último quique concluído
    pub last_effective_cor: f64,
    /// Compressão máxima (m) registrada no último quique concluído
    pub last_max_compression: f64,
    /// Pico de aceleração de retorno (em Gs) no último quique concluído
    pub last_peak_accel_g: f64,
    /// Contador de quiques concluídos no piso
    pub completed_bounce_count: u32,
}

/// Contatos simultâneos que a bola sustenta: o canto de uma sala tem três planos (piso e duas
/// paredes); o quarto é folga para conjuntos de planos inclinados.
pub const MAX_PLANE_CONTACTS: usize = 4;

/// Estado de um contato contínuo com um plano. Cada plano tocado guarda a própria compressão e o
/// próprio retorno, como no multi-contato por penalidade do DEM (TASK-BG-003).
#[derive(Debug, Clone, Copy, Default)]
pub struct PlaneContact {
    /// Índice do plano em contato
    pub plane_idx: usize,
    /// Cronômetro acumulado deste contato (segundos)
    pub timer: f64,
    /// Velocidade normal de entrada (m/s)
    pub approach_speed: f64,
    /// Amassamento máximo atingido neste contato (m)
    pub max_delta: f64,
    /// Pico de aceleração de retorno na fase de descompressão (em múltiplos de G)
    pub peak_accel_g: f64,
    /// Força elástica da mola tangencial com histórico, só no passo de cena (TASK-RF-027): a
    /// bola sozinha usa o atrito por velocidade e deixa este campo em zero.
    pub tangent_spring_force: DVec3,
    /// Maior rigidez tangencial deste contato (a mola da cena não amolece na descarga)
    pub tangent_stiffness: f64,
}

impl BallCondition {
    /// A bola está na fase de contato contínuo viscoelástico com o solo ou uma parede.
    pub fn in_continuous_contact(&self) -> bool {
        self.contact_count > 0
    }

    pub fn from_profile(profile: &BallProfile, seed: u64) -> Self {
        let gauge_pressure_bar = match profile.pneumatic {
            PneumaticModel::Pressurized { p_nominal_bar, .. } => p_nominal_bar,
            PneumaticModel::NonPressurized => 0.0,
        };
        Self {
            gauge_pressure_bar,
            temperature_c: 20.0,
            moisture_ratio: 0.0,
            is_dented: false,
            ou_wake_state: DVec3::ZERO,
            rng_state: seed.max(1),
            cor_scale: 1.0,
            high_speed_cor_loss_scale: 1.0,
            drag_scale: 1.0,
            // A bola de sorteio é borracha maciça: não tem a catapulta pneumática que o ganho por
            // amassamento representa, e a tabela de restituição dela já é a restituição da bola
            // (TASK-RF-025). As outras bolas seguem calibradas com o ganho de 0.48.
            squash_impulse_boost: match profile.category {
                BallCategory::LotteryDraw => 0.0,
                _ => 0.48,
            },
            contacts: [PlaneContact::default(); MAX_PLANE_CONTACTS],
            contact_count: 0,
            chain_peak_approach_speed: 0.0,
            last_contact_duration: profile.typical_contact_time,
            last_impact_speed: 0.0,
            last_rebound_speed: 0.0,
            last_effective_cor: 0.0,
            last_max_compression: 0.0,
            last_peak_accel_g: 0.0,
            completed_bounce_count: 0,
        }
    }

    /// Atualiza a pressão interna em função da mudança de temperatura (Lei de Gay-Lussac)
    pub fn set_temperature(&mut self, profile: &BallProfile, new_temp_c: f64) {
        if let PneumaticModel::Pressurized {
            p_nominal_bar,
            temp_pressure_coeff,
            ..
        } = profile.pneumatic
        {
            // P_abs(T) = P_abs(20°C) * (1 + beta * (T - 20))
            let p_atm = 1.01325;
            let p_abs_20 = p_nominal_bar + p_atm;
            let p_abs_new = p_abs_20 * (1.0 + temp_pressure_coeff * (new_temp_c - 20.0));
            self.gauge_pressure_bar = (p_abs_new - p_atm).max(0.0);
        }
        self.temperature_c = new_temp_c;
    }

    /// Gerador Gaussiano determinístico rápido (Box-Muller via Xorshift64*) sem alocação
    #[inline]
    pub fn next_gaussian(&mut self) -> f64 {
        fn next_u64(state: &mut u64) -> u64 {
            let mut x = *state;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            *state = x;
            x.wrapping_mul(0x2545F4914F6CDD1D)
        }
        let u1 =
            ((next_u64(&mut self.rng_state) >> 11) as f64 + 0.5) * (1.0 / 9007199254740992.0);
        let u2 =
            ((next_u64(&mut self.rng_state) >> 11) as f64 + 0.5) * (1.0 / 9007199254740992.0);
        (-2.0 * det::ln(u1)).sqrt() * det::cos(2.0 * PI * u2)
    }
}

/// GPU COMPONENT (`f32`): Enviado ao Vertex Shader via Uniform/Storage Buffer para amassamento visual.
/// Suporta até 4 planos simultâneos `[nx, ny, nz, h = R - delta]`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BallGpuDeformation {
    pub contact_planes: [[f32; 4]; 4],
    pub active_count: usize,
    pub visual_hold_timer: [f32; 4],
}

impl BallGpuDeformation {
    pub fn register_contact(&mut self, normal_world: DVec3, radius: f64, delta: f64) {
        if delta <= 1e-5 {
            return;
        }
        let h = (radius - delta).max(radius * 0.48) as f32;
        let nx = normal_world.x as f32;
        let ny = normal_world.y as f32;
        let nz = normal_world.z as f32;
        let plane = [nx, ny, nz, h];

        // Reutiliza o slot se já houver contato ativo com a mesma orientação de plano
        for i in 0..self.active_count {
            let p = self.contact_planes[i];
            if p[0] * nx + p[1] * ny + p[2] * nz > 0.95 {
                self.contact_planes[i] = plane;
                self.visual_hold_timer[i] = 0.015;
                return;
            }
        }

        let idx = if self.active_count < 4 {
            let i = self.active_count;
            self.active_count += 1;
            i
        } else {
            0
        };
        self.contact_planes[idx] = plane;
        self.visual_hold_timer[idx] = 0.015;
    }

    pub fn decay(&mut self, radius: f32, dt: f32) {
        let mut write = 0;
        for i in 0..self.active_count {
            self.visual_hold_timer[i] -= dt;
            if self.visual_hold_timer[i] > 0.0 {
                let h = self.contact_planes[i][3];
                self.contact_planes[i][3] = h + (radius - h) * (dt * 120.0).min(1.0);
                self.contact_planes[write] = self.contact_planes[i];
                self.visual_hold_timer[write] = self.visual_hold_timer[i];
                write += 1;
            }
        }
        for i in write..4 {
            self.contact_planes[i] = [0.0, 1.0, 0.0, radius];
            self.visual_hold_timer[i] = 0.0;
        }
        self.active_count = write;
    }
}

// ============================================================================
// 2. AMBIENTE ATMOSFÉRICO, VENTO E CATÁLOGO DE SUPERFÍCIES
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct FluidEnvironment {
    pub air_density: f64,
    pub dynamic_viscosity: f64,
    pub gravity: DVec3,
    pub wind_top_velocity: DVec3,
    pub wind_ref_height: f64,
    pub wind_gradient_exponent: f64,
}

impl Default for FluidEnvironment {
    fn default() -> Self {
        Self {
            air_density: 1.204,
            dynamic_viscosity: 1.81e-5,
            gravity: DVec3::new(0.0, -9.80665, 0.0),
            wind_top_velocity: DVec3::ZERO,
            wind_ref_height: 10.0,
            wind_gradient_exponent: 0.20,
        }
    }
}

impl FluidEnvironment {
    #[inline]
    pub fn wind_at_height(&self, y: f64) -> DVec3 {
        if self.wind_top_velocity.length_squared() < 1e-12 || self.wind_ref_height <= 1e-6 {
            return self.wind_top_velocity;
        }
        let ratio = (y / self.wind_ref_height).clamp(0.05, 1.0);
        self.wind_top_velocity * det::powf(ratio, self.wind_gradient_exponent)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SurfaceMaterial {
    pub name: &'static str,
    pub cor_retention: f64,
    pub mu_static: f64,
    pub mu_kinetic: f64,
    pub tangential_retention: f64,
    pub rolling_resistance_mult: f64,
}

pub const SURFACE_RIGID_CONCRETE: SurfaceMaterial = SurfaceMaterial {
    name: "Concreto Polido / Aço Rígido (Teste FIFA / Sala 3x3x3m)",
    cor_retention: 1.00,
    mu_static: 0.75,
    mu_kinetic: 0.58,
    tangential_retention: 1.00,
    rolling_resistance_mult: 1.00,
};

pub const SURFACE_NATURAL_TURF: SurfaceMaterial = SurfaceMaterial {
    name: "Gramado Natural Oficial FIFA (Grama 25mm)",
    cor_retention: 0.80,            // Reduz o quique em relação ao concreto
    mu_static: 0.68,
    mu_kinetic: 0.52,
    tangential_retention: 0.65,
    rolling_resistance_mult: 6.25,  // 6.25 * 0.008 = C_rr 0.050 na grama natural
};

#[derive(Debug, Clone, Copy)]
pub struct CollisionPlane {
    pub normal: DVec3,
    pub offset: f64,
    pub material: SurfaceMaterial,
}

impl CollisionPlane {
    pub fn flat_ground(material: SurfaceMaterial) -> [Self; 1] {
        [Self {
            normal: DVec3::Y,
            offset: 0.0,
            material,
        }]
    }

    pub fn room_box(width: f64, height: f64, depth: f64, material: SurfaceMaterial) -> [Self; 6] {
        let hw = width * 0.5;
        let hd = depth * 0.5;
        [
            Self {
                normal: DVec3::new(0.0, 1.0, 0.0),
                offset: 0.0,
                material,
            },
            Self {
                normal: DVec3::new(0.0, -1.0, 0.0),
                offset: -height,
                material,
            },
            Self {
                normal: DVec3::new(1.0, 0.0, 0.0),
                offset: -hw,
                material,
            },
            Self {
                normal: DVec3::new(-1.0, 0.0, 0.0),
                offset: -hw,
                material,
            },
            Self {
                normal: DVec3::new(0.0, 0.0, 1.0),
                offset: -hd,
                material,
            },
            Self {
                normal: DVec3::new(0.0, 0.0, -1.0),
                offset: -hd,
                material,
            },
        ]
    }
}

// ============================================================================
// 3. INTERPOLAÇÃO LINEAR POR PARTES (LUT SOLVER)
// ============================================================================

#[inline]
pub fn sample_lut(lut: &[(f64, f64)], x: f64) -> f64 {
    if lut.is_empty() {
        return 0.0;
    }
    if x <= lut[0].0 {
        return lut[0].1;
    }
    let last = lut.len() - 1;
    if x >= lut[last].0 {
        return lut[last].1;
    }
    for window in lut.windows(2) {
        let (x0, y0) = window[0];
        let (x1, y1) = window[1];
        if x >= x0 && x <= x1 {
            let t = if (x1 - x0).abs() > 1e-12 {
                (x - x0) / (x1 - x0)
            } else {
                0.0
            };
            return y0 + t * (y1 - y0);
        }
    }
    lut[last].1
}

// ============================================================================
// 4. SOLVER AERODINÂMICO UNIFICADO (DRAG, MAGNUS, WAKE/KNUCKLE & SPIN DECAY)
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct AeroForces {
    pub drag_force: DVec3,
    pub magnus_force: DVec3,
    pub wake_force: DVec3,
    pub spin_decay_torque: DVec3,
    pub reynolds: f64,
    pub spin_ratio: f64,
    pub cd: f64,
    pub cl: f64,
}

pub fn compute_drag_coefficient(
    profile: &BallProfile,
    condition: &BallCondition,
    v_rel_mag: f64,
    reynolds: f64,
    spin_ratio: f64,
    v_rel_dir: DVec3,
    seam_axis_world: DVec3,
) -> f64 {
    let base_cd = match profile.drag {
        DragModel::SpeedLUT {
            lut,
            spin_drag_slope,
        } => sample_lut(lut, v_rel_mag) + spin_drag_slope * spin_ratio,
        DragModel::ReynoldsLUT {
            lut,
            spin_drag_slope,
            seam_anisotropy_delta_cd,
        } => {
            let cd_re = sample_lut(lut, reynolds);
            let cos_seam = v_rel_dir.dot(seam_axis_world).abs();
            let seam_mod = seam_anisotropy_delta_cd * (0.5 - cos_seam * cos_seam);
            cd_re + spin_drag_slope * spin_ratio + seam_mod
        }
    };

    let dent_mult = if condition.is_dented { 1.28 } else { 1.0 };
    let moisture_mult = 1.0 + 0.04 * condition.moisture_ratio;

    (base_cd * dent_mult * moisture_mult * condition.drag_scale).max(0.02)
}

pub fn compute_magnus_coefficient(
    profile: &BallProfile,
    reynolds: f64,
    spin_ratio_perp: f64,
) -> f64 {
    if spin_ratio_perp <= 1e-8 {
        return 0.0;
    }
    match profile.magnus {
        MagnusModel::LinearClamped { slope, cl_max } => (slope * spin_ratio_perp).min(cl_max),
        MagnusModel::ExponentialSaturation { cl_max, s_char } => {
            cl_max * (1.0 - det::exp(-spin_ratio_perp / s_char.max(1e-6)))
        }
        MagnusModel::PowerLaw {
            coeff,
            exponent,
            cl_max,
        } => (coeff * det::powf(spin_ratio_perp, exponent)).min(cl_max),
        MagnusModel::RationalSaturation { gain_a, damping_b } => {
            (gain_a * spin_ratio_perp) / (1.0 + damping_b * spin_ratio_perp)
        }
        MagnusModel::BiLinear {
            s_split,
            cl_at_split,
            slope_high,
            cl_max,
        } => {
            if spin_ratio_perp <= s_split {
                (cl_at_split / s_split.max(1e-6)) * spin_ratio_perp
            } else {
                (cl_at_split + slope_high * (spin_ratio_perp - s_split)).min(cl_max)
            }
        }
        MagnusModel::ReverseAndMain {
            re_reverse_min,
            re_reverse_max,
            s_reverse_max,
            cl_reverse_peak,
            slope,
            cl_max,
        } => {
            if reynolds >= re_reverse_min
                && reynolds <= re_reverse_max
                && spin_ratio_perp < s_reverse_max
            {
                let phase = PI * (spin_ratio_perp / s_reverse_max);
                return cl_reverse_peak * det::sin(phase);
            }
            (slope * spin_ratio_perp).min(cl_max)
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "keeps the profile, state, environment, kinematics, and wake inputs explicit at this physics boundary",
)]
pub fn compute_low_spin_wake_force(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    env: &FluidEnvironment,
    v_rel: DVec3,
    v_rel_mag: f64,
    reynolds: f64,
    spin_ratio: f64,
    dt: f64,
) -> DVec3 {
    if v_rel_mag < 2.0 {
        return DVec3::ZERO;
    }

    let v_hat = v_rel * (1.0 / v_rel_mag);
    let up_ref = if v_hat.y.abs() < 0.9 {
        DVec3::Y
    } else {
        DVec3::X
    };
    let u1 = v_hat.cross(up_ref).normalize_or_zero();
    let u2 = v_hat.cross(u1).normalize_or_zero();

    let q_dyn_area = 0.5 * env.air_density * v_rel_mag * v_rel_mag * profile.area;

    match profile.low_spin_wake {
        LowSpinWakeModel::None => DVec3::ZERO,

        LowSpinWakeModel::BandpassCoefficient {
            cf_max,
            v_min,
            v_max,
            s_cutoff,
            strouhal,
        } => {
            if v_rel_mag < v_min || v_rel_mag > v_max || spin_ratio > s_cutoff {
                return DVec3::ZERO;
            }
            let v_mid = 0.5 * (v_min + v_max);
            let v_half = 0.5 * (v_max - v_min);
            let v_window = (1.0 - det::powi((v_rel_mag - v_mid) / v_half, 2)).max(0.0);
            let s_window = (1.0 - det::powi(spin_ratio / s_cutoff, 2)).max(0.0);
            let cf = cf_max * v_window * s_window;

            let freq = strouhal * v_rel_mag / (2.0 * profile.radius);
            let tau = (1.0 / freq.max(0.5)).max(0.05);
            let decay = det::exp(-dt / tau);
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x =
                condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y =
                condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_mag = q_dyn_area * cf;
            u1 * (f_mag * condition.ou_wake_state.x) + u2 * (f_mag * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::OrnsteinUhlenbeckForceRMS {
            f_rms_newtons,
            tau_corr_sec,
            v_min,
            v_max,
            omega_cutoff_rad_s,
        } => {
            let omega_mag = kin.omega.length();
            if v_rel_mag < v_min || v_rel_mag > v_max || omega_mag > omega_cutoff_rad_s {
                return DVec3::ZERO;
            }
            let spin_suppression = (1.0 - det::powi(omega_mag / omega_cutoff_rad_s, 2)).max(0.0);
            let decay = det::exp(-dt / tau_corr_sec.max(0.01));
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x =
                condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y =
                condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_amp = f_rms_newtons * spin_suppression;
            u1 * (f_amp * condition.ou_wake_state.x) + u2 * (f_amp * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::GaussianReynoldsFloat {
            cf_peak,
            re_center,
            re_width,
            s_char,
            strouhal,
        } => {
            let re_factor = det::exp(-det::powi((reynolds - re_center) / re_width.max(1.0), 2));
            let spin_factor = det::exp(-det::powi(spin_ratio / s_char.max(1e-4), 2));
            let cf = cf_peak * re_factor * spin_factor;
            if cf < 1e-4 {
                return DVec3::ZERO;
            }
            let freq = strouhal * v_rel_mag / (2.0 * profile.radius);
            let tau = (1.0 / freq.max(0.5)).max(0.05);
            let decay = det::exp(-dt / tau);
            let sigma = (1.0 - decay * decay).sqrt();
            condition.ou_wake_state.x =
                condition.ou_wake_state.x * decay + sigma * condition.next_gaussian();
            condition.ou_wake_state.y =
                condition.ou_wake_state.y * decay + sigma * condition.next_gaussian();

            let f_mag = q_dyn_area * cf;
            u1 * (f_mag * condition.ou_wake_state.x) + u2 * (f_mag * condition.ou_wake_state.y)
        }

        LowSpinWakeModel::DeterministicSeamWake {
            cl_seam_amp,
            lobe_order,
            omega_cutoff_rad_s,
        } => {
            let omega_mag = kin.omega.length();
            if omega_mag > omega_cutoff_rad_s {
                return DVec3::ZERO;
            }
            let spin_suppression = (1.0 - det::powi(omega_mag / omega_cutoff_rad_s, 2)).max(0.0);
            let seam_world = kin.world_seam_axis();
            let angle_1 = det::atan2(seam_world.dot(u1), seam_world.dot(v_hat));
            let angle_2 = det::atan2(seam_world.dot(u2), seam_world.dot(v_hat));
            let n = lobe_order as f64;
            let cl_y = cl_seam_amp * spin_suppression * det::sin(n * angle_1);
            let cl_z = cl_seam_amp * spin_suppression * det::cos(n * angle_2);
            u1 * (q_dyn_area * cl_y) + u2 * (q_dyn_area * cl_z)
        }
    }
}

pub fn compute_air_spin_decay_rate(
    profile: &BallProfile,
    env: &FluidEnvironment,
    v_rel_mag: f64,
    omega: DVec3,
) -> DVec3 {
    let omega_mag = omega.length();
    if omega_mag < 1e-8 {
        return DVec3::ZERO;
    }
    match profile.spin_decay_air {
        SpinDecayModel::ExponentialTimeConstant { tau_sec } => omega * (-1.0 / tau_sec.max(0.1)),
        SpinDecayModel::QuadraticDrag { c_omega } => omega * (-c_omega * omega_mag),
        SpinDecayModel::VelocityCoupled { c_spin } => {
            let coeff = (c_spin * env.air_density * profile.area * profile.radius * profile.radius)
                / profile.inertia.max(1e-12);
            omega * (-coeff * v_rel_mag)
        }
        SpinDecayModel::LinearPlusQuadratic {
            alpha_lin,
            beta_quad,
        } => omega * (-(alpha_lin + beta_quad * omega_mag)),
    }
}

pub fn evaluate_aerodynamics(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    env: &FluidEnvironment,
    dt: f64,
) -> AeroForces {
    let wind = env.wind_at_height(kin.pos.y);
    let v_rel = kin.vel - wind;
    let v_rel_mag = v_rel.length();

    if v_rel_mag < 1e-5 {
        return AeroForces {
            drag_force: DVec3::ZERO,
            magnus_force: DVec3::ZERO,
            wake_force: DVec3::ZERO,
            spin_decay_torque: compute_air_spin_decay_rate(profile, env, 0.0, kin.omega)
                * profile.inertia,
            reynolds: 0.0,
            spin_ratio: 0.0,
            cd: 0.0,
            cl: 0.0,
        };
    }

    let v_rel_dir = v_rel * (1.0 / v_rel_mag);
    let diameter = 2.0 * profile.radius;
    let reynolds = (env.air_density * v_rel_mag * diameter) / env.dynamic_viscosity;

    // Decomposição crucial do spin:
    // omega_parallel = (omega . v_hat) * v_hat (Gyrospin -> NÃO gera Magnus)
    // omega_perp = omega - omega_parallel      (Sidespin / Topspin / Backspin -> GERA Magnus)
    let omega_parallel = v_rel_dir * kin.omega.dot(v_rel_dir);
    let omega_perp = kin.omega - omega_parallel;

    let omega_mag = kin.omega.length();
    let omega_perp_mag = omega_perp.length();

    let spin_ratio_total = (omega_mag * profile.radius) / v_rel_mag;
    let spin_ratio_perp = (omega_perp_mag * profile.radius) / v_rel_mag;

    let seam_world = kin.world_seam_axis();

    // 1. Arrasto (Drag)
    let cd = compute_drag_coefficient(
        profile,
        condition,
        v_rel_mag,
        reynolds,
        spin_ratio_total,
        v_rel_dir,
        seam_world,
    );
    let q_dyn_area = 0.5 * env.air_density * v_rel_mag * v_rel_mag * profile.area;
    let drag_force = -v_rel_dir * (q_dyn_area * cd);

    // 2. Sustentação Magnus (F_M na direção de omega_perp x v_rel)
    let cl = compute_magnus_coefficient(profile, reynolds, spin_ratio_perp);
    let magnus_dir = omega_perp.cross(v_rel).normalize_or_zero();
    let magnus_force = magnus_dir * (q_dyn_area * cl);

    // 3. Esteira Instável de Baixo Giro (Knuckleball / Folha Seca)
    let wake_force = compute_low_spin_wake_force(
        profile,
        kin,
        condition,
        env,
        v_rel,
        v_rel_mag,
        reynolds,
        spin_ratio_total,
        dt,
    );

    // 4. Decaimento de Spin no Ar
    let d_omega_dt = compute_air_spin_decay_rate(profile, env, v_rel_mag, kin.omega);
    let spin_decay_torque = d_omega_dt * profile.inertia;

    AeroForces {
        drag_force,
        magnus_force,
        wake_force,
        spin_decay_torque,
        reynolds,
        spin_ratio: spin_ratio_total,
        cd,
        cl,
    }
}

// ============================================================================
// 5. MODELO ESTRUTURAL DE COMPRESSÃO MÁXIMA E COR EFETIVO (TERMO-PNEUMÁTICO)
// ============================================================================

pub fn compute_effective_cor(
    profile: &BallProfile,
    condition: &BallCondition,
    surface: &SurfaceMaterial,
    v_n_impact: f64,
) -> f64 {
    if condition.is_dented {
        return 0.18;
    }

    let cor_low_speed = profile
        .cor_vs_speed
        .first()
        .map(|p| p.1)
        .unwrap_or(0.85);
    let lut_cor = sample_lut(profile.cor_vs_speed, v_n_impact);
    // Permite calibrar ao vivo o quanto o COR cai em impactos de alta velocidade (quedas muito altas!)
    let speed_loss = (cor_low_speed - lut_cor).max(0.0) * condition.high_speed_cor_loss_scale;
    let base_cor = (cor_low_speed - speed_loss) * condition.cor_scale;

    let (pressure_delta, temp_delta) = match profile.pneumatic {
        PneumaticModel::Pressurized {
            p_nominal_bar,
            cor_pressure_slope,
            temp_cor_slope,
            ..
        } => {
            let dp = (condition.gauge_pressure_bar - p_nominal_bar) * cor_pressure_slope;
            let dt = (condition.temperature_c - 20.0) * temp_cor_slope;
            (dp, dt)
        }
        PneumaticModel::NonPressurized => (0.0, 0.0),
    };

    let moisture_penalty = -0.03 * condition.moisture_ratio;
    let ball_cor = (base_cor + pressure_delta + temp_delta + moisture_penalty).clamp(0.10, 0.96);

    (ball_cor * surface.cor_retention).clamp(0.05, 0.96)
}

pub fn evaluate_structural_deformation(
    profile: &BallProfile,
    condition: &mut BallCondition,
    m_eff_normal: f64,
    v_n_impact: f64,
) -> (f64, f64) {
    let e_kin = 0.5 * m_eff_normal * v_n_impact * v_n_impact;
    if e_kin <= 1e-9 {
        return (0.0, 0.0);
    }

    match profile.deformation {
        DeformationModel::PneumaticMembrane {
            k_membrane,
            alpha_p,
            exponent,
            ..
        } => {
            let p_ratio = match profile.pneumatic {
                PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                    (condition.gauge_pressure_bar / p_nominal_bar).max(0.2)
                }
                _ => 1.0,
            };
            let k_eff = k_membrane * (1.0 + alpha_p * (p_ratio - 1.0)).max(0.3);
            let n_plus_1 = exponent + 1.0;
            let delta = det::powf((n_plus_1 * e_kin) / k_eff, 1.0 / n_plus_1);
            let f_peak = k_eff * det::powf(delta, exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::SolidViscoelasticCore {
            k_hertz, exponent, ..
        } => {
            let n_plus_1 = exponent + 1.0;
            let delta = det::powf((n_plus_1 * e_kin) / k_hertz, 1.0 / n_plus_1);
            let f_peak = k_hertz * det::powf(delta, exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::ThinShellBuckling {
            k_linear,
            k_cubic,
            buckling_threshold_m,
            ..
        } => {
            let delta_lin = (2.0 * e_kin / k_linear).sqrt();
            let f_peak = k_linear * delta_lin + k_cubic * det::powi(delta_lin, 3);
            if delta_lin > buckling_threshold_m {
                condition.is_dented = true;
            }
            (delta_lin.min(profile.max_visual_compression), f_peak)
        }

        DeformationModel::ElastomerPowerLaw {
            k_ref,
            delta_ref,
            exponent,
            hard_limit_m,
            ..
        } => {
            let k_power = k_ref / det::powf(delta_ref, exponent - 1.0);
            let n_plus_1 = exponent + 1.0;
            let delta = det::powf((n_plus_1 * e_kin) / k_power, 1.0 / n_plus_1)
                .min(hard_limit_m);
            let f_peak = k_power * det::powf(delta, exponent);
            (delta.min(profile.max_visual_compression), f_peak)
        }
    }
}

// ============================================================================
// 6. SOLVER UNIFICADO DE IMPACTO OBLÍQUO, BIOMECÂNICA DE CHUTE E TORQUE EXCÊNTRICO
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct ArticulatedStriker {
    pub contact_point_world: DVec3,
    pub striker_normal_world: DVec3,
    pub striker_velocity: DVec3,
    pub effective_mass_kg: f64,
    pub joint_stiffness: f64,
    pub anatomical_cor_factor: f64,
    pub surface_friction: f64,
    pub tangential_restitution: f64,
}

#[expect(
    clippy::too_many_arguments,
    reason = "keeps ball state, contact geometry, masses, and impact coefficients explicit at the contact solver boundary",
)]
pub fn resolve_oblique_impact(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    contact_normal: DVec3,
    lever_arm_b: DVec3,
    collider_point_vel: DVec3,
    other_inv_mass: f64,
    effective_cor_n: f64,
    mu_s: f64,
    mu_k: f64,
    e_tangential: f64,
) -> (DVec3, DVec3, f64) {
    let n = contact_normal.normalize_or_zero();

    let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
    let v_rel = v_ball_contact - collider_point_vel;

    let v_rel_n = v_rel.dot(n);
    if v_rel_n >= -1e-6 {
        return (DVec3::ZERO, DVec3::ZERO, 0.0);
    }
    let v_n_approach = -v_rel_n;

    let inv_m_ball = 1.0 / profile.mass;
    let inv_i_ball = 1.0 / profile.inertia;

    // Acoplamento rotacional normal para impacto excêntrico: |(b x n)|^2 / I
    let b_cross_n = lever_arm_b.cross(n);
    let rot_coupling_n = b_cross_n.length_squared() * inv_i_ball;
    let inv_m_eff_n = inv_m_ball + other_inv_mass + rot_coupling_n;
    let m_eff_n = 1.0 / inv_m_eff_n;

    // 1. Impulso Normal (J_n)
    let j_n_mag = (1.0 + effective_cor_n) * v_n_approach * m_eff_n;
    let j_n_vec = n * j_n_mag;

    // 2. Deformação estrutural e registro no buffer do Vertex Shader
    let (delta_max, _f_peak) =
        evaluate_structural_deformation(profile, condition, m_eff_n, v_n_approach);
    let radial_dir = (-lever_arm_b).normalize_or_zero();
    let deform_normal = if radial_dir.length_squared() > 0.5 {
        radial_dir
    } else {
        n
    };
    gpu_deform.register_contact(deform_normal, profile.radius, delta_max);

    // 3. Impulso Tangencial (Stick/Grip vs. Slip Coulomb)
    let v_rel_t = v_rel - n * v_rel_n;
    let v_t_mag = v_rel_t.length();

    let j_t_vec = if v_t_mag > 1e-7 {
        let t_hat = v_rel_t * (1.0 / v_t_mag);

        let b_cross_t = lever_arm_b.cross(t_hat);
        let inv_m_eff_t = inv_m_ball + other_inv_mass + b_cross_t.length_squared() * inv_i_ball;
        let m_eff_t = 1.0 / inv_m_eff_t;

        let j_t_stick = (1.0 + e_tangential) * v_t_mag * m_eff_t;
        let j_t_coulomb_max = mu_s * j_n_mag;

        let j_t_mag = if j_t_stick <= j_t_coulomb_max {
            j_t_stick
        } else {
            (mu_k * j_n_mag).min(j_t_stick)
        };

        -t_hat * j_t_mag
    } else {
        DVec3::ZERO
    };

    // 4. Atualização Linear e Angular (incluindo Torque Normal Excêntrico b x J_n!)
    let total_impulse = j_n_vec + j_t_vec;
    kin.vel += total_impulse * inv_m_ball;

    let angular_impulse = lever_arm_b.cross(total_impulse);
    kin.omega += angular_impulse * inv_i_ball;

    kin.is_sleeping = false;
    (j_n_vec, j_t_vec, delta_max)
}

pub fn apply_articulated_strike(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    striker: &ArticulatedStriker,
) -> (DVec3, DVec3, f64) {
    let lever_arm_b = striker.contact_point_world - kin.pos;
    let n = striker.striker_normal_world.normalize_or_zero();
    let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
    let v_n_impact = -(v_ball_contact - striker.striker_velocity).dot(n);
    if v_n_impact <= 0.0 {
        return (DVec3::ZERO, DVec3::ZERO, 0.0);
    }

    let stiffness_retention = 0.35 + 0.61 * striker.joint_stiffness.clamp(0.0, 1.0);
    let temp_surface = SurfaceMaterial {
        name: "ArticulatedStriker",
        cor_retention: stiffness_retention * striker.anatomical_cor_factor,
        mu_static: striker.surface_friction,
        mu_kinetic: striker.surface_friction * 0.82,
        tangential_retention: 1.0,
        rolling_resistance_mult: 1.0,
    };

    let e_n = compute_effective_cor(profile, condition, &temp_surface, v_n_impact);
    let mu_s = 0.5 * (profile.static_friction_base + striker.surface_friction);
    let mu_k = 0.5 * (profile.kinetic_friction_base + striker.surface_friction * 0.82);
    let e_t = 0.5 * (profile.tangential_restitution + striker.tangential_restitution);
    let other_inv_mass = if striker.effective_mass_kg > 1e-4 {
        1.0 / striker.effective_mass_kg
    } else {
        0.0
    };

    resolve_oblique_impact(
        profile,
        kin,
        condition,
        gpu_deform,
        n,
        lever_arm_b,
        striker.striker_velocity,
        other_inv_mass,
        e_n,
        mu_s,
        mu_k,
        e_t,
    )
}

// ============================================================================
// 7. CCD ANALÍTICO (TIME OF IMPACT EXATO) E SPATIAL HASH GRID O(1)
// ============================================================================

#[inline]
pub fn analytical_toi_sphere_plane(
    pos: DVec3,
    vel: DVec3,
    radius: f64,
    plane: &CollisionPlane,
    dt: f64,
) -> Option<f64> {
    let v_n = plane.normal.dot(vel);
    if v_n >= -1e-9 {
        return None;
    }
    let dist_center = plane.normal.dot(pos) - plane.offset;
    let gap = dist_center - radius;

    if gap <= 0.0 {
        return Some(0.0);
    }

    let t_star = -gap / v_n;
    if t_star >= 0.0 && t_star <= dt {
        Some(t_star)
    } else {
        None
    }
}

#[inline]
pub fn analytical_toi_sphere_sphere(
    p1: DVec3,
    v1: DVec3,
    r1: f64,
    p2: DVec3,
    v2: DVec3,
    r2: f64,
    dt: f64,
) -> Option<f64> {
    let dp = p1 - p2;
    let dv = v1 - v2;
    let r_sum = r1 + r2;

    let b = dp.dot(dv);
    if b >= -1e-9 {
        return None;
    }

    let c = dp.length_squared() - r_sum * r_sum;
    if c <= 0.0 {
        return Some(0.0);
    }

    let a = dv.length_squared();
    if a < 1e-12 {
        return None;
    }

    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }

    let t_star = (-b - disc.sqrt()) / a;
    if t_star >= 0.0 && t_star <= dt {
        Some(t_star)
    } else {
        None
    }
}

pub struct SpatialHashGrid {
    pub inv_cell_size: f64,
    pub buckets: Vec<Vec<usize>>,
    pub num_buckets: usize,
}

impl SpatialHashGrid {
    pub fn new(cell_size: f64, num_buckets: usize) -> Self {
        let mut buckets = Vec::with_capacity(num_buckets);
        for _ in 0..num_buckets {
            buckets.push(Vec::with_capacity(8));
        }
        Self {
            inv_cell_size: 1.0 / cell_size.max(0.05),
            buckets,
            num_buckets,
        }
    }

    #[inline]
    fn hash_coords(&self, ix: i32, iy: i32, iz: i32) -> usize {
        let h = (ix as usize).wrapping_mul(73856093)
            ^ (iy as usize).wrapping_mul(19349663)
            ^ (iz as usize).wrapping_mul(83492791);
        h % self.num_buckets
    }

    #[inline]
    pub fn clear(&mut self) {
        for b in &mut self.buckets {
            b.clear();
        }
    }

    #[inline]
    pub fn insert(&mut self, index: usize, pos: DVec3) {
        let ix = (pos.x * self.inv_cell_size).floor() as i32;
        let iy = (pos.y * self.inv_cell_size).floor() as i32;
        let iz = (pos.z * self.inv_cell_size).floor() as i32;
        let bucket = self.hash_coords(ix, iy, iz);
        self.buckets[bucket].push(index);
    }

    pub fn query_neighbors(&self, pos: DVec3, out_candidates: &mut Vec<usize>) {
        out_candidates.clear();
        let cx = (pos.x * self.inv_cell_size).floor() as i32;
        let cy = (pos.y * self.inv_cell_size).floor() as i32;
        let cz = (pos.z * self.inv_cell_size).floor() as i32;

        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    let bucket = self.hash_coords(cx + dx, cy + dy, cz + dz);
                    for &cand in &self.buckets[bucket] {
                        if !out_candidates.contains(&cand) {
                            out_candidates.push(cand);
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// 8. TRANSIÇÃO SLIP-TO-ROLL, ROLAMENTO CONTÍNUO E SLEEPING
// ============================================================================

pub fn step_ground_rolling_and_sleep(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &BallCondition,
    surface: &SurfaceMaterial,
    env: &FluidEnvironment,
    dt: f64,
) {
    if !kin.is_grounded {
        return;
    }

    let n = kin.ground_normal;
    let v_n = kin.vel.dot(n);
    if v_n < 0.0 {
        kin.vel -= n * v_n;
    }

    let v_tangent = kin.vel - n * kin.vel.dot(n);
    let r_vec = -n * profile.radius;
    let v_slip = v_tangent + kin.omega.cross(r_vec);
    let v_slip_mag = v_slip.length();

    let g_normal = (-env.gravity.dot(n)).max(0.0);
    let normal_load = profile.mass * g_normal;

    let mut in_pure_roll = v_slip_mag <= 1e-5;

    // 1. Sincronização de Escorregamento para Rolamento Puro (Slip -> Roll)
    if v_slip_mag > 1e-5 {
        let slip_dir = v_slip * (1.0 / v_slip_mag);
        let mu_k = 0.5 * (profile.kinetic_friction_base + surface.mu_kinetic);
        let slip_decel = (1.0 + 1.0 / profile.inertia_factor) * mu_k * g_normal;
        let max_dv_slip = slip_decel * dt;

        if v_slip_mag <= max_dv_slip {
            // Fração exata de perda translacional na transição Slip -> Roll: 1 / (1 + 1/alpha) = alpha / (1 + alpha)
            // Pois delta_v = J/m e R * delta_omega = J*R^2 / (alpha*m*R^2) = delta_v / alpha,
            // logo delta_v * (1 + 1/alpha) = v_slip => delta_v = v_slip / (1 + 1/alpha)!
            let linear_correction = v_slip * (1.0 / (1.0 + 1.0 / profile.inertia_factor));
            kin.vel -= linear_correction;
            let v_t_new = kin.vel - n * kin.vel.dot(n);
            let omega_axial = n * kin.omega.dot(n);
            let omega_roll = n.cross(v_t_new) * (1.0 / profile.radius);
            kin.omega = omega_roll + omega_axial;
            in_pure_roll = true;
        } else {
            let f_friction = -slip_dir * (mu_k * normal_load);
            kin.vel += f_friction * (dt / profile.mass);
            let torque = r_vec.cross(f_friction);
            kin.omega += torque * (dt / profile.inertia);
        }
    }

    // 2. Resistência ao Rolamento Contínua + Arrasto Aerodinâmico no Solo
    let v_t_curr = kin.vel - n * kin.vel.dot(n);
    let speed_t = v_t_curr.length();
    if speed_t > 1e-6 {
        let pressure_rr_mult = match profile.pneumatic {
            PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                det::powf(p_nominal_bar / condition.gauge_pressure_bar.max(0.15), 0.35)
            }
            _ => 1.0,
        };
        let c_rr =
            profile.rolling_resistance_base * surface.rolling_resistance_mult * pressure_rr_mult;
        let decel_rr = c_rr * g_normal;

        // Inclui arrasto aerodinâmico residual durante o rolamento em alta velocidade
        let aero_drag_decel =
            (0.5 * env.air_density * speed_t * speed_t * profile.area * 0.35) / profile.mass;

        let new_speed = (speed_t - (decel_rr + aero_drag_decel) * dt).max(0.0);
        kin.vel = v_t_curr * (new_speed / speed_t);

        if in_pure_roll {
            let omega_axial = n * kin.omega.dot(n);
            let omega_roll = n.cross(kin.vel) * (1.0 / profile.radius);
            kin.omega = omega_roll + omega_axial;
        }
    }

    // 3. Decaimento de Spin Axial ("Pião" no solo: omega_z)
    let omega_axial_val = kin.omega.dot(n);
    if omega_axial_val.abs() > 1e-5 {
        let sign = omega_axial_val.signum();
        let decayed = (omega_axial_val.abs()
            - profile.axial_spin_decay_ground * surface.mu_kinetic * dt)
            .max(0.0);
        let omega_perp = kin.omega - n * omega_axial_val;
        kin.omega = omega_perp + n * (sign * decayed);
    }

    // 4. Integra posição e rotação no plano de rolamento
    kin.pos += kin.vel * dt;
    kin.rot = kin.rot.integrate_angular_velocity(kin.omega, dt);

    // 5. Critério de Repouso (Sleep Threshold)
    let v_sq = kin.vel.length_squared();
    let w_tangential_sq = det::powi(kin.omega.length() * profile.radius, 2);
    let thresh_sq = profile.sleep_velocity_threshold * profile.sleep_velocity_threshold * 0.04;
    if v_sq < thresh_sq && w_tangential_sq < thresh_sq {
        kin.vel = DVec3::ZERO;
        kin.omega = DVec3::ZERO;
        kin.is_sleeping = true;
    }
}

/// Mola não-linear progressiva do contato contínuo, com a rigidez da bola na pressão atual.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ContactSpring {
    pub(crate) k_eff: f64,
    pub(crate) exponent: f64,
}

impl ContactSpring {
    pub(crate) fn of(profile: &BallProfile, condition: &BallCondition) -> Self {
        let (k_eff, exponent) = match profile.deformation {
            DeformationModel::PneumaticMembrane {
                k_membrane,
                alpha_p,
                exponent,
                ..
            } => {
                let p_ratio = match profile.pneumatic {
                    PneumaticModel::Pressurized { p_nominal_bar, .. } if p_nominal_bar > 1e-4 => {
                        (condition.gauge_pressure_bar / p_nominal_bar).max(0.2)
                    }
                    _ => 1.0,
                };
                (
                    k_membrane * (1.0 + alpha_p * (p_ratio - 1.0)).max(0.3),
                    exponent,
                )
            }
            DeformationModel::SolidViscoelasticCore {
                k_hertz, exponent, ..
            } => (k_hertz, exponent),
            DeformationModel::ThinShellBuckling { k_linear, .. } => (k_linear, 1.0),
            DeformationModel::ElastomerPowerLaw {
                k_ref,
                delta_ref,
                exponent,
                ..
            } => (k_ref / det::powf(delta_ref, exponent - 1.0), exponent),
        };
        Self { k_eff, exponent }
    }

    /// Avalia a força elástica não-linear progressiva:
    /// Fase 1 (v_n < 0, descendo/amassando): armazena energia cinética no amassamento pneumático + membrana.
    /// Fase 2 (v_n >= 0, subindo/voltando): libera o impulso de retorno com ganho de aceleração proporcional ao amassamento máximo (delta_max / R).
    #[expect(
        clippy::too_many_arguments,
        reason = "estado do contato e da bola que a mola consulta a cada meio micro-passo"
    )]
    pub(crate) fn force(
        &self,
        profile: &BallProfile,
        material: &SurfaceMaterial,
        delta_pos: f64,
        v_n: f64,
        max_delta: f64,
        v_n_imp: f64,
        cond: &BallCondition,
    ) -> f64 {
        if delta_pos <= 0.0 {
            return 0.0;
        }
        let s = (delta_pos / profile.radius).clamp(0.0, 0.65);
        // Endurecimento progressivo: compressão adiabática do ar interno + tensão da membrana esférica
        let progressive_stiffening = 1.0 + 1.6 * s + 4.5 * s * s;
        let d_pow = if (self.exponent - 1.5).abs() < 1e-12 {
            delta_pos * delta_pos.sqrt()
        } else {
            det::powf(delta_pos, self.exponent)
        };
        let f_elastic = self.k_eff * d_pow * progressive_stiffening;

        if v_n < 0.0 {
            // Fase de Compressão (amassando a bola)
            f_elastic
        } else {
            // Fase de Retorno / Descompressão (impulso de volta)
            let e_return = return_restitution(profile, cond, material, v_n_imp, max_delta);
            (e_return * e_return) * f_elastic
        }
    }

    /// Rigidez normal linearizada da mola sob a carga normal `f_normal`: n·F/δ, com δ a
    /// deformação que a lei de potência pede para essa carga. Usa a carga inteira, suporte
    /// incluído, porque a bola apoiada no piso tem a deformação real que o suporte representa.
    pub(crate) fn linear_stiffness_for_load(&self, f_normal: f64) -> f64 {
        if f_normal <= 0.0 || self.k_eff <= 0.0 {
            return 0.0;
        }
        let ratio = f_normal / self.k_eff;
        let delta = if (self.exponent - 1.5).abs() < 1e-12 {
            let c = det::cbrt(ratio);
            c * c
        } else {
            det::powf(ratio, 1.0 / self.exponent)
        };
        self.exponent * f_normal / delta.max(1e-12)
    }
}

/// Restituição da fase de retorno: o COR efetivo da bola na velocidade de entrada, mais o ganho
/// de catapulta por amassamento máximo (`delta_max / R`). Extraída de `ContactSpring::force` para
/// o contato entre bolas aplicar a mesma regra a cada bola do par (TASK-RF-027).
pub(crate) fn return_restitution(
    profile: &BallProfile,
    cond: &BallCondition,
    material: &SurfaceMaterial,
    v_n_imp: f64,
    max_delta: f64,
) -> f64 {
    let e_base = compute_effective_cor(profile, cond, material, v_n_imp);
    let s_max = (max_delta / profile.radius).clamp(0.0, 0.65);
    let s_excess = (s_max - 0.14).max(0.0);
    // Quanto mais a bola amassa (s_max), maior o ganho de restituição e aceleração na volta
    let squash_gain = cond.squash_impulse_boost * (0.25 * s_max + 1.35 * s_excess);
    let max_cor_cap = (0.96 + 0.25 * (cond.squash_impulse_boost - 0.35).max(0.0)).clamp(0.10, 1.15);
    (e_base + squash_gain * (1.0 - 0.45 * e_base)).clamp(0.05, max_cor_cap)
}

/// Corpos que a janela de micro-passos integra junto com a bola (TASK-RF-003).
struct BodyWindow<'a> {
    bodies: &'a mut ContactBodies,
    /// Aceleração linear e angular da aerodinâmica, constantes no subpasso
    aero_accel: DVec3,
    aero_alpha: DVec3,
}

/// Resolve os contatos contínuos viscoelásticos de duas fases (Compressão Progressiva + Retorno
/// Catapulta por Amassamento) usando integração Velocity-Verlet em micro-subpassos de ~20 µs.
///
/// Todo plano penetrado soma a sua mola, o seu suporte e o seu atrito, cada um com o próprio
/// `PlaneContact` (multi-contato por penalidade do DEM, TASK-BG-003). Um plano tocado no meio do
/// contato entra ali, com a penetração de um micro-passo. Quando o contato enxergava um plano só,
/// a bola num quique rasante no piso entrava até 16 cm na parede vizinha sem ser vista, e a mola
/// da parede devolvia uma energia que nunca tinha armazenado.
/// Retorna `(ainda_em_contato, tempo_consumido_s)`.
pub fn step_continuous_plane_contacts(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    env: &FluidEnvironment,
    dt: f64,
) -> (bool, f64) {
    integrate_contacts(profile, kin, condition, gpu_deform, planes, env, dt, None)
}

/// Laço de micro-passos do contato contínuo. Sem `window`, integra só os planos e para quando a
/// bola solta de todos. Com `window`, integra o `dt` inteiro com a aerodinâmica constante e os
/// corpos rígidos no mesmo laço: cada forma tocada soma a sua mola, o seu suporte e o seu atrito,
/// e o corpo recebe a força oposta nos mesmos meios micro-passos (TASK-RF-003).
#[expect(
    clippy::too_many_arguments,
    reason = "estado da bola, planos, ambiente, passo e a janela opcional de corpos"
)]
fn integrate_contacts(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    env: &FluidEnvironment,
    dt: f64,
    mut window: Option<BodyWindow<'_>>,
) -> (bool, f64) {
    // Planos que deixaram de existir (sala redimensionada, céu aberto) saem do contato.
    let mut contacts = condition.contacts;
    let mut count = 0;
    for i in 0..condition.contact_count {
        if contacts[i].plane_idx < planes.len() {
            contacts[count] = contacts[i];
            count += 1;
        }
    }
    if window.is_none() {
        let still_touching = contacts[..count].iter().any(|c| {
            let plane = &planes[c.plane_idx];
            profile.radius - (plane.normal.dot(kin.pos) - plane.offset) > 0.0
                || kin.vel.dot(plane.normal) < 0.0
        });
        if !still_touching {
            condition.contact_count = 0;
            return (false, 0.0);
        }
    }

    let n_sub = ((dt / 0.000020).ceil() as usize).clamp(8, 64);
    let dt_micro = dt / (n_sub as f64);
    let spring = ContactSpring::of(profile, condition);

    // Compensação do peso estático normal para que a gravidade não roube energia elástica durante os ~9.5 ms
    let g_vec = env.gravity;

    // Massa efetiva tangencial da casca esférica para travamento suave sem oscilação (no-slip clamp)
    let m_eff_t = 1.0 / (1.0 / profile.mass + (profile.radius * profile.radius) / profile.inertia);

    let mut elapsed = 0.0;
    let mut f_tangent = [DVec3::ZERO; MAX_PLANE_CONTACTS];

    for _ in 0..n_sub {
        release_separated_contacts(profile, kin, condition, planes, &mut contacts, &mut count);
        if let Some(w) = window.as_mut() {
            release_separated_shapes(profile, kin, w.bodies);
        }

        join_touched_planes(profile, kin, condition, planes, &mut contacts, &mut count);
        if let Some(w) = window.as_mut() {
            join_touched_shapes(profile, kin, w.bodies);
        } else if count == 0 {
            break;
        }

        let (f_total_0, torque_0) = plane_forces_first_half(
            profile,
            kin,
            condition,
            planes,
            &mut contacts[..count],
            &spring,
            g_vec,
            m_eff_t,
            dt_micro,
            &mut f_tangent,
            false,
        );
        let mut a_0 = f_total_0 * (1.0 / profile.mass) + g_vec;
        let mut alpha_0 = torque_0 * (1.0 / profile.inertia);
        if let Some(w) = window.as_mut() {
            let (force, torque) =
                shape_forces_first_half(profile, kin, condition, &spring, w.bodies, g_vec, dt_micro);
            a_0 += force * (1.0 / profile.mass) + w.aero_accel;
            alpha_0 += torque * (1.0 / profile.inertia) + w.aero_alpha;
        }

        // Passo Velocity-Verlet: avança posição e meio-passo de velocidade
        kin.pos += kin.vel * dt_micro + a_0 * (0.5 * dt_micro * dt_micro);
        let v_half = kin.vel + a_0 * (0.5 * dt_micro);
        kin.omega += alpha_0 * dt_micro;
        kin.rot = kin.rot.integrate_angular_velocity(kin.omega, dt_micro);

        // Reavalia força normal na nova posição para fechar o integrador simplético Velocity-Verlet
        let f_total_1 = plane_forces_second_half(
            profile,
            kin,
            condition,
            gpu_deform,
            planes,
            &mut contacts[..count],
            &spring,
            g_vec,
            v_half,
            dt_micro,
            &f_tangent,
        );
        let mut a_1 = f_total_1 * (1.0 / profile.mass) + g_vec;
        if let Some(w) = window.as_mut() {
            let force = shape_forces_second_half(
                profile, kin, condition, gpu_deform, &spring, w.bodies, g_vec, v_half, dt_micro,
            );
            a_1 += force * (1.0 / profile.mass) + w.aero_accel;
        }
        kin.vel = v_half + a_1 * (0.5 * dt_micro);
        elapsed += dt_micro;

        // Ao fim do último micro-passo, quem sobra ainda está penetrado ou se aproximando.
        release_separated_contacts(profile, kin, condition, planes, &mut contacts, &mut count);
        if let Some(w) = window.as_mut() {
            release_separated_shapes(profile, kin, w.bodies);
        } else if count == 0 {
            break;
        }
    }
    condition.contacts = contacts;
    condition.contact_count = count;

    let bodies_touching = window.is_some_and(|w| w.bodies.any_contact());
    (count > 0 || bodies_touching, elapsed)
}

/// Velocidade da bola no ponto mais próximo da forma, relativa ao ponto da forma ali (o corpo mais
/// o movimento próprio da forma).
fn relative_velocity_at(kin: &BallKinematics, radius: f64, body: &ContactBody, shape: &BodyShape, hit: &ShapeHit) -> DVec3 {
    kin.vel + kin.omega.cross(-hit.normal * radius) - body.shape_point_velocity(shape, hit.point)
}

/// Um corpo tocado começa o contato no micro-passo em que a bola o penetra.
fn join_touched_shapes(profile: &BallProfile, kin: &BallKinematics, bodies: &mut ContactBodies) {
    for body in &mut bodies.bodies {
        for k in 0..body.shapes.len() {
            if body.shapes[k].contact.is_some() {
                continue;
            }
            let hit = body.hit(&body.shapes[k].geometry, kin.pos, profile.radius);
            if hit.depth > 0.0 {
                let relative_velocity_in = relative_velocity_at(kin, profile.radius, body, &body.shapes[k], &hit);
                body.shapes[k].contact = Some(ShapeContact {
                    relative_velocity_in,
                    normal_in: hit.normal,
                    ..Default::default()
                });
                body.touched = true;
            }
        }
    }
}

/// Encerra os contatos em que a bola já saiu da forma e se afasta dela, e registra o impacto.
fn release_separated_shapes(profile: &BallProfile, kin: &BallKinematics, bodies: &mut ContactBodies) {
    let ContactBodies { bodies, last_impact, .. } = bodies;
    for body in bodies.iter_mut() {
        for k in 0..body.shapes.len() {
            let Some(contact) = body.shapes[k].contact else {
                continue;
            };
            let hit = body.hit(&body.shapes[k].geometry, kin.pos, profile.radius);
            // Bola a mais de um raio da forma: um dos dois foi reposicionado (reinício ou novo
            // lançamento) no meio do contato. Não houve impacto a registrar.
            if hit.depth < -profile.radius {
                body.shapes[k].contact = None;
                continue;
            }
            let v_n = relative_velocity_at(kin, profile.radius, body, &body.shapes[k], &hit).dot(hit.normal);
            if hit.depth > 0.0 || v_n < 0.0 || contact.timer <= 0.0 {
                continue;
            }
            let v_rel = contact.relative_velocity_in;
            let relative_speed = v_rel.length();
            let incidence_deg = if relative_speed > 1e-9 {
                det::acos((-contact.normal_in.dot(v_rel) / relative_speed).clamp(-1.0, 1.0)).to_degrees()
            } else {
                0.0
            };
            let j = contact.impulse_on_body;
            *last_impact = Some(BodyImpact {
                shape: body.shapes[k].geometry.name,
                incidence_deg,
                relative_speed,
                approach_speed: contact.approach_speed,
                duration_s: contact.timer,
                max_compression_m: contact.max_delta,
                ball_exit_speed: kin.vel.length(),
                ball_exit_spin_rpm: kin.omega.length() * 60.0 / (2.0 * PI),
                impulse_on_body: j,
                body_delta_v: det::hypot(j.x, j.z) * body.inv_mass,
                actuator_work_j: contact.actuator_work,
            });
            body.shapes[k].contact = None;
        }
    }
}

/// Peso que a forma sustenta quando a bola está por cima dela, como no piso.
pub(crate) fn support_force(profile: &BallProfile, gravity: DVec3, n: DVec3) -> f64 {
    (-gravity.dot(n)).max(0.0) * profile.mass
}

/// Primeira metade do micro-passo com os corpos: força e torque na bola, e o corpo avança a pose e
/// meia velocidade com a força oposta (Velocity-Verlet, como a bola).
fn shape_forces_first_half(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &BallCondition,
    spring: &ContactSpring,
    bodies: &mut ContactBodies,
    gravity: DVec3,
    dt_micro: f64,
) -> (DVec3, DVec3) {
    let (mut force_on_ball, mut torque_on_ball) = (DVec3::ZERO, DVec3::ZERO);
    for body in &mut bodies.bodies {
        let (mut force_on_body, mut torque_on_body) = (DVec3::ZERO, 0.0);
        for k in 0..body.shapes.len() {
            if body.shapes[k].contact.is_none() {
                continue;
            }
            let geometry = body.shapes[k].geometry;
            let hit = body.hit(&geometry, kin.pos, profile.radius);
            let n = hit.normal;
            let v_rel = relative_velocity_at(kin, profile.radius, body, &body.shapes[k], &hit);
            let v_actuated = body.actuated_velocity(&body.shapes[k], hit.point);
            let v_n = v_rel.dot(n);
            let v_rel_t = v_rel - n * v_n;
            let v_t_mag = v_rel_t.length();
            let t_hat = if v_t_mag > 1e-7 { v_rel_t * (1.0 / v_t_mag) } else { DVec3::ZERO };
            // Massa tangencial efetiva dos dois corpos no ponto de contato.
            let inv_m_eff_t = 1.0 / profile.mass
                + (profile.radius * profile.radius) / profile.inertia
                + body.inverse_mass_along(t_hat, hit.point);
            let r = hit.point - body.origin();
            let Some(contact) = body.shapes[k].contact.as_mut() else {
                continue;
            };
            if v_n < 0.0 {
                contact.approach_speed = contact.approach_speed.max(-v_n);
            }
            let delta_pos = hit.depth.max(0.0);
            contact.max_delta = contact.max_delta.max(delta_pos);
            let f_spring = spring.force(
                profile,
                &geometry.material,
                delta_pos,
                v_n,
                contact.max_delta,
                contact.approach_speed.max(0.1),
                condition,
            );
            let support = if delta_pos > 0.0 { support_force(profile, gravity, n) } else { 0.0 };
            let f_normal = f_spring + support;
            contact.peak_accel_g = contact.peak_accel_g.max((f_spring / profile.mass) / 9.80665);
            contact.f_tangent = if v_t_mag > 1e-7 {
                let mu_k = 0.5 * (profile.kinetic_friction_base + geometry.material.mu_kinetic);
                -t_hat * (mu_k * f_normal).min(v_t_mag / (inv_m_eff_t * dt_micro))
            } else {
                DVec3::ZERO
            };
            let f_contact = n * f_normal + contact.f_tangent;
            contact.impulse_on_body -= f_contact * (0.5 * dt_micro);
            // Potência do atuador: força na bola vezes a velocidade que ele dá à peça (TASK-RF-004).
            let work = f_contact.dot(v_actuated) * (0.5 * dt_micro);
            contact.actuator_work += work;
            bodies.actuator_work_j += work;
            force_on_ball += f_contact;
            torque_on_ball += (-n * profile.radius).cross(f_contact);
            force_on_body -= f_contact;
            torque_on_body -= r.z * f_contact.x - r.x * f_contact.z;
            // Marca todo micro-passo com força, não só o início: o contato dura mais que um passo
            // fixo, e quem integra o corpo fora daqui precisa da reação inteira.
            body.touched = true;
        }
        // Corpo no plano do piso: a parte vertical da reação vai para o piso.
        let accel = DVec3::new(force_on_body.x, 0.0, force_on_body.z) * body.inv_mass;
        body.x += body.vel.x * dt_micro + accel.x * (0.5 * dt_micro * dt_micro);
        body.z += body.vel.z * dt_micro + accel.z * (0.5 * dt_micro * dt_micro);
        body.vel += accel * (0.5 * dt_micro);
        body.yaw_rate += torque_on_body * body.inv_yaw_inertia * dt_micro;
        body.yaw += body.yaw_rate * dt_micro;
        body.advance_shapes(dt_micro);
    }
    (force_on_ball, torque_on_ball)
}

/// Segunda metade do micro-passo com os corpos: mola na nova posição, atrito da primeira metade, e
/// o corpo fecha a velocidade com a força oposta. Devolve a força na bola.
#[expect(
    clippy::too_many_arguments,
    reason = "estado da bola, deformação visual, mola, corpos e gravidade do meio micro-passo"
)]
fn shape_forces_second_half(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    spring: &ContactSpring,
    bodies: &mut ContactBodies,
    gravity: DVec3,
    v_half: DVec3,
    dt_micro: f64,
) -> DVec3 {
    let mut force_on_ball = DVec3::ZERO;
    for body in &mut bodies.bodies {
        let mut force_on_body = DVec3::ZERO;
        for k in 0..body.shapes.len() {
            if body.shapes[k].contact.is_none() {
                continue;
            }
            let geometry = body.shapes[k].geometry;
            let hit = body.hit(&geometry, kin.pos, profile.radius);
            let n = hit.normal;
            let v_n_half = (v_half - body.shape_point_velocity(&body.shapes[k], hit.point)).dot(n);
            let v_actuated = body.actuated_velocity(&body.shapes[k], hit.point);
            let Some(contact) = body.shapes[k].contact.as_mut() else {
                continue;
            };
            let delta_1 = hit.depth.max(0.0);
            contact.max_delta = contact.max_delta.max(delta_1);
            let f_spring = spring.force(
                profile,
                &geometry.material,
                delta_1,
                v_n_half,
                contact.max_delta,
                contact.approach_speed.max(0.1),
                condition,
            );
            let support = if delta_1 > 0.0 { support_force(profile, gravity, n) } else { 0.0 };
            contact.peak_accel_g = contact.peak_accel_g.max((f_spring / profile.mass) / 9.80665);
            let f_contact = n * (f_spring + support) + contact.f_tangent;
            contact.impulse_on_body -= f_contact * (0.5 * dt_micro);
            let work = f_contact.dot(v_actuated) * (0.5 * dt_micro);
            contact.actuator_work += work;
            bodies.actuator_work_j += work;
            contact.timer += dt_micro;
            gpu_deform.register_contact(n, profile.radius, delta_1);
            force_on_ball += f_contact;
            force_on_body -= f_contact;
        }
        body.vel += DVec3::new(force_on_body.x, 0.0, force_on_body.z) * (body.inv_mass * 0.5 * dt_micro);
    }
    force_on_ball
}

/// Encerra, mantendo a ordem dos demais, os contatos em que a bola já saiu do plano e se afasta.
/// Um plano tocado no meio do contato entra com a penetração deste micro-passo. Extraído do
/// `integrate_contacts` para o passo de cena reaproveitar (TASK-RF-027).
pub(crate) fn join_touched_planes(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &mut BallCondition,
    planes: &[CollisionPlane],
    contacts: &mut [PlaneContact; MAX_PLANE_CONTACTS],
    count: &mut usize,
) {
    for (idx, plane) in planes.iter().enumerate() {
        if *count == MAX_PLANE_CONTACTS {
            break;
        }
        let touching = profile.radius - (plane.normal.dot(kin.pos) - plane.offset) > 0.0;
        if touching && !contacts[..*count].iter().any(|c| c.plane_idx == idx) {
            if *count == 0 {
                condition.chain_peak_approach_speed = 0.0;
            }
            contacts[*count] = PlaneContact {
                plane_idx: idx,
                ..Default::default()
            };
            *count += 1;
        }
    }
}

/// Primeira metade do micro-passo nos planos em contato: força e torque na bola, e a força
/// tangencial de cada contato guardada para a segunda metade. As somas começam no primeiro
/// contato: com um plano só, a aritmética é a de um contato isolado, sem o acréscimo de zeros.
/// Extraído do `integrate_contacts` (TASK-RF-027).
#[expect(
    clippy::too_many_arguments,
    reason = "estado da bola, planos tocados, mola e constantes do micro-passo, como no laço original"
)]
pub(crate) fn plane_forces_first_half(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &BallCondition,
    planes: &[CollisionPlane],
    contacts: &mut [PlaneContact],
    spring: &ContactSpring,
    g_vec: DVec3,
    m_eff_t: f64,
    dt_micro: f64,
    f_tangent: &mut [DVec3; MAX_PLANE_CONTACTS],
    scene_friction: bool,
) -> (DVec3, DVec3) {
    let mut f_total_0 = DVec3::ZERO;
    let mut torque_0 = DVec3::ZERO;
    for (i, contact) in contacts.iter_mut().enumerate() {
        let plane = &planes[contact.plane_idx];
        let n = plane.normal;
        let current_delta = profile.radius - (n.dot(kin.pos) - plane.offset);
        let v_n = kin.vel.dot(n);

        if v_n < 0.0 {
            contact.approach_speed = contact.approach_speed.max(-v_n);
        }
        let delta_pos = current_delta.max(0.0);
        contact.max_delta = contact.max_delta.max(delta_pos);

        let f_spring_0 = spring.force(
            profile,
            &plane.material,
            delta_pos,
            v_n,
            contact.max_delta,
            contact.approach_speed.max(0.1),
            condition,
        );
        let f_normal_0 = f_spring_0 + if delta_pos > 0.0 { support_force(profile, g_vec, n) } else { 0.0 };

        let accel_g = (f_spring_0 / profile.mass) / 9.80665;
        contact.peak_accel_g = contact.peak_accel_g.max(accel_g);

        let lever_arm_b = -n * profile.radius;
        let v_ball_contact = kin.vel + kin.omega.cross(lever_arm_b);
        let v_rel_t = v_ball_contact - n * v_ball_contact.dot(n);
        let v_t_mag = v_rel_t.length();

        let mut resistance_torque = DVec3::ZERO;
        f_tangent[i] = if scene_friction {
            let (f_t, torque) = plane_scene_friction(
                profile,
                kin,
                &plane.material,
                contact,
                spring,
                n,
                v_rel_t,
                f_normal_0,
                m_eff_t,
                dt_micro,
            );
            resistance_torque = torque;
            f_t
        } else if v_t_mag > 1e-7 {
            let t_hat = v_rel_t * (1.0 / v_t_mag);
            let mu_k = 0.5 * (profile.kinetic_friction_base + plane.material.mu_kinetic);
            let f_coulomb = mu_k * f_normal_0;
            let f_noslip = (m_eff_t * v_t_mag) / dt_micro;
            -t_hat * f_coulomb.min(f_noslip)
        } else {
            DVec3::ZERO
        };

        let f_contact = n * f_normal_0 + f_tangent[i];
        let torque = if scene_friction {
            lever_arm_b.cross(f_contact) + resistance_torque
        } else {
            lever_arm_b.cross(f_contact)
        };
        (f_total_0, torque_0) = if i == 0 {
            (f_contact, torque)
        } else {
            (f_total_0 + f_contact, torque_0 + torque)
        };
    }
    (f_total_0, torque_0)
}

/// Atrito do plano no passo de cena (TASK-RF-027): a mesma mola tangencial com histórico e o
/// mesmo freio de rolamento e de pivô do contato entre bolas. O atrito por velocidade da bola
/// sozinha não segura carga lateral parada: numa pilha, a bola de baixo empurrada pelas de cima
/// escorregaria alguns centímetros por minuto. Devolve a força tangencial e o torque de freio.
#[expect(
    clippy::too_many_arguments,
    reason = "estado do contato, mola normal e constantes do micro-passo que a lei tangencial usa"
)]
fn plane_scene_friction(
    profile: &BallProfile,
    kin: &BallKinematics,
    material: &SurfaceMaterial,
    contact: &mut PlaneContact,
    spring: &ContactSpring,
    n: DVec3,
    v_rel_t: DVec3,
    f_normal: f64,
    m_eff_t: f64,
    dt_micro: f64,
) -> (DVec3, DVec3) {
    let k_lin = spring.linear_stiffness_for_load(f_normal);
    let mu_k = 0.5 * (profile.kinetic_friction_base + material.mu_kinetic);
    let f_t = super::ball_contact::tangential_spring_force(
        &mut contact.tangent_spring_force,
        &mut contact.tangent_stiffness,
        n,
        v_rel_t,
        super::ball_contact::KT_SOBRE_KN * k_lin,
        m_eff_t,
        mu_k * f_normal,
        dt_micro,
    );
    let delta_eq = if k_lin > 0.0 { spring.exponent * f_normal / k_lin } else { 0.0 };
    let torque = super::ball_contact::rolling_and_pivot_torque(
        kin.omega,
        n,
        f_normal,
        profile.rolling_resistance_base * material.rolling_resistance_mult,
        profile.radius,
        mu_k,
        (profile.radius * delta_eq).sqrt(),
        profile.inertia,
        dt_micro,
    );
    (f_t, torque)
}

/// Segunda metade do micro-passo nos planos em contato: reavalia a força normal na nova posição
/// para fechar o Velocity-Verlet, reusa a força tangencial da primeira metade e registra a
/// deformação visual. Extraído do `integrate_contacts` (TASK-RF-027).
#[expect(
    clippy::too_many_arguments,
    reason = "estado da bola, planos tocados, mola e constantes do micro-passo, como no laço original"
)]
pub(crate) fn plane_forces_second_half(
    profile: &BallProfile,
    kin: &BallKinematics,
    condition: &BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    contacts: &mut [PlaneContact],
    spring: &ContactSpring,
    g_vec: DVec3,
    v_half: DVec3,
    dt_micro: f64,
    f_tangent: &[DVec3; MAX_PLANE_CONTACTS],
) -> DVec3 {
    let mut f_total_1 = DVec3::ZERO;
    for (i, contact) in contacts.iter_mut().enumerate() {
        let plane = &planes[contact.plane_idx];
        let n = plane.normal;
        let delta_1 = (profile.radius - (n.dot(kin.pos) - plane.offset)).max(0.0);
        contact.max_delta = contact.max_delta.max(delta_1);

        let f_spring_1 = spring.force(
            profile,
            &plane.material,
            delta_1,
            v_half.dot(n),
            contact.max_delta,
            contact.approach_speed.max(0.1),
            condition,
        );
        let f_normal_1 = f_spring_1 + if delta_1 > 0.0 { support_force(profile, g_vec, n) } else { 0.0 };
        let accel_g_1 = (f_spring_1 / profile.mass) / 9.80665;
        contact.peak_accel_g = contact.peak_accel_g.max(accel_g_1);

        let f_contact = n * f_normal_1 + f_tangent[i];
        f_total_1 = if i == 0 { f_contact } else { f_total_1 + f_contact };
        contact.timer += dt_micro;
        gpu_deform.register_contact(n, profile.radius, delta_1);
    }
    f_total_1
}

pub(crate) fn release_separated_contacts(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    planes: &[CollisionPlane],
    contacts: &mut [PlaneContact; MAX_PLANE_CONTACTS],
    count: &mut usize,
) {
    let mut i = 0;
    while i < *count {
        let contact = contacts[i];
        let plane = &planes[contact.plane_idx];
        let delta = profile.radius - (plane.normal.dot(kin.pos) - plane.offset);
        if delta <= 0.0 && kin.vel.dot(plane.normal) >= 0.0 && contact.timer > 0.0 {
            finish_plane_contact(profile, kin, condition, &contact, plane);
            contacts.copy_within(i + 1..*count, i);
            *count -= 1;
        } else {
            i += 1;
        }
    }
}

/// Tira a bola 1 µm do plano e conta o quique no piso. Num encadeamento de contatos (o canto), o
/// último quique registrado é o de maior velocidade de entrada: o piso que a parede empurrou
/// depois do impacto não toma o lugar do impacto.
fn finish_plane_contact(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    contact: &PlaneContact,
    plane: &CollisionPlane,
) {
    let n = plane.normal;
    let final_dist = n.dot(kin.pos) - plane.offset;
    if final_dist < profile.radius + 1e-6 {
        kin.pos += n * (profile.radius + 1e-6 - final_dist);
    }
    let v_in = contact.approach_speed;
    if contact.plane_idx == 0 && v_in > 0.20 {
        condition.completed_bounce_count += 1;
    }
    if v_in < condition.chain_peak_approach_speed {
        return;
    }
    condition.chain_peak_approach_speed = v_in;
    let v_out = kin.vel.dot(n).max(0.0);
    condition.last_contact_duration = contact.timer;
    condition.last_impact_speed = v_in;
    condition.last_rebound_speed = v_out;
    condition.last_effective_cor = if v_in > 1e-4 { v_out / v_in } else { 0.0 };
    condition.last_max_compression = contact.max_delta;
    condition.last_peak_accel_g = contact.peak_accel_g;
}

// ============================================================================
// 9. LOOP PRINCIPAL DO MOTOR (FIXEDUPDATE + CCD + INTERPOLAÇÃO UPDATE)
// ============================================================================

#[expect(
    clippy::too_many_arguments,
    reason = "keeps the ball state, collision planes, environment, timestep, and contact mode explicit for one fixed step",
)]
pub fn step_single_ball(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    env: &FluidEnvironment,
    dt: f64,
    use_continuous_contact: bool,
) {
    gpu_deform.decay(profile.radius as f32, dt as f32);

    if kin.is_sleeping {
        return;
    }

    if kin.is_grounded {
        let floor_mat = planes
            .first()
            .map(|p| &p.material)
            .unwrap_or(&SURFACE_RIGID_CONCRETE);
        // A bola rolando também encontra as paredes (TASK-BG-002): rola até o toque e segue o
        // mesmo encontro da bola no ar.
        if let Some((toi, wall_idx)) = earliest_wall_contact(kin, profile.radius, planes, dt) {
            step_ground_rolling_and_sleep(profile, kin, condition, floor_mat, env, toi);
            if kin.is_sleeping {
                return;
            }
            kin.is_grounded = false;
            let rest = match begin_plane_encounter(
                profile,
                kin,
                condition,
                gpu_deform,
                planes,
                wall_idx,
                env,
                dt - toi,
                use_continuous_contact,
            ) {
                PlaneEncounter::Stop => return,
                PlaneEncounter::ContinueWith(rest) => rest,
                PlaneEncounter::Advance => dt - toi,
            };
            // Saiu da parede rente ao piso: volta a rolar no que sobra do passo. Se o atrito com
            // a parede a lançou para cima, o ramo do ar segue no próximo passo.
            if kin.vel.y.abs() <= profile.sleep_velocity_threshold {
                kin.vel.y = 0.0;
                kin.is_grounded = true;
                step_ground_rolling_and_sleep(profile, kin, condition, floor_mat, env, rest);
            }
            return;
        }
        step_ground_rolling_and_sleep(profile, kin, condition, floor_mat, env, dt);
        return;
    }

    let mut remaining_dt = dt;

    // Se o modo contínuo estiver ativado e a bola já estiver na fase de contato com uma superfície
    if use_continuous_contact && condition.in_continuous_contact() {
        let (active, used_dt) = step_continuous_plane_contacts(
            profile,
            kin,
            condition,
            gpu_deform,
            planes,
            env,
            remaining_dt,
        );
        if active {
            return;
        }
        remaining_dt = (remaining_dt - used_dt).max(0.0);
    }

    let mut sub_iterations = 0;

    while remaining_dt > 1e-7 && sub_iterations < 6 {
        sub_iterations += 1;

        let aero = evaluate_aerodynamics(profile, kin, condition, env, remaining_dt);
        let total_force = env.gravity * profile.mass
            + aero.drag_force
            + aero.magnus_force
            + aero.wake_force;
        let accel = total_force * (1.0 / profile.mass);
        let alpha = aero.spin_decay_torque * (1.0 / profile.inertia);

        let vel_pred = kin.vel + accel * remaining_dt;

        let mut earliest_toi = remaining_dt;
        let mut hit_plane_idx: Option<usize> = None;

        for (idx, plane) in planes.iter().enumerate() {
            if let Some(toi) = analytical_toi_sphere_plane(
                kin.pos,
                vel_pred,
                profile.radius,
                plane,
                remaining_dt,
            ) && toi < earliest_toi
            {
                earliest_toi = toi;
                hit_plane_idx = Some(idx);
            }
        }

        kin.vel += accel * earliest_toi;
        kin.omega += alpha * earliest_toi;
        kin.pos += kin.vel * earliest_toi;
        kin.rot = kin.rot.integrate_angular_velocity(kin.omega, earliest_toi);

        if let Some(p_idx) = hit_plane_idx {
            let plane = &planes[p_idx];
            let n = plane.normal;

            let dist = n.dot(kin.pos) - plane.offset;
            let v_n_approach = (-kin.vel.dot(n)).max(0.0);

            if v_n_approach <= profile.sleep_velocity_threshold && n.y > 0.5 {
                if dist < profile.radius {
                    kin.pos += n * (profile.radius - dist);
                }
                kin.vel -= n * kin.vel.dot(n);
                kin.is_grounded = true;
                kin.ground_normal = n;
                condition.contact_count = 0;
                step_ground_rolling_and_sleep(
                    profile,
                    kin,
                    condition,
                    &plane.material,
                    env,
                    remaining_dt - earliest_toi,
                );
                break;
            } else {
                match begin_plane_encounter(
                    profile,
                    kin,
                    condition,
                    gpu_deform,
                    planes,
                    p_idx,
                    env,
                    remaining_dt - earliest_toi,
                    use_continuous_contact,
                ) {
                    PlaneEncounter::Stop => break,
                    PlaneEncounter::ContinueWith(rest) => {
                        remaining_dt = rest;
                        continue;
                    }
                    PlaneEncounter::Advance => {}
                }
            }
        }

        remaining_dt -= earliest_toi;
    }
}

/// Avança a bola um subpasso com corpos rígidos por perto (TASK-RF-003). Sem corpo ao alcance, é o
/// passo de sempre (`step_single_ball`) e os corpos andam livres; com um corpo ao alcance ou em
/// contato, o subpasso roda na janela de micro-passos de `integrate_contacts`.
#[expect(
    clippy::too_many_arguments,
    reason = "mesmos argumentos de step_single_ball mais os corpos da cena"
)]
pub fn step_ball_with_bodies(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    bodies: &mut ContactBodies,
    env: &FluidEnvironment,
    dt: f64,
    use_continuous_contact: bool,
) {
    // Em contato com um plano, a mola acelera a bola bem mais que a gravidade (centenas de g).
    let accel_bound = if condition.in_continuous_contact() { 5000.0 } else { 2.0 * env.gravity.length() };
    if !bodies.any_contact() && !bodies.within_reach(kin.pos, kin.vel, profile.radius, dt, accel_bound) {
        // No modo de impulso instantâneo, os planos tocados dentro da janela não seguem como contato
        // contínuo: o passo de sempre resolve o resto por impulso.
        if !use_continuous_contact {
            condition.contact_count = 0;
        }
        step_single_ball(profile, kin, condition, gpu_deform, planes, env, dt, use_continuous_contact);
        bodies.advance_free(dt);
        return;
    }
    // Corpo ao alcance: o subpasso inteiro em micro-passos, com planos e corpos juntos, e o contato
    // começa com a penetração de um micro-passo. A bola parada ou rolando também entra: o piso vira
    // contato contínuo enquanto a janela durar.
    gpu_deform.decay(profile.radius as f32, dt as f32);
    kin.is_sleeping = false;
    kin.is_grounded = false;
    let aero = evaluate_aerodynamics(profile, kin, condition, env, dt);
    let window = BodyWindow {
        bodies,
        aero_accel: (aero.drag_force + aero.magnus_force + aero.wake_force) * (1.0 / profile.mass),
        aero_alpha: aero.spin_decay_torque * (1.0 / profile.inertia),
    };
    integrate_contacts(profile, kin, condition, gpu_deform, planes, env, dt, Some(window));
}

/// Primeiro toque, dentro de `dt`, da bola rolando numa parede (plano de normal quase horizontal).
fn earliest_wall_contact(
    kin: &BallKinematics,
    radius: f64,
    planes: &[CollisionPlane],
    dt: f64,
) -> Option<(f64, usize)> {
    planes
        .iter()
        .enumerate()
        .filter(|(_, plane)| plane.normal.y.abs() < 0.5)
        .filter_map(|(idx, plane)| {
            analytical_toi_sphere_plane(kin.pos, kin.vel, radius, plane, dt).map(|toi| (toi, idx))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// O que o laço do passo faz depois de a bola encontrar um plano.
enum PlaneEncounter {
    /// O contato contínuo segue ativo (ou não há mais tempo no passo): encerra o passo.
    Stop,
    /// O contato contínuo terminou dentro do passo e sobrou este tempo.
    ContinueWith(f64),
    /// Impulso instantâneo resolvido: o passo segue a partir do instante do impacto.
    Advance,
}

/// Inicia o encontro da bola com um plano no instante do toque: contato contínuo viscoelástico
/// ou impulso instantâneo, conforme `use_continuous_contact`. `rest_dt` é o tempo que sobra no
/// passo depois do toque. Usado pela bola no ar e pela bola rolando contra a parede (TASK-BG-002).
#[expect(
    clippy::too_many_arguments,
    reason = "espelha o estado da bola e do contato que o laço do passo já carrega"
)]
fn begin_plane_encounter(
    profile: &BallProfile,
    kin: &mut BallKinematics,
    condition: &mut BallCondition,
    gpu_deform: &mut BallGpuDeformation,
    planes: &[CollisionPlane],
    p_idx: usize,
    env: &FluidEnvironment,
    rest_dt: f64,
    use_continuous_contact: bool,
) -> PlaneEncounter {
    let plane = &planes[p_idx];
    let n = plane.normal;
    let dist = n.dot(kin.pos) - plane.offset;
    let v_n_approach = (-kin.vel.dot(n)).max(0.0);

    if use_continuous_contact {
        // Posiciona exatamente na superfície de contato (sem empurrar para fora) para iniciar a compressão
        if dist > profile.radius {
            kin.pos -= n * (dist - profile.radius);
        }
        condition.contacts[0] = PlaneContact {
            plane_idx: p_idx,
            approach_speed: v_n_approach,
            max_delta: (profile.radius - (n.dot(kin.pos) - plane.offset)).max(0.0),
            ..Default::default()
        };
        condition.contact_count = 1;
        condition.chain_peak_approach_speed = 0.0;

        let rem_contact_dt = rest_dt;
        if rem_contact_dt > 1e-7 {
            let (active, used_dt) = step_continuous_plane_contacts(
                profile,
                kin,
                condition,
                gpu_deform,
                planes,
                env,
                rem_contact_dt,
            );
            if active {
                return PlaneEncounter::Stop;
            }
            return PlaneEncounter::ContinueWith((rem_contact_dt - used_dt).max(0.0));
        }
        PlaneEncounter::Stop
    } else {
        if dist < profile.radius {
            kin.pos += n * (profile.radius - dist + 1e-6);
        }
        kin.is_grounded = false;
        let e_n =
            compute_effective_cor(profile, condition, &plane.material, v_n_approach);
        let mu_s = 0.5 * (profile.static_friction_base + plane.material.mu_static);
        let mu_k = 0.5 * (profile.kinetic_friction_base + plane.material.mu_kinetic);
        let e_t = profile.tangential_restitution * plane.material.tangential_retention;
        let lever_arm_b = -n * profile.radius;

        let (_, _, delta_max) = resolve_oblique_impact(
            profile,
            kin,
            condition,
            gpu_deform,
            n,
            lever_arm_b,
            DVec3::ZERO,
            0.0,
            e_n,
            mu_s,
            mu_k,
            e_t,
        );
        let v_out = kin.vel.dot(n).max(0.0);
        condition.last_contact_duration = profile.typical_contact_time;
        condition.last_impact_speed = v_n_approach;
        condition.last_rebound_speed = v_out;
        condition.last_effective_cor = if v_n_approach > 1e-4 {
            v_out / v_n_approach
        } else {
            e_n
        };
        condition.last_max_compression = delta_max;
        condition.last_peak_accel_g =
            ((profile.mass * (v_n_approach + v_out) / profile.typical_contact_time.max(1e-4))
                / profile.mass)
                / 9.80665;
        if p_idx == 0 && v_n_approach > 0.20 {
            condition.completed_bounce_count += 1;
        }
        PlaneEncounter::Advance
    }
}

#[inline]
pub fn interpolate_render_transform(
    kin: &BallKinematics,
    overstep_alpha: f64,
) -> ([f32; 3], [f32; 4]) {
    let p = kin.prev_pos.lerp(kin.pos, overstep_alpha);
    let dot = kin.prev_rot.x * kin.rot.x
        + kin.prev_rot.y * kin.rot.y
        + kin.prev_rot.z * kin.rot.z
        + kin.prev_rot.w * kin.rot.w;
    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
    let q = DQuat {
        x: kin.prev_rot.x + (kin.rot.x * sign - kin.prev_rot.x) * overstep_alpha,
        y: kin.prev_rot.y + (kin.rot.y * sign - kin.prev_rot.y) * overstep_alpha,
        z: kin.prev_rot.z + (kin.rot.z * sign - kin.prev_rot.z) * overstep_alpha,
        w: kin.prev_rot.w + (kin.rot.w * sign - kin.prev_rot.w) * overstep_alpha,
    }
    .normalize();

    (
        [p.x as f32, p.y as f32, p.z as f32],
        [q.x as f32, q.y as f32, q.z as f32, q.w as f32],
    )
}

#[cfg(test)]
mod testes_bola_no_chao_e_paredes {
    use super::*;
    use crate::profile::CANONICAL_FOOTBALL;

    const DT: f64 = 1.0 / 960.0;

    /// Sala padrão do simulador principal: 6 × 4 × 8 m, paredes em x = ±3 m e z = ±4 m.
    fn sala() -> [CollisionPlane; 6] {
        CollisionPlane::room_box(6.0, 4.0, 8.0, SURFACE_RIGID_CONCRETE)
    }

    struct Bola {
        kin: BallKinematics,
        cond: BallCondition,
        def: BallGpuDeformation,
    }

    /// Bola apoiada no piso, rolando sem escorregar com velocidade horizontal `vel`.
    fn rolando(x: f64, z: f64, vel: DVec3) -> Bola {
        let r = CANONICAL_FOOTBALL.radius;
        let omega = DVec3::new(vel.z, 0.0, -vel.x) * (1.0 / r);
        let mut kin = BallKinematics::new(DVec3::new(x, r, z), vel, omega);
        kin.is_grounded = true;
        kin.ground_normal = DVec3::Y;
        Bola { kin, cond: BallCondition::from_profile(&CANONICAL_FOOTBALL, 42), def: BallGpuDeformation::default() }
    }

    fn no_ar(pos: DVec3, vel: DVec3) -> Bola {
        Bola {
            kin: BallKinematics::new(pos, vel, DVec3::ZERO),
            cond: BallCondition::from_profile(&CANONICAL_FOOTBALL, 42),
            def: BallGpuDeformation::default(),
        }
    }

    fn simular(bola: &mut Bola, passos: usize, continuo: bool, a_cada_passo: impl FnMut(&BallKinematics)) {
        simular_em(&sala(), bola, passos, continuo, a_cada_passo);
    }

    fn simular_em(
        planos: &[CollisionPlane],
        bola: &mut Bola,
        passos: usize,
        continuo: bool,
        mut a_cada_passo: impl FnMut(&BallKinematics),
    ) {
        let ambiente = FluidEnvironment::default();
        for _ in 0..passos {
            step_single_ball(&CANONICAL_FOOTBALL, &mut bola.kin, &mut bola.cond, &mut bola.def, planos, &ambiente, DT, continuo);
            a_cada_passo(&bola.kin);
        }
    }

    fn rolando_contra_a_parede_volta(continuo: bool) {
        let mut bola = rolando(0.0, 0.0, DVec3::new(3.0, 0.0, 0.0));
        let (mut maior_x, mut voltou) = (0.0_f64, false);
        simular(&mut bola, 6 * 960, continuo, |k| {
            maior_x = maior_x.max(k.pos.x);
            voltou |= k.vel.x < -0.5;
        });
        assert!(maior_x < 3.0, "o centro da bola passou da parede: x máximo {maior_x:.3} m");
        assert!(voltou, "a bola não voltou da parede");
        assert!(bola.kin.pos.x < 3.0 - CANONICAL_FOOTBALL.radius, "terminou fora: x = {:.3}", bola.kin.pos.x);
    }

    #[test]
    fn rolando_contra_a_parede_volta_com_contato_continuo() {
        rolando_contra_a_parede_volta(true);
    }

    #[test]
    fn rolando_contra_a_parede_volta_com_impulso_instantaneo() {
        rolando_contra_a_parede_volta(false);
    }

    /// Experimento de 25/10/2026: sala de 6 × 3 × 8 m, bola de futsal lançada a 8 m/s que bate no
    /// ar, volta e chega rolando à parede oposta.
    #[test]
    fn lancada_no_ar_fica_dentro_da_sala_ate_parar() {
        use crate::profile::CANONICAL_FUTSAL;
        let sala_do_experimento = CollisionPlane::room_box(6.0, 3.0, 8.0, SURFACE_RIGID_CONCRETE);
        let ambiente = FluidEnvironment::default();
        let mut kin = BallKinematics::new(DVec3::new(0.0, 1.0, 0.0), DVec3::new(8.0, 2.0, 0.0), DVec3::ZERO);
        let mut cond = BallCondition::from_profile(&CANONICAL_FUTSAL, 42);
        let mut def = BallGpuDeformation::default();
        for _ in 0..6 * 960 {
            step_single_ball(&CANONICAL_FUTSAL, &mut kin, &mut cond, &mut def, &sala_do_experimento, &ambiente, DT, true);
            assert!(kin.pos.x.abs() < 3.0 && kin.pos.z.abs() < 4.0, "a bola saiu da sala: ({:.3}, {:.3})", kin.pos.x, kin.pos.z);
        }
    }

    #[test]
    fn rolando_paralelo_a_parede_nao_gera_impacto() {
        let x0 = 3.0 - CANONICAL_FOOTBALL.radius - 0.05;
        let mut bola = rolando(x0, -2.0, DVec3::new(0.0, 0.0, 2.0));
        simular(&mut bola, 960, true, |_| {});
        assert!((bola.kin.pos.x - x0).abs() < 1e-9, "a bola desviou para x = {}", bola.kin.pos.x);
        assert_eq!(bola.kin.vel.x, 0.0);
    }

    /// TASK-BG-003: bola deslizando com giro para trás contra a parede x+. O atrito da parede a
    /// empurra contra o piso, e os dois contatos se encadeiam no canto. O último quique registrado
    /// é o impacto na parede, não o piso que terminou depois.
    #[test]
    fn canto_registra_o_impacto_na_parede_como_ultimo_quique() {
        let r = CANONICAL_FOOTBALL.radius;
        let mut bola = rolando(2.5, 0.0, DVec3::new(3.0, 0.0, 0.0));
        bola.kin.omega = DVec3::new(0.0, 0.0, 3.0 / r);
        let ambiente = FluidEnvironment::default();
        let (mut entrada_na_parede, mut contatos_juntos) = (0.0_f64, 0);
        for _ in 0..200 {
            step_single_ball(&CANONICAL_FOOTBALL, &mut bola.kin, &mut bola.cond, &mut bola.def, &sala(), &ambiente, DT, true);
            let ativos = &bola.cond.contacts[..bola.cond.contact_count];
            contatos_juntos = contatos_juntos.max(ativos.len());
            for contato in ativos.iter().filter(|c| c.plane_idx == 3) {
                entrada_na_parede = entrada_na_parede.max(contato.approach_speed);
            }
        }
        assert!(!bola.cond.in_continuous_contact(), "o canto ainda não terminou");
        assert!(contatos_juntos >= 2, "piso e parede não se encadearam");
        assert!(
            (bola.cond.last_impact_speed - entrada_na_parede).abs() < 1e-12,
            "último quique a {:.3} m/s; a parede recebeu a bola a {entrada_na_parede:.3} m/s",
            bola.cond.last_impact_speed
        );
        assert!(bola.cond.last_effective_cor < 1.0, "COR registrado {}", bola.cond.last_effective_cor);
    }

    /// Referência capturada com o solver antes da TASK-BG-002: bola lançada que bate na parede
    /// ainda no ar e não toca o chão em 400 passos. O caminho no ar não pode mudar.
    #[test]
    fn caminho_no_ar_igual_ao_de_antes() {
        let referencias = [
            (
                true,
                [1.35954954780004789e0, 9.57997505294138296e-1, 4.62388763768795119e-1],
                [-6.49835797292493300e0, -2.12525631506478829e0, 3.29533973182266404e-1],
                [0.0, 2.67002339072705963e0, -7.77719929844821745e-1],
            ),
            (
                false,
                [1.37443195141512420e0, 9.44508383688646536e-1, 4.48541167715002465e-1],
                [-6.19535417450153769e0, -2.17519259280135113e0, 2.78441110953315196e-1],
                [0.0, 3.60194319305401622e0, -1.70112160082362274e0],
            ),
        ];
        for (continuo, pos, vel, omega) in referencias {
            let mut bola = no_ar(DVec3::new(1.5, 1.0, 0.3), DVec3::new(8.0, 2.0, 0.5));
            let mut tocou_chao = false;
            simular(&mut bola, 400, continuo, |k| tocou_chao |= k.is_grounded);
            assert!(!tocou_chao);
            let k = &bola.kin;
            for (obtido, esperado) in [
                (k.pos.x, pos[0]), (k.pos.y, pos[1]), (k.pos.z, pos[2]),
                (k.vel.x, vel[0]), (k.vel.y, vel[1]), (k.vel.z, vel[2]),
                (k.omega.x, omega[0]), (k.omega.y, omega[1]), (k.omega.z, omega[2]),
            ] {
                assert!((obtido - esperado).abs() < 1e-12, "contínuo={continuo}: {obtido:e} contra {esperado:e}");
            }
        }
    }
}

/// Varredura de energia da TASK-BG-003: com os valores padrão (teto de retorno 0,9925), a bola
/// nunca pode sair de um contato com mais energia do que entrou.
#[cfg(test)]
mod testes_energia_contato_parede {
    use super::*;
    use crate::interactor::{BallLaunchConfig, InteractorTool};
    use crate::profile::CANONICAL_FOOTBALL;

    const DT: f64 = 1.0 / 960.0;
    const PASSOS: usize = 6 * 960;

    /// Mesma sequência pseudoaleatória (xorshift) do diagnóstico da TASK-BG-002, para que o
    /// lançamento `i` aqui seja o caso `i` registrado lá.
    struct Gerador(u64);

    impl Gerador {
        fn proximo(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// Lançamentos diretos do lançador do principal na arena do modo carrinho.
    pub(super) fn lancamentos(n: usize) -> Vec<BallLaunchConfig> {
        let r = CANONICAL_FOOTBALL.radius;
        let mut g = Gerador(0x9E37_79B9_7F4A_7C15);
        (0..n)
            .map(|_| {
                let mut cfg = BallLaunchConfig {
                    tool: InteractorTool::DirectLaunch,
                    gyrospin_rpm: 0.0,
                    ..Default::default()
                };
                let x = -21.0 + 42.0 * g.proximo();
                let y = [r, r, 0.3, 1.0][(g.proximo() * 4.0) as usize];
                let z = -11.0 + 22.0 * g.proximo();
                cfg.spawn_pos = DVec3::new(x, y, z);
                cfg.yaw_deg = 360.0 * g.proximo();
                cfg.pitch_deg = -5.0 + 25.0 * g.proximo();
                cfg.speed_m_s = 2.0 + 18.0 * g.proximo();
                cfg.topspin_rpm = [0.0, 600.0, -600.0, 0.0][(g.proximo() * 4.0) as usize];
                cfg.sidespin_rpm = [0.0, 0.0, 500.0, -500.0][(g.proximo() * 4.0) as usize];
                cfg
            })
            .collect()
    }

    fn energia(p: &BallProfile, k: &BallKinematics) -> f64 {
        0.5 * p.mass * k.vel.length_squared()
            + 0.5 * p.inertia * k.omega.length_squared()
            + p.mass * 9.80665 * (k.pos.y - p.radius)
    }

    /// Primeiro passo em que a energia fora de contato sobe mais de 2% (+5 mJ) sobre a última
    /// medida fora de contato: `(passo, energia antes, energia depois)`.
    pub(super) fn ganho_de_energia(cfg: &BallLaunchConfig) -> Option<(usize, f64, f64)> {
        let p = &CANONICAL_FOOTBALL;
        let planos = CollisionPlane::room_box(44.0, 8.0, 24.0, SURFACE_RIGID_CONCRETE);
        let ambiente = FluidEnvironment::default();
        let mut kin = BallKinematics::new(cfg.spawn_pos, DVec3::ZERO, DVec3::ZERO);
        let mut cond = BallCondition::from_profile(p, 42);
        let mut def = BallGpuDeformation::default();
        cfg.execute_on_ball(p, &mut kin, &mut cond, &mut def);
        let mut fora_de_contato = energia(p, &kin);
        for passo in 0..PASSOS {
            step_single_ball(p, &mut kin, &mut cond, &mut def, &planos, &ambiente, DT, true);
            if cond.in_continuous_contact() {
                continue;
            }
            let e = energia(p, &kin);
            if e > fora_de_contato * 1.02 + 0.005 {
                return Some((passo, fora_de_contato, e));
            }
            fora_de_contato = e;
        }
        None
    }

    fn casos_com_ganho(n: usize) -> Vec<(usize, usize, f64, f64)> {
        lancamentos(n)
            .iter()
            .enumerate()
            .filter_map(|(i, cfg)| ganho_de_energia(cfg).map(|(passo, a, b)| (i + 1, passo, a, b)))
            .collect()
    }

    #[test]
    fn subconjunto_sem_ganho_de_energia() {
        let casos = casos_com_ganho(320);
        assert!(
            casos.is_empty(),
            "{} de 320 lançamentos ganharam energia (caso, passo, J antes, J depois): {:?}",
            casos.len(),
            &casos[..casos.len().min(8)]
        );
    }

    #[test]
    #[ignore = "varredura completa de 3.000 lançamentos (~1 min): cargo test -- --ignored"]
    fn varredura_completa_sem_ganho_de_energia() {
        let casos = casos_com_ganho(3000);
        assert!(
            casos.is_empty(),
            "{} de 3.000 lançamentos ganharam energia (caso, passo, J antes, J depois): {:?}",
            casos.len(),
            &casos[..casos.len().min(8)]
        );
    }
}

/// TASK-RF-003: contato de duas massas entre a bola e corpos rígidos (carrinho e traves).
#[cfg(test)]
mod testes_contato_com_corpos {
    use super::*;
    use crate::body_contact::{
        BodyImpact, ContactBodies, ContactBody, RoundedBox, SURFACE_ABS_PLASTIC, SURFACE_GOAL_POST,
    };
    use crate::profile::CANONICAL_FOOTBALL;

    const DT: f64 = 1.0 / 960.0;
    const R: f64 = CANONICAL_FOOTBALL.radius;
    const ALTURA: f64 = 0.5;

    /// Sem ar e sem gravidade: só o contato mexe na bola e no corpo.
    fn vacuo() -> FluidEnvironment {
        FluidEnvironment {
            air_density: 0.0,
            gravity: DVec3::ZERO,
            ..Default::default()
        }
    }

    /// Placa de 30 × 12 × 1,5 cm com a face para +x, centro à altura `ALTURA`.
    fn placa(material: SurfaceMaterial) -> RoundedBox {
        RoundedBox {
            name: "placa",
            center: DVec3::new(0.0, ALTURA, 0.0),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.0, 0.0525, 0.1425),
            rounding: 0.0075,
            material,
        }
    }

    /// Centro da bola a `folga` da face da placa centrada em x = 0.
    fn diante_da_placa(folga: f64) -> DVec3 {
        DVec3::new(0.0075 + R + folga, ALTURA, 0.0)
    }

    /// Carrinho 1:10 de teste: chassi de 45 × 20 × 12 cm e placa à frente, no piso.
    fn carrinho(massa: f64) -> ContactBody {
        let chassi = RoundedBox {
            name: "chassi",
            center: DVec3::new(0.0, 0.065, 0.0),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.215, 0.045, 0.09),
            rounding: 0.01,
            material: SURFACE_ABS_PLASTIC,
        };
        let placa = RoundedBox {
            center: DVec3::new(0.2525, 0.08, 0.0),
            rotation: DQuat::IDENTITY,
            ..placa(SURFACE_ABS_PLASTIC)
        };
        let inercia = massa * (0.45 * 0.45 + 0.20 * 0.20) / 12.0;
        ContactBody::dynamic(0.0, 0.0, 0.0, massa, inercia, &[chassi, placa])
    }

    struct Cena {
        perfil: BallProfile,
        kin: BallKinematics,
        cond: BallCondition,
        def: BallGpuDeformation,
        corpos: ContactBodies,
        planos: Vec<CollisionPlane>,
        ambiente: FluidEnvironment,
    }

    impl Cena {
        fn nova(pos: DVec3, vel: DVec3, corpo: ContactBody) -> Self {
            Self {
                perfil: CANONICAL_FOOTBALL,
                kin: BallKinematics::new(pos, vel, DVec3::ZERO),
                cond: BallCondition::from_profile(&CANONICAL_FOOTBALL, 42),
                def: BallGpuDeformation::default(),
                corpos: ContactBodies { bodies: vec![corpo], ..Default::default() },
                planos: Vec::new(),
                ambiente: vacuo(),
            }
        }

        fn passo(&mut self) {
            step_ball_with_bodies(
                &self.perfil,
                &mut self.kin,
                &mut self.cond,
                &mut self.def,
                &self.planos,
                &mut self.corpos,
                &self.ambiente,
                DT,
                true,
            );
        }

        /// Roda até o primeiro impacto com o corpo terminar.
        fn ate_o_impacto(&mut self, limite: usize) -> BodyImpact {
            for _ in 0..limite {
                self.passo();
                if let Some(impacto) = self.corpos.last_impact
                    && !self.corpos.any_contact()
                {
                    return impacto;
                }
            }
            panic!("sem impacto em {limite} passos: bola em {:?}", self.kin.pos);
        }

        fn momento_horizontal(&self) -> (f64, f64) {
            let m = self.perfil.mass;
            self.corpos.bodies.iter().filter(|c| c.inv_mass > 0.0).fold(
                (m * self.kin.vel.x, m * self.kin.vel.z),
                |(px, pz), c| (px + c.vel.x / c.inv_mass, pz + c.vel.z / c.inv_mass),
            )
        }

        /// Energia mecânica da bola mais a cinética dos corpos (J).
        fn energia(&self) -> f64 {
            let p = &self.perfil;
            let g = -self.ambiente.gravity.y;
            let bola = 0.5 * p.mass * self.kin.vel.length_squared()
                + 0.5 * p.inertia * self.kin.omega.length_squared()
                + p.mass * g * (self.kin.pos.y - p.radius);
            self.corpos.bodies.iter().filter(|c| c.inv_mass > 0.0).fold(bola, |e, c| {
                e + 0.5 * c.vel.length_squared() / c.inv_mass + 0.5 * c.yaw_rate * c.yaw_rate / c.inv_yaw_inertia
            })
        }
    }

    #[test]
    fn momento_horizontal_conservado() {
        let corpo = ContactBody::dynamic(0.0, 0.0, 0.0, 1.5, 0.03, &[placa(SURFACE_ABS_PLASTIC)]);
        let mut cena = Cena::nova(diante_da_placa(0.02), DVec3::new(-3.0, 0.0, 0.4), corpo);
        cena.corpos.bodies[0].vel = DVec3::new(5.0, 0.0, 0.0);
        let antes = cena.momento_horizontal();
        let impacto = cena.ate_o_impacto(400);
        let depois = cena.momento_horizontal();
        let erro = (depois.0 - antes.0).hypot(depois.1 - antes.1) / antes.0.hypot(antes.1);
        assert!(erro < 1e-9, "momento antes {antes:?}, depois {depois:?}, erro relativo {erro:e}");
        assert!(cena.kin.vel.x > 5.0, "a bola não foi rebatida: {:?}", cena.kin.vel);
        assert!(impacto.impulse_on_body.x < 0.0, "o corpo não sentiu a reação: {impacto:?}");
    }

    #[test]
    fn tempo_de_contato_cai_com_a_velocidade() {
        let mut anterior = f64::INFINITY;
        for v in [2.0, 5.0, 10.0, 20.0] {
            let corpo = ContactBody::fixed(0.0, 0.0, 0.0, &[placa(SURFACE_ABS_PLASTIC)]);
            let mut cena = Cena::nova(diante_da_placa(0.01), DVec3::new(-v, 0.0, 0.0), corpo);
            let t = cena.ate_o_impacto(400).duration_s;
            assert!((0.004..=0.015).contains(&t), "contato de {:.2} ms a {v} m/s", t * 1e3);
            assert!(t < anterior, "a {v} m/s o contato ({:.2} ms) não ficou mais curto", t * 1e3);
            anterior = t;
        }
    }

    #[test]
    fn massa_maior_devolve_mais_velocidade() {
        let saida = |corpo: ContactBody| {
            let mut cena = Cena::nova(diante_da_placa(0.01), DVec3::ZERO, corpo);
            cena.corpos.bodies[0].vel = DVec3::new(4.0, 0.0, 0.0);
            let impacto = cena.ate_o_impacto(400);
            (cena.kin.vel.x, impacto.body_delta_v)
        };
        // Corpo de massa infinita andando a 4 m/s: o limite.
        let limite = saida(ContactBody::fixed(0.0, 0.0, 0.0, &[placa(SURFACE_ABS_PLASTIC)]));
        assert_eq!(limite.1, 0.0);
        let mut anterior = (0.0, f64::INFINITY);
        for massa in [0.75, 1.5, 3.0, 6.0] {
            let corpo = ContactBody::dynamic(0.0, 0.0, 0.0, massa, massa * 0.02, &[placa(SURFACE_ABS_PLASTIC)]);
            let (v_bola, dv_corpo) = saida(corpo);
            assert!(
                v_bola > anterior.0 && dv_corpo < anterior.1,
                "{massa} kg: bola a {v_bola:.3} m/s e corpo perdeu {dv_corpo:.3} m/s; antes {anterior:?}"
            );
            anterior = (v_bola, dv_corpo);
        }
        assert!(
            anterior.0 < limite.0 && anterior.0 > 0.85 * limite.0,
            "6 kg deu {:.3} m/s; massa infinita deu {:.3} m/s",
            anterior.0,
            limite.0
        );
    }

    #[test]
    fn direcao_de_saida_segue_o_angulo() {
        let sem_atrito = BallProfile {
            static_friction_base: 0.0,
            kinetic_friction_base: 0.0,
            ..CANONICAL_FOOTBALL
        };
        let liso = SurfaceMaterial {
            mu_static: 0.0,
            mu_kinetic: 0.0,
            ..SURFACE_ABS_PLASTIC
        };
        let v_n = 5.0;
        let lancar = |perfil: BallProfile, material: SurfaceMaterial, graus: f64| {
            let v_t = v_n * f64::to_radians(graus).tan();
            let corpo = ContactBody::fixed(0.0, 0.0, 0.0, &[placa(material)]);
            let mut cena = Cena::nova(diante_da_placa(0.01), DVec3::new(-v_n, 0.0, v_t), corpo);
            cena.perfil = perfil;
            cena.cond = BallCondition::from_profile(&perfil, 42);
            cena.ate_o_impacto(400);
            (cena.kin.vel, cena.kin.omega, v_t)
        };
        // Restituição normal medida de frente, na mesma velocidade normal.
        let cor = lancar(sem_atrito, liso, 0.0).0.x / v_n;
        for graus in [15.0, 30.0, 45.0, 60.0] {
            let (vel, omega, v_t) = lancar(sem_atrito, liso, graus);
            assert!((vel.z - v_t).abs() < 1e-9 && omega.length() < 1e-9, "sem atrito a {graus}°: {vel:?} {omega:?}");
            let saida = vel.z.atan2(vel.x).to_degrees();
            let esperado = (f64::to_radians(graus).tan() / cor).atan().to_degrees();
            assert!((saida - esperado).abs() < 1.0, "a {graus}° saiu a {saida:.2}°, esperado {esperado:.2}°");
        }
        // Com atrito, a tangencial cai e o giro faz o ponto de contato andar contra ela.
        let (vel, omega, v_t) = lancar(CANONICAL_FOOTBALL, SURFACE_ABS_PLASTIC, 45.0);
        assert!(vel.z < v_t, "a tangencial não caiu: {} contra {v_t}", vel.z);
        assert!(omega.cross(DVec3::new(-R, 0.0, 0.0)).z < 0.0, "giro no sentido errado: {omega:?}");
    }

    /// Compressão máxima da bola contra a parede de concreto, de frente, a `v` m/s.
    fn compressao_na_parede(v: f64) -> f64 {
        let parede = [CollisionPlane { normal: DVec3::X, offset: 0.0, material: SURFACE_RIGID_CONCRETE }];
        let mut kin = BallKinematics::new(DVec3::new(0.5, ALTURA, 0.0), DVec3::new(-v, 0.0, 0.0), DVec3::ZERO);
        let mut cond = BallCondition::from_profile(&CANONICAL_FOOTBALL, 42);
        let mut def = BallGpuDeformation::default();
        let mut maior = 0.0_f64;
        for _ in 0..200 {
            step_single_ball(&CANONICAL_FOOTBALL, &mut kin, &mut cond, &mut def, &parede, &vacuo(), DT, true);
            maior = maior.max(R - kin.pos.x);
        }
        maior
    }

    /// A bola não entra no corpo mais do que entraria numa parede na mesma velocidade relativa: o
    /// contato não começa atrasado nem deixa a bola atravessar.
    #[test]
    fn sem_tunel_a_35_m_s() {
        let trave = RoundedBox {
            name: "trave",
            center: DVec3::new(0.0, ALTURA, 0.0),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.0, 1.0, 0.0),
            rounding: 0.04,
            material: SURFACE_GOAL_POST,
        };
        let casos = [
            ("trave fixa", ContactBody::fixed(0.0, 0.0, 0.0, &[trave]), 0.0, -35.0),
            ("placa a 10 m/s", ContactBody::dynamic(0.0, 0.0, 0.0, 1.5, 0.03, &[placa(SURFACE_ABS_PLASTIC)]), 10.0, -25.0),
        ];
        for (nome, corpo, v_corpo, v_bola) in casos {
            let mut cena = Cena::nova(DVec3::new(1.0, ALTURA, 0.0), DVec3::new(v_bola, 0.0, 0.0), corpo);
            cena.corpos.bodies[0].vel = DVec3::new(v_corpo, 0.0, 0.0);
            let mut maior = f64::NEG_INFINITY;
            for _ in 0..200 {
                cena.passo();
                let c = &cena.corpos.bodies[0];
                maior = maior.max(c.hit(&c.shapes[0].geometry, cena.kin.pos, R).depth);
            }
            let parede = compressao_na_parede(v_corpo - v_bola);
            assert!(maior < 1.05 * parede, "{nome}: a bola entrou {maior:.4} m; na parede, {parede:.4} m");
            assert!(cena.kin.vel.x > v_corpo, "{nome}: a bola não voltou: {:?}", cena.kin.vel);
        }
    }

    #[test]
    fn bola_parada_acorda_quando_o_corpo_chega() {
        let mut corpo = carrinho(1.5);
        corpo.vel = DVec3::new(3.0, 0.0, 0.0);
        let mut cena = Cena::nova(DVec3::new(0.7, R, 0.0), DVec3::ZERO, corpo);
        cena.planos = CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE).to_vec();
        cena.ambiente = FluidEnvironment::default();
        cena.kin.is_grounded = true;
        cena.kin.is_sleeping = true;
        for _ in 0..480 {
            cena.passo();
        }
        assert!(cena.kin.vel.x > 1.0 && cena.kin.pos.x > 1.0, "a bola não saiu do lugar: {:?}", cena.kin);
    }

    /// A janela sempre usa o contato contínuo; no modo de impulso instantâneo, o piso que entrou
    /// nela não pode ficar pendurado como contato contínuo depois que o corpo vai embora.
    #[test]
    fn modo_instantaneo_nao_herda_contato_da_janela() {
        // Como a janela pode deixar a bola: saindo do piso para cima, ainda 0,1 mm dentro dele, com
        // o piso em contato contínuo e o carrinho já longe. Descendo, o pouso do passo de sempre já
        // limparia o contato; subindo, só a regra do modo instantâneo limpa.
        let mut longe = carrinho(1.5);
        longe.x = -20.0;
        let mut cena = Cena::nova(DVec3::new(0.0, R - 0.0001, 0.0), DVec3::new(0.0, 1.0, 0.0), longe);
        cena.planos = CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE).to_vec();
        cena.ambiente = FluidEnvironment::default();
        cena.cond.contacts[0] = PlaneContact { plane_idx: 0, timer: 0.004, ..Default::default() };
        cena.cond.contact_count = 1;
        step_ball_with_bodies(&cena.perfil, &mut cena.kin, &mut cena.cond, &mut cena.def, &cena.planos, &mut cena.corpos, &cena.ambiente, DT, false);
        assert!(!cena.cond.in_continuous_contact(), "o piso ficou pendurado como contato contínuo");
    }

    #[test]
    fn sem_corpo_por_perto_o_passo_e_o_de_sempre() {
        let planos = CollisionPlane::room_box(44.0, 8.0, 24.0, SURFACE_RIGID_CONCRETE);
        let ambiente = FluidEnvironment::default();
        let inicio = BallKinematics::new(DVec3::new(5.0, 1.0, 0.0), DVec3::new(6.0, 2.0, 1.0), DVec3::new(0.0, 30.0, 0.0));
        let (mut a, mut b) = (inicio, inicio);
        let (mut ca, mut cb) = (
            BallCondition::from_profile(&CANONICAL_FOOTBALL, 42),
            BallCondition::from_profile(&CANONICAL_FOOTBALL, 42),
        );
        let (mut da, mut db) = (BallGpuDeformation::default(), BallGpuDeformation::default());
        let mut longe = ContactBodies {
            bodies: vec![ContactBody::fixed(-20.0, -10.0, 0.0, &[placa(SURFACE_ABS_PLASTIC)])],
            ..Default::default()
        };
        for _ in 0..2 * 960 {
            step_single_ball(&CANONICAL_FOOTBALL, &mut a, &mut ca, &mut da, &planos, &ambiente, DT, true);
            step_ball_with_bodies(&CANONICAL_FOOTBALL, &mut b, &mut cb, &mut db, &planos, &mut longe, &ambiente, DT, true);
        }
        assert_eq!((a.pos, a.vel, a.omega), (b.pos, b.vel, b.omega));
        assert_eq!(ca.completed_bounce_count, cb.completed_bounce_count);
    }

    /// Mesma sequência pseudoaleatória (xorshift) da varredura da TASK-BG-003.
    struct Gerador(u64);

    impl Gerador {
        fn proximo(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// Carrinho lançado contra a bola parada, rolando ou no ar, na arena do modo carrinho. A bola
    /// fica à frente do carrinho e até 25 cm para o lado, então pega placa, quina e chassi.
    fn cena_aleatoria(g: &mut Gerador) -> Cena {
        let massa = [0.75, 1.5, 3.0, 6.0][(g.proximo() * 4.0) as usize];
        let mut corpo = carrinho(massa);
        corpo.yaw = std::f64::consts::TAU * g.proximo();
        let (frente, esquerda) = (
            DVec3::new(corpo.yaw.cos(), 0.0, -corpo.yaw.sin()),
            DVec3::new(-corpo.yaw.sin(), 0.0, -corpo.yaw.cos()),
        );
        corpo.vel = frente * (2.0 + 8.0 * g.proximo());
        corpo.yaw_rate = 2.0 * g.proximo() - 1.0;
        let adiante = frente * (0.4 + 1.1 * g.proximo()) + esquerda * (0.5 * g.proximo() - 0.25);
        let tipo = (g.proximo() * 3.0) as usize;
        let rumo = std::f64::consts::TAU * g.proximo();
        let (altura, vel) = match tipo {
            0 => (R, DVec3::ZERO),
            1 => {
                let v = 3.0 * g.proximo();
                (R, DVec3::new(v * rumo.cos(), 0.0, v * rumo.sin()))
            }
            _ => {
                let v = 5.0 * g.proximo();
                (0.12 + 0.6 * g.proximo(), DVec3::new(v * rumo.cos(), 2.0 * g.proximo() - 1.0, v * rumo.sin()))
            }
        };
        let mut cena = Cena::nova(DVec3::new(adiante.x, altura, adiante.z), vel, corpo);
        if tipo < 2 {
            cena.kin.is_grounded = true;
            cena.kin.omega = DVec3::new(vel.z, 0.0, -vel.x) * (1.0 / R);
        }
        cena.planos = CollisionPlane::room_box(44.0, 8.0, 24.0, SURFACE_RIGID_CONCRETE).to_vec();
        cena.ambiente = FluidEnvironment::default();
        cena
    }

    /// Primeiro passo em que a energia fora de contato sobe mais de 2% (+5 mJ):
    /// `(caso, passo, J antes, J depois)`.
    fn ganhos_de_energia(n: usize) -> Vec<(usize, usize, f64, f64)> {
        let mut g = Gerador(0x9E37_79B9_7F4A_7C15);
        let mut ganhos = Vec::new();
        let mut tocaram = 0;
        for caso in 1..=n {
            let mut cena = cena_aleatoria(&mut g);
            let mut fora = cena.energia();
            for passo in 0..1440 {
                cena.passo();
                if cena.cond.in_continuous_contact() || cena.corpos.any_contact() {
                    continue;
                }
                let e = cena.energia();
                if e > fora * 1.02 + 0.005 {
                    ganhos.push((caso, passo, fora, e));
                    break;
                }
                fora = e;
            }
            tocaram += usize::from(cena.corpos.last_impact.is_some());
        }
        assert!(tocaram * 2 > n, "só {tocaram} de {n} cenas tiveram impacto: a varredura não testa o contato");
        ganhos
    }

    #[test]
    fn varredura_sem_ganho_de_energia() {
        let ganhos = ganhos_de_energia(120);
        assert!(ganhos.is_empty(), "{} de 120 cenas ganharam energia: {:?}", ganhos.len(), &ganhos[..ganhos.len().min(8)]);
    }

    #[test]
    #[ignore = "varredura completa de 1.200 cenas: cargo test -- --ignored"]
    fn varredura_completa_sem_ganho_de_energia() {
        let ganhos = ganhos_de_energia(1200);
        assert!(ganhos.is_empty(), "{} de 1.200 cenas ganharam energia: {:?}", ganhos.len(), &ganhos[..ganhos.len().min(8)]);
    }
}

/// TASK-RF-004: a bola contra os implementos do carrinho, peças movidas por atuador cinemático.
#[cfg(test)]
mod testes_implementos {
    use super::*;
    use crate::body_contact::{ContactBodies, ContactBody, RoundedBox, SURFACE_ABS_PLASTIC};
    use crate::implements::{Implement, ImplementCommand, ImplementKind, PUNCH_SPEEDS_M_S};
    use crate::profile::CANONICAL_FOOTBALL;

    const TICK: f64 = 1.0 / 240.0;
    const R: f64 = CANONICAL_FOOTBALL.radius;

    fn vacuo() -> FluidEnvironment {
        FluidEnvironment {
            air_density: 0.0,
            gravity: DVec3::ZERO,
            ..Default::default()
        }
    }

    /// Carrinho 1:10 com o implemento: chassi de 45 × 20 × 12 cm mais as peças. `massa = None`
    /// faz um carrinho de massa infinita, que anda na velocidade dada sem sentir a bola.
    fn carrinho(implemento: &Implement, massa: Option<f64>) -> ContactBody {
        let chassi = RoundedBox {
            name: "chassi",
            center: DVec3::new(0.0, 0.06, 0.0),
            rotation: DQuat::IDENTITY,
            half_extents: DVec3::new(0.215, 0.05, 0.09),
            rounding: 0.01,
            material: SURFACE_ABS_PLASTIC,
        };
        let mut formas = vec![chassi];
        formas.extend(implemento.shapes_at_step_start(SURFACE_ABS_PLASTIC).iter().map(|(s, _)| *s));
        match massa {
            Some(m) => ContactBody::dynamic(0.0, 0.0, 0.0, m, m * (0.45 * 0.45 + 0.2 * 0.2) / 12.0, &formas),
            None => ContactBody::fixed(0.0, 0.0, 0.0, &formas),
        }
    }

    struct Cena {
        kin: BallKinematics,
        cond: BallCondition,
        def: BallGpuDeformation,
        corpos: ContactBodies,
        implemento: Implement,
        planos: Vec<CollisionPlane>,
        ambiente: FluidEnvironment,
    }

    impl Cena {
        fn nova(implemento: Implement, massa: Option<f64>, bola: DVec3) -> Self {
            Self {
                kin: BallKinematics::new(bola, DVec3::ZERO, DVec3::ZERO),
                cond: BallCondition::from_profile(&CANONICAL_FOOTBALL, 42),
                def: BallGpuDeformation::default(),
                corpos: ContactBodies { bodies: vec![carrinho(&implemento, massa)], ..Default::default() },
                implemento,
                planos: Vec::new(),
                ambiente: vacuo(),
            }
        }

        /// Um passo fixo do modo carrinho: implemento, formas do início do passo e 4 subpassos.
        fn passo(&mut self, comando: &ImplementCommand) {
            self.implemento.step(comando, TICK);
            let corpo = &mut self.corpos.bodies[0];
            for (forma, (geometria, movimento)) in corpo.shapes[1..].iter_mut().zip(self.implemento.shapes_at_step_start(SURFACE_ABS_PLASTIC)) {
                forma.geometry = geometria;
                forma.motion = movimento;
            }
            for _ in 0..4 {
                step_ball_with_bodies(
                    &CANONICAL_FOOTBALL,
                    &mut self.kin,
                    &mut self.cond,
                    &mut self.def,
                    &self.planos,
                    &mut self.corpos,
                    &self.ambiente,
                    TICK / 4.0,
                    true,
                );
            }
        }

        /// Ajusta as juntas segurando o comando por `segundos`, antes de soltar a bola.
        fn posicionar(&mut self, eixos: [f64; 4], segundos: f64) {
            for _ in 0..(segundos / TICK).round() as usize {
                self.implemento.step(&ImplementCommand { axes: eixos, punch: false }, TICK);
            }
            self.implemento.step(&ImplementCommand::default(), TICK);
            self.corpos.bodies[0] = carrinho(&self.implemento, None);
        }

        fn momento_horizontal(&self) -> (f64, f64) {
            let m = CANONICAL_FOOTBALL.mass;
            self.corpos.bodies.iter().filter(|c| c.inv_mass > 0.0).fold(
                (m * self.kin.vel.x, m * self.kin.vel.z),
                |(px, pz), c| (px + c.vel.x / c.inv_mass, pz + c.vel.z / c.inv_mass),
            )
        }

        /// Energia mecânica da bola mais a cinética do carrinho, menos o trabalho dos atuadores (J).
        fn energia_sem_atuador(&self) -> f64 {
            let p = &CANONICAL_FOOTBALL;
            let g = -self.ambiente.gravity.y;
            let bola = 0.5 * p.mass * self.kin.vel.length_squared()
                + 0.5 * p.inertia * self.kin.omega.length_squared()
                + p.mass * g * (self.kin.pos.y - p.radius);
            let corpos = self.corpos.bodies.iter().filter(|c| c.inv_mass > 0.0).fold(0.0, |e, c| {
                e + 0.5 * c.vel.length_squared() / c.inv_mass + 0.5 * c.yaw_rate * c.yaw_rate / c.inv_yaw_inertia
            });
            bola + corpos - self.corpos.actuator_work_j
        }
    }

    fn socar() -> ImplementCommand {
        ImplementCommand { punch: true, ..Default::default() }
    }

    /// Bola parada diante do punho do pistão, à altura dele.
    fn diante_do_punho() -> DVec3 {
        DVec3::new(0.29 + 0.05 + R + 0.01, 0.11, 0.0)
    }

    #[test]
    fn momento_conservado_com_peca_em_movimento() {
        let mut cena = Cena::nova(Implement::new(ImplementKind::Punch), Some(1.75), diante_do_punho());
        cena.implemento.punch_speed_index = 3;
        let antes = cena.momento_horizontal();
        cena.passo(&socar());
        for _ in 0..120 {
            cena.passo(&ImplementCommand::default());
        }
        let impacto = cena.corpos.last_impact.expect("o soco não pegou a bola");
        let depois = cena.momento_horizontal();
        let erro = (depois.0 - antes.0).hypot(depois.1 - antes.1);
        assert!(erro < 1e-9 * (1.0 + depois.0.abs()), "momento antes {antes:?}, depois {depois:?}");
        assert!(cena.kin.vel.x > 0.0 && cena.corpos.bodies[0].vel.x < 0.0, "sem recuo do carrinho: {impacto:?}");
    }

    #[test]
    fn soco_mais_rapido_lanca_mais_rapido() {
        let mut anterior = (0.0, f64::INFINITY);
        for indice in 0..PUNCH_SPEEDS_M_S.len() {
            let mut cena = Cena::nova(Implement::new(ImplementKind::Punch), None, diante_do_punho());
            cena.implemento.punch_speed_index = indice;
            cena.passo(&socar());
            for _ in 0..120 {
                cena.passo(&ImplementCommand::default());
            }
            let impacto = cena.corpos.last_impact.expect("o soco não pegou a bola");
            let saida = cena.kin.vel.x;
            assert!(saida > anterior.0 && impacto.duration_s < anterior.1, "a {} m/s: {saida:.3} m/s, {:.2} ms; antes {anterior:?}", PUNCH_SPEEDS_M_S[indice], impacto.duration_s * 1e3);
            assert!(impacto.actuator_work_j > 0.0, "o atuador não trabalhou: {impacto:?}");
            anterior = (saida, impacto.duration_s);
        }
    }

    /// Invariância de Galileu: o punho a 4 m/s contra a bola parada dá o mesmo rebote, relativo ao
    /// punho, que a bola a 4 m/s contra o punho parado. Só fecha se o contato enxerga a velocidade
    /// da peça, não só a do carrinho.
    #[test]
    fn soco_e_bola_contra_punho_parado_dao_o_mesmo_rebote() {
        let mut socando = Cena::nova(Implement::new(ImplementKind::Punch), None, diante_do_punho());
        socando.implemento.punch_speed_index = 1;
        let v = PUNCH_SPEEDS_M_S[1];
        socando.passo(&socar());
        while socando.corpos.last_impact.is_none() {
            socando.passo(&ImplementCommand::default());
        }
        let rebote_socando = socando.kin.vel.x - v;

        let mut parado = Cena::nova(Implement::new(ImplementKind::Punch), None, diante_do_punho());
        parado.kin.vel = DVec3::new(-v, 0.0, 0.0);
        while parado.corpos.last_impact.is_none() {
            parado.passo(&ImplementCommand::default());
        }
        let rebote_parado = parado.kin.vel.x;
        assert!(
            (rebote_socando - rebote_parado).abs() < 0.01 * rebote_parado,
            "rebote relativo ao punho: socando {rebote_socando:.4} m/s, parado {rebote_parado:.4} m/s"
        );
        let entrada = socando.corpos.last_impact.map(|i| i.approach_speed).unwrap_or_default();
        assert!((entrada - v).abs() < 0.05 * v, "o contato viu a bola entrar a {entrada:.3} m/s");
    }

    #[test]
    fn angulo_da_lamina_desvia_a_bola() {
        let desvio = |eixo_angulo: f64| {
            let lamina = Implement::new(ImplementKind::Blade);
            let mut cena = Cena::nova(lamina, None, DVec3::new(0.8, 0.09, 0.0));
            cena.posicionar([0.0, eixo_angulo, 0.0, 0.0], 0.4);
            cena.kin.vel = DVec3::new(-5.0, 0.0, 0.0);
            for _ in 0..120 {
                cena.passo(&ImplementCommand::default());
            }
            assert!(cena.corpos.last_impact.is_some(), "a bola não bateu na lâmina");
            cena.kin.vel.z
        };
        let (direita, reta, esquerda) = (desvio(-1.0), desvio(0.0), desvio(1.0));
        assert!(direita > reta + 0.5 && esquerda < reta - 0.5, "desvios: direita {direita:.3}, reta {reta:.3}, esquerda {esquerda:.3}");
    }

    #[test]
    fn lamina_inclinada_levanta_a_bola() {
        let altura = |inclinacao: f64| {
            let lamina = Implement::new(ImplementKind::Blade);
            let mut cena = Cena::nova(lamina, None, DVec3::new(0.9, R, 0.0));
            cena.planos = CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE).to_vec();
            cena.ambiente = FluidEnvironment::default();
            cena.posicionar([inclinacao, 0.0, 0.0, 0.0], 0.9);
            cena.kin.is_grounded = true;
            cena.corpos.bodies[0].vel = DVec3::new(3.0, 0.0, 0.0);
            let mut maior = 0.0_f64;
            for _ in 0..240 {
                cena.passo(&ImplementCommand::default());
                maior = maior.max(cena.kin.pos.y);
            }
            maior
        };
        let (rampa, em_pe) = (altura(1.0), altura(0.0));
        assert!(rampa > em_pe + 0.03, "inclinada a bola subiu a {rampa:.3} m; em pé, {em_pe:.3} m");
    }

    /// Mesma sequência pseudoaleatória (xorshift) das varreduras anteriores.
    struct Gerador(u64);

    impl Gerador {
        fn proximo(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// Carrinho livre com um implemento mexendo as juntas ao acaso, e a bola parada ou rolando à
    /// frente dele, na arena: `(caso, passo, J antes, J depois)` do primeiro ganho.
    fn ganhos_com_atuador(n: usize) -> Vec<(usize, usize, f64, f64)> {
        let mut g = Gerador(0x9E37_79B9_7F4A_7C15);
        let (mut ganhos, mut tocaram) = (Vec::new(), 0);
        for caso in 1..=n {
            let tipo = [ImplementKind::Punch, ImplementKind::Blade, ImplementKind::Excavator][(g.proximo() * 3.0) as usize];
            let mut implemento = Implement::new(tipo);
            implemento.punch_speed_index = (g.proximo() * 4.0) as usize;
            let massa = [0.75, 1.5, 3.0, 6.0][(g.proximo() * 4.0) as usize] + implemento.mass_kg;
            // A bola começa fora de todas as peças, com folga de 1 cm.
            let corpo = carrinho(&implemento, None);
            let bola = loop {
                let candidata = DVec3::new(0.3 + 0.6 * g.proximo(), R, 0.4 * g.proximo() - 0.2);
                if corpo.shapes.iter().all(|s| corpo.hit(&s.geometry, candidata, R).depth < -0.01) {
                    break candidata;
                }
            };
            let mut cena = Cena::nova(implemento, Some(massa), bola);
            cena.planos = CollisionPlane::room_box(44.0, 8.0, 24.0, SURFACE_RIGID_CONCRETE).to_vec();
            cena.ambiente = FluidEnvironment::default();
            cena.kin.is_grounded = true;
            cena.kin.vel = DVec3::new(-2.0 * g.proximo(), 0.0, g.proximo() - 0.5);
            cena.corpos.bodies[0].vel = DVec3::new(3.0 * g.proximo(), 0.0, 0.0);
            let mut fora = cena.energia_sem_atuador();
            let mut eixos = [0.0; 4];
            for passo in 0..480 {
                if passo % 40 == 0 {
                    eixos = [0; 4].map(|_| (g.proximo() * 3.0).floor() - 1.0);
                }
                let comando = ImplementCommand { axes: eixos, punch: passo % 120 == 0 };
                cena.passo(&comando);
                if cena.cond.in_continuous_contact() || cena.corpos.any_contact() {
                    continue;
                }
                let e = cena.energia_sem_atuador();
                if e > fora + 0.02 * fora.abs() + 0.005 {
                    ganhos.push((caso, passo, fora, e));
                    break;
                }
                fora = e;
            }
            tocaram += usize::from(cena.corpos.last_impact.is_some());
        }
        assert!(tocaram * 2 > n, "só {tocaram} de {n} cenas tiveram impacto: a varredura não testa o contato");
        ganhos
    }

    #[test]
    fn varredura_sem_ganho_alem_do_atuador() {
        let ganhos = ganhos_com_atuador(60);
        assert!(ganhos.is_empty(), "{} de 60 cenas ganharam energia além do atuador: {:?}", ganhos.len(), &ganhos[..ganhos.len().min(8)]);
    }

    #[test]
    #[ignore = "varredura completa de 600 cenas: cargo test -- --ignored"]
    fn varredura_completa_sem_ganho_alem_do_atuador() {
        let ganhos = ganhos_com_atuador(600);
        assert!(ganhos.is_empty(), "{} de 600 cenas ganharam energia além do atuador: {:?}", ganhos.len(), &ganhos[..ganhos.len().min(8)]);
    }
}
