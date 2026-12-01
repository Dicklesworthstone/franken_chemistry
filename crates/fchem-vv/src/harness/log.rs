//! §56.0 JSON-lines log lines that pass `cargo xtask check-log` (`docs/delivery/LOG_SCHEMA.md`). Every line is checked
//! against the schema rules it can break before it is rendered, so a non-conformant line is an error, not a log.
//!
//! `git_rev` follows the workspace convention: `FCHEM_GIT_REV` when it is 40 lowercase hex digits, else the sentinel
//! `"unrecorded"` (which `check-log` rejects on purpose). No `git` call, no panic on a missing rev.

use std::fmt::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// The sentinel written when no revision is supplied.
pub const UNRECORDED_REV: &str = "unrecorded";

/// The crate every line names.
pub const CRATE: &str = "fchem-vv";

const CHECK_OUTCOMES: [&str; 4] = ["PASS", "PENDING", "FAIL", "Unavailable"];

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The tested revision from `FCHEM_GIT_REV`, or [`UNRECORDED_REV`].
#[must_use]
pub fn git_rev() -> String {
    rev_or_sentinel(std::env::var("FCHEM_GIT_REV").ok().as_deref())
}

/// The convention on an explicit value.
#[must_use]
pub fn rev_or_sentinel(value: Option<&str>) -> String {
    match value {
        Some(rev) if is_lower_hex(rev, 40) => rev.to_owned(),
        _ => UNRECORDED_REV.to_owned(),
    }
}

/// `b3:<hex>` of `bytes`.
#[must_use]
pub fn b3(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

/// A JSON string literal.
#[must_use]
pub fn json_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A JSON number for a finite float, `null` otherwise.
#[must_use]
pub fn json_f64(v: f64) -> String {
    if v.is_finite() {
        format!("{v:?}")
    } else {
        "null".to_owned()
    }
}

/// UTC now as RFC 3339 with milliseconds, std only.
#[must_use]
pub fn rfc3339_now() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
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

/// A log-line refusal: which schema rule the line would break.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogError(pub String);

impl std::fmt::Display for LogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for LogError {}

/// Valid outcomes when `journey` is set (§37.2 `StageOutcome`; LOG_SCHEMA).
pub const JOURNEY_OUTCOMES: [&str; 5] =
    ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];

/// One §56.0 line. `colour` and `policy` are null and `grants` empty: the harness mints nothing. A non-journey line
/// (`journey` null) takes a check outcome; a journey line takes a [`JOURNEY_OUTCOMES`] outcome, `Refused` needs a
/// refusal and `Evaluated`/`Absent` forbid one.
#[derive(Debug, Clone)]
pub struct LogLine {
    /// `BD-<n>` or `BD-<n>.<m>`.
    pub bead: String,
    /// The check path, e.g. `liveness/G-VV-CG1-02/t-ladder`.
    pub stage: String,
    /// `(name, "b3:<hex64>")` or `("seed", "seed:<u64>")`.
    pub inputs: Vec<(String, String)>,
    /// `PASS`, `PENDING`, `FAIL` or `Unavailable`.
    pub outcome: &'static str,
    /// A canonical `FCHEM-…` code, or `None`.
    pub refusal: Option<String>,
    /// Domain fields as `(name, rendered JSON)`.
    pub extra: Vec<(String, String)>,
    /// When the case started.
    pub started: Instant,
    /// The journey id, for a journey line.
    pub journey: Option<String>,
    /// The `crate` field when it is not `fchem-vv` (a journey stage's owner).
    pub krate: Option<String>,
    /// `(wall_s, rss_mib, cores)` when not the RULE 1.1 default.
    pub budget: Option<(u64, u64, u64)>,
}

impl LogLine {
    /// A `PASS` line for `bead` at `stage`.
    #[must_use]
    pub fn check(bead: &str, stage: impl Into<String>, started: Instant) -> LogLine {
        LogLine {
            bead: bead.to_owned(),
            stage: stage.into(),
            inputs: Vec::new(),
            outcome: "PASS",
            refusal: None,
            extra: Vec::new(),
            started,
            journey: None,
            krate: None,
            budget: None,
        }
    }

    /// Make this a journey line for `journey` whose `crate` is `krate`.
    #[must_use]
    pub fn journey(mut self, journey: &str, krate: &str) -> LogLine {
        self.journey = Some(journey.to_owned());
        self.krate = Some(krate.to_owned());
        self
    }

    /// Set the refusal code.
    #[must_use]
    pub fn refusal(mut self, code: Option<&str>) -> LogLine {
        self.refusal = code.map(str::to_owned);
        self
    }

    /// Set the budget `(wall_s, rss_mib, cores)`.
    #[must_use]
    pub fn budget(mut self, wall_s: u64, rss_mib: u64, cores: u64) -> LogLine {
        self.budget = Some((wall_s, rss_mib, cores));
        self
    }

