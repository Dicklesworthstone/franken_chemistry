//! United-atom n-alkane liquid system, topology, and declared LJ tail convention (`BD-119.02`).
//!
//! Models a pure united-atom n-alkane liquid (`CH3` end beads, `CH2` interior beads) with minimal
//! harmonic bonds, harmonic bend angles, Ryckaert–Bellemans torsions, and LJ 12-6 nonbonded pairs
//! with **no Coulomb**. The LJ tail convention MUST be declared before any run starts (§17.1
//! long-range row; `CG3-09`, `P5`).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fmt;

use crate::b3;
use crate::log::SplitMix64;
use crate::params::{
    ExecutionPath, ParamError, TraPpeUaParams, UaSiteParams, VerificationReceipt, admit_parameters,
};

/// United-atom site kind for linear n-alkanes (`CH3-(CH2)_{m-2}-CH3`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SiteKind {
    Ch3,
    Ch2,
}

impl SiteKind {
    /// Human-readable site label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ch3 => "CH3",
            Self::Ch2 => "CH2",
        }
    }
}

/// Declared Lennard-Jones 12-6 cutoff and long-range tail convention (§17.1; `CG3-09`; `PD-05`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TailConvention {
    /// Hard cutoff at `r_c`, unshifted pair potential, zero analytic tail correction.
    Truncated,
    /// Potential shifted continuously to zero at `r_c` (`u(r) - u(r_c)`), zero analytic tail.
    TruncatedShifted,
    /// Unshifted pair potential within `r_c` plus isotropic analytic long-range tail corrections
    /// to energy (`U_tail`) and pressure (`P_tail`) assuming `g(r) = 1` for `r > r_c`.
    AnalyticTail,
}

impl TailConvention {
    /// Canonical string recorded in receipts and §56.0 JSON-lines logs.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Truncated => "truncated",
            Self::TruncatedShifted => "truncated-and-shifted",
            Self::AnalyticTail => "analytic-tail",
        }
    }
}

impl fmt::Display for TailConvention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Bonded topology for a united-atom n-alkane system (`BD-119.02`; §56.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlkaneTopology {
    /// Site kind per particle `0..n`.
    pub site_kinds: Vec<SiteKind>,
    /// Harmonic bonds `(i, j)` with `i < j`.
    pub bonds: Vec<(usize, usize)>,
    /// Harmonic bend angles `(i, j, k)` with vertex `j`.
    pub angles: Vec<(usize, usize, usize)>,
    /// Ryckaert–Bellemans proper dihedrals `(i, j, k, l)`.
    pub dihedrals: Vec<(usize, usize, usize, usize)>,
    /// Excluded nonbonded pairs `(i, j)` with `i < j` (TraPPE-UA excludes 1-2, 1-3, and 1-4 pairs).
    pub exclusions: BTreeSet<(usize, usize)>,
    /// Deterministic BLAKE3 digest of this topology for failure diagnostics.
    pub digest: String,
}

impl AlkaneTopology {
    /// Build linear n-alkane topology for `n_chains` identical chains of length `sites_per_chain`.
    ///
    /// A chain of length 1 is a monatomic LJ sphere (0 bonds/angles/dihedrals, used for PD-05).
    /// A chain of length `>= 4` (e.g., n-butane = 4, n-decane = 10) carries `CH3` ends, `CH2`
    /// interior beads, harmonic bonds, harmonic angles, Ryckaert–Bellemans torsions, and
    /// TraPPE-UA 1-2/1-3/1-4 nonbonded exclusions.
    #[must_use]
    pub fn linear_alkanes(n_chains: usize, sites_per_chain: usize) -> Self {
        let total = n_chains * sites_per_chain;
        let mut site_kinds = Vec::with_capacity(total);
        let mut bonds = Vec::new();
        let mut angles = Vec::new();
        let mut dihedrals = Vec::new();
        let mut exclusions = BTreeSet::new();

        for c in 0..n_chains {
            let base = c * sites_per_chain;
            for k in 0..sites_per_chain {
                let kind = if k == 0 || k + 1 == sites_per_chain {
                    SiteKind::Ch3
                } else {
                    SiteKind::Ch2
                };
                site_kinds.push(kind);
            }
            for k in 0..sites_per_chain.saturating_sub(1) {
                let (i, j) = (base + k, base + k + 1);
                bonds.push((i, j));
                exclusions.insert((i, j));
            }
            for k in 0..sites_per_chain.saturating_sub(2) {
                let (i, j, l) = (base + k, base + k + 1, base + k + 2);
                angles.push((i, j, l));
                exclusions.insert((i, l));
            }
            for k in 0..sites_per_chain.saturating_sub(3) {
                let (i, j, m, l) = (base + k, base + k + 1, base + k + 2, base + k + 3);
                dihedrals.push((i, j, m, l));
                exclusions.insert((i, l));
            }
        }

        let mut payload = format!(
            "n_chains={n_chains};sites_per_chain={sites_per_chain};bonds={};angles={};dihedrals={};excl={}",
            bonds.len(),
            angles.len(),
            dihedrals.len(),
            exclusions.len()
        );
        for &(i, j) in &bonds {
            payload.push_str(&format!(";b:{i}-{j}"));
        }
        for &(i, j, k) in &angles {
            payload.push_str(&format!(";a:{i}-{j}-{k}"));
        }
        for &(i, j, k, l) in &dihedrals {
            payload.push_str(&format!(";d:{i}-{j}-{k}-{l}"));
        }
        let digest = b3::digest(payload.as_bytes());

        Self {
            site_kinds,
            bonds,
            angles,
            dihedrals,
            exclusions,
            digest,
        }
    }

    /// Check whether unordered pair `(i, j)` is excluded from nonbonded LJ evaluation.
    #[inline]
    #[must_use]
    pub fn is_excluded(&self, i: usize, j: usize) -> bool {
        let pair = if i < j { (i, j) } else { (j, i) };
        self.exclusions.contains(&pair)
    }

    /// Number of united-atom sites.
    #[inline]
    #[must_use]
    pub fn n_sites(&self) -> usize {
        self.site_kinds.len()
    }
}

/// Errors constructing or validating an [`AlkaneSystem`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SystemError {
    /// Tail convention was omitted (`None`); a run must not start without a declared convention.
    UndeclaredTailConvention,
    /// Parameter licence or Coulomb rejection from [`crate::params`].
    Param(ParamError),
    /// Geometry or configuration invariant violated.
    InvalidGeometry(String),
}

