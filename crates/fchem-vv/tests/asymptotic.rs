//! BD-058.05: the asymptotic-range fitter.
//!
//! Green proves: local orders use each pair's actual refinement ratio; dropped pre-asymptotic levels are written to
//! the case record; a ladder whose last two local orders disagree beyond the bound, or with fewer than three levels,
//! is not qualified and the rule never passes it; over seeded ladders with an exact order p and random pre-asymptotic
//! levels prepended, the qualified order is p (within the declared error enclosure), is bit-identical whatever is
//! prepended, and is never the global fit; the global-fit diagnostic agrees with fs-mms's independent `fit_order`.
//! Every tolerance here is read from `fchem-gate-tolerances.toml`. It does NOT prove anything about a solver: the
//! ladders are constructed, not computed (OPEN-VV-02's MMS forcing terms belong to the solver beads).

mod support;

use fchem_vv::gauntlet::asymptotic::{
    AsymptoticRangeFitter, AsymptoticRangeRule, CG1_02_KEY, FEWER_THAN_THREE_LEVELS, FitOutcome,
    LAST_ORDERS_DISAGREE, Ladder, LadderError, OrderClaim,
};
use fchem_vv::gauntlet::tolerances::ToleranceFile;
use fchem_vv::gauntlet::{AuditVerdict, ChemAudit, StateView, exceeds};
use fchem_vv::harness::log::{LogLine, json_f64};
use support::{CASES, Log, Rng, base_seed, case_seed, seed_input};

struct Setup {
    fitter: AsymptoticRangeFitter,
    rule: AsymptoticRangeRule,
    enclosure: f64,
}

fn setup() -> Setup {
    let tol = ToleranceFile::committed().expect("committed tolerances");
    let enclosure = tol
        .get(&CG1_02_KEY)
        .and_then(|e| e.error_enclosure())
        .expect("CG1-02 error enclosure");
    Setup {
        fitter: AsymptoticRangeFitter::from_tolerances(&tol).expect("fitter"),
        rule: AsymptoticRangeRule::from_tolerances(&tol).expect("rule"),
        enclosure,
    }
}

/// A ladder from its finest level up: `orders[i]` is the local order between level i and i+1 (coarsest first), with
/// per-pair ratios. Built finest-first so the finest values do not depend on what is prepended.
fn ladder_from_orders(h_fine: f64, e_fine: f64, orders: &[f64], ratios: &[f64]) -> Ladder {
    let mut hs = vec![h_fine];
    let mut es = vec![e_fine];
    for (p, r) in orders.iter().zip(ratios).rev() {
        let (h, e) = (hs[0], es[0]);
        hs.insert(0, h * r);
        es.insert(0, e * r.powf(*p));
    }
    Ladder::new(hs, es).expect("a constructed ladder is valid")
}

fn close(a: f64, b: f64, enclosure: f64) -> bool {
    !exceeds((a - b).abs(), enclosure)
}

#[test]
fn local_orders_use_each_pairs_actual_ratio() {
    let s = setup();
    let orders = [1.0, 1.5, 2.0, 2.0];
    let ratios = [2.0, 3.0, 1.5, 4.0];
    let ladder = ladder_from_orders(1e-3, 1e-8, &orders, &ratios);
    for (got, want) in ladder.local_orders().iter().zip(orders) {
        assert!(
            close(*got, want, s.enclosure),
            "local order {got} vs {want}"
        );
    }
    for (got, want) in ladder.refinement_ratios().iter().zip(ratios) {
        assert!(close(*got, want, s.enclosure), "ratio {got} vs {want}");
    }
}

#[test]
fn dropped_levels_are_written_to_the_case_record() {
    let s = setup();
    let orders = [0.5, 3.0, 1.0, 2.0, 2.0];
    let ladder = ladder_from_orders(1e-3, 1e-9, &orders, &[2.0; 5]);
    let record = s.fitter.fit(&ladder);
    let FitOutcome::Qualified {
        order,
        window,
        agreement,
    } = record.outcome
    else {
        panic!("expected qualification: {record:?}");
    };
    assert_eq!(window, (3, 5));
    assert!(close(order, 2.0, s.enclosure));
    assert!(close(agreement, 0.0, s.enclosure));
    assert_eq!(record.dropped.len(), 3);
    for (d, (level, p)) in record.dropped.iter().zip(orders.iter().enumerate()) {
        assert_eq!(d.level, level);
        assert_eq!(d.h.to_bits(), ladder.hs()[level].to_bits());
        assert_eq!(d.error.to_bits(), ladder.errors()[level].to_bits());
        assert!(close(d.local_order_to_next, *p, s.enclosure));
    }
    assert_eq!(
        record.global_fit_diagnostic.to_bits(),
        ladder.global_fit().to_bits()
    );
    assert_ne!(order.to_bits(), record.global_fit_diagnostic.to_bits());
}

