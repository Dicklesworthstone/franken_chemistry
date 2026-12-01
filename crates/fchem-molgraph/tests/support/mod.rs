//! Shared test support for fchem-molgraph: a seeded RNG, the seeded graph generator
//! (BD-036.09), the exhaustive-permutation oracle (BD-036.12), the planted defects and
//! §56.0 JSON-lines logging. Field names are provisional until BD-018 fixes the schema;
//! this emitter is not a schema validator.
#![allow(dead_code)]

pub mod generator;
pub mod oracle;
pub mod planted;

use fchem_molgraph::{BondOrder, MolGraph, Vertex};
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// SplitMix64: small, seedable, std-only. A failing case prints its seed so it replays.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `0..bound` (bound > 0).
    pub fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }

    pub fn chance(&mut self, numerator: u64, denominator: u64) -> bool {
        self.next_u64() % denominator < numerator
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            let other = self.below(index + 1);
            items.swap(index, other);
        }
    }

    /// A uniformly random permutation of `0..n` (`perm[old] = new`).
    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut perm: Vec<usize> = (0..n).collect();
        self.shuffle(&mut perm);
        perm
    }
}

/// The master seed: `FCHEM_TEST_SEED` if set (to replay), else the given fixed default.
pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

pub fn json_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// BLAKE3 hex of a fixture's text (the `inputs` digest of a log line).
pub fn digest(text: &str) -> String {
    fs_blake3::hash_bytes(text.as_bytes()).to_hex()
}

/// A compact, stable rendering of a graph for failure messages and input digests.
pub fn describe(graph: &MolGraph) -> String {
    let mut out = String::new();
    for (index, vertex) in graph.vertices().iter().enumerate() {
        match vertex {
            Vertex::AttachmentSite => {
                let _ = write!(out, "{index}:*;");
            }
            Vertex::Atom(atom) => {
                let _ = write!(
                    out,
                    "{index}:{}{}q{}h{};",
                    atom.isotope().map(|i| i.to_string()).unwrap_or_default(),
                    atom.symbol(),
                    atom.charge,
                    atom.hydrogens
                );
            }
        }
    }
    out.push('|');
    for bond in graph.bonds() {
        let symbol = match bond.order {
            BondOrder::Single => "-",
            BondOrder::Double => "=",
            BondOrder::Triple => "#",
            BondOrder::Quadruple => "$",
            BondOrder::Aromatic => ":",
        };
        let _ = write!(out, "{}{symbol}{};", bond.a, bond.b);
    }
    out.push('|');
    let _ = write!(
        out,
        "{:?}{:?}{:?}",
        graph.tetrahedral_specs(),
        graph.double_bond_specs(),
        graph.indeterminacy()
    );
    out
}

/// A value in a log line's `inputs` object (docs/delivery/LOG_SCHEMA.md field 8).
#[derive(Clone, Debug)]
pub enum Input {
    /// A BLAKE3 digest, 64 lowercase hex digits; rendered `"b3:<hex>"`.
    Digest(String),
    /// A property-test seed; allowed only under the key `seed`.
    Seed(u64),
}

/// BLAKE3 of `text` as an input value.
pub fn input_digest(text: &str) -> Input {
    Input::Digest(digest(text))
}

/// The tested revision: `FCHEM_GIT_REV` (the test binary cannot run git under rch; the
/// runner exports it and forwards it with `RCH_ENV_ALLOWLIST`), else `unrecorded`, which
/// the §56.0 schema rejects on purpose.
pub fn git_rev() -> String {
    std::env::var("FCHEM_GIT_REV").unwrap_or_else(|_| "unrecorded".to_owned())
}

/// UTC seconds since the epoch as RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`), std only.
pub fn rfc3339_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil date from days since 1970-01-01 (proleptic Gregorian).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        rem / 60 % 60,
        rem % 60
    )
}

pub const JOURNEY_OUTCOMES: [&str; 5] =
    ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];
pub const CHECK_OUTCOMES: [&str; 4] = ["PASS", "PENDING", "FAIL", "Unavailable"];
const REFUSAL_AREAS: [&str; 11] = [
    "CLM", "ID", "DUR", "RUNG", "GYM", "PROT", "IO", "WK", "NUM", "SUB", "DATA",
];
/// RULE 1.1 budget declared on every line (LOG_SCHEMA field 14 caps).
const BUDGET: (u32, u32, u32) = (3600, 16384, 8);

