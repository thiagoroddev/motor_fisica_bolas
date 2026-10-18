use std::fs::{create_dir_all, File, OpenOptions};
use std::io::Write;

use super::interactor::BallLaunchConfig;
use super::solver::BallCondition;

/// Registro estruturado de um impacto/quique no solo ou parede
#[derive(Debug, Clone)]
pub struct ImpactTelemetry {
    pub bounce_index: u32,
    pub time_s: f64,
    pub v_impact_normal: f64,
    pub v_rebound_normal: f64,
    pub v_impact_tangent: f64,
    pub v_rebound_tangent: f64,
    pub cor_measured: f64,
    pub cor_theoretical: f64,
    pub cor_error_pct: f64,
    pub max_compression_cm: f64,
    pub peak_accel_g: f64,
    pub normal_impulse_ns: f64,
    pub contact_duration_ms: f64,
    pub surface_name: String,
    pub continuous_mode: bool,
    pub squash_boost: f64,
    pub pressure_bar: f64,
}

impl ImpactTelemetry {
    pub fn to_json(&self) -> String {
        format!(
            "{{\n\
               \"bounce_index\": {},\n\
               \"time_s\": {:.4},\n\
               \"v_impact_normal_m_s\": {:.3},\n\
               \"v_rebound_normal_m_s\": {:.3},\n\
               \"v_impact_tangent_m_s\": {:.3},\n\
               \"v_rebound_tangent_m_s\": {:.3},\n\
               \"cor_measured\": {:.4},\n\
               \"cor_theoretical\": {:.4},\n\
               \"cor_error_pct\": {:.2},\n\
               \"max_compression_cm\": {:.3},\n\
               \"peak_accel_g\": {:.1},\n\
               \"normal_impulse_ns\": {:.3},\n\
               \"contact_duration_ms\": {:.2},\n\
               \"surface\": \"{}\",\n\
               \"continuous_mode\": {},\n\
               \"squash_boost\": {:.2},\n\
               \"pressure_bar\": {:.2}\n\
             }}",
            self.bounce_index,
            self.time_s,
            self.v_impact_normal,
            self.v_rebound_normal,
            self.v_impact_tangent,
            self.v_rebound_tangent,
            self.cor_measured,
            self.cor_theoretical,
            self.cor_error_pct,
            self.max_compression_cm,
            self.peak_accel_g,
            self.normal_impulse_ns,
            self.contact_duration_ms,
            self.surface_name,
            self.continuous_mode,
            self.squash_boost,
            self.pressure_bar
        )
    }

    pub fn to_csv_row(&self) -> String {
        format!(
            "{},{:.4},{:.3},{:.3},{:.4},{:.4},{:.3},{:.1},{:.3},{:.2},\"{}\",{},{:.2},{:.2}\n",
            self.bounce_index,
            self.time_s,
            self.v_impact_normal,
            self.v_rebound_normal,
            self.cor_measured,
            self.cor_theoretical,
            self.max_compression_cm,
            self.peak_accel_g,
            self.normal_impulse_ns,
            self.contact_duration_ms,
            self.surface_name,
            self.continuous_mode,
            self.squash_boost,
            self.pressure_bar
        )
    }

    pub fn print_ai_log(&self) {
        println!(
            "[AI_TELEMETRY:IMPACT] bounce={} t={:.3}s v_imp={:.2}m/s v_sai={:.2}m/s COR={:.3} (theo={:.3}) comp={:.2}cm accel={:.0}G dur={:.2}ms Jn={:.2}Ns surf=\"{}\"",
            self.bounce_index,
            self.time_s,
            self.v_impact_normal,
            self.v_rebound_normal,
            self.cor_measured,
            self.cor_theoretical,
            self.max_compression_cm,
            self.peak_accel_g,
            self.contact_duration_ms,
            self.normal_impulse_ns,
            self.surface_name
        );
    }
}

/// Registro estruturado do ápice (pico máximo de altura) de cada quique
#[derive(Debug, Clone)]
pub struct ApexTelemetry {
    pub bounce_index: u32,
    pub time_s: f64,
    pub apex_height_m: f64,
    pub theoretical_apex_m: f64,
    pub rebound_ratio: f64,
    pub fifa_target_min_m: f64,
    pub fifa_target_max_m: f64,
    pub fifa_pass: bool,
}

