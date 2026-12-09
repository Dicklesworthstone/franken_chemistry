#![forbid(unsafe_code)]
//! Clean-room pure-Rust analytic nuclear gradients, BFGS geometry optimization,
//! Eckart-projected harmonic vibrational analysis, and NVE Born–Oppenheimer AIMD
//! (`FW-54.07`, `NONGOAL-04`, `ADR-125`).
//!
//! Computes exact analytic `g_A = ∂E / ∂R_A` [E_h / a_0] for `RHF`, `UHF`, `RKS`
//! (`SVWN5`, `PBE`, `PBE0`), and `UKS` (`SVWN5`, `PBE`, `PBE0`), including:
//! - Nuclear-nuclear Coulomb repulsion `∂V_nn / ∂R_A`
//! - 1-electron core derivatives `tr(P ∂(T + V) / ∂R_A)` (both basis-center and
//!   Hellmann–Feynman nuclear-position terms)
//! - Pulay energy-weighted overlap derivative `-tr(W ∂S / ∂R_A)` with occupation-projection
//!   safety (`W = 2 sum_{i in occ} eps_i C_i C_i^T` for restricted, `W_a + W_b` for unrestricted)
//! - 2-electron derivative ERI contraction `0.5 sum G_{ijkl} ∂(ij|kl) / ∂R_A` via
//!   McMurchie–Davidson sparse Hermite expansion and exact translational invariance
//! - Kohn–Sham DFT XC nuclear gradient: AO-center 1st/2nd derivatives + moving-grid host-atom
//!   translational term (Johnson, Gill & Pople, *J. Chem. Phys.* **98**, 5612, 1993, eq. 9)
//!   + exact Becke quadrature grid-weight derivative `sum_g (∂w_g / ∂R_A) e_xc(r_g)`
//! - Optional Grimme DFT-D3(BJ) analytic dispersion gradient including the full `dC_6 / dCN`
//!   coordination-number chain rule (`crate::dft::compute_d3bj`)
//!
//! Epistemic policy: every computed energy, force, geometry, frequency, and trajectory frame
//! is strictly **`Estimated`** (`admitted: false`, `grants: []`, `writes_to_chemdb: false`).
//! Vibrational frequencies use the harmonic approximation; an explicit anharmonicity caveat
//! is attached to every frequency receipt.

use core::f64::consts::PI;
use std::thread;

use fchem_elements::Element;
use fchem_elements::nuclide::NuclideMassTable;
use fsci_linalg::{DecompOptions, eigh};

use crate::basis::{
    AtomShell, BasisName, MolecularBasis, build_molecular_basis, cart_powers, cart_to_sph_d,
    double_factorial_2l_minus_1,
};
use crate::dft::{
    D3BjDamping, D3BjTable, DftConfig, DftMethod, DftResult, GRID_BATCH_SIZE, MolecularGrid,
    XC_RHO_FLOOR, XcFunctional, becke_weight_and_grad, build_molecular_grid, compute_d3bj,
    eval_xc_point, run_dft_with_integrals,
};
use crate::integrals::{
    EriConfig, EriEngine, HermiteE1d, MAX_COULOMB_L, MAX_THREADS, OneElectronIntegrals,
    compute_1e_integrals, hermite_coulomb_r0, validate_basis_shells,
};
use crate::scf::{ScfConfig, ScfError, ScfMethod, ScfResult, run_scf_with_integrals};
use crate::units::{
    AMU_TO_KG, BOHR_TO_M, C_LIGHT, ELECTRON_MASS_KG, HARTREE_TO_J, HARTREE_TO_K,
    HARTREE_TO_KJ_MOL, HBAR,
};
use crate::{AngularConvention, EpistemicColor, PROVENANCE_TAG};

/// Explicit anharmonicity disclosure attached to every harmonic vibrational receipt.
pub const HARMONIC_CAVEAT: &str =
    "Harmonic rigid-rotor / quadratic-PES approximation (Estimated only); omits anharmonicity, mode-mode coupling, and finite-temperature broadening.";

/// Fixed parallel bucket count for deterministic `1..=8`-thread gradient reductions.
const FIXED_GRAD_BUCKETS: usize = 32;

/// Default central finite-difference step for Cartesian Hessian [Bohr].
pub const DEFAULT_HESSIAN_STEP_BOHR: f64 = 5.0e-3;

/// Default smallest principal moment of inertia threshold [amu * Bohr^2] separating
/// linear (`3N - 5` vibrations) from nonlinear (`3N - 6` vibrations) molecules.
pub const LINEAR_INERTIA_THRESH_AMU_BOHR2: f64 = 1.0e-6;

/// Default maximum gradient component threshold [Ha / Bohr] above which
/// [`classify_stationary_point`] refuses to treat a geometry as a stationary point.
pub const DEFAULT_STATIONARY_GRAD_TOL: f64 = 5.0e-4;

/// Default imaginary-frequency cutoff [cm^-1] for classifying saddle points (negative convention).
pub const DEFAULT_IMAG_FREQ_THRESH_CM_INV: f64 = -15.0;

/// Atomic unit of time `hbar / E_h` [s] (~0.024188843 fs).
pub const AU_TIME_S: f64 = HBAR / HARTREE_TO_J;

/// Femtoseconds to atomic time units (`1 fs / AU_TIME_S`).
pub const FS_TO_AU_TIME: f64 = 1.0e-15 / AU_TIME_S;

/// Atomic mass unit (`1 Da = m_u`) expressed in electron masses `m_e` (~1822.888486).
pub const AMU_TO_ME: f64 = AMU_TO_KG / ELECTRON_MASS_KG;

/// Conversion factor from `sqrt(E_h / (a_0^2 * Da))` to spectroscopic `cm^-1`.
#[must_use]
pub fn hessian_eig_to_cm_inv_factor() -> f64 {
    let si_freq_sq = HARTREE_TO_J / (AMU_TO_KG * BOHR_TO_M * BOHR_TO_M);
    si_freq_sq.sqrt() / (2.0 * PI * C_LIGHT * 100.0)
}

// ---------------------------------------------------------------------------
// Public configuration & receipt types
// ---------------------------------------------------------------------------

/// Controls for analytic nuclear gradient evaluation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradOptions {
    /// Include exact Becke quadrature weight derivatives `sum_g (∂w_g/∂R_A) e_xc(r_g)`.
    /// MUST be `true` in production; toggle `false` only for controlled ablation tests.
    pub include_becke_weight_grad: bool,
    /// Include Johnson–Gill–Pople rigid-host moving-grid translational term on DFT gradients.
    /// MUST be `true` in production.
    pub include_moving_grid_term: bool,
    /// Primitive shell-pair overlap screening threshold for 1e derivative integrals.
    pub one_e_pair_tol: f64,
    /// Primitive shell-pair overlap screening threshold for 2e derivative ERIs.
    pub two_e_pair_tol: f64,
    /// Hermite expansion coefficient sparsity threshold for 2e derivative pairs.
    pub hermite_coeff_tol: f64,
    /// Density-weighted Cauchy–Schwarz cutoff for 2e derivative quartets.
    pub schwarz_grad_tol: f64,
    /// Deterministic worker thread count (`1..=8`, bitwise identical across counts).
    pub n_threads: usize,
}

impl Default for GradOptions {
    fn default() -> Self {
        Self {
            include_becke_weight_grad: true,
            include_moving_grid_term: true,
            one_e_pair_tol: 1.0e-18,
            two_e_pair_tol: 1.0e-16,
            hermite_coeff_tol: 1.0e-18,
            schwarz_grad_tol: 1.0e-16,
            n_threads: 1,
        }
    }
}

/// Term-by-term additive decomposition of `g_A = ∂E / ∂R_A` [E_h / a_0].
#[derive(Clone, Debug)]
pub struct GradientComponents {
    pub nuclear_repulsion: Vec<[f64; 3]>,
    pub kinetic: Vec<[f64; 3]>,
    pub nuclear_attraction_basis: Vec<[f64; 3]>,
    pub nuclear_attraction_hf: Vec<[f64; 3]>,
    pub pulay_overlap: Vec<[f64; 3]>,
    pub two_electron: Vec<[f64; 3]>,
    pub xc_ao_and_grid: Vec<[f64; 3]>,
    pub xc_becke_weight: Vec<[f64; 3]>,
    pub d3bj_dispersion: Vec<[f64; 3]>,
}

/// Complete analytic nuclear gradient receipt (strictly `Estimated`).
#[derive(Clone, Debug)]
pub struct GradientResult {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub method_label: String,
    pub total_energy_eh: f64,
    /// Total nuclear gradient `g_A = ∂E / ∂R_A` [E_h / a_0] (`force F_A = -g_A`).
    pub total: Vec<[f64; 3]>,
    pub components: GradientComponents,
    /// `||sum_A g_A||_2` [E_h / a_0] (Newton's 3rd law diagnostic).
    pub translational_sum_norm: f64,
    /// `||sum_A R_A x g_A||_2` [E_h] (rotational torque balance diagnostic).
    pub rotational_torque_norm: f64,
    /// `max_{A, k} |g_{A, k}|` [E_h / a_0].
    pub max_abs_component: f64,
    /// `sqrt(sum_{A, k} g_{A, k}^2 / (3 N))` [E_h / a_0].
    pub rms_component: f64,
    pub include_becke_weight_grad: bool,
    pub include_moving_grid_term: bool,
    pub scf_iterations: usize,
    pub warnings: Vec<String>,
}

/// Unified single-point electronic-structure specification for optimization, Hessian, and AIMD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum QuantumMethodSpec {
    Hf(ScfConfig),
    Dft(DftConfig),
}

impl QuantumMethodSpec {
    #[must_use]
    pub fn n_threads(self) -> usize {
        match self {
            Self::Hf(c) => c.n_threads,
            Self::Dft(c) => c.n_threads,
        }
    }

    #[must_use]
    pub fn with_n_threads(self, n_threads: usize) -> Self {
        match self {
            Self::Hf(mut c) => {
                c.n_threads = n_threads;
                Self::Hf(c)
            }
            Self::Dft(mut c) => {
                c.n_threads = n_threads;
                Self::Dft(c)
            }
        }
    }

    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::Hf(c) => c.method.as_str().to_owned(),
            Self::Dft(c) => {
                let d3 = if c.d3bj { "-d3bj" } else { "" };
                format!("{}-{}{d3}", c.method.as_str(), c.functional.as_str())
            }
        }
    }
}

/// Complete QM Hamiltonian specification combining basis set, method, and gradient options.
#[derive(Clone, Debug)]
pub struct QmEngineSpec {
    pub basis: BasisName,
    pub angular_override: Option<AngularConvention>,
    pub method: QuantumMethodSpec,
    pub grad_options: GradOptions,
    /// Optional custom D3(BJ) parameter table overriding `D3BjTable::default_h_ar`.
    pub custom_d3bj_table: Option<D3BjTable>,
}

impl QmEngineSpec {
    #[must_use]
    pub fn new(basis: BasisName, method: QuantumMethodSpec) -> Self {
        let grad_options = GradOptions {
            n_threads: method.n_threads(),
            ..GradOptions::default()
        };
        Self {
            basis,
            angular_override: None,
            method,
            grad_options,
            custom_d3bj_table: None,
        }
    }
}

/// Atomic isotope specification for vibrational analysis and AIMD.
#[derive(Clone, Debug, PartialEq)]
pub struct AtomIsotope {
    pub atomic_number: u8,
    /// Optional explicit mass number `A` (e.g. `Some(2)` for deuterium `D = [2]H`).
    pub mass_number: Option<u16>,
    /// Optional explicit mass override in daltons (`Da`).
    pub override_mass_da: Option<f64>,
}

impl AtomIsotope {
    #[must_use]
    pub const fn most_abundant(atomic_number: u8) -> Self {
        Self {
            atomic_number,
            mass_number: None,
            override_mass_da: None,
        }
    }

    #[must_use]
    pub const fn with_mass_number(atomic_number: u8, mass_number: u16) -> Self {
        Self {
            atomic_number,
            mass_number: Some(mass_number),
            override_mass_da: None,
        }
    }

    /// Parse standard element symbol or `"D"` (`[2]H`).
    pub fn from_symbol(symbol: &str) -> Result<Self, ScfError> {
        if symbol == "D" {
            return Ok(Self::with_mass_number(1, 2));
        }
        let elem = Element::parse(symbol).map_err(|e| {
            ScfError::new(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("unknown atom symbol '{symbol}': {}", e.reason),
                "Use conventional case-sensitive element symbols or 'D' for deuterium [2]H.",
            )
        })?;
        Ok(Self::most_abundant(elem.atomic_number()))
    }
}

/// Resolved atomic mass with explicit provenance tag.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedAtomMass {
    pub atomic_number: u8,
    pub mass_number: Option<u16>,
    pub mass_da: f64,
    pub source: &'static str,
}

/// Resolve nuclide atomic masses in daltons (`Da`), preferring the pinned `fchem-elements`
/// AME2020 `NuclideMassTable` for `H, C, N, O` (including `D = [2]H`) and documented IUPAC
/// AME2020 most-abundant nuclide masses for the remaining `He..Ar` elements.
pub fn resolve_isotope_masses_da(specs: &[AtomIsotope]) -> Result<Vec<ResolvedAtomMass>, ScfError> {
    let table = NuclideMassTable::pinned().map_err(|e| {
        ScfError::new(
            "FCHEM-RUNG-SOURCE-UNRESOLVED",
            format!("failed to load pinned fchem-elements AME2020 nuclide table: {}", e.reason),
            "Verify crates/fchem-elements/data/nuclide-masses-ame2020.tsv digest integrity.",
        )
    })?;

    let mut out = Vec::with_capacity(specs.len());
    for (idx, sp) in specs.iter().enumerate() {
        if let Some(m) = sp.override_mass_da {
            if !m.is_finite() || m <= 0.0 {
                return Err(ScfError::new(
                    "FCHEM-NUM-NONFINITE",
                    format!("atom {idx} mass override {m} Da must be finite and positive"),
                    "Provide a strictly positive finite isotope mass in daltons.",
                ));
            }
            out.push(ResolvedAtomMass {
                atomic_number: sp.atomic_number,
                mass_number: sp.mass_number,
                mass_da: m,
                source: "explicit_caller_override_da",
            });
            continue;
        }
        let elem = Element::from_atomic_number(sp.atomic_number).map_err(|e| {
            ScfError::new(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("atom {idx} invalid Z={}: {}", sp.atomic_number, e.reason),
                "Supply atomic numbers in 1..=18.",
            )
        })?;
        let default_a = default_most_abundant_mass_number(sp.atomic_number).ok_or_else(|| {
            ScfError::new(
                "FCHEM-RUNG-SOURCE-UNRESOLVED",
                format!("no pinned most-abundant AME2020 nuclide mass for Z={}", sp.atomic_number),
                "Supply atoms in H..Ar (Z=1..=18) or provide an explicit mass override.",
            )
        })?;
        let a = sp.mass_number.unwrap_or(default_a);
        if let Ok(nm) = table.mass(elem, a) {
            let mass_da = (nm.value.numerator() as f64) / (nm.value.denominator() as f64);
            out.push(ResolvedAtomMass {
                atomic_number: sp.atomic_number,
                mass_number: Some(a),
                mass_da,
                source: "fchem_elements::NuclideMassTable(AME2020)",
            });
        } else if let Some(mass_da) = fallback_ame2020_nuclide_mass_da(sp.atomic_number, a) {
            out.push(ResolvedAtomMass {
                atomic_number: sp.atomic_number,
                mass_number: Some(a),
                mass_da,
                source: "AME2020_Huang_Wang_2021_attributed_fact",
            });
        } else {
            return Err(ScfError::new(
                "FCHEM-ID-UNKNOWN-ELEMENT",
                format!("isotope [{a}]{elem} has no pinned AME2020 mass in r004-abinitio"),
                "Use a supported stable nuclide or provide override_mass_da explicitly.",
            ));
        }
    }
    Ok(out)
}

const fn default_most_abundant_mass_number(z: u8) -> Option<u16> {
    match z {
        1 => Some(1),
        2 => Some(4),
        3 => Some(7),
        4 => Some(9),
        5 => Some(11),
        6 => Some(12),
        7 => Some(14),
        8 => Some(16),
        9 => Some(19),
        10 => Some(20),
        11 => Some(23),
        12 => Some(24),
        13 => Some(27),
        14 => Some(28),
        15 => Some(31),
        16 => Some(32),
        17 => Some(35),
        18 => Some(40),
        _ => None,
    }
}

