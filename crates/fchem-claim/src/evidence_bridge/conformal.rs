//! Cluster-exchangeable conformal risk bounds (Angelopoulos-Bates-Candès 2022) and reconciled
//! `Detect-Calibrate-Bound` regime-shift monitoring (`25-COMPOSITION-COMPATIBILITY-MATRIX`;
//! FW-71.09, A4-7).
//!
//! - Exact finite-sample order statistic `k = ceil((n + 1) * (1 - alpha))` over `n` distinct
//!   [`DependenceGroupRef`] calibration cluster residuals.
//! - When `k > n` (e.g. `n = 10, alpha = 0.05` -> `k = 11 > 10`), NEVER clamps to `max(r)`:
//!   refuses `FCHEM-CLM-INSUFFICIENT-CLUSTERS` (finite-sample threshold is $+\infty$).
//! - Refuses uncovered selection policies or mismatched exchangeability frames with
//!   `FCHEM-CLM-SELECTION-NOT-COVERED` (`NL-71`).

use std::collections::BTreeSet;

use super::eprocess::{AlternativeSide, EProcess, ROUND};
use crate::permission::stats::upper_tail;
use crate::refs::DependenceGroupRef;
use crate::refusal::{Refusal, RefusalCode, Result};

/// Selection policy under which a conformal prediction query is made (`NL-71`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SelectionPolicyTag {
    RandomFromFrame,
    PreNamed,
    OptimizerSelected,
}

/// Exchangeability frame and permitted selection policies for a conformal bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExchangeabilityScope {
    frame_label: String,
    permitted_policies: BTreeSet<SelectionPolicyTag>,
}

impl ExchangeabilityScope {
    pub fn new(
        frame_label: impl Into<String>,
        policies: impl IntoIterator<Item = SelectionPolicyTag>,
    ) -> Result<Self> {
        let frame_label = frame_label.into();
        let permitted_policies: BTreeSet<SelectionPolicyTag> = policies.into_iter().collect();
        if frame_label.trim().is_empty() || permitted_policies.is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "exchangeability scope requires a non-blank frame_label and at least one policy",
                "Declare the calibration frame and permitted selection policies explicitly.",
            ));
        }
        Ok(Self {
            frame_label,
            permitted_policies,
        })
    }

    #[must_use] pub fn frame_label(&self) -> &str { &self.frame_label }
    #[must_use] pub fn permits(&self, policy: SelectionPolicyTag) -> bool { self.permitted_policies.contains(&policy) }
}

/// One cluster-aggregated nonconformity residual bound to its independent [`DependenceGroupRef`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClusterResidual {
    cluster: DependenceGroupRef,
    residual: f64,
}

impl ClusterResidual {
    pub fn new(cluster: DependenceGroupRef, residual: f64) -> Result<Self> {
        if !residual.is_finite() || residual < 0.0 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("nonconformity residual {residual} must be finite and >= 0"),
                "Supply finite nonnegative cluster-level nonconformity scores.",
            ));
        }
        Ok(Self { cluster, residual })
    }

    #[must_use] pub const fn cluster(&self) -> DependenceGroupRef { self.cluster }
    #[must_use] pub const fn residual(&self) -> f64 { self.residual }
}

/// Exact finite-sample cluster-exchangeable conformal risk bound (`Estimated` authority).
#[derive(Clone, Debug, PartialEq)]
pub struct ConformalBound {
    quantile: f64,
    alpha: f64,
    order_index_k: usize,
    calibration_clusters: usize,
    frame_label: String,
}

impl ConformalBound {
    #[must_use] pub const fn quantile(&self) -> f64 { self.quantile }
    #[must_use] pub const fn alpha(&self) -> f64 { self.alpha }
    #[must_use] pub const fn order_index_k(&self) -> usize { self.order_index_k }
    #[must_use] pub const fn calibration_clusters(&self) -> usize { self.calibration_clusters }
    #[must_use] pub fn frame_label(&self) -> &str { &self.frame_label }
}

