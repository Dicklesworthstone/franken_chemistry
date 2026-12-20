//! Submodular Expected Information Gain (EIG) experiment selector for competing mechanism banks
//! (`GOAL-45`, `INV-CLM-12` / `EP-21`; FW-71.09).
//!
//! - Exact Shannon mutual information `EIG(S) = H(M) - E_y[H(M | y_S)]` over finite competing
//!   mechanism models `{M_1..M_K}` using deterministic `fs_math::det::ln`.
//! - Explicit optimality certificates:
//!   - Uniform unit costs -> `(1 - 1/e)` (Nemhauser-Wolsey-Fisher lazy greedy).
//!   - Non-uniform costs -> `0.5 * (1 - 1/e)` (Leskovec et al. 2007 CELF comparing cost-ratio
//!     greedy set against the best feasible single assay; NEVER falsely claims `1 - 1/e`!).
//! - When `max_e EIG({e}) < min_eig_eps`, emits typed [`EigSelectionVerdict::NoKnownIdentifyingAction`]
//!   naming the mechanism confusion set (`EP-21`).

use std::collections::BTreeSet;

use crate::refusal::{Refusal, RefusalCode, Result};

/// One candidate experiment with positive assay cost and discrete/quadrature likelihood rows
/// `likelihoods[model_idx][outcome_idx]` (each row summing to `1.0`).
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateExperiment {
    id: String,
    cost: f64,
    /// `likelihoods[k][r] = P(outcome r | mechanism M_k, experiment e)`
    likelihoods: Vec<Vec<f64>>,
}

impl CandidateExperiment {
    pub fn new(id: impl Into<String>, cost: f64, likelihoods: Vec<Vec<f64>>) -> Result<Self> {
        let id = id.into();
        if id.trim().is_empty() || !cost.is_finite() || cost <= 0.0 || likelihoods.is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "candidate experiment requires non-blank id, positive finite cost, and likelihood rows",
                "Declare each experiment's id, positive cost, and normalized likelihoods per mechanism.",
            ));
        }
        let n_out = likelihoods[0].len();
        if n_out == 0 || likelihoods.iter().any(|r| r.len() != n_out) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("experiment `{id}` has empty or ragged likelihood rows"),
                "Provide identical outcome support across all competing mechanisms.",
            ));
        }
        for (k, row) in likelihoods.iter().enumerate() {
            let mut sum = 0.0_f64;
            for &p in row {
                if !p.is_finite() || p < 0.0 {
                    return Err(Refusal::new(
                        RefusalCode::MissingAxis,
                        format!("experiment `{id}` mechanism {k} has invalid probability {p}"),
                        "Supply nonnegative finite likelihoods summing to 1.",
                    ));
                }
                sum += p;
            }
            if (sum - 1.0).abs() > 1e-6 {
                return Err(Refusal::new(
                    RefusalCode::MissingAxis,
                    format!("experiment `{id}` mechanism {k} likelihoods sum to {sum}, expected 1"),
                    "Normalize likelihood rows to sum to 1.",
                ));
            }
        }
        Ok(Self {
            id,
            cost,
            likelihoods,
        })
    }

    #[must_use] pub fn id(&self) -> &str { &self.id }
    #[must_use] pub const fn cost(&self) -> f64 { self.cost }
    #[must_use] pub fn likelihoods(&self) -> &[Vec<f64>] { &self.likelihoods }
}

/// Finite competing mechanism bank with prior weights `sum prior_k == 1`.
#[derive(Clone, Debug, PartialEq)]
pub struct MechanismBank {
    mechanism_ids: Vec<String>,
    priors: Vec<f64>,
    experiments: Vec<CandidateExperiment>,
}