impl fmt::Display for SystemError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UndeclaredTailConvention => f.write_str(
                "tail convention undeclared (§17.1 long-range row; CG3-09): run cannot start without Truncated, TruncatedShifted, or AnalyticTail",
            ),
            Self::Param(err) => write!(f, "{err}"),
            Self::InvalidGeometry(msg) => write!(f, "invalid system geometry: {msg}"),
        }
    }
}

impl std::error::Error for SystemError {}

impl From<ParamError> for SystemError {
    fn from(value: ParamError) -> Self {
        Self::Param(value)
    }
}

/// Complete united-atom n-alkane periodic MD system (`BD-119.02`).
#[derive(Clone, Debug)]
pub struct AlkaneSystem {
    /// Periodic orthorhombic box dimensions `[Lx, Ly, Lz]` (Angstrom, or `sigma` for reduced LJ).
    pub box_dims: [f64; 3],
    /// Site coordinates `r_i = [x, y, z]`.
    pub positions: Vec<[f64; 3]>,
    /// Site velocities `v_i = [vx, vy, vz]`.
    pub velocities: Vec<[f64; 3]>,
    /// Site masses `m_i`.
    pub masses: Vec<f64>,
    /// Bonded topology and exclusions.
    pub topology: AlkaneTopology,
    /// Admitted force-field parameters (dev-only TraPPE-UA or reduced-unit LJ test fixture).
    pub params: TraPpeUaParams,
    /// Nonbonded LJ pair cutoff `r_c`.
    pub cutoff: f64,
    /// Declared LJ tail convention (mandatory, recorded in receipt).
    pub tail_convention: TailConvention,
    /// Verification-only receipt emitted on parameter admission (`INV-RUNG-15`).
    pub receipt: VerificationReceipt,
}

/// Configuration parameters for constructing an [`AlkaneSystem`].
#[derive(Clone, Debug)]
pub struct SystemSpec {
    pub box_dims: [f64; 3],
    pub cutoff: f64,
    pub tail_convention: Option<TailConvention>,
    pub path: ExecutionPath,
}

