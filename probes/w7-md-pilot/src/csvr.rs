//! Bussi–Donadio–Parrinello (2007) canonical sampling through velocity rescaling (CSVR) thermostat
//! and pilot convention vector (`BD-402.01`; plan §17.1, §17.3, §48.5 `G-VV-CG2-61`).
//!
//! Pure std-only `f64` implementation with `#![forbid(unsafe_code)]`, zero `#[allow]`:
//! - Exact Bussi (2007) Eq. A7/A8 stochastic kinetic-energy update drawing `R_1 ~ N(0, 1)` and
//!   `S ~ χ^2_{N_f - 1} = 2 * Gamma((N_f - 1)/2, 1)` via Marsaglia–Tsang (2000).
//! - Counter-based `SplitMix64` RNG whose `(state, draws)` and `ThermostatState` round-trip
//!   bit-for-bit through `MdCheckpoint`.
//! - Always starts as `SamplerStatus::Unverified` until `BD-402.09` records an OC-envelope pass
//!   at the declared convention vector.

#![forbid(unsafe_code)]

use std::fmt;

use crate::b3;
use crate::checkpoint::{MdCheckpoint, ThermostatState};
use crate::log::{SplitMix64, json_str};
use crate::system::TailConvention;
use crate::verlet::{ForceProvider, VelocityVerlet};

/// Verification status of an ensemble sampler (`BD-402.01`, `BD-402.02`).
///
/// Every freshly constructed sampler starts `Unverified` and stays `Unverified` until `BD-402.09`
/// records its `G-VV-CG2-61` OC-envelope pass at the declared [`ConventionVector`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SamplerStatus {
    /// Sampler has not yet recorded an OC-envelope pass at this convention vector.
    Unverified,
    /// Sampler passed `BD-402.09` at this convention vector with the named receipt digest.
    Verified { oc_receipt_digest: String },
}

impl SamplerStatus {
    /// Short canonical status string for logs and receipts.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Unverified => "Unverified",
            Self::Verified { .. } => "Verified",
        }
    }

    /// `true` iff `self` is [`SamplerStatus::Unverified`].
    #[must_use]
    pub const fn is_unverified(&self) -> bool {
        matches!(self, Self::Unverified)
    }
}

/// Pilot simulation convention vector (§17.1 `MdSystem.convention`; `BD-402.01`, `.02`, `.04`).
///
/// A sampler verification pass binds the exact convention vector recorded here and never transfers
/// silently to another vector.
#[derive(Clone, Debug, PartialEq)]
pub struct ConventionVector {
    /// Unit system identifier (e.g., `"reduced-kbt-1"` or `"trappe-ua-angstrom-kelvin-amu"`).
    pub units: String,
    /// Nonbonded LJ cutoff `r_c` (or `0.0` for bonded-only / ideal-gas verification fixtures).
    pub cutoff: f64,
    /// Declared LJ tail convention (§17.1 long-range row).
    pub tail_convention: TailConvention,
    /// Velocity-Verlet timestep `dt`.
    pub dt: f64,
    /// Target thermal energy `k_BT` in the declared unit system.
    pub target_k_bt: f64,
    /// Thermostat identifier (e.g., `"Bussi-CSVR"`).
    pub thermostat: String,
    /// Thermostat relaxation time `τ`.
    pub thermostat_tau: f64,
    /// Barostat identifier (e.g., `"MC-Barostat-lnV"` or `"none"`).
    pub barostat: String,
    /// Target pressure `P` in the declared unit system (`0.0` for NVT-only fixtures).
    pub barostat_pressure: f64,
    /// Barostat proposal mode label (e.g., `"ln-V"`, `"linear-V"`, `"biased-ln-V"`).
    pub barostat_proposal: String,
    /// Barostat proposal move width (`max_delta_ln_v` or `max_delta_v`).
    pub barostat_move_width: f64,
    /// Steps between barostat moves (`0` when NVT-only).
    pub barostat_interval: u64,
    /// Statistical acceptance tolerance description (frozen `α = 0.01`, power `0.90`).
    pub tolerances: String,
}

impl ConventionVector {
    /// Canonical pilot convention vector for the `BD-402.01` harmonic-oscillator CSVR arm.
    #[must_use]
    pub fn pilot_harmonic_csvr() -> Self {
        Self {
            units: "reduced-kbt-1".to_owned(),
            cutoff: 0.0,
            tail_convention: TailConvention::TruncatedShifted,
            dt: 0.05,
            target_k_bt: 1.0,
            thermostat: "Bussi-CSVR".to_owned(),
            thermostat_tau: 0.5,
            barostat: "none".to_owned(),
            barostat_pressure: 0.0,
            barostat_proposal: "none".to_owned(),
            barostat_move_width: 0.0,
            barostat_interval: 0,
            tolerances: "alpha=0.01(frozen);power=0.90(var_ratio=0.8->n_eff=537)".to_owned(),
        }
    }

