//! `fchem score`: a sealed forecast against observations that came after the seal (FW-78.04).
//!
//! The interval score is `fchem_vv::gauntlet::scores`. This module checks that the forecast is the sealed one, that the
//! observations are of the same quantity and arrived later, and that the registered rule fits the prediction.
//!
//! The root digest of a seal covers each row's file, digest, family, lead and status, and nothing else. So which entry and
//! arm a forecast has is read from the sealed files of its lead, not from the seal. The digest joins those five texts with
//! tabs and line ends, so a text that holds one of these could pass for two rows. Such a seal is refused.
//!
//! The forecasts of one entry can register different rules, and those scores have different scales. So each forecast gets
//! its registered score, and also the interval score at one common level if it contains that level.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use fchem_elements::Rational;
use fchem_elements::codec::document_hash;
use fchem_vv::gauntlet::scores::{ScoreRefusal, interval_score};
use fchem_vv::gauntlet::toml::{self, Value as Toml};

use crate::envelope::{Outcome, Refused};
use crate::json::{self, Value};
use crate::sources::{Sources, unread};

pub(crate) const USAGE: &str = "fchem score FORECAST.json OBSERVATIONS.toml SEAL.toml";

/// No witness mechanism is admitted (UA-16), so no score of this build says anything stronger.
const LABEL: &str = "Estimated, sealed-scored (unwitnessed)";
const GRID_RULE: &str = "WeightedIntervalScore";
const INTERVAL_RULE: &str = "IntervalWinklerScore";
/// The level of the comparison, as numerator and denominator.
const COMMON: (i128, i128) = (9, 10);

const REPRESENTATION: &str = "FCHEM-GYM-SCORE-REPRESENTATION";
const TARGET: &str = "FCHEM-GYM-SCORING-TARGET";
const PRESEAL: &str = "FCHEM-GYM-PRESEAL-INGEST";
const NO_NULL: &str = "FCHEM-GYM-NULL-MISSING";
const NULLS: [&str; 2] = ["NULL-0", "NULL-1"];
/// Witness statuses declared by `fchem.forecast-registration.v1` and `fchem.fw78-forecast-seal.v1`.
const WITNESS_STATUSES: [&str; 2] = ["unwitnessed", "external_timestamp"];
/// Units of quantities that are never below zero, so an observation below zero in one of them is a slip.
/// A unit that is not here, such as J/kg or Pa, may carry a sign.
const NEVER_NEGATIVE: [(&str, &str); 9] = [
    ("K", "a temperature in kelvin"),
    ("kg/m^3", "a density"),
    ("g/cm^3", "a density"),
    ("mol/m^3", "a concentration"),
    ("W/(m*K)", "a thermal conductivity"),
    ("W/(m K)", "a thermal conductivity"),
    ("J/(kg*K)", "a heat capacity"),
    ("J/(kg K)", "a heat capacity"),
    ("s", "a time"),
];
/// What a forecast says about its own use of the data. Each must be false.
const WITHOUT_THE_DATA: [&str; 4] = [
    "threat.raw_data_retrieved",
    "threat.in_calibration_set",
    "threat.in_fw50_pack",
    "threat.in_lab_notebook",
];

fn representation(what: impl Into<String>) -> Refused {
    Refused::typed(
        REPRESENTATION,
        what,
        "Score a quantile grid with WeightedIntervalScore and a central interval with IntervalWinklerScore.",
    )
}

fn other_target(what: impl Into<String>) -> Refused {
    Refused::typed(
        TARGET,
        what,
        "Score observations of the quantity, method and unit that the forecast registered.",
    )
}

fn preseal(what: impl Into<String>) -> Refused {
    Refused::typed(
        PRESEAL,
        what,
        "Score a forecast that was sealed before the observations arrived.",
    )
}

fn malformed(path: &str, why: impl std::fmt::Display) -> Refused {
    Refused::usage(format!("{path}: {why}"), format!("Usage: {USAGE}"))
}

fn check_label(path: &str, field: &str, text: &str) -> Result<(), Refused> {
    if text.is_empty() || text.trim() != text {
        return Err(malformed(
            path,
            format!("{field} must be nonempty without leading or trailing whitespace"),
        ));
    }
    Ok(())
}

fn check_printable_label(path: &str, field: &str, text: &str) -> Result<(), Refused> {
    check_label(path, field, text)?;
    // An invisible suffix on every arm can defeat exact-label checks.
    // Keep printable Unicode such as µm and °C, literal quotes and interior spaces.
    // An interior no-break space is part of the exact unit label. Only the negative
    // observation guard treats it as a word separator like an ASCII space.
    if text.chars().any(|c| {
        // Some joiners, fillers and variation selectors are printable. Keep
        // this set aligned with INVISIBLE_UNIT_CHAR in FW-78/seal.py.
        matches!(
            c,
            '\u{34f}' | '\u{115f}' | '\u{1160}' | '\u{17b4}' | '\u{17b5}'
                | '\u{180b}'..='\u{180d}' | '\u{180f}' | '\u{2800}' | '\u{3164}'
                | '\u{fe00}'..='\u{fe0f}' | '\u{ffa0}' | '\u{e0100}'..='\u{e01ef}'
        ) || (c != '\u{a0}' && !c.is_ascii_graphic() && !c.escape_debug().eq([c]))
    }) {
        return Err(malformed(path, format!("{field} must be printable")));
    }
    Ok(())
}

fn check_method_key(path: &str, field: &str, key: &str) -> Result<(), Refused> {
    if key.is_empty() || key.contains(char::is_whitespace) {
        return Err(malformed(
            path,
            format!("{field} must be a nonempty method key without whitespace"),
        ));
    }
    check_printable_label(path, field, key)
}

fn scoring(error: ScoreRefusal) -> Refused {
    match error.code {
        Some(code) => Refused::typed(code, error.reason, error.repair),
        None => representation(error.reason),
    }
}

fn read<'a>(path: &str, sources: &'a Sources) -> Result<&'a str, Refused> {
    sources.text(path).map_err(|e| malformed(path, e))
}

fn blake3(text: &str) -> String {
    format!("b3:{}", document_hash(text.as_bytes()).to_hex())
}

/// Keep the submitted decimal exact until the score needs a distance.
/// A ratio is valid Rational syntax, but is not a plain decimal here.
fn number(text: &str) -> Option<Rational> {
    if text.contains('/') {
        return None;
    }
    text.parse().ok()
}

