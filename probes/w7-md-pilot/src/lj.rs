//! United-atom Lennard-Jones 12-6 nonbonded forces (with declared tail convention, no Coulomb)
//! and minimal bonded terms (harmonic bond, harmonic bend angle, Ryckaert–Bellemans torsion)
//! (`BD-119.02`; §17.1; §48.1 `PD-05`; §56.4).
//!
//! Every interaction computes exact analytic gradients in `f64` and applies forces symmetrically so
//! Newton's third law (`F_ij = -F_ji`, `sum_i F_i = 0`) holds to floating-point rounding.

#![forbid(unsafe_code)]

use std::f64::consts::PI;

use crate::params::{
    HarmonicAngleParams, HarmonicBondParams, RyckaertBellemansParams, TraPpeUaParams,
};
use crate::system::{AlkaneSystem, SiteKind, TailConvention, min_image_vec};

/// Toggle individual bonded terms (used by `BD-119.02` missing-term plants).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BondedTermMask {
    pub bonds: bool,
    pub angles: bool,
    pub torsions: bool,
}

impl BondedTermMask {
    /// All minimal UA bonded terms active (normal engine default).
    pub const ALL: Self = Self {
        bonds: true,
        angles: true,
        torsions: true,
    };
}

/// Decomposed potential energy, virial, analytic tail corrections, and site forces.
#[derive(Clone, Debug)]
pub struct ForceEvaluation {
    /// Pairwise LJ 12-6 energy within `r_c` (shifted if `TailConvention::TruncatedShifted`).
    pub u_lj_pair: f64,
    /// Analytic long-range LJ dispersion tail energy (`0.0` unless `TailConvention::AnalyticTail`).
    pub u_lj_tail: f64,
    /// Harmonic bond potential energy.
    pub u_bond: f64,
    /// Harmonic bend angle potential energy.
    pub u_angle: f64,
    /// Ryckaert–Bellemans proper dihedral potential energy.
    pub u_torsion: f64,
    /// Pairwise LJ virial `sum_{i<j} r_ij · F_ij`.
    pub virial_pair: f64,
    /// Analytic long-range LJ tail pressure (`0.0` unless `TailConvention::AnalyticTail`).
    pub p_tail: f64,
    /// Total force vector on each site `i`.
    pub forces: Vec<[f64; 3]>,
}

impl ForceEvaluation {
    /// Total potential energy `U_lj_pair + U_lj_tail + U_bond + U_angle + U_torsion`.
    #[must_use]
    pub fn total_potential(&self) -> f64 {
        self.u_lj_pair + self.u_lj_tail + self.u_bond + self.u_angle + self.u_torsion
    }

    /// Net force vector `sum_i F_i` (zero to rounding for honest Newton's-third-law forces).
    #[must_use]
    pub fn net_force(&self) -> [f64; 3] {
        let mut s = [0.0; 3];
        for f in &self.forces {
            s[0] += f[0];
            s[1] += f[1];
            s[2] += f[2];
        }
        s
    }

