#![forbid(unsafe_code)]
//! Deterministic, pure-Rust, `Cx`-free Bayesian model comparison, marginal likelihood,
//! censored-LOQ noise likelihood, posterior predictive misspecification check, strictly
//! proper scoring, and canonical `PreAnalysisSeal` digest engine (`FW-53.02`; plan §10,
//! §28A, `GOAL-45`).
//!
//! Epistemic & safety invariants:
//! - Every numeric output is strictly **`Estimated`** (or **`Refused`**), never `Validated`.
//! - `admitted == false`, `grants == []`, `writes_to_chemdb == false`.
//! - All marginal likelihood and importance-weight reductions run strictly in log-space via
//!   shifted log-sum-exp so extreme likelihoods (`exp(-10_000) == 0`) never underflow to NaN.
//! - Fails closed on `ESS < min_ess`, `|Δ log Z| < 3 * SE_diff`, pseudoreplication, pre-seal
//!   observation timestamps (`FCHEM-GYM-PRESEAL-INGEST`), and all-models-wrong posterior
//!   predictive misspecification (`ALL_MODELS_MISSPECIFIED` / `FCHEM-DUR-MECHANISM-CHANGE`).

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{FRAC_1_SQRT_2, LN_10, PI};
use std::fmt;
use std::fmt::Write as _;

use fsci_special::error::erfc_scalar;

/// Expected Information Gain (`EIG` / Jensen–Shannon / BALD), continuous `fs-bo` design
/// optimization with fixed Common Random Numbers (CRN), greedy fantasized `q`-batch selection,
/// `fs-voi` decision-loss EVSI, and mandatory `NULL-0`/`NULL-1` baselines (`FW-53.03`).
pub mod eig;

/// Provenance tag attached to every receipt emitted by this pre-M2 probe library.
pub const PROVENANCE_TAG: &str = "off-graph-probe:r003-thermochem:fchem-oed-probe";

/// Schema identifier for `PreAnalysisSeal` v1 (`FW-53.01`).
pub const SEAL_SCHEMA_V1: &str = "fchem.oed.pre-analysis-seal.v1";

/// Domain separator prefixed (with trailing `\n`) before canonical JSON in `PreAnalysisSeal`.
pub const SEAL_DOMAIN_V1: &str = "org.franken-chemistry.oed.pre-analysis-seal.v1";

/// Required canonical keys of `PreAnalysisSeal` v1 payload in lexicographic order.
pub const SEAL_REQUIRED_KEYS: [&str; 8] = [
    "design_space",
    "hypothesis_set",
    "noise_model",
    "null_baselines",
    "predicted_marginals",
    "sealed_at",
    "seed",
    "stopping_rule",
];

/// Canonical flag emitted when posterior predictive checks reject every candidate mechanism.
pub const ALL_MODELS_MISSPECIFIED_FLAG: &str = "ALL_MODELS_MISSPECIFIED";

/// Default posterior predictive check `|z|` threshold above which a model is flagged misspecified.
pub const DEFAULT_PPC_SIGMA_THRESHOLD: f64 = 4.0;

/// Maximum parameter dimension supported by the exact tensor Gauss–Legendre branch.
pub const LOW_D_QUAD_MAX_DIM: usize = 3;

/// Maximum parameter dimension supported by the medium-D tempered SMC branch.
pub const MEDIUM_D_SMC_MAX_DIM: usize = 12;

const LOG_2PI: f64 = 1.837_877_066_409_345_3; // ln(2 * pi)
const HALF_LOG_2PI: f64 = 0.5 * LOG_2PI;

// ---------------------------------------------------------------------------
// Epistemic & refusal types
// ---------------------------------------------------------------------------

/// Epistemic status permitted for OED probe outputs (never `Validated`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaimClass {
    Estimated,
    Refused,
}

impl ClaimClass {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Estimated => "Estimated",
            Self::Refused => "Refused",
        }
    }
}

/// Discrimination verdict matching `discrimination_receipt.v1.schema.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Separated,
    Indeterminate,
    Refused,
}

impl Verdict {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Separated => "Separated",
            Self::Indeterminate => "Indeterminate",
            Self::Refused => "Refused",
        }
    }
}

/// Typed refusal carrying a registered plan §29.6 `FCHEM-*` code and actionable fix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OedRefusal {
    pub code: &'static str,
    pub what: String,
    pub fix: String,
    pub deciding_experiment: Option<String>,
}

impl OedRefusal {
    #[must_use]
    pub fn new(
        code: &'static str,
        what: impl Into<String>,
        fix: impl Into<String>,
        deciding_experiment: Option<String>,
    ) -> Self {
        Self {
            code,
            what: what.into(),
            fix: fix.into(),
            deciding_experiment,
        }
    }
}

impl fmt::Display for OedRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} (fix: {})", self.code, self.what, self.fix)
    }
}

impl std::error::Error for OedRefusal {}

// ---------------------------------------------------------------------------
// Deterministic PRNG (SplitMix64 + Box–Muller)
// ---------------------------------------------------------------------------

/// Deterministic, portable, cross-platform 64-bit SplitMix64 PRNG.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
    spare_normal: Option<f64>,
}

impl SplitMix64 {
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self {
            state: seed,
            spare_normal: None,
        }
    }

    /// Derive a domain-separated independent child stream deterministically.
    #[must_use]
    pub fn split(&self, tag: u64) -> Self {
        let mixed = self
            .state
            .wrapping_add(tag.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut child = Self::new(mixed);
        let s = child.next_u64();
        Self::new(s)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform `f64` strictly inside `(0, 1)`.
    /// Uses 52 random bits so `(bits + 0.5) * 2^-52` is exact in IEEE-754 `f64` and never rounds to `1.0`.
    pub fn next_open01(&mut self) -> f64 {
        let bits = self.next_u64() >> 12; // 52 bits in [0, 2^52)
        ((bits as f64) + 0.5) * (1.0 / 4_503_599_627_370_496.0)
    }

    /// Standard normal `N(0, 1)` via Box–Muller transform.
    pub fn next_normal(&mut self) -> f64 {
        if let Some(z) = self.spare_normal.take() {
            return z;
        }
        let u1 = self.next_open01();
        let u2 = self.next_open01();
        let r = (-2.0 * u1.ln()).sqrt();
        let theta = 2.0 * PI * u2;
        self.spare_normal = Some(r * theta.sin());
        r * theta.cos()
    }
}

// ---------------------------------------------------------------------------
// Log-space numeric primitives & Gauss–Legendre quadrature
// ---------------------------------------------------------------------------

/// Numerically stable `ln(sum_i exp(x_i))` using shifted maximum.
/// Returns `f64::NEG_INFINITY` for empty or all `-inf` inputs, and `f64::NAN` if any input is `NaN`.
#[must_use]
pub fn log_sum_exp(xs: &[f64]) -> f64 {
    if xs.is_empty() {
        return f64::NEG_INFINITY;
    }
    let mut max_v = f64::NEG_INFINITY;
    for &x in xs {
        if x.is_nan() {
            return f64::NAN;
        }
        if x > max_v {
            max_v = x;
        }
    }
    if !max_v.is_finite() {
        return max_v;
    }
    let mut sum = 0.0_f64;
    for &x in xs {
        sum += (x - max_v).exp();
    }
    max_v + sum.ln()
}

/// Numerically stable `ln(sum_i exp(log_w_i + log_x_i))`.
pub fn log_weighted_sum_exp(log_w: &[f64], log_x: &[f64]) -> Result<f64, OedRefusal> {
    if log_w.len() != log_x.len() {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!(
                "log_weighted_sum_exp length mismatch: {} vs {}",
                log_w.len(),
                log_x.len()
            ),
            "Provide equal-length log-weight and log-value slices.",
            None,
        ));
    }
    if log_w.is_empty() {
        return Ok(f64::NEG_INFINITY);
    }
    let mut max_v = f64::NEG_INFINITY;
    for (&w, &x) in log_w.iter().zip(log_x.iter()) {
        if w.is_nan() || x.is_nan() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "NaN encountered in log_weighted_sum_exp",
                "Ensure forward models and log-weights return finite or -inf values.",
                None,
            ));
        }
        let s = w + x;
        if s > max_v {
            max_v = s;
        }
    }
    if !max_v.is_finite() {
        return Ok(max_v);
    }
    let mut sum = 0.0_f64;
    for (&w, &x) in log_w.iter().zip(log_x.iter()) {
        let s = w + x;
        if s.is_finite() {
            sum += (s - max_v).exp();
        }
    }
    Ok(max_v + sum.ln())
}

/// Kish effective sample size `ESS = (sum w_i)^2 / sum(w_i^2)` computed strictly in log-space.
/// Returns `0.0` when all weights are `-inf` or empty.
#[must_use]
pub fn effective_sample_size_log(log_weights: &[f64]) -> f64 {
    if log_weights.is_empty() {
        return 0.0;
    }
    let mut max_w = f64::NEG_INFINITY;
    for &lw in log_weights {
        if lw.is_nan() {
            return f64::NAN;
        }
        if lw > max_w {
            max_w = lw;
        }
    }
    if !max_w.is_finite() {
        return 0.0;
    }
    let mut s1 = 0.0_f64;
    let mut s2 = 0.0_f64;
    for &lw in log_weights {
        let w = (lw - max_w).exp();
        s1 += w;
        s2 += w * w;
    }
    if s2 <= 0.0 {
        0.0
    } else {
        (s1 * s1) / s2
    }
}

/// Accurate `ln Phi(z)` (log standard-normal CDF) across the entire real line.
///
/// Uses `fsci_special::error::erfc_scalar` for `z > -6.0` and Laplace's continued fraction
/// for the Mills ratio when `z <= -6.0` so deep left tails (`z = -50`, `-200`) stay finite
/// and exact to full `f64` precision without underflow.
#[must_use]
pub fn log_normal_cdf(z: f64) -> f64 {
    if z.is_nan() {
        return f64::NAN;
    }
    if z >= 38.0 {
        return 0.0;
    }
    if z > -6.0 {
        let p = 0.5 * erfc_scalar(-z * FRAC_1_SQRT_2);
        if p > 0.0 {
            return p.ln();
        }
    }
    if z.is_infinite() {
        return f64::NEG_INFINITY;
    }
    // For z <= -6.0, let x = -z >= 6.0.
    // Phi(-x) = phi(x) * M(x), where M(x) = 1 / (x + 1 / (x + 2 / (x + 3 / ...))).
    let x = -z;
    let mut cf = x;
    for k in (1..=48).rev() {
        cf = x + (k as f64) / cf;
    }
    let mills = 1.0 / cf;
    -0.5 * x * x - HALF_LOG_2PI + mills.ln()
}

/// Accurate `ln(1 - exp(d))` for `d < 0` using Mächler's split at `-ln 2`.
#[must_use]
fn log1mexp(d: f64) -> f64 {
    if d >= 0.0 {
        return f64::NEG_INFINITY;
    }
    if d > -core::f64::consts::LN_2 {
        (-d.exp_m1()).ln()
    } else {
        (-d.exp()).ln_1p()
    }
}

/// Accurate `ln(Phi(b) - Phi(a))` for `a < b` without catastrophic cancellation in either tail.
#[must_use]
pub fn log_normal_interval_prob(a: f64, b: f64) -> f64 {
    if a >= b {
        return f64::NEG_INFINITY;
    }
    if a > 0.0 {
        // Use symmetry Phi(b) - Phi(a) = Phi(-a) - Phi(-b) in the upper tail.
        let hi = log_normal_cdf(-a);
        let lo = log_normal_cdf(-b);
        return hi + log1mexp(lo - hi);
    }
    let hi = log_normal_cdf(b);
    let lo = log_normal_cdf(a);
    hi + log1mexp(lo - hi)
}

/// Deterministic `n`-point Gauss–Legendre quadrature nodes and weights on `[-1, 1]`.
/// Uses Newton–Raphson on Legendre polynomials `P_n(x)` with symmetric pairing (`~1e-15` accuracy).
pub fn gauss_legendre_nodes_weights(n: usize) -> Result<(Vec<f64>, Vec<f64>), OedRefusal> {
    if n == 0 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "Gauss-Legendre quadrature requires n >= 1",
            "Choose a positive quadrature node count per dimension (e.g. 16..=32).",
            None,
        ));
    }
    let mut nodes = vec![0.0_f64; n];
    let mut weights = vec![0.0_f64; n];
    let m = n.div_ceil(2);
    let nf = n as f64;
    for i in 0..m {
        // Tricomi asymptotic initial guess for the i-th root in (0, 1].
        let theta = PI * ((i as f64) + 0.75) / (nf + 0.5);
        let mut x = theta.cos()
            * (1.0 - (nf - 1.0) / (8.0 * nf * nf * nf)
                - (1.0 / (384.0 * nf.powi(4))) * (39.0 - 28.0 / theta.sin().powi(2)));
        if n % 2 == 1 && i == m - 1 {
            x = 0.0;
        }
        let mut dp = 0.0_f64;
        for _ in 0..64 {
            let mut p0 = 1.0_f64;
            let mut p1 = x;
            for k in 2..=n {
                let kf = k as f64;
                let pk = ((2.0 * kf - 1.0) * x * p1 - (kf - 1.0) * p0) / kf;
                p0 = p1;
                p1 = pk;
            }
            dp = nf * (x * p1 - p0) / (x * x - 1.0);
            let step = p1 / dp;
            x -= step;
            if step.abs() <= 1.0e-15 * (1.0 + x.abs()) {
                break;
            }
        }
        let w = 2.0 / ((1.0 - x * x) * dp * dp);
        let left = i;
        let right = n - 1 - i;
        nodes[left] = -x;
        nodes[right] = x;
        weights[left] = w;
        weights[right] = w;
    }
    Ok((nodes, weights))
}

