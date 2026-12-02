use std::f64::consts::PI;

// ============================================================================
// 1. IDENTIFICADOR DE CATEGORIA E MODELOS POLIMÓRFICOS (ZERO-ALLOCATION)
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BallCategory {
    FootballField, // Futebol de Campo (FIFA Quality Pro Size 5)
    Futsal,        // Futsal Oficial (FIFA Quality Pro Size 4 / CBFS)
    Basketball,    // Basquete Oficial (FIBA Size 7 / NBA 29.5")
    TableTennis,   // Tênis de Mesa / Ping-Pong Oficial (ITTF 40+)
    Golf,          // Bola de Golfe Oficial (USGA / The R&A)
    Tennis,        // Bola de Tênis de Campo Oficial (ITF Type 2 Pressurizada)
    Volleyball,    // Bola de Vôlei Indoor Oficial (FIVB Size 5)
    Baseball,      // Beisebol Oficial (MLB / NCAA / WBSC)
    SuperBall,     // Super Ball Oficial (Elastômero Maciço Zectron / Polibutadieno)
    LotteryDraw,   // Bola de Sorteio (Borracha Natural Maciça, 50 mm / 66 g, globo da Caixa)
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

// ============================================================================
// 6. BOLA CANÔNICA #4: TÊNIS DE MESA / PING-PONG OFICIAL (ITTF 40+)
//    Síntese: Nittaku 3-Star Premium 40+ / DHS D40+ / Double Fish Volant
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) para Tênis de Mesa contra madeira/aço rígido a 20°C:
/// - Ensaio oficial ITTF T3 de 305mm (v = 2.45 m/s) -> COR ≈ 0.900 -> Altura de rebote = 0.305 * 0.900^2 ≈ 0.247m (janela ITTF 240..265 mm)
/// - Queda padronizada de 2.00m (v = 6.26 m/s) -> COR ≈ 0.855 -> Altura de rebote ≈ 1.46m
/// - Troca de bola suave (v ~ 5.0 m/s) -> COR ≈ 0.880
/// - Ataque de topspin (v ~ 15.0 m/s) -> COR ≈ 0.720
/// - Smash violento (v ~ 20.0 m/s) -> COR ≈ 0.620
/// - Limiar de fratura / dano (v > 25.0 m/s) -> COR ≈ 0.550..0.450
pub const TABLE_TENNIS_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.920),
    (2.45, 0.900), // Ensaio ITTF T3 (queda 305 mm em bloco de aço -> rebote ~245-260 mm)
    (5.0, 0.880),
    (6.26, 0.855), // Queda padronizada 2.00m
    (10.0, 0.800),
    (15.0, 0.720),
    (20.0, 0.620),
    (25.0, 0.550),
    (35.0, 0.450),
];

/// Curva de Coeficiente de Arrasto (C_D) vs Velocidade do Ar (m/s) para Tênis de Mesa (Túnel de vento J-STAGE / Eur. J. Phys. 2016):
/// - Em baixa velocidade (5.0 m/s): C_D ≈ 0.45 (Re ~ 13.000)
/// - Em velocidade de ataque (15.0 m/s): C_D ≈ 0.41 (Re ~ 40.000)
/// - Em smash extremo (35.0 m/s): C_D ≈ 0.35 (Re ~ 90.000)
pub const TABLE_TENNIS_CD_LUT: &[(f64, f64)] = &[
    (0.0, 0.46),
    (5.0, 0.45),
    (10.0, 0.43),
    (15.0, 0.41),
    (25.0, 0.38),
    (35.0, 0.35),
];

