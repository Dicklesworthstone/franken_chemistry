//! Statistical-mechanics distribution tests at frozen `α = 0.01` with `n_eff` computed strictly
//! from the measured autocorrelation (`BD-402.03`; plan §48.5 `G-VV-CG2-61`).
//!
//! Pure std-only `f64` statistics with `#![forbid(unsafe_code)]` and zero `#[allow]`:
//! - `ALPHA = 0.01` is a frozen compile-time constant that no caller can override at run time.
//! - `n_eff = n / (1 + 2 Σ ρ_k)` is estimated exclusively from a measured time series via Geyer's
//!   initial-positive-sequence (IPS) window (`Γ_m = ρ_{2m} + ρ_{2m+1} > 0`), never from a raw count.
//! - Power planning computes the exact chi-squared `n_eff` needed for power `0.90` against a
//!   declared variance ratio (ratio `0.8` -> `n_eff = 537 ≈ 540`). Any run whose `n_eff` falls
//!   below the plan is reported as `StatOutcome::Underpowered`, never `Pass`.

#![forbid(unsafe_code)]

use std::fmt;

/// Frozen significance level for all `G-VV-CG2-61` ensemble tests (`BD-402.03`).
/// Not configurable by any caller at run time.
pub const ALPHA: f64 = 0.01;

/// Default target detection power for variance-ratio planning (`BD-402.03`).
pub const DEFAULT_POWER: f64 = 0.90;

/// Canonical window-rule label recorded in receipts and logs.
pub const WINDOW_RULE_IPS: &str = "geyer-initial-positive-sequence";

/// Canonical distribution-test label recorded with every KS result.
pub const DIST_TEST_KS_DECORRELATED: &str = "kolmogorov-smirnov-decorrelated";

/// Error returned when a measured series or test input is invalid.
#[derive(Clone, Debug, PartialEq)]
pub enum StatsError {
    /// Series has fewer than the minimum required samples (`n < 4`).
    SeriesTooShort { len: usize, min_required: usize },
    /// Series contains `NaN` or infinite values.
    NonFiniteInput { context: &'static str },
    /// Series has zero (or non-positive) variance, so autocorrelation is undefined.
    ZeroVariance,
    /// Caller attempted to supply a raw sample count in place of a measured series (`CG2-61` defect).
    RawCountRejected { raw_count: usize },
    /// Invalid statistical parameter (e.g., non-positive variance, ratio outside `(0, 1)` or `== 1`).
    InvalidParameter(String),
}

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SeriesTooShort { len, min_required } => {
                write!(f, "series too short: len={len} < min_required={min_required}")
            }
            Self::NonFiniteInput { context } => {
                write!(f, "non-finite input encountered in {context}")
            }
            Self::ZeroVariance => {
                f.write_str("series has zero variance; autocorrelation and n_eff are undefined")
            }
            Self::RawCountRejected { raw_count } => write!(
                f,
                "CG2-61 defect: raw sample count {raw_count} rejected; n_eff must be computed from the measured series"
            ),
            Self::InvalidParameter(msg) => write!(f, "invalid statistical parameter: {msg}"),
        }
    }
}

impl std::error::Error for StatsError {}

/// Outcome of a frozen-`α = 0.01` statistical ensemble test (`BD-402.03`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatOutcome {
    /// `n_eff` met the power plan and the test did not reject at frozen `α = 0.01`.
    Pass,
    /// `n_eff` met the power plan and the test rejected at frozen `α = 0.01`.
    Fail,
    /// `n_eff` fell below the required power plan — never reported as `Pass`.
    Underpowered,
}

impl StatOutcome {
    /// Canonical §56.0 log outcome string (`PASS`, `FAIL`, or `PENDING` for underpowered).
    #[must_use]
    pub const fn log_outcome(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Fail => "FAIL",
            Self::Underpowered => "PENDING",
        }
    }

    /// Human-readable status token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::Underpowered => "underpowered",
        }
    }
}

