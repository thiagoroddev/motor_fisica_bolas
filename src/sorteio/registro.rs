//! Registro de cada sorteio e leitura para o modo Reproduzir (TASK-BG-009).
//!
//! O registro guarda todas as entradas de uma rodada. No topo fica o que é comum aos globos:
//! passo, regra da largada, localidade, leitura do clima, ambiente e modo de física. Em cada
//! globo ficam a semente, o tick do início e o resultado. Com a física determinística, essas
//! entradas refazem o sorteio; a conferência do resultado avisa quando o registro é de outra versão
//! da física ou da configuração.
//!
//! A rpm não é entrada: fora do sandbox (que ainda não existe) ela é sempre a padrão do
//! `globo_stresa.json`, que o `config_id` confere.
//!
//! Os `f64` vão pelos bits em hexadecimal, com o decimal ao lado só para leitura: o `serde_json`
//! do projeto não liga `float_roundtrip`, e um bit muda o sorteio. A semente vai em texto decimal,
//! para um verificador em JavaScript (E9) não perder precisão.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::localidade::{Localidade, OrigemLeitura};
use super::multi_globo::MAX_GLOBOS;
use crate::physics::ambiente::{AmbienteLocal, ModoFisicaAmbiental};

/// Versão do formato do arquivo; um registro de formato desconhecido é recusado na leitura.
pub const FORMATO: u32 = 1;
/// Onde o app grava os registros (fora do git).
pub const PASTA: &str = "telemetry/sorteios";
/// Cópia do registro mais recente, lida por `--reproduzir` sem arquivo.
pub const ULTIMO: &str = "telemetry/sorteios/ultimo.json";
const NOME_ULTIMO: &str = "ultimo.json";
/// O mesmo texto que o núcleo embute em `carregar_config`.
const CONFIG_GLOBO: &str = include_str!("../../assets/sorteio/globo_stresa.json");

/// `f64` gravado pelos bits (canônico) e pelo valor decimal (só leitura humana).
#[derive(Debug, Clone, Copy)]
pub struct F64Exato(pub f64);

impl PartialEq for F64Exato {
    fn eq(&self, outro: &Self) -> bool {
        self.0.to_bits() == outro.0.to_bits()
    }
}

impl Serialize for F64Exato {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Forma {
            bits: String,
            valor: f64,
        }
        Forma { bits: format!("{:016x}", self.0.to_bits()), valor: self.0 }.serialize(s)
    }
}

impl<'de> Deserialize<'de> for F64Exato {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        /// O `valor` é ignorado na leitura: só os bits reconstroem o número exato.
        #[derive(Deserialize)]
        struct Forma {
            bits: String,
        }
        let forma = Forma::deserialize(d)?;
        if forma.bits.len() != 16 {
            return Err(serde::de::Error::custom(format!("bits com {} dígitos, esperado 16: {}", forma.bits.len(), forma.bits)));
        }
        u64::from_str_radix(&forma.bits, 16)
            .map(|b| F64Exato(f64::from_bits(b)))
            .map_err(|e| serde::de::Error::custom(format!("bits inválidos {}: {e}", forma.bits)))
    }
}

/// Semente `u64` em texto decimal.
mod u64_em_texto {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &u64, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(v)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
        let texto = String::deserialize(d)?;
        texto.parse().map_err(|e| serde::de::Error::custom(format!("semente {texto}: {e}")))
    }
}

/// O passo da simulação usado: o subpasso e quantos subpassos cabem num tick do app.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Passo {
    pub subpasso_s: F64Exato,
    pub subpassos_por_tick: u32,
}

/// De onde veio o clima do sorteio original e a hora da leitura (vazia fora da leitura ao vivo).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Leitura {
    pub origem: OrigemLeitura,
    pub hora: String,
}

