//! Generic `f64` Velocity-Verlet integrator and PD-10 harmonic-oscillator honest control
//! (`BD-119.04`; §17.1; §48.1 `PD-10`; §48.4 `CG1-05`).
//!
//! Generic over [`ForceProvider`] so the 1D harmonic oscillator (`PD-10` / `PD-23`) and the 3D
//! periodic united-atom n-alkane liquid execute the exact same Velocity-Verlet code path.

#![forbid(unsafe_code)]

use crate::lj::{BondedTermMask, evaluate_forces};
use crate::neighbour::{CellVerletList, NeighbourError};
use crate::system::{AlkaneSystem, wrap_coord};

/// Force provider abstraction shared by the harmonic oscillator and the n-alkane liquid engine.
pub trait ForceProvider {
    /// Evaluate potential energy `U(positions)` and populate `forces` (`forces.len() == positions.len()`).
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64;

    /// Optional periodic box dimensions for wrapping drifted positions.
    fn periodic_box(&self) -> Option<[f64; 3]> {
        None
    }
}

/// Checkpointable integrator history exposed to `BD-119.05` (`§17.1`).
#[derive(Clone, Debug, PartialEq)]
pub struct IntegratorHistory {
    pub step: u64,
    pub dt: f64,
    pub last_forces: Vec<[f64; 3]>,
    pub potential_energy: f64,
}

/// Standard `f64` Velocity-Verlet integrator (half-kick, drift, force, closing half-kick).
#[derive(Clone, Debug)]
pub struct VelocityVerlet {
    pub history: IntegratorHistory,
}

impl VelocityVerlet {
    /// Initialize Velocity-Verlet by evaluating initial forces at `positions`.
    #[must_use]
    pub fn initialize<F: ForceProvider>(
        dt: f64,
        positions: &[[f64; 3]],
        provider: &mut F,
    ) -> Self {
        let mut forces = vec![[0.0; 3]; positions.len()];
        let potential_energy = provider.compute_forces(positions, &mut forces);
        Self {
            history: IntegratorHistory {
                step: 0,
                dt,
                last_forces: forces,
                potential_energy,
            },
        }
    }

    /// Reconstruct from an exact [`IntegratorHistory`] checkpoint (`BD-119.05`).
    #[must_use]
    pub const fn from_history(history: IntegratorHistory) -> Self {
        Self { history }
    }

    /// Advance `(positions, velocities)` by one Velocity-Verlet step `dt`.
    pub fn step<F: ForceProvider>(
        &mut self,
        positions: &mut [[f64; 3]],
        velocities: &mut [[f64; 3]],
        masses: &[f64],
        provider: &mut F,
    ) {
        let dt = self.history.dt;
        let half_dt = 0.5 * dt;
        let n = positions.len();
        let box_opt = provider.periodic_box();

        // 1. Opening half-kick + 2. Position drift.
        for i in 0..n {
            let inv_m = 1.0 / masses[i];
            let f = self.history.last_forces[i];
            for a in 0..3 {
                velocities[i][a] += half_dt * f[a] * inv_m;
                positions[i][a] += dt * velocities[i][a];
            }
            if let Some(box_dims) = box_opt {
                for a in 0..3 {
                    positions[i][a] = wrap_coord(positions[i][a], box_dims[a]);
                }
            }
        }

        // 3. Recompute forces at new positions.
        self.history.potential_energy =
            provider.compute_forces(positions, &mut self.history.last_forces);

        // 4. Closing half-kick.
        for i in 0..n {
            let inv_m = 1.0 / masses[i];
            let f = self.history.last_forces[i];
            for a in 0..3 {
                velocities[i][a] += half_dt * f[a] * inv_m;
            }
        }
        self.history.step = self.history.step.wrapping_add(1);
    }

    /// Total mechanical energy `K + U` at the current state.
    #[must_use]
    pub fn total_energy(&self, velocities: &[[f64; 3]], masses: &[f64]) -> f64 {
        let mut ke = 0.0;
        for (v, &m) in velocities.iter().zip(masses.iter()) {
            ke += 0.5 * m * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        }
        ke + self.history.potential_energy
    }
}

/// 1D harmonic oscillator `U(q) = 0.5 * m * omega^2 * q^2` along the x-axis (`PD-10` honest control).
#[derive(Clone, Copy, Debug)]
pub struct HarmonicOscillator {
    pub omega: f64,
    pub mass: f64,
}

