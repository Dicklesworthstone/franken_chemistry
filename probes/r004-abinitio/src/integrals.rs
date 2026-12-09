//! Clean-room pure-Rust McMurchie–Davidson 1-electron and 2-electron Gaussian
//! molecular integral engine (`FW-54.04`, `NONGOAL-04`, `ADR-125`).
//!
//! Computes:
//! - Nuclear repulsion energy `V_nn = sum_{A < B} Z_A Z_B / |R_A - R_B|` [E_h]
//! - 1-electron symmetric matrices (`N_ao x N_ao`, row-major):
//!   - Overlap `S_uv = <u | v>` (unit diagonal `S_uu == 1.0`)
//!   - Kinetic `T_uv = <u | -0.5 nabla^2 | v>`
//!   - Nuclear attraction `V_uv = -sum_A Z_A <u | 1 / |r - R_A| | v>`
//!   - Core Hamiltonian `H_core = T + V`
//!   - Electric dipole integrals `r_x, r_y, r_z` (`<u | r_a - O_a | v>`, positive `+r` sign matching PySCF `int1e_r`)
//! - 2-electron 4-center Coulomb repulsion integrals `(u v | l s)` in chemist's notation:
//!   - Exact 8-fold permutational symmetry
//!   - Precomputed significant shell-pair tables (`exp(-mu |AB|^2) >= pair_exp_tol`)
//!   - Sparse AO-pair Hermite expansion tables with spherical `6d -> 5d` pre-contraction
//!   - Cauchy–Schwarz upper-bound screening `Q_shell[ab] * Q_shell[cd] < schwarz_tol`
//!   - Automatic switch between compressed in-core storage (`N_ao <= incore_max_ao`, default `120`)
//!     and integral-direct evaluation (`N_ao > incore_max_ao`) to respect RULE 1.1 (`<= 16 GiB` RSS)
//!   - Deterministic fixed-bucket `std::thread::scope` parallel `J` / `K` Fock matrix builder
//!     yielding **bitwise identical** output for `1` thread vs `2..=8` threads!
//!
//! References:
//! - L. E. McMurchie & E. R. Davidson, *J. Comput. Phys.* **26**, 218–231 (1978).
//! - T. Helgaker, P. Jørgensen & J. Olsen, *Molecular Electronic-Structure Theory*, Ch. 9 (2000).
//!
//! Headroom: Hermite expansion tables support **`i, j <= 5`** (`MAX_HERMITE_L = 5`, covering
//! `d` shells `l=2`, `f` shells `l=3`, kinetic 2nd derivatives `l+2=4`, and kinetic 1st nuclear
//! gradients `l+3=5`), and Coulomb auxiliary integrals `R_{tuv}^n` support **`L_tot <= 9`**
//! (covering `(fd|dd)` 1st nuclear derivatives of `(dd|dd)`!).

use core::f64::consts::PI;
use core::fmt;
use std::thread;

use crate::AngularConvention;
use crate::basis::{AtomShell, MolecularBasis, cart_powers, cart_to_sph_d};
use crate::boys::boys_array;

/// Maximum 1-D Cartesian exponent supported in [`hermite_e_1d`] (`i, j <= 5`).
/// Covers `s, p, d, f` shells, `d`-shell kinetic 2nd derivatives (`2 + 2 = 4`),
/// and `d`-shell kinetic 1st nuclear gradients (`2 + 3 = 5`).
pub const MAX_HERMITE_L: usize = 5;

/// Maximum total Hermite index `t + u + v` supported in [`hermite_coulomb_r0`] (`<= 9`).
/// Covers `(dd|dd)` (`L_tot = 8`) and its 1st nuclear derivative `(fd|dd)` (`L_tot = 9`).
pub const MAX_COULOMB_L: usize = 9;

/// Default maximum `N_ao` for compressed 8-fold in-core ERI storage (`N_ao = 120` => ~201 MiB).
/// Molecules with `N_ao > incore_max_ao` automatically select [`EriEngine::Direct`].
pub const DEFAULT_INCORE_MAX_AO: usize = 120;

/// Default primitive shell-pair radial overlap cutoff `exp(-mu |AB|^2)`.
/// Kept at `1e-16` (tighter than `1e-14`) so diffuse anion tails (`F-/6-31+G*`) retain `< 1e-13` parity.
pub const DEFAULT_PAIR_EXP_TOL: f64 = 1e-16;

/// Default Schwarz quartet screening threshold `Q_ab * Q_cd`.
/// Kept at `1e-14` so truncated ERIs never shift Fock/integral entries beyond `1e-13`.
pub const DEFAULT_SCHWARZ_TOL: f64 = 1e-14;

/// Maximum parallel worker threads admitted under RULE 1.1 (`<= 8` cores).
pub const MAX_THREADS: usize = 8;

/// Failure returned by the integral engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegralError {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

impl fmt::Display for IntegralError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for IntegralError {}

fn err_integral(code: &'static str, message: impl Into<String>, remediation: &'static str) -> IntegralError {
    IntegralError {
        code,
        message: message.into(),
        remediation,
    }
}

/// Canonical symmetric triangular pair index for unordered `(i, j)`:
/// `pair_idx(i, j) == pair_idx(j, i) = max(i,j)*(max(i,j)+1)/2 + min(i,j)`.
#[inline]
#[must_use]
pub const fn pair_index(i: usize, j: usize) -> usize {
    let (hi, lo) = if i >= j { (i, j) } else { (j, i) };
    hi * (hi + 1) / 2 + lo
}

/// Number of unique unordered pairs for `n` functions: `n * (n + 1) / 2`.
#[inline]
#[must_use]
pub const fn n_unique_pairs(n: usize) -> usize {
    n * (n + 1) / 2
}

/// Canonical 8-fold symmetric ERI index for chemist's `(i j | k l)`.
#[inline]
#[must_use]
pub const fn eri_index_8fold(i: usize, j: usize, k: usize, l: usize) -> usize {
    pair_index(pair_index(i, j), pair_index(k, l))
}

/// Total number of unique 8-fold ERIs for `n_ao` basis functions.
#[inline]
#[must_use]
pub const fn n_unique_eri_8fold(n_ao: usize) -> usize {
    let np = n_unique_pairs(n_ao);
    np * (np + 1) / 2
}

/// Flat 1-D McMurchie–Davidson Hermite expansion table `E_t^{i, j}(a, b, Q_x)`
/// for `0 <= i <= max_i`, `0 <= j <= max_j`, `0 <= t <= i + j` (`max_i, max_j <= MAX_HERMITE_L`).
///
/// Satisfies `(x - A_x)^i (x - B_x)^j exp(-a (x - A_x)^2 - b (x - B_x)^2)
///            = sum_{t=0}^{i+j} E_t^{i, j} (d/dP_x)^t exp(-p (x - P_x)^2)`
/// where `p = a + b`, `P_x = (a A_x + b B_x) / p`, `Q_x = A_x - B_x`.
#[derive(Clone, Debug)]
pub struct HermiteE1d {
    data: [[[f64; 2 * MAX_HERMITE_L + 1]; MAX_HERMITE_L + 1]; MAX_HERMITE_L + 1],
}

impl HermiteE1d {
    /// Compute all `E_t^{i, j}` up to `max_i, max_j` (`<= MAX_HERMITE_L`).
    #[must_use]
    pub fn compute(max_i: usize, max_j: usize, alpha: f64, beta: f64, q_ab: f64) -> Self {
        debug_assert!(max_i <= MAX_HERMITE_L && max_j <= MAX_HERMITE_L);
        let p = alpha + beta;
        let inv_2p = 0.5 / p;
        let mu = (alpha * beta) / p;
        let pa = -(beta / p) * q_ab;
        let pb = (alpha / p) * q_ab;

        let mut data = [[[0.0_f64; 2 * MAX_HERMITE_L + 1]; MAX_HERMITE_L + 1]; MAX_HERMITE_L + 1];
        data[0][0][0] = (-mu * q_ab * q_ab).exp();

        // Increment i along j = 0.
        for i in 0..max_i {
            for t in 0..=(i + 1) {
                let mut val = pa * data[i][0][t];
                if t > 0 {
                    val += inv_2p * data[i][0][t - 1];
                }
                if t < i {
                    val += (t + 1) as f64 * data[i][0][t + 1];
                }
                data[i + 1][0][t] = val;
            }
        }
        // Increment j for every i in 0..=max_i.
        for (i, row) in data.iter_mut().enumerate().take(max_i + 1) {
            for j in 0..max_j {
                let ij = i + j;
                for t in 0..=(ij + 1) {
                    let mut val = pb * row[j][t];
                    if t > 0 {
                        val += inv_2p * row[j][t - 1];
                    }
                    if t < ij {
                        val += (t + 1) as f64 * row[j][t + 1];
                    }
                    row[j + 1][t] = val;
                }
            }
        }
        Self { data }
    }

