//! Pure-Rust *ab initio* RRHO / Grimme quasi-RRHO statistical mechanics compiler,
//! Curtiss atomization-to-`janaf-298.15K-formation` datum aligner, constrained
//! `C¹`-continuous 2-region `NASA-9` fitter, and Eyring TST + Wigner tunneling rate
//! compiler targeting `fs-thermochem` and `fs-gas` (`FW-54.09`, `ADR-125`).
//!
//! # Epistemic & No-Laundering Contract (`§6.0`, `NL-01`, `NL-05`)
//! - Every compiled `Nasa9StandardStateModelV1` card and `ArrheniusRateV1` rate carries
//!   `origin = Computed`, `epistemic = Estimated`, `admitted = false`, `grants = []`,
//!   `writes_to_chemdb = false`, and `provenance = "off-graph-probe:r004-abinitio"`.
//! - Auto-compiled thermochemical cards **never** enter `data/chemdb/` (`NL-01`).
//! - `#![forbid(unsafe_code)]`, zero FFI, zero external oracle path references.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;

use fchem_elements::Element;
use fs_evidence::ValidityDomain;
use fs_matdb::{ConstitutiveModelCard, InitialStatePolicy, LawId, LawParameter, Provenance};
use fs_qty::{MolarMass, Pressure, Temperature};
use fs_thermochem::kinetics::{ArrheniusRateV1, ReactionProgressRateQuantityV1};
use fs_thermochem::{
    ElementalReferenceIdV1, MolarEnergyQuantityV1, MolarThermalQuantityV1, NASA9_LAW_ID_V1,
    NASA9_LAW_VERSION_V1, NASA9_STATE_SCHEMA_VERSION_V1, Nasa9RegionV1, Nasa9StandardStateModelV1,
    ReferenceEquationOfStateV1, SpeciesId, StandardStateConventionV1, StandardStatePhaseV1,
    UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K, required_nasa9_parameter_dims,
};

use crate::scf::ScfError;
use crate::units::{
    AMU_TO_KG, BOHR_TO_M, C_LIGHT, ELECTRON_MASS_KG, H_PLANCK, HARTREE_TO_KJ_MOL, KB, NA, R_GAS,
};
use crate::{EpistemicColor, PROVENANCE_TAG};

/// Standard gas reference pressure `p° = 1 bar = 100,000 Pa` (IUPAC 1982 / NASA RP-1311).
pub const STANDARD_PRESSURE_1BAR_PA: f64 = 100_000.0;
/// Legacy `1 atm = 101,325 Pa` reference pressure (for explicit offset checks).
pub const STANDARD_PRESSURE_1ATM_PA: f64 = 101_325.0;
/// Canonical JANAF/NASA standard enthalpy-of-formation reference temperature [K].
pub const STANDARD_TEMP_298K: f64 = 298.15;
/// Canonical `fs-thermochem` elemental reference tag (`janaf-298.15K-formation`).
pub const JANAF_FORMATION_REF_ID: &str = "janaf-298.15K-formation";
/// Default Grimme (2012) quasi-RRHO damping crossover frequency `ω_0` [cm^-1].
pub const GRIMME_DEFAULT_OMEGA0_CM_INV: f64 = 100.0;
/// Default Grimme (2012) average molecular moment of inertia `B_av` [kg m^2].
pub const GRIMME_DEFAULT_B_AV_KG_M2: f64 = 1.0e-44;
/// Default lower temperature bound for compiled NASA-9 cards [K].
pub const NASA9_T_MIN_K: f64 = 200.0;
/// Default seam temperature joining low and high NASA-9 regions [K].
pub const NASA9_T_SEAM_K: f64 = 1000.0;
/// Default upper temperature bound for compiled NASA-9 cards [K].
pub const NASA9_T_MAX_K: f64 = 3000.0;
/// Wavenumber conversion `h c / k_B` [K / cm^-1] (exact 2019 SI).
const CM_INV_TO_K: f64 = 100.0 * H_PLANCK * C_LIGHT / KB;
/// Wavenumber conversion `h c N_A / 1000` [kJ / (mol * cm^-1)] (exact 2019 SI).
const CM_INV_TO_KJ_MOL: f64 = 100.0 * H_PLANCK * C_LIGHT * NA / 1_000.0;

// ============================================================================
// 1. Pinned Public-Domain CODATA-1989 / ATcT Atomic Reference Data
// ============================================================================

/// Pinned experimental atomic reference entry for Curtiss-style atomization-to-`ΔH_f°(298.15 K)`.
///
/// Citation: CODATA Key Values for Thermodynamics (Cox, Wagman & Medvedev, 1989, Hemisphere;
/// public-domain standard values), cross-checked with ATcT TN v1.122r (Ruscic et al., ANL).
#[derive(Clone, Copy, Debug)]
pub struct CodataAtomicRef {
    pub atomic_number: u8,
    pub symbol: &'static str,
    /// Experimental gas-phase atomic `ΔH_f°(0 K)` [kJ/mol per atom].
    pub dhf_0k_kj_mol: f64,
    /// Standard-state elemental thermal increment `H°_elem(298.15 K) - H°_elem(0 K)` [kJ/mol per atom].
    pub elem_h298_minus_h0_kj_mol: f64,
    /// Non-relativistic atomic spin-orbit stabilization `ΔE_SO = E_J(ground) - E_avg` [kJ/mol].
    pub spin_orbit_kj_mol: f64,
    /// Ground-multiplet fine-structure levels `(degeneracy 2J+1, excitation cm^-1)`.
    pub fine_structure_levels: &'static [(u32, f64)],
    pub standard_state_label: &'static str,
}

const LEVELS_DOUBLET_S: &[(u32, f64)] = &[(2, 0.0)];
const LEVELS_SINGLET_S: &[(u32, f64)] = &[(1, 0.0)];
const LEVELS_QUARTET_S: &[(u32, f64)] = &[(4, 0.0)];
const LEVELS_C_3P: &[(u32, f64)] = &[(1, 0.0), (3, 16.40), (5, 43.40)];
const LEVELS_O_3P: &[(u32, f64)] = &[(5, 0.0), (3, 158.265), (1, 226.977)];
const LEVELS_F_2P: &[(u32, f64)] = &[(4, 0.0), (2, 404.141)];
const LEVELS_S_3P: &[(u32, f64)] = &[(5, 0.0), (3, 396.055), (1, 573.640)];
const LEVELS_CL_2P: &[(u32, f64)] = &[(4, 0.0), (2, 882.3515)];

/// Look up pinned CODATA-1989 / ATcT atomic thermochemical reference data for atomic number `z`.
pub fn codata_atomic_ref(z: u8) -> Result<CodataAtomicRef, ScfError> {
    let entry = match z {
        1 => CodataAtomicRef {
            atomic_number: 1,
            symbol: "H",
            dhf_0k_kj_mol: 216.034,
            elem_h298_minus_h0_kj_mol: 4.234,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_DOUBLET_S,
            standard_state_label: "0.5 H2(g)",
        },
        2 => CodataAtomicRef {
            atomic_number: 2,
            symbol: "He",
            dhf_0k_kj_mol: 0.0,
            elem_h298_minus_h0_kj_mol: 2.5 * R_GAS * STANDARD_TEMP_298K / 1_000.0,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_SINGLET_S,
            standard_state_label: "He(g)",
        },
        6 => CodataAtomicRef {
            atomic_number: 6,
            symbol: "C",
            dhf_0k_kj_mol: 711.185,
            elem_h298_minus_h0_kj_mol: 1.050,
            spin_orbit_kj_mol: -0.3541,
            fine_structure_levels: LEVELS_C_3P,
            standard_state_label: "C(cr, graphite)",
        },
        7 => CodataAtomicRef {
            atomic_number: 7,
            symbol: "N",
            dhf_0k_kj_mol: 470.820,
            elem_h298_minus_h0_kj_mol: 4.335,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_QUARTET_S,
            standard_state_label: "0.5 N2(g)",
        },
        8 => CodataAtomicRef {
            atomic_number: 8,
            symbol: "O",
            dhf_0k_kj_mol: 246.790,
            elem_h298_minus_h0_kj_mol: 4.340,
            spin_orbit_kj_mol: -0.9328,
            fine_structure_levels: LEVELS_O_3P,
            standard_state_label: "0.5 O2(g)",
        },
        9 => CodataAtomicRef {
            atomic_number: 9,
            symbol: "F",
            dhf_0k_kj_mol: 77.275,
            elem_h298_minus_h0_kj_mol: 4.4125,
            spin_orbit_kj_mol: -1.6115,
            fine_structure_levels: LEVELS_F_2P,
            standard_state_label: "0.5 F2(g)",
        },
        10 => CodataAtomicRef {
            atomic_number: 10,
            symbol: "Ne",
            dhf_0k_kj_mol: 0.0,
            elem_h298_minus_h0_kj_mol: 2.5 * R_GAS * STANDARD_TEMP_298K / 1_000.0,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_SINGLET_S,
            standard_state_label: "Ne(g)",
        },
        11 => CodataAtomicRef {
            atomic_number: 11,
            symbol: "Na",
            dhf_0k_kj_mol: 107.760,
            elem_h298_minus_h0_kj_mol: 6.460,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_DOUBLET_S,
            standard_state_label: "Na(cr)",
        },
        15 => CodataAtomicRef {
            atomic_number: 15,
            symbol: "P",
            dhf_0k_kj_mol: 315.665,
            elem_h298_minus_h0_kj_mol: 5.360,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_QUARTET_S,
            standard_state_label: "P(cr, white)",
        },
        16 => CodataAtomicRef {
            atomic_number: 16,
            symbol: "S",
            dhf_0k_kj_mol: 274.735,
            elem_h298_minus_h0_kj_mol: 4.412,
            spin_orbit_kj_mol: -2.3536,
            fine_structure_levels: LEVELS_S_3P,
            standard_state_label: "S(cr, rhombic)",
        },
        17 => CodataAtomicRef {
            atomic_number: 17,
            symbol: "Cl",
            dhf_0k_kj_mol: 119.621,
            elem_h298_minus_h0_kj_mol: 4.5905,
            spin_orbit_kj_mol: -3.5184,
            fine_structure_levels: LEVELS_CL_2P,
            standard_state_label: "0.5 Cl2(g)",
        },
        18 => CodataAtomicRef {
            atomic_number: 18,
            symbol: "Ar",
            dhf_0k_kj_mol: 0.0,
            elem_h298_minus_h0_kj_mol: 2.5 * R_GAS * STANDARD_TEMP_298K / 1_000.0,
            spin_orbit_kj_mol: 0.0,
            fine_structure_levels: LEVELS_SINGLET_S,
            standard_state_label: "Ar(g)",
        },
        _ => {
            return Err(ScfError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("no pinned CODATA atomic reference entry for Z={z}"),
                "Add a public-domain CODATA/ATcT atomic ΔH_f°(0 K) and elemental thermal increment entry.",
            ));
        }
    };
    Ok(entry)
}