impl ApexTelemetry {
    pub fn to_json(&self) -> String {
        format!(
            "{{\n\
               \"bounce_index\": {},\n\
               \"time_s\": {:.4},\n\
               \"apex_height_m\": {:.4},\n\
               \"theoretical_apex_m\": {:.4},\n\
               \"rebound_ratio\": {:.4},\n\
               \"fifa_target_min_m\": {:.2},\n\
               \"fifa_target_max_m\": {:.2},\n\
               \"fifa_pass\": {}\n\
             }}",
            self.bounce_index,
            self.time_s,
            self.apex_height_m,
            self.theoretical_apex_m,
            self.rebound_ratio,
            self.fifa_target_min_m,
            self.fifa_target_max_m,
            self.fifa_pass
        )
    }

    pub fn print_ai_log(&self) {
        let pass_str = if self.fifa_pass { "PASS" } else { "FAIL/OUT_OF_NORM" };
        println!(
            "[AI_TELEMETRY:APEX] bounce={} t={:.3}s h_apex={:.3}m (theo={:.3}m, ratio={:.3}, fifa_norm=[{:.2}..{:.2}m] -> {})",
            self.bounce_index,
            self.time_s,
            self.apex_height_m,
            self.theoretical_apex_m,
            self.rebound_ratio,
            self.fifa_target_min_m,
            self.fifa_target_max_m,
            pass_str
        );
    }
}

/// Sessão completa de telemetria de um voo/queda
#[derive(Debug, Clone)]
pub struct RunTelemetrySession {
    pub ball_name: String,
    pub tool_mode: String,
    pub spawn_pos_m: [f64; 3],
    pub launch_speed_m_s: f64,
    pub launch_spin_rpm: [f64; 3],
    pub cor_scale: f64,
    pub high_speed_cor_loss: f64,
    pub drag_scale: f64,
    pub squash_boost: f64,
    pub pressure_bar: f64,
    pub continuous_mode: bool,
    pub impacts: Vec<ImpactTelemetry>,
    pub apexes: Vec<ApexTelemetry>,
    pub total_flight_time_s: f64,
    pub max_height_m: f64,
    pub max_speed_m_s: f64,
}

impl RunTelemetrySession {
    pub fn new(
        ball_name: &str,
        launch: &BallLaunchConfig,
        cond: &BallCondition,
        continuous_mode: bool,
    ) -> Self {
        Self {
            ball_name: ball_name.to_string(),
            tool_mode: launch.tool.name().to_string(),
            spawn_pos_m: [launch.spawn_pos.x, launch.spawn_pos.y, launch.spawn_pos.z],
            launch_speed_m_s: launch.speed_m_s,
            launch_spin_rpm: [
                launch.topspin_rpm,
                launch.sidespin_rpm,
                launch.gyrospin_rpm,
            ],
            cor_scale: cond.cor_scale,
            high_speed_cor_loss: cond.high_speed_cor_loss_scale,
            drag_scale: cond.drag_scale,
            squash_boost: cond.squash_impulse_boost,
            pressure_bar: cond.gauge_pressure_bar,
            continuous_mode,
            impacts: Vec::new(),
            apexes: Vec::new(),
            total_flight_time_s: 0.0,
            max_height_m: 0.0,
            max_speed_m_s: 0.0,
        }
    }

    pub fn print_launch_log(&self) {
        println!(
            "[AI_TELEMETRY:LAUNCH] ball=\"{}\" tool=\"{}\" pos=[{:.2}, {:.2}, {:.2}] v0={:.1}m/s w0_rpm=[{:.0}, {:.0}, {:.0}] p={:.2}bar cor_scale={:.2} squash_boost={:.2} continuous={}",
            self.ball_name,
            self.tool_mode,
            self.spawn_pos_m[0],
            self.spawn_pos_m[1],
            self.spawn_pos_m[2],
            self.launch_speed_m_s,
            self.launch_spin_rpm[0],
            self.launch_spin_rpm[1],
            self.launch_spin_rpm[2],
            self.pressure_bar,
            self.cor_scale,
            self.squash_boost,
            self.continuous_mode
        );
    }

