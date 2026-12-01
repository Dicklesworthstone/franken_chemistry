//! `xtask journey` and `xtask check-log` subcommands (BD-018.01–BD-018.06; plan §37.2, §47.5, §56.0).

pub mod b3;
pub mod lint;
pub mod log;
pub mod run;
pub mod run_log;
pub mod schema;

use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_schedule::WorkspaceMetadata;
use crate::journey::lint::{IdentifierList, WedgeFinding, lint_crate_paths, lint_workspace};
use crate::journey::log::validate_jsonl;
use crate::journey::schema::{SchemaFinding, check_journeys_tree, schema_findings_json};
use crate::schedule::Schedule;
use crate::{emit, next_arg, next_path, read_text};

const JOURNEY_USE: &str = "\
Usage: cargo xtask journey (--check-schema | --lint) [OPTIONS]
       cargo xtask journey run <ID> [OPTIONS]   (see `cargo xtask journey run --help`)

Options:
  --check-schema               Validate data/journeys/ INDEX.toml, layout, journey.toml files, and INV-WEDGE-01 crate paths
  --lint                       Run INV-WEDGE-01 identifier and constant-and-branch lints over workspace crates
  --journeys-dir PATH          Path to data/journeys/ (default: <workspace_root>/data/journeys)
  --schedule PATH              Path to registries/schedule.toml (default: <workspace_root>/registries/schedule.toml)
  --metadata PATH              Path to cargo metadata JSON (default: live `cargo metadata --format-version 1 --no-deps --locked`)
  --confidential-labels PATH   Path to confidential product labels TOML (default: registries/confidential_labels.toml if present)
  --json                       Emit machine-readable JSON
  -h, --help                   Show this message
";

const CHECK_LOG_USE: &str = "Usage: cargo xtask check-log <FILE.jsonl> [--json] [-h|--help]\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyCheckVerdict {
    pub journeys_checked: usize,
    pub schema_findings: Vec<SchemaFinding>,
    pub wedge_findings: Vec<WedgeFinding>,
}

impl JourneyCheckVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.schema_findings.is_empty() && self.wedge_findings.is_empty()
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = format!(
            "{{\"ok\":{},\"journeys_checked\":{},\"schema_findings\":{},\"wedge_findings\":[",
            self.is_ok(),
            self.journeys_checked,
            schema_findings_json(&self.schema_findings)
        );
        for (i, w) in self.wedge_findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}", w.to_json_object());
        }
        out.push_str("]}");
        out
    }
}

impl fmt::Display for JourneyCheckVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} journey: journeys_checked={}, schema_findings={}, wedge_findings={}",
            self.journeys_checked,
            self.schema_findings.len(),
            self.wedge_findings.len()
        )?;
        for s in &self.schema_findings {
            writeln!(f, "  - {s}")?;
        }
        for w in &self.wedge_findings {
            writeln!(f, "  - {w}")?;
        }
        Ok(())
    }
}

/// Load workspace metadata via `--no-deps` so stale lockfiles never block read-only journey checks.
pub fn load_journey_metadata(path: Option<&Path>) -> Result<WorkspaceMetadata, String> {
    if let Some(p) = path {
        return WorkspaceMetadata::parse_json(&read_text(p)?).map_err(|e| e.to_string());
    }
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .output()
        .map_err(|e| format!("failed to invoke `cargo metadata`: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "cargo metadata failed (exit {}): {}",
            output.status,
            stderr.trim()
        ));
    }
    let stdout = String::from_utf8(output.stdout)
        .map_err(|e| format!("non-UTF-8 output from `cargo metadata`: {e}"))?;
    WorkspaceMetadata::parse_json(&stdout).map_err(|e| e.to_string())
}

