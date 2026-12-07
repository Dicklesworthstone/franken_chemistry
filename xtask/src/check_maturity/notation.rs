//! The ADR-014/ADR-017 notation lint (BD-024.03; plan §0.1 rule 3, §52.2 RISK-13, §54.14): times are "month n" or
//! "week n", and M0–M6 are phases, never months (M0 = months 0–2, M1 = 2–6, M2 = 6–12, M3 = 12–18, M4 = 18–24,
//! M5 = 24–30, M6 = 30–36).
//!
//! **Scope** (the bead's [U] default): `registries/*.toml`, `registries/capability-maturity.json`, every TOML, JSON,
//! JSON-lines, Markdown and TSV file under `data/journeys/` (hidden directories such as `.ee/` skipped; `.req` task
//! files have no keyed fields and are listed as not scanned) and `docs/delivery/*.md`.
//!
//! **Time fields** (the [U] default key list): a TOML or JSON key whose words include `date`, `due`, `deadline`,
//! `month` or `week` (plural forms too; words split at `_`, `-`, `.` and camelCase, so `candidate` and `updatedAt`
//! are not time keys), and every value nested under such a key; a Markdown or TSV column so headed; and the value
//! cell of a two-column `Field | Value` (or `Key | Value`) Markdown table whose field cell is so named, the
//! Markdown form of a keyed field. Prose, comments, fenced code and every other cell are never read.
//!
//! **Rules** for a time field's text holding an `M<n>` token (a capital `M` and digits, not inside a longer word or
//! id such as `MR47`, `SRM-QM` or `G-WEDGE-00`):
//! 1. `notation/m-phase-as-time`: the field states no time ("month n", "week n", a calendar date or a bare number),
//!    so the `M<n>` stands for the time: "M2" written for month 2.
//! 2. `notation/phase-month-mismatch`: the field states months, but none lies in the phase's ADR-017 range (`M2
//!    (month 2)`: M2 is months 6–12), or `M<n>` names no phase (n > 6). That is RISK-13's "Mn" for month n.
//!
//! A phase named beside a month it contains ("month 6, before the M2 coating-kinetics work"; "Month 4 (M1)")
//! passes: the time is the month, the token names a phase.

use std::path::Path;

use super::{Finding, Rule};
use crate::json::{JsonValue, parse_json};
use crate::registry_toml::{TomlValue, parse_toml};

/// ADR-017's phase table: `M<n>` → months `[lo, hi]`.
pub const PHASES: [(u32, u32); 7] = [
    (0, 2),
    (2, 6),
    (6, 12),
    (12, 18),
    (18, 24),
    (24, 30),
    (30, 36),
];

/// Words that make a key or column a time field.
pub const TIME_WORDS: [&str; 9] = [
    "date",
    "dates",
    "due",
    "deadline",
    "deadlines",
    "month",
    "months",
    "week",
    "weeks",
];

/// The scoped trees (for the scope log line).
pub const SCOPE_DIRS: [&str; 3] = ["registries/", "data/journeys/", "docs/delivery/"];