/// `2026-12-22T10:32:33Z`. Two instants in this one form compare as text.
fn is_instant(text: &str) -> bool {
    let shaped = text.len() == 20
        && text.bytes().zip(b"0000-00-00T00:00:00Z").all(|(c, form)| {
            if *form == b'0' {
                c.is_ascii_digit()
            } else {
                c == *form
            }
        });
    if !shaped {
        return false;
    }
    let Ok(year) = text[..4].parse::<u16>() else {
        return false;
    };
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    let last = match &text[5..7] {
        "01" | "03" | "05" | "07" | "08" | "10" | "12" => "31",
        "04" | "06" | "09" | "11" => "30",
        "02" if leap => "29",
        "02" => "28",
        _ => return false,
    };
    ("01"..=last).contains(&&text[8..10])
        && &text[11..13] <= "23"
        && &text[14..16] <= "59"
        && &text[17..19] <= "59"
}

/// What a forecast predicts.
#[derive(Clone, Debug, PartialEq)]
pub enum Prediction {
    /// Quantiles by level, lowest first.
    Grid(Vec<(Rational, Rational)>),
    /// A central interval.
    Interval {
        level: Rational,
        lo: Rational,
        hi: Rational,
    },
}

fn float(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}

fn nonfinite_score() -> Refused {
    Refused::typed(
        "FCHEM-NUM-NONFINITE",
        "the score or one of its inputs is not finite",
        "Use finite observations and forecasts in units that keep the score finite.",
    )
}

fn finite_score(value: f64) -> Result<f64, Refused> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(nonfinite_score())
    }
}

/// Round only after subtraction. Two decimal readings can be distinct even
/// when both would convert to the same binary64.
fn distance(a: Rational, b: Rational) -> Result<f64, Refused> {
    Ok(float(a.checked_sub(b)?).abs())
}

fn nearest<T: Copy + PartialOrd>(lo: T, hi: T, y: T) -> T {
    if y < lo {
        lo
    } else if y > hi {
        hi
    } else {
        y
    }
}

/// Form the miss probability before rounding. At level 0.999999999999999998,
/// subtracting the rounded level from one would lose the entire tail.
fn central_score(lo: Rational, hi: Rational, level: Rational, y: Rational) -> Result<f64, Refused> {
    if lo > hi {
        return Err(representation(format!("interval lo ({lo}) > hi ({hi})")));
    }
    if !(Rational::ZERO < level && level < Rational::ONE) {
        return Err(representation(
            "the interval level must be strictly between 0 and 1",
        ));
    }
    let width = distance(hi, lo)?;
    let miss = distance(y, nearest(lo, hi, y))?;
    let alpha = float(Rational::ONE.checked_sub(level)?);
    let nominal = float(level);
    if 1.0 - nominal == alpha {
        // Translation and reflection leave the score invariant. Put the
        // miss below zero so the scorer retains its distance from the interval.
        return finite_score(
            interval_score(0.0, width, nominal, -miss)
                .map_err(scoring)?
                .score,
        );
    }
    // Same Winkler rule when the binary64 level cannot convey this alpha.
    finite_score(width + (2.0 / alpha) * miss)
}

/// The weighted interval score of a quantile grid (plan §10.2): the mean of twice the quantile losses.
///
/// # Errors
/// `FCHEM-GYM-SCORE-REPRESENTATION` when the levels are not the median and pairs around it, or the quantiles cross.
/// `FCHEM-NUM-NONFINITE` when an input or the result is nonfinite.
pub fn weighted_interval_score(grid: &[(Rational, f64)], y: f64) -> Result<f64, Refused> {
    if !y.is_finite() || grid.iter().any(|(_, value)| !value.is_finite()) {
        return Err(nonfinite_score());
    }
    grid_score(grid, y, |a, b| Ok((a - b).abs()))
}

fn grid_score<T: Copy + PartialOrd>(
    grid: &[(Rational, T)],
    y: T,
    gap: impl Fn(T, T) -> Result<f64, Refused>,
) -> Result<f64, Refused> {
    let paired = |(low, high): (&(Rational, T), &(Rational, T))| {
        low.0
            .checked_add(high.0)
            .is_ok_and(|sum| sum == Rational::ONE)
    };
    if grid.len().is_multiple_of(2) || !grid.iter().zip(grid.iter().rev()).all(paired) {
        return Err(representation(
            "the quantile levels are not the median and pairs around it",
        ));
    }
    if grid[0].0 <= Rational::ZERO {
        return Err(representation(
            "quantile levels must be strictly between 0 and 1",
        ));
    }
    if !grid.is_sorted_by(|a, b| a.0 < b.0 && a.1 <= b.1) {
        return Err(representation(
            "the quantile levels do not increase, or the quantiles cross. No registered repair is applied here",
        ));
    }
    let pairs = grid.len() / 2;
    let mut sum = 0.5 * gap(y, grid[pairs].1)?;
    for k in 0..pairs {
        let (low, high) = (grid[k], grid[grid.len() - 1 - k]);
        // q times the Winkler score at coverage 1 - 2q. Cancel q against
        // the miss penalty analytically, even for a vanishingly small tail.
        sum += float(low.0) * gap(high.1, low.1)? + gap(y, nearest(low.1, high.1, y))?;
    }
    finite_score(sum / (pairs as f64 + 0.5))
}

impl Prediction {
    /// The score under the rule that the forecast registered. Any other rule is refused.
    fn registered(&self, rule: &str, y: Rational) -> Result<f64, Refused> {
        match self {
            Self::Grid(grid) if rule == GRID_RULE => grid_score(grid, y, distance),
            Self::Interval { level, lo, hi } if rule == INTERVAL_RULE => {
                central_score(*lo, *hi, *level, y)
            }
            Self::Grid(_) => Err(representation(format!(
                "{rule} is not a proper score of a quantile grid. A finite set of quantiles does not fix a distribution."
            ))),
            Self::Interval { .. } => Err(representation(format!(
                "{rule} is not a proper score of a central interval"
            ))),
        }
    }

    /// The central interval at the common level, if the prediction contains it.
    fn common(&self) -> Result<Option<(Rational, Rational)>, Refused> {
        let level = Rational::new(COMMON.0, COMMON.1)?;
        Ok(match self {
            Self::Interval { level: own, lo, hi } => (*own == level).then_some((*lo, *hi)),
            Self::Grid(grid) => {
                let tail = Rational::ONE
                    .checked_sub(level)?
                    .checked_div(Rational::integer(2))?;
                let at = |wanted: Rational| {
                    let found = grid.iter().find(|(level, _)| *level == wanted);
                    found.map(|(_, value)| *value)
                };
                at(tail).zip(at(Rational::ONE.checked_sub(tail)?))
            }
        })
    }
}

