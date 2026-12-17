//! BD-058.06: G-VV-CG1-02, the asymptotic-range rule, both ways (§48.4; PD-04).
//!
//! Planted: PD-04's temperature ladder reported by its global least-squares fit over every level (1.81) is rejected,
//! because the fit reaches into pre-asymptotic levels whose local orders sit far from the qualified order. Honest: the
//! last two local orders 2.00, 2.00 from the three finest levels qualify, every dropped level is recorded, and the
//! claim passes. The naive fs-mms `OrderGate` (|fit − 2| ≤ 0.2 over the whole ladder) accepts PD-04's 1.81: that
//! escape is what this rule closes. Every bound is read from `fchem-gate-tolerances.toml`.
//!
//! Green does NOT re-run the Stefan solver (the ladder is reconstructed from the orders §48.1 publishes) and does NOT
//! show the bound is calibrated wide: the margin is thin (planted 1.34 vs bound 0.2, recorded as `thin-margin`).
//!
//! FW-60.01 detection floor: PD-04's pre-asymptotic deviations from the qualified order (−1.34, −0.78, +0.71) are
//! scaled so the largest is 0.1 to 10 times the bound, and each ladder is audited under a claim that spans every level
//! but reports the qualified order, so only the range residual can fire. The smallest detected magnitude must equal
//! the entry's `detection_floor`. A gate built with an inflated bound (0.5) is swept the same way: its floor sits
//! above the claim's precision, and the floor check refuses it.

mod support;

use fchem_vv::fixtures::{
    PD04_E0, PD04_GLOBAL_FIT_PRINTED, PD04_H0, PD04_RATIO, PD04_T_LOCAL_ORDERS,
    pd04_global_fit_claim, pd04_t_ladder,
};
use fchem_vv::gauntlet::asymptotic::{
    AsymptoticRangeRule, CG1_02_KEY, FitOutcome, Ladder, OrderClaim,
};
use fchem_vv::gauntlet::floor::{FLOOR_FACTORS, FloorSweep};
use fchem_vv::gauntlet::tolerances::{Semantics, ToleranceFile};
use fchem_vv::gauntlet::{AuditVerdict, ChemAudit, GateId, StateView, exceeds};
use fchem_vv::harness::log::{LogLine, b3, json_f64, json_str};
use support::{CASES, Log, Rng, base_seed, case_seed, seed_input};

const TOLERANCES: &str = include_str!("../fchem-gate-tolerances.toml");

struct Entry {
    rule: AsymptoticRangeRule,
    bound: f64,
    enclosure: f64,
    honest: f64,
    planted: f64,
    floor: f64,
}

fn entry() -> Entry {
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let Some(Semantics::Numerical {
        bound,
        error_enclosure,
        honest_residual,
        planted_residual,
        detection_floor,
        ..
    }) = tol.get(&CG1_02_KEY).map(|e| e.semantics.clone())
    else {
        panic!("CG1-02 is a numerical entry");
    };
    let floor = detection_floor
        .expect("CG1-02 records a detection floor (FW-60.01)")
        .magnitude;
    Entry {
        rule: AsymptoticRangeRule::from_tolerances(&tol).expect("rule"),
        bound,
        enclosure: error_enclosure,
        honest: honest_residual,
        planted: planted_residual,
        floor,
    }
}

/// PD-04's ladder with its pre-asymptotic deviations from the asymptotic order scaled so the largest is `magnitude`.
fn scaled_pd04(magnitude: f64) -> Ladder {
    let n = PD04_T_LOCAL_ORDERS.len();
    let q = PD04_T_LOCAL_ORDERS[n - 1];
    let largest = PD04_T_LOCAL_ORDERS[..n - 2]
        .iter()
        .map(|p| (p - q).abs())
        .fold(0.0_f64, f64::max);
    let mut hs = vec![PD04_H0];
    let mut errors = vec![PD04_E0];
    for (i, p) in PD04_T_LOCAL_ORDERS.iter().enumerate() {
        let order = if i < n - 2 {
            q + (p - q) * magnitude / largest
        } else {
            *p
        };
        let (h, e) = (hs[hs.len() - 1], errors[errors.len() - 1]);
        hs.push(h / PD04_RATIO);
        errors.push(e / PD04_RATIO.powf(order));
    }
    Ladder::new(hs, errors).expect("a scaled PD-04 ladder")
}

