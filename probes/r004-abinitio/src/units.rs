//! Physical constants and unit conversions for `r004-abinitio` (`FW-54.01`).
//!
//! Strictly distinguishes:
//! 1. **Exact 2019 SI defining constants** (zero experimental uncertainty by BIPM SI redefinition,
//!    20 May 2019), and exact algebraic products thereof.
//! 2. **CODATA 2022 measured / adjusted constants** (NIST SP 961 / Rev. Mod. Phys. 2025,
//!    <https://physics.nist.gov/cuu/Constants/>) — NOT exact SI! Each carries its published
//!    relative standard uncertainty (`u_r`) in doc comments.

use core::f64::consts::PI;

// ============================================================================
// 1. EXACT 2019 SI DEFINING CONSTANTS (zero uncertainty)
// ============================================================================

/// Avogadro constant `N_A` [mol^-1] — exact 2019 SI definition.
pub const NA: f64 = 6.022_140_76e23;

/// Boltzmann constant `k_B` [J K^-1] — exact 2019 SI definition.
pub const KB: f64 = 1.380_649e-23;

/// Planck constant `h` [J s] — exact 2019 SI definition.
pub const H_PLANCK: f64 = 6.626_070_15e-34;

/// Elementary charge `e` [C] — exact 2019 SI definition.
pub const E_CHARGE: f64 = 1.602_176_634e-19;

/// Speed of light in vacuum `c` [m s^-1] — exact 2019 SI definition.
pub const C_LIGHT: f64 = 299_792_458.0;

/// Exact thermochemical calorie `1 cal_th` [J].
pub const CAL_TH_TO_J: f64 = 4.184;

/// Exact molar gas constant `R = k_B * N_A` [J mol^-1 K^-1] (matches `fs_thermochem`).
pub const R_GAS: f64 = KB * NA;

/// Reduced Planck constant `hbar = h / (2 pi)` [J s] (rounded to IEEE-754 f64).
pub const HBAR: f64 = H_PLANCK / (2.0 * PI);

// ============================================================================
// 2. CODATA 2022 MEASURED / ADJUSTED CONSTANTS (NOT exact SI; uncertainty noted)
// ============================================================================

/// Bohr radius `a_0` [m] — CODATA 2022 (`u_r = 1.6e-10`, `0.529 177 210 544(82)e-10 m`).
pub const BOHR_TO_M: f64 = 5.291_772_105_44e-11;

/// Bohr radius `a_0` [Å] — CODATA 2022 (`u_r = 1.6e-10`, `0.529 177 210 544(82) Å`).
pub const BOHR_TO_ANGSTROM: f64 = 0.529_177_210_544;

/// Standard uncertainty of `BOHR_TO_ANGSTROM` [Å] — CODATA 2022.
pub const BOHR_TO_ANGSTROM_UNC: f64 = 8.2e-11;

/// Angstrom to Bohr conversion `1 / BOHR_TO_ANGSTROM` [a_0 / Å] — CODATA 2022 derived.
pub const ANGSTROM_TO_BOHR: f64 = 1.0 / BOHR_TO_ANGSTROM;

/// Hartree energy `E_h` [J] — CODATA 2022 (`u_r = 1.1e-12`, `4.359 744 722 2060(48)e-18 J`).
pub const HARTREE_TO_J: f64 = 4.359_744_722_206_0e-18;

/// Standard uncertainty of `HARTREE_TO_J` [J] — CODATA 2022.
pub const HARTREE_TO_J_UNC: f64 = 4.8e-30;

/// Unified atomic mass constant `m_u = 1 Da` [kg] — CODATA 2022
/// (`u_r = 3.1e-10`, `1.660 539 068 92(52)e-27 kg`).
pub const AMU_TO_KG: f64 = 1.660_539_068_92e-27;

/// Standard uncertainty of `AMU_TO_KG` [kg] — CODATA 2022.
pub const AMU_TO_KG_UNC: f64 = 5.2e-37;

/// Electron rest mass `m_e` [kg] — CODATA 2022
/// (`u_r = 3.1e-10`, `9.109 383 7139(28)e-31 kg`).
pub const ELECTRON_MASS_KG: f64 = 9.109_383_713_9e-31;

/// Fine-structure constant `alpha` [1] — CODATA 2022
/// (`u_r = 1.6e-10`, `7.297 352 5643(11)e-3`).
pub const FINE_STRUCTURE_ALPHA: f64 = 7.297_352_564_3e-3;

// ============================================================================
// 3. DERIVED QUANTUM-CHEMISTRY ENERGY CONVERSIONS (CODATA 2022 + exact SI)
// ============================================================================

/// `1 E_h` in `kJ / mol` (`HARTREE_TO_J * NA / 1000.0`).
pub const HARTREE_TO_KJ_MOL: f64 = HARTREE_TO_J * NA / 1_000.0;

/// `1 E_h` in `kcal_th / mol` (`HARTREE_TO_KJ_MOL / CAL_TH_TO_J`).
pub const HARTREE_TO_KCAL_MOL: f64 = HARTREE_TO_KJ_MOL / CAL_TH_TO_J;

/// `1 E_h` in electron-volts `eV` (`HARTREE_TO_J / E_CHARGE`).
pub const HARTREE_TO_EV: f64 = HARTREE_TO_J / E_CHARGE;

/// `1 E_h` in temperature equivalent `K` (`HARTREE_TO_J / KB`).
pub const HARTREE_TO_K: f64 = HARTREE_TO_J / KB;

/// `1 E_h` in spectroscopic wavenumbers `cm^-1` (`HARTREE_TO_J / (100.0 * H_PLANCK * C_LIGHT)`).
pub const HARTREE_TO_CM_INV: f64 = HARTREE_TO_J / (100.0 * H_PLANCK * C_LIGHT);

/// Atomic unit of electric dipole moment `e * a_0` in Debye (`1 D = 10^-21 / c` C·m) — CODATA 2022.
pub const AU_TO_DEBYE: f64 = E_CHARGE * BOHR_TO_M * C_LIGHT * 1.0e21;
