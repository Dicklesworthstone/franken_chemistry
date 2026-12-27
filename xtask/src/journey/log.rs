//! Std-only §56.0 JSON-lines e2e log schema validator (`xtask check-log <file.jsonl>`;
//! BD-018.06; plan §7.2 A10, §37.2 `StageOutcome`, §46, §56.0).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};

use crate::journey::schema::{
    RULE_1_1_MAX_CORES, RULE_1_1_MAX_RSS_MIB, RULE_1_1_MAX_WALL_S, is_canonical_refusal_code,
};
use crate::json::{JsonValue, format_json_string as jstr, parse_json_strict};
use crate::loc::records::UtcDate;

/// The 15 required §56.0 top-level field names fixed by BD-018.06.
pub const REQUIRED_LOG_FIELDS: &[&str] = &[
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

/// Valid `outcome` values when `journey` is non-null (§37.2 `StageOutcome`).
pub const JOURNEY_OUTCOMES: &[&str] =
    &["Evaluated", "Refused", "Indeterminate", "Absent", "Failed"];

/// Valid `outcome` values when `journey` is `null` (fail-closed list in `docs/delivery/LOG_SCHEMA.md`).
pub const NON_JOURNEY_OUTCOMES: &[&str] = &["PASS", "PENDING", "FAIL", "Unavailable", "gated"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFinding {
    pub line: usize,
    pub field: String,
    pub rule: String,
    pub detail: String,
}

impl LogFinding {
    #[must_use]
    pub fn new(
        line: usize,
        field: impl Into<String>,
        rule: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            line,
            field: field.into(),
            rule: rule.into(),
            detail: detail.into(),
        }
    }

    #[must_use]
    pub fn to_json_object(&self) -> String {
        format!(
            "{{\"line\":{},\"field\":{},\"rule\":{},\"detail\":{}}}",
            self.line,
            jstr(&self.field),
            jstr(&self.rule),
            jstr(&self.detail)
        )
    }
}

impl fmt::Display for LogFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] line {} ({}): {}",
            self.rule, self.line, self.field, self.detail
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogCheckVerdict {
    pub file: String,
    pub lines_checked: usize,
    pub failed_lines: usize,
    pub findings: Vec<LogFinding>,
}

impl LogCheckVerdict {
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.lines_checked > 0 && self.findings.is_empty()
    }

    #[must_use]
    pub fn to_json_line(&self) -> String {
        let mut out = format!(
            "{{\"ok\":{},\"file\":{},\"lines_checked\":{},\"failed_lines\":{},\"findings\":[",
            self.is_ok(),
            jstr(&self.file),
            self.lines_checked,
            self.failed_lines
        );
        for (i, f) in self.findings.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}", f.to_json_object());
        }
        out.push_str("]}");
        out
    }
}

impl fmt::Display for LogCheckVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tag = if self.is_ok() { "PASS" } else { "FAIL" };
        writeln!(
            f,
            "{tag} check-log (§56.0): file={}, lines_checked={}, failed_lines={}, findings={}",
            self.file,
            self.lines_checked,
            self.failed_lines,
            self.findings.len()
        )?;
        for fnd in &self.findings {
            writeln!(f, "  - {fnd}")?;
        }
        Ok(())
    }
}

/// Validate an entire `.jsonl` payload against the §56.0 schema.
#[must_use]
pub fn validate_jsonl(file: &str, raw: &str) -> LogCheckVerdict {
    let lines: Vec<&str> = raw.lines().collect();
    if lines.is_empty() {
        return LogCheckVerdict {
            file: file.into(),
            lines_checked: 0,
            failed_lines: 0,
            findings: vec![LogFinding::new(
                0,
                "<file>",
                "log-schema/empty-file",
                "log file contains zero JSON lines",
            )],
        };
    }
    let mut findings = Vec::new();
    let mut bad_lines = BTreeSet::new();
    for (idx, line) in lines.iter().enumerate() {
        let ln = idx + 1;
        if line.trim().is_empty() {
            bad_lines.insert(ln);
            findings.push(LogFinding::new(
                ln,
                "<line>",
                "log-schema/blank-line",
                "blank line is not a valid JSON object",
            ));
            continue;
        }
        let line_errs = validate_log_line(ln, line);
        if !line_errs.is_empty() {
            bad_lines.insert(ln);
            findings.extend(line_errs);
        }
    }
    LogCheckVerdict {
        file: file.into(),
        lines_checked: lines.len(),
        failed_lines: bad_lines.len(),
        findings,
    }
}

