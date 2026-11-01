//! Modelo físico e colisor anatômico composto da chuteira de futebol (TASK-RF-006).
//!
//! Desacopla a geometria gráfica 3D das superfícies de contato, representando o calçado por
//! 5 primitivas orientadas [`RoundedBox`] no referencial local do pé (X para a frente, Y para cima
//! e Z para a direita/lateral do pé direito).
//!
//! As propriedades de contato e atrito são calibradas por região anatômica (peito do pé, chapa
//! medial, trivela lateral, bico e sola com travas), integrando-se ao solver contínuo de
//! corpos rígidos (`step_ball_with_bodies`) a 240 Hz com massa efetiva biomecânica ($M_{\text{ef}}$).

use super::body_contact::{ContactBody, RoundedBox};
use super::math::{DQuat, DVec3};
use super::solver::SurfaceMaterial;

// ============================================================================
// 1. MATERIAIS DE CONTATO POR REGIÃO DA CHUTEIRA
// ============================================================================

/// Dorso / Peito do pé: couro ou material sintético de alta densidade e resposta elástica viva.
pub const SURFACE_BOOT_INSTEP: SurfaceMaterial = SurfaceMaterial {
    name: "chuteira_peito",
    cor_retention: 0.76,
    mu_static: 0.62,
    mu_kinetic: 0.52,
    tangential_retention: 0.88,
    rolling_resistance_mult: 1.0,
};

/// Face interna / Chapa medial: acolchoamento suave com atrito elevado para controle e precisão de curva.
pub const SURFACE_BOOT_INSIDE: SurfaceMaterial = SurfaceMaterial {
    name: "chuteira_chapa",
    cor_retention: 0.70,
    mu_static: 0.68,
    mu_kinetic: 0.58,
    tangential_retention: 0.85,
    rolling_resistance_mult: 1.0,
};

/// Face lateral externa / Trivela: reforço lateral levemente mais firme para batidas raspadas de efeito.
pub const SURFACE_BOOT_OUTSIDE: SurfaceMaterial = SurfaceMaterial {
    name: "chuteira_trivela",
    cor_retention: 0.72,
    mu_static: 0.72,
    mu_kinetic: 0.62,
    tangential_retention: 0.86,
    rolling_resistance_mult: 1.0,
};

/// Bico da chuteira: biqueira reforçada de menor área e colisão pontual com maior dissipação.
pub const SURFACE_BOOT_TOE: SurfaceMaterial = SurfaceMaterial {
    name: "chuteira_bico",
    cor_retention: 0.62,
    mu_static: 0.55,
    mu_kinetic: 0.45,
    tangential_retention: 0.90,
    rolling_resistance_mult: 1.0,
};

/// Sola com travas: borracha rígida e TPU de altíssimo atrito tangencial.
pub const SURFACE_BOOT_SOLE: SurfaceMaterial = SurfaceMaterial {
    name: "chuteira_sola",
    cor_retention: 0.52,
    mu_static: 0.88,
    mu_kinetic: 0.78,
    tangential_retention: 0.75,
    rolling_resistance_mult: 1.0,
};

// ============================================================================
// 2. ENUMERAÇÃO DAS REGIÕES FUNCIONAIS E CONFIGURAÇÃO BIOMECÂNICA
// ============================================================================

/// Região anatômica da chuteira em contato com a bola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootRegion {
    Instep,
    Inside,
    Outside,
    Toe,
    Sole,
}

impl BootRegion {
    pub const ALL: [Self; 5] = [
        Self::Instep,
        Self::Inside,
        Self::Outside,
        Self::Toe,
        Self::Sole,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Instep => "Peito do Pe (Potencia)",
            Self::Inside => "Chapa Medial (Curva Interna)",
            Self::Outside => "Trivela Lateral (Efeito Externo)",
            Self::Toe => "Bico (Contato Pontual)",
            Self::Sole => "Sola / Travas",
        }
    }

    pub fn material(self) -> SurfaceMaterial {
        match self {
            Self::Instep => SURFACE_BOOT_INSTEP,
            Self::Inside => SURFACE_BOOT_INSIDE,
            Self::Outside => SURFACE_BOOT_OUTSIDE,
            Self::Toe => SURFACE_BOOT_TOE,
            Self::Sole => SURFACE_BOOT_SOLE,
        }
    }
}

