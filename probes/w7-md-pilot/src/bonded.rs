//! General all-atom topology, bonded force terms (harmonic bonds & angles, Fourier &
//! Ryckaert–Bellemans torsions), exclusions, and source-string 1-4 scaling (`BD-188.01`;
//! §17.1 System and topology; `PD-169`).
//!
//! Follows an OpenMM-style separation into:
//! - [`AllAtomTopology`] & [`AllAtomSystem`]: immutable topology, typed particles, force terms,
//!   exclusions, 1-4 source-string scaling, and declared long-range conventions;
//! - [`AllAtomState`]: mutable positions, velocities, and boundary condition;
//! - Integrator: reuses `BD-119`'s [`crate::verlet::VelocityVerlet`] via [`ForceProvider`].
//!
//! Harmonic bond, harmonic angle, and Ryckaert–Bellemans torsion evaluations delegate directly to
//! `BD-119`'s shared cores in [`crate::lj`] (never a duplicate copy of the UA-chain forms),
//! preserving bit-for-bit identical UA-chain energies and forces (`BD-188.01` regression).

#![forbid(unsafe_code)]

use std::collections::BTreeSet;
use std::fmt;
use std::fmt::Write as _;

use crate::b3;
use crate::electrostatics::{
    ElectrostaticsError, ElectrostaticsScheme, ReciprocalWavevector, build_ewald_wavevectors,
    direct_coulomb_pair_energy_and_f_over_r, erfc_real_pair_energy_and_f_over_r,
    evaluate_ewald_reciprocal_with_wavevectors, ewald_scaled_or_excluded_pair_energy_and_f_over_r,
};
use crate::lj::{
    harmonic_angle_from_disps, harmonic_bond_from_disp, lj_pair_energy_and_f_over_r,
    rb_torsion_from_disps,
};
use crate::neighbour::{CellVerletList, MAX_THREADS, NeighbourError};
use crate::params::{HarmonicAngleParams, HarmonicBondParams, RyckaertBellemansParams};
use crate::system::{AlkaneSystem, TailConvention, min_image_vec};
use crate::verlet::ForceProvider;

/// Boundary condition separating isolated `SE(3)` systems from orthorhombic periodic boxes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoundaryCondition {
    /// Non-periodic isolated cluster/molecule (`SE(3)` rigid-motion invariant).
    Isolated,
    /// Periodic orthorhombic box `[Lx, Ly, Lz]`.
    Periodic([f64; 3]),
}

impl BoundaryCondition {
    /// Displacement `r_i - r_j` respecting periodic minimum-image convention when periodic.
    #[inline]
    #[must_use]
    pub fn displacement(self, r_i: [f64; 3], r_j: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Isolated => [r_i[0] - r_j[0], r_i[1] - r_j[1], r_i[2] - r_j[2]],
            Self::Periodic(box_dims) => min_image_vec(r_i, r_j, box_dims),
        }
    }

    /// Periodic box dimensions if periodic.
    #[inline]
    #[must_use]
    pub const fn periodic_box(self) -> Option<[f64; 3]> {
        match self {
            Self::Isolated => None,
            Self::Periodic(box_dims) => Some(box_dims),
        }
    }
}

/// Typed particle in an all-atom system (`§17.1`).
#[derive(Clone, Debug, PartialEq)]
pub struct AtomType {
    pub name: String,
    pub element: String,
    pub mass_amu: f64,
    pub sigma_angstrom: f64,
    pub epsilon: f64,
    pub charge_e: f64,
}

impl AtomType {
    /// Lorentz-Berthelot nonbonded LJ 12-6 combining rule `(sigma_ij, epsilon_ij)`.
    #[inline]
    #[must_use]
    pub fn lorentz_berthelot(a: &Self, b: &Self) -> (f64, f64) {
        (
            0.5 * (a.sigma_angstrom + b.sigma_angstrom),
            (a.epsilon * b.epsilon).sqrt(),
        )
    }
}

/// 1-4 nonbonded scale factor carried verbatim as the force field's own decimal source string
/// (`§17.1`; `BD-188.01`; `PD-169`).
#[derive(Clone, Debug, PartialEq)]
pub struct SourceScaleFactor {
    /// Term identifier (e.g., `"coulomb_14"` or `"lj_14"`).
    pub term: String,
    /// Verbatim decimal string read directly from the force-field file (never retyped).
    pub source_decimal: String,
    /// Exact `f64` parsed directly from `source_decimal`.
    pub value: f64,
}

impl SourceScaleFactor {
    /// Parse a scale factor directly from its verbatim force-field decimal string.
    pub fn from_source_string(
        term: impl Into<String>,
        source_decimal: impl Into<String>,
    ) -> Result<Self, BondedError> {
        let term = term.into();
        let source_decimal = source_decimal.into();
        let trimmed = source_decimal.trim();
        let dot_count = trimmed.bytes().filter(|&b| b == b'.').count();
        let has_digit = trimmed.bytes().any(|b| b.is_ascii_digit());
        if trimmed.is_empty()
            || !has_digit
            || dot_count > 1
            || !trimmed.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        {
            return Err(BondedError::InvalidScaleFactor {
                term,
                factor_read: source_decimal,
                reason: "must be a canonical non-negative decimal string from force-field source"
                    .to_owned(),
            });
        }
        let value = trimmed
            .parse::<f64>()
            .map_err(|e| BondedError::InvalidScaleFactor {
                term: term.clone(),
                factor_read: source_decimal.clone(),
                reason: format!("f64 parse failed: {e}"),
            })?;
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(BondedError::InvalidScaleFactor {
                term,
                factor_read: source_decimal,
                reason: format!("parsed value {value} outside [0.0, 1.0]"),
            });
        }
        Ok(Self {
            term,
            source_decimal: trimmed.to_owned(),
            value,
        })
    }

    /// Compare this stored scale factor against the force field's authoritative decimal source
    /// string, rejecting any retyped or truncated approximation (e.g. Sage `"0.8333333333"`
    /// retyped as `"0.8333"`, `PD-169`).
    pub fn verify_against_source(&self, expected_source_decimal: &str) -> Result<(), BondedError> {
        let expected_trimmed = expected_source_decimal.trim();
        let expected_val = expected_trimmed.parse::<f64>().map_err(|e| {
            BondedError::InvalidScaleFactor {
                term: self.term.clone(),
                factor_read: expected_source_decimal.to_owned(),
                reason: format!("expected source string is not valid f64: {e}"),
            }
        })?;
        if self.source_decimal != expected_trimmed || self.value.to_bits() != expected_val.to_bits()
        {
            let rel_shift = if expected_val != 0.0 {
                (self.value - expected_val).abs() / expected_val.abs()
            } else {
                (self.value - expected_val).abs()
            };
            return Err(BondedError::RetypedScaleFactor {
                term: self.term.clone(),
                expected_source: expected_trimmed.to_owned(),
                observed_source: self.source_decimal.clone(),
                relative_shift: rel_shift,
            });
        }
        Ok(())
    }
}

