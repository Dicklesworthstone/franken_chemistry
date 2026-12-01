//! The G-WEDGE-00 row 4 PolyMetriX harness (BD-039.01, BD-039.02; shared by BD-039.03 and BD-039.05).
//!
//! One code path: verify the pin (size and md5) before any record is read; read the CSV's one `PSMILES` column in
//! file order; per record, call `fchem-molgraph`'s reader once, take the `MoleculeId`, and build the repeat unit
//! through `fchem-polymer`'s PSMILES path; log exactly one §56.0 line per record. Nothing is repaired, retried or
//! skipped; a panic is caught per record and logged. The CSV scanner materialises only the `PSMILES` field of each
//! row: no other column (the Tg labels among them) is copied, parsed, logged or compared (INV-RUNG-07; R007).
//!
//! Outcome vocabulary: every line here has `journey` null, so LOG_SCHEMA allows only `PASS`, `PENDING`, `FAIL` and
//! `Unavailable`. A record line is `PASS` when the record got a typed verdict (`Parsed`, or `Refused` with a
//! registered `FCHEM-IO-*` code) and `FAIL` otherwise (`Panicked`, or a refusal without a registered code); the
//! verdict itself is the extra field `verdict`. A pin line is `PASS` when the check gave the expected verdict,
//! `Unavailable` when the pinned file is not configured; `verdict` holds `Evaluated`, `Refused` or (on the
//! `Unavailable` line, which is never evidence) `NotConfigured`.
#![allow(dead_code)]

use crate::md5::md5_hex;
use crate::support::{digest, git_rev, json_str, rfc3339_utc};
use fchem_molgraph::read_smiles;
use fchem_polymer::RepeatUnit;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// The environment variable that locates the pinned file (BD-039.01 step 2 default). A relative value is resolved
/// against the workspace root, so `cache/raw/polymetrix-15210035/<file>` works locally and on an rch worker.
pub const PIN_ENV: &str = "FCHEM_POLYMETRIX_15210035";
/// §33.2 and DR-X2-13: the published md5 and size of record 15210035's one file.
pub const PLAN_MD5: &str = "833ca70192089b0613b3292394b91c57";
pub const PLAN_SIZE: u64 = 5_296_460;
/// §33.2: 7,367 cleaned experimental Tg points (one record each).
pub const PLAN_RECORDS: usize = 7_367;
/// The PSMILES column, by its header name in the pinned file.
pub const PSMILES_COLUMN: &str = "PSMILES";

pub const STAGE_PIN: &str = "polymetrix-pin";
pub const STAGE_PARSE: &str = "g-wedge-00-row4-parse";
pub const STAGE_SUMMARY: &str = "g-wedge-00-row4-summary";
pub const STAGE_COMPARE: &str = "g-wedge-00-row4-compare";
pub const STAGE_SPOT: &str = "g-wedge-00-row4-spot-check";

/// The §29.6 IO row: the registered `FCHEM-IO-*` codes. A refused record must carry one of these.
pub const IO_ROW: [&str; 22] = [
    "FCHEM-IO-SMILES-SYNTAX",
    "FCHEM-IO-SMILES-VALENCE",
    "FCHEM-IO-SMILES-STEREO-AMBIG",
    "FCHEM-IO-SMARTS-UNSUPPORTED",
    "FCHEM-IO-BIGSMILES-DESC",
    "FCHEM-IO-SDF-V2000-OVERFLOW",
    "FCHEM-IO-SDF-QUERY-FEATURE",
    "FCHEM-IO-SDF-SGROUP-UNMAPPED",
    "FCHEM-IO-CIF-DISORDER",
    "FCHEM-IO-CIF-MISSING-SYMOPS",
    "FCHEM-IO-CIF-CELL-INVALID",
    "FCHEM-IO-XYZ-UNIT-AMBIG",
    "FCHEM-IO-XYZ-COLUMN-MISMATCH",
    "FCHEM-IO-XYZ-PBC-MISMATCH",
    "FCHEM-IO-OPTIMADE-LIC",
    "FCHEM-IO-OPTIMADE-DISORDER",
    "FCHEM-IO-CANTERA-UNSUPPORTED",
    "FCHEM-IO-VIEW-UNBOUND",
    "FCHEM-IO-ANALYTICAL-CONVENTION",
    "FCHEM-IO-MWD-INVALID",
    "FCHEM-IO-GRAPH-SIZE-CAP",
    "FCHEM-IO-FORMAT-SUBSET-UNSUPPORTED",
];

pub fn crate_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

pub fn workspace_root() -> PathBuf {
    crate_root().join("..").join("..")
}

pub fn fixture(name: &str) -> PathBuf {
    crate_root().join("tests").join("fixtures").join(name)
}

pub fn now_ts() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    rfc3339_utc(secs)
}

/// `FCHEM_RUN_ID` (no whitespace) with a suffix, else `local<suffix>`.
pub fn run_id(suffix: &str) -> String {
    let base = std::env::var("FCHEM_RUN_ID")
        .ok()
        .filter(|r| !r.is_empty() && !r.chars().any(char::is_whitespace))
        .unwrap_or_else(|| "local".to_owned());
    format!("{base}{suffix}")
}

/// Resident set size in MiB from `/proc/self/status` (Linux, where rch workers run); `None` elsewhere.
pub fn rss_mib() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kib: f64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / 1024.0)
}

/// The `budget` object and the `rss_measured` flag: wall seconds and RSS as measured, one core. Where RSS cannot be
/// measured the RULE 1.1 cap is written and `rss_measured` is false, so no line claims a measurement it lacks.
fn budget(started: Instant) -> (String, bool) {
    let wall = started.elapsed().as_secs_f64();
    let (rss, measured) = match rss_mib() {
        Some(mib) => (mib, true),
        None => (16_384.0, false),
    };
    (
        format!("{{\"wall_s\":{wall:.6},\"rss_mib\":{rss:.1},\"cores\":1}}"),
        measured,
    )
}

