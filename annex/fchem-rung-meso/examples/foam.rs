#![forbid(unsafe_code)]

//! Run the shared recipe-bound foam and PCM accounting without a thermal query.

#[allow(dead_code)]
#[path = "../../support/formulation/foam.rs"]
mod foam;

fn main() -> std::process::ExitCode {
    foam::main()
}