/// Pair of source-string 1-4 scale factors (LJ and Coulomb).
#[derive(Clone, Debug, PartialEq)]
pub struct ScaleFactors14 {
    pub lj_14: SourceScaleFactor,
    pub coulomb_14: SourceScaleFactor,
}

/// Harmonic bond entry `(i, j)` reusing [`HarmonicBondParams`] from `BD-119`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondTerm {
    pub i: usize,
    pub j: usize,
    pub params: HarmonicBondParams,
}

/// Harmonic bend angle entry `(i, j, k)` (vertex `j`) reusing [`HarmonicAngleParams`] from `BD-119`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AngleTerm {
    pub i: usize,
    pub j: usize,
    pub k: usize,
    pub params: HarmonicAngleParams,
}

/// Periodic Fourier proper torsion `U(phi) = k_barrier * (1 + cos(periodicity * phi - phase_rad))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FourierTorsionTerm {
    pub i: usize,
    pub j: usize,
    pub k: usize,
    pub l: usize,
    pub k_barrier: f64,
    pub periodicity: u32,
    pub phase_rad: f64,
}

/// Ryckaert–Bellemans proper torsion reusing [`RyckaertBellemansParams`] from `BD-119`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RbTorsionTerm {
    pub i: usize,
    pub j: usize,
    pub k: usize,
    pub l: usize,
    pub params: RyckaertBellemansParams,
}

/// Nonbonded pair classification derived from bonded exclusions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairExclusionKind {
    Normal,
    Excluded,
    Scaled14,
}

/// Canonical 1-2/1-3 exclusion and 1-4 scaling table (strictly disjoint canonical pairs `i < j`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExclusionTable {
    /// Excluded pairs (1-2 bonds and 1-3 angles; contribute zero nonbonded interaction).
    pub excluded: BTreeSet<(usize, usize)>,
    /// 1-4 pairs (3 covalent hops apart and not also 1-2/1-3; scaled by [`ScaleFactors14`]).
    pub pairs_14: BTreeSet<(usize, usize)>,
}

impl ExclusionTable {
    /// Build an empty exclusion table (all pairs normal).
    #[must_use]
    pub fn empty() -> Self {
        Self {
            excluded: BTreeSet::new(),
            pairs_14: BTreeSet::new(),
        }
    }

    /// Construct from explicit sets, canonicalizing pairs to `(min, max)` and keeping `pairs_14`
    /// strictly disjoint from `excluded` (`Excluded` always takes precedence over `Scaled14`).
    #[must_use]
    pub fn from_sets(
        excluded_raw: impl IntoIterator<Item = (usize, usize)>,
        pairs_14_raw: impl IntoIterator<Item = (usize, usize)>,
    ) -> Self {
        let mut excluded = BTreeSet::new();
        for (a, b) in excluded_raw {
            if a != b {
                excluded.insert(canonical_pair(a, b));
            }
        }
        let mut pairs_14 = BTreeSet::new();
        for (a, b) in pairs_14_raw {
            if a != b {
                let p = canonical_pair(a, b);
                if !excluded.contains(&p) {
                    pairs_14.insert(p);
                }
            }
        }
        Self { excluded, pairs_14 }
    }

    /// Automatically derive 1-2/1-3 exclusions and 1-4 pairs from covalent bond connectivity.
    #[must_use]
    pub fn from_bonds(n_atoms: usize, bonds: &[BondTerm]) -> Self {
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); n_atoms];
        let mut excluded = BTreeSet::new();
        for b in bonds {
            if b.i < n_atoms && b.j < n_atoms && b.i != b.j {
                adj[b.i].push(b.j);
                adj[b.j].push(b.i);
                excluded.insert(canonical_pair(b.i, b.j));
            }
        }
        for neighbors in &mut adj {
            neighbors.sort_unstable();
            neighbors.dedup();
        }
        // 1-3 pairs (2 hops).
        for nbrs in &adj {
            for idx_a in 0..nbrs.len() {
                for idx_b in (idx_a + 1)..nbrs.len() {
                    excluded.insert(canonical_pair(nbrs[idx_a], nbrs[idx_b]));
                }
            }
        }
        // 1-4 pairs (3 hops, excluding anything already 1-2 or 1-3).
        let mut pairs_14 = BTreeSet::new();
        for b in bonds {
            if b.i >= n_atoms || b.j >= n_atoms {
                continue;
            }
            for &a in &adj[b.i] {
                if a == b.j {
                    continue;
                }
                for &d in &adj[b.j] {
                    if d == b.i || d == a {
                        continue;
                    }
                    let p = canonical_pair(a, d);
                    if !excluded.contains(&p) {
                        pairs_14.insert(p);
                    }
                }
            }
        }
        Self { excluded, pairs_14 }
    }

    /// Classify unordered pair `(i, j)`.
    #[inline]
    #[must_use]
    pub fn classify(&self, i: usize, j: usize) -> PairExclusionKind {
        let p = canonical_pair(i, j);
        if self.excluded.contains(&p) {
            PairExclusionKind::Excluded
        } else if self.pairs_14.contains(&p) {
            PairExclusionKind::Scaled14
        } else {
            PairExclusionKind::Normal
        }
    }

    /// Return the combined canonical exclusion set `excluded ∪ pairs_14` for building a
    /// [`CellVerletList`] over normal nonbonded pairs while evaluating bonded excluded and 1-4
    /// pairs directly in `O(N)`.
    #[must_use]
    pub fn all_excluded_and_14(&self) -> BTreeSet<(usize, usize)> {
        self.excluded.union(&self.pairs_14).copied().collect()
    }
}

/// Errors constructing or validating all-atom bonded topologies or 1-4 source-string scale factors.
#[derive(Clone, Debug, PartialEq)]
pub enum BondedError {
    /// 1-4 scale factor string failed parsing or range check.
    InvalidScaleFactor {
        term: String,
        factor_read: String,
        reason: String,
    },
    /// 1-4 scale factor was retyped from its force-field source string (`§17.1`, `PD-169`).
    RetypedScaleFactor {
        term: String,
        expected_source: String,
        observed_source: String,
        relative_shift: f64,
    },
    /// Invalid index, parameter, or geometry in topology or state.
    InvalidTopology(String),
    /// Undeclared or invalid electrostatics scheme.
    Electrostatics(ElectrostaticsError),
}

