#![forbid(unsafe_code)]
//! Comprehensive verification suite for `FW-53.03` (`fchem_oed_probe::eig`):
//! - Analytic 2-Gaussian `N(0, σ²)` vs `N(μ(d), σ²)` asymptotics (`0` at overlap, `ln 2 = 1 bit`
//!   at large separation, exact small-SNR `Δ²/(8σ²)` slope, strict monotonicity in `|μ|/σ`).
//! - Exact information bounds `0 <= EIG(d) <= H(prior) + 1e-9` across 200 randomized checks
//!   (both scalar Gauss–Hermite and vector `p = 3` CRN QMC, plus censored below-LOQ!).
//! - Exact Blackwell noise monotonicity (`σ -> σ / 2` strictly increases `EIG(d)`).
//! - Exact `eig_bits * ln(2) == eig_nats` within `1e-14`.
//! - Discrete pool ranking + Pareto frontier + `fs_voi::finite::evsi` decision value + `NULL-0`/`NULL-1`.
//! - Continuous `fs-bo` design optimization with fixed CRN QMC bank vs `NULL-0`/`NULL-1`.
//! - Greedy submodular `q = 3` batch selection with conditional fantasy updates (beats duplicates!).
//! - Bitwise determinism across equal seeds.
//! - All 3 required planted negatives (+ cost-as-acceptance, baseline leak, & VOI gate refusals):
//!   1. Overlapping models `μ_1(d) == μ_2(d)` -> `FCHEM-GYM-UNOBSERVABLE`.
//!   2. Omitted / disabled `NULL-0`/`NULL-1` -> `FCHEM-GYM-NULL-MISSING`.
//!   3. Huge noise `σ = 100 * |μ_1 - μ_2|` -> `FCHEM-DUR-UNPOWERED-DETECTOR`.

use std::f64::consts::LN_2;

use fchem_oed_probe::eig::{
    BatchConfig, ContinuousBoSpec, CrnQmcBank, DecisionPayoffMatrix, DesignMechanism,
    DiscreteCandidate, NullBaselineConfig, ObservabilityThresholds, VOI_GATE_ADVISORY,
    compute_eig, probabilists_gauss_hermite, require_production_voi_qualification,
    select_continuous_experiment_bo, select_discrete_experiment, select_greedy_batch,
    two_gaussian_small_snr_nats,
};
use fchem_oed_probe::{
    ClaimClass, PROVENANCE_TAG, ParameterPrior, PriorKind, SplitMix64, build_prior_quadrature_grid,
};

