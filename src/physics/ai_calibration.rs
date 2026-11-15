use std::fs::{create_dir_all, File};
use std::io::Write;

use super::math::DVec3;
use super::profile::{BallCategory, BallProfile};
use super::solver::{
    compute_effective_cor, step_single_ball, BallCondition, BallGpuDeformation, BallKinematics,
    CollisionPlane, FluidEnvironment, SURFACE_NATURAL_TURF, SURFACE_RIGID_CONCRETE,
};

/// Uma métrica de calibração comparando o valor simulado com os limites reais/normas
#[derive(Debug, Clone)]
pub struct CalibrationMetric {
    pub id: String,
    pub description: String,
    pub target_nominal: f64,
    pub tolerance_min: f64,
    pub tolerance_max: f64,
    pub measured_value: f64,
    pub unit: String,
    pub passed: bool,
    pub error_pct: f64,
    pub weight: f64,
}

impl CalibrationMetric {
    pub fn to_json(&self) -> String {
        format!(
            "{{\n\
               \"id\": \"{}\",\n\
               \"description\": \"{}\",\n\
               \"target_nominal\": {:.4},\n\
               \"tolerance_min\": {:.4},\n\
               \"tolerance_max\": {:.4},\n\
               \"measured\": {:.4},\n\
               \"unit\": \"{}\",\n\
               \"passed\": {},\n\
               \"error_pct\": {:.2},\n\
               \"weight\": {:.1}\n\
             }}",
            self.id,
            self.description,
            self.target_nominal,
            self.tolerance_min,
            self.tolerance_max,
            self.measured_value,
            self.unit,
            self.passed,
            self.error_pct,
            self.weight
        )
    }
}

/// Relatório consolidado para análise e calibração por IA
#[derive(Debug, Clone)]
pub struct AiCalibrationReport {
    pub ball_name: String,
    pub timestamp: String,
    pub metrics: Vec<CalibrationMetric>,
    pub overall_score_pct: f64,
    pub total_tests: usize,
    pub passed_tests: usize,
    pub status: String,
    pub suggestions_for_ai: Vec<String>,
}

impl AiCalibrationReport {
    pub fn to_json(&self) -> String {
        let metrics_json: Vec<String> = self.metrics.iter().map(|m| m.to_json()).collect();
        let suggestions_json: Vec<String> = self
            .suggestions_for_ai
            .iter()
            .map(|s| format!("\"{}\"", s))
            .collect();

        format!(
            "{{\n\
               \"ball_name\": \"{}\",\n\
               \"status\": \"{}\",\n\
               \"overall_score_pct\": {:.2},\n\
               \"total_tests\": {},\n\
               \"passed_tests\": {},\n\
               \"metrics\": [\n{}\n],\n\
               \"suggestions_for_ai\": [\n{}\n]\n\
             }}",
            self.ball_name,
            self.status,
            self.overall_score_pct,
            self.total_tests,
            self.passed_tests,
            metrics_json.join(",\n"),
            suggestions_json.join(",\n")
        )
    }

    pub fn save_report(&self, path: &str) -> std::io::Result<()> {
        if let Some(parent) = std::path::Path::new(path).parent() {
            create_dir_all(parent)?;
        }
        let mut file = File::create(path)?;
        file.write_all(self.to_json().as_bytes())?;
        Ok(())
    }

    pub fn print_ai_summary(&self) {
        println!("================================================================================");
        println!("           RELATORIO DE CALIBRACAO FISICA PARA AGENTES DE IA");
        println!("================================================================================");
        println!(
            "Modelo de Bola: {} | Status: {} | Score: {:.1}%",
            self.ball_name, self.status, self.overall_score_pct
        );
        println!(
            "Testes Aprovados: {}/{} ({:.0}%)",
            self.passed_tests,
            self.total_tests,
            (self.passed_tests as f64 / self.total_tests.max(1) as f64) * 100.0
        );
        println!("--------------------------------------------------------------------------------");
        for m in &self.metrics {
            let status_tag = if m.passed { "[PASS]" } else { "[FAIL]" };
            println!(
                "{:<6} {:<32} | Medido: {:>7.3} {} | Alvo: {:>6.3} [{:>6.3}..{:>6.3}] | Erro: {:>5.1}%",
                status_tag, m.description, m.measured_value, m.unit, m.target_nominal, m.tolerance_min, m.tolerance_max, m.error_pct
            );
        }
        println!("--------------------------------------------------------------------------------");
        if !self.suggestions_for_ai.is_empty() {
            println!("Sugestoes de Calibracao para o Agente de IA:");
            for (i, sug) in self.suggestions_for_ai.iter().enumerate() {
                println!("  {}. {}", i + 1, sug);
            }
        } else {
            println!("Nenhuma correcao necessaria. Modelo perfeitamente calibrado dentro de todas as normas!");
        }
        println!("================================================================================");
    }
}