/// Os 9 valores do `AmbienteLocal`, pelos bits.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct AmbienteGravado {
    pub latitude_deg: F64Exato,
    pub longitude_deg: F64Exato,
    pub altitude_m: F64Exato,
    pub temperatura_c: F64Exato,
    pub pressao_sup_hpa: F64Exato,
    pub umidade_pct: F64Exato,
    pub pm2_5_ug_m3: F64Exato,
    pub pm10_ug_m3: F64Exato,
    pub poeira_ug_m3: F64Exato,
}

impl From<AmbienteLocal> for AmbienteGravado {
    fn from(a: AmbienteLocal) -> Self {
        Self {
            latitude_deg: F64Exato(a.latitude_deg),
            longitude_deg: F64Exato(a.longitude_deg),
            altitude_m: F64Exato(a.altitude_m),
            temperatura_c: F64Exato(a.temperatura_c),
            pressao_sup_hpa: F64Exato(a.pressao_sup_hpa),
            umidade_pct: F64Exato(a.umidade_pct),
            pm2_5_ug_m3: F64Exato(a.pm2_5_ug_m3),
            pm10_ug_m3: F64Exato(a.pm10_ug_m3),
            poeira_ug_m3: F64Exato(a.poeira_ug_m3),
        }
    }
}

impl From<AmbienteGravado> for AmbienteLocal {
    fn from(a: AmbienteGravado) -> Self {
        Self {
            latitude_deg: a.latitude_deg.0,
            longitude_deg: a.longitude_deg.0,
            altitude_m: a.altitude_m.0,
            temperatura_c: a.temperatura_c.0,
            pressao_sup_hpa: a.pressao_sup_hpa.0,
            umidade_pct: a.umidade_pct.0,
            pm2_5_ug_m3: a.pm2_5_ug_m3.0,
            pm10_ug_m3: a.pm10_ug_m3.0,
            poeira_ug_m3: a.poeira_ug_m3.0,
        }
    }
}

/// Um globo da rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GloboGravado {
    /// Posição do globo no app original (informativo: a reprodução monta os globos na ordem).
    pub indice: usize,
    /// O que o globo recebeu, sem a mistura.
    #[serde(with = "u64_em_texto")]
    pub semente: u64,
    /// Hash curto da semente, o mesmo do cartão `[I]` (informativo).
    pub semente_auditoria: String,
    /// Ticks em carga até o início pedido. A reprodução só o usa com a regra da largada desligada,
    /// quando o globo nunca fica parado nos tubos.
    pub inicio_no_tick: Option<u64>,
    /// Números sorteados; nulo enquanto o sorteio corre ou se ele foi interrompido.
    pub resultado: Option<Vec<usize>>,
}

/// O arquivo de uma rodada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegistroSorteio {
    pub formato: u32,
    /// FNV-1a 64 do `globo_stresa.json`: registro de outra configuração é avisado.
    pub config_id: String,
    pub app_versao: String,
    pub gravado_em_unix_ms: u64,
    pub passo: Passo,
    pub congelar_carga_ate_o_inicio: bool,
    pub localidade: Localidade,
    pub leitura: Leitura,
    pub ambiente: AmbienteGravado,
    pub modo_fisica: ModoFisicaAmbiental,
    pub globos: Vec<GloboGravado>,
}

/// O que os globos de uma rodada têm em comum.
#[derive(Debug, Clone)]
pub struct EntradasComuns {
    pub passo: Passo,
    pub congelar_carga_ate_o_inicio: bool,
    pub localidade: Localidade,
    pub leitura: Leitura,
    pub ambiente: AmbienteGravado,
    pub modo_fisica: ModoFisicaAmbiental,
}

impl EntradasComuns {
    /// Mesma física, bit a bit: só assim dois globos dividem um registro.
    fn mesma_fisica(&self, registro: &RegistroSorteio) -> bool {
        self.passo == registro.passo
            && self.congelar_carga_ate_o_inicio == registro.congelar_carga_ate_o_inicio
            && self.ambiente == registro.ambiente
            && self.modo_fisica == registro.modo_fisica
    }
}