pub const CANONICAL_TABLE_TENNIS: BallProfile = BallProfile {
    category: BallCategory::TableTennis,
    name: "Tênis de Mesa Oficial (ITTF 40+)",
    mass: 0.00270,                      // 2.70 g (centro da norma ITTF 2.67..2.77 g)
    radius: 0.0200,                      // R = 2.0 cm (Diâmetro 40.0 mm, Circunf. 12.57 cm)
    area: PI * 0.0200 * 0.0200,          // 0.0012566 m^2
    inertia_factor: 0.657,               // Casca esférica oca fina de celuloide/ABS t = 0.40 mm
    inertia: 0.657 * 0.00270 * 0.0200 * 0.0200, // 7.0956e-7 kg.m^2
    cor_vs_speed: TABLE_TENNIS_COR_LUT,
    sleep_velocity_threshold: 0.05,      // Limiar reduzido adaptado à massa ultraleve
    typical_contact_time: 0.00067,       // ~0.67 ms medido por Ruan et al. 2006
    max_visual_compression: 0.0020,      // Até 2.0 mm de deformação antes de flambagem permanente
    static_friction_base: 0.30,          // Atrito com a mesa oficial de acabamento fosco
    kinetic_friction_base: 0.25,
    tangential_restitution: 0.00,        // Mesa rígida não devolve deformação tangencial
    rolling_resistance_base: 0.005,      // Rolamento extremamente livre na mesa lisa
    axial_spin_decay_ground: 5.0,        // rad/s^2 no piso emborrachado / mesa
    pneumatic: PneumaticModel::NonPressurized, // Casca oca não pressurizada
    deformation: DeformationModel::ThinShellBuckling {
        k_linear: 60_000.0,              // Rigidez secante de 60 kN/m identificada experimentalmente
        k_cubic: 1.2e10,
        buckling_threshold_m: 0.0018,
        damping_c: 0.95,
    },
    drag: DragModel::SpeedLUT {
        lut: TABLE_TENNIS_CD_LUT,
        spin_drag_slope: 0.08,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.33,                    // Sustentação Magnus máxima medida em Nittaku 3-Star
        s_char: 0.35,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.0,                   // Perde ~4% do spin em 0.5s de voo
    },
    low_spin_wake: LowSpinWakeModel::None,
};

// ============================================================================
// 7. BOLA CANÔNICA #5: GOLFE OFICIAL (USGA / THE R&A MULTICAMADA COMPETITIVA)
//    Síntese: Titleist Pro V1/V1x / Bridgestone USGA Calibration Ball / TP5
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) contra barreira rígida de aço a 22°C (Allen et al. 2012):
/// - Drop test de 2.00m (v = 6.26 m/s) -> COR ≈ 0.838 -> Altura de rebote no vácuo = 2.0 * 0.838^2 ≈ 1.40m (~1.38m com arrasto do ar)
/// - Ponto de calibração USGA (43.83 m/s = 143.8 ft/s) -> COR nominal = 0.762 (faixa USGA Calibration Ball: 0.758..0.792)
/// - Tacada de driver profissional (60.0 m/s = 216 km/h) -> COR ≈ 0.720
pub const GOLF_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.840),
    (5.0, 0.840),
    (6.26, 0.838), // Queda de 2.00m
    (15.0, 0.825),
    (25.0, 0.800),
    (35.0, 0.780),
    (43.8, 0.762), // Ensaio oficial de velocidade inicial USGA/R&A
    (60.0, 0.720), // Driver profissional
];

/// Curva de Coeficiente de Arrasto (C_D) vs Número de Reynolds (Re) com crise de arrasto das covinhas (Lyu et al. 2018):
/// - Re < 50.000 (v < 17 m/s): Subcrítico, C_D ≈ 0.48..0.50
/// - Re ~ 70.000 a 85.000: Transição brusca da camada limite para turbulenta induzida pelas 332-432 covinhas
/// - Re ~ 100.000 (v ~ 35 m/s): Vale da crise de arrasto, C_D cai para 0.22
/// - Re ~ 150.000 a 200.000 (v ~ 50 a 70 m/s): Regime supercrítico, C_D estabiliza em 0.24..0.26
pub const GOLF_CD_LUT: &[(f64, f64)] = &[
    (40_000.0, 0.50),
    (50_000.0, 0.48), // Início da drag crisis
    (70_000.0, 0.38),
    (85_000.0, 0.28),
    (100_000.0, 0.22), // Fundo do vale (~35 m/s)
    (150_000.0, 0.24), // Regime supercrítico (~52 m/s)
    (200_000.0, 0.26), // Alta velocidade de driver (~70 m/s)
];