/// Compute exact finite-sample cluster-exchangeable conformal quantile `r_{(k)}` with
/// `k = ceil((n + 1) * (1 - alpha))`. Refuses duplicate clusters, uncovered selection policies,
/// mismatched frames, and `k > n` (`FCHEM-CLM-INSUFFICIENT-CLUSTERS` — never clamps to `max`).
pub fn conformal_risk_bound(
    calibration: &[ClusterResidual],
    alpha: f64,
    cal_scope: &ExchangeabilityScope,
    query_frame: &str,
    query_policy: SelectionPolicyTag,
) -> Result<ConformalBound> {
    if !alpha.is_finite() || alpha <= 0.0 || alpha >= 1.0 {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("conformal risk level alpha={alpha} must lie strictly in (0, 1)"),
            "Choose alpha in (0, 1), e.g. 0.05 or 0.10.",
        ));
    }
    if cal_scope.frame_label() != query_frame || !cal_scope.permits(query_policy) {
        return Err(Refusal::new(
            RefusalCode::SelectionNotCovered,
            format!(
                "conformal query (frame={query_frame:?}, policy={query_policy:?}) is not covered by calibration scope {:?}",
                cal_scope.frame_label()
            ),
            "Acquire selected-candidate confirmation or recalibrate within the target frame/selection policy (NL-71).",
        ));
    }
    let mut seen = BTreeSet::new();
    let mut scores = Vec::with_capacity(calibration.len());
    for c in calibration {
        if !seen.insert(c.cluster) {
            return Err(Refusal::new(
                RefusalCode::Pseudoreplication,
                format!("duplicate calibration cluster `{}`", c.cluster.display()),
                "Aggregate within each DependenceGroupId before conformal calibration.",
            ));
        }
        scores.push(c.residual);
    }
    let n = scores.len();
    let k = (((n + 1) as f64) * (1.0 - alpha)).ceil() as usize;
    if k == 0 || k > n {
        return Err(Refusal::new(
            RefusalCode::InsufficientClusters,
            format!(
                "conformal order index k={k} exceeds calibration clusters n={n} at alpha={alpha} (finite-sample bound is +inf)"
            ),
            "Acquire additional independent calibration clusters so ceil((n+1)*(1-alpha)) <= n.",
        ));
    }
    scores.sort_by(f64::total_cmp);
    Ok(ConformalBound {
        quantile: scores[k - 1],
        alpha,
        order_index_k: k,
        calibration_clusters: n,
        frame_label: cal_scope.frame_label().to_owned(),
    })
}

/// The miss rate that a threshold set at the `k`-th of `n` calibration residuals exceeds with probability at most
/// `delta` over the draw of the calibration set.
///
/// The miss rate of a calibrated threshold is itself random: for independent residuals it is at most
/// `Beta(n + 1 - k, k)` distributed (equal to it when the residuals are continuous), so about half of all calibration
/// sets miss more often than `alpha` with no shift at all. `P[Beta(n + 1 - k, k) > p] = P[Bin(n, p) <= n - k]`, which
/// falls as `p` grows; bisection returns the upper end of the last bracket.
fn calibrated_miss_rate(n: usize, k: usize, delta: f64) -> Result<f64> {
    let (Ok(units), Ok(order)) = (u32::try_from(n), u32::try_from(k)) else {
        return Err(Refusal::new(
            RefusalCode::MissingAxis,
            format!("{n} calibration clusters exceed the supported count"),
            "Calibrate on at most u32::MAX clusters.",
        ));
    };
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        // P[Bin(n, mid) <= n - k] = P[Bin(n, 1 - mid) >= k]; the factor keeps the sum's rounding on the safe side.
        if upper_tail(units, order, 1.0 - mid) <= delta * (1.0 - 1e-9) {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(hi)
}

/// Active regime state of [`DetectCalibrateBound`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegimeMonitorState {
    Active,
    Recalibrating,
}

