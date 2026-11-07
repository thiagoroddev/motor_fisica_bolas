//! Recurso cinemático e mecânico multi-corpo do chute biomecânico (MyoSim + MuJoCo).

use bevy::prelude::Resource;
use mujoco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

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

pub const STANCE_LABELS: [&str; 5] = [
    "Avanço à bola (Y)",
    "Passada lateral (X)",
    "Altura do quadril (Z)",
    "Inclinação lateral (Roll)",
    "Inclinação tronco (Pitch)",
];

pub const STANCE_RANGES: [[f64; 2]; 5] = [
    [-0.35, 0.15], // 0: Avanço longitudinal Y (negativo = mais perto da bola)
    [-0.30, 0.30], // 1: Passada lateral X (positivo = mais à esquerda da bola)
    [-0.18, 0.12], // 2: Altura do quadril Z
    [-0.35, 0.52], // 3: Inclinação lateral coronal Roll (rad, positivo = inclina sobre a perna de apoio esquerda)
    [-0.35, 0.35], // 4: Inclinação anteroposterior do tronco Pitch (rad, negativo = inclina tronco para trás)
];

pub const BASE_BODY_POS: [f64; 3] = [-0.025, 0.10, 1.00];
pub const READY: [f64; 7] = [-0.32, -0.08, 0., 1., 0., 0., 0.];
pub const FOLLOW: [f64; 7] = [0.95, -0.08, 0., 0.12, 0., 0., 0.];
pub const DT: f64 = 0.001;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum KickPreset {
    #[default]
    InstepDrive,
    InsideCurve,
    OutsideCurl,
    ChipLoft,
    NeutralOriginal,
}

impl KickPreset {
    pub fn next(self) -> Self {
        match self {
            Self::InstepDrive => Self::InsideCurve,
            Self::InsideCurve => Self::OutsideCurl,
            Self::OutsideCurl => Self::ChipLoft,
            Self::ChipLoft => Self::NeutralOriginal,
            Self::NeutralOriginal => Self::InstepDrive,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::InstepDrive => "Peito do Pé · Potência",
            Self::InsideCurve => "Chapa Colocada · Curva",
            Self::OutsideCurl => "Trivela · Três Dedos",
            Self::ChipLoft => "Cavadinha · Elevação",
            Self::NeutralOriginal => "Neutra Anatômica",
        }
    }

    /// Retorna `(body_offset [x, y, z], body_lean [roll, pitch], ready_pose, follow_pose)`.
    pub fn parameters(self) -> ([f64; 3], [f64; 2], [f64; 7], [f64; 7]) {
        match self {
            Self::InstepDrive => (
                [0.008, 0.020, 0.00],
                [0.14, -0.10],
                [-0.45, -0.06, 0.0, 1.25, -0.25, 0.0, 0.0],
                [0.85, -0.04, 0.0, 0.08, -0.15, 0.0, 0.0],
            ),
            Self::InsideCurve => (
                [-0.030, -0.020, 0.00],
                [0.18, -0.10],
                [-0.44, -0.08, -0.24, 1.22, -0.12, 0.16, 0.04],
                [0.86, -0.03, -0.18, 0.10, -0.06, 0.14, 0.04],
            ),
            Self::OutsideCurl => (
                [0.062, 0.010, 0.00],
                [0.12, -0.10],
                [-0.44, -0.05, 0.22, 1.24, -0.24, -0.16, -0.06],
                [0.86, -0.07, 0.18, 0.08, -0.16, -0.14, -0.04],
            ),
            Self::ChipLoft => (
                [0.014, -0.100, -0.020],
                [0.14, -0.14],
                [-0.40, -0.06, 0.0, 1.24, 0.16, 0.0, 0.20],
                [0.88, -0.04, 0.0, 0.10, 0.22, 0.0, 0.22],
            ),
            Self::NeutralOriginal => ([0.0, 0.0, 0.0], [0.0, 0.0], READY, FOLLOW),
        }
    }

    pub fn to_default_profile(self, name: impl Into<String>) -> PoseProfile {
        let (body_offset, body_lean, ready_pose, follow_pose) = self.parameters();
        PoseProfile {
            name: name.into(),
            base_preset: self,
            body_offset,
            body_lean,
            ready_pose,
            follow_pose,
            adjustments: [0.0; 7],
        }
    }
}

/// Perfil de pose e posicionamento anatômico para armazenamento e recuperação no arsenal pessoal.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PoseProfile {
    pub name: String,
    pub base_preset: KickPreset,
    pub body_offset: [f64; 3],
    pub body_lean: [f64; 2],
    pub ready_pose: [f64; 7],
    pub follow_pose: [f64; 7],
    pub adjustments: [f64; 7],
}

/// Repositório persistente de poses e última sessão em JSON local.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArsenalStorage {
    pub version: u32,
    pub active_slot: usize,
    pub last_session: Option<PoseProfile>,
    pub slots: Vec<PoseProfile>,
}

impl Default for ArsenalStorage {
    fn default() -> Self {
        let default_slots = vec![
            KickPreset::InstepDrive.to_default_profile("Slot 1 · Peito do Pé"),
            KickPreset::InsideCurve.to_default_profile("Slot 2 · Chapa Colocada"),
            KickPreset::OutsideCurl.to_default_profile("Slot 3 · Trivela Três Dedos"),
            KickPreset::ChipLoft.to_default_profile("Slot 4 · Cavadinha Alta"),
            PoseProfile {
                name: "Slot 5 · Customizado Livre".into(),
                base_preset: KickPreset::InstepDrive,
                body_offset: [0.0, 0.0, 0.0],
                body_lean: [0.12, -0.08],
                ready_pose: READY,
                follow_pose: FOLLOW,
                adjustments: [0.0; 7],
            },
        ];
        Self {
            version: 1,
            active_slot: 0,
            last_session: None,
            slots: default_slots,
        }
    }
}

