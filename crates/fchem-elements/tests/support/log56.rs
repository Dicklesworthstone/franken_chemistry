//! §56.0 log lines that pass `cargo xtask check-log` (`docs/delivery/LOG_SCHEMA.md`; BD-604). The older `LogLine` in
//! this folder writes `ts` as an integer and free-form `inputs`, which the reader refuses; BD-604's tests use this one.
//!
//! `ts` is RFC 3339 UTC; `run` is `FCHEM_RUN_ID` or `fchem-elements-local`; `git_rev` is `FCHEM_GIT_REV` when it is 40
//! lowercase hex digits, else the sentinel `unrecorded` (which `check-log` refuses on purpose; tests never call git).
//! `inputs` is an object of `b3:` digests plus at most one `seed`. Non-journey outcomes are `PASS` or `FAIL`; journey
//! outcomes are §37.2 `StageOutcome` names.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// `b3:<hex>` of `bytes`.
pub fn b3(bytes: &[u8]) -> String {
    format!("b3:{}", fs_blake3::hash_bytes(bytes).to_hex())
}

/// `seed:<n>`.
pub fn seed(n: u64) -> String {
    format!("seed:{n}")
}

fn git_rev() -> String {
    match std::env::var("FCHEM_GIT_REV") {
        Ok(rev)
            if rev.len() == 40
                && rev
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            rev
        }
        _ => "unrecorded".to_owned(),
    }
}

/// UTC now, RFC 3339 with milliseconds (std only).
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

/// One §56.0 line under construction.
pub struct Line {
    bead: String,
    journey: Option<String>,
    stage: String,
    inputs: Vec<(String, String)>,
    outcome: String,
    refusal: Option<String>,
    started: Instant,
    extra: Vec<(String, String)>,
}

impl Line {
    /// A non-journey check line (`journey` null), outcome `PASS` until set.
    pub fn check(bead: &str, stage: impl Into<String>, started: Instant) -> Line {
        Line {
            bead: bead.to_owned(),
            journey: None,
            stage: stage.into(),
            inputs: Vec::new(),
            outcome: "PASS".to_owned(),
            refusal: None,
            started,
            extra: Vec::new(),
        }
    }

    /// A journey stage line; the caller sets a §37.2 outcome.
    pub fn journey(mut self, journey: &str) -> Line {
        self.journey = Some(journey.to_owned());
        self
    }

    /// An input: a `b3:` digest, or a `seed:` value under the name `seed`.
    pub fn input(mut self, name: &str, value: String) -> Line {
        assert!(
            value.starts_with("b3:") || (name == "seed" && value.starts_with("seed:")),
            "input {name} must be a b3 digest or the seed"
        );
        self.inputs.push((name.to_owned(), value));
        self
    }

    pub fn outcome(mut self, outcome: &str) -> Line {
        self.outcome = outcome.to_owned();
        self
    }

    pub fn refusal(mut self, code: Option<&str>) -> Line {
        self.refusal = code.map(str::to_owned);
        self
    }

    /// An extra field with a pre-rendered JSON value.
    pub fn extra(mut self, name: &str, json: String) -> Line {
        self.extra.push((name.to_owned(), json));
        self
    }

    pub fn render(&self) -> String {
        let run = std::env::var("FCHEM_RUN_ID")
            .ok()
            .filter(|r| !r.is_empty() && !r.chars().any(char::is_whitespace))
            .unwrap_or_else(|| "fchem-elements-local".to_owned());
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(k, v)| format!("{}:{}", super::json_str(k), super::json_str(v)))
            .collect();
        let mut out = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":\"fchem-elements\",\
             \"git_rev\":{},\"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\
             \"policy\":null,\"budget\":{{\"wall_s\":3600,\"rss_mib\":16384,\"cores\":8}},\"elapsed_ms\":{}",
            super::json_str(&rfc3339_now()),
            super::json_str(&run),
            super::json_str(&self.bead),
            self.journey
                .as_deref()
                .map_or_else(|| "null".to_owned(), super::json_str),
            super::json_str(&self.stage),
            super::json_str(&git_rev()),
            inputs.join(","),
            super::json_str(&self.outcome),
            self.refusal
                .as_deref()
                .map_or_else(|| "null".to_owned(), super::json_str),
            self.started.elapsed().as_millis(),
        );
        for (k, v) in &self.extra {
            out.push_str(&format!(",{}:{v}", super::json_str(k)));
        }
        out.push('}');
        out
    }
}