// ============================================================================
// 2. PERFIL DE CALÇADO E BIOMECÂNICA DA JUNTA MTP
// ============================================================================

/// Modalidade e camada de calçado ativo sobre o membro biomecânico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FootwearProfile {
    #[default]
    Cleat,    // Chuteira esportiva: chassi rígido de TPU com travas e bloqueio de hiperextensão
    Sneaker,  // Tênis: entressola macia de EVA e solado de borracha contínua
    Barefoot, // Descalço: pele, coxim plantar e ossos com dedos livres e complacência elástica
}

impl FootwearProfile {
    pub const ALL: [Self; 3] = [Self::Barefoot, Self::Sneaker, Self::Cleat];

    pub fn name(self) -> &'static str {
        match self {
            Self::Barefoot => "Descalço (Pé Humano)",
            Self::Sneaker => "Tênis (EVA e Borracha)",
            Self::Cleat => "Chuteira (TPU com Travas)",
        }
    }

    /// Rigidez angular da junta metatarsofalângica (MTP) em N*m/rad.
    pub fn mtp_stiffness(self) -> f64 {
        match self {
            Self::Barefoot => 14.0,   // Fáscia plantar e tendões extensores dos dedos flexíveis
            Self::Sneaker => 75.0,    // Entressola de borracha vulcanizada e EVA
            Self::Cleat => 500.0,     // Placa rígida longitudinal de TPU/carbono
        }
    }

    /// Limite máximo anatômico de deflexão dos dedos (radianos).
    pub fn max_toe_deflection_rad(self) -> f64 {
        match self {
            Self::Barefoot => 0.80, // ~45.8° (hiperextensão dos dedos)
            Self::Sneaker => 0.35,  // ~20.0° (amortecimento da palmilha)
            Self::Cleat => 0.05,    // ~2.8° (bloqueio rígido de proteção)
        }
    }

    /// Coeficiente de amortecimento da junta MTP (N*m*s/rad).
    pub fn mtp_damping(self) -> f64 {
        match self {
            Self::Barefoot => 0.65,
            Self::Sneaker => 2.50,
            Self::Cleat => 8.00,
        }
    }

    /// Propriedade de superfície e contato físico adaptada ao calçado ativo.
    pub fn region_material(self, region: BootRegion) -> SurfaceMaterial {
        match self {
            Self::Cleat => region.material(),
            Self::Sneaker => match region {
                BootRegion::Sole => SurfaceMaterial {
                    name: "tenis_sola",
                    cor_retention: 0.55,
                    mu_static: 0.80,
                    mu_kinetic: 0.65,
                    tangential_retention: 0.80,
                    rolling_resistance_mult: 1.0,
                },
                BootRegion::Toe => SurfaceMaterial {
                    name: "tenis_bico",
                    cor_retention: 0.60,
                    mu_static: 0.68,
                    mu_kinetic: 0.56,
                    tangential_retention: 0.85,
                    rolling_resistance_mult: 1.0,
                },
                BootRegion::Instep => SurfaceMaterial {
                    name: "tenis_peito",
                    cor_retention: 0.62,
                    mu_static: 0.65,
                    mu_kinetic: 0.54,
                    tangential_retention: 0.88,
                    rolling_resistance_mult: 1.0,
                },
                _ => SurfaceMaterial {
                    name: "tenis_lateral",
                    cor_retention: 0.58,
                    mu_static: 0.70,
                    mu_kinetic: 0.58,
                    tangential_retention: 0.85,
                    rolling_resistance_mult: 1.0,
                },
            },
            Self::Barefoot => match region {
                BootRegion::Toe => SurfaceMaterial {
                    // Dedos e tecido mole descalço dissipam energia mecânica
                    name: "descalco_dedos",
                    cor_retention: 0.46,
                    mu_static: 0.78,
                    mu_kinetic: 0.68,
                    tangential_retention: 0.75,
                    rolling_resistance_mult: 1.0,
                },
                BootRegion::Sole => SurfaceMaterial {
                    // Coxim plantar carnoso altamente viscoelástico
                    name: "descalco_coxim",
                    cor_retention: 0.42,
                    mu_static: 0.82,
                    mu_kinetic: 0.72,
                    tangential_retention: 0.70,
                    rolling_resistance_mult: 1.0,
                },
                BootRegion::Instep => SurfaceMaterial {
                    // Pele sobre osso metatarsal
                    name: "descalco_peito",
                    cor_retention: 0.52,
                    mu_static: 0.75,
                    mu_kinetic: 0.65,
                    tangential_retention: 0.80,
                    rolling_resistance_mult: 1.0,
                },
                _ => SurfaceMaterial {
                    name: "descalco_pele",
                    cor_retention: 0.50,
                    mu_static: 0.75,
                    mu_kinetic: 0.65,
                    tangential_retention: 0.80,
                    rolling_resistance_mult: 1.0,
                },
            },
        }
    }
}

