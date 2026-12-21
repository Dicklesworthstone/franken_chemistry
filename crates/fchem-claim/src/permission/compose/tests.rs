//! BD-450.06: grant composition (NL-07) unit tests: intersection, the declared monotone map, the missing-map refusal,
//! the planted non-monotone map, absorbing refusals and the consuming law's own grant. One §56.0 line per case, with
//! the grants before (inputs, in `inputs`) and after (`grants`).
//!
//! Green does NOT prove: that a declared map's monotonicity holds between grid points (it is sampled, the parent's
//! default), or that the slot registry declares the maps (BD-048's `SlotSpec.monotone_maps`, wired at BD-136).

use super::super::fixture::{self, ClaimSpec, NETWORK_SCOPE};
use super::super::test_log::{GrantLine, b3_of};
use super::super::{
    ArmContract, CaveatKind, DeclaredMonotoneMap, EndpointRequirement, FamilyRegistration,
    GrantContext, GrantInput, GrantInputLink, GrantMacaroon, GrantRequest, GrantSet, GrantStep,
    MacaroonRequest, OperationGrant,
    RankAgreementRecord, RankGrant, ScoredPair, UsePermission, UseRequest, compose_grants, grant,
};
use crate::claim::MaturityLevel;
use crate::refs::MonotoneMapRef;
use crate::refusal::RefusalCode;
use std::time::Instant;

const QOI: &str = "crosslink_density_effective.sr1b-network";

fn rank_set(seed: u8) -> GrantSet {
    let claim = ClaimSpec {
        seed,
        ..ClaimSpec::network()
    }
    .computed();
    let registration = fixture::registration(QOI);
    let record = fixture::rank_record(QOI, 24, 0, 0.0);
    grant(
        &claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            family: Some(&registration),
            rank_record: Some(&record),
            ..GrantRequest::default()
        },
        &GrantContext::v1(),
    )
    .unwrap()
}

fn scoped_rank_set(
    seed: u8,
    qoi: &'static str,
    separation: f64,
    contract: ArmContract,
) -> GrantSet {
    let claim = ClaimSpec {
        seed,
        key: qoi,
        ..ClaimSpec::network()
    }
    .computed();
    let registration = FamilyRegistration {
        family: fixture::family(),
        qoi: fixture::key(qoi),
        contract,
    };
    let pairs = (0..256)
        .map(|i| {
            let a = f64::from(i) * 32.0;
            ScoredPair {
                predicted: (a, a + separation),
                observed: (a, a + separation),
            }
        })
        .collect();
    let record =
        RankAgreementRecord::new(fixture::family(), fixture::key(qoi), separation, pairs).unwrap();
    let set = grant(
        &claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            family: Some(&registration),
            rank_record: Some(&record),
            ..GrantRequest::default()
        },
        &GrantContext::v1(),
    )
    .unwrap();
    assert!(
        set.holds(UsePermission::Rank),
        "the input must have a real GR-2 grant"
    );
    set
}

fn rank(set: &GrantSet) -> &RankGrant {
    set.of_kind(UsePermission::Rank)
        .find_map(|entry| match entry.grant() {
            OperationGrant::RankGrant(rank) => Some(rank),
            _ => None,
        })
        .expect("rank grant")
}

fn authorizes_separation(set: &GrantSet, separation: f64) -> bool {
    set.authorize(
        set.claim(),
        &UseRequest::Rank {
            family: fixture::family(),
            separation,
        },
        &EndpointRequirement::accepting(&[UsePermission::Rank]),
    )
    .is_ok()
}

fn prior_set(seed: u8) -> GrantSet {
    let claim = ClaimSpec {
        seed,
        ..ClaimSpec::network()
    }
    .computed();
    grant(
        &claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..GrantRequest::default()
        },
        &GrantContext::v1(),
    )
    .unwrap()
}

fn empty_set() -> GrantSet {
    let claim = ClaimSpec {
        level: MaturityLevel::L1,
        seed: 60,
        ..ClaimSpec::network()
    }
    .computed();
    grant(
        &claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..GrantRequest::default()
        },
        &GrantContext::v1(),
    )
    .unwrap()
}

fn lb(set: &GrantSet) -> GrantInputLink<'_> {
    GrantInputLink {
        input: GrantInput::Granted(set),
        load_bearing: true,
    }
}

const ALL: [UsePermission; 4] = UsePermission::KINDS;

fn increasing(x: f64) -> f64 {
    2.0 * x + 1.0
}

