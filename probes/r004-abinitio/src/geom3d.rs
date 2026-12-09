//! 3-D distance-geometry molecular embedding, deterministic conformer generation,
//! Kabsch SO(3) alignment & strict explicit-unit XYZ/extXYZ I/O (`FW-54.02`).
//!
//! Pipeline (Crippen–Havel distance geometry):
//! 1. Expand all implicit hydrogens from `fchem-molgraph` into explicit atomic vertices
//!    (mapping `Ligand::ImplicitHydrogen` onto the exact generated `H` index), or accept
//!    direct explicit `(Z, [x, y, z], charge, spin_2s)` coordinates so open-shell atomic
//!    radicals (`H, C, N, O, F, Cl`) work seamlessly alongside closed-shell SMILES graphs.
//! 2. Populate symmetric `(L_ij, U_ij)` distance bounds [Å] using Pyykkö–Atsumi (2009)
//!    covalent radii (`H..Ar`, `Z = 1..=18`), Bondi/Mantina van der Waals radii,
//!    bond-order / hybridization angles, exact strained 3/4-ring polygon overrides from
//!    `fchem-molgraph`'s minimum cycle basis, double-bond/aromatic/amide 1-4 torsions,
//!    and `L_ij = 0.85 * (r_vdw_i + r_vdw_j)` for nonbonded (`>= 1-5`) pairs.
//! 3. Deterministic Floyd–Warshall triangle-inequality smoothing (`O(N^3)`), failing closed
//!    with `FCHEM-GEOM-BOUNDS-INCONSISTENT` if any `L_ij > U_ij`.
//! 4. Seeded distance sampling -> atom-order-invariant doubly-centered centroid Gram matrix
//!    `G_ij = -0.5 * (d_ij^2 - row_mean_i - col_mean_j + grand_mean)` -> top-3 eigenvectors
//!    via `fsci_linalg::eigh`.
//! 5. Smooth bounds-violation + signed improper chiral-volume + planar-ring/sp2 penalty
//!    minimization via `fsci_opt::lbfgsb`.
//! 6. Proper-rotation (`det(R) = +1`, SO(3)) Kabsch SVD alignment via `fsci_linalg::svd`
//!    and heavy-atom RMSD pruning (`0.25 Å` default).
//!
//! Epistemic rule: generated conformers are **unoptimized `Estimated` initial guesses**
//! (`is_qm_minimum == false`, `admitted == false`, `writes_to_chemdb == false`).

use core::f64::consts::PI;
use core::fmt;

use fchem_elements::Element;
use fchem_molgraph::{
    BondOrder, Chirality, DoubleBondConfig, Ligand, Molecule, StereoState, Vertex, read_smiles,
};
use fsci_linalg::{DecompOptions, eigh, svd};
use fsci_opt::types::MinimizeMethodOptions;
use fsci_opt::{MinimizeOptions, OptimizeMethod, lbfgsb};

use crate::units::{ANGSTROM_TO_BOHR, BOHR_TO_ANGSTROM};
use crate::{EpistemicColor, PROVENANCE_TAG};

/// Citation for single/double/triple covalent radii (H–Ar, `Z = 1..=18`).
pub const COVALENT_RADII_SOURCE: &str = "Pyykko & Atsumi, Chem. Eur. J. 2009, 15, 186-197 (Table 1; single/double/triple bond additive covalent radii in Angstrom), cross-checked with Cordero et al., Dalton Trans. 2008, 2832-2838";

/// Citation for van der Waals radii (H–Ar, `Z = 1..=18`).
pub const VDW_RADII_SOURCE: &str = "Bondi, J. Phys. Chem. 1964, 68, 441-451; Mantina et al., J. Phys. Chem. A 2009, 113, 5806-5812 (Angstrom)";

/// Maximum supported atomic number in the H–Ar covalent/vdW table (`Ar`, `Z = 18`).
pub const MAX_SUPPORTED_Z: u8 = 18;

/// Default heavy-atom RMSD pruning threshold [Å].
pub const DEFAULT_RMSD_THRESHOLD_ANG: f64 = 0.25;

/// Upper bound on atoms admitted from a single XYZ / extXYZ record (prevents OOM on bogus headers).
pub const MAX_XYZ_ATOMS: usize = 10_000;

/// Single-bond covalent radii [Å], indexed by atomic number `Z` (`0` unused, `1..=18`).
/// Source: Pyykkö & Atsumi (2009), *Chem. Eur. J.* 15, 186–197.
const R_COV_1_ANG: [f64; 19] = [
    0.0,  // 0 (unused)
    0.32, // 1 H
    0.46, // 2 He
    1.33, // 3 Li
    1.02, // 4 Be
    0.85, // 5 B
    0.75, // 6 C
    0.71, // 7 N
    0.63, // 8 O
    0.64, // 9 F
    0.67, // 10 Ne
    1.55, // 11 Na
    1.39, // 12 Mg
    1.26, // 13 Al
    1.16, // 14 Si
    1.11, // 15 P
    1.03, // 16 S
    0.99, // 17 Cl
    0.96, // 18 Ar
];

/// Double-bond covalent radii [Å], indexed by `Z = 1..=18` (Pyykkö & Atsumi 2009).
const R_COV_2_ANG: [f64; 19] = [
    0.0,  // 0
    0.32, // 1 H
    0.46, // 2 He
    1.24, // 3 Li
    0.90, // 4 Be
    0.78, // 5 B
    0.67, // 6 C
    0.60, // 7 N
    0.57, // 8 O
    0.59, // 9 F
    0.96, // 10 Ne
    1.60, // 11 Na
    1.32, // 12 Mg
    1.13, // 13 Al
    1.07, // 14 Si
    1.02, // 15 P
    0.94, // 16 S
    0.95, // 17 Cl
    1.07, // 18 Ar
];

/// Triple-bond covalent radii [Å], indexed by `Z = 1..=18` (Pyykkö & Atsumi 2009).
const R_COV_3_ANG: [f64; 19] = [
    0.0,  // 0
    0.32, // 1 H
    0.46, // 2 He
    1.24, // 3 Li
    0.85, // 4 Be
    0.73, // 5 B
    0.60, // 6 C
    0.54, // 7 N
    0.53, // 8 O
    0.53, // 9 F
    0.96, // 10 Ne
    1.60, // 11 Na
    1.27, // 12 Mg
    1.11, // 13 Al
    1.02, // 14 Si
    0.94, // 15 P
    0.95, // 16 S
    0.93, // 17 Cl
    0.96, // 18 Ar
];

/// Van der Waals radii [Å], indexed by `Z = 1..=18` (Bondi 1964 / Mantina 2009).
const R_VDW_ANG: [f64; 19] = [
    0.0,  // 0
    1.20, // 1 H
    1.40, // 2 He
    1.81, // 3 Li
    1.53, // 4 Be
    1.92, // 5 B
    1.70, // 6 C
    1.55, // 7 N
    1.52, // 8 O
    1.47, // 9 F
    1.54, // 10 Ne
    2.27, // 11 Na
    1.73, // 12 Mg
    1.84, // 13 Al
    2.10, // 14 Si
    1.80, // 15 P
    1.80, // 16 S
    1.75, // 17 Cl
    1.88, // 18 Ar
];

/// Typed fail-closed refusal for 3-D embedding and XYZ/extXYZ I/O (§29.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Geom3dRefusal {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

impl fmt::Display for Geom3dRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for Geom3dRefusal {}

/// Explicit length unit required by XYZ / extXYZ reader & writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnit {
    Angstrom,
    Bohr,
}

impl LengthUnit {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Angstrom => "angstrom",
            Self::Bohr => "bohr",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "angstrom" | "angstroms" | "ang" | "a" | "å" => Some(Self::Angstrom),
            "bohr" | "bohrs" | "au" | "a0" | "a_0" => Some(Self::Bohr),
            _ => None,
        }
    }
}

/// Idealized local hybridization state inferred from covalent bond orders & conjugation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hybridization {
    Sp,
    Sp2,
    Sp3,
}

/// Covalent & van der Waals radius record for one element in `H..Ar` (`Z = 1..=18`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElementRadii {
    pub atomic_number: u8,
    pub r_single_ang: f64,
    pub r_double_ang: f64,
    pub r_triple_ang: f64,
    pub r_vdw_ang: f64,
}

/// Look up covalent and van der Waals radii [Å] for atomic number `Z` (`1..=18`).
///
/// # Errors
/// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` if `Z == 0` or `Z > 18`.
pub fn element_radii(z: u8) -> Result<ElementRadii, Geom3dRefusal> {
    if z == 0 || z > MAX_SUPPORTED_Z {
        return Err(Geom3dRefusal {
            code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
            message: format!("element Z={z} is outside the H..Ar (Z=1..={MAX_SUPPORTED_Z}) covalent-radius table"),
            remediation: "Restrict input geometry to elements H..Ar (Z=1..=18) or expand the Pyykko/Bondi table.",
        });
    }
    let idx = z as usize;
    Ok(ElementRadii {
        atomic_number: z,
        r_single_ang: R_COV_1_ANG[idx],
        r_double_ang: R_COV_2_ANG[idx],
        r_triple_ang: R_COV_3_ANG[idx],
        r_vdw_ang: R_VDW_ANG[idx],
    })
}

/// Predicted ideal 1-2 covalent bond length [Å] from Pyykkö–Atsumi radii, bond order,
/// and endpoint hybridizations.
///
/// # Errors
/// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` if either atomic number is outside `1..=18`.
pub fn ideal_bond_length_ang(
    z_a: u8,
    z_b: u8,
    order: BondOrder,
    hyb_a: Hybridization,
    hyb_b: Hybridization,
) -> Result<f64, Geom3dRefusal> {
    let ra = element_radii(z_a)?;
    let rb = element_radii(z_b)?;
    if z_a == 1 && z_b == 1 {
        // Experimental / equilibrium H2 bond length is 0.7414 Å (Pyykko 2*0.32 = 0.64 Å reflects X-H bonds).
        return Ok(0.7414);
    }
    let base = match order {
        BondOrder::Single => {
            let mut d = ra.r_single_ang + rb.r_single_ang;
            // Subtle hybridization shortening for sp2/sp single bonds (e.g. C(sp2)-H, C(sp)-H, amide C-N).
            if hyb_a == Hybridization::Sp2 && z_a == 6 {
                d -= 0.015;
            } else if hyb_a == Hybridization::Sp && z_a == 6 {
                d -= 0.03;
            }
            if hyb_b == Hybridization::Sp2 && z_b == 6 {
                d -= 0.015;
            } else if hyb_b == Hybridization::Sp && z_b == 6 {
                d -= 0.03;
            }
            // Amide / ester resonance shortening for C(sp2)-N/O single bonds.
            if (z_a == 6 && hyb_a == Hybridization::Sp2 && (z_b == 7 || z_b == 8))
                || (z_b == 6 && hyb_b == Hybridization::Sp2 && (z_a == 7 || z_a == 8))
            {
                d -= 0.05;
            }
            d
        }
        BondOrder::Double => ra.r_double_ang + rb.r_double_ang,
        BondOrder::Triple => ra.r_triple_ang + rb.r_triple_ang,
        BondOrder::Aromatic => {
            0.38 * (ra.r_single_ang + rb.r_single_ang) + 0.62 * (ra.r_double_ang + rb.r_double_ang)
        }
        BondOrder::Quadruple => {
            return Err(Geom3dRefusal {
                code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
                message: format!(
                    "quadruple bond between Z={z_a} and Z={z_b} has no Pyykko-Atsumi H..Ar covalent radius entry"
                ),
                remediation: "Quadruple bonds are transition-metal motifs outside the H..Ar (Z=1..=18) single/double/triple/aromatic table.",
            });
        }
    };
    Ok(base)
}

