#![forbid(unsafe_code)]
//! Deterministic high-T oscillating-piston ab-initio-style **nanoreactor** & well-tempered
//! **metadynamics** unforeseen-product discovery engine (`FW-55.03`, Wang et al. *Nature Chem.*
//! 2014; Bussi, Donadio & Parrinello *JCP* 2007).
//!
//! Works over ANY [`ConservativePotential`] backend (`AimNet2Model`, clean-room surrogate,
//! Lennard-Jones control potential, or pure-Rust DFT).
//!
//! # Epistemic Policy (plan §6.0)
//! Strictly **hypothesis generation** (`claim_class = "Estimated"`, `admitted = false`,
//! `writes_to_chemdb = false`, `hypothesis_status = "HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT"`).
//! A high-T compression event demonstrates only that a topological rearrangement occurred
//! under extreme forcing — **NEVER** that a reaction is kinetically accessible at 298 K.
//! Every candidate transition MUST be refined via CI-NEB + DFT + ±IRC confirmation in `FW-55.04`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use fchem_elements::Element;
use fchem_molgraph::{AtomSpec, BondOrder, GraphBuilder, Molecule};

use crate::potential::{
    ANG_TO_BOHR, BOHR_TO_ANG, ClaimClass, ConservativePotential, HARTREE_TO_EV, PROVENANCE_TAG,
    PotentialError,
};

/// `1 eV / (amu * Ang^2)` -> `Ang / fs^2`.
const EV_PER_AMU_ANG_TO_ANG_PER_FS2: f64 = 0.009_648_533_212_331;
/// `0.5 * amu * (Ang / fs)^2` -> `eV`.
const HALF_AMU_ANG2_PER_FS2_TO_EV: f64 = 0.5 / EV_PER_AMU_ANG_TO_ANG_PER_FS2;
/// Boltzmann constant in `eV / K` (SI 2019 exact).
const KB_EV_PER_K: f64 = 8.617_333_262_145_179e-5;
/// Hard safety-brake default minimum interatomic separation (Å).
pub const DEFAULT_MIN_DISTANCE_BRAKE_ANG: f64 = 0.55;
/// Default hysteresis bond-formation scale factor (`d < 1.20 * (r_i + r_j)`).
/// `1.20` admits equilibrium `H2` (`0.7414 < 0.768 A`) and `H2O2` (`1.456 < 1.512 A`) formation.
pub const DEFAULT_BOND_FORM_SCALE: f64 = 1.20;
/// Default hysteresis bond-breaking scale factor (`d > 1.35 * (r_i + r_j)`).
pub const DEFAULT_BOND_BREAK_SCALE: f64 = 1.35;
/// Soft-ramp minimum allowed piston compression ratio `R_inner / R_outer >= 0.70`.
pub const MIN_PISTON_COMPRESSION_RATIO: f64 = 0.70;
/// Mandatory hypothesis tag placed on every discovered reaction event.
pub const HYPOTHESIS_STATUS_TAG: &str = "HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT";
/// Anomaly flag emitted when the hard minimum-distance safety brake trips.
pub const ANOMALY_MLIP_COLLAPSE: &str = "MLIP_COLLAPSE";
/// Anomaly flag emitted when atomic forces exceed the configured OOD sensor ceiling.
pub const ANOMALY_FORCE_OOD: &str = "FCHEM-RUNG-MLIP-OOD";

/// Deterministic SplitMix64 PRNG with Box–Muller normals & Marsaglia–Tsang Gamma sampler.
#[derive(Clone, Debug)]
struct Rng {
    state: u64,
    spare_normal: Option<f64>,
}

impl Rng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed,
            spare_normal: None,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_open01(&mut self) -> f64 {
        let u = (self.next_u64() >> 11) as f64;
        (u + 0.5) / ((1u64 << 53) as f64)
    }

    fn next_normal(&mut self) -> f64 {
        if let Some(g) = self.spare_normal.take() {
            return g;
        }
        let u1 = self.next_open01();
        let u2 = self.next_open01();
        let r = (-2.0 * u1.ln()).sqrt();
        let theta = 2.0 * std::f64::consts::PI * u2;
        self.spare_normal = Some(r * theta.sin());
        r * theta.cos()
    }

    /// Sample `Gamma(shape = k, scale = 1.0)` for `k > 0` via Marsaglia–Tsang (2000).
    fn next_gamma(&mut self, shape: f64) -> f64 {
        if shape < 1.0 {
            let g = self.next_gamma(shape + 1.0);
            let u = self.next_open01();
            return g * u.powf(1.0 / shape);
        }
        let d = shape - 1.0 / 3.0;
        let c = 1.0 / (9.0 * d).sqrt();
        loop {
            let x = self.next_normal();
            let v_root = 1.0 + c * x;
            if v_root <= 0.0 {
                continue;
            }
            let v = v_root * v_root * v_root;
            let u = self.next_open01();
            let x2 = x * x;
            if u < 1.0 - 0.0331 * x2 * x2 {
                return d * v;
            }
            if u.ln() < 0.5 * x2 + d * (1.0 - v + v.ln()) {
                return d * v;
            }
        }
    }

    /// Sum of `df` squared independent standard normals (`chi^2(df) = 2 * Gamma(df/2, 1)`).
    fn next_chi_square(&mut self, df: usize) -> f64 {
        match df {
            0 => 0.0,
            1 => {
                let g = self.next_normal();
                g * g
            }
            _ => 2.0 * self.next_gamma(0.5 * (df as f64)),
        }
    }

    /// Uniform random SO(3) rotation matrix (Shoemake 1992 unit quaternion).
    fn next_rotation(&mut self) -> [[f64; 3]; 3] {
        let u1 = self.next_open01();
        let u2 = 2.0 * std::f64::consts::PI * self.next_open01();
        let u3 = 2.0 * std::f64::consts::PI * self.next_open01();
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
}

/// Standard atomic masses (amu) for `Z = 1..=18` (supports `{H,C,N,O}` MLIP & `Ar` control).
pub fn element_mass_amu(z: u8) -> Result<f64, PotentialError> {
    let m = match z {
        1 => 1.007_94,
        2 => 4.002_602,
        6 => 12.0107,
        7 => 14.0067,
        8 => 15.9994,
        9 => 18.998_403,
        10 => 20.1797,
        14 => 28.0855,
        15 => 30.973_762,
        16 => 32.065,
        17 => 35.453,
        18 => 39.948,
        _ => {
            return Err(PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!("no built-in nanoreactor atomic mass for Z={z}"),
                "Use Z in {H, He, C, N, O, F, Ne, Si, P, S, Cl, Ar}.",
            ));
        }
    };
    Ok(m)
}

/// Pyykkö / Cordero single-bond covalent radii in Ångströms (`Z = 1..=18`).
#[must_use]
pub const fn covalent_radius_ang(z: u8) -> f64 {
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

/// Precursor molecule 3-D template centered near the origin in Ångströms.
#[derive(Clone, Debug)]
pub struct MoleculeTemplate {
    pub name: String,
    pub atomic_numbers: Vec<u8>,
    pub coords_ang: Vec<[f64; 3]>,
}

impl MoleculeTemplate {
    /// Center the template on its geometric centroid and return its bounding radius (Å).
    fn centered_and_radius(&self) -> (Vec<[f64; 3]>, f64) {
        let n = self.coords_ang.len() as f64;
        if self.coords_ang.is_empty() {
            return (Vec::new(), 0.0);
        }
        let mut c = [0.0; 3];
        for r in &self.coords_ang {
            c[0] += r[0];
            c[1] += r[1];
            c[2] += r[2];
        }
        c[0] /= n;
        c[1] /= n;
        c[2] /= n;
        let mut max_r = 0.0_f64;
        let centered: Vec<[f64; 3]> = self
            .coords_ang
            .iter()
            .map(|r| {
                let d = [r[0] - c[0], r[1] - c[1], r[2] - c[2]];
                let rad = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if rad > max_r {
                    max_r = rad;
                }
                d
            })
            .collect();
        (centered, max_r)
    }
}

/// Standard formaldehyde (`CH2O`) geometry (Å).
#[must_use]
pub fn template_ch2o() -> MoleculeTemplate {
    MoleculeTemplate {
        name: "CH2O".to_owned(),
        atomic_numbers: vec![6, 8, 1, 1],
        coords_ang: vec![
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 1.208],
            [0.0, 0.942, -0.587],
            [0.0, -0.942, -0.587],
        ],
    }
}

/// Standard water (`H2O`) geometry (Å).
#[must_use]
pub fn template_h2o() -> MoleculeTemplate {
    MoleculeTemplate {
        name: "H2O".to_owned(),
        atomic_numbers: vec![8, 1, 1],
        coords_ang: vec![
            [0.0, 0.0, 0.0],
            [0.757, 0.586, 0.0],
            [-0.757, 0.586, 0.0],
        ],
    }
}

/// Standard hydrogen cyanide (`HCN`) geometry (Å).
#[must_use]
pub fn template_hcn() -> MoleculeTemplate {
    MoleculeTemplate {
        name: "HCN".to_owned(),
        atomic_numbers: vec![1, 6, 7],
        coords_ang: vec![[0.0, 0.0, -1.066], [0.0, 0.0, 0.0], [0.0, 0.0, 1.153]],
    }
}

/// Standard ammonia (`NH3`) geometry (Å).
#[must_use]
pub fn template_nh3() -> MoleculeTemplate {
    MoleculeTemplate {
        name: "NH3".to_owned(),
        atomic_numbers: vec![7, 1, 1, 1],
        coords_ang: vec![
            [0.0, 0.0, 0.0],
            [0.939, 0.0, -0.381],
            [-0.4695, 0.8132, -0.381],
            [-0.4695, -0.8132, -0.381],
        ],
    }
}

/// Single argon (`Ar`) atom template for inert-gas negative controls.
#[must_use]
pub fn template_ar() -> MoleculeTemplate {
    MoleculeTemplate {
        name: "Ar".to_owned(),
        atomic_numbers: vec![18],
        coords_ang: vec![[0.0, 0.0, 0.0]],
    }
}

/// Packed initial sphere configuration produced by [`pack_sphere`].
#[derive(Clone, Debug)]
pub struct PackedBox {
    pub atomic_numbers: Vec<u8>,
    pub coords_ang: Vec<[f64; 3]>,
    pub molecule_ids: Vec<usize>,
    pub min_intermolecular_dist_ang: f64,
    pub max_atom_radius_ang: f64,
}

