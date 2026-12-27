//! Two inspections under one explicitly shared force calibration.
//! The schedule and traces have already passed the usual panel checks.

use std::collections::BTreeSet;

use super::{
    FailureEvent, Files, NO_SCHEDULE, Outcome, PanelAnswer, Rational, RationalInterval, Refused,
    exact, json,
};

const ORDER: [&str; 3] = ["ever", "final", "both"];
const SCOPE: &str = "Assume one force gain for every pull. Count a specimen in ever if over at either visit, final if over at the second, both if over at both. Missing readings can fall on either side. The counts say nothing about the time between visits.";
const MAX_SPECIMENS: usize = 16;
type Counts = [usize; 3];
type States = Vec<[Option<bool>; 2]>;

fn unsupported(detail: impl Into<String>) -> Refused {
    Refused::typed(
        NO_SCHEDULE,
        detail,
        "Use --shared-force-gain only for two inspections with one common force calibration. Otherwise leave it out for the original schedule bounds.",
    )
}

/// The condition for one visit to be strictly above its threshold.
#[derive(Clone, Copy)]
enum Rule {
    Missing,
    Fixed(bool),
    Above(Rational),
}

impl Rule {
    fn at(self, gain: Rational) -> Option<bool> {
        match self {
            Self::Missing => None,
            Self::Fixed(value) => Some(value),
            Self::Above(cut) => Some(gain > cut),
        }
    }
}

fn calibration(files: &Files<'_>) -> Result<RationalInterval, Refused> {
    let mut common = None;
    for file in files.values() {
        let read = &file.read;
        let Some(c) = &read.calibration else {
            return Err(unsupported(format!(
                "{} lacks a force calibration",
                file.file
            )));
        };
        if c.baseline_offset_n != RationalInterval::point(Rational::ZERO)
            || c.separation_gain != RationalInterval::point(Rational::ONE)
            || c.original_area_m2 != RationalInterval::point(read.trace.original_area_m2)
        {
            return Err(unsupported(format!(
                "{} needs zero baseline offset, unit separation gain and fixed original area for this comparison",
                file.file
            )));
        }
        let key = (c.force_gain, c.source.as_str());
        if common.is_some_and(|prior| prior != key) {
            return Err(unsupported(format!(
                "{} has a different force gain or calibration source",
                file.file
            )));
        }
        common = Some(key);
    }
    common
        .map(|(gain, _)| gain)
        .ok_or_else(|| unsupported("no recorded pulls"))
}

/// With only force gain varying, each support must be exactly the same
/// nominal result scaled by the two gains. Rounded work bounds cannot be
/// inverted into an exact threshold. Never use the six-digit display.
fn rule(
    support: Option<RationalInterval>,
    gain: RationalInterval,
    limit: Rational,
) -> Result<Rule, Refused> {
    let Some(s) = support else {
        return Ok(Rule::Missing);
    };
    let value = s.lo().checked_div(gain.lo())?;
    if value != s.hi().checked_div(gain.hi())? {
        return Err(unsupported(
            "the support includes rounding beyond the force gain",
        ));
    }
    if s.lo() > limit {
        Ok(Rule::Fixed(true))
    } else if s.hi() <= limit {
        Ok(Rule::Fixed(false))
    } else {
        Ok(Rule::Above(limit.checked_div(value)?))
    }
}

fn add([ever, last, both]: Counts, a: bool, b: bool) -> Counts {
    [
        ever + usize::from(a || b),
        last + usize::from(b),
        both + usize::from(a && b),
    ]
}

/// Keep attainable triples together. Even with every visit missing there
/// are at most (16+3 choose 3) distinct triples at any step.
fn triples(states: &[[Option<bool>; 2]]) -> BTreeSet<Counts> {
    let mut counts = BTreeSet::from([[0; 3]]);
    for &[first, last] in states {
        let mut next = BTreeSet::new();
        for a in [false, true] {
            for b in [false, true] {
                if first.is_none_or(|v| v == a) && last.is_none_or(|v| v == b) {
                    next.extend(counts.iter().map(|&n| add(n, a, b)));
                }
            }
        }
        counts = next;
    }
    counts
}

fn list(counts: &BTreeSet<Counts>) -> String {
    let rows = counts
        .iter()
        .map(|[a, b, c]| format!("[{a},{b},{c}]"))
        .collect::<Vec<_>>();
    format!("[{}]", rows.join(","))
}

#[derive(Clone, Copy)]
struct Limits {
    lo: Counts,
    hi: Counts,
}