/// Retorna o caminho canônico do arquivo de arsenal persistente em `assets/data/biomecanica_arsenal.json`.
pub fn arsenal_path() -> PathBuf {
    #[cfg(test)]
    {
        std::env::temp_dir().join("biomecanica_arsenal_test.json")
    }
    #[cfg(not(test))]
    {
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = manifest_dir.join("assets/data/biomecanica_arsenal.json");
        if !path.exists() {
            let local = PathBuf::from("assets/data/biomecanica_arsenal.json");
            if local.exists() {
                return local;
            }
        }
        path
    }
}

/// Constrói um quaternion unitário `[w, x, y, z]` a partir de `roll` (inclinação lateral em torno de Y)
/// e `pitch` (inclinação anteroposterior do tronco em torno de X) no referencial MuJoCo.
pub fn quat_from_roll_pitch(roll: f64, pitch: f64) -> [f64; 4] {
    let (sr, cr) = (roll * 0.5).sin_cos();
    let (sp, cp) = (pitch * 0.5).sin_cos();
    // q = q_roll(Y) * q_pitch(X)
    let w = cr * cp;
    let x = cr * sp;
    let y = sr * cp;
    let z = -sr * sp;
    [w, x, y, z]
}

/// Constrói um quaternion unitário `[w, x, y, z]` a partir de rotações locais intrínsecas `q_z * q_x * q_y`
/// no referencial anatômico do segmento (onde Z = flexão/extensão sagital, X = abdução/adução coronal, Y = rotação axial).
pub fn quat_from_zxy(rz: f64, rx: f64, ry: f64) -> [f64; 4] {
    let (sz, cz) = (rz * 0.5).sin_cos();
    let (sx, cx) = (rx * 0.5).sin_cos();
    let (sy, cy) = (ry * 0.5).sin_cos();
    // q_zx = q_z * q_x = [cz*cx, cz*sx, sz*sx, sz*cx]
    let wzx = cz * cx;
    let xzx = cz * sx;
    let yzx = sz * sx;
    let zzx = sz * cx;
    // q = q_zx * q_y
    [
        wzx * cy - yzx * sy,
        xzx * cy + zzx * sy,
        wzx * sy + yzx * cy,
        zzx * cy - xzx * sy,
    ]
}

