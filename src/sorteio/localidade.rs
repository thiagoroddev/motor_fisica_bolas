//! Catálogo de localidades, sorteio de cidade brasileira na abertura e consulta assíncrona
//! Open-Meteo (Clima + Qualidade do Ar/Poeira) sem bloquear o loop de renderização/física (`TASK-RF-045`).

use std::collections::HashMap;
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::registro::Leitura;
use crate::physics::ambiente::{AmbienteLocal, ModoFisicaAmbiental};

const CATALOGO_JSON: &str = include_str!("../../assets/sorteio/localidades_base.json");
const TTL_CACHE_CLIMA: Duration = Duration::from_secs(600);
const TIMEOUT_HTTP: Duration = Duration::from_secs(3);
const URL_GEOCODIFICACAO: &str = "https://geocoding-api.open-meteo.com/v1/search";
/// A API devolve montanhas e rios com o mesmo nome; pede-se mais e filtra-se para lugares habitados.
const PEDIDOS_POR_BUSCA: usize = 30;
pub const MAX_RESULTADOS_BUSCA: usize = 8;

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
    /// Município do distrito, quando vem da busca (ex.: `Monte Verde` fica em `Camanducaia`).
    #[serde(default)]
    pub municipio: String,
    /// Médias históricas reais da cidade (`ferramentas/clima/gerar_clima_salvo.py`); só no catálogo.
    #[serde(default)]
    pub clima_salvo: Option<ClimaSalvo>,
}

/// Clima de reserva de uma cidade do catálogo, usado quando o clima ao vivo não responde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClimaSalvo {
    pub temperatura_c: f64,
    pub umidade_pct: f64,
    pub pressao_sup_hpa: f64,
    pub pm2_5_ug_m3: f64,
    pub pm10_ug_m3: f64,
    pub poeira_ug_m3: f64,
    pub periodo: String,
    pub fonte: String,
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

/// Origem da leitura ambiental atual. Vai no registro de cada sorteio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OrigemLeitura {
    Carregando,
    AoVivo,
    /// Clima ao vivo, mas a qualidade do ar falhou e veio do clima salvo (ou do padrão).
    AoVivoParcial,
    /// Médias históricas reais salvas no catálogo para a cidade.
    ClimaSalvo,
    /// Cidade sem clima salvo (veio da busca): padrão do motor na altitude dela.
    Padrao,
}

impl OrigemLeitura {
    pub fn rotulo(self) -> &'static str {
        match self {
            Self::Carregando => "consultando o Open-Meteo...",
            Self::AoVivo => "Open-Meteo ao vivo",
            Self::AoVivoParcial => "Open-Meteo ao vivo (ar: clima salvo)",
            Self::ClimaSalvo => "clima salvo (média anual real)",
            Self::Padrao => "padrão do motor (sem clima salvo)",
        }
    }
}

/// Ambiente usado enquanto o clima ao vivo não chega ou quando ele falha.
fn ambiente_de_reserva(loc: &Localidade) -> AmbienteLocal {
    match &loc.clima_salvo {
        Some(c) => AmbienteLocal {
            latitude_deg: loc.lat,
            longitude_deg: loc.lon,
            altitude_m: loc.altitude_m,
            temperatura_c: c.temperatura_c,
            pressao_sup_hpa: c.pressao_sup_hpa,
            umidade_pct: c.umidade_pct,
            pm2_5_ug_m3: c.pm2_5_ug_m3,
            pm10_ug_m3: c.pm10_ug_m3,
            poeira_ug_m3: c.poeira_ug_m3,
        },
        None => AmbienteLocal::padrao_na_altitude(loc.lat, loc.lon, loc.altitude_m),
    }
}

fn origem_de_reserva(loc: &Localidade) -> OrigemLeitura {
    if loc.clima_salvo.is_some() {
        OrigemLeitura::ClimaSalvo
    } else {
        OrigemLeitura::Padrao
    }
}

/// Onde a busca por nome procura: só no Brasil (padrão) ou no mundo todo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlcanceBusca {
    #[default]
    Brasil,
    Mundo,
}

