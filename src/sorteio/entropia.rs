//! Coleta da semente do modo Sorteio (`TASK-RF-045`): bytes do CSPRNG do sistema (`getrandom`),
//! horário e localidade escolhida. A mistura BLAKE3 é pura e mora no núcleo
//! (`semente::misturar`, ADR-008); aqui fica só o que vem da plataforma (DIR-ADR-008-01).

use std::time::{SystemTime, UNIX_EPOCH};

use crate::physics::ambiente::AmbienteLocal;
use crate::physics::semente::{InsumosDaSemente, ResultadoSemente, misturar};

use super::localidade::Localidade;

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

/// Monta os insumos do núcleo a partir da `Localidade` do app e chama `semente::misturar`.
fn derivar_semente_de_insumos(
    os_bytes: &[u8; 32],
    timestamp_ns: u128,
    globo_idx: u32,
    contador: u64,
    localidade: &Localidade,
    ambiente: &AmbienteLocal,
) -> ResultadoSemente {
    misturar(&InsumosDaSemente {
        bytes_do_so: os_bytes,
        horario_ns: timestamp_ns,
        globo_idx,
        contador,
        codigo_pais: &localidade.codigo_pais,
        uf: &localidade.uf,
        cidade: &localidade.cidade,
        ambiente,
    })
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

    /// Caracterização (TASK-REF-005): gravada contra a mistura antiga, antes de ela ir para o núcleo.
    /// Os mesmos valores estão em `semente.rs`; aqui o teste prova que o app passa país, UF, cidade e
    /// ambiente da `Localidade` para os campos certos.
    #[test]
    fn mistura_igual_a_de_antes_para_insumos_fixos() {
        let local = |codigo_pais: &str, uf: &str, cidade: &str| Localidade {
            pais: String::new(),
            codigo_pais: codigo_pais.into(),
            estado: String::new(),
            uf: uf.into(),
            cidade: cidade.into(),
            lat: 0.0,
            lon: 0.0,
            altitude_m: 0.0,
            municipio: String::new(),
            clima_salvo: None,
        };
        let ambiente = AmbienteLocal {
            latitude_deg: -23.55,
            longitude_deg: -46.63,
            altitude_m: 760.0,
            temperatura_c: 22.5,
            pressao_sup_hpa: 925.3,
            umidade_pct: 71.0,
            pm2_5_ug_m3: 18.2,
            pm10_ug_m3: 31.7,
            poeira_ug_m3: 4.4,
        };
        let mut os = [0u8; 32];
        for (i, b) in os.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(37).wrapping_add(11);
        }
        let a = derivar_semente_de_insumos(&os, 1_796_000_000_123_456_789, 2, 7, &local("BR", "SP", "São Paulo"), &ambiente);
        let b = derivar_semente_de_insumos(&[0xA5; 32], 42, 0, 1, &local("BO", "", "La Paz"), &ambiente);
        assert_eq!((a.semente_u64, a.hash_hex_curto.as_str()), (0xf97d_eaad_eb71_fba9, "a9fb71ebadea"));
        assert_eq!((b.semente_u64, b.hash_hex_curto.as_str()), (0x60ca_792b_f3a0_5be9, "e95ba0f32b79"));
    }
}
