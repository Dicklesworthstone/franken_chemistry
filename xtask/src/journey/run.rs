//! `cargo xtask journey run <ID>` (BD-064.06): the std-only runner. It validates the journeys tree, encodes the
//! journey's directory as the canonical bundle (the same bytes `fchem_vv::journey::bundle` hashes), hands it to the
//! `fchem-vv` `journeys` test target through `cargo test` (offloaded by the rch shim when run locally), collects the
//! target's §56.0 JSON lines and its receipt line, and writes both under `<out-root>/ledger/journeys/<id>/`.
//!
//! xtask depends on no `fchem-*` crate (§44.2): the stages run inside the target, under `fchem-runtime`'s RULE 1.1
//! envelope. The runner checks what it can without them: every collected line passes `check-log`'s reader, the
//! receipt's `spec_hash` equals xtask's own BLAKE3 of the bundle it sent (two independent BLAKE3 implementations
//! agreeing on the same bytes), the receipt names the requested journey, and its path is the one the receipt implies.
//!
//! Claims rows: the keys of `fchem-claims.json` (BD-059) travel in `FCHEM_JOURNEY_CLAIMS_ROWS`; a produced number with
//! no row is withheld and its stage red inside the target (§37.3). A missing or unreadable `fchem-claims.json` fails
//! the run (exit 2), never an empty row set by default.
//!
//! What green does NOT prove: that the child build was offloaded (the rch shim decides), that a stage stayed inside its
//! memory or core caps (cooperative at M0), or anything about journeys other than the one run.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_layers::JOURNEY_TARGET_CRATE;
use crate::journey::b3;
use crate::journey::log::validate_log_line;
use crate::journey::schema::check_journeys_tree;
use crate::json::{JsonValue, format_json_string as jstr, parse_json};
use crate::schedule::Schedule;
use crate::{next_arg, next_path, read_text};

pub const RUN_USE: &str = "\
Usage: cargo xtask journey run <ID> [OPTIONS]

Runs one journey through the fchem-vv `journeys` test target and writes its receipt and JSON lines under
<out-root>/ledger/journeys/<ID>/. Exit 0 when the journey is green or neither, 1 when it is red, 2 when it could not run.

Options:
  --journeys-dir PATH    Journeys tree (default: <workspace-root>/data/journeys)
  --out-root PATH        Where ledger/journeys/ is written (default: <workspace-root>)
  --workspace-root PATH  Workspace the target is built in (default: the current directory)
  --schedule PATH        registries/schedule.toml (default: <workspace-root>/registries/schedule.toml)
  --claims PATH          fchem-claims.json (default: <workspace-root>/fchem-claims.json)
  --phase M0..M6         Phase the journey runs at (default: M0)
  --max-attempts N       Attempts per stage, 1..=10 (default: 2)
  --json                 Print a JSON summary instead of text
  -h, --help             Show this message
";

/// Must equal `fchem_vv::journey::bundle::DOMAIN_TAG`; the receipt's `spec_hash` cross-check fails otherwise.
pub const BUNDLE_DOMAIN_TAG: &str = "fchem-vv/journey-spec/fchem.journey.v1";
/// The target's receipt line prefix (`fchem_vv::journey::entry::RECEIPT_PREFIX`).
pub const RECEIPT_PREFIX: &str = "fchem-journey-receipt ";
/// The `[[test]]` target in [`JOURNEY_TARGET_CRATE`].
pub const TARGET_TEST: &str = "journeys";
/// The bundle travels as hex in one environment string; Linux caps one at 128 KiB (`MAX_ARG_STRLEN`).
pub const MAX_BUNDLE_HEX: usize = 120 * 1024;
/// Environment the target reads, forwarded to an rch worker through `RCH_ENV_ALLOWLIST`.
pub const FORWARDED_ENV: [&str; 7] = [
    "FCHEM_JOURNEY_BUNDLE",
    "FCHEM_JOURNEY_ID",
    "FCHEM_JOURNEY_PHASE",
    "FCHEM_JOURNEY_CLAIMS_ROWS",
    "FCHEM_JOURNEY_LINKED",
    "FCHEM_JOURNEY_MAX_ATTEMPTS",
    "FCHEM_GIT_REV",
];

/// A run request.
#[derive(Debug, Clone)]
pub struct RunRequest {
    pub id: String,
    pub journeys_dir: PathBuf,
    pub out_root: PathBuf,
    pub workspace_root: PathBuf,
    pub schedule: PathBuf,
    pub claims: PathBuf,
    pub phase: String,
    pub max_attempts: u32,
}