// ============================================================================
// 2. Automated Exact Proper Rotational Symmetry Number (SO(3) Enumeration)
// ============================================================================

#[inline]
fn v_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn v_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn v_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn v_norm(a: [f64; 3]) -> f64 {
    v_dot(a, a).sqrt()
}

/// Build an orthonormal right-handed basis matrix `F` (columns `e1, e2, e3`) from two non-collinear vectors.
fn orthonormal_frame(a: [f64; 3], b: [f64; 3]) -> Option<[[f64; 3]; 3]> {
    let na = v_norm(a);
    if na <= 1.0e-12 {
        return None;
    }
    let e1 = [a[0] / na, a[1] / na, a[2] / na];
    let c = v_cross(e1, b);
    let nc = v_norm(c);
    if nc <= 1.0e-12 {
        return None;
    }
    let e3 = [c[0] / nc, c[1] / nc, c[2] / nc];
    let e2 = v_cross(e3, e1);
    Some([e1, e2, e3])
}

/// Compute proper rotation matrix `R = F_dst * F_src^T` in `SO(3)` (stored row-major).
fn rotation_between_frames(src: [[f64; 3]; 3], dst: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut r = [[0.0_f64; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            r[row][col] =
                dst[0][row] * src[0][col] + dst[1][row] * src[1][col] + dst[2][row] * src[2][col];
        }
    }
    r
}

#[inline]
fn mat3_mul_vec(r: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        r[0][0] * v[0] + r[0][1] * v[1] + r[0][2] * v[2],
        r[1][0] * v[0] + r[1][1] * v[1] + r[1][2] * v[2],
        r[2][0] * v[0] + r[2][1] * v[1] + r[2][2] * v[2],
    ]
}

/// Compute mass-weighted principal moments of inertia `[I_0 <= I_1 <= I_2]` [amu * Bohr^2]
/// via exact symmetric 3x3 Jacobi eigendecomposition.
pub fn principal_moments_amu_bohr2(
    masses_da: &[f64],
    coords_bohr: &[[f64; 3]],
) -> Result<([f64; 3], [f64; 3], bool), ScfError> {
    let n = masses_da.len();
    if n == 0 || coords_bohr.len() != n {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "empty or mismatched masses and coordinates",
            "Provide non-empty matching atomic masses and coordinates.",
        ));
    }
    let mut m_tot = 0.0_f64;
    let mut com = [0.0_f64; 3];
    for (&m, &r) in masses_da.iter().zip(coords_bohr.iter()) {
        if !m.is_finite() || m <= 0.0 || !r[0].is_finite() || !r[1].is_finite() || !r[2].is_finite()
        {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                "non-finite or non-positive mass/coordinate in inertia tensor",
                "Verify atomic masses (> 0) and Cartesian coordinates.",
            ));
        }
        m_tot += m;
        com[0] += m * r[0];
        com[1] += m * r[1];
        com[2] += m * r[2];
    }
    com[0] /= m_tot;
    com[1] /= m_tot;
    com[2] /= m_tot;
    if n == 1 {
        return Ok(([0.0, 0.0, 0.0], com, false));
    }
    let mut it = [[0.0_f64; 3]; 3];
    for (&m, &r) in masses_da.iter().zip(coords_bohr.iter()) {
        let d = v_sub(r, com);
        let r2 = v_dot(d, d);
        it[0][0] += m * (r2 - d[0] * d[0]);
        it[1][1] += m * (r2 - d[1] * d[1]);
        it[2][2] += m * (r2 - d[2] * d[2]);
        it[0][1] -= m * d[0] * d[1];
        it[0][2] -= m * d[0] * d[2];
        it[1][2] -= m * d[1] * d[2];
    }
    it[1][0] = it[0][1];
    it[2][0] = it[0][2];
    it[2][1] = it[1][2];

    // Exact 3x3 cyclic Jacobi sweeps (converges to machine precision in < 10 sweeps).
    for _ in 0..40 {
        let mut best = (0usize, 1usize, it[0][1].abs());
        for &(p, q) in &[(0, 2), (1, 2)] {
            let v = it[p][q].abs();
            if v > best.2 {
                best = (p, q, v);
            }
        }
        if best.2 <= 1.0e-15 * (it[0][0].abs() + it[1][1].abs() + it[2][2].abs()).max(1.0) {
            break;
        }
        let (p, q, _) = best;
        let tau = (it[q][q] - it[p][p]) / (2.0 * it[p][q]);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;
        let app = it[p][p] - t * it[p][q];
        let aqq = it[q][q] + t * it[p][q];
        it[p][p] = app;
        it[q][q] = aqq;
        it[p][q] = 0.0;
        it[q][p] = 0.0;
        let r = 3 - p - q;
        let arp = c * it[r][p] - s * it[r][q];
        let arq = s * it[r][p] + c * it[r][q];
        it[r][p] = arp;
        it[p][r] = arp;
        it[r][q] = arq;
        it[q][r] = arq;
    }
    let mut eigs = [it[0][0].max(0.0), it[1][1].max(0.0), it[2][2].max(0.0)];
    eigs.sort_by(f64::total_cmp);
    let is_linear = eigs[2] > 0.0 && eigs[0] <= 1.0e-5 * eigs[2];
    Ok((eigs, com, is_linear))
}

/// Automatically detect the exact **external rotational symmetry number `σ`** (`|G ∩ SO(3)|`)
/// by enumerating all distinct proper 3-D rotations mapping `(Z_i, mass_i, r_i)` onto an
/// equivalent atom within `tol_bohr` (recommended `0.02` Bohr for DFT-optimized geometries).
///
/// Exact for every finite molecular point group (`H2: 2, HF: 1, H2O: 2, CO2: 2, NH3: 3,
/// CH4: 12, C2H4: 4, C6H6: 12, SF6: 24`, plus isotopologue symmetry breaking e.g. `HD: 1`).
pub fn detect_rotational_symmetry_number(
    atomic_numbers: &[u8],
    masses_da: &[f64],
    coords_bohr: &[[f64; 3]],
    tol_bohr: f64,
) -> Result<u32, ScfError> {
    let n = atomic_numbers.len();
    if n == 0 || masses_da.len() != n || coords_bohr.len() != n {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "empty or mismatched inputs to rotational symmetry detector",
            "Supply matching non-empty Z, masses, and coordinates.",
        ));
    }
    if !tol_bohr.is_finite() || tol_bohr <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("invalid symmetry tolerance tol_bohr={tol_bohr}"),
            "Provide a finite positive tolerance (e.g. 0.02 Bohr).",
        ));
    }
    if n == 1 {
        return Ok(1);
    }
    let (_eigs, com, is_linear) = principal_moments_amu_bohr2(masses_da, coords_bohr)?;
    let centered: Vec<[f64; 3]> = coords_bohr.iter().map(|&r| v_sub(r, com)).collect();
    let same_species = |i: usize, j: usize| -> bool {
        atomic_numbers[i] == atomic_numbers[j] && (masses_da[i] - masses_da[j]).abs() <= 1.0e-3
    };

    if is_linear {
        // Check D_inf_h (inversion through COM preserves all atoms -> sigma = 2) vs C_inf_v (1).
        let mut used = vec![false; n];
        let mut inv_ok = true;
        for i in 0..n {
            let target = [-centered[i][0], -centered[i][1], -centered[i][2]];
            let mut best_j: Option<(usize, f64)> = None;
            for j in 0..n {
                if !used[j] && same_species(i, j) {
                    let d = v_norm(v_sub(centered[j], target));
                    if d <= tol_bohr && best_j.is_none_or(|b| d < b.1) {
                        best_j = Some((j, d));
                    }
                }
            }
            if let Some((j, _)) = best_j {
                used[j] = true;
            } else {
                inv_ok = false;
                break;
            }
        }
        return Ok(if inv_ok { 2 } else { 1 });
    }

    // Nonlinear molecule: every R in SO(3) is uniquely determined by the images of any two
    // atoms (a, b) that are non-collinear with the center of mass!
    let radii: Vec<f64> = centered.iter().map(|&r| v_norm(r)).collect();
    let mut best_pair: Option<(usize, usize, f64)> = None;
    for a in 0..n {
        if radii[a] <= tol_bohr {
            continue;
        }
        for b in (a + 1)..n {
            if radii[b] <= tol_bohr {
                continue;
            }
            let area = v_norm(v_cross(centered[a], centered[b]));
            if area > 1.0e-4 && best_pair.is_none_or(|bp| area > bp.2) {
                best_pair = Some((a, b, area));
            }
        }
    }
    let Some((a, b, _)) = best_pair else {
        return Ok(1);
    };
    let Some(src_frame) = orthonormal_frame(centered[a], centered[b]) else {
        return Ok(1);
    };
    let d_ab = v_norm(v_sub(centered[a], centered[b]));
    let mut perms: BTreeSet<Vec<usize>> = BTreeSet::new();

    for ap in 0..n {
        if !same_species(a, ap) || (radii[ap] - radii[a]).abs() > tol_bohr {
            continue;
        }
        for bp in 0..n {
            if bp == ap || !same_species(b, bp) || (radii[bp] - radii[b]).abs() > tol_bohr {
                continue;
            }
            if (v_norm(v_sub(centered[ap], centered[bp])) - d_ab).abs() > 2.0 * tol_bohr {
                continue;
            }
            let Some(dst_frame) = orthonormal_frame(centered[ap], centered[bp]) else {
                continue;
            };
            let rot = rotation_between_frames(src_frame, dst_frame);
            let mut perm = vec![0usize; n];
            let mut used = vec![false; n];
            let mut ok = true;
            for i in 0..n {
                let mapped = mat3_mul_vec(rot, centered[i]);
                let mut hit: Option<(usize, f64)> = None;
                for j in 0..n {
                    if !used[j] && same_species(i, j) {
                        let d = v_norm(v_sub(centered[j], mapped));
                        if d <= tol_bohr && hit.is_none_or(|h| d < h.1) {
                            hit = Some((j, d));
                        }
                    }
                }
                if let Some((j, _)) = hit {
                    used[j] = true;
                    perm[i] = j;
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                perms.insert(perm);
            }
        }
    }
    // Always include identity, then prune to the largest subset closed under inversion and
    // composition so slightly noisy DFT geometries can never return an impossible non-subgroup σ
    // (e.g. σ = 6 inside A_4!).
    let identity: Vec<usize> = (0..n).collect();
    perms.insert(identity.clone());
    loop {
        let mut to_remove: Vec<Vec<usize>> = Vec::new();
        for p in &perms {
            let mut inv = vec![0usize; n];
            for (i, &pi) in p.iter().enumerate() {
                inv[pi] = i;
            }
            if !perms.contains(&inv) {
                to_remove.push(p.clone());
                continue;
            }
            // If p's cyclic subgroup exits perms, p cannot belong to any subgroup contained in perms.
            let mut cur = p.clone();
            let mut ok_cyc = true;
            for _ in 0..=perms.len() {
                if cur == identity {
                    break;
                }
                let next: Vec<usize> = (0..n).map(|i| p[cur[i]]).collect();
                if !perms.contains(&next) {
                    ok_cyc = false;
                    break;
                }
                cur = next;
            }
            if !ok_cyc {
                to_remove.push(p.clone());
            }
        }
        if !to_remove.is_empty() {
            for r in to_remove {
                perms.remove(&r);
            }
            continue;
        }
        // Check pairwise closure p o q in perms; if violated, drop the non-identity element involved
        // in the most missing compositions (deterministic lexicographic tie-break).
        let mut bad_cnt: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
        for p in &perms {
            for q in &perms {
                let comp: Vec<usize> = (0..n).map(|i| p[q[i]]).collect();
                if !perms.contains(&comp) {
                    if *p != identity {
                        *bad_cnt.entry(p.clone()).or_insert(0) += 1;
                    }
                    if *q != identity {
                        *bad_cnt.entry(q.clone()).or_insert(0) += 1;
                    }
                }
            }
        }
        if let Some((worst, _)) = bad_cnt
            .into_iter()
            .max_by(|(pa, ca), (pb, cb)| ca.cmp(cb).then_with(|| pb.cmp(pa)))
        {
            perms.remove(&worst);
        } else {
            break;
        }
    }
    Ok((perms.len().max(1)) as u32)
}