/// The words of a key or header: split at non-alphanumerics and lower→upper camelCase boundaries, lowercased.
#[must_use]
pub fn key_words(key: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in key.chars() {
        if !c.is_alphanumeric() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            prev_lower = false;
            continue;
        }
        if c.is_uppercase() && prev_lower && !cur.is_empty() {
            words.push(std::mem::take(&mut cur));
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
        cur.extend(c.to_lowercase());
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

/// True when a key or column header names a time.
#[must_use]
pub fn is_time_key(key: &str) -> bool {
    key_words(key)
        .iter()
        .any(|w| TIME_WORDS.contains(&w.as_str()))
}

/// The `M<n>` tokens of `s`: `("M2", 2)`.
#[must_use]
pub fn m_tokens(s: &str) -> Vec<(String, u32)> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let prev_ok = i == 0 || !(cs[i - 1].is_alphanumeric() || matches!(cs[i - 1], '_' | '-'));
        if cs[i] == 'M' && prev_ok {
            let mut j = i + 1;
            while j < cs.len() && cs[j].is_ascii_digit() {
                j += 1;
            }
            let next_ok = j == cs.len() || !(cs[j].is_alphanumeric() || cs[j] == '_');
            if j > i + 1 && next_ok {
                let digits: String = cs[i + 1..j].iter().collect();
                if let Ok(n) = digits.parse::<u32>() {
                    out.push((format!("M{digits}"), n));
                }
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn number_after(cs: &[char], mut j: usize) -> Option<(u32, usize)> {
    let start = j;
    while j < cs.len() && matches!(cs[j], ' ' | '\t' | '-' | '\u{a0}') {
        j += 1;
    }
    if j == start {
        return None;
    }
    let d0 = j;
    while j < cs.len() && cs[j].is_ascii_digit() {
        j += 1;
    }
    if j == d0 {
        return None;
    }
    cs[d0..j]
        .iter()
        .collect::<String>()
        .parse()
        .ok()
        .map(|n| (n, j))
}

/// The month intervals a text states: "month 6" → `(6, 6)`, "months 6–12" → `(6, 12)`, "month-2" → `(2, 2)`.
#[must_use]
pub fn stated_months(s: &str) -> Vec<(u32, u32)> {
    unit_numbers(s, "month")
}

fn unit_numbers(s: &str, unit: &str) -> Vec<(u32, u32)> {
    // The units are ASCII, so a one-to-one ASCII lowercasing keeps character positions.
    let lower: Vec<char> = s.chars().map(|c| c.to_ascii_lowercase()).collect();
    let u: Vec<char> = unit.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + u.len() <= lower.len() {
        let word_start = i == 0 || !lower[i - 1].is_alphanumeric();
        if word_start && lower[i..i + u.len()] == u[..] {
            let mut j = i + u.len();
            if j < lower.len() && lower[j] == 's' {
                j += 1;
            }
            if let Some((a, k)) = number_after(&lower, j) {
                let mut b = a;
                let mut m = k;
                while m < lower.len() && lower[m] == ' ' {
                    m += 1;
                }
                if m < lower.len() && matches!(lower[m], '–' | '—' | '-') {
                    let mut n = m + 1;
                    while n < lower.len() && lower[n] == ' ' {
                        n += 1;
                    }
                    let d0 = n;
                    while n < lower.len() && lower[n].is_ascii_digit() {
                        n += 1;
                    }
                    if n > d0
                        && let Ok(v) = lower[d0..n].iter().collect::<String>().parse::<u32>()
                    {
                        b = v;
                    }
                }
                out.push((a.min(b), a.max(b)));
                i = k;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn has_calendar_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.windows(10).any(|w| {
        w[..4].iter().all(u8::is_ascii_digit)
            && w[4] == b'-'
            && w[5..7].iter().all(u8::is_ascii_digit)
            && w[7] == b'-'
            && w[8..].iter().all(u8::is_ascii_digit)
    })
}

/// One notation hit in a time field's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeHit {
    /// The rule.
    pub rule: Rule,
    /// The token (`M2`).
    pub token: String,
    /// Why.
    pub detail: String,
}

fn phase_range(n: u32) -> Option<(u32, u32)> {
    usize::try_from(n).ok().and_then(|i| PHASES.get(i).copied())
}

/// Apply rules 1 and 2 to one time field's text.
#[must_use]
pub fn check_time_value(field: &str, value: &str) -> Vec<TimeHit> {
    let toks = m_tokens(value);
    if toks.is_empty() {
        return Vec::new();
    }
    let months = stated_months(value);
    let timed = !months.is_empty()
        || !unit_numbers(value, "week").is_empty()
        || has_calendar_date(value)
        || (!value.trim().is_empty() && value.trim().bytes().all(|b| b.is_ascii_digit()));
    let mut out = Vec::new();
    for (tok, n) in toks {
        let range = phase_range(n);
        let what = range.map_or_else(
            || format!("{tok} is not a phase (ADR-017 defines M0–M6)"),
            |(lo, hi)| format!("{tok} = months {lo}–{hi}"),
        );
        if !timed {
            out.push(TimeHit {
                rule: Rule::MPhaseAsTime,
                token: tok.clone(),
                detail: format!(
                    "`{tok}` in time field `{field}`, which states no month or week: M0–M6 are phases, never months \
                     (ADR-014, ADR-017; §0.1 rule 3); write \"month n\" or \"week n\" ({what})"
                ),
            });
            continue;
        }
        let Some((lo, hi)) = range else {
            out.push(TimeHit {
                rule: Rule::PhaseMonthMismatch,
                token: tok.clone(),
                detail: format!(
                    "`{tok}` in time field `{field}`: {what}, so it reads as month {n} (RISK-13); write \"month {n}\""
                ),
            });
            continue;
        };
        if !months.is_empty() && !months.iter().any(|(a, b)| *a <= hi && lo <= *b) {
            let stated: Vec<String> = months
                .iter()
                .map(|(a, b)| {
                    if a == b {
                        a.to_string()
                    } else {
                        format!("{a}–{b}")
                    }
                })
                .collect();
            out.push(TimeHit {
                rule: Rule::PhaseMonthMismatch,
                token: tok.clone(),
                detail: format!(
                    "`{tok}` in time field `{field}` beside month(s) {}: {what} (ADR-017), so the phase is being read \
                     as a month (RISK-13)",
                    stated.join(", ")
                ),
            });
        }
    }
    out
}

/// One file's scan.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileScan {
    /// Time fields read.
    pub time_fields: usize,
    /// Hits.
    pub findings: Vec<Finding>,
}

fn push_hits(scan: &mut FileScan, file: &str, line: usize, field: &str, value: &str) {
    scan.time_fields += 1;
    for h in check_time_value(field, value) {
        scan.findings.push(Finding {
            rule: h.rule,
            file: file.to_owned(),
            line,
            subject: format!("field `{field}` token `{}`", h.token),
            detail: h.detail,
        });
    }
}

/// The first line at or after the line declaring `key` that holds `token` (1-based; 0 when not found).
fn locate(text: &str, key: &str, token: &str) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    let declares = |l: &str| {
        let t = l.trim_start();
        let t = t.strip_prefix('"').unwrap_or(t);
        t.strip_prefix(key).is_some_and(|rest| {
            let rest = rest.strip_prefix('"').unwrap_or(rest).trim_start();
            rest.starts_with('=') || rest.starts_with(':')
        })
    };
    let from = lines.iter().position(|l| declares(l)).unwrap_or(0);
    lines
        .iter()
        .enumerate()
        .skip(from)
        .find(|(_, l)| l.contains(token))
        .map_or(0, |(i, _)| i + 1)
}

/// A keyed-document walk: the file's text and name, the JSON-lines line when there is one, and the scan so far.
struct Walk<'a> {
    text: &'a str,
    file: &'a str,
    line: Option<usize>,
    scan: FileScan,
}

impl Walk<'_> {
    fn string(&mut self, path: &str, key: &str, s: &str) {
        let line = self.line.unwrap_or_else(|| {
            m_tokens(s)
                .first()
                .map_or(0, |(t, _)| locate(self.text, key, t))
        });
        push_hits(&mut self.scan, self.file, line, path, s);
    }

    fn phase_label_string(&mut self, path: &str, key: &str, s: &str) {
        let trimmed = s.trim();
        let toks = m_tokens(trimmed);
        // Only exempt bare single-token phase labels (`"M0"`..`"M6"`). Prose such as `"by M2"` or `"M3 (months 1-3)"`
        // falls through to the full time-value checker so MPhaseAsTime / PhaseMonthMismatch catches it.
        if toks.len() != 1 || toks[0].0 != trimmed {
            self.string(path, key, s);
            return;
        }
        let (tok, n) = &toks[0];
        if phase_range(*n).is_none() {
            let line = self.line.unwrap_or_else(|| locate(self.text, key, tok));
            self.scan.findings.push(Finding {
                rule: Rule::PhaseMonthMismatch,
                file: self.file.to_owned(),
                line,
                subject: format!("field `{path}` token `{tok}`"),
                detail: format!(
                    "`{tok}` in phase field `{path}`: {tok} is not a phase (ADR-017 defines M0–M6)"
                ),
            });
        }
    }

    fn is_sibling_time_measure(key: &str) -> bool {
        if is_time_key(key) {
            return true;
        }
        key_words(key).iter().any(|w| {
            matches!(
                w.as_str(),
                "hour"
                    | "hours"
                    | "day"
                    | "days"
                    | "minute"
                    | "minutes"
                    | "second"
                    | "seconds"
                    | "year"
                    | "years"
                    | "ms"
            )
        })
    }

    fn toml(&mut self, v: &TomlValue, path: &str, key: &str, in_time: bool) {
        match v {
            TomlValue::Table(t) => {
                // Inside a table nested under a time key (e.g. `[[phase_deadline]]`), a child key literally named
                // `phase` names the ADR-017 phase (not a time) only when a sibling key carries a time/duration field
                // (e.g. `latest_close_hours`). Arbitrary integer siblings (like `id = 1`) never exempt `phase`,
                // non-bare prose like `"by M2"` still fails `MPhaseAsTime`, and `M7+` fails `PhaseMonthMismatch`.
                let has_sibling_time = t
                    .iter()
                    .any(|(sk, _)| sk != "phase" && Self::is_sibling_time_measure(sk));
                for (k, v) in t {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}.{k}")
                    };
                    if in_time && k == "phase" && has_sibling_time {
                        if let TomlValue::String(s) = v {
                            self.phase_label_string(&p, k, s);
                        }
                        continue;
                    }
                    self.toml(v, &p, k, in_time || is_time_key(k));
                }
            }
            TomlValue::Array(a) => {
                for v in a {
                    self.toml(v, path, key, in_time);
                }
            }
            TomlValue::String(s) if in_time => self.string(path, key, s),
            TomlValue::Integer(_) | TomlValue::Bool(_) | TomlValue::String(_) => {
                if in_time {
                    self.scan.time_fields += 1;
                }
            }
        }
    }

    fn json(&mut self, v: &JsonValue, path: &str, key: &str, in_time: bool) {
        match v {
            JsonValue::Object(o) => {
                let has_sibling_time = o
                    .iter()
                    .any(|(sk, _)| sk != "phase" && Self::is_sibling_time_measure(sk));
                for (k, v) in o {
                    let p = if path.is_empty() {
                        k.clone()
                    } else {
                        format!("{path}.{k}")
                    };
                    if in_time && k == "phase" && has_sibling_time {
                        if let JsonValue::String(s) = v {
                            self.phase_label_string(&p, k, s);
                        }
                        continue;
                    }
                    self.json(v, &p, k, in_time || is_time_key(k));
                }
            }
            JsonValue::Array(a) => {
                for v in a {
                    self.json(v, path, key, in_time);
                }
            }
            JsonValue::String(s) if in_time => self.string(path, key, s),
            _ => {
                if in_time {
                    self.scan.time_fields += 1;
                }
            }
        }
    }
}

