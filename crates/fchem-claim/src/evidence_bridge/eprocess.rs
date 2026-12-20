//! Anytime-valid sequential E-processes over independent dependence clusters (FW-71.09;
//! Shafer 2021, Grünwald-de Heide-Koolen 2024, Ramdas et al. 2023).
//!
//! Separate sequential-evidence track alongside (never replacing or loosening) the plan's
//! fixed-horizon `GR-2`/`GR-3`/`G-CLM-05` binomial rules.
//! - Structural pre-outcome commitment: [`EProcess::commit_bet`] freezes `lambda_t` into a
//!   non-forged [`BetCommitment`] token BEFORE observing `X_t`, enforcing strict non-negativity
//!   (`e_t > 0` required by Ville's inequality).
//! - Duplicate [`DependenceGroupRef`] clusters refuse `FCHEM-GYM-PSEUDOREPLICATION`.
//! - Every step rounds down: the factor by its own absolute rounding error (which is large relative to a factor
//!   near zero), then `fs_math::det::ln` and the running sum, so IEEE-754 rounding never inflates `E_t`.

use std::collections::BTreeSet;

use crate::refs::DependenceGroupRef;
use crate::refusal::{Refusal, RefusalCode, Result};

/// Relative rounding allowance: above the sum of `det::ln`'s or `det::exp`'s 3 ulp budget and the few half-ulp
/// operations around it.
pub(crate) const ROUND: f64 = 8.0 * f64::EPSILON;
/// Maximum allowed fraction of the strict non-negativity boundary `1/p0` or `1/(1-p0)`.
const MAX_BET_FRACTION: f64 = 1.0 - 1e-9;

/// One-sided null hypothesis tested by an [`EProcess`] on bounded outcomes `X_t in [0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AlternativeSide {
    /// Null `H_0: E[X] <= p0`, alternative `E[X] > p0`. Factor `e_t = 1 + lambda * (X_t - p0)` with
    /// `0 <= lambda < 1 / p0`.
    Upper { p0: f64 },
    /// Null `H_0: E[X] >= p0`, alternative `E[X] < p0`. Factor `e_t = 1 + lambda * (p0 - X_t)` with
    /// `0 <= lambda < 1 / (1 - p0)`.
    Lower { p0: f64 },
}

impl AlternativeSide {
    fn validate(self) -> Result<()> {
        let p0 = self.p0();
        if !p0.is_finite() || p0 <= 0.0 || p0 >= 1.0 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("E-process null boundary p0={p0} must lie strictly in (0, 1)"),
                "Specify a finite null rate p0 in (0, 1).",
            ));
        }
        Ok(())
    }

    #[must_use]
    pub const fn p0(self) -> f64 {
        match self {
            Self::Upper { p0 } | Self::Lower { p0 } => p0,
        }
    }

    /// Strict upper bound on `lambda_t` guaranteeing `e_t > 0` for all `X_t in [0, 1]`.
    #[must_use]
    pub fn strict_max_lambda(self) -> f64 {
        match self {
            Self::Upper { p0 } => 1.0 / p0,
            Self::Lower { p0 } => 1.0 / (1.0 - p0),
        }
    }
}

/// Pre-outcome betting commitment token bound to one process, step index, and dependence cluster.
/// Cannot be constructed outside [`EProcess::commit_bet`].
#[derive(Clone, Debug, PartialEq)]
pub struct BetCommitment {
    process_id: u64,
    step_index: usize,
    cluster: DependenceGroupRef,
    lambda: f64,
    digest: [u8; 32],
}

impl BetCommitment {
    #[must_use]
    pub const fn step_index(&self) -> usize {
        self.step_index
    }
    #[must_use]
    pub const fn cluster(&self) -> DependenceGroupRef {
        self.cluster
    }
    #[must_use]
    pub const fn lambda(&self) -> f64 {
        self.lambda
    }
    #[must_use]
    pub const fn digest(&self) -> [u8; 32] {
        self.digest
    }
}

/// One audited sequential E-process observation step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EProcessStep {
    step_index: usize,
    cluster: DependenceGroupRef,
    lambda: f64,
    outcome_x: f64,
    factor_e: f64,
    log_wealth: f64,
}