#[test]
fn fw53_03_two_gaussian_asymptotics_and_gauss_hermite_exactness() {
    // Check Golub-Welsch probabilists' Gauss-Hermite moments up to Z^6.
    let (z, w) = probabilists_gauss_hermite(24).expect("GH(24)");
    let m0: f64 = w.iter().sum();
    let m2: f64 = z.iter().zip(w.iter()).map(|(&x, &wi)| wi * x * x).sum();
    let m4: f64 = z.iter().zip(w.iter()).map(|(&x, &wi)| wi * x.powi(4)).sum();
    let m6: f64 = z.iter().zip(w.iter()).map(|(&x, &wi)| wi * x.powi(6)).sum();
    assert!((m0 - 1.0).abs() < 1.0e-14);
    assert!((m2 - 1.0).abs() < 1.0e-14);
    assert!((m4 - 3.0).abs() < 1.0e-13);
    assert!((m6 - 15.0).abs() < 1.0e-12);

    let models = vec![
        DesignMechanism::point_mass("M0", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("M1", 0.5, |d| Ok(vec![d[0]])),
    ];
    let bank = CrnQmcBank::new(20261208, 1, 64, 32).expect("bank");
    let sigma = [1.0];
    let snrs = [0.0, 0.01, 0.1, 0.5, 1.0, 2.0, 4.0, 8.0, 14.0];
    let mut prev = -1.0_f64;
    let mut table = Vec::new();
    for &snr in &snrs {
        let ev = compute_eig(&models, &[snr], &sigma, None, &bank).expect("compute_eig");
        assert_eq!(ev.claim_class, ClaimClass::Estimated);
        assert_eq!(ev.provenance, PROVENANCE_TAG);
        assert!(!ev.admitted);
        assert!(!ev.writes_to_chemdb);
        assert_eq!(ev.voi_gate_status, VOI_GATE_ADVISORY);
        assert!((ev.eig_bits * LN_2 - ev.eig_nats).abs() <= 1.0e-14 * (1.0 + ev.eig_nats));
        assert!(ev.eig_nats >= 0.0 && ev.eig_nats <= LN_2 + 1.0e-12);
        if snr > 0.0 {
            assert!(
                ev.eig_nats > prev,
                "EIG must strictly increase in |mu|/sigma: snr={snr} got {} <= {prev}",
                ev.eig_nats
            );
        } else {
            assert!(ev.eig_nats < 1.0e-15, "overlap EIG should be 0, got {}", ev.eig_nats);
        }
        prev = ev.eig_nats;
        table.push(format!(
            "{{\"snr\":{snr},\"eig_nats\":{:.12},\"eig_bits\":{:.12}}}",
            ev.eig_nats, ev.eig_bits
        ));
    }
    // Small-SNR asymptotic: I(M; Y) ~ snr^2 / 8.
    let ev_small = compute_eig(&models, &[0.02], &sigma, None, &bank).unwrap();
    let asym = two_gaussian_small_snr_nats(0.02, 1.0);
    assert!(
        ((ev_small.eig_nats - asym) / asym).abs() < 1.0e-3,
        "small-SNR mismatch: got {}, asym={asym}",
        ev_small.eig_nats
    );
    // Large-SNR limit approaches ln 2 = 0.69314718 nats (1.0 bit).
    let ev_big = compute_eig(&models, &[14.0], &sigma, None, &bank).unwrap();
    assert!((ev_big.eig_nats - LN_2).abs() < 1.0e-9);
    assert!((ev_big.eig_bits - 1.0).abs() < 1.0e-9);

    println!("===FW53_03_ASYMPTOTIC_BEGIN===\n[{}]\n===FW53_03_ASYMPTOTIC_END===", table.join(","));
}

#[test]
fn fw53_03_information_bounds_200_random_and_blackwell_monotonicity() {
    let mut rng = SplitMix64::new(5303_2026);
    let bank1 = CrnQmcBank::new(77, 1, 64, 24).unwrap();
    let bank3 = CrnQmcBank::new(77, 3, 256, 16).unwrap();

    let mut blackwell_checked = 0usize;
    let mut blackwell_min_gain = f64::INFINITY;
    let mut max_unit_err = 0.0_f64;

    // 200 randomized scalar + vector checks covering K = 2, 3, 4 models and nuisance uncertainty.
    for trial in 0..200 {
        let k_cnt = 2 + (trial % 3);
        let is_vec = trial >= 120;
        let obs_dim = if is_vec { 3 } else { 1 };
        let mut raw_w = Vec::with_capacity(k_cnt);
        for _ in 0..k_cnt {
            raw_w.push(0.2 + 2.0 * rng.next_open01());
        }
        let wsum: f64 = raw_w.iter().sum();
        let h_prior: f64 = raw_w
            .iter()
            .map(|&w| {
                let p = w / wsum;
                -p * p.ln()
            })
            .sum();

        let mut models = Vec::with_capacity(k_cnt);
        for (k, &wk) in raw_w.iter().enumerate() {
            let a = (rng.next_open01() - 0.5) * 3.0;
            let b = (rng.next_open01() - 0.5) * 2.5;
            let p_grid = build_prior_quadrature_grid(
                &[ParameterPrior::new(
                    "th",
                    "1",
                    PriorKind::Normal {
                        mean: 0.0,
                        std: 0.25,
                    },
                )],
                5,
            )
            .unwrap();
            let dm = DesignMechanism::from_grid(format!("M{k}"), wk, p_grid, move |th, d| {
                let mut v = Vec::with_capacity(obs_dim);
                for c in 0..obs_dim {
                    let phase = (c as f64) * 0.7;
                    v.push(a + b * (d[0] + phase).sin() + th[0] * (0.4 + 0.2 * (c as f64)));
                }
                Ok(v)
            })
            .unwrap();
            models.push(dm);
        }
        let d_val = vec![rng.next_open01() * 4.0];
        let base_sig = 0.4 + 1.8 * rng.next_open01();
        let sig_hi = vec![base_sig; obs_dim];
        let sig_lo = vec![0.5 * base_sig; obs_dim];
        let bank = if is_vec { &bank3 } else { &bank1 };

        let ev_hi = compute_eig(&models, &d_val, &sig_hi, None, bank).unwrap();
        let ev_lo = compute_eig(&models, &d_val, &sig_lo, None, bank).unwrap();

        assert!(ev_hi.eig_nats >= 0.0 && ev_hi.eig_nats <= h_prior + 1.0e-9);
        assert!(ev_lo.eig_nats >= 0.0 && ev_lo.eig_nats <= h_prior + 1.0e-9);
        let uerr = (ev_hi.eig_bits * LN_2 - ev_hi.eig_nats).abs();
        max_unit_err = max_unit_err.max(uerr);
        assert!(uerr <= 1.0e-14 * (1.0 + ev_hi.eig_nats));

        // Exact Blackwell informativeness monotonicity on scalar exact quadrature
        // when EIG is not already saturated at H(prior).
        if !is_vec && ev_hi.eig_nats < h_prior - 1.0e-4 && ev_hi.max_mean_separation > 1.0e-3 {
            let gain = ev_lo.eig_nats - ev_hi.eig_nats;
            assert!(
                gain > 0.0,
                "trial {trial}: Blackwell violation! eig(sigma/2)={} <= eig(sigma)={}",
                ev_lo.eig_nats,
                ev_hi.eig_nats
            );
            blackwell_min_gain = blackwell_min_gain.min(gain);
            blackwell_checked += 1;
        }
    }
    assert!(blackwell_checked >= 80);

    // Censored below-LOQ check: censoring strictly reduces (or equals) EIG vs uncensored (data processing inequality!).
    let m_cens = vec![
        DesignMechanism::point_mass("M_fast", 0.5, |d| Ok(vec![(-2.0 * d[0]).exp()])),
        DesignMechanism::point_mass("M_slow", 0.5, |d| Ok(vec![(-0.5 * d[0]).exp()])),
    ];
    let ev_unc = compute_eig(&m_cens, &[1.0], &[0.15], None, &bank1).unwrap();
    let ev_cen = compute_eig(&m_cens, &[1.0], &[0.15], Some(0.35), &bank1).unwrap();
    assert!(ev_cen.eig_nats >= 0.0 && ev_cen.eig_nats <= ev_unc.eig_nats + 1.0e-4);

    println!(
        "BOUNDS_BLACKWELL_PASS checks=200 blackwell_checked={blackwell_checked} min_gain_nats={blackwell_min_gain:.3e} max_unit_err={max_unit_err:.2e} unc={:.4} cen={:.4}",
        ev_unc.eig_bits, ev_cen.eig_bits
    );
}

#[test]
fn fw53_03_discrete_fs_voi_continuous_fs_bo_and_q3_batch() {
    // Three competing kinetic decay mechanisms: first-order, second-order, zero-order.
    let grid_k = build_prior_quadrature_grid(
        &[ParameterPrior::new(
            "k",
            "1/s",
            PriorKind::Uniform { low: 0.9, high: 1.1 },
        )],
        5,
    )
    .unwrap();
    let models = vec![
        DesignMechanism::from_grid("M_1st", 1.0 / 3.0, grid_k.clone(), |th, d| {
            Ok(vec![(-th[0] * d[0]).exp()])
        })
        .unwrap(),
        DesignMechanism::from_grid("M_2nd", 1.0 / 3.0, grid_k.clone(), |th, d| {
            Ok(vec![1.0 / (1.0 + th[0] * d[0])])
        })
        .unwrap(),
        DesignMechanism::from_grid("M_0th", 1.0 / 3.0, grid_k, |th, d| {
            Ok(vec![(1.0 - th[0] * d[0]).max(0.0)])
        })
        .unwrap(),
    ];
    let bank = CrnQmcBank::new(999, 1, 64, 24).unwrap();

    // 1. Discrete pool ranking + Pareto frontier + fs_voi::finite::evsi + NULL-0/NULL-1.
    // Models coincide at t=0 (uninformative!), diverge strongly around t=1.2..2.5 s.
    let times = [0.02, 0.1, 0.3, 0.7, 1.2, 1.8, 2.5, 4.0, 8.0];
    let cands: Vec<DiscreteCandidate> = times
        .iter()
        .enumerate()
        .map(|(i, &t)| DiscreteCandidate {
            id: format!("proto_t{i}_{t:.2}s"),
            design: vec![t],
            cost: 1.0 + 0.15 * t,
            obs_sigma: vec![0.04],
            loq: None,
        })
        .collect();
    let payoff = DecisionPayoffMatrix {
        action_labels: vec![
            "remediate_1st".to_owned(),
            "remediate_2nd".to_owned(),
            "remediate_0th".to_owned(),
        ],
        payoff_rows: vec![
            vec![100.0, 20.0, 0.0],
            vec![15.0, 100.0, 10.0],
            vec![0.0, 10.0, 100.0],
        ],
        n_outcome_bins: 48,
    };
    let drep1 = select_discrete_experiment(
        &models,
        &cands,
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        Some(&payoff),
        12345,
    )
    .expect("discrete selection");
    let drep2 = select_discrete_experiment(
        &models,
        &cands,
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        Some(&payoff),
        12345,
    )
    .expect("discrete replay");
    // Bitwise reproducibility across identical seeds.
    assert_eq!(drep1.best_id, drep2.best_id);
    assert_eq!(drep1.best_eig_bits.to_bits(), drep2.best_eig_bits.to_bits());
    assert_eq!(
        drep1.null0_random.eig_bits.to_bits(),
        drep2.null0_random.eig_bits.to_bits()
    );
    assert!(!drep1.null0_random.saw_privileged_outcomes);
    assert!(!drep1.null1_heuristic.saw_privileged_outcomes);
    assert!(drep1.best_eig_bits_per_cost > drep1.null0_random.eig_bits_per_cost);
    assert!(drep1.best_eig_bits > 0.75);
    assert!(drep1.ranked.iter().any(|r| r.pareto_optimal));
    let top_evsi = drep1.ranked[0].finite_evsi.as_ref().expect("fs_voi EVSI");
    assert!(top_evsi.evsi > 20.0 && top_evsi.evsi <= top_evsi.evpi + 1.0e-9);
    assert!(top_evsi.net_value > 0.0);

    // 2. Continuous 2-D fs-bo optimization with fixed CRN bank: (t, T_norm) where peak separation
    //    lies in a localized corner away from the midpoint [0.5, 0.5]!
    let peak_models = vec![
        DesignMechanism::point_mass("M_base", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("M_bump", 0.5, |d| {
            let dt = (d[0] - 0.82) / 0.14;
            let dp = (d[1] - 0.18) / 0.14;
            Ok(vec![4.5 * (-0.5 * (dt * dt + dp * dp)).exp()])
        }),
    ];
    let bo_spec = ContinuousBoSpec {
        bounds: vec![(0.0, 1.0), (0.0, 1.0)],
        n_init: 8,
        n_iters: 12,
        seed: 202603,
        loq: None,
    };
    let crep = select_continuous_experiment_bo(
        &peak_models,
        &bo_spec,
        |_| 1.0,
        |_| vec![0.4],
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
    )
    .expect("continuous fs-bo selection");
    assert!(crep.best_eig.eig_bits > crep.null0_random.eig_bits * 2.0);
    assert!(crep.best_eig.eig_bits > crep.null1_ofat.eig_bits * 2.0);
    assert!(crep.best_eig.eig_bits > 0.75);

    // 3. Greedy submodular q = 3 batch selection with duplicate candidates (under independent
    //    additive noise sigma = 0.10, repeating t = 1.2 + sampling t = 2.8 yields strictly higher
    //    joint EIG than spreading onto low-separation t = 0.4).
    let batch_cands = vec![
        DiscreteCandidate {
            id: "t1.2_copyA".to_owned(),
            design: vec![1.2],
            cost: 1.0,
            obs_sigma: vec![0.10],
            loq: None,
        },
        DiscreteCandidate {
            id: "t1.2_copyB".to_owned(),
            design: vec![1.2],
            cost: 1.0,
            obs_sigma: vec![0.10],
            loq: None,
        },
        DiscreteCandidate {
            id: "t0.4".to_owned(),
            design: vec![0.4],
            cost: 1.0,
            obs_sigma: vec![0.10],
            loq: None,
        },
        DiscreteCandidate {
            id: "t2.8".to_owned(),
            design: vec![2.8],
            cost: 1.0,
            obs_sigma: vec![0.10],
            loq: None,
        },
        DiscreteCandidate {
            id: "t0.05_dead".to_owned(),
            design: vec![0.05],
            cost: 1.0,
            obs_sigma: vec![0.10],
            loq: None,
        },
    ];
    let brep = select_greedy_batch(
        &models,
        &batch_cands,
        BatchConfig {
            q_batch: 3,
            n_fantasies: 48,
            seed: 4242,
        },
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
    )
    .expect("q=3 batch");
    assert_eq!(brep.steps.len(), 3);
    assert!(brep.cumulative_eig_bits > brep.steps[0].marginal_eig_bits);
    assert!(brep.cumulative_eig_bits <= (3.0_f64.ln() / LN_2) + 1.0e-9);
    assert!(brep.cumulative_eig_bits >= brep.null0_random_batch.eig_bits);
    // Diminishing returns: step 2 marginal gain <= step 1 marginal gain.
    assert!(brep.steps[1].marginal_eig_bits <= brep.steps[0].marginal_eig_bits + 1.0e-6);

    println!(
        "SELECT_PASS discrete_best={} ({:.4} bits, bpc={:.4} vs null0={:.4} null1={:.4}, evsi={:.2}) bo_bits={:.4} (vs null0={:.4} ofat={:.4}) batch_q3={:.4} bits {:?}",
        drep1.best_id,
        drep1.best_eig_bits,
        drep1.best_eig_bits_per_cost,
        drep1.null0_random.eig_bits_per_cost,
        drep1.null1_heuristic.eig_bits_per_cost,
        top_evsi.evsi,
        crep.best_eig.eig_bits,
        crep.null0_random.eig_bits,
        crep.null1_ofat.eig_bits,
        brep.cumulative_eig_bits,
        brep.steps.iter().map(|s| s.candidate_id.as_str()).collect::<Vec<_>>(),
    );
}

#[test]
fn affordable_completion_is_reserved_for_the_selector_and_both_baselines() {
    let bank = CrnQmcBank::new(11, 1, 32, 24).unwrap();
    let models = [
        DesignMechanism::point_mass("A", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("B", 0.5, |d| {
            assert_ne!(d[0], 100.0, "cannot belong to any affordable pair");
            Ok(vec![d[0]])
        }),
    ];
    let protocol = |id: &str, cost, signal| DiscreteCandidate {
        id: id.to_owned(),
        cost,
        design: vec![signal],
        obs_sigma: vec![0.1],
        loq: None,
    };
    let pool = [
        protocol("expensive", 3.0, 100.0),
        protocol("b", 2.0, 1.0),
        protocol("c", 2.0, 0.5),
    ];
    let run = |budget| {
        select_greedy_batch(
            &models,
            &pool,
            BatchConfig {
                q_batch: 2,
                n_fantasies: 16,
                seed: 42,
            },
            &bank,
            Some(&NullBaselineConfig {
                cost_budget: Some(budget),
                null0_trials: 2,
                ..Default::default()
            }),
            ObservabilityThresholds::default(),
        )
    };
    let receipt = run(4.0).unwrap();
    assert_eq!(receipt.total_cost, 4.0);
    assert_eq!(receipt.steps.len(), 2);
    assert_ne!(receipt.steps[0].candidate_id, receipt.steps[1].candidate_id);
    for baseline in [&receipt.null0_random_batch, &receipt.null1_heuristic_batch] {
        assert_eq!(baseline.total_cost, 4.0);
        assert_eq!(baseline.selected_ids.len(), 2);
        assert!(!baseline.selected_ids.iter().any(|id| id == "expensive"));
    }
    let under = run(4.0_f64.next_down()).unwrap_err();
    assert_eq!(under.code, "FCHEM-WK-BUDGET");
    assert!(under.what.contains("cheapest q=2"));
    assert_eq!(run(f64::NAN).unwrap_err().code, "FCHEM-IO-SCHEMA-INVALID");
}

#[test]
fn fw53_03_planted_negatives_and_governance_refusals() {
    let bank = CrnQmcBank::new(11, 1, 32, 24).unwrap();
    let cands = vec![
        DiscreteCandidate {
            id: "d1".to_owned(),
            design: vec![1.0],
            cost: 1.0,
            obs_sigma: vec![0.1],
            loq: None,
        },
        DiscreteCandidate {
            id: "d2".to_owned(),
            design: vec![2.0],
            cost: 1.5,
            obs_sigma: vec![0.1],
            loq: None,
        },
    ];

    // Planted negative 1: models overlap everywhere (mu_1(d) == mu_2(d)) -> FCHEM-GYM-UNOBSERVABLE.
    let overlap = vec![
        DesignMechanism::point_mass("M1", 0.5, |d| Ok(vec![2.0 * d[0] + 1.0])),
        DesignMechanism::point_mass("M2", 0.5, |d| Ok(vec![2.0 * d[0] + 1.0])),
    ];
    let e_pn1 = select_discrete_experiment(
        &overlap,
        &cands,
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .expect_err("overlapping models must refuse");
    assert_eq!(e_pn1.code, "FCHEM-GYM-UNOBSERVABLE");
    assert!(e_pn1.what.contains("2 of 2 discrete protocols"));
    let restricted = [
        DesignMechanism::point_mass("M1", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("M2", 0.5, |d| Ok(vec![d[0] - 1.0])),
    ];
    let limit = NullBaselineConfig {
        cost_budget: Some(1.0),
        ..Default::default()
    };
    let limited = select_discrete_experiment(
        &restricted,
        &cands,
        &bank,
        Some(&limit),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .unwrap_err();
    assert_eq!(limited.code, "FCHEM-GYM-UNOBSERVABLE");
    assert!(limited.what.contains("1 of 2 discrete protocols"));
    assert!(!limited.what.contains("entire design space"));
    let unrestricted = select_discrete_experiment(
        &restricted,
        &cands,
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .unwrap();
    assert_eq!(unrestricted.best_id, "d2");
    let tiny_cost = DiscreteCandidate {
        cost: f64::from_bits(1),
        ..cands[1].clone()
    };
    let overflow = select_discrete_experiment(
        &restricted,
        &[tiny_cost],
        &bank,
        Some(&limit),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .unwrap_err();
    assert_eq!(overflow.code, "FCHEM-NUM-NONFINITE");
    let invalid = ObservabilityThresholds {
        zero_signal_eps: f64::NAN,
        ..Default::default()
    };
    let error = select_discrete_experiment(&overlap, &cands, &bank, Some(&limit), invalid, None, 1)
        .unwrap_err();
    assert_eq!(error.code, "FCHEM-IO-SCHEMA-INVALID");
    let continuous = select_continuous_experiment_bo(
        &overlap,
        &ContinuousBoSpec {
            bounds: vec![(0.0, 1.0)],
            n_init: 4,
            n_iters: 1,
            loq: None,
            seed: 17,
        },
        |_| 1.0,
        |_| vec![0.1],
        &bank,
        Some(&limit),
        ObservabilityThresholds::default(),
    )
    .unwrap_err();
    assert_eq!(continuous.code, "FCHEM-GYM-UNOBSERVABLE");
    assert!(continuous.what.contains("continuous search trials"));

    // Planted negative 2: omit NULL-0/NULL-1 config -> FCHEM-GYM-NULL-MISSING.
    let separated = vec![
        DesignMechanism::point_mass("M1", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("M2", 0.5, |d| Ok(vec![d[0]])),
    ];
    let e_pn2a = select_discrete_experiment(
        &separated,
        &cands,
        &bank,
        None,
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .expect_err("missing null config must refuse");
    assert_eq!(e_pn2a.code, "FCHEM-GYM-NULL-MISSING");

    let e_pn2b = select_discrete_experiment(
        &separated,
        &cands,
        &bank,
        Some(&NullBaselineConfig {
            enable_null1_heuristic: false,
            ..NullBaselineConfig::default()
        }),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .expect_err("disabled NULL-1 must refuse");
    assert_eq!(e_pn2b.code, "FCHEM-GYM-NULL-MISSING");

    // Planted negative 3: huge noise sigma = 100 * |mu_1 - mu_2| -> FCHEM-DUR-UNPOWERED-DETECTOR.
    let noisy_cands = vec![DiscreteCandidate {
        id: "d_noisy".to_owned(),
        design: vec![1.0],
        cost: 1.0,
        obs_sigma: vec![100.0],
        loq: None,
    }];
    let e_pn3 = select_discrete_experiment(
        &separated,
        &noisy_cands,
        &bank,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .expect_err("noise-dominated space must refuse");
    assert_eq!(e_pn3.code, "FCHEM-DUR-UNPOWERED-DETECTOR");

    // Governance controls: cost-as-acceptance, baseline leak, pre-G-GYM-08 production dispatch.
    let e_cost = select_discrete_experiment(
        &separated,
        &cands,
        &bank,
        Some(&NullBaselineConfig {
            allow_cost_acceptance: true,
            ..NullBaselineConfig::default()
        }),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .expect_err("cost-as-acceptance must refuse");
    assert_eq!(e_cost.code, "FCHEM-GYM-COST-AS-ACCEPTANCE");

    let e_leak = select_discrete_experiment(
        &separated,
        &cands,
        &bank,
        Some(&NullBaselineConfig {
            privileged_outcome_leak: true,
            ..NullBaselineConfig::default()
        }),
        ObservabilityThresholds::default(),
        None,
        1,
    )
    .expect_err("baseline input leak must refuse");
    assert_eq!(e_leak.code, "FCHEM-GYM-BASELINE-INPUT-LEAK");

    let e_gate = require_production_voi_qualification(false).expect_err("pre-G-GYM-08 must refuse");
    assert_eq!(e_gate.code, "FCHEM-GYM-VOI-GATED");
    assert!(require_production_voi_qualification(true).is_ok());

    println!(
        "FW53_03_PN_PASS pn1={} pn2={} pn3={} cost={} leak={} gate={}",
        e_pn1.code, e_pn2a.code, e_pn3.code, e_cost.code, e_leak.code, e_gate.code
    );
}

#[test]
fn fw53_03_audit_regressions_censored_dpi_skewed_qmc_and_guards() {
    let bank1 = CrnQmcBank::new(9001, 1, 32, 24).unwrap();
    // P0 #1: Censored below-LOQ EIG must stay >= 0 and strictly obey DPI (<= uncensored EIG).
    for &(m1, loq) in &[(0.5, 1.58), (0.2, -0.94), (0.5, -0.96), (1.0, -0.32)] {
        let ms = vec![
            DesignMechanism::point_mass("M0", 0.5, |_| Ok(vec![0.0])),
            DesignMechanism::point_mass("M1", 0.5, move |_| Ok(vec![m1])),
        ];
        let unc = compute_eig(&ms, &[0.0], &[1.0], None, &bank1).unwrap();
        let cen = compute_eig(&ms, &[0.0], &[1.0], Some(loq), &bank1).unwrap();
        assert!(cen.eig_nats >= 0.0, "negative censored EIG at m1={m1}, loq={loq}: {}", cen.eig_nats);
        assert!(
            cen.eig_nats <= unc.eig_nats + 1.0e-11,
            "DPI violated at m1={m1}, loq={loq}: cen={} > unc={}",
            cen.eig_nats,
            unc.eig_nats
        );
    }
    // Non-finite loq must refuse with FCHEM-NUM-NONFINITE.
    let ms_nan = vec![
        DesignMechanism::point_mass("M0", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("M1", 0.5, |_| Ok(vec![1.0])),
    ];
    assert_eq!(
        compute_eig(&ms_nan, &[0.0], &[1.0], Some(f64::NAN), &bank1)
            .unwrap_err()
            .code,
        "FCHEM-NUM-NONFINITE"
    );

    // P0 #3: Skewed-prior CRN QMC must not fail spuriously when single tail draws exceed H(pi).
    let ms_skew = vec![
        DesignMechanism::point_mass("M0", 0.99, |_| Ok(vec![0.0, 0.0])),
        DesignMechanism::point_mass("M1", 0.01, |_| Ok(vec![4.0, 0.0])),
    ];
    for seed in 1..=50u64 {
        let bank2 = CrnQmcBank::new(seed, 2, 64, 16).unwrap();
        let ev = compute_eig(&ms_skew, &[0.0], &[1.0, 1.0], None, &bank2)
            .expect("skewed prior CRN QMC must succeed");
        assert!(ev.eig_nats >= 0.0 && ev.eig_nats <= ev.prior_entropy_nats + 1.0e-12);
    }

    // P1 #4: p >= 2 with scalar loq refuses fail-closed; scalar EVSI respects loq (100% censored -> EVSI == 0).
    let bank2 = CrnQmcBank::new(7, 2, 16, 16).unwrap();
    assert_eq!(
        compute_eig(&ms_skew, &[0.0], &[1.0, 1.0], Some(0.5), &bank2)
            .unwrap_err()
            .code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let ms_cens = vec![
        DesignMechanism::point_mass("M0", 0.5, |_| Ok(vec![0.0])),
        DesignMechanism::point_mass("M1", 0.5, |_| Ok(vec![0.5])),
    ];
    let cands_evsi = vec![
        DiscreteCandidate {
            id: "unc".to_owned(),
            design: vec![0.0],
            cost: 1.0,
            obs_sigma: vec![0.05],
            loq: None,
        },
        DiscreteCandidate {
            id: "all_cens".to_owned(),
            design: vec![0.0],
            cost: 1.0,
            obs_sigma: vec![0.05],
            loq: Some(10.0),
        },
    ];
    let payoff = DecisionPayoffMatrix {
        action_labels: vec!["A0".to_owned(), "A1".to_owned()],
        payoff_rows: vec![vec![10.0, 0.0], vec![0.0, 10.0]],
        n_outcome_bins: 16,
    };
    let drep = select_discrete_experiment(
        &ms_cens,
        &cands_evsi,
        &bank1,
        Some(&NullBaselineConfig::default()),
        ObservabilityThresholds::default(),
        Some(&payoff),
        7,
    )
    .unwrap();
    let cens_row = drep.ranked.iter().find(|c| c.id == "all_cens").unwrap();
    assert!(
        cens_row.finite_evsi.as_ref().unwrap().evsi.abs() < 1.0e-12,
        "100% below-LOQ protocol must have EVSI == 0"
    );

    // P1 #5: select_greedy_batch rejects sigma <= 0; continuous BO rejects dim > 10.
    let bad_cands = vec![DiscreteCandidate {
        id: "bad_sig".to_owned(),
        design: vec![0.0],
        cost: 1.0,
        obs_sigma: vec![-1.0],
        loq: None,
    }];
    assert_eq!(
        select_greedy_batch(
            &ms_cens,
            &bad_cands,
            BatchConfig { q_batch: 1, n_fantasies: 16, seed: 1 },
            &bank1,
            Some(&NullBaselineConfig::default()),
            ObservabilityThresholds::default(),
        )
        .unwrap_err()
        .code,
        "FCHEM-IO-SCHEMA-INVALID"
    );
    let bo_11d = ContinuousBoSpec {
        bounds: vec![(0.0, 1.0); 11],
        n_init: 4,
        n_iters: 1,
        loq: None,
        seed: 1,
    };
    assert_eq!(
        select_continuous_experiment_bo(
            &ms_cens,
            &bo_11d,
            |_| 1.0,
            |_| vec![0.1],
            &bank1,
            Some(&NullBaselineConfig::default()),
            ObservabilityThresholds::default(),
        )
        .unwrap_err()
        .code,
        "FCHEM-WK-BUDGET"
    );
}
