#![forbid(unsafe_code)]
//! BD-074.03: Docs coverage test verifying every live `cargo xtask` subcommand has a complete
//! five-field entry in `docs/delivery/CHECKS.md` (command & enforces, IDs, planted defect,
//! honest control, owning bead), with planted undocumented-subcommand and incomplete-entry arms
//! and §56.0 JSON-lines logging (`bead = "BD-074.03"`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use xtask::journey::b3;
use xtask::journey::run_log::RunLine;

const REQUIRED_FIELDS: [&str; 5] = [
    "Command & enforces:",
    "IDs:",
    "Planted defect:",
    "Honest control:",
    "Owning bead:",
];

#[derive(Debug, Clone, Default)]
struct CheckEntry {
    fields: BTreeMap<String, String>,
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits directly under workspace root")
        .to_path_buf()
}

/// Enumerate every live subcommand printed under `Subcommands:` by `cargo xtask help`.
fn enumerate_live_subcommands() -> Vec<String> {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = xtask::run_cli(["help"], &mut out, &mut err);
    assert_eq!(
        code,
        0,
        "xtask help exited {code}: {}",
        String::from_utf8_lossy(&err)
    );
    let help = String::from_utf8(out).expect("utf-8 help output");
    let mut in_section = false;
    let mut cmds = Vec::new();
    for line in help.lines() {
        if line.trim() == "Subcommands:" {
            in_section = true;
            continue;
        }
        if !in_section {
            continue;
        }
        if line.trim().is_empty() {
            break;
        }
        if let Some(first) = line.split_whitespace().next() {
            cmds.push(first.to_owned());
        }
    }
    assert!(
        cmds.iter().any(|c| c == "help"),
        "expected utility subcommand `help` in xtask help output: {cmds:?}"
    );
    cmds.retain(|c| c != "help");
    assert!(
        !cmds.is_empty(),
        "xtask help enumerated zero check subcommands"
    );
    cmds
}

/// Parse primary subcommand arms from `match subcmd` in `xtask/src/lib.rs` (excluding aliases
/// `help`, `-h`, `--help`, and `log`) so a dispatched subcommand omitted from `USAGE` cannot
/// bypass `BD-074.03`.
fn enumerate_dispatched_subcommands(lib_rs: &str) -> BTreeSet<String> {
    let mut in_match = false;
    let mut cmds = BTreeSet::new();
    for line in lib_rs.lines() {
        let trimmed = line.trim();
        if trimmed == "let res = match subcmd {" {
            in_match = true;
            continue;
        }
        if !in_match {
            continue;
        }
        if trimmed.starts_with("other =>") || trimmed == "};" {
            break;
        }
        let Some((lhs, _)) = trimmed.split_once("=>") else {
            continue;
        };
        for pat in lhs.split('|') {
            let p = pat.trim();
            if let Some(inner) = p.strip_prefix('"').and_then(|s| s.strip_suffix('"'))
                && !matches!(inner, "help" | "-h" | "--help" | "log")
            {
                cmds.insert(inner.to_owned());
            }
        }
    }
    assert!(
        !cmds.is_empty(),
        "failed to parse dispatched subcommands from xtask/src/lib.rs"
    );
    cmds
}