/// Os quatro estados da busca por nome, na ordem em que a tela os mostra.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum EstadoBusca {
    #[default]
    Vazia,
    Carregando,
    Resultados(Vec<Localidade>),
    Nenhum,
    Erro,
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

    /// Países do catálogo como `(código, nome)`, Brasil primeiro e os demais em ordem alfabética.
    pub fn paises(&self) -> Vec<(String, String)> {
        let mut paises: Vec<(String, String)> = Vec::new();
        for l in &self.itens {
            if !paises.iter().any(|(codigo, _)| *codigo == l.codigo_pais) {
                paises.push((l.codigo_pais.clone(), l.pais.clone()));
            }
        }
        paises.sort_by(|a, b| (a.0 != "BR", &a.1).cmp(&(b.0 != "BR", &b.1)));
        paises
    }

    /// Estados de um país como `(UF, nome)`, em ordem alfabética do nome.
    pub fn estados(&self, codigo_pais: &str) -> Vec<(String, String)> {
        let mut estados: Vec<(String, String)> = Vec::new();
        for l in self.itens.iter().filter(|l| l.codigo_pais == codigo_pais) {
            if !estados.iter().any(|(uf, _)| *uf == l.uf) {
                estados.push((l.uf.clone(), l.estado.clone()));
            }
        }
        estados.sort_by(|a, b| a.1.cmp(&b.1));
        estados
    }

    /// Cidades de um estado, em ordem alfabética.
    pub fn cidades(&self, codigo_pais: &str, uf: &str) -> Vec<Localidade> {
        let mut cidades: Vec<Localidade> = self
            .itens
            .iter()
            .filter(|l| l.codigo_pais == codigo_pais && l.uf == uf)
            .cloned()
            .collect();
        cidades.sort_by(|a, b| a.cidade.cmp(&b.cidade));
        cidades
    }

    /// Nome do estado brasileiro → UF, tirado do próprio catálogo (que cobre as 27 UFs).
    fn ufs_brasileiras_por_nome(&self) -> HashMap<String, String> {
        self.itens
            .iter()
            .filter(|l| l.codigo_pais == "BR")
            .map(|l| (l.estado.clone(), l.uf.clone()))
            .collect()
    }
}

/// Clima ao vivo e a hora da leitura no horário da cidade (ex.: `15:00 - 05/12/26`).
#[derive(Debug, Clone)]
struct LeituraAoVivo {
    ambiente: AmbienteLocal,
    hora: String,
    /// A consulta de qualidade do ar também respondeu.
    ar_ao_vivo: bool,
}

impl LeituraAoVivo {
    fn origem(&self) -> OrigemLeitura {
        if self.ar_ao_vivo {
            OrigemLeitura::AoVivo
        } else {
            OrigemLeitura::AoVivoParcial
        }
    }
}

struct RespostaClimaWorker {
    chave: (i32, i32),
    leitura: Option<LeituraAoVivo>,
}

/// Cor do selo de origem do clima na pílula do topo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorSelo {
    Online,
    Offline,
    Consultando,
    /// Modo Reproduzir: o clima é o do registro, sem consulta.
    Reproducao,
}

struct RespostaBuscaWorker {
    geracao: u64,
    resultado: Option<Vec<Localidade>>,
}

/// Estado global da localidade, ambiente físico atual e canal assíncrono com o worker HTTP.
#[derive(Resource)]
pub struct EstadoLocalidadeSorteio {
    catalogo: CatalogoLocalidades,
    pub localidade: Localidade,
    pub ambiente: AmbienteLocal,
    pub origem: OrigemLeitura,
    pub modo_fisica: ModoFisicaAmbiental,
    cache: HashMap<(i32, i32), (Instant, LeituraAoVivo)>,
    /// Hora da leitura ao vivo atual; vazia fora de `AoVivo`.
    hora_leitura: String,
    rx: Mutex<mpsc::Receiver<RespostaClimaWorker>>,
    tx: mpsc::Sender<RespostaClimaWorker>,
    pub mudou_leitura: bool,
    pub busca: EstadoBusca,
    /// Cresce a cada busca nova; resposta de geração antiga é descartada.
    geracao_busca: u64,
    rx_busca: Mutex<mpsc::Receiver<RespostaBuscaWorker>>,
    tx_busca: mpsc::Sender<RespostaBuscaWorker>,
    /// Modo Reproduzir: cidade, clima e leitura são os do registro e não mudam.
    reproduzindo: bool,
}

impl EstadoLocalidadeSorteio {
    /// Inicializa sorteando uma cidade brasileira aleatória via SO (`0 ms`) e dispara a consulta
    /// assíncrona Open-Meteo em segundo plano.
    pub fn iniciar_com_cidade_br_aleatoria() -> Self {
        let catalogo = CatalogoLocalidades::carregar();
        let localidade = catalogo.sortear_cidade_brasileira(None);
        let ambiente = ambiente_de_reserva(&localidade);
        let leitura = Leitura { origem: OrigemLeitura::Carregando, hora: String::new() };
        let estado = Self::montar(catalogo, localidade, ambiente, leitura, ModoFisicaAmbiental::AmbienteRealCompleto, false);
        estado.disparar_consulta_assincrona();
        estado
    }