// ============================================================================
// 3. RRHO + Grimme (2012) Quasi-RRHO Statistical Mechanics
// ============================================================================

/// Low-frequency vibrational entropy/enthalpy treatment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum QuasiRrhoMode {
    /// Strict ideal-gas rigid-rotor harmonic oscillator (diverges as `ν -> 0`).
    PureRrho,
    /// Grimme (2012) free-rotor entropy damping (`Chem. Eur. J.` 18:9955) with matching
    /// Head-Gordon (2015) enthalpy/heat-capacity damping so `dH/dT == C_p` and `dS/dT == C_p/T`
    /// hold identically at all temperatures!
    Grimme2012 {
        omega_0_cm_inv: f64,
        b_av_kg_m2: f64,
    },
}

impl Default for QuasiRrhoMode {
    fn default() -> Self {
        Self::Grimme2012 {
            omega_0_cm_inv: GRIMME_DEFAULT_OMEGA0_CM_INV,
            b_av_kg_m2: GRIMME_DEFAULT_B_AV_KG_M2,
        }
    }
}

/// Molecular geometric/vibrational/electronic inputs for ideal-gas RRHO evaluation.
#[derive(Clone, Debug)]
pub struct RrhoSpeciesInput {
    pub label: String,
    pub atomic_numbers: Vec<u8>,
    pub masses_da: Vec<f64>,
    pub coords_bohr: Vec<[f64; 3]>,
    pub charge: i32,
    pub spin_2s: u32,
    /// Electronic energy `E_elec` [E_h].
    pub e_elec_eh: f64,
    /// Harmonic vibrational frequencies [cm^-1]; negative (imaginary) modes are excluded from
    /// bound partition functions automatically (and recorded if this is a TS).
    pub frequencies_cm_inv: Vec<f64>,
    /// External rotational symmetry number `σ` (`>= 1`).
    pub sigma_rot: u32,
    /// Optional explicit atomic/molecular electronic multiplet levels `(2J+1, E_cm_inv)`.
    /// `None` uses standard spin-only degeneracy `g_e = 2S + 1`.
    pub electronic_levels: Option<Vec<(u32, f64)>>,
}

/// Ideal-gas standard-state molar thermochemical properties at `(T, p°)`.
#[derive(Clone, Copy, Debug)]
pub struct RrhoPoint {
    pub temp_k: f64,
    pub pressure_pa: f64,
    pub is_monatomic: bool,
    pub is_linear: bool,
    pub sigma_rot: u32,
    /// Harmonic zero-point energy `0.5 * sum_{ν>0} h c ν` [kJ/mol].
    pub zpe_kj_mol: f64,
    /// Thermal enthalpy increment `H°(T) - H°(0 K)` (excludes ZPE and `E_elec`) [kJ/mol].
    pub h_thermal_0_to_t_kj_mol: f64,
    /// Total enthalpy correction `ZPE + [H°(T) - H°(0 K)]` [kJ/mol].
    pub h_corr_kj_mol: f64,
    /// Constant-pressure molar heat capacity `C_p°(T)` [J/(mol K)].
    pub cp_j_mol_k: f64,
    /// Standard molar entropy `S°(T, p°)` [J/(mol K)].
    pub s_total_j_mol_k: f64,
    pub s_trans_j_mol_k: f64,
    pub s_rot_j_mol_k: f64,
    pub s_vib_j_mol_k: f64,
    pub s_elec_j_mol_k: f64,
    /// Total Gibbs energy correction `H_corr - T * S°` [kJ/mol].
    pub g_corr_kj_mol: f64,
    /// Raw total standard-state enthalpy `E_elec + H_corr` [E_h].
    pub h_raw_eh: f64,
    /// Raw total standard-state Gibbs energy `E_elec + G_corr` [E_h].
    pub g_raw_eh: f64,
}

fn electronic_partition_thermo(
    temp_k: f64,
    spin_2s: u32,
    levels: Option<&[(u32, f64)]>,
) -> Result<(f64, f64, f64), ScfError> {
    let Some(lv) = levels else {
        let g = f64::from(spin_2s) + 1.0;
        return Ok((0.0, 0.0, R_GAS * g.ln()));
    };
    if lv.is_empty() {
        let g = f64::from(spin_2s) + 1.0;
        return Ok((0.0, 0.0, R_GAS * g.ln()));
    }
    for &(g, e_cm) in lv {
        if g == 0 || !e_cm.is_finite() {
            return Err(ScfError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("invalid electronic level (g={g}, E={e_cm} cm^-1)"),
                "Every electronic multiplet level requires degeneracy g >= 1 and finite energy.",
            ));
        }
    }
    let e_min = lv.iter().map(|&(_, e)| e).fold(f64::INFINITY, f64::min);
    let mut q = 0.0_f64;
    let mut sum_x = 0.0_f64;
    let mut sum_x2 = 0.0_f64;
    for &(g, e_cm) in lv {
        let x = (e_cm - e_min) * CM_INV_TO_K / temp_k;
        if x < 700.0 {
            let w = f64::from(g) * (-x).exp();
            q += w;
            sum_x += w * x;
            sum_x2 += w * x * x;
        }
    }
    if !(q.is_finite() && q > 0.0) {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("electronic partition function underflowed/non-finite (q={q})"),
            "Verify electronic level energies and temperature.",
        ));
    }
    let avg_x = sum_x / q;
    let var_x = (sum_x2 / q - avg_x * avg_x).max(0.0);
    let h_kj = R_GAS * temp_k * avg_x / 1_000.0;
    let cp_j = R_GAS * var_x;
    let s_j = R_GAS * (q.ln() + avg_x);
    Ok((h_kj, cp_j, s_j))
}

