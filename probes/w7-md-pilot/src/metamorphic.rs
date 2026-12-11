//! Parameterized rigid-motion (`SE(3)` isolated & periodic lattice symmetries) and Ewald
//! `alpha`-splitting metamorphic verification batteries (`BD-188.06`, `BD-188.09`; `CG3-03`, `CG2-03`).
//!
//! Taking the force provider as a generic parameter `F: ForceProvider` lets `BD-188.06` run this
//! exact battery on the honest all-atom engine and lets `BD-188.09` run the exact same battery on
//! `BD-188.07`'s planted `PD-28` pair force to verify the `ΣF = 0` criterion fails.

#![forbid(unsafe_code)]

use std::f64::consts::TAU;

use crate::bonded::{AllAtomSystem, AllAtomTermMask, BoundaryCondition, evaluate_all_atom_forces};
use crate::electrostatics::ElectrostaticsScheme;
use crate::log::SplitMix64;
use crate::system::wrap_coord;
use crate::verlet::ForceProvider;

/// Declared `SE(3)` energy-invariance tolerance for isolated systems (`CG3-03`: `1e-12`).
pub const ISOLATED_ENERGY_TOL: f64 = 1.0e-12;

/// Declared `SE(3)` force-equivariance tolerance for isolated systems (chosen, §21.2).
pub const ISOLATED_FORCE_TOL: f64 = 1.0e-10;

/// Declared Newton's-third-law `|ΣF|` relative tolerance (chosen, §21.2).
pub const NEWTON3_REL_TOL: f64 = 1.0e-11;

/// Declared periodic energy/force tolerances under cell-consistent operations (chosen, §21.2).
pub const PERIODIC_ENERGY_TOL: f64 = 1.0e-10;
pub const PERIODIC_FORCE_TOL: f64 = 1.0e-9;

/// Declared Ewald `alpha`-splitting invariance target (`CG2-03`: `1e-8`, marked chosen for probe).
pub const EWALD_SPLITTING_REL_TOL: f64 = 1.0e-8;

/// Failure diagnostic returned by the rigid-motion metamorphic battery (`BD-188.06`, `BD-188.09`).
#[derive(Clone, Debug, PartialEq)]
pub struct RigidMotionFailure {
    pub seed: u64,
    pub case_index: usize,
    pub criterion: &'static str,
    pub motion_desc: String,
    pub deviation: f64,
    pub tolerance: f64,
}

/// Worst observed deviations across a passing rigid-motion metamorphic battery.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigidMotionReport {
    pub cases: usize,
    pub max_energy_dev: f64,
    pub max_force_dev: f64,
    pub max_sigma_f_norm: f64,
}

/// Apply a `3x3` orthogonal matrix `rot` and translation `trans` to `v`: `rot * v + trans`.
#[inline]
#[must_use]
pub fn apply_se3(rot: &[[f64; 3]; 3], trans: [f64; 3], v: [f64; 3]) -> [f64; 3] {
    let rv = mat_vec(rot, v);
    [rv[0] + trans[0], rv[1] + trans[1], rv[2] + trans[2]]
}

/// Multiply a `3x3` matrix by a 3-vector.
#[inline]
#[must_use]
pub fn mat_vec(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Construct a proper rotation matrix `R ∈ SO(3)` around unit axis `axis` by `angle_rad`
/// via Rodrigues' rotation formula.
#[must_use]
pub fn rotation_matrix_axis_angle(axis: [f64; 3], angle_rad: f64) -> [[f64; 3]; 3] {
    let norm = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let (ux, uy, uz) = if norm > 0.0 {
        (axis[0] / norm, axis[1] / norm, axis[2] / norm)
    } else {
        (0.0, 0.0, 1.0)
    };
    let (s, c) = angle_rad.sin_cos();
    let t = 1.0 - c;
    [
        [t * ux * ux + c, t * ux * uy - s * uz, t * ux * uz + s * uy],
        [t * ux * uy + s * uz, t * uy * uy + c, t * uy * uz - s * ux],
        [t * ux * uz - s * uy, t * uy * uz + s * ux, t * uz * uz + c],
    ]
}

/// Draw a uniform random proper rotation `R ∈ SO(3)` using a unit quaternion from `rng`.
#[must_use]
pub fn random_so3(rng: &mut SplitMix64) -> [[f64; 3]; 3] {
    // Shoemake (1992) uniform quaternion on S^3 -> exact SO(3) matrix.
    let u1 = rng.next_f64();
    let u2 = TAU * rng.next_f64();
    let u3 = TAU * rng.next_f64();
    let s1 = (1.0 - u1).sqrt();
    let s2 = u1.sqrt();
    let x = s1 * u2.sin();
    let y = s1 * u2.cos();
    let z = s2 * u3.sin();
    let w = s2 * u3.cos();
    [
        [
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - z * w),
            2.0 * (x * z + y * w),
        ],
        [
            2.0 * (x * y + z * w),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - x * w),
        ],
        [
            2.0 * (x * z - y * w),
            2.0 * (y * z + x * w),
            1.0 - 2.0 * (x * x + y * y),
        ],
    ]
}