    /// Canonical pilot convention vector for the `BD-402.02` ideal-gas NPT MC-barostat arm.
    #[must_use]
    pub fn pilot_ideal_gas_barostat(pressure: f64) -> Self {
        Self {
            units: "reduced-kbt-1".to_owned(),
            cutoff: 0.0,
            tail_convention: TailConvention::TruncatedShifted,
            dt: 0.05,
            target_k_bt: 1.0,
            thermostat: "none".to_owned(),
            thermostat_tau: 0.0,
            barostat: "MC-Barostat".to_owned(),
            barostat_pressure: pressure,
            barostat_proposal: "ln-V".to_owned(),
            barostat_move_width: 0.25,
            barostat_interval: 1,
            tolerances: "alpha=0.01(frozen);power=0.90(var_ratio=0.8->n_eff=537)".to_owned(),
        }
    }

    /// Deterministic JSON serialization of the convention vector.
    #[must_use]
    pub fn to_json(&self) -> String {
        format!(
            "{{\"units\":{},\"cutoff\":{:.12},\"tail_convention\":{},\"dt\":{:.12},\"target_k_bt\":{:.12},\"thermostat\":{},\"thermostat_tau\":{:.12},\"barostat\":{},\"barostat_pressure\":{:.12},\"barostat_proposal\":{},\"barostat_move_width\":{:.12},\"barostat_interval\":{},\"tolerances\":{}}}",
            json_str(&self.units),
            self.cutoff,
            json_str(self.tail_convention.as_str()),
            self.dt,
            self.target_k_bt,
            json_str(&self.thermostat),
            self.thermostat_tau,
            json_str(&self.barostat),
            self.barostat_pressure,
            json_str(&self.barostat_proposal),
            self.barostat_move_width,
            self.barostat_interval,
            json_str(&self.tolerances),
        )
    }

    /// BLAKE3 digest (`b3:<64hex>`) of the canonical JSON convention vector.
    #[must_use]
    pub fn digest(&self) -> String {
        b3::digest(self.to_json().as_bytes())
    }
}

/// Draw a standard normal variate `N(0, 1)` via Box–Muller from `rng`.
/// Consumes exactly two `next_f64` draws per call so counter progression is deterministic.
pub fn draw_standard_normal(rng: &mut SplitMix64) -> f64 {
    let u1 = rng.next_f64().max(1e-300);
    let u2 = rng.next_f64();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

/// Draw `Gamma(shape, scale = 1.0)` via Marsaglia & Tsang (2000) exact rejection sampler (`shape > 0`).
pub fn draw_standard_gamma(shape: f64, rng: &mut SplitMix64) -> f64 {
    debug_assert!(shape > 0.0 && shape.is_finite());
    if shape < 1.0 {
        // Johnk / Marsaglia-Tsang boost: Gamma(a) = Gamma(a + 1) * U^(1/a).
        let g = draw_standard_gamma(shape + 1.0, rng);
        let u = rng.next_f64().max(1e-300);
        return g * u.powf(1.0 / shape);
    }
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        let x = draw_standard_normal(rng);
        let v_root = 1.0 + c * x;
        if v_root <= 0.0 {
            continue;
        }
        let v = v_root * v_root * v_root;
        let u = rng.next_f64().max(1e-300);
        let x2 = x * x;
        if u < 1.0 - 0.0331 * x2 * x2 {
            return d * v;
        }
        if u.ln() < 0.5 * x2 + d * (1.0 - v + v.ln()) {
            return d * v;
        }
    }
}

/// Draw `χ^2_k` (`k >= 0`) as `2 * Gamma(k/2, 1)`.
pub fn draw_chi_squared(dof: usize, rng: &mut SplitMix64) -> f64 {
    match dof {
        0 => 0.0,
        1 => {
            let z = draw_standard_normal(rng);
            z * z
        }
        2 => {
            let u = rng.next_f64().max(1e-300);
            -2.0 * u.ln()
        }
        k => 2.0 * draw_standard_gamma(0.5 * (k as f64), rng),
    }
}

/// Configuration errors constructing a [`BussiCsvrThermostat`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CsvrError {
    InvalidParameter(String),
}