/// What a finished run wrote.
#[derive(Debug, Clone)]
pub struct RunResult {
    pub id: String,
    pub spec_hash: String,
    pub receipt_path: PathBuf,
    pub log_path: PathBuf,
    pub receipt_text: String,
    pub receipt: JsonValue,
    pub lines: Vec<String>,
    pub colour: String,
    pub reasons: Vec<String>,
}

/// The regular files under `dir` keyed by `/`-joined relative path; names starting with `.` are skipped, a symbolic
/// link or special file is refused (the same rules as the target's bundle reader).
pub fn bundle_files(dir: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    fn walk(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        let entries =
            std::fs::read_dir(dir).map_err(|e| format!("read `{}`: {e}", dir.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("list `{}`: {e}", dir.display()))?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|n| format!("non-UTF-8 name {n:?} in `{}`", dir.display()))?;
            if name.starts_with('.') {
                continue;
            }
            let rel = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let kind = entry
                .file_type()
                .map_err(|e| format!("stat `{rel}`: {e}"))?;
            if kind.is_symlink() {
                return Err(format!("`{rel}` is a symbolic link"));
            } else if kind.is_dir() {
                walk(&entry.path(), &rel, out)?;
            } else if kind.is_file() {
                let bytes =
                    std::fs::read(entry.path()).map_err(|e| format!("read `{rel}`: {e}"))?;
                out.insert(rel, bytes);
            } else {
                return Err(format!("`{rel}` is not a regular file"));
            }
        }
        Ok(())
    }
    let mut out = BTreeMap::new();
    walk(dir, "", &mut out)?;
    Ok(out)
}

/// `frame(DOMAIN_TAG) ‖ u64le(n) ‖ (frame(path) ‖ frame(bytes))*` in path byte order, `frame(x) = u64le(len x) ‖ x`.
#[must_use]
pub fn encode_bundle(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    fn frame(out: &mut Vec<u8>, bytes: &[u8]) {
        out.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        out.extend_from_slice(bytes);
    }
    let mut out = Vec::new();
    frame(&mut out, BUNDLE_DOMAIN_TAG.as_bytes());
    out.extend_from_slice(&(files.len() as u64).to_le_bytes());
    for (path, bytes) in files {
        frame(&mut out, path.as_bytes());
        frame(&mut out, bytes);
    }
    out
}

/// The row keys (`subject_family/numerical_image/qoi`) of a claims registry file.
pub fn claims_row_keys(path: &Path) -> Result<Vec<String>, String> {
    let text = read_text(path)?;
    let reg = crate::check_chem_claims::model::Registry::parse(&text)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(reg.rows.iter().map(|r| r.key.to_string()).collect())
}