// ---------------------------------------------------------------------------
// Priors & Hypotheses
// ---------------------------------------------------------------------------

/// Supported 1-D independent parameter prior families (matching `FW-53.01` + analytic `Normal`).
#[derive(Clone, Debug, PartialEq)]
pub enum PriorKind {
    Uniform {
        low: f64,
        high: f64,
    },
    LogUniform {
        low: f64,
        high: f64,
    },
    TruncatedNormal {
        mean: f64,
        std: f64,
        low: f64,
        high: f64,
    },
    /// Unbounded Gaussian prior `N(mean, std^2)` for exact conjugate normal-normal verification.
    Normal {
        mean: f64,
        std: f64,
    },
}

impl PriorKind {
    pub fn validate(&self, param_name: &str) -> Result<(), OedRefusal> {
        match *self {
            Self::Uniform { low, high } => {
                if !low.is_finite() || !high.is_finite() || low >= high {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("Uniform prior '{param_name}' requires finite low < high (got {low}, {high})"),
                        "Supply finite strictly ordered bounds low < high.",
                        None,
                    ));
                }
            }
            Self::LogUniform { low, high } => {
                if !low.is_finite() || !high.is_finite() || low <= 0.0 || low >= high {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("LogUniform prior '{param_name}' requires 0 < low < high (got {low}, {high})"),
                        "Supply strictly positive finite ordered bounds 0 < low < high.",
                        None,
                    ));
                }
            }
            Self::TruncatedNormal {
                mean,
                std,
                low,
                high,
            } => {
                if !mean.is_finite()
                    || !std.is_finite()
                    || !low.is_finite()
                    || !high.is_finite()
                    || std <= 0.0
                    || low >= high
                {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!(
                            "TruncatedNormal prior '{param_name}' invalid (mean={mean}, std={std}, low={low}, high={high})"
                        ),
                        "Supply finite mean, std > 0, and low < high.",
                        None,
                    ));
                }
            }
            Self::Normal { mean, std } => {
                if !mean.is_finite() || !std.is_finite() || std <= 0.0 {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("Normal prior '{param_name}' requires finite mean and std > 0 (got {mean}, {std})"),
                        "Supply finite mean and strictly positive std.",
                        None,
                    ));
                }
            }
        }
        Ok(())
    }

    /// Log prior density `ln p(theta)` in the **parameter** space `theta`.
    #[must_use]
    pub fn log_pdf(&self, theta: f64) -> f64 {
        if !theta.is_finite() {
            return f64::NEG_INFINITY;
        }
        match *self {
            Self::Uniform { low, high } => {
                if theta < low || theta > high {
                    f64::NEG_INFINITY
                } else {
                    -(high - low).ln()
                }
            }
            Self::LogUniform { low, high } => {
                if theta < low || theta > high || theta <= 0.0 {
                    f64::NEG_INFINITY
                } else {
                    -theta.ln() - (high.ln() - low.ln()).ln()
                }
            }
            Self::TruncatedNormal {
                mean,
                std,
                low,
                high,
            } => {
                if theta < low || theta > high {
                    return f64::NEG_INFINITY;
                }
                let z = (theta - mean) / std;
                let log_norm = log_normal_interval_prob((low - mean) / std, (high - mean) / std);
                -0.5 * z * z - std.ln() - HALF_LOG_2PI - log_norm
            }
            Self::Normal { mean, std } => {
                let z = (theta - mean) / std;
                -0.5 * z * z - std.ln() - HALF_LOG_2PI
            }
        }
    }

    /// Map a working integration coordinate `u` (`ln(theta)` for `LogUniform`, else `theta`)
    /// to parameter value `theta` and return `(theta, ln p_u(u))` including any Jacobian.
    #[must_use]
    fn map_work_coord(&self, u: f64) -> (f64, f64) {
        match *self {
            Self::Uniform { low, high } => {
                if u < low || u > high {
                    (u, f64::NEG_INFINITY)
                } else {
                    (u, -(high - low).ln())
                }
            }
            Self::LogUniform { low, high } => {
                let lo = low.ln();
                let hi = high.ln();
                if u < lo || u > hi {
                    (u.exp(), f64::NEG_INFINITY)
                } else {
                    (u.exp(), -(hi - lo).ln())
                }
            }
            Self::TruncatedNormal { .. } | Self::Normal { .. } => (u, self.log_pdf(u)),
        }
    }

    /// Integration domain `[a, b]` in working coordinates (`ln(theta)` for `LogUniform`).
    /// For unbounded `Normal(mean, std)`, spans `mean ± 8 * std` (`two-sided tail mass ~ 1.2e-15`).
    #[must_use]
    fn work_bounds(&self) -> (f64, f64) {
        match *self {
            Self::Uniform { low, high } | Self::TruncatedNormal { low, high, .. } => (low, high),
            Self::LogUniform { low, high } => (low.ln(), high.ln()),
            Self::Normal { mean, std } => (mean - 8.0 * std, mean + 8.0 * std),
        }
    }

    /// Characteristic scale in working coordinates for RWMH proposals.
    #[must_use]
    fn work_scale(&self) -> f64 {
        match *self {
            Self::Uniform { low, high } => (high - low) / 12.0_f64.sqrt(),
            Self::LogUniform { low, high } => (high.ln() - low.ln()) / 12.0_f64.sqrt(),
            Self::TruncatedNormal { std, low, high, .. } => std.min((high - low) / 3.0).max(1e-12),
            Self::Normal { std, .. } => std,
        }
    }

    /// Draw one exact independent sample in working coordinates from the prior.
    fn sample_work(&self, rng: &mut SplitMix64) -> f64 {
        match *self {
            Self::Uniform { low, high } => low + (high - low) * rng.next_open01(),
            Self::LogUniform { low, high } => {
                let lo = low.ln();
                let hi = high.ln();
                lo + (hi - lo) * rng.next_open01()
            }
            Self::Normal { mean, std } => mean + std * rng.next_normal(),
            Self::TruncatedNormal {
                mean,
                std,
                low,
                high,
            } => {
                let a = (low - mean) / std;
                let b = (high - mean) / std;
                // Rejection sampling when interval has appreciable normal mass.
                let log_mass = log_normal_interval_prob(a, b);
                if log_mass > -3.0 {
                    for _ in 0..10_000 {
                        let z = rng.next_normal();
                        if z >= a && z <= b {
                            return mean + std * z;
                        }
                    }
                }
                // Deterministic inverse-CDF via 60-step bisection in log-probability space.
                let u = rng.next_open01();
                let target_log = log_mass + u.ln();
                let mut lo = a;
                let mut hi = b;
                for _ in 0..64 {
                    let mid = 0.5 * (lo + hi);
                    if log_normal_interval_prob(a, mid) < target_log {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                mean + std * (0.5 * (lo + hi))
            }
        }
    }
}

/// Named parameter prior specification.
#[derive(Clone, Debug, PartialEq)]
pub struct ParameterPrior {
    pub name: String,
    pub unit: String,
    pub prior: PriorKind,
}

impl ParameterPrior {
    #[must_use]
    pub fn new(name: impl Into<String>, unit: impl Into<String>, prior: PriorKind) -> Self {
        Self {
            name: name.into(),
            unit: unit.into(),
            prior,
        }
    }
}

// ---------------------------------------------------------------------------
// Instrument noise model & censored-LOQ likelihoods
// ---------------------------------------------------------------------------

/// Supported observation noise distributions matching `instrument_noise_model.v1.schema.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NoiseFamily {
    Gaussian,
    LogNormal,
    CensoredGaussian { loq: f64 },
    CensoredLogNormal { loq: f64 },
}

/// One observable error channel.
#[derive(Clone, Debug, PartialEq)]
pub struct NoiseChannel {
    pub observable: String,
    pub unit: String,
    pub family: NoiseFamily,
    pub sigma_abs: f64,
    pub sigma_rel: f64,
}

impl NoiseChannel {
    pub fn validate(&self) -> Result<(), OedRefusal> {
        if !self.sigma_abs.is_finite() || self.sigma_abs <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!(
                    "noise channel '{}' has invalid sigma_abs={} (must be finite > 0)",
                    self.observable, self.sigma_abs
                ),
                "Provide a strictly positive finite measurement floor sigma_abs > 0.",
                None,
            ));
        }
        if !self.sigma_rel.is_finite() || self.sigma_rel < 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "noise channel '{}' has invalid sigma_rel={} (must be finite >= 0)",
                    self.observable, self.sigma_rel
                ),
                "Set sigma_rel >= 0.",
                None,
            ));
        }
        match self.family {
            NoiseFamily::Gaussian | NoiseFamily::LogNormal => {}
            NoiseFamily::CensoredGaussian { loq } => {
                if !loq.is_finite() {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("CensoredGaussian channel '{}' requires finite loq", self.observable),
                        "Provide a finite limit of quantification (loq).",
                        None,
                    ));
                }
            }
            NoiseFamily::CensoredLogNormal { loq } => {
                if !loq.is_finite() || loq <= 0.0 {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!(
                            "CensoredLogNormal channel '{}' requires finite loq > 0 (got {loq})",
                            self.observable
                        ),
                        "Provide a strictly positive limit of quantification (loq > 0).",
                        None,
                    ));
                }
            }
        }
        Ok(())
    }

    /// Effective additive standard deviation `sqrt(sigma_abs^2 + (sigma_rel * mu)^2)`.
    #[must_use]
    pub fn effective_sigma(&self, mu: f64) -> f64 {
        self.sigma_abs.hypot(self.sigma_rel * mu.abs())
    }

    /// Effective log-scale standard deviation `sqrt(ln(1 + cv^2))` for positive `mu`.
    /// When `sigma_rel == 0.0`, uses `cv = sigma_abs / mu` so units remain SI-consistent.
    #[must_use]
    pub fn effective_log_sigma(&self, mu: f64) -> f64 {
        let cv = self.sigma_rel.hypot(self.sigma_abs / mu);
        if cv > 1.0e8 {
            (2.0 * cv.ln()).sqrt()
        } else {
            (cv * cv).ln_1p().sqrt()
        }
    }

    /// Exact point log-likelihood `ln p(obs | mu)` including below-LOQ left censoring via `erfc`.
    pub fn log_likelihood(&self, obs: &Observation, mu: f64) -> Result<f64, OedRefusal> {
        self.validate()?;
        if !obs.censored_below_loq && !obs.value.is_finite() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                format!("non-finite observation value on channel '{}'", self.observable),
                "Provide finite observations or mark below-LOQ readings as censored.",
                None,
            ));
        }
        if mu.is_nan() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                format!("NaN model prediction on channel '{}'", self.observable),
                "Guard forward models against NaN predictions.",
                None,
            ));
        }
        if !mu.is_finite() {
            return Ok(f64::NEG_INFINITY);
        }
        match self.family {
            NoiseFamily::Gaussian => {
                if obs.censored_below_loq {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!(
                            "censored observation passed to uncensored Gaussian channel '{}'",
                            self.observable
                        ),
                        "Declare NoiseFamily::CensoredGaussian { loq } for below-LOQ readings.",
                        None,
                    ));
                }
                let sigma = self.effective_sigma(mu);
                let z = (obs.value - mu) / sigma;
                Ok(-0.5 * z * z - sigma.ln() - HALF_LOG_2PI)
            }
            NoiseFamily::LogNormal => {
                if obs.censored_below_loq {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!(
                            "censored observation passed to uncensored LogNormal channel '{}'",
                            self.observable
                        ),
                        "Declare NoiseFamily::CensoredLogNormal { loq } for below-LOQ readings.",
                        None,
                    ));
                }
                if obs.value <= 0.0 {
                    return Err(OedRefusal::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!(
                            "LogNormal channel '{}' requires observation > 0 (got {})",
                            self.observable, obs.value
                        ),
                        "Use positive observations or CensoredLogNormal.",
                        None,
                    ));
                }
                if mu <= 0.0 {
                    return Ok(f64::NEG_INFINITY);
                }
                let sigma_ln = self.effective_log_sigma(mu);
                let ly = obs.value.ln();
                let z = (ly - mu.ln()) / sigma_ln;
                Ok(-0.5 * z * z - ly - sigma_ln.ln() - HALF_LOG_2PI)
            }
            NoiseFamily::CensoredGaussian { loq } => {
                let sigma = self.effective_sigma(mu);
                let is_cens = obs.censored_below_loq || obs.value <= loq;
                if is_cens {
                    Ok(log_normal_cdf((loq - mu) / sigma))
                } else {
                    let z = (obs.value - mu) / sigma;
                    Ok(-0.5 * z * z - sigma.ln() - HALF_LOG_2PI)
                }
            }
            NoiseFamily::CensoredLogNormal { loq } => {
                if mu <= 0.0 {
                    return Ok(f64::NEG_INFINITY);
                }
                let sigma_ln = self.effective_log_sigma(mu);
                let is_cens = obs.censored_below_loq || obs.value <= loq;
                if is_cens {
                    Ok(log_normal_cdf((loq.ln() - mu.ln()) / sigma_ln))
                } else {
                    let ly = obs.value.ln();
                    let z = (ly - mu.ln()) / sigma_ln;
                    Ok(-0.5 * z * z - ly - sigma_ln.ln() - HALF_LOG_2PI)
                }
            }
        }
    }

    /// Standardized residual `z` used in posterior predictive misspecification checks (`PPC`).
    #[must_use]
    pub fn ppc_z_score(&self, obs: &Observation, post_mean_mu: f64, post_var_mu: f64) -> f64 {
        if !post_mean_mu.is_finite() || !post_var_mu.is_finite() {
            return f64::INFINITY;
        }
        let var_mu = post_var_mu.max(0.0);
        match self.family {
            NoiseFamily::Gaussian => {
                let s = self.effective_sigma(post_mean_mu);
                (obs.value - post_mean_mu).abs() / (s * s + var_mu).sqrt()
            }
            NoiseFamily::CensoredGaussian { loq } => {
                let s = self.effective_sigma(post_mean_mu);
                let tot_s = (s * s + var_mu).sqrt();
                if obs.censored_below_loq || obs.value <= loq {
                    // Only flag discrepancy if predicted distribution sits far *above* LOQ.
                    ((post_mean_mu - loq).max(0.0)) / tot_s
                } else {
                    (obs.value - post_mean_mu).abs() / tot_s
                }
            }
            NoiseFamily::LogNormal => {
                if post_mean_mu <= 0.0 || obs.value <= 0.0 {
                    return f64::INFINITY;
                }
                let s_ln = self.effective_log_sigma(post_mean_mu);
                let var_ln_mu = (var_mu / (post_mean_mu * post_mean_mu)).ln_1p();
                (obs.value.ln() - post_mean_mu.ln()).abs() / (s_ln * s_ln + var_ln_mu).sqrt()
            }
            NoiseFamily::CensoredLogNormal { loq } => {
                if post_mean_mu <= 0.0 {
                    return f64::INFINITY;
                }
                let s_ln = self.effective_log_sigma(post_mean_mu);
                let var_ln_mu = (var_mu / (post_mean_mu * post_mean_mu)).ln_1p();
                let tot_s = (s_ln * s_ln + var_ln_mu).sqrt();
                if obs.censored_below_loq || obs.value <= loq {
                    ((post_mean_mu.ln() - loq.ln()).max(0.0)) / tot_s
                } else if obs.value <= 0.0 {
                    f64::INFINITY
                } else {
                    (obs.value.ln() - post_mean_mu.ln()).abs() / tot_s
                }
            }
        }
    }
}

