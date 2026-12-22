//! Operation-scoped grants, the implication rules and permission policy v1 (plan §6.3, §6.4, §6.0 rule 4, §6.7;
//! ADR-070, ADR-071; INV-CLM-03, INV-CLM-06, INV-CLM-07, INV-CLM-70, INV-CLM-71; NL-07; BD-450).
//!
//! Permissions are operation-scoped grants, not a ladder. [`UsePermission`] survives only as the unordered label of an
//! operation kind; it has no `Ord`, `PartialOrd`, `min` or `max`, and this crate does not compile if it gains one
//! (the guard below). An [`OperationGrant`] (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`) carries its
//! own scope and is built only by [`grant()`] (GR-1…GR-8 over records it can check) or by [`compose_grants`] (NL-07:
//! intersection over load-bearing inputs, a `Rank` kept only through a declared monotone map); its fields are
//! private and the private [`GrantSet`] records each entry's [`GrantBasis`] and an empty `PredictiveGuaranteeRef`
//! slot (OPEN-CLM-70, BD-451). A grant of one kind yields another only through IR-1…IR-4 ([`order_pair`],
//! [`ContrastGrant::order_anchor_and_edit`], [`ThresholdGrant::decide`], and IR-1 inside [`GrantSet::authorize`]);
//! anything else refuses `FCHEM-CLM-NO-IMPLICATION`. Every ceiling is a row of `registries/permission_policy.toml`
//! (v1), read by [`GrantContext`] and fingerprinted (INV-CLM-71); a use outside its row refuses
//! `FCHEM-CLM-PERMISSION-EXCEEDED`.
//!
//! Grants confer no colour: nothing here mints `Verified` or `Validated` (that is `fchem-admit`, CGR-03). A grant
//! states which uses the evidence licenses under policy v1; it says nothing about whether the evidence is right. At M0
//! K-OBS, K-PROMO and `EndpointValidation` are deny-all (D-005), so GR-4 and GR-8 grant nothing, and no production grant
//! comes from a live K-VER handle (`fchem-admit` depends on this crate, §44.2): GR-7 and IR-2 run against crate-internal
//! test fixtures here and against live handles in `fchem-admit`'s tests (BD-075.07).
//!
//! **INV-CLM-70, compile-time.** `UsePermission` has no ordering, so none of these compile:
//!
//! ```compile_fail,E0369
//! use fchem_claim::permission::UsePermission;
//! fn ladder(a: UsePermission, b: UsePermission) -> bool { a < b }
//! ```
//!
//! ```compile_fail,E0599
//! use fchem_claim::permission::UsePermission;
//! fn ladder(a: UsePermission, b: UsePermission) -> std::cmp::Ordering { a.cmp(&b) }
//! ```
//!
//! ```compile_fail,E0277
//! use fchem_claim::permission::UsePermission;
//! fn weakest(a: UsePermission, b: UsePermission) -> UsePermission { std::cmp::min(a, b) }
//! ```
//!
//! ```compile_fail,E0277
//! use fchem_claim::permission::UsePermission;
//! fn strongest(uses: &[UsePermission]) -> Option<UsePermission> { uses.iter().copied().max() }
//! ```
//!
//! ```compile_fail,E0277
//! use fchem_claim::permission::UsePermission;
//! fn ladder() { let mut set = std::collections::BTreeSet::new(); set.insert(UsePermission::Rank); }
//! ```
//!
//! and no other crate can add one (E0117, the orphan rule):
//!
//! ```compile_fail,E0117
//! use fchem_claim::permission::UsePermission;
//! impl PartialOrd for UsePermission {
//!     fn partial_cmp(&self, _: &Self) -> Option<std::cmp::Ordering> { None }
//! }
//! ```
//!
//! Inside this crate, deriving or implementing `PartialOrd` (and so `Ord`) on `UsePermission` breaks the build:
//! [`assert_unordered!`](crate::assert_unordered) is applied to it below. The same guard over a type that derives
//! `PartialOrd` fails to compile (the guard is live):
//!
//! ```compile_fail
//! #[derive(PartialEq, PartialOrd)]
//! enum Planted { SeedPrior, Rank }
//! fchem_claim::assert_unordered!(Planted);
//! ```
//!
//! ```compile_fail
//! #[derive(PartialEq, Eq, PartialOrd, Ord)]
//! enum Planted { SeedPrior, Rank }
//! fchem_claim::assert_unordered!(Planted);
//! ```
//!
//! and over a type without an ordering it compiles (the guard is not vacuous):
//!
//! ```
//! #[derive(PartialEq, Eq)]
//! enum Honest { SeedPrior, Rank }
//! fchem_claim::assert_unordered!(Honest);
//! ```
//!
//! No grant is constructible outside this crate (private fields, no public constructor):
//!
//! ```compile_fail,E0451
//! use fchem_claim::permission::{OperationGrant, PriorUse};
//! let forged = OperationGrant::PriorUse(PriorUse { private: () });
//! ```
//!
//! ```compile_fail,E0599
//! use fchem_claim::permission::GrantSet;
//! let forged = GrantSet::new();
//! ```

