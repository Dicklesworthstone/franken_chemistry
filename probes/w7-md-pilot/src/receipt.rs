//! Pilot receipt writer and schema checker (`BD-402.04`; plan §44.3 ADR-016.8, §48.5 `CG2-61`,
//! §56.0 non-journey JSON-lines rule).
//!
//! Emits one complete §56.0 JSON-lines object per `(sampler, arm_fixture, seed)` carrying
//! `journey: null`, `stage` naming the arm's fixture, `colour: null`, `grants: []`, plus
//! `sampler`, `seed`, `statistic`, and `n_eff`. Records the [`ConventionVector`] and complete
//! seed list once per receipt (on the single receipt-header summary line) so `fchem-vv`'s
//! `BD-505` OC-envelope driver can read the receipt file directly without any crate dependency
//! on `w7-md-pilot` (`ADR-016.8`; `xtask check-schedule`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;
use std::time::Instant;

use crate::b3;
use crate::csvr::ConventionVector;
use crate::log::{ProbeLogLine, json_str};

/// Required §56.0 field keys present on every pilot receipt line.
pub const REQUIRED_SECTION_56_FIELDS: [&str; 15] = [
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

/// Required `BD-402.04` per-seed payload keys present on every per-seed line.
pub const REQUIRED_SAMPLER_FIELDS: [&str; 4] = ["sampler", "seed", "statistic", "n_eff"];

/// One per-seed sampler statistic entry written to a [`PilotReceipt`].
#[derive(Clone, Debug, PartialEq)]
pub struct PerSeedReceiptRow {
    /// Writing bead ref (e.g. `"BD-402.01"`, `"BD-402.02"`, or `"BD-402.04"`).
    pub bead: String,
    /// Non-journey `stage` naming the arm fixture (e.g. `"cg2-61/harmonic-oscillator-csvr"`).
    pub stage: String,
    /// Sampler identifier (e.g. `"Bussi-CSVR"` or `"MC-Barostat"`).
    pub sampler: String,
    /// Seed used for this run.
    pub seed: u64,
    /// Canonical §56.0 outcome (`"PASS"`, `"FAIL"`, `"PENDING"`).
    pub outcome: String,
    /// Optional canonical refusal code (`FCHEM-<AREA>-<CODE>`).
    pub refusal: Option<String>,
    /// Primary test statistic value (e.g., variance ratio or z-statistic or KS D).
    pub statistic: f64,
    /// Effective sample size computed strictly from measured autocorrelation (`BD-402.03`).
    pub n_eff: f64,
    /// Raw sample count `n`.
    pub n_raw: usize,
    /// Estimated integrated autocorrelation time `τ_int`.
    pub tau_int: f64,
    /// Test p-value.
    pub p_value: f64,
    /// Additional input digests (`b3:<64hex>`).
    pub extra_inputs: BTreeMap<String, String>,
    /// Elapsed milliseconds for this seed run.
    pub elapsed_ms: u64,
}

/// Complete multi-seed pilot receipt for one or more samplers at one [`ConventionVector`].
#[derive(Clone, Debug)]
pub struct PilotReceipt {
    /// Bead ref recorded on the receipt-header line (e.g., `"BD-402.04"`).
    pub receipt_bead: String,
    /// Stage label for the single receipt-header line carrying `convention` and `seeds` once.
    pub header_stage: String,
    /// Convention vector bound to this receipt (§17.1 `MdSystem.convention`).
    pub convention: ConventionVector,
    /// Ordered seed list recorded once per receipt.
    pub seeds: Vec<u64>,
    /// Per-seed rows (one per sampler × arm fixture × seed).
    pub rows: Vec<PerSeedReceiptRow>,
}

impl PilotReceipt {
    /// Render the complete JSON-lines receipt:
    /// - Line 1: receipt header (`journey: null`, `stage = header_stage`) carrying `convention`
    ///   and `seeds` once per receipt plus `sampler`, `seed`, `statistic`, and `n_eff` summary fields.
    /// - Lines 2..=N+1: one complete §56.0 line per `(sampler, arm_fixture, seed)`.
    #[must_use]
    pub fn render_jsonl(&self, started: Instant) -> String {
        let conv_json = self.convention.to_json();
        let conv_digest = self.convention.digest();
        let seeds_json = format!(
            "[{}]",
            self.seeds
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
        let seeds_digest = b3::digest(seeds_json.as_bytes());

        let mut lines = Vec::with_capacity(self.rows.len() + 1);

        // Single header line recording convention vector and seed list once per receipt.
        let mean_n_eff = if self.rows.is_empty() {
            0.0
        } else {
            self.rows.iter().map(|r| r.n_eff).sum::<f64>() / (self.rows.len() as f64)
        };
        let all_pass = self.rows.iter().all(|r| r.outcome == "PASS");
        let first_seed = self.seeds.first().copied().unwrap_or(0);
        let header_line = ProbeLogLine::new(&self.receipt_bead, &self.header_stage, started)
            .input("convention", conv_digest.clone())
            .input("seed_list", seeds_digest)
            .outcome(if all_pass { "PASS" } else { "FAIL" })
            .extra_raw("receipt_kind", json_str("pilot-receipt-header"))
            .extra_raw("convention", conv_json)
            .extra_raw("seeds", seeds_json)
            .extra_raw("sampler", json_str("pilot-receipt"))
            .extra_raw("seed", first_seed.to_string())
            .extra_raw("statistic", format!("{:.12}", self.rows.len() as f64))
            .extra_raw("n_eff", format!("{mean_n_eff:.6}"))
            .render();
        lines.push(header_line);

        for row in &self.rows {
            let mut pl = ProbeLogLine::new(&row.bead, &row.stage, started)
                .input("convention", conv_digest.clone())
                .input("seed", format!("seed:{}", row.seed))
                .outcome(&row.outcome);
            pl.elapsed_ms = row.elapsed_ms;
            if let Some(ref code) = row.refusal {
                pl = pl.refusal(code.clone());
            }
            for (k, v) in &row.extra_inputs {
                pl = pl.input(k.clone(), v.clone());
            }
            let rendered = pl
                .extra_raw("sampler", json_str(&row.sampler))
                .extra_raw("seed", row.seed.to_string())
                .extra_raw("statistic", format!("{:.12}", row.statistic))
                .extra_raw("n_eff", format!("{:.6}", row.n_eff))
                .extra_raw("n_raw", row.n_raw.to_string())
                .extra_raw("tau_int", format!("{:.6}", row.tau_int))
                .extra_raw("p_value", format!("{:.12}", row.p_value))
                .render();
            lines.push(rendered);
        }

        let mut out = lines.join("\n");
        out.push('\n');
        out
    }

    /// BLAKE3 digest (`b3:<64hex>`) of `jsonl`.
    #[must_use]
    pub fn digest_jsonl(jsonl: &str) -> String {
        b3::digest(jsonl.as_bytes())
    }
}

/// Receipt schema-check failure naming the exact offending line and missing/invalid field (`BD-402.04`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptSchemaError {
    /// 1-based line number (`0` for whole-receipt errors).
    pub line_number: usize,
    /// Name of the missing or invalid field.
    pub field: String,
    /// Human-readable diagnostic message.
    pub detail: String,
}

impl fmt::Display for ReceiptSchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "receipt schema failure at line {} field `{}`: {}",
            self.line_number, self.field, self.detail
        )
    }
}