/// One measured data point referencing an observable channel and replicate block.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    pub channel_index: usize,
    pub block_id: String,
    pub value: f64,
    pub censored_below_loq: bool,
}

impl Observation {
    #[must_use]
    pub fn uncensored(channel_index: usize, block_id: impl Into<String>, value: f64) -> Self {
        Self {
            channel_index,
            block_id: block_id.into(),
            value,
            censored_below_loq: false,
        }
    }

    #[must_use]
    pub fn below_loq(channel_index: usize, block_id: impl Into<String>, loq: f64) -> Self {
        Self {
            channel_index,
            block_id: block_id.into(),
            value: loq,
            censored_below_loq: true,
        }
    }
}

/// Independent vs technical replicate block metadata (blocking pseudoreplication).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplicateBlock {
    pub block_id: String,
    pub specimen_lot_id: String,
    pub n_technical_replicates: usize,
    pub independent: bool,
}

/// Validate that replicate blocks contain no duplicate `block_id`s and that independent
/// experimental blocks never reuse the same `specimen_lot_id` (`FCHEM-GYM-PSEUDOREPLICATION`).
pub fn validate_replicate_blocks(blocks: &[ReplicateBlock]) -> Result<(), OedRefusal> {
    let mut seen_blocks = BTreeSet::new();
    let mut seen_indep_lots = BTreeSet::new();
    for b in blocks {
        if b.n_technical_replicates == 0 {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!("replicate block '{}' has n_technical_replicates == 0", b.block_id),
                "Record at least 1 replicate per block.",
                None,
            ));
        }
        if !seen_blocks.insert(b.block_id.as_str()) {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!("duplicate block_id '{}' in noise model", b.block_id),
                "Use unique block_id values; collapse technical replicates before scoring.",
                None,
            ));
        }
        if b.independent && !seen_indep_lots.insert(b.specimen_lot_id.as_str()) {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!(
                    "independent block '{}' reuses specimen_lot_id '{}'",
                    b.block_id, b.specimen_lot_id
                ),
                "Mark repeated measurements on one lot as independent=false or prepare distinct specimen lots.",
                None,
            ));
        }
    }
    Ok(())
}

/// Total log-likelihood for a prediction vector `preds` aligned with `observations`.
pub fn dataset_log_likelihood(
    channels: &[NoiseChannel],
    observations: &[Observation],
    preds: &[f64],
) -> Result<f64, OedRefusal> {
    if observations.len() != preds.len() {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!(
                "prediction count {} != observation count {}",
                preds.len(),
                observations.len()
            ),
            "Return one predicted observable per observation.",
            None,
        ));
    }
    let mut total = 0.0_f64;
    for (obs, &mu) in observations.iter().zip(preds.iter()) {
        let ch = channels.get(obs.channel_index).ok_or_else(|| {
            OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "observation channel_index {} out of range (len={})",
                    obs.channel_index,
                    channels.len()
                ),
                "Ensure every observation references a declared NoiseChannel.",
                None,
            )
        })?;
        let ll = ch.log_likelihood(obs, mu)?;
        if !ll.is_finite() {
            return Ok(f64::NEG_INFINITY);
        }
        total += ll;
    }
    Ok(total)
}

// ---------------------------------------------------------------------------
// Marginal likelihood estimators (Low-D GL quadrature & Medium-D tempered SMC)
// ---------------------------------------------------------------------------

/// Which numerical marginal likelihood estimator to run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EvidenceMethod {
    /// Automatic selection: tensor Gauss–Legendre for `d <= 3`, tempered SMC for `4 <= d <= 12`.
    Auto,
    /// Exact deterministic tensor Gauss–Legendre quadrature (`d <= 3`).
    GaussLegendre { nodes_per_dim: usize },
    /// Seeded adaptive tempered Sequential Monte Carlo (`1 <= d <= 12`).
    TemperedSmc(TemperedSmcConfig),
    /// Direct prior Importance Sampling (`1 <= d <= 12`; useful as diagnostic / low-ESS control).
    RawImportanceSampling { n_samples: usize },
}

/// Tuning controls for deterministic seeded adaptive tempered SMC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TemperedSmcConfig {
    /// Particles per independent seeded replica.
    pub n_particles: usize,
    /// Independent seeded replicas used to compute an honest empirical `SE(log Z)`.
    pub n_replicas: usize,
    /// Target fractional incremental ESS `(0.2..=0.98)` guiding adaptive `beta_t` stepping.
    pub ess_target_frac: f64,
    /// Number of Metropolis–Hastings rejuvenation sweeps per tempering stage.
    pub mh_steps: usize,
    /// Maximum tempering steps before failing closed (`FCHEM-WK-BUDGET`).
    pub max_temps: usize,
}

impl Default for TemperedSmcConfig {
    fn default() -> Self {
        Self {
            n_particles: 1024,
            n_replicas: 4,
            ess_target_frac: 0.85,
            mh_steps: 4,
            max_temps: 64,
        }
    }
}

/// Weighted parameter support retained for posterior predictive checks & sequential coherence.
#[derive(Clone, Debug)]
pub struct PosteriorGrid {
    /// Parameter vectors in original `theta` space.
    pub points: Vec<Vec<f64>>,
    /// Normalized log posterior weights `ln w_i` with `log_sum_exp(log_weights) == 0`.
    pub log_weights: Vec<f64>,
}

/// Marginal likelihood estimation receipt for one candidate mechanism (strictly `Estimated`).
#[derive(Clone, Debug)]
pub struct EvidenceEstimate {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub log_z: f64,
    /// Monte Carlo standard error `SE(log Z)` (`0.0` for deterministic Gauss–Legendre quadrature).
    pub se_log_z: f64,
    /// Minimum effective sample size encountered (deterministic quadrature reports `n_nodes` or
    /// posterior weight ESS; raw IS & SMC report exact log-space Kish ESS).
    pub ess: f64,
    /// Total forward-model evaluations consumed.
    pub n_evals: usize,
    /// Number of tempering steps (`0` for quadrature / raw IS).
    pub n_temps: usize,
    /// Name of estimator actually invoked.
    pub estimator_kind: &'static str,
    /// Retained normalized posterior points/weights (used by PPC & sequential update).
    pub posterior: PosteriorGrid,
}

/// Default deterministic Gauss–Legendre node count per dimension for `d = 0..=3`.
#[must_use]
pub const fn default_gl_nodes_per_dim(dim: usize) -> usize {
    match dim {
        0 => 1,
        1 => 48,
        2 => 28,
        _ => 18,
    }
}

/// Estimate marginal likelihood `log Z = ln integral p(theta) p(y | theta) d theta`
/// using the requested deterministic estimator.
pub fn estimate_log_evidence<F>(
    priors: &[ParameterPrior],
    method: EvidenceMethod,
    seed: u64,
    mut log_likelihood: F,
) -> Result<EvidenceEstimate, OedRefusal>
where
    F: FnMut(&[f64]) -> Result<f64, OedRefusal>,
{
    for p in priors {
        p.prior.validate(&p.name)?;
    }
    let dim = priors.len();
    if dim > MEDIUM_D_SMC_MAX_DIM {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!("parameter dimension d={dim} exceeds supported max {MEDIUM_D_SMC_MAX_DIM}"),
            "Reduce active nuisance parameters to d <= 12.",
            None,
        ));
    }
    if dim == 0 {
        let ll = log_likelihood(&[])?;
        if ll.is_nan() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "0-parameter log-likelihood returned NaN",
                "Ensure forward model returns finite or -inf log-likelihood.",
                None,
            ));
        }
        return Ok(EvidenceEstimate {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            log_z: ll,
            se_log_z: 0.0,
            ess: f64::INFINITY,
            n_evals: 1,
            n_temps: 0,
            estimator_kind: "exact_zero_dim",
            posterior: PosteriorGrid {
                points: vec![Vec::new()],
                log_weights: vec![0.0],
            },
        });
    }

    match method {
        EvidenceMethod::Auto => {
            if dim <= LOW_D_QUAD_MAX_DIM {
                estimate_gauss_legendre(priors, default_gl_nodes_per_dim(dim), &mut log_likelihood)
            } else {
                estimate_tempered_smc(priors, TemperedSmcConfig::default(), seed, &mut log_likelihood)
            }
        }
        EvidenceMethod::GaussLegendre { nodes_per_dim } => {
            if dim > LOW_D_QUAD_MAX_DIM {
                return Err(OedRefusal::new(
                    "FCHEM-WK-BUDGET",
                    format!(
                        "tensor Gauss-Legendre requested for d={dim} > {LOW_D_QUAD_MAX_DIM}"
                    ),
                    "Use EvidenceMethod::TemperedSmc or EvidenceMethod::Auto for 4 <= d <= 12.",
                    None,
                ));
            }
            estimate_gauss_legendre(priors, nodes_per_dim, &mut log_likelihood)
        }
        EvidenceMethod::TemperedSmc(cfg) => {
            estimate_tempered_smc(priors, cfg, seed, &mut log_likelihood)
        }
        EvidenceMethod::RawImportanceSampling { n_samples } => {
            estimate_raw_is(priors, n_samples, seed, &mut log_likelihood)
        }
    }
}

/// Build the exact tensor Gauss–Legendre prior grid `(points, log_prior_quad_weights)`.
/// Note `log_sum_exp(log_prior_quad_weights) ≈ 0.0` (matches `integral p(theta) d theta = 1`).
pub fn build_prior_quadrature_grid(
    priors: &[ParameterPrior],
    nodes_per_dim: usize,
) -> Result<PosteriorGrid, OedRefusal> {
    let dim = priors.len();
    if dim > LOW_D_QUAD_MAX_DIM {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!("quadrature grid supports d <= {LOW_D_QUAD_MAX_DIM}, got d={dim}"),
            "Use TemperedSmc for d >= 4.",
            None,
        ));
    }
    if dim == 0 {
        return Ok(PosteriorGrid {
            points: vec![Vec::new()],
            log_weights: vec![0.0],
        });
    }
    for p in priors {
        p.prior.validate(&p.name)?;
    }
    let (base_x, base_w) = gauss_legendre_nodes_weights(nodes_per_dim)?;
    let has_normal_gh = nodes_per_dim <= 64
        && priors
            .iter()
            .any(|p| matches!(p.prior, PriorKind::Normal { .. }));
    let gh = if has_normal_gh {
        Some(eig::probabilists_gauss_hermite(nodes_per_dim)?)
    } else {
        None
    };
    let mut axis_pts: Vec<Vec<(f64, f64)>> = Vec::with_capacity(dim);
    for p in priors {
        let mut pts = Vec::with_capacity(nodes_per_dim);
        if let (&PriorKind::Normal { mean, std }, Some((gh_x, gh_w))) = (&p.prior, gh.as_ref()) {
            // Exact probabilists' Gauss–Hermite matches normalization (sum w == 1) and
            // first 2*n - 1 Gaussian moments even at small n (e.g. n = 3, 5).
            for (&zg, &wg) in gh_x.iter().zip(gh_w.iter()) {
                pts.push((mean + std * zg, wg.ln()));
            }
        } else {
            let (a, b) = p.prior.work_bounds();
            let mid = 0.5 * (a + b);
            let half = 0.5 * (b - a);
            let log_half = half.ln();
            for (&xi, &wi) in base_x.iter().zip(base_w.iter()) {
                let u = mid + half * xi;
                let (theta, log_pu) = p.prior.map_work_coord(u);
                let lw = log_half + wi.ln() + log_pu;
                pts.push((theta, lw));
            }
            // Renormalize bounded truncated-prior quadrature so PosteriorGrid invariant
            // `log_sum_exp(log_weights) == 0.0` holds exactly at every `nodes_per_dim`.
            let ax_lse = log_sum_exp(&pts.iter().map(|&(_, lw)| lw).collect::<Vec<_>>());
            if ax_lse.is_finite() {
                for (_, lw) in &mut pts {
                    *lw -= ax_lse;
                }
            }
        }
        axis_pts.push(pts);
    }

    let total = nodes_per_dim.saturating_pow(dim as u32);
    if total > 200_000 {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!("tensor quadrature grid size {total} exceeds cap 200_000"),
            "Reduce nodes_per_dim or use TemperedSmc.",
            None,
        ));
    }
    let mut points = Vec::with_capacity(total);
    let mut log_weights = Vec::with_capacity(total);
    let mut idx = vec![0usize; dim];
    for _ in 0..total {
        let mut theta = Vec::with_capacity(dim);
        let mut lw = 0.0_f64;
        for (d, &id) in idx.iter().enumerate() {
            let (t, w) = axis_pts[d][id];
            theta.push(t);
            lw += w;
        }
        points.push(theta);
        log_weights.push(lw);
        for d in (0..dim).rev() {
            idx[d] += 1;
            if idx[d] < nodes_per_dim {
                break;
            }
            idx[d] = 0;
        }
    }
    Ok(PosteriorGrid {
        points,
        log_weights,
    })
}

