//! Pure std-only safe Rust `f64` X-B2-1 MD timing kernel (`probes/w7-md-pilot/timing`, BD-009.03).
//!
//! Implements 3D periodic FCC lattice construction, deterministic xorshift64* velocity initialization,
//! cell-linked full Verlet neighbour lists (both parallel per §17 and serial for X-B2-1 reproduction),
//! Lennard-Jones 12-6 + A&S 7.1.26 `erfc`-damped Coulomb pair forces/energies, and Velocity-Verlet NVE
//! integration using `std::thread::scope` only (≤ 8 threads per RULE 1.1).

#![forbid(unsafe_code)]

use std::f64::consts::FRAC_2_SQRT_PI;
use std::time::Instant;

/// Maximum threads permitted under RULE 1.1 (≤ 8 cores).
pub const MAX_THREADS: usize = 8;

/// Kernel configuration matching `SPEC.md`.
#[derive(Clone, Copy, Debug)]
pub struct MdConfig {
    /// FCC cells per side (`N = 4 * cells_per_side^3`; 20 => 32,000 atoms).
    pub cells_per_side: usize,
    /// Reduced number density `rho*` (0.8442).
    pub rho: f64,
    /// Initial reduced temperature `T*_0` (0.72).
    pub temp0: f64,
    /// Pair cutoff `r_c` (2.5 or 5.88).
    pub rc: f64,
    /// Neighbour-list skin (0.3).
    pub skin: f64,
    /// Rebuild neighbour list every `rebuild_interval` steps (10).
    pub rebuild_interval: usize,
    /// Velocity-Verlet timestep `dt` (0.005).
    pub dt: f64,
    /// Enable erfc-damped Coulomb with alternating ±charge_mag.
    pub coulomb: bool,
    /// Ewald splitting parameter `alpha` (0.53).
    pub alpha: f64,
    /// Alternating charge magnitude (0.05).
    pub charge_mag: f64,
    /// Deterministic xorshift64* seed.
    pub seed: u64,
    /// Thread count in `1..=8`.
    pub threads: usize,
    /// Build the cell-linked Verlet list in parallel (§17) vs serial (X-B2-1 reproduction).
    pub parallel_list: bool,
}

impl MdConfig {
    /// `lj-rc2.5` X-B2-1 benchmark configuration (`N = 32,000`).
    #[must_use]
    pub const fn lj_rc25(threads: usize) -> Self {
        Self {
            cells_per_side: 20,
            rho: 0.8442,
            temp0: 0.72,
            rc: 2.5,
            skin: 0.3,
            rebuild_interval: 10,
            dt: 0.005,
            coulomb: false,
            alpha: 0.53,
            charge_mag: 0.05,
            seed: 0x5842_3231_0000_0001,
            threads,
            parallel_list: true,
        }
    }

    /// `aa-equiv-rc5.88+erfc` X-B2-1 benchmark configuration (`N = 32,000`).
    #[must_use]
    pub const fn aa_equiv(threads: usize) -> Self {
        Self {
            rc: 5.88,
            coulomb: true,
            ..Self::lj_rc25(threads)
        }
    }

    /// Checked total atom count `N = 4 * cells_per_side^3` that fits in both `usize` and `u32` (for neighbour indices).
    #[must_use]
    pub const fn checked_n_atoms(&self) -> Option<usize> {
        let Some(c2) = self.cells_per_side.checked_mul(self.cells_per_side) else {
            return None;
        };
        let Some(c3) = c2.checked_mul(self.cells_per_side) else {
            return None;
        };
        let Some(n) = c3.checked_mul(4) else {
            return None;
        };
        if n > u32::MAX as usize {
            return None;
        }
        Some(n)
    }

    /// Total atom count `N = 4 * cells_per_side^3`.
    #[must_use]
    pub const fn n_atoms(&self) -> usize {
        4 * self.cells_per_side * self.cells_per_side * self.cells_per_side
    }
}

/// Abramowitz & Stegun 7.1.26 approximation to `erfc(x)` for `x >= 0` (max error < 1.5e-7).
#[inline]
#[must_use]
pub fn erfc_as7126(x: f64) -> f64 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    poly * (-x * x).exp()
}

