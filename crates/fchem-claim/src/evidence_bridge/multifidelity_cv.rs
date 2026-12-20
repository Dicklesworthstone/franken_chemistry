//! Coupled Multi-Fidelity Control Variate estimator (`MultiFidelityControlVariate`; FW-72.09, Family 18).
//!
//! Combines `M_H` coupled high/low-fidelity evaluations `(H_i, L_i)` on identical seeds/specimens
//! with `M_E` extra independent low-fidelity evaluations (`M_L = M_H + M_E`). Uses leave-one-out
//! cross-fitted control-variate weights `beta_{-i} = (M_E / M_L) * cov_{-i} / var_{L,-i}`, and falls back to plain
//! high-fidelity (`alpha = 0`) for every pair when `M_H < MIN_COUPLED_SAMPLES`, and for pair `i` when
//! `|rho_hat_{-i}| < min_abs_rho`.
//!
//! For independent pairs the estimator has zero finite-sample bias, because pair `i`'s weight and its fallback both
//! depend on the other pairs alone. Deciding the fallback on the correlation of the whole sample would break that:
//! the decision would depend on the values it then averages.

use std::collections::BTreeSet;

use crate::refusal::{Refusal, RefusalCode, Result};

/// Minimum coupled high/low samples required before engaging variance reduction.
pub const MIN_COUPLED_SAMPLES: usize = 8;
/// Default minimum empirical `|rho|` of the other pairs, below which a pair falls back to `alpha = 0`.
pub const DEFAULT_MIN_ABS_RHO: f64 = 0.30;

/// One coupled evaluation pair `(high, low)` sharing the exact same seed/specimen.
#[derive(Clone, Debug, PartialEq)]
pub struct CoupledSample {
    high: f64,
    low: f64,
    seed_tag: String,
}

impl CoupledSample {
    pub fn new(high: f64, low: f64, seed_tag: impl Into<String>) -> Result<Self> {
        let tag = seed_tag.into();
        if !high.is_finite() || !low.is_finite() || tag.trim().is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "coupled sample requires finite high/low values and a non-blank seed_tag",
                "Pair each high-fidelity run with its same-seed cheap rung output.",
            ));
        }
        Ok(Self { high, low, seed_tag: tag })
    }

    #[must_use] pub const fn high(&self) -> f64 { self.high }
    #[must_use] pub const fn low(&self) -> f64 { self.low }
    #[must_use] pub fn seed_tag(&self) -> &str { &self.seed_tag }
}

/// Output of [`MultiFidelityControlVariate::estimate`]; strictly `Estimated` authority.
#[derive(Clone, Debug, PartialEq)]
pub struct ControlVariateSummary {
    estimate: f64,
    plain_high_mean: f64,
    low_total_mean: f64,
    effective_alpha: f64,
    empirical_rho: f64,
    variance_reduction_factor: f64,
    fallback_pairs: usize,
    m_high: usize,
    m_low: usize,
}

impl ControlVariateSummary {
    #[must_use] pub const fn estimate(&self) -> f64 { self.estimate }
    #[must_use] pub const fn plain_high_mean(&self) -> f64 { self.plain_high_mean }
    #[must_use] pub const fn low_total_mean(&self) -> f64 { self.low_total_mean }
    #[must_use] pub const fn effective_alpha(&self) -> f64 { self.effective_alpha }
    #[must_use] pub const fn empirical_rho(&self) -> f64 { self.empirical_rho }
    #[must_use] pub const fn variance_reduction_factor(&self) -> f64 { self.variance_reduction_factor }
    /// Pairs averaged without the control variate.
    #[must_use] pub const fn fallback_pairs(&self) -> usize { self.fallback_pairs }
    /// Whether every pair fell back, so the estimate is the plain high-fidelity mean.
    #[must_use] pub const fn used_fallback(&self) -> bool { self.fallback_pairs == self.m_high }
    #[must_use] pub const fn m_high(&self) -> usize { self.m_high }
    #[must_use] pub const fn m_low(&self) -> usize { self.m_low }
}

/// Cross-fitted coupled multi-fidelity control-variate estimator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiFidelityControlVariate {
    min_abs_rho: f64,
    min_coupled: usize,
}

impl Default for MultiFidelityControlVariate {
    fn default() -> Self {
        Self {
            min_abs_rho: DEFAULT_MIN_ABS_RHO,
            min_coupled: MIN_COUPLED_SAMPLES,
        }
    }
}