/// Parâmetros de configuração do calçado e da biomecânica da perna.
#[derive(Debug, Clone)]
pub struct ChuteiraConfig {
    /// Massa efetiva da perna durante o golpe ($M_{\text{ef}}$ em kg: padrão 2.5 kg para adulto).
    pub effective_mass_kg: f64,
    /// Momento de inércia em torno do eixo vertical de guinada ($kg \cdot m^2$).
    pub yaw_inertia: f64,
    /// Inclinação do tornozelo em torno do eixo lateral Z (radianos: positivo = dorsiflexão/sobe a ponta, negativo = plantarflexão).
    pub ankle_pitch_rad: f64,
    /// Rotação do tornozelo em torno do eixo longitudinal X (radianos: positivo = supinação/trivela para fora, negativo = pronação/chapa para dentro).
    pub ankle_roll_rad: f64,
    /// Elevação vertical da base da chuteira em relação ao solo (m).
    pub height_offset_m: f64,
    /// Escala de proporção anatômica (1.0 = adulto padrão tamanho 41/42 BR).
    pub scale: f64,
    /// Modalidade de calçado ativo (Descalço, Tênis, Chuteira).
    pub footwear: FootwearProfile,
    /// Deflexão angular dos dedos do pé na junta metatarsofalângica (MTP) em radianos.
    pub toe_deflection_rad: f64,
}

impl Default for ChuteiraConfig {
    fn default() -> Self {
        Self {
            effective_mass_kg: 2.50,
            yaw_inertia: 0.055,
            ankle_pitch_rad: 0.0,
            ankle_roll_rad: 0.0,
            height_offset_m: 0.0,
            scale: 1.0,
            footwear: FootwearProfile::Cleat,
            toe_deflection_rad: 0.0,
        }
    }
}

impl ChuteiraConfig {
    /// Calcula e aplica a deflexão elástica resultante da junta MTP ao receber uma força de impacto frontal (N).
    pub fn compute_toe_deflection(&mut self, impact_force_n: f64) -> f64 {
        let lever_arm_m = 0.035 * self.scale;
        let torque = impact_force_n.abs() * lever_arm_m;
        let stiffness = self.footwear.mtp_stiffness();
        let target_deflection = (torque / stiffness).clamp(0.0, self.footwear.max_toe_deflection_rad());
        self.toe_deflection_rad = target_deflection;
        target_deflection
    }
}

// ============================================================================
// 3. CONSTRUÇÃO DO COLISOR COMPOSTO ANATÔMICO
// ============================================================================

