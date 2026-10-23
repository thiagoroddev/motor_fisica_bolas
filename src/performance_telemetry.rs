//! Telemetria de desempenho do app interativo, separada da telemetria física pura.

use std::{
    env,
    fs::{File, OpenOptions, create_dir_all},
    io::{BufWriter, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use bevy::{
    ecs::entity::Entities,
    prelude::*,
    render::{RenderApp, RenderStartup, renderer::RenderAdapterInfo},
    window::PrimaryWindow,
};

use crate::{ActiveBall, RoomSimulationState, physics::profile::ALL_BALL_PROFILES};

const SAMPLE_INTERVAL_SECONDS: f64 = 1.0;
const SUBSTEPS_PER_FIXED_UPDATE: u32 = 4;
const FIXED_HZ: f64 = 240.0;
const CONTACT_KIND: &str = "ball_floor_bounce_records";

#[derive(Resource, Clone)]
struct SharedGraphicsAdapter(Arc<Mutex<Option<String>>>);

#[derive(Resource)]
pub struct PerformanceTelemetry {
    file: BufWriter<File>,
    adapter: SharedGraphicsAdapter,
    adapter_recorded: Option<String>,
    physics_step_started: Option<Instant>,
    frame_times_ms: Vec<f64>,
    physics_times_ms: Vec<f64>,
    real_window_seconds: f64,
    real_session_seconds: f64,
    fixed_updates: u64,
    physics_substeps: u64,
    sample_index: u64,
    previous_floor_bounce_count: usize,
    write_error_reported: bool,
}

impl PerformanceTelemetry {
    fn write_line(&mut self, line: &str) {
        if self.write_error_reported {
            return;
        }

        if writeln!(self.file, "{line}")
            .and_then(|()| self.file.flush())
            .is_err()
        {
            eprintln!("[PERFORMANCE_TELEMETRY] Falha ao gravar amostra; a simulação continuará.");
            self.write_error_reported = true;
        }
    }

    pub fn record_substeps(&mut self, count: u32) {
        self.physics_substeps += u64::from(count);
    }
}

#[derive(Debug, PartialEq)]
struct WindowSummary {
    frames: usize,
    fps: f64,
    frame_mean_ms: f64,
    frame_p95_ms: f64,
    frame_max_ms: f64,
    physics_total_ms: f64,
    physics_mean_ms: f64,
    physics_max_ms: f64,
    physics_share_percent: f64,
    estimated_other_frame_ms: f64,
}

fn summarize_window(
    real_window_seconds: f64,
    frame_times_ms: &[f64],
    physics_times_ms: &[f64],
    fixed_updates: u64,
) -> Option<WindowSummary> {
    if !real_window_seconds.is_finite() || real_window_seconds <= 0.0 || frame_times_ms.is_empty() {
        return None;
    }

    let frame_mean_ms = frame_times_ms.iter().sum::<f64>() / frame_times_ms.len() as f64;
    let frame_max_ms = frame_times_ms.iter().copied().fold(0.0, f64::max);
    let frame_p95_ms = percentile_95(frame_times_ms);
    let physics_total_ms = physics_times_ms.iter().sum::<f64>();
    let physics_mean_ms = if fixed_updates == 0 {
        0.0
    } else {
        physics_total_ms / fixed_updates as f64
    };
    let physics_max_ms = physics_times_ms.iter().copied().fold(0.0, f64::max);
    let physics_share_percent = physics_total_ms / (real_window_seconds * 1000.0) * 100.0;
    let physics_per_frame_ms = physics_total_ms / frame_times_ms.len() as f64;

    Some(WindowSummary {
        frames: frame_times_ms.len(),
        fps: frame_times_ms.len() as f64 / real_window_seconds,
        frame_mean_ms,
        frame_p95_ms,
        frame_max_ms,
        physics_total_ms,
        physics_mean_ms,
        physics_max_ms,
        physics_share_percent,
        estimated_other_frame_ms: (frame_mean_ms - physics_per_frame_ms).max(0.0),
    })
}

fn percentile_95(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }

    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let index = ((sorted.len() as f64 * 0.95).ceil() as usize).saturating_sub(1);
    sorted[index]
}

fn json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if character.is_control() => escaped.push(' '),
            character => escaped.push(character),
        }
    }
    escaped.push('"');
    escaped
}

