//! The std-only reader for the §48.13 subset of `fchem-gate-tolerances.toml` and for a statistical entry's OC record
//! (BD-060.01 step 1, BD-060.02; plan §48.13).
//!
//! The grammar is BD-017's [`crate::registry_toml`] plus decimal literals: `registry_toml` refuses floats, so a line of
//! the form `<bare key> = <decimal literal>` is first rewritten to a tagged string, parsed, and read back as an exact
//! [`Dec`]. A decimal anywhere else (an inline table, an array, a dotted key) is left alone, so the reader refuses it
//! (fail-closed). Field sets follow fchem-vv's reader (BD-058.03): a missing or unknown field is refused. Two optional
//! fields are this reader's own, for §48.13's scope rule: `sealed_design` and `monitor_segment` name the sealed design
//! or the running monitor segment that scores the gate ([U]: the plan names no field; fchem-vv's reader must admit them
//! before a committed entry uses them). A `numerical` entry may also carry `detection_floor` with `floor_evidence`
//! (FW-60.01), which both readers admit.

use std::collections::BTreeMap;
use std::fmt;

use super::bignum::Dec;
use crate::registry_toml::{TomlValue, parse_toml};

/// The schema line of the tolerance file.
pub const SCHEMA: &str = "franken-chemistry-gate-tolerances-v1";
/// The schema line of an OC record.
pub const OC_SCHEMA: &str = "franken-chemistry-oc-record-v1";

/// U+E000 (private use): BD-017's reader admits it in a string, and a tolerance file never holds it.
const TAG: &str = "\u{E000}dec:";

/// Rewrite `<key> = <decimal>` lines so BD-017's reader accepts them; refuses text that already holds the tag.
pub fn tag_decimals(text: &str) -> Result<String, String> {
    let lower = text.to_ascii_lowercase();
    if text.contains('\u{E000}') || lower.contains("\\ue000") || lower.contains("\\u0000e000") {
        return Err("the text holds U+E000, which the decimal reader reserves".to_owned());
    }
    let mut out = String::with_capacity(text.len() + 64);
    for line in text.split_inclusive('\n') {
        out.push_str(&tag_line(line));
    }
    Ok(out)
}

fn tag_line(line: &str) -> String {
    let lead = line.len() - line.trim_start_matches([' ', '\t']).len();
    let rest = &line[lead..];
    let key_len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-')
        .count();
    if key_len == 0 {
        return line.to_owned();
    }
    let after_key = &rest[key_len..];
    let ws1 = after_key.len() - after_key.trim_start_matches([' ', '\t']).len();
    let Some(after_eq) = after_key[ws1..].strip_prefix('=') else {
        return line.to_owned();
    };
    let ws2 = after_eq.len() - after_eq.trim_start_matches([' ', '\t']).len();
    let value_and_tail = &after_eq[ws2..];
    let vlen = value_and_tail
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'+' | b'-'))
        .count();
    let value = &value_and_tail[..vlen];
    let tail = &value_and_tail[vlen..];
    let numeric_start = value
        .trim_start_matches(['+', '-'])
        .bytes()
        .next()
        .is_some_and(|b| b.is_ascii_digit());
    let is_decimal = numeric_start && value.contains(['.', 'e', 'E']);
    let tail_ok = tail.trim_start_matches([' ', '\t']).is_empty()
        || tail
            .trim_start_matches([' ', '\t'])
            .starts_with(['#', '\n', '\r']);
    if !is_decimal || !tail_ok {
        return line.to_owned();
    }
    let head_len = line.len() - value_and_tail.len();
    format!("{}\"{TAG}{value}\"{tail}", &line[..head_len])
}

/// Parse with decimals tagged.
pub fn parse_with_decimals(text: &str) -> Result<BTreeMap<String, TomlValue>, String> {
    parse_toml(&tag_decimals(text)?).map_err(|e| e.to_string())
}

fn number(v: &TomlValue, what: &str) -> Result<Dec, String> {
    match v {
        TomlValue::Integer(i) if *i >= 0 => Ok(Dec::from_u64(i.unsigned_abs())),
        TomlValue::Integer(_) => Err(format!("{what} is negative")),
        TomlValue::String(s) => match s.strip_prefix(TAG) {
            Some(lit) => Dec::parse(lit).map_err(|e| format!("{what}: {e}")),
            None => Err(format!("{what} must be a number, not a string")),
        },
        _ => Err(format!("{what} must be a number")),
    }
}

fn integer(v: &TomlValue, what: &str) -> Result<u64, String> {
    match v {
        TomlValue::Integer(i) if *i >= 0 => Ok(i.unsigned_abs()),
        _ => Err(format!("{what} must be a non-negative integer")),
    }
}