/// Split a Markdown table row into trimmed cells: `|` inside a code span or escaped as `\|` does not split.
#[must_use]
pub fn split_cells(row: &str) -> Vec<String> {
    let t = row.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut in_code = false;
    let mut prev = '\0';
    for c in t.chars() {
        if c == '`' {
            in_code = !in_code;
        }
        if c == '|' && !in_code && prev != '\\' {
            cells.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(c);
        }
        prev = c;
    }
    if !cur.trim().is_empty() {
        cells.push(cur.trim().to_owned());
    }
    cells
}

fn is_separator(line: &str) -> bool {
    let t = line.trim();
    t.starts_with('|')
        && t.contains('-')
        && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ' | '\t'))
}

fn scan_markdown(file: &str, text: &str) -> FileScan {
    let mut scan = FileScan::default();
    let lines: Vec<&str> = text.lines().collect();
    let mut fence = false;
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
            i += 1;
            continue;
        }
        if fence || !t.starts_with('|') || i + 1 >= lines.len() || !is_separator(lines[i + 1]) {
            i += 1;
            continue;
        }
        let header = split_cells(t);
        let time_cols: Vec<usize> = header
            .iter()
            .enumerate()
            .filter(|(_, h)| is_time_key(h))
            .map(|(c, _)| c)
            .collect();
        let keyed = header.len() == 2
            && matches!(header[0].to_ascii_lowercase().as_str(), "field" | "key")
            && header[1].eq_ignore_ascii_case("value");
        let mut j = i + 2;
        while j < lines.len() && lines[j].trim_start().starts_with('|') {
            let cells = split_cells(lines[j]);
            for &c in &time_cols {
                if let Some(v) = cells.get(c) {
                    push_hits(&mut scan, file, j + 1, &header[c], v);
                }
            }
            if keyed && cells.len() >= 2 && is_time_key(&cells[0]) {
                push_hits(&mut scan, file, j + 1, &cells[0], &cells[1]);
            }
            j += 1;
        }
        i = j;
    }
    scan
}