    /// Modo Reproduzir: localidade, ambiente e leitura do registro, sem cidade sorteada e sem
    /// consulta ao clima.
    pub fn iniciar_reproduzindo(
        localidade: Localidade,
        ambiente: AmbienteLocal,
        leitura: Leitura,
        modo_fisica: ModoFisicaAmbiental,
    ) -> Self {
        Self::montar(CatalogoLocalidades::carregar(), localidade, ambiente, leitura, modo_fisica, true)
    }

    fn montar(
        catalogo: CatalogoLocalidades,
        localidade: Localidade,
        ambiente: AmbienteLocal,
        leitura: Leitura,
        modo_fisica: ModoFisicaAmbiental,
        reproduzindo: bool,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let (tx_busca, rx_busca) = mpsc::channel();
        Self {
            catalogo,
            localidade,
            ambiente,
            origem: leitura.origem,
            modo_fisica,
            cache: HashMap::new(),
            hora_leitura: leitura.hora,
            rx: Mutex::new(rx),
            tx,
            mudou_leitura: false,
            busca: EstadoBusca::Vazia,
            geracao_busca: 0,
            rx_busca: Mutex::new(rx_busca),
            tx_busca,
            reproduzindo,
        }
    }

    /// De onde veio o clima em uso e a hora da leitura, para o registro do sorteio.
    pub fn leitura(&self) -> Leitura {
        Leitura { origem: self.origem, hora: self.hora_leitura.clone() }
    }

    /// O clima já pode ser usado: chegou, a consulta terminou ou é o do registro reproduzido.
    pub fn clima_pronto(&self) -> bool {
        self.reproduzindo || self.origem != OrigemLeitura::Carregando
    }

    /// Sorteia uma nova cidade brasileira diferente da atual e inicia leitura assíncrona.
    pub fn sortear_nova_cidade_brasileira(&mut self) {
        let atual = self.localidade.cidade.clone();
        let nova = self.catalogo.sortear_cidade_brasileira(Some(&atual));
        self.definir_localidade(nova);
    }

    /// Troca a cidade e busca o clima dela; no modo Reproduzir, não faz nada.
    pub fn definir_localidade(&mut self, nova: Localidade) {
        if self.reproduzindo {
            return;
        }
        let chave = nova.chave_cache();
        self.localidade = nova;
        if let Some((quando, leitura)) = self.cache.get(&chave)
            && quando.elapsed() < TTL_CACHE_CLIMA
        {
            self.ambiente = leitura.ambiente;
            self.hora_leitura = leitura.hora.clone();
            self.origem = leitura.origem();
            self.mudou_leitura = true;
            return;
        }
        self.ambiente = ambiente_de_reserva(&self.localidade);
        self.origem = OrigemLeitura::Carregando;
        self.mudou_leitura = true;
        self.disparar_consulta_assincrona();
    }

    pub fn catalogo(&self) -> &CatalogoLocalidades {
        &self.catalogo
    }

    /// Procura cidades pelo nome em segundo plano; a resposta chega por `drenar_busca`.
    pub fn buscar(&mut self, termo: &str, alcance: AlcanceBusca) {
        self.geracao_busca += 1;
        self.busca = EstadoBusca::Carregando;
        let geracao = self.geracao_busca;
        let termo = termo.to_string();
        let ufs = self.catalogo.ufs_brasileiras_por_nome();
        let tx = self.tx_busca.clone();
        std::thread::spawn(move || {
            let resultado = buscar_cidades(&termo, alcance, &ufs);
            let _ = tx.send(RespostaBuscaWorker { geracao, resultado });
        });
    }

    /// Volta a busca para vazia e invalida qualquer resposta ainda a caminho.
    pub fn limpar_busca(&mut self) {
        self.geracao_busca += 1;
        self.busca = EstadoBusca::Vazia;
    }

    fn receber_busca(&mut self, resp: RespostaBuscaWorker) {
        if resp.geracao != self.geracao_busca {
            return;
        }
        self.busca = match resp.resultado {
            Some(achadas) if achadas.is_empty() => EstadoBusca::Nenhum,
            Some(achadas) => EstadoBusca::Resultados(achadas),
            None => EstadoBusca::Erro,
        };
    }

    fn disparar_consulta_assincrona(&self) {
        let tx = self.tx.clone();
        let loc = self.localidade.clone();
        std::thread::spawn(move || {
            let leitura = consultar_open_meteo(&loc);
            let _ = tx.send(RespostaClimaWorker {
                chave: loc.chave_cache(),
                leitura,
            });
        });
    }

