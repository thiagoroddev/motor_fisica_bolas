## Parte III — Síntese Unificada do Motor em Código Rust (`BallProfile` + `BallState` + Catálogo das 11 Bolas Canônicas)

> **Status: desenho original (out/2026), anterior ao código.** Fala de 11 bolas, incluindo Vôlei de Praia e Softbol, que não foram implementadas. O código é a fonte: as 10 bolas em `ALL_BALL_PROFILES` (`crates/nucleo_bolas/src/profile.rs`) e a física em `crates/nucleo_bolas/src/` (ADR-009).

Abaixo está a síntese unificada em Rust que separa o que é **universal a todas as 11 bolas** (`mass`, `radius`, `area`, `inertia_factor`, `inertia`, curva `cor_vs_speed`, `typical_contact_time`, `static_friction_base`, `kinetic_friction_base`, `tangential_restitution`, `rolling_resistance_base`, `axial_spin_decay_ground`) daquilo que é **peculiar a cada família física** através de *enums* modulares sem ramificações ad-hoc por esporte (`PneumaticModel`, `DeformationModel`, `DragModel`, `MagnusModel`, `SpinDecayModel` e `LowSpinWakeModel`).

### 3.1. Arquitetura de Tipos Unificada (`BallProfile` e `BallState`)

