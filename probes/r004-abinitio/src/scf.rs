#![forbid(unsafe_code)]
//! Clean-room pure-Rust Restricted & Unrestricted Hartree–Fock (`RHF` / `UHF`) Self-Consistent
//! Field (`SCF`) solver (`FW-54.05`, ADR-125).
//!
//! Solves the Roothaan–Hall (`F C = S C eps`) and Pople–Nesbet (`F_a C_a = S C_a eps_a`,
//! `F_b C_b = S C_b eps_b`) equations from textbook quantum chemistry (Szabo & Ostlund Ch. 3;
//! Pulay 1980, 1982; Saunders & Hillier 1973; Helgaker–Jørgensen–Olsen Ch. 10) using:
//! - Canonical symmetric orthogonalization `X = U s^{-1/2}` dropping near-linear-dependent overlap
//!   modes `s_i < lindep_thresh` (default `1e-7`, explicit dropped-count warning).
//! - Clean-room Superposition of Atomic Densities (`SAD`) initial guess (multi-atom systems) with a
//!   tiny degeneracy-lifting kick on degenerate `p`/`d` subspaces
//!   (initial guess only — never alters `H_core` in SCF iterations) so isolated open-shell atoms
//!   (`C 3P, O 3P, F 2P, Cl 2P`) and closed-shell `O2` singlet lock cleanly without oscillation,
//!   plus optional `cos(theta) |HOMO> +/- sin(theta) |LUMO>` spin-symmetry breaking for stretched
//!   singlet diradicals (`H2` dissociation).
//! - Pulay DIIS extrapolation (`m = 8`, orthonormal commutator `e = X^T (F P S - S P F) X`,
//!   scaled partial-pivoted solve with Tikhonov regularization + oldest-vector pruning fallback).
//! - Adaptive density damping and Saunders–Hillier virtual level shifting
//!   `F_shift = F + sigma * (S - S P_spin S)`, always auditing convergence on the **unshifted**
//!   Fock commutator and energy.
//! - Post-SCF observables: exact `E_tot = E_1e + E_J + E_K + E_nn`, virial ratio `-<V>/<T>`,
//!   HOMO/LUMO energies & gap, electric dipole `[a.u., Debye]`, Mulliken and Löwdin atomic charges
//!   (summing to exact `charge`), and exact UHF `<S^2>` including the AO overlap matrix `S`.
//!
//! Epistemic policy: every output is strictly `Estimated` (`admitted: false`, `grants: []`,
//! `writes_to_chemdb: false`). Unconverged SCF returns a typed `FCHEM-RUNG-BUDGET` refusal.

use core::f64::consts::FRAC_PI_4;
use std::collections::{BTreeMap, VecDeque};

use fsci_linalg::{DecompOptions, eigh};

use crate::basis::{AtomShell, MolecularBasis};
use crate::integrals::{
    EriConfig, EriEngine, IntegralError, OneElectronIntegrals, compute_1e_integrals,
};
use crate::units::AU_TO_DEBYE;
use crate::{EpistemicColor, PROVENANCE_TAG};

/// Default canonical overlap eigenvalue cutoff (`s_i < 1e-7` dropped as near-linear-dependent).
pub const DEFAULT_LINDEP_THRESH: f64 = 1.0e-7;
/// Default energy convergence gate `|ΔE| < 1e-10 E_h`.
pub const DEFAULT_CONV_ENERGY_EH: f64 = 1.0e-10;
/// Default orthonormal DIIS commutator RMS gate `||X^T (F P S - S P F) X||_rms < 1e-8`.
pub const DEFAULT_CONV_DIIS_RMS: f64 = 1.0e-8;
/// Default maximum SCF iterations.
pub const DEFAULT_MAX_ITER: usize = 120;
/// Default Pulay DIIS subspace size.
pub const DEFAULT_DIIS_SPACE: usize = 8;
/// Spin-contamination warning threshold `|<S^2> - S(S+1)| > 0.10`.
pub const SPIN_CONTAMINATION_WARN_THRESH: f64 = 0.10;
/// Maximum allowed threads under RULE 1.1.
pub const MAX_SCF_THREADS: usize = 8;

/// Reference wavefunction family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScfMethod {
    /// Closed-shell Restricted Hartree–Fock (`spin_2s == 0`).
    Rhf,
    /// Open- or broken-symmetry Unrestricted Hartree–Fock.
    Uhf,
}

impl ScfMethod {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rhf => "rhf",
            Self::Uhf => "uhf",
        }
    }
}

/// Typed fail-closed refusal returned by the SCF engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScfError {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

impl ScfError {
    pub(crate) fn new(code: &'static str, message: impl Into<String>, remediation: &'static str) -> Self {
        Self {
            code,
            message: message.into(),
            remediation,
        }
    }
}

impl From<IntegralError> for ScfError {
    fn from(e: IntegralError) -> Self {
        Self {
            code: e.code,
            message: e.message,
            remediation: e.remediation,
        }
    }
}

impl core::fmt::Display for ScfError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ScfError {}

/// User-configurable controls for `run_scf` / `run_scf_with_integrals`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScfConfig {
    pub method: ScfMethod,
    /// Net molecular charge `Q` (e.g. `0` neutral, `-1` anion `F-`, `+1` cation `NH4+`).
    pub charge: i32,
    /// Number of unpaired electrons `2S = multiplicity - 1` (`0` singlet, `1` doublet, `2` triplet).
    pub spin_2s: u32,
    /// Convergence criterion on `|E_k - E_{k-1}|` [E_h].
    pub conv_energy_eh: f64,
    /// Convergence criterion on `||e_DIIS||_rms` in the orthonormal basis.
    pub conv_diis_rms: f64,
    /// Hard iteration cap; exceeding it refuses with `FCHEM-RUNG-BUDGET`.
    pub max_iter: usize,
    /// Pulay DIIS subspace dimension (`0` disables DIIS and runs damped SCF).
    pub diis_space: usize,
    /// Overlap eigenvalue threshold below which canonical vectors are dropped.
    pub lindep_thresh: f64,
    /// Optional fixed virtual orbital level shift [E_h] during early iterations (`0.0` = adaptive).
    pub level_shift_eh: f64,
    /// Density mixing damping weight `alpha in [0, 0.9]` used on non-DIIS / recovery steps
    /// (`P_new = (1 - alpha) * P_diag + alpha * P_old`).
    pub damping: f64,
    /// Rotate initial UHF `|HOMO>` and `|LUMO>` by `±break_spin_angle_rad` to break singlet spin
    /// symmetry for diradicals / stretched homolytic bonds (only affects `UHF`).
    pub break_spin_symmetry: bool,
    /// Mixing angle for HOMO–LUMO spin-symmetry breaking (default `pi / 4`).
    pub break_spin_angle_rad: f64,
    /// Dipole gauge origin in Bohr (default `[0.0, 0.0, 0.0]`).
    pub dipole_origin_bohr: [f64; 3],
    /// Deterministic `J/K` worker threads (`1..=8`, bitwise identical across counts).
    pub n_threads: usize,
    /// Integral screening / in-core threshold config when building `EriEngine`.
    pub eri_config: EriConfig,
}

impl ScfConfig {
    #[must_use]
    pub fn rhf(charge: i32) -> Self {
        Self {
            method: ScfMethod::Rhf,
            charge,
            spin_2s: 0,
            conv_energy_eh: DEFAULT_CONV_ENERGY_EH,
            conv_diis_rms: DEFAULT_CONV_DIIS_RMS,
            max_iter: DEFAULT_MAX_ITER,
            diis_space: DEFAULT_DIIS_SPACE,
            lindep_thresh: DEFAULT_LINDEP_THRESH,
            level_shift_eh: 0.0,
            damping: 0.5,
            break_spin_symmetry: false,
            break_spin_angle_rad: FRAC_PI_4,
            dipole_origin_bohr: [0.0; 3],
            n_threads: 1,
            eri_config: EriConfig::default(),
        }
    }

    #[must_use]
    pub fn uhf(charge: i32, spin_2s: u32) -> Self {
        Self {
            method: ScfMethod::Uhf,
            spin_2s,
            ..Self::rhf(charge)
        }
    }
}