// ---------------------------------------------------------------------------------------------------------------
// The pin (BD-039.01).

/// The expected identity of the pinned file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    pub md5: String,
    pub size: u64,
}

impl Pin {
    pub fn plan() -> Self {
        Self {
            md5: PLAN_MD5.to_owned(),
            size: PLAN_SIZE,
        }
    }
}

/// `key = "value"` and `key = 123` lines of the committed pin record (comments and tables skipped).
pub fn pin_record_fields(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        // A quoted string ends at its closing quote; a bare value (an integer) ends at a comment, and its digit
        // separators are dropped.
        let value = match value.strip_prefix('"') {
            Some(rest) => rest
                .split_once('"')
                .map_or(rest, |(inner, _)| inner)
                .to_owned(),
            None => value
                .split_once('#')
                .map_or(value, |(v, _)| v)
                .trim()
                .replace('_', ""),
        };
        out.insert(key.trim().to_owned(), value);
    }
    out
}

pub const PIN_RECORD: &str = "polymetrix_15210035.pin.toml";

pub fn pin_record_text() -> String {
    std::fs::read_to_string(fixture(PIN_RECORD)).expect("the committed pin record")
}

/// The pin as the committed record states it.
pub fn pin_from_record() -> Pin {
    let fields = pin_record_fields(&pin_record_text());
    Pin {
        md5: fields.get("md5").cloned().expect("pin record md5"),
        size: fields
            .get("size_bytes")
            .and_then(|s| s.parse().ok())
            .expect("pin record size_bytes"),
    }
}

/// Why a pin check refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinFailure {
    Missing,
    Unreadable(String),
    Mismatch { found_md5: String, found_size: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinError {
    /// The path as configured (never resolved to an absolute local path in a log).
    pub path: String,
    pub expected: Pin,
    pub failure: PinFailure,
    /// BLAKE3 of the bytes checked, when there were any.
    pub blake3: Option<String>,
}

impl std::fmt::Display for PinError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (md5, size) = match &self.failure {
            PinFailure::Mismatch {
                found_md5,
                found_size,
            } => (found_md5.clone(), found_size.to_string()),
            PinFailure::Missing => ("none (file missing)".to_owned(), "none".to_owned()),
            PinFailure::Unreadable(e) => (format!("none (unreadable: {e})"), "none".to_owned()),
        };
        write!(
            f,
            "pin refused for {}: expected md5 {} size {} B; found md5 {md5} size {size} B",
            self.path, self.expected.md5, self.expected.size
        )
    }
}

/// The verified bytes.
#[derive(Clone, Debug)]
pub struct Pinned {
    pub path: String,
    pub bytes: Vec<u8>,
    pub md5: String,
    pub blake3: String,
}

/// Size, then md5, of bytes in memory: `Err((found_md5, found_size))` on any mismatch.
pub fn verify_bytes(bytes: &[u8], pin: &Pin) -> Result<String, (String, u64)> {
    let md5 = md5_hex(bytes);
    let size = bytes.len() as u64;
    if size == pin.size && md5 == pin.md5 {
        Ok(md5)
    } else {
        Err((md5, size))
    }
}

/// Verify the file at `path` (`label` is how logs name it). Nothing past this function sees bytes that fail.
pub fn verify_file(path: &Path, label: &str, pin: &Pin) -> Result<Pinned, PinError> {
    let error = |failure, blake3| PinError {
        path: label.to_owned(),
        expected: pin.clone(),
        failure,
        blake3,
    };
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(error(PinFailure::Missing, None));
        }
        Err(e) => return Err(error(PinFailure::Unreadable(e.to_string()), None)),
    };
    let blake3 = digest(&bytes);
    match verify_bytes(&bytes, pin) {
        Ok(md5) => Ok(Pinned {
            path: label.to_owned(),
            bytes,
            md5,
            blake3,
        }),
        Err((found_md5, found_size)) => Err(error(
            PinFailure::Mismatch {
                found_md5,
                found_size,
            },
            Some(blake3),
        )),
    }
}

/// Verify, then hand the bytes to `reader`; `reader` is never called when the pin refuses.
pub fn run_pinned<T>(
    path: &Path,
    label: &str,
    pin: &Pin,
    reader: impl FnOnce(&Pinned) -> T,
) -> Result<T, PinError> {
    let pinned = verify_file(path, label, pin)?;
    Ok(reader(&pinned))
}

/// The configured pinned file: `(resolved path, label)` from [`PIN_ENV`], or `None` when it is unset or empty.
pub fn pinned_path() -> Option<(PathBuf, String)> {
    let value = std::env::var(PIN_ENV)
        .ok()
        .filter(|v| !v.trim().is_empty())?;
    let given = PathBuf::from(&value);
    let resolved = if given.is_absolute() {
        given
    } else {
        workspace_root().join(given)
    };
    let label = if Path::new(&value).is_absolute() {
        format!("${PIN_ENV} (absolute path)")
    } else {
        value
    };
    Some((resolved, label))
}

/// One §56.0 line for a pin check.
#[allow(clippy::too_many_arguments)]
pub fn pin_line(
    bead: &str,
    run: &str,
    outcome: &str,
    verdict: &str,
    pin: &Pin,
    file_blake3: Option<&str>,
    found: Option<(&str, u64)>,
    path: &str,
    detail: &str,
    started: Instant,
) -> String {
    let mut inputs = format!(
        "\"pin_record\":\"b3:{}\"",
        digest(pin_record_text().as_bytes())
    );
    if let Some(b3) = file_blake3 {
        let _ = write!(inputs, ",\"file\":\"b3:{b3}\"");
    }
    let (budget, measured) = budget(started);
    let (found_md5, found_size) = match found {
        Some((md5, size)) => (json_str(md5), size.to_string()),
        None => ("null".to_owned(), "null".to_owned()),
    };
    format!(
        "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":null,\"stage\":{},\"crate\":\"fchem-polymer\",\"git_rev\":{},\"inputs\":{{{inputs}}},\"outcome\":{},\"refusal\":null,\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{budget},\"elapsed_ms\":{},\"verdict\":{},\"expected_md5\":{},\"expected_size\":{},\"found_md5\":{found_md5},\"found_size\":{found_size},\"path\":{},\"detail\":{},\"rss_measured\":{measured}}}",
        json_str(&now_ts()),
        json_str(run),
        json_str(bead),
        json_str(STAGE_PIN),
        json_str(&git_rev()),
        json_str(outcome),
        started.elapsed().as_millis(),
        json_str(verdict),
        json_str(&pin.md5),
        pin.size,
        json_str(path),
        json_str(detail),
    )
}