/// Pair energy `u(r)` and scalar force factor `f_over_r = -(1/r) dU/dr` for LJ 12-6 + optional erfc-damped Coulomb.
///
/// The force vector on atom `i` from atom `j` is `F_ij = f_over_r * (r_i - r_j)`.
#[inline]
#[must_use]
pub fn pair_energy_and_f_over_r(
    r2: f64,
    qi_qj: f64,
    coulomb: bool,
    alpha: f64,
) -> (f64, f64) {
    let inv_r2 = 1.0 / r2;
    let inv_r6 = inv_r2 * inv_r2 * inv_r2;
    let inv_r12 = inv_r6 * inv_r6;
    let mut u = 4.0 * (inv_r12 - inv_r6);
    let mut f_over_r = 24.0 * (2.0 * inv_r12 - inv_r6) * inv_r2;
    if coulomb {
        let r = r2.sqrt();
        let inv_r = 1.0 / r;
        let ar = alpha * r;
        let erfc_ar = erfc_as7126(ar);
        let exp_term = FRAC_2_SQRT_PI * alpha * (-ar * ar).exp();
        u += qi_qj * erfc_ar * inv_r;
        f_over_r += qi_qj * (erfc_ar * inv_r + exp_term) * inv_r2;
    }
    (u, f_over_r)
}

#[inline]
fn min_image(d: f64, box_l: f64, inv_box_l: f64) -> f64 {
    d - box_l * (d * inv_box_l).round()
}

#[inline]
fn wrap_pos(x: f64, box_l: f64) -> f64 {
    let mut y = x % box_l;
    if y < 0.0 {
        y += box_l;
    }
    if y >= box_l {
        y = 0.0;
    }
    y
}

struct Xorshift64 {
    state: u64,
}

impl Xorshift64 {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in `(-0.5, 0.5)`.
    fn uniform_centered(&mut self) -> f64 {
        let u = (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64));
        u - 0.5
    }
}

/// Full Verlet neighbour list (CSR layout per atom).
#[derive(Clone, Debug, Default)]
pub struct NeighbourList {
    pub offsets: Vec<usize>,
    pub entries: Vec<u32>,
    pub builds: usize,
}

impl NeighbourList {
    /// Mean neighbours per atom.
    #[must_use]
    pub fn mean_per_atom(&self) -> f64 {
        let n = self.offsets.len().saturating_sub(1);
        if n == 0 {
            0.0
        } else {
            self.entries.len() as f64 / n as f64
        }
    }
}

/// Simulation state in structure-of-arrays layout.
pub struct MdSystem {
    pub cfg: MdConfig,
    pub box_l: f64,
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub z: Vec<f64>,
    pub vx: Vec<f64>,
    pub vy: Vec<f64>,
    pub vz: Vec<f64>,
    pub fx: Vec<f64>,
    pub fy: Vec<f64>,
    pub fz: Vec<f64>,
    pub u_atom: Vec<f64>,
    pub q: Vec<f64>,
    pub list: NeighbourList,
    pub potential_energy: f64,
}

/// Summary of one timed run.
#[derive(Clone, Debug)]
pub struct RunReport {
    pub n_atoms: usize,
    pub threads: usize,
    pub timed_steps: usize,
    pub total_wall_ns: u128,
    pub list_wall_ns: u128,
    pub ns_per_atom_step: f64,
    pub list_frac: f64,
    pub neigh_per_atom: f64,
    pub initial_total_energy: f64,
    pub final_total_energy: f64,
    pub drift_per_atom: f64,
    pub rel_drift: f64,
    pub final_temp: f64,
    pub list_builds: usize,
}

