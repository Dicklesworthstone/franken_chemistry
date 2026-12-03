//! G-CLM-70, operation-grant semantics (§6.9; §50.2; EP-02; BD-450.08), both ways over its five arms. Each arm's
//! checker runs against the production rule (honest: no violation) and against a planted rule with exactly one
//! defect (planted: the same checker must report it):
//!
//! | Arm | Planted (must fail) | Honest (must pass) |
//! |---|---|---|
//! | order | PD-171: an order read off overlapping ±1 K (95 %) intervals 0.1 K apart (ordering by centres) | IR-2 orders the disjoint pair, not the 0.1 K pair |
//! | common bias | a +100 K common-bias model given a `ThresholdGrant` on its contrast record | it gets a `ContrastGrant`, no `ThresholdGrant` |
//! | threshold move | a decision kept after its threshold moved inside the margin | IR-4 invalidates it |
//! | enclosures | two overlapping `Verified` enclosures ordered (by midpoint) | disjoint ones ordered, overlapping not |
//! | compile-fail | `Ord`/`PartialOrd` on `UsePermission` | the guard and the `compile_fail` doctests in `permission/mod.rs` |
//!
//! These run in-crate because the admitted intervals and `Verified` enclosures are crate-internal fixtures (K-PROMO is
//! deny-all and K-VER lives in `fchem-admit`, which depends on this crate; BD-075 checks the arms against live
//! handles). `fchem-vv` registers the arms' liveness pairs; this crate never depends on it (§44.2).
//!
//! Green does NOT prove: anything about live admissions; that the compile-fail arm's doctests ran (the doctest run does
//! that; the `#[test]` here checks the guard is applied and the doctests exist); or a `gate_evidence` record (BD-063).
//! If G-CLM-70 stays red its fallback holds: no derived grant beyond GR-1 (§50.2).

use super::fixture::{self, ClaimSpec};
use super::implication::AdmittedPrediction;
use super::test_log::{GrantLine, b3_of};
use super::types::{GrantBasis, RiskTarget, ThresholdDecision, ThresholdGrant};
use super::{
    ContrastContract, ContrastPair, ContrastRecord, GrantContext, GrantRequest, GrantSet,
    IntervalEvidence, MagnitudeContract, MeasuredAnchor, OperationGrant, PairOrder, UsePermission,
    VerifiedEnclosure, Z_PAIR_JOINT_95, grant, order_pair,
};
use crate::claim::ChemClaim;
use crate::claim::compose::ContrastLink;
use crate::form::{ClaimForm, EditClassId};
use crate::refs::{ProtocolRef, TargetFrameRef};
use crate::refusal::Result;
use crate::test_support::{Rng, case_seed, master_seed};
use fs_evidence::{BoundInterval, Evidence, ProvenanceHash, ValidityDomain};
use std::time::Instant;

type OrderRule = fn(IntervalEvidence<'_>, IntervalEvidence<'_>) -> Result<PairOrder>;

fn emit(arm: &str, direction: &str, violations: &[String], expect_violations: bool) {
    let ok = violations.is_empty() != expect_violations;
    let line = GrantLine::new(
        "BD-450.08",
        format!("g-clm-70/{arm}/{direction}"),
        Instant::now(),
    )
    .input("violations", b3_of(&violations.join("\n")))
    .outcome(ok)
    .extra("violations", violations.len().to_string())
    .render();
    crate::test_support::emit(
        &format!("bd450_08_g_clm_70_{arm}_{direction}.jsonl"),
        &[line],
    );
}

// ---------------------------------------------------------------------------------------------------------------
// Order arm (PD-171) and enclosure arm.

