//! Planted fixtures owned by `fchem-vv` (ADR-009).
//!
//! **PD-04** (§48.1): the honest explicit enthalpy-method Stefan solver. Its temperature ladder has local orders 0.66,
//! 1.22, 2.71, 2.00, 2.00 and a global least-squares fit of 1.81 (B6 §2.2, executed offline). The plan records the
//! orders, not the error norms, so the ladder here is reconstructed from the published orders: h halves from 0.1 and
//! the coarsest error is 1e-2; each finer error is the coarser one divided by 2^p. Any such reconstruction has the same
//! local orders and the same global fit, which is all G-VV-CG1-02 reads. Green on this fixture does NOT re-run the
//! Stefan solver; it proves the rule's behaviour on the ladder the plan reports.

use crate::gauntlet::asymptotic::{Ladder, OrderClaim};

/// PD-04's published temperature local orders, coarsest pair first (§48.1).
pub const PD04_T_LOCAL_ORDERS: [f64; 5] = [0.66, 1.22, 2.71, 2.00, 2.00];

/// PD-04's published global fit, as printed (two decimals).
pub const PD04_GLOBAL_FIT_PRINTED: &str = "1.81";

/// Coarsest mesh parameter of the reconstruction.
pub const PD04_H0: f64 = 0.1;

/// Coarsest error norm of the reconstruction.
pub const PD04_E0: f64 = 1e-2;

/// Refinement ratio of the reconstruction (read back from the ladder by the fitter, never assumed).
pub const PD04_RATIO: f64 = 2.0;

/// The PD-04 temperature ladder, reconstructed from its published local orders.
#[must_use]
pub fn pd04_t_ladder() -> Ladder {
    let mut hs = vec![PD04_H0];
    let mut errors = vec![PD04_E0];
    for p in PD04_T_LOCAL_ORDERS {
        let (h, e) = (hs[hs.len() - 1], errors[errors.len() - 1]);
        hs.push(h / PD04_RATIO);
        errors.push(e / PD04_RATIO.powf(p));
    }
    Ladder::new(hs, errors)
        .unwrap_or_else(|e| unreachable!("the PD-04 reconstruction is a valid ladder: {e}"))
}

/// The planted arm: an implementation that reports the global least-squares fit over every level (PD-04's 1.81).
#[must_use]
pub fn pd04_global_fit_claim() -> OrderClaim {
    let ladder = pd04_t_ladder();
    let last = ladder.len() - 1;
    OrderClaim {
        reported: ladder.global_fit(),
        ladder,
        first_level: 0,
        last_level: last,
    }
}