/// Identificador da configuração do globo embutida neste app.
pub fn config_id() -> String {
    format!("{:016x}", fnv1a64(CONFIG_GLOBO.as_bytes()))
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Um registro a gravar: no arquivo da rodada e, se for a rodada mais nova, em `ultimo.json`.
#[derive(Debug, Clone)]
pub struct Escrita {
    pub nome: String,
    pub registro: RegistroSorteio,
    pub ultimo: bool,
}

struct RodadaAberta {
    numero: u64,
    nome: String,
    registro: RegistroSorteio,
    /// Montagem de cada globo do registro, na mesma ordem.
    montagens: Vec<u64>,
}

/// Junta os globos em rodadas e diz o que gravar. Não toca o disco: a escrita fica no `Update`.
#[derive(Default)]
pub struct Gravador {
    abertas: Vec<RodadaAberta>,
    rodadas: u64,
    escritas: Vec<Escrita>,
}

impl Gravador {
    /// Um globo saiu dos tubos. Entra na rodada aberta mais nova se ela tiver a mesma física e ainda
    /// não tiver esse índice; senão abre outra. Grava já, para o registro sobreviver a um fechamento
    /// no meio do sorteio.
    pub fn largou(&mut self, montagem: u64, comuns: EntradasComuns, globo: GloboGravado, agora_unix_ms: u64) {
        let cabe = self.abertas.last().is_some_and(|r| {
            comuns.mesma_fisica(&r.registro) && r.registro.globos.iter().all(|g| g.indice != globo.indice)
        });
        if !cabe {
            self.rodadas += 1;
            self.abertas.push(RodadaAberta {
                numero: self.rodadas,
                nome: format!("sorteio-{agora_unix_ms}-{}-{}.json", std::process::id(), self.rodadas),
                registro: RegistroSorteio {
                    formato: FORMATO,
                    config_id: config_id(),
                    app_versao: env!("CARGO_PKG_VERSION").to_string(),
                    gravado_em_unix_ms: agora_unix_ms,
                    passo: comuns.passo,
                    congelar_carga_ate_o_inicio: comuns.congelar_carga_ate_o_inicio,
                    localidade: comuns.localidade,
                    leitura: comuns.leitura,
                    ambiente: comuns.ambiente,
                    modo_fisica: comuns.modo_fisica,
                    globos: Vec::new(),
                },
                montagens: Vec::new(),
            });
        }
        let idx = self.abertas.len() - 1;
        let rodada = &mut self.abertas[idx];
        rodada.registro.globos.push(globo);
        rodada.montagens.push(montagem);
        self.escrever(idx);
    }

    /// O globo terminou: completa o resultado.
    pub fn terminou(&mut self, montagem: u64, resultado: Vec<usize>) {
        if let Some((idx, k)) = self.achar(montagem) {
            self.abertas[idx].registro.globos[k].resultado = Some(resultado);
            self.escrever(idx);
        }
    }

    /// Tira da memória as rodadas em que todo globo terminou ou foi remontado (`vivas` são as
    /// montagens que ainda existem no app).
    pub fn podar(&mut self, vivas: &[u64]) {
        self.abertas.retain(|r| {
            r.registro
                .globos
                .iter()
                .zip(&r.montagens)
                .any(|(g, m)| g.resultado.is_none() && vivas.contains(m))
        });
    }

    /// O que gravar desde a última chamada, na ordem.
    pub fn tirar_escritas(&mut self) -> Vec<Escrita> {
        std::mem::take(&mut self.escritas)
    }

    fn achar(&self, montagem: u64) -> Option<(usize, usize)> {
        self.abertas
            .iter()
            .enumerate()
            .find_map(|(idx, r)| r.montagens.iter().position(|&m| m == montagem).map(|k| (idx, k)))
    }

    fn escrever(&mut self, idx: usize) {
        let rodada = &self.abertas[idx];
        self.escritas.push(Escrita {
            nome: rodada.nome.clone(),
            registro: rodada.registro.clone(),
            ultimo: rodada.numero == self.rodadas,
        });
    }
}

/// Grava o registro na pasta e, se for o mais novo, também em `ultimo.json`.
pub fn gravar(pasta: &Path, escrita: &Escrita) -> std::io::Result<PathBuf> {
    std::fs::create_dir_all(pasta)?;
    let texto = serde_json::to_string_pretty(&escrita.registro)?;
    let caminho = pasta.join(&escrita.nome);
    escrever_atomico(&caminho, &texto)?;
    if escrita.ultimo {
        escrever_atomico(&pasta.join(NOME_ULTIMO), &texto)?;
    }
    Ok(caminho)
}

/// Escreve num temporário da mesma pasta e troca o nome de uma vez (`rename`): um fechamento no meio
/// da escrita nunca deixa o arquivo final truncado (RG-002-A05). O pid no nome do temporário separa
/// duas janelas do sorteio gravando o mesmo `ultimo.json`. Sem `sync_all`: protege do fechamento do
/// processo, não de queda de energia.
fn escrever_atomico(caminho: &Path, texto: &str) -> std::io::Result<()> {
    let mut temporario = caminho.as_os_str().to_owned();
    temporario.push(format!(".{}.tmp", std::process::id()));
    std::fs::write(&temporario, texto)?;
    std::fs::rename(&temporario, caminho)
}

/// Lê e valida um registro do disco.
pub fn ler(caminho: &Path) -> Result<RegistroSorteio, String> {
    let texto = std::fs::read_to_string(caminho).map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
    ler_texto(&texto)
}

/// Valida o formato antes do resto, para a mensagem dizer o que está errado.
pub fn ler_texto(texto: &str) -> Result<RegistroSorteio, String> {
    let valor: serde_json::Value = serde_json::from_str(texto).map_err(|e| format!("não é um JSON válido: {e}"))?;
    match valor.get("formato").and_then(serde_json::Value::as_u64) {
        Some(n) if n == u64::from(FORMATO) => {}
        Some(n) => return Err(format!("registro no formato {n}; este app lê o formato {FORMATO}")),
        None => return Err("registro sem o campo \"formato\"".to_string()),
    }
    let registro: RegistroSorteio = serde_json::from_value(valor).map_err(|e| format!("registro inválido: {e}"))?;
    if registro.globos.is_empty() || registro.globos.len() > MAX_GLOBOS {
        return Err(format!("registro com {} globos; o app aceita de 1 a {MAX_GLOBOS}", registro.globos.len()));
    }
    let subpasso = registro.passo.subpasso_s.0;
    if registro.passo.subpassos_por_tick == 0 || !subpasso.is_finite() || subpasso <= 0.0 {
        return Err("registro com passo inválido".to_string());
    }
    if let Some((campo, valor)) = primeiro_nao_finito(&registro.ambiente) {
        return Err(format!("registro com ambiente inválido: {campo} não é finito (bits {:016x})", valor.to_bits()));
    }
    Ok(registro)
}

/// O primeiro dos 9 valores do ambiente que é NaN ou infinito (RG-002-A01). Os limites do núcleo
/// usam `clamp`, que deixa NaN passar, e um NaN vira a física inteira em NaN sem aviso.
fn primeiro_nao_finito(a: &AmbienteGravado) -> Option<(&'static str, f64)> {
    [
        ("latitude_deg", a.latitude_deg),
        ("longitude_deg", a.longitude_deg),
        ("altitude_m", a.altitude_m),
        ("temperatura_c", a.temperatura_c),
        ("pressao_sup_hpa", a.pressao_sup_hpa),
        ("umidade_pct", a.umidade_pct),
        ("pm2_5_ug_m3", a.pm2_5_ug_m3),
        ("pm10_ug_m3", a.pm10_ug_m3),
        ("poeira_ug_m3", a.poeira_ug_m3),
    ]
    .into_iter()
    .find(|(_, v)| !v.0.is_finite())
    .map(|(campo, v)| (campo, v.0))
}

/// O resultado da reprodução de um globo comparado ao gravado.
#[derive(Debug, Clone, PartialEq)]
pub enum Conferencia {
    Confere,
    Diverge { esperado: Vec<usize>, obtido: Vec<usize> },
    /// O sorteio original foi interrompido antes do fim.
    SemResultadoGravado,
}

pub fn conferir(esperado: Option<&[usize]>, obtido: &[usize]) -> Conferencia {
    match esperado {
        None => Conferencia::SemResultadoGravado,
        Some(e) if e == obtido => Conferencia::Confere,
        Some(e) => Conferencia::Diverge { esperado: e.to_vec(), obtido: obtido.to_vec() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn localidade() -> Localidade {
        Localidade {
            pais: "Brasil".into(),
            codigo_pais: "BR".into(),
            estado: "Paraíba".into(),
            uf: "PB".into(),
            cidade: "João Pessoa".into(),
            lat: -7.115,
            lon: -34.863,
            altitude_m: 47.0,
            municipio: String::new(),
            clima_salvo: None,
        }
    }

    /// Valores difíceis para o decimal: soma inexata, zero negativo, subnormal e João Pessoa.
    fn ambiente_dificil() -> AmbienteLocal {
        AmbienteLocal {
            latitude_deg: -7.115,
            longitude_deg: -34.863,
            altitude_m: -0.0,
            temperatura_c: 0.1 + 0.2,
            pressao_sup_hpa: 1008.3000000000001,
            umidade_pct: 78.43,
            pm2_5_ug_m3: f64::MIN_POSITIVE / 3.0,
            pm10_ug_m3: 1.0 / 3.0,
            poeira_ug_m3: 12.700000000000001,
        }
    }

    fn comuns(ambiente: AmbienteLocal) -> EntradasComuns {
        EntradasComuns {
            passo: Passo { subpasso_s: F64Exato(1.0 / 240.0 / 4.0), subpassos_por_tick: 4 },
            congelar_carga_ate_o_inicio: true,
            localidade: localidade(),
            leitura: Leitura { origem: OrigemLeitura::AoVivo, hora: "15:00 - 05/12/26".into() },
            ambiente: ambiente.into(),
            modo_fisica: ModoFisicaAmbiental::default(),
        }
    }

    fn globo(indice: usize, semente: u64) -> GloboGravado {
        GloboGravado {
            indice,
            semente,
            semente_auditoria: "abc123".into(),
            inicio_no_tick: Some(301),
            resultado: Some(vec![31, 24, 51, 40, 41, 56]),
        }
    }

    fn registro() -> RegistroSorteio {
        let mut g = Gravador::default();
        g.largou(1, comuns(ambiente_dificil()), globo(0, u64::MAX), 1_796_783_146_184);
        g.tirar_escritas().pop().expect("escrita").registro
    }

    #[test]
    fn ida_e_volta_preserva_os_bits() {
        let original = registro();
        let texto = serde_json::to_string_pretty(&original).expect("serializa");
        assert!(texto.contains(&format!("\"bits\": \"{:016x}\"", (0.1_f64 + 0.2).to_bits())), "f64 vai pelos bits");
        assert!(texto.contains("\"semente\": \"18446744073709551615\""), "semente em texto decimal");
        let lido = ler_texto(&texto).expect("lê o que gravou");
        let bits = |a: AmbienteGravado| {
            let a = AmbienteLocal::from(a);
            [a.latitude_deg, a.longitude_deg, a.altitude_m, a.temperatura_c, a.pressao_sup_hpa, a.umidade_pct, a.pm2_5_ug_m3, a.pm10_ug_m3, a.poeira_ug_m3]
                .map(f64::to_bits)
        };
        let esperado = AmbienteGravado::from(ambiente_dificil());
        assert_eq!(bits(lido.ambiente), bits(esperado), "os 9 valores do ambiente, bit a bit");
        assert_eq!(lido.passo, original.passo);
        assert_eq!(lido.globos, original.globos, "semente, início e resultado");
        assert_eq!(lido.leitura, original.leitura);
        assert_eq!(lido.localidade.cidade, "João Pessoa");
        assert_eq!(lido.config_id, config_id());
        assert_eq!(lido.congelar_carga_ate_o_inicio, original.congelar_carga_ate_o_inicio);
        assert_eq!(lido.modo_fisica, original.modo_fisica);
    }

    #[test]
    fn leitura_recusa_formato_desconhecido_e_lixo() {
        let mut valor = serde_json::to_value(registro()).expect("serializa");
        valor["formato"] = 2.into();
        let erro = ler_texto(&valor.to_string()).expect_err("formato 2");
        assert!(erro.contains("formato 2"), "{erro}");
        assert!(ler_texto("isto não é JSON").is_err());
        valor["formato"] = FORMATO.into();
        valor["globos"] = serde_json::json!([]);
        assert!(ler_texto(&valor.to_string()).expect_err("sem globos").contains("0 globos"));
        valor = serde_json::to_value(registro()).expect("serializa");
        valor["ambiente"]["temperatura_c"]["bits"] = "zz".into();
        assert!(ler_texto(&valor.to_string()).is_err(), "bits inválidos");
    }

    /// RG-002-A01: NaN e infinitos no ambiente envenenariam a física (o `clamp` do núcleo deixa NaN
    /// passar). Cada um dos 9 campos, com cada valor não finito, é recusado e nomeado na mensagem.
    #[test]
    fn leitura_recusa_ambiente_nao_finito() {
        let valido = serde_json::to_value(registro()).expect("serializa");
        let campos = [
            "latitude_deg",
            "longitude_deg",
            "altitude_m",
            "temperatura_c",
            "pressao_sup_hpa",
            "umidade_pct",
            "pm2_5_ug_m3",
            "pm10_ug_m3",
            "poeira_ug_m3",
        ];
        for campo in campos {
            for nao_finito in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let bits = format!("{:016x}", nao_finito.to_bits());
                let mut valor = valido.clone();
                valor["ambiente"][campo]["bits"] = bits.clone().into();
                let erro = ler_texto(&valor.to_string()).expect_err(&format!("{campo} = {nao_finito} deveria ser recusado"));
                assert!(erro.contains(campo) && erro.contains(&bits), "{campo} = {nao_finito}: {erro}");
            }
        }
        assert!(ler_texto(&valido.to_string()).is_ok(), "o registro de base é válido");
    }

    #[test]
    fn gravador_abre_na_largada_e_completa_no_fim() {
        let mut g = Gravador::default();
        let mut sem_resultado = globo(0, 11);
        sem_resultado.resultado = None;
        g.largou(1, comuns(ambiente_dificil()), sem_resultado.clone(), 100);
        let na_largada = g.tirar_escritas();
        assert_eq!(na_largada.len(), 1, "grava já na largada");
        assert!(na_largada[0].ultimo && na_largada[0].registro.globos[0].resultado.is_none());
        let nome = na_largada[0].nome.clone();

        sem_resultado.indice = 1;
        sem_resultado.semente = 22;
        g.largou(2, comuns(ambiente_dificil()), sem_resultado.clone(), 101);
        g.terminou(1, vec![1, 2, 3, 4, 5, 6]);
        g.podar(&[1, 2]);
        g.terminou(2, vec![7, 8, 9, 10, 11, 12]);
        let escritas = g.tirar_escritas();
        let fim = &escritas.last().expect("escrita do fim").registro;
        assert!(escritas.iter().all(|e| e.nome == nome), "os dois globos na mesma rodada");
        assert_eq!(fim.globos.iter().map(|x| x.semente).collect::<Vec<_>>(), vec![11, 22]);
        assert_eq!(fim.globos[0].resultado, Some(vec![1, 2, 3, 4, 5, 6]));
        assert_eq!(fim.globos[1].resultado, Some(vec![7, 8, 9, 10, 11, 12]));
        g.podar(&[1, 2]);

        // Mesmo índice de novo: rodada nova. Outra física: rodada nova.
        sem_resultado.indice = 0;
        g.largou(3, comuns(ambiente_dificil()), sem_resultado.clone(), 200);
        sem_resultado.indice = 1;
        g.largou(4, comuns(AmbienteLocal::default()), sem_resultado, 200);
        let nomes: Vec<String> = g.tirar_escritas().into_iter().map(|e| e.nome).collect();
        assert_eq!(nomes.len(), 2);
        assert!(nomes[0] != nome && nomes[1] != nomes[0], "{nomes:?}");
    }

    #[test]
    fn podar_guarda_rodada_com_globo_ainda_sorteando() {
        let mut g = Gravador::default();
        let mut sem_resultado = globo(0, 11);
        sem_resultado.resultado = None;
        g.largou(1, comuns(ambiente_dificil()), sem_resultado.clone(), 100);
        sem_resultado.indice = 1;
        g.largou(2, comuns(ambiente_dificil()), sem_resultado, 100);
        g.terminou(1, vec![1, 2, 3, 4, 5, 6]);
        g.podar(&[1, 2]);
        g.tirar_escritas();
        g.terminou(2, vec![7, 8, 9, 10, 11, 12]);
        assert_eq!(g.tirar_escritas().len(), 1, "o globo 2 ainda achou a rodada");
        // Globo remontado antes do fim (montagem 2 sumiu): a rodada sai da memória.
        let mut outro = globo(0, 33);
        outro.resultado = None;
        g.largou(5, comuns(ambiente_dificil()), outro, 300);
        g.podar(&[]);
        g.terminou(5, vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(g.tirar_escritas().len(), 1, "só a escrita da largada");
    }

    #[test]
    fn conferencia_confere_e_diverge() {
        let gravado = [31, 24, 51, 40, 41, 56];
        assert_eq!(conferir(Some(&gravado), &gravado), Conferencia::Confere);
        let trocado = [31, 24, 51, 40, 41, 57];
        assert_eq!(
            conferir(Some(&gravado), &trocado),
            Conferencia::Diverge { esperado: gravado.to_vec(), obtido: trocado.to_vec() }
        );
        assert_eq!(conferir(None, &gravado), Conferencia::SemResultadoGravado);
    }

    #[test]
    fn grava_no_disco_e_le_de_volta() {
        let pasta = std::env::temp_dir().join(format!("registro-sorteio-teste-{}", std::process::id()));
        let escrita = Escrita { nome: "sorteio-1.json".into(), registro: registro(), ultimo: true };
        let caminho = gravar(&pasta, &escrita).expect("grava");
        let lido = ler(&caminho).expect("lê o arquivo da rodada");
        assert_eq!(lido.globos, escrita.registro.globos);

        // A rodada seguinte substitui o ultimo.json que já existe (TASK-REF-007).
        let mut seguinte = escrita.registro.clone();
        seguinte.globos[0].resultado = Some(vec![7, 3, 41]);
        let escrita2 = Escrita { nome: "sorteio-2.json".into(), registro: seguinte, ultimo: true };
        gravar(&pasta, &escrita2).expect("grava a seguinte");
        let ultimo = ler(&pasta.join(NOME_ULTIMO)).expect("lê ultimo.json");
        let mut nomes: Vec<String> = std::fs::read_dir(&pasta)
            .expect("lista a pasta")
            .map(|e| e.expect("entrada").file_name().to_string_lossy().into_owned())
            .collect();
        nomes.sort();
        std::fs::remove_dir_all(&pasta).expect("limpa");
        assert_eq!(ultimo.globos, escrita2.registro.globos, "o ultimo.json é o da rodada seguinte");
        assert_eq!(nomes, ["sorteio-1.json", "sorteio-2.json", NOME_ULTIMO], "nenhum temporário fica na pasta");
        assert!(ler(&pasta.join("nao-existe.json")).expect_err("sem arquivo").contains("não consegui ler"));
    }
}
