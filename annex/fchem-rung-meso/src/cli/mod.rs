//! The commands of this crate: arguments in, one JSON record and an exit code out.
//!
//! `fchem` runs them (`annex/fchem-cli`), and each is also a program of its own under `examples/`.

mod composition;
pub mod documents;
pub mod foam;
pub mod foam_thermal;
pub mod j0_foam_recharge;
pub mod j0_thermal;
pub mod json;
pub mod pcm_fixture;
pub mod phase_stability;
pub mod recharge;
pub mod recharge_history;
pub mod recipe_foam_recharge;
pub mod thermal;
pub mod visco_pcm_b;

pub use fchem_rung_network::cli::bound_pu;
