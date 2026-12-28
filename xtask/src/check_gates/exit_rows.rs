//! What `fchem-claims.json` records of the M0 exit under `gate_evidence."G-WEDGE-00"`: §37.5 rows under `rows` and kill
//! criteria under `kills` (BD-068.11, BD-069.03; §50.0, §54.0 rule 7).
//!
//! G-WEDGE-00 is an exit, not a G-VV-CG gate: it has rows instead of two arms. A record names the files its value was
//! read from with their digests, the commit and the date. Row 5, the incremental test build, is the record that
//! `cargo xtask build-time` writes, and its three status fields must follow from its measured value. Every other record
//! lists under `evidence` which stages of a lane log, or which tests of a `cargo test` log, passed; the file must say so.
//!
//! Green does NOT prove that the exit holds, that every row is recorded, that a record's commit is the candidate, or
//! that a `cargo test` log, which names no revision, comes from that commit. `docs/delivery/BD-075/exit_record.py`
//! judges all nine rows at one revision.

use std::collections::BTreeMap;
use std::path::Path;

use super::{GateFinding, is_sha40, is_valid_iso_date, read_regular_file};
use crate::ci::build_time::validate_kill_wedge_01_json;
use crate::journey::b3;
use crate::json::{JsonValue, parse_json};
use crate::loc::thresholds::{VALID_ACTIONS, VALID_CONCLUSIONS, VALID_DISPOSITIONS};

/// The exit's id in `gate_evidence`.
pub const GATE: &str = "G-WEDGE-00";

type Record = BTreeMap<String, JsonValue>;
type Fault = (&'static str, String);

/// Every fault of the recorded rows and kill criteria.
#[must_use]
pub fn check(root: &Path, record: &Record) -> Vec<GateFinding> {
    let mut found: Vec<(String, Fault)> = Vec::new();
    if let Some(rows) = record.get("rows").and_then(JsonValue::as_object) {
        for (number, row) in rows {
            let faults = match (number.as_bytes(), row.as_object()) {
                ([b'5'], Some(_)) => build_time_faults(root, row),
                ([b'1'..=b'9'], Some(row)) => [
                    source_faults(row),
                    evidence_faults(root, row),
                    status_faults(row),
                ]
                .concat(),
                _ => vec![(
                    "bad-row",
                    "a row is an object under a number from 1 to 9".to_owned(),
                )],
            };
            let id = format!("{GATE} row {number}");
            found.extend(faults.into_iter().map(|fault| (id.clone(), fault)));
        }
    } else {
        let why = "the exit's record must hold a `rows` object".to_owned();
        found.push((GATE.to_owned(), ("no-rows", why)));
    }
    if let Some(kills) = record.get("kills") {
        for (id, kill) in kills.as_object().into_iter().flatten() {
            let faults = match kill.as_object() {
                Some(kill) if id.starts_with("KILL-") => [
                    source_faults(kill),
                    evidence_faults(root, kill),
                    kill_faults(kill),
                ]
                .concat(),
                _ => vec![(
                    "bad-kill",
                    "a kill criterion is an object under its KILL id".to_owned(),
                )],
            };
            found.extend(faults.into_iter().map(|fault| (id.clone(), fault)));
        }
        if kills.as_object().is_none() {
            let why = "`kills` must be an object".to_owned();
            found.push((GATE.to_owned(), ("bad-kill", why)));
        }
    }
    found
        .into_iter()
        .map(|(id, (rule, why))| GateFinding::new("exit-row", rule, &id, why))
        .collect()
}

fn text<'a>(record: &'a Record, key: &str) -> &'a str {
    record.get(key).and_then(JsonValue::as_str).unwrap_or("")
}

/// The commit and the date of the measurement.
fn source_faults(record: &Record) -> Vec<Fault> {
    let mut out = Vec::new();
    let (commit, date) = (text(record, "commit"), text(record, "date"));
    if !is_sha40(commit) {
        out.push(("bad-commit", format!("commit `{commit}`")));
    }
    if !date.get(..10).is_some_and(is_valid_iso_date) {
        out.push(("bad-date", format!("date `{date}`")));
    }
    out
}

