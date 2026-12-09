#![forbid(unsafe_code)]
//! Clean-room pure-Rust Transition-State Search & Confirmation Engine (`FW-54.08`):
//! - Kabsch reactant/product alignment + **Image-Dependent Pair Potential (IDPP)** path
//!   interpolation (Smidstrup et al., *J. Chem. Phys.* **140**, 214106, 2014) with deterministic
//!   transverse symmetry breaking when collinear isomerizations clash (e.g. `HCN -> HNC`).
//! - **Climbing-Image Nudged Elastic Band (CI-NEB)** with Henkelman–Jónsson (2000) improved
//!   upwind tangent and FIRE velocity-damped dynamics (Bitzek et al., 2006).
//! - **Partitioned Rational Function Optimization (P-RFO)** eigenvector-following local TS
//!   refinement in the Eckart internal complement subspace with **Bofill (1994)** TS-preserving
//!   Hessian update and periodic exact central-FD Hessian refresh.
//! - **Mandatory TS Confirmation Gate:** exact Eckart-projected harmonic Hessian (`n_imag == 1`
//!   below `-50 cm^-1`, ignoring residual rigid/grid modes `|ν| < 15 cm^-1`), mass-weighted
//!   downhill **IRC** tracing from `±0.05 Bohr` along the imaginary normal mode + final BFGS
//!   quench, verifying **both** reactant and product basins by canonical `fchem-molgraph`
//!   `MoleculeId` (closed-shell species/complexes) or canonical permutation-invariant covalent
//!   bond-adjacency BLAKE3 digest (open-shell radicals such as `H2 + F -> HF + H`) AND endpoint
//!   energy agreement (`< 1e-5 Ha`). Any unconfirmed TS refuses with
//!   **`FCHEM-RUNG-BARRIER-STATE-MISMATCH`**.
//! - Generic 2-D **Müller–Brown** analytical benchmark potential sharing the exact same
//!   `ci_neb_nd` and `prfo_ts_refine_nd` solvers.
//!
//! Epistemic policy: every transition state, barrier height, frequency, MEP trajectory, and
//! IRC path is strictly **`Estimated`** (`admitted: false`, `grants: []`, `writes_to_chemdb: false`).

use core::f64::consts::PI;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use fchem_elements::Element;
use fchem_molgraph::{AtomSpec, BondOrder, GraphBuilder, Molecule};
use fsci_linalg::{DecompOptions, eigh};

use crate::geom3d::kabsch_rmsd;
use crate::grad::{
    AtomIsotope, DEFAULT_HESSIAN_STEP_BOHR, HarmonicAnalysis, OptConfig, QmEngineSpec,
    ResolvedAtomMass, analyze_harmonic_hessian, compute_cartesian_hessian_fd,
    compute_energy_and_gradient, optimize_with_eval, resolve_isotope_masses_da,
};
use crate::scf::ScfError;
use crate::units::{BOHR_TO_ANGSTROM, HARTREE_TO_KJ_MOL};
use crate::{EpistemicColor, PROVENANCE_TAG};

/// Refusal code mandated by §29.6 and `FW-54.08` for unconfirmed or mismatched transition states.
pub const REFUSAL_BARRIER_STATE_MISMATCH: &str = "FCHEM-RUNG-BARRIER-STATE-MISMATCH";

/// Default imaginary-frequency cutoff [cm^-1] distinguishing a true reactive mode from noise.
pub const DEFAULT_TS_IMAG_CUTOFF_CM_INV: f64 = -50.0;

/// Default initial Cartesian displacement [Bohr] along the unit imaginary mode for ±IRC seeding.
pub const DEFAULT_IRC_INIT_DISP_BOHR: f64 = 0.05;

/// Default maximum endpoint energy mismatch [E_h] required to confirm an IRC basin connection.
pub const DEFAULT_IRC_ENERGY_TOL_EH: f64 = 1.0e-5;

/// Explicit gas-phase vs aqueous solvation note attached to Brauman double-well `S_N2` receipts.
pub const BRAUMAN_SOLVATION_CAVEAT: &str =
    "Gas-phase S_N2 exhibits a Brauman double-well PES with ion-dipole complexes below separated reactants; the central saddle may be submerged relative to separated reactants while remaining positive above the pre-reaction complex. Aqueous solvation elevates the barrier to ~+100 kJ/mol.";

// ---------------------------------------------------------------------------
// 2-D Analytical Müller–Brown Potential (fast unit verification benchmark)
// ---------------------------------------------------------------------------

const MB_A: [f64; 4] = [-200.0, -100.0, -170.0, 15.0];
const MB_AA: [f64; 4] = [-1.0, -1.0, -6.5, 0.7];
const MB_BB: [f64; 4] = [0.0, 0.0, 11.0, 0.6];
const MB_CC: [f64; 4] = [-10.0, -10.0, -6.5, 0.7];
const MB_X0: [f64; 4] = [1.0, 0.0, -0.5, -1.0];
const MB_Y0: [f64; 4] = [0.0, 0.5, 1.5, 1.0];

/// Exact 2-D analytical Müller–Brown potential energy and gradient `(V, [∂V/∂x, ∂V/∂y])`.
#[must_use]
pub fn muller_brown_eval(x: f64, y: f64) -> (f64, [f64; 2]) {
    let mut v = 0.0_f64;
    let mut gx = 0.0_f64;
    let mut gy = 0.0_f64;
    for k in 0..4 {
        let dx = x - MB_X0[k];
        let dy = y - MB_Y0[k];
        let arg = MB_AA[k] * dx * dx + MB_BB[k] * dx * dy + MB_CC[k] * dy * dy;
        let term = MB_A[k] * arg.exp();
        v += term;
        gx += term * (2.0 * MB_AA[k] * dx + MB_BB[k] * dy);
        gy += term * (MB_BB[k] * dx + 2.0 * MB_CC[k] * dy);
    }
    (v, [gx, gy])
}

/// Exact 2-D analytical Müller–Brown Hessian `[H_xx, H_xy, H_yx, H_yy]`.
#[must_use]
pub fn muller_brown_hessian(x: f64, y: f64) -> [f64; 4] {
    let (mut hxx, mut hxy, mut hyy) = (0.0_f64, 0.0_f64, 0.0_f64);
    for k in 0..4 {
        let dx = x - MB_X0[k];
        let dy = y - MB_Y0[k];
        let arg = MB_AA[k] * dx * dx + MB_BB[k] * dx * dy + MB_CC[k] * dy * dy;
        let term = MB_A[k] * arg.exp();
        let px = 2.0 * MB_AA[k] * dx + MB_BB[k] * dy;
        let py = MB_BB[k] * dx + 2.0 * MB_CC[k] * dy;
        hxx += term * (px * px + 2.0 * MB_AA[k]);
        hxy += term * (px * py + MB_BB[k]);
        hyy += term * (py * py + 2.0 * MB_CC[k]);
    }
    [hxx, hxy, hxy, hyy]
}

// ---------------------------------------------------------------------------
// Dense symmetric eigensolver & rigid-body internal complement helpers
// ---------------------------------------------------------------------------

fn sym_eigh(mat: &[f64], n: usize) -> Result<(Vec<f64>, Vec<f64>), ScfError> {
    if n == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    if mat.len() != n * n {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("sym_eigh expected {} entries, got {}", n * n, mat.len()),
            "Pass a square row-major symmetric matrix.",
        ));
    }
    let mut rows = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in 0..n {
            let v = 0.5 * (mat[i * n + j] + mat[j * n + i]);
            if !v.is_finite() {
                return Err(ScfError::new(
                    "FCHEM-NUM-NONFINITE",
                    "non-finite entry passed to sym_eigh",
                    "Check energy/gradient evaluations for NaN or Inf.",
                ));
            }
            rows[i][j] = v;
        }
    }
    let res = eigh(&rows, DecompOptions::default()).map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("symmetric eigendecomposition failed: {e:?}"),
            "Inspect Hessian conditioning.",
        )
    })?;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| res.eigenvalues[a].total_cmp(&res.eigenvalues[b]));
    let mut eigs = Vec::with_capacity(n);
    let mut vecs = vec![0.0_f64; n * n];
    for (col, &orig) in order.iter().enumerate() {
        eigs.push(res.eigenvalues[orig]);
        for row in 0..n {
            vecs[row * n + col] = res.eigenvectors[row][orig];
        }
    }
    Ok((eigs, vecs))
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn norm2(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

fn max_abs(a: &[f64]) -> f64 {
    a.iter().map(|v| v.abs()).fold(0.0_f64, f64::max)
}

fn flatten_3d(coords: &[[f64; 3]]) -> Vec<f64> {
    let mut out = Vec::with_capacity(3 * coords.len());
    for c in coords {
        out.extend_from_slice(c);
    }
    out
}

fn unflatten_3d(v: &[f64]) -> Vec<[f64; 3]> {
    v.as_chunks::<3>().0.to_vec()
}

fn centroid_3d(coords: &[[f64; 3]]) -> [f64; 3] {
    if coords.is_empty() {
        return [0.0; 3];
    }
    let mut c = [0.0_f64; 3];
    for p in coords {
        c[0] += p[0];
        c[1] += p[1];
        c[2] += p[2];
    }
    let inv = 1.0 / (coords.len() as f64);
    [c[0] * inv, c[1] * inv, c[2] * inv]
}

fn center_3d(coords: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let c = centroid_3d(coords);
    coords
        .iter()
        .map(|p| [p[0] - c[0], p[1] - c[1], p[2] - c[2]])
        .collect()
}

/// Build an orthonormal column basis `Q_int` (`dim x n_int`) spanning the orthogonal complement
/// of the 3 translations + 2 or 3 unweighted Cartesian rotations of a 3-D molecule.
fn cartesian_internal_basis(coords: &[[f64; 3]]) -> Result<Vec<Vec<f64>>, ScfError> {
    let n = coords.len();
    let dim = 3 * n;
    let q = center_3d(coords);
    let mut rigid: Vec<Vec<f64>> = Vec::with_capacity(6);
    for axis in 0..3 {
        let mut v = vec![0.0_f64; dim];
        for a in 0..n {
            v[3 * a + axis] = 1.0;
        }
        rigid.push(v);
    }
    // 3 Cartesian infinitesimal rotations about centroid along x, y, z; MGS drops the null
    // axial rotation automatically for linear molecules!
    for axis in 0..3 {
        let mut e = [0.0_f64; 3];
        e[axis] = 1.0;
        let mut v = vec![0.0_f64; dim];
        for (a, qa) in q.iter().enumerate() {
            v[3 * a] = e[1] * qa[2] - e[2] * qa[1];
            v[3 * a + 1] = e[2] * qa[0] - e[0] * qa[2];
            v[3 * a + 2] = e[0] * qa[1] - e[1] * qa[0];
        }
        rigid.push(v);
    }
    let mut d_basis: Vec<Vec<f64>> = Vec::with_capacity(6);
    for mut v in rigid {
        for _ in 0..2 {
            for col in &d_basis {
                let p = dot(&v, col);
                for (vi, &ci) in v.iter_mut().zip(col.iter()) {
                    *vi -= p * ci;
                }
            }
        }
        let nrm = norm2(&v);
        if nrm > 1.0e-7 {
            for vi in &mut v {
                *vi /= nrm;
            }
            d_basis.push(v);
        }
    }
    let n_int = dim.saturating_sub(d_basis.len());
    let mut q_int: Vec<Vec<f64>> = Vec::with_capacity(n_int);
    for k in 0..dim {
        if q_int.len() == n_int {
            break;
        }
        let mut v = vec![0.0_f64; dim];
        v[k] = 1.0;
        for _ in 0..2 {
            for col in d_basis.iter().chain(q_int.iter()) {
                let p = dot(&v, col);
                for (vi, &ci) in v.iter_mut().zip(col.iter()) {
                    *vi -= p * ci;
                }
            }
        }
        let nrm = norm2(&v);
        if nrm > 1.0e-7 {
            for vi in &mut v {
                *vi /= nrm;
            }
            q_int.push(v);
        }
    }
    Ok(q_int)
}

// ---------------------------------------------------------------------------
// Kabsch alignment & IDPP initial band interpolation (Smidstrup et al. 2014)
// ---------------------------------------------------------------------------

/// Configuration for Image-Dependent Pair Potential (IDPP) band interpolation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IdppConfig {
    /// Total number of images in the band including fixed endpoints (`>= 3`, typically `7..=11`).
    pub n_images: usize,
    /// NEB spring constant during IDPP pre-optimization.
    pub spring_k: f64,
    /// Maximum FIRE optimization iterations for IDPP path relaxation.
    pub max_iter: usize,
    /// Maximum single-image Euclidean gradient norm tolerance for IDPP convergence.
    pub force_tol: f64,
    /// Maximum per-atom displacement step [Bohr] during IDPP relaxation.
    pub max_step_bohr: f64,
    /// Transverse symmetry-breaking amplitude [Bohr] applied when linear interpolation causes
    /// an interatomic clash on a collinear/coplanar pathway (e.g. `HCN -> HNC`).
    pub transverse_kick_bohr: f64,
    /// Minimum pair distance ratio `d_lin / min(d_R, d_P)` below which a clash is detected.
    pub clash_ratio_thresh: f64,
    /// Whether to Kabsch-align the product onto the reactant before interpolation.
    pub kabsch_align: bool,
}

