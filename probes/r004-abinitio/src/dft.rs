#![forbid(unsafe_code)]
//! Clean-room pure-Rust Kohn–Sham Density Functional Theory (`RKS` / `UKS`) engine
//! (`FW-54.06`, `NONGOAL-04`, `ADR-125`).
//!
//! Zero external C/Fortran libraries (`libxc`, `dftd3`, etc.). Implements from published
//! scientific literature:
//! - **Becke–Lebedev molecular quadrature grids**:
//!   - Angular rules from `.deps/frankenscipy` `fsci_integrate::lebedev::lebedev_rule(order)`
//!     (where `order` is the algebraic polynomial degree and weights already sum to `4π`).
//!   - Radial grids: **Treutler–Ahlrichs M4** (*J. Chem. Phys.* **102**, 346, 1995; default) and
//!     **Mura–Knowles** log mapping (*J. Chem. Phys.* **104**, 9848, 1996).
//!   - Fuzzy Voronoi nuclear cell partitioning: **Becke (1988)** (*J. Chem. Phys.* **88**, 2547)
//!     iterated `k = 3` smoothing polynomial `p(μ) = 1.5 μ - 0.5 μ³` with Bragg–Slater covalent
//!     radii heteronuclear shift `a_ij`, plus analytic nuclear weight derivatives (`dw_g / dR_B`)
//!     ready for `FW-54.07` DFT nuclear gradients.
//! - **Spin-polarized pure-Rust XC functionals**:
//!   - **`SVWN5`** (LDA): Dirac–Slater exchange + Vosko–Wilk–Nusair (1980, *Can. J. Phys.* **58**,
//!     1200) Ceperley–Alder QMC functional **V** (not `VWN_RPA`), matching `LDA_X,LDA_C_VWN`.
//!   - **`PBE`** (GGA): Perdew–Burke–Ernzerhof (*Phys. Rev. Lett.* **77**, 3865, 1996) exchange
//!     (`κ = 0.804`, `β = 0.06672455060314922`, `μ = β π² / 3 = 0.2195149727645170`, matching
//!     `libxc` `GGA_X_PBE`) and correlation over **PW92** (*Phys. Rev. B* **45**, 13244, 1992,
//!     high-precision `A_p = 0.0310907, A_f = 0.01554535, A_a = 0.0168869` matching `LDA_C_PW_MOD`).
//!   - **`PBE0`** (global hybrid GGA): `0.25 E_x^{HF} + 0.75 E_x^{PBE} + E_c^{PBE}`
//!     (Adamo & Barone, *J. Chem. Phys.* **110**, 6158, 1999).
//! - **Pure-Rust Grimme DFT-D3(BJ) London dispersion** (optional `--d3bj` term):
//!   - Published two-body rational Becke–Johnson damped equations (Grimme et al., *J. Chem. Phys.*
//!     **132**, 154104, 2010; Grimme, Ehrlich & Goerigk, *J. Comput. Chem.* **32**, 1456, 2011)
//!     with all distances strictly in **Bohr** (`a_0`), fractional coordination numbers `CN_A`,
//!     and exact analytic nuclear gradients including the `dC_6 / dCN` chain rule.
//!   - Licence hygiene (`KILL-DATA-05`): attributed numerical scientific facts (`T-FACTS` per
//!     `data/chemreg/licence-map.toml`); zero GPL/LGPL `dftd3` source translation.
//!
//! Epistemic policy: every computed value is strictly **`Estimated`** (`admitted: false`,
//! `grants: []`, `writes_to_chemdb: false`). Semi-local `SVWN5`/`PBE` underestimate reaction
//! barriers due to self-interaction error (typically ~10–25 kJ/mol); hybrid `PBE0` mitigates this
//! bias and records explicit convention metadata on every receipt.

use core::f64::consts::{FRAC_PI_4, LN_2, PI};
use std::collections::BTreeMap;
use std::thread;

use fsci_integrate::lebedev::lebedev_rule;

use crate::basis::{MolecularBasis, cart_powers, cart_to_sph_d, double_factorial_2l_minus_1};
use crate::integrals::{
    EriConfig, EriEngine, OneElectronIntegrals, compute_1e_integrals, validate_basis_shells,
};
use crate::scf::{
    DEFAULT_CONV_DIIS_RMS, DEFAULT_CONV_ENERGY_EH, DEFAULT_DIIS_SPACE, DEFAULT_LINDEP_THRESH,
    DEFAULT_MAX_ITER, DiisBuffer, MAX_SCF_THREADS, Orthogonalizer, SPIN_CONTAMINATION_WARN_THRESH,
    ScfError, apply_level_shift, build_orthogonalizer, build_sad_fock_guess, build_spin_density,
    compute_dipole_and_charges, compute_uhf_s_squared, diis_error_vec, dot, mix_homo_lumo,
    perturbed_initial_hcore, solve_fock, symmetrize, trace_sym_prod,
};
use crate::{AngularConvention, EpistemicColor, PROVENANCE_TAG};

// ---------------------------------------------------------------------------
// Published XC constants (documented verbatim in every receipt convention vector)
// ---------------------------------------------------------------------------

/// Total density screening floor below which `e_xc`, `v_rho`, and `v_gamma` return exact `0.0`.
pub const XC_RHO_FLOOR: f64 = 1.0e-14;
/// Default quadrature grid-weight pruning cutoff.
pub const DEFAULT_GRID_PRUNE_TOL: f64 = 1.0e-13;
/// Cache-friendly AO/XC grid evaluation batch size.
pub const GRID_BATCH_SIZE: usize = 256;
/// Fixed parallel bucket count ensuring bitwise identical `V_xc` across `1..=8` threads.
const FIXED_XC_BUCKETS: usize = 32;

/// PBE exchange enhancement parameter `κ = 0.804` (Perdew, Burke & Ernzerhof 1996, PRL 77:3865).
pub const PBE_KAPPA: f64 = 0.804;
/// PBE correlation gradient coefficient `β = 0.06672455060314922` (PBE96 / Ma–Brueckner).
pub const PBE_BETA: f64 = 0.066_724_550_603_149_22;
/// Exact `γ = (1 - ln 2) / π² = 0.031090690869654895` (PBE96 eq. 7).
pub const PBE_GAMMA: f64 = (1.0 - LN_2) / (PI * PI);
/// Exact `μ = β π² / 3 = 0.2195149727645170` matching `libxc` `GGA_X_PBE` (vs PRL96 rounded `0.21951`).
pub const PBE_MU: f64 = PBE_BETA * PI * PI / 3.0;
/// Convention label recorded on every DFT receipt.
pub const PBE_MU_CONVENTION: &str = "beta_pi_sq_over_3_matching_libxc_GGA_X_PBE";
/// VWN variant label recorded on SVWN5 receipts (Ceperley–Alder functional V, NOT `VWN_RPA`).
pub const VWN_VARIANT_LABEL: &str = "VWN_5";

// VWN5 (Vosko, Wilk & Nusair 1980, Can. J. Phys. 58:1200, Table 5, converted Ry -> Eh by /2).
const VWN5_AP: f64 = 0.031_090_7;
const VWN5_X0P: f64 = -0.104_98;
const VWN5_BP: f64 = 3.727_44;
const VWN5_CP: f64 = 12.935_2;

const VWN5_AF: f64 = 0.015_545_35;
const VWN5_X0F: f64 = -0.325_00;
const VWN5_BF: f64 = 7.060_42;
const VWN5_CF: f64 = 18.057_8;

const VWN5_AA: f64 = -1.0 / (6.0 * PI * PI);
const VWN5_X0A: f64 = -0.004_758_4;
const VWN5_BA: f64 = 1.131_07;
const VWN5_CA: f64 = 13.004_5;

/// Exchange-correlation functional family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XcFunctional {
    /// Slater exchange + VWN5 Ceperley–Alder correlation (LDA, `c_HF = 0.0`).
    Svwn5,
    /// Perdew–Burke–Ernzerhof 1996 GGA (`c_HF = 0.0`).
    Pbe,
    /// Hybrid PBE0 (`0.25 HF + 0.75 PBE_x + PBE_c`, `c_HF = 0.25`).
    Pbe0,
}

impl XcFunctional {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Svwn5 => "svwn5",
            Self::Pbe => "pbe",
            Self::Pbe0 => "pbe0",
        }
    }

    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Svwn5 => "SVWN5",
            Self::Pbe => "PBE",
            Self::Pbe0 => "PBE0",
        }
    }

    #[must_use]
    pub const fn hf_exchange_frac(self) -> f64 {
        match self {
            Self::Svwn5 | Self::Pbe => 0.0,
            Self::Pbe0 => 0.25,
        }
    }

    #[must_use]
    pub const fn is_gga(self) -> bool {
        matches!(self, Self::Pbe | Self::Pbe0)
    }

    #[must_use]
    pub const fn sie_caveat(self) -> &'static str {
        match self {
            Self::Svwn5 => {
                "LDA (SVWN5) suffers severe self-interaction error and systematically overbinds covalent bonds / underestimates barriers; use PBE or hybrid PBE0 for reaction energetics."
            }
            Self::Pbe => {
                "Semi-local GGA (PBE) exhibits self-interaction error that typically underestimates reaction barriers by ~10-25 kJ/mol (e.g. H2+F, gas-phase SN2); compare with hybrid PBE0."
            }
            Self::Pbe0 => {
                "Hybrid PBE0 (25% exact HF exchange) reduces semi-local self-interaction error on barriers, though residual basis-set and correlation errors remain (Estimated only)."
            }
        }
    }
}

/// Restricted vs Unrestricted Kohn–Sham spin treatment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DftMethod {
    /// Closed-shell Restricted Kohn–Sham (`spin_2s == 0`).
    Rks,
    /// Open- or broken-symmetry Unrestricted Kohn–Sham.
    Uks,
}

impl DftMethod {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rks => "rks",
            Self::Uks => "uks",
        }
    }
}

/// Pointwise spin-polarized XC energy density `e_xc = rho * eps_xc` and exact first derivatives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct XcPoint {
    /// Energy density per unit volume `e_xc = (rho_a + rho_b) * eps_xc` [E_h / a_0^3].
    pub e_xc: f64,
    /// `∂e_xc / ∂rho_alpha` [E_h].
    pub v_rho_a: f64,
    /// `∂e_xc / ∂rho_beta` [E_h].
    pub v_rho_b: f64,
    /// `∂e_xc / ∂gamma_aa` where `gamma_aa = |∇rho_alpha|^2`.
    pub v_gamma_aa: f64,
    /// `∂e_xc / ∂gamma_ab` where `gamma_ab = ∇rho_alpha · ∇rho_beta`.
    pub v_gamma_ab: f64,
    /// `∂e_xc / ∂gamma_bb` where `gamma_bb = |∇rho_beta|^2`.
    pub v_gamma_bb: f64,
}

#[inline]
fn spin_interp_f(zeta: f64) -> (f64, f64) {
    let two_cbrt = 2.0_f64.cbrt();
    let f_denom = 2.0 * (two_cbrt - 1.0);
    let zp = (1.0 + zeta).max(0.0);
    let zm = (1.0 - zeta).max(0.0);
    let zp13 = zp.cbrt();
    let zm13 = zm.cbrt();
    let f = (zp * zp13 + zm * zm13 - 2.0) / f_denom;
    let df = (4.0 / 3.0) * (zp13 - zm13) / f_denom;
    (f, df)
}

#[inline]
fn vwn_aux(x: f64, a: f64, x0: f64, b: f64, c: f64) -> (f64, f64) {
    let xx = x * x + b * x + c;
    let xx0 = x0 * x0 + b * x0 + c;
    let q = (4.0 * c - b * b).sqrt();
    let t_atan = (q / (2.0 * x + b)).atan();
    let dx0 = x - x0;
    let val = a
        * (((x * x) / xx).ln() + (2.0 * b / q) * t_atan
            - (b * x0 / xx0) * (((dx0 * dx0) / xx).ln() + (2.0 * (b + 2.0 * x0) / q) * t_atan));
    // Exact algebraic simplification of dF/dx (pole-free because x0 < 0 and x > 0).
    let dval_dx = (2.0 * a / xx) * (c / x - b * x0 / dx0);
    (val, dval_dx)
}

#[inline]
fn pw92_g(rs: f64, a: f64, a1: f64, b1: f64, b2: f64, b3: f64, b4: f64) -> (f64, f64) {
    let sr = rs.sqrt();
    let q0 = -2.0 * a * (1.0 + a1 * rs);
    let dq0 = -2.0 * a * a1;
    let q1 = 2.0 * a * sr * (b1 + sr * (b2 + sr * (b3 + sr * b4)));
    let dq1 = a * (b1 / sr + 2.0 * b2 + 3.0 * b3 * sr + 4.0 * b4 * rs);
    let q2 = (1.0 / q1).ln_1p();
    let dq2 = -dq1 / (q1 * (q1 + 1.0));
    (q0 * q2, dq0 * q2 + q0 * dq2)
}

/// PW92 LSDA correlation energy per electron `eps_c` and partial derivatives `(∂/∂rho, ∂/∂zeta)`.
/// Uses the exact published `PBE.asc` / Perdew–Wang (1992) high-precision `A` constants
/// (`A_p = 0.0310907`, `A_f = 0.01554535`, `A_a = 0.0168869`, matching `libxc` `LDA_C_PW_MOD`).
#[inline]
fn pw92_lsda(rho: f64, zeta: f64) -> (f64, f64, f64) {
    let rs = (3.0 / (4.0 * PI)).cbrt() / rho.cbrt();
    let a_p = 0.031_090_7;
    let a_f = 0.015_545_35;
    let a_a = 0.016_886_9;
    let (ep, dep) = pw92_g(rs, a_p, 0.213_70, 7.595_7, 3.587_6, 1.638_2, 0.492_94);
    let (ef, def) = pw92_g(rs, a_f, 0.205_48, 14.118_9, 6.197_7, 3.366_2, 0.625_17);
    let (ac, dac) = pw92_g(rs, a_a, 0.111_25, 10.357, 3.623_1, 0.880_26, 0.496_71);
    let (fz, dfz) = spin_interp_f(zeta);
    let inv_fdd0 = 9.0 * (2.0_f64.cbrt() - 1.0) * 0.25;
    let z3 = zeta * zeta * zeta;
    let z4 = z3 * zeta;
    let omz4 = 1.0 - z4;
    // Note: ac = G(rs; +1/(6 pi^2)) < 0, so -ac > 0 interpolates eps_c upward toward ef.
    let ec = ep - ac * inv_fdd0 * fz * omz4 + (ef - ep) * fz * z4;
    let dec_drs = dep - dac * inv_fdd0 * fz * omz4 + (def - dep) * fz * z4;
    let dec_drho = dec_drs * (-rs / (3.0 * rho));
    let dec_dz =
        -ac * inv_fdd0 * (dfz * omz4 - 4.0 * fz * z3) + (ef - ep) * (dfz * z4 + 4.0 * fz * z3);
    (ec, dec_drho, dec_dz)
}

/// Evaluate spin-polarized Dirac–Slater exchange + VWN5 correlation at `(rho_a, rho_b)`.
#[inline]
#[must_use]
pub fn eval_svwn5_point(rho_a: f64, rho_b: f64) -> XcPoint {
    if !rho_a.is_finite() || !rho_b.is_finite() {
        return XcPoint::default();
    }
    let ra = rho_a.max(0.0);
    let rb = rho_b.max(0.0);
    let rho = ra + rb;
    if !rho.is_finite() || rho < XC_RHO_FLOOR {
        return XcPoint::default();
    }
    let cx_slater = 0.75 * (3.0 / PI).cbrt();
    let c_spin = 2.0_f64.cbrt() * cx_slater;
    let ra13 = if ra > 0.0 { ra.cbrt() } else { 0.0 };
    let rb13 = if rb > 0.0 { rb.cbrt() } else { 0.0 };
    let ex = -c_spin * (ra * ra13 + rb * rb13);
    let vxa = -(4.0 / 3.0) * c_spin * ra13;
    let vxb = -(4.0 / 3.0) * c_spin * rb13;

    let rs = (3.0 / (4.0 * PI)).cbrt() / rho.cbrt();
    let x = rs.sqrt();
    let zeta = ((ra - rb) / rho).clamp(-1.0, 1.0);

    let (ep, dep_dx) = vwn_aux(x, VWN5_AP, VWN5_X0P, VWN5_BP, VWN5_CP);
    let (ef, def_dx) = vwn_aux(x, VWN5_AF, VWN5_X0F, VWN5_BF, VWN5_CF);
    let (ac, dac_dx) = vwn_aux(x, VWN5_AA, VWN5_X0A, VWN5_BA, VWN5_CA);

    let (fz, dfz) = spin_interp_f(zeta);
    let inv_fdd0 = 9.0 * (2.0_f64.cbrt() - 1.0) * 0.25;
    let z3 = zeta * zeta * zeta;
    let z4 = z3 * zeta;
    let omz4 = 1.0 - z4;
    let ec_u = ep + ac * inv_fdd0 * fz * omz4 + (ef - ep) * fz * z4;
    let dec_dx = dep_dx + dac_dx * inv_fdd0 * fz * omz4 + (def_dx - dep_dx) * fz * z4;
    let dec_drho = dec_dx * (-x / (6.0 * rho));
    let dec_dz =
        ac * inv_fdd0 * (dfz * omz4 - 4.0 * fz * z3) + (ef - ep) * (dfz * z4 + 4.0 * fz * z3);

    let ec = rho * ec_u;
    let base = ec_u + rho * dec_drho;
    XcPoint {
        e_xc: ex + ec,
        v_rho_a: vxa + base + (1.0 - zeta) * dec_dz,
        v_rho_b: vxb + base - (1.0 + zeta) * dec_dz,
        v_gamma_aa: 0.0,
        v_gamma_ab: 0.0,
        v_gamma_bb: 0.0,
    }
}

