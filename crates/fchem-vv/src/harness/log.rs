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

/// The 15 required §56.0 fields (LOG_SCHEMA), in the order [`LogLine::render`] writes them. No extra may reuse one:
/// a line with a repeated key is not the one JSON object `check-log` accepts.
pub const REQUIRED_FIELDS: [&str; 15] = [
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

/// Why `name` cannot be an extra on a line already carrying `extra`, or `None`.
fn extra_name_clash(name: &str, extra: &[(String, String)]) -> Option<String> {
    if REQUIRED_FIELDS.contains(&name) {
        Some(format!(
            "extra `{name}` repeats a required §56.0 field; name the domain field distinctly"
        ))
    } else if extra.iter().any(|(n, _)| n == name) {
        Some(format!("extra `{name}` is already on this line"))
    } else {
        None
    }
}

/// Whether `c` is a §56.0 colour: `Verified`, `Estimated`, `Validated`, or `Validated(<regime>)` with a non-blank
/// regime. This is the set `cargo xtask check-log` accepts; [`LogLine::colour`], [`LogLine::render`] and the journey
/// ceiling check (`journey::ceiling`) all read it from here, so the three cannot drift apart.
#[must_use]
pub fn is_colour(c: &str) -> bool {
    matches!(c, "Verified" | "Estimated" | "Validated")
        || c.strip_prefix("Validated(")
            .and_then(|r| r.strip_suffix(')'))
            .is_some_and(|r| !r.trim().is_empty())
}

/// Whether `p` is a §56.0 admission-policy fingerprint, `b3:<64 lowercase hex>` (the form `check-log` accepts).
#[must_use]
pub fn is_policy(p: &str) -> bool {
    p.strip_prefix("b3:").is_some_and(|h| is_lower_hex(h, 64))
}

/// The colour rule: a §56.0 colour ([`is_colour`]), and only on a journey stage line.
fn colour_rule(colour: Option<&str>, journey_line: bool) -> Result<(), String> {
    match colour {
        Some(c) if !is_colour(c) => Err(format!("colour `{c}` is not a §56.0 colour")),
        Some(_) if !journey_line => Err("only a journey stage line carries a colour".into()),
        _ => Ok(()),
    }
}

/// The policy rule: a `b3:<hex64>` fingerprint ([`is_policy`]), and only beside a colour an admission mints
/// (`Verified` or `Validated…`).
fn policy_rule(policy: Option<&str>, colour: Option<&str>) -> Result<(), String> {
    let Some(p) = policy else {
        return Ok(());
    };
    if !is_policy(p) {
        return Err(format!("policy `{p}` is not b3:<hex64>"));
    }
    if !colour.is_some_and(|c| c == "Verified" || c.starts_with("Validated")) {
        return Err("a policy fingerprint needs an admitted colour on the same line".into());
    }
    Ok(())
}

/// Valid outcomes when `journey` is set (§37.2 `StageOutcome`; LOG_SCHEMA).
pub const JOURNEY_OUTCOMES: [&str; 5] =
    ["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];

/// One §56.0 line. `grants` is empty: the harness mints nothing. `policy` is null unless a journey stage line reports
/// the admission policy behind its colour ([`LogLine::policy`]). `colour` is null unless a journey
/// stage line reports the colour its owner's operation minted ([`LogLine::colour`]). A non-journey line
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
    /// The epistemic colour a journey stage's output carries (`Verified`, `Estimated`, `Validated(<regime>)`).
    pub colour: Option<String>,
    /// The admission-policy fingerprint of the admission behind `colour` (`b3:<hex64>`).
    pub policy: Option<String>,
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
            colour: None,
            policy: None,
        }
    }

    /// Report the admission-policy fingerprint behind the line's colour (§56.0: set on an admission event, null
    /// otherwise). Refuses a value that is not `b3:<hex64>`, and a policy on a line whose colour is not `Verified` or
    /// `Validated…` (only an admission mints those).
    ///
    /// # Errors
    /// A malformed fingerprint, or a fingerprint without an admitted colour.
    pub fn policy(mut self, policy: Option<&str>) -> Result<LogLine, String> {
        policy_rule(policy, self.colour.as_deref())?;
        self.policy = policy.map(str::to_owned);
        Ok(self)
    }

    /// Report the colour a journey stage's owner minted. Refuses anything but `Verified`, `Estimated`, `Validated`
    /// or `Validated(<regime>)` ([`is_colour`]), and refuses on a non-journey line (the harness itself mints nothing).
    ///
    /// # Errors
    /// A colour outside §56.0's set, or a colour on a line that is not a journey line.
    pub fn colour(mut self, colour: Option<&str>) -> Result<LogLine, String> {
        colour_rule(colour, self.journey.is_some())?;
        self.colour = colour.map(str::to_owned);
        Ok(self)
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
    ///
    /// # Panics
    /// When `name` is one of the [`REQUIRED_FIELDS`] or an extra the line already carries: the rendered line would
    /// repeat a key. A caller names its domain field distinctly (e.g. `refusal_reason`, not `refusal`).
    #[must_use]
    pub fn extra(mut self, name: &str, json: String) -> LogLine {
        if let Some(why) = extra_name_clash(name, &self.extra) {
            panic!("{why}");
        }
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
        // `extra` is a public field: a name pushed past [`LogLine::extra`] is checked here too.
        for (i, (name, _)) in self.extra.iter().enumerate() {
            if let Some(why) = extra_name_clash(name, &self.extra[..i]) {
                return Err(LogError(why));
            }
        }
        // So are `colour` and `policy`: a value set past [`LogLine::colour`] or [`LogLine::policy`] meets the same rules.
        colour_rule(self.colour.as_deref(), self.journey.is_some()).map_err(LogError)?;
        policy_rule(self.policy.as_deref(), self.colour.as_deref()).map_err(LogError)?;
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
             \"inputs\":{{{}}},\"outcome\":{},\"refusal\":{},\"colour\":{},\"grants\":[],\"policy\":{},\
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
            self.colour.as_deref().map_or("null".to_owned(), json_str),
            self.policy.as_deref().map_or("null".to_owned(), json_str),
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

#[cfg(test)]
mod tests {
    use super::{LogLine, REQUIRED_FIELDS, b3};
    use std::time::Instant;

    fn line() -> LogLine {
        LogLine::check("BD-1", "s", Instant::now()).input("x", b3(b"x"))
    }

    #[test]
    fn an_extra_never_repeats_a_required_field_or_another_extra() {
        let ok = line()
            .extra("refusal_reason", "\"why\"".into())
            .render()
            .expect("a distinct extra renders");
        assert_eq!(ok.matches("\"refusal\":").count(), 1, "{ok}");
        for name in REQUIRED_FIELDS {
            let caught = std::panic::catch_unwind(|| line().extra(name, "null".into()));
            assert!(caught.is_err(), "extra `{name}` was accepted");
            let mut pushed = line();
            pushed.extra.push((name.to_owned(), "null".into()));
            let err = pushed
                .render()
                .expect_err("a pushed required name is refused");
            assert!(err.0.contains(name), "{err}");
        }
        let twice =
            std::panic::catch_unwind(|| line().extra("a", "1".into()).extra("a", "2".into()));
        assert!(twice.is_err(), "a repeated extra was accepted");
        let mut pushed = line().extra("a", "1".into());
        pushed.extra.push(("a".into(), "2".into()));
        assert!(pushed.render().is_err(), "a pushed repeated extra rendered");
    }

    /// Colour and policy follow `check-log`'s rules (`is_valid_colour`, `is_b3_digest`) through the builder and
    /// through `render`, whose fields are public: a blank `Validated( )` regime, an upper-case fingerprint, a colour
    /// set on a non-journey line, a malformed colour or a policy beside an unadmitted colour never render.
    #[test]
    fn colour_and_policy_match_check_log_through_the_builder_and_render() {
        let journey = || line().journey("J-Z-99", "fchem-claim").outcome("Evaluated");
        let lower = format!("b3:{}", "a".repeat(64));
        let upper = format!("b3:{}", "A".repeat(64));
        for c in [
            "Verified",
            "Estimated",
            "Validated",
            "Validated(touch-panel)",
        ] {
            assert!(super::is_colour(c), "{c}");
            assert!(journey().colour(Some(c)).is_ok(), "{c}");
        }
        for c in [
            "Validated( )",
            "Validated()",
            "verified",
            "Verified { lo: 0.3, hi: 0.3 }",
            "Prior",
        ] {
            assert!(!super::is_colour(c), "{c}");
            assert!(journey().colour(Some(c)).is_err(), "{c} accepted");
        }
        assert!(super::is_policy(&lower) && !super::is_policy(&upper));
        let verified = journey().colour(Some("Verified")).expect("colour");
        assert!(verified.clone().policy(Some(&lower)).is_ok());
        assert!(verified.policy(Some(&upper)).is_err(), "upper-case hex");

        // The same values written straight into the public fields are refused at render.
        let mut bad = journey();
        bad.colour = Some("Validated( )".into());
        assert!(bad.render().is_err(), "a blank regime rendered");
        let mut off_journey = line();
        off_journey.colour = Some("Verified".into());
        assert!(
            off_journey.render().is_err(),
            "a colour on a non-journey line rendered"
        );
        let mut no_colour = journey();
        no_colour.policy = Some(lower.clone());
        assert!(
            no_colour.render().is_err(),
            "a policy with no colour rendered"
        );
        let mut upper_policy = journey();
        upper_policy.colour = Some("Verified".into());
        upper_policy.policy = Some(upper);
        assert!(
            upper_policy.render().is_err(),
            "an upper-case fingerprint rendered"
        );
        let mut honest = journey();
        honest.colour = Some("Verified".into());
        honest.policy = Some(lower);
        assert!(honest.render().is_ok());
    }
}