/// Parse `### \`<subcommand>\`` sections and their `- **<Field>:** <value>` bullets from CHECKS.md.
fn parse_checks_md(markdown: &str) -> Result<BTreeMap<String, CheckEntry>, Vec<String>> {
    let mut entries: BTreeMap<String, CheckEntry> = BTreeMap::new();
    let mut errors = Vec::new();
    let mut in_live_section = false;
    let mut current: Option<String> = None;

    for raw_line in markdown.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix("## ") {
            in_live_section = rest.starts_with("Live ");
            if !in_live_section {
                current = None;
            }
            continue;
        }
        if !in_live_section {
            continue;
        }
        if let Some(rest) = line.strip_prefix("### ") {
            let trimmed = rest.trim();
            if let Some(name) = trimmed
                .strip_prefix('`')
                .and_then(|s| s.strip_suffix('`'))
                .filter(|s| !s.is_empty())
            {
                if entries.contains_key(name) {
                    errors.push(format!("duplicate entry for subcommand `{name}`"));
                } else {
                    entries.insert(name.to_owned(), CheckEntry::default());
                }
                current = Some(name.to_owned());
            } else {
                errors.push(format!(
                    "malformed subcommand heading `### {trimmed}` (must be backtick-wrapped)"
                ));
                current = None;
            }
            continue;
        }
        let Some(ref cmd) = current else {
            continue;
        };
        if let Some(rest) = line.strip_prefix("- **")
            && let Some((label, value)) = rest.split_once("**")
        {
            let key = label.trim().to_owned();
            let val = value.trim().to_owned();
            if let Some(entry) = entries.get_mut(cmd) {
                match entry.fields.entry(key) {
                    std::collections::btree_map::Entry::Occupied(e) => {
                        errors.push(format!("duplicate field `{}` in entry `{cmd}`", e.key()));
                    }
                    std::collections::btree_map::Entry::Vacant(e) => {
                        e.insert(val);
                    }
                }
            }
        }
    }

    if errors.is_empty() {
        Ok(entries)
    } else {
        Err(errors)
    }
}

/// Validate that every `subcommand` in `live_cmds` has a complete five-field entry in `markdown`.
fn verify_docs(live_cmds: &[String], markdown: &str) -> Result<Vec<(String, bool)>, Vec<String>> {
    let entries = parse_checks_md(markdown)?;
    let mut findings = Vec::new();
    let mut per_cmd = Vec::with_capacity(live_cmds.len());
    let mut live_set: BTreeSet<&str> = BTreeSet::new();

    for cmd in live_cmds {
        if !live_set.insert(cmd.as_str()) {
            findings.push(format!("duplicate live subcommand `{cmd}`"));
            per_cmd.push((cmd.clone(), false));
            continue;
        }
        let Some(entry) = entries.get(cmd) else {
            findings.push(format!("subcommand `{cmd}` has no entry in CHECKS.md"));
            per_cmd.push((cmd.clone(), false));
            continue;
        };
        let mut ok = true;
        for field in REQUIRED_FIELDS {
            match entry.fields.get(field) {
                Some(val) if field == "Command & enforces:" && !val.is_empty() => {
                    let documented = val
                        .split('`')
                        .find_map(|part| part.strip_prefix("cargo xtask "))
                        .and_then(|args| args.split_whitespace().next());
                    if documented != Some(cmd.as_str()) {
                        findings.push(format!(
                            "entry `{cmd}` names the wrong command in CHECKS.md"
                        ));
                        ok = false;
                    }
                }
                Some(val) if !val.trim().is_empty() => {}
                _ => {
                    findings.push(format!(
                        "entry `{cmd}` lacks required field `{field}` in CHECKS.md"
                    ));
                    ok = false;
                }
            }
        }
        per_cmd.push((cmd.clone(), ok));
    }

    for doc_cmd in entries.keys() {
        if !live_set.contains(doc_cmd.as_str()) {
            findings.push(format!(
                "stale entry `{doc_cmd}` in CHECKS.md does not match any live xtask subcommand"
            ));
        }
    }

    if findings.is_empty() {
        Ok(per_cmd)
    } else {
        Err(findings)
    }
}

fn emit_56_0_log_line(
    cmd: &str,
    checks_digest: &str,
    dispatch_digest: &str,
    ok: bool,
    started: Instant,
) -> String {
    RunLine::check("BD-074.03", format!("delivery/docs-test/{cmd}"), started)
        .input("checks_md", checks_digest.to_owned())
        .input("xtask_lib", dispatch_digest.to_owned())
        .outcome(if ok { "PASS" } else { "FAIL" })
        .render()
        .unwrap_or_else(|e| panic!("invalid §56.0 log line for `{cmd}`: {e}"))
}