#[derive(Clone, Debug)]
pub struct Axis {
    pub joint: usize,
    pub qpos: usize,
    pub range: [f64; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Impact {
    pub position: [f64; 3],
    pub peak_force: f64,
    pub ball_speed: f64,
    pub spin: f64,
}

#[derive(Resource)]
pub struct KickRig {
    pub data: MjData<Box<MjModel>>,
    model_swap: Option<Box<MjModel>>,
    pub axes: [Axis; 7],
    pub preset: KickPreset,
    pub body_offset: [f64; 3],
    pub body_lean: [f64; 2],
    pub ready_pose: [f64; 7],
    pub follow_pose: [f64; 7],
    pub adjustments: [f64; 7],
    pub manual: [f64; 7],
    pub assisted: bool,
    pub playing: bool,
    pub preparing: bool,
    pub time_scale: f64,
    pub swing_speed: f64,
    pub control_rate: f64,
    pub phase: f64,
    pub elapsed: f64,
    pub impact: Option<Impact>,
    pub fault: Option<String>,
    pub trail: Vec<[f64; 3]>,
    accumulator: f64,
    pub full_body_id: usize,
    pub femur_l_id: usize,
    pub tibia_l_id: usize,
    pub talus_l_id: usize,
    pub patella_l_id: usize,
    pub humerus_l_id: usize,
    pub ulna_l_id: usize,
    pub humerus_r_id: usize,
    pub ulna_r_id: usize,
    pub ball_qpos: usize,
    ball_dof: usize,
    pub ball_geom: usize,
    boot_geoms: Vec<usize>,
    pub instep_geom: usize,
    pub ball_in_external_flight: bool,
    trail_tick: usize,
    pub arsenal: ArsenalStorage,
    pub status_notification: Option<(String, f64)>,
}

impl KickRig {
    pub fn load() -> Result<Self, String> {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/models/free_kick.xml");
        if !path.exists() {
            path = PathBuf::from("assets/models/free_kick.xml");
        }
        let model = Box::new(MjModel::from_xml(path).map_err(|e| e.to_string())?);
        let axes = AXIS_NAMES.map(|name| {
            let id = model
                .name_to_id(MjtObjBase::mjOBJ_JOINT, name)
                .expect("eixo anatômico ausente");
            Axis {
                joint: id,
                qpos: model.jnt_qposadr()[id] as usize,
                range: model.jnt_range()[id],
            }
        });
        let full_body_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "Full Body")
            .expect("corpo raiz Full Body ausente");
        let femur_l_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "femur_l")
            .expect("femur_l ausente");
        let tibia_l_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "tibia_l")
            .expect("tibia_l ausente");
        let talus_l_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "talus_l")
            .expect("talus_l ausente");
        let patella_l_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "patella_l")
            .expect("patella_l ausente");
        let humerus_l_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "humerus_l")
            .expect("humerus_l ausente");
        let ulna_l_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "ulna_l")
            .expect("ulna_l ausente");
        let humerus_r_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "humerus_r")
            .expect("humerus_r ausente");
        let ulna_r_id = model
            .name_to_id(MjtObjBase::mjOBJ_BODY, "ulna_r")
            .expect("ulna_r ausente");
        let ball = model
            .name_to_id(MjtObjBase::mjOBJ_JOINT, "ball_free")
            .unwrap();
        let ball_qpos = model.jnt_qposadr()[ball] as usize;
        let ball_dof = model.jnt_dofadr()[ball] as usize;
        let ball_geom = model
            .name_to_id(MjtObjBase::mjOBJ_GEOM, "football")
            .unwrap();
        let boot_geoms = ["boot_heel_r", "boot_instep_r", "boot_toe_r"]
            .map(|n| model.name_to_id(MjtObjBase::mjOBJ_GEOM, n).unwrap())
            .to_vec();
        let instep_geom = boot_geoms[1];

        let arsenal = Self::load_arsenal();
        let mut preset = KickPreset::default();
        let (mut body_offset, mut body_lean, mut ready_pose, mut follow_pose) = preset.parameters();
        let mut adjustments = [0.; 7];

        if let Some(ref last) = arsenal.last_session {
            preset = last.base_preset;
            body_offset = last.body_offset;
            body_lean = last.body_lean;
            ready_pose = last.ready_pose;
            follow_pose = last.follow_pose;
            adjustments = last.adjustments;
        }

        let mut manual = ready_pose;
        for (i, adj) in adjustments.iter().enumerate() {
            manual[i] += adj;
        }

        let model_swap = Some(model.clone());
        let mut rig = Self {
            data: MjData::new(model),
            model_swap,
            axes,
            preset,
            body_offset,
            body_lean,
            ready_pose,
            follow_pose,
            adjustments,
            manual,
            assisted: true,
            playing: false,
            preparing: true,
            time_scale: 0.10,
            swing_speed: 1.,
            control_rate: 50.,
            phase: 0.,
            elapsed: 0.,
            impact: None,
            fault: None,
            trail: vec![],
            accumulator: 0.,
            full_body_id,
            femur_l_id,
            tibia_l_id,
            talus_l_id,
            patella_l_id,
            humerus_l_id,
            ulna_l_id,
            humerus_r_id,
            ulna_r_id,
            ball_qpos,
            ball_dof,
            ball_geom,
            boot_geoms,
            instep_geom,
            ball_in_external_flight: false,
            trail_tick: 0,
            arsenal,
            status_notification: None,
        };
        rig.reset();
        Ok(rig)
    }

    pub fn model(&self) -> &MjModel {
        self.data.model()
    }

    pub fn apply_body_transform(&mut self) {
        let dz = BASE_BODY_POS[2] - 0.111;
        let roll = self.body_lean[0];
        let pitch = self.body_lean[1];
        let (sr, _cr) = roll.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let pos = [
            BASE_BODY_POS[0] + self.body_offset[0] + dz * sr * cp,
            BASE_BODY_POS[1] + self.body_offset[1] - dz * sp,
            BASE_BODY_POS[2] + self.body_offset[2],
        ];
        let quat = quat_from_roll_pitch(roll, pitch);

        // Postura atlética da perna de apoio (esquerda) e dos braços de equilíbrio:
        // No referencial local da pelve/tronco (+X = frente, +Y = cima, +Z = direita, -Z = esquerda):
        // 1. Perna esquerda de apoio plantada com flexão de quadril (+0.34 rad) e joelho fletido (-0.56 rad):
        let hip_flex_l = 0.34;
        let hip_abd_l = 0.10 + (0.65 * roll).clamp(-0.15, 0.28);
        let knee_flex_l = -0.56;
        let ankle_flex_l = -(hip_flex_l + knee_flex_l - pitch);
        let ankle_abd_l = -(hip_abd_l - roll);

        let femur_l_quat = quat_from_zxy(hip_flex_l, hip_abd_l, -0.06);
        let tibia_l_quat = quat_from_zxy(knee_flex_l, 0.0, 0.0);
        let talus_l_quat = quat_from_zxy(ankle_flex_l, ankle_abd_l, 0.04);
        let patella_l_pos = [0.0279, -0.4422, 0.0];
        let patella_l_quat = quat_from_zxy(-0.275, 0.0, 0.0);

        // 2. Braço esquerdo de equilíbrio (elevado lateralmente e à frente com cotovelo fletido)
        let humerus_l_quat = quat_from_zxy(0.46, 0.64, -0.22);
        let ulna_l_quat = quat_from_zxy(0.88, 0.0, 0.0);

        // 3. Braço direito de contrabalanço (aberto lateralmente e recuado com cotovelo fletido)
        let humerus_r_quat = quat_from_zxy(-0.30, -0.42, 0.24);
        let ulna_r_quat = quat_from_zxy(0.94, 0.0, 0.0);

        let apply_to_model = |m: &mut MjModel| {
            m.body_pos_mut()[self.full_body_id] = pos;
            m.body_quat_mut()[self.full_body_id] = quat;
            m.body_quat_mut()[self.femur_l_id] = femur_l_quat;
            m.body_quat_mut()[self.tibia_l_id] = tibia_l_quat;
            m.body_quat_mut()[self.talus_l_id] = talus_l_quat;
            m.body_pos_mut()[self.patella_l_id] = patella_l_pos;
            m.body_quat_mut()[self.patella_l_id] = patella_l_quat;
            m.body_quat_mut()[self.humerus_l_id] = humerus_l_quat;
            m.body_quat_mut()[self.ulna_l_id] = ulna_l_quat;
            m.body_quat_mut()[self.humerus_r_id] = humerus_r_quat;
            m.body_quat_mut()[self.ulna_r_id] = ulna_r_quat;
        };

        if let Some(mut swap) = self.model_swap.take() {
            apply_to_model(&mut swap);
            let mut prev = self.data.swap_model(swap);
            apply_to_model(&mut prev);
            self.model_swap = Some(prev);
        }
    }

    pub fn apply_preset(&mut self, preset: KickPreset) {
        self.preset = preset;
        let (body_offset, body_lean, ready_pose, follow_pose) = preset.parameters();
        self.body_offset = body_offset;
        self.body_lean = body_lean;
        self.ready_pose = ready_pose;
        self.follow_pose = follow_pose;
        self.adjustments = [0.; 7];
        self.manual = ready_pose;
        self.reset();
        self.status_notification = Some((format!("Preset: {}", preset.label()), 2.5));
    }

    pub fn next_preset(&mut self) {
        self.apply_preset(self.preset.next());
    }

    pub fn reset_to_factory(&mut self) {
        let (body_offset, body_lean, ready_pose, follow_pose) = self.preset.parameters();
        self.body_offset = body_offset;
        self.body_lean = body_lean;
        self.ready_pose = ready_pose;
        self.follow_pose = follow_pose;
        self.adjustments = [0.; 7];
        self.manual = ready_pose;
        self.reset();
        self.status_notification = Some(("Padrões de fábrica restaurados!".into(), 3.0));
    }

    pub fn load_arsenal() -> ArsenalStorage {
        let path = arsenal_path();
        if !path.exists() {
            return ArsenalStorage::default();
        }
        match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_else(|e| {
                eprintln!("[Biomecânica] Aviso: JSON do arsenal inválido ({:?}), usando padrões.", e);
                ArsenalStorage::default()
            }),
            Err(e) => {
                eprintln!("[Biomecânica] Aviso: Erro ao ler arsenal ({:?}), usando padrões.", e);
                ArsenalStorage::default()
            }
        }
    }

    pub fn save_arsenal(&self) -> Result<(), String> {
        let path = arsenal_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let json = serde_json::to_string_pretty(&self.arsenal)
            .map_err(|e| format!("Falha na serialização: {}", e))?;
        let temp_path = path.with_extension("tmp");
        fs::write(&temp_path, json.as_bytes())
            .map_err(|e| format!("Falha ao escrever arquivo temporário: {}", e))?;
        fs::rename(&temp_path, &path)
            .map_err(|e| format!("Falha ao persistir arsenal: {}", e))?;
        Ok(())
    }

    pub fn persist_session(&mut self) {
        let current = self.current_profile("Última Sessão");
        self.arsenal.last_session = Some(current);
        let _ = self.save_arsenal();
    }

    pub fn current_profile(&self, name: &str) -> PoseProfile {
        PoseProfile {
            name: name.to_string(),
            base_preset: self.preset,
            body_offset: self.body_offset,
            body_lean: self.body_lean,
            ready_pose: self.ready_pose,
            follow_pose: self.follow_pose,
            adjustments: self.adjustments,
        }
    }

    pub fn apply_profile(&mut self, profile: &PoseProfile) {
        self.preset = profile.base_preset;
        self.body_offset = profile.body_offset;
        self.body_lean = profile.body_lean;
        self.ready_pose = profile.ready_pose;
        self.follow_pose = profile.follow_pose;
        self.adjustments = profile.adjustments;
        let base = self.base_targets();
        self.manual = base;
        for (i, adj) in self.adjustments.iter().enumerate() {
            self.manual[i] += adj;
        }
        self.reset();
    }

    pub fn save_to_current_slot(&mut self) {
        if self.arsenal.slots.is_empty() {
            self.arsenal.slots = ArsenalStorage::default().slots;
        }
        let idx = self.arsenal.active_slot.min(self.arsenal.slots.len() - 1);
        let slot_name = self.arsenal.slots[idx].name.clone();
        let profile = self.current_profile(&slot_name);
        self.arsenal.slots[idx] = profile;
        self.persist_session();
        self.status_notification = Some((format!("{} salva!", slot_name), 3.0));
    }

    pub fn cycle_slot(&mut self) {
        if self.arsenal.slots.is_empty() {
            self.arsenal.slots = ArsenalStorage::default().slots;
        }
        self.arsenal.active_slot = (self.arsenal.active_slot + 1) % self.arsenal.slots.len();
        let slot = self.arsenal.slots[self.arsenal.active_slot].clone();
        self.apply_profile(&slot);
        self.status_notification = Some((format!("Carregado: {}", slot.name), 3.0));
    }

    pub fn stance_control_range(&self, i: usize) -> [f64; 2] {
        STANCE_RANGES[i]
    }

    pub fn stance_control(&self, i: usize) -> f64 {
        match i {
            0 => self.body_offset[1], // Avanço Y
            1 => self.body_offset[0], // Passada lateral X
            2 => self.body_offset[2], // Altura Z
            3 => self.body_lean[0],   // Inclinação lateral Roll
            4 => self.body_lean[1],   // Inclinação tronco Pitch
            _ => 0.0,
        }
    }

    pub fn set_stance(&mut self, i: usize, value: f64) {
        let [min, max] = self.stance_control_range(i);
        let value = value.clamp(min, max);
        if (value - self.stance_control(i)).abs() < 1e-12 {
            return;
        }
        match i {
            0 => self.body_offset[1] = value,
            1 => self.body_offset[0] = value,
            2 => self.body_offset[2] = value,
            3 => self.body_lean[0] = value,
            4 => self.body_lean[1] = value,
            _ => return,
        }
        if self.preparing {
            self.preview_preparation();
        } else {
            self.apply_body_transform();
            self.data.forward();
        }
        self.persist_session();
    }

    pub fn adjust_stance(&mut self, i: usize, delta: f64) {
        self.set_stance(i, self.stance_control(i) + delta);
    }

    pub fn reset(&mut self) {
        self.data.reset_keyframe(0).expect("pose inicial ausente");
        self.apply_body_transform();
        self.data.forward();
        self.phase = 0.;
        self.elapsed = 0.;
        self.accumulator = 0.;
        self.playing = false;
        self.preparing = true;
        self.ball_in_external_flight = false;
        self.impact = None;
        self.fault = None;
        self.trail.clear();
        self.trail_tick = 0;
        self.preview_preparation();
        self.persist_session();
    }

    pub fn toggle_mode(&mut self) {
        if self.assisted {
            self.manual = self.targets();
        } else {
            let base = self.base_targets();
            for (i, angle) in self.manual.iter().enumerate() {
                self.adjustments[i] = (angle - base[i]).clamp(-0.7, 0.7);
            }
        }
        self.assisted = !self.assisted;
        self.preview_preparation();
    }

    pub fn toggle_playback(&mut self) {
        self.preparing = false;
        self.playing = !self.playing;
    }

    pub fn preview_preparation(&mut self) {
        if !self.preparing {
            return;
        }
        self.apply_body_transform();
        let targets = self.targets();
        let mut positions = self.data.qpos().to_vec();
        for (axis, target) in self.axes.iter().zip(targets) {
            positions[axis.qpos] = target;
        }
        // Reconstrói as restrições polinomiais anatômicas do joelho e patela
        let model = self.model();
        for i in 0..model.neq() as usize {
            let dependent = model.eq_obj1id()[i] as usize;
            let driver = model.eq_obj2id()[i] as usize;
            let q = positions[model.jnt_qposadr()[driver] as usize];
            let value = model.eq_data()[i][..5]
                .iter()
                .rev()
                .fold(0., |v, coefficient| v * q + coefficient);
            positions[model.jnt_qposadr()[dependent] as usize] = value;
        }
        self.data.qpos_mut().copy_from_slice(&positions);
        self.data.qvel_mut().fill(0.);
        self.data.ctrl_mut().copy_from_slice(&targets);
        self.data.forward();
    }

    pub fn base_targets(&self) -> [f64; 7] {
        let t = self.phase.clamp(0., 1.);
        let hip_t = (t / 0.82).clamp(0., 1.);
        let hip = hip_t * hip_t * (3. - 2. * hip_t);
        let knee_t = ((t - 0.14) / 0.68).clamp(0., 1.);
        let knee = knee_t * knee_t * (3. - 2. * knee_t);
        std::array::from_fn(|i| {
            self.ready_pose[i]
                + (self.follow_pose[i] - self.ready_pose[i]) * if i == 3 { knee } else { hip }
        })
    }

    pub fn targets(&self) -> [f64; 7] {
        let base = self.base_targets();
        std::array::from_fn(|i| {
            let target = if self.assisted {
                base[i] + self.adjustments[i]
            } else {
                self.manual[i]
            };
            target.clamp(self.axes[i].range[0], self.axes[i].range[1])
        })
    }

    pub fn axis_control_range(&self, i: usize) -> [f64; 2] {
        if self.assisted {
            [-0.7, 0.7]
        } else {
            self.axes[i].range
        }
    }

    pub fn axis_control(&self, i: usize) -> f64 {
        if self.assisted {
            self.adjustments[i]
        } else {
            self.manual[i]
        }
    }

    pub fn set_axis(&mut self, i: usize, value: f64) {
        let [min, max] = self.axis_control_range(i);
        let value = value.clamp(min, max);
        if value == self.axis_control(i) {
            return;
        }
        if self.assisted {
            self.adjustments[i] = value;
        } else {
            self.manual[i] = value;
        }
        self.preview_preparation();
        self.persist_session();
    }

    pub fn adjust_axis(&mut self, i: usize, radians: f64) {
        self.set_axis(i, self.axis_control(i) + radians);
    }

    pub fn ball_position(&self) -> [f64; 3] {
        self.data.qpos()[self.ball_qpos..self.ball_qpos + 3]
            .try_into()
            .unwrap()
    }

    pub fn ball_velocity(&self) -> [f64; 3] {
        self.data.qvel()[self.ball_dof..self.ball_dof + 3]
            .try_into()
            .unwrap()
    }

    pub fn ball_angular_velocity(&self) -> [f64; 3] {
        self.data.qvel()[self.ball_dof + 3..self.ball_dof + 6]
            .try_into()
            .unwrap()
    }

    pub fn ball_speed(&self) -> f64 {
        norm(&self.ball_velocity())
    }

    pub fn ball_spin(&self) -> f64 {
        norm(&self.ball_angular_velocity())
    }

    pub fn foot_speed(&self) -> f64 {
        norm(
            &self
                .data
                .object_velocity(MjtObjBase::mjOBJ_GEOM, self.instep_geom, false)[3..],
        )
    }

    pub fn advance(&mut self, real_seconds: f64) {
        if let Some((_, ref mut time_left)) = self.status_notification {
            *time_left -= real_seconds;
            if *time_left <= 0.0 {
                self.status_notification = None;
            }
        }
        if !self.playing || self.fault.is_some() {
            return;
        }
        self.accumulator += real_seconds.clamp(0., 0.1) * self.time_scale;
        while self.accumulator + 1e-12 >= DT {
            self.step();
            self.accumulator -= DT;
            if self.fault.is_some() {
                break;
            }
        }
        self.data.forward();
    }

    pub fn single_step(&mut self) {
        if self.fault.is_some() {
            return;
        }
        for _ in 0..5 {
            self.step();
        }
        self.data.forward();
    }

    pub fn step(&mut self) {
        if self.fault.is_some() {
            return;
        }
        if self.ball_in_external_flight && self.phase >= 1.0 {
            return;
        }
        self.preparing = false;
        let saved_ball_qpos: [f64; 7] = self.data.qpos()[self.ball_qpos..self.ball_qpos + 7]
            .try_into()
            .unwrap();
        let saved_ball_qvel: [f64; 6] = self.data.qvel()[self.ball_dof..self.ball_dof + 6]
            .try_into()
            .unwrap();
        let targets = self.targets();
        self.data.ctrl_mut().copy_from_slice(&targets);
        self.data.step();
        if self.ball_in_external_flight {
            self.data.qpos_mut()[self.ball_qpos..self.ball_qpos + 7]
                .copy_from_slice(&saved_ball_qpos);
            self.data.qvel_mut()[self.ball_dof..self.ball_dof + 6]
                .copy_from_slice(&saved_ball_qvel);
        }
        self.elapsed += DT;
        self.phase = (self.phase + DT * self.swing_speed / 0.22).min(1.);
        if !self
            .data
            .qpos()
            .iter()
            .chain(self.data.qvel())
            .all(|x| x.is_finite())
        {
            self.playing = false;
            self.fault =
                Some("Simulação interrompida: estado numérico inválido. Reinicie o chute.".into());
            return;
        }
        if !self.ball_in_external_flight {
            for (index, contact) in self.data.contact().iter().enumerate() {
                let a = contact.geom[0] as usize;
                let b = contact.geom[1] as usize;
                if (a == self.ball_geom && self.boot_geoms.contains(&b))
                    || (b == self.ball_geom && self.boot_geoms.contains(&a))
                {
                    let force = self.data.contact_force(index)[0].max(0.);
                    if force > 0.1 {
                        let speed = self.ball_speed();
                        let spin = self.ball_spin();
                        let impact = self.impact.get_or_insert(Impact {
                            position: contact.pos,
                            ..Default::default()
                        });
                        impact.peak_force = impact.peak_force.max(force);
                        impact.ball_speed = impact.ball_speed.max(speed);
                        impact.spin = impact.spin.max(spin);
                    }
                }
            }
            self.trail_tick += 1;
            if self.trail_tick.is_multiple_of(10) && self.trail.len() < 4000 {
                self.trail.push(self.ball_position());
            }
        }
    }

    pub fn foot_ball_contact_force(&self) -> f64 {
        let mut max_force = 0.0;
        for (index, contact) in self.data.contact().iter().enumerate() {
            let a = contact.geom[0] as usize;
            let b = contact.geom[1] as usize;
            if (a == self.ball_geom && self.boot_geoms.contains(&b))
                || (b == self.ball_geom && self.boot_geoms.contains(&a))
            {
                let force = self.data.contact_force(index)[0].max(0.);
                if force > max_force {
                    max_force = force;
                }
            }
        }
        max_force
    }

    pub fn set_ball_state(&mut self, pos: [f64; 3], vel: [f64; 3], omega: [f64; 3]) {
        self.data.qpos_mut()[self.ball_qpos..self.ball_qpos + 3].copy_from_slice(&pos);
        self.data.qvel_mut()[self.ball_dof..self.ball_dof + 3].copy_from_slice(&vel);
        self.data.qvel_mut()[self.ball_dof + 3..self.ball_dof + 6].copy_from_slice(&omega);
        self.data.forward();
    }
}