/// Evaluate exact RRHO or Grimme (2012) quasi-RRHO thermochemistry at `(temp_k, pressure_pa)`.
pub fn eval_rrho_point(
    sp: &RrhoSpeciesInput,
    temp_k: f64,
    pressure_pa: f64,
    mode: QuasiRrhoMode,
) -> Result<RrhoPoint, ScfError> {
    if !temp_k.is_finite() || temp_k <= 0.0 || !pressure_pa.is_finite() || pressure_pa <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("invalid (T={temp_k}, p={pressure_pa}) in RRHO evaluation"),
            "Supply strictly positive finite temperature [K] and pressure [Pa].",
        ));
    }
    if sp.sigma_rot == 0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("species '{}' has sigma_rot == 0", sp.label),
            "External rotational symmetry number σ must be >= 1.",
        ));
    }
    if !sp.e_elec_eh.is_finite() {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("species '{}' has non-finite e_elec_eh", sp.label),
            "Provide a converged finite electronic energy.",
        ));
    }
    if sp.atomic_numbers.is_empty()
        || sp.atomic_numbers.len() != sp.masses_da.len()
        || sp.atomic_numbers.len() != sp.coords_bohr.len()
    {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("species '{}' has empty or mismatched atomic_numbers/masses/coords", sp.label),
            "Supply matching non-empty Z, atomic masses, and Cartesian coordinates.",
        ));
    }
    let (eigs_amu_b2, _, is_linear) = principal_moments_amu_bohr2(&sp.masses_da, &sp.coords_bohr)?;
    let n = sp.atomic_numbers.len();
    let is_monatomic = n == 1;
    if !is_monatomic && (eigs_amu_b2[2] <= 0.0 || (!is_linear && eigs_amu_b2[0] <= 0.0)) {
        return Err(ScfError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            format!("species '{}' has degenerate zero principal moment of inertia {eigs_amu_b2:?}", sp.label),
            "Ensure distinct non-coincident atomic coordinates.",
        ));
    }
    let total_mass_kg: f64 =
        sp.masses_da.iter().sum::<f64>() * AMU_TO_KG - f64::from(sp.charge) * ELECTRON_MASS_KG;
    if !(total_mass_kg.is_finite() && total_mass_kg > 0.0) {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("species '{}' has non-positive ion mass after charge correction", sp.label),
            "Verify atomic masses and total charge.",
        ));
    }

    // 1. Translational (Sackur-Tetrode ideal gas)
    let q_trans_arg = (2.0 * PI * total_mass_kg * KB * temp_k / (H_PLANCK * H_PLANCK)).powf(1.5)
        * (KB * temp_k / pressure_pa);
    let s_trans = R_GAS * (2.5 + q_trans_arg.ln());
    let h_trans_kj = 2.5 * R_GAS * temp_k / 1_000.0;
    let cp_trans = 2.5 * R_GAS;

    // 2. Rotational (classical rigid rotor)
    let inertia_scale = AMU_TO_KG * BOHR_TO_M * BOHR_TO_M;
    let sigma = f64::from(sp.sigma_rot);
    let (h_rot_kj, cp_rot, s_rot) = if is_monatomic {
        (0.0, 0.0, 0.0)
    } else if is_linear {
        let i_kg_m2 = 0.5 * (eigs_amu_b2[1] + eigs_amu_b2[2]) * inertia_scale;
        let theta_r = (H_PLANCK * H_PLANCK) / (8.0 * PI * PI * i_kg_m2 * KB);
        let q_rot = temp_k / (sigma * theta_r);
        (R_GAS * temp_k / 1_000.0, R_GAS, R_GAS * (1.0 + q_rot.ln()))
    } else {
        let ia = eigs_amu_b2[0] * inertia_scale;
        let ib = eigs_amu_b2[1] * inertia_scale;
        let ic = eigs_amu_b2[2] * inertia_scale;
        let fac = (H_PLANCK * H_PLANCK) / (8.0 * PI * PI * KB);
        let ta = fac / ia;
        let tb = fac / ib;
        let tc = fac / ic;
        let ln_q_rot = 0.5 * PI.ln() - sigma.ln() + 1.5 * temp_k.ln()
            - 0.5 * (ta.ln() + tb.ln() + tc.ln());
        (
            1.5 * R_GAS * temp_k / 1_000.0,
            1.5 * R_GAS,
            R_GAS * (1.5 + ln_q_rot),
        )
    };

    // 3. Electronic
    let (h_elec_kj, cp_elec, s_elec) =
        electronic_partition_thermo(temp_k, sp.spin_2s, sp.electronic_levels.as_deref())?;

    if let QuasiRrhoMode::Grimme2012 {
        omega_0_cm_inv,
        b_av_kg_m2,
    } = mode
        && (!omega_0_cm_inv.is_finite()
            || omega_0_cm_inv <= 0.0
            || !b_av_kg_m2.is_finite()
            || b_av_kg_m2 <= 0.0)
    {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "invalid Grimme quasi-RRHO parameters",
            "Require finite omega_0_cm_inv > 0 and b_av_kg_m2 > 0.",
        ));
    }

    // 4. Vibrational (real positive modes only; imaginary TS modes excluded)
    let mut zpe_kj = 0.0_f64;
    let mut h_vib_kj = 0.0_f64;
    let mut cp_vib = 0.0_f64;
    let mut s_vib = 0.0_f64;
    for &nu in &sp.frequencies_cm_inv {
        if !nu.is_finite() {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("non-finite vibrational frequency in species '{}'", sp.label),
                "Verify Hessian diagonalization output.",
            ));
        }
        if nu <= 0.0 {
            continue;
        }
        zpe_kj += 0.5 * nu * CM_INV_TO_KJ_MOL;
        let theta_v = nu * CM_INV_TO_K;
        let x = theta_v / temp_k;
        let (hv_j, cv_j, sv_j) = if x > 500.0 {
            (0.0, 0.0, 0.0)
        } else if x < 1.0e-12 {
            // Avoid 0/0 cancellation when nu -> 0+ (x underflowing toward 0.0).
            let hv = R_GAS * temp_k * (1.0 - 0.5 * x);
            let cv = R_GAS;
            let sv = if x > 0.0 {
                R_GAS * (1.0 - x.ln())
            } else {
                f64::INFINITY
            };
            (hv, cv, sv)
        } else if x < 1.0e-7 {
            // Smooth small-x Taylor expansion for pure RRHO (avoids 0/0 cancellation).
            let em1 = x.exp_m1();
            let hv = R_GAS * temp_k * (x / em1);
            let cv = R_GAS * (1.0 - x * x / 12.0);
            let sv = R_GAS * (x / em1 - (-(-x).exp_m1()).ln());
            (hv, cv, sv)
        } else {
            let em1 = x.exp_m1();
            let neg_ex = (-x).exp();
            let x_over_em1 = x / em1;
            let hv = R_GAS * theta_v / em1;
            let ratio = x / (2.0 * (0.5 * x).sinh());
            let cv = R_GAS * ratio * ratio;
            let sv = R_GAS * (x_over_em1 - (-neg_ex).ln_1p());
            (hv, cv, sv)
        };

        match mode {
            QuasiRrhoMode::PureRrho => {
                h_vib_kj += hv_j / 1_000.0;
                cp_vib += cv_j;
                s_vib += sv_j;
            }
            QuasiRrhoMode::Grimme2012 {
                omega_0_cm_inv,
                b_av_kg_m2,
            } => {
                if !omega_0_cm_inv.is_finite()
                    || omega_0_cm_inv <= 0.0
                    || !b_av_kg_m2.is_finite()
                    || b_av_kg_m2 <= 0.0
                {
                    return Err(ScfError::new(
                        "FCHEM-RUNG-OUT-OF-DOMAIN",
                        "invalid Grimme quasi-RRHO parameters",
                        "Require finite omega_0_cm_inv > 0 and b_av_kg_m2 > 0.",
                    ));
                }
                let r = omega_0_cm_inv / nu;
                let r2 = r * r;
                let w = if r2 > 1.0e75 {
                    0.0
                } else {
                    1.0 / (1.0 + r2 * r2)
                };
                // Free-rotor effective moment mu' = mu * B_av / (mu + B_av) = B_av / (1 + B_av / mu).
                let inv_mu = 8.0 * PI * PI * (100.0 * C_LIGHT * nu) / H_PLANCK;
                let mu_prime = b_av_kg_m2 / (1.0 + b_av_kg_m2 * inv_mu);
                let sr_j = R_GAS
                    * (0.5
                        + 0.5
                            * (8.0 * PI * PI * PI * mu_prime * KB * temp_k
                                / (H_PLANCK * H_PLANCK))
                            .ln());
                let hr_j = 0.5 * R_GAS * temp_k;
                let cr_j = 0.5 * R_GAS;
                // Wait: guard w == 0 so 0 * inf = NaN never occurs as nu -> 0!
                let s_term = if w == 0.0 {
                    sr_j
                } else {
                    w * sv_j + (1.0 - w) * sr_j
                };
                h_vib_kj += (w * hv_j + (1.0 - w) * hr_j) / 1_000.0;
                cp_vib += w * cv_j + (1.0 - w) * cr_j;
                s_vib += s_term;
            }
        }
    }

    let h_thermal_kj = h_trans_kj + h_rot_kj + h_elec_kj + h_vib_kj;
    let h_corr_kj = zpe_kj + h_thermal_kj;
    let cp_tot = cp_trans + cp_rot + cp_elec + cp_vib;
    let s_tot = s_trans + s_rot + s_elec + s_vib;
    let g_corr_kj = h_corr_kj - temp_k * s_tot / 1_000.0;
    let h_raw_eh = sp.e_elec_eh + h_corr_kj / HARTREE_TO_KJ_MOL;
    let g_raw_eh = sp.e_elec_eh + g_corr_kj / HARTREE_TO_KJ_MOL;
    if !(cp_tot.is_finite() && s_tot.is_finite() && h_raw_eh.is_finite() && g_raw_eh.is_finite()) {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("non-finite RRHO output for '{}' (cp={cp_tot}, s={s_tot})", sp.label),
            "Enable Grimme2012 quasi-RRHO damping for near-zero vibrational modes.",
        ));
    }

    Ok(RrhoPoint {
        temp_k,
        pressure_pa,
        is_monatomic,
        is_linear,
        sigma_rot: sp.sigma_rot,
        zpe_kj_mol: zpe_kj,
        h_thermal_0_to_t_kj_mol: h_thermal_kj,
        h_corr_kj_mol: h_corr_kj,
        cp_j_mol_k: cp_tot,
        s_total_j_mol_k: s_tot,
        s_trans_j_mol_k: s_trans,
        s_rot_j_mol_k: s_rot,
        s_vib_j_mol_k: s_vib,
        s_elec_j_mol_k: s_elec,
        g_corr_kj_mol: g_corr_kj,
        h_raw_eh,
        g_raw_eh,
    })
}

// ============================================================================
// 4. Exact Curtiss Atomization-to-ΔH_f°(298.15 K) Datum Alignment
// ============================================================================

