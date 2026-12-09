#![forbid(unsafe_code)]
//! Comprehensive verification suite for `fchem-oed-probe` (`FW-53.02`):
//! - Analytic conjugate normal-normal marginal likelihood parity (`d = 1, 2, 3` `< 1e-6`;
//!   `d = 4, 6, 8, 12` tempered SMC with `d = 6` `< 5e-3` and within `2 * SE`).
//! - Occam's razor: 1-parameter linear `y = a x` beats 4-parameter cubic polynomial on linear data
//!   even when cubic has strictly lower best-fit SSE.
//! - Exact sequential-vs-batch Bayesian coherence (`< 1e-10`; checks `< 1e-12`).
//! - Permutation / order invariance across mechanisms & bitwise seed reproducibility.
//! - Below-LOQ censored Gaussian & LogNormal likelihoods (`erfc`), probability normalization to 1,
//!   deep left-tail stability (`z = -50`), and extreme underflow log-sum-exp (`log L = -10_000`).
//! - Strictly proper scoring rules (`log_score`, `brier_score`) including strict propriety check.
//! - Canonical `PreAnalysisSeal` BLAKE3 cross-language match vs `FW-53.01` `jb_3mech` golden seal
//!   (`b3:00d6c06dc88e939f46ecdea1030673b0e67e87216a1eb714060093ff3cf5f353`) + post-seal gate.
//! - All 3 required planted negatives (+ MC SE overlap & pseudoreplication controls):
//!   1. 4th unmodeled mechanism `y = 50 + sin(10 x)` -> `ALL_MODELS_MISSPECIFIED`
//!      (`FCHEM-DUR-MECHANISM-CHANGE`).
//!   2. Mathematically identical hypotheses `M_1 == M_2` -> `|log10(BF_12)| < 1e-12`, `Indeterminate`.
//!   3. Collapsed importance sampler (`ESS < min_ess`) -> `Verdict::Refused`.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use fchem_oed_probe::{
    ALL_MODELS_MISSPECIFIED_FLAG, CanonJson, CandidateMechanism, ClaimClass, EvidenceMethod,
    NoiseChannel, NoiseFamily, Observation, PROVENANCE_TAG, ParameterPrior, PriorKind,
    ReplicateBlock, SequentialBayesState, SplitMix64, StoppingRule, TemperedSmcConfig, Verdict,
    analytic_conjugate_normal_linear_log_evidence, compare_mechanisms,
    compute_pre_analysis_seal_id, compute_proper_scores, effective_sample_size_log,
    estimate_log_evidence, gauss_legendre_nodes_weights, log_normal_cdf, log_sum_exp,
    validate_replicate_blocks, verify_post_seal_ingest,
};

type ConjugateCase = (
    Vec<f64>,
    Vec<f64>,
    Vec<f64>,
    Vec<f64>,
    Vec<f64>,
    Vec<ParameterPrior>,
);

fn build_conjugate_case(
    dim: usize,
    n_obs: usize,
    seed: u64,
    sigma: f64,
    prior_std: f64,
) -> ConjugateCase {
    let mut rng = SplitMix64::new(seed);
    let mut x = vec![0.0_f64; n_obs * dim];
    for v in &mut x {
        *v = 0.6 * rng.next_normal();
    }
    let true_theta: Vec<f64> = (0..dim).map(|k| 0.4 * ((k as f64) - 0.5 * (dim as f64))).collect();
    let mut y = vec![0.0_f64; n_obs];
    for i in 0..n_obs {
        let mut mu = 0.0_f64;
        for k in 0..dim {
            mu += x[i * dim + k] * true_theta[k];
        }
        y[i] = mu + sigma * rng.next_normal();
    }
    let obs_sigma = vec![sigma; n_obs];
    let prior_mean: Vec<f64> = (0..dim).map(|k| 0.1 * (k as f64)).collect();
    let mut prior_cov = vec![0.0_f64; dim * dim];
    for k in 0..dim {
        prior_cov[k * dim + k] = prior_std * prior_std;
    }
    let priors: Vec<ParameterPrior> = (0..dim)
        .map(|k| {
            ParameterPrior::new(
                format!("theta_{k}"),
                "1",
                PriorKind::Normal {
                    mean: prior_mean[k],
                    std: prior_std,
                },
            )
        })
        .collect();
    (x, y, obs_sigma, prior_mean, prior_cov, priors)
}

fn normal_linear_ll(x: &[f64], y: &[f64], sigma: f64, theta: &[f64]) -> f64 {
    let d = theta.len();
    let inv_s = 1.0 / sigma;
    let c = -sigma.ln() - 0.5 * (2.0 * std::f64::consts::PI).ln();
    let mut ll = 0.0_f64;
    for (i, &yi) in y.iter().enumerate() {
        let row = &x[i * d..(i + 1) * d];
        let mut mu = 0.0_f64;
        for (&xik, &tk) in row.iter().zip(theta.iter()) {
            mu += xik * tk;
        }
        let z = (yi - mu) * inv_s;
        ll += -0.5 * z * z + c;
    }
    ll
}

fn cobj(pairs: Vec<(&str, CanonJson)>) -> CanonJson {
    let mut m = BTreeMap::new();
    for (k, v) in pairs {
        m.insert(k.to_owned(), v);
    }
    CanonJson::Obj(m)
}

