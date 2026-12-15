//! Expected Information Gain (`EIG` / Jensen–Shannon / BALD) + `fs-voi` / `fs-bo` optimal
//! experiment selector with mandatory `NULL-0` (random) and `NULL-1` (midpoint/OFAT) baselines
//! (`FW-53.03`; plan §12.5, §25.5, §28A `GOAL-45`, `BET-13`, `G-GYM-08`).
//!
//! Key mathematical & epistemic properties:
//! - Reports exact `eig_nats` AND `eig_bits = eig_nats / ln(2)` verifying
//!   `|eig_bits * ln(2) - eig_nats| <= 1e-14 * (1 + eig_nats)`.
//! - Scalar (`p = 1`) Gaussian designs use exact Golub–Welsch probabilists' Gauss–Hermite mixture
//!   quadrature, and below-LOQ left-censored Gaussian designs combine exact discrete censored KL
//!   mass with smooth composite Gauss–Legendre above-LOQ integration (`0 <= EIG <= H(prior)`).
//! - Multi-observable (`p >= 2`) designs use a fixed **Common Random Numbers (CRN)** shifted
//!   Halton normal QMC bank with Rao–Blackwellized `KL(P(M|y) || P(M))` (`>= 0` pointwise).
//! - Continuous optimization via `fs_bo::minimize` (`Matern::FiveHalves`) holds the CRN bank
//!   fixed so the GP observes a smooth deterministic surface.
//! - Every selector requires both `NULL-0` and `NULL-1` (`FCHEM-GYM-NULL-MISSING` if omitted),
//!   forbids cost-as-acceptance (`FCHEM-GYM-COST-AS-ACCEPTANCE`), refuses overlapping spaces
//!   (`FCHEM-GYM-UNOBSERVABLE`), refuses noise-buried spaces (`FCHEM-DUR-UNPOWERED-DETECTOR`),
//!   and tags all outputs `Estimated` with gated advisory status pending `G-GYM-08`.

use std::f64::consts::{LN_2, PI};

use fs_bo::{BoConfig, Matern, minimize as bo_minimize, phi_inv};
use fs_voi::finite::{FiniteDecision, FiniteEvsi, FiniteTest, evsi as finite_evsi};

use crate::{
    ClaimClass, OedRefusal, PROVENANCE_TAG, SplitMix64, gauss_legendre_nodes_weights,
    log_normal_cdf, log_sum_exp,
};

/// Advisory VOI status emitted prior to `G-GYM-08` promotion in `fchem-gym`.
pub const VOI_GATE_ADVISORY: &str = "GATED_ADVISORY_PRE_G_GYM_08";

const HALF_LOG_2PI: f64 = 0.918_938_533_204_672_7;

const PRIMES: [u64; 16] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53,
];

/// Enforce `G-GYM-08` qualification before unqualified production VOI dispatch.
pub fn require_production_voi_qualification(g_gym_08_passed: bool) -> Result<(), OedRefusal> {
    if g_gym_08_passed {
        Ok(())
    } else {
        Err(OedRefusal::new(
            "FCHEM-GYM-VOI-GATED",
            "VOI selector carries advisory status only until G-GYM-08 passes in fchem-gym",
            "Complete BET-13 / G-GYM-08 validation beating NULL-0 and NULL-1 before production dispatch.",
            None,
        ))
    }
}

/// Deterministic `n`-point probabilists' Gauss–Hermite nodes and weights for `Z ~ N(0, 1)`,
/// satisfying `sum_i w_i * f(z_i) ≈ E[f(Z)]` with `sum_i w_i == 1.0` to `~1e-15`.
///
/// Computed via Golub–Welsch symmetric Jacobi tridiagonal eigendecomposition (`J[k, k+1] = sqrt(k+1)`).
pub fn probabilists_gauss_hermite(n: usize) -> Result<(Vec<f64>, Vec<f64>), OedRefusal> {
    if n == 0 || n > 64 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("Gauss-Hermite order n={n} must lie in 1..=64"),
            "Select an order between 4 and 48.",
            None,
        ));
    }
    if n == 1 {
        return Ok((vec![0.0], vec![1.0]));
    }
    let mut a = vec![0.0_f64; n * n];
    for k in 0..(n - 1) {
        let off = ((k + 1) as f64).sqrt();
        a[k * n + (k + 1)] = off;
        a[(k + 1) * n + k] = off;
    }
    let mut v = vec![0.0_f64; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    let max_sweeps = 64 * n * n;
    for _ in 0..max_sweeps {
        let mut p = 0usize;
        let mut q = 1usize;
        let mut max_off = 0.0_f64;
        for i in 0..n {
            for j in (i + 1)..n {
                let val = a[i * n + j].abs();
                if val > max_off {
                    max_off = val;
                    p = i;
                    q = j;
                }
            }
        }
        if max_off <= 1.0e-15 {
            break;
        }
        let app = a[p * n + p];
        let aqq = a[q * n + q];
        let apq = a[p * n + q];
        let tau = (aqq - app) / (2.0 * apq);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;
        for k in 0..n {
            if k != p && k != q {
                let akp = a[k * n + p];
                let akq = a[k * n + q];
                let nkp = c * akp - s * akq;
                let nkq = s * akp + c * akq;
                a[k * n + p] = nkp;
                a[p * n + k] = nkp;
                a[k * n + q] = nkq;
                a[q * n + k] = nkq;
            }
        }
        a[p * n + p] = app - t * apq;
        a[q * n + q] = aqq + t * apq;
        a[p * n + q] = 0.0;
        a[q * n + p] = 0.0;
        for k in 0..n {
            let vkp = v[k * n + p];
            let vkq = v[k * n + q];
            v[k * n + p] = c * vkp - s * vkq;
            v[k * n + q] = s * vkp + c * vkq;
        }
    }
    let mut pairs: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let v0 = v[i];
            (a[i * n + i], v0 * v0)
        })
        .collect();
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    let w_sum: f64 = pairs.iter().map(|p| p.1).sum();
    let nodes = pairs.iter().map(|p| p.0).collect();
    let weights = pairs.iter().map(|p| p.1 / w_sum).collect();
    Ok((nodes, weights))
}

fn radical_inverse(mut index: u64, base: u64) -> f64 {
    let mut f = 1.0_f64;
    let mut r = 0.0_f64;
    let bf = base as f64;
    while index > 0 {
        f /= bf;
        r += f * ((index % base) as f64);
        index /= base;
    }
    r
}

/// Fixed **Common Random Numbers (CRN)** standard-normal QMC draw bank.
///
/// Reusing the exact same bank across candidate designs `d` keeps `EIG(d)` smooth for `fs-bo`
/// and ensures exact Blackwell noise monotonicity when comparing `sigma` vs `sigma / 2`.
#[derive(Clone, Debug)]
pub struct CrnQmcBank {
    pub seed: u64,
    pub obs_dim: usize,
    /// `n_samples` standard-normal vectors of length `obs_dim` (flattened row-major, antithetic).
    pub z_draws: Vec<f64>,
    pub n_samples: usize,
    /// Precomputed 1-D probabilists' Gauss–Hermite nodes and weights for exact scalar EIG.
    pub gh_nodes: Vec<f64>,
    pub gh_weights: Vec<f64>,
    pub gh_log_weights: Vec<f64>,
}

impl CrnQmcBank {
    /// Construct a deterministic shifted-Halton antithetic standard-normal bank + Gauss–Hermite rule.
    pub fn new(
        seed: u64,
        obs_dim: usize,
        n_qmc_pairs: usize,
        gh_order: usize,
    ) -> Result<Self, OedRefusal> {
        if obs_dim == 0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "obs_dim must be >= 1",
                "Specify at least one observable channel.",
                None,
            ));
        }
        if n_qmc_pairs == 0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "n_qmc_pairs must be >= 1",
                "Supply at least one antithetic QMC sample pair.",
                None,
            ));
        }
        let (gh_nodes, gh_weights) = probabilists_gauss_hermite(gh_order)?;
        let gh_log_weights: Vec<f64> = gh_weights.iter().map(|&w| w.ln()).collect();

        let mut rng = SplitMix64::new(seed ^ 0x51A7_E16C_2026_5303);
        let shifts: Vec<f64> = (0..obs_dim).map(|_| rng.next_open01()).collect();
        let n_samples = 2 * n_qmc_pairs;
        let mut z_draws = Vec::with_capacity(n_samples * obs_dim);
        for m in 0..n_qmc_pairs {
            let mut row = Vec::with_capacity(obs_dim);
            for (d, &shift) in shifts.iter().enumerate() {
                let u = if d < PRIMES.len() {
                    let raw = (radical_inverse((m + 1) as u64, PRIMES[d]) + shift).fract();
                    raw.clamp(1.0e-12, 1.0 - 1.0e-12)
                } else {
                    rng.next_open01().clamp(1.0e-12, 1.0 - 1.0e-12)
                };
                row.push(phi_inv(u));
            }
            z_draws.extend_from_slice(&row);
            for &zv in &row {
                z_draws.push(-zv);
            }
        }
        Ok(Self {
            seed,
            obs_dim,
            z_draws,
            n_samples,
            gh_nodes,
            gh_weights,
            gh_log_weights,
        })
    }
}

/// Forward predictor callback mapping `(theta, design_coords) -> predicted_mean_vector`.
pub type DesignPredictor<'a> = Box<dyn Fn(&[f64], &[f64]) -> Result<Vec<f64>, OedRefusal> + 'a>;

/// Competing physical mechanism with a fixed normalized parameter prior/posterior particle bank.
pub struct DesignMechanism<'a> {
    pub id: String,
    /// Prior (or current) model probability `P(M_k)` (> 0; normalized across the set).
    pub prior_weight: f64,
    /// Discrete parameter quadrature/QMC points `theta_{k,l}`.
    pub theta_points: Vec<Vec<f64>>,
    /// Normalized log-weights `ln w_{k,l}` (`sum_l w_{k,l} == 1`).
    pub theta_log_weights: Vec<f64>,
    /// Deterministic forward model predicting `mu(theta, design)`.
    pub predict: DesignPredictor<'a>,
}

