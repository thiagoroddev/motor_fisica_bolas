use std::f64::consts::PI;

// ============================================================================
// 1. IDENTIFICADOR DE CATEGORIA E MODELOS POLIMÓRFICOS (ZERO-ALLOCATION)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BallCategory {
    FootballField, // Futebol de Campo (FIFA Quality Pro Size 5)
    Futsal,        // Futsal Oficial (FIFA Quality Pro Size 4 / CBFS)
    Basketball,    // Basquete Oficial (FIBA Size 7 / NBA 29.5")
}

/// Modelo Termo-Pneumático
#[derive(Debug, Clone, Copy)]
pub enum PneumaticModel {
    NonPressurized,
    Pressurized {
        p_nominal_bar: f64,
        p_min_bar: f64,
        p_max_bar: f64,
        cor_pressure_slope: f64,
        temp_pressure_coeff: f64,
        temp_cor_slope: f64,
    },
}

/// Modelo de Deformação Normal e Viscoelasticidade Estrutural
#[derive(Debug, Clone, Copy)]
pub enum DeformationModel {
    PneumaticMembrane {
        k_membrane: f64,
        alpha_p: f64,
        exponent: f64,
        damping_c: f64,
    },
    SolidViscoelasticCore {
        k_hertz: f64,
        exponent: f64,
        hysteresis_beta: f64,
    },
    ThinShellBuckling {
        k_linear: f64,
        k_cubic: f64,
        buckling_threshold_m: f64,
        damping_c: f64,
    },
    ElastomerPowerLaw {
        k_ref: f64,
        delta_ref: f64,
        exponent: f64,
        soft_limit_m: f64,
        hard_limit_m: f64,
        damping_ratio_ref: f64,
    },
}

/// Modelo de Arrasto Aerodinâmico (C_D)
#[derive(Debug, Clone, Copy)]
pub enum DragModel {
    SpeedLUT {
        lut: &'static [(f64, f64)],
        spin_drag_slope: f64,
    },
    ReynoldsLUT {
        lut: &'static [(f64, f64)],
        spin_drag_slope: f64,
        seam_anisotropy_delta_cd: f64,
    },
}

/// Modelo de Sustentação Magnus (C_L)
#[derive(Debug, Clone, Copy)]
pub enum MagnusModel {
    LinearClamped {
        slope: f64,
        cl_max: f64,
    },
    ExponentialSaturation {
        cl_max: f64,
        s_char: f64,
    },
    PowerLaw {
        coeff: f64,
        exponent: f64,
        cl_max: f64,
    },
    RationalSaturation {
        gain_a: f64,
        damping_b: f64,
    },
    BiLinear {
        s_split: f64,
        cl_at_split: f64,
        slope_high: f64,
        cl_max: f64,
    },
    ReverseAndMain {
        re_reverse_min: f64,
        re_reverse_max: f64,
        s_reverse_max: f64,
        cl_reverse_peak: f64,
        slope: f64,
        cl_max: f64,
    },
}

/// Modelo de Decaimento de Spin no Ar
#[derive(Debug, Clone, Copy)]
pub enum SpinDecayModel {
    ExponentialTimeConstant { tau_sec: f64 },
    QuadraticDrag { c_omega: f64 },
    VelocityCoupled { c_spin: f64 },
    LinearPlusQuadratic { alpha_lin: f64, beta_quad: f64 },
}

/// Modelo de Instabilidade de Esteira em Baixo Giro (Knuckleball / Float)
#[derive(Debug, Clone, Copy)]
pub enum LowSpinWakeModel {
    None,
    BandpassCoefficient {
        cf_max: f64,
        v_min: f64,
        v_max: f64,
        s_cutoff: f64,
        strouhal: f64,
    },
    OrnsteinUhlenbeckForceRMS {
        f_rms_newtons: f64,
        tau_corr_sec: f64,
        v_min: f64,
        v_max: f64,
        omega_cutoff_rad_s: f64,
    },
    GaussianReynoldsFloat {
        cf_peak: f64,
        re_center: f64,
        re_width: f64,
        s_char: f64,
        strouhal: f64,
    },
    DeterministicSeamWake {
        cl_seam_amp: f64,
        lobe_order: u8,
        omega_cutoff_rad_s: f64,
    },
}