mod compose;
mod endpoint;
mod grant;
mod guarantee;
mod implication;
pub mod macaroon;
mod policy;
mod selection;
pub mod selection_fixtures;
pub(crate) mod stats;
mod types;

#[cfg(test)]
mod e2e;
#[cfg(test)]
mod endpoint_tests;
#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod g_clm_70;
#[cfg(test)]
mod properties;
#[cfg(test)]
mod test_log;

pub use compose::{
    DeclaredMonotoneMap, GrantInput, GrantInputLink, GrantStep, compose_grants,
    compose_grants_with_endpoint,
};
pub use endpoint::{
    EndpointAdmissionCapability, EndpointAdmissionHandle, EndpointId, EndpointInputState,
    EndpointQueryContext, EndpointScopeMismatch, EndpointThresholdSpec, EndpointValidation,
    FrozenPipelineSpec, LossSpec, PipelineComponent, PipelineComponentKind, PopulationScope,
    RiskContractDigest, ScopeMismatchAxis, check_endpoint_scope, parse_policy_fingerprint_b3,
};
pub use grant::{
    ClaimBoundAdmission, ContrastPair, ContrastRecord, EndpointRequirement, FamilyRegistration,
    GrantRequest, KverAdmission, MeasuredAnchor, RankAgreementRecord, ScoredPair, UseRequest,
    grant,
};
pub use guarantee::{
    EXPLORATORY_SELECTION_LABEL, GuaranteeRegistry, GuaranteeScope, PredictiveGuarantee,
    SelectedCandidateConfirmation, SelectionGrantOutcome, SelectionQuery, SupportDiagnostic,
    grant_under_selection, is_empirical_grant,
};
pub use implication::{
    AdmittedPrediction, EditOrder, IntervalEvidence, PairOrder, Z_MARGINAL_95, Z_PAIR_JOINT_95,
    order_pair, order_pair_with_budgets, simultaneous_half_width,
};
pub use macaroon::{CaveatKind, GrantMacaroon, MAX_CAVEAT_DEPTH, MacaroonRequest, permission_mask};
pub use policy::{
    CeilingRow, GrantContext, OutputPolicyRow, POLICY_PATH, POLICY_SCHEMA, PermissionPolicy,
    PolicyStatus, V1_FINGERPRINT,
};
pub use selection::{
    EpisodeBatch, EpisodeDependenceDesign, ReplicationLevel, SelectedEstimand, SelectionEpisodeId,
    SelectionPolicy, SelectionPolicyKind, effective_sample_size,
};
pub use types::{
    ArmContract, Authorization, ContrastContract, ContrastGrant, ContrastPurpose, GrantBasis,
    GrantEntry, GrantSet, MagnitudeContract, OperationGrant, PriorUse, RankGrant, RankLoss,
    RiskTarget, Side, ThresholdDecision, ThresholdGrant, VerifiedEnclosure, Withheld,
};

/// Compile-time INV-CLM-70 guard: the expansion fails to compile (an ambiguous impl) when `$ty` implements
/// `PartialOrd`, and so when it implements `Ord`. Applied to [`UsePermission`] in this crate; exported so its
/// liveness doctests run the same code.
#[doc(hidden)]
#[macro_export]
macro_rules! assert_unordered {
    ($ty:ty) => {
        const _: fn() = || {
            trait AmbiguousIfPartialOrd<A> {
                fn some_item() {}
            }
            impl<T: ?Sized> AmbiguousIfPartialOrd<()> for T {}
            struct Invalid;
            impl<T: ?Sized + PartialOrd> AmbiguousIfPartialOrd<Invalid> for T {}
            let _ = <$ty as AmbiguousIfPartialOrd<_>>::some_item;
        };
    };
}

/// The label of an operation kind (§6.3), for requests and summaries only: `SeedPrior` (`PriorUse`), `Rank`
/// (`RankGrant`), `AnchoredDelta` (`ContrastGrant`), `AbsoluteThreshold` (`ThresholdGrant`). It carries no scope and
/// no authority, and it is unordered: no kind is "above" another (INV-CLM-70; ADR-070). It is `Hash`, so it can sit in
/// a set, never `Ord`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UsePermission {
    SeedPrior,
    Rank,
    AnchoredDelta,
    AbsoluteThreshold,
}