impl AlkaneSystem {
    /// Construct and validate an [`AlkaneSystem`].
    ///
    /// Enforces:
    /// - `spec.tail_convention` MUST be `Some(...)` (undeclared tail convention refuses before start).
    /// - Parameter admission via [`admit_parameters`] (enforces `INV-RUNG-15` and zero charges).
    /// - Minimum-image convention (`spec.cutoff < 0.5 * min(Lx, Ly, Lz)`).
    /// - Finite positions/velocities matching `topology.n_sites()`.
    pub fn try_new(
        spec: SystemSpec,
        positions: Vec<[f64; 3]>,
        velocities: Vec<[f64; 3]>,
        topology: AlkaneTopology,
        params: TraPpeUaParams,
    ) -> Result<Self, SystemError> {
        let box_dims = spec.box_dims;
        let cutoff = spec.cutoff;
        let tail_convention = spec.tail_convention;
        let path = spec.path;
        let tail = tail_convention.ok_or(SystemError::UndeclaredTailConvention)?;
        let receipt = admit_parameters(&params, path, Some(tail.as_str()))?;

        if !box_dims.iter().all(|&l| l.is_finite() && l > 0.0) {
            return Err(SystemError::InvalidGeometry(format!(
                "box_dims {box_dims:?} must be positive and finite"
            )));
        }
        if !cutoff.is_finite() || cutoff <= 0.0 {
            return Err(SystemError::InvalidGeometry(format!(
                "cutoff {cutoff} must be positive and finite"
            )));
        }
        let min_l = box_dims[0].min(box_dims[1]).min(box_dims[2]);
        if cutoff >= 0.5 * min_l {
            return Err(SystemError::InvalidGeometry(format!(
                "cutoff {cutoff} >= 0.5 * min(box_dims) ({}) violates minimum-image convention",
                0.5 * min_l
            )));
        }
        let n = topology.n_sites();
        if positions.len() != n || velocities.len() != n {
            return Err(SystemError::InvalidGeometry(format!(
                "position/velocity count ({}/{}) != topology site count ({n})",
                positions.len(),
                velocities.len()
            )));
        }
        if !positions
            .iter()
            .chain(velocities.iter())
            .all(|v| v[0].is_finite() && v[1].is_finite() && v[2].is_finite())
        {
            return Err(SystemError::InvalidGeometry(
                "all positions and velocities must be finite".to_owned(),
            ));
        }

        let masses: Vec<f64> = topology
            .site_kinds
            .iter()
            .map(|&k| match k {
                SiteKind::Ch3 => params.ch3.mass_amu,
                SiteKind::Ch2 => params.ch2.mass_amu,
            })
            .collect();

        Ok(Self {
            box_dims,
            positions,
            velocities,
            masses,
            topology,
            params,
            cutoff,
            tail_convention: tail,
            receipt,
        })
    }

    /// Build a deterministic non-overlapping periodic united-atom n-alkane liquid box
    /// (e.g., `200` chains × `10` sites = `2,000` sites for the B5/W7 gate box).
    pub fn build_alkane_liquid(
        n_chains: usize,
        sites_per_chain: usize,
        spec: SystemSpec,
        params: TraPpeUaParams,
        seed: u64,
    ) -> Result<Self, SystemError> {
        let box_l = spec.box_dims[0];
        if (spec.box_dims[1] - box_l).abs() > 1e-12 || (spec.box_dims[2] - box_l).abs() > 1e-12 {
            return Err(SystemError::InvalidGeometry(
                "build_alkane_liquid requires a cubic box (Lx == Ly == Lz)".to_owned(),
            ));
        }
        if n_chains == 0 || sites_per_chain == 0 {
            return Err(SystemError::InvalidGeometry(
                "n_chains and sites_per_chain must be >= 1".to_owned(),
            ));
        }
        let topology = AlkaneTopology::linear_alkanes(n_chains, sites_per_chain);
        let n = topology.n_sites();
        let grid_xy = (n_chains as f64).sqrt().ceil() as usize;
        let spacing_xy = box_l / (grid_xy.max(1) as f64);
        let r0 = params.bond.r0_angstrom;
        let half_theta = 0.5 * params.angle.theta0_rad();
        let dz = r0 * half_theta.sin();
        let dx_zig = r0 * half_theta.cos();

        let mut rng = SplitMix64::new(seed);
        let mut positions = Vec::with_capacity(n);
        let mut velocities = Vec::with_capacity(n);

        for c in 0..n_chains {
            let gx = c % grid_xy.max(1);
            let gy = c / grid_xy.max(1);
            let x0 = (gx as f64 + 0.5) * spacing_xy + rng.range_f64(-0.08, 0.08);
            let y0 = (gy as f64 + 0.5) * spacing_xy + rng.range_f64(-0.08, 0.08);
            let z0 = rng.range_f64(0.0, box_l);
            for k in 0..sites_per_chain {
                let zig = if k % 2 == 0 { 0.0 } else { dx_zig };
                let jitter = [
                    rng.range_f64(-0.02, 0.02),
                    rng.range_f64(-0.02, 0.02),
                    rng.range_f64(-0.02, 0.02),
                ];
                let r = [
                    wrap_coord(x0 + zig + jitter[0], box_l),
                    wrap_coord(y0 + jitter[1], box_l),
                    wrap_coord(z0 + (k as f64) * dz + jitter[2], box_l),
                ];
                positions.push(r);
                velocities.push([
                    rng.range_f64(-0.05, 0.05),
                    rng.range_f64(-0.05, 0.05),
                    rng.range_f64(-0.05, 0.05),
                ]);
            }
        }
        // Remove net center-of-mass momentum.
        let mut total_m = 0.0;
        let mut p_tot = [0.0; 3];
        for (idx, kind) in topology.site_kinds.iter().enumerate() {
            let m = match kind {
                SiteKind::Ch3 => params.ch3.mass_amu,
                SiteKind::Ch2 => params.ch2.mass_amu,
            };
            total_m += m;
            for a in 0..3 {
                p_tot[a] += m * velocities[idx][a];
            }
        }
        if total_m > 0.0 {
            let v_cm = [p_tot[0] / total_m, p_tot[1] / total_m, p_tot[2] / total_m];
            for v in &mut velocities {
                for a in 0..3 {
                    v[a] -= v_cm[a];
                }
            }
        }

        Self::try_new(spec, positions, velocities, topology, params)
    }