impl MdSystem {
    /// Construct an FCC periodic system with zero-momentum deterministic initial velocities at `cfg.temp0`.
    ///
    /// # Panics
    /// Panics if `cfg.threads` is not in `1..=MAX_THREADS` or `cfg.cells_per_side == 0`.
    #[must_use]
    pub fn new(cfg: MdConfig) -> Self {
        assert!(
            (1..=MAX_THREADS).contains(&cfg.threads),
            "threads {} outside RULE 1.1 cap 1..={MAX_THREADS}",
            cfg.threads
        );
        assert!(cfg.cells_per_side > 0, "cells_per_side must be > 0");
        assert!(cfg.rebuild_interval > 0, "rebuild_interval must be > 0");
        assert!(cfg.rho.is_finite() && cfg.rho > 0.0, "rho must be positive and finite");
        assert!(cfg.rc.is_finite() && cfg.rc > 0.0, "rc must be positive and finite");
        assert!(cfg.skin.is_finite() && cfg.skin >= 0.0, "skin must be non-negative and finite");
        assert!(cfg.dt.is_finite() && cfg.dt > 0.0, "dt must be positive and finite");
        assert!(cfg.temp0.is_finite() && cfg.temp0 >= 0.0, "temp0 must be non-negative and finite");
        assert!(cfg.charge_mag.is_finite(), "charge_mag must be finite");
        if cfg.coulomb {
            assert!(cfg.alpha.is_finite() && cfg.alpha > 0.0, "alpha must be positive and finite when coulomb is enabled");
        }
        let n = cfg.checked_n_atoms().unwrap_or_else(|| {
            panic!(
                "cells_per_side={} overflows u32-indexed atom count",
                cfg.cells_per_side
            )
        });
        let box_l = (n as f64 / cfg.rho).cbrt();
        assert!(
            cfg.rc + cfg.skin < 0.5 * box_l,
            "r_list={} >= box_l/2={} violates periodic minimum-image convention (increase cells_per_side)",
            cfg.rc + cfg.skin,
            0.5 * box_l
        );
        let a = box_l / cfg.cells_per_side as f64;
        let basis = [
            (0.0, 0.0, 0.0),
            (0.0, 0.5 * a, 0.5 * a),
            (0.5 * a, 0.0, 0.5 * a),
            (0.5 * a, 0.5 * a, 0.0),
        ];

        let mut x = Vec::with_capacity(n);
        let mut y = Vec::with_capacity(n);
        let mut z = Vec::with_capacity(n);
        let mut q = Vec::with_capacity(n);
        let mut idx = 0usize;
        for ix in 0..cfg.cells_per_side {
            for iy in 0..cfg.cells_per_side {
                for iz in 0..cfg.cells_per_side {
                    for &(bx, by, bz) in &basis {
                        x.push(wrap_pos(ix as f64 * a + bx, box_l));
                        y.push(wrap_pos(iy as f64 * a + by, box_l));
                        z.push(wrap_pos(iz as f64 * a + bz, box_l));
                        q.push(if idx.is_multiple_of(2) {
                            cfg.charge_mag
                        } else {
                            -cfg.charge_mag
                        });
                        idx += 1;
                    }
                }
            }
        }

        let mut rng = Xorshift64::new(cfg.seed);
        let mut vx = Vec::with_capacity(n);
        let mut vy = Vec::with_capacity(n);
        let mut vz = Vec::with_capacity(n);
        let (mut sx, mut sy, mut sz) = (0.0, 0.0, 0.0);
        for _ in 0..n {
            let ux = rng.uniform_centered();
            let uy = rng.uniform_centered();
            let uz = rng.uniform_centered();
            sx += ux;
            sy += uy;
            sz += uz;
            vx.push(ux);
            vy.push(uy);
            vz.push(uz);
        }
        let inv_n = 1.0 / n as f64;
        let (mx, my, mz) = (sx * inv_n, sy * inv_n, sz * inv_n);
        let mut ke2 = 0.0;
        for i in 0..n {
            vx[i] -= mx;
            vy[i] -= my;
            vz[i] -= mz;
            ke2 += vx[i] * vx[i] + vy[i] * vy[i] + vz[i] * vz[i];
        }
        let scale = if cfg.temp0 == 0.0 || ke2 == 0.0 {
            0.0
        } else {
            (3.0 * (n.saturating_sub(1)) as f64 * cfg.temp0 / ke2).sqrt()
        };
        for i in 0..n {
            vx[i] *= scale;
            vy[i] *= scale;
            vz[i] *= scale;
        }

        let mut sys = Self {
            cfg,
            box_l,
            x,
            y,
            z,
            vx,
            vy,
            vz,
            fx: vec![0.0; n],
            fy: vec![0.0; n],
            fz: vec![0.0; n],
            u_atom: vec![0.0; n],
            q,
            list: NeighbourList::default(),
            potential_energy: 0.0,
        };
        sys.rebuild_list();
        sys.compute_forces();
        sys
    }