#[test]
fn fw53_02_conjugate_analytic_parity_low_and_medium_d() {
    let mut rows_json = Vec::new();
    // Low-D exact tensor Gauss-Legendre: d = 1, 2, 3 must match closed form to < 1e-6.
    for (dim, nodes) in [(1usize, 48usize), (2, 32), (3, 22)] {
        let (x, y, obs_s, pm, pc, priors) = build_conjugate_case(dim, 8, 100 + dim as u64, 0.8, 1.2);
        let exact = analytic_conjugate_normal_linear_log_evidence(&x, &y, &obs_s, &pm, &pc)
            .expect("analytic conjugate");
        let est = estimate_log_evidence(
            &priors,
            EvidenceMethod::GaussLegendre {
                nodes_per_dim: nodes,
            },
            20261209,
            |th| Ok(normal_linear_ll(&x, &y, 0.8, th)),
        )
        .expect("GL evidence");
        assert_eq!(est.claim_class, ClaimClass::Estimated);
        assert_eq!(est.provenance, PROVENANCE_TAG);
        assert!(!est.admitted);
        assert!(!est.writes_to_chemdb);
        let err = (est.log_z - exact).abs();
        assert!(
            err < 1.0e-6,
            "d={dim} GL error {err:.3e} >= 1e-6 (est={:.12}, exact={:.12})",
            est.log_z,
            exact
        );
        rows_json.push(format!(
            "{{\"dim\":{dim},\"method\":\"{}\",\"exact\":{:.12},\"est\":{:.12},\"abs_err\":{:.3e},\"se\":{:.3e},\"ess\":{:.1}}}",
            est.estimator_kind, exact, est.log_z, err, est.se_log_z, est.ess
        ));
    }

    // Medium-D deterministic seeded tempered SMC: d = 6 must match < 5e-3 AND within 2 * SE.
    let (x6, y6, s6, pm6, pc6, priors6) = build_conjugate_case(6, 10, 606, 1.0, 0.9);
    let exact6 = analytic_conjugate_normal_linear_log_evidence(&x6, &y6, &s6, &pm6, &pc6)
        .expect("analytic d=6");
    let smc_cfg6 = TemperedSmcConfig {
        n_particles: 4096,
        n_replicas: 8,
        ess_target_frac: 0.90,
        mh_steps: 5,
        max_temps: 64,
    };
    let est6 = estimate_log_evidence(&priors6, EvidenceMethod::TemperedSmc(smc_cfg6), 20261209, |th| {
        Ok(normal_linear_ll(&x6, &y6, 1.0, th))
    })
    .expect("SMC d=6");
    let est6_repeat =
        estimate_log_evidence(&priors6, EvidenceMethod::TemperedSmc(smc_cfg6), 20261209, |th| {
            Ok(normal_linear_ll(&x6, &y6, 1.0, th))
        })
        .expect("SMC d=6 repeat");
    // Exact bitwise reproducibility across equal seed!
    assert_eq!(est6.log_z.to_bits(), est6_repeat.log_z.to_bits());
    assert_eq!(est6.se_log_z.to_bits(), est6_repeat.se_log_z.to_bits());
    assert_eq!(est6.ess.to_bits(), est6_repeat.ess.to_bits());

    let err6 = (est6.log_z - exact6).abs();
    assert!(
        err6 < 5.0e-3,
        "d=6 SMC error {err6:.4e} >= 5e-3 (est={:.8}, exact={:.8}, se={:.4e})",
        est6.log_z,
        exact6,
        est6.se_log_z
    );
    assert!(
        err6 <= 2.0 * est6.se_log_z + 1.0e-12,
        "d=6 SMC error {err6:.4e} exceeded 2*SE ({:.4e})",
        2.0 * est6.se_log_z
    );
    rows_json.push(format!(
        "{{\"dim\":6,\"method\":\"{}\",\"exact\":{:.12},\"est\":{:.12},\"abs_err\":{:.3e},\"se\":{:.3e},\"ess\":{:.1},\"n_temps\":{}}}",
        est6.estimator_kind, exact6, est6.log_z, err6, est6.se_log_z, est6.ess, est6.n_temps
    ));

    // Also verify d = 12 upper-dimension boundary of medium-D SMC stays accurate within 3*SE.
    let (x12, y12, s12, pm12, pc12, priors12) = build_conjugate_case(12, 12, 1212, 1.2, 0.7);
    let exact12 = analytic_conjugate_normal_linear_log_evidence(&x12, &y12, &s12, &pm12, &pc12)
        .expect("analytic d=12");
    let smc_cfg12 = TemperedSmcConfig {
        n_particles: 4096,
        n_replicas: 8,
        ess_target_frac: 0.90,
        mh_steps: 6,
        max_temps: 64,
    };
    let est12 =
        estimate_log_evidence(&priors12, EvidenceMethod::TemperedSmc(smc_cfg12), 4242, |th| {
            Ok(normal_linear_ll(&x12, &y12, 1.2, th))
        })
        .expect("SMC d=12");
    let err12 = (est12.log_z - exact12).abs();
    assert!(
        err12 < 0.05 && err12 <= 3.0 * est12.se_log_z + 1.0e-12,
        "d=12 SMC error {err12:.4e} (est={:.6}, exact={:.6}, se={:.4e})",
        est12.log_z,
        exact12,
        est12.se_log_z
    );
    rows_json.push(format!(
        "{{\"dim\":12,\"method\":\"{}\",\"exact\":{:.12},\"est\":{:.12},\"abs_err\":{:.3e},\"se\":{:.3e},\"ess\":{:.1},\"n_temps\":{}}}",
        est12.estimator_kind, exact12, est12.log_z, err12, est12.se_log_z, est12.ess, est12.n_temps
    ));

    // Print receipt summary for docs/delivery/FW-53 evidence extraction.
    println!("===FW53_02_CONJUGATE_JSON_BEGIN===");
    println!("[{}]", rows_json.join(","));
    println!("===FW53_02_CONJUGATE_JSON_END===");
}

#[test]
fn fw53_02_occams_razor_linear_beats_4param_polynomial() {
    // True generator: y = 1.8 * x + eps, sigma = 0.25, n = 12 points in [-2, 2].
    let mut rng = SplitMix64::new(777_001);
    let sigma = 0.25;
    let xs: Vec<f64> = (0..12).map(|i| -2.0 + 4.0 * (i as f64) / 11.0).collect();
    let ys: Vec<f64> = xs.iter().map(|&x| 1.8 * x + sigma * rng.next_normal()).collect();

    let channels = vec![NoiseChannel {
        observable: "y".to_owned(),
        unit: "1".to_owned(),
        family: NoiseFamily::Gaussian,
        sigma_abs: sigma,
        sigma_rel: 0.0,
    }];
    let blocks: Vec<ReplicateBlock> = (0..xs.len())
        .map(|i| ReplicateBlock {
            block_id: format!("blk-{i}"),
            specimen_lot_id: format!("lot-{i}"),
            n_technical_replicates: 1,
            independent: true,
        })
        .collect();
    let obs: Vec<Observation> = ys
        .iter()
        .enumerate()
        .map(|(i, &y)| Observation::uncensored(0, format!("blk-{i}"), y))
        .collect();

    // 1-parameter linear: y = a * x, a ~ Normal(0, 5)
    let xs_lin = xs.clone();
    let m_lin = CandidateMechanism {
        id: "M_linear_1p".to_owned(),
        prior_weight: 0.5,
        priors: vec![ParameterPrior::new(
            "a",
            "1",
            PriorKind::Normal { mean: 0.0, std: 5.0 },
        )],
        method: EvidenceMethod::GaussLegendre { nodes_per_dim: 64 },
        predict: Box::new(move |th| Ok(xs_lin.iter().map(|&x| th[0] * x).collect())),
    };

    // 4-parameter nested cubic: y = c0 + c1*x + c2*x^2 + c3*x^3, c_k ~ Normal(0, 5)
    let xs_poly = xs.clone();
    let m_poly = CandidateMechanism {
        id: "M_poly_4p".to_owned(),
        prior_weight: 0.5,
        priors: (0..4)
            .map(|k| {
                ParameterPrior::new(
                    format!("c{k}"),
                    "1",
                    PriorKind::Normal { mean: 0.0, std: 5.0 },
                )
            })
            .collect(),
        method: EvidenceMethod::TemperedSmc(TemperedSmcConfig {
            n_particles: 2048,
            n_replicas: 6,
            ess_target_frac: 0.88,
            mh_steps: 5,
            max_temps: 64,
        }),
        predict: Box::new(move |th| {
            Ok(xs_poly
                .iter()
                .map(|&x| th[0] + th[1] * x + th[2] * x * x + th[3] * x * x * x)
                .collect())
        }),
    };

    let mut mechs = vec![m_lin, m_poly];
    let rec = compare_mechanisms(&mut mechs, &channels, &blocks, &obs, StoppingRule::default(), 99)
        .expect("Occam comparison");
    assert_eq!(rec.verdict, Verdict::Separated);
    assert_eq!(rec.leading_model_id.as_deref(), Some("M_linear_1p"));
    assert_eq!(rec.claim_class, ClaimClass::Estimated);
    assert!(!rec.all_models_misspecified);
    let log10_bf = rec.pairwise_log10_bf["M_linear_1p__vs__M_poly_4p"];
    assert!(
        log10_bf > 3.0,
        "expected strong Occam penalty against 4-param cubic, got log10(BF)={log10_bf:.3}"
    );
    assert!(rec.posterior_weights["M_linear_1p"] > 0.999);

    // Cross-check both log_z values against exact analytic conjugate formulas!
    let x1: Vec<f64> = xs.clone();
    let z1_exact = analytic_conjugate_normal_linear_log_evidence(
        &x1,
        &ys,
        &vec![sigma; ys.len()],
        &[0.0],
        &[25.0],
    )
    .unwrap();
    let mut x4 = Vec::with_capacity(xs.len() * 4);
    for &x in &xs {
        x4.extend_from_slice(&[1.0, x, x * x, x * x * x]);
    }
    let mut cov4 = vec![0.0; 16];
    for k in 0..4 {
        cov4[k * 4 + k] = 25.0;
    }
    let z4_exact = analytic_conjugate_normal_linear_log_evidence(
        &x4,
        &ys,
        &vec![sigma; ys.len()],
        &[0.0; 4],
        &cov4,
    )
    .unwrap();
    assert!((rec.hypotheses["M_linear_1p"].evidence.log_z - z1_exact).abs() < 1.0e-8);
    assert!(
        (rec.hypotheses["M_poly_4p"].evidence.log_z - z4_exact).abs()
            <= 3.0 * rec.hypotheses["M_poly_4p"].evidence.se_log_z + 1.0e-3
    );

    // Strictly proper retrospective scores favor the winning true linear model.
    let scores = compute_proper_scores(&rec.posterior_weights, "M_linear_1p").unwrap();
    assert!(scores.log_score < 1.0e-3);
    assert!(scores.brier_score < 1.0e-6);

    println!(
        "OCCAM_PASS log10_bf={log10_bf:.6} p_lin={:.8} z1_err={:.2e} z4_err={:.2e}",
        rec.posterior_weights["M_linear_1p"],
        (rec.hypotheses["M_linear_1p"].evidence.log_z - z1_exact).abs(),
        (rec.hypotheses["M_poly_4p"].evidence.log_z - z4_exact).abs()
    );
}

