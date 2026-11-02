//! Módulo de integração da biomecânica MyoSim via MuJoCo.
//!
//! Fornece os 7 eixos anatômicos da perna direita, juntas com acoplamento
//! polinomial de joelho/patela e simulação multi-corpo.

use mujoco_rs::prelude::*;
use std::{path::PathBuf, sync::Arc};

pub const AXIS_NAMES: [&str; 7] = [
    "hip_flexion_r",
    "hip_adduction_r",
    "hip_rotation_r",
    "knee_angle_r",
    "ankle_angle_r",
    "subtalar_angle_r",
    "mtp_angle_r",
];

pub const AXIS_LABELS: [&str; 7] = [
    "Quadril · flexão",
    "Quadril · abertura",
    "Quadril · rotação",
    "Joelho · flexão",
    "Tornozelo · flexão",
    "Pé · inclinação lateral",
    "Antepé · flexão",
];

pub const READY: [f64; 7] = [-0.32, -0.08, 0., 1., 0., 0., 0.];
pub const DT: f64 = 0.001;

/// Carrega o modelo anatômico MJCF de cobrança de falta com esqueleto MyoSim.
pub fn carregar_modelo_biomecanico() -> Result<Arc<MjModel>, String> {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/models/free_kick.xml");
    if !path.exists() {
        // Tenta relativo ao diretório atual de execução caso executado de outro cwd
        path = PathBuf::from("assets/models/free_kick.xml");
    }
    MjModel::from_xml(path).map(Arc::new).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modelo_anatomico_myosim_carrega_com_sucesso() {
        let model = carregar_modelo_biomecanico().expect("falha ao carregar free_kick.xml");
        
        // Verifica se todos os 7 eixos anatômicos declarados existem no modelo
        for name in AXIS_NAMES {
            let id = model.name_to_id(MjtObjBase::mjOBJ_JOINT, name);
            assert!(id.is_some(), "Eixo anatômico '{}' não encontrado no modelo", name);
        }

        // Verifica a presença do corpo livre da bola
        let ball = model.name_to_id(MjtObjBase::mjOBJ_JOINT, "ball_free");
        assert!(ball.is_some(), "Junta livre da bola 'ball_free' ausente");

        // Verifica a presença das geometrias de colisão do pé
        for geom in ["boot_heel_r", "boot_instep_r", "boot_toe_r"] {
            let id = model.name_to_id(MjtObjBase::mjOBJ_GEOM, geom);
            assert!(id.is_some(), "Geometria de contato '{}' ausente", geom);
        }
    }

    #[test]
    fn simulacao_mujoco_avanca_passos_com_estabilidade_numerica() {
        let model = carregar_modelo_biomecanico().expect("falha ao carregar free_kick.xml");
        let mut data = MjData::new(model);
        data.reset_keyframe(0).expect("keyframe 0 ausente");
        data.forward();

        for _ in 0..20 {
            data.step();
            assert!(
                data.qpos().iter().all(|x| x.is_finite()),
                "Posições generalizadas contêm NaN ou Inf"
            );
            assert!(
                data.qvel().iter().all(|x| x.is_finite()),
                "Velocidades generalizadas contêm NaN ou Inf"
            );
        }
    }
}