/// Validate a single §56.0 JSON-lines event at 1-based `line_no`. A repeated key is malformed: readers that keep the
/// first or the last value would see different events.
#[must_use]
pub fn validate_log_line(line_no: usize, raw_line: &str) -> Vec<LogFinding> {
    let parsed = match parse_json_strict(raw_line) {
        Ok(v) => v,
        Err(err) => {
            return vec![LogFinding::new(
                line_no,
                "<json>",
                "log-schema/malformed-json",
                err.to_string(),
            )];
        }
    };
    let Some(obj) = parsed.as_object() else {
        return vec![LogFinding::new(
            line_no,
            "<root>",
            "log-schema/not-object",
            "log line root must be a JSON object",
        )];
    };
    let mut findings = Vec::new();
    for &req in REQUIRED_LOG_FIELDS {
        if !obj.contains_key(req) {
            findings.push(LogFinding::new(
                line_no,
                req,
                "log-schema/missing-field",
                format!("missing required §56.0 field `{req}`"),
            ));
        }
    }

    if let Some(v) = obj.get("ts") {
        match v.as_str() {
            Some(s) if timestamp_day(s).is_some() => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "ts",
                "log-schema/invalid-ts",
                "`ts` must be an RFC 3339 timestamp string (YYYY-MM-DDTHH:MM:SSZ or ±HH:MM)",
            )),
        }
    }
    if let Some(v) = obj.get("run") {
        match v.as_str() {
            Some(s) if !s.is_empty() && !s.chars().any(|c| c.is_whitespace() || c.is_control()) => {
            }
            _ => findings.push(LogFinding::new(
                line_no,
                "run",
                "log-schema/invalid-run",
                "`run` must be a non-empty run-id string with no whitespace",
            )),
        }
    }
    if let Some(v) = obj.get("bead") {
        match v.as_str() {
            Some(s) if is_valid_bead_id(s) => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "bead",
                "log-schema/invalid-bead",
                "`bead` must match `BD-<digits>[.<digits>]`",
            )),
        }
    }

    let is_journey = match obj.get("journey") {
        None => None,
        Some(JsonValue::Null) => Some(false),
        Some(JsonValue::String(s)) if !s.trim().is_empty() => Some(true),
        Some(_) => {
            findings.push(LogFinding::new(
                line_no,
                "journey",
                "log-schema/invalid-journey",
                "`journey` must be a non-empty journey id string or `null`",
            ));
            None
        }
    };

    if let Some(v) = obj.get("stage") {
        match v.as_str() {
            Some(s) if !s.trim().is_empty() => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "stage",
                "log-schema/invalid-stage",
                "`stage` must be a non-empty string",
            )),
        }
    }
    if let Some(v) = obj.get("crate") {
        match v {
            JsonValue::Null => {}
            JsonValue::String(s) if is_valid_crate_name(s) => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "crate",
                "log-schema/invalid-crate",
                "`crate` must be a valid crate name string or `null`",
            )),
        }
    }
    if let Some(v) = obj.get("git_rev") {
        match v.as_str() {
            Some(s) if is_40_lower_hex(s) => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "git_rev",
                "log-schema/invalid-git-rev",
                "`git_rev` must be a 40-character lowercase hex SHA-1",
            )),
        }
    }
    if let Some(v) = obj.get("inputs") {
        validate_inputs(line_no, v, &mut findings);
    }

    let outcome_str = match obj.get("outcome") {
        None => None,
        Some(JsonValue::String(s)) => {
            if let Some(j) = is_journey {
                let allowed = if j {
                    JOURNEY_OUTCOMES
                } else {
                    NON_JOURNEY_OUTCOMES
                };
                if !allowed.contains(&s.as_str()) {
                    let kind = if j { "journey" } else { "non-journey" };
                    findings.push(LogFinding::new(
                        line_no,
                        "outcome",
                        "log-schema/invalid-outcome",
                        format!(
                            "outcome `{s}` is not in the {kind} vocabulary {:?}",
                            allowed
                        ),
                    ));
                }
            }
            Some(s.as_str())
        }
        Some(_) => {
            findings.push(LogFinding::new(
                line_no,
                "outcome",
                "log-schema/invalid-outcome",
                "`outcome` must be a string in the §56.0 outcome vocabulary",
            ));
            None
        }
    };

    let refusal_str = match obj.get("refusal") {
        None => None,
        Some(JsonValue::Null) => None,
        Some(JsonValue::String(s)) => {
            if !is_canonical_refusal_code(s) {
                findings.push(LogFinding::new(
                    line_no,
                    "refusal",
                    "log-schema/invalid-refusal",
                    format!("`refusal` `{s}` is not a canonical §29.6 `FCHEM-<AREA>-<CODE>`"),
                ));
            }
            Some(s.as_str())
        }
        Some(_) => {
            findings.push(LogFinding::new(
                line_no,
                "refusal",
                "log-schema/invalid-refusal",
                "`refusal` must be a canonical `FCHEM-<AREA>-<CODE>` string or `null`",
            ));
            None
        }
    };

    if outcome_str == Some("Refused") && refusal_str.is_none() {
        findings.push(LogFinding::new(
            line_no,
            "refusal",
            "log-schema/refusal-required",
            "outcome `Refused` requires a non-null canonical `refusal` code",
        ));
    }
    if matches!(outcome_str, Some("Evaluated" | "Absent")) && refusal_str.is_some() {
        findings.push(LogFinding::new(
            line_no,
            "refusal",
            "log-schema/refusal-forbidden",
            "outcomes `Evaluated` and `Absent` must set `refusal` to `null`",
        ));
    }

    if let Some(v) = obj.get("colour") {
        match v {
            JsonValue::Null => {}
            JsonValue::String(s) if is_valid_colour(s) => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "colour",
                "log-schema/invalid-colour",
                "`colour` must be `null`, `Verified`, `Estimated`, `Validated`, or `Validated(<regime>)`",
            )),
        }
    }
    if let Some(v) = obj.get("grants") {
        validate_grants(line_no, v, &mut findings);
    }
    if let Some(v) = obj.get("policy") {
        match v {
            JsonValue::Null => {}
            JsonValue::String(s) if is_b3_digest(s) => {}
            _ => findings.push(LogFinding::new(
                line_no,
                "policy",
                "log-schema/invalid-policy",
                "`policy` must be `null` or a §7.2 A10 BLAKE3 fingerprint `b3:<64-lower-hex>`",
            )),
        }
    }
    if let Some(v) = obj.get("budget") {
        validate_budget(line_no, v, &mut findings);
    }
    if let Some(v) = obj.get("elapsed_ms")
        && v.as_u64().is_none()
    {
        findings.push(LogFinding::new(
            line_no,
            "elapsed_ms",
            "log-schema/invalid-elapsed-ms",
            "`elapsed_ms` must be a non-negative integer",
        ));
    }

    findings
}

