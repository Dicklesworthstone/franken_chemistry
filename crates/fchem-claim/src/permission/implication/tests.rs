//! BD-450.05: IR-1…IR-4 unit tests, the interval-pair property, the request property (no kind derived without a cited
//! rule) and the +100 K offset metamorphic relation, over seeded generators (§56.0 rule 3: the seed is in `inputs`, a
//! failing case prints its seed; `FCHEM_TEST_SEED` replays).
//!
//! Green does NOT prove: anything about live K-VER or K-PROMO handles (the admitted intervals and enclosures here are
//! crate-internal fixtures, checked against live handles at BD-075), nor that a Gaussian predictive law fits any real
//! provider (IR-2's z = 2.2414 assumes one, as §6.4 does).

use super::super::fixture::{self, ClaimSpec, NETWORK_SCOPE};
use super::super::test_log::{GrantLine, b3_of};
use super::super::types::{ContrastGrant, GrantBasis, RiskTarget, Side, ThresholdGrant};
use super::super::{
    EndpointRequirement, GrantContext, GrantRequest, IntervalEvidence, UsePermission, UseRequest,
    Z_MARGINAL_95, Z_PAIR_JOINT_95, grant, order_pair, simultaneous_half_width,
};
use super::EditOrder;
use crate::form::EditClassId;
use crate::refs::{AnchorRef, TargetFrameRef};
use crate::refusal::RefusalCode;
use crate::test_support::{Rng, case_seed, master_seed};
use fs_evidence::{BoundInterval, ValidityDomain};
use std::collections::BTreeMap;
use std::time::Instant;

/// What `order_pair` returned for one case.
type Observed = Result<super::PairOrder, crate::refusal::Refusal>;

const PAIRS: u64 = 2_000;
const REQUESTS: u64 = 2_000;
const PREDICTION_SETS: u64 = 1_000;

fn emit(file: &str, lines: &[String]) {
    crate::test_support::emit(file, lines);
}

fn enclosure_grant(claim_byte: u8, lo: f64, hi: f64, convention: u8) -> ThresholdGrant {
    ThresholdGrant::new(
        fixture::claim_id(claim_byte),
        GrantBasis::Gr7,
        fixture::key("molar_mass.fixture"),
        None,
        0.0,
        TargetFrameRef::from_full_bytes([0x13; 32]),
        RiskTarget::ModelFree,
        (lo, hi),
        Some(crate::refs::ConventionRef::from_full_bytes(
            [convention; 32],
        )),
    )
}

#[test]
fn ir_constants_match_section_6_4() {
    // z = 2.2414 (each marginal at 97.5 %), and the 2.29 K separation boundary at ±1 K (95 %).
    assert_eq!(format!("{Z_PAIR_JOINT_95:.4}"), "2.2414");
    let boundary = 2.0 * Z_PAIR_JOINT_95 / Z_MARGINAL_95;
    assert_eq!(format!("{boundary:.2}"), "2.29");
    assert!(
        simultaneous_half_width(1.0) > Z_PAIR_JOINT_95,
        "outward-widened"
    );
}