    #[inline]
    #[must_use]
    pub fn get(&self, i: usize, j: usize, t: usize) -> f64 {
        self.data[i][j][t]
    }
}

/// Evaluate single scalar McMurchie–Davidson coefficient `E_t^{i, j}(alpha, beta, q_ab)`.
///
/// # Errors
/// Returns `FCHEM-NUM-INVALID` if `i > MAX_HERMITE_L`, `j > MAX_HERMITE_L`, or exponents are invalid.
pub fn hermite_e_1d(i: usize, j: usize, t: usize, alpha: f64, beta: f64, q_ab: f64) -> Result<f64, IntegralError> {
    if i > MAX_HERMITE_L || j > MAX_HERMITE_L {
        return Err(err_integral(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("Hermite E index ({i}, {j}) exceeds MAX_HERMITE_L={MAX_HERMITE_L}"),
            "Restrict shell angular momentum to s, p, d, f (with kinetic gradient headroom <= 5).",
        ));
    }
    if !alpha.is_finite() || !beta.is_finite() || alpha <= 0.0 || beta <= 0.0 || !q_ab.is_finite() {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            format!("invalid Hermite parameters alpha={alpha}, beta={beta}, q_ab={q_ab}"),
            "Supply finite strictly positive exponents and finite displacement.",
        ));
    }
    if t > i + j {
        return Ok(0.0);
    }
    Ok(HermiteE1d::compute(i, j, alpha, beta, q_ab).get(i, j, t))
}

/// Stack-allocated Hermite Coulomb auxiliary tensor `R_{t, u, v}^0(p, pc)` for all
/// `t + u + v <= l_tot` (`l_tot <= MAX_COULOMB_L = 9`), seeded by exact [`boys_array`].
///
/// Stored at flat index `(t * stride + u) * stride + v` where `stride = l_tot + 1`.
#[inline]
pub fn hermite_coulomb_r0(
    l_tot: usize,
    p: f64,
    pc: [f64; 3],
    out: &mut [f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)],
) -> Result<(), IntegralError> {
    if l_tot > MAX_COULOMB_L {
        return Err(err_integral(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("Coulomb auxiliary order l_tot={l_tot} exceeds MAX_COULOMB_L={MAX_COULOMB_L}"),
            "Restrict quartet total angular momentum + derivative order to <= 9.",
        ));
    }
    if !p.is_finite() || p <= 0.0 {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            format!("Coulomb auxiliary exponent p={p} must be finite and positive"),
            "Verify Gaussian primitive exponents are strictly positive and finite.",
        ));
    }
    let dist2 = pc[0] * pc[0] + pc[1] * pc[1] + pc[2] * pc[2];
    let t_arg = p * dist2;
    let mut fm = [0.0_f64; MAX_COULOMB_L + 1];
    boys_array(l_tot, t_arg, &mut fm[..=l_tot]).map_err(|e| {
        err_integral(
            "FCHEM-NUM-INVALID",
            format!("Boys function evaluation failed at l_tot={l_tot}, T={t_arg}: {e}"),
            "Verify Gaussian exponents and nuclear coordinates are finite.",
        )
    })?;

    if l_tot == 0 {
        out[0] = fm[0];
        return Ok(());
    }

    let stride = l_tot + 1;
    let stride2 = stride * stride;
    let neg_2p = -2.0 * p;
    let mut scale_n = [1.0_f64; MAX_COULOMB_L + 1];
    for n in 1..=l_tot {
        scale_n[n] = scale_n[n - 1] * neg_2p;
    }

    let mut prev = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
    let mut cur = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
    prev[0] = scale_n[l_tot] * fm[l_tot];

    let (px, py, pz) = (pc[0], pc[1], pc[2]);
    for n in (0..l_tot).rev() {
        let max_sum = l_tot - n;
        cur[0] = scale_n[n] * fm[n];
        // t = 0, u = 0, v >= 1
        for v in 1..=max_sum {
            let mut val = pz * prev[v - 1];
            if v > 1 {
                val += (v - 1) as f64 * prev[v - 2];
            }
            cur[v] = val;
        }
        // t = 0, u >= 1
        for u in 1..=max_sum {
            let u_off = u * stride;
            let um1 = (u - 1) * stride;
            let um2 = if u > 1 { (u - 2) * stride } else { 0 };
            let uf = (u - 1) as f64;
            let vmax = max_sum - u;
            for v in 0..=vmax {
                let mut val = py * prev[um1 + v];
                if u > 1 {
                    val += uf * prev[um2 + v];
                }
                cur[u_off + v] = val;
            }
        }
        // t >= 1
        for t in 1..=max_sum {
            let t_off = t * stride2;
            let tm1 = (t - 1) * stride2;
            let tm2 = if t > 1 { (t - 2) * stride2 } else { 0 };
            let tf = (t - 1) as f64;
            let umax = max_sum - t;
            for u in 0..=umax {
                let u_off = u * stride;
                let vmax = umax - u;
                for v in 0..=vmax {
                    let uv = u_off + v;
                    let mut val = px * prev[tm1 + uv];
                    if t > 1 {
                        val += tf * prev[tm2 + uv];
                    }
                    cur[t_off + uv] = val;
                }
            }
        }
        core::mem::swap(&mut prev, &mut cur);
    }

    let copy_len = stride * stride * stride;
    out[..copy_len].copy_from_slice(&prev[..copy_len]);
    Ok(())
}

/// Nuclear-nuclear Coulomb repulsion energy `V_nn = sum_{A < B} Z_A Z_B / |R_A - R_B|` [E_h].
///
/// # Errors
/// Refuses overlapping nuclei (`|R_A - R_B| < 1e-10 Bohr`) or non-finite coordinates.
pub fn nuclear_repulsion_energy(atoms: &[(u8, [f64; 3])]) -> Result<f64, IntegralError> {
    let mut e_nn = 0.0_f64;
    for (i, &(zi, ri)) in atoms.iter().enumerate() {
        if ri.iter().any(|c| !c.is_finite()) {
            return Err(err_integral(
                "FCHEM-NUM-INVALID",
                format!("atom {i} has non-finite Bohr coordinate"),
                "Supply finite Bohr nuclear coordinates.",
            ));
        }
        for (j, &(zj, rj)) in atoms.iter().enumerate().skip(i + 1) {
            let dx = ri[0] - rj[0];
            let dy = ri[1] - rj[1];
            let dz = ri[2] - rj[2];
            let r = (dx * dx + dy * dy + dz * dz).sqrt();
            if !r.is_finite() || r < 1e-10 {
                return Err(err_integral(
                    "FCHEM-GEOM-BOUNDS-INCONSISTENT",
                    format!("coincident nuclei ({i}, {j}): distance = {r:.3e} Bohr"),
                    "Separate distinct nuclei by at least 1e-10 Bohr.",
                ));
            }
            e_nn += f64::from(zi) * f64::from(zj) / r;
        }
    }
    Ok(e_nn)
}

/// Validate that every shell in `basis` has angular momentum supported end-to-end across
/// 1e, 2e, DFT, and 1st-derivative nuclear gradients (`l <= 2`, covering `s, p, d` for both
/// `Cart` and `Sph` within `MAX_COULOMB_L = 9`).
pub(crate) fn validate_basis_shells(basis: &MolecularBasis) -> Result<(), IntegralError> {
    for (si, sh) in basis.shells.iter().enumerate() {
        let l = sh.shell.angular_momentum;
        if l > 2 {
            return Err(err_integral(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!(
                    "shell {si} has {:?} angular momentum l={l} > 2 (max d for full 1e/2e/gradient support within MAX_COULOMB_L={MAX_COULOMB_L})",
                    sh.shell.angular_convention
                ),
                "Use s, p, or d shells (STO-3G, 3-21G, 6-31G*, 6-31+G*, def2-SVP).",
            ));
        }
    }
    Ok(())
}

fn validate_eri_config(config: EriConfig) -> Result<(), IntegralError> {
    if !config.pair_exp_tol.is_finite() || config.pair_exp_tol < 0.0 {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            format!("invalid pair_exp_tol={}", config.pair_exp_tol),
            "Provide a finite non-negative pair_exp_tol.",
        ));
    }
    if !config.schwarz_tol.is_finite() || config.schwarz_tol < 0.0 {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            format!("invalid schwarz_tol={}", config.schwarz_tol),
            "Provide a finite non-negative schwarz_tol.",
        ));
    }
    if !config.hermite_coeff_tol.is_finite() || config.hermite_coeff_tol < 0.0 {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            format!("invalid hermite_coeff_tol={}", config.hermite_coeff_tol),
            "Provide a finite non-negative hermite_coeff_tol.",
        ));
    }
    Ok(())
}

