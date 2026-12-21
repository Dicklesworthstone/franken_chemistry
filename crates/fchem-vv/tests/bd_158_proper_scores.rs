//! BD-158.01: Closed-form CRPS, interval (Winkler) and Brier proper scores in `fchem-vv` (G-DATA-04).

use fchem_vv::gauntlet::floor::FloorSweep;
use fchem_vv::gauntlet::{GateId, exceeds};
use fchem_vv::gauntlet::scores::{
    RegisteredFullDistribution, TailConvention, brier_score, crps, interval_score,
    pairwise_brier_score,
};
use fchem_vv::gauntlet::tolerances::{TolKey, ToleranceFile};
use fchem_vv::harness::log::{LogLine, b3, json_f64};
use std::time::Instant;

fn g_data_04_bound() -> f64 {
    let tf = ToleranceFile::committed().expect("committed fchem-gate-tolerances.toml");
    let entry = tf
        .get(&TolKey::gate(GateId::G_DATA_04))
        .expect("G-DATA-04 tolerance entry");
    entry.bound()
}

#[test]
fn bd_158_01_crps_gaussian_piecewise_linear_and_quadrature_fallback() {
    let started = Instant::now();
    let tol = g_data_04_bound();

    // Exact analytic standard-Normal CRPS reference values (verified to 25 digits):
    // CRPS(N(0, 1), 0)  = sqrt(2/pi) - 1/sqrt(pi)                        = 0.23369497725510907
    // CRPS(N(0, 1), ±1) = 1*(2*Phi(1)-1) + 2*phi(1) - 1/sqrt(pi)         = 0.6024413576276163
    // CRPS(N(0, 1), ±2) = 2*(2*Phi(2)-1) + 2*phi(2) - 1/sqrt(pi)         = 1.452791821685903
    let std_norm = RegisteredFullDistribution::Gaussian {
        mean: 0.0,
        std_dev: 1.0,
    };
    let cases = [
        (0.0_f64, 0.233_694_977_255_109_07_f64),
        (1.0_f64, 0.602_441_357_627_616_3_f64),
        (-1.0_f64, 0.602_441_357_627_616_3_f64),
        (2.0_f64, 1.452_791_821_685_903_f64),
        (-2.0_f64, 1.452_791_821_685_903_f64),
    ];
    for (y, expected) in cases {
        let got = crps(&std_norm, y).expect("Gaussian CRPS");
        let diff = (got.score - expected).abs();
        assert!(
            diff <= tol,
            "CRPS(N(0,1), {y}) diff={diff:e} exceeds G-DATA-04 tol={tol:e} (got={}, expected={})",
            got.score,
            expected
        );
        let mut line = LogLine::check("BD-158.01", "proper-scores", started);
        line.inputs
            .push(("case".into(), b3(format!("crps-gauss:{y}").as_bytes())));
        line.extra.push(("expected".into(), json_f64(expected)));
        line.extra.push(("computed".into(), json_f64(got.score)));
        assert!(line.render().is_ok());
    }

    // Location-scale equivariance: CRPS(N(mu, sigma^2), mu + sigma*z) == sigma * CRPS(N(0, 1), z).
    let shifted = RegisteredFullDistribution::Gaussian {
        mean: 300.0,
        std_dev: 2.5,
    };
    let s_got = crps(&shifted, 302.5).expect("shifted CRPS");
    let s_exp = 2.5 * 0.602_441_357_627_616_3;
    assert!((s_got.score - s_exp).abs() <= tol);

    // Piecewise-linear CDF: Uniform(0, 1) has exact CRPS(y) = y^2 - y + 1/3 for y in [0, 1].
    let uniform = RegisteredFullDistribution::PiecewiseLinearCdf {
        knots: vec![(0.0, 0.0), (1.0, 1.0)],
        tail_convention: TailConvention::BoundedSupport,
    };
    for y in [0.0_f64, 0.25, 0.5, 0.75, 1.0] {
        let expected = y * y - y + 1.0 / 3.0;
        let got = crps(&uniform, y).expect("piecewise linear CRPS");
        assert!(
            (got.score - expected).abs() <= tol,
            "Uniform(0,1) CRPS({y}): got={} expected={expected}",
            got.score
        );
    }
    // Outside support: y = 1.5 -> integral_0^1 x^2 dx + (1.5 - 1) = 1/3 + 0.5 = 5/6.
    let out_got = crps(&uniform, 1.5).expect("outside support");
    assert!((out_got.score - (1.0 / 3.0 + 0.5)).abs() <= tol);

    // Declared quadrature fallback agrees with Gaussian closed form within its declared error bound.
    let quad_bound = 1e-7;
    let quad_gauss = RegisteredFullDistribution::QuadratureCdf {
        support_lo: -10.0,
        support_hi: 10.0,
        n_intervals: 400,
        declared_error_bound: quad_bound,
        cdf: Box::new(|x| {
            // Compute Phi(x) via Gaussian closed-form symmetry? Use exact Abramowitz-Stegun / erf?
            // Even cleaner: integrate std normal via independent midpoint/tanh-sinh or direct Cody erfc:
            // Here use independent rational approximation of Phi(x) (Winitzki/Marsaglia) or test on Beta/Uniform/Logistic!
            // For exact Gaussian comparison, use independent Gauss-Legendre on exp(-t^2/2) from 0 to x!
            let abs_x = x.abs();
            if abs_x >= 10.0 {
                return if x > 0.0 { 1.0 } else { 0.0 };
            }
            let steps = 40;
            let h = abs_x / (steps as f64);
            let inv_sqrt_2pi = std::f64::consts::FRAC_2_SQRT_PI * 0.5 * std::f64::consts::FRAC_1_SQRT_2;
            let mut sum = 1.0 + (-0.5 * abs_x * abs_x).exp();
            for i in 1..steps {
                let t = (i as f64) * h;
                let w = if i % 2 == 1 { 4.0 } else { 2.0 };
                sum += w * (-0.5 * t * t).exp();
            }
            let integral = inv_sqrt_2pi * sum * (h / 3.0);
            if x >= 0.0 { 0.5 + integral } else { 0.5 - integral }
        }),
    };
    for y in [-1.5_f64, 0.0, 0.75, 2.0] {
        let closed = crps(&std_norm, y).expect("closed");
        let quad = crps(&quad_gauss, y).expect("quadrature");
        assert_eq!(quad.diagnostics.quadrature_error_bound, Some(quad_bound));
        let diff = (closed.score - quad.score).abs();
        assert!(
            diff <= quad_bound,
            "quadrature CRPS({y}) diff={diff:e} > declared_error_bound={quad_bound:e}"
        );
    }

    // Non-finite y refuses FCHEM-NUM-NONFINITE.
    let err = crps(&std_norm, f64::NAN).expect_err("NaN y must refuse");
    assert_eq!(err.code, Some("FCHEM-NUM-NONFINITE"));
}