fn json_number(value: f64, precision: usize) -> String {
    if value.is_finite() {
        format!("{value:.precision$}")
    } else {
        "null".to_owned()
    }
}

fn environment_value(name: &str) -> String {
    env::var(name)
        .map(|value| json_string(&value))
        .unwrap_or_else(|_| "null".to_owned())
}

/// Abre uma saída exclusiva apenas para a execução interativa.
pub fn start(app: &mut App) -> std::io::Result<PathBuf> {
    let directory = PathBuf::from("telemetry/performance");
    create_dir_all(&directory)?;

    let session_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = directory.join(format!(
        "sala-bolas-{session_unix_ms}-{}.jsonl",
        std::process::id()
    ));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    let mut file = BufWriter::new(file);

    let simulation = app.world().resource::<RoomSimulationState>();
    let ball_profile = ALL_BALL_PROFILES
        .get(simulation.active_ball_index)
        .map(|profile| profile.name)
        .unwrap_or("unknown");
    let logical_threads = thread::available_parallelism()
        .map(|count| count.get().to_string())
        .unwrap_or_else(|_| "null".to_owned());
    let cargo_profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    writeln!(
        file,
        "{{\"type\":\"start\",\"schema_version\":1,\"session_unix_ms\":{session_unix_ms},\"app_package\":{},\"app_version\":{},\"bevy_version\":\"0.20.0\",\"mode\":\"interactive\",\"ball_profile\":{},\"cargo_profile\":{},\"debug_assertions\":{},\"os\":{},\"architecture\":{},\"logical_threads\":{logical_threads},\"fixed_hz\":{FIXED_HZ},\"substeps_per_fixed_update\":{SUBSTEPS_PER_FIXED_UPDATE},\"contact_metric\":{},\"initial_paused\":{},\"initial_time_scale\":{},\"wgpu_force_fallback_adapter\":{},\"wgpu_adapter_name\":{},\"wgpu_settings_prio\":{}}}",
        json_string(env!("CARGO_PKG_NAME")),
        json_string(env!("CARGO_PKG_VERSION")),
        json_string(ball_profile),
        json_string(cargo_profile),
        cfg!(debug_assertions),
        json_string(env::consts::OS),
        json_string(env::consts::ARCH),
        json_string(CONTACT_KIND),
        simulation.paused,
        json_number(simulation.time_scale, 4),
        environment_value("WGPU_FORCE_FALLBACK_ADAPTER"),
        environment_value("WGPU_ADAPTER_NAME"),
        environment_value("WGPU_SETTINGS_PRIO"),
    )?;
    file.flush()?;

    let adapter = SharedGraphicsAdapter(Arc::new(Mutex::new(None)));
    app.world_mut().insert_resource(PerformanceTelemetry {
        file,
        adapter: adapter.clone(),
        adapter_recorded: None,
        physics_step_started: None,
        frame_times_ms: Vec::with_capacity(120),
        physics_times_ms: Vec::with_capacity(240),
        real_window_seconds: 0.0,
        real_session_seconds: 0.0,
        fixed_updates: 0,
        physics_substeps: 0,
        sample_index: 0,
        previous_floor_bounce_count: 0,
        write_error_reported: false,
    });

    if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
        render_app
            .insert_resource(adapter)
            .add_systems(RenderStartup, capture_graphics_adapter);
    } else {
        eprintln!("[PERFORMANCE_TELEMETRY] Bevy não disponibilizou o sub-app de renderização.");
    }

    println!("[PERFORMANCE_TELEMETRY] arquivo={}", path.display());
    Ok(path)
}