/// Deterministically pack precursor molecules inside a sphere of radius `r_outer_ang` with
/// strict inter-molecular clearance `>= min_clearance_ang` (default `>= 2.2 Å`).
pub fn pack_sphere(
    counts: &[(MoleculeTemplate, usize)],
    r_outer_ang: f64,
    min_clearance_ang: f64,
    seed: u64,
) -> Result<PackedBox, PotentialError> {
    if !r_outer_ang.is_finite() || r_outer_ang <= 0.5 {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            format!("invalid packing radius r_outer_ang={r_outer_ang}"),
            "Provide finite r_outer_ang > 0.5 Angstrom.",
        ));
    }
    if !min_clearance_ang.is_finite() || min_clearance_ang < DEFAULT_MIN_DISTANCE_BRAKE_ANG {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            format!("min_clearance_ang={min_clearance_ang} must be >= {DEFAULT_MIN_DISTANCE_BRAKE_ANG}"),
            "Use intermolecular clearance >= 2.2 Angstrom for clash-free initialization.",
        ));
    }
    let mut items: Vec<&MoleculeTemplate> = Vec::new();
    for (tpl, cnt) in counts {
        if tpl.atomic_numbers.len() != tpl.coords_ang.len() || tpl.atomic_numbers.is_empty() {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                format!("malformed molecule template '{}'", tpl.name),
                "Supply non-empty matching atomic_numbers and coords_ang.",
            ));
        }
        for _ in 0..*cnt {
            items.push(tpl);
        }
    }
    if items.is_empty() {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            "pack_sphere called with zero total molecules",
            "Specify at least one molecule count > 0.",
        ));
    }
    for tpl in &items {
        if !all_finite(&tpl.coords_ang) {
            return Err(PotentialError::new(
                "FCHEM-NUM-NONFINITE",
                format!("template '{}' contains non-finite coordinates", tpl.name),
                "Provide finite 3-D template coordinates.",
            ));
        }
    }
    // Place largest molecules first for reliable packing density.
    let mut prepared: Vec<(&MoleculeTemplate, Vec<[f64; 3]>, f64)> = items
        .into_iter()
        .map(|tpl| {
            let (c, rad) = tpl.centered_and_radius();
            (tpl, c, rad)
        })
        .collect();
    prepared.sort_by(|a, b| {
        b.2.total_cmp(&a.2)
            .then_with(|| a.0.name.cmp(&b.0.name))
    });

    let mut rng = Rng::new(seed);
    let mut all_z = Vec::new();
    let mut all_r: Vec<[f64; 3]> = Vec::new();
    let mut all_mol = Vec::new();
    let min_c2 = min_clearance_ang * min_clearance_ang;
    let max_attempts = 20_000usize;

    for (mol_idx, (tpl, centered, mol_rad)) in prepared.iter().enumerate() {
        let usable_r = r_outer_ang - mol_rad - 0.15;
        if usable_r < 0.0 {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                format!(
                    "template '{}' (radius {:.3} A) does not fit inside r_outer={:.3} A",
                    tpl.name, mol_rad, r_outer_ang
                ),
                "Increase r_outer_ang.",
            ));
        }
        let mut placed = false;
        let mut trial = vec![[0.0; 3]; centered.len()];
        for _attempt in 0..max_attempts {
            // Sample center uniformly inside ball of radius `usable_r`.
            let center = if usable_r == 0.0 {
                [0.0, 0.0, 0.0]
            } else {
                loop {
                    let x = 2.0 * rng.next_open01() - 1.0;
                    let y = 2.0 * rng.next_open01() - 1.0;
                    let z = 2.0 * rng.next_open01() - 1.0;
                    if x * x + y * y + z * z <= 1.0 {
                        break [x * usable_r, y * usable_r, z * usable_r];
                    }
                }
            };
            let rot = rng.next_rotation();
            let mut ok = true;
            for (k, p) in centered.iter().enumerate() {
                let q = [
                    rot[0][0] * p[0] + rot[0][1] * p[1] + rot[0][2] * p[2] + center[0],
                    rot[1][0] * p[0] + rot[1][1] * p[1] + rot[1][2] * p[2] + center[1],
                    rot[2][0] * p[0] + rot[2][1] * p[1] + rot[2][2] * p[2] + center[2],
                ];
                if q[0] * q[0] + q[1] * q[1] + q[2] * q[2] > r_outer_ang * r_outer_ang {
                    ok = false;
                    break;
                }
                for e in &all_r {
                    let dx = q[0] - e[0];
                    let dy = q[1] - e[1];
                    let dz = q[2] - e[2];
                    if dx * dx + dy * dy + dz * dz < min_c2 {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    break;
                }
                trial[k] = q;
            }
            if ok {
                all_z.extend_from_slice(&tpl.atomic_numbers);
                all_r.extend_from_slice(&trial);
                all_mol.extend(std::iter::repeat_n(mol_idx, tpl.atomic_numbers.len()));
                placed = true;
                break;
            }
        }
        if !placed {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                format!(
                    "failed to pack molecule {mol_idx} ('{}') inside r_outer={r_outer_ang:.2} A with clearance >= {min_clearance_ang:.2} A after {max_attempts} attempts",
                    tpl.name
                ),
                "Increase r_outer_ang or reduce molecule count.",
            ));
        }
    }

    let mut min_inter = f64::INFINITY;
    for i in 0..all_r.len() {
        for j in (i + 1)..all_r.len() {
            if all_mol[i] != all_mol[j] {
                let d = dist(all_r[i], all_r[j]);
                if d < min_inter {
                    min_inter = d;
                }
            }
        }
    }
    let max_rad = all_r
        .iter()
        .map(|r| (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt())
        .fold(0.0_f64, f64::max);

    Ok(PackedBox {
        atomic_numbers: all_z,
        coords_ang: all_r,
        molecule_ids: all_mol,
        min_intermolecular_dist_ang: min_inter,
        max_atom_radius_ang: max_rad,
    })
}

/// Conservative Lennard-Jones pairwise potential (useful for inert `Ar` nanoreactor control).
#[derive(Clone, Copy, Debug)]
pub struct LennardJonesPotential {
    /// Well depth `epsilon` in eV (for Ar: `0.01032` eV).
    pub epsilon_ev: f64,
    /// Zero-crossing length `sigma` in Å (for Ar: `3.405` Å).
    pub sigma_ang: f64,
    /// Optional single permitted atomic number (e.g. `Some(18)` for Ar).
    pub allowed_z: Option<u8>,
}

impl LennardJonesPotential {
    /// Standard Rahman (1964) liquid/gas Argon potential (`epsilon=0.01032 eV, sigma=3.405 A`).
    #[must_use]
    pub const fn argon() -> Self {
        Self {
            epsilon_ev: 0.010_32,
            sigma_ang: 3.405,
            allowed_z: Some(18),
        }
    }
}

impl ConservativePotential for LennardJonesPotential {
    fn eval(&self, z: &[u8], r_bohr: &[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
        let n = z.len();
        if r_bohr.len() != n {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                "atomic_numbers and r_bohr length mismatch",
                "Provide matching slices.",
            ));
        }
        if let Some(az) = self.allowed_z
            && let Some(&bad) = z.iter().find(|&&zi| zi != az)
        {
            return Err(PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!("Lennard-Jones potential restricted to Z={az}, got Z={bad}"),
                "Use an appropriate ConservativePotential for this element.",
            ));
        }
        if !all_finite(r_bohr) {
            return Err(PotentialError::new(
                "FCHEM-NUM-NONFINITE",
                "non-finite atomic coordinates in Lennard-Jones potential",
                "Provide finite coordinates.",
            ));
        }
        let b2a = BOHR_TO_ANG;
        let mut e_ev = 0.0_f64;
        let mut f_ev_ang = vec![[0.0; 3]; n];
        let s2 = self.sigma_ang * self.sigma_ang;
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = (r_bohr[i][0] - r_bohr[j][0]) * b2a;
                let dy = (r_bohr[i][1] - r_bohr[j][1]) * b2a;
                let dz = (r_bohr[i][2] - r_bohr[j][2]) * b2a;
                let r2 = dx * dx + dy * dy + dz * dz;
                if !r2.is_finite() {
                    return Err(PotentialError::new(
                        "FCHEM-NUM-NONFINITE",
                        format!("overflowed pair distance ({i}, {j}) in Lennard-Jones potential"),
                        "Center coordinates near the origin.",
                    ));
                }
                if r2 < 1.0e-12 {
                    return Err(PotentialError::new(
                        "FCHEM-NUM-SINGULAR-GEOMETRY",
                        format!("overlapping atoms ({i}, {j}) in Lennard-Jones potential"),
                        "Separate overlapping atoms.",
                    ));
                }
                let inv_r2 = 1.0 / r2;
                let sr2 = s2 * inv_r2;
                let sr6 = sr2 * sr2 * sr2;
                let sr12 = sr6 * sr6;
                e_ev += 4.0 * self.epsilon_ev * (sr12 - sr6);
                // F_i = -dV/dr * (r_i - r_j)/r = 24 * eps * (2*sr12 - sr6) / r^2 * (r_i - r_j)
                let coeff = 24.0 * self.epsilon_ev * (2.0 * sr12 - sr6) * inv_r2;
                f_ev_ang[i][0] += coeff * dx;
                f_ev_ang[i][1] += coeff * dy;
                f_ev_ang[i][2] += coeff * dz;
                f_ev_ang[j][0] -= coeff * dx;
                f_ev_ang[j][1] -= coeff * dy;
                f_ev_ang[j][2] -= coeff * dz;
            }
        }
        let f_scale = b2a / HARTREE_TO_EV;
        let f_au = f_ev_ang
            .into_iter()
            .map(|f| [f[0] * f_scale, f[1] * f_scale, f[2] * f_scale])
            .collect();
        Ok((e_ev / HARTREE_TO_EV, f_au))
    }
}

/// NVT thermostat selector.
#[derive(Clone, Copy, Debug)]
pub enum ThermostatKind {
    /// Bussi–Donadio–Parrinello (2007) canonical stochastic velocity rescaling.
    Csvr { target_temp_k: f64, tau_fs: f64 },
    /// Langevin BAOAB stochastic thermostat (`gamma` in `fs^-1`).
    Langevin { target_temp_k: f64, gamma_per_fs: f64 },
}

impl ThermostatKind {
    #[must_use]
    pub const fn target_temp_k(self) -> f64 {
        match self {
            Self::Csvr { target_temp_k, .. } | Self::Langevin { target_temp_k, .. } => target_temp_k,
        }
    }
}

/// Smooth oscillating harmonic spherical boundary piston (`V = 0.5 k max(0, |r| - R(t))^2`).
#[derive(Clone, Copy, Debug)]
pub struct PistonConfig {
    /// Relaxed outer sphere radius (Å).
    pub r_outer_ang: f64,
    /// Compressed inner sphere radius (Å); enforced `>= 0.70 * r_outer_ang`.
    pub r_inner_ang: f64,
    /// Full compression–relaxation period (fs).
    pub period_fs: f64,
    /// Radial harmonic wall force constant (`eV / Å^2`). Set `0.0` to disable wall.
    pub k_wall_ev_per_ang2: f64,
}

impl PistonConfig {
    /// Instantaneous smooth wall radius `R(t)` (Å).
    #[must_use]
    pub fn radius_at(&self, time_fs: f64) -> f64 {
        if self.period_fs <= 0.0 || (self.r_outer_ang - self.r_inner_ang).abs() == 0.0 {
            return self.r_outer_ang;
        }
        let phase = 2.0 * std::f64::consts::PI * (time_fs / self.period_fs);
        0.5 * (self.r_outer_ang + self.r_inner_ang)
            + 0.5 * (self.r_outer_ang - self.r_inner_ang) * phase.cos()
    }

    /// Add exact conservative spherical wall energy (`eV`) and radial forces (`eV / Å`).
    pub fn accumulate_energy_and_forces(
        &self,
        coords_ang: &[[f64; 3]],
        time_fs: f64,
        forces_ev_ang: &mut [[f64; 3]],
    ) -> f64 {
        if self.k_wall_ev_per_ang2 <= 0.0 {
            return 0.0;
        }
        let r_wall = self.radius_at(time_fs);
        let mut e_wall = 0.0_f64;
        for (i, r) in coords_ang.iter().enumerate() {
            let rad = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
            if rad > r_wall && rad > 0.0 {
                let excess = rad - r_wall;
                e_wall += 0.5 * self.k_wall_ev_per_ang2 * excess * excess;
                let coeff = -self.k_wall_ev_per_ang2 * excess / rad;
                forces_ev_ang[i][0] += coeff * r[0];
                forces_ev_ang[i][1] += coeff * r[1];
                forces_ev_ang[i][2] += coeff * r[2];
            }
        }
        e_wall
    }
}

/// Smooth coordination-number collective variable `s = sum 1 / (1 + (r / r_0)^6)`.
///
/// Algebraically identical to `(1 - u^6) / (1 - u^12)` (`u = r / r_0`), with **zero**
/// `0/0` `NaN` singularity at `r == r_0` or `r == 0`!
#[derive(Clone, Debug)]
pub struct CoordCvSpec {
    pub label: String,
    /// Sorted unique unordered atom pairs `(i, j)` (`i < j`) contributing to `s`.
    pub pairs: Vec<(usize, usize)>,
    /// Reference switching radius `r_0` (Å, strictly `> 0`).
    pub r0_ang: f64,
    /// Gaussian hill width `sigma` in CV units (`> 0`).
    pub sigma: f64,
}