#[test]
fn ir2_orders_only_disjoint_simultaneous_intervals_and_enclosures_under_one_convention() {
    let mut lines = Vec::new();
    let (a, b) = (fixture::claim_id(1), fixture::claim_id(2));
    let p = |claim, centre, guarantee| fixture::prediction(claim, centre, 1.0, guarantee);
    let cases: Vec<(&str, Result<(), RefusalCode>, Observed)> = vec![
        // PD-171's pair: 0.1 K apart under ±1 K (95 %) intervals, reversed with probability 0.445: no order.
        (
            "pair-0.1k",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Predictive(&p(a, 300.0, 7)),
                IntervalEvidence::Predictive(&p(b, 300.1, 7)),
            ),
        ),
        (
            "pair-2.28k",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Predictive(&p(a, 300.0, 7)),
                IntervalEvidence::Predictive(&p(b, 302.28, 7)),
            ),
        ),
        (
            "pair-2.29k",
            Ok(()),
            order_pair(
                IntervalEvidence::Predictive(&p(a, 300.0, 7)),
                IntervalEvidence::Predictive(&p(b, 302.29, 7)),
            ),
        ),
        (
            "two-guarantees",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Predictive(&p(a, 300.0, 7)),
                IntervalEvidence::Predictive(&p(b, 310.0, 8)),
            ),
        ),
        (
            "enclosures-disjoint",
            Ok(()),
            order_pair(
                IntervalEvidence::Enclosure(
                    enclosure_grant(1, 90.11, 90.13, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
                IntervalEvidence::Enclosure(
                    enclosure_grant(2, 90.14, 90.15, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
            ),
        ),
        (
            "enclosures-overlap",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Enclosure(
                    enclosure_grant(1, 90.11, 90.14, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
                IntervalEvidence::Enclosure(
                    enclosure_grant(2, 90.13, 90.15, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
            ),
        ),
        (
            "enclosures-touching",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Enclosure(
                    enclosure_grant(1, 90.11, 90.13, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
                IntervalEvidence::Enclosure(
                    enclosure_grant(2, 90.13, 90.15, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
            ),
        ),
        (
            "enclosures-two-conventions",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Enclosure(
                    enclosure_grant(1, 90.11, 90.12, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
                IntervalEvidence::Enclosure(
                    enclosure_grant(2, 95.0, 96.0, 2)
                        .verified_enclosure()
                        .unwrap(),
                ),
            ),
        ),
        (
            "mixed",
            Err(RefusalCode::NoImplication),
            order_pair(
                IntervalEvidence::Predictive(&p(a, 0.0, 7)),
                IntervalEvidence::Enclosure(
                    enclosure_grant(2, 95.0, 96.0, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
            ),
        ),
    ];
    for (name, expected, observed) in cases {
        let ok = match (&expected, &observed) {
            (Ok(()), Ok(order)) => order.basis() == GrantBasis::Ir2,
            (Err(code), Err(refusal)) => refusal.code == *code,
            _ => false,
        };
        assert!(ok, "{name}: expected {expected:?}, observed {observed:?}");
        lines.push(
            GrantLine::new(
                "BD-450.05",
                format!("implication/IR-2/{name}"),
                Instant::now(),
            )
            .input("case", b3_of(name))
            .refusal(observed.as_ref().err().map(|r| r.code.as_str()))
            .outcome(ok)
            .render(),
        );
    }
    let order = order_pair(
        IntervalEvidence::Predictive(&p(a, 305.0, 7)),
        IntervalEvidence::Predictive(&p(b, 300.0, 7)),
    )
    .unwrap();
    assert_eq!((order.higher(), order.lower()), (a, b));
    emit("bd450_05_ir2.jsonl", &lines);
}

#[test]
fn ir1_ir3_ir4_hold_exactly() {
    let mut lines = Vec::new();
    // IR-1: any held grant gives PriorUse, always; no grant, none.
    let measured = ClaimSpec::network().measured(Some(0.2));
    let set = grant(&measured, &GrantRequest::default(), &GrantContext::v1()).unwrap();
    assert!(!set.holds(UsePermission::SeedPrior));
    let all = EndpointRequirement::accepting(&UsePermission::KINDS);
    assert_eq!(
        set.authorize(measured.id(), &UseRequest::SeedPrior, &all)
            .unwrap()
            .basis(),
        GrantBasis::Ir1
    );
    let low = ClaimSpec {
        level: crate::claim::MaturityLevel::L1,
        ..ClaimSpec::network()
    }
    .computed();
    let empty = grant(
        &low,
        &GrantRequest {
            scope: NETWORK_SCOPE,
            ..GrantRequest::default()
        },
        &GrantContext::v1(),
    )
    .unwrap();
    assert!(
        empty
            .authorize(low.id(), &UseRequest::SeedPrior, &all)
            .is_err()
    );
    lines.push(
        GrantLine::new("BD-450.05", "implication/IR-1", Instant::now())
            .input("claim", b3_of("ir1"))
            .granted(&set)
            .render(),
    );
    // IR-3: the band must exclude zero.
    let anchor = AnchorRef::from_full_bytes([3; 32]);
    let band = |lo, hi| BoundInterval::try_new(lo, hi).unwrap();
    let domain = ValidityDomain::unconstrained();
    let class = EditClassId::RecipeStage;
    assert_eq!(
        ContrastGrant::edited(anchor, class, domain.clone(), band(0.5, 1.5))
            .order_anchor_and_edit()
            .unwrap(),
        EditOrder::EditedAbove
    );
    assert_eq!(
        ContrastGrant::edited(anchor, class, domain.clone(), band(-2.0, -0.1))
            .order_anchor_and_edit()
            .unwrap(),
        EditOrder::EditedBelow
    );
    for (lo, hi) in [(-0.5, 1.5), (0.0, 1.0), (-1.0, 0.0)] {
        let refused = ContrastGrant::edited(anchor, class, domain.clone(), band(lo, hi))
            .order_anchor_and_edit()
            .unwrap_err();
        assert_eq!(
            refused.code,
            RefusalCode::NoImplication,
            "band [{lo}, {hi}] includes zero"
        );
    }
    assert_eq!(
        ContrastGrant::anchor_only(anchor)
            .order_anchor_and_edit()
            .unwrap_err()
            .code,
        RefusalCode::PermissionExceeded
    );
    lines.push(
        GrantLine::new("BD-450.05", "implication/IR-3", Instant::now())
            .input("case", b3_of("ir3"))
            .render(),
    );
    // IR-4: a ThresholdGrant at t = 100 with margin 2 over the admitted interval [105, 110].
    let threshold = ThresholdGrant::new(
        fixture::claim_id(9),
        GrantBasis::Gr4,
        fixture::key("probe_tack_work.fixture"),
        Some(100.0),
        2.0,
        TargetFrameRef::from_full_bytes([0x31; 32]),
        RiskTarget::Statistical(fixture::contract()),
        (105.0, 110.0),
        None,
    );
    let at_t = threshold.decide(100.0).unwrap();
    assert_eq!((at_t.side(), at_t.basis()), (Side::Above, GrantBasis::Gr4));
    // Moved to 102.9: 105 clears 102.9 + 2, so IR-4 re-derives the decision.
    let moved = at_t.revalidate(&threshold, 102.9).unwrap();
    assert_eq!(
        (moved.side(), moved.basis()),
        (Side::Above, GrantBasis::Ir4)
    );
    // Moved inside the margin (103.5 + 2 > 105): the earlier decision is invalidated, never kept.
    assert_eq!(
        at_t.revalidate(&threshold, 103.5).unwrap_err().code,
        RefusalCode::PermissionExceeded
    );
    assert_eq!(threshold.decide(112.5).unwrap().side(), Side::Below);
    lines.push(
        GrantLine::new("BD-450.05", "implication/IR-4", Instant::now())
            .input("case", b3_of("ir4"))
            .render(),
    );
    emit("bd450_05_ir1_ir3_ir4.jsonl", &lines);
}

/// The interval-pair property: an order only from disjoint simultaneous intervals (soundness, with an independent
/// oracle), and every clearly disjoint pair ordered (completeness away from the rounding boundary).
#[test]
fn property_no_ordering_from_overlapping_intervals_over_seeded_pairs() {
    let master = master_seed(0x0450_0501);
    let started = Instant::now();
    let (mut overlapping, mut touching, mut disjoint, mut near_boundary) = (0u64, 0u64, 0u64, 0u64);
    let mut failures = Vec::new();
    for i in 0..PAIRS {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let (a, b) = (fixture::claim_id(1), fixture::claim_id(2));
        if rng.chance(50) {
            // Predictive pairs at ±hw (95 %), separations around 2·z·σ.
            let hw = [1.0, 0.5, 2.0][rng.index(3)];
            let boundary = 2.0 * Z_PAIR_JOINT_95 * hw / Z_MARGINAL_95;
            let separation = match rng.below(4) {
                0 => boundary * (rng.below(1000) as f64 / 1000.0),
                1 => boundary * (0.98 + rng.below(40) as f64 / 1000.0),
                2 => boundary * (1.0 + rng.below(1000) as f64 / 1000.0),
                _ => 0.1,
            };
            let ca = 250.0 + rng.below(100) as f64;
            let pa = fixture::prediction(a, ca, hw, 7);
            let pb = fixture::prediction(b, ca + separation, hw, 7);
            // Oracle, independently: the exact boundary 2·z·σ, with a 1e-9 relative band where binary64 rounding of
            // either side may decide (an order inside the band is not counted unsound, nor a refusal incomplete).
            let boundary_exact = 2.0 * Z_PAIR_JOINT_95 * pa.sigma;
            let oracle_disjoint = separation > boundary_exact * (1.0 + 1e-9);
            let oracle_overlap = separation < boundary_exact * (1.0 - 1e-9);
            if (separation - boundary).abs() < 0.02 * boundary {
                near_boundary += 1;
            }
            let observed = order_pair(
                IntervalEvidence::Predictive(&pa),
                IntervalEvidence::Predictive(&pb),
            );
            if oracle_disjoint {
                disjoint += 1
            } else {
                overlapping += 1
            }
            let sound = observed.is_err() || !oracle_overlap;
            let complete = observed.is_ok() || !oracle_disjoint;
            if !(sound && complete) {
                failures.push(format!(
                    "seed {seed}: predictive separation {separation} hw {hw}: {observed:?}"
                ));
            }
        } else {
            // Enclosures on a grid, so overlapping, touching and disjoint pairs all occur.
            let lo_a = rng.below(20) as f64 * 0.5;
            let hi_a = lo_a + 0.5 + rng.below(4) as f64 * 0.5;
            let lo_b = rng.below(20) as f64 * 0.5;
            let hi_b = lo_b + 0.5 + rng.below(4) as f64 * 0.5;
            let oracle_disjoint = hi_a < lo_b || hi_b < lo_a;
            if hi_a == lo_b || hi_b == lo_a {
                touching += 1;
            } else if oracle_disjoint {
                disjoint += 1;
            } else {
                overlapping += 1;
            }
            let observed = order_pair(
                IntervalEvidence::Enclosure(
                    enclosure_grant(1, lo_a, hi_a, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
                IntervalEvidence::Enclosure(
                    enclosure_grant(2, lo_b, hi_b, 1)
                        .verified_enclosure()
                        .unwrap(),
                ),
            );
            if observed.is_ok() != oracle_disjoint {
                failures.push(format!(
                    "seed {seed}: enclosures [{lo_a},{hi_a}] [{lo_b},{hi_b}]: {observed:?}"
                ));
            }
        }
    }
    let ok = failures.is_empty()
        && overlapping > 100
        && touching > 20
        && disjoint > 100
        && near_boundary > 50;
    let line = GrantLine::new("BD-450.05", "implication/IR-2/property", started)
        .seed(master)
        .outcome(ok)
        .extra(
            "coverage",
            format!("{{\"cases\":{PAIRS},\"overlapping\":{overlapping},\"touching\":{touching},\"disjoint\":{disjoint},\"near_boundary\":{near_boundary}}}"),
        )
        .render();
    emit("bd450_05_ir2_property.jsonl", &[line]);
    assert!(
        ok,
        "master seed {master}: {} failures, coverage {overlapping}/{touching}/{disjoint}/{near_boundary}\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The request property: no grant kind is derived without a cited rule. Over seeded grant sets and requests for every
/// kind, an authorization for a kind the set does not hold exists only as IR-1 (`SeedPrior` from any held grant);
/// every other authorization cites the GR rule of a held entry of that kind or IR-4; anything else refuses.
#[test]
fn property_no_grant_kind_is_derived_without_a_cited_rule() {
    let master = master_seed(0x0450_0502);
    let started = Instant::now();
    let context = GrantContext::v1();
    let claim = ClaimSpec::network().computed();
    let qoi = "crosslink_density_effective.sr1b-network";
    let registration = fixture::registration(qoi);
    let measured = ClaimSpec::network().measured(Some(0.2));
    let unstated = ClaimSpec::network().measured(None);
    let scopes = [
        NETWORK_SCOPE,
        "sr2.cellular",
        "md.w5",
        "sr1a.gc",
        "srm.mlip",
    ];
    let (mut derived, mut refused_unheld, mut held_ok) = (0u64, 0u64, 0u64);
    let mut failures = Vec::new();
    for i in 0..REQUESTS {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let record = fixture::rank_record(qoi, 20 + rng.below(10) as u32, rng.below(4) as u32, 0.0);
        let with_record = rng.chance(60);
        let (subject, set) = match rng.below(4) {
            0 => (
                &measured,
                grant(&measured, &GrantRequest::default(), &context).unwrap(),
            ),
            1 => (
                &unstated,
                grant(&unstated, &GrantRequest::default(), &context).unwrap(),
            ),
            _ => {
                let request = GrantRequest {
                    scope: scopes[rng.index(scopes.len())],
                    family: Some(&registration),
                    rank_record: with_record.then_some(&record),
                    ..GrantRequest::default()
                };
                (&claim, grant(&claim, &request, &context).unwrap())
            }
        };
        let at = BTreeMap::new();
        let key = fixture::key(qoi);
        let requests = [
            UseRequest::SeedPrior,
            UseRequest::Rank {
                family: fixture::family(),
                separation: 0.5 + rng.below(4) as f64,
            },
            UseRequest::AnchoredDelta {
                edit_class: EditClassId::ComponentFraction,
                anchor: AnchorRef::from_full_bytes([3; 32]),
                at: &at,
            },
            UseRequest::Threshold {
                endpoint: &key,
                threshold: 400.0,
                population: TargetFrameRef::from_full_bytes([1; 32]),
            },
        ];
        let request = requests[rng.index(4)];
        let kind = request.kind();
        let observed = set.authorize(
            subject.id(),
            &request,
            &EndpointRequirement::accepting(&UsePermission::KINDS),
        );
        let ok = match &observed {
            Ok(auth) if !set.holds(kind) => {
                derived += 1;
                kind == UsePermission::SeedPrior
                    && !set.is_empty()
                    && auth.basis() == GrantBasis::Ir1
            }
            Ok(auth) => {
                held_ok += 1;
                set.of_kind(kind).any(|e| e.basis() == auth.basis())
                    || auth.basis() == GrantBasis::Ir4
            }
            Err(refusal) if !set.holds(kind) => {
                refused_unheld += 1;
                matches!(
                    refusal.code,
                    RefusalCode::NoImplication | RefusalCode::PermissionExceeded
                )
            }
            Err(refusal) => refusal.code == RefusalCode::PermissionExceeded,
        };
        if !ok {
            failures.push(format!(
                "seed {seed}: {kind} on {:?}: {observed:?}",
                set.kinds()
            ));
        }
    }
    let ok = failures.is_empty() && derived > 50 && refused_unheld > 200 && held_ok > 150;
    let line = GrantLine::new("BD-450.05", "implication/no-uncited-derivation/property", started)
        .seed(master)
        .outcome(ok)
        .extra(
            "coverage",
            format!("{{\"cases\":{REQUESTS},\"derived_ir1\":{derived},\"refused_unheld\":{refused_unheld},\"held\":{held_ok}}}"),
        )
        .render();
    emit("bd450_05_request_property.jsonl", &[line]);
    assert!(
        ok,
        "master seed {master}: coverage {derived}/{refused_unheld}/{held_ok}\n{}",
        failures.join("\n")
    );
}

/// Metamorphic: a +100 K offset on every prediction keeps a passed `RankGrant` and never yields a `ThresholdGrant`
/// (Kendall τ is unchanged at 100 K absolute error; §6.3 rationale).
#[test]
fn metamorphic_plus_100_k_offset_keeps_a_passed_rank_grant_and_never_yields_a_threshold_grant() {
    let master = master_seed(0x0450_0503);
    let started = Instant::now();
    let context = GrantContext::v1();
    let qoi = "crosslink_density_effective.sr1b-network";
    let claim = ClaimSpec::network().computed();
    let registration = fixture::registration(qoi);
    let mut passed = 0u64;
    let mut failures = Vec::new();
    for i in 0..PREDICTION_SETS {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        // Dyadic grid values (multiples of 0.25 in [200, 500]), so the +100 offset is exact in binary64.
        let n = 20 + rng.below(20);
        let mut pairs = Vec::new();
        for _ in 0..n {
            let ta = 200.0 + rng.below(1200) as f64 * 0.25;
            let tb = ta + 1.0 + rng.below(16) as f64 * 0.25;
            let noise = |rng: &mut Rng| (rng.below(5) as f64 - 2.0) * 0.25;
            let (pa, pb) = (ta + noise(&mut rng), tb + noise(&mut rng));
            let (oa, ob) = if rng.chance(6) { (tb, ta) } else { (ta, tb) };
            pairs.push(super::super::ScoredPair {
                predicted: (pa, pb),
                observed: (oa, ob),
            });
        }
        let shifted: Vec<_> = pairs
            .iter()
            .map(|p| super::super::ScoredPair {
                predicted: (p.predicted.0 + 100.0, p.predicted.1 + 100.0),
                observed: p.observed,
            })
            .collect();
        let base = super::super::RankAgreementRecord::new(
            fixture::family(),
            fixture::key(qoi),
            1.0,
            pairs,
        )
        .unwrap();
        let offset = super::super::RankAgreementRecord::new(
            fixture::family(),
            fixture::key(qoi),
            1.0,
            shifted,
        )
        .unwrap();
        let request = GrantRequest {
            scope: NETWORK_SCOPE,
            family: Some(&registration),
            rank_record: Some(&base),
            ..GrantRequest::default()
        };
        let a = grant(&claim, &request, &context).unwrap();
        let b = grant(
            &claim,
            &GrantRequest {
                rank_record: Some(&offset),
                ..request
            },
            &context,
        )
        .unwrap();
        if a.holds(UsePermission::Rank) {
            passed += 1;
        }
        let ok = a.kinds() == b.kinds()
            && (!a.holds(UsePermission::Rank) || b.holds(UsePermission::Rank))
            && !a.holds(UsePermission::AbsoluteThreshold)
            && !b.holds(UsePermission::AbsoluteThreshold);
        if !ok {
            failures.push(format!("seed {seed}: {:?} → {:?}", a.kinds(), b.kinds()));
        }
    }
    let ok = failures.is_empty() && passed > PREDICTION_SETS / 4 && passed < PREDICTION_SETS;
    let line = GrantLine::new("BD-450.05", "implication/metamorphic-offset-100k", started)
        .seed(master)
        .outcome(ok)
        .extra(
            "coverage",
            format!("{{\"cases\":{PREDICTION_SETS},\"rank_passed\":{passed}}}"),
        )
        .render();
    emit("bd450_05_offset_metamorphic.jsonl", &[line]);
    assert!(
        ok,
        "master seed {master}: passed {passed}\n{}",
        failures.join("\n")
    );
}

/// One finite binary64 bound for the Lean comparison of `disjoint_order` (f20lj). `family` 0 draws halves in
/// [-2, 2], with both signed zeros, so endpoints often tie; 1 draws within two ulps of `near`, so intervals nearly
/// touch; 2 draws any finite bit pattern.
fn order_bound(rng: &mut Rng, family: u64, near: f64) -> f64 {
    match family {
        0 => {
            let x = (rng.below(9) as f64 - 4.0) / 2.0;
            if x == 0.0 && rng.chance(50) { -0.0 } else { x }
        }
        1 => {
            let bits = (near.to_bits() as i64 + rng.below(5) as i64 - 2)
                .clamp(0, f64::MAX.to_bits() as i64);
            let x = f64::from_bits(bits as u64);
            if rng.chance(25) { -x } else { x }
        }
        _ => {
            let bits = rng.next_u64();
            let x = f64::from_bits(if bits >> 52 & 0x7ff == 0x7ff {
                bits & !(1 << 62)
            } else {
                bits
            });
            assert!(x.is_finite());
            x
        }
    }
}

/// f20lj: `disjoint_order` on generated finite bounds, for `formal/match/Order.lean`, which runs
/// `FChem.Order.disjointOrder` on the same bounds read exactly as rationals. Each `FW59O` line holds the four bounds as
/// their binary64 bit patterns and the side Rust ranks higher. One interval in ten keeps its endpoints unsorted.
/// `FCHEM_FW59_ORDER` sets the count (default 30,000). Run with `-- --ignored --nocapture`.
#[test]
#[ignore = "fc-bd-001-f20lj dump: run with --ignored --nocapture, then formal/match_vs_rust.py"]
fn fw59_order_dump_bounds_and_rust_verdicts() {
    const NEAR: [f64; 9] = [
        0.0,
        1.0,
        0.1,
        3.0,
        1e-300,
        f64::MIN_POSITIVE,
        5e-324,
        1e300,
        f64::MAX,
    ];
    let cases: u64 = std::env::var("FCHEM_FW59_ORDER")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30_000);
    let master = 590_005;
    let (a, b) = (fixture::claim_id(1), fixture::claim_id(2));
    println!("FW59O {{\"seed\":{master},\"cases\":{cases}}}");
    for case in 0..cases {
        let mut rng = Rng::new(case_seed(master, case));
        let family = case % 3;
        let near = rng.pick(&NEAR);
        let mut interval = |rng: &mut Rng| {
            let (x, y) = (
                order_bound(rng, family, near),
                order_bound(rng, family, near),
            );
            if rng.chance(90) && y < x {
                (y, x)
            } else {
                (x, y)
            }
        };
        let ((alo, ahi), (blo, bhi)) = (interval(&mut rng), interval(&mut rng));
        let rust = match super::disjoint_order(a, (alo, ahi), b, (blo, bhi)) {
            None => "none",
            Some(o) if o.higher() == a && o.lower() == b => "a",
            Some(o) if o.higher() == b && o.lower() == a => "b",
            Some(_) => "malformed",
        };
        println!(
            "FW59O {{\"case\":{case},\"family\":{family},\"a\":[\"{}\",\"{}\"],\"b\":[\"{}\",\"{}\"],\"rust\":\"{rust}\"}}",
            alo.to_bits(),
            ahi.to_bits(),
            blo.to_bits(),
            bhi.to_bits()
        );
    }
}
