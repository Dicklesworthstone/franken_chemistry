//! `cargo xtask check-cargo-env`: the committed `.cargo/config.toml` sets `RAYON_NUM_THREADS` for every process Cargo
//! runs, test binaries included, at no more than RULE 1.1's 8 cores (BD-030.05; plan §44.1, §46.3; R2, R3 review).
//!
//! The rule: `[env] RAYON_NUM_THREADS` is present, as a string (`"8"`) or an inline table whose `value` is one, and
//! parses to an integer in `1..=8` (Rayon reads 0 as "all cores", so 0 fails). A missing `[env]` table, a missing
//! entry, a non-integer or a value above 8 is a finding. The file is read with the workspace's TOML reader.
//!
//! What green does NOT prove: that a process started outside Cargo has the variable (`enter` refuses an unset one at
//! run time, and standalone binaries call `ensure_thread_env`), that a non-Rayon pool honours it (§46.3 known gap), or
//! that `[build] jobs` is right (BD-003's).

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::registry_toml::{TomlValue, parse_toml};

/// The variable checked.
pub const VAR: &str = "RAYON_NUM_THREADS";
/// RULE 1.1's core ceiling.
pub const MAX_THREADS: u64 = 8;
/// The committed file, relative to the workspace root.
pub const CONFIG: &str = ".cargo/config.toml";

const USE: &str =
    "Usage: cargo xtask check-cargo-env [--config PATH] [--workspace-root PATH] [-h|--help]\n";

/// The verified value, or the finding.
///
/// # Errors
/// A finding naming what is missing or out of range.
pub fn check_config_text(text: &str) -> Result<u64, String> {
    let doc = parse_toml(text).map_err(|e| format!("{CONFIG} does not parse: {e:?}"))?;
    let env = doc
        .get("env")
        .and_then(TomlValue::as_table)
        .ok_or_else(|| {
            format!("{CONFIG} has no [env] table; set [env] {VAR} = \"{MAX_THREADS}\"")
        })?;
    let entry = env
        .get(VAR)
        .ok_or_else(|| format!("[env] has no {VAR}; set {VAR} = \"{MAX_THREADS}\""))?;
    let raw = match entry {
        TomlValue::String(_) => entry.as_str(),
        _ => entry
            .as_table()
            .and_then(|t| t.get("value"))
            .and_then(TomlValue::as_str),
    }
    .ok_or_else(|| format!("[env] {VAR} is not a string or a {{ value = \"…\" }} table"))?;
    match raw.trim().parse::<u64>() {
        Ok(n) if (1..=MAX_THREADS).contains(&n) => Ok(n),
        _ => Err(format!(
            "[env] {VAR} = {raw:?} is not an integer in 1..={MAX_THREADS} (RULE 1.1)"
        )),
    }
}

/// Reads and checks `path`.
///
/// # Errors
/// An I/O error or the finding.
pub fn check_config_file(path: &Path) -> Result<u64, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    check_config_text(&text)
}

/// The CLI: exit 0 when the file passes, 1 on a finding, 2 on a usage error.
///
/// # Errors
/// A usage error.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut config, mut root, mut i) = (None, None, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{USE}");
                return Ok(0);
            }
            "--config" => config = crate::next_path(args, &mut i, "--config")?,
            "--workspace-root" => root = crate::next_path(args, &mut i, "--workspace-root")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-cargo-env`\n\n{USE}"
                ));
            }
        }
    }
    let root = root.unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    });
    let path = config.unwrap_or_else(|| root.join(CONFIG));
    match check_config_file(&path) {
        Ok(n) => {
            let _ = writeln!(
                out,
                "check-cargo-env: PASS {VAR}={n} (<= {MAX_THREADS}) in {CONFIG}"
            );
            Ok(0)
        }
        Err(f) => {
            let _ = writeln!(err, "check-cargo-env: FAIL {f}");
            Ok(1)
        }
    }
}