impl fmt::Display for BondedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScaleFactor {
                term,
                factor_read,
                reason,
            } => write!(
                f,
                "invalid 1-4 scale factor for term `{term}` (factor_read=`{factor_read}`): {reason}"
            ),
            Self::RetypedScaleFactor {
                term,
                expected_source,
                observed_source,
                relative_shift,
            } => write!(
                f,
                "1-4 factor retyped for term `{term}` (§17.1; PD-169): expected source string `{expected_source}`, factor read `{observed_source}` (relative shift {relative_shift:.3e})"
            ),
            Self::InvalidTopology(msg) => write!(f, "invalid all-atom topology: {msg}"),
            Self::Electrostatics(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for BondedError {}

impl From<ElectrostaticsError> for BondedError {
    fn from(value: ElectrostaticsError) -> Self {
        Self::Electrostatics(value)
    }
}

/// Immutable all-atom topology and bonded/nonbonded interaction tables (OpenMM System layer).
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomTopology {
    pub atom_types: Vec<AtomType>,
    pub bonds: Vec<BondTerm>,
    pub angles: Vec<AngleTerm>,
    pub fourier_torsions: Vec<FourierTorsionTerm>,
    pub rb_torsions: Vec<RbTorsionTerm>,
    pub exclusions: ExclusionTable,
    pub scale_14: ScaleFactors14,
    pub digest: String,
}

impl AllAtomTopology {
    /// Construct and validate an [`AllAtomTopology`], computing its deterministic BLAKE3 digest.
    pub fn try_new(
        atom_types: Vec<AtomType>,
        bonds: Vec<BondTerm>,
        angles: Vec<AngleTerm>,
        fourier_torsions: Vec<FourierTorsionTerm>,
        rb_torsions: Vec<RbTorsionTerm>,
        exclusions: ExclusionTable,
        scale_14: ScaleFactors14,
    ) -> Result<Self, BondedError> {
        let n = atom_types.len();
        for (idx, at) in atom_types.iter().enumerate() {
            if !at.mass_amu.is_finite() || at.mass_amu <= 0.0 {
                return Err(BondedError::InvalidTopology(format!(
                    "atom {idx} (`{}`) has non-positive mass {}",
                    at.name, at.mass_amu
                )));
            }
            if !at.sigma_angstrom.is_finite()
                || at.sigma_angstrom < 0.0
                || !at.epsilon.is_finite()
                || at.epsilon < 0.0
                || !at.charge_e.is_finite()
            {
                return Err(BondedError::InvalidTopology(format!(
                    "atom {idx} (`{}`) has invalid nonbonded parameters",
                    at.name
                )));
            }
        }
        for b in &bonds {
            if b.i >= n
                || b.j >= n
                || b.i == b.j
                || !b.params.r0_angstrom.is_finite()
                || b.params.r0_angstrom <= 0.0
                || !b.params.k_b_k_per_a2.is_finite()
                || b.params.k_b_k_per_a2 < 0.0
            {
                return Err(BondedError::InvalidTopology(format!(
                    "bond ({}, {}) invalid for n={n}",
                    b.i, b.j
                )));
            }
        }
        for a in &angles {
            if a.i >= n
                || a.j >= n
                || a.k >= n
                || a.i == a.j
                || a.j == a.k
                || a.i == a.k
                || !a.params.theta0_deg.is_finite()
                || !a.params.k_theta_k_per_rad2.is_finite()
                || a.params.k_theta_k_per_rad2 < 0.0
            {
                return Err(BondedError::InvalidTopology(format!(
                    "angle ({}, {}, {}) invalid for n={n}",
                    a.i, a.j, a.k
                )));
            }
        }
        for t in &fourier_torsions {
            if t.i >= n
                || t.j >= n
                || t.k >= n
                || t.l >= n
                || t.i == t.j
                || t.j == t.k
                || t.k == t.l
                || t.periodicity == 0
                || !t.k_barrier.is_finite()
                || !t.phase_rad.is_finite()
            {
                return Err(BondedError::InvalidTopology(format!(
                    "fourier torsion ({}, {}, {}, {}) n={} invalid for n_atoms={n}",
                    t.i, t.j, t.k, t.l, t.periodicity
                )));
            }
        }
        for t in &rb_torsions {
            if t.i >= n
                || t.j >= n
                || t.k >= n
                || t.l >= n
                || t.i == t.j
                || t.j == t.k
                || t.k == t.l
                || !t.params.c_k.iter().all(|c| c.is_finite())
            {
                return Err(BondedError::InvalidTopology(format!(
                    "RB torsion ({}, {}, {}, {}) invalid for n_atoms={n}",
                    t.i, t.j, t.k, t.l
                )));
            }
        }
        for &(a, b) in exclusions.excluded.iter().chain(exclusions.pairs_14.iter()) {
            if a >= n || b >= n || a >= b {
                return Err(BondedError::InvalidTopology(format!(
                    "exclusion pair ({a}, {b}) must satisfy 0 <= a < b < n_atoms={n}"
                )));
            }
        }
        if !exclusions.excluded.is_disjoint(&exclusions.pairs_14) {
            return Err(BondedError::InvalidTopology(
                "exclusions.excluded and exclusions.pairs_14 must be disjoint".to_owned(),
            ));
        }

        // Content-complete canonical topology payload so distinct atoms/charges/bonded terms
        // never collide on `topology.digest`.
        let mut payload = String::new();
        let _ = writeln!(
            payload,
            "v2;n={n};lj14={};coul14={}",
            scale_14.lj_14.source_decimal, scale_14.coulomb_14.source_decimal
        );
        for at in &atom_types {
            let _ = writeln!(
                payload,
                "a:{}:{}:{:016x}:{:016x}:{:016x}:{:016x}",
                at.name,
                at.element,
                at.mass_amu.to_bits(),
                at.sigma_angstrom.to_bits(),
                at.epsilon.to_bits(),
                at.charge_e.to_bits()
            );
        }
        for b in &bonds {
            let _ = writeln!(
                payload,
                "b:{}:{}:{:016x}:{:016x}",
                b.i,
                b.j,
                b.params.r0_angstrom.to_bits(),
                b.params.k_b_k_per_a2.to_bits()
            );
        }
        for a in &angles {
            let _ = writeln!(
                payload,
                "g:{}:{}:{}:{:016x}:{:016x}",
                a.i,
                a.j,
                a.k,
                a.params.theta0_deg.to_bits(),
                a.params.k_theta_k_per_rad2.to_bits()
            );
        }
        for t in &fourier_torsions {
            let _ = writeln!(
                payload,
                "f:{}:{}:{}:{}:{:016x}:{}:{:016x}",
                t.i,
                t.j,
                t.k,
                t.l,
                t.k_barrier.to_bits(),
                t.periodicity,
                t.phase_rad.to_bits()
            );
        }
        for t in &rb_torsions {
            let _ = write!(payload, "r:{}:{}:{}:{}", t.i, t.j, t.k, t.l);
            for c in t.params.c_k {
                let _ = write!(payload, ":{:016x}", c.to_bits());
            }
            payload.push('\n');
        }
        for &(a, b) in &exclusions.excluded {
            let _ = writeln!(payload, "x:{a}:{b}");
        }
        for &(a, b) in &exclusions.pairs_14 {
            let _ = writeln!(payload, "p:{a}:{b}");
        }
        let digest = b3::digest(payload.as_bytes());
        Ok(Self {
            atom_types,
            bonds,
            angles,
            fourier_torsions,
            rb_torsions,
            exclusions,
            scale_14,
            digest,
        })
    }

    /// Number of atoms.
    #[inline]
    #[must_use]
    pub fn n_atoms(&self) -> usize {
        self.atom_types.len()
    }

    /// Atomic masses slice helper.
    #[must_use]
    pub fn masses(&self) -> Vec<f64> {
        self.atom_types.iter().map(|a| a.mass_amu).collect()
    }

    /// Atomic partial charges slice helper.
    #[must_use]
    pub fn charges(&self) -> Vec<f64> {
        self.atom_types.iter().map(|a| a.charge_e).collect()
    }

    /// Total net charge `sum_i q_i`.
    #[must_use]
    pub fn total_charge(&self) -> f64 {
        self.atom_types.iter().map(|a| a.charge_e).sum()
    }
}

/// Mutable dynamic state of an all-atom system (OpenMM State layer).
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomState {
    pub positions: Vec<[f64; 3]>,
    pub velocities: Vec<[f64; 3]>,
    pub boundary: BoundaryCondition,
}

impl AllAtomState {
    /// Construct and validate an [`AllAtomState`].
    pub fn try_new(
        positions: Vec<[f64; 3]>,
        velocities: Vec<[f64; 3]>,
        boundary: BoundaryCondition,
    ) -> Result<Self, BondedError> {
        if positions.len() != velocities.len() {
            return Err(BondedError::InvalidTopology(format!(
                "positions len {} != velocities len {}",
                positions.len(),
                velocities.len()
            )));
        }
        if let BoundaryCondition::Periodic(box_dims) = boundary
            && !box_dims.iter().all(|&l| l.is_finite() && l > 0.0)
        {
            return Err(BondedError::InvalidTopology(format!(
                "periodic box_dims {box_dims:?} must be positive and finite"
            )));
        }
        if !positions
            .iter()
            .chain(velocities.iter())
            .all(|v| v[0].is_finite() && v[1].is_finite() && v[2].is_finite())
        {
            return Err(BondedError::InvalidTopology(
                "all positions and velocities must be finite".to_owned(),
            ));
        }
        Ok(Self {
            positions,
            velocities,
            boundary,
        })
    }

    /// Kinetic energy `0.5 * sum_i m_i * |v_i|^2`.
    #[must_use]
    pub fn kinetic_energy(&self, masses: &[f64]) -> f64 {
        let mut ke = 0.0;
        for (v, &m) in self.velocities.iter().zip(masses.iter()) {
            ke += 0.5 * m * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
        }
        ke
    }
}

/// Complete all-atom system specification combining topology, LJ cutoff/tail, and declared
/// electrostatics scheme (OpenMM System layer).
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomSystem {
    pub topology: AllAtomTopology,
    pub lj_cutoff: f64,
    pub tail_convention: TailConvention,
    pub electrostatics: ElectrostaticsScheme,
}

impl AllAtomSystem {
    /// Construct and validate an [`AllAtomSystem`], rejecting undeclared (`None`) electrostatics.
    pub fn try_new(
        topology: AllAtomTopology,
        lj_cutoff: f64,
        tail_convention: TailConvention,
        electrostatics: Option<ElectrostaticsScheme>,
    ) -> Result<Self, BondedError> {
        let scheme = electrostatics.ok_or(ElectrostaticsError::UndeclaredScheme)?;
        scheme.validate()?;
        if !lj_cutoff.is_finite() || lj_cutoff <= 0.0 {
            return Err(BondedError::InvalidTopology(format!(
                "lj_cutoff={lj_cutoff} must be positive and finite"
            )));
        }
        Ok(Self {
            topology,
            lj_cutoff,
            tail_convention,
            electrostatics: scheme,
        })
    }

    /// Maximum real-space nonbonded cutoff (`max(lj_cutoff, real_cutoff)`) for neighbour-list
    /// construction, or `None` for unscreened infinite-range [`ElectrostaticsScheme::DirectIsolated`].
    #[must_use]
    pub fn short_range_cutoff(&self) -> Option<f64> {
        match self.electrostatics {
            ElectrostaticsScheme::Ewald { real_cutoff, .. }
            | ElectrostaticsScheme::DampedCutoff { real_cutoff, .. } => {
                Some(self.lj_cutoff.max(real_cutoff))
            }
            ElectrostaticsScheme::DirectIsolated { .. } => None,
        }
    }

    /// Lift a `BD-119` united-atom [`AlkaneSystem`] into an [`AllAtomSystem`] sharing the exact
    /// same bonded parameters, exclusions, LJ cutoff, and zero partial charges (`BD-188.01`
    /// UA-chain bit-for-bit regression control).
    pub fn from_alkane_system(alkane: &AlkaneSystem) -> Result<(Self, AllAtomState), BondedError> {
        let atom_types: Vec<AtomType> = alkane
            .topology
            .site_kinds
            .iter()
            .enumerate()
            .map(|(idx, &k)| {
                let sp = alkane.site_params(idx);
                AtomType {
                    name: k.as_str().to_owned(),
                    element: "C".to_owned(),
                    mass_amu: sp.mass_amu,
                    sigma_angstrom: sp.sigma_angstrom,
                    epsilon: sp.epsilon_k,
                    charge_e: 0.0,
                }
            })
            .collect();
        let bonds: Vec<BondTerm> = alkane
            .topology
            .bonds
            .iter()
            .map(|&(i, j)| BondTerm {
                i,
                j,
                params: alkane.params.bond,
            })
            .collect();
        let angles: Vec<AngleTerm> = alkane
            .topology
            .angles
            .iter()
            .map(|&(i, j, k)| AngleTerm {
                i,
                j,
                k,
                params: alkane.params.angle,
            })
            .collect();
        let rb_torsions: Vec<RbTorsionTerm> = alkane
            .topology
            .dihedrals
            .iter()
            .map(|&(i, j, k, l)| RbTorsionTerm {
                i,
                j,
                k,
                l,
                params: alkane.params.torsion_rb,
            })
            .collect();
        // TraPPE-UA excludes 1-2, 1-3, and 1-4 pairs completely (`scale14 = 0.0`).
        let exclusions = ExclusionTable::from_sets(
            alkane.topology.exclusions.iter().copied(),
            std::iter::empty(),
        );
        let scale_14 = ScaleFactors14 {
            lj_14: SourceScaleFactor::from_source_string("lj_14", "0.0")?,
            coulomb_14: SourceScaleFactor::from_source_string("coulomb_14", "0.0")?,
        };
        let topology = AllAtomTopology::try_new(
            atom_types,
            bonds,
            angles,
            Vec::new(),
            rb_torsions,
            exclusions,
            scale_14,
        )?;
        let sys = Self::try_new(
            topology,
            alkane.cutoff,
            alkane.tail_convention,
            Some(ElectrostaticsScheme::DampedCutoff {
                alpha: 0.30,
                real_cutoff: alkane.cutoff,
                shifted_potential: false,
                coulomb_constant: 1.0,
            }),
        )?;
        let state = AllAtomState::try_new(
            alkane.positions.clone(),
            alkane.velocities.clone(),
            BoundaryCondition::Periodic(alkane.box_dims),
        )?;
        Ok((sys, state))
    }
}

/// Toggle individual all-atom force terms (used by per-term FD verification in `BD-188.04`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AllAtomTermMask {
    pub bonds: bool,
    pub angles: bool,
    pub fourier_torsions: bool,
    pub rb_torsions: bool,
    pub lj_nonbonded: bool,
    pub lj_14: bool,
    pub coulomb_real: bool,
    pub coulomb_14: bool,
    pub coulomb_recip: bool,
}