impl CoordCvSpec {
    /// Build a coordination CV over all unordered pairs `(i, j)` with elements `(z_a, z_b)`.
    #[must_use]
    pub fn between_elements(
        label: impl Into<String>,
        atomic_numbers: &[u8],
        z_a: u8,
        z_b: u8,
        r0_ang: f64,
        sigma: f64,
    ) -> Self {
        let mut pairs = Vec::new();
        for i in 0..atomic_numbers.len() {
            for j in (i + 1)..atomic_numbers.len() {
                let zi = atomic_numbers[i];
                let zj = atomic_numbers[j];
                if (zi == z_a && zj == z_b) || (zi == z_b && zj == z_a) {
                    pairs.push((i, j));
                }
            }
        }
        Self {
            label: label.into(),
            pairs,
            r0_ang,
            sigma,
        }
    }

    /// Evaluate `(s, ds/dR)` cleanly with zero `0/0` division at `r == r_0` or `r == 0`.
    #[must_use]
    pub fn eval_with_grad(&self, coords_ang: &[[f64; 3]]) -> (f64, Vec<[f64; 3]>) {
        let inv_r0_2 = 1.0 / (self.r0_ang * self.r0_ang);
        let mut s = 0.0_f64;
        let mut grad = vec![[0.0; 3]; coords_ang.len()];
        for &(i, j) in &self.pairs {
            let dx = coords_ang[i][0] - coords_ang[j][0];
            let dy = coords_ang[i][1] - coords_ang[j][1];
            let dz = coords_ang[i][2] - coords_ang[j][2];
            let u2 = (dx * dx + dy * dy + dz * dz) * inv_r0_2;
            let u4 = u2 * u2;
            let u6 = u4 * u2;
            let denom = 1.0 + u6;
            s += 1.0 / denom;
            // d/d(r_i) [1 / (1 + u^6)] = -6 * u^4 / (r0^2 * (1 + u^6)^2) * (r_i - r_j)
            let coeff = -6.0 * u4 * inv_r0_2 / (denom * denom);
            grad[i][0] += coeff * dx;
            grad[i][1] += coeff * dy;
            grad[i][2] += coeff * dz;
            grad[j][0] -= coeff * dx;
            grad[j][1] -= coeff * dy;
            grad[j][2] -= coeff * dz;
        }
        (s, grad)
    }
}

/// Optional 1-D or 2-D well-tempered metadynamics configuration.
#[derive(Clone, Debug)]
pub struct MetadynamicsConfig {
    /// 1 or 2 coordination-number collective variables.
    pub cvs: Vec<CoordCvSpec>,
    /// Initial Gaussian hill height `w_0` (eV).
    pub hill_height_ev: f64,
    /// Deposit a new hill every `stride_steps` MD steps (`>= 1`).
    pub stride_steps: usize,
    /// Well-tempered tempering parameter `ΔT` (K). `None` = non-tempered constant `w_0`.
    pub delta_temp_k: Option<f64>,
}

/// Deposited Gaussian hill in CV space.
#[derive(Clone, Debug)]
pub struct MetaHill {
    pub centers: Vec<f64>,
    pub height_ev: f64,
}

/// Live metadynamics bias surface (`V_bias(s) = sum_k h_k exp(-0.5 * sum_a ((s_a - c_{ka})/sig_a)^2)`).
#[derive(Clone, Debug)]
pub struct MetadynamicsState {
    pub cfg: MetadynamicsConfig,
    pub hills: Vec<MetaHill>,
}

impl MetadynamicsState {
    pub fn new(cfg: MetadynamicsConfig) -> Result<Self, PotentialError> {
        if cfg.cvs.is_empty() || cfg.cvs.len() > 2 {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                format!("metadynamics requires 1 or 2 CVs, got {}", cfg.cvs.len()),
                "Configure 1 or 2 CoordCvSpec entries.",
            ));
        }
        if !cfg.hill_height_ev.is_finite() || cfg.hill_height_ev < 0.0 || cfg.stride_steps == 0 {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                "invalid metadynamics hill_height_ev or stride_steps",
                "Use finite hill_height_ev >= 0 and stride_steps >= 1.",
            ));
        }
        for cv in &cfg.cvs {
            if !cv.r0_ang.is_finite() || cv.r0_ang <= 0.0 || !cv.sigma.is_finite() || cv.sigma <= 0.0
            {
                return Err(PotentialError::new(
                    "FCHEM-NUM-SINGULAR-GEOMETRY",
                    format!("invalid r0/sigma in CV '{}'", cv.label),
                    "Use strictly positive finite r0_ang and sigma.",
                ));
            }
            for &(i, j) in &cv.pairs {
                if i == j {
                    return Err(PotentialError::new(
                        "FCHEM-IO-SCHEMA-INVALID",
                        format!("self-pair ({i}, {j}) in CV '{}'", cv.label),
                        "Provide distinct atom indices (i != j) for coordination CV pairs.",
                    ));
                }
            }
        }
        if let Some(dt) = cfg.delta_temp_k
            && (!dt.is_finite() || dt <= 0.0)
        {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                format!("invalid well-tempered delta_temp_k={dt}"),
                "Use strictly positive finite delta_temp_k or None.",
            ));
        }
        Ok(Self {
            cfg,
            hills: Vec::new(),
        })
    }

    /// Evaluate bias energy (`eV`), accumulate `-∂V_bias/∂R` into `forces_ev_ang`, and return CV values.
    pub fn accumulate_energy_and_forces(
        &self,
        coords_ang: &[[f64; 3]],
        forces_ev_ang: &mut [[f64; 3]],
    ) -> (f64, Vec<f64>) {
        let dim = self.cfg.cvs.len();
        let mut s_vals = Vec::with_capacity(dim);
        let mut s_grads = Vec::with_capacity(dim);
        for cv in &self.cfg.cvs {
            let (s, g) = cv.eval_with_grad(coords_ang);
            s_vals.push(s);
            s_grads.push(g);
        }
        let mut v_bias = 0.0_f64;
        let mut dv_ds = vec![0.0_f64; dim];
        for hill in &self.hills {
            let mut quad = 0.0_f64;
            for a in 0..dim {
                let z = (s_vals[a] - hill.centers[a]) / self.cfg.cvs[a].sigma;
                quad += z * z;
            }
            let gval = hill.height_ev * (-0.5 * quad).exp();
            v_bias += gval;
            for a in 0..dim {
                let sig = self.cfg.cvs[a].sigma;
                dv_ds[a] += gval * (-(s_vals[a] - hill.centers[a]) / (sig * sig));
            }
        }
        for a in 0..dim {
            let c = -dv_ds[a];
            if c != 0.0 {
                for (i, g) in s_grads[a].iter().enumerate() {
                    forces_ev_ang[i][0] += c * g[0];
                    forces_ev_ang[i][1] += c * g[1];
                    forces_ev_ang[i][2] += c * g[2];
                }
            }
        }
        (v_bias, s_vals)
    }

    /// Deposit one well-tempered Gaussian hill at `s_vals` using current `v_bias_ev`.
    pub fn deposit(&mut self, s_vals: Vec<f64>, v_bias_ev: f64) -> Result<(), PotentialError> {
        if s_vals.len() != self.cfg.cvs.len()
            || !v_bias_ev.is_finite()
            || s_vals.iter().any(|v| !v.is_finite())
        {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "invalid metadynamics deposit: len={} (expected {}), v_bias={v_bias_ev}",
                    s_vals.len(),
                    self.cfg.cvs.len()
                ),
                "Pass one finite CV value per configured CoordCvSpec.",
            ));
        }
        let height_ev = match self.cfg.delta_temp_k {
            Some(dt_k) => self.cfg.hill_height_ev * (-v_bias_ev / (KB_EV_PER_K * dt_k)).exp(),
            None => self.cfg.hill_height_ev,
        };
        self.hills.push(MetaHill {
            centers: s_vals,
            height_ev,
        });
        Ok(())
    }
}

/// How a perceived connected molecular component was canonically fingerprinted.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SpeciesIdKind {
    /// Exact closed-shell neutral `fchem-molgraph` canonical `MoleculeId` (`fchem:molecule:<hex>`).
    MolGraphMoleculeId,
    /// Open-shell radical, ion, or hypervalent transient refused by `fchem-molgraph`'s closed-shell
    /// valence table; canonically hashed via Weisfeiler–Lehman covalent adjacency certificate (`rad-b3:...`).
    RadicalOrHypervalent,
}

impl SpeciesIdKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MolGraphMoleculeId => "MolGraphMoleculeId",
            Self::RadicalOrHypervalent => "RadicalOrHypervalent",
        }
    }
}

/// Canonical perceived molecular fragment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PerceivedSpecies {
    pub kind: SpeciesIdKind,
    pub canonical_id: String,
    pub formula: String,
    pub atom_indices: Vec<usize>,
    pub bond_edges: Vec<(usize, usize)>,
    pub bond_summary: Vec<String>,
}

/// Allowed `(formal_charge, target_bond_order_sum)` for full-octet closed-shell neutral search.
/// Sextet carbocation `C(+, 3)` is intentionally omitted so even-electron diradicals
/// (e.g. `·CH2-CH2-CH2·`) stay classified as `RadicalOrHypervalent` rather than zwitterions.
fn allowed_closed_shell_states(z: u8) -> &'static [(i8, u8)] {
    match z {
        1 => &[(0, 1), (1, 0), (-1, 0)],
        6 => &[(0, 4), (-1, 3)],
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

const MAX_CHARGE_SEARCH_NODES: usize = 20_000;
const MAX_CHARGE_SEARCH_SOLUTIONS: usize = 32;

struct ChargeSearchCtx<'a> {
    zs: &'a [u8],
    edges: &'a [(usize, usize)],
    adj: &'a [Vec<usize>],
    charge_cap: i32,
    charges: Vec<i8>,
    target_val: Vec<u8>,
    nodes_visited: usize,
    exhausted: bool,
    best_order_sum: usize,
    solutions: Vec<(Vec<i8>, Vec<u8>)>,
}

impl ChargeSearchCtx<'_> {
    fn assign_orders_all(
        &mut self,
        e_idx: usize,
        order_sum: usize,
        rem_val: &mut [u8],
        rem_deg: &mut [u8],
        orders: &mut [u8],
    ) {
        if self.exhausted {
            return;
        }
        self.nodes_visited += 1;
        if self.nodes_visited > MAX_CHARGE_SEARCH_NODES {
            self.exhausted = true;
            return;
        }
        if e_idx == self.edges.len() {
            if rem_val.iter().all(|&r| r == 0) {
                if order_sum > self.best_order_sum {
                    self.best_order_sum = order_sum;
                    self.solutions.clear();
                    self.solutions.push((self.charges.clone(), orders.to_vec()));
                } else if order_sum == self.best_order_sum {
                    if self.solutions.len() >= MAX_CHARGE_SEARCH_SOLUTIONS {
                        self.exhausted = true;
                        return;
                    }
                    self.solutions.push((self.charges.clone(), orders.to_vec()));
                }
            }
            return;
        }
        let (u, v) = self.edges[e_idx];
        rem_deg[u] -= 1;
        rem_deg[v] -= 1;
        let max_o = rem_val[u].min(rem_val[v]).min(3);
        for o in (1..=max_o).rev() {
            let ru = rem_val[u] - o;
            let rv = rem_val[v] - o;
            if ru >= rem_deg[u]
                && ru <= 3 * rem_deg[u]
                && rv >= rem_deg[v]
                && rv <= 3 * rem_deg[v]
            {
                rem_val[u] = ru;
                rem_val[v] = rv;
                orders[e_idx] = o;
                self.assign_orders_all(e_idx + 1, order_sum, rem_val, rem_deg, orders);
                rem_val[u] += o;
                rem_val[v] += o;
                if self.exhausted {
                    break;
                }
            }
        }
        rem_deg[u] += 1;
        rem_deg[v] += 1;
    }

    fn search(&mut self, idx: usize, cur_charge: i32, abs_charge_sum: i32) {
        if self.exhausted || abs_charge_sum > self.charge_cap {
            return;
        }
        self.nodes_visited += 1;
        if self.nodes_visited > MAX_CHARGE_SEARCH_NODES {
            self.exhausted = true;
            return;
        }
        let n = self.zs.len();
        if idx == n {
            if cur_charge != 0 || abs_charge_sum != self.charge_cap {
                return;
            }
            let sum_v: usize = self.target_val.iter().map(|&v| usize::from(v)).sum();
            if !sum_v.is_multiple_of(2)
                || sum_v < 2 * self.edges.len()
                || sum_v > 6 * self.edges.len()
            {
                return;
            }
            let order_sum = sum_v / 2;
            if order_sum < self.best_order_sum {
                return;
            }
            let mut rem_val = self.target_val.clone();
            let mut rem_deg: Vec<u8> = self.adj.iter().map(|a| a.len() as u8).collect();
            let mut orders = vec![1u8; self.edges.len()];
            self.assign_orders_all(0, order_sum, &mut rem_val, &mut rem_deg, &mut orders);
            return;
        }
        let deg = self.adj[idx].len() as u8;
        let rem_atoms = (n - idx - 1) as i32;
        let rem_budget = self.charge_cap - abs_charge_sum;
        for &(q, tv) in allowed_closed_shell_states(self.zs[idx]) {
            let qa = i32::from(q.abs());
            if qa > rem_budget || tv < deg || tv > 3 * deg {
                continue;
            }
            let nc = cur_charge + i32::from(q);
            if nc.abs() > rem_atoms.min(rem_budget - qa) {
                continue;
            }
            self.charges[idx] = q;
            self.target_val[idx] = tv;
            self.search(idx + 1, nc, abs_charge_sum + qa);
            if self.exhausted {
                return;
            }
        }
    }
}