/// Constrói as 5 primitivas [`RoundedBox`] que formam a anatomia funcional da chuteira.
pub fn build_chuteira_shapes(config: &ChuteiraConfig) -> [RoundedBox; 5] {
    let s = config.scale;
    // Rotação combinada do tornozelo: Roll em torno de X e Pitch em torno de Z
    let ankle_rot = DQuat::from_rotation_x(config.ankle_roll_rad)
        * DQuat::from_rotation_z(config.ankle_pitch_rad);

    // 1. Peito do pé (Instep): rampa dorsal anatômica inclinada em cunha para a frente
    let instep_base_center = DVec3::new(0.040 * s, 0.062 * s + config.height_offset_m, -0.005 * s);
    let instep_base_rot = DQuat::from_rotation_z(-0.25); // inclinação anatômica descendente (~14.3°)
    let instep = RoundedBox {
        name: "peito_do_pe",
        center: ankle_rot.mul_vec3(instep_base_center),
        rotation: ankle_rot * instep_base_rot,
        half_extents: DVec3::new(0.050 * s, 0.012 * s, 0.032 * s),
        rounding: 0.020 * s,
        material: config.footwear.region_material(BootRegion::Instep),
    };

    // 2. Chapa medial (Inside): arco medial côncavo/convexo curvo que abraça a bola esférica
    let inside_base_center = DVec3::new(0.025 * s, 0.044 * s + config.height_offset_m, -0.036 * s);
    let inside_base_rot = DQuat::from_rotation_y(-0.24); // angulação de curvatura medial contínua (~-13.8°)
    let inside = RoundedBox {
        name: "chapa_interna",
        center: ankle_rot.mul_vec3(inside_base_center),
        rotation: ankle_rot * inside_base_rot,
        half_extents: DVec3::new(0.058 * s, 0.020 * s, 0.008 * s),
        rounding: 0.020 * s,
        material: config.footwear.region_material(BootRegion::Inside),
    };

    // 3. Trivela lateral (Outside): perfil curvo externo para batidas de corte e efeito inverso
    let outside_base_center = DVec3::new(0.030 * s, 0.044 * s + config.height_offset_m, 0.036 * s);
    let outside_base_rot = DQuat::from_rotation_y(0.22); // angulação de curvatura lateral contínua (~+12.6°)
    let outside = RoundedBox {
        name: "trivela_externa",
        center: ankle_rot.mul_vec3(outside_base_center),
        rotation: ankle_rot * outside_base_rot,
        half_extents: DVec3::new(0.054 * s, 0.020 * s, 0.008 * s),
        rounding: 0.020 * s,
        material: config.footwear.region_material(BootRegion::Outside),
    };

    // 4. Bico / Dedos do pé (Toe): articulado na junta metatarsofalângica (MTP) com rotação em torno de Z
    let mtp_pivot_base = DVec3::new(0.095 * s, 0.030 * s + config.height_offset_m, -0.005 * s);
    let toe_local_offset = DVec3::new(0.027 * s, 0.0, 0.0);
    let mtp_rot = DQuat::from_rotation_z(config.toe_deflection_rad);
    let toe_center = ankle_rot.mul_vec3(mtp_pivot_base + mtp_rot.mul_vec3(toe_local_offset));
    let toe = RoundedBox {
        name: "bico",
        center: toe_center,
        rotation: ankle_rot * mtp_rot,
        half_extents: DVec3::new(0.010 * s, 0.012 * s, 0.022 * s),
        rounding: 0.024 * s, // raio generoso gerando superfície ogival suave
        material: config.footwear.region_material(BootRegion::Toe),
    };

    // 5. Sola (Sole): face inferior de suporte com perfil curvilíneo esguio
    let sole_base_center = DVec3::new(0.005 * s, 0.012 * s + config.height_offset_m, 0.0);
    let sole = RoundedBox {
        name: "sola",
        center: ankle_rot.mul_vec3(sole_base_center),
        rotation: ankle_rot,
        half_extents: DVec3::new(0.118 * s, 0.004 * s, 0.038 * s),
        rounding: 0.010 * s,
        material: config.footwear.region_material(BootRegion::Sole),
    };

    [instep, inside, outside, toe, sole]
}

/// Cria um [`ContactBody`] pronto para o solver contínuo a partir das coordenadas e velocidade da chuteira.
pub fn build_chuteira_body(
    x: f64,
    z: f64,
    yaw: f64,
    vel: DVec3,
    config: &ChuteiraConfig,
) -> ContactBody {
    let shapes = build_chuteira_shapes(config);
    let mut body = ContactBody::dynamic(
        x,
        z,
        yaw,
        config.effective_mass_kg,
        config.yaw_inertia,
        &shapes,
    );
    body.vel = vel;
    body
}