impl Default for IdppConfig {
    fn default() -> Self {
        Self {
            n_images: 7,
            spring_k: 1.0,
            max_iter: 300,
            force_tol: 1.0e-3,
            max_step_bohr: 0.12,
            transverse_kick_bohr: 0.65,
            clash_ratio_thresh: 0.65,
            kabsch_align: true,
        }
    }
}

/// Output receipt from [`generate_idpp_band`].
#[derive(Clone, Debug)]
pub struct IdppBand {
    pub images_bohr: Vec<Vec<[f64; 3]>>,
    pub endpoint_rmsd_bohr: f64,
    pub transverse_kick_applied: bool,
    pub min_pair_dist_linear_bohr: f64,
    pub min_pair_dist_idpp_bohr: f64,
    pub iterations: usize,
}

fn min_pair_distance(coords: &[[f64; 3]]) -> f64 {
    let mut best = f64::INFINITY;
    for i in 0..coords.len() {
        for j in (i + 1)..coords.len() {
            let d = ((coords[i][0] - coords[j][0]).powi(2)
                + (coords[i][1] - coords[j][1]).powi(2)
                + (coords[i][2] - coords[j][2]).powi(2))
            .sqrt();
            if d < best {
                best = d;
            }
        }
    }
    best
}

fn pair_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Choose a deterministic unit vector perpendicular to the principal spread axis of `coords`.
fn orthogonal_kick_axis(reactant: &[[f64; 3]], product: &[[f64; 3]]) -> [f64; 3] {
    let mut cov = [0.0_f64; 9];
    for pts in [reactant, product] {
        for p in pts {
            for a in 0..3 {
                for b in 0..3 {
                    cov[a * 3 + b] += p[a] * p[b];
                }
            }
        }
    }
    if let Ok((_, vecs)) = sym_eigh(&cov, 3) {
        // Column 0 corresponds to the smallest spread eigenvalue — orthogonal to the line/plane!
        let mut ax = [vecs[0], vecs[3], vecs[6]];
        // Deterministic canonical sign: first component with |v| > 1e-6 is positive.
        for &c in &ax {
            if c.abs() > 1.0e-6 {
                if c < 0.0 {
                    ax = [-ax[0], -ax[1], -ax[2]];
                }
                break;
            }
        }
        let nrm = (ax[0] * ax[0] + ax[1] * ax[1] + ax[2] * ax[2]).sqrt();
        if nrm > 0.5 {
            return [ax[0] / nrm, ax[1] / nrm, ax[2] / nrm];
        }
    }
    [1.0, 0.0, 0.0]
}

fn idpp_image_energy_grad(coords: &[[f64; 3]], d_target: &[f64]) -> (f64, Vec<[f64; 3]>) {
    let n = coords.len();
    let mut e = 0.0_f64;
    let mut g = vec![[0.0_f64; 3]; n];
    let d_floor = 0.25_f64;
    for i in 0..n {
        for j in (i + 1)..n {
            let dx = coords[i][0] - coords[j][0];
            let dy = coords[i][1] - coords[j][1];
            let dz = coords[i][2] - coords[j][2];
            let r_raw = (dx * dx + dy * dy + dz * dz).sqrt();
            let d = r_raw.max(d_floor);
            let dt = d_target[i * n + j];
            let diff = d - dt;
            let inv_d = 1.0 / d;
            let inv_d4 = inv_d * inv_d * inv_d * inv_d;
            e += inv_d4 * diff * diff;
            if r_raw > 1.0e-12 {
                // d/d(d) [ d^-4 (d - dt)^2 ] = d^-5 (2 d (d - dt) - 4 (d - dt)^2)
                //                            = 2 d^-5 (d - dt) (2 dt - d).
                let de_dd = if r_raw >= d_floor {
                    2.0 * inv_d4 * inv_d * diff * (2.0 * dt - d)
                } else {
                    // Strong smooth repulsive barrier below d_floor to separate near-coincident atoms.
                    -2.0 * inv_d4 * inv_d * dt.max(1.0)
                };
                let sc = de_dd / r_raw;
                g[i][0] += sc * dx;
                g[i][1] += sc * dy;
                g[i][2] += sc * dz;
                g[j][0] -= sc * dx;
                g[j][1] -= sc * dy;
                g[j][2] -= sc * dz;
            }
        }
    }
    (e, g)
}

/// Align `product` to `reactant` (via Kabsch rigid superposition) and construct a collision-free
/// **IDPP** initial NEB band of `cfg.n_images` frames (in Bohr).
///
/// Automatically detects atom clashes during linear interpolation (e.g. collinear `HCN -> HNC`
/// where `H` would crash through `C`) and injects a deterministic perpendicular symmetry-breaking
/// kick before relaxing under the Smidstrup (2014) IDPP objective.
pub fn generate_idpp_band(
    reactant_bohr: &[[f64; 3]],
    product_bohr: &[[f64; 3]],
    cfg: &IdppConfig,
) -> Result<IdppBand, ScfError> {
    let n = reactant_bohr.len();
    if n == 0 || product_bohr.len() != n {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "reactant and product must have identical non-zero atom counts",
            "Supply matching N-atom reactant and product geometries in Bohr.",
        ));
    }
    if cfg.n_images < 3 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("IDPP requires n_images >= 3 (got {})", cfg.n_images),
            "Use 7..=11 images (including fixed endpoints).",
        ));
    }
    let r_ctr = center_3d(reactant_bohr);
    let p_ctr_raw = center_3d(product_bohr);
    let (rmsd, p_aligned) = if cfg.kabsch_align && n >= 2 {
        match kabsch_rmsd(&p_ctr_raw, &r_ctr) {
            Ok((rm, aligned)) => (rm, center_3d(&aligned)),
            Err(_) => {
                let d2: f64 = r_ctr
                    .iter()
                    .zip(p_ctr_raw.iter())
                    .map(|(a, b)| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
                    .sum();
                ((d2 / (n as f64)).sqrt(), p_ctr_raw)
            }
        }
    } else {
        let d2: f64 = r_ctr
            .iter()
            .zip(p_ctr_raw.iter())
            .map(|(a, b)| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2))
            .sum();
        ((d2 / (n as f64)).sqrt(), p_ctr_raw)
    };

    let m = cfg.n_images;
    let mut images: Vec<Vec<[f64; 3]>> = Vec::with_capacity(m);
    for k in 0..m {
        let f = (k as f64) / ((m - 1) as f64);
        let img: Vec<[f64; 3]> = r_ctr
            .iter()
            .zip(p_aligned.iter())
            .map(|(a, b)| {
                [
                    (1.0 - f) * a[0] + f * b[0],
                    (1.0 - f) * a[1] + f * b[1],
                    (1.0 - f) * a[2] + f * b[2],
                ]
            })
            .collect();
        images.push(img);
    }

    // Build endpoint distance matrices & detect linear-interpolation clashes.
    let mut d_r = vec![0.0_f64; n * n];
    let mut d_p = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in (i + 1)..n {
            let dr = pair_dist(r_ctr[i], r_ctr[j]);
            let dp = pair_dist(p_aligned[i], p_aligned[j]);
            d_r[i * n + j] = dr;
            d_r[j * n + i] = dr;
            d_p[i * n + j] = dp;
            d_p[j * n + i] = dp;
        }
    }

    let mut min_lin = f64::INFINITY;
    let mut has_clash = false;
    for img in &images[1..m - 1] {
        min_lin = min_lin.min(min_pair_distance(img));
        for i in 0..n {
            for j in (i + 1)..n {
                let d_end_min = d_r[i * n + j].min(d_p[i * n + j]);
                if pair_dist(img[i], img[j]) < cfg.clash_ratio_thresh * d_end_min {
                    has_clash = true;
                }
            }
        }
    }

    // If linear interpolation clashes (e.g. collinear HCN -> HNC), displace the largest-motion
    // atom smoothly perpendicular to the principal axis (compensated across remaining atoms to
    // keep centroid fixed) so IDPP relaxes around the obstacle cleanly.
    if has_clash && cfg.transverse_kick_bohr > 0.0 && n >= 2 {
        let kick_ax = orthogonal_kick_axis(&r_ctr, &p_aligned);
        let mut mover = 0usize;
        let mut max_disp = -1.0_f64;
        for i in 0..n {
            let dp = pair_dist(r_ctr[i], p_aligned[i]);
            if dp > max_disp {
                max_disp = dp;
                mover = i;
            }
        }
        let recoil = -1.0 / ((n - 1) as f64);
        for (k, img) in images.iter_mut().enumerate().take(m - 1).skip(1) {
            let f = (k as f64) / ((m - 1) as f64);
            let amp = cfg.transverse_kick_bohr * (PI * f).sin();
            for (i, pos) in img.iter_mut().enumerate() {
                let s = if i == mover { amp } else { amp * recoil };
                pos[0] += s * kick_ax[0];
                pos[1] += s * kick_ax[1];
                pos[2] += s * kick_ax[2];
            }
        }
    }

    if n <= 2 || cfg.max_iter == 0 {
        let min_idpp = images[1..m - 1]
            .iter()
            .map(|im| min_pair_distance(im))
            .fold(f64::INFINITY, f64::min);
        return Ok(IdppBand {
            images_bohr: images,
            endpoint_rmsd_bohr: rmsd,
            transverse_kick_applied: has_clash,
            min_pair_dist_linear_bohr: min_lin,
            min_pair_dist_idpp_bohr: min_idpp,
            iterations: 0,
        });
    }

    // Target interpolated pair distances per interior image.
    let n_int_img = m - 2;
    let targets: Vec<Vec<f64>> = (1..m - 1)
        .map(|k| {
            let f = (k as f64) / ((m - 1) as f64);
            d_r.iter()
                .zip(d_p.iter())
                .map(|(&a, &b)| (1.0 - f) * a + f * b)
                .collect()
        })
        .collect();

    // Relax interior images under IDPP + NEB tangent projection via FIRE.
    let dim = 3 * n;
    let mut flat: Vec<Vec<f64>> = images.iter().map(|im| flatten_3d(im)).collect();
    let mut vel = vec![vec![0.0_f64; dim]; n_int_img];
    let mut dt = 0.08_f64;
    let dt_max = 0.4_f64;
    let mut alpha = 0.1_f64;
    let mut n_pos = 0usize;
    let mut iters = 0usize;

    for it in 1..=cfg.max_iter {
        iters = it;
        let mut energies = vec![0.0_f64; m];
        let mut grads = vec![vec![0.0_f64; dim]; n_int_img];
        for (ii, tgt) in targets.iter().enumerate() {
            let c = unflatten_3d(&flat[ii + 1]);
            let (e_i, g_i) = idpp_image_energy_grad(&c, tgt);
            energies[ii + 1] = e_i;
            grads[ii] = flatten_3d(&g_i);
        }
        let forces = compute_neb_forces(
            &flat,
            &energies,
            &grads,
            cfg.spring_k,
            None,
        );
        let max_f = forces.iter().map(|f| max_abs(f)).fold(0.0_f64, f64::max);
        if max_f < cfg.force_tol {
            break;
        }
        fire_step_band(
            &mut flat[1..m - 1],
            &mut vel,
            &forces,
            &mut dt,
            dt_max,
            &mut alpha,
            &mut n_pos,
            cfg.max_step_bohr,
            true,
        );
    }

    let out_images: Vec<Vec<[f64; 3]>> = flat.iter().map(|v| unflatten_3d(v)).collect();
    let min_idpp = out_images[1..m - 1]
        .iter()
        .map(|im| min_pair_distance(im))
        .fold(f64::INFINITY, f64::min);
    Ok(IdppBand {
        images_bohr: out_images,
        endpoint_rmsd_bohr: rmsd,
        transverse_kick_applied: has_clash,
        min_pair_dist_linear_bohr: min_lin,
        min_pair_dist_idpp_bohr: min_idpp,
        iterations: iters,
    })
}