#[test]
fn honest_all_live_xtask_subcommands_documented_with_five_fields_and_valid_56_0_log() {
    let start = Instant::now();
    let live_cmds = enumerate_live_subcommands();
    let lib_rs = std::fs::read_to_string(repo_root().join("xtask/src/lib.rs"))
        .expect("read xtask/src/lib.rs");
    let dispatched = enumerate_dispatched_subcommands(&lib_rs);
    let usage_set: BTreeSet<String> = live_cmds.iter().cloned().collect();
    assert_eq!(
        dispatched, usage_set,
        "run_cli match arms and USAGE subcommands drifted out of sync"
    );
    let checks_path = repo_root().join("docs/delivery/CHECKS.md");
    let raw = std::fs::read_to_string(&checks_path)
        .unwrap_or_else(|e| panic!("unreadable {}: {e}", checks_path.display()));
    let checks_digest = b3::digest(raw.as_bytes());
    let dispatch_digest = b3::digest(lib_rs.as_bytes());

    let per_cmd = verify_docs(&live_cmds, &raw)
        .unwrap_or_else(|errs| panic!("CHECKS.md failed BD-074.03:\n{}", errs.join("\n")));
    assert_eq!(per_cmd.len(), live_cmds.len());

    for (cmd, ok) in &per_cmd {
        assert!(*ok, "subcommand `{cmd}` did not pass");
        let json_line = emit_56_0_log_line(cmd, &checks_digest, &dispatch_digest, *ok, start);
        println!("{json_line}");
        assert!(json_line.contains("\"bead\":\"BD-074.03\""));
        assert!(json_line.contains("\"journey\":null"));
        assert!(json_line.contains("\"crate\":\"xtask\""));
        assert!(json_line.contains("\"refusal\":null"));
        assert!(json_line.contains("\"policy\":null"));
    }
}

#[test]
fn planted_undocumented_subcommand_fails() {
    let mut live_cmds = enumerate_live_subcommands();
    let checks_path = repo_root().join("docs/delivery/CHECKS.md");
    let raw = std::fs::read_to_string(&checks_path).unwrap();
    live_cmds.push("check-undocumented-plant".to_owned());

    let errs = verify_docs(&live_cmds, &raw)
        .expect_err("plant not detected: undocumented subcommand passed docs test");
    assert!(
        errs.iter()
            .any(|e| e.contains("check-undocumented-plant") && e.contains("no entry")),
        "expected undocumented subcommand error, got: {errs:?}"
    );
}

