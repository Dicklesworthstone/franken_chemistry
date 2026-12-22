//! `w7-md-pilot` — Pure-Rust std-only `f64` W7 united-atom n-alkane MD pilot engine (`BD-119`),
//! ensemble-sampler verification pilot (`BD-402`), and all-atom `G-RUNG-15` engine extension
//! (`BD-188`; `ADR-016.8`; `OPEN-RUNG-17` confirmed by `ADR-122` at `BD-072`; expires at the
//! month-12 K2 decision).
//!
//! Strictly off-graph probe workspace (`probes/w7-md-pilot/`), zero external dependencies,
//! `#![forbid(unsafe_code)]`, zero `#[allow]`. Every receipt reads `"verification only"`, writes
//! `colour = null` and `grants = []`, and feeds no product slot.

#![forbid(unsafe_code)]

pub mod all_atom_ff;
pub mod b3;
pub mod bonded;
pub mod budget;
pub mod checkpoint;
pub mod csvr;
pub mod decomposition;
pub mod electrostatics;
pub mod ensemble_stats;
pub mod lj;
pub mod log;
pub mod mc_barostat;
pub mod metamorphic;
pub mod neighbour;
pub mod params;
pub mod receipt;
pub mod reference;
pub mod stage;
pub mod system;
pub mod verlet;