// ---------------------------------------------------------------------------
// Generic dimension-agnostic CI-NEB (Henkelman, Uberuaga & Jónsson 2000)
// ---------------------------------------------------------------------------

/// Compute Henkelman–Jónsson (2000) improved upwind normalized tangent at image `i` (`1 <= i <= m-2`).
fn improved_upwind_tangent(
    r_prev: &[f64],
    r_curr: &[f64],
    r_next: &[f64],
    e_prev: f64,
    e_curr: f64,
    e_next: f64,
) -> Vec<f64> {
    let dim = r_curr.len();
    let tau_plus: Vec<f64> = (0..dim).map(|d| r_next[d] - r_curr[d]).collect();
    let tau_minus: Vec<f64> = (0..dim).map(|d| r_curr[d] - r_prev[d]).collect();
    let mut tau = if e_next > e_curr && e_curr > e_prev {
        tau_plus
    } else if e_next < e_curr && e_curr < e_prev {
        tau_minus
    } else {
        let dv_plus = (e_next - e_curr).abs();
        let dv_minus = (e_prev - e_curr).abs();
        let dv_max = dv_plus.max(dv_minus);
        let dv_min = dv_plus.min(dv_minus);
        if e_next > e_prev {
            (0..dim)
                .map(|d| tau_plus[d] * dv_max + tau_minus[d] * dv_min)
                .collect()
        } else {
            (0..dim)
                .map(|d| tau_plus[d] * dv_min + tau_minus[d] * dv_max)
                .collect()
        }
    };
    let nrm = norm2(&tau);
    if nrm > 1.0e-14 {
        for v in &mut tau {
            *v /= nrm;
        }
    } else {
        let fallback: Vec<f64> = (0..dim).map(|d| r_next[d] - r_prev[d]).collect();
        let fnrm = norm2(&fallback);
        if fnrm > 1.0e-14 {
            tau = fallback.into_iter().map(|v| v / fnrm).collect();
        }
    }
    tau
}

/// Compute projected NEB (and optional climbing-image) forces on interior images `1..m-1`.
fn compute_neb_forces(
    images: &[Vec<f64>],
    energies: &[f64],
    interior_grads: &[Vec<f64>],
    spring_k: f64,
    climb_interior_idx: Option<usize>,
) -> Vec<Vec<f64>> {
    let n_int = interior_grads.len();
    let mut out = Vec::with_capacity(n_int);
    for (ii, g) in interior_grads.iter().enumerate() {
        let i = ii + 1;
        let tau = improved_upwind_tangent(
            &images[i - 1],
            &images[i],
            &images[i + 1],
            energies[i - 1],
            energies[i],
            energies[i + 1],
        );
        let g_dot_t = dot(g, &tau);
        let dim = g.len();
        let mut f = vec![0.0_f64; dim];
        if climb_interior_idx == Some(ii) {
            // Henkelman-Jonsson CI-NEB: F_climb = -g + 2 (g . tau) tau (zero spring force).
            for d in 0..dim {
                f[d] = -g[d] + 2.0 * g_dot_t * tau[d];
            }
        } else {
            let d_next: f64 = images[i + 1]
                .iter()
                .zip(images[i].iter())
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f64>()
                .sqrt();
            let d_prev: f64 = images[i]
                .iter()
                .zip(images[i - 1].iter())
                .map(|(a, b)| (a - b) * (a - b))
                .sum::<f64>()
                .sqrt();
            let f_spring = spring_k * (d_next - d_prev);
            for d in 0..dim {
                f[d] = (-g[d] + g_dot_t * tau[d]) + f_spring * tau[d];
            }
        }
        out.push(f);
    }
    out
}

struct FireParams {
    dt_init: f64,
    dt_max: f64,
    alpha_init: f64,
}

#[allow(clippy::too_many_arguments)]
fn fire_step_band(
    interior: &mut [Vec<f64>],
    vel: &mut [Vec<f64>],
    forces: &[Vec<f64>],
    dt: &mut f64,
    dt_max: f64,
    alpha: &mut f64,
    n_pos: &mut usize,
    max_step: f64,
    remove_3d_translation: bool,
) {
    let f_inc = 1.1_f64;
    let f_dec = 0.5_f64;
    let alpha_start = 0.1_f64;
    let f_alpha = 0.99_f64;
    let n_min = 5usize;

    // Velocity-Verlet half-kick -> power check -> FIRE velocity mixing.
    let mut p_tot = 0.0_f64;
    let mut v2_tot = 0.0_f64;
    let mut f2_tot = 0.0_f64;
    for (vi, fi) in vel.iter_mut().zip(forces.iter()) {
        for (vk, &fk) in vi.iter_mut().zip(fi.iter()) {
            *vk += *dt * fk;
            p_tot += *vk * fk;
            v2_tot += *vk * *vk;
            f2_tot += fk * fk;
        }
    }
    if p_tot > 0.0 && f2_tot > 0.0 {
        let ratio = (v2_tot / f2_tot).sqrt();
        let a = *alpha;
        for (vi, fi) in vel.iter_mut().zip(forces.iter()) {
            for (vk, &fk) in vi.iter_mut().zip(fi.iter()) {
                *vk = (1.0 - a) * *vk + a * fk * ratio;
            }
        }
        *n_pos += 1;
        if *n_pos > n_min {
            *dt = (*dt * f_inc).min(dt_max);
            *alpha *= f_alpha;
        }
    } else {
        for vi in vel.iter_mut() {
            vi.fill(0.0);
        }
        *dt = (*dt * f_dec).max(1.0e-4 * dt_max);
        *alpha = alpha_start;
        *n_pos = 0;
        // Take a gentle steepest-descent step after velocity reset.
        for (vi, fi) in vel.iter_mut().zip(forces.iter()) {
            for (vk, &fk) in vi.iter_mut().zip(fi.iter()) {
                *vk = *dt * fk;
            }
        }
    }

    for (xi, vi) in interior.iter_mut().zip(vel.iter_mut()) {
        if remove_3d_translation && vi.len().is_multiple_of(3) && !vi.is_empty() {
            let n_atoms = vi.len() / 3;
            let mut mean = [0.0_f64; 3];
            for a in 0..n_atoms {
                mean[0] += vi[3 * a];
                mean[1] += vi[3 * a + 1];
                mean[2] += vi[3 * a + 2];
            }
            let inv = 1.0 / (n_atoms as f64);
            for a in 0..n_atoms {
                vi[3 * a] -= mean[0] * inv;
                vi[3 * a + 1] -= mean[1] * inv;
                vi[3 * a + 2] -= mean[2] * inv;
            }
        }
        let mut step: Vec<f64> = vi.iter().map(|&vk| *dt * vk).collect();
        let step_norm = if remove_3d_translation && step.len().is_multiple_of(3) {
            step.as_chunks::<3>()
                .0
                .iter()
                .map(|c| (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt())
                .fold(0.0_f64, f64::max)
        } else {
            norm2(&step)
        };
        if step_norm > max_step && step_norm > 0.0 {
            let sc = max_step / step_norm;
            for sk in &mut step {
                *sk *= sc;
            }
            for vk in vi.iter_mut() {
                *vk *= sc;
            }
        }
        for (xk, sk) in xi.iter_mut().zip(step.iter()) {
            *xk += *sk;
        }
    }
}

/// Configuration for Climbing-Image Nudged Elastic Band (`CI-NEB`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CiNebConfig {
    /// NEB spring constant `k_spring` (0.05–0.10 Ha/Bohr² for molecular PES).
    pub spring_k: f64,
    /// Activate climbing image once `max_i |F_{i,perp}| < climb_trigger` (0.02 Ha/Bohr default).
    pub climb_trigger: f64,
    /// Force-activate climbing image by this iteration if not already active (None = trigger only).
    pub climb_force_after_iter: Option<usize>,
    /// Enable climbing-image mode (`true` for CI-NEB, `false` for regular NEB).
    pub enable_climbing: bool,
    /// Convergence threshold on `max |F_i^NEB|` (and `max |g_climb|` when climbing is active).
    pub force_tol: f64,
    /// Maximum band relaxation iterations.
    pub max_iter: usize,
    /// Maximum step size (per-atom Euclidean norm in 3-D, else vector 2-norm).
    pub max_step: f64,
    /// Initial FIRE pseudo-timestep.
    pub fire_dt: f64,
    /// Maximum FIRE pseudo-timestep.
    pub fire_dt_max: f64,
    /// Remove net 3-D translation per image (set `true` for molecular coordinates, `false` for 2-D).
    pub remove_3d_translation: bool,
}

impl Default for CiNebConfig {
    fn default() -> Self {
        Self {
            spring_k: 0.08,
            climb_trigger: 0.02,
            climb_force_after_iter: Some(12),
            enable_climbing: true,
            force_tol: 5.0e-3,
            max_iter: 80,
            max_step: 0.15,
            fire_dt: 0.5,
            fire_dt_max: 2.0,
            remove_3d_translation: true,
        }
    }
}

/// Result of a generic `CI-NEB` optimization.
#[derive(Clone, Debug)]
pub struct CiNebResult {
    pub images: Vec<Vec<f64>>,
    pub energies: Vec<f64>,
    pub climbing_index: usize,
    pub climbing_active: bool,
    pub converged: bool,
    pub iterations: usize,
    pub n_evals: usize,
    pub max_neb_force: f64,
    pub climbing_grad_max_abs: f64,
    pub climbing_tangent: Vec<f64>,
}

