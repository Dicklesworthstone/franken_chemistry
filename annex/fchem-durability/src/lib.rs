//! Exact, declared-extent migrant bookkeeping (plan §39.2; BD-354).
//!
//! Physical transfer, stoichiometric binding, reaction and persistent structural
//! changes remain distinct. The caller supplies the laws and extents; this crate
//! does not infer reaction rates, predict damage or grant scientific admission.
//! Physical outputs remain Estimated/unadmitted even when the accounting is exact.

#![forbid(unsafe_code)]

// The command modules and the files they share in `annex/support/` name this crate from outside.
extern crate self as fchem_durability;

pub mod cli;
pub mod crossing;
mod film_transport;
mod inventory;
mod ledger;
mod mechanism;
mod network_mechanics;
mod network_scission;
pub mod retention;
mod tack;
pub mod tack_documents;
pub mod tack_panel;
mod transition;

pub use fchem_elements::{Rational, Refusal, RefusalCode, Result};
pub use fchem_formula::Formula;
pub use film_transport::*;
pub use inventory::*;
pub use ledger::*;
pub use mechanism::*;
pub use network_mechanics::*;
pub use network_scission::*;
pub use tack::*;
pub use transition::*;

pub(crate) fn undeclared(reason: impl Into<String>) -> Refusal {
    Refusal::new(
        RefusalCode::DurabilityTransitionUndeclared,
        reason,
        "Declare every species, location, forward law, reverse law or irreversibility, and transfer or molar reaction extent; include removed material and bound network groups. Measured rates or an admitted rate card are needed to predict kinetics.",
    )
}

pub(crate) fn text_field(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.len() > 1024 || value.chars().any(char::is_control) {
        return Err(undeclared(format!(
            "{field} must contain 1–1024 bytes of nonblank text without control characters"
        )));
    }
    Ok(())
}