/// Return AO-from-Cartesian transformation matrix rows for shell `sh`:
/// - `Cart` or `l <= 1`: identity `(n_cart x n_cart)`.
/// - `Sph` with `l == 2`: PySCF/`libcint` `5 x 6` solid-harmonic `cart_to_sph_d()`.
fn shell_cart_to_ao(sh: &AtomShell) -> Vec<Vec<f64>> {
    let l = sh.shell.angular_momentum;
    let nc = sh.shell.n_cart();
    if sh.shell.angular_convention == AngularConvention::Sph && l == 2 {
        cart_to_sph_d().into_iter().map(|r| r.to_vec()).collect()
    } else {
        let mut eye = vec![vec![0.0_f64; nc]; nc];
        for (i, row) in eye.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        eye
    }
}

/// Transform a `n_cart_a x n_cart_b` Cartesian matrix block to `n_ao_a x n_ao_b` in place.
fn transform_1e_block(
    cart: &[f64],
    nc_a: usize,
    nc_b: usize,
    ca: &[Vec<f64>],
    cb: &[Vec<f64>],
) -> Vec<f64> {
    let na = ca.len();
    let nb = cb.len();
    let mut tmp = vec![0.0_f64; na * nc_b];
    for ia in 0..na {
        for pa in 0..nc_a {
            let w = ca[ia][pa];
            if w == 0.0 {
                continue;
            }
            for pb in 0..nc_b {
                tmp[ia * nc_b + pb] += w * cart[pa * nc_b + pb];
            }
        }
    }
    let mut out = vec![0.0_f64; na * nb];
    for ia in 0..na {
        for ib in 0..nb {
            let mut sum = 0.0_f64;
            for pb in 0..nc_b {
                let w = cb[ib][pb];
                if w != 0.0 {
                    sum += tmp[ia * nc_b + pb] * w;
                }
            }
            out[ia * nb + ib] = sum;
        }
    }
    out
}

/// Complete symmetric 1-electron integral bundle (`N_ao x N_ao`, row-major).
#[derive(Clone, Debug)]
pub struct OneElectronIntegrals {
    pub n_ao: usize,
    pub dipole_origin_bohr: [f64; 3],
    pub nuclear_repulsion_eh: f64,
    /// Overlap matrix `S_uv = <u | v>`.
    pub overlap: Vec<f64>,
    /// Kinetic energy matrix `T_uv = <u | -0.5 nabla^2 | v>`.
    pub kinetic: Vec<f64>,
    /// Nuclear attraction matrix `V_uv = -sum_A Z_A <u | 1 / |r - R_A| | v>`.
    pub nuclear: Vec<f64>,
    /// Core Hamiltonian `H_core = T + V`.
    pub core_h: Vec<f64>,
    /// Electric dipole position matrices `<u | r_a - O_a | v>` (`[x, y, z]`, positive `+r` sign).
    pub dipole_r: [Vec<f64>; 3],
}

impl OneElectronIntegrals {
    #[inline]
    #[must_use]
    pub fn get(mat: &[f64], n_ao: usize, i: usize, j: usize) -> f64 {
        mat[i * n_ao + j]
    }
}

