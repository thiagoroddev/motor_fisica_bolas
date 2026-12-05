//! Misturador criptográfico de semente (`BLAKE3` + CSPRNG do SO `getrandom` + dados ambientais da
//! localidade escolhida) para o modo Sorteio (`TASK-RF-045`).

use std::time::{SystemTime, UNIX_EPOCH};

use crate::physics::ambiente::AmbienteLocal;

use super::localidade::Localidade;

const DOMINIO_SEMENTE: &[u8] = b"motor_fisica_bolas::sorteio::v1";

/// Semente gerada para uma instância de globo, acompanhada do digest curto para auditoria no HUD.
#[derive(Debug, Clone)]
pub struct ResultadoSemente {
    pub semente_u64: u64,
    pub hash_hex_curto: String,
}

/// Gera uma semente `u64` criptograficamente imprevisível misturando:
/// 1. 256 bits do CSPRNG do SO (`getrandom`, garantindo segurança mesmo 100% offline);
/// 2. Timestamp atual em nanossegundos + índice do globo + contador monotônico;
/// 3. Localidade e snapshot físico interno (latitude, longitude, altitude, temperatura, pressão,
///    umidade, `PM2.5`, `PM10` e `dust`).
pub fn gerar_semente_criptografica(
    localidade: &Localidade,
    ambiente: &AmbienteLocal,
    globo_idx: u32,
    contador: u64,
) -> ResultadoSemente {
    let mut os_bytes = [0u8; 32];
    if getrandom::fill(&mut os_bytes).is_err() {
        // Fallback extremo apenas se o SO recusar entropia (nunca esperado em Linux/Windows).
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0x9E37_79B9_7F4A_7C15u128, |d| d.as_nanos());
        os_bytes[..16].copy_from_slice(&ns.to_le_bytes());
        os_bytes[16..24].copy_from_slice(&contador.to_le_bytes());
        os_bytes[24..28].copy_from_slice(&globo_idx.to_le_bytes());
    }
    let timestamp_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0u128, |d| d.as_nanos());

    derivar_semente_de_insumos(
        &os_bytes,
        timestamp_ns,
        globo_idx,
        contador,
        localidade,
        ambiente,
    )
}

/// Função pura e determinística usada pelo misturador (facilita testes de reprodutibilidade).
pub fn derivar_semente_de_insumos(
    os_bytes: &[u8; 32],
    timestamp_ns: u128,
    globo_idx: u32,
    contador: u64,
    localidade: &Localidade,
    ambiente: &AmbienteLocal,
) -> ResultadoSemente {
    let mut hasher = blake3::Hasher::new();
    hasher.update(DOMINIO_SEMENTE);
    hasher.update(os_bytes);
    hasher.update(&timestamp_ns.to_le_bytes());
    hasher.update(&globo_idx.to_le_bytes());
    hasher.update(&contador.to_le_bytes());
    hasher.update(localidade.codigo_pais.as_bytes());
    hasher.update(b"|");
    hasher.update(localidade.uf.as_bytes());
    hasher.update(b"|");
    hasher.update(localidade.cidade.as_bytes());
    for valor in [
        ambiente.latitude_deg,
        ambiente.longitude_deg,
        ambiente.altitude_m,
        ambiente.temperatura_c,
        ambiente.pressao_sup_hpa,
        ambiente.umidade_pct,
        ambiente.pm2_5_ug_m3,
        ambiente.pm10_ug_m3,
        ambiente.poeira_ug_m3,
    ] {
        hasher.update(&valor.to_bits().to_le_bytes());
    }
    let hash = hasher.finalize();
    let bytes = hash.as_bytes();
    let mut semente_u64 = u64::from_le_bytes(bytes[0..8].try_into().expect("8 bytes"));
    if semente_u64 == 0 {
        semente_u64 = 1;
    }
    let hex_completo = hash.to_hex();
    let hash_hex_curto = hex_completo.as_str()[..12].to_string();
    ResultadoSemente {
        semente_u64,
        hash_hex_curto,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sorteio::localidade::CatalogoLocalidades;

    #[test]
    fn sementes_consecutivas_na_mesma_cidade_sao_distintas_e_nao_nulas() {
        let cat = CatalogoLocalidades::carregar();
        let loc = cat.sortear_cidade_brasileira(None);
        let amb = AmbienteLocal::padrao_na_altitude(loc.lat, loc.lon, loc.altitude_m);
        let s1 = gerar_semente_criptografica(&loc, &amb, 0, 1);
        let s2 = gerar_semente_criptografica(&loc, &amb, 0, 2);
        assert_ne!(s1.semente_u64, 0);
        assert_ne!(s2.semente_u64, 0);
        assert_ne!(s1.semente_u64, s2.semente_u64);
        assert_eq!(s1.hash_hex_curto.len(), 12);
    }

    #[test]
    fn derivacao_pura_e_deterministica_e_sensivel_ao_ambiente() {
        let cat = CatalogoLocalidades::carregar();
        let loc = cat.sortear_cidade_brasileira(None);
        let amb1 = AmbienteLocal::padrao_na_altitude(loc.lat, loc.lon, loc.altitude_m);
        let mut amb2 = amb1;
        amb2.pressao_sup_hpa += 0.1;

        let os = [0x5Au8; 32];
        let a = derivar_semente_de_insumos(&os, 123_456, 0, 1, &loc, &amb1);
        let b = derivar_semente_de_insumos(&os, 123_456, 0, 1, &loc, &amb1);
        let c = derivar_semente_de_insumos(&os, 123_456, 0, 1, &loc, &amb2);
        assert_eq!(a.semente_u64, b.semente_u64);
        assert_eq!(a.hash_hex_curto, b.hash_hex_curto);
        assert_ne!(a.semente_u64, c.semente_u64);
    }
}