fn build_molgraph_id(
    zs: &[u8],
    edges: &[(usize, usize)],
    adj: &[Vec<usize>],
    best_q: &[i8],
    best_ord: &[u8],
) -> Option<String> {
    let n = zs.len();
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
        map.insert(i, gb.add_atom(atom));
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
    Some(mol.id().ok()?.to_string())
}

/// Attempt exact permutation-invariant closed-shell neutral `fchem-molgraph` `MoleculeId`
/// perception via iterative-deepened `abs_charge_sum in {0, 2}` with strict DFS budget,
/// maximizing total bond-order sum and choosing the lexicographically smallest `MoleculeId`
/// across resonance/valence ties (strictly satisfies PD-27 atom-order invariance).
fn try_neutral_molgraph_id(zs: &[u8], edges: &[(usize, usize)], adj: &[Vec<usize>]) -> Option<String> {
    let n = zs.len();
    if n == 0 || n > 20 || edges.len() > 24 {
        return None;
    }
    // Odd total electron count cannot be a neutral closed-shell molecule!
    let total_e: usize = zs.iter().map(|&z| usize::from(z)).sum();
    if !total_e.is_multiple_of(2) {
        return None;
    }
    for charge_cap in [0i32, 2i32] {
        let mut ctx = ChargeSearchCtx {
            zs,
            edges,
            adj,
            charge_cap,
            charges: vec![0i8; n],
            target_val: vec![0u8; n],
            nodes_visited: 0,
            exhausted: false,
            best_order_sum: 0,
            solutions: Vec::new(),
        };
        ctx.search(0, 0, 0);
        if ctx.exhausted {
            return None;
        }
        if !ctx.solutions.is_empty() {
            let mut best_id: Option<String> = None;
            for (q, ord) in &ctx.solutions {
                if let Some(id) = build_molgraph_id(zs, edges, adj, q, ord)
                    && best_id.as_ref().is_none_or(|b| id < *b)
                {
                    best_id = Some(id);
                }
            }
            if best_id.is_some() {
                return best_id;
            }
        }
    }
    None
}

/// Format a standard Hill molecular formula (`C` first, `H` second if `C` present, then alphabetical).
#[must_use]
pub fn hill_formula(atomic_numbers: &[u8]) -> String {
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for &z in atomic_numbers {
        let sym = Element::from_atomic_number(z)
            .map(Element::symbol)
            .unwrap_or("X");
        *counts.entry(sym).or_insert(0) += 1;
    }
    let mut out = String::new();
    let push = |out: &mut String, sym: &str, c: usize| {
        out.push_str(sym);
        if c > 1 {
            let _ = write!(out, "{c}");
        }
    };
    if let Some(c_cnt) = counts.remove("C") {
        push(&mut out, "C", c_cnt);
        if let Some(h_cnt) = counts.remove("H") {
            push(&mut out, "H", h_cnt);
        }
    }
    for (sym, cnt) in counts {
        push(&mut out, sym, cnt);
    }
    out
}

/// Canonicalize a single connected molecular component via `fchem-molgraph` (closed-shell neutral)
/// or WL-refined adjacency certificate (radicals / hypervalent transients, never panics!).
#[must_use]
pub fn canonicalize_component(
    global_indices: &[usize],
    global_z: &[u8],
    local_edges: &[(usize, usize)],
) -> PerceivedSpecies {
    let m = global_indices.len();
    let zs: Vec<u8> = global_indices.iter().map(|&gi| global_z[gi]).collect();
    let mut adj = vec![Vec::<usize>::new(); m];
    let mut bond_summary = Vec::with_capacity(local_edges.len());
    let mut edges_sorted: Vec<(usize, usize)> = local_edges
        .iter()
        .map(|&(a, b)| if a < b { (a, b) } else { (b, a) })
        .collect();
    edges_sorted.sort_unstable();
    edges_sorted.dedup();
    for &(u, v) in &edges_sorted {
        adj[u].push(v);
        adj[v].push(u);
        let su = Element::from_atomic_number(zs[u])
            .map(Element::symbol)
            .unwrap_or("X");
        let sv = Element::from_atomic_number(zs[v])
            .map(Element::symbol)
            .unwrap_or("X");
        let lbl = if su <= sv {
            format!("{su}-{sv}")
        } else {
            format!("{sv}-{su}")
        };
        bond_summary.push(lbl);
    }
    bond_summary.sort();
    let formula = hill_formula(&zs);

    if let Some(mid) = try_neutral_molgraph_id(&zs, &edges_sorted, &adj) {
        return PerceivedSpecies {
            kind: SpeciesIdKind::MolGraphMoleculeId,
            canonical_id: mid,
            formula,
            atom_indices: global_indices.to_vec(),
            bond_edges: edges_sorted,
            bond_summary,
        };
    }

    let mut colors: Vec<String> = (0..m)
        .map(|i| format!("Z{}:d{}", zs[i], adj[i].len()))
        .collect();
    for _ in 0..4 {
        let mut next = Vec::with_capacity(m);
        for i in 0..m {
            let mut nbs: Vec<&str> = adj[i].iter().map(|&j| colors[j].as_str()).collect();
            nbs.sort_unstable();
            let raw = format!("{}|{}", colors[i], nbs.join(","));
            next.push(fs_blake3::hash_bytes(raw.as_bytes()).to_hex());
        }
        colors = next;
    }
    colors.sort();
    let cert = format!(
        "fchem.r005.radical-adj.v1\nf={formula}|n={m}|edges={}|nodes={}",
        bond_summary.join(","),
        colors.join(",")
    );
    let canonical_id = format!("rad-b3:{}", fs_blake3::hash_bytes(cert.as_bytes()).to_hex());
    PerceivedSpecies {
        kind: SpeciesIdKind::RadicalOrHypervalent,
        canonical_id,
        formula,
        atom_indices: global_indices.to_vec(),
        bond_edges: edges_sorted,
        bond_summary,
    }
}