/// Run deterministic **Climbing-Image NEB** on an arbitrary `D`-dimensional differentiable PES.
pub fn run_ci_neb_nd<F>(
    init_images: &[Vec<f64>],
    cfg: &CiNebConfig,
    mut eval: F,
) -> Result<CiNebResult, ScfError>
where
    F: FnMut(&[f64]) -> Result<(f64, Vec<f64>), ScfError>,
{
    let m = init_images.len();
    if m < 3 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("CI-NEB requires >= 3 images (got {m})"),
            "Provide fixed endpoints plus at least 1 interior image.",
        ));
    }
    let dim = init_images[0].len();
    if dim == 0 || init_images.iter().any(|im| im.len() != dim) {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "inconsistent or empty image coordinate dimensions in CI-NEB",
            "All band images must share the same non-zero dimension.",
        ));
    }
    let mut images = init_images.to_vec();
    let mut energies = vec![0.0_f64; m];
    let (e_r, _) = eval(&images[0])?;
    let (e_p, _) = eval(&images[m - 1])?;
    if !e_r.is_finite() || !e_p.is_finite() {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            "non-finite endpoint energy in CI-NEB",
            "Verify reactant and product geometries converge cleanly.",
        ));
    }
    energies[0] = e_r;
    energies[m - 1] = e_p;
    let mut n_evals = 2usize;

    let n_int = m - 2;
    let mut vel = vec![vec![0.0_f64; dim]; n_int];
    let fp = FireParams {
        dt_init: cfg.fire_dt,
        dt_max: cfg.fire_dt_max,
        alpha_init: 0.1,
    };
    let mut dt = fp.dt_init;
    let mut alpha = fp.alpha_init;
    let mut n_pos = 0usize;
    let mut climbing_active = false;
    let mut climbing_ii = 0usize;
    let mut max_neb_f = f64::INFINITY;
    let mut climb_g_max = f64::INFINITY;
    let mut converged = false;
    let mut iters = 0usize;

    for it in 0..=cfg.max_iter {
        let mut grads = Vec::with_capacity(n_int);
        for ii in 0..n_int {
            let (ei, gi) = eval(&images[ii + 1])?;
            n_evals += 1;
            if !ei.is_finite() || gi.len() != dim || !gi.iter().all(|v| v.is_finite()) {
                return Err(ScfError::new(
                    "FCHEM-NUM-NONFINITE",
                    format!("non-finite energy/gradient at NEB image {} iter {it}", ii + 1),
                    "Reduce max_step or improve IDPP initial band.",
                ));
            }
            energies[ii + 1] = ei;
            grads.push(gi);
        }

        // Highest-energy interior image.
        let mut best_ii = 0usize;
        for ii in 1..n_int {
            if energies[ii + 1] > energies[best_ii + 1] {
                best_ii = ii;
            }
        }
        climbing_ii = best_ii;

        // Compute perpendicular gradient norm across interior images to decide climbing onset.
        let mut max_f_perp = 0.0_f64;
        for (ii, g) in grads.iter().enumerate() {
            let i = ii + 1;
            let tau = improved_upwind_tangent(
                &images[i - 1],
                &images[i],
                &images[i + 1],
                energies[i - 1],
                energies[i],
                energies[i + 1],
            );
            let gd = dot(g, &tau);
            for (&g_d, &t_d) in g.iter().zip(tau.iter()) {
                let fp_d = (-g_d + gd * t_d).abs();
                if fp_d > max_f_perp {
                    max_f_perp = fp_d;
                }
            }
        }
        if cfg.enable_climbing
            && !climbing_active
            && (max_f_perp < cfg.climb_trigger
                || cfg.climb_force_after_iter.is_some_and(|k| it >= k))
        {
            climbing_active = true;
            // Reset FIRE velocity gently when switching on the climbing image.
            for vi in &mut vel {
                vi.fill(0.0);
            }
            n_pos = 0;
            alpha = fp.alpha_init;
        }

        let forces = compute_neb_forces(
            &images,
            &energies,
            &grads,
            cfg.spring_k,
            if climbing_active {
                Some(climbing_ii)
            } else {
                None
            },
        );
        max_neb_f = forces.iter().map(|f| max_abs(f)).fold(0.0_f64, f64::max);
        climb_g_max = max_abs(&grads[climbing_ii]);
        iters = it;

        let done_climb = if cfg.enable_climbing {
            climbing_active && climb_g_max < cfg.force_tol
        } else {
            true
        };
        if max_neb_f < cfg.force_tol && done_climb {
            converged = true;
            break;
        }
        if it == cfg.max_iter {
            break;
        }
        fire_step_band(
            &mut images[1..m - 1],
            &mut vel,
            &forces,
            &mut dt,
            fp.dt_max,
            &mut alpha,
            &mut n_pos,
            cfg.max_step,
            cfg.remove_3d_translation,
        );
    }

    let ci = climbing_ii + 1;
    let climbing_tangent = improved_upwind_tangent(
        &images[ci - 1],
        &images[ci],
        &images[ci + 1],
        energies[ci - 1],
        energies[ci],
        energies[ci + 1],
    );
    Ok(CiNebResult {
        images,
        energies,
        climbing_index: ci,
        climbing_active,
        converged,
        iterations: iters,
        n_evals,
        max_neb_force: max_neb_f,
        climbing_grad_max_abs: climb_g_max,
        climbing_tangent,
    })
}

// ---------------------------------------------------------------------------
// Partitioned Rational Function Optimization (P-RFO) + Bofill Hessian Update
// ---------------------------------------------------------------------------

/// Configuration for local first-order saddle refinement (`P-RFO` eigenvector-following).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrfoConfig {
    /// Target maximum gradient component `max|g| < grad_tol` (default `1e-4 Ha/Bohr`).
    pub grad_tol: f64,
    /// Target RMS gradient norm `rms(g) < rms_tol` (default `5e-5 Ha/Bohr`).
    pub rms_tol: f64,
    /// Maximum P-RFO iterations.
    pub max_steps: usize,
    /// Initial / maximum trust radius (Bohr in 3-D, units of `x` in `D`-D).
    pub trust_radius: f64,
    /// Minimum trust radius during backtracking.
    pub min_trust_radius: f64,
    /// Central finite-difference step for Cartesian Hessian refresh [Bohr].
    pub hess_fd_step: f64,
    /// Recompute exact FD Hessian every `N` steps (0 = initial only unless negative mode lost).
    pub hess_refresh_every: usize,
    /// Project out 3-D rigid-body translations & rotations (`true` for molecules, `false` for 2-D).
    pub project_3d_rigid: bool,
}

impl Default for PrfoConfig {
    fn default() -> Self {
        Self {
            grad_tol: 1.0e-4,
            rms_tol: 5.0e-5,
            max_steps: 25,
            trust_radius: 0.15,
            min_trust_radius: 1.0e-4,
            hess_fd_step: DEFAULT_HESSIAN_STEP_BOHR,
            hess_refresh_every: 8,
            project_3d_rigid: true,
        }
    }
}

/// Output receipt from [`refine_ts_prfo_nd`].
#[derive(Clone, Debug)]
pub struct PrfoResult {
    pub coords: Vec<f64>,
    pub energy: f64,
    pub gradient: Vec<f64>,
    pub hessian: Vec<f64>,
    pub max_abs_grad: f64,
    pub rms_grad: f64,
    pub converged: bool,
    pub iterations: usize,
    pub n_evals: usize,
    pub lowest_internal_eig: f64,
    pub second_internal_eig: f64,
}

/// Solve the P-RFO minimization secular equation `sum_m f_m^2 / (lambda - b_m) = lambda`
/// for its unique root strictly below `min(0, min_m b_m)`.
fn solve_prfo_min_shift(b_vals: &[f64], f_vals: &[f64]) -> f64 {
    if b_vals.is_empty() {
        return 0.0;
    }
    let b_min = b_vals.iter().copied().fold(f64::INFINITY, f64::min);
    let f2_sum: f64 = f_vals.iter().map(|&f| f * f).sum();
    if f2_sum == 0.0 {
        return b_min.min(0.0);
    }
    let eval_fn = |lam: f64| -> f64 {
        let mut s = 0.0_f64;
        for (&b, &f) in b_vals.iter().zip(f_vals.iter()) {
            if f != 0.0 {
                s += (f * f) / (lam - b);
            }
        }
        s - lam
    };
    let upper_lim = b_min.min(0.0);
    let mut hi = upper_lim - 1.0e-12 * (1.0 + upper_lim.abs());
    while eval_fn(hi) > 0.0 && (upper_lim - hi) > 1.0e-15 {
        hi = 0.5 * (hi + upper_lim);
    }
    if eval_fn(hi) > 0.0 {
        // Every mode coupled to `b_min` has f_m == 0; step lies directly along other modes.
        return upper_lim;
    }
    let mut span = f2_sum.sqrt().max(1.0);
    let mut lo = upper_lim - span;
    for _ in 0..80 {
        if eval_fn(lo) >= 0.0 {
            break;
        }
        span *= 2.0;
        lo = upper_lim - span;
    }
    for _ in 0..90 {
        let mid = 0.5 * (lo + hi);
        if eval_fn(mid) >= 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
        if (hi - lo).abs() <= 1.0e-14 * (1.0 + mid.abs()) {
            break;
        }
    }
    0.5 * (lo + hi)
}

/// Bofill (1994) symmetric transition-state Hessian update `(1 - phi) * MS + phi * PSB`.
fn bofill_update(h: &mut [f64], s: &[f64], y: &[f64]) {
    let n = s.len();
    let s2 = dot(s, s);
    if s2 < 1.0e-20 {
        return;
    }
    let mut xi = vec![0.0_f64; n];
    for i in 0..n {
        let mut hs = 0.0_f64;
        for j in 0..n {
            hs += h[i * n + j] * s[j];
        }
        xi[i] = y[i] - hs;
    }
    let xi2 = dot(&xi, &xi);
    if xi2 < 1.0e-24 {
        return;
    }
    let xi_s = dot(&xi, s);
    let phi = (xi_s * xi_s / (xi2 * s2)).clamp(0.0, 1.0);
    // Powell-symmetric-Broyden (PSB) term.
    let c_psb = xi_s / (s2 * s2);
    for i in 0..n {
        for j in i..n {
            let psb = (xi[i] * s[j] + s[i] * xi[j]) / s2 - c_psb * s[i] * s[j];
            let ms = if xi_s.abs() > 1.0e-12 * xi2.sqrt() * s2.sqrt() {
                (xi[i] * xi[j]) / xi_s
            } else {
                psb
            };
            let upd = (1.0 - phi) * psb + phi * ms;
            h[i * n + j] += upd;
            if i != j {
                h[j * n + i] += upd;
            }
        }
    }
}

fn fd_hessian_nd<F>(x: &[f64], h: f64, eval: &mut F) -> Result<(Vec<f64>, usize), ScfError>
where
    F: FnMut(&[f64]) -> Result<(f64, Vec<f64>), ScfError>,
{
    let dim = x.len();
    let mut disp = x.to_vec();
    let mut hess = vec![0.0_f64; dim * dim];
    let inv_2h = 1.0 / (2.0 * h);
    let mut n_evals = 0usize;
    for j in 0..dim {
        let orig = x[j];
        disp[j] = orig + h;
        let (_, gp) = eval(&disp)?;
        disp[j] = orig - h;
        let (_, gm) = eval(&disp)?;
        disp[j] = orig;
        n_evals += 2;
        for i in 0..dim {
            hess[i * dim + j] = (gp[i] - gm[i]) * inv_2h;
        }
    }
    for i in 0..dim {
        for j in (i + 1)..dim {
            let avg = 0.5 * (hess[i * dim + j] + hess[j * dim + i]);
            hess[i * dim + j] = avg;
            hess[j * dim + i] = avg;
        }
    }
    Ok((hess, n_evals))
}

