//! Licence-clean MolSSI Basis Set Exchange (BSE, `BSD-3-Clause`) Gaussian basis-set
//! registry for `r004-abinitio` (`FW-54.03`, `ADR-125`).
//!
//! Embeds five provenance-pinned BSE JSON v0.1 basis sets covering all 18 elements
//! `H..Ar` (`Z = 1..=18`):
//! - `STO-3G` (minimal, default `cart`)
//! - `3-21G` (split-valence, default `cart`)
//! - `6-31G*` (polarized split-valence, default `cart` `6d`)
//! - `6-31+G*` (diffuse `sp` on `Li..Ar` + polarized, default `cart` `6d` — essential for anions `F-`, `Cl-`)
//! - `def2-SVP` (Karlsruhe split-valence polarized, default `sph` `5d`)
//!
//! Every embedded JSON file is verified at load time against its pinned `fs_blake3`
//! digest (`data/basis/MANIFEST.toml`). Pople shared-exponent `SP` shells are split
//! cleanly into independent `S (l=0)` and `P (l=1)` contracted shells, and every
//! primitive and contracted shell is re-normalized so every normalized Cartesian basis
//! function satisfies `<chi_mu | chi_mu> == 1.0` to `< 1e-15`.
//!
//! Attribution: Pritchard et al., *J. Chem. Inf. Model.* 2019, 59(11), 4814–4820
//! (`https://www.basissetexchange.org/`), licence `BSD-3-Clause` (`data/basis/LICENSE.BSE.txt`).

use core::f64::consts::PI;
use core::fmt;
use std::collections::BTreeMap;

use crate::AngularConvention;

/// Maximum atomic number embedded in the H–Ar basis registry (`Ar`, `Z = 18`).
pub const MAX_SUPPORTED_Z: u8 = 18;

/// Verbatim licence SPDX identifier for MolSSI Basis Set Exchange data.
pub const BSE_LICENSE_SPDX: &str = "BSD-3-Clause";

/// Source URL recorded on every loaded basis set.
pub const BSE_SOURCE_URL: &str = "https://www.basissetexchange.org/";

/// Citation string for the Basis Set Exchange database.
pub const BSE_CITATION: &str =
    "Pritchard et al., J. Chem. Inf. Model. 2019, 59(11), 4814-4820 (DOI: 10.1021/acs.jcim.9b00725)";

const RAW_STO_3G: &str = include_str!("../data/basis/sto-3g.json");
const RAW_3_21G: &str = include_str!("../data/basis/3-21g.json");
const RAW_6_31GS: &str = include_str!("../data/basis/6-31gs.json");
const RAW_6_31PGS: &str = include_str!("../data/basis/6-31pgs.json");
const RAW_DEF2_SVP: &str = include_str!("../data/basis/def2-svp.json");

/// Supported built-in Gaussian basis sets (`H..Ar`, `Z = 1..=18`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BasisName {
    Sto3g,
    Pople321g,
    Pople631gStar,
    Pople631PlusGStar,
    Def2Svp,
}

impl BasisName {
    /// All five embedded basis sets in canonical order.
    pub const ALL: [Self; 5] = [
        Self::Sto3g,
        Self::Pople321g,
        Self::Pople631gStar,
        Self::Pople631PlusGStar,
        Self::Def2Svp,
    ];