/// Single spin-channel PBE96 exchange via exact spin-scaling `0.5 * e_x^{unpol}(2 r_s, 4 g_ss)`.
/// Returns `(e_x_s, ∂e/∂r_s, ∂e/∂g_ss)` with overflow-safe large-`s²` asymptotics.
#[inline]
fn pbe_exchange_spin(r_s: f64, g_ss: f64) -> (f64, f64, f64) {
    if !r_s.is_finite() || r_s < 0.5 * XC_RHO_FLOOR {
        return (0.0, 0.0, 0.0);
    }
    let n = 2.0 * r_s;
    let g = if g_ss.is_nan() {
        0.0
    } else if g_ss == f64::INFINITY {
        f64::INFINITY
    } else {
        g_ss.max(0.0) * 4.0
    };
    let n13 = n.cbrt();
    let cx = 0.75 * (3.0 / PI).cbrt();
    let ex_u = -cx * n * n13;
    let dex_u_dn = -(4.0 / 3.0) * cx * n13;
    let kf = (3.0 * PI * PI * n).cbrt();
    let denom_s2 = 4.0 * kf * kf * n * n;
    let s2 = g / denom_s2;

    let (fx, dfx_ds2, s2_dfx) = if !s2.is_finite() || s2 > 1.0e12 {
        let inv = if s2.is_finite() { 1.0 / s2 } else { 0.0 };
        let ratio = PBE_KAPPA / PBE_MU;
        let d = 1.0 + ratio * inv;
        let fx_v = 1.0 + PBE_KAPPA - PBE_KAPPA * ratio * inv / d;
        let s2_df = PBE_KAPPA * ratio * inv / (d * d);
        (fx_v, s2_df * inv, s2_df)
    } else {
        let mk = PBE_MU / PBE_KAPPA;
        let u = 1.0 + mk * s2;
        let fx_v = 1.0 + PBE_MU * s2 / u;
        let df = PBE_MU / (u * u);
        (fx_v, df, s2 * df)
    };

    let e_unpol = ex_u * fx;
    let de_dn = dex_u_dn * fx + ex_u * (-(8.0 / 3.0) * s2_dfx / n);
    let de_dg = ex_u * dfx_ds2 / denom_s2;
    (0.5 * e_unpol, de_dn, 2.0 * de_dg)
}

/// Evaluate spin-polarized PBE (or PBE0 when `hf_frac = 0.25`) XC energy density and derivatives.
/// Note: returns only the DFT portion (`(1 - hf_frac) E_x^{PBE} + E_c^{PBE}`); exact HF exchange
/// is added separately in the hybrid Kohn–Sham Fock matrix.
#[inline]
#[must_use]
pub fn eval_pbe_point(
    rho_a: f64,
    rho_b: f64,
    gamma_aa: f64,
    gamma_ab: f64,
    gamma_bb: f64,
    hf_frac: f64,
) -> XcPoint {
    if !rho_a.is_finite() || !rho_b.is_finite() || !hf_frac.is_finite() {
        return XcPoint::default();
    }
    let ra = rho_a.max(0.0);
    let rb = rho_b.max(0.0);
    let rho = ra + rb;
    if !rho.is_finite() || rho < XC_RHO_FLOOR {
        return XcPoint::default();
    }

    let xw = 1.0 - hf_frac;
    let (exa, vxa_raw, vgaa_x_raw) = pbe_exchange_spin(ra, gamma_aa);
    let (exb, vxb_raw, vgbb_x_raw) = pbe_exchange_spin(rb, gamma_bb);
    let ex = xw * (exa + exb);
    let vxa = xw * vxa_raw;
    let vxb = xw * vxb_raw;
    let vgaa_x = xw * vgaa_x_raw;
    let vgbb_x = xw * vgbb_x_raw;

    let zeta = ((ra - rb) / rho).clamp(-1.0, 1.0);
    // Use commutative (gamma_aa + gamma_bb) + 2*gamma_ab so spin-flip symmetry is bitwise exact.
    let g_sum = (gamma_aa + gamma_bb) + 2.0 * gamma_ab;
    let gamma = if g_sum.is_nan() {
        0.0
    } else if g_sum == f64::INFINITY {
        f64::INFINITY
    } else {
        g_sum.max(0.0)
    };
    let (ec_u, dec_drho, dec_dz) = pw92_lsda(rho, zeta);

    let zp = (1.0 + zeta).max(0.0);
    let zm = (1.0 - zeta).max(0.0);
    let zp13 = zp.cbrt();
    let zm13 = zm.cbrt();
    let zp23 = zp13 * zp13;
    let zm23 = zm13 * zm13;
    let phi = 0.5 * (zp23 + zm23);
    let phi2 = phi * phi;
    let phi3 = phi2 * phi;

    // Singularity-free majority-spin combinations:
    //   (1 - zeta) * dphi/dzeta = (1/3) * (zm / zp^(1/3) - zm^(2/3))
    //  -(1 + zeta) * dphi/dzeta = -(1/3) * (zp^(2/3) - zp / zm^(1/3))
    // Guard minority reciprocal cube root so exact zeta = +-1 produces zero Inf/NaN.
    let inv_zp13 = if zp > 1.0e-24 { 1.0 / zp13 } else { 0.0 };
    let inv_zm13 = if zm > 1.0e-24 { 1.0 / zm13 } else { 0.0 };
    let omz_dphi = (1.0 / 3.0) * (zm * inv_zp13 - zm23);
    let neg_opz_dphi = -(1.0 / 3.0) * (zp23 - zp * inv_zm13);

    let kf = (3.0 * PI * PI * rho).cbrt();
    let ks2 = 4.0 * kf / PI;
    let denom_t2 = 4.0 * phi2 * ks2 * rho * rho;
    let t2 = gamma / denom_t2;
    let bg = PBE_BETA / PBE_GAMMA;
    let gp3 = PBE_GAMMA * phi3;
    let arg = -ec_u / gp3;

    let (h_val, dh_dt2, t2_dh_dt2, dh_dphi, dh_dec) = if arg > 500.0 {
        if !t2.is_finite() {
            (-ec_u, 0.0, 0.0, 0.0, -1.0)
        } else {
            let q_val = bg * t2;
            let ln_q = q_val.ln_1p();
            let inv_1pq = 1.0 / (1.0 + q_val);
            let dt2 = gp3 * bg * inv_1pq;
            (gp3 * ln_q, dt2, gp3 * q_val * inv_1pq, 3.0 * PBE_GAMMA * phi2 * ln_q, 0.0)
        }
    } else if arg < 1.0e-14 {
        (0.0, 0.0, 0.0, 0.0, 0.0)
    } else {
        let w = arg.exp_m1();
        let a_val = bg / w;
        let at2 = a_val * t2;
        if !at2.is_finite() || at2 > 1.0e8 {
            // Overflow-safe large-gradient limit: H -> -ec_u cleanly (total e_c -> 0).
            let inv = if at2.is_finite() { 1.0 / at2 } else { 0.0 };
            let den_s = 1.0 + inv + inv * inv;
            let q_val = w * (1.0 + inv) / den_s;
            let ln_q = q_val.ln_1p();
            let inv_1pq = 1.0 / (1.0 + q_val);
            let den_s2 = den_s * den_s;
            let t2_dt2 = gp3 * inv_1pq * w * (inv + 2.0) * inv * inv / den_s2;
            let dt2 = if t2 > 0.0 && t2.is_finite() { t2_dt2 / t2 } else { 0.0 };
            // t2^2 * d(frac)/d(at2) = -(1 / a^2) * (1 + 2 inv) / den_s^2
            let dh_da_times_a = -gp3 * inv_1pq * w * (1.0 + 2.0 * inv) / den_s2;
            let dh_darg = dh_da_times_a * (-(1.0 + w) / w);
            let d_ec = dh_darg * (-1.0 / gp3);
            let d_phi = 3.0 * PBE_GAMMA * phi2 * ln_q + dh_darg * (-3.0 * arg / phi);
            (gp3 * ln_q, dt2, t2_dt2, d_phi, d_ec)
        } else {
            let num = 1.0 + at2;
            let den = num + at2 * at2;
            let q_val = bg * t2 * (num / den);
            let ln_q = q_val.ln_1p();
            let inv_1pq = 1.0 / (1.0 + q_val);
            let den2 = den * den;
            let dt2 = gp3 * inv_1pq * bg * (1.0 + 2.0 * at2) / den2;
            let dfrac_dat2 = -at2 * (2.0 + at2) / den2;
            let dh_da = gp3 * inv_1pq * bg * t2 * t2 * dfrac_dat2;
            let da_darg = -a_val * (1.0 + w) / w;
            let dh_darg = dh_da * da_darg;
            let d_ec = dh_darg * (-1.0 / gp3);
            let d_phi = 3.0 * PBE_GAMMA * phi2 * ln_q + dh_darg * (-3.0 * arg / phi);
            (gp3 * ln_q, dt2, t2 * dt2, d_phi, d_ec)
        }
    };

    let dh_drho_tot = dh_dec * dec_drho - (7.0 / 3.0) * t2_dh_dt2 / rho;
    let d_phi_eff = dh_dphi - 2.0 * t2_dh_dt2 / phi;
    let dh_dg = dh_dt2 / denom_t2;

    let ec_tot_u = ec_u + h_val;
    let ec = rho * ec_tot_u;
    let base = ec_tot_u + rho * (dec_drho + dh_drho_tot);
    let dec_dz_scaled = (1.0 + dh_dec) * dec_dz;
    let vca = base + (1.0 - zeta) * dec_dz_scaled + d_phi_eff * omz_dphi;
    let vcb = base - (1.0 + zeta) * dec_dz_scaled + d_phi_eff * neg_opz_dphi;
    let vg_c = rho * dh_dg;

    XcPoint {
        e_xc: ex + ec,
        v_rho_a: vxa + vca,
        v_rho_b: vxb + vcb,
        v_gamma_aa: vgaa_x + vg_c,
        v_gamma_ab: 2.0 * vg_c,
        v_gamma_bb: vgbb_x + vg_c,
    }
}

/// Dispatch pointwise XC evaluation for any [`XcFunctional`].
#[inline]
#[must_use]
pub fn eval_xc_point(
    func: XcFunctional,
    rho_a: f64,
    rho_b: f64,
    gamma_aa: f64,
    gamma_ab: f64,
    gamma_bb: f64,
) -> XcPoint {
    match func {
        XcFunctional::Svwn5 => eval_svwn5_point(rho_a, rho_b),
        XcFunctional::Pbe => eval_pbe_point(rho_a, rho_b, gamma_aa, gamma_ab, gamma_bb, 0.0),
        XcFunctional::Pbe0 => eval_pbe_point(rho_a, rho_b, gamma_aa, gamma_ab, gamma_bb, 0.25),
    }
}

// ---------------------------------------------------------------------------
// Becke–Lebedev molecular quadrature grid (reusing fsci_integrate::lebedev)
// ---------------------------------------------------------------------------

/// Radial quadrature coordinate mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadialScheme {
    /// Treutler–Ahlrichs M4 (1995, *JCP* 102:346, eq. 19; default, matches PySCF).
    TreutlerAhlrichsM4,
    /// Mura–Knowles log radial mapping (`m = 3`, 1996, *JCP* 104:9848).
    MuraKnowles,
}

impl RadialScheme {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TreutlerAhlrichsM4 => "treutler-ahlrichs-m4",
            Self::MuraKnowles => "mura-knowles-m3",
        }
    }
}

/// Standard `(n_radial, lebedev_order)` Becke–Lebedev grid presets.
///
/// NOTE: `lebedev_order` is the algebraic polynomial degree accepted by
/// `fsci_integrate::lebedev::lebedev_rule`, NOT the angular point count
/// (`5 -> 14`, `17 -> 110`, `23 -> 194`, `29 -> 302`, `35 -> 434`, `41 -> 590`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridPreset {
    /// Deliberately under-resolved `(10, 14)` (`order = 5`) control grid for testing `ΔN_e` warnings.
    TinyControl,
    /// `(50, 110)` (`order = 17`) fast exploratory grid.
    Coarse,
    /// `(75, 590)` (`order = 41`) production default (`|ΔN_e| < 1e-5`, `< 1e-6 Ha`, matches PySCF level 4 angular density).
    Medium,
    /// `(99, 770)` (`order = 47`) high-accuracy benchmark grid (`|ΔN_e| < 1e-7`, `< 1e-7 Ha`).
    Fine,
    /// User-specified radial shells and Lebedev algebraic polynomial degree.
    Custom { n_radial: usize, lebedev_order: i64 },
}

impl GridPreset {
    #[must_use]
    pub const fn params(self) -> (usize, i64) {
        match self {
            Self::TinyControl => (10, 5),
            Self::Coarse => (50, 17),
            Self::Medium => (75, 41),
            Self::Fine => (99, 47),
            Self::Custom {
                n_radial,
                lebedev_order,
            } => (n_radial, lebedev_order),
        }
    }

    #[must_use]
    pub const fn nelec_warn_thresh(self) -> f64 {
        match self {
            Self::Fine => 1.0e-7,
            Self::Medium => 1.0e-5,
            Self::Coarse | Self::TinyControl | Self::Custom { .. } => 1.0e-4,
        }
    }

    /// Recommended weight-pruning cutoff (`1e-14` on `Fine` so period-3 cores like `Cl`
    /// with `ρ ~ 3000 e/a0^3` stay well under `|ΔN_e| < 1e-7`; `1e-13` elsewhere).
    #[must_use]
    pub const fn default_prune_tol(self) -> f64 {
        match self {
            Self::Fine => 1.0e-14,
            Self::TinyControl | Self::Coarse | Self::Medium | Self::Custom { .. } => {
                DEFAULT_GRID_PRUNE_TOL
            }
        }
    }
}

/// Published Treutler–Ahlrichs M4 radial scale parameter `xi` [Bohr] for `H..Ar` (Table 1, JCP 1995).
#[inline]
fn treutler_ahlrichs_xi(z: u8) -> f64 {
    match z {
        1 => 0.8,
        2 => 0.9,
        3 => 1.8,
        4 => 1.4,
        5 => 1.3,
        6 => 1.1,
        7..=10 => 0.9,
        11 => 1.4,
        12 | 13 => 1.3,
        14 => 1.2,
        15 => 1.1,
        16..=18 => 1.0,
        _ => 1.0,
    }
}

/// Published Bragg–Slater empirical covalent radii [Å] for `H..Ar` (Slater 1964, JCP 41:3199;
/// Becke 1988, JCP 88:2547; ratios are dimensionless).
#[inline]
fn bragg_slater_radius_ang(z: u8) -> f64 {
    match z {
        1 | 2 => 0.35,
        3 => 1.45,
        4 => 1.05,
        5 => 0.85,
        6 => 0.70,
        7 => 0.65,
        8 => 0.60,
        9 | 10 => 0.50,
        11 => 1.80,
        12 => 1.50,
        13 => 1.25,
        14 => 1.10,
        15..=18 => 1.00,
        _ => 1.00,
    }
}

/// Build 1-D radial nodes `r_i` [Bohr] and spherical-volume radial weights `w_r_i = r_i² (dr/dx) w_x`
/// (excluding the `4π` angular factor, which `lebedev_rule` already includes).
#[must_use]
pub fn build_radial_grid(n_radial: usize, z: u8, scheme: RadialScheme) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(n_radial);
    match scheme {
        RadialScheme::TreutlerAhlrichsM4 => {
            // Treutler & Ahlrichs M4 (JCP 102:346, 1995, eq. 19) with Gauss-Chebyshev 2nd-kind
            // nodes x_i = cos(t_i), w_x = (pi / (n+1)) * sin(t_i) and cancellation-free half-angles.
            let xi = treutler_ahlrichs_xi(z);
            let scale = xi / LN_2;
            let alpha = 0.6_f64;
            let step = PI / ((n_radial + 1) as f64);
            for i in 0..n_radial {
                let t = ((i + 1) as f64) * step;
                let half_t = 0.5 * t;
                let cos_h = half_t.cos();
                let sin_h = half_t.sin();
                let one_p = 2.0 * cos_h * cos_h;
                let one_m = 2.0 * sin_h * sin_h;
                let ln_term = (one_p / one_m).ln_1p();
                let pow_a = one_p.powf(alpha);
                let r = scale * pow_a * ln_term;
                let dr_dx = scale * pow_a * (alpha * ln_term / one_p + 1.0 / one_m);
                let w_r = r * r * dr_dx * step * t.sin();
                if r.is_finite() && w_r.is_finite() && w_r > 0.0 {
                    out.push((r, w_r));
                }
            }
        }
        RadialScheme::MuraKnowles => {
            let alpha = match z {
                3 | 4 | 11 | 12 => 7.0,
                _ => 5.0,
            };
            let denom = (n_radial + 1) as f64;
            let inv_denom = 1.0 / denom;
            for i in 0..n_radial {
                let x = ((i + 1) as f64) * inv_denom;
                let x2 = x * x;
                let x3 = x2 * x;
                let omx3 = 1.0 - x3;
                let r = -alpha * (-x3).ln_1p();
                let dr_dx = 3.0 * alpha * x2 / omx3;
                let w_r = r * r * dr_dx * inv_denom;
                if r.is_finite() && w_r.is_finite() && w_r > 0.0 {
                    out.push((r, w_r));
                }
            }
        }
    }
    out
}