/// Explicitly reject any caller passing a raw sample count instead of a measured series (`BD-402.03`).
pub fn reject_raw_sample_count(raw_count: usize) -> Result<AutocorrEstimate, StatsError> {
    Err(StatsError::RawCountRejected { raw_count })
}

/// Measured autocorrelation and effective sample size from a time series.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AutocorrEstimate {
    /// Raw sample count `n`.
    pub n: usize,
    /// Sample mean.
    pub mean: f64,
    /// Unbiased sample variance `s^2 = (1 / (n - 1)) Σ (x_i - mean)^2`.
    pub sample_variance: f64,
    /// Estimated integrated autocorrelation time `τ_int = 1 + 2 Σ ρ_k >= 1`.
    pub tau_int: f64,
    /// Effective independent sample size `n_eff = n / τ_int`.
    pub n_eff: f64,
    /// Number of autocorrelation lags summed (`2*M - 1`, or `0` if `M = 0`).
    pub window_lags: usize,
    /// Window rule identifier (`WINDOW_RULE_IPS`).
    pub window_rule: &'static str,
}

/// Estimate integrated autocorrelation time `τ_int` and effective sample size `n_eff` from
/// `series` using Geyer's initial-positive-sequence (IPS) window:
///
/// `Γ_m = ρ_{2m} + ρ_{2m+1}` for `m = 0, 1, ...` (`ρ_0 = 1`), summed while `Γ_m > 0`, giving
/// `τ_int = (-1 + 2 Σ_{m=0}^{M-1} Γ_m).max(1.0)` and `n_eff = n / τ_int`.
///
/// Lags are computed in cache-friendly 8-lag fused blocks to keep `n = 10^6` series fast.
pub fn estimate_autocorr_n_eff(series: &[f64]) -> Result<AutocorrEstimate, StatsError> {
    const MIN_LEN: usize = 8;
    const BLOCK: usize = 8; // 4 Geyer pairs per pass over centered series.

    let n = series.len();
    if n < MIN_LEN {
        return Err(StatsError::SeriesTooShort {
            len: n,
            min_required: MIN_LEN,
        });
    }

    let mut sum = 0.0_f64;
    for &x in series {
        if !x.is_finite() {
            return Err(StatsError::NonFiniteInput {
                context: "estimate_autocorr_n_eff",
            });
        }
        sum += x;
    }
    let n_f = n as f64;
    let mean = sum / n_f;

    let mut centered = Vec::with_capacity(n);
    let mut sum_sq = 0.0_f64;
    for &x in series {
        let d = x - mean;
        sum_sq += d * d;
        centered.push(d);
    }
    let c0 = sum_sq / n_f;
    if !(c0.is_finite() && c0 > 0.0) {
        return Err(StatsError::ZeroVariance);
    }
    let sample_variance = sum_sq / ((n - 1) as f64);
    let inv_sum_sq = 1.0 / sum_sq;

    // Maximum lag capped at n / 4 (standard autocorrelation validity limit).
    let max_lag = (n / 4).max(2);
    let mut gamma_sum = 0.0_f64;
    let mut window_lags = 0usize;

    // Pair m = 0 uses ρ_0 = 1 and ρ_1. Compute lags in blocks of 8 (4 pairs per block).
    let mut block_start = 1usize;
    let mut done = false;

    // Track ρ_0 = 1.0 alongside computed lags [block_start .. block_start + BLOCK].
    let mut prev_even_rho = 1.0_f64; // ρ_0 for pair m = 0
    let mut need_odd_for_prev = true;

    while !done && block_start <= max_lag {
        let lags_in_block = BLOCK.min(max_lag - block_start + 1);
        let mut dots = [0.0_f64; BLOCK];

        // Compute `lags_in_block` dot products in a single cache-hot pass over `centered`.
        let limit = n - (block_start + lags_in_block - 1);
        if lags_in_block == BLOCK {
            let mut d0 = 0.0_f64;
            let mut d1 = 0.0_f64;
            let mut d2 = 0.0_f64;
            let mut d3 = 0.0_f64;
            let mut d4 = 0.0_f64;
            let mut d5 = 0.0_f64;
            let mut d6 = 0.0_f64;
            let mut d7 = 0.0_f64;
            let s = centered.as_slice();
            let base = block_start;
            for i in 0..limit {
                let yi = s[i];
                let off = i + base;
                d0 += yi * s[off];
                d1 += yi * s[off + 1];
                d2 += yi * s[off + 2];
                d3 += yi * s[off + 3];
                d4 += yi * s[off + 4];
                d5 += yi * s[off + 5];
                d6 += yi * s[off + 6];
                d7 += yi * s[off + 7];
            }
            dots = [d0, d1, d2, d3, d4, d5, d6, d7];
        } else {
            for (j, dot) in dots.iter_mut().enumerate().take(lags_in_block) {
                let lag = block_start + j;
                let mut acc = 0.0_f64;
                for i in 0..(n - lag) {
                    acc += centered[i] * centered[i + lag];
                }
                *dot = acc;
            }
        }
        // Handle the tiny tail `[limit .. n - lag]` for full blocks.
        if lags_in_block == BLOCK {
            for (j, dot) in dots.iter_mut().enumerate() {
                let lag = block_start + j;
                for i in limit..(n - lag) {
                    *dot += centered[i] * centered[i + lag];
                }
            }
        }

        for (j, &dot) in dots.iter().enumerate().take(lags_in_block) {
            let lag = block_start + j;
            let rho = dot * inv_sum_sq;
            if need_odd_for_prev {
                // Completes pair Γ_m = ρ_{2m} + ρ_{2m+1}.
                let gamma_m = prev_even_rho + rho;
                if lag == 1 {
                    // m = 0 pair (1 + ρ_1): always include if positive; if negative, stop.
                    if gamma_m > 0.0 {
                        gamma_sum += gamma_m;
                        window_lags = 1;
                    } else {
                        done = true;
                        break;
                    }
                } else if gamma_m > 0.0 {
                    gamma_sum += gamma_m;
                    window_lags = lag;
                } else {
                    done = true;
                    break;
                }
                need_odd_for_prev = false;
            } else {
                prev_even_rho = rho;
                need_odd_for_prev = true;
            }
        }

        block_start += lags_in_block;
    }

    let tau_int = (-1.0 + 2.0 * gamma_sum).clamp(1.0, n_f);
    let n_eff = (n_f / tau_int).clamp(1.0, n_f);

    Ok(AutocorrEstimate {
        n,
        mean,
        sample_variance,
        tau_int,
        n_eff,
        window_lags,
        window_rule: WINDOW_RULE_IPS,
    })
}