/// Explicit covalent bond between expanded-graph atomic indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExplicitBond {
    pub a: usize,
    pub b: usize,
    pub order: BondOrder,
}

/// Explicit tetrahedral stereocenter after implicit-hydrogen expansion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExplicitTetrahedral {
    pub center: usize,
    /// OpenSMILES order: looking from `ligands[0]` toward `center`, `ligands[1..=3]`
    /// run anticlockwise (`@`) or clockwise (`@@`).
    pub ligands: [usize; 4],
    pub chirality: Chirality,
}

/// Explicit double-bond stereochemistry after implicit-hydrogen expansion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExplicitDoubleBondStereo {
    pub begin: usize,
    pub end: usize,
    pub begin_ref: usize,
    pub end_ref: usize,
    pub config: DoubleBondConfig,
}

/// Explicit-hydrogen molecular topology extracted from `fchem-molgraph`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpandedGraph {
    pub atomic_numbers: Vec<u8>,
    pub symbols: Vec<String>,
    pub formal_charges: Vec<i8>,
    pub bonds: Vec<ExplicitBond>,
    pub adjacency: Vec<Vec<(usize, BondOrder)>>,
    pub hybridization: Vec<Hybridization>,
    /// Minimum cycle basis rings from `fchem-molgraph` (atom indices in cyclic order).
    pub rings: Vec<Vec<usize>>,
    pub ring_is_aromatic: Vec<bool>,
    pub tetrahedrals: Vec<ExplicitTetrahedral>,
    pub double_bond_stereos: Vec<ExplicitDoubleBondStereo>,
    pub total_charge: i32,
    pub default_spin_2s: u32,
    pub has_unspecified_stereo: bool,
}

impl ExpandedGraph {
    #[must_use]
    pub fn n_atoms(&self) -> usize {
        self.atomic_numbers.len()
    }

    #[must_use]
    pub fn heavy_indices(&self) -> Vec<usize> {
        self.atomic_numbers
            .iter()
            .enumerate()
            .filter_map(|(i, &z)| (z > 1).then_some(i))
            .collect()
    }
}

/// One 3-D molecular geometry stored canonically in **Bohr (`a_0`)**.
#[derive(Clone, Debug, PartialEq)]
pub struct Geometry3d {
    pub atomic_numbers: Vec<u8>,
    pub symbols: Vec<String>,
    /// Nuclear Cartesian coordinates in Bohr (`a_0`).
    pub coords_bohr: Vec<[f64; 3]>,
    pub charge: i32,
    pub spin_2s: u32,
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    /// Always `false` for distance-geometry embeddings until optimized by QM (`FW-54.07`).
    pub is_qm_minimum: bool,
    pub penalty: f64,
    pub seed: u64,
    pub comment: String,
}

impl Geometry3d {
    /// Construct a direct explicit geometry (supports isolated open-shell atoms like `H, C, N, O, F, Cl`
    /// that `fchem-molgraph`'s closed-shell valence table refuses).
    ///
    /// # Errors
    /// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` for invalid `Z` (`0` or `> 18`) or
    /// `FCHEM-IO-XYZ-SYNTAX` for non-finite coordinates or empty input.
    pub fn from_explicit(
        atoms: &[(u8, [f64; 3])],
        unit: LengthUnit,
        charge: i32,
        spin_2s: u32,
        comment: impl Into<String>,
    ) -> Result<Self, Geom3dRefusal> {
        if atoms.is_empty() {
            return Err(Geom3dRefusal {
                code: "FCHEM-IO-XYZ-SYNTAX",
                message: "explicit geometry requires at least one atom".to_owned(),
                remediation: "Provide one or more (atomic_number, [x, y, z]) entries.",
            });
        }
        let scale = match unit {
            LengthUnit::Bohr => 1.0,
            LengthUnit::Angstrom => ANGSTROM_TO_BOHR,
        };
        let mut atomic_numbers = Vec::with_capacity(atoms.len());
        let mut symbols = Vec::with_capacity(atoms.len());
        let mut coords_bohr = Vec::with_capacity(atoms.len());
        for (i, &(z, xyz)) in atoms.iter().enumerate() {
            let _ = element_radii(z)?;
            let sym = Element::from_atomic_number(z)
                .map_err(|_| Geom3dRefusal {
                    code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
                    message: format!("unknown atomic number Z={z} at atom {i}"),
                    remediation: "Use valid elements in H..Ar (Z=1..=18).",
                })?
                .symbol()
                .to_owned();
            if xyz.iter().any(|c| !c.is_finite()) {
                return Err(Geom3dRefusal {
                    code: "FCHEM-IO-XYZ-SYNTAX",
                    message: format!("atom {i} ({sym}) has non-finite coordinates"),
                    remediation: "Supply finite IEEE-754 Cartesian coordinates.",
                });
            }
            atomic_numbers.push(z);
            symbols.push(sym);
            coords_bohr.push([xyz[0] * scale, xyz[1] * scale, xyz[2] * scale]);
        }
        let total_z: i64 = atomic_numbers.iter().map(|&z| i64::from(z)).sum();
        let n_elec = total_z - i64::from(charge);
        if n_elec < 0 {
            return Err(Geom3dRefusal {
                code: "FCHEM-IO-XYZ-SYNTAX",
                message: format!(
                    "impossible negative electron count: total_Z={total_z}, charge={charge} -> n_elec={n_elec}"
                ),
                remediation: "Adjust molecular charge so total_Z - charge >= 0.",
            });
        }
        let n_elec_u = n_elec as u64;
        if u64::from(spin_2s) > n_elec_u || !(n_elec_u - u64::from(spin_2s)).is_multiple_of(2) {
            return Err(Geom3dRefusal {
                code: "FCHEM-IO-XYZ-SYNTAX",
                message: format!(
                    "incompatible spin_2s={spin_2s} for n_elec={n_elec_u} (require spin_2s <= n_elec and equal parity)"
                ),
                remediation: "Set spin_2s (2S = multiplicity - 1) consistent with electron parity.",
            });
        }
        Ok(Self {
            atomic_numbers,
            symbols,
            coords_bohr,
            charge,
            spin_2s,
            epistemic: EpistemicColor::Estimated,
            provenance: PROVENANCE_TAG,
            is_qm_minimum: false,
            penalty: 0.0,
            seed: 0,
            comment: comment.into(),
        })
    }

    /// Return nuclear coordinates converted to Angstrom [Å].
    #[must_use]
    pub fn coords_angstrom(&self) -> Vec<[f64; 3]> {
        self.coords_bohr
            .iter()
            .map(|c| [c[0] * BOHR_TO_ANGSTROM, c[1] * BOHR_TO_ANGSTROM, c[2] * BOHR_TO_ANGSTROM])
            .collect()
    }

    /// Return `(atomic_number, xyz_bohr)` pairs for direct handoff to `basis::build_molecular_basis`.
    #[must_use]
    pub fn as_basis_atoms(&self) -> Vec<(u8, [f64; 3])> {
        self.atomic_numbers
            .iter()
            .copied()
            .zip(self.coords_bohr.iter().copied())
            .collect()
    }

    /// Euclidean distance between atoms `i` and `j` in Angstrom [Å].
    #[must_use]
    pub fn distance_ang(&self, i: usize, j: usize) -> f64 {
        dist3(self.coords_bohr[i], self.coords_bohr[j]) * BOHR_TO_ANGSTROM
    }

    /// Bond angle `i - j - k` (vertex `j`) in degrees.
    #[must_use]
    pub fn angle_deg(&self, i: usize, j: usize, k: usize) -> f64 {
        let u = sub3(self.coords_bohr[i], self.coords_bohr[j]);
        let v = sub3(self.coords_bohr[k], self.coords_bohr[j]);
        let nu = norm3(u);
        let nv = norm3(v);
        if nu == 0.0 || nv == 0.0 {
            return 0.0;
        }
        (dot3(u, v) / (nu * nv)).clamp(-1.0, 1.0).acos() * (180.0 / PI)
    }
}

/// Configuration for deterministic Crippen–Havel embedding and conformer generation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbedConfig {
    /// Deterministic PRNG seed (`SplitMix64`).
    pub seed: u64,
    /// When `true`, refuse `FCHEM-IO-SMILES-STEREO-AMBIG` if any stereogenic element is `UnspecifiedPossible`.
    pub strict_stereo: bool,
    /// Desired maximum number of unique RMSD-pruned conformers (`1..=32`).
    pub max_conformers: usize,
    /// Number of candidate embedding trials per requested conformer batch.
    pub num_trials: usize,
    /// Heavy-atom Kabsch RMSD pruning threshold [Å] (`0.25 Å` default).
    pub rmsd_threshold_ang: f64,
    /// Maximum L-BFGS-B iterations per trial.
    pub max_lbfgs_iter: usize,
}

impl Default for EmbedConfig {
    fn default() -> Self {
        Self {
            seed: 0xFCAE_0054_0002_0001,
            strict_stereo: false,
            max_conformers: 1,
            num_trials: 6,
            rmsd_threshold_ang: DEFAULT_RMSD_THRESHOLD_ANG,
            max_lbfgs_iter: 250,
        }
    }
}

/// Symmetric pairwise distance-bounds matrix `(L_ij, U_ij)` [Å] for Crippen–Havel embedding.
#[derive(Clone, Debug, PartialEq)]
pub struct DistanceBounds {
    pub n: usize,
    /// Row-major `n * n` lower bounds [Å].
    pub lower: Vec<f64>,
    /// Row-major `n * n` upper bounds [Å].
    pub upper: Vec<f64>,
    /// Row-major `n * n` objective weights.
    pub weight: Vec<f64>,
}

impl DistanceBounds {
    /// Create a fresh bounds matrix initialized to `[0, big]` (`0` on diagonal).
    #[must_use]
    pub fn new(n: usize, default_upper: f64) -> Self {
        let mut lower = vec![0.0; n * n];
        let mut upper = vec![default_upper; n * n];
        let weight = vec![8.0; n * n];
        for i in 0..n {
            lower[i * n + i] = 0.0;
            upper[i * n + i] = 0.0;
        }
        Self {
            n,
            lower,
            upper,
            weight,
        }
    }

    #[must_use]
    pub fn get_lower(&self, i: usize, j: usize) -> f64 {
        self.lower[i * self.n + j]
    }

    #[must_use]
    pub fn get_upper(&self, i: usize, j: usize) -> f64 {
        self.upper[i * self.n + j]
    }

