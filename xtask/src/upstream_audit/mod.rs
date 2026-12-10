//! Read-only candidate-upstream audit (`xtask upstream-audit`; BD-605.03–.05; §41.6 rule 3(b); G-SUB-105).
//!
//! Fetches upstream candidates into scratch clones (`${BIG_SCRATCH:-${TMPDIR:-/tmp}}/fchem-<name>`),
//! never touching `.deps/`, `franken-stack.lock`, `upstream.lock`, or any `Cargo.lock`. Records full
//! 40-hex commits and blob hashes, diffs V0 rustdoc-JSON public-item digests against a baseline,
//! classifies diffs (`API`, `schema`, `numerical`, `licence`, `performance`), and opens one
//! qualification-candidate bead per V0 public-item change via `br create`.

pub mod bead;
pub mod classify;
pub mod diff;
pub mod fetch;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::check_stack_lock::{STACK_LOCK, UPSTREAM_LOCK, parse_stack_manifest};
use crate::journey::b3;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

use self::bead::{CandidateChange, CreatedBead, changes_from_diff, emit_beads};
use self::classify::{ClassifyInput, DiffClass, classify_diff};
use self::diff::{V0Diff, V0Digests, diff_digests, regenerate_in_scratch};
use self::fetch::{
    FetchFailure, ObservedCommit, default_scratch_dir, fetch_into_scratch, git_diff_between,
    snapshot_locks, stage_constellation_siblings, validate_full_rev, verify_locks_unchanged,
};

pub const BEAD: &str = "BD-605";
/// Default V0 rustdoc-JSON public-item digest baseline path produced by BD-010.03.
pub const DEFAULT_V0_BASELINE: &str = "docs/delivery/v0_rustdoc_baseline.tsv";

/// Outcome for one audited upstream project.
#[derive(Debug, Clone)]
pub struct ProjectAudit {
    pub project: String,
    pub pinned_rev: String,
    pub observed: Option<ObservedCommit>,
    pub fetch_failure: Option<FetchFailure>,
    pub v0_diff: V0Diff,
    pub classes: BTreeSet<DiffClass>,
    pub created_beads: Vec<CreatedBead>,
}

/// Complete audit verdict.
#[derive(Debug, Clone, Default)]
pub struct AuditVerdict {
    pub projects: Vec<ProjectAudit>,
    pub lock_violations: Vec<String>,
    pub errors: Vec<String>,
}

impl AuditVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.lock_violations.is_empty() && self.errors.is_empty()
    }
}

/// Configuration for running an upstream audit.
#[derive(Debug, Clone)]
pub struct AuditOpts {
    pub repo_root: PathBuf,
    pub stack_lock: Option<PathBuf>,
    pub baseline_tsv: Option<PathBuf>,
    pub candidate_tsv: Option<PathBuf>,
    pub extract_rustdoc: Vec<(String, PathBuf)>,
    pub projects: BTreeMap<String, String>,
    pub fetch_all: bool,
    pub scratch_root: Option<PathBuf>,
    pub beads_dir: Option<PathBuf>,
    pub br_bin: Option<PathBuf>,
    pub numerical_crates: BTreeSet<String>,
    pub out_report: Option<PathBuf>,
    pub log: Option<PathBuf>,
    pub json: bool,
}

impl Default for AuditOpts {
    fn default() -> Self {
        Self {
            repo_root: PathBuf::from("."),
            stack_lock: None,
            baseline_tsv: None,
            candidate_tsv: None,
            extract_rustdoc: Vec::new(),
            projects: BTreeMap::new(),
            fetch_all: false,
            scratch_root: None,
            beads_dir: None,
            br_bin: None,
            numerical_crates: BTreeSet::new(),
            out_report: None,
            log: None,
            json: false,
        }
    }
}

const CLI_USE: &str = "Usage: cargo xtask upstream-audit [--repo-root PATH] [--stack-lock PATH] \
[--baseline PATH] [--candidate PATH] [--extract-rustdoc CRATE=JSON]... [--project NAME=REMOTE]... [--fetch-all] \
[--scratch-root PATH] [--beads-dir PATH] [--br-bin PATH] [--out PATH] [--log PATH] [--json] [-h|--help]\n";