/// The planted defect at `magnitude`: a claim over every level that reports the qualified order, so only the range
/// residual (against the bound) can fire.
fn range_claim(rule: &AsymptoticRangeRule, magnitude: f64) -> OrderClaim {
    let ladder = scaled_pd04(magnitude);
    let honest = rule
        .honest_claim(&ladder)
        .unwrap_or_else(|| panic!("the scaled ladder at {magnitude} does not qualify"));
    OrderClaim {
        first_level: 0,
        last_level: ladder.len() - 1,
        reported: honest.reported,
        ladder,
    }
}

fn sweep(rule: &AsymptoticRangeRule, bound: f64) -> FloorSweep {
    FloorSweep::run(bound, |m| {
        matches!(
            rule.audit(&StateView::OrderClaim(range_claim(rule, m))),
            AuditVerdict::Fail { .. }
        )
    })
}

fn sweep_json(s: &FloorSweep) -> String {
    format!(
        "[{}]",
        s.points
            .iter()
            .map(|(m, d)| format!("[{},{d}]", json_f64(*m)))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn orders_json(orders: &[f64]) -> String {
    format!(
        "[{}]",
        orders
            .iter()
            .map(|o| json_f64(*o))
            .collect::<Vec<_>>()
            .join(",")
    )
}

#[test]
fn cg1_02_planted_pd04_global_fit_is_rejected() {
    let e = entry();
    let claim = pd04_global_fit_claim();
    assert_eq!(
        format!("{:.2}", claim.reported),
        PD04_GLOBAL_FIT_PRINTED,
        "PD-04's global fit"
    );
    let verdict = e.rule.audit(&StateView::OrderClaim(claim.clone()));
    let AuditVerdict::Fail {
        gate,
        residual,
        bound,
    } = verdict
    else {
        panic!(
            "stage cg1-02/planted: expected FAIL, observed {}",
            verdict.label()
        );
    };
    assert_eq!(gate, GateId::G_VV_CG1_02);
    assert_eq!(bound.to_bits(), e.bound.to_bits());
    // The measured planted residual is the one recorded in the tolerance file.
    assert!(
        !exceeds((residual - e.planted).abs(), e.enclosure),
        "planted residual {residual} vs {}",
        e.planted
    );
    // The naive whole-ladder gate accepts the same ladder at the theoretical order 2: the escape CG1-02 closes.
    let ladder =
        fs_mms::RefinementLadder::new(claim.ladder.hs().to_vec(), claim.ladder.errors().to_vec())
            .expect("fs-mms admits PD-04's ladder");
    let naive = fs_mms::OrderGate {
        theoretical: PD04_T_LOCAL_ORDERS[PD04_T_LOCAL_ORDERS.len() - 1],
    }
    .check("pd04-t", fs_mms::LadderSide::Primal, &ladder);
    assert!(
        naive.is_ok(),
        "the naive gate was expected to accept 1.81: {naive:?}"
    );
    let mut log = Log::new("bd058_06_planted.jsonl");
    log.push(
        LogLine::check("BD-058.06", "cg1-02/planted-pd04-global-fit", log.started)
            .input("tolerances", b3(TOLERANCES.as_bytes()))
            .input("ladder", b3(format!("{:?}", claim.ladder).as_bytes()))
            .extra("verdict", json_str(verdict.label()))
            .extra("local_orders", orders_json(&claim.ladder.local_orders()))
            .extra("reported", json_f64(claim.reported))
            .extra("residual", json_f64(residual))
            .extra("bound", json_f64(bound))
            .extra("naive_fs_mms_gate", json_str("accepts")),
    );
    log.finish();
}

#[test]
fn cg1_02_honest_local_orders_qualify() {
    let e = entry();
    let ladder = pd04_t_ladder();
    let record = e.rule.fitter().fit(&ladder);
    let FitOutcome::Qualified { order, window, .. } = record.outcome else {
        panic!(
            "stage cg1-02/honest: PD-04 did not qualify: {:?}",
            record.outcome
        );
    };
    let n = ladder.len();
    assert_eq!(window, (n - 3, n - 1), "the three finest levels");
    let last_two = &record.local_orders[n - 3..];
    for (got, want) in last_two.iter().zip(&PD04_T_LOCAL_ORDERS[n - 3..]) {
        assert!(
            !exceeds((got - want).abs(), e.enclosure),
            "local order {got} vs {want}"
        );
    }
    assert_eq!(
        record.dropped.len(),
        n - 3,
        "every pre-asymptotic level is recorded"
    );
    for (d, want) in record.dropped.iter().zip(PD04_T_LOCAL_ORDERS) {
        assert!(!exceeds((d.local_order_to_next - want).abs(), e.enclosure));
    }
    let claim = e.rule.honest_claim(&ladder).expect("qualified");
    assert_eq!(claim.reported.to_bits(), order.to_bits());
    let (range, reported, _) = e.rule.residuals(&claim).expect("residuals");
    assert!(
        !exceeds(range, e.honest + e.enclosure),
        "honest residual {range} vs recorded {}",
        e.honest
    );
    assert!(!exceeds(reported, e.enclosure));
    assert_eq!(
        e.rule.audit(&StateView::OrderClaim(claim)),
        AuditVerdict::Pass
    );
    let mut log = Log::new("bd058_06_honest.jsonl");
    log.push(
        LogLine::check("BD-058.06", "cg1-02/honest-local-orders", log.started)
            .input("tolerances", b3(TOLERANCES.as_bytes()))
            .input("ladder", b3(format!("{ladder:?}").as_bytes()))
            .extra("local_orders", orders_json(&record.local_orders))
            .extra("qualified_order", json_f64(order))
            .extra("window", format!("[{},{}]", window.0, window.1))
            .extra(
                "dropped_levels",
                format!(
                    "[{}]",
                    record
                        .dropped
                        .iter()
                        .map(|d| format!(
                            "{{\"level\":{},\"local_order\":{}}}",
                            d.level,
                            json_f64(d.local_order_to_next)
                        ))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            )
            .extra(
                "global_fit_diagnostic",
                json_f64(record.global_fit_diagnostic),
            )
            .extra("honest_residual", json_f64(range)),
    );
    log.finish();
}

#[test]
fn cg1_02_bound_is_the_fs_mms_order_gate_tolerance() {
    let e = entry();
    assert_eq!(e.bound.to_bits(), fs_mms::ORDER_GATE_TOLERANCE.to_bits());
    assert!(!exceeds(e.honest, e.bound) && exceeds(e.planted, e.bound));
}

/// BD-058.05's property rerun on ladders seeded from PD-04's shape: PD-04's three pre-asymptotic orders, a random
/// asymptotic order p in [0.5, 4.0] for the last two, a random ratio and random scales.
#[test]
fn cg1_02_property_rerun_on_pd04_shaped_ladders() {
    let e = entry();
    let mut log = Log::new("bd058_06_property.jsonl");
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let p = rng.unit_range(0.5, 4.0);
        let r = rng.unit_range(1.5, 4.0);
        let mut orders = PD04_T_LOCAL_ORDERS;
        let n_orders = orders.len();
        orders[n_orders - 2] = p;
        orders[n_orders - 1] = p;
        let mut hs = vec![10_f64.powf(rng.unit_range(-2.0, 0.0))];
        let mut es = vec![10_f64.powf(rng.unit_range(-6.0, -1.0))];
        for q in orders {
            let (h, err) = (hs[hs.len() - 1], es[es.len() - 1]);
            hs.push(h / r);
            es.push(err / r.powf(q));
        }
        let ladder = Ladder::new(hs, es).expect("valid ladder");
        let honest = e
            .rule
            .honest_claim(&ladder)
            .unwrap_or_else(|| panic!("stage cg1-02/property/{i}: seed {seed}"));
        assert!(
            !exceeds((honest.reported - p).abs(), e.enclosure),
            "stage cg1-02/property/{i}: seed {seed}"
        );
        assert_eq!(
            e.rule.audit(&StateView::OrderClaim(honest)),
            AuditVerdict::Pass,
            "seed {seed}"
        );
        let last = ladder.len() - 1;
        let planted = fchem_vv::gauntlet::asymptotic::OrderClaim {
            reported: ladder.global_fit(),
            ladder,
            first_level: 0,
            last_level: last,
        };
        let verdict = e.rule.audit(&StateView::OrderClaim(planted));
        assert!(
            matches!(verdict, AuditVerdict::Fail { .. }),
            "stage cg1-02/property/{i}: seed {seed} p {p}: global fit not rejected ({})",
            verdict.label()
        );
        log.push(
            LogLine::check("BD-058.06", format!("cg1-02/property/{i}"), log.started)
                .input("seed", seed_input(seed))
                .extra("p", json_f64(p))
                .extra("ratio", json_f64(r))
                .extra("planted_verdict", json_str(verdict.label())),
        );
    }
    log.finish();
}

#[test]
fn cg1_02_detection_floor_is_the_first_sweep_point_above_the_bound() {
    let e = entry();
    // At full scale the planted magnitude is PD-04's own residual.
    let (range, _, _) = e
        .rule
        .residuals(&range_claim(&e.rule, e.planted))
        .expect("residuals");
    assert!(
        !exceeds((range - e.planted).abs(), e.enclosure),
        "range {range}"
    );
    let s = sweep(&e.rule, e.bound);
    for (m, _) in &s.points {
        let (range, reported, _) = e
            .rule
            .residuals(&range_claim(&e.rule, *m))
            .expect("residuals");
        assert!(
            !exceeds((range - m).abs(), e.enclosure),
            "magnitude {m}: range {range}"
        );
        assert!(
            !exceeds(reported, e.enclosure),
            "magnitude {m}: reported {reported}"
        );
    }
    let floor = s.checked_floor(e.bound).expect("CG1-02's floor");
    assert!(
        !exceeds((floor - e.floor).abs(), e.enclosure),
        "measured floor {floor} vs recorded {}",
        e.floor
    );
    assert_eq!(s.points.len(), FLOOR_FACTORS.len());
    let mut log = Log::new("fw60_01_floor.jsonl");
    log.push(
        LogLine::check("BD-001", "FW-60.01/cg1-02/detection-floor", log.started)
            .input("tolerances", b3(TOLERANCES.as_bytes()))
            .input("generator", b3(include_str!("cg1_02.rs").as_bytes()))
            .extra("bound", json_f64(e.bound))
            .extra("sweep", sweep_json(&s))
            .extra("detection_floor", json_f64(floor))
            .extra("recorded_floor", json_f64(e.floor)),
    );
    log.finish();
}

/// The planted case: the same rule built with an inflated bound (0.5) while the claim still states 0.2. Its floor is
/// coarser than the claim's precision, and the floor check refuses it.
#[test]
fn cg1_02_inflated_bound_reports_a_floor_above_its_claim_and_fails() {
    let e = entry();
    let needle = format!("bound            = {}", e.bound);
    assert!(
        TOLERANCES.contains(&needle),
        "the committed bound line moved"
    );
    let inflated = TOLERANCES
        .replacen(&needle, "bound            = 0.5", 1)
        .lines()
        .filter(|l| !l.starts_with("detection_floor") && !l.starts_with("floor_evidence"))
        .collect::<Vec<_>>()
        .join("\n");
    let tol = ToleranceFile::parse(&inflated).expect("the inflated file parses");
    let rule = AsymptoticRangeRule::from_tolerances(&tol).expect("rule");
    let s = sweep(&rule, e.bound);
    let floor = s
        .floor()
        .expect("the inflated gate still detects something");
    assert!(
        exceeds(floor, e.floor),
        "inflated floor {floor} vs {}",
        e.floor
    );
    let refusal = s
        .checked_floor(e.bound)
        .expect_err("an inflated gate's floor must fail the check");
    assert!(refusal.contains("coarser"), "{refusal}");
    let mut log = Log::new("fw60_01_floor_planted.jsonl");
    log.push(
        LogLine::check("BD-001", "FW-60.01/cg1-02/inflated-bound", log.started)
            .input("tolerances", b3(inflated.as_bytes()))
            .extra("claimed_bound", json_f64(e.bound))
            .extra("sweep", sweep_json(&s))
            .extra("detection_floor", json_f64(floor))
            .extra("verdict", json_str("FAIL")),
    );
    log.finish();
}