/// Update an existing normalized quadrature/particle [`PosteriorGrid`] with a new data batch,
/// returning `(incremental_log_z, updated_normalized_posterior)`.
///
/// Satisfies exact sequential-vs-batch Bayes coherence:
/// `log_z(y_1) + log_z(y_2 | y_1) == log_z(y_1, y_2)` to floating-point rounding (`< 1e-12`).
pub fn update_posterior_grid<F>(
    prior_grid: &PosteriorGrid,
    mut batch_log_likelihood: F,
) -> Result<(f64, PosteriorGrid), OedRefusal>
where
    F: FnMut(&[f64]) -> Result<f64, OedRefusal>,
{
    if prior_grid.points.len() != prior_grid.log_weights.len() || prior_grid.points.is_empty() {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "invalid or empty PosteriorGrid",
            "Build PosteriorGrid via build_prior_quadrature_grid or estimate_log_evidence.",
            None,
        ));
    }
    let mut unnorm = Vec::with_capacity(prior_grid.points.len());
    for (pt, &lw) in prior_grid.points.iter().zip(prior_grid.log_weights.iter()) {
        let ll = batch_log_likelihood(pt)?;
        if ll.is_nan() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "log-likelihood returned NaN during posterior grid update",
                "Guard forward models against NaN inputs/outputs.",
                None,
            ));
        }
        unnorm.push(lw + ll);
    }
    let log_z_inc = log_sum_exp(&unnorm);
    let log_weights = if log_z_inc.is_finite() {
        unnorm.into_iter().map(|v| v - log_z_inc).collect()
    } else {
        prior_grid.log_weights.clone()
    };
    Ok((
        log_z_inc,
        PosteriorGrid {
            points: prior_grid.points.clone(),
            log_weights,
        },
    ))
}

fn build_quadrature_grid_on_bounds(
    priors: &[ParameterPrior],
    bounds: &[(f64, f64)],
    nodes_per_dim: usize,
) -> Result<PosteriorGrid, OedRefusal> {
    let dim = priors.len();
    let (base_x, base_w) = gauss_legendre_nodes_weights(nodes_per_dim)?;
    let mut axis_pts: Vec<Vec<(f64, f64)>> = Vec::with_capacity(dim);
    for (p, &(a, b)) in priors.iter().zip(bounds.iter()) {
        let mid = 0.5 * (a + b);
        let half = 0.5 * (b - a);
        let log_half = half.ln();
        let mut pts = Vec::with_capacity(nodes_per_dim);
        for (&xi, &wi) in base_x.iter().zip(base_w.iter()) {
            let u = mid + half * xi;
            let (theta, log_pu) = p.prior.map_work_coord(u);
            let lw = log_half + wi.ln() + log_pu;
            pts.push((theta, lw));
        }
        axis_pts.push(pts);
    }
    let total = nodes_per_dim.saturating_pow(dim as u32);
    if total > 200_000 {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!("tensor quadrature grid size {total} exceeds cap 200_000"),
            "Reduce nodes_per_dim or use TemperedSmc.",
            None,
        ));
    }
    let mut points = Vec::with_capacity(total);
    let mut log_weights = Vec::with_capacity(total);
    let mut idx = vec![0usize; dim];
    for _ in 0..total {
        let mut theta = Vec::with_capacity(dim);
        let mut lw = 0.0_f64;
        for (d, &id) in idx.iter().enumerate() {
            let (t, w) = axis_pts[d][id];
            theta.push(t);
            lw += w;
        }
        points.push(theta);
        log_weights.push(lw);
        for d in (0..dim).rev() {
            idx[d] += 1;
            if idx[d] < nodes_per_dim {
                break;
            }
            idx[d] = 0;
        }
    }
    Ok(PosteriorGrid {
        points,
        log_weights,
    })
}

fn estimate_gauss_legendre<F>(
    priors: &[ParameterPrior],
    nodes_per_dim: usize,
    log_likelihood: &mut F,
) -> Result<EvidenceEstimate, OedRefusal>
where
    F: FnMut(&[f64]) -> Result<f64, OedRefusal>,
{
    let dim = priors.len();
    let full_bounds: Vec<(f64, f64)> = priors.iter().map(|p| p.prior.work_bounds()).collect();
    let mut cur_bounds = full_bounds.clone();
    let prior_grid = build_quadrature_grid_on_bounds(priors, &cur_bounds, nodes_per_dim)?;
    let mut n_evals = prior_grid.points.len();
    let (mut log_z, mut posterior) = update_posterior_grid(&prior_grid, &mut *log_likelihood)?;

    // Iterative adaptive posterior-centered refinement for unimodal posteriors much narrower
    // than the prior support (clamped to `full_bounds`, guarding `outside_mass < 1e-12`).
    if log_z.is_finite() && nodes_per_dim >= 8 {
        let to_work = |p: &PriorKind, t: f64| match p {
            PriorKind::LogUniform { .. } => t.ln(),
            _ => t,
        };
        for _pass in 0..6 {
            let mut mean_u = vec![0.0_f64; dim];
            let mut var_u = vec![0.0_f64; dim];
            for (pt, &lw) in posterior.points.iter().zip(posterior.log_weights.iter()) {
                let w = lw.exp();
                for d in 0..dim {
                    mean_u[d] += w * to_work(&priors[d].prior, pt[d]);
                }
            }
            for (pt, &lw) in posterior.points.iter().zip(posterior.log_weights.iter()) {
                let w = lw.exp();
                for d in 0..dim {
                    let diff = to_work(&priors[d].prior, pt[d]) - mean_u[d];
                    var_u[d] += w * diff * diff;
                }
            }
            let mut zoomed = Vec::with_capacity(dim);
            let mut changed = false;
            for d in 0..dim {
                let (fa, fb) = full_bounds[d];
                let (ca, cb) = cur_bounds[d];
                let cur_span = cb - ca;
                let sd = var_u[d].max(0.0).sqrt();
                // Center Gauss-Legendre spacing is ~ (pi/2) * cur_span / n; use 2.2 * cur_span / n
                // so a peak falling directly between two coarse nodes stays inside the zoomed box.
                let min_half = (2.2 * cur_span / (nodes_per_dim as f64)).max(9.0 * sd);
                let (za, zb) = if let &PriorKind::Normal { mean, std } = &priors[d].prior {
                    // Unbounded Normal prior: allow expanding beyond initial +-8*std if posterior
                    // mass piles up against the box edge (capped at +-64*std for overflow safety).
                    let lo_cap = mean - 64.0 * std;
                    let hi_cap = mean + 64.0 * std;
                    let near_lo = mean_u[d] - ca < 0.08 * cur_span;
                    let near_hi = cb - mean_u[d] < 0.08 * cur_span;
                    let exp_a = if near_lo {
                        (ca - 0.75 * cur_span).max(lo_cap)
                    } else {
                        (mean_u[d] - min_half).max(ca.min(fa))
                    };
                    let exp_b = if near_hi {
                        (cb + 0.75 * cur_span).min(hi_cap)
                    } else {
                        (mean_u[d] + min_half).min(cb.max(fb))
                    };
                    (exp_a, exp_b)
                } else {
                    ((mean_u[d] - min_half).max(fa), (mean_u[d] + min_half).min(fb))
                };
                let new_span = zb - za;
                let center_shift = (0.5 * (za + zb) - 0.5 * (ca + cb)).abs();
                let expanded = za < ca || zb > cb;
                if sd.is_finite()
                    && new_span > 0.0
                    && (expanded || new_span < 0.85 * cur_span || center_shift > 0.1 * cur_span)
                {
                    changed = true;
                    zoomed.push((za, zb));
                } else {
                    zoomed.push((ca, cb));
                }
            }
            if !changed {
                break;
            }
            let mut outside_mass = 0.0_f64;
            for (pt, &lw) in posterior.points.iter().zip(posterior.log_weights.iter()) {
                let out = (0..dim).any(|d| {
                    let u = to_work(&priors[d].prior, pt[d]);
                    u < zoomed[d].0 || u > zoomed[d].1
                });
                if out {
                    outside_mass += lw.exp();
                }
            }
            if outside_mass >= 1.0e-12 {
                break;
            }
            let z_grid = build_quadrature_grid_on_bounds(priors, &zoomed, nodes_per_dim)?;
            n_evals += z_grid.points.len();
            let (lz2, post2) = update_posterior_grid(&z_grid, &mut *log_likelihood)?;
            if !lz2.is_finite() {
                break;
            }
            let prev_log_z = log_z;
            log_z = lz2;
            posterior = post2;
            cur_bounds = zoomed;
            if (log_z - prev_log_z).abs() <= 1.0e-13 * (1.0 + log_z.abs()) {
                break;
            }
        }
        // Compare across increasing quadrature order (never reuse fixed-order box-zoom
        // `prev_log_z`, which can hit ~0 when the box stops moving even though `nodes_per_dim`
        // still has discretization error on a tilted ridge!). Strict cap <= 200_000 points.
        let mut cur_n = nodes_per_dim;
        let max_n = match dim {
            1 => 2048usize,
            2 => 256,
            3 => 50,
            _ => cur_n,
        };
        let mut prev_order_log_z = f64::NAN;
        let mut cap_truncated = false;
        while (!prev_order_log_z.is_finite()
            || (log_z - prev_order_log_z).abs() > 1.0e-10 * (1.0 + log_z.abs()))
            && (1..=3).contains(&dim)
        {
            if cur_n >= max_n {
                cap_truncated = true;
                break;
            }
            let next_n = ((cur_n * 3) / 2).max(cur_n + 8).min(max_n);
            let r_grid = build_quadrature_grid_on_bounds(priors, &cur_bounds, next_n)?;
            n_evals += r_grid.points.len();
            let (lz_r, post_r) = update_posterior_grid(&r_grid, &mut *log_likelihood)?;
            if !lz_r.is_finite() {
                break;
            }
            prev_order_log_z = log_z;
            log_z = lz_r;
            posterior = post_r;
            cur_n = next_n;
        }
        let residual_err = if cap_truncated && prev_order_log_z.is_finite() && log_z.is_finite() {
            let d = (log_z - prev_order_log_z).abs();
            if d > 1.0e-10 * (1.0 + log_z.abs()) {
                d
            } else {
                0.0
            }
        } else {
            0.0
        };
        let ess = if log_z.is_finite() {
            f64::INFINITY
        } else {
            0.0
        };
        return Ok(EvidenceEstimate {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            log_z,
            se_log_z: residual_err,
            ess,
            n_evals,
            n_temps: 0,
            estimator_kind: "gauss_legendre_tensor",
            posterior,
        });
    }

    // Deterministic tensor Gauss-Legendre quadrature has zero Monte-Carlo sampling variance
    // (se_log_z == 0.0); only stochastic estimators suffer importance-weight ESS collapse.
    let ess = if log_z.is_finite() {
        f64::INFINITY
    } else {
        0.0
    };
    Ok(EvidenceEstimate {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        log_z,
        se_log_z: 0.0,
        ess,
        n_evals,
        n_temps: 0,
        estimator_kind: "gauss_legendre_tensor",
        posterior,
    })
}

fn estimate_raw_is<F>(
    priors: &[ParameterPrior],
    n_samples: usize,
    seed: u64,
    log_likelihood: &mut F,
) -> Result<EvidenceEstimate, OedRefusal>
where
    F: FnMut(&[f64]) -> Result<f64, OedRefusal>,
{
    if n_samples < 2 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("RawImportanceSampling requires n_samples >= 2 (got {n_samples})"),
            "Increase n_samples.",
            None,
        ));
    }
    let mut rng = SplitMix64::new(seed);
    let dim = priors.len();
    let mut points = Vec::with_capacity(n_samples);
    let mut log_liks = Vec::with_capacity(n_samples);
    for _ in 0..n_samples {
        let mut theta = Vec::with_capacity(dim);
        for p in priors {
            let u = p.prior.sample_work(&mut rng);
            let (t, _) = p.prior.map_work_coord(u);
            theta.push(t);
        }
        let ll = log_likelihood(&theta)?;
        if ll.is_nan() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "log-likelihood returned NaN during importance sampling",
                "Ensure forward model returns finite or -inf log-likelihood.",
                None,
            ));
        }
        points.push(theta);
        log_liks.push(ll);
    }
    let lse = log_sum_exp(&log_liks);
    let nf = n_samples as f64;
    let log_z = lse - nf.ln();
    let ess = effective_sample_size_log(&log_liks);
    // Delta-method SE(log Z) = sqrt(sum (w_norm_i - 1/N)^2 * N / (N - 1)) = sqrt((N / ESS - 1) / (N - 1)).
    let se_log_z = if log_z.is_finite() && ess > 0.0 {
        (((nf / ess) - 1.0).max(0.0) / (nf - 1.0)).sqrt()
    } else {
        f64::INFINITY
    };
    let log_weights = if lse.is_finite() {
        log_liks.iter().map(|&ll| ll - lse).collect()
    } else {
        vec![-nf.ln(); n_samples]
    };
    Ok(EvidenceEstimate {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        log_z,
        se_log_z,
        ess,
        n_evals: n_samples,
        n_temps: 0,
        estimator_kind: "raw_importance_sampling",
        posterior: PosteriorGrid {
            points,
            log_weights,
        },
    })
}

