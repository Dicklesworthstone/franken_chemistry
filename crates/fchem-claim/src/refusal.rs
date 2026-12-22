//! Typed `FCHEM-CLM-*` refusals raised by `fchem-claim` (plan §7.6; §29.6 CLM authority and CLM use rows).
//!
//! `fchem_elements::RefusalCode` is a closed enum without CLM codes, so this crate carries its own code type with the
//! same shape (code, reason, ranked repairs), as `fchem-molgraph` does for its IO codes. Malformed canonical bytes keep
//! the shared codec's own code ([`RefusalCode::Codec`]), so no code outside §29.6 is minted here.

// BD-066.03 / .04: the typed refusal value `{code, what, fix}`, its M0 `EvidenceActionPlan` fix, the requirement it
// answers, the MR47 screen, plan assembly and the resolvable-fix check (§7.6, §39.8, §39.10).
pub mod mr47;
pub mod plan;
pub mod plan_assembly;
// BD-068.06: INV-WEDGE-05's proxy-transfer and gate-as-evidence check, with the KILL-WEDGE-14 status record.
pub mod proxy_transfer;
pub mod requirement;
pub mod resolvable;
pub mod value;

use std::fmt;

/// The codes this crate raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalCode {
    /// `FCHEM-CLM-RAW-COLOR`: a raw `Color::Validated` or `Verified` built outside `fchem-admit` (App. K).
    RawColor,
    /// `FCHEM-CLM-FLIP-UNCALIBRATED`: a flip probability offered without a calibration receipt for the edit class
    /// (INV-CLM-05).
    FlipUncalibrated,
    /// `FCHEM-CLM-UNSTATED-UNCERTAINTY`: an estimated declaration whose estimator identity is unusable or whose
    /// dispersion is NaN or negative, so its uncertainty source is not stated (A6).
    UnstatedUncertainty,
    /// `FCHEM-ID-STATE-REQUIRED` (alias `FCHEM-RUNG-STATE-REQUIRED`, §29.6 alias table): a state-sensitive slot offered a
    /// subject without a `StateCheckpointRef`, or a §8.6 state-sensitive quantity registered state-independent
    /// (INV-RUNG-02, §8.6).
    StateRequired,
    /// `FCHEM-RUNG-SLOT-SEMANTICS`: a slot filled by a quantity whose `SlotSemantics` or quantity kind differ from the
    /// slot's with no registered §12.3 conversion, or a semantics record §12.2 forbids (a tensor of tensors, a tensor
    /// without a frame, D(T) only) (INV-RUNG-50).
    SlotSemantics,
    /// `FCHEM-CLM-NO-ADMISSION`: an `Admitted` slot verdict where no admission exists (BD-450 owns grants).
    NoAdmission,
    /// `FCHEM-CLM-PROXY-TRANSFER`: a formulation claim whose evidence chain holds no independently eligible
    /// formulation-level measured pair (only proxy gates or non-formulation claims), or cites a non-formulation claim
    /// beside one (INV-WEDGE-05; KILL-WEDGE-14 on a flagship journey; BD-068.06).
    ProxyTransfer,
    /// `FCHEM-CLM-GATE-AS-EVIDENCE`: a formulation output citing a gate result as evidence, even beside an eligible
    /// formulation-level measured pair (§29.6, INV-WEDGE-05; BD-068.06).
    GateAsEvidence,
    /// `FCHEM-CLM-PERMISSION-EXCEEDED`: a use of a held grant kind outside that grant's scope (separation, edit
    /// class, threshold, margin, population), a use outside its permission-policy row, or a policy that does not load
    /// (§6.4, INV-CLM-71; BD-450).
    PermissionExceeded,
    /// `FCHEM-CLM-NO-IMPLICATION`: one grant kind requested on another's strength, or a request no held grant
    /// supports, without an implication rule IR-1…IR-4 (§6.4; BD-450).
    NoImplication,
    /// `FCHEM-CLM-NO-MONOTONE-MAP`: `Rank` across scales without a declared monotone map, or through a map declared
    /// monotone that is not monotone on its domain (INV-CLM-06; BD-450.06).
    NoMonotoneMap,
    /// `FCHEM-CLM-NO-USEFUL-BOUND`: a `NoUsefulBound` claim offered for a grant (GR-0, §6.4).
    NoUsefulBound,
    /// `FCHEM-CLM-OUT-OF-REGIME`: an out-of-domain claim offered for a grant (GR-0, §6.4) or a certified
    /// Sliced-W1 covariate shift exceeding the declared threshold (`FW-72.09`).
    OutOfRegime,
    /// `FCHEM-CLM-INSUFFICIENT-CLUSTERS`: fewer than `n_min` distinct dependence clusters offered for shift
    /// certification or finite-sample statistical bounds (`FW-72.09`, §29.6).
    InsufficientClusters,
    /// `FCHEM-GYM-PSEUDOREPLICATION`: duplicate `DependenceGroupRef` clusters offered as independent units
    /// (`FW-72.09`, `BD-555`, §29.6).
    Pseudoreplication,
    /// `FCHEM-CLM-SELECTION-NOT-COVERED`: conformal or predictive query offered under a frame or selection
    /// policy not covered by the declared exchangeability scope (`FW-71.09`, `NL-71`, A12, §29.6).
    SelectionNotCovered,
    /// `FCHEM-CLM-SOURCE-DOUBLE-COUNT`: an uncertainty source counted twice in a budget, including a
    /// reference noise already contained in a fitted discrepancy (§6.7, §6.9, PD-174; BD-452.03).
    SourceDoubleCount,
    /// `FCHEM-CLM-UNIT-SENSITIVITY`: unit or sensitivity mis-scaling in a joint uncertainty budget,
    /// checked through `fs-qty` without silent coercion (§6.7, §6.9, §29.6, G-CLM-73; BD-452.04).
    UnitSensitivity,
    /// `FCHEM-ID-MISSING-AXIS`: query or §12.3 slot conversion missing a declared axis (e.g., ν or K for
    /// elastic shear → Young, J for swollen density/energy, or partial specific volumes for a flux frame
    /// change) (§7.6, §12.3, §29.6; BD-350).
    MissingAxis,
    /// `FCHEM-RUNG-DIFFUSION-KIND`: self or tracer D* offered for a Fick mutual diffusivity slot at finite
    /// loading without an admitted thermodynamic-factor Γ provider, or without frame/basis (§12.3, §16.6,
    /// §29.6, PD-151; BD-350.07).
    DiffusionKind,
    /// `FCHEM-RUNG-SOURCE-UNRESOLVED`: a point migration flux requested from a scalar sol fraction `w_sol`
    /// or an underidentified inventory (§12.3, §16.4, §29.6; BD-350.07).
    SourceUnresolved,
    /// `FCHEM-DUR-TRANSITION-UNDECLARED`: a species amount changes across the six §12.3 reservoirs (bulk,
    /// surface, wipe, counterface, vapour, external) with no booked reaction extent or transfer (§12.3,
    /// §29.6, §39.2; BD-350.07).
    TransitionUndeclared,
    /// `FCHEM-RUNG-SPINODAL-UNREGULARIZED`: a transient inside a negative-Γ spinodal region without an
    /// admitted square-gradient free energy (§12.3, §16.4, §29.6; BD-350).
    SpinodalUnregularized,
    /// `FCHEM-RUNG-OUT-OF-DOMAIN` (alias `FCHEM-REF-301`): input outside the rung or conversion's validity
    /// domain (INV-RUNG-03, §12.7, §29.6; BD-350).
    OutOfDomain,
    /// `FCHEM-CLM-ENDPOINT-SCOPE`: an `EndpointValidation` receipt tampered with, transferred to another
    /// claim, reused on a pipeline component (`PD-172`, `NL-70`), or mismatched on any of the six bound axes
    /// (pipeline digest, endpoint, loss, population, selection policy, protocol, risk contract, or policy
    /// fingerprint) (GR-8, NL-70, INV-CLM-04, ADR-071; BD-459).
    EndpointScope,
    /// A malformed canonical encoding, with the shared codec's code (`FCHEM-ID-COMPOSITION-UNCLOSED`).
    Codec(fchem_elements::RefusalCode),
}