fn cov_var_rho(samples: &[CoupledSample], skip: Option<usize>) -> (f64, f64, f64) {
    let mut n = 0usize;
    let (mut sum_h, mut sum_l) = (0.0f64, 0.0f64);
    for (i, s) in samples.iter().enumerate() {
        if skip == Some(i) { continue; }
        sum_h += s.high;
        sum_l += s.low;
        n += 1;
    }
    if n < 2 {
        return (0.0, 0.0, 0.0);
    }
    let nf = n as f64;
    let (mh, ml) = (sum_h / nf, sum_l / nf);
    let (mut shh, mut sll, mut shl) = (0.0f64, 0.0f64, 0.0f64);
    for (i, s) in samples.iter().enumerate() {
        if skip == Some(i) { continue; }
        let dh = s.high - mh;
        let dl = s.low - ml;
        shh += dh * dh;
        sll += dl * dl;
        shl += dh * dl;
    }
    let denom = (n - 1) as f64;
    let var_h = shh / denom;
    let var_l = sll / denom;
    let cov = shl / denom;
    let rho = if var_h > 0.0 && var_l > 0.0 {
        (cov / fs_math::det::sqrt(var_h * var_l)).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    (cov, var_l, rho)
}

impl MultiFidelityControlVariate {
    pub fn new(min_abs_rho: f64, min_coupled: usize) -> Result<Self> {
        if !min_abs_rho.is_finite() || !(0.0..=1.0).contains(&min_abs_rho) || min_coupled < 3 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "invalid MLMC threshold: require 0 <= min_abs_rho <= 1 and min_coupled >= 3",
                "Use default min_abs_rho = 0.30 and min_coupled >= 8.",
            ));
        }
        Ok(Self { min_abs_rho, min_coupled })
    }

    /// Estimate `E[H]` using cross-fitted coupled control variates over `coupled` pairs and
    /// independent `extra_low` cheap evaluations.
    pub fn estimate(
        &self,
        coupled: &[CoupledSample],
        extra_low: &[f64],
    ) -> Result<ControlVariateSummary> {
        if coupled.is_empty() || !extra_low.iter().all(|x| x.is_finite()) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "MLMC requires non-empty coupled pairs and finite extra low-fidelity evaluations",
                "Supply finite coupled pairs and finite extra low-fidelity samples.",
            ));
        }
        let mut seen = BTreeSet::new();
        if let Some(twice) = coupled.iter().find(|s| !seen.insert(s.seed_tag())) {
            return Err(Refusal::new(
                RefusalCode::Pseudoreplication,
                format!("coupled pair `{}` appears twice", twice.seed_tag()),
                "Supply each seed or specimen once: a repeated pair would help to set its own weight.",
            ));
        }
        let m_h = coupled.len();
        let m_e = extra_low.len();
        let m_l = m_h + m_e;
        let plain_high_mean = coupled.iter().map(|s| s.high).sum::<f64>() / (m_h as f64);
        let low_coupled_sum: f64 = coupled.iter().map(|s| s.low).sum();
        let extra_low_sum: f64 = extra_low.iter().sum();
        let low_total_mean = (low_coupled_sum + extra_low_sum) / (m_l as f64);
        let (_, _, full_rho) = cov_var_rho(coupled, None);

        // Too few pairs, or nothing to correct with. Neither depends on the sampled values.
        if m_h < self.min_coupled || m_e == 0 {
            return Ok(ControlVariateSummary {
                estimate: plain_high_mean,
                plain_high_mean,
                low_total_mean,
                effective_alpha: 0.0,
                empirical_rho: full_rho,
                variance_reduction_factor: 1.0,
                fallback_pairs: m_h,
                m_high: m_h,
                m_low: m_l,
            });
        }

        // Leave-one-out cross-fitted unbiased control variate:
        //   Z_i = H_i - ((M_E / M_L) * alpha_{-i}) * (L_i - mean(extra_low))
        // Because alpha_{-i} depends only on pairs {k != i}, it is independent of both L_i and extra_low,
        // giving E[Z_i] == E[H] identically for every finite M_H >= 3.
        let extra_low_mean = extra_low_sum / (m_e as f64);
        let ratio_e = (m_e as f64) / (m_l as f64);
        let mut z_sum = 0.0f64;
        let mut alpha_sum = 0.0f64;
        let mut fallback_pairs = 0usize;
        for (i, s) in coupled.iter().enumerate() {
            let (cov_i, var_l_i, rho_i) = cov_var_rho(coupled, Some(i));
            let alpha_i = if var_l_i > 0.0 && rho_i.abs() >= self.min_abs_rho {
                cov_i / var_l_i
            } else {
                fallback_pairs += 1;
                0.0
            };
            alpha_sum += alpha_i;
            z_sum += s.high - (ratio_e * alpha_i) * (s.low - extra_low_mean);
        }
        let estimate = z_sum / (m_h as f64);
        let effective_alpha = alpha_sum / (m_h as f64);
        let vrf = if fallback_pairs == m_h { 1.0 } else { (1.0 - full_rho * full_rho * ratio_e).clamp(0.0, 1.0) };
        Ok(ControlVariateSummary {
            estimate,
            plain_high_mean,
            low_total_mean,
            effective_alpha,
            empirical_rho: full_rho,
            variance_reduction_factor: vrf,
            fallback_pairs,
            m_high: m_h,
            m_low: m_l,
        })
    }
}