fn norm(values: &[f64]) -> f64 {
    values.iter().map(|x| x * x).sum::<f64>().sqrt()
}

#[cfg(test)]
pub mod tests {
    use super::*;

    #[test]
    pub fn preparacao_ajusta_os_7_eixos_sem_avancar_tempo_fisico() {
        let mut rig = KickRig::load().unwrap();
        let initial_ball_pos = rig.ball_position();

        for i in 0..7 {
            rig.adjust_axis(i, 0.15);
            let q = rig.data.qpos()[rig.axes[i].qpos];
            let target = rig.targets()[i];
            assert!(
                (q - target).abs() < 1e-8,
                "Eixo {} qpos={:.6} difere do target={:.6}",
                i,
                q,
                target
            );
        }

        rig.advance(0.2); // Não deve avançar porque rig.playing == false
        assert!(rig.preparing && !rig.playing);
        assert_eq!(rig.elapsed, 0.0);
        assert_eq!(rig.phase, 0.0);
        assert_eq!(rig.ball_position(), initial_ball_pos);
        assert_eq!(rig.ball_speed(), 0.0);
    }

    #[test]
    pub fn acoplamento_polinomial_do_joelho_mantem_patela_alinhada() {
        let mut rig = KickRig::load().unwrap();
        let knee_idx = 3;

        // Ângulo de flexão leve
        rig.set_axis(knee_idx, 0.2);
        let patella_qpos_1 = rig.data.qpos()[rig.model().jnt_qposadr()
            [rig.model().name_to_id(MjtObjBase::mjOBJ_JOINT, "knee_angle_translation2_r").unwrap()]
            as usize];

        // Ângulo de flexão pronunciada
        rig.set_axis(knee_idx, 1.2);
        let patella_qpos_2 = rig.data.qpos()[rig.model().jnt_qposadr()
            [rig.model().name_to_id(MjtObjBase::mjOBJ_JOINT, "knee_angle_translation2_r").unwrap()]
            as usize];

        assert!(
            patella_qpos_1 != patella_qpos_2,
            "Translação da patela/joelho não respondeu ao acoplamento polinomial do joelho"
        );
    }

