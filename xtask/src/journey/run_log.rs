//! §56.0 JSON lines written by xtask's own checks (BD-064.03, BD-064.06, BD-064.08, BD-059). A line is rendered with
//! the full field set and then validated by [`crate::journey::log::validate_log_line`], the same reader `check-log`
//! uses, so xtask cannot write a line its own checker refuses. `colour` and `policy` are null and `grants` empty:
//! xtask mints nothing.
//!
//! `git_rev` follows the workspace convention: `FCHEM_GIT_REV` when it is a 40-hex revision, else `unrecorded`; xtask
//! never calls git for a log line. A line with the `unrecorded` sentinel is still rendered (its only finding is
//! `git_rev`), so a run outside the rch recipe logs honestly and `check-log` flags the missing revision.

use std::fmt::Write as _;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::json::format_json_string as jstr;

/// The `git_rev` sentinel when `FCHEM_GIT_REV` is unset or malformed.
pub const UNRECORDED_REV: &str = "unrecorded";

/// The workspace git revision for log lines.
#[must_use]
pub fn git_rev() -> String {
    match std::env::var("FCHEM_GIT_REV") {
        Ok(rev)
            if rev.len() == 40
                && rev
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
        {
            rev
        }
        _ => UNRECORDED_REV.to_owned(),
    }
}

/// UTC now as RFC 3339 (seconds), std only.
#[must_use]
pub fn rfc3339_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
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
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        rem / 60 % 60,
        rem % 60
    )
}

/// One §56.0 line under construction.
#[derive(Debug, Clone)]
pub struct RunLine {
    bead: String,
    journey: Option<String>,
    stage: String,
    krate: Option<String>,
    inputs: Vec<(String, String)>,
    outcome: String,
    refusal: Option<String>,
    budget: (u64, u64, u64),
    started: Instant,
    extra: Vec<(String, String)>,
}

impl RunLine {
    /// A non-journey check line from `crate` xtask, outcome PASS until set.
    #[must_use]
    pub fn check(bead: &str, stage: impl Into<String>, started: Instant) -> RunLine {
        RunLine {
            bead: bead.to_owned(),
            journey: None,
            stage: stage.into(),
            krate: Some("xtask".to_owned()),
            inputs: Vec::new(),
            outcome: "PASS".to_owned(),
            refusal: None,
            budget: (3600, 16_384, 8),
            started,
            extra: Vec::new(),
        }
    }

    /// Repository-level delivery evidence has no owning crate (§56.0).
    #[must_use]
    pub fn delivery(bead: &str, stage: impl Into<String>, started: Instant) -> RunLine {
        Self {
            krate: None,
            ..Self::check(bead, stage, started)
        }
    }

    /// Make this a journey line for `journey`, attributed to `krate`.
    #[must_use]
    pub fn journey(mut self, journey: &str, krate: &str) -> RunLine {
        self.journey = Some(journey.to_owned());
        self.krate = Some(krate.to_owned());
        self
    }

    /// Add an input: `b3:<hex64>` (use [`crate::journey::b3::digest`]).
    #[must_use]
    pub fn input(mut self, name: &str, digest: String) -> RunLine {
        self.inputs.push((name.to_owned(), digest));
        self
    }

    /// Set the outcome.
    #[must_use]
    pub fn outcome(mut self, outcome: &str) -> RunLine {
        self.outcome = outcome.to_owned();
        self
    }

    /// Set the refusal code.
    #[must_use]
    pub fn refusal(mut self, code: Option<&str>) -> RunLine {
        self.refusal = code.map(str::to_owned);
        self
    }

    /// Set the budget the line ran under.
    #[must_use]
    pub fn budget(mut self, wall_s: u64, rss_mib: u64, cores: u64) -> RunLine {
        self.budget = (wall_s, rss_mib, cores);
        self
    }

    /// An extra field, `json` already encoded.
    #[must_use]
    pub fn extra(mut self, name: &str, json: String) -> RunLine {
        self.extra.push((name.to_owned(), json));
        self
    }