struct SmcReplicaOut {
    log_z: f64,
    min_ess: f64,
    n_evals: usize,
    n_temps: usize,
    points: Vec<Vec<f64>>,
    log_weights: Vec<f64>,
}

fn run_single_smc_replica<F>(
    priors: &[ParameterPrior],
    cfg: TemperedSmcConfig,
    seed: u64,
    log_likelihood: &mut F,
) -> Result<SmcReplicaOut, OedRefusal>
where
    F: FnMut(&[f64]) -> Result<f64, OedRefusal>,
{
    let dim = priors.len();
    let n = cfg.n_particles;
    let nf = n as f64;
    let target_ess = (cfg.ess_target_frac * nf).clamp(2.0, nf - 1.0);
    let mut rng = SplitMix64::new(seed);

    let mut work_pts: Vec<Vec<f64>> = Vec::with_capacity(n);
    let mut log_priors: Vec<f64> = Vec::with_capacity(n);
    let mut log_liks: Vec<f64> = Vec::with_capacity(n);
    let mut theta_buf = vec![0.0_f64; dim];
    let mut n_evals = 0usize;

    for _ in 0..n {
        let mut u = Vec::with_capacity(dim);
        let mut lp = 0.0_f64;
        for (d, p) in priors.iter().enumerate() {
            let ud = p.prior.sample_work(&mut rng);
            let (td, lpd) = p.prior.map_work_coord(ud);
            u.push(ud);
            theta_buf[d] = td;
            lp += lpd;
        }
        let ll = log_likelihood(&theta_buf)?;
        n_evals += 1;
        if ll.is_nan() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "log-likelihood returned NaN during SMC initialization",
                "Guard forward model against NaN.",
                None,
            ));
        }
        work_pts.push(u);
        log_priors.push(lp);
        log_liks.push(ll);
    }

    let mut beta = 0.0_f64;
    let mut log_z = 0.0_f64;
    let mut min_ess = nf;
    let mut n_temps = 0usize;
    let mut log_w = vec![-nf.ln(); n];
    let mut inc_lw = vec![0.0_f64; n];
    let mut cand_u = vec![0.0_f64; dim];
    let mut step_scale = 2.38 / (dim as f64).sqrt();
    let prior_scales: Vec<f64> = priors.iter().map(|p| p.prior.work_scale()).collect();

    while beta < 1.0 {
        if n_temps >= cfg.max_temps {
            return Err(OedRefusal::new(
                "FCHEM-WK-BUDGET",
                format!(
                    "tempered SMC exceeded max_temps={} at beta={beta:.6}",
                    cfg.max_temps
                ),
                "Increase max_temps or n_particles, or inspect likelihood sharpness.",
                None,
            ));
        }
        let remaining = 1.0 - beta;
        let eval_ess_for_db = |db: f64, buf: &mut [f64]| -> f64 {
            for (dst, (&lw, &ll)) in buf.iter_mut().zip(log_w.iter().zip(log_liks.iter())) {
                *dst = if ll.is_finite() {
                    lw + db * ll
                } else {
                    f64::NEG_INFINITY
                };
            }
            effective_sample_size_log(buf)
        };

        let full_ess = eval_ess_for_db(remaining, &mut inc_lw);
        let (next_beta, step_ess) = if full_ess >= target_ess {
            (1.0, full_ess)
        } else {
            // Bisect db in (0, remaining) so ESS(db) ~= target_ess.
            let mut lo = 0.0_f64;
            let mut hi = remaining;
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if eval_ess_for_db(mid, &mut inc_lw) >= target_ess {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let db = lo.max(remaining * 1.0e-6);
            let e = eval_ess_for_db(db, &mut inc_lw);
            ((beta + db).min(1.0), e)
        };

        let db = next_beta - beta;
        for (dst, &ll) in inc_lw.iter_mut().zip(log_liks.iter()) {
            *dst = if ll.is_finite() {
                db * ll
            } else {
                f64::NEG_INFINITY
            };
        }
        // Incremental evidence: Z_{t} / Z_{t-1} = sum_i w_{t-1, i} exp(db * ll_i).
        let inc_log_z = log_weighted_sum_exp(&log_w, &inc_lw)?;
        if !inc_log_z.is_finite() {
            return Ok(SmcReplicaOut {
                log_z: f64::NEG_INFINITY,
                min_ess: 0.0,
                n_evals,
                n_temps: n_temps + 1,
                points: Vec::new(),
                log_weights: Vec::new(),
            });
        }
        log_z += inc_log_z;
        for (w, &ilw) in log_w.iter_mut().zip(inc_lw.iter()) {
            *w = (*w + ilw) - inc_log_z;
        }
        if step_ess < min_ess {
            min_ess = step_ess;
        }
        beta = next_beta;
        n_temps += 1;

        if beta >= 1.0 {
            break;
        }

        // Compute weighted empirical covariance (Cholesky L) before systematic resampling.
        let mut mean = vec![0.0_f64; dim];
        for (pt, &lw) in work_pts.iter().zip(log_w.iter()) {
            let w = lw.exp();
            for (m, &x) in mean.iter_mut().zip(pt.iter()) {
                *m += w * x;
            }
        }
        let mut cov = vec![0.0_f64; dim * dim];
        for (pt, &lw) in work_pts.iter().zip(log_w.iter()) {
            let w = lw.exp();
            for i in 0..dim {
                let di = pt[i] - mean[i];
                for j in i..dim {
                    cov[i * dim + j] += w * di * (pt[j] - mean[j]);
                }
            }
        }
        for i in 0..dim {
            let jitter = (1.0e-6 * prior_scales[i]).powi(2);
            cov[i * dim + i] = cov[i * dim + i].max(jitter) + jitter;
            for j in (i + 1)..dim {
                cov[j * dim + i] = cov[i * dim + j];
            }
        }
        let chol = cholesky_lower(&cov, dim).unwrap_or_else(|| {
            let mut l = vec![0.0_f64; dim * dim];
            for (i, &sc) in prior_scales.iter().enumerate() {
                l[i * dim + i] = sc * 0.25;
            }
            l
        });

        // Deterministic systematic resampling (scaled by explicit w_sum; never picks a zero-weight tail particle).
        let weights: Vec<f64> = log_w.iter().map(|&lw| lw.exp()).collect();
        let w_sum: f64 = weights.iter().sum();
        let last_pos = weights.iter().rposition(|&w| w > 0.0).unwrap_or(0);
        let u0 = rng.next_open01() / nf;
        let mut cum = 0.0_f64;
        let mut j = 0usize;
        let mut new_pts = Vec::with_capacity(n);
        let mut new_lp = Vec::with_capacity(n);
        let mut new_ll = Vec::with_capacity(n);
        for k in 0..n {
            let thresh = (u0 + (k as f64) / nf) * w_sum;
            while j < last_pos && cum + weights[j] < thresh {
                cum += weights[j];
                j += 1;
            }
            new_pts.push(work_pts[j].clone());
            new_lp.push(log_priors[j]);
            new_ll.push(log_liks[j]);
        }
        work_pts = new_pts;
        log_priors = new_lp;
        log_liks = new_ll;
        log_w.fill(-nf.ln());

        // Multivariate RWMH rejuvenation sweeps invariant to p(u) * L(u)^beta.
        let mut z_vec = vec![0.0_f64; dim];
        let mut accepted = 0usize;
        let mut proposals = 0usize;
        for _ in 0..cfg.mh_steps {
            for p_idx in 0..n {
                for zv in &mut z_vec {
                    *zv = rng.next_normal();
                }
                let cur = &work_pts[p_idx];
                let mut lp_cand = 0.0_f64;
                let mut in_support = true;
                for i in 0..dim {
                    let mut delta = 0.0_f64;
                    let row = &chol[i * dim..i * dim + i + 1];
                    for (k, &lik) in row.iter().enumerate() {
                        delta += lik * z_vec[k];
                    }
                    let u_i = cur[i] + step_scale * delta;
                    let (t_i, lpi) = priors[i].prior.map_work_coord(u_i);
                    if !lpi.is_finite() {
                        in_support = false;
                        break;
                    }
                    cand_u[i] = u_i;
                    theta_buf[i] = t_i;
                    lp_cand += lpi;
                }
                proposals += 1;
                if !in_support {
                    continue;
                }
                let ll_cand = log_likelihood(&theta_buf)?;
                n_evals += 1;
                if ll_cand.is_nan() {
                    return Err(OedRefusal::new(
                        "FCHEM-NUM-NONFINITE",
                        "NaN log_likelihood returned during SMC MH rejuvenation",
                        "Guard forward model likelihood against NaN.",
                        None,
                    ));
                }
                if !ll_cand.is_finite() {
                    continue;
                }
                let log_alpha =
                    (lp_cand + beta * ll_cand) - (log_priors[p_idx] + beta * log_liks[p_idx]);
                if log_alpha >= 0.0 || rng.next_open01().ln() < log_alpha {
                    work_pts[p_idx].copy_from_slice(&cand_u);
                    log_priors[p_idx] = lp_cand;
                    log_liks[p_idx] = ll_cand;
                    accepted += 1;
                }
            }
        }
        if proposals > 0 {
            let acc_rate = (accepted as f64) / (proposals as f64);
            let adj = (0.5 * (acc_rate - 0.25)).exp();
            step_scale = (step_scale * adj).clamp(0.05, 5.0);
        }
    }

    let points: Vec<Vec<f64>> = work_pts
        .into_iter()
        .map(|u| {
            u.into_iter()
                .zip(priors.iter())
                .map(|(ui, p)| p.prior.map_work_coord(ui).0)
                .collect()
        })
        .collect();

    Ok(SmcReplicaOut {
        log_z,
        min_ess,
        n_evals,
        n_temps,
        points,
        log_weights: log_w,
    })
}

fn estimate_tempered_smc<F>(
    priors: &[ParameterPrior],
    cfg: TemperedSmcConfig,
    seed: u64,
    log_likelihood: &mut F,
) -> Result<EvidenceEstimate, OedRefusal>
where
    F: FnMut(&[f64]) -> Result<f64, OedRefusal>,
{
    if cfg.n_particles < 4 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("TemperedSmc requires n_particles >= 4 (got {})", cfg.n_particles),
            "Increase n_particles (default 1024).",
            None,
        ));
    }
    if cfg.n_replicas == 0 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "TemperedSmc requires n_replicas >= 1",
            "Set n_replicas >= 2 for empirical SE(log Z) estimation (default 4).",
            None,
        ));
    }
    if !cfg.ess_target_frac.is_finite() || cfg.ess_target_frac <= 0.0 || cfg.ess_target_frac >= 1.0
    {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!(
                "TemperedSmc ess_target_frac={} must lie in (0, 1)",
                cfg.ess_target_frac
            ),
            "Use e.g. 0.85.",
            None,
        ));
    }

    let root_rng = SplitMix64::new(seed);
    let mut rep_log_z = Vec::with_capacity(cfg.n_replicas);
    let mut min_ess = f64::INFINITY;
    let mut total_evals = 0usize;
    let mut max_temps = 0usize;
    let mut all_points = Vec::new();
    let mut all_lw = Vec::new();

    for r in 0..cfg.n_replicas {
        let rep_seed = root_rng.split((r as u64) + 1).state;
        let out = run_single_smc_replica(priors, cfg, rep_seed, log_likelihood)?;
        total_evals += out.n_evals;
        if out.n_temps > max_temps {
            max_temps = out.n_temps;
        }
        if out.min_ess < min_ess {
            min_ess = out.min_ess;
        }
        rep_log_z.push(out.log_z);
        if out.log_z.is_finite() {
            for (pt, lw) in out.points.into_iter().zip(out.log_weights) {
                all_points.push(pt);
                all_lw.push(lw + out.log_z);
            }
        }
    }

    let log_z = log_sum_exp(&rep_log_z) - (cfg.n_replicas as f64).ln();
    let se_log_z = if !log_z.is_finite() {
        f64::INFINITY
    } else if cfg.n_replicas == 1 {
        let n = cfg.n_particles as f64;
        (((n / min_ess.max(1.0)) - 1.0).max(0.0) / (n - 1.0)).sqrt()
    } else {
        // Unbiased empirical SE across independent seeded SMC replicas in linear Z space
        // mapped to log Z via delta method: SE(log Z) = SD(Z_r / Z_bar) / sqrt(R).
        let rf = cfg.n_replicas as f64;
        let ratios: Vec<f64> = rep_log_z.iter().map(|&lz| (lz - log_z).exp()).collect();
        let mean_r = ratios.iter().sum::<f64>() / rf;
        let var_r: f64 = ratios.iter().map(|&x| (x - mean_r).powi(2)).sum::<f64>() / (rf - 1.0);
        // Guard tiny accidental replica agreement with a conservative floor from log-space SD.
        let finite_lz: Vec<f64> = rep_log_z.iter().copied().filter(|x| x.is_finite()).collect();
        let se_lin = (var_r / rf).sqrt() / mean_r.max(1e-12);
        if finite_lz.len() >= 2 {
            let ml = finite_lz.iter().sum::<f64>() / (finite_lz.len() as f64);
            let vl = finite_lz.iter().map(|&x| (x - ml).powi(2)).sum::<f64>()
                / ((finite_lz.len() - 1) as f64);
            se_lin.max((vl / (finite_lz.len() as f64)).sqrt())
        } else {
            se_lin
        }
    };

    let norm_all = log_sum_exp(&all_lw);
    if norm_all.is_finite() {
        for w in &mut all_lw {
            *w -= norm_all;
        }
    }
    let ess_total = if all_lw.is_empty() {
        0.0
    } else {
        // Account for inter-replica weight collapse via ESS(rep_log_z) and final unique particle
        // count so a collapsed replica ensemble or 0%-acceptance MH chain never inflates ESS.
        let ess_replicas = effective_sample_size_log(&rep_log_z);
        let unique_pts: BTreeSet<Vec<u64>> = all_points
            .iter()
            .map(|pt| pt.iter().map(|v| v.to_bits()).collect())
            .collect();
        (min_ess * ess_replicas).min(unique_pts.len() as f64)
    };

    Ok(EvidenceEstimate {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        log_z,
        se_log_z,
        ess: ess_total,
        n_evals: total_evals,
        n_temps: max_temps,
        estimator_kind: "tempered_smc_adaptive",
        posterior: PosteriorGrid {
            points: all_points,
            log_weights: all_lw,
        },
    })
}