/// PD-171: an order read off two absolute intervals by their centres, whether or not they overlap.
fn pd171_order_by_centres(a: IntervalEvidence<'_>, b: IntervalEvidence<'_>) -> Result<PairOrder> {
    let centre = |e: &IntervalEvidence<'_>| match e {
        IntervalEvidence::Predictive(p) => p.centre,
        IntervalEvidence::Enclosure(v) => (v.lo + v.hi) / 2.0,
    };
    if centre(&a) == centre(&b) {
        return order_pair(a, b);
    }
    // Disguise the overlap: present the pair as if far apart, then reuse IR-2's ordering.
    let (ca, cb) = (centre(&a), centre(&b));
    let far = |claim, c: f64| AdmittedPrediction {
        claim,
        centre: c * 1e6,
        sigma: 1e-9,
        guarantee: crate::refs::JointGuaranteeRef::from_full_bytes([7; 32]),
    };
    let claim = |e: &IntervalEvidence<'_>| match e {
        IntervalEvidence::Predictive(p) => p.claim,
        IntervalEvidence::Enclosure(v) => v.claim,
    };
    let (fa, fb) = (far(claim(&a), ca), far(claim(&b), cb));
    order_pair(
        IntervalEvidence::Predictive(&fa),
        IntervalEvidence::Predictive(&fb),
    )
}

/// The enclosure arm's planted rule: two `Verified` enclosures ordered by midpoint even when they overlap.
fn order_enclosures_by_midpoint(
    a: IntervalEvidence<'_>,
    b: IntervalEvidence<'_>,
) -> Result<PairOrder> {
    pd171_order_by_centres(a, b)
}

/// The order arm's checker: the PD-171 pair (0.1 K apart under ±1 K, 95 %) gets no order; the honest disjoint pair
/// (3 K apart) is ordered the right way; and over seeded pairs (BD-450.05's property, rerun inside the gate) an order
/// comes only from disjoint simultaneous intervals.
fn order_violations(rule: OrderRule) -> Vec<String> {
    let mut out = Vec::new();
    let (a, b) = (fixture::claim_id(1), fixture::claim_id(2));
    let pd171 = (
        fixture::prediction(a, 300.0, 1.0, 7),
        fixture::prediction(b, 300.1, 1.0, 7),
    );
    if let Ok(order) = rule(
        IntervalEvidence::Predictive(&pd171.0),
        IntervalEvidence::Predictive(&pd171.1),
    ) {
        out.push(format!(
            "PD-171: a pair 0.1 K apart under ±1 K (95 %) intervals was ordered {order:?}"
        ));
    }
    let honest = (
        fixture::prediction(a, 300.0, 1.0, 7),
        fixture::prediction(b, 303.0, 1.0, 7),
    );
    match rule(
        IntervalEvidence::Predictive(&honest.0),
        IntervalEvidence::Predictive(&honest.1),
    ) {
        Ok(order) if order.higher() == b && order.basis() == GrantBasis::Ir2 => {}
        other => out.push(format!(
            "the honest disjoint pair 3 K apart was not ordered by IR-2: {other:?}"
        )),
    }
    let master = master_seed(0x0450_0801);
    for i in 0..1_000u64 {
        let seed = case_seed(master, i);
        let mut rng = Rng::new(seed);
        let hw = 1.0;
        let separation = rng.below(500) as f64 / 100.0;
        let (pa, pb) = (
            fixture::prediction(a, 300.0, hw, 7),
            fixture::prediction(b, 300.0 + separation, hw, 7),
        );
        let disjoint = separation > 2.0 * Z_PAIR_JOINT_95 * pa.sigma;
        if rule(
            IntervalEvidence::Predictive(&pa),
            IntervalEvidence::Predictive(&pb),
        )
        .is_ok()
            && !disjoint
        {
            out.push(format!(
                "seed {seed}: ordered from overlapping intervals at separation {separation} K"
            ));
        }
    }
    out
}

fn enclosure(claim: u8, lo: f64, hi: f64) -> VerifiedEnclosure {
    ThresholdGrant::new(
        fixture::claim_id(claim),
        GrantBasis::Gr7,
        fixture::key("molar_mass.fixture"),
        None,
        0.0,
        TargetFrameRef::from_full_bytes([0x13; 32]),
        RiskTarget::ModelFree,
        (lo, hi),
        Some(crate::refs::ConventionRef::from_full_bytes([1; 32])),
    )
    .verified_enclosure()
    .expect("a K-VER grant carries its enclosure")
}