    /// Para de esperar a consulta do clima e assume a reserva da cidade; a resposta que chegar
    /// depois ainda entra por `drenar_clima`.
    pub fn desistir_da_consulta(&mut self) {
        if self.origem == OrigemLeitura::Carregando {
            self.origem = origem_de_reserva(&self.localidade);
        }
    }

    /// Recebe as respostas da busca por nome, sem bloquear o quadro.
    pub fn drenar_busca(&mut self) {
        let respostas_busca: Vec<RespostaBuscaWorker> =
            self.rx_busca.lock().map(|rx| rx.try_iter().collect()).unwrap_or_default();
        for resp in respostas_busca {
            self.receber_busca(resp);
        }
    }

    /// Recebe as respostas do clima, sem bloquear o quadro. Retorna `true` se o ambiente atual mudou.
    /// No modo Reproduzir, descarta o que chegar: o clima é o do registro.
    pub fn drenar_clima(&mut self) -> bool {
        let mut atualizou = false;
        let chave_atual = self.localidade.chave_cache();
        if self.reproduzindo {
            if let Ok(rx) = self.rx.lock() {
                rx.try_iter().for_each(drop);
            }
            return false;
        }
        if let Ok(rx) = self.rx.lock() {
            while let Ok(resp) = rx.try_recv() {
                if let Some(leitura) = resp.leitura {
                    if resp.chave == chave_atual {
                        self.ambiente = leitura.ambiente;
                        self.hora_leitura = leitura.hora.clone();
                        self.origem = leitura.origem();
                        self.mudou_leitura = true;
                        atualizou = true;
                    }
                    self.cache.insert(resp.chave, (Instant::now(), leitura));
                } else if resp.chave == chave_atual {
                    self.origem = origem_de_reserva(&self.localidade);
                    self.mudou_leitura = true;
                    atualizou = true;
                }
            }
        }
        atualizou
    }

    /// Entrega uma resposta de clima pelo mesmo canal da consulta real, sem rede.
    #[cfg(test)]
    pub(super) fn simular_resposta_do_clima(&self, ambiente: AmbienteLocal, ar_ao_vivo: bool) {
        let leitura = LeituraAoVivo { ambiente, hora: "15:00 - 05/12/26".into(), ar_ao_vivo };
        let _ = self.tx.send(RespostaClimaWorker { chave: self.localidade.chave_cache(), leitura: Some(leitura) });
    }

    /// Cidade com temperatura, umidade e pressão em uso (ex.: `Curitiba, PR · 18°C · 82% · 914 hPa`);
    /// só a cidade enquanto consulta.
    pub fn rotulo_local(&self) -> String {
        match self.origem {
            OrigemLeitura::Carregando => self.localidade.rotulo_curto(),
            _ => format!(
                "{} · {:.0}°C · {:.0}% · {:.0} hPa",
                self.localidade.rotulo_curto(),
                self.ambiente.temperatura_c,
                self.ambiente.umidade_pct,
                self.ambiente.pressao_sup_hpa
            ),
        }
    }

    /// De onde vem o clima em uso: `Online (15:00 - 05/12/26)`, `offline (2024)` ou `consultando...`.
    /// No modo Reproduzir, o selo do sorteio original depois de `Reproduzindo · `.
    pub fn selo_origem(&self) -> (String, CorSelo) {
        let (texto, cor) = self.selo_da_leitura();
        if self.reproduzindo {
            (format!("Reproduzindo · {texto}"), CorSelo::Reproducao)
        } else {
            (texto, cor)
        }
    }

    fn selo_da_leitura(&self) -> (String, CorSelo) {
        match self.origem {
            OrigemLeitura::AoVivo if self.hora_leitura.is_empty() => ("Online".to_string(), CorSelo::Online),
            OrigemLeitura::AoVivo => (format!("Online ({})", self.hora_leitura), CorSelo::Online),
            OrigemLeitura::AoVivoParcial => (format!("Online parcial ({})", self.hora_leitura), CorSelo::Offline),
            OrigemLeitura::ClimaSalvo => {
                let periodo = self.localidade.clima_salvo.as_ref().map_or("", |c| c.periodo.as_str());
                (format!("offline ({periodo})"), CorSelo::Offline)
            }
            OrigemLeitura::Padrao => ("offline (padrão)".to_string(), CorSelo::Offline),
            OrigemLeitura::Carregando => ("consultando...".to_string(), CorSelo::Consultando),
        }
    }