    /// Tighten symmetric bounds on pair `(i, j)` (`i != j`).
    pub fn tighten(&mut self, i: usize, j: usize, lo: f64, hi: f64, w: f64) {
        if i == j {
            return;
        }
        let a = i * self.n + j;
        let b = j * self.n + i;
        let new_lo = self.lower[a].max(lo);
        let new_hi = self.upper[a].min(hi);
        self.lower[a] = new_lo;
        self.lower[b] = new_lo;
        self.upper[a] = new_hi;
        self.upper[b] = new_hi;
        let nw = self.weight[a].max(w);
        self.weight[a] = nw;
        self.weight[b] = nw;
    }

    /// Directly overwrite symmetric bounds on pair `(i, j)` (useful for explicit overrides / negative tests).
    pub fn set_pair(&mut self, i: usize, j: usize, lo: f64, hi: f64, w: f64) {
        if i == j {
            return;
        }
        let a = i * self.n + j;
        let b = j * self.n + i;
        self.lower[a] = lo;
        self.lower[b] = lo;
        self.upper[a] = hi;
        self.upper[b] = hi;
        self.weight[a] = w;
        self.weight[b] = w;
    }

    /// Run deterministic Floyd–Warshall triangle-inequality smoothing (`O(N^3)`).
    ///
    /// Enforces for every triple `(i, j, k)`:
    /// - `U_ij <= U_ik + U_kj`
    /// - `L_ij >= L_ik - U_kj` and `L_ij >= L_jk - U_ik`
    ///
    /// # Errors
    /// Fails closed with `FCHEM-GEOM-BOUNDS-INCONSISTENT` if any bound is non-finite,
    /// negative, or violates `L_ij > U_ij` (tolerance `1e-9 Å` for float rounding).
    pub fn smooth_triangle_inequality(&mut self) -> Result<(), Geom3dRefusal> {
        let n = self.n;
        for i in 0..n {
            for j in (i + 1)..n {
                let lo = self.lower[i * n + j];
                let hi = self.upper[i * n + j];
                if !lo.is_finite() || !hi.is_finite() || lo < 0.0 || hi < 0.0 {
                    return Err(Geom3dRefusal {
                        code: "FCHEM-GEOM-BOUNDS-INCONSISTENT",
                        message: format!("non-finite or negative initial distance bound on ({i},{j}): [{lo}, {hi}]"),
                        remediation: "Provide finite non-negative lower/upper distance bounds.",
                    });
                }
                if lo > hi + 1e-9 {
                    return Err(Geom3dRefusal {
                        code: "FCHEM-GEOM-BOUNDS-INCONSISTENT",
                        message: format!("inconsistent initial distance bounds on ({i},{j}): L={lo:.6} > U={hi:.6}"),
                        remediation: "Check strained ring geometry or conflicting distance constraints.",
                    });
                }
            }
        }

        for k in 0..n {
            for i in 0..n {
                let u_ik = self.upper[i * n + k];
                let l_ik = self.lower[i * n + k];
                for j in (i + 1)..n {
                    let idx = i * n + j;
                    let sym = j * n + i;
                    let u_kj = self.upper[k * n + j];
                    let l_kj = self.lower[k * n + j];
                    let sum_u = u_ik + u_kj;
                    if sum_u < self.upper[idx] {
                        self.upper[idx] = sum_u;
                        self.upper[sym] = sum_u;
                    }
                    let diff1 = l_ik - u_kj;
                    let diff2 = l_kj - u_ik;
                    let best_l = diff1.max(diff2);
                    if best_l > self.lower[idx] {
                        self.lower[idx] = best_l;
                        self.lower[sym] = best_l;
                    }
                    if self.lower[idx] > self.upper[idx] + 1e-9 {
                        return Err(Geom3dRefusal {
                            code: "FCHEM-GEOM-BOUNDS-INCONSISTENT",
                            message: format!(
                                "triangle-inequality smoothing failed on pair ({i},{j}) via pivot {k}: L={:.6} > U={:.6}",
                                self.lower[idx], self.upper[idx]
                            ),
                            remediation: "Inspect topology/ring constraints; impossible distance bounds cannot embed in R^3.",
                        });
                    }
                }
            }
        }
        // Clamp any sub-nanometer rounding slip `L in (U, U + 1e-9]`.
        for i in 0..n {
            for j in (i + 1)..n {
                let idx = i * n + j;
                if self.lower[idx] > self.upper[idx] {
                    let mid = 0.5 * (self.lower[idx] + self.upper[idx]);
                    self.lower[idx] = mid;
                    self.lower[j * n + i] = mid;
                    self.upper[idx] = mid;
                    self.upper[j * n + i] = mid;
                }
            }
        }
        Ok(())
    }
}

/// Expand all implicit hydrogens in a perceived `fchem_molgraph::Molecule` into explicit atoms.
///
/// # Errors
/// - `FCHEM-IO-SMILES-STEREO-AMBIG` if `strict_stereo` is `true` and any stereocenter or
///   double bond has `StereoState::UnspecifiedPossible`.
/// - `FCHEM-RUNG-SOURCE-UNRESOLVED` if any atom has `Z == 0` or `Z > 18` or is an attachment site.
pub fn expand_molecule(mol: &Molecule, strict_stereo: bool) -> Result<ExpandedGraph, Geom3dRefusal> {
    let stereo_assignments = mol.stereo_elements().map_err(|r| Geom3dRefusal {
        code: "FCHEM-IO-SMILES-STEREO-AMBIG",
        message: format!("stereo perception failed: {r}"),
        remediation: "Supply explicit stereochemistry annotations (@/@@ or / and \\).",
    })?;
    let unspecified: Vec<_> = stereo_assignments
        .iter()
        .filter(|sa| sa.state == StereoState::UnspecifiedPossible)
        .collect();
    if strict_stereo && !unspecified.is_empty() {
        return Err(Geom3dRefusal {
            code: "FCHEM-IO-SMILES-STEREO-AMBIG",
            message: format!(
                "{} stereogenic element(s) are unspecified under strict_stereo mode: {:?}",
                unspecified.len(),
                unspecified.iter().map(|u| u.element).collect::<Vec<_>>()
            ),
            remediation: "Specify explicit @/@@ or E/Z stereo in SMILES, or disable strict_stereo only when enumerating racemates explicitly.",
        });
    }

    let g = mol.graph();
    let n_orig = g.vertex_count();
    let mut atomic_numbers = Vec::with_capacity(n_orig * 2);
    let mut symbols = Vec::with_capacity(n_orig * 2);
    let mut formal_charges = Vec::with_capacity(n_orig * 2);
    let mut implicit_h_indices: Vec<Vec<usize>> = vec![Vec::new(); n_orig];

    for (vi, v) in g.vertices().iter().enumerate() {
        let Vertex::Atom(atom) = v else {
            return Err(Geom3dRefusal {
                code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
                message: format!("vertex {vi} is an attachment site (*), not a chemical element"),
                remediation: "Cap polymer/fragment attachment sites before 3-D quantum embedding.",
            });
        };
        let z = atom.atomic_number();
        let _ = element_radii(z)?;
        atomic_numbers.push(z);
        symbols.push(atom.symbol().to_owned());
        formal_charges.push(atom.charge);
    }

    let mut bonds = Vec::with_capacity(g.bonds().len() + n_orig * 2);
    for b in g.bonds() {
        bonds.push(ExplicitBond {
            a: b.a,
            b: b.b,
            order: b.order,
        });
    }

    // Append explicit hydrogens deterministically in parent vertex order.
    for (vi, v) in g.vertices().iter().enumerate() {
        let h_count = v.hydrogens();
        for _ in 0..h_count {
            let h_idx = atomic_numbers.len();
            atomic_numbers.push(1);
            symbols.push("H".to_owned());
            formal_charges.push(0);
            bonds.push(ExplicitBond {
                a: vi,
                b: h_idx,
                order: BondOrder::Single,
            });
            implicit_h_indices[vi].push(h_idx);
        }
    }

    let n = atomic_numbers.len();
    let mut adjacency = vec![Vec::new(); n];
    for b in &bonds {
        adjacency[b.a].push((b.b, b.order));
        adjacency[b.b].push((b.a, b.order));
    }

    // Ring basis from fchem-molgraph (heavy-atom subgraph indices equal expanded indices 0..n_orig).
    let ring_info = mol.rings();
    let mut rings = Vec::new();
    let mut ring_is_aromatic = Vec::new();
    for ring in ring_info.basis() {
        let is_arom = ring.bonds.iter().all(|&bi| g.bonds()[bi].order == BondOrder::Aromatic);
        rings.push(ring.atoms.clone());
        ring_is_aromatic.push(is_arom);
    }

    // Infer sp / sp2 / sp3 hybridization per atom (handling hypervalent S/P and amide N).
    let mut hybridization = vec![Hybridization::Sp3; n];
    for i in 0..n {
        let deg = adjacency[i].len();
        let zi = atomic_numbers[i];
        let n_triple = adjacency[i]
            .iter()
            .filter(|(_, o)| *o == BondOrder::Triple)
            .count();
        let n_double = adjacency[i]
            .iter()
            .filter(|(_, o)| *o == BondOrder::Double)
            .count();
        let n_arom = adjacency[i]
            .iter()
            .filter(|(_, o)| *o == BondOrder::Aromatic)
            .count();
        hybridization[i] = if deg >= 4 {
            // 4-coordinate centers (incl. sulfones R2SO2, H2SO4, H3PO4, POCl3) are tetrahedral sp3.
            Hybridization::Sp3
        } else if n_triple > 0 {
            Hybridization::Sp
        } else if n_double >= 2 {
            // Cumulated linear sp (CO2, CS2, allene, ketene, isocyanate, N2O) vs bent SO2 / planar SO3.
            if deg <= 2 && matches!(zi, 4 | 5 | 6 | 7 | 14) {
                Hybridization::Sp
            } else {
                Hybridization::Sp2
            }
        } else if (n_arom > 0 || n_double == 1)
            && !(zi == 16 && formal_charges[i] == 0 && deg == 3 && n_double == 1)
        {
            // Exclude neutral pyramidal sulfoxides (R2S=O) which retain a lone pair (~106°).
            Hybridization::Sp2
        } else {
            Hybridization::Sp3
        };
    }
    // Amide/urea/carbamate nitrogen (neutral N with degree 3 bonded to sp2 C=O/C=N) is planar sp2.
    for i in 0..n {
        if atomic_numbers[i] == 7
            && formal_charges[i] == 0
            && hybridization[i] == Hybridization::Sp3
            && adjacency[i].len() == 3
        {
            let adj_to_carbonyl = adjacency[i].iter().any(|&(nb, o)| {
                o == BondOrder::Single
                    && atomic_numbers[nb] == 6
                    && adjacency[nb].iter().any(|&(nb2, o2)| {
                        nb2 != i && o2 == BondOrder::Double && (atomic_numbers[nb2] == 8 || atomic_numbers[nb2] == 7)
                    })
            });
            if adj_to_carbonyl {
                hybridization[i] = Hybridization::Sp2;
            }
        }
    }

    let resolve_ligand = |center: usize, lig: Ligand| -> Result<usize, Geom3dRefusal> {
        match lig {
            Ligand::Vertex(v) => Ok(v),
            Ligand::ImplicitHydrogen => implicit_h_indices[center].first().copied().ok_or_else(|| {
                Geom3dRefusal {
                    code: "FCHEM-IO-SMILES-STEREO-AMBIG",
                    message: format!("stereo spec on atom {center} refers to missing implicit hydrogen"),
                    remediation: "Check SMILES bracket hydrogen count on the stereocenter.",
                }
            }),
        }
    };

    let mut tetrahedrals = Vec::with_capacity(g.tetrahedral_specs().len());
    for ts in g.tetrahedral_specs() {
        let resolved = [
            resolve_ligand(ts.center, ts.ligands[0])?,
            resolve_ligand(ts.center, ts.ligands[1])?,
            resolve_ligand(ts.center, ts.ligands[2])?,
            resolve_ligand(ts.center, ts.ligands[3])?,
        ];
        tetrahedrals.push(ExplicitTetrahedral {
            center: ts.center,
            ligands: resolved,
            chirality: ts.chirality,
        });
    }

    let mut double_bond_stereos = Vec::with_capacity(g.double_bond_specs().len());
    for ds in g.double_bond_specs() {
        double_bond_stereos.push(ExplicitDoubleBondStereo {
            begin: ds.begin,
            end: ds.end,
            begin_ref: resolve_ligand(ds.begin, ds.begin_ref)?,
            end_ref: resolve_ligand(ds.end, ds.end_ref)?,
            config: ds.config,
        });
    }

    let total_charge: i32 = formal_charges.iter().map(|&c| i32::from(c)).sum();
    let total_z: i32 = atomic_numbers.iter().map(|&z| i32::from(z)).sum();
    let n_elec = (total_z - total_charge).max(0) as u32;
    let default_spin_2s = n_elec % 2;

    Ok(ExpandedGraph {
        atomic_numbers,
        symbols,
        formal_charges,
        bonds,
        adjacency,
        hybridization,
        rings,
        ring_is_aromatic,
        tetrahedrals,
        double_bond_stereos,
        total_charge,
        default_spin_2s,
        has_unspecified_stereo: !unspecified.is_empty(),
    })
}