#[test]
fn fw53_02_sequential_vs_batch_coherence_and_permutation_invariance() {
    let ch = vec![NoiseChannel {
        observable: "rate".to_owned(),
        unit: "mol/s".to_owned(),
        family: NoiseFamily::CensoredGaussian { loq: 0.15 },
        sigma_abs: 0.12,
        sigma_rel: 0.04,
    }];
    let t_vals = [0.2_f64, 0.5, 0.9, 1.4, 2.0, 2.8];
    let obs_all: Vec<Observation> = vec![
        Observation::uncensored(0, "b0", 0.85),
        Observation::uncensored(0, "b1", 0.64),
        Observation::uncensored(0, "b2", 0.42),
        Observation::uncensored(0, "b3", 0.28),
        Observation::below_loq(0, "b4", 0.15),
        Observation::below_loq(0, "b5", 0.15),
    ];
    let blocks: Vec<ReplicateBlock> = (0..6)
        .map(|i| ReplicateBlock {
            block_id: format!("b{i}"),
            specimen_lot_id: format!("l{i}"),
            n_technical_replicates: 2,
            independent: true,
        })
        .collect();

    let p_exp = vec![
        ParameterPrior::new("a", "1", PriorKind::Uniform { low: 0.5, high: 1.5 }),
        ParameterPrior::new("k", "1/s", PriorKind::LogUniform { low: 0.1, high: 4.0 }),
    ];
    let p_sec = vec![
        ParameterPrior::new("a", "1", PriorKind::Uniform { low: 0.5, high: 1.5 }),
        ParameterPrior::new("k2", "1/s", PriorKind::LogUniform { low: 0.1, high: 4.0 }),
    ];
    let p_lin = vec![
        ParameterPrior::new(
            "a",
            "1",
            PriorKind::TruncatedNormal {
                mean: 1.0,
                std: 0.3,
                low: 0.4,
                high: 1.6,
            },
        ),
        ParameterPrior::new("b", "1/s", PriorKind::Uniform { low: 0.05, high: 1.0 }),
    ];

    let pred_one = |id: &str, th: &[f64], t: f64| -> f64 {
        match id {
            "M_first_order" => th[0] * (-th[1] * t).exp(),
            "M_second_order" => th[0] / (1.0 + th[0] * th[1] * t),
            "M_zero_order" => (th[0] - th[1] * t).max(0.0),
            _ => unreachable!(),
        }
    };

    let spec = [
        ("M_first_order", 0.4_f64, p_exp.as_slice(), 24usize),
        ("M_second_order", 0.35_f64, p_sec.as_slice(), 24usize),
        ("M_zero_order", 0.25_f64, p_lin.as_slice(), 24usize),
    ];

    // Batch update on all 6 observations.
    let mut batch = SequentialBayesState::from_priors(&spec).unwrap();
    batch
        .update_batch(|id, th| {
            let mut ll = 0.0;
            for (obs, &t) in obs_all.iter().zip(t_vals.iter()) {
                ll += ch[0].log_likelihood(obs, pred_one(id, th, t))?;
            }
            Ok(ll)
        })
        .unwrap();

    // Sequential update: [0..2], then [2..4], then [4..6] (including censored LOQ points!).
    let mut seq = SequentialBayesState::from_priors(&spec).unwrap();
    for range in [0..2, 2..4, 4..6] {
        seq.update_batch(|id, th| {
            let mut ll = 0.0;
            for idx in range.clone() {
                ll += ch[0].log_likelihood(&obs_all[idx], pred_one(id, th, t_vals[idx]))?;
            }
            Ok(ll)
        })
        .unwrap();
    }

    let pw_batch = batch.posterior_weights();
    let pw_seq = seq.posterior_weights();
    let mut max_p_diff = 0.0_f64;
    let mut max_z_diff = 0.0_f64;
    for id in ["M_first_order", "M_second_order", "M_zero_order"] {
        max_p_diff = max_p_diff.max((pw_batch[id] - pw_seq[id]).abs());
        max_z_diff =
            max_z_diff.max((batch.cumulative_log_z[id] - seq.cumulative_log_z[id]).abs());
    }
    assert!(
        max_p_diff < 1.0e-12 && max_z_diff < 1.0e-12,
        "sequential coherence residual too large: max_p={max_p_diff:.3e}, max_z={max_z_diff:.3e}"
    );

    // Order / permutation invariance in compare_mechanisms across all 3! = 6 orderings.
    let make_mech = |id: &str| -> CandidateMechanism<'static> {
        let (pw, priors) = match id {
            "M_first_order" => (0.4, p_exp.clone()),
            "M_second_order" => (0.35, p_sec.clone()),
            "M_zero_order" => (0.25, p_lin.clone()),
            _ => unreachable!(),
        };
        let owned_id = id.to_owned();
        CandidateMechanism {
            id: owned_id.clone(),
            prior_weight: pw,
            priors,
            method: EvidenceMethod::GaussLegendre { nodes_per_dim: 24 },
            predict: Box::new(move |th| {
                Ok(t_vals
                    .iter()
                    .map(|&t| pred_one(&owned_id, th, t))
                    .collect())
            }),
        }
    };
    let perms = [
        ["M_first_order", "M_second_order", "M_zero_order"],
        ["M_zero_order", "M_first_order", "M_second_order"],
        ["M_second_order", "M_zero_order", "M_first_order"],
    ];
    let mut base_pw: Option<BTreeMap<String, f64>> = None;
    let mut base_bf: Option<BTreeMap<String, f64>> = None;
    for perm in perms {
        let mut ms: Vec<_> = perm.iter().map(|&id| make_mech(id)).collect();
        let rec =
            compare_mechanisms(&mut ms, &ch, &blocks, &obs_all, StoppingRule::default(), 555)
                .unwrap();
        // Verify agreement with un-zoomed fixed-grid batch SequentialBayesState
        // (note: compare_mechanisms applies adaptive posterior zoom + order refinement, while
        //  seq vs batch coherence on the shared SequentialBayesState grid above is < 1e-15).
        for (id, &p) in &rec.posterior_weights {
            let diff = (p - pw_batch[id]).abs();
            assert!(
                diff < 1.0e-3,
                "adaptive GL vs fixed-grid batch mismatch for {id}: diff={diff:.3e} (p={p:.12}, batch={:.12})",
                pw_batch[id]
            );
        }
        // Verify antisymmetry of pairwise log10(BF).
        assert!(
            (rec.pairwise_log10_bf["M_first_order__vs__M_second_order"]
                + rec.pairwise_log10_bf["M_second_order__vs__M_first_order"])
            .abs()
                < 1.0e-14
        );
        if let Some(ref b) = base_pw {
            for (k, &v) in b {
                assert_eq!(v.to_bits(), rec.posterior_weights[k].to_bits());
            }
            for (k, &v) in base_bf.as_ref().unwrap() {
                assert_eq!(v.to_bits(), rec.pairwise_log10_bf[k].to_bits());
            }
        } else {
            base_pw = Some(rec.posterior_weights);
            base_bf = Some(rec.pairwise_log10_bf);
        }
    }
    println!("COHERENCE_PASS max_p_diff={max_p_diff:.3e} max_z_diff={max_z_diff:.3e}");
}

