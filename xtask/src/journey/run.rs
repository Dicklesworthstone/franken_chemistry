//! `cargo xtask journey run <ID>` (BD-064.06): the std-only runner. It validates the journeys tree, encodes the
//! journey's directory as the canonical bundle (the same bytes `fchem_vv::journey::bundle` hashes), hands it to the
//! `fchem-vv` `journeys` test target through `cargo test` (offloaded by the rch shim when run locally), collects the
//! target's §56.0 JSON lines and its receipt line, and writes both under `<out-root>/ledger/journeys/<id>/`. The
//! target's output arrives on stdout when no shim intervenes and on stderr through the rch shim, so both streams are
//! captured and the lines are taken from the one stream that carries the target's log trailer (on both or on neither,
//! the run is refused).
//!
//! xtask depends on no `fchem-*` crate (§44.2): the stages run inside the target, under `fchem-runtime`'s RULE 1.1
//! envelope. The runner checks what it can without them: the collected lines match the count and BLAKE3 of the
//! target's own log trailer (none lost or altered, whichever stream carried them), every collected line passes
//! `check-log`'s reader, the receipt's
//! `spec_hash` equals xtask's own BLAKE3 of the bundle it sent (two independent BLAKE3 implementations agreeing on the
//! same bytes), the receipt names the requested journey and profile, and its path is the one the receipt implies.
//!
//! Claims rows: the keys of `fchem-claims.json` (BD-059) travel in `FCHEM_JOURNEY_CLAIMS_ROWS`; a produced number with
//! no row is withheld and its stage red inside the target (§37.3). A missing or unreadable `fchem-claims.json` fails
//! the run (exit 2), never an empty row set by default.
//!
//! With `--merge-base`, read the installed baseline and candidate events without promoting the result.
//! Standalone ledger (BD-068.01): every `*.event` file of `<out-root>/ledger/invalidations/` travels, bytes and names
//! unchanged, in `FCHEM_JOURNEY_EVENTS`, and the journey's baseline (its last clean receipt for this profile,
//! `<out-root>/ledger/journeys/<id>/baseline[.<profile>].json`) in `FCHEM_JOURNEY_BASELINE`. The target loads the events
//! through `EventRegister::load_dir` (a rejected record is reported and derives nothing), hands the register and the
//! invalidations `ratchet::derive` yields against the baseline to the runner, and applies `ratchet::apply` before it
//! prints the receipt (`fchem_vv::journey::ledger`). The runner requires the target's one `fchem-journey-ratchet` line
//! and a context per stage in the receipt (the ratchet ran), reports what the ratchet loaded, rejected and found, and
//! makes a receipt the baseline only when it is clean: not red, integrity `pass`, run completed and no invalidation
//! ([U] default: a receipt with derived invalidations never becomes the baseline, so an event's target stays
//! derivable).
//!
//! What green does NOT prove: that the child build was offloaded (the rch shim decides), that a stage stayed inside its
//! memory or core caps (cooperative at M0), or anything about journeys other than the one run.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_layers::JOURNEY_TARGET_CRATE;
use crate::journey::b3;
use crate::journey::log::validate_log_line;
use crate::journey::schema::{AllowedOutcome, check_journeys_tree};
use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};
use crate::schedule::Schedule;
use crate::{next_arg, next_path, read_text};

pub const RUN_USE: &str = "\
Usage: cargo xtask journey run <ID> [OPTIONS]

Runs one journey through the fchem-vv `journeys` test target and writes its receipt and JSON lines under
<out-root>/ledger/journeys/<ID>/. Exit 0 when the journey is green or neither, 1 when it is red, 2 when it could not run.

Options:
  --journeys-dir PATH    Journeys tree (default: <workspace-root>/data/journeys)
  --out-root PATH        Where ledger/ is read (invalidations/, the baseline) and written (default: <workspace-root>)
  --merge-base SHA       Compare to the committed baseline and run with the candidate's events, without updating it
  --workspace-root PATH  Workspace the target is built in (default: the current directory)
  --schedule PATH        registries/schedule.toml (default: <workspace-root>/registries/schedule.toml)
  --claims PATH          fchem-claims.json (default: <workspace-root>/fchem-claims.json)
  --phase M0..M6         Phase the journey runs at (default: M0)
  --max-attempts N       Attempts per stage, 1..=10 (default: 2)
  --profile NAME         The profile to run; required when journey.toml declares `profiles`, refused otherwise
  --bead BD-N[.M]        The bead every JSON line of the run names (default: the harness's own BD-064 beads)
  --json                 Print a JSON summary with the verified receipt in result and both file digests
  -h, --help             Show this message
";

/// Must equal `fchem_vv::journey::bundle::DOMAIN_TAG`; the receipt's `spec_hash` cross-check fails otherwise.
pub const BUNDLE_DOMAIN_TAG: &str = "fchem-vv/journey-spec/fchem.journey.v1";
/// The target's receipt line prefix (`fchem_vv::journey::entry::RECEIPT_PREFIX`).
pub const RECEIPT_PREFIX: &str = "fchem-journey-receipt ";
/// The `[[test]]` target in [`JOURNEY_TARGET_CRATE`].
pub const TARGET_TEST: &str = "journeys";
/// The one test of [`TARGET_TEST`] a run executes. The target also replays the committed receipts, and that needs a
/// receipt for the current journey files: a run must not wait for the receipt it is there to write.
pub const TARGET_CASE: &str = "journey_target";
/// The bundle travels as hex in one environment string; Linux caps one at 128 KiB (`MAX_ARG_STRLEN`).
pub const MAX_BUNDLE_HEX: usize = 120 * 1024;
/// The ledger directory of registered invalidation events, under the out root (`fchem_vv` `EventRegister::load_dir`).
pub const EVENTS_DIR: &str = "ledger/invalidations";
/// The target's ratchet summary line prefix (`fchem_vv::journey::ledger::RATCHET_PREFIX`).
pub const RATCHET_PREFIX: &str = "fchem-journey-ratchet ";
/// Environment the target reads, forwarded to an rch worker through `RCH_ENV_ALLOWLIST`.
pub const FORWARDED_ENV: [&str; 11] = [
    "FCHEM_JOURNEY_BUNDLE",
    "FCHEM_JOURNEY_PROFILE",
    "FCHEM_JOURNEY_BEAD",
    "FCHEM_JOURNEY_ID",
    "FCHEM_JOURNEY_PHASE",
    "FCHEM_JOURNEY_CLAIMS_ROWS",
    "FCHEM_JOURNEY_LINKED",
    "FCHEM_JOURNEY_MAX_ATTEMPTS",
    "FCHEM_GIT_REV",
    "FCHEM_JOURNEY_EVENTS",
    "FCHEM_JOURNEY_BASELINE",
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
    /// The profile (`--profile`); the target refuses a missing one when the journey declares profiles.
    pub profile: Option<String>,
    /// The bead the run's JSON lines name (`--bead`).
    pub bead: Option<String>,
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
    /// The target's ratchet summary (JSON).
    pub ratchet: String,
    /// The event files sent.
    pub events_sent: Vec<String>,
    /// Whether the receipt became the baseline.
    pub baseline_updated: bool,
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
    reg.rows
        .iter()
        // Keep historical rows in the registry. A replacement must have its own binding.
        .filter(|r| r.superseded_by.is_none())
        .map(|r| {
            crate::check_chem_claims::check::check_journey_binding(r)?;
            Ok(r.key.to_string())
        })
        .collect()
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
    pub git_rev: String,
    pub phase: String,
    pub stages: Vec<String>,
    pub bundle: Vec<u8>,
    pub spec_hash: String,
    pub claims_rows: Vec<String>,
    pub linked: Vec<String>,
    pub profile: Option<String>,
}

/// Validate the tree, find the journey and encode it.
pub fn prepare(req: &RunRequest) -> Result<Prepared, String> {
    prepare_with_owners(req).map(|(prepared, _)| prepared)
}

// The target hashes each stage owner's contract, even for stages that
// have not reached their first phase and crates not linked by the target.
fn prepare_with_owners(req: &RunRequest) -> Result<(Prepared, BTreeSet<String>), String> {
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
    let stages = &tree
        .specs
        .iter()
        .find(|s| s.id == entry.id)
        .ok_or("missing scheduled journey")?
        .stages;
    let owners = stages.iter().map(|s| s.owner_crate.clone()).collect();
    let prepared = Prepared {
        id: entry.id.clone(),
        git_rev: super::run_log::git_rev(),
        phase: req.phase.clone(),
        stages: stages.iter().map(|s| s.name.clone()).collect(),
        spec_hash: b3::hex(&b3::hash(&bundle)),
        bundle,
        claims_rows: claims_row_keys(&req.claims)?,
        linked: linked_crates(&req.workspace_root)?,
        profile: req.profile.clone(),
    };
    Ok((prepared, owners))
}

pub(crate) fn ledger_event_names(root: &Path) -> Result<Vec<String>, String> {
    let dir = root.join(EVENTS_DIR);
    match std::fs::symlink_metadata(&dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        Ok(m) if m.is_dir() => {}
        _ => return Err(format!("cannot read event directory {}", dir.display())),
    }
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .map_err(|e| format!("list `{}`: {e}", dir.display()))?
        .map(|e| {
            e.map_err(|e| format!("list `{}`: {e}", dir.display()))?
                .file_name()
                .into_string()
                .map_err(|_| format!("non-UTF-8 name in {}", dir.display()))
        })
        .collect::<Result<_, _>>()?;
    names.retain(|n| n.ends_with(".event"));
    names.sort();
    for name in &names {
        let path = dir.join(name);
        if !std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
            return Err(format!("`{}` is not a regular file", path.display()));
        }
    }
    Ok(names)
}

/// The `FCHEM_JOURNEY_EVENTS` value for `<out_root>/ledger/invalidations/` (`<hex name>:<hex bytes>` per `*.event`
/// file, sorted, joined by `,`) and the file names. A missing directory sends none.
///
/// # Errors
/// An unreadable directory or file, or a `*.event` entry that is not a regular file (fail closed).
pub fn ledger_events(out_root: &Path) -> Result<(String, Vec<String>), String> {
    let dir = out_root.join(EVENTS_DIR);
    let names = ledger_event_names(out_root)?;
    let mut parts = Vec::new();
    for name in &names {
        let path = dir.join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("read `{}`: {e}", path.display()))?;
        parts.push(format!("{}:{}", b3::hex(name.as_bytes()), b3::hex(&bytes)));
    }
    Ok((parts.join(","), names))
}

/// Where the journey's baseline receipt for `profile` is kept.
#[must_use]
pub fn baseline_path(out_root: &Path, id: &str, profile: Option<&str>) -> PathBuf {
    let name = match profile {
        Some(p) => format!("baseline.{p}.json"),
        None => "baseline.json".to_owned(),
    };
    out_root.join("ledger/journeys").join(id).join(name)
}

/// The baseline receipt's text, when one is kept; it must name `id` and `profile`.
///
/// # Errors
/// An unreadable baseline, or one for another journey or profile.
pub fn read_baseline(
    out_root: &Path,
    id: &str,
    profile: Option<&str>,
) -> Result<Option<String>, String> {
    let path = baseline_path(out_root, id, profile);
    match std::fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Ok(m) if m.is_file() => {}
        _ => return Err(format!("cannot read regular baseline {}", path.display())),
    }
    let text = read_text(&path)?;
    check_baseline(&text, &path, id, profile)?;
    Ok(Some(text))
}