/// The target crate's normal `fchem-*` dependencies from `cargo metadata --no-deps` run in `workspace_root`.
pub fn linked_crates(workspace_root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("cargo")
        .current_dir(workspace_root)
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .output()
        .map_err(|e| format!("failed to invoke `cargo metadata`: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8(out.stdout).map_err(|e| format!("cargo metadata output: {e}"))?;
    let meta =
        crate::check_schedule::WorkspaceMetadata::parse_json(&text).map_err(|e| e.to_string())?;
    let pkg = meta
        .packages
        .iter()
        .find(|p| p.name == JOURNEY_TARGET_CRATE)
        .ok_or_else(|| format!("`{JOURNEY_TARGET_CRATE}` is not a workspace package"))?;
    let mut deps: Vec<String> = pkg
        .dependencies
        .iter()
        .filter(|d| d.kind.is_none() && d.name.starts_with("fchem-"))
        .map(|d| d.name.clone())
        .collect();
    deps.sort();
    deps.dedup();
    Ok(deps)
}

/// Prepared inputs: validated tree, the bundle, rows and links.
#[derive(Debug, Clone)]
pub struct Prepared {
    pub id: String,
    pub bundle: Vec<u8>,
    pub spec_hash: String,
    pub claims_rows: Vec<String>,
    pub linked: Vec<String>,
}

/// Validate the tree, find the journey and encode it.
pub fn prepare(req: &RunRequest) -> Result<Prepared, String> {
    let schedule_text = read_text(&req.schedule)?;
    let schedule =
        Schedule::parse(&schedule_text).map_err(|e| format!("{}: {e}", req.schedule.display()))?;
    let tree = check_journeys_tree(&req.journeys_dir, &schedule)?;
    if !tree.findings.is_empty() {
        let list: Vec<String> = tree.findings.iter().map(ToString::to_string).collect();
        return Err(format!(
            "journeys tree `{}` fails --check-schema:\n  {}",
            req.journeys_dir.display(),
            list.join("\n  ")
        ));
    }
    let index = tree.index.ok_or("journeys tree has no INDEX.toml")?;
    let entry = index
        .journeys
        .iter()
        .find(|e| e.id == req.id || e.aliases.contains(&req.id))
        .ok_or_else(|| {
            format!(
                "journey `{}` is not in {}/INDEX.toml",
                req.id,
                req.journeys_dir.display()
            )
        })?;
    let files = bundle_files(&req.journeys_dir.join(&entry.dir))?;
    let bundle = encode_bundle(&files);
    if bundle.len() * 2 > MAX_BUNDLE_HEX {
        return Err(format!(
            "journey `{}` encodes to {} bytes; the environment transport carries at most {} (OPEN: a file transport)",
            entry.id,
            bundle.len(),
            MAX_BUNDLE_HEX / 2
        ));
    }
    Ok(Prepared {
        id: entry.id.clone(),
        spec_hash: b3::hex(&b3::hash(&bundle)),
        bundle,
        claims_rows: claims_row_keys(&req.claims)?,
        linked: linked_crates(&req.workspace_root)?,
    })
}

/// The `RCH_ENV_ALLOWLIST` value: the caller's list plus [`FORWARDED_ENV`].
#[must_use]
pub fn allowlist(existing: Option<&str>) -> String {
    let mut names: Vec<&str> = existing
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    for name in FORWARDED_ENV {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(",")
}

/// Split the target's stdout into JSON lines and the one receipt line.
pub fn collect(stdout: &str) -> Result<(Vec<String>, String, String), String> {
    let mut lines = Vec::new();
    let mut receipt = None;
    for line in stdout.lines() {
        if line.starts_with("{\"ts\":") {
            lines.push(line.to_owned());
        } else if let Some(rest) = line.strip_prefix(RECEIPT_PREFIX) {
            let (path, json) = rest.split_once(' ').ok_or("receipt line without a path")?;
            if receipt
                .replace((path.to_owned(), json.to_owned()))
                .is_some()
            {
                return Err("the target printed two receipts".into());
            }
        }
    }
    let (path, json) = receipt.ok_or("the target printed no receipt")?;
    Ok((lines, path, json))
}

/// Check what the target sent back against what was asked.
pub fn verify(
    prep: &Prepared,
    lines: &[String],
    rel: &str,
    receipt_text: &str,
) -> Result<JsonValue, String> {
    let mut problems = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        for f in validate_log_line(i + 1, line) {
            if !(f.field == "git_rev" && line.contains("\"git_rev\":\"unrecorded\"")) {
                problems.push(format!("line {}: {} {}", i + 1, f.rule, f.detail));
            }
        }
    }
    let receipt = parse_json(receipt_text).map_err(|e| format!("receipt is not JSON: {e}"))?;
    let field = |k: &str| {
        receipt
            .as_object()
            .and_then(|o| o.get(k))
            .and_then(JsonValue::as_str)
    };
    if field("journey") != Some(prep.id.as_str()) {
        problems.push(format!(
            "receipt journey {:?}, requested {}",
            field("journey"),
            prep.id
        ));
    }
    if field("spec_hash") != Some(prep.spec_hash.as_str()) {
        problems.push(format!(
            "receipt spec_hash {:?} differs from xtask's BLAKE3 of the bundle sent ({})",
            field("spec_hash"),
            prep.spec_hash
        ));
    }
    let rev: String = field("git_rev").unwrap_or("").chars().take(12).collect();
    let want = format!("ledger/journeys/{}/{}.{rev}.json", prep.id, prep.spec_hash);
    if rel != want || rel.split('/').any(|c| c == ".." || c.is_empty()) {
        problems.push(format!("receipt path `{rel}`, expected `{want}`"));
    }
    if problems.is_empty() {
        Ok(receipt)
    } else {
        Err(format!(
            "the target's output failed the runner's checks:\n  {}",
            problems.join("\n  ")
        ))
    }
}

/// Run the journey end to end and write its receipt and log.
pub fn run(req: &RunRequest) -> Result<RunResult, String> {
    let prep = prepare(req)?;
    let existing = std::env::var("RCH_ENV_ALLOWLIST").ok();
    let mut cmd = Command::new("cargo");
    cmd.current_dir(&req.workspace_root)
        .args([
            "test",
            "-j",
            "1",
            "--locked",
            "-p",
            JOURNEY_TARGET_CRATE,
            "--features",
            "gauntlet",
        ])
        .args([
            "--test",
            TARGET_TEST,
            "--",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("FCHEM_JOURNEY_BUNDLE", b3::hex(&prep.bundle))
        .env("FCHEM_JOURNEY_ID", &prep.id)
        .env("FCHEM_JOURNEY_PHASE", &req.phase)
        .env("FCHEM_JOURNEY_CLAIMS_ROWS", prep.claims_rows.join(","))
        .env("FCHEM_JOURNEY_LINKED", prep.linked.join(","))
        .env("FCHEM_JOURNEY_MAX_ATTEMPTS", req.max_attempts.to_string())
        .env("RCH_ENV_ALLOWLIST", allowlist(existing.as_deref()));
    let out = cmd
        .output()
        .map_err(|e| format!("failed to invoke cargo: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(40).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(format!(
            "the journeys target did not run ({}):\n{}\n{}",
            out.status,
            stdout.trim_end(),
            tail.join("\n")
        ));
    }
    let (lines, rel, receipt_text) = collect(&stdout)?;
    let receipt = verify(&prep, &lines, &rel, &receipt_text)?;
    let receipt_path = req.out_root.join(&rel);
    let log_path = receipt_path.with_extension("jsonl");
    if let Some(dir) = receipt_path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("create `{}`: {e}", dir.display()))?;
    }
    std::fs::write(&receipt_path, receipt_text.as_bytes())
        .map_err(|e| format!("write `{}`: {e}", receipt_path.display()))?;
    let mut log = String::new();
    for line in &lines {
        log.push_str(line);
        log.push('\n');
    }
    std::fs::write(&log_path, log.as_bytes())
        .map_err(|e| format!("write `{}`: {e}", log_path.display()))?;
    let verdict = receipt
        .as_object()
        .and_then(|o| o.get("verdict"))
        .and_then(JsonValue::as_object);
    let colour = verdict
        .and_then(|v| v.get("colour"))
        .and_then(JsonValue::as_str)
        .ok_or("receipt has no verdict colour")?
        .to_owned();
    let reasons = verdict
        .and_then(|v| v.get("reasons"))
        .and_then(JsonValue::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|r| r.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default();
    Ok(RunResult {
        id: prep.id,
        spec_hash: prep.spec_hash,
        receipt_path,
        log_path,
        receipt_text,
        receipt,
        lines,
        colour,
        reasons,
    })
}

/// CLI: `journey run <ID> [OPTIONS]`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut id, mut jdir, mut oroot, mut wroot, mut sched, mut claims) =
        (None, None, None, None, None, None);
    let (mut phase, mut attempts, mut jm, mut i) = ("M0".to_owned(), 2u32, false, 0usize);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{RUN_USE}");
                return Ok(0);
            }
            "--json" => {
                jm = true;
                i += 1;
            }
            "--journeys-dir" => jdir = next_path(args, &mut i, "--journeys-dir")?,
            "--out-root" => oroot = next_path(args, &mut i, "--out-root")?,
            "--workspace-root" => wroot = next_path(args, &mut i, "--workspace-root")?,
            "--schedule" => sched = next_path(args, &mut i, "--schedule")?,
            "--claims" => claims = next_path(args, &mut i, "--claims")?,
            "--phase" => {
                let p = next_arg(args, &mut i, "--phase")?;
                if crate::journey::schema::Phase::parse(p).is_none() {
                    return Err(format!("`--phase {p}` is not M0..M6\n\n{RUN_USE}"));
                }
                p.clone_into(&mut phase);
            }
            "--max-attempts" => {
                let n = next_arg(args, &mut i, "--max-attempts")?;
                attempts = n
                    .parse()
                    .ok()
                    .filter(|n| (1..=10).contains(n))
                    .ok_or_else(|| format!("`--max-attempts {n}` is not 1..=10\n\n{RUN_USE}"))?;
            }
            flag if flag.starts_with('-') => {
                return Err(format!(
                    "unknown option `{flag}` for `journey run`\n\n{RUN_USE}"
                ));
            }
            pos => {
                if id.replace(pos.to_owned()).is_some() {
                    return Err(format!("`journey run` takes one journey id\n\n{RUN_USE}"));
                }
                i += 1;
            }
        }
    }
    let id = id.ok_or_else(|| format!("`journey run` needs a journey id\n\n{RUN_USE}"))?;
    let wroot = match wroot {
        Some(p) => p,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let req = RunRequest {
        id,
        journeys_dir: jdir.unwrap_or_else(|| wroot.join("data/journeys")),
        out_root: oroot.unwrap_or_else(|| wroot.clone()),
        schedule: sched.unwrap_or_else(|| wroot.join("registries/schedule.toml")),
        claims: claims.unwrap_or_else(|| wroot.join("fchem-claims.json")),
        workspace_root: wroot,
        phase,
        max_attempts: attempts,
    };
    let r = run(&req)?;
    let red = r.colour == "red";
    if jm {
        let reasons: Vec<String> = r.reasons.iter().map(|s| jstr(s)).collect();
        let _ = writeln!(
            out,
            "{{\"ok\":{},\"journey\":{},\"colour\":{},\"reasons\":[{}],\"spec_hash\":{},\"receipt\":{},\"log\":{},\"lines\":{}}}",
            !red,
            jstr(&r.id),
            jstr(&r.colour),
            reasons.join(","),
            jstr(&r.spec_hash),
            jstr(&r.receipt_path.to_string_lossy()),
            jstr(&r.log_path.to_string_lossy()),
            r.lines.len()
        );
    } else {
        let mut text = String::new();
        for line in &r.lines {
            let _ = writeln!(text, "{line}");
        }
        let tag = if red { "FAIL" } else { "PASS" };
        let _ = writeln!(
            text,
            "{tag} journey run {}: {} (spec_hash {}); receipt {}; log {} ({} lines, blake3 {})",
            r.id,
            r.colour,
            r.spec_hash,
            r.receipt_path.display(),
            r.log_path.display(),
            r.lines.len(),
            b3::hex(&b3::hash((r.lines.join("\n") + "\n").as_bytes()))
        );
        for reason in &r.reasons {
            let _ = writeln!(text, "  - {reason}");
        }
        let _ = if red {
            write!(err, "{text}")
        } else {
            write!(out, "{text}")
        };
    }
    Ok(i32::from(red))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowlist_keeps_the_callers_names_and_adds_ours_once() {
        let a = allowlist(Some("FOO, FCHEM_GIT_REV"));
        assert!(
            a.starts_with("FOO,FCHEM_GIT_REV,FCHEM_JOURNEY_BUNDLE"),
            "{a}"
        );
        assert_eq!(a.matches("FCHEM_GIT_REV").count(), 1);
        assert_eq!(allowlist(None).split(',').count(), FORWARDED_ENV.len());
    }

    #[test]
    fn collect_takes_json_lines_and_exactly_one_receipt() {
        let out = "noise\n{\"ts\":1}\nfchem-journey-receipt ledger/journeys/J/x.y.json {\"a\":1}\ntest ok\n";
        let (lines, path, json) = collect(out).expect("one receipt");
        assert_eq!(
            (lines.len(), path.as_str(), json.as_str()),
            (1, "ledger/journeys/J/x.y.json", "{\"a\":1}")
        );
        assert!(collect("{\"ts\":1}\n").is_err());
        let twice = format!("{out}fchem-journey-receipt p {{}}\n");
        assert!(collect(&twice).is_err());
    }

    #[test]
    fn the_encoding_is_framed_and_ordered() {
        let files = BTreeMap::from([
            ("b".to_owned(), b"2".to_vec()),
            ("a".to_owned(), Vec::new()),
        ]);
        let enc = encode_bundle(&files);
        let tag = BUNDLE_DOMAIN_TAG.len();
        assert_eq!(&enc[..8], &(tag as u64).to_le_bytes());
        assert_eq!(&enc[8 + tag..16 + tag], &2u64.to_le_bytes());
        assert_eq!(&enc[16 + tag..24 + tag], &1u64.to_le_bytes());
        assert_eq!(enc[24 + tag], b'a');
        assert_eq!(enc.len(), 8 + tag + 8 + (8 + 1 + 8) + (8 + 1 + 8 + 1));
    }
}