    /// Euclidean norm `|sum_i F_i|`.
    #[must_use]
    pub fn net_force_norm(&self) -> f64 {
        let s = self.net_force();
        (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt()
    }

    /// Instantaneous virial + tail pressure `(2 K + W_pair) / (3 V) + P_tail` (reduced/consistent units).
    #[must_use]
    pub fn pressure(&self, kinetic_energy: f64, volume: f64) -> f64 {
        (2.0 * kinetic_energy + self.virial_pair) / (3.0 * volume) + self.p_tail
    }
}

/// Pairwise Lennard-Jones 12-6 energy `u(r)` and scalar factor `f_over_r = -(1/r) dU/dr`
/// for squared distance `r2`, parameters `(sigma, epsilon)`, cutoff `rc`, and `tail`.
///
/// The force on `i` due to `j` is `F_ij = f_over_r * (r_i - r_j)` and `F_ji = -F_ij`.
#[inline]
#[must_use]
pub fn lj_pair_energy_and_f_over_r(
    r2: f64,
    sigma: f64,
    epsilon: f64,
    rc: f64,
    tail: TailConvention,
) -> (f64, f64) {
    if r2 <= 0.0 || r2 >= rc * rc {
        return (0.0, 0.0);
    }
    let s2 = sigma * sigma;
    let sr2 = s2 / r2;
    let sr6 = sr2 * sr2 * sr2;
    let sr12 = sr6 * sr6;
    let mut u = 4.0 * epsilon * (sr12 - sr6);
    if tail == TailConvention::TruncatedShifted {
        let src2 = s2 / (rc * rc);
        let src6 = src2 * src2 * src2;
        let u_rc = 4.0 * epsilon * (src6 * src6 - src6);
        u -= u_rc;
    }
    let f_over_r = 24.0 * epsilon * (2.0 * sr12 - sr6) / r2;
    (u, f_over_r)
}

/// Closed-form isotropic analytic LJ 12-6 dispersion tail corrections `(U_tail, P_tail)`
/// for multi-species `(CH3, CH2)` united-atom systems in volume `volume` with cutoff `rc`.
///
/// For a single species (`N` sites, `rho = N / V`, `sigma = 1`, `epsilon = 1`):
/// - `U_tail / N = (8/3) * pi * rho * ((1/3) * rc^-9 - rc^-3)` (`-0.428346` at `rc = 2.5, rho = 0.8`, PD-05)
/// - `P_tail = (16/3) * pi * rho^2 * ((2/3) * rc^-9 - rc^-3)` (`-0.684417` at `rc = 2.5, rho = 0.8`, PD-05)
#[must_use]
pub fn analytic_lj_tail(
    n_ch3: usize,
    n_ch2: usize,
    params: &TraPpeUaParams,
    volume: f64,
    rc: f64,
) -> (f64, f64) {
    let counts = [n_ch3 as f64, n_ch2 as f64];
    let sites = [params.ch3, params.ch2];
    let mut u_sum = 0.0;
    let mut p_sum = 0.0;
    for a in 0..2 {
        if counts[a] == 0.0 {
            continue;
        }
        for b in 0..2 {
            if counts[b] == 0.0 {
                continue;
            }
            let (sigma, epsilon) = TraPpeUaParams::lorentz_berthelot(sites[a], sites[b]);
            let sr = sigma / rc;
            let sr3 = sr * sr * sr;
            let sr9 = sr3 * sr3 * sr3;
            let prefactor = (16.0 / 3.0) * PI * epsilon * (sigma * sigma * sigma);
            let pair_weight = counts[a] * counts[b];
            u_sum += pair_weight * prefactor * (sr9 / 3.0 - sr3);
            p_sum += pair_weight * prefactor * ((2.0 / 3.0) * sr9 - sr3);
        }
    }
    let u_tail = 0.5 * u_sum / volume;
    let p_tail = p_sum / (volume * volume);
    (u_tail, p_tail)
}

/// Harmonic bond energy and forces `(U, F_i, F_j)` from displacement vector `d = r_i - r_j`.
///
/// Shared core used by both `BD-119` UA chains and `BD-188.01` all-atom systems (never duplicated).
#[inline]
#[must_use]
pub fn harmonic_bond_from_disp(
    d: [f64; 3],
    bond: HarmonicBondParams,
) -> (f64, [f64; 3], [f64; 3]) {
    let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    if r == 0.0 {
        return (
            0.5 * bond.k_b_k_per_a2 * bond.r0_angstrom * bond.r0_angstrom,
            [0.0; 3],
            [0.0; 3],
        );
    }
    let dr = r - bond.r0_angstrom;
    let u = 0.5 * bond.k_b_k_per_a2 * dr * dr;
    let coeff = -bond.k_b_k_per_a2 * dr / r;
    let f_i = [coeff * d[0], coeff * d[1], coeff * d[2]];
    let f_j = [-f_i[0], -f_i[1], -f_i[2]];
    (u, f_i, f_j)
}

/// Single harmonic bond energy and forces `(U, F_i, F_j)` for positions `r_i, r_j` in periodic box.
#[must_use]
pub fn harmonic_bond_energy_forces(
    r_i: [f64; 3],
    r_j: [f64; 3],
    box_dims: [f64; 3],
    bond: HarmonicBondParams,
) -> (f64, [f64; 3], [f64; 3]) {
    let d = min_image_vec(r_i, r_j, box_dims);
    harmonic_bond_from_disp(d, bond)
}

/// Harmonic bend angle energy and forces `(U, F_i, F_j, F_k)` from vertex displacements
/// `u_vec = r_i - r_j` and `v_vec = r_k - r_j`.
///
/// Shared core used by both `BD-119` UA chains and `BD-188.01` all-atom systems (never duplicated).
#[inline]
#[must_use]
pub fn harmonic_angle_from_disps(
    u_vec: [f64; 3],
    v_vec: [f64; 3],
    angle: HarmonicAngleParams,
) -> (f64, [f64; 3], [f64; 3], [f64; 3]) {
    let ru2 = dot(u_vec, u_vec);
    let rv2 = dot(v_vec, v_vec);
    let ru = ru2.sqrt();
    let rv = rv2.sqrt();
    if ru == 0.0 || rv == 0.0 {
        return (0.0, [0.0; 3], [0.0; 3], [0.0; 3]);
    }
    let cos_t = (dot(u_vec, v_vec) / (ru * rv)).clamp(-1.0, 1.0);
    let theta = cos_t.acos();
    let dtheta = theta - angle.theta0_rad();
    let u = 0.5 * angle.k_theta_k_per_rad2 * dtheta * dtheta;

    let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
    if sin_t < 1e-12 {
        return (u, [0.0; 3], [0.0; 3], [0.0; 3]);
    }
    // dU/d(cos theta) = -(k_theta * (theta - theta0)) / sin(theta)
    // F_i = -dU/dr_i = -(dU/d cos_t) * (v/(ru*rv) - cos_t * u / ru^2)
    let scale = angle.k_theta_k_per_rad2 * dtheta / sin_t;
    let inv_ru_rv = 1.0 / (ru * rv);
    let f_i = [
        scale * (v_vec[0] * inv_ru_rv - cos_t * u_vec[0] / ru2),
        scale * (v_vec[1] * inv_ru_rv - cos_t * u_vec[1] / ru2),
        scale * (v_vec[2] * inv_ru_rv - cos_t * u_vec[2] / ru2),
    ];
    let f_k = [
        scale * (u_vec[0] * inv_ru_rv - cos_t * v_vec[0] / rv2),
        scale * (u_vec[1] * inv_ru_rv - cos_t * v_vec[1] / rv2),
        scale * (u_vec[2] * inv_ru_rv - cos_t * v_vec[2] / rv2),
    ];
    let f_j = [-(f_i[0] + f_k[0]), -(f_i[1] + f_k[1]), -(f_i[2] + f_k[2])];
    (u, f_i, f_j, f_k)
}

/// Single harmonic bend angle energy and forces `(U, F_i, F_j, F_k)` for vertex `j`.
#[must_use]
pub fn harmonic_angle_energy_forces(
    r_i: [f64; 3],
    r_j: [f64; 3],
    r_k: [f64; 3],
    box_dims: [f64; 3],
    angle: HarmonicAngleParams,
) -> (f64, [f64; 3], [f64; 3], [f64; 3]) {
    let u_vec = min_image_vec(r_i, r_j, box_dims);
    let v_vec = min_image_vec(r_k, r_j, box_dims);
    harmonic_angle_from_disps(u_vec, v_vec, angle)
}

/// Ryckaert–Bellemans proper dihedral energy and exact singularity-free analytic forces
/// `(U, F_i, F_j, F_k, F_l)` from bond vectors `b1 = r_j - r_i`, `b2 = r_k - r_j`, `b3 = r_l - r_k`.
///
/// Shared core used by both `BD-119` UA chains and `BD-188.01` all-atom systems (never duplicated).
#[inline]
#[must_use]
pub fn rb_torsion_from_disps(
    b1: [f64; 3],
    b2: [f64; 3],
    b3: [f64; 3],
    tors: RyckaertBellemansParams,
) -> (f64, [f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    let m = cross(b1, b2);
    let n = cross(b2, b3);
    let norm_m = dot(m, m).sqrt();
    let norm_n = dot(n, n).sqrt();
    if norm_m < 1e-12 || norm_n < 1e-12 {
        return (0.0, [0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
    }
    let m_hat = scale3(m, 1.0 / norm_m);
    let n_hat = scale3(n, 1.0 / norm_n);
    let c_iupac = dot(m_hat, n_hat).clamp(-1.0, 1.0);
    let x = -c_iupac; // cos(psi) = -cos(phi_IUPAC); +1 at trans, -1 at cis

    let c = tors.c_k;
    // Horner evaluation of U(x) and dU/dx.
    let u = c[0] + x * (c[1] + x * (c[2] + x * (c[3] + x * (c[4] + x * c[5]))));
    let du_dx = c[1] + x * (2.0 * c[2] + x * (3.0 * c[3] + x * (4.0 * c[4] + x * 5.0 * c[5])));
    let du_dc = -du_dx;

    // g_m = dU/dm, g_n = dU/dn
    let g_m = scale3(sub3(n_hat, scale3(m_hat, c_iupac)), du_dc / norm_m);
    let g_n = scale3(sub3(m_hat, scale3(n_hat, c_iupac)), du_dc / norm_n);

    // Bond-vector gradients:
    // dU/db1 = b2 × g_m
    // dU/db2 = (g_m × b1) + (b3 × g_n)
    // dU/db3 = g_n × b2
    let grad_b1 = cross(b2, g_m);
    let grad_b2 = add3(cross(g_m, b1), cross(b3, g_n));
    let grad_b3 = cross(g_n, b2);

    // Forces F = -dU/dr (sum identically zero):
    let f_i = grad_b1;
    let f_j = sub3(grad_b2, grad_b1);
    let f_k = sub3(grad_b3, grad_b2);
    let f_l = neg3(grad_b3);
    (u, f_i, f_j, f_k, f_l)
}

/// Single Ryckaert–Bellemans proper dihedral energy and exact singularity-free analytic forces
/// `(U, F_i, F_j, F_k, F_l)`.
///
/// Uses polymer/RB convention `U_RB(psi) = sum_{n=0..5} c[n] * (cos psi)^n` with `psi = phi - pi`
/// so `cos(psi) = -cos(phi_IUPAC) = -(m · n) / (|m| |n|)` where `b1 = r_j - r_i`, `b2 = r_k - r_j`,
/// `b3 = r_l - r_k`, `m = b1 × b2`, `n = b2 × b3`. Differentiating `cos(psi)` directly avoids all
/// `1 / sin(phi)` singularities at trans (`phi = pi`) and cis (`phi = 0`).
#[must_use]
pub fn rb_torsion_energy_forces(
    r_i: [f64; 3],
    r_j: [f64; 3],
    r_k: [f64; 3],
    r_l: [f64; 3],
    box_dims: [f64; 3],
    tors: RyckaertBellemansParams,
) -> (f64, [f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    let b1 = min_image_vec(r_j, r_i, box_dims);
    let b2 = min_image_vec(r_k, r_j, box_dims);
    let b3 = min_image_vec(r_l, r_k, box_dims);
    rb_torsion_from_disps(b1, b2, b3, tors)
}

/// Evaluate all nonbonded LJ 12-6 forces (over explicit pair list `pairs` if provided, or exhaustive
/// all-pairs `i < j` skipping exclusions when `pairs` is `None`) plus all bonded terms enabled by
/// `mask` and analytic tail corrections if `sys.tail_convention == TailConvention::AnalyticTail`.
#[must_use]
pub fn evaluate_forces(
    sys: &AlkaneSystem,
    pairs: Option<&[(u32, u32)]>,
    mask: BondedTermMask,
) -> ForceEvaluation {
    let n = sys.positions.len();
    let mut forces = vec![[0.0; 3]; n];
    let mut u_lj_pair = 0.0;
    let mut virial_pair = 0.0;
    let rc = sys.cutoff;
    let rc2 = rc * rc;
    let box_dims = sys.box_dims;

    // Precompute Lorentz-Berthelot parameters for the 2x2 (CH3, CH2) site matrix.
    let lb_ch3_ch3 = TraPpeUaParams::lorentz_berthelot(sys.params.ch3, sys.params.ch3);
    let lb_ch3_ch2 = TraPpeUaParams::lorentz_berthelot(sys.params.ch3, sys.params.ch2);
    let lb_ch2_ch2 = TraPpeUaParams::lorentz_berthelot(sys.params.ch2, sys.params.ch2);
    let lb_pair = |ki: SiteKind, kj: SiteKind| -> (f64, f64) {
        match (ki, kj) {
            (SiteKind::Ch3, SiteKind::Ch3) => lb_ch3_ch3,
            (SiteKind::Ch2, SiteKind::Ch2) => lb_ch2_ch2,
            _ => lb_ch3_ch2,
        }
    };

    let mut accum_pair = |i: usize, j: usize| {
        let d = min_image_vec(sys.positions[i], sys.positions[j], box_dims);
        let r2 = dot(d, d);
        if r2 < rc2 {
            let (sigma, epsilon) = lb_pair(sys.topology.site_kinds[i], sys.topology.site_kinds[j]);
            let (u, f_over_r) =
                lj_pair_energy_and_f_over_r(r2, sigma, epsilon, rc, sys.tail_convention);
            let fx = f_over_r * d[0];
            let fy = f_over_r * d[1];
            let fz = f_over_r * d[2];
            // Exact Newton's third law: computed once per pair, applied equal and opposite.
            forces[i][0] += fx;
            forces[i][1] += fy;
            forces[i][2] += fz;
            forces[j][0] -= fx;
            forces[j][1] -= fy;
            forces[j][2] -= fz;
            u_lj_pair += u;
            virial_pair += f_over_r * r2;
        }
    };

    if let Some(pair_list) = pairs {
        for &(iu, ju) in pair_list {
            accum_pair(iu as usize, ju as usize);
        }
    } else {
        for i in 0..n {
            for j in (i + 1)..n {
                if !sys.topology.is_excluded(i, j) {
                    accum_pair(i, j);
                }
            }
        }
    }

    let (u_lj_tail, p_tail) = match sys.tail_convention {
        TailConvention::AnalyticTail => {
            let (n_ch3, n_ch2) = sys.site_counts();
            analytic_lj_tail(n_ch3, n_ch2, &sys.params, sys.volume(), rc)
        }
        TailConvention::Truncated | TailConvention::TruncatedShifted => (0.0, 0.0),
    };

    let mut u_bond = 0.0;
    if mask.bonds {
        for &(i, j) in &sys.topology.bonds {
            let (u, fi, fj) = harmonic_bond_energy_forces(
                sys.positions[i],
                sys.positions[j],
                box_dims,
                sys.params.bond,
            );
            u_bond += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
        }
    }

    let mut u_angle = 0.0;
    if mask.angles {
        for &(i, j, k) in &sys.topology.angles {
            let (u, fi, fj, fk) = harmonic_angle_energy_forces(
                sys.positions[i],
                sys.positions[j],
                sys.positions[k],
                box_dims,
                sys.params.angle,
            );
            u_angle += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
            add_in_place(&mut forces[k], fk);
        }
    }

    let mut u_torsion = 0.0;
    if mask.torsions {
        for &(i, j, k, l) in &sys.topology.dihedrals {
            let (u, fi, fj, fk, fl) = rb_torsion_energy_forces(
                sys.positions[i],
                sys.positions[j],
                sys.positions[k],
                sys.positions[l],
                box_dims,
                sys.params.torsion_rb,
            );
            u_torsion += u;
            add_in_place(&mut forces[i], fi);
            add_in_place(&mut forces[j], fj);
            add_in_place(&mut forces[k], fk);
            add_in_place(&mut forces[l], fl);
        }
    }

    ForceEvaluation {
        u_lj_pair,
        u_lj_tail,
        u_bond,
        u_angle,
        u_torsion,
        virial_pair,
        p_tail,
        forces,
    }
}

#[inline]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn scale3(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn neg3(a: [f64; 3]) -> [f64; 3] {
    [-a[0], -a[1], -a[2]]
}

#[inline]
fn add_in_place(dst: &mut [f64; 3], src: [f64; 3]) {
    dst[0] += src[0];
    dst[1] += src[1];
    dst[2] += src[2];
}