/// The pin line for an [`PinError`] (verdict `Refused`; `outcome` says whether that was expected).
pub fn pin_refused_line(
    bead: &str,
    run: &str,
    outcome: &str,
    error: &PinError,
    started: Instant,
) -> String {
    let found = match &error.failure {
        PinFailure::Mismatch {
            found_md5,
            found_size,
        } => Some((found_md5.as_str(), *found_size)),
        _ => None,
    };
    pin_line(
        bead,
        run,
        outcome,
        "Refused",
        &error.expected,
        error.blake3.as_deref(),
        found,
        &error.path,
        &error.to_string(),
        started,
    )
}

/// The line written where the pinned file is not configured (Q-10 default): `Unavailable`, never evidence.
pub fn pin_unconfigured_line(bead: &str, run: &str, started: Instant) -> String {
    pin_line(
        bead,
        run,
        "Unavailable",
        "NotConfigured",
        &Pin::plan(),
        None,
        None,
        &format!("${PIN_ENV}"),
        "pinned file not configured",
        started,
    )
}

// ---------------------------------------------------------------------------------------------------------------
// The CSV reader (std only, §47.1): RFC 4180 fields, quoted fields with `""`, LF or CRLF records.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// Zero or several header fields named `PSMILES`.
    NoPsmilesColumn { matches: usize },
    /// The bytes are not RFC 4180 CSV.
    Csv { line: usize, reason: String },
    /// A data row whose field count differs from the header's.
    Ragged {
        record: usize,
        fields: usize,
        header: usize,
    },
    /// A file whose record count differs from the plan's (OPEN-DATA-05: re-verify the record).
    Count { found: usize, expected: usize },
}

impl std::fmt::Display for RunError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::NoPsmilesColumn { matches } => write!(
                f,
                "run refused: {matches} header fields are named {PSMILES_COLUMN} (exactly one is needed)"
            ),
            RunError::Csv { line, reason } => write!(f, "run refused: CSV line {line}: {reason}"),
            RunError::Ragged {
                record,
                fields,
                header,
            } => write!(
                f,
                "run refused: record {record} has {fields} fields, the header {header}"
            ),
            RunError::Count { found, expected } => write!(
                f,
                "run refused: {found} records read, {expected} expected (OPEN-DATA-05: re-verify the record)"
            ),
        }
    }
}

/// The `PSMILES` field of every data row, in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsmilesColumn {
    pub column: usize,
    pub header_fields: usize,
    pub records: Vec<Vec<u8>>,
}

/// Scans one CSV row from `bytes[*at..]`, calling `keep(field_index, field_bytes)` only for wanted fields.
/// Returns the row's field count, or `None` at end of input.
fn scan_row(
    bytes: &[u8],
    at: &mut usize,
    line: &mut usize,
    want: &dyn Fn(usize) -> bool,
    keep: &mut dyn FnMut(usize, Vec<u8>),
) -> Result<Option<usize>, RunError> {
    if *at >= bytes.len() {
        return Ok(None);
    }
    let err = |line: usize, reason: &str| RunError::Csv {
        line,
        reason: reason.to_owned(),
    };
    let mut field = 0usize;
    loop {
        let wanted = want(field);
        let mut value = Vec::new();
        if bytes.get(*at) == Some(&b'"') {
            *at += 1;
            loop {
                match bytes.get(*at) {
                    None => return Err(err(*line, "unterminated quoted field")),
                    Some(b'"') if bytes.get(*at + 1) == Some(&b'"') => {
                        if wanted {
                            value.push(b'"');
                        }
                        *at += 2;
                    }
                    Some(b'"') => {
                        *at += 1;
                        break;
                    }
                    Some(&b) => {
                        if b == b'\n' {
                            *line += 1;
                        }
                        if wanted {
                            value.push(b);
                        }
                        *at += 1;
                    }
                }
            }
        } else {
            while let Some(&b) = bytes.get(*at) {
                if matches!(b, b',' | b'\n' | b'\r') {
                    break;
                }
                if b == b'"' {
                    return Err(err(*line, "a quote inside an unquoted field"));
                }
                if wanted {
                    value.push(b);
                }
                *at += 1;
            }
        }
        if wanted {
            keep(field, value);
        }
        field += 1;
        match bytes.get(*at) {
            Some(b',') => *at += 1,
            Some(b'\r') if bytes.get(*at + 1) == Some(&b'\n') => {
                *at += 2;
                *line += 1;
                return Ok(Some(field));
            }
            Some(b'\n') => {
                *at += 1;
                *line += 1;
                return Ok(Some(field));
            }
            None => return Ok(Some(field)),
            Some(_) => return Err(err(*line, "a closing quote not followed by a separator")),
        }
    }
}