    /// Periodic cell volume `Lx * Ly * Lz`.
    #[inline]
    #[must_use]
    pub fn volume(&self) -> f64 {
        self.box_dims[0] * self.box_dims[1] * self.box_dims[2]
    }

    /// Nonbonded parameters for site `i`.
    #[inline]
    #[must_use]
    pub fn site_params(&self, i: usize) -> UaSiteParams {
        match self.topology.site_kinds[i] {
            SiteKind::Ch3 => self.params.ch3,
            SiteKind::Ch2 => self.params.ch2,
        }
    }

    /// Count `(n_ch3, n_ch2)` sites in the system.
    #[must_use]
    pub fn site_counts(&self) -> (usize, usize) {
        let mut n_ch3 = 0usize;
        let mut n_ch2 = 0usize;
        for &k in &self.topology.site_kinds {
            match k {
                SiteKind::Ch3 => n_ch3 += 1,
                SiteKind::Ch2 => n_ch2 += 1,
            }
        }
        (n_ch3, n_ch2)
    }

    /// Kinetic energy `0.5 * sum_i m_i * |v_i|^2`.
    #[must_use]
    pub fn kinetic_energy(&self) -> f64 {
        let mut ke = 0.0;
        for (m, v) in self.masses.iter().zip(self.velocities.iter()) {
            ke += 0.5 * m * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        }
        ke
    }

    /// Translate every particle by `shift` modulo the periodic box.
    pub fn translate_all(&mut self, shift: [f64; 3]) {
        for p in &mut self.positions {
            for a in 0..3 {
                p[a] = wrap_coord(p[a] + shift[a], self.box_dims[a]);
            }
        }
    }
}

/// Wrap coordinate `x` into `[0, box_l)`.
#[inline]
#[must_use]
pub fn wrap_coord(x: f64, box_l: f64) -> f64 {
    let mut y = x % box_l;
    if y < 0.0 {
        y += box_l;
    }
    if y >= box_l {
        y = 0.0;
    }
    y
}

/// Minimum-image displacement `r_i - r_j` in an orthorhombic periodic box.
#[inline]
#[must_use]
pub fn min_image_vec(a: [f64; 3], b: [f64; 3], box_dims: [f64; 3]) -> [f64; 3] {
    [
        min_image_scalar(a[0] - b[0], box_dims[0]),
        min_image_scalar(a[1] - b[1], box_dims[1]),
        min_image_scalar(a[2] - b[2], box_dims[2]),
    ]
}

/// Minimum-image scalar displacement in `[-L/2, L/2]`.
#[inline]
#[must_use]
pub fn min_image_scalar(d: f64, box_l: f64) -> f64 {
    d - box_l * (d / box_l).round()
}