/// One row of a seal.
struct Row {
    file: String,
    blake3: String,
    family: String,
    lead: String,
    entry: String,
    arm: String,
    post_access: bool,
}

struct Seal {
    fw78: bool,
    sealed_at: String,
    root: String,
    witness: String,
    rows: Vec<Row>,
}

/// Text entries of a TOML table, by key.
struct Texts<'a>(&'a str, &'a [(String, Toml)]);

impl Texts<'_> {
    fn text(&self, key: &str) -> Result<String, Refused> {
        match self.1.iter().find(|(name, _)| name == key) {
            Some((_, Toml::Str(text))) if text.contains(char::is_control) => Err(malformed(
                self.0,
                format!("its entry {key:?} holds a control character"),
            )),
            Some((_, Toml::Str(text))) => Ok(text.clone()),
            Some(_) => Err(Refused::usage(
                format!("{}: its entry {key:?} is not in quotes", self.0),
                format!("Write {key} = \"...\", with the quotes."),
            )),
            None => Err(malformed(
                self.0,
                format!("it has no text entry {key:?} where one is due"),
            )),
        }
    }

    /// Refuse a misspelled key, which would otherwise be ignored.
    fn only(&self, known: &[&str]) -> Result<(), Refused> {
        match self
            .1
            .iter()
            .find(|(name, _)| !known.contains(&name.as_str()))
        {
            Some((name, _)) => Err(malformed(self.0, format!("unknown entry {name:?}"))),
            None => Ok(()),
        }
    }
}

impl Seal {
    fn read(path: &str, sources: &Sources) -> Result<Self, Refused> {
        let document = toml::parse(read(path, sources)?).map_err(|e| malformed(path, e))?;
        let root = Texts(path, &document.root);
        if root.text("schema")? != "fchem.fw78-forecast-seal.v1" {
            return Err(malformed(path, "it is not a forecast seal"));
        }
        let mut lines = Vec::new();
        let mut rows = Vec::new();
        let mut post_access = 0;
        for table in &document.tables {
            if !table.array || table.path != ["row"] {
                return Err(malformed(path, "it holds a table other than [[row]]"));
            }
            let row = Texts(path, &table.entries);
            let [file, digest, family, lead, status] =
                ["file", "blake3", "family", "lead_id", "status"].map(|key| row.text(key));
            let (file, digest, family, lead, status) = (file?, digest?, family?, lead?, status?);
            if file.is_empty() || matches!(file.as_str(), "." | "..") || file.contains(['/', '\\'])
            {
                return Err(malformed(
                    path,
                    format!("invalid seal file name {file:?}; a seal names files without folders"),
                ));
            }
            let entry = row.text("entry_id")?;
            check_printable_label(path, "entry_id", &entry)?;
            check_printable_label(path, "family", &family)?;
            check_printable_label(path, "lead_id", &lead)?;
            if lead.contains(char::is_whitespace) {
                return Err(malformed(path, "lead_id must not contain whitespace"));
            }
            lines.push(format!("{file}\t{digest}\t{family}\t{lead}\t{status}\n"));
            let post = match status.as_str() {
                "pre-access" => false,
                "post-access" => true,
                _ => {
                    return Err(malformed(
                        path,
                        format!("invalid status {status:?} for {file}"),
                    ));
                }
            };
            post_access += usize::from(post);
            let mark = row
                .1
                .iter()
                .find(|(key, _)| key == "excluded_from_sealed_scoring");
            let Some((_, Toml::Bool(excluded))) = mark else {
                return Err(malformed(
                    path,
                    format!("it does not say whether {file} is excluded_from_sealed_scoring"),
                ));
            };
            if *excluded != post {
                return Err(preseal(format!(
                    "{path}: {file} has status {status} but excluded_from_sealed_scoring = {excluded}"
                )));
            }
            rows.push(Row {
                post_access: post,
                file,
                blake3: digest,
                family,
                lead,
                entry,
                arm: row.text("arm")?,
            });
        }
        // Borrow the completed rows so uniqueness checks neither clone the
        // two keys nor rescan the whole prefix for each forecast.
        let mut files = BTreeSet::new();
        let mut digests = BTreeSet::new();
        let mut access = BTreeMap::new();
        for row in &rows {
            // A reply applies to the lead at the time of this seal. Changing
            // the entry or the arm cannot make that reply unseen again.
            if let Some(post) = access.insert(&row.lead, row.post_access)
                && post != row.post_access
            {
                return Err(preseal(format!(
                    "{path}: lead_id {:?} has both pre-access and post-access status",
                    row.lead
                )));
            }
            if !files.insert(&row.file) {
                return Err(malformed(
                    path,
                    format!("two seal rows name the same file {:?}", row.file),
                ));
            }
            if !digests.insert(&row.blake3) {
                return Err(malformed(
                    path,
                    format!("two seal rows carry the same digest {:?}", row.blake3),
                ));
            }
        }
        // The lines begin with the file name, so this is the order of the seal's own root digest.
        lines.sort();
        let recorded = root.text("root_digest")?;
        if blake3(&lines.concat()) != recorded {
            return Err(preseal(format!(
                "{path}: its rows do not give its root digest, so it changed after it was made"
            )));
        }
        let sealed_at = root.text("sealed_at")?;
        if !is_instant(&sealed_at) {
            return Err(malformed(
                path,
                "sealed_at must be a valid UTC date and time like 2026-12-22T10:32:33Z",
            ));
        }
        let witness = root.text("witness_status")?;
        if !WITNESS_STATUSES.contains(&witness.as_str()) {
            return Err(malformed(
                path,
                format!(
                    "invalid witness_status {witness:?}; expected \"unwitnessed\" or \"external_timestamp\""
                ),
            ));
        }
        // Minimal seals omit these summaries. They are outside the row digest.
        if document.root.iter().any(|(k, _)| k == "label") && root.text("label")? != LABEL {
            return Err(other_target(format!(
                "{path}: seal label differs from {LABEL:?}"
            )));
        }
        for (key, expected) in [
            ("body_count", rows.len()),
            ("post_access_count", post_access),
        ] {
            if let Some((_, value)) = document.root.iter().find(|(k, _)| k == key)
                && !matches!(value, Toml::Int(n) if usize::try_from(*n).ok() == Some(expected))
            {
                return Err(malformed(
                    path,
                    format!("{key} does not match the seal rows (expected {expected})"),
                ));
            }
        }
        Ok(Self {
            fw78: document
                .root
                .iter()
                .any(|(k, v)| k == "bead" && matches!(v, Toml::Str(s) if s == "FW-78.03")),
            sealed_at,
            root: recorded,
            witness,
            rows,
        })
    }
}