impl AllAtomTermMask {
    /// All force terms enabled (standard simulation default).
    pub const ALL: Self = Self {
        bonds: true,
        angles: true,
        fourier_torsions: true,
        rb_torsions: true,
        lj_nonbonded: true,
        lj_14: true,
        coulomb_real: true,
        coulomb_14: true,
        coulomb_recip: true,
    };

    /// All terms disabled (template for single-term FD checks).
    pub const NONE: Self = Self {
        bonds: false,
        angles: false,
        fourier_torsions: false,
        rb_torsions: false,
        lj_nonbonded: false,
        lj_14: false,
        coulomb_real: false,
        coulomb_14: false,
        coulomb_recip: false,
    };
}

/// Decomposed all-atom potential energy and force evaluation (`BD-188.01`, `.02`).
#[derive(Clone, Debug, PartialEq)]
pub struct AllAtomForceEvaluation {
    pub u_bond: f64,
    pub u_angle: f64,
    pub u_fourier_torsion: f64,
    pub u_rb_torsion: f64,
    pub u_lj_pair: f64,
    pub u_lj_14: f64,
    pub u_coul_real: f64,
    pub u_coul_14: f64,
    pub u_coul_recip: f64,
    pub u_coul_self: f64,
    pub u_coul_background: f64,
    pub forces: Vec<[f64; 3]>,
}