/// Attributed IUPAC AME2020 atomic masses [Da] (Huang et al., *Chin. Phys. C* 45, 030002, 2021)
/// for `H..Ar` isotopes outside `fchem-elements`'s M0 `H/C/N/O` nuclide file.
const fn fallback_ame2020_nuclide_mass_da(z: u8, a: u16) -> Option<f64> {
    match (z, a) {
        (1, 3) => Some(3.016_049_281_320),
        (2, 3) => Some(3.016_029_321_967),
        (2, 4) => Some(4.002_603_254_130),
        (3, 6) => Some(6.015_122_887_42),
        (3, 7) => Some(7.016_003_434_26),
        (4, 9) => Some(9.012_183_062),
        (5, 10) => Some(10.012_936_862),
        (5, 11) => Some(11.009_305_167),
        (9, 19) => Some(18.998_403_162_067),
        (10, 20) => Some(19.992_440_176_17),
        (11, 23) => Some(22.989_769_281_95),
        (12, 24) => Some(23.985_041_697),
        (13, 27) => Some(26.981_538_408),
        (14, 28) => Some(27.976_926_534_42),
        (15, 31) => Some(30.973_761_997_68),
        (16, 32) => Some(31.972_071_174_41),
        (16, 34) => Some(33.967_867_012),
        (17, 35) => Some(34.968_852_694),
        (17, 37) => Some(36.965_902_573),
        (18, 40) => Some(39.962_383_123_77),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// High-level analytic gradient entry points
// ---------------------------------------------------------------------------

/// Compute single-point SCF/DFT energy AND exact analytic nuclear gradient for `atoms`.
pub fn compute_energy_and_gradient(
    atoms: &[(u8, [f64; 3])],
    spec: &QmEngineSpec,
) -> Result<GradientResult, ScfError> {
    let basis = build_molecular_basis(spec.basis, spec.angular_override, atoms).map_err(|e| {
        ScfError::new(e.code, e.message, e.remediation)
    })?;
    match spec.method {
        QuantumMethodSpec::Hf(cfg) => {
            let one_e = compute_1e_integrals(&basis, atoms, cfg.dipole_origin_bohr)?;
            let eri = EriEngine::build(&basis, cfg.eri_config)?;
            let scf = run_scf_with_integrals(&basis, atoms, &one_e, &eri, &cfg)?;
            compute_scf_gradient(&basis, atoms, &one_e, &scf, &spec.grad_options)
        }
        QuantumMethodSpec::Dft(cfg) => {
            let one_e = compute_1e_integrals(&basis, atoms, cfg.dipole_origin_bohr)?;
            let eri = EriEngine::build(&basis, cfg.eri_config)?;
            let grid = build_molecular_grid(
                atoms,
                cfg.grid_preset,
                cfg.radial_scheme,
                cfg.grid_prune_tol,
            )?;
            let dft = run_dft_with_integrals(&basis, atoms, &one_e, &eri, &grid, &cfg)?;
            compute_dft_gradient_with_d3(
                &basis,
                atoms,
                &one_e,
                &grid,
                &dft,
                &cfg,
                spec.custom_d3bj_table.as_ref(),
                &spec.grad_options,
            )
        }
    }
}

/// Compute exact analytic RHF or UHF nuclear gradient from a converged [`ScfResult`].
pub fn compute_scf_gradient(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    scf: &ScfResult,
    opts: &GradOptions,
) -> Result<GradientResult, ScfError> {
    validate_grad_inputs(basis, atoms, one_e, scf.n_ao, opts)?;
    if !scf.converged {
        return Err(ScfError::new(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            "cannot compute analytic gradient from unconverged SCF wavefunction",
            "Converge SCF tightly before invoking compute_scf_gradient.",
        ));
    }
    let w_mat = build_energy_weighted_density(
        matches!(scf.method, ScfMethod::Rhf),
        scf.n_ao,
        scf.n_mo,
        scf.n_alpha,
        scf.n_beta,
        &scf.eps_alpha,
        &scf.eps_beta,
        &scf.c_alpha,
        &scf.c_beta,
        &scf.p_alpha,
        &scf.p_beta,
        &one_e.overlap,
    );
    let g_nn = nuclear_repulsion_gradient(atoms)?;
    let (g_kin, g_v_basis, g_v_hf, g_pulay) =
        one_electron_gradients(basis, atoms, &scf.p_total, &w_mat, opts.one_e_pair_tol)?;
    let g_2e = two_electron_gradient(
        basis,
        atoms.len(),
        &scf.p_total,
        &scf.p_alpha,
        &scf.p_beta,
        1.0,
        opts,
    )?;
    let n_atoms = atoms.len();
    let zeros = vec![[0.0_f64; 3]; n_atoms];
    let components = GradientComponents {
        nuclear_repulsion: g_nn,
        kinetic: g_kin,
        nuclear_attraction_basis: g_v_basis,
        nuclear_attraction_hf: g_v_hf,
        pulay_overlap: g_pulay,
        two_electron: g_2e,
        xc_ao_and_grid: zeros.clone(),
        xc_becke_weight: zeros.clone(),
        d3bj_dispersion: zeros,
    };
    Ok(finalize_gradient_result(
        atoms,
        scf.method.as_str().to_owned(),
        scf.total_energy_eh,
        components,
        opts,
        scf.iterations,
        scf.warnings.clone(),
    ))
}

/// Compute exact analytic RKS or UKS nuclear gradient (including Pulay, AO+moving-grid XC,
/// exact Becke quadrature weight derivatives, and optional D3(BJ)) from a converged [`DftResult`].
pub fn compute_dft_gradient(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    grid: &MolecularGrid,
    dft: &DftResult,
    cfg: &DftConfig,
    opts: &GradOptions,
) -> Result<GradientResult, ScfError> {
    compute_dft_gradient_with_d3(basis, atoms, one_e, grid, dft, cfg, None, opts)
}

/// Variant of [`compute_dft_gradient`] allowing an explicit [`D3BjTable`].
#[allow(clippy::too_many_arguments)]
pub fn compute_dft_gradient_with_d3(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    grid: &MolecularGrid,
    dft: &DftResult,
    cfg: &DftConfig,
    custom_d3: Option<&D3BjTable>,
    opts: &GradOptions,
) -> Result<GradientResult, ScfError> {
    validate_grad_inputs(basis, atoms, one_e, dft.n_ao, opts)?;
    if !dft.converged {
        return Err(ScfError::new(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            "cannot compute analytic gradient from unconverged Kohn-Sham DFT wavefunction",
            "Converge DFT tightly before invoking compute_dft_gradient.",
        ));
    }
    let is_restricted = matches!(dft.method, DftMethod::Rks);
    let w_mat = build_energy_weighted_density(
        is_restricted,
        dft.n_ao,
        dft.n_mo,
        dft.n_alpha,
        dft.n_beta,
        &dft.eps_alpha,
        &dft.eps_beta,
        &dft.c_alpha,
        &dft.c_beta,
        &dft.p_alpha,
        &dft.p_beta,
        &one_e.overlap,
    );
    let g_nn = nuclear_repulsion_gradient(atoms)?;
    let (g_kin, g_v_basis, g_v_hf, g_pulay) =
        one_electron_gradients(basis, atoms, &dft.p_total, &w_mat, opts.one_e_pair_tol)?;
    let c_hf = dft.functional.hf_exchange_frac();
    let g_2e = two_electron_gradient(
        basis,
        atoms.len(),
        &dft.p_total,
        &dft.p_alpha,
        &dft.p_beta,
        c_hf,
        opts,
    )?;
    let (g_xc_ao, g_xc_becke) = xc_nuclear_gradient(
        basis,
        atoms,
        grid,
        dft.functional,
        is_restricted,
        &dft.p_alpha,
        &dft.p_beta,
        opts,
    )?;
    let g_d3 = if cfg.d3bj {
        let owned_default;
        let table = match custom_d3 {
            Some(t) => t,
            None => {
                let damping = match dft.functional {
                    XcFunctional::Pbe => D3BjDamping::PBE,
                    XcFunctional::Pbe0 => D3BjDamping::PBE0,
                    XcFunctional::Svwn5 => {
                        return Err(ScfError::new(
                            "FCHEM-RUNG-OUT-OF-DOMAIN",
                            "D3(BJ) dispersion damping is not defined for SVWN5",
                            "Use PBE or PBE0 when enabling d3bj.",
                        ));
                    }
                };
                owned_default = D3BjTable::default_h_ar(damping);
                &owned_default
            }
        };
        compute_d3bj(atoms, table)?.gradient_eh_per_bohr
    } else {
        vec![[0.0_f64; 3]; atoms.len()]
    };

    let mut warnings = dft.warnings.clone();
    if !opts.include_becke_weight_grad {
        warnings.push(
            "ABLATION MODE: Becke quadrature weight derivatives disabled (forces omit ∂w_g/∂R_A)."
                .to_owned(),
        );
    }
    if !opts.include_moving_grid_term {
        warnings.push(
            "ABLATION MODE: JGP rigid-host moving-grid translational term disabled.".to_owned(),
        );
    }
    let components = GradientComponents {
        nuclear_repulsion: g_nn,
        kinetic: g_kin,
        nuclear_attraction_basis: g_v_basis,
        nuclear_attraction_hf: g_v_hf,
        pulay_overlap: g_pulay,
        two_electron: g_2e,
        xc_ao_and_grid: g_xc_ao,
        xc_becke_weight: g_xc_becke,
        d3bj_dispersion: g_d3,
    };
    let d3_tag = if cfg.d3bj { "-d3bj" } else { "" };
    let label = format!("{}-{}{d3_tag}", dft.method.as_str(), dft.functional.as_str());
    Ok(finalize_gradient_result(
        atoms,
        label,
        dft.total_energy_eh,
        components,
        opts,
        dft.iterations,
        warnings,
    ))
}

fn validate_grad_inputs(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    one_e: &OneElectronIntegrals,
    wf_n_ao: usize,
    opts: &GradOptions,
) -> Result<(), ScfError> {
    if atoms.is_empty() {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "cannot compute nuclear gradient for empty atom list",
            "Provide at least one atom.",
        ));
    }
    if basis.n_ao != wf_n_ao || one_e.n_ao != basis.n_ao {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!(
                "basis/integral/wavefunction n_ao mismatch: basis={}, one_e={}, wf={wf_n_ao}",
                basis.n_ao, one_e.n_ao
            ),
            "Pass matching basis, 1e integrals, and converged SCF/DFT result.",
        ));
    }
    if one_e.overlap.len() != basis.n_ao * basis.n_ao {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!(
                "overlap slice length {} != n_ao^2 ({})",
                one_e.overlap.len(),
                basis.n_ao * basis.n_ao
            ),
            "Pass matching 1e integrals rebuilt for this basis.",
        ));
    }
    if opts.n_threads == 0 || opts.n_threads > MAX_THREADS {
        return Err(ScfError::new(
            "FCHEM-RUNG-BUDGET",
            format!("n_threads={} outside RULE 1.1 envelope 1..={MAX_THREADS}", opts.n_threads),
            "Set grad_options.n_threads in 1..=8.",
        ));
    }
    for (name, tol) in [
        ("one_e_pair_tol", opts.one_e_pair_tol),
        ("two_e_pair_tol", opts.two_e_pair_tol),
        ("hermite_coeff_tol", opts.hermite_coeff_tol),
        ("schwarz_grad_tol", opts.schwarz_grad_tol),
    ] {
        if !tol.is_finite() || tol < 0.0 {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("grad_options.{name}={tol} must be finite and non-negative"),
                "Provide non-negative finite screening tolerances.",
            ));
        }
    }
    for (i, &(_, r)) in atoms.iter().enumerate() {
        if !r.iter().all(|v| v.is_finite()) {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("atom {i} has non-finite Bohr coordinate"),
                "Supply finite Bohr coordinates.",
            ));
        }
    }
    validate_basis_shells(basis)?;
    for sh in &basis.shells {
        if sh.atom_index >= atoms.len() {
            return Err(ScfError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!("shell atom_index {} out of bounds for {} atoms", sh.atom_index, atoms.len()),
                "Rebuild MolecularBasis from the matching atom slice.",
            ));
        }
        let n_fn = sh.shell.n_functions();
        if sh.ao_offset.checked_add(n_fn).is_none_or(|end| end > basis.n_ao) {
            return Err(ScfError::new(
                "FCHEM-RUNG-OUT-OF-DOMAIN",
                format!(
                    "shell ao range {}..+{} exceeds n_ao={}",
                    sh.ao_offset, n_fn, basis.n_ao
                ),
                "Rebuild MolecularBasis from a consistent shell layout.",
            ));
        }
    }
    Ok(())
}

fn finalize_gradient_result(
    atoms: &[(u8, [f64; 3])],
    method_label: String,
    total_energy_eh: f64,
    c: GradientComponents,
    opts: &GradOptions,
    scf_iterations: usize,
    warnings: Vec<String>,
) -> GradientResult {
    let n = atoms.len();
    let mut total = vec![[0.0_f64; 3]; n];
    let mut sum_f = [0.0_f64; 3];
    let mut torque = [0.0_f64; 3];
    let mut max_abs = 0.0_f64;
    let mut sum_sq = 0.0_f64;

    for a in 0..n {
        let r = atoms[a].1;
        for k in 0..3 {
            let g = c.nuclear_repulsion[a][k]
                + c.kinetic[a][k]
                + c.nuclear_attraction_basis[a][k]
                + c.nuclear_attraction_hf[a][k]
                + c.pulay_overlap[a][k]
                + c.two_electron[a][k]
                + c.xc_ao_and_grid[a][k]
                + c.xc_becke_weight[a][k]
                + c.d3bj_dispersion[a][k];
            total[a][k] = g;
            sum_f[k] += g;
            let ag = g.abs();
            if ag > max_abs {
                max_abs = ag;
            }
            sum_sq += g * g;
        }
        let g = total[a];
        torque[0] += r[1] * g[2] - r[2] * g[1];
        torque[1] += r[2] * g[0] - r[0] * g[2];
        torque[2] += r[0] * g[1] - r[1] * g[0];
    }

    let tnorm = (sum_f[0] * sum_f[0] + sum_f[1] * sum_f[1] + sum_f[2] * sum_f[2]).sqrt();
    let rnorm = (torque[0] * torque[0] + torque[1] * torque[1] + torque[2] * torque[2]).sqrt();
    let rms = if n > 0 {
        (sum_sq / (3 * n) as f64).sqrt()
    } else {
        0.0
    };

    GradientResult {
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        method_label,
        total_energy_eh,
        total,
        components: c,
        translational_sum_norm: tnorm,
        rotational_torque_norm: rnorm,
        max_abs_component: max_abs,
        rms_component: rms,
        include_becke_weight_grad: opts.include_becke_weight_grad,
        include_moving_grid_term: opts.include_moving_grid_term,
        scf_iterations,
        warnings,
    }
}

// ---------------------------------------------------------------------------
// Pulay energy-weighted density matrix W (with non-Aufbau projection safety)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn build_energy_weighted_density(
    is_restricted: bool,
    n_ao: usize,
    n_mo: usize,
    n_alpha: usize,
    n_beta: usize,
    eps_a: &[f64],
    eps_b: &[f64],
    c_a: &[f64],
    c_b: &[f64],
    p_a: &[f64],
    p_b: &[f64],
    overlap: &[f64],
) -> Vec<f64> {
    if is_restricted {
        let mut wa = spin_energy_weighted_density(n_ao, n_mo, n_alpha, eps_a, c_a, p_a, overlap);
        // Restricted closed-shell: P_tot = 2 C_occ C_occ^T => W = 2 sum_{i=1}^{n_occ} eps_i C_i C_i^T.
        for v in &mut wa {
            *v *= 2.0;
        }
        wa
    } else {
        let mut wa = spin_energy_weighted_density(n_ao, n_mo, n_alpha, eps_a, c_a, p_a, overlap);
        if n_beta > 0 {
            let wb = spin_energy_weighted_density(n_ao, n_mo, n_beta, eps_b, c_b, p_b, overlap);
            for (dst, src) in wa.iter_mut().zip(wb.iter()) {
                *dst += *src;
            }
        }
        wa
    }
}

fn spin_energy_weighted_density(
    n_ao: usize,
    n_mo: usize,
    n_occ: usize,
    eps: &[f64],
    c_mat: &[f64],
    p_spin: &[f64],
    overlap: &[f64],
) -> Vec<f64> {
    let mut w = vec![0.0_f64; n_ao * n_ao];
    if n_occ == 0 || n_ao == 0 || n_mo == 0 {
        return w;
    }
    // Check whether lowest n_occ canonical MOs reproduce p_spin; if a stationary state is
    // non-Aufbau (e.g. level-shifted degenerate open-shell), pick occupied MOs by S*P*S overlap.
    let mut max_diff = 0.0_f64;
    for u in 0..n_ao {
        let row_c = u * n_mo;
        for v in u..n_ao {
            let row_cv = v * n_mo;
            let mut sum = 0.0_f64;
            for i in 0..n_occ {
                sum += c_mat[row_c + i] * c_mat[row_cv + i];
            }
            let d = (sum - p_spin[u * n_ao + v]).abs();
            if d > max_diff {
                max_diff = d;
            }
        }
    }

    let occ_indices: Vec<usize> = if max_diff < 1.0e-5 {
        (0..n_occ).collect()
    } else {
        // Compute occ_k = c_k^T S P_spin S c_k and select top n_occ modes.
        let mut sp = vec![0.0_f64; n_ao * n_ao];
        for i in 0..n_ao {
            for k in 0..n_ao {
                let sik = overlap[i * n_ao + k];
                if sik == 0.0 {
                    continue;
                }
                for j in 0..n_ao {
                    sp[i * n_ao + j] += sik * p_spin[k * n_ao + j];
                }
            }
        }
        let mut sps = vec![0.0_f64; n_ao * n_ao];
        for i in 0..n_ao {
            for k in 0..n_ao {
                let spik = sp[i * n_ao + k];
                if spik == 0.0 {
                    continue;
                }
                for j in 0..n_ao {
                    sps[i * n_ao + j] += spik * overlap[k * n_ao + j];
                }
            }
        }
        let mut scored: Vec<(usize, f64)> = (0..n_mo)
            .map(|m| {
                let mut val = 0.0_f64;
                for u in 0..n_ao {
                    let cu = c_mat[u * n_mo + m];
                    let mut tmp = 0.0_f64;
                    for v in 0..n_ao {
                        tmp += sps[u * n_ao + v] * c_mat[v * n_mo + m];
                    }
                    val += cu * tmp;
                }
                (m, val)
            })
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        scored.into_iter().take(n_occ).map(|(m, _)| m).collect()
    };

    for u in 0..n_ao {
        let ru = u * n_mo;
        for v in u..n_ao {
            let rv = v * n_mo;
            let mut sum = 0.0_f64;
            for &m in &occ_indices {
                sum += eps[m] * c_mat[ru + m] * c_mat[rv + m];
            }
            w[u * n_ao + v] = sum;
            w[v * n_ao + u] = sum;
        }
    }
    w
}

// ---------------------------------------------------------------------------
// Shell transform helper (Cartesian <-> Spherical d)
// ---------------------------------------------------------------------------

fn shell_cart_to_ao(ash: &AtomShell) -> Vec<Vec<f64>> {
    let l = ash.shell.angular_momentum;
    if l == 2 && ash.shell.angular_convention == AngularConvention::Sph {
        cart_to_sph_d().iter().map(|r| r.to_vec()).collect()
    } else {
        let nc = cart_powers(l).len();
        (0..nc)
            .map(|i| {
                let mut row = vec![0.0_f64; nc];
                row[i] = 1.0;
                row
            })
            .collect()
    }
}

/// Transform AO-basis block `M_ao[off_a..off_a+na, off_b..off_b+nb]` back to Cartesian
/// primitive space `M_cart[ca, cb] = sum_{ia, ib} T_a[ia, ca] * M_ao[ia, ib] * T_b[ib, cb]`.
fn ao_block_to_cart(
    mat_ao: &[f64],
    n_ao: usize,
    off_a: usize,
    off_b: usize,
    ta: &[Vec<f64>],
    tb: &[Vec<f64>],
) -> Vec<f64> {
    let na = ta.len();
    let nb = tb.len();
    let nc_a = ta[0].len();
    let nc_b = tb[0].len();
    let mut out = vec![0.0_f64; nc_a * nc_b];
    for (ia, row_a) in ta.iter().enumerate().take(na) {
        let gi = off_a + ia;
        for (ib, row_b) in tb.iter().enumerate().take(nb) {
            let mval = mat_ao[gi * n_ao + (off_b + ib)];
            if mval == 0.0 {
                continue;
            }
            for (ca, &wa) in row_a.iter().enumerate() {
                if wa == 0.0 {
                    continue;
                }
                let wma = mval * wa;
                let dst_row = ca * nc_b;
                for (cb, &wb) in row_b.iter().enumerate() {
                    if wb != 0.0 {
                        out[dst_row + cb] += wma * wb;
                    }
                }
            }
        }
    }
    out
}

#[inline]
fn hermite_da(e: &HermiteE1d, i: usize, j: usize, t: usize, alpha: f64) -> f64 {
    let mut val = 2.0 * alpha * e.get(i + 1, j, t);
    if i > 0 && t <= (i - 1) + j {
        val -= (i as f64) * e.get(i - 1, j, t);
    }
    val
}

#[inline]
fn kinetic_1d(e: &HermiteE1d, i: usize, j: usize, beta: f64) -> f64 {
    let mut val = beta * (2 * j + 1) as f64 * e.get(i, j, 0) - 2.0 * beta * beta * e.get(i, j + 2, 0);
    if j >= 2 {
        val -= 0.5 * (j * (j - 1)) as f64 * e.get(i, j - 2, 0);
    }
    val
}

