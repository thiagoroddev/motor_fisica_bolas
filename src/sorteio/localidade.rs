//! Catálogo de localidades, sorteio de cidade brasileira na abertura e consulta assíncrona
//! Open-Meteo (Clima + Qualidade do Ar/Poeira) sem bloquear o loop de renderização/física (`TASK-RF-045`).

use std::collections::HashMap;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::physics::ambiente::{AmbienteLocal, ModoFisicaAmbiental};

const CATALOGO_JSON: &str = include_str!("../../assets/sorteio/localidades_base.json");
const TTL_CACHE_CLIMA: Duration = Duration::from_secs(600);
const TIMEOUT_HTTP: Duration = Duration::from_secs(3);

/// Uma localidade selecionável para o estúdio do sorteio.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Localidade {
    pub pais: String,
    pub codigo_pais: String,
    pub estado: String,
    pub uf: String,
    pub cidade: String,
    pub lat: f64,
    pub lon: f64,
    pub altitude_m: f64,
}

impl Localidade {
    /// Rótulo compacto para a barra superior (ex.: `Curitiba, PR` ou `La Paz, BO`).
    pub fn rotulo_curto(&self) -> String {
        if self.codigo_pais == "BR" {
            format!("{}, {}", self.cidade, self.uf)
        } else {
            format!("{}, {}", self.cidade, self.codigo_pais)
        }
    }

    fn chave_cache(&self) -> (i32, i32) {
        ((self.lat * 100.0).round() as i32, (self.lon * 100.0).round() as i32)
    }
}

/// Origem da leitura ambiental atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigemLeitura {
    Carregando,
    OnlineOpenMeteo,
    EstimativaOffline,
}

impl OrigemLeitura {
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Carregando => "consultando Open-Meteo...",
            Self::OnlineOpenMeteo => "Open-Meteo ao vivo",
            Self::EstimativaOffline => "offline (ISA altitude)",
        }
    }
}

/// Catálogo embutido no binário (todas as 27 UFs brasileiras + países de referência).
pub struct CatalogoLocalidades {
    itens: Vec<Localidade>,
}

impl CatalogoLocalidades {
    pub fn carregar() -> Self {
        let itens: Vec<Localidade> =
            serde_json::from_str(CATALOGO_JSON).expect("assets/sorteio/localidades_base.json válido");
        Self { itens }
    }

    /// Sorteia aleatoriamente uma cidade brasileira usando CSPRNG do SO (`getrandom`, 0 ms offline).
    pub fn sortear_cidade_brasileira(&self, evitar_cidade: Option<&str>) -> Localidade {
        let br: Vec<&Localidade> = self
            .itens
            .iter()
            .filter(|l| l.codigo_pais == "BR")
            .collect();
        let candidatas: Vec<&Localidade> = if br.len() > 1 {
            br.iter()
                .copied()
                .filter(|l| evitar_cidade.is_none_or(|ev| l.cidade != ev))
                .collect()
        } else {
            br
        };
        let mut bytes = [0u8; 8];
        if getrandom::fill(&mut bytes).is_err() {
            let ns = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(2026u128, |d| d.as_nanos());
            bytes = (ns as u64).to_le_bytes();
        }
        let idx = (u64::from_le_bytes(bytes) as usize) % candidatas.len().max(1);
        candidatas[idx].clone()
    }

    #[allow(dead_code)]
    pub fn todas(&self) -> &[Localidade] {
        &self.itens
    }
}

struct RespostaClimaWorker {
    chave: (i32, i32),
    ambiente: Option<AmbienteLocal>,
}

/// Estado global da localidade, ambiente físico atual e canal assíncrono com o worker HTTP.
#[derive(Resource)]
pub struct EstadoLocalidadeSorteio {
    catalogo: CatalogoLocalidades,
    pub localidade: Localidade,
    pub ambiente: AmbienteLocal,
    pub origem: OrigemLeitura,
    pub modo_fisica: ModoFisicaAmbiental,
    cache: HashMap<(i32, i32), (Instant, AmbienteLocal)>,
    rx: Mutex<mpsc::Receiver<RespostaClimaWorker>>,
    tx: mpsc::Sender<RespostaClimaWorker>,
    pub mudou_leitura: bool,
}