fn split_eq(s: &str, flag: &str) -> Result<(String, String), String> {
    let (k, v) = s
        .split_once('=')
        .ok_or_else(|| format!("`{flag}` wants `NAME=REMOTE`, got `{s}`"))?;
    if k.is_empty() || v.is_empty() {
        return Err(format!("`{flag}` requires non-empty NAME and REMOTE"));
    }
    Ok((k.to_owned(), v.to_owned()))
}

fn parse_opts(args: &[String], out: &mut dyn std::io::Write) -> Result<Option<AuditOpts>, String> {
    let mut opts = AuditOpts::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(None);
            }
            "--json" => {
                opts.json = true;
                i += 1;
            }
            "--fetch-all" => {
                opts.fetch_all = true;
                i += 1;
            }
            "--repo-root" => {
                opts.repo_root = PathBuf::from(crate::next_arg(args, &mut i, "--repo-root")?);
            }
            "--stack-lock" => {
                opts.stack_lock = crate::next_path(args, &mut i, "--stack-lock")?;
            }
            "--baseline" => {
                opts.baseline_tsv = crate::next_path(args, &mut i, "--baseline")?;
            }
            "--candidate" => {
                opts.candidate_tsv = crate::next_path(args, &mut i, "--candidate")?;
            }
            "--extract-rustdoc" => {
                let (k, v) = split_eq(
                    crate::next_arg(args, &mut i, "--extract-rustdoc")?,
                    "--extract-rustdoc",
                )?;
                opts.extract_rustdoc.push((k, PathBuf::from(v)));
            }
            "--project" => {
                let (k, v) = split_eq(crate::next_arg(args, &mut i, "--project")?, "--project")?;
                opts.projects.insert(k, v);
            }
            "--scratch-root" => {
                opts.scratch_root = crate::next_path(args, &mut i, "--scratch-root")?;
            }
            "--beads-dir" => {
                opts.beads_dir = crate::next_path(args, &mut i, "--beads-dir")?;
            }
            "--br-bin" => {
                opts.br_bin = crate::next_path(args, &mut i, "--br-bin")?;
            }
            "--out" => {
                opts.out_report = crate::next_path(args, &mut i, "--out")?;
            }
            "--log" => {
                opts.log = crate::next_path(args, &mut i, "--log")?;
            }
            f => {
                return Err(format!(
                    "unknown option `{f}` for `upstream-audit`\n\n{CLI_USE}"
                ));
            }
        }
    }
    Ok(Some(opts))
}

fn validate_out_path(path: &Path) -> Result<(), String> {
    for comp in path.components() {
        if comp.as_os_str() == "evidence" {
            return Err(format!(
                "refusing audit output under `evidence/`: `{}`",
                path.display()
            ));
        }
    }
    if let Some(fname) = path.file_name().and_then(|s| s.to_str())
        && matches!(fname, STACK_LOCK | UPSTREAM_LOCK | "Cargo.lock")
    {
        return Err(format!(
            "refusing audit output overwriting lock file `{}`",
            path.display()
        ));
    }
    Ok(())
}