    /// Lowercase canonical identifier.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Sto3g => "sto-3g",
            Self::Pople321g => "3-21g",
            Self::Pople631gStar => "6-31g*",
            Self::Pople631PlusGStar => "6-31+g*",
            Self::Def2Svp => "def2-svp",
        }
    }

    /// Official Basis Set Exchange display name.
    #[must_use]
    pub const fn bse_name(self) -> &'static str {
        match self {
            Self::Sto3g => "STO-3G",
            Self::Pople321g => "3-21G",
            Self::Pople631gStar => "6-31G*",
            Self::Pople631PlusGStar => "6-31+G*",
            Self::Def2Svp => "def2-SVP",
        }
    }

    /// Default angular-momentum convention (`cart` `6d` for Pople sets, `sph` `5d` for `def2-SVP`).
    #[must_use]
    pub const fn default_angular(self) -> AngularConvention {
        match self {
            Self::Sto3g | Self::Pople321g | Self::Pople631gStar | Self::Pople631PlusGStar => {
                AngularConvention::Cart
            }
            Self::Def2Svp => AngularConvention::Sph,
        }
    }

    /// Pinned lowercase `b3:` BLAKE3 digest of the embedded BSE JSON file (`data/basis/MANIFEST.toml`).
    #[must_use]
    pub const fn pinned_blake3(self) -> &'static str {
        match self {
            Self::Sto3g => "b3:42ea484f726b9949c8e6ec90d276bbddde4c79ec018462710edfb7ab15b39827",
            Self::Pople321g => {
                "b3:472e3f287523ae0792f570e95ba189f354fb8bea0e3365dc5698cece5870aaef"
            }
            Self::Pople631gStar => {
                "b3:c0a5f43f2f071f70513841061891014631458a48bdcf513702f6fd14dfd9f139"
            }
            Self::Pople631PlusGStar => {
                "b3:c0d33044376cb1a567bc6ba8fd2bc44779f654f1a65f9ac9472fae9701ce39c0"
            }
            Self::Def2Svp => {
                "b3:2e58d7c3653c8eab6fa48bb28e59f4b27d65f01aaa0701d0cfe2fe74b5be9a29"
            }
        }
    }

    /// Embedded raw BSE JSON bytes.
    #[must_use]
    pub const fn raw_json(self) -> &'static str {
        match self {
            Self::Sto3g => RAW_STO_3G,
            Self::Pople321g => RAW_3_21G,
            Self::Pople631gStar => RAW_6_31GS,
            Self::Pople631PlusGStar => RAW_6_31PGS,
            Self::Def2Svp => RAW_DEF2_SVP,
        }
    }

    /// Parse a basis identifier (case-insensitive, supporting `(d)` aliases for `*`).
    ///
    /// # Errors
    /// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` for unrecognized basis identifiers.
    pub fn parse(raw: &str) -> Result<Self, BasisRefusal> {
        let norm: String = raw
            .trim()
            .to_ascii_lowercase()
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .collect();
        match norm.as_str() {
            "sto-3g" | "sto3g" => Ok(Self::Sto3g),
            "3-21g" | "321g" => Ok(Self::Pople321g),
            "6-31g*" | "6-31g(d)" | "631g*" => Ok(Self::Pople631gStar),
            "6-31+g*" | "6-31+g(d)" | "631+g*" => Ok(Self::Pople631PlusGStar),
            "def2-svp" | "def2svp" => Ok(Self::Def2Svp),
            _ => Err(BasisRefusal {
                code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
                message: format!(
                    "basis set '{raw}' is not registered; embedded BSE BSD-3 sets are sto-3g, 3-21g, 6-31g*, 6-31+g*, def2-svp"
                ),
                remediation: "Select one of the five pinned BSD-3 BSE basis sets or pin a new BSD-3/CC0 BSE JSON with BLAKE3 digest.",
            }),
        }
    }
}

/// Typed fail-closed refusal for basis-set lookup or parsing errors (§29.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisRefusal {
    pub code: &'static str,
    pub message: String,
    pub remediation: &'static str,
}

impl fmt::Display for BasisRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for BasisRefusal {}

/// Literature reference entry preserved from BSE JSON metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisReference {
    pub description: String,
    pub keys: Vec<String>,
}

/// One single-angular-momentum contracted Gaussian shell (Pople `SP` shells already split).
#[derive(Clone, Debug, PartialEq)]
pub struct ContractedShell {
    /// Angular momentum quantum number `L` (`0 = s, 1 = p, 2 = d, ...`).
    pub angular_momentum: usize,
    /// Locked Cartesian vs spherical solid-harmonic convention for this shell.
    pub angular_convention: AngularConvention,
    /// Raw BSE `function_type` (`"gto"`, `"gto_cartesian"`, or `"gto_spherical"`).
    pub function_type: String,
    /// BSE shell `region` tag (e.g. `"core"`, `"valence"`, `"polarization"`, `""`).
    pub region: String,
    /// `true` when split from a shared-exponent Pople `SP` (`[0, 1]`) shell.
    pub from_shared_sp: bool,
    /// Primitive Gaussian exponents `alpha_p > 0` [Bohr^-2].
    pub exponents: Vec<f64>,
    /// Verbatim BSE contraction coefficients (before shell re-normalization).
    pub raw_coefficients: Vec<f64>,
    /// Re-normalized contraction coefficients guaranteeing `<chi_mu | chi_mu> == 1.0`.
    pub norm_coefficients: Vec<f64>,
}

impl ContractedShell {
    /// Number of Cartesian basis functions `(L + 1)(L + 2) / 2`.
    #[must_use]
    pub const fn n_cart(&self) -> usize {
        (self.angular_momentum + 1) * (self.angular_momentum + 2) / 2
    }

    /// Number of pure real spherical basis functions `2L + 1`.
    #[must_use]
    pub const fn n_sph(&self) -> usize {
        2 * self.angular_momentum + 1
    }

    /// Active basis-function count under `self.angular_convention`.
    #[must_use]
    pub const fn n_functions(&self) -> usize {
        match self.angular_convention {
            AngularConvention::Cart => self.n_cart(),
            AngularConvention::Sph => self.n_sph(),
        }
    }

    /// Number of Gaussian primitives `K` in this contraction.
    #[must_use]
    pub fn n_primitives(&self) -> usize {
        self.exponents.len()
    }