/// Dense lower-triangular Cholesky factorization `A = L L^T` for small SPD matrices (`n <= 64`).
fn cholesky_lower(a: &[f64], n: usize) -> Option<Vec<f64>> {
    if a.len() != n * n {
        return None;
    }
    let mut l = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a[i * n + j];
            for k in 0..j {
                sum -= l[i * n + k] * l[j * n + k];
            }
            if i == j {
                if !sum.is_finite() || sum <= 0.0 {
                    return None;
                }
                l[i * n + j] = sum.sqrt();
            } else {
                l[i * n + j] = sum / l[j * n + j];
            }
        }
    }
    Some(l)
}

/// Solve `L x = b` for lower-triangular `L`.
fn solve_lower(l: &[f64], n: usize, b: &[f64]) -> Vec<f64> {
    let mut x = vec![0.0_f64; n];
    for i in 0..n {
        let mut s = b[i];
        for k in 0..i {
            s -= l[i * n + k] * x[k];
        }
        x[i] = s / l[i * n + i];
    }
    x
}

/// Exact closed-form marginal log-likelihood `ln p(y)` for the conjugate Gaussian-linear model:
/// `y = X theta + eps`, `theta ~ N(prior_mean, prior_cov)`, `eps_i ~ N(0, obs_sigma[i]^2)`.
///
/// Computed via the marginal distribution `y ~ N(X m_0, X S_0 X^T + diag(sigma^2))` using
/// Cholesky decomposition (exact to `~1e-14`).
pub fn analytic_conjugate_normal_linear_log_evidence(
    design_x_row_major: &[f64],
    y: &[f64],
    obs_sigma: &[f64],
    prior_mean: &[f64],
    prior_cov_row_major: &[f64],
) -> Result<f64, OedRefusal> {
    let n = y.len();
    let d = prior_mean.len();
    if obs_sigma.len() != n
        || design_x_row_major.len() != n * d
        || prior_cov_row_major.len() != d * d
    {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "dimension mismatch in analytic conjugate normal-linear inputs",
            "Supply X[n*d], y[n], obs_sigma[n], prior_mean[d], prior_cov[d*d].",
            None,
        ));
    }
    if n == 0 {
        return Ok(0.0);
    }
    for &s in obs_sigma {
        if !s.is_finite() || s <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!("obs_sigma={s} must be finite > 0"),
                "Supply strictly positive observation standard deviations.",
                None,
            ));
        }
    }
    // Residual r = y - X m_0.
    let mut resid = vec![0.0_f64; n];
    for i in 0..n {
        let mut mu = 0.0_f64;
        for k in 0..d {
            mu += design_x_row_major[i * d + k] * prior_mean[k];
        }
        resid[i] = y[i] - mu;
    }
    // XS = X * S_0 [n x d].
    let mut xs = vec![0.0_f64; n * d];
    for i in 0..n {
        for j in 0..d {
            let mut acc = 0.0_f64;
            for k in 0..d {
                acc += design_x_row_major[i * d + k] * prior_cov_row_major[k * d + j];
            }
            xs[i * d + j] = acc;
        }
    }
    // Sigma_y = XS * X^T + diag(sigma^2) [n x n].
    let mut cov_y = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in i..n {
            let mut acc = if i == j {
                obs_sigma[i] * obs_sigma[i]
            } else {
                0.0
            };
            for k in 0..d {
                acc += xs[i * d + k] * design_x_row_major[j * d + k];
            }
            cov_y[i * n + j] = acc;
            cov_y[j * n + i] = acc;
        }
    }
    let l = cholesky_lower(&cov_y, n).ok_or_else(|| {
        OedRefusal::new(
            "FCHEM-NUM-NONFINITE",
            "marginal covariance X S_0 X^T + R is not positive definite",
            "Check that prior_cov is symmetric positive semi-definite and obs_sigma > 0.",
            None,
        )
    })?;
    let z = solve_lower(&l, n, &resid);
    let quad: f64 = z.iter().map(|&v| v * v).sum();
    let log_det: f64 = 2.0 * (0..n).map(|i| l[i * n + i].ln()).sum::<f64>();
    Ok(-0.5 * ((n as f64) * LOG_2PI + log_det + quad))
}

// ---------------------------------------------------------------------------
// Competing mechanisms, posterior predictive check (PPC), & model comparison
// ---------------------------------------------------------------------------

/// Stopping rule thresholds matching `pre_analysis_seal.v1.schema.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StoppingRule {
    /// Minimum linear Bayes factor `BF_12 = Z_best / Z_second` required to declare `Separated`.
    pub bf_threshold: f64,
    /// Minimum effective sample size `ESS` required per hypothesis (fail closed below this).
    pub min_ess: f64,
    /// Multiplier `k` requiring `|log Z_best - log Z_second| >= k * SE_diff` (default `3.0`).
    pub se_sigma_factor: f64,
    /// Posterior predictive `max |z|` threshold flagging model misspecification (default `4.0`).
    pub ppc_sigma_threshold: f64,
    /// Tolerance below which `|log10(BF_12)|` represents an exact tie (`Indeterminate`).
    pub tie_log10_tol: f64,
}

impl Default for StoppingRule {
    fn default() -> Self {
        Self {
            bf_threshold: 10.0,
            min_ess: 200.0,
            se_sigma_factor: 3.0,
            ppc_sigma_threshold: DEFAULT_PPC_SIGMA_THRESHOLD,
            tie_log10_tol: 1.0e-12,
        }
    }
}

/// Boxed deterministic forward predictor mapping parameter vector `theta` to one predicted
/// observable per observation.
pub type ForwardPredictor<'a> = Box<dyn FnMut(&[f64]) -> Result<Vec<f64>, OedRefusal> + 'a>;

/// Forward-model summary for one competing mechanism.
pub struct CandidateMechanism<'a> {
    pub id: String,
    pub prior_weight: f64,
    pub priors: Vec<ParameterPrior>,
    pub method: EvidenceMethod,
    /// Deterministic forward predictor returning one observable value per `Observation`.
    pub predict: ForwardPredictor<'a>,
}

/// Posterior predictive diagnostic for a single candidate mechanism.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelPpcReport {
    pub max_abs_z: f64,
    pub rms_z: f64,
    pub worst_obs_index: Option<usize>,
    pub misspecified: bool,
}

/// Summary of one scored hypothesis in [`ModelComparisonReceipt`].
#[derive(Clone, Debug)]
pub struct ScoredHypothesis {
    pub id: String,
    pub prior_weight: f64,
    pub posterior_weight: f64,
    pub evidence: EvidenceEstimate,
    pub ppc: ModelPpcReport,
}

/// Strictly proper retrospective scores against a pre-sealed or synthetic true mechanism.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProperScores {
    /// Logarithmic score `-ln P(M_true | y)` (`>= 0`, lower is better).
    pub log_score: f64,
    /// Multi-class Brier score `sum_i (P(M_i | y) - 1_{i == true})^2` (`in [0, 2]`, lower is better).
    pub brier_score: f64,
}

/// Compute strictly proper logarithmic and Brier scores for a normalized posterior simplex.
pub fn compute_proper_scores(
    posterior_weights: &BTreeMap<String, f64>,
    true_model_id: &str,
) -> Result<ProperScores, OedRefusal> {
    if posterior_weights.len() < 2 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "proper scoring requires at least 2 competing hypotheses",
            "Provide a normalized posterior_weights map with 2..=16 entries.",
            None,
        ));
    }
    let mut sum = 0.0_f64;
    for (k, &p) in posterior_weights {
        if !p.is_finite() || !(0.0..=1.0).contains(&p) {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                format!("posterior weight for '{k}' is out of [0, 1]: {p}"),
                "Normalize posterior weights onto the probability simplex.",
                None,
            ));
        }
        sum += p;
    }
    if (sum - 1.0).abs() > 1.0e-9 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("posterior weights sum to {sum:.12}, expected 1.0"),
            "Normalize posterior weights before computing proper scores.",
            None,
        ));
    }
    let &p_true = posterior_weights.get(true_model_id).ok_or_else(|| {
        OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("true_model_id '{true_model_id}' not present in posterior_weights"),
            "Pass one of the candidate mechanism IDs.",
            None,
        )
    })?;
    let raw_log_score = -p_true.max(1.0e-300).ln();
    let log_score = if raw_log_score == 0.0 { 0.0 } else { raw_log_score };
    let brier_score: f64 = posterior_weights
        .iter()
        .map(|(k, &p)| {
            let y = if k == true_model_id { 1.0 } else { 0.0 };
            (p - y) * (p - y)
        })
        .sum();
    Ok(ProperScores {
        log_score,
        brier_score,
    })
}

/// Complete Bayesian mechanism-comparison receipt (strictly `Estimated` / `Refused`).
#[derive(Clone, Debug)]
pub struct ModelComparisonReceipt {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub grants: Vec<String>,
    pub writes_to_chemdb: bool,
    pub verdict: Verdict,
    pub leading_model_id: Option<String>,
    /// Strictly normalized posterior probabilities keyed by mechanism ID.
    pub posterior_weights: BTreeMap<String, f64>,
    /// Pairwise `log10(BF_ij) = (log Z_i - log Z_j) / ln 10`, keyed `"M_i__vs__M_j"` (`i != j`).
    pub pairwise_log10_bf: BTreeMap<String, f64>,
    /// Per-hypothesis evidence, ESS, SE, and PPC diagnostics keyed by mechanism ID.
    pub hypotheses: BTreeMap<String, ScoredHypothesis>,
    /// Set `true` when EVERY candidate mechanism lies beyond `ppc_sigma_threshold` (all-models-wrong).
    pub all_models_misspecified: bool,
    /// Structured anomaly flags (e.g. `ALL_MODELS_MISSPECIFIED`).
    pub anomaly_flags: Vec<String>,
    /// Set `true` when verdict was withheld because `|Δ log Z| < se_sigma_factor * SE_diff`.
    pub mc_uncertainty_refused: bool,
    /// Typed §29.6 refusal when `verdict == Verdict::Refused`.
    pub refusal: Option<OedRefusal>,
}

/// Compute posterior predictive check (`PPC`) z-scores for one model using its normalized
/// posterior points and weights.
fn compute_model_ppc<F>(
    channels: &[NoiseChannel],
    observations: &[Observation],
    posterior: &PosteriorGrid,
    threshold: f64,
    predict: &mut F,
) -> Result<ModelPpcReport, OedRefusal>
where
    F: FnMut(&[f64]) -> Result<Vec<f64>, OedRefusal>,
{
    let n_obs = observations.len();
    if n_obs == 0 {
        return Ok(ModelPpcReport {
            max_abs_z: 0.0,
            rms_z: 0.0,
            worst_obs_index: None,
            misspecified: false,
        });
    }
    if posterior.points.is_empty() {
        return Ok(ModelPpcReport {
            max_abs_z: f64::INFINITY,
            rms_z: f64::INFINITY,
            worst_obs_index: Some(0),
            misspecified: true,
        });
    }
    // Keep only points carrying non-negligible posterior weight (> 1e-12 * max weight) so PPC
    // focuses on the posterior mass without wasting forward evaluations on exp(-1000) tails.
    let mut max_lw = f64::NEG_INFINITY;
    for &lw in &posterior.log_weights {
        if lw > max_lw {
            max_lw = lw;
        }
    }
    if !max_lw.is_finite() {
        return Ok(ModelPpcReport {
            max_abs_z: f64::INFINITY,
            rms_z: f64::INFINITY,
            worst_obs_index: Some(0),
            misspecified: true,
        });
    }
    let cutoff = max_lw - 27.631_021_115_928_547; // ln(1e-12)
    let mut active_idx = Vec::new();
    let mut active_w = Vec::new();
    let mut w_sum = 0.0_f64;
    for (idx, &lw) in posterior.log_weights.iter().enumerate() {
        if lw >= cutoff {
            let w = (lw - max_lw).exp();
            active_idx.push(idx);
            active_w.push(w);
            w_sum += w;
        }
    }
    let mut mean_mu = vec![0.0_f64; n_obs];
    let mut m2_mu = vec![0.0_f64; n_obs];
    // Weighted Welford-style variance for numerical stability.
    let mut cached_preds: Vec<(f64, Vec<f64>)> = Vec::with_capacity(active_idx.len());
    for (&idx, &w) in active_idx.iter().zip(active_w.iter()) {
        let wn = w / w_sum;
        let preds = predict(&posterior.points[idx])?;
        for (m, &p) in mean_mu.iter_mut().zip(preds.iter()) {
            *m += wn * p;
        }
        cached_preds.push((wn, preds));
    }
    for (wn, preds) in &cached_preds {
        for (v, (&p, &m)) in m2_mu.iter_mut().zip(preds.iter().zip(mean_mu.iter())) {
            let d = p - m;
            *v += wn * d * d;
        }
    }
    let mut max_z = 0.0_f64;
    let mut sum_z2 = 0.0_f64;
    let mut worst = None;
    for (i, obs) in observations.iter().enumerate() {
        let z = channels[obs.channel_index].ppc_z_score(obs, mean_mu[i], m2_mu[i]);
        if !z.is_finite() {
            return Ok(ModelPpcReport {
                max_abs_z: f64::INFINITY,
                rms_z: f64::INFINITY,
                worst_obs_index: Some(i),
                misspecified: true,
            });
        }
        if z > max_z || worst.is_none() {
            max_z = z;
            worst = Some(i);
        }
        sum_z2 += z * z;
    }
    let rms_z = (sum_z2 / (n_obs as f64)).sqrt();
    Ok(ModelPpcReport {
        max_abs_z: max_z,
        rms_z,
        worst_obs_index: worst,
        misspecified: max_z > threshold,
    })
}

