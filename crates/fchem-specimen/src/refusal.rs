//! Typed refusals raised by `fchem-specimen` (plan §29.6 ID and PROT rows), and the two errors §29.6 has no
//! `fchem-specimen` code for.
//!
//! `fchem_elements::RefusalCode` is a closed enum without these codes, so this crate carries its own code type with the
//! same shape (code, reason, ranked repairs), as `fchem-registry` does. Malformed canonical bytes keep the shared
//! codec's code ([`RefusalCode::Codec`]), so no code outside §29.6 is minted.

use std::fmt;

/// The §29.6 codes this crate raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalCode {
    /// `FCHEM-ID-MISSING-AXIS` (B4 `MissingRequiredContext`): a required field is absent or blank: a virtual
    /// specimen's solver version or seed, a non-synthetic observation's typed id field, a blank label.
    MissingAxis,
    /// `FCHEM-ID-HISTORY-MISMATCH`: a checkpoint chain that does not match the specimen and ordered history it is
    /// offered with (BD-045.03 default).
    HistoryMismatch,
    /// `FCHEM-ID-REFERENCE-SCOPE`: a reference uncertainty model lacks an identified between-lab component or
    /// valid `TransferCondition` for the requested scope, including undefined `sigma_R < sigma_r` decomposition
    /// (§8.4; BD-453).
    ReferenceScope,
    /// `FCHEM-PROT-NO-CONDITIONING`: a virtual specimen without a conditioning stage (§24.1).
    NoConditioning,
    /// `FCHEM-CLM-SOURCE-DOUBLE-COUNT`: two uncertainty components in one [`crate::MeasurementModel`] share an
    /// `UncertaintySourceId` (BD-452 / BD-453.01 double-count rule; §6.7, §8.4).
    SourceDoubleCount,
    /// `FCHEM-CLM-UNSTATED-UNCERTAINTY`: an incomplete [`crate::MeasurementModel`] budget offered for ER-V
    /// (or for ER-E1 without a declared bracket) (A6; §7.2, §8.7 G-ID-04; BD-453.03).
    UnstatedUncertainty,
    /// Malformed canonical bytes or an identity shorter than 32 bytes, with the shared codec's code.
    Codec(fchem_elements::RefusalCode),
}

impl RefusalCode {
    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MissingAxis => "FCHEM-ID-MISSING-AXIS",
            Self::HistoryMismatch => "FCHEM-ID-HISTORY-MISMATCH",
            Self::ReferenceScope => "FCHEM-ID-REFERENCE-SCOPE",
            Self::NoConditioning => "FCHEM-PROT-NO-CONDITIONING",
            Self::SourceDoubleCount => "FCHEM-CLM-SOURCE-DOUBLE-COUNT",
            Self::UnstatedUncertainty => "FCHEM-CLM-UNSTATED-UNCERTAINTY",
            Self::Codec(code) => code.as_str(),
        }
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

    /// `FCHEM-ID-MISSING-AXIS` for a blank or absent required field.
    pub(crate) fn missing(field: &str, repair: &str) -> Self {
        Self::new(
            RefusalCode::MissingAxis,
            format!("{field} is absent or blank"),
            repair,
        )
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

/// Everything a specimen operation can return instead of a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A typed §29.6 refusal.
    Refused(Refusal),
    /// NL-05: a simulated trace (a solver run, or any trace from a synthetic specimen) offered as an observation's
    /// root. §29.6 gives `fchem-specimen` no code for it (BD-045.04 default: the crate's typed error); the same chain
    /// shape refuses `FCHEM-DATA-ROLE-DESTINATION` at `fchem-packs`' place step (§32.7 item 4), not here.
    SimulatedRoot { offered: String },
    /// A designed exposure quantity outside its domain: a non-positive duration, a temperature below 100 K, an ambient
    /// RH outside [0, 1], a negative strain or irradiance, zero cycles. §29.6 names no code for it.
    OutOfDomain { field: &'static str, value: String },
}

impl Error {
    /// The §29.6 code, for a refusal; `None` for the two uncoded errors.
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused(refusal) => Some(refusal.code),
            Self::SimulatedRoot { .. } | Self::OutOfDomain { .. } => None,
        }
    }

    /// The ranked repair for this error.
    pub fn repair(&self) -> &str {
        match self {
            Self::Refused(refusal) => refusal.next_actions.first().map_or("", String::as_str),
            Self::SimulatedRoot { .. } => {
                "Root the observation in a lab acquisition, a reported event or an evaluated reference; keep the \
                 simulated trace as a run receipt (NL-05)."
            }
            Self::OutOfDomain { .. } => {
                "State the commanded value inside its domain: duration > 0, temperature at least 100 K (32 °C is \
                 305.15 K), ambient RH in [0, 1], strain and irradiance >= 0, cycles >= 1."
            }
        }
    }
}

impl From<Refusal> for Error {
    fn from(refusal: Refusal) -> Self {
        Self::Refused(refusal)
    }
}

impl From<fchem_elements::Refusal> for Error {
    fn from(refusal: fchem_elements::Refusal) -> Self {
        Self::Refused(refusal.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(refusal) => refusal.fmt(f),
            Self::SimulatedRoot { offered } => write!(
                f,
                "NL-05: a simulated trace ({offered}) never qualifies as an observation root"
            ),
            Self::OutOfDomain { field, value } => {
                write!(f, "{field} = {value} is outside its domain")
            }
        }
    }
}

impl std::error::Error for Error {}

/// The result type of every fallible specimen operation.
pub type Result<T> = std::result::Result<T, Error>;
