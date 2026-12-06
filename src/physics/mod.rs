//! Física do app: o núcleo vem do crate `nucleo_bolas` (ADR-008) e é reexportado aqui, então
//! `crate::physics::globe` e os outros caminhos continuam valendo. Ficam no app só os módulos
//! que dependem da plataforma: a biomecânica (MuJoCo) e as ferramentas que gravam arquivo.

pub use nucleo_bolas::*;

pub mod ai_calibration;
pub mod biomecanica;
pub mod telemetry;

#[cfg(test)]
mod tests {
    use super::ai_calibration::*;
    use super::math::*;
    use super::profile::*;
    use super::solver::*;

    /// 1. TESTE FIFA QUALITY PRO: Queda livre de 2.00m a 0.90 bar e 20°C + Variação de Pressão e Temperatura (5°C)
    #[test]
    fn test_fifa_vertical_drop_and_thermo_pneumatics() {
        let profile = &CANONICAL_FOOTBALL;
        let drop_height: f64 = 2.00; // 2.00 m medidos da base da bola (centro em 2.00 + R)
        let g: f64 = 9.80665;
        let impact_speed = (2.0 * g * drop_height).sqrt(); // 6.263 m/s

        // A) Condição Nominal FIFA (0.90 bar, 20°C): rebote deve ficar entre 1.35m e 1.55m
        let cond_nom = BallCondition::from_profile(profile, 1);
        let e_nom = compute_effective_cor(profile, &cond_nom, &SURFACE_RIGID_CONCRETE, impact_speed);
        let h_rebound_nom = drop_height * e_nom * e_nom;
        assert!(
            h_rebound_nom >= 1.35 && h_rebound_nom <= 1.55,
            "Rebote FIFA a 20°C / 0.9 bar fora da norma (1.35..1.55m): {:.4} m (e = {:.4})",
            h_rebound_nom,
            e_nom
        );

        // B) Câmara fria FIFA a 5°C (Lei de Gay-Lussac reduz pressão interna + endurece PU):
        // Norma FIFA exige rebote >= 1.25m a 5°C
        let mut cond_cold = BallCondition::from_profile(profile, 1);
        cond_cold.set_temperature(profile, 5.0);
        assert!(
            cond_cold.gauge_pressure_bar < 0.90 && cond_cold.gauge_pressure_bar > 0.78,
            "Pressão a 5°C incorreta: {:.4} bar",
            cond_cold.gauge_pressure_bar
        );
        let e_cold =
            compute_effective_cor(profile, &cond_cold, &SURFACE_RIGID_CONCRETE, impact_speed);
        let h_rebound_cold = drop_height * e_cold * e_cold;
        assert!(
            h_rebound_cold >= 1.25 && h_rebound_cold < h_rebound_nom,
            "Rebote FIFA a 5°C inválido: {:.4} m",
            h_rebound_cold
        );

        // C) Simulação dinâmica real com Contato Contínuo Viscoelástico (quique de 2.00m vs 10.00m)
        let env = FluidEnvironment::default();
        let planes = CollisionPlane::flat_ground(SURFACE_RIGID_CONCRETE);
        let dt = 0.001;

        let mut kin_2m = BallKinematics::new(DVec3::new(0.0, 2.00 + profile.radius, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond_2m = BallCondition::from_profile(profile, 1);
        let mut gpu_2m = BallGpuDeformation::default();
        let mut peak_rebound_2m = 0.0_f64;

        for _ in 0..1600 {
            step_single_ball(profile, &mut kin_2m, &mut cond_2m, &mut gpu_2m, &planes, &env, dt, true);
            if cond_2m.completed_bounce_count == 1 && !cond_2m.in_continuous_contact() {
                peak_rebound_2m = peak_rebound_2m.max(kin_2m.pos.y - profile.radius);
            }
        }
        assert!(
            peak_rebound_2m >= 1.32 && peak_rebound_2m <= 1.56,
            "Rebote contínuo dinâmico FIFA 2m fora da norma (1.32..1.56m): {:.4} m (v_sai = {:.2} m/s, comp = {:.2} cm)",
            peak_rebound_2m,
            cond_2m.last_rebound_speed,
            cond_2m.last_max_compression * 100.0
        );

        // Queda mais alta (10.0m): amassa mais -> ganha muito mais aceleração e impulso na volta!
        let mut kin_10m = BallKinematics::new(DVec3::new(0.0, 10.00 + profile.radius, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond_10m = BallCondition::from_profile(profile, 1);
        let mut gpu_10m = BallGpuDeformation::default();
        let mut peak_rebound_10m = 0.0_f64;

        for _ in 0..3200 {
            step_single_ball(profile, &mut kin_10m, &mut cond_10m, &mut gpu_10m, &planes, &env, dt, true);
            if cond_10m.completed_bounce_count == 1 && !cond_10m.in_continuous_contact() {
                peak_rebound_10m = peak_rebound_10m.max(kin_10m.pos.y - profile.radius);
            }
        }
        assert!(
            cond_10m.last_max_compression > cond_2m.last_max_compression * 1.5,
            "Queda de 10m deve amassar mais que 2m!"
        );
        assert!(
            cond_10m.last_peak_accel_g > cond_2m.last_peak_accel_g * 2.0,
            "Maior amassamento deve gerar maior pico de aceleração na volta ({:.1} G vs {:.1} G)",
            cond_10m.last_peak_accel_g,
            cond_2m.last_peak_accel_g
        );
        assert!(
            peak_rebound_10m > 5.0,
            "Rebote contínuo de 10m deve subir acima de 5.0m, obtido {:.2} m",
            peak_rebound_10m
        );
    }

    /// 2. TESTE DE TÚNEL DE VENTO: Crise de Arrasto (Drag Crisis) e Efeito Magnus c/ Filtragem de Gyrospin
    #[test]
    fn test_football_drag_crisis_and_magnus_gyrospin_filter() {
        let profile = &CANONICAL_FOOTBALL;
        let env = FluidEnvironment::default();
        let mut cond = BallCondition::from_profile(profile, 42);

        // Velocidade baixa subcrítica (6 m/s) vs Crise de Arrasto (12.5 m/s) vs Chute Forte (28 m/s)
        let kin_slow = BallKinematics::new(DVec3::new(0.0, 1.5, 0.0), DVec3::new(0.0, 0.0, 6.0), DVec3::ZERO);
        let kin_crisis = BallKinematics::new(DVec3::new(0.0, 1.5, 0.0), DVec3::new(0.0, 0.0, 12.5), DVec3::ZERO);
        let kin_fast = BallKinematics::new(DVec3::new(0.0, 1.5, 0.0), DVec3::new(0.0, 0.0, 28.0), DVec3::ZERO);

        let aero_slow = evaluate_aerodynamics(profile, &kin_slow, &mut cond, &env, 0.001);
        let aero_crisis = evaluate_aerodynamics(profile, &kin_crisis, &mut cond, &env, 0.001);
        let aero_fast = evaluate_aerodynamics(profile, &kin_fast, &mut cond, &env, 0.001);

        assert!(aero_slow.cd > 0.44, "Cd subcrítico esperado > 0.44, obtido {:.3}", aero_slow.cd);
        assert!(aero_crisis.cd < 0.18, "Cd na crise de arrasto esperado < 0.18, obtido {:.3}", aero_crisis.cd);
        assert!(
            aero_fast.cd >= 0.20 && aero_fast.cd <= 0.23,
            "Cd supercrítico esperado ~0.21, obtido {:.3}",
            aero_fast.cd
        );

        // Verifica que Gyrospin puro (omega paralelo a v) gera ZERO força Magnus!
        let kin_gyro = BallKinematics::new(
            DVec3::new(0.0, 1.5, 0.0),
            DVec3::new(0.0, 0.0, 25.0),
            DVec3::new(0.0, 0.0, 80.0), // Giro 100% paralelo à velocidade!
        );
        let aero_gyro = evaluate_aerodynamics(profile, &kin_gyro, &mut cond, &env, 0.001);
        assert!(
            aero_gyro.magnus_force.length() < 1e-9,
            "Gyrospin puro não deve gerar força Magnus!"
        );
    }

    /// 3. TESTE DE VOO COMPLETO: Cobrança de Falta Curva (Sidespin 60 rad/s) vs. Knuckleball ("Folha Seca")
    #[test]
    fn test_free_kick_trajectory_and_knuckleball_wake() {
        let profile = &CANONICAL_FOOTBALL;
        let env = FluidEnvironment::default();
        let planes = CollisionPlane::flat_ground(SURFACE_NATURAL_TURF);
        let dt = 0.001; // 1 kHz

        // A) Chute colocado com curva (v0 = 27 m/s, angulo vertical 14°, sidespin omega_y = 65 rad/s ~ 10.3 rev/s)
        let angle = 14.0_f64.to_radians();
        let v0 = 27.0;
        let mut kin_curve = BallKinematics::new(
            DVec3::new(0.0, 0.11, 0.0),
            DVec3::new(0.0, v0 * angle.sin(), v0 * angle.cos()),
            DVec3::new(-15.0, 65.0, 0.0), // Topspin leve + forte Sidespin
        );
        let mut cond_curve = BallCondition::from_profile(profile, 7);
        let mut gpu_curve = BallGpuDeformation::default();

        // Simula até cruzar a linha do gol a Z = 22.0 metros
        let mut steps = 0;
        while kin_curve.pos.z < 22.0 && steps < 2500 {
            step_single_ball(profile, &mut kin_curve, &mut cond_curve, &mut gpu_curve, &planes, &env, dt, true);
            steps += 1;
        }

        assert!(kin_curve.pos.z >= 22.0, "A bola não chegou a 22m!");
        // Com omega_y positivo e v_z positivo, omega x v aponta na direção +X (desvio lateral expressivo > 1.8m!)
        assert!(
            kin_curve.pos.x > 1.8 && kin_curve.pos.x < 4.5,
            "Desvio lateral Magnus a 22m fora do realista: {:.3} m",
            kin_curve.pos.x
        );

        // B) Chute Knuckleball ("Folha Seca": v0 = 22 m/s, omega = 0.5 rad/s quase zero)
        let mut kin_knuckle = BallKinematics::new(
            DVec3::new(0.0, 0.11, 0.0),
            DVec3::new(0.0, 22.0 * angle.sin(), 22.0 * angle.cos()),
            DVec3::new(0.0, 0.5, 0.0),
        );
        let mut cond_knuckle = BallCondition::from_profile(profile, 12345);
        let mut gpu_knuckle = BallGpuDeformation::default();

        let mut max_wake_force = 0.0_f64;
        for _ in 0..1000 {
            let aero = evaluate_aerodynamics(profile, &kin_knuckle, &mut cond_knuckle, &env, dt);
            max_wake_force = max_wake_force.max(aero.wake_force.length());
            step_single_ball(
                profile,
                &mut kin_knuckle,
                &mut cond_knuckle,
                &mut gpu_knuckle,
                &planes,
                &env,
                dt,
                true,
            );
        }
        assert!(
            max_wake_force > 0.35,
            "Knuckleball deveria ativar força de esteira transversal (BandpassCoefficient), mas max = {:.4} N",
            max_wake_force
        );
    }

    /// 4. TESTE BIOMECÂNICO DE CHUTE EXCÊNTRICO (Trivela + Rigidez do Tornozelo + Deformação Vertex Shader)
    #[test]
    fn test_biomechanical_kick_and_gpu_deformation() {
        let profile = &CANONICAL_FOOTBALL;

        // Compara chute com tornozelo travado (joint_stiffness = 0.95) vs tornozelo frouxo (0.10)
        let mut kin_locked = BallKinematics::new(DVec3::new(0.0, 0.11, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond_locked = BallCondition::from_profile(profile, 1);
        let mut gpu_locked = BallGpuDeformation::default();

        let striker_locked = ArticulatedStriker {
            contact_point_world: DVec3::new(0.045, 0.11, -0.100), // Batida excêntrica de trivela
            striker_normal_world: DVec3::new(0.0, 0.18, 0.9836).normalize_or_zero(),
            striker_velocity: DVec3::new(0.0, 3.5, 25.0),
            effective_mass_kg: 2.5,
            joint_stiffness: 0.95,
            anatomical_cor_factor: 1.0,
            surface_friction: 0.65,
            tangential_restitution: 0.35,
        };

        let (_, _, delta_max) = apply_articulated_strike(
            profile,
            &mut kin_locked,
            &mut cond_locked,
            &mut gpu_locked,
            &striker_locked,
        );

        let mut kin_loose = BallKinematics::new(DVec3::new(0.0, 0.11, 0.0), DVec3::ZERO, DVec3::ZERO);
        let mut cond_loose = BallCondition::from_profile(profile, 1);
        let mut gpu_loose = BallGpuDeformation::default();
        let striker_loose = ArticulatedStriker {
            joint_stiffness: 0.10,
            ..striker_locked
        };
        apply_articulated_strike(
            profile,
            &mut kin_loose,
            &mut cond_loose,
            &mut gpu_loose,
            &striker_loose,
        );

        assert!(
            kin_locked.vel.length() > kin_loose.vel.length() * 1.15,
            "Tornozelo travado ({:.2} m/s) deve chutar mais forte que tornozelo frouxo ({:.2} m/s)",
            kin_locked.vel.length(),
            kin_loose.vel.length()
        );
        assert!(
            delta_max > 0.015 && delta_max <= profile.max_visual_compression,
            "Deformação estrutural no chute deve ser entre 1.5cm e 3.8cm: {:.4} m",
            delta_max
        );
        assert_eq!(gpu_locked.active_count, 1, "Plano de contato deve ser registrado para o Vertex Shader!");
    }

    /// 5. TESTE DE TRANSIÇÃO SLIP-TO-ROLL E PARADA NA GRAMA NATURAL FIFA
    #[test]
    fn test_slip_to_roll_and_turf_stopping_distance() {
        let profile = &CANONICAL_FOOTBALL;
        let env = FluidEnvironment::default();
        let planes = CollisionPlane::flat_ground(SURFACE_NATURAL_TURF);
        let dt = 0.001;

        // Passe rasteiro lançado a 10 m/s sem giro inicial (100% deslizando no t=0)
        let mut kin = BallKinematics::new(
            DVec3::new(0.0, profile.radius, 0.0),
            DVec3::new(0.0, 0.0, 10.0),
            DVec3::ZERO,
        );
        kin.is_grounded = true;
        kin.ground_normal = DVec3::Y;

        let mut cond = BallCondition::from_profile(profile, 99);
        let mut gpu = BallGpuDeformation::default();

        // Para alpha = 0.615, a velocidade na transição para rolamento puro é v_roll = v0 / (1 + alpha)
        // Com v0 = 10 m/s, v_roll teórico (desprezando C_rr durante os ~0.6s de slip) é ~6.19 m/s
        let mut reached_pure_roll = false;
        let mut v_at_roll_sync = 0.0;
        let mut steps = 0;

        while !kin.is_sleeping && steps < 20_000 {
            step_single_ball(profile, &mut kin, &mut cond, &mut gpu, &planes, &env, dt, true);
            steps += 1;

            let v_slip = (kin.vel.z - kin.omega.x * profile.radius).abs();
            if !reached_pure_roll && v_slip < 1e-3 && kin.vel.z > 0.5 {
                reached_pure_roll = true;
                v_at_roll_sync = kin.vel.z;
            }
        }

        assert!(reached_pure_roll, "A bola nunca sincronizou em rolamento puro!");
        assert!(
            v_at_roll_sync > 5.5 && v_at_roll_sync < 6.4,
            "Velocidade ao sincronizar Slip->Roll incorreta: {:.3} m/s",
            v_at_roll_sync
        );
        assert!(kin.is_sleeping, "A bola deveria parar e entrar em sleep na grama!");
        assert!(
            kin.pos.z > 22.0 && kin.pos.z < 32.0,
            "Distância total de parada na grama natural para passe de 10 m/s fora da faixa esperada: {:.2} m",
            kin.pos.z
        );
    }

    /// 6. TESTE DA SUÍTE DE CALIBRAÇÃO E TELEMETRIA PARA IA
    #[test]
    fn test_ai_calibration_headless_suite() {
        let profile = &CANONICAL_FOOTBALL;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 88.0,
            "Score geral de calibração para IA deve ser >= 88%, obtido {:.1}%",
            report.overall_score_pct
        );
        assert!(
            report.passed_tests >= 6,
            "Pelo menos 6 métricas fundamentais devem passar, obtido {}/{}",
            report.passed_tests,
            report.total_tests
        );
        let json = report.to_json();
        assert!(json.contains("fifa_2m_rebound"), "JSON deve conter métrica FIFA!");
    }

    /// 7. TESTE NORMATIVO FIFA QUALITY PRO FUTSAL (Rebote 55..65cm de 2.0m, R=10.03cm, M=420g)
    #[test]
    fn test_futsal_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_FUTSAL;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Futsal deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 0.55 && m_rebound.measured_value <= 0.65,
            "Rebote da bola de Futsal deve ficar entre 0.55m e 0.65m de 2.0m: {:.4} m",
            m_rebound.measured_value
        );
    }

    /// 8. TESTE NORMATIVO FIBA / NBA BASQUETE (Rebote 1.05..1.25m de 2.0m, R=12.0cm, M=600g, tc ~ 11.5ms)
    #[test]
    fn test_basketball_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_BASKETBALL;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Basquete deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 1.05 && m_rebound.measured_value <= 1.25,
            "Rebote da bola de Basquete deve ficar entre 1.05m e 1.25m em queda de 2.0m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.600);
        assert_eq!(profile.radius, 0.120);
    }

    /// 9. TESTE NORMATIVO ITTF T3 TÊNIS DE MESA / PING-PONG (Rebote 1.35..1.58m de 2.0m, R=2.0cm, M=2.7g, tc ~ 0.67ms)
    #[test]
    fn test_table_tennis_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_TABLE_TENNIS;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Ping-Pong deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 0.95 && m_rebound.measured_value <= 1.20,
            "Rebote da bola de Tênis de Mesa em queda de 2.0m c/ arrasto deve ficar entre 0.95m e 1.20m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.00270);
        assert_eq!(profile.radius, 0.0200);
    }

    /// 10. TESTE NORMATIVO USGA / THE R&A GOLFE (Rebote 1.30..1.45m de 2.0m, R=2.135cm, M=45.6g, tc ~ 0.50ms)
    #[test]
    fn test_golf_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_GOLF;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Golfe deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 1.30 && m_rebound.measured_value <= 1.45,
            "Rebote da bola de Golfe em queda de 2.0m deve ficar entre 1.30m e 1.45m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.04560);
        assert_eq!(profile.radius, 0.02135);
    }