/// Refine a candidate first-order saddle point `init_x` (optionally guided by initial tangent
/// `init_mode_hint` from CI-NEB) via **Partitioned RFO** with Bofill Hessian updates.
pub fn refine_ts_prfo_nd<F>(
    init_x: &[f64],
    init_mode_hint: Option<&[f64]>,
    cfg: &PrfoConfig,
    mut eval: F,
) -> Result<PrfoResult, ScfError>
where
    F: FnMut(&[f64]) -> Result<(f64, Vec<f64>), ScfError>,
{
    let dim = init_x.len();
    if dim == 0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "cannot run P-RFO on empty coordinate vector",
            "Supply non-empty coordinates.",
        ));
    }
    let mut x = init_x.to_vec();
    let (mut e, mut g) = eval(&x)?;
    let mut n_evals = 1usize;
    let (mut hess, hev) = fd_hessian_nd(&x, cfg.hess_fd_step, &mut eval)?;
    n_evals += hev;

    let mut prev_ts_mode: Option<Vec<f64>> = init_mode_hint.and_then(|t| {
        let nrm = norm2(t);
        if nrm > 1.0e-12 && t.len() == dim {
            Some(t.iter().map(|v| v / nrm).collect())
        } else {
            None
        }
    });
    let mut trust = cfg.trust_radius;
    let mut low_eig = 0.0_f64;
    let mut sec_eig = 0.0_f64;
    let mut iters = 0usize;
    let mut steps_since_hess = 0usize;

    for step in 0..=cfg.max_steps {
        let mg = max_abs(&g);
        let rms = (dot(&g, &g) / (dim as f64)).sqrt();

        // Build internal complement basis Q (dim x n_int) when project_3d_rigid is active.
        let q_cols: Vec<Vec<f64>> = if cfg.project_3d_rigid && dim.is_multiple_of(3) && dim >= 6 {
            cartesian_internal_basis(&unflatten_3d(&x))?
        } else {
            (0..dim)
                .map(|k| {
                    let mut v = vec![0.0_f64; dim];
                    v[k] = 1.0;
                    v
                })
                .collect()
        };
        let n_int = q_cols.len();
        if n_int == 0 {
            break;
        }

        // Project gradient & Hessian into internal basis: g_int = Q^T g, H_int = Q^T H Q.
        let g_int: Vec<f64> = q_cols.iter().map(|q| dot(q, &g)).collect();
        let mut hq = vec![vec![0.0_f64; dim]; n_int];
        for (c, qc) in q_cols.iter().enumerate() {
            for i in 0..dim {
                let mut acc = 0.0_f64;
                for j in 0..dim {
                    acc += hess[i * dim + j] * qc[j];
                }
                hq[c][i] = acc;
            }
        }
        let mut h_int = vec![0.0_f64; n_int * n_int];
        for a in 0..n_int {
            for b in a..n_int {
                let v = dot(&q_cols[a], &hq[b]);
                h_int[a * n_int + b] = v;
                h_int[b * n_int + a] = v;
            }
        }
        let (eigs, vecs) = sym_eigh(&h_int, n_int)?;
        low_eig = eigs[0];
        sec_eig = if n_int > 1 { eigs[1] } else { f64::INFINITY };
        iters = step;

        if mg < cfg.grad_tol && rms < cfg.rms_tol && low_eig < 0.0 {
            return Ok(PrfoResult {
                coords: x,
                energy: e,
                gradient: g,
                hessian: hess,
                max_abs_grad: mg,
                rms_grad: rms,
                converged: true,
                iterations: step,
                n_evals,
                lowest_internal_eig: low_eig,
                second_internal_eig: sec_eig,
            });
        }
        if step == cfg.max_steps {
            break;
        }

        // If Hessian lost negative curvature after Bofill updates, refresh exact FD Hessian once.
        if low_eig >= 0.0 && steps_since_hess > 0 {
            let (h_new, ev) = fd_hessian_nd(&x, cfg.hess_fd_step, &mut eval)?;
            hess = h_new;
            n_evals += ev;
            steps_since_hess = 0;
            continue;
        }

        // Select the single uphill mode: lowest eigenvalue if uniquely negative, else mode with
        // best overlap against `prev_ts_mode` (Baker mode-following).
        let lift_col_to_cart = |col: usize| -> Vec<f64> {
            let mut out = vec![0.0_f64; dim];
            for (a, qa) in q_cols.iter().enumerate() {
                let ca = vecs[a * n_int + col];
                for d in 0..dim {
                    out[d] += ca * qa[d];
                }
            }
            let nrm = norm2(&out);
            if nrm > 0.0 {
                for v in &mut out {
                    *v /= nrm;
                }
            }
            out
        };
        let ts_idx = if low_eig < -1.0e-5 && (n_int == 1 || sec_eig > -1.0e-5) {
            0usize
        } else if let Some(ref hint) = prev_ts_mode {
            let mut best_k = 0usize;
            let mut best_ov = -1.0_f64;
            for k in 0..n_int.min(4) {
                let ov = dot(&lift_col_to_cart(k), hint).abs();
                if ov > best_ov {
                    best_ov = ov;
                    best_k = k;
                }
            }
            if best_ov > 0.5 { best_k } else { 0 }
        } else {
            0usize
        };
        prev_ts_mode = Some(lift_col_to_cart(ts_idx));

        // Project g_int onto Hessian eigenvectors.
        let mut f_eig = vec![0.0_f64; n_int];
        for m in 0..n_int {
            let mut acc = 0.0_f64;
            for a in 0..n_int {
                acc += vecs[a * n_int + m] * g_int[a];
            }
            f_eig[m] = acc;
        }

        // Exact P-RFO step: maximize along ts_idx, minimize along all m != ts_idx.
        let b_p = eigs[ts_idx];
        let f_p = f_eig[ts_idx];
        let lam_p = 0.5 * (b_p + (b_p * b_p + 4.0 * f_p * f_p).sqrt());
        let denom_p = b_p - lam_p;
        let step_p = if denom_p.abs() > 1.0e-14 {
            -f_p / denom_p
        } else {
            0.0
        };

        let mut b_min_vec = Vec::with_capacity(n_int.saturating_sub(1));
        let mut f_min_vec = Vec::with_capacity(n_int.saturating_sub(1));
        for m in 0..n_int {
            if m != ts_idx {
                b_min_vec.push(eigs[m]);
                f_min_vec.push(f_eig[m]);
            }
        }
        let lam_n = solve_prfo_min_shift(&b_min_vec, &f_min_vec);

        let mut dq = vec![0.0_f64; n_int];
        for m in 0..n_int {
            let sm = if m == ts_idx {
                step_p
            } else {
                let den = eigs[m] - lam_n;
                if den.abs() > 1.0e-14 {
                    -f_eig[m] / den
                } else {
                    0.0
                }
            };
            for a in 0..n_int {
                dq[a] += sm * vecs[a * n_int + m];
            }
        }
        let mut dx = vec![0.0_f64; dim];
        for (a, qa) in q_cols.iter().enumerate() {
            for d in 0..dim {
                dx[d] += dq[a] * qa[d];
            }
        }
        let dx_norm = norm2(&dx);
        if dx_norm > trust && dx_norm > 0.0 {
            let sc = trust / dx_norm;
            for v in &mut dx {
                *v *= sc;
            }
        }
        // Predicted quadratic change dE_pred = g^T dx + 0.5 dx^T H dx.
        let mut hdx = vec![0.0_f64; dim];
        for i in 0..dim {
            let mut acc = 0.0_f64;
            for j in 0..dim {
                acc += hess[i * dim + j] * dx[j];
            }
            hdx[i] = acc;
        }
        let de_pred = dot(&g, &dx) + 0.5 * dot(&dx, &hdx);

        let x_try: Vec<f64> = x.iter().zip(dx.iter()).map(|(a, b)| a + b).collect();
        let (e_try, g_try) = eval(&x_try)?;
        n_evals += 1;
        let de_act = e_try - e;
        let rho = if de_pred.abs() > 1.0e-10 {
            de_act / de_pred
        } else {
            1.0
        };

        let y: Vec<f64> = g_try.iter().zip(g.iter()).map(|(a, b)| a - b).collect();
        let accept = e_try.is_finite()
            && (max_abs(&g_try) < mg * 1.05 || (0.2..=2.2).contains(&rho) || trust <= cfg.min_trust_radius * 1.1);
        if accept {
            bofill_update(&mut hess, &dx, &y);
            x = x_try;
            e = e_try;
            g = g_try;
            steps_since_hess += 1;
            if (0.75..=1.25).contains(&rho) && dx_norm >= 0.9 * trust {
                trust = (trust * 1.35).min(cfg.trust_radius);
            } else if !(0.4..=1.75).contains(&rho) {
                trust = (trust * 0.6).max(cfg.min_trust_radius);
            }
            if cfg.hess_refresh_every > 0 && steps_since_hess >= cfg.hess_refresh_every {
                let (h_new, ev) = fd_hessian_nd(&x, cfg.hess_fd_step, &mut eval)?;
                hess = h_new;
                n_evals += ev;
                steps_since_hess = 0;
            }
        } else {
            trust = (trust * 0.5).max(cfg.min_trust_radius);
            if steps_since_hess > 0 && trust <= cfg.min_trust_radius * 2.0 {
                let (h_new, ev) = fd_hessian_nd(&x, cfg.hess_fd_step, &mut eval)?;
                hess = h_new;
                n_evals += ev;
                steps_since_hess = 0;
            }
        }
    }

    let mg = max_abs(&g);
    let rms = (dot(&g, &g) / (dim as f64)).sqrt();
    Ok(PrfoResult {
        coords: x,
        energy: e,
        gradient: g,
        hessian: hess,
        max_abs_grad: mg,
        rms_grad: rms,
        converged: mg < cfg.grad_tol && rms < cfg.rms_tol && low_eig < 0.0,
        iterations: iters,
        n_evals,
        lowest_internal_eig: low_eig,
        second_internal_eig: sec_eig,
    })
}

// ---------------------------------------------------------------------------
// Canonical basin identity: `fchem-molgraph` MoleculeId + radical adjacency fallback
// ---------------------------------------------------------------------------

/// How a reaction basin's connectivity was canonically fingerprinted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BasinIdKind {
    /// Exact closed-shell canonical `fchem-molgraph` `MoleculeId` (`b3:...`).
    MolGraphMoleculeId,
    /// Permutation-invariant canonical covalent bond-adjacency BLAKE3 digest (used when
    /// `fchem-molgraph`'s closed-shell valence table refuses open-shell radicals like `[H]`/`[F]`).
    CovalentAdjacencyGraph,
}

/// Canonical identity of a quenched reactant/product/IRC endpoint basin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasinIdentity {
    pub kind: BasinIdKind,
    /// Exact `MoleculeId` (`b3:...`) when `kind == MolGraphMoleculeId`, else `None`.
    pub molecule_id: Option<String>,
    /// Always populated: canonical permutation-invariant covalent adjacency BLAKE3 digest.
    pub adjacency_digest: String,
    /// Sorted list of covalent bond `(min(i,j), max(i,j))` indices under input atom order.
    pub bond_edges: Vec<(usize, usize)>,
    /// Human-readable sorted element-pair bond summary, e.g. `["C-H", "C-N"]`.
    pub bond_summary: Vec<String>,
}

impl BasinIdentity {
    /// Primary identifier string (`molecule_id` if available, else `adjacency_digest`).
    #[must_use]
    pub fn primary_id(&self) -> &str {
        self.molecule_id
            .as_deref()
            .unwrap_or(self.adjacency_digest.as_str())
    }

    /// Strict basin equality: when BOTH endpoints have `fchem-molgraph` `MoleculeId`s, they MUST
    /// match identically; otherwise require identical canonical covalent adjacency digest AND
    /// matching bond summary.
    #[must_use]
    pub fn matches(&self, other: &Self) -> bool {
        match (&self.molecule_id, &other.molecule_id) {
            (Some(a), Some(b)) => a == b,
            (None, None) => {
                self.adjacency_digest == other.adjacency_digest
                    && self.bond_summary == other.bond_summary
            }
            _ => false,
        }
    }
}

/// Pyykkö / Cordero single-bond covalent radii in Ångströms for `Z = 1..=18`.
const fn covalent_radius_ang(z: u8) -> f64 {
    match z {
        1 => 0.32,
        2 => 0.46,
        3 => 1.33,
        4 => 1.02,
        5 => 0.85,
        6 => 0.75,
        7 => 0.71,
        8 => 0.63,
        9 => 0.64,
        10 => 0.67,
        11 => 1.55,
        12 => 1.39,
        13 => 1.26,
        14 => 1.16,
        15 => 1.11,
        16 => 1.03,
        17 => 0.99,
        18 => 0.96,
        _ => 1.20,
    }
}