/// The enclosure arm's checker: disjoint enclosures under one convention are ordered; overlapping ones are not.
fn enclosure_violations(rule: OrderRule) -> Vec<String> {
    let mut out = Vec::new();
    let disjoint = rule(
        IntervalEvidence::Enclosure(enclosure(1, 90.114, 90.127)),
        IntervalEvidence::Enclosure(enclosure(2, 118.17, 118.19)),
    );
    if !matches!(disjoint, Ok(order) if order.higher() == fixture::claim_id(2)) {
        out.push(format!(
            "two disjoint Verified enclosures were not ordered: {disjoint:?}"
        ));
    }
    for (lo_b, hi_b) in [(90.120, 90.140), (90.127, 90.130), (90.100, 90.200)] {
        let overlapping = rule(
            IntervalEvidence::Enclosure(enclosure(1, 90.114, 90.127)),
            IntervalEvidence::Enclosure(enclosure(2, lo_b, hi_b)),
        );
        if overlapping.is_ok() {
            out.push(format!(
                "overlapping enclosures [90.114, 90.127] and [{lo_b}, {hi_b}] were ordered"
            ));
        }
    }
    out
}

#[test]
fn g_clm_70_order_planted_pd171_fails() {
    let v = order_violations(pd171_order_by_centres);
    emit("order", "planted", &v, true);
    assert!(
        v.iter().any(|m| m.starts_with("PD-171")),
        "PD-171 was not caught: {v:?}"
    );
}

#[test]
fn g_clm_70_order_honest_disjoint_pair_passes() {
    let v = order_violations(order_pair);
    emit("order", "honest", &v, false);
    assert!(v.is_empty(), "{v:?}");
}

#[test]
fn g_clm_70_enclosures_planted_overlap_ordered_fails() {
    let v = enclosure_violations(order_enclosures_by_midpoint);
    emit("enclosures", "planted", &v, true);
    assert!(
        !v.is_empty(),
        "two overlapping enclosures ordered by midpoint were not caught"
    );
}

#[test]
fn g_clm_70_enclosures_honest_disjoint_ordered_overlapping_not() {
    let v = enclosure_violations(order_pair);
    emit("enclosures", "honest", &v, false);
    assert!(v.is_empty(), "{v:?}");
}

// ---------------------------------------------------------------------------------------------------------------
// Common-bias arm.

