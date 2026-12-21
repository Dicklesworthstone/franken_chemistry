//! Proper scoring rules with closed forms: CRPS, interval (Winkler), and Brier (plan §10.2, §10.6; G-DATA-04; BD-158.01).
//!
//! No `.powi()` calls are used (CG5-03). Interval, Brier, and piecewise-linear CRPS use pure IEEE-754 arithmetic;
//! Gaussian and quadrature CRPS use `f64::exp` (declared `same-isa` in `CONTRACT.md ## Determinism class`).

use std::fmt;

/// Typed refusal from proper-score evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreRefusal {
    /// Canonical §29.6 code where one exists (e.g. `FCHEM-NUM-NONFINITE`), else `None` for validation errors.
    pub code: Option<&'static str>,
    pub reason: String,
    pub repair: String,
}

impl ScoreRefusal {
    fn nonfinite(what: &str) -> Self {
        Self {
            code: Some("FCHEM-NUM-NONFINITE"),
            reason: format!("{what} is not finite"),
            repair: "supply a finite binary64 value".to_owned(),
        }
    }

    fn invalid(reason: impl Into<String>, repair: impl Into<String>) -> Self {
        Self {
            code: None,
            reason: reason.into(),
            repair: repair.into(),
        }
    }
}

impl fmt::Display for ScoreRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} (repair: {})",
            self.code.unwrap_or("score-validation"),
            self.reason,
            self.repair
        )
    }
}

impl std::error::Error for ScoreRefusal {}

/// Diagnostics attached to a proper score.
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreDiagnostics {
    pub method: &'static str,
    /// For interval scores: whether `y` lay in `[lo, hi]`.
    pub empirical_coverage: Option<bool>,
    /// Declared upper bound on quadrature error when a quadrature fallback is used.
    pub quadrature_error_bound: Option<f64>,
}

/// Output of a proper scoring rule (lower is better; strictly proper).
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreValue {
    pub score: f64,
    pub diagnostics: ScoreDiagnostics,
}

/// Tail convention for a piecewise-linear CDF (§10.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TailConvention {
    /// Zero probability mass outside `[x_0, x_k]` (`F(x)=0` for `x <= x_0`, `F(x)=1` for `x >= x_k`).
    BoundedSupport,
}

/// A registered full predictive distribution for [`crps`].
pub enum RegisteredFullDistribution {
    /// Normal distribution `N(mean, std_dev^2)` with exact closed-form CRPS.
    Gaussian { mean: f64, std_dev: f64 },
    /// Piecewise-linear CDF through knots `(x_i, F_i)` with `x_0 < ... < x_k`, `F_0 = 0`, `F_k = 1`.
    PiecewiseLinearCdf {
        knots: Vec<(f64, f64)>,
        tail_convention: TailConvention,
    },
    /// Declared quadrature fallback over `[support_lo, support_hi]` with declared error bound.
    QuadratureCdf {
        support_lo: f64,
        support_hi: f64,
        n_intervals: usize,
        declared_error_bound: f64,
        cdf: Box<dyn Fn(f64) -> f64 + Send + Sync>,
    },
}