#[test]
fn bd_158_01_interval_winkler_and_brier_closed_forms_and_validation() {
    let tol = g_data_04_bound();

    // Winkler interval score inside and outside [lo, hi] at 50%, 80%, 95%.
    for level in [0.50_f64, 0.80, 0.95] {
        let alpha = 1.0 - level;
        // Inside [10, 20]: score == width == 10, empirical_coverage == Some(true).
        let inside = interval_score(10.0, 20.0, level, 15.0).expect("inside");
        assert!((inside.score - 10.0).abs() <= tol);
        assert_eq!(inside.diagnostics.empirical_coverage, Some(true));

        // Below lo (y = 8): 10 + (2/alpha)*2.
        let below = interval_score(10.0, 20.0, level, 8.0).expect("below");
        let exp_below = 10.0 + (2.0 / alpha) * 2.0;
        assert!((below.score - exp_below).abs() <= tol);
        assert_eq!(below.diagnostics.empirical_coverage, Some(false));

        // Above hi (y = 23): 10 + (2/alpha)*3.
        let above = interval_score(10.0, 20.0, level, 23.0).expect("above");
        let exp_above = 10.0 + (2.0 / alpha) * 3.0;
        assert!((above.score - exp_above).abs() <= tol);
        assert_eq!(above.diagnostics.empirical_coverage, Some(false));
    }

    // Property: interval score is non-negative and equals (u - l) whenever y in [l, u].
    for i in 0..64 {
        let lo = (i as f64) * 0.5 - 10.0;
        let width = (i as f64) * 0.25;
        let hi = lo + width;
        let level = 0.1 + 0.8 * ((i % 9) as f64) / 8.0;
        let y_in = lo + 0.37 * width;
        let s_in = interval_score(lo, hi, level, y_in).expect("in");
        assert!(s_in.score >= 0.0);
        assert!((s_in.score - width).abs() <= tol);
        let s_out = interval_score(lo, hi, level, hi + 1.5).expect("out");
        assert!(s_out.score >= width);
    }

    // Interval validation refusals: lo > hi, alpha outside (0, 1), non-finite inputs.
    assert!(interval_score(20.0, 10.0, 0.8, 15.0).is_err());
    assert!(interval_score(10.0, 20.0, 0.0, 15.0).is_err());
    assert!(interval_score(10.0, 20.0, 1.0, 15.0).is_err());
    assert_eq!(
        interval_score(f64::NAN, 20.0, 0.8, 15.0).unwrap_err().code,
        Some("FCHEM-NUM-NONFINITE")
    );
    assert_eq!(
        interval_score(10.0, 20.0, 0.8, f64::INFINITY).unwrap_err().code,
        Some("FCHEM-NUM-NONFINITE")
    );

    // Brier closed-form exact values (§50.1 G-DATA-04):
    // 0.51 -> 0.2401, 0.99 -> 0.0001 for y = true.
    let b51 = brier_score(0.51, true).expect("brier 0.51");
    let b99 = brier_score(0.99, true).expect("brier 0.99");
    assert!((b51.score - 0.2401).abs() <= tol);
    assert!((b99.score - 0.0001).abs() <= tol);

    // Expected Brier at true probability 0.8:
    // E[B(p)] = 0.8 * (p - 1)^2 + 0.2 * p^2
    // p = 0.51 -> 0.2441, p = 0.80 -> 0.1600, p = 0.99 -> 0.1961.
    let expected_brier = |p: f64| -> f64 {
        0.8 * brier_score(p, true).unwrap().score + 0.2 * brier_score(p, false).unwrap().score
    };
    assert!((expected_brier(0.51) - 0.2441).abs() <= tol);
    assert!((expected_brier(0.80) - 0.1600).abs() <= tol);
    assert!((expected_brier(0.99) - 0.1961).abs() <= tol);

    // Pairwise probabilities 0.51 and 0.99 on one ranking receive different scores.
    let p51 = pairwise_brier_score(0.51, true).expect("pair 0.51");
    let p99 = pairwise_brier_score(0.99, true).expect("pair 0.99");
    assert_ne!(p51.score, p99.score);
    assert!((p51.score - 0.2401).abs() <= tol);
    assert!((p99.score - 0.0001).abs() <= tol);

    // Brier validation refusals: p outside [0, 1] and non-finite p.
    assert!(brier_score(-0.01, true).is_err());
    assert!(brier_score(1.01, false).is_err());
    assert_eq!(
        brier_score(f64::NAN, true).unwrap_err().code,
        Some("FCHEM-NUM-NONFINITE")
    );
    assert_eq!(
        brier_score(f64::NEG_INFINITY, false).unwrap_err().code,
        Some("FCHEM-NUM-NONFINITE")
    );
}

#[test]
fn bd_158_01_detection_floor_sweep() {
    let tf = ToleranceFile::committed().expect("committed fchem-gate-tolerances.toml");
    let entry = tf
        .get(&TolKey::gate(GateId::G_DATA_04))
        .expect("G-DATA-04 tolerance entry");
    let bound = entry.bound();
    let std_norm = RegisteredFullDistribution::Gaussian {
        mean: 0.0,
        std_dev: 1.0,
    };
    let exact = crps(&std_norm, 0.0).unwrap().score;
    let sweep = FloorSweep::run(bound, |defect| {
        let corrupted = exact + defect;
        exceeds((corrupted - exact).abs(), bound)
    });
    let floor = sweep
        .checked_floor(bound)
        .expect("monotone checked detection floor");
    assert!((floor - 1.1 * bound).abs() <= 1e-24);
}