pub const CANONICAL_GOLF: BallProfile = BallProfile {
    category: BallCategory::Golf,
    name: "Bola de Golfe Oficial (USGA / R&A)",
    mass: 0.04560,                      // 45.60 g (norma USGA: <= 45.93 g / 1.620 oz)
    radius: 0.02135,                     // R = 2.135 cm (Diâmetro 42.70 mm, norma USGA: >= 42.67 mm)
    area: PI * 0.02135 * 0.02135,        // 0.0014320 m^2
    inertia_factor: 0.409,               // Esfera sólida multicamada com capas ionoméricas densas
    inertia: 0.409 * 0.04560 * 0.02135 * 0.02135, // 8.495e-6 kg.m^2
    cor_vs_speed: GOLF_COR_LUT,
    sleep_velocity_threshold: 0.04,      // Limiar de repouso no green/piso
    typical_contact_time: 0.00050,       // ~0.50 ms (450..550 us em ensaios com robô e placa)
    max_visual_compression: 0.0090,      // Até 9.0 mm de compressão em impactos de driver de alta velocidade
    static_friction_base: 0.32,          // Atrito uretano / ionômero Surlyn com faces metálicas
    kinetic_friction_base: 0.25,
    tangential_restitution: 0.15,        // Recuperação elástica tangencial do manto ionomérico
    rolling_resistance_base: 0.005,      // Em piso polido liso (no green sobe para 0.120)
    axial_spin_decay_ground: 2.5,        // rad/s^2
    pneumatic: PneumaticModel::NonPressurized, // Construção sólida multicamada sem câmara de ar
    deformation: DeformationModel::SolidViscoelasticCore {
        k_hertz: 1_850_000.0,            // Rigidez de contato secante de 1.85 MN/m (Allen et al. 2012)
        exponent: 1.0,
        hysteresis_beta: 0.08,
    },
    drag: DragModel::ReynoldsLUT {
        lut: GOLF_CD_LUT,
        spin_drag_slope: 0.20,           // Acréscimo de arrasto induzido pelo spin parameter S (+0.20 * S)
        seam_anisotropy_delta_cd: 0.0,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.30,                    // Sustentação máxima de 0.30 (Lyu et al. 2018)
        s_char: 0.18,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 22.2,                   // Decaimento exponencial de spin com lambda = 0.045 s^-1
    },
    low_spin_wake: LowSpinWakeModel::None,
};

// ============================================================================
// 8. BOLA CANÔNICA #4: TÊNIS DE CAMPO OFICIAL (ITF TYPE 2 PRESSURIZADA)
//    Síntese: Wilson US Open / Dunlop Fort / Slazenger Wimbledon
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) contra barreira rígida (ITF e Patente Wilson US10918913B2):
/// - Drop test de 2.00m (v = 6.26 m/s) -> COR ≈ 0.750 -> h_rebote ~ 1.10m com arrasto do feltro
/// - Ensaio oficial ITF de 100 in (2.54m, v = 7.06 m/s) -> COR nominal = 0.745 (faixa ITF: 1.35..1.47m)
/// - 60 ft/s (18.3 m/s) -> COR = 0.651
/// - 90 ft/s (27.4 m/s) -> COR = 0.556
/// - 120 ft/s (36.6 m/s, saque profissional) -> COR = 0.480
pub const TENNIS_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.780),
    (5.0, 0.710),
    (6.26, 0.690),  // Queda de 2.00m (com squash boost e arrasto do feltro resulta em h_rebote ~ 1.08m)
    (7.06, 0.680),  // Ensaio oficial ITF de 2.54m
    (18.3, 0.651),  // 60 ft/s (Patente Wilson)
    (27.4, 0.556),  // 90 ft/s
    (36.6, 0.480),  // 120 ft/s
    (50.0, 0.430),  // Saque profissional de alta velocidade
];

/// Curva de Coeficiente de Arrasto (C_D) vs Reynolds para feltro Melton (Goodwill et al. 2004; Djamovski et al. 2012):
/// - O feltro fibroso impede a crise de arrasto clássica com vale profundo, mantendo C_D elevado
/// - Re ~ 30.000 (v ~ 7 m/s): C_D ≈ 0.65
/// - Re ~ 60.000 (v ~ 14 m/s): C_D ≈ 0.62
/// - Re ~ 100.000 (v ~ 23 m/s, jogo de fundo): C_D ≈ 0.60
/// - Re ~ 150.000 (v ~ 34 m/s, golpes rápidos): C_D ≈ 0.58
/// - Re ~ 220.000 (v ~ 50 m/s, saque): C_D ≈ 0.57
pub const TENNIS_CD_LUT: &[(f64, f64)] = &[
    (30_000.0, 0.65),
    (60_000.0, 0.62),
    (100_000.0, 0.60),
    (150_000.0, 0.58),
    (220_000.0, 0.57),
];