impl fmt::Display for CsvrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidParameter(msg) => write!(f, "invalid Bussi CSVR parameter: {msg}"),
        }
    }
}

impl std::error::Error for CsvrError {}

/// Bussi–Donadio–Parrinello (2007) CSVR canonical thermostat (`BD-402.01`).
#[derive(Clone, Debug)]
pub struct BussiCsvrThermostat {
    /// Number of thermalized degrees of freedom `N_f >= 1`.
    pub n_dof: usize,
    /// Target thermal energy `k_BT > 0`.
    pub target_k_bt: f64,
    /// Relaxation time `τ > 0` (`c = exp(-dt / τ)`).
    pub tau: f64,
    /// Integration timestep `dt > 0`.
    pub dt: f64,
    /// Sampler verification status — starts `Unverified` until `BD-402.09`.
    pub status: SamplerStatus,
    /// Checkpointed thermostat counters and diagnostics.
    pub state: ThermostatState,
    /// Checkpointed counter-based RNG.
    pub rng: SplitMix64,
}

impl BussiCsvrThermostat {
    /// Construct a new Bussi CSVR thermostat with `status = SamplerStatus::Unverified`.
    pub fn try_new(
        n_dof: usize,
        target_k_bt: f64,
        tau: f64,
        dt: f64,
        seed: u64,
    ) -> Result<Self, CsvrError> {
        if n_dof == 0 {
            return Err(CsvrError::InvalidParameter("n_dof must be >= 1".to_owned()));
        }
        if !(target_k_bt.is_finite() && target_k_bt > 0.0) {
            return Err(CsvrError::InvalidParameter(format!(
                "target_k_bt must be positive and finite, got {target_k_bt}"
            )));
        }
        if !(tau.is_finite() && tau > 0.0) {
            return Err(CsvrError::InvalidParameter(format!(
                "tau must be positive and finite, got {tau}"
            )));
        }
        if !(dt.is_finite() && dt > 0.0) {
            return Err(CsvrError::InvalidParameter(format!(
                "dt must be positive and finite, got {dt}"
            )));
        }
        Ok(Self {
            n_dof,
            target_k_bt,
            tau,
            dt,
            status: SamplerStatus::Unverified,
            state: ThermostatState::default(),
            rng: SplitMix64::new(seed),
        })
    }

    /// Canonical expected kinetic energy `⟨K⟩ = (N_f / 2) k_BT`.
    #[must_use]
    pub fn expected_ke_mean(&self) -> f64 {
        0.5 * (self.n_dof as f64) * self.target_k_bt
    }

    /// Canonical kinetic-energy variance `Var(K) = (N_f / 2) (k_BT)^2`.
    #[must_use]
    pub fn expected_ke_variance(&self) -> f64 {
        0.5 * (self.n_dof as f64) * self.target_k_bt * self.target_k_bt
    }

    /// Exact excess kurtosis of canonical kinetic energy `K ~ Gamma(N_f/2, k_BT)`: `12 / N_f`.
    #[must_use]
    pub fn expected_ke_excess_kurtosis(&self) -> f64 {
        12.0 / (self.n_dof as f64)
    }

    /// Decay factor `c = exp(-dt / τ)`.
    #[must_use]
    pub fn decay_factor(&self) -> f64 {
        (-self.dt / self.tau).exp()
    }

    /// Draw the exact Bussi (2007) Eq. A7/A8 signed velocity-rescaling factor `α` given current
    /// kinetic energy `ke > 0`, advancing `self.rng` and `self.state`.
    pub fn draw_rescale_factor(&mut self, ke: f64) -> f64 {
        let c = self.decay_factor();
        let one_minus_c = 1.0 - c;
        let half_kbt = 0.5 * self.target_k_bt;

        let r1 = draw_standard_normal(&mut self.rng);
        let s_chi2 = draw_chi_squared(self.n_dof - 1, &mut self.rng);

        // Exact Bussi (2007) Eq. A7:
        // K' = c*K + (1-c)*(k_BT/2)*(R_1^2 + S) + 2*sqrt(c*(1-c)*(k_BT/2)*K)*R_1
        let k_new = (c * ke
            + one_minus_c * half_kbt * (r1 * r1 + s_chi2)
            + 2.0 * (c * one_minus_c * half_kbt * ke).sqrt() * r1)
            .max(0.0);

        let mag = (k_new / ke).sqrt();
        // Exact Bussi (2007) Eq. A8 sign rule (preserves velocity reflection ergodicity for N_f=1).
        let sign_arg = c.sqrt() + (one_minus_c * half_kbt / ke).sqrt() * r1;
        let alpha = if sign_arg < 0.0 { -mag } else { mag };

        self.state.steps_applied += 1;
        self.state.last_alpha = alpha;
        self.state.cumulative_scale_log += mag.max(1e-300).ln();
        alpha
    }