/// Converged Hartree–Fock energy decomposition, orbitals, densities, and post-SCF diagnostics.
#[derive(Clone, Debug)]
pub struct ScfResult {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub method: ScfMethod,
    pub converged: bool,
    pub iterations: usize,
    pub n_ao: usize,
    pub n_mo: usize,
    pub n_dropped_linear_dep: usize,
    pub min_overlap_eigenvalue: f64,
    pub n_electrons: usize,
    pub n_alpha: usize,
    pub n_beta: usize,
    pub charge: i32,
    pub spin_2s: u32,
    /// Total energy `E_tot = E_elec + E_nn` [E_h].
    pub total_energy_eh: f64,
    /// Electronic energy `E_elec = E_1e + E_J + E_K` [E_h].
    pub electronic_energy_eh: f64,
    /// One-electron energy `tr(P_tot * H_core)` [E_h].
    pub e_1e_eh: f64,
    /// Kinetic expectation `<T> = tr(P_tot * T)` [E_h].
    pub e_kin_eh: f64,
    /// Nuclear-electron attraction `<V_ne> = tr(P_tot * V_nuc)` [E_h].
    pub e_nuc_elec_eh: f64,
    /// Classical Coulomb repulsion `0.5 * tr(P_tot * J_tot)` [E_h].
    pub e_j_eh: f64,
    /// Exact HF exchange (`-0.25 * tr(P K)` RHF, `-0.5 * (tr(P_a K_a) + tr(P_b K_b))` UHF) [E_h].
    pub e_k_eh: f64,
    /// Nuclear-nuclear repulsion `sum_{A<B} Z_A Z_B / R_AB` [E_h].
    pub nuclear_repulsion_eh: f64,
    /// Virial ratio `-<V> / <T>` (`None` if `<T> == 0`).
    pub virial_ratio: Option<f64>,
    pub final_delta_e_eh: f64,
    pub final_diis_rms: f64,
    /// Electric dipole moment `sum_A Z_A (R_A - O) - tr(P_tot (r - O))` [a.u. = e * a_0].
    pub dipole_au: [f64; 3],
    /// Electric dipole moment [Debye].
    pub dipole_debye: [f64; 3],
    pub dipole_norm_debye: f64,
    /// Mulliken gross atomic charges (`q_A = Z_A - sum_{u in A} (P S)_{uu}`).
    pub mulliken_charges: Vec<f64>,
    /// Löwdin atomic charges (`q_A = Z_A - sum_{u in A} (S^{1/2} P S^{1/2})_{uu}`).
    pub lowdin_charges: Vec<f64>,
    /// Exact spin-squared expectation `<S^2>` (`0.0` for RHF; includes AO overlap `S` for UHF).
    pub s_squared: f64,
    /// Ideal spin-squared `S(S + 1)`.
    pub s_squared_exact: f64,
    /// Effective spin multiplicity `sqrt(1 + 4 <S^2>)`.
    pub multiplicity_eff: f64,
    /// `true` when `|<S^2> - S(S+1)| > 0.10`.
    pub spin_contaminated: bool,
    /// Alpha (or RHF spatial) MO energies [E_h], length `n_mo`.
    pub eps_alpha: Vec<f64>,
    /// Beta MO energies [E_h], length `n_mo` (equals `eps_alpha` for RHF).
    pub eps_beta: Vec<f64>,
    /// Alpha MO coefficients `C_alpha` (`n_ao x n_mo`, row-major: `c[ao * n_mo + mo]`).
    pub c_alpha: Vec<f64>,
    /// Beta MO coefficients `C_beta` (`n_ao x n_mo`, row-major).
    pub c_beta: Vec<f64>,
    /// Alpha spin density `P_alpha = C_{a,occ} C_{a,occ}^T` (`n_ao x n_ao`, row-major).
    pub p_alpha: Vec<f64>,
    /// Beta spin density `P_beta = C_{b,occ} C_{b,occ}^T` (`n_ao x n_ao`, row-major).
    pub p_beta: Vec<f64>,
    /// Total density `P_tot = P_alpha + P_beta` (`n_ao x n_ao`, row-major).
    pub p_total: Vec<f64>,
    pub homo_alpha_eh: Option<f64>,
    pub lumo_alpha_eh: Option<f64>,
    pub homo_beta_eh: Option<f64>,
    pub lumo_beta_eh: Option<f64>,
    pub warnings: Vec<String>,
}

// ---------------------------------------------------------------------------
// Dense row-major linear algebra helpers (pure safe Rust, deterministic order)
// ---------------------------------------------------------------------------

#[inline]
fn mat_mul(a: &[f64], b: &[f64], m: usize, k: usize, n: usize) -> Vec<f64> {
    let mut c = vec![0.0_f64; m * n];
    for i in 0..m {
        let a_row = &a[i * k..(i + 1) * k];
        let c_row = &mut c[i * n..(i + 1) * n];
        for p in 0..k {
            let aip = a_row[p];
            if aip == 0.0 {
                continue;
            }
            let b_row = &b[p * n..(p + 1) * n];
            for j in 0..n {
                c_row[j] += aip * b_row[j];
            }
        }
    }
    c
}

/// Compute `A^T * B` where `A` is `k x m` and `B` is `k x n`, yielding `m x n`.
#[inline]
fn mat_t_mul(a: &[f64], b: &[f64], k: usize, m: usize, n: usize) -> Vec<f64> {
    let mut c = vec![0.0_f64; m * n];
    for p in 0..k {
        let a_row = &a[p * m..(p + 1) * m];
        let b_row = &b[p * n..(p + 1) * n];
        for i in 0..m {
            let api = a_row[i];
            if api == 0.0 {
                continue;
            }
            let c_row = &mut c[i * n..(i + 1) * n];
            for j in 0..n {
                c_row[j] += api * b_row[j];
            }
        }
    }
    c
}

/// Compute `tr(A * B)` for symmetric `n x n` row-major matrices (`sum_{i,j} A_{ij} B_{ij}`).
#[inline]
pub(crate) fn trace_sym_prod(a: &[f64], b: &[f64]) -> f64 {
    let mut sum = 0.0_f64;
    let mut comp = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let term = x * y;
        let t = sum + term;
        if sum.abs() >= term.abs() {
            comp += (sum - t) + term;
        } else {
            comp += (term - t) + sum;
        }
        sum = t;
    }
    sum + comp
}

pub(crate) fn symmetrize(mat: &mut [f64], n: usize) {
    for i in 0..n {
        for j in 0..i {
            let avg = 0.5 * (mat[i * n + j] + mat[j * n + i]);
            mat[i * n + j] = avg;
            mat[j * n + i] = avg;
        }
    }
}

fn sym_eigh(mat: &[f64], n: usize) -> Result<(Vec<f64>, Vec<f64>), ScfError> {
    if n == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    if n == 1 {
        let v = mat[0];
        if !v.is_finite() {
            return Err(ScfError::new(
                "FCHEM-NUM-INVALID",
                "non-finite 1x1 matrix entry in symmetric eigensolver",
                "Check geometry and basis conditioning.",
            ));
        }
        return Ok((vec![v], vec![1.0]));
    }
    let mut rows = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        rows[i][i] = mat[i * n + i];
        for j in 0..i {
            let avg = 0.5 * (mat[i * n + j] + mat[j * n + i]);
            rows[i][j] = avg;
            rows[j][i] = avg;
        }
    }
    let res = eigh(&rows, DecompOptions::default()).map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("symmetric eigensolver failed: {e:?}"),
            "Check overlap conditioning (`lindep_thresh`) and nuclear separations.",
        )
    })?;
    let mut vecs = vec![0.0_f64; n * n];
    for r in 0..n {
        for c in 0..n {
            vecs[r * n + c] = res.eigenvectors[r][c];
        }
    }
    Ok((res.eigenvalues, vecs))
}

/// Canonical orthogonalizer `X = U_kept * diag(s_kept^{-1/2})` (`n_ao x n_mo`) plus
/// symmetric square-root `S^{1/2}` (`n_ao x n_ao`) for Löwdin population analysis.
pub(crate) struct Orthogonalizer {
    pub(crate) n_ao: usize,
    pub(crate) n_mo: usize,
    pub(crate) n_dropped: usize,
    pub(crate) min_eig: f64,
    x: Vec<f64>,      // n_ao x n_mo
    s_half: Vec<f64>, // n_ao x n_ao
}