/// Summary of the exact Curtiss (1997) atomization datum alignment to `"janaf-298.15K-formation"`.
#[derive(Clone, Debug)]
pub struct AtomizationDatumReceipt {
    /// Total atomization energy at 0 K: `sum n_a E_0(a) - (E_elec(M) + ZPE(M))` [kJ/mol].
    pub tae_0k_kj_mol: f64,
    /// `ΔH_f°(M, 0 K) = sum n_a ΔH_f°(a, 0 K) - TAE_0` [kJ/mol].
    pub dhf_0k_kj_mol: f64,
    /// Sum of standard-state elemental thermal increments `sum n_a [H°_elem(298.15) - H°_elem(0)]` [kJ/mol].
    pub sum_elem_thermal_kj_mol: f64,
    /// Molecular thermal increment `H°(M, 298.15 K) - H°(M, 0 K)` [kJ/mol].
    pub mol_h298_minus_h0_kj_mol: f64,
    /// Disclosed sum of atomic spin-orbit stabilizations `sum n_a ΔE_SO(a)` [kJ/mol].
    pub atomic_spin_orbit_sum_kj_mol: f64,
    /// Whether `atomic_spin_orbit_sum_kj_mol` was applied to `E_0(a)`.
    pub spin_orbit_applied: bool,
    /// Aligned standard enthalpy of formation `ΔH_f°(M, 298.15 K)` [kJ/mol] on `janaf-298.15K-formation`.
    pub dhf_298k_kj_mol: f64,
}

/// Convert raw DFT electronic energy + 298.15 K RRHO point into `"janaf-298.15K-formation"`
/// `ΔH_f°(M^q, 298.15 K)` via the exact Curtiss atomization equation under the **JANAF / ATcT
/// thermal-electron convention** (`elements -> M^q(g) + q e^-(g)`, adding
/// `+ q * (2.5 R * 298.15 K) = + q * 6.197393 kJ/mol`):
///
/// ```text
/// ΔH_f°(M^q, 298.15 K)
///   = sum_a n_a * [ΔH_f°(a, 0 K) - (H°_elem(a, 298.15) - H°_elem(a, 0))]
///     - [sum_a n_a * (E_0(a) + ΔE_SO(a)) - (E_elec(M^q) + ΔE_SO(M^q) + ZPE(M^q))]
///     + [H°(M^q, 298.15 K) - H°(M^q, 0 K)]
///     + q * [H°(e^-, 298.15 K) - H°(e^-, 0 K)]
/// ```
///
/// When `apply_spin_orbit == true` and `M^q` is a neutral isolated atom (`atomic_numbers.len() == 1
/// && charge == 0`), `ΔE_SO(M)` is applied consistently to both `E_0(a)` and `E_elec(M)` so atomic
/// species reproduce their exact pinned `ΔH_f°(0 K)`. For any element- and charge-conserving
/// reaction without free `e^-`, arbitrary shifts to `atomic_energies_eh[z]` and the electron term
/// cancel identically to `< 1e-12 kJ/mol`.
pub fn curtiss_dhf_298_kj_mol(
    atomic_numbers: &[u8],
    charge: i32,
    e_elec_eh: f64,
    rrho_298: &RrhoPoint,
    atomic_energies_eh: &BTreeMap<u8, f64>,
    apply_spin_orbit: bool,
) -> Result<AtomizationDatumReceipt, ScfError> {
    if atomic_numbers.is_empty() {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "empty atomic_numbers in curtiss_dhf_298_kj_mol",
            "Provide at least one atom.",
        ));
    }
    if (rrho_298.temp_k - STANDARD_TEMP_298K).abs() > 1.0e-6 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!(
                "curtiss_dhf_298_kj_mol requires rrho_298 evaluated at 298.15 K, got {} K",
                rrho_298.temp_k
            ),
            "Evaluate eval_rrho_point at STANDARD_TEMP_298K (298.15 K).",
        ));
    }
    if !e_elec_eh.is_finite()
        || !rrho_298.zpe_kj_mol.is_finite()
        || !rrho_298.h_thermal_0_to_t_kj_mol.is_finite()
    {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            "non-finite electronic energy or 298 K RRHO increment in curtiss_dhf_298_kj_mol",
            "Verify converged DFT energy and RRHO point.",
        ));
    }
    let mut sum_dhf0 = 0.0_f64;
    let mut sum_elem_inc = 0.0_f64;
    let mut sum_e_atom_eh = 0.0_f64;
    let mut sum_so_kj = 0.0_f64;
    for &z in atomic_numbers {
        let cref = codata_atomic_ref(z)?;
        let &ea = atomic_energies_eh.get(&z).ok_or_else(|| {
            ScfError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("missing computed atomic reference energy E_0(Z={z}, {})", cref.symbol),
                "Compute isolated ground-state DFT atomic energies at the exact same method/basis/grid.",
            )
        })?;
        if !ea.is_finite() {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("non-finite atomic reference energy for Z={z}"),
                "Provide finite converged atomic energies.",
            ));
        }
        sum_dhf0 += cref.dhf_0k_kj_mol;
        sum_elem_inc += cref.elem_h298_minus_h0_kj_mol;
        sum_e_atom_eh += ea;
        sum_so_kj += cref.spin_orbit_kj_mol;
    }
    let mol_so_kj = if apply_spin_orbit && atomic_numbers.len() == 1 && charge == 0 {
        codata_atomic_ref(atomic_numbers[0])?.spin_orbit_kj_mol
    } else {
        0.0
    };
    let so_shift_kj = if apply_spin_orbit {
        sum_so_kj - mol_so_kj
    } else {
        0.0
    };
    let tae_0k_kj = (sum_e_atom_eh - e_elec_eh) * HARTREE_TO_KJ_MOL + so_shift_kj - rrho_298.zpe_kj_mol;
    let dhf_0k_kj = sum_dhf0 - tae_0k_kj;
    let elec_thermal_kj = f64::from(charge) * (2.5 * R_GAS * STANDARD_TEMP_298K / 1_000.0);
    let dhf_298k_kj = dhf_0k_kj - sum_elem_inc + rrho_298.h_thermal_0_to_t_kj_mol + elec_thermal_kj;
    Ok(AtomizationDatumReceipt {
        tae_0k_kj_mol: tae_0k_kj,
        dhf_0k_kj_mol: dhf_0k_kj,
        sum_elem_thermal_kj_mol: sum_elem_inc,
        mol_h298_minus_h0_kj_mol: rrho_298.h_thermal_0_to_t_kj_mol,
        atomic_spin_orbit_sum_kj_mol: sum_so_kj,
        spin_orbit_applied: apply_spin_orbit,
        dhf_298k_kj_mol: dhf_298k_kj,
    })
}

// ============================================================================
// 5. Constrained C¹-Continuous 2-Region NASA-9 Polynomial Fitter
// ============================================================================

/// Solve a small dense linear system `A x = b` (`n x n`) via Gaussian elimination with complete
/// pivoting (exact, deterministic, zero external linear-algebra failure modes).
fn solve_linear_complete_pivot(a_in: &[f64], b_in: &[f64], n: usize) -> Result<Vec<f64>, ScfError> {
    if a_in.iter().any(|v| !v.is_finite()) || b_in.iter().any(|v| !v.is_finite()) {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("non-finite entry in {n}x{n} linear system during NASA-9/Arrhenius fit"),
            "Verify finite sampled thermochemical values.",
        ));
    }
    let mut a = a_in.to_vec();
    let mut b = b_in.to_vec();
    let mut col_perm: Vec<usize> = (0..n).collect();
    for k in 0..n {
        let mut piv = (k, k, 0.0_f64);
        for r in k..n {
            for c in k..n {
                let v = a[r * n + c].abs();
                if v > piv.2 {
                    piv = (r, c, v);
                }
            }
        }
        if !piv.2.is_finite() || piv.2 <= 1.0e-22 {
            return Err(ScfError::new(
                "FCHEM-NUM-SINGULAR",
                format!("singular {n}x{n} linear system during NASA-9/Arrhenius fit (pivot={:.3e})", piv.2),
                "Check temperature range and sample count.",
            ));
        }
        if piv.0 != k {
            for c in k..n {
                a.swap(k * n + c, piv.0 * n + c);
            }
            b.swap(k, piv.0);
        }
        if piv.1 != k {
            for r in 0..n {
                a.swap(r * n + k, r * n + piv.1);
            }
            col_perm.swap(k, piv.1);
        }
        let diag = a[k * n + k];
        for r in (k + 1)..n {
            let f = a[r * n + k] / diag;
            if f != 0.0 {
                a[r * n + k] = 0.0;
                for c in (k + 1)..n {
                    a[r * n + c] -= f * a[k * n + c];
                }
                b[r] -= f * b[k];
            }
        }
    }
    let mut y = vec![0.0_f64; n];
    for k in (0..n).rev() {
        let mut sum = b[k];
        for c in (k + 1)..n {
            sum -= a[k * n + c] * y[c];
        }
        y[k] = sum / a[k * n + k];
    }
    let mut x = vec![0.0_f64; n];
    for (k, &orig_c) in col_perm.iter().enumerate() {
        x[orig_c] = y[k];
    }
    Ok(x)
}

#[inline]
fn nasa9_cp_basis_scaled(u: f64) -> [f64; 7] {
    let inv = 1.0 / u;
    let u2 = u * u;
    [inv * inv, inv, 1.0, u, u2, u2 * u, u2 * u2]
}

#[inline]
fn nasa9_dcp_basis_scaled(u: f64) -> [f64; 7] {
    let inv = 1.0 / u;
    let inv2 = inv * inv;
    let u2 = u * u;
    [-2.0 * inv2 * inv, -inv2, 0.0, 1.0, 2.0 * u, 3.0 * u2, 4.0 * u2 * u]
}

/// Evaluate raw NASA-9 dimensionless `(cp/R, h/(RT), s/R)` at temperature `t` [K].
#[must_use]
pub fn eval_nasa9_dimensionless(a: &[f64; 9], t: f64) -> (f64, f64, f64) {
    let inv = 1.0 / t;
    let inv2 = inv * inv;
    let t2 = t * t;
    let t3 = t2 * t;
    let t4 = t2 * t2;
    let ln_t = fs_math::det::ln(t);
    let cp_r = a[0] * inv2 + a[1] * inv + a[2] + a[3] * t + a[4] * t2 + a[5] * t3 + a[6] * t4;
    let h_rt = -a[0] * inv2
        + a[1] * ln_t * inv
        + a[2]
        + 0.5 * a[3] * t
        + (a[4] / 3.0) * t2
        + 0.25 * a[5] * t3
        + 0.2 * a[6] * t4
        + a[7] * inv;
    let s_r = -0.5 * a[0] * inv2 - a[1] * inv
        + a[2] * ln_t
        + a[3] * t
        + 0.5 * a[4] * t2
        + (a[5] / 3.0) * t3
        + 0.25 * a[6] * t4
        + a[8];
    (cp_r, h_rt, s_r)
}