/// A sealed file whose bytes are the sealed ones.
struct Sealed<'a> {
    row: &'a Row,
    path: String,
    body: Value,
}

impl<'a> Sealed<'a> {
    /// Read the file of one row. The seal names it with its digest, so another file under its name is refused.
    fn read(path: &str, row: &'a Row) -> Result<Self, Refused> {
        let text = Sources::text_with_digest(Path::new(path), &row.blake3)
            .map_err(|why| unread(path, &why, "Repair it, or name an intact copy."))?;
        let text = text.ok_or_else(|| {
            preseal(format!(
                "{path} is not the file that the seal lists as {}",
                row.file
            ))
        })?;
        Self::parse(path, &text, row)
    }

    fn parse(path: &str, text: &str, row: &'a Row) -> Result<Self, Refused> {
        let sealed = Self {
            row,
            path: path.to_owned(),
            body: Value::parse(text).map_err(|e| malformed(path, e))?,
        };
        if sealed.text("schema")? != "fchem.forecast-registration.v1" {
            return Err(malformed(path, "it is not a forecast registration"));
        }
        let listed = [
            ("entry_id", &row.entry),
            ("arm", &row.arm),
            ("family", &row.family),
            ("resolution.lead_id", &row.lead),
        ];
        for (at, listed) in listed {
            if sealed.text(at)? != listed {
                return Err(preseal(format!(
                    "the seal and {path} differ in {at}, so the seal changed after it was made"
                )));
            }
        }
        Ok(sealed)
    }

    fn text(&self, at: &str) -> Result<&str, Refused> {
        let text = self.body.at(at).and_then(Value::as_str);
        text.ok_or_else(|| malformed(&self.path, format!("it has no text at {at}")))
    }

    fn method_key(&self, at: &str) -> Result<&str, Refused> {
        let key = self.text(at)?;
        check_method_key(&self.path, at, key)?;
        Ok(key)
    }

    fn nonempty_text(&self, at: &str) -> Result<&str, Refused> {
        let text = self.text(at)?;
        if text.trim().is_empty() {
            return Err(malformed(&self.path, format!("{at} must be nonempty text")));
        }
        Ok(text)
    }

    fn optional_nonempty_text(&self, at: &str) -> Result<Option<String>, Refused> {
        match self.body.at(at) {
            None => Ok(None),
            Some(Value::Text(text)) if !text.trim().is_empty() => Ok(Some(text.clone())),
            Some(_) => Err(malformed(&self.path, format!("{at} must be nonempty text"))),
        }
    }