/// Execute the read-only upstream audit, enforcing lock immutability before and after.
#[must_use]
pub fn run_audit(opts: &AuditOpts) -> AuditVerdict {
    let mut verdict = AuditVerdict::default();
    let locks_before = snapshot_locks(&opts.repo_root);

    let stack_path = opts
        .stack_lock
        .clone()
        .unwrap_or_else(|| opts.repo_root.join(STACK_LOCK));
    let manifest = match std::fs::read_to_string(&stack_path)
        .map_err(|e| format!("`{}` unreadable: {e}", stack_path.display()))
        .and_then(|raw| parse_stack_manifest(&raw))
    {
        Ok(m) => m,
        Err(e) => {
            verdict.errors.push(e);
            return verdict;
        }
    };

    // Map each pinned upstream project -> distinct (pinned_rev, remote_url, crates) entries so
    // repos with multiple workspace pins (e.g. FD-16 main/worker vs FD-28 mcp) are all audited.
    let mut pinned_projects: BTreeMap<String, Vec<(String, String, Vec<String>)>> = BTreeMap::new();
    for row in &manifest.rows {
        let Some(rev) = row.rev.as_deref() else {
            continue;
        };
        if let Err(e) = validate_full_rev(rev) {
            verdict
                .errors
                .push(format!("row `{}` ({}): {e}", row.id, row.name));
            continue;
        }
        let remote = row
            .source
            .as_deref()
            .map(|s| s.strip_prefix("git+").unwrap_or(s).to_owned())
            .unwrap_or_default();
        let entries = pinned_projects.entry(row.name.clone()).or_default();
        let slot = if let Some(existing) = entries.iter_mut().find(|(r, _, _)| r == rev) {
            if existing.1.is_empty() && !remote.is_empty() {
                existing.1 = remote;
            }
            existing
        } else {
            entries.push((rev.to_owned(), remote, Vec::new()));
            entries.last_mut().expect("just pushed")
        };
        if row.crates.is_empty() {
            if !slot.2.contains(&row.name) {
                slot.2.push(row.name.clone());
            }
        } else {
            for c in &row.crates {
                if !slot.2.contains(c) {
                    slot.2.push(c.clone());
                }
            }
        }
    }

    let effective_baseline = opts.baseline_tsv.clone().or_else(|| {
        let p = opts.repo_root.join(DEFAULT_V0_BASELINE);
        p.is_file().then_some(p)
    });
    let baseline = match &effective_baseline {
        Some(p) => match std::fs::read_to_string(p)
            .map_err(|e| format!("baseline `{}` unreadable: {e}", p.display()))
            .and_then(|s| V0Digests::parse_tsv(&s))
        {
            Ok(d) => Some(d),
            Err(e) => {
                verdict.errors.push(e);
                None
            }
        },
        None => None,
    };

    let candidate_override = match &opts.candidate_tsv {
        Some(p) => match std::fs::read_to_string(p)
            .map_err(|e| format!("candidate `{}` unreadable: {e}", p.display()))
            .and_then(|s| V0Digests::parse_tsv(&s))
        {
            Ok(d) => Some(d),
            Err(e) => {
                verdict.errors.push(e);
                None
            }
        },
        None => None,
    };

    // Determine which projects to fetch: explicit `--project NAME=REMOTE` overrides, or all pinned
    // projects when `--fetch-all` is set.
    let mut targets: BTreeMap<String, String> = opts.projects.clone();
    if opts.fetch_all {
        for (name, entries) in &pinned_projects {
            if let Some((_, remote, _)) = entries.iter().find(|(_, rem, _)| !rem.is_empty()) {
                targets
                    .entry(name.clone())
                    .or_insert_with(|| remote.clone());
            }
        }
    }

    for (project, remote) in targets {
        let Some(pins) = pinned_projects.get(&project) else {
            verdict.errors.push(format!(
                "project `{project}` has no pinned revision in franken-stack.lock"
            ));
            continue;
        };
        let scratch_dir = match &opts.scratch_root {
            Some(sr) => sr.join(format!("fchem-{project}")),
            None => default_scratch_dir(&project),
        };
        // Guard against ever targeting `.deps/`.
        if scratch_dir.components().any(|c| c.as_os_str() == ".deps") {
            verdict.errors.push(format!(
                "refusing scratch clone inside `.deps/`: `{}`",
                scratch_dir.display()
            ));
            continue;
        }

        match fetch_into_scratch(&project, &remote, &scratch_dir) {
            Err(fail) => {
                // §41.6 failure table: record fetch failure; `.deps/` clones stay authoritative.
                for (pinned_rev, _, _) in pins {
                    verdict.projects.push(ProjectAudit {
                        project: project.clone(),
                        pinned_rev: pinned_rev.clone(),
                        observed: None,
                        fetch_failure: Some(fail.clone()),
                        v0_diff: V0Diff::default(),
                        classes: BTreeSet::new(),
                        created_beads: Vec::new(),
                    });
                }
            }
            Ok(obs) => {
                for (pinned_rev, _, crates) in pins {
                    let (file_diffs, diff_failed) =
                        match git_diff_between(&scratch_dir, pinned_rev, &obs.commit_rev) {
                            Ok(diffs) => (diffs, false),
                            Err(e) => {
                                verdict.errors.push(format!(
                                    "git diff failed for `{project}` ({pinned_rev}..{}): {e}",
                                    obs.commit_rev
                                ));
                                (Vec::new(), true)
                            }
                        };
                    let v0_diff = if let Some(base) = &baseline {
                        let scoped_base = base.filter_crates(crates);
                        let v0_crates = scoped_base.crate_names();
                        let cand_res = if let Some(ov) = &candidate_override {
                            Ok(ov.filter_crates(crates))
                        } else if obs.commit_rev == *pinned_rev {
                            Ok(scoped_base.clone())
                        } else if v0_crates.is_empty() {
                            Ok(V0Digests::default())
                        } else {
                            stage_constellation_siblings(&scratch_dir)
                                .and_then(|_| regenerate_in_scratch(&scratch_dir, &v0_crates))
                                .map(|d| d.filter_crates(&v0_crates))
                        };
                        match cand_res {
                            Ok(cand) => diff_digests(&scoped_base, &cand),
                            Err(e) => {
                                verdict.errors.push(e);
                                V0Diff::default()
                            }
                        }
                    } else {
                        V0Diff::default()
                    };

                    let declares_num = crates.iter().any(|c| opts.numerical_crates.contains(c))
                        || opts.numerical_crates.contains(&project);
                    let mut classes = classify_diff(&ClassifyInput {
                        v0_diff: v0_diff.clone(),
                        file_diffs,
                        declares_numerical_properties: declares_num,
                    });
                    if diff_failed && obs.commit_rev != *pinned_rev {
                        for c in DiffClass::ALL {
                            classes.insert(c);
                        }
                    }

                    let changes: Vec<CandidateChange> =
                        changes_from_diff(&v0_diff, &classes, pinned_rev, &obs.commit_rev);
                    let created_beads = if !changes.is_empty() {
                        let tracker = opts.beads_dir.as_deref().unwrap_or(&opts.repo_root);
                        match emit_beads(opts.br_bin.as_deref(), tracker, &changes) {
                            Ok(bs) => bs,
                            Err(e) => {
                                verdict.errors.push(e);
                                Vec::new()
                            }
                        }
                    } else {
                        Vec::new()
                    };

                    verdict.projects.push(ProjectAudit {
                        project: project.clone(),
                        pinned_rev: pinned_rev.clone(),
                        observed: Some(obs.clone()),
                        fetch_failure: None,
                        v0_diff,
                        classes,
                        created_beads,
                    });
                }
            }
        }
    }

    let locks_before_report = snapshot_locks(&opts.repo_root);
    if let Err(mutated) = verify_locks_unchanged(&locks_before, &locks_before_report) {
        verdict.lock_violations.extend(mutated);
    }

    if let Some(out_path) = &opts.out_report {
        if let Err(e) = validate_out_path(out_path) {
            verdict.errors.push(e);
        } else {
            if let Some(parent) = out_path.parent()
                && !parent.as_os_str().is_empty()
            {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Err(e) = std::fs::write(out_path, render_json(&verdict)) {
                verdict.errors.push(format!(
                    "write audit report `{}` failed: {e}",
                    out_path.display()
                ));
            }
        }
    }

    let locks_after = snapshot_locks(&opts.repo_root);
    if let Err(mutated) = verify_locks_unchanged(&locks_before, &locks_after) {
        for m in mutated {
            if !verdict.lock_violations.contains(&m) {
                verdict.lock_violations.push(m);
            }
        }
    }

    verdict
}

/// Render human-readable verdict summary.
#[must_use]
pub fn render(v: &AuditVerdict) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{} upstream-audit: {} project(s), {} lock violation(s), {} error(s)",
        if v.is_ok() { "PASS" } else { "FAIL" },
        v.projects.len(),
        v.lock_violations.len(),
        v.errors.len()
    );
    for p in &v.projects {
        if let Some(f) = &p.fetch_failure {
            let _ = writeln!(
                s,
                "  {} fetch-failed ({}): {}",
                p.project, f.remote, f.reason
            );
        } else if let Some(o) = &p.observed {
            let cls: Vec<&str> = p.classes.iter().map(|c| c.as_str()).collect();
            let _ = writeln!(
                s,
                "  {} pinned={} observed={} classes=[{}] beads={}",
                p.project,
                p.pinned_rev,
                o.commit_rev,
                cls.join(","),
                p.created_beads.len()
            );
        }
    }
    for lv in &v.lock_violations {
        let _ = writeln!(s, "  LOCK VIOLATION: {lv}");
    }
    for e in &v.errors {
        let _ = writeln!(s, "  ERROR: {e}");
    }
    s
}