fn check_baseline(text: &str, path: &Path, id: &str, profile: Option<&str>) -> Result<(), String> {
    let json = parse_json_strict(text)
        .map_err(|e| format!("baseline `{}` is not JSON: {e}", path.display()))?;
    let o = json.as_object();
    let journey = o.and_then(|o| o.get("journey")).and_then(JsonValue::as_str);
    let prof = o.and_then(|o| o.get("profile"));
    if journey != Some(id) || prof != Some(&profile_value(profile)) {
        return Err(format!(
            "baseline `{}` is journey {journey:?} profile {prof:?}, not `{id}` profile {profile:?}",
            path.display()
        ));
    }
    if !clean_receipt(&json) {
        return Err(format!(
            "baseline {} is not a clean receipt",
            path.display()
        ));
    }
    Ok(())
}

pub(crate) fn profile_value(profile: Option<&str>) -> JsonValue {
    profile.map_or(JsonValue::Null, |p| JsonValue::String(p.to_owned()))
}

/// Both fields describe a claim made by this stage. A refusal may explain a
/// denial in its outputs, but it cannot carry an admitted claim.
pub(crate) fn stage_has_claim(stage: &JsonValue) -> bool {
    ["claim_colour", "admission_policy"]
        .iter()
        .any(|key| !matches!(at(stage, &[key]), None | Some(JsonValue::Null)))
}

/// Mirror fchem-vv's journey_verdict before trusting a target or reusing a
/// baseline. Matching a log only proves that the target repeated its claims.
fn checked_verdict(receipt: &JsonValue) -> Result<&'static str, String> {
    let failed = match at(receipt, &["integrity", "status"]).and_then(JsonValue::as_str) {
        Some("pass") => false,
        Some("fail") => true,
        _ => return Err("invalid journey integrity status".into()),
    };
    let cancelled = match at(receipt, &["run_outcome", "status"]).and_then(JsonValue::as_str) {
        Some("completed") => false,
        Some("cancelled") => true,
        _ => return Err("invalid journey run status".into()),
    };
    let stages = at(receipt, &["stages"])
        .and_then(JsonValue::as_array)
        .filter(|rows| !rows.is_empty())
        .ok_or("journey verdict without stages")?;
    let mut red = failed || cancelled;
    let mut green = false;
    let mut names = BTreeSet::new();
    for stage in stages {
        let name = at(stage, &["name"])
            .and_then(JsonValue::as_str)
            .filter(|name| !name.is_empty())
            .ok_or("missing journey stage name")?;
        if !names.insert(name) {
            return Err(format!("duplicate journey stage {name}"));
        }
        let kind = at(stage, &["outcome", "kind"]).and_then(JsonValue::as_str);
        let colour = at(stage, &["verdict", "colour"]).and_then(JsonValue::as_str);
        // Keep the fields required by fchem-vv's v1 outcome decoder. A
        // matching green log cannot replace a missing refusal explanation.
        let field = |key: &str| at(stage, &["outcome", key]);
        let text = |key: &str| field(key).and_then(JsonValue::as_str);
        let valid = match kind {
            Some("Refused") => text("code").is_some() && text("decides").is_some(),
            Some("Indeterminate") => field("flipping")
                .and_then(JsonValue::as_array)
                .is_some_and(|items| items.iter().all(|v| v.as_str().is_some())),
            Some("Absent") => text("crate_name").is_some_and(|owner| {
                Some(owner) == at(stage, &["owner_crate"]).and_then(JsonValue::as_str)
            }),
            Some("Failed") => text("error").is_some(),
            _ => true,
        };
        if !valid {
            return Err(format!("malformed journey stage outcome {kind:?}"));
        }
        match (kind, colour) {
            (Some("Absent"), Some("neither")) => {
                // The log and the receipt can agree on impossible work.
                let no_entries =
                    |key: &str| at(stage, &[key]).is_none_or(|v| v.as_array() == Some(&[][..]));
                if at(stage, &["attempts"]).and_then(JsonValue::as_u64) != Some(0)
                    || at(stage, &["consumed"]).and_then(JsonValue::as_array) != Some(&[][..])
                    || !no_entries("produced")
                    || !no_entries("spans")
                    || at(stage, &["charged_ms"]).is_some_and(|v| v.as_u64() != Some(0))
                    || stage_has_claim(stage)
                {
                    return Err("absent journey stage records activity".into());
                }
            }
            (Some("Refused" | "Indeterminate"), Some("green")) if stage_has_claim(stage) => {
                return Err("green journey stage claims a result without an evaluation".into());
            }
            (Some("Evaluated" | "Refused" | "Indeterminate"), Some("green")) => green = true,
            (Some("Evaluated" | "Refused" | "Indeterminate" | "Failed"), Some("red")) => red = true,
            _ => {
                return Err(format!(
                    "invalid verdict for stage {name}: {kind:?} / {colour:?}"
                ));
            }
        }
    }
    // Baselines are checked without the candidate's schedule. The older
    // receipt can lack contexts, but cannot give two answers for one stage.
    if let Some(contexts) = at(receipt, &["contexts"]) {
        for row in contexts.as_array().ok_or("invalid journey contexts")? {
            let stage = at(row, &["stage"])
                .and_then(JsonValue::as_str)
                .ok_or("missing stage for context")?;
            if !names.remove(stage) {
                return Err(format!("unknown or duplicate stage context {stage}"));
            }
        }
    }
    let expected = if red {
        "red"
    } else if green {
        "green"
    } else {
        "neither"
    };
    if at(receipt, &["verdict", "colour"]).and_then(JsonValue::as_str) != Some(expected) {
        return Err(format!("inconsistent journey verdict: expected {expected}"));
    }
    Ok(expected)
}

/// A baseline needs a consistent verdict, no red and no invalidations.
#[must_use]
pub fn clean_receipt(receipt: &JsonValue) -> bool {
    matches!(checked_verdict(receipt), Ok("green" | "neither"))
        && at(receipt, &["invalidations"])
            .and_then(JsonValue::as_array)
            .is_some_and(<[JsonValue]>::is_empty)
}

// A profile has one pointer across all milestones. An earlier-phase run can
// still produce useful output, but its absent stages cannot replace the
// evidence needed when the later milestone next runs.
fn may_refresh_baseline(prior: Option<&str>, current: &JsonValue) -> bool {
    let phase = |receipt: &JsonValue| {
        at(receipt, &["phase"])
            .and_then(JsonValue::as_str)
            .and_then(crate::journey::schema::Phase::parse)
    };
    let Some(next) = phase(current) else {
        return false;
    };
    clean_receipt(current)
        && prior.is_none_or(|text| {
            parse_json_strict(text)
                .ok()
                .and_then(|old| phase(&old))
                .is_some_and(|previous| previous <= next)
        })
}

/// The target's one ratchet line, from either stream (libtest may prefix it).
///
/// # Errors
/// None or more than one.
pub fn ratchet_line(stdout: &str, stderr: &str) -> Result<String, String> {
    let found: Vec<&str> = stdout
        .lines()
        .chain(stderr.lines())
        .filter_map(|l| {
            l.find(RATCHET_PREFIX)
                .map(|at| &l[at + RATCHET_PREFIX.len()..])
        })
        .collect();
    match found.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err("the target printed no ratchet line: the outcome ratchet was not applied".into()),
        _ => Err("the target printed more than one ratchet line".into()),
    }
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

/// The target's log trailer after its JSON lines (`fchem_vv::harness::log::emit` for `journey_run.jsonl`):
/// `log journey_run.jsonl lines <n> blake3 <hex64>`, the count and BLAKE3 of the newline-terminated lines.
pub const LOG_TRAILER_PREFIX: &str = "log journey_run.jsonl lines ";

/// Pick the one stream that carries the target's log trailer and [`collect`] from it. Run locally, the rch shim
/// delivers the remote test's output on stderr; run where no shim intervenes (nested on an rch worker), it is on
/// stdout. Exactly one stream must carry the trailer: on both or on neither, nothing says which lines are the
/// target's, so the run is refused. The count and BLAKE3 check in [`collect`] holds whichever stream it was.
pub fn collect_streams(
    stdout: &str,
    stderr: &str,
) -> Result<(Vec<String>, String, String), String> {
    let carries = |text: &str| text.lines().any(|line| line.contains(LOG_TRAILER_PREFIX));
    match (carries(stdout), carries(stderr)) {
        (true, false) => collect(stdout).map_err(|e| format!("{e} (collected from stdout)")),
        (false, true) => collect(stderr).map_err(|e| format!("{e} (collected from stderr)")),
        (true, true) => Err(
            "the target's log trailer is on both stdout and stderr: refusing to guess which stream is the target's"
                .into(),
        ),
        (false, false) => Err("the target printed no log trailer on stdout or on stderr".into()),
    }
}

/// Split one stream of the target's output into JSON lines and the one receipt line. The lines collected must match
/// the target's own trailer (count and BLAKE3), so a line lost or altered on the way (a libtest prefix, interleaved
/// output) fails the run instead of leaving a shorter log.
pub fn collect(stream: &str) -> Result<(Vec<String>, String, String), String> {
    let mut lines = Vec::new();
    let mut receipt = None;
    let mut trailer = None;
    for line in stream.lines() {
        if let Some(rest) = line.strip_prefix(RECEIPT_PREFIX) {
            let (path, json) = rest.split_once(' ').ok_or("receipt line without a path")?;
            if receipt
                .replace((path.to_owned(), json.to_owned()))
                .is_some()
            {
                return Err("the target printed two receipts".into());
            }
        // libtest prints `test <name> ... ` without a newline before a `--nocapture` test's own output, so the
        // target's first line can follow that prefix (BD-067.08 found the spec-hash line dropped this way).
        } else if let Some(at) = line.find("{\"ts\":") {
            lines.push(line[at..].to_owned());
        } else if let Some(at) = line.find(LOG_TRAILER_PREFIX)
            && trailer.replace(line[at..].to_owned()).is_some()
        {
            return Err("the target printed two log trailers".into());
        }
    }
    let trailer = trailer.ok_or("the target printed no log trailer")?;
    let mut text = String::new();
    for line in &lines {
        text.push_str(line);
        text.push('\n');
    }
    let want = format!(
        "{LOG_TRAILER_PREFIX}{} blake3 {}",
        lines.len(),
        b3::hex(&b3::hash(text.as_bytes()))
    );
    if trailer != want {
        return Err(format!(
            "the collected log differs from the target's: the target printed `{trailer}`, xtask collected `{want}`"
        ));
    }
    let (path, json) = receipt.ok_or("the target printed no receipt")?;
    Ok((lines, path, json))
}

/// The last `n` lines of `text`, for an error message.
fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

fn at<'a>(row: &'a JsonValue, path: &[&str]) -> Option<&'a JsonValue> {
    path.iter().try_fold(row, |v, key| v.as_object()?.get(*key))
}