#[inline]
fn kinetic_1d_da(e: &HermiteE1d, i: usize, j: usize, alpha: f64, beta: f64) -> f64 {
    let mut val = 2.0 * alpha * kinetic_1d(e, i + 1, j, beta);
    if i > 0 {
        val -= (i as f64) * kinetic_1d(e, i - 1, j, beta);
    }
    val
}

// ---------------------------------------------------------------------------
// Nuclear-nuclear Coulomb repulsion gradient
// ---------------------------------------------------------------------------

/// Compute exact nuclear-nuclear repulsion gradient `∂V_nn / ∂R_A` [E_h / a_0].
pub fn nuclear_repulsion_gradient(atoms: &[(u8, [f64; 3])]) -> Result<Vec<[f64; 3]>, ScfError> {
    let n = atoms.len();
    let mut g = vec![[0.0_f64; 3]; n];
    for i in 0..n {
        let (zi, ri) = atoms[i];
        for j in (i + 1)..n {
            let (zj, rj) = atoms[j];
            let dx = ri[0] - rj[0];
            let dy = ri[1] - rj[1];
            let dz = ri[2] - rj[2];
            let r2 = dx * dx + dy * dy + dz * dz;
            if r2 < 1.0e-20 {
                return Err(ScfError::new(
                    "FCHEM-RUNG-OUT-OF-DOMAIN",
                    format!("overlapping nuclei ({i}, {j}): r={:.3e} Bohr", r2.sqrt()),
                    "Separate coincident atoms before computing nuclear gradients.",
                ));
            }
            let r = r2.sqrt();
            let scale = -f64::from(zi) * f64::from(zj) / (r2 * r);
            let fx = scale * dx;
            let fy = scale * dy;
            let fz = scale * dz;
            g[i][0] += fx;
            g[i][1] += fy;
            g[i][2] += fz;
            g[j][0] -= fx;
            g[j][1] -= fy;
            g[j][2] -= fz;
        }
    }
    Ok(g)
}

// ---------------------------------------------------------------------------
// 1-electron gradients: T, V (basis + Hellmann-Feynman), Pulay -tr(W dS)
// ---------------------------------------------------------------------------

type OneEGradTuple = (Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<[f64; 3]>, Vec<[f64; 3]>);