/// Extract sorted canonical connected components from an undirected edge set.
#[must_use]
pub fn extract_species(atomic_numbers: &[u8], edges: &[(usize, usize)]) -> Vec<PerceivedSpecies> {
    let n = atomic_numbers.len();
    let mut adj = vec![Vec::<usize>::new(); n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut visited = vec![false; n];
    let mut out = Vec::new();
    for start in 0..n {
        if visited[start] {
            continue;
        }
        let mut stack = vec![start];
        visited[start] = true;
        let mut comp = Vec::new();
        while let Some(u) = stack.pop() {
            comp.push(u);
            for &v in &adj[u] {
                if !visited[v] {
                    visited[v] = true;
                    stack.push(v);
                }
            }
        }
        comp.sort_unstable();
        let mut local_map = BTreeMap::new();
        for (li, &gi) in comp.iter().enumerate() {
            local_map.insert(gi, li);
        }
        let mut local_edges = Vec::new();
        for &(u, v) in edges {
            if let (Some(&lu), Some(&lv)) = (local_map.get(&u), local_map.get(&v)) {
                local_edges.push((lu.min(lv), lu.max(lv)));
            }
        }
        out.push(canonicalize_component(&comp, atomic_numbers, &local_edges));
    }
    out.sort_by(|a, b| {
        a.canonical_id
            .cmp(&b.canonical_id)
            .then_with(|| a.atom_indices.cmp(&b.atom_indices))
    });
    out
}

/// Hysteretic per-bond tracker with continuous lifetime confirmation (`tau >= min_lifetime_fs`).
///
/// Eliminates BOTH vibrational flicker (via `1.15x` form / `1.35x` break hysteresis) AND
/// transient short-lived collision complexes (via `min_lifetime_fs`), while remaining immune to
/// unrelated spectator collisions elsewhere in the box.
#[derive(Clone, Debug)]
pub struct HystereticBondTracker {
    n_atoms: usize,
    atomic_numbers: Vec<u8>,
    form_scale: f64,
    break_scale: f64,
    min_lifetime_fs: f64,
    /// Upper-triangular index `(i < j)` current raw hysteretic state.
    raw_bonded: Vec<bool>,
    /// Last confirmed covalent bond state.
    confirmed_bonded: Vec<bool>,
    /// Time (fs) when `raw_bonded[p]` first diverged from `confirmed_bonded[p]`.
    flip_start_fs: Vec<Option<f64>>,
    /// Number of upper-triangular pairs `n*(n-1)/2`.
    initialized: bool,
}

impl HystereticBondTracker {
    /// True if any pair currently has an unconfirmed bond flip timer running.
    #[must_use]
    pub fn has_pending_flips(&self) -> bool {
        self.flip_start_fs.iter().any(Option::is_some)
    }

    /// Construct a new bond tracker (`form_scale < break_scale`, `min_lifetime_fs >= 0`).
    pub fn new(
        atomic_numbers: &[u8],
        form_scale: f64,
        break_scale: f64,
        min_lifetime_fs: f64,
    ) -> Result<Self, PotentialError> {
        if !(form_scale.is_finite()
            && break_scale.is_finite()
            && min_lifetime_fs.is_finite()
            && form_scale > 0.0
            && form_scale < break_scale
            && min_lifetime_fs >= 0.0)
        {
            return Err(PotentialError::new(
                "FCHEM-NUM-SINGULAR-GEOMETRY",
                format!(
                    "invalid hysteresis scales form={form_scale}, break={break_scale}, min_life={min_lifetime_fs}"
                ),
                "Require 0 < form_scale < break_scale and min_lifetime_fs >= 0.",
            ));
        }
        let n = atomic_numbers.len();
        let n_pairs = n.saturating_mul(n.saturating_sub(1)) / 2;
        Ok(Self {
            n_atoms: n,
            atomic_numbers: atomic_numbers.to_vec(),
            form_scale,
            break_scale,
            min_lifetime_fs,
            raw_bonded: vec![false; n_pairs],
            confirmed_bonded: vec![false; n_pairs],
            flip_start_fs: vec![None; n_pairs],
            initialized: false,
        })
    }

    /// Observe frame at `time_fs`. Returns `Some((prev_species, new_species))` iff one or more
    /// bond changes passed both hysteresis AND `min_lifetime_fs` persistence!
    pub fn observe(
        &mut self,
        coords_ang: &[[f64; 3]],
        time_fs: f64,
    ) -> Option<(Vec<PerceivedSpecies>, Vec<PerceivedSpecies>)> {
        let n = self.n_atoms;
        if !self.initialized {
            let mid_scale = 0.5 * (self.form_scale + self.break_scale);
            let mut p = 0usize;
            for i in 0..n {
                for j in (i + 1)..n {
                    let rsum = covalent_radius_ang(self.atomic_numbers[i])
                        + covalent_radius_ang(self.atomic_numbers[j]);
                    let bonded = dist(coords_ang[i], coords_ang[j]) <= mid_scale * rsum;
                    self.raw_bonded[p] = bonded;
                    self.confirmed_bonded[p] = bonded;
                    self.flip_start_fs[p] = None;
                    p += 1;
                }
            }
            self.initialized = true;
            return None;
        }

        let prev_edges = self.confirmed_edges();
        let mut any_confirmed_change = false;
        let mut p = 0usize;
        for i in 0..n {
            for j in (i + 1)..n {
                let rsum = covalent_radius_ang(self.atomic_numbers[i])
                    + covalent_radius_ang(self.atomic_numbers[j]);
                let d = dist(coords_ang[i], coords_ang[j]);
                let raw = if self.raw_bonded[p] {
                    d <= self.break_scale * rsum
                } else {
                    d < self.form_scale * rsum
                };
                self.raw_bonded[p] = raw;
                if raw != self.confirmed_bonded[p] {
                    let start = *self.flip_start_fs[p].get_or_insert(time_fs);
                    if (time_fs - start) + 1.0e-12 >= self.min_lifetime_fs {
                        self.confirmed_bonded[p] = raw;
                        self.flip_start_fs[p] = None;
                        any_confirmed_change = true;
                    }
                } else {
                    self.flip_start_fs[p] = None;
                }
                p += 1;
            }
        }
        if any_confirmed_change {
            let new_edges = self.confirmed_edges();
            let before = extract_species(&self.atomic_numbers, &prev_edges);
            let after = extract_species(&self.atomic_numbers, &new_edges);
            Some((before, after))
        } else {
            None
        }
    }

    /// Current confirmed undirected edge list `(i, j)` (`i < j`).
    #[must_use]
    pub fn confirmed_edges(&self) -> Vec<(usize, usize)> {
        let mut edges = Vec::new();
        let mut p = 0usize;
        for i in 0..self.n_atoms {
            for j in (i + 1)..self.n_atoms {
                if self.confirmed_bonded[p] {
                    edges.push((i, j));
                }
                p += 1;
            }
        }
        edges
    }

    /// Current confirmed canonical species list.
    #[must_use]
    pub fn confirmed_species(&self) -> Vec<PerceivedSpecies> {
        extract_species(&self.atomic_numbers, &self.confirmed_edges())
    }
}

/// Content-addressed candidate reaction event discovered during high-T nanoreactor dynamics.
#[derive(Clone, Debug)]
pub struct DiscoveredReactionEvent {
    pub event_index: usize,
    pub step: usize,
    pub time_fs: f64,
    /// Participating (non-spectator) reactant canonical IDs (`fchem:molecule:<hex>` or `rad-b3:...`).
    pub before_ids: Vec<String>,
    /// Participating (non-spectator) product canonical IDs.
    pub after_ids: Vec<String>,
    /// Participating reactant Hill formulas (aligned with `before_ids`).
    pub before_formulas: Vec<String>,
    /// Participating product Hill formulas (aligned with `after_ids`).
    pub after_formulas: Vec<String>,
    /// Full-box canonical species ID multiset before the transition.
    pub box_before_ids: Vec<String>,
    /// Full-box canonical species ID multiset after the transition.
    pub box_after_ids: Vec<String>,
    /// Quenched energy before transition (`eV`, `None` if quenching skipped or stopped by brake).
    pub before_quenched_ev: Option<f64>,
    /// Quenched energy after transition (`eV`).
    pub after_quenched_ev: Option<f64>,
    /// `after_quenched_ev - before_quenched_ev` (`eV`).
    pub delta_e_mlip_ev: Option<f64>,
    /// XYZ snapshot of the full box at transition confirmation in **Bohr** (ready for `FW-55.04` DFT).
    pub snapshot_xyz_bohr: String,
    /// Sorted atom indices of participating (non-spectator) fragments across this transition.
    pub participant_atoms: Vec<usize>,
    /// Pre-transition full-box coordinates in **Bohr** (MLIP-quenched if available, else confirmed frame).
    pub before_coords_bohr: Vec<[f64; 3]>,
    /// Post-transition full-box coordinates in **Bohr** (MLIP-quenched if available, else confirmed frame).
    pub after_coords_bohr: Vec<[f64; 3]>,
    /// Deterministic BLAKE3 content digest (`b3:...`).
    pub event_digest: String,
    /// Explicit epistemic status (`HIGH_T_HYPOTHESIS_REQUIRES_NEB_DFT`).
    pub hypothesis_status: &'static str,
}

/// Aggregate record for each unique canonical species observed across the trajectory.
#[derive(Clone, Debug)]
pub struct SpeciesCatalogEntry {
    pub canonical_id: String,
    pub kind: SpeciesIdKind,
    pub formula: String,
    pub first_seen_step: usize,
    pub max_simultaneous_count: usize,
    pub frames_observed: usize,
}

/// Why a nanoreactor run ended.
#[derive(Clone, Debug, PartialEq)]
pub enum TerminationReason {
    Completed,
    SafetyBrakeMlipCollapse {
        step: usize,
        min_distance_ang: f64,
        atom_pair: (usize, usize),
    },
    ForceOodSensorTriggered {
        step: usize,
        max_force_ev_ang: f64,
    },
    NonFiniteState {
        step: usize,
        detail: String,
    },
}

/// Full nanoreactor trajectory configuration.
#[derive(Clone, Debug)]
pub struct NanoreactorConfig {
    pub dt_fs: f64,
    pub n_steps: usize,
    pub seed: u64,
    pub thermostat: ThermostatKind,
    pub piston: PistonConfig,
    pub metadynamics: Option<MetadynamicsConfig>,
    /// Run covalent-graph perception every `perception_stride` steps (default `10`).
    pub perception_stride: usize,
    /// Hysteresis bond-formation multiplier (default `1.15`).
    pub bond_form_scale: f64,
    /// Hysteresis bond-breaking multiplier (default `1.35`).
    pub bond_break_scale: f64,
    /// Minimum continuous bond-change duration (fs) before confirming an event (default `25.0`).
    pub min_lifetime_fs: f64,
    /// Hard minimum interatomic distance safety brake (Å, default `0.55`).
    pub min_distance_brake_ang: f64,
    /// Optional OOD atomic force magnitude alarm (`eV / Å`, default `200.0`).
    pub max_force_ood_ev_ang: f64,
    /// Max damped BFGS steps used to quench each newly discovered reaction snapshot (`0` = skip).
    pub quench_max_steps: usize,
    /// Force convergence target for BFGS event quench (`eV / Å`, default `0.05`).
    pub quench_fmax_ev_ang: f64,
}

impl NanoreactorConfig {
    /// Sensible default high-T nanoreactor config (`dt = 0.25 fs`, `K = 10`, `tau_min = 25 fs`).
    #[must_use]
    pub fn default_high_t(
        n_steps: usize,
        seed: u64,
        target_temp_k: f64,
        r_outer_ang: f64,
        r_inner_ang: f64,
    ) -> Self {
        Self {
            dt_fs: 0.25,
            n_steps,
            seed,
            thermostat: ThermostatKind::Csvr {
                target_temp_k,
                tau_fs: 25.0,
            },
            piston: PistonConfig {
                r_outer_ang,
                r_inner_ang,
                period_fs: 125.0,
                k_wall_ev_per_ang2: 2.0,
            },
            metadynamics: None,
            perception_stride: 10,
            bond_form_scale: DEFAULT_BOND_FORM_SCALE,
            bond_break_scale: DEFAULT_BOND_BREAK_SCALE,
            min_lifetime_fs: 25.0,
            min_distance_brake_ang: DEFAULT_MIN_DISTANCE_BRAKE_ANG,
            max_force_ood_ev_ang: 200.0,
            quench_max_steps: 25,
            quench_fmax_ev_ang: 0.05,
        }
    }
}

/// Complete output summary of a deterministic nanoreactor discovery run.
#[derive(Clone, Debug)]
pub struct NanoreactorResult {
    pub claim_class: ClaimClass,
    pub provenance: &'static str,
    pub hypothesis_status: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub steps_executed: usize,
    pub dt_fs: f64,
    pub termination: TerminationReason,
    pub anomaly_flags: Vec<String>,
    pub initial_inventory: BTreeMap<u8, usize>,
    pub inventory_checked_frames: usize,
    pub min_distance_seen_ang: f64,
    pub max_force_seen_ev_ang: f64,
    pub mean_temp_k: f64,
    pub hills_deposited: usize,
    pub species_catalog: BTreeMap<String, SpeciesCatalogEntry>,
    pub events: Vec<DiscoveredReactionEvent>,
    pub final_coords_ang: Vec<[f64; 3]>,
    pub trace_digest: String,
}

#[inline]
fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Compute global minimum interatomic distance and its `(i, j)` pair (`i < j`).
#[must_use]
pub fn min_pair_distance(coords_ang: &[[f64; 3]]) -> (f64, (usize, usize)) {
    let mut best = f64::INFINITY;
    let mut pair = (0, 0);
    for i in 0..coords_ang.len() {
        for j in (i + 1)..coords_ang.len() {
            let d = dist(coords_ang[i], coords_ang[j]);
            if d < best {
                best = d;
                pair = (i, j);
            }
        }
    }
    (best, pair)
}

fn eval_pot_ang<P: ConservativePotential>(
    pot: &P,
    z: &[u8],
    r_ang: &[[f64; 3]],
) -> Result<(f64, Vec<[f64; 3]>), PotentialError> {
    let r_bohr: Vec<[f64; 3]> = r_ang
        .iter()
        .map(|r| [r[0] * ANG_TO_BOHR, r[1] * ANG_TO_BOHR, r[2] * ANG_TO_BOHR])
        .collect();
    let (e_ha, f_au) = pot.eval(z, &r_bohr)?;
    let f_scale = HARTREE_TO_EV * ANG_TO_BOHR;
    let f_ev_ang = f_au
        .into_iter()
        .map(|f| [f[0] * f_scale, f[1] * f_scale, f[2] * f_scale])
        .collect();
    Ok((e_ha * HARTREE_TO_EV, f_ev_ang))
}

fn elemental_inventory(z: &[u8]) -> BTreeMap<u8, usize> {
    let mut inv = BTreeMap::new();
    for &zi in z {
        *inv.entry(zi).or_insert(0) += 1;
    }
    inv
}

fn verify_species_inventory(
    expected: &BTreeMap<u8, usize>,
    global_z: &[u8],
    species: &[PerceivedSpecies],
) -> Result<(), PotentialError> {
    let mut got: BTreeMap<u8, usize> = BTreeMap::new();
    let mut seen_atoms = BTreeSet::new();
    for sp in species {
        for &idx in &sp.atom_indices {
            if !seen_atoms.insert(idx) {
                return Err(PotentialError::new(
                    "FCHEM-NUM-SINGULAR-GEOMETRY",
                    format!("atom index {idx} duplicated across perceived species"),
                    "Internal graph partition invariant violated.",
                ));
            }
            *got.entry(global_z[idx]).or_insert(0) += 1;
        }
    }
    if &got != expected || seen_atoms.len() != global_z.len() {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            format!("elemental inventory mismatch: expected {expected:?}, got {got:?}"),
            "Internal conservation invariant violated.",
        ));
    }
    Ok(())
}