pub const CANONICAL_TENNIS: BallProfile = BallProfile {
    category: BallCategory::Tennis,
    name: "Bola de Tênis de Campo Oficial (ITF Type 2)",
    mass: 0.05770,                      // 57.70 g (norma ITF: 56.0..59.4 g)
    radius: 0.03350,                     // R = 3.35 cm (Diâmetro 67.0 mm, norma ITF: 65.4..68.6 mm)
    area: PI * 0.03350 * 0.03350,        // 0.00352565 m^2
    inertia_factor: 0.535,               // Brody (2005) & Cross (1999): casca de borracha vulcanizada + feltro
    inertia: 0.535 * 0.05770 * 0.03350 * 0.03350, // 3.465e-5 kg.m^2
    cor_vs_speed: TENNIS_COR_LUT,
    sleep_velocity_threshold: 0.05,
    typical_contact_time: 0.00550,       // ~5.5 ms em impacto contra quadra / raquete (Goodwill & Haake 2004)
    max_visual_compression: 0.0250,      // Até 2.5 cm de achatamento em impactos fortes
    static_friction_base: 0.65,          // Atrito feltro / hard court acrílico (COF ITF: 0.56..0.70)
    kinetic_friction_base: 0.55,
    tangential_restitution: 0.20,
    rolling_resistance_base: 0.028,      // Em hard court (no saibro sobe para 0.055)
    axial_spin_decay_ground: 2.2,        // rad/s^2
    pneumatic: PneumaticModel::Pressurized {
        p_nominal_bar: 0.83,             // 83 kPa (~12.0 psi, lata nova a 14.7 psi)
        p_min_bar: 0.50,
        p_max_bar: 1.10,
        cor_pressure_slope: 0.080,       // Ganho de restituição com a pressão
        temp_pressure_coeff: 0.0034,     // Lei dos gases ideais
        temp_cor_slope: 0.0020,          // Sensibilidade térmica de rebote
    },
    deformation: DeformationModel::PneumaticMembrane {
        k_membrane: 62_000.0,            // Rigidez da membrana de borracha
        alpha_p: 0.80,                   // Acoplamento pressão-rigidez
        exponent: 1.30,
        damping_c: 12.0,
    },
    drag: DragModel::ReynoldsLUT {
        lut: TENNIS_CD_LUT,
        spin_drag_slope: 0.22,           // Arrasto induzido pelo spin do feltro
        seam_anisotropy_delta_cd: 0.0,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.28,                    // Saturação de sustentação Magnus (Goodwill et al. 2004)
        s_char: 0.25,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 6.35,                   // Decaimento de rotação ks = 0.0063 m^-1 (James & Haake)
    },
    low_spin_wake: LowSpinWakeModel::None,
};

// ============================================================================
// 9. BOLA CANÔNICA #7: BOLA DE VÔLEI INDOOR OFICIAL (FIVB SIZE 5)
//    Síntese: Mikasa V200W (18 painéis Double Dimple) / Molten V5M5000 (FLISTATEC)
// ============================================================================

/// Curva de COR vs Velocidade Normal de Impacto (m/s) contra piso esportivo a 0.31 bar e 20°C:
/// - Queda de 1.0m (v = 4.43 m/s) -> COR = 0.790 -> Altura de rebote = 1.0 * 0.79^2 = 0.624m (~62.4 cm, centro da norma FIVB 60-66cm)
/// - Queda de 2.0m (v = 6.26 m/s) -> COR = 0.765 -> Altura de rebote ~ 1.15m
/// - Ataque / Spike a 20 m/s -> COR = 0.670
/// - Saque viagem potente a 30 m/s -> COR = 0.620
pub const VOLLEYBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0, 0.860),
    (1.0, 0.840),
    (4.43, 0.790), // Ensaio oficial de homologação FIVB (1.0m -> 0.60..0.66m)
    (6.26, 0.765), // Queda padrão 2.0m -> rebote ~ 1.15m
    (10.0, 0.730),
    (20.0, 0.670),
    (30.0, 0.620),
    (40.0, 0.580),
];

/// Curva de Coeficiente de Arrasto (C_D) vs Velocidade (m/s) (Túnel de vento Hong et al. 2020 / Asai et al. 2012):
/// - Subcrítico (< 12 m/s): C_D ~ 0.50
/// - Crise de arrasto em 17 a 22 m/s (induzida por dimples e relevo de painéis): cai para C_D = 0.15
/// - Recuperação supercrítica pós-crise (25 a 40 m/s): C_D estabiliza em 0.165 - 0.20
pub const VOLLEYBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0, 0.500),
    (10.0, 0.500),
    (15.0, 0.440),
    (18.0, 0.320),
    (20.0, 0.200),
    (21.5, 0.150),
    (25.0, 0.165),
    (30.0, 0.185),
    (40.0, 0.200),
];