    #[test]
    pub fn liberacao_e_reset_da_pose() {
        let mut rig = KickRig::load().unwrap();
        rig.adjust_axis(0, 0.1);
        let prepared_qpos = rig.data.qpos().to_vec();

        rig.toggle_playback();
        assert!(rig.playing && !rig.preparing);
        assert_eq!(rig.data.qpos(), prepared_qpos);

        rig.advance(0.05);
        assert!(rig.elapsed > 0.0);

        rig.reset();
        assert!(rig.preparing && !rig.playing);
        assert_eq!(rig.elapsed, 0.0);
        assert_eq!(rig.trail.len(), 0);
    }

    #[test]
    pub fn posicionamento_e_inclinacao_corporal_deslocam_esqueleto_e_pe() {
        let mut rig = KickRig::load().unwrap();
        rig.apply_preset(KickPreset::NeutralOriginal);
        let initial_foot_pos = rig.data.geom_xpos()[rig.instep_geom];
        let initial_body_pos = rig.data.xpos()[rig.full_body_id];

        // Avança o esqueleto em direção à bola (stance 0 = Y) e desloca lateralmente (stance 1 = X)
        rig.set_stance(0, -0.30);
        rig.set_stance(1, -0.15);
        rig.set_stance(2, -0.08);
        let moved_foot_pos = rig.data.geom_xpos()[rig.instep_geom];
        let moved_body_pos = rig.data.xpos()[rig.full_body_id];

        assert!(
            (moved_body_pos[1] - (initial_body_pos[1] - 0.30)).abs() < 1e-6,
            "O corpo raiz deveria avançar longitudinalmente em Y"
        );
        assert!(
            (moved_body_pos[0] - (initial_body_pos[0] - 0.15)).abs() < 1e-6,
            "O corpo raiz deveria deslocar lateralmente em X"
        );
        assert!(
            moved_foot_pos != initial_foot_pos,
            "A posição global do pé deve acompanhar o deslocamento do esqueleto"
        );

        // Aplica inclinação lateral (stance 3 = Roll) e anteroposterior (stance 4 = Pitch)
        let before_lean_foot = rig.data.geom_xpos()[rig.instep_geom];
        let before_lean_xquat = rig.data.xquat()[rig.full_body_id];
        rig.set_stance(3, -0.35);
        rig.set_stance(4, 0.18);
        let after_lean_foot = rig.data.geom_xpos()[rig.instep_geom];
        let after_lean_xquat = rig.data.xquat()[rig.full_body_id];
        assert!(
            after_lean_foot != before_lean_foot,
            "A inclinação corporal (roll/pitch) deve rotacionar a cadeia cinemática até o pé"
        );
        assert!(
            after_lean_xquat != before_lean_xquat,
            "O quaternion global (xquat) do esqueleto deve responder a roll/pitch"
        );
        // Verifica que a perna de apoio (tibia_l) e os braços (ulna_l, ulna_r) estão fletidos e não retos
        let knee_l_pos = rig.data.xpos()[rig.tibia_l_id];
        let ankle_l_pos = rig.data.xpos()[rig.talus_l_id];
        let hip_l_pos = rig.data.xpos()[rig.femur_l_id];
        assert!(
            knee_l_pos[1] < hip_l_pos[1] - 0.05 && knee_l_pos[1] < ankle_l_pos[1] - 0.03,
            "O joelho de apoio esquerdo deve estar fletido à frente (-Y) do quadril e do tornozelo: hip_y={:.3}, knee_y={:.3}, ankle_y={:.3}",
            hip_l_pos[1],
            knee_l_pos[1],
            ankle_l_pos[1]
        );
        assert_eq!(rig.elapsed, 0.0);
    }