impl EProcessStep {
    #[must_use] pub const fn step_index(&self) -> usize { self.step_index }
    #[must_use] pub const fn cluster(&self) -> DependenceGroupRef { self.cluster }
    #[must_use] pub const fn lambda(&self) -> f64 { self.lambda }
    #[must_use] pub const fn outcome_x(&self) -> f64 { self.outcome_x }
    /// The step's factor `e_t`, rounded down.
    #[must_use] pub const fn factor_e(&self) -> f64 { self.factor_e }
    #[must_use] pub const fn log_wealth(&self) -> f64 { self.log_wealth }
}

/// Anytime-valid sequential test martingale (`E_0 = 1`, `E_t = prod e_i`).
#[derive(Clone, Debug)]
pub struct EProcess {
    process_id: u64,
    side: AlternativeSide,
    steps: usize,
    log_wealth: f64,
    max_log_wealth: f64,
    sum_x: f64,
    seen_clusters: BTreeSet<DependenceGroupRef>,
    pending_digest: Option<[u8; 32]>,
}

fn commitment_digest(process_id: u64, step_index: usize, cluster: DependenceGroupRef, lambda: f64) -> [u8; 32] {
    let mut buf = Vec::with_capacity(56);
    buf.extend_from_slice(&process_id.to_le_bytes());
    buf.extend_from_slice(&(step_index as u64).to_le_bytes());
    buf.extend_from_slice(cluster.id().as_bytes());
    buf.extend_from_slice(&lambda.to_bits().to_le_bytes());
    *fs_blake3::hash_domain("org.franken-chemistry.eprocess-bet.v1", &buf).as_bytes()
}

impl EProcess {
    /// Start a new anytime-valid E-process with deterministic `process_id` and null boundary `side`.
    pub fn new(process_id: u64, side: AlternativeSide) -> Result<Self> {
        side.validate()?;
        Ok(Self {
            process_id,
            side,
            steps: 0,
            log_wealth: 0.0,
            max_log_wealth: 0.0,
            sum_x: 0.0,
            seen_clusters: BTreeSet::new(),
            pending_digest: None,
        })
    }

    #[must_use] pub const fn steps(&self) -> usize { self.steps }
    #[must_use] pub const fn side(&self) -> AlternativeSide { self.side }
    #[must_use] pub const fn log_wealth(&self) -> f64 { self.log_wealth }

    /// Current conservative lower-bound E-value (`exp(log_wealth)`, rounded down).
    #[must_use]
    pub fn e_value(&self) -> f64 {
        fs_math::det::exp(self.log_wealth.min(700.0)) * (1.0 - ROUND)
    }

    /// Running supremum E-value `max_{s <= t} E_s` (valid under arbitrary optional stopping).
    #[must_use]
    pub fn max_e_value(&self) -> f64 {
        fs_math::det::exp(self.max_log_wealth.min(700.0)) * (1.0 - ROUND)
    }

    /// True iff Ville's boundary `max_{s <= t} E_s >= 1 / alpha` has been crossed.
    #[must_use]
    pub fn rejected_at(&self, alpha: f64) -> bool {
        alpha.is_finite() && alpha > 0.0 && alpha < 1.0 && self.max_log_wealth >= -fs_math::det::ln(alpha) * (1.0 + ROUND)
    }

    /// Predictable plug-in betting fraction using ONLY past observations `0..t` (never peeking `X_t`).
    #[must_use]
    pub fn predictable_lambda(&self, cap_fraction: f64) -> f64 {
        let p0 = self.side.p0();
        let cap = self.side.strict_max_lambda() * cap_fraction.clamp(0.05, 0.90);
        // Laplace-smoothed predictable mean from strictly past steps `0..t`.
        let p_hat = (self.sum_x + p0) / ((self.steps as f64) + 1.0);
        let raw = match self.side {
            AlternativeSide::Upper { p0 } => {
                if p_hat <= p0 { 0.0 } else { (p_hat - p0) / (p0 * (1.0 - p0)) }
            }
            AlternativeSide::Lower { p0 } => {
                if p_hat >= p0 { 0.0 } else { (p0 - p_hat) / (p0 * (1.0 - p0)) }
            }
        };
        raw.clamp(0.0, cap)
    }

