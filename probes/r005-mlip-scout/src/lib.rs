#![forbid(unsafe_code)]
//! Clean-room, pure-Rust, zero-FFI conservative MLIP (`isayevlab/aimnet2-rxn`, MIT)
//! inference kernel, deterministic cell-linked neighbor lists (open & PBC minimum-image),
//! `ConservativePotential` trait abstraction, and Velocity-Verlet NVE MD integrator
//! (`FW-55.02`, off-graph probe `probes/r005-mlip-scout`, ADR-125).
//!
//! Epistemic & safety invariants:
//! - Strictly `#![forbid(unsafe_code)]`, zero C/C++/Fortran/ONNX/Python FFI (`NONGOAL-04`).
//! - Weights remain strictly out of git under `cache/upstream/mlip/` and are verified against
//!   their exact BLAKE3 content digest **before** parsing or reading a single tensor byte
//!   (`FCHEM-RUNG-SOURCE-UNRESOLVED` on any mismatch or corruption).
//! - Every numeric output is strictly **`Estimated`** (`admitted: false`, `grants: []`,
//!   `writes_to_chemdb: false`).
//! - Unsupported elements (`Z ∉ {1, 6, 7, 8}`), non-zero total charge, and open-shell
//!   spin multiplicities fail closed with `FCHEM-RUNG-MLIP-OOD`.
//! - Periodic cells shorter than `2 * r_cut` on any axis fail closed so minimum-image
//!   convention is never violated.

pub mod aimnet2;
pub mod discovery;
pub mod md;
pub mod nanoreactor;
pub mod neighbor;
pub mod potential;
pub mod safetensors;
pub mod sandwich;

pub use aimnet2::{
    AIMNET2_RXN_0_BLAKE3, AIMNET2_RXN_SUPPORTED_Z, AimNet2Model, AimNet2Output, BoundaryMode,
    EnsembleOutput, aimnet2_rxn_default_path,
};
pub use md::{NveMdConfig, NveMdResult, NveStepSample, atomic_mass_amu, run_nve_md_angstrom};
pub use neighbor::{NeighborEntry, NeighborList, build_neighbor_list};
pub use potential::{
    BOHR_TO_ANG, ClaimClass, ConservativePotential, HARTREE_TO_EV, PROVENANCE_TAG, PotentialError,
};
pub use safetensors::{DType, SafeTensorsFile, TensorMeta, blake3_hex_prefixed};
