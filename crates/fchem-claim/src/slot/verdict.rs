//! `AdmissionVerdict` with append-only tombstones (§12.2; §54.0 rule 7; BD-048.02).
//!
//! Five variants, as §12.2 sketches them. `Admitted` carries an `OperationGrant`, and no `OperationGrant` value exists
//! before BD-450 (grants, `GrantSet`, `grant()` and the NL-07 intersection are BD-450's): the type is uninhabited, so
//! `Admitted` cannot be built and no provider is admitted until then (the parent's fail-closed default): its current
//! verdict is `Pending`, `SeedPriorOnly` or a tombstone. Naming a grant does not compile (E0599):
//!
//! ```compile_fail,E0599
//! use fchem_claim::slot::{AdmissionVerdict, OperationGrant};
//! let forged = AdmissionVerdict::Admitted {
//!     grant: OperationGrant::PriorUse,
//!     family: fchem_claim::refs::FamilyRef::from_full_bytes([1; 32]),
//!     regime: fs_evidence::ValidityDomain::unconstrained(),
//! };
//! ```
//!
//! Tombstones (`MeasuredMiss`, `UnmeasuredKilled`) are never deleted. A [`VerdictHistory`] is append-only: a verdict
//! is superseded by a later entry, and [`VerdictHistory::remove`] refuses every deletion. `MeasuredMiss` reads as
//! `CriterionNotMet`, never as a disproof (§54.0 rule 7; ED-21); `UnmeasuredKilled` is governance, not evidence (E036).

use crate::refs::FamilyRef;
use crate::refusal::{Refusal, RefusalCode, Result};
use fs_evidence::ValidityDomain;
use fs_evidence::uncertainty::ComplianceVerdict;
use std::fmt;

/// An operation-scoped grant (§6.4). BD-450 defines it with private constructors that only `grant()` uses; until
/// then it has no value at all.
#[derive(Clone, Debug, PartialEq)]
pub enum OperationGrant {}

/// A provider's admission verdict for one slot (§12.2).
#[derive(Clone, Debug, PartialEq)]
pub enum AdmissionVerdict {
    /// Admitted for an operation by a grant in a family and regime. Not constructible before BD-450.
    Admitted {
        grant: OperationGrant,
        family: FamilyRef,
        regime: ValidityDomain,
    },
    /// No in-family anchor exists; verdicts using it are `Indeterminate`.
    SeedPriorOnly,
    /// A powered test failed: `CriterionNotMet`, not a disproof (§54.0 rule 7, ED-21). A tombstone, never deleted.
    MeasuredMiss,
    /// The deadline passed with no test (E036): governance, not evidence. A tombstone, never deleted.
    UnmeasuredKilled,
    Pending,
}

/// What a verdict says about the provider's evidence. There is no "disproved" reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceReading {
    /// `Pending`: no test has run.
    NoTestYet,
    /// `SeedPriorOnly`: no in-family anchor exists.
    NoInFamilyAnchor,
    /// `MeasuredMiss`: a powered test did not meet its criterion; the provider is not shown false.
    CriterionNotMet,
    /// `UnmeasuredKilled`: a governance decision with no evidence behind it.
    GovernanceNoEvidence,
}

/// The tri-state class of a requirement verdict, as fs-evidence's `ComplianceVerdict` draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictClass {
    Compliant,
    NonCompliant,
    Indeterminate,
}

impl From<&ComplianceVerdict> for VerdictClass {
    fn from(verdict: &ComplianceVerdict) -> Self {
        match verdict {
            ComplianceVerdict::Compliant { .. } => Self::Compliant,
            ComplianceVerdict::NonCompliant { .. } => Self::NonCompliant,
            ComplianceVerdict::Indeterminate { .. } => Self::Indeterminate,
        }
    }
}