fn validate_inputs(line_no: usize, val: &JsonValue, findings: &mut Vec<LogFinding>) {
    match val {
        JsonValue::Array(items) => {
            for (i, item) in items.iter().enumerate() {
                match item.as_str() {
                    Some(s) if is_b3_digest(s) || is_seed_tag(s) => {}
                    _ => findings.push(LogFinding::new(
                        line_no,
                        format!("inputs[{i}]"),
                        "log-schema/invalid-inputs",
                        "each `inputs` element must be `b3:<64-lower-hex>` or `seed:<u64>`",
                    )),
                }
            }
        }
        JsonValue::Object(map) => {
            for (k, v) in map {
                if k.trim().is_empty() {
                    findings.push(LogFinding::new(
                        line_no,
                        "inputs",
                        "log-schema/invalid-inputs",
                        "`inputs` object keys must be non-empty",
                    ));
                    continue;
                }
                if k == "seed" {
                    let ok = v.as_u64().is_some()
                        || v.as_str().is_some_and(is_seed_tag);
                    if !ok {
                        findings.push(LogFinding::new(
                            line_no,
                            "inputs.seed",
                            "log-schema/invalid-inputs",
                            "`inputs.seed` must be a non-negative integer or `seed:<u64>`",
                        ));
                    }
                    continue;
                }
                match v.as_str() {
                    Some(s) if is_b3_digest(s) => {}
                    _ => findings.push(LogFinding::new(
                        line_no,
                        format!("inputs.{k}"),
                        "log-schema/invalid-inputs",
                        format!("`inputs.{k}` must be a `b3:<64-lower-hex>` BLAKE3 digest"),
                    )),
                }
            }
        }
        _ => findings.push(LogFinding::new(
            line_no,
            "inputs",
            "log-schema/invalid-inputs",
            "`inputs` must be an array of `b3:<64-lower-hex>` digests or a `{name: b3:<64-lower-hex>}` object",
        )),
    }
}