impl<'a> DesignMechanism<'a> {
    /// Convenience constructor for a zero-nuisance-parameter (point-mass) mechanism.
    pub fn point_mass<F>(id: impl Into<String>, prior_weight: f64, f: F) -> Self
    where
        F: Fn(&[f64]) -> Result<Vec<f64>, OedRefusal> + 'a,
    {
        Self {
            id: id.into(),
            prior_weight,
            theta_points: vec![Vec::new()],
            theta_log_weights: vec![0.0],
            predict: Box::new(move |_, d| f(d)),
        }
    }

    /// Build from an existing [`crate::PosteriorGrid`] (e.g. from `FW-53.02` quadrature or SMC).
    pub fn from_grid<F>(
        id: impl Into<String>,
        prior_weight: f64,
        grid: crate::PosteriorGrid,
        f: F,
    ) -> Result<Self, OedRefusal>
    where
        F: Fn(&[f64], &[f64]) -> Result<Vec<f64>, OedRefusal> + 'a,
    {
        if grid.points.is_empty() || grid.points.len() != grid.log_weights.len() {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                "DesignMechanism requires non-empty matching parameter points and log_weights",
                "Construct PosteriorGrid via build_prior_quadrature_grid or estimate_log_evidence.",
                None,
            ));
        }
        let norm = log_sum_exp(&grid.log_weights);
        if !norm.is_finite() {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                "non-finite log_weights sum in DesignMechanism",
                "Ensure at least one parameter point has finite weight.",
                None,
            ));
        }
        let lw = grid.log_weights.into_iter().map(|w| w - norm).collect();
        Ok(Self {
            id: id.into(),
            prior_weight,
            theta_points: grid.points,
            theta_log_weights: lw,
            predict: Box::new(f),
        })
    }
}

/// Optional downstream action × hypothesis payoff table evaluated via `fs_voi::finite::evsi`.
#[derive(Clone, Debug)]
pub struct DecisionPayoffMatrix {
    pub action_labels: Vec<String>,
    /// Utility rows indexed `[action][hypothesis]` (in matching cost units; supply `-loss` for loss).
    pub payoff_rows: Vec<Vec<f64>>,
    /// Number of discrete outcome bins (`8..=128`, clamped to `fs_voi::finite::MAX_AXIS = 256`).
    pub n_outcome_bins: usize,
}

/// Mandatory `NULL-0` (random) & `NULL-1` (midpoint/OFAT) baseline configuration (`BET-13`).
#[derive(Clone, Copy, Debug)]
pub struct NullBaselineConfig {
    pub enable_null0_random: bool,
    pub enable_null1_heuristic: bool,
    /// Number of seeded random draws averaged for `NULL-0` expectation (`>= 1`).
    pub null0_trials: usize,
    /// Optional total cost ceiling, per protocol or for the whole requested batch.
    pub cost_budget: Option<f64>,
    /// Must remain `false` — costs inform search/scheduling ONLY, never hypothesis acceptance.
    pub allow_cost_acceptance: bool,
    /// Must remain `false` — baselines must never receive privileged true-model/outcome info.
    pub privileged_outcome_leak: bool,
}

impl Default for NullBaselineConfig {
    fn default() -> Self {
        Self {
            enable_null0_random: true,
            enable_null1_heuristic: true,
            null0_trials: 64,
            cost_budget: None,
            allow_cost_acceptance: false,
            privileged_outcome_leak: false,
        }
    }
}

/// Thresholds distinguishing observable separation, overlapping models, and noise-buried detectors.
#[derive(Clone, Copy, Debug)]
pub struct ObservabilityThresholds {
    /// Minimum required `EIG` in bits (default `0.05` bits per `FW-53.03`).
    pub min_eig_bits: f64,
    /// Tolerance for mean separation at evaluated designs. Equal means alone
    /// cannot establish identical predictive distributions.
    pub zero_signal_eps: f64,
}

impl Default for ObservabilityThresholds {
    fn default() -> Self {
        Self {
            min_eig_bits: 0.05,
            zero_signal_eps: 1.0e-10,
        }
    }
}

/// Expected Information Gain evaluation at one protocol `d`.
#[derive(Clone, Debug)]
pub struct EigEvaluation {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub voi_gate_status: &'static str,
    pub eig_nats: f64,
    pub eig_bits: f64,
    pub prior_entropy_nats: f64,
    pub prior_entropy_bits: f64,
    pub max_mean_separation: f64,
    pub max_snr: f64,
    pub estimator_kind: &'static str,
}

/// One candidate protocol in a discrete experiment design pool.
#[derive(Clone, Debug)]
pub struct DiscreteCandidate {
    pub id: String,
    pub design: Vec<f64>,
    pub cost: f64,
    /// Per-observable Gaussian noise standard deviation `sigma > 0`.
    pub obs_sigma: Vec<f64>,
    /// Optional per-observable lower limit of quantification (used in scalar `p = 1` mode).
    pub loq: Option<f64>,
}

/// Scored candidate protocol inside [`DiscreteSelectionReport`].
#[derive(Clone, Debug)]
pub struct ScoredCandidate {
    pub id: String,
    pub design: Vec<f64>,
    pub cost: f64,
    pub eig: EigEvaluation,
    pub eig_bits_per_cost: f64,
    pub eig_nats_per_cost: f64,
    pub pareto_optimal: bool,
    pub finite_evsi: Option<FiniteEvsi>,
}

/// Summary of a mandatory null baseline (`NULL-0` or `NULL-1`).
#[derive(Clone, Debug)]
pub struct BaselineSummary {
    pub kind: &'static str,
    pub selected_ids: Vec<String>,
    pub selected_design: Option<Vec<f64>>,
    pub total_cost: f64,
    pub eig_bits: f64,
    pub eig_nats: f64,
    pub eig_bits_per_cost: f64,
    pub trials: usize,
    pub saw_privileged_outcomes: bool,
}

/// Output of discrete pool experiment ranking (`select_discrete_experiment`).
#[derive(Clone, Debug)]
pub struct DiscreteSelectionReport {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub voi_gate_status: &'static str,
    pub seed: u64,
    pub ranked: Vec<ScoredCandidate>,
    pub best_id: String,
    pub best_eig_bits: f64,
    pub best_eig_bits_per_cost: f64,
    pub null0_random: BaselineSummary,
    pub null1_heuristic: BaselineSummary,
    pub gain_over_null0_bits: f64,
    pub gain_over_null1_bits: f64,
}

/// Output of continuous `fs-bo` experiment design search (`select_continuous_experiment_bo`).
#[derive(Clone, Debug)]
pub struct ContinuousSelectionReport {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub voi_gate_status: &'static str,
    pub seed: u64,
    pub best_design: Vec<f64>,
    pub best_cost: f64,
    pub best_eig: EigEvaluation,
    pub best_eig_bits_per_cost: f64,
    pub n_bo_evals: usize,
    pub bo_best_trace_bits_per_cost: Vec<f64>,
    pub null0_random: BaselineSummary,
    pub null1_ofat: BaselineSummary,
}

/// One step of a greedy submodular fantasized `q`-batch selection.
#[derive(Clone, Debug)]
pub struct BatchStep {
    pub step: usize,
    pub candidate_id: String,
    pub cost: f64,
    pub marginal_eig_nats: f64,
    pub marginal_eig_bits: f64,
    pub marginal_bits_per_cost: f64,
    pub cumulative_eig_bits: f64,
}

/// Output of greedy conditional `q`-batch selection (`select_greedy_batch`).
#[derive(Clone, Debug)]
pub struct BatchSelectionReport {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub voi_gate_status: &'static str,
    pub seed: u64,
    pub batch_size: usize,
    pub steps: Vec<BatchStep>,
    pub total_cost: f64,
    pub cumulative_eig_nats: f64,
    pub cumulative_eig_bits: f64,
    pub null0_random_batch: BaselineSummary,
    pub null1_heuristic_batch: BaselineSummary,
}

fn validate_baselines(
    cfg: Option<&NullBaselineConfig>,
    thresholds: ObservabilityThresholds,
) -> Result<NullBaselineConfig, OedRefusal> {
    let Some(&c) = cfg else {
        return Err(OedRefusal::new(
            "FCHEM-GYM-NULL-MISSING",
            "mandatory NULL-0 (random) and NULL-1 (heuristic) baseline configuration omitted",
            "Provide NullBaselineConfig with both enable_null0_random=true and enable_null1_heuristic=true (BET-13).",
            None,
        ));
    };
    if !c.enable_null0_random || !c.enable_null1_heuristic {
        return Err(OedRefusal::new(
            "FCHEM-GYM-NULL-MISSING",
            format!(
                "mandatory null baseline disabled (null0={}, null1={})",
                c.enable_null0_random, c.enable_null1_heuristic
            ),
            "Enable both NULL-0 and NULL-1 baselines on every OED run.",
            None,
        ));
    }
    if c.allow_cost_acceptance {
        return Err(OedRefusal::new(
            "FCHEM-GYM-COST-AS-ACCEPTANCE",
            "protocol cost cannot be used to accept or reject hypotheses",
            "Set allow_cost_acceptance=false; costs inform search/scheduling ONLY.",
            None,
        ));
    }
    if c.privileged_outcome_leak {
        return Err(OedRefusal::new(
            "FCHEM-GYM-BASELINE-INPUT-LEAK",
            "null baselines may not access privileged outcome or ground-truth model labels",
            "Strip outcome/label fields from baseline inputs.",
            None,
        ));
    }
    if [thresholds.min_eig_bits, thresholds.zero_signal_eps]
        .into_iter()
        .chain(c.cost_budget)
        .any(|value| !value.is_finite() || value < 0.0)
    {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "invalid observability threshold or cost ceiling",
            "Supply finite nonnegative EIG and separation thresholds and a finite nonnegative budget, or omit the budget.",
            None,
        ));
    }
    if c.null0_trials == 0 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "null0_trials must be >= 1",
            "Set null0_trials >= 1 (e.g. 64).",
            None,
        ));
    }
    Ok(c)
}

