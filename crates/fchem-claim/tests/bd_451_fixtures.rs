//! BD-451.04: Seeded in-crate optimizer fixture and the four fixture scoring models (`Pd170Island`,
//! `HonestScoreCalibrated`, `WinnersCurseGaussian`, `CorrelatedEpisode`), reproducibility per
//! `(seed, frame_idx)`, statistical law validation within 3 SE, and 256-case top-K property.

#![forbid(unsafe_code)]

mod support;

use fchem_claim::permission::selection_fixtures::{
    CounterRng, FixtureModel, optimize_top_k, random_holdout,
};
use std::cmp::Ordering;
use std::time::Instant;
use support::{CheckLine, Rng, b3};

const SEED_BD_451_04: u64 = 0xBD45_1004_2026_1220;
const PROP_CASES: usize = 256;

#[test]
fn bd_451_04_unit_optimizer_island_reproducibility_and_four_model_laws() {
    let started = Instant::now();

    // 1. Optimizer's top 37 on the PD-170 island model (frame 10,000) lie 37/37 in the island and score 0/37.
    let island_run = optimize_top_k(FixtureModel::PD170_DEFAULT, 10_000, 37, 0x4510_4001, 0)
        .expect("PD-170 optimizer run");
    assert_eq!(island_run.picks.len(), 37);
    assert_eq!(
        island_run.island_count(),
        37,
        "all top 37 picks on 1% +100 island of 10,000 must lie in the island"
    );
    assert_eq!(island_run.success_count(), 0);
    assert!(island_run.policy.kind.is_optimizer_selected());

    // 2. Reproducibility: same (seed, frame_idx) reproduces identical picks bit-for-bit;
    // different frame_idx produces independent frames and distinct episode IDs.
    let island_replay = optimize_top_k(FixtureModel::PD170_DEFAULT, 10_000, 37, 0x4510_4001, 0)
        .expect("PD-170 replay");
    assert_eq!(island_run, island_replay);
    let other_frame = optimize_top_k(FixtureModel::PD170_DEFAULT, 10_000, 37, 0x4510_4001, 1)
        .expect("distinct frame");
    assert_ne!(island_run.episode_id, other_frame.episode_id);
    assert_ne!(island_run.picks[0].y_hat.to_bits(), other_frame.picks[0].y_hat.to_bits());

    // 3. Each of the four fixture models reproduces its stated law within 3 standard errors.
    let n = 20_000usize;
    let p_norm_3 = 0.997_300_203_936_739_8_f64;

    // (i) PD-170 island: island fraction = 0.01, non-island success rate = P[|Z|<=3] = 0.9973, overall ~ 0.98733.
    let pd_sample = random_holdout(FixtureModel::PD170_DEFAULT, n, 101, 0);
    let island_frac = pd_sample.iter().filter(|c| c.in_island).count() as f64 / (n as f64);
    let se_island = (0.01 * 0.99 / (n as f64)).sqrt();
    assert!(
        (island_frac - 0.01).abs() <= 3.0 * se_island,
        "PD-170 island_frac={island_frac:.5} outside 3 SE ({:.5}) of 0.01",
        3.0 * se_island
    );
    let pd_succ_rate = pd_sample.iter().filter(|c| c.succeeded).count() as f64 / (n as f64);
    let p_pd_expected = 0.99 * p_norm_3;
    let se_pd = (p_pd_expected * (1.0 - p_pd_expected) / (n as f64)).sqrt();
    assert!(
        (pd_succ_rate - p_pd_expected).abs() <= 3.0 * se_pd,
        "PD-170 succ_rate={pd_succ_rate:.5} outside 3 SE of {p_pd_expected:.5}"
    );

    // (ii) Honest score-calibrated: unselected AND top-selected error is N(0, 1) independent of y_hat -> P[|e|<=3] = 0.9973.
    let honest_sample = random_holdout(FixtureModel::HONEST_DEFAULT, n, 202, 0);
    let honest_succ = honest_sample.iter().filter(|c| c.succeeded).count() as f64 / (n as f64);
    let se_h = (p_norm_3 * (1.0 - p_norm_3) / (n as f64)).sqrt();
    assert!(
        (honest_succ - p_norm_3).abs() <= 3.0 * se_h,
        "honest succ_rate={honest_succ:.5} outside 3 SE of {p_norm_3:.5}"
    );

    // (iii) Winner's-curse Gaussian law: y ~ N(0,1), e ~ N(0,1) independent, y_hat = y + e -> Var(y_hat) = 2, Cov(y_hat, e) = 1.
    let wc_sample = random_holdout(FixtureModel::WINNERS_CURSE_DEFAULT, n, 303, 0);
    let var_yhat = wc_sample.iter().map(|c| c.y_hat * c.y_hat).sum::<f64>() / (n as f64);
    let cov_yhat_e = wc_sample.iter().map(|c| c.y_hat * c.error).sum::<f64>() / (n as f64);
    let se_var = (2.0 * 4.0 / (n as f64)).sqrt();
    assert!(
        (var_yhat - 2.0).abs() <= 3.0 * se_var,
        "winner's curse Var(y_hat)={var_yhat:.4} outside 3 SE of 2.0"
    );
    assert!(
        (cov_yhat_e - 1.0).abs() <= 3.0 * (3.0 / (n as f64)).sqrt(),
        "winner's curse Cov(y_hat, e)={cov_yhat_e:.4} outside 3 SE of 1.0"
    );

    // (iv) Correlated episode at ICC = 0.9: empirical pair correlation across 20,000 independent episodes equals 0.9 within 3 SE.
    let episodes = 20_000u64;
    let mut sum_prod = 0.0_f64;
    let mut sum_sq1 = 0.0_f64;
    let mut sum_sq2 = 0.0_f64;
    for ep in 0..episodes {
        let pair = random_holdout(FixtureModel::CORRELATED_ICC09, 2, 404, ep);
        let e0 = pair[0].error;
        let e1 = pair[1].error;
        sum_prod += e0 * e1;
        sum_sq1 += e0 * e0;
        sum_sq2 += e1 * e1;
    }
    let emp_icc = sum_prod / (sum_sq1.sqrt() * sum_sq2.sqrt());
    // Fisher SE for correlation r=0.9 at n=20,000 is (1 - r^2) / sqrt(n) ~= 0.00134.
    let se_icc = (1.0 - 0.9 * 0.9) / (episodes as f64).sqrt();
    assert!(
        (emp_icc - 0.9).abs() <= 3.0 * se_icc,
        "correlated-episode empirical ICC={emp_icc:.5} outside 3 SE ({:.5}) of 0.9 \
         (v1={:.4}, v2={:.4}, cov={:.4})",
        3.0 * se_icc,
        sum_sq1 / (episodes as f64),
        sum_sq2 / (episodes as f64),
        sum_prod / (episodes as f64),
    );

    let line = CheckLine {
        bead: "BD-451.04",
        stage: "fixture-models-unit".to_owned(),
        inputs: vec![
            ("policy".to_owned(), island_run.policy.digest_b3()),
            ("episode".to_owned(), island_run.episode_id.digest_b3()),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.04\""));
}