/// Natural log of the Gamma function (`ln Γ(z)`) via 9-term Lanczos approximation (`z > 0`),
/// accurate to `< 2e-15` relative error for all positive reals.
#[must_use]
pub fn ln_gamma(z: f64) -> f64 {
    const G: f64 = 7.0;
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if z < 0.5 {
        let sin_pi_z = (std::f64::consts::PI * z).sin();
        return std::f64::consts::PI.ln() - sin_pi_z.abs().ln() - ln_gamma(1.0 - z);
    }
    let zm1 = z - 1.0;
    let mut x = COEFFS[0];
    for (idx, &c) in COEFFS.iter().enumerate().skip(1) {
        x += c / (zm1 + (idx as f64));
    }
    let t = zm1 + G + 0.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (zm1 + 0.5) * t.ln() - t + x.ln()
}

/// Regularized lower incomplete gamma function `P(a, x) = γ(a, x) / Γ(a)` for `a > 0, x >= 0`.
#[must_use]
pub fn regularized_gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x < a + 1.0 {
        gamma_series_p(a, x).clamp(0.0, 1.0)
    } else {
        (1.0 - gamma_cf_q(a, x)).clamp(0.0, 1.0)
    }
}

/// Regularized upper incomplete gamma function `Q(a, x) = 1 - P(a, x)` for `a > 0, x >= 0`.
#[must_use]
pub fn regularized_gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x < a + 1.0 {
        (1.0 - gamma_series_p(a, x)).clamp(0.0, 1.0)
    } else {
        gamma_cf_q(a, x).clamp(0.0, 1.0)
    }
}