/// Reconciled `Detect-Calibrate-Bound` sequential monitor (`25-COMPOSITION-COMPATIBILITY-MATRIX`,
/// A4-7): pairs an anytime-valid exceedance E-process (detecting resin-lot / distribution shifts) with automatic
/// `FCHEM-CLM-OUT-OF-REGIME` gating during recalibration and fresh post-shift conformal re-bounding once
/// `min_recal_clusters` arrive.
///
/// While clusters stay independent and identically distributed, each regime epoch raises a false alarm with
/// probability at most `alpha_detect`, however long it is watched. Half of that level covers a calibration set whose
/// threshold misses more often than `null_miss_rate`, and half covers Ville's inequality at that rate. Testing
/// against `alpha_cov` itself would not do: the threshold's own miss rate is above `alpha_cov` about half the time.
#[derive(Clone, Debug)]
pub struct DetectCalibrateBound {
    alpha_cov: f64,
    alpha_detect: f64,
    min_recal_clusters: usize,
    scope: ExchangeabilityScope,
    active_bound: ConformalBound,
    detector: EProcess,
    /// Shiryaev-Roberts mixture accumulator `W_t = sum_{tau=1}^t pi(tau) prod_{i=tau}^t e_i`
    /// with proper prior `pi(tau) = 1 / (tau * (tau + 1))` (sum_{tau >= 1} pi(tau) == 1), rounded down.
    /// When the threshold's miss rate is at most `null_miss_rate`, the mixture `M_t = W_t + 1 / (t + 1)` is a
    /// nonnegative supermartingale with `M_0 = 1`, so `P(exists t >= 1: M_t >= 1/a) <= a` (Ville), and an abrupt
    /// shift after a stationary run of length t is detected in O(log t) steps.
    mixture_weight_sum: f64,
    active_steps: u64,
    regime_epoch: u64,
    state: RegimeMonitorState,
    recal_buffer: Vec<ClusterResidual>,
    seen_clusters: BTreeSet<DependenceGroupRef>,
}