    /// Effective Cartesian primitive coefficient `norm_coeff[p] * N(alpha_p, lx, ly, lz)`.
    #[must_use]
    pub fn effective_cart_coeff(&self, prim_idx: usize, lx: usize, ly: usize, lz: usize) -> f64 {
        self.norm_coefficients[prim_idx] * primitive_norm_cart(self.exponents[prim_idx], lx, ly, lz)
    }

    /// Return a cloned shell with an explicit `AngularConvention` override.
    #[must_use]
    pub fn with_angular(&self, angular: AngularConvention) -> Self {
        let mut cloned = self.clone();
        cloned.angular_convention = angular;
        cloned
    }
}

/// Complete basis-set specification for one chemical element `Z`.
#[derive(Clone, Debug, PartialEq)]
pub struct ElementBasis {
    pub atomic_number: u8,
    pub symbol: String,
    pub shells: Vec<ContractedShell>,
    pub references: Vec<BasisReference>,
}

impl ElementBasis {
    /// Total active basis functions for this element under each shell's default convention.
    #[must_use]
    pub fn n_functions(&self) -> usize {
        self.shells.iter().map(ContractedShell::n_functions).sum()
    }
}

/// Loaded, digest-verified Gaussian basis set containing element shells and BSD-3 provenance.
#[derive(Clone, Debug, PartialEq)]
pub struct BasisSet {
    pub name: String,
    pub version: String,
    pub schema_version: String,
    pub description: String,
    pub license: &'static str,
    pub source: &'static str,
    pub citation: &'static str,
    pub blake3: String,
    pub default_angular: AngularConvention,
    pub elements: BTreeMap<u8, ElementBasis>,
}

impl BasisSet {
    /// Look up element shells by atomic number `Z`.
    ///
    /// # Errors
    /// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` if `Z` is not present in this basis set.
    pub fn element(&self, atomic_number: u8) -> Result<&ElementBasis, BasisRefusal> {
        self.elements.get(&atomic_number).ok_or_else(|| {
            let sym = fchem_elements::Element::from_atomic_number(atomic_number)
                .map(fchem_elements::Element::symbol)
                .unwrap_or("unknown");
            BasisRefusal {
                code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
                message: format!(
                    "element Z={atomic_number} ({sym}) is unsupported in basis '{}' (supported: H..Ar, Z=1..={MAX_SUPPORTED_Z})",
                    self.name
                ),
                remediation: "Restrict molecular species to H..Ar (Z=1..=18) or pin an expanded BSD-3 BSE basis set.",
            }
        })
    }

    /// Look up element shells by chemical symbol (e.g. `"C"`, `"Cl"`).
    ///
    /// # Errors
    /// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` if the symbol is unknown or outside `H..Ar`.
    pub fn element_by_symbol(&self, symbol: &str) -> Result<&ElementBasis, BasisRefusal> {
        let elem = fchem_elements::Element::parse(symbol).map_err(|_| BasisRefusal {
            code: "FCHEM-RUNG-SOURCE-UNRESOLVED",
            message: format!("unrecognized element symbol '{symbol}'"),
            remediation: "Supply a valid IUPAC symbol in H..Ar (Z=1..=18).",
        })?;
        self.element(elem.atomic_number())
    }

    /// Maximum angular momentum `L` across all shells of all elements in this basis.
    #[must_use]
    pub fn max_l(&self) -> usize {
        self.elements
            .values()
            .flat_map(|e| e.shells.iter())
            .map(|s| s.angular_momentum)
            .max()
            .unwrap_or(0)
    }

    /// Total number of split single-`L` contracted shells across all embedded elements.
    #[must_use]
    pub fn total_shells(&self) -> usize {
        self.elements.values().map(|e| e.shells.len()).sum()
    }
}

/// One atom-centered shell inside a [`MolecularBasis`], ready for 1e/2e integral evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct AtomShell {
    pub atom_index: usize,
    pub atomic_number: u8,
    pub center_bohr: [f64; 3],
    pub ao_offset: usize,
    pub shell: ContractedShell,
}

/// Complete atom-centered basis for a molecule in Bohr (`a_0`).
#[derive(Clone, Debug, PartialEq)]
pub struct MolecularBasis {
    pub basis_name: String,
    pub basis_blake3: String,
    pub angular_convention: AngularConvention,
    pub shells: Vec<AtomShell>,
    pub n_ao: usize,
}

/// Double factorial `(2l - 1)!!` with explicit guard `l == 0 => (-1)!! = 1`
/// (avoids `usize` underflow for `s` components).
///
/// Exact up to `l = 16` (`31!! = 191_898_783_962_510_625 <= u128::MAX`).
#[must_use]
pub const fn double_factorial_2l_minus_1(l: usize) -> u128 {
    if l == 0 {
        return 1;
    }
    let mut acc: u128 = 1;
    let mut k: usize = 1;
    while k <= l {
        acc *= (2 * k - 1) as u128;
        k += 1;
    }
    acc
}

