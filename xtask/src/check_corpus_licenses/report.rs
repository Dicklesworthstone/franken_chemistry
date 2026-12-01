//! The run report: per-slot status, typed findings, notes on arms that could not run, text and JSON summaries, and
//! §56.0 JSON lines (BD-054.01; `docs/delivery/LOG_SCHEMA.md`).
//!
//! A slot passes only when it is live and has no finding; a not-live hook never passes and never fails the run. Log
//! lines go through [`crate::journey::run_log::RunLine`], which validates each line with `check-log`'s own reader.
//! `refusal` is null on every line: §29.6 names no refusal code for these checks, so the rule id (and the kill, where
//! one fires) is carried in the line's payload instead.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use super::corpus::Corpus;
use super::{CheckId, CheckRun, Finding};
use crate::journey::b3;
use crate::journey::run_log::RunLine;
use crate::json::format_json_string as jstr;

/// A slot's status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotStatus {
    Live,
    /// A hook with no logic yet; `owner` makes it live.
    NotLive {
        owner: &'static str,
    },
}

impl SlotStatus {
    #[must_use]
    pub const fn is_live(self) -> bool {
        matches!(self, Self::Live)
    }
}

/// One check's line in the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlotResult {
    pub check: CheckId,
    pub status: SlotStatus,
    pub cases: usize,
    pub findings: usize,
}

impl SlotResult {
    /// `PASS`, `FAIL` or `NOT LIVE (<owner>)`.
    #[must_use]
    pub fn verdict(&self) -> String {
        match self.status {
            SlotStatus::NotLive { owner } => format!("NOT LIVE ({owner})"),
            SlotStatus::Live if self.findings == 0 => "PASS".to_owned(),
            SlotStatus::Live => "FAIL".to_owned(),
        }
    }
}

/// The whole run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Every [`CheckId::ALL`] entry, in order.
    pub slots: Vec<SlotResult>,
    /// Sorted.
    pub findings: Vec<Finding>,
    pub notes: Vec<String>,
    pub corpus_digest: [u8; 32],
    /// Named input digests of the run (`licence_map`, `source_register`, `corpus`, `tracked`).
    pub inputs: Vec<(String, [u8; 32])>,
}

impl Report {
    /// Assemble from per-check runs.
    #[must_use]
    pub fn assemble(corpus: &Corpus, runs: Vec<(CheckId, SlotStatus, CheckRun)>) -> Self {
        let mut findings = Vec::new();
        let mut notes = Vec::new();
        let mut slots = Vec::new();
        for (check, status, run) in runs {
            slots.push(SlotResult {
                check,
                status,
                cases: run.cases,
                findings: 0,
            });
            notes.extend(run.notes);
            findings.extend(run.findings);
        }
        findings.sort();
        findings.dedup();
        for s in &mut slots {
            s.findings = findings.iter().filter(|f| f.check == s.check).count();
        }
        let mut inputs = vec![("corpus".to_owned(), corpus.digest)];
        if let Some(d) = corpus.licence_map.digest() {
            inputs.push(("licence_map".to_owned(), d));
        }
        if let Some(d) = corpus.register.digest() {
            inputs.push(("source_register".to_owned(), d));
        }
        if let Some(t) = &corpus.tracked {
            let listing: Vec<&str> = t.iter().map(|f| f.path.as_str()).collect();
            inputs.push((
                "tracked".to_owned(),
                b3::hash(listing.join("\0").as_bytes()),
            ));
        }
        Self {
            slots,
            findings,
            notes,
            corpus_digest: corpus.digest,
            inputs,
        }
    }