fn folded(x: f64) -> f64 {
    (x - 0.5) * (x - 0.5)
}

fn map(eval: &dyn Fn(f64) -> f64) -> DeclaredMonotoneMap<'_> {
    DeclaredMonotoneMap {
        id: MonotoneMapRef::from_full_bytes([4; 32]),
        increasing: true,
        domain: (0.0, 1.0),
        grid: 101,
        eval,
    }
}

fn step<'a>(
    map: Option<DeclaredMonotoneMap<'a>>,
    crosses: bool,
    law: &'a [UsePermission],
) -> GrantStep<'a> {
    GrantStep {
        composite: fixture::claim_id(0xc0),
        map,
        crosses_scale: crosses,
        others_fixed_or_bounded: true,
        law_accepts: law,
        endpoint_validation: None,
    }
}

fn line(
    stage: &str,
    inputs: &[&GrantSet],
    out: Option<&GrantSet>,
    refusal: Option<RefusalCode>,
) -> String {
    let before: Vec<String> = inputs.iter().map(|s| s.summary_json()).collect();
    let mut l = GrantLine::new(
        "BD-450.06",
        format!("grant-compose/{stage}"),
        Instant::now(),
    )
    .input("inputs", b3_of(&before.join("|")))
    .refusal(refusal.map(|c| c.as_str()))
    .extra("grants_before", format!("[{}]", before.join(",")));
    if let Some(out) = out {
        l = l.granted(out);
    }
    l.render()
}

fn rank_refusal(set: &GrantSet) -> RefusalCode {
    set.authorize(
        set.claim(),
        &UseRequest::Rank {
            family: fixture::family(),
            separation: 5.0,
        },
        &EndpointRequirement::accepting(&ALL),
    )
    .unwrap_err()
    .code
}

#[test]
fn intersection_and_the_declared_monotone_map_keep_only_supported_grants() {
    let mut lines = Vec::new();
    let (r1, r2, p) = (rank_set(1), rank_set(2), prior_set(3));
    // Both inputs hold Rank, a declared monotone map: the composite keeps Rank (through the map) and PriorUse (IR-1).
    let f = increasing;
    let both = compose_grants(&[lb(&r1), lb(&r2)], &step(Some(map(&f)), true, &ALL)).unwrap();
    assert_eq!(
        both.kinds(),
        [UsePermission::SeedPrior, UsePermission::Rank]
    );
    let rank = both.of_kind(UsePermission::Rank).next().unwrap();
    assert_eq!(rank.basis().as_str(), "monotone-map");
    assert_eq!(both.claim(), fixture::claim_id(0xc0));
    lines.push(line(
        "monotone-map-keeps-rank",
        &[&r1, &r2],
        Some(&both),
        None,
    ));
    // One input holds only PriorUse: Rank is dropped (intersection), PriorUse kept.
    let mixed = compose_grants(&[lb(&r1), lb(&p)], &step(Some(map(&f)), true, &ALL)).unwrap();
    assert_eq!(mixed.kinds(), [UsePermission::SeedPrior]);
    assert_eq!(rank_refusal(&mixed), RefusalCode::NoImplication);
    lines.push(line(
        "intersection-drops-rank",
        &[&r1, &p],
        Some(&mixed),
        Some(RefusalCode::NoImplication),
    ));
    // A load-bearing input with no grant: the composite holds nothing.
    let e = empty_set();
    let none = compose_grants(&[lb(&r1), lb(&e)], &step(Some(map(&f)), true, &ALL)).unwrap();
    assert!(none.is_empty());
    lines.push(line(
        "empty-input-empties",
        &[&r1, &e],
        Some(&none),
        Some(RefusalCode::NoImplication),
    ));
    // A non-load-bearing input does not narrow the composite.
    let side = GrantInputLink {
        input: GrantInput::Granted(&e),
        load_bearing: false,
    };
    let kept = compose_grants(&[lb(&r1), side], &step(Some(map(&f)), true, &ALL)).unwrap();
    assert_eq!(
        kept.kinds(),
        [UsePermission::SeedPrior, UsePermission::Rank]
    );
    // The consuming law's own grant: a law accepting only SeedPrior drops Rank with PERMISSION-EXCEEDED.
    let law = [UsePermission::SeedPrior];
    let narrowed = compose_grants(&[lb(&r1)], &step(Some(map(&f)), true, &law)).unwrap();
    assert_eq!(narrowed.kinds(), [UsePermission::SeedPrior]);
    assert_eq!(rank_refusal(&narrowed), RefusalCode::PermissionExceeded);
    lines.push(line(
        "consuming-law-intersection",
        &[&r1],
        Some(&narrowed),
        Some(RefusalCode::PermissionExceeded),
    ));
    crate::test_support::emit("bd450_06_intersection.jsonl", &lines);
}