fn scan_tsv(file: &str, text: &str) -> FileScan {
    let mut scan = FileScan::default();
    let mut header: Option<Vec<String>> = None;
    for (i, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cells: Vec<String> = line.split('\t').map(|c| c.trim().to_owned()).collect();
        match &header {
            None => header = Some(cells),
            Some(h) => {
                for (c, name) in h.iter().enumerate() {
                    if is_time_key(name)
                        && let Some(v) = cells.get(c)
                    {
                        push_hits(&mut scan, file, i + 1, name, v);
                    }
                }
            }
        }
    }
    scan
}

const NUM_TAG: char = '\u{E000}';

/// Quote every bare non-integer literal outside strings and comments (decimals, exponents, dates, times, in arrays
/// and inline tables too) as a tagged string, so BD-017's std TOML reader (integers only) reads the file. Line
/// numbers are kept. The notation rules read only strings; a tagged literal holds no `M<n>` token.
///
/// # Errors
/// The text already holds the reserved tag character.
pub fn quote_bare_literals(text: &str) -> Result<String, String> {
    if text.contains(NUM_TAG) {
        return Err("the text holds U+E000, which the reader reserves".to_owned());
    }
    let cs: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 64);
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '#' {
            while i < cs.len() && cs[i] != '\n' {
                out.push(cs[i]);
                i += 1;
            }
            continue;
        }
        if c == '"' || c == '\'' {
            let triple = i + 2 < cs.len() && cs[i + 1] == c && cs[i + 2] == c;
            let width = if triple { 3 } else { 1 };
            for _ in 0..width {
                out.push(c);
            }
            i += width;
            while i < cs.len() {
                if c == '"' && cs[i] == '\\' && i + 1 < cs.len() {
                    out.push(cs[i]);
                    out.push(cs[i + 1]);
                    i += 2;
                    continue;
                }
                if !triple && cs[i] == '\n' {
                    break;
                }
                if cs[i] == c && (!triple || (i + 2 < cs.len() && cs[i + 1] == c && cs[i + 2] == c))
                {
                    for _ in 0..width {
                        out.push(c);
                    }
                    i += width;
                    break;
                }
                out.push(cs[i]);
                i += 1;
            }
            continue;
        }
        let after_delim =
            i == 0 || matches!(cs[i - 1], ' ' | '\t' | '\n' | '\r' | '=' | '[' | ',' | '{');
        let numeric = c.is_ascii_digit()
            || (matches!(c, '+' | '-') && cs.get(i + 1).is_some_and(char::is_ascii_digit));
        if after_delim && numeric {
            let mut j = i;
            while j < cs.len()
                && (cs[j].is_ascii_alphanumeric() || matches!(cs[j], '_' | '.' | '+' | '-' | ':'))
            {
                j += 1;
            }
            let tok: String = cs[i..j].iter().collect();
            let digits = tok.trim_start_matches(['+', '-']);
            if digits.contains(['.', 'e', 'E', ':', '-', '+']) {
                out.push('"');
                out.push(NUM_TAG);
                out.push_str(&tok);
                out.push('"');
                i = j;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    Ok(out)
}

/// Scan one in-scope file by its extension.
///
/// # Errors
/// The file does not parse (the lint fails closed on it), or its format is not one the lint reads.
pub fn scan_file(file: &str, text: &str) -> Result<FileScan, String> {
    let ext = Path::new(file)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let mut w = Walk {
        text,
        file,
        line: None,
        scan: FileScan::default(),
    };
    let mut scan = match ext {
        "toml" => {
            let root = parse_toml(&quote_bare_literals(text)?)
                .map_err(|e| format!("TOML does not parse: {e}"))?;
            for (k, v) in &root {
                w.toml(v, k, k, is_time_key(k));
            }
            w.scan
        }
        "json" => {
            let root = parse_json(text).map_err(|e| format!("JSON does not parse: {e}"))?;
            w.json(&root, "", "", false);
            w.scan
        }
        "jsonl" => {
            for (i, line) in text.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let v = parse_json(line)
                    .map_err(|e| format!("JSON line {} does not parse: {e}", i + 1))?;
                w.line = Some(i + 1);
                w.json(&v, "", "", false);
            }
            w.scan
        }
        "md" => scan_markdown(file, text),
        "tsv" => scan_tsv(file, text),
        other => {
            return Err(format!(
                "`.{other}` is not a format the notation lint reads"
            ));
        }
    };
    scan.findings.sort();
    Ok(scan)
}

