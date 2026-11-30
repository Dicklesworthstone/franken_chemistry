#![forbid(unsafe_code)]
//! Std-only workspace CI checks invoked via `cargo xtask` (BD-017; plan §44.1, §47.5).
//!
//! Currently implements the subcommand dispatcher (BD-017.01), the minimal std-only TOML/JSON
//! readers (BD-017.04), the typed `registries/schedule.toml` schema (BD-017.03, BD-017.04), and
//! `xtask check-schedule` enforcing G-SUB-05, INV-SUB-15, KILL-PORT-01, KILL-PORT-02, ADR-016,
//! and ADR-118 (BD-017.05, BD-017.06).

pub mod check_schedule;
pub mod json;
pub mod registry_toml;
pub mod schedule;

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::check_schedule::{WorkspaceMetadata, discover_probes_on_disk, evaluate_schedule};
use crate::schedule::Schedule;

const USAGE_TEXT: &str = "\
Usage: cargo xtask <SUBCOMMAND> [OPTIONS]

Subcommands:
  check-schedule   Verify workspace crates, edges, probes and harness against registries/schedule.toml (G-SUB-05)
  help             Show this subcommand list and exit 0

Run `cargo xtask <SUBCOMMAND> --help` for subcommand options.
";

const CHECK_SCHEDULE_USAGE: &str = "\
Usage: cargo xtask check-schedule [OPTIONS]

Options:
  --schedule <PATH>      Path to schedule.toml (default: <workspace_root>/registries/schedule.toml)
  --metadata <PATH>      Path to pre-captured `cargo metadata --format-version 1` JSON
  --probes-dir <PATH>    Directory to scan for live probes (default: <workspace_root>/<probes_root>)
  --no-disk-probes       Skip scanning the filesystem for probe workspaces
  --json                 Emit a single compact JSON verdict line on stdout
  -h, --help             Print this help text and exit 0
";

/// Execute the `xtask` CLI dispatcher over `args` (excluding argv[0]), writing to `stdout`/`stderr`.
///
/// Exit codes:
/// - `0`: no subcommand (prints usage), `--help`, or check passed.
/// - `1`: gate check failed (G-SUB-05 / KILL-PORT-02 finding).
/// - `2`: unknown subcommand, invalid arguments, malformed schedule, or unreadable metadata.
pub fn run_cli<I, S>(args: I, stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let items: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    let Some(subcmd) = items.first().map(String::as_str) else {
        let _ = write!(stdout, "{USAGE_TEXT}");
        return 0;
    };

    match subcmd {
        "help" | "-h" | "--help" => {
            let _ = write!(stdout, "{USAGE_TEXT}");
            0
        }
        "check-schedule" => run_check_schedule(&items[1..], stdout, stderr),
        other => {
            let _ = writeln!(stderr, "error: unknown xtask subcommand `{other}`\n");
            let _ = write!(stderr, "{USAGE_TEXT}");
            2
        }
    }
}

fn run_check_schedule(args: &[String], stdout: &mut dyn Write, stderr: &mut dyn Write) -> i32 {
    let mut schedule_path: Option<PathBuf> = None;
    let mut metadata_path: Option<PathBuf> = None;
    let mut probes_dir: Option<PathBuf> = None;
    let mut no_disk_probes = false;
    let mut json_mode = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(stdout, "{CHECK_SCHEDULE_USAGE}");
                return 0;
            }
            "--json" => {
                json_mode = true;
                i += 1;
            }
            "--no-disk-probes" => {
                no_disk_probes = true;
                i += 1;
            }
            "--schedule" => {
                let Some(val) = args.get(i + 1) else {
                    let _ = writeln!(stderr, "error: `--schedule` requires a path argument");
                    return 2;
                };
                schedule_path = Some(PathBuf::from(val));
                i += 2;
            }
            "--metadata" => {
                let Some(val) = args.get(i + 1) else {
                    let _ = writeln!(stderr, "error: `--metadata` requires a path argument");
                    return 2;
                };
                metadata_path = Some(PathBuf::from(val));
                i += 2;
            }
            "--probes-dir" => {
                let Some(val) = args.get(i + 1) else {
                    let _ = writeln!(stderr, "error: `--probes-dir` requires a path argument");
                    return 2;
                };
                probes_dir = Some(PathBuf::from(val));
                i += 2;
            }
            flag => {
                let _ = writeln!(
                    stderr,
                    "error: unknown option `{flag}` for `check-schedule`\n\n{CHECK_SCHEDULE_USAGE}"
                );
                return 2;
            }
        }
    }

    // If `--schedule` was explicitly supplied, validate it immediately before invoking cargo so a
    // malformed schedule always refuses cleanly without running metadata or emitting a verdict.
    let preloaded_schedule = if let Some(ref sp) = schedule_path {
        match load_schedule(sp) {
            Ok(s) => Some(s),
            Err(msg) => {
                let _ = writeln!(stderr, "error: {msg}");
                return 2;
            }
        }
    } else {
        None
    };

    let metadata = match &metadata_path {
        Some(mp) => match std::fs::read_to_string(mp) {
            Ok(raw) => match WorkspaceMetadata::parse_json(&raw) {
                Ok(m) => m,
                Err(err) => {
                    let _ = writeln!(stderr, "error: {err}");
                    return 2;
                }
            },
            Err(err) => {
                let _ = writeln!(
                    stderr,
                    "error: failed to read metadata file `{}`: {err}",
                    mp.display()
                );
                return 2;
            }
        },
        None => match WorkspaceMetadata::load_live(None) {
            Ok(m) => m,
            Err(err) => {
                let _ = writeln!(stderr, "error: {err}");
                return 2;
            }
        },
    };

    let schedule = match preloaded_schedule {
        Some(s) => s,
        None => {
            let default_path = if metadata.workspace_root.is_empty() {
                PathBuf::from("registries/schedule.toml")
            } else {
                Path::new(&metadata.workspace_root).join("registries/schedule.toml")
            };
            match load_schedule(&default_path) {
                Ok(s) => s,
                Err(msg) => {
                    let _ = writeln!(stderr, "error: {msg}");
                    return 2;
                }
            }
        }
    };

    let observed_probes = if no_disk_probes {
        BTreeSet::new()
    } else if let Some(ref pdir) = probes_dir {
        if !pdir.exists() {
            let _ = writeln!(
                stderr,
                "error: `--probes-dir` path `{}` does not exist",
                pdir.display()
            );
            return 2;
        }
        match discover_probes_on_disk(pdir, &schedule.probes.probes_root) {
            Ok(found) => found,
            Err(msg) => {
                let _ = writeln!(stderr, "error: {msg}");
                return 2;
            }
        }
    } else if metadata.workspace_root.is_empty() {
        BTreeSet::new()
    } else {
        let default_probes_dir =
            Path::new(&metadata.workspace_root).join(&schedule.probes.probes_root);
        match discover_probes_on_disk(&default_probes_dir, &schedule.probes.probes_root) {
            Ok(found) => found,
            Err(msg) => {
                let _ = writeln!(stderr, "error: {msg}");
                return 2;
            }
        }
    };

    let verdict = evaluate_schedule(&schedule, &metadata, &observed_probes);
    if json_mode {
        let _ = writeln!(stdout, "{}", verdict.to_json_line());
    } else if verdict.is_ok() {
        let _ = write!(stdout, "{verdict}");
    } else {
        let _ = write!(stderr, "{verdict}");
    }

    if verdict.is_ok() { 0 } else { 1 }
}

