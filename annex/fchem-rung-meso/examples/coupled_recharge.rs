#![forbid(unsafe_code)]
//! Explicit sourced-input population recalescence and finite-bath diagnostic.
#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
pub(crate) mod bound_pu;

#[path = "coupled_recharge/command.rs"]
mod command;

use bound_pu::design;
pub use command::*;
use std::process::ExitCode;

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}
