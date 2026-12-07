#![forbid(unsafe_code)]
//! Empty library crate for the standalone off-graph `r003-thermochem` probe (`FW-52.01`; `ADR-125`).
//!
//! No production logic lives here and no workspace crate may depend on this package (`G-SUB-05`).
//! All experiments live under `tests/` and `examples/` and emit strictly `Estimated` outputs
//! with zero writes to `data/chemdb/` (`NL-01`, `NL-05`).