/// Return one of the 24 proper cubic lattice rotation matrices (`SO(3) ∩ O_h`, determinant `+1`).
#[must_use]
pub fn cubic_proper_rotation(index: usize) -> [[f64; 3]; 3] {
    const PERMS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [1, 2, 0],
        [2, 0, 1],
        [0, 2, 1],
        [2, 1, 0],
        [1, 0, 2],
    ];
    // For even permutations (0..3), det(perm) = +1 so product of signs must be +1.
    // For odd permutations (3..6), det(perm) = -1 so product of signs must be -1.
    const EVEN_SIGNS: [[f64; 3]; 4] = [
        [1.0, 1.0, 1.0],
        [1.0, -1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
    ];
    const ODD_SIGNS: [[f64; 3]; 4] = [
        [-1.0, -1.0, -1.0],
        [-1.0, 1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, -1.0],
    ];
    let idx = index % 24;
    let p_idx = idx / 4;
    let s_idx = idx % 4;
    let perm = PERMS[p_idx];
    let signs = if p_idx < 3 {
        EVEN_SIGNS[s_idx]
    } else {
        ODD_SIGNS[s_idx]
    };
    let mut m = [[0.0; 3]; 3];
    for row in 0..3 {
        m[row][perm[row]] = signs[row];
    }
    m
}

/// Parameterized isolated `SE(3)` rigid-motion metamorphic battery (`BD-188.06`, `BD-188.09`; `CG3-03`).
///
/// For each of `cases` seeded configurations (perturbing `base_positions` slightly around their
/// equilibrium geometry) and a random rigid motion `(R ∈ SO(3), t ∈ [-10, 10]^3)`:
/// 1. Checks Newton's third law `|Σ F(r)| <= NEWTON3_REL_TOL * max(|F_i|, 1.0)` on both original
///    and transformed states (`CG3-03` isolated `ΣF = 0` criterion — fails on `PD-28`!).
/// 2. Checks `SE(3)` energy invariance `|E(R r + t) - E(r)| <= ISOLATED_ENERGY_TOL * max(|E|, 1.0)`.
/// 3. Checks `SE(3)` force equivariance `|F(R r + t) - R F(r)| <= ISOLATED_FORCE_TOL * max(|F_i|, 1.0)`.
pub fn run_isolated_rigid_motion_battery<F: ForceProvider>(
    provider: &mut F,
    base_positions: &[[f64; 3]],
    cases: usize,
    seed: u64,
) -> Result<RigidMotionReport, RigidMotionFailure> {
    let n = base_positions.len();
    let mut rng = SplitMix64::new(seed);
    let mut f0 = vec![[0.0; 3]; n];
    let mut f1 = vec![[0.0; 3]; n];
    let mut max_energy_dev = 0.0_f64;
    let mut max_force_dev = 0.0_f64;
    let mut max_sigma_f_norm = 0.0_f64;

    for case in 0..cases {
        let mut r0 = Vec::with_capacity(n);
        for &p in base_positions {
            r0.push([
                p[0] + rng.range_f64(-0.04, 0.04),
                p[1] + rng.range_f64(-0.04, 0.04),
                p[2] + rng.range_f64(-0.04, 0.04),
            ]);
        }
        let rot = random_so3(&mut rng);
        let trans = [
            rng.range_f64(-10.0, 10.0),
            rng.range_f64(-10.0, 10.0),
            rng.range_f64(-10.0, 10.0),
        ];
        let r1: Vec<[f64; 3]> = r0.iter().map(|&p| apply_se3(&rot, trans, p)).collect();

        let e0 = provider.compute_forces(&r0, &mut f0);
        let e1 = provider.compute_forces(&r1, &mut f1);

        let scale_f = max_force_norm(&f0).max(1.0);
        let sigma0 = net_force_norm(&f0);
        let sigma1 = net_force_norm(&f1);
        let sigma_worst = sigma0.max(sigma1);
        if sigma_worst > max_sigma_f_norm {
            max_sigma_f_norm = sigma_worst;
        }
        let sigma_tol = NEWTON3_REL_TOL * scale_f;
        if sigma_worst > sigma_tol {
            return Err(RigidMotionFailure {
                seed,
                case_index: case,
                criterion: "CG3-03 isolated ΣF = 0",
                motion_desc: format!("SE(3) trans={trans:?}"),
                deviation: sigma_worst,
                tolerance: sigma_tol,
            });
        }

        let e_dev = (e1 - e0).abs();
        let e_tol = ISOLATED_ENERGY_TOL * e0.abs().max(1.0);
        if e_dev > max_energy_dev {
            max_energy_dev = e_dev;
        }
        if e_dev > e_tol {
            return Err(RigidMotionFailure {
                seed,
                case_index: case,
                criterion: "CG3-03 isolated SE(3) energy invariance",
                motion_desc: format!("SE(3) trans={trans:?}"),
                deviation: e_dev,
                tolerance: e_tol,
            });
        }

        let f_tol = ISOLATED_FORCE_TOL * scale_f;
        for i in 0..n {
            let rf0 = mat_vec(&rot, f0[i]);
            let diff = [f1[i][0] - rf0[0], f1[i][1] - rf0[1], f1[i][2] - rf0[2]];
            let err = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt();
            if err > max_force_dev {
                max_force_dev = err;
            }
            if err > f_tol {
                return Err(RigidMotionFailure {
                    seed,
                    case_index: case,
                    criterion: "CG3-03 isolated SE(3) force equivariance",
                    motion_desc: format!("SE(3) atom={i} trans={trans:?}"),
                    deviation: err,
                    tolerance: f_tol,
                });
            }
        }
    }

    Ok(RigidMotionReport {
        cases,
        max_energy_dev,
        max_force_dev,
        max_sigma_f_norm,
    })
}

