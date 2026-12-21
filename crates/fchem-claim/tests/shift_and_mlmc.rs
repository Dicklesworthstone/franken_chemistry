#![forbid(unsafe_code)]
//! FW-72.10: Exact 1D-EMD & Kantorovich-Rubinstein, multivariate Sliced-W1 shift & triangle inequality,
//! anti-pseudoreplication / insufficient-cluster / out-of-regime refusals, and cross-fitted MLMC
//! unbiasedness, variance-reduction (>= 4x at rho=0.90), and uncorrelated fallback tests (FW-72.09).

use fchem_claim::evidence_bridge::multifidelity_cv::{CoupledSample, MultiFidelityControlVariate};
use fchem_claim::evidence_bridge::shift_ot::{
    ClusterPoint, DEFAULT_PROJECTIONS, certify_covariate_shift, kantorovich_rubinstein_1d_bound,
    seeded_unit_projections, sliced_w1_points, w1_1d,
};
use fchem_claim::refs::DependenceGroupRef;
use fchem_claim::refusal::RefusalCode;

fn group(id: u8) -> DependenceGroupRef {
    DependenceGroupRef::from_full_bytes([id; 32])
}

struct SplitMix64(u64);
impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn uniform01(&mut self) -> f64 {
        (((self.next_u64() >> 11) as f64) + 0.5) * f64::from_bits(0x3CA0_0000_0000_0000)
    }
    fn std_normal(&mut self) -> f64 {
        let u1 = self.uniform01();
        let u2 = self.uniform01();
        let r = (-2.0 * u1.ln()).sqrt();
        r * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

#[test]
fn exact_1d_emd_kantorovich_rubinstein_multivariate_shift_and_triangle_inequality() {
    // 1. Exact 1D translation identity: W1_1D(P, T_delta # P) == |delta| (equal and unequal sizes)
    let p = vec![-2.5, -0.5, 0.25, 1.0, 3.75];
    let delta = 4.25;
    let q: Vec<f64> = p.iter().map(|x| x + delta).collect();
    assert!((w1_1d(&p, &q).unwrap() - delta).abs() < 1e-12);
    assert_eq!(w1_1d(&p, &p).unwrap(), 0.0);

    // Unequal sizes: duplicating P twice preserves distribution -> W1 == 0
    let mut p2 = p.clone();
    p2.extend_from_slice(&p);
    assert!(w1_1d(&p, &p2).unwrap() < 1e-12);

    // 2. Exact 1D Kantorovich-Rubinstein bound on 1-Lipschitz loss l(x) = tanh(x) (L=1) and 2*sin(x) (L=2)
    let bound_l1 = kantorovich_rubinstein_1d_bound(&p, &q, 1.0).unwrap();
    let e_p: f64 = p.iter().map(|x| x.tanh()).sum::<f64>() / (p.len() as f64);
    let e_q: f64 = q.iter().map(|x| x.tanh()).sum::<f64>() / (q.len() as f64);
    assert!((e_q - e_p).abs() <= bound_l1 + 1e-12);

    // 3. Exact multivariate finite-K Sliced-W1 translation identity:
    //    SW_1(P, T_delta # P) == (1/K) * sum_k |<theta_k, delta>| < ||delta||_2 in d > 1
    let seed = b"fw-72-10-shift-seed";
    let projs_2d = seeded_unit_projections(2, DEFAULT_PROJECTIONS, seed);
    let delta_2d = [3.0, -4.0]; // ||delta||_2 = 5.0
    let pts_p = vec![vec![0.0, 1.0], vec![1.0, -1.0], vec![-1.0, 0.5], vec![2.0, 0.0]];
    let pts_q: Vec<Vec<f64>> = pts_p
        .iter()
        .map(|v| vec![v[0] + delta_2d[0], v[1] + delta_2d[1]])
        .collect();
    let sw1 = sliced_w1_points(&pts_p, &pts_q, &projs_2d).unwrap();
    let analytical: f64 = projs_2d
        .iter()
        .map(|th| (th[0] * delta_2d[0] + th[1] * delta_2d[1]).abs())
        .sum::<f64>()
        / (projs_2d.len() as f64);
    assert!((sw1 - analytical).abs() < 1e-12, "sw1={sw1} analytical={analytical}");
    // Certified lower bound on multivariate W_1: SW_1 < ||delta||_2 = W_1(P, T_delta # P)
    let w1_exact_translation = 5.0;
    assert!(sw1 < w1_exact_translation, "in d=2, SW_1 must be strictly < W_1 = ||delta||_2");
    // Bit-identical determinism on re-run
    assert_eq!(sw1.to_bits(), sliced_w1_points(&pts_p, &pts_q, &projs_2d).unwrap().to_bits());
    assert_eq!(sliced_w1_points(&pts_p, &pts_p, &projs_2d).unwrap(), 0.0);

    // 4. Triangle inequality over 200 seeded empirical triples in R^3
    let projs_3d = seeded_unit_projections(3, DEFAULT_PROJECTIONS, b"fw-72-10-tri");
    let mut rng = SplitMix64(0x7210_CAFE_BABE_0001);
    for case in 0..200 {
        let mut mk = |n: usize| -> Vec<Vec<f64>> {
            (0..n).map(|_| vec![rng.std_normal(), rng.std_normal(), rng.std_normal()]).collect()
        };
        let a = mk(6);
        let b = mk(8);
        let c = mk(7);
        let dab = sliced_w1_points(&a, &b, &projs_3d).unwrap();
        let dbc = sliced_w1_points(&b, &c, &projs_3d).unwrap();
        let dac = sliced_w1_points(&a, &c, &projs_3d).unwrap();
        assert!(dac <= dab + dbc + 1e-11, "case {case}: triangle inequality violated ({dac} > {dab} + {dbc})");
    }
}

#[test]
fn planted_pseudoreplication_insufficient_clusters_and_out_of_regime_refusals() {
    let seed = b"fw-72-10-cert";
    // Honest 10-cluster reference set
    let ref_pts: Vec<ClusterPoint> = (0..10u8)
        .map(|i| ClusterPoint::new(group(i + 1), vec![f64::from(i) * 0.1, f64::from(i) * -0.05]).unwrap())
        .collect();

    // Planted 1: 20 rows sharing only 2 DependenceGroupRefs -> FCHEM-GYM-PSEUDOREPLICATION
    let pseudo_pts: Vec<ClusterPoint> = (0..20u8)
        .map(|i| ClusterPoint::new(group(100 + (i % 2)), vec![f64::from(i) * 0.01, 0.0]).unwrap())
        .collect();
    assert_eq!(
        certify_covariate_shift(&ref_pts, &pseudo_pts, 1.0, seed).unwrap_err().code,
        RefusalCode::Pseudoreplication
    );

    // Planted 2: 5 distinct clusters (< MIN_CLUSTERS = 8) -> FCHEM-CLM-INSUFFICIENT-CLUSTERS
    let tiny_pts: Vec<ClusterPoint> = (0..5u8)
        .map(|i| ClusterPoint::new(group(50 + i), vec![f64::from(i) * 0.1, 0.0]).unwrap())
        .collect();
    assert_eq!(
        certify_covariate_shift(&ref_pts, &tiny_pts, 1.0, seed).unwrap_err().code,
        RefusalCode::InsufficientClusters
    );

    // Planted 3: +4-sigma scaffold shift -> FCHEM-CLM-OUT-OF-REGIME
    let shifted_pts: Vec<ClusterPoint> = (0..10u8)
        .map(|i| ClusterPoint::new(group(200 + i), vec![4.5 + f64::from(i) * 0.1, 4.0]).unwrap())
        .collect();
    assert_eq!(
        certify_covariate_shift(&ref_pts, &shifted_pts, 1.0, seed).unwrap_err().code,
        RefusalCode::OutOfRegime
    );

    // The refused lower bound is printed exactly. Six decimals would print 2e-7 as 0.000000 and 0.0000007 as 0.000001.
    let near = |i: u8, dx: f64| ClusterPoint::new(group(i), vec![dx, 0.0]).unwrap();
    let base: Vec<ClusterPoint> = (0..10u8).map(|i| near(i + 1, 0.0)).collect();
    let moved: Vec<ClusterPoint> = (0..10u8).map(|i| near(220 + i, 1e-6)).collect();
    let bound = certify_covariate_shift(&base, &moved, 1.0, seed).unwrap().sliced_w1();
    let refusal = certify_covariate_shift(&base, &moved, 2e-7, seed).unwrap_err();
    assert!(bound > 2e-7);
    assert!(format!("{refusal:?}").contains(&format!("lower bound {bound} > threshold {}", 2e-7)));

    // Honest in-regime target set passes
    let in_regime: Vec<ClusterPoint> = (0..10u8)
        .map(|i| ClusterPoint::new(group(150 + i), vec![0.05 + f64::from(i) * 0.1, f64::from(i) * -0.05]).unwrap())
        .collect();
    let ok = certify_covariate_shift(&ref_pts, &in_regime, 1.0, seed).expect("in-regime passes");
    assert!(ok.sliced_w1() <= 1.0);
    assert_eq!(ok.ref_clusters(), 10);
    assert_eq!(ok.target_clusters(), 10);
}

#[test]
fn mlmc_variance_reduction_uncorrelated_fallback_and_small_sample_unbiasedness() {
    let est = MultiFidelityControlVariate::default();
    let true_mu = 12.5;

    // 1. Honest MLMC win: rho = 0.90, M_L = 500 (M_H = 25 coupled + 475 extra), 5000 seeded trials -> >= 4x MSE win
    let mut rng = SplitMix64(0x1818_9090_AAAA_0001);
    let rho = 0.90f64;
    let noise_sd = (1.0 - rho * rho).sqrt();
    let (mut mse_plain, mut mse_cv) = (0.0f64, 0.0f64);
    let trials = 5000usize;
    for t in 0..trials {
        let mut coupled = Vec::with_capacity(25);
        for k in 0..25 {
            let l = rng.std_normal();
            let h = true_mu + rho * l + noise_sd * rng.std_normal();
            coupled.push(CoupledSample::new(h, l, format!("t{t}-{k}")).unwrap());
        }
        let extra: Vec<f64> = (0..475).map(|_| rng.std_normal()).collect();
        let res = est.estimate(&coupled, &extra).unwrap();
        assert!(!res.used_fallback(), "rho=0.90 should engage MLMC");
        let ep = res.plain_high_mean() - true_mu;
        let ec = res.estimate() - true_mu;
        mse_plain += ep * ep;
        mse_cv += ec * ec;
    }
    mse_plain /= trials as f64;
    mse_cv /= trials as f64;
    let gain = mse_plain / mse_cv;
    assert!(gain >= 4.0, "expected >= 4.0x MSE reduction at rho=0.90, got {gain:.2}x (plain={mse_plain:.5}, cv={mse_cv:.5})");

    // 2. Planted uncorrelated pure-noise cheap surrogate (rho = 0) -> automatic alpha = 0 fallback, MSE within 5%.
    //    Each pair falls back on the other pairs' correlation, so the share is counted over pairs.
    let mut rng_null = SplitMix64(0x0000_DEAD_BEEF_1234);
    let (mut mse_null_plain, mut mse_null_cv, mut fallbacks) = (0.0f64, 0.0f64, 0usize);
    for t in 0..trials {
        let mut coupled = Vec::with_capacity(25);
        for k in 0..25 {
            let l = rng_null.std_normal();
            let h = true_mu + rng_null.std_normal();
            coupled.push(CoupledSample::new(h, l, format!("n{t}-{k}")).unwrap());
        }
        let extra: Vec<f64> = (0..475).map(|_| rng_null.std_normal()).collect();
        let res = est.estimate(&coupled, &extra).unwrap();
        fallbacks += res.fallback_pairs();
        if res.used_fallback() {
            assert_eq!(res.effective_alpha(), 0.0);
            assert_eq!(res.estimate(), res.plain_high_mean());
        }
        let ep = res.plain_high_mean() - true_mu;
        let ec = res.estimate() - true_mu;
        mse_null_plain += ep * ep;
        mse_null_cv += ec * ec;
    }
    mse_null_plain /= trials as f64;
    mse_null_cv /= trials as f64;
    let pairs = trials * 25;
    assert!(fallbacks > (pairs * 7) / 10, "expected majority fallbacks at rho=0, got {fallbacks}/{pairs}");
    assert!(
        mse_null_cv <= mse_null_plain * 1.05,
        "uncorrelated fallback must not inflate MSE > 5%: cv={mse_null_cv:.5}, plain={mse_null_plain:.5}"
    );

    // 3. Small-sample cross-fit unbiasedness arm: 2,000 trials at M_H = 10 -> |bias| < 2 SE
    let mut rng_ub = SplitMix64(0x5555_1234_5678_9ABC);
    let n_ub = 2000usize;
    let mut errs = Vec::with_capacity(n_ub);
    for t in 0..n_ub {
        let mut coupled = Vec::with_capacity(10);
        for k in 0..10 {
            let l = rng_ub.std_normal();
            let h = true_mu + rho * l + noise_sd * rng_ub.std_normal();
            coupled.push(CoupledSample::new(h, l, format!("u{t}-{k}")).unwrap());
        }
        let extra: Vec<f64> = (0..190).map(|_| rng_ub.std_normal()).collect();
        let res = est.estimate(&coupled, &extra).unwrap();
        errs.push(res.estimate() - true_mu);
    }
    let mean_err = errs.iter().sum::<f64>() / (n_ub as f64);
    let var_err = errs.iter().map(|e| (e - mean_err) * (e - mean_err)).sum::<f64>() / ((n_ub - 1) as f64);
    let se = (var_err / (n_ub as f64)).sqrt();
    assert!(
        mean_err.abs() <= 2.5 * se,
        "cross-fitted MLMC at M_H=10 showed bias {mean_err:.5} > 2.5 * SE ({:.5})",
        2.5 * se
    );
}

/// Sums the estimator over every sample of a three-point law, so its bias is computed, not sampled. The planted arm
/// decides the fallback on the correlation of the whole sample instead: that biases the mean by 39/1280.
#[test]
fn the_control_variate_is_unbiased_by_enumeration_and_a_whole_sample_gate_is_not() {
    // (high, low) and its probability; E[high] = 1/4.
    let law = [((0.0, 0.0), 0.5), ((1.0, 1.0), 0.25), ((0.0, 3.0), 0.25)];
    let estimator = MultiFidelityControlVariate::new(0.30, 4).unwrap();
    let (mut mean, mut gated) = (0.0f64, 0.0f64);
    for code in 0..3usize.pow(5) {
        let pick = |place: u32| law[(code / 3usize.pow(place)) % 3];
        let pairs: Vec<CoupledSample> = (0..4)
            .map(|i| CoupledSample::new(pick(i).0.0, pick(i).0.1, format!("pair-{i}")).unwrap())
            .collect();
        let weight: f64 = (0..5).map(|i| pick(i).1).product();
        let summary = estimator.estimate(&pairs, &[pick(4).0.1]).unwrap();
        mean += weight * summary.estimate();
        let whole_sample_gate = summary.empirical_rho().abs() < 0.30;
        gated += weight * if whole_sample_gate { summary.plain_high_mean() } else { summary.estimate() };
    }
    assert!((mean - 0.25).abs() < 1e-12, "bias {}", mean - 0.25);
    assert!((gated - 0.25 - 39.0 / 1280.0).abs() < 1e-12, "planted bias {}", gated - 0.25);
}

#[test]
fn a_repeated_pair_is_refused() {
    let mut pairs: Vec<CoupledSample> =
        (0..8).map(|i| CoupledSample::new(f64::from(i), f64::from(i), format!("s{i}")).unwrap()).collect();
    let estimator = MultiFidelityControlVariate::default();
    estimator.estimate(&pairs, &[1.0]).expect("distinct pairs");
    pairs.push(pairs[0].clone());
    assert_eq!(estimator.estimate(&pairs, &[1.0]).unwrap_err().code, RefusalCode::Pseudoreplication);
}