/// Check the ordered records emitted by fchem-vv's journey entry point. The
/// trailer binds the receipt bytes but cannot prove any stage lines survived.
fn verify_stage_log(rows: &[JsonValue], receipt: &JsonValue, spec: &str) -> Result<(), String> {
    let stages = at(receipt, &["stages"])
        .and_then(JsonValue::as_array)
        .ok_or("missing receipt stages")?;
    let exercised = at(receipt, &["crates_exercised"])
        .and_then(JsonValue::as_array)
        .ok_or("missing receipt crates_exercised")?;
    let Some((header, rows)) = rows.split_first() else {
        return Err("missing spec-hash log line".into());
    };
    let same_run = |row: &JsonValue| {
        at(row, &["journey"]) == at(receipt, &["journey"])
            && at(row, &["inputs", "spec_hash"]).and_then(JsonValue::as_str) == Some(spec)
    };
    if at(header, &["stage"]).and_then(JsonValue::as_str) != Some("spec-hash")
        || !same_run(header)
        || at(header, &["crate"]).and_then(JsonValue::as_str) != Some("fchem-vv")
        || at(header, &["outcome"]).and_then(JsonValue::as_str) != Some("Evaluated")
        || at(header, &["profile"]) != at(receipt, &["profile"])
    {
        return Err("spec-hash line differs from journey receipt".into());
    }
    let (groups, remainder) = rows.as_chunks::<3>();
    if !remainder.is_empty() || groups.len() != stages.len() {
        return Err("expected one stage, reach and no-stub line per receipt stage".into());
    }
    for (stage, [row, reach, no_stub]) in stages.iter().zip(groups) {
        let name = at(stage, &["name"])
            .and_then(JsonValue::as_str)
            .ok_or("missing stage name")?;
        let record = at(row, &["inputs", "stage_record"]).and_then(JsonValue::as_str);
        let outcome = at(row, &["outcome"]).and_then(JsonValue::as_str);
        if !same_run(row)
            || at(row, &["stage"]).and_then(JsonValue::as_str) != Some(name)
            || at(row, &["crate"]) != at(stage, &["owner_crate"])
            || at(row, &["outcome"]) != at(stage, &["outcome", "kind"])
            || at(row, &["refusal"]).and_then(JsonValue::as_str)
                != at(stage, &["outcome", "code"]).and_then(JsonValue::as_str)
            || at(row, &["verdict"]) != at(stage, &["verdict", "colour"])
            || at(row, &["attempts"]).and_then(JsonValue::as_u64).is_none()
            || at(row, &["attempts"]) != at(stage, &["attempts"])
            || record.is_none()
        {
            return Err(format!("log differs from receipt stage {name}"));
        }
        for (prefix, check) in [("reach", reach), ("no-stub", no_stub)] {
            if at(check, &["stage"]).and_then(JsonValue::as_str)
                != Some(&format!("{prefix}/{name}"))
                || at(check, &["journey_id"]) != at(receipt, &["journey"])
                || at(check, &["inputs", "stage_record"]).and_then(JsonValue::as_str) != record
            {
                return Err(format!("{prefix} log differs from stage {name}"));
            }
        }
        // Mirror entry::execute. Reach counts consumed operations, including
        // repeated uses of one crate. Unrun stages have no no-stub result.
        let consumed = at(stage, &["consumed"])
            .and_then(JsonValue::as_array)
            .ok_or_else(|| format!("missing consumed operations for {name}"))?;
        let mut counted = 0_u64;
        for operation in consumed {
            let krate = at(operation, &["crate"])
                .filter(|k| k.as_str().is_some())
                .ok_or_else(|| format!("missing consumed crate for {name}"))?;
            counted += u64::from(exercised.contains(krate));
        }
        if at(reach, &["outcome"]).and_then(JsonValue::as_str) != Some("PASS")
            || at(reach, &["consumed"]).and_then(JsonValue::as_u64) != Some(consumed.len() as u64)
            || at(reach, &["counted"]).and_then(JsonValue::as_u64) != Some(counted)
        {
            return Err(format!("inconsistent reach result for {name}"));
        }
        let ran = !matches!(outcome, Some("Absent" | "Failed"));
        let consistent = match at(no_stub, &["outcome"]).and_then(JsonValue::as_str) {
            Some("Unavailable") => !ran,
            Some("PASS") => ran,
            Some("FAIL") => {
                ran && at(row, &["verdict"]).and_then(JsonValue::as_str) == Some("red")
                    && at(receipt, &["verdict", "colour"]).and_then(JsonValue::as_str)
                        == Some("red")
            }
            _ => false,
        };
        if !consistent {
            return Err(format!("inconsistent no-stub result for {name}"));
        }
    }
    Ok(())
}

/// The target's final log record binds the exact receipt, including its profile.
/// A log digest and a receipt digest individually cannot detect a mixed pair.
pub(crate) fn verify_log<'a>(
    lines: impl Iterator<Item = &'a str>,
    rev: &str,
    receipt: &JsonValue,
    body: &str,
) -> Result<(), String> {
    let mut end = None;
    let mut rows = Vec::new();
    for (i, line) in lines.enumerate() {
        let row = parse_json_strict(line).map_err(|e| format!("log line {}: {e}", i + 1))?;
        let fields = row.as_object().ok_or("invalid journey log row")?;
        if fields.get("git_rev").and_then(JsonValue::as_str) != Some(rev) {
            return Err(format!("line {}: git_rev differs from {rev}", i + 1));
        }
        for f in validate_log_line(i + 1, line) {
            if !(f.field == "git_rev" && rev == super::run_log::UNRECORDED_REV) {
                return Err(format!("line {}: {} {}", i + 1, f.rule, f.detail));
            }
        }
        if end.is_some() {
            return Err("unexpected line after journey receipt".into());
        }
        if fields.get("stage").and_then(JsonValue::as_str) == Some("receipt") {
            end = Some(row);
        } else {
            rows.push(row);
        }
    }
    let last = end
        .as_ref()
        .and_then(JsonValue::as_object)
        .ok_or("missing receipt log line")?;
    let inputs = last
        .get("inputs")
        .and_then(JsonValue::as_object)
        .ok_or("missing receipt inputs")?;
    let result = receipt.as_object().ok_or("invalid receipt")?;
    let spec = result
        .get("spec_hash")
        .and_then(JsonValue::as_str)
        .ok_or("missing spec_hash")?;
    if last.get("journey") != result.get("journey")
        || last.get("profile") != result.get("profile")
        || last.get("crate").and_then(JsonValue::as_str) != Some("fchem-vv")
        || last.get("outcome").and_then(JsonValue::as_str) != Some("Evaluated")
        || last.get("verdict").and_then(JsonValue::as_str).is_none()
        || last.get("verdict") != at(receipt, &["verdict", "colour"])
        || inputs.get("spec_hash").and_then(JsonValue::as_str) != Some(&format!("b3:{spec}"))
        || inputs.get("receipt").and_then(JsonValue::as_str) != Some(&b3::digest(body.as_bytes()))
    {
        return Err("journey log belongs to a different receipt".into());
    }
    verify_stage_log(&rows, receipt, &format!("b3:{spec}"))?;
    checked_verdict(receipt).map(|_| ())
}

/// Check what the target sent back against what was asked.
pub fn verify(
    prep: &Prepared,
    lines: &[String],
    rel: &str,
    receipt_text: &str,
) -> Result<JsonValue, String> {
    let mut problems = Vec::new();
    let receipt =
        parse_json_strict(receipt_text).map_err(|e| format!("receipt is not strict JSON: {e}"))?;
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
    if field("git_rev") != Some(&prep.git_rev) || field("phase") != Some(&prep.phase) {
        problems.push(format!(
            "receipt git_rev or phase differs from {} {}",
            prep.git_rev, prep.phase
        ));
    }
    let rev: String = prep.git_rev.chars().take(12).collect();
    if receipt.as_object().and_then(|o| o.get("profile"))
        != Some(&profile_value(prep.profile.as_deref()))
    {
        problems.push(format!(
            "receipt profile {:?} differs from the profile asked for ({:?})",
            field("profile"),
            prep.profile
        ));
    }
    for (key, name) in [("stages", "name"), ("contexts", "stage")] {
        let entries = receipt
            .as_object()
            .and_then(|o| o.get(key))
            .and_then(JsonValue::as_array);
        if !entries.is_some_and(|rows| {
            rows.iter()
                .map(|r| {
                    r.as_object()
                        .and_then(|o| o.get(name))
                        .and_then(JsonValue::as_str)
                })
                .eq(prep.stages.iter().map(|s| Some(s.as_str())))
        }) {
            problems.push(format!("receipt {key} differ from the scheduled stages"));
        }
    }
    let want = match &prep.profile {
        Some(p) => format!(
            "ledger/journeys/{}/{}.{p}.{rev}.json",
            prep.id, prep.spec_hash
        ),
        None => format!("ledger/journeys/{}/{}.{rev}.json", prep.id, prep.spec_hash),
    };
    if rel != want || rel.split('/').any(|c| c == ".." || c.is_empty()) {
        problems.push(format!("receipt path `{rel}`, expected `{want}`"));
    }
    if problems.is_empty() {
        verify_log(
            lines.iter().map(String::as_str),
            &prep.git_rev,
            &receipt,
            receipt_text,
        )?;
        Ok(receipt)
    } else {
        Err(format!(
            "the target's output failed the runner's checks:\n  {}",
            problems.join("\n  ")
        ))
    }
}

/// The canonical name binds the bundle and revision, not the event register or the run.
/// Preserve that name for the first run. On replay the log digest distinguishes even two
/// identical scientific results. Publish the receipt only after writing the complete log.
fn write_run(canonical: &Path, receipt: &str, log: &str) -> Result<(PathBuf, PathBuf), String> {
    let replay = canonical.with_extension(format!("{}.json", b3::hex(&b3::hash(log.as_bytes()))));
    for path in [canonical, &replay] {
        let log_path = path.with_extension("jsonl");
        if path
            .try_exists()
            .map_err(|e| format!("inspect {}: {e}", path.display()))?
        {
            continue;
        }
        let mut file = match std::fs::File::create_new(&log_path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("create `{}`: {e}", log_path.display())),
        };
        file.write_all(log.as_bytes())
            .map_err(|e| format!("write `{}`: {e}", log_path.display()))?;
        std::fs::File::create_new(path)
            .and_then(|mut f| f.write_all(receipt.as_bytes()))
            .map_err(|e| format!("write `{}`: {e}", path.display()))?;
        return Ok((path.to_owned(), log_path));
    }
    Err(format!(
        "journey receipt or log already exists for replay {}",
        replay.display()
    ))
}

fn is_event(path: &str) -> bool {
    path.starts_with("ledger/invalidations/") && path.ends_with(".event")
}

fn is_baseline(path: &str) -> bool {
    let Some((id, name)) = path
        .strip_prefix("ledger/journeys/")
        .and_then(|p| p.split_once('/'))
    else {
        return false;
    };
    !id.is_empty()
        && !name.contains('/')
        && (name == "baseline.json"
            || name
                .strip_prefix("baseline.")
                .and_then(|s| s.strip_suffix(".json"))
                .is_some_and(|p| !p.is_empty()))
}

/// A dropped pointer still leaves a prior for this merge but silently bootstraps
/// the next one. Preserve every installed profile, even one not scheduled today.
fn check_ledger_continuity(
    old: &crate::loc::merge::Tree,
    new: &crate::loc::merge::Tree,
) -> Result<(), String> {
    for (path, entry) in old {
        if is_event(path) && new.get(path) != Some(entry) {
            return Err(format!("removed or replaced invalidation {path}"));
        }
        if is_baseline(path) && !new.get(path).is_some_and(|e| e.starts_with("100644 blob ")) {
            return Err(format!("removed or non-regular baseline {path}"));
        }
    }
    Ok(())
}

// Mirror journey::ledger::contracts. A missing contract contributes
// "unrecorded" only when both the candidate and the local tree lack it.
fn candidate_contracts(
    candidate: &crate::loc::merge::Tree,
    owners: &BTreeSet<String>,
    exists: impl Fn(&str) -> std::io::Result<bool>,
) -> Result<Vec<String>, String> {
    let mut inputs = Vec::new();
    for owner in owners {
        let path = format!("crates/{owner}/CONTRACT.md");
        if candidate.contains_key(&path) {
            // verify_files checks the candidate blob against the local bytes.
            inputs.push(path);
        } else if exists(&path).map_err(|e| format!("cannot check {path}: {e}"))? {
            return Err(format!("stage contract not in candidate: {path}"));
        }
    }
    Ok(inputs)
}

#[derive(Debug)]
struct RunLedger {
    events: String,
    names: Vec<String>,
    prior: Option<String>,
    // An updated pointer is an output to check, never an input to the ratchet.
    proposal: Option<String>,
}