#[test]
fn a_missing_map_refuses_no_monotone_map_and_drops_to_prior() {
    let mut lines = Vec::new();
    let (r1, r2) = (rank_set(1), rank_set(2));
    let across = compose_grants(&[lb(&r1), lb(&r2)], &step(None, true, &ALL)).unwrap();
    assert_eq!(across.kinds(), [UsePermission::SeedPrior], "drops to Prior");
    assert_eq!(rank_refusal(&across), RefusalCode::NoMonotoneMap);
    lines.push(line(
        "missing-map-across-scales",
        &[&r1, &r2],
        Some(&across),
        Some(RefusalCode::NoMonotoneMap),
    ));
    let same = compose_grants(&[lb(&r1), lb(&r2)], &step(None, false, &ALL)).unwrap();
    assert_eq!(same.kinds(), [UsePermission::SeedPrior]);
    assert_eq!(rank_refusal(&same), RefusalCode::NoImplication);
    lines.push(line(
        "missing-map-same-scale",
        &[&r1, &r2],
        Some(&same),
        Some(RefusalCode::NoImplication),
    ));
    // A multi-input map with the other inputs free drops to Prior even with a declared map.
    let f = increasing;
    let free = GrantStep {
        others_fixed_or_bounded: false,
        ..step(Some(map(&f)), true, &ALL)
    };
    let multi = compose_grants(&[lb(&r1), lb(&r2)], &free).unwrap();
    assert_eq!(multi.kinds(), [UsePermission::SeedPrior]);
    assert_eq!(rank_refusal(&multi), RefusalCode::NoMonotoneMap);
    lines.push(line(
        "multi-input-free",
        &[&r1, &r2],
        Some(&multi),
        Some(RefusalCode::NoMonotoneMap),
    ));
    crate::test_support::emit("bd450_06_missing_map.jsonl", &lines);
}

#[test]
fn planted_non_monotone_map_drops_to_prior_and_a_refusal_absorbs() {
    let mut lines = Vec::new();
    let r1 = rank_set(1);
    // Planted: a map declared monotone that folds back on its domain (minimum at 0.5).
    let g = folded;
    let planted = compose_grants(&[lb(&r1)], &step(Some(map(&g)), true, &ALL)).unwrap();
    assert_eq!(
        planted.kinds(),
        [UsePermission::SeedPrior],
        "the planted map is caught"
    );
    let refusal = planted
        .withheld()
        .iter()
        .find(|w| w.kind() == UsePermission::Rank)
        .unwrap()
        .refusal()
        .clone();
    assert_eq!(refusal.code, RefusalCode::NoMonotoneMap);
    assert!(
        refusal.reason.contains("not monotone on its domain"),
        "{}",
        refusal.reason
    );
    lines.push(line(
        "planted-non-monotone-map",
        &[&r1],
        Some(&planted),
        Some(refusal.code),
    ));
    // A constant map ties everywhere: not strictly monotone, also dropped.
    let flat = |_x: f64| 1.0;
    let tied = compose_grants(&[lb(&r1)], &step(Some(map(&flat)), true, &ALL)).unwrap();
    assert!(!tied.holds(UsePermission::Rank));
    // Refusals absorb (INV-CLM-07): a refused load-bearing input refuses the composite with its own code.
    let gr0 = grant(
        &ClaimSpec {
            in_domain: false,
            ..ClaimSpec::network()
        }
        .computed(),
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..GrantRequest::default()
        },
        &GrantContext::v1(),
    )
    .unwrap_err();
    let f = increasing;
    let absorbed = compose_grants(
        &[
            lb(&r1),
            GrantInputLink {
                input: GrantInput::Refused(&gr0),
                load_bearing: true,
            },
        ],
        &step(Some(map(&f)), true, &ALL),
    )
    .unwrap_err();
    assert_eq!(absorbed.code, RefusalCode::OutOfRegime);
    lines.push(line("refusal-absorbs", &[&r1], None, Some(absorbed.code)));
    // A refused input that is not load-bearing does not absorb.
    let side = GrantInputLink {
        input: GrantInput::Refused(&gr0),
        load_bearing: false,
    };
    assert!(compose_grants(&[lb(&r1), side], &step(Some(map(&f)), true, &ALL)).is_ok());
    crate::test_support::emit("bd450_06_planted_map.jsonl", &lines);
}

