use std::fs::{create_dir_all, File};
use std::io::Write;

use super::math::DVec3;
use super::profile::BallProfile;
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
        if cond_2m.completed_bounce_count == 1 && !cond_2m.in_continuous_contact {
            peak_rebound_2m = peak_rebound_2m.max(kin_2m.pos.y - profile.radius);
        }
    }

    let h1_nominal = 1.40;
    let h1_min = 1.35;
    let h1_max = 1.55;
    let h1_passed = peak_rebound_2m >= h1_min && peak_rebound_2m <= h1_max;
    let h1_err = ((peak_rebound_2m - h1_nominal) / h1_nominal).abs() * 100.0;
    metrics.push(CalibrationMetric {
        id: "fifa_2m_rebound".into(),
        description: "Rebote FIFA 2.00m (Norma 1.35..1.55m)".into(),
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
                "Rebote FIFA 2m ({:.3}m) abaixo da norma (1.35m). Sugestao: Aumentar `cor_scale` ou `squash_impulse_boost` em `BallCondition`.",
                peak_rebound_2m
            ));
        } else {
            suggestions.push(format!(
                "Rebote FIFA 2m ({:.3}m) acima da norma (1.55m). Sugestao: Reduzir `cor_scale` em `BallCondition`.",
                peak_rebound_2m
            ));
        }
    }

    let tc_nominal = 9.5;
    let tc_ms = cond_2m.last_contact_duration * 1000.0;
    let tc_passed = tc_ms >= 8.0 && tc_ms <= 11.5;
    let tc_err = ((tc_ms - tc_nominal) / tc_nominal).abs() * 100.0;
    metrics.push(CalibrationMetric {
        id: "fifa_2m_contact_time".into(),
        description: "Tempo de Contato Contínuo 2m".into(),
        target_nominal: tc_nominal,
        tolerance_min: 8.0,
        tolerance_max: 11.5,
        measured_value: tc_ms,
        unit: "ms".into(),
        passed: tc_passed,
        error_pct: tc_err,
        weight: 15.0,
    });

    let comp_nominal = 1.85;
    let comp_cm = cond_2m.last_max_compression * 100.0;
    let comp_passed = comp_cm >= 1.4 && comp_cm <= 2.4;
    let comp_err = ((comp_cm - comp_nominal) / comp_nominal).abs() * 100.0;
    metrics.push(CalibrationMetric {
        id: "fifa_2m_compression".into(),
        description: "Compressao Maxima na Queda 2m".into(),
        target_nominal: comp_nominal,
        tolerance_min: 1.4,
        tolerance_max: 2.4,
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
    let cold_passed = h_cold >= 1.25 && h_cold < peak_rebound_2m;
    metrics.push(CalibrationMetric {
        id: "fifa_cold_5c_rebound".into(),
        description: "Rebote Camara Fria 5°C (Norma >= 1.25m)".into(),
        target_nominal: 1.30,
        tolerance_min: 1.25,
        tolerance_max: 1.42,
        measured_value: h_cold,
        unit: "m".into(),
        passed: cold_passed,
        error_pct: ((h_cold - 1.30) / 1.30).abs() * 100.0,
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
        if cond_10m.completed_bounce_count == 1 && !cond_10m.in_continuous_contact {
            peak_rebound_10m = peak_rebound_10m.max(kin_10m.pos.y - profile.radius);
        }
    }

    let h10_nominal = 5.80;
    let h10_passed = peak_rebound_10m >= 5.0 && peak_rebound_10m <= 6.8;
    metrics.push(CalibrationMetric {
        id: "high_drop_10m_rebound".into(),
        description: "Rebote em Queda Alta 10m".into(),
        target_nominal: h10_nominal,
        tolerance_min: 5.0,
        tolerance_max: 6.8,
        measured_value: peak_rebound_10m,
        unit: "m".into(),
        passed: h10_passed,
        error_pct: ((peak_rebound_10m - h10_nominal) / h10_nominal).abs() * 100.0,
        weight: 15.0,
    });

    let accel_10m_passed = cond_10m.last_peak_accel_g >= 220.0;
    metrics.push(CalibrationMetric {
        id: "high_drop_10m_peak_accel".into(),
        description: "Pico de Aceleracao na Volta (10m)".into(),
        target_nominal: 350.0,
        tolerance_min: 220.0,
        tolerance_max: 600.0,
        measured_value: cond_10m.last_peak_accel_g,
        unit: "G".into(),
        passed: accel_10m_passed,
        error_pct: ((cond_10m.last_peak_accel_g - 350.0) / 350.0).abs() * 100.0,
        weight: 10.0,
    });

    // ------------------------------------------------------------------------
    // TESTE 4: COBRANÇA DE FALTA CURVA 22 METROS (Efeito Magnus)
    // ------------------------------------------------------------------------
    let angle = 14.0_f64.to_radians();
    let v0 = 27.0;
    let mut kin_curve = BallKinematics::new(
        DVec3::new(0.0, 0.11, 0.0),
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
    let curve_passed = curve_x >= 1.8 && curve_x <= 4.2;
    metrics.push(CalibrationMetric {
        id: "magnus_curve_22m".into(),
        description: "Desvio Lateral Curva Magnus a 22m".into(),
        target_nominal: 2.80,
        tolerance_min: 1.80,
        tolerance_max: 4.20,
        measured_value: curve_x,
        unit: "m".into(),
        passed: curve_passed,
        error_pct: ((curve_x - 2.80) / 2.80).abs() * 100.0,
        weight: 15.0,
    });

    // ------------------------------------------------------------------------
    // TESTE 5: DISTÂNCIA DE PARADA NO GRAMADO NATURAL (10 m/s passe)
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

    let mut roll_steps = 0;
    while !kin_roll.is_sleeping && roll_steps < 20_000 {
        step_single_ball(
            profile,
            &mut kin_roll,
            &mut cond_roll,
            &mut gpu_roll,
            &turf_plane,
            &env,
            dt,
            true,
        );
        roll_steps += 1;
    }
    let stop_dist = kin_roll.pos.z;
    let roll_passed = stop_dist >= 23.0 && stop_dist <= 32.0;
    metrics.push(CalibrationMetric {
        id: "turf_stopping_distance".into(),
        description: "Distancia Parada Grama Passe 10m/s".into(),
        target_nominal: 27.0,
        tolerance_min: 23.0,
        tolerance_max: 32.0,
        measured_value: stop_dist,
        unit: "m".into(),
        passed: roll_passed,
        error_pct: ((stop_dist - 27.0) / 27.0).abs() * 100.0,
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
