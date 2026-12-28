//! Stable refusal codes from the plan's §29.6 catalogue, with actionable repairs.

use std::fmt;

pub type Result<T> = std::result::Result<T, Refusal>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RefusalCode {
    FormulaSyntax,
    UnknownElement,
    CompositionUnclosed,
    /// §31.8 / §29.6 DATA: a finite composition enclosure lacks a valid support,
    /// expression-class proof or strictly positive denominator bound.
    CompositionEnclosure,
    /// §31.8 / §29.6 DATA: bounds on single fractions offered where one joint realization is needed.
    MarginalComposition,
    Overflow,
    NonFinite,
    UnstatedUncertainty,
    MissingAxis,
    /// The declared protocol extraction is undefined on the supplied trace.
    ExtractUndefined,
    /// A finite DSC window cannot support a full-branch magnitude without the omitted heat.
    DscTailUnbounded,
    /// A conditional rung's declared model domain or input support is violated.
    NetworkDomain,
    PlateauPremise,
    RungSlotSemantics,
    /// A scalar sol fraction or unresolved species inventory cannot give a point migration source.
    SourceUnresolved,
    /// A transport consumer requires a matching mutual-diffusion kind, frame and concentration basis.
    DiffusionKind,
    /// A fixed-domain transport approximation has no declared or supported kinematics.
    TransportKinematics,
    /// A nonpositive thermodynamic factor cannot drive an ordinary Fick transient.
    SpinodalUnregularized,
    /// A migrant transition lacks declared laws or leaves an unexplained inventory delta (§39.2).
    DurabilityTransitionUndeclared,
    /// A crossing request conflicts with or exceeds its temporal path law (§9.7).
    DurabilityPathLawUndeclared,
    ScaleSeparation,
    CellularEndpoint,
    CapsuleIntegrity,
    ScalarReductionUnadmitted,
    NoAdmission,
    /// §45.5 rule 5 (BD-604.02): a `Verified` numerical enclosure without a sound bound over its declared domain. §29.6
    /// lists `fchem-vv` with `fchem-admit` as the raisers; the rule they call lives with the property types here.
    BoundUnproven,
    /// §13.1 (BD-551.03): a molar mass requested for a material declared outside the pinned table's applicability
    /// predicate without isotope data. §29.6 lists `fchem-elements` with `fchem-admit` as the raisers.
    IsotopeConvention,
    /// The §29.6 code that another crate raised, passed on unchanged. A refusal that crosses crates keeps its code, so
    /// that a program can branch on it.
    Raised(&'static str),
}

impl RefusalCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FormulaSyntax => "FCHEM-ID-FORMULA-SYNTAX",
            Self::UnknownElement => "FCHEM-ID-UNKNOWN-ELEMENT",
            Self::CompositionUnclosed => "FCHEM-ID-COMPOSITION-UNCLOSED",
            Self::CompositionEnclosure => "FCHEM-DATA-COMPOSITION-ENCLOSURE",
            Self::MarginalComposition => "FCHEM-DATA-MARGINAL-COMPOSITION",
            Self::Overflow => "FCHEM-NUM-OVERFLOW",
            Self::NonFinite => "FCHEM-NUM-NONFINITE",
            Self::UnstatedUncertainty => "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            Self::DscTailUnbounded => "FCHEM-PROT-TAIL-UNBOUNDED",
            Self::ExtractUndefined => "FCHEM-PROT-EXTRACT-UNDEFINED",
            Self::MissingAxis => "FCHEM-ID-MISSING-AXIS",
            Self::NetworkDomain => "FCHEM-RUNG-OUT-OF-DOMAIN",
            Self::PlateauPremise => "FCHEM-RUNG-PLATEAU-PREMISE",
            Self::RungSlotSemantics => "FCHEM-RUNG-SLOT-SEMANTICS",
            Self::SourceUnresolved => "FCHEM-RUNG-SOURCE-UNRESOLVED",
            Self::DiffusionKind => "FCHEM-RUNG-DIFFUSION-KIND",
            Self::TransportKinematics => "FCHEM-RUNG-TRANSPORT-KINEMATICS",
            Self::SpinodalUnregularized => "FCHEM-RUNG-SPINODAL-UNREGULARIZED",
            Self::DurabilityTransitionUndeclared => "FCHEM-DUR-TRANSITION-UNDECLARED",
            Self::DurabilityPathLawUndeclared => "FCHEM-DUR-PATH-LAW-UNDECLARED",
            Self::ScaleSeparation => "FCHEM-PROT-SCALE-SEPARATION",
            Self::CellularEndpoint => "FCHEM-RUNG-ENDPOINT",
            Self::CapsuleIntegrity => "FCHEM-PROT-CAPSULE-INTEGRITY",
            Self::ScalarReductionUnadmitted => "FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED",
            Self::NoAdmission => "FCHEM-CLM-NO-ADMISSION",
            Self::BoundUnproven => "FCHEM-CLM-BOUND-UNPROVEN",
            Self::IsotopeConvention => "FCHEM-ID-ISOTOPE-CONVENTION",
            Self::Raised(code) => code,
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