pub(crate) fn build_orthogonalizer(s: &[f64], n_ao: usize, thresh: f64) -> Result<Orthogonalizer, ScfError> {
    if !thresh.is_finite() || thresh <= 0.0 || thresh >= 1.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("invalid lindep_thresh={thresh} (must lie in (0, 1))"),
            "Use lindep_thresh in [1e-12, 1e-3], default 1e-7.",
        ));
    }
    let (eigs, vecs) = sym_eigh(s, n_ao)?;
    let min_eig = eigs.iter().copied().fold(f64::INFINITY, f64::min);
    let kept: Vec<usize> = eigs
        .iter()
        .enumerate()
        .filter(|&(_, &v)| v >= thresh)
        .map(|(i, _)| i)
        .collect();
    if kept.is_empty() {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "all {n_ao} overlap eigenvalues fell below lindep_thresh={thresh:.2e} (min={min_eig:.2e})"
            ),
            "Check for overlapping atoms or lower `lindep_thresh`.",
        ));
    }
    let n_mo = kept.len();
    let mut x = vec![0.0_f64; n_ao * n_mo];
    for (col_out, &col_in) in kept.iter().enumerate() {
        let inv_sq = 1.0 / eigs[col_in].sqrt();
        for r in 0..n_ao {
            x[r * n_mo + col_out] = vecs[r * n_ao + col_in] * inv_sq;
        }
    }
    // Symmetric S^{+1/2} = sum_{k: s_k > 0} sqrt(s_k) u_k u_k^T (retaining all kept modes).
    let mut s_half = vec![0.0_f64; n_ao * n_ao];
    for &k in &kept {
        let sk = eigs[k].sqrt();
        for i in 0..n_ao {
            let ui = sk * vecs[i * n_ao + k];
            for j in 0..=i {
                s_half[i * n_ao + j] += ui * vecs[j * n_ao + k];
            }
        }
    }
    for i in 0..n_ao {
        for j in 0..i {
            s_half[j * n_ao + i] = s_half[i * n_ao + j];
        }
    }
    Ok(Orthogonalizer {
        n_ao,
        n_mo,
        n_dropped: n_ao - n_mo,
        min_eig,
        x,
        s_half,
    })
}

/// Solve generalized symmetric eigenproblem `F C = S C eps` via `F' = X^T F X`, `C = X C'`.
pub(crate) fn solve_fock(f: &[f64], orth: &Orthogonalizer) -> Result<(Vec<f64>, Vec<f64>), ScfError> {
    let n_ao = orth.n_ao;
    let n_mo = orth.n_mo;
    let fx = mat_mul(f, &orth.x, n_ao, n_ao, n_mo);
    let mut f_prime = mat_t_mul(&orth.x, &fx, n_ao, n_mo, n_mo);
    symmetrize(&mut f_prime, n_mo);
    let (eps, c_prime) = sym_eigh(&f_prime, n_mo)?;
    let c = mat_mul(&orth.x, &c_prime, n_ao, n_mo, n_mo);
    Ok((eps, c))
}

/// Build single-spin density `P = C_occ * C_occ^T` (`n_ao x n_ao`, symmetric).
pub(crate) fn build_spin_density(c: &[f64], n_ao: usize, n_mo: usize, n_occ: usize) -> Vec<f64> {
    let mut p = vec![0.0_f64; n_ao * n_ao];
    for i in 0..n_ao {
        let ci = &c[i * n_mo..i * n_mo + n_occ];
        for j in 0..=i {
            let cj = &c[j * n_mo..j * n_mo + n_occ];
            let mut sum = 0.0_f64;
            for occ in 0..n_occ {
                sum += ci[occ] * cj[occ];
            }
            p[i * n_ao + j] = sum;
            p[j * n_ao + i] = sum;
        }
    }
    p
}

/// Compute orthonormal Pulay commutator error vector `e = X^T (F P S - S P F) X` (`n_mo * n_mo`).
pub(crate) fn diis_error_vec(f: &[f64], p_spin: &[f64], s: &[f64], orth: &Orthogonalizer) -> Vec<f64> {
    let n = orth.n_ao;
    let m = orth.n_mo;
    let fp = mat_mul(f, p_spin, n, n, n);
    let fps = mat_mul(&fp, s, n, n, n);
    // Since F, P, S are symmetric, (S P F) = (F P S)^T!
    let mut comm = vec![0.0_f64; n * n];
    for i in 0..n {
        for j in 0..n {
            comm[i * n + j] = fps[i * n + j] - fps[j * n + i];
        }
    }
    let cx = mat_mul(&comm, &orth.x, n, n, m);
    mat_t_mul(&orth.x, &cx, n, m, m)
}

/// Apply Saunders–Hillier virtual level shift `F_shift = F + sigma * (S - S P_spin S)`.
pub(crate) fn apply_level_shift(f: &[f64], p_spin: &[f64], s: &[f64], n: usize, sigma: f64) -> Vec<f64> {
    if sigma <= 0.0 {
        return f.to_vec();
    }
    let sp = mat_mul(s, p_spin, n, n, n);
    let sps = mat_mul(&sp, s, n, n, n);
    let mut out = vec![0.0_f64; n * n];
    for idx in 0..n * n {
        out[idx] = f[idx] + sigma * (s[idx] - sps[idx]);
    }
    symmetrize(&mut out, n);
    out
}

/// Partial-pivoted Gaussian elimination on a tiny dense `(d x d)` system `A x = b`.
fn solve_small_linear(mut a: Vec<f64>, mut b: Vec<f64>, d: usize) -> Option<Vec<f64>> {
    for col in 0..d {
        let mut piv_row = col;
        let mut piv_val = a[col * d + col].abs();
        for r in (col + 1)..d {
            let v = a[r * d + col].abs();
            if v > piv_val {
                piv_val = v;
                piv_row = r;
            }
        }
        if !piv_val.is_finite() || piv_val < 1.0e-14 {
            return None;
        }
        if piv_row != col {
            for c in col..d {
                a.swap(col * d + c, piv_row * d + c);
            }
            b.swap(col, piv_row);
        }
        let diag = a[col * d + col];
        for r in (col + 1)..d {
            let factor = a[r * d + col] / diag;
            if factor == 0.0 {
                continue;
            }
            a[r * d + col] = 0.0;
            for c in (col + 1)..d {
                a[r * d + c] -= factor * a[col * d + c];
            }
            b[r] -= factor * b[col];
        }
    }
    let mut x = vec![0.0_f64; d];
    for r in (0..d).rev() {
        let mut s = b[r];
        for c in (r + 1)..d {
            s -= a[r * d + c] * x[c];
        }
        let val = s / a[r * d + r];
        if !val.is_finite() {
            return None;
        }
        x[r] = val;
    }
    Some(x)
}

#[inline]
pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut s = 0.0_f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        s += x * y;
    }
    s
}

pub(crate) struct DiisBuffer {
    max_space: usize,
    focks: VecDeque<Vec<f64>>,
    errors: VecDeque<Vec<f64>>,
}

