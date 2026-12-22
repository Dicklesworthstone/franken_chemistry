#![forbid(unsafe_code)]

//! Run the shared recipe-bound foam and PCM accounting without a thermal query.

use fchem_rung_meso::cli::foam;

fn main() -> std::process::ExitCode {
    foam::main()
}