pub const CANONICAL_VOLLEYBALL: BallProfile = BallProfile {
    category: BallCategory::Volleyball,
    name: "Bola de Vôlei Indoor Oficial (FIVB Size 5)",
    mass: 0.270,                        // 270 g (norma FIVB: 260..280 g)
    radius: 0.1050,                     // R = 10.50 cm (Circunferência 66.0 cm, norma FIVB: 65..67 cm)
    area: PI * 0.1050 * 0.1050,         // 0.034636 m^2
    inertia_factor: 0.640,              // Casca esférica fina com forro de nylon e bexiga de butil
    inertia: 0.640 * 0.270 * 0.1050 * 0.1050, // 1.905e-3 kg.m^2
    cor_vs_speed: VOLLEYBALL_COR_LUT,
    sleep_velocity_threshold: 0.04,
    typical_contact_time: 0.0100,       // ~10.0 ms no piso (Ho et al. 2015 / Schneider et al. 2019)
    max_visual_compression: 0.0350,     // Até 3.5 cm de achatamento em impactos fortes
    static_friction_base: 0.45,         // Atrito cobertura PU / piso esportivo (taraflex/madeira)
    kinetic_friction_base: 0.30,
    tangential_restitution: 0.15,
    rolling_resistance_base: 0.020,     // Piso esportivo de ginásio
    axial_spin_decay_ground: 1.6,       // rad/s^2
    pneumatic: PneumaticModel::Pressurized {
        p_nominal_bar: 0.31,            // 31.0 kPa (~4.50 psi, norma FIVB: 29.4..31.9 kPa / 0.300..0.325 kgf/cm^2)
        p_min_bar: 0.29,
        p_max_bar: 0.33,
        cor_pressure_slope: 0.077,      // Ganho de restituição com a pressão (Bjelica & Gardašević 2018)
        temp_pressure_coeff: 0.0034,    // Lei dos gases ideais
        temp_cor_slope: 0.0018,         // Sensibilidade térmica de rebote
    },
    deformation: DeformationModel::PneumaticMembrane {
        k_membrane: 68_000.0,           // Rigidez da membrana laminada
        alpha_p: 0.70,                  // Acoplamento pressão-rigidez
        exponent: 1.30,
        damping_c: 13.5,
    },
    drag: DragModel::SpeedLUT {
        lut: VOLLEYBALL_CD_LUT,
        spin_drag_slope: 0.18,          // Aumento de arrasto com spin
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.13,                   // Sustentação Magnus calibrada conforme Kao et al. (1994)
        s_char: 0.25,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 12.0,                  // Decaimento de rotação no ar (10..15 s)
    },
    low_spin_wake: LowSpinWakeModel::OrnsteinUhlenbeckForceRMS {
        f_rms_newtons: 0.65,            // Força transversal de flutuação medida em túnel de vento (Hong et al. 2020)
        tau_corr_sec: 0.15,             // Tempo de correlação estocástica do desprendimento de vórtices
        v_min: 10.0,                    // Velocidade mínima para instabilidade (m/s)
        v_max: 25.0,                    // Velocidade máxima para float (m/s)
        omega_cutoff_rad_s: 8.0,        // Supressão quando o spin ultrapassa ~1.27 rps
    },
};

// ============================================================================
// 9. CONSTANTES CANÔNICAS DA BOLA DE BEISEBOL (MLB / NCAA / WBSC)
// ============================================================================

/// Curva de Restituição Normal Base COR(v_n) para Beisebol (Hendee et al. 1998, Takashima et al. 2015)
pub const BASEBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.600), // Limite quase-estático
    (5.0,  0.600), // Toques curtos / bunts suaves
    (6.26, 0.595), // Drop test de 2.00m (v = sqrt(2*g*2)) -> h_rebote ~ 0.71m
    (10.0, 0.585), // Queda intermediária / arremesso suave
    (20.0, 0.570), // Impacto rápido em solo rígido
    (27.0, 0.560), // Hendee et al. @ 60 mph (26.8 m/s): 0.546 a 0.577
    (40.0, 0.500), // Hendee et al. @ 90 mph (40.2 m/s): ~0.50 (F_max ~ 27 kN)
    (60.0, 0.450), // Rebatida violenta de linha
    (75.0, 0.415), // Takashima et al. NPB target @ 75 m/s: 0.4134
];

/// Curva de Arrasto Aerodinâmico CD(v) para Beisebol com Costuras Planas MLB (Nathan 2008, Kensrud 2015)
pub const BASEBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.50), // Subcrítico
    (15.0, 0.50), // Camada limite laminar
    (20.0, 0.47), // Início de desprendimento turbulento nas costuras
    (25.0, 0.41), // Transição aerodinâmica (Nathan 2008)
    (30.0, 0.36), // Velocidade de arremesso médio (~67 mph)
    (40.0, 0.34), // Fastball profissional MLB (~90 mph)
    (50.0, 0.33), // Alta velocidade de saída de rebatida (>110 mph)
];