impl AllAtomForceEvaluation {
    /// Total potential energy across all active terms.
    #[must_use]
    pub fn total_potential(&self) -> f64 {
        self.u_bond
            + self.u_angle
            + self.u_fourier_torsion
            + self.u_rb_torsion
            + self.u_lj_pair
            + self.u_lj_14
            + self.u_coul_real
            + self.u_coul_14
            + self.u_coul_recip
            + self.u_coul_self
            + self.u_coul_background
    }

    /// Total electrostatic energy (`real + 1-4 + recip + self + background`).
    #[must_use]
    pub fn total_electrostatic(&self) -> f64 {
        self.u_coul_real
            + self.u_coul_14
            + self.u_coul_recip
            + self.u_coul_self
            + self.u_coul_background
    }

    /// Net force vector `sum_i F_i`.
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
}

/// Evaluate a single periodic Fourier proper torsion `U(phi) = k * (1 + cos(n * phi - phase))`
/// and exact singularity-free Blondel–Karplus analytic forces `(U, F_i, F_j, F_k, F_l)` from
/// bond vectors `b1 = r_j - r_i`, `b2 = r_k - r_j`, `b3 = r_l - r_k`.
///
/// Uses the exact IUPAC signed dihedral `phi = atan2(|b2| * (b1 · (b2 × b3)), (b1 × b2) · (b2 × b3))`
/// and differentiates `phi` directly via Blondel & Karplus (1996) without any `1 / sin(phi)`
/// singularity at cis (`phi = 0`) or trans (`phi = ±pi`).
#[must_use]
pub fn fourier_torsion_from_disps(
    b1: [f64; 3],
    b2: [f64; 3],
    b3: [f64; 3],
    k_barrier: f64,
    periodicity: u32,
    phase_rad: f64,
) -> (f64, [f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    let m = cross(b1, b2);
    let n = cross(b2, b3);
    let m2 = dot(m, m);
    let n2 = dot(n, n);
    let b2_2 = dot(b2, b2);
    if m2 < 1e-24 || n2 < 1e-24 || b2_2 < 1e-24 {
        return (0.0, [0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
    }
    let b2_norm = b2_2.sqrt();
    let y = b2_norm * dot(b1, n);
    let x = dot(m, n);
    let phi = y.atan2(x);

    let nf = f64::from(periodicity);
    let arg = nf * phi - phase_rad;
    let u = k_barrier * (1.0 + arg.cos());
    // s = -dU/dphi = k * n * sin(n * phi - phase)
    let s = k_barrier * nf * arg.sin();

    // Exact Blondel-Karplus gradients u_i = d(phi)/dr_i, u_l = d(phi)/dr_l:
    let u_i = scale3(m, -b2_norm / m2);
    let u_l = scale3(n, b2_norm / n2);
    let c1 = dot(b1, b2) / b2_2;
    let c3 = dot(b3, b2) / b2_2;
    let u_k = sub3(scale3(u_i, c1), scale3(u_l, 1.0 + c3));
    let u_j = add3(scale3(u_i, -(1.0 + c1)), scale3(u_l, c3));

    let f_i = scale3(u_i, s);
    let f_j = scale3(u_j, s);
    let f_k = scale3(u_k, s);
    let f_l = scale3(u_l, s);
    (u, f_i, f_j, f_k, f_l)
}

/// Evaluate a single periodic Fourier proper torsion at atom coordinates `(r_i, r_j, r_k, r_l)`.
#[must_use]
pub fn fourier_torsion_energy_forces(
    r_i: [f64; 3],
    r_j: [f64; 3],
    r_k: [f64; 3],
    r_l: [f64; 3],
    bc: BoundaryCondition,
    term: FourierTorsionTerm,
) -> (f64, [f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    let b1 = bc.displacement(r_j, r_i);
    let b2 = bc.displacement(r_k, r_j);
    let b3 = bc.displacement(r_l, r_k);
    fourier_torsion_from_disps(b1, b2, b3, term.k_barrier, term.periodicity, term.phase_rad)
}

/// Single-pair nonbonded energy and force contribution shared by serial and parallel evaluators
/// (`bonded.rs` and `decomposition.rs` — single source of truth, zero duplicate dispatch).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PairContribution {
    pub i: usize,
    pub j: usize,
    pub u_lj_pair: f64,
    pub u_lj_14: f64,
    pub u_coul_real: f64,
    pub u_coul_14: f64,
    pub u_coul_recip_adj: f64,
    pub f_on_i: [f64; 3],
}

/// Evaluate a single nonbonded pair `(i, j)` with pre-classified [`PairExclusionKind`].
#[inline]
#[must_use]
pub(crate) fn eval_pair_contribution_with_kind(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
    i: usize,
    j: usize,
    kind: PairExclusionKind,
) -> PairContribution {
    let ai = &sys.topology.atom_types[i];
    let aj = &sys.topology.atom_types[j];
    let d = bc.displacement(positions[i], positions[j]);
    let r2 = dot(d, d);
    let qi_qj = ai.charge_e * aj.charge_e;
    let lj_rc = sys.lj_cutoff;
    let lj_scale_14 = sys.topology.scale_14.lj_14.value;
    let coul_scale_14 = sys.topology.scale_14.coulomb_14.value;

    let mut out = PairContribution {
        i,
        j,
        ..PairContribution::default()
    };
    let mut f_over_r_total = 0.0;

    match kind {
        PairExclusionKind::Excluded => {
            // Under periodic Ewald, subtract the spurious reciprocal-space Gaussian interaction
            // for 1-2/1-3 excluded pairs so total excluded Coulomb == 0.
            if mask.coulomb_recip
                && let (
                    BoundaryCondition::Periodic(_),
                    ElectrostaticsScheme::Ewald {
                        alpha,
                        coulomb_constant,
                        ..
                    },
                ) = (bc, sys.electrostatics)
            {
                let (u_adj, f_adj) = ewald_scaled_or_excluded_pair_energy_and_f_over_r(
                    r2,
                    qi_qj,
                    0.0,
                    alpha,
                    coulomb_constant,
                );
                out.u_coul_recip_adj = u_adj;
                f_over_r_total += f_adj;
            }
        }
        PairExclusionKind::Scaled14 => {
            if mask.lj_14 && lj_scale_14 != 0.0 {
                let (sigma, epsilon) = AtomType::lorentz_berthelot(ai, aj);
                if epsilon > 0.0 && sigma > 0.0 {
                    let (u_raw, f_raw) =
                        lj_pair_energy_and_f_over_r(r2, sigma, epsilon, lj_rc, sys.tail_convention);
                    out.u_lj_14 = lj_scale_14 * u_raw;
                    f_over_r_total += lj_scale_14 * f_raw;
                }
            }
            if mask.coulomb_14 {
                match (bc, sys.electrostatics) {
                    (
                        BoundaryCondition::Periodic(_),
                        ElectrostaticsScheme::Ewald {
                            alpha,
                            coulomb_constant,
                            ..
                        },
                    ) if mask.coulomb_recip => {
                        // Combined with reciprocal space (+erf(alpha r)/r), yields exact
                        // `coul_scale_14 * k_e * qi_qj / r` for every alpha.
                        let (u_c, f_c) = ewald_scaled_or_excluded_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            coul_scale_14,
                            alpha,
                            coulomb_constant,
                        );
                        out.u_coul_14 = u_c;
                        f_over_r_total += f_c;
                    }
                    (
                        _,
                        ElectrostaticsScheme::Ewald {
                            alpha,
                            real_cutoff,
                            coulomb_constant,
                            ..
                        },
                    ) => {
                        // Real-space-only check (e.g. isolated 1-4 FD check):
                        let (u_raw, f_raw) = erfc_real_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            alpha,
                            real_cutoff,
                            false,
                            coulomb_constant,
                        );
                        out.u_coul_14 = coul_scale_14 * u_raw;
                        f_over_r_total += coul_scale_14 * f_raw;
                    }
                    (
                        _,
                        ElectrostaticsScheme::DampedCutoff {
                            alpha,
                            real_cutoff,
                            shifted_potential,
                            coulomb_constant,
                        },
                    ) => {
                        let (u_raw, f_raw) = erfc_real_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            alpha,
                            real_cutoff,
                            shifted_potential,
                            coulomb_constant,
                        );
                        out.u_coul_14 = coul_scale_14 * u_raw;
                        f_over_r_total += coul_scale_14 * f_raw;
                    }
                    (_, ElectrostaticsScheme::DirectIsolated { coulomb_constant }) => {
                        let (u_c, f_c) = direct_coulomb_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            coul_scale_14,
                            coulomb_constant,
                        );
                        out.u_coul_14 = u_c;
                        f_over_r_total += f_c;
                    }
                }
            }
        }
        PairExclusionKind::Normal => {
            if mask.lj_nonbonded {
                let (sigma, epsilon) = AtomType::lorentz_berthelot(ai, aj);
                if epsilon > 0.0 && sigma > 0.0 {
                    let (u_lj, f_lj) =
                        lj_pair_energy_and_f_over_r(r2, sigma, epsilon, lj_rc, sys.tail_convention);
                    out.u_lj_pair = u_lj;
                    f_over_r_total += f_lj;
                }
            }
            if mask.coulomb_real {
                match sys.electrostatics {
                    ElectrostaticsScheme::Ewald {
                        alpha,
                        real_cutoff,
                        coulomb_constant,
                        ..
                    } => {
                        let (u_c, f_c) = erfc_real_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            alpha,
                            real_cutoff,
                            false,
                            coulomb_constant,
                        );
                        out.u_coul_real = u_c;
                        f_over_r_total += f_c;
                    }
                    ElectrostaticsScheme::DampedCutoff {
                        alpha,
                        real_cutoff,
                        shifted_potential,
                        coulomb_constant,
                    } => {
                        let (u_c, f_c) = erfc_real_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            alpha,
                            real_cutoff,
                            shifted_potential,
                            coulomb_constant,
                        );
                        out.u_coul_real = u_c;
                        f_over_r_total += f_c;
                    }
                    ElectrostaticsScheme::DirectIsolated { coulomb_constant } => {
                        let (u_c, f_c) = direct_coulomb_pair_energy_and_f_over_r(
                            r2,
                            qi_qj,
                            1.0,
                            coulomb_constant,
                        );
                        out.u_coul_real = u_c;
                        f_over_r_total += f_c;
                    }
                }
            }
        }
    }

    if f_over_r_total != 0.0 {
        out.f_on_i = [
            f_over_r_total * d[0],
            f_over_r_total * d[1],
            f_over_r_total * d[2],
        ];
    }
    out
}

