#![forbid(unsafe_code)]

//! From an authored recipe and its retained network/scission inventory to a selected finite film.

fn main() -> std::process::ExitCode {
    fchem_rung_meso::cli::recipe_film_migration::main()
}