/// Build and triangle-smooth Crippen–Havel distance bounds `(L_ij, U_ij)` [Å] for `graph`.
///
/// # Errors
/// Returns `FCHEM-GEOM-BOUNDS-INCONSISTENT` if smoothing detects impossible bounds.
pub fn build_distance_bounds(graph: &ExpandedGraph) -> Result<DistanceBounds, Geom3dRefusal> {
    let n = graph.n_atoms();
    let max_span = (n as f64 * 2.2).max(6.0);
    let mut bounds = DistanceBounds::new(n, max_span);

    // Compute shortest topological path lengths (BFS) up to 5 to classify 1-2, 1-3, 1-4, >=1-5.
    let mut topo = vec![vec![99u8; n]; n];
    for (start, dists) in topo.iter_mut().enumerate() {
        dists[start] = 0;
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(start);
        while let Some(u) = queue.pop_front() {
            let d = dists[u];
            if d >= 5 {
                continue;
            }
            for &(v, _) in &graph.adjacency[u] {
                if dists[v] > d + 1 {
                    dists[v] = d + 1;
                    queue.push_back(v);
                }
            }
        }
    }

    // 1-2 bonded lengths.
    let mut bond_len = vec![vec![0.0_f64; n]; n];
    for b in &graph.bonds {
        let mut d = ideal_bond_length_ang(
            graph.atomic_numbers[b.a],
            graph.atomic_numbers[b.b],
            b.order,
            graph.hybridization[b.a],
            graph.hybridization[b.b],
        )?;
        // Slightly widen epoxide/cyclopropane 3-ring bonds by +0.02 Å (bent-bond strain).
        if smallest_shared_ring(graph, &[b.a, b.b]) == Some((3, false)) {
            d += 0.02;
        }
        bond_len[b.a][b.b] = d;
        bond_len[b.b][b.a] = d;
        let tol = 0.015;
        bounds.tighten(b.a, b.b, (d - tol).max(0.4), d + tol, 60.0);
    }

    // 1-3 bond-angle bounds via law of cosines (with strained 3/4-ring overrides from cycle basis!).
    for j in 0..n {
        let nbrs = &graph.adjacency[j];
        let zj = graph.atomic_numbers[j];
        let hyb = graph.hybridization[j];
        let j_in_3ring = smallest_shared_ring(graph, &[j]).is_some_and(|(sz, _)| sz == 3);
        let j_in_4ring = smallest_shared_ring(graph, &[j]).is_some_and(|(sz, _)| sz == 4);

        for a_idx in 0..nbrs.len() {
            let i = nbrs[a_idx].0;
            for b_idx in (a_idx + 1)..nbrs.len() {
                let k = nbrs[b_idx].0;
                if topo[i][k] == 1 {
                    // i-j-k is a 3-membered ring: i-k is already a 1-2 bond (exact triangle!).
                    continue;
                }
                let dij = bond_len[i][j];
                let djk = bond_len[j][k];
                let (theta_deg, dtheta_deg, w13): (f64, f64, f64) =
                    if let Some((rsz, is_arom)) = smallest_shared_ring(graph, &[i, j, k]) {
                        match rsz {
                            3 => (60.0, 2.0, 40.0),
                            4 => (88.5, 3.0, 35.0),
                            5 if is_arom => (108.0, 1.5, 35.0),
                            5 if hyb == Hybridization::Sp2 => (111.5, 4.0, 25.0),
                            5 => (104.5, 4.0, 25.0),
                            6 if is_arom => (120.0, 0.8, 40.0),
                            6 if hyb == Hybridization::Sp2 => (122.0, 4.0, 28.0),
                            6 => (109.4712, 2.5, 28.0),
                            _ => (112.0, 5.0, 20.0),
                        }
                    } else if j_in_3ring {
                        // Exo-ring angles on cyclopropane/oxirane widen to ~116.5° to keep bounds consistent.
                        (116.5, 3.5, 22.0)
                    } else if j_in_4ring {
                        (114.0, 3.5, 22.0)
                    } else {
                        match hyb {
                            Hybridization::Sp => (180.0, 1.0, 40.0),
                            Hybridization::Sp2 => (120.0, 2.0, 30.0),
                            Hybridization::Sp3 => {
                                if zj == 8 && graph.formal_charges[j] == 0 && nbrs.len() == 2 {
                                    if graph.atomic_numbers[i] == 1 && graph.atomic_numbers[k] == 1 {
                                        (104.5, 1.5, 30.0)
                                    } else {
                                        (108.5, 2.5, 25.0)
                                    }
                                } else if zj == 16 && graph.formal_charges[j] == 0 && nbrs.len() == 2 {
                                    (96.0, 3.0, 25.0)
                                } else if (zj == 7 || zj == 15) && graph.formal_charges[j] == 0 && nbrs.len() == 3 {
                                    (107.0, 2.0, 28.0)
                                } else {
                                    (109.4712, 1.5, 30.0)
                                }
                            }
                        }
                    };
                let t_lo = (theta_deg - dtheta_deg).max(40.0).to_radians();
                let t_hi = (theta_deg + dtheta_deg).min(180.0).to_radians();
                let d_lo = law_of_cosines(dij, djk, t_lo);
                let d_hi = law_of_cosines(dij, djk, t_hi);
                bounds.tighten(i, k, d_lo, d_hi, w13);
            }
        }
    }

    // 1-4 torsion bounds along every bonded path i - j - k - l (with topo[i][l] == 3).
    for b in &graph.bonds {
        let (j, k) = (b.a, b.b);
        let d_jk = bond_len[j][k];
        if graph.hybridization[j] == Hybridization::Sp || graph.hybridization[k] == Hybridization::Sp {
            continue;
        }
        let is_amide_bond = b.order == BondOrder::Single
            && ((graph.atomic_numbers[j] == 6 && graph.hybridization[j] == Hybridization::Sp2 && graph.atomic_numbers[k] == 7 && graph.hybridization[k] == Hybridization::Sp2)
                || (graph.atomic_numbers[k] == 6 && graph.hybridization[k] == Hybridization::Sp2 && graph.atomic_numbers[j] == 7 && graph.hybridization[j] == Hybridization::Sp2));

        for &(i, _) in &graph.adjacency[j] {
            if i == k {
                continue;
            }
            let d_ij = bond_len[i][j];
            let cos_a = inferred_cos_angle(&bounds, d_ij, d_jk, i, k);
            for &(l, _) in &graph.adjacency[k] {
                if l == j || l == i || topo[i][l] != 3 {
                    continue;
                }
                let d_kl = bond_len[k][l];
                let cos_b = inferred_cos_angle(&bounds, d_jk, d_kl, j, l);
                let d_cis = torsion_distance(d_ij, d_jk, d_kl, cos_a, cos_b, 0.0);
                let d_trans = torsion_distance(d_ij, d_jk, d_kl, cos_a, cos_b, PI);

                // Fixed aromatic 6-ring planar 1-4 (cis around ring).
                if let Some((rsz, true)) = smallest_shared_ring(graph, &[i, j, k, l])
                    && (rsz == 6 || rsz == 5)
                {
                    bounds.tighten(i, l, (d_cis - 0.02).max(1.3), d_cis + 0.02, 25.0);
                    continue;
                }
                // Endocyclic double bond inside a small/medium ring (rsz <= 7, e.g. cyclopentene, cyclohexene):
                // test membership against the SAME ring slice so fused equal-size rings sharing j=k
                // do not assign contradictory cis bounds, and never override explicit double-bond stereo.
                if b.order == BondOrder::Double
                    && double_bond_relation(graph, i, j, k, l).is_none()
                    && let Some((ring, false)) = smallest_shared_ring_slice(graph, &[j, k])
                    && ring.len() <= 7
                {
                    let i_in_ring = ring.contains(&i);
                    let l_in_ring = ring.contains(&l);
                    let target = if i_in_ring == l_in_ring { d_cis } else { d_trans };
                    bounds.tighten(i, l, (target - 0.04).max(1.3), target + 0.04, 24.0);
                    continue;
                }
                // Non-aromatic saturated 6-ring bond (e.g. cyclohexane): encourage puckered chair torsion (~48-64°).
                if b.order == BondOrder::Single
                    && graph.hybridization[j] == Hybridization::Sp3
                    && graph.hybridization[k] == Hybridization::Sp3
                    && let Some((6, false)) = smallest_shared_ring(graph, &[i, j, k, l])
                {
                    let d_puck_lo = torsion_distance(d_ij, d_jk, d_kl, cos_a, cos_b, 48.0_f64.to_radians());
                    let d_puck_hi = torsion_distance(d_ij, d_jk, d_kl, cos_a, cos_b, 64.0_f64.to_radians());
                    let lo = d_puck_lo.min(d_puck_hi);
                    let hi = d_puck_lo.max(d_puck_hi);
                    bounds.tighten(i, l, lo, hi, 22.0);
                    continue;
                }
                // Explicit double-bond cis/trans stereo.
                if let Some(cfg) = double_bond_relation(graph, i, j, k, l) {
                    let target = match cfg {
                        DoubleBondConfig::Cis => d_cis,
                        DoubleBondConfig::Trans => d_trans,
                    };
                    bounds.tighten(i, l, (target - 0.03).max(1.3), target + 0.03, 25.0);
                    continue;
                }
                // Unspecified double bond (e.g. C2H4, H2CO) or aromatic exo-substituent (benzene H-C:C-C):
                if b.order == BondOrder::Double || b.order == BondOrder::Aromatic || is_amide_bond {
                    // For symmetric C2H4 (two identical substituents), lock planar pairing cleanly:
                    // first neighbor of j cis to first neighbor of k.
                    let j_other: Vec<usize> = graph.adjacency[j].iter().map(|&(u, _)| u).filter(|&u| u != k).collect();
                    let k_other: Vec<usize> = graph.adjacency[k].iter().map(|&(u, _)| u).filter(|&u| u != j).collect();
                    if b.order == BondOrder::Aromatic {
                        // One atom in ring and one exo -> trans (180°); both exo on adjacent ring carbons -> cis (0°)!
                        let i_in_ring = smallest_shared_ring(graph, &[i, j, k]).is_some();
                        let l_in_ring = smallest_shared_ring(graph, &[j, k, l]).is_some();
                        let target = if i_in_ring == l_in_ring { d_cis } else { d_trans };
                        bounds.tighten(i, l, (target - 0.03).max(1.3), target + 0.03, 25.0);
                        continue;
                    }
                    if j_other.len() <= 2 && k_other.len() <= 2 && (b.order == BondOrder::Double || is_amide_bond) {
                        let ji = j_other.iter().position(|&u| u == i).unwrap_or(0);
                        let ki = k_other.iter().position(|&u| u == l).unwrap_or(0);
                        let target = if ji == ki { d_cis } else { d_trans };
                        bounds.tighten(i, l, (target - 0.04).max(1.3), target + 0.04, 20.0);
                        continue;
                    }
                }
                // Free rotatable 1-4 bond: [max(d_cis, 1.75), d_trans] (slightly avoids eclipsed clash).
                let lo = d_cis.max(1.75).min(d_trans - 0.02).max(1.45);
                let hi = d_trans + 0.03;
                bounds.tighten(i, l, lo, hi, 8.0);
            }
        }
    }

    // Nonbonded (>= 1-5) lower bounds: L_ij = 0.85 * (r_vdw_i + r_vdw_j).
    for i in 0..n {
        let ri = element_radii(graph.atomic_numbers[i])?.r_vdw_ang;
        for j in (i + 1)..n {
            if topo[i][j] >= 4 {
                let rj = element_radii(graph.atomic_numbers[j])?.r_vdw_ang;
                let lo = 0.85 * (ri + rj);
                bounds.tighten(i, j, lo, max_span, 10.0);
            }
        }
    }

    bounds.smooth_triangle_inequality()?;
    Ok(bounds)
}