/// Serial reference evaluator for all-atom energies and analytic forces (`BD-188.01`, `.02`).
///
/// Computes every enabled term in canonical order with exact Newton's-third-law symmetry.
#[must_use]
pub fn evaluate_all_atom_forces(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
) -> AllAtomForceEvaluation {
    evaluate_all_atom_forces_with_pairs(sys, positions, bc, mask, None, None)
}

/// Evaluate all-atom energies and forces using an optional `O(N)` [`CellVerletList`] normal pair
/// list (with `excluded ∪ pairs_14` excluded from `normal_pairs` and evaluated directly in `O(N)`)
/// and optional precomputed Ewald wavevectors.
#[must_use]
pub fn evaluate_all_atom_forces_with_pairs(
    sys: &AllAtomSystem,
    positions: &[[f64; 3]],
    bc: BoundaryCondition,
    mask: AllAtomTermMask,
    normal_pairs: Option<&[(u32, u32)]>,
    cached_wavevectors: Option<&[ReciprocalWavevector]>,
) -> AllAtomForceEvaluation {
    let n = positions.len();
    assert_eq!(
        n,
        sys.topology.n_atoms(),
        "evaluate_all_atom_forces: positions.len() ({n}) != topology.n_atoms() ({})",
        sys.topology.n_atoms()
    );
    let mut forces = vec![[0.0; 3]; n];
    let mut u_bond = 0.0;
    let mut u_angle = 0.0;
    let mut u_fourier_torsion = 0.0;
    let mut u_rb_torsion = 0.0;
    let mut u_lj_pair = 0.0;
    let mut u_lj_14 = 0.0;
    let mut u_coul_real = 0.0;
    let mut u_coul_14 = 0.0;
    let mut u_coul_recip = 0.0;
    let mut u_coul_self = 0.0;
    let mut u_coul_background = 0.0;

    if mask.bonds {
        for b in &sys.topology.bonds {
            let d = bc.displacement(positions[b.i], positions[b.j]);
            let (u, fi, fj) = harmonic_bond_from_disp(d, b.params);
            u_bond += u;
            add_in_place(&mut forces[b.i], fi);
            add_in_place(&mut forces[b.j], fj);
        }
    }

    if mask.angles {
        for a in &sys.topology.angles {
            let u_vec = bc.displacement(positions[a.i], positions[a.j]);
            let v_vec = bc.displacement(positions[a.k], positions[a.j]);
            let (u, fi, fj, fk) = harmonic_angle_from_disps(u_vec, v_vec, a.params);
            u_angle += u;
            add_in_place(&mut forces[a.i], fi);
            add_in_place(&mut forces[a.j], fj);
            add_in_place(&mut forces[a.k], fk);
        }
    }

    if mask.fourier_torsions {
        for &t in &sys.topology.fourier_torsions {
            let (u, fi, fj, fk, fl) = fourier_torsion_energy_forces(
                positions[t.i],
                positions[t.j],
                positions[t.k],
                positions[t.l],
                bc,
                t,
            );
            u_fourier_torsion += u;
            add_in_place(&mut forces[t.i], fi);
            add_in_place(&mut forces[t.j], fj);
            add_in_place(&mut forces[t.k], fk);
            add_in_place(&mut forces[t.l], fl);
        }
    }

    if mask.rb_torsions {
        for t in &sys.topology.rb_torsions {
            let b1 = bc.displacement(positions[t.j], positions[t.i]);
            let b2 = bc.displacement(positions[t.k], positions[t.j]);
            let b3 = bc.displacement(positions[t.l], positions[t.k]);
            let (u, fi, fj, fk, fl) = rb_torsion_from_disps(b1, b2, b3, t.params);
            u_rb_torsion += u;
            add_in_place(&mut forces[t.i], fi);
            add_in_place(&mut forces[t.j], fj);
            add_in_place(&mut forces[t.k], fk);
            add_in_place(&mut forces[t.l], fl);
        }
    }

    let mut apply_pair = |p: PairContribution| {
        u_lj_pair += p.u_lj_pair;
        u_lj_14 += p.u_lj_14;
        u_coul_real += p.u_coul_real;
        u_coul_14 += p.u_coul_14;
        u_coul_recip += p.u_coul_recip_adj;
        if p.f_on_i != [0.0; 3] {
            add_in_place(&mut forces[p.i], p.f_on_i);
            forces[p.j][0] -= p.f_on_i[0];
            forces[p.j][1] -= p.f_on_i[1];
            forces[p.j][2] -= p.f_on_i[2];
        }
    };

    if let Some(pairs) = normal_pairs {
        for &(iu, ju) in pairs {
            apply_pair(eval_pair_contribution_with_kind(
                sys,
                positions,
                bc,
                mask,
                iu as usize,
                ju as usize,
                PairExclusionKind::Normal,
            ));
        }
        if mask.coulomb_recip
            && matches!(bc, BoundaryCondition::Periodic(_))
            && matches!(sys.electrostatics, ElectrostaticsScheme::Ewald { .. })
        {
            for &(i, j) in &sys.topology.exclusions.excluded {
                apply_pair(eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    i,
                    j,
                    PairExclusionKind::Excluded,
                ));
            }
        }
        if mask.lj_14 || mask.coulomb_14 {
            for &(i, j) in &sys.topology.exclusions.pairs_14 {
                apply_pair(eval_pair_contribution_with_kind(
                    sys,
                    positions,
                    bc,
                    mask,
                    i,
                    j,
                    PairExclusionKind::Scaled14,
                ));
            }
        }
    } else {
        for i in 0..n {
            for j in (i + 1)..n {
                let kind = sys.topology.exclusions.classify(i, j);
                apply_pair(eval_pair_contribution_with_kind(
                    sys, positions, bc, mask, i, j, kind,
                ));
            }
        }
    }

    if mask.coulomb_recip
        && let (
            BoundaryCondition::Periodic(box_dims),
            ElectrostaticsScheme::Ewald {
                alpha,
                k_max,
                coulomb_constant,
                ..
            },
        ) = (bc, sys.electrostatics)
    {
        let charges = sys.topology.charges();
        let owned_wv;
        let wv = match cached_wavevectors {
            Some(pre) => pre,
            None => {
                owned_wv = build_ewald_wavevectors(box_dims, alpha, k_max, coulomb_constant);
                &owned_wv
            }
        };
        let recip = evaluate_ewald_reciprocal_with_wavevectors(
            positions,
            &charges,
            box_dims,
            alpha,
            coulomb_constant,
            wv,
        );
        u_coul_recip += recip.u_recip;
        u_coul_self += recip.u_self;
        u_coul_background += recip.u_background;
        for (dst, src) in forces.iter_mut().zip(recip.forces.iter()) {
            add_in_place(dst, *src);
        }
    }

    AllAtomForceEvaluation {
        u_bond,
        u_angle,
        u_fourier_torsion,
        u_rb_torsion,
        u_lj_pair,
        u_lj_14,
        u_coul_real,
        u_coul_14,
        u_coul_recip,
        u_coul_self,
        u_coul_background,
        forces,
    }
}