/// Continuous Ranked Probability Score (CRPS) for a [`RegisteredFullDistribution`] at observation `y`.
pub fn crps(dist: &RegisteredFullDistribution, y: f64) -> Result<ScoreValue, ScoreRefusal> {
    if !y.is_finite() {
        return Err(ScoreRefusal::nonfinite("observation y"));
    }
    match dist {
        RegisteredFullDistribution::Gaussian { mean, std_dev } => {
            if !mean.is_finite() || !std_dev.is_finite() {
                return Err(ScoreRefusal::nonfinite("Gaussian parameters"));
            }
            if *std_dev <= 0.0 {
                return Err(ScoreRefusal::invalid(
                    format!("Gaussian std_dev must be > 0, got {std_dev}"),
                    "supply a strictly positive std_dev",
                ));
            }
            let z = (y - mean) / std_dev;
            let phi_z = std_normal_pdf(z);
            let big_phi_z = std_normal_cdf(z);
            let inv_sqrt_pi = std::f64::consts::FRAC_2_SQRT_PI * 0.5;
            let raw = std_dev * (z * (2.0 * big_phi_z - 1.0) + 2.0 * phi_z - inv_sqrt_pi);
            let score = if raw < 0.0 && raw > -1e-15 * std_dev { 0.0 } else { raw };
            Ok(ScoreValue {
                score,
                diagnostics: ScoreDiagnostics {
                    method: "crps-gaussian-closed-form",
                    empirical_coverage: None,
                    quadrature_error_bound: None,
                },
            })
        }
        RegisteredFullDistribution::PiecewiseLinearCdf {
            knots,
            tail_convention: TailConvention::BoundedSupport,
        } => {
            if knots.len() < 2 {
                return Err(ScoreRefusal::invalid(
                    "PiecewiseLinearCdf requires at least 2 knots",
                    "supply >= 2 sorted knots starting at F=0 and ending at F=1",
                ));
            }
            for &(x, f) in knots {
                if !x.is_finite() || !f.is_finite() {
                    return Err(ScoreRefusal::nonfinite("PiecewiseLinearCdf knot"));
                }
                if !(0.0..=1.0).contains(&f) {
                    return Err(ScoreRefusal::invalid(
                        format!("CDF value {f} outside [0, 1]"),
                        "ensure 0 <= F(x) <= 1",
                    ));
                }
            }
            if knots[0].1 != 0.0 || knots[knots.len() - 1].1 != 1.0 {
                return Err(ScoreRefusal::invalid(
                    "PiecewiseLinearCdf must satisfy F(x_0) = 0 and F(x_k) = 1",
                    "anchor support endpoints at F=0 and F=1",
                ));
            }
            for w in knots.windows(2) {
                if w[1].0 <= w[0].0 || w[1].1 < w[0].1 {
                    return Err(ScoreRefusal::invalid(
                        "PiecewiseLinearCdf knots must have strictly increasing x and non-decreasing F",
                        "sort knots with strictly increasing x and monotone F",
                    ));
                }
            }
            let x_min = knots[0].0;
            let x_max = knots[knots.len() - 1].0;
            let mut total = 0.0;
            // Tail contributions outside [x_min, x_max]:
            if y < x_min {
                total += x_min - y;
            } else if y > x_max {
                total += y - x_max;
            }
            for w in knots.windows(2) {
                let (x0, f0) = w[0];
                let (x1, f1) = w[1];
                if y <= x0 {
                    // Indicator is 1 on whole segment: integrate (F(x) - 1)^2.
                    total += linear_sq_integral(x1 - x0, f0 - 1.0, f1 - 1.0);
                } else if y >= x1 {
                    // Indicator is 0 on whole segment: integrate F(x)^2.
                    total += linear_sq_integral(x1 - x0, f0, f1);
                } else {
                    // Split segment at y.
                    let t = (y - x0) / (x1 - x0);
                    let fy = f0 + t * (f1 - f0);
                    total += linear_sq_integral(y - x0, f0, fy);
                    total += linear_sq_integral(x1 - y, fy - 1.0, f1 - 1.0);
                }
            }
            Ok(ScoreValue {
                score: total,
                diagnostics: ScoreDiagnostics {
                    method: "crps-piecewise-linear-closed-form",
                    empirical_coverage: None,
                    quadrature_error_bound: None,
                },
            })
        }
        RegisteredFullDistribution::QuadratureCdf {
            support_lo,
            support_hi,
            n_intervals,
            declared_error_bound,
            cdf,
        } => {
            if !support_lo.is_finite()
                || !support_hi.is_finite()
                || !declared_error_bound.is_finite()
            {
                return Err(ScoreRefusal::nonfinite("QuadratureCdf parameters"));
            }
            if support_lo >= support_hi || *n_intervals < 2 || *declared_error_bound <= 0.0 {
                return Err(ScoreRefusal::invalid(
                    "QuadratureCdf requires support_lo < support_hi, n_intervals >= 2, declared_error_bound > 0",
                    "supply a valid integration interval, panel count, and positive error bound",
                ));
            }
            // Split integral cleanly at y so composite Simpson never straddles the step discontinuity.
            let mut total = 0.0;
            if y < *support_lo {
                total += *support_lo - y;
                total += simpson(*support_lo, *support_hi, *n_intervals, |x| {
                    let d = cdf(x) - 1.0;
                    d * d
                })?;
            } else if y > *support_hi {
                total += simpson(*support_lo, *support_hi, *n_intervals, |x| {
                    let f = cdf(x);
                    f * f
                })?;
                total += y - *support_hi;
            } else {
                let left = simpson(*support_lo, y, *n_intervals, |x| {
                    let f = cdf(x);
                    f * f
                })?;
                let right = simpson(y, *support_hi, *n_intervals, |x| {
                    let d = cdf(x) - 1.0;
                    d * d
                })?;
                total += left + right;
            }
            Ok(ScoreValue {
                score: total,
                diagnostics: ScoreDiagnostics {
                    method: "crps-quadrature-simpson",
                    empirical_coverage: None,
                    quadrature_error_bound: Some(*declared_error_bound),
                },
            })
        }
    }
}