impl AdmissionVerdict {
    /// The registry spelling of an M0-constructible verdict.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admitted { grant, .. } => match *grant {},
            Self::SeedPriorOnly => "seed-prior-only",
            Self::MeasuredMiss => "measured-miss",
            Self::UnmeasuredKilled => "unmeasured-killed",
            Self::Pending => "pending",
        }
    }

    /// Parse a registry spelling. `admitted` refuses `FCHEM-CLM-NO-ADMISSION`: no grant exists before BD-450.
    pub fn parse(text: &str) -> Result<Self> {
        match text {
            "seed-prior-only" => Ok(Self::SeedPriorOnly),
            "measured-miss" => Ok(Self::MeasuredMiss),
            "unmeasured-killed" => Ok(Self::UnmeasuredKilled),
            "pending" => Ok(Self::Pending),
            "admitted" => Err(Refusal::new(
                RefusalCode::NoAdmission,
                "an `admitted` slot verdict was offered, but no OperationGrant exists before BD-450 and nothing has \
                 admitted this provider",
                "Record the provider as pending or seed-prior-only; admission comes only from grant() over a passed \
                 per-slot admission record (G-RUNG-06, BD-450).",
            )),
            other => Err(Refusal::malformed(&format!(
                "{other:?} is not an admission verdict (pending, seed-prior-only, measured-miss, unmeasured-killed)"
            ))),
        }
    }

    /// `MeasuredMiss` and `UnmeasuredKilled` are tombstones: never deleted.
    pub fn is_tombstone(&self) -> bool {
        matches!(self, Self::MeasuredMiss | Self::UnmeasuredKilled)
    }

    pub fn evidence_reading(&self) -> EvidenceReading {
        match self {
            Self::Admitted { grant, .. } => match *grant {},
            Self::SeedPriorOnly => EvidenceReading::NoInFamilyAnchor,
            Self::MeasuredMiss => EvidenceReading::CriterionNotMet,
            Self::UnmeasuredKilled => EvidenceReading::GovernanceNoEvidence,
            Self::Pending => EvidenceReading::NoTestYet,
        }
    }

    /// The class a requirement verdict may keep when it reads a value from a provider with this verdict. A provider
    /// that is not admitted cannot decide a requirement: `SeedPriorOnly` makes the verdict `Indeterminate` (§12.2),
    /// and so do `Pending` and both tombstones (a refused or unadmitted slot makes a verdict Indeterminate, not Fail,
    /// §12.3 rule 4). Only `Admitted`, absent before BD-450, could pass a verdict through.
    pub fn bound_verdict(&self, verdict: VerdictClass) -> VerdictClass {
        match self {
            Self::Admitted { grant, .. } => match *grant {},
            Self::SeedPriorOnly | Self::MeasuredMiss | Self::UnmeasuredKilled | Self::Pending => {
                let _ = verdict;
                VerdictClass::Indeterminate
            }
        }
    }
}

/// Why an admission history refused a change. Not an FCHEM code: deleting a history entry is a defect against the
/// append-only rule, refused at the call, never a scientific refusal.
#[derive(Clone, Debug, PartialEq)]
pub enum HistoryError {
    /// A tombstone at this position was asked to be deleted (§54.0 rule 7).
    TombstoneRetained {
        index: usize,
        verdict: AdmissionVerdict,
    },
    /// A non-tombstone entry was asked to be deleted: the history is append-only; supersede it instead.
    AppendOnly { index: usize },
    /// No entry at this position.
    NoSuchEntry { index: usize },
}

impl fmt::Display for HistoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TombstoneRetained { index, verdict } => write!(
                f,
                "entry {index} is a {} tombstone and is never deleted (§54.0 rule 7)",
                verdict.as_str()
            ),
            Self::AppendOnly { index } => write!(
                f,
                "entry {index}: an admission history is append-only; supersede it with a later entry"
            ),
            Self::NoSuchEntry { index } => write!(f, "no history entry {index}"),
        }
    }
}

impl std::error::Error for HistoryError {}

/// One provider's verdicts for one slot, oldest first. Never empty; the current verdict is the last.
#[derive(Clone, Debug, PartialEq)]
pub struct VerdictHistory {
    entries: Vec<AdmissionVerdict>,
}

impl VerdictHistory {
    pub fn new(first: AdmissionVerdict) -> Self {
        Self {
            entries: vec![first],
        }
    }

    /// Rebuild a history from its entries, oldest first; `None` when empty.
    pub fn from_entries(entries: Vec<AdmissionVerdict>) -> Option<Self> {
        (!entries.is_empty()).then_some(Self { entries })
    }

    /// Supersede the current verdict with `next`. Earlier entries, tombstones included, stay.
    pub fn supersede(&mut self, next: AdmissionVerdict) {
        self.entries.push(next);
    }

    pub fn current(&self) -> &AdmissionVerdict {
        self.entries
            .last()
            .expect("a verdict history is never empty")
    }

    pub fn entries(&self) -> &[AdmissionVerdict] {
        &self.entries
    }