    /// Render and validate. Errors name each schema finding other than an `unrecorded` `git_rev`.
    pub fn render(&self) -> Result<String, String> {
        if self.inputs.is_empty() {
            return Err(format!(
                "stage {}: inputs must name what the case read",
                self.stage
            ));
        }
        let rev = git_rev();
        let inputs: Vec<String> = self
            .inputs
            .iter()
            .map(|(n, v)| format!("{}:{}", jstr(n), jstr(v)))
            .collect();
        let run = std::env::var("FCHEM_RUN_ID")
            .unwrap_or_else(|_| format!("xtask-{}", std::process::id()));
        let (wall_s, rss_mib, cores) = self.budget;
        let mut line = format!(
            "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":{},\"stage\":{},\"crate\":{},\"git_rev\":{},\
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":null,\"grants\":[],\"policy\":null,\
             \"budget\":{{\"wall_s\":{wall_s},\"rss_mib\":{rss_mib},\"cores\":{cores}}},\"elapsed_ms\":{}",
            jstr(&rfc3339_now()),
            jstr(&run),
            jstr(&self.bead),
            self.journey
                .as_deref()
                .map_or_else(|| "null".to_owned(), jstr),
            jstr(&self.stage),
            self.krate
                .as_deref()
                .map_or_else(|| "null".to_owned(), jstr),
            jstr(&rev),
            inputs.join(","),
            jstr(&self.outcome),
            self.refusal
                .as_deref()
                .map_or_else(|| "null".to_owned(), jstr),
            self.started.elapsed().as_millis(),
        );
        for (name, json) in &self.extra {
            let _ = write!(line, ",{}:{json}", jstr(name));
        }
        line.push('}');
        let findings: Vec<String> = crate::journey::log::validate_log_line(1, &line)
            .into_iter()
            .filter(|f| !(f.field == "git_rev" && rev == UNRECORDED_REV))
            .map(|f| format!("{}: {}", f.rule, f.detail))
            .collect();
        if findings.is_empty() {
            Ok(line)
        } else {
            Err(format!("stage {}: {}", self.stage, findings.join("; ")))
        }
    }
}

/// Print `lines` and write them to `<dir>/<file>`; prints and returns the BLAKE3 of the newline-joined text.
pub fn emit(dir: &std::path::Path, file: &str, lines: &[String]) -> std::io::Result<String> {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join(file), text.as_bytes())?;
    let digest = crate::journey::b3::hex(&crate::journey::b3::hash(text.as_bytes()));
    println!("log {file} lines {} blake3 {digest}", lines.len());
    Ok(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_lines_pass_the_check_log_reader_and_bad_ones_are_refused() {
        let t = Instant::now();
        let ok = RunLine::check("BD-064.03", "check-layers/journey-target", t)
            .input("cargo_toml", crate::journey::b3::digest(b"x"))
            .render()
            .expect("valid line");
        assert!(ok.contains("\"journey\":null") && ok.contains("\"crate\":\"xtask\""));
        let journey = RunLine::check("BD-064.06", "pack-role-check", t)
            .journey("J-Z-01", "fchem-packs")
            .outcome("Refused")
            .refusal(Some("FCHEM-DATA-ROLE-DESTINATION"))
            .input("bundle", crate::journey::b3::digest(b"y"))
            .render()
            .expect("valid journey line");
        assert!(journey.contains("\"journey\":\"J-Z-01\""));
        for bad in [
            RunLine::check("BD-064.03", "s", t),
            RunLine::check("BD-64x", "s", t).input("a", crate::journey::b3::digest(b"")),
            RunLine::check("BD-064.03", "s", t).input("a", "md5:00".into()),
            RunLine::check("BD-064.03", "s", t)
                .outcome("Evaluated")
                .input("a", crate::journey::b3::digest(b"")),
            RunLine::check("BD-064.06", "s", t)
                .journey("J-Z-01", "fchem-packs")
                .outcome("Refused")
                .input("a", crate::journey::b3::digest(b"")),
        ] {
            assert!(bad.render().is_err(), "{bad:?}");
        }
    }

    #[test]
    fn timestamps_are_rfc3339_utc() {
        let ts = rfc3339_now();
        assert_eq!(ts.len(), 20, "{ts}");
        assert!(ts.ends_with('Z') && ts.as_bytes()[10] == b'T', "{ts}");
    }
}
