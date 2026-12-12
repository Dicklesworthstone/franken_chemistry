//! `fchem-packs`: the Stockroom data layer (plan §32, §33; §44.2 row 11; ADR-016.13).
//!
//! The M0 slice (BD-052):
//!
//! - [`licence`]: §33.2 tiers as placement profiles, hard rejects, the T-FACTS curation cap, and the §33.3 licence
//!   map read as committed. A tier grants no purpose (OPEN-DATA-07).
//! - [`quarantine`]: the T-QUARANTINE store outside git, with receipts (locator, digests, derived ids).
//! - [`pack`]: NL-02 pack ids, kinds, roles, the composite manifest, the sidecar, computed transient packs, and
//!   runtime units.
//! - [`emit`]: the `material-tsv-v1` reader/writer and the emitter (INV-DATA-06/07, NL-03).
//! - [`lint`]: G-DATA-01 role/origin, consumer and destination lints, and the `fchem-packs lint` harness over the six
//!   no-laundering rules (NL-01…NL-05, NL-08; BD-053) with the NL-05 lineage walk and the G-VV-CG0-09 card lint.
//! - [`seal`]: the per-partition `CorpusSeal` and SEAL files.
//! - [`manifest`]: MVC manifests (§32.9).
//! - [`import`]: the pinned upstream compile and the OPEN-DATA-10 `parity-unverified` default.
//! - [`refusal`]: typed refusals with §29.6 codes where the catalogue has one.
//!
//! Nothing here computes a property, so nothing here mints an epistemic colour.

#![forbid(unsafe_code)]

pub mod emit;
pub mod identity;
pub mod import;
pub mod licence;
pub mod lint;
pub mod manifest;
pub mod pack;
pub mod quarantine;
pub mod refusal;
pub mod rights;
pub mod seal;

pub use refusal::{Refusal, Result, Rule};
