//! Core `ConservativePotential` trait, exact physical conversion constants, epistemic metadata,
//! and typed fail-closed refusal errors (`FW-55.02` step 7; plan §6.0, §29.6).

use std::fmt;

/// Exact Hartree -> eV conversion matching `aimnet/constants.py` (CODATA 2014).
pub const HARTREE_TO_EV: f64 = 27.211_386_024_367_243;

/// Exact Bohr -> Angstrom conversion matching `aimnet/constants.py` (CODATA 2014).
pub const BOHR_TO_ANG: f64 = 0.529_177_210_563_841_1;

/// Exact Angstrom -> Bohr conversion (`1 / BOHR_TO_ANG`).
pub const ANG_TO_BOHR: f64 = 1.0 / BOHR_TO_ANG;

/// Exact eV -> Hartree conversion (`1 / HARTREE_TO_EV`).
pub const EV_TO_HARTREE: f64 = 1.0 / HARTREE_TO_EV;

/// Exact force conversion: `(eV / Angstrom) -> (Hartree / Bohr)`.
pub const EV_PER_ANG_TO_HA_PER_BOHR: f64 = BOHR_TO_ANG / HARTREE_TO_EV;

/// Provenance tag carried by every evaluation result from this probe.
pub const PROVENANCE_TAG: &str = "off-graph-probe:r005-mlip-scout:aimnet2-rxn";

/// Epistemic claim class (plan §6.0): every MLIP evaluation is strictly `Estimated`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClaimClass {
    /// Model-derived quantity; never promoted to `Validated` without independent admission.
    Estimated,
}

impl ClaimClass {
    /// Canonical string representation.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Estimated => "Estimated",
        }
    }
}

/// Typed fail-closed refusal returned by `ConservativePotential` implementations and loaders.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PotentialError {
    /// Plan §29.6 refusal code (e.g. `FCHEM-RUNG-SOURCE-UNRESOLVED`, `FCHEM-RUNG-MLIP-OOD`).
    pub code: &'static str,
    /// Human-readable cause of the refusal.
    pub reason: String,
    /// Actionable resolution or measurement required to resolve the refusal.
    pub remedy: String,
}

impl PotentialError {
    /// Construct a typed refusal error.
    #[must_use]
    pub fn new(
        code: &'static str,
        reason: impl Into<String>,
        remedy: impl Into<String>,
    ) -> Self {
        Self {
            code,
            reason: reason.into(),
            remedy: remedy.into(),
        }
    }
}

impl fmt::Display for PotentialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} (remedy: {})", self.code, self.reason, self.remedy)
    }
}

impl std::error::Error for PotentialError {}

/// Path-B backend-agnostic conservative potential trait (`FW-55.02` step 7).
///
/// Works identically over an external `T-OPEN` MLIP (`AimNet2Model`), a self-trained
/// clean-room surrogate, or `r004-abinitio`'s direct pure-Rust DFT engine.
///
/// Units follow atomic units (`Bohr` positions, `Hartree` total energy, `Hartree / Bohr`
/// conservative forces `F_I = -∂E/∂R_I`).
pub trait ConservativePotential {
    /// Evaluate conservative `(energy_ha, forces_ha_per_bohr)` for atomic numbers `z`
    /// and Cartesian positions `r_bohr` (length `z.len()`).
    fn eval(&self, z: &[u8], r_bohr: &[[f64; 3]]) -> Result<(f64, Vec<[f64; 3]>), PotentialError>;
}
