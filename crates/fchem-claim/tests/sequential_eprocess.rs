#![forbid(unsafe_code)]
//! FW-71.10: Anytime-valid sequential E-process Ville type-I error calibration under aggressive
//! optional stopping, pseudoreplication & commitment-forgery rejection, non-negativity domain
//! guard, small-n conformal refusal, and Composition-Matrix `Detect-Calibrate-Bound` resin-lot
//! shift interference test (FW-71.09; A4-7).

use fchem_claim::evidence_bridge::conformal::{
    ClusterResidual, DetectCalibrateBound, ExchangeabilityScope, RegimeMonitorState,
    SelectionPolicyTag, conformal_risk_bound,
};
use fchem_claim::evidence_bridge::eprocess::{AlternativeSide, EProcess};
use fchem_claim::refs::DependenceGroupRef;
use fchem_claim::refusal::RefusalCode;

fn group(id: u64) -> DependenceGroupRef {
    let mut b = [0u8; 32];
    b[..8].copy_from_slice(&id.to_le_bytes());
    DependenceGroupRef::from_full_bytes(b)
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn u01(&mut self) -> f64 {
        (((self.next() >> 11) as f64) + 0.5) * f64::from_bits(0x3CA0_0000_0000_0000)
    }
    fn std_normal(&mut self) -> f64 {
        let u1 = self.u01();
        let u2 = self.u01();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

#[test]
fn ville_optional_stopping_type1_calibration_and_planted_forgeries() {
    // 1. Monte Carlo type-I error calibration under aggressive peeking at EVERY batch up to N=200
    //    at alpha = 0.05 over 2,000 null Bernoulli(p0 = 0.25) trajectories -> false rejections <= 0.05!
    let mut rng = SplitMix64(0x7110_0000_AAAA_0001);
    let p0 = 0.25_f64;
    let alpha = 0.05_f64;
    let trials = 2_000_usize;
    let mut false_rejections = 0_usize;
    for t in 0..trials {
        let mut ep = EProcess::new(t as u64, AlternativeSide::Upper { p0 }).unwrap();
        for step in 0..200_u64 {
            let lam = ep.predictable_lambda(0.5);
            let tok = ep.commit_bet(group((t as u64) * 1000 + step), lam).unwrap();
            let x = if rng.u01() < p0 { 1.0 } else { 0.0 };
            let _ = ep.observe(tok, x).unwrap();
            if ep.rejected_at(alpha) {
                false_rejections += 1;
                break;
            }
        }
    }
    let rate = (false_rejections as f64) / (trials as f64);
    assert!(
        rate <= alpha,
        "Ville's inequality violated: empirical type-I error {rate:.4} > alpha={alpha} ({false_rejections}/{trials})"
    );

    // 2. Planted 1: duplicate DependenceGroupRef -> FCHEM-GYM-PSEUDOREPLICATION
    let mut ep = EProcess::new(99, AlternativeSide::Upper { p0: 0.25 }).unwrap();
    let tok = ep.commit_bet(group(7), 0.5).unwrap();
    let _ = ep.observe(tok, 1.0).unwrap();
    let dup = ep.commit_bet(group(7), 0.5).unwrap_err();
    assert_eq!(dup.code, RefusalCode::Pseudoreplication);

    // 3. Planted 2: stale/mismatched BetCommitment token (from another process or overwritten step) rejected!
    let mut ep_a = EProcess::new(101, AlternativeSide::Upper { p0: 0.25 }).unwrap();
    let mut ep_b = EProcess::new(102, AlternativeSide::Upper { p0: 0.25 }).unwrap();
    let tok_a = ep_a.commit_bet(group(1), 0.4).unwrap();
    let _tok_b = ep_b.commit_bet(group(1), 0.4).unwrap();
    let mismatch = ep_b.observe(tok_a, 1.0).unwrap_err();
    assert_eq!(mismatch.code, RefusalCode::PermissionExceeded);

    // Overwriting commitment before observing invalidates prior token (no post-hoc bet swap!).
    let stale_tok = ep_a.commit_bet(group(2), 0.2).unwrap();
    let _fresh_tok = ep_a.commit_bet(group(2), 0.8).unwrap();
    let swap_err = ep_a.observe(stale_tok, 1.0).unwrap_err();
    assert_eq!(swap_err.code, RefusalCode::PermissionExceeded);

    // 4. Planted 3: lambda_t >= 1/p0 (upper) or lambda_t >= 1/(1-p0) (lower) rejected at commit_bet!
    let mut ep_up = EProcess::new(201, AlternativeSide::Upper { p0: 0.25 }).unwrap();
    assert!(ep_up.commit_bet(group(10), 4.0).is_err(), "lambda == 1/p0 must refuse");
    assert!(ep_up.commit_bet(group(10), 4.5).is_err(), "lambda > 1/p0 must refuse");
    let mut ep_lo = EProcess::new(202, AlternativeSide::Lower { p0: 0.25 }).unwrap();
    assert!(
        ep_lo.commit_bet(group(11), 1.0 / 0.75).is_err(),
        "lambda == 1/(1-p0) must refuse"
    );
}

#[test]
fn conformal_small_n_refusal_selection_policy_and_resin_lot_shift_interference() {
    let scope = ExchangeabilityScope::new(
        "J-B/coating-frame",
        [SelectionPolicyTag::RandomFromFrame],
    )
    .unwrap();

    // 1. Small calibration set n = 10, alpha = 0.05 -> ceil(11 * 0.95) = 11 > 10 -> MUST refuse!
    let small_cal: Vec<ClusterResidual> = (0..10_u64)
        .map(|i| ClusterResidual::new(group(i), 0.1 * (i as f64)).unwrap())
        .collect();
    let small_err = conformal_risk_bound(
        &small_cal,
        0.05,
        &scope,
        "J-B/coating-frame",
        SelectionPolicyTag::RandomFromFrame,
    )
    .unwrap_err();
    assert_eq!(small_err.code, RefusalCode::InsufficientClusters);

    // 2. Uncovered OptimizerSelected policy refuses FCHEM-CLM-SELECTION-NOT-COVERED (NL-71).
    let cal_25: Vec<ClusterResidual> = (0..25_u64)
        .map(|i| ClusterResidual::new(group(100 + i), 0.05 * (i as f64)).unwrap())
        .collect();
    let sel_err = conformal_risk_bound(
        &cal_25,
        0.05,
        &scope,
        "J-B/coating-frame",
        SelectionPolicyTag::OptimizerSelected,
    )
    .unwrap_err();
    assert_eq!(sel_err.code, RefusalCode::SelectionNotCovered);

    // 3. Composition-Matrix Interference Test (A4-7): 200-cluster sequence with abrupt +3-sigma
    //    resin-lot mean shift at t = 100.
    //    (a) Static un-reconciled conformal drops post-shift coverage catastrophically (< 0.50).
    //    (b) DetectCalibrateBound detects shift within <= 15 post-shift clusters, raises
    //        FCHEM-CLM-OUT-OF-REGIME during recalibration, and restores >= 1 - alpha coverage!
    let mut rng = SplitMix64(0x2525_7110_C0DE_9999);
    let alpha_cov = 0.10_f64;
    let alpha_detect = 0.05_f64;
    let init_cal: Vec<ClusterResidual> = (0..60_u64)
        .map(|i| ClusterResidual::new(group(1000 + i), rng.std_normal().abs()).unwrap())
        .collect();
    let static_bound = conformal_risk_bound(
        &init_cal,
        alpha_cov,
        &scope,
        "J-B/coating-frame",
        SelectionPolicyTag::RandomFromFrame,
    )
    .unwrap();
    let mut monitor =
        DetectCalibrateBound::new(&init_cal, alpha_cov, alpha_detect, scope.clone()).unwrap();

    let mut static_post_cov = 0_usize;
    let mut detect_lag: Option<usize> = None;
    let mut recal_refusals = 0_usize;
    let mut post_recal_total = 0_usize;
    let mut post_recal_covered = 0_usize;

    for t in 0..200_usize {
        let residual = if t < 100 {
            rng.std_normal().abs()
        } else {
            // Abrupt +3.5-sigma resin-lot mean shift!
            (3.5 + rng.std_normal()).abs()
        };
        if t >= 100 && residual <= static_bound.quantile() {
            static_post_cov += 1;
        }
        let obs = ClusterResidual::new(group(5000 + t as u64), residual).unwrap();
        match monitor.observe_cluster(obs) {
            Ok(covered) => {
                if t >= 100 && detect_lag.is_some() {
                    post_recal_total += 1;
                    if covered {
                        post_recal_covered += 1;
                    }
                }
            }
            Err(r) => {
                assert_eq!(r.code, RefusalCode::OutOfRegime);
                if t >= 100 {
                    if detect_lag.is_none() {
                        detect_lag = Some(t - 100);
                        assert_eq!(monitor.state(), RegimeMonitorState::Recalibrating);
                        assert_eq!(
                            monitor
                                .current_bound(SelectionPolicyTag::RandomFromFrame)
                                .unwrap_err()
                                .code,
                            RefusalCode::OutOfRegime
                        );
                    }
                    recal_refusals += 1;
                }
            }
        }
    }

    let static_rate = (static_post_cov as f64) / 100.0;
    assert!(
        static_rate < 0.50,
        "baseline static conformal must demonstrate catastrophic coverage drop (< 0.50), got {static_rate:.3}"
    );
    let lag = detect_lag.expect("shift MUST be detected");
    assert!(lag <= 15, "shift detection lag {lag} exceeded <= 15 post-shift clusters");
    assert!(recal_refusals >= 5, "recalibration gate must refuse during < n_min");
    assert!(post_recal_total >= 50);
    let restored_rate = (post_recal_covered as f64) / (post_recal_total as f64);
    assert!(
        restored_rate >= 1.0 - alpha_cov - 0.05,
        "reconciled monitor must restore post-shift coverage near >= 1-alpha, got {restored_rate:.3}"
    );

    // 4. Stationary non-regression: across 2,000 stationary null trajectories, false alarm <= alpha_detect!
    let mut rng_st = SplitMix64(0x9999_5555_1234_ABCD);
    let mut false_alarms = 0_usize;
    let st_trials = 2_000_usize;
    for tr in 0..st_trials {
        let mut ep = EProcess::new(tr as u64, AlternativeSide::Upper { p0: alpha_cov }).unwrap();
        let lam = 0.5 / alpha_cov;
        for step in 0..100_u64 {
            let tok = ep.commit_bet(group((tr as u64) * 500 + step), lam).unwrap();
            let miss = if rng_st.u01() < alpha_cov { 1.0 } else { 0.0 };
            let _ = ep.observe(tok, miss).unwrap();
            if ep.rejected_at(alpha_detect) {
                false_alarms += 1;
                break;
            }
        }
    }
    let fa_rate = (false_alarms as f64) / (st_trials as f64);
    assert!(
        fa_rate <= alpha_detect,
        "stationary false regime-alarm rate {fa_rate:.4} > alpha_detect={alpha_detect}"
    );
}

/// The monitor's threshold comes from a finite calibration set, so its true miss rate is random and exceeds
/// `alpha_cov` about half the time. The promise is over calibration and monitoring together.
#[test]
fn the_shift_monitor_keeps_its_false_alarm_promise_on_small_calibration_sets() {
    let scope =
        ExchangeabilityScope::new("J-B/coating-frame", [SelectionPolicyTag::RandomFromFrame]).unwrap();
    let mut rng = SplitMix64(0x0A1A_2026_1219_0001);
    let (runs, horizon) = (1_000_u64, 300_u64);
    for (n, alpha_cov, alpha_detect) in [(10_u64, 0.10, 0.05), (19, 0.05, 0.05), (10, 0.10, 0.01)] {
        let mut alarms = 0_u64;
        for _ in 0..runs {
            let cal: Vec<ClusterResidual> =
                (0..n).map(|i| ClusterResidual::new(group(i), rng.u01()).unwrap()).collect();
            let mut monitor = DetectCalibrateBound::new(&cal, alpha_cov, alpha_detect, scope.clone()).unwrap();
            assert!(monitor.null_miss_rate() > alpha_cov);
            for step in 0..horizon {
                let obs = ClusterResidual::new(group(1_000 + step), rng.u01()).unwrap();
                if monitor.observe_cluster(obs).is_err() {
                    alarms += 1;
                    break;
                }
            }
        }
        let rate = alarms as f64 / runs as f64;
        assert!(
            rate <= alpha_detect,
            "n={n} alpha_cov={alpha_cov}: false alarms in {rate:.4} of stationary runs, promised at most {alpha_detect}"
        );
    }

    // n = k = 10 has the closed form 1 - (alpha_detect / 2)^(1/10).
    let cal: Vec<ClusterResidual> =
        (0..10).map(|i| ClusterResidual::new(group(i), i as f64).unwrap()).collect();
    let monitor = DetectCalibrateBound::new(&cal, 0.10, 0.05, scope).unwrap();
    let exact = 1.0 - 0.025_f64.powf(0.1);
    assert!((monitor.null_miss_rate() - exact).abs() < 1e-8, "{} vs {exact}", monitor.null_miss_rate());
}

/// Near the largest admissible bet the factor `1 - lambda * p0` is tiny, and the rounding of `1 + x` is large
/// relative to it. `mul_add` rounds the exact factor once, which makes it the reference.
#[test]
fn a_factor_near_zero_is_rounded_down() {
    let mut rng = SplitMix64(0x0F1C_2026_1219_0002);
    let mut naive_inflated = 0_u32;
    for t in 0..2_000_u64 {
        let p0 = 0.01 + 0.98 * rng.u01();
        let lambda = (1.0 / p0) * (1.0 - 1e-8 * (1.0 + rng.u01()));
        let exact = (-lambda).mul_add(p0, 1.0);
        naive_inflated += u32::from(1.0 + lambda * (0.0 - p0) > exact);
        let mut ep = EProcess::new(t, AlternativeSide::Upper { p0 }).unwrap();
        let token = ep.commit_bet(group(t), lambda).unwrap();
        let step = ep.observe(token, 0.0).unwrap();
        assert!(step.factor_e() > 0.0 && step.factor_e() <= exact, "{} > {exact}", step.factor_e());
        assert!(step.log_wealth() <= exact.ln(), "{} > {}", step.log_wealth(), exact.ln());
    }
    assert!(naive_inflated > 100, "the unrounded factor must exceed the exact one somewhere: {naive_inflated}");
}

/// FW-68.04: exercise `EProcess::e_value` and `EProcess::max_e_value` with honest bounds and
/// planted-wrong-output detection (supremum must stay conservative and monotone across losses).
#[test]
fn fw_68_04_e_value_and_max_e_value_track_conservative_supremum_and_refuse_planted_drop() {
    let mut ep = EProcess::new(6804, AlternativeSide::Upper { p0: 0.25 }).unwrap();
    let e0 = ep.e_value();
    let m0 = ep.max_e_value();
    assert!(e0 > 0.0 && e0 <= 1.0, "initial conservative e_value={e0}");
    assert_eq!(e0.to_bits(), m0.to_bits());

    // Step 1: winning observation (X = 1.0) raises both current and supremum E-value.
    let tok1 = ep.commit_bet(group(101), 2.0).unwrap();
    ep.observe(tok1, 1.0).unwrap();
    let e1 = ep.e_value();
    let m1 = ep.max_e_value();
    let exact_e1 = ep.log_wealth().exp();
    assert!(e1 > 2.4 && e1 <= exact_e1, "conservative e1={e1} vs exact={exact_e1}");
    assert_eq!(e1.to_bits(), m1.to_bits());

    // Step 2: losing observation (X = 0.0) lowers current E-value while max_e_value keeps peak.
    let tok2 = ep.commit_bet(group(102), 2.0).unwrap();
    ep.observe(tok2, 0.0).unwrap();
    let e2 = ep.e_value();
    let m2 = ep.max_e_value();
    assert!(e2 < e1, "losing step must lower e_value: e2={e2} vs e1={e1}");
    assert_eq!(m2.to_bits(), m1.to_bits(), "max_e_value must retain historical supremum");
    assert!(m2 > e2, "supremum must strictly exceed post-loss e_value");

    // Planted wrong outputs must fail the invariant check:
    let check_monotone_conservative = |e: f64, m: f64, exact_cur: f64| -> bool {
        e.is_finite() && m.is_finite() && e <= exact_cur && m >= e && m >= m1
    };
    assert!(check_monotone_conservative(e2, m2, ep.log_wealth().exp()));
    // Planted wrong (a): forgetting supremum after loss (reporting m = e2 < m1).
    assert!(!check_monotone_conservative(e2, e2, ep.log_wealth().exp()));
    // Planted wrong (b): inflating e_value above exact exp(log_wealth).
    assert!(!check_monotone_conservative(ep.log_wealth().exp() * 1.001, m2, ep.log_wealth().exp()));
}

#[test]
fn detect_calibrate_bound_refuses_duplicate_clusters_without_wedging_recalibration() {
    let scope =
        ExchangeabilityScope::new("J-B/coating-frame", [SelectionPolicyTag::RandomFromFrame])
            .unwrap();
    let initial_cal: Vec<ClusterResidual> = (10..20_u64)
        .map(|i| ClusterResidual::new(group(i), 0.1 * ((i - 10) as f64)).unwrap())
        .collect();
    let mut monitor = DetectCalibrateBound::new(&initial_cal, 0.10, 0.05, scope).unwrap();

    // 1. Replaying a calibration cluster into active monitoring must refuse pseudoreplication.
    let replay_cal = monitor.observe_cluster(initial_cal[0]).unwrap_err();
    assert_eq!(replay_cal.code, RefusalCode::Pseudoreplication);

    // 2. Drive a clear +10 shift until the monitor enters Recalibrating.
    let mut shift_cluster = None;
    for step in 0..40_u64 {
        let obs = ClusterResidual::new(group(100 + step), 10.0).unwrap();
        if let Err(err) = monitor.observe_cluster(obs) {
            assert_eq!(err.code, RefusalCode::OutOfRegime);
            shift_cluster = Some(obs);
            break;
        }
    }
    let shift_obs = shift_cluster.expect("sustained +10 misses must trigger recalibration");
    assert_eq!(monitor.state(), RegimeMonitorState::Recalibrating);

    // 3. Duplicate clusters offered during Recalibrating must refuse FCHEM-GYM-PSEUDOREPLICATION
    //    and must NOT poison recal_buffer or wedge recovery.
    assert_eq!(
        monitor.observe_cluster(shift_obs).unwrap_err().code,
        RefusalCode::Pseudoreplication
    );
    assert_eq!(
        monitor.observe_cluster(initial_cal[0]).unwrap_err().code,
        RefusalCode::Pseudoreplication
    );

    let first_recal = ClusterResidual::new(group(500), 10.2).unwrap();
    assert_eq!(
        monitor.observe_cluster(first_recal).unwrap_err().code,
        RefusalCode::OutOfRegime
    );
    assert_eq!(
        monitor.observe_cluster(first_recal).unwrap_err().code,
        RefusalCode::Pseudoreplication
    );

    // 4. Supply the remaining 8 distinct post-shift clusters (10 total with shift_obs + first_recal)
    //    and verify recalibration completes cleanly into epoch 2.
    let mut recovered = false;
    for k in 1..=8_u64 {
        let obs = ClusterResidual::new(group(500 + k), 10.0 + 0.1 * (k as f64)).unwrap();
        match monitor.observe_cluster(obs) {
            Ok(_) => {
                recovered = true;
                break;
            }
            Err(err) => assert_eq!(err.code, RefusalCode::OutOfRegime),
        }
    }
    assert!(
        recovered,
        "recalibration must not be wedged by prior duplicate rejections"
    );
    assert_eq!(monitor.state(), RegimeMonitorState::Active);
    assert_eq!(monitor.regime_epoch(), 2);
    assert!(
        monitor
            .current_bound(SelectionPolicyTag::RandomFromFrame)
            .is_ok()
    );

    // 5. Replaying a cluster used in epoch 2's recalibration buffer must also refuse pseudoreplication.
    let replay_recal = monitor.observe_cluster(first_recal).unwrap_err();
    assert_eq!(replay_recal.code, RefusalCode::Pseudoreplication);
}
