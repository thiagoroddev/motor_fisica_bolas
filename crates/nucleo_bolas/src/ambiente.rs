//! Modelo físico ambiental puro e determinístico para o modo Sorteio (`TASK-RF-045`).
//!
//! 100% Rust puro (zero Bevy, zero HTTP, zero relógio): recebe leituras ambientais da localidade
//! (latitude, altitude, pressão atmosférica de superfície, temperatura, umidade relativa e poeira)
//! e deriva os parâmetros exatos para `FluidEnvironment`, `BallCondition.cor_scale` e multiplicador
//! limitado de atrito (`μ`), validados em 110/110 sorteios completos em `--release` (`TASK-BG-004`).

use serde::{Deserialize, Serialize};

use super::math::{det, DVec3};
use super::solver::FluidEnvironment;

/// Snapshot físico puro do ambiente local onde o estúdio está operando.
/// Apenas variáveis que atuam fisicamente sobre a bola dentro do globo (sem vento externo,
/// vento solar ou sismos).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AmbienteLocal {
    pub latitude_deg: f64,
    pub longitude_deg: f64,
    pub altitude_m: f64,
    pub temperatura_c: f64,
    pub pressao_sup_hpa: f64,
    pub umidade_pct: f64,
    pub pm2_5_ug_m3: f64,
    pub pm10_ug_m3: f64,
    pub poeira_ug_m3: f64,
}

impl Default for AmbienteLocal {
    /// Condição padrão ISA (20 °C, 1013,25 hPa, nível do mar, latitude 45°).
    fn default() -> Self {
        Self {
            latitude_deg: 45.0,
            longitude_deg: 0.0,
            altitude_m: 0.0,
            temperatura_c: 20.0,
            pressao_sup_hpa: 1013.25,
            umidade_pct: 50.0,
            pm2_5_ug_m3: 8.0,
            pm10_ug_m3: 15.0,
            poeira_ug_m3: 5.0,
        }
    }
}

impl AmbienteLocal {
    /// Padrão do motor para uma localidade sem clima salvo: estúdio a 21 °C e 55% de umidade, ar
    /// limpo, e pressão de superfície pela fórmula hipsométrica ISA a partir da altitude.
    pub fn padrao_na_altitude(latitude_deg: f64, longitude_deg: f64, altitude_m: f64) -> Self {
        let pressao_sup_hpa =
            1013.25 * det::powf(1.0 - 2.25577e-5 * altitude_m.clamp(-400.0, 9000.0), 5.25588);
        Self {
            latitude_deg,
            longitude_deg,
            altitude_m,
            temperatura_c: 21.0,
            pressao_sup_hpa,
            umidade_pct: 55.0,
            pm2_5_ug_m3: 10.0,
            pm10_ug_m3: 18.0,
            poeira_ug_m3: 8.0,
        }
    }
}

/// Nível de acoplamento das variáveis locais na física do globo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ModoFisicaAmbiental {
    /// Todas as variáveis internas aprovadas: `g(φ, h)` + `ρ(T, P, RH)` + `μ_ar(T)` + `e(T)` + `μ(RH, poeira)`.
    #[default]
    AmbienteRealCompleto,
    /// Estúdio climatizado (ar-condicionado a 21 °C / 50% RH): aplica somente leis exatas `g(φ, h)` + `ρ` + `μ_ar`.
    EstudioClimatizado,
    /// Padrão ISA fixo do motor (localidade entra apenas na semente criptográfica).
    PadraoIsa,
}

impl ModoFisicaAmbiental {
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::AmbienteRealCompleto => "Ambiente Real",
            Self::EstudioClimatizado => "Estúdio Climatizado",
            Self::PadraoIsa => "Padrão ISA",
        }
    }
}

/// Parâmetros físicos derivados e prontos para aplicar ao `Globe`.
#[derive(Debug, Clone, Copy)]
pub struct ParametrosFisicosAmbientais {
    pub env: FluidEnvironment,
    pub cor_scale: f64,
    pub mu_scale: f64,
}

impl Default for ParametrosFisicosAmbientais {
    fn default() -> Self {
        Self {
            env: FluidEnvironment::default(),
            cor_scale: 1.0,
            mu_scale: 1.0,
        }
    }
}

/// Gravidade normal WGS84 (fórmula de Somigliana) + gradiente de ar livre por altitude (`m/s²`).
pub fn gravidade_wgs84(lat_deg: f64, alt_m: f64) -> f64 {
    let phi = lat_deg.clamp(-90.0, 90.0).to_radians();
    let s2 = det::powi(det::sin(phi), 2);
    let g0 = 9.780_325_335_9 * (1.0 + 0.001_931_852_652_41 * s2)
        / (1.0 - 0.006_694_379_990_14 * s2).sqrt();
    (g0 - 3.086e-6 * alt_m.clamp(-500.0, 9000.0)).max(9.5)
}

/// Densidade do ar úmido (`kg/m³`) via pressão de saturação Magnus-Tetens e lei dos gases ideais.
pub fn densidade_ar_umido(temp_c: f64, pressao_sup_hpa: f64, umidade_pct: f64) -> f64 {
    let t = temp_c.clamp(-50.0, 60.0);
    let p_hpa = pressao_sup_hpa.clamp(300.0, 1100.0);
    let es_hpa = 6.1094 * det::exp((17.625 * t) / (t + 243.04));
    let pv = (umidade_pct.clamp(0.0, 100.0) / 100.0) * es_hpa * 100.0;
    let p = p_hpa * 100.0;
    let pd = (p - pv).max(0.0);
    let t_k = t + 273.15;
    pd / (287.058 * t_k) + pv / (461.495 * t_k)
}