/// Compute all 1-electron integral matrices (`S, T, V, H_core, r_x, r_y, r_z`) and nuclear
/// repulsion energy `V_nn` for `basis` and `atoms` (`(Z, xyz_bohr)`).
///
/// # Errors
/// Returns [`IntegralError`] on unsupported angular momentum, non-finite coordinates, or
/// coincident nuclei.
pub fn compute_1e_integrals(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    dipole_origin_bohr: [f64; 3],
) -> Result<OneElectronIntegrals, IntegralError> {
    validate_basis_shells(basis)?;
    if dipole_origin_bohr.iter().any(|c| !c.is_finite()) {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            "non-finite dipole origin coordinate",
            "Supply finite Bohr coordinates for dipole_origin_bohr.",
        ));
    }
    let e_nn = nuclear_repulsion_energy(atoms)?;
    let n = basis.n_ao;
    let mut s_mat = vec![0.0_f64; n * n];
    let mut t_mat = vec![0.0_f64; n * n];
    let mut v_mat = vec![0.0_f64; n * n];
    let mut rx_mat = vec![0.0_f64; n * n];
    let mut ry_mat = vec![0.0_f64; n * n];
    let mut rz_mat = vec![0.0_f64; n * n];

    let n_sh = basis.shells.len();
    let powers: Vec<Vec<[usize; 3]>> = basis
        .shells
        .iter()
        .map(|s| cart_powers(s.shell.angular_momentum))
        .collect();
    let transforms: Vec<Vec<Vec<f64>>> = basis.shells.iter().map(shell_cart_to_ao).collect();
    let mut r_buf = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];

    for sa in 0..n_sh {
        let sha = &basis.shells[sa];
        let la = sha.shell.angular_momentum;
        let nc_a = powers[sa].len();
        let ra = sha.center_bohr;
        let off_a = sha.ao_offset;
        let na = sha.shell.n_functions();

        for sb in 0..=sa {
            let shb = &basis.shells[sb];
            let lb = shb.shell.angular_momentum;
            let nc_b = powers[sb].len();
            let rb = shb.center_bohr;
            let off_b = shb.ao_offset;
            let nb = shb.shell.n_functions();

            let q_ab = [ra[0] - rb[0], ra[1] - rb[1], ra[2] - rb[2]];
            let r_ab2 = q_ab[0] * q_ab[0] + q_ab[1] * q_ab[1] + q_ab[2] * q_ab[2];
            let l_sum = la + lb;
            let r_stride = l_sum + 1;
            let r_stride2 = r_stride * r_stride;

            let mut bs = vec![0.0_f64; nc_a * nc_b];
            let mut bt = vec![0.0_f64; nc_a * nc_b];
            let mut bv = vec![0.0_f64; nc_a * nc_b];
            let mut brx = vec![0.0_f64; nc_a * nc_b];
            let mut bry = vec![0.0_f64; nc_a * nc_b];
            let mut brz = vec![0.0_f64; nc_a * nc_b];

            for pa in 0..sha.shell.n_primitives() {
                let alpha = sha.shell.exponents[pa];
                for pb in 0..shb.shell.n_primitives() {
                    let beta = shb.shell.exponents[pb];
                    let p = alpha + beta;
                    let mu = (alpha * beta) / p;
                    if (-mu * r_ab2).exp() < 1e-18 {
                        continue;
                    }
                    let inv_p = 1.0 / p;
                    let center_p = [
                        (alpha * ra[0] + beta * rb[0]) * inv_p,
                        (alpha * ra[1] + beta * rb[1]) * inv_p,
                        (alpha * ra[2] + beta * rb[2]) * inv_p,
                    ];
                    let po = [
                        center_p[0] - dipole_origin_bohr[0],
                        center_p[1] - dipole_origin_bohr[1],
                        center_p[2] - dipole_origin_bohr[2],
                    ];
                    // Need lb + 2 along each axis for exact kinetic energy <a | -0.5 d^2/dx^2 | b>.
                    let ex = HermiteE1d::compute(la, lb + 2, alpha, beta, q_ab[0]);
                    let ey = HermiteE1d::compute(la, lb + 2, alpha, beta, q_ab[1]);
                    let ez = HermiteE1d::compute(la, lb + 2, alpha, beta, q_ab[2]);

                    let sqrt_pi_p = (PI * inv_p).sqrt();
                    let pref_ovlp = sqrt_pi_p * sqrt_pi_p * sqrt_pi_p;
                    let pref_nuc = 2.0 * PI * inv_p;

                    // Accumulate weighted sum of R_{tuv}^0(p, P - C) over all nuclei C ONCE per (pa, pb)!
                    let mut r_nuc_sum =
                        [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
                    let r_len = r_stride * r_stride * r_stride;
                    for &(zc, rc) in atoms {
                        if zc == 0 {
                            continue;
                        }
                        let pc = [
                            center_p[0] - rc[0],
                            center_p[1] - rc[1],
                            center_p[2] - rc[2],
                        ];
                        hermite_coulomb_r0(l_sum, p, pc, &mut r_buf)?;
                        let neg_z = -f64::from(zc);
                        for (acc, &rv) in r_nuc_sum[..r_len].iter_mut().zip(&r_buf[..r_len]) {
                            *acc += neg_z * rv;
                        }
                    }

                    let two_b2 = 2.0 * beta * beta;
                    for (ia, &[ax, ay, az]) in powers[sa].iter().enumerate() {
                        let ca = sha.shell.effective_cart_coeff(pa, ax, ay, az);
                        if ca == 0.0 {
                            continue;
                        }
                        for (ib, &[bx, by, bz]) in powers[sb].iter().enumerate() {
                            let cb = shb.shell.effective_cart_coeff(pb, bx, by, bz);
                            let cab = ca * cb;
                            if cab == 0.0 {
                                continue;
                            }
                            let cell = ia * nc_b + ib;

                            let sx0 = ex.get(ax, bx, 0);
                            let sy0 = ey.get(ay, by, 0);
                            let sz0 = ez.get(az, bz, 0);
                            bs[cell] += cab * pref_ovlp * sx0 * sy0 * sz0;

                            // 1-D kinetic divided by sqrt(pi/p):
                            // b*(2*j+1)*E_0^{i,j} - 2*b^2*E_0^{i,j+2} - 0.5*j*(j-1)*E_0^{i,j-2}
                            let mut tx = beta * (2 * bx + 1) as f64 * sx0 - two_b2 * ex.get(ax, bx + 2, 0);
                            if bx >= 2 {
                                tx -= 0.5 * (bx * (bx - 1)) as f64 * ex.get(ax, bx - 2, 0);
                            }
                            let mut ty = beta * (2 * by + 1) as f64 * sy0 - two_b2 * ey.get(ay, by + 2, 0);
                            if by >= 2 {
                                ty -= 0.5 * (by * (by - 1)) as f64 * ey.get(ay, by - 2, 0);
                            }
                            let mut tz = beta * (2 * bz + 1) as f64 * sz0 - two_b2 * ez.get(az, bz + 2, 0);
                            if bz >= 2 {
                                tz -= 0.5 * (bz * (bz - 1)) as f64 * ez.get(az, bz - 2, 0);
                            }
                            bt[cell] += cab * pref_ovlp * (tx * sy0 * sz0 + sx0 * ty * sz0 + sx0 * sy0 * tz);

                            // Dipole <a | r - O | b>: E_1^{i,j} + (P - O) * E_0^{i,j}
                            let dx = ex.get(ax, bx, 1) + po[0] * sx0;
                            let dy = ey.get(ay, by, 1) + po[1] * sy0;
                            let dz = ez.get(az, bz, 1) + po[2] * sz0;
                            let w_dip = cab * pref_ovlp;
                            brx[cell] += w_dip * dx * sy0 * sz0;
                            bry[cell] += w_dip * sx0 * dy * sz0;
                            brz[cell] += w_dip * sx0 * sy0 * dz;

                            // Nuclear attraction sum_{t,u,v} E_t E_u E_v * (-sum_C Z_C R_{tuv}^0)
                            let mut v_sum = 0.0_f64;
                            for t in 0..=(ax + bx) {
                                let et = ex.get(ax, bx, t);
                                if et == 0.0 {
                                    continue;
                                }
                                let t_off = t * r_stride2;
                                for u in 0..=(ay + by) {
                                    let etu = et * ey.get(ay, by, u);
                                    if etu == 0.0 {
                                        continue;
                                    }
                                    let tu_off = t_off + u * r_stride;
                                    for v in 0..=(az + bz) {
                                        let ev = ez.get(az, bz, v);
                                        if ev != 0.0 {
                                            v_sum += etu * ev * r_nuc_sum[tu_off + v];
                                        }
                                    }
                                }
                            }
                            bv[cell] += cab * pref_nuc * v_sum;
                        }
                    }
                }
            }

            let ts = transform_1e_block(&bs, nc_a, nc_b, &transforms[sa], &transforms[sb]);
            let tt = transform_1e_block(&bt, nc_a, nc_b, &transforms[sa], &transforms[sb]);
            let tv = transform_1e_block(&bv, nc_a, nc_b, &transforms[sa], &transforms[sb]);
            let trx = transform_1e_block(&brx, nc_a, nc_b, &transforms[sa], &transforms[sb]);
            let try_ = transform_1e_block(&bry, nc_a, nc_b, &transforms[sa], &transforms[sb]);
            let trz = transform_1e_block(&brz, nc_a, nc_b, &transforms[sa], &transforms[sb]);

            for ia in 0..na {
                let gi = off_a + ia;
                for ib in 0..nb {
                    let gj = off_b + ib;
                    let idx = ia * nb + ib;
                    s_mat[gi * n + gj] = ts[idx];
                    s_mat[gj * n + gi] = ts[idx];
                    t_mat[gi * n + gj] = tt[idx];
                    t_mat[gj * n + gi] = tt[idx];
                    v_mat[gi * n + gj] = tv[idx];
                    v_mat[gj * n + gi] = tv[idx];
                    rx_mat[gi * n + gj] = trx[idx];
                    rx_mat[gj * n + gi] = trx[idx];
                    ry_mat[gi * n + gj] = try_[idx];
                    ry_mat[gj * n + gi] = try_[idx];
                    rz_mat[gi * n + gj] = trz[idx];
                    rz_mat[gj * n + gi] = trz[idx];
                }
            }
        }
    }

    let core_h: Vec<f64> = t_mat.iter().zip(v_mat.iter()).map(|(t, v)| t + v).collect();
    Ok(OneElectronIntegrals {
        n_ao: n,
        dipole_origin_bohr,
        nuclear_repulsion_eh: e_nn,
        overlap: s_mat,
        kinetic: t_mat,
        nuclear: v_mat,
        core_h,
        dipole_r: [rx_mat, ry_mat, rz_mat],
    })
}

/// Configuration for 2-electron ERI screening, storage mode, and thread count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EriConfig {
    /// Maximum `N_ao` allowed to allocate compressed 8-fold in-core storage.
    pub incore_max_ao: usize,
    /// Primitive shell-pair exponential overlap cutoff (`exp(-mu |AB|^2)`).
    pub pair_exp_tol: f64,
    /// Cauchy–Schwarz screening threshold (`Q_ab * Q_cd < schwarz_tol`).
    pub schwarz_tol: f64,
    /// Sparse Hermite coefficient drop cutoff (per AO pair inside a primitive pair).
    pub hermite_coeff_tol: f64,
}

impl Default for EriConfig {
    fn default() -> Self {
        Self {
            incore_max_ao: DEFAULT_INCORE_MAX_AO,
            pair_exp_tol: DEFAULT_PAIR_EXP_TOL,
            schwarz_tol: DEFAULT_SCHWARZ_TOL,
            hermite_coeff_tol: 1e-18,
        }
    }
}

/// One nonzero Hermite basis term `(t, u, v, coeff)` for a single AO pair inside a primitive pair.
#[derive(Clone, Copy, Debug)]
struct SparseHermiteTerm {
    t: u8,
    u: u8,
    v: u8,
    coeff: f64,
}

/// Precomputed Hermite expansion for one significant primitive pair `(pa, pb)` in a shell pair.
#[derive(Clone, Debug)]
struct PrimPairHermite {
    p: f64,
    center: [f64; 3],
    /// Flat CSR-like list of all nonzero Hermite triples `(t, u, v, c)` across `na * nb` AO pairs.
    terms_bra: Vec<SparseHermiteTerm>,
    /// Identical sparsity pattern with `(-1)^(t + u + v)` applied for ket evaluation.
    terms_ket: Vec<SparseHermiteTerm>,
    /// Start/end offsets into `terms_bra` / `terms_ket` for each `ia * nb + ib` (`len = na*nb + 1`).
    ao_offsets: Vec<u32>,
}

/// Precomputed significant shell pair `(sa >= sb)` with spherical `6d -> 5d` already absorbed.
#[derive(Clone, Debug)]
pub struct ShellPairData {
    pub sa: usize,
    pub sb: usize,
    pub off_a: usize,
    pub off_b: usize,
    pub na: usize,
    pub nb: usize,
    pub l_sum: usize,
    /// Shell-level Schwarz upper bound `max_{i in a, j in b} sqrt((ij | ij))`.
    pub q_shell: f64,
    /// AO-pair Schwarz upper bounds `sqrt((ij | ij))` (length `na * nb`, row-major).
    pub q_ao_block: Vec<f64>,
    prim_pairs: Vec<PrimPairHermite>,
}

/// Screening & mode diagnostics returned alongside [`EriEngine`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EriStats {
    pub n_ao: usize,
    pub n_shells: usize,
    pub total_shell_pairs: usize,
    pub kept_shell_pairs: usize,
    pub total_shell_quartets: usize,
    pub kept_shell_quartets: usize,
    pub is_incore: bool,
    pub incore_bytes: usize,
}