/// Complete provenance-bound auto-compiled `NASA-9` species record (`Estimated` only!).
#[derive(Clone, Debug)]
pub struct CompiledNasa9Species {
    pub origin: &'static str,
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub species_id: String,
    pub method_label: String,
    pub basis_label: String,
    pub grid_label: String,
    pub sigma_rot: u32,
    pub quasi_rrho_omega0_cm_inv: Option<f64>,
    pub charge: i32,
    pub spin_2s: u32,
    pub molar_mass_kg_per_mol: f64,
    pub t_min_k: f64,
    pub t_seam_k: f64,
    pub t_max_k: f64,
    pub coeffs_low: [f64; 9],
    pub coeffs_high: [f64; 9],
    pub seam_err_cp_over_r: f64,
    pub seam_err_h_over_rt: f64,
    pub seam_err_s_over_r: f64,
    pub max_fit_err_cp_j_mol_k: f64,
    pub max_fit_err_h_kj_mol: f64,
    pub max_fit_err_s_j_mol_k: f64,
    pub min_cv_j_mol_k: f64,
    pub rrho_298: RrhoPoint,
    pub datum: AtomizationDatumReceipt,
    pub model: Nasa9StandardStateModelV1,
    pub card_blake3: String,
}

impl CompiledNasa9Species {
    /// Enforce `NL-01` / `INV-CLM-13`: an auto-compiled computed `NASA-9` card may **never** be
    /// accepted as a measured anchor or ingested into `data/chemdb/`.
    pub fn refuse_measured_corpus_ingest(&self) -> ScfError {
        ScfError::new(
            "FCHEM-CLM-RUN-DERIVED-ANCHOR",
            format!(
                "NL-01 refusal: computed NASA-9 card '{}' (origin={}, epistemic=Estimated, provenance={}) cannot enter measured data/chemdb/ corpus",
                self.species_id, self.origin, self.provenance
            ),
            "Keep auto-compiled ab initio cards in transient Estimated probe packs; anchor data/chemdb/ strictly on Measured observations.",
        )
    }
}

fn build_nasa9_region_card(
    species_id: &str,
    bounds: [f64; 2],
    coeffs: [f64; 9],
    pressure_pa: f64,
    method_label: &str,
    basis_label: &str,
) -> Result<Nasa9RegionV1, ScfError> {
    let mut parameters = BTreeMap::new();
    for ((name, dims), value) in required_nasa9_parameter_dims()
        .into_iter()
        .take(9)
        .zip(coeffs)
    {
        parameters.insert(name.to_owned(), LawParameter { value, dims });
    }
    parameters.insert(
        "reference_pressure".to_owned(),
        LawParameter {
            value: pressure_pa,
            dims: Pressure::DIMS,
        },
    );
    let card = ConstitutiveModelCard {
        law: LawId(NASA9_LAW_ID_V1.to_owned()),
        law_version: NASA9_LAW_VERSION_V1,
        parameters,
        state_schema_version: NASA9_STATE_SCHEMA_VERSION_V1,
        initial_state: InitialStatePolicy::ZeroInternalState,
        validity: ValidityDomain::unconstrained().with("T", bounds[0], bounds[1]),
        sources: vec![],
        provenance: Provenance {
            source: format!(
                "{PROVENANCE_TAG}:Computed:Estimated:{species_id}:{method_label}/{basis_label}"
            ),
            license: "MIT-OR-Apache-2.0".to_owned(),
            artifact: None,
        },
    };
    Nasa9RegionV1::from_card(card).map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("fs-thermochem refused NASA-9 region card for '{species_id}': {e}"),
            "Check fitted coefficients, bounds, and reference pressure.",
        )
    })
}

/// Options for compiling a species' RRHO/quasi-RRHO statistics into a 2-region `NASA-9` card.
#[derive(Clone, Copy, Debug)]
pub struct CompileSpeciesOpts<'a> {
    pub mode: QuasiRrhoMode,
    pub apply_spin_orbit: bool,
    pub method_label: &'a str,
    pub basis_label: &'a str,
    pub grid_label: &'a str,
    pub pressure_pa: f64,
    pub t_bounds: [f64; 3],
}

impl<'a> CompileSpeciesOpts<'a> {
    #[must_use]
    pub fn standard_1bar(method_label: &'a str, basis_label: &'a str, grid_label: &'a str) -> Self {
        Self {
            mode: QuasiRrhoMode::default(),
            apply_spin_orbit: false,
            method_label,
            basis_label,
            grid_label,
            pressure_pa: STANDARD_PRESSURE_1BAR_PA,
            t_bounds: [NASA9_T_MIN_K, NASA9_T_SEAM_K, NASA9_T_MAX_K],
        }
    }
}