impl DiisBuffer {
    pub(crate) fn new(max_space: usize) -> Self {
        Self {
            max_space,
            focks: VecDeque::with_capacity(max_space + 1),
            errors: VecDeque::with_capacity(max_space + 1),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.focks.clear();
        self.errors.clear();
    }

    pub(crate) fn push(&mut self, fock: Vec<f64>, err: Vec<f64>) {
        if self.max_space == 0 {
            return;
        }
        if self.focks.len() >= self.max_space {
            self.focks.pop_front();
            self.errors.pop_front();
        }
        self.focks.push_back(fock);
        self.errors.push_back(err);
    }

    /// Extrapolate linear combination `sum_i c_i F_i` minimizing `||sum_i c_i e_i||_2` subject to
    /// `sum_i c_i = 1`. Falls back to Tikhonov shift, then oldest-vector pruning, or returns `None`.
    pub(crate) fn extrapolate(&mut self) -> Option<Vec<f64>> {
        while self.focks.len() >= 2 {
            let m = self.focks.len();
            let mut b_raw = vec![0.0_f64; m * m];
            let mut max_diag = 0.0_f64;
            for i in 0..m {
                for j in 0..=i {
                    let v = dot(&self.errors[i], &self.errors[j]);
                    b_raw[i * m + j] = v;
                    b_raw[j * m + i] = v;
                    if i == j {
                        max_diag = max_diag.max(v.abs());
                    }
                }
            }
            if !max_diag.is_finite() {
                return None;
            }
            if max_diag == 0.0 {
                return Some(self.focks.back()?.clone());
            }
            let d = m + 1;
            let try_solve = |reg: f64| -> Option<Vec<f64>> {
                let mut mat = vec![0.0_f64; d * d];
                let mut rhs = vec![0.0_f64; d];
                for i in 0..m {
                    for j in 0..m {
                        mat[i * d + j] = b_raw[i * m + j] / max_diag;
                    }
                    mat[i * d + i] += reg;
                    mat[i * d + m] = -1.0;
                    mat[m * d + i] = -1.0;
                }
                rhs[m] = -1.0;
                let sol = solve_small_linear(mat, rhs, d)?;
                let coeffs = &sol[..m];
                let sum_c: f64 = coeffs.iter().sum();
                let max_abs_c = coeffs.iter().map(|c| c.abs()).fold(0.0_f64, f64::max);
                if (sum_c - 1.0).abs() > 1e-8 || max_abs_c > 1.0e4 {
                    return None;
                }
                Some(coeffs.to_vec())
            };
            let coeffs_opt = try_solve(0.0)
                .or_else(|| try_solve(1.0e-11))
                .or_else(|| try_solve(1.0e-9));
            if let Some(coeffs) = coeffs_opt {
                let len = self.focks[0].len();
                let mut out = vec![0.0_f64; len];
                for (i, &ci) in coeffs.iter().enumerate() {
                    let fi = &self.focks[i];
                    for (dst, &src) in out.iter_mut().zip(fi.iter()) {
                        *dst += ci * src;
                    }
                }
                return Some(out);
            }
            // Drop oldest vector and retry smaller subspace.
            self.focks.pop_front();
            self.errors.pop_front();
        }
        None
    }
}

/// Build a clean-room Superposition of Atomic Densities (`SAD`) total density matrix (`n_ao x n_ao`)
/// for multi-atom systems by solving a tiny spherically-averaged fractional-occupation neutral-atom
/// RHF problem once per unique atomic number `Z` (Almlöf 1982; Van Lenthe et al. 2006).
///
/// Gives realistic core/valence electron-electron screening on iteration 0 so open-shell radicals
/// (e.g. `OH X 2Pi` vs bare-`H_core` `A 2Sigma+`) start in the correct valence orbital ordering with
/// zero hardcoded element tables or empirical parameters.
pub(crate) fn build_sad_fock_guess(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    n_threads: usize,
) -> Result<Vec<f64>, ScfError> {
    if atoms.len() < 2 {
        return Ok(one_e.core_h.clone());
    }
    let n = basis.n_ao;
    let mut atom_densities: BTreeMap<u8, (usize, Vec<f64>)> = BTreeMap::new();

    for (a_idx, &(z, _)) in atoms.iter().enumerate() {
        if atom_densities.contains_key(&z) {
            continue;
        }
        let mut sub_shells = Vec::new();
        let mut sub_off = 0usize;
        for sh in &basis.shells {
            if sh.atom_index == a_idx {
                let nf = sh.shell.n_functions();
                sub_shells.push(AtomShell {
                    atom_index: 0,
                    atomic_number: z,
                    center_bohr: [0.0; 3],
                    ao_offset: sub_off,
                    shell: sh.shell.clone(),
                });
                sub_off += nf;
            }
        }
        let na = sub_off;
        if na == 0 {
            atom_densities.insert(z, (0, Vec::new()));
            continue;
        }
        let sub_basis = MolecularBasis {
            basis_name: basis.basis_name.clone(),
            angular_convention: basis.angular_convention,
            basis_blake3: basis.basis_blake3.clone(),
            n_ao: na,
            shells: sub_shells,
        };
        let sub_atom = [(z, [0.0; 3])];
        let sub_1e = compute_1e_integrals(&sub_basis, &sub_atom, [0.0; 3])?;
        let sub_eri = EriEngine::build(&sub_basis, EriConfig::default())?;
        let sub_orth = build_orthogonalizer(&sub_1e.overlap, na, DEFAULT_LINDEP_THRESH)?;
        let nm = sub_orth.n_mo;

        let mut p_at = vec![0.0_f64; na * na];
        let mut f_at = sub_1e.core_h.clone();
        let z_elec = f64::from(z);

        for step in 0..24 {
            let (eps, c) = solve_fock(&f_at, &sub_orth)?;
            // Automatic spherical Aufbau: group near-degenerate levels and divide remaining
            // electrons uniformly across each degenerate shell.
            let mut occ = vec![0.0_f64; nm];
            let mut rem = z_elec;
            let mut i = 0usize;
            while i < nm && rem > 1.0e-12 {
                let mut j = i + 1;
                while j < nm && (eps[j] - eps[i]).abs() < 2.0e-3 {
                    j += 1;
                }
                let g = (j - i) as f64;
                let cap = 2.0 * g;
                let take = rem.min(cap);
                let per_orb = take / g;
                for slot in &mut occ[i..j] {
                    *slot = per_orb;
                }
                rem -= take;
                i = j;
            }
            let mut p_new = vec![0.0_f64; na * na];
            for r in 0..na {
                for s in 0..=r {
                    let mut sum = 0.0_f64;
                    for (k, &fk) in occ.iter().enumerate() {
                        if fk > 0.0 {
                            sum += fk * c[r * nm + k] * c[s * nm + k];
                        }
                    }
                    p_new[r * na + s] = sum;
                    p_new[s * na + r] = sum;
                }
            }
            let mut max_dp = 0.0_f64;
            if step == 0 {
                p_at = p_new;
                max_dp = 1.0;
            } else {
                for idx in 0..na * na {
                    let mixed = 0.5 * p_new[idx] + 0.5 * p_at[idx];
                    max_dp = max_dp.max((mixed - p_at[idx]).abs());
                    p_at[idx] = mixed;
                }
            }
            if max_dp < 1.0e-7 {
                break;
            }
            let (ja, ka) = sub_eri.build_jk_symmetric(&p_at, 1)?;
            for idx in 0..na * na {
                f_at[idx] = sub_1e.core_h[idx] + ja[idx] - 0.5 * ka[idx];
            }
            symmetrize(&mut f_at, na);
        }
        atom_densities.insert(z, (na, p_at));
    }

    let mut p_sad = vec![0.0_f64; n * n];
    for (a_idx, &(z, _)) in atoms.iter().enumerate() {
        let Some((na, p_at)) = atom_densities.get(&z) else {
            continue;
        };
        if *na == 0 {
            continue;
        }
        let mut g_idx = Vec::with_capacity(*na);
        for sh in &basis.shells {
            if sh.atom_index == a_idx {
                let nf = sh.shell.n_functions();
                for m in 0..nf {
                    g_idx.push(sh.ao_offset + m);
                }
            }
        }
        if g_idx.len() != *na {
            return Ok(one_e.core_h.clone());
        }
        for (lr, &gr) in g_idx.iter().enumerate() {
            for (lc, &gc) in g_idx.iter().enumerate() {
                p_sad[gr * n + gc] = p_at[lr * (*na) + lc];
            }
        }
    }

    let (j0, k0) = eri.build_jk_symmetric(&p_sad, n_threads)?;
    let mut f0 = vec![0.0_f64; n * n];
    for idx in 0..n * n {
        f0[idx] = one_e.core_h[idx] + j0[idx] - 0.5 * k0[idx];
    }
    symmetrize(&mut f0, n);
    Ok(f0)
}

/// Apply a tiny deterministic symmetry-breaking perturbation ONLY to the initial guess Fock matrix
/// when degenerate `p`/`d` orbitals straddle the Fermi level (such as isolated `C 3P, O 3P, F 2P,
/// Cl 2P` atoms or closed-shell `O2` singlet `pi*`). Never modifies `H_core` during SCF iterations!
pub(crate) fn perturbed_initial_hcore(
    h_core: &[f64],
    basis: &MolecularBasis,
    orth: &Orthogonalizer,
    n_occ: usize,
    is_beta_open: bool,
) -> Result<Vec<f64>, ScfError> {
    if n_occ == 0 || n_occ >= orth.n_mo {
        return Ok(h_core.to_vec());
    }
    let (eps, _) = solve_fock(h_core, orth)?;
    let gap = (eps[n_occ] - eps[n_occ - 1]).abs();
    if gap >= 1.0e-4 {
        return Ok(h_core.to_vec());
    }
    let n = basis.n_ao;
    let mut h_guess = h_core.to_vec();
    // Deterministic axis-breaking weights on p (3) and d (5/6) components.
    const P_KICK: [f64; 3] = [-1.7e-3, -0.4e-3, 2.1e-3];
    const D_KICK: [f64; 6] = [-1.1e-3, -0.5e-3, 0.2e-3, 0.6e-3, 0.8e-3, -0.3e-3];
    let sign = if is_beta_open { 1.0 } else { -1.0 };
    for sh in &basis.shells {
        let off = sh.ao_offset;
        match sh.shell.angular_momentum {
            1 => {
                for (m, &k) in P_KICK.iter().enumerate() {
                    if off + m < n {
                        h_guess[(off + m) * n + (off + m)] += sign * k;
                    }
                }
            }
            2 => {
                let nf = sh.shell.n_functions();
                for m in 0..nf.min(D_KICK.len()) {
                    if off + m < n {
                        h_guess[(off + m) * n + (off + m)] += sign * D_KICK[m] * 0.5;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(h_guess)
}

/// Rotate the `(HOMO, LUMO)` pair of `C` in-place by angle `theta` (`cos |H> + sin |L>`).
pub(crate) fn mix_homo_lumo(c: &mut [f64], n_ao: usize, n_mo: usize, n_occ: usize, theta: f64) {
    if n_occ == 0 || n_occ >= n_mo || theta == 0.0 {
        return;
    }
    let h = n_occ - 1;
    let l = n_occ;
    let ct = theta.cos();
    let st = theta.sin();
    for r in 0..n_ao {
        let ch = c[r * n_mo + h];
        let cl = c[r * n_mo + l];
        c[r * n_mo + h] = ct * ch + st * cl;
        c[r * n_mo + l] = -st * ch + ct * cl;
    }
}

/// Validate electron count, spin multiplicity parity, and configuration controls.
fn validate_system_and_config(
    atoms: &[(u8, [f64; 3])],
    basis: &MolecularBasis,
    cfg: &ScfConfig,
) -> Result<(usize, usize, usize), ScfError> {
    if atoms.is_empty() {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "cannot run SCF on empty atom list",
            "Provide at least one atom.",
        ));
    }
    if basis.n_ao == 0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "basis has 0 atomic orbitals",
            "Build a non-empty MolecularBasis for the molecule.",
        ));
    }
    if cfg.max_iter == 0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-BUDGET",
            "max_iter must be >= 1",
            "Set ScfConfig::max_iter >= 1 (default 120).",
        ));
    }
    if !cfg.conv_energy_eh.is_finite()
        || cfg.conv_energy_eh <= 0.0
        || !cfg.conv_diis_rms.is_finite()
        || cfg.conv_diis_rms <= 0.0
    {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "convergence tolerances must be strictly positive and finite",
            "Use conv_energy_eh ~ 1e-10 and conv_diis_rms ~ 1e-8.",
        ));
    }
    if !cfg.damping.is_finite() || !(0.0..=0.95).contains(&cfg.damping) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("damping={} must lie in [0.0, 0.95]", cfg.damping),
            "Use damping in [0.0, 0.95], default 0.5.",
        ));
    }
    if !cfg.level_shift_eh.is_finite() || cfg.level_shift_eh < 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("level_shift_eh={} must be finite and >= 0", cfg.level_shift_eh),
            "Use level_shift_eh >= 0.0 (e.g. 0.0 or 0.3).",
        ));
    }
    if cfg.n_threads == 0 || cfg.n_threads > MAX_SCF_THREADS {
        return Err(ScfError::new(
            "FCHEM-RUNG-CAPACITY-EXCEEDED",
            format!(
                "n_threads={} must lie in 1..={MAX_SCF_THREADS} (RULE 1.1)",
                cfg.n_threads
            ),
            "Request 1..=8 threads.",
        ));
    }
    if !cfg.dipole_origin_bohr.iter().all(|v| v.is_finite()) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "dipole_origin_bohr must contain finite Bohr coordinates",
            "Provide finite dipole_origin_bohr coordinates.",
        ));
    }
    for (si, sh) in basis.shells.iter().enumerate() {
        if sh.atom_index >= atoms.len() {
            return Err(ScfError::new(
                "FCHEM-NUM-INVALID",
                format!("shell {si} atom_index={} out of bounds for {} atom(s)", sh.atom_index, atoms.len()),
                "Build MolecularBasis from the exact matching atoms slice.",
            ));
        }
        let end_ao = sh.ao_offset.checked_add(sh.shell.n_functions());
        if end_ao.is_none_or(|e| e > basis.n_ao) {
            return Err(ScfError::new(
                "FCHEM-NUM-INVALID",
                format!("shell {si} AO slice exceeds basis.n_ao={}", basis.n_ao),
                "Rebuild MolecularBasis via build_molecular_basis.",
            ));
        }
    }
    let total_z: i64 = atoms.iter().map(|&(z, _)| i64::from(z)).sum();
    let n_elec_i = total_z - i64::from(cfg.charge);
    if n_elec_i <= 0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "non-positive electron count N_e={n_elec_i} (sum Z={total_z}, charge={})",
                cfg.charge
            ),
            "Ensure total nuclear charge minus molecular charge is >= 1.",
        ));
    }
    let n_elec = n_elec_i as usize;
    let two_s = cfg.spin_2s as usize;
    if two_s > n_elec || !(n_elec - two_s).is_multiple_of(2) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "impossible electron/spin parity: N_e={n_elec}, spin_2s={two_s} (multiplicity={})",
                two_s + 1
            ),
            "Require spin_2s <= N_e and (N_e - spin_2s) % 2 == 0.",
        ));
    }
    if cfg.method == ScfMethod::Rhf && two_s != 0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "closed-shell RHF requires spin_2s=0 (singlet), got spin_2s={two_s}"
            ),
            "Select ScfMethod::Uhf for open-shell systems.",
        ));
    }
    let n_alpha = (n_elec + two_s) / 2;
    let n_beta = (n_elec - two_s) / 2;
    Ok((n_elec, n_alpha, n_beta))
}

