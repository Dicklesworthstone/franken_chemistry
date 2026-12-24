#![forbid(unsafe_code)]

//! Selected, sourced finite-film diffusion with explicit boundaries on both faces.

fn main() -> std::process::ExitCode {
    fchem_rung_meso::cli::film_migration::main()
}