/// Perceive covalent bonds from 3-D Bohr coordinates (`d_ij <= 1.28 * (r_cov_i + r_cov_j)`) and
/// compute canonical `BasinIdentity` (upgrading automatically to `fchem-molgraph` `MoleculeId`
/// for closed-shell neutral/ionic species whose `spin_2s == 0`!).
pub fn perceive_basin_identity(
    atomic_numbers: &[u8],
    coords_bohr: &[[f64; 3]],
    total_charge: i32,
    spin_2s: u32,
) -> Result<BasinIdentity, ScfError> {
    let n = atomic_numbers.len();
    if coords_bohr.len() != n {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "atomic_numbers and coords_bohr length mismatch",
            "Supply matching slices.",
        ));
    }
    let mut edges = Vec::new();
    let mut adj = vec![Vec::<usize>::new(); n];
    let mut bond_summary = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let d_ang = pair_dist(coords_bohr[i], coords_bohr[j]) * BOHR_TO_ANGSTROM;
            let cutoff = 1.28 * (covalent_radius_ang(atomic_numbers[i]) + covalent_radius_ang(atomic_numbers[j]));
            if d_ang <= cutoff {
                edges.push((i, j));
                adj[i].push(j);
                adj[j].push(i);
                let si = Element::from_atomic_number(atomic_numbers[i])
                    .map(|e| e.symbol())
                    .unwrap_or("X");
                let sj = Element::from_atomic_number(atomic_numbers[j])
                    .map(|e| e.symbol())
                    .unwrap_or("X");
                let pair_lbl = if si <= sj {
                    format!("{si}-{sj}")
                } else {
                    format!("{sj}-{si}")
                };
                bond_summary.push(pair_lbl);
            }
        }
    }
    bond_summary.sort();

    // Canonical permutation-invariant Weisfeiler-Lehman-refined adjacency certificate.
    let mut colors: Vec<String> = (0..n)
        .map(|i| format!("Z{}:d{}", atomic_numbers[i], adj[i].len()))
        .collect();
    for _ in 0..4 {
        let mut next = Vec::with_capacity(n);
        for i in 0..n {
            let mut nbs: Vec<&str> = adj[i].iter().map(|&j| colors[j].as_str()).collect();
            nbs.sort_unstable();
            let raw = format!("{}|{}", colors[i], nbs.join(","));
            next.push(fs_blake3::hash_bytes(raw.as_bytes()).to_hex());
        }
        colors = next;
    }
    colors.sort();
    let mut cert = format!(
        "fchem.r004.covalent-adj.v1\nq={total_charge}|s2={spin_2s}|n={n}|edges={}|nodes={}",
        bond_summary.join(","),
        colors.join(",")
    );
    // Also add sorted connected-component formula multiset.
    let mut visited = vec![false; n];
    let mut comps = Vec::new();
    for start in 0..n {
        if visited[start] {
            continue;
        }
        let mut stack = vec![start];
        visited[start] = true;
        let mut zs = Vec::new();
        while let Some(u) = stack.pop() {
            zs.push(atomic_numbers[u]);
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    stack.push(v);
                }
            }
        }
        zs.sort_unstable();
        comps.push(format!("{zs:?}"));
    }
    comps.sort();
    let _ = write!(cert, "|comps={}", comps.join(";"));
    let adjacency_digest = format!("b3:{}", fs_blake3::hash_bytes(cert.as_bytes()).to_hex());

    // Attempt exact closed-shell `fchem-molgraph` MoleculeId when spin_2s == 0.
    let molecule_id = if spin_2s == 0 {
        try_perceive_molgraph_id(atomic_numbers, &edges, &adj, total_charge)
    } else {
        None
    };
    let kind = if molecule_id.is_some() {
        BasinIdKind::MolGraphMoleculeId
    } else {
        BasinIdKind::CovalentAdjacencyGraph
    };

    Ok(BasinIdentity {
        kind,
        molecule_id,
        adjacency_digest,
        bond_edges: edges,
        bond_summary,
    })
}

/// Allowed `(formal_charge, target_bond_order_sum)` pairs for small closed-shell `H..Ar` atoms.
fn allowed_closed_shell_states(z: u8) -> &'static [(i8, u8)] {
    match z {
        1 => &[(0, 1), (1, 0), (-1, 0)],
        6 => &[(0, 4), (-1, 3), (1, 3)],
        7 => &[(0, 3), (1, 4), (-1, 2)],
        8 => &[(0, 2), (-1, 1), (1, 3)],
        9 | 17 => &[(0, 1), (-1, 0)],
        15 => &[(0, 3), (0, 5), (1, 4)],
        16 => &[(0, 2), (0, 4), (0, 6), (-1, 1)],
        5 => &[(0, 3), (-1, 4)],
        14 => &[(0, 4)],
        _ => &[(0, 0)],
    }
}

/// Search lowest-formal-charge integer bond-order assignment (`1, 2, 3`) for small closed-shell
/// molecular graphs (`n <= 20`, `edges <= 24`), returning canonical `fchem-molgraph` `MoleculeId`.
fn try_perceive_molgraph_id(
    zs: &[u8],
    edges: &[(usize, usize)],
    adj: &[Vec<usize>],
    total_charge: i32,
) -> Option<String> {
    let n = zs.len();
    if n == 0 || n > 20 || edges.len() > 24 {
        return None;
    }
    let mut charges = vec![0i8; n];
    let mut target_val = vec![0u8; n];
    let mut best: Option<(i32, Vec<i8>, Vec<u8>)> = None;

    fn assign_orders(
        e_idx: usize,
        edges: &[(usize, usize)],
        rem_val: &mut [u8],
        rem_deg: &mut [u8],
        orders: &mut [u8],
    ) -> bool {
        if e_idx == edges.len() {
            return rem_val.iter().all(|&r| r == 0);
        }
        let (u, v) = edges[e_idx];
        rem_deg[u] -= 1;
        rem_deg[v] -= 1;
        let max_o = rem_val[u].min(rem_val[v]).min(3);
        for o in 1..=max_o {
            let ru = rem_val[u] - o;
            let rv = rem_val[v] - o;
            // Feasibility prune: remaining valence must fit in remaining incident edges [deg, 3*deg].
            if ru >= rem_deg[u]
                && ru <= 3 * rem_deg[u]
                && rv >= rem_deg[v]
                && rv <= 3 * rem_deg[v]
            {
                rem_val[u] = ru;
                rem_val[v] = rv;
                orders[e_idx] = o;
                if assign_orders(e_idx + 1, edges, rem_val, rem_deg, orders) {
                    rem_deg[u] += 1;
                    rem_deg[v] += 1;
                    return true;
                }
                rem_val[u] += o;
                rem_val[v] += o;
            }
        }
        rem_deg[u] += 1;
        rem_deg[v] += 1;
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn search_charges(
        idx: usize,
        zs: &[u8],
        edges: &[(usize, usize)],
        adj: &[Vec<usize>],
        total_charge: i32,
        cur_charge: i32,
        abs_charge_sum: i32,
        charges: &mut [i8],
        target_val: &mut [u8],
        best: &mut Option<(i32, Vec<i8>, Vec<u8>)>,
    ) {
        if let Some((best_cost, _, _)) = best
            && abs_charge_sum >= *best_cost
        {
            return;
        }
        if idx == zs.len() {
            if cur_charge != total_charge {
                return;
            }
            let sum_v: usize = target_val.iter().map(|&v| usize::from(v)).sum();
            if !sum_v.is_multiple_of(2) || sum_v < 2 * edges.len() || sum_v > 6 * edges.len() {
                return;
            }
            let mut rem_val = target_val.to_vec();
            let mut rem_deg: Vec<u8> = adj.iter().map(|a| a.len() as u8).collect();
            let mut orders = vec![1u8; edges.len()];
            if assign_orders(0, edges, &mut rem_val, &mut rem_deg, &mut orders) {
                *best = Some((abs_charge_sum, charges.to_vec(), orders));
            }
            return;
        }
        let deg = adj[idx].len() as u8;
        let rem_atoms = (zs.len() - idx - 1) as i32;
        for &(q, tv) in allowed_closed_shell_states(zs[idx]) {
            if tv < deg || tv > 3 * deg {
                continue;
            }
            let nc = cur_charge + i32::from(q);
            if (total_charge - nc).abs() > rem_atoms {
                continue;
            }
            charges[idx] = q;
            target_val[idx] = tv;
            search_charges(
                idx + 1,
                zs,
                edges,
                adj,
                total_charge,
                nc,
                abs_charge_sum + i32::from(q.abs()),
                charges,
                target_val,
                best,
            );
        }
    }

    search_charges(
        0,
        zs,
        edges,
        adj,
        total_charge,
        0,
        0,
        &mut charges,
        &mut target_val,
        &mut best,
    );
    let (_, best_q, best_ord) = best?;

    // Fold uncharged single-bonded hydrogens attached to heavy atoms onto `AtomSpec.hydrogens`
    // to match `fchem-molgraph`'s canonical H_CONVENTION identically to `read_smiles`.
    let mut is_folded_h = vec![false; n];
    let mut h_count = vec![0u8; n];
    for (ei, &(u, v)) in edges.iter().enumerate() {
        if best_ord[ei] != 1 {
            continue;
        }
        if zs[u] == 1 && best_q[u] == 0 && adj[u].len() == 1 && zs[v] != 1 {
            is_folded_h[u] = true;
            h_count[v] = h_count[v].saturating_add(1);
        } else if zs[v] == 1 && best_q[v] == 0 && adj[v].len() == 1 && zs[u] != 1 {
            is_folded_h[v] = true;
            h_count[u] = h_count[u].saturating_add(1);
        }
    }

    let mut gb = GraphBuilder::new();
    let mut map = BTreeMap::new();
    for i in 0..n {
        if is_folded_h[i] {
            continue;
        }
        let sym = Element::from_atomic_number(zs[i]).ok()?.symbol();
        let mut atom = AtomSpec::element(sym).ok()?;
        atom.charge = best_q[i];
        atom.hydrogens = h_count[i];
        let vid = gb.add_atom(atom);
        map.insert(i, vid);
    }
    let mut added = BTreeSet::new();
    for (ei, &(u, v)) in edges.iter().enumerate() {
        if is_folded_h[u] || is_folded_h[v] {
            continue;
        }
        let (a, b) = (map[&u], map[&v]);
        let key = if a < b { (a, b) } else { (b, a) };
        if !added.insert(key) {
            continue;
        }
        let bo = match best_ord[ei] {
            1 => BondOrder::Single,
            2 => BondOrder::Double,
            3 => BondOrder::Triple,
            _ => return None,
        };
        gb.add_bond(a, b, bo).ok()?;
    }
    let mg = gb.finish().ok()?;
    let mol = Molecule::perceive(mg).ok()?;
    let mid = mol.id().ok()?;
    Some(mid.to_string())
}

// ---------------------------------------------------------------------------
// Mass-weighted IRC tracer + Mandatory TS Confirmation Gate
// ---------------------------------------------------------------------------

/// Configuration for mass-weighted Intrinsic Reaction Coordinate (`IRC`) downhill tracing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IrcConfig {
    /// Initial Cartesian displacement [Bohr] along unit imaginary mode (`±init_disp_bohr`).
    pub init_disp_bohr: f64,
    /// Step length in mass-weighted coordinates `ds` [`amu^(1/2) * Bohr`].
    pub step_size_mw: f64,
    /// Maximum Euler/RK2 downhill IRC steps per direction before final BFGS quench.
    pub max_steps_per_side: usize,
    /// Stop IRC downhill stepping early once `max|g| < irc_grad_stop` (then run BFGS quench).
    pub irc_grad_stop: f64,
    /// Final BFGS quench controls applied to each IRC branch endpoint.
    pub quench_opt: OptConfig,
}

impl Default for IrcConfig {
    fn default() -> Self {
        Self {
            init_disp_bohr: DEFAULT_IRC_INIT_DISP_BOHR,
            step_size_mw: 0.12,
            max_steps_per_side: 40,
            irc_grad_stop: 2.0e-3,
            quench_opt: OptConfig {
                max_steps: 45,
                max_grad_tol: 1.0e-4,
                rms_grad_tol: 5.0e-5,
                delta_e_tol: 1.0e-7,
                fail_on_unconverged: false,
                ..OptConfig::default()
            },
        }
    }
}

/// One traced IRC direction (`+` or `-` displacement along the imaginary normal mode).
#[derive(Clone, Debug)]
pub struct IrcBranch {
    pub sign: i8,
    pub path_bohr: Vec<Vec<[f64; 3]>>,
    pub energies_eh: Vec<f64>,
    pub arc_lengths_mw: Vec<f64>,
    pub quenched_coords_bohr: Vec<[f64; 3]>,
    pub quenched_energy_eh: f64,
    pub quenched_max_grad: f64,
    pub quench_converged: bool,
    pub n_evals: usize,
    pub basin: BasinIdentity,
}