/// Build the compact significant shell-pair table (with spherical `5d` pre-contracted)
/// and exact Schwarz diagonal matrix `Q_uv = sqrt((uv | uv))`.
pub fn build_shell_pairs(
    basis: &MolecularBasis,
    config: EriConfig,
) -> Result<(Vec<ShellPairData>, Vec<f64>), IntegralError> {
    validate_basis_shells(basis)?;
    validate_eri_config(config)?;
    let n_sh = basis.shells.len();
    let n_ao = basis.n_ao;
    let powers: Vec<Vec<[usize; 3]>> = basis
        .shells
        .iter()
        .map(|s| cart_powers(s.shell.angular_momentum))
        .collect();
    let transforms: Vec<Vec<Vec<f64>>> = basis.shells.iter().map(shell_cart_to_ao).collect();

    let mut pairs = Vec::with_capacity(n_unique_pairs(n_sh));
    let mut q_ao_matrix = vec![0.0_f64; n_ao * n_ao];
    let mut r_buf = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];

    for sa in 0..n_sh {
        let sha = &basis.shells[sa];
        let la = sha.shell.angular_momentum;
        let na = sha.shell.n_functions();
        let ra = sha.center_bohr;
        let ca_mat = &transforms[sa];

        for sb in 0..=sa {
            let shb = &basis.shells[sb];
            let lb = shb.shell.angular_momentum;
            let nb = shb.shell.n_functions();
            let rb = shb.center_bohr;
            let cb_mat = &transforms[sb];

            let q_ab = [ra[0] - rb[0], ra[1] - rb[1], ra[2] - rb[2]];
            let r_ab2 = q_ab[0] * q_ab[0] + q_ab[1] * q_ab[1] + q_ab[2] * q_ab[2];
            let l_sum = la + lb;
            let stride = l_sum + 1;
            let stride2 = stride * stride;
            let n_grid = stride * stride * stride;

            let mut prim_pairs = Vec::new();
            for pa in 0..sha.shell.n_primitives() {
                let alpha = sha.shell.exponents[pa];
                for pb in 0..shb.shell.n_primitives() {
                    let beta = shb.shell.exponents[pb];
                    let p = alpha + beta;
                    let mu = (alpha * beta) / p;
                    if (-mu * r_ab2).exp() < config.pair_exp_tol {
                        continue;
                    }
                    let inv_p = 1.0 / p;
                    let center = [
                        (alpha * ra[0] + beta * rb[0]) * inv_p,
                        (alpha * ra[1] + beta * rb[1]) * inv_p,
                        (alpha * ra[2] + beta * rb[2]) * inv_p,
                    ];
                    let ex = HermiteE1d::compute(la, lb, alpha, beta, q_ab[0]);
                    let ey = HermiteE1d::compute(la, lb, alpha, beta, q_ab[1]);
                    let ez = HermiteE1d::compute(la, lb, alpha, beta, q_ab[2]);

                    // Build dense AO-pair Hermite grid `[na * nb][n_grid]`, absorbing spherical 6d->5d!
                    let mut dense = vec![0.0_f64; na * nb * n_grid];
                    for (ca_i, &[ax, ay, az]) in powers[sa].iter().enumerate() {
                        let eca = sha.shell.effective_cart_coeff(pa, ax, ay, az);
                        if eca == 0.0 {
                            continue;
                        }
                        for (cb_i, &[bx, by, bz]) in powers[sb].iter().enumerate() {
                            let ecb = shb.shell.effective_cart_coeff(pb, bx, by, bz);
                            let cab = eca * ecb;
                            if cab == 0.0 {
                                continue;
                            }
                            for (ia, ca_row) in ca_mat.iter().enumerate().take(na) {
                                let wa = ca_row[ca_i];
                                if wa == 0.0 {
                                    continue;
                                }
                                for (ib, cb_row) in cb_mat.iter().enumerate().take(nb) {
                                    let wb = cb_row[cb_i];
                                    let w = cab * wa * wb;
                                    if w == 0.0 {
                                        continue;
                                    }
                                    let base = (ia * nb + ib) * n_grid;
                                    for t in 0..=(ax + bx) {
                                        let et = ex.get(ax, bx, t);
                                        if et == 0.0 {
                                            continue;
                                        }
                                        let wt = w * et;
                                        let t_off = base + t * stride2;
                                        for u in 0..=(ay + by) {
                                            let eu = ey.get(ay, by, u);
                                            if eu == 0.0 {
                                                continue;
                                            }
                                            let wtu = wt * eu;
                                            let tu_off = t_off + u * stride;
                                            for v in 0..=(az + bz) {
                                                let ev = ez.get(az, bz, v);
                                                if ev != 0.0 {
                                                    dense[tu_off + v] += wtu * ev;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Compress into sparse nonzero lists per AO pair.
                    let mut terms_bra = Vec::new();
                    let mut terms_ket = Vec::new();
                    let mut ao_offsets = Vec::with_capacity(na * nb + 1);
                    ao_offsets.push(0u32);
                    for ab in 0..(na * nb) {
                        let base = ab * n_grid;
                        for t in 0..=l_sum {
                            for u in 0..=(l_sum - t) {
                                for v in 0..=(l_sum - t - u) {
                                    let c = dense[base + t * stride2 + u * stride + v];
                                    if c.abs() >= config.hermite_coeff_tol {
                                        let sign = if (t + u + v) % 2 == 1 { -1.0 } else { 1.0 };
                                        terms_bra.push(SparseHermiteTerm {
                                            t: t as u8,
                                            u: u as u8,
                                            v: v as u8,
                                            coeff: c,
                                        });
                                        terms_ket.push(SparseHermiteTerm {
                                            t: t as u8,
                                            u: u as u8,
                                            v: v as u8,
                                            coeff: sign * c,
                                        });
                                    }
                                }
                            }
                        }
                        ao_offsets.push(terms_bra.len() as u32);
                    }
                    if !terms_bra.is_empty() {
                        prim_pairs.push(PrimPairHermite {
                            p,
                            center,
                            terms_bra,
                            terms_ket,
                            ao_offsets,
                        });
                    }
                }
            }

            if prim_pairs.is_empty() {
                continue;
            }

            let mut spd = ShellPairData {
                sa,
                sb,
                off_a: sha.ao_offset,
                off_b: shb.ao_offset,
                na,
                nb,
                l_sum,
                q_shell: 0.0,
                q_ao_block: vec![0.0_f64; na * nb],
                prim_pairs,
            };

            // Evaluate exact diagonal quartet (ab | ab) for Cauchy-Schwarz bounds Q_ij = sqrt((ij|ij)).
            let n_pair_ao = na * nb;
            let mut diag_block = vec![0.0_f64; n_pair_ao * n_pair_ao];
            eval_shell_quartet(&spd, &spd, &mut r_buf, &mut diag_block)?;
            let mut q_max = 0.0_f64;
            for ia in 0..na {
                let gi = spd.off_a + ia;
                for ib in 0..nb {
                    let gj = spd.off_b + ib;
                    let ab = ia * nb + ib;
                    let val = diag_block[ab * n_pair_ao + ab].max(0.0).sqrt();
                    spd.q_ao_block[ab] = val;
                    q_ao_matrix[gi * n_ao + gj] = val;
                    q_ao_matrix[gj * n_ao + gi] = val;
                    if val > q_max {
                        q_max = val;
                    }
                }
            }
            spd.q_shell = q_max;
            if q_max > 0.0 {
                pairs.push(spd);
            }
        }
    }
    Ok((pairs, q_ao_matrix))
}

/// Evaluate the contracted 2-electron ERI block `(ab | cd)` (`(na*nb) x (nc*nd)`, row-major)
/// between two precomputed [`ShellPairData`] blocks (already transformed to `Sph` `5d` when active).
fn eval_shell_quartet(
    bra: &ShellPairData,
    ket: &ShellPairData,
    r_buf: &mut [f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)],
    out: &mut [f64],
) -> Result<(), IntegralError> {
    let n_ab = bra.na * bra.nb;
    let n_cd = ket.na * ket.nb;
    out[..n_ab * n_cd].fill(0.0);

    let l_tot = bra.l_sum + ket.l_sum;
    let stride = l_tot + 1;
    let stride2 = stride * stride;
    let two_pi_5_2 = 2.0 * PI * PI * PI.sqrt();

    // Fast path for (ss|ss) quartets (most frequent in large basis sets!).
    if l_tot == 0 {
        let mut acc = 0.0_f64;
        for pb in &bra.prim_pairs {
            let cb = pb.terms_bra[0].coeff;
            let p = pb.p;
            let rp = pb.center;
            for pk in &ket.prim_pairs {
                let ck = pk.terms_ket[0].coeff;
                let q = pk.p;
                let rq = pk.center;
                let pq_sum = p + q;
                let alpha = (p * q) / pq_sum;
                let dx = rp[0] - rq[0];
                let dy = rp[1] - rq[1];
                let dz = rp[2] - rq[2];
                let t_arg = alpha * (dx * dx + dy * dy + dz * dz);
                let mut f0 = [0.0_f64; 1];
                boys_array(0, t_arg, &mut f0).map_err(|e| {
                    err_integral("FCHEM-NUM-INVALID", format!("Boys F0 failed: {e}"), "Verify finite coords.")
                })?;
                let pref = two_pi_5_2 / (p * q * pq_sum.sqrt());
                acc += pref * cb * ck * f0[0];
            }
        }
        out[0] = acc;
        return Ok(());
    }

    // General sparse Hermite factorized contraction:
    // Step 1: W[m_bra_flat][cd] = sum_{k in ket(cd)} k.coeff * R[t_b+t_k, u_b+u_k, v_b+v_k]
    // Step 2: out[ab, cd] += pref * sum_{b in bra(ab)} b.coeff * W[m_bra_flat][cd]
    // Supports up to f+f (b_l = 6): grid 7^3 = 343, Hermite count (7*8*9)/6 = 84.
    let b_l = bra.l_sum;
    let b_stride = b_l + 1;
    let b_stride2 = b_stride * b_stride;
    let mut b_map = [u8::MAX; 343];
    let mut b_triples = [(0u8, 0u8, 0u8); 84];
    let mut n_bherm = 0usize;
    for t in 0..=b_l {
        for u in 0..=(b_l - t) {
            for v in 0..=(b_l - t - u) {
                b_map[t * b_stride2 + u * b_stride + v] = n_bherm as u8;
                b_triples[n_bherm] = (t as u8, u as u8, v as u8);
                n_bherm += 1;
            }
        }
    }

    // Max n_cd is 6*6 = 36 (for Cart dd); 35 * 36 = 1260 f64s (fits comfortably in L1 cache!).
    let mut w_buf = [0.0_f64; 35 * 36];
    let use_stack_w = n_bherm <= 35 && n_cd <= 36;
    let mut w_heap = if use_stack_w {
        Vec::new()
    } else {
        vec![0.0_f64; n_bherm * n_cd]
    };
    let w_slice: &mut [f64] = if use_stack_w {
        &mut w_buf[..n_bherm * n_cd]
    } else {
        &mut w_heap
    };

    for pb in &bra.prim_pairs {
        let p = pb.p;
        let rp = pb.center;
        for pk in &ket.prim_pairs {
            let q = pk.p;
            let rq = pk.center;
            let pq_sum = p + q;
            let alpha = (p * q) / pq_sum;
            let pq = [rp[0] - rq[0], rp[1] - rq[1], rp[2] - rq[2]];
            hermite_coulomb_r0(l_tot, alpha, pq, r_buf)?;
            let pref = two_pi_5_2 / (p * q * pq_sum.sqrt());

            for (mb, &(tb, ub, vb)) in b_triples[..n_bherm].iter().enumerate() {
                let base_r = (tb as usize) * stride2 + (ub as usize) * stride + (vb as usize);
                let w_row = &mut w_slice[mb * n_cd..(mb + 1) * n_cd];
                for (cd, w_slot) in w_row.iter_mut().enumerate() {
                    let ks = pk.ao_offsets[cd] as usize;
                    let ke = pk.ao_offsets[cd + 1] as usize;
                    let mut sum = 0.0_f64;
                    for kt in &pk.terms_ket[ks..ke] {
                        let r_idx = base_r
                            + (kt.t as usize) * stride2
                            + (kt.u as usize) * stride
                            + (kt.v as usize);
                        sum += kt.coeff * r_buf[r_idx];
                    }
                    *w_slot = sum;
                }
            }

            for ab in 0..n_ab {
                let bs = pb.ao_offsets[ab] as usize;
                let be = pb.ao_offsets[ab + 1] as usize;
                let out_row = &mut out[ab * n_cd..(ab + 1) * n_cd];
                for bt in &pb.terms_bra[bs..be] {
                    let mb = b_map[(bt.t as usize) * b_stride2
                        + (bt.u as usize) * b_stride
                        + (bt.v as usize)] as usize;
                    let scale = pref * bt.coeff;
                    let w_row = &w_slice[mb * n_cd..(mb + 1) * n_cd];
                    for (dst, &wv) in out_row.iter_mut().zip(w_row) {
                        *dst += scale * wv;
                    }
                }
            }
        }
    }
    Ok(())
}

/// Compressed 8-fold in-core ERI tensor storage (`N_ao <= incore_max_ao`).
#[derive(Clone, Debug)]
pub struct InCoreEri {
    pub n_ao: usize,
    /// Packed unique 8-fold ERIs indexed by [`eri_index_8fold`].
    pub data: Vec<f64>,
    /// AO-level Schwarz upper bounds `Q_ij = sqrt((ij | ij))` (`n_ao x n_ao`).
    pub schwarz_ao: Vec<f64>,
    pub stats: EriStats,
}

impl InCoreEri {
    /// Fetch chemist's `(i j | k l)` exploiting exact 8-fold permutational symmetry.
    #[inline]
    #[must_use]
    pub fn get(&self, i: usize, j: usize, k: usize, l: usize) -> f64 {
        self.data[eri_index_8fold(i, j, k, l)]
    }
}

/// Integral-direct ERI evaluator (`N_ao > incore_max_ao`, zero `O(N^4)` memory!).
#[derive(Clone, Debug)]
pub struct DirectEri {
    pub n_ao: usize,
    pub pairs: Vec<ShellPairData>,
    pub schwarz_ao: Vec<f64>,
    pub config: EriConfig,
    pub stats: EriStats,
}

/// Automatic in-core / integral-direct 2-electron ERI engine (`FW-54.04`).
#[derive(Clone, Debug)]
pub enum EriEngine {
    InCore(InCoreEri),
    Direct(DirectEri),
}

impl EriEngine {
    /// Construct an [`EriEngine`], automatically choosing [`EriEngine::InCore`] when
    /// `basis.n_ao <= config.incore_max_ao` and [`EriEngine::Direct`] when
    /// `basis.n_ao > config.incore_max_ao` (preventing OOM on large molecules).
    pub fn build(basis: &MolecularBasis, config: EriConfig) -> Result<Self, IntegralError> {
        let (pairs, schwarz_ao) = build_shell_pairs(basis, config)?;
        let n_sh = basis.shells.len();
        let total_shell_pairs = n_unique_pairs(n_sh);
        let kept_shell_pairs = pairs.len();
        let total_shell_quartets = n_unique_pairs(kept_shell_pairs);

        let mut kept_shell_quartets = 0usize;
        for (ip, bra) in pairs.iter().enumerate() {
            let qa = bra.q_shell;
            for ket in pairs.iter().take(ip + 1) {
                if qa * ket.q_shell >= config.schwarz_tol {
                    kept_shell_quartets += 1;
                }
            }
        }

        if config.incore_max_ao == 0 || basis.n_ao > config.incore_max_ao {
            let stats = EriStats {
                n_ao: basis.n_ao,
                n_shells: n_sh,
                total_shell_pairs,
                kept_shell_pairs,
                total_shell_quartets,
                kept_shell_quartets,
                is_incore: false,
                incore_bytes: 0,
            };
            return Ok(Self::Direct(DirectEri {
                n_ao: basis.n_ao,
                pairs,
                schwarz_ao,
                config,
                stats,
            }));
        }

        // Checked arithmetic + RULE 1.1 memory cap (<= 12 GiB for in-core ERI tensor).
        let n_ao = basis.n_ao;
        let np = n_ao
            .checked_mul(n_ao.saturating_add(1))
            .map(|v| v / 2)
            .ok_or_else(|| {
                err_integral(
                    "FCHEM-RUNG-CAPACITY-EXCEEDED",
                    format!("in-core ERI pair count overflow for n_ao={n_ao}"),
                    "Reduce incore_max_ao to use integral-direct mode.",
                )
            })?;
        let n_unique = np
            .checked_mul(np.saturating_add(1))
            .map(|v| v / 2)
            .ok_or_else(|| {
                err_integral(
                    "FCHEM-RUNG-CAPACITY-EXCEEDED",
                    format!("in-core ERI count overflow for n_ao={n_ao}"),
                    "Reduce incore_max_ao to use integral-direct mode.",
                )
            })?;
        let bytes = n_unique.saturating_mul(core::mem::size_of::<f64>());
        const MAX_INCORE_ERI_BYTES: usize = 12 * 1024 * 1024 * 1024;
        if bytes > MAX_INCORE_ERI_BYTES {
            return Err(err_integral(
                "FCHEM-RUNG-CAPACITY-EXCEEDED",
                format!(
                    "in-core ERI allocation ({bytes} bytes for n_ao={n_ao}) exceeds RULE 1.1 cap"
                ),
                "Keep incore_max_ao <= 120 so large molecules switch to Direct mode automatically.",
            ));
        }
        let mut data = vec![0.0_f64; n_unique];
        let mut r_buf = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
        let mut block = Vec::new();

        for (ip, bra) in pairs.iter().enumerate() {
            let qa = bra.q_shell;
            let n_ab = bra.na * bra.nb;
            for (jp, ket) in pairs.iter().enumerate().take(ip + 1) {
                if qa * ket.q_shell < config.schwarz_tol {
                    continue;
                }
                let n_cd = ket.na * ket.nb;
                if block.len() < n_ab * n_cd {
                    block.resize(n_ab * n_cd, 0.0);
                }
                eval_shell_quartet(bra, ket, &mut r_buf, &mut block)?;
                for ia in 0..bra.na {
                    let gi = bra.off_a + ia;
                    let ib_max = if bra.sa == bra.sb { ia + 1 } else { bra.nb };
                    for ib in 0..ib_max {
                        let gj = bra.off_b + ib;
                        let pij = pair_index(gi, gj);
                        let ab = ia * bra.nb + ib;
                        for ic in 0..ket.na {
                            let gk = ket.off_a + ic;
                            let id_max = if ket.sa == ket.sb { ic + 1 } else { ket.nb };
                            for id in 0..id_max {
                                let gl = ket.off_b + id;
                                let pkl = pair_index(gk, gl);
                                if ip == jp && pkl > pij {
                                    continue;
                                }
                                let cd = ic * ket.nb + id;
                                data[pair_index(pij, pkl)] = block[ab * n_cd + cd];
                            }
                        }
                    }
                }
            }
        }

        let stats = EriStats {
            n_ao: basis.n_ao,
            n_shells: n_sh,
            total_shell_pairs,
            kept_shell_pairs,
            total_shell_quartets,
            kept_shell_quartets,
            is_incore: true,
            incore_bytes: n_unique * core::mem::size_of::<f64>(),
        };
        Ok(Self::InCore(InCoreEri {
            n_ao: basis.n_ao,
            data,
            schwarz_ao,
            stats,
        }))
    }

    /// Build a strictly integral-direct evaluator even for `N_ao <= 120` (for parity & threading tests).
    pub fn build_direct(basis: &MolecularBasis, config: EriConfig) -> Result<DirectEri, IntegralError> {
        let mut cfg = config;
        cfg.incore_max_ao = 0;
        match Self::build(basis, cfg)? {
            Self::Direct(d) => Ok(d),
            Self::InCore(_) => unreachable!("incore_max_ao == 0 forces Direct"),
        }
    }

    #[must_use]
    pub const fn stats(&self) -> EriStats {
        match self {
            Self::InCore(ic) => ic.stats,
            Self::Direct(d) => d.stats,
        }
    }

    #[must_use]
    pub fn schwarz_ao(&self) -> &[f64] {
        match self {
            Self::InCore(ic) => &ic.schwarz_ao,
            Self::Direct(d) => &d.schwarz_ao,
        }
    }

    /// Build symmetric Coulomb `J` (`J_ij = sum_{kl} (ij|kl) D_kl`) and Exchange `K`
    /// (`K_ij = sum_{kl} (ik|jl) D_kl`) matrices from a symmetric density matrix `density` (`N_ao x N_ao`).
    ///
    /// Guarantees **bitwise identical** results across `n_threads in 1..=8`!
    pub fn build_jk_symmetric(
        &self,
        density: &[f64],
        n_threads: usize,
    ) -> Result<(Vec<f64>, Vec<f64>), IntegralError> {
        match self {
            Self::InCore(ic) => build_jk_incore(ic, density, n_threads),
            Self::Direct(d) => build_jk_direct(d, density, n_threads),
        }
    }
}

/// One canonical unique 8-fold ERI entry `(i >= j, k >= l, pij >= pkl)`.
#[derive(Clone, Copy)]
struct UniqueEri {
    i: usize,
    j: usize,
    k: usize,
    l: usize,
    pij: usize,
    pkl: usize,
    val: f64,
}

/// Accumulate one unique 8-fold ERI `(i >= j, k >= l, pair(i,j) >= pair(k,l))` into `(J, K)`.
#[inline]
fn accum_unique_jk(
    n: usize,
    density: &[f64],
    j_mat: &mut [f64],
    k_mat: &mut [f64],
    e: UniqueEri,
) {
    let UniqueEri {
        i,
        j,
        k,
        l,
        pij,
        pkl,
        val,
    } = e;
    if val == 0.0 {
        return;
    }
    // Coulomb J (accumulated in canonical (i, j) where i >= j, then mirrored after merge).
    let d_kl = if k == l {
        density[k * n + l]
    } else {
        2.0 * density[k * n + l]
    };
    j_mat[i * n + j] += val * d_kl;
    if pij != pkl {
        let d_ij = if i == j {
            density[i * n + j]
        } else {
            2.0 * density[i * n + j]
        };
        j_mat[k * n + l] += val * d_ij;
    }

    // Exchange K: visit every distinct ordered (a, b, c, d) in the 8-fold orbit of (i, j, k, l).
    let bra_pairs = if i == j {
        [(i, j), (0, 0)]
    } else {
        [(i, j), (j, i)]
    };
    let n_bra = if i == j { 1 } else { 2 };
    let ket_pairs = if k == l {
        [(k, l), (0, 0)]
    } else {
        [(k, l), (l, k)]
    };
    let n_ket = if k == l { 1 } else { 2 };

    for &(a, b) in &bra_pairs[..n_bra] {
        for &(c, d) in &ket_pairs[..n_ket] {
            k_mat[a * n + c] += val * density[b * n + d];
            if pij != pkl {
                k_mat[c * n + a] += val * density[d * n + b];
            }
        }
    }
}

fn validate_jk_args(n: usize, density: &[f64], n_threads: usize) -> Result<usize, IntegralError> {
    if density.len() != n * n {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            format!("density matrix length {} != n_ao^2 ({})", density.len(), n * n),
            "Pass a flat row-major symmetric n_ao x n_ao density matrix.",
        ));
    }
    if density.iter().any(|x| !x.is_finite()) {
        return Err(err_integral(
            "FCHEM-NUM-INVALID",
            "density matrix contains NaN or Inf".to_string(),
            "Pass a finite flat row-major symmetric n_ao x n_ao density matrix.",
        ));
    }
    if n_threads == 0 || n_threads > MAX_THREADS {
        return Err(err_integral(
            "FCHEM-RUNG-CAPACITY-EXCEEDED",
            format!("n_threads={n_threads} must be in 1..={MAX_THREADS} (RULE 1.1)"),
            "Request between 1 and 8 threads.",
        ));
    }
    Ok(n_threads)
}

fn mirror_lower_to_upper(n: usize, mat: &mut [f64]) {
    for i in 0..n {
        for j in 0..i {
            mat[j * n + i] = mat[i * n + j];
        }
    }
}

/// Fixed deterministic bucket count independent of `n_threads` -> exact bitwise `1t == 8t` identity!
#[inline]
const fn fixed_bucket_count(n_ao: usize, n_work: usize) -> usize {
    let target = if n_ao <= 120 { 32 } else { 16 };
    if n_work == 0 {
        1
    } else if n_work < target {
        n_work
    } else {
        target
    }
}

/// Deterministic direct `J/K` contraction using fixed canonical shell-quartet buckets.
/// Both `n_threads == 1` and `n_threads == 8` evaluate identical per-bucket accumulators
/// and merge buckets `0..n_buckets` in identical ascending order -> **100% bitwise identical**.
pub fn build_jk_direct(
    direct: &DirectEri,
    density: &[f64],
    n_threads: usize,
) -> Result<(Vec<f64>, Vec<f64>), IntegralError> {
    let n = direct.n_ao;
    let nt = validate_jk_args(n, density, n_threads)?;

    // Build canonical list of surviving shell quartets (ip >= jp).
    let np = direct.pairs.len();
    let mut quartets: Vec<(usize, usize)> = Vec::new();
    for ip in 0..np {
        let qa = direct.pairs[ip].q_shell;
        for jp in 0..=ip {
            if qa * direct.pairs[jp].q_shell >= direct.config.schwarz_tol {
                quartets.push((ip, jp));
            }
        }
    }

    let n_buckets = fixed_bucket_count(n, quartets.len());
    let mut buckets: Vec<(Vec<f64>, Vec<f64>)> = (0..n_buckets)
        .map(|_| (vec![0.0_f64; n * n], vec![0.0_f64; n * n]))
        .collect();

    let eval_bucket = |b_idx: usize, j_loc: &mut [f64], k_loc: &mut [f64]| -> Result<(), IntegralError> {
        let mut r_buf = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
        let mut block = Vec::new();
        for &(ip, jp) in quartets.iter().skip(b_idx).step_by(n_buckets) {
            let bra = &direct.pairs[ip];
            let ket = &direct.pairs[jp];
            let n_ab = bra.na * bra.nb;
            let n_cd = ket.na * ket.nb;
            if block.len() < n_ab * n_cd {
                block.resize(n_ab * n_cd, 0.0);
            }
            eval_shell_quartet(bra, ket, &mut r_buf, &mut block)?;
            for ia in 0..bra.na {
                let gi = bra.off_a + ia;
                let ib_max = if bra.sa == bra.sb { ia + 1 } else { bra.nb };
                for ib in 0..ib_max {
                    let gj = bra.off_b + ib;
                    let (i_hi, j_lo) = if gi >= gj { (gi, gj) } else { (gj, gi) };
                    let pij = pair_index(i_hi, j_lo);
                    let ab = ia * bra.nb + ib;
                    for ic in 0..ket.na {
                        let gk = ket.off_a + ic;
                        let id_max = if ket.sa == ket.sb { ic + 1 } else { ket.nb };
                        for id in 0..id_max {
                            let gl = ket.off_b + id;
                            let (k_hi, l_lo) = if gk >= gl { (gk, gl) } else { (gl, gk) };
                            let pkl = pair_index(k_hi, l_lo);
                            if ip == jp && pkl > pij {
                                continue;
                            }
                            let val = block[ab * n_cd + ic * ket.nb + id];
                            let entry = if pij >= pkl {
                                UniqueEri {
                                    i: i_hi,
                                    j: j_lo,
                                    k: k_hi,
                                    l: l_lo,
                                    pij,
                                    pkl,
                                    val,
                                }
                            } else {
                                UniqueEri {
                                    i: k_hi,
                                    j: l_lo,
                                    k: i_hi,
                                    l: j_lo,
                                    pij: pkl,
                                    pkl: pij,
                                    val,
                                }
                            };
                            accum_unique_jk(n, density, j_loc, k_loc, entry);
                        }
                    }
                }
            }
        }
        Ok(())
    };

    if nt == 1 {
        for (b_idx, (j_loc, k_loc)) in buckets.iter_mut().enumerate() {
            eval_bucket(b_idx, j_loc, k_loc)?;
        }
    } else {
        let chunk_sz = n_buckets.div_ceil(nt);
        let mut results: Vec<Result<(), IntegralError>> = Vec::new();
        thread::scope(|scope| {
            let mut handles = Vec::new();
            for (chunk_i, slice) in buckets.chunks_mut(chunk_sz).enumerate() {
                let base_b = chunk_i * chunk_sz;
                let eval_ref = &eval_bucket;
                handles.push(scope.spawn(move || {
                    for (local_i, (j_loc, k_loc)) in slice.iter_mut().enumerate() {
                        eval_ref(base_b + local_i, j_loc, k_loc)?;
                    }
                    Ok(())
                }));
            }
            for h in handles {
                results.push(h.join().expect("worker thread panicked in build_jk_direct"));
            }
        });
        for r in results {
            r?;
        }
    }

    let mut j_tot = vec![0.0_f64; n * n];
    let mut k_tot = vec![0.0_f64; n * n];
    for (j_loc, k_loc) in &buckets {
        for (dst, &src) in j_tot.iter_mut().zip(j_loc) {
            *dst += src;
        }
        for (dst, &src) in k_tot.iter_mut().zip(k_loc) {
            *dst += src;
        }
    }
    mirror_lower_to_upper(n, &mut j_tot);
    Ok((j_tot, k_tot))
}

/// Deterministic in-core `J/K` contraction using fixed canonical `pij` buckets
/// (bitwise identical across `n_threads in 1..=8`).
pub fn build_jk_incore(
    incore: &InCoreEri,
    density: &[f64],
    n_threads: usize,
) -> Result<(Vec<f64>, Vec<f64>), IntegralError> {
    let n = incore.n_ao;
    let nt = validate_jk_args(n, density, n_threads)?;
    let n_pairs = n_unique_pairs(n);
    let mut pairs_ij = Vec::with_capacity(n_pairs);
    for i in 0..n {
        for j in 0..=i {
            pairs_ij.push((i, j));
        }
    }

    let n_buckets = fixed_bucket_count(n, n_pairs);
    let mut buckets: Vec<(Vec<f64>, Vec<f64>)> = (0..n_buckets)
        .map(|_| (vec![0.0_f64; n * n], vec![0.0_f64; n * n]))
        .collect();

    let eval_bucket = |b_idx: usize, j_loc: &mut [f64], k_loc: &mut [f64]| {
        for pij in (b_idx..n_pairs).step_by(n_buckets) {
            let (i, j) = pairs_ij[pij];
            let row_base = pij * (pij + 1) / 2;
            for (pkl, &(k, l)) in pairs_ij[..=pij].iter().enumerate() {
                let val = incore.data[row_base + pkl];
                accum_unique_jk(
                    n,
                    density,
                    j_loc,
                    k_loc,
                    UniqueEri {
                        i,
                        j,
                        k,
                        l,
                        pij,
                        pkl,
                        val,
                    },
                );
            }
        }
    };

    if nt == 1 {
        for (b_idx, (j_loc, k_loc)) in buckets.iter_mut().enumerate() {
            eval_bucket(b_idx, j_loc, k_loc);
        }
    } else {
        let chunk_sz = n_buckets.div_ceil(nt);
        thread::scope(|scope| {
            for (chunk_i, slice) in buckets.chunks_mut(chunk_sz).enumerate() {
                let base_b = chunk_i * chunk_sz;
                let eval_ref = &eval_bucket;
                scope.spawn(move || {
                    for (local_i, (j_loc, k_loc)) in slice.iter_mut().enumerate() {
                        eval_ref(base_b + local_i, j_loc, k_loc);
                    }
                });
            }
        });
    }

    let mut j_tot = vec![0.0_f64; n * n];
    let mut k_tot = vec![0.0_f64; n * n];
    for (j_loc, k_loc) in &buckets {
        for (dst, &src) in j_tot.iter_mut().zip(j_loc) {
            *dst += src;
        }
        for (dst, &src) in k_tot.iter_mut().zip(k_loc) {
            *dst += src;
        }
    }
    mirror_lower_to_upper(n, &mut j_tot);
    Ok((j_tot, k_tot))
}

/// Convenience helper: compute `EriStats` + full in-core 4-D Frobenius / Coulomb-trace diagnostics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EriNormSummary {
    pub n_unique_8fold: usize,
    pub unique_frobenius_norm: f64,
    pub full_frobenius_norm: f64,
    pub max_abs: f64,
    pub trace_coulomb_ii_jj: f64,
}

impl InCoreEri {
    /// Compute invariant ERI tensor summary norms (Frobenius norm, Coulomb trace, and unique count).
    #[must_use]
    pub fn norm_summary(&self) -> EriNormSummary {
        let n = self.n_ao;
        let mut unique_sq = 0.0_f64;
        let mut full_sq = 0.0_f64;
        let mut max_abs = 0.0_f64;
        for i in 0..n {
            for j in 0..=i {
                let pij = pair_index(i, j);
                let mult_ij = if i == j { 1.0 } else { 2.0 };
                for k in 0..n {
                    for l in 0..=k {
                        let pkl = pair_index(k, l);
                        if pkl > pij {
                            continue;
                        }
                        let v = self.data[pij * (pij + 1) / 2 + pkl];
                        let av = v.abs();
                        if av > max_abs {
                            max_abs = av;
                        }
                        let v2 = v * v;
                        unique_sq += v2;
                        let mult_kl = if k == l { 1.0 } else { 2.0 };
                        let mult_pk = if pij == pkl { 1.0 } else { 2.0 };
                        full_sq += v2 * mult_ij * mult_kl * mult_pk;
                    }
                }
            }
        }
        let mut trace_coul = 0.0_f64;
        for i in 0..n {
            for j in 0..n {
                trace_coul += self.get(i, i, j, j);
            }
        }
        EriNormSummary {
            n_unique_8fold: self.data.len(),
            unique_frobenius_norm: unique_sq.sqrt(),
            full_frobenius_norm: full_sq.sqrt(),
            max_abs,
            trace_coulomb_ii_jj: trace_coul,
        }
    }
}
