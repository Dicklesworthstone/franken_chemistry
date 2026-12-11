//! Isotropic Monte Carlo NPT barostat with exact `N·ln(V'/V)` Jacobian and exact Hastings ratio
//! for symmetric and asymmetric volume proposals (`BD-402.02`; plan §17.1, §48.5 `G-VV-CG2-61`).
//!
//! Pure std-only `f64` implementation with `#![forbid(unsafe_code)]` and zero `#[allow]`:
//! - Target NPT density: `π(V, s^N) ∝ V^N * exp(-β [U(V^{1/3} s^N) + P V])`.
//! - Ideal gas (`U ≡ 0`): `p(V) = Gamma(shape = N + 1, scale = k_BT / P)`, so
//!   `⟨V⟩ = (N + 1) k_BT / P` and `Var(V) = (N + 1) (k_BT / P)^2`.
//! - Explicitly decomposes every trial acceptance exponent into:
//!   1. `log_boltzmann = -β * (ΔU + P * (V' - V))`
//!   2. `log_jacobian  = N * ln(V' / V)` (omission is `PD-168`)
//!   3. `log_hastings  = ln(q(V' -> V) / q(V -> V'))` (omission on asymmetric proposals is `PD-545`)
//! - Always starts as `SamplerStatus::Unverified` until `BD-402.09` records an OC-envelope pass.

#![forbid(unsafe_code)]

use std::fmt;

use crate::checkpoint::{BarostatState, MdCheckpoint};
use crate::csvr::{SamplerStatus, draw_standard_normal};
use crate::log::SplitMix64;
use crate::system::wrap_coord;

/// Volume proposal kernel for [`McBarostat`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProposalMode {
    /// Default (§48.5 / `BD-402.02` `[U: default ln V]`): uniform step in `ln V`,
    /// `ln V' = ln V + U(-max_delta_ln_v, +max_delta_ln_v)`.
    /// Because `q(V -> V') = 1 / (2 δ V')`, the exact Hastings ratio is `ln(q(V'->V)/q(V->V')) = ln(V'/V)`.
    LogVolume { max_delta_ln_v: f64 },
    /// Symmetric uniform step in linear volume `V`: `V' = V + U(-max_delta_v, +max_delta_v)`.
    /// Exact Hastings ratio is `0.0` (rejected whenever `V' <= 0`).
    LinearVolume { max_delta_v: f64 },
    /// Strictly asymmetric proposal with positive support on all `(0, ∞)`:
    /// `ln V' = ln V + bias + sigma * Z`, `Z ~ N(0, 1)`, `bias != 0`.
    /// Exact Hastings ratio: `ln(q(V'->V)/q(V->V')) = Δ * (1 - 2 * bias / sigma^2)` where `Δ = ln(V'/V)`.
    BiasedLogNormal { bias: f64, sigma: f64 },
}

