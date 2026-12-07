//! Computed §33.2 display/placement tiers from `RightsRecord` (BD-550.04).
//!
//! Tiers are strictly display profiles and placement rules, NEVER an authorization on their own
//! (`eval.rs` never calls `tier_of`).

use crate::licence::LicenseTier;

use super::types::{Condition, Date, Grant, Purpose, PurposeScope, RightsBasis, RightsRecord};

/// §33.2 T-OPEN SPDX allow-list (permissive open-redistribution licences).
const T_OPEN_SPDX: [&str; 8] = [
    "CC-BY-4.0",
    "CC0-1.0",
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unlicense",
];

fn active_grant(grant: &Grant, as_of: Date) -> bool {
    grant.allowed
        && !grant
            .conditions
            .iter()
            .any(|c| matches!(c, Condition::Expiry(d) if as_of >= *d))
}

fn is_pure_any_use(grant: &Grant) -> bool {
    grant.scope == PurposeScope::AnyUse && grant.conjoined_scopes.is_empty()
}

/// Compute the §33.2 placement/display tier from `record` at explicit UTC date `as_of`.
///
/// Rules (§33.2, BD-550.04):
/// - Expired record, `RightsBasis::Unknown`, or any active grant carrying `NoDerivatives` or
///   `NonCommercialOnly` -> `T-QUARANTINE` (never `T-OPEN` or `T-SHAREALIKE`).
/// - Active unexpired `RedistributeRaw` + `RedistributeDerived` with `AnyUse` scope (no SA/ND/NC)
///   on the T-OPEN SPDX allow-list or US-jurisdiction §105 `Statute` -> `T-OPEN`.
/// - Active unexpired `RedistributeRaw` with `AnyUse` scope carrying `ShareAlike` (and no ND/NC)
///   -> `T-SHAREALIKE` (a stale `ShareAlike` condition beside a missing/denied/expired
///   `RedistributeRaw` grant computes `T-QUARANTINE`).
/// - Documented `RightsBasis::FactsOnly { counsel_ref }` (with no ND/NC) -> `T-FACTS`.
/// - Everything else -> `T-QUARANTINE`.
pub fn tier_of(record: &RightsRecord, as_of: Date) -> LicenseTier {
    if record.expiry.is_some_and(|e| as_of >= e) || matches!(record.basis, RightsBasis::Unknown) {
        return LicenseTier::QuarantinedNoRedistribute;
    }

    // Any ND or NC restriction on any grant forces T-QUARANTINE (§33.2).
    for g in record.grants.values() {
        if g.conditions.contains(&Condition::NoDerivatives)
            || g.all_scopes().any(|s| *s == PurposeScope::NonCommercialOnly)
        {
            return LicenseTier::QuarantinedNoRedistribute;
        }
    }

    let raw_g = record
        .grants
        .get(&Purpose::RedistributeRaw)
        .filter(|g| active_grant(g, as_of));
    let der_g = record
        .grants
        .get(&Purpose::RedistributeDerived)
        .filter(|g| active_grant(g, as_of));

    let basis_allows_open = match &record.basis {
        RightsBasis::Licence { spdx_or_ref, .. } => T_OPEN_SPDX.contains(&spdx_or_ref.as_str()),
        RightsBasis::Statute { cite } => {
            let lower = cite.to_ascii_lowercase();
            let has_title_17 = lower.contains("17 u.s.c.") || lower.contains("17 usc");
            let has_sec_105 = lower
                .split(|c: char| !c.is_ascii_alphanumeric())
                .any(|tok| tok == "105");
            has_title_17 && has_sec_105 && record.jurisdiction.iter().any(|j| j == "US")
        }
        _ => false,
    };

    if basis_allows_open
        && let (Some(r), Some(d)) = (raw_g, der_g)
        && is_pure_any_use(r)
        && is_pure_any_use(d)
        && !r.conditions.contains(&Condition::ShareAlike)
        && !d.conditions.contains(&Condition::ShareAlike)
    {
        return LicenseTier::OpenRedistributable;
    }

    if let Some(r) = raw_g
        && is_pure_any_use(r)
        && r.conditions.contains(&Condition::ShareAlike)
    {
        return LicenseTier::ShareAlikeIsolated;
    }

    if matches!(record.basis, RightsBasis::FactsOnly { .. }) {
        return LicenseTier::AttributedFactsBounded;
    }

    LicenseTier::QuarantinedNoRedistribute
}

/// Fail-closed narrower tier when `tier_of` disagrees with `licence-map.toml` (BD-550.04 step 3).
pub const fn narrower_tier(a: LicenseTier, b: LicenseTier) -> LicenseTier {
    use LicenseTier as T;
    match (a, b) {
        (T::QuarantinedNoRedistribute, _) | (_, T::QuarantinedNoRedistribute) => {
            T::QuarantinedNoRedistribute
        }
        (T::OpenRedistributable, other) | (other, T::OpenRedistributable) => other,
        (T::ShareAlikeIsolated, T::ShareAlikeIsolated) => T::ShareAlikeIsolated,
        (T::AttributedFactsBounded, T::AttributedFactsBounded) => T::AttributedFactsBounded,
        // Incompatible restricted tiers (T-SHAREALIKE vs T-FACTS) fail closed to T-QUARANTINE.
        _ => T::QuarantinedNoRedistribute,
    }
}