fn string(v: &TomlValue, what: &str) -> Result<String, String> {
    match v.as_str() {
        Some(s) if !s.starts_with(TAG) && !s.trim().is_empty() => Ok(s.to_owned()),
        Some(_) => Err(format!("{what} must be a non-empty string")),
        None => Err(format!("{what} must be a string")),
    }
}

/// A table with its fields consumed one by one; leftovers are refused.
struct Fields<'a> {
    t: BTreeMap<&'a str, &'a TomlValue>,
    at: String,
}

impl<'a> Fields<'a> {
    fn new(t: &'a BTreeMap<String, TomlValue>, at: impl Into<String>) -> Fields<'a> {
        Fields {
            t: t.iter().map(|(k, v)| (k.as_str(), v)).collect(),
            at: at.into(),
        }
    }
    fn take(&mut self, k: &str) -> Result<&'a TomlValue, String> {
        self.t
            .remove(k)
            .ok_or_else(|| format!("{}: missing `{k}`", self.at))
    }
    fn opt(&mut self, k: &str) -> Option<&'a TomlValue> {
        self.t.remove(k)
    }
    fn what(&self, k: &str) -> String {
        format!("{}.{k}", self.at)
    }
    fn done(self) -> Result<(), String> {
        match self.t.keys().next() {
            Some(k) => Err(format!("{}: unknown field `{k}`", self.at)),
            None => Ok(()),
        }
    }
}

/// An entry key: a gate, and an arm for a per-arm entry.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryKey {
    /// The gate id.
    pub gate: String,
    /// The arm, for `[gate."<id>".arm."<arm>"]`.
    pub arm: Option<String>,
}

impl fmt::Display for EntryKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.arm {
            Some(a) => write!(f, "{}/{a}", self.gate),
            None => write!(f, "{}", self.gate),
        }
    }
}

/// One `history` row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub change: String,
    pub phase: String,
    pub bead: String,
    pub evidence: String,
}

/// An entry's acceptance region by semantics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Region {
    /// An identity that holds exactly; `bound` must be 0 and never changes.
    Exact { quantity: String, bound: Dec },
    /// A bound justified by a declared error enclosure.
    Numerical {
        quantity: String,
        bound: Dec,
        error_enclosure: Dec,
        honest_residual: Dec,
        planted_residual: Dec,
        margin_class: String,
        /// The smallest planted-defect magnitude the gate was seen to detect (FW-60.01).
        detection_floor: Option<Dec>,
        /// The test that measures `detection_floor`.
        floor_evidence: Option<String>,
    },
    /// A stochastic or empirical gate's acceptance region; its seed count lives in the OC record.
    Statistical { accept_max: u64, oc_record: String },
}

impl Region {
    /// `exact`, `numerical` or `statistical`.
    #[must_use]
    pub fn semantics(&self) -> &'static str {
        match self {
            Region::Exact { .. } => "exact",
            Region::Numerical { .. } => "numerical",
            Region::Statistical { .. } => "statistical",
        }
    }

    /// Canonical one-line text (digested into the log's `inputs`).
    #[must_use]
    pub fn canonical(&self) -> String {
        match self {
            Region::Exact { quantity, bound } => format!("exact quantity={quantity} bound={bound}"),
            Region::Numerical {
                quantity,
                bound,
                error_enclosure,
                honest_residual,
                planted_residual,
                margin_class,
                detection_floor,
                floor_evidence,
            } => {
                let floor = detection_floor
                    .as_ref()
                    .map(|f| format!(" detection_floor={f}"))
                    .unwrap_or_default();
                let evidence = floor_evidence
                    .as_ref()
                    .map(|e| format!(" floor_evidence={e}"))
                    .unwrap_or_default();
                format!(
                    "numerical quantity={quantity} bound={bound} error_enclosure={error_enclosure} \
                     honest_residual={honest_residual} planted_residual={planted_residual} margin_class={margin_class}\
                     {floor}{evidence}"
                )
            }
            Region::Statistical {
                accept_max,
                oc_record,
            } => {
                format!("statistical accept_max_honest_failures={accept_max} oc_record={oc_record}")
            }
        }
    }
}

/// One tolerance entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub region: Region,
    pub history: Vec<HistoryRow>,
    /// The sealed design that scores this gate, when one does (§48.13 scope).
    pub sealed_design: Option<String>,
    /// The running monitor segment that scores this gate, when one does (§48.13 scope).
    pub monitor_segment: Option<String>,
}

/// A parsed tolerance file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TolFile {
    pub entries: BTreeMap<EntryKey, Entry>,
    /// Top-level tables other than `gate` (a `TaskSpec` threshold is not an entry here; PD-454).
    pub foreign: Vec<String>,
}

