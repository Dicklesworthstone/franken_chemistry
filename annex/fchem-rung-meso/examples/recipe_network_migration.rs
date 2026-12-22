#![forbid(unsafe_code)]

//! Strict user recipes through physical PU/network binding to sourced mobile-bin transport.

#[allow(dead_code)]
#[path = "../../support/formulation/bound_pu.rs"]
pub(crate) mod bound_pu;
#[allow(dead_code)]
#[path = "../../support/migration.rs"]
mod migration_input;
#[allow(dead_code)]
#[path = "../../support/network.rs"]
mod network_input;
#[allow(dead_code)]
#[path = "../../support/network_migration.rs"]
mod workflow;

use std::process::ExitCode;

use bound_pu::design::{self, CliOutcome};
pub use workflow::prepare;

fn main() -> ExitCode {
    let outcome = match design::process_arguments() {
        Ok(arguments) => execute(&arguments),
        Err(error) => design::refused(error),
    };
    println!("{}", outcome.output);
    ExitCode::from(outcome.exit_code)
}

pub fn execute(arguments: &[String]) -> CliOutcome {
    if let Err(error) = design::bounded_arguments(arguments) {
        return design::refused(error);
    }
    if arguments.len() == 1 && matches!(arguments[0].as_str(), "--help" | "-h") {
        return CliOutcome {
            output: workflow::help_json(),
            exit_code: 0,
        };
    }
    match prepare(arguments).and_then(|prepared| workflow::report(arguments, &prepared)) {
        Ok(output) => CliOutcome {
            output,
            exit_code: 0,
        },
        Err(error) => design::refused(error),
    }
}