impl ProposalMode {
    /// Canonical string label for convention vectors and logs.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::LogVolume { .. } => "ln-V",
            Self::LinearVolume { .. } => "linear-V",
            Self::BiasedLogNormal { .. } => "biased-ln-V",
        }
    }

    /// Primary move-width parameter recorded in [`crate::csvr::ConventionVector`].
    #[must_use]
    pub const fn width_param(self) -> f64 {
        match self {
            Self::LogVolume { max_delta_ln_v } => max_delta_ln_v,
            Self::LinearVolume { max_delta_v } => max_delta_v,
            Self::BiasedLogNormal { sigma, .. } => sigma,
        }
    }

    /// Validate proposal parameters.
    pub fn validate(self) -> Result<(), BarostatError> {
        match self {
            Self::LogVolume { max_delta_ln_v } => {
                if max_delta_ln_v.is_finite() && max_delta_ln_v > 0.0 {
                    Ok(())
                } else {
                    Err(BarostatError::InvalidParameter(format!(
                        "max_delta_ln_v must be positive and finite, got {max_delta_ln_v}"
                    )))
                }
            }
            Self::LinearVolume { max_delta_v } => {
                if max_delta_v.is_finite() && max_delta_v > 0.0 {
                    Ok(())
                } else {
                    Err(BarostatError::InvalidParameter(format!(
                        "max_delta_v must be positive and finite, got {max_delta_v}"
                    )))
                }
            }
            Self::BiasedLogNormal { bias, sigma } => {
                if bias.is_finite() && sigma.is_finite() && sigma > 0.0 {
                    Ok(())
                } else {
                    Err(BarostatError::InvalidParameter(format!(
                        "BiasedLogNormal requires finite bias and sigma > 0, got ({bias}, {sigma})"
                    )))
                }
            }
        }
    }

    /// Propose a candidate volume `V'` from `v_old > 0` using `rng`.
    /// Returns `None` if a linear proposal hits `V' <= 0` (immediate rejection).
    pub fn propose(self, v_old: f64, rng: &mut SplitMix64) -> Option<f64> {
        match self {
            Self::LogVolume { max_delta_ln_v } => {
                let delta = rng.range_f64(-max_delta_ln_v, max_delta_ln_v);
                Some(v_old * delta.exp())
            }
            Self::LinearVolume { max_delta_v } => {
                let v_new = v_old + rng.range_f64(-max_delta_v, max_delta_v);
                (v_new > 0.0 && v_new.is_finite()).then_some(v_new)
            }
            Self::BiasedLogNormal { bias, sigma } => {
                let z = draw_standard_normal(rng);
                let delta = bias + sigma * z;
                let v_new = v_old * delta.exp();
                (v_new > 0.0 && v_new.is_finite()).then_some(v_new)
            }
        }
    }

    /// Exact proposal density `q(v_from -> v_to)` in linear volume space `V`, or `0.0` outside support.
    #[must_use]
    pub fn proposal_density(self, v_from: f64, v_to: f64) -> f64 {
        if !(v_from > 0.0 && v_to > 0.0 && v_from.is_finite() && v_to.is_finite()) {
            return 0.0;
        }
        match self {
            Self::LogVolume { max_delta_ln_v } => {
                let delta = (v_to / v_from).ln();
                if delta.abs() <= max_delta_ln_v {
                    1.0 / (2.0 * max_delta_ln_v * v_to)
                } else {
                    0.0
                }
            }
            Self::LinearVolume { max_delta_v } => {
                if (v_to - v_from).abs() <= max_delta_v {
                    1.0 / (2.0 * max_delta_v)
                } else {
                    0.0
                }
            }
            Self::BiasedLogNormal { bias, sigma } => {
                let delta = (v_to / v_from).ln();
                let z = (delta - bias) / sigma;
                let norm = 1.0 / (v_to * sigma * (2.0 * std::f64::consts::PI).sqrt());
                norm * (-0.5 * z * z).exp()
            }
        }
    }

    /// Exact log Hastings ratio `ln(q(v_new -> v_old) / q(v_old -> v_new))`.
    /// Returns `None` if either forward or reverse density is zero (out of mutual support).
    #[must_use]
    pub fn log_hastings_ratio(self, v_old: f64, v_new: f64) -> Option<f64> {
        if !(v_old > 0.0 && v_new > 0.0 && v_old.is_finite() && v_new.is_finite()) {
            return None;
        }
        match self {
            Self::LogVolume { max_delta_ln_v } => {
                let delta = (v_new / v_old).ln();
                (delta.abs() <= max_delta_ln_v).then_some(delta)
            }
            Self::LinearVolume { max_delta_v } => {
                ((v_new - v_old).abs() <= max_delta_v).then_some(0.0)
            }
            Self::BiasedLogNormal { bias, sigma } => {
                let delta = (v_new / v_old).ln();
                // Exact analytical identity:
                // ln(q(V'->V)/q(V->V')) = ln(V'/V) + [(Δ - μ)^2 - (-Δ - μ)^2] / (2 σ^2)
                //                       = Δ * (1 - 2 * μ / σ^2)
                Some(delta * (1.0 - (2.0 * bias) / (sigma * sigma)))
            }
        }
    }
}

/// Errors constructing or validating an [`McBarostat`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BarostatError {
    InvalidParameter(String),
}

impl fmt::Display for BarostatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidParameter(msg) => write!(f, "invalid MC barostat parameter: {msg}"),
        }
    }
}

impl std::error::Error for BarostatError {}

/// Explicit decomposition of a single NPT Monte Carlo volume trial acceptance probability.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveAcceptance {
    pub v_old: f64,
    pub v_new: f64,
    pub delta_u: f64,
    /// `-β * (ΔU + P * (V' - V))`
    pub log_boltzmann: f64,
    /// `N * ln(V' / V)` (configurational volume Jacobian; omission is `PD-168`)
    pub log_jacobian: f64,
    /// `ln(q(V' -> V) / q(V -> V'))` (Hastings ratio; omission on asymmetric moves is `PD-545`)
    pub log_hastings: f64,
    /// Sum `log_boltzmann + log_jacobian + log_hastings`.
    pub log_acceptance: f64,
    /// Metropolis–Hastings acceptance probability `min(1, exp(log_acceptance))`.
    pub acceptance_prob: f64,
}