/// Smooth heteronuclear Voronoi cell shift `a_ij` using Treutler & Ahlrichs
/// (*J. Chem. Phys.* **102**, 346, 1995, Eq. 13: `chi = sqrt(R_i / R_j)`,
/// `a_ij = u / (u^2 - 1) = 0.25 * (1/chi - chi)` clamped to `[-0.5, 0.5]`),
/// antisymmetric (`a_ji = -a_ij`) and constant w.r.t. nuclear coordinates.
#[inline]
fn becke_a_ij(zi: u8, zj: u8) -> f64 {
    let ri = bragg_slater_radius_ang(zi);
    let rj = bragg_slater_radius_ang(zj);
    if (ri - rj).abs() < 1.0e-15 {
        return 0.0;
    }
    let chi = (ri / rj).sqrt();
    (0.25 * (1.0 / chi - chi)).clamp(-0.5, 0.5)
}

#[inline]
fn becke_step_k3(nu: f64) -> (f64, f64) {
    let n = nu.clamp(-1.0, 1.0);
    let p1 = n * (1.5 - 0.5 * n * n);
    let p2 = p1 * (1.5 - 0.5 * p1 * p1);
    let p3 = p2 * (1.5 - 0.5 * p2 * p2);
    let s = 0.5 * (1.0 - p3);
    let dp = 1.5 * (1.0 - n * n) * 1.5 * (1.0 - p1 * p1) * 1.5 * (1.0 - p2 * p2);
    (s, -0.5 * dp)
}

/// Evaluate the Becke (1988) `k = 3` normalized partition weight `w_host(r)` for a grid point
/// `r = R_host + offset` attached to atom `host`.
#[must_use]
pub fn becke_weight(atoms: &[(u8, [f64; 3])], host: usize, r: [f64; 3]) -> f64 {
    let n = atoms.len();
    if n == 0 || host >= n {
        return 0.0;
    }
    if n == 1 {
        return 1.0;
    }
    let mut dist = vec![0.0_f64; n];
    for (a, &(_, ra)) in atoms.iter().enumerate() {
        let dx = r[0] - ra[0];
        let dy = r[1] - ra[1];
        let dz = r[2] - ra[2];
        dist[a] = (dx * dx + dy * dy + dz * dz).sqrt();
    }
    let mut p_vals = vec![1.0_f64; n];
    for a in 0..n {
        let (za, ra) = atoms[a];
        for b in (a + 1)..n {
            let (zb, rb) = atoms[b];
            let rab = ((ra[0] - rb[0]).powi(2) + (ra[1] - rb[1]).powi(2) + (ra[2] - rb[2]).powi(2))
                .sqrt();
            if rab < 1.0e-15 {
                continue;
            }
            let mu = (dist[a] - dist[b]) / rab;
            let a_ab = becke_a_ij(za, zb);
            let nu_ab = mu + a_ab * (1.0 - mu * mu);
            let (s_ab, _) = becke_step_k3(nu_ab);
            // Note: mu_ba = -mu, a_ba = -a_ab => nu_ba = -nu_ab => s_ba = 1 - s_ab identically!
            p_vals[a] *= s_ab;
            p_vals[b] *= 1.0 - s_ab;
        }
    }
    let sum_p: f64 = p_vals.iter().sum();
    if sum_p > 0.0 { p_vals[host] / sum_p } else { 0.0 }
}

/// Evaluate Becke `k = 3` weight `w_host` AND exact analytic rigid-host nuclear gradient
/// `dw_host / dR_c` (`c = 0..n_atoms`, where the grid point moves rigidly as `r = R_host + u_g`).
///
/// Satisfies exact translational sum rule `sum_c (dw_host / dR_c) == [0, 0, 0]` to machine
/// precision; uses prefix/suffix products so `s_ab == 0` never introduces `0 / 0` `NaN`.
/// Designed for direct reuse by `FW-54.07` DFT analytic nuclear gradients.
#[must_use]
pub fn becke_weight_and_grad(
    atoms: &[(u8, [f64; 3])],
    host: usize,
    r: [f64; 3],
) -> (f64, Vec<[f64; 3]>) {
    let n = atoms.len();
    if n == 0 || host >= n {
        return (0.0, vec![[0.0; 3]; n]);
    }
    if n == 1 {
        return (1.0, vec![[0.0; 3]; 1]);
    }
    let mut dist = vec![0.0_f64; n];
    let mut r_vec = vec![[0.0_f64; 3]; n];
    for (a, &(_, ra)) in atoms.iter().enumerate() {
        let d = [r[0] - ra[0], r[1] - ra[1], r[2] - ra[2]];
        dist[a] = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        r_vec[a] = d;
    }

    let mut s_mat = vec![1.0_f64; n * n];
    let mut ds_dmu_mat = vec![0.0_f64; n * n];
    let mut rab_mat = vec![0.0_f64; n * n];
    let mut mu_mat = vec![0.0_f64; n * n];
    for a in 0..n {
        let (za, ra) = atoms[a];
        for b in (a + 1)..n {
            let (zb, rb) = atoms[b];
            let rab = ((ra[0] - rb[0]).powi(2) + (ra[1] - rb[1]).powi(2) + (ra[2] - rb[2]).powi(2))
                .sqrt();
            if rab < 1.0e-15 {
                continue;
            }
            let mu = (dist[a] - dist[b]) / rab;
            let a_ab = becke_a_ij(za, zb);
            let nu = mu + a_ab * (1.0 - mu * mu);
            let (s_ab, ds_dnu) = becke_step_k3(nu);
            let dnu_dmu = 1.0 - 2.0 * a_ab * mu;
            let ds_dmu = ds_dnu * dnu_dmu;
            s_mat[a * n + b] = s_ab;
            s_mat[b * n + a] = 1.0 - s_ab;
            ds_dmu_mat[a * n + b] = ds_dmu;
            // d(s_ba)/d(mu_ba) = d(1 - s_ab)/d(-mu_ab) = +ds_dmu_ab!
            ds_dmu_mat[b * n + a] = ds_dmu;
            rab_mat[a * n + b] = rab;
            rab_mat[b * n + a] = rab;
            mu_mat[a * n + b] = mu;
            mu_mat[b * n + a] = -mu;
        }
    }

    let mut p_vals = vec![1.0_f64; n];
    for (a, slot) in p_vals.iter_mut().enumerate() {
        let mut prod = 1.0;
        for b in 0..n {
            if a != b {
                prod *= s_mat[a * n + b];
            }
        }
        *slot = prod;
    }
    let sum_p: f64 = p_vals.iter().sum();
    if sum_p <= 0.0 {
        return (0.0, vec![[0.0; 3]; n]);
    }
    let w_host = p_vals[host] / sum_p;

    // Adjoint weights: dw_host / dP_a = (delta_{a,host} - w_host) / sum_p.
    let mut grad = vec![[0.0_f64; 3]; n];
    let mut pref = vec![1.0_f64; n + 1];
    let mut suff = vec![1.0_f64; n + 1];
    for a in 0..n {
        let dw_dpa = ((if a == host { 1.0 } else { 0.0 }) - w_host) / sum_p;
        if dw_dpa == 0.0 {
            continue;
        }
        pref[0] = 1.0;
        for b in 0..n {
            pref[b + 1] = pref[b] * if b == a { 1.0 } else { s_mat[a * n + b] };
        }
        suff[n] = 1.0;
        for b in (0..n).rev() {
            suff[b] = suff[b + 1] * if b == a { 1.0 } else { s_mat[a * n + b] };
        }
        let ra = atoms[a].1;
        for b in 0..n {
            if a == b {
                continue;
            }
            let rab = rab_mat[a * n + b];
            if rab < 1.0e-15 {
                continue;
            }
            let p_excl_b = pref[b] * suff[b + 1];
            let coeff = dw_dpa * p_excl_b * ds_dmu_mat[a * n + b] / rab;
            if coeff == 0.0 {
                continue;
            }
            let rb = atoms[b].1;
            let mu = mu_mat[a * n + b];
            // Fixed-r partial derivatives of mu_ab = (r_a - r_b) / R_ab:
            //   ∂mu_ab / ∂R_a = [ -(r - R_a)/r_a - mu * (R_a - R_b)/R_ab ] / R_ab
            //   ∂mu_ab / ∂R_b = [ +(r - R_b)/r_b + mu * (R_a - R_b)/R_ab ] / R_ab
            let u_ab = [
                (ra[0] - rb[0]) / rab,
                (ra[1] - rb[1]) / rab,
                (ra[2] - rb[2]) / rab,
            ];
            let inv_ra = if dist[a] > 1.0e-15 { 1.0 / dist[a] } else { 0.0 };
            let inv_rb = if dist[b] > 1.0e-15 { 1.0 / dist[b] } else { 0.0 };
            for k in 0..3 {
                let d_a = -r_vec[a][k] * inv_ra - mu * u_ab[k];
                let d_b = r_vec[b][k] * inv_rb + mu * u_ab[k];
                if a != host {
                    grad[a][k] += coeff * d_a;
                }
                if b != host {
                    grad[b][k] += coeff * d_b;
                }
            }
        }
    }
    // Translational invariance for rigid host-attached grid point r = R_host + u_g:
    //   dw_host / dR_host = -sum_{c != host} (∂w_host / ∂R_c).
    let mut sum_other = [0.0_f64; 3];
    for (c, g) in grad.iter().enumerate() {
        if c != host {
            sum_other[0] += g[0];
            sum_other[1] += g[1];
            sum_other[2] += g[2];
        }
    }
    grad[host] = [-sum_other[0], -sum_other[1], -sum_other[2]];
    (w_host, grad)
}

/// Pruned Becke–Lebedev molecular quadrature grid stored in structure-of-arrays layout.
#[derive(Clone, Debug)]
pub struct MolecularGrid {
    pub preset: GridPreset,
    pub radial_scheme: RadialScheme,
    pub n_radial: usize,
    pub lebedev_order: i64,
    pub n_angular: usize,
    pub prune_tol: f64,
    pub n_unpruned: usize,
    pub label: String,
    /// Cartesian grid coordinates `[x, y, z]` in Bohr (`a_0`).
    pub coords: Vec<[f64; 3]>,
    /// Combined quadrature weight `w_g = w_becke * w_radial * w_lebedev` (already includes `4π`).
    pub weights: Vec<f64>,
    /// Index of the host atom (`0..atoms.len()`) to which each grid point belongs.
    pub host_atoms: Vec<usize>,
    /// Unpartitioned atomic radial*angular weight `w_radial * w_lebedev` (for `FW-54.07` weight grads).
    pub raw_atomic_weights: Vec<f64>,
}

impl MolecularGrid {
    /// Number of retained (post-pruning) grid points.
    #[must_use]
    pub fn len(&self) -> usize {
        self.weights.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.weights.is_empty()
    }
}

/// Build a pruned Becke–Lebedev molecular grid reusing `fsci_integrate::lebedev::lebedev_rule`.
pub fn build_molecular_grid(
    atoms: &[(u8, [f64; 3])],
    preset: GridPreset,
    radial_scheme: RadialScheme,
    prune_tol: f64,
) -> Result<MolecularGrid, ScfError> {
    if atoms.is_empty() {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "cannot build molecular quadrature grid for empty atom list",
            "Provide at least one atom.",
        ));
    }
    for (i, &(z, xyz)) in atoms.iter().enumerate() {
        if z == 0 || z > 18 {
            return Err(ScfError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("atom {i} has unsupported atomic number Z={z} for H..Ar molecular grid"),
                "Restrict grid atoms to H..Ar (Z=1..=18).",
            ));
        }
        if !xyz.iter().all(|v| v.is_finite()) {
            return Err(ScfError::new(
                "FCHEM-NUM-INVALID",
                format!("atom {i} has non-finite Bohr coordinate in build_molecular_grid"),
                "Provide finite Bohr coordinates.",
            ));
        }
    }
    if !prune_tol.is_finite() || prune_tol < 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("invalid grid prune_tol={prune_tol}"),
            "Use a finite non-negative prune tolerance (default 1e-13).",
        ));
    }
    let (n_radial, lebedev_order) = preset.params();
    if n_radial == 0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "n_radial must be >= 1",
            "Use a standard GridPreset (Coarse/Medium/Fine) or n_radial >= 10.",
        ));
    }
    let leb = lebedev_rule(lebedev_order).map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "unsupported Lebedev polynomial order {lebedev_order} (NOTE: pass algebraic degree e.g. 17/23/29/35/41, not point count): {e:?}"
            ),
            "Pass a valid Lebedev algebraic polynomial order (5, 17, 23, 29, 35, 41, ...).",
        )
    })?;
    let n_angular = leb.points.len();
    const MAX_UNPRUNED_GRID_PTS: usize = 20_000_000;
    let n_unpruned = atoms
        .len()
        .checked_mul(n_radial)
        .and_then(|v| v.checked_mul(n_angular))
        .ok_or_else(|| {
            ScfError::new(
                "FCHEM-RUNG-CAPACITY-EXCEEDED",
                "molecular quadrature grid point count overflow",
                "Use standard Coarse/Medium/Fine grid presets within RULE 1.1 memory budget.",
            )
        })?;
    if n_unpruned > MAX_UNPRUNED_GRID_PTS || n_radial >= usize::MAX / 2 {
        return Err(ScfError::new(
            "FCHEM-RUNG-CAPACITY-EXCEEDED",
            format!("unpruned grid size {n_unpruned} exceeds RULE 1.1 cap ({MAX_UNPRUNED_GRID_PTS})"),
            "Lower n_radial or Lebedev angular order.",
        ));
    }

    let mut coords = Vec::with_capacity(n_unpruned);
    let mut weights = Vec::with_capacity(n_unpruned);
    let mut host_atoms = Vec::with_capacity(n_unpruned);
    let mut raw_atomic_weights = Vec::with_capacity(n_unpruned);

    // Precompute radial rules per unique atomic number.
    let mut rad_cache: BTreeMap<u8, Vec<(f64, f64)>> = BTreeMap::new();
    for &(z, _) in atoms {
        rad_cache
            .entry(z)
            .or_insert_with(|| build_radial_grid(n_radial, z, radial_scheme));
    }

    for (host, &(z, center)) in atoms.iter().enumerate() {
        let rad = &rad_cache[&z];
        for &(r_rad, w_rad) in rad {
            let is_core = r_rad <= 0.05;
            for (&ang_pt, &w_ang) in leb.points.iter().zip(leb.weights.iter()) {
                let w_atom = w_rad * w_ang;
                if !is_core && w_atom < prune_tol {
                    continue;
                }
                let pt = [
                    center[0] + r_rad * ang_pt[0],
                    center[1] + r_rad * ang_pt[1],
                    center[2] + r_rad * ang_pt[2],
                ];
                let wb = becke_weight(atoms, host, pt);
                let w_tot = wb * w_atom;
                if (is_core && wb >= prune_tol && w_tot > 0.0) || w_tot >= prune_tol {
                    coords.push(pt);
                    weights.push(w_tot);
                    host_atoms.push(host);
                    raw_atomic_weights.push(w_atom);
                }
            }
        }
    }

    if weights.is_empty() {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("all {n_unpruned} grid points were pruned under prune_tol={prune_tol:.3e}"),
            "Lower grid_prune_tol (default 1e-13 for Medium, 1e-14 for Fine).",
        ));
    }

    Ok(MolecularGrid {
        preset,
        radial_scheme,
        n_radial,
        lebedev_order,
        n_angular,
        prune_tol,
        n_unpruned,
        label: format!("Becke({n_radial},{n_angular})"),
        coords,
        weights,
        host_atoms,
        raw_atomic_weights,
    })
}

// ---------------------------------------------------------------------------
// Prepared shells & cache-friendly batched AO / ∇AO evaluation
// ---------------------------------------------------------------------------

struct PreparedShell {
    ao_offset: usize,
    n_fn: usize,
    l: usize,
    angular: AngularConvention,
    center: [f64; 3],
    exponents: Vec<f64>,
    /// `norm_coeff[p] * (2 * alpha_p / pi)^(3/4) * (4 * alpha_p)^(L / 2)`.
    base_coeffs: Vec<f64>,
    cart_pow: Vec<[usize; 3]>,
    inv_sqrt_df: Vec<f64>,
    r_cut_sq: f64,
}

fn prepare_shells(basis: &MolecularBasis) -> Vec<PreparedShell> {
    let mut out = Vec::with_capacity(basis.shells.len());
    for ash in &basis.shells {
        let sh = &ash.shell;
        let l = sh.angular_momentum;
        let cart_pow = cart_powers(l);
        let inv_sqrt_df: Vec<f64> = cart_pow
            .iter()
            .map(|&[lx, ly, lz]| {
                let df = double_factorial_2l_minus_1(lx)
                    * double_factorial_2l_minus_1(ly)
                    * double_factorial_2l_minus_1(lz);
                1.0 / (df as f64).sqrt()
            })
            .collect();
        let mut base_coeffs = Vec::with_capacity(sh.exponents.len());
        let mut r_cut_sq = 0.0_f64;
        for (&alpha, &nc) in sh.exponents.iter().zip(sh.norm_coefficients.iter()) {
            let n_base = (2.0 * alpha / PI).powf(0.75) * (4.0 * alpha).powf(0.5 * (l as f64));
            let bc = nc * n_base;
            base_coeffs.push(bc);
            // Conservative Gaussian shell cutoff where primitive value and gradient are < 1e-14.
            let pref = (bc.abs() * (1.0 + 2.0 * alpha)).max(1.0);
            let target = (pref / 1.0e-15).ln().max(1.0);
            let mut r2 = target / alpha;
            if l > 0 {
                // One safety boost for polynomial factor r^(l + 1).
                let boost = ((l + 2) as f64) * 0.5 * r2.max(1.0).ln().max(0.0);
                r2 = (target + boost + 4.0) / alpha;
            }
            if r2 > r_cut_sq {
                r_cut_sq = r2;
            }
        }
        out.push(PreparedShell {
            ao_offset: ash.ao_offset,
            n_fn: sh.n_functions(),
            l,
            angular: sh.angular_convention,
            center: ash.center_bohr,
            exponents: sh.exponents.clone(),
            base_coeffs,
            cart_pow,
            inv_sqrt_df,
            r_cut_sq,
        });
    }
    out
}