fn gamma_series_p(a: f64, x: f64) -> f64 {
    const MAX_IT: usize = 500;
    const EPS: f64 = 1e-14;
    let gln = ln_gamma(a);
    let mut ap = a;
    let mut term = 1.0 / a;
    let mut sum = term;
    for _ in 0..MAX_IT {
        ap += 1.0;
        term *= x / ap;
        sum += term;
        if term.abs() <= sum.abs() * EPS {
            break;
        }
    }
    sum * (-x + a * x.ln() - gln).exp()
}

fn gamma_cf_q(a: f64, x: f64) -> f64 {
    const MAX_IT: usize = 500;
    const EPS: f64 = 1e-14;
    const FPMIN: f64 = 1e-300;
    let gln = ln_gamma(a);
    let mut b = x + 1.0 - a;
    let mut c = 1.0 / FPMIN;
    let mut d = 1.0 / b.max(FPMIN);
    let mut h = d;
    for i in 1..=MAX_IT {
        let i_f = i as f64;
        let an = -i_f * (i_f - a);
        b += 2.0;
        d = an * d + b;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = b + an / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < EPS {
            break;
        }
    }
    (-x + a * x.ln() - gln).exp() * h
}

/// Standard normal CDF `Φ(z)` computed from `regularized_gamma_p(0.5, z^2 / 2)`.
#[must_use]
pub fn normal_cdf(z: f64) -> f64 {
    if !z.is_finite() {
        return if z.is_sign_positive() { 1.0 } else { 0.0 };
    }
    let erf_abs = regularized_gamma_p(0.5, 0.5 * z * z);
    if z >= 0.0 {
        0.5 * (1.0 + erf_abs)
    } else {
        0.5 * (1.0 - erf_abs)
    }
}

/// Standard normal inverse CDF `Φ^{-1}(p)` via Acklam's rational approximation (`< 1.15e-9` error),
/// refined with one Halley/Newton step for machine precision.
#[must_use]
pub fn normal_inv_cdf(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239e0,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838e0,
        -2.549_732_539_343_734e0,
        4.374_664_141_464_968e0,
        2.938_163_982_698_783e0,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996e0,
        3.754_408_661_907_416e0,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    let p = p.clamp(1e-15, 1.0 - 1e-15);
    let mut x = if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    // One Newton polish step.
    let err = normal_cdf(x) - p;
    let pdf = (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt();
    if pdf > 1e-300 {
        x -= err / pdf;
    }
    x
}

/// Exact chi-squared CDF `P[χ^2_df <= x]`.
#[must_use]
pub fn chi2_cdf(x: f64, df: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    regularized_gamma_p(0.5 * df, 0.5 * x)
}

/// Exact chi-squared quantile `Q(p, df)` via Wilson–Hilferty initial guess + Newton–Raphson polish
/// on `regularized_gamma_p(df/2, x/2)`.
#[must_use]
pub fn chi2_quantile(p: f64, df: f64) -> f64 {
    let p = p.clamp(1e-15, 1.0 - 1e-15);
    let z = normal_inv_cdf(p);
    let a = 2.0 / (9.0 * df);
    let wh = (1.0 - a + z * a.sqrt()).max(1e-4);
    let mut x = (df * wh * wh * wh).max(1e-12);
    let half_df = 0.5 * df;
    let gln = ln_gamma(half_df);
    for _ in 0..12 {
        let f = regularized_gamma_p(half_df, 0.5 * x) - p;
        if f.abs() < 1e-12 {
            break;
        }
        // pdf of chi2_df at x: (1 / (2^{df/2} Γ(df/2))) x^{df/2 - 1} exp(-x/2)
        let log_pdf = (half_df - 1.0) * (0.5 * x).ln() - 0.5 * x - gln - 2.0_f64.ln();
        let pdf = log_pdf.exp();
        if pdf <= 1e-300 {
            break;
        }
        let step = f / pdf;
        let next = x - step;
        x = if next > 0.0 { next } else { 0.5 * x };
        if step.abs() <= 1e-12 * x.max(1.0) {
            break;
        }
    }
    x
}

/// Tail direction for variance-ratio power planning and testing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarianceTestSide {
    /// One-sided test aligned with the declared variance ratio (`r < 1` detects variance collapse,
    /// e.g. `PD-167`; `r > 1` detects variance inflation). At `r = 0.8`, `α = 0.01`, power `0.90`,
    /// exact chi-squared planning requires `n_eff = 537` (`≈ 540` per §48.5 `G-VV-CG2-61`).
    OneSided,
    /// Two-sided test (`α/2 = 0.005` per tail), detecting both variance collapse and inflation.
    TwoSided,
}