fn normalized_model_priors(models: &[DesignMechanism<'_>]) -> Result<(Vec<f64>, Vec<f64>, f64), OedRefusal> {
    if models.len() < 2 {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("mechanism discrimination requires >= 2 models, got {}", models.len()),
            "Supply at least two competing mechanisms.",
            None,
        ));
    }
    let mut sum = 0.0_f64;
    for m in models {
        if !m.prior_weight.is_finite() || m.prior_weight <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("model '{}' prior_weight={} must be finite > 0", m.id, m.prior_weight),
                "Supply strictly positive prior weights.",
                None,
            ));
        }
        if m.theta_points.is_empty() || m.theta_points.len() != m.theta_log_weights.len() {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "model '{}' requires non-empty theta_points matching theta_log_weights ({} vs {})",
                    m.id,
                    m.theta_points.len(),
                    m.theta_log_weights.len()
                ),
                "Construct DesignMechanism via from_grid or point_mass.",
                None,
            ));
        }
        if m.theta_log_weights.iter().any(|w| w.is_nan() || *w == f64::INFINITY) {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                format!("model '{}' theta_log_weights contain NaN or +inf", m.id),
                "Provide valid normalized log quadrature weights.",
                None,
            ));
        }
        let lse = log_sum_exp(&m.theta_log_weights);
        if !lse.is_finite() || lse.abs() > 1.0e-4 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("model '{}' theta_log_weights not normalized (log_sum_exp={lse:.6e})", m.id),
                "Normalize theta_log_weights so log_sum_exp == 0.0.",
                None,
            ));
        }
        sum += m.prior_weight;
    }
    let mut pi = Vec::with_capacity(models.len());
    let mut log_pi = Vec::with_capacity(models.len());
    let mut h_prior = 0.0_f64;
    for m in models {
        let p = m.prior_weight / sum;
        let lp = p.ln();
        pi.push(p);
        log_pi.push(lp);
        h_prior -= p * lp;
    }
    Ok((pi, log_pi, h_prior))
}

fn eval_model_predictions(
    models: &[DesignMechanism<'_>],
    design: &[f64],
    obs_dim: usize,
) -> Result<Vec<Vec<Vec<f64>>>, OedRefusal> {
    let mut preds = Vec::with_capacity(models.len());
    for m in models {
        let mut mp = Vec::with_capacity(m.theta_points.len());
        for th in &m.theta_points {
            let mu = (m.predict)(th, design)?;
            if mu.len() != obs_dim {
                return Err(OedRefusal::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!(
                        "model '{}' predicted {} channels, expected {obs_dim}",
                        m.id,
                        mu.len()
                    ),
                    "Match predictor output dimension to obs_sigma length.",
                    None,
                ));
            }
            if mu.iter().any(|v| !v.is_finite()) {
                return Err(OedRefusal::new(
                    "FCHEM-NUM-NONFINITE",
                    format!("model '{}' returned non-finite prediction at design {design:?}", m.id),
                    "Guard forward models against NaN/Inf across the design box.",
                    None,
                ));
            }
            mp.push(mu);
        }
        preds.push(mp);
    }
    Ok(preds)
}

fn gaussian_log_pdf_vec(y: &[f64], mu: &[f64], sigma: &[f64]) -> f64 {
    let mut acc = 0.0_f64;
    for ((&yi, &mi), &si) in y.iter().zip(mu.iter()).zip(sigma.iter()) {
        let z = (yi - mi) / si;
        acc += -0.5 * z * z - si.ln() - HALF_LOG_2PI;
    }
    acc
}

fn mean_separation_and_snr(
    models: &[DesignMechanism<'_>],
    preds: &[Vec<Vec<f64>>],
    obs_sigma: &[f64],
) -> (f64, f64) {
    let p = obs_sigma.len();
    let k_cnt = models.len();
    // Compute prior-predictive mean per model, plus pointwise spread across all pairs.
    let mut model_means = vec![vec![0.0_f64; p]; k_cnt];
    for (k, m) in models.iter().enumerate() {
        for (mu, &lw) in preds[k].iter().zip(m.theta_log_weights.iter()) {
            let w = lw.exp();
            for c in 0..p {
                model_means[k][c] += w * mu[c];
            }
        }
    }
    let mut max_sep = 0.0_f64;
    let mut max_snr = 0.0_f64;
    for i in 0..k_cnt {
        for j in (i + 1)..k_cnt {
            for c in 0..p {
                let d = (model_means[i][c] - model_means[j][c]).abs();
                max_sep = max_sep.max(d);
                max_snr = max_snr.max(d / obs_sigma[c]);
            }
            // Also detect variance-only separation when means coincide (same mean, different spread).
            for c in 0..p {
                let mut vi = 0.0_f64;
                let mut vj = 0.0_f64;
                for (mu, &lw) in preds[i].iter().zip(models[i].theta_log_weights.iter()) {
                    let df = mu[c] - model_means[i][c];
                    vi += lw.exp() * df * df;
                }
                for (mu, &lw) in preds[j].iter().zip(models[j].theta_log_weights.iter()) {
                    let df = mu[c] - model_means[j][c];
                    vj += lw.exp() * df * df;
                }
                let sd_diff = (vi.sqrt() - vj.sqrt()).abs();
                max_sep = max_sep.max(sd_diff);
                max_snr = max_snr.max(sd_diff / obs_sigma[c]);
            }
        }
    }
    (max_sep, max_snr)
}

struct BeliefView<'a> {
    pi: &'a [f64],
    log_pi: &'a [f64],
    h_prior: f64,
    theta_lw: &'a [Vec<f64>],
}