    pub fn to_json(&self) -> String {
        let impacts_json: Vec<String> = self.impacts.iter().map(|i| i.to_json()).collect();
        let apexes_json: Vec<String> = self.apexes.iter().map(|a| a.to_json()).collect();

        format!(
            "{{\n\
               \"ball_name\": \"{}\",\n\
               \"tool_mode\": \"{}\",\n\
               \"spawn_pos_m\": [{:.3}, {:.3}, {:.3}],\n\
               \"launch_speed_m_s\": {:.2},\n\
               \"launch_spin_rpm\": [{:.1}, {:.1}, {:.1}],\n\
               \"cor_scale\": {:.3},\n\
               \"high_speed_cor_loss\": {:.3},\n\
               \"drag_scale\": {:.3},\n\
               \"squash_boost\": {:.3},\n\
               \"pressure_bar\": {:.3},\n\
               \"continuous_mode\": {},\n\
               \"total_flight_time_s\": {:.4},\n\
               \"max_height_m\": {:.4},\n\
               \"max_speed_m_s\": {:.3},\n\
               \"total_bounces\": {},\n\
               \"impacts\": [\n{}\n],\n\
               \"apexes\": [\n{}\n]\n\
             }}",
            self.ball_name,
            self.tool_mode,
            self.spawn_pos_m[0],
            self.spawn_pos_m[1],
            self.spawn_pos_m[2],
            self.launch_speed_m_s,
            self.launch_spin_rpm[0],
            self.launch_spin_rpm[1],
            self.launch_spin_rpm[2],
            self.cor_scale,
            self.high_speed_cor_loss,
            self.drag_scale,
            self.squash_boost,
            self.pressure_bar,
            self.continuous_mode,
            self.total_flight_time_s,
            self.max_height_m,
            self.max_speed_m_s,
            self.impacts.len(),
            impacts_json.join(",\n"),
            apexes_json.join(",\n")
        )
    }

    pub fn save_all_formats(&self, dir_path: &str) -> std::io::Result<()> {
        create_dir_all(dir_path)?;

        // 1. JSON Completo da última sessão
        let json_path = format!("{}/latest_run.json", dir_path);
        let mut file = File::create(&json_path)?;
        file.write_all(self.to_json().as_bytes())?;

        // 2. CSV tabular de impactos
        let csv_path = format!("{}/impacts_latest.csv", dir_path);
        let mut csv_file = File::create(&csv_path)?;
        csv_file.write_all(
            b"bounce_idx,time_s,v_imp,v_sai,cor_meas,cor_theo,comp_cm,accel_g,impulse_ns,dur_ms,surface,continuous,squash_boost,pressure_bar\n"
        )?;
        for impact in &self.impacts {
            csv_file.write_all(impact.to_csv_row().as_bytes())?;
        }

        // 3. JSON Lines contínuo de histórico da sessão
        let jsonl_path = format!("{}/session_history.jsonl", dir_path);
        let mut jsonl_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&jsonl_path)?;
        // Compact single-line summary
        let single_line = format!(
            "{{\"ball\":\"{}\",\"tool\":\"{}\",\"h0\":{:.2},\"v0\":{:.2},\"bounces\":{},\"h1\":{:.3},\"v_imp1\":{:.2},\"v_sai1\":{:.2},\"cor1\":{:.3},\"dur1_ms\":{:.2},\"comp1_cm\":{:.2},\"accel1_g\":{:.1},\"p\":{:.2},\"squash_boost\":{:.2},\"continuous\":{}}}\n",
            self.ball_name,
            self.tool_mode,
            self.spawn_pos_m[1],
            self.launch_speed_m_s,
            self.impacts.len(),
            self.apexes.first().map(|a| a.apex_height_m).unwrap_or(0.0),
            self.impacts.first().map(|i| i.v_impact_normal).unwrap_or(0.0),
            self.impacts.first().map(|i| i.v_rebound_normal).unwrap_or(0.0),
            self.impacts.first().map(|i| i.cor_measured).unwrap_or(0.0),
            self.impacts.first().map(|i| i.contact_duration_ms).unwrap_or(0.0),
            self.impacts.first().map(|i| i.max_compression_cm).unwrap_or(0.0),
            self.impacts.first().map(|i| i.peak_accel_g).unwrap_or(0.0),
            self.pressure_bar,
            self.squash_boost,
            self.continuous_mode
        );
        jsonl_file.write_all(single_line.as_bytes())?;

        println!(
            "[AI_TELEMETRY:EXPORT] Dados salvos com sucesso em \"{}\" (JSON, CSV e JSONL prontos para IA)",
            dir_path
        );
        Ok(())
    }
}
