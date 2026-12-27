//! `cargo xtask check-maturity`: the capability-maturity level lint and the ADR-014/ADR-017 notation lint (BD-024.01–.03;
//! plan §6.6, §47.5 `check-maturity`, §0.1 rule 3, §52.2 RISK-13, §54.14; DR-X2-10).
//!
//! - **Level** ([`level`], BD-024.01/.02): `registries/capability-maturity.json` is validated against its schema
//!   (`registries/capability-maturity.schema.json`, itself checked to name the fields and FrankenSim's five level
//!   names verbatim). A level string outside L1–L5 fails; "L3-RANK" and "L4-COUPON" fail under their own rule
//!   (rank skill is a claim attribute, §37.5). Malformed JSON fails with its parse position; nothing passes by default.
//!   The same rank terms fail in the root README (BD-074.05).
//! - **Notation** ([`notation`], BD-024.03): in the declared time fields of `registries/*.toml`,
//!   `registries/capability-maturity.json`, `data/journeys/**` and `docs/delivery/*.md`, an `M<n>` token standing for
//!   a time fails: M0–M6 are phases, never months. Prose outside time fields is never read.
//!
//! Exit 0 when nothing is found, 1 on any finding (an unreadable in-scope file is a finding, so the lint never passes
//! a file it could not read), 2 on a usage error. One §56.0 line per registry, schema document and scanned file goes
//! to `--log`. xtask mints no colour, grant or refusal code: a finding is a CI verdict.

pub mod level;
pub mod notation;

use std::fmt::{self, Write as _};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::journey::b3::digest;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

/// The schema child's bead.
pub const BEAD_SCHEMA: &str = "BD-024.01";
/// The level lint's bead.
pub const BEAD_LEVEL: &str = "BD-024.02";
/// The notation lint's bead.
pub const BEAD_NOTATION: &str = "BD-024.03";

/// What green does not prove, printed with every run.
pub const NOT_CHECKED: &str = "NOT checked: whether a capability's level is earned (evidence refs are recorded, not \
resolved: receipts need the ledger); maturity words in prose except the two rank terms in README.md; time fields outside \
the four scoped trees, prose outside time fields, or `.req` task files; that a time field without an M<n> token is \
written as \"month n\" or \"week n\".";

const CLI_USE: &str = "Usage: cargo xtask check-maturity [--root PATH] [--registry PATH] [--schema-doc PATH] \
[--rules level,notation] [--log PATH] [--json] [-h|--help]\n";

/// A finding's rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// The registry is not well-formed JSON (with the parse position) or cannot be read.
    Malformed,
    /// The registry breaks its schema (fields, types, duplicate ids).
    Schema,
    /// A level string outside L1–L5.
    Level,
    /// "L3-RANK" or "L4-COUPON": a claim attribute written as a level (DR-X2-10).
    RankLevel,
    /// A level name that is not FrankenSim's verbatim name.
    LevelName,
    /// The schema document does not match the validator.
    SchemaDoc,
    /// An M-phase standing for a time in a time field.
    MPhaseAsTime,
    /// An M-phase beside a month it does not contain, or an M<n> that is no phase.
    PhaseMonthMismatch,
    /// An in-scope file the notation lint cannot read.
    Unreadable,
}

impl Rule {
    /// The stable code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Rule::Malformed => "maturity/malformed",
            Rule::Schema => "maturity/schema",
            Rule::Level => "maturity/level",
            Rule::RankLevel => "maturity/rank-level",
            Rule::LevelName => "maturity/level-name",
            Rule::SchemaDoc => "maturity/schema-doc",
            Rule::MPhaseAsTime => "notation/m-phase-as-time",
            Rule::PhaseMonthMismatch => "notation/phase-month-mismatch",
            Rule::Unreadable => "notation/unreadable",
        }
    }
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The rule.
    pub rule: Rule,
    /// The file, relative to the root.
    pub file: String,
    /// The 1-based line, 0 when not tied to a line.
    pub line: usize,
    /// What it is about (a capability, a field).
    pub subject: String,
    /// Why.
    pub detail: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(
                f,
                "[{}] {}: {}: {}",
                self.rule.code(),
                self.file,
                self.subject,
                self.detail
            )
        } else {
            write!(
                f,
                "[{}] {}:{}: {}: {}",
                self.rule.code(),
                self.file,
                self.line,
                self.subject,
                self.detail
            )
        }
    }
}

/// Which lints run and where the registry lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The level lint (registry, schema document and the root README).
    pub level: bool,
    /// The notation lint.
    pub notation: bool,
    /// The registry.
    pub registry: PathBuf,
    /// The schema document.
    pub schema_doc: PathBuf,
}

impl Options {
    /// Both lints over `root`'s registry and schema document.
    #[must_use]
    pub fn all(root: &Path) -> Options {
        Options {
            level: true,
            notation: true,
            registry: root.join(level::REGISTRY_PATH),
            schema_doc: root.join(level::SCHEMA_DOC_PATH),
        }
    }
}

