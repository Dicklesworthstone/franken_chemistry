//! `fchem-vv`: the chemistry gauntlet's shared drivers (crate 26, layer UTIL, row M0; plan §44.2 row 26, §48;
//! ADR-009).
//!
//! Everything lives behind the non-release `gauntlet` feature: without it the public API is empty and no gauntlet code
//! is compiled (ADR-009). With it:
//! - [`gauntlet`]: the gate data model (`GateId`, `PlantedDefectId`, `GateKind`, `AuditVerdict`, `ChemAudit`), the
//!   tolerance file reader, the literal-bound lint and the asymptotic-range fitter (G-VV-CG1-02);
//! - [`planted`]: the planted-fixture registry, one `LivenessPair` per gate arm;
//! - [`harness`]: the liveness harness (G-VV-CGR-06), its libtest-capture reader, source scan and JSON-lines log;
//! - [`fixtures`]: planted fixtures owned here (PD-04's temperature ladder);
//! - [`journey`]: the M0 journey types, outcome rules, `spec_hash`, canonical-JSON receipts, reachability, the
//!   no-stub check and the stage runner the `journeys` test target executes for `xtask journey run` (BD-064).
//!
//! The gauntlet tests claims; it never grants them: nothing here mints a colour or a grant (CGR-03).
//!
//! Without `gauntlet`, the gate model is not reachable:
#![cfg_attr(not(feature = "gauntlet"), doc = "```compile_fail")]
#![cfg_attr(feature = "gauntlet", doc = "```")]
//! use fchem_vv::gauntlet::GateId;
//! assert_eq!(GateId::G_VV_CG1_02.as_str(), "G-VV-CG1-02");
//! ```
#![forbid(unsafe_code)]

#[cfg(feature = "gauntlet")]
pub mod fixtures;
#[cfg(feature = "gauntlet")]
pub mod gauntlet;
#[cfg(feature = "gauntlet")]
pub mod harness;
#[cfg(feature = "gauntlet")]
pub mod journey;
#[cfg(feature = "gauntlet")]
pub mod planted;