#[test]
fn contrast_and_threshold_never_survive_composition_and_policies_must_agree() {
    // A GR-5 contrast set and a GR-7-style set compose to no contrast and no threshold.
    let measured = ClaimSpec::network().measured(Some(0.2));
    let contrast = grant(&measured, &GrantRequest::default(), &GrantContext::v1()).unwrap();
    let f = increasing;
    let composite = compose_grants(&[lb(&contrast)], &step(Some(map(&f)), true, &ALL)).unwrap();
    assert!(
        !composite.holds(UsePermission::AnchoredDelta)
            && !composite.holds(UsePermission::AbsoluteThreshold)
    );
    assert_eq!(composite.kinds(), [UsePermission::SeedPrior]);
    // Inputs granted under different policies refuse.
    let claim = ClaimSpec {
        seed: 70,
        ..ClaimSpec::network()
    }
    .computed();
    let test_policy = grant(
        &claim,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..GrantRequest::default()
        },
        &GrantContext::test_only(),
    )
    .unwrap();
    let v1 = prior_set(71);
    let refused = compose_grants(
        &[lb(&v1), lb(&test_policy)],
        &step(Some(map(&f)), true, &ALL),
    )
    .unwrap_err();
    assert_eq!(refused.code, RefusalCode::PermissionExceeded);
    // No load-bearing input at all.
    assert!(compose_grants(&[], &step(None, false, &ALL)).is_err());
}

#[test]
fn rank_intersection_keeps_every_input_separation_in_any_order() {
    let inputs = [
        scoped_rank_set(1, QOI, 1.0, fixture::contract()),
        scoped_rank_set(2, QOI, 10.0, fixture::contract()),
        scoped_rank_set(3, QOI, 4.0, fixture::contract()),
    ];
    let f = increasing;
    let mut declared = map(&f);
    declared.domain = (0.0, 32.0);
    let step = step(Some(declared), true, &ALL);
    let mut expected = None;
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let links = order.map(|i| lb(&inputs[i]));
        let out = compose_grants(&links, &step).unwrap();
        assert_eq!(rank(&out).separation(), 10.0);
        assert_eq!(rank(&out).qoi(), &fixture::key(QOI));
        assert!(!authorizes_separation(&out, 5.0));
        assert!(!authorizes_separation(&out, 9.999));
        assert!(authorizes_separation(&out, 10.0));
        assert!(authorizes_separation(&out, 12.0));
        if let Some(expected) = &expected {
            assert_eq!(
                &out, expected,
                "input order {order:?} cannot change permission"
            );
        } else {
            expected = Some(out);
        }
    }
}

#[test]
fn weakening_a_rank_scope_cannot_expand_the_composites_supported_pairs() {
    let fixed = scoped_rank_set(1, QOI, 1.0, fixture::contract());
    let f = increasing;
    let mut declared = map(&f);
    declared.domain = (0.0, 64.0);
    let step = step(Some(declared), true, &ALL);
    let mut previous = None;
    for separation in [1.0, 2.0, 4.0, 8.0, 16.0, 32.0] {
        let narrowed = scoped_rank_set(2, QOI, separation, fixture::contract());
        let out = compose_grants(&[lb(&fixed), lb(&narrowed)], &step).unwrap();
        for pair in [0.5, 1.0, 1.5, 2.0, 5.0, 10.0, 20.0, 40.0] {
            if let Some(previous) = &previous {
                assert!(
                    !authorizes_separation(&out, pair) || authorizes_separation(previous, pair),
                    "raising an input floor to {separation} newly authorized a pair at {pair}"
                );
            }
        }
        previous = Some(out);
    }
}

#[test]
fn map_scaling_never_reinterprets_the_scored_input_separation() {
    let a = scoped_rank_set(1, QOI, 1.0, fixture::contract());
    let b = scoped_rank_set(2, QOI, 10.0, fixture::contract());
    for scale in [0.01, 1.0, 100.0] {
        let scaled = |x: f64| scale * x;
        let mut declared = map(&scaled);
        declared.domain = (0.0, 32.0);
        let out = compose_grants(&[lb(&a), lb(&b)], &step(Some(declared), true, &ALL)).unwrap();
        assert_eq!(
            rank(&out).separation(),
            10.0,
            "separation stays in scored input coordinates"
        );
        assert_eq!(rank(&out).qoi(), &fixture::key(QOI));
        assert!(!authorizes_separation(&out, 0.1));
        assert!(!authorizes_separation(&out, 5.0));
        assert!(authorizes_separation(&out, 10.0));
    }
}

