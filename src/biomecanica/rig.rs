//! Recurso cinemático e mecânico multi-corpo do chute biomecânico (MyoSim + MuJoCo).

use bevy::prelude::Resource;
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
pub const FOLLOW: [f64; 7] = [0.95, -0.08, 0., 0.12, 0., 0., 0.];
pub const DT: f64 = 0.001;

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
    pub data: MjData<Arc<MjModel>>,
    pub axes: [Axis; 7],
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
    pub ball_qpos: usize,
    ball_dof: usize,
    ball_geom: usize,
    boot_geoms: Vec<usize>,
    pub instep_geom: usize,
    trail_tick: usize,
}

impl KickRig {
    pub fn load() -> Result<Self, String> {
        let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/models/free_kick.xml");
        if !path.exists() {
            path = PathBuf::from("assets/models/free_kick.xml");
        }
        let model = Arc::new(MjModel::from_xml(path).map_err(|e| e.to_string())?);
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
        let mut rig = Self {
            data: MjData::new(model),
            axes,
            adjustments: [0.; 7],
            manual: READY,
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
            ball_qpos,
            ball_dof,
            ball_geom,
            boot_geoms,
            instep_geom,
            trail_tick: 0,
        };
        rig.reset();
        Ok(rig)
    }

    pub fn model(&self) -> &MjModel {
        self.data.model()
    }

    pub fn reset(&mut self) {
        self.data.reset_keyframe(0).expect("pose inicial ausente");
        self.data.forward();
        self.adjustments = [0.; 7];
        self.manual = READY;
        self.phase = 0.;
        self.elapsed = 0.;
        self.accumulator = 0.;
        self.playing = false;
        self.preparing = true;
        self.impact = None;
        self.fault = None;
        self.trail.clear();
        self.trail_tick = 0;
        self.preview_preparation();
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
        let hip = t * t * (3. - 2. * t);
        let knee_t = ((t - 0.12) / 0.80).clamp(0., 1.);
        let knee = knee_t * knee_t * (3. - 2. * knee_t);
        std::array::from_fn(|i| READY[i] + (FOLLOW[i] - READY[i]) * if i == 3 { knee } else { hip })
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
        self.preparing = false;
        let targets = self.targets();
        self.data.ctrl_mut().copy_from_slice(&targets);
        self.data.step();
        self.elapsed += DT;
        self.phase = (self.phase + DT * self.swing_speed / 0.55).min(1.);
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
}