/// Core EIG computation from pre-evaluated predictions and arbitrary belief weights
/// (shared by single-step and `q`-batch fantasy selection).
fn compute_eig_from_preds(
    belief: &BeliefView<'_>,
    preds: &[Vec<Vec<f64>>],
    obs_sigma: &[f64],
    loq: Option<f64>,
    bank: &CrnQmcBank,
) -> Result<(f64, &'static str), OedRefusal> {
    let pi = belief.pi;
    let log_pi = belief.log_pi;
    let h_prior = belief.h_prior;
    let theta_lw = belief.theta_lw;
    let k_cnt = pi.len();
    let p_dim = obs_sigma.len();
    if p_dim == 0 || obs_sigma.iter().any(|s| !s.is_finite() || *s <= 0.0) {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("obs_sigma must be non-empty with finite positive entries, got {obs_sigma:?}"),
            "Specify strictly positive measurement noise standard deviations.",
            None,
        ));
    }
    if let Some(loq_v) = loq
        && !loq_v.is_finite()
    {
        return Err(OedRefusal::new(
            "FCHEM-NUM-NONFINITE",
            format!("loq={loq_v} must be finite when supplied"),
            "Provide a finite detection limit or None.",
            None,
        ));
    }
    // Exact pointwise upper bound of Rao-Blackwellized KL(P(M|y) || pi) is -ln(min_j pi_j).
    let max_kl = -log_pi.iter().copied().fold(0.0_f64, f64::min);

    if p_dim == 1 {
        let sigma = obs_sigma[0];
        let inv_s = 1.0 / sigma;
        let log_c = -sigma.ln() - HALF_LOG_2PI;
        let log_qk = |y: f64, k: usize| -> f64 {
            let mut terms = Vec::with_capacity(preds[k].len());
            for (mu, &lw) in preds[k].iter().zip(theta_lw[k].iter()) {
                let z = (y - mu[0]) * inv_s;
                terms.push(lw - 0.5 * z * z + log_c);
            }
            log_sum_exp(&terms)
        };

        let mut eig_nats = 0.0_f64;
        if let Some(loq_v) = loq {
            // Exact below-LOQ discrete point mass (Rao-Blackwellized non-negative KL form).
            let mut log_mix_terms = Vec::with_capacity(k_cnt);
            for k in 0..k_cnt {
                let mut terms = Vec::with_capacity(preds[k].len());
                for (mu, &lw) in preds[k].iter().zip(theta_lw[k].iter()) {
                    terms.push(lw + log_normal_cdf((loq_v - mu[0]) * inv_s));
                }
                log_mix_terms.push(log_pi[k] + log_sum_exp(&terms));
            }
            let log_p_cens_mix = log_sum_exp(&log_mix_terms);
            if log_p_cens_mix.is_finite() {
                let p_cens_mix = log_p_cens_mix.exp();
                let mut kl_cens = 0.0_f64;
                for j in 0..k_cnt {
                    let lp_post = log_mix_terms[j] - log_p_cens_mix;
                    if lp_post > -740.0 {
                        let p_post = lp_post.exp();
                        kl_cens += p_post * (lp_post - log_pi[j]);
                    }
                }
                eig_nats += p_cens_mix * kl_cens.max(0.0);
            }

            // Smooth above-LOQ integral: integral_{loq_v}^{infty} p_mix(y) * KL(P(M|y) || pi) dy
            // via composite Gauss-Legendre over merged active support intervals [max(loq, mu-10s), mu+10s].
            // Eliminates the discontinuous masked-GH staircase, guarantees EIG >= 0 and strict DPI.
            let mut intervals: Vec<(f64, f64)> = Vec::new();
            for mp in preds {
                for mu in mp {
                    let hi = mu[0] + 10.0 * sigma;
                    if hi > loq_v {
                        let lo = (mu[0] - 10.0 * sigma).max(loq_v);
                        intervals.push((lo, hi));
                    }
                }
            }
            if !intervals.is_empty() {
                intervals.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)));
                let mut merged: Vec<(f64, f64)> = Vec::with_capacity(intervals.len());
                for (lo, hi) in intervals {
                    if let Some(last) = merged.last_mut()
                        && lo <= last.1
                    {
                        last.1 = last.1.max(hi);
                    } else {
                        merged.push((lo, hi));
                    }
                }
                let (gl_x, gl_w) = gauss_legendre_nodes_weights(32)?;
                let mut log_joint_buf = vec![0.0_f64; k_cnt];
                let max_panel = 6.0 * sigma;
                for (lo, hi) in merged {
                    let span = hi - lo;
                    if span <= 0.0 {
                        continue;
                    }
                    let n_panels = ((span / max_panel).ceil() as usize).clamp(1, 64);
                    let panel_w = span / (n_panels as f64);
                    let half = 0.5 * panel_w;
                    for p_idx in 0..n_panels {
                        let a = lo + (p_idx as f64) * panel_w;
                        let mid = a + half;
                        for (&xi, &wi) in gl_x.iter().zip(gl_w.iter()) {
                            let y = mid + half * xi;
                            for j in 0..k_cnt {
                                log_joint_buf[j] = log_pi[j] + log_qk(y, j);
                            }
                            let lmix = log_sum_exp(&log_joint_buf);
                            if lmix > -740.0 && lmix.is_finite() {
                                let p_mix = lmix.exp();
                                let mut kl = 0.0_f64;
                                for j in 0..k_cnt {
                                    let lp_post = log_joint_buf[j] - lmix;
                                    if lp_post > -740.0 {
                                        let p_post = lp_post.exp();
                                        kl += p_post * (lp_post - log_pi[j]);
                                    }
                                }
                                eig_nats += (half * wi) * p_mix * kl.max(0.0);
                            }
                        }
                    }
                }
            }
            if !eig_nats.is_finite() || eig_nats < -1.0e-9 || eig_nats > h_prior + 1.0e-6 {
                return Err(OedRefusal::new(
                    "FCHEM-NUM-NONFINITE",
                    format!("censored GL EIG={eig_nats:.6e} violated [0, H(prior)={h_prior:.6e}]"),
                    "Check model prediction spread, sigma, and loq values.",
                    None,
                ));
            }
            return Ok((eig_nats.clamp(0.0, h_prior), "gauss_legendre_censored_mixture"));
        }

        // Exact uncensored 1-D Gaussian mixture JSD via probabilists' Gauss–Hermite.
        let mut log_q_buf = vec![0.0_f64; k_cnt];
        let mut log_joint_buf = vec![0.0_f64; k_cnt];
        for k in 0..k_cnt {
            for (mu, &lw) in preds[k].iter().zip(theta_lw[k].iter()) {
                let wt_kl = pi[k] * lw.exp();
                if wt_kl == 0.0 {
                    continue;
                }
                for (&zg, &wg) in bank.gh_nodes.iter().zip(bank.gh_weights.iter()) {
                    let y = mu[0] + sigma * zg;
                    for j in 0..k_cnt {
                        let lq = log_qk(y, j);
                        log_q_buf[j] = lq;
                        log_joint_buf[j] = log_pi[j] + lq;
                    }
                    let lmix = log_sum_exp(&log_joint_buf);
                    if lmix.is_finite() && log_q_buf[k].is_finite() {
                        // Exact Rao-Blackwellized KL(P(M|y) || pi) when summing across mixture:
                        // equivalently (log_q_buf[k] - lmix) integrated under q_k is unbiased and
                        // exact to ~1e-13 under Gauss–Hermite; KL form guarantees >= 0 pointwise!
                        let mut kl = 0.0_f64;
                        for j in 0..k_cnt {
                            let lp_post = log_joint_buf[j] - lmix;
                            if lp_post > -740.0 {
                                let p_post = lp_post.exp();
                                kl += p_post * (lp_post - log_pi[j]);
                            }
                        }
                        eig_nats += wt_kl * wg * kl;
                    }
                }
            }
        }
        if !eig_nats.is_finite() || eig_nats < -1.0e-9 || eig_nats > max_kl + 1.0e-6 {
            return Err(OedRefusal::new(
                "FCHEM-NUM-NONFINITE",
                format!(
                    "Gauss-Hermite EIG={eig_nats:.6e} violated [0, -ln(min pi)={max_kl:.6e}]"
                ),
                "Increase Gauss-Hermite quadrature order in CrnQmcBank.",
                None,
            ));
        }
        return Ok((eig_nats.clamp(0.0, h_prior), "gauss_hermite_exact_mixture"));
    }

    // Multi-observable (p >= 2): fail closed if scalar `loq` is requested rather than ignoring it.
    if loq.is_some() {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("scalar loq left-censoring is unsupported for multi-observable p={p_dim} EIG"),
            "Decompose censored channels into scalar candidates or supply loq=None for uncensored p >= 2 protocols.",
            None,
        ));
    }

    // Multi-observable (p >= 2): Rao-Blackwellized CRN shifted-Halton antithetic QMC estimator.
    if bank.obs_dim != p_dim {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("CrnQmcBank obs_dim={} != obs_sigma.len()={p_dim}", bank.obs_dim),
            "Construct CrnQmcBank with matching obs_dim.",
            None,
        ));
    }
    let inv_m = 1.0 / (bank.n_samples as f64);
    let mut y_buf = vec![0.0_f64; p_dim];
    let mut log_joint_buf = vec![0.0_f64; k_cnt];
    let mut eig_nats = 0.0_f64;

    for k in 0..k_cnt {
        for (mu, &lw) in preds[k].iter().zip(theta_lw[k].iter()) {
            let wt_kl = pi[k] * lw.exp() * inv_m;
            if wt_kl == 0.0 {
                continue;
            }
            for m in 0..bank.n_samples {
                let zrow = &bank.z_draws[m * p_dim..(m + 1) * p_dim];
                for c in 0..p_dim {
                    y_buf[c] = mu[c] + obs_sigma[c] * zrow[c];
                }
                for j in 0..k_cnt {
                    let mut terms = Vec::with_capacity(preds[j].len());
                    for (muj, &lwj) in preds[j].iter().zip(theta_lw[j].iter()) {
                        terms.push(lwj + gaussian_log_pdf_vec(&y_buf, muj, obs_sigma));
                    }
                    log_joint_buf[j] = log_pi[j] + log_sum_exp(&terms);
                }
                let lmix = log_sum_exp(&log_joint_buf);
                if lmix.is_finite() {
                    let mut kl = 0.0_f64;
                    for j in 0..k_cnt {
                        let lp_post = log_joint_buf[j] - lmix;
                        if lp_post > -740.0 {
                            let p_post = lp_post.exp();
                            kl += p_post * (lp_post - log_pi[j]);
                        }
                    }
                    eig_nats += wt_kl * kl;
                }
            }
        }
    }
    if !eig_nats.is_finite() || eig_nats < -1.0e-9 || eig_nats > max_kl + 1.0e-6 {
        return Err(OedRefusal::new(
            "FCHEM-NUM-NONFINITE",
            format!("CRN QMC EIG={eig_nats:.6e} violated [0, -ln(min pi)={max_kl:.6e}]"),
            "Increase n_qmc_pairs in CrnQmcBank.",
            None,
        ));
    }
    Ok((eig_nats.clamp(0.0, h_prior), "crn_qmc_rao_blackwell"))
}

/// Evaluate Expected Information Gain `I(M; y | d)` in both nats and bits at protocol `design`.
pub fn compute_eig(
    models: &[DesignMechanism<'_>],
    design: &[f64],
    obs_sigma: &[f64],
    loq: Option<f64>,
    bank: &CrnQmcBank,
) -> Result<EigEvaluation, OedRefusal> {
    if obs_sigma.is_empty() || obs_sigma.iter().any(|&s| !s.is_finite() || s <= 0.0) {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "obs_sigma must be non-empty with all entries finite and > 0",
            "Provide positive instrument noise standard deviations.",
            None,
        ));
    }
    let (pi, log_pi, h_prior) = normalized_model_priors(models)?;
    let preds = eval_model_predictions(models, design, obs_sigma.len())?;
    let (max_sep, max_snr) = mean_separation_and_snr(models, &preds, obs_sigma);
    let theta_lw: Vec<Vec<f64>> = models.iter().map(|m| m.theta_log_weights.clone()).collect();
    let belief = BeliefView {
        pi: &pi,
        log_pi: &log_pi,
        h_prior,
        theta_lw: &theta_lw,
    };
    let (eig_nats, kind) = compute_eig_from_preds(&belief, &preds, obs_sigma, loq, bank)?;
    let eig_bits = eig_nats / LN_2;
    let prior_entropy_bits = h_prior / LN_2;
    if (eig_bits * LN_2 - eig_nats).abs() > 1.0e-14 * (1.0 + eig_nats) {
        return Err(OedRefusal::new(
            "FCHEM-NUM-NONFINITE",
            "nats/bits conversion identity violated tolerance 1e-14",
            "Check floating-point state.",
            None,
        ));
    }
    Ok(EigEvaluation {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        voi_gate_status: VOI_GATE_ADVISORY,
        eig_nats,
        eig_bits,
        prior_entropy_nats: h_prior,
        prior_entropy_bits,
        max_mean_separation: max_sep,
        max_snr,
        estimator_kind: kind,
    })
}