    /// Apply one Bussi CSVR thermostat step to 3D velocities (`N_f == 3 * velocities.len()` or
    /// `N_f == velocities.len()` along x-axis when `active_dims == 1`).
    pub fn step_velocities(
        &mut self,
        velocities: &mut [[f64; 3]],
        masses: &[f64],
        active_dims: usize,
    ) -> f64 {
        let dims = active_dims.clamp(1, 3);
        let mut ke = 0.0_f64;
        for (v, &m) in velocities.iter().zip(masses.iter()) {
            let mut v2 = 0.0;
            for &va in v.iter().take(dims) {
                v2 += va * va;
            }
            ke += 0.5 * m * v2;
        }

        if ke <= 1e-30 {
            // Degenerate zero-velocity start: draw directly from canonical Maxwell–Boltzmann
            // scaled by sqrt(1 - c) so zero-KE states never divide by zero.
            let scale = (1.0 - self.decay_factor()).sqrt();
            for (v, &m) in velocities.iter_mut().zip(masses.iter()) {
                let sigma = (self.target_k_bt / m).sqrt() * scale;
                for va in v.iter_mut().take(dims) {
                    *va = sigma * draw_standard_normal(&mut self.rng);
                }
            }
            self.state.steps_applied += 1;
            self.state.last_alpha = 1.0;
            return 1.0;
        }

        let alpha = self.draw_rescale_factor(ke);
        for v in velocities.iter_mut() {
            for va in v.iter_mut().take(dims) {
                *va *= alpha;
            }
        }
        alpha
    }

    /// Save thermostat state and RNG counters into an [`MdCheckpoint`].
    pub fn write_to_checkpoint(&self, ckpt: &mut MdCheckpoint) {
        ckpt.rng_state = self.rng.state();
        ckpt.rng_draws = self.rng.draws();
        ckpt.thermostat_state = self.state;
    }

    /// Restore thermostat state and RNG counters bit-for-bit from an [`MdCheckpoint`].
    pub fn restore_from_checkpoint(&mut self, ckpt: &MdCheckpoint) {
        self.rng = SplitMix64::from_checkpoint(ckpt.rng_state, ckpt.rng_draws);
        self.state = ckpt.thermostat_state;
    }
}

/// Uncoupled harmonic-oscillator ensemble force provider
/// (`U(q) = Σ_i 0.5 * m * ω_i^2 * |q_i|^2`, with `ω_i = omega * (1 + freq_spread * i)`)
/// executing through [`VelocityVerlet`] for `BD-402.01` known-answer verification.
/// Oscillator `0` always has exact frequency `omega`.
#[derive(Clone, Copy, Debug)]
pub struct HarmonicEnsemblePotential {
    pub mass: f64,
    pub omega: f64,
    pub active_dims: usize,
    /// Optional non-negative frequency spread across oscillators (`0.0` for identical / 1D).
    pub freq_spread: f64,
}

impl HarmonicEnsemblePotential {
    /// Frequency of oscillator `idx` (`idx == 0` always has exact `self.omega`).
    #[must_use]
    pub fn omega_of(&self, idx: usize) -> f64 {
        self.omega * (1.0 + self.freq_spread * (idx as f64))
    }

    /// Analytical canonical position standard deviation of oscillator `idx`:
    /// `σ_q(i) = sqrt(k_BT / (m ω_i^2))`.
    #[must_use]
    pub fn canonical_position_std_of(&self, idx: usize, k_bt: f64) -> f64 {
        let w = self.omega_of(idx);
        (k_bt / (self.mass * w * w)).sqrt()
    }

    /// Analytical canonical position standard deviation of oscillator `0`: `sqrt(k_BT / (m ω^2))`.
    #[must_use]
    pub fn canonical_position_std(&self, k_bt: f64) -> f64 {
        self.canonical_position_std_of(0, k_bt)
    }
}

impl ForceProvider for HarmonicEnsemblePotential {
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64 {
        let dims = self.active_dims.clamp(1, 3);
        let mut u = 0.0_f64;
        for (idx, (p, f)) in positions.iter().zip(forces.iter_mut()).enumerate() {
            let w = self.omega_of(idx);
            let k = self.mass * w * w;
            *f = [0.0; 3];
            for a in 0..dims {
                let q = p[a];
                u += 0.5 * k * q * q;
                f[a] = -k * q;
            }
        }
        u
    }
}