// ============================================================================
// 2. BALL PROFILE: ESTRUTURA MESTRA IMUTÁVEL DA BOLA
// ============================================================================

#[derive(Debug, Clone, Copy)]
pub struct BallProfile {
    pub category: BallCategory,
    pub name: &'static str,

    // Inércia e Geometria
    pub mass: f64,
    pub radius: f64,
    pub area: f64,
    pub inertia_factor: f64,
    pub inertia: f64,

    // Impacto Normal e Repouso
    pub cor_vs_speed: &'static [(f64, f64)],
    pub sleep_velocity_threshold: f64,
    pub typical_contact_time: f64,
    pub max_visual_compression: f64,

    // Impacto Oblíquo e Rolamento (Valores Base de Referência)
    pub static_friction_base: f64,
    pub kinetic_friction_base: f64,
    pub tangential_restitution: f64,
    pub rolling_resistance_base: f64,
    pub axial_spin_decay_ground: f64,

    // Sub-modelos Físicos
    pub pneumatic: PneumaticModel,
    pub deformation: DeformationModel,
    pub drag: DragModel,
    pub magnus: MagnusModel,
    pub spin_decay_air: SpinDecayModel,
    pub low_spin_wake: LowSpinWakeModel,
}

impl BallProfile {
    #[inline]
    pub fn circumference_m(&self) -> f64 {
        2.0 * PI * self.radius
    }

    #[inline]
    pub fn circumference_cm(&self) -> f64 {
        2.0 * PI * self.radius * 100.0
    }
}

// ============================================================================
// 3. BOLA CANÔNICA #1: FUTEBOL DE CAMPO (FIFA QUALITY PRO SIZE 5)
//    Síntese: Adidas Brazuca / Telstar 18 / Al Rihla (Termocolada Texturizada)
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) contra superfície rígida a 0.90 bar e 20°C:
/// - Queda de 2.0m (v = 6.26 m/s) -> COR = 0.832 -> Altura de rebote = 2.0 * 0.832^2 = 1.384m (~138.4 cm, centro da janela FIFA 135-155cm)
/// - Chute de 20 m/s -> COR = 0.760
/// - Chute violento de 30 m/s -> COR = 0.710
pub const FOOTBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.865),
    (3.0, 0.855),
    (6.26, 0.845),
    (12.0, 0.800),
    (20.0, 0.760),
    (30.0, 0.710),
    (40.0, 0.680),
];

/// Curva de Coeficiente de Arrasto (C_D) vs Velocidade do Ar (m/s) (Túnel de vento Goff/Asai):
/// - Subcrítico (< 8 m/s): C_D ~ 0.47
/// - Crise de arrasto precoce induzida pelas costuras/microtextura (10 a 14 m/s): cai para C_D = 0.16
/// - Recuperação supercrítica de chute forte (20 a 35 m/s): C_D estabiliza em 0.20 - 0.22
pub const FOOTBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0, 0.48),
    (8.0, 0.46),
    (10.5, 0.28),
    (12.5, 0.16),
    (16.0, 0.18),
    (22.0, 0.20),
    (30.0, 0.215),
    (40.0, 0.22),
];

