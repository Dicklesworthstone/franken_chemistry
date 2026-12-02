//! Stable refusal codes from the plan's §29.6 catalogue, with actionable repairs.

use std::fmt;

pub type Result<T> = std::result::Result<T, Refusal>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RefusalCode {
    FormulaSyntax,
    SmilesSyntax,
    SmilesValence,
    SmilesUnsupported,
    SmilesStereoAmbiguous,
    GraphSizeCap,
    MwdInvalid,
    UnknownElement,
    IsotopeConvention,
    UnknownComposition,
    CompositionUnclosed,
    CompositionEnclosure,
    Overflow,
    NonFinite,
    UnstatedUncertainty,
    MissingAxis,
    NetworkDomain,
    PlateauPremise,
    RungSlotSemantics,
    ScaleSeparation,
    CellularEndpoint,
    CapsuleIntegrity,
    ScalarReductionUnadmitted,
    NoAdmission,
}

impl RefusalCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SmilesSyntax => "FCHEM-IO-SMILES-SYNTAX",
            Self::SmilesValence => "FCHEM-IO-SMILES-VALENCE",
            Self::SmilesUnsupported => "FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED",
            Self::SmilesStereoAmbiguous => "FCHEM-IO-SMILES-STEREO-AMBIG",
            Self::MwdInvalid => "FCHEM-IO-MWD-INVALID",
            Self::GraphSizeCap => "FCHEM-IO-GRAPH-SIZE-CAP",
            Self::FormulaSyntax => "FCHEM-ID-FORMULA-SYNTAX",
            Self::IsotopeConvention => "FCHEM-ID-ISOTOPE-CONVENTION",
            Self::UnknownElement => "FCHEM-ID-UNKNOWN-ELEMENT",
            Self::UnknownComposition => "FCHEM-ID-UNKNOWN-COMPOSITION",
            Self::CompositionUnclosed => "FCHEM-ID-COMPOSITION-UNCLOSED",
            Self::CompositionEnclosure => "FCHEM-DATA-COMPOSITION-ENCLOSURE",
            Self::Overflow => "FCHEM-NUM-OVERFLOW",
            Self::NonFinite => "FCHEM-NUM-NONFINITE",
            Self::UnstatedUncertainty => "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            Self::MissingAxis => "FCHEM-ID-MISSING-AXIS",
            Self::NetworkDomain => "FCHEM-RUNG-OUT-OF-DOMAIN",
            Self::PlateauPremise => "FCHEM-RUNG-PLATEAU-PREMISE",
            Self::RungSlotSemantics => "FCHEM-RUNG-SLOT-SEMANTICS",
            Self::ScaleSeparation => "FCHEM-PROT-SCALE-SEPARATION",
            Self::CellularEndpoint => "FCHEM-RUNG-ENDPOINT",
            Self::CapsuleIntegrity => "FCHEM-PROT-CAPSULE-INTEGRITY",
            Self::ScalarReductionUnadmitted => "FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED",
            Self::NoAdmission => "FCHEM-CLM-NO-ADMISSION",
        }
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub code: RefusalCode,
    pub reason: String,
    pub next_actions: Vec<String>,
}

impl Refusal {
    pub fn new(
        code: RefusalCode,
        reason: impl Into<String>,
        next_action: impl Into<String>,
    ) -> Self {
        Self {
            code,
            reason: reason.into(),
            next_actions: vec![next_action.into()],
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.reason)
    }
}

impl std::error::Error for Refusal {}
