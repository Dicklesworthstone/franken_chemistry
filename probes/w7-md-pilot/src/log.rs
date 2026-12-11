//! Pure-std §56.0 JSON-lines logger and deterministic `SplitMix64` PRNG for `w7-md-pilot`.
//!
//! Emits non-journey (`journey: null`, `colour: null`, `grants: []`) 15-field JSON lines matching
//! `xtask check-log` (`docs/delivery/LOG_SCHEMA.md`, `BD-018.06`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Deterministic SplitMix64 PRNG for seeded unit/property tests and checkpointable sampler state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitMix64 {
    state: u64,
    draws: u64,
}

impl SplitMix64 {
    /// Construct a new generator from `seed`.
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed, draws: 0 }
    }

    /// Reconstruct from an exact `(state, draws)` checkpoint pair.
    #[must_use]
    pub const fn from_checkpoint(state: u64, draws: u64) -> Self {
        Self { state, draws }
    }

    /// Current internal 64-bit state word.
    #[must_use]
    pub const fn state(&self) -> u64 {
        self.state
    }

    /// Number of 64-bit draws issued since construction.
    #[must_use]
    pub const fn draws(&self) -> u64 {
        self.draws
    }

    /// Emit the next pseudo-random `u64`.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.draws = self.draws.wrapping_add(1);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform `f64` in `[0.0, 1.0)` with 53 bits of precision.
    pub fn next_f64(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
        ((self.next_u64() >> 11) as f64) * SCALE
    }

    /// Uniform `f64` in `[lo, hi)`.
    pub fn range_f64(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

/// Escape a string as a JSON string literal.
#[must_use]
pub fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Format current UTC wall-clock as RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`) without external crates.
#[must_use]
pub fn utc_rfc3339_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    // Civil-from-days algorithm (Howard Hinnant, public domain).
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + i64::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Non-journey §56.0 JSON-lines builder for `w7-md-pilot`.
#[derive(Clone, Debug)]
pub struct ProbeLogLine {
    pub ts: String,
    pub run: String,
    pub bead: String,
    pub stage: String,
    pub crate_name: String,
    pub git_rev: String,
    pub inputs: BTreeMap<String, String>,
    pub outcome: String,
    pub refusal: Option<String>,
    pub cores: u16,
    pub elapsed_ms: u64,
    pub extras: BTreeMap<String, String>,
}

impl ProbeLogLine {
    /// Start a §56.0 non-journey log line for `bead` and fixture `stage`.
    #[must_use]
    pub fn new(bead: impl Into<String>, stage: impl Into<String>, started: Instant) -> Self {
        let git_rev = std::env::var("FCHEM_GIT_REV")
            .ok()
            .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
            .unwrap_or_else(|| "0000000000000000000000000000000000000000".to_owned());
        let run = std::env::var("FCHEM_RUN_ID")
            .ok()
            .filter(|s| !s.is_empty() && !s.chars().any(char::is_whitespace))
            .unwrap_or_else(|| format!("w7-pilot-{}", std::process::id()));
        let elapsed_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
        Self {
            ts: utc_rfc3339_now(),
            run,
            bead: bead.into(),
            stage: stage.into(),
            crate_name: "w7-md-pilot".to_owned(),
            git_rev,
            inputs: BTreeMap::new(),
            outcome: "PASS".to_owned(),
            refusal: None,
            cores: 8,
            elapsed_ms,
            extras: BTreeMap::new(),
        }
    }

    /// Add an `inputs` entry (`b3:<64hex>` or `seed:<u64>` for key `"seed"`).
    #[must_use]
    pub fn input(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.inputs.insert(key.into(), value.into());
        self
    }

    /// Override `outcome` (must be in `PASS | PENDING | FAIL | Unavailable` for non-journey lines).
    #[must_use]
    pub fn outcome(mut self, outcome: impl Into<String>) -> Self {
        self.outcome = outcome.into();
        self
    }

    /// Set canonical `FCHEM-<AREA>-<CODE>` refusal string.
    #[must_use]
    pub fn refusal(mut self, code: impl Into<String>) -> Self {
        self.refusal = Some(code.into());
        self
    }

    /// Set `budget.cores` (1..=8).
    #[must_use]
    pub fn cores(mut self, cores: u16) -> Self {
        self.cores = cores;
        self
    }

    /// Add an extra raw JSON value (caller provides already-encoded JSON literal, e.g. `json_str(...)`).
    #[must_use]
    pub fn extra_raw(mut self, key: impl Into<String>, raw_json: impl Into<String>) -> Self {
        self.extras.insert(key.into(), raw_json.into());
        self
    }

    /// Add an extra JSON string field.
    #[must_use]
    pub fn extra_str(self, key: impl Into<String>, val: &str) -> Self {
        self.extra_raw(key, json_str(val))
    }

    /// Render to a single valid §56.0 JSON line with `journey: null`, `colour: null`, `grants: []`.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":null,\"stage\":{},\"crate\":{},\"git_rev\":{},\"inputs\":{{",
            json_str(&self.ts),
            json_str(&self.run),
            json_str(&self.bead),
            json_str(&self.stage),
            json_str(&self.crate_name),
            json_str(&self.git_rev),
        );
        for (idx, (k, v)) in self.inputs.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}:{}", json_str(k), json_str(v));
        }
        let refusal_json = self
            .refusal
            .as_deref()
            .map_or_else(|| "null".to_owned(), json_str);
        let _ = write!(
            out,
            "}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":{}}},\"elapsed_ms\":{}",
            json_str(&self.outcome),
            refusal_json,
            self.cores,
            self.elapsed_ms,
        );
        for (k, v) in &self.extras {
            let _ = write!(out, ",{}:{v}", json_str(k));
        }
        out.push('}');
        out
    }
}

/// Emit `line` to stdout prefixed with `BD119_LOG_LINE:` when `FCHEM_BD119_EMIT_LOGS=1` is set.
pub fn maybe_emit_log_line(line: &str) {
    if std::env::var("FCHEM_BD119_EMIT_LOGS").as_deref() == Ok("1") {
        println!("BD119_LOG_LINE:{line}");
    }
}

/// Emit `line` to stdout prefixed with `BD188_LOG_LINE:` when `FCHEM_BD188_EMIT_LOGS=1` is set.
pub fn maybe_emit_bd188_log_line(line: &str) {
    if std::env::var("FCHEM_BD188_EMIT_LOGS").as_deref() == Ok("1") {
        println!("BD188_LOG_LINE:{line}");
    }
}
