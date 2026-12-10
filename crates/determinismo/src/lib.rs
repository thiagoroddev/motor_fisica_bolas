//! Fronteira wasm32 dos sorteios de referência do núcleo, para o gate `determinismo` (ADR-008).
//!
//! Exportações C cruas, sem `wasm-bindgen`: no Node, `u64` chega como `BigInt` e `u32` como número.
//! Quem chama é `ferramentas/determinismo/comparar_alvos.mjs`.

use nucleo_bolas::referencia::{CASOS, rodar};

/// Quantos casos de referência o núcleo tem.
#[unsafe(no_mangle)]
pub extern "C" fn quantos_casos() -> u32 {
    CASOS.len() as u32
}

/// Digest gravado no núcleo para o caso `i`.
#[unsafe(no_mangle)]
pub extern "C" fn digest_esperado(i: u32) -> u64 {
    CASOS[i as usize].digest
}

/// Digest do caso `i` calculado neste alvo: roda o sorteio inteiro (cerca de 30 s no wasm32).
#[unsafe(no_mangle)]
pub extern "C" fn digest_calculado(i: u32) -> u64 {
    rodar(&CASOS[i as usize])
}