/// Perfil Físico Canônico do Beisebol Oficial (MLB / NCAA / WBSC)
pub const CANONICAL_BASEBALL: BallProfile = BallProfile {
    category: BallCategory::Baseball,
    name: "Beisebol Oficial (MLB / NCAA / WBSC)",
    mass: 0.145,                        // 145.0 g (Centro exato da norma MLB/WBSC: 141.75..148.83 g)
    radius: 0.0364,                     // R = 36.4 mm (D = 72.8 mm, Circunferência 22.87 cm / 9.0 in)
    area: PI * 0.0364 * 0.0364,         // 0.0041624 m^2
    inertia_factor: 0.400,              // Esfera sólida densa (2/5 m R^2, núcleo cortiça/borracha + 4 enrolamentos de lã)
    inertia: 0.400 * 0.145 * 0.0364 * 0.0364, // 7.684e-5 kg.m^2
    cor_vs_speed: BASEBALL_COR_LUT,
    sleep_velocity_threshold: 0.05,
    typical_contact_time: 0.0011,       // 1.1 ms (Takashima 2015 / Cross 2011)
    max_visual_compression: 0.0140,     // Até 1.4 cm em impacto de 90 mph (Cross 2011)
    static_friction_base: 0.50,         // Couro bovino com rubbing mud
    kinetic_friction_base: 0.35,
    tangential_restitution: 0.20,
    rolling_resistance_base: 0.026,     // Rolamento em piso rígido
    axial_spin_decay_ground: 3.0,       // rad/s^2
    pneumatic: PneumaticModel::NonPressurized, // Núcleo sólido enrolado em fios (cushioned cork + yarn)
    deformation: DeformationModel::SolidViscoelasticCore {
        k_hertz: 1_200_000.0,           // Rigidez dinâmica secante (Hendee 1998 / Cross 2011)
        exponent: 1.0,                  // Resposta dinâmica elástica quase-linear
        hysteresis_beta: 0.25,
    },
    drag: DragModel::SpeedLUT {
        lut: BASEBALL_CD_LUT,
        spin_drag_slope: 0.12,          // Aumento de arrasto com spin
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.35,                   // Saturação de Nathan (2008) e Cross (2011)
        s_char: 0.22,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 25.0,                  // Decaimento lento de rotação (Nathan 2008)
    },
    low_spin_wake: LowSpinWakeModel::None,
};

// ============================================================================
// 10. CONSTANTES CANÔNICAS DA SUPER BALL (ZECTRON® / POLIBUTADIENO)
//     Síntese Canônica: 47.0 mm / 49.5 g (Cross 2002/2014, Tamiya 2010)
// ============================================================================

/// Curva de Restituição Normal Base COR(v_n) para Super Ball (Cross 2002, 2007, 2014; Tamiya 2010):
/// - Quase-estático / baixa velocidade: COR = 0.920 (retém >84% da energia)
/// - Queda de 2.00m (v = 6.26 m/s) -> COR ~ 0.870 -> Altura de rebote ~ 1.51m
/// - Impacto a 10 m/s -> COR ~ 0.830
/// - Velocidade extrema (30 m/s) -> COR ~ 0.720
pub const SUPERBALL_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.920), // Quase-estático (Cross 2007: 0.90..0.92)
    (1.0,  0.920), // Impacto suave
    (2.0,  0.910), // Queda de 20 cm (Cross 2007)
    (3.0,  0.895), // Queda de 46 cm
    (5.0,  0.870), // Velocidade média de jogo (Cross 2002/2014)
    (6.26, 0.845), // Drop test de 2.00m -> h_rebote ~ 1.51m
    (8.0,  0.830), // Impacto rápido
    (10.0, 0.805), // Queda alta de 10m (~14 m/s -> e ~ 0.80)
    (13.0, 0.780), // Lançamento veloz
    (20.0, 0.740), // Impacto violento contra parede rígida
    (30.0, 0.700), // Velocidade extrema
];

/// Curva de Arrasto Aerodinâmico CD(v) para Super Ball (Esfera Lisa Subcrítica)
pub const SUPERBALL_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.470), // Subcrítico laminar padrão
    (10.0, 0.470),
    (20.0, 0.460),
    (30.0, 0.450),
    (50.0, 0.440),
];