    /// Freeze predictable betting fraction `lambda` for the next independent `cluster` BEFORE
    /// observing `X_t`. Refuses duplicate clusters (`FCHEM-GYM-PSEUDOREPLICATION`) and invalid
    /// betting fractions that could yield `e_t <= 0`.
    pub fn commit_bet(&mut self, cluster: DependenceGroupRef, lambda: f64) -> Result<BetCommitment> {
        if self.seen_clusters.contains(&cluster) {
            return Err(Refusal::new(
                RefusalCode::Pseudoreplication,
                format!("duplicate dependence cluster `{}` offered to EProcess", cluster.display()),
                "Aggregate repeated rows within each DependenceGroupId into one cluster statistic before betting.",
            ));
        }
        let max_allowed = self.side.strict_max_lambda() * MAX_BET_FRACTION;
        if !lambda.is_finite() || lambda < 0.0 || lambda >= max_allowed {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!(
                    "betting fraction lambda={lambda} violates strict non-negativity domain [0, {:.6})",
                    self.side.strict_max_lambda()
                ),
                "Choose a predictable lambda strictly below 1/p0 (upper) or 1/(1-p0) (lower).",
            ));
        }
        let digest = commitment_digest(self.process_id, self.steps, cluster, lambda);
        self.pending_digest = Some(digest);
        Ok(BetCommitment {
            process_id: self.process_id,
            step_index: self.steps,
            cluster,
            lambda,
            digest,
        })
    }

    /// Consume `commitment` and update the E-process with bounded outcome `outcome_x in [0, 1]`.
    pub fn observe(&mut self, commitment: BetCommitment, outcome_x: f64) -> Result<EProcessStep> {
        if !outcome_x.is_finite() || !(0.0..=1.0).contains(&outcome_x) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("E-process outcome_x={outcome_x} must be finite and in [0, 1]"),
                "Supply a bounded loss/success statistic in [0, 1].",
            ));
        }
        let expected = commitment_digest(
            self.process_id,
            self.steps,
            commitment.cluster,
            commitment.lambda,
        );
        if commitment.process_id != self.process_id
            || commitment.step_index != self.steps
            || self.pending_digest != Some(expected)
            || commitment.digest != expected
        {
            return Err(Refusal::new(
                RefusalCode::PermissionExceeded,
                "mismatched, stale, or forged BetCommitment token rejected",
                "Call commit_bet(cluster, lambda) immediately before observe(token, x) for each step.",
            ));
        }
        if !self.seen_clusters.insert(commitment.cluster) {
            return Err(Refusal::new(
                RefusalCode::Pseudoreplication,
                format!("duplicate dependence cluster `{}`", commitment.cluster.display()),
                "Submit strictly one aggregated observation per DependenceGroupId.",
            ));
        }
        self.pending_digest = None;

        let gain = match self.side {
            AlternativeSide::Upper { p0 } => commitment.lambda * (outcome_x - p0),
            AlternativeSide::Lower { p0 } => commitment.lambda * (p0 - outcome_x),
        };
        // `1 + gain` carries an absolute error of a few ulps of `1 + |gain|`, whatever the size of the sum.
        let factor_e = 1.0 + gain - ROUND * (1.0 + gain.abs());
        if !factor_e.is_finite() || factor_e <= 0.0 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("non-positive E-factor {factor_e} violates Ville non-negativity"),
                "Tighten lambda strictly inside the valid domain.",
            ));
        }
        let step_log = fs_math::det::ln(factor_e);
        let slack = ROUND * (step_log.abs() + self.log_wealth.abs());
        self.log_wealth = self.log_wealth + step_log - slack;
        if self.log_wealth > self.max_log_wealth {
            self.max_log_wealth = self.log_wealth;
        }
        self.sum_x += outcome_x;
        let step_index = self.steps;
        self.steps += 1;

        Ok(EProcessStep {
            step_index,
            cluster: commitment.cluster,
            lambda: commitment.lambda,
            outcome_x,
            factor_e,
            log_wealth: self.log_wealth,
        })
    }
}