    /// Every tombstone with its position.
    pub fn tombstones(&self) -> Vec<(usize, &AdmissionVerdict)> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, v)| v.is_tombstone())
            .collect()
    }

    /// Deletion is refused: a tombstone is never deleted, and no other entry is either (append-only).
    pub fn remove(&mut self, index: usize) -> std::result::Result<(), HistoryError> {
        match self.entries.get(index) {
            None => Err(HistoryError::NoSuchEntry { index }),
            Some(v) if v.is_tombstone() => Err(HistoryError::TombstoneRetained {
                index,
                verdict: v.clone(),
            }),
            Some(_) => Err(HistoryError::AppendOnly { index }),
        }
    }

    /// The tombstones of `earlier` this history no longer holds at their positions; empty when this history extends
    /// `earlier` without losing one.
    pub fn missing_tombstones(&self, earlier: &VerdictHistory) -> Vec<(usize, AdmissionVerdict)> {
        earlier
            .tombstones()
            .into_iter()
            .filter(|(i, v)| self.entries.get(*i) != Some(*v))
            .map(|(i, v)| (i, v.clone()))
            .collect()
    }

    /// True when `earlier` is a prefix of this history: nothing was deleted, reordered or rewritten.
    pub fn extends(&self, earlier: &VerdictHistory) -> bool {
        self.entries.starts_with(&earlier.entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Green proves each M0-constructible variant builds, spells and parses back, reads as §12.2 says, and that
    /// `admitted` text refuses `FCHEM-CLM-NO-ADMISSION`. The `Admitted` constructor itself is pinned by the module's
    /// compile_fail doctest (E0599). Green does NOT prove anything about BD-450's grants.
    #[test]
    fn each_constructible_variant_round_trips_and_admitted_refuses() {
        let variants = [
            AdmissionVerdict::Pending,
            AdmissionVerdict::SeedPriorOnly,
            AdmissionVerdict::MeasuredMiss,
            AdmissionVerdict::UnmeasuredKilled,
        ];
        for v in &variants {
            assert_eq!(&AdmissionVerdict::parse(v.as_str()).unwrap(), v);
        }
        assert_eq!(
            variants.iter().filter(|v| v.is_tombstone()).count(),
            2,
            "exactly MeasuredMiss and UnmeasuredKilled are tombstones"
        );
        assert_eq!(
            AdmissionVerdict::MeasuredMiss.evidence_reading(),
            EvidenceReading::CriterionNotMet
        );
        assert_eq!(
            AdmissionVerdict::UnmeasuredKilled.evidence_reading(),
            EvidenceReading::GovernanceNoEvidence
        );
        assert_eq!(
            AdmissionVerdict::SeedPriorOnly.evidence_reading(),
            EvidenceReading::NoInFamilyAnchor
        );
        assert_eq!(
            AdmissionVerdict::Pending.evidence_reading(),
            EvidenceReading::NoTestYet
        );
        let refused = AdmissionVerdict::parse("admitted").unwrap_err();
        assert_eq!(refused.code, RefusalCode::NoAdmission);
        assert_eq!(refused.code.as_str(), "FCHEM-CLM-NO-ADMISSION");
        assert!(AdmissionVerdict::parse("disproved").is_err());
    }

    /// Green proves a `SeedPriorOnly` slot turns a Compliant or NonCompliant requirement verdict into Indeterminate,
    /// as every other M0 verdict does. Green does NOT prove how an admitted provider passes a verdict (BD-450).
    #[test]
    fn seed_prior_only_makes_verdicts_using_it_indeterminate() {
        for verdict in [
            VerdictClass::Compliant,
            VerdictClass::NonCompliant,
            VerdictClass::Indeterminate,
        ] {
            assert_eq!(
                AdmissionVerdict::SeedPriorOnly.bound_verdict(verdict),
                VerdictClass::Indeterminate
            );
            for other in [
                AdmissionVerdict::Pending,
                AdmissionVerdict::MeasuredMiss,
                AdmissionVerdict::UnmeasuredKilled,
            ] {
                assert_eq!(other.bound_verdict(verdict), VerdictClass::Indeterminate);
            }
        }
    }

    /// Planted: removing a tombstone is refused and leaves the history unchanged; superseding keeps it. Honest:
    /// supersession appends. Green does NOT prove the registry file keeps tombstones across commits (the registry's
    /// `supersedes` check does that for two loaded registries).
    #[test]
    fn removing_a_tombstone_is_refused_and_supersession_keeps_it() {
        let mut history = VerdictHistory::new(AdmissionVerdict::Pending);
        history.supersede(AdmissionVerdict::MeasuredMiss);
        let before = history.clone();
        history.supersede(AdmissionVerdict::SeedPriorOnly);
        assert_eq!(history.current(), &AdmissionVerdict::SeedPriorOnly);
        assert!(history.extends(&before));
        assert_eq!(
            history.remove(1),
            Err(HistoryError::TombstoneRetained {
                index: 1,
                verdict: AdmissionVerdict::MeasuredMiss
            })
        );
        assert_eq!(
            history.remove(0),
            Err(HistoryError::AppendOnly { index: 0 })
        );
        assert_eq!(
            history.remove(9),
            Err(HistoryError::NoSuchEntry { index: 9 })
        );
        assert!(history.missing_tombstones(&before).is_empty());
        assert_eq!(history.tombstones().len(), 1);
        // A history rebuilt without the tombstone is what a deletion would leave: the check names it.
        let lossy = VerdictHistory::from_entries(vec![
            AdmissionVerdict::Pending,
            AdmissionVerdict::SeedPriorOnly,
        ])
        .unwrap();
        assert_eq!(
            lossy.missing_tombstones(&before),
            vec![(1, AdmissionVerdict::MeasuredMiss)]
        );
        assert!(!lossy.extends(&before));
        assert!(VerdictHistory::from_entries(Vec::new()).is_none());
    }
}
