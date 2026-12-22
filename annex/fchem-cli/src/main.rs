//! The staged `fchem` binary. Everything is in the library, so tests can call the same path.
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    fchem_cli::main_entry()
}