/// Evaluate exact finite-bin `fs_voi::finite::evsi` for a scalar (`p = 1`) candidate protocol,
/// placing exact left-censored mass `P(Y <= loq | M_k)` into bin 0 when `loq` is declared.
fn compute_scalar_finite_evsi(
    pi: &[f64],
    models: &[DesignMechanism<'_>],
    preds: &[Vec<Vec<f64>>],
    sigma: f64,
    loq: Option<f64>,
    cost: f64,
    matrix: &DecisionPayoffMatrix,
) -> Result<FiniteEvsi, OedRefusal> {
    let n_bins = matrix.n_outcome_bins.clamp(8, fs_voi::finite::MAX_AXIS);
    let mut y_min = f64::INFINITY;
    let mut y_max = f64::NEG_INFINITY;
    for mp in preds {
        for mu in mp {
            y_min = y_min.min(mu[0] - 6.0 * sigma);
            y_max = y_max.max(mu[0] + 6.0 * sigma);
        }
    }
    if (y_max - y_min) <= 0.0 {
        y_min -= 6.0 * sigma;
        y_max += 6.0 * sigma;
    }
    let edges: Vec<f64> = if let Some(loq_v) = loq {
        let hi = y_max.max(loq_v + 6.0 * sigma);
        let mut e = Vec::with_capacity(n_bins - 1);
        e.push(loq_v);
        let rem = n_bins - 1;
        for b in 1..rem {
            e.push(loq_v + (hi - loq_v) * (b as f64) / (rem as f64));
        }
        e
    } else {
        (1..n_bins)
            .map(|b| y_min + (y_max - y_min) * (b as f64) / (n_bins as f64))
            .collect()
    };
    let inv_s = 1.0 / sigma;
    let mut likelihood_rows: Vec<Vec<f64>> = Vec::with_capacity(models.len());
    for (k, m) in models.iter().enumerate() {
        let mut row = vec![0.0_f64; n_bins];
        for (mu, &lw) in preds[k].iter().zip(m.theta_log_weights.iter()) {
            let w = lw.exp();
            let mut prev_cdf = 0.0_f64;
            for (b, &edge) in edges.iter().enumerate() {
                let c = log_normal_cdf((edge - mu[0]) * inv_s).exp();
                row[b] += w * (c - prev_cdf).max(0.0);
                prev_cdf = c;
            }
            row[n_bins - 1] += w * (1.0 - prev_cdf).max(0.0);
        }
        let s: f64 = row.iter().sum();
        if s > 0.0 {
            for v in &mut row {
                *v /= s;
            }
        }
        likelihood_rows.push(row);
    }
    let payoff_refs: Vec<&[f64]> = matrix.payoff_rows.iter().map(Vec::as_slice).collect();
    let like_refs: Vec<&[f64]> = likelihood_rows.iter().map(Vec::as_slice).collect();
    let decision = FiniteDecision {
        prior: pi,
        payoff: &payoff_refs,
    };
    let test = FiniteTest {
        likelihood: &like_refs,
        cost,
    };
    finite_evsi(&decision, &test).map_err(|err| {
        OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("fs_voi::finite::evsi refused decision table: {err}"),
            "Check payoff_rows shape [n_actions][n_hypotheses] and finite entries.",
            None,
        )
    })
}

fn per_cost(information: f64, cost: f64) -> Result<f64, OedRefusal> {
    let score = information / cost;
    if !score.is_finite() || !cost.is_finite() || cost <= 0.0 {
        return Err(OedRefusal::new(
            "FCHEM-NUM-NONFINITE",
            "information per cost is not representable",
            "Rescale the cost units and the budget, and check the information estimate.",
            None,
        ));
    }
    Ok(score)
}

fn check_observability(
    scope: &str,
    best_eig_bits: f64,
    max_sep_any: f64,
    max_snr_any: f64,
    thresh: ObservabilityThresholds,
) -> Result<(), OedRefusal> {
    if ![best_eig_bits, max_sep_any, max_snr_any]
        .into_iter()
        .all(f64::is_finite)
    {
        return Err(OedRefusal::new(
            "FCHEM-NUM-NONFINITE",
            format!("nonfinite observability summary for {scope}"),
            "Check the predicted response scales and observation noise.",
            None,
        ));
    }
    if best_eig_bits >= thresh.min_eig_bits {
        return Ok(());
    }
    if max_sep_any <= thresh.zero_signal_eps {
        Err(OedRefusal::new(
            "FCHEM-GYM-UNOBSERVABLE",
            format!(
                "{scope}: mean separation within tolerance at the evaluated designs (estimated EIG={best_eig_bits:.4e} bits < {:.4e}, max|Δμ|={max_sep_any:.3e})",
                thresh.min_eig_bits
            ),
            "Add a genuinely discriminating observable axis or widen the physical stimulus range.",
            None,
        ))
    } else {
        Err(OedRefusal::new(
            "FCHEM-DUR-UNPOWERED-DETECTOR",
            format!(
                "{scope}: estimated information below threshold under the specified observation model (EIG={best_eig_bits:.4e} bits < {:.4e}, max|Δμ|={max_sep_any:.3e}, max SNR={max_snr_any:.3e})",
                thresh.min_eig_bits
            ),
            "Reduce instrument noise σ, increase independent replicates, or choose a higher-SNR sensor.",
            None,
        ))
    }
}

/// Rank a discrete pool of candidate physical protocols by `EIG(d) / cost(d)` with Pareto
/// frontier, optional `fs-voi` EVSI scoring, and mandatory `NULL-0` / `NULL-1` baselines.
pub fn select_discrete_experiment(
    models: &[DesignMechanism<'_>],
    candidates: &[DiscreteCandidate],
    bank: &CrnQmcBank,
    baselines: Option<&NullBaselineConfig>,
    thresholds: ObservabilityThresholds,
    payoff: Option<&DecisionPayoffMatrix>,
    seed: u64,
) -> Result<DiscreteSelectionReport, OedRefusal> {
    let base_cfg = validate_baselines(baselines, thresholds)?;
    if candidates.is_empty() {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            "candidate protocol pool is empty",
            "Supply at least one candidate design protocol.",
            None,
        ));
    }
    let (pi, _, _) = normalized_model_priors(models)?;
    let mut scored = Vec::with_capacity(candidates.len());
    let mut max_sep_any = 0.0_f64;
    let mut max_snr_any = 0.0_f64;
    let mut max_eig_bits_any = 0.0_f64;

    for c in candidates {
        if !c.cost.is_finite() || c.cost <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("candidate '{}' cost={} must be finite > 0", c.id, c.cost),
                "Assign a strictly positive lab/compute cost to each protocol.",
                None,
            ));
        }
        if let Some(budget) = base_cfg.cost_budget
            && c.cost > budget
        {
            continue;
        }
        let eig = compute_eig(models, &c.design, &c.obs_sigma, c.loq, bank)?;
        max_sep_any = max_sep_any.max(eig.max_mean_separation);
        max_snr_any = max_snr_any.max(eig.max_snr);
        max_eig_bits_any = max_eig_bits_any.max(eig.eig_bits);
        let finite_evsi_val = if let Some(mat) = payoff {
            if c.obs_sigma.len() == 1 {
                let preds = eval_model_predictions(models, &c.design, 1)?;
                Some(compute_scalar_finite_evsi(
                    &pi,
                    models,
                    &preds,
                    c.obs_sigma[0],
                    c.loq,
                    c.cost,
                    mat,
                )?)
            } else {
                None
            }
        } else {
            None
        };
        scored.push(ScoredCandidate {
            id: c.id.clone(),
            design: c.design.clone(),
            cost: c.cost,
            eig_bits_per_cost: per_cost(eig.eig_bits, c.cost)?,
            eig_nats_per_cost: per_cost(eig.eig_nats, c.cost)?,
            eig,
            pareto_optimal: true,
            finite_evsi: finite_evsi_val,
        });
    }
    if scored.is_empty() {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            "no candidate protocol fits within declared cost_budget",
            "Increase cost_budget or include lower-cost candidate protocols.",
            None,
        ));
    }

    // Check observability / detector power before returning recommendation.
    check_observability(
        &format!(
            "{} of {} discrete protocols within budget",
            scored.len(),
            candidates.len()
        ),
        max_eig_bits_any,
        max_sep_any,
        max_snr_any,
        thresholds,
    )?;

    // Mark Pareto-optimal frontier over (minimize cost, maximize eig_bits).
    let m = scored.len();
    for i in 0..m {
        for j in 0..m {
            if i != j
                && scored[j].cost <= scored[i].cost
                && scored[j].eig.eig_bits >= scored[i].eig.eig_bits
                && (scored[j].cost < scored[i].cost
                    || scored[j].eig.eig_bits > scored[i].eig.eig_bits)
            {
                scored[i].pareto_optimal = false;
                break;
            }
        }
    }

    // NULL-0 (seeded uniform random baseline over original candidate order — zero outcome leak).
    let mut rng = SplitMix64::new(seed ^ 0x4E55_4C4C_3030_0001);
    let mut sum_bits = 0.0_f64;
    let mut sum_nats = 0.0_f64;
    let mut sum_cost = 0.0_f64;
    let mut sum_bpc = 0.0_f64;
    let mut first_id = String::new();
    let mut first_design = Vec::new();
    for t in 0..base_cfg.null0_trials {
        let idx = (rng.next_u64() as usize) % m;
        let sc = &scored[idx];
        if t == 0 {
            first_id = sc.id.clone();
            first_design = sc.design.clone();
        }
        sum_bits += sc.eig.eig_bits;
        sum_nats += sc.eig.eig_nats;
        sum_cost += sc.cost;
        sum_bpc += sc.eig_bits_per_cost;
    }
    let inv_t = 1.0 / (base_cfg.null0_trials as f64);
    let null0_random = BaselineSummary {
        kind: "NULL-0:uniform_random",
        selected_ids: vec![first_id],
        selected_design: Some(first_design),
        total_cost: sum_cost * inv_t,
        eig_bits: sum_bits * inv_t,
        eig_nats: sum_nats * inv_t,
        eig_bits_per_cost: sum_bpc * inv_t,
        trials: base_cfg.null0_trials,
        saw_privileged_outcomes: false,
    };

    // NULL-1 (fixed geometric midpoint candidate in design-coordinate space — zero model peeking!).
    let d_dim = scored[0].design.len();
    let mut centroid = vec![0.0_f64; d_dim];
    for sc in &scored {
        for (ax, &v) in sc.design.iter().enumerate() {
            if ax < d_dim {
                centroid[ax] += v / (m as f64);
            }
        }
    }
    let mut mid_idx = 0usize;
    let mut mid_dist2 = f64::INFINITY;
    for (i, sc) in scored.iter().enumerate() {
        let d2: f64 = sc
            .design
            .iter()
            .zip(centroid.iter())
            .map(|(&a, &b)| (a - b) * (a - b))
            .sum();
        if d2 < mid_dist2 {
            mid_dist2 = d2;
            mid_idx = i;
        }
    }
    let n1 = &scored[mid_idx];
    let null1_heuristic = BaselineSummary {
        kind: "NULL-1:fixed_midpoint_heuristic",
        selected_ids: vec![n1.id.clone()],
        selected_design: Some(n1.design.clone()),
        total_cost: n1.cost,
        eig_bits: n1.eig.eig_bits,
        eig_nats: n1.eig.eig_nats,
        eig_bits_per_cost: n1.eig_bits_per_cost,
        trials: 1,
        saw_privileged_outcomes: false,
    };

    // Rank strictly by descending `eig_bits_per_cost`, breaking ties by `eig_bits` then `id`.
    scored.sort_by(|a, b| {
        b.eig_bits_per_cost
            .total_cmp(&a.eig_bits_per_cost)
            .then_with(|| b.eig.eig_bits.total_cmp(&a.eig.eig_bits))
            .then_with(|| a.id.cmp(&b.id))
    });
    let best = &scored[0];
    let best_id = best.id.clone();
    let best_eig_bits = best.eig.eig_bits;
    let best_eig_bits_per_cost = best.eig_bits_per_cost;
    let gain_over_null0_bits = best_eig_bits - null0_random.eig_bits;
    let gain_over_null1_bits = best_eig_bits - null1_heuristic.eig_bits;

    Ok(DiscreteSelectionReport {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        voi_gate_status: VOI_GATE_ADVISORY,
        seed,
        ranked: scored,
        best_id,
        best_eig_bits,
        best_eig_bits_per_cost,
        null0_random,
        null1_heuristic,
        gain_over_null0_bits,
        gain_over_null1_bits,
    })
}