fn capture_graphics_adapter(info: Res<RenderAdapterInfo>, shared: Res<SharedGraphicsAdapter>) {
    let description = format!(
        "name={} vendor={} device={} type={:?} backend={:?} driver={} driver_info={}",
        info.name,
        info.vendor,
        info.device,
        info.device_type,
        info.backend,
        info.driver,
        info.driver_info
    );
    if let Ok(mut slot) = shared.0.lock() {
        *slot = Some(description);
    }
}

/// Marca o início do bloco FixedUpdate que executa a simulação física.
pub fn begin_physics_measurement(mut telemetry: Option<ResMut<PerformanceTelemetry>>) {
    if let Some(telemetry) = telemetry.as_deref_mut() {
        telemetry.physics_step_started = Some(Instant::now());
    }
}

/// Registra o tempo de parede do bloco FixedUpdate, inclusive quando a simulação está pausada.
pub fn finish_physics_measurement(mut telemetry: Option<ResMut<PerformanceTelemetry>>) {
    let Some(telemetry) = telemetry.as_deref_mut() else {
        return;
    };

    if let Some(started) = telemetry.physics_step_started.take() {
        telemetry
            .physics_times_ms
            .push(started.elapsed().as_secs_f64() * 1000.0);
        telemetry.fixed_updates += 1;
    }
}

/// Registra aproximadamente uma amostra por segundo de relógio real.
pub fn record_sample(
    mut telemetry: Option<ResMut<PerformanceTelemetry>>,
    real_time: Res<Time<Real>>,
    simulation: Res<RoomSimulationState>,
    ball_query: Query<&ActiveBall>,
    entities: &Entities,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let Some(telemetry) = telemetry.as_deref_mut() else {
        return;
    };

    let frame_seconds = real_time.delta_secs_f64();
    if !frame_seconds.is_finite() || frame_seconds <= 0.0 {
        return;
    }

    telemetry.real_window_seconds += frame_seconds;
    telemetry.real_session_seconds += frame_seconds;
    telemetry.frame_times_ms.push(frame_seconds * 1000.0);
    if telemetry.real_window_seconds < SAMPLE_INTERVAL_SECONDS {
        return;
    }

    let window_seconds = telemetry.real_window_seconds;
    let Some(summary) = summarize_window(
        window_seconds,
        &telemetry.frame_times_ms,
        &telemetry.physics_times_ms,
        telemetry.fixed_updates,
    ) else {
        return;
    };

    let (width_px, height_px, present_mode) = windows
        .single()
        .map(|window| {
            (
                window.physical_width(),
                window.physical_height(),
                format!("{:?}", window.present_mode),
            )
        })
        .unwrap_or((0, 0, "unavailable".to_owned()));

    let adapter_description = telemetry
        .adapter
        .0
        .lock()
        .ok()
        .and_then(|slot| slot.clone());
    if let Some(description) = adapter_description
        && telemetry.adapter_recorded.as_ref() != Some(&description)
    {
        telemetry.write_line(&format!(
            "{{\"type\":\"graphics_adapter\",\"description\":{}}}",
            json_string(&description)
        ));
        telemetry.adapter_recorded = Some(description);
    }

    telemetry.sample_index += 1;
    let current_floor_bounces = simulation.session_telemetry.impacts.len();
    let floor_bounces_this_window =
        if current_floor_bounces >= telemetry.previous_floor_bounce_count {
            current_floor_bounces - telemetry.previous_floor_bounce_count
        } else {
            current_floor_bounces
        };
    telemetry.previous_floor_bounce_count = current_floor_bounces;
    let ball_speed_m_s = ball_query.single().ok().map(|ball| ball.kin.vel.length());
    let ball_speed_json = ball_speed_m_s
        .map(|speed| json_number(speed, 6))
        .unwrap_or_else(|| "null".to_owned());
    let time_scale = json_number(simulation.time_scale, 4);
    let total_fixed_updates = telemetry.fixed_updates;
    let total_substeps = telemetry.physics_substeps;
    let spawned_entities = entities.count_spawned();

    let sample = format!(
        "{{\"type\":\"sample\",\"index\":{},\"session_elapsed_real_s\":{},\"window_real_s\":{},\"fps\":{},\"frame_time_avg_ms\":{},\"frame_time_p95_ms\":{},\"frame_time_max_ms\":{},\"frame_count\":{},\"fixed_updates\":{},\"physics_substeps\":{},\"physics_step_total_ms\":{},\"physics_step_avg_ms\":{},\"physics_step_max_ms\":{},\"physics_time_share_percent\":{},\"estimated_other_frame_ms\":{},\"entities_spawned\":{},\"window_width_px\":{},\"window_height_px\":{},\"present_mode\":{},\"paused\":{},\"time_scale\":{},\"contact_metric\":{},\"floor_bounce_records_window\":{},\"floor_bounce_records_total\":{},\"ball_speed_m_s\":{}}}",
        telemetry.sample_index,
        json_number(telemetry.real_session_seconds, 4),
        json_number(window_seconds, 4),
        json_number(summary.fps, 3),
        json_number(summary.frame_mean_ms, 3),
        json_number(summary.frame_p95_ms, 3),
        json_number(summary.frame_max_ms, 3),
        summary.frames,
        total_fixed_updates,
        total_substeps,
        json_number(summary.physics_total_ms, 3),
        json_number(summary.physics_mean_ms, 6),
        json_number(summary.physics_max_ms, 6),
        json_number(summary.physics_share_percent, 3),
        json_number(summary.estimated_other_frame_ms, 3),
        spawned_entities,
        width_px,
        height_px,
        json_string(&present_mode),
        simulation.paused,
        time_scale,
        json_string(CONTACT_KIND),
        floor_bounces_this_window,
        current_floor_bounces,
        ball_speed_json,
    );
    telemetry.write_line(&sample);
    telemetry.frame_times_ms.clear();
    telemetry.physics_times_ms.clear();
    telemetry.real_window_seconds = 0.0;
    telemetry.fixed_updates = 0;
    telemetry.physics_substeps = 0;
}