pub const CANONICAL_FOOTBALL: BallProfile = BallProfile {
    category: BallCategory::FootballField,
    name: "Futebol de Campo Oficial (FIFA Quality Pro Size 5)",
    mass: 0.430,                         // 430 g
    radius: 0.110,                       // R = 11.0 cm (D = 22.0 cm)
    area: PI * 0.110 * 0.110,            // 0.038013 m^2
    inertia_factor: 0.615,               // Casca esférica composta + câmara de látex/butil
    inertia: 0.615 * 0.430 * 0.110 * 0.110, // 0.003200 kg.m^2
    cor_vs_speed: FOOTBALL_COR_LUT,
    sleep_velocity_threshold: 0.18,
    typical_contact_time: 0.0095,        // ~9.5 ms no chute / piso
    max_visual_compression: 0.038,       // Até 3.8 cm de achatamento em chutes de 30+ m/s
    static_friction_base: 0.62,
    kinetic_friction_base: 0.48,
    tangential_restitution: 0.35,        // Elasticidade tangencial da cobertura de PU
    rolling_resistance_base: 0.008,      // Em piso liso (multiplicado por 6.25x na grama natural -> C_rr = 0.050)
    axial_spin_decay_ground: 1.8,        // rad/s^2
    pneumatic: PneumaticModel::Pressurized {
        p_nominal_bar: 0.90,
        p_min_bar: 0.60,
        p_max_bar: 1.10,
        cor_pressure_slope: 0.065,       // +0.065 de COR por bar adicional
        temp_pressure_coeff: 0.0034,     // Lei de Gay-Lussac (~1/293 K^-1)
        temp_cor_slope: 0.0018,          // +0.0018 de COR por °C
    },
    deformation: DeformationModel::PneumaticMembrane {
        k_membrane: 195_000.0,
        alpha_p: 0.85,
        exponent: 1.38,
        damping_c: 32.0,
    },
    drag: DragModel::SpeedLUT {
        lut: FOOTBALL_CD_LUT,
        spin_drag_slope: 0.25,           // +0.25 * S_p (aumento de arrasto por rotação em cobranças de falta)
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.36,                    // Saturação de sustentação Magnus (curva Roberto Carlos / Beckham)
        s_char: 0.18,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.5,                   // Perde ~8% do spin por segundo de voo
    },
    low_spin_wake: LowSpinWakeModel::BandpassCoefficient {
        cf_max: 0.18,                    // Força lateral de Knuckleball ("folha seca" sem giro)
        v_min: 13.0,
        v_max: 29.0,
        s_cutoff: 0.06,                  // Suprimido se S_p > 0.06
        strouhal: 0.20,
    },
};

// ============================================================================
// 4. BOLA CANÔNICA #2: FUTSAL OFICIAL (FIFA QUALITY PRO SIZE 4 / CBFS ADULTO)
//    Síntese: Penalty Max 1000 / Joma Top 5 / Adidas Conext15 Futsal
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) para Futsal contra concreto a 0.70 bar e 20°C:
/// - Queda de 2.0m (v = 6.26 m/s) -> COR = 0.555 -> Altura de rebote = 2.0 * 0.555^2 - arrasto ≈ 0.60m (~60 cm, centro exato da janela FIFA 55-65cm)
/// - Toques leves / rolamento: COR ≈ 0.60
/// - Chute moderado de 10 m/s: COR ≈ 0.52
/// - Chute forte de 20 m/s: COR ≈ 0.48
/// - Chute violento de 30 m/s: COR ≈ 0.45
pub const FUTSAL_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.580),
    (2.0, 0.560),
    (4.0, 0.540),
    (6.26, 0.520), // Queda regulamentar FIFA 2.00m (rebote 55..65 cm, centro ~60 cm)
    (10.0, 0.490),
    (20.0, 0.460),
    (30.0, 0.430),
    (40.0, 0.400),
];

/// Curva de Coeficiente de Arrasto (C_D) vs Velocidade do Ar (m/s) para Futsal (ambiente interno / quadra fechada):
pub const FUTSAL_CD_LUT: &[(f64, f64)] = &[
    (0.0, 0.42),
    (5.0, 0.40),
    (10.0, 0.34),
    (15.0, 0.30),
    (25.0, 0.26),
    (35.0, 0.25),
];