impl std::error::Error for ReceiptSchemaError {}

/// Summary returned when [`validate_receipt_jsonl`] passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReceiptValidation {
    pub total_lines: usize,
    pub per_seed_lines: usize,
    pub convention_count: usize,
    pub seed_list_count: usize,
    pub blake3_digest: String,
}

/// Validate a pilot receipt JSON-lines payload against every `BD-402.04` and §56.0 requirement:
/// - Every line is a JSON object carrying all 15 §56.0 fields (`journey: null`, `colour: null`,
///   `grants: []`, non-empty `stage`, `crate: "w7-md-pilot"`) plus `sampler`, `seed`, `statistic`,
///   and `n_eff`.
/// - `convention` and `seeds` appear **exactly once** per receipt.
/// - On failure, prints the exact offending line number and missing/invalid field.
pub fn validate_receipt_jsonl(jsonl: &str) -> Result<ReceiptValidation, ReceiptSchemaError> {
    let raw_lines: Vec<&str> = jsonl.lines().filter(|l| !l.trim().is_empty()).collect();
    if raw_lines.is_empty() {
        return Err(ReceiptSchemaError {
            line_number: 0,
            field: "lines".to_owned(),
            detail: "receipt JSON-lines payload is empty".to_owned(),
        });
    }

    let mut convention_count = 0usize;
    let mut seed_list_count = 0usize;
    let mut per_seed_lines = 0usize;

    for (idx, line) in raw_lines.iter().enumerate() {
        let line_no = idx + 1;
        let fields = parse_top_level_json_object(line).map_err(|detail| ReceiptSchemaError {
            line_number: line_no,
            field: "<object>".to_owned(),
            detail,
        })?;

        for req in REQUIRED_SECTION_56_FIELDS {
            if !fields.contains_key(req) {
                return Err(ReceiptSchemaError {
                    line_number: line_no,
                    field: req.to_owned(),
                    detail: format!("missing required §56.0 field `{req}`"),
                });
            }
        }
        for req in REQUIRED_SAMPLER_FIELDS {
            if !fields.contains_key(req) {
                return Err(ReceiptSchemaError {
                    line_number: line_no,
                    field: req.to_owned(),
                    detail: format!("missing required BD-402.04 field `{req}`"),
                });
            }
        }

        if fields["journey"] != "null" {
            return Err(ReceiptSchemaError {
                line_number: line_no,
                field: "journey".to_owned(),
                detail: format!(
                    "non-journey probe receipt requires `journey: null`, found `{}`",
                    fields["journey"]
                ),
            });
        }
        if fields["colour"] != "null" {
            return Err(ReceiptSchemaError {
                line_number: line_no,
                field: "colour".to_owned(),
                detail: format!("probe receipt requires `colour: null`, found `{}`", fields["colour"]),
            });
        }
        if fields["grants"] != "[]" {
            return Err(ReceiptSchemaError {
                line_number: line_no,
                field: "grants".to_owned(),
                detail: format!("probe receipt requires `grants: []`, found `{}`", fields["grants"]),
            });
        }
        if fields["stage"] == "\"\"" || fields["stage"] == "null" {
            return Err(ReceiptSchemaError {
                line_number: line_no,
                field: "stage".to_owned(),
                detail: "stage must name the arm fixture".to_owned(),
            });
        }
        if fields["crate"] != "\"w7-md-pilot\"" {
            return Err(ReceiptSchemaError {
                line_number: line_no,
                field: "crate".to_owned(),
                detail: format!("expected crate `\"w7-md-pilot\"`, found `{}`", fields["crate"]),
            });
        }

        if fields.contains_key("convention") {
            convention_count += 1;
        }
        if fields.contains_key("seeds") {
            seed_list_count += 1;
        }
        if fields.get("receipt_kind").map(String::as_str) != Some("\"pilot-receipt-header\"") {
            per_seed_lines += 1;
        }
    }

    if convention_count != 1 {
        return Err(ReceiptSchemaError {
            line_number: 0,
            field: "convention".to_owned(),
            detail: format!("convention vector must be recorded exactly once per receipt, found {convention_count}"),
        });
    }
    if seed_list_count != 1 {
        return Err(ReceiptSchemaError {
            line_number: 0,
            field: "seeds".to_owned(),
            detail: format!("seed list must be recorded exactly once per receipt, found {seed_list_count}"),
        });
    }
    if per_seed_lines == 0 {
        return Err(ReceiptSchemaError {
            line_number: 0,
            field: "rows".to_owned(),
            detail: "receipt contains header only and zero per-seed lines".to_owned(),
        });
    }

    Ok(ReceiptValidation {
        total_lines: raw_lines.len(),
        per_seed_lines,
        convention_count,
        seed_list_count,
        blake3_digest: PilotReceipt::digest_jsonl(jsonl),
    })
}