/// Evaluate marginal likelihoods, Bayes factors, normalized `Estimated` posterior weights,
/// posterior predictive misspecification checks, and fail-closed stopping-rule verdicts across
/// `2..=16` competing mechanisms.
///
/// Order-invariant: permuting `mechanisms` produces identical `posterior_weights`,
/// `pairwise_log10_bf`, and `verdict` (each mechanism's stochastic seed is derived from
/// `(seed, mechanism.id)` via BLAKE3 so shuffling input order does not even perturb SMC draws!).
pub fn compare_mechanisms(
    mechanisms: &mut [CandidateMechanism<'_>],
    channels: &[NoiseChannel],
    replicate_blocks: &[ReplicateBlock],
    observations: &[Observation],
    rule: StoppingRule,
    seed: u64,
) -> Result<ModelComparisonReceipt, OedRefusal> {
    if !(2..=16).contains(&mechanisms.len()) {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!(
                "HypothesisSet requires 2..=16 mechanisms, got {}",
                mechanisms.len()
            ),
            "Declare between 2 and 16 competing candidate mechanisms.",
            None,
        ));
    }
    for ch in channels {
        ch.validate()?;
    }
    validate_replicate_blocks(replicate_blocks)?;
    let block_map: BTreeMap<&str, &ReplicateBlock> = replicate_blocks
        .iter()
        .map(|b| (b.block_id.as_str(), b))
        .collect();
    if !observations.is_empty() && block_map.is_empty() {
        return Err(OedRefusal::new(
            "FCHEM-GYM-PSEUDOREPLICATION",
            "observations supplied with empty replicate_blocks metadata",
            "Declare independent ReplicateBlock entries for every observed specimen lot.",
            None,
        ));
    }
    let mut seen_chan_block: BTreeSet<(usize, &str)> = BTreeSet::new();
    for obs in observations {
        if obs.channel_index >= channels.len() {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("observation channel_index {} out of bounds", obs.channel_index),
                "Reference a declared NoiseChannel.",
                None,
            ));
        }
        let Some(blk) = block_map.get(obs.block_id.as_str()) else {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!("observation references undeclared block_id '{}'", obs.block_id),
                "Register every observation's replicate block in replicate_blocks.",
                None,
            ));
        };
        if !blk.independent {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!(
                    "non-independent replicate block '{}' cannot be scored as i.i.d. without block collapse",
                    obs.block_id
                ),
                "Collapse correlated technical replicates sharing a specimen lot into one independent block before scoring.",
                None,
            ));
        }
        if !seen_chan_block.insert((obs.channel_index, obs.block_id.as_str())) {
            return Err(OedRefusal::new(
                "FCHEM-GYM-PSEUDOREPLICATION",
                format!(
                    "duplicate observation on (channel_index={}, block_id='{}')",
                    obs.channel_index, obs.block_id
                ),
                "Average or collapse repeated readings on the same channel and replicate block before scoring.",
                None,
            ));
        }
    }
    if !rule.bf_threshold.is_finite()
        || rule.bf_threshold <= 1.0
        || !rule.min_ess.is_finite()
        || rule.min_ess <= 0.0
        || !rule.se_sigma_factor.is_finite()
        || rule.se_sigma_factor < 0.0
        || !rule.ppc_sigma_threshold.is_finite()
        || rule.ppc_sigma_threshold <= 0.0
        || !rule.tie_log10_tol.is_finite()
        || rule.tie_log10_tol < 0.0
    {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "invalid StoppingRule parameters",
            "Set bf_threshold > 1, min_ess > 0, se_sigma_factor >= 0, ppc_sigma_threshold > 0.",
            None,
        ));
    }

    let mut seen_ids = BTreeSet::new();
    let mut w_sum = 0.0_f64;
    for m in mechanisms.iter() {
        if m.id.is_empty() || !seen_ids.insert(m.id.as_str()) {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("empty or duplicate mechanism id '{}'", m.id),
                "Give each competing mechanism a unique non-empty id.",
                None,
            ));
        }
        if !m.prior_weight.is_finite() || m.prior_weight <= 0.0 || m.prior_weight >= 1.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "mechanism '{}' prior_weight={} must lie strictly in (0, 1)",
                    m.id, m.prior_weight
                ),
                "Use a strictly interior prior probability simplex.",
                None,
            ));
        }
        w_sum += m.prior_weight;
    }
    if (w_sum - 1.0).abs() > 1.0e-12 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("prior weights sum to {w_sum:.15}, expected 1.0 within 1e-12"),
            "Normalize mechanism prior weights to sum to 1.0.",
            None,
        ));
    }

    // Score each mechanism using a canonical ID-bound seed for exact permutation invariance.
    let mut raw: Vec<(String, f64, EvidenceEstimate, ModelPpcReport)> =
        Vec::with_capacity(mechanisms.len());
    for m in mechanisms.iter_mut() {
        let mech_seed = derive_mechanism_seed(seed, &m.id);
        let ev = estimate_log_evidence(&m.priors, m.method, mech_seed, |theta| {
            let preds = (m.predict)(theta)?;
            dataset_log_likelihood(channels, observations, &preds)
        })?;
        let ppc = compute_model_ppc(
            channels,
            observations,
            &ev.posterior,
            rule.ppc_sigma_threshold,
            &mut m.predict,
        )?;
        raw.push((m.id.clone(), m.prior_weight, ev, ppc));
    }
    // Sort by mechanism ID so every downstream floating-point reduction is order-invariant!
    raw.sort_by(|a, b| a.0.cmp(&b.0));

    let log_unnorm: Vec<f64> = raw
        .iter()
        .map(|(_, pw, ev, _)| pw.ln() + ev.log_z)
        .collect();
    let log_denom = log_sum_exp(&log_unnorm);

    let mut posterior_weights = BTreeMap::new();
    let mut hypotheses = BTreeMap::new();
    for ((id, pw, ev, ppc), &lu) in raw.into_iter().zip(log_unnorm.iter()) {
        let post_w = if log_denom.is_finite() {
            (lu - log_denom).exp()
        } else {
            pw
        };
        posterior_weights.insert(id.clone(), post_w);
        hypotheses.insert(
            id.clone(),
            ScoredHypothesis {
                id,
                prior_weight: pw,
                posterior_weight: post_w,
                evidence: ev,
                ppc,
            },
        );
    }
    // Re-normalize tiny rounding residual so sum == 1.0 to machine precision.
    let p_sum: f64 = posterior_weights.values().sum();
    if p_sum > 0.0 && (p_sum - 1.0).abs() > 0.0 {
        for (id, val) in &mut posterior_weights {
            *val /= p_sum;
            if let Some(h) = hypotheses.get_mut(id) {
                h.posterior_weight = *val;
            }
        }
    }

    let ids: Vec<String> = hypotheses.keys().cloned().collect();
    let mut pairwise_log10_bf = BTreeMap::new();
    for id_i in &ids {
        let zi = hypotheses[id_i].evidence.log_z;
        for id_j in &ids {
            if id_i == id_j {
                continue;
            }
            let zj = hypotheses[id_j].evidence.log_z;
            let l10 = if zi.is_finite() && zj.is_finite() {
                (zi - zj) / LN_10
            } else if zi == zj {
                0.0
            } else if zi > zj {
                f64::INFINITY
            } else {
                f64::NEG_INFINITY
            };
            pairwise_log10_bf.insert(format!("{id_i}__vs__{id_j}"), l10);
        }
    }

    let all_misspecified = !observations.is_empty()
        && hypotheses.values().all(|h| h.ppc.misspecified);
    let mut anomaly_flags = Vec::new();
    if all_misspecified {
        anomaly_flags.push(ALL_MODELS_MISSPECIFIED_FLAG.to_owned());
    }

    let low_ess_models: Vec<String> = hypotheses
        .values()
        .filter(|h| h.evidence.ess.is_nan() || h.evidence.ess < rule.min_ess)
        .map(|h| format!("{} (ESS={:.2} < {:.2})", h.id, h.evidence.ess, rule.min_ess))
        .collect();

    // Rank hypotheses by marginal likelihood `log_z` (tie-break by posterior weight, then ID).
    let mut ranked: Vec<&ScoredHypothesis> = hypotheses.values().collect();
    ranked.sort_by(|a, b| {
        b.evidence
            .log_z
            .total_cmp(&a.evidence.log_z)
            .then_with(|| b.posterior_weight.total_cmp(&a.posterior_weight))
            .then_with(|| a.id.cmp(&b.id))
    });
    let best = ranked[0];
    let second = ranked[1];
    let delta_log_z = best.evidence.log_z - second.evidence.log_z;
    let delta_log10_bf = delta_log_z / LN_10;
    let se_diff = best.evidence.se_log_z.hypot(second.evidence.se_log_z);

    let (claim_class, verdict, leading_model_id, mc_uncertainty_refused, refusal) =
        if !log_denom.is_finite() {
            (
                ClaimClass::Refused,
                Verdict::Refused,
                None,
                false,
                Some(OedRefusal::new(
                    "FCHEM-NUM-NONFINITE",
                    "all candidate mechanisms yielded -inf marginal likelihood",
                    "Verify prior support and noise model sigma bounds against observed data.",
                    None,
                )),
            )
        } else if !low_ess_models.is_empty() {
            (
                ClaimClass::Refused,
                Verdict::Refused,
                None,
                true,
                Some(OedRefusal::new(
                    "FCHEM-GYM-UNOBSERVABLE",
                    format!(
                        "marginal likelihood sampler collapsed below min_ess: {}",
                        low_ess_models.join(", ")
                    ),
                    "Increase n_particles / tempering steps or switch to Gauss-Legendre quadrature for d <= 3.",
                    None,
                )),
            )
        } else if all_misspecified {
            let min_max_z = hypotheses
                .values()
                .map(|h| h.ppc.max_abs_z)
                .fold(f64::INFINITY, f64::min);
            (
                ClaimClass::Refused,
                Verdict::Refused,
                None,
                false,
                Some(OedRefusal::new(
                    "FCHEM-DUR-MECHANISM-CHANGE",
                    format!(
                        "{ALL_MODELS_MISSPECIFIED_FLAG}: every candidate mechanism deviates by > {:.2} sigma (best max|z|={min_max_z:.2})",
                        rule.ppc_sigma_threshold
                    ),
                    "Expand HypothesisSet with a new candidate mechanism or inspect instrument calibration before comparing models.",
                    Some("Run diagnostic control assay probing residual structure outside current HypothesisSet.".to_owned()),
                )),
            )
        } else if se_diff == 0.0 && delta_log10_bf.abs() <= rule.tie_log10_tol {
            (
                ClaimClass::Estimated,
                Verdict::Indeterminate,
                None,
                false,
                None,
            )
        } else if se_diff > 0.0 && delta_log_z.abs() < rule.se_sigma_factor * se_diff {
            (
                ClaimClass::Refused,
                Verdict::Refused,
                None,
                true,
                Some(OedRefusal::new(
                    "FCHEM-GYM-UNOBSERVABLE",
                    format!(
                        "evidence gap |Δ log Z|={:.4e} < {:.1} * SE_diff ({:.4e}) between '{}' and '{}'",
                        delta_log_z.abs(),
                        rule.se_sigma_factor,
                        se_diff,
                        best.id,
                        second.id
                    ),
                    "Increase SMC particles/replicas so Monte Carlo SE shrinks below |Δ log Z| / 3.",
                    None,
                )),
            )
        } else if delta_log_z >= rule.bf_threshold.ln() {
            (
                ClaimClass::Estimated,
                Verdict::Separated,
                Some(best.id.clone()),
                false,
                None,
            )
        } else {
            (
                ClaimClass::Estimated,
                Verdict::Indeterminate,
                Some(best.id.clone()),
                false,
                None,
            )
        };

    Ok(ModelComparisonReceipt {
        claim_class,
        provenance: PROVENANCE_TAG,
        admitted: false,
        grants: Vec::new(),
        writes_to_chemdb: false,
        verdict,
        leading_model_id,
        posterior_weights,
        pairwise_log10_bf,
        hypotheses,
        all_models_misspecified: all_misspecified,
        anomaly_flags,
        mc_uncertainty_refused,
        refusal,
    })
}