/// One §56.0 log line (docs/delivery/LOG_SCHEMA.md). `extra` holds domain payload fields
/// as `(name, rendered JSON value)`; the schema permits extra fields.
pub struct LogLine<'a> {
    pub bead: &'a str,
    pub journey: Option<&'a str>,
    pub stage: String,
    pub inputs: Vec<(String, Input)>,
    pub extra: Vec<(String, String)>,
    pub outcome: &'a str,
    pub refusal: Option<&'a str>,
    pub git_rev: String,
    pub ts: u64,
    pub elapsed_ms: u128,
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl<'a> LogLine<'a> {
    /// A line stamped now, with `elapsed_ms` measured from `started`.
    #[allow(clippy::too_many_arguments)]
    pub fn now(
        bead: &'a str,
        journey: Option<&'a str>,
        stage: String,
        inputs: Vec<(String, Input)>,
        extra: Vec<(String, String)>,
        outcome: &'a str,
        refusal: Option<&'a str>,
        started: Instant,
    ) -> Self {
        Self {
            bead,
            journey,
            stage,
            inputs,
            extra,
            outcome,
            refusal,
            git_rev: git_rev(),
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            elapsed_ms: started.elapsed().as_millis(),
        }
    }

    /// Every way this line breaks the LOG_SCHEMA rules for the fields it carries (the
    /// fixed fields `crate`, `colour`, `grants`, `policy` and `budget` are conformant by
    /// construction). This restates the schema for the emitter; it is not
    /// `cargo xtask check-log`.
    pub fn violations(&self) -> Vec<String> {
        let mut out = Vec::new();
        let bead_ok = self.bead.strip_prefix("BD-").is_some_and(|rest| {
            let mut parts = rest.split('.');
            let first = parts.next().unwrap_or("");
            let second = parts.next();
            !first.is_empty()
                && first.bytes().all(|b| b.is_ascii_digit())
                && second.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                && parts.next().is_none()
        });
        if !bead_ok {
            out.push(format!(
                "bead {:?} is not BD-<digits>[.<digits>]",
                self.bead
            ));
        }
        if self.journey.is_some_and(str::is_empty) {
            out.push("journey is an empty string".to_owned());
        }
        if self.stage.is_empty() {
            out.push("stage is empty".to_owned());
        }
        if !is_lower_hex(&self.git_rev, 40) {
            out.push(format!(
                "git_rev {:?} is not 40 lowercase hex digits",
                self.git_rev
            ));
        }
        if self.inputs.is_empty() {
            out.push("inputs is empty".to_owned());
        }
        for (name, value) in &self.inputs {
            match value {
                Input::Digest(hex) if !is_lower_hex(hex, 64) => {
                    out.push(format!("input {name} is not a 64-hex BLAKE3 digest"));
                }
                Input::Seed(_) if name != "seed" => {
                    out.push(format!("input {name} holds a seed; only the key seed may"));
                }
                _ => {}
            }
        }
        let vocabulary: &[&str] = if self.journey.is_some() {
            &JOURNEY_OUTCOMES
        } else {
            &CHECK_OUTCOMES
        };
        if !vocabulary.contains(&self.outcome) {
            out.push(format!(
                "outcome {:?} is outside {vocabulary:?} for a {} line",
                self.outcome,
                if self.journey.is_some() {
                    "journey"
                } else {
                    "non-journey"
                }
            ));
        }
        if let Some(code) = self.refusal {
            let area_ok = code
                .strip_prefix("FCHEM-")
                .and_then(|rest| rest.split_once('-'))
                .is_some_and(|(area, tail)| REFUSAL_AREAS.contains(&area) && !tail.is_empty());
            if !area_ok {
                out.push(format!("refusal {code:?} is not FCHEM-<AREA>-<CODE>"));
            }
        }
        if self.outcome == "Refused" && self.refusal.is_none() {
            out.push("outcome Refused needs a refusal code".to_owned());
        }
        if matches!(self.outcome, "Evaluated" | "Absent") && self.refusal.is_some() {
            out.push(format!("outcome {} must carry refusal null", self.outcome));
        }
        for (name, _) in &self.extra {
            const REQUIRED: [&str; 15] = [
                "ts",
                "run",
                "bead",
                "journey",
                "stage",
                "crate",
                "git_rev",
                "inputs",
                "outcome",
                "refusal",
                "colour",
                "grants",
                "policy",
                "budget",
                "elapsed_ms",
            ];
            if REQUIRED.contains(&name.as_str()) {
                out.push(format!("extra field {name} shadows a required field"));
            }
        }
        out
    }

    pub fn render(&self) -> String {
        let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| "local".to_owned());
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(name, value)| match value {
                Input::Digest(hex) => {
                    format!("{}:{}", json_str(name), json_str(&format!("b3:{hex}")))
                }
                Input::Seed(seed) => format!("{}:{seed}", json_str(name)),
            })
            .collect();
        let extra: String = self
            .extra
            .iter()
            .map(|(name, value)| format!(",{}:{value}", json_str(name)))
            .collect();
        format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-molgraph\",\"git_rev\":{},\"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":{},\"rss_mib\":{},\"cores\":{}}},\"elapsed_ms\":{}{extra}}}",
            json_str(&rfc3339_utc(self.ts)),
            json_str(&run),
            json_str(self.bead),
            self.journey.map_or("null".to_owned(), json_str),
            json_str(&self.stage),
            json_str(&self.git_rev),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.map_or("null".to_owned(), json_str),
            BUDGET.0,
            BUDGET.1,
            BUDGET.2,
            self.elapsed_ms,
        )
    }
}