pub(crate) fn compute_dipole_and_charges(
    atoms: &[(u8, [f64; 3])],
    basis: &MolecularBasis,
    one_e: &OneElectronIntegrals,
    orth: &Orthogonalizer,
    p_total: &[f64],
    origin: [f64; 3],
) -> ([f64; 3], [f64; 3], f64, Vec<f64>, Vec<f64>) {
    let n = basis.n_ao;
    let n_elec_tr = trace_sym_prod(p_total, &one_e.overlap);
    let mut dip_au = [0.0_f64; 3];
    for c in 0..3 {
        let nuc: f64 = atoms
            .iter()
            .map(|&(z, r)| f64::from(z) * (r[c] - origin[c]))
            .sum();
        // Shift electronic dipole exactly when cfg.dipole_origin_bohr != one_e.dipole_origin_bohr:
        // <u | r_c - O_cfg | v> = <u | r_c - O_1e | v> + (O_1e - O_cfg) * S_uv.
        let shift = one_e.dipole_origin_bohr[c] - origin[c];
        let elec = trace_sym_prod(p_total, &one_e.dipole_r[c]) + shift * n_elec_tr;
        dip_au[c] = nuc - elec;
    }
    let dip_d = [
        dip_au[0] * AU_TO_DEBYE,
        dip_au[1] * AU_TO_DEBYE,
        dip_au[2] * AU_TO_DEBYE,
    ];
    let dip_norm = (dip_d[0] * dip_d[0] + dip_d[1] * dip_d[1] + dip_d[2] * dip_d[2]).sqrt();

    // Mulliken atomic charges: q_A = Z_A - sum_{u in A} (P S)_{uu}.
    let mut mulliken: Vec<f64> = atoms.iter().map(|&(z, _)| f64::from(z)).collect();
    // Löwdin atomic charges: q_A = Z_A - sum_{u in A} (S^{1/2} P S^{1/2})_{uu}.
    let sh_p = mat_mul(&orth.s_half, p_total, n, n, n);
    let mut lowdin: Vec<f64> = atoms.iter().map(|&(z, _)| f64::from(z)).collect();

    for sh in &basis.shells {
        let a_idx = sh.atom_index;
        let nf = sh.shell.n_functions();
        for m in 0..nf {
            let u = sh.ao_offset + m;
            let mut ps_uu = 0.0_f64;
            let mut low_uu = 0.0_f64;
            for v in 0..n {
                ps_uu += p_total[u * n + v] * one_e.overlap[v * n + u];
                low_uu += sh_p[u * n + v] * orth.s_half[v * n + u];
            }
            mulliken[a_idx] -= ps_uu;
            lowdin[a_idx] -= low_uu;
        }
    }
    (dip_au, dip_d, dip_norm, mulliken, lowdin)
}

