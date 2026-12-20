//! Zero-solver `O(1)` outward-rounded verifier for Michelsen Tangent-Plane Distance (TPD)
//! global phase-instability witnesses (`FW-72.05`; Family 26 + `fs-ivl`).
//!
//! Tiny-TCB design (`<= 80 LOC`): this module contains zero optimization or search loops.
//! It delegates exclusively to `fchem_elements::enclosure::phase_tpd::FloryHuggins::tangent_plane_distance`
//! (outward-rounded `fs-ivl` arithmetic, zero raw `f64::ln`/`exp`/`powi`). If and only if the upper
//! bound of the enclosed `TPD(phi_witness; phi_0)` is strictly negative (`hi < 0.0`), the witness
//! certifies global phase instability of the declared Flory-Huggins mixing energy (`Estimated`, never
//! physical validation).

use fchem_elements::enclosure::Interval;
pub use fchem_elements::enclosure::phase_tpd::{Composition, FloryHuggins};

use crate::refusal::{Refusal, RefusalCode, Result};

/// Zero-solver verification outcome for one candidate trial-phase composition `phi_witness`.
#[derive(Clone, Debug, PartialEq)]
pub enum TpdWitnessVerdict {
    /// Outward-rounded enclosure satisfies `TPD.hi < 0.0`: the feed strictly lowers its declared
    /// Flory-Huggins Gibbs mixing energy by splitting toward `phi_witness`.
    CertifiedUnstable { tpd: Interval },
    /// The supplied witness does not certify instability (`TPD.hi >= 0.0`).
    NotProved { tpd: Interval },
}

/// Zero-solver `O(1)` verifier for a single proposed trial phase `phi_witness` against `phi_0`.
///
/// # Errors
/// Returns `FCHEM-GYM-WITNESS-SCOPE` if the composition dimensions or domain inputs are invalid.
pub fn verify_tpd_instability(
    model: &FloryHuggins,
    phi_0: &Composition,
    phi_witness: &Composition,
) -> Result<TpdWitnessVerdict> {
    let tpd = model.tangent_plane_distance(phi_0, phi_witness).map_err(|e| {
        Refusal::new(
            RefusalCode::WitnessScope,
            format!("TPD witness scope invalid: {}", e.reason),
            "Supply matching positive-feed and valid simplex trial compositions for the declared Flory-Huggins model.",
        )
    })?;
    if tpd.hi() < 0.0 {
        Ok(TpdWitnessVerdict::CertifiedUnstable { tpd })
    } else {
        Ok(TpdWitnessVerdict::NotProved { tpd })
    }
}
