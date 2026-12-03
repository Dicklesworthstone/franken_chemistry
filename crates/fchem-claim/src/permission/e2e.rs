//! BD-450.10: the `J0-network` / network `ChemClaim` fixture e2e. A computed SR1b network claim (plateau-bracket
//! stand-in, provider at L2, Estimated) with a fixture rank-agreement record and the test-only permission policy goes
//! through `grant()`; its `GrantSet` holds exactly one `RankGrant` (GR-2) and no contrast or threshold grant, and the
//! JSON-lines event records the grants and the test-only policy fingerprint.
//!
//! The fixture's stage and log names carry no journey id: `fchem-claim` is a core crate (INV-WEDGE-01), so the
//! journey mapping lives in `data/journeys/`, never here.
//!
//! In-crate (not `tests/`) because the test-only policy has only a `cfg(test)` constructor (BD-450.02 step 4's
//! default); the claim, the record and `grant()` are the public ones. The event is a fixture event (`journey` null,
//! `stage` the fixture name), never a journey receipt: no plateau bracket exists at M0. BD-136 reruns it on the live
//! M1 `SlotClaim` plateau bracket with BD-117's G-RUNG-06 record.
//!
//! Green does NOT prove: that the network provider ranks real formulations (the record is a fixture), that policy v1
//! grants it (the test-only policy does), or `crates_exercised` (G-SUB-06; a journey receipt field, BD-064).

use super::fixture::{self, ClaimSpec, NETWORK_SCOPE};
use super::test_log::{GrantLine, b3_of};
use super::{
    EndpointRequirement, GrantBasis, GrantContext, GrantRequest, PolicyStatus, UsePermission,
    UseRequest, grant,
};
use std::time::Instant;

#[test]
fn e2e_network_claim_grant_set_holds_one_rank_grant_and_the_test_policy_fingerprint() {
    let started = Instant::now();
    let context = GrantContext::test_only();
    let policy = context.policy().expect("the test-only policy loads");
    assert_eq!(policy.status(), PolicyStatus::TestOnly);
    let claim = ClaimSpec::network().computed();
    let qoi = claim.key().as_str().to_owned();
    let registration = fixture::registration(&qoi);
    let record = fixture::rank_record(&qoi, 24, 1, 0.0);
    let request = GrantRequest {
        scope: NETWORK_SCOPE,
        family: Some(&registration),
        rank_record: Some(&record),
        ..GrantRequest::default()
    };
    let set = grant(&claim, &request, &context).expect("the fixture claim is granted");
    let ranks: Vec<_> = set.of_kind(UsePermission::Rank).collect();
    let ok = ranks.len() == 1
        && ranks[0].basis() == GrantBasis::Gr2
        && !set.holds(UsePermission::AnchoredDelta)
        && !set.holds(UsePermission::AbsoluteThreshold)
        && set.policy_fingerprint() == policy.fingerprint()
        && set.policy_fingerprint() != super::V1_FINGERPRINT;
    // The consuming network endpoint accepts Rank; the grant authorizes a pair at the scored separation, nothing else.
    let endpoint = EndpointRequirement::accepting(&[UsePermission::Rank]);
    let auth = set.authorize(
        claim.id(),
        &UseRequest::Rank {
            family: fixture::family(),
            separation: 2.0,
        },
        &endpoint,
    );
    let ok = ok && auth.as_ref().is_ok_and(|a| a.basis() == GrantBasis::Gr2);
    let claim_text = format!("{claim:?}");
    let record_text = format!("{record:?}");
    let line = GrantLine::new("BD-450.10", "fixture/sr1b-network-claim/grant", started)
        .input("claim", b3_of(&claim_text))
        .input("rank_record", b3_of(&record_text))
        .colour("Estimated")
        .granted(&set)
        .outcome(ok)
        .extra(
            "fixture",
            "\"SR1b network ChemClaim; test-only policy; fixture rank-agreement record\"".into(),
        )
        .render();
    let digest = crate::test_support::emit(
        "bd450_10_e2e_network_grant.jsonl",
        std::slice::from_ref(&line),
    );
    assert!(
        ok,
        "GrantSet {} under policy {} (authorization {auth:?}); log blake3 {digest}",
        set.summary_json(),
        set.policy_fingerprint()
    );
    assert!(
        line.contains("\"journey\":null") && line.contains("\"policy\":\"b3:"),
        "{line}"
    );
}