    #[test]
    pub fn presets_de_chute_aplicam_pose_inclinacao_e_posicao() {
        let mut rig = KickRig::load().unwrap();
        rig.apply_preset(KickPreset::InstepDrive);
        assert_eq!(rig.preset, KickPreset::InstepDrive);

        let mut seen = Vec::new();
        for _ in 0..5 {
            seen.push(rig.preset);
            let (expected_offset, expected_lean, expected_ready, expected_follow) =
                rig.preset.parameters();
            assert_eq!(rig.body_offset, expected_offset);
            assert_eq!(rig.body_lean, expected_lean);
            assert_eq!(rig.ready_pose, expected_ready);
            assert_eq!(rig.follow_pose, expected_follow);

            for (i, axis) in rig.axes.iter().enumerate() {
                let actual_q = rig.data.qpos()[axis.qpos];
                let clamped_ready = expected_ready[i].clamp(axis.range[0], axis.range[1]);
                assert!(
                    (actual_q - clamped_ready).abs() < 1e-6,
                    "Preset {:?} eixo {} qpos={:.4} esperado={:.4}",
                    rig.preset,
                    i,
                    actual_q,
                    clamped_ready
                );
            }

            rig.time_scale = 1.0;
            rig.toggle_playback();
            for _ in 0..100 {
                rig.advance(0.005);
            }
            assert!(
                rig.impact.is_some(),
                "Preset {:?} deveria atingir a bola durante o chute",
                rig.preset
            );
            rig.reset();
            rig.next_preset();
        }
        assert_eq!(
            seen,
            vec![
                KickPreset::InstepDrive,
                KickPreset::InsideCurve,
                KickPreset::OutsideCurl,
                KickPreset::ChipLoft,
                KickPreset::NeutralOriginal,
            ]
        );
    }