```rust
use bevy::prelude::*;

/// As 11 categorias de bolas do motor
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BallCategory {
    Football,          // 1. Bola de Futebol de Campo (Tamanho 5)
    Futsal,            // 2. Bola de Futsal (Tamanho 4 Baixo Rebote)
    Basketball,        // 3. Bola de Basquete (Tamanho 7 FIBA/NBA)
    VolleyballIndoor,  // 4. Bola de Vôlei Indoor (Tamanho 5 FIVB)
    VolleyballBeach,   // 5. Bola de Vôlei de Praia (Tamanho 5 Beach FIVB)
    Tennis,            // 6. Bola de Tênis de Campo (ITF Type 2 Pressurizada)
    PingPong,          // 7. Bola de Tênis de Mesa / Ping-Pong (ITTF 40+ ABS)
    Golf,              // 8. Bola de Golfe (USGA/R&A Tour Multicamada)
    Baseball,          // 9. Bola de Beisebol (MLB/NCAA 108 Costuras)
    Softball,          // 10. Bola de Softbol (Fastpitch 12")
    Superball,         // 11. Super Ball / Bola-Pula (Elastômero Maciço Polibutadieno/Zectron)
}

/// 1. Modelo Pneumático (Bolas Infladas vs. Não-Pressurizadas / Maciças / Casca Rígida)
#[derive(Clone, Copy, Debug)]
pub enum PneumaticModel {
    /// Bolas maciças (Golfe, Beisebol, Softbol, Superball) ou casca em pressão ambiente (Ping-Pong)
    NonPressurized,

    /// Bolas pressurizadas onde a pressão manométrica (kPa) afeta COR e Rigidez
    Pressurized {
        nominal_kpa: f32,          // Pressão padrão de jogo (kPa manométrico)
        min_regulation_kpa: f32,   // Mínimo regulamentar (kPa)
        max_regulation_kpa: f32,   // Máximo regulamentar (kPa)
        min_sandbox_kpa: f32,      // Mínimo permitido no slider do sandbox (kPa)
        max_sandbox_kpa: f32,      // Máximo permitido no slider do sandbox (kPa)
        cor_pressure_coeff: f32,   // Sensibilidade do COR à pressão
        cor_pressure_is_multiplicative: bool, // true: e * (1 + c*(P/P0 - 1)); false: e + c*(P - P0)/P_scale
        cor_clamp_min: f32,
        cor_clamp_max: f32,
        leak_rate_per_sec: f32,    // Taxa de perda de pressão opcional (s^-1)
    },
}

/// 2. Modelo Estrutural de Deformação e Rigidez Efetiva F(delta, v_n, P)
#[derive(Clone, Copy, Debug)]
pub enum DeformationModel {
    /// Polinomial escalonado por pressão: F(x, P) = s_p(P) * (k1*x + k2*x^2 + k3*x^3)
    /// Usado em Futebol, Futsal, Basquete, Vôlei Indoor e Vôlei de Praia
    PneumaticPolynomial {
        k1_linear: f32,            // N/m
        k2_quadratic: f32,         // N/m^2
        k3_cubic: f32,             // N/m^3
        nominal_effective_k: f32,  // Rigidez secante de referência (N/m)
        sp_base: f32,              // Fator fixo da carcaça sem pressão: s_p = sp_base + (1 - sp_base)*(P/P0)^sp_exp
        sp_exponent: f32,          // Expoente de pressão (1.0 linear ou 0.65 potência no Futsal)
        damping_ratio_ref: f32,    // Razão de amortecimento equivalente (zeta)
    },

    /// Rigidez dependente da velocidade normal via Lookup Table k(|v_n|) (+ fluxo de momento opcional no Tênis)
    /// Usado em Tênis de Campo, Golfe, Beisebol e Softbol
    VelocityDependentLUT {
        stiffness_vs_speed: &'static [(f32, f32)], // (|v_n| m/s, k_eff N/m)
        damping_ratio_ref: f32,                    // zeta equivalente
        momentum_flux_coeff: f32,                  // > 0 apenas no Tênis (pico inicial nos primeiros 0.6 ms)
    },

    /// Lei de potência de elastômero maciço F(delta) = K * delta^p com trava progressiva (Hardening)
    /// Usado na Superball (p = 1.32, k_ref = 45_000 N/m em delta_ref = 4 mm)
    ElastomerPowerLaw {
        k_ref: f32,                // 45_000.0 N/m
        delta_ref: f32,            // 0.004 m (4 mm)
        exponent: f32,             // 1.32 (k(delta) = k_ref * (delta / delta_ref)^(exponent - 1))
        soft_limit_m: f32,         // 0.0060 m (6.0 mm: início do hardening)
        hard_limit_m: f32,         // 0.0075 m (7.5 mm: trava geométrica 0.35 * R)
        damping_ratio_ref: f32,    // 0.041
    },

    /// Casca fina polimérica com flambagem reversível (Reissner -> Snap-Through -> Pogorelov)
    /// Usado no Ping-Pong (ABS 40+)
    ThinShellBuckling {
        k_pre_buckling: f32,       // 16_500.0 N/m (regime esférico de Reissner)
        k_post_buckling: f32,      // 4_200.0 N/m (inversão de calota de Pogorelov)
        buckling_delta_m: f32,     // 0.00068 m (0.68 mm -> F_b ~ 11.2 N)
        plastic_dent_delta_m: f32, // 0.0035 m (3.5 mm -> limite de amassado permanente)
        damping_ratio_ref: f32,    // 0.036
    },
}

/// 3. Modelo de Coeficiente de Arrasto Aerodinâmico Cd(v_air, Re, S_p)
#[derive(Clone, Copy, Debug)]
pub enum DragModel {
    /// Lookup Table direta por velocidade relativa ao ar (m/s, Cd) + arrasto induzido por spin
    SpeedLUT {
        lut: &'static [(f32, f32)],
        spin_drag_slope: f32,      // Delta Cd = spin_drag_slope * S_p
    },

    /// Lookup Table por Número de Reynolds (Re, Cd) + arrasto induzido por spin
    /// Usado em Vôlei de Praia e Golfe
    ReynoldsLUT {
        lut: &'static [(f32, f32)],
        spin_drag_slope: f32,
    },
}

/// 4. Modelo de Sustentação Rotacional de Magnus (CL ou Força Direta)
#[derive(Clone, Copy, Debug)]
pub enum MagnusModel {
    /// Saturação exponencial: CL(S_p) = cl_max * (1 - exp(-alpha * S_p))
    /// Usado em Futebol e Basquete
    ExponentialSaturation {
        cl_max: f32,
        alpha: f32,
    },

    /// Saturação por tangente hiperbólica: CL(S_p) = cl_max * tanh(gain * S_p)
    /// Usado em Futsal e Vôlei de Praia
    TanhSaturation {
        cl_max: f32,
        gain: f32,
    },

    /// Linear com teto: CL(S_p) = clamp(slope * S_p, 0.0, cl_max)
    /// Usado em Tênis de Campo, Ping-Pong, Softbol e Superball
    LinearClamped {
        slope: f32,
        cl_max: f32,
    },

    /// Polinomial quadrático côncavo: CL(S_p) = a1*S_p - a2*S_p^2 até s_cap (teto cl_cap)
    /// Usado no Golfe (1.7*S_p - 2.4*S_p^2, teto 0.30 em S_p >= 0.30)
    ConcaveQuadratic {
        a1: f32,
        a2: f32,
        s_cap: f32,
        cl_cap: f32,
    },

    /// Racional de Cross/Nathan: CL(S_p) = min(S_p / (k1 + k2 * S_p), cl_max)
    /// Usado no Beisebol (S_p / (0.4 + 2.32 * S_p), teto 0.38)
    RationalCross {
        k1: f32,
        k2: f32,
        cl_max: f32,
    },

    /// Lei de potência empírica direta em Newtons: F_M = coeff * n_rps^spin_exp * V^speed_exp
    /// Usado no Vôlei Indoor (Kao et al. 1994: 4.1e-5 * n^0.8 * V^2.4)
    EmpiricalPowerLawForce {
        coeff: f32,
        spin_exp: f32,
        speed_exp: f32,
    },
}

/// 5. Modelo de Decaimento de Spin no Ar (Spin Decay)
#[derive(Clone, Copy, Debug)]
pub enum SpinDecayModel {
    /// Constante de tempo fixa: omega(t + dt) = omega(t) * exp(-dt / tau_sec)
    /// Usado em Basquete, Vôlei Indoor, Tênis, Golfe, Beisebol, Softbol e Superball
    ExponentialTimeConstant {
        tau_sec: f32,
    },

    /// Taxa proporcional à velocidade do ar: omega(t + dt) = omega(t) * exp(-k_v * v_air * dt)
    /// Usado no Futebol de Campo (k_v = 0.0015 m^-1) e Futsal
    VelocityProportional {
        k_v_per_meter: f32,
    },

    /// Constante de tempo dependente da velocidade: tau(v) = clamp(tau_0 - slope * v_air, tau_min, tau_max)
    /// Usado no Vôlei de Praia (tau = clamp(18.0 - 0.4 * v, 8.0, 18.0))
    SpeedDependentTau {
        tau_zero: f32,
        slope: f32,
        tau_min: f32,
        tau_max: f32,
    },

    /// Torque resistivo viscoso + quadrático no ar: d(omega)/dt = -(c1*omega + c2*|omega|*omega) / I
    /// Usado no Ping-Pong (casca ultraleve de 2.7 g onde rotações de 900 rad/s decaem de forma não-linear)
    QuadraticAerodynamicTorque {
        linear_damping_rate: f32,  // s^-1
        quad_damping_coeff: f32,   // adimensional
    },
}

/// 6. Modelo de Instabilidade de Baixo Giro (Float Serve / Knuckleball / Seam-Shifted Wake)
#[derive(Clone, Copy, Debug)]
pub enum LowSpinWakeModel {
    /// Sem instabilidade de baixo giro perceptível (Futsal, Ping-Pong, Golfe, Superball, Tênis padrão)
    None,

    /// Coeficiente adimensional C_K modulado por janela de spin S_p e banda de velocidade (Futebol e Basquete)
    BandpassCoefficient {
        ck_max: f32,
        s_full: f32,
        s_zero: f32,
        v_enter_start: f32,
        v_enter_full: f32,
        v_exit_start: f32,
        v_exit_zero: f32,
        noise_freq_hz: f32,
    },

    /// Processo Ornstein-Uhlenbeck de força RMS medida a 15 m/s (Vôlei Indoor)
    OrnsteinUhlenbeckForceRMS {
        ref_speed: f32,            // 15.0 m/s
        force_rms_at_ref: f32,     // 0.65 N
        s_full: f32,               // 0.02
        s_zero: f32,               // 0.08
        correlation_time_sec: f32, // 0.15 s
        panel_orientation_mod: f32,// 0.25 (±25%)
    },

    /// Gaussiana dupla em Número de Reynolds e Spin Ratio (Vôlei de Praia)
    GaussianReynoldsFloat {
        c_float_max: f32,          // 0.035
        re_center: f32,            // 180_000.0
        re_width: f32,             // 55_000.0
        spin_width: f32,           // 0.06
        noise_freq_hz: f32,        // 4.0 Hz
    },

    /// Assimetria determinística de costura (Knuckleball / Seam-Shifted Wake em Beisebol e Softbol)
    DeterministicSeamWake {
        seam_cd_amp: f32,          // ±0.03 no Softbol
        seam_side_cl_amp: f32,     // 0.12 no Beisebol (sin(4*phi)), 0.02 no Softbol
        spin_fade_omega: f32,      // ~31.4 rad/s (300 rpm) no Beisebol, 80.0 rad/s no Softbol
        lobe_multiplier: f32,      // 4.0 (4 lóbulos de costura no Beisebol) ou 2.0 (Softbol)
    },
}

/// ============================================================================
/// PERFIL FÍSICO UNIFICADO DE UMA BOLA CANÔNICA (`BallProfile`)
/// ============================================================================
#[derive(Clone, Copy, Debug)]
pub struct BallProfile {
    pub category: BallCategory,
    pub display_name: &'static str,

    // --- 1. Variáveis Comuns de Massa, Geometria e Inércia ---
    pub mass: f32,                       // Massa nominal (kg)
    pub radius: f32,                     // Raio externo nominal (m)
    pub area: f32,                       // Área de seção transversal pi * R^2 (m^2)
    pub inertia_factor: f32,             // Fator adimensional alpha = I / (m * R^2)
    pub inertia: f32,                    // Momento de inércia axial I (kg * m^2)

    // --- 2. Variáveis Comuns de Impacto Normal ---
    pub cor_vs_speed: &'static [(f32, f32)], // Curva base (|v_n| m/s, COR)
    pub sleep_velocity_threshold: f32,   // Corte para repouso vertical sem micro-quiques (m/s)
    pub typical_contact_time: f32,       // Tempo de contato de referência no piso rígido (s)
    pub max_visual_compression: f32,     // Deformação máxima visual / física (m)

    // --- 3. Variáveis Comuns de Impacto Oblíquo, Atrito e Rolamento ---
    pub static_friction_base: f32,       // Coeficiente estático de referência mu_s
    pub kinetic_friction_base: f32,      // Coeficiente cinético de referência mu_k
    pub tangential_restitution: f32,     // Restituição elástica tangencial e_x / e_t (0.0 a 0.76)
    pub rolling_resistance_base: f32,    // Coeficiente base de resistência ao rolamento C_rr
    pub axial_spin_decay_ground: f32,    // Decaimento de spin axial tipo pião no chão (s^-1)

    // --- 4. Módulos Polimórficos das Peculiaridades ---
    pub pneumatic: PneumaticModel,
    pub deformation: DeformationModel,
    pub drag: DragModel,
    pub magnus: MagnusModel,
    pub spin_decay_air: SpinDecayModel,
    pub low_spin_wake: LowSpinWakeModel,
}

/// ============================================================================
/// ESTADO DINÂMICO EM TEMPO DE EXECUÇÃO (`BallState` — Componente ECS por Bola)
/// ============================================================================
#[derive(Component, Clone, Debug)]
pub struct BallState {
    pub category: BallCategory,
    pub position: Vec3,                  // m
    pub velocity: Vec3,                  // m/s
    pub orientation: Quat,               // Orientação 3D (costuras / painéis / renderização)
    pub angular_velocity: Vec3,          // rad/s
    pub pressure_kpa: f32,               // Pressão manométrica atual (kPa; 0.0 se NonPressurized)
    pub temperature_celsius: f32,        // Temperatura atual da bola (°C; padrão 20.0 - 23.0 °C)
    pub wetness: f32,                    // Umidade superficial (0.0 seca a 1.0 encharcada)
    pub water_mass_kg: f32,              // Massa extra de água absorvida (kg)
    pub wear: f32,                       // Desgaste superficial / feltro (0.0 nova a 1.0 gasta)
    pub plastic_dent_m: f32,             // Amassado plástico acumulado (m, relevante no Ping-Pong)
    pub is_grounded: bool,
    pub is_sleeping: bool,
    pub contact_normal: Vec3,
    pub visual_compression_m: f32,       // Achatamento instantâneo para o shader (m)
    pub float_noise_side: f32,           // Estado contínuo do processo estocástico lateral
    pub float_noise_vertical: f32,       // Estado contínuo do processo estocástico vertical
}
```