    /// No finding of any live check.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.findings.is_empty()
    }

    #[must_use]
    pub fn slot(&self, check: CheckId) -> Option<&SlotResult> {
        self.slots.iter().find(|s| s.check == check)
    }

    /// Live and without a finding. A not-live hook is never passed.
    #[must_use]
    pub fn passed(&self, check: CheckId) -> bool {
        self.slot(check)
            .is_some_and(|s| s.status.is_live() && s.findings == 0)
    }

    /// Findings of `check`.
    pub fn of(&self, check: CheckId) -> impl Iterator<Item = &Finding> {
        self.findings.iter().filter(move |f| f.check == check)
    }

    /// Exit code: `1` on any finding, else `0`.
    #[must_use]
    pub fn exit_code(&self) -> i32 {
        i32::from(!self.is_ok())
    }

    /// Order-free verdicts for the metamorphic properties: each check's verdict and its sorted finding codes and
    /// subjects (details excluded: a parse error may name a line number that row order moves).
    #[must_use]
    pub fn verdicts(&self) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for s in &self.slots {
            let mut codes: Vec<String> = self
                .of(s.check)
                .map(|f| format!("{}@{}", f.rule, f.subject))
                .collect();
            codes.sort();
            out.insert(
                s.check.label().to_owned(),
                format!("{} [{}]", s.verdict(), codes.join("; ")),
            );
        }
        out
    }

    /// The human summary.
    #[must_use]
    pub fn render_text(&self) -> String {
        let live_ok = self.is_ok();
        let mut t = format!(
            "{} check-corpus-licenses (G-DATA-06): live checks {}, findings={}, not live: {}\n",
            if live_ok { "PASS" } else { "FAIL" },
            if live_ok { "pass" } else { "fail" },
            self.findings.len(),
            self.slots
                .iter()
                .filter(|s| !s.status.is_live())
                .map(|s| format!("({})", s.check.label()))
                .collect::<Vec<_>>()
                .join(", ")
        );
        for s in &self.slots {
            let _ = writeln!(
                t,
                "  [{:>12}] {:<17} cases={:<5} findings={:<4} {}",
                s.check.label(),
                s.verdict(),
                s.cases,
                s.findings,
                s.check.title()
            );
        }
        for f in &self.findings {
            let _ = writeln!(
                t,
                "  FAIL {} {}: expected {}; observed {}{}{}",
                f.code(),
                f.subject,
                f.expected,
                f.observed,
                f.kill()
                    .map_or_else(String::new, |k| format!(" [{}: {}]", k.id(), k.response())),
                f.input
                    .map_or_else(String::new, |d| format!(" inputs b3:{}", b3::hex(&d)))
            );
        }
        for n in &self.notes {
            let _ = writeln!(t, "  note: {n}");
        }
        t
    }

    /// One JSON object (the `--json` output).
    #[must_use]
    pub fn render_json(&self) -> String {
        let slots: Vec<String> = self
            .slots
            .iter()
            .map(|s| {
                format!(
                    "{{\"check\":{},\"verdict\":{},\"cases\":{},\"findings\":{}}}",
                    jstr(s.check.label()),
                    jstr(&s.verdict()),
                    s.cases,
                    s.findings
                )
            })
            .collect();
        let findings: Vec<String> = self.findings.iter().map(finding_json).collect();
        let notes: Vec<String> = self.notes.iter().map(|n| jstr(n)).collect();
        format!(
            "{{\"gate\":\"G-DATA-06\",\"ok\":{},\"corpus\":\"b3:{}\",\"slots\":[{}],\"findings\":[{}],\"notes\":[{}]}}",
            self.is_ok(),
            b3::hex(&self.corpus_digest),
            slots.join(","),
            findings.join(","),
            notes.join(",")
        )
    }

    /// §56.0 JSON lines: one per finding, one per check per run, and one run line (bead BD-054.01).
    pub fn log_lines(&self, started: Instant) -> Result<Vec<String>, String> {
        let mut lines = Vec::new();
        let corpus = super::b3s(&self.corpus_digest);
        for f in &self.findings {
            let input = f.input.unwrap_or_else(|| b3::hash(f.subject.as_bytes()));
            let mut line = RunLine::check(f.check.bead(), f.check.stage(), started)
                .outcome("FAIL")
                .input("case", super::b3s(&input))
                .input("corpus", corpus.clone())
                .extra("rule", jstr(&f.code()))
                .extra("subject", jstr(&f.subject))
                .extra("expected", jstr(&f.expected))
                .extra("observed", jstr(&f.observed));
            if let Some(k) = f.kill() {
                line = line
                    .extra("kill", jstr(k.id()))
                    .extra("kill_response", jstr(k.response()));
            }
            lines.push(line.render()?);
        }
        for s in &self.slots {
            let outcome = match s.status {
                SlotStatus::NotLive { .. } => "PENDING",
                SlotStatus::Live if s.findings == 0 => "PASS",
                SlotStatus::Live => "FAIL",
            };
            let mut line = RunLine::check(s.check.bead(), s.check.stage(), started)
                .outcome(outcome)
                .input("corpus", corpus.clone())
                .extra("cases", s.cases.to_string())
                .extra("findings", s.findings.to_string())
                .extra("verdict", jstr(&s.verdict()));
            if let SlotStatus::NotLive { owner } = s.status {
                line = line
                    .extra("status", jstr("not-live"))
                    .extra("owner", jstr(owner));
            }
            lines.push(line.render()?);
        }
        let mut run = RunLine::check("BD-054.01", "check-corpus-licenses/run", started)
            .outcome(if self.is_ok() { "PASS" } else { "FAIL" })
            .extra("findings", self.findings.len().to_string())
            .extra(
                "notes",
                format!(
                    "[{}]",
                    self.notes
                        .iter()
                        .map(|n| jstr(n))
                        .collect::<Vec<_>>()
                        .join(",")
                ),
            );
        for (name, d) in &self.inputs {
            run = run.input(name, super::b3s(d));
        }
        lines.push(run.render()?);
        Ok(lines)
    }
}

fn finding_json(f: &Finding) -> String {
    format!(
        "{{\"check\":{},\"rule\":{},\"subject\":{},\"expected\":{},\"observed\":{},\"kill\":{},\"input\":{}}}",
        jstr(f.check.label()),
        jstr(&f.code()),
        jstr(&f.subject),
        jstr(&f.expected),
        jstr(&f.observed),
        f.kill().map_or_else(|| "null".to_owned(), |k| jstr(k.id())),
        f.input
            .map_or_else(|| "null".to_owned(), |d| jstr(&super::b3s(&d)))
    )
}