/// The merge reads the previous clean pointer from the installed tree. Candidate
/// events can add withdrawals, never erase or replace an existing event.
fn merge_ledger(
    req: &RunRequest,
    base: &str,
    rev: &str,
    id: &str,
    owners: &BTreeSet<String>,
) -> Result<RunLedger, String> {
    use crate::loc::merge::{compared_trees, verify_files};
    let root = &req.workspace_root;
    if req.journeys_dir != root.join("data/journeys")
        || req.claims != root.join("fchem-claims.json")
        || req.schedule != root.join("registries/schedule.toml")
    {
        return Err("merge requires the candidate's journey, claims and schedule paths".into());
    }
    let (old, new) = compared_trees(root, base, rev)?;
    check_ledger_continuity(&old, &new)?;
    let (events, names) = ledger_events(root)?;
    let paths = new.keys().map(String::as_str);
    if !paths
        .clone()
        .filter(|p| is_event(p))
        .eq(names.iter().map(|n| format!("{EVENTS_DIR}/{n}")))
    {
        return Err("invalidation files differ from the candidate".into());
    }
    let files = bundle_files(&req.journeys_dir)?;
    if !paths
        .clone()
        .filter_map(|p| p.strip_prefix("data/journeys/"))
        .eq(files.keys().map(String::as_str))
    {
        return Err("journey files differ from the candidate".into());
    }
    let inputs = paths.filter(|p| {
        is_event(p)
            || p.starts_with("data/journeys/")
            || (p.starts_with("crates/") || p.starts_with("xtask/"))
                && (p.ends_with(".rs") || p.ends_with("/Cargo.toml"))
    });
    let contracts = candidate_contracts(&new, owners, |p| root.join(p).try_exists())?;
    verify_files(
        root,
        &new,
        inputs.chain(contracts.iter().map(String::as_str)).chain([
            "Cargo.toml",
            "Cargo.lock",
            "franken-stack.lock",
            ".cargo/config.toml",
            "registries/schedule.toml",
            "fchem-claims.json",
        ]),
    )?;
    let path = baseline_path(Path::new(""), id, req.profile.as_deref());
    let key = path.to_str().ok_or("invalid baseline path")?;
    let read_pointer = |revision: &str, entry: &str| -> Result<String, String> {
        if !entry.starts_with("100644 blob ") {
            return Err(format!("not a regular baseline {key}"));
        }
        let bytes = crate::check_stack_lock::read_git_blob(root, revision, key)
            .ok_or_else(|| format!("missing baseline blob {revision}:{key}"))?;
        String::from_utf8(bytes).map_err(|e| e.to_string())
    };
    let baseline = old
        .get(key)
        .map(|entry| read_pointer(base, entry))
        .transpose()?;
    if let Some(text) = &baseline {
        check_baseline(text, &path, id, req.profile.as_deref())?;
    }
    let proposal = new
        .get(key)
        .filter(|entry| Some(*entry) != old.get(key))
        .map(|entry| read_pointer(rev, entry))
        .transpose()?;
    let (extra, _) = ledger_events(&req.out_root)?;
    if !extra.is_empty() && extra != events {
        return Err("out-root contains conflicting invalidations".into());
    }
    if let Some(local) = read_baseline(&req.out_root, id, req.profile.as_deref())?
        && Some(&local) != baseline.as_ref()
    {
        return Err(format!("out-root contains a different baseline for {id}"));
    }
    Ok(RunLedger {
        events,
        names,
        prior: baseline,
        proposal,
    })
}

pub(crate) fn event_id(s: &str) -> bool {
    s.strip_prefix("fchem:invalidation:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    })
}

/// One registered event can affect many stages. The summary names its closure,
/// while the receipt expands the same closure into (event, stage) records.
/// An unrelated event legitimately contributes no rows.
pub(crate) fn check_invalidations(
    summary: &JsonValue,
    receipt: &JsonValue,
    files: &[String],
) -> Result<(), String> {
    fn rows<'a>(v: &'a JsonValue, key: &str) -> Result<&'a [JsonValue], String> {
        at(v, &[key])
            .and_then(JsonValue::as_array)
            .ok_or_else(|| format!("missing {key} array"))
    }
    fn text<'a>(v: &'a JsonValue, key: &str) -> Result<&'a str, String> {
        at(v, &[key])
            .and_then(JsonValue::as_str)
            .ok_or_else(|| format!("missing {key} string"))
    }
    let events = rows(summary, "events")?;
    let mut accounted = BTreeSet::new();
    for rejected in rows(summary, "rejected")? {
        let file = text(rejected, "file")?;
        if text(rejected, "why")?.trim().is_empty() || !accounted.insert(file.to_owned()) {
            return Err(format!("missing reason or repeated rejected file {file:?}"));
        }
    }
    let stages = rows(receipt, "stages")?
        .iter()
        .map(|stage| text(stage, "name"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let mut unused = BTreeSet::new();
    for id in events {
        let id = id
            .as_str()
            .filter(|s| event_id(s))
            .ok_or("invalid event id")?;
        let stem = id
            .strip_prefix("fchem:invalidation:")
            .ok_or("invalid event id")?;
        if !unused.insert(id) || !accounted.insert(format!("{stem}.event")) {
            return Err(format!("repeated or also rejected event in ratchet: {id}"));
        }
    }
    let mut expected = BTreeMap::new();
    for row in rows(summary, "derived")? {
        let event = text(row, "event")?;
        if !unused.remove(event) {
            return Err(format!("repeated or unregistered derivation for {event}"));
        }
        let derivation = text(row, "derives")?;
        let change = if derivation == "Downgrade(Estimated)" {
            ("Evaluated", Some("Estimated"))
        } else if matches!(
            AllowedOutcome::parse(derivation),
            Some(AllowedOutcome::Refused(_))
        ) {
            (derivation, None)
        } else {
            return Err(format!("invalid derivation for {event}"));
        };
        let closure = rows(row, "closure")?;
        for item in closure {
            let stage = item.as_str().ok_or("invalid closure stage")?;
            if !stages.contains(stage) {
                return Err(format!("unknown stage {stage} for {event}"));
            }
            if expected.insert((event, stage), change).is_some() {
                return Err(format!("repeated stage {stage} for {event}"));
            }
        }
        let roots = rows(row, "roots")?;
        let mut seen = BTreeSet::new();
        for root in roots {
            let root = root.as_str().ok_or("invalid root stage")?;
            if !seen.insert(root) || !expected.contains_key(&(event, root)) {
                return Err(format!("invalid or repeated root {root} for {event}"));
            }
        }
        if roots.is_empty() {
            return Err(format!("missing root in closure for {event}"));
        }
    }
    for row in rows(receipt, "invalidations")? {
        let event = text(row, "event")?;
        let stage = text(row, "stage")?;
        let downgrade = match at(row, &["downgrade"]) {
            Some(JsonValue::Null) => None,
            _ => Some(text(row, "downgrade")?),
        };
        if expected.remove(&(event, stage)) != Some((text(row, "derives")?, downgrade)) {
            return Err(format!(
                "invalidation differs from ratchet for {event} stage {stage}"
            ));
        }
    }
    if let Some(((event, stage), _)) = expected.first_key_value() {
        return Err(format!("missing invalidation for {event} stage {stage}"));
    }
    // The candidate's file list is sorted. A duplicate rejection or a different
    // event cannot stand in for a missing input, even if the counts agree.
    if !accounted.iter().eq(files) {
        return Err("ratchet did not account for the exact invalidation files".into());
    }
    Ok(())
}

fn check_ratchet(
    summary: &str,
    prior: Option<&str>,
    files: &[String],
    receipt: &JsonValue,
) -> Result<(), String> {
    let parsed = parse_json_strict(summary).map_err(|e| e.to_string())?;
    let obj = parsed.as_object().ok_or("invalid ratchet summary")?;
    check_invalidations(&parsed, receipt, files)?;
    let actual = obj
        .get("baseline")
        .ok_or("missing ratchet baseline field")?;
    match prior {
        Some(text) => {
            let receipt = parse_json_strict(text).map_err(|e| e.to_string())?;
            let expected = receipt.as_object().ok_or("invalid baseline")?;
            let seen = actual.as_object().ok_or("ratchet lost the baseline")?;
            for k in ["spec_hash", "git_rev"] {
                if seen.get(k).and_then(JsonValue::as_str).is_none()
                    || seen.get(k) != expected.get(k)
                {
                    return Err(format!("ratchet baseline {k} mismatch"));
                }
            }
        }
        None if actual != &JsonValue::Null => return Err("unexpected ratchet baseline".into()),
        None => {}
    }
    Ok(())
}

// Refreshes may be recorded before the commit that carries them. Match the
// evidence the next ratchet will consume, independently of revision, host,
// timing, resource counters and retry count.
fn check_baseline_proposal(
    prior: Option<&str>,
    proposal: &str,
    observed: &JsonValue,
) -> Result<(), String> {
    let candidate =
        parse_json_strict(proposal).map_err(|e| format!("invalid candidate baseline: {e}"))?;
    if !may_refresh_baseline(prior, observed) || !clean_receipt(&candidate) {
        return Err("baseline refresh requires a clean run without a phase downgrade".into());
    }
    if at(&candidate, &["git_rev"])
        .and_then(JsonValue::as_str)
        .is_none_or(|rev| rev.trim().is_empty())
    {
        return Err("candidate baseline lacks a revision".into());
    }
    for field in [
        "schema",
        "journey",
        "profile",
        "phase",
        "spec_hash",
        "contexts",
        "verdict",
        "coverage",
        "integrity",
        "run_outcome",
    ] {
        if at(&candidate, &[field]) != at(observed, &[field]) {
            return Err(format!("candidate baseline differs from run in {field}"));
        }
    }
    let proposed = at(&candidate, &["stages"]).and_then(JsonValue::as_array);
    let ran = at(observed, &["stages"]).and_then(JsonValue::as_array);
    let (Some(proposed), Some(ran)) = (proposed, ran) else {
        return Err("missing baseline stages".into());
    };
    if proposed.len() != ran.len() {
        return Err("candidate baseline stage count differs from run".into());
    }
    for (index, (a, b)) in proposed.iter().zip(ran).enumerate() {
        for field in [
            "name",
            "owner_crate",
            "outcome",
            "verdict",
            "claim_colour",
            "admission_policy",
            "produced",
            "consumed",
        ] {
            if at(a, &[field]) != at(b, &[field]) {
                return Err(format!(
                    "candidate baseline stage {index} differs from run in {field}"
                ));
            }
        }
    }
    Ok(())
}

/// Run the journey end to end and write its receipt and log.
pub fn run(req: &RunRequest) -> Result<RunResult, String> {
    run_with_base(req, None)
}

fn run_with_base(req: &RunRequest, base: Option<&str>) -> Result<RunResult, String> {
    let (prep, owners) = prepare_with_owners(req)?;
    let RunLedger {
        events,
        names: events_sent,
        prior,
        proposal,
    } = if let Some(base) = base {
        merge_ledger(req, base, &prep.git_rev, &prep.id, &owners)?
    } else {
        let (events, names) = ledger_events(&req.out_root)?;
        RunLedger {
            events,
            names,
            prior: read_baseline(&req.out_root, &prep.id, prep.profile.as_deref())?,
            proposal: None,
        }
    };
    let baseline = prior
        .as_ref()
        .map(|t| b3::hex(t.as_bytes()))
        .unwrap_or_default();
    for (name, value) in [
        ("FCHEM_JOURNEY_EVENTS", &events),
        ("FCHEM_JOURNEY_BASELINE", &baseline),
    ] {
        if value.len() > MAX_BUNDLE_HEX {
            return Err(format!(
                "{name} carries {} hex characters; the environment transport carries at most {MAX_BUNDLE_HEX} \
                 (OPEN: a file transport)",
                value.len()
            ));
        }
    }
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
            "--exact",
            TARGET_CASE,
            "--nocapture",
            "--test-threads=1",
        ])
        .env("FCHEM_JOURNEY_BUNDLE", b3::hex(&prep.bundle))
        .env("FCHEM_JOURNEY_ID", &prep.id)
        .env("FCHEM_JOURNEY_PHASE", &req.phase)
        .env("FCHEM_JOURNEY_CLAIMS_ROWS", prep.claims_rows.join(","))
        .env("FCHEM_JOURNEY_LINKED", prep.linked.join(","))
        .env("FCHEM_JOURNEY_MAX_ATTEMPTS", req.max_attempts.to_string())
        .env(
            "FCHEM_JOURNEY_PROFILE",
            req.profile.as_deref().unwrap_or(""),
        )
        .env("FCHEM_JOURNEY_BEAD", req.bead.as_deref().unwrap_or(""))
        .env("FCHEM_JOURNEY_EVENTS", &events)
        .env("FCHEM_JOURNEY_BASELINE", &baseline)
        .env("RCH_ENV_ALLOWLIST", allowlist(existing.as_deref()));
    let out = cmd
        .output()
        .map_err(|e| format!("failed to invoke cargo: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        return Err(format!(
            "the journeys target did not run ({}):\n--- stdout (last 40 lines)\n{}\n--- stderr (last 40 lines)\n{}",
            out.status,
            tail(&stdout, 40),
            tail(&stderr, 40)
        ));
    }
    let (lines, rel, receipt_text) = collect_streams(&stdout, &stderr).map_err(|e| {
        format!(
            "{e}\n--- stdout (last 20 lines)\n{}\n--- stderr (last 20 lines)\n{}",
            tail(&stdout, 20),
            tail(&stderr, 20)
        )
    })?;
    let receipt = verify(&prep, &lines, &rel, &receipt_text)?;
    let ratchet = ratchet_line(&stdout, &stderr)?;
    check_ratchet(&ratchet, prior.as_deref(), &events_sent, &receipt)?;
    if let Some(candidate) = &proposal {
        check_baseline_proposal(prior.as_deref(), candidate, &receipt)?;
    }
    let canonical = req.out_root.join(&rel);
    if let Some(dir) = canonical.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("create `{}`: {e}", dir.display()))?;
    }
    let mut log = String::new();
    for line in &lines {
        log.push_str(line);
        log.push('\n');
    }
    let (receipt_path, log_path) = write_run(&canonical, &receipt_text, &log)?;
    let baseline_updated = base.is_none() && may_refresh_baseline(prior.as_deref(), &receipt);
    if baseline_updated {
        let path = baseline_path(&req.out_root, &prep.id, prep.profile.as_deref());
        std::fs::write(&path, receipt_text.as_bytes())
            .map_err(|e| format!("write `{}`: {e}", path.display()))?;
    }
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
        ratchet,
        events_sent,
        baseline_updated,
    })
}