    /// Kinetic energy `0.5 * sum v_i^2`.
    #[must_use]
    pub fn kinetic_energy(&self) -> f64 {
        let mut s = 0.0;
        for i in 0..self.x.len() {
            s += self.vx[i] * self.vx[i] + self.vy[i] * self.vy[i] + self.vz[i] * self.vz[i];
        }
        0.5 * s
    }

    /// Total energy `K + U`.
    #[must_use]
    pub fn total_energy(&self) -> f64 {
        self.kinetic_energy() + self.potential_energy
    }

    /// Instantaneous reduced temperature `2 K / (3 (N - 1))`.
    #[must_use]
    pub fn temperature(&self) -> f64 {
        let dof = 3.0 * self.x.len().saturating_sub(1).max(1) as f64;
        2.0 * self.kinetic_energy() / dof
    }

    /// Build the cell-linked full Verlet neighbour list for cutoff `r_list = rc + skin`.
    pub fn rebuild_list(&mut self) {
        let n = self.x.len();
        let r_list = self.cfg.rc + self.cfg.skin;
        let r_list2 = r_list * r_list;
        let box_l = self.box_l;
        let inv_box_l = 1.0 / box_l;

        // Cell grid with at least 3 cells per dimension when box_l >= 3 * r_list; otherwise direct scan.
        let nc = ((box_l / r_list).floor() as usize).max(1);
        let use_cells = nc >= 3;
        let (cell_offsets, cell_atoms) = if use_cells {
            let n_cells = nc * nc * nc;
            let inv_cell = nc as f64 * inv_box_l;
            let mut counts = vec![0usize; n_cells];
            let mut atom_cell = vec![0usize; n];
            for i in 0..n {
                let cx = ((self.x[i] * inv_cell) as usize).min(nc - 1);
                let cy = ((self.y[i] * inv_cell) as usize).min(nc - 1);
                let cz = ((self.z[i] * inv_cell) as usize).min(nc - 1);
                let cid = (cx * nc + cy) * nc + cz;
                atom_cell[i] = cid;
                counts[cid] += 1;
            }
            let mut offsets = vec![0usize; n_cells + 1];
            for c in 0..n_cells {
                offsets[c + 1] = offsets[c] + counts[c];
            }
            let mut cursor = offsets[..n_cells].to_vec();
            let mut atoms = vec![0u32; n];
            for (i, &cid) in atom_cell.iter().enumerate() {
                atoms[cursor[cid]] = i as u32;
                cursor[cid] += 1;
            }
            (offsets, atoms)
        } else {
            (Vec::new(), Vec::new())
        };

        let threads = if self.cfg.parallel_list {
            self.cfg.threads
        } else {
            1
        };
        let x = &self.x;
        let y = &self.y;
        let z = &self.z;
        let inv_cell = nc as f64 * inv_box_l;

        let build_chunk = |start: usize, end: usize| -> (Vec<usize>, Vec<u32>) {
            let mut local_counts = Vec::with_capacity(end - start);
            let mut local_entries = Vec::with_capacity((end - start) * 64);
            for i in start..end {
                let xi = x[i];
                let yi = y[i];
                let zi = z[i];
                let before = local_entries.len();
                if use_cells {
                    let cx = ((xi * inv_cell) as usize).min(nc - 1);
                    let cy = ((yi * inv_cell) as usize).min(nc - 1);
                    let cz = ((zi * inv_cell) as usize).min(nc - 1);
                    for dx in [nc - 1, 0, 1] {
                        let nx = (cx + dx) % nc;
                        for dy in [nc - 1, 0, 1] {
                            let ny = (cy + dy) % nc;
                            for dz in [nc - 1, 0, 1] {
                                let nz = (cz + dz) % nc;
                                let cid = (nx * nc + ny) * nc + nz;
                                let c_start = cell_offsets[cid];
                                let c_end = cell_offsets[cid + 1];
                                for &ju in &cell_atoms[c_start..c_end] {
                                    let j = ju as usize;
                                    if j == i {
                                        continue;
                                    }
                                    let rx = min_image(xi - x[j], box_l, inv_box_l);
                                    let ry = min_image(yi - y[j], box_l, inv_box_l);
                                    let rz = min_image(zi - z[j], box_l, inv_box_l);
                                    if rx * rx + ry * ry + rz * rz <= r_list2 {
                                        local_entries.push(ju);
                                    }
                                }
                            }
                        }
                    }
                } else {
                    for j in 0..n {
                        if j == i {
                            continue;
                        }
                        let rx = min_image(xi - x[j], box_l, inv_box_l);
                        let ry = min_image(yi - y[j], box_l, inv_box_l);
                        let rz = min_image(zi - z[j], box_l, inv_box_l);
                        if rx * rx + ry * ry + rz * rz <= r_list2 {
                            local_entries.push(j as u32);
                        }
                    }
                }
                local_counts.push(local_entries.len() - before);
            }
            (local_counts, local_entries)
        };

        let chunk_results: Vec<(Vec<usize>, Vec<u32>)> = if threads == 1 {
            vec![build_chunk(0, n)]
        } else {
            let chunk_size = n.div_ceil(threads);
            std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(threads);
                for t in 0..threads {
                    let start = t * chunk_size;
                    if start >= n {
                        break;
                    }
                    let end = (start + chunk_size).min(n);
                    handles.push(s.spawn(move || build_chunk(start, end)));
                }
                handles.into_iter().map(|h| h.join().expect("list worker")).collect()
            })
        };

        let total_entries: usize = chunk_results.iter().map(|(_, e)| e.len()).sum();
        self.list.offsets.clear();
        self.list.offsets.reserve(n + 1);
        self.list.offsets.push(0);
        self.list.entries.clear();
        self.list.entries.reserve(total_entries);
        for (counts, entries) in chunk_results {
            let mut acc = *self.list.offsets.last().expect("nonempty");
            for c in counts {
                acc += c;
                self.list.offsets.push(acc);
            }
            self.list.entries.extend_from_slice(&entries);
        }
        self.list.builds += 1;
    }

    /// Evaluate forces and potential energy using the full Verlet list across `cfg.threads`.
    ///
    /// Potential energies are shifted continuously to zero at `r = cfg.rc` (`u(r) - u(rc)`) so pair
    /// cutoff crossings do not inject step discontinuities into NVE total energy; forces are identical.
    /// Per-atom energies are stored in `u_atom` and summed in ascending atom index order so total
    /// potential energy is bit-for-bit identical across `1..=8` threads.
    pub fn compute_forces(&mut self) {
        let n = self.x.len();
        let rc = self.cfg.rc;
        let rc2 = rc * rc;
        let inv_rc2 = 1.0 / rc2;
        let inv_rc6 = inv_rc2 * inv_rc2 * inv_rc2;
        let u_lj_cut = 4.0 * (inv_rc6 * inv_rc6 - inv_rc6);
        let u_coul_cut = if self.cfg.coulomb {
            erfc_as7126(self.cfg.alpha * rc) / rc
        } else {
            0.0
        };
        let box_l = self.box_l;
        let inv_box_l = 1.0 / box_l;
        let coulomb = self.cfg.coulomb;
        let alpha = self.cfg.alpha;
        let x = &self.x;
        let y = &self.y;
        let z = &self.z;
        let q = &self.q;
        let offsets = &self.list.offsets;
        let entries = &self.list.entries;
        let threads = self.cfg.threads;

        let eval_slice =
            |start: usize, fxs: &mut [f64], fys: &mut [f64], fzs: &mut [f64], us: &mut [f64]| {
                for (local_idx, (((fx_out, fy_out), fz_out), u_out)) in fxs
                    .iter_mut()
                    .zip(fys.iter_mut())
                    .zip(fzs.iter_mut())
                    .zip(us.iter_mut())
                    .enumerate()
                {
                    let i = start + local_idx;
                    let xi = x[i];
                    let yi = y[i];
                    let zi = z[i];
                    let qi = q[i];
                    let mut fxi = 0.0;
                    let mut fyi = 0.0;
                    let mut fzi = 0.0;
                    let mut ui = 0.0;
                    let list_start = offsets[i];
                    let list_end = offsets[i + 1];
                    for &ju in &entries[list_start..list_end] {
                        let j = ju as usize;
                        let rx = min_image(xi - x[j], box_l, inv_box_l);
                        let ry = min_image(yi - y[j], box_l, inv_box_l);
                        let rz = min_image(zi - z[j], box_l, inv_box_l);
                        let r2 = rx * rx + ry * ry + rz * rz;
                        if r2 < rc2 {
                            let qi_qj = qi * q[j];
                            let (u_raw, f_over_r) =
                                pair_energy_and_f_over_r(r2, qi_qj, coulomb, alpha);
                            let u_shift = if coulomb {
                                u_lj_cut + qi_qj * u_coul_cut
                            } else {
                                u_lj_cut
                            };
                            ui += u_raw - u_shift;
                            fxi += f_over_r * rx;
                            fyi += f_over_r * ry;
                            fzi += f_over_r * rz;
                        }
                    }
                    *fx_out = fxi;
                    *fy_out = fyi;
                    *fz_out = fzi;
                    *u_out = ui;
                }
            };

        if threads == 1 {
            eval_slice(0, &mut self.fx, &mut self.fy, &mut self.fz, &mut self.u_atom);
        } else {
            let chunk_size = n.div_ceil(threads);
            std::thread::scope(|s| {
                let mut handles = Vec::with_capacity(threads);
                let mut fx_chunks = self.fx.chunks_mut(chunk_size);
                let mut fy_chunks = self.fy.chunks_mut(chunk_size);
                let mut fz_chunks = self.fz.chunks_mut(chunk_size);
                let mut u_chunks = self.u_atom.chunks_mut(chunk_size);
                let mut start = 0usize;
                while let (Some(fxc), Some(fyc), Some(fzc), Some(uc)) = (
                    fx_chunks.next(),
                    fy_chunks.next(),
                    fz_chunks.next(),
                    u_chunks.next(),
                ) {
                    let len = fxc.len();
                    handles.push(s.spawn(move || eval_slice(start, fxc, fyc, fzc, uc)));
                    start += len;
                }
                for h in handles {
                    h.join().expect("force worker");
                }
            });
        }
        // Each pair (i, j) appears twice in the full Verlet list; sum in index order for thread invariance.
        let u_double: f64 = self.u_atom.iter().copied().sum();
        self.potential_energy = 0.5 * u_double;
    }

    /// Perform one Velocity-Verlet step, returning list-build nanoseconds if rebuilt on this step.
    pub fn step(&mut self, step_index: usize) -> u128 {
        let n = self.x.len();
        let dt = self.cfg.dt;
        let half_dt = 0.5 * dt;
        let box_l = self.box_l;

        for i in 0..n {
            self.vx[i] += half_dt * self.fx[i];
            self.vy[i] += half_dt * self.fy[i];
            self.vz[i] += half_dt * self.fz[i];
            self.x[i] = wrap_pos(self.x[i] + dt * self.vx[i], box_l);
            self.y[i] = wrap_pos(self.y[i] + dt * self.vy[i], box_l);
            self.z[i] = wrap_pos(self.z[i] + dt * self.vz[i], box_l);
        }

        let list_ns = if step_index > 0 && step_index.is_multiple_of(self.cfg.rebuild_interval) {
            let t0 = Instant::now();
            self.rebuild_list();
            t0.elapsed().as_nanos()
        } else {
            0
        };

        self.compute_forces();

        for i in 0..n {
            self.vx[i] += half_dt * self.fx[i];
            self.vy[i] += half_dt * self.fy[i];
            self.vz[i] += half_dt * self.fz[i];
        }
        list_ns
    }

    /// Execute `warmup_steps` (untimed) followed by `timed_steps` and return timing + drift metrics.
    pub fn run_benchmark(&mut self, warmup_steps: usize, timed_steps: usize) -> RunReport {
        for s in 1..=warmup_steps {
            let _ = self.step(s);
        }
        let e0 = self.total_energy();
        let builds_before = self.list.builds;
        let mut list_wall_ns = 0u128;
        let t_start = Instant::now();
        for s in 1..=timed_steps {
            list_wall_ns += self.step(warmup_steps + s);
        }
        let total_wall_ns = t_start.elapsed().as_nanos();
        let e1 = self.total_energy();
        let n = self.x.len();
        let denom = (n as f64) * (timed_steps.max(1) as f64);
        let ns_per_atom_step = total_wall_ns as f64 / denom;
        let list_frac = if total_wall_ns == 0 {
            0.0
        } else {
            list_wall_ns as f64 / total_wall_ns as f64
        };
        let drift_per_atom = (e1 - e0).abs() / n as f64;
        let rel_drift = if e0.abs() > 0.0 {
            (e1 - e0).abs() / e0.abs()
        } else {
            0.0
        };
        RunReport {
            n_atoms: n,
            threads: self.cfg.threads,
            timed_steps,
            total_wall_ns,
            list_wall_ns,
            ns_per_atom_step,
            list_frac,
            neigh_per_atom: self.list.mean_per_atom(),
            initial_total_energy: e0,
            final_total_energy: e1,
            drift_per_atom,
            rel_drift,
            final_temp: self.temperature(),
            list_builds: self.list.builds - builds_before,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn pair_force_and_energy_match_closed_form_and_finite_difference() {
        let alpha = 0.53;
        let qiqj = -0.0025;
        let h = 1.0e-6;
        for r in [0.95_f64, 1.122_462_048_309_373, 2.0, 4.5] {
            let (u_lj, f_lj) = pair_energy_and_f_over_r(r * r, 0.0, false, alpha);
            // Closed-form LJ 12-6
            let inv_r6 = 1.0 / r.powi(6);
            let want_u_lj = 4.0 * (inv_r6 * inv_r6 - inv_r6);
            let want_f_lj = 24.0 * (2.0 * inv_r6 * inv_r6 - inv_r6) / (r * r);
            assert!((u_lj - want_u_lj).abs() < 1e-12, "r={r}: u_lj={u_lj} vs {want_u_lj}");
            assert!((f_lj - want_f_lj).abs() < 1e-12, "r={r}: f_lj={f_lj} vs {want_f_lj}");

            // LJ + erfc-damped Coulomb vs central finite difference -(U(r+h) - U(r-h)) / (2 h r)
            let (u_plus, _) = pair_energy_and_f_over_r((r + h) * (r + h), qiqj, true, alpha);
            let (u_minus, _) = pair_energy_and_f_over_r((r - h) * (r - h), qiqj, true, alpha);
            let (_, f_tot) = pair_energy_and_f_over_r(r * r, qiqj, true, alpha);
            let fd_f_over_r = -(u_plus - u_minus) / (2.0 * h * r);
            assert!(
                (f_tot - fd_f_over_r).abs() < 1e-7,
                "r={r}: analytic f/r={f_tot} vs fd={fd_f_over_r}"
            );
        }
    }

    #[test]
    fn cell_linked_neighbour_list_matches_exhaustive_all_pairs_and_rebuilds() {
        // cells_per_side=7 -> N=1372, box_l ≈ 11.76, r_list = 2.8 => nc = 4 >= 3 (exercises cell grid!)
        let cfg = MdConfig {
            cells_per_side: 7,
            rc: 2.5,
            skin: 0.3,
            threads: 4,
            ..MdConfig::lj_rc25(4)
        };
        let mut sys = MdSystem::new(cfg);
        let n = sys.x.len();
        let r_list = cfg.rc + cfg.skin;
        let r_list2 = r_list * r_list;
        let box_l = sys.box_l;
        assert!(
            (box_l / r_list).floor() as usize >= 3,
            "test must exercise the 3D cell-linked grid (nc >= 3)"
        );
        let inv_box_l = 1.0 / box_l;

        for i in 0..n {
            let mut want = BTreeSet::new();
            for j in 0..n {
                if i == j {
                    continue;
                }
                let rx = min_image(sys.x[i] - sys.x[j], box_l, inv_box_l);
                let ry = min_image(sys.y[i] - sys.y[j], box_l, inv_box_l);
                let rz = min_image(sys.z[i] - sys.z[j], box_l, inv_box_l);
                if rx * rx + ry * ry + rz * rz <= r_list2 {
                    want.insert(j as u32);
                }
            }
            let got: BTreeSet<u32> = sys.list.entries[sys.list.offsets[i]..sys.list.offsets[i + 1]]
                .iter()
                .copied()
                .collect();
            assert_eq!(got, want, "atom {i} neighbour set mismatch");
        }

        // Verify rebuild triggers exactly every rebuild_interval (10) steps.
        let builds0 = sys.list.builds;
        for step in 1..=25 {
            let _ = sys.step(step);
        }
        assert_eq!(sys.list.builds - builds0, 2, "steps 10 and 20 trigger rebuilds");
    }

    #[test]
    fn multithreaded_forces_match_single_thread_deterministically() {
        let cfg1 = MdConfig {
            cells_per_side: 6,
            rc: 2.5,
            coulomb: true,
            threads: 1,
            ..MdConfig::lj_rc25(1)
        };
        let cfg4 = MdConfig { threads: 4, ..cfg1 };
        let sys1 = MdSystem::new(cfg1);
        let sys4 = MdSystem::new(cfg4);
        assert_eq!(
            sys1.potential_energy.to_bits(),
            sys4.potential_energy.to_bits(),
            "U1={} vs U4={} (must be bit-for-bit identical across thread counts)",
            sys1.potential_energy,
            sys4.potential_energy
        );
        for i in 0..sys1.x.len() {
            assert_eq!(sys1.fx[i].to_bits(), sys4.fx[i].to_bits(), "fx[{i}] mismatch");
            assert_eq!(sys1.fy[i].to_bits(), sys4.fy[i].to_bits(), "fy[{i}] mismatch");
            assert_eq!(sys1.fz[i].to_bits(), sys4.fz[i].to_bits(), "fz[{i}] mismatch");
        }
    }

    #[test]
    fn nve_energy_drift_stays_small_over_1000_steps() {
        let cfg = MdConfig {
            cells_per_side: 5, // N = 500
            rc: 2.5,
            coulomb: true,
            threads: 2,
            ..MdConfig::lj_rc25(2)
        };
        let mut sys = MdSystem::new(cfg);
        let rep = sys.run_benchmark(10, 1_000);
        assert!(
            rep.rel_drift < 1e-3,
            "NVE relative drift too large: rel={} per_atom={} (E0={}, E1={})",
            rep.rel_drift,
            rep.drift_per_atom,
            rep.initial_total_energy,
            rep.final_total_energy
        );
        assert!(
            rep.drift_per_atom < 5e-3,
            "NVE drift/atom too large: {}",
            rep.drift_per_atom
        );
    }

    #[test]
    #[should_panic(expected = "minimum-image convention")]
    fn refuses_cutoff_violating_minimum_image_convention() {
        let cfg = MdConfig {
            cells_per_side: 4, // box_l ≈ 6.72, box_l/2 ≈ 3.36 < r_list = 6.18
            ..MdConfig::aa_equiv(1)
        };
        let _ = MdSystem::new(cfg);
    }

    #[test]
    fn checked_n_atoms_guards_u32_and_usize_overflow() {
        assert_eq!(MdConfig::lj_rc25(1).checked_n_atoms(), Some(32_000));
        let u32_over = MdConfig {
            cells_per_side: 1_024, // 4 * 1024^3 == 2^32 > u32::MAX
            ..MdConfig::lj_rc25(1)
        };
        assert_eq!(u32_over.checked_n_atoms(), None);
        let usize_over = MdConfig {
            cells_per_side: 5_000_000,
            ..MdConfig::lj_rc25(1)
        };
        assert_eq!(usize_over.checked_n_atoms(), None);
    }
}