struct AllAtomNeighbourCache {
    nlist: CellVerletList,
    all_exclusions: BTreeSet<(usize, usize)>,
    threads: usize,
    wavevectors: Option<Vec<ReciprocalWavevector>>,
}

/// Adapter wiring [`AllAtomSystem`] into `BD-119`'s generic [`crate::verlet::VelocityVerlet`]
/// integrator (`BD-188.01`, `BD-188.07`), with optional `O(N)` [`CellVerletList`] acceleration.
pub struct AllAtomForceProvider<'a> {
    pub system: &'a AllAtomSystem,
    pub boundary: BoundaryCondition,
    pub mask: AllAtomTermMask,
    cache: Option<AllAtomNeighbourCache>,
}

impl<'a> AllAtomForceProvider<'a> {
    /// Construct a force provider evaluating all active terms of `system` under `boundary`
    /// using exhaustive all-pairs evaluation.
    #[must_use]
    pub const fn new(system: &'a AllAtomSystem, boundary: BoundaryCondition) -> Self {
        Self {
            system,
            boundary,
            mask: AllAtomTermMask::ALL,
            cache: None,
        }
    }

    /// Construct a periodic force provider accelerated by `BD-119`'s `O(N)` [`CellVerletList`]
    /// (rebuilt automatically on half-skin triggers) and precomputed Ewald wavevectors.
    pub fn with_neighbour_list(
        system: &'a AllAtomSystem,
        boundary: BoundaryCondition,
        skin: f64,
        threads: usize,
    ) -> Result<Self, NeighbourError> {
        if !(1..=MAX_THREADS).contains(&threads) {
            return Err(NeighbourError::InvalidThreadCount {
                requested: threads,
                max: MAX_THREADS,
            });
        }
        let BoundaryCondition::Periodic(box_dims) = boundary else {
            return Err(NeighbourError::InvalidGeometry(
                "CellVerletList requires periodic boundary conditions".to_owned(),
            ));
        };
        if !box_dims.iter().all(|&l| l.is_finite() && l > 0.0) {
            return Err(NeighbourError::InvalidGeometry(format!(
                "periodic box dimensions must be finite and positive, got {box_dims:?}"
            )));
        }
        let Some(rc) = system.short_range_cutoff() else {
            return Err(NeighbourError::InvalidGeometry(
                "CellVerletList requires a finite short-range cutoff (Ewald or DampedCutoff)"
                    .to_owned(),
            ));
        };
        let nlist = CellVerletList::new(rc, skin)?;
        let min_box = box_dims[0].min(box_dims[1]).min(box_dims[2]);
        if rc + skin >= 0.5 * min_box {
            return Err(NeighbourError::InvalidGeometry(format!(
                "cutoff + skin ({}) must be strictly less than 0.5 * min(box_dims) ({})",
                rc + skin,
                0.5 * min_box
            )));
        }
        let all_exclusions = system.topology.exclusions.all_excluded_and_14();
        let wavevectors = match system.electrostatics {
            ElectrostaticsScheme::Ewald {
                alpha,
                k_max,
                coulomb_constant,
                ..
            } => Some(build_ewald_wavevectors(
                box_dims,
                alpha,
                k_max,
                coulomb_constant,
            )),
            _ => None,
        };
        Ok(Self {
            system,
            boundary,
            mask: AllAtomTermMask::ALL,
            cache: Some(AllAtomNeighbourCache {
                nlist,
                all_exclusions,
                threads,
                wavevectors,
            }),
        })
    }