/// Compute the required effective sample size `n_eff` to achieve `power` against `variance_ratio`
/// (`σ_1^2 / σ_0^2 != 1`) at the frozen significance level `ALPHA = 0.01` (`BD-402.03`).
///
/// For `variance_ratio = 0.8`, `power = 0.90`, `VarianceTestSide::OneSided`, returns `537` (`≈ 540`).
/// For `VarianceTestSide::TwoSided`, returns `615`.
pub fn required_n_eff_for_variance_ratio(
    variance_ratio: f64,
    power: f64,
    side: VarianceTestSide,
) -> Result<usize, StatsError> {
    if !(variance_ratio.is_finite() && variance_ratio > 0.0 && (variance_ratio - 1.0).abs() > 1e-9)
    {
        return Err(StatsError::InvalidParameter(format!(
            "variance_ratio must be positive and != 1.0, got {variance_ratio}"
        )));
    }
    if !(power.is_finite() && power > ALPHA && power < 1.0) {
        return Err(StatsError::InvalidParameter(format!(
            "power must lie in (ALPHA={ALPHA}, 1.0), got {power}"
        )));
    }

    let alpha_tail = match side {
        VarianceTestSide::OneSided => ALPHA,
        VarianceTestSide::TwoSided => 0.5 * ALPHA,
    };

    let has_power = |df: usize| -> bool {
        let df_f = df as f64;
        if variance_ratio < 1.0 {
            let crit = chi2_quantile(alpha_tail, df_f);
            // Under H1: X = r * chi2_df; power = P[X < crit] = P[chi2_df < crit / r].
            chi2_cdf(crit / variance_ratio, df_f) >= power
        } else {
            let crit = chi2_quantile(1.0 - alpha_tail, df_f);
            // Under H1: X = r * chi2_df; power = P[X > crit] = 1 - P[chi2_df <= crit / r].
            (1.0 - chi2_cdf(crit / variance_ratio, df_f)) >= power
        }
    };

    // Exponential bracketing followed by exact binary search over integer df.
    let mut lo = 2usize;
    let mut hi = 4usize;
    while !has_power(hi) {
        lo = hi;
        hi = hi.saturating_mul(2);
        if hi >= 10_000_000 {
            return Err(StatsError::InvalidParameter(format!(
                "variance_ratio={variance_ratio} too close to 1.0 (requires n_eff > 10^7)"
            )));
        }
    }
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if has_power(mid) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    Ok(lo + 1) // n_eff = df + 1
}

/// Result of a frozen-`α = 0.01` mean test (`BD-402.03`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeanTestResult {
    pub n: usize,
    pub n_eff: f64,
    pub tau_int: f64,
    pub expected_mean: f64,
    pub measured_mean: f64,
    pub sample_variance: f64,
    pub se: f64,
    pub z_stat: f64,
    pub p_value: f64,
    pub min_n_eff: usize,
    pub outcome: StatOutcome,
}