fn one_electron_gradients(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    p_tot: &[f64],
    w_mat: &[f64],
    pair_tol: f64,
) -> Result<OneEGradTuple, ScfError> {
    let n_atoms = atoms.len();
    let n_ao = basis.n_ao;
    let n_sh = basis.shells.len();
    let mut g_kin = vec![[0.0_f64; 3]; n_atoms];
    let mut g_v_basis = vec![[0.0_f64; 3]; n_atoms];
    let mut g_v_hf = vec![[0.0_f64; 3]; n_atoms];
    let mut g_pulay = vec![[0.0_f64; 3]; n_atoms];

    let powers: Vec<Vec<[usize; 3]>> = basis
        .shells
        .iter()
        .map(|s| cart_powers(s.shell.angular_momentum))
        .collect();
    let transforms: Vec<Vec<Vec<f64>>> = basis.shells.iter().map(shell_cart_to_ao).collect();
    let mut r_buf = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
    let mut r_nuc_sum = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];

    for sa in 0..n_sh {
        let sha = &basis.shells[sa];
        let la = sha.shell.angular_momentum;
        let atom_a = sha.atom_index;
        let ra = sha.center_bohr;

        for sb in 0..=sa {
            let shb = &basis.shells[sb];
            let lb = shb.shell.angular_momentum;
            let atom_b = shb.atom_index;
            let rb = shb.center_bohr;
            let nc_b = powers[sb].len();
            let same_atom = atom_a == atom_b;
            let mult = if sa == sb { 1.0 } else { 2.0 };

            let p_cart = ao_block_to_cart(
                p_tot,
                n_ao,
                sha.ao_offset,
                shb.ao_offset,
                &transforms[sa],
                &transforms[sb],
            );
            let w_cart = if same_atom {
                Vec::new()
            } else {
                ao_block_to_cart(
                    w_mat,
                    n_ao,
                    sha.ao_offset,
                    shb.ao_offset,
                    &transforms[sa],
                    &transforms[sb],
                )
            };

            let q_ab = [ra[0] - rb[0], ra[1] - rb[1], ra[2] - rb[2]];
            let r_ab2 = q_ab[0] * q_ab[0] + q_ab[1] * q_ab[1] + q_ab[2] * q_ab[2];
            let l_sum = la + lb;
            let l_nuc = l_sum + 1;
            let r_stride = l_nuc + 1;
            let r_stride2 = r_stride * r_stride;
            let r_len = r_stride * r_stride * r_stride;

            for pa in 0..sha.shell.n_primitives() {
                let alpha = sha.shell.exponents[pa];
                for pb in 0..shb.shell.n_primitives() {
                    let beta = shb.shell.exponents[pb];
                    let p = alpha + beta;
                    let mu = (alpha * beta) / p;
                    if (-mu * r_ab2).exp() < pair_tol {
                        continue;
                    }
                    let inv_p = 1.0 / p;
                    let center_p = [
                        (alpha * ra[0] + beta * rb[0]) * inv_p,
                        (alpha * ra[1] + beta * rb[1]) * inv_p,
                        (alpha * ra[2] + beta * rb[2]) * inv_p,
                    ];
                    let max_i = if same_atom { la } else { la + 1 };
                    let max_j = if same_atom { lb } else { lb + 2 };
                    let ex = HermiteE1d::compute(max_i, max_j, alpha, beta, q_ab[0]);
                    let ey = HermiteE1d::compute(max_i, max_j, alpha, beta, q_ab[1]);
                    let ez = HermiteE1d::compute(max_i, max_j, alpha, beta, q_ab[2]);

                    let sqrt_pi_p = (PI * inv_p).sqrt();
                    let pref_ovlp = mult * sqrt_pi_p * sqrt_pi_p * sqrt_pi_p;
                    let pref_nuc = mult * 2.0 * PI * inv_p;

                    // Pre-contract undifferentiated Hermite density D_{t,u,v} for Hellmann-Feynman
                    // (and also accumulate S/T derivatives when atom_a != atom_b).
                    let h_stride = l_sum + 1;
                    let h_stride2 = h_stride * h_stride;
                    let mut d_herm = [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
                    let mut dt_a = [0.0_f64; 3];
                    let mut ds_a = [0.0_f64; 3];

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
                            let p_val = cab * p_cart[cell];

                            if !same_atom {
                                let w_val = cab * w_cart[cell];
                                let sx0 = ex.get(ax, bx, 0);
                                let sy0 = ey.get(ay, by, 0);
                                let sz0 = ez.get(az, bz, 0);
                                let dsx = hermite_da(&ex, ax, bx, 0, alpha);
                                let dsy = hermite_da(&ey, ay, by, 0, alpha);
                                let dsz = hermite_da(&ez, az, bz, 0, alpha);

                                ds_a[0] += w_val * dsx * sy0 * sz0;
                                ds_a[1] += w_val * sx0 * dsy * sz0;
                                ds_a[2] += w_val * sx0 * sy0 * dsz;

                                let tx0 = kinetic_1d(&ex, ax, bx, beta);
                                let ty0 = kinetic_1d(&ey, ay, by, beta);
                                let tz0 = kinetic_1d(&ez, az, bz, beta);
                                let dtx = kinetic_1d_da(&ex, ax, bx, alpha, beta);
                                let dty = kinetic_1d_da(&ey, ay, by, alpha, beta);
                                let dtz = kinetic_1d_da(&ez, az, bz, alpha, beta);

                                dt_a[0] += p_val * (dtx * sy0 * sz0 + dsx * ty0 * sz0 + dsx * sy0 * tz0);
                                dt_a[1] += p_val * (tx0 * dsy * sz0 + sx0 * dty * sz0 + sx0 * dsy * tz0);
                                dt_a[2] += p_val * (tx0 * sy0 * dsz + sx0 * ty0 * dsz + sx0 * sy0 * dtz);
                            }

                            if p_val == 0.0 {
                                continue;
                            }
                            for t in 0..=(ax + bx) {
                                let et = p_val * ex.get(ax, bx, t);
                                if et == 0.0 {
                                    continue;
                                }
                                let t_off = t * h_stride2;
                                for u in 0..=(ay + by) {
                                    let etu = et * ey.get(ay, by, u);
                                    if etu == 0.0 {
                                        continue;
                                    }
                                    let tu_off = t_off + u * h_stride;
                                    for v in 0..=(az + bz) {
                                        let ev = ez.get(az, bz, v);
                                        if ev != 0.0 {
                                            d_herm[tu_off + v] += etu * ev;
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !same_atom {
                        for k in 0..3 {
                            let tk = pref_ovlp * dt_a[k];
                            g_kin[atom_a][k] += tk;
                            g_kin[atom_b][k] -= tk;
                            // Pulay term is -tr(W ∂S / ∂R_A).
                            let pk = -pref_ovlp * ds_a[k];
                            g_pulay[atom_a][k] += pk;
                            g_pulay[atom_b][k] -= pk;
                        }
                    }

                    // Hellmann-Feynman nuclear derivative ∂(-Z_C R_{tuv})/∂R_C = +Z_C R_{t+1,u,v}.
                    // Also accumulate r_nuc_sum = sum_C (-Z_C R_{tuv}^0) when atom_a != atom_b.
                    if !same_atom {
                        r_nuc_sum[..r_len].fill(0.0);
                    }
                    let mut sum_hf_pair = [0.0_f64; 3];
                    for (ic, &(zc, rc)) in atoms.iter().enumerate() {
                        if zc == 0 {
                            continue;
                        }
                        if same_atom && ic == atom_a {
                            continue;
                        }
                        let pc = [
                            center_p[0] - rc[0],
                            center_p[1] - rc[1],
                            center_p[2] - rc[2],
                        ];
                        hermite_coulomb_r0(l_nuc, p, pc, &mut r_buf)?;
                        let zf = f64::from(zc);
                        if !same_atom {
                            let neg_z = -zf;
                            for (dst, &rv) in r_nuc_sum[..r_len].iter_mut().zip(&r_buf[..r_len]) {
                                *dst += neg_z * rv;
                            }
                        }
                        let mut hx = 0.0_f64;
                        let mut hy = 0.0_f64;
                        let mut hz = 0.0_f64;
                        for t in 0..=l_sum {
                            let ht = t * h_stride2;
                            let rt = t * r_stride2;
                            for u in 0..=(l_sum - t) {
                                let htu = ht + u * h_stride;
                                let rtu = rt + u * r_stride;
                                for v in 0..=(l_sum - t - u) {
                                    let d = d_herm[htu + v];
                                    if d != 0.0 {
                                        let base = rtu + v;
                                        hx += d * r_buf[base + r_stride2];
                                        hy += d * r_buf[base + r_stride];
                                        hz += d * r_buf[base + 1];
                                    }
                                }
                            }
                        }
                        let sc = pref_nuc * zf;
                        let gx = sc * hx;
                        let gy = sc * hy;
                        let gz = sc * hz;
                        g_v_hf[ic][0] += gx;
                        g_v_hf[ic][1] += gy;
                        g_v_hf[ic][2] += gz;
                        sum_hf_pair[0] += gx;
                        sum_hf_pair[1] += gy;
                        sum_hf_pair[2] += gz;
                    }

                    if same_atom {
                        // Translational invariance: ∂V/∂R_A = -sum_{C != A} ∂V/∂R_C.
                        for k in 0..3 {
                            g_v_basis[atom_a][k] -= sum_hf_pair[k];
                        }
                    } else {
                        // Compute basis-center A derivative ∂V/∂A and recover ∂V/∂B = -(∂V/∂A + sum_C ∂V/∂R_C).
                        let mut dv_a = [0.0_f64; 3];
                        for (ia, &[ax, ay, az]) in powers[sa].iter().enumerate() {
                            let ca = sha.shell.effective_cart_coeff(pa, ax, ay, az);
                            if ca == 0.0 {
                                continue;
                            }
                            for (ib, &[bx, by, bz]) in powers[sb].iter().enumerate() {
                                let cb = shb.shell.effective_cart_coeff(pb, bx, by, bz);
                                let p_val = ca * cb * p_cart[ia * nc_b + ib];
                                if p_val == 0.0 {
                                    continue;
                                }
                                // x derivative (t up to ax + bx + 1)
                                let mut vx = 0.0_f64;
                                for t in 0..=(ax + bx + 1) {
                                    let det = hermite_da(&ex, ax, bx, t, alpha);
                                    if det == 0.0 {
                                        continue;
                                    }
                                    let rt = t * r_stride2;
                                    for u in 0..=(ay + by) {
                                        let detu = det * ey.get(ay, by, u);
                                        if detu == 0.0 {
                                            continue;
                                        }
                                        let rtu = rt + u * r_stride;
                                        for v in 0..=(az + bz) {
                                            let ev = ez.get(az, bz, v);
                                            if ev != 0.0 {
                                                vx += detu * ev * r_nuc_sum[rtu + v];
                                            }
                                        }
                                    }
                                }
                                // y derivative (u up to ay + by + 1)
                                let mut vy = 0.0_f64;
                                for t in 0..=(ax + bx) {
                                    let et = ex.get(ax, bx, t);
                                    if et == 0.0 {
                                        continue;
                                    }
                                    let rt = t * r_stride2;
                                    for u in 0..=(ay + by + 1) {
                                        let deu = et * hermite_da(&ey, ay, by, u, alpha);
                                        if deu == 0.0 {
                                            continue;
                                        }
                                        let rtu = rt + u * r_stride;
                                        for v in 0..=(az + bz) {
                                            let ev = ez.get(az, bz, v);
                                            if ev != 0.0 {
                                                vy += deu * ev * r_nuc_sum[rtu + v];
                                            }
                                        }
                                    }
                                }
                                // z derivative (v up to az + bz + 1)
                                let mut vz = 0.0_f64;
                                for t in 0..=(ax + bx) {
                                    let et = ex.get(ax, bx, t);
                                    if et == 0.0 {
                                        continue;
                                    }
                                    let rt = t * r_stride2;
                                    for u in 0..=(ay + by) {
                                        let etu = et * ey.get(ay, by, u);
                                        if etu == 0.0 {
                                            continue;
                                        }
                                        let rtu = rt + u * r_stride;
                                        for v in 0..=(az + bz + 1) {
                                            let dev = hermite_da(&ez, az, bz, v, alpha);
                                            if dev != 0.0 {
                                                vz += etu * dev * r_nuc_sum[rtu + v];
                                            }
                                        }
                                    }
                                }
                                dv_a[0] += p_val * vx;
                                dv_a[1] += p_val * vy;
                                dv_a[2] += p_val * vz;
                            }
                        }
                        for k in 0..3 {
                            let ga = pref_nuc * dv_a[k];
                            g_v_basis[atom_a][k] += ga;
                            g_v_basis[atom_b][k] -= ga + sum_hf_pair[k];
                        }
                    }
                }
            }
        }
    }

    Ok((g_kin, g_v_basis, g_v_hf, g_pulay))
}

// ---------------------------------------------------------------------------
// 2-electron ERI nuclear gradient via hoisted sparse Hermite contraction
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct SparseH {
    t: u8,
    u: u8,
    v: u8,
    coeff: f64,
}

#[derive(Clone, Debug)]
struct SparseHermiteBlock {
    terms: Vec<SparseH>,
    offsets: Vec<u32>,
}

#[derive(Clone, Debug)]
struct DerivPrimPair {
    p: f64,
    center: [f64; 3],
    bra_0: SparseHermiteBlock,
    ket_0: SparseHermiteBlock,
    /// Center-A derivative Hermite blocks `[dx, dy, dz]` (populated only when `atom_a != atom_b`).
    bra_da: Option<[SparseHermiteBlock; 3]>,
    ket_da: Option<[SparseHermiteBlock; 3]>,
}

#[derive(Clone, Debug)]
struct DerivShellPair {
    sa: usize,
    sb: usize,
    atom_a: usize,
    atom_b: usize,
    off_a: usize,
    off_b: usize,
    na: usize,
    nb: usize,
    l_sum: usize,
    /// Conservative upper bound on shell-pair Schwarz norm including `2 * max_alpha` derivative scale.
    q_grad_bound: f64,
    prims: Vec<DerivPrimPair>,
}

fn compress_hermite_grid(
    dense: &[f64],
    n_pair: usize,
    l_max: usize,
    tol: f64,
    apply_ket_sign: bool,
) -> SparseHermiteBlock {
    let stride = l_max + 1;
    let stride2 = stride * stride;
    let n_grid = stride * stride * stride;
    let mut terms = Vec::new();
    let mut offsets = Vec::with_capacity(n_pair + 1);
    offsets.push(0u32);
    for ab in 0..n_pair {
        let base = ab * n_grid;
        for t in 0..=l_max {
            for u in 0..=(l_max - t) {
                for v in 0..=(l_max - t - u) {
                    let c = dense[base + t * stride2 + u * stride + v];
                    if c.abs() >= tol {
                        let signed = if apply_ket_sign && (t + u + v) % 2 == 1 {
                            -c
                        } else {
                            c
                        };
                        terms.push(SparseH {
                            t: t as u8,
                            u: u as u8,
                            v: v as u8,
                            coeff: signed,
                        });
                    }
                }
            }
        }
        offsets.push(terms.len() as u32);
    }
    SparseHermiteBlock { terms, offsets }
}

fn build_deriv_shell_pairs(
    basis: &MolecularBasis,
    opts: &GradOptions,
) -> Result<Vec<DerivShellPair>, ScfError> {
    // Reuse exact Schwarz Q_shell bounds from integrals::build_shell_pairs.
    let eri_cfg = EriConfig {
        pair_exp_tol: opts.two_e_pair_tol,
        hermite_coeff_tol: opts.hermite_coeff_tol,
        ..EriConfig::default()
    };
    let (_, q_ao_mat) = crate::integrals::build_shell_pairs(basis, eri_cfg)?;
    let n_ao = basis.n_ao;
    let n_sh = basis.shells.len();
    let powers: Vec<Vec<[usize; 3]>> = basis
        .shells
        .iter()
        .map(|s| cart_powers(s.shell.angular_momentum))
        .collect();
    let transforms: Vec<Vec<Vec<f64>>> = basis.shells.iter().map(shell_cart_to_ao).collect();

    let mut pairs = Vec::new();
    for sa in 0..n_sh {
        let sha = &basis.shells[sa];
        let la = sha.shell.angular_momentum;
        let na = sha.shell.n_functions();
        let ra = sha.center_bohr;
        let ta = &transforms[sa];
        let max_alpha_a = sha
            .shell
            .exponents
            .iter()
            .copied()
            .fold(1.0_f64, f64::max);

        for sb in 0..=sa {
            let shb = &basis.shells[sb];
            let lb = shb.shell.angular_momentum;
            let nb = shb.shell.n_functions();
            let rb = shb.center_bohr;
            let tb = &transforms[sb];
            let same_atom = sha.atom_index == shb.atom_index;
            let max_alpha_b = shb
                .shell
                .exponents
                .iter()
                .copied()
                .fold(1.0_f64, f64::max);

            let mut q_max = 0.0_f64;
            for ia in 0..na {
                let gi = sha.ao_offset + ia;
                for ib in 0..nb {
                    let qv = q_ao_mat[gi * n_ao + (shb.ao_offset + ib)];
                    if qv > q_max {
                        q_max = qv;
                    }
                }
            }
            if q_max == 0.0 {
                continue;
            }
            // Conservative derivative inflation factor for Schwarz screening of core steep shells.
            let deriv_scale = (2.0 * max_alpha_a.max(max_alpha_b).sqrt() + (la + lb + 1) as f64).max(1.0);
            let q_grad_bound = q_max * deriv_scale;

            let q_ab = [ra[0] - rb[0], ra[1] - rb[1], ra[2] - rb[2]];
            let r_ab2 = q_ab[0] * q_ab[0] + q_ab[1] * q_ab[1] + q_ab[2] * q_ab[2];
            let l_sum = la + lb;
            let l_d = l_sum + 1;
            let s0 = l_sum + 1;
            let s02 = s0 * s0;
            let g0 = s0 * s0 * s0;
            let sd = l_d + 1;
            let sd2 = sd * sd;
            let gd = sd * sd * sd;
            let n_pair = na * nb;

            let mut prims = Vec::new();
            for pa in 0..sha.shell.n_primitives() {
                let alpha = sha.shell.exponents[pa];
                for pb in 0..shb.shell.n_primitives() {
                    let beta = shb.shell.exponents[pb];
                    let p = alpha + beta;
                    let mu = (alpha * beta) / p;
                    if (-mu * r_ab2).exp() < opts.two_e_pair_tol {
                        continue;
                    }
                    let inv_p = 1.0 / p;
                    let center = [
                        (alpha * ra[0] + beta * rb[0]) * inv_p,
                        (alpha * ra[1] + beta * rb[1]) * inv_p,
                        (alpha * ra[2] + beta * rb[2]) * inv_p,
                    ];
                    let max_i = if same_atom { la } else { la + 1 };
                    let ex = HermiteE1d::compute(max_i, lb, alpha, beta, q_ab[0]);
                    let ey = HermiteE1d::compute(max_i, lb, alpha, beta, q_ab[1]);
                    let ez = HermiteE1d::compute(max_i, lb, alpha, beta, q_ab[2]);

                    let mut dense0 = vec![0.0_f64; n_pair * g0];
                    let mut dense_dx = if same_atom { Vec::new() } else { vec![0.0_f64; n_pair * gd] };
                    let mut dense_dy = if same_atom { Vec::new() } else { vec![0.0_f64; n_pair * gd] };
                    let mut dense_dz = if same_atom { Vec::new() } else { vec![0.0_f64; n_pair * gd] };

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
                            for (ia, row_a) in ta.iter().enumerate().take(na) {
                                let wa = row_a[ca_i];
                                if wa == 0.0 {
                                    continue;
                                }
                                for (ib, row_b) in tb.iter().enumerate().take(nb) {
                                    let wb = row_b[cb_i];
                                    let w = cab * wa * wb;
                                    if w == 0.0 {
                                        continue;
                                    }
                                    let ab = ia * nb + ib;
                                    let b0 = ab * g0;
                                    for t in 0..=(ax + bx) {
                                        let et = w * ex.get(ax, bx, t);
                                        if et == 0.0 {
                                            continue;
                                        }
                                        let to = b0 + t * s02;
                                        for u in 0..=(ay + by) {
                                            let etu = et * ey.get(ay, by, u);
                                            if etu == 0.0 {
                                                continue;
                                            }
                                            let tuo = to + u * s0;
                                            for v in 0..=(az + bz) {
                                                let ev = ez.get(az, bz, v);
                                                if ev != 0.0 {
                                                    dense0[tuo + v] += etu * ev;
                                                }
                                            }
                                        }
                                    }
                                    if !same_atom {
                                        let bd = ab * gd;
                                        // dx
                                        for t in 0..=(ax + bx + 1) {
                                            let det = w * hermite_da(&ex, ax, bx, t, alpha);
                                            if det == 0.0 {
                                                continue;
                                            }
                                            let to = bd + t * sd2;
                                            for u in 0..=(ay + by) {
                                                let detu = det * ey.get(ay, by, u);
                                                if detu == 0.0 {
                                                    continue;
                                                }
                                                let tuo = to + u * sd;
                                                for v in 0..=(az + bz) {
                                                    let ev = ez.get(az, bz, v);
                                                    if ev != 0.0 {
                                                        dense_dx[tuo + v] += detu * ev;
                                                    }
                                                }
                                            }
                                        }
                                        // dy
                                        for t in 0..=(ax + bx) {
                                            let et = w * ex.get(ax, bx, t);
                                            if et == 0.0 {
                                                continue;
                                            }
                                            let to = bd + t * sd2;
                                            for u in 0..=(ay + by + 1) {
                                                let deu = et * hermite_da(&ey, ay, by, u, alpha);
                                                if deu == 0.0 {
                                                    continue;
                                                }
                                                let tuo = to + u * sd;
                                                for v in 0..=(az + bz) {
                                                    let ev = ez.get(az, bz, v);
                                                    if ev != 0.0 {
                                                        dense_dy[tuo + v] += deu * ev;
                                                    }
                                                }
                                            }
                                        }
                                        // dz
                                        for t in 0..=(ax + bx) {
                                            let et = w * ex.get(ax, bx, t);
                                            if et == 0.0 {
                                                continue;
                                            }
                                            let to = bd + t * sd2;
                                            for u in 0..=(ay + by) {
                                                let etu = et * ey.get(ay, by, u);
                                                if etu == 0.0 {
                                                    continue;
                                                }
                                                let tuo = to + u * sd;
                                                for v in 0..=(az + bz + 1) {
                                                    let dev = hermite_da(&ez, az, bz, v, alpha);
                                                    if dev != 0.0 {
                                                        dense_dz[tuo + v] += etu * dev;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    let tol = opts.hermite_coeff_tol;
                    let bra_0 = compress_hermite_grid(&dense0, n_pair, l_sum, tol, false);
                    let ket_0 = compress_hermite_grid(&dense0, n_pair, l_sum, tol, true);
                    let (bra_da, ket_da) = if same_atom {
                        (None, None)
                    } else {
                        (
                            Some([
                                compress_hermite_grid(&dense_dx, n_pair, l_d, tol, false),
                                compress_hermite_grid(&dense_dy, n_pair, l_d, tol, false),
                                compress_hermite_grid(&dense_dz, n_pair, l_d, tol, false),
                            ]),
                            Some([
                                compress_hermite_grid(&dense_dx, n_pair, l_d, tol, true),
                                compress_hermite_grid(&dense_dy, n_pair, l_d, tol, true),
                                compress_hermite_grid(&dense_dz, n_pair, l_d, tol, true),
                            ]),
                        )
                    };
                    if !bra_0.terms.is_empty()
                        || bra_da
                            .as_ref()
                            .is_some_and(|arr| arr.iter().any(|b| !b.terms.is_empty()))
                    {
                        prims.push(DerivPrimPair {
                            p,
                            center,
                            bra_0,
                            ket_0,
                            bra_da,
                            ket_da,
                        });
                    }
                }
            }

            if !prims.is_empty() {
                pairs.push(DerivShellPair {
                    sa,
                    sb,
                    atom_a: sha.atom_index,
                    atom_b: shb.atom_index,
                    off_a: sha.ao_offset,
                    off_b: shb.ao_offset,
                    na,
                    nb,
                    l_sum,
                    q_grad_bound,
                    prims,
                });
            }
        }
    }
    Ok(pairs)
}

fn hermite_map(l_max: usize) -> (Vec<u8>, Vec<(u8, u8, u8)>) {
    let s = l_max + 1;
    let s2 = s * s;
    let mut map = vec![u8::MAX; s * s * s];
    let mut triples = Vec::with_capacity((l_max + 1) * (l_max + 2) * (l_max + 3) / 6);
    for t in 0..=l_max {
        for u in 0..=(l_max - t) {
            for v in 0..=(l_max - t - u) {
                map[t * s2 + u * s + v] = triples.len() as u8;
                triples.push((t as u8, u as u8, v as u8));
            }
        }
    }
    (map, triples)
}

fn contract_bra_hermite(
    block: &SparseHermiteBlock,
    w_pair: &[f64],
    n_ab: usize,
    n_cd: usize,
    l_max: usize,
    b_map: &[u8],
    out: &mut [f64],
) {
    out.fill(0.0);
    let s = l_max + 1;
    let s2 = s * s;
    for ab in 0..n_ab {
        let bs = block.offsets[ab] as usize;
        let be = block.offsets[ab + 1] as usize;
        if bs == be {
            continue;
        }
        let w_row = &w_pair[ab * n_cd..(ab + 1) * n_cd];
        for h in &block.terms[bs..be] {
            let mb = b_map[(h.t as usize) * s2 + (h.u as usize) * s + (h.v as usize)] as usize;
            let dst = &mut out[mb * n_cd..(mb + 1) * n_cd];
            let c = h.coeff;
            for (d, &wv) in dst.iter_mut().zip(w_row.iter()) {
                *d += c * wv;
            }
        }
    }
}

fn two_electron_gradient(
    basis: &MolecularBasis,
    n_atoms: usize,
    p_tot: &[f64],
    p_alpha: &[f64],
    p_beta: &[f64],
    c_hf: f64,
    opts: &GradOptions,
) -> Result<Vec<[f64; 3]>, ScfError> {
    if n_atoms <= 1 {
        return Ok(vec![[0.0_f64; 3]; n_atoms]);
    }
    let pairs = build_deriv_shell_pairs(basis, opts)?;
    let n_pairs = pairs.len();
    let n_ao = basis.n_ao;
    let n_buckets = FIXED_GRAD_BUCKETS.min(n_pairs.max(1));
    let n_threads = opts.n_threads.clamp(1, MAX_THREADS).min(n_buckets.max(1));
    let two_pi_5_2 = 2.0 * PI * PI * PI.sqrt();
    let half_c_hf = 0.5 * c_hf;

    type HermiteIndexMap = (Vec<u8>, Vec<(u8, u8, u8)>);
    // Precompute maps for l_max = 0..=MAX_HERMITE_L+1.
    let maps: Vec<HermiteIndexMap> = (0..=6).map(hermite_map).collect();

    let eval_bucket = |bucket_id: usize| -> Result<Vec<[f64; 3]>, ScfError> {
        let mut g_local = vec![[0.0_f64; 3]; n_atoms];
        let mut r_buf =
            [0.0_f64; (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1) * (MAX_COULOMB_L + 1)];
        let mut w_pair = Vec::<f64>::new();
        let mut u_bra0 = Vec::<f64>::new();
        let mut u_brad_x = Vec::<f64>::new();
        let mut u_brad_y = Vec::<f64>::new();
        let mut u_brad_z = Vec::<f64>::new();
        let mut m_hk = Vec::<f64>::new();

        for i_ab in (bucket_id..n_pairs).step_by(n_buckets) {
            let bra = &pairs[i_ab];
            let m_ab = if bra.sa == bra.sb { 1.0 } else { 2.0 };
            let n_ab = bra.na * bra.nb;
            let diff_ab = bra.atom_a != bra.atom_b;
            let (b0_map, b0_triples) = &maps[bra.l_sum];
            let (bd_map, bd_triples) = &maps[bra.l_sum + 1];
            let n_hb0 = b0_triples.len();
            let n_hbd = bd_triples.len();

            for (i_cd, ket) in pairs.iter().enumerate().take(i_ab + 1) {
                if bra.atom_a == bra.atom_b
                    && bra.atom_a == ket.atom_a
                    && bra.atom_a == ket.atom_b
                {
                    continue;
                }
                let q_prod = bra.q_grad_bound * ket.q_grad_bound;
                if q_prod == 0.0 {
                    continue;
                }
                let l_tot_d = bra.l_sum + ket.l_sum + 1;
                if l_tot_d > MAX_COULOMB_L {
                    return Err(ScfError::new(
                        "FCHEM-RUNG-OUT-OF-DOMAIN",
                        format!(
                            "2e derivative quartet order l_tot+1={l_tot_d} exceeds MAX_COULOMB_L={MAX_COULOMB_L}"
                        ),
                        "Restrict basis angular momentum to d shells (L <= 2).",
                    ));
                }

                let m_cd = if ket.sa == ket.sb { 1.0 } else { 2.0 };
                let m_pair = if i_ab == i_cd { 1.0 } else { 2.0 };
                let factor = 0.5 * m_ab * m_cd * m_pair;
                let n_cd = ket.na * ket.nb;
                w_pair.resize(n_ab * n_cd, 0.0);

                let mut max_w = 0.0_f64;
                for ia in 0..bra.na {
                    let gi = bra.off_a + ia;
                    let row_i = gi * n_ao;
                    for ib in 0..bra.nb {
                        let gj = bra.off_b + ib;
                        let row_j = gj * n_ao;
                        let pij = p_tot[row_i + gj];
                        let ab_base = (ia * bra.nb + ib) * n_cd;
                        for ic in 0..ket.na {
                            let gk = ket.off_a + ic;
                            let row_k = gk * n_ao;
                            let paik = p_alpha[row_i + gk];
                            let pajk = p_alpha[row_j + gk];
                            let pbik = p_beta[row_i + gk];
                            let pbjk = p_beta[row_j + gk];
                            for id in 0..ket.nb {
                                let gl = ket.off_b + id;
                                let mut g2 = pij * p_tot[row_k + gl];
                                if c_hf != 0.0 {
                                    let exch = paik * p_alpha[row_j + gl]
                                        + p_alpha[row_i + gl] * pajk
                                        + pbik * p_beta[row_j + gl]
                                        + p_beta[row_i + gl] * pbjk;
                                    g2 -= half_c_hf * exch;
                                }
                                let w = factor * g2;
                                w_pair[ab_base + ic * ket.nb + id] = w;
                                let aw = w.abs();
                                if aw > max_w {
                                    max_w = aw;
                                }
                            }
                        }
                    }
                }
                if max_w * q_prod < opts.schwarz_grad_tol {
                    continue;
                }

                let diff_cd = ket.atom_a != ket.atom_b;
                let stride = l_tot_d + 1;
                let stride2 = stride * stride;
                let (k0_map, k0_triples) = &maps[ket.l_sum];
                let (kd_map, kd_triples) = &maps[ket.l_sum + 1];
                let n_hk0 = k0_triples.len();
                let n_hkd = kd_triples.len();
                let k0_s = ket.l_sum + 1;
                let k0_s2 = k0_s * k0_s;
                let kd_s = ket.l_sum + 2;
                let kd_s2 = kd_s * kd_s;

                u_bra0.resize(n_hb0 * n_cd, 0.0);
                if diff_ab {
                    u_brad_x.resize(n_hbd * n_cd, 0.0);
                    u_brad_y.resize(n_hbd * n_cd, 0.0);
                    u_brad_z.resize(n_hbd * n_cd, 0.0);
                }

                let mut gp = [0.0_f64; 3];
                let mut ga = [0.0_f64; 3];
                let mut gc = [0.0_f64; 3];

                for pb in &bra.prims {
                    contract_bra_hermite(
                        &pb.bra_0,
                        &w_pair,
                        n_ab,
                        n_cd,
                        bra.l_sum,
                        b0_map,
                        &mut u_bra0,
                    );
                    if let Some(ref bda) = pb.bra_da {
                        contract_bra_hermite(
                            &bda[0],
                            &w_pair,
                            n_ab,
                            n_cd,
                            bra.l_sum + 1,
                            bd_map,
                            &mut u_brad_x,
                        );
                        contract_bra_hermite(
                            &bda[1],
                            &w_pair,
                            n_ab,
                            n_cd,
                            bra.l_sum + 1,
                            bd_map,
                            &mut u_brad_y,
                        );
                        contract_bra_hermite(
                            &bda[2],
                            &w_pair,
                            n_ab,
                            n_cd,
                            bra.l_sum + 1,
                            bd_map,
                            &mut u_brad_z,
                        );
                    }

                    let p = pb.p;
                    let rp = pb.center;
                    for pk in &ket.prims {
                        let q = pk.p;
                        let rq = pk.center;
                        let pq_sum = p + q;
                        let alpha = (p * q) / pq_sum;
                        let pq = [rp[0] - rq[0], rp[1] - rq[1], rp[2] - rq[2]];
                        hermite_coulomb_r0(l_tot_d, alpha, pq, &mut r_buf)?;
                        let pref = two_pi_5_2 / (p * q * pq_sum.sqrt());

                        // 1. g_P = ∂(ab|cd)/∂P using (bra_0, ket_0) and shifted R[t+1,u,v] etc.
                        m_hk.resize(n_hb0 * n_hk0, 0.0);
                        m_hk.fill(0.0);
                        for cd in 0..n_cd {
                            let ks = pk.ket_0.offsets[cd] as usize;
                            let ke = pk.ket_0.offsets[cd + 1] as usize;
                            if ks == ke {
                                continue;
                            }
                            for mb in 0..n_hb0 {
                                let uv = u_bra0[mb * n_cd + cd];
                                if uv == 0.0 {
                                    continue;
                                }
                                let dst = &mut m_hk[mb * n_hk0..(mb + 1) * n_hk0];
                                for kt in &pk.ket_0.terms[ks..ke] {
                                    let mk = k0_map[(kt.t as usize) * k0_s2
                                        + (kt.u as usize) * k0_s
                                        + (kt.v as usize)]
                                        as usize;
                                    dst[mk] += uv * kt.coeff;
                                }
                            }
                        }
                        let mut px_s = 0.0_f64;
                        let mut py_s = 0.0_f64;
                        let mut pz_s = 0.0_f64;
                        for (mb, &(tb, ub, vb)) in b0_triples.iter().enumerate() {
                            let row = &m_hk[mb * n_hk0..(mb + 1) * n_hk0];
                            let br =
                                (tb as usize) * stride2 + (ub as usize) * stride + (vb as usize);
                            for (mk, &(tk, uk, vk)) in k0_triples.iter().enumerate() {
                                let mv = row[mk];
                                if mv != 0.0 {
                                    let idx = br
                                        + (tk as usize) * stride2
                                        + (uk as usize) * stride
                                        + (vk as usize);
                                    px_s += mv * r_buf[idx + stride2];
                                    py_s += mv * r_buf[idx + stride];
                                    pz_s += mv * r_buf[idx + 1];
                                }
                            }
                        }
                        gp[0] += pref * px_s;
                        gp[1] += pref * py_s;
                        gp[2] += pref * pz_s;

                        // 2. g_A = ∂(ab|cd)/∂A (only when atom_a != atom_b)
                        if diff_ab {
                            let u_refs = [&u_brad_x, &u_brad_y, &u_brad_z];
                            for (axis, u_axis) in u_refs.iter().enumerate() {
                                m_hk.resize(n_hbd * n_hk0, 0.0);
                                m_hk.fill(0.0);
                                for cd in 0..n_cd {
                                    let ks = pk.ket_0.offsets[cd] as usize;
                                    let ke = pk.ket_0.offsets[cd + 1] as usize;
                                    if ks == ke {
                                        continue;
                                    }
                                    for mb in 0..n_hbd {
                                        let uv = u_axis[mb * n_cd + cd];
                                        if uv == 0.0 {
                                            continue;
                                        }
                                        let dst = &mut m_hk[mb * n_hk0..(mb + 1) * n_hk0];
                                        for kt in &pk.ket_0.terms[ks..ke] {
                                            let mk = k0_map[(kt.t as usize) * k0_s2
                                                + (kt.u as usize) * k0_s
                                                + (kt.v as usize)]
                                                as usize;
                                            dst[mk] += uv * kt.coeff;
                                        }
                                    }
                                }
                                let mut s_acc = 0.0_f64;
                                for (mb, &(tb, ub, vb)) in bd_triples.iter().enumerate() {
                                    let row = &m_hk[mb * n_hk0..(mb + 1) * n_hk0];
                                    let br = (tb as usize) * stride2
                                        + (ub as usize) * stride
                                        + (vb as usize);
                                    for (mk, &(tk, uk, vk)) in k0_triples.iter().enumerate() {
                                        let mv = row[mk];
                                        if mv != 0.0 {
                                            let idx = br
                                                + (tk as usize) * stride2
                                                + (uk as usize) * stride
                                                + (vk as usize);
                                            s_acc += mv * r_buf[idx];
                                        }
                                    }
                                }
                                ga[axis] += pref * s_acc;
                            }
                        }

                        // 3. g_C = ∂(ab|cd)/∂C (only when atom_c != atom_d)
                        if diff_cd
                            && let Some(ref kda) = pk.ket_da
                        {
                            for (axis, k_block) in kda.iter().enumerate() {
                                m_hk.resize(n_hb0 * n_hkd, 0.0);
                                m_hk.fill(0.0);
                                for cd in 0..n_cd {
                                    let ks = k_block.offsets[cd] as usize;
                                    let ke = k_block.offsets[cd + 1] as usize;
                                    if ks == ke {
                                        continue;
                                    }
                                    for mb in 0..n_hb0 {
                                        let uv = u_bra0[mb * n_cd + cd];
                                        if uv == 0.0 {
                                            continue;
                                        }
                                        let dst = &mut m_hk[mb * n_hkd..(mb + 1) * n_hkd];
                                        for kt in &k_block.terms[ks..ke] {
                                            let mk = kd_map[(kt.t as usize) * kd_s2
                                                + (kt.u as usize) * kd_s
                                                + (kt.v as usize)]
                                                as usize;
                                            dst[mk] += uv * kt.coeff;
                                        }
                                    }
                                }
                                let mut s_acc = 0.0_f64;
                                for (mb, &(tb, ub, vb)) in b0_triples.iter().enumerate() {
                                    let row = &m_hk[mb * n_hkd..(mb + 1) * n_hkd];
                                    let br = (tb as usize) * stride2
                                        + (ub as usize) * stride
                                        + (vb as usize);
                                    for (mk, &(tk, uk, vk)) in kd_triples.iter().enumerate() {
                                        let mv = row[mk];
                                        if mv != 0.0 {
                                            let idx = br
                                                + (tk as usize) * stride2
                                                + (uk as usize) * stride
                                                + (vk as usize);
                                            s_acc += mv * r_buf[idx];
                                        }
                                    }
                                }
                                gc[axis] += pref * s_acc;
                            }
                        }
                    }
                }

                for k in 0..3 {
                    if diff_ab {
                        g_local[bra.atom_a][k] += ga[k];
                        g_local[bra.atom_b][k] += gp[k] - ga[k];
                    } else {
                        g_local[bra.atom_a][k] += gp[k];
                    }
                    if diff_cd {
                        g_local[ket.atom_a][k] += gc[k];
                        g_local[ket.atom_b][k] += -gp[k] - gc[k];
                    } else {
                        g_local[ket.atom_a][k] -= gp[k];
                    }
                }
            }
        }
        Ok(g_local)
    };

    let bucket_results: Vec<Result<Vec<[f64; 3]>, ScfError>> = if n_threads == 1 {
        (0..n_buckets).map(eval_bucket).collect()
    } else {
        let mut slots: Vec<Option<Result<Vec<[f64; 3]>, ScfError>>> =
            (0..n_buckets).map(|_| None).collect();
        thread::scope(|scope| {
            let chunk = n_buckets.div_ceil(n_threads);
            for (tid, slice) in slots.chunks_mut(chunk).enumerate() {
                let start = tid * chunk;
                scope.spawn(move || {
                    for (offset, slot) in slice.iter_mut().enumerate() {
                        *slot = Some(eval_bucket(start + offset));
                    }
                });
            }
        });
        slots.into_iter().map(|s| s.expect("bucket populated")).collect()
    };

    // Deterministic fixed-bucket accumulation order (bitwise identical across 1..=8 threads).
    let mut g_total = vec![[0.0_f64; 3]; n_atoms];
    for res in bucket_results {
        let gl = res?;
        for a in 0..n_atoms {
            g_total[a][0] += gl[a][0];
            g_total[a][1] += gl[a][1];
            g_total[a][2] += gl[a][2];
        }
    }
    Ok(g_total)
}

// ---------------------------------------------------------------------------
// Kohn-Sham DFT XC nuclear gradient (AO + moving-grid + Becke weights)
// ---------------------------------------------------------------------------

struct PreparedGradShell {
    atom_index: usize,
    ao_offset: usize,
    n_fn: usize,
    l: usize,
    angular: AngularConvention,
    center: [f64; 3],
    exponents: Vec<f64>,
    base_coeffs: Vec<f64>,
    cart_pow: Vec<[usize; 3]>,
    inv_sqrt_df: Vec<f64>,
    r_cut_sq: f64,
}

fn prepare_grad_shells(basis: &MolecularBasis) -> Vec<PreparedGradShell> {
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
            // Wider shell cutoff covering 2nd derivatives (4 * alpha^2 * r^(l+2)).
            let pref = (bc.abs() * (1.0 + 2.0 * alpha + 4.0 * alpha * alpha)).max(1.0);
            let target = (pref / 1.0e-16).ln().max(1.0);
            let mut r2 = target / alpha;
            let boost = ((l + 4) as f64) * 0.5 * r2.max(1.0).ln().max(0.0);
            r2 = (target + boost + 5.0) / alpha;
            if r2 > r_cut_sq {
                r_cut_sq = r2;
            }
        }
        out.push(PreparedGradShell {
            atom_index: ash.atom_index,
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

/// 1-D Gaussian polynomial factor `f_n(x) = x^n exp(-alpha x^2)` divided by `exp(-alpha x^2)`:
/// returns `(f^(0), f^(1), f^(2))`.
#[inline]
fn poly_1d_derivs(n: usize, x: f64, alpha: f64) -> (f64, f64, f64) {
    let two_a = 2.0 * alpha;
    let four_a2 = two_a * two_a;
    match n {
        0 => (1.0, -two_a * x, -two_a + four_a2 * x * x),
        1 => {
            let x2 = x * x;
            (x, 1.0 - two_a * x2, x * (-6.0 * alpha + four_a2 * x2))
        }
        2 => {
            let x2 = x * x;
            (
                x2,
                x * (2.0 - two_a * x2),
                2.0 - 10.0 * alpha * x2 + four_a2 * x2 * x2,
            )
        }
        _ => {
            let nf = n as f64;
            let xn = x.powi(n as i32);
            let xnm1 = x.powi((n - 1) as i32);
            let xnm2 = x.powi((n - 2) as i32);
            let xnp1 = xn * x;
            let xnp2 = xnp1 * x;
            (
                xn,
                nf * xnm1 - two_a * xnp1,
                nf * (nf - 1.0) * xnm2 - two_a * (2.0 * nf + 1.0) * xn + four_a2 * xnp2,
            )
        }
    }
}

struct AoGradBatch {
    act_to_ao: Vec<usize>,
    act_to_atom: Vec<usize>,
    phi: Vec<f64>,
    gx: Vec<f64>,
    gy: Vec<f64>,
    gz: Vec<f64>,
    /// Symmetric 2nd derivatives `[xx, xy, xz, yy, yz, zz]` (allocated only when `need_hess`).
    hess: [Vec<f64>; 6],
}

fn eval_ao_grad_batch(
    shells: &[PreparedGradShell],
    pts: &[[f64; 3]],
    need_hess: bool,
) -> AoGradBatch {
    let n_pts = pts.len();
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

    let mut active_shells = Vec::with_capacity(shells.len());
    let mut act_to_ao = Vec::new();
    let mut act_to_atom = Vec::new();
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
                act_to_atom.push(sh.atom_index);
            }
        }
    }

    let n_act = act_to_ao.len();
    let sz = n_pts * n_act;
    let mut phi = vec![0.0_f64; sz];
    let mut gx = vec![0.0_f64; sz];
    let mut gy = vec![0.0_f64; sz];
    let mut gz = vec![0.0_f64; sz];
    let mut hess = if need_hess {
        [
            vec![0.0_f64; sz],
            vec![0.0_f64; sz],
            vec![0.0_f64; sz],
            vec![0.0_f64; sz],
            vec![0.0_f64; sz],
            vec![0.0_f64; sz],
        ]
    } else {
        [
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ]
    };
    let sph_d = cart_to_sph_d();

    let mut col_off = 0usize;
    for &si in &active_shells {
        let sh = &shells[si];
        let nc = sh.cart_pow.len();
        let is_sph_d = sh.l == 2 && sh.angular == AngularConvention::Sph;
        let mut c_phi = [0.0_f64; 10];
        let mut c_gx = [0.0_f64; 10];
        let mut c_gy = [0.0_f64; 10];
        let mut c_gz = [0.0_f64; 10];
        let mut c_h = [[0.0_f64; 10]; 6];

        for (g, p) in pts.iter().enumerate() {
            let dx = p[0] - sh.center[0];
            let dy = p[1] - sh.center[1];
            let dz = p[2] - sh.center[2];
            let r2 = dx * dx + dy * dy + dz * dz;
            if r2 > sh.r_cut_sq {
                continue;
            }
            c_phi[..nc].fill(0.0);
            c_gx[..nc].fill(0.0);
            c_gy[..nc].fill(0.0);
            c_gz[..nc].fill(0.0);
            if need_hess {
                for hc in &mut c_h {
                    hc[..nc].fill(0.0);
                }
            }
            for (&alpha, &bc) in sh.exponents.iter().zip(sh.base_coeffs.iter()) {
                let e = bc * (-alpha * r2).exp();
                if e == 0.0 {
                    continue;
                }
                for (ci, &[lx, ly, lz]) in sh.cart_pow.iter().enumerate() {
                    let s = e * sh.inv_sqrt_df[ci];
                    let (px0, px1, px2) = poly_1d_derivs(lx, dx, alpha);
                    let (py0, py1, py2) = poly_1d_derivs(ly, dy, alpha);
                    let (pz0, pz1, pz2) = poly_1d_derivs(lz, dz, alpha);
                    c_phi[ci] += s * px0 * py0 * pz0;
                    c_gx[ci] += s * px1 * py0 * pz0;
                    c_gy[ci] += s * px0 * py1 * pz0;
                    c_gz[ci] += s * px0 * py0 * pz1;
                    if need_hess {
                        c_h[0][ci] += s * px2 * py0 * pz0; // xx
                        c_h[1][ci] += s * px1 * py1 * pz0; // xy
                        c_h[2][ci] += s * px1 * py0 * pz1; // xz
                        c_h[3][ci] += s * px0 * py2 * pz0; // yy
                        c_h[4][ci] += s * px0 * py1 * pz1; // yz
                        c_h[5][ci] += s * px0 * py0 * pz2; // zz
                    }
                }
            }
            let row = g * n_act + col_off;
            if is_sph_d {
                for (m, w) in sph_d.iter().enumerate() {
                    let mut v0 = 0.0;
                    let mut vx = 0.0;
                    let mut vy = 0.0;
                    let mut vz = 0.0;
                    for ci in 0..6 {
                        let wc = w[ci];
                        if wc != 0.0 {
                            v0 += wc * c_phi[ci];
                            vx += wc * c_gx[ci];
                            vy += wc * c_gy[ci];
                            vz += wc * c_gz[ci];
                        }
                    }
                    phi[row + m] = v0;
                    gx[row + m] = vx;
                    gy[row + m] = vy;
                    gz[row + m] = vz;
                    if need_hess {
                        for comp in 0..6 {
                            let mut vh = 0.0;
                            for ci in 0..6 {
                                vh += w[ci] * c_h[comp][ci];
                            }
                            hess[comp][row + m] = vh;
                        }
                    }
                }
            } else {
                phi[row..row + nc].copy_from_slice(&c_phi[..nc]);
                gx[row..row + nc].copy_from_slice(&c_gx[..nc]);
                gy[row..row + nc].copy_from_slice(&c_gy[..nc]);
                gz[row..row + nc].copy_from_slice(&c_gz[..nc]);
                if need_hess {
                    for comp in 0..6 {
                        hess[comp][row..row + nc].copy_from_slice(&c_h[comp][..nc]);
                    }
                }
            }
        }
        col_off += sh.n_fn;
    }

    AoGradBatch {
        act_to_ao,
        act_to_atom,
        phi,
        gx,
        gy,
        gz,
        hess,
    }
}

type GradVec = Vec<[f64; 3]>;
type XcGradPair = (GradVec, GradVec);

#[allow(clippy::too_many_arguments)]
fn xc_nuclear_gradient(
    basis: &MolecularBasis,
    atoms: &[(u8, [f64; 3])],
    grid: &MolecularGrid,
    functional: XcFunctional,
    is_restricted: bool,
    p_alpha: &[f64],
    p_beta: &[f64],
    opts: &GradOptions,
) -> Result<XcGradPair, ScfError> {
    let n_atoms = atoms.len();
    if n_atoms <= 1 || grid.is_empty() {
        return Ok((vec![[0.0; 3]; n_atoms], vec![[0.0; 3]; n_atoms]));
    }
    let shells = prepare_grad_shells(basis);
    let is_gga = functional.is_gga();
    let n_ao = basis.n_ao;
    let n_pts = grid.len();
    let n_batches = n_pts.div_ceil(GRID_BATCH_SIZE);
    let n_buckets = FIXED_GRAD_BUCKETS.min(n_batches.max(1));
    let n_threads = opts.n_threads.clamp(1, MAX_THREADS).min(n_buckets.max(1));

    let eval_bucket = |bucket_id: usize| -> (Vec<[f64; 3]>, Vec<[f64; 3]>) {
        let mut g_ao = vec![[0.0_f64; 3]; n_atoms];
        let mut g_becke = vec![[0.0_f64; 3]; n_atoms];
        let mut pa_sub = Vec::<f64>::new();
        let mut pb_sub = Vec::<f64>::new();
        let mut qa = Vec::<f64>::new();
        let mut qb = Vec::<f64>::new();
        let mut qax = Vec::<f64>::new();
        let mut qay = Vec::<f64>::new();
        let mut qaz = Vec::<f64>::new();
        let mut qbx = Vec::<f64>::new();
        let mut qby = Vec::<f64>::new();
        let mut qbz = Vec::<f64>::new();

        for bi in (bucket_id..n_batches).step_by(n_buckets) {
            let start = bi * GRID_BATCH_SIZE;
            let end = (start + GRID_BATCH_SIZE).min(n_pts);
            let batch = eval_ao_grad_batch(&shells, &grid.coords[start..end], is_gga);
            let n_act = batch.act_to_ao.len();
            if n_act == 0 {
                continue;
            }
            pa_sub.resize(n_act * n_act, 0.0);
            for i in 0..n_act {
                let gi = batch.act_to_ao[i] * n_ao;
                for j in 0..n_act {
                    pa_sub[i * n_act + j] = p_alpha[gi + batch.act_to_ao[j]];
                }
            }
            if !is_restricted {
                pb_sub.resize(n_act * n_act, 0.0);
                for i in 0..n_act {
                    let gi = batch.act_to_ao[i] * n_ao;
                    for j in 0..n_act {
                        pb_sub[i * n_act + j] = p_beta[gi + batch.act_to_ao[j]];
                    }
                }
            }

            qa.resize(n_act, 0.0);
            if !is_restricted {
                qb.resize(n_act, 0.0);
            }
            if is_gga {
                qax.resize(n_act, 0.0);
                qay.resize(n_act, 0.0);
                qaz.resize(n_act, 0.0);
                if !is_restricted {
                    qbx.resize(n_act, 0.0);
                    qby.resize(n_act, 0.0);
                    qbz.resize(n_act, 0.0);
                }
            }

            for g_loc in 0..(end - start) {
                let g_idx = start + g_loc;
                let w_g = grid.weights[g_idx];
                if w_g == 0.0 {
                    continue;
                }
                let host = grid.host_atoms[g_idx];
                let row = g_loc * n_act;
                let phi = &batch.phi[row..row + n_act];
                let gx = &batch.gx[row..row + n_act];
                let gy = &batch.gy[row..row + n_act];
                let gz = &batch.gz[row..row + n_act];

                let mut rho_a = 0.0_f64;
                for i in 0..n_act {
                    let pr = &pa_sub[i * n_act..(i + 1) * n_act];
                    let mut s = 0.0_f64;
                    for j in 0..n_act {
                        s += pr[j] * phi[j];
                    }
                    qa[i] = s;
                    rho_a += phi[i] * s;
                }
                let rho_b = if is_restricted {
                    rho_a
                } else {
                    let mut rb = 0.0_f64;
                    for i in 0..n_act {
                        let pr = &pb_sub[i * n_act..(i + 1) * n_act];
                        let mut s = 0.0_f64;
                        for j in 0..n_act {
                            s += pr[j] * phi[j];
                        }
                        qb[i] = s;
                        rb += phi[i] * s;
                    }
                    rb
                };

                if rho_a + rho_b < XC_RHO_FLOOR {
                    continue;
                }

                let (gra, grb) = if is_gga {
                    let mut ga_v = [0.0_f64; 3];
                    for i in 0..n_act {
                        let q = qa[i];
                        ga_v[0] += 2.0 * gx[i] * q;
                        ga_v[1] += 2.0 * gy[i] * q;
                        ga_v[2] += 2.0 * gz[i] * q;
                    }
                    let gb_v = if is_restricted {
                        ga_v
                    } else {
                        let mut v = [0.0_f64; 3];
                        for i in 0..n_act {
                            let q = qb[i];
                            v[0] += 2.0 * gx[i] * q;
                            v[1] += 2.0 * gy[i] * q;
                            v[2] += 2.0 * gz[i] * q;
                        }
                        v
                    };
                    (ga_v, gb_v)
                } else {
                    ([0.0; 3], [0.0; 3])
                };

                let gaa = gra[0] * gra[0] + gra[1] * gra[1] + gra[2] * gra[2];
                let gab = gra[0] * grb[0] + gra[1] * grb[1] + gra[2] * grb[2];
                let gbb = grb[0] * grb[0] + grb[1] * grb[1] + grb[2] * grb[2];
                let xc = eval_xc_point(functional, rho_a.max(0.0), rho_b.max(0.0), gaa, gab, gbb);

                if is_gga {
                    for i in 0..n_act {
                        let pr = &pa_sub[i * n_act..(i + 1) * n_act];
                        let (mut sx, mut sy, mut sz) = (0.0, 0.0, 0.0);
                        for j in 0..n_act {
                            let p = pr[j];
                            sx += p * gx[j];
                            sy += p * gy[j];
                            sz += p * gz[j];
                        }
                        qax[i] = sx;
                        qay[i] = sy;
                        qaz[i] = sz;
                    }
                    if !is_restricted {
                        for i in 0..n_act {
                            let pr = &pb_sub[i * n_act..(i + 1) * n_act];
                            let (mut sx, mut sy, mut sz) = (0.0, 0.0, 0.0);
                            for j in 0..n_act {
                                let p = pr[j];
                                sx += p * gx[j];
                                sy += p * gy[j];
                                sz += p * gz[j];
                            }
                            qbx[i] = sx;
                            qby[i] = sy;
                            qbz[i] = sz;
                        }
                    }
                }

                let ua = if is_gga {
                    [
                        2.0 * xc.v_gamma_aa * gra[0] + xc.v_gamma_ab * grb[0],
                        2.0 * xc.v_gamma_aa * gra[1] + xc.v_gamma_ab * grb[1],
                        2.0 * xc.v_gamma_aa * gra[2] + xc.v_gamma_ab * grb[2],
                    ]
                } else {
                    [0.0; 3]
                };
                let ub = if is_gga && !is_restricted {
                    [
                        2.0 * xc.v_gamma_bb * grb[0] + xc.v_gamma_ab * gra[0],
                        2.0 * xc.v_gamma_bb * grb[1] + xc.v_gamma_ab * gra[1],
                        2.0 * xc.v_gamma_bb * grb[2] + xc.v_gamma_ab * gra[2],
                    ]
                } else {
                    ua
                };

                let scale_spin = if is_restricted { -4.0 * w_g } else { -2.0 * w_g };
                for i in 0..n_act {
                    let atom_i = batch.act_to_atom[i];
                    if opts.include_moving_grid_term && atom_i == host {
                        continue;
                    }
                    let q_a = qa[i];
                    let mut fx = xc.v_rho_a * gx[i] * q_a;
                    let mut fy = xc.v_rho_a * gy[i] * q_a;
                    let mut fz = xc.v_rho_a * gz[i] * q_a;
                    if is_gga {
                        let hxx = batch.hess[0][row + i];
                        let hxy = batch.hess[1][row + i];
                        let hxz = batch.hess[2][row + i];
                        let hyy = batch.hess[3][row + i];
                        let hyz = batch.hess[4][row + i];
                        let hzz = batch.hess[5][row + i];
                        let u_dot_qa = ua[0] * qax[i] + ua[1] * qay[i] + ua[2] * qaz[i];
                        fx += (ua[0] * hxx + ua[1] * hxy + ua[2] * hxz) * q_a + gx[i] * u_dot_qa;
                        fy += (ua[0] * hxy + ua[1] * hyy + ua[2] * hyz) * q_a + gy[i] * u_dot_qa;
                        fz += (ua[0] * hxz + ua[1] * hyz + ua[2] * hzz) * q_a + gz[i] * u_dot_qa;
                    }
                    fx *= scale_spin;
                    fy *= scale_spin;
                    fz *= scale_spin;

                    if !is_restricted {
                        let q_b = qb[i];
                        let mut bx = xc.v_rho_b * gx[i] * q_b;
                        let mut by = xc.v_rho_b * gy[i] * q_b;
                        let mut bz = xc.v_rho_b * gz[i] * q_b;
                        if is_gga {
                            let hxx = batch.hess[0][row + i];
                            let hxy = batch.hess[1][row + i];
                            let hxz = batch.hess[2][row + i];
                            let hyy = batch.hess[3][row + i];
                            let hyz = batch.hess[4][row + i];
                            let hzz = batch.hess[5][row + i];
                            let u_dot_qb = ub[0] * qbx[i] + ub[1] * qby[i] + ub[2] * qbz[i];
                            bx +=
                                (ub[0] * hxx + ub[1] * hxy + ub[2] * hxz) * q_b + gx[i] * u_dot_qb;
                            by +=
                                (ub[0] * hxy + ub[1] * hyy + ub[2] * hyz) * q_b + gy[i] * u_dot_qb;
                            bz +=
                                (ub[0] * hxz + ub[1] * hyz + ub[2] * hzz) * q_b + gz[i] * u_dot_qb;
                        }
                        fx += -2.0 * w_g * bx;
                        fy += -2.0 * w_g * by;
                        fz += -2.0 * w_g * bz;
                    }

                    g_ao[atom_i][0] += fx;
                    g_ao[atom_i][1] += fy;
                    g_ao[atom_i][2] += fz;
                    if opts.include_moving_grid_term {
                        // JGP (1993) eq. 9: moving grid point r_g = R_host + u_g yields exact
                        // translational reaction force on host atom.
                        g_ao[host][0] -= fx;
                        g_ao[host][1] -= fy;
                        g_ao[host][2] -= fz;
                    }
                }

                if opts.include_becke_weight_grad && xc.e_xc != 0.0 {
                    let w_raw_e = grid.raw_atomic_weights[g_idx] * xc.e_xc;
                    if w_raw_e.abs() > 0.0 {
                        let (_, dw) = becke_weight_and_grad(atoms, host, grid.coords[g_idx]);
                        for c in 0..n_atoms {
                            g_becke[c][0] += w_raw_e * dw[c][0];
                            g_becke[c][1] += w_raw_e * dw[c][1];
                            g_becke[c][2] += w_raw_e * dw[c][2];
                        }
                    }
                }
            }
        }
        (g_ao, g_becke)
    };

    let partials: Vec<XcGradPair> = if n_threads == 1 {
        (0..n_buckets).map(eval_bucket).collect()
    } else {
        let mut slots: Vec<Option<XcGradPair>> =
            (0..n_buckets).map(|_| None).collect();
        thread::scope(|scope| {
            let chunk = n_buckets.div_ceil(n_threads);
            for (tid, slice) in slots.chunks_mut(chunk).enumerate() {
                let start = tid * chunk;
                scope.spawn(move || {
                    for (offset, slot) in slice.iter_mut().enumerate() {
                        *slot = Some(eval_bucket(start + offset));
                    }
                });
            }
        });
        slots.into_iter().map(|s| s.expect("bucket populated")).collect()
    };

    let mut g_ao_tot = vec![[0.0_f64; 3]; n_atoms];
    let mut g_bk_tot = vec![[0.0_f64; 3]; n_atoms];
    for (ga, gb) in partials {
        for a in 0..n_atoms {
            for k in 0..3 {
                g_ao_tot[a][k] += ga[a][k];
                g_bk_tot[a][k] += gb[a][k];
            }
        }
    }
    Ok((g_ao_tot, g_bk_tot))
}

// ---------------------------------------------------------------------------
// BFGS Geometry Optimizer (trust-radius capped, Armijo backtracking)
// ---------------------------------------------------------------------------

/// BFGS geometry optimizer controls (default Baker / Gaussian tolerances).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OptConfig {
    /// Maximum absolute gradient component [E_h / a_0] (default `1e-4`).
    pub max_grad_tol: f64,
    /// RMS gradient component [E_h / a_0] (default `5e-5`).
    pub rms_grad_tol: f64,
    /// Energy change tolerance `|ΔE|` [E_h] (default `1e-7`).
    pub delta_e_tol: f64,
    /// Hard maximum per-atom Cartesian displacement per step [Bohr] (default `0.2`).
    pub trust_radius_bohr: f64,
    /// Initial diagonal Hessian guess [E_h / a_0^2] (default `0.5`).
    pub init_hess_diag: f64,
    /// Maximum BFGS iterations (default `80`).
    pub max_steps: usize,
    /// Maximum backtracking trials per iteration (default `10`).
    pub max_line_search: usize,
    /// Armijo sufficient-decrease slope parameter `c1` (default `1e-4`).
    pub armijo_c1: f64,
    /// When `true`, return `Err(FCHEM-RUNG-BUDGET)` if not converged in `max_steps`.
    pub fail_on_unconverged: bool,
}

impl Default for OptConfig {
    fn default() -> Self {
        Self {
            max_grad_tol: 1.0e-4,
            rms_grad_tol: 5.0e-5,
            delta_e_tol: 1.0e-7,
            trust_radius_bohr: 0.2,
            init_hess_diag: 0.5,
            max_steps: 80,
            max_line_search: 10,
            armijo_c1: 1.0e-4,
            fail_on_unconverged: true,
        }
    }
}

/// One recorded BFGS optimization step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OptStepRecord {
    pub step: usize,
    pub energy_eh: f64,
    pub delta_e_eh: f64,
    pub max_abs_grad: f64,
    pub rms_grad: f64,
    pub max_atom_disp_bohr: f64,
    pub ls_evals: usize,
}

/// Complete BFGS geometry optimization receipt (strictly `Estimated`).
#[derive(Clone, Debug)]
pub struct OptResult {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub converged: bool,
    pub iterations: usize,
    pub n_evals: usize,
    pub initial_energy_eh: f64,
    pub final_energy_eh: f64,
    pub final_coords_bohr: Vec<[f64; 3]>,
    pub final_gradient: Vec<[f64; 3]>,
    pub max_abs_grad: f64,
    pub rms_grad: f64,
    pub last_delta_e_eh: f64,
    pub history: Vec<OptStepRecord>,
}

fn grad_norms(g: &[[f64; 3]]) -> (f64, f64) {
    let mut max_abs = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    for ga in g {
        for &v in ga {
            let av = v.abs();
            if av > max_abs {
                max_abs = av;
            }
            sum_sq += v * v;
        }
    }
    let rms = if g.is_empty() {
        0.0
    } else {
        (sum_sq / (3 * g.len()) as f64).sqrt()
    };
    (max_abs, rms)
}

fn flatten_coords(c: &[[f64; 3]]) -> Vec<f64> {
    let mut out = Vec::with_capacity(3 * c.len());
    for p in c {
        out.extend_from_slice(p);
    }
    out
}

fn unflatten_coords(v: &[f64]) -> Vec<[f64; 3]> {
    v.as_chunks::<3>().0.to_vec()
}

/// Optimize Cartesian coordinates `init_coords` using trust-radius-capped BFGS with Armijo
/// backtracking over an arbitrary `(energy, gradient)` evaluator.
pub fn optimize_with_eval<F>(
    init_coords: &[[f64; 3]],
    cfg: &OptConfig,
    mut eval: F,
) -> Result<OptResult, ScfError>
where
    F: FnMut(&[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), ScfError>,
{
    let n_atoms = init_coords.len();
    if n_atoms == 0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "cannot optimize empty geometry",
            "Provide at least one atom.",
        ));
    }
    if !cfg.trust_radius_bohr.is_finite() || cfg.trust_radius_bohr <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("invalid trust_radius_bohr={}", cfg.trust_radius_bohr),
            "Set trust_radius_bohr to a positive finite step bound (default 0.2 Bohr).",
        ));
    }
    let dim = 3 * n_atoms;
    let mut coords = init_coords.to_vec();
    let (mut e, mut g) = eval(&coords)?;
    let initial_energy_eh = e;
    let mut n_evals = 1usize;
    let (mut max_g, mut rms_g) = grad_norms(&g);
    let mut history = vec![OptStepRecord {
        step: 0,
        energy_eh: e,
        delta_e_eh: 0.0,
        max_abs_grad: max_g,
        rms_grad: rms_g,
        max_atom_disp_bohr: 0.0,
        ls_evals: 1,
    }];

    if n_atoms == 1 || (max_g < cfg.max_grad_tol && rms_g < cfg.rms_grad_tol) {
        return Ok(OptResult {
            epistemic: EpistemicColor::Estimated,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            converged: true,
            iterations: 0,
            n_evals,
            initial_energy_eh,
            final_energy_eh: e,
            final_coords_bohr: coords,
            final_gradient: g,
            max_abs_grad: max_g,
            rms_grad: rms_g,
            last_delta_e_eh: 0.0,
            history,
        });
    }

    let inv_h0 = 1.0 / cfg.init_hess_diag.max(1.0e-3);
    let mut h_inv = vec![0.0_f64; dim * dim];
    let reset_h = |h: &mut [f64]| {
        h.fill(0.0);
        for i in 0..dim {
            h[i * dim + i] = inv_h0;
        }
    };
    reset_h(&mut h_inv);

    let mut last_de = f64::INFINITY;
    let mut bad_curv_streak = 0usize;

    for step in 1..=cfg.max_steps {
        let g_vec = flatten_coords(&g);
        // Remove any residual uniform translation from search gradient.
        let mut p_vec = vec![0.0_f64; dim];
        for i in 0..dim {
            let row = &h_inv[i * dim..(i + 1) * dim];
            let mut s = 0.0_f64;
            for j in 0..dim {
                s -= row[j] * g_vec[j];
            }
            p_vec[i] = s;
        }

        // Enforce descent direction; reset inverse Hessian if non-descent.
        let mut slope: f64 = p_vec.iter().zip(g_vec.iter()).map(|(a, b)| a * b).sum();
        if !slope.is_finite() || slope >= 0.0 {
            reset_h(&mut h_inv);
            for i in 0..dim {
                p_vec[i] = -inv_h0 * g_vec[i];
            }
            slope = p_vec.iter().zip(g_vec.iter()).map(|(a, b)| a * b).sum();
        }

        // Subtract mean translation only for translationally invariant gradients, then recompute slope.
        let mut sum_g = [0.0_f64; 3];
        let mut g_norm2 = 0.0_f64;
        for a in 0..n_atoms {
            sum_g[0] += g_vec[3 * a];
            sum_g[1] += g_vec[3 * a + 1];
            sum_g[2] += g_vec[3 * a + 2];
            g_norm2 += g_vec[3 * a].powi(2) + g_vec[3 * a + 1].powi(2) + g_vec[3 * a + 2].powi(2);
        }
        let sum_g_norm = (sum_g[0] * sum_g[0] + sum_g[1] * sum_g[1] + sum_g[2] * sum_g[2]).sqrt();
        if sum_g_norm <= 1.0e-8 * g_norm2.sqrt().max(1.0e-12) {
            let mut mean_p = [0.0_f64; 3];
            for a in 0..n_atoms {
                mean_p[0] += p_vec[3 * a];
                mean_p[1] += p_vec[3 * a + 1];
                mean_p[2] += p_vec[3 * a + 2];
            }
            let inv_n = 1.0 / (n_atoms as f64);
            for a in 0..n_atoms {
                p_vec[3 * a] -= mean_p[0] * inv_n;
                p_vec[3 * a + 1] -= mean_p[1] * inv_n;
                p_vec[3 * a + 2] -= mean_p[2] * inv_n;
            }
            slope = p_vec.iter().zip(g_vec.iter()).map(|(a, b)| a * b).sum();
        }

        // Trust-radius cap on maximum single-atom Euclidean displacement.
        let mut max_atom_step = 0.0_f64;
        for a in 0..n_atoms {
            let d = (p_vec[3 * a].powi(2) + p_vec[3 * a + 1].powi(2) + p_vec[3 * a + 2].powi(2))
                .sqrt();
            if d > max_atom_step {
                max_atom_step = d;
            }
        }
        if max_atom_step > cfg.trust_radius_bohr {
            let scale = cfg.trust_radius_bohr / max_atom_step;
            for v in &mut p_vec {
                *v *= scale;
            }
            slope *= scale;
        }

        let x_vec = flatten_coords(&coords);
        let mut alpha = 1.0_f64;
        let mut accepted = None;
        let mut ls_evals = 0usize;
        for _ in 0..cfg.max_line_search {
            let mut x_try = vec![0.0_f64; dim];
            for i in 0..dim {
                x_try[i] = x_vec[i] + alpha * p_vec[i];
            }
            let c_try = unflatten_coords(&x_try);
            ls_evals += 1;
            n_evals += 1;
            match eval(&c_try) {
                Ok((e_try, g_try))
                    if e_try.is_finite()
                        && g_try.len() == n_atoms
                        && g_try.iter().all(|ga| ga.iter().all(|v| v.is_finite())) =>
                {
                    // Allow tiny flat numerical jitter (5e-11 Ha) near tight grid convergence.
                    if e_try <= e + cfg.armijo_c1 * alpha * slope + 5.0e-11 {
                        accepted = Some((x_try, c_try, e_try, g_try));
                        break;
                    }
                    alpha *= 0.5;
                }
                _ => {
                    alpha *= 0.5;
                }
            }
        }

        let Some((x_new, c_new, e_new, g_new)) = accepted else {
            // Try one small damped steepest-descent recovery step before failing.
            let g_norm: f64 = g_vec.iter().map(|v| v * v).sum::<f64>().sqrt();
            let sd_scale = (0.01 / g_norm.max(1.0)).min(cfg.trust_radius_bohr * 0.1);
            let x_try: Vec<f64> = x_vec
                .iter()
                .zip(g_vec.iter())
                .map(|(&x, &gv)| x - sd_scale * gv)
                .collect();
            let c_try = unflatten_coords(&x_try);
            n_evals += 1;
            let (e_try, g_try) = eval(&c_try)?;
            reset_h(&mut h_inv);
            let de = (e_try - e).abs();
            e = e_try;
            coords = c_try;
            g = g_try;
            last_de = de;
            (max_g, rms_g) = grad_norms(&g);
            history.push(OptStepRecord {
                step,
                energy_eh: e,
                delta_e_eh: de,
                max_abs_grad: max_g,
                rms_grad: rms_g,
                max_atom_disp_bohr: sd_scale * g_norm,
                ls_evals: ls_evals + 1,
            });
            if max_g < cfg.max_grad_tol && rms_g < cfg.rms_grad_tol && de < cfg.delta_e_tol {
                return Ok(OptResult {
                    epistemic: EpistemicColor::Estimated,
                    provenance: PROVENANCE_TAG,
                    admitted: false,
                    writes_to_chemdb: false,
                    converged: true,
                    iterations: step,
                    n_evals,
                    initial_energy_eh,
                    final_energy_eh: e,
                    final_coords_bohr: coords,
                    final_gradient: g,
                    max_abs_grad: max_g,
                    rms_grad: rms_g,
                    last_delta_e_eh: de,
                    history,
                });
            }
            continue;
        };

        let s_vec: Vec<f64> = x_new.iter().zip(x_vec.iter()).map(|(a, b)| a - b).collect();
        let g_new_vec = flatten_coords(&g_new);
        let y_vec: Vec<f64> = g_new_vec
            .iter()
            .zip(g_vec.iter())
            .map(|(a, b)| a - b)
            .collect();

        let mut disp_max = 0.0_f64;
        for a in 0..n_atoms {
            let d = (s_vec[3 * a].powi(2) + s_vec[3 * a + 1].powi(2) + s_vec[3 * a + 2].powi(2))
                .sqrt();
            if d > disp_max {
                disp_max = d;
            }
        }

        let de = (e_new - e).abs();
        e = e_new;
        coords = c_new;
        g = g_new;
        last_de = de;
        (max_g, rms_g) = grad_norms(&g);
        history.push(OptStepRecord {
            step,
            energy_eh: e,
            delta_e_eh: de,
            max_abs_grad: max_g,
            rms_grad: rms_g,
            max_atom_disp_bohr: disp_max,
            ls_evals,
        });

        if max_g < cfg.max_grad_tol && rms_g < cfg.rms_grad_tol && de < cfg.delta_e_tol {
            return Ok(OptResult {
                epistemic: EpistemicColor::Estimated,
                provenance: PROVENANCE_TAG,
                admitted: false,
                writes_to_chemdb: false,
                converged: true,
                iterations: step,
                n_evals,
                initial_energy_eh,
                final_energy_eh: e,
                final_coords_bohr: coords,
                final_gradient: g,
                max_abs_grad: max_g,
                rms_grad: rms_g,
                last_delta_e_eh: de,
                history,
            });
        }

        // Standard BFGS inverse-Hessian update with strict curvature safeguard.
        let sy: f64 = s_vec.iter().zip(y_vec.iter()).map(|(a, b)| a * b).sum();
        let sn = s_vec.iter().map(|v| v * v).sum::<f64>().sqrt();
        let yn = y_vec.iter().map(|v| v * v).sum::<f64>().sqrt();
        if sy > 1.0e-12 * sn * yn && sy.is_finite() {
            bad_curv_streak = 0;
            let rho = 1.0 / sy;
            let mut hy = vec![0.0_f64; dim];
            for i in 0..dim {
                let row = &h_inv[i * dim..(i + 1) * dim];
                let mut acc = 0.0_f64;
                for j in 0..dim {
                    acc += row[j] * y_vec[j];
                }
                hy[i] = acc;
            }
            let yhy: f64 = y_vec.iter().zip(hy.iter()).map(|(a, b)| a * b).sum();
            let c_ss = rho + rho * rho * yhy;
            for i in 0..dim {
                for j in i..dim {
                    let upd = h_inv[i * dim + j] + c_ss * s_vec[i] * s_vec[j]
                        - rho * (hy[i] * s_vec[j] + s_vec[i] * hy[j]);
                    h_inv[i * dim + j] = upd;
                    h_inv[j * dim + i] = upd;
                }
            }
        } else {
            bad_curv_streak += 1;
            if bad_curv_streak >= 3 {
                reset_h(&mut h_inv);
                bad_curv_streak = 0;
            }
        }
    }

    if cfg.fail_on_unconverged {
        return Err(ScfError::new(
            "FCHEM-RUNG-BUDGET",
            format!(
                "BFGS optimization did not converge in {} step(s) (max|g|={max_g:.3e}, rms={rms_g:.3e}, |dE|={last_de:.3e})",
                cfg.max_steps
            ),
            "Increase max_steps, tighten SCF convergence, or inspect starting geometry.",
        ));
    }

    Ok(OptResult {
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        converged: false,
        iterations: cfg.max_steps,
        n_evals,
        initial_energy_eh,
        final_energy_eh: e,
        final_coords_bohr: coords,
        final_gradient: g,
        max_abs_grad: max_g,
        rms_grad: rms_g,
        last_delta_e_eh: last_de,
        history,
    })
}

/// Optimize a molecular geometry with pure-Rust analytic QM nuclear gradients.
pub fn optimize_geometry_qm(
    atoms: &[(u8, [f64; 3])],
    spec: &QmEngineSpec,
    opt_cfg: &OptConfig,
) -> Result<OptResult, ScfError> {
    let zs: Vec<u8> = atoms.iter().map(|&(z, _)| z).collect();
    let init: Vec<[f64; 3]> = atoms.iter().map(|&(_, r)| r).collect();
    optimize_with_eval(&init, opt_cfg, |coords| {
        let cur: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(coords.iter().copied()).collect();
        let gr = compute_energy_and_gradient(&cur, spec)?;
        Ok((gr.total_energy_eh, gr.total))
    })
}

// ---------------------------------------------------------------------------
// Mass-weighted Hessian, Eckart projection & harmonic vibrational analysis
// ---------------------------------------------------------------------------

/// Classification of a stationary point by imaginary vibrational mode count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationaryKind {
    Minimum,
    FirstOrderSaddle,
    HigherOrderSaddle(usize),
}

impl StationaryKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Minimum => "minimum",
            Self::FirstOrderSaddle => "first_order_saddle",
            Self::HigherOrderSaddle(_) => "higher_order_saddle",
        }
    }
}