#[test]
fn entry_missing_planted_defect_fails() {
    let live_cmds = enumerate_live_subcommands();
    let checks_path = repo_root().join("docs/delivery/CHECKS.md");
    let raw = std::fs::read_to_string(&checks_path).unwrap();

    // Remove the first `- **Planted defect:**` bullet in a scratch copy.
    let mut removed = false;
    let mutated: String = raw
        .lines()
        .filter(|line| {
            if !removed && line.trim_start().starts_with("- **Planted defect:**") {
                removed = true;
                false
            } else {
                true
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(removed, "CHECKS.md must contain a Planted defect bullet");

    let errs = verify_docs(&live_cmds, &mutated)
        .expect_err("plant not detected: entry missing Planted defect passed docs test");
    assert!(
        errs.iter().any(|e| e.contains("Planted defect:")),
        "expected missing Planted defect error, got: {errs:?}"
    );
}

#[test]
fn entry_missing_honest_control_fails() {
    let live_cmds = enumerate_live_subcommands();
    let checks_path = repo_root().join("docs/delivery/CHECKS.md");
    let raw = std::fs::read_to_string(&checks_path).unwrap();

    // Remove the first `- **Honest control:**` bullet in a scratch copy.
    let mut removed = false;
    let mutated: String = raw
        .lines()
        .filter(|line| {
            if !removed && line.trim_start().starts_with("- **Honest control:**") {
                removed = true;
                false
            } else {
                true
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(removed, "CHECKS.md must contain an Honest control bullet");

    let errs = verify_docs(&live_cmds, &mutated)
        .expect_err("plant not detected: entry missing Honest control passed docs test");
    assert!(
        errs.iter().any(|e| e.contains("Honest control:")),
        "expected missing Honest control error, got: {errs:?}"
    );
}

#[test]
fn entry_missing_other_required_fields_and_stale_entry_fail() {
    let live_cmds = enumerate_live_subcommands();
    let checks_path = repo_root().join("docs/delivery/CHECKS.md");
    let raw = std::fs::read_to_string(&checks_path).unwrap();

    for field in ["Command & enforces:", "IDs:", "Owning bead:"] {
        let needle = format!("- **{field}**");
        let mut removed = false;
        let mutated: String = raw
            .lines()
            .filter(|line| {
                if !removed && line.trim_start().starts_with(&needle) {
                    removed = true;
                    false
                } else {
                    true
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(removed, "CHECKS.md missing `{needle}`");
        let errs = verify_docs(&live_cmds, &mutated).expect_err(&format!(
            "plant not detected: missing `{field}` passed docs test"
        ));
        assert!(
            errs.iter().any(|e| e.contains(field)),
            "expected missing `{field}` error, got: {errs:?}"
        );
    }

    // Stale entry not present in live `xtask help` must also fail.
    let stale_md = raw.replace(
        "### `check-schedule`",
        "### `ghost-subcommand`\n\n- **Command & enforces:** ghost\n- **IDs:** G-0\n- **Planted defect:** p\n- **Honest control:** h\n- **Owning bead:** BD-000\n\n### `check-schedule`",
    );
    let errs = verify_docs(&live_cmds, &stale_md)
        .expect_err("plant not detected: stale CHECKS.md entry passed");
    assert!(
        errs.iter().any(|e| e.contains("ghost-subcommand")),
        "expected stale entry error, got: {errs:?}"
    );

    // Duplicate field inside an entry must fail rather than silently overwriting.
    let dup_field_md = raw.replacen("- **IDs:**", "- **IDs:** DUP-1\n- **IDs:**", 1);
    let dup_errs = verify_docs(&live_cmds, &dup_field_md)
        .expect_err("plant not detected: duplicate field passed");
    assert!(
        dup_errs.iter().any(|e| e.contains("duplicate field")),
        "expected duplicate field error, got: {dup_errs:?}"
    );

    // Malformed non-backticked heading inside Live section must fail rather than being skipped.
    let bad_hdr_md = raw.replacen("### `check-schedule`", "### check-schedule", 1);
    let hdr_errs = verify_docs(&live_cmds, &bad_hdr_md)
        .expect_err("plant not detected: malformed heading passed");
    assert!(
        hdr_errs
            .iter()
            .any(|e| e.contains("malformed subcommand heading")),
        "expected malformed heading error, got: {hdr_errs:?}"
    );
}

#[test]
fn duplicate_live_cmd_duplicate_heading_and_whitespace_field_fail() {
    let live = enumerate_live_subcommands();
    let raw = std::fs::read_to_string(repo_root().join("docs/delivery/CHECKS.md")).unwrap();
    let mut duplicate = live.clone();
    duplicate.push("check-schedule".to_owned());
    let errors = verify_docs(&duplicate, &raw).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("duplicate live subcommand `check-schedule`"))
    );

    let ids = raw.lines().find(|l| l.starts_with("- **IDs:**")).unwrap();
    for (old, plant, reason) in [
        (
            "### `check-schedule`",
            "### `check-schedule`\n### `check-schedule`",
            "duplicate entry",
        ),
        (ids, "- **IDs:**   \t ", "lacks required field `IDs:`"),
        (
            "`cargo xtask check-schedule`",
            "`cargo xtask check-scope`",
            "wrong command",
        ),
    ] {
        let errors = verify_docs(&live, &raw.replacen(old, plant, 1)).unwrap_err();
        assert!(
            errors
                .iter()
                .any(|e| e.contains("check-schedule") && e.contains(reason)),
            "{plant:?}: {errors:?}"
        );
    }
}