/// Evaluate active AO values (and optionally `∇φ` for GGA) on a batch of grid points.
/// Output matrices have shape `n_pts x n_act` in row-major order.
struct AoBatch {
    act_to_ao: Vec<usize>,
    phi: Vec<f64>,
    gx: Vec<f64>,
    gy: Vec<f64>,
    gz: Vec<f64>,
}

fn eval_ao_batch(shells: &[PreparedShell], pts: &[[f64; 3]], need_grad: bool) -> AoBatch {
    let n_pts = pts.len();
    // Compute batch axis-aligned bounding box for ultra-fast shell screening.
    let mut bmin = [f64::INFINITY; 3];
    let mut bmax = [f64::NEG_INFINITY; 3];
    for p in pts {
        for k in 0..3 {
            if p[k] < bmin[k] {
                bmin[k] = p[k];
            }
            if p[k] > bmax[k] {
                bmax[k] = p[k];
            }
        }
    }

    let mut active_shells: Vec<usize> = Vec::with_capacity(shells.len());
    let mut act_to_ao: Vec<usize> = Vec::new();
    for (si, sh) in shells.iter().enumerate() {
        let mut d2 = 0.0_f64;
        for k in 0..3 {
            let c = sh.center[k];
            let dk = if c < bmin[k] {
                bmin[k] - c
            } else if c > bmax[k] {
                c - bmax[k]
            } else {
                0.0
            };
            d2 += dk * dk;
        }
        if d2 <= sh.r_cut_sq {
            active_shells.push(si);
            for m in 0..sh.n_fn {
                act_to_ao.push(sh.ao_offset + m);
            }
        }
    }

    let n_act = act_to_ao.len();
    let mut phi = vec![0.0_f64; n_pts * n_act];
    let (mut gx, mut gy, mut gz) = if need_grad {
        (
            vec![0.0_f64; n_pts * n_act],
            vec![0.0_f64; n_pts * n_act],
            vec![0.0_f64; n_pts * n_act],
        )
    } else {
        (Vec::new(), Vec::new(), Vec::new())
    };
    let sph_d = cart_to_sph_d();

    let mut col_off = 0usize;
    for &si in &active_shells {
        let sh = &shells[si];
        let l = sh.l;
        let is_sph_d = l == 2 && sh.angular == AngularConvention::Sph;
        for (g, p) in pts.iter().enumerate() {
            let dx = p[0] - sh.center[0];
            let dy = p[1] - sh.center[1];
            let dz = p[2] - sh.center[2];
            let r2 = dx * dx + dy * dy + dz * dz;
            if r2 > sh.r_cut_sq {
                continue;
            }
            let mut g0 = 0.0_f64;
            let mut g1 = 0.0_f64;
            if need_grad {
                for (&alpha, &bc) in sh.exponents.iter().zip(sh.base_coeffs.iter()) {
                    let e = bc * (-alpha * r2).exp();
                    g0 += e;
                    g1 -= 2.0 * alpha * e;
                }
            } else {
                for (&alpha, &bc) in sh.exponents.iter().zip(sh.base_coeffs.iter()) {
                    g0 += bc * (-alpha * r2).exp();
                }
            }
            let row = g * n_act + col_off;
            match l {
                0 => {
                    phi[row] = g0;
                    if need_grad {
                        gx[row] = dx * g1;
                        gy[row] = dy * g1;
                        gz[row] = dz * g1;
                    }
                }
                1 => {
                    phi[row] = dx * g0;
                    phi[row + 1] = dy * g0;
                    phi[row + 2] = dz * g0;
                    if need_grad {
                        gx[row] = g0 + dx * dx * g1;
                        gy[row] = dx * dy * g1;
                        gz[row] = dx * dz * g1;

                        gx[row + 1] = dy * dx * g1;
                        gy[row + 1] = g0 + dy * dy * g1;
                        gz[row + 1] = dy * dz * g1;

                        gx[row + 2] = dz * dx * g1;
                        gy[row + 2] = dz * dy * g1;
                        gz[row + 2] = g0 + dz * dz * g1;
                    }
                }
                2 => {
                    // Canonical descending order: [xx, xy, xz, yy, yz, zz].
                    let inv_s3 = sh.inv_sqrt_df[0]; // 1 / sqrt(3) for xx, yy, zz
                    let c_phi = [
                        inv_s3 * dx * dx * g0,
                        dx * dy * g0,
                        dx * dz * g0,
                        inv_s3 * dy * dy * g0,
                        dy * dz * g0,
                        inv_s3 * dz * dz * g0,
                    ];
                    if is_sph_d {
                        for (m, w) in sph_d.iter().enumerate() {
                            phi[row + m] = w[0] * c_phi[0]
                                + w[1] * c_phi[1]
                                + w[2] * c_phi[2]
                                + w[3] * c_phi[3]
                                + w[4] * c_phi[4]
                                + w[5] * c_phi[5];
                        }
                    } else {
                        phi[row..row + 6].copy_from_slice(&c_phi);
                    }
                    if need_grad {
                        let c_gx = [
                            inv_s3 * (2.0 * dx * g0 + dx * dx * dx * g1),
                            dy * (g0 + dx * dx * g1),
                            dz * (g0 + dx * dx * g1),
                            inv_s3 * dy * dy * dx * g1,
                            dy * dz * dx * g1,
                            inv_s3 * dz * dz * dx * g1,
                        ];
                        let c_gy = [
                            inv_s3 * dx * dx * dy * g1,
                            dx * (g0 + dy * dy * g1),
                            dx * dz * dy * g1,
                            inv_s3 * (2.0 * dy * g0 + dy * dy * dy * g1),
                            dz * (g0 + dy * dy * g1),
                            inv_s3 * dz * dz * dy * g1,
                        ];
                        let c_gz = [
                            inv_s3 * dx * dx * dz * g1,
                            dx * dy * dz * g1,
                            dx * (g0 + dz * dz * g1),
                            inv_s3 * dy * dy * dz * g1,
                            dy * (g0 + dz * dz * g1),
                            inv_s3 * (2.0 * dz * g0 + dz * dz * dz * g1),
                        ];
                        if is_sph_d {
                            for (m, w) in sph_d.iter().enumerate() {
                                gx[row + m] = w[0] * c_gx[0]
                                    + w[1] * c_gx[1]
                                    + w[2] * c_gx[2]
                                    + w[3] * c_gx[3]
                                    + w[4] * c_gx[4]
                                    + w[5] * c_gx[5];
                                gy[row + m] = w[0] * c_gy[0]
                                    + w[1] * c_gy[1]
                                    + w[2] * c_gy[2]
                                    + w[3] * c_gy[3]
                                    + w[4] * c_gy[4]
                                    + w[5] * c_gy[5];
                                gz[row + m] = w[0] * c_gz[0]
                                    + w[1] * c_gz[1]
                                    + w[2] * c_gz[2]
                                    + w[3] * c_gz[3]
                                    + w[4] * c_gz[4]
                                    + w[5] * c_gz[5];
                            }
                        } else {
                            gx[row..row + 6].copy_from_slice(&c_gx);
                            gy[row..row + 6].copy_from_slice(&c_gy);
                            gz[row..row + 6].copy_from_slice(&c_gz);
                        }
                    }
                }
                _ => {
                    assert!(
                        sh.angular == AngularConvention::Cart && sh.n_fn == sh.cart_pow.len(),
                        "eval_ao_batch: spherical shells with l > 2 are unsupported (got l={l})"
                    );
                    for (m, (&[lx, ly, lz], &scale)) in
                        sh.cart_pow.iter().zip(sh.inv_sqrt_df.iter()).enumerate()
                    {
                        let px = dx.powi(lx as i32);
                        let py = dy.powi(ly as i32);
                        let pz = dz.powi(lz as i32);
                        phi[row + m] = scale * px * py * pz * g0;
                        if need_grad {
                            let dpx = if lx > 0 {
                                (lx as f64) * dx.powi((lx - 1) as i32) * g0 + px * dx * g1
                            } else {
                                px * dx * g1
                            };
                            let dpy = if ly > 0 {
                                (ly as f64) * dy.powi((ly - 1) as i32) * g0 + py * dy * g1
                            } else {
                                py * dy * g1
                            };
                            let dpz = if lz > 0 {
                                (lz as f64) * dz.powi((lz - 1) as i32) * g0 + pz * dz * g1
                            } else {
                                pz * dz * g1
                            };
                            gx[row + m] = scale * dpx * py * pz;
                            gy[row + m] = scale * px * dpy * pz;
                            gz[row + m] = scale * px * py * dpz;
                        }
                    }
                }
            }
        }
        col_off += sh.n_fn;
    }

    AoBatch {
        act_to_ao,
        phi,
        gx,
        gy,
        gz,
    }
}

/// Output of integrating the XC energy and matrix on a [`MolecularGrid`].
#[derive(Clone, Debug)]
pub struct XcIntegration {
    pub e_xc_eh: f64,
    pub integrated_electrons: f64,
    pub v_xc_alpha: Vec<f64>,
    pub v_xc_beta: Vec<f64>,
}

fn integrate_xc_rks(
    shells: &[PreparedShell],
    grid: &MolecularGrid,
    n_ao: usize,
    p_tot: &[f64],
    func: XcFunctional,
    n_threads: usize,
) -> XcIntegration {
    let need_grad = func.is_gga();
    let n_pts = grid.len();
    let n_batches = n_pts.div_ceil(GRID_BATCH_SIZE);
    let n_buckets = FIXED_XC_BUCKETS.min(n_batches.max(1));
    let nt = n_threads.clamp(1, MAX_SCF_THREADS).min(n_buckets);

    let mut buckets: Vec<(f64, f64, Vec<f64>)> = (0..n_buckets)
        .map(|_| (0.0_f64, 0.0_f64, vec![0.0_f64; n_ao * n_ao]))
        .collect();

    let eval_bucket = |b_idx: usize, e_acc: &mut f64, ne_acc: &mut f64, m_acc: &mut [f64]| {
        let mut p_sub = Vec::new();
        let mut fp = Vec::new();
        let mut tmp = Vec::new();
        let mut m_sub = Vec::new();
        for batch_i in (b_idx..n_batches).step_by(n_buckets) {
            let start = batch_i * GRID_BATCH_SIZE;
            let end = (start + GRID_BATCH_SIZE).min(n_pts);
            let pts = &grid.coords[start..end];
            let wts = &grid.weights[start..end];
            let ao = eval_ao_batch(shells, pts, need_grad);
            let na = ao.act_to_ao.len();
            if na == 0 {
                continue;
            }
            let nb = pts.len();
            // Gather symmetric active sub-density P_sub (na x na).
            p_sub.resize(na * na, 0.0);
            for (r, &gr) in ao.act_to_ao.iter().enumerate() {
                let prow = &p_tot[gr * n_ao..];
                let drow = &mut p_sub[r * na..(r + 1) * na];
                for (c, &gc) in ao.act_to_ao.iter().enumerate() {
                    drow[c] = prow[gc];
                }
            }
            fp.resize(na, 0.0);
            tmp.resize(nb * na, 0.0);
            let mut any_sig = false;

            for g in 0..nb {
                let phi_g = &ao.phi[g * na..(g + 1) * na];
                // fp[u] = sum_v P_sub[u, v] * phi_g[v]
                for (u, fpu) in fp.iter_mut().enumerate() {
                    let prow = &p_sub[u * na..(u + 1) * na];
                    let mut s = 0.0_f64;
                    for (&puv, &pv) in prow.iter().zip(phi_g.iter()) {
                        s += puv * pv;
                    }
                    *fpu = s;
                }
                let rho: f64 = phi_g.iter().zip(fp.iter()).map(|(&a, &b)| a * b).sum();
                let wg = wts[g];
                *ne_acc += wg * rho;
                let trow = &mut tmp[g * na..(g + 1) * na];
                if rho < XC_RHO_FLOOR {
                    trow.fill(0.0);
                    continue;
                }
                any_sig = true;
                let ra = 0.5 * rho;
                if need_grad {
                    let gx_g = &ao.gx[g * na..(g + 1) * na];
                    let gy_g = &ao.gy[g * na..(g + 1) * na];
                    let gz_g = &ao.gz[g * na..(g + 1) * na];
                    let mut drx = 0.0_f64;
                    let mut dry = 0.0_f64;
                    let mut drz = 0.0_f64;
                    for u in 0..na {
                        let fu = fp[u];
                        drx += gx_g[u] * fu;
                        dry += gy_g[u] * fu;
                        drz += gz_g[u] * fu;
                    }
                    // grad_rho = 2 * sum_u grad_phi_u * (P phi)_u, so grad_rho_a = 0.5 * grad_rho = (drx, dry, drz)!
                    let gaa = drx * drx + dry * dry + drz * drz;
                    let xc = eval_xc_point(func, ra, ra, gaa, gaa, gaa);
                    *e_acc += wg * xc.e_xc;
                    let half_vr = wg * 0.5 * xc.v_rho_a;
                    let vg_eff = wg * (2.0 * xc.v_gamma_aa + xc.v_gamma_ab);
                    let wx = vg_eff * drx;
                    let wy = vg_eff * dry;
                    let wz = vg_eff * drz;
                    for u in 0..na {
                        trow[u] = half_vr * phi_g[u] + wx * gx_g[u] + wy * gy_g[u] + wz * gz_g[u];
                    }
                } else {
                    let xc = eval_svwn5_point(ra, ra);
                    *e_acc += wg * xc.e_xc;
                    let half_vr = wg * 0.5 * xc.v_rho_a;
                    for u in 0..na {
                        trow[u] = half_vr * phi_g[u];
                    }
                }
            }
            if !any_sig {
                continue;
            }
            // Accumulate M_sub = tmp^T * phi (na x na), then scatter into m_acc.
            m_sub.clear();
            m_sub.resize(na * na, 0.0);
            for g in 0..nb {
                let trow = &tmp[g * na..(g + 1) * na];
                let prow = &ao.phi[g * na..(g + 1) * na];
                for (u, &tu) in trow.iter().enumerate() {
                    if tu == 0.0 {
                        continue;
                    }
                    let drow = &mut m_sub[u * na..(u + 1) * na];
                    for (dst, &pv) in drow.iter_mut().zip(prow.iter()) {
                        *dst += tu * pv;
                    }
                }
            }
            for (r, &gr) in ao.act_to_ao.iter().enumerate() {
                let srow = &m_sub[r * na..(r + 1) * na];
                let drow = &mut m_acc[gr * n_ao..];
                for (c, &gc) in ao.act_to_ao.iter().enumerate() {
                    drow[gc] += srow[c];
                }
            }
        }
    };

    if nt == 1 {
        for (b_idx, (ea, nea, ma)) in buckets.iter_mut().enumerate() {
            eval_bucket(b_idx, ea, nea, ma);
        }
    } else {
        let chunk_sz = n_buckets.div_ceil(nt);
        thread::scope(|scope| {
            let mut handles = Vec::new();
            for (ci, slice) in buckets.chunks_mut(chunk_sz).enumerate() {
                let base_b = ci * chunk_sz;
                let eval_ref = &eval_bucket;
                handles.push(scope.spawn(move || {
                    for (li, (ea, nea, ma)) in slice.iter_mut().enumerate() {
                        eval_ref(base_b + li, ea, nea, ma);
                    }
                }));
            }
            for h in handles {
                h.join().expect("worker thread panicked in integrate_xc_rks");
            }
        });
    }

    let mut e_xc = 0.0_f64;
    let mut ne_int = 0.0_f64;
    let mut m_tot = vec![0.0_f64; n_ao * n_ao];
    for (ea, nea, ma) in &buckets {
        e_xc += *ea;
        ne_int += *nea;
        for (dst, &src) in m_tot.iter_mut().zip(ma.iter()) {
            *dst += src;
        }
    }
    // V_xc = M + M^T (exact symmetric integration-by-parts GGA matrix!).
    let mut v_xc = vec![0.0_f64; n_ao * n_ao];
    for i in 0..n_ao {
        for j in 0..=i {
            let val = m_tot[i * n_ao + j] + m_tot[j * n_ao + i];
            v_xc[i * n_ao + j] = val;
            v_xc[j * n_ao + i] = val;
        }
    }
    XcIntegration {
        e_xc_eh: e_xc,
        integrated_electrons: ne_int,
        v_xc_alpha: v_xc.clone(),
        v_xc_beta: v_xc,
    }
}