impl RefusalCode {
    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RawColor => "FCHEM-CLM-RAW-COLOR",
            Self::FlipUncalibrated => "FCHEM-CLM-FLIP-UNCALIBRATED",
            Self::UnstatedUncertainty => "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            Self::StateRequired => "FCHEM-ID-STATE-REQUIRED",
            Self::SlotSemantics => "FCHEM-RUNG-SLOT-SEMANTICS",
            Self::NoAdmission => "FCHEM-CLM-NO-ADMISSION",
            Self::ProxyTransfer => "FCHEM-CLM-PROXY-TRANSFER",
            Self::GateAsEvidence => "FCHEM-CLM-GATE-AS-EVIDENCE",
            Self::PermissionExceeded => "FCHEM-CLM-PERMISSION-EXCEEDED",
            Self::NoImplication => "FCHEM-CLM-NO-IMPLICATION",
            Self::NoMonotoneMap => "FCHEM-CLM-NO-MONOTONE-MAP",
            Self::NoUsefulBound => "FCHEM-CLM-NO-USEFUL-BOUND",
            Self::OutOfRegime => "FCHEM-CLM-OUT-OF-REGIME",
            Self::InsufficientClusters => "FCHEM-CLM-INSUFFICIENT-CLUSTERS",
            Self::Pseudoreplication => "FCHEM-GYM-PSEUDOREPLICATION",
            Self::SelectionNotCovered => "FCHEM-CLM-SELECTION-NOT-COVERED",
            Self::SourceDoubleCount => "FCHEM-CLM-SOURCE-DOUBLE-COUNT",
            Self::UnitSensitivity => "FCHEM-CLM-UNIT-SENSITIVITY",
            Self::MissingAxis => "FCHEM-ID-MISSING-AXIS",
            Self::DiffusionKind => "FCHEM-RUNG-DIFFUSION-KIND",
            Self::SourceUnresolved => "FCHEM-RUNG-SOURCE-UNRESOLVED",
            Self::TransitionUndeclared => "FCHEM-DUR-TRANSITION-UNDECLARED",
            Self::SpinodalUnregularized => "FCHEM-RUNG-SPINODAL-UNREGULARIZED",
            Self::OutOfDomain => "FCHEM-RUNG-OUT-OF-DOMAIN",
            Self::EndpointScope => "FCHEM-CLM-ENDPOINT-SCOPE",
            Self::Codec(code) => code.as_str(),
        }
    }

    /// The code a catalogue spelling names: each canonical spelling of a code this crate raises, and the §29.6
    /// aliases `FCHEM-RUNG-STATE-REQUIRED` → `FCHEM-ID-STATE-REQUIRED` and `FCHEM-REF-301` →
    /// `FCHEM-RUNG-OUT-OF-DOMAIN`. [`Self::as_str`] always writes the canonical spelling, so an alias never reaches
    /// a response or a log.
    pub fn parse(text: &str) -> Option<Self> {
        const CODES: [RefusalCode; 26] = [
            RefusalCode::RawColor,
            RefusalCode::FlipUncalibrated,
            RefusalCode::UnstatedUncertainty,
            RefusalCode::StateRequired,
            RefusalCode::SlotSemantics,
            RefusalCode::NoAdmission,
            RefusalCode::ProxyTransfer,
            RefusalCode::GateAsEvidence,
            RefusalCode::PermissionExceeded,
            RefusalCode::NoImplication,
            RefusalCode::NoMonotoneMap,
            RefusalCode::NoUsefulBound,
            RefusalCode::OutOfRegime,
            RefusalCode::InsufficientClusters,
            RefusalCode::Pseudoreplication,
            RefusalCode::SelectionNotCovered,
            RefusalCode::SourceDoubleCount,
            RefusalCode::UnitSensitivity,
            RefusalCode::MissingAxis,
            RefusalCode::DiffusionKind,
            RefusalCode::SourceUnresolved,
            RefusalCode::TransitionUndeclared,
            RefusalCode::SpinodalUnregularized,
            RefusalCode::OutOfDomain,
            RefusalCode::EndpointScope,
            RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
        ];
        if text == "FCHEM-RUNG-STATE-REQUIRED" {
            return Some(Self::StateRequired);
        }
        if text == "FCHEM-REF-301" {
            return Some(Self::OutOfDomain);
        }
        CODES.into_iter().find(|code| code.as_str() == text)
    }
}

impl fmt::Display for RefusalCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A typed refusal: nothing is returned with it and the input is never repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: RefusalCode,
    pub reason: String,
    /// Ranked repairs; the first is the recommended one.
    pub next_actions: Vec<String>,
}

impl Refusal {
    pub(crate) fn new(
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

    pub(crate) fn raw_color(variant: &str, at: &str) -> Self {
        Self::new(
            RefusalCode::RawColor,
            format!(
                "a `{variant}` colour reached {at}; only fchem-admit mints Verified or Validated, and a computed or \
                 caller-built record declares Estimated only (NL-06, INV-CLM-01)"
            ),
            "Declare the record Estimated; seek positive authority through fchem-admit's claim-bound admission \
             (K-VER for a model-free enclosure, K-OBS or K-PROMO otherwise, §7.1).",
        )
    }

    pub(crate) fn malformed(reason: &str) -> Self {
        fchem_elements::codec::malformed(reason).into()
    }
}

impl From<fchem_elements::Refusal> for Refusal {
    fn from(refusal: fchem_elements::Refusal) -> Self {
        Self {
            code: RefusalCode::Codec(refusal.code),
            reason: refusal.reason,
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

pub type Result<T> = std::result::Result<T, Refusal>;