/// Configuration for continuous design-space optimization via `fs-bo`.
#[derive(Clone, Debug)]
pub struct ContinuousBoSpec {
    /// Physical box bounds `(low, high)` per design coordinate (e.g. `(T, P, RH, hold_s)`).
    pub bounds: Vec<(f64, f64)>,
    /// Number of initial Sobol design points (`>= 4`).
    pub n_init: usize,
    /// Number of sequential `fs-bo` Expected Improvement iterations.
    pub n_iters: usize,
    /// Deterministic seed driving Sobol / GP / CMA-ES inside `fs-bo` and `NULL-0`.
    pub seed: u64,
    /// Optional scalar lower limit of quantification.
    pub loq: Option<f64>,
}

/// Optimize `EIG(d) / cost(d)` over a continuous design box via `fs_bo::minimize` using a fixed
/// Common Random Numbers (CRN) bank, always evaluating `NULL-0` (random) and `NULL-1` (OFAT).
pub fn select_continuous_experiment_bo<Fc, Fs>(
    models: &[DesignMechanism<'_>],
    spec: &ContinuousBoSpec,
    cost_fn: Fc,
    sigma_fn: Fs,
    bank: &CrnQmcBank,
    baselines: Option<&NullBaselineConfig>,
    thresholds: ObservabilityThresholds,
) -> Result<ContinuousSelectionReport, OedRefusal>
where
    Fc: Fn(&[f64]) -> f64,
    Fs: Fn(&[f64]) -> Vec<f64>,
{
    let base_cfg = validate_baselines(baselines, thresholds)?;
    let dim = spec.bounds.len();
    if dim == 0 || dim > 10 {
        return Err(OedRefusal::new(
            if dim == 0 {
                "FCHEM-IO-SCHEMA-INVALID"
            } else {
                "FCHEM-WK-BUDGET"
            },
            format!("continuous BO design dimension must lie in 1..=10 (Sobol cap), got {dim}"),
            "Specify 1 to 10 (low, high) design axes.",
            None,
        ));
    }
    if u32::try_from(spec.n_init).is_err() {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            "initial design count exceeds the Sobol index range",
            "Reduce the initial trial count.",
            None,
        ));
    }
    for (ax, &(lo, hi)) in spec.bounds.iter().enumerate() {
        if !lo.is_finite() || !hi.is_finite() || lo >= hi || !(hi - lo).is_finite() {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("invalid bound on axis {ax}: ({lo}, {hi})"),
                "Require finite low < high on every axis.",
                None,
            ));
        }
    }
    let _ = normalized_model_priors(models)?;
    let to_phys = |u: &[f64]| -> Vec<f64> {
        u.iter()
            .zip(spec.bounds.iter())
            .map(|(&ui, &(lo, hi))| lo + ui.clamp(0.0, 1.0) * (hi - lo))
            .collect()
    };

    let bo_cfg = BoConfig {
        bounds: (0.0, 1.0),
        family: Matern::FiveHalves,
        log_box: (-3.0, 2.0),
        hyper_starts: 4,
        acq_starts: 6,
        acq_evals: 40,
        q: 1,
        mc_samples: 16,
        seed: spec.seed,
    };

    let mut first_err: Option<OedRefusal> = None;
    let mut max_sep_any = 0.0_f64;
    let mut max_snr_any = 0.0_f64;
    let mut max_eig_bits_any = 0.0_f64;
    let mut feasible_best: Option<(Vec<f64>, f64, f64)> = None;
    let mut evaluated = 0usize;
    let mut eval_obj = |u: &[f64]| -> f64 {
        let d = to_phys(u);
        let cost = cost_fn(&d);
        if !cost.is_finite() || cost <= 0.0 {
            if first_err.is_none() {
                first_err = Some(OedRefusal::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("non-positive cost {cost} at design {d:?}"),
                    "Provide a strictly positive cost function.",
                    None,
                ));
            }
            return 0.0;
        }
        if let Some(budget) = base_cfg.cost_budget
            && cost > budget
        {
            return 0.0;
        }
        let sig = sigma_fn(&d);
        match compute_eig(models, &d, &sig, spec.loq, bank) {
            Ok(ev) => {
                evaluated += 1;
                max_sep_any = max_sep_any.max(ev.max_mean_separation);
                max_snr_any = max_snr_any.max(ev.max_snr);
                max_eig_bits_any = max_eig_bits_any.max(ev.eig_bits);
                // The optimizer requires a finite objective. Propagate the
                // original refusal after the callback, as for a failed EIG.
                let bpc = match per_cost(ev.eig_bits, cost) {
                    Ok(score) => score,
                    Err(err) => {
                        first_err.get_or_insert(err);
                        return 0.0;
                    }
                };
                if feasible_best.as_ref().is_none_or(|b| bpc > b.2) {
                    feasible_best = Some((d, cost, bpc));
                }
                -bpc
            }
            Err(err) => {
                if first_err.is_none() {
                    first_err = Some(err);
                }
                0.0
            }
        }
    };

    let rep = bo_minimize(&mut eval_obj, dim, spec.n_init.max(4), spec.n_iters, &bo_cfg);
    if let Some(err) = first_err {
        return Err(err);
    }
    let Some((best_design, best_cost, best_bpc)) = feasible_best else {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!(
                "none of {} continuous search trials fit the cost budget",
                rep.x.len()
            ),
            "Increase cost_budget or widen the design region.",
            None,
        ));
    };
    let best_eig = compute_eig(models, &best_design, &sigma_fn(&best_design), spec.loq, bank)?;
    check_observability(
        &format!(
            "{evaluated} affordable evaluations in {} continuous search trials",
            rep.x.len()
        ),
        max_eig_bits_any,
        max_sep_any,
        max_snr_any,
        thresholds,
    )?;

    let trace_bpc: Vec<f64> = rep.best_trace.iter().map(|&v| -v).collect();

    // NULL-0: seeded uniform random draws over feasible [0, 1]^dim (averaged across null0_trials).
    let mut rng = SplitMix64::new(spec.seed ^ 0x4E55_4C4C_3030_0002);
    let mut s_bits = 0.0_f64;
    let mut s_nats = 0.0_f64;
    let mut s_cost = 0.0_f64;
    let mut s_bpc = 0.0_f64;
    let mut first_d = Vec::new();
    let mut n0_done = 0usize;
    let max_attempts = base_cfg.null0_trials.saturating_mul(64).max(64);
    for _ in 0..max_attempts {
        if n0_done >= base_cfg.null0_trials {
            break;
        }
        let u: Vec<f64> = (0..dim).map(|_| rng.next_open01()).collect();
        let d = to_phys(&u);
        let c = cost_fn(&d);
        if !c.is_finite() || c <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("non-positive NULL-0 baseline cost {c} at design {d:?}"),
                "Provide a strictly positive finite cost function.",
                None,
            ));
        }
        if let Some(budget) = base_cfg.cost_budget
            && c > budget
        {
            continue;
        }
        let ev = compute_eig(models, &d, &sigma_fn(&d), spec.loq, bank)?;
        if n0_done == 0 {
            first_d = d;
        }
        s_bits += ev.eig_bits;
        s_nats += ev.eig_nats;
        s_cost += c;
        s_bpc += per_cost(ev.eig_bits, c)?;
        n0_done += 1;
    }
    if n0_done == 0 {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!("none of {max_attempts} NULL-0 random trials fit the cost budget"),
            "Increase cost_budget or verify cost_fn over bounds.",
            None,
        ));
    }
    let inv_t = 1.0 / (n0_done as f64);
    let null0_random = BaselineSummary {
        kind: "NULL-0:continuous_uniform_random",
        selected_ids: vec!["null0_random".to_owned()],
        selected_design: Some(first_d),
        total_cost: s_cost * inv_t,
        eig_bits: s_bits * inv_t,
        eig_nats: s_nats * inv_t,
        eig_bits_per_cost: s_bpc * inv_t,
        trials: n0_done,
        saw_privileged_outcomes: false,
    };

    // NULL-1: deterministic midpoint + one-factor-at-a-time (OFAT) quartile sweep (0.25, 0.5, 0.75).
    let mut ofat_pts = vec![vec![0.5_f64; dim]];
    for ax in 0..dim {
        for &lvl in &[0.25_f64, 0.75_f64] {
            let mut pt = vec![0.5_f64; dim];
            pt[ax] = lvl;
            ofat_pts.push(pt);
        }
    }
    let mut n1_sum_bits = 0.0_f64;
    let mut n1_sum_nats = 0.0_f64;
    let mut n1_sum_cost = 0.0_f64;
    let mut n1_sum_bpc = 0.0_f64;
    let mut n1_done = 0usize;
    let mut mid_phys = to_phys(&ofat_pts[0]);
    for pt in &ofat_pts {
        let d = to_phys(pt);
        let c = cost_fn(&d);
        if !c.is_finite() || c <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("non-positive NULL-1 baseline cost {c} at design {d:?}"),
                "Provide a strictly positive finite cost function.",
                None,
            ));
        }
        if let Some(budget) = base_cfg.cost_budget
            && c > budget
        {
            continue;
        }
        let ev = compute_eig(models, &d, &sigma_fn(&d), spec.loq, bank)?;
        if n1_done == 0 {
            mid_phys = d;
        }
        n1_sum_bits += ev.eig_bits;
        n1_sum_nats += ev.eig_nats;
        n1_sum_cost += c;
        n1_sum_bpc += per_cost(ev.eig_bits, c)?;
        n1_done += 1;
    }
    if n1_done == 0 {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!(
                "none of {} NULL-1 OFAT trials fit the cost budget",
                ofat_pts.len()
            ),
            "Increase cost_budget or verify cost_fn over bounds.",
            None,
        ));
    }
    let inv_o = 1.0 / (n1_done as f64);
    let null1_ofat = BaselineSummary {
        kind: "NULL-1:midpoint_ofat_heuristic",
        selected_ids: vec!["null1_midpoint_ofat".to_owned()],
        selected_design: Some(mid_phys),
        total_cost: n1_sum_cost * inv_o,
        eig_bits: n1_sum_bits * inv_o,
        eig_nats: n1_sum_nats * inv_o,
        eig_bits_per_cost: n1_sum_bpc * inv_o,
        trials: n1_done,
        saw_privileged_outcomes: false,
    };

    Ok(ContinuousSelectionReport {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        voi_gate_status: VOI_GATE_ADVISORY,
        seed: spec.seed,
        best_design,
        best_cost,
        best_eig,
        best_eig_bits_per_cost: best_bpc,
        n_bo_evals: rep.x.len(),
        bo_best_trace_bits_per_cost: trace_bpc,
        null0_random,
        null1_ofat,
    })
}