    /// Texto da pílula da barra superior; o selo de origem vai ao lado, com cor própria.
    pub fn rotulo_pilula_topo(&self) -> String {
        format!("Local [L]: {}", self.rotulo_local())
    }
}

#[derive(Deserialize)]
struct OpenMeteoGeoResp {
    results: Option<Vec<OpenMeteoGeoItem>>,
}

#[derive(Deserialize)]
struct OpenMeteoGeoItem {
    name: String,
    latitude: f64,
    longitude: f64,
    elevation: Option<f64>,
    feature_code: Option<String>,
    country_code: Option<String>,
    country: Option<String>,
    admin1: Option<String>,
    admin2: Option<String>,
    population: Option<u64>,
}

#[derive(Deserialize)]
struct OpenMeteoWeatherResp {
    elevation: Option<f64>,
    current: Option<OpenMeteoWeatherCurrent>,
}

#[derive(Deserialize)]
struct OpenMeteoWeatherCurrent {
    /// Início do intervalo de 15 min da leitura, no horário da cidade (`timezone=auto`).
    time: Option<String>,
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

/// Converte a resposta da geocodificação em localidades: só lugares habitados (`PPL*`), os mais
/// populosos primeiro, UF brasileira pelo catálogo e no máximo `MAX_RESULTADOS_BUSCA`. `None` quando
/// o corpo não é a resposta esperada.
fn localidades_da_busca(corpo: &str, ufs_por_nome: &HashMap<String, String>) -> Option<Vec<Localidade>> {
    let resp: OpenMeteoGeoResp = serde_json::from_str(corpo).ok()?;
    let mut habitados: Vec<OpenMeteoGeoItem> = resp
        .results
        .unwrap_or_default()
        .into_iter()
        .filter(|item| item.feature_code.as_deref().is_some_and(|c| c.starts_with("PPL")))
        .collect();
    habitados.sort_by_key(|item| std::cmp::Reverse(item.population.unwrap_or(0)));
    let achadas = habitados
        .into_iter()
        .take(MAX_RESULTADOS_BUSCA)
        .map(|item| {
            let codigo_pais = item.country_code.unwrap_or_default();
            let estado = item.admin1.unwrap_or_default();
            let uf = if codigo_pais == "BR" {
                ufs_por_nome.get(&estado).cloned().unwrap_or_default()
            } else {
                String::new()
            };
            Localidade {
                pais: item.country.unwrap_or_else(|| codigo_pais.clone()),
                codigo_pais,
                estado,
                uf,
                cidade: item.name,
                lat: item.latitude,
                lon: item.longitude,
                altitude_m: item.elevation.unwrap_or(0.0),
                municipio: item.admin2.unwrap_or_default(),
                clima_salvo: None,
            }
        })
        .collect();
    Some(achadas)
}

/// Busca por nome na geocodificação do Open-Meteo (a mesma base que fornece o clima).
fn buscar_cidades(termo: &str, alcance: AlcanceBusca, ufs_por_nome: &HashMap<String, String>) -> Option<Vec<Localidade>> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(TIMEOUT_HTTP)
        .timeout_read(TIMEOUT_HTTP)
        .timeout_write(TIMEOUT_HTTP)
        .build();
    let mut pedido = agent
        .get(URL_GEOCODIFICACAO)
        .query("name", termo)
        .query("count", &PEDIDOS_POR_BUSCA.to_string())
        .query("language", "pt")
        .query("format", "json");
    if alcance == AlcanceBusca::Brasil {
        pedido = pedido.query("countryCode", "BR");
    }
    let corpo = pedido.call().ok()?.into_string().ok()?;
    localidades_da_busca(&corpo, ufs_por_nome)
}

/// Consulta exclusivamente variáveis que atuam dentro do globo:
/// temperatura, umidade relativa, pressão de superfície, altitude e particulados (`pm2_5`, `pm10`, `dust`).
/// Sem vento externo, sem vento solar e sem sismos.
/// `2026-12-05T15:00` → `15:00 - 05/12/26`.
fn formatar_hora_leitura(iso: &str) -> Option<String> {
    let (data, hora) = iso.split_once('T')?;
    let mut partes = data.split('-');
    let (ano, mes, dia) = (partes.next()?, partes.next()?, partes.next()?);
    let ano_curto = ano.get(ano.len().checked_sub(2)?..)?;
    Some(format!("{} - {dia}/{mes}/{ano_curto}", hora.get(..5)?))
}