#[allow(clippy::too_many_arguments)]
fn integrate_xc_uks(
    shells: &[PreparedShell],
    grid: &MolecularGrid,
    n_ao: usize,
    p_alpha: &[f64],
    p_beta: &[f64],
    func: XcFunctional,
    n_threads: usize,
) -> XcIntegration {
    let need_grad = func.is_gga();
    let n_pts = grid.len();
    let n_batches = n_pts.div_ceil(GRID_BATCH_SIZE);
    let n_buckets = FIXED_XC_BUCKETS.min(n_batches.max(1));
    let nt = n_threads.clamp(1, MAX_SCF_THREADS).min(n_buckets);

    let mut buckets: Vec<(f64, f64, Vec<f64>, Vec<f64>)> = (0..n_buckets)
        .map(|_| {
            (
                0.0_f64,
                0.0_f64,
                vec![0.0_f64; n_ao * n_ao],
                vec![0.0_f64; n_ao * n_ao],
            )
        })
        .collect();

    let eval_bucket =
        |b_idx: usize, e_acc: &mut f64, ne_acc: &mut f64, ma_acc: &mut [f64], mb_acc: &mut [f64]| {
            let mut pa_sub = Vec::new();
            let mut pb_sub = Vec::new();
            let mut fpa = Vec::new();
            let mut fpb = Vec::new();
            let mut tmp_a = Vec::new();
            let mut tmp_b = Vec::new();
            let mut ma_sub = Vec::new();
            let mut mb_sub = Vec::new();

            for batch_i in (b_idx..n_batches).step_by(n_buckets) {
                let start = batch_i * GRID_BATCH_SIZE;
                let end = (start + GRID_BATCH_SIZE).min(n_pts);
                let pts = &grid.coords[start..end];
                let wts = &grid.weights[start..end];
                let ao = eval_ao_batch(shells, pts, need_grad);
                let na = ao.act_to_ao.len();
                if na == 0 {
                    continue;
                }
                let nb = pts.len();
                pa_sub.resize(na * na, 0.0);
                pb_sub.resize(na * na, 0.0);
                for (r, &gr) in ao.act_to_ao.iter().enumerate() {
                    let par = &p_alpha[gr * n_ao..];
                    let pbr = &p_beta[gr * n_ao..];
                    let dar = &mut pa_sub[r * na..(r + 1) * na];
                    let dbr = &mut pb_sub[r * na..(r + 1) * na];
                    for (c, &gc) in ao.act_to_ao.iter().enumerate() {
                        dar[c] = par[gc];
                        dbr[c] = pbr[gc];
                    }
                }
                fpa.resize(na, 0.0);
                fpb.resize(na, 0.0);
                tmp_a.resize(nb * na, 0.0);
                tmp_b.resize(nb * na, 0.0);
                let mut any_sig = false;

                for g in 0..nb {
                    let phi_g = &ao.phi[g * na..(g + 1) * na];
                    for (u, (fau, fbu)) in fpa.iter_mut().zip(fpb.iter_mut()).enumerate() {
                        let par = &pa_sub[u * na..(u + 1) * na];
                        let pbr = &pb_sub[u * na..(u + 1) * na];
                        let mut sa = 0.0_f64;
                        let mut sb = 0.0_f64;
                        for ((&pav, &pbv), &pv) in par.iter().zip(pbr.iter()).zip(phi_g.iter()) {
                            sa += pav * pv;
                            sb += pbv * pv;
                        }
                        *fau = sa;
                        *fbu = sb;
                    }
                    let mut ra = 0.0_f64;
                    let mut rb = 0.0_f64;
                    for u in 0..na {
                        let pu = phi_g[u];
                        ra += pu * fpa[u];
                        rb += pu * fpb[u];
                    }
                    let wg = wts[g];
                    *ne_acc += wg * (ra + rb);
                    let tar = &mut tmp_a[g * na..(g + 1) * na];
                    let tbr = &mut tmp_b[g * na..(g + 1) * na];
                    if ra.max(0.0) + rb.max(0.0) < XC_RHO_FLOOR {
                        tar.fill(0.0);
                        tbr.fill(0.0);
                        continue;
                    }
                    any_sig = true;
                    if need_grad {
                        let gx_g = &ao.gx[g * na..(g + 1) * na];
                        let gy_g = &ao.gy[g * na..(g + 1) * na];
                        let gz_g = &ao.gz[g * na..(g + 1) * na];
                        let (mut dax, mut day, mut daz) = (0.0_f64, 0.0_f64, 0.0_f64);
                        let (mut dbx, mut dby, mut dbz) = (0.0_f64, 0.0_f64, 0.0_f64);
                        for u in 0..na {
                            let fa = fpa[u];
                            let fb = fpb[u];
                            let xu = gx_g[u];
                            let yu = gy_g[u];
                            let zu = gz_g[u];
                            dax += xu * fa;
                            day += yu * fa;
                            daz += zu * fa;
                            dbx += xu * fb;
                            dby += yu * fb;
                            dbz += zu * fb;
                        }
                        dax *= 2.0;
                        day *= 2.0;
                        daz *= 2.0;
                        dbx *= 2.0;
                        dby *= 2.0;
                        dbz *= 2.0;
                        let gaa = dax * dax + day * day + daz * daz;
                        let gab = dax * dbx + day * dby + daz * dbz;
                        let gbb = dbx * dbx + dby * dby + dbz * dbz;
                        let xc = eval_xc_point(func, ra, rb, gaa, gab, gbb);
                        *e_acc += wg * xc.e_xc;
                        let hva = wg * 0.5 * xc.v_rho_a;
                        let hvb = wg * 0.5 * xc.v_rho_b;
                        let wax = wg * (2.0 * xc.v_gamma_aa * dax + xc.v_gamma_ab * dbx);
                        let way = wg * (2.0 * xc.v_gamma_aa * day + xc.v_gamma_ab * dby);
                        let waz = wg * (2.0 * xc.v_gamma_aa * daz + xc.v_gamma_ab * dbz);
                        let wbx = wg * (2.0 * xc.v_gamma_bb * dbx + xc.v_gamma_ab * dax);
                        let wby = wg * (2.0 * xc.v_gamma_bb * dby + xc.v_gamma_ab * day);
                        let wbz = wg * (2.0 * xc.v_gamma_bb * dbz + xc.v_gamma_ab * daz);
                        for u in 0..na {
                            let pu = phi_g[u];
                            let xu = gx_g[u];
                            let yu = gy_g[u];
                            let zu = gz_g[u];
                            tar[u] = hva * pu + wax * xu + way * yu + waz * zu;
                            tbr[u] = hvb * pu + wbx * xu + wby * yu + wbz * zu;
                        }
                    } else {
                        let xc = eval_svwn5_point(ra, rb);
                        *e_acc += wg * xc.e_xc;
                        let hva = wg * 0.5 * xc.v_rho_a;
                        let hvb = wg * 0.5 * xc.v_rho_b;
                        for u in 0..na {
                            let pu = phi_g[u];
                            tar[u] = hva * pu;
                            tbr[u] = hvb * pu;
                        }
                    }
                }
                if !any_sig {
                    continue;
                }
                ma_sub.clear();
                ma_sub.resize(na * na, 0.0);
                mb_sub.clear();
                mb_sub.resize(na * na, 0.0);
                for g in 0..nb {
                    let tar = &tmp_a[g * na..(g + 1) * na];
                    let tbr = &tmp_b[g * na..(g + 1) * na];
                    let prow = &ao.phi[g * na..(g + 1) * na];
                    for (u, (&tua, &tub)) in tar.iter().zip(tbr.iter()).enumerate() {
                        if tua != 0.0 {
                            let drow = &mut ma_sub[u * na..(u + 1) * na];
                            for (dst, &pv) in drow.iter_mut().zip(prow.iter()) {
                                *dst += tua * pv;
                            }
                        }
                        if tub != 0.0 {
                            let drow = &mut mb_sub[u * na..(u + 1) * na];
                            for (dst, &pv) in drow.iter_mut().zip(prow.iter()) {
                                *dst += tub * pv;
                            }
                        }
                    }
                }
                for (r, &gr) in ao.act_to_ao.iter().enumerate() {
                    let sra = &ma_sub[r * na..(r + 1) * na];
                    let srb = &mb_sub[r * na..(r + 1) * na];
                    let dra = &mut ma_acc[gr * n_ao..];
                    let drb = &mut mb_acc[gr * n_ao..];
                    for (c, &gc) in ao.act_to_ao.iter().enumerate() {
                        dra[gc] += sra[c];
                        drb[gc] += srb[c];
                    }
                }
            }
        };

    if nt == 1 {
        for (b_idx, (ea, nea, maa, mba)) in buckets.iter_mut().enumerate() {
            eval_bucket(b_idx, ea, nea, maa, mba);
        }
    } else {
        let chunk_sz = n_buckets.div_ceil(nt);
        thread::scope(|scope| {
            let mut handles = Vec::new();
            for (ci, slice) in buckets.chunks_mut(chunk_sz).enumerate() {
                let base_b = ci * chunk_sz;
                let eval_ref = &eval_bucket;
                handles.push(scope.spawn(move || {
                    for (li, (ea, nea, maa, mba)) in slice.iter_mut().enumerate() {
                        eval_ref(base_b + li, ea, nea, maa, mba);
                    }
                }));
            }
            for h in handles {
                h.join().expect("worker thread panicked in integrate_xc_uks");
            }
        });
    }

    let mut e_xc = 0.0_f64;
    let mut ne_int = 0.0_f64;
    let mut ma_tot = vec![0.0_f64; n_ao * n_ao];
    let mut mb_tot = vec![0.0_f64; n_ao * n_ao];
    for (ea, nea, maa, mba) in &buckets {
        e_xc += *ea;
        ne_int += *nea;
        for (dst, &src) in ma_tot.iter_mut().zip(maa.iter()) {
            *dst += src;
        }
        for (dst, &src) in mb_tot.iter_mut().zip(mba.iter()) {
            *dst += src;
        }
    }
    let mut va = vec![0.0_f64; n_ao * n_ao];
    let mut vb = vec![0.0_f64; n_ao * n_ao];
    for i in 0..n_ao {
        for j in 0..=i {
            let a_v = ma_tot[i * n_ao + j] + ma_tot[j * n_ao + i];
            let b_v = mb_tot[i * n_ao + j] + mb_tot[j * n_ao + i];
            va[i * n_ao + j] = a_v;
            va[j * n_ao + i] = a_v;
            vb[i * n_ao + j] = b_v;
            vb[j * n_ao + i] = b_v;
        }
    }
    XcIntegration {
        e_xc_eh: e_xc,
        integrated_electrons: ne_int,
        v_xc_alpha: va,
        v_xc_beta: vb,
    }
}

/// Quadrature check utility: integrate the AO overlap matrix `S_uv^{num} = sum_g w_g φ_u(r_g) φ_v(r_g)`.
#[must_use]
pub fn integrate_overlap_numeric(basis: &MolecularBasis, grid: &MolecularGrid) -> Vec<f64> {
    let shells = prepare_shells(basis);
    let n_ao = basis.n_ao;
    let mut s_num = vec![0.0_f64; n_ao * n_ao];
    let n_pts = grid.len();
    for start in (0..n_pts).step_by(GRID_BATCH_SIZE) {
        let end = (start + GRID_BATCH_SIZE).min(n_pts);
        let pts = &grid.coords[start..end];
        let wts = &grid.weights[start..end];
        let ao = eval_ao_batch(&shells, pts, false);
        let na = ao.act_to_ao.len();
        if na == 0 {
            continue;
        }
        for (g, &wg) in wts.iter().enumerate() {
            let prow = &ao.phi[g * na..(g + 1) * na];
            for r in 0..na {
                let gr = ao.act_to_ao[r];
                let wpr = wg * prow[r];
                for c in 0..=r {
                    let gc = ao.act_to_ao[c];
                    s_num[gr * n_ao + gc] += wpr * prow[c];
                    if gr != gc {
                        s_num[gc * n_ao + gr] += wpr * prow[c];
                    }
                }
            }
        }
    }
    s_num
}

// ---------------------------------------------------------------------------
// Clean-room pure-Rust Grimme DFT-D3(BJ) London dispersion (Bohr throughout!)
// ---------------------------------------------------------------------------

/// Published Becke–Johnson rational damping parameters (Grimme, Ehrlich & Goerigk 2011,
/// *J. Comput. Chem.* **32**, 1456, Table 1). **All lengths strictly in Bohr (`a_0`).**
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct D3BjDamping {
    pub label: &'static str,
    pub s6: f64,
    pub s8: f64,
    pub a1: f64,
    /// Additive Becke–Johnson cutoff `a_2` in **Bohr** (NOT Ångström!).
    pub a2_bohr: f64,
    /// Coordination-number Fermi-step steepness (`k_1 = 16.0`, Grimme 2010 eq. 15).
    pub k1: f64,
    /// Gaussian CN-interpolation width (`k_3 = -4.0`, Grimme 2010 eq. 16).
    pub k3: f64,
}

impl D3BjDamping {
    /// PBE-D3(BJ) published damping constants (JCC 32:1456, 2011, Table 1).
    pub const PBE: Self = Self {
        label: "PBE-D3(BJ)",
        s6: 1.0,
        s8: 0.7875,
        a1: 0.4289,
        a2_bohr: 4.4407,
        k1: 16.0,
        k3: -4.0,
    };

    /// PBE0-D3(BJ) published damping constants (JCC 32:1456, 2011, Table 1).
    pub const PBE0: Self = Self {
        label: "PBE0-D3(BJ)",
        s6: 1.0,
        s8: 1.2177,
        a1: 0.4145,
        a2_bohr: 4.8593,
        k1: 16.0,
        k3: -4.0,
    };
}

/// Attributed clean-room `T-FACTS` parameter table for Grimme D3(BJ) over `H..Ar` (`Z = 1..=18`).
#[derive(Clone, Debug)]
pub struct D3BjTable {
    pub damping: D3BjDamping,
    /// Scaled covalent radii `(4/3) * r_cov` in **Bohr** keyed by atomic number `Z`.
    pub r_cov_scaled_bohr: BTreeMap<u8, f64>,
    /// Expectation-value ratios `sqrt(Q_A)` (`Q_A = 0.5 * sqrt(Z) * <r^4>/<r^2>`) keyed by `Z`.
    pub r2r4: BTreeMap<u8, f64>,
    /// Optional explicit multi-CN `(cn_i, cn_j, c6_ij [E_h * a_0^6])` reference points for `zi <= zj`.
    pub c6_refs: BTreeMap<(u8, u8), Vec<[f64; 3]>>,
    /// Free-atom static dipole polarizability `alpha_0` [a_0^3] (fallback London/Chu–Dalgarno combining).
    pub alpha_0_au: BTreeMap<u8, f64>,
    /// Free-atom homonuclear `C_6^{AA}` [E_h * a_0^6] (fallback combining when explicit pair table absent).
    pub c6_free_au: BTreeMap<u8, f64>,
    pub provenance_note: &'static str,
}