/// Fantasy belief state propagated across greedy `q`-batch selection (`q = 1..=5`).
#[derive(Clone)]
struct FantasyState {
    weight: f64,
    model_pi: Vec<f64>,
    model_log_pi: Vec<f64>,
    h_prior: f64,
    theta_lw: Vec<Vec<f64>>,
}

/// Configuration for greedy submodular fantasized `q`-batch selection (`q = 1..=5`).
#[derive(Clone, Copy, Debug)]
pub struct BatchConfig {
    /// Batch size `q` (`1..=5`).
    pub q_batch: usize,
    /// Number of deterministic CRN fantasized belief trajectories propagated per step (`>= 16`).
    pub n_fantasies: usize,
    /// Deterministic root seed for fantasy draws and `NULL-0` batch baseline.
    pub seed: u64,
}

fn evaluate_batch_joint_eig(
    init: &BeliefView<'_>,
    chosen_indices: &[usize],
    all_preds: &[Vec<Vec<Vec<f64>>>],
    candidates: &[DiscreteCandidate],
    cfg: BatchConfig,
    bank: &CrnQmcBank,
) -> Result<f64, OedRefusal> {
    let n_fantasies = cfg.n_fantasies.max(16);
    let k_cnt = init.pi.len();
    let mut states = vec![FantasyState {
        weight: 1.0,
        model_pi: init.pi.to_vec(),
        model_log_pi: init.log_pi.to_vec(),
        h_prior: init.h_prior,
        theta_lw: init.theta_lw.to_vec(),
    }];
    let mut rng = SplitMix64::new(cfg.seed ^ 0xBA7C_1122_3344_5566);
    let mut total_nats = 0.0_f64;

    for (pos, &ci) in chosen_indices.iter().enumerate() {
        let cand = &candidates[ci];
        let preds = &all_preds[ci];
        let mut step_nats = 0.0_f64;
        for st in &states {
            let bv = BeliefView {
                pi: &st.model_pi,
                log_pi: &st.model_log_pi,
                h_prior: st.h_prior,
                theta_lw: &st.theta_lw,
            };
            let (eg, _) = compute_eig_from_preds(&bv, preds, &cand.obs_sigma, cand.loq, bank)?;
            step_nats += st.weight * eg;
        }
        total_nats += step_nats;
        if pos + 1 == chosen_indices.len() {
            break;
        }
        // Generate fixed-count CRN fantasized outcomes under current belief states.
        let mut next_states = Vec::with_capacity(n_fantasies);
        let p_dim = cand.obs_sigma.len();
        let mut y = vec![0.0_f64; p_dim];
        for f_idx in 0..n_fantasies {
            // Stratified pick of parent belief state.
            let parent = &states[f_idx % states.len()];
            // Sample model k ~ parent.model_pi.
            let uk = rng.next_open01();
            let mut k_draw = k_cnt - 1;
            let mut cdf = 0.0_f64;
            for (k, &pk) in parent.model_pi.iter().enumerate() {
                cdf += pk;
                if uk <= cdf {
                    k_draw = k;
                    break;
                }
            }
            // Sample parameter l ~ exp(parent.theta_lw[k_draw]).
            let ul = rng.next_open01();
            let mut l_draw = parent.theta_lw[k_draw].len() - 1;
            let mut cdf_l = 0.0_f64;
            for (l, &lw) in parent.theta_lw[k_draw].iter().enumerate() {
                cdf_l += lw.exp();
                if ul <= cdf_l {
                    l_draw = l;
                    break;
                }
            }
            for c in 0..p_dim {
                y[c] = preds[k_draw][l_draw][c] + cand.obs_sigma[c] * rng.next_normal();
            }
            // Exact Bayesian update of both model weights and per-model parameter weights!
            let mut new_theta_lw = Vec::with_capacity(k_cnt);
            let mut new_log_joint = Vec::with_capacity(k_cnt);
            for j in 0..k_cnt {
                let mut unnorm = Vec::with_capacity(preds[j].len());
                for (muj, &lwj) in preds[j].iter().zip(parent.theta_lw[j].iter()) {
                    let ll = if p_dim == 1
                        && let Some(loq_v) = cand.loq
                        && y[0] <= loq_v
                    {
                        log_normal_cdf((loq_v - muj[0]) / cand.obs_sigma[0])
                    } else {
                        gaussian_log_pdf_vec(&y, muj, &cand.obs_sigma)
                    };
                    unnorm.push(lwj + ll);
                }
                let lz = log_sum_exp(&unnorm);
                let norm_lw = if lz.is_finite() {
                    unnorm.into_iter().map(|v| v - lz).collect()
                } else {
                    parent.theta_lw[j].clone()
                };
                new_theta_lw.push(norm_lw);
                new_log_joint.push(parent.model_log_pi[j] + lz);
            }
            let ltot = log_sum_exp(&new_log_joint);
            let mut new_pi = vec![0.0_f64; k_cnt];
            let mut new_log_pi = vec![0.0_f64; k_cnt];
            let mut new_h = 0.0_f64;
            if ltot.is_finite() {
                for j in 0..k_cnt {
                    let lp = new_log_joint[j] - ltot;
                    let pv = lp.exp();
                    new_log_pi[j] = lp;
                    new_pi[j] = pv;
                    if pv > 0.0 {
                        new_h -= pv * lp;
                    }
                }
            } else {
                new_pi.clone_from(&parent.model_pi);
                new_log_pi.clone_from(&parent.model_log_pi);
                new_h = parent.h_prior;
            }
            next_states.push(FantasyState {
                weight: 1.0 / (n_fantasies as f64),
                model_pi: new_pi,
                model_log_pi: new_log_pi,
                h_prior: new_h,
                theta_lw: new_theta_lw,
            });
        }
        states = next_states;
    }
    Ok(total_nats.clamp(0.0, init.h_prior))
}

// With positive additive costs, the cheapest unused protocols give the least
// expensive completion of any prefix. The first q cheapest indices suffice,
// even when some have already been selected. Sum in the same order for every
// permutation, including when reporting the final batch cost.
fn completion_cost(candidates: &[DiscreteCandidate], cheapest: &[usize], prefix: &[usize]) -> f64 {
    let mut costs = [0.0; 5];
    let completion = cheapest.iter().filter(|&i| !prefix.contains(i));
    for (slot, &ci) in costs
        .iter_mut()
        .zip(prefix.iter().chain(completion).take(cheapest.len()))
    {
        *slot = candidates[ci].cost;
    }
    costs[..cheapest.len()].sort_by(f64::total_cmp);
    costs.into_iter().sum()
}