/// The text of an evidence file that still has the recorded digest.
fn artefact(root: &Path, path: &str, digest: &str) -> Result<String, Fault> {
    if !path.starts_with("docs/delivery/") || path.split('/').any(|part| part == "..") {
        let why = format!("artefact `{path}` is not a file under docs/delivery/");
        return Err(("bad-artefact", why));
    }
    let bytes = read_regular_file(&root.join(path)).map_err(|why| ("bad-artefact", why))?;
    let now = b3::digest(bytes.as_bytes());
    if now != digest {
        let why = format!("{path} is {now}, the record says `{digest}`");
        return Err(("artefact-changed", why));
    }
    Ok(bytes)
}

/// Row 5 is `cargo xtask build-time`'s own record.
fn build_time_faults(root: &Path, row: &JsonValue) -> Vec<Fault> {
    let Some(record) = row.as_object() else {
        return Vec::new();
    };
    let mut out = source_faults(record);
    let (path, digest) = (text(record, "artefact"), text(record, "artefact_digest"));
    out.extend(artefact(root, path, digest).err());
    if let Err(why) = validate_kill_wedge_01_json(row) {
        out.push(("bad-measurement", why));
    }
    out
}

/// Each file under `evidence` shows each stage or test it is cited for as passed.
fn evidence_faults(root: &Path, record: &Record) -> Vec<Fault> {
    let Some(files) = record
        .get("evidence")
        .and_then(JsonValue::as_object)
        .filter(|files| !files.is_empty())
    else {
        return vec![(
            "no-evidence",
            "the record names no evidence file".to_owned(),
        )];
    };
    let mut out = Vec::new();
    for (path, file) in files {
        let shows = file.as_object().and_then(|f| f.get("shows"));
        let shows = shows.and_then(JsonValue::as_array).unwrap_or_default();
        if shows.is_empty() {
            let why = format!("nothing says what `{path}` shows");
            out.push(("no-evidence", why));
        }
        let digest = file.as_object().map_or("", |f| text(f, "artefact_digest"));
        let log = match artefact(root, path, digest) {
            Ok(log) => results(&log, text(record, "commit")),
            Err(fault) => {
                out.push(fault);
                continue;
            }
        };
        for name in shows {
            if name.as_str().and_then(|name| log.get(name)) != Some(&true) {
                let why = format!("{path} does not show {name:?} as passed");
                out.push(("not-shown", why));
            }
        }
    }
    out
}

/// Every stage of a lane log and every test of a `cargo test` log, and whether each of its lines says that it passed. A
/// stage passed only at `commit`.
fn results(log: &str, commit: &str) -> BTreeMap<String, bool> {
    let mut out = BTreeMap::new();
    for line in log.lines() {
        let (name, passed) = if let Some(rest) = line.strip_prefix("test ") {
            let Some((name, result)) = rest.split_once(" ... ") else {
                continue;
            };
            (name.to_owned(), result == "ok")
        } else if let Ok(JsonValue::Object(entry)) = parse_json(line) {
            let passed = text(&entry, "outcome") == "PASS" && text(&entry, "git_rev") == commit;
            (text(&entry, "stage").to_owned(), passed)
        } else {
            continue;
        };
        *out.entry(name).or_insert(true) &= passed;
    }
    out
}

/// The three separate status fields of §54.0 rule 7, each in its own words.
fn status_faults(record: &Record) -> Vec<Fault> {
    let mut out = Vec::new();
    if record.contains_key("status") {
        out.push((
            "bad-status",
            "one `status` field merges the three".to_owned(),
        ));
    }
    for (field, words) in [
        ("test_disposition", VALID_DISPOSITIONS),
        ("scientific_conclusion", VALID_CONCLUSIONS),
        ("portfolio_action", VALID_ACTIONS),
    ] {
        let word = text(record, field);
        if !words.contains(&word) {
            out.push(("bad-status", format!("{field} `{word}`")));
        }
    }
    out
}

/// A kill criterion that did not fire met its test and continues. One that fired names its fallback.
fn kill_faults(kill: &Record) -> Vec<Fault> {
    let mut out = status_faults(kill);
    let met = text(kill, "test_disposition") == "CriterionMet";
    let goes_on = text(kill, "portfolio_action") == "Continue";
    let agrees = match kill.get("fired") {
        Some(JsonValue::Bool(false)) => {
            met && goes_on && kill.get("fallback") == Some(&JsonValue::Null)
        }
        Some(JsonValue::Bool(true)) => !met && !goes_on && !text(kill, "fallback").is_empty(),
        _ => false,
    };
    if out.is_empty() && !agrees {
        let why = "`fired` does not agree with the status fields and the fallback".to_owned();
        out.push(("bad-kill", why));
    }
    out
}