/// Viscosidade dinâmica do ar (`Pa·s`) pela lei de Sutherland.
pub fn viscosidade_sutherland(temp_c: f64) -> f64 {
    let t = temp_c.clamp(-50.0, 60.0) + 273.15;
    let t0 = 291.15;
    let mu0 = 1.827e-5;
    let c = 120.0;
    mu0 * ((t0 + c) / (t + c)) * det::powf(t / t0, 1.5)
}

/// Fator multiplicativo conservador sobre o COR da borracha natural por temperatura (`20 °C = 1,00`).
pub fn fator_cor_temperatura(temp_c: f64) -> f64 {
    (1.0 + 0.0035 * (temp_c - 20.0)).clamp(0.92, 1.06)
}

/// Fator multiplicativo limitado (`±5%`) sobre o atrito borracha–acrílico/borracha por umidade e poeira.
pub fn fator_atrito_umidade_poeira(umidade_pct: f64, poeira_ug_m3: f64) -> f64 {
    let delta_rh = ((50.0 - umidade_pct.clamp(0.0, 100.0)) / 50.0) * 0.04;
    let delta_poeira = -(((poeira_ug_m3 - 20.0).max(0.0) / 150.0).min(1.0)) * 0.04;
    (1.0 + delta_rh + delta_poeira).clamp(0.95, 1.05)
}

/// Converte um `AmbienteLocal` e um `ModoFisicaAmbiental` nos parâmetros exatos do solver.
pub fn calcular_parametros_ambientais(
    ambiente: &AmbienteLocal,
    modo: ModoFisicaAmbiental,
) -> ParametrosFisicosAmbientais {
    if modo == ModoFisicaAmbiental::PadraoIsa {
        return ParametrosFisicosAmbientais::default();
    }

    let g = gravidade_wgs84(ambiente.latitude_deg, ambiente.altitude_m);
    let (t_ar, rh_ar) = match modo {
        ModoFisicaAmbiental::EstudioClimatizado => (21.0, 50.0),
        ModoFisicaAmbiental::AmbienteRealCompleto => (ambiente.temperatura_c, ambiente.umidade_pct),
        ModoFisicaAmbiental::PadraoIsa => unreachable!(),
    };
    let env = FluidEnvironment {
        air_density: densidade_ar_umido(t_ar, ambiente.pressao_sup_hpa, rh_ar),
        dynamic_viscosity: viscosidade_sutherland(t_ar),
        gravity: DVec3::new(0.0, -g, 0.0),
        ..FluidEnvironment::default()
    };

    let (cor_scale, mu_scale) = match modo {
        ModoFisicaAmbiental::AmbienteRealCompleto => {
            let particulado = ambiente.poeira_ug_m3.max(ambiente.pm10_ug_m3);
            (
                fator_cor_temperatura(ambiente.temperatura_c),
                fator_atrito_umidade_poeira(ambiente.umidade_pct, particulado),
            )
        }
        ModoFisicaAmbiental::EstudioClimatizado | ModoFisicaAmbiental::PadraoIsa => (1.0, 1.0),
    };

    ParametrosFisicosAmbientais {
        env,
        cor_scale,
        mu_scale,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gravidade_e_ar_umido_conferem_com_referencias_geodesicas() {
        let g_lapaz = gravidade_wgs84(-16.50, 3640.0);
        let g_sp = gravidade_wgs84(-23.55, 760.0);
        let g_oslo = gravidade_wgs84(59.91, 23.0);
        assert!((g_lapaz - 9.77326).abs() < 1e-4);
        assert!((g_sp - 9.78623).abs() < 1e-4);
        assert!((g_oslo - 9.81904).abs() < 1e-4);

        let rho_isa = densidade_ar_umido(20.0, 1013.25, 0.0);
        let rho_lapaz = densidade_ar_umido(10.0, 652.0, 45.0);
        assert!((rho_isa - 1.204).abs() < 0.002);
        assert!((rho_lapaz - 0.800).abs() < 0.005);
        assert!((viscosidade_sutherland(20.0) - 1.82e-5).abs() < 0.03e-5);
    }

    #[test]
    fn fatores_cor_e_atrito_respeitam_limites_seguros() {
        assert!((fator_cor_temperatura(20.0) - 1.0).abs() < 1e-12);
        assert!(fator_cor_temperatura(-30.0) >= 0.92);
        assert!(fator_cor_temperatura(60.0) <= 1.06);
        assert!(fator_atrito_umidade_poeira(0.0, 0.0) <= 1.05);
        assert!(fator_atrito_umidade_poeira(100.0, 500.0) >= 0.95);
    }

    #[test]
    fn modo_isa_preserva_padrao_exato_do_motor() {
        let amb = AmbienteLocal::padrao_na_altitude(-16.50, -68.15, 3640.0);
        let p_isa = calcular_parametros_ambientais(&amb, ModoFisicaAmbiental::PadraoIsa);
        assert_eq!(p_isa.cor_scale, 1.0);
        assert_eq!(p_isa.mu_scale, 1.0);
        assert_eq!(p_isa.env.gravity.y, FluidEnvironment::default().gravity.y);
    }
}
