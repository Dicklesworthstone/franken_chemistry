#![forbid(unsafe_code)]
//! `cargo xtask`: std-only workspace checks (BD-017; plan §44.1, §47.5).

use std::io;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdout = io::stdout().lock();
    let mut stderr = io::stderr().lock();
    let code = xtask::run_cli(args, &mut stdout, &mut stderr);
    std::process::exit(code);
}