/// Perfil Físico Canônico da Super Ball Oficial (Zectron® / Polibutadieno Vulcanizado)
pub const CANONICAL_SUPERBALL: BallProfile = BallProfile {
    category: BallCategory::SuperBall,
    name: "Super Ball Oficial (Elastômero Maciço Zectron / Polibutadieno)",
    mass: 0.0495,                       // 49.5 g (Síntese canônica central de 47.0 mm)
    radius: 0.0235,                     // R = 23.5 mm (D = 47.0 mm, Cross 2002/2014 e Tamiya 2010)
    area: PI * 0.0235 * 0.0235,         // 0.0017349 m^2
    inertia_factor: 0.400,              // Esfera homogênea sólida (2/5 m R^2)
    inertia: 0.400 * 0.0495 * 0.0235 * 0.0235, // 1.0934e-5 kg.m^2
    cor_vs_speed: SUPERBALL_COR_LUT,
    sleep_velocity_threshold: 0.03,     // Limiar de repouso no solo
    typical_contact_time: 0.0033,       // 3.3 ms (Cross 2002/2007)
    max_visual_compression: 0.0060,     // Até 6.0 mm de compressão elástica segura (limite rígido 7.5 mm)
    static_friction_base: 0.60,         // Alto atrito do elastômero puro (tacky surface)
    kinetic_friction_base: 0.45,        // Cross 2014: 0.45 +- 0.08 em granito polido
    tangential_restitution: 0.55,       // Alta resiliência tangencial ao cisalhamento (Cross 2002/2014, overspin e reversão de Garwin)
    rolling_resistance_base: 0.012,     // Rolamento em piso rígido
    axial_spin_decay_ground: 2.0,       // rad/s^2
    pneumatic: PneumaticModel::NonPressurized, // Esfera maciça vulcanizada sem câmara
    deformation: DeformationModel::ElastomerPowerLaw {
        k_ref: 45_000.0,                // Rigidez de 45 kN/m avaliada em 4 mm (Cross 1999 / 2007)
        delta_ref: 0.004,               // 4.0 mm de deformação de referência
        exponent: 1.32,                 // Lei de potência não linear F ~ delta^1.32 (Cross 1999)
        soft_limit_m: 0.0060,           // 6.0 mm início do segundo estágio de endurecimento
        hard_limit_m: 0.0075,           // 7.5 mm limite físico anti-penetração
        damping_ratio_ref: 0.041,       // Amortecimento equivalente leve
    },
    drag: DragModel::SpeedLUT {
        lut: SUPERBALL_CD_LUT,
        spin_drag_slope: 0.10,
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.28,                   // Sustentação Magnus para esfera lisa rotativa
        s_char: 0.20,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 20.0,                  // Decaimento exponencial de spin no ar
    },
    low_spin_wake: LowSpinWakeModel::None,
};

// ============================================================================
// 11. CONSTANTES CANÔNICAS DA BOLA DE SORTEIO (BORRACHA NATURAL MACIÇA)
//     Síntese da F1 (TASK-RF-024): 50 mm / 66 g, densidade 1,008 g/cm3 (Caixa).
//     Fonte: docs/Pesquisas/pesquisas-estruturadas/pesquisa-bolas/bola-de-sorteio/
//     Não há norma de federação: os valores dinâmicos são hipóteses ancoradas.
// ============================================================================

/// Curva de Restituição Normal COR(v_n) da bola de sorteio (F1, arquivo 3, §2):
/// - Baixa velocidade: 0,850 (borracha natural, resiliência de 70 a 75%; lacrosse mede 0,82 constante de 0,8 a 3,6 m/s)
/// - Queda de 2,00 m (6,26 m/s): 0,800 -> rebote de cerca de 1,28 m
/// - 27 m/s: 0,650 (meio da faixa normativa da lacrosse, NOCSAE ND049-19: 0,60 a 0,70 a 26,8 m/s)
pub const LOTTERY_DRAW_COR_LUT: &[(f64, f64)] = &[
    (0.0,  0.850), // Limite de baixa velocidade (borracha natural)
    (1.0,  0.850), // Toques leves no globo
    (2.0,  0.845), // Queda de cerca de 20 cm
    (3.0,  0.835), // Queda de cerca de 46 cm (máximo típico no globo de 700 mm)
    (4.5,  0.820),
    (6.26, 0.800), // Drop test de 2,00 m -> rebote de cerca de 1,28 m
    (10.0, 0.760), // Queda de cerca de 5 m
    (15.0, 0.720),
    (20.0, 0.690),
    (27.0, 0.650), // Meio da faixa normativa da lacrosse a 26,8 m/s
];

