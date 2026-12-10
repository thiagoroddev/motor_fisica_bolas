//! Núcleo da física de bolas: solver de contato, cenas, globo de sorteio e ciclo do sorteio.
//!
//! Não depende de Bevy nem de plataforma (ADR-008): o app, as simulações em massa e a web usam o
//! mesmo código. O app o enxerga como `crate::physics` (`src/physics/mod.rs`).

pub mod ambiente;
pub mod ball_contact;
pub mod body_contact;
pub mod chuteira;
pub mod globe;
pub mod implements;
pub mod interactor;
pub mod kinematic;
pub mod math;
pub mod profile;
pub mod rc_car;
pub mod referencia;
pub mod scene;
pub mod semente;
pub mod solver;
pub mod sorteio;

#[cfg(test)]
mod spike_ambiente;