pub const CANONICAL_FUTSAL: BallProfile = BallProfile {
    category: BallCategory::Futsal,
    name: "Futsal Oficial (FIFA Quality Pro Size 4)",
    mass: 0.420,                         // 420 g (centro da norma FIFA 410..430 g)
    radius: 0.1003,                      // R = 10.03 cm (Circunferência nominal 63.0 cm)
    area: PI * 0.1003 * 0.1003,          // 0.031604 m^2
    inertia_factor: 0.627,               // Câmara pesada de butil + forro com enchimento absorvente
    inertia: 0.627 * 0.420 * 0.1003 * 0.1003, // 0.002648 kg.m^2
    cor_vs_speed: FUTSAL_COR_LUT,
    sleep_velocity_threshold: 0.15,
    typical_contact_time: 0.0106,        // ~10.6 ms medido por Peacock et al. 2017
    max_visual_compression: 0.052,       // Até 5.2 cm de achatamento em impacto violento (Peacock et al.)
    static_friction_base: 0.60,          // Atrito em piso de PU esportivo / madeira
    kinetic_friction_base: 0.45,
    tangential_restitution: 0.28,        // Cobertura acolchoada com amortecimento tangencial
    rolling_resistance_base: 0.032,      // Em piso de quadra esportiva (PU / verniz)
    axial_spin_decay_ground: 2.2,        // rad/s^2 no piso liso
    pneumatic: PneumaticModel::Pressurized {
        p_nominal_bar: 0.70,             // 70 kPa (centro da faixa FIFA 0.60..0.90 bar)
        p_min_bar: 0.50,
        p_max_bar: 0.95,
        cor_pressure_slope: 0.080,       // Maior sensibilidade de COR à pressão interna
        temp_pressure_coeff: 0.0034,
        temp_cor_slope: 0.0016,
    },
    deformation: DeformationModel::PneumaticMembrane {
        k_membrane: 245_000.0,           // Rigidez com amortecimento de espuma e tempo de contato ~11 ms
        alpha_p: 0.65,
        exponent: 1.34,
        damping_c: 36.0,
    },
    drag: DragModel::SpeedLUT {
        lut: FUTSAL_CD_LUT,
        spin_drag_slope: 0.20,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.25,                    // Menor que campo devido a menores velocidades e textura compacta
        s_char: 0.22,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 10.0,                   // Perde ~10% do spin por segundo
    },
    low_spin_wake: LowSpinWakeModel::None, // Bola com enchimento e peso não sofre knuckleball errático
};

// ============================================================================
// 5. BOLA CANÔNICA #3: BASQUETE OFICIAL (FIBA SIZE 7 / NBA 29.5" / NCAA)
//    Síntese: Wilson NBA Official / Molten BG5000 / Spalding TF-1000 Legacy
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) para Basquete contra piso rígido a 0.55 bar (8.0 psi) e 20°C:
/// - Queda oficial FIBA de 1.80m (v = 5.94 m/s) -> COR ≈ 0.767 -> Altura de rebote = 1.80 * 0.767^2 ≈ 1.06m (janela FIBA 1.035..1.085m)
/// - Queda padronizada de 2.00m (v = 6.26 m/s) -> COR ≈ 0.760 -> Altura de rebote = 2.00 * 0.760^2 ≈ 1.16m
/// - Drible suave (v ~ 2.0 m/s) -> COR ≈ 0.88
/// - Passe de peito / chão (v ~ 4.0 m/s) -> COR ≈ 0.80
/// - Pancada forte na tabela (v ~ 10.0 m/s) -> COR ≈ 0.72
/// - Arremesso violento (v ~ 20.0 m/s) -> COR ≈ 0.65
pub const BASKETBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.880),
    (2.0, 0.880),
    (3.0, 0.820),
    (4.0, 0.800),
    (5.94, 0.767), // Queda regulamentar FIBA 1.80m (rebote 1.035..1.085m)
    (6.26, 0.760), // Queda padronizada 2.00m
    (10.0, 0.720),
    (20.0, 0.650),
    (30.0, 0.580),
];