/// Remove unchanged spectator species (matching exact `canonical_id`, `atom_indices`, and
/// `bond_edges`) so events report the true reacting sub-equation — including degenerate
/// identity-exchange reactions such as concerted proton swaps (`H2O + H2O -> H2O + H2O`).
fn diff_species_multisets(
    before: &[PerceivedSpecies],
    after: &[PerceivedSpecies],
) -> (Vec<String>, Vec<String>, Vec<String>, Vec<String>) {
    fn key_of(sp: &PerceivedSpecies) -> (&str, &[usize], &[(usize, usize)]) {
        (
            sp.canonical_id.as_str(),
            sp.atom_indices.as_slice(),
            sp.bond_edges.as_slice(),
        )
    }
    let after_exact: BTreeSet<_> = after.iter().map(key_of).collect();
    let before_exact: BTreeSet<_> = before.iter().map(key_of).collect();
    let mut b_pairs: Vec<(String, String)> = before
        .iter()
        .filter(|sp| !after_exact.contains(&key_of(sp)))
        .map(|sp| (sp.canonical_id.clone(), sp.formula.clone()))
        .collect();
    let mut a_pairs: Vec<(String, String)> = after
        .iter()
        .filter(|sp| !before_exact.contains(&key_of(sp)))
        .map(|sp| (sp.canonical_id.clone(), sp.formula.clone()))
        .collect();
    b_pairs.sort();
    a_pairs.sort();
    let (b_ids, b_forms): (Vec<_>, Vec<_>) = b_pairs.into_iter().unzip();
    let (a_ids, a_forms): (Vec<_>, Vec<_>) = a_pairs.into_iter().unzip();
    (b_ids, b_forms, a_ids, a_forms)
}

fn format_xyz_bohr(z: &[u8], r_ang: &[[f64; 3]], comment: &str) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "{}", z.len());
    let _ = writeln!(s, "{comment}");
    for (&zi, r) in z.iter().zip(r_ang.iter()) {
        let sym = Element::from_atomic_number(zi)
            .map(Element::symbol)
            .unwrap_or("X");
        let _ = writeln!(
            s,
            "{sym:<2} {:>16.10} {:>16.10} {:>16.10}",
            r[0] * ANG_TO_BOHR,
            r[1] * ANG_TO_BOHR,
            r[2] * ANG_TO_BOHR
        );
    }
    s
}

/// Damped inverse-Hessian **BFGS** local geometry quench with Armijo backtracking and
/// max-displacement trust cap (`0.12 Å`). Returns `(e_quenched_ev, coords_quenched_ang)`.
pub fn quench_bfgs_ang<P: ConservativePotential>(
    pot: &P,
    z: &[u8],
    init_r_ang: &[[f64; 3]],
    max_steps: usize,
    fmax_ev_ang: f64,
    min_dist_brake_ang: f64,
) -> Option<(f64, Vec<[f64; 3]>)> {
    if max_steps == 0 || z.is_empty() || !all_finite(init_r_ang) || !min_dist_brake_ang.is_finite() {
        return None;
    }
    let (d0, _) = min_pair_distance(init_r_ang);
    if d0 < min_dist_brake_ang {
        return None;
    }
    let dim = 3 * z.len();
    let mut r = init_r_ang.to_vec();
    let (mut e, mut f) = eval_pot_ang(pot, z, &r).ok()?;
    if !e.is_finite() || !all_finite(&f) {
        return None;
    }
    // Flat gradient g = -f; inverse Hessian starts as 0.05 * I (Ang^2 / eV).
    let mut h_inv = vec![0.0_f64; dim * dim];
    for k in 0..dim {
        h_inv[k * dim + k] = 0.05;
    }
    let mut g = vec![0.0_f64; dim];
    for i in 0..z.len() {
        g[3 * i] = -f[i][0];
        g[3 * i + 1] = -f[i][1];
        g[3 * i + 2] = -f[i][2];
    }

    let mut has_bfgs_update = false;
    for _iter in 0..max_steps {
        let fmax = f
            .iter()
            .map(|fi| (fi[0] * fi[0] + fi[1] * fi[1] + fi[2] * fi[2]).sqrt())
            .fold(0.0_f64, f64::max);
        if fmax <= fmax_ev_ang {
            break;
        }
        // p = -H_inv * g
        let mut p = vec![0.0_f64; dim];
        for (row, pr) in p.iter_mut().enumerate() {
            let base = row * dim;
            let mut acc = 0.0;
            for col in 0..dim {
                acc += h_inv[base + col] * g[col];
            }
            *pr = -acc;
        }
        let mut gp: f64 = g.iter().zip(p.iter()).map(|(&gi, &pi)| gi * pi).sum();
        if !gp.is_finite() || gp >= 0.0 {
            // Reset inverse Hessian and step direction to steepest descent on non-descent.
            h_inv.fill(0.0);
            for k in 0..dim {
                h_inv[k * dim + k] = 0.05;
            }
            has_bfgs_update = false;
            for (pk, &gk) in p.iter_mut().zip(g.iter()) {
                *pk = -0.05 * gk;
            }
            gp = g.iter().zip(p.iter()).map(|(&gi, &pi)| gi * pi).sum();
            if !gp.is_finite() || gp >= 0.0 {
                break;
            }
        }
        // Trust-cap max single-atom step at 0.12 Ang.
        let mut max_atom_step = 0.0_f64;
        for i in 0..z.len() {
            let s = (p[3 * i] * p[3 * i] + p[3 * i + 1] * p[3 * i + 1] + p[3 * i + 2] * p[3 * i + 2])
                .sqrt();
            if s > max_atom_step {
                max_atom_step = s;
            }
        }
        if max_atom_step > 0.12 {
            let sc = 0.12 / max_atom_step;
            for pk in &mut p {
                *pk *= sc;
            }
            gp *= sc;
        }
        // Armijo backtracking line search.
        let mut alpha = 1.0_f64;
        let mut accepted = None;
        for _bt in 0..8 {
            let mut r_try = r.clone();
            for i in 0..z.len() {
                r_try[i][0] += alpha * p[3 * i];
                r_try[i][1] += alpha * p[3 * i + 1];
                r_try[i][2] += alpha * p[3 * i + 2];
            }
            let (dmin, _) = min_pair_distance(&r_try);
            if dmin >= min_dist_brake_ang
                && let Ok((e_try, f_try)) = eval_pot_ang(pot, z, &r_try)
                && e_try.is_finite()
                && all_finite(&f_try)
                && e_try <= e + 1.0e-4 * alpha * gp
            {
                accepted = Some((alpha, r_try, e_try, f_try));
                break;
            }
            alpha *= 0.5;
        }
        let Some((step_a, r_new, e_new, f_new)) = accepted else {
            break;
        };
        let mut g_new = vec![0.0_f64; dim];
        for (i, fi) in f_new.iter().enumerate() {
            g_new[3 * i] = -fi[0];
            g_new[3 * i + 1] = -fi[1];
            g_new[3 * i + 2] = -fi[2];
        }
        let s: Vec<f64> = p.iter().map(|&pk| step_a * pk).collect();
        let y: Vec<f64> = g_new.iter().zip(g.iter()).map(|(&gn, &go)| gn - go).collect();
        let sy: f64 = s.iter().zip(y.iter()).map(|(&sk, &yk)| sk * yk).sum();
        let ss: f64 = s.iter().map(|&sk| sk * sk).sum();
        let yy: f64 = y.iter().map(|&yk| yk * yk).sum();
        if sy.is_finite()
            && ss.is_finite()
            && yy.is_finite()
            && yy > 1.0e-24
            && sy > 1.0e-8 * (ss * yy).sqrt()
        {
            if !has_bfgs_update {
                // Nocedal & Wright eq. (6.20): scale initial H_0 to match true local curvature
                // (handles both stiff covalent ~20 eV/A^2 and soft vdW ~0.01 eV/A^2 potentials).
                let gamma = (sy / yy).clamp(1.0e-3, 100.0);
                h_inv.fill(0.0);
                for k in 0..dim {
                    h_inv[k * dim + k] = gamma;
                }
                has_bfgs_update = true;
            }
            let rho = 1.0 / sy;
            let mut hy = vec![0.0_f64; dim];
            for (row, hyr) in hy.iter_mut().enumerate() {
                let base = row * dim;
                let mut acc = 0.0;
                for col in 0..dim {
                    acc += h_inv[base + col] * y[col];
                }
                *hyr = acc;
            }
            let yhy: f64 = y.iter().zip(hy.iter()).map(|(&yk, &hyk)| yk * hyk).sum();
            let c1 = rho + rho * rho * yhy;
            for row in 0..dim {
                let base = row * dim;
                let sr = s[row];
                let hyr = hy[row];
                for col in 0..dim {
                    h_inv[base + col] += c1 * sr * s[col] - rho * (hyr * s[col] + sr * hy[col]);
                }
            }
        } else if !has_bfgs_update {
            // Concave tail (d^2V/dr^2 <= 0): gently expand diagonal step scale up to trust cap.
            for k in 0..dim {
                h_inv[k * dim + k] = (h_inv[k * dim + k] * 2.5).min(50.0);
            }
        }
        r = r_new;
        e = e_new;
        f = f_new;
        g = g_new;
    }
    Some((e, r))
}

fn kinetic_energy_ev(masses: &[f64], v: &[[f64; 3]]) -> f64 {
    let mut k = 0.0_f64;
    for (&m, vi) in masses.iter().zip(v.iter()) {
        k += m * (vi[0] * vi[0] + vi[1] * vi[1] + vi[2] * vi[2]);
    }
    HALF_AMU_ANG2_PER_FS2_TO_EV * k
}

fn max_force_norm(forces: &[[f64; 3]]) -> f64 {
    forces
        .iter()
        .map(|f| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt())
        .fold(0.0_f64, f64::max)
}

fn all_finite(arr: &[[f64; 3]]) -> bool {
    arr.iter()
        .all(|a| a[0].is_finite() && a[1].is_finite() && a[2].is_finite())
}

fn record_species_catalog(
    catalog: &mut BTreeMap<String, SpeciesCatalogEntry>,
    species: &[PerceivedSpecies],
    step: usize,
) {
    let mut frame_counts: BTreeMap<&str, (SpeciesIdKind, &str, usize)> = BTreeMap::new();
    for sp in species {
        let entry = frame_counts
            .entry(sp.canonical_id.as_str())
            .or_insert((sp.kind, sp.formula.as_str(), 0));
        entry.2 += 1;
    }
    for (cid, (kind, formula, cnt)) in frame_counts {
        let e = catalog
            .entry(cid.to_owned())
            .or_insert_with(|| SpeciesCatalogEntry {
                canonical_id: cid.to_owned(),
                kind,
                formula: formula.to_owned(),
                first_seen_step: step,
                max_simultaneous_count: cnt,
                frames_observed: 0,
            });
        if cnt > e.max_simultaneous_count {
            e.max_simultaneous_count = cnt;
        }
        e.frames_observed += 1;
    }
}

fn compute_trace_digest(
    final_coords_ang: &[[f64; 3]],
    termination: &TerminationReason,
    catalog: &BTreeMap<String, SpeciesCatalogEntry>,
    events: &[DiscoveredReactionEvent],
) -> String {
    let mut buf = Vec::new();
    buf.extend_from_slice(b"fchem.r005.nanoreactor-trace.v1\n");
    let term_tag = match termination {
        TerminationReason::Completed => "completed",
        TerminationReason::SafetyBrakeMlipCollapse { .. } => "brake",
        TerminationReason::ForceOodSensorTriggered { .. } => "force_ood",
        TerminationReason::NonFiniteState { .. } => "nonfinite",
    };
    buf.extend_from_slice(term_tag.as_bytes());
    for r in final_coords_ang {
        for &c in r {
            buf.extend_from_slice(&c.to_bits().to_le_bytes());
        }
    }
    for (cid, e) in catalog {
        buf.extend_from_slice(cid.as_bytes());
        buf.extend_from_slice(e.formula.as_bytes());
        buf.extend_from_slice(&(e.first_seen_step as u64).to_le_bytes());
        buf.extend_from_slice(&(e.frames_observed as u64).to_le_bytes());
    }
    for ev in events {
        buf.extend_from_slice(ev.event_digest.as_bytes());
        buf.extend_from_slice(&(ev.step as u64).to_le_bytes());
        if let Some(de) = ev.delta_e_mlip_ev {
            buf.extend_from_slice(&de.to_bits().to_le_bytes());
        }
    }
    format!("b3:{}", fs_blake3::hash_bytes(&buf).to_hex())
}