/// Read the header, find exactly one `PSMILES` column, and keep that field of each data row. Every other field of
/// a data row is scanned for its quoting but never copied.
pub fn read_psmiles_column(bytes: &[u8]) -> Result<PsmilesColumn, RunError> {
    let mut at = 0usize;
    let mut line = 1usize;
    let mut header: Vec<Vec<u8>> = Vec::new();
    let header_fields = scan_row(bytes, &mut at, &mut line, &|_| true, &mut |_, v| {
        header.push(v)
    })?
    .unwrap_or(0);
    let matches: Vec<usize> = header
        .iter()
        .enumerate()
        .filter(|(_, name)| name.as_slice() == PSMILES_COLUMN.as_bytes())
        .map(|(i, _)| i)
        .collect();
    let &[column] = matches.as_slice() else {
        return Err(RunError::NoPsmilesColumn {
            matches: matches.len(),
        });
    };
    let mut records = Vec::new();
    loop {
        let mut kept = None;
        let Some(fields) = scan_row(bytes, &mut at, &mut line, &|i| i == column, &mut |_, v| {
            kept = Some(v)
        })?
        else {
            break;
        };
        if fields != header_fields {
            return Err(RunError::Ragged {
                record: records.len(),
                fields,
                header: header_fields,
            });
        }
        records.push(kept.expect("the PSMILES field is within the row"));
    }
    Ok(PsmilesColumn {
        column,
        header_fields,
        records,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// The per-record path (BD-039.02).

/// A record's verdict. `code` is `None` only for an untyped refusal, which the harness never produces (planted
/// variants in BD-039.03 do).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Parsed {
        molecule_id: String,
        unit_key: String,
    },
    Refused {
        code: Option<String>,
        crate_name: &'static str,
        reason: String,
    },
    Panicked {
        message: String,
    },
}

impl Verdict {
    pub fn name(&self) -> &'static str {
        match self {
            Verdict::Parsed { .. } => "Parsed",
            Verdict::Refused { .. } => "Refused",
            Verdict::Panicked { .. } => "Panicked",
        }
    }

    pub fn code(&self) -> Option<&str> {
        match self {
            Verdict::Refused { code, .. } => code.as_deref(),
            _ => None,
        }
    }

    /// Row 4's per-record criterion: a typed verdict and no panic.
    pub fn typed(&self) -> bool {
        match self {
            Verdict::Parsed { .. } => true,
            Verdict::Refused { code, .. } => code.as_deref().is_some_and(|c| IO_ROW.contains(&c)),
            Verdict::Panicked { .. } => false,
        }
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The text the reader is given: the field's bytes as UTF-8. The pinned file is ASCII; a non-UTF-8 field (only
/// ever a generated one) has its invalid sequences replaced by U+FFFD, which is non-ASCII, so the reader refuses it
/// `FCHEM-IO-SMILES-SYNTAX` exactly as it refuses the raw non-ASCII bytes. `input_blake3` is always over the raw
/// bytes.
pub fn record_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// The verdict of the parts of the path that run without a panic guard: reader, `MoleculeId`, PSMILES repeat unit.
fn parse_unguarded(text: &str) -> Verdict {
    let molecule = match read_smiles(text) {
        Ok(molecule) => molecule,
        Err(refusal) => {
            return Verdict::Refused {
                code: Some(refusal.code.as_str().to_owned()),
                crate_name: "fchem-molgraph",
                reason: refusal.to_string(),
            };
        }
    };
    let molecule_id = match molecule.id() {
        Ok(id) => id,
        Err(refusal) => {
            return Verdict::Refused {
                code: Some(refusal.code.as_str().to_owned()),
                crate_name: "fchem-molgraph",
                reason: refusal.to_string(),
            };
        }
    };
    match RepeatUnit::from_psmiles(molecule) {
        Ok(unit) => Verdict::Parsed {
            molecule_id: molecule_id.to_string(),
            unit_key: hex(&unit.key()),
        },
        Err(refusal) => Verdict::Refused {
            code: Some(refusal.code.as_str().to_owned()),
            crate_name: "fchem-polymer",
            reason: refusal.to_string(),
        },
    }
}

/// The per-record path: one reader call per record, a panic caught and returned as `Panicked`.
pub fn parse_record(bytes: &[u8]) -> Verdict {
    let text = record_text(bytes);
    match catch_unwind(AssertUnwindSafe(|| parse_unguarded(&text))) {
        Ok(verdict) => verdict,
        Err(payload) => Verdict::Panicked {
            message: payload
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "non-string panic payload".to_owned()),
        },
    }
}

/// What every line of one run shares.
#[derive(Clone, Debug)]
pub struct LineCtx {
    pub bead: &'static str,
    pub run: String,
    /// BLAKE3 hex of the file the records came from.
    pub file_blake3: String,
}

/// One §56.0 line for record `index`.
pub fn record_line(
    ctx: &LineCtx,
    index: usize,
    bytes: &[u8],
    verdict: &Verdict,
    started: Instant,
) -> String {
    let crate_name = match verdict {
        Verdict::Refused { crate_name, .. } => crate_name,
        _ => "fchem-polymer",
    };
    let outcome = if verdict.typed() { "PASS" } else { "FAIL" };
    let refusal = verdict.code().map_or("null".to_owned(), json_str);
    let extra = match verdict {
        Verdict::Parsed {
            molecule_id,
            unit_key,
        } => format!(
            ",\"molecule_id\":{},\"repeat_unit_key\":{}",
            json_str(molecule_id),
            json_str(unit_key)
        ),
        Verdict::Refused { reason, .. } => format!(",\"reason\":{}", json_str(reason)),
        Verdict::Panicked { message } => format!(",\"panic\":{}", json_str(message)),
    };
    let (budget, measured) = budget(started);
    format!(
        "{{\"ts\":{},\"run\":{},\"bead\":{},\"journey\":null,\"stage\":{},\"crate\":{},\"git_rev\":{},\"inputs\":{{\"file\":\"b3:{}\"}},\"outcome\":{},\"refusal\":{refusal},\"colour\":null,\"grants\":[],\"policy\":null,\"budget\":{budget},\"elapsed_ms\":{},\"record_index\":{index},\"input_blake3\":\"b3:{}\",\"verdict\":{}{extra},\"rss_measured\":{measured}}}",
        json_str(&now_ts()),
        json_str(&ctx.run),
        json_str(ctx.bead),
        json_str(STAGE_PARSE),
        json_str(crate_name),
        json_str(&git_rev()),
        ctx.file_blake3,
        json_str(outcome),
        started.elapsed().as_millis(),
        digest(bytes),
        json_str(verdict.name()),
    )
}

/// One run of the harness over `records` in file order: one line per record.
#[derive(Clone, Debug)]
pub struct HarnessRun {
    pub lines: Vec<String>,
    pub verdicts: Vec<Verdict>,
}

pub fn run_harness(ctx: &LineCtx, records: &[Vec<u8>]) -> HarnessRun {
    let mut lines = Vec::with_capacity(records.len());
    let mut verdicts = Vec::with_capacity(records.len());
    for (index, bytes) in records.iter().enumerate() {
        let started = Instant::now();
        let verdict = parse_record(bytes);
        lines.push(record_line(ctx, index, bytes, &verdict, started));
        verdicts.push(verdict);
    }
    HarnessRun { lines, verdicts }
}

/// Tallies of one run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub records: usize,
    pub parsed: usize,
    pub refused: usize,
    pub by_code: BTreeMap<String, usize>,
    /// Up to three record indexes per code.
    pub examples: BTreeMap<String, Vec<usize>>,
    pub untyped: usize,
    pub panicked: Vec<usize>,
}