/// Strip ONLY the four volatile runtime fields (`ts`, `run`, `elapsed_ms`, `budget`) from each
/// JSON-lines object so two receipts produced from the same seeds at one revision can be compared
/// byte-for-byte (`BD-402.04` metamorphic determinism property, per D1 Q-7).
pub fn strip_volatile_receipt_fields(jsonl: &str) -> Result<String, ReceiptSchemaError> {
    let mut out = String::new();
    for (idx, line) in jsonl.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let mut fields = parse_top_level_json_object(line).map_err(|detail| ReceiptSchemaError {
            line_number: idx + 1,
            field: "<object>".to_owned(),
            detail,
        })?;
        fields.remove("ts");
        fields.remove("run");
        fields.remove("elapsed_ms");
        fields.remove("budget");

        out.push('{');
        for (i, (k, v)) in fields.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&json_str(k));
            out.push(':');
            out.push_str(v);
        }
        out.push_str("}\n");
    }
    Ok(out)
}

/// Pure-std strict top-level JSON object field splitter (handles nested objects, arrays, and
/// escaped strings without external dependencies).
fn parse_top_level_json_object(line: &str) -> Result<BTreeMap<String, String>, String> {
    let bytes = line.trim().as_bytes();
    if bytes.len() < 2 || bytes[0] != b'{' || bytes[bytes.len() - 1] != b'}' {
        return Err("line is not a JSON object".to_owned());
    }
    let mut map = BTreeMap::new();
    let mut i = 1usize;
    let end = bytes.len() - 1;
    skip_ws(bytes, &mut i, end);
    while i < end {
        let key = parse_json_key(bytes, &mut i, end)?;
        skip_ws(bytes, &mut i, end);
        if i >= end || bytes[i] != b':' {
            return Err(format!("expected `:` after key `{key}`"));
        }
        i += 1;
        skip_ws(bytes, &mut i, end);
        let val_start = i;
        skip_json_value(bytes, &mut i, end)?;
        let val = std::str::from_utf8(&bytes[val_start..i])
            .map_err(|_| "non-UTF-8 JSON value".to_owned())?
            .trim()
            .to_owned();
        if map.insert(key.clone(), val).is_some() {
            return Err(format!("duplicate JSON key `{key}`"));
        }
        skip_ws(bytes, &mut i, end);
        if i < end {
            if bytes[i] != b',' {
                return Err(format!("expected `,` after key `{key}`"));
            }
            i += 1;
            skip_ws(bytes, &mut i, end);
            if i >= end {
                return Err("trailing comma in JSON object".to_owned());
            }
        }
    }
    Ok(map)
}