fn validate_grants(line_no: usize, val: &JsonValue, findings: &mut Vec<LogFinding>) {
    let Some(arr) = val.as_array() else {
        findings.push(LogFinding::new(
            line_no,
            "grants",
            "log-schema/invalid-grants",
            "`grants` must be an array of `{kind, basis}` objects",
        ));
        return;
    };
    for (i, item) in arr.iter().enumerate() {
        let Some(o) = item.as_object() else {
            findings.push(LogFinding::new(
                line_no,
                format!("grants[{i}]"),
                "log-schema/invalid-grants",
                "each grant entry must be an object `{kind, basis}`",
            ));
            continue;
        };
        for req in ["kind", "basis"] {
            if !o
                .get(req)
                .and_then(JsonValue::as_str)
                .is_some_and(|s| !s.trim().is_empty())
            {
                findings.push(LogFinding::new(
                    line_no,
                    format!("grants[{i}].{req}"),
                    "log-schema/invalid-grants",
                    format!("grant missing non-empty string `{req}`"),
                ));
            }
        }
    }
}

fn validate_budget(line_no: usize, val: &JsonValue, findings: &mut Vec<LogFinding>) {
    let Some(obj) = val.as_object() else {
        findings.push(LogFinding::new(
            line_no,
            "budget",
            "log-schema/invalid-budget",
            "`budget` must be an object `{wall_s, rss_mib, cores}`",
        ));
        return;
    };
    check_budget_num(line_no, obj, "wall_s", RULE_1_1_MAX_WALL_S as f64, findings);
    check_budget_num(
        line_no,
        obj,
        "rss_mib",
        RULE_1_1_MAX_RSS_MIB as f64,
        findings,
    );
    match obj.get("cores").and_then(JsonValue::as_u64) {
        Some(c) if (1..=RULE_1_1_MAX_CORES).contains(&c) => {}
        _ => findings.push(LogFinding::new(
            line_no,
            "budget.cores",
            "log-schema/invalid-budget",
            format!("`budget.cores` must be an integer in 1..={RULE_1_1_MAX_CORES} (RULE 1.1)"),
        )),
    }
}

fn check_budget_num(
    line_no: usize,
    obj: &BTreeMap<String, JsonValue>,
    key: &str,
    max: f64,
    findings: &mut Vec<LogFinding>,
) {
    let parsed = obj.get(key).and_then(|v| match v {
        JsonValue::Number(raw) => raw.parse::<f64>().ok(),
        _ => None,
    });
    match parsed {
        Some(n) if n.is_finite() && (0.0..=max).contains(&n) => {}
        _ => findings.push(LogFinding::new(
            line_no,
            format!("budget.{key}"),
            "log-schema/invalid-budget",
            format!("`budget.{key}` must be a finite number in 0..={max} (RULE 1.1)"),
        )),
    }
}

#[must_use]
pub fn is_b3_digest(s: &str) -> bool {
    s.strip_prefix("b3:")
        .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(is_lower_hex))
}

#[must_use]
pub fn is_40_lower_hex(s: &str) -> bool {
    s.len() == 40 && s.bytes().all(is_lower_hex)
}

fn is_lower_hex(b: u8) -> bool {
    b.is_ascii_digit() || matches!(b, b'a'..=b'f')
}

