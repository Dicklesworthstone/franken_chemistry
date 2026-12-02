//! Determinism declarations, the single-ISA branch and goldens (BD-062; plan §45.4-§45.6, §48.8 CG5 lane, §54.10;
//! ADR-107, ADR-113; OPEN-SUB-102).
//!
//! - [`rows`]: the per-operation `## Determinism class` rows a crate's `CONTRACT.md` declares today, classified by
//!   their stance toward `cross-isa` (BD-604.03's typed reader is not built; this reads the table as written).
//! - [`isa_branch`]: the ISA matrix, the single-ISA branch, the CG5-02 arm obligations it generates, the deferred
//!   cross-ISA capability, and the declaration check (BD-062.02).
//! - [`cg5_01`]: replay scope at most the weakest owner's ceiling (BD-062.01; PD-39).
//! - [`map`]: the CG5-01 map's typed front (BD-604.06): a crate-level single class is rejected and each row is typed
//!   by the injected §45.5 reader (PD-483 refused).
//! - [`cg5_02`]: the golden suite and `fchem-golden-couplings.json` (BD-062.03; PD-40).
//!
//! CG5-03 (the libm and `powi` lint) is `xtask`'s (`cargo xtask check-det-lints`, BD-062.04). `xtask` is std-only and
//! cannot depend on this crate, so it carries its own copy of the row classification; both copies are pinned by the
//! same table of cases in their unit tests.

pub mod cg5_01;
pub mod cg5_02;
pub mod isa_branch;
pub mod map;
pub mod rows;
