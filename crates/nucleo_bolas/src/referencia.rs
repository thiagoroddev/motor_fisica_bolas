//! Sorteios de referência: o mesmo caso dá o mesmo digest em todo alvo (ADR-008).
//!
//! O teste nativo deste módulo confere `rodar(caso) == caso.digest`. O gate `determinismo`
//! (`ferramentas/determinismo/comparar_alvos.mjs`) confere o mesmo no nativo e no wasm32 rodando no
//! Node. A web do E9 pode rodar um caso como autoteste antes de confiar na matemática do navegador.

use crate::ambiente::{AmbienteLocal, ModoFisicaAmbiental};
use crate::globe::{carregar_config, Globe};

/// Limite de tempo simulado de um sorteio de referência; um sorteio completo termina antes.
const LIMITE_S: f64 = 150.0;

/// Um sorteio completo e o digest do estado no fim dele.
#[derive(Clone, Copy, Debug)]
pub struct Caso {
    pub nome: &'static str,
    pub semente: u64,
    /// `None`: sem clima, no padrão ISA, como `Globe::novo_sorteio`.
    pub ambiente: Option<AmbienteLocal>,
    pub modo: ModoFisicaAmbiental,
    pub digest: u64,
}

impl Caso {
    const fn sem_clima(semente: u64, digest: u64) -> Self {
        Self { nome: "sem clima", semente, ambiente: None, modo: ModoFisicaAmbiental::PadraoIsa, digest }
    }
}

/// Altitude e ar rarefeito. Valores fixos do caso, não uma leitura real.
const LA_PAZ: AmbienteLocal = AmbienteLocal {
    latitude_deg: -16.5,
    longitude_deg: -68.15,
    altitude_m: 3640.0,
    temperatura_c: 8.3,
    pressao_sup_hpa: 652.4,
    umidade_pct: 37.0,
    pm2_5_ug_m3: 21.0,
    pm10_ug_m3: 40.0,
    poeira_ug_m3: 12.0,
};

/// Calor e umidade perto do nível do mar. Valores fixos do caso, não uma leitura real.
const MANAUS: AmbienteLocal = AmbienteLocal {
    latitude_deg: -3.1,
    longitude_deg: -60.02,
    altitude_m: 92.0,
    temperatura_c: 31.5,
    pressao_sup_hpa: 1002.0,
    umidade_pct: 84.0,
    pm2_5_ug_m3: 14.0,
    pm10_ug_m3: 25.0,
    poeira_ug_m3: 30.0,
};

/// Os casos de referência. Só mudam de propósito, com o motivo registrado:
/// - TASK-REF-002 (F1): a mudança da física para o crate `nucleo_bolas` não mexeu em nenhum bit.
/// - TASK-REF-004 (F3): as transcendentais passaram da biblioteca do sistema (glibc) para a `libm`
///   (`math::det`); a diferença de último bit, ampliada pelo caos do globo, mudou os 8 primeiros
///   valores. Os anteriores eram 0x5c17_97f6_b45c_9ef8, 0xe9c3_14ad_0d18_8f9d, 0xc57c_cd02_ded4_4c83,
///   0x5968_503a_740b_d91d, 0x8cb9_0a87_b803_5c3c, 0xb643_ac99_e5b8_9983, 0x6e47_6c42_acef_2e9a e
///   0xb73f_07c9_c1e3_9fdb.
/// - TASK-TEST-002 (F5): entram os dois casos com clima, porque os sorteios reais usam ambiente.
pub const CASOS: [Caso; 10] = [
    Caso::sem_clima(1, 0x34fd_7be2_d5a9_0bd0),
    Caso::sem_clima(2, 0x0a9d_8f62_4d56_574c),
    Caso::sem_clima(3, 0xe7e2_cdb9_ec02_eed6),
    Caso::sem_clima(4, 0x9b5d_c5c5_c062_d4b5),
    Caso::sem_clima(5, 0x393b_5043_b8ec_fd4f),
    Caso::sem_clima(6, 0x6f1c_b485_af8a_60b3),
    Caso::sem_clima(7, 0x7284_b619_9e31_ee6a),
    Caso::sem_clima(8, 0xaf21_5870_409b_13eb),
    Caso {
        nome: "La Paz",
        semente: 9,
        ambiente: Some(LA_PAZ),
        modo: ModoFisicaAmbiental::AmbienteRealCompleto,
        digest: 0xe5a1_18d2_ee2d_51d5,
    },
    Caso {
        nome: "Manaus",
        semente: 10,
        ambiente: Some(MANAUS),
        modo: ModoFisicaAmbiental::EstudioClimatizado,
        digest: 0x8999_1b8b_6dcf_f6c6,
    },
];

/// Impressão digital do estado de um globo: FNV-1a de 64 bits sobre os bits de posição, velocidade
/// e giro de todas as bolas, os números sorteados e o tempo simulado.
pub fn digest(g: &Globe) -> u64 {
    let bolas = g
        .scene
        .balls
        .iter()
        .flat_map(|b| [b.kin.pos, b.kin.vel, b.kin.omega])
        .flat_map(|v| [v.x, v.y, v.z])
        .map(f64::to_bits);
    let numeros = g.numeros_sorteados().into_iter().map(|n| n as u64);
    bolas.chain(numeros).chain([g.tempo.to_bits()]).fold(0xcbf2_9ce4_8422_2325, |h, palavra| {
        palavra.to_le_bytes().iter().fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
    })
}

/// Roda o sorteio do caso até o fim, com o passo do núcleo, e devolve o digest do estado final.
pub fn rodar(caso: &Caso) -> u64 {
    let mut config = carregar_config();
    config.bolas.semente = caso.semente;
    let dt = config.passo_s();
    let mut g = Globe::novo_sorteio_com_ambiente(config, true, caso.ambiente, caso.modo);
    while g.tempo < LIMITE_S && !g.ciclo.as_ref().is_some_and(|c| c.concluido()) {
        g.passo(dt);
    }
    digest(&g)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Caracterização do E1 no nativo; o gate `determinismo` confere os mesmos valores no wasm32.
    #[test]
    fn digests_dos_sorteios_de_referencia() {
        // Um sorteio por thread: cada globo é independente, então a ordem não muda nenhum bit.
        let calculados: Vec<u64> = std::thread::scope(|s| {
            let tarefas: Vec<_> = CASOS.iter().map(|caso| s.spawn(move || rodar(caso))).collect();
            tarefas.into_iter().map(|t| t.join().expect("sorteio")).collect()
        });
        let hex = |digests: &mut dyn Iterator<Item = u64>| digests.map(|d| format!("{d:#018x}")).collect::<Vec<_>>();
        assert_eq!(hex(&mut calculados.into_iter()), hex(&mut CASOS.iter().map(|c| c.digest)));
    }

    #[test]
    fn digest_muda_com_o_estado() {
        let mut g = Globe::novo_sorteio(carregar_config(), true);
        let antes = digest(&g);
        g.passo(g.config.passo_s());
        assert_ne!(antes, digest(&g));
    }
}