impl HarmonicOscillator {
    /// Construct a 1D harmonic oscillator with angular frequency `omega` and mass `mass`.
    #[must_use]
    pub const fn new(omega: f64, mass: f64) -> Self {
        Self { omega, mass }
    }
}

impl ForceProvider for HarmonicOscillator {
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64 {
        let k = self.mass * self.omega * self.omega;
        let mut u = 0.0;
        for (p, f) in positions.iter().zip(forces.iter_mut()) {
            let q = p[0];
            u += 0.5 * k * q * q;
            *f = [-k * q, 0.0, 0.0];
        }
        u
    }
}

/// Run `steps` Velocity-Verlet steps on a 1D harmonic oscillator (`mass = 1.0`, frequency `omega`)
/// starting from `(q0, p0)` with timestep `dt`, returning `(max_relative_energy_error, E_final / E_0)`.
#[must_use]
pub fn run_harmonic_oscillator_verlet(
    omega: f64,
    q0: f64,
    p0: f64,
    dt: f64,
    steps: usize,
) -> (f64, f64) {
    let mut osc = HarmonicOscillator::new(omega, 1.0);
    let mut pos = [[q0, 0.0, 0.0]];
    let mut vel = [[p0, 0.0, 0.0]];
    let masses = [1.0];
    let mut vv = VelocityVerlet::initialize(dt, &pos, &mut osc);
    let e0 = vv.total_energy(&vel, &masses);
    let mut max_rel = 0.0_f64;
    for _ in 0..steps {
        vv.step(&mut pos, &mut vel, &masses, &mut osc);
        let e = vv.total_energy(&vel, &masses);
        let rel = (e - e0).abs() / e0;
        if rel > max_rel {
            max_rel = rel;
        }
    }
    let ef = vv.total_energy(&vel, &masses);
    (max_rel, ef / e0)
}

/// Measure Velocity-Verlet energy-error ratio `max_rel_err(dt) / max_rel_err(dt / 2)` over total
/// time `t_total` (`CG1-05` band `[3.6, 4.4]`, `PD-10` target `4.0`).
#[must_use]
pub fn harmonic_dt_halving_ratio(omega: f64, q0: f64, p0: f64, dt: f64, t_total: f64) -> f64 {
    let steps_coarse = ((t_total / dt).round() as usize).max(20);
    let steps_fine = steps_coarse * 2;
    let (err_coarse, _) = run_harmonic_oscillator_verlet(omega, q0, p0, dt, steps_coarse);
    let (err_fine, _) = run_harmonic_oscillator_verlet(omega, q0, p0, 0.5 * dt, steps_fine);
    err_coarse / err_fine
}

/// Adapter wiring [`AlkaneSystem`] + [`CellVerletList`] into the generic [`VelocityVerlet`] engine.
pub struct AlkaneForceProvider<'a> {
    pub system: &'a mut AlkaneSystem,
    pub neighbour_list: &'a mut CellVerletList,
    pub threads: usize,
    pub bonded_mask: BondedTermMask,
    pub last_virial_pair: f64,
    pub last_p_tail: f64,
    pub last_error: Option<NeighbourError>,
}

impl<'a> AlkaneForceProvider<'a> {
    /// Wrap an [`AlkaneSystem`] and its [`CellVerletList`] for generic Velocity-Verlet stepping.
    pub fn new(
        system: &'a mut AlkaneSystem,
        neighbour_list: &'a mut CellVerletList,
        threads: usize,
    ) -> Self {
        Self {
            system,
            neighbour_list,
            threads,
            bonded_mask: BondedTermMask::ALL,
            last_virial_pair: 0.0,
            last_p_tail: 0.0,
            last_error: None,
        }
    }
}

impl ForceProvider for AlkaneForceProvider<'_> {
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64 {
        self.system.positions.clear();
        self.system.positions.extend_from_slice(positions);
        if let Err(err) = self.neighbour_list.maybe_rebuild(
            &self.system.positions,
            self.system.box_dims,
            &self.system.topology.exclusions,
            self.threads,
        ) {
            self.last_error = Some(err);
        }
        let eval = evaluate_forces(
            self.system,
            Some(&self.neighbour_list.pairs),
            self.bonded_mask,
        );
        forces.copy_from_slice(&eval.forces);
        self.last_virial_pair = eval.virial_pair;
        self.last_p_tail = eval.p_tail;
        eval.total_potential()
    }

    fn periodic_box(&self) -> Option<[f64; 3]> {
        Some(self.system.box_dims)
    }
}