/// Exact UHF `<S^2> = S_z(S_z + 1) + N_beta - sum_{i<Na, j<Nb} |(C_a^T S C_b)_{ij}|^2`.
/// Always includes the AO overlap matrix `S`!
pub(crate) fn compute_uhf_s_squared(
    c_alpha: &[f64],
    c_beta: &[f64],
    s: &[f64],
    n_ao: usize,
    n_mo: usize,
    n_alpha: usize,
    n_beta: usize,
) -> (f64, f64) {
    let sz = 0.5 * ((n_alpha as f64) - (n_beta as f64));
    let exact = sz * (sz + 1.0);
    if n_alpha == 0 || n_beta == 0 {
        return (exact, exact);
    }
    // Extract occupied slices C_{a,occ} (n_ao x n_alpha), C_{b,occ} (n_ao x n_beta).
    let mut ca = vec![0.0_f64; n_ao * n_alpha];
    let mut cb = vec![0.0_f64; n_ao * n_beta];
    for r in 0..n_ao {
        ca[r * n_alpha..(r + 1) * n_alpha].copy_from_slice(&c_alpha[r * n_mo..r * n_mo + n_alpha]);
        cb[r * n_beta..(r + 1) * n_beta].copy_from_slice(&c_beta[r * n_mo..r * n_mo + n_beta]);
    }
    let s_cb = mat_mul(s, &cb, n_ao, n_ao, n_beta);
    let mo_ovlp = mat_t_mul(&ca, &s_cb, n_ao, n_alpha, n_beta);
    let ovlp_sq: f64 = mo_ovlp.iter().map(|&v| v * v).sum();
    let s2 = exact + (n_beta as f64) - ovlp_sq;
    (s2, exact)
}

/// Run RHF or UHF SCF end-to-end by computing 1e integrals and selecting in-core vs direct 2e ERIs.
pub fn run_scf(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    cfg: &ScfConfig,
) -> Result<ScfResult, ScfError> {
    let _ = validate_system_and_config(atoms, basis, cfg)?;
    let one_e = compute_1e_integrals(basis, atoms, cfg.dipole_origin_bohr)?;
    let eri = EriEngine::build(basis, cfg.eri_config)?;
    run_scf_with_integrals(basis, atoms, &one_e, &eri, cfg)
}

