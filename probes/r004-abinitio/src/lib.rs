#![forbid(unsafe_code)]
//! `r004-abinitio` (`FW-54.01`, `ADR-125`) — Standalone off-graph clean-room pure-Rust
//! *ab initio* quantum chemistry & RRHO/TST compiler probe.
//!
//! Epistemic & licence invariants:
//! - Strictly off-graph (`Cargo.toml` excludes `probes/`); zero production workspace surface.
//! - Every computed quantum/thermochemical output carries epistemic tag `Estimated`
//!   (`admitted: false`, `grants: []`, `writes_to_chemdb: false`, `provenance: "off-graph-probe:r004-abinitio"`).
//! - `#![forbid(unsafe_code)]`, zero C/C++/Fortran FFI, zero PyO3.
//! - Offline dev-only oracle fixtures strictly PySCF (Apache-2.0) or Psi4 (BSD-3-Clause);
//!   ORCA, xtb, DFTB+, and Gaussian are banned even as oracles (`FCHEM-RUNG-LICENCE`).

pub mod basis;
pub mod boys;
pub mod geom3d;
pub mod oracle;
pub mod units;

/// Planned submodule owned by `FW-54.04` (Obara–Saika 1e & 2e molecular integrals).
pub mod integrals {}
/// Planned submodule owned by `FW-54.05` (RHF / UHF SCF + DIIS).
pub mod scf {}
/// Planned submodule owned by `FW-54.06` (Lebedev/Euler–Maclaurin grids + SVWN/PBE/B3LYP DFT).
pub mod dft {}
/// Planned submodule owned by `FW-54.07` (analytic gradients, BFGS optimization, Hessian/freqs).
pub mod grad {}
/// Planned submodule owned by `FW-54.08` (CI-NEB / dimer transition-state search + IRC).
pub mod neb {}
/// Planned submodule owned by `FW-54.09` (RRHO stat-mech -> NASA-9 + TST Arrhenius -> `fs-gas`).
pub mod thermo_compile {}

/// Fixed epistemic provenance tag emitted by every `r004-abinitio` artifact.
pub const PROVENANCE_TAG: &str = "off-graph-probe:r004-abinitio";

/// Epistemic colour tag for off-graph quantum outputs (always `Estimated`, never `Verified` or `Validated`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EpistemicColor {
    Estimated,
}

/// Angular-momentum basis convention locked on every basis struct and oracle fixture
/// to prevent silent spherical (5 `d` / 7 `f`) vs Cartesian (6 `d` / 10 `f`) mismatches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AngularConvention {
    /// Cartesian Gaussians (`mol.cart = True`: 6 `d`, 10 `f`).
    Cart,
    /// Pure real solid-harmonic spherical Gaussians (`mol.cart = False`: 5 `d`, 7 `f`).
    Sph,
}

impl AngularConvention {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cart => "cart",
            Self::Sph => "sph",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "cart" => Some(Self::Cart),
            "sph" => Some(Self::Sph),
            _ => None,
        }
    }
}
