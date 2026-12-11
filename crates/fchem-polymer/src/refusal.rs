//! Typed refusals of `fchem-polymer` (plan §29.6, IO row) and the crate-local construction error.
//!
//! The two IO-row codes this crate owns are defined here and re-exported by `fchem-io` at M2, so the crate graph stays
//! acyclic (§44.2 row 4). A SMILES refusal inside a BigSMILES unit keeps `fchem-molgraph`'s code; an exact-arithmetic
//! overflow keeps `fchem-elements`' code. No code outside §29.6 is minted: an API-built malformed spec is a
//! [`SpecError`], which carries a §29.6 code only when it wraps one.

use fchem_molgraph::IoCode;
use std::fmt;

/// `FCHEM-IO-MWD-INVALID`: invalid MWD — Mn ≤ 0, Mw < Mn, Đ < 1 or missing basis (§13.4, CG0-12).
pub const FCHEM_IO_MWD_INVALID: &str = "FCHEM-IO-MWD-INVALID";
/// `FCHEM-IO-BIGSMILES-DESC`: BigSMILES descriptor outside the supported subset (§13 table).
pub const FCHEM_IO_BIGSMILES_DESC: &str = "FCHEM-IO-BIGSMILES-DESC";

/// The code of a [`Refusal`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Code {
    /// `FCHEM-IO-MWD-INVALID`.
    MwdInvalid,
    /// `FCHEM-IO-BIGSMILES-DESC`.
    BigsmilesDesc,
    /// An `FCHEM-IO-*` code of `fchem-molgraph`, raised by a unit inside a BigSMILES string.
    Graph(IoCode),
    /// An `fchem-elements` code (exact-arithmetic overflow while normalising a trace).
    Exact(fchem_elements::RefusalCode),
}

impl Code {
    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Code::MwdInvalid => FCHEM_IO_MWD_INVALID,
            Code::BigsmilesDesc => FCHEM_IO_BIGSMILES_DESC,
            Code::Graph(code) => code.as_str(),
            Code::Exact(code) => code.as_str(),
        }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal: nothing is returned with it and the input is never repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: Code,
    pub reason: String,
    /// Ranked repairs; the first is the recommended one. Each names the measurement or input that decides it.
    pub next_actions: Vec<String>,
}

impl Refusal {
    pub(crate) fn mwd(reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            code: Code::MwdInvalid,
            reason: reason.into(),
            next_actions: vec![
                repair.into(),
                "Supply the MWD artefact as measured or as the supplier states it (a GPC trace with its calibration \
                 basis, or a named parametric form); nothing is inferred from a name or from moments alone."
                    .to_owned(),
            ],
        }
    }

    pub(crate) fn desc(reason: impl Into<String>) -> Self {
        Self {
            code: Code::BigsmilesDesc,
            reason: reason.into(),
            next_actions: vec![
                "Write one stochastic object {[t] unit, unit; end group [t]} whose descriptors are exactly [$], [<] \
                 or [>] (terminals may be []); indexed, ladder and nested descriptors are outside the M0 subset."
                    .to_owned(),
                "Build the PolymerSpec from repeat-unit graphs through the API instead of the string.".to_owned(),
            ],
        }
    }

    /// A PSMILES repeat unit outside the M0 descriptor subset ([`crate::RepeatUnit::from_psmiles`]; BD-039).
    pub(crate) fn psmiles(reason: impl Into<String>) -> Self {
        Self {
            code: Code::BigsmilesDesc,
            reason: reason.into(),
            next_actions: vec![
                "Supply the repeat unit with exactly two * sites, each bonded to one atom by one single bond; double-, \
                 triple- and quadruple-bond descriptors are outside the M0 BigSMILES subset."
                    .to_owned(),
                "Build the RepeatUnit from its graph with RepeatUnit::new and explicit site types when head-to-tail \
                 typing does not describe the polymer."
                    .to_owned(),
            ],
        }
    }

    pub(crate) fn exact(refusal: fchem_elements::Refusal) -> Self {
        Self {
            code: Code::Exact(refusal.code),
            reason: refusal.reason,
            next_actions: refusal.next_actions,
        }
    }

    pub(crate) fn graph(refusal: fchem_molgraph::Refusal, context: &str) -> Self {
        Self {
            code: Code::Graph(refusal.code),
            reason: format!("{context}: {}", refusal.reason),
            next_actions: refusal.next_actions,
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}

impl std::error::Error for Refusal {}

impl From<fchem_elements::Refusal> for Refusal {
    fn from(refusal: fchem_elements::Refusal) -> Self {
        Self::exact(refusal)
    }
}

/// An API-built spec that is malformed. No §29.6 code is minted for it; [`SpecError::code`] names the wrapped code
/// when the error carries one (a molgraph identity refusal or an MWD refusal).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpecError {
    /// A repeat unit needs at least two attachment sites; an end group exactly one.
    SiteCount { role: &'static str, found: usize },
    /// Every `*` vertex needs a type, and only `*` vertices take one.
    SiteTyping(String),
    /// A site must be terminal: one single bond to an atom.
    SiteBond { vertex: usize },
    /// A spec needs at least one repeat unit.
    NoRepeatUnits,
    /// The same typed repeat unit (or end group) listed twice.
    Duplicate(&'static str),
    /// A linear architecture whose unit is not bifunctional, or a malformed architecture parameter.
    Architecture(String),
    /// A blank or malformed record field.
    Field(String),
    /// A typed refusal from identity or MWD validation.
    Refused(Refusal),
}

impl SpecError {
    /// The §29.6 code this error carries, if any.
    pub fn code(&self) -> Option<&'static str> {
        match self {
            SpecError::Refused(refusal) => Some(refusal.code.as_str()),
            _ => None,
        }
    }
}

impl From<Refusal> for SpecError {
    fn from(refusal: Refusal) -> Self {
        SpecError::Refused(refusal)
    }
}

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpecError::SiteCount { role, found } => {
                write!(
                    f,
                    "a {role} has the wrong number of attachment sites ({found})"
                )
            }
            SpecError::SiteTyping(reason)
            | SpecError::Architecture(reason)
            | SpecError::Field(reason) => f.write_str(reason),
            SpecError::SiteBond { vertex } => write!(
                f,
                "attachment site {vertex} is not terminal (one single bond to an atom)"
            ),
            SpecError::NoRepeatUnits => {
                f.write_str("a polymer spec needs at least one repeat unit")
            }
            SpecError::Duplicate(what) => write!(f, "the same {what} is listed twice"),
            SpecError::Refused(refusal) => write!(f, "{refusal}"),
        }
    }
}

impl std::error::Error for SpecError {}