fn load_schedule(path: &Path) -> Result<Schedule, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read schedule `{}`: {e}", path.display()))?;
    Schedule::parse(&raw).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatcher_no_subcommand_prints_usage_and_exits_zero() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run_cli(std::iter::empty::<&str>(), &mut out, &mut err);
        assert_eq!(code, 0);
        let stdout = String::from_utf8(out).unwrap();
        assert!(stdout.contains("Usage: cargo xtask"));
        assert!(stdout.contains("check-schedule"));
        assert!(err.is_empty());
    }

    #[test]
    fn dispatcher_unknown_subcommand_prints_usage_and_exits_nonzero() {
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run_cli(["no-such-command"], &mut out, &mut err);
        assert_ne!(code, 0);
        let stderr = String::from_utf8(err).unwrap();
        assert!(stderr.contains("unknown xtask subcommand `no-such-command`"));
        assert!(stderr.contains("Usage: cargo xtask"));
        assert!(out.is_empty());
    }

    #[test]
    fn static_manifest_forbid_unsafe_and_alias_checks() {
        // BD-017.01 static checks: empty [dependencies], #![forbid(unsafe_code)], and exact alias.
        let xtask_toml = include_str!("../Cargo.toml");
        let parsed_manifest =
            crate::registry_toml::parse_toml(xtask_toml).expect("xtask/Cargo.toml parses");
        let deps = parsed_manifest
            .get("dependencies")
            .and_then(crate::registry_toml::TomlValue::as_table)
            .expect("xtask/Cargo.toml has [dependencies]");
        assert!(
            deps.is_empty(),
            "xtask must be std-only with empty [dependencies], found: {deps:?}"
        );

        let lib_rs = include_str!("lib.rs");
        let main_rs = include_str!("main.rs");
        assert!(lib_rs.starts_with("#![forbid(unsafe_code)]"));
        assert!(main_rs.starts_with("#![forbid(unsafe_code)]"));

        let cargo_config = include_str!("../../.cargo/config.toml");
        let parsed_cfg =
            crate::registry_toml::parse_toml(cargo_config).expect(".cargo/config.toml parses");
        let alias = parsed_cfg
            .get("alias")
            .and_then(crate::registry_toml::TomlValue::as_table)
            .expect(".cargo/config.toml has [alias]");
        assert_eq!(
            alias
                .get("xtask")
                .and_then(crate::registry_toml::TomlValue::as_str),
            Some("run --package xtask --locked --")
        );
        let build = parsed_cfg
            .get("build")
            .and_then(crate::registry_toml::TomlValue::as_table)
            .expect(".cargo/config.toml has [build]");
        assert_eq!(
            build
                .get("jobs")
                .and_then(crate::registry_toml::TomlValue::as_i64),
            Some(8)
        );
        let env = parsed_cfg
            .get("env")
            .and_then(crate::registry_toml::TomlValue::as_table)
            .expect(".cargo/config.toml has [env]");
        assert_eq!(
            env.get("RAYON_NUM_THREADS")
                .and_then(crate::registry_toml::TomlValue::as_str),
            Some("8")
        );
    }
}
