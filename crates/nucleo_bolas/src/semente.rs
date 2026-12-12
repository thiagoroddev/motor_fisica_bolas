//! Mistura da semente do sorteio (ADR-008, F4 do E1): função pura, igual em todo alvo.
//!
//! Quem chama coleta o que vem da plataforma (bytes do CSPRNG do sistema, horário) e passa como
//! argumento (DIR-ADR-008-01). A mistura é BLAKE3, que só usa inteiros; os `f64` do ambiente entram
//! pelos bits. Por isso a mesma semente sai no desktop, na web e no servidor.
//!
//! O registro do sorteio guarda a semente, não os insumos: prova que a semente reproduz o sorteio,
//! não de onde ela veio. Gravar os insumos depois do sorteio não bastaria, porque quem escolhe os
//! bytes pode tentar até achar a semente que quer. Verificar a origem exige compromisso publicado
//! antes do sorteio e revelação depois, trabalho do E9 (RG-002-A06).

use crate::ambiente::AmbienteLocal;

/// Separa esta mistura de qualquer outro uso do BLAKE3. Mudar o texto muda todas as sementes.
pub const DOMINIO_SEMENTE: &[u8] = b"motor_fisica_bolas::sorteio::v1";

/// Tudo o que entra na semente de uma instância de globo.
#[derive(Debug, Clone, Copy)]
pub struct InsumosDaSemente<'a> {
    /// 256 bits do CSPRNG do sistema operacional.
    pub bytes_do_so: &'a [u8; 32],
    /// Horário da coleta, em nanossegundos desde a época Unix.
    pub horario_ns: u128,
    pub globo_idx: u32,
    /// Contador monotônico de sementes da sessão.
    pub contador: u64,
    pub codigo_pais: &'a str,
    pub uf: &'a str,
    pub cidade: &'a str,
    pub ambiente: &'a AmbienteLocal,
}

/// Semente gerada para uma instância de globo, com o digest curto para auditoria no HUD.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoSemente {
    pub semente_u64: u64,
    pub hash_hex_curto: String,
}

/// Mistura os insumos em BLAKE3, na ordem fixa do domínio `v1`: domínio, bytes do sistema,
/// horário, índice do globo, contador, `país|UF|cidade` e os 9 valores do ambiente pelos bits.
/// A semente é o começo do hash (little-endian); zero vira 1.
pub fn misturar(insumos: &InsumosDaSemente) -> ResultadoSemente {
    let mut hasher = blake3::Hasher::new();
    hasher.update(DOMINIO_SEMENTE);
    hasher.update(insumos.bytes_do_so);
    hasher.update(&insumos.horario_ns.to_le_bytes());
    hasher.update(&insumos.globo_idx.to_le_bytes());
    hasher.update(&insumos.contador.to_le_bytes());
    hasher.update(insumos.codigo_pais.as_bytes());
    hasher.update(b"|");
    hasher.update(insumos.uf.as_bytes());
    hasher.update(b"|");
    hasher.update(insumos.cidade.as_bytes());
    let ambiente = insumos.ambiente;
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

    fn ambiente_fixo() -> AmbienteLocal {
        AmbienteLocal {
            latitude_deg: -23.55,
            longitude_deg: -46.63,
            altitude_m: 760.0,
            temperatura_c: 22.5,
            pressao_sup_hpa: 925.3,
            umidade_pct: 71.0,
            pm2_5_ug_m3: 18.2,
            pm10_ug_m3: 31.7,
            poeira_ug_m3: 4.4,
        }
    }

    fn insumos<'a>(bytes: &'a [u8; 32], local: (&'a str, &'a str, &'a str), ambiente: &'a AmbienteLocal) -> InsumosDaSemente<'a> {
        InsumosDaSemente {
            bytes_do_so: bytes,
            horario_ns: 1_796_000_000_123_456_789,
            globo_idx: 2,
            contador: 7,
            codigo_pais: local.0,
            uf: local.1,
            cidade: local.2,
            ambiente,
        }
    }

    /// Caracterização (TASK-REF-005): os valores foram gravados contra a mistura antiga, no app
    /// (`derivar_semente_de_insumos`), antes da mudança de crate. Mudar aqui muda todas as sementes.
    #[test]
    fn mistura_igual_a_de_antes_para_insumos_fixos() {
        let ambiente = ambiente_fixo();
        let mut os = [0u8; 32];
        for (i, b) in os.iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(37).wrapping_add(11);
        }
        let a = misturar(&insumos(&os, ("BR", "SP", "São Paulo"), &ambiente));
        let b = misturar(&InsumosDaSemente {
            bytes_do_so: &[0xA5; 32],
            horario_ns: 42,
            globo_idx: 0,
            contador: 1,
            codigo_pais: "BO",
            uf: "",
            cidade: "La Paz",
            ambiente: &ambiente,
        });
        assert_eq!((a.semente_u64, a.hash_hex_curto.as_str()), (0xf97d_eaad_eb71_fba9, "a9fb71ebadea"));
        assert_eq!((b.semente_u64, b.hash_hex_curto.as_str()), (0x60ca_792b_f3a0_5be9, "e95ba0f32b79"));
    }

    #[test]
    fn misturar_e_deterministica_e_sensivel_aos_insumos() {
        let ambiente = ambiente_fixo();
        let mut ambiente_2 = ambiente;
        ambiente_2.pressao_sup_hpa += 0.1;
        let os = [0x5A; 32];
        let base = insumos(&os, ("BR", "PR", "Curitiba"), &ambiente);

        let a = misturar(&base);
        assert_eq!(a, misturar(&base));
        assert_eq!(a.hash_hex_curto.len(), 12);
        assert_ne!(a.semente_u64, 0);

        let variantes = [
            InsumosDaSemente { ambiente: &ambiente_2, ..base },
            InsumosDaSemente { horario_ns: base.horario_ns + 1, ..base },
            InsumosDaSemente { globo_idx: 3, ..base },
            InsumosDaSemente { contador: 8, ..base },
            InsumosDaSemente { cidade: "Londrina", ..base },
            InsumosDaSemente { bytes_do_so: &[0x5B; 32], ..base },
        ];
        for (i, v) in variantes.iter().enumerate() {
            assert_ne!(misturar(v).semente_u64, a.semente_u64, "variante {i} não mudou a semente");
        }
    }
}