/// Render JSON report payload.
#[must_use]
pub fn render_json(v: &AuditVerdict) -> String {
    let projects: Vec<String> = v
        .projects
        .iter()
        .map(|p| {
            let obs_rev = p
                .observed
                .as_ref()
                .map_or_else(|| "null".to_owned(), |o| jstr(&o.commit_rev));
            let clone_b3 = p
                .observed
                .as_ref()
                .map_or_else(|| "null".to_owned(), |o| jstr(&o.clone_blake3));
            let fetch_err = p
                .fetch_failure
                .as_ref()
                .map_or_else(|| "null".to_owned(), |f| jstr(&f.reason));
            let cls: Vec<String> = p.classes.iter().map(|c| jstr(c.as_str())).collect();
            let beads: Vec<String> = p.created_beads.iter().map(|b| jstr(&b.bead_id)).collect();
            format!(
                "{{\"project\":{},\"pinned_rev\":{},\"observed_rev\":{obs_rev},\"clone_blake3\":{clone_b3},\"fetch_failure\":{fetch_err},\"v0_added\":{},\"v0_removed\":{},\"v0_changed\":{},\"classes\":[{}],\"created_beads\":[{}]}}",
                jstr(&p.project),
                jstr(&p.pinned_rev),
                p.v0_diff.added.len(),
                p.v0_diff.removed.len(),
                p.v0_diff.changed.len(),
                cls.join(","),
                beads.join(","),
            )
        })
        .collect();
    let lvs: Vec<String> = v.lock_violations.iter().map(|s| jstr(s)).collect();
    let errs: Vec<String> = v.errors.iter().map(|s| jstr(s)).collect();
    format!(
        "{{\"check\":\"upstream-audit\",\"ok\":{},\"projects\":[{}],\"lock_violations\":[{}],\"errors\":[{}]}}",
        v.is_ok(),
        projects.join(","),
        lvs.join(","),
        errs.join(",")
    )
}

