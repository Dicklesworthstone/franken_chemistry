//! Workspace-configuration checks run in `cargo xtask ci` (§44.1).
//!
//! `cargo xtask ci` itself (BD-027; BD-068.01): the aggregator ([`aggregate`]), the registered checks ([`registry`]),
//! the lanes ([`lanes`]), the CI log ([`log`]), the journeys step ([`journeys`]), the no-GitHub-Actions check
//! ([`workflows`]), a lane end to end ([`run`]) and the command ([`cli`]).

pub mod aggregate;
pub mod build_time;
pub mod cargo_env;
pub mod cli;
pub mod doctor;
pub mod infra_preflight;
pub mod journeys;
pub mod lanes;
pub mod ldfi;
pub mod log;
pub mod registry;
pub mod run;
pub mod tiers;
pub mod workflows;