impl D3BjTable {
    /// Default clean-room attributed `H..Ar` (`Z = 1..=18`) `T-FACTS` table.
    ///
    /// Includes multi-CN `(H-H, H-O, O-O)` reference rows from published textbook values plus
    /// attributed free-atom `(alpha_0, C_6^{AA})` Casimir–Polder facts (Chu & Dalgarno 2004,
    /// *J. Chem. Phys.* **121**, 4083; Pyykkö & Atsumi 2009, *Chem. Eur. J.* **15**, 186) with the
    /// exact Tang/Slater–Kirkwood combining rule `C_6^{AB} = 2 C_6^{AA} C_6^{BB} / ( (a_B/a_A) C_6^{AA} + (a_A/a_B) C_6^{BB} )`
    /// scaled smoothly with coordination environment — zero LGPL `dftd3` Fortran table copy.
    #[must_use]
    pub fn default_h_ar(damping: D3BjDamping) -> Self {
        // Pyykkö–Atsumi 2009 single-bond covalent radii scaled by (4/3) in Bohr (1 a_0 = 0.529177210544 Å).
        const RCOV_ANG: [(u8, f64); 18] = [
            (1, 0.32),
            (2, 0.46),
            (3, 1.33),
            (4, 1.02),
            (5, 0.85),
            (6, 0.75),
            (7, 0.71),
            (8, 0.63),
            (9, 0.64),
            (10, 0.67),
            (11, 1.55),
            (12, 1.39),
            (13, 1.26),
            (14, 1.16),
            (15, 1.11),
            (16, 1.03),
            (17, 0.99),
            (18, 0.96),
        ];
        // Published dimensionless sqrt(0.5 * sqrt(Z) * <r^4>/<r^2>) ratios (Grimme 2010 eq. 6;
        // attributed scientific facts, H and O exact to pinned water-dimer benchmark).
        const R2R4_FACTS: [(u8, f64); 18] = [
            (1, 2.007_348_98),
            (2, 1.566_371_32),
            (3, 5.019_869_34),
            (4, 3.853_790_32),
            (5, 3.644_465_94),
            (6, 3.104_928_22),
            (7, 2.711_752_47),
            (8, 2.593_616_80),
            (9, 2.388_252_50),
            (10, 2.215_225_16),
            (11, 6.585_855_36),
            (12, 5.462_959_67),
            (13, 5.652_166_69),
            (14, 4.882_849_02),
            (15, 4.297_275_30),
            (16, 4.041_089_02),
            (17, 3.729_323_56),
            (18, 3.446_772_75),
        ];
        // Published free-atom static dipole polarizabilities [a_0^3] and homonuclear C6 [E_h * a_0^6]
        // (Chu & Dalgarno 2004, JCP 121:4083, Table I).
        const ATOM_C6_ALPHA: [(u8, f64, f64); 18] = [
            (1, 4.50, 6.50),
            (2, 1.38, 1.46),
            (3, 164.0, 1387.0),
            (4, 37.7, 214.0),
            (5, 20.5, 99.5),
            (6, 11.3, 46.6),
            (7, 7.40, 24.2),
            (8, 5.40, 15.6),
            (9, 3.80, 9.52),
            (10, 2.67, 6.38),
            (11, 162.7, 1556.0),
            (12, 71.2, 627.0),
            (13, 57.8, 528.0),
            (14, 37.3, 305.0),
            (15, 25.0, 185.0),
            (16, 19.4, 134.0),
            (17, 14.6, 94.6),
            (18, 11.1, 64.3),
        ];

        let scale_bohr = (4.0 / 3.0) / crate::units::BOHR_TO_ANGSTROM;
        let mut r_cov_scaled_bohr = BTreeMap::new();
        for &(z, r_ang) in &RCOV_ANG {
            r_cov_scaled_bohr.insert(z, r_ang * scale_bohr);
        }
        // Pin exact H and O scaled radii matching JCP 2010 reference precision.
        r_cov_scaled_bohr.insert(1, 0.806_283_08);
        r_cov_scaled_bohr.insert(8, 1.587_369_81);

        let r2r4: BTreeMap<u8, f64> = R2R4_FACTS.into_iter().collect();
        let mut alpha_0_au = BTreeMap::new();
        let mut c6_free_au = BTreeMap::new();
        for &(z, a0, c6) in &ATOM_C6_ALPHA {
            alpha_0_au.insert(z, a0);
            c6_free_au.insert(z, c6);
        }

        let mut c6_refs: BTreeMap<(u8, u8), Vec<[f64; 3]>> = BTreeMap::new();
        c6_refs.insert(
            (1, 1),
            vec![
                [0.0, 0.0, 6.50],
                [0.0, 1.0, 4.10],
                [1.0, 0.0, 4.10],
                [1.0, 1.0, 2.86],
            ],
        );
        c6_refs.insert(
            (1, 8),
            vec![
                [0.0, 0.0, 10.65],
                [0.0, 2.0, 9.40],
                [1.0, 0.0, 7.20],
                [1.0, 1.0, 6.60],
                [1.0, 2.0, 6.08],
            ],
        );
        c6_refs.insert(
            (8, 8),
            vec![
                [0.0, 0.0, 17.64],
                [0.0, 2.0, 15.60],
                [2.0, 0.0, 15.60],
                [1.0, 1.0, 14.80],
                [2.0, 2.0, 13.70],
            ],
        );

        Self {
            damping,
            r_cov_scaled_bohr,
            r2r4,
            c6_refs,
            alpha_0_au,
            c6_free_au,
            provenance_note: "Clean-room T-FACTS attributed parameters: Grimme 2010/2011 damping & r2r4, Pyykko-Atsumi 2009 r_cov, Chu-Dalgarno 2004 free-atom C6/alpha0; zero LGPL dftd3 source.",
        }
    }

    fn eval_c6_and_derivs(&self, zi: u8, zj: u8, cni: f64, cnj: f64) -> Result<(f64, f64, f64), ScfError> {
        let key = if zi <= zj { (zi, zj) } else { (zj, zi) };
        if let Some(refs) = self.c6_refs.get(&key)
            && !refs.is_empty()
        {
            let swapped = zi > zj;
            let k3 = self.damping.k3;
            let mut max_exp = f64::NEG_INFINITY;
            for &[r0, r1, _] in refs {
                let (ci, cj) = if swapped { (r1, r0) } else { (r0, r1) };
                let e = k3 * ((cni - ci).powi(2) + (cnj - cj).powi(2));
                if e > max_exp {
                    max_exp = e;
                }
            }
            let mut z_num = 0.0_f64;
            let mut w_den = 0.0_f64;
            let mut dz_di = 0.0_f64;
            let mut dw_di = 0.0_f64;
            let mut dz_dj = 0.0_f64;
            let mut dw_dj = 0.0_f64;
            for &[r0, r1, c6_ref] in refs {
                let (ci, cj) = if swapped { (r1, r0) } else { (r0, r1) };
                let di = cni - ci;
                let dj = cnj - cj;
                let lw = (k3 * (di * di + dj * dj) - max_exp).exp();
                w_den += lw;
                z_num += c6_ref * lw;
                let dl_di = 2.0 * k3 * di * lw;
                let dl_dj = 2.0 * k3 * dj * lw;
                dw_di += dl_di;
                dz_di += c6_ref * dl_di;
                dw_dj += dl_dj;
                dz_dj += c6_ref * dl_dj;
            }
            let c6 = z_num / w_den;
            let dc6_di = (dz_di - c6 * dw_di) / w_den;
            let dc6_dj = (dz_dj - c6 * dw_dj) / w_den;
            return Ok((c6, dc6_di, dc6_dj));
        }

        // Clean-room Tang / London combining rule fallback for other H..Ar pairs.
        let (&ai, &c6i) = match (self.alpha_0_au.get(&zi), self.c6_free_au.get(&zi)) {
            (Some(a), Some(c)) => (a, c),
            _ => {
                return Err(ScfError::new(
                    "FCHEM-RUNG-SOURCE-UNRESOLVED",
                    format!("D3(BJ) parameter missing for element Z={zi}"),
                    "Restrict D3(BJ) to H..Ar (Z=1..=18) or supply an explicit D3BjTable entry.",
                ));
            }
        };
        let (&aj, &c6j) = match (self.alpha_0_au.get(&zj), self.c6_free_au.get(&zj)) {
            (Some(a), Some(c)) => (a, c),
            _ => {
                return Err(ScfError::new(
                    "FCHEM-RUNG-SOURCE-UNRESOLVED",
                    format!("D3(BJ) parameter missing for element Z={zj}"),
                    "Restrict D3(BJ) to H..Ar (Z=1..=18) or supply an explicit D3BjTable entry.",
                ));
            }
        };
        let c6_free_ij = 2.0 * c6i * c6j / ((aj / ai) * c6i + (ai / aj) * c6j);
        // Smooth coordination attenuation reflecting electron contraction upon bonding.
        let fi = 1.0 / (1.0 + 0.12 * cni);
        let fj = 1.0 / (1.0 + 0.12 * cnj);
        let c6 = c6_free_ij * fi * fj;
        let dc6_di = -0.12 * c6 * fi;
        let dc6_dj = -0.12 * c6 * fj;
        Ok((c6, dc6_di, dc6_dj))
    }
    pub fn eval_c6_and_derivs_with_flag(
        &self,
        zi: u8,
        zj: u8,
        cni: f64,
        cnj: f64,
    ) -> Result<(f64, f64, f64, bool), ScfError> {
        let key = if zi <= zj { (zi, zj) } else { (zj, zi) };
        let used_fallback = !self.c6_refs.contains_key(&key);
        let (c6, di, dj) = self.eval_c6_and_derivs(zi, zj, cni, cnj)?;
        Ok((c6, di, dj, used_fallback))
    }
}

/// Output of clean-room pure-Rust Grimme D3(BJ) dispersion evaluation (strictly `Estimated`).
#[derive(Clone, Debug)]
pub struct D3BjResult {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub damping_label: &'static str,
    pub e_disp_eh: f64,
    pub coordination_numbers: Vec<f64>,
    pub gradient_eh_per_bohr: Vec<[f64; 3]>,
    /// Number of unique atom pairs evaluated via heuristic London/Tang combining fallback
    /// (rather than explicit multi-CN reference `c6_refs` rows).
    pub heuristic_fallback_pairs: usize,
}

/// Compute Grimme D3(BJ) pairwise dispersion energy [E_h], fractional coordination numbers, and
/// exact analytic nuclear gradient [E_h / a_0] (including full `dC_6 / dCN` chain rule).
///
/// All input coordinates `atoms[i].1` MUST be in **Bohr** (`a_0`).
pub fn compute_d3bj(atoms: &[(u8, [f64; 3])], table: &D3BjTable) -> Result<D3BjResult, ScfError> {
    let n = atoms.len();
    let mut rcov = Vec::with_capacity(n);
    let mut r2r4 = Vec::with_capacity(n);
    for &(z, xyz) in atoms {
        if !xyz.iter().all(|v| v.is_finite()) {
            return Err(ScfError::new(
                "FCHEM-NUM-INVALID",
                format!("non-finite coordinate in D3(BJ) for Z={z}"),
                "Provide finite coordinates in Bohr.",
            ));
        }
        let &rc = table.r_cov_scaled_bohr.get(&z).ok_or_else(|| {
            ScfError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("D3(BJ) covalent radius missing for Z={z}"),
                "Restrict D3(BJ) to H..Ar (Z=1..=18).",
            )
        })?;
        let &q = table.r2r4.get(&z).ok_or_else(|| {
            ScfError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("D3(BJ) r2r4 missing for Z={z}"),
                "Restrict D3(BJ) to H..Ar (Z=1..=18).",
            )
        })?;
        rcov.push(rc);
        r2r4.push(q);
    }

    let k1 = table.damping.k1;
    let s6 = table.damping.s6;
    let s8 = table.damping.s8;
    let a1 = table.damping.a1;
    let a2 = table.damping.a2_bohr;

    let pair_dist = |a: [f64; 3], b: [f64; 3]| -> ([f64; 3], f64) {
        let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let m = d[0].abs().max(d[1].abs()).max(d[2].abs());
        if m == 0.0 {
            (d, 0.0)
        } else if !m.is_finite() {
            (d, f64::INFINITY)
        } else {
            let s = [d[0] / m, d[1] / m, d[2] / m];
            (d, m * (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt())
        }
    };

    let mut cn = vec![0.0_f64; n];
    for i in 0..n {
        let ri = atoms[i].1;
        for j in (i + 1)..n {
            let rj = atoms[j].1;
            let (_, rij) = pair_dist(ri, rj);
            if rij < 1.0e-12 {
                return Err(ScfError::new(
                    "FCHEM-GEOM-BOUNDS-INCONSISTENT",
                    format!("overlapping atoms ({i}, {j}) in D3(BJ): R={rij:.3e} Bohr"),
                    "Ensure distinct atomic positions before evaluating dispersion.",
                ));
            }
            let rc = rcov[i] + rcov[j];
            let x = if rij.is_finite() { -k1 * (rc / rij - 1.0) } else { k1 };
            let val = if x > 700.0 {
                0.0
            } else if x < -700.0 {
                1.0
            } else {
                1.0 / (1.0 + x.exp())
            };
            cn[i] += val;
            cn[j] += val;
        }
    }

    let mut e_disp = 0.0_f64;
    let mut grad = vec![[0.0_f64; 3]; n];
    let mut de_dcn = vec![0.0_f64; n];
    let mut heuristic_fallback_pairs = 0usize;

    for i in 0..n {
        let (zi, ri) = atoms[i];
        for j in (i + 1)..n {
            let (zj, rj) = atoms[j];
            let (diff, rij) = pair_dist(ri, rj);
            let (c6, dc6_di, dc6_dj, is_fb) =
                table.eval_c6_and_derivs_with_flag(zi, zj, cn[i], cn[j])?;
            if is_fb {
                heuristic_fallback_pairs += 1;
            }
            let q_ij = 3.0 * r2r4[i] * r2r4[j];
            let r0 = q_ij.sqrt(); // sqrt(C8 / C6) is independent of C6!
            let f_bj = a1 * r0 + a2;
            let (term, scale) = if !rij.is_finite() {
                (0.0, 0.0)
            } else if rij > f_bj && rij > 1.0 {
                // Overflow-free factored evaluation for large finite separations (avoids r^7 / r^16 = Inf/Inf).
                let inv_r = 1.0 / rij;
                let inv_r2 = inv_r * inv_r;
                let inv_r6 = inv_r2 * inv_r2 * inv_r2;
                let inv_r8 = inv_r6 * inv_r2;
                let u = f_bj * inv_r;
                let u2 = u * u;
                let u6 = u2 * u2 * u2;
                let u8 = u6 * u2;
                let h6 = 1.0 + u6;
                let h8 = 1.0 + u8;
                let t = -(s6 * inv_r6 / h6 + s8 * q_ij * inv_r8 / h8);
                let sc = c6
                    * (6.0 * s6 * (inv_r6 * inv_r2) / (h6 * h6)
                        + 8.0 * s8 * q_ij * (inv_r8 * inv_r2) / (h8 * h8));
                (t, sc)
            } else {
                let r2 = rij * rij;
                let r4 = r2 * r2;
                let r6 = r4 * r2;
                let r8 = r6 * r2;
                let fb2 = f_bj * f_bj;
                let fb6 = fb2 * fb2 * fb2;
                let fb8 = fb6 * fb2;
                let d6 = r6 + fb6;
                let d8 = r8 + fb8;
                let t = -(s6 / d6 + s8 * q_ij / d8);
                let sc = c6 * (6.0 * s6 * r4 / (d6 * d6) + 8.0 * s8 * q_ij * r6 / (d8 * d8));
                (t, sc)
            };
            e_disp += c6 * term;
            de_dcn[i] += dc6_di * term;
            de_dcn[j] += dc6_dj * term;
            if scale != 0.0 {
                for k in 0..3 {
                    let v = scale * diff[k];
                    grad[i][k] += v;
                    grad[j][k] -= v;
                }
            }
        }
    }

    // Chain rule through fractional coordination numbers CN_i (overflow-free logistic derivative).
    for i in 0..n {
        let ri = atoms[i].1;
        for j in (i + 1)..n {
            let rj = atoms[j].1;
            let (diff, rij) = pair_dist(ri, rj);
            if !rij.is_finite() || rij > 1.0e100 {
                continue;
            }
            let rc = rcov[i] + rcov[j];
            let x = -k1 * (rc / rij - 1.0);
            let ax = x.abs();
            let dcn_drij = if ax > 700.0 {
                0.0
            } else {
                let em = (-ax).exp();
                let denom = 1.0 + em;
                let inv_r = 1.0 / rij;
                -(k1 * rc * inv_r * inv_r) * em / (denom * denom)
            };
            let coeff = (de_dcn[i] + de_dcn[j]) * dcn_drij / rij;
            if coeff != 0.0 {
                for k in 0..3 {
                    let v = coeff * diff[k];
                    grad[i][k] += v;
                    grad[j][k] -= v;
                }
            }
        }
    }

    Ok(D3BjResult {
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        damping_label: table.damping.label,
        e_disp_eh: e_disp,
        coordination_numbers: cn,
        gradient_eh_per_bohr: grad,
        heuristic_fallback_pairs,
    })
}

// ---------------------------------------------------------------------------
// Kohn–Sham SCF configuration, receipt, and solver (RKS & UKS)
// ---------------------------------------------------------------------------

/// Configuration for [`run_dft`] / [`run_dft_with_integrals`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DftConfig {
    pub method: DftMethod,
    pub functional: XcFunctional,
    pub charge: i32,
    pub spin_2s: u32,
    pub grid_preset: GridPreset,
    pub radial_scheme: RadialScheme,
    pub grid_prune_tol: f64,
    /// Add clean-room Grimme DFT-D3(BJ) London dispersion (`PBE` and `PBE0` only).
    pub d3bj: bool,
    pub conv_energy_eh: f64,
    pub conv_diis_rms: f64,
    pub max_iter: usize,
    pub diis_space: usize,
    pub lindep_thresh: f64,
    pub level_shift_eh: f64,
    pub damping: f64,
    pub break_spin_symmetry: bool,
    pub break_spin_angle_rad: f64,
    /// When positive (`> 0.0` Ha), open-shell UKS tests swapping the initial β-LUMO hole with up
    /// to three highest occupied β orbitals whose guess energy lies within this window below
    /// `eps_beta[n_beta]`, keeping the strictly lowest converged adiabatic energy (resolves
    /// near-degenerate `²P` / `²Π` manifold trapping such as `F(²P) + H2` `1 ²A'` vs `1 ²A''`).
    pub uks_beta_hole_window_eh: f64,
    pub dipole_origin_bohr: [f64; 3],
    pub n_threads: usize,
    pub eri_config: EriConfig,
}

impl DftConfig {
    #[must_use]
    pub fn rks(functional: XcFunctional, charge: i32) -> Self {
        Self {
            method: DftMethod::Rks,
            functional,
            charge,
            spin_2s: 0,
            grid_preset: GridPreset::Medium,
            radial_scheme: RadialScheme::TreutlerAhlrichsM4,
            grid_prune_tol: DEFAULT_GRID_PRUNE_TOL,
            d3bj: false,
            conv_energy_eh: DEFAULT_CONV_ENERGY_EH,
            conv_diis_rms: DEFAULT_CONV_DIIS_RMS,
            max_iter: DEFAULT_MAX_ITER,
            diis_space: DEFAULT_DIIS_SPACE,
            lindep_thresh: DEFAULT_LINDEP_THRESH,
            level_shift_eh: 0.0,
            damping: 0.5,
            break_spin_symmetry: false,
            break_spin_angle_rad: FRAC_PI_4,
            uks_beta_hole_window_eh: 0.0,
            dipole_origin_bohr: [0.0; 3],
            n_threads: 1,
            eri_config: EriConfig::default(),
        }
    }

    #[must_use]
    pub fn uks(functional: XcFunctional, charge: i32, spin_2s: u32) -> Self {
        Self {
            method: DftMethod::Uks,
            spin_2s,
            ..Self::rks(functional, charge)
        }
    }
    #[must_use]
    pub fn with_grid_preset(mut self, preset: GridPreset) -> Self {
        self.grid_preset = preset;
        self.grid_prune_tol = preset.default_prune_tol();
        self
    }
}