/// Borrowed transition-state metadata passed to [`trace_irc_branch_with_eval`].
#[derive(Clone, Copy, Debug)]
pub struct IrcSeed<'a> {
    pub atomic_numbers: &'a [u8],
    pub masses: &'a [ResolvedAtomMass],
    pub ts_coords_bohr: &'a [[f64; 3]],
    pub ts_energy_eh: f64,
    pub imag_mode_cart: &'a [f64],
    pub total_charge: i32,
    pub spin_2s: u32,
}

/// Trace one mass-weighted downhill IRC branch (`sign = +1` or `-1`) from `seed.ts_coords_bohr`
/// followed by a BFGS quench to the nearest stationary minimum.
pub fn trace_irc_branch_with_eval<F>(
    seed: &IrcSeed<'_>,
    sign: i8,
    cfg: &IrcConfig,
    eval: &mut F,
) -> Result<IrcBranch, ScfError>
where
    F: FnMut(&[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), ScfError>,
{
    let atomic_numbers = seed.atomic_numbers;
    let masses = seed.masses;
    let ts_coords_bohr = seed.ts_coords_bohr;
    let ts_energy_eh = seed.ts_energy_eh;
    let imag_mode_cart = seed.imag_mode_cart;
    let total_charge = seed.total_charge;
    let spin_2s = seed.spin_2s;
    let n = ts_coords_bohr.len();
    let dim = 3 * n;
    if imag_mode_cart.len() != dim || masses.len() != n {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "dimension mismatch in trace_irc_branch_with_eval",
            "Supply N atoms, N masses, and a 3N imaginary normal mode vector.",
        ));
    }
    let sgn = if sign >= 0 { 1.0_f64 } else { -1.0_f64 };
    let mode_norm = norm2(imag_mode_cart);
    if mode_norm < 1.0e-12 {
        return Err(ScfError::new(
            REFUSAL_BARRIER_STATE_MISMATCH,
            "zero-norm imaginary normal mode supplied to IRC tracer",
            "Verify Eckart-projected Hessian has a genuine imaginary mode.",
        ));
    }
    let sqrt_m: Vec<f64> = masses.iter().map(|m| m.mass_da.sqrt()).collect();
    let inv_sqrt_m: Vec<f64> = sqrt_m.iter().map(|&s| 1.0 / s).collect();

    let mut path = vec![ts_coords_bohr.to_vec()];
    let mut energies = vec![ts_energy_eh];
    let mut arcs = vec![0.0_f64];

    // Initial displacement `± init_disp_bohr` along normalized Cartesian imaginary mode.
    let mut cur = ts_coords_bohr.to_vec();
    let mut init_arc2 = 0.0_f64;
    for a in 0..n {
        for k in 0..3 {
            let d = sgn * cfg.init_disp_bohr * imag_mode_cart[3 * a + k] / mode_norm;
            cur[a][k] += d;
            init_arc2 += (sqrt_m[a] * d).powi(2);
        }
    }
    let (mut e_cur, mut g_cur) = eval(&cur)?;
    let mut n_evals = 1usize;
    let mut s_arc = init_arc2.sqrt();
    path.push(cur.clone());
    energies.push(e_cur);
    arcs.push(s_arc);

    // Downhill mass-weighted steepest-descent with energy-monotone step-halving.
    let mut ds = cfg.step_size_mw;
    for _ in 0..cfg.max_steps_per_side {
        let g_flat = flatten_3d(&g_cur);
        if max_abs(&g_flat) < cfg.irc_grad_stop {
            break;
        }
        let mut g_mw = vec![0.0_f64; dim];
        for i in 0..dim {
            g_mw[i] = g_flat[i] * inv_sqrt_m[i / 3];
        }
        let gmw_norm = norm2(&g_mw);
        if gmw_norm < 1.0e-10 {
            break;
        }
        let mut accepted = false;
        let mut trial_ds = ds;
        for _ in 0..6 {
            let mut next = cur.clone();
            for a in 0..n {
                for k in 0..3 {
                    let dx_mw = -trial_ds * g_mw[3 * a + k] / gmw_norm;
                    next[a][k] += dx_mw * inv_sqrt_m[a];
                }
            }
            if let Ok((e_new, g_new)) = eval(&next) {
                n_evals += 1;
                if e_new.is_finite() && e_new <= e_cur + 2.0e-6 {
                    s_arc += trial_ds;
                    cur = next;
                    e_cur = e_new;
                    g_cur = g_new;
                    path.push(cur.clone());
                    energies.push(e_cur);
                    arcs.push(s_arc);
                    ds = (trial_ds * 1.15).min(cfg.step_size_mw * 2.0);
                    accepted = true;
                    break;
                }
            }
            trial_ds *= 0.5;
        }
        if !accepted {
            break;
        }
    }

    // Final BFGS quench from IRC endpoint directly into the basin minimum.
    let opt = optimize_with_eval(&cur, &cfg.quench_opt, |c| eval(c))?;
    n_evals += opt.n_evals;
    let basin = perceive_basin_identity(atomic_numbers, &opt.final_coords_bohr, total_charge, spin_2s)?;

    Ok(IrcBranch {
        sign: if sign >= 0 { 1 } else { -1 },
        path_bohr: path,
        energies_eh: energies,
        arc_lengths_mw: arcs,
        quenched_coords_bohr: opt.final_coords_bohr,
        quenched_energy_eh: opt.final_energy_eh,
        quenched_max_grad: opt.max_abs_grad,
        quench_converged: opt.converged,
        n_evals,
        basin,
    })
}

/// Controls for the mandatory `FW-54.08` transition-state confirmation gate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TsConfirmConfig {
    /// Maximum allowed gradient component at candidate `R‡` [Ha / Bohr].
    pub max_grad_tol: f64,
    /// Genuine imaginary mode cutoff [cm^-1] (modes `< imag_cutoff_cm_inv` are counted; default `-50.0`).
    pub imag_cutoff_cm_inv: f64,
    /// Residual rigid-body/grid noise floor [cm^-1] (modes in `[-15, 0)` ignored; modes in
    /// `[imag_cutoff_cm_inv, -noise_floor_cm_inv)` raise ambiguity warning / optional refusal).
    pub noise_floor_cm_inv: f64,
    /// Maximum allowed energy difference `|E_irc_quench - E_ref_basin|` [E_h] (default `1e-5`).
    pub endpoint_energy_tol_eh: f64,
    /// Central FD step [Bohr] used for the Eckart-projected Hessian.
    pub hess_fd_step_bohr: f64,
    /// IRC downhill trace & quench configuration.
    pub irc: IrcConfig,
}

impl Default for TsConfirmConfig {
    fn default() -> Self {
        Self {
            max_grad_tol: 1.0e-4,
            imag_cutoff_cm_inv: DEFAULT_TS_IMAG_CUTOFF_CM_INV,
            noise_floor_cm_inv: 15.0,
            endpoint_energy_tol_eh: DEFAULT_IRC_ENERGY_TOL_EH,
            hess_fd_step_bohr: DEFAULT_HESSIAN_STEP_BOHR,
            irc: IrcConfig::default(),
        }
    }
}

/// Verified reference endpoint passed into [`confirm_transition_state_with_eval`].
#[derive(Clone, Debug)]
pub struct ReferenceBasin {
    pub label: String,
    pub coords_bohr: Vec<[f64; 3]>,
    pub energy_eh: f64,
    pub identity: BasinIdentity,
}

/// Confirmed first-order transition-state receipt (strictly `Estimated`).
/// Constructed ONLY when `n_imag == 1`, `max|g| < tol`, AND ±IRC connects both reference basins!
#[derive(Clone, Debug)]
pub struct ConfirmedTsReceipt {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub ts_coords_bohr: Vec<[f64; 3]>,
    pub ts_energy_eh: f64,
    pub ts_max_abs_grad: f64,
    /// Unique reactive imaginary frequency (negative convention, e.g. `-1120.5 cm^-1`).
    pub imag_freq_cm_inv: f64,
    pub harmonic: HarmonicAnalysis,
    pub irc_to_reactant: IrcBranch,
    pub irc_to_product: IrcBranch,
    pub irc_reverse_mol_id: String,
    pub irc_forward_mol_id: String,
    pub reactant_energy_diff_eh: f64,
    pub product_energy_diff_eh: f64,
    pub forward_barrier_eh: f64,
    pub reverse_barrier_eh: f64,
    pub delta_e_rxn_eh: f64,
    pub forward_barrier_kj_mol: f64,
    pub reverse_barrier_kj_mol: f64,
    pub delta_e_rxn_kj_mol: f64,
    /// Exact thermodynamic identity residual `|(E_fwd - E_rev) - delta_e_rxn|` [E_h].
    pub thermocycle_residual_eh: f64,
    pub warnings: Vec<String>,
}

/// Mandatory `FW-54.08` TS confirmation gate.
///
/// Refuses with **`FCHEM-RUNG-BARRIER-STATE-MISMATCH`** unless ALL of the following hold:
/// 1. `max|g(R‡)| < cfg.max_grad_tol` (genuine stationary point).
/// 2. Eckart-projected Hessian has **exactly 1** imaginary mode below `cfg.imag_cutoff_cm_inv`
///    (refuses minima `n_imag == 0` and higher-order saddles `n_imag >= 2`).
/// 3. Mass-weighted `+IRC` and `-IRC` (after BFGS quench) connect to `reactant` and `product`
///    (in either orientation) with BOTH canonical `BasinIdentity` equality AND energy agreement
///    `< cfg.endpoint_energy_tol_eh`.
pub fn confirm_transition_state_with_eval<F>(
    isotopes: &[AtomIsotope],
    ts_coords_bohr: &[[f64; 3]],
    reactant: &ReferenceBasin,
    product: &ReferenceBasin,
    charge_spin: (i32, u32),
    cfg: &TsConfirmConfig,
    mut eval: F,
) -> Result<ConfirmedTsReceipt, ScfError>
where
    F: FnMut(&[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), ScfError>,
{
    let (total_charge, spin_2s) = charge_spin;
    let masses = resolve_isotope_masses_da(isotopes)?;
    let zs: Vec<u8> = isotopes.iter().map(|a| a.atomic_number).collect();
    let (ts_e, ts_g) = eval(ts_coords_bohr)?;
    let ts_mg = max_abs(&flatten_3d(&ts_g));
    if !ts_e.is_finite() || !ts_mg.is_finite() {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            "candidate TS yielded non-finite energy or gradient",
            "Inspect geometry and SCF convergence.",
        ));
    }
    if ts_mg >= cfg.max_grad_tol {
        return Err(ScfError::new(
            REFUSAL_BARRIER_STATE_MISMATCH,
            format!(
                "candidate TS is not stationary: max|g|={ts_mg:.3e} >= tol {:.3e} Ha/Bohr",
                cfg.max_grad_tol
            ),
            "Run P-RFO eigenvector-following refinement before invoking TS confirmation.",
        ));
    }
    let hess = compute_cartesian_hessian_fd(ts_coords_bohr, cfg.hess_fd_step_bohr, |c| {
        let (_, g) = eval(c)?;
        Ok(g)
    })?;
    let harmonic = analyze_harmonic_hessian(ts_coords_bohr, &masses, &hess, cfg.imag_cutoff_cm_inv)?;
    confirm_from_harmonic(
        &zs,
        &masses,
        ts_coords_bohr,
        ts_e,
        ts_mg,
        harmonic,
        reactant,
        product,
        total_charge,
        spin_2s,
        cfg,
        &mut eval,
    )
}