    /// Add an input digest (or seed).
    #[must_use]
    pub fn input(mut self, name: &str, value: String) -> LogLine {
        self.inputs.push((name.to_owned(), value));
        self
    }

    /// Add a domain field (already-rendered JSON).
    #[must_use]
    pub fn extra(mut self, name: &str, json: String) -> LogLine {
        self.extra.push((name.to_owned(), json));
        self
    }

    /// Set the outcome.
    #[must_use]
    pub fn outcome(mut self, outcome: &'static str) -> LogLine {
        self.outcome = outcome;
        self
    }

    /// Render, refusing what LOG_SCHEMA rejects.
    pub fn render(&self) -> Result<String, LogError> {
        let bead_ok = self.bead.strip_prefix("BD-").is_some_and(|r| {
            let mut parts = r.split('.');
            let num = |p: Option<&str>| {
                p.is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            };
            num(parts.next()) && parts.next().is_none_or(|p| num(Some(p))) && parts.next().is_none()
        });
        if !bead_ok {
            return Err(LogError(format!(
                "bead `{}` is not BD-<n>[.<m>]",
                self.bead
            )));
        }
        if self.stage.is_empty() {
            return Err(LogError("empty stage".into()));
        }
        match &self.journey {
            None if !CHECK_OUTCOMES.contains(&self.outcome) => {
                return Err(LogError(format!(
                    "outcome `{}` outside {CHECK_OUTCOMES:?}",
                    self.outcome
                )));
            }
            Some(id) if id.is_empty() || !JOURNEY_OUTCOMES.contains(&self.outcome) => {
                return Err(LogError(format!(
                    "journey line `{id}` with outcome `{}` outside {JOURNEY_OUTCOMES:?}",
                    self.outcome
                )));
            }
            Some(_) if self.outcome == "Refused" && self.refusal.is_none() => {
                return Err(LogError(
                    "a Refused journey line needs its refusal code".into(),
                ));
            }
            Some(_) if matches!(self.outcome, "Evaluated" | "Absent") && self.refusal.is_some() => {
                return Err(LogError(format!(
                    "an {} line carries no refusal",
                    self.outcome
                )));
            }
            _ => {}
        }
        if let Some(code) = &self.refusal
            && !code.starts_with("FCHEM-")
        {
            return Err(LogError(format!("refusal `{code}` is not canonical")));
        }
        if self.inputs.is_empty() {
            return Err(LogError("inputs must name what the case read".into()));
        }
        for (name, value) in &self.inputs {
            let ok = value
                .strip_prefix("b3:")
                .is_some_and(|h| is_lower_hex(h, 64))
                || (name == "seed"
                    && value
                        .strip_prefix("seed:")
                        .is_some_and(|s| s.parse::<u64>().is_ok()));
            if !ok {
                return Err(LogError(format!(
                    "input {name} = {value:?} is neither b3:<hex64> nor a seed"
                )));
            }
        }
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(n, v)| format!("{}:{}", json_str(n), json_str(v)))
            .collect();
        let run = std::env::var("FCHEM_RUN_ID")
            .unwrap_or_else(|_| format!("fchem-vv-{}", std::process::id()));
        let elapsed = self.started.elapsed();
        let (wall_s, rss_mib, cores) = self.budget.unwrap_or((3600, 16_384, 8));
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":{},\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\
             \"budget\":{{\"wall_s\":{wall_s},\"rss_mib\":{rss_mib},\"cores\":{cores}}},\"elapsed_ms\":{}",
            json_str(&rfc3339_now()),
            json_str(&run),
            json_str(&self.bead),
            self.journey.as_deref().map_or("null".to_owned(), json_str),
            json_str(&self.stage),
            json_str(self.krate.as_deref().unwrap_or(CRATE)),
            json_str(&git_rev()),
            inputs.join(","),
            json_str(self.outcome),
            self.refusal.as_deref().map_or("null".to_owned(), json_str),
            elapsed.as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", json_str(name));
        }
        line.push('}');
        Ok(line)
    }
}

/// Print each line (extract with `grep '^{"ts":'`) and, when `dir` is given, write them to `<dir>/<file>`. Returns the
/// BLAKE3 hex digest of the newline-joined lines, also printed.
pub fn emit(
    dir: Option<&std::path::Path>,
    file: &str,
    lines: &[String],
) -> std::io::Result<String> {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    if let Some(dir) = dir {
        std::fs::write(dir.join(file), text.as_bytes())?;
    }
    let digest = fs_blake3::hash_bytes(text.as_bytes()).to_hex();
    println!("log {file} lines {} blake3 {digest}", lines.len());
    Ok(digest)
}