/// A run's result.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// Every finding, sorted.
    pub findings: Vec<Finding>,
    /// §56.0 lines.
    pub lines: Vec<String>,
    /// The human summary.
    pub text: String,
    /// The files the notation lint scanned (relative).
    pub scanned: Vec<String>,
    /// Files under the scoped trees it did not scan, with why.
    pub skipped: Vec<(String, String)>,
}

impl Report {
    /// True when nothing was found.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    /// The findings of one rule.
    #[must_use]
    pub fn of(&self, rule: Rule) -> Vec<&Finding> {
        self.findings.iter().filter(|f| f.rule == rule).collect()
    }
}

fn outcome(ok: bool) -> &'static str {
    if ok { "PASS" } else { "FAIL" }
}

fn json_list(items: impl IntoIterator<Item = String>) -> String {
    format!(
        "[{}]",
        items
            .into_iter()
            .map(|s| jstr(&s))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn rel_of(root: &Path, p: &Path) -> String {
    p.strip_prefix(root)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn run_level(root: &Path, opts: &Options, r: &mut Report) -> Result<(), String> {
    let started = Instant::now();
    let rel = rel_of(root, &opts.registry);
    let (findings, entries, d) = match std::fs::read_to_string(&opts.registry) {
        Ok(text) => {
            let (f, n) = level::check_registry(&rel, &text);
            (f, n, digest(text.as_bytes()))
        }
        Err(e) => (
            vec![Finding {
                rule: Rule::Malformed,
                file: rel.clone(),
                line: 0,
                subject: "registry".to_owned(),
                detail: format!(
                    "cannot be read ({e}); the level lint never passes an unread registry"
                ),
            }],
            0,
            digest(b""),
        ),
    };
    r.lines.push(
        RunLine::check(BEAD_LEVEL, "check-maturity/level/registry", started)
            .input(&rel, d)
            .outcome(outcome(findings.is_empty()))
            .extra("capabilities", entries.to_string())
            .extra(
                "findings",
                json_list(findings.iter().map(ToString::to_string)),
            )
            .render()?,
    );
    let _ = writeln!(
        r.text,
        "{} level {rel}: {entries} capability entr{}, {} finding(s)",
        outcome(findings.is_empty()),
        if entries == 1 { "y" } else { "ies" },
        findings.len()
    );
    r.findings.extend(findings);
    let started = Instant::now();
    let srel = rel_of(root, &opts.schema_doc);
    let (findings, d) = match std::fs::read_to_string(&opts.schema_doc) {
        Ok(text) => (
            level::check_schema_doc(&srel, &text),
            digest(text.as_bytes()),
        ),
        Err(e) => (
            vec![Finding {
                rule: Rule::SchemaDoc,
                file: srel.clone(),
                line: 0,
                subject: "schema document".to_owned(),
                detail: format!("cannot be read ({e})"),
            }],
            digest(b""),
        ),
    };
    r.lines.push(
        RunLine::check(BEAD_SCHEMA, "capability-maturity/schema", started)
            .input(&srel, d)
            .outcome(outcome(findings.is_empty()))
            .extra(
                "levels",
                json_list(level::LEVELS.iter().map(|(l, n)| format!("{l} {n}"))),
            )
            .extra("level_source", jstr(level::LEVEL_SOURCE))
            .extra(
                "findings",
                json_list(findings.iter().map(ToString::to_string)),
            )
            .render()?,
    );
    let _ = writeln!(
        r.text,
        "{} schema {srel}: {} finding(s)",
        outcome(findings.is_empty()),
        findings.len()
    );
    r.findings.extend(findings);
    Ok(())
}

fn run_readme(root: &Path, r: &mut Report) -> Result<(), String> {
    const FILE: &str = "README.md";
    let started = Instant::now();
    let (findings, hash) = match std::fs::read_to_string(root.join(FILE)) {
        Ok(text) => (level::check_readme(FILE, &text), digest(text.as_bytes())),
        Err(error) => (
            vec![Finding {
                rule: Rule::Malformed,
                file: FILE.to_owned(),
                line: 0,
                subject: "README".to_owned(),
                detail: format!("cannot read maturity vocabulary ({error})"),
            }],
            digest(b""),
        ),
    };
    let status = outcome(findings.is_empty());
    r.lines.push(
        RunLine::delivery("BD-074.05", "delivery/readme", started)
            .input(FILE, hash)
            .outcome(status)
            .extra(
                "findings",
                json_list(findings.iter().map(ToString::to_string)),
            )
            .render()?,
    );
    let _ = writeln!(
        r.text,
        "{status} level {FILE}: {} finding(s)",
        findings.len()
    );
    r.findings.extend(findings);
    Ok(())
}

fn run_notation(root: &Path, r: &mut Report) -> Result<(), String> {
    let started = Instant::now();
    let (files, skipped) = notation::scope(root)?;
    for rel in &files {
        let started = Instant::now();
        let path = root.join(rel);
        let (scan, d) = match std::fs::read_to_string(&path) {
            Ok(text) => (notation::scan_file(rel, &text), digest(text.as_bytes())),
            Err(e) => (Err(format!("cannot be read: {e}")), digest(b"")),
        };
        let (fields, findings) = match scan {
            Ok(s) => (s.time_fields, s.findings),
            Err(why) => (
                0,
                vec![Finding {
                    rule: Rule::Unreadable,
                    file: rel.clone(),
                    line: 0,
                    subject: "file".to_owned(),
                    detail: format!(
                        "{why}; the notation lint never passes a file it cannot read (fix the file or the reader)"
                    ),
                }],
            ),
        };
        r.lines.push(
            RunLine::check(
                BEAD_NOTATION,
                format!("check-maturity/notation/{rel}"),
                started,
            )
            .input(rel, d)
            .outcome(outcome(findings.is_empty()))
            .extra("time_fields", fields.to_string())
            .extra("hits", json_list(findings.iter().map(ToString::to_string)))
            .render()?,
        );
        if !findings.is_empty() {
            let _ = writeln!(r.text, "FAIL notation {rel}: {} finding(s)", findings.len());
        }
        r.findings.extend(findings);
    }
    let bad = r
        .findings
        .iter()
        .filter(|f| f.rule.code().starts_with("notation/"))
        .count();
    let mut scope_line = RunLine::check(BEAD_NOTATION, "check-maturity/notation/scope", started);
    for scope in notation::SCOPE_DIRS {
        scope_line = scope_line.input(
            scope,
            digest(
                files
                    .iter()
                    .filter(|f| f.starts_with(scope))
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n")
                    .as_bytes(),
            ),
        );
    }
    r.lines.push(
        scope_line
            .outcome(outcome(bad == 0))
            .extra("files_scanned", files.len().to_string())
            .extra(
                "not_scanned",
                json_list(skipped.iter().map(|(f, why)| format!("{f}: {why}"))),
            )
            .render()?,
    );
    let _ = writeln!(
        r.text,
        "{} notation: {} file(s) scanned, {} not scanned (format has no keyed time fields), {bad} finding(s)",
        outcome(bad == 0),
        files.len(),
        skipped.len()
    );
    r.scanned = files;
    r.skipped = skipped;
    Ok(())
}

/// Run the selected lints over the repository at `root`.
///
/// # Errors
/// No scoped directory under `root`, or a log line the `check-log` reader refuses.
pub fn run(root: &Path, opts: &Options) -> Result<Report, String> {
    let mut r = Report::default();
    if opts.level {
        run_level(root, opts, &mut r)?;
        run_readme(root, &mut r)?;
    }
    if opts.notation {
        run_notation(root, &mut r)?;
    }
    r.findings.sort();
    r.findings.dedup();
    for f in &r.findings {
        let _ = writeln!(r.text, "  {f}");
    }
    let _ = writeln!(r.text, "{NOT_CHECKED}");
    Ok(r)
}

/// `cargo xtask check-maturity`.
///
/// # Errors
/// A usage error, or no scoped directory under the root.
pub fn run_cli(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    let (mut root, mut registry, mut schema_doc, mut rules, mut log) =
        (None, None, None, None, None);
    let (mut json, mut i) = (false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                let _ = write!(out, "{CLI_USE}");
                return Ok(0);
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--root" => root = crate::next_path(args, &mut i, "--root")?,
            "--registry" => registry = crate::next_path(args, &mut i, "--registry")?,
            "--schema-doc" => schema_doc = crate::next_path(args, &mut i, "--schema-doc")?,
            "--rules" => rules = Some(crate::next_arg(args, &mut i, "--rules")?.to_owned()),
            "--log" => log = crate::next_path(args, &mut i, "--log")?,
            f => {
                return Err(format!(
                    "unknown option `{f}` for `check-maturity`\n\n{CLI_USE}"
                ));
            }
        }
    }
    let root = match root {
        Some(r) => r,
        None => std::env::current_dir().map_err(|e| format!("current directory: {e}"))?,
    };
    let mut opts = Options::all(&root);
    if let Some(list) = rules {
        opts.level = false;
        opts.notation = false;
        for r in list.split(',') {
            match r.trim() {
                "level" => opts.level = true,
                "notation" => opts.notation = true,
                other => {
                    return Err(format!(
                        "unknown rule `{other}` (level, notation)\n\n{CLI_USE}"
                    ));
                }
            }
        }
    }
    if let Some(p) = registry {
        opts.registry = p;
    }
    if let Some(p) = schema_doc {
        opts.schema_doc = p;
    }
    let report = run(&root, &opts)?;
    if let Some(p) = log {
        if let Some(par) = p.parent()
            && !par.as_os_str().is_empty()
        {
            std::fs::create_dir_all(par).map_err(|e| format!("mkdir `{}`: {e}", par.display()))?;
        }
        let body: String = report.lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(&p, body).map_err(|e| format!("write `{}`: {e}", p.display()))?;
    }
    let ok = report.is_ok();
    let json_line = format!(
        "{{\"ok\":{ok},\"scanned\":{},\"findings\":{},\"lines\":[{}]}}",
        report.scanned.len(),
        json_list(report.findings.iter().map(ToString::to_string)),
        report.lines.join(",")
    );
    Ok(crate::emit(ok, &report.text, &json_line, json, out, err))
}