fn is_seed_tag(s: &str) -> bool {
    s.strip_prefix("seed:")
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

fn is_valid_bead_id(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("BD-") else {
        return false;
    };
    let mut parts = rest.split('.');
    let Some(major) = parts.next() else {
        return false;
    };
    if major.is_empty() || !major.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    match (parts.next(), parts.next()) {
        (None, None) => true,
        (Some(minor), None) => !minor.is_empty() && minor.bytes().all(|b| b.is_ascii_digit()),
        _ => false,
    }
}

fn is_valid_crate_name(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|&c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
}

fn is_valid_colour(s: &str) -> bool {
    matches!(s, "Verified" | "Estimated" | "Validated")
        || s.strip_prefix("Validated(")
            .and_then(|r| r.strip_suffix(')'))
            .is_some_and(|inner| !inner.trim().is_empty())
}

/// Parse a §56.0 timestamp once for both log validation and receipt dating.
/// The offset can place the run on the previous or next UTC calendar day.
pub(crate) fn timestamp_day(s: &str) -> Option<UtcDate> {
    let b = s.as_bytes();
    if !s.is_ascii() || b.len() < 20 || b[10] != b'T' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let date = UtcDate::parse(&s[..10]).ok()?;
    let pair = |at: usize| -> Option<i64> {
        let digits = s.get(at..at + 2)?;
        if !digits.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        digits.parse().ok()
    };
    let minutes = |at| {
        let (h, m) = (pair(at)?, pair(at + 3)?);
        (h <= 23 && m <= 59).then_some(h * 60 + m)
    };
    if !(2000..=2200).contains(&date.year) || pair(17)? > 60 {
        return None;
    }
    let local = minutes(11)?;
    let mut i = 19;
    if b[i] == b'.' {
        i += 1;
        let first = i;
        while b.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
        if i == first {
            return None;
        }
    }
    let offset = match &b[i..] {
        b"Z" => 0,
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let value = minutes(i + 1)?;
            if *sign == b'-' { -value } else { value }
        }
        _ => return None,
    };
    // A leap second is part of its stated minute.
    let shift = (local - offset).div_euclid(24 * 60);
    Some(UtcDate::from_days_since_epoch(
        date.days_since_epoch() + shift,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse_json;

    const REV: &str = "0123456789abcdef0123456789abcdef01234567";
    const H1: &str = "b3:41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac41ac";
    const HP: &str = "b3:89af89af89af89af89af89af89af89af89af89af89af89af89af89af89af89af";

    fn sample_journey_line() -> String {
        format!(
            "{{\"ts\":\"2027-01-14T10:02:11Z\",\"run\":\"b3:9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e9f1e\",\"bead\":\"BD-065\",\"journey\":\"J-B-01\",\"stage\":\"stoichiometry\",\"crate\":\"fchem-formulation\",\"git_rev\":\"{REV}\",\"inputs\":[\"{H1}\"],\"outcome\":\"Evaluated\",\"refusal\":null,\"colour\":\"Verified\",\"grants\":[{{\"kind\":\"AbsoluteThreshold\",\"basis\":\"GR-7\"}}],\"policy\":\"{HP}\",\"budget\":{{\"wall_s\":0.004,\"rss_mib\":12,\"cores\":1}},\"elapsed_ms\":4}}"
        )
    }

    fn sample_non_journey_line() -> String {
        format!(
            "{{\"ts\":\"2026-11-30T20:10:00Z\",\"run\":\"xtask-check-log-01\",\"bead\":\"BD-018.06\",\"journey\":null,\"stage\":\"log-schema/sample-non-journey\",\"crate\":null,\"git_rev\":\"{REV}\",\"inputs\":[\"{H1}\"],\"outcome\":\"PASS\",\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{{\"wall_s\":0.01,\"rss_mib\":16,\"cores\":1}},\"elapsed_ms\":10}}"
        )
    }

    #[test]
    fn sample_journey_and_non_journey_lines_validate() {
        assert_eq!(validate_log_line(1, &sample_journey_line()), Vec::new());
        assert_eq!(validate_log_line(1, &sample_non_journey_line()), Vec::new());
    }

    #[test]
    fn a_repeated_field_is_malformed_whichever_value_comes_last() {
        // Last-wins parsing used to pass this line on its trailing `Evaluated`; a first-wins reader sees `Bogus`.
        let twice = sample_journey_line().replace(
            "\"outcome\":\"Evaluated\"",
            "\"outcome\":\"Bogus\",\"outcome\":\"Evaluated\"",
        );
        assert_ne!(twice, sample_journey_line());
        let findings = validate_log_line(3, &twice);
        assert!(
            findings
                .iter()
                .any(|f| f.rule == "log-schema/malformed-json" && f.detail.contains("duplicate")),
            "{findings:?}"
        );
    }

    #[test]
    fn outcome_vocabulary_and_policy_rules_enforced() {
        let absent = sample_journey_line().replace("\"Evaluated\"", "\"Absent\"");
        assert_eq!(validate_log_line(1, &absent), Vec::new());
        let failed = sample_journey_line().replace("\"Evaluated\"", "\"Failed\"");
        assert_eq!(validate_log_line(1, &failed), Vec::new());
        let refused = sample_journey_line()
            .replace("\"Evaluated\"", "\"Refused\"")
            .replace("\"refusal\":null", "\"refusal\":\"FCHEM-DUR-SERVICE-LIFE\"");
        assert_eq!(validate_log_line(1, &refused), Vec::new());

        // Registered non-journey outcome `gated` (BD-078.01; ADR-015 / §56.7 item 5) passes on
        // non-journey lines and fails on journey lines.
        let gated_ok = sample_non_journey_line().replace("\"PASS\"", "\"gated\"");
        assert_eq!(validate_log_line(1, &gated_ok), Vec::new());
        let gated_journey = sample_journey_line().replace("\"Evaluated\"", "\"gated\"");
        assert!(
            validate_log_line(1, &gated_journey)
                .iter()
                .any(|f| f.field == "outcome")
        );

        // Unlisted outcome fails.
        let unlisted = sample_non_journey_line().replace("\"PASS\"", "\"MAYBE\"");
        assert!(
            validate_log_line(1, &unlisted)
                .iter()
                .any(|f| f.field == "outcome")
        );
        // Non-journey outcome on journey line fails.
        let crossed = sample_journey_line().replace("\"Evaluated\"", "\"PASS\"");
        assert!(
            validate_log_line(1, &crossed)
                .iter()
                .any(|f| f.field == "outcome")
        );
        // Malformed non-null policy fails (§7.2 A10).
        let bad_pol = sample_non_journey_line()
            .replace("\"policy\":null", "\"policy\":\"INV-DATA-09 fail-closed\"");
        assert!(
            validate_log_line(1, &bad_pol)
                .iter()
                .any(|f| f.field == "policy")
        );
        // 39-hex git_rev fails.
        let short_rev = sample_journey_line().replace(REV, &REV[..39]);
        assert!(
            validate_log_line(1, &short_rev)
                .iter()
                .any(|f| f.field == "git_rev")
        );
    }

    #[test]
    fn exhaustive_removing_any_required_field_fails_both_samples() {
        for sample in [sample_journey_line(), sample_non_journey_line()] {
            let parsed = parse_json(&sample).unwrap();
            let obj = parsed.as_object().unwrap();
            for &field in REQUIRED_LOG_FIELDS {
                let mut rebuilt = String::from("{");
                let mut first = true;
                for (k, v) in obj {
                    if k == field {
                        continue;
                    }
                    if !first {
                        rebuilt.push(',');
                    }
                    first = false;
                    let _ = write!(rebuilt, "{}:{}", jstr(k), render_json_val(v));
                }
                rebuilt.push('}');
                let errs = validate_log_line(1, &rebuilt);
                assert!(
                    errs.iter()
                        .any(|e| e.field == field && e.rule == "log-schema/missing-field"),
                    "removing `{field}` did not fail: {errs:?}"
                );
            }
        }
    }

    fn render_json_val(v: &JsonValue) -> String {
        match v {
            JsonValue::Null => "null".into(),
            JsonValue::Bool(b) => b.to_string(),
            JsonValue::Number(n) => n.clone(),
            JsonValue::String(s) => jstr(s),
            JsonValue::Array(a) => {
                let parts: Vec<String> = a.iter().map(render_json_val).collect();
                format!("[{}]", parts.join(","))
            }
            JsonValue::Object(m) => {
                let parts: Vec<String> = m
                    .iter()
                    .map(|(k, val)| format!("{}:{}", jstr(k), render_json_val(val)))
                    .collect();
                format!("{{{}}}", parts.join(","))
            }
        }
    }
}