#[test]
fn incompatible_rank_risks_or_quantities_are_refused_in_both_orders() {
    let a = scoped_rank_set(1, QOI, 1.0, fixture::contract());
    let f = increasing;
    let step = step(Some(map(&f)), true, &ALL);
    let incompatible = [
        scoped_rank_set(2, QOI, 1.0, ArmContract::new(0.85, 0.05, 20).unwrap()),
        scoped_rank_set(3, QOI, 1.0, ArmContract::new(0.75, 0.01, 20).unwrap()),
        scoped_rank_set(4, QOI, 1.0, ArmContract::new(0.75, 0.05, 30).unwrap()),
        scoped_rank_set(5, "sol_fraction.sr1b-network", 1.0, fixture::contract()),
    ];
    for b in &incompatible {
        for links in [[lb(&a), lb(b)], [lb(b), lb(&a)]] {
            let out = compose_grants(&links, &step).unwrap();
            assert_eq!(out.kinds(), [UsePermission::SeedPrior]);
            assert_eq!(rank_refusal(&out), RefusalCode::NoImplication);
        }
    }
}

#[test]
fn incompatible_input_map_scopes_do_not_silently_share_separation_coordinates() {
    let a = rank_set(1);
    let b = rank_set(2);
    let f = increasing;
    let first = step(Some(map(&f)), true, &ALL);
    let mapped_a = compose_grants(&[lb(&a)], &first).unwrap();
    let mapped_b = compose_grants(&[lb(&b)], &first).unwrap();
    let mut other_map = map(&f);
    other_map.id = MonotoneMapRef::from_full_bytes([5; 32]);
    let other = compose_grants(&[lb(&b)], &step(Some(other_map), true, &ALL)).unwrap();
    for b in [&a, &other] {
        for links in [[lb(&mapped_a), lb(b)], [lb(b), lb(&mapped_a)]] {
            let out = compose_grants(&links, &first).unwrap();
            assert_eq!(out.kinds(), [UsePermission::SeedPrior]);
            assert_eq!(rank_refusal(&out), RefusalCode::NoImplication);
        }
    }
    let common = compose_grants(&[lb(&mapped_a), lb(&mapped_b)], &first).unwrap();
    assert!(
        common.holds(UsePermission::Rank),
        "matching input coordinates remain usable"
    );
    // A common final map cannot erase differing upstream coordinate histories.
    let last_a = compose_grants(&[lb(&mapped_a)], &first).unwrap();
    let last_b = compose_grants(&[lb(&other)], &first).unwrap();
    assert_eq!(rank(&last_a).through(), rank(&last_b).through());
    assert_ne!(rank(&last_a).map_chain(), rank(&last_b).map_chain());
    for links in [[lb(&last_a), lb(&last_b)], [lb(&last_b), lb(&last_a)]] {
        let out = compose_grants(&links, &first).unwrap();
        assert_eq!(out.kinds(), [UsePermission::SeedPrior]);
        assert_eq!(rank_refusal(&out), RefusalCode::NoImplication);
    }
}

/// FW-71.05: a capability minted from a grant set carries exactly the permissions that set holds, for that set's own
/// claim and policy, and a caveat naming every permission gives back none it lacks.
#[test]
fn a_macaroon_minted_from_a_grant_set_holds_exactly_its_permissions() {
    let key = [0x42; 32];
    let sets = [rank_set(71), prior_set(72), empty_set()];
    assert!(sets[0].holds(UsePermission::Rank) && !sets[1].holds(UsePermission::Rank));
    for (i, set) in sets.iter().enumerate() {
        let root = GrantMacaroon::mint_from_grant_set(set, &key, 250.0, 350.0).unwrap();
        let widened = root.attenuate(CaveatKind::RestrictPerms(u8::MAX)).unwrap();
        let ask = |holder: &GrantSet, permission| {
            let request = MacaroonRequest {
                claim: holder.claim(),
                policy_fingerprint: holder.policy_fingerprint(),
                permission,
                temp_k: 300.0,
                subject: None,
            };
            [root.verify(&key, &request).is_ok(), widened.verify(&key, &request).is_ok()]
        };
        for permission in UsePermission::KINDS {
            assert_eq!(ask(set, permission), [set.holds(permission); 2], "set {i}, {permission}");
            let other = &sets[(i + 1) % sets.len()];
            assert_eq!(ask(other, permission), [false; 2], "set {i} answered for another claim");
        }
    }
}