fn history(v: &TomlValue, at: &str) -> Result<Vec<HistoryRow>, String> {
    let items = v
        .as_array()
        .ok_or_else(|| format!("{at}.history must be an array"))?;
    items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let t = it
                .as_table()
                .ok_or_else(|| format!("{at}.history[{i}] must be an inline table"))?;
            let mut f = Fields::new(t, format!("{at}.history[{i}]"));
            let row = HistoryRow {
                change: string(f.take("change")?, &f.what("change"))?,
                phase: string(f.take("phase")?, &f.what("phase"))?,
                bead: string(f.take("bead")?, &f.what("bead"))?,
                evidence: string(f.take("evidence")?, &f.what("evidence"))?,
            };
            f.done()?;
            Ok(row)
        })
        .collect()
}

fn entry(t: &BTreeMap<String, TomlValue>, at: &str) -> Result<Entry, String> {
    let mut f = Fields::new(t, at);
    let semantics = string(f.take("semantics")?, &f.what("semantics"))?;
    let region = match semantics.as_str() {
        "exact" => Region::Exact {
            quantity: string(f.take("quantity")?, &f.what("quantity"))?,
            bound: number(f.take("bound")?, &f.what("bound"))?,
        },
        "numerical" => Region::Numerical {
            quantity: string(f.take("quantity")?, &f.what("quantity"))?,
            bound: number(f.take("bound")?, &f.what("bound"))?,
            error_enclosure: number(f.take("error_enclosure")?, &f.what("error_enclosure"))?,
            honest_residual: number(f.take("honest_residual")?, &f.what("honest_residual"))?,
            planted_residual: number(f.take("planted_residual")?, &f.what("planted_residual"))?,
            margin_class: string(f.take("margin_class")?, &f.what("margin_class"))?,
            detection_floor: f
                .opt("detection_floor")
                .map(|v| number(v, &format!("{at}.detection_floor")))
                .transpose()?,
            floor_evidence: f
                .opt("floor_evidence")
                .map(|v| string(v, &format!("{at}.floor_evidence")))
                .transpose()?,
        },
        "statistical" => Region::Statistical {
            accept_max: integer(
                f.take("accept_max_honest_failures")?,
                &f.what("accept_max_honest_failures"),
            )?,
            oc_record: string(f.take("oc_record")?, &f.what("oc_record"))?,
        },
        other => return Err(format!("{at}: unknown semantics `{other}`")),
    };
    let history = history(f.take("history")?, at)?;
    let sealed_design = f
        .opt("sealed_design")
        .map(|v| string(v, &format!("{at}.sealed_design")))
        .transpose()?;
    let monitor_segment = f
        .opt("monitor_segment")
        .map(|v| string(v, &format!("{at}.monitor_segment")))
        .transpose()?;
    f.done()?;
    Ok(Entry {
        region,
        history,
        sealed_design,
        monitor_segment,
    })
}

impl TolFile {
    /// Parse a tolerance file.
    pub fn parse(text: &str) -> Result<TolFile, String> {
        let root = parse_with_decimals(text)?;
        if root.get("schema").and_then(TomlValue::as_str) != Some(SCHEMA) {
            return Err(format!("schema is not `{SCHEMA}`"));
        }
        let mut out = TolFile::default();
        for (k, v) in &root {
            match k.as_str() {
                "schema" => {}
                "gate" => {
                    let gates = v.as_table().ok_or("`gate` must be a table")?;
                    for (gate, gv) in gates {
                        let gt = gv
                            .as_table()
                            .ok_or_else(|| format!("gate.{gate:?} must be a table"))?;
                        let mut level: BTreeMap<String, TomlValue> = gt.clone();
                        if let Some(arms) = level.remove("arm") {
                            let arms = arms
                                .as_table()
                                .ok_or_else(|| format!("gate.{gate:?}.arm must be a table"))?;
                            for (arm, av) in arms {
                                let at = format!("gate.{gate:?}.arm.{arm:?}");
                                let t = av
                                    .as_table()
                                    .ok_or_else(|| format!("{at} must be a table"))?;
                                out.entries.insert(
                                    EntryKey {
                                        gate: gate.clone(),
                                        arm: Some(arm.clone()),
                                    },
                                    entry(t, &at)?,
                                );
                            }
                        }
                        if !level.is_empty() {
                            out.entries.insert(
                                EntryKey {
                                    gate: gate.clone(),
                                    arm: None,
                                },
                                entry(&level, &format!("gate.{gate:?}"))?,
                            );
                        }
                    }
                }
                other => out.foreign.push(other.to_owned()),
            }
        }
        Ok(out)
    }
}