fn consultar_open_meteo(loc: &Localidade) -> Option<LeituraAoVivo> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(TIMEOUT_HTTP)
        .timeout_read(TIMEOUT_HTTP)
        .timeout_write(TIMEOUT_HTTP)
        .build();

    let url_clima = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.4}&longitude={:.4}&current=temperature_2m,relative_humidity_2m,surface_pressure&timezone=auto",
        loc.lat, loc.lon
    );
    let corpo_clima = agent.get(&url_clima).call().ok()?.into_string().ok()?;
    let clima: OpenMeteoWeatherResp = serde_json::from_str(&corpo_clima).ok()?;
    let atual = clima.current?;
    let hora = atual.time.as_deref().and_then(formatar_hora_leitura).unwrap_or_default();

    // Base de reserva: o que a API não trouxer (por exemplo, a poeira) fica com o clima salvo.
    let mut amb = ambiente_de_reserva(loc);
    amb.altitude_m = clima.elevation.unwrap_or(loc.altitude_m);
    if let Some(t) = atual.temperature_2m {
        amb.temperatura_c = t;
    }
    if let Some(rh) = atual.relative_humidity_2m {
        amb.umidade_pct = rh;
    }
    if let Some(p) = atual.surface_pressure {
        amb.pressao_sup_hpa = p;
    }

    // Qualidade do ar / poeira (best-effort: se falhar, mantém o clima ao vivo e a poeira de reserva).
    let url_ar = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={:.4}&longitude={:.4}&current=pm2_5,pm10,dust",
        loc.lat, loc.lon
    );
    let mut ar_ao_vivo = false;
    if let Ok(resp_ar) = agent.get(&url_ar).call()
        && let Ok(corpo_ar) = resp_ar.into_string()
        && let Ok(ar) = serde_json::from_str::<OpenMeteoAirResp>(&corpo_ar)
        && let Some(c_ar) = ar.current
    {
        ar_ao_vivo = true;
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

    Some(LeituraAoVivo { ambiente: amb, hora, ar_ao_vivo })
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

    /// Itens reais de `geocoding-api.open-meteo.com` (05/12/2026), juntos numa resposta: uma montanha,
    /// uma cidade estrangeira pequena sem UF conhecida e um distrito brasileiro mais populoso.
    const RESPOSTA_REAL: &str = r#"{"results":[
        {"id":11268393,"name":"Monte Verde","latitude":20.23547,"longitude":-98.85956,"elevation":2844.0,"feature_code":"MT","country_code":"MX","country":"México","admin1":"Hidalgo"},
        {"id":8885001,"name":"Curitiba","latitude":19.10498,"longitude":-98.28768,"elevation":2191.0,"feature_code":"PPL","country_code":"MX","country":"México","admin1":"Puebla","admin2":"Coronango","population":75},
        {"id":6317637,"name":"Monte Verde","latitude":-22.86417,"longitude":-46.035,"elevation":1551.0,"feature_code":"PPLL","country_code":"BR","country":"Brasil","admin1":"Minas Gerais","admin2":"Camanducaia","population":4132}
    ],"generationtime_ms":0.25}"#;

    #[test]
    fn busca_le_resposta_real_e_filtra_lugares_habitados() {
        let ufs = CatalogoLocalidades::carregar().ufs_brasileiras_por_nome();
        let achadas = localidades_da_busca(RESPOSTA_REAL, &ufs).expect("resposta válida");
        assert_eq!(achadas.len(), 2, "a montanha (MT) tinha que sair");
        assert_eq!(achadas[0].municipio, "Camanducaia", "o mais populoso vem primeiro");

        let mv = &achadas[0];
        assert_eq!((mv.cidade.as_str(), mv.uf.as_str(), mv.municipio.as_str()), ("Monte Verde", "MG", "Camanducaia"));
        assert_eq!((mv.codigo_pais.as_str(), mv.pais.as_str(), mv.estado.as_str()), ("BR", "Brasil", "Minas Gerais"));
        assert_eq!((mv.lat, mv.lon, mv.altitude_m), (-22.86417, -46.035, 1551.0));
        assert_eq!(mv.rotulo_curto(), "Monte Verde, MG");

        let mx = &achadas[1];
        assert_eq!((mx.uf.as_str(), mx.estado.as_str()), ("", "Puebla"));
        assert_eq!(mx.rotulo_curto(), "Curitiba, MX");

        assert_eq!(localidades_da_busca(r#"{"generationtime_ms":0.18}"#, &ufs), Some(Vec::new()));
        assert_eq!(localidades_da_busca("<html>erro</html>", &ufs), None);
    }

    #[test]
    fn resposta_de_busca_velha_e_descartada() {
        let mut estado = EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        let ufs = estado.catalogo.ufs_brasileiras_por_nome();
        let achadas = localidades_da_busca(RESPOSTA_REAL, &ufs);

        estado.geracao_busca = 7;
        estado.busca = EstadoBusca::Carregando;
        estado.receber_busca(RespostaBuscaWorker { geracao: 6, resultado: achadas.clone() });
        assert_eq!(estado.busca, EstadoBusca::Carregando, "resposta da geração 6 chegou depois da 7 ter começado");

        estado.receber_busca(RespostaBuscaWorker { geracao: 7, resultado: achadas.clone() });
        assert_eq!(estado.busca, EstadoBusca::Resultados(achadas.unwrap()));

        estado.geracao_busca = 8;
        estado.receber_busca(RespostaBuscaWorker { geracao: 8, resultado: Some(Vec::new()) });
        assert_eq!(estado.busca, EstadoBusca::Nenhum);
        estado.geracao_busca = 9;
        estado.receber_busca(RespostaBuscaWorker { geracao: 9, resultado: None });
        assert_eq!(estado.busca, EstadoBusca::Erro);

        estado.limpar_busca();
        assert_eq!(estado.busca, EstadoBusca::Vazia);
        assert_eq!(estado.geracao_busca, 10, "limpar invalida a resposta que ainda estiver a caminho");
    }

    #[test]
    #[ignore = "usa a internet: cargo test -- --ignored busca_real"]
    fn busca_real_no_open_meteo_encontra_distrito_brasileiro() {
        let ufs = CatalogoLocalidades::carregar().ufs_brasileiras_por_nome();
        let achadas = buscar_cidades("Monte Verde", AlcanceBusca::Brasil, &ufs).expect("API respondeu");
        assert!(achadas.iter().all(|l| l.codigo_pais == "BR"));
        assert!(achadas.iter().any(|l| l.uf == "MG" && l.municipio == "Camanducaia"), "{achadas:?}");
    }

    #[test]
    fn catalogo_tem_clima_salvo_plausivel_em_todas_as_cidades() {
        for l in CatalogoLocalidades::carregar().todas() {
            let c = l.clima_salvo.as_ref().unwrap_or_else(|| panic!("{} sem clima salvo", l.cidade));
            assert!((-30.0..=40.0).contains(&c.temperatura_c), "{}: {} °C", l.cidade, c.temperatura_c);
            assert!((5.0..=100.0).contains(&c.umidade_pct), "{}: {}%", l.cidade, c.umidade_pct);
            for (nome, v) in [("PM2.5", c.pm2_5_ug_m3), ("PM10", c.pm10_ug_m3), ("poeira", c.poeira_ug_m3)] {
                assert!((0.0..=500.0).contains(&v), "{}: {nome} {v}", l.cidade);
            }
            let pela_altitude = AmbienteLocal::padrao_na_altitude(l.lat, l.lon, l.altitude_m).pressao_sup_hpa;
            assert!(
                (c.pressao_sup_hpa - pela_altitude).abs() < 60.0,
                "{}: {} hPa salvos contra {pela_altitude:.0} hPa pela altitude",
                l.cidade,
                c.pressao_sup_hpa
            );
            assert!(!c.periodo.is_empty() && !c.fonte.is_empty(), "{} sem período ou fonte", l.cidade);
        }
    }

    #[test]
    fn reserva_usa_clima_salvo_ou_padrao() {
        let mut estado = EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        let inicial = estado.localidade.cidade.clone();
        let do_catalogo = estado.catalogo.todas().iter().find(|l| l.cidade != inicial).cloned().unwrap();
        let salvo = do_catalogo.clima_salvo.clone().expect("cidade do catálogo tem clima salvo");
        let reserva = ambiente_de_reserva(&do_catalogo);
        assert_eq!(
            (reserva.temperatura_c, reserva.umidade_pct, reserva.pressao_sup_hpa, reserva.pm10_ug_m3),
            (salvo.temperatura_c, salvo.umidade_pct, salvo.pressao_sup_hpa, salvo.pm10_ug_m3)
        );

        // Falha da consulta ao vivo, sem depender da rede: a resposta vazia entra pelo canal.
        estado.localidade = do_catalogo.clone();
        estado.tx.send(RespostaClimaWorker { chave: do_catalogo.chave_cache(), leitura: None }).unwrap();
        estado.drenar_clima();
        assert_eq!(estado.origem, OrigemLeitura::ClimaSalvo);

        let da_busca = Localidade {
            cidade: "Vila Nova".into(),
            lat: -10.0,
            lon: -40.0,
            altitude_m: 500.0,
            municipio: String::new(),
            clima_salvo: None,
            ..do_catalogo
        };
        estado.localidade = da_busca.clone();
        estado.tx.send(RespostaClimaWorker { chave: da_busca.chave_cache(), leitura: None }).unwrap();
        estado.drenar_clima();
        assert_eq!(estado.origem, OrigemLeitura::Padrao);
        assert_eq!(ambiente_de_reserva(&da_busca), AmbienteLocal::padrao_na_altitude(-10.0, -40.0, 500.0));
    }

    #[test]
    fn selo_mostra_online_com_hora_e_offline_com_periodo() {
        assert_eq!(formatar_hora_leitura("2026-12-05T15:00").as_deref(), Some("15:00 - 05/12/26"));
        assert_eq!(formatar_hora_leitura("lixo"), None);

        let mut estado = EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        let cidade = estado.localidade.rotulo_curto();
        estado.origem = OrigemLeitura::Carregando;
        assert_eq!(estado.selo_origem(), ("consultando...".to_string(), CorSelo::Consultando));
        assert_eq!(estado.rotulo_local(), cidade, "sem temperatura enquanto consulta");

        estado.origem = OrigemLeitura::ClimaSalvo;
        assert_eq!(estado.selo_origem(), ("offline (2024)".to_string(), CorSelo::Offline));
        estado.origem = OrigemLeitura::Padrao;
        assert_eq!(estado.selo_origem(), ("offline (padrão)".to_string(), CorSelo::Offline));

        estado.origem = OrigemLeitura::AoVivo;
        estado.hora_leitura = "15:00 - 05/12/26".into();
        assert_eq!(estado.selo_origem(), ("Online (15:00 - 05/12/26)".to_string(), CorSelo::Online));
        estado.ambiente.temperatura_c = 28.4;
        estado.ambiente.umidade_pct = 40.0;
        estado.ambiente.pressao_sup_hpa = 917.1;
        assert_eq!(estado.rotulo_local(), format!("{cidade} · 28°C · 40% · 917 hPa"));
    }

    #[test]
    fn qualidade_do_ar_salva_nao_conta_como_ao_vivo() {
        let mut estado = EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        let inicial = estado.localidade.cidade.clone();
        estado.localidade = estado.catalogo.todas().iter().find(|l| l.cidade != inicial).cloned().unwrap();
        let clima = ambiente_de_reserva(&estado.localidade);

        estado.simular_resposta_do_clima(clima, false);
        estado.drenar_clima();
        assert_eq!(estado.origem, OrigemLeitura::AoVivoParcial);
        assert_eq!(estado.selo_origem(), ("Online parcial (15:00 - 05/12/26)".to_string(), CorSelo::Offline));

        estado.simular_resposta_do_clima(clima, true);
        estado.drenar_clima();
        assert_eq!(estado.selo_origem().1, CorSelo::Online);
    }

    #[test]
    fn desistir_da_consulta_assume_a_reserva_e_aceita_resposta_tardia() {
        let mut estado = EstadoLocalidadeSorteio::iniciar_com_cidade_br_aleatoria();
        let inicial = estado.localidade.cidade.clone();
        estado.localidade = estado.catalogo.todas().iter().find(|l| l.cidade != inicial).cloned().unwrap();
        estado.origem = OrigemLeitura::Carregando;
        estado.desistir_da_consulta();
        assert_eq!(estado.origem, OrigemLeitura::ClimaSalvo);

        estado.simular_resposta_do_clima(ambiente_de_reserva(&estado.localidade), true);
        assert!(estado.drenar_clima());
        assert_eq!(estado.origem, OrigemLeitura::AoVivo);
    }

    #[test]
    fn catalogo_navega_pais_estado_cidade() {
        let cat = CatalogoLocalidades::carregar();
        let paises = cat.paises();
        assert_eq!(paises[0], ("BR".to_string(), "Brasil".to_string()));
        assert_eq!(paises.len(), 15);
        assert!(paises[1..].windows(2).all(|p| p[0].1 <= p[1].1), "estrangeiros em ordem alfabética");

        let estados_br = cat.estados("BR");
        assert_eq!(estados_br.len(), 27);
        assert!(estados_br.contains(&("MG".to_string(), "Minas Gerais".to_string())));

        let cidades_mg = cat.cidades("BR", "MG");
        assert!(!cidades_mg.is_empty());
        assert!(cidades_mg.iter().all(|c| c.uf == "MG" && c.codigo_pais == "BR"));
        assert!(cidades_mg.windows(2).all(|c| c[0].cidade <= c[1].cidade));

        assert_eq!(cat.ufs_brasileiras_por_nome().get("Minas Gerais").map(String::as_str), Some("MG"));
    }
}
