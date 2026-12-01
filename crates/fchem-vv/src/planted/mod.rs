//! The planted-fixture registry (BD-058.02; plan §48.2): one [`LivenessPair`] per gate arm.
//!
//! A pair names its gate, its arm, the planted arm (an Appendix K defect, a defect the plan describes without a PD id,
//! or the marker that the plan has no planted defect for the arm) with the test that runs it, the honest control's
//! test, and the tolerance key. Registration refuses an unknown gate (by text), a gate with no declared kind
//! (INV-VV-80), a tolerance key for another gate or missing from `fchem-gate-tolerances.toml`, a malformed test locator,
//! and a duplicate `(gate, arm)`. The planted defects themselves live in their gates' owning crates; this registry names
//! the tests that run them (entries in [`entries`]).
//!
//! Registration API: each gate's owning bead appends its pairs to the explicit static list in [`entries`] (no
//! link-time registration).

pub mod entries;

use std::collections::BTreeSet;
use std::fmt;

use crate::gauntlet::tolerances::{TolKey, ToleranceFile};
use crate::gauntlet::{FixtureRef, GateId, GateKind, PlantedDefectId, UnknownId};

/// The planted side of an arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlantedArm {
    /// An Appendix K planted defect and the test that runs it.
    Defect {
        /// The PD id.
        id: PlantedDefectId,
        /// The planted test; it passes when the gate catches the defect.
        test: FixtureRef,
    },
    /// A planted defect the plan describes without a PD id, and the test that runs it.
    Described {
        /// The plan's description.
        defect: &'static str,
        /// The planted test; it passes when the gate catches the defect.
        test: FixtureRef,
    },
    /// The plan gives this arm no planted defect: listed, never counted live.
    NoneInPlan {
        /// Where the plan says so, or why.
        note: &'static str,
    },
}

impl PlantedArm {
    /// The planted test, if the arm has one.
    #[must_use]
    pub const fn test(&self) -> Option<FixtureRef> {
        match self {
            PlantedArm::Defect { test, .. } | PlantedArm::Described { test, .. } => Some(*test),
            PlantedArm::NoneInPlan { .. } => None,
        }
    }

    /// `PD-nn`, `described: …` or `none-in-plan: …`.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            PlantedArm::Defect { id, .. } => id.as_str().to_owned(),
            PlantedArm::Described { defect, .. } => format!("described: {defect}"),
            PlantedArm::NoneInPlan { note } => format!("none-in-plan: {note}"),
        }
    }
}

/// One gate arm's liveness pair (§48.2 sketch: `{ gate, planted, honest, tol }`, plus the arm name).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LivenessPair {
    /// The gate.
    pub gate: GateId,
    /// The arm, `[a-z0-9-]+`, unique within the gate.
    pub arm: &'static str,
    /// The planted arm.
    pub planted: PlantedArm,
    /// The honest control's test; it passes when the gate passes honest code.
    pub honest: FixtureRef,
    /// The tolerance entry the gate's bound is read from.
    pub tol: TolKey,
}

impl LivenessPair {
    /// True when the planted and honest arms are one test asserting both directions.
    #[must_use]
    pub fn combined(&self) -> bool {
        self.planted.test() == Some(self.honest)
    }

    /// The canonical one-line encoding the content digest covers.
    #[must_use]
    pub fn canonical(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}",
            self.gate,
            self.arm,
            self.planted.label(),
            self.planted
                .test()
                .map_or_else(|| "-".to_owned(), |t| t.to_string()),
            self.honest,
            self.tol
        )
    }
}

/// A registration refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// A gate id that is not in the register.
    UnknownGate(UnknownId),
    /// A gate with no declared `GateKind` (INV-VV-80).
    KindMissing(GateId),
    /// The tolerance key names another gate.
    TolGateMismatch {
        /// The pair's gate.
        gate: GateId,
        /// The key's gate.
        key: TolKey,
    },
    /// No tolerance entry for the key.
    ToleranceMissing(TolKey),
    /// A second pair for the same `(gate, arm)`.
    Duplicate {
        /// The gate.
        gate: GateId,
        /// The arm.
        arm: &'static str,
    },
    /// A malformed arm name or test locator.
    Malformed(String),
}