pub fn tally(verdicts: &[Verdict]) -> Tally {
    let mut t = Tally {
        records: verdicts.len(),
        ..Tally::default()
    };
    for (index, verdict) in verdicts.iter().enumerate() {
        match verdict {
            Verdict::Parsed { .. } => t.parsed += 1,
            Verdict::Refused { code, .. } => {
                t.refused += 1;
                let key = code.clone().unwrap_or_else(|| "untyped".to_owned());
                if code.as_deref().is_none_or(|c| !IO_ROW.contains(&c)) {
                    t.untyped += 1;
                }
                *t.by_code.entry(key.clone()).or_default() += 1;
                let examples = t.examples.entry(key).or_default();
                if examples.len() < 3 {
                    examples.push(index);
                }
            }
            Verdict::Panicked { .. } => t.panicked.push(index),
        }
    }
    t
}

// ---------------------------------------------------------------------------------------------------------------
// The parse floor (BD-039.05): the committed gate record's parsed count, read at test time.

/// The committed G-WEDGE-00 row 4 gate record (workspace-relative).
pub const GATE_RECORD: &str = "docs/delivery/G-WEDGE-00-row4.parse.toml";

pub fn gate_record_text() -> Result<String, String> {
    std::fs::read_to_string(workspace_root().join(GATE_RECORD))
        .map_err(|e| format!("cannot read {GATE_RECORD}: {e}"))
}

/// `parsed` in the gate record's `[value]` table (not in a subtable such as `[value.refused_by_code]`, nor at top
/// level): the parsed count last recorded on purpose. A missing, repeated or non-integer value is an error.
pub fn recorded_parsed(text: &str) -> Result<usize, String> {
    let mut in_value = false;
    let mut found: Option<usize> = None;
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            in_value = line.split('#').next().unwrap_or("").trim() == "[value]";
            continue;
        }
        if !in_value {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "parsed" {
            continue;
        }
        let bare = value
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .replace('_', "");
        let count = bare.parse::<usize>().map_err(|_| {
            format!(
                "{GATE_RECORD}: [value] parsed {:?} is not a count",
                value.trim()
            )
        })?;
        if found.replace(count).is_some() {
            return Err(format!("{GATE_RECORD}: [value] parsed is given twice"));
        }
    }
    found.ok_or_else(|| format!("{GATE_RECORD}: no parsed count in its [value] table"))
}

/// The parse floor: fewer records parsed than the gate record holds fails; as many or more passes. §37.5 records a
/// TARGET miss; it does not let a parser regression hide.
pub fn check_parse_floor(parsed: usize, recorded: usize) -> Result<(), String> {
    if parsed >= recorded {
        Ok(())
    } else {
        Err(format!(
            "parse floor: {parsed} records parsed, below the {recorded} recorded in {GATE_RECORD}; a lower count must \
             be recorded in that file deliberately (§37.5 records a TARGET miss; it does not let a parser regression \
             hide)"
        ))
    }
}

// ---------------------------------------------------------------------------------------------------------------
// A minimal JSON value (std only) for the checks: they read lines, not the harness's memory.

#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(String),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