/// Compile a species' DFT energy + harmonic analysis into a validated 2-region `C¹`-continuous
/// `fs_thermochem::Nasa9StandardStateModelV1` aligned to `"janaf-298.15K-formation"`.
pub fn compile_species_nasa9(
    species_id: &str,
    sp: &RrhoSpeciesInput,
    atomic_energies_eh: &BTreeMap<u8, f64>,
    opts: CompileSpeciesOpts<'_>,
) -> Result<CompiledNasa9Species, ScfError> {
    let CompileSpeciesOpts {
        mode,
        apply_spin_orbit,
        method_label,
        basis_label,
        grid_label,
        pressure_pa,
        t_bounds,
    } = opts;
    let [t_min, t_seam, t_max] = t_bounds;
    if !(t_min > 0.0 && t_min < STANDARD_TEMP_298K && STANDARD_TEMP_298K < t_seam && t_seam < t_max)
    {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("require 0 < t_min < 298.15 < t_seam < t_max, got {t_bounds:?}"),
            "Use standard [200.0, 1000.0, 3000.0] K bounds.",
        ));
    }
    let rrho_298 = eval_rrho_point(sp, STANDARD_TEMP_298K, pressure_pa, mode)?;
    let datum = curtiss_dhf_298_kj_mol(
        &sp.atomic_numbers,
        sp.charge,
        sp.e_elec_eh,
        &rrho_298,
        atomic_energies_eh,
        apply_spin_orbit,
    )?;

    // Sample Chebyshev-Lobatto nodes on [t_min, t_seam] and [t_seam, t_max].
    let n_pts = 72usize;
    let cheb_grid = |lo: f64, hi: f64| -> Vec<f64> {
        (0..n_pts)
            .map(|k| {
                let th = PI * (k as f64) / ((n_pts - 1) as f64);
                0.5 * (lo + hi) - 0.5 * (hi - lo) * th.cos()
            })
            .collect()
    };
    let ts_low = cheb_grid(t_min, t_seam);
    let ts_high = cheb_grid(t_seam, t_max);
    let r_ref = UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K;
    let pts_low: Vec<RrhoPoint> = ts_low
        .iter()
        .map(|&t| eval_rrho_point(sp, t, pressure_pa, mode))
        .collect::<Result<Vec<_>, _>>()?;
    let pts_high: Vec<RrhoPoint> = ts_high
        .iter()
        .map(|&t| eval_rrho_point(sp, t, pressure_pa, mode))
        .collect::<Result<Vec<_>, _>>()?;

    let cp0_r = rrho_298.cp_j_mol_k / r_ref;
    let max_cp_var = pts_low
        .iter()
        .chain(pts_high.iter())
        .map(|p| (p.cp_j_mol_k / r_ref - cp0_r).abs())
        .fold(0.0_f64, f64::max);

    let (mut c_low, mut c_high) = if max_cp_var <= 1.0e-12 {
        // Exact constant-Cp polynomial (e.g. spin-only monatomic ideal gas: exact 2.5 R!).
        let mut a = [0.0_f64; 9];
        a[2] = cp0_r;
        (a, a)
    } else {
        // Build scaled 16x16 KKT system: 7 low + 7 high Cp/R coeffs + 2 seam equality multipliers
        // enforcing exact C^0 and C^1 continuity of Cp/R at u = T / t_seam = 1.0!
        let m = 16usize;
        let mut kkt = vec![0.0_f64; m * m];
        let mut rhs = vec![0.0_f64; m];
        for (&t, p) in ts_low.iter().zip(pts_low.iter()) {
            let b = nasa9_cp_basis_scaled(t / t_seam);
            let y = p.cp_j_mol_k / r_ref;
            for i in 0..7 {
                rhs[i] += b[i] * y;
                for j in 0..7 {
                    kkt[i * m + j] += b[i] * b[j];
                }
            }
        }
        for (&t, p) in ts_high.iter().zip(pts_high.iter()) {
            let b = nasa9_cp_basis_scaled(t / t_seam);
            let y = p.cp_j_mol_k / r_ref;
            for i in 0..7 {
                rhs[7 + i] += b[i] * y;
                for j in 0..7 {
                    kkt[(7 + i) * m + (7 + j)] += b[i] * b[j];
                }
            }
        }
        // Tiny ridge on normal equations ensures nonsingularity for nearly-flat diatoms (H2)
        // without perturbing the exact Lagrange-multiplier seam constraints!
        for i in 0..14 {
            kkt[i * m + i] += 1.0e-18;
        }
        let b1 = nasa9_cp_basis_scaled(1.0);
        let db1 = nasa9_dcp_basis_scaled(1.0);
        for i in 0..7 {
            // Constraint 0: Cp_low(t_seam) - Cp_high(t_seam) = 0
            kkt[14 * m + i] = b1[i];
            kkt[14 * m + (7 + i)] = -b1[i];
            kkt[i * m + 14] = b1[i];
            kkt[(7 + i) * m + 14] = -b1[i];
            // Constraint 1: dCp_low/du(t_seam) - dCp_high/du(t_seam) = 0
            kkt[15 * m + i] = db1[i];
            kkt[15 * m + (7 + i)] = -db1[i];
            kkt[i * m + 15] = db1[i];
            kkt[(7 + i) * m + 15] = -db1[i];
        }
        let sol = solve_linear_complete_pivot(&kkt, &rhs, m)?;
        let pow_scale = [
            t_seam * t_seam,
            t_seam,
            1.0,
            1.0 / t_seam,
            1.0 / (t_seam * t_seam),
            1.0 / t_seam.powi(3),
            1.0 / t_seam.powi(4),
        ];
        let mut al = [0.0_f64; 9];
        let mut ah = [0.0_f64; 9];
        for i in 0..7 {
            al[i] = sol[i] * pow_scale[i];
            ah[i] = sol[7 + i] * pow_scale[i];
        }
        (al, ah)
    };

    // Pin integration constants a7_low, a8_low to exact ΔH_f°(298.15 K) and S°(298.15 K).
    let (_, h_rt_298_0, s_r_298_0) = eval_nasa9_dimensionless(&c_low, STANDARD_TEMP_298K);
    let target_h_rt_298 = (datum.dhf_298k_kj_mol * 1_000.0) / (r_ref * STANDARD_TEMP_298K);
    let target_s_r_298 = rrho_298.s_total_j_mol_k / r_ref;
    c_low[7] = (target_h_rt_298 - h_rt_298_0) * STANDARD_TEMP_298K;
    c_low[8] = target_s_r_298 - s_r_298_0;

    // Pin a7_high, a8_high analytically for exact H and S seam continuity at t_seam!
    let (cp_l_s, h_l_s, s_l_s) = eval_nasa9_dimensionless(&c_low, t_seam);
    let (cp_h_s, h_h_s0, s_h_s0) = eval_nasa9_dimensionless(&c_high, t_seam);
    c_high[7] = (h_l_s - h_h_s0) * t_seam;
    c_high[8] = s_l_s - s_h_s0;
    let (_, h_h_s, s_h_s) = eval_nasa9_dimensionless(&c_high, t_seam);
    let seam_err_cp = (cp_l_s - cp_h_s).abs();
    let seam_err_h = (h_l_s - h_h_s).abs();
    let seam_err_s = (s_l_s - s_h_s).abs();
    if !(seam_err_cp <= 1.0e-10 && seam_err_h <= 1.0e-10 && seam_err_s <= 1.0e-10) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!(
                "NASA-9 seam discontinuity exceeded 1e-10 for '{species_id}': dCp/R={seam_err_cp:.3e}, dH/RT={seam_err_h:.3e}, dS/R={seam_err_s:.3e}"
            ),
            "Refine temperature knot placement or inspect heat capacity curve.",
        ));
    }

    // Build and validate real `fs-thermochem` Nasa9StandardStateModelV1.
    let reg_low = build_nasa9_region_card(
        species_id,
        [t_min, t_seam],
        c_low,
        pressure_pa,
        method_label,
        basis_label,
    )?;
    let reg_high = build_nasa9_region_card(
        species_id,
        [t_seam, t_max],
        c_high,
        pressure_pa,
        method_label,
        basis_label,
    )?;
    let molar_mass_kg =
        sp.masses_da.iter().sum::<f64>() * 1.0e-3 - f64::from(sp.charge) * ELECTRON_MASS_KG * NA;
    let sid = SpeciesId::new(species_id).map_err(|e| {
        ScfError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid SpeciesId '{species_id}': {e}"),
            "Use alphanumeric/valid fs-qty SpeciesId characters.",
        )
    })?;
    let conv = StandardStateConventionV1::new(
        StandardStatePhaseV1::Gas,
        ReferenceEquationOfStateV1::IdealGas,
        Pressure::new(pressure_pa),
        ElementalReferenceIdV1::new(JANAF_FORMATION_REF_ID).map_err(|e| {
            ScfError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!("invalid elemental reference id: {e}"),
                "Use janaf-298.15K-formation.",
            )
        })?,
    )
    .map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("standard-state convention refused: {e}"),
            "Use positive finite reference pressure.",
        )
    })?;
    let model = Nasa9StandardStateModelV1::new(
        sid,
        MolarMass::new(molar_mass_kg),
        conv,
        vec![reg_low, reg_high],
    )
    .and_then(|m| {
        m.with_caloric_continuity(
            Temperature::new(STANDARD_TEMP_298K),
            MolarEnergyQuantityV1::new(1.0e-3),
            MolarThermalQuantityV1::new(1.0e-6),
        )
    })
    .map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("Nasa9StandardStateModelV1 refused '{species_id}': {e}"),
            "Inspect fitted NASA-9 regions, caloric continuity, and molar mass.",
        )
    })?;

    // Check c_v = c_p - R > 0 across entire [t_min, t_max] and measure fit residuals.
    let mut min_cv = f64::INFINITY;
    let mut max_err_cp = 0.0_f64;
    let mut max_err_h = 0.0_f64;
    let mut max_err_s = 0.0_f64;
    for k in 0..=200usize {
        let t = t_min + (t_max - t_min) * (k as f64) / 200.0;
        let cp_val = model
            .evaluate_heat_capacity(Temperature::new(t))
            .map_err(|e| {
                ScfError::new(
                    "FCHEM-NUM-INVALID",
                    format!("NASA-9 Cp evaluation failed at T={t}: {e}"),
                    "Verify temperature bounds.",
                )
            })?
            .value();
        let cv_val = cp_val - r_ref;
        if cv_val < min_cv {
            min_cv = cv_val;
        }
    }
    if !(min_cv.is_finite() && min_cv > 0.0) {
        return Err(ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("compiled NASA-9 for '{species_id}' violated c_v > 0 (min c_v={min_cv:.3e} J/(mol K))"),
            "Inspect low-frequency vibrational curve or temperature range.",
        ));
    }
    for (coeffs, ts, pts) in [(&c_low, &ts_low, &pts_low), (&c_high, &ts_high, &pts_high)] {
        for (&t, p) in ts.iter().zip(pts.iter()) {
            let (cp_r, h_rt, s_r) = eval_nasa9_dimensionless(coeffs, t);
            let h_fit_kj = h_rt * r_ref * t / 1_000.0;
            let h_ref_kj =
                datum.dhf_298k_kj_mol + (p.h_thermal_0_to_t_kj_mol - rrho_298.h_thermal_0_to_t_kj_mol);
            max_err_cp = max_err_cp.max((cp_r * r_ref - p.cp_j_mol_k).abs());
            max_err_h = max_err_h.max((h_fit_kj - h_ref_kj).abs());
            max_err_s = max_err_s.max((s_r * r_ref - p.s_total_j_mol_k).abs());
        }
    }

    let mut digest_buf = format!(
        "fchem.r004.nasa9.v2\n{species_id}|{method_label}|{basis_label}|{grid_label}|sigma={}|q={}|s2={}|m={:016x}|p={:016x}|t={:016x}:{:016x}:{:016x}|",
        sp.sigma_rot,
        sp.charge,
        sp.spin_2s,
        molar_mass_kg.to_bits(),
        pressure_pa.to_bits(),
        t_min.to_bits(),
        t_seam.to_bits(),
        t_max.to_bits(),
    );
    for v in c_low.iter().chain(c_high.iter()) {
        digest_buf.push_str(&format!("{:016x}", v.to_bits()));
    }
    let card_blake3 = format!("b3:{}", fs_blake3::hash_bytes(digest_buf.as_bytes()).to_hex());

    Ok(CompiledNasa9Species {
        origin: "Computed",
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        species_id: species_id.to_owned(),
        method_label: method_label.to_owned(),
        basis_label: basis_label.to_owned(),
        grid_label: grid_label.to_owned(),
        sigma_rot: sp.sigma_rot,
        quasi_rrho_omega0_cm_inv: match mode {
            QuasiRrhoMode::PureRrho => None,
            QuasiRrhoMode::Grimme2012 { omega_0_cm_inv, .. } => Some(omega_0_cm_inv),
        },
        charge: sp.charge,
        spin_2s: sp.spin_2s,
        molar_mass_kg_per_mol: molar_mass_kg,
        t_min_k: t_min,
        t_seam_k: t_seam,
        t_max_k: t_max,
        coeffs_low: c_low,
        coeffs_high: c_high,
        seam_err_cp_over_r: seam_err_cp,
        seam_err_h_over_rt: seam_err_h,
        seam_err_s_over_r: seam_err_s,
        max_fit_err_cp_j_mol_k: max_err_cp,
        max_fit_err_h_kj_mol: max_err_h,
        max_fit_err_s_j_mol_k: max_err_s,
        min_cv_j_mol_k: min_cv,
        rrho_298,
        datum,
        model,
        card_blake3,
    })
}

/// Convenience helper: element counts `BTreeMap<symbol, u64>` for a species.
#[must_use]
pub fn elemental_counts(atomic_numbers: &[u8]) -> BTreeMap<&'static str, u64> {
    let mut out = BTreeMap::new();
    for &z in atomic_numbers {
        let sym = Element::from_atomic_number(z)
            .map(Element::symbol)
            .unwrap_or("X");
        *out.entry(sym).or_insert(0) += 1;
    }
    out
}

// ============================================================================
// 6. Eyring TST + Wigner Tunneling Modified-Arrhenius Rate Compiler
// ============================================================================

