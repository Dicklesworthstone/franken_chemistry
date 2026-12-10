//! `w7-md-pilot` — Pure-Rust std-only `f64` united-atom n-alkane MD pilot engine (`BD-119`;
//! `ADR-016.8`; `OPEN-RUNG-17` confirmed by `ADR-122` at `BD-072`).
//!
//! Strictly off-graph probe workspace (`probes/w7-md-pilot/`), zero external dependencies,
//! `#![forbid(unsafe_code)]`, zero `#[allow]`. Every receipt reads `"verification only"`, writes
//! `colour = null` and `grants = []`, feeds no product slot, and is ineligible for `G-RUNG-15`.

#![forbid(unsafe_code)]

pub mod b3;
pub mod budget;
pub mod checkpoint;
pub mod csvr;
pub mod ensemble_stats;
pub mod lj;
pub mod log;
pub mod mc_barostat;
pub mod neighbour;
pub mod params;
pub mod receipt;
pub mod stage;
pub mod system;
pub mod verlet;
