//! Reachability (BD-064.04; ADR-118, §44.4; R3X review, AR23).
//!
//! `crates_exercised` records a crate only when a stage consumed the output of one of that crate's public operations
//! into a journey quantity (a key the stage declares in `produces` and actually produced) or into the typed refusal the
//! stage recorded. Each stage declares what it consumed ([`Consumed`]); trace spans and link-time presence are kept as
//! provenance but never count. `crates_linked` (the target's normal dependencies, from the build manifest) is
//! provenance only.
//!
//! Green does NOT prove the declaration is truthful: a stage adapter could declare a consumption it did not make. The
//! stage adapters in [`super::stages`] build every declared value from the named operation's return value, and their
//! tests read the values back; a lying adapter is a defect against ADR-118 found by review, not by this check.

use std::collections::BTreeSet;

/// Where a consumed public-operation output went.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Destination {
    /// Into this produced quantity key.
    Quantity(String),
    /// Into this recorded refusal code.
    Refusal(String),
}

/// One consumed public-operation output.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Consumed {
    /// The crate whose public operation produced it (`fchem-claim`).
    pub krate: String,
    /// The operation path (`fchem_claim::origin::ClaimOrigin::class`).
    pub operation: String,
    /// Where it went.
    pub into: Destination,
}

/// What one run stage reported, for reachability.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StageTrace {
    /// The stage name.
    pub stage: String,
    /// The keys the journey file lets it produce.
    pub declared: Vec<String>,
    /// The keys it actually produced.
    pub produced: Vec<String>,
    /// The refusal code it recorded, if it refused.
    pub refusal: Option<String>,
    /// Consumed public-operation outputs.
    pub consumed: Vec<Consumed>,
    /// Crates seen in trace spans only (provenance; never counted).
    pub spans: Vec<String>,
}

impl StageTrace {
    /// Whether `c` reached a declared and produced quantity, or the recorded refusal.
    #[must_use]
    pub fn counts(&self, c: &Consumed) -> bool {
        match &c.into {
            Destination::Quantity(key) => {
                self.declared.contains(key) && self.produced.contains(key)
            }
            Destination::Refusal(code) => self.refusal.as_deref() == Some(code.as_str()),
        }
    }
}

/// The exercised crates: those with at least one counted consumption.
#[must_use]
pub fn crates_exercised(traces: &[StageTrace]) -> BTreeSet<String> {
    traces
        .iter()
        .flat_map(|t| {
            t.consumed
                .iter()
                .filter(|c| t.counts(c))
                .map(|c| c.krate.clone())
        })
        .collect()
}