/// Signed improper volume `V = (r_1 - r_0) . ((r_2 - r_0) x (r_3 - r_0))` [unit^3].
///
/// Matches OpenSMILES tetrahedral convention when `r_0` is the first ligand (`ligands[0]`):
/// looking from `r_0` toward the center, `r_1 -> r_2 -> r_3` runs:
/// - `Anticlockwise (@)` => **`V < 0`**
/// - `Clockwise (@@)` => **`V > 0`**
#[must_use]
pub fn signed_chiral_volume(r0: [f64; 3], r1: [f64; 3], r2: [f64; 3], r3: [f64; 3]) -> f64 {
    let a = sub3(r1, r0);
    let b = sub3(r2, r0);
    let c = sub3(r3, r0);
    dot3(a, cross3(b, c))
}

/// Embed a SMILES string into a single deterministic 3-D `Estimated` conformer.
///
/// # Errors
/// Propagates `fchem-molgraph` refusals (`FCHEM-IO-SMILES-SYNTAX`, `FCHEM-IO-SMILES-VALENCE`),
/// `FCHEM-IO-SMILES-STEREO-AMBIG` under `strict_stereo`, `FCHEM-RUNG-SOURCE-UNRESOLVED`,
/// or `FCHEM-GEOM-BOUNDS-INCONSISTENT`.
pub fn embed_smiles(smiles: &str, config: EmbedConfig) -> Result<Geometry3d, Geom3dRefusal> {
    let mol = read_smiles(smiles).map_err(|r| Geom3dRefusal {
        code: match r.code.as_str() {
            "FCHEM-IO-SMILES-STEREO-AMBIG" => "FCHEM-IO-SMILES-STEREO-AMBIG",
            "FCHEM-IO-SMILES-VALENCE" => "FCHEM-IO-SMILES-VALENCE",
            "FCHEM-IO-GRAPH-SIZE-CAP" => "FCHEM-IO-GRAPH-SIZE-CAP",
            _ => "FCHEM-IO-SMILES-SYNTAX",
        },
        message: format!("SMILES '{smiles}' refused: {r}"),
        remediation: "Check OpenSMILES syntax, valence, and stereo tags (for bare atomic radicals use Geometry3d::from_explicit).",
    })?;
    let mut cfg = config;
    cfg.max_conformers = 1;
    let mut confs = embed_conformers(&mol, cfg)?;
    let mut best = confs.remove(0);
    best.comment = format!("unit=bohr smiles={smiles} epistemic=Estimated is_qm_minimum=false");
    Ok(best)
}

/// Generate a seeded, deterministic, Kabsch-aligned, RMSD-pruned conformer ensemble (`K = 1..=32`).
///
/// # Errors
/// Refuses invalid `max_conformers == 0 || max_conformers > 32`, ambiguous stereo under
/// `strict_stereo`, unsupported elements, or inconsistent distance bounds.
pub fn embed_conformers(mol: &Molecule, config: EmbedConfig) -> Result<Vec<Geometry3d>, Geom3dRefusal> {
    if config.max_conformers == 0 || config.max_conformers > 32 {
        return Err(Geom3dRefusal {
            code: "FCHEM-GEOM-INVALID-CONFIG",
            message: format!(
                "max_conformers={} must be in 1..=32",
                config.max_conformers
            ),
            remediation: "Choose max_conformers between 1 and 32.",
        });
    }
    if !config.rmsd_threshold_ang.is_finite() || config.rmsd_threshold_ang < 0.0 {
        return Err(Geom3dRefusal {
            code: "FCHEM-GEOM-INVALID-CONFIG",
            message: format!(
                "rmsd_threshold_ang={} must be finite and >= 0.0",
                config.rmsd_threshold_ang
            ),
            remediation: "Provide a finite non-negative heavy-atom RMSD threshold in Angstrom.",
        });
    }
    let graph = expand_molecule(mol, config.strict_stereo)?;
    embed_expanded_conformers(&graph, config)
}