/// Property (§56.0 rule 3): generator draws 256 seeded `(seed, frame_idx, k, model)` tuples;
/// verifies `optimize_top_k`'s picks match the exact top `k` of the full frame sorted by `y_hat`.
#[test]
fn bd_451_04_property_optimizer_picks_are_exact_top_k_256_seeded_cases() {
    let started = Instant::now();
    let mut rng = Rng::new(SEED_BD_451_04);
    let models = [
        FixtureModel::PD170_DEFAULT,
        FixtureModel::HONEST_DEFAULT,
        FixtureModel::WINNERS_CURSE_DEFAULT,
        FixtureModel::CORRELATED_ICC09,
    ];

    for case in 0..PROP_CASES {
        let seed = rng.next_u64();
        let frame_idx = rng.below(10_000);
        let frame_size = 40 + (rng.below(160) as usize);
        let k = 1 + (rng.below(37) as usize);
        let model = models[(rng.below(4)) as usize];

        let run = optimize_top_k(model, frame_size, k, seed, frame_idx).expect("optimize_top_k");
        // Full-frame oracle via optimize_top_k with k = frame_size (same stream, same RNG draw sequence).
        let full =
            optimize_top_k(model, frame_size, frame_size, seed, frame_idx).expect("full frame");
        let mut sorted = full.picks;
        sorted.sort_by(|a, b| {
            b.y_hat
                .partial_cmp(&a.y_hat)
                .unwrap_or(Ordering::Equal)
                .then_with(|| a.index.cmp(&b.index))
        });

        assert_eq!(run.picks.len(), k);
        for (rank, (got, exp)) in run.picks.iter().zip(sorted.iter().take(k)).enumerate() {
            assert_eq!(
                got.index, exp.index,
                "seed={SEED_BD_451_04:#x} case={case} inner_seed={seed:#x} frame={frame_idx} model={} \
                 first non-matching pick at rank={rank}: got idx={} y_hat={}, expected idx={} y_hat={}",
                model.name(),
                got.index,
                got.y_hat,
                exp.index,
                exp.y_hat
            );
            assert_eq!(got.y_hat.to_bits(), exp.y_hat.to_bits());
        }
        // Confirm CounterRng stream advances cleanly with no NaN.
        let mut crng = CounterRng::new(seed, frame_idx);
        assert!(crng.next_std_normal().is_finite());
    }

    let line = CheckLine {
        bead: "BD-451.04",
        stage: "optimizer-top-k-property-256".to_owned(),
        inputs: vec![
            ("seed".to_owned(), format!("seed:{SEED_BD_451_04}")),
            ("cases".to_owned(), b3(format!("cases={PROP_CASES}").as_bytes())),
        ],
        outcome: "PASS",
        refusal: None,
        extra: vec![],
        started,
    }
    .render();
    assert!(line.contains("\"bead\":\"BD-451.04\""));
}