struct JsonParser<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl JsonParser<'_> {
    fn ws(&mut self) {
        while self
            .bytes
            .get(self.at)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        self.ws();
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected '{}' at byte {}", byte as char, self.at))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > 32 {
            return Err("nesting deeper than 32".to_owned());
        }
        self.ws();
        match self.bytes.get(self.at) {
            Some(b'{') => {
                self.at += 1;
                let mut fields = Vec::new();
                self.ws();
                if self.bytes.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Ok(Json::Obj(fields));
                }
                loop {
                    self.ws();
                    let key = self.string()?;
                    self.expect(b':')?;
                    let value = self.value(depth + 1)?;
                    if fields.iter().any(|(k, _)| *k == key) {
                        return Err(format!("duplicate key {key:?}"));
                    }
                    fields.push((key, value));
                    self.ws();
                    match self.bytes.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(Json::Obj(fields));
                        }
                        _ => return Err(format!("expected ',' or '}}' at byte {}", self.at)),
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.ws();
                if self.bytes.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Ok(Json::Arr(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.ws();
                    match self.bytes.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(Json::Arr(items));
                        }
                        _ => return Err(format!("expected ',' or ']' at byte {}", self.at)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') if self.bytes[self.at..].starts_with(b"true") => {
                self.at += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.bytes[self.at..].starts_with(b"false") => {
                self.at += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.bytes[self.at..].starts_with(b"null") => {
                self.at += 4;
                Ok(Json::Null)
            }
            Some(b'-' | b'0'..=b'9') => {
                let start = self.at;
                while self
                    .bytes
                    .get(self.at)
                    .is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                {
                    self.at += 1;
                }
                let raw = std::str::from_utf8(&self.bytes[start..self.at]).expect("ASCII");
                raw.parse::<f64>()
                    .map_err(|_| format!("bad number {raw:?}"))?;
                Ok(Json::Num(raw.to_owned()))
            }
            _ => Err(format!("unexpected byte at {}", self.at)),
        }
    }

    fn string(&mut self) -> Result<String, String> {
        if self.bytes.get(self.at) != Some(&b'"') {
            return Err(format!("expected a string at byte {}", self.at));
        }
        self.at += 1;
        let mut out = String::new();
        loop {
            let Some(&b) = self.bytes.get(self.at) else {
                return Err("unterminated string".to_owned());
            };
            self.at += 1;
            match b {
                b'"' => return Ok(out),
                b'\\' => {
                    let Some(&e) = self.bytes.get(self.at) else {
                        return Err("unterminated escape".to_owned());
                    };
                    self.at += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let unit = self.hex4()?;
                            let c = if (0xd800..0xdc00).contains(&unit) {
                                if self.bytes.get(self.at..self.at + 2) != Some(b"\\u") {
                                    return Err("lone high surrogate".to_owned());
                                }
                                self.at += 2;
                                let low = self.hex4()?;
                                if !(0xdc00..0xe000).contains(&low) {
                                    return Err("bad low surrogate".to_owned());
                                }
                                char::from_u32(0x10000 + ((unit - 0xd800) << 10) + (low - 0xdc00))
                            } else {
                                char::from_u32(unit)
                            };
                            out.push(c.ok_or("invalid \\u escape")?);
                        }
                        _ => return Err(format!("bad escape at byte {}", self.at)),
                    }
                }
                b if b < 0x20 => return Err("control byte in a string".to_owned()),
                _ => {
                    // Copy one UTF-8 sequence.
                    let start = self.at - 1;
                    let width = match b {
                        0x00..=0x7f => 1,
                        0xc0..=0xdf => 2,
                        0xe0..=0xef => 3,
                        _ => 4,
                    };
                    let end = (start + width).min(self.bytes.len());
                    let s =
                        std::str::from_utf8(&self.bytes[start..end]).map_err(|e| e.to_string())?;
                    out.push_str(s);
                    self.at = end;
                }
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let slice = self
            .bytes
            .get(self.at..self.at + 4)
            .ok_or("short \\u escape")?;
        let text = std::str::from_utf8(slice).map_err(|e| e.to_string())?;
        self.at += 4;
        u32::from_str_radix(text, 16).map_err(|e| e.to_string())
    }
}

impl Json {
    pub fn parse(text: &str) -> Result<Json, String> {
        let mut parser = JsonParser {
            bytes: text.as_bytes(),
            at: 0,
        };
        let value = parser.value(0)?;
        parser.ws();
        if parser.at != text.len() {
            return Err(format!("trailing bytes at {}", parser.at));
        }
        Ok(value)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Json::Num(raw) => raw.parse().ok(),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(raw) => raw.parse().ok(),
            _ => None,
        }
    }

    pub fn render(&self) -> String {
        match self {
            Json::Null => "null".to_owned(),
            Json::Bool(b) => b.to_string(),
            Json::Num(raw) => raw.clone(),
            Json::Str(s) => json_str(s),
            Json::Arr(items) => format!(
                "[{}]",
                items.iter().map(Json::render).collect::<Vec<_>>().join(",")
            ),
            Json::Obj(fields) => format!(
                "{{{}}}",
                fields
                    .iter()
                    .map(|(k, v)| format!("{}:{}", json_str(k), v.render()))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// LOG_SCHEMA (docs/delivery/LOG_SCHEMA.md), restated for the lines this harness writes. `git_rev` may be the
// `unrecorded` sentinel in a test run without `FCHEM_GIT_REV`; `cargo xtask check-log` rejects it on purpose.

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
const AREAS: [&str; 11] = [
    "CLM", "ID", "DUR", "RUNG", "GYM", "PROT", "IO", "WK", "NUM", "SUB", "DATA",
];

fn lower_hex(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn b3(s: &str) -> bool {
    s.strip_prefix("b3:").is_some_and(|h| lower_hex(h, 64))
}

/// Every LOG_SCHEMA rule `line` breaks.
pub fn schema_violations(line: &str) -> Vec<String> {
    let value = match Json::parse(line) {
        Ok(v) => v,
        Err(e) => return vec![format!("not JSON: {e}")],
    };
    let Json::Obj(_) = value else {
        return vec!["not an object".to_owned()];
    };
    let mut out = Vec::new();
    for field in REQUIRED {
        if value.get(field).is_none() {
            out.push(format!("missing {field}"));
        }
    }
    let ts_ok = value.get("ts").and_then(Json::as_str).is_some_and(|ts| {
        let b = ts.as_bytes();
        b.len() == 20
            && b[4] == b'-'
            && b[7] == b'-'
            && b[10] == b'T'
            && b[13] == b':'
            && b[16] == b':'
            && b[19] == b'Z'
    });
    if !ts_ok {
        out.push("ts".to_owned());
    }
    if !value
        .get("run")
        .and_then(Json::as_str)
        .is_some_and(|r| !r.is_empty() && !r.chars().any(|c| c.is_whitespace() || c.is_control()))
    {
        out.push("run".to_owned());
    }
    let bead_ok = value.get("bead").and_then(Json::as_str).is_some_and(|b| {
        b.strip_prefix("BD-").is_some_and(|rest| {
            let (a, c) = rest.split_once('.').unwrap_or((rest, "0"));
            !a.is_empty()
                && a.bytes().all(|x| x.is_ascii_digit())
                && !c.is_empty()
                && c.bytes().all(|x| x.is_ascii_digit())
        })
    });
    if !bead_ok {
        out.push("bead".to_owned());
    }
    if value.get("journey") != Some(&Json::Null) {
        out.push("journey must be null on these lines".to_owned());
    }
    if !value
        .get("stage")
        .and_then(Json::as_str)
        .is_some_and(|s| !s.is_empty())
    {
        out.push("stage".to_owned());
    }
    let crate_ok = match value.get("crate") {
        Some(Json::Null) => true,
        Some(Json::Str(c)) => {
            c.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
                && c.bytes()
                    .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-'))
        }
        _ => false,
    };
    if !crate_ok {
        out.push("crate".to_owned());
    }
    if !value
        .get("git_rev")
        .and_then(Json::as_str)
        .is_some_and(|r| lower_hex(r, 40) || r == "unrecorded")
    {
        out.push("git_rev".to_owned());
    }
    match value.get("inputs") {
        Some(Json::Obj(fields)) if !fields.is_empty() => {
            for (name, v) in fields {
                let ok = match v {
                    Json::Str(s) => b3(s) || (name == "seed" && s.starts_with("seed:")),
                    Json::Num(n) => name == "seed" && n.parse::<u64>().is_ok(),
                    _ => false,
                };
                if !ok {
                    out.push(format!("inputs.{name}"));
                }
            }
        }
        _ => out.push("inputs".to_owned()),
    }
    let outcome = value.get("outcome").and_then(Json::as_str);
    if !outcome.is_some_and(|o| ["PASS", "PENDING", "FAIL", "Unavailable"].contains(&o)) {
        out.push(format!("outcome {outcome:?}"));
    }
    match value.get("refusal") {
        Some(Json::Null) => {}
        Some(Json::Str(code)) => {
            let ok = code
                .strip_prefix("FCHEM-")
                .and_then(|rest| rest.split_once('-'))
                .is_some_and(|(area, tail)| AREAS.contains(&area) && !tail.is_empty());
            if !ok {
                out.push(format!("refusal {code}"));
            }
        }
        _ => out.push("refusal".to_owned()),
    }
    if value.get("colour") != Some(&Json::Null) {
        out.push("colour must be null (no claim)".to_owned());
    }
    if value.get("grants") != Some(&Json::Arr(Vec::new())) {
        out.push("grants must be []".to_owned());
    }
    if value.get("policy") != Some(&Json::Null) {
        out.push("policy must be null (no admission decision)".to_owned());
    }
    let budget = value.get("budget");
    let within = |key: &str, max: f64| {
        budget
            .and_then(|b| b.get(key))
            .and_then(Json::as_f64)
            .is_some_and(|n| n.is_finite() && (0.0..=max).contains(&n))
    };
    let cores_ok = budget
        .and_then(|b| b.get("cores"))
        .and_then(Json::as_u64)
        .is_some_and(|c| (1..=8).contains(&c));
    if !(within("wall_s", 3600.0) && within("rss_mib", 16_384.0) && cores_ok) {
        out.push("budget".to_owned());
    }
    if value.get("elapsed_ms").and_then(Json::as_u64).is_none() {
        out.push("elapsed_ms".to_owned());
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// The two checks (BD-039.03 step 1), shared with BD-039.05.

/// A line with `ts`, `run`, `elapsed_ms` and the measured `budget.wall_s` and `budget.rss_mib` removed (Q-7
/// default; `budget.cores` is kept), re-rendered.
pub fn comparison_form(line: &str) -> Result<String, String> {
    let Json::Obj(fields) = Json::parse(line)? else {
        return Err("not an object".to_owned());
    };
    let kept: Vec<(String, Json)> = fields
        .into_iter()
        .filter(|(k, _)| !matches!(k.as_str(), "ts" | "run" | "elapsed_ms"))
        .map(|(k, v)| match (k.as_str(), v) {
            ("budget", Json::Obj(inner)) => (
                k,
                Json::Obj(
                    inner
                        .into_iter()
                        .filter(|(b, _)| !matches!(b.as_str(), "wall_s" | "rss_mib"))
                        .collect(),
                ),
            ),
            (_, v) => (k, v),
        })
        .collect();
    Ok(Json::Obj(kept).render())
}

/// BLAKE3 over the comparison forms, one per line, each followed by `\n`.
pub fn run_digest(lines: &[String]) -> Result<String, String> {
    let mut text = String::new();
    for line in lines {
        text.push_str(&comparison_form(line)?);
        text.push('\n');
    }
    Ok(digest(text.as_bytes()))
}

/// BLAKE3 of the log text as written (lines joined by `\n`, trailing `\n`).
pub fn log_digest(lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    digest(text.as_bytes())
}

/// What the run comparison found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompareDefect {
    /// The first record index at which the runs differ (the position when a line has no index).
    pub first_index: usize,
    pub detail: String,
}

/// The run comparison: both runs' comparison forms must be byte-identical. Returns the shared digest.
pub fn compare_runs(a: &[String], b: &[String]) -> Result<String, CompareDefect> {
    let form = |line: &String, position: usize| {
        comparison_form(line).map_err(|e| CompareDefect {
            first_index: position,
            detail: format!("line {position} is not a log line: {e}"),
        })
    };
    for (position, (left, right)) in a.iter().zip(b).enumerate() {
        let (l, r) = (form(left, position)?, form(right, position)?);
        if l != r {
            let index = Json::parse(left)
                .ok()
                .and_then(|v| v.get("record_index").and_then(Json::as_u64))
                .map_or(position, |i| i as usize);
            return Err(CompareDefect {
                first_index: index,
                detail: format!("runs differ at record index {index}:\n  run A {l}\n  run B {r}"),
            });
        }
    }
    if a.len() != b.len() {
        let index = a.len().min(b.len());
        return Err(CompareDefect {
            first_index: index,
            detail: format!(
                "runs differ in length ({} and {} lines); the first unmatched record index is {index}",
                a.len(),
                b.len()
            ),
        });
    }
    run_digest(a).map_err(|e| CompareDefect {
        first_index: 0,
        detail: e,
    })
}

/// What the typed-count check found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CountDefect {
    /// Fewer or more lines than records read.
    Count { records: usize, lines: usize },
    /// A line that is not this record's line, is untyped, panicked, or disagrees with the reader.
    Line { position: usize, detail: String },
}

impl std::fmt::Display for CountDefect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CountDefect::Count { records, lines } => write!(
                f,
                "count identity fails: {records} records read, {lines} lines (parsed + refused must equal records read)"
            ),
            CountDefect::Line { position, detail } => write!(f, "line {position}: {detail}"),
        }
    }
}

/// The typed-count check: one line per record in order, each typed (`Parsed`, or `Refused` with a registered
/// `FCHEM-IO-*` code), and each line's verdict, code and ids equal to the reader's own verdict on that record,
/// recomputed here. Returns `(parsed, refused)`.
pub fn typed_count(records: &[Vec<u8>], lines: &[String]) -> Result<(usize, usize), CountDefect> {
    if records.len() != lines.len() {
        return Err(CountDefect::Count {
            records: records.len(),
            lines: lines.len(),
        });
    }
    let (mut parsed, mut refused) = (0, 0);
    for (position, (bytes, line)) in records.iter().zip(lines).enumerate() {
        let bad = |detail: String| CountDefect::Line { position, detail };
        let value = Json::parse(line).map_err(|e| bad(format!("not JSON: {e}")))?;
        if value.get("record_index").and_then(Json::as_u64) != Some(position as u64) {
            return Err(bad("record_index is not the line's position".to_owned()));
        }
        if value.get("input_blake3").and_then(Json::as_str)
            != Some(format!("b3:{}", digest(bytes)).as_str())
        {
            return Err(bad("input_blake3 is not this record's digest".to_owned()));
        }
        let said = value.get("verdict").and_then(Json::as_str).unwrap_or("");
        let code = value.get("refusal").and_then(Json::as_str);
        match said {
            "Parsed" if code.is_none() => parsed += 1,
            "Refused" if code.is_some_and(|c| IO_ROW.contains(&c)) => refused += 1,
            "Refused" => {
                return Err(bad(format!(
                    "refused without a registered FCHEM-IO-* code (refusal {code:?})"
                )));
            }
            "Panicked" => return Err(bad("the record panicked".to_owned())),
            other => return Err(bad(format!("verdict {other:?} with refusal {code:?}"))),
        }
        let truth = parse_record(bytes);
        let agrees = match &truth {
            Verdict::Parsed {
                molecule_id,
                unit_key,
            } => {
                said == "Parsed"
                    && value.get("molecule_id").and_then(Json::as_str) == Some(molecule_id.as_str())
                    && value.get("repeat_unit_key").and_then(Json::as_str)
                        == Some(unit_key.as_str())
            }
            Verdict::Refused {
                code: truth_code, ..
            } => said == "Refused" && code == truth_code.as_deref(),
            Verdict::Panicked { .. } => false,
        };
        if !agrees {
            return Err(bad(format!(
                "the line says {said} ({code:?}); the reader gives {} ({:?}) on this record",
                truth.name(),
                truth.code()
            )));
        }
    }
    Ok((parsed, refused))
}

/// Write `lines` to `<CARGO_TARGET_TMPDIR>/<name>` and print each; returns the log's BLAKE3.
pub fn emit(name: &str, lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        println!("{line}");
        text.push_str(line);
        text.push('\n');
    }
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, text.as_bytes()).expect("write the log file");
    let digest = digest(text.as_bytes());
    println!("log {name} lines {} blake3 {digest}", lines.len());
    digest
}