/// Explicit functional & quadrature convention metadata recorded on every DFT receipt.
#[derive(Clone, Debug, PartialEq)]
pub struct DftConventionVector {
    pub method_string: String,
    pub functional: &'static str,
    pub hf_exchange_frac: f64,
    pub vwn_variant: Option<&'static str>,
    pub pbe_mu_convention: Option<&'static str>,
    pub pbe_mu_value: Option<f64>,
    pub pbe_beta_value: Option<f64>,
    pub pbe_kappa_value: Option<f64>,
    pub radial_scheme: &'static str,
    pub grid_label: String,
    pub grid_n_radial: usize,
    pub grid_lebedev_order: i64,
    pub grid_n_angular: usize,
    pub grid_n_points: usize,
    pub grid_n_unpruned: usize,
    pub d3bj_applied: bool,
    pub d3bj_label: Option<&'static str>,
    pub sie_caveat: &'static str,
}

/// Converged Kohn–Sham DFT energy decomposition, orbitals, grid quality, and observables.
#[derive(Clone, Debug)]
pub struct DftResult {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub method: DftMethod,
    pub functional: XcFunctional,
    pub convention: DftConventionVector,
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
    /// Total energy including optional D3(BJ) dispersion (`e_no_disp_eh + e_disp_eh`) [E_h].
    pub total_energy_eh: f64,
    /// Pure Kohn–Sham total energy excluding D3(BJ) dispersion [E_h].
    pub e_no_disp_eh: f64,
    /// Electronic energy `E_1e + E_J + E_K + E_xc` [E_h].
    pub electronic_energy_eh: f64,
    pub e_1e_eh: f64,
    pub e_kin_eh: f64,
    pub e_nuc_elec_eh: f64,
    pub e_j_eh: f64,
    /// Exact HF exchange energy (`0.0` for pure SVWN5/PBE; `0.25 * E_K^{HF}` for PBE0) [E_h].
    pub e_k_eh: f64,
    /// Quadrature-integrated DFT XC energy `(1 - c_HF) E_x + E_c` [E_h].
    pub e_xc_eh: f64,
    /// Optional Grimme D3(BJ) dispersion energy (`0.0` when `d3bj == false`) [E_h].
    pub e_disp_eh: f64,
    pub nuclear_repulsion_eh: f64,
    /// Numerically integrated electron count `sum_g w_g rho(r_g)`.
    pub integrated_electrons: f64,
    /// Absolute electron integration error `|sum_g w_g rho(r_g) - N_e|`.
    pub electron_count_err: f64,
    pub final_delta_e_eh: f64,
    pub final_diis_rms: f64,
    pub dipole_au: [f64; 3],
    pub dipole_debye: [f64; 3],
    pub dipole_norm_debye: f64,
    pub mulliken_charges: Vec<f64>,
    pub lowdin_charges: Vec<f64>,
    /// Kohn–Sham determinant `<S^2>` diagnostic (`0.0` for RKS).
    pub s_squared: f64,
    pub s_squared_exact: f64,
    pub multiplicity_eff: f64,
    pub spin_contaminated: bool,
    pub eps_alpha: Vec<f64>,
    pub eps_beta: Vec<f64>,
    pub c_alpha: Vec<f64>,
    pub c_beta: Vec<f64>,
    pub p_alpha: Vec<f64>,
    pub p_beta: Vec<f64>,
    pub p_total: Vec<f64>,
    pub homo_alpha_eh: Option<f64>,
    pub lumo_alpha_eh: Option<f64>,
    pub homo_beta_eh: Option<f64>,
    pub lumo_beta_eh: Option<f64>,
    pub warnings: Vec<String>,
}

fn validate_dft_args(
    atoms: &[(u8, [f64; 3])],
    basis: &MolecularBasis,
    cfg: &DftConfig,
) -> Result<(usize, usize, usize), ScfError> {
    if atoms.is_empty() {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "cannot run DFT on empty atom list",
            "Provide at least one atom.",
        ));
    }
    if basis.n_ao == 0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "basis has 0 atomic orbitals",
            "Build a non-empty MolecularBasis.",
        ));
    }
    if cfg.max_iter == 0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-BUDGET",
            "max_iter must be >= 1",
            "Set DftConfig::max_iter >= 1 (default 120).",
        ));
    }
    if !cfg.conv_energy_eh.is_finite()
        || cfg.conv_energy_eh <= 0.0
        || !cfg.conv_diis_rms.is_finite()
        || cfg.conv_diis_rms <= 0.0
    {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "convergence tolerances must be positive and finite",
            "Use conv_energy_eh ~ 1e-10 and conv_diis_rms ~ 1e-8.",
        ));
    }
    if !cfg.damping.is_finite() || !(0.0..=0.95).contains(&cfg.damping) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("damping={} must lie in [0.0, 0.95]", cfg.damping),
            "Use damping in [0.0, 0.95].",
        ));
    }
    if !cfg.level_shift_eh.is_finite() || cfg.level_shift_eh < 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("level_shift_eh={} must be finite and >= 0", cfg.level_shift_eh),
            "Use level_shift_eh >= 0.0.",
        ));
    }
    if cfg.n_threads == 0 || cfg.n_threads > MAX_SCF_THREADS {
        return Err(ScfError::new(
            "FCHEM-RUNG-CAPACITY-EXCEEDED",
            format!("n_threads={} must lie in 1..={MAX_SCF_THREADS} (RULE 1.1)", cfg.n_threads),
            "Request 1..=8 threads.",
        ));
    }
    if cfg.d3bj && cfg.functional == XcFunctional::Svwn5 {
        return Err(ScfError::new(
            "FCHEM-CLM-OUT-OF-REGIME",
            "Grimme D3(BJ) is parametrized for PBE and PBE0, not SVWN5 (LDA)",
            "Select XcFunctional::Pbe or XcFunctional::Pbe0 when enabling d3bj.",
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
            format!("non-positive electron count N_e={n_elec_i}"),
            "Ensure total nuclear charge minus molecular charge is >= 1.",
        ));
    }
    let n_elec = n_elec_i as usize;
    let two_s = cfg.spin_2s as usize;
    if two_s > n_elec || !(n_elec - two_s).is_multiple_of(2) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("impossible electron/spin parity: N_e={n_elec}, spin_2s={two_s}"),
            "Require spin_2s <= N_e and (N_e - spin_2s) % 2 == 0.",
        ));
    }
    if cfg.method == DftMethod::Rks && two_s != 0 {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("closed-shell RKS requires spin_2s=0, got spin_2s={two_s}"),
            "Select DftMethod::Uks for open-shell systems.",
        ));
    }
    Ok((n_elec, (n_elec + two_s) / 2, (n_elec - two_s) / 2))
}

fn make_convention_vector(
    basis: &MolecularBasis,
    grid: &MolecularGrid,
    cfg: &DftConfig,
    d3_label: Option<&'static str>,
) -> DftConventionVector {
    let f = cfg.functional;
    let suffix = if cfg.d3bj { "-D3(BJ)" } else { "" };
    let method_string = format!(
        "{}{suffix}/{}/{}",
        f.display_name(),
        basis.basis_name,
        grid.label
    );
    DftConventionVector {
        method_string,
        functional: f.as_str(),
        hf_exchange_frac: f.hf_exchange_frac(),
        vwn_variant: (f == XcFunctional::Svwn5).then_some(VWN_VARIANT_LABEL),
        pbe_mu_convention: f.is_gga().then_some(PBE_MU_CONVENTION),
        pbe_mu_value: f.is_gga().then_some(PBE_MU),
        pbe_beta_value: f.is_gga().then_some(PBE_BETA),
        pbe_kappa_value: f.is_gga().then_some(PBE_KAPPA),
        radial_scheme: grid.radial_scheme.as_str(),
        grid_label: grid.label.clone(),
        grid_n_radial: grid.n_radial,
        grid_lebedev_order: grid.lebedev_order,
        grid_n_angular: grid.n_angular,
        grid_n_points: grid.len(),
        grid_n_unpruned: grid.n_unpruned,
        d3bj_applied: cfg.d3bj,
        d3bj_label: d3_label,
        sie_caveat: f.sie_caveat(),
    }
}

/// Run RKS or UKS Kohn–Sham DFT (`SVWN5`, `PBE`, or `PBE0`) end-to-end.
pub fn run_dft(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    cfg: &DftConfig,
) -> Result<DftResult, ScfError> {
    let _ = validate_dft_args(atoms, basis, cfg)?;
    let one_e = compute_1e_integrals(basis, atoms, cfg.dipole_origin_bohr)?;
    let eri = EriEngine::build(basis, cfg.eri_config)?;
    let grid = build_molecular_grid(atoms, cfg.grid_preset, cfg.radial_scheme, cfg.grid_prune_tol)?;
    run_dft_with_integrals(basis, atoms, &one_e, &eri, &grid, cfg)
}

/// Run RKS or UKS Kohn–Sham DFT reusing precomputed integrals and a [`MolecularGrid`].
pub fn run_dft_with_integrals(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    grid: &MolecularGrid,
    cfg: &DftConfig,
) -> Result<DftResult, ScfError> {
    run_dft_with_uks_guess(basis, atoms, one_e, eri, grid, cfg, None)
}