/// Complete Eckart-projected harmonic vibrational analysis receipt (strictly `Estimated`).
#[derive(Clone, Debug)]
pub struct HarmonicAnalysis {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub n_atoms: usize,
    pub masses: Vec<ResolvedAtomMass>,
    pub center_of_mass_bohr: [f64; 3],
    /// Principal moments of inertia `[I_0 <= I_1 <= I_2]` [amu * Bohr^2].
    pub inertia_eigenvalues_amu_bohr2: [f64; 3],
    pub is_linear: bool,
    pub n_rigid_modes: usize,
    /// Symmetrized Cartesian Hessian `∂²E / (∂x_i ∂x_j)` (`3N x 3N`, row-major) [E_h / a_0^2].
    pub hessian_cart: Vec<f64>,
    /// Harmonic vibrational frequencies sorted ascending [cm^-1]; imaginary modes are negative.
    pub frequencies_cm_inv: Vec<f64>,
    /// Unit-normalized Cartesian displacement normal modes (`n_vib` vectors of length `3N`),
    /// matching `frequencies_cm_inv` order (ready for `FW-54.08` IRC displacement).
    pub normal_modes_cart: Vec<Vec<f64>>,
    /// Largest `|ν|` [cm^-1] among the unprojected rigid-body degrees of freedom diagnostic.
    pub max_rigid_residual_cm_inv: f64,
    pub n_imaginary: usize,
    /// Harmonic zero-point vibrational energy `0.5 * sum_{ν > 0} h c ν` [E_h].
    pub zpe_eh: f64,
    /// Harmonic zero-point vibrational energy [kJ / mol].
    pub zpe_kj_mol: f64,
    pub anharmonicity_caveat: &'static str,
}