impl EstadoLocalidadeSorteio {
    /// Inicializa sorteando uma cidade brasileira aleatória via SO (`0 ms`) e dispara a consulta
    /// assíncrona Open-Meteo em segundo plano.
    pub fn iniciar_com_cidade_br_aleatoria() -> Self {
        let catalogo = CatalogoLocalidades::carregar();
        let localidade = catalogo.sortear_cidade_brasileira(None);
        let ambiente =
            AmbienteLocal::estimativa_offline(localidade.lat, localidade.lon, localidade.altitude_m);
        let (tx, rx) = mpsc::channel();
        let estado = Self {
            catalogo,
            localidade,
            ambiente,
            origem: OrigemLeitura::Carregando,
            modo_fisica: ModoFisicaAmbiental::AmbienteRealCompleto,
            cache: HashMap::new(),
            rx: Mutex::new(rx),
            tx,
            mudou_leitura: false,
        };
        estado.disparar_consulta_assincrona();
        estado
    }

    /// Sorteia uma nova cidade brasileira diferente da atual e inicia leitura assíncrona.
    pub fn sortear_nova_cidade_brasileira(&mut self) {
        let atual = self.localidade.cidade.clone();
        let nova = self.catalogo.sortear_cidade_brasileira(Some(&atual));
        self.definir_localidade(nova);
    }

    pub fn definir_localidade(&mut self, nova: Localidade) {
        let chave = nova.chave_cache();
        self.localidade = nova;
        if let Some((quando, amb_cache)) = self.cache.get(&chave)
            && quando.elapsed() < TTL_CACHE_CLIMA
        {
            self.ambiente = *amb_cache;
            self.origem = OrigemLeitura::OnlineOpenMeteo;
            self.mudou_leitura = true;
            return;
        }
        self.ambiente = AmbienteLocal::estimativa_offline(
            self.localidade.lat,
            self.localidade.lon,
            self.localidade.altitude_m,
        );
        self.origem = OrigemLeitura::Carregando;
        self.mudou_leitura = true;
        self.disparar_consulta_assincrona();
    }

    fn disparar_consulta_assincrona(&self) {
        let tx = self.tx.clone();
        let loc = self.localidade.clone();
        std::thread::spawn(move || {
            let ambiente = consultar_open_meteo(&loc);
            let _ = tx.send(RespostaClimaWorker {
                chave: loc.chave_cache(),
                ambiente,
            });
        });
    }

    /// Drena respostas HTTP concluídas sem bloquear o frame. Retorna `true` se o ambiente atual mudou.
    pub fn drenar_respostas(&mut self) -> bool {
        let mut atualizou = false;
        let chave_atual = self.localidade.chave_cache();
        if let Ok(rx) = self.rx.lock() {
            while let Ok(resp) = rx.try_recv() {
                if let Some(amb) = resp.ambiente {
                    self.cache.insert(resp.chave, (Instant::now(), amb));
                    if resp.chave == chave_atual {
                        self.ambiente = amb;
                        self.origem = OrigemLeitura::OnlineOpenMeteo;
                        self.mudou_leitura = true;
                        atualizou = true;
                    }
                } else if resp.chave == chave_atual {
                    self.origem = OrigemLeitura::EstimativaOffline;
                    self.mudou_leitura = true;
                    atualizou = true;
                }
            }
        }
        atualizou
    }

    /// Rótulo compacto exibido na pílula da barra superior.
    pub fn rotulo_pilula_topo(&self) -> String {
        match self.origem {
            OrigemLeitura::OnlineOpenMeteo => format!(
                "Local [L]: {} · {:.0}°C",
                self.localidade.rotulo_curto(),
                self.ambiente.temperatura_c
            ),
            OrigemLeitura::Carregando => {
                format!("Local [L]: {} · ...", self.localidade.rotulo_curto())
            }
            OrigemLeitura::EstimativaOffline => {
                format!("Local [L]: {} (offline)", self.localidade.rotulo_curto())
            }
        }
    }
}