    /// Current Verlet neighbour-list rebuild epoch (`0` when running exhaustive all-pairs).
    #[must_use]
    pub fn neighbour_epoch(&self) -> u64 {
        self.cache.as_ref().map_or(0, |c| c.nlist.epoch)
    }
}

impl ForceProvider for AllAtomForceProvider<'_> {
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64 {
        let eval = if let Some(cache) = self.cache.as_mut() {
            let BoundaryCondition::Periodic(box_dims) = self.boundary else {
                unreachable!("neighbour list validated periodic boundary");
            };
            cache
                .nlist
                .maybe_rebuild(positions, box_dims, &cache.all_exclusions, cache.threads)
                .expect("validated periodic neighbour list rebuild");
            evaluate_all_atom_forces_with_pairs(
                self.system,
                positions,
                self.boundary,
                self.mask,
                Some(&cache.nlist.pairs),
                cache.wavevectors.as_deref(),
            )
        } else {
            evaluate_all_atom_forces(self.system, positions, self.boundary, self.mask)
        };
        forces.copy_from_slice(&eval.forces);
        eval.total_potential()
    }

    fn periodic_box(&self) -> Option<[f64; 3]> {
        self.boundary.periodic_box()
    }
}

/// Planted test-only `PD-28` force provider injecting a Newton's-third-law violation on nonbonded
/// pairs (`BD-188.07`, also consumed by `BD-188.06` / `BD-188.09`'s parameterized rigid-motion
/// battery).
pub struct PlantedPd28AllAtomProvider<'a> {
    pub system: &'a AllAtomSystem,
    pub boundary: BoundaryCondition,
    /// Directional asymmetric force bias added to atom `i` only (`F_ij != -F_ji`).
    pub bias_magnitude: f64,
}

impl<'a> PlantedPd28AllAtomProvider<'a> {
    /// Wrap an [`AllAtomSystem`] with an explicit Newton's-third-law defect (`PD-28`).
    #[must_use]
    pub const fn new(
        system: &'a AllAtomSystem,
        boundary: BoundaryCondition,
        bias_magnitude: f64,
    ) -> Self {
        Self {
            system,
            boundary,
            bias_magnitude,
        }
    }
}

impl ForceProvider for PlantedPd28AllAtomProvider<'_> {
    fn compute_forces(&mut self, positions: &[[f64; 3]], forces: &mut [[f64; 3]]) -> f64 {
        let mut eval = evaluate_all_atom_forces(
            self.system,
            positions,
            self.boundary,
            AllAtomTermMask::ALL,
        );
        let n = positions.len();
        let rc2 = self.system.lj_cutoff * self.system.lj_cutoff;
        for i in 0..n {
            for j in (i + 1)..n {
                if self.system.topology.exclusions.classify(i, j) == PairExclusionKind::Excluded {
                    continue;
                }
                let d = self.boundary.displacement(positions[i], positions[j]);
                let r2 = dot(d, d);
                if r2 < rc2 {
                    // PD-28 defect: add asymmetric reactionless bias on atom `i` only (`ΣF != 0`).
                    eval.forces[i][0] += self.bias_magnitude;
                }
            }
        }
        forces.copy_from_slice(&eval.forces);
        eval.total_potential()
    }

    fn periodic_box(&self) -> Option<[f64; 3]> {
        self.boundary.periodic_box()
    }
}

#[inline]
const fn canonical_pair(a: usize, b: usize) -> (usize, usize) {
    if a < b { (a, b) } else { (b, a) }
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
fn add_in_place(dst: &mut [f64; 3], src: [f64; 3]) {
    dst[0] += src[0];
    dst[1] += src[1];
    dst[2] += src[2];
}