#[cfg(test)]
mod tests {
    use super::{CONTACT_KIND, WindowSummary, json_number, json_string, percentile_95, summarize_window};

    #[test]
    fn p95_usa_o_mesmo_percentil_de_ordem_do_spike() {
        let valores = (1..=20).map(f64::from).collect::<Vec<_>>();
        assert_eq!(percentile_95(&valores), 19.0);
    }

    #[test]
    fn resumo_calcula_fps_distribuicao_e_carga_fisica() {
        let resumo = summarize_window(0.5, &[10.0, 20.0, 30.0, 40.0], &[1.0, 3.0], 2);

        assert_eq!(
            resumo,
            Some(WindowSummary {
                frames: 4,
                fps: 8.0,
                frame_mean_ms: 25.0,
                frame_p95_ms: 40.0,
                frame_max_ms: 40.0,
                physics_total_ms: 4.0,
                physics_mean_ms: 2.0,
                physics_max_ms: 3.0,
                physics_share_percent: 0.8,
                estimated_other_frame_ms: 24.0,
            })
        );
    }

    #[test]
    fn janela_vazia_ou_invalida_nao_gera_amostra() {
        assert!(summarize_window(0.0, &[10.0], &[], 0).is_none());
        assert!(summarize_window(1.0, &[], &[], 0).is_none());
        assert!(summarize_window(f64::NAN, &[10.0], &[], 0).is_none());
    }

    #[test]
    fn string_json_escapa_controles_e_aspas() {
        assert_eq!(
            json_string("nome \"da bola\"\\nlinha\t"),
            "\"nome \\\"da bola\\\"\\\\nlinha\\t\""
        );
    }

    #[test]
    fn numero_nao_finito_vira_null_json_valido() {
        assert_eq!(json_number(f64::INFINITY, 3), "null");
        assert_eq!(json_number(1.25, 2), "1.25");
    }

    #[test]
    fn tipo_de_contato_deixa_claro_que_sao_registros_de_quique_no_piso() {
        assert_eq!(CONTACT_KIND, "ball_floor_bounce_records");
    }
}