fn sym_eigh_dense(mat: &[f64], n: usize) -> Result<(Vec<f64>, Vec<f64>), ScfError> {
    if n == 0 {
        return Ok((Vec::new(), Vec::new()));
    }
    if n == 1 {
        let v = mat[0];
        if !v.is_finite() {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                "non-finite 1x1 entry in symmetric eigensolver",
                "Verify Hessian entries are finite.",
            ));
        }
        return Ok((vec![v], vec![1.0]));
    }
    let mut rows = Vec::with_capacity(n);
    for r in 0..n {
        let mut row = Vec::with_capacity(n);
        for c in 0..n {
            let v = 0.5 * (mat[r * n + c] + mat[c * n + r]);
            if !v.is_finite() {
                return Err(ScfError::new(
                    "FCHEM-NUM-NONFINITE",
                    format!("non-finite symmetric matrix entry at ({r}, {c})"),
                    "Verify geometry and gradient evaluations produced finite values.",
                ));
            }
            row.push(v);
        }
        rows.push(row);
    }
    let res = eigh(&rows, DecompOptions::default()).map_err(|e| {
        ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("symmetric eigensolver failed: {e:?}"),
            "Check geometry and Hessian conditioning.",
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

/// Compute Cartesian Hessian via central finite differences of an analytic gradient evaluator.
pub fn compute_cartesian_hessian_fd<F>(
    coords_bohr: &[[f64; 3]],
    step_bohr: f64,
    mut eval_grad: F,
) -> Result<Vec<f64>, ScfError>
where
    F: FnMut(&[[f64; 3]]) -> Result<Vec<[f64; 3]>, ScfError>,
{
    if !step_bohr.is_finite() || step_bohr <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("invalid Hessian finite-difference step {step_bohr}"),
            "Use a positive finite step such as 5e-3 Bohr.",
        ));
    }
    let n = coords_bohr.len();
    let dim = 3 * n;
    let mut hess = vec![0.0_f64; dim * dim];
    if n <= 1 {
        return Ok(hess);
    }
    let inv_2h = 0.5 / step_bohr;
    let mut displaced = coords_bohr.to_vec();
    for j in 0..dim {
        let aj = j / 3;
        let kj = j % 3;
        let orig = coords_bohr[aj][kj];
        displaced[aj][kj] = orig + step_bohr;
        let gp = eval_grad(&displaced)?;
        displaced[aj][kj] = orig - step_bohr;
        let gm = eval_grad(&displaced)?;
        displaced[aj][kj] = orig;
        for i in 0..dim {
            let ai = i / 3;
            let ki = i % 3;
            hess[i * dim + j] = (gp[ai][ki] - gm[ai][ki]) * inv_2h;
        }
    }
    for i in 0..dim {
        for j in (i + 1)..dim {
            let avg = 0.5 * (hess[i * dim + j] + hess[j * dim + i]);
            hess[i * dim + j] = avg;
            hess[j * dim + i] = avg;
        }
    }
    Ok(hess)
}