/// Normalization constant for a Cartesian Gaussian primitive `x^lx y^ly z^lz exp(-alpha r^2)`:
/// ```text
/// N(alpha, lx, ly, lz) = (2 * alpha / pi)^(3/4) * (4 * alpha)^(L / 2)
///                        / sqrt((2lx - 1)!! (2ly - 1)!! (2lz - 1)!!)
/// ```
/// where `L = lx + ly + lz` and `(-1)!! = 1` for any zero exponent.
#[must_use]
pub fn primitive_norm_cart(alpha: f64, lx: usize, ly: usize, lz: usize) -> f64 {
    let l = lx + ly + lz;
    let df_prod = double_factorial_2l_minus_1(lx)
        * double_factorial_2l_minus_1(ly)
        * double_factorial_2l_minus_1(lz);
    (2.0 * alpha / PI).powf(0.75) * (4.0 * alpha).powf(0.5 * l as f64) / (df_prod as f64).sqrt()
}

/// Exact same-center, same-`(lx, ly, lz)` overlap between two unit-normalized Cartesian
/// Gaussian primitives of exponents `alpha`, `beta` and total angular momentum `l`:
/// ```text
/// <g(alpha, lx, ly, lz) | g(beta, lx, ly, lz)> = (2 sqrt(alpha beta) / (alpha + beta))^(l + 3/2)
/// ```
#[must_use]
pub fn primitive_overlap_same_am(alpha: f64, beta: f64, l: usize) -> f64 {
    (2.0 * (alpha * beta).sqrt() / (alpha + beta)).powf(l as f64 + 1.5)
}

/// Exact same-center unnormalized 1-D Gaussian moment `integral x^n exp(-gamma x^2) dx`.
#[must_use]
fn gaussian_moment_1d(gamma: f64, n: usize) -> f64 {
    if n % 2 == 1 {
        return 0.0;
    }
    let half = n / 2;
    (double_factorial_2l_minus_1(half) as f64) * (PI / gamma).sqrt() / (2.0 * gamma).powi(half as i32)
}

/// Direct unsimplified 3-D same-center overlap `<chi_a | chi_b>` between two Cartesian
/// components `(la_x, la_y, la_z)` and `(lb_x, lb_y, lb_z)` of the same shell, computed
/// explicitly from [`primitive_norm_cart`] and 1-D Gaussian moments.
#[must_use]
pub fn shell_component_overlap_cart(
    shell: &ContractedShell,
    a: [usize; 3],
    b: [usize; 3],
) -> f64 {
    let n = shell.exponents.len();
    let mut sum = 0.0;
    for p in 0..n {
        let ap = shell.exponents[p];
        let cp = shell.effective_cart_coeff(p, a[0], a[1], a[2]);
        for q in 0..n {
            let aq = shell.exponents[q];
            let cq = shell.effective_cart_coeff(q, b[0], b[1], b[2]);
            let gamma = ap + aq;
            let sx = gaussian_moment_1d(gamma, a[0] + b[0]);
            let sy = gaussian_moment_1d(gamma, a[1] + b[1]);
            let sz = gaussian_moment_1d(gamma, a[2] + b[2]);
            sum += cp * cq * sx * sy * sz;
        }
    }
    sum
}

/// Canonical descending lexicographic Cartesian angular-momentum tuples for shell `l`
/// (matching PySCF / `libcint` ordering):
/// - `l = 0`: `[(0,0,0)]`
/// - `l = 1`: `[(1,0,0), (0,1,0), (0,0,1)]`
/// - `l = 2`: `[(2,0,0), (1,1,0), (1,0,1), (0,2,0), (0,1,1), (0,0,2)]`
#[must_use]
pub fn cart_powers(l: usize) -> Vec<[usize; 3]> {
    let mut out = Vec::with_capacity((l + 1) * (l + 2) / 2);
    for lx in (0..=l).rev() {
        let rem = l - lx;
        for ly in (0..=rem).rev() {
            let lz = rem - ly;
            out.push([lx, ly, lz]);
        }
    }
    out
}

