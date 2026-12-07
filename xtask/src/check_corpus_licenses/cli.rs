//! `cargo xtask check-corpus-licenses` (BD-054.01, BD-054.09).
//!
//! Exit `0`: every live check passed (hooks (9) and (10) are reported not live, never passed). Exit `1`: a finding,
//! a refused receipt, or a seal the wrapper would not run. Exit `2`: a usage or I/O error.
//!
//! Git is asked only here, and only without `--tracked-list`: `git ls-files -z`, and `git diff -z --name-only
//! --relative` plus `git show :./<path>` for staged bytes (the SPDX arm, and the hash arms when a digest set needs
//! content). These arms are local-only; on a host without `.git` (an rch worker) they fail closed unless a listing is
//! supplied.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::check09_10_hooks::LiveRightsContext;
use super::corpus::{self, TrackedSource};
use super::{Config, ci, evaluate_live, evaluate_with};

const USAGE: &str = "Usage: cargo xtask check-corpus-licenses [--workspace-root PATH] [--tracked-list PATH] [--json] \
[--log PATH] [--receipt PATH] [--verify-receipt PATH] [--seal --receipt PATH] [-h|--help]\n\
  --tracked-list PATH    a `git ls-files -z` listing (NUL- or newline-separated) instead of asking git\n\
  --log PATH             write §56.0 JSON lines (one per finding, per check and per run)\n\
  --receipt PATH         write the run's receipt (verdict bound to the corpus digest)\n\
  --verify-receipt PATH  exit 0 only if the receipt is green and bound to the current corpus\n\
  --seal                 after a green run, write --receipt and run `fchem-pack seal --write`\n";

/// The workspace root this binary was built in.
#[must_use]
pub fn default_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

struct Opts {
    root: PathBuf,
    tracked: Option<PathBuf>,
    json: bool,
    log: Option<PathBuf>,
    receipt: Option<PathBuf>,
    verify: Option<PathBuf>,
    seal: bool,
}

fn parse(args: &[String]) -> Result<Option<Opts>, String> {
    let mut o = Opts {
        root: default_root(),
        tracked: None,
        json: false,
        log: None,
        receipt: None,
        verify: None,
        seal: false,
    };
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        let mut value = || -> Result<PathBuf, String> {
            i += 1;
            args.get(i)
                .map(PathBuf::from)
                .ok_or_else(|| format!("`{flag}` requires an argument\n{USAGE}"))
        };
        match flag {
            "-h" | "--help" => return Ok(None),
            "--json" => o.json = true,
            "--seal" => o.seal = true,
            "--workspace-root" => o.root = value()?,
            "--tracked-list" => o.tracked = Some(value()?),
            "--log" => o.log = Some(value()?),
            "--receipt" => o.receipt = Some(value()?),
            "--verify-receipt" => o.verify = Some(value()?),
            other => {
                return Err(format!(
                    "unknown check-corpus-licenses option `{other}`\n{USAGE}"
                ));
            }
        }
        i += 1;
    }
    if o.seal && o.receipt.is_none() {
        return Err(format!("`--seal` needs `--receipt PATH`\n{USAGE}"));
    }
    Ok(Some(o))
}

fn write_file(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("mkdir `{}`: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("write `{}`: {e}", path.display()))
}

/// The subcommand. `Err` is a usage or I/O error (exit `2`).
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let started = Instant::now();
    let Some(o) = parse(args)? else {
        let _ = write!(out, "{USAGE}");
        return Ok(0);
    };
    let config = Config::standard();
    let source = match &o.tracked {
        Some(p) => TrackedSource::Listing(
            std::fs::read_to_string(p).map_err(|e| format!("read `{}`: {e}", p.display()))?,
        ),
        None => TrackedSource::Git,
    };
    let corpus = corpus::load(&o.root, &source, !config.deny.digests.is_empty())?;
    if let Some(p) = &o.verify {
        let text =
            std::fs::read_to_string(p).map_err(|e| format!("read `{}`: {e}", p.display()))?;
        return Ok(match ci::verify_receipt(&text, &corpus.digest) {
            Ok(()) => {
                let _ = writeln!(
                    out,
                    "PASS receipt {} is green and bound to the current corpus",
                    p.display()
                );
                0
            }
            Err(why) => {
                let _ = writeln!(err, "FAIL receipt {}: {why}", p.display());
                1
            }
        });
    }
    let rights_dir = o.root.join("data/chemreg/rights");
    let report = match std::fs::symlink_metadata(&rights_dir) {
        Ok(m) if m.is_dir() => {
            let rights_ctx = LiveRightsContext::from_workspace(&o.root)?;
            evaluate_live(&corpus, &config, &rights_ctx)
        }
        Ok(_) => {
            return Err(format!(
                "`{}` exists but is not a directory (refusing to downgrade checks 9-10 to not-live)",
                rights_dir.display()
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => evaluate_with(&corpus, &config),
        Err(e) => return Err(format!("stat `{}`: {e}", rights_dir.display())),
    };
    if let Some(p) = &o.log {
        let lines = report.log_lines(started)?;
        write_file(p, &(lines.join("\n") + "\n"))?;
    }
    if let Some(p) = &o.receipt {
        write_file(p, &ci::receipt_text(&report))?;
    }
    if o.json {
        let _ = writeln!(out, "{}", report.render_json());
    } else if report.is_ok() {
        let _ = write!(out, "{}", report.render_text());
    } else {
        let _ = write!(err, "{}", report.render_text());
    }
    if !report.is_ok() {
        return Ok(1);
    }
    if o.seal {
        // The wrapper: only a green run reaches `fchem-pack seal`, and it passes the receipt it just wrote, which
        // `fchem-pack seal --write --receipt` re-verifies against the corpus before writing anything (BD-056.04).
        // `fchem-pack seal --write` run directly without `--receipt` is not guarded (BD-052.04).
        let receipt = o
            .receipt
            .as_ref()
            .ok_or_else(|| format!("`--seal` needs `--receipt PATH`\n{USAGE}"))?;
        let status = std::process::Command::new("cargo")
            .args([
                "run",
                "--locked",
                "-q",
                "-p",
                "fchem-packs",
                "--bin",
                "fchem-pack",
                "--",
                "seal",
                "--write",
                "--root",
            ])
            .arg(&o.root)
            .arg("--receipt")
            .arg(receipt)
            .status()
            .map_err(|e| format!("spawn `cargo run -p fchem-packs --bin fchem-pack`: {e}"))?;
        if !status.success() {
            let _ = writeln!(err, "FAIL fchem-pack seal --write exited {status}");
            return Ok(1);
        }
    }
    Ok(0)
}
