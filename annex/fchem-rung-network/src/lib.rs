#![forbid(unsafe_code)]

//! Ideal A–B step-growth network statistics under declared functionality and conversion.
//!
//! These are conditional model estimates with no admission grants. Group counts
//! determine the branching statistics. Gram masses determine species sol shares.

// The command modules and the files they share in `annex/support/` name this crate from outside.
extern crate self as fchem_rung_network;

pub mod ambiguity;
pub mod bound;
pub mod cli;
pub mod deformation;
pub mod entanglement;
pub mod equilibrium;
pub mod gel;
pub mod input;
pub mod krawczyk;
pub mod plateau;
pub mod range;
pub mod recursion;
pub mod scission;
pub mod tg;

pub use ambiguity::{AmbiguityGelPoint, GelSetVerdict, GelThresholdRange, gel_point_over_sets};
pub use entanglement::{
    EntangledPlateauResponse, EntanglementModel, EntanglementReference, LangleyLinearPrecursors,
};
pub use gel::{GelPoint, gel_point, rational_enclosure};
pub use input::{FunctionalityDistribution, NetworkInput, NetworkSpecies};
pub use scission::{RandomBondScission, ReverseGelPoint, ScissionSolution, solve_scission};
pub use tg::{DiBenedettoModel, DiBenedettoValidity, TgParameter, TgPrediction};

pub use krawczyk::{
    BOUND_UNPROVEN_CODE, KrawczykCertificate, KrawczykRefusal, MacoskoMillerSystem,
    PolynomialIdentityWitness, RewriteWitnessError, RootCertification, krawczyk_step,
    verify_survival_identity_q,
};
pub use recursion::{
    GroupSide, NetworkPoint, NetworkRegime, NetworkSolution, RootReceipt, SpeciesSol, solve,
    solve_at,
};

use fchem_elements::{Rational, Refusal, RefusalCode};

/// The nearest hundredth, for a message.
pub fn shown(value: Rational) -> String {
    let scaled = value
        .checked_mul(Rational::integer(100))
        .and_then(|v| v.checked_add(Rational::new(1, 2)?));
    let Ok(scaled) = scaled else {
        return value.to_string();
    };
    let whole = scaled.numerator().div_euclid(scaled.denominator());
    let sign = if whole < 0 { "-" } else { "" };
    let (units, rest) = (whole.unsigned_abs() / 100, whole.unsigned_abs() % 100);
    let digits = format!("{sign}{units}.{rest:02}");
    digits
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

/// All digits of a value for a message, or its fraction if it has more than twelve decimals.
pub fn digits(value: Rational) -> String {
    let mut scaled = value;
    for places in 0..=12 {
        if scaled.denominator() == 1 {
            let sign = if scaled.numerator() < 0 { "-" } else { "" };
            let text = format!(
                "{:0>width$}",
                scaled.numerator().unsigned_abs(),
                width = places + 1
            );
            let (whole, rest) = text.split_at(text.len() - places);
            let point = if places == 0 { "" } else { "." };
            return format!("{sign}{whole}{point}{rest}");
        }
        let Ok(next) = scaled.checked_mul(Rational::integer(10)) else {
            break;
        };
        scaled = next;
    }
    value.to_string()
}

pub(crate) fn domain(reason: impl Into<String>, repair: impl Into<String>) -> Refusal {
    Refusal::new(RefusalCode::NetworkDomain, reason, repair)
}