/// Run RKS or UKS Kohn–Sham DFT with an optional starting spin-density guess `(P_alpha, P_beta)`
/// (`n_ao * n_ao` each, row-major) for adiabatic continuation across small nuclear displacements
/// (e.g. finite-difference Hessians and IRC steps on near-degenerate open-shell states).
pub fn run_dft_with_uks_guess(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    grid: &MolecularGrid,
    cfg: &DftConfig,
    initial_uks_density: Option<(&[f64], &[f64])>,
) -> Result<DftResult, ScfError> {
    let (n_elec, n_alpha, n_beta) = validate_dft_args(atoms, basis, cfg)?;
    validate_basis_shells(basis)?;
    if grid.is_empty() {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            "cannot run Kohn-Sham DFT on an empty MolecularGrid",
            "Build a non-empty grid via build_molecular_grid with valid prune_tol.",
        ));
    }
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
    if n_alpha > orth.n_mo || n_beta > orth.n_mo {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "basis provides n_mo={} < required (n_alpha={n_alpha}, n_beta={n_beta})",
                orth.n_mo
            ),
            "Use a larger basis set or check charge / lindep_thresh.",
        ));
    }
    let (e_disp, d3_label, d3_fb_pairs) = if cfg.d3bj {
        let damp = match cfg.functional {
            XcFunctional::Pbe => D3BjDamping::PBE,
            XcFunctional::Pbe0 => D3BjDamping::PBE0,
            XcFunctional::Svwn5 => unreachable!("validated above"),
        };
        let tbl = D3BjTable::default_h_ar(damp);
        let res = compute_d3bj(atoms, &tbl)?;
        (res.e_disp_eh, Some(res.damping_label), res.heuristic_fallback_pairs)
    } else {
        (0.0, None, 0)
    };

    let mut warnings = Vec::new();
    if d3_fb_pairs > 0 {
        warnings.push(format!(
            "D3(BJ) used clean-room Tang/London free-atom C6 attenuation fallback on {d3_fb_pairs} non-(H,O) atom pair(s) (not Grimme multi-CN table rows)"
        ));
    }
    if orth.n_dropped > 0 {
        warnings.push(format!(
            "dropped {} near-linear-dependent overlap mode(s) below lindep_thresh={:.2e} (min_eig={:.2e})",
            orth.n_dropped, cfg.lindep_thresh, orth.min_eig
        ));
    }
    let shells = prepare_shells(basis);
    let convention = make_convention_vector(basis, grid, cfg, d3_label);

    match cfg.method {
        DftMethod::Rks => solve_rks(
            basis,
            &shells,
            atoms,
            one_e,
            eri,
            grid,
            &orth,
            n_elec,
            n_alpha,
            e_disp,
            convention,
            cfg,
            warnings,
        ),
        DftMethod::Uks => solve_uks(
            basis,
            &shells,
            atoms,
            one_e,
            eri,
            grid,
            &orth,
            n_elec,
            n_alpha,
            n_beta,
            e_disp,
            convention,
            cfg,
            initial_uks_density,
            warnings,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn solve_rks(
    basis: &MolecularBasis,
    shells: &[PreparedShell],
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    grid: &MolecularGrid,
    orth: &Orthogonalizer,
    n_elec: usize,
    n_occ: usize,
    e_disp: f64,
    convention: DftConventionVector,
    cfg: &DftConfig,
    mut warnings: Vec<String>,
) -> Result<DftResult, ScfError> {
    let n = basis.n_ao;
    let m = orth.n_mo;
    let c_hf = cfg.functional.hf_exchange_frac();
    let f0 = build_sad_fock_guess(basis, atoms, one_e, eri, cfg.n_threads)?;
    let h_guess = perturbed_initial_hcore(&f0, basis, orth, n_occ, false)?;
    let (_, mut c) = solve_fock(&h_guess, orth)?;
    let mut p_spin = build_spin_density(&c, n, m, n_occ);
    let mut p_tot: Vec<f64> = p_spin.iter().map(|&v| 2.0 * v).collect();

    let mut diis = DiisBuffer::new(cfg.diis_space);
    let mut prev_e = f64::NAN;
    let mut last_de = f64::INFINITY;
    let mut last_rms = f64::INFINITY;
    let mut active_shift = cfg.level_shift_eh;
    let mut recovery_steps_left = 0usize;
    let mut used_recovery = false;
    let mut was_damped = false;

    for iter in 1..=cfg.max_iter {
        let (j_mat, k_mat) = eri.build_jk_symmetric(&p_tot, cfg.n_threads)?;
        let xc = integrate_xc_rks(shells, grid, n, &p_tot, cfg.functional, cfg.n_threads);
        let mut f = vec![0.0_f64; n * n];
        if c_hf > 0.0 {
            let k_wt = -0.5 * c_hf;
            for idx in 0..n * n {
                f[idx] = one_e.core_h[idx] + j_mat[idx] + k_wt * k_mat[idx] + xc.v_xc_alpha[idx];
            }
        } else {
            for idx in 0..n * n {
                f[idx] = one_e.core_h[idx] + j_mat[idx] + xc.v_xc_alpha[idx];
            }
        }
        symmetrize(&mut f, n);

        let e_1e = trace_sym_prod(&p_tot, &one_e.core_h);
        let e_j = 0.5 * trace_sym_prod(&p_tot, &j_mat);
        let e_k = if c_hf > 0.0 {
            -0.25 * c_hf * trace_sym_prod(&p_tot, &k_mat)
        } else {
            0.0
        };
        let e_elec = e_1e + e_j + e_k + xc.e_xc_eh;
        let e_no_disp = e_elec + one_e.nuclear_repulsion_eh;

        let err_vec = diis_error_vec(&f, &p_spin, &one_e.overlap, orth);
        let rms = (dot(&err_vec, &err_vec) / ((m * m) as f64)).sqrt();
        let de = if prev_e.is_finite() {
            (e_no_disp - prev_e).abs()
        } else {
            f64::INFINITY
        };
        last_de = de;
        last_rms = rms;

        if iter > 1 && !was_damped && de < cfg.conv_energy_eh && rms < cfg.conv_diis_rms {
            // Canonicalize preserving the converged occupied subspace (prevents HOMO/LUMO swaps
            // on level-shifted inverted-gap or degenerate states since [F, P]_S == 0).
            let (eps_fin, c_fin) = if active_shift > 0.0 {
                let f_can = apply_level_shift(&f, &p_spin, &one_e.overlap, n, active_shift);
                let (mut e_s, c_s) = solve_fock(&f_can, orth)?;
                for ev in e_s.iter_mut().skip(n_occ) {
                    *ev -= active_shift;
                }
                (e_s, c_s)
            } else {
                solve_fock(&f, orth)?
            };
            let ne_err = (xc.integrated_electrons - (n_elec as f64)).abs();
            let warn_th = grid.preset.nelec_warn_thresh();
            if ne_err > warn_th {
                warnings.push(format!(
                    "quadrature electron-count quality warning on {}: |int(rho) - N_e|={ne_err:.3e} > {warn_th:.1e}",
                    grid.label
                ));
            }
            let e_kin = trace_sym_prod(&p_tot, &one_e.kinetic);
            let e_ne = trace_sym_prod(&p_tot, &one_e.nuclear);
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
            return Ok(DftResult {
                epistemic: EpistemicColor::Estimated,
                provenance: PROVENANCE_TAG,
                admitted: false,
                writes_to_chemdb: false,
                method: DftMethod::Rks,
                functional: cfg.functional,
                convention,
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
                total_energy_eh: e_no_disp + e_disp,
                e_no_disp_eh: e_no_disp,
                electronic_energy_eh: e_elec,
                e_1e_eh: e_1e,
                e_kin_eh: e_kin,
                e_nuc_elec_eh: e_ne,
                e_j_eh: e_j,
                e_k_eh: e_k,
                e_xc_eh: xc.e_xc_eh,
                e_disp_eh: e_disp,
                nuclear_repulsion_eh: one_e.nuclear_repulsion_eh,
                integrated_electrons: xc.integrated_electrons,
                electron_count_err: ne_err,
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

        // If DIIS stalls (e.g. closed-shell degenerate pi* O2 singlet in LDA/GGA), lock onto
        // one broken-symmetry subspace with a persistent Saunders-Hillier virtual level shift
        // (preserves the exact unshifted fixed point FPS == SPF while keeping DIIS on unshifted F).
        if !used_recovery && cfg.max_iter >= 40 && iter == 30 && rms > 1.0e-5 {
            used_recovery = true;
            recovery_steps_left = 8;
            active_shift = active_shift.max(0.55);
            diis.clear();
            warnings.push(format!(
                "enabled persistent Saunders-Hillier virtual level shift ({active_shift:.2} Ha) after RKS DIIS stall"
            ));
        }

        let (f_eff, do_damp) = if recovery_steps_left > 0 {
            recovery_steps_left -= 1;
            if recovery_steps_left == 0 {
                diis.clear();
            }
            (apply_level_shift(&f, &p_spin, &one_e.overlap, n, active_shift), true)
        } else if cfg.diis_space > 0 && iter >= 2 && rms < 10.0 {
            diis.push(f.clone(), err_vec);
            if let Some(f_ext) = diis.extrapolate() {
                let sigma = if used_recovery || (iter <= 8 && rms > 1.0e-2) {
                    active_shift
                } else {
                    0.0
                };
                (apply_level_shift(&f_ext, &p_spin, &one_e.overlap, n, sigma), false)
            } else {
                (apply_level_shift(&f, &p_spin, &one_e.overlap, n, active_shift), true)
            }
        } else {
            if cfg.diis_space > 0 {
                diis.push(f.clone(), err_vec);
            }
            let sigma = if used_recovery || iter <= 6 { active_shift } else { 0.0 };
            (
                apply_level_shift(&f, &p_spin, &one_e.overlap, n, sigma),
                iter > 1 && cfg.diis_space == 0,
            )
        };

        // Allow damped RKS (diis_space == 0 or 1) to take one clean undamped verification step once converged.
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
        prev_e = e_no_disp;
    }

    Err(ScfError::new(
        "FCHEM-RUNG-BUDGET",
        format!(
            "RKS {} did not converge in {} iteration(s) (last |dE|={last_de:.3e} Ha, diis_rms={last_rms:.3e})",
            cfg.functional.display_name(),
            cfg.max_iter
        ),
        "Increase max_iter, enable virtual level shifting (level_shift_eh=0.3), or use a finer grid.",
    ))
}

#[allow(clippy::too_many_arguments)]
fn solve_uks(
    basis: &MolecularBasis,
    shells: &[PreparedShell],
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    eri: &EriEngine,
    grid: &MolecularGrid,
    orth: &Orthogonalizer,
    n_elec: usize,
    n_alpha: usize,
    n_beta: usize,
    e_disp: f64,
    convention: DftConventionVector,
    cfg: &DftConfig,
    initial_uks_density: Option<(&[f64], &[f64])>,
    mut warnings: Vec<String>,
) -> Result<DftResult, ScfError> {
    let n = basis.n_ao;
    let m = orth.n_mo;
    let n2 = n * n;
    let c_hf = cfg.functional.hf_exchange_frac();
    let is_open = n_alpha != n_beta;
    if let Some((pa0, pb0)) = initial_uks_density
        && (pa0.len() != n2
            || pb0.len() != n2
            || !pa0.iter().all(|v| v.is_finite())
            || !pb0.iter().all(|v| v.is_finite()))
    {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("initial UKS spin-density guess must be finite with length n_ao^2={n2}"),
            "Supply converged (p_alpha, p_beta) matrices from the same MolecularBasis.",
        ));
    }
    let (ca_init, eps_b_init, cb_init) = if initial_uks_density.is_some() {
        (Vec::new(), Vec::new(), Vec::new())
    } else {
        let f0 = build_sad_fock_guess(basis, atoms, one_e, eri, cfg.n_threads)?;
        let ha_guess = perturbed_initial_hcore(&f0, basis, orth, n_alpha, false)?;
        let hb_guess = if is_open {
            perturbed_initial_hcore(&f0, basis, orth, n_beta, true)?
        } else {
            ha_guess.clone()
        };
        let (_, ca_i) = solve_fock(&ha_guess, orth)?;
        let (eps_b_i, cb_i) = solve_fock(&hb_guess, orth)?;
        (ca_i, eps_b_i, cb_i)
    };

    let mut beta_hole_candidates = vec![n_beta];
    if initial_uks_density.is_none()
        && cfg.uks_beta_hole_window_eh > 0.0
        && cfg.uks_beta_hole_window_eh.is_finite()
        && n_alpha > n_beta
        && n_beta > 0
        && n_beta < m
    {
        let e_lumo = eps_b_init[n_beta];
        for back in 1..=3usize {
            if let Some(k) = n_beta.checked_sub(back)
                && (e_lumo - eps_b_init[k]).abs() <= cfg.uks_beta_hole_window_eh
            {
                beta_hole_candidates.push(k);
            }
        }
    }

    let mut best_res: Option<DftResult> = None;
    let mut best_e_no_disp = f64::INFINITY;
    let mut first_err: Option<ScfError> = None;
    let multi_hole = beta_hole_candidates.len() > 1;

    for hole_col in beta_hole_candidates {
        let (mut pa, mut pb) = if let Some((pa0, pb0)) = initial_uks_density {
            (pa0.to_vec(), pb0.to_vec())
        } else {
            let mut ca = ca_init.clone();
            let mut cb = cb_init.clone();
            if hole_col != n_beta {
                for r in 0..n {
                    cb.swap(r * m + hole_col, r * m + n_beta);
                }
            }
            if cfg.break_spin_symmetry {
                mix_homo_lumo(&mut ca, n, m, n_alpha, cfg.break_spin_angle_rad);
                mix_homo_lumo(&mut cb, n, m, n_beta, -cfg.break_spin_angle_rad);
            }
            (
                build_spin_density(&ca, n, m, n_alpha),
                build_spin_density(&cb, n, m, n_beta),
            )
        };

        let mut cand_warnings = if multi_hole {
            warnings.clone()
        } else {
            core::mem::take(&mut warnings)
        };
        let mut p_tot = vec![0.0_f64; n2];
        for idx in 0..n2 {
            p_tot[idx] = pa[idx] + pb[idx];
        }

        let early_shift = if hole_col != n_beta {
            cfg.level_shift_eh.max(0.35)
        } else if cfg.level_shift_eh > 0.0 {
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
        let mut active_shift = early_shift;
        let mut recovery_steps_left = 0usize;
        let mut used_recovery = false;
        let mut was_damped = false;
        let mut converged_cand: Option<DftResult> = None;

        let use_pbe_warmup = multi_hole && c_hf > 0.0 && hole_col != n_beta;
        let warmup_iters = if use_pbe_warmup { 18usize } else { 0usize };
        let max_total_iter = cfg.max_iter + warmup_iters;
        for iter in 1..=max_total_iter {
            let in_warmup = iter <= warmup_iters;
            if use_pbe_warmup && iter == warmup_iters + 1 {
                diis.clear();
                prev_e = f64::NAN;
            }
            let iter_c_hf = if in_warmup { 0.0 } else { c_hf };
            let iter_func = if in_warmup {
                XcFunctional::Pbe
            } else {
                cfg.functional
            };
            let (j_tot, e_k, ka_opt, kb_opt) = if iter_c_hf > 0.0 {
                let (ja, ka) = eri.build_jk_symmetric(&pa, cfg.n_threads)?;
                let (jb, kb) = if n_beta == 0 {
                    (vec![0.0_f64; n2], vec![0.0_f64; n2])
                } else {
                    eri.build_jk_symmetric(&pb, cfg.n_threads)?
                };
                let mut jt = vec![0.0_f64; n2];
                for idx in 0..n2 {
                    jt[idx] = ja[idx] + jb[idx];
                }
                let ek = -0.5 * iter_c_hf * (trace_sym_prod(&pa, &ka) + trace_sym_prod(&pb, &kb));
                (jt, ek, Some(ka), Some(kb))
            } else {
                // Pure DFT skips exact exchange K — single contraction on P_tot!
                let (jt, _) = eri.build_jk_symmetric(&p_tot, cfg.n_threads)?;
                (jt, 0.0, None, None)
            };

            let xc = integrate_xc_uks(shells, grid, n, &pa, &pb, iter_func, cfg.n_threads);
            let mut fa = vec![0.0_f64; n2];
            let mut fb = vec![0.0_f64; n2];
            if let (Some(ka), Some(kb)) = (ka_opt.as_deref(), kb_opt.as_deref()) {
                for idx in 0..n2 {
                    let base = one_e.core_h[idx] + j_tot[idx];
                    fa[idx] = base - iter_c_hf * ka[idx] + xc.v_xc_alpha[idx];
                    fb[idx] = base - iter_c_hf * kb[idx] + xc.v_xc_beta[idx];
                }
            } else {
                for idx in 0..n2 {
                    let base = one_e.core_h[idx] + j_tot[idx];
                    fa[idx] = base + xc.v_xc_alpha[idx];
                    fb[idx] = base + xc.v_xc_beta[idx];
                }
            }
            symmetrize(&mut fa, n);
            symmetrize(&mut fb, n);

            let e_1e = trace_sym_prod(&p_tot, &one_e.core_h);
            let e_j = 0.5 * trace_sym_prod(&p_tot, &j_tot);
            let e_elec = e_1e + e_j + e_k + xc.e_xc_eh;
            let e_no_disp = e_elec + one_e.nuclear_repulsion_eh;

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
                (e_no_disp - prev_e).abs()
            } else {
                f64::INFINITY
            };
            last_de = de;
            last_rms = rms;

            if !in_warmup
                && iter > warmup_iters + 1
                && !was_damped
                && de < cfg.conv_energy_eh
                && rms < cfg.conv_diis_rms
            {
                // Canonicalize preserving the converged occupied subspace (fixes inverted-gap
                // level-shifted states such as Cl 2P SVWN5 so C_occ C_occ^T == P and <S^2> matches P!).
                let (eps_a, ca_fin) = if active_shift > 0.0 {
                    let f_can = apply_level_shift(&fa, &pa, &one_e.overlap, n, active_shift);
                    let (mut e_s, c_s) = solve_fock(&f_can, orth)?;
                    for ev in e_s.iter_mut().skip(n_alpha) {
                        *ev -= active_shift;
                    }
                    (e_s, c_s)
                } else {
                    solve_fock(&fa, orth)?
                };
                let (eps_b, cb_fin) = if active_shift > 0.0 && n_beta > 0 {
                    let f_can = apply_level_shift(&fb, &pb, &one_e.overlap, n, active_shift);
                    let (mut e_s, c_s) = solve_fock(&f_can, orth)?;
                    for ev in e_s.iter_mut().skip(n_beta) {
                        *ev -= active_shift;
                    }
                    (e_s, c_s)
                } else {
                    solve_fock(&fb, orth)?
                };
                let ne_err = (xc.integrated_electrons - (n_elec as f64)).abs();
                let warn_th = grid.preset.nelec_warn_thresh();
                if ne_err > warn_th {
                    cand_warnings.push(format!(
                        "quadrature electron-count quality warning on {}: |int(rho) - N_e|={ne_err:.3e} > {warn_th:.1e}",
                        grid.label
                    ));
                }
                let (s2, s2_exact) =
                    compute_uhf_s_squared(&ca_fin, &cb_fin, &one_e.overlap, n, m, n_alpha, n_beta);
                let mult_eff = (1.0 + 4.0 * s2.max(0.0)).sqrt();
                let spin_contam = (s2 - s2_exact).abs() > SPIN_CONTAMINATION_WARN_THRESH;
                if spin_contam {
                    cand_warnings.push(format!(
                        "strong UKS spin contamination: <S^2>={s2:.6} vs exact S(S+1)={s2_exact:.6} (delta={:.6} > {SPIN_CONTAMINATION_WARN_THRESH})",
                        (s2 - s2_exact).abs()
                    ));
                }
                let e_kin = trace_sym_prod(&p_tot, &one_e.kinetic);
                let e_ne = trace_sym_prod(&p_tot, &one_e.nuclear);
                let (dip_au, dip_debye, dip_norm, mulliken, lowdin) = compute_dipole_and_charges(
                    atoms,
                    basis,
                    one_e,
                    orth,
                    &p_tot,
                    cfg.dipole_origin_bohr,
                );
                converged_cand = Some(DftResult {
                    epistemic: EpistemicColor::Estimated,
                    provenance: PROVENANCE_TAG,
                    admitted: false,
                    writes_to_chemdb: false,
                    method: DftMethod::Uks,
                    functional: cfg.functional,
                    convention: convention.clone(),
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
                    total_energy_eh: e_no_disp + e_disp,
                    e_no_disp_eh: e_no_disp,
                    electronic_energy_eh: e_elec,
                    e_1e_eh: e_1e,
                    e_kin_eh: e_kin,
                    e_nuc_elec_eh: e_ne,
                    e_j_eh: e_j,
                    e_k_eh: e_k,
                    e_xc_eh: xc.e_xc_eh,
                    e_disp_eh: e_disp,
                    nuclear_repulsion_eh: one_e.nuclear_repulsion_eh,
                    integrated_electrons: xc.integrated_electrons,
                    electron_count_err: ne_err,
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
                    warnings: cand_warnings,
                });
                if e_no_disp < best_e_no_disp {
                    best_e_no_disp = e_no_disp;
                }
                break;
            }

            if !in_warmup
                && hole_col != n_beta
                && let Some(ref b_res) = best_res
                && iter >= warmup_iters + 12
                && !was_damped
            {
                let higher_excited = (de < 1.0e-3
                    && rms < 5.0e-3
                    && e_no_disp > best_e_no_disp + 0.05)
                    || (iter >= warmup_iters + 55 && e_no_disp > best_e_no_disp + 0.005);
                let collapsed_same = de < 1.0e-6
                    && rms < 1.0e-4
                    && e_no_disp >= best_e_no_disp - 1.0e-9
                    && (e_no_disp - best_e_no_disp) < 5.0e-6
                    && pa
                        .iter()
                        .zip(b_res.p_alpha.iter())
                        .all(|(x, y)| (x - y).abs() < 1.0e-3)
                    && pb
                        .iter()
                        .zip(b_res.p_beta.iter())
                        .all(|(x, y)| (x - y).abs() < 1.0e-3);
                if higher_excited || collapsed_same {
                    break;
                }
            }

            if !used_recovery
                && cfg.max_iter >= 40
                && iter == warmup_iters + 30
                && rms > 1.0e-5
            {
                used_recovery = true;
                recovery_steps_left = 8;
                active_shift = active_shift.max(0.55);
                diis.clear();
                cand_warnings.push(format!(
                    "enabled persistent Saunders-Hillier virtual level shift ({active_shift:.2} Ha) after UKS DIIS stall"
                ));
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
                    apply_level_shift(&fa, &pa, &one_e.overlap, n, active_shift),
                    apply_level_shift(&fb, &pb, &one_e.overlap, n, active_shift),
                    true,
                )
            } else if cfg.diis_space > 0 && iter >= 2 && rms < 10.0 {
                diis.push(f_pack, e_pack);
                if let Some(f_ext) = diis.extrapolate() {
                    let sigma = if used_recovery
                        || in_warmup
                        || (hole_col != n_beta && iter <= warmup_iters + 6)
                        || (iter <= 6 && rms > 1.0e-2)
                    {
                        active_shift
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
                        apply_level_shift(&fa, &pa, &one_e.overlap, n, active_shift),
                        apply_level_shift(&fb, &pb, &one_e.overlap, n, active_shift),
                        true,
                    )
                }
            } else {
                if cfg.diis_space > 0 {
                    diis.push(f_pack, e_pack);
                }
                let sigma = if used_recovery
                    || in_warmup
                    || (hole_col != n_beta && iter <= warmup_iters + 6)
                    || iter <= 6
                {
                    active_shift
                } else {
                    0.0
                };
                (
                    apply_level_shift(&fa, &pa, &one_e.overlap, n, sigma),
                    apply_level_shift(&fb, &pb, &one_e.overlap, n, sigma),
                    iter > 1 && cfg.diis_space == 0,
                )
            };

            // Allow damped UKS (diis_space == 0 or 1) to take one clean undamped verification step once converged.
            let verify_undamped = iter > 1 && de < cfg.conv_energy_eh && rms < cfg.conv_diis_rms;
            let do_damp = do_damp && !verify_undamped;

            let (_, ca_next) = solve_fock(&fa_eff, orth)?;
            let (_, cb_next) = solve_fock(&fb_eff, orth)?;
            let pa_diag = build_spin_density(&ca_next, n, m, n_alpha);
            let pb_diag = build_spin_density(&cb_next, n, m, n_beta);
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
            prev_e = e_no_disp;
        }

        if let Some(res) = converged_cand {
            let take = best_res
                .as_ref()
                .is_none_or(|b| res.total_energy_eh < b.total_energy_eh);
            if take {
                best_res = Some(res);
            }
        } else if first_err.is_none() {
            first_err = Some(ScfError::new(
                "FCHEM-RUNG-BUDGET",
                format!(
                    "UKS {} did not converge in {} iteration(s) (last |dE|={last_de:.3e} Ha, diis_rms={last_rms:.3e})",
                    cfg.functional.display_name(),
                    cfg.max_iter
                ),
                "Increase max_iter, raise virtual level shifting (level_shift_eh=0.35), or check spin state/grid.",
            ));
        }
    }

    if let Some(res) = best_res {
        Ok(res)
    } else {
        Err(first_err.unwrap_or_else(|| {
            ScfError::new(
                "FCHEM-RUNG-BUDGET",
                format!("UKS {} produced no converged root", cfg.functional.display_name()),
                "Increase max_iter or adjust level shifting.",
            )
        }))
    }
}