/// Two-sided mean test at frozen `ALPHA = 0.01` using `n_eff` from the measured autocorrelation.
/// Reports `StatOutcome::Underpowered` (never `Pass`) if `n_eff < min_n_eff`.
pub fn test_mean(
    series: &[f64],
    expected_mean: f64,
    min_n_eff: usize,
) -> Result<MeanTestResult, StatsError> {
    if !expected_mean.is_finite() {
        return Err(StatsError::NonFiniteInput {
            context: "test_mean::expected_mean",
        });
    }
    let est = estimate_autocorr_n_eff(series)?;
    let se = (est.sample_variance / est.n_eff).sqrt();
    let z_stat = (est.mean - expected_mean) / se;
    let p_value = (2.0 * (1.0 - normal_cdf(z_stat.abs()))).clamp(0.0, 1.0);
    let outcome = if est.n_eff < (min_n_eff as f64) {
        StatOutcome::Underpowered
    } else if p_value < ALPHA {
        StatOutcome::Fail
    } else {
        StatOutcome::Pass
    };
    Ok(MeanTestResult {
        n: est.n,
        n_eff: est.n_eff,
        tau_int: est.tau_int,
        expected_mean,
        measured_mean: est.mean,
        sample_variance: est.sample_variance,
        se,
        z_stat,
        p_value,
        min_n_eff,
        outcome,
    })
}

/// Result of a frozen-`α = 0.01` variance-ratio test (`BD-402.03`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VarianceTestResult {
    pub n: usize,
    pub n_eff: f64,
    pub tau_int: f64,
    pub expected_variance: f64,
    pub measured_variance: f64,
    pub variance_ratio: f64,
    pub excess_kurtosis: f64,
    pub statistic: f64,
    pub p_value: f64,
    pub required_n_eff: usize,
    pub outcome: StatOutcome,
}