    #[test]
    pub fn reset_preserva_posicionamento_e_preset_configurados() {
        let mut rig = KickRig::load().unwrap();
        rig.apply_preset(KickPreset::InsideCurve);
        rig.set_stance(0, -0.28);
        rig.set_stance(3, -0.32);
        let expected_xpos = rig.data.xpos()[rig.full_body_id];

        rig.toggle_playback();
        rig.advance(0.05);
        assert!(rig.elapsed > 0.0);

        rig.reset();
        assert_eq!(rig.preset, KickPreset::InsideCurve);
        assert!((rig.stance_control(0) - (-0.28)).abs() < 1e-9);
        assert!((rig.stance_control(3) - (-0.32)).abs() < 1e-9);
        assert!((rig.data.xpos()[rig.full_body_id][1] - expected_xpos[1]).abs() < 1e-6);
    }

    #[test]
    pub fn persistencia_de_sessao_salva_e_restaura_postura_e_articulacoes() {
        let mut rig = KickRig::load().unwrap();
        rig.set_stance(0, -0.22);
        rig.set_stance(1, 0.15);
        rig.set_stance(3, 0.25);
        rig.set_axis(0, 0.35);
        rig.set_axis(3, -0.40);

        let profile = rig.current_profile("Teste Sessao");
        let json = serde_json::to_string_pretty(&profile).unwrap();
        let restored: PoseProfile = serde_json::from_str(&json).unwrap();

        assert_eq!(profile, restored);
        let mut rig2 = KickRig::load().unwrap();
        rig2.apply_profile(&restored);

        assert!((rig2.stance_control(0) - (-0.22)).abs() < 1e-9);
        assert!((rig2.stance_control(1) - 0.15).abs() < 1e-9);
        assert!((rig2.stance_control(3) - 0.25).abs() < 1e-9);
        assert!((rig2.axis_control(0) - 0.35).abs() < 1e-9);
        assert!((rig2.axis_control(3) - (-0.40)).abs() < 1e-9);
    }