/// Output of a harmonic-oscillator Bussi CSVR trajectory run.
#[derive(Clone, Debug)]
pub struct HarmonicCsvrTrajectory {
    /// Kinetic-energy time series sampled after burn-in.
    pub kinetic_energies: Vec<f64>,
    /// First active coordinate `q_0[0]` time series sampled after burn-in.
    pub positions_x0: Vec<f64>,
    /// Final checkpoint capturing positions, velocities, integrator, thermostat, and RNG state.
    pub final_checkpoint: MdCheckpoint,
}

/// Run `n_oscillators` uncoupled harmonic oscillators (`active_dims` in `1..=3`, so `N_f = n_oscillators * active_dims`)
/// integrated with [`VelocityVerlet`] and thermostatted with [`BussiCsvrThermostat`].
///
/// Uses the BAOAB-style symmetric splitting (thermostat -> Velocity-Verlet) or post-step CSVR;
/// both preserve exact canonical `K ~ Gamma(N_f/2, k_BT)` and `q ~ N(0, k_BT / (m ω^2))` to `O(dt^2)`.
pub fn run_harmonic_csvr(
    potential: HarmonicEnsemblePotential,
    n_oscillators: usize,
    thermostat: &mut BussiCsvrThermostat,
    burn_in_steps: usize,
    sample_steps: usize,
    sample_stride: usize,
    resume_checkpoint: Option<&MdCheckpoint>,
) -> HarmonicCsvrTrajectory {
    let dims = potential.active_dims.clamp(1, 3);
    let masses = vec![potential.mass; n_oscillators];
    let mut provider = potential;

    let (mut positions, mut velocities, mut vv) = if let Some(ck) = resume_checkpoint {
        thermostat.restore_from_checkpoint(ck);
        (
            ck.positions.clone(),
            ck.velocities.clone(),
            VelocityVerlet::from_history(ck.integrator.clone()),
        )
    } else {
        // Initialize from canonical Maxwell–Boltzmann velocities and canonical Gaussian positions.
        let mut init_rng = SplitMix64::new(thermostat.rng.state() ^ 0xA5A5_5A5A_1234_5678);
        let sigma_v = (thermostat.target_k_bt / potential.mass).sqrt();
        let mut pos = vec![[0.0; 3]; n_oscillators];
        let mut vel = vec![[0.0; 3]; n_oscillators];
        for i in 0..n_oscillators {
            let sigma_q = potential.canonical_position_std_of(i, thermostat.target_k_bt);
            for a in 0..dims {
                pos[i][a] = sigma_q * draw_standard_normal(&mut init_rng);
                vel[i][a] = sigma_v * draw_standard_normal(&mut init_rng);
            }
        }
        let vv = VelocityVerlet::initialize(thermostat.dt, &pos, &mut provider);
        (pos, vel, vv)
    };

    let stride = sample_stride.max(1);
    let mut kinetic_energies = Vec::with_capacity(sample_steps / stride + 1);
    let mut positions_x0 = Vec::with_capacity(sample_steps / stride + 1);

    let total_steps = burn_in_steps + sample_steps;
    for step in 0..total_steps {
        // Velocity-Verlet step followed by exact Bussi CSVR canonical velocity rescale.
        vv.step(&mut positions, &mut velocities, &masses, &mut provider);
        thermostat.step_velocities(&mut velocities, &masses, dims);

        if step >= burn_in_steps && (step - burn_in_steps).is_multiple_of(stride) {
            let mut ke = 0.0_f64;
            for (v, &m) in velocities.iter().zip(masses.iter()) {
                let mut v2 = 0.0;
                for &va in v.iter().take(dims) {
                    v2 += va * va;
                }
                ke += 0.5 * m * v2;
            }
            kinetic_energies.push(ke);
            positions_x0.push(positions[0][0]);
        }
    }

    let mut final_checkpoint = MdCheckpoint {
        stage_index: 0,
        stage_step: vv.history.step,
        worker_threads: 1,
        box_dims: [0.0, 0.0, 0.0],
        positions,
        velocities,
        rng_state: 0,
        rng_draws: 0,
        thermostat_state: thermostat.state,
        barostat_state: crate::checkpoint::BarostatState::default(),
        neighbour_list_epoch: 0,
        neighbour_ref_positions: Vec::new(),
        integrator: vv.history,
    };
    thermostat.write_to_checkpoint(&mut final_checkpoint);

    HarmonicCsvrTrajectory {
        kinetic_energies,
        positions_x0,
        final_checkpoint,
    }
}
