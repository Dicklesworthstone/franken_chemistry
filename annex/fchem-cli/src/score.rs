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

/// A plain decimal as a binary64 number.
fn number(text: &str) -> Option<f64> {
    text.parse::<Rational>().ok()?;
    text.parse().ok().filter(|value: &f64| value.is_finite())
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
    let parts = [
        (5, "01", "12"),
        (8, "01", "31"),
        (11, "00", "23"),
        (14, "00", "59"),
        (17, "00", "59"),
    ];
    shaped
        && parts
            .iter()
            .all(|(at, least, most)| (*least..=*most).contains(&&text[*at..at + 2]))
}

/// What a forecast predicts.
#[derive(Clone, Debug, PartialEq)]
pub enum Prediction {
    /// Quantiles by level, lowest first.
    Grid(Vec<(Rational, f64)>),
    /// A central interval.
    Interval { level: Rational, lo: f64, hi: f64 },
}

fn float(value: Rational) -> f64 {
    value.numerator() as f64 / value.denominator() as f64
}

/// The weighted interval score of a quantile grid (plan §10.2): the mean of twice the quantile losses.
///
/// # Errors
/// `FCHEM-GYM-SCORE-REPRESENTATION` when the levels are not the median and pairs around it, or the quantiles cross.
pub fn weighted_interval_score(grid: &[(Rational, f64)], y: f64) -> Result<f64, Refused> {
    let two = Rational::integer(2);
    let paired = |(low, high): (&(Rational, f64), &(Rational, f64))| {
        low.0
            .checked_add(high.0)
            .is_ok_and(|sum| sum == Rational::ONE)
    };
    if grid.len().is_multiple_of(2) || !grid.iter().zip(grid.iter().rev()).all(paired) {
        return Err(representation(
            "the quantile levels are not the median and pairs around it",
        ));
    }
    if !grid.is_sorted_by(|a, b| a.0 < b.0 && a.1 <= b.1) {
        return Err(representation(
            "the quantile levels do not increase, or the quantiles cross. No registered repair is applied here",
        ));
    }
    let pairs = grid.len() / 2;
    let mut sum = 0.5 * (y - grid[pairs].1).abs();
    for k in 0..pairs {
        let (low, high) = (grid[k], grid[grid.len() - 1 - k]);
        let level = Rational::ONE.checked_sub(two.checked_mul(low.0)?)?;
        let winkler = interval_score(low.1, high.1, float(level), y).map_err(scoring)?;
        sum += float(low.0) * winkler.score;
    }
    Ok(sum / (pairs as f64 + 0.5))
}