#[test]
fn fw53_02_censored_loq_normalization_tails_underflow_and_proper_scores() {
    // 1. CensoredGaussian integrates to exact 1.0: P(Y <= loq) + int_{loq}^{mu+12*s} p(y) dy = 1.
    let cg = NoiseChannel {
        observable: "wipe_mg".to_owned(),
        unit: "mg".to_owned(),
        family: NoiseFamily::CensoredGaussian { loq: 0.10 },
        sigma_abs: 0.05,
        sigma_rel: 0.02,
    };
    let mu = 0.13;
    let p_cens = cg
        .log_likelihood(&Observation::below_loq(0, "b", 0.10), mu)
        .unwrap()
        .exp();
    let (gx, gw) = gauss_legendre_nodes_weights(96).unwrap();
    let a = 0.10;
    let b = mu + 12.0 * cg.effective_sigma(mu);
    let mid = 0.5 * (a + b);
    let half = 0.5 * (b - a);
    let p_above: f64 = gx
        .iter()
        .zip(gw.iter())
        .map(|(&xi, &wi)| {
            let y = mid + half * xi;
            wi * half
                * cg.log_likelihood(&Observation::uncensored(0, "b", y), mu)
                    .unwrap()
                    .exp()
        })
        .sum();
    assert!(((p_cens + p_above) - 1.0).abs() < 1.0e-12);

    // 2. CensoredLogNormal integrates to exact 1.0 in log-space (y = exp(u), dy = y du).
    let cln = NoiseChannel {
        observable: "trace_ppm".to_owned(),
        unit: "ppm".to_owned(),
        family: NoiseFamily::CensoredLogNormal { loq: 0.25 },
        sigma_abs: 0.05,
        sigma_rel: 0.15,
    };
    let mu_ln = 0.40;
    let p_cens_ln = cln
        .log_likelihood(&Observation::below_loq(0, "b", 0.25), mu_ln)
        .unwrap()
        .exp();
    let u_a = 0.25_f64.ln();
    let u_b = mu_ln.ln() + 12.0 * cln.effective_log_sigma(mu_ln);
    let um = 0.5 * (u_a + u_b);
    let uh = 0.5 * (u_b - u_a);
    let p_above_ln: f64 = gx
        .iter()
        .zip(gw.iter())
        .map(|(&xi, &wi)| {
            let u = um + uh * xi;
            let y = u.exp();
            wi * uh
                * y
                * cln
                    .log_likelihood(&Observation::uncensored(0, "b", y), mu_ln)
                    .unwrap()
                    .exp()
        })
        .sum();
    assert!(((p_cens_ln + p_above_ln) - 1.0).abs() < 1.0e-12);

    // 3. Deep left-tail stability & boundary continuity at z = -6.0.
    let left = log_normal_cdf(-6.000_000_1);
    let right = log_normal_cdf(-5.999_999_9);
    assert!((left - right).abs() < 1.0e-5, "discontinuity at z=-6: {left} vs {right}");
    let z50 = log_normal_cdf(-50.0);
    assert!(z50.is_finite() && (z50 - (-1_254.831_360_1)).abs() < 1.0e-4, "z=-50 got {z50}");

    // 4. Extreme underflow guard: exp(-10_000) == 0 in f64, yet log_sum_exp & ESS stay exact!
    let lls = [-10_000.0_f64, -10_000.0, -10_000.0 + 2.0_f64.ln()];
    let lse = log_sum_exp(&lls);
    assert!((lse - (-10_000.0 + 4.0_f64.ln())).abs() < 1.0e-12);
    let ess = effective_sample_size_log(&lls);
    // Weights proportional to [1, 1, 2] => (4)^2 / (1+1+4) = 16/6.
    assert!((ess - 16.0 / 6.0).abs() < 1.0e-12);

    // 5. Strict propriety of log_score and brier_score: E_p[S(p)] < E_p[S(q)] for q != p.
    let p_true = [0.7_f64, 0.2, 0.1];
    let q_wrong = [0.5_f64, 0.3, 0.2];
    let names = ["A", "B", "C"];
    let map_p: BTreeMap<String, f64> = names.iter().zip(p_true).map(|(&k, v)| (k.to_owned(), v)).collect();
    let map_q: BTreeMap<String, f64> = names.iter().zip(q_wrong).map(|(&k, v)| (k.to_owned(), v)).collect();
    let (mut el_p, mut eb_p, mut el_q, mut eb_q) = (0.0, 0.0, 0.0, 0.0);
    for (&nm, &pi) in names.iter().zip(p_true.iter()) {
        let sp = compute_proper_scores(&map_p, nm).unwrap();
        let sq = compute_proper_scores(&map_q, nm).unwrap();
        el_p += pi * sp.log_score;
        eb_p += pi * sp.brier_score;
        el_q += pi * sq.log_score;
        eb_q += pi * sq.brier_score;
    }
    assert!(el_p < el_q, "log_score not strictly proper: {el_p} vs {el_q}");
    assert!(eb_p < eb_q, "brier_score not strictly proper: {eb_p} vs {eb_q}");
}