// ---------------------------------------------------------------------------------------------------------------
// Conformance read-back (§48.2) for the G-WEDGE-00 row 4 arms this bead writes into CONTRACT.md.

/// The row `| <gate> | <planted defect> | <planted tests> | <honest tests> |` must exist, its planted-defect cell
/// must name each of `defect_words`, and every `file::function` it names must be a `#[test]` under `tests/`.
pub fn conformance_read_back(
    contract: &str,
    gate: &str,
    defect_words: &[&str],
) -> Result<(), String> {
    let section = contract
        .split("## Conformance tests")
        .nth(1)
        .ok_or("no ## Conformance tests section")?;
    let section = section.split("\n## ").next().unwrap_or(section);
    let row = section
        .lines()
        .find(|line| line.starts_with(&format!("| {gate} |")))
        .ok_or_else(|| format!("no conformance row for {gate}"))?;
    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    if cells.len() < 6 {
        return Err(format!(
            "{gate}: the row needs gate, defect, planted and honest cells"
        ));
    }
    for word in defect_words {
        if !cells[2].contains(word) {
            return Err(format!(
                "{gate}: the planted-defect cell does not name {word:?}"
            ));
        }
    }
    for column in [3, 4] {
        let names: Vec<&str> = cells[column].split('`').skip(1).step_by(2).collect();
        if names.is_empty() {
            return Err(format!("{gate}: column {column} names no test"));
        }
        for name in names {
            let (file, function) = name
                .split_once("::")
                .ok_or_else(|| format!("{gate}: {name} is not file::function"))?;
            let text =
                std::fs::read_to_string(crate_root().join("tests").join(format!("{file}.rs")))
                    .map_err(|_| format!("{gate}: tests/{file}.rs does not exist"))?;
            if !text.contains(&format!("#[test]\nfn {function}(")) {
                return Err(format!(
                    "{gate}: tests/{file}.rs has no #[test] fn {function}"
                ));
            }
            if text.contains(&format!("#[ignore]\nfn {function}("))
                || text.contains(&format!("#[test]\n#[ignore]\nfn {function}("))
            {
                return Err(format!("{gate}: {name} is ignored"));
            }
        }
    }
    Ok(())
}

pub fn contract_text() -> String {
    std::fs::read_to_string(crate_root().join("CONTRACT.md")).expect("CONTRACT.md")
}