/// Collects log lines for one test and writes them at the end.
pub struct Log {
    file: String,
    bead: &'static str,
    journey: Option<&'static str>,
    lines: Vec<String>,
}

impl Log {
    pub fn new(file: &str, bead: &'static str) -> Self {
        Self {
            file: file.to_string(),
            bead,
            journey: None,
            lines: Vec::new(),
        }
    }

    pub fn journey(mut self, journey: &'static str) -> Self {
        self.journey = Some(journey);
        self
    }

    /// Record one line. Every LOG_SCHEMA rule except `git_rev` (which needs the runner's
    /// `FCHEM_GIT_REV`) is asserted here, so a non-conformant line fails its test.
    pub fn record(
        &mut self,
        stage: &str,
        inputs: Vec<(String, Input)>,
        extra: Vec<(String, String)>,
        outcome: &'static str,
        refusal: Option<&str>,
        started: Instant,
    ) {
        let line = LogLine::now(
            self.bead,
            self.journey,
            stage.to_string(),
            inputs,
            extra,
            outcome,
            refusal,
            started,
        );
        let problems: Vec<String> = line
            .violations()
            .into_iter()
            .filter(|v| !v.starts_with("git_rev "))
            .collect();
        assert!(
            problems.is_empty(),
            "§56.0 log line for {stage} breaks docs/delivery/LOG_SCHEMA.md: {problems:?}"
        );
        self.lines.push(line.render());
    }

    /// Record a non-journey fixture whose input is a text digest (PASS or FAIL).
    pub fn fixture(
        &mut self,
        stage: &str,
        text: &str,
        pass: bool,
        refusal: Option<&str>,
        started: Instant,
    ) {
        let outcome = if pass { "PASS" } else { "FAIL" };
        let inputs = vec![("fixture".to_owned(), input_digest(text))];
        self.record(stage, inputs, Vec::new(), outcome, refusal, started);
    }

    /// Record a seeded property run (PASS or FAIL); the case count is a payload field.
    pub fn property(&mut self, stage: &str, seed: u64, cases: usize, pass: bool, started: Instant) {
        let outcome = if pass { "PASS" } else { "FAIL" };
        let inputs = vec![
            ("seed".to_owned(), Input::Seed(seed)),
            (
                "record".to_owned(),
                input_digest(&format!("seed={seed};cases={cases}")),
            ),
        ];
        let extra = vec![("cases".to_owned(), cases.to_string())];
        self.record(stage, inputs, extra, outcome, None, started);
    }

    /// Print every line and write them to `<CARGO_TARGET_TMPDIR>/<file>`; returns the
    /// log's BLAKE3 hex digest.
    pub fn emit(self) -> String {
        let mut text = String::new();
        for line in &self.lines {
            println!("{line}");
            text.push_str(line);
            text.push('\n');
        }
        let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(&self.file);
        let mut handle = std::fs::File::create(&path).expect("create log file");
        handle.write_all(text.as_bytes()).expect("write log file");
        let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
        println!("log {} blake3 {digest}", path.display());
        digest
    }
}