/// Generate deterministic conformers directly from an [`ExpandedGraph`].
///
/// # Errors
/// Returns [`Geom3dRefusal`] if distance bounds are inconsistent or eigendecomposition fails.
pub fn embed_expanded_conformers(
    graph: &ExpandedGraph,
    config: EmbedConfig,
) -> Result<Vec<Geometry3d>, Geom3dRefusal> {
    if config.max_conformers == 0 || config.max_conformers > 32 {
        return Err(Geom3dRefusal {
            code: "FCHEM-GEOM-INVALID-CONFIG",
            message: format!(
                "max_conformers={} must be in 1..=32",
                config.max_conformers
            ),
            remediation: "Choose max_conformers between 1 and 32.",
        });
    }
    if !config.rmsd_threshold_ang.is_finite() || config.rmsd_threshold_ang < 0.0 {
        return Err(Geom3dRefusal {
            code: "FCHEM-GEOM-INVALID-CONFIG",
            message: format!(
                "rmsd_threshold_ang={} must be finite and >= 0.0",
                config.rmsd_threshold_ang
            ),
            remediation: "Provide a finite non-negative heavy-atom RMSD threshold in Angstrom.",
        });
    }
    let n = graph.n_atoms();
    if n == 0 {
        return Err(Geom3dRefusal {
            code: "FCHEM-IO-XYZ-SYNTAX",
            message: "cannot embed empty molecular graph (0 atoms)".to_owned(),
            remediation: "Provide at least one atom.",
        });
    }
    let bounds = build_distance_bounds(graph)?;

    // Trivial 1-atom and 2-atom closed-form embeddings.
    if n == 1 {
        return Ok(vec![make_geom(graph, &[[0.0, 0.0, 0.0]], 0.0, config.seed)]);
    }
    if n == 2 {
        let d = 0.5 * (bounds.get_lower(0, 1) + bounds.get_upper(0, 1));
        return Ok(vec![make_geom(
            graph,
            &[[-0.5 * d, 0.0, 0.0], [0.5 * d, 0.0, 0.0]],
            0.0,
            config.seed,
        )]);
    }

    let planar_centers = collect_planar_quads(graph);
    let linear_triples = collect_linear_triples(graph);
    let total_trials = config.num_trials.max(config.max_conformers);
    let mut candidates: Vec<(f64, u64, Vec<[f64; 3]>)> = Vec::with_capacity(total_trials);

    for t in 0..total_trials {
        let trial_seed = mix64(config.seed.wrapping_add((t as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
        let mut rng = SplitMix64::new(trial_seed);
        let init_ang = sample_and_gram_embed(graph, &bounds, &mut rng)?;
        let (refined_ang, pen) = refine_coordinates(
            graph,
            &bounds,
            &planar_centers,
            &linear_triples,
            &init_ang,
            config.max_lbfgs_iter,
        )?;
        candidates.push((pen, trial_seed, refined_ang));
    }

    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let heavy = graph.heavy_indices();
    let align_idx: Vec<usize> = if heavy.len() >= 2 {
        heavy
    } else {
        (0..n).collect()
    };

    let mut kept: Vec<Geometry3d> = Vec::with_capacity(config.max_conformers);
    let mut kept_ang: Vec<Vec<[f64; 3]>> = Vec::with_capacity(config.max_conformers);
    for (pen, tseed, coords_ang) in candidates {
        if kept.len() >= config.max_conformers {
            break;
        }
        let centered = center_coords(&coords_ang);
        let mut is_dup = false;
        let mut aligned = centered.clone();
        for (ki, prev) in kept_ang.iter().enumerate() {
            let sub_p: Vec<[f64; 3]> = align_idx.iter().map(|&i| centered[i]).collect();
            let sub_q: Vec<[f64; 3]> = align_idx.iter().map(|&i| prev[i]).collect();
            let fit = kabsch_align_subset(&sub_p, &sub_q)?;
            if ki == 0 {
                aligned = centered
                    .iter()
                    .map(|&pt| add3(mat3_vec(fit.rot, sub3(pt, fit.cp)), fit.cq))
                    .collect();
            }
            if fit.rmsd < config.rmsd_threshold_ang {
                is_dup = true;
                break;
            }
        }
        if !is_dup {
            kept_ang.push(aligned.clone());
            kept.push(make_geom(graph, &aligned, pen, tseed));
        }
    }
    Ok(kept)
}

/// Compute proper-rotation (`SO(3)`, `det(R) = +1`) Kabsch RMSD between two equal-length
/// 3-D point sets `p` and `q`, returning `(rmsd, aligned_p)`.
///
/// Exact rigid translations and proper rotations give `rmsd < 1e-12`. Reflections are
/// **not** collapsed (`det(R) = +1` strictly preserves chirality!).
///
/// # Errors
/// Returns `FCHEM-GEOM-KABSCH` if `p.len() != q.len()`, empty, or non-finite.
pub fn kabsch_rmsd(p: &[[f64; 3]], q: &[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), Geom3dRefusal> {
    if p.len() != q.len() || p.is_empty() {
        return Err(Geom3dRefusal {
            code: "FCHEM-GEOM-KABSCH",
            message: format!("Kabsch alignment requires equal non-empty point sets ({} vs {})", p.len(), q.len()),
            remediation: "Pass matched atomic coordinates of identical length.",
        });
    }
    let fit = kabsch_align_subset(p, q)?;
    let aligned = p
        .iter()
        .map(|&pt| add3(mat3_vec(fit.rot, sub3(pt, fit.cp)), fit.cq))
        .collect();
    Ok((fit.rmsd, aligned))
}

struct KabschFit {
    rmsd: f64,
    rot: [[f64; 3]; 3],
    cp: [f64; 3],
    cq: [f64; 3],
}

fn kabsch_align_subset(p: &[[f64; 3]], q: &[[f64; 3]]) -> Result<KabschFit, Geom3dRefusal> {
    let n = p.len();
    for (&a, &b) in p.iter().zip(q.iter()) {
        if a.iter().chain(b.iter()).any(|v| !v.is_finite()) {
            return Err(Geom3dRefusal {
                code: "FCHEM-GEOM-KABSCH",
                message: "non-finite coordinate in Kabsch alignment".to_owned(),
                remediation: "Remove NaN/Inf coordinates before alignment.",
            });
        }
    }
    let cp = centroid(p);
    let cq = centroid(q);
    // Covariance H = P_c^T Q_c (3 x 3).
    let mut h = vec![vec![0.0_f64; 3]; 3];
    for i in 0..n {
        let pc = sub3(p[i], cp);
        let qc = sub3(q[i], cq);
        for r in 0..3 {
            for c in 0..3 {
                h[r][c] += pc[r] * qc[c];
            }
        }
    }
    let res = svd(&h, DecompOptions::default()).map_err(|e| Geom3dRefusal {
        code: "FCHEM-GEOM-KABSCH",
        message: format!("fsci_linalg::svd failed: {e:?}"),
        remediation: "Verify input coordinates are finite and well-scaled.",
    })?;
    // R = V * diag(1, 1, sign(det(V * U^T))) * U^T minimizes sum ||R p_i - q_i||^2.
    let mut v = [[0.0_f64; 3]; 3];
    let mut ut = [[0.0_f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            v[r][c] = res.vt[c][r];
            ut[r][c] = res.u[c][r];
        }
    }
    let raw_r = mat3_mul(v, ut);
    if det3(raw_r) < 0.0 {
        // Flip the singular vector corresponding to the smallest singular value (Kabsch / Umeyama).
        let min_col = res
            .s
            .iter()
            .take(3)
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .map_or(2, |(idx, _)| idx);
        for row in &mut v {
            row[min_col] = -row[min_col];
        }
    }
    let rot = mat3_mul(v, ut);
    let mut sq = 0.0_f64;
    for i in 0..n {
        let diff = sub3(mat3_vec(rot, sub3(p[i], cp)), sub3(q[i], cq));
        sq += dot3(diff, diff);
    }
    Ok(KabschFit {
        rmsd: (sq / n as f64).max(0.0).sqrt(),
        rot,
        cp,
        cq,
    })
}

/// Format a [`Geometry3d`] as strict XYZ text with explicit `unit=angstrom` or `unit=bohr` header.
#[must_use]
pub fn write_xyz(geom: &Geometry3d, unit: LengthUnit) -> String {
    let scale = match unit {
        LengthUnit::Bohr => 1.0,
        LengthUnit::Angstrom => BOHR_TO_ANGSTROM,
    };
    let mut out = String::new();
    out.push_str(&format!("{}\n", geom.atomic_numbers.len()));
    out.push_str(&format!(
        "unit={} charge={} spin_2s={} epistemic=Estimated is_qm_minimum={}\n",
        unit.as_str(),
        geom.charge,
        geom.spin_2s,
        geom.is_qm_minimum
    ));
    for (sym, c) in geom.symbols.iter().zip(geom.coords_bohr.iter()) {
        out.push_str(&format!(
            "{sym:<2} {:19.12} {:19.12} {:19.12}\n",
            c[0] * scale,
            c[1] * scale,
            c[2] * scale
        ));
    }
    out
}

/// Format a [`Geometry3d`] as strict extXYZ text (`Properties=species:S:1:pos:R:3 unit=...`).
#[must_use]
pub fn write_extxyz(geom: &Geometry3d, unit: LengthUnit) -> String {
    let scale = match unit {
        LengthUnit::Bohr => 1.0,
        LengthUnit::Angstrom => BOHR_TO_ANGSTROM,
    };
    let mut out = String::new();
    out.push_str(&format!("{}\n", geom.atomic_numbers.len()));
    out.push_str(&format!(
        "Properties=species:S:1:pos:R:3 unit={} charge={} spin_2s={} epistemic=Estimated provenance=\"{}\" is_qm_minimum={}\n",
        unit.as_str(),
        geom.charge,
        geom.spin_2s,
        geom.provenance,
        geom.is_qm_minimum
    ));
    for (sym, c) in geom.symbols.iter().zip(geom.coords_bohr.iter()) {
        out.push_str(&format!(
            "{sym:<2} {:19.12} {:19.12} {:19.12}\n",
            c[0] * scale,
            c[1] * scale,
            c[2] * scale
        ));
    }
    out
}

/// Parse strict XYZ or extXYZ text into a [`Geometry3d`] stored canonically in Bohr (`a_0`).
///
/// Requires an explicit length unit (`unit=angstrom` or `unit=bohr` in the comment line,
/// or provided via `unit_override`). Missing or conflicting units refuse fail-closed with
/// **`FCHEM-IO-XYZ-UNIT-AMBIG`**.
///
/// # Errors
/// - `FCHEM-IO-XYZ-UNIT-AMBIG` if neither comment header nor `unit_override` declares a unit,
///   or if they disagree.
/// - `FCHEM-IO-XYZ-SYNTAX` if atom counts, lines, or coordinates are malformed.
/// - `FCHEM-RUNG-SOURCE-UNRESOLVED` if an element is unknown or outside `H..Ar`.
pub fn read_xyz(text: &str, unit_override: Option<LengthUnit>) -> Result<Geometry3d, Geom3dRefusal> {
    let mut lines = text.lines();
    let count_line = lines.next().ok_or_else(|| Geom3dRefusal {
        code: "FCHEM-IO-XYZ-SYNTAX",
        message: "empty XYZ input".to_owned(),
        remediation: "Provide atom count on line 1, unit-bearing comment on line 2, then atom lines.",
    })?;
    let n_atoms: usize = count_line.trim().parse().map_err(|_| Geom3dRefusal {
        code: "FCHEM-IO-XYZ-SYNTAX",
        message: format!("invalid XYZ atom count header '{count_line}'"),
        remediation: "Line 1 must be a positive integer atom count.",
    })?;
    if n_atoms == 0 || n_atoms > MAX_XYZ_ATOMS {
        return Err(Geom3dRefusal {
            code: "FCHEM-IO-XYZ-SYNTAX",
            message: format!("XYZ atom count {n_atoms} must be in 1..={MAX_XYZ_ATOMS}"),
            remediation: "Provide a valid positive atom count within MAX_XYZ_ATOMS.",
        });
    }
    let comment = lines.next().ok_or_else(|| Geom3dRefusal {
        code: "FCHEM-IO-XYZ-UNIT-AMBIG",
        message: "XYZ input missing comment/unit line 2".to_owned(),
        remediation: "Declare 'unit=angstrom' or 'unit=bohr' on line 2 (or pass explicit unit flag).",
    })?;

    let header = parse_xyz_comment(comment)?;
    let (header_unit, charge_opt, spin_opt) = (header.unit, header.charge, header.spin_2s);
    let unit = match (header_unit, unit_override) {
        (Some(hu), Some(ou)) if hu != ou => {
            return Err(Geom3dRefusal {
                code: "FCHEM-IO-XYZ-UNIT-AMBIG",
                message: format!(
                    "conflicting XYZ length units: header declares '{}' but override declares '{}'",
                    hu.as_str(),
                    ou.as_str()
                ),
                remediation: "Align the XYZ comment 'unit=' declaration with the CLI/API unit flag.",
            });
        }
        (Some(hu), _) => hu,
        (None, Some(ou)) => ou,
        (None, None) => {
            return Err(Geom3dRefusal {
                code: "FCHEM-IO-XYZ-UNIT-AMBIG",
                message: format!(
                    "XYZ/extXYZ header '{comment}' does not declare an explicit length unit (angstrom or bohr)"
                ),
                remediation: "Add 'unit=angstrom' or 'unit=bohr' to the XYZ comment line, or pass explicit unit flag.",
            });
        }
    };

    let mut atoms = Vec::with_capacity(n_atoms.min(1024));
    for row in 0..n_atoms {
        let line = lines.next().ok_or_else(|| Geom3dRefusal {
            code: "FCHEM-IO-XYZ-SYNTAX",
            message: format!("XYZ ended early at atom {row} of {n_atoms}"),
            remediation: "Ensure atom line count matches line 1.",
        })?;
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 4 {
            return Err(Geom3dRefusal {
                code: "FCHEM-IO-XYZ-SYNTAX",
                message: format!("XYZ atom line {} expected '<sym> x y z', got '{line}'", row + 3),
                remediation: "Provide element symbol followed by 3 finite coordinates.",
            });
        }
        let elem = Element::parse(parts[0]).map_err(|_| Geom3dRefusal {
            code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
            message: format!("unknown element symbol '{}' on line {}", parts[0], row + 3),
            remediation: "Use valid IUPAC symbols in H..Ar (Z=1..=18).",
        })?;
        let x: f64 = parts[1].parse().map_err(|_| bad_coord(row + 3, parts[1]))?;
        let y: f64 = parts[2].parse().map_err(|_| bad_coord(row + 3, parts[2]))?;
        let z: f64 = parts[3].parse().map_err(|_| bad_coord(row + 3, parts[3]))?;
        atoms.push((elem.atomic_number(), [x, y, z]));
    }
    let charge = charge_opt.unwrap_or(0);
    let total_z: i32 = atoms.iter().map(|(z, _)| i32::from(*z)).sum();
    let spin_2s = spin_opt.unwrap_or(((total_z - charge).max(0) as u32) % 2);
    Geometry3d::from_explicit(&atoms, unit, charge, spin_2s, comment.trim().to_owned())
}

fn bad_coord(line_no: usize, tok: &str) -> Geom3dRefusal {
    Geom3dRefusal {
        code: "FCHEM-IO-XYZ-SYNTAX",
        message: format!("invalid float coordinate '{tok}' on XYZ line {line_no}"),
        remediation: "Supply finite decimal or scientific coordinates.",
    }
}

struct XyzHeaderMeta {
    unit: Option<LengthUnit>,
    charge: Option<i32>,
    spin_2s: Option<u32>,
}

fn parse_xyz_comment(comment: &str) -> Result<XyzHeaderMeta, Geom3dRefusal> {
    let mut unit: Option<LengthUnit> = None;
    let mut charge: Option<i32> = None;
    let mut spin_2s: Option<u32> = None;
    for tok in split_extxyz_tokens(comment) {
        if let Some((raw_k, raw_v)) = tok.split_once('=') {
            let k = raw_k.trim().to_ascii_lowercase();
            let v = raw_v.trim().trim_matches('"').trim_matches('\'');
            match k.as_str() {
                "unit" | "units" | "length_unit" | "pos_unit" => {
                    let parsed = LengthUnit::parse(v).ok_or_else(|| Geom3dRefusal {
                        code: "FCHEM-IO-XYZ-UNIT-AMBIG",
                        message: format!("unrecognized XYZ length unit '{v}' (expected 'angstrom' or 'bohr')"),
                        remediation: "Set 'unit=angstrom' or 'unit=bohr' in the XYZ comment line.",
                    })?;
                    if let Some(prev) = unit
                        && prev != parsed
                    {
                        return Err(Geom3dRefusal {
                            code: "FCHEM-IO-XYZ-UNIT-AMBIG",
                            message: "multiple conflicting length unit tags in XYZ comment".to_owned(),
                            remediation: "Specify exactly one 'unit=angstrom' or 'unit=bohr' tag.",
                        });
                    }
                    unit = Some(parsed);
                }
                "charge" => {
                    let parsed = v.parse::<i32>().map_err(|_| Geom3dRefusal {
                        code: "FCHEM-IO-XYZ-SYNTAX",
                        message: format!("invalid XYZ header charge='{v}' (expected integer)"),
                        remediation: "Supply an integer total molecular charge, e.g. charge=0 or charge=-1.",
                    })?;
                    if let Some(prev) = charge
                        && prev != parsed
                    {
                        return Err(Geom3dRefusal {
                            code: "FCHEM-IO-XYZ-SYNTAX",
                            message: format!("conflicting XYZ charge tags: {prev} vs {parsed}"),
                            remediation: "Specify exactly one charge=<int> tag in the XYZ header.",
                        });
                    }
                    charge = Some(parsed);
                }
                "spin_2s" | "spin" => {
                    let parsed = v.parse::<u32>().map_err(|_| Geom3dRefusal {
                        code: "FCHEM-IO-XYZ-SYNTAX",
                        message: format!("invalid XYZ header {k}='{v}' (expected non-negative integer 2S)"),
                        remediation: "Supply spin_2s=<u32> (number of unpaired electrons 2S).",
                    })?;
                    if let Some(prev) = spin_2s
                        && prev != parsed
                    {
                        return Err(Geom3dRefusal {
                            code: "FCHEM-IO-XYZ-SYNTAX",
                            message: format!("conflicting XYZ spin tags: spin_2s={prev} vs {parsed}"),
                            remediation: "Ensure spin_2s and multiplicity tags agree (multiplicity = spin_2s + 1).",
                        });
                    }
                    spin_2s = Some(parsed);
                }
                "multiplicity" | "mult" => {
                    let m = v.parse::<u32>().map_err(|_| Geom3dRefusal {
                        code: "FCHEM-IO-XYZ-SYNTAX",
                        message: format!("invalid XYZ header {k}='{v}' (expected integer >= 1)"),
                        remediation: "Supply spin multiplicity 2S + 1 >= 1.",
                    })?;
                    if m == 0 {
                        return Err(Geom3dRefusal {
                            code: "FCHEM-IO-XYZ-SYNTAX",
                            message: "XYZ header spin multiplicity must be >= 1".to_owned(),
                            remediation: "Set multiplicity = 2S + 1 (1=singlet, 2=doublet, 3=triplet).",
                        });
                    }
                    let parsed = m - 1;
                    if let Some(prev) = spin_2s
                        && prev != parsed
                    {
                        return Err(Geom3dRefusal {
                            code: "FCHEM-IO-XYZ-SYNTAX",
                            message: format!(
                                "conflicting XYZ spin tags: spin_2s={prev} vs multiplicity={m} (2S={parsed})"
                            ),
                            remediation: "Ensure spin_2s and multiplicity tags agree (multiplicity = spin_2s + 1).",
                        });
                    }
                    spin_2s = Some(parsed);
                }
                _ => {}
            }
        }
    }
    Ok(XyzHeaderMeta {
        unit,
        charge,
        spin_2s,
    })
}

fn split_extxyz_tokens(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        let mut in_quotes = false;
        while i < bytes.len() {
            if bytes[i] == b'"' {
                in_quotes = !in_quotes;
            } else if bytes[i].is_ascii_whitespace() && !in_quotes {
                break;
            }
            i += 1;
        }
        out.push(&s[start..i]);
    }
    out
}

// ============================================================================
// Internal distance-geometry helpers
// ============================================================================

fn smallest_shared_ring_slice<'a>(
    graph: &'a ExpandedGraph,
    verts: &[usize],
) -> Option<(&'a [usize], bool)> {
    let mut best: Option<(&'a [usize], bool)> = None;
    for (ring, &is_arom) in graph.rings.iter().zip(graph.ring_is_aromatic.iter()) {
        if verts.iter().all(|v| ring.contains(v))
            && best.is_none_or(|(br, _)| ring.len() < br.len())
        {
            best = Some((ring.as_slice(), is_arom));
        }
    }
    best
}

fn smallest_shared_ring(graph: &ExpandedGraph, verts: &[usize]) -> Option<(usize, bool)> {
    smallest_shared_ring_slice(graph, verts).map(|(r, a)| (r.len(), a))
}

fn law_of_cosines(a: f64, b: f64, theta_rad: f64) -> f64 {
    (a * a + b * b - 2.0 * a * b * theta_rad.cos()).max(0.0).sqrt()
}

fn inferred_cos_angle(bounds: &DistanceBounds, dij: f64, djk: f64, i: usize, k: usize) -> f64 {
    let dik = 0.5 * (bounds.get_lower(i, k) + bounds.get_upper(i, k));
    let denom = 2.0 * dij * djk;
    if denom <= 1e-12 {
        return 0.0;
    }
    ((dij * dij + djk * djk - dik * dik) / denom).clamp(-1.0, 1.0)
}

/// 1-4 distance for chain `i - j - k - l` given bond lengths, cosines of internal angles
/// `cos(i-j-k)` and `cos(j-k-l)`, and dihedral angle `phi` (`0 = cis`, `pi = trans`).
fn torsion_distance(d1: f64, d2: f64, d3: f64, cos_a: f64, cos_b: f64, phi: f64) -> f64 {
    let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
    let sin_b = (1.0 - cos_b * cos_b).max(0.0).sqrt();
    // Place j at (0,0,0), k at (d2,0,0), i at (d1*cos_a, d1*sin_a, 0),
    // l at (d2 - d3*cos_b, d3*sin_b*cos(phi), d3*sin_b*sin(phi)).
    let dx = (d2 - d3 * cos_b) - d1 * cos_a;
    let dy = d3 * sin_b * phi.cos() - d1 * sin_a;
    let dz = d3 * sin_b * phi.sin();
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn double_bond_relation(
    graph: &ExpandedGraph,
    i: usize,
    j: usize,
    k: usize,
    l: usize,
) -> Option<DoubleBondConfig> {
    for ds in &graph.double_bond_stereos {
        let (r_j, r_k) = if ds.begin == j && ds.end == k {
            (ds.begin_ref, ds.end_ref)
        } else if ds.begin == k && ds.end == j {
            (ds.end_ref, ds.begin_ref)
        } else {
            continue;
        };
        let mut cfg = ds.config;
        if i != r_j {
            cfg = cfg.flipped();
        }
        if l != r_k {
            cfg = cfg.flipped();
        }
        return Some(cfg);
    }
    None
}

fn collect_linear_triples(graph: &ExpandedGraph) -> Vec<[usize; 3]> {
    let mut triples = Vec::new();
    for (c, nbrs) in graph.adjacency.iter().enumerate() {
        if graph.hybridization[c] == Hybridization::Sp && nbrs.len() == 2 {
            triples.push([nbrs[0].0, c, nbrs[1].0]);
        }
    }
    triples
}

fn collect_planar_quads(graph: &ExpandedGraph) -> Vec<[usize; 4]> {
    let mut quads = Vec::new();
    // Every sp2 atom with 3 neighbors must lie in the plane of its 3 neighbors.
    for (c, nbrs) in graph.adjacency.iter().enumerate() {
        if graph.hybridization[c] == Hybridization::Sp2 && nbrs.len() == 3 {
            quads.push([c, nbrs[0].0, nbrs[1].0, nbrs[2].0]);
        }
    }
    // Every aromatic ring: all consecutive 4-atom windows must be coplanar.
    for (ring, &is_arom) in graph.rings.iter().zip(graph.ring_is_aromatic.iter()) {
        if is_arom && ring.len() >= 4 {
            let m = ring.len();
            for s in 0..m {
                quads.push([ring[s], ring[(s + 1) % m], ring[(s + 2) % m], ring[(s + 3) % m]]);
            }
        }
    }
    // Every double-bond pair (j, k) where both have sp2 geometry: keep substituents coplanar.
    for b in &graph.bonds {
        if b.order == BondOrder::Double
            && graph.hybridization[b.a] == Hybridization::Sp2
            && graph.hybridization[b.b] == Hybridization::Sp2
        {
            for &(i, _) in &graph.adjacency[b.a] {
                if i == b.b {
                    continue;
                }
                for &(l, _) in &graph.adjacency[b.b] {
                    if l == b.a || l == i {
                        continue;
                    }
                    quads.push([b.a, b.b, i, l]);
                }
            }
        }
    }
    quads
}

fn sample_and_gram_embed(
    graph: &ExpandedGraph,
    bounds: &DistanceBounds,
    rng: &mut SplitMix64,
) -> Result<Vec<[f64; 3]>, Geom3dRefusal> {
    let n = bounds.n;
    // Sample seeded distances d_ij in [L_ij, U_ij], symmetrized.
    let mut d2 = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in (i + 1)..n {
            let lo = bounds.get_lower(i, j);
            let hi = bounds.get_upper(i, j);
            let u = rng.next_f64();
            let d = lo + u * (hi - lo);
            d2[i][j] = d * d;
            d2[j][i] = d * d;
        }
    }
    // Doubly-centered centroid Gram matrix: G_ij = -0.5 * (d_ij^2 - row_i - col_j + all).
    let inv_n = 1.0 / (n as f64);
    let mut row_mean = vec![0.0_f64; n];
    let mut grand = 0.0_f64;
    for i in 0..n {
        let s: f64 = d2[i].iter().sum();
        row_mean[i] = s * inv_n;
        grand += s;
    }
    grand *= inv_n * inv_n;

    let mut gram = vec![vec![0.0_f64; n]; n];
    for i in 0..n {
        for j in i..n {
            let val = -0.5 * (d2[i][j] - row_mean[i] - row_mean[j] + grand);
            gram[i][j] = val;
            gram[j][i] = val;
        }
    }

    let eig = eigh(&gram, DecompOptions::default()).map_err(|e| Geom3dRefusal {
        code: "FCHEM-GEOM-EIGH",
        message: format!("fsci_linalg::eigh failed on centroid Gram matrix: {e:?}"),
        remediation: "Inspect distance bounds for degeneracy.",
    })?;

    // Eigenvalues from eigh are ascending; pick top 3.
    let mut coords = vec![[0.0_f64; 3]; n];
    for (i, row) in coords.iter_mut().enumerate() {
        for (axis, slot) in row.iter_mut().enumerate().take(n.min(3)) {
            let col = n - 1 - axis;
            let lam = eig.eigenvalues[col].max(0.0).sqrt();
            *slot = lam * eig.eigenvectors[i][col];
        }
    }

    // Break accidental flat degeneracy on non-planar molecules (small seeded jitter).
    let needs_3d = graph.hybridization.contains(&Hybridization::Sp3) || !graph.tetrahedrals.is_empty();
    if needs_3d {
        for c in &mut coords {
            c[0] += 0.08 * (rng.next_f64() - 0.5);
            c[1] += 0.08 * (rng.next_f64() - 0.5);
            c[2] += 0.12 * (rng.next_f64() - 0.5);
        }
    } else if graph.hybridization.contains(&Hybridization::Sp2) {
        for c in &mut coords {
            c[0] += 0.03 * (rng.next_f64() - 0.5);
            c[1] += 0.03 * (rng.next_f64() - 0.5);
        }
    }

    // Seed slight alternating chair pucker on non-aromatic 6-membered rings so L-BFGS avoids flat saddle.
    for (ring, &is_arom) in graph.rings.iter().zip(graph.ring_is_aromatic.iter()) {
        if !is_arom && ring.len() == 6 {
            for (k, &atom_idx) in ring.iter().enumerate() {
                let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
                coords[atom_idx][2] += 0.28 * sign;
            }
        }
    }

    // If chiral centers exist and majority have opposite sign, reflect z -> -z into the right enantiomer basin.
    if !graph.tetrahedrals.is_empty() {
        let mut wrong = 0usize;
        let mut right = 0usize;
        for ts in &graph.tetrahedrals {
            let v = signed_chiral_volume(
                coords[ts.ligands[0]],
                coords[ts.ligands[1]],
                coords[ts.ligands[2]],
                coords[ts.ligands[3]],
            );
            let want_sign = match ts.chirality {
                Chirality::Anticlockwise => -1.0,
                Chirality::Clockwise => 1.0,
            };
            if v * want_sign < 0.0 {
                wrong += 1;
            } else {
                right += 1;
            }
        }
        if wrong > right {
            for c in &mut coords {
                c[2] = -c[2];
            }
        }
    }
    Ok(coords)
}

fn target_chiral_volume_min(bounds: &DistanceBounds, ts: &ExplicitTetrahedral) -> f64 {
    // Ideal regular-tetrahedron volume scaled by mean bond length cubed:
    // V_reg = (8 / (3 sqrt(3))) * r^3 ~ 1.5396 * r^3 (for r=1.4 Å, V ~ 4.2 Å^3; with one H at 1.09 Å, ~ 2.4 Å^3).
    let mut sum_r = 0.0;
    for &lig in &ts.ligands {
        sum_r += 0.5 * (bounds.get_lower(ts.center, lig) + bounds.get_upper(ts.center, lig));
    }
    let r_avg = sum_r * 0.25;
    0.75 * r_avg * r_avg * r_avg
}

fn refine_coordinates(
    graph: &ExpandedGraph,
    bounds: &DistanceBounds,
    planar_quads: &[[usize; 4]],
    linear_triples: &[[usize; 3]],
    init_ang: &[[f64; 3]],
    max_iter: usize,
) -> Result<(Vec<[f64; 3]>, f64), Geom3dRefusal> {
    let n = bounds.n;
    let x0: Vec<f64> = init_ang.iter().flat_map(|c| c.iter().copied()).collect();
    let chiral_targets: Vec<(ExplicitTetrahedral, f64, f64)> = graph
        .tetrahedrals
        .iter()
        .map(|&ts| {
            let sign = match ts.chirality {
                Chirality::Anticlockwise => -1.0,
                Chirality::Clockwise => 1.0,
            };
            (ts, sign, target_chiral_volume_min(bounds, &ts))
        })
        .collect();

    let objective = |x: &[f64]| -> f64 {
        let mut pen = 0.0_f64;
        // 1. Pairwise distance bounds violations (smooth squared in d^2).
        for i in 0..n {
            let ix = x[3 * i];
            let iy = x[3 * i + 1];
            let iz = x[3 * i + 2];
            for j in (i + 1)..n {
                let dx = ix - x[3 * j];
                let dy = iy - x[3 * j + 1];
                let dz = iz - x[3 * j + 2];
                let d2 = dx * dx + dy * dy + dz * dz;
                let idx = i * n + j;
                let lo = bounds.lower[idx];
                let hi = bounds.upper[idx];
                let w = bounds.weight[idx];
                let lo2 = lo * lo;
                let hi2 = hi * hi;
                if d2 < lo2 {
                    let diff = lo2 - d2;
                    pen += w * (diff * diff) / (lo2 + 0.05);
                } else if d2 > hi2 {
                    let diff = d2 - hi2;
                    pen += w * (diff * diff) / (hi2 + 0.05);
                }
            }
        }
        // 2. Signed improper chiral-volume penalty.
        for &(ts, sign, v_min) in &chiral_targets {
            let r0 = [x[3 * ts.ligands[0]], x[3 * ts.ligands[0] + 1], x[3 * ts.ligands[0] + 2]];
            let r1 = [x[3 * ts.ligands[1]], x[3 * ts.ligands[1] + 1], x[3 * ts.ligands[1] + 2]];
            let r2 = [x[3 * ts.ligands[2]], x[3 * ts.ligands[2] + 1], x[3 * ts.ligands[2] + 2]];
            let r3 = [x[3 * ts.ligands[3]], x[3 * ts.ligands[3] + 1], x[3 * ts.ligands[3] + 2]];
            let sv = sign * signed_chiral_volume(r0, r1, r2, r3);
            if sv < v_min {
                let d = v_min - sv;
                pen += 45.0 * d * d;
            }
        }
        // 3. Planar ring & sp2 out-of-plane volume penalty.
        for &q in planar_quads {
            let r0 = [x[3 * q[0]], x[3 * q[0] + 1], x[3 * q[0] + 2]];
            let r1 = [x[3 * q[1]], x[3 * q[1] + 1], x[3 * q[1] + 2]];
            let r2 = [x[3 * q[2]], x[3 * q[2] + 1], x[3 * q[2] + 2]];
            let r3 = [x[3 * q[3]], x[3 * q[3] + 1], x[3 * q[3] + 2]];
            let v = signed_chiral_volume(r0, r1, r2, r3);
            pen += 35.0 * v * v;
        }
        // 4. Linear sp-center collinearity penalty: ||(r_i - r_j) x (r_k - r_j)||^2
        //    (avoids ~8° quadratic slack of 1-3 distance bounds near theta = 180°).
        for &t in linear_triples {
            let ri = [x[3 * t[0]], x[3 * t[0] + 1], x[3 * t[0] + 2]];
            let rj = [x[3 * t[1]], x[3 * t[1] + 1], x[3 * t[1] + 2]];
            let rk = [x[3 * t[2]], x[3 * t[2] + 1], x[3 * t[2] + 2]];
            let cx = cross3(sub3(ri, rj), sub3(rk, rj));
            pen += 25.0 * dot3(cx, cx);
        }
        pen
    };

    let opts = MinimizeOptions {
        method: Some(OptimizeMethod::LBfgsB),
        tol: Some(1e-8),
        maxiter: Some(max_iter),
        maxfev: Some(max_iter * (3 * n + 8)),
        method_options: MinimizeMethodOptions {
            ftol: Some(1e-12),
            gtol: Some(1e-7),
            maxcor: Some(12),
            ..MinimizeMethodOptions::default()
        },
        ..MinimizeOptions::default()
    };

    let res = lbfgsb(&objective, &x0, opts, None).map_err(|e| Geom3dRefusal {
        code: "FCHEM-GEOM-OPT",
        message: format!("fsci_opt::lbfgsb failed: {e:?}"),
        remediation: "Increase num_trials or verify distance bounds.",
    })?;
    let fun_val = res.fun.unwrap_or_else(|| objective(&res.x));
    if res.x.iter().any(|v| !v.is_finite()) || !fun_val.is_finite() {
        return Err(Geom3dRefusal {
            code: "FCHEM-GEOM-OPT",
            message: "L-BFGS-B returned non-finite coordinates".to_owned(),
            remediation: "Verify distance bounds are finite and consistent.",
        });
    }
    let (chunks, _) = res.x.as_chunks::<3>();
    let coords: Vec<[f64; 3]> = chunks.to_vec();
    Ok((center_coords(&coords), fun_val))
}

fn make_geom(graph: &ExpandedGraph, coords_ang: &[[f64; 3]], penalty: f64, seed: u64) -> Geometry3d {
    let coords_bohr = coords_ang
        .iter()
        .map(|c| [c[0] * ANGSTROM_TO_BOHR, c[1] * ANGSTROM_TO_BOHR, c[2] * ANGSTROM_TO_BOHR])
        .collect();
    Geometry3d {
        atomic_numbers: graph.atomic_numbers.clone(),
        symbols: graph.symbols.clone(),
        coords_bohr,
        charge: graph.total_charge,
        spin_2s: graph.default_spin_2s,
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        is_qm_minimum: false,
        penalty,
        seed,
        comment: "unit=bohr epistemic=Estimated is_qm_minimum=false".to_owned(),
    }
}

fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    norm3(sub3(a, b))
}

fn centroid(pts: &[[f64; 3]]) -> [f64; 3] {
    let inv = 1.0 / (pts.len() as f64);
    let mut s = [0.0_f64; 3];
    for p in pts {
        s[0] += p[0];
        s[1] += p[1];
        s[2] += p[2];
    }
    [s[0] * inv, s[1] * inv, s[2] * inv]
}

fn center_coords(pts: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let c = centroid(pts);
    pts.iter().map(|&p| sub3(p, c)).collect()
}

fn mat3_vec(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

fn det3(m: [[f64; 3]; 3]) -> f64 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

#[derive(Clone, Copy)]
struct SplitMix64(u64);

impl SplitMix64 {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.0)
    }

    /// Deterministic uniform `f64` in `[0.0, 1.0)`.
    fn next_f64(&mut self) -> f64 {
        ((self.next_u64() >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    }
}

const fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