#[derive(Deserialize)]
struct OpenMeteoWeatherResp {
    elevation: Option<f64>,
    current: Option<OpenMeteoWeatherCurrent>,
}

#[derive(Deserialize)]
struct OpenMeteoWeatherCurrent {
    temperature_2m: Option<f64>,
    relative_humidity_2m: Option<f64>,
    surface_pressure: Option<f64>,
}

#[derive(Deserialize)]
struct OpenMeteoAirResp {
    current: Option<OpenMeteoAirCurrent>,
}

#[derive(Deserialize)]
struct OpenMeteoAirCurrent {
    pm2_5: Option<f64>,
    pm10: Option<f64>,
    dust: Option<f64>,
}

/// Consulta exclusivamente variáveis que atuam dentro do globo:
/// temperatura, umidade relativa, pressão de superfície, altitude e particulados (`pm2_5`, `pm10`, `dust`).
/// Sem vento externo, sem vento solar e sem sismos.
fn consultar_open_meteo(loc: &Localidade) -> Option<AmbienteLocal> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(TIMEOUT_HTTP)
        .timeout_read(TIMEOUT_HTTP)
        .timeout_write(TIMEOUT_HTTP)
        .build();

    let url_clima = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,relative_humidity_2m,surface_pressure",
        loc.lat, loc.lon
    );
    let corpo_clima = agent.get(&url_clima).call().ok()?.into_string().ok()?;
    let clima: OpenMeteoWeatherResp = serde_json::from_str(&corpo_clima).ok()?;
    let atual = clima.current?;

    let altitude_m = clima.elevation.unwrap_or(loc.altitude_m);
    let mut amb = AmbienteLocal::estimativa_offline(loc.lat, loc.lon, altitude_m);
    if let Some(t) = atual.temperature_2m {
        amb.temperatura_c = t;
    }
    if let Some(rh) = atual.relative_humidity_2m {
        amb.umidade_pct = rh;
    }
    if let Some(p) = atual.surface_pressure {
        amb.pressao_sup_hpa = p;
    }

    // Qualidade do ar / poeira (best-effort: se falhar, mantém clima real + estimativa base de poeira).
    let url_ar = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={:.4}&longitude={:.4}&current=pm2_5,pm10,dust",
        loc.lat, loc.lon
    );
    if let Ok(resp_ar) = agent.get(&url_ar).call()
        && let Ok(corpo_ar) = resp_ar.into_string()
        && let Ok(ar) = serde_json::from_str::<OpenMeteoAirResp>(&corpo_ar)
        && let Some(c_ar) = ar.current
    {
        if let Some(v) = c_ar.pm2_5 {
            amb.pm2_5_ug_m3 = v;
        }
        if let Some(v) = c_ar.pm10 {
            amb.pm10_ug_m3 = v;
        }
        if let Some(v) = c_ar.dust {
            amb.poeira_ug_m3 = v;
        }
    }

    Some(amb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn catalogo_cobre_todas_27_ufs_brasileiras() {
        let cat = CatalogoLocalidades::carregar();
        let ufs: BTreeSet<&str> = cat
            .todas()
            .iter()
            .filter(|l| l.codigo_pais == "BR")
            .map(|l| l.uf.as_str())
            .collect();
        assert_eq!(ufs.len(), 27, "esperadas 27 UFs brasileiras no catálogo base");
    }

    #[test]
    fn sortear_cidade_brasileira_sempre_retorna_brasil_valida() {
        let cat = CatalogoLocalidades::carregar();
        for _ in 0..32 {
            let loc = cat.sortear_cidade_brasileira(Some("São Paulo"));
            assert_eq!(loc.codigo_pais, "BR");
            assert_ne!(loc.cidade, "São Paulo");
            assert!(loc.lat.abs() <= 90.0 && loc.lon.abs() <= 180.0);
        }
    }
}