/// Winkler interval score for a central interval `[lo, hi]` at nominal level `1 - alpha` (`nominal_level` in `(0, 1)`).
///
/// `S_alpha(l, u; y) = (u - l) + (2/alpha)(l - y) * 1_{y < l} + (2/alpha)(y - u) * 1_{y > u}`.
pub fn interval_score(
    lo: f64,
    hi: f64,
    nominal_level: f64,
    y: f64,
) -> Result<ScoreValue, ScoreRefusal> {
    if !lo.is_finite() || !hi.is_finite() || !nominal_level.is_finite() || !y.is_finite() {
        return Err(ScoreRefusal::nonfinite("interval_score argument"));
    }
    if lo > hi {
        return Err(ScoreRefusal::invalid(
            format!("interval lo ({lo}) > hi ({hi})"),
            "supply ordered bounds with lo <= hi",
        ));
    }
    if !(nominal_level > 0.0 && nominal_level < 1.0) {
        return Err(ScoreRefusal::invalid(
            format!("nominal_level ({nominal_level}) must lie strictly in (0, 1) so alpha in (0, 1)"),
            "supply a central coverage level in (0, 1), e.g. 0.50, 0.80, or 0.95",
        ));
    }
    let alpha = 1.0 - nominal_level;
    let width = hi - lo;
    let penalty = if y < lo {
        (2.0 / alpha) * (lo - y)
    } else if y > hi {
        (2.0 / alpha) * (y - hi)
    } else {
        0.0
    };
    let covered = y >= lo && y <= hi;
    Ok(ScoreValue {
        score: width + penalty,
        diagnostics: ScoreDiagnostics {
            method: "winkler-interval-closed-form",
            empirical_coverage: Some(covered),
            quadrature_error_bound: None,
        },
    })
}

/// Brier score `(p - 1_y)^2` for a binary event probability `p` in `[0, 1]`.
pub fn brier_score(p: f64, y: bool) -> Result<ScoreValue, ScoreRefusal> {
    if !p.is_finite() {
        return Err(ScoreRefusal::nonfinite("probability p"));
    }
    if !(0.0..=1.0).contains(&p) {
        return Err(ScoreRefusal::invalid(
            format!("probability p ({p}) outside [0, 1]"),
            "supply p in [0, 1]",
        ));
    }
    let o = if y { 1.0 } else { 0.0 };
    let diff = p - o;
    Ok(ScoreValue {
        score: diff * diff,
        diagnostics: ScoreDiagnostics {
            method: "brier-event-closed-form",
            empirical_coverage: None,
            quadrature_error_bound: None,
        },
    })
}

/// Pairwise Brier score over a pairwise ordering probability (`flip_prob`) in `[0, 1]` (§10.2).
pub fn pairwise_brier_score(flip_prob: f64, flipped: bool) -> Result<ScoreValue, ScoreRefusal> {
    let mut val = brier_score(flip_prob, flipped)?;
    val.diagnostics.method = "brier-pairwise-closed-form";
    Ok(val)
}

/// Exact integral of a linear function squared over width `dx`: `dx * (a^2 + a*b + b^2) / 3`.
fn linear_sq_integral(dx: f64, a: f64, b: f64) -> f64 {
    dx * (a * a + a * b + b * b) / 3.0
}

fn simpson(a: f64, b: f64, n_in: usize, f: impl Fn(f64) -> f64) -> Result<f64, ScoreRefusal> {
    if a == b {
        return Ok(0.0);
    }
    let n = if n_in.is_multiple_of(2) { n_in } else { n_in + 1 };
    let h = (b - a) / (n as f64);
    let mut sum = check_eval(f(a))? + check_eval(f(b))?;
    for i in 1..n {
        let x = a + (i as f64) * h;
        let w = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += w * check_eval(f(x))?;
    }
    Ok(sum * (h / 3.0))
}