pub fn run_journey_cli(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    if args.first().map(String::as_str) == Some("run") {
        return run::run_cli(&args[1..], out, err);
    }
    let (mut check_schema, mut run_lint, mut jm) = (false, false, false);
    let (mut jdir_arg, mut sched_arg, mut meta_arg, mut conf_arg) = (None, None, None, None);
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{JOURNEY_USE}");
                return Ok(0);
            }
            "--check-schema" => {
                check_schema = true;
                i += 1;
            }
            "--lint" => {
                run_lint = true;
                i += 1;
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--journeys-dir" => jdir_arg = next_path(args, &mut i, "--journeys-dir")?,
            "--schedule" => sched_arg = next_path(args, &mut i, "--schedule")?,
            "--metadata" => meta_arg = next_path(args, &mut i, "--metadata")?,
            "--confidential-labels" => {
                conf_arg = next_path(args, &mut i, "--confidential-labels")?;
            }
            other => {
                return Err(format!(
                    "unknown option `{other}` for `journey`\n\n{JOURNEY_USE}"
                ));
            }
        }
    }
    if !check_schema && !run_lint {
        return Err(format!(
            "`journey` requires `--check-schema` and/or `--lint`\n\n{JOURNEY_USE}"
        ));
    }

    let meta = load_journey_metadata(meta_arg.as_deref())?;
    let ws_root = if meta.workspace_root.is_empty() {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        PathBuf::from(&meta.workspace_root)
    };
    let jdir = jdir_arg.unwrap_or_else(|| ws_root.join("data/journeys"));
    let conf_path = match conf_arg {
        Some(p) => Some(p),
        None => {
            let def = ws_root.join("registries/confidential_labels.toml");
            def.is_file().then_some(def)
        }
    };
    let ids = IdentifierList::load(
        jdir.is_dir().then_some(jdir.as_path()),
        conf_path.as_deref(),
    )?;

    let mut schema_findings = Vec::new();
    let mut wedge_findings = Vec::new();
    let mut journeys_checked = 0usize;

    if check_schema {
        let sched_path = sched_arg.unwrap_or_else(|| ws_root.join("registries/schedule.toml"));
        // Fail closed on missing or unreadable schedule.toml (exit 2, never pass by default).
        let sched_raw = read_text(&sched_path)?;
        let schedule =
            Schedule::parse(&sched_raw).map_err(|e| format!("{}: {e}", sched_path.display()))?;
        let tree = check_journeys_tree(&jdir, &schedule)?;
        journeys_checked = tree.specs.len();
        schema_findings.extend(tree.findings);
        if !run_lint {
            wedge_findings.extend(lint_crate_paths(&meta, &ids));
        }
    }
    if run_lint {
        let lint_v = lint_workspace(&meta, &ids)?;
        wedge_findings.extend(lint_v.findings);
    }

    let verdict = JourneyCheckVerdict {
        journeys_checked,
        schema_findings,
        wedge_findings,
    };
    Ok(emit(
        verdict.is_ok(),
        &verdict.to_string(),
        &verdict.to_json_line(),
        jm,
        out,
        err,
    ))
}

pub fn run_check_log_cli(
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, String> {
    let (mut file_arg, mut jm, mut i) = (None, false, 0usize);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CHECK_LOG_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--check" => {
                let p = next_arg(args, &mut i, "--check")?;
                file_arg = Some(PathBuf::from(p));
            }
            flag if flag.starts_with('-') => {
                return Err(format!(
                    "unknown option `{flag}` for `check-log`\n\n{CHECK_LOG_USE}"
                ));
            }
            pos => {
                if file_arg.is_some() {
                    return Err(format!(
                        "unexpected extra positional argument `{pos}`\n\n{CHECK_LOG_USE}"
                    ));
                }
                file_arg = Some(PathBuf::from(pos));
                i += 1;
            }
        }
    }
    let path = file_arg.ok_or_else(|| format!("missing `<file.jsonl>`\n\n{CHECK_LOG_USE}"))?;
    let raw = read_text(&path)?;
    let label = path.display().to_string();
    let verdict = validate_jsonl(&label, &raw);
    Ok(emit(
        verdict.is_ok(),
        &verdict.to_string(),
        &verdict.to_json_line(),
        jm,
        out,
        err,
    ))
}