fn list_dir(root: &Path, rel: &str) -> Vec<String> {
    let Ok(rd) = std::fs::read_dir(root.join(rel)) else {
        return Vec::new();
    };
    let mut out: Vec<String> = rd
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().to_str().map(|n| format!("{rel}/{n}")))
        .collect();
    out.sort();
    out
}

fn walk_tree(root: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(root.join(rel)) else {
        return;
    };
    let mut entries: Vec<(String, bool)> = rd
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_owned();
            (!name.starts_with('.')).then(|| (format!("{rel}/{name}"), e.path().is_dir()))
        })
        .collect();
    entries.sort();
    for (p, dir) in entries {
        if dir {
            walk_tree(root, &p, out);
        } else {
            out.push(p);
        }
    }
}

/// The in-scope files (relative) and the files of the scoped trees left unscanned, with why.
pub type Scope = (Vec<String>, Vec<(String, String)>);

/// The in-scope files under `root` and the files of the scoped trees left unscanned (with why), both sorted.
///
/// # Errors
/// None of the three scoped trees exists under `root` (a wrong root would otherwise pass vacuously).
pub fn scope(root: &Path) -> Result<Scope, String> {
    if !SCOPE_DIRS
        .iter()
        .any(|d| root.join(d.trim_end_matches('/')).is_dir())
    {
        return Err(format!(
            "none of {SCOPE_DIRS:?} exists under `{}`: not a repository root",
            root.display()
        ));
    }
    let mut files = Vec::new();
    let mut skipped = Vec::new();
    for f in list_dir(root, "registries") {
        if f.ends_with(".toml") || f == super::level::REGISTRY_PATH {
            files.push(f);
        }
    }
    let mut journeys = Vec::new();
    walk_tree(root, "data/journeys", &mut journeys);
    for f in journeys {
        let ext = Path::new(&f)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_owned();
        if matches!(ext.as_str(), "toml" | "json" | "jsonl" | "md" | "tsv") {
            files.push(f);
        } else {
            skipped.push((f, format!("`.{ext}` has no keyed time fields")));
        }
    }
    for f in list_dir(root, "docs/delivery") {
        if f.ends_with(".md") {
            files.push(f);
        }
    }
    files.sort();
    files.dedup();
    Ok((files, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_words_split_on_separators_and_camel_case() {
        assert_eq!(
            key_words("latest_close_month"),
            vec!["latest", "close", "month"]
        );
        assert_eq!(key_words("dueDate"), vec!["due", "date"]);
        assert!(is_time_key("Deadline") && is_time_key("eval-date") && is_time_key("weeks"));
        for not in [
            "candidate",
            "updatedAt",
            "validated",
            "duration",
            "phase",
            "Default while unanswered",
        ] {
            assert!(!is_time_key(not), "{not}");
        }
    }

    #[test]
    fn m_tokens_skip_ids_and_words() {
        let toks: Vec<String> = m_tokens("M2, (M0) MR47 SRM-QM G-WEDGE-00 M2x OPEN-M3 M6.")
            .into_iter()
            .map(|(t, _)| t)
            .collect();
        assert_eq!(toks, vec!["M2", "M0", "M6"]);
    }

    #[test]
    fn months_and_ranges() {
        assert_eq!(
            stated_months("Month 6, months 6–12, the month-2 list"),
            vec![(6, 6), (6, 12), (2, 2)]
        );
        assert!(stated_months("a 36-month horizon").is_empty());
    }
}