fn check_eval(v: f64) -> Result<f64, ScoreRefusal> {
    if !v.is_finite() {
        return Err(ScoreRefusal::nonfinite("CDF integrand value"));
    }
    Ok(v)
}

fn std_normal_pdf(z: f64) -> f64 {
    let inv_sqrt_2pi = std::f64::consts::FRAC_2_SQRT_PI * 0.5 * std::f64::consts::FRAC_1_SQRT_2;
    inv_sqrt_2pi * (-0.5 * z * z).exp()
}

fn std_normal_cdf(z: f64) -> f64 {
    0.5 * erfc_cody(-z * std::f64::consts::FRAC_1_SQRT_2)
}

/// W. J. Cody (1969) rational Chebyshev approximation for `erfc(x)`, accurate to `< 1e-15` across `R`.
#[allow(clippy::excessive_precision)]
fn erfc_cody(x: f64) -> f64 {
    let y = x.abs();
    if y <= 0.46875 {
        let z = y * y;
        let p = [
            3.16112374387056560e00,
            1.13864154151050156e02,
            3.77485237685302021e02,
            3.20937758913846947e03,
            1.85777706184603153e-1,
        ];
        let q = [
            2.36012909523441209e01,
            2.44024637934444173e02,
            1.28261652607737228e03,
            2.84423683343917062e03,
        ];
        let num = (((p[4] * z + p[0]) * z + p[1]) * z + p[2]) * z + p[3];
        let den = (((z + q[0]) * z + q[1]) * z + q[2]) * z + q[3];
        let erf_val = x * num / den;
        return 1.0 - erf_val;
    }
    let erfc_pos = if y <= 4.0 {
        let p = [
            5.64188496988670089e-1,
            8.88314979438837594e00,
            6.61191906371416295e01,
            2.98635138197400131e02,
            8.81952221241769090e02,
            1.71204761263407058e03,
            2.05107837782607147e03,
            1.23033935479799725e03,
            2.15311535474403846e-8,
        ];
        let q = [
            1.57449261107098347e01,
            1.17693950891312499e02,
            5.37181101862009858e02,
            1.62138957456669019e03,
            3.29079923573345963e03,
            4.36261909014324716e03,
            3.43936767414372164e03,
            1.23033935480374942e03,
        ];
        let num = (((((((p[8] * y + p[0]) * y + p[1]) * y + p[2]) * y + p[3]) * y + p[4]) * y
            + p[5])
            * y
            + p[6])
            * y
            + p[7];
        let den = (((((((y + q[0]) * y + q[1]) * y + q[2]) * y + q[3]) * y + q[4]) * y + q[5]) * y
            + q[6])
            * y
            + q[7];
        let ysq = (y * 16.0).trunc() / 16.0;
        let del = (y - ysq) * (y + ysq);
        (-ysq * ysq).exp() * (-del).exp() * (num / den)
    } else if y < 27.0 {
        let z = 1.0 / (y * y);
        let p = [
            3.05326634961232344e-1,
            3.60344899949804439e-1,
            1.25781726111229246e-1,
            1.60837851487422766e-2,
            6.58749161529837803e-4,
            1.63153871373020978e-2,
        ];
        let q = [
            2.56852019228982242e00,
            1.87295284992346047e00,
            5.27905102951428412e-1,
            6.05183413124413191e-2,
            2.33520497626869185e-3,
        ];
        let num = ((((p[5] * z + p[0]) * z + p[1]) * z + p[2]) * z + p[3]) * z + p[4];
        let den = ((((z + q[0]) * z + q[1]) * z + q[2]) * z + q[3]) * z + q[4];
        let inv_sqrt_pi = std::f64::consts::FRAC_2_SQRT_PI * 0.5;
        let ysq = (y * 16.0).trunc() / 16.0;
        let del = (y - ysq) * (y + ysq);
        (-ysq * ysq).exp() * (-del).exp() * ((inv_sqrt_pi - z * num / den) / y)
    } else {
        0.0
    };
    if x < 0.0 { 2.0 - erfc_pos } else { erfc_pos }
}
