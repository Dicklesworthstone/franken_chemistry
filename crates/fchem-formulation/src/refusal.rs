//! Typed refusals for the BD-041 surfaces (plan §29.6 ID and NUM rows).
//!
//! The SR0 kernels ([`crate::compile_pu`], [`crate::ExactSimplex`], the unit kinds) keep `fchem_elements::Refusal`, so
//! their committed behaviour is unchanged. `fchem_elements::RefusalCode` is a closed enum without
//! `FCHEM-ID-UNKNOWN-COMPOSITION`, which this crate raises (§29.6 ID row: "`fchem-formulation`: an
//! `IngredientRef::OpaqueGrade` or unverified composition offered where resolved composition is required, §31.1"), so
//! the recipe, ingredient and identity surfaces return [`FormulationRefusal`], whose code is either a shared
//! `fchem-elements` code or that one. No code outside §29.6 is minted.

use fchem_elements::{Refusal, RefusalCode};
use std::fmt;

/// The §29.6 codes fchem-formulation raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FormulationCode {
    /// A shared code: `FCHEM-ID-COMPOSITION-UNCLOSED`, `FCHEM-ID-MISSING-AXIS`, `FCHEM-NUM-OVERFLOW`,
    /// `FCHEM-NUM-NONFINITE` or `FCHEM-CLM-UNSTATED-UNCERTAINTY`.
    Core(RefusalCode),
    /// `FCHEM-ID-UNKNOWN-COMPOSITION` (B4 `UnknownIngredientComposition`): a composition-dependent operation offered an
    /// ingredient whose composition is not resolved (an opaque grade, or a composition held only as a ledger
    /// hypothesis).
    UnknownComposition,
    /// A finite DSC window has no support for the omitted heat (plan §48.6).
    DscTailUnbounded,
    /// `FCHEM-DATA-COMPOSITION-ENCLOSURE` (§29.6 DATA row, owner `fchem-formulation`): a fraction requested over a
    /// denominator whose lower bound is not strictly positive. The joint `RealizedComposition` that owns it at large is
    /// BD-554's; here it guards the §31.6 derivation rows (`basis::final_after_co2_rows`).
    CompositionEnclosure,
    /// `FCHEM-GYM-WITNESS-SCOPE` (§29.6 GYM row): feasibility or impossibility certificate queried
    /// outside its declared linear recipe family or with mismatched variable/scope dimensions.
    WitnessScope,
    /// A structure-input code passed through unchanged from `fchem-molgraph` (`FCHEM-IO-SMILES-*`,
    /// `FCHEM-IO-GRAPH-SIZE-CAP`) when a recipe names an ingredient by SMILES; the catalogue spelling is kept.
    Io(&'static str),
}

impl FormulationCode {
    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Core(code) => code.as_str(),
            Self::DscTailUnbounded => RefusalCode::DscTailUnbounded.as_str(),
            Self::UnknownComposition => "FCHEM-ID-UNKNOWN-COMPOSITION",
            Self::CompositionEnclosure => "FCHEM-DATA-COMPOSITION-ENCLOSURE",
            Self::WitnessScope => "FCHEM-GYM-WITNESS-SCOPE",
            Self::Io(code) => code,
        }
    }
}

impl fmt::Display for FormulationCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal: nothing is returned with it and the input is never repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulationRefusal {
    pub code: FormulationCode,
    pub reason: String,
    /// Ranked repairs; the first is the recommended one.
    pub next_actions: Vec<String>,
    /// What would decide the question: the datasheet, structure or measurement that is missing (BD-041.03 [U]
    /// default: a `needed` list). Empty when the repair is an input correction.
    pub needed: Vec<String>,
}

impl FormulationRefusal {
    pub fn new(
        code: FormulationCode,
        reason: impl Into<String>,
        next_action: impl Into<String>,
    ) -> Self {
        Self {
            code,
            reason: reason.into(),
            next_actions: vec![next_action.into()],
            needed: Vec::new(),
        }
    }

    pub(crate) fn core(
        code: RefusalCode,
        reason: impl Into<String>,
        next_action: impl Into<String>,
    ) -> Self {
        Self::new(FormulationCode::Core(code), reason, next_action)
    }

    /// Put the place in the file before the reason, so that a reader finds the value without a search.
    pub(crate) fn within(mut self, place: &str) -> Self {
        self.reason = format!("{place}: {}", self.reason);
        self
    }

    pub(crate) fn needing(mut self, needed: Vec<String>) -> Self {
        self.needed = needed;
        self
    }
}

impl From<Refusal> for FormulationRefusal {
    fn from(refusal: Refusal) -> Self {
        Self {
            code: FormulationCode::Core(refusal.code),
            reason: refusal.reason,
            next_actions: refusal.next_actions,
            needed: Vec::new(),
        }
    }
}

impl fmt::Display for FormulationRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}

impl std::error::Error for FormulationRefusal {}

pub type FormulationResult<T> = std::result::Result<T, FormulationRefusal>;