    /// 11. TESTE NORMATIVO ITF TÊNIS DE CAMPO (Rebote 0.98..1.18m de 2.0m, R=3.35cm, M=57.7g, tc ~ 5.5ms)
    #[test]
    fn test_tennis_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_TENNIS;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Tênis deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 0.98 && m_rebound.measured_value <= 1.18,
            "Rebote da bola de Tênis em queda de 2.0m deve ficar entre 0.98m e 1.18m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.05770);
        assert_eq!(profile.radius, 0.03350);
    }

    /// 12. TESTE NORMATIVO FIVB VÔLEI INDOOR (Rebote 1.00..1.25m de 2.0m, R=10.5cm, M=270g, tc ~ 10.0ms)
    #[test]
    fn test_volleyball_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_VOLLEYBALL;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Vôlei deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 1.00 && m_rebound.measured_value <= 1.25,
            "Rebote da bola de Vôlei em queda de 2.0m deve ficar entre 1.00m e 1.25m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.270);
        assert_eq!(profile.radius, 0.1050);
    }

    /// 13. TESTE NORMATIVO BEISEBOL MLB/NCAA/WBSC (Rebote 0.62..0.80m de 2.0m, R=3.64cm, M=145g, tc ~ 1.1ms)
    #[test]
    fn test_baseball_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_BASEBALL;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Beisebol deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 0.62 && m_rebound.measured_value <= 0.80,
            "Rebote da bola de Beisebol em queda de 2.0m deve ficar entre 0.62m e 0.80m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.145);
        assert_eq!(profile.radius, 0.0364);
    }

    /// 14. TESTE NORMATIVO SUPER BALL OFICIAL (Rebote 1.40..1.65m de 2.0m, R=2.35cm, M=49.5g, tc ~ 3.3ms)
    #[test]
    fn test_superball_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_SUPERBALL;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para Super Ball deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 1.40 && m_rebound.measured_value <= 1.65,
            "Rebote da Super Ball em queda de 2.0m deve ficar entre 1.40m e 1.65m: {:.4} m",
            m_rebound.measured_value
        );
        assert_eq!(profile.mass, 0.0495);
        assert_eq!(profile.radius, 0.0235);
    }

    /// 15. TESTE DA BOLA DE SORTEIO (sem norma de federação; alvos sintetizados na F1, TASK-RF-024):
    /// rebote de 1.19..1.42 m na queda de 2.0 m, contato de 2.4..3.6 ms, R = 25 mm, M = 66 g.
    #[test]
    fn test_lottery_draw_normative_drop_and_ai_suite() {
        let profile = &CANONICAL_LOTTERY_DRAW;
        let report = run_ai_calibration_suite(profile);
        report.print_ai_summary();
        assert!(
            report.overall_score_pct >= 85.0,
            "Score geral de calibração para a bola de sorteio deve ser >= 85%, obtido {:.1}%",
            report.overall_score_pct
        );
        let m_rebound = report.metrics.iter().find(|m| m.id == "fifa_2m_rebound").unwrap();
        assert!(
            m_rebound.measured_value >= 1.19 && m_rebound.measured_value <= 1.42,
            "Rebote da bola de sorteio em queda de 2.0m deve ficar entre 1.19m e 1.42m: {:.4} m",
            m_rebound.measured_value
        );
        let m_contact = report.metrics.iter().find(|m| m.id == "fifa_2m_contact_time").unwrap();
        assert!(
            m_contact.measured_value >= 2.4 && m_contact.measured_value <= 3.6,
            "Tempo de contato da bola de sorteio na queda de 2.0m deve ficar entre 2.4 e 3.6 ms: {:.3} ms",
            m_contact.measured_value
        );
        assert_eq!(profile.mass, 0.066);
        assert_eq!(profile.radius, 0.025);
        assert!(matches!(profile.pneumatic, PneumaticModel::NonPressurized));
    }
}