impl Limits {
    fn json(self) -> String {
        let fields = ORDER
            .iter()
            .enumerate()
            .map(|(i, key)| format!(r#""{key}":[{},{}]"#, self.lo[i], self.hi[i]))
            .collect::<Vec<_>>();
        format!("{{{}}}", fields.join(","))
    }
}

/// At fixed gain the three counts are monotone in all missing flags.
/// Pin one answer and evaluate the two extremes of the remaining flags.
/// A recorded answer can rule out whole gain intervals for other specimens.
fn conditioned(cells: &[States], who: usize, when: usize, above: bool) -> Option<Limits> {
    let mut bounds = Limits {
        lo: [usize::MAX; 3],
        hi: [0; 3],
    };
    let mut possible = false;
    for states in cells {
        if states[who][when].is_some_and(|v| v != above) {
            continue;
        }
        possible = true;
        let counts = |missing| {
            states.iter().enumerate().fold([0; 3], |sum, (i, row)| {
                let mut pair = row.map(|flag| flag.unwrap_or(missing));
                if who == i {
                    pair[when] = above;
                }
                add(sum, pair[0], pair[1])
            })
        };
        let (low, high) = (counts(false), counts(true));
        for (k, (lo, hi)) in low.into_iter().zip(high).enumerate() {
            bounds.lo[k] = bounds.lo[k].min(lo);
            bounds.hi[k] = bounds.hi[k].max(hi);
        }
    }
    possible.then_some(bounds)
}

fn questions(panel: &PanelAnswer, cells: &[States]) -> String {
    let mut rows = Vec::new();
    for (who, sample) in panel.result.specimens.iter().enumerate() {
        for (when, (name, _)) in panel.checkpoints.iter().enumerate() {
            let (Some(clear), Some(over)) = (
                conditioned(cells, who, when, false),
                conditioned(cells, who, when, true),
            ) else {
                continue;
            };
            let mut decides = Vec::new();
            for (k, key) in ORDER.iter().enumerate() {
                if clear.lo[k] == clear.hi[k]
                    && over.lo[k] == over.hi[k]
                    && clear.lo[k] != over.lo[k]
                {
                    decides.push(*key);
                }
            }
            let action = if sample.supports[when].is_none() {
                "recover visit"
            } else {
                "resolve gain"
            };
            rows.push(format!(
                r#"{{"specimen":{},"checkpoint":{},"action":"{action}","if_clear":{},"if_over":{},"decides":{}}}"#,
                json::string(&sample.specimen), json::string(name), clear.json(), over.json(), json::strings(&decides)
            ));
        }
    }
    format!("[{}]", rows.join(","))
}

pub(super) fn report(panel: &PanelAnswer, files: &Files<'_>) -> Outcome {
    let [(_, start), (_, end)] = panel.checkpoints.as_slice() else {
        return Err(unsupported(
            "the joint counts need exactly two scheduled inspections",
        ));
    };
    if *end != panel.horizon_s {
        return Err(unsupported("the horizon must be the second inspection"));
    }
    if let FailureEvent::Persistent { dwell_s } = panel.event
        && dwell_s != end.checked_sub(*start)?
    {
        return Err(unsupported(
            "the dwell must equal the time between the two visits",
        ));
    }
    if panel.result.specimens.len() > MAX_SPECIMENS {
        return Err(Refused::resource(
            super::TOO_LARGE,
            "joint counts support up to 16 specimens",
            "Leave out --shared-force-gain to keep the full roster and see the scheduled event bounds.",
        ));
    }
    let gain = calibration(files)?;
    let mut rules = Vec::new();
    let mut ends = BTreeSet::from([gain.hi()]);
    for row in &panel.result.specimens {
        let a = rule(row.supports[0], gain, panel.threshold)?;
        let b = rule(row.supports[1], gain, panel.threshold)?;
        for visit in [a, b] {
            if let Rule::Above(cut) = visit {
                ends.insert(cut);
            }
        }
        rules.push([a, b]);
    }

    // Equality belongs to the lower cell, so use each cell's right end.
    // A cut at the lower gain gives a singleton, never an empty cell.
    let mut low = gain.lo();
    let mut cells = Vec::new();
    let mut bands = Vec::new();
    let mut all = BTreeSet::new();
    for high in ends {
        let states: States = rules.iter().map(|pair| pair.map(|r| r.at(high))).collect();
        let counts = triples(&states);
        bands.push(format!(
            r#"{{"low":{},"high":{},"include_low":{},"include_high":true,"triples":{}}}"#,
            exact(low),
            exact(high),
            cells.is_empty(),
            list(&counts)
        ));
        cells.push(states);
        all.extend(counts);
        low = high;
    }
    Ok(format!(
        r#"{{"scope":{},"force_gain":{},"order":{},"triples":{},"by_gain":[{}],"questions":{}}}"#,
        json::string(SCOPE),
        super::both(gain),
        json::strings(&ORDER),
        list(&all),
        bands.join(","),
        questions(panel, &cells)
    ))
}