/// Greedy submodular batch selector (`q = 1..=5`) accounting for conditional redundancy via
/// deterministic fantasized Bayesian belief updates, with mandatory `NULL-0` and `NULL-1` batches.
pub fn select_greedy_batch(
    models: &[DesignMechanism<'_>],
    candidates: &[DiscreteCandidate],
    batch_cfg: BatchConfig,
    bank: &CrnQmcBank,
    baselines: Option<&NullBaselineConfig>,
    thresholds: ObservabilityThresholds,
) -> Result<BatchSelectionReport, OedRefusal> {
    let base_cfg = validate_baselines(baselines, thresholds)?;
    let q_batch = batch_cfg.q_batch;
    let seed = batch_cfg.seed;
    if !(1..=5).contains(&q_batch) {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("batch size q={q_batch} must lie in 1..=5"),
            "Select q in 1..=5.",
            None,
        ));
    }
    if candidates.len() < q_batch {
        return Err(OedRefusal::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("need at least q={q_batch} candidates, got {}", candidates.len()),
            "Expand the discrete candidate pool or reduce q.",
            None,
        ));
    }
    let (init_pi, init_log_pi, init_h) = normalized_model_priors(models)?;
    let init_theta_lw: Vec<Vec<f64>> = models.iter().map(|m| m.theta_log_weights.clone()).collect();
    let init_belief = BeliefView {
        pi: &init_pi,
        log_pi: &init_log_pi,
        h_prior: init_h,
        theta_lw: &init_theta_lw,
    };

    for c in candidates {
        if !c.cost.is_finite() || c.cost <= 0.0 {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("candidate '{}' cost={} must be finite > 0", c.id, c.cost),
                "Assign positive costs.",
                None,
            ));
        }
        if c.obs_sigma.is_empty() || c.obs_sigma.iter().any(|s| !s.is_finite() || *s <= 0.0) {
            return Err(OedRefusal::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "candidate '{}' obs_sigma must be non-empty finite > 0, got {:?}",
                    c.id, c.obs_sigma
                ),
                "Supply strictly positive finite noise standard deviations.",
                None,
            ));
        }
        if let Some(loq_v) = c.loq {
            if !loq_v.is_finite() {
                return Err(OedRefusal::new(
                    "FCHEM-NUM-NONFINITE",
                    format!("candidate '{}' has non-finite loq={loq_v}", c.id),
                    "Supply a finite detection limit or None.",
                    None,
                ));
            }
            if c.obs_sigma.len() > 1 {
                return Err(OedRefusal::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!(
                        "candidate '{}' combines scalar loq with p={} observables",
                        c.id,
                        c.obs_sigma.len()
                    ),
                    "Split censored observables into scalar candidates.",
                    None,
                ));
            }
        }
    }
    let mut cheapest: Vec<usize> = (0..candidates.len()).collect();
    cheapest.sort_by(|&a, &b| candidates[a].cost.total_cmp(&candidates[b].cost));
    cheapest.truncate(q_batch);
    let budget = base_cfg.cost_budget.unwrap_or(f64::MAX);
    let minimum = completion_cost(candidates, &cheapest, &[]);
    if !minimum.is_finite() {
        return Err(OedRefusal::new(
            "FCHEM-NUM-OVERFLOW",
            "the cheapest batch cost overflowed",
            "Rescale the cost units and the budget.",
            None,
        ));
    }
    if minimum > budget {
        return Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            format!(
                "cheapest q={q_batch} batch in the {} supplied protocols costs {minimum}, above {budget}",
                candidates.len()
            ),
            "Raise the cost budget, reduce q or supply lower-cost protocols.",
            None,
        ));
    }
    let fits = |prefix: &[usize]| completion_cost(candidates, &cheapest, prefix) <= budget;
    let mut all_preds = Vec::with_capacity(candidates.len());
    for (ci, c) in candidates.iter().enumerate() {
        // Impossible candidates cannot be selected by any of the three policies.
        all_preds.push(if fits(&[ci]) {
            eval_model_predictions(models, &c.design, c.obs_sigma.len())?
        } else {
            Vec::new()
        });
    }

    let mut chosen: Vec<usize> = Vec::with_capacity(q_batch);
    let mut steps: Vec<BatchStep> = Vec::with_capacity(q_batch);
    let mut cum_nats = 0.0_f64;
    for step in 0..q_batch {
        let mut best_ci: Option<usize> = None;
        let mut best_marg_nats = -1.0_f64;
        let mut best_score = -1.0_f64;
        for ci in 0..candidates.len() {
            if chosen.contains(&ci) {
                continue;
            }
            let mut trial = chosen.clone();
            trial.push(ci);
            if !fits(&trial) {
                continue;
            }
            let joint_nats = evaluate_batch_joint_eig(
                &init_belief,
                &trial,
                &all_preds,
                candidates,
                batch_cfg,
                bank,
            )?;
            let marg_nats = (joint_nats - cum_nats).max(0.0);
            let score = per_cost(marg_nats / LN_2, candidates[ci].cost)?;
            let better = match best_ci {
                None => true,
                Some(prev) => {
                    score > best_score + 1.0e-15
                        || ((score - best_score).abs() <= 1.0e-15
                            && candidates[ci].id < candidates[prev].id)
                }
            };
            if better {
                best_ci = Some(ci);
                best_marg_nats = marg_nats;
                best_score = score;
            }
        }
        let Some(ci) = best_ci else {
            return Err(OedRefusal::new(
                "FCHEM-WK-BUDGET",
                format!("greedy q={q_batch} search stalled after {step} selections"),
                "Increase cost_budget or reduce batch size q.",
                None,
            ));
        };
        chosen.push(ci);
        cum_nats = (cum_nats + best_marg_nats).min(init_h);
        let marg_bits = best_marg_nats / LN_2;
        steps.push(BatchStep {
            step: step + 1,
            candidate_id: candidates[ci].id.clone(),
            cost: candidates[ci].cost,
            marginal_eig_nats: best_marg_nats,
            marginal_eig_bits: marg_bits,
            marginal_bits_per_cost: per_cost(marg_bits, candidates[ci].cost)?,
            cumulative_eig_bits: cum_nats / LN_2,
        });
    }

    let cum_bits = cum_nats / LN_2;
    let total_cost = completion_cost(candidates, &cheapest, &chosen);
    let mut max_sep_any = 0.0_f64;
    let mut max_snr_any = 0.0_f64;
    for &ci in &chosen {
        let (sep, snr) = mean_separation_and_snr(models, &all_preds[ci], &candidates[ci].obs_sigma);
        max_sep_any = max_sep_any.max(sep);
        max_snr_any = max_snr_any.max(snr);
    }
    check_observability(
        &format!(
            "one greedy batch of {q_batch} from {} protocols",
            candidates.len()
        ),
        cum_bits,
        max_sep_any,
        max_snr_any,
        thresholds,
    )?;

    let baseline_batch = |order: Vec<usize>| -> Result<Vec<usize>, OedRefusal> {
        let mut pick = Vec::with_capacity(q_batch);
        for ci in order {
            pick.push(ci);
            if !fits(&pick) {
                pick.pop();
            } else if pick.len() == q_batch {
                return Ok(pick);
            }
        }
        Err(OedRefusal::new(
            "FCHEM-WK-BUDGET",
            "baseline ordering did not yield a complete batch",
            "Check the candidate costs and budget.",
            None,
        ))
    };

    // NULL-0 batch: seeded random distinct q-subset respecting `cost_budget` (equal-cost BET-13 contract).
    let n_trials = base_cfg.null0_trials.min(24);
    let mut rng = SplitMix64::new(seed ^ 0x4E55_4C4C_3030_0003);
    let mut s_nats = 0.0_f64;
    let mut s_cost = 0.0_f64;
    let mut first_ids = Vec::new();
    for t in 0..n_trials {
        let mut pool: Vec<usize> = (0..candidates.len()).collect();
        for i in 0..pool.len() {
            let j = i + ((rng.next_u64() as usize) % (pool.len() - i));
            pool.swap(i, j);
        }
        let pick = baseline_batch(pool)?;
        let csum = completion_cost(candidates, &cheapest, &pick);
        let jn = evaluate_batch_joint_eig(
            &init_belief,
            &pick,
            &all_preds,
            candidates,
            batch_cfg,
            bank,
        )?;
        if t == 0 {
            first_ids = pick.iter().map(|&i| candidates[i].id.clone()).collect();
        }
        s_nats += jn;
        s_cost += csum;
    }
    let avg_nats = s_nats / (n_trials as f64);
    let avg_bits = avg_nats / LN_2;
    let avg_cost = s_cost / (n_trials as f64);
    let null0_random_batch = BaselineSummary {
        kind: "NULL-0:random_batch",
        selected_ids: first_ids,
        selected_design: None,
        total_cost: avg_cost,
        eig_bits: avg_bits,
        eig_nats: avg_nats,
        eig_bits_per_cost: per_cost(avg_bits, avg_cost)?,
        trials: n_trials,
        saw_privileged_outcomes: false,
    };

    // NULL-1 batch: evenly strided heuristic indices respecting `cost_budget`.
    let stride = (candidates.len() / q_batch).max(1);
    let mut order = Vec::with_capacity(candidates.len());
    let mut idx = 0usize;
    while order.len() < candidates.len() {
        if !order.contains(&idx) {
            order.push(idx);
        }
        idx = (idx + stride) % candidates.len();
        while order.contains(&idx) && order.len() < candidates.len() {
            idx = (idx + 1) % candidates.len();
        }
    }
    let h_pick = baseline_batch(order)?;
    let h_cost = completion_cost(candidates, &cheapest, &h_pick);
    let h_nats = evaluate_batch_joint_eig(
        &init_belief,
        &h_pick,
        &all_preds,
        candidates,
        batch_cfg,
        bank,
    )?;
    let h_bits = h_nats / LN_2;
    let null1_heuristic_batch = BaselineSummary {
        kind: "NULL-1:even_grid_batch",
        selected_ids: h_pick.iter().map(|&i| candidates[i].id.clone()).collect(),
        selected_design: None,
        total_cost: h_cost,
        eig_bits: h_bits,
        eig_nats: h_nats,
        eig_bits_per_cost: per_cost(h_bits, h_cost)?,
        trials: 1,
        saw_privileged_outcomes: false,
    };

    Ok(BatchSelectionReport {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        voi_gate_status: VOI_GATE_ADVISORY,
        seed,
        batch_size: q_batch,
        steps,
        total_cost,
        cumulative_eig_nats: cum_nats,
        cumulative_eig_bits: cum_bits,
        null0_random_batch,
        null1_heuristic_batch,
    })
}

/// Closed-form asymptotic small-SNR 2-Gaussian equal-prior JSD approximation `delta^2 / (8 sigma^2)`
/// for unit verification (`I(M; Y) -> delta^2 / (8 sigma^2)` as `delta / sigma -> 0`).
#[must_use]
pub fn two_gaussian_small_snr_nats(delta: f64, sigma: f64) -> f64 {
    let r = delta / sigma;
    (r * r) / 8.0
}

/// Exact constant `pi` re-check unused guard — keep `PI` via smooth helper.
#[must_use]
pub fn normal_differential_entropy_nats(sigma: f64) -> f64 {
    0.5 * (2.0 * PI * std::f64::consts::E * sigma * sigma).ln()
}
