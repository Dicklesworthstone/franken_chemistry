//! Pure, conditional SR2 thermal and species-transport models from plan §16.
//!
//! Model enclosures are Estimated and unadmitted. They neither certify a
//! product nor grant authority to a measured-property declaration.

#![forbid(unsafe_code)]

// The command modules and the files they share in `annex/support/` name this crate from outside.
extern crate self as fchem_rung_meso;

pub mod cellular;
pub mod cli;
pub mod conductivity;
pub mod contact;
pub mod decide_touch;
pub mod dsc;
pub mod film_migration;
pub mod foam;
pub mod frozen;
pub mod fusion;
pub mod handoff;
pub mod melt_window;
pub mod melting_neighbour;
pub mod migration;
pub mod pcm_coupled;
pub mod pcm_coupled_inventory;
pub mod pcm_history;
pub mod pcm_inventory;
pub mod pcm_population;
pub mod touch;
pub mod virial;

use fchem_elements::{Rational, RationalInterval, Refusal, RefusalCode, Result};
use fchem_formulation::{InputKind, QuantityInput};

pub(crate) fn domain(reason: impl Into<String>, repair: &str) -> Refusal {
    Refusal::new(RefusalCode::NetworkDomain, reason, repair)
}

pub(crate) fn positive_range(value: RationalInterval, name: &str) -> Result<()> {
    if value.lo() <= Rational::ZERO {
        return Err(domain(
            format!("{name} must have strictly positive bounds"),
            "Supply a positive interval in the declared units.",
        ));
    }
    Ok(())
}

pub(crate) fn material_positive(value: &QuantityInput, name: &str) -> Result<()> {
    positive_range(value.bounds(), name)?;
    if value.kind() == InputKind::Command {
        return Err(domain(
            format!("{name} requires a sourced material-property declaration"),
            "Provide the measurement, specification, or explicitly illustrative property source.",
        ));
    }
    Ok(())
}

pub(crate) fn fraction_input(value: &QuantityInput, name: &str) -> Result<()> {
    if value.bounds().lo() < Rational::ZERO || value.bounds().hi() > Rational::ONE {
        return Err(domain(
            format!("{name} must lie wholly in [0, 1]"),
            "Supply a normalized fraction with its stated mass or volume basis.",
        ));
    }
    Ok(())
}