/// Apply Wilson–Decius–Cross Eckart projection to a Cartesian Hessian [E_h / a_0^2] using
/// resolved isotope masses [Da], auto-detecting linear (`3N - 5`) vs nonlinear (`3N - 6`)
/// molecules via `I_0 < LINEAR_INERTIA_THRESH_AMU_BOHR2`.
pub fn analyze_harmonic_hessian(
    coords_bohr: &[[f64; 3]],
    masses: &[ResolvedAtomMass],
    hessian_cart: &[f64],
    imag_thresh_cm_inv: f64,
) -> Result<HarmonicAnalysis, ScfError> {
    let n = coords_bohr.len();
    let dim = 3 * n;
    if masses.len() != n || hessian_cart.len() != dim * dim {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "dimension mismatch among coords, masses, and Hessian",
            "Supply N coordinates, N masses, and a (3N)*(3N) Hessian slice.",
        ));
    }
    if !imag_thresh_cm_inv.is_finite() {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("imag_thresh_cm_inv={imag_thresh_cm_inv} must be finite"),
            "Pass a finite negative imaginary-frequency threshold in cm^-1.",
        ));
    }
    let mut total_m = 0.0_f64;
    let mut com = [0.0_f64; 3];
    for (r, m) in coords_bohr.iter().zip(masses.iter()) {
        if !m.mass_da.is_finite() || m.mass_da <= 0.0 {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("invalid atomic mass {} Da", m.mass_da),
                "All isotope masses must be finite and positive.",
            ));
        }
        total_m += m.mass_da;
        for k in 0..3 {
            com[k] += m.mass_da * r[k];
        }
    }
    if total_m <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "empty molecule has zero mass",
            "Provide at least one atom.",
        ));
    }
    for c in &mut com {
        *c /= total_m;
    }

    let q: Vec<[f64; 3]> = coords_bohr
        .iter()
        .map(|r| [r[0] - com[0], r[1] - com[1], r[2] - com[2]])
        .collect();

    // Principal moments of inertia tensor in amu * Bohr^2.
    let mut inertia = [0.0_f64; 9];
    for (qa, m) in q.iter().zip(masses.iter()) {
        let r2 = qa[0] * qa[0] + qa[1] * qa[1] + qa[2] * qa[2];
        for a in 0..3 {
            for b in 0..3 {
                let delta = if a == b { r2 } else { 0.0 };
                inertia[a * 3 + b] += m.mass_da * (delta - qa[a] * qa[b]);
            }
        }
    }
    let (i_eigs, i_vecs) = sym_eigh_dense(&inertia, 3)?;
    let mut i_sorted = [i_eigs[0].max(0.0), i_eigs[1].max(0.0), i_eigs[2].max(0.0)];
    let mut i_order = [0usize, 1, 2];
    i_order.sort_by(|&a, &b| i_eigs[a].total_cmp(&i_eigs[b]));
    for (slot, &idx) in i_order.iter().enumerate() {
        i_sorted[slot] = i_eigs[idx].max(0.0);
    }
    let is_linear = n >= 2 && i_sorted[0] < LINEAR_INERTIA_THRESH_AMU_BOHR2;

    if n == 1 {
        return Ok(HarmonicAnalysis {
            epistemic: EpistemicColor::Estimated,
            provenance: PROVENANCE_TAG,
            admitted: false,
            writes_to_chemdb: false,
            n_atoms: 1,
            masses: masses.to_vec(),
            center_of_mass_bohr: com,
            inertia_eigenvalues_amu_bohr2: [0.0; 3],
            is_linear: false,
            n_rigid_modes: 3,
            hessian_cart: hessian_cart.to_vec(),
            frequencies_cm_inv: Vec::new(),
            normal_modes_cart: Vec::new(),
            max_rigid_residual_cm_inv: 0.0,
            n_imaginary: 0,
            zpe_eh: 0.0,
            zpe_kj_mol: 0.0,
            anharmonicity_caveat: HARMONIC_CAVEAT,
        });
    }

    // Build orthonormal rigid-body basis D (3 translations + 2 or 3 rotations) via double MGS.
    let mut rigid_cols: Vec<Vec<f64>> = Vec::with_capacity(6);
    for axis in 0..3 {
        let mut v = vec![0.0_f64; dim];
        for (a, m) in masses.iter().enumerate() {
            v[3 * a + axis] = m.mass_da.sqrt();
        }
        rigid_cols.push(v);
    }
    for &p_idx in &i_order {
        if i_eigs[p_idx] < LINEAR_INERTIA_THRESH_AMU_BOHR2 {
            continue;
        }
        let ex = [i_vecs[p_idx], i_vecs[3 + p_idx], i_vecs[6 + p_idx]];
        let mut v = vec![0.0_f64; dim];
        for (a, (qa, m)) in q.iter().zip(masses.iter()).enumerate() {
            let sm = m.mass_da.sqrt();
            // e_p x q_a
            v[3 * a] = sm * (ex[1] * qa[2] - ex[2] * qa[1]);
            v[3 * a + 1] = sm * (ex[2] * qa[0] - ex[0] * qa[2]);
            v[3 * a + 2] = sm * (ex[0] * qa[1] - ex[1] * qa[0]);
        }
        rigid_cols.push(v);
    }

    let mut d_basis: Vec<Vec<f64>> = Vec::with_capacity(rigid_cols.len());
    for mut v in rigid_cols {
        for _ in 0..2 {
            for qcol in &d_basis {
                let proj: f64 = v.iter().zip(qcol.iter()).map(|(a, b)| a * b).sum();
                for (vi, &qi) in v.iter_mut().zip(qcol.iter()) {
                    *vi -= proj * qi;
                }
            }
        }
        let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm > 1.0e-10 {
            for vi in &mut v {
                *vi /= norm;
            }
            d_basis.push(v);
        }
    }
    let n_rigid = d_basis.len();

    // Mass-weighted Hessian F_mw = M^{-1/2} * 0.5*(H + H^T) * M^{-1/2}.
    let inv_sqrt_m: Vec<f64> = masses.iter().map(|m| 1.0 / m.mass_da.sqrt()).collect();
    let mut f_mw = vec![0.0_f64; dim * dim];
    for i in 0..dim {
        let si = inv_sqrt_m[i / 3];
        for j in i..dim {
            let sj = inv_sqrt_m[j / 3];
            let hij = 0.5 * (hessian_cart[i * dim + j] + hessian_cart[j * dim + i]);
            let val = si * hij * sj;
            f_mw[i * dim + j] = val;
            f_mw[j * dim + i] = val;
        }
    }

    // Diagnostic: rigid-body residual frequencies before projection (v^T F_mw v).
    let factor = hessian_eig_to_cm_inv_factor();
    let mut max_rigid_res = 0.0_f64;
    for dcol in &d_basis {
        let mut rq = 0.0_f64;
        for i in 0..dim {
            let mut tmp = 0.0_f64;
            for j in 0..dim {
                tmp += f_mw[i * dim + j] * dcol[j];
            }
            rq += dcol[i] * tmp;
        }
        let f_res = factor * rq.abs().sqrt();
        if f_res > max_rigid_res {
            max_rigid_res = f_res;
        }
    }

    // Projector P = I - D D^T, projected F_proj = P F_mw P.
    let mut proj = vec![0.0_f64; dim * dim];
    for i in 0..dim {
        proj[i * dim + i] = 1.0;
        for j in 0..dim {
            let mut ddt = 0.0_f64;
            for dcol in &d_basis {
                ddt += dcol[i] * dcol[j];
            }
            proj[i * dim + j] -= ddt;
        }
    }
    let mut pf = vec![0.0_f64; dim * dim];
    for i in 0..dim {
        for k in 0..dim {
            let pik = proj[i * dim + k];
            if pik == 0.0 {
                continue;
            }
            for j in 0..dim {
                pf[i * dim + j] += pik * f_mw[k * dim + j];
            }
        }
    }
    let mut f_proj = vec![0.0_f64; dim * dim];
    for i in 0..dim {
        for k in 0..dim {
            let pfik = pf[i * dim + k];
            if pfik == 0.0 {
                continue;
            }
            for j in 0..dim {
                f_proj[i * dim + j] += pfik * proj[k * dim + j];
            }
        }
    }

    let (eigs, vecs) = sym_eigh_dense(&f_proj, dim)?;

    // Identify the n_rigid eigenvectors with largest overlap ||D^T v_m||^2 so near-zero real
    // vibrational modes are never mistaken for translations/rotations.
    let mut overlaps: Vec<(usize, f64)> = (0..dim)
        .map(|m| {
            let mut ov2 = 0.0_f64;
            for dcol in &d_basis {
                let mut dot = 0.0_f64;
                for i in 0..dim {
                    dot += dcol[i] * vecs[i * dim + m];
                }
                ov2 += dot * dot;
            }
            (m, ov2)
        })
        .collect();
    overlaps.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut is_rigid_col = vec![false; dim];
    for &(m, _) in overlaps.iter().take(n_rigid) {
        is_rigid_col[m] = true;
    }

    let mut vib_modes: Vec<(f64, Vec<f64>)> = Vec::with_capacity(dim.saturating_sub(n_rigid));
    for (m, &lam) in eigs.iter().enumerate() {
        if is_rigid_col[m] {
            continue;
        }
        let freq = if lam >= 0.0 {
            factor * lam.sqrt()
        } else {
            -factor * (-lam).sqrt()
        };
        // Un-mass-weight to Cartesian displacement normal mode and normalize to unit Euclidean norm.
        let mut mode = vec![0.0_f64; dim];
        let mut norm2 = 0.0_f64;
        for i in 0..dim {
            let c = vecs[i * dim + m] * inv_sqrt_m[i / 3];
            mode[i] = c;
            norm2 += c * c;
        }
        let norm = norm2.sqrt();
        if norm > 0.0 {
            for c in &mut mode {
                *c /= norm;
            }
        }
        vib_modes.push((freq, mode));
    }
    vib_modes.sort_by(|a, b| a.0.total_cmp(&b.0));

    let frequencies_cm_inv: Vec<f64> = vib_modes.iter().map(|(f, _)| *f).collect();
    let normal_modes_cart: Vec<Vec<f64>> = vib_modes.into_iter().map(|(_, m)| m).collect();
    let n_imaginary = frequencies_cm_inv
        .iter()
        .filter(|&&f| f < imag_thresh_cm_inv)
        .count();

    let cm_inv_to_eh = 1.0 / crate::units::HARTREE_TO_CM_INV;
    let zpe_eh: f64 = frequencies_cm_inv
        .iter()
        .filter(|&&f| f > 0.0)
        .map(|&f| 0.5 * f * cm_inv_to_eh)
        .sum();

    Ok(HarmonicAnalysis {
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        n_atoms: n,
        masses: masses.to_vec(),
        center_of_mass_bohr: com,
        inertia_eigenvalues_amu_bohr2: i_sorted,
        is_linear,
        n_rigid_modes: n_rigid,
        hessian_cart: hessian_cart.to_vec(),
        frequencies_cm_inv,
        normal_modes_cart,
        max_rigid_residual_cm_inv: max_rigid_res,
        n_imaginary,
        zpe_eh,
        zpe_kj_mol: zpe_eh * HARTREE_TO_KJ_MOL,
        anharmonicity_caveat: HARMONIC_CAVEAT,
    })
}