impl DetectCalibrateBound {
    /// Initialize monitor from an already-validated initial calibration set.
    pub fn new(
        initial_cal: &[ClusterResidual],
        alpha_cov: f64,
        alpha_detect: f64,
        scope: ExchangeabilityScope,
    ) -> Result<Self> {
        if !alpha_detect.is_finite() || alpha_detect <= 0.0 || alpha_detect >= 1.0 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("alpha_detect={alpha_detect} must lie in (0, 1)"),
                "Choose a finite detection significance level in (0, 1).",
            ));
        }
        let policy = if scope.permits(SelectionPolicyTag::RandomFromFrame) {
            SelectionPolicyTag::RandomFromFrame
        } else if scope.permits(SelectionPolicyTag::PreNamed) {
            SelectionPolicyTag::PreNamed
        } else {
            SelectionPolicyTag::OptimizerSelected
        };
        let active_bound = conformal_risk_bound(
            initial_cal,
            alpha_cov,
            &scope,
            scope.frame_label(),
            policy,
        )?;
        let min_recal_clusters = (1.0 / alpha_cov).ceil() as usize;
        let detector = Self::detector_for(1, &active_bound, alpha_detect)?;
        let seen_clusters = initial_cal.iter().map(ClusterResidual::cluster).collect();
        Ok(Self {
            alpha_cov,
            alpha_detect,
            min_recal_clusters,
            scope,
            active_bound,
            detector,
            mixture_weight_sum: 0.0,
            active_steps: 0,
            regime_epoch: 1,
            state: RegimeMonitorState::Active,
            recal_buffer: Vec::new(),
            seen_clusters,
        })
    }

    /// The exceedance test for one epoch, at the miss rate its threshold exceeds with probability `alpha_detect / 2`.
    fn detector_for(epoch: u64, bound: &ConformalBound, alpha_detect: f64) -> Result<EProcess> {
        let p0 = calibrated_miss_rate(
            bound.calibration_clusters(),
            bound.order_index_k(),
            0.5 * alpha_detect,
        )?;
        EProcess::new(epoch, AlternativeSide::Upper { p0 })
    }

    /// The miss rate a shift must exceed in this epoch; it falls towards `alpha_cov` as calibration clusters are added.
    #[must_use] pub const fn null_miss_rate(&self) -> f64 { self.detector.side().p0() }
    #[must_use] pub const fn state(&self) -> RegimeMonitorState { self.state }
    #[must_use] pub const fn regime_epoch(&self) -> u64 { self.regime_epoch }

    /// Query the current conformal threshold; refuses `FCHEM-CLM-OUT-OF-REGIME` while recalibrating!
    pub fn current_bound(&self, query_policy: SelectionPolicyTag) -> Result<&ConformalBound> {
        if !self.scope.permits(query_policy) {
            return Err(Refusal::new(
                RefusalCode::SelectionNotCovered,
                format!("query policy {query_policy:?} not permitted by monitor scope"),
                "Use an admitted selection policy.",
            ));
        }
        if self.state == RegimeMonitorState::Recalibrating {
            return Err(Refusal::new(
                RefusalCode::OutOfRegime,
                format!(
                    "regime shift detected (epoch {}); recalibrating ({}/{} new clusters)",
                    self.regime_epoch,
                    self.recal_buffer.len(),
                    self.min_recal_clusters
                ),
                "Collect independent post-shift calibration clusters before issuing new conformal bounds.",
            ));
        }
        Ok(&self.active_bound)
    }

    /// Observe one new independent cluster residual. Returns `Ok(covered)` when active and in-regime,
    /// or `Err(FCHEM-CLM-OUT-OF-REGIME)` on shift detection and throughout recalibration until
    /// `min_recal_clusters` have restored a valid finite-sample conformal bound. Refuses any
    /// previously observed or calibrated `DependenceGroupRef` with `FCHEM-GYM-PSEUDOREPLICATION`
    /// without mutating monitor or recalibration state.
    pub fn observe_cluster(&mut self, obs: ClusterResidual) -> Result<bool> {
        if self.seen_clusters.contains(&obs.cluster()) {
            return Err(Refusal::new(
                RefusalCode::Pseudoreplication,
                format!(
                    "duplicate dependence cluster `{}` offered to DetectCalibrateBound",
                    obs.cluster().display()
                ),
                "Aggregate repeated rows within each DependenceGroupId into one cluster residual before monitoring or recalibrating.",
            ));
        }
        match self.state {
            RegimeMonitorState::Active => {
                let covered = obs.residual() <= self.active_bound.quantile();
                let miss = if covered { 0.0 } else { 1.0 };
                // Fixed bet at half the admissible maximum, so it cannot depend on `miss`.
                let lam = self.detector.side().strict_max_lambda() * 0.5;
                let token = self.detector.commit_bet(obs.cluster(), lam)?;
                let step_rec = self.detector.observe(token, miss)?;
                self.seen_clusters.insert(obs.cluster());
                self.active_steps += 1;
                let t = self.active_steps as f64;
                let pi_t = 1.0 / (t * (t + 1.0));
                self.mixture_weight_sum =
                    step_rec.factor_e() * (self.mixture_weight_sum + pi_t) * (1.0 - ROUND);
                let mixture_e = (self.mixture_weight_sum + 1.0 / (t + 1.0)) * (1.0 - ROUND);
                let boundary = 2.0 / self.alpha_detect;
                if mixture_e >= boundary {
                    self.state = RegimeMonitorState::Recalibrating;
                    self.recal_buffer.clear();
                    self.recal_buffer.push(obs);
                    return Err(Refusal::new(
                        RefusalCode::OutOfRegime,
                        format!(
                            "shift detected at cluster `{}` (M_t={mixture_e:.2} >= {boundary:.2}); entering recalibration",
                            obs.cluster().display()
                        ),
                        "Accumulate new-regime independent clusters for conformal recalibration.",
                    ));
                }
                Ok(covered)
            }
            RegimeMonitorState::Recalibrating => {
                self.seen_clusters.insert(obs.cluster());
                self.recal_buffer.push(obs);
                if self.recal_buffer.len() >= self.min_recal_clusters {
                    let policy = if self.scope.permits(SelectionPolicyTag::RandomFromFrame) {
                        SelectionPolicyTag::RandomFromFrame
                    } else if self.scope.permits(SelectionPolicyTag::PreNamed) {
                        SelectionPolicyTag::PreNamed
                    } else {
                        SelectionPolicyTag::OptimizerSelected
                    };
                    match conformal_risk_bound(
                        &self.recal_buffer,
                        self.alpha_cov,
                        &self.scope,
                        self.scope.frame_label(),
                        policy,
                    ) {
                        Ok(new_bound) => {
                            self.detector = Self::detector_for(
                                self.regime_epoch + 1,
                                &new_bound,
                                self.alpha_detect,
                            )?;
                            self.active_bound = new_bound;
                            self.regime_epoch += 1;
                            self.mixture_weight_sum = 0.0;
                            self.active_steps = 0;
                            self.recal_buffer.clear();
                            self.state = RegimeMonitorState::Active;
                            return Ok(obs.residual() <= self.active_bound.quantile());
                        }
                        Err(r) if r.code == RefusalCode::InsufficientClusters => {}
                        Err(r) => return Err(r),
                    }
                }
                Err(Refusal::new(
                    RefusalCode::OutOfRegime,
                    format!(
                        "recalibrating new regime ({}/{} clusters)",
                        self.recal_buffer.len(),
                        self.min_recal_clusters
                    ),
                    "Continue acquiring independent post-shift clusters.",
                ))
            }
        }
    }
}