/// Run RHF or UHF SCF reusing precomputed 1-electron integrals and `EriEngine`.
pub fn run_scf_with_integrals(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    cfg: &ScfConfig,
) -> Result<ScfResult, ScfError> {
    let (n_elec, n_alpha, n_beta) = validate_system_and_config(atoms, basis, cfg)?;
    let n_ao = basis.n_ao;
    let n2 = n_ao * n_ao;
    if one_e.n_ao != n_ao
        || one_e.overlap.len() != n2
        || one_e.kinetic.len() != n2
        || one_e.nuclear.len() != n2
        || one_e.core_h.len() != n2
        || one_e.dipole_r.iter().any(|d| d.len() != n2)
    {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("one_e integral dimensions do not match basis.n_ao={n_ao}"),
            "Compute 1e integrals with the matching MolecularBasis.",
        ));
    }
    let orth = build_orthogonalizer(&one_e.overlap, n_ao, cfg.lindep_thresh)?;
    let n_mo = orth.n_mo;
    if n_alpha > n_mo || n_beta > n_mo {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "basis provides only n_mo={n_mo} linearly independent orbitals for n_alpha={n_alpha}, n_beta={n_beta}"
            ),
            "Use a larger basis set or verify molecular charge/linear-dependency cutoff.",
        ));
    }

    let mut warnings = Vec::new();
    if orth.n_dropped > 0 {
        warnings.push(format!(
            "dropped {} near-linear-dependent overlap mode(s) below lindep_thresh={:.2e} (min_eig={:.2e})",
            orth.n_dropped, cfg.lindep_thresh, orth.min_eig
        ));
    }

    match cfg.method {
        ScfMethod::Rhf => solve_rhf(basis, atoms, one_e, eri, &orth, n_elec, n_alpha, cfg, warnings),
        ScfMethod::Uhf => {
            solve_uhf(basis, atoms, one_e, eri, &orth, n_elec, n_alpha, n_beta, cfg, warnings)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_rhf(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    orth: &Orthogonalizer,
    n_elec: usize,
    n_occ: usize,
    cfg: &ScfConfig,
    mut warnings: Vec<String>,
) -> Result<ScfResult, ScfError> {
    let n = basis.n_ao;
    let m = orth.n_mo;
    let f0 = build_sad_fock_guess(basis, atoms, one_e, eri, cfg.n_threads)?;
    let h_guess = perturbed_initial_hcore(&f0, basis, orth, n_occ, false)?;
    let (_, mut c) = solve_fock(&h_guess, orth)?;
    let mut p_spin = build_spin_density(&c, n, m, n_occ);
    let mut p_tot: Vec<f64> = p_spin.iter().map(|&v| 2.0 * v).collect();

    let mut diis = DiisBuffer::new(cfg.diis_space);
    let mut prev_e = f64::NAN;
    let mut last_de = f64::INFINITY;
    let mut last_rms = f64::INFINITY;
    let mut recovery_steps_left = 0usize;
    let mut used_recovery = false;
    let mut was_damped = false;

    for iter in 1..=cfg.max_iter {
        let (j_mat, k_mat) = eri.build_jk_symmetric(&p_tot, cfg.n_threads)?;
        let mut f = vec![0.0_f64; n * n];
        for idx in 0..n * n {
            f[idx] = one_e.core_h[idx] + j_mat[idx] - 0.5 * k_mat[idx];
        }
        symmetrize(&mut f, n);

        let e_1e = trace_sym_prod(&p_tot, &one_e.core_h);
        let e_j = 0.5 * trace_sym_prod(&p_tot, &j_mat);
        let e_k = -0.25 * trace_sym_prod(&p_tot, &k_mat);
        let e_elec = e_1e + e_j + e_k;
        let e_tot = e_elec + one_e.nuclear_repulsion_eh;

        let err_vec = diis_error_vec(&f, &p_spin, &one_e.overlap, orth);
        let rms = (dot(&err_vec, &err_vec) / ((m * m) as f64)).sqrt();
        let de = if prev_e.is_finite() {
            (e_tot - prev_e).abs()
        } else {
            f64::INFINITY
        };
        last_de = de;
        last_rms = rms;

        if iter > 1 && !was_damped && de < cfg.conv_energy_eh && rms < cfg.conv_diis_rms {
            // Canonicalize preserving the converged occupied subspace (handles degenerate / level-shifted states).
            let (eps_fin, c_fin) = if cfg.level_shift_eh > 0.0 {
                let f_can = apply_level_shift(&f, &p_spin, &one_e.overlap, n, cfg.level_shift_eh);
                let (mut e_s, c_s) = solve_fock(&f_can, orth)?;
                for ev in e_s.iter_mut().skip(n_occ) {
                    *ev -= cfg.level_shift_eh;
                }
                (e_s, c_s)
            } else {
                solve_fock(&f, orth)?
            };
            let e_kin = trace_sym_prod(&p_tot, &one_e.kinetic);
            let e_ne = trace_sym_prod(&p_tot, &one_e.nuclear);
            let v_tot = e_ne + e_j + e_k + one_e.nuclear_repulsion_eh;
            let virial = (e_kin.abs() > 0.0).then_some(-v_tot / e_kin);
            let (dip_au, dip_debye, dip_norm, mulliken, lowdin) = compute_dipole_and_charges(
                atoms,
                basis,
                one_e,
                orth,
                &p_tot,
                cfg.dipole_origin_bohr,
            );
            let homo = (n_occ > 0).then(|| eps_fin[n_occ - 1]);
            let lumo = (n_occ < m).then(|| eps_fin[n_occ]);
            return Ok(ScfResult {
                epistemic: EpistemicColor::Estimated,
                provenance: PROVENANCE_TAG,
                admitted: false,
                writes_to_chemdb: false,
                method: ScfMethod::Rhf,
                converged: true,
                iterations: iter,
                n_ao: n,
                n_mo: m,
                n_dropped_linear_dep: orth.n_dropped,
                min_overlap_eigenvalue: orth.min_eig,
                n_electrons: n_elec,
                n_alpha: n_occ,
                n_beta: n_occ,
                charge: cfg.charge,
                spin_2s: 0,
                total_energy_eh: e_tot,
                electronic_energy_eh: e_elec,
                e_1e_eh: e_1e,
                e_kin_eh: e_kin,
                e_nuc_elec_eh: e_ne,
                e_j_eh: e_j,
                e_k_eh: e_k,
                nuclear_repulsion_eh: one_e.nuclear_repulsion_eh,
                virial_ratio: virial,
                final_delta_e_eh: de,
                final_diis_rms: rms,
                dipole_au: dip_au,
                dipole_debye: dip_debye,
                dipole_norm_debye: dip_norm,
                mulliken_charges: mulliken,
                lowdin_charges: lowdin,
                s_squared: 0.0,
                s_squared_exact: 0.0,
                multiplicity_eff: 1.0,
                spin_contaminated: false,
                eps_alpha: eps_fin.clone(),
                eps_beta: eps_fin,
                c_alpha: c_fin.clone(),
                c_beta: c_fin,
                p_alpha: p_spin.clone(),
                p_beta: p_spin,
                p_total: p_tot,
                homo_alpha_eh: homo,
                lumo_alpha_eh: lumo,
                homo_beta_eh: homo,
                lumo_beta_eh: lumo,
                warnings,
            });
        }

        // Trigger damped + level-shifted recovery window once if DIIS stalls.
        if !used_recovery && cfg.max_iter >= 40 && iter == 30 && rms > 1.0e-4 {
            used_recovery = true;
            recovery_steps_left = 15;
            diis.clear();
            warnings.push(
                "triggered 15-step damped level-shift (0.35 Ha) recovery after DIIS stall"
                    .to_string(),
            );
        }

        let (f_eff, do_damp) = if recovery_steps_left > 0 {
            recovery_steps_left -= 1;
            if recovery_steps_left == 0 {
                diis.clear();
            }
            (apply_level_shift(&f, &p_spin, &one_e.overlap, n, 0.35), true)
        } else if cfg.diis_space > 0 && iter >= 2 && rms < 10.0 {
            diis.push(f.clone(), err_vec);
            if let Some(f_ext) = diis.extrapolate() {
                let sigma = if iter <= 8 && rms > 1.0e-2 {
                    cfg.level_shift_eh
                } else {
                    0.0
                };
                (apply_level_shift(&f_ext, &p_spin, &one_e.overlap, n, sigma), false)
            } else {
                (apply_level_shift(&f, &p_spin, &one_e.overlap, n, cfg.level_shift_eh), true)
            }
        } else {
            if cfg.diis_space > 0 {
                diis.push(f.clone(), err_vec);
            }
            let sigma = if iter <= 6 { cfg.level_shift_eh } else { 0.0 };
            (apply_level_shift(&f, &p_spin, &one_e.overlap, n, sigma), iter > 1 && cfg.diis_space == 0)
        };

        // Allow damped SCF (diis_space == 0 or 1) to take one clean undamped verification step once converged.
        let verify_undamped = iter > 1 && de < cfg.conv_energy_eh && rms < cfg.conv_diis_rms;
        let do_damp = do_damp && !verify_undamped;

        let (_, c_next) = solve_fock(&f_eff, orth)?;
        c = c_next;
        let p_diag = build_spin_density(&c, n, m, n_occ);
        if do_damp && cfg.damping > 0.0 {
            let a = cfg.damping;
            for idx in 0..n * n {
                p_spin[idx] = (1.0 - a) * p_diag[idx] + a * p_spin[idx];
            }
            was_damped = true;
        } else {
            p_spin = p_diag;
            was_damped = false;
        }
        for idx in 0..n * n {
            p_tot[idx] = 2.0 * p_spin[idx];
        }
        prev_e = e_tot;
    }

    Err(ScfError::new(
        "FCHEM-RUNG-BUDGET",
        format!(
            "RHF SCF did not converge in {} iteration(s) (last |dE|={last_de:.3e} Ha, diis_rms={last_rms:.3e})",
            cfg.max_iter
        ),
        "Increase max_iter, enable virtual level shifting (level_shift_eh=0.3), or check geometry/spin state.",
    ))
}

#[allow(clippy::too_many_arguments)]
fn solve_uhf(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    orth: &Orthogonalizer,
    n_elec: usize,
    n_alpha: usize,
    n_beta: usize,
    cfg: &ScfConfig,
    mut warnings: Vec<String>,
) -> Result<ScfResult, ScfError> {
    let n = basis.n_ao;
    let m = orth.n_mo;
    let is_open = n_alpha != n_beta;
    let f0 = build_sad_fock_guess(basis, atoms, one_e, eri, cfg.n_threads)?;
    let ha_guess = perturbed_initial_hcore(&f0, basis, orth, n_alpha, false)?;
    let hb_guess = if is_open {
        perturbed_initial_hcore(&f0, basis, orth, n_beta, true)?
    } else {
        ha_guess.clone()
    };
    let (_, mut ca) = solve_fock(&ha_guess, orth)?;
    let (_, mut cb) = solve_fock(&hb_guess, orth)?;

    if cfg.break_spin_symmetry {
        mix_homo_lumo(&mut ca, n, m, n_alpha, cfg.break_spin_angle_rad);
        mix_homo_lumo(&mut cb, n, m, n_beta, -cfg.break_spin_angle_rad);
    }

    let mut pa = build_spin_density(&ca, n, m, n_alpha);
    let mut pb = build_spin_density(&cb, n, m, n_beta);
    let mut p_tot = vec![0.0_f64; n * n];
    for idx in 0..n * n {
        p_tot[idx] = pa[idx] + pb[idx];
    }

    // Default mild early virtual shift for isolated open-shell degenerate atoms (e.g. C/O/F/Cl).
    let early_shift = if cfg.level_shift_eh > 0.0 {
        cfg.level_shift_eh
    } else if atoms.len() == 1 && is_open {
        0.25
    } else {
        0.0
    };

    let mut diis = DiisBuffer::new(cfg.diis_space);
    let mut prev_e = f64::NAN;
    let mut last_de = f64::INFINITY;
    let mut last_rms = f64::INFINITY;
    let mut recovery_steps_left = 0usize;
    let mut used_recovery = false;
    let mut was_damped = false;
    let n2 = n * n;

    for iter in 1..=cfg.max_iter {
        let (ja, ka) = eri.build_jk_symmetric(&pa, cfg.n_threads)?;
        let (jb, kb) = if n_beta == 0 {
            (vec![0.0_f64; n2], vec![0.0_f64; n2])
        } else {
            eri.build_jk_symmetric(&pb, cfg.n_threads)?
        };
        let mut j_tot = vec![0.0_f64; n2];
        let mut fa = vec![0.0_f64; n2];
        let mut fb = vec![0.0_f64; n2];
        for idx in 0..n2 {
            let jt = ja[idx] + jb[idx];
            j_tot[idx] = jt;
            fa[idx] = one_e.core_h[idx] + jt - ka[idx];
            fb[idx] = one_e.core_h[idx] + jt - kb[idx];
        }
        symmetrize(&mut fa, n);
        symmetrize(&mut fb, n);

        let e_1e = trace_sym_prod(&p_tot, &one_e.core_h);
        let e_j = 0.5 * trace_sym_prod(&p_tot, &j_tot);
        let e_k = -0.5 * (trace_sym_prod(&pa, &ka) + trace_sym_prod(&pb, &kb));
        let e_elec = e_1e + e_j + e_k;
        let e_tot = e_elec + one_e.nuclear_repulsion_eh;

        let ea = diis_error_vec(&fa, &pa, &one_e.overlap, orth);
        let eb = if n_beta == 0 {
            vec![0.0_f64; m * m]
        } else {
            diis_error_vec(&fb, &pb, &one_e.overlap, orth)
        };
        let denom_cnt = if n_beta == 0 {
            (m * m) as f64
        } else {
            (2 * m * m) as f64
        };
        let rms = ((dot(&ea, &ea) + dot(&eb, &eb)) / denom_cnt).sqrt();
        let de = if prev_e.is_finite() {
            (e_tot - prev_e).abs()
        } else {
            f64::INFINITY
        };
        last_de = de;
        last_rms = rms;

        if iter > 1 && !was_damped && de < cfg.conv_energy_eh && rms < cfg.conv_diis_rms {
            let (eps_a, ca_fin) = if early_shift > 0.0 {
                let f_can = apply_level_shift(&fa, &pa, &one_e.overlap, n, early_shift);
                let (mut e_s, c_s) = solve_fock(&f_can, orth)?;
                for ev in e_s.iter_mut().skip(n_alpha) {
                    *ev -= early_shift;
                }
                (e_s, c_s)
            } else {
                solve_fock(&fa, orth)?
            };
            let (eps_b, cb_fin) = if early_shift > 0.0 && n_beta > 0 {
                let f_can = apply_level_shift(&fb, &pb, &one_e.overlap, n, early_shift);
                let (mut e_s, c_s) = solve_fock(&f_can, orth)?;
                for ev in e_s.iter_mut().skip(n_beta) {
                    *ev -= early_shift;
                }
                (e_s, c_s)
            } else {
                solve_fock(&fb, orth)?
            };
            let (s2, s2_exact) =
                compute_uhf_s_squared(&ca_fin, &cb_fin, &one_e.overlap, n, m, n_alpha, n_beta);
            let mult_eff = (1.0 + 4.0 * s2.max(0.0)).sqrt();
            let spin_contam = (s2 - s2_exact).abs() > SPIN_CONTAMINATION_WARN_THRESH;
            if spin_contam {
                warnings.push(format!(
                    "strong UHF spin contamination: <S^2>={s2:.6} vs exact S(S+1)={s2_exact:.6} (delta={:.6} > {SPIN_CONTAMINATION_WARN_THRESH})",
                    (s2 - s2_exact).abs()
                ));
            }
            let e_kin = trace_sym_prod(&p_tot, &one_e.kinetic);
            let e_ne = trace_sym_prod(&p_tot, &one_e.nuclear);
            let v_tot = e_ne + e_j + e_k + one_e.nuclear_repulsion_eh;
            let virial = (e_kin.abs() > 0.0).then_some(-v_tot / e_kin);
            let (dip_au, dip_debye, dip_norm, mulliken, lowdin) = compute_dipole_and_charges(
                atoms,
                basis,
                one_e,
                orth,
                &p_tot,
                cfg.dipole_origin_bohr,
            );
            return Ok(ScfResult {
                epistemic: EpistemicColor::Estimated,
                provenance: PROVENANCE_TAG,
                admitted: false,
                writes_to_chemdb: false,
                method: ScfMethod::Uhf,
                converged: true,
                iterations: iter,
                n_ao: n,
                n_mo: m,
                n_dropped_linear_dep: orth.n_dropped,
                min_overlap_eigenvalue: orth.min_eig,
                n_electrons: n_elec,
                n_alpha,
                n_beta,
                charge: cfg.charge,
                spin_2s: cfg.spin_2s,
                total_energy_eh: e_tot,
                electronic_energy_eh: e_elec,
                e_1e_eh: e_1e,
                e_kin_eh: e_kin,
                e_nuc_elec_eh: e_ne,
                e_j_eh: e_j,
                e_k_eh: e_k,
                nuclear_repulsion_eh: one_e.nuclear_repulsion_eh,
                virial_ratio: virial,
                final_delta_e_eh: de,
                final_diis_rms: rms,
                dipole_au: dip_au,
                dipole_debye: dip_debye,
                dipole_norm_debye: dip_norm,
                mulliken_charges: mulliken,
                lowdin_charges: lowdin,
                s_squared: s2,
                s_squared_exact: s2_exact,
                multiplicity_eff: mult_eff,
                spin_contaminated: spin_contam,
                homo_alpha_eh: (n_alpha > 0).then(|| eps_a[n_alpha - 1]),
                lumo_alpha_eh: (n_alpha < m).then(|| eps_a[n_alpha]),
                homo_beta_eh: (n_beta > 0).then(|| eps_b[n_beta - 1]),
                lumo_beta_eh: (n_beta < m).then(|| eps_b[n_beta]),
                eps_alpha: eps_a,
                eps_beta: eps_b,
                c_alpha: ca_fin,
                c_beta: cb_fin,
                p_alpha: pa,
                p_beta: pb,
                p_total: p_tot,
                warnings,
            });
        }

        if !used_recovery && cfg.max_iter >= 40 && iter == 30 && rms > 1.0e-4 {
            used_recovery = true;
            recovery_steps_left = 18;
            diis.clear();
            warnings.push(
                "triggered 18-step damped level-shift (0.35 Ha) UHF recovery after DIIS stall"
                    .to_string(),
            );
        }

        let mut f_pack = Vec::with_capacity(2 * n2);
        f_pack.extend_from_slice(&fa);
        f_pack.extend_from_slice(&fb);
        let mut e_pack = Vec::with_capacity(ea.len() + eb.len());
        e_pack.extend_from_slice(&ea);
        e_pack.extend_from_slice(&eb);

        let (fa_eff, fb_eff, do_damp) = if recovery_steps_left > 0 {
            recovery_steps_left -= 1;
            if recovery_steps_left == 0 {
                diis.clear();
            }
            (
                apply_level_shift(&fa, &pa, &one_e.overlap, n, 0.35),
                apply_level_shift(&fb, &pb, &one_e.overlap, n, 0.35),
                true,
            )
        } else if cfg.diis_space > 0 && iter >= 2 && rms < 10.0 {
            diis.push(f_pack, e_pack);
            if let Some(f_ext) = diis.extrapolate() {
                let sigma = if iter <= 6 && rms > 1.0e-2 {
                    early_shift
                } else {
                    0.0
                };
                (
                    apply_level_shift(&f_ext[..n2], &pa, &one_e.overlap, n, sigma),
                    apply_level_shift(&f_ext[n2..], &pb, &one_e.overlap, n, sigma),
                    false,
                )
            } else {
                (
                    apply_level_shift(&fa, &pa, &one_e.overlap, n, early_shift),
                    apply_level_shift(&fb, &pb, &one_e.overlap, n, early_shift),
                    true,
                )
            }
        } else {
            if cfg.diis_space > 0 {
                diis.push(f_pack, e_pack);
            }
            let sigma = if iter <= 6 { early_shift } else { 0.0 };
            (
                apply_level_shift(&fa, &pa, &one_e.overlap, n, sigma),
                apply_level_shift(&fb, &pb, &one_e.overlap, n, sigma),
                iter > 1 && cfg.diis_space == 0,
            )
        };

        // Allow damped UHF (diis_space == 0 or 1) to take one clean undamped verification step once converged.
        let verify_undamped = iter > 1 && de < cfg.conv_energy_eh && rms < cfg.conv_diis_rms;
        let do_damp = do_damp && !verify_undamped;

        let (_, ca_next) = solve_fock(&fa_eff, orth)?;
        let (_, cb_next) = solve_fock(&fb_eff, orth)?;
        ca = ca_next;
        cb = cb_next;
        let pa_diag = build_spin_density(&ca, n, m, n_alpha);
        let pb_diag = build_spin_density(&cb, n, m, n_beta);
        if do_damp && cfg.damping > 0.0 {
            let a = cfg.damping;
            for idx in 0..n2 {
                pa[idx] = (1.0 - a) * pa_diag[idx] + a * pa[idx];
                pb[idx] = (1.0 - a) * pb_diag[idx] + a * pb[idx];
            }
            was_damped = true;
        } else {
            pa = pa_diag;
            pb = pb_diag;
            was_damped = false;
        }
        for idx in 0..n2 {
            p_tot[idx] = pa[idx] + pb[idx];
        }
        prev_e = e_tot;
    }

    Err(ScfError::new(
        "FCHEM-RUNG-BUDGET",
        format!(
            "UHF SCF did not converge in {} iteration(s) (last |dE|={last_de:.3e} Ha, diis_rms={last_rms:.3e})",
            cfg.max_iter
        ),
        "Increase max_iter, raise virtual level shifting (level_shift_eh=0.35), or check multiplicity/geometry.",
    ))
}
