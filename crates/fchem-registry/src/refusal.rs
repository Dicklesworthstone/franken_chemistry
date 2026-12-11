//! Typed refusals raised by `fchem-registry` (plan §29.6 ID row), and the two integrity faults §29.6 has no code for.
//!
//! `fchem_elements::RefusalCode` is a closed enum without these ID codes, so this crate carries its own code type with
//! the same shape (code, reason, ranked repairs), as `fchem-claim` and `fchem-molgraph` do. Malformed canonical bytes
//! and truncated identities keep the shared codec's code ([`RefusalCode::Codec`]), so no code outside §29.6 is minted.

use std::fmt;

/// The §29.6 codes this crate raises.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RefusalCode {
    /// `FCHEM-ID-MISSING-AXIS` (B4 `MissingRequiredContext`): a required identity component left blank (an opaque
    /// grade's name, a named supplier, or a spec revision label; §31.1).
    MissingAxis,
    /// `FCHEM-ID-STATE-REQUIRED`: a state-sensitive use of a material state whose phase is `unstated`, or a phase tag
    /// outside the closed `chemreg` vocabulary (an unknown tag states no achieved state; BD-043.04 steps 3 and 4).
    StateRequired,
    /// `FCHEM-ID-UNKNOWN-COMPOSITION`: an ingredient of unknown composition (an opaque grade) has no structure.
    UnknownComposition,
    /// `FCHEM-ID-SOURCE-AMBIGUOUS`: one upstream key spelling offered for two different key records (§30.7 rule 6),
    /// or multiple eligible cards matching one estimand query with no registered disambiguating selector (§8.1; BD-454.04).
    SourceAmbiguous,
    /// `FCHEM-ID-ESTIMAND-MISMATCH`: convention or estimand mismatch (e.g. DSC midpoint relabelled as onset, or
    /// uncalibrated axis/channel) without a registered `ProtocolTransfer` (§8.1, PD-176, G-ID-70; BD-454.03/.07).
    EstimandMismatch,
    /// `FCHEM-ID-POOLED-METHOD`: pooling across distinct measurement method keys without a registered
    /// `ProtocolTransfer` (INV-ID-04, §8.1; BD-454.03).
    PooledMethod,
    /// `FCHEM-ID-JOINT-SUPPORT`: requested combination of axes or sources lacking joint support (only disjoint
    /// marginal supports exist; never pooled; §8.1, §29.6; BD-454.05).
    JointSupport,
    /// `FCHEM-ID-EQUIVALENCE-TRANSPORT`: a relation does not preserve the requested scientific semantics.
    EquivalenceTransport,
    /// A normalization adapter preserves the molecular parser's typed refusal and repair actions.
    Molecular(fchem_molgraph::IoCode),
    /// Malformed canonical bytes or an identity shorter than 32 bytes, with the shared codec's code
    /// (`FCHEM-ID-COMPOSITION-UNCLOSED`; INV-ID-09).
    Codec(fchem_elements::RefusalCode),
}

impl RefusalCode {
    /// The canonical catalogue spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MissingAxis => "FCHEM-ID-MISSING-AXIS",
            Self::StateRequired => "FCHEM-ID-STATE-REQUIRED",
            Self::UnknownComposition => "FCHEM-ID-UNKNOWN-COMPOSITION",
            Self::SourceAmbiguous => "FCHEM-ID-SOURCE-AMBIGUOUS",
            Self::EstimandMismatch => "FCHEM-ID-ESTIMAND-MISMATCH",
            Self::PooledMethod => "FCHEM-ID-POOLED-METHOD",
            Self::JointSupport => "FCHEM-ID-JOINT-SUPPORT",
            Self::EquivalenceTransport => "FCHEM-ID-EQUIVALENCE-TRANSPORT",
            Self::Molecular(code) => code.as_str(),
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

/// Two distinct canonical encodings under one 32-byte identity. Sev-0 (§13 table): an integrity incident that stops
/// the store, never a refusal a caller repairs, so it carries no §29.6 code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collision {
    /// `fchem:<kind>:<hex64>` of the contested identity.
    pub id: String,
    /// BLAKE3 hex of the encoding already stored under it.
    pub stored_blake3: String,
    /// BLAKE3 hex of the different encoding offered under it.
    pub offered_blake3: String,
}

/// Everything a registry operation can return instead of a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A typed §29.6 refusal.
    Refused(Refusal),
    /// Sev-0: a hash collision on distinct content.
    Collision(Collision),
    /// The xtask material-state path writes revision 0 only (§30.3; `matdb_pack.rs:915-935`); a later revision goes
    /// through `MaterialCard::supersede`, never through this crate. §29.6 names no code for it.
    RevisionNotZero { revision: u32 },
    /// A record or key-registry entry that fails validation where §29.6 names no code: a `rekey.v1` record naming an
    /// unregistered target key, missing a field or carrying a `method_family` outside the five (BD-055.02 [U]); a key
    /// that breaks the §8.1 naming rules; a query on an unregistered key. A catalogue gap, never repaired.
    Rejected { reason: String },
}

impl Error {
    pub(crate) fn rejected(reason: impl Into<String>) -> Self {
        Self::Rejected {
            reason: reason.into(),
        }
    }

    /// The §29.6 code, for a refusal; `None` for the two integrity faults and for a rejection.
    pub fn code(&self) -> Option<RefusalCode> {
        match self {
            Self::Refused(refusal) => Some(refusal.code),
            Self::Collision(_) | Self::RevisionNotZero { .. } | Self::Rejected { .. } => None,
        }
    }

    /// The refusal, if this is one.
    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            Self::Refused(refusal) => Some(refusal),
            Self::Collision(_) | Self::RevisionNotZero { .. } | Self::Rejected { .. } => None,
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
            Self::Collision(c) => write!(
                f,
                "Sev-0 hash collision on distinct content: {} holds b3:{} and was offered b3:{}",
                c.id, c.stored_blake3, c.offered_blake3
            ),
            Self::RevisionNotZero { revision } => write!(
                f,
                "the xtask material-state path writes revision 0 only, not {revision}; use MaterialCard::supersede"
            ),
            Self::Rejected { reason } => write!(f, "rejected (no §29.6 code): {reason}"),
        }
    }
}

impl std::error::Error for Error {}

/// The result type of every fallible registry operation.
pub type Result<T> = std::result::Result<T, Error>;