assert_unordered!(UsePermission);

impl UsePermission {
    /// The four kind labels, listed (a listing, not an order: nothing reads a position in it).
    pub const KINDS: [UsePermission; 4] = [
        Self::SeedPrior,
        Self::Rank,
        Self::AnchoredDelta,
        Self::AbsoluteThreshold,
    ];

    /// The label as §6.3 and `fchem-claims.json` spell it.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SeedPrior => "SeedPrior",
            Self::Rank => "Rank",
            Self::AnchoredDelta => "AnchoredDelta",
            Self::AbsoluteThreshold => "AbsoluteThreshold",
        }
    }

    /// Parse a label; anything else (including an ordering such as `"SeedPrior < Rank"`) is `None`.
    pub fn parse(text: &str) -> Option<Self> {
        Self::KINDS.into_iter().find(|kind| kind.as_str() == text)
    }
}

impl std::fmt::Display for UsePermission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::UsePermission;

    /// BD-450.01: the privacy test. `authority`, `grants`, `rung` and `dur` carry authority on a claim (§6.3, §7.3):
    /// wherever a struct field of one of those names holds an authority-bearing type in this crate's source, it must
    /// not be `pub` (it is read through an accessor). A planted `pub` field fails the same scan.
    #[test]
    fn authority_fields_are_never_pub_wherever_declared() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("read src") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        files.sort();
        let mut declared = Vec::new();
        let mut leaks = Vec::new();
        for path in &files {
            let text = std::fs::read_to_string(path).expect("read source");
            for (n, line) in text.lines().enumerate() {
                if let Some(field) = authority_field(line) {
                    declared.push(format!("{}:{} {field}", path.display(), n + 1));
                    if is_pub(line) {
                        leaks.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                    }
                }
            }
        }
        assert!(
            leaks.is_empty(),
            "authority-bearing fields declared pub:\n{}",
            leaks.join("\n")
        );
        // Non-vacuous: the claim's `rung` and `grants` are found.
        for name in ["rung", "grants"] {
            assert!(
                declared
                    .iter()
                    .any(|d| d.contains("claim/mod.rs") && d.ends_with(name)),
                "ChemClaim's `{name}` field was not found by the scan: {declared:?}"
            );
        }
        // Planted: each of the four names declared `pub` with its authority type fails the same scan.
        for planted in [
            "    pub authority: Option<ClaimAdmissionHandle>,",
            "    pub grants: Option<GrantSet>,",
            "    pub rung: Option<EvidenceRung>,",
            "    pub dur: Option<DurRung>,",
        ] {
            assert!(
                authority_field(planted).is_some() && is_pub(planted),
                "planted {planted:?} not caught"
            );
        }
        // A link key that only shares the name (`ContrastLink.rung: RungId`) carries no authority, and a crate-internal
        // `pub(crate)` field does not leave the crate.
        assert!(authority_field("    pub rung: RungId,").is_none());
        assert!(!is_pub("    pub(crate) rung: EvidenceRung,"));
    }

    /// `(name)` when `line` declares a field `authority`, `grants`, `rung` or `dur` of an authority-bearing type.
    fn authority_field(line: &str) -> Option<&'static str> {
        let trimmed = line.trim_start();
        let decl = trimmed
            .strip_prefix("pub(crate) ")
            .or_else(|| trimmed.strip_prefix("pub(super) "))
            .or_else(|| trimmed.strip_prefix("pub "))
            .unwrap_or(trimmed);
        let (name, ty) = decl.split_once(':')?;
        let name = ["authority", "grants", "rung", "dur"]
            .into_iter()
            .find(|n| *n == name.trim())?;
        let authority_types = [
            "EvidenceRung",
            "GrantSet",
            "ClaimAdmissionHandle",
            "AdmittedColor",
            "DurRung",
        ];
        authority_types
            .iter()
            .any(|t| ty.contains(t))
            .then_some(name)
    }

    /// Bare `pub` leaves the crate; `pub(crate)` on a crate-internal struct (`ComposedAxes.rung`) does not.
    fn is_pub(line: &str) -> bool {
        line.trim_start().starts_with("pub ")
    }

    #[test]
    fn labels_round_trip_and_an_ordering_text_is_not_a_label() {
        for kind in UsePermission::KINDS {
            assert_eq!(UsePermission::parse(kind.as_str()), Some(kind));
        }
        for text in [
            "SeedPrior < Rank",
            "Rank,AnchoredDelta",
            "rank",
            "",
            "AbsoluteThreshold>Rank",
        ] {
            assert_eq!(UsePermission::parse(text), None, "{text:?}");
        }
    }
}