/// Parameterized periodic-boundary lattice-symmetry battery (`BD-188.06`; `CG3-03` PBC).
///
/// Tests ONLY translations modulo the cubic box and proper cubic lattice rotations (`SO(3) ∩ O_h`),
/// because arbitrary rotations are not a symmetry of a periodic box.
pub fn run_periodic_lattice_battery<F: ForceProvider>(
    provider: &mut F,
    base_positions: &[[f64; 3]],
    box_l: f64,
    cases: usize,
    seed: u64,
) -> Result<RigidMotionReport, RigidMotionFailure> {
    let n = base_positions.len();
    let mut rng = SplitMix64::new(seed);
    let mut f0 = vec![[0.0; 3]; n];
    let mut f1 = vec![[0.0; 3]; n];
    let mut max_energy_dev = 0.0_f64;
    let mut max_force_dev = 0.0_f64;
    let mut max_sigma_f_norm = 0.0_f64;

    for case in 0..cases {
        let mut r0 = Vec::with_capacity(n);
        for &p in base_positions {
            r0.push([
                wrap_coord(p[0] + rng.range_f64(-0.03, 0.03), box_l),
                wrap_coord(p[1] + rng.range_f64(-0.03, 0.03), box_l),
                wrap_coord(p[2] + rng.range_f64(-0.03, 0.03), box_l),
            ]);
        }
        let rot_idx = (rng.next_u64() as usize) % 24;
        let rot = cubic_proper_rotation(rot_idx);
        let trans = [
            rng.range_f64(0.0, box_l),
            rng.range_f64(0.0, box_l),
            rng.range_f64(0.0, box_l),
        ];
        let r1: Vec<[f64; 3]> = r0
            .iter()
            .map(|&p| {
                let q = apply_se3(&rot, trans, p);
                [
                    wrap_coord(q[0], box_l),
                    wrap_coord(q[1], box_l),
                    wrap_coord(q[2], box_l),
                ]
            })
            .collect();

        let e0 = provider.compute_forces(&r0, &mut f0);
        let e1 = provider.compute_forces(&r1, &mut f1);

        let scale_f = max_force_norm(&f0).max(1.0);
        let sigma_worst = net_force_norm(&f0).max(net_force_norm(&f1));
        if sigma_worst > max_sigma_f_norm {
            max_sigma_f_norm = sigma_worst;
        }
        let sigma_tol = NEWTON3_REL_TOL * scale_f;
        if sigma_worst > sigma_tol {
            return Err(RigidMotionFailure {
                seed,
                case_index: case,
                criterion: "CG3-03 PBC ΣF = 0",
                motion_desc: format!("PBC cubic_rot={rot_idx} trans={trans:?}"),
                deviation: sigma_worst,
                tolerance: sigma_tol,
            });
        }

        let e_dev = (e1 - e0).abs();
        let e_tol = PERIODIC_ENERGY_TOL * e0.abs().max(1.0);
        if e_dev > max_energy_dev {
            max_energy_dev = e_dev;
        }
        if e_dev > e_tol {
            return Err(RigidMotionFailure {
                seed,
                case_index: case,
                criterion: "CG3-03 PBC energy invariance",
                motion_desc: format!("PBC cubic_rot={rot_idx} trans={trans:?}"),
                deviation: e_dev,
                tolerance: e_tol,
            });
        }

        let f_tol = PERIODIC_FORCE_TOL * scale_f;
        for i in 0..n {
            let rf0 = mat_vec(&rot, f0[i]);
            let diff = [f1[i][0] - rf0[0], f1[i][1] - rf0[1], f1[i][2] - rf0[2]];
            let err = (diff[0] * diff[0] + diff[1] * diff[1] + diff[2] * diff[2]).sqrt();
            if err > max_force_dev {
                max_force_dev = err;
            }
            if err > f_tol {
                return Err(RigidMotionFailure {
                    seed,
                    case_index: case,
                    criterion: "CG3-03 PBC force equivariance",
                    motion_desc: format!("PBC atom={i} cubic_rot={rot_idx} trans={trans:?}"),
                    deviation: err,
                    tolerance: f_tol,
                });
            }
        }
    }

    Ok(RigidMotionReport {
        cases,
        max_energy_dev,
        max_force_dev,
        max_sigma_f_norm,
    })
}