/// Variance-ratio test at frozen `ALPHA = 0.01` using `n_eff` from the measured autocorrelation.
///
/// - When `excess_kurtosis == 0.0` (Normal observables, or large-`N_f` CLT limit), uses the exact
///   chi-squared distribution `(n_eff - 1) * s^2 / σ_0^2 ~ χ^2_{n_eff - 1}`.
/// - When `excess_kurtosis > 0.0` (e.g. `6 / k` for `Gamma(k, θ)` kinetic energy or NPT volume),
///   scales the effective degrees of freedom by the exact moment factor `2 / (2 + κ_4)` so the
///   asymptotic variance `Var(s^2 / σ_0^2) = (2 + κ_4) / n_eff` matches the true distribution and
///   preserves the exact `α = 0.01` honest false-rejection rate even at small `N_f`.
/// - Reports `StatOutcome::Underpowered` (never `Pass`) whenever `n_eff < required_n_eff`.
pub fn test_variance_ratio(
    series: &[f64],
    expected_variance: f64,
    planned_ratio: f64,
    planned_power: f64,
    side: VarianceTestSide,
    excess_kurtosis: f64,
) -> Result<VarianceTestResult, StatsError> {
    if !(expected_variance.is_finite() && expected_variance > 0.0) {
        return Err(StatsError::InvalidParameter(format!(
            "expected_variance must be positive and finite, got {expected_variance}"
        )));
    }
    if !(excess_kurtosis.is_finite() && excess_kurtosis >= 0.0) {
        return Err(StatsError::InvalidParameter(format!(
            "excess_kurtosis must be finite and >= 0, got {excess_kurtosis}"
        )));
    }
    let base_req = required_n_eff_for_variance_ratio(planned_ratio, planned_power, side)?;
    // Kurtosis inflates variance of s^2 by (2 + κ_4) / 2, so required n_eff scales identically.
    let kurt_factor = (2.0 + excess_kurtosis) / 2.0;
    let required_n_eff = ((base_req as f64) * kurt_factor).ceil() as usize;

    let est_x = estimate_autocorr_n_eff(series)?;
    // The sample variance s^2 is the sample mean of y_i = (x_i - mean)^2; its true effective
    // sample size is governed by the autocorrelation of squared deviations (critical for
    // oscillating observables like harmonic-oscillator position q(t), where τ(q^2) >> τ(q)).
    let sq_devs: Vec<f64> = series
        .iter()
        .map(|&x| {
            let d = x - est_x.mean;
            d * d
        })
        .collect();
    let (tau_var, n_eff_var) = match estimate_autocorr_n_eff(&sq_devs) {
        Ok(est_sq) => (est_sq.tau_int, est_sq.n_eff),
        Err(StatsError::ZeroVariance) => (est_x.tau_int, est_x.n_eff),
        Err(e) => return Err(e),
    };

    let ratio = est_x.sample_variance / expected_variance;
    let df_eff = ((n_eff_var - 1.0).max(1.0)) / kurt_factor;
    let chi2_stat = df_eff * ratio;
    let cdf_lo = chi2_cdf(chi2_stat, df_eff);
    let cdf_hi = (1.0 - cdf_lo).clamp(0.0, 1.0);
    let p_value = match side {
        VarianceTestSide::OneSided => {
            if planned_ratio < 1.0 {
                cdf_lo
            } else {
                cdf_hi
            }
        }
        VarianceTestSide::TwoSided => (2.0 * cdf_lo.min(cdf_hi)).clamp(0.0, 1.0),
    };

    let outcome = if n_eff_var < (required_n_eff as f64) {
        StatOutcome::Underpowered
    } else if p_value < ALPHA {
        StatOutcome::Fail
    } else {
        StatOutcome::Pass
    };

    Ok(VarianceTestResult {
        n: est_x.n,
        n_eff: n_eff_var,
        tau_int: tau_var,
        expected_variance,
        measured_variance: est_x.sample_variance,
        variance_ratio: ratio,
        excess_kurtosis,
        statistic: chi2_stat,
        p_value,
        required_n_eff,
        outcome,
    })
}

/// Exact analytical target CDF for the decorrelated Kolmogorov–Smirnov distribution test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TargetCdf {
    /// Normal distribution `N(mean, std_dev^2)` (e.g., harmonic-oscillator position `q`).
    Normal { mean: f64, std_dev: f64 },
    /// Gamma distribution `Gamma(shape = k, scale = θ)` with mean `k θ`, variance `k θ^2`
    /// (e.g., kinetic energy `K ~ Gamma(N_f / 2, k_BT)` and NPT ideal gas `V ~ Gamma(N + 1, k_BT / P)`).
    Gamma { shape: f64, scale: f64 },
}

impl TargetCdf {
    /// Evaluate `F(x) = P[X <= x]`.
    #[must_use]
    pub fn cdf(self, x: f64) -> f64 {
        match self {
            Self::Normal { mean, std_dev } => normal_cdf((x - mean) / std_dev),
            Self::Gamma { shape, scale } => {
                if x <= 0.0 {
                    0.0
                } else {
                    regularized_gamma_p(shape, x / scale)
                }
            }
        }
    }

    /// Validate distribution parameters.
    pub fn validate(self) -> Result<(), StatsError> {
        match self {
            Self::Normal { mean, std_dev } => {
                if mean.is_finite() && std_dev.is_finite() && std_dev > 0.0 {
                    Ok(())
                } else {
                    Err(StatsError::InvalidParameter(format!(
                        "Normal requires finite mean and std_dev > 0, got ({mean}, {std_dev})"
                    )))
                }
            }
            Self::Gamma { shape, scale } => {
                if shape.is_finite() && shape > 0.0 && scale.is_finite() && scale > 0.0 {
                    Ok(())
                } else {
                    Err(StatsError::InvalidParameter(format!(
                        "Gamma requires finite shape > 0 and scale > 0, got ({shape}, {scale})"
                    )))
                }
            }
        }
    }
}