/// Detailed-balance verification summary on a fixed state pair `(V_1, U_1) <-> (V_2, U_2)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DetailedBalanceCheck {
    pub v1: f64,
    pub v2: f64,
    pub forward_flux: f64,
    pub reverse_flux: f64,
    pub flux_ratio: f64,
    pub target_density_ratio: f64,
    pub relative_error: f64,
}

/// Isotropic NPT Monte Carlo barostat (`BD-402.02`).
#[derive(Clone, Debug)]
pub struct McBarostat {
    /// Target thermal energy `k_BT > 0` (`β = 1 / k_BT`).
    pub target_k_bt: f64,
    /// Target isotropic pressure `P > 0`.
    pub target_pressure: f64,
    /// Volume proposal kernel.
    pub proposal: ProposalMode,
    /// MD steps between barostat move attempts (`>= 1`).
    pub move_interval: u64,
    /// Sampler verification status — starts `Unverified` until `BD-402.09`.
    pub status: SamplerStatus,
    /// Checkpointed barostat counters (`attempts`, `accepts`, `max_delta_v`, `steps_since_move`).
    pub state: BarostatState,
    /// Checkpointed counter-based RNG.
    pub rng: SplitMix64,
}

impl McBarostat {
    /// Construct a new isotropic MC barostat with `status = SamplerStatus::Unverified`.
    pub fn try_new(
        target_k_bt: f64,
        target_pressure: f64,
        proposal: ProposalMode,
        move_interval: u64,
        seed: u64,
    ) -> Result<Self, BarostatError> {
        if !(target_k_bt.is_finite() && target_k_bt > 0.0) {
            return Err(BarostatError::InvalidParameter(format!(
                "target_k_bt must be positive and finite, got {target_k_bt}"
            )));
        }
        if !(target_pressure.is_finite() && target_pressure > 0.0) {
            return Err(BarostatError::InvalidParameter(format!(
                "target_pressure must be positive and finite, got {target_pressure}"
            )));
        }
        proposal.validate()?;
        if move_interval == 0 {
            return Err(BarostatError::InvalidParameter(
                "move_interval must be >= 1".to_owned(),
            ));
        }
        Ok(Self {
            target_k_bt,
            target_pressure,
            proposal,
            move_interval,
            status: SamplerStatus::Unverified,
            state: BarostatState {
                attempts: 0,
                accepts: 0,
                max_delta_v: proposal.width_param(),
                steps_since_move: 0,
            },
            rng: SplitMix64::new(seed),
        })
    }

    /// Exact ideal-gas NPT mean volume `⟨V⟩ = (N + 1) k_BT / P`.
    #[must_use]
    pub fn ideal_gas_expected_mean(&self, n_particles: usize) -> f64 {
        ((n_particles + 1) as f64) * self.target_k_bt / self.target_pressure
    }

    /// Exact ideal-gas NPT volume variance `Var(V) = (N + 1) (k_BT / P)^2`.
    #[must_use]
    pub fn ideal_gas_expected_variance(&self, n_particles: usize) -> f64 {
        let scale = self.target_k_bt / self.target_pressure;
        ((n_particles + 1) as f64) * scale * scale
    }

    /// Exact excess kurtosis of ideal-gas NPT volume `V ~ Gamma(N + 1, k_BT / P)`: `6 / (N + 1)`.
    #[must_use]
    pub fn ideal_gas_excess_kurtosis(n_particles: usize) -> f64 {
        6.0 / ((n_particles + 1) as f64)
    }

