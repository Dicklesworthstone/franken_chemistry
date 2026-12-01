//! Shared integration-test support: a seeded generator, and §56.0 JSON-lines log lines that pass
//! `cargo xtask check-log` (docs/delivery/LOG_SCHEMA.md). Each line is checked against the schema rules before it is
//! printed, so a non-conformant line fails its test.
#![allow(dead_code)]

pub mod make;

use std::fmt::Write as _;
use std::io::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// SplitMix64. A failing case prints its seed so it replays exactly (`FCHEM_TEST_SEED`).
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

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next_u64() % bound
    }

    pub fn bytes32(&mut self) -> [u8; 32] {
        let mut out = [0u8; 32];
        for chunk in out.chunks_mut(8) {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        out
    }

    /// 1 to `max` bytes of `[a-z0-9_-]`, starting with a letter.
    pub fn ident(&mut self, max: u64) -> String {
        const ALPHA: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789_-";
        let len = 1 + self.below(max) as usize;
        (0..len)
            .map(|i| {
                let range = if i == 0 { 26 } else { ALPHA.len() as u64 };
                ALPHA[self.below(range) as usize] as char
            })
            .collect()
    }
}

pub fn master_seed(default: u64) -> u64 {
    std::env::var("FCHEM_TEST_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

pub fn case_seed(master: u64, index: u64) -> u64 {
    Rng::new(master ^ index.wrapping_mul(0xd134_2543_de82_ef95)).next_u64()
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

/// `b3:<hex64>` of `bytes`.
pub fn b3(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The sentinel written when no revision is supplied. `cargo xtask check-log` rejects it on purpose, so an unrecorded
/// run never passes as a cited one.
pub const UNRECORDED_REV: &str = "unrecorded";

/// The tested revision (IMPL_BRIEF "Log `git_rev`", one convention across crates): `FCHEM_GIT_REV` when it is 40
/// lowercase hex digits, else [`UNRECORDED_REV`]. Never calls `git` (rch workers have no `.git`) and never panics.
/// Runners export it: `FCHEM_GIT_REV=$(git rev-parse HEAD) RCH_ENV_ALLOWLIST=FCHEM_GIT_REV cargo test ...`.
pub fn git_rev() -> String {
    rev_or_sentinel(std::env::var("FCHEM_GIT_REV").ok().as_deref())
}

/// The convention on an explicit value, so it is testable without touching the process environment.
pub fn rev_or_sentinel(value: Option<&str>) -> String {
    match value {
        Some(rev) if is_lower_hex(rev, 40) => rev.to_owned(),
        _ => UNRECORDED_REV.to_owned(),
    }
}

/// UTC time as RFC 3339 with milliseconds, std only.
pub fn rfc3339_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after 1970");
    let secs = now.as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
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
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600,
        rem / 60 % 60,
        rem % 60,
        now.subsec_millis()
    )
}

const JOURNEY_OUTCOMES: [&str; 5] = ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];
const CHECK_OUTCOMES: [&str; 4] = ["PASS", "PENDING", "FAIL", "Unavailable"];

/// A declared per-run budget: `(wall_s, rss_mib, cores)`. RULE 1.1 caps for non-journey checks; journey lines use the
/// journey's `per_run_*` budget from its `journey.toml`.
pub type Budget = (u32, u32, u32);
pub const RULE_1_1: Budget = (3600, 16384, 8);

/// One §56.0 line. `inputs` are `(name, "b3:<hex64>")` pairs or `("seed", "seed:<u64>")`; `extra` holds domain fields
/// as `(name, rendered JSON)`.
pub struct LogLine {
    pub bead: &'static str,
    pub journey: Option<&'static str>,
    pub stage: String,
    pub inputs: Vec<(String, String)>,
    pub outcome: &'static str,
    pub refusal: Option<String>,
    pub budget: Budget,
    pub extra: Vec<(String, String)>,
    pub started: Instant,
}

impl LogLine {
    pub fn check(bead: &'static str, stage: impl Into<String>, started: Instant) -> Self {
        Self {
            bead,
            journey: None,
            stage: stage.into(),
            inputs: Vec::new(),
            outcome: "PASS",
            refusal: None,
            budget: RULE_1_1,
            extra: Vec::new(),
            started,
        }
    }

    pub fn input(mut self, name: &str, value: String) -> Self {
        self.inputs.push((name.to_owned(), value));
        self
    }

    pub fn extra(mut self, name: &str, json: String) -> Self {
        self.extra.push((name.to_owned(), json));
        self
    }

    /// Render, asserting the LOG_SCHEMA rules this line can break.
    pub fn render(&self) -> String {
        let git_rev = git_rev();
        let journey_line = self.journey.is_some();
        let vocabulary: &[&str] = if journey_line {
            &JOURNEY_OUTCOMES
        } else {
            &CHECK_OUTCOMES
        };
        assert!(
            vocabulary.contains(&self.outcome),
            "outcome {:?} outside {vocabulary:?}",
            self.outcome
        );
        match (&self.refusal, self.outcome) {
            (None, "Refused") => panic!("a Refused line needs its refusal code"),
            (Some(code), "Evaluated" | "Absent") => {
                panic!("an {} line carries refusal {code}", self.outcome)
            }
            (Some(code), _) => assert!(
                code.starts_with("FCHEM-ID-") || code.starts_with("FCHEM-PROT-"),
                "refusal {code} is not a canonical ID or PROT code"
            ),
            _ => {}
        }
        assert!(
            !self.inputs.is_empty(),
            "inputs must name what the case read"
        );
        for (name, value) in &self.inputs {
            let ok = value
                .strip_prefix("b3:")
                .is_some_and(|h| is_lower_hex(h, 64))
                || (name == "seed"
                    && value
                        .strip_prefix("seed:")
                        .is_some_and(|s| s.parse::<u64>().is_ok()));
            assert!(
                ok,
                "input {name} = {value:?} is neither b3:<hex64> nor a seed"
            );
        }
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(n, v)| format!("{}:{}", json_str(n), json_str(v)))
            .collect();
        let run = std::env::var("FCHEM_RUN_ID").unwrap_or_else(|_| {
            format!(
                "fchem-specimen-{}-{}",
                std::process::id(),
                self.started.elapsed().as_nanos()
            )
        });
        let elapsed = self.started.elapsed();
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-specimen\",\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\
             \"budget\":{{\"wall_s\":{},\"rss_mib\":{},\"cores\":{}}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(self.bead),
            self.journey.map_or("null".to_owned(), json_str),
            json_str(&self.stage),
            json_str(&git_rev),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.as_deref().map_or("null".to_owned(), json_str),
            self.budget.0,
            self.budget.1,
            self.budget.2,
            elapsed.as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        line
    }
}

/// Print each line (extract with `grep '^{"ts":'`) and write them to `<CARGO_TARGET_TMPDIR>/<file>`; returns the
/// log's BLAKE3 hex digest, also printed.
pub fn emit(file: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    let mut handle = std::fs::File::create(&path).expect("create log file");
    handle.write_all(text.as_bytes()).expect("write log file");
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {file} lines {} blake3 {digest}", lines.len());
    digest
}