/// `cargo xtask upstream-audit`.
///
/// # Errors
/// Usage or I/O error.
pub fn run_cli(
    args: &[String],
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> Result<i32, String> {
    let Some(opts) = parse_opts(args, out)? else {
        return Ok(0);
    };
    if !opts.extract_rustdoc.is_empty() {
        if !opts.projects.is_empty() || opts.fetch_all {
            return Err(
                "`--extract-rustdoc` cannot be combined with `--project` or `--fetch-all`".into(),
            );
        }
        let mut combined = V0Digests::default();
        for (crate_name, json_path) in &opts.extract_rustdoc {
            let raw = std::fs::read_to_string(json_path).map_err(|e| {
                format!(
                    "rustdoc JSON `{}` unreadable for `{crate_name}`: {e}",
                    json_path.display()
                )
            })?;
            let extracted = diff::extract_from_rustdoc_json(crate_name, &raw)?;
            for item in extracted.items.into_values() {
                combined.insert(item);
            }
        }
        let rendered = combined.render_tsv();
        if let Some(out_path) = &opts.out_report {
            validate_out_path(out_path)?;
            if let Some(parent) = out_path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create_dir_all `{}` failed: {e}", parent.display()))?;
            }
            std::fs::write(out_path, &rendered)
                .map_err(|e| format!("write `{}` failed: {e}", out_path.display()))?;
        } else {
            let _ = write!(out, "{rendered}");
        }
        return Ok(0);
    }
    let started = Instant::now();
    let v = run_audit(&opts);
    if let Some(p) = &opts.log {
        let mut lines = Vec::new();
        let stack_path = opts
            .stack_lock
            .clone()
            .unwrap_or_else(|| opts.repo_root.join(STACK_LOCK));
        let in_hash =
            std::fs::read(&stack_path).map_or_else(|_| b3::digest(b"missing"), |b| b3::digest(&b));
        for proj in &v.projects {
            let obs_json = proj
                .observed
                .as_ref()
                .map_or_else(|| "null".to_owned(), |o| jstr(&o.commit_rev));
            let beads_json = format!(
                "[{}]",
                proj.created_beads
                    .iter()
                    .map(|b| jstr(&b.bead_id))
                    .collect::<Vec<_>>()
                    .join(",")
            );
            let proj_ok = proj.fetch_failure.is_none() && v.is_ok();
            lines.push(
                RunLine::check(
                    "BD-605.07",
                    format!("upstream-audit/e2e/{}", proj.project),
                    started,
                )
                .input("franken-stack.lock", in_hash.clone())
                .outcome(if proj_ok { "PASS" } else { "FAIL" })
                .extra("pinned_rev", jstr(&proj.pinned_rev))
                .extra("observed_rev", obs_json)
                .extra("v0_added", proj.v0_diff.added.len().to_string())
                .extra("v0_removed", proj.v0_diff.removed.len().to_string())
                .extra("v0_changed", proj.v0_diff.changed.len().to_string())
                .extra("created_beads", beads_json)
                .render()?,
            );
        }
        lines.push(
            RunLine::check("BD-605.07", "upstream-audit", started)
                .input("franken-stack.lock", in_hash)
                .outcome(if v.is_ok() { "PASS" } else { "FAIL" })
                .render()?,
        );
        crate::check_substrate::write_lines(p, &lines)?;
    }
    Ok(crate::emit(
        v.is_ok(),
        &render(&v),
        &render_json(&v),
        opts.json,
        out,
        err,
    ))
}

