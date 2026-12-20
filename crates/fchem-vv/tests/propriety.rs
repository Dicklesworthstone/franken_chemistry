//! BD-158.02: Propriety of CRPS, Winkler interval score, and Brier score across symmetric,
//! asymmetric, and discrete truths, plus planted improper scores (MAE-as-CRPS and linear/absolute
//! distorted Brier) and a seeded random-truth propriety property (G-DATA-04; §10.2, §50.1, CGR-06).

use fchem_vv::gauntlet::floor::{FLOOR_STEP, FloorSweep};
use fchem_vv::gauntlet::scores::{
    RegisteredFullDistribution, TailConvention, brier_score, crps, interval_score,
};
use fchem_vv::gauntlet::tolerances::{TolKey, ToleranceFile};
use fchem_vv::gauntlet::{GateId, exceeds};
use fchem_vv::harness::log::{LogLine, b3, json_f64};
use std::time::Instant;

const SEED_BD_158_02: u64 = 0xBD15_8002_2026_1220;
const UNIT_DRAWS: usize = 6_000;
const PROP_CASES: usize = 48;
const PROP_DRAWS: usize = 4_000;

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// Uniform in (0, 1).
    fn uniform01(&mut self) -> f64 {
        let u = (self.next_u64() >> 11) as f64 / ((1u64 << 53) as f64);
        u.clamp(1e-12, 1.0 - 1e-12)
    }
    /// Standard normal draw via Box-Muller (pure IEEE-754 + libm ln/sqrt/cos, no `.powi()`).
    fn std_normal(&mut self) -> f64 {
        let u1 = self.uniform01();
        let u2 = self.uniform01();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn propriety_tol() -> f64 {
    let tf = ToleranceFile::committed().expect("committed fchem-gate-tolerances.toml");
    let entry = tf
        .get(&TolKey::arm(GateId::G_DATA_04, "propriety"))
        .expect("G-DATA-04 propriety arm tolerance");
    entry.bound()
}

/// Sample from a piecewise-linear CDF defined by sorted knots `(x_i, F_i)` with `F_0 = 0, F_k = 1`.
fn inv_piecewise_cdf(knots: &[(f64, f64)], u: f64) -> f64 {
    for win in knots.windows(2) {
        let (x0, f0) = win[0];
        let (x1, f1) = win[1];
        if u <= f1 && f1 > f0 {
            let t = (u - f0) / (f1 - f0);
            return x0 + t * (x1 - x0);
        }
    }
    knots.last().unwrap().0
}

fn mean_crps(dist: &RegisteredFullDistribution, draws: &[f64]) -> f64 {
    let mut sum = 0.0;
    for &y in draws {
        sum += crps(dist, y).expect("valid CRPS").score;
    }
    sum / (draws.len() as f64)
}

fn mean_interval(lo: f64, hi: f64, level: f64, draws: &[f64]) -> f64 {
    let mut sum = 0.0;
    for &y in draws {
        sum += interval_score(lo, hi, level, y).expect("valid interval score").score;
    }
    sum / (draws.len() as f64)
}

/// Exact expected Brier score under Bernoulli(p_true).
fn exact_expected_brier(p_true: f64, p_forecast: f64) -> f64 {
    p_true * brier_score(p_forecast, true).unwrap().score
        + (1.0 - p_true) * brier_score(p_forecast, false).unwrap().score
}

/// Planted improper score 1: MAE of predictive mean presented as CRPS.
fn planted_mae_as_crps(forecast_location: f64, draws: &[f64]) -> f64 {
    let mut sum = 0.0;
    for &y in draws {
        sum += (y - forecast_location).abs();
    }
    sum / (draws.len() as f64)
}

/// Planted improper score 2: absolute probability error `|p - y|` presented as Brier.
fn planted_distorted_brier_expected(p_true: f64, p_forecast: f64) -> f64 {
    p_true * (1.0 - p_forecast).abs() + (1.0 - p_true) * p_forecast.abs()
}

#[test]
fn bd_158_02_unit_propriety_across_symmetric_asymmetric_discrete_and_planted_improper() {
    let started = Instant::now();
    let tol = propriety_tol();
    let mut rng = Rng(SEED_BD_158_02);

    // --- 1. Symmetric truth: N(10.0, 2.0^2) ---
    let mu = 10.0;
    let sigma = 2.0;
    let gauss_draws: Vec<f64> = (0..UNIT_DRAWS).map(|_| mu + sigma * rng.std_normal()).collect();
    let truth_gauss = RegisteredFullDistribution::Gaussian {
        mean: mu,
        std_dev: sigma,
    };
    let s_truth = mean_crps(&truth_gauss, &gauss_draws);
    let perturbations = [
        ("shifted-mean", RegisteredFullDistribution::Gaussian { mean: mu + 0.8, std_dev: sigma }),
        ("over-dispersed", RegisteredFullDistribution::Gaussian { mean: mu, std_dev: sigma * 1.6 }),
        ("under-dispersed", RegisteredFullDistribution::Gaussian { mean: mu, std_dev: sigma * 0.55 }),
    ];
    let mut best_pert = f64::INFINITY;
    for (name, pert) in &perturbations {
        let s_p = mean_crps(pert, &gauss_draws);
        if s_p < best_pert {
            best_pert = s_p;
        }
        assert!(
            s_truth <= s_p + tol && s_p > s_truth,
            "CRPS symmetric truth ({s_truth}) must beat {name} ({s_p}) within tol={tol}"
        );
    }
    // Winkler 80% central interval on N(10, 2^2): z_0.9 = 1.2815515655446004.
    let z90 = 1.281_551_565_544_600_4;
    let lo_t = mu - z90 * sigma;
    let hi_t = mu + z90 * sigma;
    let w_truth = mean_interval(lo_t, hi_t, 0.80, &gauss_draws);
    for (name, lo, hi) in [
        ("shifted", lo_t + 1.0, hi_t + 1.0),
        ("too-wide", lo_t - 1.5, hi_t + 1.5),
        ("too-narrow", lo_t + 1.2, hi_t - 1.2),
    ] {
        let w_p = mean_interval(lo, hi, 0.80, &gauss_draws);
        assert!(
            w_truth <= w_p + tol && w_p > w_truth,
            "Winkler symmetric truth ({w_truth}) must beat {name} ({w_p})"
        );
    }

    // --- 2. Asymmetric truth: skewed piecewise-linear CDF [(0,0), (1,0.7), (5,1)] ---
    // Mean = 0.7 * 0.5 + 0.3 * 3.0 = 1.25; Median = 0.5 / 0.7 = 0.7142857...
    let skew_knots = vec![(0.0, 0.0), (1.0, 0.7), (5.0, 1.0)];
    let skew_draws: Vec<f64> = (0..UNIT_DRAWS)
        .map(|_| inv_piecewise_cdf(&skew_knots, rng.uniform01()))
        .collect();
    let truth_skew = RegisteredFullDistribution::PiecewiseLinearCdf {
        knots: skew_knots.clone(),
        tail_convention: TailConvention::BoundedSupport,
    };
    let s_skew_truth = mean_crps(&truth_skew, &skew_draws);
    let skew_perts = [
        (
            "symmetric-uniform",
            RegisteredFullDistribution::PiecewiseLinearCdf {
                knots: vec![(0.0, 0.0), (5.0, 1.0)],
                tail_convention: TailConvention::BoundedSupport,
            },
        ),
        (
            "shifted-right",
            RegisteredFullDistribution::PiecewiseLinearCdf {
                knots: vec![(0.5, 0.0), (1.5, 0.7), (5.5, 1.0)],
                tail_convention: TailConvention::BoundedSupport,
            },
        ),
        (
            "wrong-skew",
            RegisteredFullDistribution::PiecewiseLinearCdf {
                knots: vec![(0.0, 0.0), (1.0, 0.3), (5.0, 1.0)],
                tail_convention: TailConvention::BoundedSupport,
            },
        ),
    ];
    for (name, pert) in &skew_perts {
        let s_p = mean_crps(pert, &skew_draws);
        assert!(
            s_skew_truth <= s_p + tol && s_p > s_skew_truth,
            "CRPS asymmetric truth ({s_skew_truth}) must beat {name} ({s_p})"
        );
    }
    // Winkler 80% central interval on skewed truth: q_0.10 = 0.1/0.7, q_0.90 = 1 + (0.2/0.3)*4.
    let skew_lo = inv_piecewise_cdf(&skew_knots, 0.10);
    let skew_hi = inv_piecewise_cdf(&skew_knots, 0.90);
    let w_skew_truth = mean_interval(skew_lo, skew_hi, 0.80, &skew_draws);
    for (name, lo, hi) in [
        ("symmetric-misplaced", 0.5, 4.5),
        ("too-narrow", skew_lo + 0.4, skew_hi - 1.2),
        ("too-wide", skew_lo - 0.5, skew_hi + 1.5),
    ] {
        let w_p = mean_interval(lo, hi, 0.80, &skew_draws);
        assert!(
            w_skew_truth <= w_p + tol && w_p > w_skew_truth,
            "Winkler asymmetric truth ({w_skew_truth}) must beat {name} ({w_p})"
        );
    }

    // --- 3. Discrete truth: Bernoulli(p_true) for Brier + 3-point discrete law for CRPS/Winkler ---
    for p_true in [0.15_f64, 0.50, 0.80] {
        let b_truth = exact_expected_brier(p_true, p_true);
        for p_pert in [0.05_f64, 0.35, 0.65, 0.95] {
            if (p_pert - p_true).abs() < 1e-9 {
                continue;
            }
            let b_p = exact_expected_brier(p_true, p_pert);
            assert!(
                b_truth < b_p,
                "Brier truth p={p_true} ({b_truth}) must strictly beat p={p_pert} ({b_p})"
            );
        }
    }
    // Discrete 3-point law approximated sharply at {0.0: 0.25, 2.0: 0.50, 6.0: 0.25} via narrow steps (eps=1e-6).
    let eps = 1e-6;
    let disc_knots = vec![
        (0.0 - eps, 0.0),
        (0.0 + eps, 0.25),
        (2.0 - eps, 0.25),
        (2.0 + eps, 0.75),
        (6.0 - eps, 0.75),
        (6.0 + eps, 1.0),
    ];
    let disc_draws: Vec<f64> = (0..UNIT_DRAWS)
        .map(|_| {
            let u = rng.uniform01();
            if u < 0.25 {
                0.0
            } else if u < 0.75 {
                2.0
            } else {
                6.0
            }
        })
        .collect();
    let truth_disc = RegisteredFullDistribution::PiecewiseLinearCdf {
        knots: disc_knots,
        tail_convention: TailConvention::BoundedSupport,
    };
    let pert_disc = RegisteredFullDistribution::PiecewiseLinearCdf {
        knots: vec![
            (0.0 - eps, 0.0),
            (0.0 + eps, 0.50),
            (2.0 - eps, 0.50),
            (2.0 + eps, 0.75),
            (6.0 - eps, 0.75),
            (6.0 + eps, 1.0),
        ],
        tail_convention: TailConvention::BoundedSupport,
    };
    let s_disc_truth = mean_crps(&truth_disc, &disc_draws);
    let s_disc_pert = mean_crps(&pert_disc, &disc_draws);
    assert!(
        s_disc_truth <= s_disc_pert + tol && s_disc_pert > s_disc_truth,
        "CRPS discrete truth ({s_disc_truth}) must beat perturbed discrete ({s_disc_pert})"
    );

    // --- 4. Planted improper scores (CGR-06): BOTH must fail G-DATA-04 propriety ---
    // Planted 1: MAE presented as CRPS on skewed truth: true mean = 1.25 vs median = 0.5/0.7 = 0.7143.
    let mae_truth_mean = planted_mae_as_crps(1.25, &skew_draws);
    let mae_perturbed_median = planted_mae_as_crps(0.5 / 0.7, &skew_draws);
    let mae_violation = mae_truth_mean - mae_perturbed_median;
    assert!(
        exceeds(mae_violation, tol),
        "planted MAE-as-CRPS MUST lose propriety by > tol={tol}: truth_mean_mae={mae_truth_mean}, median_mae={mae_perturbed_median}"
    );

    // Planted 2: absolute probability error presented as Brier: true p=0.75 loses to extreme q=1.0 by 0.125!
    let bad_brier_truth = planted_distorted_brier_expected(0.75, 0.75);
    let bad_brier_extreme = planted_distorted_brier_expected(0.75, 1.0);
    let brier_violation = bad_brier_truth - bad_brier_extreme;
    assert!(
        exceeds(brier_violation, tol),
        "planted distorted Brier MUST lose propriety by > tol={tol}: truth={bad_brier_truth}, extreme={bad_brier_extreme}"
    );

    let mut line = LogLine::check("BD-158.02", "propriety", started);
    line.inputs.push((
        "seed".into(),
        b3(format!("seed:{SEED_BD_158_02:#x}:draws:{UNIT_DRAWS}").as_bytes()),
    ));
    line.extra.push(("truth_mean".into(), json_f64(s_truth)));
    line.extra
        .push(("best_perturbed_mean".into(), json_f64(best_pert)));
    assert!(line.render().is_ok());
}

#[test]
fn bd_158_02_property_propriety_over_random_truths_and_perturbations() {
    let started = Instant::now();
    let tol = propriety_tol();
    let mut rng = Rng(SEED_BD_158_02 ^ 0x5555_aaaa_1111_2222);

    for case in 0..PROP_CASES {
        match case % 3 {
            0 => {
                // Random symmetric Gaussian truth.
                let mu = -5.0 + 10.0 * rng.uniform01();
                let sigma = 0.5 + 2.5 * rng.uniform01();
                let draws: Vec<f64> = (0..PROP_DRAWS)
                    .map(|_| mu + sigma * rng.std_normal())
                    .collect();
                let truth = RegisteredFullDistribution::Gaussian {
                    mean: mu,
                    std_dev: sigma,
                };
                let d_mu = (if rng.uniform01() < 0.5 { -1.0 } else { 1.0 })
                    * (0.3 + 0.7 * rng.uniform01())
                    * sigma;
                let s_factor = 0.6 + 0.8 * rng.uniform01();
                let pert = RegisteredFullDistribution::Gaussian {
                    mean: mu + d_mu,
                    std_dev: sigma * s_factor,
                };
                let m_t = mean_crps(&truth, &draws);
                let m_p = mean_crps(&pert, &draws);
                assert!(
                    m_t <= m_p + tol,
                    "seed={SEED_BD_158_02:#x} case={case} score=CRPS truth=N({mu},{sigma}) pert=N({},{}) truth_mean={m_t} pert_mean={m_p}",
                    mu + d_mu,
                    sigma * s_factor
                );
            }
            1 => {
                // Random asymmetric piecewise-linear truth (CRPS + Winkler 80%).
                let f_mid = 0.15 + 0.70 * rng.uniform01();
                let x_mid = 0.5 + 2.0 * rng.uniform01();
                let x_hi = x_mid + 1.0 + 3.0 * rng.uniform01();
                let knots = vec![(0.0, 0.0), (x_mid, f_mid), (x_hi, 1.0)];
                let draws: Vec<f64> = (0..PROP_DRAWS)
                    .map(|_| inv_piecewise_cdf(&knots, rng.uniform01()))
                    .collect();
                let truth = RegisteredFullDistribution::PiecewiseLinearCdf {
                    knots: knots.clone(),
                    tail_convention: TailConvention::BoundedSupport,
                };
                let pert_f_mid = if f_mid < 0.5 { f_mid + 0.25 } else { f_mid - 0.25 };
                let pert = RegisteredFullDistribution::PiecewiseLinearCdf {
                    knots: vec![(0.0, 0.0), (x_mid, pert_f_mid), (x_hi, 1.0)],
                    tail_convention: TailConvention::BoundedSupport,
                };
                let m_t = mean_crps(&truth, &draws);
                let m_p = mean_crps(&pert, &draws);
                assert!(
                    m_t <= m_p + tol,
                    "seed={SEED_BD_158_02:#x} case={case} score=CRPS-asymmetric f_mid={f_mid} pert_f_mid={pert_f_mid} truth_mean={m_t} pert_mean={m_p}"
                );
                let lo = inv_piecewise_cdf(&knots, 0.10);
                let hi = inv_piecewise_cdf(&knots, 0.90);
                let w_t = mean_interval(lo, hi, 0.80, &draws);
                let shift = 0.4 + 0.6 * rng.uniform01();
                let w_p = mean_interval(lo + shift, hi + shift, 0.80, &draws);
                assert!(
                    w_t <= w_p + tol,
                    "seed={SEED_BD_158_02:#x} case={case} score=Winkler-asymmetric truth_mean={w_t} pert_mean={w_p}"
                );
            }
            _ => {
                // Random discrete Bernoulli truth: exact Brier expectation.
                let p_true = 0.05 + 0.90 * rng.uniform01();
                let mut p_pert = rng.uniform01();
                if (p_pert - p_true).abs() < 0.05 {
                    p_pert = (p_true + 0.20).min(0.99);
                }
                let b_t = exact_expected_brier(p_true, p_true);
                let b_p = exact_expected_brier(p_true, p_pert);
                assert!(
                    b_t <= b_p,
                    "seed={SEED_BD_158_02:#x} case={case} score=Brier p_true={p_true} p_pert={p_pert} truth_mean={b_t} pert_mean={b_p}"
                );
            }
        }
    }

    let mut line = LogLine::check("BD-158.02", "propriety", started);
    line.inputs.push((
        "seed".into(),
        b3(format!("seed:{SEED_BD_158_02:#x}:cases:{PROP_CASES}:draws:{PROP_DRAWS}").as_bytes()),
    ));
    assert!(line.render().is_ok());
}

#[test]
fn bd_158_02_detection_floor_sweep() {
    let tf = ToleranceFile::committed().expect("committed fchem-gate-tolerances.toml");
    let entry = tf
        .get(&TolKey::arm(GateId::G_DATA_04, "propriety"))
        .expect("G-DATA-04 propriety arm tolerance");
    let bound = entry.bound();
    let sweep = FloorSweep::run(bound, |defect| exceeds(defect, bound));
    let floor = sweep
        .checked_floor(bound)
        .expect("monotone checked detection floor");
    assert!((floor - FLOOR_STEP * bound).abs() <= 1e-18);
}