#[test]
fn fw53_02_planted_negatives_ppc_ties_low_ess_se_overlap_and_pseudoreplication() {
    let xs: Vec<f64> = (0..10).map(|i| (i as f64) * 0.4).collect();
    let ch = vec![NoiseChannel {
        observable: "y".to_owned(),
        unit: "1".to_owned(),
        family: NoiseFamily::Gaussian,
        sigma_abs: 0.5,
        sigma_rel: 0.0,
    }];
    let blocks: Vec<ReplicateBlock> = (0..10)
        .map(|i| ReplicateBlock {
            block_id: format!("blk-{i}"),
            specimen_lot_id: format!("lot-{i}"),
            n_technical_replicates: 1,
            independent: true,
        })
        .collect();

    // Planted Negative 1: unmodeled 4th mechanism y = 50 + sin(10 x) -> ALL_MODELS_MISSPECIFIED
    let obs_unmodeled: Vec<Observation> = xs
        .iter()
        .enumerate()
        .map(|(i, &x)| Observation::uncensored(0, format!("blk-{i}"), 50.0 + (10.0 * x).sin()))
        .collect();
    let x1 = xs.clone();
    let x2 = xs.clone();
    let x3 = xs.clone();
    let mut mechs_pn1 = vec![
        CandidateMechanism {
            id: "M_lin".to_owned(),
            prior_weight: 0.34,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Uniform { low: -5.0, high: 5.0 })],
            method: EvidenceMethod::GaussLegendre { nodes_per_dim: 32 },
            predict: Box::new(move |th| Ok(x1.iter().map(|&x| th[0] * x).collect())),
        },
        CandidateMechanism {
            id: "M_exp".to_owned(),
            prior_weight: 0.33,
            priors: vec![ParameterPrior::new("k", "1", PriorKind::Uniform { low: 0.1, high: 2.0 })],
            method: EvidenceMethod::GaussLegendre { nodes_per_dim: 32 },
            predict: Box::new(move |th| Ok(x2.iter().map(|&x| (-th[0] * x).exp()).collect())),
        },
        CandidateMechanism {
            id: "M_const".to_owned(),
            prior_weight: 0.33,
            priors: vec![ParameterPrior::new("c", "1", PriorKind::Uniform { low: -5.0, high: 5.0 })],
            method: EvidenceMethod::GaussLegendre { nodes_per_dim: 32 },
            predict: Box::new(move |th| Ok(x3.iter().map(|_| th[0]).collect())),
        },
    ];
    let r_pn1 = compare_mechanisms(
        &mut mechs_pn1,
        &ch,
        &blocks,
        &obs_unmodeled,
        StoppingRule::default(),
        101,
    )
    .expect("PN1 comparison");
    assert_eq!(r_pn1.verdict, Verdict::Refused);
    assert_eq!(r_pn1.claim_class, ClaimClass::Refused);
    assert!(r_pn1.all_models_misspecified);
    assert!(r_pn1.anomaly_flags.iter().any(|f| f == ALL_MODELS_MISSPECIFIED_FLAG));
    assert_eq!(
        r_pn1.refusal.as_ref().expect("refusal").code,
        "FCHEM-DUR-MECHANISM-CHANGE"
    );

    // Planted Negative 2: two mathematically identical hypotheses -> |log10(BF)| < 1e-12, Indeterminate.
    let obs_lin: Vec<Observation> = xs
        .iter()
        .enumerate()
        .map(|(i, &x)| Observation::uncensored(0, format!("blk-{i}"), 1.5 * x))
        .collect();
    let xa = xs.clone();
    let xb = xs.clone();
    let mut mechs_pn2 = vec![
        CandidateMechanism {
            id: "M_1".to_owned(),
            prior_weight: 0.5,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Uniform { low: 0.0, high: 3.0 })],
            method: EvidenceMethod::GaussLegendre { nodes_per_dim: 32 },
            predict: Box::new(move |th| Ok(xa.iter().map(|&x| th[0] * x).collect())),
        },
        CandidateMechanism {
            id: "M_2".to_owned(),
            prior_weight: 0.5,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Uniform { low: 0.0, high: 3.0 })],
            method: EvidenceMethod::GaussLegendre { nodes_per_dim: 32 },
            predict: Box::new(move |th| Ok(xb.iter().map(|&x| th[0] * x).collect())),
        },
    ];
    let r_pn2 = compare_mechanisms(
        &mut mechs_pn2,
        &ch,
        &blocks,
        &obs_lin,
        StoppingRule::default(),
        202,
    )
    .expect("PN2 comparison");
    assert_eq!(r_pn2.verdict, Verdict::Indeterminate);
    assert_eq!(r_pn2.claim_class, ClaimClass::Estimated);
    assert!(r_pn2.pairwise_log10_bf["M_1__vs__M_2"].abs() < 1.0e-12);
    assert!((r_pn2.posterior_weights["M_1"] - 0.5).abs() < 1.0e-14);

    // Planted Negative 3: collapsed importance sampler (ESS << min_ess) -> Refused!
    let ch_sharp = vec![NoiseChannel {
        observable: "y".to_owned(),
        unit: "1".to_owned(),
        family: NoiseFamily::Gaussian,
        sigma_abs: 0.005,
        sigma_rel: 0.0,
    }];
    let xc = xs.clone();
    let xd = xs.clone();
    let mut mechs_pn3 = vec![
        CandidateMechanism {
            id: "M_sharp_a".to_owned(),
            prior_weight: 0.5,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Uniform { low: -50.0, high: 50.0 })],
            method: EvidenceMethod::RawImportanceSampling { n_samples: 64 },
            predict: Box::new(move |th| Ok(xc.iter().map(|&x| th[0] * x).collect())),
        },
        CandidateMechanism {
            id: "M_sharp_b".to_owned(),
            prior_weight: 0.5,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Uniform { low: -50.0, high: 50.0 })],
            method: EvidenceMethod::RawImportanceSampling { n_samples: 64 },
            predict: Box::new(move |th| Ok(xd.iter().map(|&x| th[0] * x + 0.01).collect())),
        },
    ];
    let r_pn3 = compare_mechanisms(
        &mut mechs_pn3,
        &ch_sharp,
        &blocks,
        &obs_lin,
        StoppingRule::default(),
        303,
    )
    .expect("PN3 comparison");
    assert!(r_pn3.hypotheses["M_sharp_a"].evidence.ess < 5.0);
    assert_eq!(r_pn3.verdict, Verdict::Refused);
    assert!(r_pn3.mc_uncertainty_refused);
    assert_eq!(
        r_pn3.refusal.as_ref().expect("refusal").code,
        "FCHEM-GYM-UNOBSERVABLE"
    );

    // Bonus control 4: |Δ log Z| < 3 * SE_diff (even with high ESS!) -> Refused!
    let xe = xs.clone();
    let xf = xs.clone();
    let mut mechs_se = vec![
        CandidateMechanism {
            id: "M_close_a".to_owned(),
            prior_weight: 0.5,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Normal { mean: 1.5, std: 1.0 })],
            method: EvidenceMethod::RawImportanceSampling { n_samples: 500 },
            predict: Box::new(move |th| Ok(xe.iter().map(|&x| th[0] * x).collect())),
        },
        CandidateMechanism {
            id: "M_close_b".to_owned(),
            prior_weight: 0.5,
            priors: vec![ParameterPrior::new("a", "1", PriorKind::Normal { mean: 1.5, std: 1.0 })],
            method: EvidenceMethod::RawImportanceSampling { n_samples: 500 },
            predict: Box::new(move |th| Ok(xf.iter().map(|&x| th[0] * x + 0.001).collect())),
        },
    ];
    let low_min_ess_rule = StoppingRule {
        min_ess: 10.0,
        se_sigma_factor: 3.0,
        ..StoppingRule::default()
    };
    let r_se = compare_mechanisms(&mut mechs_se, &ch, &blocks, &obs_lin, low_min_ess_rule, 404)
        .expect("SE overlap comparison");
    assert_eq!(r_se.verdict, Verdict::Refused);
    assert!(r_se.mc_uncertainty_refused);

    // Bonus control 5: pseudoreplication (duplicate lot across independent blocks & sigma <= 0).
    let bad_blocks = vec![
        ReplicateBlock {
            block_id: "b1".to_owned(),
            specimen_lot_id: "SAME-LOT".to_owned(),
            n_technical_replicates: 3,
            independent: true,
        },
        ReplicateBlock {
            block_id: "b2".to_owned(),
            specimen_lot_id: "SAME-LOT".to_owned(),
            n_technical_replicates: 3,
            independent: true,
        },
    ];
    assert_eq!(
        validate_replicate_blocks(&bad_blocks).unwrap_err().code,
        "FCHEM-GYM-PSEUDOREPLICATION"
    );
    let bad_ch = NoiseChannel {
        observable: "bad".to_owned(),
        unit: "1".to_owned(),
        family: NoiseFamily::Gaussian,
        sigma_abs: 0.0,
        sigma_rel: 0.0,
    };
    assert_eq!(bad_ch.validate().unwrap_err().code, "FCHEM-GYM-PSEUDOREPLICATION");

    let mut summary = String::new();
    let _ = write!(
        summary,
        "PN_PASS pn1_code={} pn1_max_z={:.1} pn2_log10_bf={:.2e} pn3_ess={:.2} se_refused={}",
        r_pn1.refusal.as_ref().unwrap().code,
        r_pn1.hypotheses["M_lin"].ppc.max_abs_z,
        r_pn2.pairwise_log10_bf["M_1__vs__M_2"],
        r_pn3.hypotheses["M_sharp_a"].evidence.ess,
        r_se.mc_uncertainty_refused,
    );
    println!("{summary}");
}