/// Exact `5 x 6` transformation matrix mapping unit-normalized Cartesian `6d` functions
/// `[d_xx, d_xy, d_xz, d_yy, d_yz, d_zz]` (from [`cart_powers`]`(2)`) to orthonormal real
/// spherical solid-harmonic `5d` functions in PySCF/`libcint` `m = -2, -1, 0, +1, +2` order:
/// `[d_xy, d_yz, d_z2, d_xz, d_x2_y2]`.
///
/// Satisfies `C * S_cart * C^T == I_5` to `< 1e-15`.
#[must_use]
pub fn cart_to_sph_d() -> [[f64; 6]; 5] {
    let half_sqrt3 = 0.5 * 3.0_f64.sqrt();
    [
        // m = -2: d_xy
        [0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        // m = -1: d_yz
        [0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        // m =  0: d_z^2 = d_zz - 0.5 * d_xx - 0.5 * d_yy
        [-0.5, 0.0, 0.0, -0.5, 0.0, 1.0],
        // m = +1: d_xz
        [0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
        // m = +2: d_{x^2-y^2} = (sqrt(3) / 2) * (d_xx - d_yy)
        [half_sqrt3, 0.0, 0.0, -half_sqrt3, 0.0, 0.0],
    ]
}

/// Load and digest-verify one of the five embedded BSD-3 BSE basis sets (`H..Ar`).
///
/// # Errors
/// Returns `FCHEM-RUNG-BASIS-CORRUPT` if the embedded digest or JSON schema ever drifts.
pub fn load_basis(name: BasisName) -> Result<BasisSet, BasisRefusal> {
    let raw = name.raw_json();
    let digest = format!("b3:{}", fs_blake3::hash_bytes(raw.as_bytes()).to_hex());
    if digest != name.pinned_blake3() {
        return Err(BasisRefusal {
            code: "FCHEM-RUNG-BASIS-CORRUPT",
            message: format!(
                "BLAKE3 mismatch for embedded basis '{}': got {digest}, expected {}",
                name.id(),
                name.pinned_blake3()
            ),
            remediation: "Restore the verbatim BSD-3 BSE JSON matching probes/r004-abinitio/data/basis/MANIFEST.toml.",
        });
    }
    parse_bse_json(raw, name.default_angular(), digest)
}

/// Build an atom-centered [`MolecularBasis`] from `(atomic_number, xyz_bohr)` pairs.
///
/// If `angular_override` is `None`, each basis uses its canonical convention
/// (`cart` for Pople `STO-3G`/`3-21G`/`6-31G*`/`6-31+G*`, `sph` for `def2-SVP`).
///
/// # Errors
/// Returns `FCHEM-RUNG-SOURCE-UNRESOLVED` if any atom's `Z` is unsupported (`> 18` or `0`),
/// or `FCHEM-RUNG-BASIS-CORRUPT` if any coordinate is non-finite.
pub fn build_molecular_basis(
    name: BasisName,
    angular_override: Option<AngularConvention>,
    atoms: &[(u8, [f64; 3])],
) -> Result<MolecularBasis, BasisRefusal> {
    let basis = load_basis(name)?;
    let angular = angular_override.unwrap_or(basis.default_angular);
    let mut shells = Vec::new();
    let mut offset = 0usize;
    for (atom_index, &(z, center_bohr)) in atoms.iter().enumerate() {
        if center_bohr.iter().any(|c| !c.is_finite()) {
            return Err(BasisRefusal {
                code: "FCHEM-RUNG-BASIS-CORRUPT",
                message: format!("atom {atom_index} (Z={z}) has non-finite Bohr coordinates"),
                remediation: "Provide finite Cartesian coordinates in Bohr (a_0).",
            });
        }
        let elem = basis.element(z)?;
        for sh in &elem.shells {
            let shell = sh.with_angular(angular);
            let n_fn = shell.n_functions();
            shells.push(AtomShell {
                atom_index,
                atomic_number: z,
                center_bohr,
                ao_offset: offset,
                shell,
            });
            offset += n_fn;
        }
    }
    Ok(MolecularBasis {
        basis_name: basis.name,
        basis_blake3: basis.blake3,
        angular_convention: angular,
        shells,
        n_ao: offset,
    })
}

/// Normalize a single-`L` contraction vector so `<chi_mu | chi_mu> == 1.0`.
fn normalize_contraction(
    exponents: &[f64],
    raw_coeffs: &[f64],
    l: usize,
    ctx: &str,
) -> Result<Vec<f64>, BasisRefusal> {
    if exponents.is_empty() || exponents.len() != raw_coeffs.len() {
        return Err(corrupt(format!(
            "{ctx}: mismatched or empty exponents ({}) vs coefficients ({})",
            exponents.len(),
            raw_coeffs.len()
        )));
    }
    for (i, (&a, &c)) in exponents.iter().zip(raw_coeffs.iter()).enumerate() {
        if !a.is_finite() || a <= 0.0 {
            return Err(corrupt(format!("{ctx}: invalid primitive exponent[{i}]={a}")));
        }
        if !c.is_finite() {
            return Err(corrupt(format!(
                "{ctx}: non-finite contraction coefficient[{i}]={c}"
            )));
        }
    }
    let mut self_ovlp = 0.0;
    for (p, (&ap, &cp)) in exponents.iter().zip(raw_coeffs.iter()).enumerate() {
        self_ovlp += cp * cp;
        for (&aq, &cq) in exponents[p + 1..].iter().zip(raw_coeffs[p + 1..].iter()) {
            self_ovlp += 2.0 * cp * cq * primitive_overlap_same_am(ap, aq, l);
        }
    }
    if !self_ovlp.is_finite() || self_ovlp <= 0.0 {
        return Err(corrupt(format!(
            "{ctx}: degenerate contracted shell self-overlap {self_ovlp}"
        )));
    }
    let inv_norm = self_ovlp.sqrt().recip();
    Ok(raw_coeffs.iter().map(|&c| c * inv_norm).collect())
}

/// Parse a MolSSI Basis Set Exchange complete JSON v0.1 payload.
///
/// # Errors
/// Returns `FCHEM-RUNG-BASIS-CORRUPT` on malformed JSON or schema violations.
pub fn parse_bse_json(
    raw: &str,
    default_angular: AngularConvention,
    blake3: String,
) -> Result<BasisSet, BasisRefusal> {
    let root = JsonParser::new(raw).parse_root()?;
    let obj = root.as_object("root")?;
    let name = req_string(obj, "name", "root")?;
    let version = req_string(obj, "version", "root")?;
    let description = obj
        .get("description")
        .and_then(JsonValue::as_str_opt)
        .unwrap_or("")
        .to_owned();
    let schema_obj = req_field(obj, "molssi_bse_schema", "root")?.as_object("molssi_bse_schema")?;
    let schema_version = req_string(schema_obj, "schema_version", "molssi_bse_schema")?;
    let elements_obj = req_field(obj, "elements", "root")?.as_object("elements")?;

    let mut elements = BTreeMap::new();
    for (z_key, elem_val) in elements_obj {
        let z: u8 = z_key
            .parse()
            .map_err(|_| corrupt(format!("invalid element atomic number key '{z_key}'")))?;
        let sym = fchem_elements::Element::from_atomic_number(z)
            .map_err(|_| corrupt(format!("atomic number Z={z} unknown to fchem-elements")))?
            .symbol()
            .to_owned();
        let ctx_e = format!("{name}:Z={z}");
        let e_obj = elem_val.as_object(&ctx_e)?;
        let raw_shells = req_field(e_obj, "electron_shells", &ctx_e)?.as_array(&ctx_e)?;
        let mut shells = Vec::new();
        for (si, sh_val) in raw_shells.iter().enumerate() {
            let ctx_s = format!("{ctx_e}:shell[{si}]");
            let s_obj = sh_val.as_object(&ctx_s)?;
            let function_type = req_string(s_obj, "function_type", &ctx_s)?;
            let angular_convention = match function_type.as_str() {
                "gto_cartesian" => AngularConvention::Cart,
                "gto_spherical" => AngularConvention::Sph,
                "gto" => default_angular,
                other => {
                    return Err(corrupt(format!(
                        "{ctx_s}: unsupported BSE function_type '{other}'"
                    )));
                }
            };
            let region = s_obj
                .get("region")
                .and_then(JsonValue::as_str_opt)
                .unwrap_or("")
                .to_owned();
            let am_arr = req_field(s_obj, "angular_momentum", &ctx_s)?.as_array(&ctx_s)?;
            let mut ams = Vec::with_capacity(am_arr.len());
            for v in am_arr {
                let n = v.as_usize(&ctx_s)?;
                if n > 12 {
                    return Err(corrupt(format!("{ctx_s}: angular momentum l={n} too large")));
                }
                ams.push(n);
            }
            let exp_arr = req_field(s_obj, "exponents", &ctx_s)?.as_array(&ctx_s)?;
            let mut exponents = Vec::with_capacity(exp_arr.len());
            for v in exp_arr {
                exponents.push(v.as_f64_or_num_str(&ctx_s)?);
            }
            let coeff_rows = req_field(s_obj, "coefficients", &ctx_s)?.as_array(&ctx_s)?;
            if ams.is_empty() || coeff_rows.is_empty() {
                return Err(corrupt(format!("{ctx_s}: empty angular_momentum or coefficients")));
            }
            let is_shared_sp = ams.len() > 1;
            if is_shared_sp && ams.len() != coeff_rows.len() {
                return Err(corrupt(format!(
                    "{ctx_s}: shared-exponent shell has {} angular momenta but {} coefficient rows",
                    ams.len(),
                    coeff_rows.len()
                )));
            }
            for (ri, row_val) in coeff_rows.iter().enumerate() {
                let l = if is_shared_sp { ams[ri] } else { ams[0] };
                let row = row_val.as_array(&ctx_s)?;
                let mut raw_coefficients = Vec::with_capacity(row.len());
                for cv in row {
                    raw_coefficients.push(cv.as_f64_or_num_str(&ctx_s)?);
                }
                let norm_coefficients =
                    normalize_contraction(&exponents, &raw_coefficients, l, &ctx_s)?;
                shells.push(ContractedShell {
                    angular_momentum: l,
                    angular_convention,
                    function_type: function_type.clone(),
                    region: region.clone(),
                    from_shared_sp: is_shared_sp,
                    exponents: exponents.clone(),
                    raw_coefficients,
                    norm_coefficients,
                });
            }
        }
        // Stably sort split shells by ascending angular momentum (s, p, d, ...) to match
        // PySCF / libcint canonical per-atom shell ordering (notably Pople split-valence SP sets
        // such as 6-31G* and 6-31+G*).
        shells.sort_by_key(|s| s.angular_momentum);
        let mut references = Vec::new();
        if let Some(refs_val) = e_obj.get("references") {
            for rv in refs_val.as_array(&ctx_e)? {
                let r_obj = rv.as_object(&ctx_e)?;
                let desc = r_obj
                    .get("reference_description")
                    .and_then(JsonValue::as_str_opt)
                    .unwrap_or("")
                    .to_owned();
                let mut keys = Vec::new();
                if let Some(kv) = r_obj.get("reference_keys") {
                    for k in kv.as_array(&ctx_e)? {
                        if let Some(s) = k.as_str_opt() {
                            keys.push(s.to_owned());
                        }
                    }
                }
                references.push(BasisReference {
                    description: desc,
                    keys,
                });
            }
        }
        elements.insert(
            z,
            ElementBasis {
                atomic_number: z,
                symbol: sym,
                shells,
                references,
            },
        );
    }

    Ok(BasisSet {
        name,
        version,
        schema_version,
        description,
        license: BSE_LICENSE_SPDX,
        source: BSE_SOURCE_URL,
        citation: BSE_CITATION,
        blake3,
        default_angular,
        elements,
    })
}

fn corrupt(message: String) -> BasisRefusal {
    BasisRefusal {
        code: "FCHEM-RUNG-BASIS-CORRUPT",
        message,
        remediation: "Verify the BSE JSON v0.1 basis payload and pinned BLAKE3 digest.",
    }
}

fn req_field<'a>(
    obj: &'a BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<&'a JsonValue, BasisRefusal> {
    obj.get(key)
        .ok_or_else(|| corrupt(format!("{ctx}: missing required field '{key}'")))
}

fn req_string(
    obj: &BTreeMap<String, JsonValue>,
    key: &str,
    ctx: &str,
) -> Result<String, BasisRefusal> {
    req_field(obj, key, ctx)?
        .as_str_opt()
        .map(str::to_owned)
        .ok_or_else(|| corrupt(format!("{ctx}: field '{key}' must be a string")))
}

// ============================================================================
// Minimal zero-dependency RFC 8259 JSON parser (keeps Cargo.lock untouched).
// ============================================================================

const MAX_JSON_DEPTH: usize = 64;

enum JsonValue {
    Null,
    Bool,
    Number(String),
    Str(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

impl JsonValue {
    fn as_object(&self, ctx: &str) -> Result<&BTreeMap<String, JsonValue>, BasisRefusal> {
        match self {
            Self::Object(map) => Ok(map),
            _ => Err(corrupt(format!("{ctx}: expected JSON object"))),
        }
    }

    fn as_array(&self, ctx: &str) -> Result<&[JsonValue], BasisRefusal> {
        match self {
            Self::Array(items) => Ok(items),
            _ => Err(corrupt(format!("{ctx}: expected JSON array"))),
        }
    }

    fn as_str_opt(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_usize(&self, ctx: &str) -> Result<usize, BasisRefusal> {
        match self {
            Self::Number(s) => s
                .parse::<usize>()
                .map_err(|_| corrupt(format!("{ctx}: expected non-negative integer, got '{s}'"))),
            _ => Err(corrupt(format!("{ctx}: expected JSON integer"))),
        }
    }

    fn as_f64_or_num_str(&self, ctx: &str) -> Result<f64, BasisRefusal> {
        let s = match self {
            Self::Str(s) | Self::Number(s) => s.as_str(),
            _ => return Err(corrupt(format!("{ctx}: expected numeric string or number"))),
        };
        s.trim()
            .parse::<f64>()
            .map_err(|_| corrupt(format!("{ctx}: invalid floating-point value '{s}'")))
    }
}

struct JsonParser<'a> {
    src: &'a str,
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> JsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            bytes: src.as_bytes(),
            pos: 0,
            depth: 0,
        }
    }

    fn parse_root(mut self) -> Result<JsonValue, BasisRefusal> {
        self.skip_ws();
        let val = self.parse_value()?;
        self.skip_ws();
        if self.pos != self.bytes.len() {
            return Err(corrupt(format!(
                "trailing characters at byte offset {}",
                self.pos
            )));
        }
        Ok(val)
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b' ' | b'\n' | b'\r' | b'\t')
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn parse_value(&mut self) -> Result<JsonValue, BasisRefusal> {
        self.skip_ws();
        let Some(b) = self.peek() else {
            return Err(corrupt("unexpected end of JSON input".to_owned()));
        };
        match b {
            b'{' => self.parse_object(),
            b'[' => self.parse_array(),
            b'"' => self.parse_string().map(JsonValue::Str),
            b't' => {
                self.expect_literal(b"true")?;
                Ok(JsonValue::Bool)
            }
            b'f' => {
                self.expect_literal(b"false")?;
                Ok(JsonValue::Bool)
            }
            b'n' => {
                self.expect_literal(b"null")?;
                Ok(JsonValue::Null)
            }
            b'-' | b'0'..=b'9' => self.parse_number().map(JsonValue::Number),
            other => Err(corrupt(format!(
                "unexpected byte 0x{other:02x} at offset {}",
                self.pos
            ))),
        }
    }

    fn expect_literal(&mut self, lit: &[u8]) -> Result<(), BasisRefusal> {
        if self.bytes.get(self.pos..self.pos + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(corrupt(format!("invalid JSON literal at offset {}", self.pos)))
        }
    }

    fn parse_object(&mut self) -> Result<JsonValue, BasisRefusal> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err(corrupt("JSON nesting depth exceeded".to_owned()));
        }
        self.pos += 1; // '{'
        self.skip_ws();
        let mut map = BTreeMap::new();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Object(map));
        }
        loop {
            self.skip_ws();
            let key = self.parse_string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(corrupt(format!("expected ':' at offset {}", self.pos)));
            }
            self.pos += 1;
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Object(map));
                }
                _ => {
                    return Err(corrupt(format!(
                        "expected ',' or '}}' at offset {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_array(&mut self) -> Result<JsonValue, BasisRefusal> {
        self.depth += 1;
        if self.depth > MAX_JSON_DEPTH {
            return Err(corrupt("JSON nesting depth exceeded".to_owned()));
        }
        self.pos += 1; // '['
        self.skip_ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            items.push(self.parse_value()?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => {
                    return Err(corrupt(format!(
                        "expected ',' or ']' at offset {}",
                        self.pos
                    )));
                }
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, BasisRefusal> {
        if self.peek() != Some(b'"') {
            return Err(corrupt(format!("expected '\"' at offset {}", self.pos)));
        }
        self.pos += 1;
        let mut out = String::new();
        let mut chunk_start = self.pos;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'"' => {
                    out.push_str(&self.src[chunk_start..self.pos]);
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    out.push_str(&self.src[chunk_start..self.pos]);
                    self.pos += 1;
                    let esc = self
                        .peek()
                        .ok_or_else(|| corrupt("unterminated escape sequence".to_owned()))?;
                    self.pos += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{0008}'),
                        b'f' => out.push('\u{000c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let cp = self.parse_hex4()?;
                            if (0xD800..=0xDBFF).contains(&cp) {
                                self.expect_literal(b"\\u")?;
                                let lo = self.parse_hex4()?;
                                if !(0xDC00..=0xDFFF).contains(&lo) {
                                    return Err(corrupt("invalid UTF-16 surrogate pair".to_owned()));
                                }
                                let combined =
                                    0x10000 + (((cp - 0xD800) << 10) | (lo - 0xDC00));
                                let ch = char::from_u32(combined)
                                    .ok_or_else(|| corrupt("invalid scalar value".to_owned()))?;
                                out.push(ch);
                            } else {
                                let ch = char::from_u32(cp)
                                    .ok_or_else(|| corrupt("invalid \\uXXXX scalar".to_owned()))?;
                                out.push(ch);
                            }
                        }
                        other => {
                            return Err(corrupt(format!(
                                "invalid escape \\0x{other:02x} at offset {}",
                                self.pos
                            )));
                        }
                    }
                    chunk_start = self.pos;
                }
                0x00..=0x1F => {
                    return Err(corrupt(format!(
                        "unescaped control character in JSON string at offset {}",
                        self.pos
                    )));
                }
                _ => self.pos += 1,
            }
        }
        Err(corrupt("unterminated JSON string".to_owned()))
    }

    fn parse_hex4(&mut self) -> Result<u32, BasisRefusal> {
        let end = self
            .pos
            .checked_add(4)
            .ok_or_else(|| corrupt("truncated \\uXXXX escape".to_owned()))?;
        let slice = self
            .src
            .get(self.pos..end)
            .ok_or_else(|| corrupt("truncated \\uXXXX escape".to_owned()))?;
        let val = u32::from_str_radix(slice, 16)
            .map_err(|_| corrupt(format!("invalid hex escape '{slice}'")))?;
        self.pos = end;
        Ok(val)
    }

    fn parse_number(&mut self) -> Result<String, BasisRefusal> {
        let start = self.pos;
        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(corrupt(format!("invalid JSON number at offset {start}"))),
        }
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(corrupt(format!(
                    "missing fraction digits in JSON number at offset {}",
                    self.pos
                )));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(corrupt(format!(
                    "missing exponent digits in JSON number at offset {}",
                    self.pos
                )));
            }
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
        }
        Ok(self.src[start..self.pos].to_owned())
    }
}