/// Provenance-bound Eyring TST + Wigner tunneling rate compiled into `fs-thermochem`
/// coherent-SI `ArrheniusRateV1` (`c* = 1 mol/m^3` reference concentration; zero `10^6` unit bug!).
#[derive(Clone, Debug)]
pub struct CompiledTstRate {
    pub origin: &'static str,
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub reaction_id: String,
    pub molecularity: usize,
    pub imag_freq_cm_inv: f64,
    pub tunneling_model: &'static str,
    pub wigner_kappa_298k: f64,
    pub wigner_u_at_tmin: f64,
    pub delta_e_barrier_kj_mol: f64,
    pub delta_h_act_298k_kj_mol: f64,
    pub delta_g_act_298k_kj_mol: f64,
    /// Modified Arrhenius `k(T) = A * T^beta * exp(-E_a / (R T))` in coherent SI
    /// (`s^-1` for `n=1`, `m^3/(mol s)` for `n=2`).
    pub a_preexp_si: f64,
    pub beta: f64,
    pub ea_kj_mol: f64,
    pub t_fit_min_k: f64,
    pub t_fit_max_k: f64,
    pub t_ref_k: f64,
    pub max_fit_rel_err_pct: f64,
    pub rate: ArrheniusRateV1,
    pub warnings: Vec<String>,
}

/// Evaluate exact coherent-SI Eyring TST rate constant `k(T)` with optional Wigner tunneling:
///
/// `k(T) = κ(T) * (k_B T / h) * (R T / p°)^{n - 1} * exp(-ΔG‡°(T) / (R T))`
///
/// Units: `s^-1` (`n = 1`), `m^3 / (mol s)` (`n = 2`), directly matching `fs_thermochem::ArrheniusRateV1`.
pub fn eval_eyring_tst_si(
    reactants: &[&RrhoSpeciesInput],
    ts: &RrhoSpeciesInput,
    imag_freq_cm_inv: f64,
    temp_k: f64,
    pressure_pa: f64,
    mode: QuasiRrhoMode,
    use_wigner: bool,
) -> Result<(f64, f64, f64), ScfError> {
    let n = reactants.len();
    if n == 0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "Eyring TST requires >= 1 reactant species",
            "Supply at least one reactant species.",
        ));
    }
    if !imag_freq_cm_inv.is_finite() {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("non-finite imaginary TS frequency {imag_freq_cm_inv}"),
            "Provide a finite negative imaginary frequency from Hessian analysis.",
        ));
    }
    let mut g_r_eh = 0.0_f64;
    for r in reactants {
        g_r_eh += eval_rrho_point(r, temp_k, pressure_pa, mode)?.g_raw_eh;
    }
    let g_ts_eh = eval_rrho_point(ts, temp_k, pressure_pa, mode)?.g_raw_eh;
    let dg_act_j = (g_ts_eh - g_r_eh) * HARTREE_TO_KJ_MOL * 1_000.0;
    let u = imag_freq_cm_inv.abs() * CM_INV_TO_K / temp_k;
    let kappa = if use_wigner { 1.0 + (u * u) / 24.0 } else { 1.0 };
    let ln_c_factor = ((n as i32) - 1) as f64 * (R_GAS * temp_k / pressure_pa).ln();
    let ln_k = kappa.ln() + (KB * temp_k / H_PLANCK).ln() + ln_c_factor - dg_act_j / (R_GAS * temp_k);
    Ok((ln_k, kappa, dg_act_j / 1_000.0))
}

/// Configuration for Eyring TST + Wigner tunneling modified-Arrhenius compilation.
#[derive(Clone, Copy, Debug)]
pub struct TstFitOpts {
    pub pressure_pa: f64,
    pub mode: QuasiRrhoMode,
    pub use_wigner: bool,
    pub t_fit_min_k: f64,
    pub t_fit_max_k: f64,
}

impl Default for TstFitOpts {
    fn default() -> Self {
        Self {
            pressure_pa: STANDARD_PRESSURE_1BAR_PA,
            mode: QuasiRrhoMode::default(),
            use_wigner: true,
            t_fit_min_k: 300.0,
            t_fit_max_k: 2000.0,
        }
    }
}

/// Fit modified Arrhenius `k(T) = A * T^beta * exp(-E_a / (R T))` over `[t_fit_min_k, t_fit_max_k]`
/// from exact Eyring TST + Wigner tunneling evaluations and build `fs_thermochem::ArrheniusRateV1`.
pub fn compile_eyring_tst_rate(
    reaction_id: &str,
    reactants: &[&RrhoSpeciesInput],
    ts: &RrhoSpeciesInput,
    imag_freq_cm_inv: f64,
    opts: TstFitOpts,
) -> Result<CompiledTstRate, ScfError> {
    let TstFitOpts {
        pressure_pa,
        mode,
        use_wigner,
        t_fit_min_k,
        t_fit_max_k,
    } = opts;
    if !(t_fit_min_k > 0.0 && t_fit_min_k < t_fit_max_k) {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            format!("invalid Arrhenius fit range [{t_fit_min_k}, {t_fit_max_k}]"),
            "Supply 0 < t_fit_min_k < t_fit_max_k (e.g. [300.0, 2000.0] K).",
        ));
    }
    if !imag_freq_cm_inv.is_finite() || imag_freq_cm_inv >= 0.0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            format!("TST rate compiler requires a negative imaginary TS frequency, got {imag_freq_cm_inv}"),
            "Confirm a first-order saddle point before compiling a TST rate.",
        ));
    }
    let mut warnings = Vec::new();
    let u_min = imag_freq_cm_inv.abs() * CM_INV_TO_K / t_fit_min_k;
    if use_wigner && u_min >= 2.0 {
        warnings.push(format!(
            "Wigner tunneling validity warning for '{reaction_id}': h|ν‡|/(k_B T) = {u_min:.3} >= 2.0 at T = {t_fit_min_k:.1} K (|ν‡|={:.1} cm^-1)",
            imag_freq_cm_inv.abs()
        ));
    }

    // 41 uniform-in-1/T grid points across [t_fit_min_k, t_fit_max_k].
    let n_grid = 41usize;
    let inv_lo = 1.0 / t_fit_max_k;
    let inv_hi = 1.0 / t_fit_min_k;
    let mut ts_grid = Vec::with_capacity(n_grid);
    let mut ln_ks = Vec::with_capacity(n_grid);
    for k in 0..n_grid {
        let inv_t = inv_lo + (inv_hi - inv_lo) * (k as f64) / ((n_grid - 1) as f64);
        let t = 1.0 / inv_t;
        let (lk, _, _) =
            eval_eyring_tst_si(reactants, ts, imag_freq_cm_inv, t, pressure_pa, mode, use_wigner)?;
        ts_grid.push(t);
        ln_ks.push(lk);
    }

    // Centered OLS in [1, ln(T / t_ref), -(1/T - 1/t_ref) / R] for high conditioning!
    let t_ref = (t_fit_min_k * t_fit_max_k).sqrt();
    let mut ata = [0.0_f64; 9];
    let mut atb = [0.0_f64; 3];
    for (&t, &y) in ts_grid.iter().zip(ln_ks.iter()) {
        let x = [
            1.0,
            (t / t_ref).ln(),
            -(1.0 / t - 1.0 / t_ref) / UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K,
        ];
        for i in 0..3 {
            atb[i] += x[i] * y;
            for j in 0..3 {
                ata[i * 3 + j] += x[i] * x[j];
            }
        }
    }
    let sol = solve_linear_complete_pivot(&ata, &atb, 3)?;
    let ln_k_ref = sol[0];
    let beta = sol[1];
    let ea_j_mol = sol[2];
    let ln_a = ln_k_ref - beta * t_ref.ln() + ea_j_mol / (UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * t_ref);
    let a_preexp = ln_a.exp();

    let mut max_rel_err = 0.0_f64;
    for (&t, &y) in ts_grid.iter().zip(ln_ks.iter()) {
        let pred = ln_k_ref
            + beta * (t / t_ref).ln()
            - ea_j_mol / UNIVERSAL_GAS_CONSTANT_J_PER_MOL_K * (1.0 / t - 1.0 / t_ref);
        let rel = (pred - y).exp_m1().abs();
        if rel > max_rel_err {
            max_rel_err = rel;
        }
    }

    let k_ref = ln_k_ref.exp();
    if !k_ref.is_finite() || k_ref <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("non-finite/underflowed k(T_ref={t_ref:.1} K) = {k_ref:.3e} for '{reaction_id}'"),
            "Raise t_fit_min_k or choose a higher reference temperature.",
        ));
    }
    let rate = ArrheniusRateV1::new(
        Temperature::new(t_ref),
        ReactionProgressRateQuantityV1::new(k_ref),
        beta,
        MolarEnergyQuantityV1::new(ea_j_mol),
    )
    .map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-INVALID",
            format!("fs-thermochem ArrheniusRateV1 refused '{reaction_id}': {e}"),
            "Inspect barrier height and temperature range.",
        )
    })?;

    let e_r_eh: f64 = reactants.iter().map(|r| r.e_elec_eh).sum();
    let mut h_r_298 = 0.0_f64;
    for r in reactants {
        h_r_298 += eval_rrho_point(r, STANDARD_TEMP_298K, pressure_pa, mode)?.h_raw_eh;
    }
    let ts_298 = eval_rrho_point(ts, STANDARD_TEMP_298K, pressure_pa, mode)?;
    let (_, kappa_298, dg_act_298) = eval_eyring_tst_si(
        reactants,
        ts,
        imag_freq_cm_inv,
        STANDARD_TEMP_298K,
        pressure_pa,
        mode,
        use_wigner,
    )?;

    Ok(CompiledTstRate {
        origin: "Computed",
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        reaction_id: reaction_id.to_owned(),
        molecularity: reactants.len(),
        imag_freq_cm_inv,
        tunneling_model: if use_wigner { "wigner" } else { "classical_eyring" },
        wigner_kappa_298k: kappa_298,
        wigner_u_at_tmin: u_min,
        delta_e_barrier_kj_mol: (ts.e_elec_eh - e_r_eh) * HARTREE_TO_KJ_MOL,
        delta_h_act_298k_kj_mol: (ts_298.h_raw_eh - h_r_298) * HARTREE_TO_KJ_MOL,
        delta_g_act_298k_kj_mol: dg_act_298,
        a_preexp_si: a_preexp,
        beta,
        ea_kj_mol: ea_j_mol / 1_000.0,
        t_fit_min_k,
        t_fit_max_k,
        t_ref_k: t_ref,
        max_fit_rel_err_pct: max_rel_err * 100.0,
        rate,
        warnings,
    })
}