/// Curva de Coeficiente de Arrasto (C_D) vs Velocidade do Ar (m/s) para Basquete (Túnel de vento Zhang et al. 2026):
/// - Subcrítico (< 4.0 m/s): C_D ≈ 0.52
/// - Transição crítica antecipada por micro-rugosidade (pebbles) e canais profundos (4.0 a 7.0 m/s): cai para C_D ≈ 0.36
/// - Pós-crítico de arremesso e passe (7.0 a 20.0 m/s): C_D = 0.36..0.32
pub const BASKETBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0, 0.52),
    (4.0, 0.52),
    (5.5, 0.42),
    (7.0, 0.36),
    (12.0, 0.34),
    (20.0, 0.32),
    (30.0, 0.30),
];

pub const CANONICAL_BASKETBALL: BallProfile = BallProfile {
    category: BallCategory::Basketball,
    name: "Basquete Oficial (FIBA Size 7 / NBA 29.5\")",
    mass: 0.600,                         // 600 g (centro da norma FIBA 580..620 g / NBA 22 oz)
    radius: 0.120,                       // R = 12.0 cm (Circunferência nominal 75.4 cm)
    area: PI * 0.120 * 0.120,            // 0.045239 m^2
    inertia_factor: 0.6297,              // Reflete carcaça espumada, enrolamento e bladder (Patente Wilson US20160107046A1)
    inertia: 0.6297 * 0.600 * 0.120 * 0.120, // 0.005441 kg.m^2
    cor_vs_speed: BASKETBALL_COR_LUT,
    sleep_velocity_threshold: 0.14,
    typical_contact_time: 0.0115,        // ~11.5 ms medido por Okubo & Hubbard
    max_visual_compression: 0.025,       // Até 2.5 cm de deformação em impacto violento
    static_friction_base: 0.85,          // Atrito em parquet seco / madeira envernizada
    kinetic_friction_base: 0.65,
    tangential_restitution: 0.32,        // Cobertura de couro granulado com boa resposta tangencial
    rolling_resistance_base: 0.025,      // Parquet de madeira polido
    axial_spin_decay_ground: 1.5,        // rad/s^2 no piso esportivo
    pneumatic: PneumaticModel::Pressurized {
        p_nominal_bar: 0.55,             // 55 kPa / ~8.0 psi (faixa regulamentar NBA 7.5..8.5 psi / FIBA 0.5..0.6 bar)
        p_min_bar: 0.35,
        p_max_bar: 0.70,
        cor_pressure_slope: 0.060,       // Sensibilidade de COR à pressão interna
        temp_pressure_coeff: 0.0034,
        temp_cor_slope: 0.0015,
    },
    deformation: DeformationModel::PneumaticMembrane {
        k_membrane: 185_000.0,           // Rigidez não-linear calibrada para tc ~ 11.5 ms e delta ~ 1.6 cm
        alpha_p: 0.75,
        exponent: 1.30,
        damping_c: 20.0,
    },
    drag: DragModel::SpeedLUT {
        lut: BASKETBALL_CD_LUT,
        spin_drag_slope: 0.15,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.25,                    // Sustentação dorsal de arremesso saturada em 0.25
        s_char: 0.20,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 33.3,                   // Perde ~3% de rotação por segundo de voo
    },
    low_spin_wake: LowSpinWakeModel::None, // Bola pesada de basquete não sofre desvio knuckleball errático
};

/// Catálogo Canônico com todas as bolas integradas no motor
pub const ALL_BALL_PROFILES: &[&BallProfile] = &[
    &CANONICAL_FOOTBALL,
    &CANONICAL_FUTSAL,
    &CANONICAL_BASKETBALL,
];