    /// Compute the exact Metropolis–Hastings acceptance terms for moving `(v_old, u_old) -> (v_new, u_new)`.
    /// Returns `None` if `(v_old, v_new)` is outside mutual proposal support.
    #[must_use]
    pub fn evaluate_acceptance(
        &self,
        v_old: f64,
        v_new: f64,
        delta_u: f64,
        n_particles: usize,
    ) -> Option<MoveAcceptance> {
        let log_hastings = self.proposal.log_hastings_ratio(v_old, v_new)?;
        let beta = 1.0 / self.target_k_bt;
        let log_boltzmann = -beta * (delta_u + self.target_pressure * (v_new - v_old));
        let log_jacobian = (n_particles as f64) * (v_new / v_old).ln();
        let log_acceptance = log_boltzmann + log_jacobian + log_hastings;
        let acceptance_prob = if log_acceptance >= 0.0 {
            1.0
        } else {
            log_acceptance.exp()
        };
        Some(MoveAcceptance {
            v_old,
            v_new,
            delta_u,
            log_boltzmann,
            log_jacobian,
            log_hastings,
            log_acceptance,
            acceptance_prob,
        })
    }

    /// Verify exact MC detailed balance on a fixed state pair `(v1, u1) <-> (v2, u2)`:
    ///
    /// `[q(v1 -> v2) * α(v1 -> v2)] / [q(v2 -> v1) * α(v2 -> v1)] == π(v2, u2) / π(v1, u1)`
    ///
    /// where `π(V, U) ∝ V^N * exp(-β [U + P V])`.
    #[must_use]
    pub fn check_detailed_balance_pair(
        &self,
        v1: f64,
        u1: f64,
        v2: f64,
        u2: f64,
        n_particles: usize,
    ) -> Option<DetailedBalanceCheck> {
        let fwd_acc = self.evaluate_acceptance(v1, v2, u2 - u1, n_particles)?;
        let rev_acc = self.evaluate_acceptance(v2, v1, u1 - u2, n_particles)?;
        let q_fwd = self.proposal.proposal_density(v1, v2);
        let q_rev = self.proposal.proposal_density(v2, v1);
        if !(q_fwd > 0.0 && q_rev > 0.0) {
            return None;
        }
        let forward_flux = q_fwd * fwd_acc.acceptance_prob;
        let reverse_flux = q_rev * rev_acc.acceptance_prob;
        let flux_ratio = forward_flux / reverse_flux;

        let beta = 1.0 / self.target_k_bt;
        let log_target_ratio = (n_particles as f64) * (v2 / v1).ln()
            - beta * ((u2 - u1) + self.target_pressure * (v2 - v1));
        let target_density_ratio = log_target_ratio.exp();
        let relative_error =
            (flux_ratio - target_density_ratio).abs() / target_density_ratio.max(1e-300);

        Some(DetailedBalanceCheck {
            v1,
            v2,
            forward_flux,
            reverse_flux,
            flux_ratio,
            target_density_ratio,
            relative_error,
        })
    }

    /// Attempt one ideal-gas (`U ≡ 0`) NPT volume move, updating `volume`, `self.state`, and `self.rng`.
    pub fn attempt_ideal_gas_move(&mut self, volume: &mut f64, n_particles: usize) -> bool {
        self.state.attempts += 1;
        let v_old = *volume;
        let Some(v_new) = self.proposal.propose(v_old, &mut self.rng) else {
            return false;
        };
        let Some(acc) = self.evaluate_acceptance(v_old, v_new, 0.0, n_particles) else {
            return false;
        };
        let accept = acc.acceptance_prob >= 1.0 || self.rng.next_f64() < acc.acceptance_prob;
        if accept {
            *volume = v_new;
            self.state.accepts += 1;
        }
        accept
    }

    /// Attempt one general isotropic NPT volume move scaling `box_dims` and `positions` by
    /// `(V'/V)^{1/3}`, evaluating the trial potential via `eval_energy`, and restoring exact state
    /// on rejection.
    pub fn attempt_system_move<F>(
        &mut self,
        box_dims: &mut [f64; 3],
        positions: &mut [[f64; 3]],
        u_old: f64,
        min_box_length: f64,
        eval_energy: F,
    ) -> Option<f64>
    where
        F: FnOnce([f64; 3], &[[f64; 3]]) -> f64,
    {
        self.state.attempts += 1;
        let v_old = box_dims[0] * box_dims[1] * box_dims[2];
        let v_new = self.proposal.propose(v_old, &mut self.rng)?;
        let scale = (v_new / v_old).cbrt();
        let new_box = [box_dims[0] * scale, box_dims[1] * scale, box_dims[2] * scale];
        if new_box[0].min(new_box[1]).min(new_box[2]) <= min_box_length {
            return None;
        }

        let old_box = *box_dims;
        let old_pos = positions.to_vec();
        *box_dims = new_box;
        for p in positions.iter_mut() {
            for a in 0..3 {
                p[a] = wrap_coord(p[a] * scale, new_box[a]);
            }
        }
        let u_new = eval_energy(*box_dims, positions);
        let acc = if u_new.is_finite() {
            self.evaluate_acceptance(v_old, v_new, u_new - u_old, positions.len())
        } else {
            None
        };
        let Some(acc) = acc else {
            *box_dims = old_box;
            positions.copy_from_slice(&old_pos);
            return None;
        };
        let accept = acc.acceptance_prob >= 1.0 || self.rng.next_f64() < acc.acceptance_prob;
        if accept {
            self.state.accepts += 1;
            Some(u_new)
        } else {
            *box_dims = old_box;
            positions.copy_from_slice(&old_pos);
            None
        }
    }

