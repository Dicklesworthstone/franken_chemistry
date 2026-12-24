#![forbid(unsafe_code)]

//! Strict user recipes through physical PU/network binding to sourced mobile-bin transport.

fn main() -> std::process::ExitCode {
    fchem_rung_meso::cli::recipe_network_migration::main()
}