---

### 3.2. Catálogo Canônico das 11 Bolas em Rust (`BALL_PROFILES`)

Cada constante abaixo consolida em **uma única bola representativa por categoria** todos os valores dos documentos `3. Síntese...`:

```rust
use std::f32::consts::PI;

// ============================================================================
// LUTs ESTÁTICAS DAS 11 BOLAS CANÔNICAS
// ============================================================================

// 1. Futebol de Campo (Tamanho 5)
pub const FOOTBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.85), (2.0, 0.84), (6.26, 0.83), (10.0, 0.80), (15.0, 0.76), (20.0, 0.72), (30.0, 0.68),
];
pub const FOOTBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.47), (8.0, 0.45), (10.0, 0.35), (12.0, 0.22), (14.5, 0.16), (20.0, 0.18), (30.0, 0.20), (40.0, 0.21),
];

// 2. Futsal (Tamanho 4 Baixo Rebote)
pub const FUTSAL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.60), (2.0, 0.60), (4.0, 0.58), (6.26, 0.55), (10.0, 0.52), (15.0, 0.49), (20.0, 0.47), (30.0, 0.45),
];
pub const FUTSAL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.47), (6.0, 0.47), (10.0, 0.38), (14.0, 0.25), (18.0, 0.20), (25.0, 0.21), (35.0, 0.22),
];

// 3. Basquete (Tamanho 7 FIBA/NBA)
pub const BASKETBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.84), (2.0, 0.82), (5.94, 0.78), (10.0, 0.73), (15.0, 0.68), (20.0, 0.64),
];
pub const BASKETBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (6.0, 0.48), (9.0, 0.34), (12.0, 0.21), (16.0, 0.18), (25.0, 0.20),
];

// 4. Vôlei Indoor (Tamanho 5 FIVB)
pub const VOLLEY_INDOOR_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.86), (1.0, 0.84), (4.43, 0.79), (10.0, 0.74), (20.0, 0.68), (30.0, 0.64), (40.0, 0.61),
];
pub const VOLLEY_INDOOR_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (10.0, 0.50), (15.0, 0.45), (18.0, 0.32), (20.0, 0.20), (21.0, 0.15), (25.0, 0.16), (30.0, 0.18), (35.0, 0.20),
];

// 5. Vôlei de Praia (Tamanho 5 Beach FIVB)
pub const VOLLEY_BEACH_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.80), (2.0, 0.78), (4.43, 0.755), (6.0, 0.74), (10.0, 0.71), (15.0, 0.68), (25.0, 0.67),
];
pub const VOLLEY_BEACH_CD_RE_LUT: &[(f32, f32)] = &[
    (100_000.0, 0.46), (130_000.0, 0.45), (150_000.0, 0.39), (170_000.0, 0.30),
    (200_000.0, 0.20), (250_000.0, 0.17), (350_000.0, 0.19), (400_000.0, 0.20),
];

// 6. Tênis de Campo (ITF Type 2 Pressurizada)
pub const TENNIS_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.81), (3.0, 0.79), (7.0, 0.75), (15.0, 0.66), (25.0, 0.57), (35.0, 0.52), (45.0, 0.49),
];
pub const TENNIS_STIFFNESS_LUT: &[(f32, f32)] = &[
    (0.0, 21_000.0), (5.0, 22_000.0), (15.0, 25_000.0), (30.0, 28_500.0), (45.0, 30_000.0),
];
pub const TENNIS_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.65), (10.0, 0.63), (20.0, 0.60), (30.0, 0.57), (45.0, 0.55), (65.0, 0.54),
];

// 7. Tênis de Mesa / Ping-Pong (ITTF 40+ ABS)
pub const PINGPONG_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.90), (2.45, 0.895), (5.0, 0.87), (10.0, 0.82), (13.0, 0.78), (20.0, 0.64), (25.0, 0.55),
];
pub const PINGPONG_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (2.0, 0.47), (5.0, 0.44), (10.0, 0.415), (20.0, 0.405), (35.0, 0.40),
];

// 8. Golfe (USGA/R&A Tour Multicamada)
pub const GOLF_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.89), (2.0, 0.88), (10.0, 0.85), (20.0, 0.82), (35.0, 0.795), (45.0, 0.775), (60.0, 0.74), (75.0, 0.71),
];
pub const GOLF_STIFFNESS_LUT: &[(f32, f32)] = &[
    (0.0, 1_200_000.0), (10.0, 1_350_000.0), (25.0, 1_650_000.0), (45.0, 2_000_000.0), (70.0, 2_300_000.0),
];
pub const GOLF_CD_RE_LUT: &[(f32, f32)] = &[
    (30_000.0, 0.50), (50_000.0, 0.48), (65_000.0, 0.34), (80_000.0, 0.22),
    (110_000.0, 0.215), (160_000.0, 0.23), (220_000.0, 0.24),
];

// 9. Beisebol (MLB/NCAA 108 Costuras)
pub const BASEBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.60), (5.0, 0.58), (15.0, 0.55), (26.8, 0.546), (40.0, 0.50), (50.0, 0.47), (65.0, 0.43), (80.0, 0.40),
];
pub const BASEBALL_STIFFNESS_LUT: &[(f32, f32)] = &[
    (0.0, 260_000.0), (5.0, 350_000.0), (15.0, 750_000.0), (26.8, 1_300_000.0), (45.0, 1_850_000.0), (60.0, 2_100_000.0),
];
pub const BASEBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.50), (10.0, 0.48), (20.0, 0.40), (30.0, 0.35), (40.0, 0.335), (50.0, 0.33),
];

// 10. Softbol (Fastpitch 12")
pub const SOFTBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.53), (5.0, 0.53), (10.0, 0.52), (20.0, 0.50), (30.0, 0.46), (40.0, 0.42), (55.0, 0.38), (70.0, 0.36),
];
pub const SOFTBALL_STIFFNESS_LUT: &[(f32, f32)] = &[
    (5.0, 1_000_000.0), (15.0, 1_100_000.0), (21.0, 1_180_000.0), (30.0, 1_330_000.0), (40.0, 1_380_000.0),
];
pub const SOFTBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.42), (5.0, 0.42), (10.0, 0.41), (20.0, 0.38), (30.0, 0.34), (40.0, 0.35), (50.0, 0.36),
];

// 11. Super Ball / Bola-Pula (43 mm Zectron / Polibutadieno)
pub const SUPERBALL_COR_LUT: &[(f32, f32)] = &[
    (0.0, 0.92), (1.0, 0.91), (3.8, 0.88), (6.0, 0.86), (10.0, 0.83), (15.0, 0.80), (25.0, 0.80),
];
pub const SUPERBALL_CD_LUT: &[(f32, f32)] = &[
    (0.0, 0.47), (15.0, 0.47), (25.0, 0.44), (40.0, 0.38),
];

// ============================================================================
// DEFINIÇÃO DAS 11 BOLAS CANÔNICAS
// ============================================================================

/// 1. Bola de Futebol de Campo Canônica (Tamanho 5)
pub const CANONICAL_FOOTBALL: BallProfile = BallProfile {
    category: BallCategory::Football,
    display_name: "Futebol de Campo (Tam. 5)",
    mass: 0.432,
    radius: 0.1095,
    area: PI * 0.1095 * 0.1095,
    inertia_factor: 0.625,
    inertia: 0.00324,
    cor_vs_speed: FOOTBALL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0090,
    max_visual_compression: 0.045,
    static_friction_base: 0.55,
    kinetic_friction_base: 0.42,
    tangential_restitution: 0.15,
    rolling_resistance_base: 0.065, // Grama padrão (reduzido p/ 0.010 em concreto/madeira via SurfaceMaterial)
    axial_spin_decay_ground: 1.2,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 80.0,
        min_regulation_kpa: 60.0,
        max_regulation_kpa: 110.0,
        min_sandbox_kpa: 20.0,
        max_sandbox_kpa: 140.0,
        cor_pressure_coeff: 0.00078, // +0.078 por bar (100 kPa)
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.30,
        cor_clamp_max: 0.88,
        leak_rate_per_sec: 1.5e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 33_100.0,
        k2_quadratic: 250_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 33_100.0,
        sp_base: 0.438, // 14.5 / 33.1
        sp_exponent: 1.0,
        damping_ratio_ref: 0.059,
    },
    drag: DragModel::SpeedLUT {
        lut: FOOTBALL_CD_LUT,
        spin_drag_slope: 0.05,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.34,
        alpha: 4.0,
    },
    spin_decay_air: SpinDecayModel::VelocityProportional {
        k_v_per_meter: 0.0015,
    },
    low_spin_wake: LowSpinWakeModel::BandpassCoefficient {
        ck_max: 0.10,
        s_full: 0.03,
        s_zero: 0.10,
        v_enter_start: 12.0,
        v_enter_full: 17.0,
        v_exit_start: 30.0,
        v_exit_zero: 35.0,
        noise_freq_hz: 0.8,
    },
};

/// 2. Bola de Futsal Canônica (Tamanho 4 Baixo Rebote)
pub const CANONICAL_FUTSAL: BallProfile = BallProfile {
    category: BallCategory::Futsal,
    display_name: "Futsal (Tam. 4 Low-Bounce)",
    mass: 0.420,
    radius: 0.1003,
    area: PI * 0.1003 * 0.1003,
    inertia_factor: 0.631,
    inertia: 0.00267,
    cor_vs_speed: FUTSAL_COR_LUT,
    sleep_velocity_threshold: 0.18,
    typical_contact_time: 0.0105,
    max_visual_compression: 0.052,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.05,
    rolling_resistance_base: 0.035,
    axial_spin_decay_ground: 1.5,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 70.0,
        min_regulation_kpa: 60.0,
        max_regulation_kpa: 90.0,
        min_sandbox_kpa: 30.0,
        max_sandbox_kpa: 110.0,
        cor_pressure_coeff: 0.00286, // +0.20 * (P/70 - 1)
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.35,
        cor_clamp_max: 0.65,
        leak_rate_per_sec: 1.5e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 22_000.0,
        k2_quadratic: 180_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 22_000.0,
        sp_base: 0.0,
        sp_exponent: 0.65,
        damping_ratio_ref: 0.19,
    },
    drag: DragModel::SpeedLUT {
        lut: FUTSAL_CD_LUT,
        spin_drag_slope: 0.03,
    },
    magnus: MagnusModel::TanhSaturation {
        cl_max: 0.28,
        gain: 4.0,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.5, // lambda = 0.08 s^-1
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 3. Bola de Basquete Canônica (Tamanho 7 FIBA/NBA)
pub const CANONICAL_BASKETBALL: BallProfile = BallProfile {
    category: BallCategory::Basketball,
    display_name: "Basquete (Tam. 7 Oficial)",
    mass: 0.600,
    radius: 0.1205,
    area: PI * 0.1205 * 0.1205,
    inertia_factor: 0.633,
    inertia: 0.00551,
    cor_vs_speed: BASKETBALL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0110,
    max_visual_compression: 0.040,
    static_friction_base: 0.72,
    kinetic_friction_base: 0.55,
    tangential_restitution: 0.35,
    rolling_resistance_base: 0.012,
    axial_spin_decay_ground: 1.4,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 55.0,
        min_regulation_kpa: 51.7,
        max_regulation_kpa: 58.6,
        min_sandbox_kpa: 15.0,
        max_sandbox_kpa: 95.0,
        cor_pressure_coeff: 0.0022,
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.40,
        cor_clamp_max: 0.88,
        leak_rate_per_sec: 1.0e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 28_000.0,
        k2_quadratic: 450_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 45_000.0,
        sp_base: 0.35,
        sp_exponent: 1.0,
        damping_ratio_ref: 0.079,
    },
    drag: DragModel::SpeedLUT {
        lut: BASKETBALL_CD_LUT,
        spin_drag_slope: 0.04,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.22,
        alpha: 3.5,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 11.0,
    },
    low_spin_wake: LowSpinWakeModel::BandpassCoefficient {
        ck_max: 0.04,
        s_full: 0.03,
        s_zero: 0.09,
        v_enter_start: 8.0,
        v_enter_full: 11.0,
        v_exit_start: 16.0,
        v_exit_zero: 20.0,
        noise_freq_hz: 1.2,
    },
};

/// 4. Bola de Vôlei Indoor Canônica (Tamanho 5 FIVB)
pub const CANONICAL_VOLLEYBALL_INDOOR: BallProfile = BallProfile {
    category: BallCategory::VolleyballIndoor,
    display_name: "Vôlei Indoor (Tam. 5 FIVB)",
    mass: 0.270,
    radius: 0.1050,
    area: PI * 0.1050 * 0.1050,
    inertia_factor: 0.6667,
    inertia: 0.00199,
    cor_vs_speed: VOLLEY_INDOOR_COR_LUT,
    sleep_velocity_threshold: 0.14,
    typical_contact_time: 0.0100,
    max_visual_compression: 0.045,
    static_friction_base: 0.45,
    kinetic_friction_base: 0.30,
    tangential_restitution: 0.10,
    rolling_resistance_base: 0.020,
    axial_spin_decay_ground: 1.1,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 31.0,
        min_regulation_kpa: 29.4,
        max_regulation_kpa: 31.9,
        min_sandbox_kpa: 15.0,
        max_sandbox_kpa: 45.0,
        cor_pressure_coeff: 0.77, // Multiplicativo: e * (1 + 0.77 * (P/31 - 1))
        cor_pressure_is_multiplicative: true,
        cor_clamp_min: 0.45,
        cor_clamp_max: 0.90,
        leak_rate_per_sec: 4.06e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 20_000.0,
        k2_quadratic: 0.0,
        k3_cubic: 30_000_000.0,
        nominal_effective_k: 30_000.0,
        sp_base: 0.40, // s_p = 0.40 + 0.60 * (P / 31.0)
        sp_exponent: 1.0,
        damping_ratio_ref: 0.075,
    },
    drag: DragModel::SpeedLUT {
        lut: VOLLEY_INDOOR_CD_LUT,
        spin_drag_slope: 0.02,
    },
    magnus: MagnusModel::EmpiricalPowerLawForce {
        coeff: 4.1e-5,
        spin_exp: 0.8,
        speed_exp: 2.4,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.0,
    },
    low_spin_wake: LowSpinWakeModel::OrnsteinUhlenbeckForceRMS {
        ref_speed: 15.0,
        force_rms_at_ref: 0.65,
        s_full: 0.02,
        s_zero: 0.08,
        correlation_time_sec: 0.15,
        panel_orientation_mod: 0.25,
    },
};

/// 5. Bola de Vôlei de Praia Canônica (Tamanho 5 Beach FIVB)
pub const CANONICAL_VOLLEYBALL_BEACH: BallProfile = BallProfile {
    category: BallCategory::VolleyballBeach,
    display_name: "Vôlei de Praia (Tam. 5 Beach FIVB)",
    mass: 0.270,
    radius: 0.10663,
    area: PI * 0.10663 * 0.10663,
    inertia_factor: 0.6667,
    inertia: 0.00205,
    cor_vs_speed: VOLLEY_BEACH_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0110,
    max_visual_compression: 0.050,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.08,
    rolling_resistance_base: 0.100, // Referência em areia firme (reduz em piso rígido via SurfaceMaterial)
    axial_spin_decay_ground: 2.2,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 20.0,
        min_regulation_kpa: 17.1,
        max_regulation_kpa: 22.1,
        min_sandbox_kpa: 10.0,
        max_sandbox_kpa: 35.0,
        cor_pressure_coeff: 0.005, // Aditivo: e_0(v) + 0.005 * (P_kPa - 20.0)
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.65,
        cor_clamp_max: 0.81,
        leak_rate_per_sec: 4.0e-7,
    },
    deformation: DeformationModel::PneumaticPolynomial {
        k1_linear: 16_000.0,
        k2_quadratic: 400_000.0,
        k3_cubic: 0.0,
        nominal_effective_k: 22_000.0,
        sp_base: 0.3636, // 8000 / 22000; s_p = (8000 + 14000*(P/20)) / 22000
        sp_exponent: 1.0,
        damping_ratio_ref: 0.090,
    },
    drag: DragModel::ReynoldsLUT {
        lut: VOLLEY_BEACH_CD_RE_LUT,
        spin_drag_slope: 0.02,
    },
    magnus: MagnusModel::TanhSaturation {
        cl_max: 0.22,
        gain: 3.5,
    },
    spin_decay_air: SpinDecayModel::SpeedDependentTau {
        tau_zero: 18.0,
        slope: 0.4,
        tau_min: 8.0,
        tau_max: 18.0,
    },
    low_spin_wake: LowSpinWakeModel::GaussianReynoldsFloat {
        c_float_max: 0.035,
        re_center: 180_000.0,
        re_width: 55_000.0,
        spin_width: 0.06,
        noise_freq_hz: 4.0,
    },
};

/// 6. Bola de Tênis de Campo Canônica (ITF Type 2 Pressurizada)
pub const CANONICAL_TENNIS: BallProfile = BallProfile {
    category: BallCategory::Tennis,
    display_name: "Tênis de Campo (ITF Type 2)",
    mass: 0.0577,
    radius: 0.0335,
    area: PI * 0.0335 * 0.0335,
    inertia_factor: 0.550,
    inertia: 3.56e-5,
    cor_vs_speed: TENNIS_COR_LUT,
    sleep_velocity_threshold: 0.12,
    typical_contact_time: 0.0045,
    max_visual_compression: 0.018,
    static_friction_base: 0.62,
    kinetic_friction_base: 0.46,
    tangential_restitution: 0.22,
    rolling_resistance_base: 0.025,
    axial_spin_decay_ground: 1.8,
    pneumatic: PneumaticModel::Pressurized {
        nominal_kpa: 90.0,
        min_regulation_kpa: 80.0,
        max_regulation_kpa: 105.0,
        min_sandbox_kpa: 0.0, // 0 kPa representa bola pressureless / despressurizada
        max_sandbox_kpa: 130.0,
        cor_pressure_coeff: 0.0008,
        cor_pressure_is_multiplicative: false,
        cor_clamp_min: 0.42,
        cor_clamp_max: 0.83,
        leak_rate_per_sec: 2.0e-7,
    },
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: TENNIS_STIFFNESS_LUT,
        damping_ratio_ref: 0.11,
        momentum_flux_coeff: 1.0,
    },
    drag: DragModel::SpeedLUT {
        lut: TENNIS_CD_LUT,
        spin_drag_slope: 0.15,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.55,
        cl_max: 0.32,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 15.0,
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 7. Bola de Tênis de Mesa / Ping-Pong Canônica (ITTF 40+ ABS)
pub const CANONICAL_PINGPONG: BallProfile = BallProfile {
    category: BallCategory::PingPong,
    display_name: "Tênis de Mesa / Ping-Pong (ITTF 40+ ABS)",
    mass: 0.00270,
    radius: 0.01998,
    area: PI * 0.01998 * 0.01998,
    inertia_factor: 0.653,
    inertia: 7.03e-7,
    cor_vs_speed: PINGPONG_COR_LUT,
    sleep_velocity_threshold: 0.08,
    typical_contact_time: 0.00067, // 0.67 ms!
    max_visual_compression: 0.0035,
    static_friction_base: 0.32,    // Par ABS <-> Mesa MDF pintada ITTF (sobe p/ 0.85 contra borracha de raquete)
    kinetic_friction_base: 0.22,
    tangential_restitution: 0.12,
    rolling_resistance_base: 0.006,
    axial_spin_decay_ground: 0.9,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::ThinShellBuckling {
        k_pre_buckling: 16_500.0,
        k_post_buckling: 4_200.0,
        buckling_delta_m: 0.00068,
        plastic_dent_delta_m: 0.0035,
        damping_ratio_ref: 0.036,
    },
    drag: DragModel::SpeedLUT {
        lut: PINGPONG_CD_LUT,
        spin_drag_slope: 0.08,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.62,
        cl_max: 0.55,
    },
    spin_decay_air: SpinDecayModel::QuadraticAerodynamicTorque {
        linear_damping_rate: 0.06,
        quad_damping_coeff: 0.00025,
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 8. Bola de Golfe Canônica (USGA/R&A Tour Multicamada)
pub const CANONICAL_GOLF: BallProfile = BallProfile {
    category: BallCategory::Golf,
    display_name: "Golfe (USGA/R&A Tour 336 Dimples)",
    mass: 0.0456,
    radius: 0.02135,
    area: PI * 0.02135 * 0.02135,
    inertia_factor: 0.390,
    inertia: 8.11e-6,
    cor_vs_speed: GOLF_COR_LUT,
    sleep_velocity_threshold: 0.10,
    typical_contact_time: 0.00050, // 0.50 ms!
    max_visual_compression: 0.0045,
    static_friction_base: 0.45,
    kinetic_friction_base: 0.32,
    tangential_restitution: 0.18,
    rolling_resistance_base: 0.080, // Putting green / fairway (reduz p/ 0.012 em concreto/madeira)
    axial_spin_decay_ground: 1.5,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: GOLF_STIFFNESS_LUT,
        damping_ratio_ref: 0.072,
        momentum_flux_coeff: 0.0,
    },
    drag: DragModel::ReynoldsLUT {
        lut: GOLF_CD_RE_LUT,
        spin_drag_slope: 0.20, // Forte arrasto induzido por giro (+0.20 * S_p)
    },
    magnus: MagnusModel::ConcaveQuadratic {
        a1: 1.70,
        a2: 2.40,
        s_cap: 0.30,
        cl_cap: 0.30,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 25.0, // lambda = 0.04 s^-1 (~20% de perda em 5.5 s de voo)
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// 9. Bola de Beisebol Canônica (MLB/NCAA 108 Costuras)
pub const CANONICAL_BASEBALL: BallProfile = BallProfile {
    category: BallCategory::Baseball,
    display_name: "Beisebol (Oficial 108 Costuras)",
    mass: 0.145,
    radius: 0.0368,
    area: PI * 0.0368 * 0.0368,
    inertia_factor: 0.413,
    inertia: 8.10e-5,
    cor_vs_speed: BASEBALL_COR_LUT,
    sleep_velocity_threshold: 0.12,
    typical_contact_time: 0.0013, // 1.3 ms!
    max_visual_compression: 0.0090,
    static_friction_base: 0.52,
    kinetic_friction_base: 0.38,
    tangential_restitution: 0.10,
    rolling_resistance_base: 0.025,
    axial_spin_decay_ground: 1.4,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: BASEBALL_STIFFNESS_LUT,
        damping_ratio_ref: 0.188,
        momentum_flux_coeff: 0.0,
    },
    drag: DragModel::SpeedLUT {
        lut: BASEBALL_CD_LUT,
        spin_drag_slope: 0.06,
    },
    magnus: MagnusModel::RationalCross {
        k1: 0.40,
        k2: 2.32,
        cl_max: 0.38,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 20.0, // lambda = 0.05 s^-1
    },
    low_spin_wake: LowSpinWakeModel::DeterministicSeamWake {
        seam_cd_amp: 0.025,
        seam_side_cl_amp: 0.12,
        spin_fade_omega: 31.4, // ~300 RPM
        lobe_multiplier: 4.0,
    },
};

/// 10. Bola de Softbol Canônica (Fastpitch 12")
pub const CANONICAL_SOFTBALL: BallProfile = BallProfile {
    category: BallCategory::Softball,
    display_name: "Softbol (Fastpitch 12\")",
    mass: 0.195,
    radius: 0.0487,
    area: PI * 0.0487 * 0.0487,
    inertia_factor: 0.443,
    inertia: 2.05e-4,
    cor_vs_speed: SOFTBALL_COR_LUT,
    sleep_velocity_threshold: 0.14,
    typical_contact_time: 0.0014, // 1.4 ms!
    max_visual_compression: 0.020,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.36,
    tangential_restitution: 0.08,
    rolling_resistance_base: 0.020,
    axial_spin_decay_ground: 1.5,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::VelocityDependentLUT {
        stiffness_vs_speed: SOFTBALL_STIFFNESS_LUT,
        damping_ratio_ref: 0.24,
        momentum_flux_coeff: 0.0,
    },
    drag: DragModel::SpeedLUT {
        lut: SOFTBALL_CD_LUT,
        spin_drag_slope: 0.04,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.55,
        cl_max: 0.35,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.5, // lambda = 0.08 s^-1
    },
    low_spin_wake: LowSpinWakeModel::DeterministicSeamWake {
        seam_cd_amp: 0.03,
        seam_side_cl_amp: 0.02,
        spin_fade_omega: 80.0,
        lobe_multiplier: 2.0,
    },
};

/// 11. Super Ball / Bola-Pula Canônica (43 mm Zectron / Polibutadieno Maciça)
pub const CANONICAL_SUPERBALL: BallProfile = BallProfile {
    category: BallCategory::Superball,
    display_name: "Super Ball (Bola-Pula 43 mm Zectron)",
    mass: 0.046,
    radius: 0.0215,
    area: PI * 0.0215 * 0.0215,
    inertia_factor: 0.400,
    inertia: 8.51e-6,
    cor_vs_speed: SUPERBALL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0025, // 2.5 ms!
    max_visual_compression: 0.0075,
    static_friction_base: 0.60,
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.60, // Elasticidade tangencial altíssima (Overspin e reversão de giro!)
    rolling_resistance_base: 0.006,
    axial_spin_decay_ground: 0.8,
    pneumatic: PneumaticModel::NonPressurized,
    deformation: DeformationModel::ElastomerPowerLaw {
        k_ref: 45_000.0,
        delta_ref: 0.0040,
        exponent: 1.32,
        soft_limit_m: 0.0060,
        hard_limit_m: 0.0075,
        damping_ratio_ref: 0.041,
    },
    drag: DragModel::SpeedLUT {
        lut: SUPERBALL_CD_LUT,
        spin_drag_slope: 0.02,
    },
    magnus: MagnusModel::LinearClamped {
        slope: 0.40,
        cl_max: 0.25,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 33.3, // lambda = 0.03 s^-1
    },
    low_spin_wake: LowSpinWakeModel::None,
};

/// Array global com todas as 11 bolas canônicas indexável ou iterável no motor
pub const ALL_CANONICAL_BALLS: [BallProfile; 11] = [
    CANONICAL_FOOTBALL,
    CANONICAL_FUTSAL,
    CANONICAL_BASKETBALL,
    CANONICAL_VOLLEYBALL_INDOOR,
    CANONICAL_VOLLEYBALL_BEACH,
    CANONICAL_TENNIS,
    CANONICAL_PINGPONG,
    CANONICAL_GOLF,
    CANONICAL_BASEBALL,
    CANONICAL_SOFTBALL,
    CANONICAL_SUPERBALL,
];
```