// ============================================================================
// 4. TESTES UNITÁRIOS DE CONTATO E MECÂNICA ARTICULAR
// ============================================================================

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::physics::body_contact::ContactBodies;
    use crate::physics::profile::CANONICAL_FOOTBALL;
    use crate::physics::solver::{
        step_ball_with_bodies, BallCondition, BallGpuDeformation, BallKinematics, CollisionPlane,
        FluidEnvironment,
    };

    const DT_STEP: f64 = 1.0 / 240.0;

    /// Estrutura auxiliar para simular o choque no solver contínuo.
    struct SimulacaoChute {
        kin: BallKinematics,
        cond: BallCondition,
        def: BallGpuDeformation,
        bodies: ContactBodies,
        planes: Vec<CollisionPlane>,
        env: FluidEnvironment,
    }

    impl SimulacaoChute {
        fn nova(bola_pos: DVec3, chuteira: ContactBody) -> Self {
            Self {
                kin: BallKinematics::new(bola_pos, DVec3::ZERO, DVec3::ZERO),
                cond: BallCondition::from_profile(&CANONICAL_FOOTBALL, 42),
                def: BallGpuDeformation::default(),
                bodies: ContactBodies {
                    bodies: vec![chuteira],
                    ..Default::default()
                },
                planes: Vec::new(),
                env: FluidEnvironment::default(),
            }
        }

        fn rodar(&mut self, max_passos: usize) {
            for _ in 0..max_passos {
                step_ball_with_bodies(
                    &CANONICAL_FOOTBALL,
                    &mut self.kin,
                    &mut self.cond,
                    &mut self.def,
                    &self.planes,
                    &mut self.bodies,
                    &self.env,
                    DT_STEP,
                    true,
                );
            }
        }
    }

    #[test]
    pub fn colisor_possui_todas_as_regioes_anatomicas() {
        let config = ChuteiraConfig::default();
        let shapes = build_chuteira_shapes(&config);

        assert_eq!(shapes.len(), 5);
        let nomes: Vec<&str> = shapes.iter().map(|s| s.name).collect();
        assert!(nomes.contains(&"peito_do_pe"));
        assert!(nomes.contains(&"chapa_interna"));
        assert!(nomes.contains(&"trivela_externa"));
        assert!(nomes.contains(&"bico"));
        assert!(nomes.contains(&"sola"));

        for s in &shapes {
            assert!(s.rounding > 0.005, "Arredondamento muito fino em {}", s.name);
            assert!(s.half_extents.x >= 0.0 && s.half_extents.y >= 0.0 && s.half_extents.z >= 0.0);
            assert!(s.material.cor_retention >= 0.50 && s.material.cor_retention <= 0.85);
            assert!(s.material.mu_static >= 0.50 && s.material.mu_static <= 1.0);
        }
    }

    #[test]
    pub fn impacto_peito_do_pe_transfere_velocidade_com_baixo_spin() {
        let r = CANONICAL_FOOTBALL.radius;
        // Bola em repouso no centro
        let bola_pos = DVec3::new(0.0, r, 0.0);
        let config = ChuteiraConfig {
            height_offset_m: 0.035, // alinha o peito do pé com a altura equatorial da bola
            ..Default::default()
        };
        // Chuteira vindo de -X rumo a +X a 20 m/s
        let chuteira = build_chuteira_body(-0.16, 0.0, 0.0, DVec3::new(20.0, 0.0, 0.0), &config);

        let mut sim = SimulacaoChute::nova(bola_pos, chuteira);
        sim.rodar(18); // ~75 ms de simulação

        let exit_speed = sim.kin.vel.length();
        let sidespin_rpm = sim.kin.omega.y * 60.0 / (2.0 * std::f64::consts::PI);

        // A velocidade de saída da bola deve ser alta (~25 a 30 m/s devido à razão de massas M_ef / (M_ef + m))
        assert!(
            exit_speed > 20.0,
            "Velocidade de saída muito baixa: {:.2} m/s",
            exit_speed
        );
        // No impacto perfeitamente central no peito, o giro lateral deve ser mínimo (< 80 RPM)
        assert!(
            sidespin_rpm.abs() < 80.0,
            "Sidespin inesperadamente alto no peito central: {:.1} RPM",
            sidespin_rpm
        );
        // O impacto deve ter sido registrado
        assert!(sim.cond.contact_count > 0 || sim.bodies.last_impact.is_some());
    }

    #[test]
    pub fn impacto_chapa_gera_sidespin_emergente() {
        let r = CANONICAL_FOOTBALL.radius;
        // Bola parada no centro
        let bola_pos = DVec3::new(0.0, r, 0.0);
        let config = ChuteiraConfig {
            height_offset_m: 0.045,
            ..Default::default()
        };
        // Chute de chapa clássico: o pé gira em yaw (~-50°) para apresentar a face medial para a frente
        // e avança em direção à bola com velocidade
        let yaw_chapa = -0.85; // ~-49 graus
        let vel = DVec3::new(16.0, 0.0, 0.0);
        // Posição inicial recuada garantindo que nada penetra no t=0
        let chuteira = build_chuteira_body(-0.35, 0.04, yaw_chapa, vel, &config);

        let mut sim = SimulacaoChute::nova(bola_pos, chuteira);
        sim.rodar(25);

        let exit_speed = sim.kin.vel.length();
        let sidespin_rpm = sim.kin.omega.y * 60.0 / (2.0 * std::f64::consts::PI);

        assert!(exit_speed > 12.0, "Bola não foi impulsionada pela chapa: {:.2} m/s", exit_speed);
        // A chapa medial gera rotação positiva em torno de Y (sidespin clássico de curva para dentro)
        assert!(
            sidespin_rpm > 120.0,
            "Chapa não gerou o sidespin positivo esperado: {:.1} RPM",
            sidespin_rpm
        );
    }

    #[test]
    pub fn impacto_trivela_gera_sidespin_oposto() {
        let r = CANONICAL_FOOTBALL.radius;
        // Bola parada no centro
        let bola_pos = DVec3::new(0.0, r, 0.0);
        let config = ChuteiraConfig {
            height_offset_m: 0.045,
            ..Default::default()
        };
        // Chute de trivela: o pé gira no sentido oposto (~+45°) apresentando a face lateral externa (+Z)
        let yaw_trivela = 0.80; // ~+46 graus
        let vel = DVec3::new(16.0, 0.0, 0.0);
        let chuteira = build_chuteira_body(-0.35, -0.04, yaw_trivela, vel, &config);

        let mut sim = SimulacaoChute::nova(bola_pos, chuteira);
        sim.rodar(25);

        let exit_speed = sim.kin.vel.length();
        let sidespin_rpm = sim.kin.omega.y * 60.0 / (2.0 * std::f64::consts::PI);

        assert!(exit_speed > 12.0, "Bola não foi impulsionada pela trivela: {:.2} m/s", exit_speed);
        // A trivela (+Z) deve gerar sidespin de sinal oposto (negativo em torno de Y, gerando curva para a direita)
        assert!(
            sidespin_rpm < -120.0,
            "Trivela não gerou o sidespin negativo esperado: {:.1} RPM",
            sidespin_rpm
        );
    }

    #[test]
    pub fn impacto_embaixo_gera_backspin_e_elevacao() {
        let r = CANONICAL_FOOTBALL.radius;
        // Bola posicionada no chão
        let bola_pos = DVec3::new(0.0, r, 0.0);
        // Tornozelo com dorsiflexão positiva (ponta apontando para cima) e base bem rente ao chão
        let config = ChuteiraConfig {
            ankle_pitch_rad: 0.18, // ~10 graus de dorsiflexão
            height_offset_m: -0.015, // pé entra cavando por baixo do equador da bola
            ..Default::default()
        };
        let chuteira = build_chuteira_body(-0.17, 0.0, 0.0, DVec3::new(17.0, 0.0, 0.0), &config);

        let mut sim = SimulacaoChute::nova(bola_pos, chuteira);
        sim.rodar(20);

        // Deve ejetar com velocidade vertical ascendente (vy > 0)
        assert!(
            sim.kin.vel.y > 1.5,
            "Chute por baixo não gerou elevação vertical: vy = {:.2} m/s",
            sim.kin.vel.y
        );
        // O torque por atrito na parte inferior gera backspin (rotação em torno de +Z no sentido horário)
        let backspin_rpm = sim.kin.omega.z * 60.0 / (2.0 * std::f64::consts::PI);
        assert!(
            backspin_rpm < -100.0 || sim.kin.omega.length() > 15.0,
            "Cavadinha não gerou rotação de sustentação/backspin: omega_z = {:.1} RPM (total = {:.1} rad/s)",
            backspin_rpm,
            sim.kin.omega.length()
        );
    }

    #[test]
    pub fn varredura_angular_gera_normais_continuas() {
        let config = ChuteiraConfig::default();
        let body = build_chuteira_body(0.0, 0.0, 0.0, DVec3::ZERO, &config);
        let r = CANONICAL_FOOTBALL.radius;
        let dist = 0.22;
        let mut ult_normal: Option<DVec3> = None;

        for i in 0..=10 {
            let deg = (i as f64) * 5.0;
            let rad = deg.to_radians();
            let ball_pos = DVec3::new(0.06 + dist * rad.cos(), 0.035, -dist * rad.sin());

            let mut best_hit: Option<crate::physics::body_contact::ShapeHit> = None;
            for shape in &body.shapes {
                let hit = body.hit(&shape.geometry, ball_pos, r);
                if hit.depth > -0.08 {
                    if let Some(prev) = &best_hit {
                        if hit.depth > prev.depth {
                            best_hit = Some(hit);
                        }
                    } else {
                        best_hit = Some(hit);
                    }
                }
            }

            if let Some(hit) = best_hit {
                let n = hit.normal;
                if let Some(prev_n) = ult_normal {
                    let dot = (n.dot(prev_n)).clamp(-1.0, 1.0);
                    let diff_deg = dot.acos().to_degrees();
                    assert!(
                        diff_deg < 30.0,
                        "Salto de normal descontínuo ({:.1}°) no ângulo {:.1}°: de {:?} para {:?}",
                        diff_deg, deg, prev_n, n
                    );
                }
                ult_normal = Some(n);
            }
        }
        assert!(ult_normal.is_some(), "Nenhum contato detectado na varredura");
    }

    #[test]
    pub fn chapa_curva_transfere_rotacao_consistente() {
        let r = CANONICAL_FOOTBALL.radius;
        let bola_pos = DVec3::new(0.0, r, 0.0);
        let config = ChuteiraConfig {
            height_offset_m: 0.045,
            ..Default::default()
        };
        let yaw_chapa = -0.85; // ~-49 graus
        let vel = DVec3::new(18.0, 0.0, 0.0);
        let chuteira = build_chuteira_body(-0.35, 0.04, yaw_chapa, vel, &config);

        let mut sim = SimulacaoChute::nova(bola_pos, chuteira);
        sim.rodar(25);

        let exit_speed = sim.kin.vel.length();
        let sidespin_rpm = sim.kin.omega.y * 60.0 / (2.0 * std::f64::consts::PI);

        assert!(exit_speed > 13.0, "Velocidade de saída muito baixa: {:.2} m/s", exit_speed);
        assert!(
            sidespin_rpm > 180.0,
            "Chapa curva não gerou sidespin consistente: {:.1} RPM",
            sidespin_rpm
        );
    }

    /// Critério 1 da TASK-RF-011: A articulação MTP responde dinamicamente à carga mecânica em função do calçado.
    #[test]
    pub fn articulacao_mtp_responde_a_carga_mecanica() {
        let mut cfg_barefoot = ChuteiraConfig {
            footwear: FootwearProfile::Barefoot,
            ..Default::default()
        };
        let mut cfg_sneaker = ChuteiraConfig {
            footwear: FootwearProfile::Sneaker,
            ..Default::default()
        };
        let mut cfg_cleat = ChuteiraConfig {
            footwear: FootwearProfile::Cleat,
            ..Default::default()
        };

        let forca_impacto_n = 1200.0;
        let def_barefoot = cfg_barefoot.compute_toe_deflection(forca_impacto_n);
        let def_sneaker = cfg_sneaker.compute_toe_deflection(forca_impacto_n);
        let def_cleat = cfg_cleat.compute_toe_deflection(forca_impacto_n);

        // Descalço: dedos dobram fortemente (> 15°)
        assert!(
            def_barefoot.to_degrees() > 15.0,
            "Dedos descalços deveriam dobrar sob 1200 N: deflexão = {:.1}°",
            def_barefoot.to_degrees()
        );
        // Tênis: entressola de EVA amortece e permite flexão intermediária
        assert!(
            def_sneaker < def_barefoot && def_sneaker.to_degrees() > 5.0,
            "Tênis não teve deflexão intermediária: {:.1}°",
            def_sneaker.to_degrees()
        );
        // Chuteira: placa rígida bloqueia hiperextensão (< 3°)
        assert!(
            def_cleat.to_degrees() < 3.0,
            "Chuteira não bloqueou a dobra dos dedos: {:.1}°",
            def_cleat.to_degrees()
        );
    }

    /// Critério 2 da TASK-RF-011: Chute de bico descalço flexiona dedos e reduz velocidade de saída.
    #[test]
    pub fn chute_descalco_de_bico_flexiona_dedos_e_reduz_velocidade() {
        let r = CANONICAL_FOOTBALL.radius;
        let bola_pos = DVec3::new(0.0, r, 0.0);

        // 1. Chuteira de bico com placa rígida
        let mut cfg_cleat = ChuteiraConfig {
            footwear: FootwearProfile::Cleat,
            height_offset_m: 0.015,
            ..Default::default()
        };
        cfg_cleat.compute_toe_deflection(1500.0);
        let chuteira = build_chuteira_body(-0.16, 0.0, 0.0, DVec3::new(20.0, 0.0, 0.0), &cfg_cleat);
        let mut sim_cleat = SimulacaoChute::nova(bola_pos, chuteira);
        sim_cleat.rodar(18);
        let v_cleat = sim_cleat.kin.vel.length();

        // 2. Chute descalço de bico: dedos dobram e absorvem energia
        let mut cfg_barefoot = ChuteiraConfig {
            footwear: FootwearProfile::Barefoot,
            height_offset_m: 0.015,
            ..Default::default()
        };
        cfg_barefoot.compute_toe_deflection(1500.0);
        assert!(cfg_barefoot.toe_deflection_rad.to_degrees() > 10.0);
        let pe_descalco = build_chuteira_body(-0.16, 0.0, 0.0, DVec3::new(20.0, 0.0, 0.0), &cfg_barefoot);
        let mut sim_barefoot = SimulacaoChute::nova(bola_pos, pe_descalco);
        sim_barefoot.rodar(18);
        let v_barefoot = sim_barefoot.kin.vel.length();

        assert!(
            v_barefoot < v_cleat,
            "Chute descalço não reduziu a velocidade comparado à chuteira: barefoot={:.2} m/s, cleat={:.2} m/s",
            v_barefoot, v_cleat
        );
        assert!(v_cleat - v_barefoot > 1.0, "Diferença mecânica insuficiente entre descalço e chuteira: delta={:.2} m/s", v_cleat - v_barefoot);
    }

    /// Critério 3 da TASK-RF-011: Perfil de calçado diferencia restituição e amortecimento.
    #[test]
    pub fn perfil_de_calcado_diferencia_restituicao_e_amortecimento() {
        let mat_cleat = FootwearProfile::Cleat.region_material(BootRegion::Toe);
        let mat_sneaker = FootwearProfile::Sneaker.region_material(BootRegion::Toe);
        let mat_barefoot = FootwearProfile::Barefoot.region_material(BootRegion::Toe);

        // Hierarquia de restituição
        assert!(mat_cleat.cor_retention > mat_sneaker.cor_retention);
        assert!(mat_sneaker.cor_retention > mat_barefoot.cor_retention);

        // Hierarquia de rigidez MTP
        assert!(FootwearProfile::Cleat.mtp_stiffness() > FootwearProfile::Sneaker.mtp_stiffness());
        assert!(FootwearProfile::Sneaker.mtp_stiffness() > FootwearProfile::Barefoot.mtp_stiffness());

        // Amortecimento tecidual: descalço permite máxima deflexão anatômica
        assert!(FootwearProfile::Barefoot.max_toe_deflection_rad() > FootwearProfile::Cleat.max_toe_deflection_rad());
    }
}
