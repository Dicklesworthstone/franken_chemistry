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
            Self::Codec(code) => code.as_str(),
        }
    }

    /// The code a catalogue spelling names: each canonical spelling of a code this crate raises, and the §29.6 alias
    /// `FCHEM-RUNG-STATE-REQUIRED`, which resolves to the one `FCHEM-ID-STATE-REQUIRED` refusal. [`Self::as_str`]
    /// always writes the canonical spelling, so an alias never reaches a response or a log.
    pub fn parse(text: &str) -> Option<Self> {
        const CODES: [RefusalCode; 9] = [
            RefusalCode::RawColor,
            RefusalCode::FlipUncalibrated,
            RefusalCode::UnstatedUncertainty,
            RefusalCode::StateRequired,
            RefusalCode::SlotSemantics,
            RefusalCode::NoAdmission,
            RefusalCode::ProxyTransfer,
            RefusalCode::GateAsEvidence,
            RefusalCode::Codec(fchem_elements::RefusalCode::CompositionUnclosed),
        ];
        if text == "FCHEM-RUNG-STATE-REQUIRED" {
            return Some(Self::StateRequired);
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