/// Curva de Arrasto CD(v) da bola de sorteio: esfera lisa subcrítica (correlação de Morrison 2013; F1, arquivo 3, §4)
pub const LOTTERY_DRAW_CD_LUT: &[(f64, f64)] = &[
    (0.0,  0.45),
    (1.0,  0.41), // Re = 3.326
    (2.0,  0.40), // Re = 6.652
    (3.0,  0.39), // Re = 9.978
    (6.0,  0.39), // Re = 19.956
    (10.0, 0.40), // Re = 33.260
    (20.0, 0.41), // Re = 66.519
];

/// Perfil Físico Canônico da Bola de Sorteio (borracha natural maciça, 50 mm, 66 g)
pub const CANONICAL_LOTTERY_DRAW: BallProfile = BallProfile {
    category: BallCategory::LotteryDraw,
    name: "Bola de Sorteio (Borracha Natural Maciça, 50 mm)",
    mass: 0.066,                        // 66 g (declarado pela Caixa)
    radius: 0.025,                      // R = 25 mm (D = 50 mm, declarado pela Caixa)
    area: PI * 0.025 * 0.025,           // 0.0019635 m^2
    inertia_factor: 0.400,              // Esfera maciça homogênea (hipótese; números vulcanizados ou impressos têm massa desprezível)
    inertia: 0.400 * 0.066 * 0.025 * 0.025, // 1.65e-5 kg.m^2
    cor_vs_speed: LOTTERY_DRAW_COR_LUT,
    sleep_velocity_threshold: 0.03,     // Limiar de repouso no solo (decisão de projeto, igual à Super Ball)
    typical_contact_time: 0.0035,       // 3,5 ms (Hertz a 55 Shore A: 3,2 ms a 6,26 m/s; 3,7 ms a 3 m/s)
    max_visual_compression: 0.0070,     // 7,0 mm (Hertz a 55 Shore A na queda de 2 m: 6,85 mm)
    static_friction_base: 0.65,         // Borracha natural vulcanizada fosca contra borracha (mais fluida que a hipótese inicial 1,00 mantendo pega real na mistura)
    kinetic_friction_base: 0.55,        // Borracha natural seca fosca (reduz freio excessivo em pilha densa mantendo massa oficial de 66 g)
    tangential_restitution: 0.30,       // Topo da faixa de bolas que agarram, +0,1 a +0,3 (Cross 2008)
    rolling_resistance_base: 0.003,     // Histerese (Greenwood, Minshall e Tabor): 0,0026 a 0,0035
    axial_spin_decay_ground: 40.0,      // rad/s^2 multiplicado pelo mu_k da superfície (torque de pivô de Hertz)
    pneumatic: PneumaticModel::NonPressurized, // Esfera maciça, sem câmara
    deformation: DeformationModel::ElastomerPowerLaw {
        k_ref: 52_700.0,                // Hertz a 55 Shore A (E* = 3,96 MPa) avaliado em 4 mm
        delta_ref: 0.004,               // 4,0 mm de deformação de referência
        exponent: 1.5,                  // Expoente de Hertz (esfera contra plano); faixa de calibração de 1,3 a 2,5
        soft_limit_m: 0.0075,           // Logo acima da deformação na queda de 2 m (não lido pelo solver)
        hard_limit_m: 0.0130,           // Deformação de Hertz na queda de 10 m (13,0 mm), para não truncar o ensaio
        damping_ratio_ref: 0.071,       // Equivalente linear de e = 0,80 (não lido pelo solver)
    },
    drag: DragModel::SpeedLUT {
        lut: LOTTERY_DRAW_CD_LUT,
        spin_drag_slope: 0.10,          // Hipótese (igual à Super Ball, também esfera lisa)
    },
    magnus: MagnusModel::ExponentialSaturation {
        cl_max: 0.28,                   // Hipótese (igual à Super Ball); desprezível no globo
        s_char: 0.20,
    },
    spin_decay_air: SpinDecayModel::ExponentialTimeConstant {
        tau_sec: 20.0,                  // Hipótese (igual à Super Ball)
    },
    low_spin_wake: LowSpinWakeModel::None, // Esfera lisa, sem costura
};

/// Catálogo Canônico com todas as bolas integradas no motor
pub const ALL_BALL_PROFILES: &[&BallProfile] = &[
    &CANONICAL_FOOTBALL,
    &CANONICAL_FUTSAL,
    &CANONICAL_BASKETBALL,
    &CANONICAL_TABLE_TENNIS,
    &CANONICAL_GOLF,
    &CANONICAL_TENNIS,
    &CANONICAL_VOLLEYBALL,
    &CANONICAL_BASEBALL,
    &CANONICAL_SUPERBALL,
    &CANONICAL_LOTTERY_DRAW,
];