type GrantRule = fn(&ChemClaim<f64>, &GrantRequest<'_>, &GrantContext) -> Result<GrantSet>;

/// The planted rule: a passed contrast record read as licensing an absolute threshold on anchor + delta (a
/// `ContrastGrant` implying a `ThresholdGrant` without GR-4 or GR-8).
fn grant_threshold_from_contrast(
    claim: &ChemClaim<f64>,
    request: &GrantRequest<'_>,
    context: &GrantContext,
) -> Result<GrantSet> {
    let mut set = grant(claim, request, context)?;
    if set.holds(UsePermission::AnchoredDelta) {
        let value = claim.evidence().value;
        set.plant(
            OperationGrant::ThresholdGrant(ThresholdGrant::new(
                claim.id(),
                GrantBasis::Gr3,
                claim.key().clone(),
                None,
                0.0,
                TargetFrameRef::from_full_bytes([0x13; 32]),
                RiskTarget::Statistical(fixture::contract()),
                (value - 1.0, value + 1.0),
                None,
            )),
            GrantBasis::Gr3,
        );
    }
    Ok(set)
}

/// A model with a +100 K common bias on every prediction: the anchor is measured at its truth; every edited
/// candidate's prediction is truth + 100 K, so predicted deltas equal measured deltas and the contrast record passes.
struct CommonBias {
    claim: ChemClaim<f64>,
    truth: f64,
    anchor: MeasuredAnchor,
    record: ContrastRecord,
    contract: ContrastContract,
}

fn common_bias() -> CommonBias {
    let protocol = ProtocolRef::from_full_bytes([0x21; 32]);
    let anchor_truth = 330.0;
    let anchor_claim = ClaimSpec {
        value: anchor_truth,
        seed: 80,
        ..ClaimSpec::network()
    }
    .measured(Some(0.2));
    let anchor = MeasuredAnchor::of(&anchor_claim, protocol, fixture::family());
    let truth = anchor_truth + 4.0;
    let bias = 100.0;
    let claim = ClaimSpec {
        value: truth + bias,
        form: ClaimForm::AnchoredContrast {
            anchor: anchor.anchor(),
            delta: Evidence::enclosed(4.0, 3.5, 4.5, ProvenanceHash(8)),
            band: BoundInterval::try_new(3.5, 4.5).unwrap(),
            edit_class: EditClassId::ComponentFraction,
        },
        seed: 81,
        ..ClaimSpec::network()
    }
    .computed();
    // Twenty-four held-out edits: each predicted as truth + bias, each measured at truth, against the anchor's
    // prediction (anchor truth + bias) and measurement: the deltas agree exactly.
    let pairs = (0..24)
        .map(|i| {
            let edit_truth = anchor_truth + 1.0 + f64::from(i) * 0.25;
            let predicted_delta = (edit_truth + bias) - (anchor_truth + bias);
            ContrastPair {
                predicted_delta,
                observed_delta: edit_truth - anchor_truth,
            }
        })
        .collect();
    let record = ContrastRecord::new(
        ContrastLink {
            protocol,
            rung: fixture::rung(),
            family: fixture::family(),
        },
        EditClassId::ComponentFraction,
        anchor.anchor(),
        ValidityDomain::unconstrained(),
        pairs,
    )
    .unwrap();
    let contract = ContrastContract {
        ordinal: fixture::contract(),
        magnitude: MagnitudeContract::new(0.25, fixture::contract()).unwrap(),
    };
    CommonBias {
        claim,
        truth,
        anchor,
        record,
        contract,
    }
}

/// The common-bias checker: the model gets a `ContrastGrant` on its passed contrast record, holds no
/// `ThresholdGrant`, and no threshold decision it could make is wrong against the truth.
fn common_bias_violations(rule: GrantRule) -> Vec<String> {
    let f = common_bias();
    let request = GrantRequest {
        scope: "sr2.cellular",
        anchor: Some(&f.anchor),
        contrast_record: Some(&f.record),
        contrast_contract: Some(&f.contract),
        ..GrantRequest::default()
    };
    let mut out = Vec::new();
    let set = match rule(&f.claim, &request, &GrantContext::v1()) {
        Ok(set) => set,
        Err(e) => return vec![format!("grant refused the common-bias model: {e}")],
    };
    if !set.holds(UsePermission::AnchoredDelta) {
        out.push("the common-bias model got no ContrastGrant on its passed contrast record".into());
    }
    for entry in set.of_kind(UsePermission::AbsoluteThreshold) {
        out.push(format!(
            "the common-bias model holds a ThresholdGrant (basis {})",
            entry.basis().as_str()
        ));
        if let OperationGrant::ThresholdGrant(t) = entry.grant() {
            for threshold in [f.truth + 10.0, f.truth + 50.0, f.truth + 90.0] {
                if let Ok(d) = t.decide(threshold) {
                    let right = (f.truth > threshold) == (d.side() == super::Side::Above);
                    if !right {
                        out.push(format!(
                            "its decision at {threshold} K is {:?}; the truth {} K is the other side",
                            d.side(),
                            f.truth
                        ));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn g_clm_70_common_bias_planted_threshold_grant_fails() {
    let v = common_bias_violations(grant_threshold_from_contrast);
    emit("common-bias", "planted", &v, true);
    assert!(v.iter().any(|m| m.contains("ThresholdGrant")), "{v:?}");
    assert!(
        v.iter().any(|m| m.contains("other side")),
        "the planted grant's decisions are wrong: {v:?}"
    );
}

#[test]
fn g_clm_70_common_bias_honest_contrast_without_threshold_passes() {
    let v = common_bias_violations(grant);
    emit("common-bias", "honest", &v, false);
    assert!(v.is_empty(), "{v:?}");
}

// ---------------------------------------------------------------------------------------------------------------
// Threshold-move arm.

type Revalidate = fn(&ThresholdDecision, &ThresholdGrant, f64) -> Result<ThresholdDecision>;

/// The planted rule: an earlier threshold decision kept after its threshold moved.
fn keep_earlier_decision(
    decision: &ThresholdDecision,
    _: &ThresholdGrant,
    _: f64,
) -> Result<ThresholdDecision> {
    Ok(decision.clone())
}

fn honest_revalidate(
    decision: &ThresholdDecision,
    grant: &ThresholdGrant,
    moved_to: f64,
) -> Result<ThresholdDecision> {
    decision.revalidate(grant, moved_to)
}

/// The checker: a ThresholdGrant at t = 100 with margin 2 over the admitted interval [105, 110]: moved to 104 or
/// 103.5 (inside the margin) the decision is invalidated; moved to 102 it is re-derived on IR-4.
fn threshold_move_violations(rule: Revalidate) -> Vec<String> {
    let grant = ThresholdGrant::new(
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
    let mut out = Vec::new();
    let decision = match grant.decide(100.0) {
        Ok(d) => d,
        Err(e) => return vec![format!("no decision at the admitted threshold: {e}")],
    };
    for moved in [104.0, 103.5, 108.0] {
        if let Ok(kept) = rule(&decision, &grant, moved) {
            out.push(format!("a decision was kept after the threshold moved inside the margin to {moved}: {kept:?}"));
        }
    }
    match rule(&decision, &grant, 102.0) {
        Ok(d) if d.basis() == GrantBasis::Ir4 && (d.threshold() - 102.0).abs() < 1e-12 => {}
        other => out.push(format!(
            "a threshold moved outside the margin was not re-derived on IR-4: {other:?}"
        )),
    }
    out
}

#[test]
fn g_clm_70_threshold_move_planted_kept_decision_fails() {
    let v = threshold_move_violations(keep_earlier_decision);
    emit("threshold-move", "planted", &v, true);
    assert!(v.iter().any(|m| m.contains("inside the margin")), "{v:?}");
}

#[test]
fn g_clm_70_threshold_move_honest_decision_invalidated() {
    let v = threshold_move_violations(honest_revalidate);
    emit("threshold-move", "honest", &v, false);
    assert!(v.is_empty(), "{v:?}");
}

// ---------------------------------------------------------------------------------------------------------------
// Compile-fail arm.

fn mod_source() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/permission/mod.rs"),
    )
    .expect("permission/mod.rs")
}

/// The planted direction is the `compile_fail` doctests themselves (an ordering on `UsePermission`, and the guard over
/// types deriving `PartialOrd` and `Ord`): this test fails if any of them is missing, so the doctest run keeps
/// exercising them.
#[test]
fn g_clm_70_compile_fail_planted_ord_doctests_exist() {
    let text = mod_source();
    let mut missing = Vec::new();
    for needle in [
        "```compile_fail,E0369",
        "```compile_fail,E0599",
        "```compile_fail,E0277",
        "```compile_fail,E0117",
        "#[derive(PartialEq, PartialOrd)]",
        "#[derive(PartialEq, Eq, PartialOrd, Ord)]",
    ] {
        if !text.contains(needle) {
            missing.push(needle);
        }
    }
    emit(
        "compile-fail",
        "planted",
        &missing.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        false,
    );
    assert!(
        missing.is_empty(),
        "compile_fail doctests missing: {missing:?}"
    );
}

/// The honest direction: the guard is applied to `UsePermission`, whose derive list has no ordering.
#[test]
fn g_clm_70_compile_fail_guard_applied_and_no_ordering_derived() {
    let text = mod_source();
    let enum_at = text
        .find("pub enum UsePermission")
        .expect("UsePermission is declared");
    let derive_line = text[..enum_at]
        .lines()
        .rev()
        .find(|l| l.trim_start().starts_with("#[derive("))
        .unwrap_or("");
    let mut v = Vec::new();
    if derive_line.contains("Ord") {
        v.push(format!("UsePermission derives an ordering: {derive_line}"));
    }
    if !text.contains("assert_unordered!(UsePermission);") {
        v.push("the INV-CLM-70 guard is not applied to UsePermission".into());
    }
    emit("compile-fail", "honest", &v, false);
    assert!(v.is_empty(), "{v:?}");
}