    /// Save barostat state and RNG counters into an [`MdCheckpoint`].
    pub fn write_to_checkpoint(&self, ckpt: &mut MdCheckpoint) {
        ckpt.rng_state = self.rng.state();
        ckpt.rng_draws = self.rng.draws();
        ckpt.barostat_state = self.state;
    }

    /// Restore barostat state and RNG counters bit-for-bit from an [`MdCheckpoint`].
    pub fn restore_from_checkpoint(&mut self, ckpt: &MdCheckpoint) {
        self.rng = SplitMix64::from_checkpoint(ckpt.rng_state, ckpt.rng_draws);
        self.state = ckpt.barostat_state;
    }
}

/// Output of an ideal-gas NPT Monte Carlo barostat trajectory run.
#[derive(Clone, Debug)]
pub struct IdealGasTrajectory {
    pub volumes: Vec<f64>,
    pub final_volume: f64,
    pub acceptance_rate: f64,
    pub final_checkpoint: MdCheckpoint,
}

/// Run an ideal-gas NPT volume Markov chain with [`McBarostat`], supporting exact checkpoint resume.
pub fn run_ideal_gas_npt(
    n_particles: usize,
    barostat: &mut McBarostat,
    burn_in_moves: usize,
    sample_moves: usize,
    sample_stride: usize,
    resume_checkpoint: Option<&MdCheckpoint>,
) -> IdealGasTrajectory {
    let mut volume = if let Some(ck) = resume_checkpoint {
        barostat.restore_from_checkpoint(ck);
        ck.box_dims[0] * ck.box_dims[1] * ck.box_dims[2]
    } else {
        barostat.ideal_gas_expected_mean(n_particles)
    };

    let start_attempts = barostat.state.attempts;
    let start_accepts = barostat.state.accepts;
    let stride = sample_stride.max(1);
    let mut volumes = Vec::with_capacity(sample_moves / stride + 1);

    let total_moves = burn_in_moves + sample_moves;
    for step in 0..total_moves {
        barostat.attempt_ideal_gas_move(&mut volume, n_particles);
        if step >= burn_in_moves && (step - burn_in_moves).is_multiple_of(stride) {
            volumes.push(volume);
        }
    }

    let delta_attempts = barostat.state.attempts.saturating_sub(start_attempts);
    let delta_accepts = barostat.state.accepts.saturating_sub(start_accepts);
    let acceptance_rate = if delta_attempts > 0 {
        (delta_accepts as f64) / (delta_attempts as f64)
    } else {
        0.0
    };

    // Store exact scalar volume in [volume, 1.0, 1.0] so restore (box_dims[0]*box_dims[1]*box_dims[2])
    // reproduces `volume` to 0 ULPs across every IEEE-754 seed without cbrt() rounding drift.
    let mut final_checkpoint = MdCheckpoint {
        stage_index: 0,
        stage_step: barostat.state.attempts,
        worker_threads: 1,
        box_dims: [volume, 1.0, 1.0],
        positions: Vec::new(),
        velocities: Vec::new(),
        rng_state: 0,
        rng_draws: 0,
        thermostat_state: crate::checkpoint::ThermostatState::default(),
        barostat_state: barostat.state,
        neighbour_list_epoch: 0,
        neighbour_ref_positions: Vec::new(),
        integrator: crate::verlet::IntegratorHistory {
            step: barostat.state.attempts,
            dt: 0.0,
            last_forces: Vec::new(),
            potential_energy: 0.0,
        },
    };
    barostat.write_to_checkpoint(&mut final_checkpoint);

    IdealGasTrajectory {
        volumes,
        final_volume: volume,
        acceptance_rate,
        final_checkpoint,
    }
}