    fn nullable_nonempty_text(&self, at: &str) -> Result<Option<String>, Refused> {
        match self.body.at(at) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Text(text)) if !text.trim().is_empty() => Ok(Some(text.clone())),
            Some(_) => Err(malformed(
                &self.path,
                format!("{at} must be null or nonempty text"),
            )),
        }
    }

    fn nonempty_text_array(&self, at: &str) -> Result<Vec<String>, Refused> {
        let Some(Value::Array(items)) = self.body.at(at) else {
            return Err(malformed(
                &self.path,
                format!("{at} must be a nonempty array of nonempty text"),
            ));
        };
        if items.is_empty() {
            return Err(malformed(
                &self.path,
                format!("{at} must be a nonempty array of nonempty text"),
            ));
        }
        items
            .iter()
            .map(|item| match item {
                Value::Text(text) if !text.trim().is_empty() => Ok(text.clone()),
                _ => Err(malformed(
                    &self.path,
                    format!("{at} must be a nonempty array of nonempty text"),
                )),
            })
            .collect()
    }

    fn optional_text_array(&self, at: &str) -> Result<Option<Vec<String>>, Refused> {
        match self.body.at(at) {
            None => Ok(None),
            Some(_) => self.nonempty_text_array(at).map(Some),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Guarantee {
    scope: String,
    selection_policy: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Commitment {
    mode: String,
    requests_status_at_forecast: String,
    witness_status: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Missingness {
    mode: String,
    target_population: String,
    excluded_if_author_omits: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ResolutionExtra {
    doi: Option<String>,
    report_seal: Option<String>,
    dependence_group_id: Option<String>,
    protocol_id: Option<String>,
    censoring_rule: Option<String>,
    specimen_nonces: Option<Vec<String>>,
}

/// A sealed forecast that may be scored.
struct Forecast<'a> {
    sealed: Sealed<'a>,
    method: String,
    unit: String,
    target_class: String,
    observation_law: Option<String>,
    horizon: String,
    exposure_class: String,
    pretraining_note: String,
    guarantee: Option<Guarantee>,
    commitment: Option<Commitment>,
    missingness: Option<Missingness>,
    resolution: ResolutionExtra,
    rule: String,
    prediction: Prediction,
}

impl<'a> Forecast<'a> {
    fn new(sealed: Sealed<'a>, fw78: bool) -> Result<Self, Refused> {
        let path = &sealed.path;
        if sealed.row.post_access {
            return Err(preseal(format!(
                "the seal marks {} as post-access",
                sealed.row.file
            )));
        }
        for used in WITHOUT_THE_DATA {
            if sealed.body.at(used) != Some(&Value::Bool(false)) {
                return Err(preseal(format!(
                    "{path} does not say that it was made without the data: {used} is not false"
                )));
            }
        }
        let target_class = sealed.text("scoring_target.target_class")?;
        if sealed.text("scoring_target.measurand")? != "NextObservation"
            || sealed.text("scoring_target.scored_distribution")? != "ObservablePushforward"
            || !["IndependentEndpoint", "IndirectUnderModel"].contains(&target_class)
        {
            return Err(other_target(format!(
                "{path} does not predict the next observation of a measured quantity"
            )));
        }
        let method = sealed.method_key("resolution.method_key")?;
        let target_method = sealed.method_key("scoring_target.method_key")?;
        if target_method != method {
            return Err(other_target(format!(
                "{path}: scoring_target.method_key {target_method:?} differs from resolution.method_key {method:?}"
            )));
        }
        let observation_law = sealed.nullable_nonempty_text("scoring_target.observation_law")?;
        let unit = sealed.text("resolution.unit")?;
        check_printable_label(path, "resolution.unit", unit)?;
        if sealed.text("prediction.unit")? != unit {
            return Err(malformed(
                path,
                "its prediction and its resolution differ in unit",
            ));
        }
        let horizon = sealed.nonempty_text("horizon")?.to_owned();
        let exposure_class = sealed.nonempty_text("threat.exposure_class")?.to_owned();
        let pretraining_note = sealed.nonempty_text("threat.pretraining_note")?.to_owned();
        let guarantee = match sealed.body.get("guarantee") {
            None => None,
            Some(Value::Object(_)) => {
                let authority = sealed.text("guarantee.authority")?;
                if authority != "Estimated" {
                    return Err(other_target(format!(
                        "{path}: guarantee.authority must be \"Estimated\", not {authority:?}"
                    )));
                }
                match sealed.body.at("guarantee.admitted") {
                    Some(Value::Bool(false)) => {}
                    Some(Value::Bool(true)) => {
                        return Err(other_target(format!(
                            "{path}: guarantee.admitted must be false"
                        )));
                    }
                    _ => return Err(malformed(path, "guarantee.admitted must be a boolean")),
                }
                match sealed.body.at("guarantee.grants") {
                    Some(Value::Array(grants)) if grants.is_empty() => {}
                    Some(Value::Array(_)) => {
                        return Err(other_target(format!(
                            "{path}: guarantee.grants must be empty"
                        )));
                    }
                    _ => return Err(malformed(path, "guarantee.grants must be an array")),
                }
                let scope = sealed.text("guarantee.scope")?;
                if !["RandomFromFrame", "FrozenPolicyPicks"].contains(&scope) {
                    return Err(other_target(format!(
                        "{path}: unsupported guarantee.scope {scope:?}"
                    )));
                }
                let selection_policy = sealed
                    .nonempty_text("guarantee.selection_policy")?
                    .to_owned();
                Some(Guarantee {
                    scope: scope.to_owned(),
                    selection_policy,
                })
            }
            Some(_) => return Err(malformed(path, "guarantee must be an object")),
        };
        let commitment = match sealed.body.get("commitment") {
            None => None,
            Some(Value::Object(fields)) => {
                for (key, _) in fields {
                    if !matches!(
                        key.as_str(),
                        "mode" | "requests_status_at_forecast" | "witness_status" | "label"
                    ) {
                        return Err(malformed(path, format!("unknown commitment field {key:?}")));
                    }
                }
                let mode = sealed.text("commitment.mode")?;
                if ![
                    "PreAccessRegistration",
                    "ExternalTimeWitness",
                    "BlindedHoldout",
                ]
                .contains(&mode)
                {
                    return Err(preseal(format!(
                        "{path}: commitment.mode {mode:?} is not a pre-access commitment"
                    )));
                }
                let req_status = sealed.text("commitment.requests_status_at_forecast")?;
                if !["QUEUED", "SENT"].contains(&req_status) {
                    return Err(preseal(format!(
                        "{path}: commitment.requests_status_at_forecast {req_status:?} is not pre-access"
                    )));
                }
                let witness_status = sealed.text("commitment.witness_status")?;
                if !WITNESS_STATUSES.contains(&witness_status) {
                    return Err(malformed(
                        path,
                        format!("invalid commitment.witness_status {witness_status:?}"),
                    ));
                }
                if mode == "ExternalTimeWitness" && witness_status != "external_timestamp" {
                    return Err(preseal(format!(
                        "{path}: commitment.mode ExternalTimeWitness requires an external_timestamp witness"
                    )));
                }
                let label = sealed.text("commitment.label")?;
                if label != LABEL {
                    return Err(other_target(format!(
                        "{path}: commitment.label {label:?} differs from {LABEL:?}"
                    )));
                }
                Some(Commitment {
                    mode: mode.to_owned(),
                    requests_status_at_forecast: req_status.to_owned(),
                    witness_status: witness_status.to_owned(),
                })
            }
            Some(_) => return Err(malformed(path, "commitment must be an object")),
        };
        let missingness = match sealed.body.get("missingness") {
            None => None,
            Some(Value::Object(_)) => {
                let mode = sealed.text("missingness.mode")?;
                if ![
                    "RestrictedPopulation",
                    "UncappedIpcw",
                    "CappedIpcw",
                    "PartialIdBounds",
                    "ConditionalAscertainment",
                ]
                .contains(&mode)
                {
                    return Err(other_target(format!(
                        "{path}: unsupported missingness.mode {mode:?}"
                    )));
                }
                let target_population = sealed
                    .nonempty_text("missingness.target_population")?
                    .to_owned();
                let excluded_if_author_omits =
                    sealed.nonempty_text_array("missingness.excluded_if_author_omits")?;
                match sealed
                    .body
                    .at("missingness.no_population_calibration_promotion")
                {
                    Some(Value::Bool(true)) => {}
                    Some(Value::Bool(false)) => {
                        return Err(other_target(format!(
                            "{path}: missingness.no_population_calibration_promotion must be true"
                        )));
                    }
                    _ => {
                        return Err(malformed(
                            path,
                            "missingness.no_population_calibration_promotion must be a boolean",
                        ));
                    }
                }
                Some(Missingness {
                    mode: mode.to_owned(),
                    target_population,
                    excluded_if_author_omits,
                })
            }
            Some(_) => return Err(malformed(path, "missingness must be an object")),
        };
        let resolution = ResolutionExtra {
            doi: sealed.optional_nonempty_text("resolution.doi")?,
            report_seal: sealed.optional_nonempty_text("resolution.report_seal")?,
            dependence_group_id: sealed.optional_nonempty_text("resolution.dependence_group_id")?,
            protocol_id: sealed.optional_nonempty_text("resolution.protocol_id")?,
            censoring_rule: sealed.optional_nonempty_text("resolution.censoring_rule")?,
            specimen_nonces: sealed.optional_text_array("resolution.specimen_nonces")?,
        };
        Ok(Self {
            method: method.to_owned(),
            unit: unit.to_owned(),
            target_class: target_class.to_owned(),
            observation_law,
            horizon,
            exposure_class,
            pretraining_note,
            guarantee,
            commitment,
            missingness,
            resolution,
            rule: sealed.text("scoring_rule")?.to_owned(),
            prediction: prediction(
                path,
                &sealed.body,
                sealed.text("prediction.kind")?,
                // A missing commitment is already a preseal refusal. Do not
                // mask it when somebody declares an example to be a full seal.
                sealed.body.get("commitment").is_some()
                    && (fw78 || sealed.body.get("provenance").is_some()),
            )?,
            sealed,
        })
    }

    fn arm(&self) -> &'a str {
        &self.sealed.row.arm
    }
}

/// Every forecast of the entry that the file at `path` predicts, by arm, and the arm of that file.
///
/// All files of the lead are read, because only they say which entry they belong to.
fn entry<'a>(
    path: &str,
    seal: &'a Seal,
    sources: &Sources,
) -> Result<(Vec<Forecast<'a>>, &'a str), Refused> {
    let given = read(path, sources)?;
    let digest = blake3(given);
    let asked = seal.rows.iter().find(|row| row.blake3 == digest);
    let asked = asked.ok_or_else(|| {
        preseal(format!(
            "{path} is not in the seal: no row has its digest, {digest}"
        ))
    })?;
    if let Some(split) = seal
        .rows
        .iter()
        .find(|row| row.entry == asked.entry && row.lead != asked.lead)
    {
        return Err(other_target(format!(
            "{} belongs to entry {:?} under lead {:?}, which differs from companion {} ({:?})",
            split.file, asked.entry, split.lead, asked.file, asked.lead
        )));
    }
    let mut forecasts = Vec::new();
    for row in seal.rows.iter().filter(|row| row.lead == asked.lead) {
        let beside = Path::new(path).with_file_name(&row.file);
        let sealed = if std::ptr::eq(row, asked) {
            Sealed::parse(path, given, row)?
        } else {
            Sealed::read(&beside.to_string_lossy(), row)?
        };
        if row.entry == asked.entry {
            forecasts.push(Forecast::new(sealed, seal.fw78)?);
        }
    }
    forecasts.sort_by(|a, b| a.arm().cmp(b.arm()));
    if let Some(pair) = forecasts
        .windows(2)
        .find(|pair| pair[0].arm() == pair[1].arm())
    {
        return Err(malformed(
            &pair[1].sealed.row.file,
            format!(
                "the seal holds two {} forecasts of {}",
                pair[1].arm(),
                asked.entry
            ),
        ));
    }
    let missing = NULLS
        .iter()
        .find(|null| !forecasts.iter().any(|forecast| forecast.arm() == **null));
    if let Some(null) = missing {
        return Err(Refused::typed(
            NO_NULL,
            format!(
                "the seal holds no {null} forecast of {}, so a score would stand alone",
                asked.entry
            ),
            "Score an entry whose two null forecasts were sealed with it.",
        ));
    }
    if let Some(other) = forecasts
        .iter()
        .find(|forecast| !["model", "NULL-0", "NULL-1"].contains(&forecast.arm()))
    {
        return Err(malformed(
            &other.sealed.row.file,
            format!(
                "unsupported arm {:?}; expected \"model\", \"NULL-0\", or \"NULL-1\"",
                other.arm()
            ),
        ));
    }
    Ok((forecasts, &asked.arm))
}

fn prediction(
    path: &str,
    body: &Value,
    kind: &str,
    registered: bool,
) -> Result<Prediction, Refused> {
    let Some(Value::Object(fields)) = body.get("prediction") else {
        return Err(malformed(path, "prediction must be an object"));
    };
    // The v1 score is fixed. Never accept, then silently discard, a
    // weight override or a field belonging to a different representation.
    let check_fields = |allowed: &[&str]| {
        for (key, _) in fields {
            if !allowed.contains(&key.as_str()) {
                return Err(malformed(path, format!("unknown prediction field {key:?}")));
            }
        }
        Ok(())
    };
    let missing = |what: &str| malformed(path, format!("its prediction has no decimal {what}"));
    let one = |key: &str| {
        let text = body
            .at(&format!("prediction.{key}"))
            .and_then(Value::as_str);
        text.ok_or_else(|| missing(key))
    };
    let list = |key: &str| -> Result<Vec<&str>, Refused> {
        let items = body
            .at(&format!("prediction.{key}"))
            .and_then(Value::as_array);
        let items = items.ok_or_else(|| missing(key))?;
        items
            .iter()
            .map(|item| item.as_str().ok_or_else(|| missing(key)))
            .collect()
    };
    let level = |text: &str| text.parse::<Rational>().map_err(|_| missing("level"));
    match kind {
        "Interval" => {
            check_fields(&["kind", "level", "lo", "hi", "unit"])?;
            Ok(Prediction::Interval {
                level: level(one("level")?)?,
                lo: number(one("lo")?).ok_or_else(|| missing("lo"))?,
                hi: number(one("hi")?).ok_or_else(|| missing("hi"))?,
            })
        }
        "QuantileGrid" => {
            check_fields(&["kind", "levels", "values", "unit", "repair"])?;
            match body.at("prediction.repair") {
                None if !registered => {}
                Some(repair)
                    if matches!(
                        repair.as_str(),
                        Some("monotone_isotonic_projection" | "strict_refusal_on_crossing")
                    ) => {}
                _ => return Err(malformed(path, "missing or invalid prediction.repair")),
            }
            let (levels, values) = (list("levels")?, list("values")?);
            if registered && levels.len() < 2 {
                return Err(malformed(
                    path,
                    "prediction.levels needs at least two registered quantiles",
                ));
            }
            if levels.len() != values.len() {
                return Err(malformed(
                    path,
                    "its grid has more levels than values, or fewer",
                ));
            }
            let pairs = levels.iter().zip(&values);
            pairs
                .map(|(at, value)| Ok((level(at)?, number(value).ok_or_else(|| missing("value"))?)))
                .collect::<Result<_, _>>()
                .map(Prediction::Grid)
        }
        other => Err(representation(format!(
            "this build scores quantile grids and central intervals, not {other}"
        ))),
    }
}

struct Observation {
    group: String,
    id: String,
    value: Rational,
}

struct Observations {
    entry: String,
    method: String,
    unit: String,
    ingested_at: String,
    source: String,
    /// By group, then by id, so the order in the file means nothing.
    rows: Vec<Observation>,
}

impl Observations {
    fn read(path: &str, sources: &Sources) -> Result<Self, Refused> {
        let document = toml::parse(read(path, sources)?).map_err(|e| malformed(path, e))?;
        let root = Texts(path, &document.root);
        root.only(&[
            "schema",
            "entry_id",
            "method_key",
            "unit",
            "ingested_at",
            "source",
        ])?;
        if root.text("schema")? != "fchem.forecast-observations.v1" {
            return Err(malformed(path, "it is not a list of forecast observations"));
        }
        let ingested_at = root.text("ingested_at")?;
        let unit = root.text("unit")?;
        check_printable_label(path, "unit", &unit)?;
        if !is_instant(&ingested_at) {
            return Err(malformed(
                path,
                "ingested_at must be a valid UTC date and time like 2026-12-22T10:32:33Z",
            ));
        }
        // Normalize only for the sign check. The Kelvin sign is canonically
        // equivalent to K, but forecasts must still match the declared unit.
        let sign_unit = unit.replace('\u{212a}', "K");
        let nonnegative = NEVER_NEGATIVE
            .iter()
            .find(|(name, _)| name.split_whitespace().eq(sign_unit.split_whitespace()));
        let mut rows = Vec::new();
        for table in &document.tables {
            if !table.array || table.path != ["observation"] {
                return Err(malformed(
                    path,
                    "it holds a table other than [[observation]]",
                ));
            }
            let row = Texts(path, &table.entries);
            row.only(&["id", "group", "value"])?;
            let (id, text) = (row.text("id")?, row.text("value")?);
            check_printable_label(path, "observation id", &id)?;
            let group = row.text("group")?;
            check_printable_label(path, "observation group", &group)?;
            let value = number(&text).ok_or_else(|| {
                Refused::usage(
                    format!("{path}: the value of {id:?} is not a plain decimal"),
                    "Write it like \"82.5\": with a point, and without a unit, an error or a power of ten.",
                )
            })?;
            if value.is_negative()
                && let Some((_, quantity)) = nonnegative
            {
                return Err(Refused::usage(
                    format!(
                        "{path}: the value of {id:?} is {text} {unit}, and {quantity} cannot be negative"
                    ),
                    "Check the sign of the value. A quantity that may be negative needs a unit that allows it.",
                ));
            }
            rows.push(Observation { value, group, id });
        }
        rows.sort_by(|a, b| (&a.group, &a.id).cmp(&(&b.group, &b.id)));
        if rows.is_empty() {
            return Err(malformed(path, "it has no [[observation]]"));
        }
        let mut ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
        ids.sort_unstable();
        if ids.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(malformed(path, "two observations have the same id"));
        }
        // A no-break space is legal inside a label. Two spellings that differ
        // only by that space must not create an extra specimen or group.
        for (field, group) in [("observation id", false), ("observation group", true)] {
            let names = rows
                .iter()
                .map(|row| if group { &row.group } else { &row.id });
            if names.clone().any(|name| name.contains('\u{a0}')) {
                let mut spellings = BTreeMap::new();
                for name in names {
                    let key = name.replace('\u{a0}', " ");
                    if spellings.insert(key, name).is_some_and(|old| old != name) {
                        return Err(malformed(
                            path,
                            format!("{field} differs only by a no-break space"),
                        ));
                    }
                }
            }
        }
        let entry = root.text("entry_id")?;
        check_printable_label(path, "entry_id", &entry)?;
        let source = root.text("source")?;
        check_printable_label(path, "source", &source)?;
        let method = root.text("method_key")?;
        check_method_key(path, "method_key", &method)?;
        Ok(Self {
            entry,
            method,
            unit,
            ingested_at,
            source,
            rows,
        })
    }

    fn groups(&self) -> impl Iterator<Item = &[Observation]> {
        self.rows.chunk_by(|a, b| a.group == b.group)
    }

    /// The mean over groups of the mean score in each. Related specimens together count once.
    fn mean(&self, score: impl Fn(Rational) -> Result<f64, Refused>) -> Result<f64, Refused> {
        let (mut total, mut groups) = (0.0, 0.0);
        for group in self.groups() {
            let mut sum = 0.0;
            for row in group {
                sum += score(row.value)?;
            }
            total += sum / group.len() as f64;
            groups += 1.0;
        }
        Ok(total / groups)
    }
}

/// The score of one forecast at the common level.
struct Common {
    mean: f64,
    inside: usize,
}

fn at_common_level(
    forecast: &Forecast<'_>,
    seen: &Observations,
) -> Result<Option<Common>, Refused> {
    let Some((lo, hi)) = forecast.prediction.common()? else {
        return Ok(None);
    };
    let level = Rational::new(COMMON.0, COMMON.1)?;
    let inside = |row: &&Observation| lo <= row.value && row.value <= hi;
    Ok(Some(Common {
        mean: seen.mean(|y| central_score(lo, hi, level, y))?,
        inside: seen.rows.iter().filter(inside).count(),
    }))
}

/// Whether two scores differ by rounding only.
fn tied(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

fn check_companion<'a, T: PartialEq + std::fmt::Debug>(
    forecasts: &[Forecast<'a>],
    field: &str,
    get: impl for<'row> Fn(&'row Forecast<'a>) -> &'row T,
) -> Result<(), Refused> {
    let first = &forecasts[0];
    let expected = get(first);
    if let Some(other) = forecasts.iter().skip(1).find(|f| get(f) != expected) {
        return Err(Refused::typed(
            TARGET,
            format!(
                "{} has {field} {:?}, which differs from companion {} ({expected:?})",
                other.sealed.row.file,
                get(other),
                first.sealed.row.file
            ),
            "Seal and score companion arms of an entry with the same declared target, resolution, exposure, guarantee, commitment, missingness and horizon metadata.",
        ));
    }
    Ok(())
}

/// Share the three-path grammar with source capture, before opening any files.
pub(crate) fn input_paths(args: &[String]) -> Result<[&str; 3], Refused> {
    let [body, observations, seal] = args else {
        return Err(Refused::usage(
            "score takes a forecast, its observations and the seal",
            format!("Usage: {USAGE}"),
        ));
    };
    // A bare '-' is a file slot. Source capture rejects stdin for this verb
    // before opening any file, once the rest of the command is well formed.
    if let Some(flag) = args
        .iter()
        .find(|arg| arg.starts_with('-') && arg.as_str() != "-")
    {
        return Err(Refused::usage(
            format!("unknown option {flag}"),
            format!("Usage: {USAGE}"),
        ));
    }
    Ok([body, observations, seal])
}

/// `score FORECAST OBSERVATIONS SEAL`.
pub(crate) fn score(args: &[String], sources: &Sources) -> Outcome {
    let [body, observations, seal] = input_paths(args)?;
    let seal = Seal::read(seal, sources)?;
    let (forecasts, asked_arm) = entry(body, &seal, sources)?;
    let of_asked = |forecast: &&Forecast<'_>| forecast.arm() == asked_arm;
    let asked = forecasts.iter().find(of_asked).unwrap_or(&forecasts[0]);
    let quantity = |f: &Forecast<'_>| (f.method.clone(), f.unit.clone(), f.target_class.clone());
    if let Some(other) = forecasts.iter().find(|f| quantity(f) != quantity(asked)) {
        return Err(other_target(format!(
            "{} predicts another quantity than its companion",
            other.sealed.row.file
        )));
    }
    for forecast in &forecasts {
        // Minimal example files omit registration metadata. A full FW-78 seal or a
        // forecast carrying provenance cannot silently drop every arm's commitment.
        if forecast.commitment.is_none()
            && (seal.fw78 || forecast.sealed.body.get("provenance").is_some())
        {
            return Err(preseal(format!(
                "{}: missing forecast commitment",
                forecast.sealed.row.file
            )));
        }
        if let Some(commitment) = &forecast.commitment
            && commitment.witness_status != seal.witness
        {
            return Err(preseal(format!(
                "{}: commitment.witness_status {:?} differs from seal witness_status {:?}",
                forecast.sealed.row.file, commitment.witness_status, seal.witness
            )));
        }
    }
    check_companion(&forecasts, "horizon", |f| &f.horizon)?;
    check_companion(&forecasts, "threat.exposure_class", |f| &f.exposure_class)?;
    check_companion(&forecasts, "threat.pretraining_note", |f| {
        &f.pretraining_note
    })?;
    check_companion(&forecasts, "scoring_target.observation_law", |f| {
        &f.observation_law
    })?;
    check_companion(&forecasts, "guarantee", |f| &f.guarantee)?;
    check_companion(&forecasts, "commitment", |f| &f.commitment)?;
    check_companion(&forecasts, "missingness", |f| &f.missingness)?;
    check_companion(&forecasts, "resolution.doi", |f| &f.resolution.doi)?;
    check_companion(&forecasts, "resolution.report_seal", |f| {
        &f.resolution.report_seal
    })?;
    check_companion(&forecasts, "resolution.dependence_group_id", |f| {
        &f.resolution.dependence_group_id
    })?;
    check_companion(&forecasts, "resolution.protocol_id", |f| {
        &f.resolution.protocol_id
    })?;
    check_companion(&forecasts, "resolution.censoring_rule", |f| {
        &f.resolution.censoring_rule
    })?;
    check_companion(&forecasts, "resolution.specimen_nonces", |f| {
        &f.resolution.specimen_nonces
    })?;
    let seen = Observations::read(observations, sources)?;
    let same = [
        ("entry", &asked.sealed.row.entry, &seen.entry),
        ("method", &asked.method, &seen.method),
        ("unit", &asked.unit, &seen.unit),
    ];
    if let Some((what, forecast, observed)) = same.iter().find(|(_, a, b)| a != b) {
        return Err(other_target(format!(
            "the {what} of the forecast is {forecast:?}, and that of the observations is {observed:?}"
        )));
    }
    if seen.ingested_at <= seal.sealed_at {
        return Err(preseal(format!(
            "the observations arrived at {}, not after the seal of {}",
            seen.ingested_at, seal.sealed_at
        )));
    }

    let mut comparable = Vec::new();
    let mut scores = Vec::new();
    for forecast in &forecasts {
        let registered = seen.mean(|y| forecast.prediction.registered(&forecast.rule, y))?;
        let common = at_common_level(forecast, &seen)?;
        let arm = forecast.arm();
        if let Some(common) = &common {
            comparable.push((arm, common.mean));
        }
        scores.push(format!(
            "{{\"arm\":{},\"forecast_blake3\":{},\"rule\":{},\"mean\":{registered},\"interval_90\":{}}}",
            json::string(arm),
            json::string(&forecast.sealed.row.blake3),
            json::string(&forecast.rule),
            common.map_or_else(
                || "null".to_owned(),
                |c| format!("{{\"mean\":{},\"inside\":{}}}", c.mean, c.inside)
            ),
        ));
    }
    let lowest: Vec<&str> = match comparable.iter().map(|(_, mean)| *mean).reduce(f64::min) {
        Some(best) => comparable
            .iter()
            .filter_map(|(arm, mean)| tied(*mean, best).then_some(*arm))
            .collect(),
        None => Vec::new(),
    };
    let mut limitations = vec![
        "Lower is better. Compare forecasts by interval_90 only: their registered rules can have different scales.",
        "No forecast registered a comparison by interval_90. It describes these observations and is no test. With few groups, chance alone can decide it.",
        "Each group counts once, however many observations it has. The file says which observations belong together; nothing checks it.",
        "Only the arrival of the observations is later than the seal. The files do not say when they were measured, or whether they were public already: read `exposure`.",
        "The order of seal and arrival rests on the dates in the two files. No witness confirms them. The root digest does not cover the date of the seal, its witness status or its marks for excluded forecasts.",
        "Anyone can seal other forecasts and get a consistent seal. Compare `seal.root_blake3` with the root that was published before the data arrived.",
        "Only the observations that were sent are scored. This says nothing about those that were not. The registered horizon is printed and not checked.",
    ];
    if seal.witness == "external_timestamp" {
        limitations.push(
            "This build verifies no external timestamp witness (UA-16); the declared external_timestamp status is unverified and grants no additional authority.",
        );
    }
    Ok(format!(
        "{{\"schema\":\"fchem.forecast-score.v1\",\"label\":{},\"entry_id\":{},\"asked_arm\":{},\"scores\":[{}],\"lowest_interval_90\":{},\"method_key\":{},\"unit\":{},\"target_class\":{},\"exposure\":{{\"class\":{},\"note\":{}}},\"horizon\":{},\"observations\":{{\"count\":{},\"groups\":{},\"ingested_at\":{},\"source\":{}}},\"seal\":{{\"root_blake3\":{},\"sealed_at\":{},\"witness_status\":{}}},\"limitations\":{}}}",
        json::string(LABEL),
        json::string(&seen.entry),
        json::string(asked_arm),
        scores.join(","),
        json::strings(&lowest),
        json::string(&seen.method),
        json::string(&seen.unit),
        json::string(&asked.target_class),
        json::string(&asked.exposure_class),
        json::string(&asked.pretraining_note),
        json::string(&asked.horizon),
        seen.rows.len(),
        seen.groups().count(),
        json::string(&seen.ingested_at),
        json::string(&seen.source),
        json::string(&seal.root),
        json::string(&seal.sealed_at),
        json::string(&seal.witness),
        json::strings(&limitations),
    ))
}