/// Variant of [`confirm_transition_state_with_eval`] reusing an already-computed
/// [`HarmonicAnalysis`] (saves `6N` gradient evals after P-RFO or tests pure confirmation logic).
#[allow(clippy::too_many_arguments)]
pub fn confirm_from_harmonic<F>(
    atomic_numbers: &[u8],
    masses: &[ResolvedAtomMass],
    ts_coords_bohr: &[[f64; 3]],
    ts_energy_eh: f64,
    ts_max_abs_grad: f64,
    harmonic: HarmonicAnalysis,
    reactant: &ReferenceBasin,
    product: &ReferenceBasin,
    total_charge: i32,
    spin_2s: u32,
    cfg: &TsConfirmConfig,
    eval: &mut F,
) -> Result<ConfirmedTsReceipt, ScfError>
where
    F: FnMut(&[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), ScfError>,
{
    if !ts_energy_eh.is_finite() || !ts_max_abs_grad.is_finite() {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            "candidate TS energy or max_abs_grad is non-finite",
            "Inspect geometry and SCF convergence.",
        ));
    }
    if ts_max_abs_grad >= cfg.max_grad_tol {
        return Err(ScfError::new(
            REFUSAL_BARRIER_STATE_MISMATCH,
            format!(
                "candidate TS max|g|={ts_max_abs_grad:.3e} >= tol {:.3e} Ha/Bohr",
                cfg.max_grad_tol
            ),
            "Tighten P-RFO convergence below 1e-4 Ha/Bohr.",
        ));
    }
    let imag_indices: Vec<usize> = harmonic
        .frequencies_cm_inv
        .iter()
        .enumerate()
        .filter(|&(_, &f)| f < cfg.imag_cutoff_cm_inv)
        .map(|(i, _)| i)
        .collect();
    if imag_indices.len() != 1 {
        return Err(ScfError::new(
            REFUSAL_BARRIER_STATE_MISMATCH,
            format!(
                "expected exactly 1 imaginary mode below {:.1} cm^-1, found {} (freqs={:?})",
                cfg.imag_cutoff_cm_inv,
                imag_indices.len(),
                harmonic.frequencies_cm_inv
            ),
            "Refine geometry with CI-NEB + P-RFO onto a genuine first-order saddle point.",
        ));
    }
    let mut warnings = Vec::new();
    for (idx, &f) in harmonic.frequencies_cm_inv.iter().enumerate() {
        if idx != imag_indices[0] && f < -cfg.noise_floor_cm_inv {
            warnings.push(format!(
                "small secondary negative mode {f:.2} cm^-1 inside [{:.1}, -{:.1}) cm^-1 grid-noise window",
                cfg.imag_cutoff_cm_inv, cfg.noise_floor_cm_inv
            ));
        }
    }
    let imag_idx = imag_indices[0];
    let imag_freq = harmonic.frequencies_cm_inv[imag_idx];
    let imag_mode = &harmonic.normal_modes_cart[imag_idx];

    let seed = IrcSeed {
        atomic_numbers,
        masses,
        ts_coords_bohr,
        ts_energy_eh,
        imag_mode_cart: imag_mode,
        total_charge,
        spin_2s,
    };
    let branch_pos = trace_irc_branch_with_eval(&seed, 1, &cfg.irc, eval)?;
    let branch_neg = trace_irc_branch_with_eval(&seed, -1, &cfg.irc, eval)?;

    let matches_basin = |br: &IrcBranch, rf: &ReferenceBasin| -> bool {
        br.basin.matches(&rf.identity)
            && (br.quenched_energy_eh - rf.energy_eh).abs() < cfg.endpoint_energy_tol_eh
    };

    let (irc_to_r, irc_to_p) = if matches_basin(&branch_neg, reactant)
        && matches_basin(&branch_pos, product)
    {
        (branch_neg, branch_pos)
    } else if matches_basin(&branch_pos, reactant) && matches_basin(&branch_neg, product) {
        (branch_pos, branch_neg)
    } else {
        return Err(ScfError::new(
            REFUSAL_BARRIER_STATE_MISMATCH,
            format!(
                "IRC endpoints failed to connect '{}' (id={}, E={:.8}) and '{}' (id={}, E={:.8}); got +IRC (id={}, bonds={:?}, E={:.8}) and -IRC (id={}, bonds={:?}, E={:.8})",
                reactant.label,
                reactant.identity.primary_id(),
                reactant.energy_eh,
                product.label,
                product.identity.primary_id(),
                product.energy_eh,
                branch_pos.basin.primary_id(),
                branch_pos.basin.bond_summary,
                branch_pos.quenched_energy_eh,
                branch_neg.basin.primary_id(),
                branch_neg.basin.bond_summary,
                branch_neg.quenched_energy_eh,
            ),
            "This saddle point does not bridge the declared reactant/product basins; inspect IRC XYZ trajectories and restart CI-NEB.",
        ));
    };

    let r_diff = (irc_to_r.quenched_energy_eh - reactant.energy_eh).abs();
    let p_diff = (irc_to_p.quenched_energy_eh - product.energy_eh).abs();
    let e_fwd = ts_energy_eh - reactant.energy_eh;
    let e_rev = ts_energy_eh - product.energy_eh;
    if e_fwd <= -cfg.endpoint_energy_tol_eh || e_rev <= -cfg.endpoint_energy_tol_eh {
        return Err(ScfError::new(
            REFUSAL_BARRIER_STATE_MISMATCH,
            format!(
                "candidate TS energy ({ts_energy_eh:.8} Ha) lies below declared reactant ({:.8} Ha, dE_fwd={e_fwd:.3e}) or product ({:.8} Ha, dE_rev={e_rev:.3e}) beyond endpoint tolerance {:.3e} Ha",
                reactant.energy_eh, product.energy_eh, cfg.endpoint_energy_tol_eh,
            ),
            "Re-verify that TS and both reference basins were evaluated on the exact same method/basis/grid/electronic state.",
        ));
    }
    let de_rxn = product.energy_eh - reactant.energy_eh;
    let residual = ((e_fwd - e_rev) - de_rxn).abs();

    Ok(ConfirmedTsReceipt {
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        ts_coords_bohr: ts_coords_bohr.to_vec(),
        ts_energy_eh,
        ts_max_abs_grad,
        imag_freq_cm_inv: imag_freq,
        harmonic,
        irc_reverse_mol_id: irc_to_r.basin.primary_id().to_owned(),
        irc_forward_mol_id: irc_to_p.basin.primary_id().to_owned(),
        irc_to_reactant: irc_to_r,
        irc_to_product: irc_to_p,
        reactant_energy_diff_eh: r_diff,
        product_energy_diff_eh: p_diff,
        forward_barrier_eh: e_fwd,
        reverse_barrier_eh: e_rev,
        delta_e_rxn_eh: de_rxn,
        forward_barrier_kj_mol: e_fwd * HARTREE_TO_KJ_MOL,
        reverse_barrier_kj_mol: e_rev * HARTREE_TO_KJ_MOL,
        delta_e_rxn_kj_mol: de_rxn * HARTREE_TO_KJ_MOL,
        thermocycle_residual_eh: residual,
        warnings,
    })
}

/// End-to-end QM helper evaluating `(energy_eh, gradient)` via [`compute_energy_and_gradient`].
pub fn qm_eval_fn(
    atomic_numbers: &[u8],
    coords_bohr: &[[f64; 3]],
    spec: &QmEngineSpec,
) -> Result<(f64, Vec<[f64; 3]>), ScfError> {
    let atoms: Vec<(u8, [f64; 3])> = atomic_numbers
        .iter()
        .copied()
        .zip(coords_bohr.iter().copied())
        .collect();
    let gr = compute_energy_and_gradient(&atoms, spec)?;
    Ok((gr.total_energy_eh, gr.total))
}

/// Summary of gas-phase Brauman double-well `S_N2` energetics (reporting BOTH central complex
/// barrier `ΔE‡_complex > 0` and separated-reactant barrier `ΔE‡_separated`).
#[derive(Clone, Debug)]
pub struct BraumanDoubleWellReport {
    pub complex_binding_reactant_kj_mol: f64,
    pub complex_binding_product_kj_mol: f64,
    pub barrier_fwd_complex_kj_mol: f64,
    pub barrier_rev_complex_kj_mol: f64,
    pub barrier_fwd_separated_kj_mol: f64,
    pub barrier_rev_separated_kj_mol: f64,
    pub delta_e_separated_kj_mol: f64,
    pub submerged_vs_separated: bool,
    pub solvation_caveat: &'static str,
}

/// Compute gas-phase Brauman double-well barriers relative to both ion-dipole complexes and
/// infinitely separated reactants/products.
#[must_use]
pub fn compute_brauman_report(
    e_sep_react_eh: f64,
    e_rc_eh: f64,
    e_ts_eh: f64,
    e_pc_eh: f64,
    e_sep_prod_eh: f64,
) -> BraumanDoubleWellReport {
    let b_fwd_sep = (e_ts_eh - e_sep_react_eh) * HARTREE_TO_KJ_MOL;
    BraumanDoubleWellReport {
        complex_binding_reactant_kj_mol: (e_rc_eh - e_sep_react_eh) * HARTREE_TO_KJ_MOL,
        complex_binding_product_kj_mol: (e_pc_eh - e_sep_prod_eh) * HARTREE_TO_KJ_MOL,
        barrier_fwd_complex_kj_mol: (e_ts_eh - e_rc_eh) * HARTREE_TO_KJ_MOL,
        barrier_rev_complex_kj_mol: (e_ts_eh - e_pc_eh) * HARTREE_TO_KJ_MOL,
        barrier_fwd_separated_kj_mol: b_fwd_sep,
        barrier_rev_separated_kj_mol: (e_ts_eh - e_sep_prod_eh) * HARTREE_TO_KJ_MOL,
        delta_e_separated_kj_mol: (e_sep_prod_eh - e_sep_react_eh) * HARTREE_TO_KJ_MOL,
        submerged_vs_separated: b_fwd_sep < 0.0,
        solvation_caveat: BRAUMAN_SOLVATION_CAVEAT,
    }
}

/// Signed tetrahedral umbrella volume `(h1 - c) · ((h2 - c) × (h3 - c))` [Bohr³] diagnosing
/// exact `S_N2` Walden stereocenter inversion (opposite signs in reactant/product, `≈ 0` at TS).
#[must_use]
pub fn signed_umbrella_volume(
    c: [f64; 3],
    h1: [f64; 3],
    h2: [f64; 3],
    h3: [f64; 3],
) -> f64 {
    let u = [h1[0] - c[0], h1[1] - c[1], h1[2] - c[2]];
    let v = [h2[0] - c[0], h2[1] - c[1], h2[2] - c[2]];
    let w = [h3[0] - c[0], h3[1] - c[1], h3[2] - c[2]];
    let cx = v[1] * w[2] - v[2] * w[1];
    let cy = v[2] * w[0] - v[0] * w[2];
    let cz = v[0] * w[1] - v[1] * w[0];
    u[0] * cx + u[1] * cy + u[2] * cz
}

/// Format a multi-frame MEP or IRC trajectory in standard XYZ format (coordinates in Ångströms).
#[must_use]
pub fn format_xyz_trajectory(
    atomic_numbers: &[u8],
    frames_bohr: &[Vec<[f64; 3]>],
    energies_eh: &[f64],
    label: &str,
) -> String {
    let mut out = String::new();
    let n = atomic_numbers.len();
    for (idx, frame) in frames_bohr.iter().enumerate() {
        let e = energies_eh.get(idx).copied().unwrap_or(f64::NAN);
        let _ = writeln!(out, "{n}");
        let _ = writeln!(
            out,
            "{label} frame={idx} energy_eh={e:.10} epistemic=Estimated unit=angstrom"
        );
        for (&z, pos) in atomic_numbers.iter().zip(frame.iter()) {
            let sym = Element::from_atomic_number(z)
                .map(|el| el.symbol())
                .unwrap_or("X");
            let _ = writeln!(
                out,
                "{sym:2} {:16.10} {:16.10} {:16.10}",
                pos[0] * BOHR_TO_ANGSTROM,
                pos[1] * BOHR_TO_ANGSTROM,
                pos[2] * BOHR_TO_ANGSTROM
            );
        }
    }
    out
}