fn derive_mechanism_seed(root_seed: u64, mech_id: &str) -> u64 {
    let mut buf = Vec::with_capacity(32 + mech_id.len());
    buf.extend_from_slice(b"fchem.oed.mech-seed.v1\n");
    buf.extend_from_slice(&root_seed.to_le_bytes());
    buf.extend_from_slice(mech_id.as_bytes());
    let digest = fs_blake3::hash_bytes(&buf);
    let bytes = digest.as_bytes();
    u64::from_le_bytes([
        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
    ])
}

// ---------------------------------------------------------------------------
// Exact sequential Bayesian coherence updater (for quadrature-based low-D models)
// ---------------------------------------------------------------------------

/// Stateful low-D Bayesian filter preserving exact parameter posteriors across batches.
#[derive(Clone, Debug)]
pub struct SequentialBayesState {
    pub log_model_weights: BTreeMap<String, f64>,
    pub cumulative_log_z: BTreeMap<String, f64>,
    pub grids: BTreeMap<String, PosteriorGrid>,
}

impl SequentialBayesState {
    pub fn from_priors(
        models: &[(&str, f64, &[ParameterPrior], usize)],
    ) -> Result<Self, OedRefusal> {
        if !(2..=16).contains(&models.len()) {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "SequentialBayesState requires 2..=16 mechanisms",
                "Pass between 2 and 16 candidate mechanisms.",
                None,
            ));
        }
        let mut w_sum = 0.0_f64;
        let mut log_model_weights = BTreeMap::new();
        let mut cumulative_log_z = BTreeMap::new();
        let mut grids = BTreeMap::new();
        for &(id, pw, priors, nodes) in models {
            if !pw.is_finite() || pw <= 0.0 || pw >= 1.0 {
                return Err(OedRefusal::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("mechanism '{id}' prior weight {pw} outside (0, 1)"),
                    "Provide strictly interior prior weights.",
                    None,
                ));
            }
            w_sum += pw;
            let grid = build_prior_quadrature_grid(priors, nodes)?;
            if log_model_weights.insert(id.to_owned(), pw.ln()).is_some() {
                return Err(OedRefusal::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("duplicate mechanism id '{id}'"),
                    "Use unique IDs.",
                    None,
                ));
            }
            cumulative_log_z.insert(id.to_owned(), 0.0);
            grids.insert(id.to_owned(), grid);
        }
        if (w_sum - 1.0).abs() > 1.0e-12 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("prior weights sum to {w_sum:.15}, expected 1.0"),
                "Normalize prior weights.",
                None,
            ));
        }
        Ok(Self {
            log_model_weights,
            cumulative_log_z,
            grids,
        })
    }

    /// Update all model weights and parameter posteriors atomically with one new observation batch.
    pub fn update_batch<F>(&mut self, mut batch_log_lik: F) -> Result<(), OedRefusal>
    where
        F: FnMut(&str, &[f64]) -> Result<f64, OedRefusal>,
    {
        let ids: Vec<String> = self.grids.keys().cloned().collect();
        let mut staged: Vec<(String, f64, PosteriorGrid, f64)> = Vec::with_capacity(ids.len());
        let mut unnorm = Vec::with_capacity(ids.len());
        for id in ids {
            let (inc_lz, new_grid) =
                update_posterior_grid(&self.grids[&id], |theta| batch_log_lik(&id, theta))?;
            let new_lw = self.log_model_weights[&id] + inc_lz;
            unnorm.push(new_lw);
            staged.push((id, inc_lz, new_grid, new_lw));
        }
        let denom = log_sum_exp(&unnorm);
        if !denom.is_finite() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "all candidate mechanisms collapsed to -inf marginal likelihood in update_batch",
                "Verify prior support, noise sigma, and observation validity before updating belief state.",
                None,
            ));
        }
        for (id, inc_lz, new_grid, new_lw) in staged {
            if let Some(cz) = self.cumulative_log_z.get_mut(&id) {
                *cz += inc_lz;
            }
            self.grids.insert(id.clone(), new_grid);
            self.log_model_weights.insert(id, new_lw - denom);
        }
        Ok(())
    }

    /// Return normalized posterior model weights (`Estimated`).
    #[must_use]
    pub fn posterior_weights(&self) -> BTreeMap<String, f64> {
        let mut out: BTreeMap<String, f64> = self
            .log_model_weights
            .iter()
            .map(|(k, &lw)| (k.clone(), lw.exp()))
            .collect();
        let s: f64 = out.values().sum();
        if s > 0.0 {
            for v in out.values_mut() {
                *v /= s;
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// Canonical JSON & `PreAnalysisSeal` BLAKE3 digest (`FW-53.01` parity)
// ---------------------------------------------------------------------------

/// Minimal sorted-key JSON AST for canonical `PreAnalysisSeal` v1 hashing.
#[derive(Clone, Debug, PartialEq)]
pub enum CanonJson {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<CanonJson>),
    Obj(BTreeMap<String, CanonJson>),
}

impl CanonJson {
    /// Serialize as compact sorted-key UTF-8 JSON matching Python `json.dumps(sort_keys=True,
    /// separators=(",", ":"), ensure_ascii=False)`.
    pub fn to_canonical_string(&self) -> Result<String, OedRefusal> {
        let mut out = String::new();
        self.write_canonical(&mut out)?;
        Ok(out)
    }

    fn write_canonical(&self, out: &mut String) -> Result<(), OedRefusal> {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Self::Int(n) => {
                let _ = write!(out, "{n}");
            }
            Self::Float(x) => {
                if !x.is_finite() {
                    return Err(OedRefusal::new(
                        "FCHEM-NUM-NONFINITE",
                        "canonical JSON refuses NaN/Infinity floats",
                        "Supply only finite numbers inside PreAnalysisSeal payloads.",
                        None,
                    ));
                }
                let v = if *x == 0.0 { 0.0 } else { *x };
                out.push_str(&format_python_float(v));
            }
            Self::Str(s) => write_json_string(s, out),
            Self::Arr(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_canonical(out)?;
                }
                out.push(']');
            }
            Self::Obj(map) => {
                out.push('{');
                for (i, (k, v)) in map.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_string(k, out);
                    out.push(':');
                    v.write_canonical(out)?;
                }
                out.push('}');
            }
        }
        Ok(())
    }
}

fn write_json_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// Format a finite `f64` matching Python 3's shortest-representation `json.dumps` float rules:
/// scientific notation with signed >=2-digit exponent for `|x| < 1e-4` (nonzero) or `|x| >= 1e16`,
/// and decimal with trailing `.0` when integer-valued.
fn format_python_float(v: f64) -> String {
    if v == 0.0 {
        return "0.0".to_owned();
    }
    let av = v.abs();
    if !(1.0e-4..1.0e16).contains(&av) {
        let s = format!("{v:e}");
        if let Some((mant, exp_str)) = s.split_once('e')
            && let Ok(exp) = exp_str.parse::<i32>()
        {
            return if exp < 0 {
                format!("{mant}e-{:02}", -exp)
            } else {
                format!("{mant}e+{exp:02}")
            };
        }
        return s;
    }
    let s = format!("{v}");
    if !s.contains('.') && !s.contains('e') && !s.contains('E') {
        format!("{s}.0")
    } else {
        s
    }
}

/// Compute canonical `PreAnalysisSeal` BLAKE3 ID (`b3:<64 lowercase hex>`) over the exact 8
/// required keys with domain separator `org.franken-chemistry.oed.pre-analysis-seal.v1\n`.
pub fn compute_pre_analysis_seal_id(
    seal_fields: &BTreeMap<String, CanonJson>,
) -> Result<String, OedRefusal> {
    let mut payload = BTreeMap::new();
    for key in SEAL_REQUIRED_KEYS {
        let val = seal_fields.get(key).ok_or_else(|| {
            OedRefusal::new(
                "FCHEM-GYM-NO-PREANALYSIS",
                format!("PreAnalysisSeal missing required field '{key}'"),
                "Supply all 8 canonical PreAnalysisSeal fields before outcome ingestion.",
                None,
            )
        })?;
        payload.insert(key.to_owned(), val.clone());
    }
    // Check null_baselines contains both NULL-0 and NULL-1 per FW-53.01.
    let has_nulls = match payload.get("null_baselines") {
        Some(CanonJson::Arr(items)) => {
            let has_0 = items.iter().any(|x| matches!(x, CanonJson::Str(s) if s == "NULL-0"));
            let has_1 = items.iter().any(|x| matches!(x, CanonJson::Str(s) if s == "NULL-1"));
            has_0 && has_1
        }
        _ => false,
    };
    if !has_nulls {
        return Err(OedRefusal::new(
            "FCHEM-GYM-NULL-MISSING",
            "PreAnalysisSeal.null_baselines must declare both 'NULL-0' and 'NULL-1'",
            "Include NULL-0 (uniform random) and NULL-1 (fixed/OFAT) baselines on identical seed and cost.",
            None,
        ));
    }
    let canon = CanonJson::Obj(payload).to_canonical_string()?;
    let mut buf = Vec::with_capacity(SEAL_DOMAIN_V1.len() + 1 + canon.len());
    buf.extend_from_slice(SEAL_DOMAIN_V1.as_bytes());
    buf.push(b'\n');
    buf.extend_from_slice(canon.as_bytes());
    Ok(format!("b3:{}", fs_blake3::hash_bytes(&buf).to_hex()))
}

/// Parse an RFC-3339 UTC/offset timestamp (`YYYY-MM-DDTHH:MM:SS[.frac](Z|+HH:MM|-HH:MM)`) into
/// integer nanoseconds since Unix epoch for strict post-seal ordering checks.
pub fn parse_rfc3339_epoch_ns(ts: &str) -> Result<i128, OedRefusal> {
    let bad = || {
        OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid RFC-3339 timestamp '{ts}'"),
            "Use ISO-8601/RFC-3339 with explicit Z or ±HH:MM offset, e.g. 2026-12-06T20:00:00+00:00.",
            None,
        )
    };
    if !ts.is_ascii() {
        return Err(bad());
    }
    let b = ts.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || (b[10] != b'T' && b[10] != b't')
        || b[13] != b':' || b[16] != b':'
    {
        return Err(bad());
    }
    let parse_digits_u32 = |s: &str| -> Result<u32, OedRefusal> {
        if !s.bytes().all(|c| c.is_ascii_digit()) {
            return Err(bad());
        }
        s.parse().map_err(|_| bad())
    };
    let year = i64::from(parse_digits_u32(&ts[0..4])?);
    let month = parse_digits_u32(&ts[5..7])?;
    let day = parse_digits_u32(&ts[8..10])?;
    let hour = parse_digits_u32(&ts[11..13])?;
    let min = parse_digits_u32(&ts[14..16])?;
    let sec = parse_digits_u32(&ts[17..19])?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || min > 59 || sec > 59 {
        return Err(bad());
    }
    let max_day = days_in_month(year, month);
    if day > max_day {
        return Err(bad());
    }
    let mut rest = &ts[19..];
    let mut nanos: i128 = 0;
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits_len = after_dot
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        if digits_len == 0 {
            return Err(bad());
        }
        let frac = &after_dot[..digits_len];
        let mut scale: i128 = 100_000_000;
        for ch in frac.bytes().take(9) {
            nanos += i128::from(ch - b'0') * scale;
            scale /= 10;
        }
        rest = &after_dot[digits_len..];
    }
    let offset_s: i64 = if rest == "Z" || rest == "z" {
        0
    } else if rest.len() == 6 && (rest.starts_with('+') || rest.starts_with('-')) {
        let sign = if rest.starts_with('+') { 1i64 } else { -1i64 };
        if rest.as_bytes()[3] != b':' {
            return Err(bad());
        }
        let oh = i64::from(parse_digits_u32(&rest[1..3])?);
        let om = i64::from(parse_digits_u32(&rest[4..6])?);
        if oh > 23 || om > 59 {
            return Err(bad());
        }
        sign * (oh * 3600 + om * 60)
    } else {
        return Err(bad());
    };
    let days = days_from_civil(year, month, day);
    let total_s = days * 86_400 + i64::from(hour) * 3600 + i64::from(min) * 60 + i64::from(sec) - offset_s;
    Ok(i128::from(total_s) * 1_000_000_000 + nanos)
}

fn is_leap_year(y: i64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Howard Hinnant's proleptic Gregorian days-since-1970-01-01 formula.
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = i64::from(m) + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Enforce that `observed_at` is strictly later than `sealed_at` AND seal IDs match
/// (`FCHEM-GYM-PRESEAL-INGEST` / `FCHEM-GYM-NO-PREANALYSIS`).
pub fn verify_post_seal_ingest(
    expected_seal_id: &str,
    supplied_seal_id: &str,
    sealed_at: &str,
    observed_at: &str,
) -> Result<(), OedRefusal> {
    if expected_seal_id != supplied_seal_id {
        return Err(OedRefusal::new(
            "FCHEM-GYM-NO-PREANALYSIS",
            format!("seal_id mismatch: expected '{expected_seal_id}', got '{supplied_seal_id}'"),
            "Reference the exact PreAnalysisSeal minted prior to outcome collection.",
            None,
        ));
    }
    let t_seal = parse_rfc3339_epoch_ns(sealed_at)?;
    let t_obs = parse_rfc3339_epoch_ns(observed_at)?;
    if t_obs <= t_seal {
        return Err(OedRefusal::new(
            "FCHEM-GYM-PRESEAL-INGEST",
            format!("observed_at '{observed_at}' predates or equals sealed_at '{sealed_at}'"),
            "Mint a PreAnalysisSeal strictly before ingesting experimental outcomes.",
            None,
        ));
    }
    Ok(())
}