impl Prediction {
    /// The score under the rule that the forecast registered. Any other rule is refused.
    fn registered(&self, rule: &str, y: f64) -> Result<f64, Refused> {
        match self {
            Self::Grid(grid) if rule == GRID_RULE => weighted_interval_score(grid, y),
            Self::Interval { level, lo, hi } if rule == INTERVAL_RULE => {
                Ok(interval_score(*lo, *hi, float(*level), y)
                    .map_err(scoring)?
                    .score)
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
    fn common(&self) -> Result<Option<(f64, f64)>, Refused> {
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
    /// Why the row may not be scored as sealed.
    barred: Option<String>,
}

struct Seal {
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
        for table in &document.tables {
            if !table.array || table.path != ["row"] {
                return Err(malformed(path, "it holds a table other than [[row]]"));
            }
            let row = Texts(path, &table.entries);
            let [file, digest, family, lead, status] =
                ["file", "blake3", "family", "lead_id", "status"].map(|key| row.text(key));
            let (file, digest, family, lead, status) = (file?, digest?, family?, lead?, status?);
            lines.push(format!("{file}\t{digest}\t{family}\t{lead}\t{status}\n"));
            let mark = row
                .1
                .iter()
                .find(|(key, _)| key == "excluded_from_sealed_scoring");
            let barred = match mark {
                _ if status != "pre-access" => Some(format!("the seal marks {file} as {status}")),
                Some((_, Toml::Bool(false))) => None,
                Some((_, Toml::Bool(true))) => {
                    Some(format!("the seal excludes {file} from sealed scoring"))
                }
                _ => {
                    return Err(malformed(
                        path,
                        format!("it does not say whether {file} is excluded_from_sealed_scoring"),
                    ));
                }
            };
            rows.push(Row {
                barred,
                file,
                blake3: digest,
                family,
                lead,
                entry: row.text("entry_id")?,
                arm: row.text("arm")?,
            });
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
                "sealed_at is not like 2026-12-22T10:32:33Z",
            ));
        }
        Ok(Self {
            sealed_at,
            root: recorded,
            witness: root.text("witness_status")?,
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
}

/// A sealed forecast that may be scored.
struct Forecast<'a> {
    sealed: Sealed<'a>,
    method: String,
    unit: String,
    target_class: String,
    rule: String,
    prediction: Prediction,
}

impl<'a> Forecast<'a> {
    fn new(sealed: Sealed<'a>) -> Result<Self, Refused> {
        let path = &sealed.path;
        if let Some(why) = &sealed.row.barred {
            return Err(preseal(why));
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
        let unit = sealed.text("resolution.unit")?;
        if sealed.text("prediction.unit")? != unit {
            return Err(malformed(
                path,
                "its prediction and its resolution differ in unit",
            ));
        }
        Ok(Self {
            method: sealed.text("resolution.method_key")?.to_owned(),
            unit: unit.to_owned(),
            target_class: target_class.to_owned(),
            rule: sealed.text("scoring_rule")?.to_owned(),
            prediction: prediction(path, &sealed.body, sealed.text("prediction.kind")?)?,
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
    let mut forecasts = Vec::new();
    for row in seal.rows.iter().filter(|row| row.lead == asked.lead) {
        if row.file.contains(['/', '\\']) {
            return Err(malformed(&row.file, "a seal names files without folders"));
        }
        let beside = Path::new(path).with_file_name(&row.file);
        let sealed = if std::ptr::eq(row, asked) {
            Sealed::parse(path, given, row)?
        } else {
            Sealed::read(&beside.to_string_lossy(), row)?
        };
        if row.entry == asked.entry {
            forecasts.push(Forecast::new(sealed)?);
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
    Ok((forecasts, &asked.arm))
}

fn prediction(path: &str, body: &Value, kind: &str) -> Result<Prediction, Refused> {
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
        "Interval" => Ok(Prediction::Interval {
            level: level(one("level")?)?,
            lo: number(one("lo")?).ok_or_else(|| missing("lo"))?,
            hi: number(one("hi")?).ok_or_else(|| missing("hi"))?,
        }),
        "QuantileGrid" => {
            let (levels, values) = (list("levels")?, list("values")?);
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
    value: f64,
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
        if !is_instant(&ingested_at) {
            return Err(malformed(
                path,
                "ingested_at is not like 2026-12-22T10:32:33Z",
            ));
        }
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
            let (id, value) = (row.text("id")?, row.text("value")?);
            rows.push(Observation {
                value: number(&value).ok_or_else(|| {
                    Refused::usage(
                        format!("{path}: the value of {id:?} is not a plain decimal"),
                        "Write it like \"82.5\": with a point, and without a unit, an error or a power of ten.",
                    )
                })?,
                group: row.text("group")?,
                id,
            });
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
        Ok(Self {
            entry: root.text("entry_id")?,
            method: root.text("method_key")?,
            unit: root.text("unit")?,
            ingested_at,
            source: root.text("source")?,
            rows,
        })
    }

    fn groups(&self) -> impl Iterator<Item = &[Observation]> {
        self.rows.chunk_by(|a, b| a.group == b.group)
    }

    /// The mean over groups of the mean score in each. Related specimens together count once.
    fn mean(&self, score: impl Fn(f64) -> Result<f64, Refused>) -> Result<f64, Refused> {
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
    let level = COMMON.0 as f64 / COMMON.1 as f64;
    let inside = |row: &&Observation| lo <= row.value && row.value <= hi;
    Ok(Some(Common {
        mean: seen.mean(|y| Ok(interval_score(lo, hi, level, y).map_err(scoring)?.score))?,
        inside: seen.rows.iter().filter(inside).count(),
    }))
}

/// Whether two scores differ by rounding only.
fn tied(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-12 * a.abs().max(b.abs())
}

/// `score FORECAST OBSERVATIONS SEAL`.
pub(crate) fn score(args: &[String], sources: &Sources) -> Outcome {
    let [body, observations, seal] = args else {
        return Err(Refused::usage(
            "score takes a forecast, its observations and the seal",
            format!("Usage: {USAGE}"),
        ));
    };
    if let Some(flag) = args.iter().find(|arg| arg.starts_with('-')) {
        return Err(Refused::usage(
            format!("unknown option {flag}"),
            format!("Usage: {USAGE}"),
        ));
    }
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

    let mut lowest: Option<(f64, Vec<&str>)> = None;
    let mut scores = Vec::new();
    for forecast in &forecasts {
        let registered = seen.mean(|y| forecast.prediction.registered(&forecast.rule, y))?;
        let common = at_common_level(forecast, &seen)?;
        let arm = forecast.arm();
        if let Some(common) = &common {
            match &mut lowest {
                Some((best, arms)) if tied(common.mean, *best) => arms.push(arm),
                Some((best, _)) if common.mean > *best => {}
                _ => lowest = Some((common.mean, vec![arm])),
            }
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
    let limitations = [
        "Lower is better. Compare forecasts by interval_90 only: their registered rules can have different scales.",
        "No forecast registered a comparison by interval_90. It describes these observations and is no test. With few groups, chance alone can decide it.",
        "Each group counts once, however many observations it has. The file says which observations belong together; nothing checks it.",
        "Only the arrival of the observations is later than the seal. The files do not say when they were measured, or whether they were public already: read `exposure`.",
        "The order of seal and arrival rests on the dates in the two files. No witness confirms them. The root digest does not cover the date of the seal, its witness status or its marks for excluded forecasts.",
        "Anyone can seal other forecasts and get a consistent seal. Compare `seal.root_blake3` with the root that was published before the data arrived.",
        "Only the observations that were sent are scored. This says nothing about those that were not. The registered horizon is printed and not checked.",
    ];
    Ok(format!(
        "{{\"schema\":\"fchem.forecast-score.v1\",\"label\":{},\"entry_id\":{},\"asked_arm\":{},\"scores\":[{}],\"lowest_interval_90\":{},\"method_key\":{},\"unit\":{},\"target_class\":{},\"exposure\":{{\"class\":{},\"note\":{}}},\"horizon\":{},\"observations\":{{\"count\":{},\"groups\":{},\"ingested_at\":{},\"source\":{}}},\"seal\":{{\"root_blake3\":{},\"sealed_at\":{},\"witness_status\":{}}},\"limitations\":{}}}",
        json::string(LABEL),
        json::string(&seen.entry),
        json::string(asked_arm),
        scores.join(","),
        json::strings(&lowest.map(|(_, arms)| arms).unwrap_or_default()),
        json::string(&seen.method),
        json::string(&seen.unit),
        json::string(&asked.target_class),
        json::string(asked.sealed.text("threat.exposure_class")?),
        json::string(asked.sealed.text("threat.pretraining_note")?),
        json::string(asked.sealed.text("horizon")?),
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