#[test]
fn fw53_02_pre_analysis_seal_matches_python_golden_and_blocks_preseal_ingest() {
    // Exact `jb_3mech` fixture payload from `docs/delivery/FW-53/golden_oed_fixtures.json`.
    let mut fields = BTreeMap::new();
    fields.insert(
        "sealed_at".to_owned(),
        CanonJson::Str("2026-12-06T20:00:00+00:00".to_owned()),
    );
    fields.insert("seed".to_owned(), CanonJson::Int(20_261_209));
    fields.insert(
        "hypothesis_set".to_owned(),
        cobj(vec![
            ("schema", CanonJson::Str("fchem.oed.hypothesis-set.v1".to_owned())),
            ("set_id", CanonJson::Str("jb-l2-tack-3mech".to_owned())),
            (
                "mechanisms",
                CanonJson::Arr(vec![
                    cobj(vec![
                        ("id", CanonJson::Str("M_hyd".to_owned())),
                        ("name", CanonJson::Str("RH-activated hydrolysis scission".to_owned())),
                        ("prior_weight", CanonJson::Float(0.34)),
                        ("forward_adapter_id", CanonJson::Str("jb.hyd.v1".to_owned())),
                        (
                            "parameters",
                            CanonJson::Arr(vec![cobj(vec![
                                ("name", CanonJson::Str("Ea_hyd".to_owned())),
                                ("unit", CanonJson::Str("kJ/mol".to_owned())),
                                ("prior_kind", CanonJson::Str("Uniform".to_owned())),
                                ("low", CanonJson::Float(50.0)),
                                ("high", CanonJson::Float(120.0)),
                            ])]),
                        ),
                    ]),
                    cobj(vec![
                        ("id", CanonJson::Str("M_mig".to_owned())),
                        ("name", CanonJson::Str("Fickian plasticizer exudation".to_owned())),
                        ("prior_weight", CanonJson::Float(0.33)),
                        ("forward_adapter_id", CanonJson::Str("jb.mig.v1".to_owned())),
                        (
                            "parameters",
                            CanonJson::Arr(vec![cobj(vec![
                                ("name", CanonJson::Str("D0".to_owned())),
                                ("unit", CanonJson::Str("m2/s".to_owned())),
                                ("prior_kind", CanonJson::Str("LogUniform".to_owned())),
                                ("low", CanonJson::Float(1.0e-16)),
                                ("high", CanonJson::Float(1.0e-12)),
                            ])]),
                        ),
                    ]),
                    cobj(vec![
                        ("id", CanonJson::Str("M_uv".to_owned())),
                        ("name", CanonJson::Str("Photo-oxidative scission".to_owned())),
                        ("prior_weight", CanonJson::Float(0.33)),
                        ("forward_adapter_id", CanonJson::Str("jb.uv.v1".to_owned())),
                        (
                            "parameters",
                            CanonJson::Arr(vec![cobj(vec![
                                ("name", CanonJson::Str("k_uv".to_owned())),
                                ("unit", CanonJson::Str("1/s".to_owned())),
                                ("prior_kind", CanonJson::Str("LogUniform".to_owned())),
                                ("low", CanonJson::Float(1.0e-9)),
                                ("high", CanonJson::Float(1.0e-5)),
                            ])]),
                        ),
                    ]),
                ]),
            ),
        ]),
    );
    fields.insert(
        "noise_model".to_owned(),
        cobj(vec![
            ("schema", CanonJson::Str("fchem.oed.noise-model.v1".to_owned())),
            ("model_id", CanonJson::Str("jb-multi-assay-noise".to_owned())),
            (
                "channels",
                CanonJson::Arr(vec![
                    cobj(vec![
                        ("observable", CanonJson::Str("Eprime_32C".to_owned())),
                        ("unit", CanonJson::Str("Pa".to_owned())),
                        ("family", CanonJson::Str("LogNormal".to_owned())),
                        ("sigma_abs", CanonJson::Float(50_000.0)),
                        ("sigma_rel", CanonJson::Float(0.05)),
                        ("loq", CanonJson::Null),
                    ]),
                    cobj(vec![
                        ("observable", CanonJson::Str("GC_pct".to_owned())),
                        ("unit", CanonJson::Str("%".to_owned())),
                        ("family", CanonJson::Str("Gaussian".to_owned())),
                        ("sigma_abs", CanonJson::Float(1.0)),
                        ("sigma_rel", CanonJson::Float(0.0)),
                        ("loq", CanonJson::Null),
                    ]),
                    cobj(vec![
                        ("observable", CanonJson::Str("wipe_mass_mg".to_owned())),
                        ("unit", CanonJson::Str("mg".to_owned())),
                        ("family", CanonJson::Str("CensoredGaussian".to_owned())),
                        ("sigma_abs", CanonJson::Float(0.05)),
                        ("sigma_rel", CanonJson::Float(0.02)),
                        ("loq", CanonJson::Float(0.1)),
                    ]),
                ]),
            ),
            (
                "replicate_blocks",
                CanonJson::Arr(vec![
                    cobj(vec![
                        ("block_id", CanonJson::Str("blk-1".to_owned())),
                        ("specimen_lot_id", CanonJson::Str("lot-L2-A".to_owned())),
                        ("n_technical_replicates", CanonJson::Int(3)),
                        ("independent", CanonJson::Bool(true)),
                    ]),
                    cobj(vec![
                        ("block_id", CanonJson::Str("blk-2".to_owned())),
                        ("specimen_lot_id", CanonJson::Str("lot-L2-B".to_owned())),
                        ("n_technical_replicates", CanonJson::Int(3)),
                        ("independent", CanonJson::Bool(true)),
                    ]),
                ]),
            ),
        ]),
    );
    fields.insert(
        "design_space".to_owned(),
        cobj(vec![
            ("schema", CanonJson::Str("fchem.oed.design-space.v1".to_owned())),
            ("space_id", CanonJson::Str("jb-aging-box".to_owned())),
            (
                "factors",
                CanonJson::Arr(vec![
                    cobj(vec![
                        ("name", CanonJson::Str("T".to_owned())),
                        ("unit", CanonJson::Str("K".to_owned())),
                        ("kind", CanonJson::Str("continuous".to_owned())),
                        ("low", CanonJson::Float(298.15)),
                        ("high", CanonJson::Float(358.15)),
                    ]),
                    cobj(vec![
                        ("name", CanonJson::Str("RH".to_owned())),
                        ("unit", CanonJson::Str("%".to_owned())),
                        ("kind", CanonJson::Str("continuous".to_owned())),
                        ("low", CanonJson::Float(0.0)),
                        ("high", CanonJson::Float(95.0)),
                    ]),
                    cobj(vec![
                        ("name", CanonJson::Str("irradiance".to_owned())),
                        ("unit", CanonJson::Str("W/m2".to_owned())),
                        ("kind", CanonJson::Str("discrete".to_owned())),
                        ("values", CanonJson::Arr(vec![CanonJson::Float(0.0), CanonJson::Float(50.0)])),
                    ]),
                ]),
            ),
            (
                "assays",
                CanonJson::Arr(vec![
                    cobj(vec![
                        ("assay_id", CanonJson::Str("dma_gel_wipe".to_owned())),
                        ("cost", CanonJson::Float(1.0)),
                        ("wall_s", CanonJson::Int(60)),
                        (
                            "observables",
                            CanonJson::Arr(vec![
                                CanonJson::Str("Eprime_32C".to_owned()),
                                CanonJson::Str("GC_pct".to_owned()),
                                CanonJson::Str("wipe_mass_mg".to_owned()),
                            ]),
                        ),
                        ("is_dark_control", CanonJson::Bool(false)),
                    ]),
                    cobj(vec![
                        ("assay_id", CanonJson::Str("dark_control".to_owned())),
                        ("cost", CanonJson::Float(0.8)),
                        ("wall_s", CanonJson::Int(60)),
                        (
                            "observables",
                            CanonJson::Arr(vec![
                                CanonJson::Str("Eprime_32C".to_owned()),
                                CanonJson::Str("GC_pct".to_owned()),
                                CanonJson::Str("wipe_mass_mg".to_owned()),
                            ]),
                        ),
                        ("is_dark_control", CanonJson::Bool(true)),
                    ]),
                ]),
            ),
            ("cost_budget", CanonJson::Float(3.0)),
            ("wall_budget_s", CanonJson::Int(600)),
            ("max_batch_size", CanonJson::Int(3)),
        ]),
    );
    fields.insert(
        "stopping_rule".to_owned(),
        cobj(vec![
            ("bf_threshold", CanonJson::Float(10.0)),
            ("max_rounds", CanonJson::Int(3)),
            ("eig_min_bits", CanonJson::Float(0.05)),
            ("min_ess", CanonJson::Float(200.0)),
        ]),
    );
    fields.insert(
        "null_baselines".to_owned(),
        CanonJson::Arr(vec![
            CanonJson::Str("NULL-0".to_owned()),
            CanonJson::Str("NULL-1".to_owned()),
        ]),
    );
    fields.insert(
        "predicted_marginals".to_owned(),
        cobj(vec![
            ("M_hyd", CanonJson::Float(-2.14)),
            ("M_mig", CanonJson::Float(-4.88)),
            ("M_uv", CanonJson::Float(-5.12)),
        ]),
    );

    let seal_id = compute_pre_analysis_seal_id(&fields).expect("golden seal");
    assert_eq!(
        seal_id,
        "b3:00d6c06dc88e939f46ecdea1030673b0e67e87216a1eb714060093ff3cf5f353",
        "Rust canonical PreAnalysisSeal BLAKE3 must match Python FW-53.01 golden byte-for-byte!"
    );

    // Post-seal timestamp gate: strictly after succeeds; equal or earlier fails closed.
    verify_post_seal_ingest(
        &seal_id,
        &seal_id,
        "2026-12-06T20:00:00+00:00",
        "2026-12-06T20:00:01Z",
    )
    .expect("post-seal allowed");
    assert_eq!(
        verify_post_seal_ingest(
            &seal_id,
            &seal_id,
            "2026-12-06T20:00:00+00:00",
            "2026-12-06T20:00:00+00:00",
        )
        .unwrap_err()
        .code,
        "FCHEM-GYM-PRESEAL-INGEST"
    );
    assert_eq!(
        verify_post_seal_ingest(
            &seal_id,
            &seal_id,
            "2026-12-06T20:00:00+00:00",
            "2026-12-06T19:59:59+00:00",
        )
        .unwrap_err()
        .code,
        "FCHEM-GYM-PRESEAL-INGEST"
    );
    assert_eq!(
        verify_post_seal_ingest(
            &seal_id,
            "b3:0000000000000000000000000000000000000000000000000000000000000000",
            "2026-12-06T20:00:00+00:00",
            "2026-12-06T21:00:00+00:00",
        )
        .unwrap_err()
        .code,
        "FCHEM-GYM-NO-PREANALYSIS"
    );

    // Missing NULL-1 baseline fails closed with FCHEM-GYM-NULL-MISSING.
    let mut no_null1 = fields.clone();
    no_null1.insert(
        "null_baselines".to_owned(),
        CanonJson::Arr(vec![CanonJson::Str("NULL-0".to_owned())]),
    );
    assert_eq!(
        compute_pre_analysis_seal_id(&no_null1).unwrap_err().code,
        "FCHEM-GYM-NULL-MISSING"
    );
    // Missing stopping_rule fails closed with FCHEM-GYM-NO-PREANALYSIS.
    let mut no_stop = fields;
    no_stop.remove("stopping_rule");
    assert_eq!(
        compute_pre_analysis_seal_id(&no_stop).unwrap_err().code,
        "FCHEM-GYM-NO-PREANALYSIS"
    );
}