#[test]
fn disagreeing_or_short_ladders_are_not_qualified_and_never_pass() {
    let s = setup();
    let disagree = ladder_from_orders(1e-3, 1e-9, &[2.0, 1.0, 2.0], &[2.0; 3]);
    let short = ladder_from_orders(1e-3, 1e-9, &[2.0], &[2.0]);
    for (ladder, reason) in [
        (&disagree, LAST_ORDERS_DISAGREE),
        (&short, FEWER_THAN_THREE_LEVELS),
    ] {
        let record = s.fitter.fit(ladder);
        assert_eq!(record.outcome, FitOutcome::NotQualified { reason });
        assert!(record.dropped.is_empty());
        assert_eq!(s.rule.honest_claim(ladder), None);
        let n = ladder.len();
        let claim = OrderClaim {
            ladder: ladder.clone(),
            first_level: 0,
            last_level: n - 1,
            reported: ladder.global_fit(),
        };
        assert_eq!(
            s.rule.audit(&StateView::OrderClaim(claim)),
            AuditVerdict::NotApplicable { reason }
        );
    }
    // A claimed range that is not a range is not applicable either.
    let ok = ladder_from_orders(1e-3, 1e-9, &[2.0, 2.0], &[2.0; 2]);
    let bad = OrderClaim {
        ladder: ok.clone(),
        first_level: 2,
        last_level: 1,
        reported: 2.0,
    };
    assert!(matches!(
        s.rule.audit(&StateView::OrderClaim(bad)),
        AuditVerdict::NotApplicable { .. }
    ));
}

#[test]
fn ladder_admission_refuses_bad_shapes() {
    assert!(matches!(
        Ladder::new(vec![1.0], vec![1.0]),
        Err(LadderError::Shape(_))
    ));
    assert!(matches!(
        Ladder::new(vec![1.0, 0.5], vec![1.0]),
        Err(LadderError::Shape(_))
    ));
    assert_eq!(
        Ladder::new(vec![0.5, 1.0], vec![1.0, 0.5]),
        Err(LadderError::Order)
    );
    assert_eq!(
        Ladder::new(vec![1.0, 1.0], vec![1.0, 0.5]),
        Err(LadderError::Order)
    );
    assert!(matches!(
        Ladder::new(vec![1.0, 0.5], vec![1.0, 0.0]),
        Err(LadderError::Domain(_))
    ));
    assert!(matches!(
        Ladder::new(vec![1.0, 0.5], vec![1.0, f64::NAN]),
        Err(LadderError::Domain(_))
    ));
    assert!(matches!(
        Ladder::new(vec![1.0, -0.5], vec![1.0, 0.5]),
        Err(LadderError::Order | LadderError::Domain(_))
    ));
    assert!(
        AsymptoticRangeFitter::new(0.0).is_err() && AsymptoticRangeFitter::new(f64::NAN).is_err()
    );
}