impl MechanismBank {
    pub fn new(
        mechanism_ids: Vec<String>,
        priors: Vec<f64>,
        experiments: Vec<CandidateExperiment>,
    ) -> Result<Self> {
        let k = mechanism_ids.len();
        if k < 2 || priors.len() != k || experiments.is_empty() {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "mechanism bank requires >= 2 mechanisms, matching priors, and >= 1 candidate experiment",
                "Supply at least two competing mechanisms and candidate experiments.",
            ));
        }
        let sum: f64 = priors.iter().sum();
        if priors.iter().any(|&p| !p.is_finite() || p <= 0.0) || (sum - 1.0).abs() > 1e-6 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                format!("mechanism priors must be strictly positive and sum to 1 (got {sum})"),
                "Normalize positive prior weights.",
            ));
        }
        if experiments.iter().any(|e| e.likelihoods.len() != k) {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "every candidate experiment must provide one likelihood row per mechanism",
                "Align experiment likelihood rows with mechanism_ids.",
            ));
        }
        Ok(Self {
            mechanism_ids,
            priors,
            experiments,
        })
    }

    #[must_use] pub fn mechanism_ids(&self) -> &[String] { &self.mechanism_ids }
    #[must_use] pub fn experiments(&self) -> &[CandidateExperiment] { &self.experiments }

    /// Exact Expected Information Gain (nats) `I(M; Y_S)` for independent experiment subset `indices`.
    #[must_use]
    pub fn eig_nats(&self, indices: &[usize]) -> f64 {
        let h_prior = entropy_nats(&self.priors);
        if indices.is_empty() {
            return 0.0;
        }
        // Maintain distribution over posterior probability vectors via exact joint outcomes.
        // Start with a single branch carrying the prior weights `joint[m] = P(M=m, y_prefix)`.
        let mut branches: Vec<Vec<f64>> = vec![self.priors.clone()];
        for &e_idx in indices {
            let exp = &self.experiments[e_idx];
            let n_out = exp.likelihoods[0].len();
            let mut next = Vec::with_capacity(branches.len() * n_out);
            for br in &branches {
                for r in 0..n_out {
                    let child: Vec<f64> =
                        br.iter().zip(&exp.likelihoods).map(|(p, row)| p * row[r]).collect();
                    if child.iter().sum::<f64>() > 1e-18 {
                        next.push(child);
                    }
                }
            }
            branches = next;
        }
        let mut cond_h = 0.0_f64;
        for br in &branches {
            let py: f64 = br.iter().sum();
            if py > 1e-18 {
                let post: Vec<f64> = br.iter().map(|&v| v / py).collect();
                cond_h += py * entropy_nats(&post);
            }
        }
        (h_prior - cond_h).max(0.0)
    }
}

fn entropy_nats(probs: &[f64]) -> f64 {
    let mut h = 0.0_f64;
    for &p in probs {
        if p > 1e-18 {
            h -= p * fs_math::det::ln(p);
        }
    }
    h.max(0.0)
}

/// Exact approximation guarantee accompanying a submodular EIG selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OptimalityCertificate {
    /// Uniform assay costs: Nemhauser-Wolsey-Fisher guarantee `1 - 1/e ≈ 0.6321`.
    NemhauserWolseyFisher { factor: f64 },
    /// Non-uniform assay costs: Leskovec et al. (2007) CELF max(ratio-greedy, best-singleton)
    /// guarantee `0.5 * (1 - 1/e) ≈ 0.3161`.
    LeskovecCelfHalf { factor: f64 },
}

/// Selected experiment batch with exact EIG and approximation certificate.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectedPlan {
    experiment_ids: Vec<String>,
    total_cost: f64,
    expected_information_gain_nats: f64,
    certificate: OptimalityCertificate,
}

impl SelectedPlan {
    #[must_use] pub fn experiment_ids(&self) -> &[String] { &self.experiment_ids }
    #[must_use] pub const fn total_cost(&self) -> f64 { self.total_cost }
    #[must_use] pub const fn expected_information_gain_nats(&self) -> f64 { self.expected_information_gain_nats }
    #[must_use] pub const fn certificate(&self) -> OptimalityCertificate { self.certificate }
}

/// Typed irreducible-ambiguity refusal (`INV-CLM-12`, `EP-21`) when no candidate experiment
/// exceeds `min_eig_eps`.
#[derive(Clone, Debug, PartialEq)]
pub struct IrreducibleAmbiguity {
    confusion_set: Vec<String>,
    max_single_eig_nats: f64,
    threshold_eps: f64,
    missing_intervention: String,
}

impl IrreducibleAmbiguity {
    #[must_use] pub fn confusion_set(&self) -> &[String] { &self.confusion_set }
    #[must_use] pub const fn max_single_eig_nats(&self) -> f64 { self.max_single_eig_nats }
    #[must_use] pub const fn threshold_eps(&self) -> f64 { self.threshold_eps }
    #[must_use] pub fn missing_intervention(&self) -> &str { &self.missing_intervention }
}

/// Verdict of [`SubmodularEigSelector::select`].
#[derive(Clone, Debug, PartialEq)]
pub enum EigSelectionVerdict {
    Selected(SelectedPlan),
    NoKnownIdentifyingAction(IrreducibleAmbiguity),
}

/// Submodular lazy-greedy (CELF) EIG selector (`GOAL-45`).
#[derive(Clone, Debug)]
pub struct SubmodularEigSelector;