/// Result of a decorrelated Kolmogorov–Smirnov distribution test at frozen `α = 0.01`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DistributionTestResult {
    pub test_name: &'static str,
    pub n: usize,
    pub n_eff: f64,
    pub tau_int: f64,
    pub stride: usize,
    pub n_subsamples: usize,
    pub ks_d: f64,
    pub p_value: f64,
    pub min_n_eff: usize,
    pub outcome: StatOutcome,
}

/// Asymptotic Kolmogorov survival probability `P[K >= lambda]` with Stephens (1970) finite-sample
/// adjustment `lambda = (sqrt(m) + 0.12 + 0.11 / sqrt(m)) * d`.
#[must_use]
pub fn kolmogorov_p_value(d: f64, m: usize) -> f64 {
    if m == 0 || d <= 0.0 {
        return 1.0;
    }
    let sqrt_m = (m as f64).sqrt();
    let lambda = (sqrt_m + 0.12 + 0.11 / sqrt_m) * d;
    if lambda < 0.2 {
        return 1.0;
    }
    let a2 = -2.0 * lambda * lambda;
    let mut sum = 0.0_f64;
    let mut sign = 2.0_f64;
    for k in 1..=200 {
        let kf = k as f64;
        let term = sign * (a2 * kf * kf).exp();
        sum += term;
        if term.abs() < 1e-14 {
            break;
        }
        sign = -sign;
    }
    sum.clamp(0.0, 1.0)
}

/// One-sample Kolmogorov–Smirnov distribution test on decorrelated subsamples (stride =
/// `ceil(tau_int).max(1)`) at frozen `ALPHA = 0.01`.
pub fn test_distribution_ks(
    series: &[f64],
    target: TargetCdf,
    min_n_eff: usize,
) -> Result<DistributionTestResult, StatsError> {
    target.validate()?;
    let est = estimate_autocorr_n_eff(series)?;
    let sq_devs: Vec<f64> = series
        .iter()
        .map(|&x| {
            let d = x - est.mean;
            d * d
        })
        .collect();
    let tau_sq = estimate_autocorr_n_eff(&sq_devs).map_or(1.0, |e| e.tau_int);
    // Decorrelate in both value (phase) and squared deviation (energy amplitude).
    let tau_eff = est.tau_int.max(tau_sq);
    let n_eff_eff = ((est.n as f64) / tau_eff).clamp(1.0, est.n as f64);
    let stride = (tau_eff.ceil() as usize).max(1);
    let mut sub: Vec<f64> = series.iter().copied().step_by(stride).collect();
    let m = sub.len();
    if m < 4 {
        return Err(StatsError::SeriesTooShort {
            len: m,
            min_required: 4,
        });
    }
    sub.sort_by(f64::total_cmp);

    let m_f = m as f64;
    let mut ks_d = 0.0_f64;
    for (idx, &x) in sub.iter().enumerate() {
        let f_x = target.cdf(x);
        let emp_hi = ((idx + 1) as f64) / m_f;
        let emp_lo = (idx as f64) / m_f;
        let d_plus = (emp_hi - f_x).abs();
        let d_minus = (f_x - emp_lo).abs();
        ks_d = ks_d.max(d_plus).max(d_minus);
    }

    let p_value = kolmogorov_p_value(ks_d, m);
    let outcome = if n_eff_eff < (min_n_eff as f64) {
        StatOutcome::Underpowered
    } else if p_value < ALPHA {
        StatOutcome::Fail
    } else {
        StatOutcome::Pass
    };

    Ok(DistributionTestResult {
        test_name: DIST_TEST_KS_DECORRELATED,
        n: est.n,
        n_eff: n_eff_eff,
        tau_int: tau_eff,
        stride,
        n_subsamples: m,
        ks_d,
        p_value,
        min_n_eff,
        outcome,
    })
}