impl RegistryError {
    /// Stable slug.
    #[must_use]
    pub const fn slug(&self) -> &'static str {
        match self {
            RegistryError::UnknownGate(_) => "vv-registry/unknown-gate",
            RegistryError::KindMissing(_) => "vv-registry/kind-missing",
            RegistryError::TolGateMismatch { .. } => "vv-registry/tol-gate-mismatch",
            RegistryError::ToleranceMissing(_) => "vv-registry/tolerance-missing",
            RegistryError::Duplicate { .. } => "vv-registry/duplicate-pair",
            RegistryError::Malformed(_) => "vv-registry/malformed",
        }
    }
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistryError::UnknownGate(e) => write!(f, "{}: {e}", self.slug()),
            RegistryError::KindMissing(g) => {
                write!(
                    f,
                    "{}: {g} declares no GateKind (INV-VV-80; BD-505)",
                    self.slug()
                )
            }
            RegistryError::TolGateMismatch { gate, key } => {
                write!(f, "{}: {gate} uses tolerance key {key}", self.slug())
            }
            RegistryError::ToleranceMissing(k) => {
                write!(
                    f,
                    "{}: no fchem-gate-tolerances.toml entry {k}",
                    self.slug()
                )
            }
            RegistryError::Duplicate { gate, arm } => {
                write!(f, "{}: {gate} arm `{arm}` registered twice", self.slug())
            }
            RegistryError::Malformed(d) => write!(f, "{}: {d}", self.slug()),
        }
    }
}

impl std::error::Error for RegistryError {}

/// Resolve a gate id given as text, for data-driven registration: an unknown id is a registry error.
pub fn gate_from_text(text: &str) -> Result<GateId, RegistryError> {
    GateId::parse(text).map_err(RegistryError::UnknownGate)
}

/// A validated registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registry {
    pairs: Vec<LivenessPair>,
}

/// One listing row.
#[derive(Debug, Clone, PartialEq)]
pub struct ListingRow {
    /// The pair.
    pub pair: LivenessPair,
    /// The gate's declared kind.
    pub kind: GateKind,
    /// False for a `NoneInPlan` arm: listed, never counted live.
    pub live_candidate: bool,
    /// True when one test runs both arms.
    pub combined: bool,
}

fn is_arm_name(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

impl Registry {
    /// Validate and register `pairs` against the gate register's kinds and the tolerance file.
    pub fn new(pairs: Vec<LivenessPair>, tol: &ToleranceFile) -> Result<Registry, RegistryError> {
        let mut seen = BTreeSet::new();
        for p in &pairs {
            if p.gate.declared_kind().is_none() {
                return Err(RegistryError::KindMissing(p.gate));
            }
            if p.tol.gate != p.gate {
                return Err(RegistryError::TolGateMismatch {
                    gate: p.gate,
                    key: p.tol,
                });
            }
            if tol.get(&p.tol).is_none() {
                return Err(RegistryError::ToleranceMissing(p.tol));
            }
            if !is_arm_name(p.arm) {
                return Err(RegistryError::Malformed(format!(
                    "{} arm `{}` is not [a-z0-9-]+",
                    p.gate, p.arm
                )));
            }
            for t in p.planted.test().into_iter().chain([p.honest]) {
                t.validate().map_err(|e| {
                    RegistryError::Malformed(format!("{} arm `{}`: {e}", p.gate, p.arm))
                })?;
            }
            if !seen.insert((p.gate, p.arm)) {
                return Err(RegistryError::Duplicate {
                    gate: p.gate,
                    arm: p.arm,
                });
            }
        }
        let mut pairs = pairs;
        pairs.sort();
        Ok(Registry { pairs })
    }

    /// The registered pairs, in canonical `(gate, arm, …)` order whatever the registration order.
    #[must_use]
    pub fn pairs(&self) -> &[LivenessPair] {
        &self.pairs
    }

    /// The listing, one row per pair in canonical order.
    #[must_use]
    pub fn listing(&self) -> Vec<ListingRow> {
        self.pairs
            .iter()
            .map(|p| ListingRow {
                pair: *p,
                kind: p
                    .gate
                    .declared_kind()
                    .unwrap_or(GateKind::DeterministicInvariant),
                live_candidate: p.planted.test().is_some(),
                combined: p.combined(),
            })
            .collect()
    }

    /// BLAKE3 of the canonical listing (one [`LivenessPair::canonical`] line per pair, sorted): independent of
    /// registration order.
    #[must_use]
    pub fn content_digest(&self) -> String {
        let mut text = String::new();
        for p in &self.pairs {
            text.push_str(&p.canonical());
            text.push('\n');
        }
        fs_blake3::hash_bytes(text.as_bytes()).to_hex()
    }

    /// Every gate with at least one registered pair.
    #[must_use]
    pub fn gates(&self) -> BTreeSet<GateId> {
        self.pairs.iter().map(|p| p.gate).collect()
    }
}