impl SubmodularEigSelector {
    /// Select a budget-feasible experiment subset maximizing EIG within `budget`, emitting
    /// `NoKnownIdentifyingAction` (`EP-21`) whenever `max_e EIG({e}) < min_eig_eps`.
    pub fn select(
        bank: &MechanismBank,
        budget: f64,
        min_eig_eps: f64,
    ) -> Result<EigSelectionVerdict> {
        if !budget.is_finite() || budget <= 0.0 || !min_eig_eps.is_finite() || min_eig_eps < 0.0 {
            return Err(Refusal::new(
                RefusalCode::MissingAxis,
                "selector requires positive finite budget and nonnegative min_eig_eps",
                "Supply a positive experiment budget and nonnegative EIG threshold.",
            ));
        }
        let exps = bank.experiments();
        let feasible_singles: Vec<(usize, f64)> = exps
            .iter()
            .enumerate()
            .filter(|(_, e)| e.cost <= budget + 1e-12)
            .map(|(i, _)| (i, bank.eig_nats(&[i])))
            .collect();
        let best_single = feasible_singles
            .iter()
            .copied()
            .max_by(|(ia, ga), (ib, gb)| ga.total_cmp(gb).then_with(|| ib.cmp(ia)));

        let Some((best_single_idx, best_single_eig)) = best_single else {
            return Ok(EigSelectionVerdict::NoKnownIdentifyingAction(
                IrreducibleAmbiguity {
                    confusion_set: bank.mechanism_ids().to_vec(),
                    max_single_eig_nats: 0.0,
                    threshold_eps: min_eig_eps,
                    missing_intervention: "No candidate experiment fits within the declared cost budget.".to_owned(),
                },
            ));
        };
        if best_single_eig < min_eig_eps {
            return Ok(EigSelectionVerdict::NoKnownIdentifyingAction(
                IrreducibleAmbiguity {
                    confusion_set: bank.mechanism_ids().to_vec(),
                    max_single_eig_nats: best_single_eig,
                    threshold_eps: min_eig_eps,
                    missing_intervention: "All candidate observables yield identical/near-identical likelihoods across competing mechanisms; design a new orthogonal intervention.".to_owned(),
                },
            ));
        }

        let first_cost = exps[0].cost;
        let uniform_cost = exps.iter().all(|e| (e.cost - first_cost).abs() <= 1e-12);
        let one_minus_inv_e = 1.0 - fs_math::det::exp(-1.0);

        // Lazy greedy (CELF) with cost-ratio priority (reduces to unit-gain greedy under uniform costs).
        let mut chosen: Vec<usize> = Vec::new();
        let mut used: BTreeSet<usize> = BTreeSet::new();
        let mut spent = 0.0_f64;
        let mut cur_eig = 0.0_f64;
        // Upper-bound marginal density cache `(idx, upper_bound_gain_per_cost, evaluated_at_step)`.
        let mut bounds: Vec<(usize, f64, usize)> = feasible_singles
            .iter()
            .map(|&(i, g)| (i, g / exps[i].cost, 0))
            .collect();

        loop {
            let mut best_cand: Option<(usize, f64, f64)> = None;
            // Sort descending by cached upper bound (tie-break deterministically by index).
            bounds.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            for entry in &mut bounds {
                let (idx, ub_ratio, eval_step) = *entry;
                if used.contains(&idx) || spent + exps[idx].cost > budget + 1e-12 {
                    continue;
                }
                if let Some((_, best_ratio, _)) = best_cand
                    && ub_ratio <= best_ratio
                {
                    break;
                }
                let gain = if eval_step == chosen.len() {
                    ub_ratio * exps[idx].cost
                } else {
                    let mut trial = chosen.clone();
                    trial.push(idx);
                    let g = (bank.eig_nats(&trial) - cur_eig).max(0.0);
                    *entry = (idx, g / exps[idx].cost, chosen.len());
                    g
                };
                let ratio = gain / exps[idx].cost;
                if gain > 1e-15 && best_cand.is_none_or(|(_, br, _)| ratio > br) {
                    best_cand = Some((idx, ratio, gain));
                }
            }
            let Some((pick, _, gain)) = best_cand else {
                break;
            };
            used.insert(pick);
            chosen.push(pick);
            spent += exps[pick].cost;
            cur_eig += gain;
        }

        if uniform_cost {
            return Ok(EigSelectionVerdict::Selected(SelectedPlan {
                experiment_ids: chosen.iter().map(|&i| exps[i].id.clone()).collect(),
                total_cost: spent,
                expected_information_gain_nats: cur_eig,
                certificate: OptimalityCertificate::NemhauserWolseyFisher {
                    factor: one_minus_inv_e,
                },
            }));
        }

        // Non-uniform costs: CELF compares cost-ratio greedy set vs. best feasible singleton.
        let cert = OptimalityCertificate::LeskovecCelfHalf {
            factor: 0.5 * one_minus_inv_e,
        };
        if best_single_eig > cur_eig {
            Ok(EigSelectionVerdict::Selected(SelectedPlan {
                experiment_ids: vec![exps[best_single_idx].id.clone()],
                total_cost: exps[best_single_idx].cost,
                expected_information_gain_nats: best_single_eig,
                certificate: cert,
            }))
        } else {
            Ok(EigSelectionVerdict::Selected(SelectedPlan {
                experiment_ids: chosen.iter().map(|&i| exps[i].id.clone()).collect(),
                total_cost: spent,
                expected_information_gain_nats: cur_eig,
                certificate: cert,
            }))
        }
    }
}