    #[test]
    pub fn arsenal_salva_carrega_e_cicla_slots_pessoais() {
        let mut rig = KickRig::load().unwrap();
        rig.arsenal.active_slot = 0;
        rig.set_stance(0, -0.19);
        rig.save_to_current_slot();

        assert_eq!(rig.arsenal.slots[0].body_offset[1], -0.19);

        // Cicla para o próximo slot
        let slot_anterior = rig.arsenal.active_slot;
        rig.cycle_slot();
        assert_eq!(
            rig.arsenal.active_slot,
            (slot_anterior + 1) % rig.arsenal.slots.len()
        );
    }

    #[test]
    pub fn reset_normal_preserva_customizacao_e_reset_fabrica_restaura_padrao() {
        let mut rig = KickRig::load().unwrap();
        rig.apply_preset(KickPreset::InstepDrive);
        let (factory_offset, _, _, _) = KickPreset::InstepDrive.parameters();

        // Customiza avanço e eixo
        rig.set_stance(0, -0.29);
        rig.set_axis(0, 0.28);

        // Reset normal (chute)
        rig.reset();
        assert!(
            (rig.stance_control(0) - (-0.29)).abs() < 1e-9,
            "Reset normal deve manter postura customizada"
        );
        assert!(
            (rig.axis_control(0) - 0.28).abs() < 1e-9,
            "Reset normal deve manter eixo customizado"
        );

        // Reset de fábrica
        rig.reset_to_factory();
        assert!(
            (rig.stance_control(0) - factory_offset[1]).abs() < 1e-9,
            "Reset de fábrica deve restaurar avanço original"
        );
        assert!(
            (rig.axis_control(0) - 0.0).abs() < 1e-9,
            "Reset de fábrica deve zerar ajustes nos eixos"
        );
    }

    #[test]
    pub fn fallback_seguro_para_json_ausente_ou_invalido() {
        let corrompido = "{ \"version\": 1, \"slots\": [ invalid_json ... }";
        let fallback: ArsenalStorage =
            serde_json::from_str(corrompido).unwrap_or_else(|_| ArsenalStorage::default());
        assert_eq!(fallback.version, 1);
        assert_eq!(fallback.slots.len(), 5);
        assert_eq!(fallback.active_slot, 0);
    }
}
