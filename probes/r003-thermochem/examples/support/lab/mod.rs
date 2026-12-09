//! Shared implementation of the staged r003-lab executable (FW-52.05/.10).
//! This module never grants admission and never writes the measured corpus.
pub mod budget;
pub mod bz_spec;
pub mod cli;
pub mod cure_spec;
pub mod engine;
pub mod flash_spec;
pub mod liquid_phase_spec;
pub mod liquid_spec;
pub mod output;
pub mod phase_path_spec;
pub mod spec;

#[derive(Clone, Debug)]
pub struct LabError {
    pub code: String,
    pub what: String,
    pub fix: String,
    pub exit: i32,
}

impl LabError {
    pub fn new(code: &str, what: impl Into<String>, fix: impl Into<String>, exit: i32) -> Self {
        Self {
            code: code.into(),
            what: what.into(),
            fix: fix.into(),
            exit,
        }
    }

    pub fn usage(what: impl Into<String>) -> Self {
        Self::new(
            "FCHEM-IO-SCHEMA-INVALID",
            what,
            "Use r003-lab --help-json for the supported command schema.",
            1,
        )
    }

    pub fn physics(what: impl Into<String>) -> Self {
        Self::new(
            "FCHEM-CLM-OUT-OF-REGIME",
            what,
            "Review the declared mixture, source-supported temperature range and numerical controls; no extrapolation or fabricated endpoint is returned.",
            2,
        )
    }
}