#[cfg(test)]
mod cli_extract_and_default_baseline_tests {
    use super::*;

    #[test]
    fn extract_rustdoc_cli_emits_tsv_and_rejects_conflicting_flags() {
        let dir = std::env::temp_dir().join(format!(
            "fchem_xtask_extract_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(&dir).expect("mkdir");
        let doc = dir.join("fs_demo.json");
        std::fs::write(
            &doc,
            r#"{"index":{"1":{"name":"alpha","visibility":"public","inner":{"function":{"sig":"a"}}}},"paths":{"1":{"path":["fs_demo","alpha"]}}}"#,
        )
        .expect("write doc");

        let mut out = Vec::new();
        let mut err = Vec::new();
        let rc = run_cli(
            &[
                "--extract-rustdoc".into(),
                format!("fs-demo={}", doc.display()),
            ],
            &mut out,
            &mut err,
        )
        .expect("extract succeeds");
        assert_eq!(rc, 0);
        let tsv = String::from_utf8(out).expect("utf8");
        assert!(tsv.contains("fs-demo\tfs_demo::alpha\tfunction\tb3:"));

        // Conflicting --fetch-all with --extract-rustdoc must error.
        let mut out2 = Vec::new();
        let mut err2 = Vec::new();
        let e = run_cli(
            &[
                "--extract-rustdoc".into(),
                format!("fs-demo={}", doc.display()),
                "--fetch-all".into(),
            ],
            &mut out2,
            &mut err2,
        )
        .expect_err("conflicting flags must error");
        assert!(e.contains("cannot be combined"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_v0_baseline_is_autoloaded_and_malformed_file_surfaces_error() {
        let dir = std::env::temp_dir().join(format!(
            "fchem_xtask_default_base_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        std::fs::create_dir_all(dir.join("docs/delivery")).expect("mkdir");
        let lock_text = "\
schema_version = 1
taken_on = \"2026-12-04\"
toolchain = \"nightly-2026-08-31\"

[[foundation]]
id = \"FD-01\"
name = \"frankensim\"
crates = [\"fs-qty\"]
posture = \"consume\"
tier = \"A\"
workspaces = [\"main\"]
source = \"git+https://github.com/Dicklesworthstone/frankensim\"
rev = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"
confined_to = [\"fchem-elements\"]

[production_gate]
required_singletons = [\"asupersync\"]
at_most_one_per_name = [\"fs-*\"]
forbidden_packages = [\"tokio\"]
";
        std::fs::write(dir.join("franken-stack.lock"), lock_text).expect("write lock");
        // Valid default baseline auto-loads cleanly.
        std::fs::write(
            dir.join(DEFAULT_V0_BASELINE),
            "fs-qty\tfs_qty::Qty\tstruct\tb3:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n",
        )
        .expect("write good baseline");
        let opts = AuditOpts {
            repo_root: dir.clone(),
            ..AuditOpts::default()
        };
        let ok_verdict = run_audit(&opts);
        assert!(
            ok_verdict.is_ok(),
            "valid default baseline should auto-load cleanly, got {:?}",
            ok_verdict.errors
        );

        // Malformed default baseline surfaces an error instead of silently skipping.
        std::fs::write(dir.join(DEFAULT_V0_BASELINE), "malformed-row-without-tabs\n")
            .expect("write bad baseline");
        let verdict = run_audit(&opts);
        assert!(
            !verdict.is_ok() && verdict.errors.iter().any(|e| e.contains("4 tab-separated columns")),
            "expected malformed default baseline error, got {:?}",
            verdict.errors
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