/// CLI: `journey run <ID> [OPTIONS]`.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut id, mut jdir, mut oroot, mut wroot, mut sched, mut claims) =
        (None, None, None, None, None, None);
    let (mut phase, mut attempts, mut jm, mut i) = ("M0".to_owned(), 2u32, false, 0usize);
    let (mut profile, mut bead, mut base) = (None, None, None);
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
            "--merge-base" => base = Some(next_arg(args, &mut i, "--merge-base")?),
            "--workspace-root" => wroot = next_path(args, &mut i, "--workspace-root")?,
            "--schedule" => sched = next_path(args, &mut i, "--schedule")?,
            "--claims" => claims = next_path(args, &mut i, "--claims")?,
            "--profile" => profile = Some(next_arg(args, &mut i, "--profile")?.to_owned()),
            "--bead" => bead = Some(next_arg(args, &mut i, "--bead")?.to_owned()),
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
        profile,
        bead,
    };
    let r = run_with_base(&req, base)?;
    let red = r.colour == "red";
    let log_hash = b3::hex(&b3::hash((r.lines.join("\n") + "\n").as_bytes()));
    if jm {
        let reasons: Vec<String> = r.reasons.iter().map(|s| jstr(s)).collect();
        let _ = writeln!(
            out,
            "{{\"ok\":{},\"journey\":{},\"profile\":{},\"colour\":{},\"reasons\":[{}],\"spec_hash\":{},\"receipt\":{},\"log\":{},\"lines\":{},\"events_sent\":{},\"baseline_updated\":{},\"ratchet\":{},\"receipt_digest\":{},\"log_digest\":\"b3:{log_hash}\",\"result\":{}}}",
            !red,
            jstr(&r.id),
            req.profile
                .as_deref()
                .map_or_else(|| "null".to_owned(), jstr),
            jstr(&r.colour),
            reasons.join(","),
            jstr(&r.spec_hash),
            jstr(&r.receipt_path.to_string_lossy()),
            jstr(&r.log_path.to_string_lossy()),
            r.lines.len(),
            r.events_sent.len(),
            r.baseline_updated,
            r.ratchet,
            jstr(&b3::digest(r.receipt_text.as_bytes())),
            r.receipt_text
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
            log_hash
        );
        for reason in &r.reasons {
            let _ = writeln!(text, "  - {reason}");
        }
        let _ = writeln!(
            text,
            "  ratchet: {} event file(s) sent; baseline {}; {}",
            r.events_sent.len(),
            if r.baseline_updated {
                "updated to this receipt"
            } else {
                "unchanged"
            },
            r.ratchet
        );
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
    fn every_registered_withdrawal_matches_the_receipt_in_both_directions() {
        let a = format!("fchem:invalidation:{}", "a".repeat(64));
        let b = format!("fchem:invalidation:{}", "b".repeat(64));
        let summary = format!(
            r#"{{"events":["{a}","{b}"],"rejected":[],"derived":[
              {{"event":"{a}","roots":["recipe"],"closure":["recipe","latent"],
                "derives":"Refused(FCHEM-CLM-NO-ADMISSION)"}},
              {{"event":"{b}","roots":["latent"],"closure":["latent"],
                "derives":"Downgrade(Estimated)"}}
            ]}}"#
        );
        let withdrawn = |stage: &str| {
            format!(
                r#"{{"stage":"{stage}","event":"{a}","derives":"Refused(FCHEM-CLM-NO-ADMISSION)","downgrade":null}}"#
            )
        };
        let down = format!(
            r#"{{"stage":"latent","event":"{b}","derives":"Evaluated","downgrade":"Estimated"}}"#
        );
        let first = withdrawn("recipe");
        let last = withdrawn("latent");
        let both = format!("{down},{first},{last}");
        let files = [
            format!("{}.event", "a".repeat(64)),
            format!("{}.event", "b".repeat(64)),
        ];
        let check = |summary: &str, rows: &str| {
            let receipt = format!(
                r#"{{"stages":[{{"name":"recipe"}},{{"name":"latent"}}],"invalidations":[{rows}]}}"#
            );
            check_invalidations(
                &parse_json_strict(summary).unwrap(),
                &parse_json_strict(&receipt).unwrap(),
                &files,
            )
        };
        check(&summary, &both).unwrap();
        // Registered events outside this journey and rejected files derive nothing.
        let bad = &files[1];
        let untouched = format!(
            r#"{{"events":["{a}"],"rejected":[{{"file":"{bad}","why":"format"}}],"derived":[]}}"#
        );
        check(&untouched, "").unwrap();
        assert!(check(&untouched, &first).is_err());
        for broken in [
            untouched.replace(bad, "other.event"),
            untouched.replace(bad, &files[0]),
            untouched.replace("format", " "),
            untouched.replace(&a, &b),
            untouched.replace(&a, &format!("fchem:invalidation:{}", "c".repeat(64))),
            format!(
                r#"{{"events":[],"rejected":[{{"file":"{bad}","why":"format"}},{{"file":"{bad}","why":"again"}}],"derived":[]}}"#
            ),
        ] {
            assert!(check(&broken, "").is_err(), "{broken}");
        }
        assert!(
            check(
                &summary.replace("latent", "absent"),
                &both.replace("latent", "absent")
            )
            .is_err()
        );
        for broken in [
            format!("{down},{first}"),
            format!("{both},{last}"),
            both.replace(&a, &b),
            both.replace("Estimated", "Verified"),
            both.replace("NO-ADMISSION", "NO-CLAIM"),
            both.replace("recipe", "coat"),
        ] {
            assert!(check(&summary, &broken).is_err(), "{broken}");
        }
        for broken in [
            summary.replacen(&a, &b, 1),
            summary.replace(r#""roots":["recipe"]"#, r#""roots":["coat"]"#),
            summary.replace(r#""roots":["recipe"]"#, r#""roots":["recipe","recipe"]"#),
            summary.replace(r#"["recipe","latent"]"#, r#"["recipe","recipe"]"#),
            summary.replace("Downgrade(Estimated)", "Downgrade(Verified)"),
        ] {
            assert!(check(&broken, &both).is_err(), "{broken}");
        }
    }

    #[test]
    fn merge_checks_the_contracts_of_scheduled_stage_owners() {
        let owners = BTreeSet::from(["fchem-vv".to_owned(), "fchem-future".to_owned()]);
        let contract = "crates/fchem-vv/CONTRACT.md";
        let future = "crates/fchem-future/CONTRACT.md";
        let candidate = BTreeMap::from([
            (contract.to_owned(), "100644 blob old".to_owned()),
            (
                "crates/unrelated/CONTRACT.md".to_owned(),
                "100644 blob other".to_owned(),
            ),
        ]);
        // Tracked files go to verify_files even if missing locally.
        assert_eq!(
            candidate_contracts(&candidate, &owners, |_| Ok(false)).unwrap(),
            [contract.to_owned()]
        );
        let extra = candidate_contracts(&candidate, &owners, |path| Ok(path == future));
        assert!(extra.unwrap_err().contains(future));
        assert!(
            candidate_contracts(&candidate, &owners, |_| Err(std::io::Error::other(
                "unreadable"
            )))
            .is_err()
        );
    }

    #[test]
    fn merge_preserves_each_installed_baseline_across_successive_merges() {
        let regular = "100644 blob prior";
        let plain = "ledger/journeys/J-B-02/baseline.json";
        let profiled = "ledger/journeys/J-Z-01/baseline.known-answer.json";
        let installed = BTreeMap::from([
            (plain.to_owned(), regular.to_owned()),
            (profiled.to_owned(), regular.to_owned()),
        ]);
        check_ledger_continuity(&BTreeMap::new(), &installed).expect("initial bootstrap");
        for path in [plain, profiled] {
            let mut proposed = installed.clone();
            proposed.remove(path);
            proposed.insert(format!("{path}.bak"), regular.to_owned());
            let refused = |tree: &BTreeMap<_, _>| {
                let reason = check_ledger_continuity(&installed, tree).unwrap_err();
                assert!(reason.contains(path), "{reason}");
            };
            refused(&proposed);
            for mode in [
                "120000 blob link",
                "160000 commit nested",
                "100755 blob executable",
            ] {
                proposed.insert(path.to_owned(), mode.to_owned());
                refused(&proposed);
            }
            proposed.insert(path.to_owned(), "100644 blob replacement".to_owned());
            check_ledger_continuity(&installed, &proposed).expect("regular update");
            check_ledger_continuity(&proposed, &proposed).expect("still installed");
        }
    }

    #[test]
    fn merge_keeps_events_append_only_without_pinning_ordinary_receipts() {
        let event = "ledger/invalidations/old.event";
        let entry = "100644 blob record";
        let old = BTreeMap::from([
            (event.to_owned(), entry.to_owned()),
            (
                "ledger/journeys/J-B-02/spec.rev.json".to_owned(),
                entry.to_owned(),
            ),
        ]);
        let mut new = BTreeMap::from([(
            "ledger/invalidations/new.event".to_owned(),
            entry.to_owned(),
        )]);
        assert!(check_ledger_continuity(&old, &new).is_err());
        new.insert(event.to_owned(), "100644 blob changed".to_owned());
        assert!(check_ledger_continuity(&old, &new).is_err());
        new.insert(event.to_owned(), entry.to_owned());
        check_ledger_continuity(&old, &new).expect("added event and rotated ordinary receipt");
    }

    /// `merge_ledger` honours `GIT_DIR`, as a lane pointing Git at an exported candidate needs, so a test on a
    /// scratch repository reruns itself in a child without the redirects. True once that child passed.
    fn ran_in_child() -> bool {
        let redirects = [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_COMMON_DIR",
            "GIT_OBJECT_DIRECTORY",
            "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        ];
        if redirects.iter().all(|k| std::env::var_os(k).is_none()) {
            return false;
        }
        let test = std::thread::current()
            .name()
            .expect("libtest thread name")
            .to_owned();
        let mut cmd = Command::new(std::env::current_exe().expect("test binary"));
        for key in redirects {
            cmd.env_remove(key);
        }
        let out = cmd
            .args(["--exact", &test])
            .output()
            .expect("run isolated test");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            out.status.success() && stdout.lines().any(|l| l == format!("test {test} ... ok")),
            "{test} did not pass in isolation\n{stdout}\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
        true
    }

    #[test]
    fn fresh_merge_uses_installed_baseline_and_all_candidate_events() {
        use std::fs;
        if ran_in_child() {
            return;
        }
        let root = std::env::temp_dir().join(format!(
            "journey-merge-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        // A repository left in a worker's temporary directory stops later source syncs.
        struct RemoveOnDrop(PathBuf);
        impl Drop for RemoveOnDrop {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = RemoveOnDrop(root.clone());
        let req = RunRequest {
            id: "J-Z-01".into(),
            profile: Some("one".into()),
            phase: "M0".into(),
            workspace_root: root.clone(),
            journeys_dir: root.join("data/journeys"),
            claims: root.join("fchem-claims.json"),
            schedule: root.join("registries/schedule.toml"),
            out_root: root.join("fresh"),
            max_attempts: 1,
            bead: None,
        };
        let put = |path: &Path, body: &str| {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        let git = |args: &[&str]| {
            let out = Command::new("git")
                .current_dir(&root)
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                ])
                .args(args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{out:?}");
            String::from_utf8(out.stdout).unwrap().trim().to_owned()
        };
        let record = || {
            git(&["add", "--", "."]);
            git(&["commit", "-qm", "fixture"]);
            git(&["rev-parse", "HEAD"])
        };
        for path in [
            "Cargo.lock",
            "Cargo.toml",
            "franken-stack.lock",
            ".cargo/config.toml",
            "data/journeys/INDEX.toml",
            "registries/schedule.toml",
            "fchem-claims.json",
            "crates/fchem-vv/src/lib.rs",
            "ledger/invalidations/a.event",
        ] {
            put(&root.join(path), path);
        }
        let pointer = baseline_path(&root, &req.id, Some("one"));
        let clean = receipt(&req.id, &"ab".repeat(32), Some("one"));
        put(&pointer, &clean);
        git(&["init", "-q", "-b", "main"]);
        let base = record();
        // The proposed tree cannot elect its own prior result.
        put(&pointer, "unapproved");
        put(&root.join("ledger/invalidations/b.event"), "second");
        let head = record();
        let read =
            |base: &str, head: &str| merge_ledger(&req, base, head, &req.id, &BTreeSet::new());
        let ledger = read(&base, &head).unwrap();
        assert_eq!(ledger.names, ["a.event", "b.event"]);
        assert_eq!(ledger.events, ledger_events(&root).unwrap().0);
        assert_eq!(ledger.prior.as_ref(), Some(&clean));
        assert_eq!(ledger.proposal.as_deref(), Some("unapproved"));
        assert!(
            check_baseline_proposal(
                ledger.prior.as_deref(),
                ledger.proposal.as_deref().unwrap(),
                &parse_json_strict(&clean).unwrap(),
            )
            .is_err()
        );
        assert!(!req.out_root.exists());
        assert!(read(&head, &head).is_err());
        assert!(read(&base, &"0".repeat(40)).is_err());
        for path in [
            "Cargo.lock",
            "data/journeys/INDEX.toml",
            "crates/fchem-vv/src/lib.rs",
            "ledger/invalidations/a.event",
        ] {
            put(&root.join(path), "changed");
            assert!(
                read(&base, &head)
                    .unwrap_err()
                    .contains("changed candidate input")
            );
            put(&root.join(path), path);
        }
        let local = baseline_path(&req.out_root, &req.id, Some("one"));
        put(
            &local,
            &clean.replace("\"profile\":\"one\"", "\"profile\":\"two\""),
        );
        assert!(read(&base, &head).unwrap_err().contains("profile"));
        put(
            &local,
            &clean.replace("\"colour\":\"green\"", "\"colour\":\"red\""),
        );
        assert!(read(&base, &head).unwrap_err().contains("clean receipt"));
        put(&local, &format!("{clean}\n"));
        assert!(
            read(&base, &head)
                .unwrap_err()
                .contains("different baseline")
        );
        put(&local, &clean);
        put(
            &req.out_root.join("ledger/invalidations/extra.event"),
            "extra",
        );
        assert!(
            read(&base, &head)
                .unwrap_err()
                .contains("conflicting invalidations")
        );
        put(&root.join("ledger/invalidations/a.event"), "substitution");
        let altered = record();
        assert!(
            read(&base, &altered)
                .unwrap_err()
                .contains("replaced invalidation")
        );
        let ack = r#"{"baseline":{"spec_hash":"h","git_rev":"rev"},"events":["fchem:invalidation:0000000000000000000000000000000000000000000000000000000000000000"],"rejected":[],"derived":[]}"#;
        let receipt = parse_json_strict(r#"{"stages":[],"invalidations":[]}"#).unwrap();
        let prior = Some(r#"{"spec_hash":"h","git_rev":"rev"}"#);
        let files = [format!("{}.event", "0".repeat(64))];
        assert!(check_ratchet(ack, prior, &files, &receipt).is_ok());
        assert!(check_ratchet(ack, prior, &[], &receipt).is_err());
        assert!(check_ratchet(&ack.replace("rev\"}", "old\"}"), prior, &files, &receipt).is_err());
        assert!(check_ratchet(ack, None, &files, &receipt).is_err());
    }

    #[test]
    fn ledger_events_send_every_event_file_and_a_missing_ledger_sends_none() {
        let root = std::env::temp_dir().join(format!("xtask-ledger-events-{}", std::process::id()));
        assert_eq!(ledger_events(&root), Ok((String::new(), Vec::new())));
        let dir = root.join(EVENTS_DIR);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("b.event"), "evidence changed").unwrap();
        std::fs::write(dir.join("a.event"), "x").unwrap();
        std::fs::write(dir.join("README"), "not an event").unwrap();
        let (value, names) = ledger_events(&root).unwrap();
        assert_eq!(names, ["a.event", "b.event"]);
        assert_eq!(
            value,
            format!(
                "{}:{},{}:{}",
                b3::hex(b"a.event"),
                b3::hex(b"x"),
                b3::hex(b"b.event"),
                b3::hex(b"evidence changed")
            )
        );
        std::fs::create_dir_all(dir.join("c.event")).unwrap();
        assert!(
            ledger_events(&root).is_err(),
            "a directory named *.event fails closed"
        );
    }

    #[test]
    fn changed_baseline_must_carry_the_replayed_evidence() {
        let prior = receipt("J-Z-01", &"ab".repeat(32), Some("one"));
        let live = prior
            .replace(r#""phase":"M0""#, r#""phase":"M1""#)
            .replace(r#""stage":"one""#, r#""stage":"one","context":"digest""#)
            .replace(
                r#""attempts":1"#,
                r#""attempts":1,"charged_ms":2,"produced":[{"kind":"id","value":"original"}]"#,
            );
        let observed = parse_json_strict(&live).unwrap();
        let changed = live
            .replace("0123456789abcdef", "fedcba9876543210")
            .replace(r#""charged_ms":2"#, r#""charged_ms":7"#);
        check_baseline_proposal(None, &changed, &observed).unwrap();
        check_baseline_proposal(Some(&prior), &changed, &observed).unwrap();
        let early = parse_json_strict(&prior).unwrap();
        assert!(check_baseline_proposal(Some(&live), &prior, &early).is_err());
        for (from, to, field) in [
            ("digest", "different", "contexts"),
            ("original", "other", "produced"),
            ("fchem-vv", "fchem-runtime", "owner_crate"),
            ("M1", "M0", "phase"),
            (r#""profile":"one""#, r#""profile":"two""#, "profile"),
            (
                r#""attempts":1"#,
                r#""attempts":1,"claim_colour":"Validated""#,
                "claim_colour",
            ),
        ] {
            let planted = changed.replace(from, to);
            let error = check_baseline_proposal(Some(&prior), &planted, &observed).unwrap_err();
            assert!(error.contains(field), "{field}: {error}");
        }
    }

    #[test]
    fn earlier_phase_runs_do_not_displace_a_later_clean_baseline() {
        let m0 = receipt("J-Z-01", &"ab".repeat(32), None);
        let m1 = m0.replace(r#""phase":"M0""#, r#""phase":"M1""#);
        let invalid = m1.replace(r#""phase":"M1""#, r#""phase":"M10""#);
        let promotes = |prior: Option<&str>, current: &str| {
            may_refresh_baseline(prior, &parse_json_strict(current).unwrap())
        };
        assert!(promotes(None, &m0));
        assert!(promotes(Some(&m0), &m1));
        assert!(promotes(Some(&m1), &m1));
        assert!(!promotes(Some(&m1), &m0));
        assert!(!promotes(Some(&invalid), &m1));
        assert!(!promotes(Some(&m1), &invalid));
        assert!(!promotes(Some(&m0), &m1.replace("green", "red")));
    }

    #[test]
    fn only_a_clean_receipt_becomes_the_baseline_and_one_ratchet_line_is_required() {
        let receipt = |colour: &str, integrity: &str, invalidations: &str| {
            let outcome = if colour == "neither" {
                r#"{"kind":"Absent","crate_name":"fchem-vv"}"#
            } else {
                r#"{"kind":"Evaluated"}"#
            };
            crate::json::parse_json(&format!(
                "{{\"verdict\":{{\"colour\":\"{colour}\"}},\"integrity\":{{\"status\":\"{integrity}\"}},\
                 \"stages\":[{{\"name\":\"one\",\"owner_crate\":\"fchem-vv\",\"attempts\":0,\"consumed\":[],\"outcome\":{outcome},\"verdict\":{{\"colour\":\"{colour}\"}}}}],\
                 \"run_outcome\":{{\"status\":\"completed\"}},\"invalidations\":[{invalidations}]}}"
            ))
            .unwrap()
        };
        assert!(clean_receipt(&receipt("green", "pass", "")));
        assert!(clean_receipt(&receipt("neither", "pass", "")));
        assert!(!clean_receipt(&receipt("red", "pass", "")));
        assert!(!clean_receipt(&receipt("green", "fail", "")));
        assert!(!clean_receipt(&receipt(
            "green",
            "pass",
            "{\"stage\":\"s\"}"
        )));
        assert_eq!(
            ratchet_line(
                "test journey_target ... fchem-journey-ratchet {\"events\":[]}\n",
                ""
            ),
            Ok("{\"events\":[]}".to_owned())
        );
        assert!(ratchet_line("no line\n", "").is_err());
        assert!(ratchet_line("fchem-journey-ratchet {}\n", "fchem-journey-ratchet {}\n").is_err());
    }

    fn absent_receipt(active: &str) -> String {
        active
            .replace(r#""kind":"Evaluated""#, r#""kind":"Absent","crate_name":"fchem-vv""#)
            .replace("green", "neither")
            .replace(r#""attempts":1"#, r#""attempts":0"#)
            .replace(
                r#""consumed":[{"crate":"fchem-claim"},{"crate":"fchem-claim"},{"crate":"fchem-runtime"}]"#,
                r#""consumed":[]"#,
            )
    }

    #[test]
    fn baseline_cannot_shadow_an_evaluation_or_its_context() {
        let good = receipt("J-Z-01", &"ab".repeat(32), None);
        let path = Path::new("baseline.json");
        check_baseline(&good, path, "J-Z-01", None).unwrap();
        let refused = r#"{"name":"one","owner_crate":"fchem-vv","attempts":1,"consumed":[],"outcome":{"kind":"Refused","code":"FCHEM-CLM-NO-ADMISSION","decides":"measure again"},"verdict":{"colour":"green"}}"#;
        for bad in [
            good.replace(r#""stages":["#, &format!(r#""stages":[{refused},"#)),
            good.replace(
                r#""contexts":["#,
                r#""contexts":[{"stage":"one","context":"other"},"#,
            ),
            good.replace(r#""stage":"one""#, r#""stage":"unknown""#),
        ] {
            assert_ne!(bad, good);
            assert!(check_baseline(&bad, path, "J-Z-01", None).is_err());
        }
        let other = refused.replace(r#""name":"one""#, r#""name":"two""#);
        let same_owner = good.replace(r#""stages":["#, &format!(r#""stages":[{other},"#));
        check_baseline(&same_owner, path, "J-Z-01", None).unwrap();
    }

    #[test]
    fn baseline_requires_the_colour_of_all_stages_and_the_run() {
        let good = receipt("J-Z-01", &"ab".repeat(32), None);
        let ok = |text: &str| clean_receipt(&parse_json_strict(text).unwrap());
        assert!(ok(&good));
        let absent = absent_receipt(&good);
        let outcome = |fields: &str| good.replace(r#""kind":"Evaluated""#, fields);
        for fields in [
            r#""kind":"Refused","code":"FCHEM-CLM-NO-ADMISSION","decides":"measure again""#,
            r#""kind":"Indeterminate","flipping":["density"]"#,
        ] {
            for key in ["claim_colour", "admission_policy"] {
                let with_claim = outcome(fields).replace(
                    r#""attempts":1"#,
                    &format!(r#""attempts":1,"{key}":"stale""#),
                );
                assert!(!ok(&with_claim));
                let red = parse_json_strict(&with_claim.replace("green", "red")).unwrap();
                assert_eq!(checked_verdict(&red), Ok("red"));
            }
        }
        assert!(ok(&outcome(
            r#""kind":"Refused","code":"FCHEM-CLM-NO-ADMISSION","decides":"measure again""#
        )));
        assert!(ok(&outcome(
            r#""kind":"Indeterminate","flipping":["density"]"#
        )));
        assert!(ok(&absent));
        for wrong in [
            absent.replace(r#""crate_name":"fchem-vv""#, r#""crate_name":"wrong""#),
            outcome(r#""kind":"Refused","code":"FCHEM-CLM-NO-ADMISSION""#),
            outcome(r#""kind":"Refused","decides":"measure again""#),
            outcome(r#""kind":"Refused","code":"FCHEM-CLM-NO-ADMISSION","decides":false"#),
            outcome(r#""kind":"Indeterminate","flipping":[1]"#),
            outcome(r#""kind":"Indeterminate""#),
            absent.replace(r#""attempts":0"#, r#""attempts":1"#),
            absent.replace(r#""consumed":[]"#, r#""consumed":[{}]"#),
            absent.replace(r#""consumed":[]"#, r#""consumed":[],"produced":[{}]"#),
            absent.replace(
                r#""consumed":[]"#,
                r#""consumed":[],"claim_colour":"Verified""#,
            ),
            good.replace("Evaluated", "Failed"),
            good.replace("Evaluated", "Absent"),
            good.replace("green", "neither"),
            good.replace("green", "unknown"),
            good.replace("completed", "cancelled"),
            good.replace("pass", "fail"),
            good.replace(
                r#""kind":"Evaluated"},"verdict""#,
                r#""kind":"Evaluated"},"missing""#,
            ),
            good.replacen("green", "neither", 1),
            absent.replacen("neither", "green", 1),
        ] {
            assert!(!ok(&wrong), "{wrong}");
        }
    }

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

    /// The trailer `fchem_vv::harness::log::emit` prints after `lines`.
    fn trailer(lines: &[&str]) -> String {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        format!(
            "{LOG_TRAILER_PREFIX}{} blake3 {}",
            lines.len(),
            b3::hex(&b3::hash(text.as_bytes()))
        )
    }

    #[test]
    fn collect_takes_json_lines_and_exactly_one_receipt() {
        let out = format!(
            "noise\n{{\"ts\":1}}\n{}\nfchem-journey-receipt ledger/journeys/J/x.y.json {{\"a\":1}}\ntest ok\n",
            trailer(&["{\"ts\":1}"])
        );
        let (lines, path, json) = collect(&out).expect("one receipt");
        assert_eq!(
            (lines.len(), path.as_str(), json.as_str()),
            (1, "ledger/journeys/J/x.y.json", "{\"a\":1}")
        );
        let no_receipt = format!("{{\"ts\":1}}\n{}\n", trailer(&["{\"ts\":1}"]));
        assert!(collect(&no_receipt).is_err());
        let glued = format!(
            "test journey_target ... {{\"ts\":1}}\n{{\"ts\":2}}\n{}\nfchem-journey-receipt p {{}}\n",
            trailer(&["{\"ts\":1}", "{\"ts\":2}"])
        );
        let (lines, _, _) = collect(&glued).expect("one receipt");
        assert_eq!(
            lines,
            ["{\"ts\":1}", "{\"ts\":2}"],
            "a line after libtest's prefix is kept"
        );
        let twice = format!("{out}fchem-journey-receipt p {{}}\n");
        assert!(collect(&twice).is_err());
        // A receipt whose JSON holds a `{"ts":…}` object is still the receipt, not a log line.
        let ts_in_receipt = format!(
            "{{\"ts\":1}}\n{}\nfchem-journey-receipt p {{\"properties\":{{\"ts\":\"x\"}}}}\n",
            trailer(&["{\"ts\":1}"])
        );
        let (lines, _, json) = collect(&ts_in_receipt).expect("one receipt");
        assert_eq!(
            (lines.len(), json.as_str()),
            (1, "{\"properties\":{\"ts\":\"x\"}}")
        );
    }

    #[test]
    fn collect_refuses_a_log_that_differs_from_the_targets_trailer() {
        let receipt = "fchem-journey-receipt p {}\n";
        let two = trailer(&["{\"ts\":1}", "{\"ts\":2}"]);
        // A line the reader cannot recognise (here split by interleaved output) used to be dropped silently, leaving
        // a shorter log that still passed: the class of the libtest-prefix loss BD-067.08 found.
        let dropped = format!("{{\"ts\":1}}\n{{\"t<interleaved>s\":2}}\n{two}\n{receipt}");
        let err = collect(&dropped).expect_err("a dropped line fails the run");
        assert!(err.contains("differs from the target's"), "{err}");
        // A line altered on the way (same count, different bytes).
        let altered = format!("{{\"ts\":1}}\n{{\"ts\":3}}\n{two}\n{receipt}");
        assert!(collect(&altered).is_err());
        // No trailer, or two.
        let none = format!("{{\"ts\":1}}\n{{\"ts\":2}}\n{receipt}");
        assert!(
            collect(&none)
                .expect_err("no trailer")
                .contains("no log trailer")
        );
        let doubled = format!("{{\"ts\":1}}\n{{\"ts\":2}}\n{two}\n{two}\n{receipt}");
        assert!(collect(&doubled).is_err());
        // The trailer itself after libtest's prefix (a target with no lines) is still read.
        let empty = format!("test journey_target ... {}\n{receipt}", trailer(&[]));
        assert_eq!(collect(&empty).expect("empty log").0, Vec::<String>::new());
    }

    const CARGO_NOISE: &str = "   Compiling fchem-vv v0.1.0 (/w/crates/fchem-vv)\n    Finished `test` profile [unoptimized + debuginfo] target(s) in 41.20s\n     Running tests/journeys.rs (target/debug/deps/journeys-0123abcd)\n";

    #[test]
    fn collect_streams_takes_the_trailer_from_stdout_when_only_stdout_carries_it() {
        // Nested on an rch worker (no shim): the target's output is on stdout, cargo's on stderr.
        let two = trailer(&["{\"ts\":1}", "{\"ts\":2}"]);
        let stdout = format!(
            "\nrunning 1 test\ntest journey_target ... {{\"ts\":1}}\n{{\"ts\":2}}\n{two}\nfchem-journey-receipt ledger/journeys/J/a.json {{\"a\":1}}\nok\n"
        );
        let (lines, path, json) = collect_streams(&stdout, CARGO_NOISE).expect("stdout carries it");
        assert_eq!(
            (lines, path.as_str(), json.as_str()),
            (
                vec!["{\"ts\":1}".to_owned(), "{\"ts\":2}".to_owned()],
                "ledger/journeys/J/a.json",
                "{\"a\":1}"
            )
        );
        // The receipt must come from the stream that carries the trailer.
        let no_receipt = format!("{{\"ts\":1}}\n{}\n", trailer(&["{\"ts\":1}"]));
        let err = collect_streams(&no_receipt, "fchem-journey-receipt p {}\n")
            .expect_err("a receipt on the other stream is not taken");
        assert!(
            err.contains("no receipt") && err.contains("stdout"),
            "{err}"
        );
    }

    #[test]
    fn collect_streams_takes_the_trailer_from_stderr_through_interleaved_noise() {
        // Run locally, the rch shim delivers the remote test's output on stderr, between its own and cargo's lines.
        let two = trailer(&["{\"ts\":1}", "{\"ts\":2}"]);
        let stderr = format!(
            "[RCH] offloading cargo test to an rch worker\n{CARGO_NOISE}\nrunning 1 test\ntest journey_target ... {{\"ts\":1}}\nwarning: an interleaved line\n{{\"ts\":2}}\n[RCH] remote progress 12.3s\n{two}\nfchem-journey-receipt ledger/journeys/J/b.json {{\"b\":2}}\nok\n\ntest result: ok. 1 passed; 0 failed\n[RCH] remote done (exit 0)\n"
        );
        let (lines, path, json) = collect_streams("", &stderr).expect("stderr carries it");
        assert_eq!(
            (lines, path.as_str(), json.as_str()),
            (
                vec!["{\"ts\":1}".to_owned(), "{\"ts\":2}".to_owned()],
                "ledger/journeys/J/b.json",
                "{\"b\":2}"
            )
        );
        // The count and BLAKE3 check holds on stderr too: noise glued into a target line fails the run.
        let split = stderr.replace("{\"ts\":2}\n", "{\"ts\"[RCH] remote progress\n:2}\n");
        let err = collect_streams("", &split).expect_err("a split line fails the run");
        assert!(
            err.contains("differs from the target's") && err.contains("stderr"),
            "{err}"
        );
    }

    #[test]
    fn collect_streams_refuses_a_trailer_on_both_streams() {
        let one = format!(
            "{{\"ts\":1}}\n{}\nfchem-journey-receipt p {{}}\n",
            trailer(&["{\"ts\":1}"])
        );
        let err = collect_streams(&one, &one).expect_err("a trailer on both streams");
        assert!(
            err.contains("both stdout and stderr"),
            "the refusal names both streams: {err}"
        );
        // Even when only one stream's lines would pass the trailer check.
        let other = format!("{{\"ts\":9}}\n{}\n", trailer(&["{\"ts\":1}"]));
        assert!(collect_streams(&one, &other).is_err());
    }

    #[test]
    fn collect_streams_refuses_a_trailer_on_neither_stream() {
        // JSON lines and a receipt, but no trailer anywhere: nothing vouches for the lines.
        let untrailed = "{\"ts\":1}\nfchem-journey-receipt p {}\n";
        for (stdout, stderr) in [(untrailed, CARGO_NOISE), (CARGO_NOISE, untrailed), ("", "")] {
            let err = collect_streams(stdout, stderr).expect_err("no trailer on either stream");
            assert!(
                err.contains("no log trailer") && err.contains("stdout") && err.contains("stderr"),
                "the refusal names both streams: {err}"
            );
        }
    }

    fn prepared(profile: Option<&str>) -> Prepared {
        Prepared {
            id: "J-Z-01".into(),
            phase: "M0".into(),
            git_rev: "0123456789abcdef0123456789abcdef01234567".into(),
            stages: vec!["one".into()],
            bundle: Vec::new(),
            spec_hash: "ab".repeat(32),
            claims_rows: Vec::new(),
            linked: Vec::new(),
            profile: profile.map(str::to_owned),
        }
    }

    fn receipt(journey: &str, spec_hash: &str, profile: Option<&str>) -> String {
        let profile = profile.map_or_else(|| "null".to_owned(), jstr);
        format!(
            "{{\"journey\":{},\"spec_hash\":{},\"git_rev\":\"0123456789abcdef0123456789abcdef01234567\",\"profile\":{profile},\
            \"phase\":\"M0\",\"verdict\":{{\"colour\":\"green\"}},\"crates_exercised\":[\"fchem-claim\"],\
            \"integrity\":{{\"status\":\"pass\"}},\"run_outcome\":{{\"status\":\"completed\"}},\"invalidations\":[],\
            \"stages\":[{{\"name\":\"one\",\"owner_crate\":\"fchem-vv\",\"attempts\":1,\
            \"consumed\":[{{\"crate\":\"fchem-claim\"}},{{\"crate\":\"fchem-claim\"}},{{\"crate\":\"fchem-runtime\"}}],\
            \"outcome\":{{\"kind\":\"Evaluated\"}},\"verdict\":{{\"colour\":\"green\"}}}}],\
            \"contexts\":[{{\"stage\":\"one\"}}]}}",
            jstr(journey),
            jstr(spec_hash)
        )
    }

    #[test]
    fn verify_checks_the_journey_hash_profile_and_receipt_path() {
        let h = "ab".repeat(32);
        let plain = prepared(None);
        let path = format!("ledger/journeys/J-Z-01/{h}.0123456789ab.json");
        let record = |body: &str, profile: &str| {
            crate::journey::run_log::RunLine::check(
                "BD-027.14",
                "receipt",
                std::time::Instant::now(),
            )
            .journey("J-Z-01", "fchem-vv")
            .outcome("Evaluated")
            .input("spec_hash", format!("b3:{h}"))
            .input("receipt", b3::digest(body.as_bytes()))
            .extra("verdict", jstr("green"))
            .extra("profile", profile.to_owned())
            .render()
            .unwrap()
            .replace(&crate::journey::run_log::git_rev(), &plain.git_rev)
        };
        let right = receipt("J-Z-01", &h, None);
        let full_log = |body: &str, profile: &str| {
            use crate::journey::run_log::{RunLine, git_rev};
            let line = |name: &str| RunLine::check("BD-027.14", name, std::time::Instant::now());
            let stage = |name: &str| line(name).input("stage_record", b3::digest(b"one"));
            let check = |name: &str| stage(name).extra("journey_id", jstr("J-Z-01"));
            let mut rows: Vec<_> = [
                line("spec-hash")
                    .journey("J-Z-01", "fchem-vv")
                    .input("spec_hash", format!("b3:{h}"))
                    .outcome("Evaluated")
                    .extra("profile", profile.to_owned()),
                stage("one")
                    .journey("J-Z-01", "fchem-vv")
                    .input("spec_hash", format!("b3:{h}"))
                    .outcome("Evaluated")
                    .extra("attempts", "1".into())
                    .extra("verdict", jstr("green")),
                check("reach/one")
                    .extra("consumed", "3".into())
                    .extra("counted", "2".into()),
                check("no-stub/one"),
            ]
            .into_iter()
            .map(|row| row.render().unwrap().replace(&git_rev(), &plain.git_rev))
            .collect();
            rows.push(record(body, profile));
            rows
        };
        for bad in [
            right.replace("4567\"", "4568\""),
            right.replace("M0", "M1"),
            right.replace("\"stage\":\"one\"", "\"stage\":\"two\""),
            right.replace("\"name\":\"one\"", "\"name\":\"two\""),
            right.replace("null", "false"),
        ] {
            assert_ne!(bad, right);
            assert!(
                verify(&plain, &full_log(&bad, "null"), &path, &bad).is_err(),
                "{bad}"
            );
        }
        let row = record(&right, "null");
        let lines = full_log(&right, "null");
        verify(&plain, &lines, &path, &right).unwrap();
        assert!(verify(&plain, std::slice::from_ref(&row), &path, &right).is_err());
        for (i, from, to) in [
            (0, "spec-hash", "other"),
            (0, "Evaluated", "Indeterminate"),
            (1, "fchem-vv", "fchem-claim"),
            (1, "Evaluated", "Indeterminate"),
            (1, "green", "red"),
            (1, "\"attempts\":1", "\"attempts\":2"),
            (2, "reach/one", "reach/two"),
            (2, "PASS", "FAIL"),
            (2, "\"counted\":2", "\"counted\":1"),
            (2, "\"consumed\":3", "\"consumed\":2"),
            (3, "no-stub/one", "no-stub/two"),
            (3, "PASS", "FAIL"),
            (3, "PASS", "Unavailable"),
            (3, "PASS", "PENDING"),
            (4, "green", "red"),
            (4, "Evaluated", "Indeterminate"),
        ] {
            let mut swapped = lines.clone();
            swapped[i] = swapped[i].replace(from, to);
            assert_ne!(swapped[i], lines[i]);
            assert!(verify(&plain, &swapped, &path, &right).is_err(), "{from}");
        }
        // Bind the changed receipt bytes and make both log colours agree
        // with it. The inconsistency is inside the receipt, not the pairing.
        let stage_red = right.replace(
            r#""kind":"Evaluated"},"verdict":{"colour":"green""#,
            r#""kind":"Evaluated"},"verdict":{"colour":"red""#,
        );
        assert_ne!(stage_red, right);
        let mut rows = full_log(&stage_red, "null");
        rows[1] = rows[1].replace("green", "red");
        let err = verify(&plain, &rows, &path, &stage_red).unwrap_err();
        assert!(err.contains("inconsistent journey verdict"), "{err}");
        assert!(check_baseline(&stage_red, Path::new(&path), "J-Z-01", None).is_err());
        for bad in [
            right.replace("completed", "cancelled"),
            right.replace("pass", "fail"),
        ] {
            let err = verify(&plain, &full_log(&bad, "null"), &path, &bad).unwrap_err();
            assert!(err.contains("inconsistent journey verdict"), "{err}");
        }
        let red = right.replace("green", "red");
        let mut red_log = full_log(&red, "null");
        for i in [1, 4] {
            red_log[i] = red_log[i].replace("green", "red");
        }
        red_log[3] = red_log[3].replace("PASS", "FAIL");
        verify(&plain, &red_log, &path, &red).unwrap();
        for (kind, verdict) in [("Absent", "neither"), ("Failed", "red")] {
            let outcome = if kind == "Absent" {
                r#""kind":"Absent","crate_name":"fchem-vv""#
            } else {
                r#""kind":"Failed","error":"stopped""#
            };
            let body = right
                .replace(r#""kind":"Evaluated""#, outcome)
                .replace("green", verdict);
            let mut rows = full_log(&body, "null");
            rows[4] = rows[4].replace("green", verdict);
            rows[1] = rows[1].replace("Evaluated", kind).replace("green", verdict);
            assert!(verify(&plain, &rows, &path, &body).is_err());
            rows[3] = rows[3].replace("PASS", "Unavailable");
            if kind == "Absent" {
                // Neither an attempt nor its consumed operations can belong to
                // an absent stage, even if the corresponding log agrees.
                assert!(verify(&plain, &rows, &path, &body).is_err());
                let idle = absent_receipt(&right);
                rows[1] = rows[1].replace(r#""attempts":1"#, r#""attempts":0"#);
                rows[2] = rows[2]
                    .replace(r#""consumed":3"#, r#""consumed":0"#)
                    .replace(r#""counted":2"#, r#""counted":0"#);
                rows[4] = record(&idle, "null").replace("green", "neither");
                verify(&plain, &rows, &path, &idle).unwrap();
            } else {
                verify(&plain, &rows, &path, &body).unwrap();
            }
        }
        let mut swapped = lines.clone();
        swapped[2] = swapped[2].replace(&b3::digest(b"one"), &b3::digest(b"two"));
        assert!(verify(&plain, &swapped, &path, &right).is_err());
        assert!(verify(&plain, &[], &path, &right).is_err());
        let mixed = record(&format!("{right} "), "null");
        assert!(
            verify(&plain, &[mixed], &path, &right)
                .unwrap_err()
                .contains("different receipt")
        );
        let stale = row.replace(&plain.git_rev, &"0".repeat(40));
        assert!(
            verify(&plain, &[stale], &path, &right)
                .unwrap_err()
                .contains("git_rev")
        );
        let wrong = [
            ("receipt journey", receipt("J-Z-02", &h, None), path.clone()),
            (
                "receipt spec_hash",
                receipt("J-Z-01", &"cd".repeat(32), None),
                path.clone(),
            ),
            (
                "receipt profile",
                receipt("J-Z-01", &h, Some("known-answer")),
                path.clone(),
            ),
            (
                "receipt path",
                receipt("J-Z-01", &h, None),
                format!("ledger/journeys/J-Z-01/{h}.0123456789ab.x.json"),
            ),
        ];
        for (what, text, rel) in &wrong {
            let err = verify(&plain, &[], rel, text).expect_err(what);
            assert!(err.contains(what), "{what}: {err}");
        }
        // A profile run: the receipt names that profile and its path carries it.
        let ka = prepared(Some("known-answer"));
        let ka_path = format!("ledger/journeys/J-Z-01/{h}.known-answer.0123456789ab.json");
        let ka_receipt = receipt("J-Z-01", &h, Some("known-answer"));
        let ka_log = full_log(&ka_receipt, &jstr("known-answer"));
        assert!(verify(&ka, &ka_log, &ka_path, &ka_receipt).is_ok());
        assert!(
            verify(&ka, &[], &path, &ka_receipt).is_err(),
            "profile missing from the path"
        );
        assert!(
            verify(
                &ka,
                &[],
                &ka_path,
                &receipt("J-Z-01", &h, Some("real-anchor"))
            )
            .is_err(),
            "another profile's receipt"
        );
        assert!(
            verify(&ka, &[], &ka_path, &receipt("J-Z-01", &h, None)).is_err(),
            "a receipt without the profile asked for"
        );
        // A receipt that names its journey twice is refused, whichever value a reader keeps.
        let doubled = receipt("J-Z-01", &h, None).replacen('{', "{\"journey\":\"J-Z-02\",", 1);
        assert!(verify(&plain, &[], &path, &doubled).is_err(), "{doubled}");
        // A collected line that check-log refuses fails the run.
        let bad = verify(
            &plain,
            &["{\"ts\":1}".to_owned()],
            &path,
            &receipt("J-Z-01", &h, None),
        );
        assert!(bad.is_err());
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