/// Execute a deterministic high-T oscillating-piston nanoreactor (+ optional well-tempered
/// metadynamics) discovery trajectory over any [`ConservativePotential`].
pub fn run_nanoreactor<P: ConservativePotential>(
    pot: &P,
    atomic_numbers: &[u8],
    init_coords_ang: &[[f64; 3]],
    cfg: &NanoreactorConfig,
) -> Result<NanoreactorResult, PotentialError> {
    let n = atomic_numbers.len();
    if n == 0 || init_coords_ang.len() != n {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            "empty or mismatched atomic_numbers / init_coords_ang",
            "Provide non-empty matching slices.",
        ));
    }
    if !all_finite(init_coords_ang) {
        return Err(PotentialError::new(
            "FCHEM-NUM-NONFINITE",
            "init_coords_ang contains non-finite coordinates",
            "Provide finite initial atomic coordinates in Angstrom.",
        ));
    }
    if !cfg.dt_fs.is_finite() || cfg.dt_fs <= 0.0 || cfg.dt_fs > 2.0 {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            format!("invalid timestep dt_fs={}", cfg.dt_fs),
            "Use 0 < dt_fs <= 2.0 fs (0.25-0.5 fs recommended).",
        ));
    }
    if cfg.perception_stride == 0 {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            "perception_stride must be >= 1",
            "Set perception_stride = 10.",
        ));
    }
    if !cfg.min_distance_brake_ang.is_finite()
        || cfg.min_distance_brake_ang < 0.0
        || !cfg.max_force_ood_ev_ang.is_finite()
        || cfg.max_force_ood_ev_ang <= 0.0
    {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!(
                "invalid safety brakes: min_distance_brake_ang={}, max_force_ood_ev_ang={}",
                cfg.min_distance_brake_ang, cfg.max_force_ood_ev_ang
            ),
            "Require finite min_distance_brake_ang >= 0 and max_force_ood_ev_ang > 0.",
        ));
    }
    if !cfg.piston.k_wall_ev_per_ang2.is_finite() || cfg.piston.k_wall_ev_per_ang2 < 0.0 {
        return Err(PotentialError::new(
            "FCHEM-IO-SCHEMA-INVALID",
            format!("invalid piston k_wall_ev_per_ang2={}", cfg.piston.k_wall_ev_per_ang2),
            "Require finite k_wall_ev_per_ang2 >= 0.",
        ));
    }
    if cfg.piston.k_wall_ev_per_ang2 > 0.0 {
        if !cfg.piston.r_outer_ang.is_finite()
            || !cfg.piston.r_inner_ang.is_finite()
            || !cfg.piston.period_fs.is_finite()
            || cfg.piston.r_outer_ang <= 0.0
            || cfg.piston.r_inner_ang <= 0.0
            || cfg.piston.r_inner_ang > cfg.piston.r_outer_ang
            || cfg.piston.period_fs < 0.0
        {
            return Err(PotentialError::new(
                "FCHEM-IO-SCHEMA-INVALID",
                format!(
                    "invalid piston geometry r_inner={}, r_outer={}, period_fs={}",
                    cfg.piston.r_inner_ang, cfg.piston.r_outer_ang, cfg.piston.period_fs
                ),
                "Require finite 0 < r_inner_ang <= r_outer_ang and period_fs >= 0.",
            ));
        }
        if cfg.piston.r_inner_ang < MIN_PISTON_COMPRESSION_RATIO * cfg.piston.r_outer_ang - 1.0e-12 {
            return Err(PotentialError::new(
                "FCHEM-RUNG-MLIP-OOD",
                format!(
                    "harsh piston ratio R_inner/R_outer = {:.3} < {MIN_PISTON_COMPRESSION_RATIO:.2} risks MLIP compression blow-up",
                    cfg.piston.r_inner_ang / cfg.piston.r_outer_ang
                ),
                "Keep R_inner >= 0.70 * R_outer for soft-ramp nanoreactor compression.",
            ));
        }
    }
    let t_target = cfg.thermostat.target_temp_k();
    if !t_target.is_finite() || t_target <= 0.0 {
        return Err(PotentialError::new(
            "FCHEM-NUM-SINGULAR-GEOMETRY",
            format!("invalid thermostat temperature {t_target}"),
            "Provide finite target_temp_k > 0.",
        ));
    }
    match cfg.thermostat {
        ThermostatKind::Langevin { gamma_per_fs, .. } => {
            if !gamma_per_fs.is_finite() || gamma_per_fs < 0.0 {
                return Err(PotentialError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("invalid Langevin friction gamma_per_fs={gamma_per_fs}"),
                    "Require finite gamma_per_fs >= 0.",
                ));
            }
        }
        ThermostatKind::Csvr { tau_fs, .. } => {
            if !tau_fs.is_finite() || tau_fs <= 0.0 {
                return Err(PotentialError::new(
                    "FCHEM-IO-SCHEMA-INVALID",
                    format!("invalid CSVR relaxation time tau_fs={tau_fs}"),
                    "Require finite tau_fs > 0.",
                ));
            }
        }
    }
    let masses: Vec<f64> = atomic_numbers
        .iter()
        .map(|&z| element_mass_amu(z))
        .collect::<Result<Vec<_>, _>>()?;
    let mut meta = match &cfg.metadynamics {
        Some(mc) => {
            for cv in &mc.cvs {
                for &(i, j) in &cv.pairs {
                    if i >= n || j >= n || i == j {
                        return Err(PotentialError::new(
                            "FCHEM-IO-SCHEMA-INVALID",
                            format!("CV '{}' pair ({i}, {j}) out of range for n_atoms={n}", cv.label),
                            "Use distinct atom indices in 0..n_atoms.",
                        ));
                    }
                }
            }
            Some(MetadynamicsState::new(mc.clone())?)
        }
        None => None,
    };
    let mut tracker = HystereticBondTracker::new(
        atomic_numbers,
        cfg.bond_form_scale,
        cfg.bond_break_scale,
        cfg.min_lifetime_fs,
    )?;

    let initial_inventory = elemental_inventory(atomic_numbers);
    let mut catalog: BTreeMap<String, SpeciesCatalogEntry> = BTreeMap::new();
    let mut events: Vec<DiscoveredReactionEvent> = Vec::new();
    let mut anomaly_flags: Vec<String> = Vec::new();
    let mut r = init_coords_ang.to_vec();
    let mut last_confirmed_r = r.clone();
    let mut rng = Rng::new(cfg.seed);

    // Sample deterministic Maxwell-Boltzmann initial velocities and remove COM drift.
    let mut v = vec![[0.0_f64; 3]; n];
    let mut total_mass = 0.0_f64;
    let mut p_com = [0.0_f64; 3];
    for i in 0..n {
        let sigma_v = (KB_EV_PER_K * t_target * EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i]).sqrt();
        v[i] = [
            sigma_v * rng.next_normal(),
            sigma_v * rng.next_normal(),
            sigma_v * rng.next_normal(),
        ];
        total_mass += masses[i];
        p_com[0] += masses[i] * v[i][0];
        p_com[1] += masses[i] * v[i][1];
        p_com[2] += masses[i] * v[i][2];
    }
    let zero_com = matches!(cfg.thermostat, ThermostatKind::Csvr { .. })
        && n > 1
        && cfg.piston.k_wall_ev_per_ang2 <= 0.0;
    if zero_com {
        for vi in &mut v {
            vi[0] -= p_com[0] / total_mass;
            vi[1] -= p_com[1] / total_mass;
            vi[2] -= p_com[2] / total_mass;
        }
    }
    // Langevin injects unprojected 3n Gaussian noise terms; walled CSVR exchanges momentum with the
    // confining sphere. Only free-space CSVR preserves P_COM == 0 (3n - 3 active DOFs).
    let ndof = if zero_com { 3 * n - 3 } else { 3 * n };
    let ke0 = kinetic_energy_ev(&masses, &v);
    if ke0 > 0.0 {
        let target_ke = 0.5 * (ndof as f64) * KB_EV_PER_K * t_target;
        let sc = (target_ke / ke0).sqrt();
        for vi in &mut v {
            vi[0] *= sc;
            vi[1] *= sc;
            vi[2] *= sc;
        }
    }

    // Step-0 hard minimum-distance safety brake check BEFORE calling MLIP!
    let (mut min_dist_seen, pair0) = min_pair_distance(&r);
    if min_dist_seen < cfg.min_distance_brake_ang {
        anomaly_flags.push(ANOMALY_MLIP_COLLAPSE.to_owned());
        let term = TerminationReason::SafetyBrakeMlipCollapse {
            step: 0,
            min_distance_ang: min_dist_seen,
            atom_pair: pair0,
        };
        let trace_digest = compute_trace_digest(&r, &term, &catalog, &events);
        return Ok(NanoreactorResult {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            hypothesis_status: HYPOTHESIS_STATUS_TAG,
            admitted: false,
            writes_to_chemdb: false,
            steps_executed: 0,
            dt_fs: cfg.dt_fs,
            termination: term,
            anomaly_flags,
            initial_inventory,
            inventory_checked_frames: 0,
            min_distance_seen_ang: min_dist_seen,
            max_force_seen_ev_ang: 0.0,
            mean_temp_k: t_target,
            hills_deposited: 0,
            species_catalog: catalog,
            events,
            final_coords_ang: r,
            trace_digest,
        });
    }

    // Initialize step-0 species perception & check elemental conservation.
    tracker.observe(&r, 0.0);
    let sp0 = tracker.confirmed_species();
    verify_species_inventory(&initial_inventory, atomic_numbers, &sp0)?;
    record_species_catalog(&mut catalog, &sp0, 0);
    let mut inv_checked = 1usize;

    let (e0, mut f_tot) = eval_pot_ang(pot, atomic_numbers, &r)?;
    if !e0.is_finite() || !all_finite(&f_tot) {
        let term = TerminationReason::NonFiniteState {
            step: 0,
            detail: "non-finite initial potential energy or force".to_owned(),
        };
        let trace_digest = compute_trace_digest(&r, &term, &catalog, &events);
        return Ok(NanoreactorResult {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            hypothesis_status: HYPOTHESIS_STATUS_TAG,
            admitted: false,
            writes_to_chemdb: false,
            steps_executed: 0,
            dt_fs: cfg.dt_fs,
            termination: term,
            anomaly_flags,
            initial_inventory,
            inventory_checked_frames: inv_checked,
            min_distance_seen_ang: min_dist_seen,
            max_force_seen_ev_ang: f64::NAN,
            mean_temp_k: t_target,
            hills_deposited: 0,
            species_catalog: catalog,
            events,
            final_coords_ang: r,
            trace_digest,
        });
    }
    // Check step-0 MLIP-only force OOD sensor BEFORE adding piston/metadynamics forces!
    let mut max_force_seen = max_force_norm(&f_tot);
    if max_force_seen > cfg.max_force_ood_ev_ang {
        anomaly_flags.push(ANOMALY_FORCE_OOD.to_owned());
        let term = TerminationReason::ForceOodSensorTriggered {
            step: 0,
            max_force_ev_ang: max_force_seen,
        };
        let trace_digest = compute_trace_digest(&r, &term, &catalog, &events);
        return Ok(NanoreactorResult {
            claim_class: ClaimClass::Estimated,
            provenance: PROVENANCE_TAG,
            hypothesis_status: HYPOTHESIS_STATUS_TAG,
            admitted: false,
            writes_to_chemdb: false,
            steps_executed: 0,
            dt_fs: cfg.dt_fs,
            termination: term,
            anomaly_flags,
            initial_inventory,
            inventory_checked_frames: inv_checked,
            min_distance_seen_ang: min_dist_seen,
            max_force_seen_ev_ang: max_force_seen,
            mean_temp_k: t_target,
            hills_deposited: 0,
            species_catalog: catalog,
            events,
            final_coords_ang: r,
            trace_digest,
        });
    }
    let _ = cfg.piston.accumulate_energy_and_forces(&r, 0.0, &mut f_tot);
    if let Some(ms) = meta.as_ref() {
        let _ = ms.accumulate_energy_and_forces(&r, &mut f_tot);
    }
    let mut termination = TerminationReason::Completed;
    let mut steps_executed = 0usize;
    let mut temp_sum = 0.0_f64;
    let dt = cfg.dt_fs;

    for step in 1..=cfg.n_steps {
        let t_now = (step as f64) * dt;
        // First half-kick (B)
        for i in 0..n {
            let fac = 0.5 * dt * EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i];
            v[i][0] += fac * f_tot[i][0];
            v[i][1] += fac * f_tot[i][1];
            v[i][2] += fac * f_tot[i][2];
        }
        match cfg.thermostat {
            ThermostatKind::Csvr { .. } => {
                // Full drift (A)
                for i in 0..n {
                    r[i][0] += dt * v[i][0];
                    r[i][1] += dt * v[i][1];
                    r[i][2] += dt * v[i][2];
                }
            }
            ThermostatKind::Langevin {
                target_temp_k,
                gamma_per_fs,
            } => {
                // BAOAB splitting: half drift (A), exact OU thermostat (O), half drift (A)
                for i in 0..n {
                    r[i][0] += 0.5 * dt * v[i][0];
                    r[i][1] += 0.5 * dt * v[i][1];
                    r[i][2] += 0.5 * dt * v[i][2];
                }
                let c1 = (-gamma_per_fs * dt).exp();
                let c2 = (1.0 - c1 * c1).max(0.0).sqrt();
                for i in 0..n {
                    let sig =
                        (KB_EV_PER_K * target_temp_k * EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i])
                            .sqrt();
                    v[i][0] = c1 * v[i][0] + c2 * sig * rng.next_normal();
                    v[i][1] = c1 * v[i][1] + c2 * sig * rng.next_normal();
                    v[i][2] = c1 * v[i][2] + c2 * sig * rng.next_normal();
                }
                for i in 0..n {
                    r[i][0] += 0.5 * dt * v[i][0];
                    r[i][1] += 0.5 * dt * v[i][1];
                    r[i][2] += 0.5 * dt * v[i][2];
                }
            }
        }

        if !all_finite(&r) {
            termination = TerminationReason::NonFiniteState {
                step,
                detail: "non-finite coordinates after drift".to_owned(),
            };
            break;
        }
        // Hard minimum-distance safety brake BEFORE calling potential!
        let (dmin, pair) = min_pair_distance(&r);
        if dmin < min_dist_seen {
            min_dist_seen = dmin;
        }
        if dmin < cfg.min_distance_brake_ang {
            anomaly_flags.push(ANOMALY_MLIP_COLLAPSE.to_owned());
            termination = TerminationReason::SafetyBrakeMlipCollapse {
                step,
                min_distance_ang: dmin,
                atom_pair: pair,
            };
            break;
        }

        // Conservative force evaluation + spherical piston + optional well-tempered metadynamics.
        let (e_pot, mut f_new) = eval_pot_ang(pot, atomic_numbers, &r)?;
        if !e_pot.is_finite() || !all_finite(&f_new) {
            termination = TerminationReason::NonFiniteState {
                step,
                detail: "non-finite potential energy or forces".to_owned(),
            };
            break;
        }
        let f_mlip_max = max_force_norm(&f_new);
        if f_mlip_max > max_force_seen {
            max_force_seen = f_mlip_max;
        }
        if f_mlip_max > cfg.max_force_ood_ev_ang {
            anomaly_flags.push(ANOMALY_FORCE_OOD.to_owned());
            termination = TerminationReason::ForceOodSensorTriggered {
                step,
                max_force_ev_ang: f_mlip_max,
            };
            break;
        }
        let _ = cfg.piston.accumulate_energy_and_forces(&r, t_now, &mut f_new);
        if let Some(ms) = meta.as_mut() {
            let (v_bias, s_vals) = ms.accumulate_energy_and_forces(&r, &mut f_new);
            if step.is_multiple_of(ms.cfg.stride_steps) {
                ms.deposit(s_vals, v_bias)?;
            }
        }
        f_tot = f_new;

        // Second half-kick (B)
        for i in 0..n {
            let fac = 0.5 * dt * EV_PER_AMU_ANG_TO_ANG_PER_FS2 / masses[i];
            v[i][0] += fac * f_tot[i][0];
            v[i][1] += fac * f_tot[i][1];
            v[i][2] += fac * f_tot[i][2];
        }
        // Apply Bussi-Donadio-Parrinello CSVR thermostat if selected.
        if let ThermostatKind::Csvr {
            target_temp_k,
            tau_fs,
        } = cfg.thermostat
            && tau_fs > 0.0
        {
            let ke = kinetic_energy_ev(&masses, &v);
            if ke > 1.0e-30 {
                let c = (-dt / tau_fs).exp();
                let k_bar = 0.5 * (ndof as f64) * KB_EV_PER_K * target_temp_k;
                let r1 = rng.next_normal();
                let sum_r2 = rng.next_chi_square(ndof.saturating_sub(1));
                let ratio = k_bar / ((ndof as f64) * ke);
                let alpha2 = c
                    + (1.0 - c) * ratio * (r1 * r1 + sum_r2)
                    + 2.0 * r1 * (c * (1.0 - c) * ratio).sqrt();
                let mut alpha = alpha2.max(0.0).sqrt();
                // Bussi–Donadio–Parrinello (2007) Eq. (A8) exact canonical sign flip at strong coupling.
                if c.sqrt() + ((1.0 - c) * ratio).sqrt() * r1 < 0.0 {
                    alpha = -alpha;
                }
                for vi in &mut v {
                    vi[0] *= alpha;
                    vi[1] *= alpha;
                    vi[2] *= alpha;
                }
            }
        }

        let ke_now = kinetic_energy_ev(&masses, &v);
        let t_inst = 2.0 * ke_now / ((ndof as f64) * KB_EV_PER_K);
        temp_sum += t_inst;
        steps_executed = step;

        // Periodic hysteretic bond perception + elemental inventory verification.
        if step.is_multiple_of(cfg.perception_stride) {
            if let Some((before_sp, after_sp)) = tracker.observe(&r, t_now) {
                verify_species_inventory(&initial_inventory, atomic_numbers, &after_sp)?;
                inv_checked += 1;
                record_species_catalog(&mut catalog, &after_sp, step);

                let (b_ids, b_forms, a_ids, a_forms) = diff_species_multisets(&before_sp, &after_sp);
                let box_before_ids: Vec<String> =
                    before_sp.iter().map(|s| s.canonical_id.clone()).collect();
                let box_after_ids: Vec<String> =
                    after_sp.iter().map(|s| s.canonical_id.clone()).collect();
                // Quench representative before/after snapshots via BFGS under active potential.
                let qb_pair = quench_bfgs_ang(
                    pot,
                    atomic_numbers,
                    &last_confirmed_r,
                    cfg.quench_max_steps,
                    cfg.quench_fmax_ev_ang,
                    cfg.min_distance_brake_ang,
                );
                let qa_pair = quench_bfgs_ang(
                    pot,
                    atomic_numbers,
                    &r,
                    cfg.quench_max_steps,
                    cfg.quench_fmax_ev_ang,
                    cfg.min_distance_brake_ang,
                );
                let q_before = qb_pair.as_ref().map(|(e, _)| *e);
                let q_after = qa_pair.as_ref().map(|(e, _)| *e);
                let before_ang = qb_pair
                    .as_ref()
                    .map_or(last_confirmed_r.as_slice(), |(_, c)| c.as_slice());
                let after_ang = qa_pair
                    .as_ref()
                    .map_or(r.as_slice(), |(_, c)| c.as_slice());
                let to_bohr = |xs: &[[f64; 3]]| -> Vec<[f64; 3]> {
                    xs.iter()
                        .map(|p| [p[0] / BOHR_TO_ANG, p[1] / BOHR_TO_ANG, p[2] / BOHR_TO_ANG])
                        .collect()
                };
                // Identify exact non-spectator participating atoms (any fragment whose atom set,
                // canonical ID, or bond edge list changed across the transition).
                #[derive(Eq, PartialEq, Ord, PartialOrd)]
                struct FragmentKey<'a>(&'a [usize], &'a str, &'a [(usize, usize)]);
                let unchanged_after: std::collections::BTreeSet<FragmentKey<'_>> = after_sp
                    .iter()
                    .map(|s| {
                        FragmentKey(
                            s.atom_indices.as_slice(),
                            s.canonical_id.as_str(),
                            s.bond_edges.as_slice(),
                        )
                    })
                    .collect();
                let mut part_set = std::collections::BTreeSet::new();
                for s in &before_sp {
                    let key = FragmentKey(
                        s.atom_indices.as_slice(),
                        s.canonical_id.as_str(),
                        s.bond_edges.as_slice(),
                    );
                    if !unchanged_after.contains(&key) {
                        for &ai in &s.atom_indices {
                            part_set.insert(ai);
                        }
                    }
                }
                let participant_atoms: Vec<usize> = part_set.into_iter().collect();
                let before_coords_bohr = to_bohr(before_ang);
                let after_coords_bohr = to_bohr(after_ang);
                let delta_e_mlip_ev = match (q_before, q_after) {
                    (Some(eb), Some(ea)) => Some(ea - eb),
                    _ => None,
                };
                let comment = format!(
                    "step={step} time_fs={t_now:.3} status={HYPOTHESIS_STATUS_TAG} rxn={} -> {}",
                    b_forms.join(" + "),
                    a_forms.join(" + ")
                );
                let xyz_bohr = format_xyz_bohr(atomic_numbers, &r, &comment);
                let digest_payload = format!(
                    "fchem.r005.event.v1\nstep={step}|b={}|a={}|xyz={xyz_bohr}",
                    box_before_ids.join(","),
                    box_after_ids.join(",")
                );
                let event_digest =
                    format!("b3:{}", fs_blake3::hash_bytes(digest_payload.as_bytes()).to_hex());
                events.push(DiscoveredReactionEvent {
                    event_index: events.len(),
                    step,
                    time_fs: t_now,
                    before_ids: b_ids,
                    after_ids: a_ids,
                    before_formulas: b_forms,
                    after_formulas: a_forms,
                    box_before_ids,
                    box_after_ids,
                    before_quenched_ev: q_before,
                    after_quenched_ev: q_after,
                    delta_e_mlip_ev,
                    snapshot_xyz_bohr: xyz_bohr,
                    participant_atoms,
                    before_coords_bohr,
                    after_coords_bohr,
                    event_digest,
                    hypothesis_status: HYPOTHESIS_STATUS_TAG,
                });
                if !tracker.has_pending_flips() {
                    last_confirmed_r.clone_from(&r);
                }
            } else {
                if !tracker.has_pending_flips() {
                    last_confirmed_r.clone_from(&r);
                }
                let cur_sp = tracker.confirmed_species();
                verify_species_inventory(&initial_inventory, atomic_numbers, &cur_sp)?;
                inv_checked += 1;
                record_species_catalog(&mut catalog, &cur_sp, step);
            }
        }
    }

    let mean_temp_k = if steps_executed > 0 {
        temp_sum / (steps_executed as f64)
    } else {
        t_target
    };
    let hills_deposited = meta.as_ref().map_or(0, |m| m.hills.len());
    let trace_digest = compute_trace_digest(&r, &termination, &catalog, &events);

    Ok(NanoreactorResult {
        claim_class: ClaimClass::Estimated,
        provenance: PROVENANCE_TAG,
        hypothesis_status: HYPOTHESIS_STATUS_TAG,
        admitted: false,
        writes_to_chemdb: false,
        steps_executed,
        dt_fs: cfg.dt_fs,
        termination,
        anomaly_flags,
        initial_inventory,
        inventory_checked_frames: inv_checked,
        min_distance_seen_ang: min_dist_seen,
        max_force_seen_ev_ang: max_force_seen,
        mean_temp_k,
        hills_deposited,
        species_catalog: catalog,
        events,
        final_coords_ang: r,
        trace_digest,
    })
}