/// Executa a bateria de calibração automatizada de alta velocidade (100% headless / sem janela)
pub fn run_ai_calibration_suite(profile: &BallProfile) -> AiCalibrationReport {
    let mut metrics = Vec::new();
    let mut suggestions = Vec::new();

    let env = FluidEnvironment::default();
    let concrete_plane = CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE);
    let turf_plane = CollisionPlane::flat_ground(SURFACE_NATURAL_TURF);
    let dt = 0.001; // 1 kHz

    // ------------------------------------------------------------------------
    // TESTE 1: QUEDA FIFA QUALITY PRO 2.00 METROS (20°C / 0.90 bar)
    // ------------------------------------------------------------------------
    let mut kin_2m = BallKinematics::new(
        DVec3::new(0.0, 2.00 + profile.radius, 0.0),
        DVec3::ZERO,
        DVec3::ZERO,
    );
    let mut cond_2m = BallCondition::from_profile(profile, 100);
    let mut gpu_2m = BallGpuDeformation::default();

    let mut peak_rebound_2m: f64 = 0.0;
    for _ in 0..1600 {
        step_single_ball(
            profile,
            &mut kin_2m,
            &mut cond_2m,
            &mut gpu_2m,
            &concrete_plane,
            &env,
            dt,
            true,
        );
        if cond_2m.completed_bounce_count == 1 && !cond_2m.in_continuous_contact() {
            peak_rebound_2m = peak_rebound_2m.max(kin_2m.pos.y - profile.radius);
        }
    }

    let (h1_nominal, h1_min, h1_max, desc_h1) = match profile.category {
        BallCategory::FootballField => (1.40, 1.35, 1.55, "Rebote FIFA Campo 2.00m (Norma 1.35..1.55m)"),
        BallCategory::Futsal => (0.60, 0.55, 0.65, "Rebote FIFA Futsal 2.00m (Norma 0.55..0.65m)"),
        BallCategory::Basketball => (1.16, 1.05, 1.25, "Rebote FIBA/NBA Basquete 2.00m (Norma 1.05..1.25m)"),
        BallCategory::TableTennis => (1.05, 0.95, 1.20, "Rebote Real Ping-Pong 2.00m c/ Arrasto (0.95..1.20m)"),
        BallCategory::Golf => (1.38, 1.30, 1.45, "Rebote USGA Golfe 2.00m (Norma 1.30..1.45m)"),
        BallCategory::Tennis => (1.12, 0.98, 1.20, "Rebote ITF Tênis 2.00m (Norma 0.98..1.20m)"),
        BallCategory::Volleyball => (1.15, 1.00, 1.25, "Rebote FIVB Vôlei 2.00m (Norma 1.00..1.25m)"),
        BallCategory::Baseball => (0.71, 0.62, 0.80, "Rebote Oficial Beisebol 2.00m (0.62..0.80m)"),
        BallCategory::SuperBall => (1.51, 1.40, 1.65, "Rebote Super Ball 2.00m (Norma 1.40..1.65m)"),
        BallCategory::LotteryDraw => (1.28, 1.19, 1.42, "Rebote Bola de Sorteio 2.00m (alvo sintetizado F1: 1.19..1.42m, sem norma)"),
    };
    let h1_passed = peak_rebound_2m >= h1_min && peak_rebound_2m <= h1_max;
    let h1_err = ((peak_rebound_2m - h1_nominal) / h1_nominal).abs() * 100.0;
    metrics.push(CalibrationMetric {
        id: "fifa_2m_rebound".into(),
        description: desc_h1.into(),
        target_nominal: h1_nominal,
        tolerance_min: h1_min,
        tolerance_max: h1_max,
        measured_value: peak_rebound_2m,
        unit: "m".into(),
        passed: h1_passed,
        error_pct: h1_err,
        weight: 25.0,
    });
    if !h1_passed {
        if peak_rebound_2m < h1_min {
            suggestions.push(format!(
                "Rebote FIFA 2m ({:.3}m) abaixo da norma ({:.2}m). Sugestao: Aumentar `cor_scale` ou `squash_impulse_boost` em `BallCondition`.",
                peak_rebound_2m, h1_min
            ));
        } else {
            suggestions.push(format!(
                "Rebote FIFA 2m ({:.3}m) acima da norma ({:.2}m). Sugestao: Reduzir `cor_scale` em `BallCondition`.",
                peak_rebound_2m, h1_max
            ));
        }
    }

    let (tc_nominal, tc_min, tc_max) = match profile.category {
        BallCategory::FootballField => (9.5, 8.0, 11.5),
        BallCategory::Futsal => (11.0, 8.5, 13.5),
        BallCategory::Basketball => (11.5, 9.5, 13.5),
        BallCategory::TableTennis => (0.67, 0.50, 0.85),
        BallCategory::Golf => (0.50, 0.40, 0.65),
        BallCategory::Tennis => (5.50, 4.00, 7.00),
        BallCategory::Volleyball => (10.0, 8.5, 12.0),
        BallCategory::Baseball => (1.35, 0.90, 1.60),
        BallCategory::SuperBall => (3.30, 2.20, 4.50),
        BallCategory::LotteryDraw => (3.20, 2.40, 3.60), // Hertz 50..60 Shore A, tres relacoes dureza-modulo (F1)
    };
    let tc_ms = cond_2m.last_contact_duration * 1000.0;
    let tc_passed = tc_ms >= tc_min && tc_ms <= tc_max;
    let tc_err = ((tc_ms - tc_nominal) / tc_nominal).abs() * 100.0;
    metrics.push(CalibrationMetric {
        id: "fifa_2m_contact_time".into(),
        description: "Tempo de Contato Contínuo 2m".into(),
        target_nominal: tc_nominal,
        tolerance_min: tc_min,
        tolerance_max: tc_max,
        measured_value: tc_ms,
        unit: "ms".into(),
        passed: tc_passed,
        error_pct: tc_err,
        weight: 15.0,
    });

    let (comp_nominal, comp_min, comp_max) = match profile.category {
        BallCategory::FootballField => (1.85, 1.4, 2.4),
        BallCategory::Futsal => (1.30, 0.9, 1.8),
        BallCategory::Basketball => (1.65, 1.1, 2.2),
        BallCategory::TableTennis => (0.13, 0.08, 0.20),
        BallCategory::Golf => (0.10, 0.06, 0.18),
        BallCategory::Tennis => (1.05, 0.80, 1.60),
        BallCategory::Volleyball => (1.50, 1.10, 2.20),
        BallCategory::Baseball => (0.15, 0.08, 0.25),
        BallCategory::SuperBall => (0.52, 0.30, 0.65),
        BallCategory::LotteryDraw => (0.69, 0.52, 0.77), // Hertz 50..60 Shore A (F1)
    };
    let comp_cm = cond_2m.last_max_compression * 100.0;
    let comp_passed = comp_cm >= comp_min && comp_cm <= comp_max;
    let comp_err = ((comp_cm - comp_nominal) / comp_nominal).abs() * 100.0;
    metrics.push(CalibrationMetric {
        id: "fifa_2m_compression".into(),
        description: "Compressao Maxima na Queda 2m".into(),
        target_nominal: comp_nominal,
        tolerance_min: comp_min,
        tolerance_max: comp_max,
        measured_value: comp_cm,
        unit: "cm".into(),
        passed: comp_passed,
        error_pct: comp_err,
        weight: 10.0,
    });

    // ------------------------------------------------------------------------
    // TESTE 2: CÂMARA FRIA FIFA (5°C / Gay-Lussac)
    // ------------------------------------------------------------------------
    let impact_speed_2m = (2.0 * env.gravity.y.abs() * 2.00).sqrt();
    let mut cond_cold = BallCondition::from_profile(profile, 101);
    cond_cold.set_temperature(profile, 5.0);
    let e_cold = compute_effective_cor(profile, &cond_cold, &SURFACE_RIGID_CONCRETE, impact_speed_2m);
    let h_cold = 2.00 * e_cold * e_cold;
    let (h_cold_target, h_cold_min, h_cold_max, desc_cold) = match profile.category {
        BallCategory::FootballField => (1.30, 1.25, 1.42, "Rebote Camara Fria 5°C (Norma >= 1.25m)"),
        BallCategory::Futsal => (0.52, 0.46, 0.58, "Rebote Camara Fria 5°C (Norma Futsal >= 0.46m)"),
        BallCategory::Basketball => (1.08, 0.98, 1.20, "Rebote Camara Fria 5°C (Basquete >= 0.98m)"),
        BallCategory::TableTennis => (1.45, 1.35, 1.58, "Rebote Camara Fria 5°C (Ping-Pong Estavel)"),
        BallCategory::Golf => (1.40, 1.30, 1.46, "Rebote Camara Fria 5°C (Golfe Estavel)"),
        BallCategory::Tennis => (0.86, 0.78, 0.94, "Rebote Camara Fria 5°C (ITF Pressurizada)"),
        BallCategory::Volleyball => (1.02, 0.90, 1.15, "Rebote Camara Fria 5°C (Vôlei Pressurizado)"),
        BallCategory::Baseball => (0.71, 0.62, 0.80, "Rebote Camara Fria 5°C (Beisebol Solido Estavel)"),
        BallCategory::SuperBall => (1.51, 1.35, 1.65, "Rebote Camara Fria 5°C (Super Ball Solido Estavel)"),
        BallCategory::LotteryDraw => (1.28, 1.19, 1.42, "Rebote Camara Fria 5°C (Bola de Sorteio Solida: motor sem efeito termico)"),
    };
    let cold_passed = h_cold >= h_cold_min
        && h_cold <= h_cold_max
        && if profile.category == BallCategory::TableTennis
            || profile.category == BallCategory::Golf
            || profile.category == BallCategory::Baseball
            || profile.category == BallCategory::SuperBall
            || profile.category == BallCategory::LotteryDraw
        {
            true
        } else {
            h_cold < peak_rebound_2m
        };
    metrics.push(CalibrationMetric {
        id: "fifa_cold_5c_rebound".into(),
        description: desc_cold.into(),
        target_nominal: h_cold_target,
        tolerance_min: h_cold_min,
        tolerance_max: h_cold_max,
        measured_value: h_cold,
        unit: "m".into(),
        passed: cold_passed,
        error_pct: ((h_cold - h_cold_target) / h_cold_target).abs() * 100.0,
        weight: 10.0,
    });

    // ------------------------------------------------------------------------
    // TESTE 3: QUEDA ALTA 10.00 METROS (Amassamento Profundo + Ganho Aceleração)
    // ------------------------------------------------------------------------
    let mut kin_10m = BallKinematics::new(
        DVec3::new(0.0, 10.00 + profile.radius, 0.0),
        DVec3::ZERO,
        DVec3::ZERO,
    );
    let mut cond_10m = BallCondition::from_profile(profile, 102);
    let mut gpu_10m = BallGpuDeformation::default();

    let mut peak_rebound_10m: f64 = 0.0;
    for _ in 0..3200 {
        step_single_ball(
            profile,
            &mut kin_10m,
            &mut cond_10m,
            &mut gpu_10m,
            &concrete_plane,
            &env,
            dt,
            true,
        );
        if cond_10m.completed_bounce_count == 1 && !cond_10m.in_continuous_contact() {
            peak_rebound_10m = peak_rebound_10m.max(kin_10m.pos.y - profile.radius);
        }
    }

    let (h10_nominal, h10_min, h10_max, accel_min, accel_target, accel_max) = match profile.category {
        BallCategory::FootballField => (5.80, 5.0, 6.8, 220.0, 350.0, 850.0),
        BallCategory::Futsal => (2.70, 2.0, 3.6, 160.0, 280.0, 650.0),
        BallCategory::Basketball => (5.10, 4.2, 6.2, 190.0, 320.0, 750.0),
        BallCategory::TableTennis => (2.00, 1.70, 2.30, 1200.0, 2200.0, 3500.0),
        BallCategory::Golf => (6.00, 4.80, 6.60, 5000.0, 9500.0, 14000.0),
        BallCategory::Tennis => (5.30, 4.00, 6.00, 800.0, 1600.0, 2500.0),
        BallCategory::Volleyball => (4.60, 3.60, 5.60, 220.0, 420.0, 750.0),
        BallCategory::Baseball => (3.35, 2.60, 4.20, 800.0, 2400.0, 3500.0),
        BallCategory::SuperBall => (6.80, 5.50, 7.80, 700.0, 1800.0, 3500.0),
        BallCategory::LotteryDraw => (5.30, 4.40, 6.00, 1000.0, 1900.0, 3200.0), // F1: COR ~0.73 a 14 m/s; pico ~1240 N (~1900 g)
    };
    let h10_passed = peak_rebound_10m >= h10_min && peak_rebound_10m <= h10_max;
    metrics.push(CalibrationMetric {
        id: "high_drop_10m_rebound".into(),
        description: "Rebote em Queda Alta 10m".into(),
        target_nominal: h10_nominal,
        tolerance_min: h10_min,
        tolerance_max: h10_max,
        measured_value: peak_rebound_10m,
        unit: "m".into(),
        passed: h10_passed,
        error_pct: ((peak_rebound_10m - h10_nominal) / h10_nominal).abs() * 100.0,
        weight: 15.0,
    });

    let accel_10m_passed = cond_10m.last_peak_accel_g >= accel_min;
    metrics.push(CalibrationMetric {
        id: "high_drop_10m_peak_accel".into(),
        description: "Pico de Aceleracao na Volta (10m)".into(),
        target_nominal: accel_target,
        tolerance_min: accel_min,
        tolerance_max: accel_max,
        measured_value: cond_10m.last_peak_accel_g,
        unit: "G".into(),
        passed: accel_10m_passed,
        error_pct: ((cond_10m.last_peak_accel_g - accel_target) / accel_target).abs() * 100.0,
        weight: 10.0,
    });

    // ------------------------------------------------------------------------
    // TESTE 4: COBRANÇA DE FALTA CURVA 22 METROS (Efeito Magnus)
    // ------------------------------------------------------------------------
    let angle = 14.0_f64.to_radians();
    let v0 = 27.0;
    let mut kin_curve = BallKinematics::new(
        DVec3::new(0.0, profile.radius, 0.0),
        DVec3::new(0.0, v0 * angle.sin(), v0 * angle.cos()),
        DVec3::new(-15.0, 65.0, 0.0),
    );
    let mut cond_curve = BallCondition::from_profile(profile, 103);
    let mut gpu_curve = BallGpuDeformation::default();

    let mut steps = 0;
    while kin_curve.pos.z < 22.0 && steps < 2500 {
        step_single_ball(
            profile,
            &mut kin_curve,
            &mut cond_curve,
            &mut gpu_curve,
            &turf_plane,
            &env,
            dt,
            true,
        );
        steps += 1;
    }
    let curve_x = kin_curve.pos.x;
    let (curve_nominal, curve_min, curve_max) = match profile.category {
        BallCategory::FootballField => (2.80, 1.80, 4.20),
        BallCategory::Futsal => (1.90, 1.00, 3.00),
        BallCategory::Basketball => (1.75, 0.80, 2.80),
        BallCategory::TableTennis => (3.50, 2.00, 5.00),
        BallCategory::Golf => (0.36, 0.25, 0.55),
        BallCategory::Tennis => (0.75, 0.45, 1.15),
        BallCategory::Volleyball => (1.85, 1.10, 2.80),
        BallCategory::Baseball => (0.55, 0.40, 1.20),
        BallCategory::SuperBall => (0.42, 0.25, 0.70),
        BallCategory::LotteryDraw => (0.34, 0.20, 0.57), // Alvo derivado do proprio modelo (Magnus igual a Super Ball, hipotese F1); sem medicao
    };
    let curve_passed = curve_x >= curve_min && curve_x <= curve_max;
    metrics.push(CalibrationMetric {
        id: "magnus_curve_22m".into(),
        description: "Desvio Lateral Curva Magnus a 22m".into(),
        target_nominal: curve_nominal,
        tolerance_min: curve_min,
        tolerance_max: curve_max,
        measured_value: curve_x,
        unit: "m".into(),
        passed: curve_passed,
        error_pct: ((curve_x - curve_nominal) / curve_nominal).abs() * 100.0,
        weight: 15.0,
    });

    // ------------------------------------------------------------------------
    // TESTE 5: DISTÂNCIA DE PARADA NO PISO (10 m/s passe)
    // ------------------------------------------------------------------------
    let mut kin_roll = BallKinematics::new(
        DVec3::new(0.0, profile.radius, 0.0),
        DVec3::new(0.0, 0.0, 10.0),
        DVec3::ZERO,
    );
    kin_roll.is_grounded = true;
    kin_roll.ground_normal = DVec3::Y;
    let mut cond_roll = BallCondition::from_profile(profile, 104);
    let mut gpu_roll = BallGpuDeformation::default();

    let roll_plane = match profile.category {
        BallCategory::FootballField => &turf_plane,
        BallCategory::Futsal
        | BallCategory::Basketball
        | BallCategory::TableTennis
        | BallCategory::Golf
        | BallCategory::Tennis
        | BallCategory::Volleyball
        | BallCategory::Baseball
        | BallCategory::SuperBall
        | BallCategory::LotteryDraw => &concrete_plane,
    };

    let mut roll_steps = 0;
    while !kin_roll.is_sleeping && roll_steps < 20_000 {
        step_single_ball(
            profile,
            &mut kin_roll,
            &mut cond_roll,
            &mut gpu_roll,
            roll_plane,
            &env,
            dt,
            true,
        );
        roll_steps += 1;
    }
    let stop_dist = kin_roll.pos.z;
    let (roll_nominal, roll_min, roll_max, desc_roll) = match profile.category {
        BallCategory::FootballField => (27.0, 23.0, 32.0, "Distancia Parada Grama Passe 10m/s"),
        BallCategory::Futsal => (29.0, 22.0, 36.0, "Distancia Parada Passe 10m/s"),
        BallCategory::Basketball => (34.0, 25.0, 42.0, "Distancia Parada Parquet Passe 10m/s"),
        BallCategory::TableTennis => (23.0, 18.0, 28.0, "Distancia Parada Mesa Passe 10m/s (c/ Arrasto)"),
        BallCategory::Golf => (95.0, 75.0, 115.0, "Distancia Parada Concreto Passe 10m/s"),
        BallCategory::Tennis => (44.0, 32.0, 56.0, "Distancia Parada Hard Court Passe 10m/s (c/ Feltro)"),
        BallCategory::Volleyball => (36.0, 26.0, 46.0, "Distancia Parada Taraflex Passe 10m/s"),
        BallCategory::Baseball => (58.0, 42.0, 75.0, "Distancia Parada Solo Rigido Passe 10m/s"),
        BallCategory::SuperBall => (75.0, 50.0, 110.0, "Distancia Parada Solo Rigido Passe 10m/s"),
        BallCategory::LotteryDraw => (98.0, 80.0, 120.0, "Distancia Parada Solo Rigido Passe 10m/s (alvo derivado do modelo, C_rr 0,0026..0,0035)"),
    };
    let roll_passed = stop_dist >= roll_min && stop_dist <= roll_max;
    metrics.push(CalibrationMetric {
        id: "turf_stopping_distance".into(),
        description: desc_roll.into(),
        target_nominal: roll_nominal,
        tolerance_min: roll_min,
        tolerance_max: roll_max,
        measured_value: stop_dist,
        unit: "m".into(),
        passed: roll_passed,
        error_pct: ((stop_dist - roll_nominal) / roll_nominal).abs() * 100.0,
        weight: 10.0,
    });

    // Cálculo do score consolidado ponderado
    let total_weight: f64 = metrics.iter().map(|m| m.weight).sum();
    let mut weighted_score_sum = 0.0;
    let mut passed_count = 0;

    for m in &metrics {
        if m.passed {
            passed_count += 1;
            let score_metric = (100.0 - m.error_pct * 0.8).clamp(80.0, 100.0);
            weighted_score_sum += score_metric * m.weight;
        } else {
            let score_metric = (100.0 - m.error_pct * 1.5).clamp(0.0, 75.0);
            weighted_score_sum += score_metric * m.weight;
        }
    }

    let overall_score = weighted_score_sum / total_weight.max(1.0);
    let status = if passed_count == metrics.len() && overall_score >= 90.0 {
        "CALIBRATED_FIFA_PASS".to_string()
    } else {
        "CALIBRATION_NEEDED".to_string()
    };

    AiCalibrationReport {
        ball_name: profile.name.to_string(),
        timestamp: "latest".into(),
        metrics,
        overall_score_pct: overall_score,
        total_tests: 8,
        passed_tests: passed_count,
        status,
        suggestions_for_ai: suggestions,
    }
}