#[test]
fn prepended_pre_asymptotic_levels_never_change_the_qualified_order() {
    let s = setup();
    let mut log = Log::new("bd058_05_fitter.jsonl");
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let p = rng.unit_range(0.5, 4.0);
        let tail_levels = rng.inclusive(3, 5) as usize;
        let prepended = rng.inclusive(0, 6) as usize;
        let ratio = |rng: &mut Rng| rng.unit_range(1.5, 4.0);
        let h_fine = 10_f64.powf(rng.unit_range(-4.0, -1.0));
        let e_fine = 10_f64.powf(rng.unit_range(-12.0, -4.0));
        let tail_ratios: Vec<f64> = (0..tail_levels - 1).map(|_| ratio(&mut rng)).collect();
        let tail_orders = vec![p; tail_levels - 1];
        let pre_orders: Vec<f64> = (0..prepended).map(|_| rng.unit_range(0.1, 6.0)).collect();
        let pre_ratios: Vec<f64> = (0..prepended).map(|_| ratio(&mut rng)).collect();
        let bare = ladder_from_orders(h_fine, e_fine, &tail_orders, &tail_ratios);
        let orders: Vec<f64> = pre_orders.iter().chain(&tail_orders).copied().collect();
        let ratios: Vec<f64> = pre_ratios.iter().chain(&tail_ratios).copied().collect();
        let full = ladder_from_orders(h_fine, e_fine, &orders, &ratios);
        let (rb, rf) = (s.fitter.fit(&bare), s.fitter.fit(&full));
        let (Some(qb), Some(qf)) = (rb.qualified_order(), rf.qualified_order()) else {
            panic!(
                "stage fitter/{i}: seed {seed} p {p}: not qualified: {:?} / {:?}",
                rb.outcome, rf.outcome
            );
        };
        assert!(
            close(qf, p, s.enclosure),
            "stage fitter/{i}: seed {seed}: expected {p} observed {qf}"
        );
        assert_eq!(
            qf.to_bits(),
            qb.to_bits(),
            "stage fitter/{i}: seed {seed}: prepending changed {qb} to {qf}"
        );
        let n = full.len();
        assert_eq!(
            qf.to_bits(),
            full.lsq_order(n - 3, n - 1).to_bits(),
            "stage fitter/{i}: seed {seed}"
        );
        assert_eq!(rf.dropped.len(), n - 3, "stage fitter/{i}: seed {seed}");
        assert_eq!(
            rf.global_fit_diagnostic.to_bits(),
            full.global_fit().to_bits()
        );
        // The honest claim reports the qualified order, never the global fit, and passes the rule.
        let claim = s.rule.honest_claim(&full).expect("qualified");
        assert_eq!(claim.reported.to_bits(), qf.to_bits());
        assert_eq!(
            s.rule.audit(&StateView::OrderClaim(claim)),
            AuditVerdict::Pass,
            "stage fitter/{i}: seed {seed}"
        );
        let local: Vec<String> = rf.local_orders.iter().map(|o| json_f64(*o)).collect();
        log.push(
            LogLine::check("BD-058.05", format!("fitter/{i}"), log.started)
                .input("seed", seed_input(seed))
                .extra("p", json_f64(p))
                .extra("prepended", prepended.to_string())
                .extra("local_orders", format!("[{}]", local.join(",")))
                .extra("qualified_order", json_f64(qf))
                .extra("dropped_levels", rf.dropped.len().to_string())
                .extra("global_fit_diagnostic", json_f64(rf.global_fit_diagnostic)),
        );
    }
    log.finish();
}

#[test]
fn the_global_fit_diagnostic_agrees_with_the_fs_mms_oracle() {
    let s = setup();
    let base = base_seed();
    for i in 0..CASES {
        let seed = case_seed(base, i);
        let mut rng = Rng::new(seed);
        let levels = rng.inclusive(3, 9) as usize;
        let orders: Vec<f64> = (0..levels - 1).map(|_| rng.unit_range(0.5, 4.0)).collect();
        let ratios: Vec<f64> = (0..levels - 1).map(|_| rng.unit_range(1.5, 4.0)).collect();
        let ladder = ladder_from_orders(1e-3, 1e-9, &orders, &ratios);
        let oracle = fs_mms::fit_order(
            &fs_mms::RefinementLadder::new(ladder.hs().to_vec(), ladder.errors().to_vec())
                .expect("fs-mms admits the ladder"),
        )
        .observed;
        let ours = ladder.global_fit();
        // The oracle uses fs_math's deterministic ln, ours the platform ln: they agree within the enclosure scaled by
        // the ladder's log-span, which is what binary64 rounding of the two logarithms allows.
        let span = (ladder.errors()[0] / ladder.errors()[levels - 1])
            .ln()
            .abs()
            .max(1.0);
        assert!(
            close(ours, oracle, s.enclosure * span),
            "seed {seed}: global fit {ours} vs fs-mms {oracle}"
        );
    }
}