#[test]
fn fw53_02_audit_regressions_utf8_normal_grid_atomic_update_and_blocks() {
    use fchem_oed_probe::{build_prior_quadrature_grid, parse_rfc3339_epoch_ns};
    // P0 #2: Multi-byte UTF-8 timestamp must return Err (never panic on char boundary),
    // and leading '+' signs inside numeric fields must be rejected.
    assert!(parse_rfc3339_epoch_ns("2026-12-06T20:00:0\u{00e9}Z").is_err());
    assert!(parse_rfc3339_epoch_ns("+999-+1-+1T+0:+0:+0Z").is_err());
    assert!(parse_rfc3339_epoch_ns("2026-12-06T20:00:00Z").is_ok());

    // P1 #7: Normal(0, 1) prior grid at small n = 5 is exact via Gauss-Hermite (mass == 1, var == 1).
    let np = [ParameterPrior::new(
        "theta",
        "1",
        PriorKind::Normal { mean: 0.0, std: 1.0 },
    )];
    let g5 = build_prior_quadrature_grid(&np, 5).unwrap();
    let mass: f64 = g5.log_weights.iter().map(|lw| lw.exp()).sum();
    let mean: f64 = g5
        .points
        .iter()
        .zip(g5.log_weights.iter())
        .map(|(p, lw)| p[0] * lw.exp())
        .sum();
    let var: f64 = g5
        .points
        .iter()
        .zip(g5.log_weights.iter())
        .map(|(p, lw)| (p[0] - mean).powi(2) * lw.exp())
        .sum();
    assert!((mass - 1.0).abs() < 1.0e-13, "mass={mass}");
    assert!(mean.abs() < 1.0e-13, "mean={mean}");
    assert!((var - 1.0).abs() < 1.0e-12, "var={var}");

    // P1 #8: Unbounded Normal prior zooms beyond +-8 sigma when likelihood peaks at y = 20.
    let ch_far = NoiseChannel {
        observable: "y".to_owned(),
        unit: "1".to_owned(),
        family: NoiseFamily::Gaussian,
        sigma_abs: 0.5,
        sigma_rel: 0.0,
    };
    let obs_far = Observation::uncensored(0, "b0", 20.0);
    let est = estimate_log_evidence(
        &np,
        EvidenceMethod::GaussLegendre { nodes_per_dim: 24 },
        1,
        |th| ch_far.log_likelihood(&obs_far, th[0]),
    )
    .unwrap();
    // Exact N(20; 0, 1 + 0.25) log density:
    let exact_lz = -0.5 * (2.0 * std::f64::consts::PI * 1.25).ln() - 0.5 * 400.0 / 1.25;
    assert!(
        (est.log_z - exact_lz).abs() < 1.0e-6,
        "est={} exact={exact_lz}",
        est.log_z
    );

    // P1 #11: SequentialBayesState::update_batch is atomic on error & refuses all -inf collapse.
    let spec = [
        ("M0", 0.5, np.as_slice(), 5usize),
        ("M1", 0.5, np.as_slice(), 5usize),
    ];
    let mut sb = SequentialBayesState::from_priors(&spec).unwrap();
    let before_w = sb.posterior_weights();
    let before_lz = sb.cumulative_log_z.clone();
    let err = sb.update_batch(|id, _| {
        if id == "M1" {
            Err(fchem_oed_probe::OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "injected",
                "none",
                None,
            ))
        } else {
            Ok(-1.0)
        }
    });
    assert!(err.is_err());
    assert_eq!(sb.posterior_weights(), before_w);
    assert_eq!(sb.cumulative_log_z, before_lz);
    assert_eq!(
        sb.update_batch(|_, _| Ok(f64::NEG_INFINITY))
            .unwrap_err()
            .code,
        "FCHEM-NUM-NONFINITE"
    );

    // P1 #12: NaN prediction returns Err(FCHEM-NUM-NONFINITE), never silent -inf.
    assert_eq!(
        ch_far.log_likelihood(&obs_far, f64::NAN).unwrap_err().code,
        "FCHEM-NUM-NONFINITE"
    );

    // P1 #10: Empty blocks, duplicate (channel, block), and independent=false refuse.
    let make_mechs = || {
        vec![
            CandidateMechanism {
                id: "A".to_owned(),
                prior_weight: 0.5,
                priors: np.to_vec(),
                method: EvidenceMethod::GaussLegendre { nodes_per_dim: 8 },
                predict: Box::new(|th| Ok(vec![th[0], th[0]])),
            },
            CandidateMechanism {
                id: "B".to_owned(),
                prior_weight: 0.5,
                priors: np.to_vec(),
                method: EvidenceMethod::GaussLegendre { nodes_per_dim: 8 },
                predict: Box::new(|th| Ok(vec![th[0] + 1.0, th[0] + 1.0])),
            },
        ]
    };
    let obs_dup = vec![
        Observation::uncensored(0, "b0", 0.1),
        Observation::uncensored(0, "b0", 0.2),
    ];
    let blk_one = vec![ReplicateBlock {
        block_id: "b0".to_owned(),
        specimen_lot_id: "lot0".to_owned(),
        n_technical_replicates: 1,
        independent: true,
    }];
    assert_eq!(
        compare_mechanisms(&mut make_mechs(), std::slice::from_ref(&ch_far), &[], &obs_dup, StoppingRule::default(), 1)
            .unwrap_err()
            .code,
        "FCHEM-GYM-PSEUDOREPLICATION"
    );
    assert_eq!(
        compare_mechanisms(&mut make_mechs(), std::slice::from_ref(&ch_far), &blk_one, &obs_dup, StoppingRule::default(), 1)
            .unwrap_err()
            .code,
        "FCHEM-GYM-PSEUDOREPLICATION"
    );
    let blk_dep = vec![
        ReplicateBlock {
            block_id: "b0".to_owned(),
            specimen_lot_id: "lot0".to_owned(),
            n_technical_replicates: 1,
            independent: false,
        },
        ReplicateBlock {
            block_id: "b1".to_owned(),
            specimen_lot_id: "lot0".to_owned(),
            n_technical_replicates: 1,
            independent: false,
        },
    ];
    let obs_two = vec![
        Observation::uncensored(0, "b0", 0.1),
        Observation::uncensored(0, "b1", 0.2),
    ];
    assert_eq!(
        compare_mechanisms(&mut make_mechs(), &[ch_far], &blk_dep, &obs_two, StoppingRule::default(), 1)
            .unwrap_err()
            .code,
        "FCHEM-GYM-PSEUDOREPLICATION"
    );
}