fn skip_ws(b: &[u8], i: &mut usize, end: usize) {
    while *i < end && matches!(b[*i], b' ' | b'\t' | b'\r' | b'\n') {
        *i += 1;
    }
}

fn parse_json_key(b: &[u8], i: &mut usize, end: usize) -> Result<String, String> {
    if *i >= end || b[*i] != b'"' {
        return Err("expected quoted JSON key".to_owned());
    }
    *i += 1;
    let start = *i;
    while *i < end {
        if b[*i] == b'\\' {
            if *i + 1 >= end {
                return Err("unterminated escape sequence in JSON key".to_owned());
            }
            *i += 2;
            continue;
        }
        if b[*i] == b'"' {
            let key = std::str::from_utf8(&b[start..*i])
                .map_err(|_| "non-UTF-8 key".to_owned())?
                .to_owned();
            *i += 1;
            return Ok(key);
        }
        *i += 1;
    }
    Err("unterminated JSON key string".to_owned())
}

fn skip_json_value(b: &[u8], i: &mut usize, end: usize) -> Result<(), String> {
    if *i >= end {
        return Err("missing JSON value".to_owned());
    }
    match b[*i] {
        b'"' => {
            *i += 1;
            while *i < end {
                if b[*i] == b'\\' {
                    if *i + 1 >= end {
                        return Err("unterminated escape sequence in JSON string".to_owned());
                    }
                    *i += 2;
                    continue;
                }
                if b[*i] == b'"' {
                    *i += 1;
                    return Ok(());
                }
                *i += 1;
            }
            Err("unterminated JSON string".to_owned())
        }
        b'{' | b'[' => {
            let mut depth = 0usize;
            let mut in_str = false;
            while *i < end {
                let c = b[*i];
                if in_str {
                    if c == b'\\' {
                        if *i + 1 >= end {
                            return Err("unterminated escape sequence in JSON container".to_owned());
                        }
                        *i += 2;
                        continue;
                    }
                    if c == b'"' {
                        in_str = false;
                    }
                } else {
                    match c {
                        b'"' => in_str = true,
                        b'{' | b'[' => depth += 1,
                        b'}' | b']' => {
                            depth -= 1;
                            if depth == 0 {
                                *i += 1;
                                return Ok(());
                            }
                        }
                        _ => {}
                    }
                }
                *i += 1;
            }
            Err("unterminated nested JSON container".to_owned())
        }
        _ => {
            let start = *i;
            while *i < end && !matches!(b[*i], b',' | b'}' | b']' | b' ' | b'\t' | b'\r' | b'\n') {
                *i += 1;
            }
            if *i == start {
                return Err("missing JSON value".to_owned());
            }
            Ok(())
        }
    }
}