/// Result of varying the Ewald splitting parameter `alpha` (`BD-188.06`; `CG2-03`).
#[derive(Clone, Debug)]
pub struct SplittingReport {
    pub samples: Vec<(f64, f64)>,
    pub max_abs_spread: f64,
    pub max_rel_spread: f64,
}

/// Configuration for [`check_ewald_alpha_splitting_invariance`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EwaldSplittingSpec<'a> {
    pub box_dims: [f64; 3],
    pub alphas: &'a [f64],
    pub real_cutoff: f64,
    pub k_max: u32,
    pub coulomb_constant: f64,
    pub rel_tol: f64,
}

/// Evaluate total periodic Ewald electrostatic energy across a slice of `alphas` and verify
/// invariance within `rel_tol` (`CG2-03`: `< 1e-8`).
pub fn check_ewald_alpha_splitting_invariance(
    base_sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    spec: EwaldSplittingSpec<'_>,
) -> Result<SplittingReport, String> {
    let EwaldSplittingSpec {
        box_dims,
        alphas,
        real_cutoff,
        k_max,
        coulomb_constant,
        rel_tol,
    } = spec;
    let mut samples = Vec::with_capacity(alphas.len());
    let elec_mask = AllAtomTermMask {
        coulomb_real: true,
        coulomb_14: true,
        coulomb_recip: true,
        ..AllAtomTermMask::NONE
    };
    for &alpha in alphas {
        let mut sys = base_sys.clone();
        sys.electrostatics = ElectrostaticsScheme::Ewald {
            alpha,
            real_cutoff,
            k_max,
            coulomb_constant,
        };
        let eval = evaluate_all_atom_forces(
            &sys,
            positions,
            BoundaryCondition::Periodic(box_dims),
            elec_mask,
        );
        samples.push((alpha, eval.total_electrostatic()));
    }
    let min_e = samples
        .iter()
        .map(|&(_, e)| e)
        .fold(f64::INFINITY, f64::min);
    let max_e = samples
        .iter()
        .map(|&(_, e)| e)
        .fold(f64::NEG_INFINITY, f64::max);
    let max_abs_spread = max_e - min_e;
    let denom = samples
        .first()
        .map_or(1.0, |&(_, e)| e.abs().max(1.0));
    let max_rel_spread = max_abs_spread / denom;
    if max_rel_spread > rel_tol {
        Err(format!(
            "Ewald alpha-splitting invariance violated: rel_spread={max_rel_spread:.3e} > tol={rel_tol:.3e} (samples={samples:?})"
        ))
    } else {
        Ok(SplittingReport {
            samples,
            max_abs_spread,
            max_rel_spread,
        })
    }
}

/// Net force Euclidean norm `|sum_i F_i|`.
#[must_use]
pub fn net_force_norm(forces: &[[f64; 3]]) -> f64 {
    let mut s = [0.0; 3];
    for f in forces {
        s[0] += f[0];
        s[1] += f[1];
        s[2] += f[2];
    }
    (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt()
}

/// Maximum per-atom force norm `max_i |F_i|`.
#[must_use]
pub fn max_force_norm(forces: &[[f64; 3]]) -> f64 {
    forces
        .iter()
        .map(|f| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt())
        .fold(0.0_f64, f64::max)
}