/// Compute QM mass-weighted Hessian (via central FD of analytic gradients) and Eckart-projected
/// harmonic frequencies for the given isotope specification and coordinates.
pub fn compute_hessian_and_freqs_qm(
    isotopes: &[AtomIsotope],
    coords_bohr: &[[f64; 3]],
    spec: &QmEngineSpec,
    step_bohr: f64,
) -> Result<HarmonicAnalysis, ScfError> {
    let masses = resolve_isotope_masses_da(isotopes)?;
    let zs: Vec<u8> = isotopes.iter().map(|a| a.atomic_number).collect();
    let hess = compute_cartesian_hessian_fd(coords_bohr, step_bohr, |c| {
        let atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(c.iter().copied()).collect();
        Ok(compute_energy_and_gradient(&atoms, spec)?.total)
    })?;
    analyze_harmonic_hessian(coords_bohr, &masses, &hess, DEFAULT_IMAG_FREQ_THRESH_CM_INV)
}

/// Classify a stationary point from its harmonic frequencies **after** enforcing that the
/// gradient norm at the geometry is below `grad_tol` (refuses non-stationary geometries with
/// `FCHEM-RUNG-BARRIER-STATE-MISMATCH`).
pub fn classify_stationary_point(
    frequencies_cm_inv: &[f64],
    gradient_at_geom: &[[f64; 3]],
    grad_tol: f64,
    imag_thresh_cm_inv: f64,
) -> Result<StationaryKind, ScfError> {
    let (max_g, rms_g) = grad_norms(gradient_at_geom);
    if !max_g.is_finite() || !grad_tol.is_finite() || grad_tol <= 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("invalid gradient norm ({max_g}) or grad_tol ({grad_tol})"),
            "Provide finite analytic gradient components and a positive grad_tol.",
        ));
    }
    if max_g > grad_tol {
        return Err(ScfError::new(
            "FCHEM-RUNG-BARRIER-STATE-MISMATCH",
            format!(
                "non-stationary geometry: max|g|={max_g:.3e} Ha/Bohr (rms={rms_g:.3e}) exceeds stationary tolerance {grad_tol:.3e} Ha/Bohr; harmonic frequencies are invalid away from a stationary point"
            ),
            "Converge the geometry with BFGS (minimum) or TS refinement (saddle) before classifying frequencies.",
        ));
    }
    let n_imag = frequencies_cm_inv
        .iter()
        .filter(|&&f| f < imag_thresh_cm_inv)
        .count();
    Ok(match n_imag {
        0 => StationaryKind::Minimum,
        1 => StationaryKind::FirstOrderSaddle,
        k => StationaryKind::HigherOrderSaddle(k),
    })
}

// ---------------------------------------------------------------------------
// Deterministic Velocity-Verlet NVE Born-Oppenheimer AIMD
// ---------------------------------------------------------------------------

/// Controls for deterministic microcanonical (NVE) velocity-Verlet Born–Oppenheimer AIMD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AimdConfig {
    /// Integration timestep [fs] (recommended `0.25..=0.5 fs` for O–H / C–H stretches).
    pub dt_fs: f64,
    /// Number of velocity-Verlet integration steps.
    pub n_steps: usize,
    /// Target initial Maxwell–Boltzmann temperature [K] (exact KE rescaling after removing P, L).
    pub initial_temp_k: f64,
    /// Deterministic PRNG seed (SplitMix64 + Box–Muller).
    pub seed: u64,
    /// Rescale initial velocities so `K(0) == 0.5 * n_vib * k_B * T`.
    pub rescale_initial_ke: bool,
}

impl Default for AimdConfig {
    fn default() -> Self {
        Self {
            dt_fs: 0.25,
            n_steps: 200,
            initial_temp_k: 300.0,
            seed: 2026_1207,
            rescale_initial_ke: true,
        }
    }
}

/// One logged microcanonical AIMD trajectory frame.
#[derive(Clone, Debug, PartialEq)]
pub struct AimdFrame {
    pub step: usize,
    pub time_fs: f64,
    pub e_pot_eh: f64,
    pub e_kin_eh: f64,
    pub e_tot_eh: f64,
    pub delta_e_eh: f64,
    pub temp_inst_k: f64,
    pub max_abs_grad: f64,
    pub com_drift_bohr: f64,
    pub ang_mom_norm_au: f64,
}

/// Complete NVE Born–Oppenheimer AIMD receipt (strictly `Estimated`).
#[derive(Clone, Debug)]
pub struct AimdResult {
    pub epistemic: EpistemicColor,
    pub provenance: &'static str,
    pub admitted: bool,
    pub writes_to_chemdb: bool,
    pub dt_fs: f64,
    pub n_steps: usize,
    pub n_internal_dof: usize,
    pub seed: u64,
    pub e_tot_initial_eh: f64,
    pub e_tot_final_eh: f64,
    pub max_abs_delta_e_eh: f64,
    pub rms_delta_e_eh: f64,
    /// Ordinary-least-squares linear energy drift slope `dE_tot / dt` [E_h / fs].
    pub drift_slope_eh_per_fs: f64,
    pub mean_temp_k: f64,
    pub max_com_drift_bohr: f64,
    pub max_ang_mom_norm_au: f64,
    pub final_coords_bohr: Vec<[f64; 3]>,
    pub final_vel_au: Vec<[f64; 3]>,
    pub trajectory: Vec<AimdFrame>,
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next_open01(&mut self) -> f64 {
        // Strictly in (0, 1) using top 53 bits.
        let bits = self.next_u64() >> 11;
        ((bits as f64) + 0.5) * (1.0 / ((1u64 << 53) as f64))
    }

    fn next_normal(&mut self) -> f64 {
        let u1 = self.next_open01();
        let u2 = self.next_open01();
        (-2.0 * u1.ln()).sqrt() * (2.0 * PI * u2).cos()
    }
}

fn com_and_ang_mom(coords: &[[f64; 3]], vel: &[[f64; 3]], masses_me: &[f64]) -> ([f64; 3], [f64; 3]) {
    let mut mtot = 0.0;
    let mut com = [0.0; 3];
    for (r, &m) in coords.iter().zip(masses_me.iter()) {
        mtot += m;
        for k in 0..3 {
            com[k] += m * r[k];
        }
    }
    for c in &mut com {
        *c /= mtot;
    }
    let mut l_vec = [0.0; 3];
    for ((r, v), &m) in coords.iter().zip(vel.iter()).zip(masses_me.iter()) {
        let q = [r[0] - com[0], r[1] - com[1], r[2] - com[2]];
        l_vec[0] += m * (q[1] * v[2] - q[2] * v[1]);
        l_vec[1] += m * (q[2] * v[0] - q[0] * v[2]);
        l_vec[2] += m * (q[0] * v[1] - q[1] * v[0]);
    }
    (com, l_vec)
}

fn sample_initial_velocities_au(
    coords: &[[f64; 3]],
    masses_me: &[f64],
    temp_k: f64,
    seed: u64,
    rescale: bool,
) -> Result<(Vec<[f64; 3]>, usize), ScfError> {
    let n = coords.len();
    if n == 1 || temp_k <= 0.0 {
        return Ok((vec![[0.0; 3]; n], 0));
    }
    let kb_t_eh = temp_k / HARTREE_TO_K;
    let mut rng = SplitMix64(seed);
    let mut vel = vec![[0.0_f64; 3]; n];
    for (a, &m) in masses_me.iter().enumerate() {
        let sigma = (kb_t_eh / m).sqrt();
        for vk in &mut vel[a] {
            *vk = sigma * rng.next_normal();
        }
    }

    // Remove net linear momentum.
    let mtot: f64 = masses_me.iter().sum();
    let mut v_cm = [0.0_f64; 3];
    for (v, &m) in vel.iter().zip(masses_me.iter()) {
        for k in 0..3 {
            v_cm[k] += m * v[k];
        }
    }
    for vc in &mut v_cm {
        *vc /= mtot;
    }
    for v in &mut vel {
        for k in 0..3 {
            v[k] -= v_cm[k];
        }
    }

    // Remove net angular momentum in the principal-axis frame (handles linear & nonlinear).
    let (com, l_vec) = com_and_ang_mom(coords, &vel, masses_me);
    let mut inertia = [0.0_f64; 9];
    for (r, &m) in coords.iter().zip(masses_me.iter()) {
        let q = [r[0] - com[0], r[1] - com[1], r[2] - com[2]];
        let r2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2];
        for a in 0..3 {
            for b in 0..3 {
                let d = if a == b { r2 } else { 0.0 };
                inertia[a * 3 + b] += m * (d - q[a] * q[b]);
            }
        }
    }
    let (i_eigs, i_vecs) = sym_eigh_dense(&inertia, 3)?;
    let thresh_me = LINEAR_INERTIA_THRESH_AMU_BOHR2 * AMU_TO_ME;
    let mut n_rot = 0usize;
    let mut omega = [0.0_f64; 3];
    for p in 0..3 {
        if i_eigs[p] >= thresh_me {
            n_rot += 1;
            let ep = [i_vecs[p], i_vecs[3 + p], i_vecs[6 + p]];
            let lp = ep[0] * l_vec[0] + ep[1] * l_vec[1] + ep[2] * l_vec[2];
            let wp = lp / i_eigs[p];
            for k in 0..3 {
                omega[k] += wp * ep[k];
            }
        }
    }
    for (v, r) in vel.iter_mut().zip(coords.iter()) {
        let q = [r[0] - com[0], r[1] - com[1], r[2] - com[2]];
        // v <- v - omega x q
        v[0] -= omega[1] * q[2] - omega[2] * q[1];
        v[1] -= omega[2] * q[0] - omega[0] * q[2];
        v[2] -= omega[0] * q[1] - omega[1] * q[0];
    }

    let n_dof = (3 * n).saturating_sub(3 + n_rot);
    if rescale && n_dof > 0 {
        let e_kin: f64 = vel
            .iter()
            .zip(masses_me.iter())
            .map(|(v, &m)| 0.5 * m * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]))
            .sum();
        if e_kin > 0.0 {
            let target = 0.5 * (n_dof as f64) * kb_t_eh;
            let s = (target / e_kin).sqrt();
            for v in &mut vel {
                v[0] *= s;
                v[1] *= s;
                v[2] *= s;
            }
        }
    }
    Ok((vel, n_dof))
}

/// Run deterministic NVE velocity-Verlet molecular dynamics over an arbitrary `(energy, gradient)`
/// evaluator (`energy` in E_h, `gradient = ∂E/∂R` in E_h / a_0).
pub fn run_nve_aimd_with_eval<F>(
    init_coords_bohr: &[[f64; 3]],
    masses: &[ResolvedAtomMass],
    cfg: &AimdConfig,
    mut eval: F,
) -> Result<AimdResult, ScfError>
where
    F: FnMut(&[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), ScfError>,
{
    let n = init_coords_bohr.len();
    if n == 0 || masses.len() != n {
        return Err(ScfError::new(
            "FCHEM-RUNG-OUT-OF-DOMAIN",
            "invalid atom or mass count for NVE AIMD",
            "Provide matching non-empty coordinate and mass slices.",
        ));
    }
    if !cfg.dt_fs.is_finite() || cfg.dt_fs <= 0.0 || !cfg.initial_temp_k.is_finite() || cfg.initial_temp_k < 0.0 {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            format!("invalid AIMD dt_fs={} or initial_temp_k={}", cfg.dt_fs, cfg.initial_temp_k),
            "Use positive finite dt_fs (e.g. 0.25 fs) and non-negative initial_temp_k.",
        ));
    }

    for (idx, m) in masses.iter().enumerate() {
        if !m.mass_da.is_finite() || m.mass_da <= 0.0 {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("atom {idx} has invalid AIMD mass {} Da", m.mass_da),
                "All isotope masses must be finite and strictly positive.",
            ));
        }
    }
    let masses_me: Vec<f64> = masses.iter().map(|m| m.mass_da * AMU_TO_ME).collect();
    let inv_m: Vec<f64> = masses_me.iter().map(|&m| 1.0 / m).collect();
    let dt_au = cfg.dt_fs * FS_TO_AU_TIME;
    let half_dt = 0.5 * dt_au;

    let mut coords = init_coords_bohr.to_vec();
    let (mut vel, n_dof) = sample_initial_velocities_au(
        &coords,
        &masses_me,
        cfg.initial_temp_k,
        cfg.seed,
        cfg.rescale_initial_ke,
    )?;
    let (mut e_pot, mut grad) = eval(&coords)?;
    if !e_pot.is_finite() || grad.len() != n || !grad.iter().all(|g| g.iter().all(|v| v.is_finite())) {
        return Err(ScfError::new(
            "FCHEM-NUM-NONFINITE",
            "initial AIMD evaluator returned non-finite energy/gradient or wrong atom count",
            "Check single-point convergence and coordinate spacing before running AIMD.",
        ));
    }
    let (com0, l0) = com_and_ang_mom(&coords, &vel, &masses_me);
    let ke0: f64 = vel
        .iter()
        .zip(masses_me.iter())
        .map(|(v, &m)| 0.5 * m * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]))
        .sum();
    let e_tot0 = e_pot + ke0;
    let t_inst = |ke: f64| -> f64 {
        if n_dof == 0 {
            0.0
        } else {
            (2.0 * ke / (n_dof as f64)) * HARTREE_TO_K
        }
    };
    let l0_norm = (l0[0] * l0[0] + l0[1] * l0[1] + l0[2] * l0[2]).sqrt();
    let (mg0, _) = grad_norms(&grad);

    let mut trajectory = Vec::with_capacity(cfg.n_steps + 1);
    trajectory.push(AimdFrame {
        step: 0,
        time_fs: 0.0,
        e_pot_eh: e_pot,
        e_kin_eh: ke0,
        e_tot_eh: e_tot0,
        delta_e_eh: 0.0,
        temp_inst_k: t_inst(ke0),
        max_abs_grad: mg0,
        com_drift_bohr: 0.0,
        ang_mom_norm_au: l0_norm,
    });

    let mut max_abs_de = 0.0_f64;
    let mut sum_de2 = 0.0_f64;
    let mut sum_temp = t_inst(ke0);
    let mut max_com_drift = 0.0_f64;
    let mut max_l_norm = l0_norm;

    for step in 1..=cfg.n_steps {
        for a in 0..n {
            let s = half_dt * inv_m[a];
            for k in 0..3 {
                vel[a][k] -= s * grad[a][k];
                coords[a][k] += dt_au * vel[a][k];
            }
        }
        let (ep_new, g_new) = eval(&coords)?;
        if !ep_new.is_finite()
            || g_new.len() != n
            || !g_new.iter().all(|g| g.iter().all(|v| v.is_finite()))
        {
            return Err(ScfError::new(
                "FCHEM-NUM-NONFINITE",
                format!("AIMD step {step} evaluator returned non-finite energy/gradient or wrong atom count"),
                "Reduce dt_fs or tighten SCF convergence.",
            ));
        }
        for a in 0..n {
            let s = half_dt * inv_m[a];
            for k in 0..3 {
                vel[a][k] -= s * g_new[a][k];
            }
        }
        e_pot = ep_new;
        grad = g_new;
        let ke: f64 = vel
            .iter()
            .zip(masses_me.iter())
            .map(|(v, &m)| 0.5 * m * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]))
            .sum();
        let e_tot = e_pot + ke;
        let de = e_tot - e_tot0;
        let ade = de.abs();
        if ade > max_abs_de {
            max_abs_de = ade;
        }
        sum_de2 += de * de;
        let ti = t_inst(ke);
        sum_temp += ti;
        let (com, lv) = com_and_ang_mom(&coords, &vel, &masses_me);
        let cd = ((com[0] - com0[0]).powi(2)
            + (com[1] - com0[1]).powi(2)
            + (com[2] - com0[2]).powi(2))
        .sqrt();
        if cd > max_com_drift {
            max_com_drift = cd;
        }
        let ln = (lv[0] * lv[0] + lv[1] * lv[1] + lv[2] * lv[2]).sqrt();
        if ln > max_l_norm {
            max_l_norm = ln;
        }
        let (mg, _) = grad_norms(&grad);
        trajectory.push(AimdFrame {
            step,
            time_fs: (step as f64) * cfg.dt_fs,
            e_pot_eh: e_pot,
            e_kin_eh: ke,
            e_tot_eh: e_tot,
            delta_e_eh: de,
            temp_inst_k: ti,
            max_abs_grad: mg,
            com_drift_bohr: cd,
            ang_mom_norm_au: ln,
        });
    }

    let nf = trajectory.len() as f64;
    let mean_t = 0.5 * (cfg.n_steps as f64) * cfg.dt_fs;
    let mean_de = trajectory.iter().map(|f| f.delta_e_eh).sum::<f64>() / nf;
    let mut num = 0.0_f64;
    let mut den = 0.0_f64;
    for fr in &trajectory {
        let dt = fr.time_fs - mean_t;
        num += dt * (fr.delta_e_eh - mean_de);
        den += dt * dt;
    }
    let slope = if den > 0.0 { num / den } else { 0.0 };
    let e_tot_final = trajectory.last().map_or(e_tot0, |f| f.e_tot_eh);

    Ok(AimdResult {
        epistemic: EpistemicColor::Estimated,
        provenance: PROVENANCE_TAG,
        admitted: false,
        writes_to_chemdb: false,
        dt_fs: cfg.dt_fs,
        n_steps: cfg.n_steps,
        n_internal_dof: n_dof,
        seed: cfg.seed,
        e_tot_initial_eh: e_tot0,
        e_tot_final_eh: e_tot_final,
        max_abs_delta_e_eh: max_abs_de,
        rms_delta_e_eh: (sum_de2 / nf).sqrt(),
        drift_slope_eh_per_fs: slope,
        mean_temp_k: sum_temp / nf,
        max_com_drift_bohr: max_com_drift,
        max_ang_mom_norm_au: max_l_norm,
        final_coords_bohr: coords,
        final_vel_au: vel,
        trajectory,
    })
}

/// Run deterministic NVE Born–Oppenheimer AIMD using pure-Rust analytic QM nuclear gradients.
pub fn run_nve_aimd_qm(
    isotopes: &[AtomIsotope],
    init_coords_bohr: &[[f64; 3]],
    spec: &QmEngineSpec,
    aimd_cfg: &AimdConfig,
) -> Result<AimdResult, ScfError> {
    let masses = resolve_isotope_masses_da(isotopes)?;
    let zs: Vec<u8> = isotopes.iter().map(|a| a.atomic_number).collect();
    run_nve_aimd_with_eval(init_coords_bohr, &masses, aimd_cfg, |coords| {
        let atoms: Vec<(u8, [f64; 3])> = zs.iter().copied().zip(coords.iter().copied()).collect();
        let gr = compute_energy_and_gradient(&atoms, spec)?;
        Ok((gr.total_energy_eh, gr.total))
    })
}
