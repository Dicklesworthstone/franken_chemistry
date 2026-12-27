//! Conditional transport of nonreacting mass bins, plan §16.4 / BD-353.
//!
//! Sources retain their identities and assumptions. A chemical sol total is a
//! constraint on those sources, never a substitute for their diffusivities.
//! No result here is an extractables measurement, a tack verdict or an admission.

pub mod accumulation;
pub mod coexistence;
mod diffusion;
pub mod inventory;
mod kinematics;
pub mod network;
pub mod phase_tpd;
mod slab;
pub mod solution;
pub mod uptake;

pub use accumulation::{
    AccumulationResult, SinkExperiment, SinkModel, SpeciesAccumulation, accumulate,
    point_accumulation,
};
pub use diffusion::ConstantDiffusion;
pub use inventory::{
    Face, MassLedger, MassTransfer, MobileOrigin, MobileSpecies, MobileSpeciesInventory, Reservoir,
};
pub use kinematics::FixedDomain;
pub use network::{NetworkMobileAssignment, NetworkMobileInventory};

use fchem_elements::{Refusal, RefusalCode, Result};

pub(crate) fn source_unresolved(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::SourceUnresolved,
        reason,
        "Supply named nonreacting mobile bins with sourced amount and diffusion support; use extract GPC or LC-MS to resolve soluble fragments, or retain the admissible accumulation range.",
    )
}

pub(crate) fn text_present(value: &str, name: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 4096 || value.chars().any(char::is_control) {
        return Err(source_unresolved(format!(
            "{name} must contain 1 to 4096 bytes of non-control source or identity text"
        )));
    }
    Ok(())
}