/// A statistical entry's qualification record (§48.13: null and alternative OC, dependence, multiplicity; CGR-80).
///
/// [U]: the plan fixes no record format; this is the M0 format CGR-05 recomputes, superseded by BD-505's CGR-80 record
/// at M1. `false_rejection` and `detection` are the record's stated values, which CGR-05 recomputes exactly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OcRecord {
    pub gate: String,
    pub arm: Option<String>,
    pub seeds: u64,
    pub accept_max: u64,
    /// The registered false-failure rate of an honest gate.
    pub null_rate: Dec,
    /// The registered honest-pass characteristic: false rejection at most this.
    pub max_false_rejection: Dec,
    /// The stated false rejection.
    pub false_rejection: Dec,
    /// The power analysis: (alternative rate, minimum detection, stated detection), or `None` when absent.
    pub power: Option<(Dec, Dec, Dec)>,
    pub dependence: String,
    pub multiplicity: String,
}

impl OcRecord {
    /// Parse a record. A partial power analysis (some of `alternative_rate`, `min_detection`, `detection`) is refused.
    pub fn parse(text: &str) -> Result<OcRecord, String> {
        let root = parse_with_decimals(text)?;
        let mut f = Fields::new(&root, "oc_record");
        if f.take("schema")?.as_str() != Some(OC_SCHEMA) {
            return Err(format!("schema is not `{OC_SCHEMA}`"));
        }
        let gate = string(f.take("gate")?, "gate")?;
        let arm = f.opt("arm").map(|v| string(v, "arm")).transpose()?;
        let seeds = integer(f.take("seeds")?, "seeds")?;
        let accept_max = integer(
            f.take("accept_max_honest_failures")?,
            "accept_max_honest_failures",
        )?;
        let null_rate = number(f.take("null_rate")?, "null_rate")?;
        let max_false_rejection = number(f.take("max_false_rejection")?, "max_false_rejection")?;
        let false_rejection = number(f.take("false_rejection")?, "false_rejection")?;
        let alt = f
            .opt("alternative_rate")
            .map(|v| number(v, "alternative_rate"))
            .transpose()?;
        let min_det = f
            .opt("min_detection")
            .map(|v| number(v, "min_detection"))
            .transpose()?;
        let det = f
            .opt("detection")
            .map(|v| number(v, "detection"))
            .transpose()?;
        let power = match (alt, min_det, det) {
            (Some(a), Some(m), Some(d)) => Some((a, m, d)),
            (None, None, None) => None,
            _ => {
                return Err(
                    "a power analysis needs all of alternative_rate, min_detection and detection"
                        .to_owned(),
                );
            }
        };
        let dependence = string(f.take("dependence")?, "dependence")?;
        let multiplicity = string(f.take("multiplicity")?, "multiplicity")?;
        // Optional CGR-80 OC-record fields (BD-505.03): admitted without breaking M0 CGR-05 records.
        for opt_key in [
            "power",
            "planted_seeds",
            "accept_min_planted_detections",
            "alternative",
            "diagnostics",
            "equilibration",
            "start_states",
            "unsupported",
            "scaling_test_mode",
            "every_honest_run_must_pass",
        ] {
            let _ = f.opt(opt_key);
        }
        f.done()?;
        Ok(OcRecord {
            gate,
            arm,
            seeds,
            accept_max,
            null_rate,
            max_false_rejection,
            false_rejection,
            power,
            dependence,
            multiplicity,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimal_lines_are_tagged_and_other_lines_left_alone() {
        let t = "a = 1e-10   # c\nb = \"x 1.5\"\nc = 7\nd = true\n  e=0.25\nf = [0.5]\n";
        let tagged = tag_decimals(t).unwrap();
        assert!(tagged.contains("a = \"\u{E000}dec:1e-10\"   # c\n"));
        assert!(tagged.contains("b = \"x 1.5\"\n") && tagged.contains("c = 7\n"));
        assert!(tagged.contains("d = true\n") && tagged.contains("  e=\"\u{E000}dec:0.25\"\n"));
        assert!(
            tagged.contains("f = [0.5]\n"),
            "arrays stay untagged (refused)"
        );
        assert!(parse_with_decimals("f = [0.5]\n").is_err());
        assert!(tag_decimals("x = \"\\uE000dec:1\"\n").is_err());
        assert!(tag_decimals("x = \"\u{E000}dec:1\"\n").is_err());
    }

    #[test]
    fn the_committed_tolerance_file_parses() {
        let f = TolFile::parse(include_str!(
            "../../../crates/fchem-vv/fchem-gate-tolerances.toml"
        ))
        .expect("committed file");
        let cg1 = f
            .entries
            .get(&EntryKey {
                gate: "G-VV-CG1-02".into(),
                arm: None,
            })
            .expect("CG1-02 entry");
        match &cg1.region {
            Region::Numerical {
                bound,
                margin_class,
                ..
            } => {
                assert_eq!(*bound, Dec::parse("0.2").unwrap());
                assert_eq!(margin_class, "thin-margin");
            }
            other => panic!("{other:?}"),
        }
        assert!(f.foreign.is_empty());
    }
}
