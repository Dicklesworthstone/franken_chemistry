//! Joint uncertainty source graph and budget compiler (`BD-452`; §6.3, §6.7, §6.9, §12.3;
//! **ADR-073**, **INV-CLM-73**, `G-CLM-73`).
//!
//! Decision record: **ADR-073** (App. J) defines uncertainty as a joint graph of named sources
//! (`SourceContribution`; `fchem-claim::budget`): shared sources cancel only where shown shared,
//! unknown dependence takes the conservative bound `Σ |sensitivity| × u`, nothing is counted
//! twice (`FCHEM-CLM-SOURCE-DOUBLE-COUNT`, `PD-174`), units and sensitivities are verified through
//! `fs-qty` without silent coercion (`FCHEM-CLM-UNIT-SENSITIVITY`), and the four uncertainty kinds
//! stay strictly separate.
//!
//! Sibling arms of ADR-073:
//! - **BD-453**: target-scoped `MeasurementModel` with typed components and `ReferenceScope`
//!   (`fchem-specimen`, `G-ID-04`);
//! - **BD-454**: `Estimand` and registered `ProtocolTransfer` comparability (`fchem-registry`,
//!   `G-ID-70`).

pub mod compile;
pub mod source;
pub mod units;

#[cfg(test)]
mod grant_tests;

pub use compile::{
    BudgetStatus, CompiledBudget, CompiledContribution, DependenceBlock, DerivedTerm, KindBudget,
    SourceGraph, SourceMagnitude, SourceNode, compile_anchored_contrast_budget, compile_budget,
    compile_derived, conjunction_bound,
};
pub use source::{
    SourceContribution, SourceScope, UncertaintyKind, UncertaintySourceId, claim_carries_uncertainty,
    validate_claim_sources,
};
pub use units::{BudgetUnit, SensitivityRef};
